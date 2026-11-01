//! Record encoder: layout 3 commands and control records with CRC (`zoo-design.md` §4.1).
use crate::consts::TICK_NS;
use nc_abi::{bytemuck, layout, record_crc32, status, EcsCommandPayload, WireRecord, NC_RECFLAG_CRC_PRESENT};

/// Builds ingress records from plain integers. Commands and poison records carry a running
/// `sequence_id` so that otherwise equal records stay distinguishable in a log.
pub struct Encoder {
    next_seq: u64,
}

impl Default for Encoder {
    fn default() -> Self {
        Self::new()
    }
}

fn pack(a: i32, b: i32) -> u64 {
    (a as u32 as u64) | ((b as u32 as u64) << 32)
}

fn seal(mut r: WireRecord) -> WireRecord {
    r.record_flags |= NC_RECFLAG_CRC_PRESENT;
    r.record_crc32 = record_crc32(&r);
    r
}

impl Encoder {
    pub fn new() -> Encoder {
        Encoder { next_seq: 0 }
    }

    fn seq(&mut self) -> u64 {
        self.next_seq += 1;
        self.next_seq
    }

    /// A `NORMAL` layout 3 command; `timestamp_ns = target_tick * TICK_NS`; CRC present.
    #[allow(clippy::too_many_arguments)]
    // @spec NC-ZOO-ABI-009
    pub fn command(
        &mut self, kind: u16, domain: u32, target: u32, player: u32, target_tick: u64, x: i32, y: i32, z: i32, vx: i32, vy: i32, vz: i32,
        amount: i32, entity_type: u16, anim: u16,
    ) -> WireRecord {
        let _ = (z, vz); // stub: Phase 6 writes them to WRE-POS-Z-UM and WRE-VEL-Z-MM-S
        let mut r: WireRecord = bytemuck::Zeroable::zeroed();
        r.sequence_id = self.seq();
        r.timestamp_ns = target_tick.wrapping_mul(TICK_NS);
        r.domain_id = domain;
        r.category_code = kind;
        r.status_flag = status::NORMAL;
        r.layout_id = layout::ECS_COMMAND;
        r.primary_value = pack(x, y) as i64;
        r.secondary_value = pack(vx, vy);
        let p = EcsCommandPayload { target_tick, player_id: player, target_entity: target, amount, entity_type, anim_state: anim, pos_z_um: 0, vel_z_mm_s: 0, _reserved: [0; 32] };
        r.payload = bytemuck::cast(p);
        seal(r)
    }

    /// A control record (`TICK`, `CHECKPOINT`, `END_OF_STREAM`) with the given fields; CRC present.
    pub fn control(&mut self, status_flag: u8, sequence_id: u64, timestamp_ns: u64) -> WireRecord {
        let mut r: WireRecord = bytemuck::Zeroable::zeroed();
        r.sequence_id = sequence_id;
        r.timestamp_ns = timestamp_ns;
        r.status_flag = status_flag;
        seal(r)
    }

    /// A record with `status_flag = POISON`; CRC present.
    pub fn poison(&mut self) -> WireRecord {
        let mut r: WireRecord = bytemuck::Zeroable::zeroed();
        r.sequence_id = self.seq();
        r.status_flag = status::POISON;
        r.layout_id = layout::ECS_COMMAND;
        seal(r)
    }
}
