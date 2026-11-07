//! The `ants.command` operator and the command and control records (ants-design §5.1, §5.2).
use crate::consts::RunConsts;
use crate::slots::{pack_cas, state, AntSlot, WorldSlot, LAYOUT_ANT_COMMAND, PROFILE_ANT};
use nanocrick::abi::{status, NC_ABI_VERSION};
use nanocrick::prelude::*;
use nanocrick::Algebra;

/// `category_code` of `SPAWN`.
pub const CMD_SPAWN: u16 = 1;
/// `category_code` of `SET_RULES`.
pub const CMD_SET_RULES: u16 = 2;

/// The command operator: holds the run constants, reads only the record and its own slot.
pub struct AntsCommand {
    consts: RunConsts,
}

impl AntsCommand {
    /// The operator for a run's constants.
    pub fn new(consts: RunConsts) -> AntsCommand {
        AntsCommand { consts }
    }
}

impl Operator for AntsCommand {
    fn info(&self) -> OpInfo {
        OpInfo {
            name: "ants.command",
            abi_version: NC_ABI_VERSION,
            layout_id: LAYOUT_ANT_COMMAND,
            profile_id: PROFILE_ANT,
            owned_slot_bytes: u64::MAX,
            owned_scratch_bytes: 0,
            algebra: Algebra::default(),
        }
    }
    /// One command per record; every check reads only the record and the run constants, and a
    /// malformed command is `REJECT`ed before any write.
    // @spec NC-ZOO-ANTS-SIM-003, NC-ZOO-ANTS-SIM-004, NC-ZOO-ANTS-SIM-005
    fn apply(&mut self, _ctx: &OpCtx, rec: &mut WireRecord, slot: SlotRef<'_>) -> Verdict {
        let (a, b, c, d) = abcd(rec);
        match rec.category_code {
            CMD_SET_RULES => {
                if rec.domain_id != 0 || rec.payload[32..].iter().any(|&x| x != 0) {
                    return REJECT;
                }
                let u = |v: i32, lo: u32, hi: u32| (v >= 0 && (lo..=hi).contains(&(v as u32))).then_some(v as u32);
                let p = |k: usize| rec.payload_u32(4 * k);
                let within = |v: u32, lo: u32, hi: u32| (lo..=hi).contains(&v);
                let (Some(sense), Some(dt), Some(max), Some(jit)) = (u(a, 1, 1 << 20), u(b, 1, 1000), u(c, 0, 1 << 20), u(d, 0, 1 << 20)) else {
                    return REJECT;
                };
                let ranges: [(u32, u32); 8] = [(0, 1 << 20), (0, 1 << 20), (1, 1 << 20), (0, 1 << 20), (0, 1 << 30), (0, 1 << 30), (0, 1 << 20), (0, 32_767)];
                if (0..8).any(|k| !within(p(k), ranges[k].0, ranges[k].1)) {
                    return REJECT;
                }
                let w = WorldSlot {
                    version: 1,
                    sense_radius_mm: sense,
                    dt_ms: dt,
                    max_speed_mm_s: max,
                    jitter_mm_s: jit,
                    bite_damage: p(0),
                    bite_radius_mm: p(1),
                    rage_div: p(2),
                    rage_max: p(3),
                    forage_radius_mm: p(4),
                    nest_radius_mm: p(5),
                    pheromone_ticks: p(6),
                    swarm_speed_mm_s: p(7),
                    _reserved: [0; 3],
                };
                slot.store(&w);
                DROP
            }
            CMD_SPAWN => {
                let home = (rec.payload_i32(0), rec.payload_i32(4));
                if rec.domain_id == 0 || rec.payload[8..].iter().any(|&x| x != 0) || !(c == 0 || c == 1) || !self.consts.inside(a, b) || !self.consts.inside(home.0, home.1) {
                    return REJECT;
                }
                let st = (slot.get_u32(16) >> 2) & 0x3F;
                if st == state::EMPTY || st == state::DEAD {
                    let ant = AntSlot {
                        pos_x_mm: a,
                        pos_y_mm: b,
                        colony_and_state: pack_cas(c as u32, state::IDLE, 0),
                        health: self.consts.spawn_health,
                        rng_state: d as u32,
                        home_x_mm: home.0,
                        home_y_mm: home.1,
                        ..AntSlot::default()
                    };
                    slot.store(&ant);
                }
                DROP
            }
            _ => REJECT,
        }
    }
}

/// `(a, b)` of `primary_value` and `(c, d)` of `secondary_value`, each little-endian `i32`.
pub fn abcd(rec: &WireRecord) -> (i32, i32, i32, i32) {
    let p = rec.primary_value as u64;
    let s = rec.secondary_value;
    (p as u32 as i32, (p >> 32) as u32 as i32, s as u32 as i32, (s >> 32) as u32 as i32)
}

fn pack(lo: i32, hi: i32) -> u64 {
    u64::from(lo as u32) | u64::from(hi as u32) << 32
}

fn command(domain_id: u32, category: u16, a: i32, b: i32, c: i32, d: i32) -> WireRecord {
    let mut r = <WireRecord as nanocrick::abi::bytemuck::Zeroable>::zeroed();
    r.status_flag = status::NORMAL;
    r.layout_id = LAYOUT_ANT_COMMAND;
    r.domain_id = domain_id;
    r.category_code = category;
    r.primary_value = pack(a, b) as i64;
    r.secondary_value = pack(c, d);
    r
}

/// A `SET_RULES` record carrying `w`'s rule parameters (`sequence_id` 0; the source sets it).
pub fn set_rules_record(w: &WorldSlot) -> WireRecord {
    let mut r = command(0, CMD_SET_RULES, w.sense_radius_mm as i32, w.dt_ms as i32, w.max_speed_mm_s as i32, w.jitter_mm_s as i32);
    let rest = [w.bite_damage, w.bite_radius_mm, w.rage_div, w.rage_max, w.forage_radius_mm, w.nest_radius_mm, w.pheromone_ticks, w.swarm_speed_mm_s];
    for (k, v) in rest.iter().enumerate() {
        r.set_payload_u32(4 * k, *v);
    }
    r
}

/// A `SPAWN` record (`sequence_id` 0; the source sets it).
pub fn spawn_record(slot: u32, x: i32, y: i32, colony: u32, seed: u32, home: (i32, i32)) -> WireRecord {
    let mut r = command(slot, CMD_SPAWN, x, y, colony as i32, seed as i32);
    r.set_payload_i32(0, home.0);
    r.set_payload_i32(4, home.1);
    r
}

/// TICK `t` with `timestamp_ns = t × tick_ns`.
pub fn tick_record(t: u64, tick_ns: u64) -> WireRecord {
    let mut r = <WireRecord as nanocrick::abi::bytemuck::Zeroable>::zeroed();
    r.status_flag = status::TICK;
    r.sequence_id = t;
    r.timestamp_ns = t.wrapping_mul(tick_ns);
    r
}

/// CHECKPOINT `epoch` with `timestamp_ns`.
pub fn checkpoint_record(epoch: u64, timestamp_ns: u64) -> WireRecord {
    let mut r = <WireRecord as nanocrick::abi::bytemuck::Zeroable>::zeroed();
    r.status_flag = status::CHECKPOINT;
    r.sequence_id = epoch;
    r.timestamp_ns = timestamp_ns;
    r
}
