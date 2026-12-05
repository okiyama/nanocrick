//! The `wgpu` renderer (ants-design §6): two storage buffers of raw slot bytes, one instanced
//! draw, decoding in the vertex shader. Floating point exists only here; nothing it computes
//! returns to the simulation.
use crate::consts::RunConsts;
use crate::zoo::{HeadlessOpts, Zoo};
use nanocrick::NcError;
use std::sync::Arc;
use std::time::Instant;

/// The background colour `#101014`.
pub const BACKGROUND: [u8; 4] = [0x10, 0x10, 0x14, 0xff];

/// The WGSL shader: the slots as `array<Ant>` of sixteen `u32` in `AntSlot` field order.
// @spec NC-ZOO-ANTS-VIEW-003, NC-ZOO-ANTS-VIEW-004, NC-ZOO-ANTS-VIEW-005, NC-ZOO-ANTS-VIEW-006
pub const SHADER: &str = r#"
struct Ant {
    pos_x: u32, pos_y: u32, vel_x: u32, vel_y: u32,
    colony_and_state: u32, health: u32, pheromone_timer: u32, rng_state: u32,
    home_x: u32, home_y: u32, rage: u32, swarm_bias: u32,
    r0: u32, r1: u32, r2: u32, r3: u32,
};

struct View {
    scale: vec2<f32>,
    offset: vec2<f32>,
    half: vec2<f32>,
    alpha: f32,
    pad: f32,
};

@group(0) @binding(0) var<storage, read> state_prev: array<Ant>;
@group(0) @binding(1) var<storage, read> state_curr: array<Ant>;
@group(0) @binding(2) var<uniform> view: View;

struct VsOut {
    @builtin(position) pos: vec4<f32>,
    @location(0) colour: vec4<f32>,
};

fn rgb(c: u32) -> vec4<f32> {
    return vec4<f32>(f32((c >> 16u) & 0xFFu) / 255.0, f32((c >> 8u) & 0xFFu) / 255.0, f32(c & 0xFFu) / 255.0, 1.0);
}

fn colour_of(colony: u32, state: u32) -> vec4<f32> {
    if (state == 5u) { return rgb(0x505050u); }
    if (colony == 0u) {
        if (state == 3u) { return rgb(0xf0a030u); }
        if (state == 4u) { return rgb(0xff8080u); }
        return rgb(0xd94040u);
    }
    if (state == 3u) { return rgb(0x30c0e0u); }
    if (state == 4u) { return rgb(0x80a0ffu); }
    return rgb(0x4070e0u);
}

fn position(a: Ant) -> vec2<f32> {
    return vec2<f32>(f32(bitcast<i32>(a.pos_x)), f32(bitcast<i32>(a.pos_y)));
}

@vertex
fn vs(@builtin(vertex_index) v: u32, @builtin(instance_index) i: u32) -> VsOut {
    var out: VsOut;
    let a = state_curr[i];
    let state = (a.colony_and_state >> 2u) & 0x3Fu;
    if (state == 0u) {
        // EMPTY: all six vertices equal, so the quad has no area and no fragment.
        out.pos = vec4<f32>(-2.0, -2.0, 0.0, 1.0);
        out.colour = vec4<f32>(0.0, 0.0, 0.0, 0.0);
        return out;
    }
    let p = state_prev[i];
    let curr_pos = position(a);
    var pos = curr_pos;
    if (((p.colony_and_state >> 2u) & 0x3Fu) != 0u) {
        pos = mix(position(p), curr_pos, view.alpha);
    }
    var corners = array<vec2<f32>, 6>(
        vec2<f32>(-1.0, -1.0), vec2<f32>(1.0, -1.0), vec2<f32>(-1.0, 1.0),
        vec2<f32>(-1.0, 1.0), vec2<f32>(1.0, -1.0), vec2<f32>(1.0, 1.0),
    );
    let c = pos * view.scale + view.offset;
    out.pos = vec4<f32>(c + corners[v] * view.half, 0.0, 1.0);
    out.colour = colour_of(a.colony_and_state & 3u, state);
    return out;
}

@fragment
fn fs(in: VsOut) -> @location(0) vec4<f32> {
    return in.colour;
}
"#;

/// Adapter capabilities the window needs (ants-design §6.2).
#[derive(Clone, Copy, Debug)]
pub struct Caps {
    pub vertex_storage: bool,
    pub max_storage_buffers_per_vertex_stage: u32,
    pub max_storage_buffer_binding_size: u64,
}

impl Caps {
    /// The capabilities of `adapter`.
    pub fn of(adapter: &wgpu::Adapter) -> Caps {
        let l = adapter.limits();
        Caps {
            vertex_storage: adapter.get_downlevel_capabilities().flags.contains(wgpu::DownlevelFlags::VERTEX_STORAGE),
            max_storage_buffers_per_vertex_stage: l.max_storage_buffers_per_shader_stage,
            max_storage_buffer_binding_size: l.max_storage_buffer_binding_size,
        }
    }
}

/// Refuses an adapter lacking a capability of §6.2, naming it.
// @spec NC-ZOO-ANTS-VIEW-007
pub fn check_caps(caps: &Caps, slot_count: u64) -> Result<(), String> {
    if !caps.vertex_storage {
        return Err("the adapter lacks storage buffers in the vertex stage (DownlevelFlags::VERTEX_STORAGE)".into());
    }
    if caps.max_storage_buffers_per_vertex_stage < 2 {
        return Err(format!("the adapter allows {} storage buffers per stage (max_storage_buffers_per_shader_stage), 2 are needed", caps.max_storage_buffers_per_vertex_stage));
    }
    if caps.max_storage_buffer_binding_size < slot_count * 64 {
        return Err(format!("the adapter's max_storage_buffer_binding_size {} is below slot_count × 64 = {}", caps.max_storage_buffer_binding_size, slot_count * 64));
    }
    Ok(())
}

/// `clamp((now − t_curr) / tick_period, 0, 1)`.
// @spec NC-ZOO-ANTS-VIEW-005
pub fn alpha(now_ns: u64, t_curr_ns: u64, tick_period_ns: u64) -> f32 {
    if tick_period_ns == 0 || now_ns <= t_curr_ns {
        return if tick_period_ns == 0 { 1.0 } else { 0.0 };
    }
    ((now_ns - t_curr_ns) as f64 / tick_period_ns as f64).clamp(0.0, 1.0) as f32
}

/// The aspect fit of the arena into a `vw × vh` viewport: pixels per millimetre and the
/// arena's top-left corner in pixels.
pub fn aspect_fit(c: &RunConsts, vw: u32, vh: u32) -> (f64, f64, f64) {
    let s = (f64::from(vw) / f64::from(c.arena_w_mm)).min(f64::from(vh) / f64::from(c.arena_h_mm));
    let ox = (f64::from(vw) - f64::from(c.arena_w_mm) * s) / 2.0;
    let oy = (f64::from(vh) - f64::from(c.arena_h_mm) * s) / 2.0;
    (s, ox, oy)
}

#[repr(C)]
#[derive(Clone, Copy, bytemuck::Pod, bytemuck::Zeroable)]
struct ViewUniform {
    scale: [f32; 2],
    offset: [f32; 2],
    half: [f32; 2],
    alpha: f32,
    pad: f32,
}

fn view_uniform(c: &RunConsts, vw: u32, vh: u32, ant_px: u32, alpha: f32) -> ViewUniform {
    let (s, ox, oy) = aspect_fit(c, vw, vh);
    let (w, h) = (f64::from(vw), f64::from(vh));
    ViewUniform {
        scale: [(2.0 * s / w) as f32, (-2.0 * s / h) as f32],
        offset: [(2.0 * ox / w - 1.0) as f32, (1.0 - 2.0 * oy / h) as f32],
        half: [(f64::from(ant_px) / w) as f32, (f64::from(ant_px) / h) as f32],
        alpha,
        pad: 0.0,
    }
}

/// The GPU state shared by the window and the offscreen check: the pipeline and the two
/// storage buffers whose roles swap on each new frame.
pub struct Renderer {
    device: wgpu::Device,
    queue: wgpu::Queue,
    pipeline: wgpu::RenderPipeline,
    bufs: [wgpu::Buffer; 2],
    /// `groups[k]`: `state_curr` = `bufs[k]`, `state_prev` = `bufs[1 - k]`.
    groups: [wgpu::BindGroup; 2],
    uniform: wgpu::Buffer,
    /// The buffer holding the newest frame.
    curr: usize,
    slot_count: u64,
    consts: RunConsts,
    ant_px: u32,
}

impl Renderer {
    /// Builds the pipeline for `format` and two `slot_count × 64`-byte storage buffers.
    pub fn new(device: wgpu::Device, queue: wgpu::Queue, format: wgpu::TextureFormat, slot_count: u64, consts: RunConsts, ant_px: u32) -> Renderer {
        let module = device.create_shader_module(wgpu::ShaderModuleDescriptor { label: Some("ants"), source: wgpu::ShaderSource::Wgsl(SHADER.into()) });
        let storage = |b: u32| wgpu::BindGroupLayoutEntry {
            binding: b,
            visibility: wgpu::ShaderStages::VERTEX,
            ty: wgpu::BindingType::Buffer { ty: wgpu::BufferBindingType::Storage { read_only: true }, has_dynamic_offset: false, min_binding_size: None },
            count: None,
        };
        let bgl = device.create_bind_group_layout(&wgpu::BindGroupLayoutDescriptor {
            label: Some("ants"),
            entries: &[
                storage(0),
                storage(1),
                wgpu::BindGroupLayoutEntry {
                    binding: 2,
                    visibility: wgpu::ShaderStages::VERTEX,
                    ty: wgpu::BindingType::Buffer { ty: wgpu::BufferBindingType::Uniform, has_dynamic_offset: false, min_binding_size: None },
                    count: None,
                },
            ],
        });
        let layout = device.create_pipeline_layout(&wgpu::PipelineLayoutDescriptor { label: Some("ants"), bind_group_layouts: &[Some(&bgl)], immediate_size: 0 });
        let pipeline = device.create_render_pipeline(&wgpu::RenderPipelineDescriptor {
            label: Some("ants"),
            layout: Some(&layout),
            vertex: wgpu::VertexState { module: &module, entry_point: Some("vs"), compilation_options: Default::default(), buffers: &[] },
            primitive: wgpu::PrimitiveState::default(),
            depth_stencil: None,
            multisample: wgpu::MultisampleState::default(),
            fragment: Some(wgpu::FragmentState {
                module: &module,
                entry_point: Some("fs"),
                compilation_options: Default::default(),
                targets: &[Some(wgpu::ColorTargetState { format, blend: None, write_mask: wgpu::ColorWrites::ALL })],
            }),
            multiview_mask: None,
            cache: None,
        });
        let bytes = slot_count * 64;
        let mk = |l: &str| device.create_buffer(&wgpu::BufferDescriptor { label: Some(l), size: bytes, usage: wgpu::BufferUsages::STORAGE | wgpu::BufferUsages::COPY_DST, mapped_at_creation: false });
        let bufs = [mk("state_a"), mk("state_b")];
        let uniform = device.create_buffer(&wgpu::BufferDescriptor {
            label: Some("view"),
            size: std::mem::size_of::<ViewUniform>() as u64,
            usage: wgpu::BufferUsages::UNIFORM | wgpu::BufferUsages::COPY_DST,
            mapped_at_creation: false,
        });
        let group = |curr: usize| {
            device.create_bind_group(&wgpu::BindGroupDescriptor {
                label: Some("ants"),
                layout: &bgl,
                entries: &[
                    wgpu::BindGroupEntry { binding: 0, resource: bufs[1 - curr].as_entire_binding() },
                    wgpu::BindGroupEntry { binding: 1, resource: bufs[curr].as_entire_binding() },
                    wgpu::BindGroupEntry { binding: 2, resource: uniform.as_entire_binding() },
                ],
            })
        };
        let groups = [group(0), group(1)];
        Renderer { device, queue, pipeline, bufs, groups, uniform, curr: 0, slot_count, consts, ant_px }
    }

    /// A new frame: written with `queue.write_buffer` into the buffer holding the older frame,
    /// which then becomes `state_curr` while the other becomes `state_prev`.
    // @spec NC-ZOO-ANTS-VIEW-002
    pub fn upload_frame(&mut self, bytes: &[u8]) {
        let older = 1 - self.curr;
        self.queue.write_buffer(&self.bufs[older], 0, bytes);
        self.curr = older;
    }

    /// A still frame (the DVR entry under the cursor): written into both buffers.
    // @spec NC-ZOO-ANTS-DVR-003
    pub fn show_still(&mut self, bytes: &[u8]) {
        self.queue.write_buffer(&self.bufs[0], 0, bytes);
        self.queue.write_buffer(&self.bufs[1], 0, bytes);
    }

    /// Records one frame into `target` (`vw × vh`): a clear to the background and one instanced
    /// draw `draw(0..6, 1..slot_count)`.
    // @spec NC-ZOO-ANTS-VIEW-004
    pub fn draw(&self, encoder: &mut wgpu::CommandEncoder, target: &wgpu::TextureView, vw: u32, vh: u32, alpha: f32) {
        let u = view_uniform(&self.consts, vw, vh, self.ant_px, alpha);
        self.queue.write_buffer(&self.uniform, 0, bytemuck::bytes_of(&u));
        let bg = wgpu::Color { r: f64::from(BACKGROUND[0]) / 255.0, g: f64::from(BACKGROUND[1]) / 255.0, b: f64::from(BACKGROUND[2]) / 255.0, a: 1.0 };
        let mut pass = encoder.begin_render_pass(&wgpu::RenderPassDescriptor {
            label: Some("ants"),
            color_attachments: &[Some(wgpu::RenderPassColorAttachment { view: target, depth_slice: None, resolve_target: None, ops: wgpu::Operations { load: wgpu::LoadOp::Clear(bg), store: wgpu::StoreOp::Store } })],
            depth_stencil_attachment: None,
            timestamp_writes: None,
            occlusion_query_set: None,
            multiview_mask: None,
        });
        pass.set_pipeline(&self.pipeline);
        pass.set_bind_group(0, &self.groups[self.curr], &[]);
        pass.draw(0..6, 1..self.slot_count as u32);
    }
}

fn instance() -> wgpu::Instance {
    wgpu::Instance::new(wgpu::InstanceDescriptor { backends: wgpu::Backends::VULKAN, ..wgpu::InstanceDescriptor::new_without_display_handle() })
}

fn request_device(adapter: &wgpu::Adapter) -> Result<(wgpu::Device, wgpu::Queue), String> {
    pollster::block_on(adapter.request_device(&wgpu::DeviceDescriptor { label: Some("nc-ants"), required_limits: adapter.limits(), ..Default::default() })).map_err(|e| format!("request_device: {e}"))
}

const OFF: u32 = 256;

/// The headless render check (ants-design §6.3): the same pipeline and shader drawing into a
/// 256 × 256 `Rgba8Unorm` texture on the software adapter.
pub struct Offscreen {
    /// The adapter's name and backend.
    pub adapter: String,
    r: Renderer,
    texture: wgpu::Texture,
    readback: wgpu::Buffer,
}

impl Offscreen {
    /// `Err` (the check is `unavailable`) when no software adapter with vertex-stage storage
    /// buffers can be created.
    // @spec NC-ZOO-ANTS-VIEW-008
    pub fn new(slot_count: u64, consts: RunConsts, ant_px: u32) -> Result<Offscreen, String> {
        let inst = instance();
        let adapter = pollster::block_on(inst.request_adapter(&wgpu::RequestAdapterOptions { power_preference: wgpu::PowerPreference::None, force_fallback_adapter: true, compatible_surface: None, apply_limit_buckets: false }))
            .map_err(|e| format!("no software Vulkan adapter: {e}"))?;
        check_caps(&Caps::of(&adapter), slot_count)?;
        let info = adapter.get_info();
        let name = format!("{} ({:?}, {:?})", info.name, info.backend, info.device_type);
        let (device, queue) = request_device(&adapter)?;
        let format = wgpu::TextureFormat::Rgba8Unorm;
        let texture = device.create_texture(&wgpu::TextureDescriptor {
            label: Some("offscreen"),
            size: wgpu::Extent3d { width: OFF, height: OFF, depth_or_array_layers: 1 },
            mip_level_count: 1,
            sample_count: 1,
            dimension: wgpu::TextureDimension::D2,
            format,
            usage: wgpu::TextureUsages::RENDER_ATTACHMENT | wgpu::TextureUsages::COPY_SRC,
            view_formats: &[],
        });
        let readback = device.create_buffer(&wgpu::BufferDescriptor { label: Some("readback"), size: u64::from(OFF * OFF * 4), usage: wgpu::BufferUsages::COPY_DST | wgpu::BufferUsages::MAP_READ, mapped_at_creation: false });
        Ok(Offscreen { adapter: name, r: Renderer::new(device, queue, format, slot_count, consts, ant_px), texture, readback })
    }

    /// Uploads `prev` then `curr` as two consecutive frames and renders one frame at `alpha`;
    /// returns the `256 × 256` RGBA8 pixels, row by row.
    pub fn render(&mut self, prev: &[u8], curr: &[u8], alpha: f32) -> Vec<u8> {
        self.r.upload_frame(prev);
        self.r.upload_frame(curr);
        self.draw_and_read(alpha)
    }

    /// Uploads `prev` then `curr` as two consecutive frames, shows `still` as the window does
    /// when the DVR cursor moves (§7.2), and renders one frame at `alpha`; returns the pixels.
    pub fn render_still(&mut self, prev: &[u8], curr: &[u8], still: &[u8], alpha: f32) -> Vec<u8> {
        self.r.upload_frame(prev);
        self.r.upload_frame(curr);
        self.r.show_still(still);
        self.draw_and_read(alpha)
    }

    fn draw_and_read(&mut self, alpha: f32) -> Vec<u8> {
        let view = self.texture.create_view(&wgpu::TextureViewDescriptor::default());
        let mut enc = self.r.device.create_command_encoder(&wgpu::CommandEncoderDescriptor { label: Some("offscreen") });
        self.r.draw(&mut enc, &view, OFF, OFF, alpha);
        enc.copy_texture_to_buffer(
            wgpu::TexelCopyTextureInfo { texture: &self.texture, mip_level: 0, origin: wgpu::Origin3d::ZERO, aspect: wgpu::TextureAspect::All },
            wgpu::TexelCopyBufferInfo { buffer: &self.readback, layout: wgpu::TexelCopyBufferLayout { offset: 0, bytes_per_row: Some(OFF * 4), rows_per_image: Some(OFF) } },
            wgpu::Extent3d { width: OFF, height: OFF, depth_or_array_layers: 1 },
        );
        self.r.queue.submit([enc.finish()]);
        let slice = self.readback.slice(..);
        slice.map_async(wgpu::MapMode::Read, |r| r.expect("map readback"));
        self.r.device.poll(wgpu::PollType::wait_indefinitely()).expect("poll");
        let out = slice.get_mapped_range().expect("mapped").to_vec();
        self.readback.unmap();
        out
    }
}

/// Step 2 of the start-up order: refuses a window adapter lacking §6.2's capabilities.
// @spec NC-ZOO-ANTS-VIEW-007
pub fn probe_adapter(slot_count: u64) -> Result<(), String> {
    let inst = wgpu::Instance::new(wgpu::InstanceDescriptor::new_without_display_handle_from_env());
    let adapter = pollster::block_on(inst.request_adapter(&wgpu::RequestAdapterOptions { power_preference: wgpu::PowerPreference::HighPerformance, ..Default::default() }))
        .map_err(|e| format!("no GPU adapter: {e}"))?;
    check_caps(&Caps::of(&adapter), slot_count)
}

/// The windowed mode: the simulation on a thread of its own, paced at `tick_hz`; the window on
/// the main thread, presenting with `PresentMode::Fifo` at the display rate.
pub fn run_window(zoo: &Zoo, ant_px: u32) -> Result<(), NcError> {
    let event_loop = winit::event_loop::EventLoop::new().map_err(|e| NcError::new("NC-E-IO", format!("event loop: {e}")))?;
    let mut app = window::App::new(zoo, ant_px);
    std::thread::scope(|s| {
        let sim = s.spawn(|| {
            zoo.controls.set_finished(false);
            let r = zoo.run_inner(HeadlessOpts::default(), Instant::now(), true);
            zoo.controls.set_finished(true);
            r
        });
        let ran = event_loop.run_app(&mut app);
        zoo.controls.quit();
        let r = sim.join().unwrap_or_else(|_| Err(NcError::new("NC-E-INVARIANT", "simulation thread panicked")));
        if let Some(e) = app.error.take() {
            return Err(NcError::new("NC-E-IO", e));
        }
        ran.map_err(|e| NcError::new("NC-E-IO", format!("event loop: {e}")))?;
        r.map(|_| ())
    })
}

mod window {
    use super::*;
    use winit::application::ApplicationHandler;
    use winit::event::{ElementState, MouseButton, WindowEvent};
    use winit::event_loop::{ActiveEventLoop, ControlFlow};
    use winit::keyboard::{Key, NamedKey};
    use winit::window::{Window, WindowId};

    struct Gpu {
        window: Arc<Window>,
        surface: wgpu::Surface<'static>,
        config: wgpu::SurfaceConfiguration,
        r: Renderer,
    }

    pub(super) struct App<'z> {
        zoo: &'z Zoo,
        ant_px: u32,
        gpu: Option<Gpu>,
        paused: bool,
        still: bool,
        cursor: (f64, f64),
        t_curr: Instant,
        pub(super) error: Option<String>,
    }

    impl<'z> App<'z> {
        pub(super) fn new(zoo: &'z Zoo, ant_px: u32) -> App<'z> {
            App { zoo, ant_px, gpu: None, paused: false, still: false, cursor: (0.0, 0.0), t_curr: Instant::now(), error: None }
        }

        fn init(&mut self, el: &ActiveEventLoop) -> Result<Gpu, String> {
            let window = Arc::new(el.create_window(Window::default_attributes().with_title("nc-ants")).map_err(|e| format!("window: {e}"))?);
            let inst = wgpu::Instance::new(wgpu::InstanceDescriptor::new_without_display_handle_from_env());
            let surface = inst.create_surface(window.clone()).map_err(|e| format!("surface: {e}"))?;
            let adapter = pollster::block_on(inst.request_adapter(&wgpu::RequestAdapterOptions { power_preference: wgpu::PowerPreference::HighPerformance, force_fallback_adapter: false, compatible_surface: Some(&surface), apply_limit_buckets: false }))
                .map_err(|e| format!("no GPU adapter: {e}"))?;
            let sc = self.zoo.params.slot_count();
            check_caps(&Caps::of(&adapter), sc)?;
            let (device, queue) = request_device(&adapter)?;
            let size = window.inner_size();
            let mut config = surface.get_default_config(&adapter, size.width.max(1), size.height.max(1)).ok_or("the surface is not supported by the adapter")?;
            let caps = surface.get_capabilities(&adapter);
            // A non-sRGB format keeps the §6.2 colours byte for byte.
            if let Some(f) = caps.formats.iter().find(|f| !f.is_srgb()) {
                config.format = *f;
            }
            config.present_mode = wgpu::PresentMode::Fifo;
            surface.configure(&device, &config);
            let r = Renderer::new(device, queue, config.format, sc, self.zoo.params.consts(), self.ant_px);
            Ok(Gpu { window, surface, config, r })
        }

        fn mm_at_cursor(&self, g: &Gpu) -> (i32, i32) {
            let c = self.zoo.params.consts();
            let (s, ox, oy) = aspect_fit(&c, g.config.width, g.config.height);
            (((self.cursor.0 - ox) / s) as i32, ((self.cursor.1 - oy) / s) as i32)
        }

        fn show_cursor_entry(&mut self) {
            let Some(k) = self.zoo.controls.dvr_cursor() else { return };
            let ring = self.zoo.controls.dvr().lock().unwrap_or_else(|e| e.into_inner());
            if k < ring.len() {
                if let Some(g) = self.gpu.as_mut() {
                    g.r.show_still(ring.get(k).2);
                    self.still = true;
                }
            }
        }

        fn redraw(&mut self) {
            let tick_ns = self.zoo.params.tick_ns();
            let Some(g) = self.gpu.as_mut() else { return };
            if !self.still {
                let r = &mut g.r;
                if r_take(self.zoo, r) {
                    self.t_curr = Instant::now();
                }
            }
            let a = if self.still { 1.0 } else { alpha(self.t_curr.elapsed().as_nanos() as u64, 0, tick_ns) };
            let frame = match g.surface.get_current_texture() {
                wgpu::CurrentSurfaceTexture::Success(f) | wgpu::CurrentSurfaceTexture::Suboptimal(f) => f,
                wgpu::CurrentSurfaceTexture::Outdated | wgpu::CurrentSurfaceTexture::Lost => {
                    g.surface.configure(&g.r.device, &g.config);
                    return;
                }
                _ => return,
            };
            let view = frame.texture.create_view(&wgpu::TextureViewDescriptor::default());
            let mut enc = g.r.device.create_command_encoder(&wgpu::CommandEncoderDescriptor { label: Some("frame") });
            g.r.draw(&mut enc, &view, g.config.width, g.config.height, a);
            g.r.queue.submit([enc.finish()]);
            g.r.queue.present(frame);
        }
    }

    /// Takes the newest frame from the triple buffer into the renderer, if one arrived.
    fn r_take(zoo: &Zoo, r: &mut Renderer) -> bool {
        zoo.controls.frames().take_new(|_, bytes| r.upload_frame(bytes)).is_some()
    }

    impl ApplicationHandler for App<'_> {
        fn resumed(&mut self, el: &ActiveEventLoop) {
            if self.gpu.is_some() {
                return;
            }
            match self.init(el) {
                Ok(g) => self.gpu = Some(g),
                Err(e) => {
                    self.error = Some(e);
                    el.exit();
                }
            }
        }

        // @spec NC-ZOO-ANTS-CLI-007, NC-ZOO-ANTS-CLI-008, NC-ZOO-ANTS-CLI-009, NC-ZOO-ANTS-DVR-002, NC-ZOO-ANTS-DVR-003, NC-ZOO-ANTS-SWAP-001
        fn window_event(&mut self, el: &ActiveEventLoop, _id: WindowId, event: WindowEvent) {
            match event {
                WindowEvent::CloseRequested => {
                    self.zoo.controls.quit();
                    el.exit();
                }
                WindowEvent::Resized(size) => {
                    if let Some(g) = self.gpu.as_mut() {
                        g.config.width = size.width.max(1);
                        g.config.height = size.height.max(1);
                        g.surface.configure(&g.r.device, &g.config);
                    }
                }
                WindowEvent::CursorMoved { position, .. } => self.cursor = (position.x, position.y),
                WindowEvent::MouseInput { state: ElementState::Pressed, button, .. } => {
                    let colony = match button {
                        MouseButton::Left => 0,
                        MouseButton::Right => 1,
                        _ => return,
                    };
                    if let Some(g) = self.gpu.as_ref() {
                        let (x, y) = self.mm_at_cursor(g);
                        self.zoo.controls.spawn(colony, x, y);
                    }
                }
                WindowEvent::KeyboardInput { event, .. } if event.state == ElementState::Pressed && !event.repeat => match event.logical_key.as_ref() {
                    Key::Named(NamedKey::Space) => {
                        if self.paused {
                            self.zoo.controls.resume();
                            self.paused = false;
                            self.still = false;
                        } else {
                            self.zoo.controls.pause();
                            self.paused = true;
                        }
                    }
                    Key::Named(NamedKey::Escape) => {
                        self.zoo.controls.quit();
                        el.exit();
                    }
                    Key::Character("[") => {
                        if self.zoo.controls.step_back().is_some() {
                            self.show_cursor_entry();
                        }
                    }
                    Key::Character("]") => {
                        if self.zoo.controls.step_forward().is_some() {
                            self.show_cursor_entry();
                        }
                    }
                    Key::Character("h") | Key::Character("H") => {
                        self.zoo.controls.hot_swap();
                    }
                    _ => {}
                },
                WindowEvent::RedrawRequested => self.redraw(),
                _ => {}
            }
        }

        fn about_to_wait(&mut self, el: &ActiveEventLoop) {
            if self.zoo.controls.finished() {
                el.exit();
                return;
            }
            el.set_control_flow(ControlFlow::Poll);
            if let Some(g) = self.gpu.as_ref() {
                g.window.request_redraw();
            }
        }
    }
}
