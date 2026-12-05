use super::*;

pub fn group_selection(doc: &mut Material, path: &[Id], ids: &BTreeSet<Id>) -> Result<Id, String> {
    let defs = doc.definitions.clone();
    let root_output = doc.output.clone();
    let (graph, mut boundary) = doc.edit_scope(path).ok_or("Graph is read-only")?;
    if ids.is_empty() || !ids.iter().all(|id| graph.nodes.contains_key(id)) {
        return Err("Select nodes to group".into());
    }
    let exits: Vec<_> = graph
        .nodes
        .values()
        .filter(|n| !ids.contains(&n.id) && n.inputs.values().any(|p| ids.contains(&p.node)))
        .map(|n| n.id)
        .collect();
    if !graph.downstream(exits).is_disjoint(ids) {
        return Err(
            "Grouping this selection would create a cycle; include the intermediate nodes".into(),
        );
    }
    let pos = ids
        .iter()
        .map(|id| graph.nodes[id].position)
        .reduce(|a, b| [a[0].min(b[0]), a[1].min(b[1])])
        .unwrap();
    let group = graph.add("group", pos);
    let mut body = Composite {
        name: "Group".into(),
        graph: Graph::default(),
        inputs: BTreeMap::new(),
        outputs: BTreeMap::new(),
    };
    let mut group_inputs = BTreeMap::new();
    let mut external = BTreeMap::<Port, String>::new();
    for id in ids {
        let mut node = graph.nodes.remove(id).unwrap();
        node.position = [node.position[0] - pos[0], node.position[1] - pos[1]];
        node.inputs.retain(|slot, src| {
            if ids.contains(&src.node) {
                return true;
            }
            let next = format!("in_{}", body.inputs.len() + 1);
            let name = external
                .entry(src.clone())
                .or_insert_with(|| {
                    group_inputs.insert(next.clone(), src.clone());
                    next
                })
                .clone();
            body.inputs
                .entry(name)
                .or_default()
                .push(Port::new(*id, slot));
            false
        });
        body.graph.nodes.insert(*id, node);
    }
    if let Some((outer_inputs, _)) = boundary.as_mut() {
        for targets in outer_inputs.values_mut() {
            let inner: Vec<_> = targets
                .iter()
                .filter(|p| ids.contains(&p.node))
                .cloned()
                .collect();
            if !inner.is_empty() {
                let name = format!("in_{}", body.inputs.len() + 1);
                targets.retain(|p| !ids.contains(&p.node));
                targets.push(Port::new(group, &name));
                body.inputs.insert(name, inner);
            }
        }
    }
    let mut exposed = BTreeMap::<Port, String>::new();
    let expose = |exposed: &mut BTreeMap<Port, String>, p: &mut Port| {
        if ids.contains(&p.node) {
            let next = format!("out_{}", exposed.len() + 1);
            let name = exposed.entry(p.clone()).or_insert(next);
            *p = Port::new(group, name.as_str());
        }
    };
    for node in graph.nodes.values_mut() {
        for p in node.inputs.values_mut() {
            expose(&mut exposed, p);
        }
    }
    if let Some((_, outputs)) = boundary {
        for p in outputs.values_mut() {
            expose(&mut exposed, p);
        }
    }
    let mut output = root_output;
    if path.is_empty()
        && let Some(p) = &mut output
    {
        expose(&mut exposed, p);
    }
    if exposed.is_empty() {
        let sinks = body.graph.nodes.values().filter(|n| {
            !body
                .graph
                .nodes
                .values()
                .any(|other| other.inputs.values().any(|p| p.node == n.id))
        });
        for node in sinks {
            for port in node.output_names(&defs) {
                expose(&mut exposed, &mut Port::new(node.id, port));
            }
        }
    }
    body.outputs
        .extend(exposed.into_iter().map(|(p, name)| (name, p)));
    let node = graph.nodes.get_mut(&group).unwrap();
    node.inputs = group_inputs;
    node.group = Some(Box::new(body));
    if path.is_empty() {
        doc.output = output;
    }
    Ok(group)
}

pub fn ungroup(doc: &mut Material, path: &[Id], id: Id) -> Result<BTreeSet<Id>, String> {
    let mut root = doc.output.clone();
    let (graph, mut boundary) = doc.edit_scope(path).ok_or("Graph is read-only")?;
    let group = graph
        .nodes
        .get(&id)
        .filter(|n| n.kind == "group")
        .ok_or("Select a group to ungroup")?;
    let body = group.group.as_deref().ok_or("Group has no graph")?;
    let mut occupied: BTreeSet<_> = graph.nodes.keys().copied().filter(|&n| n != id).collect();
    let mut remap = BTreeMap::new();
    for &old in body.graph.nodes.keys() {
        let new_id = if occupied.contains(&old) {
            (1..).find(|n| !occupied.contains(n)).unwrap()
        } else {
            old
        };
        occupied.insert(new_id);
        remap.insert(old, new_id);
    }
    let project = |p: &Port| remap.get(&p.node).map(|&new| Port::new(new, &p.port));
    let resolve = |p: &Port| {
        if p.node == id {
            body.outputs.get(&p.port).and_then(project)
        } else {
            Some(p.clone())
        }
    };
    let mut nodes = body.graph.nodes.clone();
    for node in nodes.values_mut() {
        node.id = remap[&node.id];
        node.position[0] += group.position[0];
        node.position[1] += group.position[1];
        node.inputs.retain(|_, p| {
            if let Some(mapped) = project(p) {
                *p = mapped;
                true
            } else {
                false
            }
        });
    }
    for (name, source) in &group.inputs {
        if let Some(targets) = body.inputs.get(name) {
            for target in targets {
                if let Some(node) = nodes.get_mut(&target.node) {
                    node.inputs.insert(target.port.clone(), source.clone());
                }
            }
        }
    }
    if let Some((inputs, outputs)) = boundary.as_mut() {
        for targets in inputs.values_mut() {
            *targets = targets
                .iter()
                .flat_map(|p| {
                    if p.node == id {
                        body.inputs
                            .get(&p.port)
                            .into_iter()
                            .flatten()
                            .filter_map(project)
                            .collect()
                    } else {
                        vec![p.clone()]
                    }
                })
                .collect();
        }
        outputs.retain(|_, p| {
            if let Some(mapped) = resolve(p) {
                *p = mapped;
                true
            } else {
                false
            }
        });
    }
    if path.is_empty() {
        root = root.as_ref().and_then(resolve);
    }
    let outputs = body.outputs.clone();
    graph.nodes.remove(&id);
    for n in graph.nodes.values_mut() {
        n.inputs.retain(|_, p| {
            if p.node != id {
                return true;
            }
            if let Some(mapped) = outputs.get(&p.port).and_then(project) {
                *p = mapped;
                true
            } else {
                false
            }
        });
    }
    graph.nodes.extend(nodes.into_values().map(|n| (n.id, n)));
    if path.is_empty() {
        doc.output = root;
    }
    Ok(remap.into_values().collect())
}
