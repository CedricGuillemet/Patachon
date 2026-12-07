//! The OpenGL surface the editor draws into: a glutin window on desktop, a WebGL2 canvas
//! on the web.

use std::{error::Error, num::NonZeroU32, sync::Arc};
use winit::{event_loop::ActiveEventLoop, window::Window};

type Result<T> = std::result::Result<T, Box<dyn Error>>;

#[cfg(not(target_arch = "wasm32"))]
pub struct GlSurface {
    context: glutin::context::PossiblyCurrentContext,
    surface: glutin::surface::Surface<glutin::surface::WindowSurface>,
}

#[cfg(not(target_arch = "wasm32"))]
impl GlSurface {
    pub fn create(
        loop_: &ActiveEventLoop,
        title: &str,
    ) -> Result<(Arc<Window>, glow::Context, Self)> {
        use glutin::{
            config::ConfigTemplateBuilder,
            context::{
                ContextApi, ContextAttributesBuilder, GlProfile, NotCurrentGlContext, Version,
            },
            display::{GetGlDisplay, GlDisplay},
            surface::{GlSurface as _, SurfaceAttributesBuilder, SwapInterval, WindowSurface},
        };
        use raw_window_handle::HasWindowHandle;
        use winit::dpi::LogicalSize;

        let attrs = Window::default_attributes()
            .with_title(title)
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
        let context = unsafe { display.create_context(&config, &attrs)? };
        let size = window.inner_size();
        let nonzero = |n: u32| NonZeroU32::new(n.max(1)).unwrap();
        let attrs = SurfaceAttributesBuilder::<WindowSurface>::new().build(
            handle,
            nonzero(size.width),
            nonzero(size.height),
        );
        let surface = unsafe { display.create_window_surface(&config, &attrs)? };
        let context = context.make_current(&surface)?;
        if let Err(e) = surface.set_swap_interval(&context, SwapInterval::Wait(nonzero(1))) {
            eprintln!("Could not enable VSync: {e}");
        }
        let gl = unsafe {
            glow::Context::from_loader_function_cstr(|s| display.get_proc_address(s).cast())
        };
        Ok((window, gl, Self { context, surface }))
    }

    pub fn swap_buffers(&self) -> Result<()> {
        use glutin::surface::GlSurface as _;
        Ok(self.surface.swap_buffers(&self.context)?)
    }

    pub fn resize(&self, width: NonZeroU32, height: NonZeroU32) {
        use glutin::surface::GlSurface as _;
        self.surface.resize(&self.context, width, height);
    }
}

#[cfg(target_arch = "wasm32")]
pub struct GlSurface;

#[cfg(target_arch = "wasm32")]
impl GlSurface {
    pub fn create(
        loop_: &ActiveEventLoop,
        title: &str,
    ) -> Result<(Arc<Window>, glow::Context, Self)> {
        use wasm_bindgen::JsCast;
        use winit::platform::web::WindowAttributesExtWebSys;

        let document = web_sys::window()
            .and_then(|w| w.document())
            .ok_or("No browser document")?;
        document.set_title(title);
        let canvas = document
            .get_element_by_id("patachon-canvas")
            .ok_or("Missing #patachon-canvas element")?
            .dyn_into::<web_sys::HtmlCanvasElement>()
            .map_err(|_| "#patachon-canvas is not a canvas")?;
        let attrs = Window::default_attributes()
            .with_title(title)
            .with_canvas(Some(canvas.clone()))
            .with_prevent_default(true)
            .with_focusable(true);
        let window = Arc::new(loop_.create_window(attrs)?);
        let options = js_sys::Object::new();
        for (key, value) in [("antialias", false), ("alpha", false), ("depth", true)] {
            js_sys::Reflect::set(&options, &key.into(), &value.into())
                .map_err(|_| "Could not build WebGL2 options")?;
        }
        let webgl = canvas
            .get_context_with_context_options("webgl2", &options)
            .map_err(|_| "WebGL2 context request failed")?
            .ok_or("This browser does not support WebGL2")?
            .dyn_into::<web_sys::WebGl2RenderingContext>()
            .map_err(|_| "Not a WebGL2 context")?;
        let gl = glow::Context::from_webgl2_context(webgl);
        let _ = canvas.focus();
        Ok((window, gl, Self))
    }

    pub fn swap_buffers(&self) -> Result<()> {
        Ok(())
    }

    pub fn resize(&self, _width: NonZeroU32, _height: NonZeroU32) {}
}
