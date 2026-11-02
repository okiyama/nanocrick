//! Pins for the constants, the construction state, the frozen layouts and the encoder
//! (NC-ZOO-SIM-016, NC-ZOO-SIM-017, NC-ZOO-ABI-008, NC-ZOO-ABI-009, NC-LIB-ABI-015).
mod common;
use common::*;
use nc_abi::{bytemuck, layout, record_crc32, status, AudioEvent, EcsCommandPayload, EntityState, WireRecord, NC_RECFLAG_CRC_PRESENT};
use nc_zoo::consts::*;
use nc_zoo::encode::Encoder;
use nc_zoo::sim::Sim;

// @spec NC-ZOO-SIM-016
#[test]
fn the_rule_constants_are_the_design_values() {
    assert_eq!((TICK_MS, TICK_NS), (50, 50_000_000));
    assert_eq!((W, Z_MAX), (16_777_216, 16_777_216));
    assert_eq!((CELL, R_SEP, R_SEP_BUG, R_FLEE, R_HUNT), (1 << 20, 1 << 18, 1 << 17, 3 << 20, 6 << 20));
    assert_eq!((R_CATCH, R_HOME, R_HOME_BUG, R_RING, R_PULSE, MARGIN), (1 << 17, 8 << 20, 1 << 23, 12 << 20, 4 << 20, 1 << 21));
    assert_eq!((R_CANOPY, T_TRUNK, R_TREE, R_TRUNK_AVOID), (1 << 21, 1 << 21, 3 << 20, 1 << 20));
    assert_eq!((Z_MARGIN, Z_MARGIN_BUG, Z_BUG, Z_CRUISE, Z_AIR), (2 << 20, 1 << 19, 3 << 19, 11 << 20, 8 << 20));
    assert_eq!(Z_CRUISE_S, [11 << 20, 13 << 20, 8 << 20, 12 << 20]);
    assert_eq!(Z_CRUISE, Z_CRUISE_S[0], "the predators' altitude");
    assert_eq!((H_HILL, R_HILL), (1 << 22, 1 << 23));
    assert_eq!((K_NBR, K_PREY, STATIC_SLOTS, N_TREES), (24, 64, 64, 28));
    assert_eq!((V_MIN, V_MAX, VP_MIN, VP_MAX, VB_MIN, VB_MAX), (800, 3000, 1200, 3600, 150, 1500));
    assert_eq!(V_CRUISE_S, [1600, 2300, 1100, 1300]);
    assert_eq!(V_CRUISE, V_CRUISE_S[0]);
    assert_eq!(V_BUG_S, [500, 900, 350, 700]);
    assert_eq!((VEL_LIMIT, DV_MAX, DV_MAX_BUG, WANDER, WANDER_BUG, KNOT, KNOT_BUG), (7200, 150, 120, 40, 80, 32, 16));
    assert_eq!((K_FLEE, K_HUNT, K_WALL, K_PULSE), (64, 24, 32, 96));
    assert_eq!((K_TREE, K_GROUND, K_CRUISE, K_HOME, K_SPEED), (320, 96, 1, 8, 24));
    assert_eq!((K_COH_BUG, K_SEP_BUG, K_BUG_CRUISE, G_LIFT, V_TAN), (2, 64, 4, 48, 30));
    assert_eq!((B_XY, B_Z), (40, 20));
    assert_eq!((P_COH, P_SEP, P_ALI), (2999, 4201, 5399));
    assert_eq!((P_BX, P_BY, P_BZ, P_GUST), (1201, 1601, 2003, 9001));
    assert_eq!((P_HAWK, HUNT_LEVEL), (6007, 768));
    assert_eq!(ABILITY_COOLDOWN, 20);
    assert_eq!((RING_LEN, MAX_COMMANDS_PER_TICK, DLQ_RING_LEN, AUDIO_RING_LEN, MAX_SLOT_COUNT), (64, 256, 256, 1024, 65_536));
    assert_eq!((BOID, PREDATOR, BUG, TREE), (0, 1, 2, 3));
    // The mood ranges as the rules compute them at the ends of the schedule.
    use nc_zoo::rules::{k_ali, k_coh, k_sep};
    assert_eq!((k_coh(0), k_coh(1500)), (3, 12));
    assert_eq!((k_sep(0), k_sep(2101)), (40, 128));
    assert_eq!((k_ali(0), k_ali(2700)), (32, 128));
}

// @spec NC-ZOO-ABI-005, NC-ZOO-VIEW-006
#[test]
fn consts_json_lists_every_single_valued_constant_and_the_three_species_tables() {
    let json = consts_json();
    assert!(json.starts_with('{') && json.ends_with('}') && !json.contains(",}") && !json.contains(",]"), "{json}");
    // Every single-valued constant of the section 3.4 table plus the tick length, by name.
    let single = [
        "TICK_MS", "TICK_NS", "W", "Z_MAX", "STATIC_SLOTS", "N_TREES", "MAX_COMMANDS_PER_TICK", "CELL", "K_NBR", "K_PREY", "R_SEP", "R_SEP_BUG", "R_FLEE", "R_HUNT", "R_CATCH", "R_PULSE",
        "R_CANOPY", "T_TRUNK", "R_TREE", "R_TRUNK_AVOID", "MARGIN", "Z_MARGIN", "Z_MARGIN_BUG", "Z_CRUISE", "Z_BUG", "Z_AIR", "R_HOME", "R_HOME_BUG", "R_RING", "H_HILL", "R_HILL", "V_MIN",
        "V_MAX", "V_CRUISE", "VP_MIN", "VP_MAX", "VB_MIN", "VB_MAX", "VEL_LIMIT", "DV_MAX", "DV_MAX_BUG", "K_SPEED", "G_LIFT", "K_FLEE", "K_HUNT", "K_WALL", "K_PULSE", "K_TREE", "K_GROUND",
        "K_CRUISE", "K_HOME", "K_COH_BUG", "K_SEP_BUG", "K_BUG_CRUISE", "V_TAN", "B_XY", "B_Z", "WANDER", "WANDER_BUG", "KNOT", "KNOT_BUG", "ABILITY_COOLDOWN", "P_COH", "P_SEP", "P_ALI",
        "P_BX", "P_BY", "P_BZ", "P_GUST", "P_HAWK", "HUNT_LEVEL",
    ];
    for name in single {
        assert!(json.contains(&format!("\"{name}\":")), "{name} missing from consts_json: {json}");
    }
    assert!(json.contains("\"R_HOME\":8388608") && json.contains("\"P_ALI\":5399") && json.contains("\"V_CRUISE\":1600") && json.contains("\"DV_MAX\":150"), "{json}");
    assert!(json.contains("\"R_RING\":12582912") && json.contains("\"HUNT_LEVEL\":768") && json.contains("\"P_GUST\":9001") && json.contains("\"G_LIFT\":48") && json.contains("\"K_SPEED\":24"), "{json}");
    // The per-species tables are arrays; the mood gains are functions and are not listed.
    assert!(json.contains("\"V_CRUISE_S\":[1600,2300,1100,1300]"), "{json}");
    assert!(json.contains("\"Z_CRUISE_S\":[11534336,13631488,8388608,12582912]"), "{json}");
    assert!(json.contains("\"V_BUG_S\":[500,900,350,700]"), "{json}");
    for name in ["K_COH", "K_SEP", "K_ALI"] {
        assert!(!json.contains(&format!("\"{name}\":")), "{name} is a mood function, not a constant");
    }
    // Constants that no longer exist.
    for name in ["R_BEACON", "K_BEACON", "K_ATTRACT", "P_AX", "P_AY", "P_AZ", "A_X", "A_Y", "A_Z"] {
        assert!(!json.contains(&format!("\"{name}\"")), "{name} must be gone from consts_json");
    }
    // No name appears twice.
    let names: Vec<&str> = json.split('"').skip(1).step_by(2).collect();
    let mut sorted = names.clone();
    sorted.sort_unstable();
    sorted.dedup();
    assert_eq!(sorted.len(), names.len(), "duplicate names in {json}");
}

// @spec NC-ZOO-SIM-017
#[test]
fn a_fresh_simulation_starts_at_tick_zero_with_an_empty_table_and_ring_slot_zero() {
    let s = Sim::new(256).unwrap();
    assert_eq!((s.current_tick(), s.last_barrier_tick(), s.epoch(), s.ingress_index()), (0, 0, 0, 0));
    assert!(s.table().iter().all(|&b| b == 0));
    assert!(s.committed_image().is_none());
    assert_eq!(s.ring_slot(0).unwrap(), s.table());
    assert_eq!(s.window_low(), 0);
}

// @spec NC-ZOO-ABI-008, NC-LIB-ABI-015
#[test]
fn the_frozen_layouts_are_the_copybook_layouts() {
    assert_eq!(std::mem::size_of::<WireRecord>(), 128);
    assert_eq!(std::mem::size_of::<EntityState>(), 64);
    assert_eq!(std::mem::size_of::<EcsCommandPayload>(), 64);
    assert_eq!(std::mem::size_of::<AudioEvent>(), 32);
    assert_eq!(layout::ECS_COMMAND, 3);
    assert_eq!(nc_abi::profile::ENTITY, 2);
    assert_eq!((status::NORMAL, status::TICK, status::CHECKPOINT, status::END_OF_STREAM), (0x01, 0xFC, 0xFF, 0xFE));
    assert_eq!((SPAWN, SET_VELOCITY, DAMAGE, DESPAWN, ABILITY, SET_ROTATION), (1, 2, 3, 4, 5, 6));
    // Field offsets (NCSTATE.cpy SS-ENTITY, NCWIRE.cpy WR-PAYLOAD-ECS, NCAUDIO.cpy) through the
    // bindings' layout listing: (record, field) -> (offset, size).
    let row = |rec: &str, f: &str| {
        let r = nc_abi::layout_listing().iter().find(|r| r.0 == rec && r.1 == f).unwrap_or_else(|| panic!("{rec} {f} missing from the layout listing"));
        (r.2, r.3)
    };
    let slot = |f: &str| row("NC-STATE-SLOT", f);
    assert_eq!((slot("SSE-POS-X-UM").0, slot("SSE-POS-Y-UM").0, slot("SSE-VEL-X-MM-S").0, slot("SSE-VEL-Y-MM-S").0), (0, 4, 8, 12));
    assert_eq!((slot("SSE-ROTATION-MRAD").0, slot("SSE-HEALTH").0, slot("SSE-ENTITY-TYPE").0, slot("SSE-ANIM-STATE").0), (16, 20, 24, 26));
    assert_eq!((slot("SSE-STATE-FLAGS").0, slot("SSE-OWNER-PLAYER-ID").0, slot("SSE-LAST-ABILITY-TICK").0), (28, 32, 36));
    assert_eq!((slot("SSE-POS-Z-UM"), slot("SSE-VEL-Z-MM-S")), ((40, 4), (44, 4)));
    assert_eq!((row("NC-WIRE-RECORD", "WRE-POS-Z-UM"), row("NC-WIRE-RECORD", "WRE-VEL-Z-MM-S")), ((64 + 24, 4), (64 + 28, 4)));
    assert_eq!(row("NC-WIRE-RECORD", "WRE-ANIM-STATE"), (64 + 22, 2));
    assert_eq!(row("NC-AUDIO-EVENT", "AE-POS-Z-MM"), (28, 4));
    assert_eq!(row("NC-AUDIO-EVENT", "AE-SOURCE-ENTITY-ID"), (24, 4));
    // The Rust bindings sit at the same offsets.
    use std::mem::offset_of;
    assert_eq!((offset_of!(EntityState, pos_z_um), offset_of!(EntityState, vel_z_mm_s), offset_of!(EntityState, _reserved)), (40, 44, 48));
    assert_eq!((offset_of!(EcsCommandPayload, pos_z_um), offset_of!(EcsCommandPayload, vel_z_mm_s), offset_of!(EcsCommandPayload, _reserved)), (24, 28, 32));
    assert_eq!(offset_of!(AudioEvent, pos_z_mm), 28);
    // A spawned entity lands in those bytes.
    let mut w = World::new(128);
    w.spawn(B + 3, BOID, (12_345, -6_789, 4_321_000), (1_000, -250, -77), 3);
    let e = entity_at(w.sim.table(), B as usize + 3);
    assert_eq!((e.pos_x_um, e.pos_y_um, e.pos_z_um, e.vel_x_mm_s, e.vel_y_mm_s, e.vel_z_mm_s), (12_345, -6_789, 4_321_000, 1_000, -250, -77));
    assert_eq!((e.health, e.entity_type), (3, BOID));
    assert_eq!(e.state_flags & ALIVE, ALIVE);
    let bytes = &w.sim.table()[(B as usize + 3) * 64..(B as usize + 4) * 64];
    assert_eq!(&bytes[40..44], &4_321_000i32.to_le_bytes());
    assert_eq!(&bytes[44..48], &(-77i32).to_le_bytes());
}

// @spec NC-ZOO-ABI-009, NC-LIB-ABI-015
#[test]
fn the_encoder_seals_records_with_a_crc_and_simulation_time() {
    let mut enc = Encoder::new();
    let c = enc.command(SET_VELOCITY, B + 4, B + 4, 1, 37, 0, 0, 0, 100, -100, -250, 0, 0, 0);
    assert_eq!(c.layout_id, layout::ECS_COMMAND);
    assert_eq!(c.status_flag, status::NORMAL);
    assert_eq!(c.record_flags & NC_RECFLAG_CRC_PRESENT, NC_RECFLAG_CRC_PRESENT);
    assert_eq!(c.record_crc32, record_crc32(&c));
    assert_eq!(c.timestamp_ns, 37 * TICK_NS);
    let p: EcsCommandPayload = bytemuck::pod_read_unaligned(&c.payload);
    assert_eq!((p.target_tick, p.player_id, p.target_entity, p.amount), (37, 1, B + 4, 0));
    assert_eq!((p.pos_z_um, p.vel_z_mm_s), (0, -250), "vz is carried at WRE-VEL-Z-MM-S");
    assert!(p._reserved.iter().all(|&b| b == 0));
    assert_eq!(&rec_bytes(&c)[64 + 28..64 + 32], &(-250i32).to_le_bytes());
    // A SPAWN carries z and vz at payload offsets 24 and 28, x/y in the primary pair, vx/vy in the secondary pair.
    let s = enc.command(SPAWN, B, B, 7, 5, -11, 22, 7_000_123, 33, -44, 1_500, 9, TREE, 2);
    let p: EcsCommandPayload = bytemuck::pod_read_unaligned(&s.payload);
    assert_eq!((p.pos_z_um, p.vel_z_mm_s, p.amount, p.entity_type, p.anim_state), (7_000_123, 1_500, 9, TREE, 2));
    let b = rec_bytes(&s);
    assert_eq!(&b[64 + 24..64 + 28], &7_000_123i32.to_le_bytes());
    assert_eq!(&b[64 + 28..64 + 32], &1_500i32.to_le_bytes());
    assert_eq!((s.primary_value as u64 & 0xFFFF_FFFF) as u32 as i32, -11);
    assert_eq!((s.primary_value >> 32) as i32, 22);
    assert_eq!(s.secondary_value & 0xFFFF_FFFF, 33);
    assert_eq!((s.secondary_value >> 32) as u32 as i32, -44);
    assert_eq!(s.record_crc32, record_crc32(&s), "the CRC covers the third axis");
    assert!(s.record_flags & NC_RECFLAG_CRC_PRESENT != 0);
    let t = enc.control(status::TICK, 9, 9 * TICK_NS);
    assert_eq!((t.status_flag, t.sequence_id, t.timestamp_ns), (status::TICK, 9, 9 * TICK_NS));
    assert_eq!(t.record_crc32, record_crc32(&t));
    assert!(t.record_flags & NC_RECFLAG_CRC_PRESENT != 0);
    let x = enc.poison();
    assert_eq!(x.status_flag, status::POISON);
    assert_eq!(x.record_crc32, record_crc32(&x));
}
