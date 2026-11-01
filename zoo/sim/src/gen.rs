//! Scenario and genesis generator (`zoo-design.md` §9).
use crate::consts::*;
use crate::encode::Encoder;
use crate::rules::isqrt;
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

/// Boids start with this speed, mm/s.
const GENESIS_SPEED: i64 = 1500;
/// Player of every generated command.
const PLAYER: u32 = 1;

fn spawn(enc: &mut Encoder, tick: u64, slot: u32, et: u16, pos: (i32, i32), vel: (i32, i32), health: i32) -> WireRecord {
    enc.command(SPAWN, slot, slot, PLAYER, tick, pos.0, pos.1, 0, vel.0, vel.1, 0, health, et, 0)
}

/// A command for `domain` at `tick` with no position or velocity.
fn simple(enc: &mut Encoder, kind: u16, domain: u32, target: u32, tick: u64, vel: (i32, i32), amount: i32) -> WireRecord {
    enc.command(kind, domain, target, PLAYER, tick, 0, 0, 0, vel.0, vel.1, 0, amount, 0, 0)
}

/// The deterministic ingress stream of `s`: the genesis (`s.boids` boid `SPAWN`s, SplitMix64
/// positions in the inner 80 % of the world, speed 1,500 mm/s, health 3) in batches of
/// `MAX_COMMANDS_PER_TICK`, batch `k` targeting tick `k` and followed by `TICK k`; then, from tick
/// `G = ceil(boids / 256)`, the scripted commands; a `CHECKPOINT` for epoch `k` immediately before
/// `TICK k * checkpoint_every` (`k >= 1`, below `ticks`); and a final `END_OF_STREAM`. With
/// `genesis_only` the stream stops after `TICK G - 1` and has no `END_OF_STREAM`.
// @spec NC-ZOO-CONF-001
pub fn generate(s: &Scenario) -> Vec<WireRecord> {
    let mut enc = Encoder::new();
    let mut rng = SplitMix64::new(s.seed);
    let boids = s.boids.min(s.slot_count);
    let batch = MAX_COMMANDS_PER_TICK as u32;
    let g = boids.div_ceil(batch) as u64;
    let end = if s.genesis_only { g } else { s.ticks.max(g) };
    let mut out = Vec::with_capacity(boids as usize + 2 * end as usize + 16);
    let range = W * 8 / 10;
    let span = s.ticks.saturating_sub(g);
    let at = |num: u64, den: u64| g + span * num / den;
    let predator = s.boids; // the slot after the boids
    let have_predator = predator < s.slot_count;
    let (t_spawn, t_pulse, t_late, t_poison, t_bad_ctl, t_outside, t_despawn, t_respawn) =
        (at(1, 8), at(3, 10), at(3, 8), at(1, 2), at(21, 40), at(11, 20), at(13, 20), at(3, 4));
    let k = s.checkpoint_every;
    for tick in 0..end {
        if tick < g {
            for slot in tick as u32 * batch..((tick as u32 + 1) * batch).min(boids) {
                let mut pick = || (rng.next() % (2 * range as u64 + 1)) as i64 - range;
                let (x, y) = (pick() as i32, pick() as i32);
                // A direction from two 31-bit integers, scaled to the genesis speed with integer math.
                let mut dir = || (rng.next() >> 33) as i64 - (1 << 30);
                let (a, b) = (dir(), dir());
                let m = isqrt(a * a + b * b).max(1);
                let vel = ((a * GENESIS_SPEED / m) as i32, (b * GENESIS_SPEED / m) as i32);
                out.push(spawn(&mut enc, tick, slot, BOID, (x, y), vel, 3));
            }
        } else if tick < s.ticks {
            if have_predator && tick == t_spawn {
                out.push(spawn(&mut enc, tick, predator, PREDATOR, (-W as i32 / 2, 0), (1200, 0), 1));
            }
            if boids > 0 && tick == t_pulse {
                out.push(simple(&mut enc, ABILITY, 0, 0, tick, (0, 0), 0));
            }
            if tick == t_late {
                // Late commands target a tick inside the window, five ticks back at most.
                let last_barrier = if k > 0 && tick > 0 { (tick - 1) / k * k } else { 0 };
                let target = tick.saturating_sub(5).max(last_barrier);
                if boids > 1 {
                    out.push(simple(&mut enc, SET_VELOCITY, 1, 1, target, (-1000, 1000), 0));
                }
                if have_predator {
                    out.push(simple(&mut enc, SET_ROTATION, predator, predator, target, (0, 0), 1000));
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
                out.push(simple(&mut enc, SET_VELOCITY, 2, 2, tick + 5, (500, 500), 0));
            }
            if have_predator && tick == t_despawn {
                out.push(simple(&mut enc, DESPAWN, predator, predator, tick, (0, 0), 0));
            }
            if have_predator && tick == t_respawn {
                out.push(spawn(&mut enc, tick, predator, PREDATOR, (W as i32 / 2, W as i32 / 4), (0, -1200), 1));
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
