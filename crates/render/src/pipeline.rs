use glam::{Mat4, Vec3};
use glow::{HasContext, NativeFramebuffer, NativeProgram, NativeTexture};
use patachon_core::{
    Address, DirtyTracker, Evaluation, Field, Pass, layer_port, layer_slots, spec,
};
use std::{collections::BTreeMap, rc::Rc};

const SIZE: i32 = 256;
const VIEW: i32 = 768;

#[derive(Clone, Copy, PartialEq, Eq)]
pub enum Mesh {
    Plane,
    Sphere,
    Flat,
}

struct Texture {
    gl: Rc<glow::Context>,
    name: NativeTexture,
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
    vao: glow::NativeVertexArray,
    vbo: glow::NativeBuffer,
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
    name: glow::NativeRenderbuffer,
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
    view_shader: Program,
    fbo: Framebuffer,
    view_fbo: Framebuffer,
    _depth: Depth,
    transparent: Texture,
    white: Texture,
    scratch: [Texture; 2],
    view: Texture,
    quad: MeshBuffer,
    plane: MeshBuffer,
    sphere: MeshBuffer,
    textures: BTreeMap<Address, Texture>,
    dirty: DirtyTracker,
    view_stamp: Option<(Option<Address>, Mesh, u32)>,
}

impl Pipeline {
    pub fn new(gl: Rc<glow::Context>) -> Result<Self, String> {
        unsafe {
            let node_shader = program(
                &gl,
                include_str!("fullscreen.vert"),
                include_str!("nodes.frag"),
            )?;
            let view_shader = program(&gl, include_str!("mesh.vert"), include_str!("mesh.frag"))?;
            let fbo = Framebuffer {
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
            let transparent = texture(&gl, 1, Some(&[0, 0, 0, 0]))?;
            let white = texture(&gl, 1, Some(&[255, 255, 255, 255]))?;
            let scratch = [texture(&gl, SIZE, None)?, texture(&gl, SIZE, None)?];
            let quad = mesh(&gl, &quad(false))?;
            let plane = mesh(&gl, &self::quad(true))?;
            let sphere = mesh(&gl, &sphere())?;
            Ok(Self {
                gl,
                node_shader,
                view_shader,
                fbo,
                view_fbo,
                _depth: depth,
                transparent,
                white,
                scratch,
                view,
                quad,
                plane,
                sphere,
                textures: BTreeMap::new(),
                dirty: DirtyTracker::default(),
                view_stamp: None,
            })
        }
    }

    pub fn preview(&self, key: &[u32]) -> Option<NativeTexture> {
        self.textures.get(key).map(|t| t.name)
    }

    pub fn view_texture(&self) -> NativeTexture {
        self.view.name
    }

    pub fn prune(&mut self, plan: &Evaluation) {
        let live: std::collections::BTreeSet<_> = plan.passes.iter().map(|p| &p.key).collect();
        self.textures.retain(|key, _| live.contains(key));
    }

    pub fn update(&mut self, plan: &Evaluation, mesh: Mesh, angle: f32) -> Result<(), String> {
        let dirty = self.dirty.update(plan);
        let result = (|| unsafe {
            let gl = &self.gl;
            gl.disable(glow::BLEND);
            gl.disable(glow::SCISSOR_TEST);
            gl.disable(glow::CULL_FACE);
            gl.disable(glow::DEPTH_TEST);
            gl.bind_framebuffer(glow::FRAMEBUFFER, Some(self.fbo.name));
            gl.viewport(0, 0, SIZE, SIZE);
            gl.bind_vertex_array(Some(self.quad.vao));
            gl.use_program(Some(self.node_shader.name));
            for pass in &plan.passes {
                if dirty.contains(&pass.key) {
                    if !self.textures.contains_key(&pass.key) {
                        self.textures
                            .insert(pass.key.clone(), texture(gl, SIZE, None)?);
                    }
                    self.render_pass(pass, self.textures[&pass.key].name)?;
                }
            }
            let stamp = (plan.output.clone(), mesh, angle.to_bits());
            if self.view_stamp.as_ref() != Some(&stamp)
                || plan.output.as_ref().is_some_and(|p| dirty.contains(p))
            {
                self.render_view(plan.output.as_deref(), mesh, angle);
                self.view_stamp = Some(stamp);
            }
            let status = gl.get_error();
            if status != glow::NO_ERROR {
                return Err(format!("OpenGL render error 0x{status:x}"));
            }
            Ok(())
        })();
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

    unsafe fn render_pass(&self, pass: &Pass, dest: NativeTexture) -> Result<(), String> {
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
        let draw = |dest, op, mode, p, q, sources, mask| unsafe {
            self.draw_node(dest, op, mode, p, q, sources, mask)
        };
        let z = [0.0; 4];
        let blank = [empty; 3];
        match pass.kind.as_str() {
            "rectangle" => draw(
                dest,
                0,
                0,
                [n("width"), n("height"), n("x"), n("y")],
                [n("radius"), n("softness"), 0.0, 0.0],
                blank,
                false,
            ),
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
            "multiply" => {
                let a = if pass.inputs.contains_key("base") {
                    input("base")
                } else {
                    self.white.name
                };
                draw(
                    dest,
                    4,
                    1,
                    [1.0, 0.0, 0.0, 0.0],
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
                        [opacity, 0.0, 0.0, 0.0],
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
                [n("scale"), n("seed"), n("octaves"), SIZE as f32],
                z,
                blank,
                false,
            ),
            "blur" => {
                let mode = choice("blur");
                let r = n("radius");
                if mode == 2 {
                    let (sin, cos) = n("angle").to_radians().sin_cos();
                    draw(
                        dest,
                        6,
                        mode,
                        [r, cos, sin, 0.0],
                        z,
                        [input("in"), empty, empty],
                        false,
                    )
                } else {
                    draw(
                        self.scratch[0].name,
                        6,
                        mode,
                        [r, 1.0, 0.0, 0.0],
                        z,
                        [input("in"), empty, empty],
                        false,
                    )?;
                    draw(
                        dest,
                        6,
                        mode,
                        [r, 0.0, 1.0, 0.0],
                        z,
                        [self.scratch[0].name, empty, empty],
                        false,
                    )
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
            _ => draw(dest, 8, 0, z, z, blank, false),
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
        sources: [NativeTexture; 3],
        has_mask: bool,
    ) -> Result<(), String> {
        let gl = &self.gl;
        unsafe {
            attach(gl, dest)?;
            let loc = |name| gl.get_uniform_location(self.node_shader.name, name);
            gl.uniform_1_i32(loc("op").as_ref(), op);
            gl.uniform_1_i32(loc("mode").as_ref(), mode);
            gl.uniform_1_i32(loc("has_mask").as_ref(), has_mask as i32);
            gl.uniform_4_f32_slice(loc("p").as_ref(), &p);
            gl.uniform_4_f32_slice(loc("q").as_ref(), &q);
            for (i, (name, tex)) in ["a", "b", "mask_tex"].into_iter().zip(sources).enumerate() {
                gl.active_texture(glow::TEXTURE0 + i as u32);
                gl.bind_texture(glow::TEXTURE_2D, Some(tex));
                gl.uniform_1_i32(loc(name).as_ref(), i as i32);
            }
            gl.draw_arrays(glow::TRIANGLES, 0, 3);
        }
        Ok(())
    }

    unsafe fn render_view(&self, source: Option<&[u32]>, mesh: Mesh, angle: f32) {
        let gl = &self.gl;
        let (index, geom, eye) = match mesh {
            Mesh::Plane => (0, &self.plane, Vec3::new(1.85, 2.05, 2.55)),
            Mesh::Sphere => (1, &self.sphere, Vec3::new(0.0, 0.2, 3.0)),
            Mesh::Flat => (2, &self.quad, Vec3::Z),
        };
        let mvp = Mat4::perspective_rh_gl(45f32.to_radians(), 1.0, 0.1, 20.0)
            * Mat4::look_at_rh(eye, Vec3::ZERO, Vec3::Y)
            * Mat4::from_rotation_y(angle);
        let source = source
            .and_then(|key| self.textures.get(key))
            .unwrap_or(&self.transparent);
        unsafe {
            gl.bind_framebuffer(glow::FRAMEBUFFER, Some(self.view_fbo.name));
            gl.viewport(0, 0, VIEW, VIEW);
            gl.enable(glow::DEPTH_TEST);
            gl.clear_color(0.050, 0.065, 0.085, 1.0);
            gl.clear(glow::COLOR_BUFFER_BIT | glow::DEPTH_BUFFER_BIT);
            gl.use_program(Some(self.view_shader.name));
            let loc = |name| gl.get_uniform_location(self.view_shader.name, name);
            gl.uniform_matrix_4_f32_slice(loc("mvp").as_ref(), false, &mvp.to_cols_array());
            gl.uniform_1_i32(loc("mesh").as_ref(), index);
            gl.uniform_1_i32(loc("material").as_ref(), 0);
            gl.active_texture(glow::TEXTURE0);
            gl.bind_texture(glow::TEXTURE_2D, Some(source.name));
            gl.bind_vertex_array(Some(geom.vao));
            gl.draw_arrays(glow::TRIANGLES, 0, geom.count);
        }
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
            glow::RGBA16F as i32,
            size,
            size,
            0,
            glow::RGBA,
            if pixel.is_some() {
                glow::UNSIGNED_BYTE
            } else {
                glow::FLOAT
            },
            glow::PixelUnpackData::Slice(pixel),
        );
        Ok(Texture {
            gl: gl.clone(),
            name,
        })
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

fn sphere() -> Vec<[f32; 8]> {
    const U: i32 = 64;
    const V: i32 = 32;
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
