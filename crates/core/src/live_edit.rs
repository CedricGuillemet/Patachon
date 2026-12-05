//! Validated edits for automation of the live material.

use crate::*;

pub enum LiveEdit {
    Create {
        kind: String,
        revision: Option<Revision>,
        position: Option<[f32; 2]>,
        params: Params,
    },
    Delete(Id),
    SetParams(Id, Params),
    Connect {
        source: Port,
        destination: Port,
    },
    Disconnect(Port),
    Group(BTreeSet<Id>, Option<String>),
    Ungroup(Id),
    Publish(Vec<Id>, String),
    SetOutput(Port),
    AutoLayout,
    CreateRug(Rug),
}

impl LiveEdit {
    /// Return a replacement document only after the entire edit validates.
    pub fn apply(self, original: &Material) -> Result<(Material, Value), String> {
        let mut doc = original.clone();
        let result = match self {
            Self::Create {
                kind,
                revision,
                position,
                params,
            } => {
                if kind == "published" {
                    let revision = revision.as_ref().ok_or("Specify a published revision")?;
                    if !doc.definitions.iter().any(|d| &d.revision == revision) {
                        return Err(format!("Unknown published revision {revision:?}"));
                    }
                } else {
                    if revision.is_some() {
                        return Err("revision is only valid for type published".into());
                    }
                    if !NODES.iter().any(|node| node.kind == kind) {
                        return Err(format!(
                            "Unknown built-in node type {kind:?}; use list_node_types"
                        ));
                    }
                }
                if position
                    .is_some_and(|p| p.iter().any(|v| !v.is_finite() || v.abs() > 1_000_000.0))
                {
                    return Err("Position must be finite and within ±1000000 graph units".into());
                }
                let id = doc.graph.add(&kind, position.unwrap_or_default());
                let node = doc.graph.nodes.get_mut(&id).unwrap();
                node.instance = revision;
                set_params(node, params)?;
                if position.is_none() {
                    layout(&mut doc)?;
                }
                serde_json::json!({"id": id})
            }
            Self::Delete(id) => {
                node_mut(&mut doc, id)?;
                doc.graph.remove(&BTreeSet::from([id]));
                if doc.output.as_ref().is_some_and(|p| p.node == id) {
                    doc.output = None;
                }
                serde_json::json!({"deleted": id})
            }
            Self::SetParams(id, params) => {
                set_params(node_mut(&mut doc, id)?, params)?;
                serde_json::json!({"id": id})
            }
            Self::Connect {
                source,
                destination,
            } => {
                doc.graph.connect(destination, source, &doc.definitions)?;
                serde_json::json!({"connected": true})
            }
            Self::Disconnect(destination) => {
                let node = node_mut(&mut doc, destination.node)?;
                if node.inputs.remove(&destination.port).is_none() {
                    return Err(format!(
                        "No connection to {}:{}",
                        destination.node, destination.port
                    ));
                }
                serde_json::json!({"disconnected": true})
            }
            Self::Group(ids, name) => {
                let id = group_selection(&mut doc, &[], &ids)?;
                if let Some(name) = name {
                    let name = name.trim();
                    if name.is_empty() || name.contains('\0') {
                        return Err("Group name must be nonempty and contain no NUL bytes".into());
                    }
                    let body = node_mut(&mut doc, id)?
                        .group
                        .as_mut()
                        .ok_or("Missing group body")?;
                    body.name = name.into();
                }
                serde_json::json!({"id": id})
            }
            Self::Ungroup(id) => serde_json::json!({"ids": ungroup(&mut doc, &[], id)?}),
            Self::Publish(path, name) => {
                if name.contains('\0') {
                    return Err("Published name must contain no NUL bytes".into());
                }
                serde_json::json!({"revision": doc.publish(&path, name)?})
            }
            Self::SetOutput(port) => {
                if !valid_output(&doc.graph, &doc.definitions, &port) {
                    return Err(format!("Missing output {}:{}", port.node, port.port));
                }
                doc.output = Some(port.clone());
                serde_json::json!({"output": port})
            }
            Self::AutoLayout => {
                layout(&mut doc)?;
                serde_json::json!({"laid_out": doc.graph.nodes.len()})
            }
            Self::CreateRug(rug) => serde_json::json!({"id": doc.graph.add_rug(rug)?}),
        };
        Ok((doc, result))
    }
}

fn node_mut(doc: &mut Material, id: Id) -> Result<&mut Node, String> {
    doc.graph
        .nodes
        .get_mut(&id)
        .ok_or_else(|| format!("Unknown root node {id}"))
}

#[cfg(test)]
#[test]
fn rugs_round_trip_and_undo_without_becoming_nodes() {
    let old = r#"{"format":"patachon.material","version":1,"graph":{"nodes":{}}}"#;
    let (mut doc, _) = Material::from_json(old).unwrap();
    let mut history = History::default();
    let rug = Rug {
        position: [-10.0, 20.0],
        size: Rug::DEFAULT_SIZE,
        markdown: "# Annotated material".into(),
    };
    assert!(
        LiveEdit::CreateRug(Rug {
            size: [0.0, 0.0],
            ..rug.clone()
        })
        .apply(&doc)
        .is_err()
    );
    history.begin(&doc);
    let (with_rug, result) = LiveEdit::CreateRug(rug.clone()).apply(&doc).unwrap();
    doc = with_rug;
    history.commit(&doc);
    assert!(doc.graph.nodes.is_empty());
    assert_eq!(doc.graph.rugs[&(result["id"].as_u64().unwrap() as Id)], rug);
    assert_eq!(Material::from_json(&doc.to_json().unwrap()).unwrap().0, doc);
    assert!(history.undo(&mut doc));
    assert!(doc.graph.rugs.is_empty());
    assert!(history.redo(&mut doc));
    assert_eq!(doc.graph.rugs.len(), 1);
}

#[test]
fn notes_preserve_legacy_rug_data() {
    let legacy = r##"{
        "format":"patachon.material","version":1,
        "graph":{"nodes":{},"rugs":{"7":{
            "position":[-24,18],"size":[260,150],"markdown":"# Legacy annotation"
        }}}
    }"##;
    let (doc, _) = Material::from_json(legacy).unwrap();
    assert_eq!(
        doc.graph.rugs[&7],
        Rug {
            position: [-24.0, 18.0],
            size: [260.0, 150.0],
            markdown: "# Legacy annotation".into(),
        }
    );
    let saved: serde_json::Value = serde_json::from_str(&doc.to_json().unwrap()).unwrap();
    assert_eq!(
        saved["graph"]["rugs"]["7"]["markdown"],
        "# Legacy annotation"
    );
    assert_eq!(Material::from_json(&saved.to_string()).unwrap().0, doc);
}

fn set_params(node: &mut Node, params: Params) -> Result<(), String> {
    for (key, value) in &params {
        let field = spec(&node.kind)
            .and_then(|spec| spec.fields.iter().find(|(name, _, _)| name == key))
            .map(|(_, _, field)| *field)
            .or_else(|| {
                let slot = layer_index(&format!("layer_{}", key.strip_prefix("opacity_")?))?;
                (node.kind == "layers" && node.input_names(&[]).contains(&layer_port(slot)))
                    .then_some(Field::Number(1.0, 0.0, 1.0))
            })
            .ok_or_else(|| format!("Unknown parameter {key:?} for type {:?}", node.kind))?;
        if !field.accepts(value) {
            return Err(format!(
                "Invalid value for {}.{key}: {value}; see list_node_types",
                node.kind
            ));
        }
    }
    node.params.extend(params);
    Ok(())
}

pub fn layout(doc: &mut Material) -> Result<(), String> {
    for (id, position) in column_layout(&doc.graph, &doc.definitions, None)? {
        doc.graph.nodes.get_mut(&id).unwrap().position = position;
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;

    fn create(kind: &str, params: Value) -> LiveEdit {
        LiveEdit::Create {
            kind: kind.into(),
            position: None,
            revision: None,
            params: serde_json::from_value(params).unwrap(),
        }
    }

    #[test]
    fn rejects_invalid_edits_and_keeps_the_original_material() {
        let empty = Material::default();
        assert!(
            create("invalid", json!({}))
                .apply(&empty)
                .unwrap_err()
                .contains("Unknown")
        );
        assert!(
            create("shape", json!({"width": 3}))
                .apply(&empty)
                .unwrap_err()
                .contains("Invalid")
        );
        let (doc, _) = create("transform", json!({})).apply(&empty).unwrap();
        assert!(
            LiveEdit::SetParams(1, Params::from([("bad".into(), json!(1))]))
                .apply(&doc)
                .is_err()
        );
        for (slot, error) in [("wrong", "Missing input"), ("in", "cycle")] {
            assert!(
                LiveEdit::Connect {
                    source: Port::new(1, "out"),
                    destination: Port::new(1, slot)
                }
                .apply(&doc)
                .unwrap_err()
                .contains(error)
            );
        }
        assert_eq!(empty.graph.nodes.len(), 0);
        assert!(doc.graph.nodes[&1].inputs.is_empty());
    }
}
