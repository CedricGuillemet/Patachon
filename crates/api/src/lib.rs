#![allow(clippy::missing_safety_doc)]
// Pointer, ownership, and thread contracts are published in patachon.h.

mod headless;
mod screenshot;

use image::{ImageEncoder, RgbaImage};
use patachon_core::options::Options;
use patachon_core::{Evaluation, Field, Id, Material, NODES, Port, layer_index, spec};
use patachon_render::{Mesh, Preview};
use serde_json::{Value, json};
use std::{
    cell::RefCell,
    collections::{BTreeMap, BTreeSet},
    ffi::{CStr, CString, c_char},
    panic::{AssertUnwindSafe, catch_unwind},
    path::{Path, PathBuf},
    ptr,
    sync::{
        Mutex,
        atomic::{AtomicU64, Ordering},
    },
};

type Result<T> = std::result::Result<T, String>;
static ID: AtomicU64 = AtomicU64::new(1);
static OPTIONS_WRITE: Mutex<()> = Mutex::new(());
thread_local! { static ERROR:RefCell<CString> = RefCell::new(CString::default()); }

pub struct PataGraph {
    material: Material,
    id: u64,
    generation: u64,
    base: PathBuf,
    warnings: Vec<String>,
    diagnostics: Vec<Value>,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct PataRect {
    pub left: f32,
    pub top: f32,
    pub right: f32,
    pub bottom: f32,
}
impl From<[f32; 4]> for PataRect {
    fn from([left, top, right, bottom]: [f32; 4]) -> Self {
        Self {
            left,
            top,
            right,
            bottom,
        }
    }
}

#[repr(C)]
pub struct PataBuffer {
    pub data: *mut u8,
    pub length: usize,
}

fn call<T>(failure: T, f: impl FnOnce() -> Result<T>) -> T {
    let result = catch_unwind(AssertUnwindSafe(f));
    let (value, error) = match result {
        Ok(Ok(value)) => (value, String::new()),
        Ok(Err(error)) => (failure, error),
        Err(panic) => (
            failure,
            format!(
                "Patachon panicked: {}",
                panic
                    .downcast_ref::<String>()
                    .map(String::as_str)
                    .or_else(|| panic.downcast_ref::<&str>().copied())
                    .unwrap_or("unknown failure")
            ),
        ),
    };
    ERROR.with(|s| *s.borrow_mut() = CString::new(error.replace('\0', " ")).unwrap());
    value
}

#[unsafe(no_mangle)]
pub extern "C" fn pata_last_error() -> *const c_char {
    ERROR.with(|s| s.borrow().as_ptr())
}

unsafe fn string<'a>(p: *const c_char) -> Result<&'a str> {
    if p.is_null() {
        return Err("Missing UTF-8 string".into());
    }
    unsafe { CStr::from_ptr(p) }
        .to_str()
        .map_err(|e| e.to_string())
}
unsafe fn graph<'a>(p: *mut PataGraph) -> Result<&'a mut PataGraph> {
    unsafe { p.as_mut() }.ok_or_else(|| "Missing graph".into())
}
unsafe fn write<T>(p: *mut T, val: T) -> Result<()> {
    if p.is_null() {
        return Err("Missing output pointer".into());
    }
    unsafe { p.write(val) };
    Ok(())
}
fn c_string(s: String) -> Result<*mut c_char> {
    Ok(CString::new(s).map_err(|e| e.to_string())?.into_raw())
}
fn status(f: impl FnOnce() -> Result<()>) -> i32 {
    call(0, || {
        f()?;
        Ok(1)
    })
}

#[unsafe(no_mangle)]
pub extern "C" fn pata_app_get_options_json() -> *mut c_char {
    call(ptr::null_mut(), || {
        let path = Options::path().map_err(|error| error.to_string())?;
        let options =
            Options::load(&path).map_err(|error| format!("{}: {error}", path.display()))?;
        c_string(serde_json::to_string(&options).map_err(|error| error.to_string())?)
    })
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn pata_app_set_options_json(patch: *const c_char) -> i32 {
    status(|| {
        let patch =
            serde_json::from_str(unsafe { string(patch)? }).map_err(|error| error.to_string())?;
        let _guard = OPTIONS_WRITE
            .lock()
            .unwrap_or_else(|error| error.into_inner());
        let path = Options::path().map_err(|error| error.to_string())?;
        Options::load(&path)
            .and_then(|options| options.patched(patch))
            .and_then(|options| options.save(&path))
            .map_err(|error| format!("{}: {error}", path.display()))
    })
}

#[unsafe(no_mangle)]
pub extern "C" fn pata_graph_create() -> *mut PataGraph {
    call(ptr::null_mut(), || {
        Ok(Box::into_raw(Box::new(PataGraph {
            material: Material::default(),
            id: ID.fetch_add(1, Ordering::Relaxed),
            generation: 0,
            base: std::env::current_dir().map_err(|e| e.to_string())?,
            warnings: Vec::new(),
            diagnostics: Vec::new(),
        })))
    })
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn pata_graph_destroy(p: *mut PataGraph) {
    if !p.is_null() {
        let graph = unsafe { Box::from_raw(p) };
        headless::remove_pipeline(graph.id);
    }
}
#[unsafe(no_mangle)]
pub unsafe extern "C" fn pata_string_free(p: *mut c_char) {
    if !p.is_null() {
        drop(unsafe { CString::from_raw(p) });
    }
}
#[unsafe(no_mangle)]
pub unsafe extern "C" fn pata_buffer_free(buffer: PataBuffer) {
    if !buffer.data.is_null() {
        drop(unsafe { Box::from_raw(ptr::slice_from_raw_parts_mut(buffer.data, buffer.length)) });
    }
}

impl PataGraph {
    fn load(&mut self, data: &str, base: PathBuf) -> Result<()> {
        let (material, warnings) = Material::from_json(data)?;
        self.material = material;
        self.warnings = warnings;
        self.base = base;
        self.generation = self.generation.wrapping_add(1);
        self.diagnostics.clear();
        Ok(())
    }

    fn render(
        &mut self,
        wanted: Option<Id>,
        capture_preview: bool,
    ) -> Result<BTreeMap<Id, RgbaImage>> {
        let plan = Evaluation::compile(&self.material)?;
        if plan.passes.is_empty() {
            self.diagnostics.clear();
            headless::remove_pipeline(self.id);
            return Ok(BTreeMap::new());
        }
        headless::with_pipeline((self.id, self.generation), |pipeline| {
            pipeline.update(
                &plan,
                Preview {
                    mesh: Mesh::Flat,
                    yaw: 0.0,
                    pitch: 0.0,
                    grid: false,
                    grid_color: patachon_render::DEFAULT_GRID_COLOR,
                    grid_fill_color: patachon_render::DEFAULT_GRID_FILL_COLOR,
                    grid_line_thickness: patachon_render::DEFAULT_GRID_LINE_THICKNESS,
                    height_scale: 0.0,
                    light: patachon_core::options::DirectionalLight::default(),
                    zoom: 1.0,
                },
                &self.base,
            )?;
            self.diagnostics = pipeline
                .diagnostics()
                .iter()
                .map(|d| {
                    json!({
                        "node":d.node,"message":d.message,"blocked":d.blocked
                    })
                })
                .collect();
            pipeline.prune(&plan);
            plan.previews
                .iter()
                .filter(|(path, key)| {
                    path.len() == 1
                        && wanted.is_none_or(|id| id == path[0])
                        && pipeline.preview(key).is_some()
                })
                .map(|(path, key)| {
                    let image = if capture_preview {
                        pipeline.read_preview_image(key)
                    } else {
                        pipeline.read_image(key)
                    }?;
                    Ok((path[0], image))
                })
                .collect()
        })
    }
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn pata_graph_load_json(
    p: *mut PataGraph,
    json: *const c_char,
    base: *const c_char,
) -> i32 {
    status(|| unsafe {
        let directory = if base.is_null() {
            std::env::current_dir().map_err(|e| e.to_string())?
        } else {
            PathBuf::from(string(base)?)
        };
        graph(p)?.load(string(json)?, directory)
    })
}
#[unsafe(no_mangle)]
pub unsafe extern "C" fn pata_graph_save_json(p: *mut PataGraph) -> *mut c_char {
    call(ptr::null_mut(), || {
        c_string(
            unsafe { graph(p)? }
                .material
                .to_json()
                .map_err(|e| e.to_string())?,
        )
    })
}
#[unsafe(no_mangle)]
pub unsafe extern "C" fn pata_graph_load_file(p: *mut PataGraph, path: *const c_char) -> i32 {
    status(|| unsafe {
        let path = std::path::absolute(string(path)?).map_err(|e| e.to_string())?;
        let json =
            std::fs::read_to_string(&path).map_err(|e| format!("{}: {e}", path.display()))?;
        let base = path.parent().unwrap_or(Path::new(".")).to_path_buf();
        graph(p)?.load(&json, base)
    })
}
#[unsafe(no_mangle)]
pub unsafe extern "C" fn pata_graph_save_file(p: *mut PataGraph, path: *const c_char) -> i32 {
    status(|| unsafe {
        let graph = graph(p)?;
        let path = string(path)?;
        let data = graph.material.to_json().map_err(|e| e.to_string())?;
        std::fs::write(path, data).map_err(|e| format!("{path}: {e}"))
    })
}

fn field_metadata(s: &patachon_core::NodeSpec, key: &str, label: &str, field: Field) -> Value {
    let mut result = json!({"name":key,"label":label,"help":s.parameter_help(key),"default":field.default_value()});
    result["type"] = json!(match field {
        Field::Number(_, min, max) => {
            result["min"] = json!(min);
            result["max"] = json!(max);
            "number"
        }
        Field::Choice(_, choices) => {
            result["choices"] = json!(choices);
            "choice"
        }
        Field::Color(_) => "rgba",
        Field::Color3(_) => "rgb",
        Field::Vector3(_) => {
            result["min"] = json!(-1.0);
            result["max"] = json!(1.0);
            "vector3"
        }
        Field::Text(_) => "text",
        Field::Boolean(_) => "boolean",
    });
    result
}

#[unsafe(no_mangle)]
pub extern "C" fn pata_nodes_json() -> *mut c_char {
    call(ptr::null_mut(), || {
        c_string(
            json!(NODES.iter().map(|s|json!({
        "type":s.kind,"title":s.title,"category":s.category,"help":s.help(),"inputs":s.inputs,"outputs":s.outputs(),
        "variable_inputs":s.kind=="layers"
    })).collect::<Vec<_>>())
            .to_string(),
        )
    })
}
#[unsafe(no_mangle)]
pub unsafe extern "C" fn pata_parameters_json(kind: *const c_char) -> *mut c_char {
    call(ptr::null_mut(), || {
        let item = spec(unsafe { string(kind)? }).ok_or("Unknown built-in node type")?;
        let mut fields: Vec<_> = item
            .fields
            .iter()
            .map(|&(key, label, field)| field_metadata(item, key, label, field))
            .collect();
        if item.kind == "layers" {
            let mut field = field_metadata(
                item,
                "opacity_N",
                "Layer opacity",
                Field::Number(1.0, 0.0, 1.0),
            );
            field["dynamic"] = json!(true);
            fields.push(field);
        }
        c_string(json!(fields).to_string())
    })
}
/// Exports material JSON files as a C OpenGL runtime; returns the report JSON.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn pata_export_code(
    paths_json: *const c_char,
    out_dir: *const c_char,
    size: u32,
) -> *mut c_char {
    call(ptr::null_mut(), || {
        let paths: Vec<std::path::PathBuf> =
            serde_json::from_str(unsafe { string(paths_json)? }).map_err(|e| e.to_string())?;
        let out_dir = std::path::PathBuf::from(unsafe { string(out_dir)? });
        let size = if size == 0 { 1024 } else { size };
        let report = headless::with_gl(|gl| {
            patachon_render::export_files(gl, &paths, &out_dir, size)
        })?;
        c_string(report.to_json().to_string())
    })
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn pata_graph_diagnostics_json(p: *mut PataGraph) -> *mut c_char {
    call(ptr::null_mut(), || {
        let p = unsafe { graph(p)? };
        c_string(json!({"warnings":p.warnings,"render":p.diagnostics}).to_string())
    })
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn pata_graph_add_node(
    p: *mut PataGraph,
    kind: *const c_char,
    x: f32,
    y: f32,
) -> u32 {
    call(0, || unsafe {
        let kind = string(kind)?;
        if !NODES.iter().any(|entry| entry.kind == kind) {
            return Err(format!("Unknown built-in node type: {kind}"));
        }
        if !x.is_finite() || !y.is_finite() || x.abs() > 1.0e7 || y.abs() > 1.0e7 {
            return Err("Position out of range".into());
        }
        Ok(graph(p)?.material.graph.add(kind, [x, y]))
    })
}
#[unsafe(no_mangle)]
pub unsafe extern "C" fn pata_graph_remove_node(p: *mut PataGraph, id: Id) -> i32 {
    status(|| {
        let doc = &mut unsafe { graph(p)? }.material;
        if !doc.graph.nodes.contains_key(&id) {
            return Err("Unknown node ID".into());
        }
        doc.graph.remove(&BTreeSet::from([id]));
        if doc.output.as_ref().is_some_and(|p| p.node == id) {
            doc.output = None;
        }
        Ok(())
    })
}
#[unsafe(no_mangle)]
pub unsafe extern "C" fn pata_graph_set_parameter(
    p: *mut PataGraph,
    id: Id,
    key: *const c_char,
    value: *const c_char,
) -> i32 {
    status(|| unsafe {
        let key = string(key)?;
        let value: Value = serde_json::from_str(string(value)?).map_err(|e| e.to_string())?;
        let node = graph(p)?
            .material
            .graph
            .nodes
            .get_mut(&id)
            .ok_or("Unknown node ID")?;
        let field = spec(&node.kind)
            .and_then(|s| s.fields.iter().find(|f| f.0 == key))
            .map(|f| f.2)
            .or_else(|| {
                (node.kind == "layers"
                    && key
                        .strip_prefix("opacity_")
                        .is_some_and(|n| layer_index(&format!("layer_{n}")).is_some()))
                .then_some(Field::Number(1.0, 0.0, 1.0))
            })
            .ok_or("Unknown parameter")?;
        if !field.accepts(&value) {
            return Err(format!("Invalid value for {key}"));
        }
        node.params.insert(key.into(), value);
        Ok(())
    })
}
#[unsafe(no_mangle)]
pub unsafe extern "C" fn pata_graph_connect(
    p: *mut PataGraph,
    source: Id,
    output: *const c_char,
    dest: Id,
    input: *const c_char,
) -> i32 {
    status(|| unsafe {
        let doc = &mut graph(p)?.material;
        doc.graph.connect(
            Port::new(dest, string(input)?),
            Port::new(source, string(output)?),
            &doc.definitions,
        )
    })
}
#[unsafe(no_mangle)]
pub unsafe extern "C" fn pata_graph_set_output(
    p: *mut PataGraph,
    id: Id,
    name: *const c_char,
) -> i32 {
    status(|| unsafe {
        let doc = &mut graph(p)?.material;
        if id == 0 {
            doc.output = None;
            return Ok(());
        }
        let port = string(name)?;
        if !doc.graph.nodes.get(&id).is_some_and(|n| {
            n.output_names(&doc.definitions)
                .iter()
                .any(|key| key == port)
        }) {
            return Err("Unknown output port".into());
        }
        doc.output = Some(Port::new(id, port));
        Ok(())
    })
}
#[unsafe(no_mangle)]
pub unsafe extern "C" fn pata_graph_bounds(p: *mut PataGraph, id: Id, out: *mut PataRect) -> i32 {
    status(|| unsafe {
        let doc = &graph(p)?.material;
        let b = if id == 0 {
            patachon_core::bounds(&doc.graph, &doc.definitions, None).unwrap_or([0.0; 4])
        } else {
            let n = doc.graph.nodes.get(&id).ok_or("Unknown node ID")?;
            let [x, y] = n.position;
            let [w, h] = patachon_core::card_size(n, &doc.definitions, None);
            [x, y, x + w, y + h]
        };
        write(out, b.into())
    })
}

fn png(image: RgbaImage, out: *mut PataBuffer) -> Result<()> {
    if out.is_null() {
        return Err("Missing output buffer pointer".into());
    }
    let mut bytes = Vec::new();
    image::codecs::png::PngEncoder::new(&mut bytes)
        .write_image(
            image.as_raw(),
            image.width(),
            image.height(),
            image::ExtendedColorType::Rgba8,
        )
        .map_err(|e| e.to_string())?;
    let boxed = bytes.into_boxed_slice();
    let length = boxed.len();
    unsafe {
        write(
            out,
            PataBuffer {
                data: Box::into_raw(boxed).cast(),
                length,
            },
        )
    }
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn pata_graph_node_png(
    p: *mut PataGraph,
    id: Id,
    out: *mut PataBuffer,
) -> i32 {
    status(|| {
        let graph = unsafe { graph(p)? };
        if !graph.material.graph.nodes.contains_key(&id) {
            return Err("Unknown node ID".into());
        }
        let image = graph.render(Some(id), false)?.remove(&id).ok_or(
            "Node output unavailable while evaluation is blocked, or the node has no output",
        )?;
        png(image, out)
    })
}
#[unsafe(no_mangle)]
pub unsafe extern "C" fn pata_graph_screenshot_png(
    p: *mut PataGraph,
    clip: *const PataRect,
    out: *mut PataBuffer,
) -> i32 {
    unsafe { pata_graph_screenshot_png_ex(p, clip, 1, out) }
}

/// # Safety
/// The graph and output pointers must be valid; clip may be null.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn pata_graph_screenshot_png_ex(
    p: *mut PataGraph,
    clip: *const PataRect,
    show_input_names: i32,
    out: *mut PataBuffer,
) -> i32 {
    status(|| {
        let graph = unsafe { graph(p)? };
        let clip = unsafe { clip.as_ref() }.map(|r| [r.left, r.top, r.right, r.bottom]);
        let outputs = graph.render(None, true)?;
        png(
            screenshot::picture(&graph.material, &outputs, clip, show_input_names != 0)?,
            out,
        )
    })
}
