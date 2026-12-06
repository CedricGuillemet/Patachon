#![cfg_attr(all(windows, not(debug_assertions)), windows_subsystem = "windows")]

mod editor;
mod generation;
mod mcp;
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
use image::ImageEncoder;
use patachon_core::options::Options;
use patachon_render::{Pipeline, Preview};
use raw_window_handle::HasWindowHandle;
use std::{
    collections::{BTreeMap, BTreeSet},
    error::Error,
    num::{NonZeroU16, NonZeroU32},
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

fn app_options_reply(options: &Options) -> std::result::Result<mcp::Reply, String> {
    // Serialize f32 colors the same way as options.json, without widening them first.
    serde_json::to_vec(options)
        .and_then(|json| serde_json::from_slice(&json))
        .map(mcp::Reply::Json)
        .map_err(|error| error.to_string())
}

enum Event {
    Script(script::Event),
    McpRequest(mcp::Request),
    McpStatus(u64, mcp::Status),
    McpLog(String),
}

struct McpControl {
    port: NonZeroU16,
    events: EventLoopProxy<Event>,
    listener: Option<mcp::Listener>,
    generation: u64,
    listening: bool,
    stopping: bool,
}

impl McpControl {
    fn url(&self) -> String {
        mcp::url(self.port)
    }

    fn status_label(&self) -> &'static str {
        if self.listening {
            "MCP server is running"
        } else if self.stopping {
            "MCP server is stopping"
        } else if self.listener.is_some() {
            "MCP server is starting"
        } else {
            "MCP server is stopped"
        }
    }

    fn indicator_color(&self) -> [f32; 4] {
        if self.listening {
            [0.25, 0.84, 0.40, 1.0]
        } else {
            [0.38, 0.40, 0.43, 1.0]
        }
    }

    fn set_enabled(&mut self, enabled: bool, editor: &mut editor::Editor) {
        if !enabled {
            self.listening = false;
            if let Some(listener) = &self.listener {
                self.stopping = true;
                listener.stop_after_response();
            }
        } else if self.listener.is_none() {
            self.generation += 1;
            match mcp::Listener::start(self.port, self.events.clone(), self.generation) {
                Ok(listener) => self.listener = Some(listener),
                Err(error) => self.status(
                    self.generation,
                    mcp::Status::Failed(error.to_string()),
                    editor,
                ),
            }
        }
    }

    fn status(&mut self, generation: u64, status: mcp::Status, editor: &mut editor::Editor) {
        if generation != self.generation {
            return;
        }
        match status {
            mcp::Status::Listening => {
                if !self.stopping {
                    self.listening = true;
                    editor.message(format!("[MCP] Listening at {}", mcp::url(self.port)));
                }
            }
            mcp::Status::ClientConnected => editor.message("[MCP] Client initialized"),
            mcp::Status::Stopped => {
                self.listener = None;
                self.listening = false;
                self.stopping = false;
                editor.message("[MCP] Server stopped");
                if editor.options.mcp_enabled {
                    self.set_enabled(true, editor);
                }
            }
            mcp::Status::Failed(error) => {
                self.listener = None;
                self.listening = false;
                self.stopping = false;
                editor.message(format!(
                    "[MCP] Could not serve {}: {error}",
                    mcp::url(self.port)
                ));
            }
        }
    }
}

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
    generation: generation::Generation,
    generation_dirty: patachon_core::DirtyTracker,
    generation_output: Option<patachon_core::Address>,
    last_frame: Instant,
    title: String,
    options_path: Option<std::path::PathBuf>,
    applied_options: options::Options,
    mcp: McpControl,
}

impl Desktop {
    fn new(
        loop_: &ActiveEventLoop,
        events: EventLoopProxy<Event>,
        mcp_port: NonZeroU16,
    ) -> Result<Self> {
        let mut editor = editor::Editor::new(events.clone());
        let options_path = match Options::path() {
            Ok(path) => {
                match Options::load(&path) {
                    Ok(value) => editor.options = options::Options(value),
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
        options::apply_colors(&applied_options.colors, imgui.style_mut());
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
        let mut mcp = McpControl {
            port: mcp_port,
            events,
            listener: None,
            generation: 0,
            listening: false,
            stopping: false,
        };
        mcp.set_enabled(applied_options.mcp_enabled, &mut editor);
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
            mcp,
            generation: generation::Generation::default(),
            generation_dirty: patachon_core::DirtyTracker::default(),
            generation_output: None,
        })
    }

    fn mcp_request(&mut self, request: mcp::Request) {
        if request.reply.is_closed() || request.shutdown.is_cancelled() {
            return;
        }
        let was_enabled = self.applied_options.mcp_enabled;
        let result = match request.command {
            mcp::Command::Render { node, size, view } => self.mcp_render(node, size, view),
            mcp::Command::ExportCode {
                paths,
                output_dir,
                size,
            } => self
                .export_code(paths, output_dir, size)
                .map(mcp::Reply::Json),
            mcp::Command::GetAppOptions => app_options_reply(&self.editor.options),
            mcp::Command::SetAppOptions(patch) => self.set_app_options(patch),
            command => self.editor.mcp_command(command),
        };
        let status = result.as_ref().err().map_or("ok", String::as_str);
        self.editor
            .message(format!("[MCP] {}: {status}", request.name));
        let _ = request.reply.send(result);
        let enabled = self.applied_options.mcp_enabled;
        if enabled != was_enabled {
            self.mcp.set_enabled(enabled, &mut self.editor);
        }
    }

    fn set_app_options(
        &mut self,
        patch: serde_json::Value,
    ) -> std::result::Result<mcp::Reply, String> {
        let set_mesh = patch.pointer("/preview_3d/mesh").is_some();
        let candidate = self
            .editor
            .options
            .patched(patch)
            .map_err(|e| e.to_string())?;
        let path = self
            .options_path
            .as_ref()
            .ok_or("Could not locate options.json")?;
        let reply = app_options_reply(&candidate)?;
        candidate
            .save(path)
            .map_err(|e| format!("Could not save {}: {e}", path.display()))?;
        options::apply_colors(&candidate.colors, self.imgui.style_mut());
        self.editor.options = options::Options(candidate);
        if set_mesh {
            self.editor.use_builtin_preview_mesh();
        }
        self.applied_options = self.editor.options.clone();
        Ok(reply)
    }

    /// Exports material files as a C OpenGL program and logs the outcome.
    fn export_code(
        &mut self,
        paths: Vec<std::path::PathBuf>,
        output_dir: std::path::PathBuf,
        size: u32,
    ) -> std::result::Result<serde_json::Value, String> {
        let result = patachon_render::export_files(self.pipeline.gl(), &paths, &output_dir, size);
        match &result {
            Ok(report) => {
                self.editor.message(format!(
                    "{} into {}",
                    report.summary(),
                    output_dir.display()
                ));
                for warning in &report.warnings {
                    self.editor.message(format!("Export warning: {warning}"));
                }
            }
            Err(error) => self.editor.message(format!("Export failed: {error}")),
        }
        result.map(|report| report.to_json())
    }

    fn mcp_render(
        &mut self,
        node: Option<patachon_core::Id>,
        size: u32,
        view: bool,
    ) -> std::result::Result<mcp::Reply, String> {
        self.update_pipeline()?;
        let plan = &self.editor.evaluation;
        let image = if view {
            self.pipeline.read_view_image()?
        } else if let Some(node) = node {
            let key = plan
                .previews
                .get(&vec![node])
                .ok_or_else(|| format!("No evaluable preview for root node {node}"))?;
            self.pipeline.read_preview_image(key)?
        } else {
            if let Some(error) = self.pipeline.diagnostics().iter().find(|d| d.blocked) {
                return Err(format!(
                    "Material evaluation is blocked at node {:?}",
                    error.node
                ));
            }
            let key = plan
                .output
                .as_ref()
                .ok_or("No valid material output; call set_output first")?;
            self.pipeline.read_image(key)?
        };
        let [width, height] = if view {
            let longest = image.width().max(image.height());
            [
                (image.width() as u64 * size as u64 / longest as u64).max(1) as u32,
                (image.height() as u64 * size as u64 / longest as u64).max(1) as u32,
            ]
        } else {
            [size, size]
        };
        let image = if image.width() == width && image.height() == height {
            image
        } else {
            image::imageops::resize(&image, width, height, image::imageops::FilterType::Triangle)
        };
        let mut png = Vec::new();
        image::codecs::png::PngEncoder::new(&mut png)
            .write_image(
                image.as_raw(),
                width,
                height,
                image::ExtendedColorType::Rgba8,
            )
            .map_err(|error| error.to_string())?;
        Ok(mcp::Reply::Image(png))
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
            options::apply_colors(&self.editor.options.colors, self.imgui.style_mut());
            let old_enabled = self.applied_options.mcp_enabled;
            self.applied_options = self.editor.options.clone();
            if let Some(path) = &self.options_path
                && let Err(error) = self.applied_options.save(path)
            {
                self.editor
                    .message(format!("Could not save {}: {error}", path.display()));
            }
            let enabled = self.applied_options.mcp_enabled;
            if enabled != old_enabled {
                self.mcp.set_enabled(enabled, &mut self.editor);
            }
        }
        if let Some(path) = self.editor.take_mesh_import() {
            let result = self.pipeline.load_preview_mesh(&path);
            if result.is_ok() {
                self.last_preview = None;
            }
            self.editor.mesh_imported(&path, result);
        }
        self.update_pipeline()?;
        let plan = &self.editor.evaluation;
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
        self.editor.gpu_usage = self.pipeline.texture_stats();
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
            &self.mcp,
        )?;
        let export = self.editor.take_export_request();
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
        if let Some((paths, dir)) = export {
            let _ = self.export_code(paths, dir, 1024);
        }
        Ok(())
    }

    fn update_pipeline(&mut self) -> std::result::Result<(), String> {
        let changed = self.editor.prepare();
        let reset = self.editor.take_renderer_reset();
        if reset {
            self.pipeline.reset_document();
            self.last_preview = None;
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
        let signature_changed = !self.generation_dirty.update(plan).is_empty();
        let material_changed = reset
            || recompile.is_some()
            || signature_changed
            || self.generation_output != plan.output;
        self.generation_output = plan.output.clone();
        if material_changed {
            self.generation.reset();
        }
        let refine = self.generation.advance(Instant::now());
        let resolution_changed = self.pipeline.image_size() != self.generation.size();
        let viewport_changed = self.pipeline.set_view_size(self.editor.preview_extent)?;
        if changed
            || material_changed
            || refine
            || resolution_changed
            || viewport_changed
            || self.last_preview != Some(preview)
        {
            self.last_preview = None;
            self.pipeline.set_image_size(self.generation.size())?;
            self.pipeline
                .update(plan, preview, self.editor.document_directory())?;
            self.last_preview = Some(preview);
            self.generation
                .rendered(Instant::now(), !plan.passes.is_empty());
            self.editor.generation_size = self.pipeline.image_size();
            if material_changed || refine {
                self.editor.message(format!(
                    "[Render] Generated {} x {} textures",
                    self.generation.size(),
                    self.generation.size()
                ));
            }
        }
        self.editor.gpu_usage = self.pipeline.texture_stats();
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
    events: EventLoopProxy<Event>,
    mcp_port: NonZeroU16,
    desktop: Option<Desktop>,
    error: Option<String>,
    settle_frames: u8,
    occluded: bool,
}

impl ApplicationHandler<Event> for App {
    fn about_to_wait(&mut self, event_loop: &ActiveEventLoop) {
        if let Some(desktop) = &mut self.desktop {
            let size = desktop.window.inner_size();
            let hidden = self.occluded || size.width == 0 || size.height == 0;
            if hidden
                && desktop
                    .generation
                    .deadline()
                    .is_some_and(|d| Instant::now() >= d)
                && let Err(error) = desktop.update_pipeline()
            {
                self.error = Some(error);
                event_loop.exit();
                return;
            }
            if let Some(deadline) = desktop.generation.deadline() {
                if Instant::now() >= deadline {
                    desktop.window.request_redraw();
                }
                event_loop.set_control_flow(winit::event_loop::ControlFlow::WaitUntil(deadline));
                return;
            }
        }
        event_loop.set_control_flow(winit::event_loop::ControlFlow::Wait);
    }

    fn resumed(&mut self, event_loop: &ActiveEventLoop) {
        if self.desktop.is_some() {
            return;
        }
        match Desktop::new(event_loop, self.events.clone(), self.mcp_port) {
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

    fn user_event(&mut self, _event_loop: &ActiveEventLoop, event: Event) {
        if let Some(desktop) = &mut self.desktop {
            match event {
                Event::Script(event) => desktop.editor.script_event(event),
                Event::McpRequest(request) => desktop.mcp_request(request),
                Event::McpStatus(generation, status) => {
                    desktop.mcp.status(generation, status, &mut desktop.editor)
                }
                Event::McpLog(message) => desktop.editor.message(message),
            }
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
                    || app.pipeline.view_size() != app.editor.preview_extent
                    || app.applied_options != app.editor.options)
            {
                app.window.request_redraw();
            }
        }
    }
}

fn run() -> Result<()> {
    let mcp_port = mcp::port()?;
    let events = EventLoop::<Event>::with_user_event().build()?;
    let mut app = App {
        events: events.create_proxy(),
        mcp_port,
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
