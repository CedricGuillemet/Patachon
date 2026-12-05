#![cfg_attr(all(windows, not(debug_assertions)), windows_subsystem = "windows")]

mod editor;
mod options;
mod script;

use dear_imgui_glow::{ExternalTextureId, GlowRenderer};
use dear_imgui_rs::{ConfigFlags, Context};
use dear_imgui_winit::{HiDpiMode, WinitPlatform};
use glow::HasContext;
use glutin::{
    config::ConfigTemplateBuilder,
    context::{
        ContextApi, ContextAttributesBuilder, GlProfile, NotCurrentGlContext,
        PossiblyCurrentContext, Version,
    },
    display::{GetGlDisplay, GlDisplay},
    surface::{GlSurface, Surface, SurfaceAttributesBuilder, SwapInterval, WindowSurface},
};
use patachon_render::{Pipeline, Preview};
use raw_window_handle::HasWindowHandle;
use std::{
    collections::{BTreeMap, BTreeSet},
    error::Error,
    num::NonZeroU32,
    sync::Arc,
    time::Instant,
};
use winit::{
    application::ApplicationHandler,
    dpi::LogicalSize,
    event::WindowEvent,
    event_loop::{ActiveEventLoop, EventLoop, EventLoopProxy},
    window::{Window, WindowId},
};

type Result<T> = std::result::Result<T, Box<dyn Error>>;

struct Desktop {
    pipeline: Pipeline,
    renderer: GlowRenderer,
    platform: WinitPlatform,
    imgui: Context,
    gl_context: PossiblyCurrentContext,
    surface: Surface<WindowSurface>,
    window: Arc<Window>,
    editor: editor::Editor,
    texture_ids: BTreeMap<glow::NativeTexture, ExternalTextureId>,
    thumbnails: BTreeMap<&'static str, dear_imgui_rs::TextureId>,
    last_preview: Option<Preview>,
    last_frame: Instant,
    title: String,
    options_path: Option<std::path::PathBuf>,
    applied_options: options::Options,
}

impl Desktop {
    fn new(loop_: &ActiveEventLoop, script_events: EventLoopProxy<script::Event>) -> Result<Self> {
        let mut editor = editor::Editor::new(script_events);
        let options_path = match options::Options::path() {
            Ok(path) => {
                match options::Options::load(&path) {
                    Ok(options) => editor.options = options,
                    Err(error) => {
                        editor.message(format!("Could not load {}: {error}", path.display()))
                    }
                }
                Some(path)
            }
            Err(error) => {
                editor.message(format!("Could not locate options.json: {error}"));
                None
            }
        };
        let applied_options = editor.options.clone();
        let title = editor.title();
        let attrs = Window::default_attributes()
            .with_title(&title)
            .with_inner_size(LogicalSize::new(1440, 900));
        let (window, config) = glutin_winit::DisplayBuilder::new()
            .with_window_attributes(Some(attrs))
            .build(loop_, ConfigTemplateBuilder::new(), |mut configs| {
                configs.next().expect("No OpenGL pixel format")
            })?;
        let window = Arc::new(window.ok_or("No desktop window created")?);
        let handle = window.window_handle()?.as_raw();
        let version = if cfg!(target_os = "macos") {
            Version::new(4, 1)
        } else {
            Version::new(3, 3)
        };
        let attrs = ContextAttributesBuilder::new()
            .with_profile(GlProfile::Core)
            .with_context_api(ContextApi::OpenGl(Some(version)))
            .build(Some(handle));
        let display = config.display();
        // CGL selects Apple's forward-compatible core profile through the requested version.
        let gl_context = unsafe { display.create_context(&config, &attrs)? };
        let size = window.inner_size();
        let nonzero = |n: u32| NonZeroU32::new(n.max(1)).unwrap();
        let attrs = SurfaceAttributesBuilder::<WindowSurface>::new().build(
            handle,
            nonzero(size.width),
            nonzero(size.height),
        );
        let surface = unsafe { display.create_window_surface(&config, &attrs)? };
        let gl_context = gl_context.make_current(&surface)?;
        if let Err(e) = surface.set_swap_interval(&gl_context, SwapInterval::Wait(nonzero(1))) {
            eprintln!("Could not enable VSync: {e}");
        }
        let gl = unsafe {
            glow::Context::from_loader_function_cstr(|s| display.get_proc_address(s).cast())
        };
        let mut imgui = Context::create();
        let fonts = unsafe {
            [
                dear_imgui_rs::FontSource::ttf_data_with_size(
                    include_bytes!("../assets/GoogleSans.ttf"),
                    16.0,
                ),
                dear_imgui_rs::FontSource::ttf_data_with_size(
                    include_bytes!("../assets/FontAwesome-Solid.ttf"),
                    16.0,
                ),
            ]
        };
        imgui.font_atlas().add_font(&fonts);
        applied_options.colors.apply(imgui.style_mut());
        imgui.io_mut().set_config_flags(ConfigFlags::DOCKING_ENABLE);
        imgui.io_mut().set_config_input_text_cursor_blink(false);
        let mut platform = WinitPlatform::new(&mut imgui)?;
        platform.attach_window(Arc::clone(&window), HiDpiMode::Default, &mut imgui)?;
        let mut renderer = GlowRenderer::new(gl, &mut imgui)?;
        let mut pipeline = match Pipeline::new(
            renderer
                .gl_context()
                .ok_or("No renderer GL context")?
                .clone(),
        ) {
            Ok(pipeline) => pipeline,
            Err(error) => {
                if let Err(e) = renderer.shutdown(&mut imgui) {
                    eprintln!("{e}");
                }
                if let Err(e) = platform.shutdown(&mut imgui) {
                    eprintln!("{e}");
                }
                return Err(error.into());
            }
        };
        let mut thumbnails = BTreeMap::new();
        let assets: &[(&str, &[u8])] = include!(concat!(env!("OUT_DIR"), "/thumbnails.rs"));
        for &(name, png) in assets {
            let texture = pipeline.thumbnail(name, png)?;
            thumbnails.insert(
                name,
                renderer.register_external_texture(texture)?.texture_id(),
            );
        }
        Ok(Self {
            pipeline,
            renderer,
            platform,
            imgui,
            gl_context,
            surface,
            window,
            editor,
            texture_ids: BTreeMap::new(),
            thumbnails,
            last_preview: None,
            last_frame: Instant::now(),
            title,
            options_path,
            applied_options,
        })
    }

    fn draw(&mut self) -> Result<()> {
        let size = self.window.inner_size();
        if size.width == 0 || size.height == 0 {
            return Ok(());
        }
        let now = Instant::now();
        self.imgui
            .io_mut()
            .set_delta_time((now - self.last_frame).as_secs_f32().max(0.00001));
        self.last_frame = now;
        if self.applied_options != self.editor.options {
            self.editor.options.colors.apply(self.imgui.style_mut());
            self.applied_options = self.editor.options.clone();
            if let Some(path) = &self.options_path
                && let Err(error) = self.applied_options.save(path)
            {
                self.editor
                    .message(format!("Could not save {}: {error}", path.display()));
            }
        }
        if let Some(path) = self.editor.take_mesh_import() {
            let result = self.pipeline.load_preview_mesh(&path);
            if result.is_ok() {
                self.last_preview = None;
            }
            self.editor.mesh_imported(&path, result);
        }
        let changed = self.editor.prepare();
        if self.editor.take_renderer_reset() {
            self.pipeline.reset_document();
        }
        let retry = self.editor.take_shader_retry();
        let plan = &self.editor.evaluation;
        let recompile = retry
            .as_ref()
            .and_then(|address| plan.previews.get(address));
        if let Some(key) = recompile {
            self.pipeline.retry_shader(key.clone());
        }
        let preview = self.editor.preview();
        if changed || recompile.is_some() || self.last_preview != Some(preview) {
            self.pipeline
                .update(plan, preview, self.editor.document_directory())?;
            self.last_preview = Some(preview);
        }
        let view = self.pipeline.view_texture();
        let desired: BTreeSet<_> = plan
            .previews
            .values()
            .filter_map(|key| self.pipeline.preview(key))
            .chain([view])
            .collect();
        let obsolete: Vec<_> = self
            .texture_ids
            .keys()
            .filter(|key| !desired.contains(key))
            .copied()
            .collect();
        for key in obsolete {
            self.renderer
                .unregister_external_texture(self.texture_ids[&key])?;
            self.texture_ids.remove(&key);
        }
        self.pipeline.prune(plan);
        for key in desired {
            if let std::collections::btree_map::Entry::Vacant(slot) = self.texture_ids.entry(key) {
                slot.insert(self.renderer.register_external_texture(key)?);
            }
        }
        let previews = plan
            .previews
            .iter()
            .filter_map(|(path, key)| {
                self.pipeline
                    .preview(key)
                    .map(|texture| (path.clone(), self.texture_ids[&texture].texture_id()))
            })
            .collect();
        self.editor.diagnostics(self.pipeline.diagnostics());
        self.platform.prepare_frame(&mut self.imgui, &self.window)?;
        let ui = self.imgui.frame();
        self.editor.draw(
            ui,
            &previews,
            self.texture_ids[&view].texture_id(),
            &self.thumbnails,
        )?;
        let title = self.editor.title();
        if title != self.title {
            self.window.set_title(&title);
            self.title = title;
        }
        let gl = self.renderer.gl_context().ok_or("Missing OpenGL context")?;
        unsafe {
            gl.bind_framebuffer(glow::FRAMEBUFFER, None);
            gl.viewport(0, 0, size.width as i32, size.height as i32);
            gl.clear_color(0.08, 0.09, 0.11, 1.0);
            gl.clear(glow::COLOR_BUFFER_BIT);
        }
        self.platform.prepare_render(ui, &self.window)?;
        let frame = self.imgui.render(self.renderer.renderer_consumer()?);
        self.renderer.render(frame)?;
        self.surface.swap_buffers(&self.gl_context)?;
        Ok(())
    }

}

impl Drop for Desktop {
    fn drop(&mut self) {
        if let Err(e) = self.renderer.shutdown(&mut self.imgui) {
            eprintln!("Renderer shutdown: {e}");
        }
        if let Err(e) = self.platform.shutdown(&mut self.imgui) {
            eprintln!("Platform shutdown: {e}");
        }
    }
}

struct App {
    script_events: EventLoopProxy<script::Event>,
    desktop: Option<Desktop>,
    error: Option<String>,
    settle_frames: u8,
    occluded: bool,
}

impl ApplicationHandler<script::Event> for App {
    fn resumed(&mut self, event_loop: &ActiveEventLoop) {
        if self.desktop.is_some() {
            return;
        }
        match Desktop::new(event_loop, self.script_events.clone()) {
            Ok(desktop) => {
                self.settle_frames = 2;
                desktop.window.request_redraw();
                self.desktop = Some(desktop);
            }
            Err(e) => {
                self.error = Some(e.to_string());
                event_loop.exit();
            }
        }
    }

    fn user_event(&mut self, _event_loop: &ActiveEventLoop, event: script::Event) {
        if let Some(desktop) = &mut self.desktop {
            desktop.editor.script_event(event);
            if !self.occluded {
                desktop.window.request_redraw();
            }
        }
    }

    fn window_event(&mut self, event_loop: &ActiveEventLoop, id: WindowId, event: WindowEvent) {
        let Some(app) = &mut self.desktop else {
            return;
        };
        if let Err(e) = app.platform.handle_window_event(&mut app.imgui, id, &event) {
            self.error = Some(e.to_string());
            event_loop.exit();
            return;
        }
        let redraw = matches!(event, WindowEvent::RedrawRequested);
        match event {
            WindowEvent::CloseRequested => {
                app.editor.request_close();
            }
            WindowEvent::Resized(size) => {
                if let (Some(w), Some(h)) =
                    (NonZeroU32::new(size.width), NonZeroU32::new(size.height))
                {
                    app.surface.resize(&app.gl_context, w, h);
                }
            }
            WindowEvent::Occluded(occluded) => self.occluded = occluded,
            WindowEvent::RedrawRequested if !self.occluded => {
                if let Err(e) = app.draw() {
                    self.error = Some(e.to_string());
                    event_loop.exit();
                }
            }
            _ => {}
        }
        if app.editor.exit {
            event_loop.exit();
            return;
        }
        if !redraw {
            // ImGui may defer a click or release from its input queue to a later frame.
            self.settle_frames = 3;
            if !self.occluded {
                app.window.request_redraw();
            }
        } else if !self.occluded {
            if self.settle_frames > 0 {
                self.settle_frames -= 1;
                app.window.request_redraw();
            } else if app.window.inner_size().width > 0
                && app.window.inner_size().height > 0
                && (app.editor.needs_render()
                    || app.last_preview != Some(app.editor.preview())
                    || app.applied_options != app.editor.options)
            {
                app.window.request_redraw();
            }
        }
    }
}

fn run() -> Result<()> {
    let events = EventLoop::<script::Event>::with_user_event().build()?;
    let mut app = App {
        script_events: events.create_proxy(),
        desktop: None,
        error: None,
        settle_frames: 0,
        occluded: false,
    };
    events.run_app(&mut app)?;
    if let Some(error) = app.error {
        return Err(error.into());
    }

    Ok(())
}

fn main() -> std::process::ExitCode {
    if let Err(error) = run() {
        eprintln!("Patachon: {error}");
        if cfg!(all(windows, not(debug_assertions))) {
            rfd::MessageDialog::new()
                .set_title("Patachon")
                .set_level(rfd::MessageLevel::Error)
                .set_description(error.to_string())
                .show();
        }
        std::process::ExitCode::FAILURE
    } else {
        std::process::ExitCode::SUCCESS
    }
}
