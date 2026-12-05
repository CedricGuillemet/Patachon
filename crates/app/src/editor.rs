use dear_imgui_rs::{
    Condition, DockLayout, DockLayoutApply, DockSplit, Key, TextureId, Ui, WindowKey,
};
use patachon_core::{
    Address, Evaluation, Field, History, Id, Material, NODES, Port, Revision, layer_index, spec,
};
use patachon_graph::{Action, Canvas, GraphEditor};
use patachon_render::{Diagnostic, Mesh, Preview};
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

#[derive(Clone)]
enum PaletteEntry {
    Builtin(&'static str),
    Published(Revision),
}

#[derive(Clone, Copy)]
enum Discard {
    New,
    Open,
    Exit,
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
    yaw: f32,
    pitch: f32,
    grid: bool,
    orbit: bool,
    palette_mode: usize,
    request_publish: bool,
    discard: Option<Discard>,
    discard_popup: bool,
    pub exit: bool,
    reset_renderer: bool,
    anchor: Option<(Address, u8)>,
    script: Option<Address>,
    focus_script: bool,
    pub evaluation: Evaluation,
    changed: bool,
    log: Vec<String>,
    errors: Vec<Diagnostic>,
}

impl Editor {
    pub fn new() -> Self {
        let mut doc = Material::default();
        let base = doc.graph.add("solid", [8.0, 38.0]);
        let noise = doc.graph.add("noise", [8.0, 250.0]);
        let crest = doc.graph.add("interpolate", [227.0, 38.0]);
        let tint = doc.graph.add("solid", [8.0, 462.0]);
        let shape = doc.graph.add("shape", [227.0, 260.0]);
        let shadow = doc.graph.add("solid", [227.0, 472.0]);
        let top = doc.graph.add("interpolate", [437.0, 184.0]);
        for (dest, input, source) in [
            (crest, "a", base),
            (crest, "b", tint),
            (crest, "mask", noise),
            (top, "a", crest),
            (top, "b", shadow),
            (top, "mask", shape),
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
        doc.graph
            .nodes
            .get_mut(&shadow)
            .unwrap()
            .params
            .insert("color".into(), json!([0.025, 0.10, 0.28, 1.0]));
        doc.output = Some(Port::new(top, "out"));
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
            yaw: -0.22,
            pitch: 0.0,
            grid: false,
            orbit: false,
            palette_mode: 2,
            request_publish: false,
            discard: None,
            discard_popup: false,
            exit: false,
            reset_renderer: true,
            anchor: None,
            script: None,
            focus_script: false,
            evaluation: Evaluation::default(),
            changed: true,
            errors: Vec::new(),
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

    pub fn needs_render(&self) -> bool {
        self.changed
    }

    pub fn preview(&self) -> Preview {
        Preview {
            mesh: [Mesh::Plane, Mesh::Sphere, Mesh::Box, Mesh::Flat][self.mesh],
            yaw: self.yaw,
            pitch: self.pitch,
            grid: self.grid,
        }
    }

    pub fn take_renderer_reset(&mut self) -> bool {
        std::mem::take(&mut self.reset_renderer)
    }

    pub fn document_directory(&self) -> &std::path::Path {
        self.file
            .as_deref()
            .and_then(std::path::Path::parent)
            .unwrap_or_else(|| std::path::Path::new("."))
    }

    pub fn diagnostics(&mut self, messages: &[Diagnostic]) {
        self.errors = messages.to_vec();
    }

    pub fn message(&mut self, message: impl Into<String>) {
        if self.log.len() == 250 {
            self.log.remove(0);
        }
        self.log.push(message.into());
    }

    fn editable(&self) -> bool {
        self.editable_scope(&self.path)
    }

    fn editable_scope(&self, path: &[Id]) -> bool {
        let mut graph = &self.doc.graph;
        path.iter().all(|id| {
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
        self.script = None;
        self.anchor = None;
        self.changed = true;
        self.reset_renderer = true;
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
                if self.file.as_ref() != Some(&path) {
                    self.changed = true;
                }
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

    fn request(&mut self, action: Discard) {
        if self.doc == self.saved {
            self.perform(action);
        } else {
            self.discard_popup |= self.discard.is_none();
            self.discard = Some(action);
        }
    }

    fn perform(&mut self, action: Discard) {
        match action {
            Discard::New => self.reset(Material::default(), None),
            Discard::Open => self.open(),
            Discard::Exit => self.exit = true,
        }
    }

    pub fn request_close(&mut self) {
        self.request(Discard::Exit);
    }

    pub fn draw(
        &mut self,
        ui: &Ui,
        previews: &BTreeMap<Address, TextureId>,
        view: TextureId,
        thumbnails: &BTreeMap<&'static str, TextureId>,
    ) -> Result<(), String> {
        ui.main_menu_bar(|| {
            ui.menu("File", || {
                if ui.menu_item("New") {
                    self.request(Discard::New);
                }
                if ui.menu_item("Open...") {
                    self.request(Discard::Open);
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
                if ui.menu_item("Exit") {
                    self.request_close();
                }
            });
            ui.menu("Edit", || {
                if ui.menu_item("Undo") {
                    self.undo(false);
                }
                if ui.menu_item("Redo") {
                    self.undo(true);
                }
                ui.separator();
                ui.with_disabled_if(!self.editable(), || {
                    if ui.menu_item("Group Selection") {
                        self.group_selected();
                    }
                    if ui.menu_item("Publish...") {
                        self.published_name.clear();
                        self.request_publish = true;
                    }
                });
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
        if self.discard.is_none()
            && !ui.io().want_text_input()
            && (ui.io().key_ctrl() || ui.io().key_super())
        {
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
            if pressed(Key::O) {
                self.request(Discard::Open);
            }
            if pressed(Key::N) {
                self.request(Discard::New);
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
        ui.window(&palette).build(|| self.palette(ui, thumbnails));
        ui.window(&props).build(|| self.properties(ui, previews));
        ui.window(&preview).build(|| {
            ui.set_next_item_width(125.0);
            ui.combo_simple_string("Mesh", &mut self.mesh, &["Plane", "Sphere", "Box", "2D"]);
            ui.same_line();
            let mut toggle_grid = false;
            ui.with_disabled_if(self.mesh == 3, || {
                toggle_grid = ui.small_button(if self.grid { "Hide grid" } else { "Show grid" });
            });
            if toggle_grid {
                self.grid = !self.grid;
            }
            let [w, h] = ui.content_region_avail();
            let size = w.min(h);
            if size > 1.0 {
                let [x, y] = ui.cursor_pos();
                ui.set_cursor_pos([x + (w - size) * 0.5, y]);
                ui.image_config(view, [size, size])
                    .uv0([0.0, 1.0])
                    .uv1([1.0, 0.0])
                    .build();
                let left = dear_imgui_rs::MouseButton::Left;
                if ui.is_item_hovered() && ui.is_mouse_clicked(left) {
                    self.orbit = true;
                }
                self.orbit &= ui.is_mouse_down(left);
                if self.orbit && self.mesh != 3 {
                    let [dx, dy] = ui.io().mouse_delta();
                    self.yaw = (self.yaw + 0.008 * dx).rem_euclid(std::f32::consts::TAU);
                    self.pitch = (self.pitch + 0.008 * dy).rem_euclid(std::f32::consts::TAU);
                }
            }
        });
        ui.window(&log).build(|| {
            for entry in &self.errors {
                let _color =
                    ui.push_style_color(dear_imgui_rs::StyleColor::Text, [1.0, 0.37, 0.37, 1.0]);
                ui.text_wrapped(format!("Node {:?}: {}", entry.node, entry.message.trim()));
            }
            for entry in self.log.iter().rev() {
                ui.text_wrapped(entry);
            }
        });
        self.script_window(ui);
        if std::mem::take(&mut self.discard_popup) {
            ui.open_popup("Unsaved material");
        }
        ui.modal_popup("Unsaved material", || {
            ui.text("Save changes to the current material?");
            if ui.button("Save") {
                self.save(false);
                if self.doc == self.saved
                    && let Some(action) = self.discard.take()
                {
                    ui.close_current_popup();
                    self.perform(action);
                }
            }
            ui.same_line();
            if ui.button("Discard")
                && let Some(action) = self.discard.take()
            {
                ui.close_current_popup();
                self.perform(action);
            }
            ui.same_line();
            if ui.button("Cancel") || ui.is_key_pressed(Key::Escape) {
                self.discard = None;
                ui.close_current_popup();
            }
        });
        Ok(())
    }

    fn script_window(&mut self, ui: &Ui) {
        let Some(address) = self.script.clone() else {
            return;
        };
        let Some((&id, path)) = address.split_last() else {
            return;
        };
        let Some(node) = self
            .doc
            .scope(path)
            .and_then(|(g, _)| g.nodes.get(&id))
            .filter(|node| node.kind == "glsl")
        else {
            self.script = None;
            return;
        };
        let mut source = node
            .params
            .get("source")
            .and_then(Value::as_str)
            .filter(|s| !s.contains('\0'))
            .unwrap_or(patachon_core::DEFAULT_GLSL)
            .to_owned();
        let editable = self.editable_scope(path);
        let focus = std::mem::take(&mut self.focus_script);
        let mut open = true;
        ui.window("Script")
            .opened(&mut open)
            .size([550.0, 330.0], Condition::FirstUseEver)
            .focused(focus)
            .build(|| {
                ui.text(format!(
                    "GLSL node {address:?} — {}",
                    if editable {
                        "live compile"
                    } else {
                        "read only"
                    }
                ));
                let widget_id = format!("{address:?}");
                let _id = ui.push_id(&widget_id);
                let changed = crate::script::edit(ui, &mut source, editable);
                if ui.is_item_activated() && editable {
                    self.history.commit(&self.doc);
                    self.history.begin(&self.doc);
                }
                if changed && editable {
                    self.history.begin(&self.doc);
                    if let Some(target) = self
                        .doc
                        .edit_scope(path)
                        .and_then(|(g, _)| g.nodes.get_mut(&id))
                    {
                        target.params.insert("source".into(), json!(source));
                        self.changed = true;
                    }
                }
                if ui.is_item_deactivated() {
                    self.history.commit(&self.doc);
                }
            });
        if !open {
            self.history.commit(&self.doc);
            self.script = None;
        }
    }

    fn graph(&mut self, ui: &Ui, previews: &BTreeMap<Address, TextureId>) {
        if !self.path.is_empty() {
            if ui.small_button("< Back") {
                self.path.pop();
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
            ui.separator();
        }
        if std::mem::take(&mut self.request_publish) {
            ui.open_popup("Publish graph");
        }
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
        if let Some((index, position, link)) = result.drop
            && let Some((_, entry)) = self.entries("").into_iter().nth(index)
        {
            self.insert_at(entry, position, link);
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

    fn group_selected(&mut self) {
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
            Action::Rewire { from, to } => self.transact(|doc| {
                let defs = doc.definitions.clone();
                let (graph, boundary) = doc.edit_scope(&path).ok_or("Graph is read-only")?;
                graph.rewire(from, to, &defs, boundary.as_ref().map(|(ins, _)| &**ins))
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
                .map_or([28.0, 30.0], |n| [n.position[0], n.position[1] + 215.0])
        };
        self.insert_at(entry, position, None);
    }

    fn insert_at(&mut self, entry: PaletteEntry, position: [f32; 2], link: Option<Port>) {
        let path = self.path.clone();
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
            let defs = doc.definitions.clone();
            let (graph, boundary) = doc.edit_scope(&path).ok_or("Graph is read-only")?;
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
            if let Some(dest) = link
                && let Err(error) =
                    graph.splice(id, dest, &defs, boundary.as_ref().map(|(ins, _)| &**ins))
            {
                graph.nodes.remove(&id);
                return Err(error);
            }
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

    fn palette(&mut self, ui: &Ui, thumbnails: &BTreeMap<&'static str, TextureId>) {
        for (index, label) in ["Images", "Text", "Both"].into_iter().enumerate() {
            if index != 0 {
                ui.same_line();
            }
            let _active = (self.palette_mode == index).then(|| {
                ui.push_style_color(dear_imgui_rs::StyleColor::Button, [0.19, 0.39, 0.53, 1.0])
            });
            if ui.small_button(label) {
                self.palette_mode = index;
            }
        }
        ui.separator();
        if !self.editable() {
            ui.text_disabled("Return to an editable graph to add nodes.");
        }
        let editable = self.editable();
        let mut published_header = false;
        let mut column = 0;
        let width = ui.content_region_avail()[0].max(1.0);
        let gap = 4.0;
        let min_cell = if self.palette_mode == 1 { 100.0 } else { 72.0 };
        let columns = ((width + gap) / (min_cell + gap)).floor().max(1.0) as usize;
        let cell = ((width + gap) / columns as f32 - gap).floor().max(1.0);
        let inset = 3.0_f32.min(cell / 4.0);
        let thumb = (cell - 2.0 * inset).max(1.0);
        let text_height = ui.text_line_height();
        let height = match self.palette_mode {
            0 => cell,
            1 => text_height + 2.0 * inset,
            _ => cell + text_height + inset,
        };
        for (index, (name, entry)) in self.entries("").into_iter().enumerate() {
            if !published_header && matches!(entry, PaletteEntry::Published(_)) {
                ui.separator();
                ui.text_disabled("Published nodes");
                column = 0;
                published_header = true;
            }
            if column != 0 {
                ui.same_line_with_spacing(0.0, gap);
            }
            column = (column + 1) % columns;
            let _id = ui.push_id(index);
            let texture = match &entry {
                PaletteEntry::Builtin(kind) => thumbnails.get(kind).copied(),
                _ => None,
            };
            let label = name.split("##").next().unwrap_or(&name);
            let point = ui.cursor_screen_pos();
            let end = [point[0] + cell, point[1] + height];
            let clicked = ui.invisible_button("entry", [cell, height]) && editable;
            let hovered = ui.is_item_hovered();
            let image = texture.filter(|_| self.palette_mode != 1);
            {
                let draw = ui.get_window_draw_list();
                let _clip = draw.push_clip_rect(point, end, true);
                draw.add_rect(point, end, if hovered { 0xFF554032 } else { 0xFF302B25 })
                    .filled(true)
                    .build();
                if let Some(texture) = image {
                    draw.add_image(
                        texture,
                        [point[0] + inset, point[1] + inset],
                        [point[0] + inset + thumb, point[1] + inset + thumb],
                        [0.0, 0.0],
                        [1.0, 1.0],
                        u32::MAX,
                    );
                }
                if image.is_none() || self.palette_mode == 2 {
                    let label_width = ui.calc_text_size(label)[0];
                    draw.add_text(
                        [
                            point[0] + ((cell - label_width) * 0.5).max(inset),
                            point[1]
                                + if image.is_some() {
                                    cell
                                } else {
                                    (height - text_height) * 0.5
                                },
                        ],
                        u32::MAX,
                        label,
                    );
                }
            }
            if hovered {
                let help = match &entry {
                    PaletteEntry::Builtin(kind) => {
                        format!("{label}\n{}", spec(kind).unwrap().help())
                    }
                    PaletteEntry::Published(_) => label.into(),
                };
                ui.set_tooltip(help);
            }
            let mut dragging = false;
            if editable
                && let Some(_drag) = ui.drag_drop_source_config("PATA_NODE").begin_payload(index)
            {
                ui.text(label);
                dragging = true;
            }
            if clicked && !dragging {
                self.insert(entry, false);
            }
        }
    }

    fn properties(&mut self, ui: &Ui, previews: &BTreeMap<Address, TextureId>) {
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
        if ui.is_item_hovered()
            && let Some(s) = spec(&node.kind)
        {
            ui.set_tooltip(s.help());
        }
        ui.same_line();
        ui.text_disabled(format!("#{id}"));
        ui.separator();
        let outputs = node.output_names(&self.doc.definitions);
        let fields = child_fields(&node, scope);
        if let Some(body) = node.composite(&self.doc.definitions).cloned() {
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
                let mut name = body.name.clone();
                if ui
                    .input_text("Group name", &mut name)
                    .enter_returns_true(true)
                    .build()
                {
                    self.transact(|doc| {
                        let name = name.trim();
                        if name.is_empty() {
                            return Err("Group name cannot be empty".into());
                        }
                        let group = doc
                            .edit_scope(&path)
                            .and_then(|(g, _)| g.nodes.get_mut(&id))
                            .and_then(|n| n.group.as_mut())
                            .ok_or("Group no longer exists")?;
                        group.name = name.into();
                        Ok(())
                    });
                }
            }
        }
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
        let mut address = path.clone();
        address.push(id);
        if let Some(&texture) = previews.get(&address) {
            self.node_preview(ui, &address, &node, texture, editable);
        }
        if spec(&node.kind).is_some() {
            ui.with_disabled_if(!editable, || {
                for (key, label, field) in fields {
                    self.field(ui, &path, &node, &key, &label, field);
                }
            });
        } else if let Some(body) = node.group.as_deref() {
            let mut fields = Vec::new();
            collect_fields(body, &address, &mut fields);
            let promoted = fields
                .iter()
                .any(|(_, child, keys)| keys.iter().any(|(key, _, _)| child.pinned.contains(key)));
            ui.with_disabled_if(!editable, || {
                for (path, child, keys) in fields {
                    let Some(s) = spec(&child.kind) else {
                        continue;
                    };
                    let keys: Vec<_> = keys
                        .into_iter()
                        .filter(|(key, _, _)| !promoted || child.pinned.contains(key))
                        .collect();
                    if keys.is_empty() {
                        continue;
                    }
                    ui.separator();
                    ui.text_disabled(format!(
                        "{} #{}  {:?}",
                        s.title,
                        child.id,
                        &path[address.len()..]
                    ));
                    let scope_id = format!("{path:?}/{}", child.id);
                    let _id = ui.push_id(&scope_id);
                    for (key, label, field) in keys {
                        self.field(ui, &path, &child, &key, &label, field);
                    }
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
        node: &patachon_core::Node,
        key: &str,
        label: &str,
        field: Field,
    ) {
        let id = node.id;
        let _id = ui.push_id(key);
        let mut pinned = node.pinned.contains(key);
        if ui.checkbox("##pin", &mut pinned) {
            self.transact(|doc| {
                let node = doc
                    .edit_scope(path)
                    .and_then(|(g, _)| g.nodes.get_mut(&id))
                    .ok_or("Node no longer exists")?;
                if pinned {
                    node.pinned.insert(key.into());
                } else {
                    node.pinned.remove(key);
                }
                Ok(())
            });
        }
        if ui.is_item_hovered() {
            ui.set_tooltip("Show this parameter when its group is selected.");
        }
        ui.same_line();
        let current = node.params.get(key);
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
            Field::Color3(default) => {
                let mut color = current.and_then(Value::as_array).map_or(default, |v| {
                    std::array::from_fn(|i| v[i].as_f64().unwrap() as f32)
                });
                ui.color_edit3(label, &mut color)
                    .then(|| json!(color.map(|c| c.clamp(0.0, 1.0))))
            }
            Field::Vector3(default) => {
                let mut direction = current.and_then(Value::as_array).map_or(default, |v| {
                    std::array::from_fn(|i| v[i].as_f64().unwrap() as f32)
                });
                ui.input_float3(label, &mut direction)
                    .build()
                    .then(|| json!(direction.map(|c| c.clamp(-1.0, 1.0))))
            }
            Field::Boolean(default) => {
                let mut value = current.and_then(Value::as_bool).unwrap_or(default);
                ui.checkbox(label, &mut value).then(|| json!(value))
            }
            Field::Text(default) => {
                if node.kind == "glsl" {
                    if ui.small_button("Open Script") {
                        self.history.commit(&self.doc);
                        self.script = Some(path.iter().copied().chain([id]).collect());
                        self.focus_script = true;
                    }
                    ui.same_line();
                    ui.text_disabled(label);
                    if ui.is_item_hovered() {
                        ui.set_tooltip(spec("glsl").unwrap().parameter_help(key));
                    }
                    return;
                } else {
                    let mut text = current
                        .and_then(Value::as_str)
                        .unwrap_or(default)
                        .to_owned();
                    ui.input_text(label, &mut text).build().then(|| json!(text))
                }
            }
        };
        if ui.is_item_hovered()
            && let Some(s) = spec(&node.kind)
        {
            ui.set_tooltip(s.parameter_help(key));
        }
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
        if node.kind == "file"
            && key == "path"
            && ui.small_button("Browse...")
            && let Some(file) = rfd::FileDialog::new()
                .add_filter(
                    "Images",
                    &[
                        "png", "jpg", "jpeg", "bmp", "tga", "gif", "tif", "tiff", "webp",
                    ],
                )
                .pick_file()
        {
            let value = file
                .strip_prefix(self.document_directory())
                .unwrap_or(&file)
                .to_string_lossy()
                .into_owned();
            self.transact(|doc| {
                let node = doc
                    .edit_scope(path)
                    .and_then(|(g, _)| g.nodes.get_mut(&id))
                    .ok_or("Node no longer exists")?;
                node.params.insert(key.into(), json!(value));
                Ok(())
            });
        }
    }

    fn node_preview(
        &mut self,
        ui: &Ui,
        address: &[Id],
        node: &patachon_core::Node,
        texture: TextureId,
        editable: bool,
    ) {
        use dear_imgui_rs::MouseButton::Left;
        let avail = ui.content_region_avail()[0];
        let frame = avail.min(228.0);
        let size = frame - 8.0;
        if size < 32.0 {
            return;
        }
        let outer = ui.cursor_screen_pos();
        let start = [outer[0] + 4.0, outer[1] + 4.0];
        let end = [start[0] + size, start[1] + size];
        ui.invisible_button("##node-output", [frame, frame]);
        let draw = ui.get_window_draw_list();
        draw.add_rect(outer, [outer[0] + frame, outer[1] + frame], 0xFF606970_u32)
            .filled(true)
            .build();
        for y in 0..12 {
            for x in 0..12 {
                let edge = |x, y| {
                    [
                        start[0] + size * x as f32 / 12.0,
                        start[1] + size * y as f32 / 12.0,
                    ]
                };
                draw.add_rect(
                    edge(x, y),
                    edge(x + 1, y + 1),
                    if (x + y) % 2 == 0 {
                        0xFF56504A_u32
                    } else {
                        0xFF34312D_u32
                    },
                )
                .filled(true)
                .build();
            }
        }
        draw.add_image(texture, start, end, [0.0, 1.0], [1.0, 0.0], u32::MAX);
        if !editable
            || !matches!(
                node.kind.as_str(),
                "shape" | "transform" | "rectangle" | "sphere"
            )
        {
            return;
        }
        let number = |key: &str| {
            let Some(Field::Number(default, ..)) = spec(&node.kind)
                .and_then(|spec| spec.fields.iter().find(|f| f.0 == key).map(|f| f.2))
            else {
                unreachable!("No numeric anchor field {key}")
            };
            node.params
                .get(key)
                .and_then(Value::as_f64)
                .map_or(default, |v| v as f32)
        };
        let transform = node.kind == "transform";
        let origin = if transform { 0.5 } else { 0.0 };
        let x = number("x") + origin;
        let y = number("y") + origin;
        let (s, c) = if transform {
            number("angle").to_radians().sin_cos()
        } else {
            (0.0, 1.0)
        };
        let to_screen = |x: f32, y: f32| {
            [
                start[0] + (x * size).clamp(0.0, size),
                start[1] + ((1.0 - y) * size).clamp(0.0, size),
            ]
        };
        let mut points = vec![(0, to_screen(x, y))];
        if transform {
            let rotated = |u, v| to_screen(x + c * u - s * v, y + s * u + c * v);
            points.extend([
                (1, rotated(0.22 * number("scale_x"), 0.0)),
                (2, rotated(0.0, 0.22 * number("scale_y"))),
                (3, rotated(0.15, 0.15)),
            ]);
        } else if node.kind != "sphere" {
            let w = number("width") * 0.5;
            let h = number("height") * 0.5;
            points.extend([
                (1, to_screen(x + w, y)),
                (2, to_screen(x, y + h)),
                (3, to_screen(x + w, y + h)),
            ]);
        } else {
            points.push((1, to_screen(x + number("radius"), y)));
        }
        let mouse = ui.mouse_pos();
        let _clip = draw.push_clip_rect(outer, [outer[0] + frame, outer[1] + frame], true);
        for &(handle, pos) in &points {
            if handle != 0 {
                draw.add_line(points[0].1, pos, 0xCC49CFAF_u32).build();
            }
            let color = if transform && handle == 3 {
                0xFF49B6F9_u32
            } else {
                0xFF3ADEB6_u32
            };
            draw.add_circle(pos, 5.5, color).filled(true).build();
            draw.add_circle(pos, 5.5, 0xFF192533_u32)
                .thickness(1.5)
                .build();
        }
        if ui.is_mouse_clicked(Left)
            && ui.is_item_hovered()
            && let Some(&(handle, _)) = points
                .iter()
                .filter(|(_, p)| (p[0] - mouse[0]).hypot(p[1] - mouse[1]) < 10.0)
                .min_by(|a, b| {
                    ((a.1[0] - mouse[0]).hypot(a.1[1] - mouse[1]))
                        .total_cmp(&(b.1[0] - mouse[0]).hypot(b.1[1] - mouse[1]))
                })
        {
            self.history.commit(&self.doc);
            self.history.begin(&self.doc);
            self.anchor = Some((address.to_vec(), handle));
        }
        if let Some((path, handle)) = &self.anchor
            && path == address
        {
            if ui.is_mouse_down(Left) {
                let u = (mouse[0] - start[0]) / size;
                let v = 1.0 - (mouse[1] - start[1]) / size;
                let Some((&id, parent)) = address.split_last() else {
                    return;
                };
                if let Some(target) = self
                    .doc
                    .edit_scope(parent)
                    .and_then(|(g, _)| g.nodes.get_mut(&id))
                {
                    match (*handle, node.kind.as_str()) {
                        (0, _) => {
                            target
                                .params
                                .insert("x".into(), json!(u.clamp(0.0, 1.0) - origin));
                            target
                                .params
                                .insert("y".into(), json!(v.clamp(0.0, 1.0) - origin));
                        }
                        (1, "transform") => {
                            let scale = ((c * (u - x) + s * (v - y)) / 0.22).clamp(0.05, 4.0);
                            target.params.insert("scale_x".into(), json!(scale));
                        }
                        (2, "transform") => {
                            let scale = ((-s * (u - x) + c * (v - y)) / 0.22).clamp(0.05, 4.0);
                            target.params.insert("scale_y".into(), json!(scale));
                        }
                        (3, "transform") => {
                            let angle = ((v - y).atan2(u - x).to_degrees() + 135.0)
                                .rem_euclid(360.0)
                                - 180.0;
                            target.params.insert("angle".into(), json!(angle));
                        }
                        (_, "sphere") => {
                            target
                                .params
                                .insert("radius".into(), json!((u - x).abs().clamp(0.01, 0.75)));
                        }
                        (handle, _) => {
                            if handle & 1 != 0 {
                                target.params.insert(
                                    "width".into(),
                                    json!((2.0 * (u - x).abs()).clamp(0.01, 1.0)),
                                );
                            }
                            if handle & 2 != 0 {
                                target.params.insert(
                                    "height".into(),
                                    json!((2.0 * (v - y).abs()).clamp(0.01, 1.0)),
                                );
                            }
                        }
                    }
                    self.changed = true;
                }
            } else {
                self.anchor = None;
                self.history.commit(&self.doc);
            }
        }
    }
}

type NodeFields = Vec<(String, String, Field)>;

fn collect_fields(
    body: &patachon_core::Composite,
    path: &[Id],
    out: &mut Vec<(Address, patachon_core::Node, NodeFields)>,
) {
    for node in body.graph.nodes.values() {
        if spec(&node.kind).is_some() {
            out.push((path.to_vec(), node.clone(), child_fields(node, Some(body))));
        } else if let Some(group) = &node.group {
            let mut path = path.to_vec();
            path.push(node.id);
            collect_fields(group, &path, out);
        }
    }
}

fn child_fields(
    node: &patachon_core::Node,
    scope: Option<&patachon_core::Composite>,
) -> NodeFields {
    let mut fields: Vec<_> = spec(&node.kind)
        .into_iter()
        .flat_map(|s| s.fields)
        .map(|&(key, label, field)| (key.into(), label.into(), field))
        .collect();
    if node.kind == "layers" {
        let reserved = scope
            .into_iter()
            .flat_map(|body| body.inputs.values().flatten())
            .filter(|p| p.node == node.id)
            .map(|p| p.port.as_str());
        let mut names = node.input_names_with_reserved(&[], reserved);
        names.pop();
        fields.extend(
            names
                .iter()
                .filter_map(|name| layer_index(name))
                .map(|slot| {
                    (
                        format!("opacity_{slot}"),
                        format!("Layer {slot} opacity"),
                        Field::Number(1.0, 0.0, 1.0),
                    )
                }),
        );
    }
    fields
}
