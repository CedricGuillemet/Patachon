use patachon_core::*;

#[test]
fn split_outputs_have_independent_passes_and_survive_grouping() {
    let mut doc = Material::default();
    let source = doc.graph.add("solid", [0.0; 2]);
    let split = doc.graph.add("rgba_split", [0.0; 2]);
    let merge = doc.graph.add("rgba_merge", [0.0; 2]);
    doc.graph
        .connect(Port::new(split, "in"), Port::new(source, "out"), &[])
        .unwrap();
    for port in ["r", "g", "b", "a"] {
        doc.graph
            .connect(Port::new(merge, port), Port::new(split, port), &[])
            .unwrap();
    }
    doc.output = Some(Port::new(merge, "out"));
    let group = group_selection(&mut doc, &[], &BTreeSet::from([split])).unwrap();
    let (doc, warnings) = Material::from_json(&doc.to_json().unwrap()).unwrap();
    assert!(warnings.is_empty(), "{warnings:?}");
    let plan = Evaluation::compile(&doc).unwrap();
    let merge_pass = plan.passes.iter().find(|p| p.kind == "rgba_merge").unwrap();
    let channels = merge_pass
        .inputs
        .iter()
        .map(|(port, key)| {
            let pass = plan.passes.iter().find(|p| &p.key == key).unwrap();
            assert_eq!(pass.kind, "rgba_split");
            assert_eq!(pass.output, port.as_str());
            assert_eq!(pass.key[0], group);
            key
        })
        .collect::<BTreeSet<_>>();
    assert_eq!(channels.len(), 4);
}
use serde_json::json;
use std::collections::BTreeSet;

fn out(id: Id) -> Port {
    Port::new(id, "out")
}

#[test]
fn branch_schedule_releases_sources_before_starting_another_branch() {
    let mut doc = Material::default();
    let a = doc.graph.add("solid", [0.0; 2]);
    let b = doc.graph.add("solid", [0.0; 2]);
    let left = doc.graph.add("invert", [0.0; 2]);
    let right = doc.graph.add("invert", [0.0; 2]);
    let end = doc.graph.add("blend", [0.0; 2]);
    for (node, port, source) in [
        (left, "in", a),
        (right, "in", b),
        (end, "base", left),
        (end, "top", right),
    ] {
        doc.graph
            .connect(Port::new(node, port), out(source), &[])
            .unwrap();
    }
    doc.output = Some(out(end));
    let plan = Evaluation::compile(&doc).unwrap();
    assert_eq!(
        plan.passes
            .iter()
            .map(|pass| pass.key[0])
            .collect::<Vec<_>>(),
        [a, left, b, right, end]
    );
    let releases = plan.texture_releases(&BTreeSet::from([vec![end]]));
    assert_eq!(releases[1], [vec![a]]);
    assert_eq!(releases[3], [vec![b]]);
    assert_eq!(releases[4], [vec![left], vec![right]]);
}

#[test]
fn duplicate_readers_and_retained_maps_survive_until_their_last_use() {
    let mut doc = Material::default();
    let source = doc.graph.add("solid", [0.0; 2]);
    let blend = doc.graph.add("blend", [0.0; 2]);
    let end = doc.graph.add("invert", [0.0; 2]);
    for port in ["base", "top"] {
        doc.graph
            .connect(Port::new(blend, port), out(source), &[])
            .unwrap();
    }
    doc.graph
        .connect(Port::new(end, "in"), out(blend), &[])
        .unwrap();
    doc.output = Some(out(end));
    let plan = Evaluation::compile(&doc).unwrap();
    let released = plan.texture_releases(&BTreeSet::from([vec![source], vec![end]]));
    assert!(released[0].is_empty());
    assert!(released[1].is_empty());
    assert_eq!(released[2], [vec![blend]]);
}

#[test]
fn rewiring_keeps_the_source_and_replaces_the_destination_as_one_edit() {
    let mut graph = Graph::default();
    let source = graph.add("solid", [0.0, 0.0]);
    let replaced = graph.add("noise", [0.0, 0.0]);
    let blur = graph.add("blur", [0.0, 0.0]);
    let blend = graph.add("blend", [0.0, 0.0]);
    let from = Port::new(blur, "in");
    let to = Port::new(blend, "base");
    graph.connect(from.clone(), out(source), &[]).unwrap();
    graph.connect(to.clone(), out(replaced), &[]).unwrap();
    let before = graph.clone();
    assert!(
        graph
            .rewire(from.clone(), Some(Port::new(blend, "invalid")), &[], None)
            .is_err()
    );
    assert_eq!(graph, before);
    graph
        .rewire(from.clone(), Some(from.clone()), &[], None)
        .unwrap();
    assert_eq!(graph, before);
    graph.rewire(from, Some(to.clone()), &[], None).unwrap();
    assert!(graph.nodes[&blur].inputs.is_empty());
    assert_eq!(graph.nodes[&blend].inputs["base"], out(source));
    graph.rewire(to, None, &[], None).unwrap();
    assert!(graph.nodes[&blend].inputs.is_empty());
}

#[test]
fn splicing_keeps_the_original_link_when_the_node_cannot_be_inserted() {
    let mut graph = Graph::default();
    let source = graph.add("noise", [-50.0, 0.0]);
    let target = graph.add("threshold", [350.0, 0.0]);
    let invalid = graph.add("solid", [150.0, 0.0]);
    let filter = graph.add("blur", [150.0, 0.0]);
    let dest = Port::new(target, "in");
    graph.connect(dest.clone(), out(source), &[]).unwrap();
    let before = graph.clone();
    assert!(graph.splice(invalid, dest.clone(), &[], None).is_err());
    assert_eq!(graph, before);
    graph.splice(filter, dest, &[], None).unwrap();
    assert_eq!(graph.nodes[&filter].inputs["in"], out(source));
    assert_eq!(graph.nodes[&target].inputs["in"], out(filter));
}

#[test]
fn pin_state_is_preserved_in_nested_groups() {
    let mut doc = Material::default();
    let node = doc.graph.add("shape", [0.0, 0.0]);
    doc.graph
        .nodes
        .get_mut(&node)
        .unwrap()
        .pinned
        .insert("width".into());
    let group = group_selection(&mut doc, &[], &BTreeSet::from([node])).unwrap();
    let (loaded, warnings) = Material::from_json(&doc.to_json().unwrap()).unwrap();
    assert!(warnings.is_empty(), "{warnings:?}");
    let shape = loaded.graph.nodes[&group]
        .composite(&loaded.definitions)
        .unwrap();
    assert_eq!(
        shape.graph.nodes[&node].pinned,
        BTreeSet::from(["width".into()])
    );
}

#[test]
fn json_round_trip_keeps_graph_output_and_editor_state() {
    let mut doc = Material::default();
    let red = doc.graph.add("solid", [20.0, -45.0]);
    let blur = doc.graph.add("blur", [235.0, -45.0]);
    doc.graph
        .connect(Port::new(blur, "in"), out(red), &[])
        .unwrap();
    doc.output = Some(out(blur));
    let (reopened, warnings) = Material::from_json(&doc.to_json().unwrap()).unwrap();
    assert!(warnings.is_empty());
    assert_eq!(doc, reopened);
    assert_eq!(
        Evaluation::compile(&reopened).unwrap().output,
        Some(vec![blur])
    );
}

#[test]
fn older_fields_migrate_and_unknown_node_payload_survives() {
    let old = json!({
        "format": "patachon.material", "version": 0, "output": 1,
        "graph": {"nodes": {
            "1": {"id": 1, "type": "threshold", "params": {"cutoff": 0.4, "future": true},
                "inputs": {"in": {"node": 2, "port": "future_rgba"}}},
            "2": {"id": 2, "type": "future.effects", "type_version": 7,
                "params": {"payload": {"x": [1, 2, 3]}}, "metadata": {"keep": null}}
        }}
    });
    let (doc, warnings) = Material::from_json(&old.to_string()).unwrap();
    for text in [
        "document version 0",
        "Node 1 (threshold): migrated",
        "missing 'smoothness'",
        "unknown parameter 'future'",
        "Node 2 (future.effects): unknown type",
    ] {
        assert!(warnings.iter().any(|w| w.contains(text)), "{warnings:?}");
    }
    let saved: serde_json::Value = serde_json::from_str(&doc.to_json().unwrap()).unwrap();
    assert_eq!(
        saved["graph"]["nodes"]["2"]["metadata"],
        old["graph"]["nodes"]["2"]["metadata"]
    );
    assert_eq!(
        saved["graph"]["nodes"]["2"]["params"],
        old["graph"]["nodes"]["2"]["params"]
    );
    assert_eq!(saved["graph"]["nodes"]["1"]["params"]["level"], 0.4);
    let plan = Evaluation::compile(&doc).unwrap();
    assert_eq!(plan.passes[0].kind, "future.effects");
    assert_eq!(plan.passes[1].inputs["in"], vec![2]);
}

#[test]
fn dirty_changes_cascade_without_invalidating_unrelated_or_moved_nodes() {
    let mut doc = Material::default();
    let a = doc.graph.add("noise", [0.0, 0.0]);
    let b = doc.graph.add("blur", [0.0, 0.0]);
    let c = doc.graph.add("threshold", [0.0, 0.0]);
    doc.graph.add("shape", [0.0, 0.0]);
    doc.graph.connect(Port::new(b, "in"), out(a), &[]).unwrap();
    doc.graph.connect(Port::new(c, "in"), out(b), &[]).unwrap();
    let mut tracker = DirtyTracker::default();
    assert_eq!(tracker.update(&Evaluation::compile(&doc).unwrap()).len(), 4);
    doc.graph.nodes.get_mut(&a).unwrap().position = [33.0, 33.0];
    assert!(
        tracker
            .update(&Evaluation::compile(&doc).unwrap())
            .is_empty()
    );
    doc.graph
        .nodes
        .get_mut(&a)
        .unwrap()
        .params
        .insert("seed".into(), json!(12));
    assert_eq!(
        tracker.update(&Evaluation::compile(&doc).unwrap()),
        BTreeSet::from([vec![a], vec![b], vec![c]])
    );
    assert!(doc.graph.connect(Port::new(b, "in"), out(c), &[]).is_err());
}

#[test]
fn layer_slots_keep_existing_connections_and_exactly_one_spare() {
    let mut doc = Material::default();
    let a = doc.graph.add("noise", [0.0, 0.0]);
    let b = doc.graph.add("solid", [0.0, 0.0]);
    let layers = doc.graph.add("layers", [0.0, 0.0]);
    let ports = |doc: &Material| doc.graph.nodes[&layers].input_names(&[]);
    assert_eq!(ports(&doc), ["layer_1"]);
    doc.graph
        .connect(Port::new(layers, "layer_1"), out(a), &[])
        .unwrap();
    doc.graph
        .connect(Port::new(layers, "layer_2"), out(b), &[])
        .unwrap();
    assert_eq!(ports(&doc), ["layer_1", "layer_2", "layer_3"]);
    doc.graph
        .nodes
        .get_mut(&layers)
        .unwrap()
        .inputs
        .remove("layer_1");
    assert_eq!(ports(&doc), ["layer_2", "layer_3"]);
    let group = group_selection(&mut doc, &[], &BTreeSet::from([layers])).unwrap();
    let (graph, boundary) = doc.scope(&[group]).unwrap();
    let reserved = boundary
        .unwrap()
        .inputs
        .values()
        .flatten()
        .map(|p| p.port.as_str());
    assert_eq!(
        graph.nodes[&layers].input_names_with_reserved(&[], reserved),
        ["layer_2", "layer_3"]
    );
    assert!(
        Evaluation::compile(&doc)
            .unwrap()
            .passes
            .iter()
            .any(|p| p.key == [group, layers] && p.inputs["layer_2"] == [b])
    );
}

#[test]
fn one_transaction_undoes_a_drag_and_new_edit_discards_redo() {
    let mut doc = Material::default();
    let mut history = History::default();
    let a = doc.graph.add("shape", [0.0, 0.0]);
    for x in [20.0, 30.0, 40.0] {
        history.begin(&doc);
        doc.graph.nodes.get_mut(&a).unwrap().position[0] = x;
    }
    history.commit(&doc);
    assert!(history.undo(&mut doc));
    assert_eq!(doc.graph.nodes[&a].position[0], 0.0);
    assert!(history.redo(&mut doc));
    assert_eq!(doc.graph.nodes[&a].position[0], 40.0);
    assert!(history.undo(&mut doc));
    history.begin(&doc);
    doc.graph.add("shape", [0.0, 0.0]);
    history.commit(&doc);
    assert!(!history.redo(&mut doc));
}

#[test]
fn groups_round_trip_cross_boundary_links_and_root_output() {
    let mut doc = Material::default();
    let noise = doc.graph.add("noise", [0.0, 0.0]);
    let blur = doc.graph.add("blur", [210.0, 5.0]);
    let threshold = doc.graph.add("threshold", [420.0, 5.0]);
    let layers = doc.graph.add("layers", [630.0, 5.0]);
    for (a, b, slot) in [
        (noise, blur, "in"),
        (blur, threshold, "in"),
        (threshold, layers, "layer_1"),
    ] {
        doc.graph.connect(Port::new(b, slot), out(a), &[]).unwrap();
    }
    doc.output = Some(out(threshold));
    let before = doc.clone();
    assert!(group_selection(&mut doc, &[], &BTreeSet::from([noise, threshold])).is_err());
    assert_eq!(doc, before);
    let group = group_selection(&mut doc, &[], &BTreeSet::from([blur, threshold])).unwrap();
    let plan = Evaluation::compile(&doc).unwrap();
    assert_eq!(plan.output, Some(vec![group, threshold]));
    assert_eq!(
        plan.passes
            .iter()
            .find(|p| p.key == [group, blur])
            .unwrap()
            .inputs["in"],
        vec![noise]
    );
    assert_eq!(
        plan.passes
            .iter()
            .find(|p| p.key == [layers])
            .unwrap()
            .inputs["layer_1"],
        vec![group, threshold]
    );
    ungroup(&mut doc, &[], group).unwrap();
    assert_eq!(doc, before);
}

#[test]
fn published_instances_are_embedded_pinned_and_recursion_is_rejected() {
    let mut doc = Material::default();
    let src = doc.graph.add("shape", [0.0, 0.0]);
    doc.output = Some(out(src));
    let rev1 = doc.publish(&[], "Marble".into()).unwrap();
    let instance = doc.graph.add("published", [40.0, 20.0]);
    doc.graph.nodes.get_mut(&instance).unwrap().instance = Some(rev1.clone());
    doc.output = Some(out(instance));
    let rev2 = doc.publish(&[], "Marble".into()).unwrap();
    assert_eq!(rev1.id, rev2.id);
    assert_eq!(rev2.revision, rev1.revision + 1);
    let (reopened, warnings) = Material::from_json(&doc.to_json().unwrap()).unwrap();
    assert!(warnings.is_empty(), "{warnings:?}");
    assert_eq!(doc, reopened);
    assert_eq!(
        Evaluation::compile(&reopened).unwrap().output,
        Some(vec![instance, src])
    );
    doc.definitions[1]
        .body
        .graph
        .nodes
        .get_mut(&instance)
        .unwrap()
        .instance = Some(rev2);
    assert!(
        Material::from_json(&doc.to_json().unwrap())
            .unwrap_err()
            .contains("Recursive")
    );
}

#[test]
fn import_remaps_pinned_dependencies_without_changing_existing_instances() {
    let mut source = Material::default();
    let noise = source.graph.add("noise", [0.0, 0.0]);
    source.output = Some(out(noise));
    let noise_revision = source.publish(&[], "Pattern".into()).unwrap();
    let nested = source.graph.add("published", [40.0, 0.0]);
    source.graph.nodes.get_mut(&nested).unwrap().instance = Some(noise_revision.clone());
    source.output = Some(out(nested));
    source.publish(&[], "Wrapper".into()).unwrap();

    let mut dest = Material::default();
    let solid = dest.graph.add("solid", [0.0, 0.0]);
    dest.output = Some(out(solid));
    let local = dest.publish(&[], "Pattern".into()).unwrap();
    assert_eq!(local, noise_revision);
    assert_eq!(dest.import_definitions(&source).unwrap(), 2);
    assert_eq!(dest.import_definitions(&source).unwrap(), 0);
    assert_eq!(dest.definitions[0].revision, local);
    let wrapper = dest
        .definitions
        .iter()
        .find(|d| d.body.name == "Wrapper")
        .unwrap();
    let remapped = wrapper.body.graph.nodes[&nested].instance.as_ref().unwrap();
    assert_ne!(*remapped, local);
    let instance = dest.graph.add("published", [0.0, 0.0]);
    dest.graph.nodes.get_mut(&instance).unwrap().instance = Some(wrapper.revision.clone());
    dest.output = Some(out(instance));
    let plan = Evaluation::compile(&dest).unwrap();
    assert_eq!(plan.output, Some(vec![instance, nested, noise]));
    assert!(
        plan.passes
            .iter()
            .any(|p| p.key == [instance, nested, noise] && p.kind == "noise")
    );
}
#[test]
fn labels_round_trip_and_columns_keep_sources_next_to_their_nearest_consumer() {
    let mut doc = Material::default();
    let left = doc.graph.add("solid", [50.0, 80.0]);
    let right = doc.graph.add("solid", [-40.0, 60.0]);
    let mid = doc.graph.add("multiply", [30.0, 0.0]);
    let top = doc.graph.add("multiply", [0.0, 0.0]);
    let direct = doc.graph.add("solid", [40.0, 0.0]);
    let end = doc.graph.add("multiply", [20.0, 0.0]);
    for (from, to, port) in [
        (left, mid, "base"),
        (right, mid, "top"),
        (mid, top, "base"),
        (left, top, "top"),
        (top, end, "base"),
        (direct, end, "top"),
    ] {
        doc.graph
            .connect(Port::new(to, port), Port::new(from, "out"), &[])
            .unwrap();
    }
    doc.graph.nodes.get_mut(&left).unwrap().label = "Albedo".into();
    let layout = patachon_core::column_layout(&doc.graph, &[], None).unwrap();
    assert_eq!(layout[&left][0], layout[&right][0]);
    assert!(layout[&right][1] >= patachon_core::card_size(&doc.graph.nodes[&left], &[], None)[1]);
    assert!(layout[&left][0] < layout[&mid][0] && layout[&mid][0] < layout[&top][0]);
    assert_eq!(layout[&direct][0], layout[&top][0]);
    assert_eq!(
        layout[&end][0] - layout[&direct][0],
        layout[&mid][0] - layout[&left][0]
    );
    let loaded: Material = serde_json::from_str(&serde_json::to_string(&doc).unwrap()).unwrap();
    assert_eq!(loaded.graph.nodes[&left].title(&[]), "Albedo");
    assert_eq!(loaded.graph.nodes[&right].title(&[]), "Solid Color");
}
