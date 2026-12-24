//! The simulation: table, clock, gates, apply, tick, ring, log, audio, DLQ, image.
use crate::consts::*;
use crate::rules::{breeze, bug_cruise, clamp_speed, cruise_term, ground, ground_term, home, hunting, iatan2, isqrt, k_ali, k_coh, k_sep, lift, rim, speed_control, wander};
use nc_abi::{bytemuck, dlq, layout, profile, status, AudioEvent, EcsCommandPayload, EntityState, SavepointHeader, WireRecord, NC_DLQ_OP_HOST};
use nc_core::forms::dlq_record;
use nc_core::savepoint::{chunk_count, file_size, image, merkle_root, validate_bytes, CommitHeader};
use nc_core::state::StateTable;
use nc_core::validate::{validate, ValidationCtx};
use sha2::{Digest, Sha256};

/// Cells per horizontal axis and along the altitude (each cell is `CELL = 2^20 um` wide).
const GRID: usize = 32;
const GRID_Z: usize = 16;
const CELLS: usize = GRID * GRID * GRID_Z;
const TREE_CELLS: usize = GRID * GRID;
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
    z: i32,
    vx: i32,
    vy: i32,
    vz: i32,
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
            pos_z_mm: at.pos_z_um / 1000,
        };
        let at = (self.head + self.len) % AUDIO_RING_LEN;
        self.buf[at] = ev;
        self.len += 1;
    }
}

/// A counting-sorted spatial grid of one entity type (scratch, preallocated at construction): the
/// 32 x 32 x 16 cells of `CELL = 2^20 um`, each listing its entities in ascending slot order.
struct Grid {
    /// `CELLS + 1` start offsets into `items`.
    start: Vec<u32>,
    cursor: Vec<u32>,
    items: Vec<u32>,
}

impl Grid {
    fn new(slots: usize) -> Grid {
        Grid { start: vec![0; CELLS + 1], cursor: vec![0; CELLS], items: vec![0; slots] }
    }
    /// The entities of cell `c` in ascending slot order.
    fn cell(&self, c: usize) -> &[u32] {
        &self.items[self.start[c] as usize..self.start[c + 1] as usize]
    }
}

/// Counting-sort grids and entity lists of one tick (scratch, preallocated at construction).
struct Scratch {
    /// The boid grid and the bug grid.
    boids: Grid,
    bugs: Grid,
    /// `TREE_CELLS + 1` start offsets into `tree_items` (the 32 x 32 horizontal tree grid).
    tree_start: Vec<u32>,
    tree_cursor: Vec<u32>,
    tree_items: Vec<u32>,
    /// The alive predators (both species) in ascending slot order.
    preds: Vec<u32>,
}

/// The murmuration simulation.
pub struct Sim {
    table: StateTable,
    slot_count: u32,
    /// Copy of the table taken after the flag clear (tick step 3 reads it).
    copy: Vec<EntityState>,
    /// `64 * slot_count * 64` bytes: slot `t mod 64` is the table from which bucket `t` replays; empty on a fork instance.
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
    /// The committed image: capacity for one image reserved at construction, reused by every barrier; none on a fork instance.
    image: Vec<u8>,
    image_valid: bool,
    /// A fork instance (`zoo-design.md` §5 "Forks"): no rollback ring and no image buffer, commands only for `current_tick`,
    /// every `CHECKPOINT` dead-lettered.
    fork: bool,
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

fn cell_z(p: i32) -> i64 {
    ((p as i64) >> 20).clamp(0, GRID_Z as i64 - 1)
}

/// Index of the 3-D grid cell of an entity: `(cz * 32 + cy) * 32 + cx`.
fn cell3(e: &EntityState) -> usize {
    ((cell_z(e.pos_z_um) as usize * GRID) + cell_axis(e.pos_y_um) as usize) * GRID + cell_axis(e.pos_x_um) as usize
}

fn alive(e: &EntityState) -> bool {
    e.state_flags & ALIVE != 0
}

fn is_static(entity_type: u16) -> bool {
    entity_type == TREE
}

/// `floor(sqrt(n))` for a 128-bit `n` (the flock statistics' mean square is below `2^52`, but the
/// sum that feeds it is not below `2^64`).
fn isqrt_u128(n: u128) -> u128 {
    if n == 0 {
        return 0;
    }
    let mut x: u128 = 1 << ((128 - n.leading_zeros() + 1) / 2);
    loop {
        let y = (x + n / x) / 2;
        if y >= x {
            return x;
        }
        x = y;
    }
}

/// The assigned entity types: `0 BOID`, `1 PREDATOR`, `2 BUG`, `3 TREE`.
fn valid_type(entity_type: u16) -> bool {
    matches!(entity_type, BOID | PREDATOR | BUG | TREE)
}

/// The species of an entity: `anim_state & 3`.
fn species(e: &EntityState) -> usize {
    (e.anim_state & 3) as usize
}

fn unpack(v: u64) -> (i32, i32) {
    (v as u32 as i32, (v >> 32) as u32 as i32)
}

type V3 = [i64; 3];

fn pos3(e: &EntityState) -> V3 {
    [e.pos_x_um as i64, e.pos_y_um as i64, e.pos_z_um as i64]
}

fn vel3(e: &EntityState) -> V3 {
    [e.vel_x_mm_s as i64, e.vel_y_mm_s as i64, e.vel_z_mm_s as i64]
}

fn dist2(a: &V3, b: &V3) -> i64 {
    let (dx, dy, dz) = (a[0] - b[0], a[1] - b[1], a[2] - b[2]);
    dx * dx + dy * dy + dz * dz
}

/// The wall term (§3.4): horizontal walls, and the ceiling when `p_z > Z_MAX - MARGIN`.
fn wall(p: &V3) -> V3 {
    let e = W - MARGIN;
    let mut d = [0i64; 3];
    for a in 0..2 {
        if p[a] > e {
            d[a] = (e - p[a]) * K_WALL / 65536;
        } else if p[a] < -e {
            d[a] = (-e - p[a]) * K_WALL / 65536;
        }
    }
    if p[2] > Z_MAX - MARGIN {
        d[2] = ((Z_MAX - MARGIN) - p[2]) * K_WALL / 65536;
    }
    d
}

/// Position step, wall, ceiling and ground reflections and the heading (§3.4).
fn integrate(e: &mut EntityState, v: V3) {
    let mut v = v;
    let mut p = [e.pos_x_um as i64 + v[0] * TICK_MS, e.pos_y_um as i64 + v[1] * TICK_MS, e.pos_z_um as i64 + v[2] * TICK_MS];
    for a in 0..2 {
        if p[a] > W {
            p[a] = W;
            v[a] = -v[a].abs();
        } else if p[a] < -W {
            p[a] = -W;
            v[a] = v[a].abs();
        }
    }
    if p[2] > Z_MAX {
        p[2] = Z_MAX;
        v[2] = -v[2].abs();
    }
    let g = ground(p[0], p[1]);
    if p[2] < g {
        p[2] = g;
        v[2] = v[2].abs();
    }
    e.pos_x_um = p[0] as i32;
    e.pos_y_um = p[1] as i32;
    e.pos_z_um = p[2] as i32;
    e.vel_x_mm_s = v[0] as i32;
    e.vel_y_mm_s = v[1] as i32;
    e.vel_z_mm_s = v[2] as i32;
    e.rotation_mrad = iatan2(v[1], v[0]);
}

/// The tree term of §3.4 (already scaled by `K_TREE / 65536`) at `p` from the alive trees in the
/// 7 x 7 horizontal cells around `p`'s horizontal cell.
fn tree_term(copy: &[EntityState], sc: &Scratch, p: &V3, cx: i64, cy: i64) -> V3 {
    let mut avoid = [0i64; 3];
    for ny in (cy - 3).max(0)..=(cy + 3).min(GRID as i64 - 1) {
        for nx in (cx - 3).max(0)..=(cx + 3).min(GRID as i64 - 1) {
            let c = (ny as usize) * GRID + nx as usize;
            for &k in &sc.tree_items[sc.tree_start[c] as usize..sc.tree_start[c + 1] as usize] {
                let tp = pos3(&copy[k as usize]);
                let dh2 = (p[0] - tp[0]) * (p[0] - tp[0]) + (p[1] - tp[1]) * (p[1] - tp[1]);
                let d2 = dh2 + (p[2] - tp[2]) * (p[2] - tp[2]);
                if d2 < R_TREE * R_TREE {
                    let d = isqrt(d2);
                    if d == 0 {
                        avoid[0] += R_TREE;
                    } else {
                        for a in 0..3 {
                            avoid[a] += (p[a] - tp[a]) * (R_TREE - d) / d;
                        }
                    }
                }
                if dh2 < R_TRUNK_AVOID * R_TRUNK_AVOID && p[2] < tp[2] {
                    let dh = isqrt(dh2);
                    if dh == 0 {
                        avoid[0] += R_TRUNK_AVOID;
                    } else {
                        for a in 0..2 {
                            avoid[a] += (p[a] - tp[a]) * (R_TRUNK_AVOID - dh) / dh;
                        }
                    }
                }
            }
        }
    }
    avoid.map(|c| c * K_TREE / 65536)
}

/// The per-tick values every steering call needs.
struct Tick {
    t: u64,
    k_coh: i64,
    k_sep: i64,
    k_ali: i64,
}

/// The scan of §3.4 over the `(2r+1)^3` block of cells around entity `i`'s cell in `grid`: the
/// positions are numbered in ascending cell index, visited from position `i mod (2r+1)^3` and
/// wrapping, a position outside the grid skipped as it is reached (it keeps its number), and within
/// a cell the entities are met in ascending slot order from the `(i mod count)`-th, wrapping. Calls
/// `visit(j)` for every candidate `j != i` in that order until `visit` returns `true` (the cap).
/// The start depends on the entity's slot alone, not on the tick, so a sample of a dense cell
/// changes only when the cell's population does.
// @spec NC-ZOO-SIM-005, NC-ZOO-SIM-008, NC-ZOO-SIM-012
#[inline(always)]
fn scan(copy: &[EntityState], grid: &Grid, i: usize, r: i64, mut visit: impl FnMut(usize) -> bool) {
    let e = &copy[i];
    let (cx, cy, cz) = (cell_axis(e.pos_x_um), cell_axis(e.pos_y_um), cell_z(e.pos_z_um));
    let w = 2 * r + 1;
    let total = w * w * w;
    let start = i as i64 % total;
    for q in 0..total {
        let pidx = if start + q >= total { start + q - total } else { start + q };
        let (nz, ny, nx) = (cz + pidx / (w * w) - r, cy + (pidx / w) % w - r, cx + pidx % w - r);
        if !(0..GRID as i64).contains(&nx) || !(0..GRID as i64).contains(&ny) || !(0..GRID_Z as i64).contains(&nz) {
            continue;
        }
        let list = grid.cell(((nz as usize * GRID) + ny as usize) * GRID + nx as usize);
        let m = list.len();
        if m == 0 {
            continue;
        }
        let s = i % m;
        for k in 0..m {
            let j = list[if s + k >= m { s + k - m } else { s + k }] as usize;
            if j != i && visit(j) {
                return;
            }
        }
    }
}

/// What a neighbour scan of a boid or a bug accumulates: the hits (the cap counts them all), the
/// same-species hits with their position and velocity sums, and the separation sum over every hit.
struct Neighbours {
    hits: usize,
    same: i64,
    sum_p: V3,
    sum_v: V3,
    sep: V3,
}

/// Scans `grid` for entity `i`: a hit is a candidate within `CELL` (inclusive), the scan stops at
/// the `K_NBR`-th hit, and separation (strictly inside `r_sep`) reads every hit whatever its species.
fn neighbours(copy: &[EntityState], grid: &Grid, i: usize, r_sep: i64) -> Neighbours {
    let e = &copy[i];
    let (p, s) = (pos3(e), species(e));
    let mut nb = Neighbours { hits: 0, same: 0, sum_p: [0; 3], sum_v: [0; 3], sep: [0; 3] };
    scan(copy, grid, i, 1, |j| {
        let o = &copy[j];
        let op = pos3(o);
        let d2 = dist2(&p, &op);
        if d2 > CELL * CELL {
            return false;
        }
        nb.hits += 1;
        if species(o) == s {
            let ov = vel3(o);
            nb.same += 1;
            for a in 0..3 {
                nb.sum_p[a] += op[a];
                nb.sum_v[a] += ov[a];
            }
        }
        if d2 < r_sep * r_sep {
            let d = isqrt(d2);
            if d == 0 {
                nb.sep[0] += r_sep;
            } else {
                for a in 0..3 {
                    nb.sep[a] += (p[a] - op[a]) * (r_sep - d) / d;
                }
            }
        }
        nb.hits == K_NBR
    });
    nb
}

/// Adds the clamp of `dv` to `lim` per component to `v`, then the speed clamp (`vmin`, `vmax`).
fn finish(v: V3, dv: V3, lim: i64, vmin: i64, vmax: i64) -> V3 {
    clamp_speed([v[0] + dv[0].clamp(-lim, lim), v[1] + dv[1].clamp(-lim, lim), v[2] + dv[2].clamp(-lim, lim)], vmin, vmax)
}

/// Steering of boid `i` from the table copy (§3.4): the new velocity before integration. Cohesion
/// and alignment read the hits of the boid's own species, separation every hit; the cruise
/// altitude, the speed control and the lift follow its species.
// @spec NC-ZOO-SIM-006, NC-ZOO-SIM-019, NC-ZOO-SIM-020, NC-ZOO-SIM-024, NC-ZOO-SIM-025, NC-ZOO-SIM-026, NC-ZOO-SIM-028, NC-ZOO-SIM-029, NC-ZOO-SIM-030
fn steer_boid(i: usize, copy: &[EntityState], sc: &Scratch, k: &Tick) -> V3 {
    let e = &copy[i];
    let (p, v, s) = (pos3(e), vel3(e), species(e));
    let (cx, cy) = (cell_axis(e.pos_x_um), cell_axis(e.pos_y_um));
    let nb = neighbours(copy, &sc.boids, i, R_SEP);
    let mut dv = [0i64; 3];
    if nb.same > 0 {
        for a in 0..3 {
            dv[a] += (nb.sum_p[a] / nb.same - p[a]) * k.k_coh / 65536;
            dv[a] += (nb.sum_v[a] / nb.same - v[a]) * k.k_ali / 1024;
        }
    }
    for a in 0..3 {
        dv[a] += nb.sep[a] * k.k_sep / 65536;
    }
    let mut flee = [0i64; 3];
    for &q in &sc.preds {
        let qp = pos3(&copy[q as usize]);
        let d2 = dist2(&p, &qp);
        if d2 < R_FLEE * R_FLEE {
            let d = isqrt(d2);
            for a in 0..3 {
                flee[a] += (p[a] - qp[a]) * (R_FLEE - d) / R_FLEE;
            }
        }
    }
    for a in 0..3 {
        dv[a] += flee[a] * K_FLEE / 65536;
    }
    let tree = tree_term(copy, sc, &p, cx, cy);
    let wl = wall(&p);
    let w = wander(k.t, i as u32, WANDER, KNOT);
    let w = [w.0, w.1, w.2];
    let (br, hm, spc) = (breeze(k.t, &p), home(&p, R_HOME), speed_control(&v, V_CRUISE_S[s]));
    for a in 0..3 {
        dv[a] += tree[a] + wl[a] + w[a] + br[a] + hm[a] + spc[a];
    }
    dv[2] += ground_term(&p, Z_MARGIN) + cruise_term(p[2], Z_CRUISE_S[s]) + lift(&v, V_CRUISE_S[s]);
    finish(v, dv, DV_MAX, V_MIN, V_MAX)
}

/// Steering of bug `i` (§3.4): same-species cohesion, separation from every bug within `R_SEP_BUG`,
/// the tree term, the ground term with its own margin, the pull to `Z_BUG` above the ground, half
/// the breeze, the garden's home radius, the speed control toward `V_BUG_S[s]`, the wall term and
/// its own wander, clamped at `DV_MAX_BUG`; no alignment, no flee, no lift. No term reads a bird
/// or a predator.
// @spec NC-ZOO-SIM-006, NC-ZOO-SIM-007, NC-ZOO-SIM-019, NC-ZOO-SIM-020, NC-ZOO-SIM-024, NC-ZOO-SIM-025, NC-ZOO-SIM-028, NC-ZOO-SIM-029, NC-ZOO-SIM-031
fn steer_bug(i: usize, copy: &[EntityState], sc: &Scratch, k: &Tick) -> V3 {
    let e = &copy[i];
    let (p, v, s) = (pos3(e), vel3(e), species(e));
    let (cx, cy) = (cell_axis(e.pos_x_um), cell_axis(e.pos_y_um));
    let nb = neighbours(copy, &sc.bugs, i, R_SEP_BUG);
    let mut dv = [0i64; 3];
    if nb.same > 0 {
        for a in 0..3 {
            dv[a] += (nb.sum_p[a] / nb.same - p[a]) * K_COH_BUG / 65536;
        }
    }
    for a in 0..3 {
        dv[a] += nb.sep[a] * K_SEP_BUG / 65536;
    }
    let tree = tree_term(copy, sc, &p, cx, cy);
    let wl = wall(&p);
    let w = wander(k.t, i as u32, WANDER_BUG, KNOT_BUG);
    let w = [w.0, w.1, w.2];
    let (br, hm, spc) = (breeze(k.t, &p), home(&p, R_HOME_BUG), speed_control(&v, V_BUG_S[s]));
    for a in 0..3 {
        dv[a] += tree[a] + wl[a] + w[a] + br[a] / 2 + hm[a] + spc[a];
    }
    dv[2] += ground_term(&p, Z_MARGIN_BUG) + bug_cruise(&p);
    finish(v, dv, DV_MAX_BUG, VB_MIN, VB_MAX)
}

/// Steering of predator `i` (§3.4). A hunter always, and a harrier while the hawk schedule says it
/// hunts, steers toward the centroid of the boids within `R_HUNT` (the scan of the 13 x 13 x 13
/// cells of the boid grid) with the tree, ground, cruise, home, wall and wander terms and no breeze,
/// speed control or lift; a harrier otherwise soars: the rim term replaces the hunt and home terms.
// @spec NC-ZOO-SIM-006, NC-ZOO-SIM-008, NC-ZOO-SIM-019, NC-ZOO-SIM-028
fn steer_predator(i: usize, copy: &[EntityState], sc: &Scratch, k: &Tick) -> V3 {
    let e = &copy[i];
    let (p, v) = (pos3(e), vel3(e));
    let (cx, cy) = (cell_axis(e.pos_x_um), cell_axis(e.pos_y_um));
    let harrier = species(e) == 1;
    let mut dv = [0i64; 3];
    let steer = if !harrier || hunting(k.t) {
        let (mut n, mut sp) = (0i64, [0i64; 3]);
        scan(copy, &sc.boids, i, 6, |j| {
            let op = pos3(&copy[j]);
            if dist2(&p, &op) >= R_HUNT * R_HUNT {
                return false;
            }
            n += 1;
            for a in 0..3 {
                sp[a] += op[a];
            }
            n as usize == K_PREY
        });
        if n > 0 {
            for a in 0..3 {
                dv[a] = (sp[a] / n - p[a]) * K_HUNT / 65536;
            }
        }
        home(&p, R_HOME)
    } else {
        rim(&p)
    };
    let tree = tree_term(copy, sc, &p, cx, cy);
    let wl = wall(&p);
    let w = wander(k.t, i as u32, WANDER, KNOT);
    let w = [w.0, w.1, w.2];
    for a in 0..3 {
        dv[a] += tree[a] + wl[a] + steer[a] + w[a];
    }
    dv[2] += ground_term(&p, Z_MARGIN) + cruise_term(p[2], Z_CRUISE);
    finish(v, dv, DV_MAX, VP_MIN, VP_MAX)
}

/// `tick(t)` of §3.3 steps 1 to 5. `live` enables audio and is the caller's business for the clock. A fork instance passes an
/// empty `ring`, which step 5 leaves alone.
// @spec NC-ZOO-SIM-002, NC-ZOO-SIM-003, NC-ZOO-SIM-004, NC-ZOO-SIM-005, NC-ZOO-SIM-006, NC-ZOO-SIM-007, NC-ZOO-SIM-008, NC-ZOO-SIM-009, NC-ZOO-SIM-010, NC-ZOO-SIM-012, NC-ZOO-SIM-018, NC-ZOO-SIM-019, NC-ZOO-SIM-020, NC-ZOO-SIM-021, NC-ZOO-SIM-023, NC-ZOO-SIM-028, NC-ZOO-SIM-029, NC-ZOO-SIM-030, NC-ZOO-SIM-031, NC-ZOO-AUD-003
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
        // 2. The boid grid, the bug grid and the tree grid (counting sorts by cell, slot order
        //    inside a cell), and the predator list.
        sc.boids.start.iter_mut().for_each(|c| *c = 0);
        sc.bugs.start.iter_mut().for_each(|c| *c = 0);
        sc.tree_start.iter_mut().for_each(|c| *c = 0);
        sc.preds.clear();
        let tcell = |e: &EntityState| cell_axis(e.pos_y_um) as usize * GRID + cell_axis(e.pos_x_um) as usize;
        for (k, e) in copy.iter().enumerate() {
            if !alive(e) {
                continue;
            }
            match e.entity_type {
                BOID => sc.boids.start[cell3(e) + 1] += 1,
                BUG => sc.bugs.start[cell3(e) + 1] += 1,
                PREDATOR => sc.preds.push(k as u32),
                TREE => sc.tree_start[tcell(e) + 1] += 1,
                _ => {}
            }
        }
        for c in 0..CELLS {
            sc.boids.start[c + 1] += sc.boids.start[c];
            sc.bugs.start[c + 1] += sc.bugs.start[c];
        }
        for c in 0..TREE_CELLS {
            sc.tree_start[c + 1] += sc.tree_start[c];
        }
        sc.boids.cursor.copy_from_slice(&sc.boids.start[..CELLS]);
        sc.bugs.cursor.copy_from_slice(&sc.bugs.start[..CELLS]);
        sc.tree_cursor.copy_from_slice(&sc.tree_start[..TREE_CELLS]);
        for (k, e) in copy.iter().enumerate() {
            if !alive(e) {
                continue;
            }
            match e.entity_type {
                BOID => {
                    let c = cell3(e);
                    sc.boids.items[sc.boids.cursor[c] as usize] = k as u32;
                    sc.boids.cursor[c] += 1;
                }
                BUG => {
                    let c = cell3(e);
                    sc.bugs.items[sc.bugs.cursor[c] as usize] = k as u32;
                    sc.bugs.cursor[c] += 1;
                }
                TREE => {
                    let c = tcell(e);
                    sc.tree_items[sc.tree_cursor[c] as usize] = k as u32;
                    sc.tree_cursor[c] += 1;
                }
                _ => {}
            }
        }
        // 3. Steer and integrate in ascending slot order from the copy.
        let tk = Tick { t, k_coh: k_coh(t), k_sep: k_sep(t), k_ali: k_ali(t) };
        for i in 0..slot_count {
            let e = &copy[i];
            if !alive(e) {
                continue;
            }
            match e.entity_type {
                BOID => {
                    let v = steer_boid(i, copy, sc, &tk);
                    integrate(&mut es[i], v);
                }
                PREDATOR => {
                    let v = steer_predator(i, copy, sc, &tk);
                    integrate(&mut es[i], v);
                }
                BUG => {
                    let v = steer_bug(i, copy, sc, &tk);
                    integrate(&mut es[i], v);
                }
                _ => {
                    es[i].vel_x_mm_s = 0;
                    es[i].vel_y_mm_s = 0;
                    es[i].vel_z_mm_s = 0;
                }
            }
        }
        // 4. Catches on the integrated positions: only a hunter (anim_state 0) catches; a harrier,
        //    a bug and a tree take no part.
        if sc.preds.iter().any(|&q| es[q as usize].anim_state == 0) {
            for i in 0..slot_count {
                if !alive(&es[i]) || es[i].entity_type != BOID {
                    continue;
                }
                let bp = pos3(&es[i]);
                let mut hit = false;
                for &q in &sc.preds {
                    if es[q as usize].anim_state == 0 && dist2(&bp, &pos3(&es[q as usize])) < R_CATCH * R_CATCH {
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
    }
    // 5. The table into ring slot (t + 1) mod 64 (a fork instance has no ring).
    if ring.is_empty() {
        return;
    }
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
            e.pos_z_um = c.z;
            e.vel_x_mm_s = c.vx;
            e.vel_y_mm_s = c.vy;
            e.vel_z_mm_s = c.vz;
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
                    _ => {}
                }
            }
        }
        SET_VELOCITY => {
            if alive(&es[d]) {
                es[d].vel_x_mm_s = c.vx;
                es[d].vel_y_mm_s = c.vy;
                es[d].vel_z_mm_s = c.vz;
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
                let tp = pos3(&es[g]);
                for b in es.iter_mut() {
                    if !alive(b) || b.entity_type != BOID {
                        continue;
                    }
                    let bp = pos3(b);
                    if dist2(&bp, &tp) < R_PULSE * R_PULSE {
                        b.vel_x_mm_s = (b.vel_x_mm_s as i64 + (bp[0] - tp[0]) * K_PULSE / 65536).clamp(-VEL_LIMIT, VEL_LIMIT) as i32;
                        b.vel_y_mm_s = (b.vel_y_mm_s as i64 + (bp[1] - tp[1]) * K_PULSE / 65536).clamp(-VEL_LIMIT, VEL_LIMIT) as i32;
                        b.vel_z_mm_s = (b.vel_z_mm_s as i64 + (bp[2] - tp[2]) * K_PULSE / 65536).clamp(-VEL_LIMIT, VEL_LIMIT) as i32;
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

/// True when slot `k` (the 64 bytes `bytes`) satisfies the field bounds of `NC-ZOO-SIM-014`, alive
/// or dead: positions, altitude, velocities, the entity type and `anim_state` (`<= 3`, `<= 1` for a
/// predator), the flags, the reserved bytes, and, for an alive slot only, `health > 0` and the static
/// region: a tree only at a slot below `STATIC_SLOTS` and still, a mobile entity only from
/// `STATIC_SLOTS` on. A dead slot's placement is immaterial: nothing reads or draws it.
// @spec NC-ZOO-SIM-014
fn slot_in_bounds(k: usize, bytes: &[u8]) -> bool {
    let e: EntityState = bytemuck::pod_read_unaligned(bytes);
    let region = !alive(&e)
        || if e.entity_type == TREE {
            k < STATIC_SLOTS as usize && e.vel_x_mm_s == 0 && e.vel_y_mm_s == 0 && e.vel_z_mm_s == 0
        } else {
            k >= STATIC_SLOTS as usize
        };
    (-W..=W).contains(&(e.pos_x_um as i64))
        && (-W..=W).contains(&(e.pos_y_um as i64))
        && e.vel_x_mm_s.unsigned_abs() as i64 <= VEL_LIMIT
        && (0..=Z_MAX).contains(&(e.pos_z_um as i64))
        && e.vel_y_mm_s.unsigned_abs() as i64 <= VEL_LIMIT
        && e.vel_z_mm_s.unsigned_abs() as i64 <= VEL_LIMIT
        && (!alive(&e) || e.health > 0)
        && valid_type(e.entity_type)
        && e.anim_state <= 3
        && (e.entity_type != PREDATOR || e.anim_state <= 1)
        && region
        && e.state_flags & !(ALIVE | HIT_FLASH) == 0
        && e._reserved.iter().all(|&b| b == 0)
}

impl Sim {
    /// A live instance. `None` when `slot_count` is outside `1..=65_536` or the memory cannot be reserved.
    // @spec NC-ZOO-SIM-001, NC-ZOO-SIM-013, NC-ZOO-SIM-017, NC-ZOO-RB-001, NC-ZOO-RB-002, NC-ZOO-AUD-002, NC-ZOO-ABI-002
    pub fn new(slot_count: u32) -> Option<Sim> {
        Sim::build(slot_count, false)
    }

    /// A fork instance (`zoo-design.md` §5 "Forks"): everything `new` allocates except the rollback ring and the image buffer.
    /// `None` exactly when `new` would refuse the slot count, or when the memory cannot be reserved.
    // @spec NC-ZOO-SIM-032, NC-ZOO-SIM-017
    pub fn new_fork(slot_count: u32) -> Option<Sim> {
        Sim::build(slot_count, true)
    }

    fn build(slot_count: u32, fork: bool) -> Option<Sim> {
        if slot_count == 0 || slot_count > MAX_SLOT_COUNT {
            return None;
        }
        let n = slot_count as usize;
        let ring = if fork { Vec::new() } else { zeroed_bytes(RING_LEN * n * 64)? };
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
                boids: Grid::new(n),
                bugs: Grid::new(n),
                tree_start: vec![0; TREE_CELLS + 1],
                tree_cursor: vec![0; TREE_CELLS],
                tree_items: vec![0; n],
                preds: Vec::with_capacity(n),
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
            image: Vec::with_capacity(if fork { 0 } else { file_size(slot_count as u64) as usize }),
            image_valid: false,
            fork,
        };
        // Every other allocation is in place; leave free heap behind for a barrier's transient image and Merkle leaves (two image
        // sizes plus slack) so a commit never grows the heap. A fork instance commits nothing: its one later allocation is the
        // Merkle leaves of a state root, so it keeps those and one wasm page.
        let slack = if fork { chunk_count(slot_count as u64) as usize * 32 + (1 << 16) } else { 2 * file_size(slot_count as u64) as usize + (1 << 20) };
        drop(std::hint::black_box(zeroed_bytes(slack)?));
        Some(sim)
    }

    /// Ingests one record: host validation, the clock and command gates, then the effect.
    // @spec NC-ZOO-IN-001, NC-ZOO-IN-003, NC-ZOO-IN-015, NC-ZOO-IN-016, NC-ZOO-ABI-008, NC-ZOO-SIM-033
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
                // A fork instance has no image to commit: whatever its stamp, a CHECKPOINT that passed host validation is malformed control.
                if self.fork || rec.timestamp_ns != self.current_tick.wrapping_mul(TICK_NS) {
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

    /// The command gate of `zoo-design.md` §4.3: the logged command, or `None` to reject. The window is `[window_low, current_tick]`,
    /// the single tick `current_tick` on a fork instance.
    // @spec NC-ZOO-IN-002, NC-ZOO-IN-004, NC-ZOO-IN-005, NC-ZOO-IN-006, NC-ZOO-IN-007, NC-ZOO-RB-001, NC-ZOO-SIM-015, NC-ZOO-SIM-033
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
        let (z, vz) = (p.pos_z_um, p.vel_z_mm_s);
        let c = Logged { kind, domain: rec.domain_id, target: p.target_entity, player: p.player_id, target_tick: tt, x, y, z, vx, vy, vz, amount: p.amount, et: p.entity_type, anim: p.anim_state };
        let es = self.entities();
        let subject = es[c.domain as usize];
        let vel_ok = [vx, vy, vz].iter().all(|v| v.unsigned_abs() as i64 <= VEL_LIMIT);
        let pairs_zero = rec.primary_value == 0 && rec.secondary_value == 0 && z == 0 && vz == 0;
        let tail_zero = c.amount == 0 && c.et == 0 && c.anim == 0;
        let ok = match kind {
            SPAWN => {
                !alive(&subject)
                    && c.target == c.domain
                    && valid_type(c.et)
                    && c.anim <= 3
                    && (c.et != PREDATOR || c.anim <= 1)
                    && c.amount > 0
                    && (-W..=W).contains(&(x as i64))
                    && (-W..=W).contains(&(y as i64))
                    && (0..=Z_MAX).contains(&(z as i64))
                    && vel_ok
                    && is_static(c.et) == (c.domain < STATIC_SLOTS)
                    && (!is_static(c.et) || (vx == 0 && vy == 0 && vz == 0))
            }
            _ => {
                let common = alive(&subject) && subject.owner_player_id == c.player;
                common
                    && match kind {
                        SET_VELOCITY => c.target == c.domain && rec.primary_value == 0 && z == 0 && tail_zero && vel_ok && !is_static(subject.entity_type),
                        DAMAGE => pairs_zero && c.et == 0 && c.anim == 0 && c.amount > 0 && alive(&es[c.target as usize]),
                        DESPAWN => c.target == c.domain && pairs_zero && tail_zero,
                        ABILITY => {
                            pairs_zero
                                && tail_zero
                                && alive(&es[c.target as usize])
                                && (subject.last_ability_tick == 0 || tt >= subject.last_ability_tick as u64 + ABILITY_COOLDOWN)
                        }
                        _ => c.target == c.domain && pairs_zero && c.et == 0 && c.anim == 0 && (-3142..=3142).contains(&c.amount) && !is_static(subject.entity_type),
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
        debug_assert!(!self.fork, "a fork instance takes commands for current_tick only");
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
    /// `max(current_tick - 63, last_barrier_tick)`; on a fork instance the single tick `current_tick`.
    // @spec NC-ZOO-SIM-033, NC-ZOO-IN-004
    pub fn window_low(&self) -> u64 {
        if self.fork {
            return self.current_tick;
        }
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
    /// True for a fork instance (`Sim::new_fork`).
    pub fn is_fork(&self) -> bool {
        self.fork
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
    /// Ring snapshot of `tick`, or `None` outside `[window_low, current_tick]` and for every tick on a fork instance.
    // @spec NC-ZOO-RB-002, NC-ZOO-ABI-005, NC-ZOO-SIM-033
    pub fn ring_slot(&self, tick: u64) -> Option<&[u8]> {
        if self.fork || tick < self.window_low() || tick > self.current_tick {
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
    /// The alive boid nearest to `(x, y, z)` (three-dimensional), lowest slot on a tie.
    // @spec NC-ZOO-ABI-005
    pub fn entity_near(&self, x: i32, y: i32, z: i32) -> Option<u32> {
        let mut best: Option<(i64, u32)> = None;
        for (k, e) in self.entities().iter().enumerate() {
            if !alive(e) || e.entity_type != BOID {
                continue;
            }
            let d2 = dist2(&pos3(e), &[x as i64, y as i64, z as i64]);
            if best.is_none_or(|(b, _)| d2 < b) {
                best = Some((d2, k as u32));
            }
        }
        best.map(|(_, k)| k)
    }
    /// The position fields of slot `slot` in micrometres, whether or not it is `ALIVE` (a dead slot keeps its position), and whether it
    /// is `ALIVE`; zeros and `false` for `slot >= slot_count`. The module's `nz_entity_pos` writes the three `i32`s.
    // @spec NC-ZOO-SIM-035
    pub fn entity_pos(&self, slot: u32) -> ([i32; 3], bool) {
        match self.entities().get(slot as usize) {
            Some(e) => ([e.pos_x_um, e.pos_y_um, e.pos_z_um], alive(e)),
            None => ([0; 3], false),
        }
    }
    /// The number of slots that are alive boids in this table and either are not alive boids in `other` (a table of `slot_count * 64`
    /// bytes, taken as is) or differ from it in some position component by more than `threshold_um` (a negative threshold counts every
    /// alive boid of this table); `u32::MAX` when `other` has another length. The module's `nz_diff_count`.
    // @spec NC-ZOO-SIM-035
    pub fn diff_count(&self, other: &[u8], threshold_um: i32) -> u32 {
        if other.len() != self.slot_count as usize * 64 {
            return u32::MAX;
        }
        let beyond = |a: i32, b: i32| (a as i64 - b as i64).abs() > threshold_um as i64;
        self.entities()
            .iter()
            .zip(other.chunks_exact(64))
            .filter(|(mine, theirs)| {
                if !alive(mine) || mine.entity_type != BOID {
                    return false;
                }
                let o: EntityState = bytemuck::pod_read_unaligned(theirs);
                !alive(&o) || o.entity_type != BOID || beyond(mine.pos_x_um, o.pos_x_um) || beyond(mine.pos_y_um, o.pos_y_um) || beyond(mine.pos_z_um, o.pos_z_um)
            })
            .count() as u32
    }
    /// The alive boids' `[n, c_x, c_y, c_z, r]` (micrometres): the count, the centroid `Σp / n`
    /// per axis (truncating) and `isqrt(Σ|p − centroid|² / n)` with the sum of squares in 128-bit
    /// arithmetic; all zero when `n = 0`. Over the boids of species `species` when `species <= 3`
    /// and over all alive boids otherwise; never a bug, a predator or a tree. The module's
    /// `nz_flock_stats` writes these five `i32`s.
    // @spec NC-ZOO-ABI-005, NC-ZOO-ABI-001
    pub fn flock_stats(&self, species: u32) -> [i32; 5] {
        let boids = || self.entities().iter().filter(|e| alive(e) && e.entity_type == BOID && (species > 3 || (e.anim_state & 3) as u32 == species));
        let n = boids().count() as i128;
        if n == 0 {
            return [0; 5];
        }
        let mut sum = [0i128; 3];
        for e in boids() {
            let p = pos3(e);
            (0..3).for_each(|a| sum[a] += p[a] as i128);
        }
        let c = sum.map(|s| s / n);
        let sq: i128 = boids().map(|e| (0..3).map(|a| (pos3(e)[a] as i128 - c[a]).pow(2)).sum::<i128>()).sum();
        let r = isqrt_u128((sq / n) as u128);
        [n as i32, c[0] as i32, c[1] as i32, c[2] as i32, r as i32]
    }
    /// The hill function `ground(x, y)` in micrometers.
    // @spec NC-ZOO-ABI-005
    pub fn ground_z(x: i32, y: i32) -> i32 {
        ground(x as i64, y as i64) as i32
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
    // @spec NC-ZOO-SP-004, NC-ZOO-SIM-032
    pub fn restore(&mut self, image: &[u8]) -> Result<(), RestoreError> {
        // A fork instance has no committed image and no ring to restore: `nz_restore` returns 2 whatever the bytes are.
        if self.fork {
            return Err(RestoreError::Config);
        }
        let h = validate_bytes(image).map_err(|_| RestoreError::Invalid)?;
        if h.slot_count != self.slot_count as u64 || h.profile_id != profile::ENTITY {
            return Err(RestoreError::Config);
        }
        if h.barrier_timestamp_ns % TICK_NS != 0 {
            return Err(RestoreError::Timestamp);
        }
        let slots = &image[PAGE..PAGE + self.slot_count as usize * 64];
        if !slots.chunks_exact(64).enumerate().all(|(k, b)| slot_in_bounds(k, b)) {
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
        if self.fork || header.slot_count != self.slot_count as u64 || header.profile_id != profile::ENTITY {
            return Err(RestoreError::Config);
        }
        if header.barrier_timestamp_ns % TICK_NS != 0 {
            return Err(RestoreError::Timestamp);
        }
        if !self.table().chunks_exact(64).enumerate().all(|(k, b)| slot_in_bounds(k, b)) {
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

    /// Loads a verbatim table and a tick into a fork instance (`zoo-design.md` §5 "Forks"). Refused with the instance unchanged:
    /// `Err(Config)` for a live instance or a table that is not `slot_count * 64` bytes, then `Err(SlotBounds)` when a slot violates the
    /// field bounds of `NC-ZOO-SIM-014`. Otherwise the table is copied in; `current_tick` and `last_barrier_tick` become `tick`;
    /// the epoch, `ingress_index`, `dlq_count`, `last_dlq_reason` and `audio_dropped` become `0`; the input log's buckets, the DLQ ring
    /// (with a fresh `dlq_digest`) and the audio ring are emptied and the stopped state is cleared. It allocates nothing and may be
    /// repeated on the same instance after any records, an `END_OF_STREAM` included.
    // @spec NC-ZOO-SIM-032, NC-ZOO-SIM-014, NC-ZOO-SIM-013
    pub fn load_fork(&mut self, bytes: &[u8], tick: u64) -> Result<(), RestoreError> {
        if !self.fork || bytes.len() != self.slot_count as usize * 64 {
            return Err(RestoreError::Config);
        }
        if !bytes.chunks_exact(64).enumerate().all(|(k, b)| slot_in_bounds(k, b)) {
            return Err(RestoreError::SlotBounds);
        }
        self.table.load(bytes);
        self.reset_state(tick, 0, 0, 0);
        Ok(())
    }

    /// The bookkeeping common to a restore and a fork load once the table holds its slots: the clock (the barrier tick is `tick`), the
    /// stream counters, an empty DLQ ring with a fresh digest, an empty input log and audio ring, and the stopped state cleared.
    fn reset_state(&mut self, tick: u64, ingress_index: u64, epoch: u64, dlq_count: u64) {
        self.current_tick = tick;
        self.last_barrier_tick = tick;
        self.ingress_index = ingress_index;
        self.epoch = epoch;
        self.dlq_count = dlq_count;
        self.last_dlq_reason = 0;
        self.dlq_head = 0;
        self.dlq_len = 0;
        self.dlq_hasher = Sha256::new();
        self.buckets.iter_mut().for_each(|b| b.clear());
        self.audio.clear();
        self.stopped = false;
    }

    /// The bookkeeping of `zoo-design.md` §7.2 once the table holds the barrier's slots.
    fn reset_to(&mut self, h: &SavepointHeader) {
        self.reset_state(h.barrier_timestamp_ns / TICK_NS, h.ingress_record_offset, h.epoch_id, h.dlq_record_offset);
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
