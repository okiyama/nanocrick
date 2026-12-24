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

/// The `len` bytes the host passes at `ptr`, empty for a zero length (whatever `ptr` is).
fn in_bytes<'a>(ptr: u32, len: u32) -> &'a [u8] {
    if len == 0 {
        return &[];
    }
    // SAFETY: the host passes `len` readable bytes inside linear memory.
    unsafe { std::slice::from_raw_parts(ptr as usize as *const u8, len as usize) }
}

/// A handle for `sim`, or `0` when it could not be constructed.
fn handle(sim: Option<Sim>) -> u32 {
    match sim {
        Some(sim) => Box::into_raw(Box::new(Inst { sim, enc: Encoder::new(), rec: bytemuck::Zeroable::zeroed() })) as usize as u32,
        None => 0,
    }
}

/// The `nz_restore` code of a refusal; `nz_fork` shares the codes `2` and `4`.
fn refusal_code(e: RestoreError) -> i32 {
    match e {
        RestoreError::Invalid => 1,
        RestoreError::Config => 2,
        RestoreError::Timestamp => 3,
        RestoreError::SlotBounds => 4,
    }
}

/// Constructs an instance; `0` when `slot_count` is outside `1..=65_536` or memory cannot be reserved.
// @spec NC-ZOO-ABI-001, NC-ZOO-ABI-002
#[no_mangle]
pub extern "C" fn nz_create(slot_count: u32) -> u32 {
    handle(Sim::new(slot_count))
}

/// Constructs a fork instance (no rollback ring, no image buffer); `0` exactly as `nz_create` returns it.
// @spec NC-ZOO-SIM-032
#[no_mangle]
pub extern "C" fn nz_create_fork(slot_count: u32) -> u32 {
    handle(Sim::new_fork(slot_count))
}

/// Loads the `len` bytes at `ptr` (a verbatim table of `slot_count * 64` bytes) and `tick` into a fork instance: `0` ok, `2` for a wrong
/// length or a live instance, `4` for a slot that violates the field bounds; the instance is unchanged on refusal. The staging record
/// is left alone.
// @spec NC-ZOO-SIM-032
#[no_mangle]
pub extern "C" fn nz_fork(h: u32, ptr: u32, len: u32, tick: u64) -> i32 {
    match inst(h).sim.load_fork(in_bytes(ptr, len), tick) {
        Ok(()) => 0,
        Err(e) => refusal_code(e),
    }
}

/// Writes the three position fields of `slot` as `i32` micrometres (x, y, z) at `out_ptr`, alive or not, and returns `1` when the slot is
/// `ALIVE` and `0` otherwise; zeros and `0` for `slot >= slot_count`.
// @spec NC-ZOO-SIM-035
#[no_mangle]
pub extern "C" fn nz_entity_pos(h: u32, slot: u32, out_ptr: u32) -> u32 {
    let (pos, alive) = inst(h).sim.entity_pos(slot);
    let out = out_bytes(out_ptr, 12);
    for (k, v) in pos.iter().enumerate() {
        out[k * 4..k * 4 + 4].copy_from_slice(&v.to_le_bytes());
    }
    alive as u32
}

/// The number of slots that are alive boids in `h`'s table and either are not alive boids in the table of `len` bytes at `ptr` or differ
/// from it by more than `threshold_um` in some position component (a negative threshold counts every alive boid of `h`'s table);
/// `0xFFFF_FFFF` when `len != slot_count * 64`.
// @spec NC-ZOO-SIM-035
#[no_mangle]
pub extern "C" fn nz_diff_count(h: u32, ptr: u32, len: u32, threshold_um: i32) -> u32 {
    inst(h).sim.diff_count(in_bytes(ptr, len), threshold_um)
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
/// `3` `TICK`, `4` barrier committed (never on a fork instance), `5` `END_OF_STREAM` accepted, `6` ignored (stopped).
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

/// Ring snapshot of `tick`, `0` outside `[max(current_tick - 63, last_barrier_tick), current_tick]` and for every tick on a fork instance.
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
/// mismatch (and on a fork instance), `3` timestamp not a tick multiple, `4` a slot violates the bounds.
// @spec NC-ZOO-ABI-001, NC-ZOO-ABI-004
#[no_mangle]
pub extern "C" fn nz_restore(h: u32, ptr: u32, len: u32) -> i32 {
    match inst(h).sim.restore(in_bytes(ptr, len)) {
        Ok(()) => 0,
        Err(e) => refusal_code(e),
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
