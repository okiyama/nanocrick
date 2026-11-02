//! Scenario and genesis generator (`zoo-design.md` §9).
use crate::consts::*;
use crate::encode::Encoder;
use crate::rules::{ground, SIN};
use nc_abi::{bytemuck, record_crc32, status, WireRecord, NC_RECFLAG_CRC_PRESENT};
use nc_datagen::SplitMix64;

#[derive(Clone, Copy)]
pub struct Scenario {
    pub seed: u64,
    pub slot_count: u32,
    pub boids: u32,
    pub bugs: u32,
    pub ticks: u64,
    pub checkpoint_every: u64,
    pub genesis_only: bool,
}

impl Scenario {
    /// True when the static region, the boids, the bugs and the harrier fit the slots:
    /// `STATIC_SLOTS + boids + bugs + 1 <= slot_count` (a scenario that does not fit has no stream).
    pub fn fits(&self) -> bool {
        (STATIC_SLOTS as u64 + self.boids as u64 + self.bugs as u64) < self.slot_count as u64
    }
}

/// The golden scenario of `zoo/sim/fixtures/z1.json`.
pub const Z1: Scenario = Scenario { seed: 0x4E43_5A4F_4F31, slot_count: 4096, boids: 2048, bugs: 256, ticks: 400, checkpoint_every: 40, genesis_only: false };

/// Boids start with this horizontal speed, mm/s.
const GENESIS_SPEED: i64 = 1500;
/// Player of every generated command.
const PLAYER: u32 = 1;

type V3 = (i32, i32, i32);

#[allow(clippy::too_many_arguments)]
fn spawn(enc: &mut Encoder, tick: u64, slot: u32, et: u16, anim: u16, pos: V3, vel: V3, health: i32) -> WireRecord {
    enc.command(SPAWN, slot, slot, PLAYER, tick, pos.0, pos.1, pos.2, vel.0, vel.1, vel.2, health, et, anim)
}

/// A command for `domain` at `tick` with no position and no payload type fields.
fn simple(enc: &mut Encoder, kind: u16, domain: u32, target: u32, tick: u64, vel: V3, amount: i32) -> WireRecord {
    enc.command(kind, domain, target, PLAYER, tick, 0, 0, 0, vel.0, vel.1, vel.2, amount, 0, 0)
}

/// A uniform integer in `[-range, range]` from one draw.
fn uniform(rng: &mut SplitMix64, range: i64) -> i64 {
    (rng.next() % (2 * range as u64 + 1)) as i64 - range
}

/// One tree candidate coordinate: `next() mod (30 * 2^20 + 1) - 15 * 2^20`.
fn tree_coord(rng: &mut SplitMix64) -> i64 {
    (rng.next() % (30 * (1 << 20) + 1)) as i64 - 15 * (1 << 20)
}

/// The `N_TREES` trees of the genesis: `(x, y, species)` placed one at a time (`zoo-design.md` section 9).
fn place_trees(rng: &mut SplitMix64, count: u32) -> Vec<(i64, i64, u16)> {
    let mut trees: Vec<(i64, i64, u16)> = Vec::with_capacity(count as usize);
    let (r_in, r_out, apart) = (4i64 << 20, 15i64 << 20, 3i64 << 20);
    for _ in 0..count {
        let mut placed = None;
        for _ in 0..64 {
            let (x, y) = (tree_coord(rng), tree_coord(rng));
            let r2 = x * x + y * y;
            if r_in * r_in <= r2 && r2 < r_out * r_out && trees.iter().all(|t| (x - t.0) * (x - t.0) + (y - t.1) * (y - t.1) >= apart * apart) {
                placed = Some((x, y));
                break;
            }
        }
        // The 65th draw is accepted unchecked.
        let (x, y) = placed.unwrap_or_else(|| (tree_coord(rng), tree_coord(rng)));
        trees.push((x, y, (rng.next() % 4) as u16));
    }
    trees
}

/// One bug candidate coordinate: `next() mod (20 * 2^20 + 1) - 10 * 2^20`.
fn bug_coord(rng: &mut SplitMix64) -> i64 {
    (rng.next() % (20 * (1 << 20) + 1)) as i64 - 10 * (1 << 20)
}

/// A bug's `(x, y)`: up to 64 attempts of `x` then `y`, accepted when `x^2 + y^2 <= (10 * 2^20)^2`;
/// the 65th draw is accepted unchecked.
fn place_bug(rng: &mut SplitMix64) -> (i64, i64) {
    let r = 10i64 << 20;
    for _ in 0..64 {
        let (x, y) = (bug_coord(rng), bug_coord(rng));
        if x * x + y * y <= r * r {
            return (x, y);
        }
    }
    (bug_coord(rng), bug_coord(rng))
}

/// The deterministic ingress stream of `s`, empty when the scenario does not fit its slots
/// (`Scenario::fits`): the genesis (`N_TREES` tree `SPAWN`s into slots `0 ..`, then `s.boids` boid
/// `SPAWN`s into slots `STATIC_SLOTS ..` with SplitMix64 positions in the inner 80 % of the world,
/// horizontal speed 1,500 mm/s, health 3 and a species drawn after the velocity, then `s.bugs` bug
/// `SPAWN`s over the garden, then one harrier at the rim) in batches of `MAX_COMMANDS_PER_TICK`,
/// batch `k` targeting tick `k` and followed by `TICK k`; then, from tick
/// `G = ceil((N_TREES + boids + bugs + 1) / 256)`, the scripted commands (hunter spawns into the slot
/// after the harrier, pulses, late commands, a poison record, a malformed control record, a command
/// outside the window, a predator despawn and respawn); a `CHECKPOINT` for epoch `k` immediately
/// before `TICK k * checkpoint_every` (`k >= 1`, below `ticks`); and a final `END_OF_STREAM`. With
/// `genesis_only` the stream stops after `TICK G - 1` and has no `END_OF_STREAM`.
// @spec NC-ZOO-CONF-001
pub fn generate(s: &Scenario) -> Vec<WireRecord> {
    if !s.fits() {
        return Vec::new();
    }
    let mut enc = Encoder::new();
    let mut rng = SplitMix64::new(s.seed);
    let (boids, bugs) = (s.boids, s.bugs);
    let batch = MAX_COMMANDS_PER_TICK as u32;
    let total = N_TREES + boids + bugs + 1;
    let g = total.div_ceil(batch) as u64;
    let end = if s.genesis_only { g } else { s.ticks.max(g) };
    let mut out = Vec::with_capacity(total as usize + 2 * end as usize + 16);
    let range = W * 8 / 10;
    let span = s.ticks.saturating_sub(g);
    let at = |num: u64, den: u64| g + span * num / den;
    // Scripted events act on mobile slots (>= STATIC_SLOTS); the harrier takes the slot after the
    // bugs and the scripted hunter the slot after the harrier.
    let (first, second, third) = (STATIC_SLOTS, STATIC_SLOTS + 1, STATIC_SLOTS + 2);
    let harrier = STATIC_SLOTS + boids + bugs;
    let hunter = harrier + 1;
    let have_hunter = hunter < s.slot_count;
    let (t_spawn, t_pulse, t_late, t_poison, t_bad_ctl, t_outside, t_despawn, t_respawn) =
        (at(1, 8), at(3, 10), at(3, 8), at(1, 2), at(21, 40), at(11, 20), at(13, 20), at(3, 4));
    let k = s.checkpoint_every;
    let trees = place_trees(&mut rng, N_TREES);
    let mut next_slot = 0u32;
    for tick in 0..end {
        if tick < g {
            let upto = ((tick as u32 + 1) * batch).min(total);
            while next_slot < upto {
                let rec = if next_slot < N_TREES {
                    let (x, y, species) = trees[next_slot as usize];
                    let z = ground(x, y) + T_TRUNK + R_CANOPY;
                    spawn(&mut enc, tick, next_slot, TREE, species, (x as i32, y as i32, z as i32), (0, 0, 0), 1)
                } else if next_slot < N_TREES + boids {
                    let slot = STATIC_SLOTS + (next_slot - N_TREES);
                    let (x, y) = (uniform(&mut rng, range) as i32, uniform(&mut rng, range) as i32);
                    let z = Z_CRUISE + uniform(&mut rng, 2 << 20);
                    let k = rng.next() % 256;
                    let vel = (GENESIS_SPEED * SIN[((k + 64) % 256) as usize] as i64 / 1024, GENESIS_SPEED * SIN[k as usize] as i64 / 1024);
                    let w = rng.next() % 16;
                    let species = if w < 8 {
                        0
                    } else if w < 11 {
                        1
                    } else if w < 14 {
                        2
                    } else {
                        3
                    };
                    spawn(&mut enc, tick, slot, BOID, species, (x, y, z as i32), (vel.0 as i32, vel.1 as i32, 0), 3)
                } else if next_slot < N_TREES + boids + bugs {
                    let slot = STATIC_SLOTS + boids + (next_slot - N_TREES - boids);
                    let (x, y) = place_bug(&mut rng);
                    let z = ground(x, y) + (1 << 19) + (rng.next() % (1 << 20)) as i64;
                    let species = (rng.next() % 4) as u16;
                    spawn(&mut enc, tick, slot, BUG, species, (x as i32, y as i32, z as i32), (0, 0, 0), 1)
                } else {
                    spawn(&mut enc, tick, harrier, PREDATOR, 1, (R_RING as i32, 0, Z_CRUISE as i32), (0, VP_MIN as i32, 0), 1)
                };
                out.push(rec);
                next_slot += 1;
            }
        } else if tick < s.ticks {
            if have_hunter && tick == t_spawn {
                out.push(spawn(&mut enc, tick, hunter, PREDATOR, 0, (-W as i32 / 2, 0, Z_CRUISE as i32), (1200, 0, 0), 1));
            }
            if boids > 0 && tick == t_pulse {
                out.push(simple(&mut enc, ABILITY, first, first, tick, (0, 0, 0), 0));
            }
            if tick == t_late {
                // Late commands target a tick inside the window, five ticks back at most.
                let last_barrier = if k > 0 && tick > 0 { (tick - 1) / k * k } else { 0 };
                let target = tick.saturating_sub(5).max(last_barrier);
                if boids > 1 {
                    out.push(simple(&mut enc, SET_VELOCITY, second, second, target, (-1000, 1000, 300), 0));
                }
                if have_hunter {
                    out.push(simple(&mut enc, SET_ROTATION, hunter, hunter, target, (0, 0, 0), 1000));
                }
            }
            if tick == t_poison {
                out.push(enc.poison());
            }
            if tick == t_bad_ctl {
                // An END_OF_STREAM whose zero-list field `domain_id` is not zero: host validation
                // rejects it as MALFORMED_CONTROL (a status the TICK and CHECKPOINT sequences exclude).
                let mut r = enc.control(status::END_OF_STREAM, 0, 0);
                r.domain_id = 5;
                r.record_flags |= NC_RECFLAG_CRC_PRESENT;
                r.record_crc32 = record_crc32(&r);
                out.push(r);
            }
            if boids > 2 && tick == t_outside {
                // target_tick = tick + 5 is after the current tick: outside the window.
                out.push(simple(&mut enc, SET_VELOCITY, third, third, tick + 5, (500, 500, 0), 0));
            }
            if have_hunter && tick == t_despawn {
                out.push(simple(&mut enc, DESPAWN, hunter, hunter, tick, (0, 0, 0), 0));
            }
            if have_hunter && tick == t_respawn {
                out.push(spawn(&mut enc, tick, hunter, PREDATOR, 0, (W as i32 / 2, W as i32 / 4, Z_CRUISE as i32), (0, -1200, 0), 1));
            }
        }
        if !s.genesis_only && k > 0 && tick > 0 && tick % k == 0 && tick < s.ticks {
            out.push(enc.control(status::CHECKPOINT, tick / k, tick * TICK_NS));
        }
        out.push(enc.control(status::TICK, tick, tick * TICK_NS));
    }
    if !s.genesis_only {
        out.push(enc.control(status::END_OF_STREAM, 0, 0));
    }
    out
}

/// The generated stream as bytes (128 per record).
// @spec NC-ZOO-CONF-001
pub fn generate_bytes(s: &Scenario) -> Vec<u8> {
    bytemuck::cast_slice(&generate(s)).to_vec()
}
