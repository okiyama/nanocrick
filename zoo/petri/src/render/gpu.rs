//! Adapter and device (petri-design §6.2): the capabilities the dish needs, the limits it
//! requests, and the windowed adapter check of start-up step 2 (exit `69`, §5.4).

/// What the renderer needs of an adapter.
#[derive(Clone, Copy, Debug)]
pub struct Caps {
    /// `DownlevelFlags::COMPUTE_SHADERS`: the compute scatter of `DELTA` frames.
    pub compute_shaders: bool,
    /// `DownlevelFlags::FRAGMENT_STORAGE`: the fragment shader reads the slot mirror.
    pub fragment_storage: bool,
    /// The scatter binds two storage buffers (the mirror and the delta buffer) in one stage.
    pub max_storage_buffers_per_shader_stage: u32,
    pub max_storage_buffer_binding_size: u64,
    pub max_buffer_size: u64,
}

/// Storage buffers the compute stage binds at once.
const STORAGE_PER_STAGE: u32 = 2;

impl Caps {
    /// The capabilities of `adapter`.
    pub fn of(adapter: &wgpu::Adapter) -> Caps {
        let l = adapter.limits();
        let f = adapter.get_downlevel_capabilities().flags;
        Caps {
            compute_shaders: f.contains(wgpu::DownlevelFlags::COMPUTE_SHADERS),
            fragment_storage: f.contains(wgpu::DownlevelFlags::FRAGMENT_STORAGE),
            max_storage_buffers_per_shader_stage: l.max_storage_buffers_per_shader_stage,
            max_storage_buffer_binding_size: l.max_storage_buffer_binding_size,
            max_buffer_size: l.max_buffer_size,
        }
    }
}

/// `slot_count × 64`, or `None` when it does not fit the limits' `u64`.
fn region_bytes(slot_count: u64) -> Option<u64> {
    slot_count.checked_mul(64)
}

/// Refuses an adapter lacking a capability or limit of §6.2, naming it.
// @spec NC-ZOO-PETRI-VIEW-010
pub fn check_caps(caps: &Caps, slot_count: u64) -> Result<(), String> {
    if !caps.compute_shaders {
        return Err("the adapter lacks compute shaders (DownlevelFlags::COMPUTE_SHADERS)".into());
    }
    if !caps.fragment_storage {
        return Err("the adapter lacks storage buffers in the fragment stage (DownlevelFlags::FRAGMENT_STORAGE)".into());
    }
    if caps.max_storage_buffers_per_shader_stage < STORAGE_PER_STAGE {
        return Err(format!(
            "the adapter allows {} storage buffers per shader stage (max_storage_buffers_per_shader_stage), {STORAGE_PER_STAGE} are needed in the compute stage",
            caps.max_storage_buffers_per_shader_stage
        ));
    }
    let Some(need) = region_bytes(slot_count) else {
        return Err(format!("slot_count × 64 for slot_count {slot_count} does not fit max_storage_buffer_binding_size (u64)"));
    };
    if caps.max_storage_buffer_binding_size < need {
        return Err(format!("the adapter's max_storage_buffer_binding_size {} is below slot_count × 64 = {need}", caps.max_storage_buffer_binding_size));
    }
    if caps.max_buffer_size < need {
        return Err(format!("the adapter's max_buffer_size {} is below slot_count × 64 = {need}", caps.max_buffer_size));
    }
    Ok(())
}

/// The limits the device is requested with: the defaults (lowered to the adapter where the
/// adapter is below them), with `max_storage_buffer_binding_size` and `max_buffer_size` each the
/// larger of `slot_count × 64` and the default, capped at `adapter`'s own limit (an adapter
/// below the need is refused by [`check_caps`] first).
pub fn required_limits(adapter: &wgpu::Limits, slot_count: u64) -> wgpu::Limits {
    let need = region_bytes(slot_count).unwrap_or(u64::MAX);
    let d = wgpu::Limits::default();
    let mut l = d.clone().using_resolution(adapter.clone());
    l.max_storage_buffer_binding_size = need.max(d.max_storage_buffer_binding_size).min(adapter.max_storage_buffer_binding_size);
    l.max_buffer_size = need.max(d.max_buffer_size).min(adapter.max_buffer_size);
    l
}

/// Checks `adapter` and requests its device with [`required_limits`].
pub fn open_device(adapter: &wgpu::Adapter, slot_count: u64) -> Result<(wgpu::Device, wgpu::Queue), String> {
    check_caps(&Caps::of(adapter), slot_count)?;
    let required_limits = required_limits(&adapter.limits(), slot_count);
    pollster::block_on(adapter.request_device(&wgpu::DeviceDescriptor { label: Some("nc-petri"), required_limits, ..Default::default() }))
        .map_err(|e| format!("the adapter refused the device (request_device): {e}"))
}

/// The software adapter of the headless render check (`force_fallback_adapter: true`).
pub fn software_adapter() -> Result<wgpu::Adapter, String> {
    let inst = wgpu::Instance::new(wgpu::InstanceDescriptor { backends: wgpu::Backends::VULKAN, ..wgpu::InstanceDescriptor::new_without_display_handle() });
    pollster::block_on(inst.request_adapter(&wgpu::RequestAdapterOptions { power_preference: wgpu::PowerPreference::None, force_fallback_adapter: true, compatible_surface: None, apply_limit_buckets: false }))
        .map_err(|e| format!("no software Vulkan adapter: {e}"))
}

/// The adapter check without a window (the window's own check is offered to the start-up by
/// `run_window`): refuses the default high-performance adapter when it lacks a capability or
/// limit of §6.2 for `slot_count`, naming it.
// @spec NC-ZOO-PETRI-VIEW-010
pub fn probe_adapter(slot_count: u64) -> Result<(), String> {
    let inst = wgpu::Instance::new(wgpu::InstanceDescriptor::new_without_display_handle_from_env());
    let adapter = pollster::block_on(inst.request_adapter(&wgpu::RequestAdapterOptions { power_preference: wgpu::PowerPreference::HighPerformance, ..Default::default() }))
        .map_err(|e| format!("no GPU adapter: {e}"))?;
    check_caps(&Caps::of(&adapter), slot_count)
}
