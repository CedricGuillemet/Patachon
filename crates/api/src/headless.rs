use crate::Result;
use glutin::{
    config::ConfigTemplateBuilder,
    context::{
        ContextApi, ContextAttributesBuilder, GlProfile, NotCurrentGlContext,
        PossiblyCurrentContext, Version,
    },
    display::{GetGlDisplay, GlDisplay},
    surface::{Surface, SurfaceAttributesBuilder, WindowSurface},
};
use patachon_render::Pipeline;
use raw_window_handle::HasWindowHandle;
use std::{cell::RefCell, collections::BTreeMap, num::NonZeroU32, rc::Rc};
use winit::{dpi::PhysicalSize, event_loop::EventLoop, window::Window};

struct Runtime {
    pipelines: BTreeMap<u64, (u64, Pipeline)>,
    gl: Rc<glow::Context>,
    _context: PossiblyCurrentContext,
    _surface: Surface<WindowSurface>,
    _window: Window,
    _events: EventLoop<()>,
}

thread_local! { static RUNTIME: RefCell<Option<Runtime>> = const { RefCell::new(None) }; }

pub fn with_pipeline<T>(
    document: (u64, u64),
    f: impl FnOnce(&mut Pipeline) -> Result<T>,
) -> Result<T> {
    RUNTIME.with(|state| {
        let mut state = state
            .try_borrow_mut()
            .map_err(|_| "Recursive render call")?;
        if state.is_none() {
            *state = Some(Runtime::new().map_err(|e| format!("OpenGL initialization: {e}"))?);
        }
        let runtime = state.as_mut().unwrap();
        let (id, generation) = document;
        if !runtime.pipelines.contains_key(&id) {
            runtime
                .pipelines
                .insert(id, (generation, Pipeline::new(runtime.gl.clone())?));
        }
        let (current, pipeline) = runtime.pipelines.get_mut(&id).unwrap();
        if *current != generation {
            pipeline.reset_document();
            *current = generation;
        }
        f(pipeline)
    })
}

pub fn with_gl<T>(f: impl FnOnce(Rc<glow::Context>) -> Result<T>) -> Result<T> {
    RUNTIME.with(|state| {
        let mut state = state
            .try_borrow_mut()
            .map_err(|_| "Recursive render call")?;
        if state.is_none() {
            *state = Some(Runtime::new().map_err(|e| format!("OpenGL initialization: {e}"))?);
        }
        f(state.as_ref().unwrap().gl.clone())
    })
}

pub fn remove_pipeline(id: u64) {
    let _ = RUNTIME.try_with(|state| {
        if let Some(runtime) = state.borrow_mut().as_mut() {
            runtime.pipelines.remove(&id);
        }
    });
}

impl Runtime {
    fn new() -> std::result::Result<Self, Box<dyn std::error::Error>> {
        let mut builder = EventLoop::builder();
        #[cfg(windows)]
        {
            use winit::platform::windows::EventLoopBuilderExtWindows;
            builder.with_any_thread(true);
        }
        let events = builder.build()?;
        let attrs = Window::default_attributes()
            .with_visible(false)
            .with_inner_size(PhysicalSize::new(1, 1));
        let (window, config) = glutin_winit::DisplayBuilder::new()
            .with_window_attributes(Some(attrs))
            .build(&events, ConfigTemplateBuilder::new(), |mut configs| {
                configs.next().expect("No OpenGL pixel format")
            })?;
        let window = window.ok_or("Could not create hidden drawing surface")?;
        let handle = window.window_handle()?.as_raw();
        let version = if cfg!(target_os = "macos") {
            Version::new(4, 1)
        } else {
            Version::new(3, 3)
        };
        let attributes = ContextAttributesBuilder::new()
            .with_profile(GlProfile::Core)
            .with_context_api(ContextApi::OpenGl(Some(version)))
            .build(Some(handle));
        let display = config.display();
        let context = unsafe { display.create_context(&config, &attributes)? };
        let one = NonZeroU32::MIN;
        let attributes = SurfaceAttributesBuilder::<WindowSurface>::new().build(handle, one, one);
        let surface = unsafe { display.create_window_surface(&config, &attributes)? };
        let context = context.make_current(&surface)?;
        let gl = Rc::new(unsafe {
            glow::Context::from_loader_function_cstr(|name| display.get_proc_address(name).cast())
        });
        Ok(Self {
            pipelines: BTreeMap::new(),
            gl,
            _context: context,
            _surface: surface,
            _window: window,
            _events: events,
        })
    }
}
