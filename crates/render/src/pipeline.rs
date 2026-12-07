use glam::{Mat3, Mat4, Vec2, Vec3};
use glow::{
    Framebuffer as NativeFramebuffer, HasContext, Program as NativeProgram,
    Texture as NativeTexture,
};
use patachon_core::{
    Address, DirtyTracker, Evaluation, Field, MATERIAL_MAPS, Pass, QUAD_CORNERS, layer_port,
    layer_slots, spec,
};
use std::{
    cell::RefCell,
    collections::{BTreeMap, BTreeSet},
    path::{Path, PathBuf},
    rc::Rc,
};

pub const IMAGE_SIZE: u32 = 256;
pub use patachon_core::options::{
    DEFAULT_GRID_COLOR, DEFAULT_GRID_FILL_COLOR, DEFAULT_GRID_LINE_THICKNESS,
};
const SIZE: i32 = IMAGE_SIZE as i32;
const VIEW: i32 = 768;
const SHADOW_SIZE: i32 = 1024;

#[derive(Clone, Copy, PartialEq)]
pub struct Preview {
    pub mesh: Mesh,
    pub yaw: f32,
    pub pitch: f32,
    pub grid: bool,
    pub grid_color: [f32; 3],
    pub grid_fill_color: [f32; 3],
    pub grid_line_thickness: f32,
    pub height_scale: f32,
    pub light: patachon_core::options::DirectionalLight,
    pub zoom: f32,
}

#[derive(Clone)]
pub struct Diagnostic {
    pub node: Address,
    pub message: String,
    pub blocked: bool,
}

enum Asset {
    File {
        path: PathBuf,
        is_lut: bool,
        result: Result<Texture, String>,
    },
    Shader {
        source: String,
        program: Option<Program>,
        error: Option<String>,
    },
}

#[derive(Clone, Copy, PartialEq, Eq)]
pub enum Mesh {
    Plane,
    Sphere,
    Flat,
    Box,
    Suzanne,
    Imported,
}

struct Texture {
    gl: Rc<glow::Context>,
    name: NativeTexture,
    format: u32,
    width: i32,
    height: i32,
}

#[derive(Clone, Copy, Default)]
pub struct TextureStats {
    pub textures: usize,
    pub texture_bytes: u64,
    pub gpu_bytes: u64,
    pub targets: usize,
    pub pooled: usize,
    pub peak_targets: usize,
    pub reused_targets: usize,
}
impl Drop for Texture {
    fn drop(&mut self) {
        unsafe {
            self.gl.delete_texture(self.name);
        }
    }
}

struct MeshBuffer {
    gl: Rc<glow::Context>,
    vao: glow::VertexArray,
    vbo: glow::Buffer,
    count: i32,
}
impl Drop for MeshBuffer {
    fn drop(&mut self) {
        unsafe {
            self.gl.delete_buffer(self.vbo);
            self.gl.delete_vertex_array(self.vao);
        }
    }
}

struct Program {
    gl: Rc<glow::Context>,
    name: NativeProgram,
}
impl Drop for Program {
    fn drop(&mut self) {
        unsafe {
            self.gl.delete_program(self.name);
        }
    }
}

struct Framebuffer {
    gl: Rc<glow::Context>,
    name: NativeFramebuffer,
}
impl Drop for Framebuffer {
    fn drop(&mut self) {
        unsafe {
            self.gl.delete_framebuffer(self.name);
        }
    }
}

struct Depth {
    gl: Rc<glow::Context>,
    name: glow::Renderbuffer,
}
impl Drop for Depth {
    fn drop(&mut self) {
        unsafe {
            self.gl.delete_renderbuffer(self.name);
        }
    }
}

pub struct Pipeline {
    gl: Rc<glow::Context>,
    node_shader: Program,
    region_bounds_shader: Program,
    caustics_shader: Program,
    view_shader: Program,
    shadow_shader: Program,
    fbo: Framebuffer,
    preview_fbo: Framebuffer,
    view_fbo: Framebuffer,
    depth: Depth,
    shadow_fbo: Framebuffer,
    _shadow_depth: Depth,
    shadow: Texture,
    transparent: Texture,
    white: Texture,
    scratch: [Texture; 2],
    spectrum: [Texture; 2],
    extrema: Vec<(i32, Texture)>,
    view: Texture,
    quad: MeshBuffer,
    plane: MeshBuffer,
    sphere: MeshBuffer,
    cube: MeshBuffer,
    suzanne: Option<(MeshBuffer, Vec3)>,
    imported: Option<(MeshBuffer, Vec3)>,
    backdrop: Program,
    backdrop_mesh: MeshBuffer,
    thumbnails: BTreeMap<&'static str, Texture>,
    textures: BTreeMap<Address, Texture>,
    spare_targets: Vec<Texture>,
    node_previews: BTreeMap<Address, Texture>,
    surface_previews: BTreeMap<Address, Texture>,
    live_surfaces: BTreeSet<Address>,
    assets: BTreeMap<Address, Asset>,
    shader_retry: Option<Address>,
    diagnostics: Vec<Diagnostic>,
    broken: BTreeSet<Address>,
    dirty: DirtyTracker,
    view_maps: BTreeMap<&'static str, Address>,
    view_stamp: Option<(Option<Address>, Preview)>,
    size: i32,
    spectrum_size: i32,
    view_size: [i32; 2],
    peak_targets: usize,
    reused_targets: usize,
    recorder: RefCell<Option<crate::export::Recorder>>,
}

impl Pipeline {
    pub fn new(gl: Rc<glow::Context>) -> Result<Self, String> {
        unsafe {
            let node_shader = program(
                &gl,
                include_str!("fullscreen.vert"),
                include_str!("nodes.frag"),
            )?;
            let region_bounds_shader = program(
                &gl,
                include_str!("region_bounds.vert"),
                include_str!("region_bounds.frag"),
            )?;
            let caustics_shader = program(
                &gl,
                include_str!("caustics.vert"),
                include_str!("caustics.frag"),
            )?;
            let view_shader = program(&gl, include_str!("mesh.vert"), include_str!("mesh.frag"))?;
            let shadow_shader =
                program(&gl, include_str!("mesh.vert"), include_str!("shadow.frag"))?;
            let fbo = Framebuffer {
                name: gl.create_framebuffer()?,
                gl: gl.clone(),
            };
            let preview_fbo = Framebuffer {
                name: gl.create_framebuffer()?,
                gl: gl.clone(),
            };
            let view_fbo = Framebuffer {
                name: gl.create_framebuffer()?,
                gl: gl.clone(),
            };
            let depth = Depth {
                name: gl.create_renderbuffer()?,
                gl: gl.clone(),
            };
            gl.bind_renderbuffer(glow::RENDERBUFFER, Some(depth.name));
            gl.renderbuffer_storage(glow::RENDERBUFFER, glow::DEPTH_COMPONENT24, VIEW, VIEW);
            gl.bind_renderbuffer(glow::RENDERBUFFER, None);
            let view = texture(&gl, VIEW, None)?;
            gl.bind_framebuffer(glow::FRAMEBUFFER, Some(view_fbo.name));
            gl.framebuffer_renderbuffer(
                glow::FRAMEBUFFER,
                glow::DEPTH_ATTACHMENT,
                glow::RENDERBUFFER,
                Some(depth.name),
            );
            attach(&gl, view.name)?;
            gl.bind_framebuffer(glow::FRAMEBUFFER, None);
            let shadow_fbo = Framebuffer {
                name: gl.create_framebuffer()?,
                gl: gl.clone(),
            };
            let shadow_depth = Depth {
                name: gl.create_renderbuffer()?,
                gl: gl.clone(),
            };
            gl.bind_renderbuffer(glow::RENDERBUFFER, Some(shadow_depth.name));
            gl.renderbuffer_storage(
                glow::RENDERBUFFER,
                glow::DEPTH_COMPONENT24,
                SHADOW_SIZE,
                SHADOW_SIZE,
            );
            gl.bind_renderbuffer(glow::RENDERBUFFER, None);
            let shadow = texture(&gl, SHADOW_SIZE, None)?;
            gl.bind_texture(glow::TEXTURE_2D, Some(shadow.name));
            for parameter in [glow::TEXTURE_WRAP_S, glow::TEXTURE_WRAP_T] {
                gl.tex_parameter_i32(glow::TEXTURE_2D, parameter, glow::CLAMP_TO_EDGE as i32);
            }
            gl.bind_framebuffer(glow::FRAMEBUFFER, Some(shadow_fbo.name));
            gl.framebuffer_renderbuffer(
                glow::FRAMEBUFFER,
                glow::DEPTH_ATTACHMENT,
                glow::RENDERBUFFER,
                Some(shadow_depth.name),
            );
            attach(&gl, shadow.name)?;
            gl.bind_framebuffer(glow::FRAMEBUFFER, None);
            let transparent = texture(&gl, 1, Some(&[0, 0, 0, 0]))?;
            let white = texture(&gl, 1, Some(&[255, 255, 255, 255]))?;
            let scratch = [texture(&gl, SIZE, None)?, texture(&gl, SIZE, None)?];
            let spectrum = [
                rectangular_texture(&gl, SIZE, SIZE, None, glow::RGBA32F)?,
                rectangular_texture(&gl, SIZE, SIZE, None, glow::RGBA32F)?,
            ];
            let mut extrema = Vec::new();
            let mut extent = SIZE;
            loop {
                extent = (extent + 1) / 2;
                extrema.push((extent, texture(&gl, extent, None)?));
                if extent == 1 {
                    break;
                }
            }
            let quad = mesh(&gl, &quad(false))?;
            let plane = mesh(&gl, &plane())?;
            let sphere = mesh(&gl, &sphere())?;
            let cube = mesh(&gl, &cube())?;
            let backdrop = program(
                &gl,
                include_str!("mesh.vert"),
                include_str!("backdrop.frag"),
            )?;
            let backdrop_mesh = mesh(&gl, &cyclorama())?;
            Ok(Self {
                gl,
                node_shader,
                region_bounds_shader,
                caustics_shader,
                view_shader,
                shadow_shader,
                fbo,
                preview_fbo,
                view_fbo,
                depth,
                shadow_fbo,
                _shadow_depth: shadow_depth,
                shadow,
                transparent,
                white,
                scratch,
                spectrum,
                extrema,
                view,
                quad,
                plane,
                sphere,
                cube,
                suzanne: None,
                imported: None,
                backdrop,
                backdrop_mesh,
                thumbnails: BTreeMap::new(),
                textures: BTreeMap::new(),
                spare_targets: Vec::new(),
                node_previews: BTreeMap::new(),
                surface_previews: BTreeMap::new(),
                live_surfaces: BTreeSet::new(),
                assets: BTreeMap::new(),
                shader_retry: None,
                diagnostics: Vec::new(),
                broken: BTreeSet::new(),
                dirty: DirtyTracker::default(),
                view_maps: BTreeMap::new(),
                view_stamp: None,
                size: SIZE,
                spectrum_size: SIZE,
                view_size: [VIEW, VIEW],
                peak_targets: 0,
                reused_targets: 0,
                recorder: RefCell::new(None),
            })
        }
    }

    pub fn preview(&self, key: &[u32]) -> Option<NativeTexture> {
        if !self.broken.is_empty() && !self.broken.contains(key) {
            return None;
        }
        if self.live_surfaces.contains(key) {
            self.surface_previews.get(key).map(|t| t.name)
        } else {
            self.node_previews
                .get(key)
                .or_else(|| self.textures.get(key))
                .map(|t| t.name)
        }
    }

    pub fn view_texture(&self) -> NativeTexture {
        self.view.name
    }

    pub fn view_size(&self) -> [u32; 2] {
        self.view_size.map(|size| size as u32)
    }

    pub fn set_view_size(&mut self, size: [u32; 2]) -> Result<bool, String> {
        if self.view_size() == size {
            return Ok(false);
        }
        unsafe {
            let gl = &self.gl;
            let maximum =
                gl.get_parameter_i32(glow::MAX_TEXTURE_SIZE)
                    .min(gl.get_parameter_i32(glow::MAX_RENDERBUFFER_SIZE)) as u32;
            if size.iter().any(|&extent| extent == 0 || extent > maximum) {
                return Err(format!(
                    "Invalid preview dimensions {size:?}; device maximum is {maximum}"
                ));
            }
            let [width, height] = size.map(|extent| extent as i32);
            self.view = rectangular_texture(gl, width, height, None, glow::RGBA16F)?;
            gl.bind_renderbuffer(glow::RENDERBUFFER, Some(self.depth.name));
            gl.renderbuffer_storage(glow::RENDERBUFFER, glow::DEPTH_COMPONENT24, width, height);
            gl.bind_renderbuffer(glow::RENDERBUFFER, None);
            gl.bind_framebuffer(glow::FRAMEBUFFER, Some(self.view_fbo.name));
            let result = attach(gl, self.view.name);
            gl.bind_framebuffer(glow::FRAMEBUFFER, None);
            result?;
            self.view_size = [width, height];
            self.view_stamp = None;
        }
        Ok(true)
    }

    pub fn texture_stats(&self) -> TextureStats {
        let textures: Vec<_> = [&self.view, &self.shadow, &self.transparent, &self.white]
            .into_iter()
            .chain(self.scratch.iter())
            .chain(self.spectrum.iter())
            .chain(self.extrema.iter().map(|(_, texture)| texture))
            .chain(self.thumbnails.values())
            .chain(self.textures.values())
            .chain(self.spare_targets.iter())
            .chain(self.node_previews.values())
            .chain(self.surface_previews.values())
            .chain(self.assets.values().filter_map(|asset| match asset {
                Asset::File {
                    result: Ok(texture),
                    ..
                } => Some(texture),
                _ => None,
            }))
            .collect();
        let texture_bytes = textures
            .iter()
            .map(|texture| {
                let bytes = match texture.format {
                    glow::RGBA8 => 4,
                    glow::RGBA16 | glow::RGBA16F => 8,
                    glow::RGBA32F => 16,
                    _ => unreachable!("Unsupported texture storage format"),
                };
                texture.width as u64 * texture.height as u64 * bytes
            })
            .sum::<u64>();
        let meshes = [
            &self.quad,
            &self.plane,
            &self.sphere,
            &self.cube,
            &self.backdrop_mesh,
        ]
        .into_iter()
        .chain(self.suzanne.iter().map(|(mesh, _)| mesh))
        .chain(self.imported.iter().map(|(mesh, _)| mesh));
        let mesh_bytes = meshes
            .map(|mesh| mesh.count as u64 * std::mem::size_of::<[f32; 8]>() as u64)
            .sum::<u64>();
        let depth_bytes = (self.view_size[0] as u64 * self.view_size[1] as u64
            + SHADOW_SIZE as u64 * SHADOW_SIZE as u64)
            * 4;
        TextureStats {
            textures: textures.len(),
            texture_bytes,
            gpu_bytes: texture_bytes + mesh_bytes + depth_bytes,
            targets: self.textures.len(),
            pooled: self.spare_targets.len(),
            peak_targets: self.peak_targets,
            reused_targets: self.reused_targets,
        }
    }

    pub fn prune(&mut self, plan: &Evaluation) {
        let live: std::collections::BTreeSet<_> = plan.passes.iter().map(|p| &p.key).collect();
        self.textures.retain(|key, _| live.contains(key));
        let cards: BTreeSet<_> = plan.previews.values().collect();
        self.node_previews.retain(|key, _| cards.contains(key));
        self.surface_previews
            .retain(|key, _| self.live_surfaces.contains(key));
    }

    pub fn reset_document(&mut self) {
        self.peak_targets = 0;
        self.reused_targets = 0;
        self.assets.clear();
        self.textures.clear();
        self.node_previews.clear();
        self.surface_previews.clear();
        self.spare_targets.clear();
        self.shader_retry = None;
        self.dirty = DirtyTracker::default();
        self.view_stamp = None;
    }

    pub fn image_size(&self) -> u32 {
        self.size as u32
    }

    pub fn set_image_size(&mut self, size: u32) -> Result<(), String> {
        if ![256, 1024, 2048, 4096].contains(&size) {
            return Err("Texture size must be 256, 1024, 2048 or 4096".into());
        }
        if self.size == size as i32 {
            return Ok(());
        }
        let gl = &self.gl;
        let size = size as i32;
        unsafe {
            if gl.get_parameter_i32(glow::MAX_TEXTURE_SIZE) < size {
                return Err(format!("OpenGL device does not support {size}px textures"));
            }
            self.textures.clear();
            self.spare_targets.clear();
            self.surface_previews.clear();
            let scratch_format = if size > SIZE {
                glow::RGBA32F
            } else {
                glow::RGBA16F
            };
            let scratch = [
                rectangular_texture(gl, size, size, None, scratch_format)?,
                rectangular_texture(gl, size, size, None, scratch_format)?,
            ];
            let spectrum = [
                rectangular_texture(gl, 1, 1, None, glow::RGBA32F)?,
                rectangular_texture(gl, 1, 1, None, glow::RGBA32F)?,
            ];
            let mut extrema = Vec::new();
            let mut extent = size;
            loop {
                extent = (extent + 1) / 2;
                extrema.push((extent, texture(gl, extent, None)?));
                if extent == 1 {
                    break;
                }
            }
            self.scratch = scratch;
            self.spectrum = spectrum;
            self.spectrum_size = 1;
            self.extrema = extrema;
            self.size = size;
            self.dirty = DirtyTracker::default();
            self.view_stamp = None;
        }
        Ok(())
    }

    pub fn diagnostics(&self) -> &[Diagnostic] {
        &self.diagnostics
    }

    pub fn thumbnail(&mut self, kind: &'static str, png: &[u8]) -> Result<NativeTexture, String> {
        let rgba = image::load_from_memory_with_format(png, image::ImageFormat::Png)
            .map_err(|e| e.to_string())?
            .into_rgba8();
        let rgba = if rgba.width() == rgba.height() && rgba.width() <= 512 {
            rgba
        } else {
            image::imageops::resize(&rgba, 192, 192, image::imageops::FilterType::Triangle)
        };
        let texture = unsafe {
            rectangular_texture(
                &self.gl,
                rgba.width() as i32,
                rgba.height() as i32,
                Some(rgba.as_raw()),
                glow::RGBA8,
            )?
        };
        let name = texture.name;
        self.thumbnails.insert(kind, texture);
        Ok(name)
    }

    pub fn retry_shader(&mut self, key: Address) {
        self.shader_retry = Some(key);
    }

    pub fn load_preview_mesh(&mut self, path: &Path) -> Result<(), String> {
        let (vertices, center) = crate::import::import(Some(path))?;
        self.imported = Some((unsafe { mesh(&self.gl, &vertices)? }, center));
        self.view_stamp = None;
        Ok(())
    }

    pub fn update(&mut self, plan: &Evaluation, view: Preview, base: &Path) -> Result<(), String> {
        if view.mesh == Mesh::Suzanne && self.suzanne.is_none() {
            let (vertices, center) = crate::import::import(None)?;
            self.suzanne = Some((unsafe { mesh(&self.gl, &vertices)? }, center));
        }
        if self.update_assets(plan, base) {
            self.dirty = DirtyTracker::default();
        }
        if self.spectrum_size != self.size
            && plan.passes.iter().any(|p| p.kind == "normal_to_height")
        {
            self.spectrum = unsafe {
                [
                    rectangular_texture(&self.gl, self.size, self.size, None, glow::RGBA32F)?,
                    rectangular_texture(&self.gl, self.size, self.size, None, glow::RGBA32F)?,
                ]
            };
            self.spectrum_size = self.size;
        }
        let mut dirty = self.dirty.update(plan);
        if self.size > SIZE && !dirty.is_empty() {
            self.dirty = DirtyTracker::default();
            dirty = self.dirty.update(plan);
        }
        let was_blocked = !self.broken.is_empty();
        self.broken = self
            .diagnostics
            .iter()
            .filter(|d| d.blocked)
            .map(|d| d.node.clone())
            .collect();
        let blocked = !self.broken.is_empty();
        self.live_surfaces = if blocked {
            BTreeSet::new()
        } else {
            plan.passes
                .iter()
                .filter(|p| p.kind == "pbr")
                .map(|p| p.key.clone())
                .collect()
        };
        if blocked {
            self.dirty = DirtyTracker::default();
        }
        let output = (!blocked).then_some(plan.output.clone()).flatten();
        let view_maps = material_maps(plan, output.as_deref());
        let maps_changed = self.view_maps != view_maps;
        self.view_maps = view_maps;
        if self.size > SIZE
            && (maps_changed
                || output
                    .as_ref()
                    .is_some_and(|key| !self.textures.contains_key(key)))
        {
            self.dirty = DirtyTracker::default();
            dirty = self.dirty.update(plan);
        }
        let retained = self
            .view_maps
            .values()
            .chain(output.iter())
            .cloned()
            .collect();
        let releases = plan.texture_releases(&retained);
        let cards: BTreeSet<_> = plan.previews.values().collect();
        let mut pool = std::mem::take(&mut self.spare_targets);
        if !dirty.is_empty() || blocked {
            self.peak_targets = self.textures.len();
            self.reused_targets = 0;
        }
        let result = (|| unsafe {
            let gl = &self.gl;
            gl.disable(glow::BLEND);
            gl.disable(glow::SCISSOR_TEST);
            gl.disable(glow::CULL_FACE);
            gl.disable(glow::DEPTH_TEST);
            gl.bind_framebuffer(glow::FRAMEBUFFER, Some(self.fbo.name));
            gl.viewport(0, 0, self.size, self.size);
            gl.bind_vertex_array(Some(self.quad.vao));
            gl.use_program(Some(self.node_shader.name));
            self.reset_units();
            for (pass, released) in plan.passes.iter().zip(&releases) {
                if self.broken.contains(&pass.key) || (!blocked && dirty.contains(&pass.key)) {
                    if !self.textures.contains_key(&pass.key) {
                        let format = if self.size > SIZE
                            && (matches!(pass.kind.as_str(), "flood_fill" | "region_coordinates")
                                || matches!(pass.output, "uv" | "instances" | "position"))
                        {
                            glow::RGBA32F
                        } else {
                            glow::RGBA16F
                        };
                        let reuse = pool
                            .iter()
                            .position(|texture: &Texture| texture.format == format);
                        self.textures.insert(
                            pass.key.clone(),
                            match reuse {
                                Some(index) => {
                                    self.reused_targets += 1;
                                    pool.swap_remove(index)
                                }
                                None => {
                                    rectangular_texture(gl, self.size, self.size, None, format)?
                                }
                            },
                        );
                    }
                    self.peak_targets = self.peak_targets.max(self.textures.len());
                    let dest = self.textures[&pass.key].name;
                    if blocked {
                        self.draw_node(
                            dest,
                            11,
                            0,
                            [0.0; 4],
                            [0.0; 4],
                            &[self.transparent.name; 3],
                            false,
                        )?;
                    } else {
                        let sphere = if pass.kind == "pbr" {
                            if !self.surface_previews.contains_key(&pass.key) {
                                self.surface_previews.insert(
                                    pass.key.clone(),
                                    rectangular_texture(gl, SIZE, SIZE, None, glow::RGBA8)?,
                                );
                            }
                            Some(self.surface_previews[&pass.key].name)
                        } else {
                            None
                        };
                        self.render_pass(pass, dest, sphere)?;
                    }
                    if self.size > SIZE && cards.contains(&pass.key) && pass.kind != "pbr" {
                        if !self.node_previews.contains_key(&pass.key) {
                            self.node_previews.insert(
                                pass.key.clone(),
                                rectangular_texture(gl, SIZE, SIZE, None, glow::RGBA8)?,
                            );
                        }
                        self.downsample(dest, self.node_previews[&pass.key].name)?;
                    }
                }
                if self.size > SIZE && (!dirty.is_empty() || blocked) {
                    for key in released {
                        if let Some(texture) = self.textures.remove(key)
                            && pool
                                .iter()
                                .filter(|spare| spare.format == texture.format)
                                .count()
                                < 2
                        {
                            pool.push(texture);
                        }
                    }
                }
            }
            let stamp = (output.clone(), view);
            if self.view_stamp.as_ref() != Some(&stamp)
                || was_blocked != blocked
                || maps_changed
                || self.view_maps.values().any(|key| dirty.contains(key))
                || output.as_ref().is_some_and(|p| dirty.contains(p))
            {
                self.render_view(output.as_deref(), view);
                self.view_stamp = Some(stamp);
            }
            let status = gl.get_error();
            if status != glow::NO_ERROR {
                return Err(format!("OpenGL render error 0x{status:x}"));
            }
            Ok(())
        })();
        self.spare_targets = pool;
        unsafe {
            self.gl.bind_framebuffer(glow::FRAMEBUFFER, None);
            self.gl.disable(glow::DEPTH_TEST);
            self.gl.bind_vertex_array(None);
            self.gl.use_program(None);
        }
        if result.is_err() {
            self.dirty = DirtyTracker::default();
            self.view_stamp = None;
        }
        result
    }

    /// The OpenGL context this pipeline renders with.
    pub fn gl(&self) -> Rc<glow::Context> {
        self.gl.clone()
    }

    /// Compiles and links a throwaway program; used to validate exported shader sources.
    pub fn check_program(&self, vertex: &str, fragment: &str) -> Result<(), String> {
        unsafe { program(&self.gl, vertex, fragment).map(drop) }
    }

    fn rec(&self, f: impl FnOnce(&mut crate::export::Recorder)) {
        if let Some(recorder) = self.recorder.borrow_mut().as_mut() {
            f(recorder);
        }
    }

    fn read_raw(&self, texture: &Texture) -> Result<Vec<u8>, String> {
        let mut pixels = vec![0_u8; texture.width as usize * texture.height as usize * 4];
        unsafe {
            let gl = &self.gl;
            gl.bind_framebuffer(glow::FRAMEBUFFER, Some(self.fbo.name));
            let result = attach(gl, texture.name);
            if result.is_ok() {
                gl.read_pixels(
                    0,
                    0,
                    texture.width,
                    texture.height,
                    glow::RGBA,
                    glow::UNSIGNED_BYTE,
                    glow::PixelPackData::Slice(Some(&mut pixels)),
                );
            }
            gl.bind_framebuffer(glow::FRAMEBUFFER, None);
            result?;
        }
        Ok(pixels)
    }

    /// Evaluates every pass of `plan` from scratch at the current image size and records the
    /// GPU work so it can be replayed by the exported C runtime.
    pub fn record(
        &mut self,
        plan: &Evaluation,
        base: &Path,
    ) -> Result<crate::export::Recording, String> {
        use crate::export::{Format, Recorder};
        self.update_assets(plan, base);
        if let Some(d) = self.diagnostics.iter().find(|d| d.blocked) {
            return Err(format!("Node {:?}: {}", d.node, d.message));
        }
        let output = plan.output.clone().ok_or("The graph has no output node")?;
        if self.spectrum_size != self.size
            && plan.passes.iter().any(|p| p.kind == "normal_to_height")
        {
            self.spectrum = unsafe {
                [
                    rectangular_texture(&self.gl, self.size, self.size, None, glow::RGBA32F)?,
                    rectangular_texture(&self.gl, self.size, self.size, None, glow::RGBA32F)?,
                ]
            };
            self.spectrum_size = self.size;
        }
        let maps = material_maps(plan, Some(&output));
        let retained: BTreeSet<Address> = maps.values().cloned().chain([output.clone()]).collect();
        let releases = plan.texture_releases(&retained);
        let mut recorder = Recorder::default();
        recorder.register(self.transparent.name, 1, 1, Format::Half, Some(vec![0; 4]));
        recorder.register(self.white.name, 1, 1, Format::Half, Some(vec![255; 4]));
        for texture in self
            .scratch
            .iter()
            .chain(&self.spectrum)
            .chain(self.extrema.iter().map(|(_, t)| t))
        {
            recorder.register(
                texture.name,
                texture.width as u32,
                texture.height as u32,
                Format::of(texture.format),
                None,
            );
        }
        for asset in self.assets.values() {
            if let Asset::File {
                result: Ok(texture),
                ..
            } = asset
            {
                let data = self.read_raw(texture)?;
                recorder.register(
                    texture.name,
                    texture.width as u32,
                    texture.height as u32,
                    Format::of(texture.format),
                    Some(data),
                );
            }
        }
        *self.recorder.borrow_mut() = Some(recorder);
        let saved = std::mem::take(&mut self.textures);
        let result = (|| unsafe {
            let gl = &self.gl;
            gl.disable(glow::BLEND);
            gl.disable(glow::SCISSOR_TEST);
            gl.disable(glow::CULL_FACE);
            gl.disable(glow::DEPTH_TEST);
            gl.bind_framebuffer(glow::FRAMEBUFFER, Some(self.fbo.name));
            gl.viewport(0, 0, self.size, self.size);
            gl.bind_vertex_array(Some(self.quad.vao));
            gl.use_program(Some(self.node_shader.name));
            for (pass, released) in plan.passes.iter().zip(&releases) {
                let format = if self.size > SIZE
                    && (matches!(pass.kind.as_str(), "flood_fill" | "region_coordinates")
                        || matches!(pass.output, "uv" | "instances" | "position"))
                {
                    glow::RGBA32F
                } else {
                    glow::RGBA16F
                };
                let texture = rectangular_texture(gl, self.size, self.size, None, format)?;
                let dest = texture.name;
                self.rec(|r| {
                    r.register(
                        dest,
                        self.size as u32,
                        self.size as u32,
                        Format::of(format),
                        None,
                    );
                    r.kind = pass.kind.clone();
                });
                self.textures.insert(pass.key.clone(), texture);
                self.render_pass(pass, dest, None)?;
                for key in released {
                    self.textures.remove(key);
                }
            }
            let status = gl.get_error();
            if status != glow::NO_ERROR {
                return Err(format!("OpenGL render error 0x{status:x}"));
            }
            let mut outputs = vec![(String::new(), self.textures[&output].name)];
            for (name, key) in &maps {
                if *key != output {
                    outputs.push((name.to_string(), self.textures[key].name));
                }
            }
            let reference = self.read_texture(outputs[0].1, self.size)?;
            Ok((outputs, reference))
        })();
        let recorder = self.recorder.borrow_mut().take().unwrap();
        self.textures = saved;
        self.dirty = DirtyTracker::default();
        self.view_stamp = None;
        unsafe {
            self.gl.bind_framebuffer(glow::FRAMEBUFFER, None);
            self.gl.bind_vertex_array(None);
            self.gl.use_program(None);
        }
        let (outputs, reference) = result?;
        recorder.finish(self.size as u32, outputs, reference)
    }

    pub fn read_image(&self, key: &[u32]) -> Result<image::RgbaImage, String> {
        let texture = self
            .preview(key)
            .and_then(|_| self.textures.get(key))
            .map(|t| t.name)
            .ok_or("Node output unavailable while evaluation is blocked")?;
        self.read_texture(texture, self.size)
    }

    pub fn read_preview_image(&self, key: &[u32]) -> Result<image::RgbaImage, String> {
        let texture = self
            .preview(key)
            .ok_or("Node output unavailable while evaluation is blocked")?;
        let size =
            if self.surface_previews.contains_key(key) || self.node_previews.contains_key(key) {
                SIZE
            } else {
                self.size
            };
        self.read_texture(texture, size)
    }

    pub fn read_view_image(&self) -> Result<image::RgbaImage, String> {
        self.read_texture_rect(self.view.name, self.view_size)
    }

    fn downsample(&self, source: NativeTexture, dest: NativeTexture) -> Result<(), String> {
        unsafe {
            let gl = &self.gl;
            gl.bind_framebuffer(glow::FRAMEBUFFER, Some(self.fbo.name));
            attach(gl, source)?;
            gl.bind_framebuffer(glow::FRAMEBUFFER, Some(self.preview_fbo.name));
            attach(gl, dest)?;
            gl.bind_framebuffer(glow::READ_FRAMEBUFFER, Some(self.fbo.name));
            gl.bind_framebuffer(glow::DRAW_FRAMEBUFFER, Some(self.preview_fbo.name));
            gl.blit_framebuffer(
                0,
                0,
                self.size,
                self.size,
                0,
                0,
                SIZE,
                SIZE,
                glow::COLOR_BUFFER_BIT,
                glow::LINEAR,
            );
            gl.bind_framebuffer(glow::FRAMEBUFFER, Some(self.fbo.name));
            attach(gl, source)?;
        }
        Ok(())
    }

    fn read_texture(&self, texture: NativeTexture, size: i32) -> Result<image::RgbaImage, String> {
        self.read_texture_rect(texture, [size, size])
    }

    fn read_texture_rect(
        &self,
        texture: NativeTexture,
        [width, height]: [i32; 2],
    ) -> Result<image::RgbaImage, String> {
        let mut pixels = vec![0_u8; width as usize * height as usize * 4];
        unsafe {
            let gl = &self.gl;
            gl.bind_framebuffer(glow::FRAMEBUFFER, Some(self.fbo.name));
            let result = attach(gl, texture);
            if result.is_ok() {
                gl.read_pixels(
                    0,
                    0,
                    width,
                    height,
                    glow::RGBA,
                    glow::UNSIGNED_BYTE,
                    glow::PixelPackData::Slice(Some(&mut pixels)),
                );
            }
            gl.bind_framebuffer(glow::FRAMEBUFFER, None);
            result?;
        }
        let mut image = image::RgbaImage::from_raw(width as u32, height as u32, pixels)
            .ok_or("Invalid texture dimensions")?;
        image::imageops::flip_vertical_in_place(&mut image);
        Ok(image)
    }

    fn update_assets(&mut self, plan: &Evaluation, base: &Path) -> bool {
        let mut files_changed = false;
        let retry = self.shader_retry.take();
        let live: BTreeSet<_> = plan
            .passes
            .iter()
            .filter(|p| matches!(p.kind.as_str(), "glsl" | "file" | "hald_clut"))
            .map(|p| &p.key)
            .collect();
        self.assets.retain(|key, _| live.contains(key));
        self.diagnostics.clear();
        for pass in &plan.passes {
            if matches!(pass.kind.as_str(), "file" | "hald_clut") {
                let is_lut = pass.kind == "hald_clut";
                let path = value(pass, "path")
                    .and_then(|v| v.as_str())
                    .unwrap_or_default();
                if path.is_empty() {
                    self.assets.remove(&pass.key);
                    continue;
                }
                let path = base.join(path);
                if !matches!(self.assets.get(&pass.key), Some(Asset::File { path: old, is_lut: old_kind, .. }) if old == &path && *old_kind == is_lut)
                {
                    let result = if is_lut {
                        load_hald(&self.gl, &path)
                    } else {
                        load_file(&self.gl, &path)
                    };
                    self.assets.insert(
                        pass.key.clone(),
                        Asset::File {
                            path,
                            is_lut,
                            result,
                        },
                    );
                    files_changed = true;
                }
                if let Some(Asset::File {
                    result: Err(error), ..
                }) = self.assets.get(&pass.key)
                {
                    self.diagnostics.push(Diagnostic {
                        node: pass.key.clone(),
                        message: error.clone(),
                        blocked: true,
                    });
                }
            } else if pass.kind == "glsl" {
                let source = value(pass, "source")
                    .and_then(|v| v.as_str())
                    .unwrap_or(patachon_core::DEFAULT_GLSL);
                if retry.as_ref() == Some(&pass.key)
                    || !matches!(self.assets.get(&pass.key), Some(Asset::Shader { source: old, .. }) if old == source)
                {
                    let previous = match self.assets.remove(&pass.key) {
                        Some(Asset::Shader { program, .. }) => program,
                        _ => None,
                    };
                    let fragment = format!(
                        "#version 330 core\nin vec2 uv;\nout vec4 color;\nuniform sampler2D input_a,input_b,input_c;\nuniform vec2 resolution;\n#line 1\n{source}\n#line 1 1\nvoid main() {{ color=material(uv); }}"
                    );
                    let result =
                        unsafe { program(&self.gl, include_str!("fullscreen.vert"), &fragment) };
                    let (program, error) = match result {
                        Ok(p) => {
                            files_changed |= retry.as_ref() == Some(&pass.key);
                            (Some(p), None)
                        }
                        Err(error) => (previous, Some(error)),
                    };
                    self.assets.insert(
                        pass.key.clone(),
                        Asset::Shader {
                            source: source.into(),
                            program,
                            error,
                        },
                    );
                }
                if let Some(Asset::Shader {
                    program,
                    error: Some(error),
                    ..
                }) = self.assets.get(&pass.key)
                {
                    self.diagnostics.push(Diagnostic {
                        node: pass.key.clone(),
                        message: error.clone(),
                        blocked: program.is_none(),
                    });
                }
            }
        }
        files_changed
    }

    unsafe fn render_pass(
        &self,
        pass: &Pass,
        dest: NativeTexture,
        sphere: Option<NativeTexture>,
    ) -> Result<(), String> {
        let n = |name| match field(pass, name) {
            Some(Field::Number(default, ..)) => value(pass, name)
                .and_then(|v| v.as_f64())
                .map_or(default, |v| v as f32),
            _ => unreachable!("Missing numeric field {name}"),
        };
        let choice = |name| match field(pass, name) {
            Some(Field::Choice(default, names)) => value(pass, name)
                .and_then(|v| v.as_str())
                .and_then(|v| names.iter().position(|name| *name == v))
                .unwrap_or(default) as i32,
            _ => unreachable!("Missing choice field {name}"),
        };
        let empty = self.transparent.name;
        let input = |name: &str| {
            pass.inputs
                .get(name)
                .and_then(|p| self.textures.get(p))
                .map_or(empty, |t| t.name)
        };
        let draw = |dest, op, mode, p, q, sources: [NativeTexture; 3], mask| unsafe {
            self.draw_node(dest, op, mode, p, q, &sources, mask)
        };
        let z = [0.0; 4];
        let blank = [empty; 3];
        let surface_params = |values: &[[f32; 4]]| unsafe {
            self.rec(|r| r.surface(values));
            let loc = self
                .gl
                .get_uniform_location(self.node_shader.name, "surface[0]");
            self.gl
                .uniform_4_f32_slice(loc.as_ref(), values.as_flattened());
        };
        let blur_axis = |target, source, mode, radius, x, y| {
            draw(
                target,
                6,
                mode,
                [radius, x, y, 0.0],
                z,
                [source, empty, empty],
                false,
            )
        };
        match pass.kind.as_str() {
            "flood_fill" => {
                if !pass.inputs.contains_key("in") {
                    return draw(dest, 2, 0, z, z, blank, false);
                }
                self.flood_labels(dest, input("in"), n("threshold"), choice("connectivity"))
            }
            "region_color" => draw(
                dest,
                53,
                choice("mode"),
                [
                    self.size as f32,
                    n("seed").round(),
                    n("bias"),
                    n("variation"),
                ],
                z,
                [input("labels"), input("reference"), empty],
                pass.inputs.contains_key("reference"),
            ),
            "region_index" => {
                if !pass.inputs.contains_key("labels") {
                    return draw(dest, 2, 0, z, z, blank, false);
                }
                let source = input("labels");
                draw(
                    self.scratch[0].name,
                    55,
                    0,
                    z,
                    z,
                    [source, empty, empty],
                    false,
                )?;
                let mut current = 0;
                let mut stride = 1;
                while stride < self.size * self.size {
                    let next = current ^ 1;
                    draw(
                        self.scratch[next].name,
                        55,
                        1,
                        [stride as f32, 0.0, 0.0, 0.0],
                        z,
                        [self.scratch[current].name, empty, empty],
                        false,
                    )?;
                    current = next;
                    stride *= 2;
                }
                draw(
                    dest,
                    55,
                    2 + choice("mode"),
                    z,
                    z,
                    [source, self.scratch[current].name, empty],
                    false,
                )
            }
            "region_coordinates" | "region_mapper" => {
                if !pass.inputs.contains_key("labels") {
                    return draw(dest, 2, 0, z, z, blank, false);
                }
                let source = input("labels");
                let bounds = self.collect_region_bounds(source)?;
                let mapper = pass.kind == "region_mapper";
                draw(
                    dest,
                    54,
                    if mapper { 6 } else { choice("mode") },
                    [
                        self.size as f32,
                        n("seed").round(),
                        n("angle").to_radians(),
                        n("variation").to_radians(),
                    ],
                    [if mapper { n("scale") } else { 1.0 }, 0.0, 0.0, 0.0],
                    [source, bounds, input("pattern")],
                    false,
                )
            }
            "volume_noise" | "volume_cells" => {
                let [sx, sy, sz] = color(pass, "size", [1.0; 3]);
                let [ox, oy, oz] = color(pass, "offset", [0.0; 3]);
                let cellular = pass.kind == "volume_cells";
                let metric = if cellular {
                    choice("metric") as f32
                } else {
                    0.0
                };
                let invert = value(pass, "invert")
                    .and_then(|v| v.as_bool())
                    .unwrap_or(false);
                surface_params(&[[sx, sy, sz, metric], [ox, oy, oz, f32::from(invert)]]);
                draw(
                    dest,
                    if cellular { 45 } else { 44 },
                    choice(if cellular { "style" } else { "basis" }),
                    [
                        n("scale"),
                        n("seed").round(),
                        n("slice"),
                        n("octaves").round(),
                    ],
                    [
                        n("gain"),
                        n("lacunarity"),
                        if cellular { n("jitter") } else { 0.0 },
                        if cellular { n("border") } else { 0.0 },
                    ],
                    [input("position"), empty, empty],
                    pass.inputs.contains_key("position"),
                )
            }
            "volume_gradient" => {
                let [x, y, z] = color(pass, "start", [0.0; 3]);
                let [end_x, end_y, end_z] = color(pass, "end", [1.0; 3]);
                draw(
                    dest,
                    46,
                    0,
                    [x, y, z, n("slice")],
                    [end_x, end_y, end_z, n("contrast")],
                    [input("position"), empty, empty],
                    pass.inputs.contains_key("position"),
                )
            }
            "volume_mask" => {
                let [x, y, z] = color(pass, "center", [0.5; 3]);
                surface_params(&[[
                    n("rotation_x").to_radians(),
                    n("rotation_y").to_radians(),
                    n("rotation_z").to_radians(),
                    0.0,
                ]]);
                draw(
                    dest,
                    46,
                    1 + choice("shape"),
                    [x, y, z, n("slice")],
                    [n("radius_x"), n("radius_y"), n("radius_z"), n("feather")],
                    [input("position"), empty, empty],
                    pass.inputs.contains_key("position"),
                )
            }
            "auto_levels" | "min_max" => {
                let auto = pass.kind == "auto_levels";
                let source = input("in");
                let stats = if pass.inputs.contains_key("in") {
                    self.reduce_texture(source, 40, [0.0; 4])?
                } else {
                    empty
                };
                draw(
                    dest,
                    40,
                    if auto {
                        4
                    } else if pass.output == "max" {
                        3
                    } else {
                        2
                    },
                    z,
                    z,
                    [source, stats, empty],
                    false,
                )
            }
            "mask_distance" | "bevel" => {
                let field = self.mask_distance(input("in"), n("threshold"), false)?;
                if pass.kind == "mask_distance" {
                    draw(
                        dest,
                        41,
                        2,
                        [n("radius"), 0.0, 0.0, 0.0],
                        z,
                        [field, empty, empty],
                        false,
                    )
                } else {
                    draw(
                        dest,
                        41,
                        if pass.output == "normal" { 4 } else { 3 },
                        [
                            n("width"),
                            n("strength"),
                            choice("profile") as f32,
                            choice("format") as f32,
                        ],
                        z,
                        [field, input("curve"), empty],
                        pass.inputs.contains_key("curve"),
                    )
                }
            }
            "mosaic_warp" => {
                let source = input("in");
                let driver = if pass.inputs.contains_key("driver") {
                    input("driver")
                } else {
                    source
                };
                draw(
                    dest,
                    97,
                    0,
                    [n("radius"), n("steps"), n("strength"), 0.0],
                    z,
                    [source, driver, empty],
                    false,
                )
            }
            "shadow_mask" => {
                let field = self.mask_distance(input("in"), n("threshold"), false)?;
                let angle = n("angle").to_radians();
                let distance = n("distance");
                draw(
                    dest,
                    94,
                    0,
                    [
                        (distance * angle.cos()).round(),
                        (distance * angle.sin()).round(),
                        n("softness"),
                        0.0,
                    ],
                    z,
                    [field, empty, empty],
                    false,
                )
            }
            "shape_effect" => {
                let source = input("in");
                let alpha = choice("source") == 1;
                let field = self.mask_distance(source, n("threshold"), alpha)?;
                let [r, g, b] = color(pass, "effect_color", [0.0; 3]);
                let [fr, fg, fb] = color(pass, "fill_color", [1.0; 3]);
                surface_params(&[[r, g, b, 0.0], [fr, fg, fb, 0.0]]);
                draw(
                    dest,
                    47,
                    choice("mode"),
                    [
                        n("radius"),
                        n("opacity"),
                        n("spread"),
                        f32::from(value(pass, "inner").and_then(|v| v.as_bool()) == Some(true)),
                    ],
                    [
                        n("offset_x").round(),
                        n("offset_y").round(),
                        f32::from(alpha),
                        0.0,
                    ],
                    [field, source, empty],
                    false,
                )
            }
            "radial_blur" => draw(
                dest,
                48,
                choice("mode"),
                [
                    n("center_x"),
                    n("center_y"),
                    n("angle").to_radians(),
                    n("zoom"),
                ],
                [n("samples").round(), 0.0, 0.0, 0.0],
                [input("in"), empty, empty],
                false,
            ),
            "anisotropic_blur" => {
                let (samples, blades) = if choice("quality") == 0 {
                    (3.0, 6.0)
                } else {
                    (10.0, 8.0)
                };
                draw(
                    dest,
                    38,
                    1,
                    [n("radius"), n("angle").to_radians(), n("anisotropy"), 0.0],
                    [samples, blades, 0.0, 0.0],
                    [input("in"), empty, empty],
                    false,
                )
            }
            "multi_directional_warp" => draw(
                dest,
                50,
                choice("mode"),
                [
                    n("strength"),
                    n("angle").to_radians(),
                    (1 << choice("axes")) as f32,
                    0.0,
                ],
                z,
                [input("in"), input("intensity_map"), empty],
                pass.inputs.contains_key("intensity_map"),
            ),
            "height_blend" => draw(
                dest,
                49,
                i32::from(pass.output == "mask"),
                [n("offset"), n("softness"), n("opacity"), 0.0],
                z,
                [input("bottom"), input("top"), input("mask")],
                pass.inputs.contains_key("mask"),
            ),
            "gradient_map" => {
                let [lr, lg, lb] = color(pass, "low", [0.04, 0.06, 0.14]);
                let [mr, mg, mb] = color(pass, "middle", [0.28, 0.38, 0.68]);
                let [hr, hg, hb] = color(pass, "high", [1.0, 0.86, 0.62]);
                surface_params(&[[lr, lg, lb, 0.0], [mr, mg, mb, 0.0], [hr, hg, hb, 0.0]]);
                draw(
                    dest,
                    51,
                    choice("space"),
                    [n("midpoint"), 0.0, 0.0, 0.0],
                    z,
                    [input("in"), input("ramp"), empty],
                    pass.inputs.contains_key("ramp"),
                )
            }
            "lighting_cancel" | "height_frequencies" | "highpass" => {
                let radius = n("radius");
                let source = input("in");
                let low = if radius >= 0.5 {
                    let horizontal = self.scratch[0].name;
                    let vertical = self.scratch[1].name;
                    blur_axis(horizontal, source, 1, radius, 1.0, 0.0)?;
                    blur_axis(vertical, horizontal, 1, radius, 0.0, 1.0)?;
                    vertical
                } else {
                    source
                };
                let (op, mode, params) = match pass.kind.as_str() {
                    "lighting_cancel" => (
                        96,
                        choice("band"),
                        [
                            if radius >= 0.5 { n("strength") } else { 0.0 },
                            n("target"),
                            0.0,
                            0.0,
                        ],
                    ),
                    "height_frequencies" => (95, i32::from(pass.output == "detail"), z),
                    _ => (35, choice("mode"), [n("strength"), 0.0, 0.0, 0.0]),
                };
                draw(dest, op, mode, params, z, [source, low, empty], false)
            }
            "curvature_smooth" => draw(
                dest,
                68,
                match pass.output {
                    "convexity" => 1,
                    "concavity" => 2,
                    _ => 0,
                },
                [n("radius"), n("strength"), choice("format") as f32, 0.0],
                z,
                [input("normal"), empty, empty],
                false,
            ),
            "curvature" => draw(
                dest,
                36,
                choice("kernel"),
                [n("radius"), n("strength"), choice("format") as f32, 0.0],
                z,
                [input("normal"), empty, empty],
                false,
            ),
            "emboss" => {
                let [r, g, b] = color(pass, "highlight", [1.0; 3]);
                let [sr, sg, sb] = color(pass, "shadow", [0.1; 3]);
                unsafe {
                    self.rec(|r| r.surface(&[[sr, sg, sb, 0.0]]));
                    let loc = self
                        .gl
                        .get_uniform_location(self.node_shader.name, "surface[0]");
                    self.gl
                        .uniform_4_f32_slice(loc.as_ref(), &[sr, sg, sb, 0.0]);
                }
                draw(
                    dest,
                    36,
                    2,
                    [
                        n("radius"),
                        n("depth"),
                        n("angle").to_radians(),
                        n("elevation").to_radians(),
                    ],
                    [r, g, b, n("gloss")],
                    [input("in"), input("height"), empty],
                    pass.inputs.contains_key("height"),
                )
            }
            "slope_blur" => draw(
                dest,
                37,
                choice("mode"),
                [n("distance"), n("samples").round(), 0.0, 0.0],
                z,
                [input("in"), input("slope"), empty],
                false,
            ),
            "nonuniform_blur" => draw(
                dest,
                38,
                0,
                [
                    n("radius"),
                    n("angle").to_radians(),
                    n("anisotropy"),
                    n("bias"),
                ],
                [n("samples").round(), n("blades").round(), 0.0, 0.0],
                [input("in"), input("blur_map"), empty],
                false,
            ),
            "directional_warp" => draw(
                dest,
                39,
                choice("trail_mode"),
                [
                    n("strength"),
                    n("angle").to_radians(),
                    n("angle_span").to_radians(),
                    n("trail"),
                ],
                [
                    n("fade"),
                    f32::from(pass.inputs.contains_key("intensity_map")),
                    0.0,
                    0.0,
                ],
                [input("in"), input("intensity_map"), input("angle_map")],
                false,
            ),
            "levels" => draw(
                dest,
                34,
                0,
                [
                    n("input_black"),
                    n("input_white"),
                    n("gamma"),
                    n("output_black"),
                ],
                [
                    n("output_white"),
                    f32::from(pass.inputs.contains_key("black_map")),
                    f32::from(pass.inputs.contains_key("white_map")),
                    0.0,
                ],
                [input("in"), input("black_map"), input("white_map")],
                false,
            ),
            "hsl" => draw(
                dest,
                34,
                1,
                [n("hue") / 360.0, n("saturation"), n("lightness"), 0.0],
                z,
                [input("in"), empty, empty],
                false,
            ),
            "replace_color_range" => {
                let [r, g, b] = color(pass, "source", [1.0, 0.0, 0.0]);
                let [tr, tg, tb] = color(pass, "target", [0.0, 1.0, 0.0]);
                draw(
                    dest,
                    73,
                    2,
                    [r, g, b, n("tolerance")],
                    [tr, tg, tb, n("fade")],
                    [input("in"), empty, empty],
                    false,
                )
            }
            "blackbody" | "white_balance" | "exposure" => {
                let (mode, params) = match pass.kind.as_str() {
                    "blackbody" => (0, [n("kelvin"), 0.0, 0.0, 0.0]),
                    "white_balance" => (
                        1,
                        [n("source"), n("target"), n("tint"), choice("space") as f32],
                    ),
                    _ => (2, [n("stops"), 0.0, 0.0, 0.0]),
                };
                draw(
                    dest,
                    78,
                    mode,
                    params,
                    z,
                    [input("in"), empty, empty],
                    false,
                )
            }
            "height_visibility" => draw(
                dest,
                99,
                if pass.output == "ao" {
                    0
                } else {
                    1 + choice("format")
                },
                [
                    n("distance"),
                    n("steps"),
                    n("directions"),
                    n("spread").to_radians(),
                ],
                [
                    n("height_scale"),
                    n("bias"),
                    0.0,
                    f32::from(value(pass, "wrap").and_then(|v| v.as_bool()) == Some(true)),
                ],
                [input("in"), empty, empty],
                false,
            ),
            "height_shadows" => draw(
                dest,
                98,
                0,
                [
                    n("distance"),
                    n("steps"),
                    n("azimuth").to_radians(),
                    n("elevation").to_radians(),
                ],
                [
                    n("height_scale"),
                    n("bias"),
                    n("softness").to_radians(),
                    f32::from(value(pass, "wrap").and_then(|v| v.as_bool()) == Some(true)),
                ],
                [input("in"), empty, empty],
                false,
            ),
            "ao_cancellation" => draw(
                dest,
                93,
                0,
                [n("strength"), n("max_gain"), n("saturation"), 0.0],
                z,
                [input("base_color"), input("ao"), empty],
                pass.inputs.contains_key("ao"),
            ),
            "color_match" => {
                let image = input("in");
                let (reference, mode) = match choice("source_mode") {
                    0 => (self.reduce_texture(image, 73, z)?, 0.0),
                    2 if pass.inputs.contains_key("source_color") => (input("source_color"), 2.0),
                    _ => (empty, 1.0),
                };
                let [r, g, b] = color(pass, "source", [1.0, 0.0, 0.0]);
                let [tr, tg, tb] = color(pass, "target", [0.12, 0.55, 0.76]);
                surface_params(&[
                    [r, g, b, mode],
                    [
                        tr,
                        tg,
                        tb,
                        f32::from(
                            choice("target_mode") == 1 && pass.inputs.contains_key("target_color"),
                        ),
                    ],
                ]);
                unsafe {
                    self.draw_node(
                        dest,
                        73,
                        if pass.output == "mask" { 4 } else { 3 },
                        [n("strength"), 0.0, 0.0, 0.0],
                        z,
                        &[image, reference, input("target_color"), input("mask")],
                        pass.inputs.contains_key("mask"),
                    )
                }
            }
            "replace_color" => {
                let [r, g, b] = color(pass, "source", [1.0, 0.0, 0.0]);
                let [tr, tg, tb] = color(pass, "target", [0.0, 1.0, 0.0]);
                draw(
                    dest,
                    34,
                    2,
                    [r, g, b, 0.0],
                    [tr, tg, tb, 0.0],
                    [input("in"), empty, empty],
                    false,
                )
            }
            "histogram_range" => draw(
                dest,
                34,
                3,
                [n("position"), n("range"), 0.0, 0.0],
                z,
                [input("in"), empty, empty],
                false,
            ),
            "histogram_scan" => draw(
                dest,
                34,
                4,
                [
                    n("position"),
                    n("contrast"),
                    f32::from(value(pass, "invert").and_then(|v| v.as_bool()) == Some(true)),
                    0.0,
                ],
                [
                    f32::from(pass.inputs.contains_key("position_map")),
                    f32::from(pass.inputs.contains_key("contrast_map")),
                    0.0,
                    0.0,
                ],
                [input("in"), input("position_map"), input("contrast_map")],
                false,
            ),
            "histogram_select" => draw(
                dest,
                34,
                5,
                [n("position"), n("range"), n("contrast"), 0.0],
                z,
                [input("in"), empty, empty],
                false,
            ),
            "histogram_shift" => draw(
                dest,
                34,
                6,
                [n("position"), 0.0, 0.0, 0.0],
                z,
                [input("in"), empty, empty],
                false,
            ),
            "rgba_split" | "alpha_split" => {
                let mode = match pass.output {
                    "r" => 0,
                    "g" => 1,
                    "b" => 2,
                    "a" | "alpha" => 3,
                    "rgb" => 4,
                    _ => return Err(format!("Unknown channel output {}", pass.output)),
                };
                draw(dest, 32, mode, z, z, [input("in"), empty, empty], false)
            }
            "rgba_merge" => unsafe {
                self.draw_node(
                    dest,
                    32,
                    5,
                    z,
                    z,
                    &[input("r"), input("g"), input("b"), input("a")],
                    pass.inputs.contains_key("a"),
                )
            },
            "channel_mixer" => {
                let weights = |key| {
                    let Some(Field::Vector3(default)) = field(pass, key) else {
                        unreachable!("Channel weight field")
                    };
                    let value = value(pass, key).and_then(|v| v.as_array());
                    std::array::from_fn::<_, 4, _>(|i| {
                        if i == 3 {
                            return 0.0;
                        }
                        value
                            .and_then(|v| v[i].as_f64())
                            .map_or(default[i], |x| x as f32)
                    })
                };
                unsafe {
                    let blue = weights("blue");
                    self.rec(|r| r.surface(&[blue]));
                    let uniform = self
                        .gl
                        .get_uniform_location(self.node_shader.name, "surface[0]");
                    self.gl.uniform_4_f32_slice(uniform.as_ref(), &blue);
                }
                draw(
                    dest,
                    32,
                    6,
                    weights("red"),
                    weights("green"),
                    [input("in"), empty, empty],
                    false,
                )
            }
            "multi_switch" => draw(
                dest,
                27,
                0,
                z,
                z,
                [
                    input(["a", "b", "c", "d"][choice("source") as usize]),
                    empty,
                    empty,
                ],
                false,
            ),
            "normal_combine" => draw(
                dest,
                33,
                choice("mode"),
                [n("strength"), 0.0, 0.0, 0.0],
                z,
                [input("base"), input("detail"), input("mask")],
                pass.inputs.contains_key("mask"),
            ),
            "waveform" => {
                surface_params(&[[
                    choice("alignment") as f32,
                    choice("stamp") as f32,
                    n("fill"),
                    0.0,
                ]]);
                draw(
                    dest,
                    89,
                    choice("source"),
                    [
                        n("samples").round(),
                        n("seed").round(),
                        n("frequency").round(),
                        n("phase"),
                    ],
                    [n("minimum"), n("maximum"), n("roughness"), 0.0],
                    [input("signal"), empty, empty],
                    pass.inputs.contains_key("signal"),
                )
            }
            "blue_noise" => draw(
                dest,
                90,
                0,
                [n("strength"), n("seed").round(), self.size as f32, 0.0],
                z,
                blank,
                false,
            ),
            "cellular_pattern" => draw(
                dest,
                82,
                choice("style"),
                [
                    n("scale").round(),
                    n("seed").round(),
                    n("jitter"),
                    n("wall"),
                ],
                [
                    n("softness"),
                    n("color_seed").round(),
                    f32::from(
                        value(pass, "invert")
                            .and_then(|v| v.as_bool())
                            .unwrap_or(false),
                    ),
                    0.0,
                ],
                [input("in"), empty, empty],
                pass.inputs.contains_key("in"),
            ),
            "anisotropic_noise" => draw(
                dest,
                76,
                choice("orientation"),
                [
                    n("columns").round(),
                    n("seed").round(),
                    n("rows").round(),
                    n("smoothness"),
                ],
                [n("offset_x"), n("offset_y"), choice("curve") as f32, 0.0],
                blank,
                false,
            ),
            "directional_noise" => {
                surface_params(&[[n("offset_x"), n("offset_y"), 0.0, 0.0]]);
                draw(
                    dest,
                    76,
                    2 + choice("profile"),
                    [
                        n("scale").round(),
                        n("seed").round(),
                        n("angle").to_radians(),
                        n("spread").to_radians(),
                    ],
                    [n("jitter"), n("length"), n("width"), 0.0],
                    blank,
                    false,
                )
            }
            "fractal_noise" => {
                let (sin, cos) = n("angle").to_radians().sin_cos();
                surface_params(&[[n("phase"), n("anisotropy"), cos, sin]]);
                draw(
                    dest,
                    29,
                    choice("profile"),
                    [
                        n("scale").round(),
                        n("seed").round(),
                        n("octaves").round(),
                        n("gain"),
                    ],
                    [
                        n("lacunarity").round(),
                        n("offset_x"),
                        n("offset_y"),
                        n("disorder"),
                    ],
                    blank,
                    false,
                )
            }
            "caustics" => self.project_caustics(
                dest,
                input("height"),
                choice("source"),
                [
                    n("height_scale"),
                    n("distance"),
                    n("ior"),
                    n("radius").round(),
                ],
                [n("light_x"), n("light_y"), n("light_z"), n("gain")],
            ),
            "plasma" => draw(
                dest,
                91,
                0,
                [n("scale").round(), n("seed").round(), n("warp"), n("width")],
                [n("phase"), 0.0, 0.0, 0.0],
                blank,
                false,
            ),
            "gaussian_noise" => draw(
                dest,
                29,
                3,
                [n("scale").round(), n("seed").round(), n("deviation"), 0.0],
                z,
                blank,
                false,
            ),
            "cell_scatter" => draw(
                dest,
                30,
                choice("profile"),
                [
                    n("scale").round(),
                    n("seed").round(),
                    n("radius"),
                    n("jitter"),
                ],
                [n("variation"), 0.0, 0.0, 0.0],
                blank,
                false,
            ),
            "stripes" => {
                let (s, c) = n("angle").to_radians().sin_cos();
                draw(
                    dest,
                    31,
                    0,
                    [c, s, n("frequency").round(), n("duty")],
                    [n("phase"), 0.0, 0.0, 0.0],
                    blank,
                    false,
                )
            }
            "mesh_blocks" => draw(
                dest,
                103,
                i32::from(value(pass, "diagonal").and_then(|v| v.as_bool()) == Some(true)),
                [
                    2.0 * n("columns").round(),
                    2.0 * n("rows").round(),
                    n("length"),
                    n("width"),
                ],
                [n("bevel"), 0.0, 0.0, 0.0],
                blank,
                false,
            ),
            "hex_cells" => draw(
                dest,
                101,
                choice("profile"),
                [
                    n("columns").round(),
                    n("row_pairs").round(),
                    n("gap"),
                    n("relief"),
                ],
                z,
                blank,
                false,
            ),
            "arc_pavement" => draw(
                dest,
                102,
                0,
                [
                    n("columns").round(),
                    n("rows").round(),
                    n("bricks").round(),
                    n("curvature"),
                ],
                [n("gap"), n("variation"), n("seed").round(), 0.0],
                blank,
                false,
            ),
            "fiber_strands" => draw(
                dest,
                100,
                choice("profile"),
                [
                    n("count").round(),
                    n("repeats").round(),
                    n("width"),
                    n("disorder"),
                ],
                [n("seed").round(), choice("direction") as f32, 0.0, 0.0],
                blank,
                false,
            ),
            "weave" => draw(
                dest,
                31,
                1,
                [
                    n("columns").round() * 2.0,
                    n("rows").round() * 2.0,
                    n("width"),
                    n("relief"),
                ],
                [
                    f32::from(value(pass, "diagonal").and_then(|v| v.as_bool()) == Some(true)),
                    n("disorder"),
                    n("seed").round(),
                    0.0,
                ],
                blank,
                false,
            ),
            "triangle_grid" => draw(
                dest,
                31,
                2,
                [
                    n("columns").round(),
                    n("rows").round() * 2.0,
                    n("line_width"),
                    0.0,
                ],
                z,
                blank,
                false,
            ),
            "star" => draw(
                dest,
                31,
                3,
                [
                    n("points").round(),
                    n("radius"),
                    n("inner_ratio"),
                    n("angle").to_radians(),
                ],
                z,
                blank,
                false,
            ),
            "axial_gradient" => draw(
                dest,
                31,
                4,
                [n("start_x"), n("start_y"), n("end_x"), n("end_y")],
                [
                    choice("profile") as f32,
                    n("repeats").round(),
                    n("peak"),
                    0.0,
                ],
                blank,
                false,
            ),
            "stamp_scatter" => {
                let connected = |port| f32::from(pass.inputs.contains_key(port));
                surface_params(&[
                    [
                        n("density"),
                        n("pattern_mix"),
                        n("tint_variation"),
                        choice("coverage") as f32,
                    ],
                    [
                        connected("pattern_a"),
                        connected("pattern_b"),
                        connected("mask"),
                        0.0,
                    ],
                ]);
                draw(
                    dest,
                    62,
                    match pass.output {
                        "instances" => 1,
                        "uv" => 2,
                        _ => 0,
                    },
                    [
                        n("columns").round(),
                        n("seed").round(),
                        n("rows").round(),
                        n("size"),
                    ],
                    [
                        n("jitter"),
                        n("size_variation"),
                        n("angle").to_radians(),
                        n("rotation_variation").to_radians(),
                    ],
                    [input("pattern_a"), input("pattern_b"), input("mask")],
                    false,
                )
            }
            "scatter_mask" => draw(
                dest,
                63,
                choice("mode"),
                [
                    n("density"),
                    n("seed").round(),
                    choice("pattern") as f32,
                    0.0,
                ],
                z,
                [input("instances"), empty, empty],
                false,
            ),
            "tile_pattern" => draw(
                dest,
                43,
                choice("pattern"),
                [
                    n("columns").round(),
                    n("seed").round(),
                    n("rows").round(),
                    n("size"),
                ],
                [
                    n("jitter"),
                    n("rotation").to_radians(),
                    n("skip"),
                    n("split"),
                ],
                [input("pattern"), empty, empty],
                false,
            ),
            "gaussian_pattern" => draw(
                dest,
                42,
                0,
                [
                    n("columns").round(),
                    n("rows").round(),
                    n("sigma_x"),
                    n("sigma_y"),
                ],
                z,
                blank,
                false,
            ),
            "scratches" => draw(
                dest,
                42,
                1,
                [
                    n("scale").round(),
                    n("seed").round(),
                    n("length"),
                    n("width"),
                ],
                [
                    n("angle").to_radians(),
                    n("spread").to_radians(),
                    n("curve"),
                    n("density"),
                ],
                blank,
                false,
            ),
            "polygon_slices" => draw(
                dest,
                87,
                choice("profile"),
                [
                    n("sides").round(),
                    n("radius"),
                    n("angle").to_radians(),
                    n("tiles").round(),
                ],
                [n("explode"), n("slice_size"), n("curve"), n("gradient")],
                blank,
                false,
            ),
            "starburst" => draw(
                dest,
                42,
                2,
                [
                    n("branches").round(),
                    n("seed").round(),
                    n("radius"),
                    n("width"),
                ],
                [
                    n("angle").to_radians(),
                    n("jitter"),
                    n("variation"),
                    n("tiling").round(),
                ],
                blank,
                false,
            ),
            "crystal_noise" => draw(
                dest,
                42,
                3,
                [
                    n("scale").round(),
                    n("seed").round(),
                    n("jitter"),
                    choice("mode") as f32,
                ],
                z,
                blank,
                false,
            ),
            "shape_mapper" => draw(
                dest,
                42,
                4,
                [
                    n("segments").round(),
                    n("count").round(),
                    n("radius"),
                    n("width"),
                ],
                [n("angle").to_radians(), choice("shape") as f32, 0.0, 0.0],
                [input("in"), empty, empty],
                false,
            ),
            "shape" => draw(
                dest,
                12,
                choice("shape"),
                [n("width"), n("height"), n("x"), n("y")],
                [n("radius"), n("softness"), n("sides"), 0.0],
                blank,
                false,
            ),
            "checker" => {
                let rgba = |name| match field(pass, name) {
                    Some(Field::Color(default)) => color(pass, name, default),
                    _ => unreachable!("Missing RGBA field {name}"),
                };
                let colors = [rgba("color_a"), rgba("color_b")];
                self.rec(|r| r.surface(&colors));
                unsafe {
                    self.gl.uniform_4_f32_slice(
                        self.gl
                            .get_uniform_location(self.node_shader.name, "surface[0]")
                            .as_ref(),
                        colors.as_flattened(),
                    );
                }
                draw(
                    dest,
                    18,
                    0,
                    [n("columns").round(), n("rows").round(), 0.0, 0.0],
                    z,
                    blank,
                    false,
                )
            }
            "brick" => draw(
                dest,
                19,
                choice("pattern"),
                [
                    n("columns").round(),
                    n("rows").round(),
                    n("mortar"),
                    n("bevel"),
                ],
                z,
                blank,
                false,
            ),
            "linear_gradient" => {
                let (s, c) = n("angle").to_radians().sin_cos();
                draw(
                    dest,
                    20,
                    0,
                    [c, s, n("width"), n("offset")],
                    z,
                    blank,
                    false,
                )
            }
            "radial_gradient" => draw(
                dest,
                21,
                choice("mode"),
                [n("x"), n("y"), n("radius"), n("falloff")],
                [n("angle") / 360.0, 0.0, 0.0, 0.0],
                blank,
                false,
            ),
            "invert" => draw(
                dest,
                22,
                0,
                [n("amount"), 0.0, 0.0, 0.0],
                z,
                [input("in"), empty, empty],
                false,
            ),
            "chrominance" => draw(dest, 64, 0, z, z, [input("in"), empty, empty], false),
            "hdr_viewer" => draw(
                dest,
                65,
                0,
                [n("low"), n("high"), 0.0, 0.0],
                z,
                [input("in"), empty, empty],
                false,
            ),
            "diffusion" => {
                let data = choice("mode") as f32;
                draw(
                    self.scratch[0].name,
                    71,
                    0,
                    [data, 0.0, 0.0, 0.0],
                    z,
                    [input("in"), input("mask"), empty],
                    pass.inputs.contains_key("mask"),
                )?;
                let radius = n("distance") * self.size as f32;
                let passes = n("iterations").round() as u32;
                let max_power = (radius.clamp(1.0, self.size as f32 / 2.0).log2() as u32)
                    .min(passes.saturating_sub(1) / 2);
                let intensity = f32::from(pass.inputs.contains_key("intensity"));
                let mut current = 0;
                for i in 0..passes {
                    let power = i.min((2 * max_power).saturating_sub(i));
                    let stride = (1 << power) as f32;
                    let next = current ^ 1;
                    draw(
                        self.scratch[next].name,
                        71,
                        1,
                        [stride, radius, data, intensity],
                        z,
                        [self.scratch[current].name, input("intensity"), empty],
                        false,
                    )?;
                    current = next;
                }
                draw(
                    dest,
                    71,
                    2,
                    z,
                    z,
                    [self.scratch[current].name, empty, empty],
                    false,
                )
            }
            "reaction_diffusion" => {
                draw(
                    self.scratch[0].name,
                    72,
                    0,
                    [n("contrast"), 0.0, 0.0, 0.0],
                    z,
                    [input("in"), empty, empty],
                    false,
                )?;
                let mut current = 0;
                let settings = [n("radius"), n("feed"), n("kill"), 0.0];
                for _ in 0..n("iterations").round() as u32 {
                    let next = current ^ 1;
                    draw(
                        self.scratch[next].name,
                        72,
                        1,
                        settings,
                        z,
                        [self.scratch[current].name, empty, empty],
                        false,
                    )?;
                    current = next;
                }
                draw(
                    dest,
                    72,
                    2,
                    z,
                    z,
                    [self.scratch[current].name, empty, empty],
                    false,
                )
            }
            "cross_section" => draw(
                dest,
                66,
                choice("style"),
                [
                    n("position"),
                    n("scale"),
                    n("offset"),
                    n("segments").round(),
                ],
                [n("thickness"), choice("axis") as f32, 0.0, 0.0],
                [input("in"), empty, empty],
                false,
            ),
            "extend_shape" => {
                let (sin, cos) = n("angle").to_radians().sin_cos();
                draw(
                    dest,
                    67,
                    choice("mode"),
                    [cos, sin, n("position"), n("distance")],
                    z,
                    [input("in"), empty, empty],
                    false,
                )
            }
            "grayscale" => draw(
                dest,
                23,
                choice("mode"),
                z,
                z,
                [input("in"), empty, empty],
                false,
            ),
            "color_mask" => {
                let [r, g, b] = color(pass, "color", [1.0, 0.0, 0.0]);
                draw(
                    dest,
                    56,
                    choice("distance"),
                    [r, g, b, 0.0],
                    [n("threshold"), n("fade"), 0.0, 0.0],
                    [input("in"), input("reference"), empty],
                    pass.inputs.contains_key("reference"),
                )
            }
            "normal_sobel" => draw(
                dest,
                57,
                choice("format"),
                [n("strength"), 0.0, 0.0, 0.0],
                z,
                [input("in"), empty, empty],
                false,
            ),
            "fxaa" => draw(
                dest,
                83,
                0,
                [n("amount"), n("threshold"), 0.0, 0.0],
                z,
                [input("in"), empty, empty],
                false,
            ),
            "edge_detect" | "sharpen" => {
                let edge = pass.kind == "edge_detect";
                draw(
                    dest,
                    if edge { 24 } else { 25 },
                    0,
                    [
                        n("radius"),
                        n(if edge { "strength" } else { "amount" }),
                        0.0,
                        0.0,
                    ],
                    z,
                    [input("in"), empty, empty],
                    false,
                )
            }
            "clamp" | "pow" | "quantize" | "color_space" | "alpha_association" => {
                let (mode, parameters) = match pass.kind.as_str() {
                    "clamp" => (0, [n("minimum"), n("maximum"), 0.0, 0.0]),
                    "pow" => (1, [n("exponent"), 0.0, 0.0, 0.0]),
                    "quantize" => (2, [n("levels").round() - 1.0, 0.0, 0.0, 0.0]),
                    "color_space" => (3 + choice("direction"), z),
                    _ => (5 + choice("direction"), z),
                };
                draw(
                    dest,
                    26,
                    mode,
                    parameters,
                    z,
                    [input("in"), empty, empty],
                    false,
                )
            }
            "contrast_luminosity" => draw(
                dest,
                26,
                7,
                [n("contrast"), n("luminosity"), 0.0, 0.0],
                z,
                [input("in"), empty, empty],
                false,
            ),
            "switch" => draw(
                dest,
                27,
                0,
                z,
                z,
                [
                    input(if choice("source") == 0 { "a" } else { "b" }),
                    empty,
                    empty,
                ],
                false,
            ),
            "alpha_merge" => draw(
                dest,
                27,
                1,
                z,
                z,
                [input("in"), input("alpha"), empty],
                pass.inputs.contains_key("alpha"),
            ),
            "normal_adjust" => draw(
                dest,
                27,
                2 + choice("operation"),
                z,
                z,
                [input("in"), empty, empty],
                false,
            ),
            "mirror" => draw(
                dest,
                28,
                choice("source"),
                z,
                z,
                [input("in"), empty, empty],
                false,
            ),
            "symmetry" => draw(
                dest,
                74,
                choice("geometry"),
                [
                    choice("transfer") as f32,
                    n("amount"),
                    choice("side") as f32,
                    choice("corner_side") as f32,
                ],
                z,
                [input("in"), empty, empty],
                false,
            ),
            "crop_maps" => {
                let normal = usize::try_from(choice("normal_slot"))
                    .ok()
                    .and_then(|slot| slot.checked_sub(1))
                    .and_then(|slot| spec("crop_maps")?.inputs.get(slot))
                    .is_some_and(|port| *port == pass.output);
                let mut background = color(pass, "background", [0.0; 4]);
                if normal {
                    background[..3].copy_from_slice(&[0.5, 0.5, 1.0]);
                }
                let (s, c) = n("angle").to_radians().sin_cos();
                surface_params(&[background]);
                draw(
                    dest,
                    86,
                    i32::from(normal),
                    [n("x"), n("y"), n("width"), n("height")],
                    [s, c, choice("format") as f32, 0.0],
                    [input(pass.output), empty, empty],
                    pass.inputs.contains_key(pass.output),
                )
            }
            "tile_safe_transform" => draw(
                dest,
                77,
                0,
                [n("tiles").round(), n("x"), n("y"), choice("angle") as f32],
                [choice("mirror") as f32, 0.0, 0.0, 0.0],
                [input("in"), empty, empty],
                false,
            ),
            "mapped_rotation" => {
                let background = color(pass, "background", [0.0; 4]);
                surface_params(&[background]);
                draw(
                    dest,
                    77,
                    1,
                    [
                        n("turns") * std::f32::consts::TAU,
                        n("angle").to_radians(),
                        n("x"),
                        n("y"),
                    ],
                    [choice("boundary") as f32, choice("filter") as f32, 0.0, 0.0],
                    [input("in"), input("rotation"), input("pivot")],
                    false,
                )
            }
            "clone_image" => draw(
                dest,
                77,
                2,
                [n("x"), n("y"), n("opacity"), n("blur")],
                z,
                [input("in"), input("mask"), empty],
                pass.inputs.contains_key("mask"),
            ),
            "triplanar" => {
                let source = input("x");
                let axis_source = |port| {
                    if pass.inputs.contains_key(port) {
                        input(port)
                    } else {
                        source
                    }
                };
                unsafe {
                    self.draw_node(
                        dest,
                        75,
                        choice("axis"),
                        [
                            n("tiling"),
                            n("sharpness"),
                            n("angle").to_radians(),
                            f32::from(choice("mirrored") == 0),
                        ],
                        z,
                        &[
                            input("position"),
                            input("normal"),
                            source,
                            axis_source("y"),
                            axis_source("z"),
                        ],
                        false,
                    )
                }
            }
            "planar_projection" => {
                let [x, y, z] = color(pass, "center", [0.5; 3]);
                surface_params(&[
                    [x, y, z, choice("origin") as f32],
                    [n("u"), n("v"), 0.0, 0.0],
                ]);
                draw(
                    dest,
                    75,
                    4 + choice("axis"),
                    [n("width"), n("height"), n("angle").to_radians(), n("depth")],
                    [n("depth_fade"), n("facing"), n("normal_fade"), 0.0],
                    [input("position"), input("normal"), input("decal")],
                    false,
                )
            }
            "vector_warp" => draw(
                dest,
                59,
                choice("boundary"),
                [
                    n("amount"),
                    if choice("format") == 0 { 1.0 } else { -1.0 },
                    0.0,
                    0.0,
                ],
                z,
                [input("in"), input("vector"), empty],
                pass.inputs.contains_key("vector"),
            ),
            "skew" => draw(
                dest,
                59,
                2 + choice("boundary"),
                [
                    n("amount"),
                    choice("axis") as f32,
                    choice("align") as f32,
                    0.0,
                ],
                z,
                [input("in"), empty, empty],
                false,
            ),
            "auto_crop" => {
                if !pass.inputs.contains_key("in") {
                    return draw(dest, 2, 0, z, z, blank, false);
                }
                let source = input("in");
                let bounds = self.reduce_texture(
                    source,
                    58,
                    [n("threshold"), choice("detect") as f32, 0.0, 0.0],
                )?;
                draw(
                    dest,
                    58,
                    2 + choice("mode"),
                    [choice("filter") as f32, 0.0, 0.0, 0.0],
                    z,
                    [source, bounds, empty],
                    false,
                )
            }
            "polar_transform" => draw(
                dest,
                60,
                choice("mode"),
                [n("angle") / 360.0, 0.0, 0.0, 0.0],
                z,
                [input("in"), empty, empty],
                false,
            ),
            "quad_transform" | "trapezoid_transform" => {
                let corners = if pass.kind == "quad_transform" {
                    QUAD_CORNERS.map(|(x, y)| Vec2::new(n(x), n(y)))
                } else {
                    let top = 0.5 * n("top");
                    let bottom = 0.5 * n("bottom");
                    [
                        Vec2::new(0.5 - bottom, 0.0),
                        Vec2::new(0.5 + bottom, 0.0),
                        Vec2::new(0.5 + top, 1.0),
                        Vec2::new(0.5 - top, 1.0),
                    ]
                };
                let background = color(pass, "background", z);
                if let Some(uv_from_quad) = projective_uv(corners) {
                    surface_params(
                        &uv_from_quad
                            .to_cols_array_2d()
                            .map(|[x, y, w]| [x, y, w, 0.0]),
                    );
                    draw(
                        dest,
                        61,
                        choice("filter"),
                        background,
                        z,
                        [input("in"), empty, empty],
                        false,
                    )
                } else {
                    draw(dest, 2, 0, background, z, blank, false)
                }
            }
            "swirl" => draw(
                dest,
                28,
                4,
                [n("x"), n("y"), n("radius"), n("angle").to_radians()],
                z,
                [input("in"), empty, empty],
                false,
            ),
            "transform" | "normal_transform" | "material_transform" => {
                let material = pass.kind == "material_transform";
                let normal =
                    pass.kind == "normal_transform" || (material && pass.output == "normal");
                let port = if material { pass.output } else { "in" };
                if material && !pass.inputs.contains_key(port) {
                    return draw(dest, 80, 0, default_material_channel(port), z, blank, false);
                }
                let (s, c) = n("angle").to_radians().sin_cos();
                draw(
                    dest,
                    13,
                    i32::from(normal),
                    [n("x"), n("y"), n("scale_x"), n("scale_y")],
                    [
                        s,
                        c,
                        if normal { choice("format") as f32 } else { 0.0 },
                        if material {
                            choice("boundary") as f32
                        } else {
                            0.0
                        },
                    ],
                    [input(port), empty, empty],
                    false,
                )
            }
            "sine" => {
                let (s, c) = n("orientation").to_radians().sin_cos();
                draw(dest, 14, 0, [n("frequency"), c, s, 0.0], z, blank, false)
            }
            "normal_to_height" => {
                if !pass.inputs.contains_key("normal") {
                    return draw(dest, 2, 0, z, z, blank, false);
                }
                let height =
                    self.integrate_normals(input("normal"), choice("format") != 0, n("balance"))?;
                let normalized = choice("normalize") != 0;
                let limits = if normalized {
                    self.reduce_texture(height, 40, [1.0, 0.0, 0.0, 0.0])?
                } else {
                    empty
                };
                draw(
                    dest,
                    70,
                    4 + i32::from(normalized),
                    [n("strength"), 0.0, 0.0, 0.0],
                    z,
                    [height, limits, empty],
                    false,
                )
            }
            "dielectric_f0" => {
                let ior = match choice("preset") {
                    1 => 1.333,
                    2 => 1.31,
                    3 => 1.52,
                    4 => 1.49,
                    _ => n("ior"),
                };
                draw(
                    dest,
                    81,
                    0,
                    [ior, n("incident"), 0.0, 0.0],
                    z,
                    [input("ior_map"), empty, empty],
                    pass.inputs.contains_key("ior_map"),
                )
            }
            "albedo_check" => draw(
                dest,
                81,
                match pass.output {
                    "diagnostic" => 2,
                    "invalid" => 3,
                    _ => 1,
                },
                [
                    n("dielectric_min"),
                    n("dielectric_max"),
                    n("metal_min"),
                    n("tolerance"),
                ],
                [n("strength"), 0.0, 0.0, 0.0],
                [input("base_color"), input("base_metalness"), empty],
                pass.inputs.contains_key("base_metalness"),
            ),
            "material_channels" => {
                let channel = pass.output;
                let fallback = match field(pass, channel) {
                    Some(Field::Color(default)) => color(pass, channel, default),
                    Some(Field::Color3(default)) => {
                        let [r, g, b] = color(pass, channel, default);
                        [r, g, b, 1.0]
                    }
                    Some(Field::Number(..)) => {
                        let value = n(channel);
                        [value, value, value, 1.0]
                    }
                    _ => default_material_channel(channel),
                };
                draw(
                    dest,
                    80,
                    0,
                    fallback,
                    z,
                    [input(channel), empty, empty],
                    pass.inputs.contains_key(channel),
                )
            }
            "material_blend" => {
                let channel = pass.output;
                let a = format!("a_{channel}");
                let b = format!("b_{channel}");
                let mode = choice("mode");
                let mask_port = if mode == 1 { "a_height" } else { "mask" };
                surface_params(&[
                    default_material_channel(channel),
                    [
                        f32::from(pass.inputs.contains_key("b_height")),
                        0.0,
                        0.0,
                        0.0,
                    ],
                ]);
                let channel_mode = match channel {
                    "normal" => 1.0,
                    "mask" => 2.0,
                    _ => 0.0,
                };
                unsafe {
                    self.draw_node(
                        dest,
                        80,
                        1,
                        [n("amount"), n("bias"), n("width"), mode as f32],
                        [
                            channel_mode,
                            f32::from(pass.inputs.contains_key(&a)),
                            f32::from(pass.inputs.contains_key(&b)),
                            f32::from(pass.inputs.contains_key(mask_port)),
                        ],
                        &[input(&a), input(&b), input(mask_port), input("b_height")],
                        false,
                    )
                }
            }
            "metal_reflectance" => {
                let encoded: [u8; 3] = match choice("metal") {
                    1 => [250, 249, 245],
                    2 => [244, 245, 245],
                    3 => [192, 189, 186],
                    4 => [251, 216, 184],
                    5 => [206, 200, 194],
                    6 => [214, 209, 200],
                    _ => [255, 220, 157],
                };
                let [r, g, b] = encoded.map(|v| ((f32::from(v) / 255.0 + 0.055) / 1.055).powf(2.4));
                draw(dest, 2, 0, [r, g, b, 1.0], z, blank, false)
            }
            "spec_gloss" => {
                let mode = match pass.output {
                    "specular" => 1,
                    "glossiness" => 2,
                    "spec_gloss" => 3,
                    _ => 0,
                };
                surface_params(&[
                    color(pass, "base_color", [0.5, 0.5, 0.5, 1.0]),
                    ["base_color", "metalness", "roughness", "dielectric_f0"]
                        .map(|port| f32::from(pass.inputs.contains_key(port))),
                ]);
                unsafe {
                    self.draw_node(
                        dest,
                        88,
                        mode,
                        [n("metalness"), n("roughness"), n("dielectric_f0"), 0.0],
                        z,
                        &[
                            input("base_color"),
                            input("metalness"),
                            input("roughness"),
                            input("dielectric_f0"),
                        ],
                        false,
                    )
                }
            }
            "material_selector" => {
                let ids = ["id_a", "id_b", "id_c", "id_d"].map(|key| {
                    let [r, g, b] = color(pass, key, [0.0; 3]);
                    [r, g, b, 0.0]
                });
                surface_params(&ids);
                draw(
                    dest,
                    79,
                    0,
                    [n("count").round(), n("tolerance"), n("fade"), 0.0],
                    z,
                    [input("id_map"), empty, empty],
                    false,
                )
            }
            "deposition_mask" => unsafe {
                self.draw_node(
                    dest,
                    85,
                    choice("profile"),
                    [
                        n("scale").round(),
                        n("seed").round(),
                        n("breakup"),
                        n("level"),
                    ],
                    [
                        n("threshold"),
                        n("occlusion"),
                        n("shape"),
                        f32::from(pass.inputs.contains_key("variation")),
                    ],
                    &[
                        input("ao"),
                        input("curvature"),
                        input("normal"),
                        input("variation"),
                        input("mask"),
                    ],
                    pass.inputs.contains_key("mask"),
                )
            },
            "curvature_mask" => {
                surface_params(&[[
                    n("concave_softness"),
                    n("breakup"),
                    f32::from(pass.inputs.contains_key("variation")),
                    0.0,
                ]]);
                draw(
                    dest,
                    84,
                    0,
                    [
                        n("scale").round(),
                        n("seed").round(),
                        n("convex"),
                        n("convex_threshold"),
                    ],
                    [
                        n("convex_softness"),
                        n("concave"),
                        n("concave_threshold"),
                        0.0,
                    ],
                    [input("curvature"), input("variation"), input("mask")],
                    pass.inputs.contains_key("mask"),
                )
            }
            "position_falloff" => draw(
                dest,
                79,
                1,
                [n("level"), n("width"), n("strength"), choice("axis") as f32],
                [
                    f32::from(pass.inputs.contains_key("variation")),
                    choice("direction") as f32,
                    n("amount"),
                    0.0,
                ],
                [input("position"), input("variation"), input("mask")],
                pass.inputs.contains_key("mask"),
            ),
            "normal_light" => {
                let (sin_azimuth, cos_azimuth) = n("azimuth").to_radians().sin_cos();
                let (sin_elevation, cos_elevation) = n("elevation").to_radians().sin_cos();
                draw(
                    dest,
                    79,
                    2,
                    [
                        sin_azimuth * cos_elevation,
                        sin_elevation,
                        cos_azimuth * cos_elevation,
                        n("focus"),
                    ],
                    [n("level"), 0.0, 0.0, 0.0],
                    [input("normal"), empty, empty],
                    false,
                )
            }
            "normal_facing" => draw(dest, 69, 0, z, z, [input("normal"), empty, empty], false),
            "normal_rotate" => draw(
                dest,
                69,
                1,
                [n("angle").to_radians(), choice("format") as f32, 0.0, 0.0],
                z,
                [input("normal"), input("rotation_map"), empty],
                pass.inputs.contains_key("rotation_map"),
            ),
            "normal_world" => draw(
                dest,
                69,
                2,
                [
                    n("depth") / n("width"),
                    n("depth") / n("height"),
                    choice("format") as f32,
                    choice("sampling") as f32,
                ],
                z,
                [input("height"), empty, empty],
                false,
            ),
            "height_normal_blend" => draw(
                dest,
                69,
                3,
                [n("strength"), choice("format") as f32, 0.0, 0.0],
                z,
                [input("height"), input("normal"), empty],
                false,
            ),
            "normalize" => draw(
                dest,
                15,
                0,
                [n("strength"), 0.0, 0.0, 0.0],
                z,
                [input("in"), empty, empty],
                false,
            ),
            "ambient_occlusion" => draw(
                dest,
                17,
                0,
                [n("radius"), n("height_scale"), n("strength"), n("bias")],
                z,
                [input("in"), empty, empty],
                false,
            ),
            "perturb" => draw(
                dest,
                16,
                0,
                [n("strength_u"), n("strength_v"), 0.0, 0.0],
                z,
                [input("in"), input("u"), input("v")],
                false,
            ),
            "rectangle" => {
                self.rec(|r| r.surface(&[color(pass, "color", [1.0; 4])]));
                unsafe {
                    self.gl.uniform_4_f32_slice(
                        self.gl
                            .get_uniform_location(self.node_shader.name, "surface[0]")
                            .as_ref(),
                        &color(pass, "color", [1.0; 4]),
                    );
                }
                draw(
                    dest,
                    0,
                    0,
                    [n("width"), n("height"), n("x"), n("y")],
                    [n("radius"), n("softness"), 0.0, 0.0],
                    blank,
                    false,
                )
            }
            "sphere" => draw(
                dest,
                1,
                0,
                [n("radius"), n("x"), n("y"), n("height")],
                [n("angle").to_radians(), n("shading"), 0.0, 0.0],
                blank,
                false,
            ),
            "solid" => {
                let Some(Field::Color(default)) = field(pass, "color") else {
                    unreachable!()
                };
                let color = value(pass, "color")
                    .and_then(|v| v.as_array())
                    .map_or(default, |v| {
                        std::array::from_fn(|i| v[i].as_f64().unwrap() as f32)
                    });
                draw(dest, 2, 0, color, z, blank, false)
            }
            "threshold" => draw(
                dest,
                3,
                0,
                [n("level"), n("smoothness"), 0.0, 0.0],
                z,
                [input("in"), empty, empty],
                false,
            ),
            "multiply" | "blend" => {
                let multiply = pass.kind == "multiply";
                let a = if multiply && !pass.inputs.contains_key("base") {
                    self.white.name
                } else {
                    input("base")
                };
                draw(
                    dest,
                    4,
                    if multiply { 1 } else { choice("blend") },
                    [
                        if multiply { 1.0 } else { n("opacity") },
                        if multiply { 0.0 } else { n("seed").round() },
                        0.0,
                        0.0,
                    ],
                    z,
                    [a, input("top"), empty],
                    false,
                )
            }
            "layers" => {
                let slots = layer_slots(pass.inputs.keys());
                if slots.is_empty() {
                    return draw(dest, 2, 0, z, z, blank, false);
                }
                let mut base = empty;
                let len = slots.len();
                for (i, slot) in slots.into_iter().enumerate() {
                    let opacity = pass
                        .params
                        .get(&format!("opacity_{slot}"))
                        .and_then(|v| v.as_f64())
                        .filter(|v| (0.0..=1.0).contains(v))
                        .unwrap_or(1.0) as f32;
                    let target = if i + 1 == len {
                        dest
                    } else {
                        self.scratch[i % 2].name
                    };
                    draw(
                        target,
                        4,
                        choice("blend"),
                        [opacity, n("seed").round(), slot as f32, 0.0],
                        z,
                        [base, input(&layer_port(slot)), empty],
                        false,
                    )?;
                    base = target;
                }
                Ok(())
            }
            "noise" => draw(
                dest,
                5,
                choice("noise"),
                [n("scale"), n("seed"), n("octaves"), self.size as f32],
                z,
                blank,
                false,
            ),
            "blur" => {
                let mode = choice("blur");
                let r = n("radius");
                let source = input("in");
                if mode == 2 {
                    let (sin, cos) = n("angle").to_radians().sin_cos();
                    blur_axis(dest, source, mode, r, cos, sin)
                } else {
                    let horizontal = self.scratch[0].name;
                    blur_axis(horizontal, source, mode, r, 1.0, 0.0)?;
                    blur_axis(dest, horizontal, mode, r, 0.0, 1.0)
                }
            }
            "interpolate" => draw(
                dest,
                7,
                choice("space"),
                [n("factor"), 0.0, 0.0, 0.0],
                z,
                [input("a"), input("b"), input("mask")],
                pass.inputs.contains_key("mask"),
            ),
            "hald_clut" => {
                let lut = match self.assets.get(&pass.key) {
                    Some(Asset::File {
                        result: Ok(texture),
                        ..
                    }) => Some(texture.name),
                    _ => None,
                };
                let alpha_weight = value(pass, "alpha_weight")
                    .and_then(|v| v.as_bool())
                    .unwrap_or(false);
                draw(
                    dest,
                    92,
                    choice("color_space"),
                    [n("amount"), f32::from(alpha_weight), 0.0, 0.0],
                    z,
                    [input("in"), lut.unwrap_or(empty), empty],
                    lut.is_some(),
                )
            }
            "file" => {
                let source = match self.assets.get(&pass.key) {
                    Some(Asset::File {
                        result: Ok(texture),
                        ..
                    }) => texture.name,
                    _ => empty,
                };
                draw(
                    dest,
                    9,
                    choice("fit"),
                    [
                        n("scroll_x"),
                        n("scroll_y"),
                        choice("color_space") as f32,
                        0.0,
                    ],
                    z,
                    [source, empty, empty],
                    false,
                )
            }
            "glsl" => {
                let Some(Asset::Shader {
                    program: Some(program),
                    source,
                    ..
                }) = self.assets.get(&pass.key)
                else {
                    return Err("GLSL passed validation without a program".into());
                };
                self.rec(|r| r.glsl(source, dest, [input("in"), input("b"), input("c")]));
                unsafe {
                    let gl = &self.gl;
                    attach(gl, dest)?;
                    gl.use_program(Some(program.name));
                    for (i, (sampler, slot)) in
                        [("input_a", "in"), ("input_b", "b"), ("input_c", "c")]
                            .into_iter()
                            .enumerate()
                    {
                        gl.active_texture(glow::TEXTURE0 + i as u32);
                        gl.bind_texture(glow::TEXTURE_2D, Some(input(slot)));
                        gl.uniform_1_i32(
                            gl.get_uniform_location(program.name, sampler).as_ref(),
                            i as i32,
                        );
                    }
                    gl.uniform_2_f32(
                        gl.get_uniform_location(program.name, "resolution").as_ref(),
                        self.size as f32,
                        self.size as f32,
                    );
                    gl.draw_arrays(glow::TRIANGLES, 0, 3);
                    gl.use_program(Some(self.node_shader.name));
                }
                Ok(())
            }
            "pbr" => {
                let vec4 = |key, default, alpha| {
                    let [r, g, b] = color(pass, key, default);
                    [r, g, b, alpha]
                };
                let rgb = |key, alpha| vec4(key, [1.0; 3], alpha);
                let surface = [
                    rgb("base_color", n("geometry_opacity")),
                    rgb("specular_color", n("specular_roughness")),
                    [
                        n("base_metalness"),
                        n("specular_weight"),
                        n("specular_ior"),
                        n("base_weight"),
                    ],
                    rgb("coat_color", n("coat_weight")),
                    rgb("emission_color", n("emission_luminance")),
                    rgb("fuzz_color", n("fuzz_weight")),
                    rgb("transmission_color", n("transmission_weight")),
                    rgb("subsurface_color", n("subsurface_weight")),
                    vec4(
                        "geometry_normal",
                        [0.0; 3],
                        n("specular_roughness_anisotropy"),
                    ),
                    vec4(
                        "geometry_coat_normal",
                        [0.0; 3],
                        n("coat_roughness_anisotropy"),
                    ),
                    vec4("geometry_tangent", [0.0; 3], 0.0),
                    vec4("geometry_coat_tangent", [0.0; 3], 0.0),
                ];
                let mut channels = 0;
                unsafe {
                    let gl = &self.gl;
                    let loc = |name| gl.get_uniform_location(self.node_shader.name, name);
                    gl.uniform_4_f32_slice(loc("surface[0]").as_ref(), surface.as_flattened());
                    for (i, slot) in [
                        "base_color",
                        "specular_roughness",
                        "base_metalness",
                        "geometry_opacity",
                        "emission_color",
                    ]
                    .into_iter()
                    .enumerate()
                    {
                        if pass.inputs.contains_key(slot) {
                            channels |= 1 << i;
                        }
                        if i >= 3 {
                            gl.active_texture(glow::TEXTURE0 + i as u32);
                            gl.bind_texture(glow::TEXTURE_2D, Some(input(slot)));
                            gl.uniform_1_i32(
                                loc(if i == 3 {
                                    "opacity_tex"
                                } else {
                                    "emission_tex"
                                })
                                .as_ref(),
                                i as i32,
                            );
                        }
                    }
                    gl.uniform_1_i32(loc("channels").as_ref(), channels);
                }
                self.rec(|r| {
                    r.surface(&surface);
                    r.bind(3, input("geometry_opacity"));
                    r.bind(4, input("emission_color"));
                    r.channels(channels);
                });
                let shade = |target, mode| {
                    draw(
                        target,
                        10,
                        mode,
                        [
                            n("thin_film_weight"),
                            n("thin_film_thickness"),
                            n("thin_film_ior"),
                            n("base_diffuse_roughness"),
                        ],
                        [
                            n("coat_roughness"),
                            ((n("coat_ior") - 1.0) / (n("coat_ior") + 1.0)).powi(2),
                            n("coat_darkening"),
                            n("fuzz_roughness"),
                        ],
                        [
                            input("base_color"),
                            input("specular_roughness"),
                            input("base_metalness"),
                        ],
                        false,
                    )
                };
                shade(dest, 0)?;
                if let Some(sphere) = sphere {
                    unsafe { self.gl.viewport(0, 0, SIZE, SIZE) };
                    shade(sphere, 1)?;
                    unsafe { self.gl.viewport(0, 0, self.size, self.size) };
                }
                unsafe { self.reset_units() };
                Ok(())
            }
            _ => draw(dest, 8, 0, z, z, blank, false),
        }
    }

    fn integrate_normals(
        &self,
        source: NativeTexture,
        directx: bool,
        balance: f32,
    ) -> Result<NativeTexture, String> {
        let zero = [0.0; 4];
        let mut current = 0;
        let mut stage = |mode, params| {
            let next = current ^ 1;
            unsafe {
                self.draw_node(
                    self.spectrum[next].name,
                    70,
                    mode,
                    params,
                    zero,
                    &[self.spectrum[current].name],
                    false,
                )?;
            }
            current = next;
            Ok::<_, String>(())
        };
        unsafe {
            self.draw_node(
                self.spectrum[0].name,
                70,
                0,
                [f32::from(directx), 0.0, 0.0, 0.0],
                zero,
                &[source],
                false,
            )?;
        }
        for inverse in [false, true] {
            if inverse {
                stage(2, [balance, 0.0, 0.0, 0.0])?;
            }
            for axis in [0.0, 1.0] {
                let mut length = 2;
                while length <= self.size {
                    stage(if inverse { 3 } else { 1 }, [length as f32, axis, 0.0, 0.0])?;
                    length *= 2;
                }
            }
        }
        Ok(self.spectrum[current].name)
    }

    fn reduce_texture(
        &self,
        source: NativeTexture,
        op: i32,
        params: [f32; 4],
    ) -> Result<NativeTexture, String> {
        let zero = [0.0; 4];
        let mut input = source;
        let result = self
            .extrema
            .iter()
            .enumerate()
            .try_for_each(|(i, (size, dest))| {
                unsafe {
                    self.gl.viewport(0, 0, *size, *size);
                    self.draw_node(
                        dest.name,
                        op,
                        i32::from(i != 0),
                        params,
                        zero,
                        &[input],
                        false,
                    )?;
                }
                input = dest.name;
                Ok::<_, String>(())
            });
        unsafe { self.gl.viewport(0, 0, self.size, self.size) };
        result?;
        Ok(input)
    }

    fn flood_labels(
        &self,
        dest: NativeTexture,
        source: NativeTexture,
        threshold: f32,
        connectivity: i32,
    ) -> Result<(), String> {
        let gl = &self.gl;
        let zero = [0.0; 4];
        unsafe {
            self.draw_node(
                self.scratch[0].name,
                52,
                0,
                [threshold, 0.0, 0.0, 0.0],
                zero,
                &[source],
                false,
            )?;
            let query = gl.create_query()?;
            let result = (|| {
                let mut index = 0;
                for step in 1..=256 {
                    let next = index ^ 1;
                    self.draw_node(
                        self.scratch[next].name,
                        52,
                        1,
                        [connectivity as f32, 0.0, 0.0, 0.0],
                        zero,
                        &[self.scratch[index].name],
                        false,
                    )?;
                    // WebGL2 query results only become available on a later browser task.
                    if step % 8 == 0 && !cfg!(target_arch = "wasm32") {
                        gl.begin_query(glow::ANY_SAMPLES_PASSED, query);
                        let probe = self.draw_node(
                            dest,
                            52,
                            2,
                            zero,
                            zero,
                            &[self.scratch[index].name, self.scratch[next].name],
                            false,
                        );
                        gl.end_query(glow::ANY_SAMPLES_PASSED);
                        probe?;
                        if gl.get_query_parameter_u32(query, glow::QUERY_RESULT) == 0 {
                            return self.draw_node(
                                dest,
                                52,
                                3,
                                zero,
                                zero,
                                &[self.scratch[next].name],
                                false,
                            );
                        }
                    }
                    index = next;
                }
                if cfg!(target_arch = "wasm32") {
                    return self.draw_node(
                        dest,
                        52,
                        3,
                        zero,
                        zero,
                        &[self.scratch[index].name],
                        false,
                    );
                }
                Err("Flood Fill could not converge within 256 GPU passes; simplify the mask".into())
            })();
            gl.delete_query(query);
            result
        }
    }

    fn collect_region_bounds(&self, labels: NativeTexture) -> Result<NativeTexture, String> {
        let gl = &self.gl;
        let dest = self.scratch[0].name;
        let program = self.region_bounds_shader.name;
        self.rec(|r| r.bounds(dest, labels));
        unsafe {
            attach(gl, dest)?;
            gl.clear_buffer_f32_slice(glow::COLOR, 0, &[self.size as f32; 4]);
            gl.use_program(Some(program));
            gl.uniform_1_i32(
                gl.get_uniform_location(program, "extent").as_ref(),
                self.size,
            );
            gl.uniform_1_i32(gl.get_uniform_location(program, "labels").as_ref(), 0);
            gl.active_texture(glow::TEXTURE0);
            gl.bind_texture(glow::TEXTURE_2D, Some(labels));
            gl.enable(glow::BLEND);
            gl.blend_equation(glow::MIN);
            // WebGL2 always honours gl_PointSize and rejects this capability.
            let point_size = !cfg!(target_arch = "wasm32");
            if point_size {
                gl.enable(glow::PROGRAM_POINT_SIZE);
            }
            gl.draw_arrays(glow::POINTS, 0, self.size * self.size);
            if point_size {
                gl.disable(glow::PROGRAM_POINT_SIZE);
            }
            gl.disable(glow::BLEND);
            gl.blend_equation(glow::FUNC_ADD);
            gl.use_program(Some(self.node_shader.name));
        }
        Ok(dest)
    }

    fn project_caustics(
        &self,
        dest: NativeTexture,
        height: NativeTexture,
        source: i32,
        optical: [f32; 4],
        light: [f32; 4],
    ) -> Result<(), String> {
        let gl = &self.gl;
        let program = self.caustics_shader.name;
        unsafe {
            attach(gl, dest)?;
            gl.clear_buffer_f32_slice(glow::COLOR, 0, &[0.0, 0.0, 0.0, 1.0]);
            if light[3] == 0.0 || height == self.transparent.name {
                self.rec(|r| r.clear(dest, [0.0, 0.0, 0.0, 1.0]));
                return Ok(());
            }
            self.rec(|r| r.caustics(dest, height, source != 0, optical, light));
            gl.use_program(Some(program));
            let loc = |name| gl.get_uniform_location(program, name);
            gl.uniform_1_i32(loc("extent").as_ref(), self.size);
            gl.uniform_1_i32(loc("point_light").as_ref(), source);
            gl.uniform_4_f32_slice(loc("optical").as_ref(), &optical);
            gl.uniform_4_f32_slice(loc("light").as_ref(), &light);
            gl.uniform_1_i32(loc("height_tex").as_ref(), 0);
            gl.active_texture(glow::TEXTURE0);
            gl.bind_texture(glow::TEXTURE_2D, Some(height));
            let factors = [
                glow::BLEND_SRC_RGB,
                glow::BLEND_DST_RGB,
                glow::BLEND_SRC_ALPHA,
                glow::BLEND_DST_ALPHA,
                glow::BLEND_EQUATION_RGB,
                glow::BLEND_EQUATION_ALPHA,
            ]
            .map(|param| gl.get_parameter_i32(param) as u32);
            gl.enable(glow::BLEND);
            gl.blend_equation(glow::FUNC_ADD);
            gl.blend_func(glow::ONE, glow::ONE);
            gl.draw_arrays_instanced(glow::TRIANGLES, 0, 6, self.size * self.size);
            gl.disable(glow::BLEND);
            gl.blend_func_separate(factors[0], factors[1], factors[2], factors[3]);
            gl.blend_equation_separate(factors[4], factors[5]);
            gl.use_program(Some(self.node_shader.name));
        }
        Ok(())
    }

    fn mask_distance(
        &self,
        source: NativeTexture,
        threshold: f32,
        alpha: bool,
    ) -> Result<NativeTexture, String> {
        let zero = [0.0; 4];
        let mut index = 0;
        unsafe {
            self.draw_node(
                self.scratch[0].name,
                41,
                0,
                [threshold, f32::from(alpha), 0.0, 0.0],
                zero,
                &[source],
                false,
            )?;
            let mut jump = self.size / 2;
            while jump > 0 {
                let dest = index ^ 1;
                self.draw_node(
                    self.scratch[dest].name,
                    41,
                    1,
                    [jump as f32, 0.0, 0.0, 0.0],
                    zero,
                    &[self.scratch[index].name],
                    false,
                )?;
                index = dest;
                jump /= 2;
            }
            // An additional unit jump refines boundaries left by the coarse jumps.
            let dest = index ^ 1;
            self.draw_node(
                self.scratch[dest].name,
                41,
                1,
                [1.0, 0.0, 0.0, 0.0],
                zero,
                &[self.scratch[index].name],
                false,
            )?;
            Ok(self.scratch[dest].name)
        }
    }

    #[allow(clippy::too_many_arguments)]
    unsafe fn draw_node(
        &self,
        dest: NativeTexture,
        op: i32,
        mode: i32,
        p: [f32; 4],
        q: [f32; 4],
        sources: &[NativeTexture],
        has_mask: bool,
    ) -> Result<(), String> {
        let gl = &self.gl;
        self.rec(|r| r.draw(dest, op, mode, has_mask, p, q, sources));
        unsafe {
            attach(gl, dest)?;
            let loc = |name| gl.get_uniform_location(self.node_shader.name, name);
            gl.uniform_1_i32(loc("op").as_ref(), op);
            gl.uniform_1_i32(loc("mode").as_ref(), mode);
            gl.uniform_1_i32(loc("has_mask").as_ref(), has_mask as i32);
            gl.uniform_4_f32_slice(loc("p").as_ref(), &p);
            gl.uniform_4_f32_slice(loc("q").as_ref(), &q);
            // Pad a, b and mask_tex so stale bindings never alias `dest` (a WebGL error).
            let padded = (sources.len()..3).map(|_| &self.transparent.name);
            for (i, (name, &tex)) in ["a", "b", "mask_tex", "opacity_tex", "emission_tex"]
                .into_iter()
                .zip(sources.iter().chain(padded))
                .enumerate()
            {
                gl.active_texture(glow::TEXTURE0 + i as u32);
                gl.bind_texture(glow::TEXTURE_2D, Some(tex));
                gl.uniform_1_i32(loc(name).as_ref(), i as i32);
            }
            gl.draw_arrays(glow::TRIANGLES, 0, 3);
        }
        Ok(())
    }

    /// Binds the transparent texture to every sampler unit the shaders use. Samplers that a
    /// draw leaves unset default to unit 0, where imgui may have left the view texture; WebGL
    /// rejects draws that sample a texture attached to the bound framebuffer.
    unsafe fn reset_units(&self) {
        let gl = &self.gl;
        unsafe {
            for unit in 0..7 {
                gl.active_texture(glow::TEXTURE0 + unit);
                gl.bind_texture(glow::TEXTURE_2D, Some(self.transparent.name));
            }
            gl.active_texture(glow::TEXTURE0);
        }
    }

    unsafe fn render_view(&self, source: Option<&[u32]>, preview: Preview) {
        let gl = &self.gl;
        unsafe { self.reset_units() };
        let (index, geom, radius, center) = match preview.mesh {
            Mesh::Plane => (0, &self.plane, 3.8, Vec3::ZERO),
            Mesh::Sphere => (1, &self.sphere, 3.3, Vec3::ZERO),
            Mesh::Flat => (2, &self.quad, 1.0, Vec3::ZERO),
            Mesh::Box => (3, &self.cube, 3.8, Vec3::ZERO),
            Mesh::Suzanne | Mesh::Imported => {
                let slot = if preview.mesh == Mesh::Suzanne {
                    &self.suzanne
                } else {
                    &self.imported
                };
                let Some((mesh, center)) = slot else { return };
                (4, mesh, 3.9, *center)
            }
        };
        let model = Mat4::IDENTITY;
        let (sy, cy) = preview.yaw.sin_cos();
        let (sp, cp) = preview.pitch.sin_cos();
        let eye = Vec3::new(sy * cp, sp, cy * cp) * radius * preview.zoom;
        let aspect = self.view_size[0] as f32 / self.view_size[1] as f32;
        let mvp = if preview.mesh == Mesh::Flat {
            Mat4::from_scale(Vec3::new((1.0 / aspect).min(1.0), aspect.min(1.0), 1.0))
        } else {
            let fov = 2.0 * ((45f32.to_radians() * 0.5).tan() / aspect.min(1.0)).atan();
            Mat4::perspective_rh_gl(fov, aspect, 0.05, 48.0)
                * Mat4::look_at_rh(eye + center, center, Vec3::Y)
        };
        let source = source
            .and_then(|key| self.textures.get(key))
            .unwrap_or(&self.transparent);
        let height = self
            .view_maps
            .get("height")
            .and_then(|key| self.textures.get(key));
        let displacement =
            height.is_some() && preview.height_scale > 0.0 && preview.mesh != Mesh::Flat;
        let light_direction = Vec3::from_array(preview.light.direction).normalize();
        let up = if light_direction.dot(Vec3::Y).abs() > 0.95 {
            Vec3::Z
        } else {
            Vec3::Y
        };
        let light_matrix = Mat4::orthographic_rh_gl(-3.5, 3.5, -3.5, 3.5, 0.1, 16.0)
            * Mat4::look_at_rh(center + light_direction * 7.0, center, up);
        let shadows = preview.grid
            && preview.light.enabled
            && preview.light.shadows
            && preview.mesh != Mesh::Flat;
        unsafe {
            if shadows {
                gl.bind_framebuffer(glow::FRAMEBUFFER, Some(self.shadow_fbo.name));
                gl.viewport(0, 0, SHADOW_SIZE, SHADOW_SIZE);
                gl.enable(glow::DEPTH_TEST);
                gl.clear_color(1.0, 1.0, 1.0, 1.0);
                gl.clear(glow::COLOR_BUFFER_BIT | glow::DEPTH_BUFFER_BIT);
                gl.use_program(Some(self.shadow_shader.name));
                let loc = |name| gl.get_uniform_location(self.shadow_shader.name, name);
                gl.uniform_matrix_4_f32_slice(
                    loc("mvp").as_ref(),
                    false,
                    &light_matrix.to_cols_array(),
                );
                gl.uniform_matrix_4_f32_slice(loc("model").as_ref(), false, &model.to_cols_array());
                gl.uniform_1_i32(loc("mesh").as_ref(), index);
                gl.uniform_1_i32(loc("has_height").as_ref(), i32::from(displacement));
                gl.uniform_1_f32(loc("height_scale").as_ref(), preview.height_scale);
                gl.uniform_1_i32(loc("height_tex").as_ref(), 1);
                gl.active_texture(glow::TEXTURE1);
                gl.bind_texture(
                    glow::TEXTURE_2D,
                    Some(height.unwrap_or(&self.transparent).name),
                );
                gl.bind_vertex_array(Some(geom.vao));
                gl.draw_arrays(glow::TRIANGLES, 0, geom.count);
            }
            gl.bind_framebuffer(glow::FRAMEBUFFER, Some(self.view_fbo.name));
            gl.viewport(0, 0, self.view_size[0], self.view_size[1]);
            gl.enable(glow::DEPTH_TEST);
            let show_grid = preview.grid && preview.mesh != Mesh::Flat;
            if show_grid {
                let [r, g, b] = preview.grid_fill_color;
                gl.clear_color(r, g, b, 1.0);
            } else {
                gl.clear_color(0.050, 0.065, 0.085, 1.0);
            }
            gl.clear(glow::COLOR_BUFFER_BIT | glow::DEPTH_BUFFER_BIT);
            if show_grid {
                gl.use_program(Some(self.backdrop.name));
                let loc = |name| gl.get_uniform_location(self.backdrop.name, name);
                gl.uniform_matrix_4_f32_slice(loc("mvp").as_ref(), false, &mvp.to_cols_array());
                gl.uniform_matrix_4_f32_slice(loc("model").as_ref(), false, &model.to_cols_array());
                gl.uniform_1_i32(loc("mesh").as_ref(), 0);
                gl.uniform_1_i32(loc("has_height").as_ref(), 0);
                gl.uniform_3_f32_slice(loc("grid_color").as_ref(), &preview.grid_color);
                gl.uniform_3_f32_slice(loc("grid_fill_color").as_ref(), &preview.grid_fill_color);
                gl.uniform_1_f32(
                    loc("grid_line_thickness").as_ref(),
                    preview.grid_line_thickness,
                );
                gl.uniform_matrix_4_f32_slice(
                    loc("light_matrix").as_ref(),
                    false,
                    &light_matrix.to_cols_array(),
                );
                gl.uniform_1_i32(loc("shadow_enabled").as_ref(), i32::from(shadows));
                gl.uniform_1_f32(loc("shadow_softness").as_ref(), preview.light.softness);
                gl.uniform_1_f32(loc("light_intensity").as_ref(), preview.light.intensity);
                gl.uniform_1_i32(loc("shadow_tex").as_ref(), 6);
                gl.active_texture(glow::TEXTURE6);
                gl.bind_texture(glow::TEXTURE_2D, Some(self.shadow.name));
                gl.bind_vertex_array(Some(self.backdrop_mesh.vao));
                gl.enable(glow::CULL_FACE);
                gl.front_face(glow::CCW);
                gl.cull_face(glow::BACK);
                gl.draw_arrays(glow::TRIANGLES, 0, self.backdrop_mesh.count);
                gl.disable(glow::CULL_FACE);
            }
            gl.use_program(Some(self.view_shader.name));
            let loc = |name| gl.get_uniform_location(self.view_shader.name, name);
            gl.uniform_matrix_4_f32_slice(loc("mvp").as_ref(), false, &mvp.to_cols_array());
            gl.uniform_matrix_4_f32_slice(loc("model").as_ref(), false, &model.to_cols_array());
            gl.uniform_1_i32(loc("mesh").as_ref(), index);
            gl.uniform_1_i32(loc("material").as_ref(), 0);
            gl.uniform_1_i32(loc("has_height").as_ref(), i32::from(displacement));
            gl.uniform_1_i32(loc("displaced").as_ref(), i32::from(displacement));
            gl.uniform_1_f32(loc("height_scale").as_ref(), preview.height_scale);
            gl.uniform_1_i32(
                loc("light_enabled").as_ref(),
                i32::from(preview.light.enabled),
            );
            gl.uniform_3_f32_slice(loc("light_direction").as_ref(), &preview.light.direction);
            gl.uniform_3_f32_slice(loc("light_color").as_ref(), &preview.light.color);
            gl.uniform_3_f32_slice(loc("eye_position").as_ref(), &(eye + center).to_array());
            gl.uniform_1_f32(loc("light_intensity").as_ref(), preview.light.intensity);
            for (unit, channel) in [
                (1, "height"),
                (2, "normal"),
                (3, "specular_roughness"),
                (4, "ao"),
                (5, "emission_color"),
            ] {
                let texture = self
                    .view_maps
                    .get(channel)
                    .and_then(|key| self.textures.get(key));
                let (sampler, flag) = match channel {
                    "height" => ("height_tex", "has_height"),
                    "normal" => ("normal_tex", "has_normal"),
                    "specular_roughness" => ("roughness_tex", "has_roughness"),
                    "ao" => ("ao_tex", "has_ao"),
                    _ => ("emission_tex", "has_emission"),
                };
                if channel != "height" {
                    gl.uniform_1_i32(loc(flag).as_ref(), i32::from(texture.is_some()));
                }
                gl.uniform_1_i32(loc(sampler).as_ref(), unit);
                gl.active_texture(glow::TEXTURE0 + unit as u32);
                gl.bind_texture(
                    glow::TEXTURE_2D,
                    Some(texture.unwrap_or(&self.transparent).name),
                );
            }
            gl.active_texture(glow::TEXTURE0);
            gl.bind_texture(glow::TEXTURE_2D, Some(source.name));
            gl.bind_vertex_array(Some(geom.vao));
            gl.draw_arrays(glow::TRIANGLES, 0, geom.count);
        }
    }
}

fn cyclorama() -> Vec<[f32; 8]> {
    let floor = crate::import::GROUND;
    let bend_start = -1.65;
    let radius = 1.65;
    let mut profile = vec![(floor, 7.0, 0.0), (floor, bend_start, 7.0 - bend_start)];
    for i in 1..=24 {
        let t = i as f32 * std::f32::consts::FRAC_PI_2 / 24.0;
        profile.push((
            floor + radius * (1.0 - t.cos()),
            bend_start - radius * t.sin(),
            7.0 - bend_start + radius * t,
        ));
    }
    let (y, z, distance) = *profile.last().unwrap();
    profile.push((y + 6.0, z, distance + 6.0));
    profile
        .windows(2)
        .flat_map(|segment| {
            [
                (-7.0, 0),
                (7.0, 0),
                (7.0, 1),
                (-7.0, 0),
                (7.0, 1),
                (-7.0, 1),
            ]
            .map(|(x, row)| {
                let (y, z, d) = segment[row];
                [x, y, z, x * 2.0, d * 2.0, 0.0, 1.0, 0.0]
            })
        })
        .collect()
}

fn color<const N: usize>(pass: &Pass, key: &str, fallback: [f32; N]) -> [f32; N] {
    value(pass, key)
        .and_then(|v| v.as_array())
        .filter(|v| v.len() == N)
        .map_or(fallback, |v| {
            std::array::from_fn(|i| v[i].as_f64().unwrap() as f32)
        })
}

fn load_file(gl: &Rc<glow::Context>, path: &Path) -> Result<Texture, String> {
    let read = || -> Result<image::RgbaImage, image::ImageError> {
        let mut reader = image::ImageReader::open(path)?.with_guessed_format()?;
        let mut limits = image::Limits::default();
        limits.max_image_width = Some(8192);
        limits.max_image_height = Some(8192);
        reader.limits(limits);
        Ok(reader.decode()?.into_rgba8())
    };
    let pixels = read().map_err(|e| format!("{}: {e}", path.display()))?;
    let mut pixels = image::DynamicImage::ImageRgba8(pixels)
        .resize(
            IMAGE_SIZE,
            IMAGE_SIZE,
            image::imageops::FilterType::Triangle,
        )
        .into_rgba8();
    image::imageops::flip_vertical_in_place(&mut pixels);
    unsafe {
        rectangular_texture(
            gl,
            pixels.width() as i32,
            pixels.height() as i32,
            Some(pixels.as_raw()),
            glow::RGBA16F,
        )
    }
}

fn load_hald(gl: &Rc<glow::Context>, path: &Path) -> Result<Texture, String> {
    use image::{ColorType, ImageDecoder, ImageFormat, ImageReader};
    let load = || -> Result<Texture, String> {
        let reader = ImageReader::open(path)
            .and_then(ImageReader::with_guessed_format)
            .map_err(|e| e.to_string())?;
        if reader.format() != Some(ImageFormat::Png) {
            return Err("Hald lookup table is not a PNG".into());
        }
        let decoder = reader.into_decoder().map_err(|e| e.to_string())?;
        let (width, height) = decoder.dimensions();
        if width != height || !(2u32..=16).any(|level| level.pow(3) == width) {
            return Err(format!(
                "Expected a square level 2–16 Hald PNG, got {width} × {height}"
            ));
        }
        let size = width as i32;
        let max = unsafe { gl.get_parameter_i32(glow::MAX_TEXTURE_SIZE) };
        if size > max {
            return Err(format!(
                "Hald PNG exceeds this GPU's {max}-pixel texture limit"
            ));
        }
        let depth = decoder.color_type();
        let image = image::DynamicImage::from_decoder(decoder).map_err(|e| e.to_string())?;
        let texture = unsafe {
            if matches!(
                depth,
                ColorType::Rgb16 | ColorType::Rgba16 | ColorType::L16 | ColorType::La16
            ) {
                let pixels = image.into_rgba16();
                let data = std::slice::from_raw_parts(
                    pixels.as_raw().as_ptr().cast::<u8>(),
                    pixels.as_raw().len() * 2,
                );
                upload_texture(
                    gl,
                    size,
                    size,
                    Some(data),
                    glow::RGBA16,
                    glow::UNSIGNED_SHORT,
                )
            } else {
                let pixels = image.into_rgba8();
                upload_texture(
                    gl,
                    size,
                    size,
                    Some(pixels.as_raw()),
                    glow::RGBA8,
                    glow::UNSIGNED_BYTE,
                )
            }
        }?;
        let status = unsafe { gl.get_error() };
        if status != glow::NO_ERROR {
            return Err(format!(
                "Could not upload Hald texture (OpenGL 0x{status:x})"
            ));
        }
        Ok(texture)
    };
    load().map_err(|error| format!("{}: {error}", path.display()))
}

fn cube() -> Vec<[f32; 8]> {
    let mut result = Vec::new();
    for (n, right, up) in [
        (Vec3::Z, Vec3::X, Vec3::Y),
        (-Vec3::Z, -Vec3::X, Vec3::Y),
        (Vec3::X, -Vec3::Z, Vec3::Y),
        (-Vec3::X, Vec3::Z, Vec3::Y),
        (Vec3::Y, Vec3::X, -Vec3::Z),
        (-Vec3::Y, Vec3::X, Vec3::Z),
    ] {
        for y in 0..64 {
            for x in 0..64 {
                for (dx, dy) in [(0, 0), (1, 0), (1, 1), (0, 0), (1, 1), (0, 1)] {
                    let (u, v) = ((x + dx) as f32 / 64.0, (y + dy) as f32 / 64.0);
                    let mut p = (n + right * (u * 2.0 - 1.0) + up * (v * 2.0 - 1.0)) * 0.72;
                    p.y += crate::import::GROUND + 0.80;
                    result.push([p.x, p.y, p.z, u, v, n.x, n.y, n.z]);
                }
            }
        }
    }

    result
}

fn material_maps(plan: &Evaluation, source: Option<&[u32]>) -> BTreeMap<&'static str, Address> {
    let Some(selected) =
        source.and_then(|source| plan.passes.iter().find(|pass| pass.key == source))
    else {
        return BTreeMap::new();
    };
    let Some(ports) = spec(&selected.kind).map(|spec| spec.outputs()) else {
        return BTreeMap::new();
    };
    if !ports.contains(&"height") || !ports.contains(&"base_color") {
        return BTreeMap::new();
    }
    let mut root = selected.key.clone();
    if selected.output != ports[0] {
        root.pop();
    }
    ports
        .iter()
        .enumerate()
        .filter_map(|(index, &name)| {
            if name == "normal"
                && matches!(
                    selected.kind.as_str(),
                    "material_channels" | "material_transform"
                )
                && !selected.inputs.contains_key("normal")
            {
                return None;
            }
            let mut key = root.clone();
            if index > 0 {
                key.push(index as u32);
            }
            plan.passes
                .iter()
                .any(|pass| pass.key == key)
                .then_some((name, key))
        })
        .collect()
}
fn projective_uv(corners: [Vec2; 4]) -> Option<Mat3> {
    let turns: [f32; 4] = std::array::from_fn(|i| {
        let b = corners[(i + 1) % 4];
        (b - corners[i]).perp_dot(corners[(i + 2) % 4] - b)
    });
    if !turns.iter().all(|&v| v > 1e-6) && !turns.iter().all(|&v| v < -1e-6) {
        return None;
    }
    let [bl, br, tr, tl] = corners;
    // Solve the perspective terms so all four unit-square corners land exactly.
    let (ex, ey) = (br - tr, tl - tr);
    let delta = tr - br - tl + bl;
    let det = ex.perp_dot(ey);
    let (g, h) = (delta.perp_dot(ey) / det, ex.perp_dot(delta) / det);
    let from_uv = Mat3::from_cols(
        (br * (1.0 + g) - bl).extend(g),
        (tl * (1.0 + h) - bl).extend(h),
        bl.extend(1.0),
    );
    Some(from_uv.inverse())
}

fn default_material_channel(name: &str) -> [f32; 4] {
    if name == "normal" {
        return [0.5, 0.5, 1.0, 1.0];
    }
    if name == "mask" {
        return [0.0, 0.0, 0.0, 1.0];
    }
    debug_assert!(MATERIAL_MAPS.contains(&name));
    match spec("material_channels").and_then(|spec| {
        spec.fields
            .iter()
            .find(|(key, _, _)| *key == name)
            .map(|(_, _, field)| *field)
    }) {
        Some(Field::Color(value)) => value,
        Some(Field::Color3([r, g, b])) => [r, g, b, 1.0],
        Some(Field::Number(value, ..)) => [value, value, value, 1.0],
        _ => unreachable!("Material map has no default: {name}"),
    }
}

fn field(pass: &Pass, name: &str) -> Option<Field> {
    spec(&pass.kind)?
        .fields
        .iter()
        .find(|f| f.0 == name)
        .map(|f| f.2)
}

fn value<'a>(pass: &'a Pass, name: &str) -> Option<&'a serde_json::Value> {
    pass.params
        .get(name)
        .filter(|v| field(pass, name).is_some_and(|f| f.accepts(v)))
}

unsafe fn attach(gl: &glow::Context, texture: NativeTexture) -> Result<(), String> {
    unsafe {
        gl.framebuffer_texture_2d(
            glow::FRAMEBUFFER,
            glow::COLOR_ATTACHMENT0,
            glow::TEXTURE_2D,
            Some(texture),
            0,
        );
        let status = gl.check_framebuffer_status(glow::FRAMEBUFFER);
        if status != glow::FRAMEBUFFER_COMPLETE {
            return Err(format!("Incomplete framebuffer 0x{status:x}"));
        }
    }
    Ok(())
}

unsafe fn texture(
    gl: &Rc<glow::Context>,
    size: i32,
    pixel: Option<&[u8]>,
) -> Result<Texture, String> {
    unsafe { rectangular_texture(gl, size, size, pixel, glow::RGBA16F) }
}

unsafe fn rectangular_texture(
    gl: &Rc<glow::Context>,
    width: i32,
    height: i32,
    pixel: Option<&[u8]>,
    format: u32,
) -> Result<Texture, String> {
    // GLSL ES only accepts byte data for RGBA8 and float data for float formats.
    if cfg!(target_arch = "wasm32") && format != glow::RGBA8 {
        if let Some(pixel) = pixel {
            let floats: Vec<u8> = pixel
                .iter()
                .flat_map(|&b| (f32::from(b) / 255.0).to_ne_bytes())
                .collect();
            return unsafe {
                upload_texture(gl, width, height, Some(&floats), format, glow::FLOAT)
            };
        }
    }
    let pixel_type = if pixel.is_some() || format == glow::RGBA8 {
        glow::UNSIGNED_BYTE
    } else {
        glow::FLOAT
    };
    unsafe { upload_texture(gl, width, height, pixel, format, pixel_type) }
}

unsafe fn upload_texture(
    gl: &Rc<glow::Context>,
    width: i32,
    height: i32,
    pixel: Option<&[u8]>,
    format: u32,
    pixel_type: u32,
) -> Result<Texture, String> {
    unsafe {
        let name = gl.create_texture()?;
        gl.bind_texture(glow::TEXTURE_2D, Some(name));
        for (key, val) in [
            (glow::TEXTURE_MIN_FILTER, glow::LINEAR),
            (glow::TEXTURE_MAG_FILTER, glow::LINEAR),
            (glow::TEXTURE_WRAP_S, glow::CLAMP_TO_EDGE),
            (glow::TEXTURE_WRAP_T, glow::CLAMP_TO_EDGE),
        ] {
            gl.tex_parameter_i32(glow::TEXTURE_2D, key, val as i32);
        }
        gl.tex_image_2d(
            glow::TEXTURE_2D,
            0,
            format as i32,
            width,
            height,
            0,
            glow::RGBA,
            pixel_type,
            glow::PixelUnpackData::Slice(pixel),
        );
        Ok(Texture {
            gl: gl.clone(),
            name,
            format,
            width,
            height,
        })
    }
}

/// Converts desktop GLSL 3.30 core sources to the WebGL2 GLSL ES 3.00 dialect.
#[cfg(target_arch = "wasm32")]
fn web_shader(source: &str) -> String {
    // Sources may have CRLF line endings; the body keeps its own first line break.
    const HEAD: &str =
        "#version 300 es\nprecision highp float;\nprecision highp int;\nprecision highp sampler2D;";
    match source.strip_prefix("#version 330 core") {
        Some(body) => format!("{HEAD}{body}"),
        None => source.to_owned(),
    }
}

unsafe fn program(gl: &Rc<glow::Context>, vertex: &str, fragment: &str) -> Result<Program, String> {
    unsafe {
        let p = Program {
            gl: gl.clone(),
            name: gl.create_program()?,
        };
        for (ty, src) in [
            (glow::VERTEX_SHADER, vertex),
            (glow::FRAGMENT_SHADER, fragment),
        ] {
            let s = gl.create_shader(ty)?;
            #[cfg(target_arch = "wasm32")]
            let src = &web_shader(src);
            gl.shader_source(s, src);
            gl.compile_shader(s);
            if !gl.get_shader_compile_status(s) {
                let log = gl.get_shader_info_log(s);
                gl.delete_shader(s);
                return Err(log);
            }
            gl.attach_shader(p.name, s);
            gl.delete_shader(s);
        }
        gl.link_program(p.name);
        if !gl.get_program_link_status(p.name) {
            return Err(gl.get_program_info_log(p.name));
        }
        Ok(p)
    }
}

unsafe fn mesh(gl: &Rc<glow::Context>, vertices: &[[f32; 8]]) -> Result<MeshBuffer, String> {
    unsafe {
        let vao = gl.create_vertex_array()?;
        let vbo = match gl.create_buffer() {
            Ok(vbo) => vbo,
            Err(e) => {
                gl.delete_vertex_array(vao);
                return Err(e);
            }
        };
        gl.bind_vertex_array(Some(vao));
        gl.bind_buffer(glow::ARRAY_BUFFER, Some(vbo));
        let bytes = std::slice::from_raw_parts(
            vertices.as_ptr().cast::<u8>(),
            std::mem::size_of_val(vertices),
        );
        gl.buffer_data_u8_slice(glow::ARRAY_BUFFER, bytes, glow::STATIC_DRAW);
        for (index, count, offset) in [(0, 3, 0), (1, 2, 12), (2, 3, 20)] {
            gl.vertex_attrib_pointer_f32(index, count, glow::FLOAT, false, 32, offset);
            gl.enable_vertex_attrib_array(index);
        }
        gl.bind_vertex_array(None);
        Ok(MeshBuffer {
            gl: gl.clone(),
            vao,
            vbo,
            count: vertices.len() as i32,
        })
    }
}

fn quad(plane: bool) -> [[f32; 8]; 6] {
    let v = |x, y: f32, u, v| {
        if plane {
            [x, 0.0, -y, u, v, 0.0, 1.0, 0.0]
        } else {
            [x, y, 0.0, u, v, 0.0, 0.0, 1.0]
        }
    };
    let a = v(-1.0, -1.0, 0.0, 0.0);
    let b = v(1.0, -1.0, 1.0, 0.0);
    let c = v(1.0, 1.0, 1.0, 1.0);
    let d = v(-1.0, 1.0, 0.0, 1.0);
    [a, b, c, a, c, d]
}

fn plane() -> Vec<[f32; 8]> {
    const DIVISIONS: i32 = 192;
    let vertex = |x: i32, y: i32| {
        let (u, v) = (x as f32 / DIVISIONS as f32, y as f32 / DIVISIONS as f32);
        [
            u * 2.0 - 1.0,
            crate::import::GROUND + 0.25,
            1.0 - v * 2.0,
            u,
            v,
            0.0,
            1.0,
            0.0,
        ]
    };
    let mut vertices = Vec::new();
    for y in 0..DIVISIONS {
        for x in 0..DIVISIONS {
            let (a, b, c, d) = (
                vertex(x, y),
                vertex(x + 1, y),
                vertex(x + 1, y + 1),
                vertex(x, y + 1),
            );
            vertices.extend([a, b, c, a, c, d]);
        }
    }
    vertices
}

fn sphere() -> Vec<[f32; 8]> {
    const U: i32 = 256;
    const V: i32 = 128;
    let vertex = |u: i32, v: i32| {
        let u = u as f32 / U as f32;
        let v = v as f32 / V as f32;
        let (s, c) = ((u - 0.5) * std::f32::consts::TAU).sin_cos();
        let (r, y) = ((1.0 - v) * std::f32::consts::PI).sin_cos();
        let (x, z) = (s * r, c * r);
        [x, y, z, u, v, x, y, z]
    };
    let mut vertices = Vec::new();
    for v in 0..V {
        for u in 0..U {
            let (a, b, c, d) = (
                vertex(u, v),
                vertex(u + 1, v),
                vertex(u + 1, v + 1),
                vertex(u, v + 1),
            );
            vertices.extend([a, b, c, a, c, d]);
        }
    }
    vertices
}

#[cfg(test)]
mod preview_tests {
    use super::*;
    use patachon_core::{Material, Port};

    #[test]
    fn resolves_material_channels_even_when_the_selected_output_is_height() {
        let mut doc = Material::default();
        let material = doc.graph.add("material_channels", [0.0, 0.0]);
        doc.output = Some(Port::new(material, "height"));
        let plan = Evaluation::compile(&doc).unwrap();
        let maps = material_maps(&plan, plan.output.as_deref());
        assert_eq!(maps.len(), MATERIAL_MAPS.len() - 1);
        assert!(!maps.contains_key("normal"));
        assert_eq!(maps["base_color"], vec![material]);
        assert_eq!(Some(&maps["height"]), plan.output.as_ref());
        let plain = doc.graph.add("solid", [0.0, 0.0]);
        doc.output = Some(Port::new(plain, "out"));
        let plan = Evaluation::compile(&doc).unwrap();
        assert!(material_maps(&plan, plan.output.as_deref()).is_empty());
    }

    #[test]
    fn built_in_displacement_meshes_have_dense_faces_and_valid_normals() {
        assert!(plane().len() >= 192 * 192 * 6);
        assert!(sphere().len() >= 256 * 128 * 6);
        assert!(cube().len() >= 6 * 64 * 64 * 6);
        for vertex in plane().into_iter().chain(sphere()).chain(cube()) {
            assert!(vertex.iter().all(|v| v.is_finite()));
            assert!((Vec3::new(vertex[5], vertex[6], vertex[7]).length() - 1.0).abs() < 0.0001);
        }
    }
}
