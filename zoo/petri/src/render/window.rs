//! The windowed mode (petri-design §6.2, §7.2): a `winit` 0.30 borderless fullscreen window on
//! the primary monitor, presented with `PresentMode::Fifo`; the window thread is the observer of
//! the frame channel, and each input calls a method of the zoo's controls handle.
//!
//! `winit` reads monitors only inside the event loop, so the windowed start-up runs there: the
//! window opens, the primary monitor is read, and the caller's `start` closure performs steps
//! 2–5 of the start-up order (§5.4) with the monitor and the window's checks ([`window_check`]:
//! its own adapter and surface), returning the [`Session`] to run. Nothing in this module creates
//! or changes a file.
use super::gpu::{self, Caps};
use super::Renderer;
use crate::cli::Monitor;
use crate::controls::{cursor_to_cell, Controls};
use crate::frames::Observer;
use crate::observe::Pictures;
use std::sync::Arc;
use winit::application::ApplicationHandler;
use winit::event::{ElementState, MouseButton, WindowEvent};
use winit::event_loop::{ActiveEventLoop, ControlFlow, EventLoop};
use winit::keyboard::{Key, NamedKey};
use winit::window::{Fullscreen, Window, WindowId};

/// The process result of the windowed mode: an exit code and its message.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct WindowExit {
    pub code: i32,
    pub message: String,
}

impl WindowExit {
    pub fn new(code: i32, message: impl Into<String>) -> WindowExit {
        WindowExit { code, message: message.into() }
    }
}

/// What the start-up hands the window once steps 2–5 have passed.
pub struct Session {
    /// The grid `W × H` and the table's `slot_count` (from the manifest on a resume).
    pub w: u32,
    pub h: u32,
    pub slot_count: u64,
    pub observer: Observer,
    pub controls: Controls,
    /// The colour mirror, timelapse and `P` PNGs (§6.4), fed from the same frames.
    pub pictures: Pictures,
    /// The simulation (`Pipeline::run`), run on a thread of its own; returns when the source
    /// ends input (after `quit`).
    pub sim: Sim,
}

/// The window's checks offered to `start`: `Err(message)` (exit `69`) when the window's adapter
/// lacks a capability of §6.2 for `slot_count` or its surface offers no usable format.
pub type AdapterCheck<'a> = &'a mut dyn FnMut(u64) -> Result<(), String>;

/// The surface format: the first non-`Srgb` 8-bit RGBA or BGRA format the surface offers, so the
/// bytes on screen are the colour bytes of §6.3; `None` when it offers none (exit `69`).
// @spec NC-ZOO-PETRI-VIEW-029
pub fn pick_format(offered: &[wgpu::TextureFormat]) -> Option<wgpu::TextureFormat> {
    use wgpu::TextureFormat as F;
    offered.iter().copied().find(|f| matches!(f, F::Bgra8Unorm | F::Rgba8Unorm))
}

/// The window's checks of start-up step 2 (§5.4, §6.2) for a grid of `slot_count` slots: the
/// adapter's capabilities and limits ([`gpu::check_caps`]), then the surface format
/// ([`pick_format`]). `Err` names what is missing (exit `69`); `Ok` is the surface format.
// @spec NC-ZOO-PETRI-VIEW-010, NC-ZOO-PETRI-VIEW-029
pub fn window_check(caps: &Caps, offered: &[wgpu::TextureFormat], slot_count: u64) -> Result<wgpu::TextureFormat, String> {
    gpu::check_caps(caps, slot_count)?;
    pick_format(offered).ok_or_else(|| format!("the surface offers no non-Srgb 8-bit format (Bgra8Unorm or Rgba8Unorm); it offers {offered:?}"))
}

/// Runs the windowed mode: opens the window, calls `start` with the primary monitor (`None` when
/// the platform reports none) and the window's checks, then runs the session's simulation on its
/// own thread while the window applies every frame and draws until `Esc`, window close or the end
/// of the simulation. Returns once the simulation thread has returned and the queued PNGs are
/// written.
// @spec NC-ZOO-PETRI-VIEW-021, NC-ZOO-PETRI-VIEW-029, NC-ZOO-PETRI-CLI-015
pub fn run_window<F>(start: F) -> Result<(), WindowExit>
where
    F: FnOnce(Option<Monitor>, AdapterCheck<'_>) -> Result<Session, WindowExit>,
{
    let event_loop = EventLoop::new().map_err(|e| WindowExit::new(69, format!("no display for the window (event loop): {e}")))?;
    let mut app = App { start: Some(Box::new(start)), live: None, sim: None, result: None };
    let ran = event_loop.run_app(&mut app);
    if let Some(l) = app.live.as_ref() {
        l.controls.quit();
    }
    let sim = app.sim.take().map(|h| h.join().unwrap_or_else(|_| Err(WindowExit::new(70, "simulation thread panicked"))));
    let png_errors = app.live.as_mut().map(|l| l.pictures.finish()).unwrap_or_default();
    if let Some(Err(e)) = app.result.take() {
        return Err(e);
    }
    if let Err(e) = ran {
        return Err(WindowExit::new(74, format!("event loop: {e}")));
    }
    sim.unwrap_or(Ok(()))?;
    if !png_errors.is_empty() {
        return Err(WindowExit::new(74, format!("PNG write failed: {}", png_errors.join("; "))));
    }
    Ok(())
}

/// The simulation thread's body.
pub type Sim = Box<dyn FnOnce() -> Result<(), WindowExit> + Send>;

type Start<'f> = Box<dyn FnOnce(Option<Monitor>, AdapterCheck<'_>) -> Result<Session, WindowExit> + 'f>;

struct Live {
    window: Arc<Window>,
    surface: wgpu::Surface<'static>,
    config: wgpu::SurfaceConfiguration,
    r: Renderer,
    observer: Observer,
    pictures: Pictures,
    controls: Controls,
    paused: bool,
    cursor: (f64, f64),
}

struct App<'f> {
    start: Option<Start<'f>>,
    live: Option<Live>,
    sim: Option<std::thread::JoinHandle<Result<(), WindowExit>>>,
    /// The start-up failure, if any.
    result: Option<Result<(), WindowExit>>,
}

/// The primary monitor (the first available one when the platform names no primary).
fn monitor_info(el: &ActiveEventLoop) -> Option<(winit::monitor::MonitorHandle, Monitor)> {
    let m = el.primary_monitor().or_else(|| el.available_monitors().next())?;
    let s = m.size();
    let info = Monitor { w: s.width, h: s.height, refresh_mhz: m.refresh_rate_millihertz() };
    Some((m, info))
}

impl App<'_> {
    fn open(&mut self, el: &ActiveEventLoop, start: Start<'_>) -> Result<(Live, Sim), WindowExit> {
        let mon = monitor_info(el);
        let attrs = Window::default_attributes().with_title("nc-petri").with_fullscreen(Some(Fullscreen::Borderless(mon.as_ref().map(|(m, _)| m.clone()))));
        let window = Arc::new(el.create_window(attrs).map_err(|e| WindowExit::new(69, format!("window: {e}")))?);
        let inst = wgpu::Instance::new(wgpu::InstanceDescriptor::new_without_display_handle_from_env());
        let surface = inst.create_surface(window.clone()).map_err(|e| WindowExit::new(69, format!("surface: {e}")))?;
        let adapter = pollster::block_on(inst.request_adapter(&wgpu::RequestAdapterOptions { power_preference: wgpu::PowerPreference::HighPerformance, force_fallback_adapter: false, compatible_surface: Some(&surface), apply_limit_buckets: false }))
            .map_err(|e| WindowExit::new(69, format!("no GPU adapter: {e}")))?;
        let size = window.inner_size();
        let mut config = surface.get_default_config(&adapter, size.width.max(1), size.height.max(1)).ok_or_else(|| WindowExit::new(69, "the surface is not supported by the adapter"))?;
        let offered = surface.get_capabilities(&adapter).formats;
        let caps = Caps::of(&adapter);
        // The adapter and surface checks run inside `start`, at step 2 of the start-up order:
        // after the usage checks and before any file is created or changed.
        let mut format = None;
        let s = {
            let mut check = |sc: u64| window_check(&caps, &offered, sc).map(|f| format = Some(f));
            start(mon.map(|(_, i)| i), &mut check)?
        };
        config.format = format.ok_or_else(|| WindowExit::new(70, "the start-up returned without the window checks"))?;
        config.present_mode = wgpu::PresentMode::Fifo;
        let (device, queue) = gpu::open_device(&adapter, s.slot_count).map_err(|e| WindowExit::new(69, e))?;
        surface.configure(&device, &config);
        let r = Renderer::new(device, queue, config.format, s.w, s.h, s.slot_count);
        let live = Live { window, surface, config, r, observer: s.observer, pictures: s.pictures, controls: s.controls, paused: false, cursor: (0.0, 0.0) };
        Ok((live, s.sim))
    }
}

impl Live {
    /// Applies every queued frame in tick order, then draws and presents one frame.
    // @spec NC-ZOO-PETRI-VIEW-007, NC-ZOO-PETRI-VIEW-013, NC-ZOO-PETRI-VIEW-014
    fn redraw(&mut self) {
        let (r, pictures) = (&mut self.r, &mut self.pictures);
        while self
            .observer
            .with_next(|f| {
                r.apply(f);
                pictures.on_frame(f);
            })
            .is_some()
        {}
        self.pictures.poll(&self.observer);
        let frame = match self.surface.get_current_texture() {
            wgpu::CurrentSurfaceTexture::Success(f) | wgpu::CurrentSurfaceTexture::Suboptimal(f) => f,
            wgpu::CurrentSurfaceTexture::Outdated | wgpu::CurrentSurfaceTexture::Lost => {
                self.surface.configure(&self.r.device, &self.config);
                return;
            }
            _ => return,
        };
        let view = frame.texture.create_view(&wgpu::TextureViewDescriptor::default());
        let mut enc = self.r.device.create_command_encoder(&wgpu::CommandEncoderDescriptor { label: Some("frame") });
        self.r.draw(&mut enc, &view, self.config.width, self.config.height);
        self.r.queue.submit([enc.finish()]);
        self.r.queue.present(frame);
    }
}

impl ApplicationHandler for App<'_> {
    fn resumed(&mut self, el: &ActiveEventLoop) {
        let Some(start) = self.start.take() else { return };
        match self.open(el, start) {
            Ok((live, sim)) => {
                self.live = Some(live);
                self.sim = Some(std::thread::spawn(sim));
            }
            Err(e) => {
                self.result = Some(Err(e));
                el.exit();
            }
        }
    }

    // @spec NC-ZOO-PETRI-CLI-012, NC-ZOO-PETRI-CLI-013, NC-ZOO-PETRI-CLI-014, NC-ZOO-PETRI-CLI-015
    fn window_event(&mut self, el: &ActiveEventLoop, _id: WindowId, event: WindowEvent) {
        let Some(l) = self.live.as_mut() else { return };
        match event {
            WindowEvent::CloseRequested => {
                l.controls.quit();
                el.exit();
            }
            WindowEvent::Resized(size) => {
                l.config.width = size.width.max(1);
                l.config.height = size.height.max(1);
                l.surface.configure(&l.r.device, &l.config);
            }
            WindowEvent::CursorMoved { position, .. } => l.cursor = (position.x, position.y),
            WindowEvent::MouseInput { state: ElementState::Pressed, button: MouseButton::Left, .. } => {
                if let Some((x, y)) = cursor_to_cell(l.cursor.0, l.cursor.1, l.config.width, l.config.height, l.r.w, l.r.h) {
                    l.controls.seed(x, y);
                }
            }
            WindowEvent::KeyboardInput { event, .. } if event.state == ElementState::Pressed && !event.repeat => match event.logical_key.as_ref() {
                Key::Named(NamedKey::Escape) => {
                    l.controls.quit();
                    el.exit();
                }
                Key::Named(NamedKey::Space) => {
                    if l.paused {
                        l.controls.resume();
                    } else {
                        l.controls.pause();
                    }
                    l.paused = !l.paused;
                }
                Key::Character("s") | Key::Character("S") => l.controls.checkpoint(),
                Key::Character("p") | Key::Character("P") => l.controls.png(),
                _ => {}
            },
            WindowEvent::RedrawRequested => l.redraw(),
            _ => {}
        }
    }

    fn about_to_wait(&mut self, el: &ActiveEventLoop) {
        if self.sim.as_ref().is_some_and(|h| h.is_finished()) {
            el.exit();
            return;
        }
        el.set_control_flow(ControlFlow::Poll);
        if let Some(l) = self.live.as_ref() {
            l.window.request_redraw();
        }
    }
}
