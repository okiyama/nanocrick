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
    assert_eq!(W, 16_777_216);
    assert_eq!((CELL, R_SEP, R_FLEE, R_HUNT), (1 << 20, 1 << 18, 3 << 20, 6 << 20));
    assert_eq!((R_CATCH, R_BEACON, R_PULSE, MARGIN), (1 << 17, 8 << 20, 4 << 20, 1 << 21));
    assert_eq!((V_MIN, V_MAX, VP_MIN, VP_MAX), (800, 3000, 1200, 3600));
    assert_eq!((VEL_LIMIT, DV_MAX, WANDER), (7200, 600, 150));
    assert_eq!((K_COH, K_SEP, K_FLEE, K_HUNT, K_BEACON, K_WALL, K_PULSE, K_ALI), (6, 256, 64, 24, 2, 32, 96, 128));
    assert_eq!(ABILITY_COOLDOWN, 20);
    assert_eq!((RING_LEN, MAX_COMMANDS_PER_TICK, DLQ_RING_LEN, AUDIO_RING_LEN, MAX_SLOT_COUNT), (64, 256, 256, 1024, 65_536));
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
    // Profile 2 field offsets (NCSTATE.cpy SS-ENTITY) through the bindings' layout listing.
    let rows: Vec<_> = nc_abi::layout_listing().iter().filter(|r| r.0 == "NC-STATE-SLOT" && r.1.starts_with("SSE-")).collect();
    let off = |f: &str| rows.iter().find(|r| r.1 == f).unwrap_or_else(|| panic!("{f} missing")).2;
    assert_eq!((off("SSE-POS-X-UM"), off("SSE-POS-Y-UM"), off("SSE-VEL-X-MM-S"), off("SSE-VEL-Y-MM-S")), (0, 4, 8, 12));
    assert_eq!((off("SSE-ROTATION-MRAD"), off("SSE-HEALTH"), off("SSE-ENTITY-TYPE"), off("SSE-ANIM-STATE")), (16, 20, 24, 26));
    assert_eq!((off("SSE-STATE-FLAGS"), off("SSE-OWNER-PLAYER-ID"), off("SSE-LAST-ABILITY-TICK")), (28, 32, 36));
    // A spawned entity lands in those bytes.
    let mut w = World::new(16);
    w.spawn(3, BOID, (12_345, -6_789), (1_000, -250), 3);
    let e = entity_at(w.sim.table(), 3);
    assert_eq!((e.pos_x_um, e.pos_y_um, e.vel_x_mm_s, e.vel_y_mm_s, e.health, e.entity_type), (12_345, -6_789, 1_000, -250, 3, BOID));
    assert_eq!(e.state_flags & ALIVE, ALIVE);
}

// @spec NC-ZOO-ABI-009, NC-LIB-ABI-015
#[test]
fn the_encoder_seals_records_with_a_crc_and_simulation_time() {
    let mut enc = Encoder::new();
    let c = enc.command(SET_VELOCITY, 4, 4, 1, 37, 0, 0, 100, -100, 0, 0, 0);
    assert_eq!(c.layout_id, layout::ECS_COMMAND);
    assert_eq!(c.status_flag, status::NORMAL);
    assert_eq!(c.record_flags & NC_RECFLAG_CRC_PRESENT, NC_RECFLAG_CRC_PRESENT);
    assert_eq!(c.record_crc32, record_crc32(&c));
    assert_eq!(c.timestamp_ns, 37 * TICK_NS);
    let p: EcsCommandPayload = bytemuck::pod_read_unaligned(&c.payload);
    assert_eq!((p.target_tick, p.player_id, p.target_entity, p.amount), (37, 1, 4, 0));
    let t = enc.control(status::TICK, 9, 9 * TICK_NS);
    assert_eq!((t.status_flag, t.sequence_id, t.timestamp_ns), (status::TICK, 9, 9 * TICK_NS));
    assert_eq!(t.record_crc32, record_crc32(&t));
    assert!(t.record_flags & NC_RECFLAG_CRC_PRESENT != 0);
    let x = enc.poison();
    assert_eq!(x.status_flag, status::POISON);
    assert_eq!(x.record_crc32, record_crc32(&x));
}
