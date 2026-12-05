use dear_imgui_rs::{DockLayout, DockLayoutApply, DockSplit, Key, TextureId, Ui, WindowKey};
use patachon_core::{
    Address, Evaluation, Field, History, Id, Material, NODES, Port, Revision, layer_index, spec,
};
use patachon_graph::{Action, Canvas, GraphEditor};
use patachon_render::Mesh;
use serde_json::{Value, json};
use std::{
    collections::{BTreeMap, BTreeSet},
    fs,
    path::PathBuf,
};

const GRAPH: &str = "Material Graph";
const PROPS: &str = "Properties";
const PALETTE: &str = "Node Palette";
const PREVIEW: &str = "3D Preview";
const LOG: &str = "Logger";

enum PaletteEntry {
    Builtin(&'static str),
    Published(Revision),
}

pub struct Editor {
    doc: Material,
    file: Option<PathBuf>,
    saved: Material,
    history: History,
    views: BTreeMap<Address, GraphEditor>,
    path: Address,
    layout: Option<DockLayout>,
    windows: [WindowKey; 5],
    search: String,
    published_name: String,
    mesh: usize,
    pub angle: f32,
    pub evaluation: Evaluation,
    changed: bool,
    log: Vec<String>,
}

impl Editor {
    pub fn new() -> Self {
        let mut doc = Material::default();
        let base = doc.graph.add("solid", [8.0, 38.0]);
        let noise = doc.graph.add("noise", [8.0, 228.0]);
        let crest = doc.graph.add("interpolate", [227.0, 38.0]);
        let tint = doc.graph.add("solid", [8.0, 418.0]);
        let rect = doc.graph.add("rectangle", [227.0, 260.0]);
        let top = doc.graph.add("multiply", [437.0, 184.0]);
        for (dest, input, source) in [
            (crest, "a", base),
            (crest, "b", tint),
            (crest, "mask", noise),
            (top, "base", crest),
            (top, "top", rect),
        ] {
            doc.graph
                .connect(Port::new(dest, input), Port::new(source, "out"), &[])
                .expect("Valid example connection");
        }
        doc.graph
            .nodes
            .get_mut(&tint)
            .unwrap()
            .params
            .insert("color".into(), json!([0.89, 0.28, 0.12, 1.0]));
        doc.graph
            .nodes
            .get_mut(&crest)
            .unwrap()
            .params
            .insert("space".into(), json!("Oklab"));
        doc.graph
            .nodes
            .get_mut(&noise)
            .unwrap()
            .params
            .insert("noise".into(), json!("Worley Edge"));
        doc.output = Some(Port::new(crest, "out"));
        let split = DockLayout::split;
        let windows = [GRAPH, PALETTE, PROPS, PREVIEW, LOG]
            .map(|title| WindowKey::new(title, title).expect("Valid editor window key"));
        let tab = |i: usize| DockLayout::tabs([&windows[i]]);
        let layout = split(
            DockSplit::Left,
            0.16,
            tab(1),
            split(
                DockSplit::Right,
                0.32,
                split(DockSplit::Down, 0.38, tab(2), tab(3)),
                split(DockSplit::Down, 0.20, tab(4), tab(0)),
            ),
        );
        Self {
            saved: doc.clone(),
            doc,
            file: None,
            history: History::default(),
            views: BTreeMap::new(),
            path: Vec::new(),
            layout: Some(layout),
            windows,
            search: String::new(),
            published_name: String::new(),
            mesh: 0,
            angle: -0.22,
            evaluation: Evaluation::default(),
            changed: true,
            log: vec![
                "Ready. Tab or right-click the graph to add a node.".into(),
                "The example graph is editable. File > New starts a blank material.".into(),
            ],
        }
    }

    pub fn prepare(&mut self) -> bool {
        if self.changed {
            self.changed = false;
            match Evaluation::compile(&self.doc) {
                Ok(plan) => self.evaluation = plan,
                Err(e) => {
                    self.evaluation = Evaluation::default();
                    self.message(format!("Evaluation: {e}"));
                }
            }
            true
        } else {
            false
        }
    }

    pub fn mesh(&self) -> Mesh {
        [Mesh::Plane, Mesh::Sphere, Mesh::Flat][self.mesh]
    }

    pub fn message(&mut self, message: impl Into<String>) {
        if self.log.len() == 250 {
            self.log.remove(0);
        }
        self.log.push(message.into());
    }

    fn editable(&self) -> bool {
        let mut graph = &self.doc.graph;
        self.path.iter().all(|id| {
            if let Some(body) = graph
                .nodes
                .get(id)
                .filter(|n| n.kind == "group")
                .and_then(|n| n.group.as_deref())
            {
                graph = &body.graph;
                true
            } else {
                false
            }
        })
    }

    fn view(&mut self) -> &mut GraphEditor {
        self.views.entry(self.path.clone()).or_default()
    }

    fn transact(&mut self, edit: impl FnOnce(&mut Material) -> Result<(), String>) {
        self.history.commit(&self.doc);
        self.history.begin(&self.doc);
        if let Err(e) = edit(&mut self.doc) {
            self.message(e);
        }
        self.history.commit(&self.doc);
        self.changed = true;
    }

    fn undo(&mut self, redo: bool) {
        self.changed |= if redo {
            self.history.redo(&mut self.doc)
        } else {
            self.history.undo(&mut self.doc)
        };
        while self.doc.scope(&self.path).is_none() {
            self.path.pop();
        }
    }

    fn reset(&mut self, doc: Material, file: Option<PathBuf>) {
        self.doc = doc;
        self.saved = self.doc.clone();
        self.file = file;
        self.history = History::default();
        self.views.clear();
        self.path.clear();
        self.changed = true;
    }

    fn open(&mut self) {
        let Some(path) = rfd::FileDialog::new()
            .add_filter("Patachon material", &["json"])
            .pick_file()
        else {
            return;
        };
        let result = fs::read_to_string(&path)
            .map_err(|e| e.to_string())
            .and_then(|json| Material::from_json(&json));
        match result {
            Ok((doc, warnings)) => {
                self.message(format!("Opened {}", path.display()));
                for warning in warnings {
                    self.message(format!("Warning: {warning}"));
                }
                self.reset(doc, Some(path));
            }
            Err(error) => self.message(format!("Could not open {}: {error}", path.display())),
        }
    }

    fn save(&mut self, save_as: bool) {
        let path = self.file.clone().filter(|_| !save_as).or_else(|| {
            rfd::FileDialog::new()
                .add_filter("Patachon material", &["json"])
                .set_file_name("material.json")
                .save_file()
        });
        let Some(path) = path else {
            return;
        };
        let path = if path.extension().is_none() {
            path.with_extension("json")
        } else {
            path
        };
        match self
            .doc
            .to_json()
            .map_err(|e| e.to_string())
            .and_then(|json| fs::write(&path, json).map_err(|e| e.to_string()))
        {
            Ok(()) => {
                self.saved = self.doc.clone();
                self.message(format!("Saved {}", path.display()));
                self.file = Some(path);
            }

            Err(e) => self.message(format!("Could not save {}: {e}", path.display())),
        }
    }

    fn import_published(&mut self) {
        let Some(path) = rfd::FileDialog::new()
            .add_filter("Patachon material", &["json"])
            .pick_file()
        else {
            return;
        };
        let result = fs::read_to_string(&path)
            .map_err(|e| e.to_string())
            .and_then(|json| Material::from_json(&json));
        match result {
            Ok((source, warnings)) => {
                for warning in warnings {
                    self.message(format!("Import warning: {warning}"));
                }
                let mut count = None;
                self.transact(|doc| {
                    count = Some(doc.import_definitions(&source)?);
                    Ok(())
                });
                if let Some(count) = count {
                    self.message(format!(
                        "Imported {count} new published revision(s) from {}",
                        path.display()
                    ));
                }
            }
            Err(error) => self.message(format!("Could not import {}: {error}", path.display())),
        }
    }

    fn discard_confirmed(&self) -> bool {
        self.doc == self.saved
            || rfd::MessageDialog::new()
                .set_title("Unsaved material")
                .set_description("Discard the current material's unsaved changes?")
                .set_buttons(rfd::MessageButtons::YesNo)
                .show()
                == rfd::MessageDialogResult::Yes
    }

    pub fn can_close(&self) -> bool {
        self.discard_confirmed()
    }

    pub fn draw(
        &mut self,
        ui: &Ui,
        previews: &BTreeMap<Address, TextureId>,
        view: TextureId,
    ) -> Result<(), String> {
        ui.main_menu_bar(|| {
            ui.menu("File", || {
                if ui.menu_item("New") && self.discard_confirmed() {
                    self.reset(Material::default(), None);
                }
                if ui.menu_item("Open...") && self.discard_confirmed() {
                    self.open();
                }
                if ui.menu_item("Save") {
                    self.save(false);
                }
                if ui.menu_item("Save As...") {
                    self.save(true);
                }
                ui.separator();
                if ui.menu_item("Import Published Nodes...") {
                    self.import_published();
                }
            });
            ui.menu("Edit", || {
                if ui.menu_item("Undo") {
                    self.undo(false);
                }
                if ui.menu_item("Redo") {
                    self.undo(true);
                }
            });
            let name = self
                .file
                .as_deref()
                .and_then(|p| p.file_name())
                .map(|n| n.to_string_lossy())
                .unwrap_or("Untitled".into());
            ui.text_disabled(format!(
                "  {name}{}",
                if self.doc == self.saved { "" } else { " *" }
            ));
        });
        if !ui.io().want_text_input() && (ui.io().key_ctrl() || ui.io().key_super()) {
            let pressed = |key| ui.is_key_pressed_with_repeat(key, false);
            if pressed(Key::Z) {
                self.undo(ui.io().key_shift());
            }
            if pressed(Key::Y) {
                self.undo(true);
            }
            if pressed(Key::S) {
                self.save(ui.io().key_shift());
            }
            if pressed(Key::O) && self.discard_confirmed() {
                self.open();
            }
            if pressed(Key::N) && self.discard_confirmed() {
                self.reset(Material::default(), None);
            }
        }
        if let Some(layout) = self.layout.take() {
            ui.dockspace()
                .layout(&layout, DockLayoutApply::IfMissing)
                .build()
                .map_err(|e| e.to_string())?;
        } else {
            ui.dockspace().build().map_err(|e| e.to_string())?;
        }
        let [graph, palette, props, preview, log] = self.windows.clone();
        ui.window(&graph).build(|| self.graph(ui, previews));
        ui.window(&palette).build(|| self.palette(ui));
        ui.window(&props).build(|| self.properties(ui));
        ui.window(&preview).build(|| {
            ui.set_next_item_width(125.0);
            ui.combo_simple_string("Mesh", &mut self.mesh, &["Plane", "Sphere", "2D"]);
            ui.same_line();
            ui.text_disabled("Drag to orbit");
            let [w, h] = ui.content_region_avail();
            let size = w.min(h);
            if size > 1.0 {
                let [x, y] = ui.cursor_pos();
                ui.set_cursor_pos([x + (w - size) * 0.5, y]);
                ui.image_config(view, [size, size])
                    .uv0([0.0, 1.0])
                    .uv1([1.0, 0.0])
                    .build();
                if ui.is_item_hovered() && ui.is_mouse_down(dear_imgui_rs::MouseButton::Left) {
                    self.angle = (self.angle + 0.008 * ui.io().mouse_delta()[0])
                        .rem_euclid(std::f32::consts::TAU);
                }
            }
        });
        ui.window(&log).build(|| {
            for entry in self.log.iter().rev() {
                ui.text_wrapped(entry);
            }
        });
        Ok(())
    }

    fn graph(&mut self, ui: &Ui, previews: &BTreeMap<Address, TextureId>) {
        let editable = self.editable();
        if self.path.is_empty() {
            ui.text_colored([0.35, 0.82, 0.72, 1.0], "ROOT MATERIAL");
        } else {
            if ui.small_button("Root") {
                self.path.clear();
            }
            let path = self.path.clone();
            for (i, &id) in path.iter().enumerate() {
                let Some((graph, _)) = self.doc.scope(&path[..i]) else {
                    break;
                };
                let name = graph.nodes[&id].title(&self.doc.definitions);
                ui.same_line();
                if ui.small_button(format!("{name}##crumb{i}")) {
                    self.path.truncate(i + 1);
                }
            }
        }
        ui.same_line();
        ui.text_disabled(if editable {
            "Tab: add  |  wheel: zoom  |  middle drag: pan"
        } else {
            "Published revision (read-only)"
        });
        if self.editable() {
            if ui.small_button("+ Add Node") {
                self.search.clear();
                ui.open_popup("Find node");
            }
            ui.same_line();
            if ui.small_button("Group Selection") {
                let path = self.path.clone();
                let ids = self.view().selected.clone();
                let mut new_id = None;
                self.transact(|doc| {
                    new_id = Some(patachon_core::group_selection(doc, &path, &ids)?);
                    Ok(())
                });
                if let Some(id) = new_id {
                    self.view().selected = BTreeSet::from([id]);
                }
            }
            ui.same_line();
            if ui.small_button("Publish...") {
                self.published_name.clear();
                ui.open_popup("Publish graph");
            }
        }
        ui.separator();
        let Some((graph, boundary)) = self.doc.scope(&self.path) else {
            return;
        };
        let textures = previews
            .iter()
            .filter_map(|(path, &tex)| {
                if path.len() == self.path.len() + 1 && path.starts_with(&self.path) {
                    Some((*path.last().unwrap(), tex))
                } else {
                    None
                }
            })
            .collect();
        let editable = self.editable();
        let result = self.views.entry(self.path.clone()).or_default().draw(
            ui,
            Canvas {
                graph,
                definitions: &self.doc.definitions,
                boundary,
                previews: &textures,
                output: if self.path.is_empty() {
                    self.doc.output.as_ref()
                } else {
                    None
                },
                editable,
            },
        );
        for action in result.actions {
            self.graph_action(action);
        }
        if result.search && !ui.is_popup_open("Find node") {
            self.search.clear();
            ui.open_popup("Find node");
        }
        ui.popup("Find node", || {
            if ui.is_window_appearing() {
                ui.set_keyboard_focus_here();
            }
            ui.set_next_item_width(225.0);
            let enter = ui
                .input_text("##node-search", &mut self.search)
                .enter_returns_true(true)
                .build();
            let entries = self.entries(&self.search);
            for (i, (name, entry)) in entries.into_iter().enumerate() {
                if ui.selectable(&name) || (enter && i == 0) {
                    self.insert(entry, true);
                    ui.close_current_popup();
                    break;
                }
            }
        });
        ui.popup("Publish graph", || {
            if ui.is_window_appearing() {
                ui.set_keyboard_focus_here();
            }
            let enter = ui
                .input_text("Name", &mut self.published_name)
                .enter_returns_true(true)
                .build();
            ui.text_disabled("Same name creates a revision; existing instances stay pinned.");
            if ui.button("Publish") || enter {
                let path = self.path.clone();
                let name = self.published_name.clone();
                let mut published = None;
                self.transact(|doc| {
                    published = Some(doc.publish(&path, name.clone())?);
                    Ok(())
                });
                if let Some(rev) = published {
                    self.message(format!(
                        "Published '{}' revision {}",
                        name.trim(),
                        rev.revision
                    ));
                    ui.close_current_popup();
                }
            }
        });
    }

    fn graph_action(&mut self, action: Action) {
        let path = self.path.clone();
        match action {
            Action::BeginMove => {
                self.history.commit(&self.doc);
                self.history.begin(&self.doc);
            }
            Action::Move(ids, delta) => {
                if let Some((graph, _)) = self.doc.edit_scope(&path) {
                    for id in ids {
                        if let Some(node) = graph.nodes.get_mut(&id) {
                            node.position[0] += delta[0];
                            node.position[1] += delta[1];
                        }
                    }
                }
            }
            Action::EndMove => self.history.commit(&self.doc),
            Action::Inspect(id) => {
                self.history.commit(&self.doc);
                self.path.push(id);
            }
            Action::Connect { input, output } => self.transact(|doc| {
                let defs = doc.definitions.clone();
                let (graph, boundary) = doc.edit_scope(&path).ok_or("Graph is read-only")?;
                graph.connect_with_boundary(
                    input,
                    output,
                    &defs,
                    boundary.as_ref().map(|(ins, _)| &**ins),
                )
            }),
            Action::Disconnect(port) => self.transact(|doc| {
                let (graph, _) = doc.edit_scope(&path).ok_or("Graph is read-only")?;
                graph
                    .nodes
                    .get_mut(&port.node)
                    .ok_or("Node no longer exists")?
                    .inputs
                    .remove(&port.port);
                Ok(())
            }),
            Action::Delete(ids) => self.transact(|doc| {
                let (graph, boundary) = doc.edit_scope(&path).ok_or("Graph is read-only")?;
                if boundary.is_some_and(|(ins, outs)| {
                    ins.values()
                        .flatten()
                        .chain(outs.values())
                        .any(|p| ids.contains(&p.node))
                }) {
                    return Err(
                        "Cannot delete a node bound to the group interface. Ungroup it first."
                            .into(),
                    );
                }
                graph.remove(&ids);
                if path.is_empty() && doc.output.as_ref().is_some_and(|p| ids.contains(&p.node)) {
                    doc.output = None;
                }
                Ok(())
            }),
        }
    }

    fn entries(&self, query: &str) -> Vec<(String, PaletteEntry)> {
        let query = query.trim().to_lowercase();
        let builtins = NODES
            .iter()
            .map(|s| (s.title.to_owned(), PaletteEntry::Builtin(s.kind)));
        let published = self.doc.definitions.iter().rev().map(|d| {
            (
                format!(
                    "{}  (r{})##published-{}",
                    d.body.name, d.revision.revision, d.revision.id
                ),
                PaletteEntry::Published(d.revision.clone()),
            )
        });
        builtins
            .chain(published)
            .filter(|(name, _)| name.to_lowercase().contains(&query))
            .collect()
    }

    fn insert(&mut self, entry: PaletteEntry, at_cursor: bool) {
        let path = self.path.clone();
        let position = if at_cursor {
            self.view().insert_position
        } else {
            self.doc
                .scope(&path)
                .and_then(|(g, _)| {
                    g.nodes
                        .values()
                        .reduce(|a, b| if a.position[1] > b.position[1] { a } else { b })
                })
                .map_or([28.0, 30.0], |n| [n.position[0], n.position[1] + 175.0])
        };
        let mut added = None;
        self.transact(|doc| {
            let mut first_output = None;
            if let PaletteEntry::Published(rev) = &entry {
                first_output = doc
                    .definitions
                    .iter()
                    .find(|d| &d.revision == rev)
                    .and_then(|d| d.body.outputs.keys().next().cloned());
            }
            let (graph, _) = doc.edit_scope(&path).ok_or("Graph is read-only")?;
            let id = match entry {
                PaletteEntry::Builtin(kind) => {
                    first_output = Some("out".into());
                    graph.add(kind, position)
                }
                PaletteEntry::Published(revision) => {
                    let id = graph.add("published", position);
                    graph.nodes.get_mut(&id).unwrap().instance = Some(revision);
                    id
                }
            };
            if path.is_empty() && doc.output.is_none() {
                doc.output = first_output.map(|port| Port::new(id, port));
            }
            added = Some(id);
            Ok(())
        });
        if let Some(id) = added {
            self.view().selected = BTreeSet::from([id]);
        }
    }

    fn palette(&mut self, ui: &Ui) {
        ui.text_colored([0.35, 0.82, 0.72, 1.0], "BUILT-IN NODES");
        if !self.editable() {
            ui.text_disabled("Return to an editable graph to add nodes.");
        }
        let editable = self.editable();
        let mut published_header = false;
        for (name, entry) in self.entries("") {
            if !published_header && matches!(entry, PaletteEntry::Published(_)) {
                ui.separator();
                ui.text_colored([0.35, 0.82, 0.72, 1.0], "PUBLISHED NODES");
                published_header = true;
            }
            if ui.selectable_config(&name).disabled(!editable).build() {
                self.insert(entry, false);
            }
        }
    }

    fn properties(&mut self, ui: &Ui) {
        let editable = self.editable();
        let path = self.path.clone();
        let selection = &self.view().selected;
        if selection.len() != 1 {
            ui.text_disabled(if selection.is_empty() {
                "Select a node to edit its properties."
            } else {
                "Multiple nodes selected."
            });
            return;
        }
        let id = *selection.first().unwrap();
        let Some((graph, scope)) = self.doc.scope(&path) else {
            return;
        };
        let Some(node) = graph.nodes.get(&id).cloned() else {
            return;
        };
        let widget_id = format!("{path:?}/{id}");
        let _id = ui.push_id(&widget_id);
        let title = node.title(&self.doc.definitions);
        ui.text_colored([0.35, 0.82, 0.72, 1.0], title);
        ui.same_line();
        ui.text_disabled(format!("#{id}"));
        ui.separator();
        let outputs = node.output_names(&self.doc.definitions);
        if let Some(body) = node.composite(&self.doc.definitions) {
            ui.text_disabled(format!(
                "{} nodes / {} inputs / {} outputs",
                body.graph.nodes.len(),
                body.inputs.len(),
                body.outputs.len()
            ));
            if ui.button("Inspect graph") {
                self.graph_action(Action::Inspect(id));
                return;
            }
            if editable && node.kind == "group" {
                ui.same_line();
                if ui.button("Ungroup") {
                    let mut selected = None;
                    self.transact(|doc| {
                        selected = Some(patachon_core::ungroup(doc, &path, id)?);
                        Ok(())
                    });
                    if let Some(ids) = selected {
                        self.view().selected = ids;
                    }
                    return;
                }
            }
        }
        let slots = if node.kind == "layers" {
            let reserved = scope
                .into_iter()
                .flat_map(|b| b.inputs.values().flatten())
                .filter(|p| p.node == id)
                .map(|p| p.port.as_str());
            let names = node.input_names_with_reserved(&self.doc.definitions, reserved);
            names
                .into_iter()
                .rev()
                .skip(1)
                .filter_map(|name| layer_index(&name))
                .collect::<Vec<_>>()
        } else {
            Vec::new()
        };
        if editable && path.is_empty() {
            for port in &outputs {
                let p = Port::new(id, port);
                if self.doc.output.as_ref() == Some(&p) {
                    ui.text_disabled(format!("Material output: {port}"));
                } else if ui.small_button(format!("Set material output: {port}")) {
                    self.transact(|doc| {
                        doc.output = Some(p);
                        Ok(())
                    });
                }
            }
        }
        if !editable {
            ui.text_disabled("Published revisions cannot be edited.");
        }
        if let Some(s) = spec(&node.kind) {
            ui.with_disabled_if(!editable, || {
                for &(key, label, field) in s.fields {
                    self.field(ui, &path, id, key, label, field, node.params.get(key));
                }
                for slot in slots.into_iter().rev() {
                    let key = format!("opacity_{slot}");
                    self.field(
                        ui,
                        &path,
                        id,
                        &key,
                        &format!("Layer {slot} opacity"),
                        Field::Number(1.0, 0.0, 1.0),
                        node.params.get(&key),
                    );
                }
            });
        } else if node.composite(&self.doc.definitions).is_none() {
            ui.text_wrapped(
                "This node type or definition is not available. Its original data is retained.",
            );
        }
    }

    #[allow(clippy::too_many_arguments)]
    fn field(
        &mut self,
        ui: &Ui,
        path: &[Id],
        id: Id,
        key: &str,
        label: &str,
        field: Field,
        current: Option<&Value>,
    ) {
        let current = current.filter(|v| field.accepts(v));
        ui.set_next_item_width((ui.content_region_avail()[0] * 0.6).max(25.0));
        let value = match field {
            Field::Number(default, min, max) => {
                let mut v = current
                    .and_then(Value::as_f64)
                    .map_or(default, |v| v as f32);
                ui.slider_f32(label, &mut v, min, max)
                    .then(|| json!(v.clamp(min, max)))
            }
            Field::Choice(default, options) => {
                let mut index = current
                    .and_then(Value::as_str)
                    .and_then(|v| options.iter().position(|o| *o == v))
                    .unwrap_or(default);
                ui.combo_simple_string(label, &mut index, options)
                    .then(|| json!(options[index]))
            }
            Field::Color(default) => {
                let mut color = current.and_then(Value::as_array).map_or(default, |v| {
                    std::array::from_fn(|i| v[i].as_f64().unwrap() as f32)
                });
                ui.color_edit4(label, &mut color)
                    .then(|| json!(color.map(|c| c.clamp(0.0, 1.0))))
            }
        };
        if ui.is_item_activated() {
            self.history.commit(&self.doc);
            self.history.begin(&self.doc);
        }
        if let Some(value) = value
            && field.accepts(&value)
        {
            self.history.begin(&self.doc);
            if let Some((graph, _)) = self.doc.edit_scope(path)
                && let Some(node) = graph.nodes.get_mut(&id)
            {
                node.params.insert(key.into(), value);
                self.changed = true;
            }
            if !ui.is_item_active() {
                self.history.commit(&self.doc);
            }
        }
        if ui.is_item_deactivated() {
            self.history.commit(&self.doc);
        }
    }
}
