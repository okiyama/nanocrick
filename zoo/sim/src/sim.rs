//! The simulation: table, clock, gates, apply, tick, ring, log, audio, DLQ, image.
use crate::consts::*;
use crate::rules::{iatan2, isqrt, wander};
use nc_abi::{bytemuck, dlq, layout, profile, status, AudioEvent, EcsCommandPayload, EntityState, SavepointHeader, WireRecord, NC_DLQ_OP_HOST};
use nc_core::forms::dlq_record;
use nc_core::savepoint::{file_size, image, merkle_root, validate_bytes, CommitHeader};
use nc_core::state::StateTable;
use nc_core::validate::{validate, ValidationCtx};
use sha2::{Digest, Sha256};

const GRID: usize = 32;
const CELLS: usize = GRID * GRID;
const PAGE: usize = 4096;

/// What `ingest` did with a record.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Ingest {
    Applied,
    Replayed,
    DeadLettered { reason: u16, op_index: u8 },
    Tick,
    Barrier,
    EndOfStream,
    Stopped,
}

/// Why a restore was refused (the first failing check, in this order).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum RestoreError {
    Invalid,
    Config,
    Timestamp,
    SlotBounds,
}

/// An accepted command as kept in the input log.
#[derive(Clone, Copy)]
struct Logged {
    kind: u16,
    domain: u32,
    target: u32,
    player: u32,
    target_tick: u64,
    x: i32,
    y: i32,
    vx: i32,
    vy: i32,
    amount: i32,
    et: u16,
    anim: u16,
}

/// The audio ring: single producer, single consumer, fixed capacity.
struct AudioRing {
    buf: Vec<AudioEvent>,
    head: usize,
    len: usize,
    dropped: u64,
}

impl AudioRing {
    fn new() -> AudioRing {
        AudioRing { buf: vec![bytemuck::Zeroable::zeroed(); AUDIO_RING_LEN], head: 0, len: 0, dropped: 0 }
    }
    fn clear(&mut self) {
        self.head = 0;
        self.len = 0;
        self.dropped = 0;
    }
    // @spec NC-ZOO-AUD-001, NC-ZOO-AUD-002
    fn push(&mut self, tick: u64, patch: u16, source: u32, at: &EntityState) {
        if self.len == AUDIO_RING_LEN {
            self.dropped += 1;
            return;
        }
        let ev = AudioEvent {
            tick_id: tick,
            pos_x_mm: at.pos_x_um / 1000,
            pos_y_mm: at.pos_y_um / 1000,
            sound_patch_id: patch,
            pitch_offset_cents: ((source as i64 * 37) % 401 - 200) as i16,
            gain_milli_db: 0,
            flags: 2,
            source_entity_id: source,
            pos_z_mm: 0, // stub: Phase 6 sets at.pos_z_um / 1000
        };
        let at = (self.head + self.len) % AUDIO_RING_LEN;
        self.buf[at] = ev;
        self.len += 1;
    }
}

/// Counting-sort grid and entity lists of one tick (scratch, preallocated).
struct Scratch {
    /// `CELLS + 1` start offsets into `items`.
    cell_start: Vec<u32>,
    cursor: Vec<u32>,
    items: Vec<u32>,
    preds: Vec<u32>,
    beacons: Vec<u32>,
}

/// The murmuration simulation.
pub struct Sim {
    table: StateTable,
    slot_count: u32,
    /// Copy of the table taken after the flag clear (tick step 3 reads it).
    copy: Vec<EntityState>,
    /// `64 * slot_count * 64` bytes: slot `t mod 64` is the table from which bucket `t` replays.
    ring: Vec<u8>,
    buckets: Vec<Vec<Logged>>,
    scratch: Scratch,
    audio: AudioRing,
    dlq_buf: Vec<WireRecord>,
    dlq_head: usize,
    dlq_len: usize,
    dlq_hasher: Sha256,
    dlq_count: u64,
    last_dlq_reason: u16,
    current_tick: u64,
    last_barrier_tick: u64,
    epoch: u64,
    ingress_index: u64,
    stopped: bool,
    /// The committed image: capacity for one image reserved at construction, reused by every barrier.
    image: Vec<u8>,
    image_valid: bool,
}

/// `n` zeroed bytes, or `None` when the allocation fails.
fn zeroed_bytes(n: usize) -> Option<Vec<u8>> {
    if n == 0 {
        return Some(Vec::new());
    }
    let layout = std::alloc::Layout::array::<u8>(n).ok()?;
    // SAFETY: the layout is non-zero-sized; a non-null result is `n` zeroed bytes owned by the
    // new `Vec`, allocated with the global allocator at the layout `Vec<u8>` frees it with.
    unsafe {
        let p = std::alloc::alloc_zeroed(layout);
        if p.is_null() {
            None
        } else {
            Some(Vec::from_raw_parts(p, n, n))
        }
    }
}

fn entities_mut(t: &mut StateTable) -> &mut [EntityState] {
    bytemuck::cast_slice_mut(t.slots_mut())
}

fn cell_axis(p: i32) -> i64 {
    (((p as i64) + W) >> 20).clamp(0, GRID as i64 - 1)
}

fn alive(e: &EntityState) -> bool {
    e.state_flags & ALIVE != 0
}

fn unpack(v: u64) -> (i32, i32) {
    (v as u32 as i32, (v >> 32) as u32 as i32)
}

/// Wall-avoidance term of one axis (§3.4).
fn wall(p: i64) -> i64 {
    let e = W - MARGIN;
    if p > e {
        (e - p) * K_WALL / 65536
    } else if p < -e {
        (-e - p) * K_WALL / 65536
    } else {
        0
    }
}

/// The speed clamp of §3.4 with minimum `vmin` and maximum `vmax`.
fn clamp_speed(vx: i64, vy: i64, vmin: i64, vmax: i64) -> (i64, i64) {
    let s2 = vx * vx + vy * vy;
    if s2 > vmax * vmax {
        let s = isqrt(s2);
        (vx * vmax / s, vy * vmax / s)
    } else if s2 == 0 {
        (vmin, 0)
    } else if s2 < vmin * vmin {
        let s = isqrt(s2);
        (vx * vmin / s, vy * vmin / s)
    } else {
        (vx, vy)
    }
}

/// Adds the position step and the wall reflection (§3.4), returning the stored values.
fn integrate(e: &mut EntityState, vx: i64, vy: i64) {
    let (mut vx, mut vy) = (vx, vy);
    let mut px = e.pos_x_um as i64 + vx * TICK_MS;
    let mut py = e.pos_y_um as i64 + vy * TICK_MS;
    if px > W {
        px = W;
        vx = -vx.abs();
    } else if px < -W {
        px = -W;
        vx = vx.abs();
    }
    if py > W {
        py = W;
        vy = -vy.abs();
    } else if py < -W {
        py = -W;
        vy = vy.abs();
    }
    e.pos_x_um = px as i32;
    e.pos_y_um = py as i32;
    e.vel_x_mm_s = vx as i32;
    e.vel_y_mm_s = vy as i32;
    e.rotation_mrad = iatan2(vy, vx);
}

/// Steering of boid `i` from the table copy (§3.4): the new velocity before integration.
fn steer_boid(i: usize, copy: &[EntityState], sc: &Scratch, t: u64) -> (i64, i64) {
    let e = &copy[i];
    let (px, py) = (e.pos_x_um as i64, e.pos_y_um as i64);
    let (vx, vy) = (e.vel_x_mm_s as i64, e.vel_y_mm_s as i64);
    let (cx, cy) = (cell_axis(e.pos_x_um), cell_axis(e.pos_y_um));
    let (mut n, mut spx, mut spy, mut svx, mut svy, mut sepx, mut sepy) = (0i64, 0i64, 0i64, 0i64, 0i64, 0i64, 0i64);
    for ny in cy - 1..=cy + 1 {
        if !(0..GRID as i64).contains(&ny) {
            continue;
        }
        for nx in cx - 1..=cx + 1 {
            if !(0..GRID as i64).contains(&nx) {
                continue;
            }
            let c = (ny * GRID as i64 + nx) as usize;
            for &j in &sc.items[sc.cell_start[c] as usize..sc.cell_start[c + 1] as usize] {
                if j as usize == i {
                    continue;
                }
                let o = &copy[j as usize];
                let (dx, dy) = (px - o.pos_x_um as i64, py - o.pos_y_um as i64);
                let d2 = dx * dx + dy * dy;
                if d2 > CELL * CELL {
                    continue;
                }
                n += 1;
                spx += o.pos_x_um as i64;
                spy += o.pos_y_um as i64;
                svx += o.vel_x_mm_s as i64;
                svy += o.vel_y_mm_s as i64;
                if d2 < R_SEP * R_SEP {
                    let d = isqrt(d2);
                    if d == 0 {
                        sepx += R_SEP;
                    } else {
                        sepx += dx * (R_SEP - d) / d;
                        sepy += dy * (R_SEP - d) / d;
                    }
                }
            }
        }
    }
    let (mut dvx, mut dvy) = (0i64, 0i64);
    if n > 0 {
        dvx += (spx / n - px) * K_COH / 65536;
        dvy += (spy / n - py) * K_COH / 65536;
        dvx += (svx / n - vx) * K_ALI / 1024;
        dvy += (svy / n - vy) * K_ALI / 1024;
    }
    dvx += sepx * K_SEP / 65536;
    dvy += sepy * K_SEP / 65536;
    let (mut fx, mut fy) = (0i64, 0i64);
    for &q in &sc.preds {
        let o = &copy[q as usize];
        let (dx, dy) = (px - o.pos_x_um as i64, py - o.pos_y_um as i64);
        let d2 = dx * dx + dy * dy;
        if d2 < R_FLEE * R_FLEE {
            let d = isqrt(d2);
            fx += dx * (R_FLEE - d) / R_FLEE;
            fy += dy * (R_FLEE - d) / R_FLEE;
        }
    }
    dvx += fx * K_FLEE / 65536;
    dvy += fy * K_FLEE / 65536;
    for &b in &sc.beacons {
        let o = &copy[b as usize];
        let (dx, dy) = (o.pos_x_um as i64 - px, o.pos_y_um as i64 - py);
        if dx * dx + dy * dy < R_BEACON * R_BEACON {
            dvx += dx * K_BEACON / 65536;
            dvy += dy * K_BEACON / 65536;
        }
    }
    dvx += wall(px);
    dvy += wall(py);
    let (wx, wy, _) = wander(t, i as u32);
    dvx += wx;
    dvy += wy;
    clamp_speed(vx + dvx.clamp(-DV_MAX, DV_MAX), vy + dvy.clamp(-DV_MAX, DV_MAX), V_MIN, V_MAX)
}

/// Steering of predator `i` (§3.4): hunt the centroid of the boids within `R_HUNT`.
fn steer_predator(i: usize, copy: &[EntityState], sc: &Scratch, t: u64) -> (i64, i64) {
    let e = &copy[i];
    let (px, py) = (e.pos_x_um as i64, e.pos_y_um as i64);
    let (vx, vy) = (e.vel_x_mm_s as i64, e.vel_y_mm_s as i64);
    let (cx, cy) = (cell_axis(e.pos_x_um), cell_axis(e.pos_y_um));
    let (mut n, mut spx, mut spy) = (0i64, 0i64, 0i64);
    for ny in cy - 6..=cy + 6 {
        if !(0..GRID as i64).contains(&ny) {
            continue;
        }
        for nx in cx - 6..=cx + 6 {
            if !(0..GRID as i64).contains(&nx) {
                continue;
            }
            let c = (ny * GRID as i64 + nx) as usize;
            for &j in &sc.items[sc.cell_start[c] as usize..sc.cell_start[c + 1] as usize] {
                let o = &copy[j as usize];
                let (dx, dy) = (px - o.pos_x_um as i64, py - o.pos_y_um as i64);
                if dx * dx + dy * dy < R_HUNT * R_HUNT {
                    n += 1;
                    spx += o.pos_x_um as i64;
                    spy += o.pos_y_um as i64;
                }
            }
        }
    }
    let (mut dvx, mut dvy) = (0i64, 0i64);
    if n > 0 {
        dvx += (spx / n - px) * K_HUNT / 65536;
        dvy += (spy / n - py) * K_HUNT / 65536;
    }
    dvx += wall(px);
    dvy += wall(py);
    let (wx, wy, _) = wander(t, i as u32);
    dvx += wx;
    dvy += wy;
    clamp_speed(vx + dvx.clamp(-DV_MAX, DV_MAX), vy + dvy.clamp(-DV_MAX, DV_MAX), VP_MIN, VP_MAX)
}

/// `tick(t)` of §3.3 steps 1 to 5. `live` enables audio and is the caller's business for the clock.
// @spec NC-ZOO-SIM-002, NC-ZOO-SIM-003, NC-ZOO-SIM-004, NC-ZOO-SIM-005, NC-ZOO-SIM-006, NC-ZOO-SIM-007, NC-ZOO-SIM-008, NC-ZOO-SIM-009, NC-ZOO-SIM-010, NC-ZOO-SIM-012, NC-ZOO-AUD-003
#[allow(clippy::too_many_arguments)]
fn tick_step(table: &mut StateTable, copy: &mut [EntityState], sc: &mut Scratch, audio: &mut AudioRing, ring: &mut [u8], slot_count: usize, t: u64, live: bool) {
    {
        let es = entities_mut(table);
        // 1. Clear HIT_FLASH on every alive entity.
        for e in es.iter_mut() {
            if alive(e) {
                e.state_flags &= !HIT_FLASH;
            }
        }
        copy.copy_from_slice(es);
        // 2. The grid (counting sort by cell) and the predator and beacon lists.
        sc.cell_start.iter_mut().for_each(|c| *c = 0);
        sc.preds.clear();
        sc.beacons.clear();
        let cell = |e: &EntityState| (cell_axis(e.pos_y_um) as usize) * GRID + cell_axis(e.pos_x_um) as usize;
        for (k, e) in copy.iter().enumerate() {
            if !alive(e) {
                continue;
            }
            match e.entity_type {
                BOID => sc.cell_start[cell(e) + 1] += 1,
                PREDATOR => sc.preds.push(k as u32),
                BEACON => sc.beacons.push(k as u32),
                _ => {}
            }
        }
        for c in 0..CELLS {
            sc.cell_start[c + 1] += sc.cell_start[c];
        }
        sc.cursor.copy_from_slice(&sc.cell_start[..CELLS]);
        for (k, e) in copy.iter().enumerate() {
            if alive(e) && e.entity_type == BOID {
                let c = cell(e);
                sc.items[sc.cursor[c] as usize] = k as u32;
                sc.cursor[c] += 1;
            }
        }
        // 3. Steer and integrate in ascending slot order from the copy.
        for i in 0..slot_count {
            let e = &copy[i];
            if !alive(e) {
                continue;
            }
            match e.entity_type {
                BOID => {
                    let (vx, vy) = steer_boid(i, copy, sc, t);
                    integrate(&mut es[i], vx, vy);
                }
                PREDATOR => {
                    let (vx, vy) = steer_predator(i, copy, sc, t);
                    integrate(&mut es[i], vx, vy);
                }
                BEACON => {
                    es[i].vel_x_mm_s = 0;
                    es[i].vel_y_mm_s = 0;
                }
                _ => {}
            }
        }
        // 4. Catches on the integrated positions.
        for i in 0..slot_count {
            if !alive(&es[i]) || es[i].entity_type != BOID {
                continue;
            }
            let (bx, by) = (es[i].pos_x_um as i64, es[i].pos_y_um as i64);
            let mut hit = false;
            for &q in &sc.preds {
                let (dx, dy) = (bx - es[q as usize].pos_x_um as i64, by - es[q as usize].pos_y_um as i64);
                if dx * dx + dy * dy < R_CATCH * R_CATCH {
                    es[i].health = es[i].health.wrapping_sub(1);
                    es[i].state_flags |= HIT_FLASH;
                    hit = true;
                }
            }
            if hit && es[i].health <= 0 {
                es[i].state_flags &= !ALIVE;
                if live {
                    audio.push(t, POP, i as u32, &es[i]);
                }
            }
        }
    }
    // 5. The table into ring slot (t + 1) mod 64.
    let n64 = slot_count * 64;
    let at = ((t + 1) % RING_LEN as u64) as usize * n64;
    ring[at..at + n64].copy_from_slice(&table.as_bytes()[..n64]);
}

/// Applies one logged command to the table (`zoo-design.md` §4.4): a total function of the slot
/// bytes. `audio` carries the ring and `current_tick` for an immediate application, else `None`.
// @spec NC-ZOO-IN-009, NC-ZOO-IN-010, NC-ZOO-IN-011, NC-ZOO-IN-012, NC-ZOO-AUD-001, NC-ZOO-AUD-003
fn apply(es: &mut [EntityState], c: &Logged, audio: Option<(&mut AudioRing, u64)>) {
    let (d, g) = (c.domain as usize, c.target as usize);
    match c.kind {
        SPAWN => {
            let mut e: EntityState = bytemuck::Zeroable::zeroed();
            e.pos_x_um = c.x;
            e.pos_y_um = c.y;
            e.vel_x_mm_s = c.vx;
            e.vel_y_mm_s = c.vy;
            e.rotation_mrad = iatan2(c.vy as i64, c.vx as i64);
            e.health = c.amount;
            e.entity_type = c.et;
            e.anim_state = c.anim;
            e.state_flags = ALIVE;
            e.owner_player_id = c.player;
            e.last_ability_tick = 0;
            es[d] = e;
            if let Some((a, tick)) = audio {
                match c.et {
                    PREDATOR => a.push(tick, ROAR, c.domain, &es[d]),
                    BEACON => a.push(tick, CHIME, c.domain, &es[d]),
                    _ => {}
                }
            }
        }
        SET_VELOCITY => {
            if alive(&es[d]) {
                es[d].vel_x_mm_s = c.vx;
                es[d].vel_y_mm_s = c.vy;
            }
        }
        DAMAGE => {
            if alive(&es[d]) && alive(&es[g]) {
                es[g].health = es[g].health.wrapping_sub(c.amount);
                es[g].state_flags |= HIT_FLASH;
                if es[g].health <= 0 {
                    es[g].state_flags &= !ALIVE;
                    if let Some((a, tick)) = audio {
                        a.push(tick, POP, c.target, &es[g]);
                    }
                }
            }
        }
        DESPAWN => {
            if alive(&es[d]) {
                es[d].state_flags &= !ALIVE;
                if let Some((a, tick)) = audio {
                    a.push(tick, BLIP, c.domain, &es[d]);
                }
            }
        }
        ABILITY => {
            if alive(&es[d]) && alive(&es[g]) {
                let (tx, ty) = (es[g].pos_x_um as i64, es[g].pos_y_um as i64);
                for b in es.iter_mut() {
                    if !alive(b) || b.entity_type != BOID {
                        continue;
                    }
                    let (dx, dy) = (b.pos_x_um as i64 - tx, b.pos_y_um as i64 - ty);
                    if dx * dx + dy * dy < R_PULSE * R_PULSE {
                        b.vel_x_mm_s = (b.vel_x_mm_s as i64 + dx * K_PULSE / 65536).clamp(-VEL_LIMIT, VEL_LIMIT) as i32;
                        b.vel_y_mm_s = (b.vel_y_mm_s as i64 + dy * K_PULSE / 65536).clamp(-VEL_LIMIT, VEL_LIMIT) as i32;
                    }
                }
                es[d].last_ability_tick = c.target_tick as u32;
                if let Some((a, tick)) = audio {
                    a.push(tick, WHOOSH, c.target, &es[g]);
                }
            }
        }
        SET_ROTATION => {
            if alive(&es[d]) {
                es[d].rotation_mrad = c.amount;
            }
        }
        _ => {}
    }
}

/// True when a slot satisfies the field bounds of `NC-ZOO-SIM-014`.
// @spec NC-ZOO-SIM-014
fn slot_in_bounds(bytes: &[u8]) -> bool {
    let e: EntityState = bytemuck::pod_read_unaligned(bytes);
    (-W..=W).contains(&(e.pos_x_um as i64))
        && (-W..=W).contains(&(e.pos_y_um as i64))
        && e.vel_x_mm_s.unsigned_abs() as i64 <= VEL_LIMIT
        && e.vel_y_mm_s.unsigned_abs() as i64 <= VEL_LIMIT
        && (!alive(&e) || e.health > 0)
        && e.entity_type <= BEACON
        && e.state_flags & !(ALIVE | HIT_FLASH) == 0
        && e._reserved.iter().all(|&b| b == 0)
}

impl Sim {
    /// `None` when `slot_count` is outside `1..=65_536` or the memory cannot be reserved.
    // @spec NC-ZOO-SIM-001, NC-ZOO-SIM-013, NC-ZOO-SIM-017, NC-ZOO-RB-001, NC-ZOO-RB-002, NC-ZOO-AUD-002, NC-ZOO-ABI-002
    pub fn new(slot_count: u32) -> Option<Sim> {
        if slot_count == 0 || slot_count > MAX_SLOT_COUNT {
            return None;
        }
        let n = slot_count as usize;
        let ring = zeroed_bytes(RING_LEN * n * 64)?;
        let mut buckets = Vec::with_capacity(RING_LEN);
        for _ in 0..RING_LEN {
            buckets.push(Vec::with_capacity(MAX_COMMANDS_PER_TICK));
        }
        let sim = Sim {
            table: StateTable::new(slot_count as u64),
            slot_count,
            copy: vec![bytemuck::Zeroable::zeroed(); n],
            ring,
            buckets,
            scratch: Scratch {
                cell_start: vec![0; CELLS + 1],
                cursor: vec![0; CELLS],
                items: vec![0; n],
                preds: Vec::with_capacity(n),
                beacons: Vec::with_capacity(n),
            },
            audio: AudioRing::new(),
            dlq_buf: vec![bytemuck::Zeroable::zeroed(); DLQ_RING_LEN],
            dlq_head: 0,
            dlq_len: 0,
            dlq_hasher: Sha256::new(),
            dlq_count: 0,
            last_dlq_reason: 0,
            current_tick: 0,
            last_barrier_tick: 0,
            epoch: 0,
            ingress_index: 0,
            stopped: false,
            image: Vec::with_capacity(file_size(slot_count as u64) as usize),
            image_valid: false,
        };
        // Every other allocation is in place; leave free heap behind for a barrier's transient
        // image and Merkle leaves (two image sizes plus slack) so a commit never grows the heap.
        let slack = 2 * file_size(slot_count as u64) as usize + (1 << 20);
        drop(std::hint::black_box(zeroed_bytes(slack)?));
        Some(sim)
    }

    /// Ingests one record: host validation, the clock and command gates, then the effect.
    // @spec NC-ZOO-IN-001, NC-ZOO-IN-003, NC-ZOO-IN-015, NC-ZOO-IN-016, NC-ZOO-ABI-008
    pub fn ingest(&mut self, rec: &WireRecord) -> Ingest {
        if self.stopped {
            return Ingest::Stopped;
        }
        let r = self.process(rec);
        self.ingress_index += 1;
        r
    }

    fn process(&mut self, rec: &WireRecord) -> Ingest {
        let ctx = ValidationCtx { layout_id: layout::ECS_COMMAND, slot_count: self.slot_count as u64, last_committed_epoch: self.epoch };
        if let Err(reason) = validate(rec, &ctx) {
            return self.dead_letter(rec, reason, NC_DLQ_OP_HOST);
        }
        match rec.status_flag {
            status::END_OF_STREAM => {
                self.stopped = true;
                Ingest::EndOfStream
            }
            status::TICK => {
                if rec.sequence_id != self.current_tick || rec.timestamp_ns != rec.sequence_id.wrapping_mul(TICK_NS) {
                    return self.dead_letter(rec, dlq::MALFORMED_CONTROL, NC_DLQ_OP_HOST);
                }
                self.live_tick();
                Ingest::Tick
            }
            status::CHECKPOINT => {
                if rec.timestamp_ns != self.current_tick.wrapping_mul(TICK_NS) {
                    return self.dead_letter(rec, dlq::MALFORMED_CONTROL, NC_DLQ_OP_HOST);
                }
                self.commit(rec);
                Ingest::Barrier
            }
            _ => match self.gate(rec) {
                None => self.dead_letter(rec, dlq::OPERATOR_REJECT, 0),
                Some(c) => self.accept(c),
            },
        }
    }

    // @spec NC-ZOO-IN-002, NC-ZOO-IN-014
    fn dead_letter(&mut self, rec: &WireRecord, reason: u16, op_index: u8) -> Ingest {
        let form = dlq_record(rec, op_index, reason);
        self.dlq_hasher.update(bytemuck::bytes_of(&form));
        self.dlq_buf[self.dlq_head] = form;
        self.dlq_head = (self.dlq_head + 1) % DLQ_RING_LEN;
        self.dlq_len = (self.dlq_len + 1).min(DLQ_RING_LEN);
        self.dlq_count += 1;
        self.last_dlq_reason = reason;
        Ingest::DeadLettered { reason, op_index }
    }

    /// The command gate of `zoo-design.md` §4.3: the logged command, or `None` to reject.
    // @spec NC-ZOO-IN-002, NC-ZOO-IN-004, NC-ZOO-IN-005, NC-ZOO-IN-006, NC-ZOO-IN-007, NC-ZOO-RB-001, NC-ZOO-SIM-015
    fn gate(&self, rec: &WireRecord) -> Option<Logged> {
        let kind = rec.category_code;
        if !(SPAWN..=SET_ROTATION).contains(&kind) {
            return None;
        }
        let p: EcsCommandPayload = bytemuck::pod_read_unaligned(&rec.payload);
        let tt = p.target_tick;
        if tt > self.current_tick || tt < self.window_low() || rec.timestamp_ns != tt.wrapping_mul(TICK_NS) {
            return None;
        }
        if p._reserved.iter().any(|&b| b != 0) || p.target_entity >= self.slot_count {
            return None;
        }
        let (x, y) = unpack(rec.primary_value as u64);
        let (vx, vy) = unpack(rec.secondary_value);
        let c = Logged { kind, domain: rec.domain_id, target: p.target_entity, player: p.player_id, target_tick: tt, x, y, vx, vy, amount: p.amount, et: p.entity_type, anim: p.anim_state };
        let es = self.entities();
        let subject = es[c.domain as usize];
        let vel_ok = vx.unsigned_abs() as i64 <= VEL_LIMIT && vy.unsigned_abs() as i64 <= VEL_LIMIT;
        let pairs_zero = rec.primary_value == 0 && rec.secondary_value == 0;
        let tail_zero = c.amount == 0 && c.et == 0 && c.anim == 0;
        let ok = match kind {
            SPAWN => {
                !alive(&subject)
                    && c.target == c.domain
                    && c.et <= BEACON
                    && c.amount > 0
                    && (-W..=W).contains(&(x as i64))
                    && (-W..=W).contains(&(y as i64))
                    && vel_ok
            }
            _ => {
                let common = alive(&subject) && subject.owner_player_id == c.player;
                common
                    && match kind {
                        SET_VELOCITY => c.target == c.domain && rec.primary_value == 0 && tail_zero && vel_ok,
                        DAMAGE => pairs_zero && c.et == 0 && c.anim == 0 && c.amount > 0 && alive(&es[c.target as usize]),
                        DESPAWN => c.target == c.domain && pairs_zero && tail_zero,
                        ABILITY => {
                            pairs_zero
                                && tail_zero
                                && alive(&es[c.target as usize])
                                && (subject.last_ability_tick == 0 || tt >= subject.last_ability_tick as u64 + ABILITY_COOLDOWN)
                        }
                        _ => c.target == c.domain && pairs_zero && c.et == 0 && c.anim == 0 && (-3142..=3142).contains(&c.amount),
                    }
            }
        };
        if !ok || self.buckets[(tt % RING_LEN as u64) as usize].len() >= MAX_COMMANDS_PER_TICK {
            return None;
        }
        Some(c)
    }

    /// Logs an accepted command and applies it: immediately, or through rollback and replay.
    // @spec NC-ZOO-IN-008, NC-ZOO-RB-003
    fn accept(&mut self, c: Logged) -> Ingest {
        self.buckets[(c.target_tick % RING_LEN as u64) as usize].push(c);
        if c.target_tick == self.current_tick {
            let tick = self.current_tick;
            apply(entities_mut(&mut self.table), &c, Some((&mut self.audio, tick)));
            Ingest::Applied
        } else {
            self.replay(c.target_tick);
            Ingest::Replayed
        }
    }

    /// Overwrites the table with ring slot `t_late` and re-runs buckets and ticks up to the
    /// current tick; no audio, no clock change.
    // @spec NC-ZOO-RB-003, NC-ZOO-RB-004, NC-ZOO-AUD-003
    fn replay(&mut self, t_late: u64) {
        let n = self.slot_count as usize;
        let n64 = n * 64;
        let at = (t_late % RING_LEN as u64) as usize * n64;
        self.table.load(&self.ring[at..at + n64]);
        for u in t_late..self.current_tick {
            self.apply_bucket(u);
            tick_step(&mut self.table, &mut self.copy, &mut self.scratch, &mut self.audio, &mut self.ring, n, u, false);
        }
        self.apply_bucket(self.current_tick);
    }

    fn apply_bucket(&mut self, tick: u64) {
        let b = (tick % RING_LEN as u64) as usize;
        for k in 0..self.buckets[b].len() {
            let c = self.buckets[b][k];
            apply(entities_mut(&mut self.table), &c, None);
        }
    }

    /// A live `tick(current_tick)` for an accepted `TICK` record.
    // @spec NC-ZOO-RB-005
    fn live_tick(&mut self) {
        let t = self.current_tick;
        tick_step(&mut self.table, &mut self.copy, &mut self.scratch, &mut self.audio, &mut self.ring, self.slot_count as usize, t, true);
        self.current_tick = t + 1;
        self.buckets[((t + 1) % RING_LEN as u64) as usize].clear();
    }

    /// Commits the barrier of an accepted `CHECKPOINT`: builds the canonical image.
    // @spec NC-ZOO-SP-001, NC-ZOO-SP-003, NC-ZOO-SP-005, NC-ZOO-SP-006, NC-ZOO-IN-013
    fn commit(&mut self, rec: &WireRecord) {
        let h = CommitHeader {
            epoch_id: rec.sequence_id,
            ingress_record_offset: self.ingress_index + 1,
            egress_record_offset: 0,
            dlq_record_offset: self.dlq_count,
            barrier_timestamp_ns: rec.timestamp_ns,
        };
        self.store_image(&image(&self.table, profile::ENTITY, &h));
        self.epoch = rec.sequence_id;
        self.last_barrier_tick = self.current_tick;
    }

    pub fn current_tick(&self) -> u64 {
        self.current_tick
    }
    /// The last committed epoch (0 before the first commit).
    pub fn epoch(&self) -> u64 {
        self.epoch
    }
    pub fn last_barrier_tick(&self) -> u64 {
        self.last_barrier_tick
    }
    /// `max(current_tick - 63, last_barrier_tick)`.
    pub fn window_low(&self) -> u64 {
        self.current_tick.saturating_sub(RING_LEN as u64 - 1).max(self.last_barrier_tick)
    }
    /// Records consumed so far (the index the next record will have).
    pub fn ingress_index(&self) -> u64 {
        self.ingress_index
    }
    pub fn stopped(&self) -> bool {
        self.stopped
    }
    pub fn slot_count(&self) -> u32 {
        self.slot_count
    }
    pub fn state_table(&self) -> &StateTable {
        &self.table
    }
    /// The live table: `slot_count * 64` bytes.
    pub fn table(&self) -> &[u8] {
        &self.table.as_bytes()[..self.slot_count as usize * 64]
    }
    pub fn entities(&self) -> &[EntityState] {
        bytemuck::cast_slice(self.table())
    }
    /// Ring snapshot of `tick`, or `None` outside `[window_low, current_tick]`.
    // @spec NC-ZOO-RB-002, NC-ZOO-ABI-005
    pub fn ring_slot(&self, tick: u64) -> Option<&[u8]> {
        if tick < self.window_low() || tick > self.current_tick {
            return None;
        }
        let n64 = self.slot_count as usize * 64;
        let at = (tick % RING_LEN as u64) as usize * n64;
        Some(&self.ring[at..at + n64])
    }
    pub fn alive(&self, entity_type: u16) -> u32 {
        self.entities().iter().filter(|e| alive(e) && e.entity_type == entity_type).count() as u32
    }
    pub fn lowest_dead_slot(&self, from: u32) -> Option<u32> {
        if from >= self.slot_count {
            return None;
        }
        (from..self.slot_count).find(|&k| !alive(&self.entities()[k as usize]))
    }
    /// The alive boid nearest to `(x, y)`, lowest slot on a tie.
    pub fn entity_near(&self, x: i32, y: i32, _z: i32) -> Option<u32> {
        let mut best: Option<(i64, u32)> = None;
        for (k, e) in self.entities().iter().enumerate() {
            if !alive(e) || e.entity_type != BOID {
                continue;
            }
            let (dx, dy) = (e.pos_x_um as i64 - x as i64, e.pos_y_um as i64 - y as i64);
            let d2 = dx * dx + dy * dy;
            if best.is_none_or(|(b, _)| d2 < b) {
                best = Some((d2, k as u32));
            }
        }
        best.map(|(_, k)| k)
    }
    /// The hill function `ground(x, y)` in micrometers (stub).
    // @spec NC-ZOO-ABI-005
    pub fn ground_z(_x: i32, _y: i32) -> i32 {
        todo!("Phase 6")
    }
    pub fn dlq_count(&self) -> u64 {
        self.dlq_count
    }
    pub fn last_dlq_reason(&self) -> u16 {
        self.last_dlq_reason
    }
    /// Number of records currently held by the DLQ ring.
    pub fn dlq_len(&self) -> usize {
        self.dlq_len
    }
    /// The `k`-th oldest record of the DLQ ring (`k < dlq_len`).
    pub fn dlq_at(&self, k: usize) -> Option<&WireRecord> {
        if k >= self.dlq_len {
            return None;
        }
        Some(&self.dlq_buf[(self.dlq_head + DLQ_RING_LEN - self.dlq_len + k) % DLQ_RING_LEN])
    }
    /// The most recent (at most 256) dead-lettered records in DLQ form, oldest first.
    pub fn dlq_recent(&self) -> Vec<WireRecord> {
        (0..self.dlq_len).filter_map(|k| self.dlq_at(k).copied()).collect()
    }
    pub fn dlq_digest(&self) -> [u8; 32] {
        self.dlq_hasher.clone().finalize().into()
    }
    pub fn state_root(&self) -> [u8; 32] {
        merkle_root(self.table())
    }
    pub fn committed_image(&self) -> Option<&[u8]> {
        self.image_valid.then_some(&self.image[..])
    }

    /// Replaces the committed image with `bytes` (within the capacity reserved at construction).
    fn store_image(&mut self, bytes: &[u8]) {
        self.image.clear();
        self.image.extend_from_slice(bytes);
        self.image_valid = true;
    }

    /// Restores from a canonical savepoint image of this configuration.
    // @spec NC-ZOO-SP-004
    pub fn restore(&mut self, image: &[u8]) -> Result<(), RestoreError> {
        let h = validate_bytes(image).map_err(|_| RestoreError::Invalid)?;
        if h.slot_count != self.slot_count as u64 || h.profile_id != profile::ENTITY {
            return Err(RestoreError::Config);
        }
        if h.barrier_timestamp_ns % TICK_NS != 0 {
            return Err(RestoreError::Timestamp);
        }
        let slots = &image[PAGE..PAGE + self.slot_count as usize * 64];
        if !slots.chunks_exact(64).all(slot_in_bounds) {
            return Err(RestoreError::SlotBounds);
        }
        self.table.load(slots);
        self.reset_to(&h);
        self.store_image(image);
        Ok(())
    }

    /// Restore from a table already loaded by `Store::open`.
    // @spec NC-ZOO-SP-004, NC-ZOO-SP-002
    pub fn adopt_restored(&mut self, header: &SavepointHeader) -> Result<(), RestoreError> {
        if header.slot_count != self.slot_count as u64 || header.profile_id != profile::ENTITY {
            return Err(RestoreError::Config);
        }
        if header.barrier_timestamp_ns % TICK_NS != 0 {
            return Err(RestoreError::Timestamp);
        }
        if !self.table().chunks_exact(64).all(slot_in_bounds) {
            return Err(RestoreError::SlotBounds);
        }
        let h = CommitHeader {
            epoch_id: header.epoch_id,
            ingress_record_offset: header.ingress_record_offset,
            egress_record_offset: header.egress_record_offset,
            dlq_record_offset: header.dlq_record_offset,
            barrier_timestamp_ns: header.barrier_timestamp_ns,
        };
        self.store_image(&image(&self.table, profile::ENTITY, &h));
        self.reset_to(header);
        Ok(())
    }

    /// The bookkeeping of `zoo-design.md` §7.2 once the table holds the barrier's slots.
    fn reset_to(&mut self, h: &SavepointHeader) {
        self.current_tick = h.barrier_timestamp_ns / TICK_NS;
        self.last_barrier_tick = self.current_tick;
        self.ingress_index = h.ingress_record_offset;
        self.epoch = h.epoch_id;
        self.dlq_count = h.dlq_record_offset;
        self.last_dlq_reason = 0;
        self.dlq_head = 0;
        self.dlq_len = 0;
        self.dlq_hasher = Sha256::new();
        self.buckets.iter_mut().for_each(|b| b.clear());
        self.audio.clear();
        self.stopped = false;
        let n64 = self.slot_count as usize * 64;
        let at = (self.current_tick % RING_LEN as u64) as usize * n64;
        self.ring[at..at + n64].copy_from_slice(&self.table.as_bytes()[..n64]);
    }

    /// Pops up to `out.len()` audio events, oldest first.
    pub fn drain_audio(&mut self, out: &mut [AudioEvent]) -> usize {
        let n = out.len().min(self.audio.len);
        for o in out.iter_mut().take(n) {
            *o = self.audio.buf[self.audio.head];
            self.audio.head = (self.audio.head + 1) % AUDIO_RING_LEN;
            self.audio.len -= 1;
        }
        n
    }
    pub fn audio_dropped(&self) -> u64 {
        self.audio.dropped
    }
}
