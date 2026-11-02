//! `extern "C"` exports of the `wasm32` module (`zoo-design.md` §10). Pure glue: every
//! simulation step lives in `sim.rs`. A handle is a `Box<Inst>` pointer.
use crate::encode::Encoder;
use crate::gen::{generate_bytes, Scenario};
use crate::sim::{Ingest, RestoreError, Sim};
use nc_abi::{bytemuck, AudioEvent, WireRecord};

/// One module instance: the simulation, the record encoder and the 128-byte staging record.
struct Inst {
    sim: Sim,
    enc: Encoder,
    rec: WireRecord,
}

fn inst<'a>(h: u32) -> &'a mut Inst {
    // SAFETY: `h` is a handle returned by `nz_create` and not yet passed to `nz_destroy`; the
    // module is single-threaded and the host never re-enters an export.
    unsafe { &mut *(h as usize as *mut Inst) }
}

fn out_bytes<'a>(ptr: u32, len: usize) -> &'a mut [u8] {
    // SAFETY: the host passes a buffer of at least `len` bytes inside linear memory.
    unsafe { std::slice::from_raw_parts_mut(ptr as usize as *mut u8, len) }
}

/// Constructs an instance; `0` when `slot_count` is outside `1..=65_536` or memory cannot be reserved.
// @spec NC-ZOO-ABI-001, NC-ZOO-ABI-002
#[no_mangle]
pub extern "C" fn nz_create(slot_count: u32) -> u32 {
    match Sim::new(slot_count) {
        Some(sim) => Box::into_raw(Box::new(Inst { sim, enc: Encoder::new(), rec: bytemuck::Zeroable::zeroed() })) as usize as u32,
        None => 0,
    }
}

// @spec NC-ZOO-ABI-001
#[no_mangle]
pub extern "C" fn nz_destroy(h: u32) {
    if h != 0 {
        // SAFETY: the handle came from `Box::into_raw` in `nz_create` and is freed once.
        drop(unsafe { Box::from_raw(h as usize as *mut Inst) });
    }
}

// @spec NC-ZOO-ABI-001
#[no_mangle]
pub extern "C" fn nz_record_ptr(h: u32) -> u32 {
    &inst(h).rec as *const WireRecord as usize as u32
}

// @spec NC-ZOO-ABI-001, NC-ZOO-VIEW-002
#[no_mangle]
pub extern "C" fn nz_encode_command(
    h: u32, kind: u32, domain: u32, target: u32, player: u32, target_tick: u64, x: i32, y: i32, z: i32, vx: i32, vy: i32, vz: i32, amount: i32,
    entity_type: u32, anim: u32,
) {
    let i = inst(h);
    i.rec = i.enc.command(kind as u16, domain, target, player, target_tick, x, y, z, vx, vy, vz, amount, entity_type as u16, anim as u16);
}

// @spec NC-ZOO-ABI-001, NC-ZOO-VIEW-002
#[no_mangle]
pub extern "C" fn nz_encode_control(h: u32, status: u32, sequence_id: u64, timestamp_ns: u64) {
    let i = inst(h);
    i.rec = i.enc.control(status as u8, sequence_id, timestamp_ns);
}

// @spec NC-ZOO-ABI-001, NC-ZOO-VIEW-002
#[no_mangle]
pub extern "C" fn nz_encode_poison(h: u32) {
    let i = inst(h);
    i.rec = i.enc.poison();
}

/// Ingests the staging record: `0` applied, `1` rolled back and replayed, `2` dead-lettered,
/// `3` `TICK`, `4` barrier committed, `5` `END_OF_STREAM` accepted, `6` ignored (stopped).
// @spec NC-ZOO-ABI-001, NC-ZOO-ABI-003
#[no_mangle]
pub extern "C" fn nz_ingest(h: u32) -> u32 {
    let i = inst(h);
    let rec = i.rec;
    match i.sim.ingest(&rec) {
        Ingest::Applied => 0,
        Ingest::Replayed => 1,
        Ingest::DeadLettered { .. } => 2,
        Ingest::Tick => 3,
        Ingest::Barrier => 4,
        Ingest::EndOfStream => 5,
        Ingest::Stopped => 6,
    }
}

// @spec NC-ZOO-ABI-001
#[no_mangle]
pub extern "C" fn nz_table_ptr(h: u32) -> u32 {
    inst(h).sim.table().as_ptr() as usize as u32
}

// @spec NC-ZOO-ABI-001
#[no_mangle]
pub extern "C" fn nz_table_len(h: u32) -> u32 {
    inst(h).sim.table().len() as u32
}

/// Ring snapshot of `tick`, `0` outside `[max(current_tick - 63, last_barrier_tick), current_tick]`.
// @spec NC-ZOO-ABI-001, NC-ZOO-ABI-005
#[no_mangle]
pub extern "C" fn nz_ring_slot(h: u32, tick: u64) -> u32 {
    inst(h).sim.ring_slot(tick).map_or(0, |s| s.as_ptr() as usize as u32)
}

// @spec NC-ZOO-ABI-001
#[no_mangle]
pub extern "C" fn nz_current_tick(h: u32) -> u64 {
    inst(h).sim.current_tick()
}

// @spec NC-ZOO-ABI-001
#[no_mangle]
pub extern "C" fn nz_epoch(h: u32) -> u64 {
    inst(h).sim.epoch()
}

// @spec NC-ZOO-ABI-001
#[no_mangle]
pub extern "C" fn nz_window_low(h: u32) -> u64 {
    inst(h).sim.window_low()
}

// @spec NC-ZOO-ABI-001
#[no_mangle]
pub extern "C" fn nz_alive(h: u32, entity_type: u32) -> u32 {
    inst(h).sim.alive(entity_type as u16)
}

/// Alive slots of `entity_type` in ascending slot order into `out_ptr` (`cap_slots` u32s); returns the
/// number of such slots (written only up to `cap_slots`).
// @spec NC-ZOO-ABI-005
#[no_mangle]
pub extern "C" fn nz_slots_of_type(h: u32, entity_type: u32, out_ptr: u32, cap_slots: u32) -> u32 {
    let sim = &inst(h).sim;
    let mut n = 0u32;
    let out = out_ptr as usize as *mut u32;
    for (k, e) in sim.entities().iter().enumerate() {
        if e.state_flags & crate::consts::ALIVE != 0 && e.entity_type == entity_type as u16 {
            if n < cap_slots {
                // SAFETY: the host passed a buffer of at least `cap_slots` u32s.
                unsafe { out.add(n as usize).write(k as u32) };
            }
            n += 1;
        }
    }
    n
}

/// The lowest slot `>= from` that is not alive, `-1` when none.
// @spec NC-ZOO-ABI-001, NC-ZOO-ABI-005
#[no_mangle]
pub extern "C" fn nz_lowest_dead_slot(h: u32, from: u32) -> i32 {
    inst(h).sim.lowest_dead_slot(from).map_or(-1, |k| k as i32)
}

/// The alive boid nearest to `(x, y, z)` (three-dimensional), `-1` when none.
// @spec NC-ZOO-ABI-001, NC-ZOO-ABI-005
#[no_mangle]
pub extern "C" fn nz_entity_near(h: u32, x: i32, y: i32, z: i32) -> i32 {
    inst(h).sim.entity_near(x, y, z).map_or(-1, |k| k as i32)
}

// @spec NC-ZOO-ABI-001
#[no_mangle]
pub extern "C" fn nz_dlq_count(h: u32) -> u64 {
    inst(h).sim.dlq_count()
}

// @spec NC-ZOO-ABI-001
#[no_mangle]
pub extern "C" fn nz_last_dlq_reason(h: u32) -> u32 {
    inst(h).sim.last_dlq_reason() as u32
}

/// Copies up to `cap_records` DLQ records, oldest first; returns how many.
// @spec NC-ZOO-ABI-001, NC-ZOO-ABI-005, NC-ZOO-IN-014
#[no_mangle]
pub extern "C" fn nz_dlq_copy(h: u32, out_ptr: u32, cap_records: u32) -> u32 {
    let sim = &inst(h).sim;
    let n = sim.dlq_len().min(cap_records as usize);
    let out = out_bytes(out_ptr, n * 128);
    for k in 0..n {
        if let Some(r) = sim.dlq_at(k) {
            out[k * 128..(k + 1) * 128].copy_from_slice(bytemuck::bytes_of(r));
        }
    }
    n as u32
}

// @spec NC-ZOO-ABI-001, NC-ZOO-IN-014
#[no_mangle]
pub extern "C" fn nz_dlq_digest(h: u32, out_ptr: u32) {
    out_bytes(out_ptr, 32).copy_from_slice(&inst(h).sim.dlq_digest());
}

// @spec NC-ZOO-ABI-001
#[no_mangle]
pub extern "C" fn nz_state_root(h: u32, out_ptr: u32) {
    out_bytes(out_ptr, 32).copy_from_slice(&inst(h).sim.state_root());
}

/// Length of the committed image, `0` before the first barrier.
// @spec NC-ZOO-ABI-001, NC-ZOO-SP-003
#[no_mangle]
pub extern "C" fn nz_image_len(h: u32) -> u32 {
    inst(h).sim.committed_image().map_or(0, |i| i.len() as u32)
}

// @spec NC-ZOO-ABI-001, NC-ZOO-SP-003
#[no_mangle]
pub extern "C" fn nz_image_ptr(h: u32) -> u32 {
    inst(h).sim.committed_image().map_or(0, |i| i.as_ptr() as usize as u32)
}

/// Restores from the image at `ptr`: `0` ok, `1` structurally invalid, `2` configuration
/// mismatch, `3` timestamp not a tick multiple, `4` a slot violates the bounds.
// @spec NC-ZOO-ABI-001, NC-ZOO-ABI-004
#[no_mangle]
pub extern "C" fn nz_restore(h: u32, ptr: u32, len: u32) -> i32 {
    // SAFETY: the host passes `len` readable bytes inside linear memory.
    let image = unsafe { std::slice::from_raw_parts(ptr as usize as *const u8, len as usize) };
    match inst(h).sim.restore(image) {
        Ok(()) => 0,
        Err(RestoreError::Invalid) => 1,
        Err(RestoreError::Config) => 2,
        Err(RestoreError::Timestamp) => 3,
        Err(RestoreError::SlotBounds) => 4,
    }
}

/// Copies up to `cap_events` 32-byte audio events, oldest first; returns how many.
// @spec NC-ZOO-ABI-001, NC-ZOO-ABI-005
#[no_mangle]
pub extern "C" fn nz_audio_drain(h: u32, out_ptr: u32, cap_events: u32) -> u32 {
    let sim = &mut inst(h).sim;
    let out = out_bytes(out_ptr, cap_events as usize * 32);
    let mut tmp = [<AudioEvent as bytemuck::Zeroable>::zeroed(); 16];
    let mut done = 0usize;
    while done < cap_events as usize {
        let want = (cap_events as usize - done).min(tmp.len());
        let got = sim.drain_audio(&mut tmp[..want]);
        for ev in &tmp[..got] {
            out[done * 32..(done + 1) * 32].copy_from_slice(bytemuck::bytes_of(ev));
            done += 1;
        }
        if got < want {
            break;
        }
    }
    done as u32
}

// @spec NC-ZOO-ABI-001
#[no_mangle]
pub extern "C" fn nz_audio_dropped(h: u32) -> u64 {
    inst(h).sim.audio_dropped()
}

/// Writes the scenario stream when `cap_bytes` suffices; returns its length either way, or `0`
/// (writing nothing) when `64 + boids + bugs + 1 > slot_count`, where the generator has no stream.
// @spec NC-ZOO-ABI-001, NC-ZOO-ABI-005, NC-ZOO-CONF-001
#[no_mangle]
#[allow(clippy::too_many_arguments)]
pub extern "C" fn nz_gen(seed: u64, slot_count: u32, boids: u32, bugs: u32, ticks: u64, checkpoint_every: u64, genesis_only: u32, out_ptr: u32, cap_bytes: u32) -> u32 {
    let sc = Scenario { seed, slot_count, boids, bugs, ticks, checkpoint_every, genesis_only: genesis_only != 0 };
    let bytes = generate_bytes(&sc);
    if bytes.len() <= cap_bytes as usize {
        out_bytes(out_ptr, bytes.len()).copy_from_slice(&bytes);
    }
    bytes.len() as u32
}

/// Writes the layout JSON when `cap_bytes` suffices; returns its length either way.
// @spec NC-ZOO-ABI-001, NC-ZOO-ABI-005, NC-ZOO-VIEW-006
#[no_mangle]
pub extern "C" fn nz_layout_json(out_ptr: u32, cap_bytes: u32) -> u32 {
    let json = crate::layout::layout_json();
    if json.len() <= cap_bytes as usize {
        out_bytes(out_ptr, json.len()).copy_from_slice(json.as_bytes());
    }
    json.len() as u32
}

/// Writes the alive boids' `n, c_x, c_y, c_z, r` as five little-endian `i32`s (all zero when no
/// boid is alive) and returns `n`: over the boids of species `species` when `species <= 3`, over
/// all alive boids otherwise, never over bugs or predators.
// @spec NC-ZOO-ABI-001, NC-ZOO-ABI-005
#[no_mangle]
pub extern "C" fn nz_flock_stats(h: u32, species: u32, out_ptr: u32) -> u32 {
    let stats = inst(h).sim.flock_stats(species);
    let out = out_bytes(out_ptr, 20);
    for (k, v) in stats.iter().enumerate() {
        out[k * 4..k * 4 + 4].copy_from_slice(&v.to_le_bytes());
    }
    stats[0] as u32
}

/// The hill function `ground(x, y)` in micrometers.
// @spec NC-ZOO-ABI-001, NC-ZOO-ABI-005
#[no_mangle]
pub extern "C" fn nz_ground_z(x: i32, y: i32) -> i32 {
    Sim::ground_z(x, y)
}

/// Writes the constants JSON (`zoo-design.md` section 3.4) when `cap_bytes` suffices; returns its
/// length either way.
// @spec NC-ZOO-ABI-001, NC-ZOO-ABI-005, NC-ZOO-VIEW-006
#[no_mangle]
pub extern "C" fn nz_consts_json(out_ptr: u32, cap_bytes: u32) -> u32 {
    let json = crate::consts::consts_json();
    if json.len() <= cap_bytes as usize {
        out_bytes(out_ptr, json.len()).copy_from_slice(json.as_bytes());
    }
    json.len() as u32
}

/// A 16-byte-aligned buffer for the host, `0` when `len` is zero or memory is exhausted.
// @spec NC-ZOO-ABI-001, NC-ZOO-ABI-002
#[no_mangle]
pub extern "C" fn nz_alloc(len: u32) -> u32 {
    match std::alloc::Layout::from_size_align(len as usize, 16) {
        Ok(l) if len > 0 => {
            // SAFETY: the layout has a non-zero size.
            unsafe { std::alloc::alloc(l) as usize as u32 }
        }
        _ => 0,
    }
}

// @spec NC-ZOO-ABI-001
#[no_mangle]
pub extern "C" fn nz_free(ptr: u32, len: u32) {
    if ptr != 0 && len > 0 {
        if let Ok(l) = std::alloc::Layout::from_size_align(len as usize, 16) {
            // SAFETY: `ptr` came from `nz_alloc` with the same `len`.
            unsafe { std::alloc::dealloc(ptr as usize as *mut u8, l) }
        }
    }
}
