//! The `wgpu` renderer (petri-design §6.2): one storage buffer mirroring the slot region, fed
//! frame by frame from the frame channel (a `FULL` frame by one `queue.write_buffer`, a `DELTA`
//! frame by a compute scatter in chunks), and one fullscreen triangle whose fragment shader reads
//! the slot under each pixel. Floating point exists only here; nothing it computes returns to the
//! simulation.
//!
//! - [`Renderer`]: the GPU state shared by the window and the offscreen check.
//! - [`Offscreen`]: the headless render check of §6.6 on the software adapter.
//! - [`gpu`]: capabilities, limits and the windowed adapter check (exit `69`).
//! - [`window`]: the borderless fullscreen window and its controls ([`run_window`]).
use crate::frames::{Frame, FrameKind, ENTRY_BYTES};

pub mod gpu;
pub mod window;

pub use window::{run_window, Session, WindowExit};

/// The compute scatter of `DELTA` entries into the slot mirror.
pub const SCATTER_WGSL: &str = include_str!("scatter.wgsl");
/// The fullscreen draw: slot under the pixel, then the colour mapping of §6.3.
pub const VIEW_WGSL: &str = include_str!("view.wgsl");

/// The most `DELTA` entries one scatter pass applies.
pub const DELTA_CHUNK: usize = 65_536;

#[repr(C)]
#[derive(Clone, Copy, bytemuck::Pod, bytemuck::Zeroable)]
struct ViewUniform {
    w: u32,
    h: u32,
    sw: u32,
    sh: u32,
}

/// The GPU side of the dish: the slot mirror, the delta buffer and both pipelines.
pub struct Renderer {
    pub device: wgpu::Device,
    pub queue: wgpu::Queue,
    w: u32,
    h: u32,
    mirror: wgpu::Buffer,
    delta: wgpu::Buffer,
    chunk: wgpu::Buffer,
    view: wgpu::Buffer,
    scatter: wgpu::ComputePipeline,
    scatter_group: wgpu::BindGroup,
    draw: wgpu::RenderPipeline,
    draw_group: wgpu::BindGroup,
}

fn layout_entry(binding: u32, visibility: wgpu::ShaderStages, ty: wgpu::BufferBindingType) -> wgpu::BindGroupLayoutEntry {
    wgpu::BindGroupLayoutEntry { binding, visibility, ty: wgpu::BindingType::Buffer { ty, has_dynamic_offset: false, min_binding_size: None }, count: None }
}

impl Renderer {
    /// Builds both pipelines for target `format`, the slot mirror of `slot_count × 64` bytes
    /// (zero) and the delta buffer of `DELTA_CHUNK × 68` bytes, for a `w × h` grid.
    pub fn new(device: wgpu::Device, queue: wgpu::Queue, format: wgpu::TextureFormat, w: u32, h: u32, slot_count: u64) -> Renderer {
        let mirror = device.create_buffer(&wgpu::BufferDescriptor { label: Some("slot mirror"), size: slot_count * 64, usage: wgpu::BufferUsages::STORAGE | wgpu::BufferUsages::COPY_DST, mapped_at_creation: false });
        let delta = device.create_buffer(&wgpu::BufferDescriptor { label: Some("delta"), size: (DELTA_CHUNK * ENTRY_BYTES) as u64, usage: wgpu::BufferUsages::STORAGE | wgpu::BufferUsages::COPY_DST, mapped_at_creation: false });
        let uniform = |label| device.create_buffer(&wgpu::BufferDescriptor { label: Some(label), size: 16, usage: wgpu::BufferUsages::UNIFORM | wgpu::BufferUsages::COPY_DST, mapped_at_creation: false });
        let chunk = uniform("chunk");
        let view = uniform("view");

        let storage = |read_only| wgpu::BufferBindingType::Storage { read_only };
        let cs = wgpu::ShaderStages::COMPUTE;
        let scatter_bgl = device.create_bind_group_layout(&wgpu::BindGroupLayoutDescriptor {
            label: Some("scatter"),
            entries: &[layout_entry(0, cs, storage(false)), layout_entry(1, cs, storage(true)), layout_entry(2, cs, wgpu::BufferBindingType::Uniform)],
        });
        let scatter_module = device.create_shader_module(wgpu::ShaderModuleDescriptor { label: Some("scatter"), source: wgpu::ShaderSource::Wgsl(SCATTER_WGSL.into()) });
        let scatter_layout = device.create_pipeline_layout(&wgpu::PipelineLayoutDescriptor { label: Some("scatter"), bind_group_layouts: &[Some(&scatter_bgl)], immediate_size: 0 });
        let scatter = device.create_compute_pipeline(&wgpu::ComputePipelineDescriptor {
            label: Some("scatter"),
            layout: Some(&scatter_layout),
            module: &scatter_module,
            entry_point: Some("scatter"),
            compilation_options: Default::default(),
            cache: None,
        });
        let scatter_group = device.create_bind_group(&wgpu::BindGroupDescriptor {
            label: Some("scatter"),
            layout: &scatter_bgl,
            entries: &[
                wgpu::BindGroupEntry { binding: 0, resource: mirror.as_entire_binding() },
                wgpu::BindGroupEntry { binding: 1, resource: delta.as_entire_binding() },
                wgpu::BindGroupEntry { binding: 2, resource: chunk.as_entire_binding() },
            ],
        });

        let fs = wgpu::ShaderStages::FRAGMENT;
        let draw_bgl = device.create_bind_group_layout(&wgpu::BindGroupLayoutDescriptor {
            label: Some("view"),
            entries: &[layout_entry(0, fs, storage(true)), layout_entry(1, fs, wgpu::BufferBindingType::Uniform)],
        });
        let view_module = device.create_shader_module(wgpu::ShaderModuleDescriptor { label: Some("view"), source: wgpu::ShaderSource::Wgsl(VIEW_WGSL.into()) });
        let draw_layout = device.create_pipeline_layout(&wgpu::PipelineLayoutDescriptor { label: Some("view"), bind_group_layouts: &[Some(&draw_bgl)], immediate_size: 0 });
        let draw = device.create_render_pipeline(&wgpu::RenderPipelineDescriptor {
            label: Some("view"),
            layout: Some(&draw_layout),
            vertex: wgpu::VertexState { module: &view_module, entry_point: Some("vs"), compilation_options: Default::default(), buffers: &[] },
            primitive: wgpu::PrimitiveState::default(),
            depth_stencil: None,
            multisample: wgpu::MultisampleState::default(),
            fragment: Some(wgpu::FragmentState {
                module: &view_module,
                entry_point: Some("fs"),
                compilation_options: Default::default(),
                targets: &[Some(wgpu::ColorTargetState { format, blend: None, write_mask: wgpu::ColorWrites::ALL })],
            }),
            multiview_mask: None,
            cache: None,
        });
        let draw_group = device.create_bind_group(&wgpu::BindGroupDescriptor {
            label: Some("view"),
            layout: &draw_bgl,
            entries: &[wgpu::BindGroupEntry { binding: 0, resource: mirror.as_entire_binding() }, wgpu::BindGroupEntry { binding: 1, resource: view.as_entire_binding() }],
        });
        Renderer { device, queue, w, h, mirror, delta, chunk, view, scatter, scatter_group, draw, draw_group }
    }

    /// Applies one frame to the slot mirror (§6.2): a `FULL` frame by one `queue.write_buffer`
    /// at offset 0; a `DELTA` frame in chunks of at most [`DELTA_CHUNK`] entries, each written
    /// into the delta buffer with its count and scattered by one compute pass, each chunk
    /// submitted before the next is written so that chunks apply in order. Frames applied in
    /// call order are applied in queue order.
    // @spec NC-ZOO-PETRI-VIEW-007
    pub fn apply(&mut self, f: &Frame) {
        match f.kind {
            FrameKind::Full => self.queue.write_buffer(&self.mirror, 0, &f.bytes),
            FrameKind::Delta => {
                for part in f.bytes.chunks(DELTA_CHUNK * ENTRY_BYTES) {
                    let count = (part.len() / ENTRY_BYTES) as u32;
                    if count == 0 {
                        continue;
                    }
                    self.queue.write_buffer(&self.delta, 0, part);
                    self.queue.write_buffer(&self.chunk, 0, bytemuck::bytes_of(&[count, 0u32, 0, 0]));
                    let mut enc = self.device.create_command_encoder(&wgpu::CommandEncoderDescriptor { label: Some("scatter") });
                    {
                        let mut pass = enc.begin_compute_pass(&wgpu::ComputePassDescriptor { label: Some("scatter"), timestamp_writes: None });
                        pass.set_pipeline(&self.scatter);
                        pass.set_bind_group(0, &self.scatter_group, &[]);
                        pass.dispatch_workgroups(count.div_ceil(64), 1, 1);
                    }
                    self.queue.submit([enc.finish()]);
                }
            }
        }
    }

    /// Records one draw of the dish into `target`, a surface of `sw × sh` pixels (§6.2).
    // @spec NC-ZOO-PETRI-VIEW-008, NC-ZOO-PETRI-VIEW-009
    pub fn draw(&self, encoder: &mut wgpu::CommandEncoder, target: &wgpu::TextureView, sw: u32, sh: u32) {
        let u = ViewUniform { w: self.w, h: self.h, sw: sw.max(1), sh: sh.max(1) };
        self.queue.write_buffer(&self.view, 0, bytemuck::bytes_of(&u));
        let mut pass = encoder.begin_render_pass(&wgpu::RenderPassDescriptor {
            label: Some("view"),
            color_attachments: &[Some(wgpu::RenderPassColorAttachment { view: target, depth_slice: None, resolve_target: None, ops: wgpu::Operations { load: wgpu::LoadOp::Clear(wgpu::Color::BLACK), store: wgpu::StoreOp::Store } })],
            depth_stencil_attachment: None,
            timestamp_writes: None,
            occlusion_query_set: None,
            multiview_mask: None,
        });
        pass.set_pipeline(&self.draw);
        pass.set_bind_group(0, &self.draw_group, &[]);
        pass.draw(0..3, 0..1);
    }
}

/// The headless render check (§6.6): the window's pipelines and buffers on the software adapter,
/// drawing into an `Rgba8Unorm` texture that is read back.
pub struct Offscreen {
    /// The adapter's name and backend.
    pub adapter: String,
    r: Renderer,
}

impl Offscreen {
    /// `Err` (the check is `unavailable`) when no software adapter with compute shaders,
    /// fragment-stage storage buffers and the limits for `slot_count` can be created.
    // @spec NC-ZOO-PETRI-VIEW-019, NC-ZOO-PETRI-VIEW-020
    pub fn new(w: u32, h: u32, slot_count: u64) -> Result<Offscreen, String> {
        let adapter = gpu::software_adapter()?;
        let info = adapter.get_info();
        let name = format!("{} ({:?}, {:?})", info.name, info.backend, info.device_type);
        let (device, queue) = gpu::open_device(&adapter, slot_count)?;
        Ok(Offscreen { adapter: name, r: Renderer::new(device, queue, wgpu::TextureFormat::Rgba8Unorm, w, h, slot_count) })
    }

    /// Applies one frame to the slot mirror.
    pub fn apply(&mut self, f: &Frame) {
        self.r.apply(f);
    }

    /// Draws into an `sw × sh` texture and returns its RGBA8 pixels, row 0 (the top) first.
    pub fn render(&mut self, sw: u32, sh: u32) -> Vec<u8> {
        let d = &self.r.device;
        let texture = d.create_texture(&wgpu::TextureDescriptor {
            label: Some("offscreen"),
            size: wgpu::Extent3d { width: sw, height: sh, depth_or_array_layers: 1 },
            mip_level_count: 1,
            sample_count: 1,
            dimension: wgpu::TextureDimension::D2,
            format: wgpu::TextureFormat::Rgba8Unorm,
            usage: wgpu::TextureUsages::RENDER_ATTACHMENT | wgpu::TextureUsages::COPY_SRC,
            view_formats: &[],
        });
        let row = (sw * 4).div_ceil(wgpu::COPY_BYTES_PER_ROW_ALIGNMENT) * wgpu::COPY_BYTES_PER_ROW_ALIGNMENT;
        let readback = d.create_buffer(&wgpu::BufferDescriptor { label: Some("readback"), size: u64::from(row * sh), usage: wgpu::BufferUsages::COPY_DST | wgpu::BufferUsages::MAP_READ, mapped_at_creation: false });
        let view = texture.create_view(&wgpu::TextureViewDescriptor::default());
        let mut enc = d.create_command_encoder(&wgpu::CommandEncoderDescriptor { label: Some("offscreen") });
        self.r.draw(&mut enc, &view, sw, sh);
        enc.copy_texture_to_buffer(
            wgpu::TexelCopyTextureInfo { texture: &texture, mip_level: 0, origin: wgpu::Origin3d::ZERO, aspect: wgpu::TextureAspect::All },
            wgpu::TexelCopyBufferInfo { buffer: &readback, layout: wgpu::TexelCopyBufferLayout { offset: 0, bytes_per_row: Some(row), rows_per_image: Some(sh) } },
            wgpu::Extent3d { width: sw, height: sh, depth_or_array_layers: 1 },
        );
        self.r.queue.submit([enc.finish()]);
        let slice = readback.slice(..);
        slice.map_async(wgpu::MapMode::Read, |r| r.expect("map readback"));
        d.poll(wgpu::PollType::wait_indefinitely()).expect("poll");
        let mapped = slice.get_mapped_range().expect("mapped");
        let mut out = Vec::with_capacity((sw * sh * 4) as usize);
        for y in 0..sh as usize {
            out.extend_from_slice(&mapped[y * row as usize..y * row as usize + sw as usize * 4]);
        }
        drop(mapped);
        readback.unmap();
        out
    }
}
