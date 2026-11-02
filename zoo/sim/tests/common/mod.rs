#![allow(dead_code)]
//! Shared helpers: every ingress record is built through `Encoder`.
use nc_abi::{bytemuck, record_crc32, status, AudioEvent, EntityState, WireRecord, NC_RECFLAG_CRC_PRESENT};
use nc_datagen::SplitMix64;
use nc_zoo::consts::*;
use nc_zoo::encode::Encoder;
use nc_zoo::sim::{Ingest, Sim};
use sha2::{Digest, Sha256};
use std::path::PathBuf;

pub mod refsim;

/// First mobile slot: slots `0..B` are the static region (trees).
pub const B: u32 = STATIC_SLOTS;
/// A point `(x, y, z)` in micrometers.
pub type V3 = (i32, i32, i32);
/// The calm point: over the summit axis (inside `R_HOME`, so no home term), at `Z_CRUISE` (no
/// cruise term for a starling or a hunter), well above the hill and far from every wall. A boid
/// here at tick 0 is steered only by wander, the breeze `(0, 20, 0)` (gust level 512), its speed
/// control, its lift term and the term under test.
pub const P0: V3 = (0, 0, 11 << 20);
/// A point on flat ground at the edge of the park's airspace (`ground = 0`, home term 0), where
/// the ground term is measured from `z = 0`.
pub const FLAT: (i32, i32) = (8 << 20, 0);
pub fn off(p: V3, d: V3) -> V3 {
    (p.0 + d.0, p.1 + d.1, p.2 + d.2)
}
use std::sync::atomic::{AtomicU32, Ordering};

/// A command with every payload field spelled out; `rec` encodes it.
#[derive(Clone, Copy, Debug)]
pub struct Cmd {
    pub kind: u16,
    pub domain: u32,
    pub target: u32,
    pub player: u32,
    pub tick: u64,
    pub x: i32,
    pub y: i32,
    pub z: i32,
    pub vx: i32,
    pub vy: i32,
    pub vz: i32,
    pub amount: i32,
    pub et: u16,
    pub anim: u16,
}

impl Cmd {
    pub fn raw(kind: u16, domain: u32) -> Cmd {
        Cmd { kind, domain, target: domain, player: 1, tick: 0, x: 0, y: 0, z: 0, vx: 0, vy: 0, vz: 0, amount: 0, et: 0, anim: 0 }
    }
    pub fn spawn(slot: u32, et: u16, pos: V3, vel: V3, health: i32) -> Cmd {
        Cmd { x: pos.0, y: pos.1, z: pos.2, vx: vel.0, vy: vel.1, vz: vel.2, amount: health, et, ..Cmd::raw(SPAWN, slot) }
    }
    pub fn set_vel(slot: u32, vel: V3) -> Cmd {
        Cmd { vx: vel.0, vy: vel.1, vz: vel.2, ..Cmd::raw(SET_VELOCITY, slot) }
    }
    pub fn damage(slot: u32, target: u32, amount: i32) -> Cmd {
        Cmd { target, amount, ..Cmd::raw(DAMAGE, slot) }
    }
    pub fn despawn(slot: u32) -> Cmd {
        Cmd::raw(DESPAWN, slot)
    }
    pub fn ability(slot: u32, target: u32) -> Cmd {
        Cmd { target, ..Cmd::raw(ABILITY, slot) }
    }
    pub fn set_rot(slot: u32, mrad: i32) -> Cmd {
        Cmd { amount: mrad, ..Cmd::raw(SET_ROTATION, slot) }
    }
    pub fn at(mut self, tick: u64) -> Cmd {
        self.tick = tick;
        self
    }
    /// The same command with `anim_state` (the species of a boid, bug or tree; 0 hunter, 1 harrier).
    pub fn anim(mut self, anim: u16) -> Cmd {
        self.anim = anim;
        self
    }
    pub fn by(mut self, player: u32) -> Cmd {
        self.player = player;
        self
    }
    pub fn rec(&self, enc: &mut Encoder) -> WireRecord {
        enc.command(self.kind, self.domain, self.target, self.player, self.tick, self.x, self.y, self.z, self.vx, self.vy, self.vz, self.amount, self.et, self.anim)
    }
}

pub fn tick_rec(enc: &mut Encoder, t: u64) -> WireRecord {
    enc.control(status::TICK, t, t * TICK_NS)
}
pub fn cp_rec(enc: &mut Encoder, epoch: u64, at_tick: u64) -> WireRecord {
    enc.control(status::CHECKPOINT, epoch, at_tick * TICK_NS)
}
pub fn eos_rec(enc: &mut Encoder) -> WireRecord {
    enc.control(status::END_OF_STREAM, 0, 0)
}

/// `r` with its CRC recomputed (after a test edited a field).
pub fn crc_fix(mut r: WireRecord) -> WireRecord {
    r.record_flags |= NC_RECFLAG_CRC_PRESENT;
    r.record_crc32 = record_crc32(&r);
    r
}

/// Edits the 64 payload bytes of `r` and fixes the CRC.
pub fn with_payload_byte(mut r: WireRecord, i: usize, v: u8) -> WireRecord {
    r.payload[i] = v;
    crc_fix(r)
}

pub fn sha(bytes: &[u8]) -> [u8; 32] {
    Sha256::digest(bytes).into()
}
pub fn hex(bytes: &[u8]) -> String {
    bytes.iter().map(|b| format!("{b:02x}")).collect()
}
pub fn rec_bytes(r: &WireRecord) -> &[u8] {
    bytemuck::bytes_of(r)
}
pub fn records_bytes(recs: &[WireRecord]) -> Vec<u8> {
    recs.iter().flat_map(|r| bytemuck::bytes_of(r).iter().copied()).collect()
}
pub fn read_records(path: &std::path::Path) -> Vec<WireRecord> {
    let bytes = std::fs::read(path).unwrap_or_default();
    assert_eq!(bytes.len() % 128, 0, "{} is not whole records", path.display());
    bytes.chunks(128).map(bytemuck::pod_read_unaligned).collect()
}

pub fn entity_at(table: &[u8], k: usize) -> EntityState {
    bytemuck::pod_read_unaligned(&table[k * 64..k * 64 + 64])
}

pub fn is_alive(e: &EntityState) -> bool {
    e.state_flags & ALIVE != 0
}

pub fn speed(e: &EntityState) -> f64 {
    ((e.vel_x_mm_s as f64).powi(2) + (e.vel_y_mm_s as f64).powi(2) + (e.vel_z_mm_s as f64).powi(2)).sqrt()
}

/// A simulation and the encoder that feeds it.
pub struct World {
    pub sim: Sim,
    pub enc: Encoder,
}

impl World {
    pub fn new(slot_count: u32) -> World {
        World { sim: Sim::new(slot_count).expect("slot_count in range"), enc: Encoder::new() }
    }
    pub fn rec(&mut self, c: Cmd) -> WireRecord {
        c.rec(&mut self.enc)
    }
    /// Ingests a command exactly as given.
    pub fn send(&mut self, c: Cmd) -> Ingest {
        let r = self.rec(c);
        self.sim.ingest(&r)
    }
    /// Ingests a command at the current tick and asserts it was applied.
    pub fn put(&mut self, c: Cmd) {
        let c = c.at(self.sim.current_tick());
        assert_eq!(self.send(c), Ingest::Applied, "{c:?}");
    }
    pub fn spawn(&mut self, slot: u32, et: u16, pos: V3, vel: V3, health: i32) {
        self.put(Cmd::spawn(slot, et, pos, vel, health));
    }
    /// A `SPAWN` of species (`anim_state`) `anim`.
    pub fn spawn_a(&mut self, slot: u32, et: u16, anim: u16, pos: V3, vel: V3, health: i32) {
        self.put(Cmd::spawn(slot, et, pos, vel, health).anim(anim));
    }
    pub fn tick(&mut self) {
        let t = self.sim.current_tick();
        let r = tick_rec(&mut self.enc, t);
        assert_eq!(self.sim.ingest(&r), Ingest::Tick);
        assert_eq!(self.sim.current_tick(), t + 1);
    }
    pub fn ticks(&mut self, n: u64) {
        for _ in 0..n {
            self.tick();
        }
    }
    /// A CHECKPOINT for the next epoch at the current tick.
    pub fn checkpoint(&mut self) -> u64 {
        let epoch = self.sim.epoch() + 1;
        let r = cp_rec(&mut self.enc, epoch, self.sim.current_tick());
        assert_eq!(self.sim.ingest(&r), Ingest::Barrier);
        assert_eq!(self.sim.epoch(), epoch);
        epoch
    }
    pub fn ent(&self, k: u32) -> EntityState {
        entity_at(self.sim.table(), k as usize)
    }
    /// Drains the whole audio ring.
    pub fn audio(&mut self) -> Vec<AudioEvent> {
        let mut out = Vec::new();
        let mut buf = [bytemuck::Zeroable::zeroed(); 128];
        loop {
            let n = self.sim.drain_audio(&mut buf);
            out.extend_from_slice(&buf[..n]);
            if n < buf.len() {
                return out;
            }
        }
    }
    /// Ingests `r` and asserts it is dead-lettered by the command gate (reason 11, op 0) with the
    /// table, clock and epoch untouched and `dlq_count` incremented.
    pub fn assert_gate_rejects(&mut self, r: &WireRecord, what: &str) {
        self.assert_dead_lettered(r, 11, 0, what);
    }
    pub fn assert_dead_lettered(&mut self, r: &WireRecord, reason: u16, op_index: u8, what: &str) {
        let table = self.sim.table().to_vec();
        let (tick, epoch, dlq) = (self.sim.current_tick(), self.sim.epoch(), self.sim.dlq_count());
        assert_eq!(self.sim.ingest(r), Ingest::DeadLettered { reason, op_index }, "{what}");
        assert!(self.sim.table() == &table[..], "{what}: table changed");
        assert_eq!(self.sim.current_tick(), tick, "{what}: clock changed");
        assert_eq!(self.sim.epoch(), epoch, "{what}: epoch changed");
        assert_eq!(self.sim.dlq_count(), dlq + 1, "{what}: dlq_count");
        assert_eq!(self.sim.last_dlq_reason(), reason, "{what}: last reason");
    }
}

fn pick(rng: &mut SplitMix64, range: i64) -> i32 {
    (rng.next() % (2 * range as u64 + 1)) as i64 as i32 - range as i32
}

/// A deterministic flock in a ±`area` µm square above the hill: `trees` trees at canopy height
/// in static slots `0..trees`, then `boids` boids at slots `B..`, then `preds` predators, all
/// spawned at tick 0 by player 1. Mobiles fly near `Z_CRUISE`.
pub fn genesis(enc: &mut Encoder, seed: u64, boids: u32, preds: u32, trees: u32, area: i64) -> Vec<WireRecord> {
    let mut rng = SplitMix64::new(seed);
    let mut out = Vec::new();
    for slot in 0..trees {
        let (x, y) = (pick(&mut rng, area), pick(&mut rng, area));
        let z = refsim::r_ground(x as i64, y as i64) as i32 + T_TRUNK as i32 + R_CANOPY as i32;
        out.push(Cmd::spawn(slot, TREE, (x, y, z), (0, 0, 0), 1).rec(enc));
    }
    for k in 0..boids + preds {
        let (et, health) = if k < boids { (BOID, 3) } else { (PREDATOR, 1) };
        let pos = (pick(&mut rng, area), pick(&mut rng, area), Z_CRUISE as i32 + pick(&mut rng, 1 << 20));
        let vel = (pick(&mut rng, 1500), pick(&mut rng, 1500), pick(&mut rng, 500));
        out.push(Cmd::spawn(B + k, et, pos, vel, health).rec(enc));
    }
    out
}

/// Genesis, then `ticks` ticks with a CHECKPOINT immediately before each tick `t > 0` that is a
/// multiple of `cp_every` (0 = none), a few scripted commands, and no END_OF_STREAM.
pub fn flock_stream(seed: u64, boids: u32, preds: u32, trees: u32, ticks: u64, cp_every: u64) -> Vec<WireRecord> {
    let mut enc = Encoder::new();
    let mut out = genesis(&mut enc, seed, boids, preds, trees, 4 << 20);
    for t in 0..ticks {
        if cp_every > 0 && t > 0 && t % cp_every == 0 {
            out.push(cp_rec(&mut enc, t / cp_every, t));
        }
        if t == 5 {
            out.push(Cmd::set_vel(B + 3, (1000, -1000, 200)).at(t).rec(&mut enc));
        }
        if t == 25 {
            out.push(Cmd::ability(B + 1, B + 1).at(t).rec(&mut enc));
        }
        out.push(tick_rec(&mut enc, t));
    }
    out
}

/// Asserts the field bounds of NC-ZOO-SIM-014 on every slot of `table`: positions, altitude,
/// velocities, types, `anim_state`, flags, reserved bytes, the health of alive slots and the
/// static region (a tree only below `STATIC_SLOTS`, with zero velocity; a mobile type only from
/// `STATIC_SLOTS` on, except in the all-zero construction default of a dead slot).
pub fn assert_field_bounds(table: &[u8], what: &str) {
    for k in 0..table.len() / 64 {
        let e = entity_at(table, k);
        assert!((-W..=W).contains(&(e.pos_x_um as i64)) && (-W..=W).contains(&(e.pos_y_um as i64)), "{what}: slot {k} pos {e:?}");
        assert!((0..=Z_MAX).contains(&(e.pos_z_um as i64)), "{what}: slot {k} altitude {e:?}");
        assert!(
            [e.vel_x_mm_s, e.vel_y_mm_s, e.vel_z_mm_s].iter().all(|v| v.abs() <= VEL_LIMIT as i32),
            "{what}: slot {k} vel {e:?}"
        );
        assert!([BOID, PREDATOR, BUG, TREE].contains(&e.entity_type), "{what}: slot {k} type");
        assert!(e.anim_state <= 3 && (e.entity_type != PREDATOR || e.anim_state <= 1), "{what}: slot {k} anim_state {}", e.anim_state);
        assert_eq!(e.state_flags & !(ALIVE | HIT_FLASH), 0, "{what}: slot {k} flags {:#x}", e.state_flags);
        if e.state_flags & ALIVE != 0 {
            assert!(e.health > 0, "{what}: slot {k} alive with health {}", e.health);
        }
        if e.entity_type == TREE {
            assert!(k < STATIC_SLOTS as usize, "{what}: tree at slot {k}");
            assert_eq!((e.vel_x_mm_s, e.vel_y_mm_s, e.vel_z_mm_s), (0, 0, 0), "{what}: tree {k} moves");
        } else if table[k * 64..(k + 1) * 64].iter().any(|&b| b != 0) {
            assert!(k >= STATIC_SLOTS as usize, "{what}: mobile entity of type {} at static slot {k}", e.entity_type);
        }
        assert!(table[k * 64 + 48..k * 64 + 64].iter().all(|&b| b == 0), "{what}: slot {k} reserved bytes 48..63");
    }
}

fn arr(t: (i64, i64, i64)) -> [i64; 3] {
    [t.0, t.1, t.2]
}
fn tup(a: [i64; 3]) -> (i64, i64, i64) {
    (a[0], a[1], a[2])
}

/// The smooth wander of a bird or predator at `(t, slot)`: `A = 40`, `KNOT = 32`, as the design
/// spells it (`refsim::r_wander`).
pub fn wnd(t: u64, i: u32) -> (i64, i64, i64) {
    tup(refsim::r_wander(t, i, WANDER, KNOT))
}
/// The wander of a bug: `A = 80`, `KNOT = 16`.
pub fn wnd_bug(t: u64, i: u32) -> (i64, i64, i64) {
    tup(refsim::r_wander(t, i, WANDER_BUG, KNOT_BUG))
}

/// What a steering step makes of `v`: `v + clamp(sum, -lim, lim)`, then the speed clamp.
/// `strict` asserts that no component of `sum` is beyond the clamp, so a test that pins a term
/// sees that term exactly instead of a saturated value.
fn steer(v: V3, sum: [i64; 3], lim: i64, vmin: i64, vmax: i64, strict: bool) -> (i64, i64, i64) {
    if strict {
        assert!(sum.iter().all(|c| c.abs() <= lim), "the summed delta {sum:?} reaches the clamp {lim}: the test cannot see the term it pins");
    }
    let d = sum.map(|c| c.clamp(-lim, lim));
    tup(refsim::r_clamp_speed([v.0 as i64 + d[0], v.1 as i64 + d[1], v.2 as i64 + d[2]], vmin, vmax))
}
fn plus(a: [i64; 3], b: [i64; 3]) -> [i64; 3] {
    [a[0] + b[0], a[1] + b[1], a[2] + b[2]]
}
fn p3(p: V3) -> [i64; 3] {
    [p.0 as i64, p.1 as i64, p.2 as i64]
}

/// The velocity after steering by `dv` (the sum of every term except wander) at tick `t` for the
/// entity in `slot`: add wander, clamp each component to ±`DV_MAX` (asserting the clamp is not
/// reached), add to `v`, speed clamp. `dv` must already hold the breeze, home, speed-control and
/// lift terms where they apply.
pub fn expect_v(v: V3, dv: (i64, i64, i64), t: u64, slot: u32, vmin: i64, vmax: i64) -> (i64, i64, i64) {
    steer(v, plus(arr(dv), arr(wnd(t, slot))), DV_MAX, vmin, vmax, true)
}
/// As `expect_v`, but the sum may saturate the clamp (the tests of the clamp itself).
pub fn expect_v_clamped(v: V3, dv: (i64, i64, i64), t: u64, slot: u32, vmin: i64, vmax: i64) -> (i64, i64, i64) {
    steer(v, plus(arr(dv), arr(wnd(t, slot))), DV_MAX, vmin, vmax, false)
}
/// The ambient terms of a boid of species `s`: breeze, home, speed control and lift.
fn boid_ambient(p: V3, v: V3, t: u64, s: usize) -> [i64; 3] {
    let (pp, vv) = (p3(p), p3(v));
    let (b, h, sc) = (refsim::r_breeze(t, pp), refsim::r_home(pp, R_HOME), refsim::r_speed(vv, V_CRUISE_S[s]));
    [b[0] + h[0] + sc[0], b[1] + h[1] + sc[1], b[2] + h[2] + sc[2] + refsim::r_lift(vv, V_CRUISE_S[s])]
}
/// A boid of species `s` at `p` with velocity `v`: `dv` holds the terms under test; the breeze,
/// the home term, the speed control and the lift (oracles of `refsim`, pinned by hand in
/// `rules.rs`) are added here.
pub fn expect_boid_v_s(p: V3, v: V3, dv: (i64, i64, i64), t: u64, slot: u32, s: usize) -> (i64, i64, i64) {
    expect_v(v, tup(plus(arr(dv), boid_ambient(p, v, t, s))), t, slot, V_MIN, V_MAX)
}
pub fn expect_boid_v(p: V3, v: V3, dv: (i64, i64, i64), t: u64, slot: u32) -> (i64, i64, i64) {
    expect_boid_v_s(p, v, dv, t, slot, 0)
}
/// As `expect_boid_v`, but the sum may saturate the clamp.
pub fn expect_boid_v_clamped(p: V3, v: V3, dv: (i64, i64, i64), t: u64, slot: u32) -> (i64, i64, i64) {
    expect_v_clamped(v, tup(plus(arr(dv), boid_ambient(p, v, t, 0))), t, slot, V_MIN, V_MAX)
}
/// A hunter at `p`: only the home term is added (no breeze, no speed control, no lift).
pub fn expect_pred_v(p: V3, v: V3, dv: (i64, i64, i64), t: u64, slot: u32) -> (i64, i64, i64) {
    let h = refsim::r_home(p3(p), R_HOME);
    expect_v(v, (dv.0 + h[0], dv.1 + h[1], dv.2 + h[2]), t, slot, VP_MIN, VP_MAX)
}
/// As `expect_pred_v`, but the sum may saturate the clamp.
pub fn expect_pred_v_clamped(p: V3, v: V3, dv: (i64, i64, i64), t: u64, slot: u32) -> (i64, i64, i64) {
    let h = refsim::r_home(p3(p), R_HOME);
    expect_v_clamped(v, (dv.0 + h[0], dv.1 + h[1], dv.2 + h[2]), t, slot, VP_MIN, VP_MAX)
}
/// A bug of species `s` at `p` with velocity `v`: `dv` holds the terms under test; half the
/// breeze, the home term (`R_HOME_BUG`) and the speed control toward `V_BUG_S[s]` are added.
pub fn expect_bug_v(p: V3, v: V3, dv: (i64, i64, i64), t: u64, slot: u32, s: usize) -> (i64, i64, i64) {
    let (pp, vv) = (p3(p), p3(v));
    let (b, h, sc) = (refsim::r_breeze(t, pp), refsim::r_home(pp, R_HOME_BUG), refsim::r_speed(vv, V_BUG_S[s]));
    let sum = [dv.0 + b[0] / 2 + h[0] + sc[0], dv.1 + b[1] / 2 + h[1] + sc[1], dv.2 + b[2] / 2 + h[2] + sc[2]];
    steer(v, plus(sum, arr(wnd_bug(t, slot))), DV_MAX_BUG, VB_MIN, VB_MAX, true)
}
/// A bug whose whole summed delta except wander is given as literals (`dv`): the bug wander is
/// added, the sum clamped at 120, then the speed clamp.
pub fn expect_bug_lit(v: V3, dv: (i64, i64, i64), t: u64, slot: u32) -> (i64, i64, i64) {
    steer(v, plus(arr(dv), arr(wnd_bug(t, slot))), DV_MAX_BUG, VB_MIN, VB_MAX, true)
}
/// A harrier at `p`: `dv` holds the terms under test (the hunt term while it hunts); the oracle adds
/// the home term while the hawk schedule says it hunts and the rim term otherwise.
pub fn expect_harrier_v(p: V3, v: V3, dv: (i64, i64, i64), t: u64, slot: u32) -> (i64, i64, i64) {
    let h = if refsim::r_hunting(t) { refsim::r_home(p3(p), R_HOME) } else { refsim::r_rim(p3(p)) };
    expect_v(v, (dv.0 + h[0], dv.1 + h[1], dv.2 + h[2]), t, slot, VP_MIN, VP_MAX)
}
pub fn vel_of(e: &EntityState) -> (i64, i64, i64) {
    (e.vel_x_mm_s as i64, e.vel_y_mm_s as i64, e.vel_z_mm_s as i64)
}
pub fn pos_of(e: &EntityState) -> (i64, i64, i64) {
    (e.pos_x_um as i64, e.pos_y_um as i64, e.pos_z_um as i64)
}

pub fn tmpdir(name: &str) -> PathBuf {
    static N: AtomicU32 = AtomicU32::new(0);
    static ROOT: std::sync::OnceLock<PathBuf> = std::sync::OnceLock::new();
    let root = ROOT
        .get_or_init(|| {
            let exe = std::env::current_exe().ok().and_then(|p| p.file_stem().map(|s| s.to_string_lossy().into_owned())).unwrap_or_default();
            let root = std::path::Path::new(env!("CARGO_TARGET_TMPDIR")).join(format!("nc-zoo-{exe}"));
            let _ = std::fs::remove_dir_all(&root);
            std::fs::create_dir_all(&root).unwrap();
            root
        })
        .clone();
    let d = root.join(format!("{}-{name}", N.fetch_add(1, Ordering::Relaxed)));
    let _ = std::fs::remove_dir_all(&d);
    std::fs::create_dir_all(&d).unwrap();
    d
}
