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
    pub ticks: u64,
    pub checkpoint_every: u64,
    pub genesis_only: bool,
}

/// The golden scenario of `zoo/sim/fixtures/z1.json`.
pub const Z1: Scenario = Scenario { seed: 0x4E43_5A4F_4F31, slot_count: 4096, boids: 2048, ticks: 400, checkpoint_every: 40, genesis_only: false };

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

/// The deterministic ingress stream of `s`: the genesis (`N_TREES` tree `SPAWN`s into slots
/// `0 ..`, then `s.boids` boid `SPAWN`s into slots `STATIC_SLOTS ..`, SplitMix64 positions in the
/// inner 80 % of the world, horizontal speed 1,500 mm/s, health 3) in batches of
/// `MAX_COMMANDS_PER_TICK`, batch `k` targeting tick `k` and followed by `TICK k`; then, from tick
/// `G = ceil((N_TREES + boids) / 256)`, the scripted commands; a `CHECKPOINT` for epoch `k`
/// immediately before `TICK k * checkpoint_every` (`k >= 1`, below `ticks`); and a final
/// `END_OF_STREAM`. With `genesis_only` the stream stops after `TICK G - 1` and has no
/// `END_OF_STREAM`.
// @spec NC-ZOO-CONF-001
pub fn generate(s: &Scenario) -> Vec<WireRecord> {
    let mut enc = Encoder::new();
    let mut rng = SplitMix64::new(s.seed);
    let n_trees = N_TREES.min(s.slot_count);
    let boids = s.boids.min(s.slot_count.saturating_sub(STATIC_SLOTS));
    let batch = MAX_COMMANDS_PER_TICK as u32;
    let g = (n_trees + boids).div_ceil(batch) as u64;
    let end = if s.genesis_only { g } else { s.ticks.max(g) };
    let mut out = Vec::with_capacity((n_trees + boids) as usize + 2 * end as usize + 16);
    let range = W * 8 / 10;
    let span = s.ticks.saturating_sub(g);
    let at = |num: u64, den: u64| g + span * num / den;
    // Scripted events act on mobile slots (>= STATIC_SLOTS); the predator takes the slot after the boids.
    let (first, second, third) = (STATIC_SLOTS, STATIC_SLOTS + 1, STATIC_SLOTS + 2);
    let predator = STATIC_SLOTS + boids;
    let have_predator = predator < s.slot_count;
    let beacon = n_trees; // the first free slot of the static region
    let have_beacon = beacon < STATIC_SLOTS && beacon < s.slot_count;
    let (t_spawn, t_pulse, t_late, t_poison, t_bad_ctl, t_outside, t_despawn, t_respawn, t_beacon) =
        (at(1, 8), at(3, 10), at(3, 8), at(1, 2), at(21, 40), at(11, 20), at(13, 20), at(3, 4), at(1, 4));
    let k = s.checkpoint_every;
    let trees = place_trees(&mut rng, n_trees);
    let mut next_slot = 0u32;
    for tick in 0..end {
        if tick < g {
            let upto = ((tick as u32 + 1) * batch).min(n_trees + boids);
            while next_slot < upto {
                let rec = if next_slot < n_trees {
                    let (x, y, species) = trees[next_slot as usize];
                    let z = ground(x, y) + T_TRUNK + R_CANOPY;
                    spawn(&mut enc, tick, next_slot, TREE, species, (x as i32, y as i32, z as i32), (0, 0, 0), 1)
                } else {
                    let slot = STATIC_SLOTS + (next_slot - n_trees);
                    let (x, y) = (uniform(&mut rng, range) as i32, uniform(&mut rng, range) as i32);
                    let z = Z_CRUISE + uniform(&mut rng, 2 << 20);
                    let k = rng.next() % 256;
                    let vel = (GENESIS_SPEED * SIN[((k + 64) % 256) as usize] as i64 / 1024, GENESIS_SPEED * SIN[k as usize] as i64 / 1024);
                    spawn(&mut enc, tick, slot, BOID, 0, (x, y, z as i32), (vel.0 as i32, vel.1 as i32, 0), 3)
                };
                out.push(rec);
                next_slot += 1;
            }
        } else if tick < s.ticks {
            if have_predator && tick == t_spawn {
                out.push(spawn(&mut enc, tick, predator, PREDATOR, 0, (-W as i32 / 2, 0, Z_CRUISE as i32), (1200, 0, 0), 1));
            }
            if have_beacon && tick == t_beacon {
                let (x, y) = (5 << 20, -(4 << 20));
                out.push(spawn(&mut enc, tick, beacon, BEACON, 0, (x, y, ground(x as i64, y as i64) as i32), (0, 0, 0), 1));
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
                if have_predator {
                    out.push(simple(&mut enc, SET_ROTATION, predator, predator, target, (0, 0, 0), 1000));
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
            if have_predator && tick == t_despawn {
                out.push(simple(&mut enc, DESPAWN, predator, predator, tick, (0, 0, 0), 0));
            }
            if have_predator && tick == t_respawn {
                out.push(spawn(&mut enc, tick, predator, PREDATOR, 0, (W as i32 / 2, W as i32 / 4, Z_CRUISE as i32), (0, -1200, 0), 1));
            }
        }
        if k > 0 && tick > 0 && tick % k == 0 && tick < s.ticks {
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
