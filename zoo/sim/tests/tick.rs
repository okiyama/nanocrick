//! Simulation tick, rules and command application (NC-ZOO-SIM-*, NC-ZOO-IN-008..012).
mod common;
use common::*;
use nc_abi::{bytemuck, AudioEvent};
use nc_zoo::consts::*;
use nc_zoo::rules::{iatan2, wander};
use nc_zoo::sim::{Ingest, Sim};
use std::alloc::{GlobalAlloc, Layout, System};
use std::cell::Cell;

// Per-thread allocation counter: tests run in parallel threads, so a process-wide count would
// mix them.
thread_local! {
    static ALLOCS: Cell<u64> = const { Cell::new(0) };
}
struct Counting;
unsafe impl GlobalAlloc for Counting {
    unsafe fn alloc(&self, l: Layout) -> *mut u8 {
        let _ = ALLOCS.try_with(|c| c.set(c.get() + 1));
        unsafe { System.alloc(l) }
    }
    unsafe fn dealloc(&self, p: *mut u8, l: Layout) {
        unsafe { System.dealloc(p, l) }
    }
    unsafe fn realloc(&self, p: *mut u8, l: Layout, n: usize) -> *mut u8 {
        let _ = ALLOCS.try_with(|c| c.set(c.get() + 1));
        unsafe { System.realloc(p, l, n) }
    }
}
#[global_allocator]
static A: Counting = Counting;
fn allocs() -> u64 {
    ALLOCS.with(|c| c.get())
}

/// One TICK 0 after `setup` at tick 0 on a 64-slot sim.
fn one_tick(setup: impl FnOnce(&mut World)) -> World {
    let mut w = World::new(64);
    setup(&mut w);
    w.tick();
    w
}

fn w0(slot: u32) -> (i32, i32) {
    let (x, y) = wander(0, slot);
    (x as i32, y as i32)
}

// @spec NC-ZOO-SIM-001
#[test]
fn slot_k_is_entity_k_and_the_table_is_slot_count_times_64_bytes() {
    assert!(Sim::new(0).is_none());
    assert!(Sim::new(MAX_SLOT_COUNT + 1).is_none());
    let mut w = World::new(100);
    assert_eq!(w.sim.table().len(), 100 * 64);
    assert_eq!(w.sim.entities().len(), 100);
    assert_eq!(w.sim.state_table().slot_count(), 100);
    assert!(w.sim.table().iter().all(|&b| b == 0), "a fresh table is all zero");
    w.spawn(77, PREDATOR, (123, -456), (10, 20), 9);
    let e = w.sim.entities()[77];
    assert_eq!((e.pos_x_um, e.pos_y_um, e.vel_x_mm_s, e.vel_y_mm_s, e.health, e.entity_type), (123, -456, 10, 20, 9, PREDATOR));
    assert_eq!(bytemuck::bytes_of(&e), &w.sim.table()[77 * 64..78 * 64]);
    assert_eq!(&w.sim.state_table().as_bytes()[..100 * 64], w.sim.table());
}

// @spec NC-ZOO-SIM-002
#[test]
fn tick_clears_hit_flash_writes_ring_slot_t_plus_1_and_advances_the_clock_when_live() {
    let mut w = World::new(64);
    w.spawn(0, BOID, (0, 0), (1500, 0), 50);
    assert!(w.sim.ring_slot(0).unwrap().iter().all(|&b| b == 0), "ring slot 0 is the construction-time table");
    w.put(Cmd::damage(0, 0, 1)); // non-lethal: sets HIT_FLASH
    assert_ne!(w.ent(0).state_flags & HIT_FLASH, 0);
    assert_eq!(w.ent(0).health, 49);
    let before = w.sim.table().to_vec();
    assert!(w.sim.ring_slot(1).is_none(), "tick 1 has not started");
    w.tick();
    assert_eq!(w.sim.current_tick(), 1);
    assert_eq!(w.ent(0).state_flags, ALIVE, "HIT_FLASH is cleared at the start of the tick");
    assert!(w.sim.table() != &before[..]);
    assert!(w.sim.ring_slot(1).unwrap() == w.sim.table(), "ring slot (t+1) holds the table after tick t");
    // The ring snapshot is the table *before* tick-1 commands: a command changes the live table only.
    w.put(Cmd::set_vel(0, (10, 20)));
    assert!(w.sim.ring_slot(1).unwrap() != w.sim.table());
    // A replayed tick leaves current_tick alone.
    assert_eq!(w.send(Cmd::set_rot(0, 5).at(0)), Ingest::Replayed);
    assert_eq!(w.sim.current_tick(), 1);
}

// @spec NC-ZOO-SIM-002, NC-ZOO-SIM-006
#[test]
fn steering_reads_a_copy_of_the_table_so_update_order_cannot_matter() {
    // Boid 1 must see boid 0 at its old position (0, 0); an in-place update would show it moved.
    let w = one_tick(|w| {
        w.spawn(0, BOID, (0, 0), (2000, 0), 3);
        w.spawn(1, BOID, (-300_000, 0), (1001, 0), 3);
    });
    // Boid 0: cohesion (-300000 * 6) / 65536 = -27.47 -> -27, alignment (1001 - 2000) * 128 / 1024 = -124.875 -> -124
    // (both truncate toward zero). Separation: d = 300000 > R_SEP. Boid 1 mirrors with +27 and +124.
    let (a, b) = (w0(0), w0(1));
    assert_eq!((w.ent(0).vel_x_mm_s, w.ent(0).vel_y_mm_s), (2000 - 27 - 124 + a.0, a.1));
    assert_eq!((w.ent(1).vel_x_mm_s, w.ent(1).vel_y_mm_s), (1001 + 27 + 124 + b.0, b.1));
}

// @spec NC-ZOO-SIM-003
#[test]
fn integration_advances_a_position_by_exactly_vel_times_50_micrometers() {
    let w = one_tick(|w| {
        for (slot, p, v) in [(0u32, (0, 0), (2000, -1000)), (7, (2_123_456, -654_321), (-1500, 1800)), (9, (-5_000_000, 5_000_000), (0, 2400))] {
            w.spawn(slot, BOID, p, v, 3);
        }
    });
    // Boids 0, 7, 9 are far apart (> CELL), so only wander steers them.
    for (slot, p, v) in [(0u32, (0i32, 0i32), (2000i32, -1000i32)), (7, (2_123_456, -654_321), (-1500, 1800)), (9, (-5_000_000, 5_000_000), (0, 2400))] {
        let wd = w0(slot);
        let e = w.ent(slot);
        assert_eq!((e.vel_x_mm_s, e.vel_y_mm_s), (v.0 + wd.0, v.1 + wd.1), "slot {slot}");
        assert_eq!((e.pos_x_um, e.pos_y_um), (p.0 + e.vel_x_mm_s * 50, p.1 + e.vel_y_mm_s * 50), "slot {slot}");
    }
}

// @spec NC-ZOO-SIM-004
#[test]
fn walls_clamp_the_position_and_reflect_the_velocity_component() {
    // E = W - 2^21. Near a wall the wall term is far beyond DV_MAX, so dv clamps to 600 toward
    // the centre: v' = 2000 - 600 = 1400 outward, the move overshoots the wall, p' = W, v'_a = -1400.
    let wi = W as i32;
    let cases = [
        ((wi - 10_000, 0), (2000, 0), (wi, 0), (-1400, 0)),
        ((-wi + 10_000, 0), (-2000, 0), (-wi, 0), (1400, 0)),
        ((0, wi - 10_000), (0, 2000), (0, wi), (0, -1400)),
        ((0, -wi + 10_000), (0, -2000), (0, -wi), (0, 1400)),
    ];
    for (p, v, want_p, want_v) in cases {
        let w = one_tick(|w| w.spawn(0, BOID, p, v, 3));
        let e = w.ent(0);
        let wd = w0(0);
        // The component along the wall axis is fixed by the clamp; the other is wander only.
        if v.0 != 0 {
            assert_eq!((e.pos_x_um, e.vel_x_mm_s), (want_p.0, want_v.0), "{p:?}");
            assert_eq!(e.vel_y_mm_s, wd.1);
        } else {
            assert_eq!((e.pos_y_um, e.vel_y_mm_s), (want_p.1, want_v.1), "{p:?}");
            assert_eq!(e.vel_x_mm_s, wd.0);
        }
    }
}

// @spec NC-ZOO-SIM-005, NC-ZOO-SIM-006
#[test]
fn neighbour_test_is_inclusive_at_exactly_cell_distance() {
    // Two boids on the x axis with equal velocity: alignment 0, separation 0 (d > R_SEP), so the
    // only neighbour term is cohesion (+-2^20 * 6 / 65536 = +-96).
    for (dist, coh) in [(CELL, 96), (CELL + 1, 0)] {
        let w = one_tick(|w| {
            w.spawn(0, BOID, (0, 0), (2000, 0), 3);
            w.spawn(1, BOID, (dist as i32, 0), (2000, 0), 3);
        });
        let (a, b) = (w0(0), w0(1));
        assert_eq!(w.ent(0).vel_x_mm_s, 2000 + coh + a.0, "boid 0 at distance {dist}");
        assert_eq!(w.ent(1).vel_x_mm_s, 2000 - coh + b.0, "boid 1 at distance {dist}");
    }
}

// @spec NC-ZOO-SIM-005
#[test]
fn grid_cell_index_is_clamped_so_a_boid_on_the_east_edge_still_has_neighbours() {
    // Boid A at x = W has raw cell 32, clamped to 31 where boid B (x = W - 2^20, cell 31) lives.
    // B sees A at exactly CELL: cohesion +96 on top of the wall term (E - p) * 32 / 65536 = -512.
    let wi = W as i32;
    let w = one_tick(|w| {
        w.spawn(0, BOID, (wi, 0), (-2000, 0), 3);
        w.spawn(1, BOID, (wi - (1 << 20), 0), (-2000, 0), 3);
    });
    let b = w0(1);
    assert_eq!(w.ent(1).vel_x_mm_s, -2000 - 512 + 96 + b.0);
}

// @spec NC-ZOO-SIM-006
#[test]
fn separation_pushes_apart_with_truncating_division() {
    // d = 200000 < R_SEP: sep = (-200000 * (262144 - 200000)) / 200000 = -62144; * 256 / 65536 = -242.75 -> -242.
    // Cohesion: 200000 * 6 / 65536 = 18.3 -> 18. Alignment 0.
    let w = one_tick(|w| {
        w.spawn(0, BOID, (0, 0), (2000, 0), 3);
        w.spawn(1, BOID, (200_000, 0), (2000, 0), 3);
    });
    let (a, b) = (w0(0), w0(1));
    assert_eq!(w.ent(0).vel_x_mm_s, 2000 - 242 + 18 + a.0);
    assert_eq!(w.ent(1).vel_x_mm_s, 2000 + 242 - 18 + b.0);
}

// @spec NC-ZOO-SIM-006, NC-ZOO-SIM-007
#[test]
fn coincident_neighbours_repel_by_r_sep_and_the_steering_delta_clamps_to_600() {
    // d = 0 contributes (R_SEP, 0): 262144 * 256 / 65536 = +1024 -> clamped to DV_MAX = 600 in x.
    let w = one_tick(|w| {
        w.spawn(0, BOID, (100, 100), (2000, 0), 3);
        w.spawn(1, BOID, (100, 100), (2000, 0), 3);
    });
    for slot in [0, 1] {
        let wd = w0(slot);
        assert_eq!(w.ent(slot).vel_x_mm_s, 2000 + 600, "slot {slot}");
        assert_eq!(w.ent(slot).vel_y_mm_s, wd.1, "slot {slot}");
    }
}

// @spec NC-ZOO-SIM-006
#[test]
fn flee_acts_strictly_inside_r_flee() {
    // Predator at 2.5 * 2^20: flee = (-2621440 * 524288) / 3145728 = -436906 (trunc);
    // * 64 / 65536 = -426.66 -> -426.
    let w = one_tick(|w| {
        w.spawn(0, BOID, (0, 0), (2000, 0), 3);
        w.spawn(1, PREDATOR, (2_621_440, 0), (1200, 0), 1);
    });
    assert_eq!(w.ent(0).vel_x_mm_s, 2000 - 426 + w0(0).0);
    // At d == R_FLEE the test d^2 < R_FLEE^2 fails: wander only.
    let w = one_tick(|w| {
        w.spawn(0, BOID, (0, 0), (2000, 0), 3);
        w.spawn(1, PREDATOR, (R_FLEE as i32, 0), (1200, 0), 1);
    });
    assert_eq!(w.ent(0).vel_x_mm_s, 2000 + w0(0).0);
}

// @spec NC-ZOO-SIM-006, NC-ZOO-SIM-008
#[test]
fn beacons_attract_boids_inside_r_beacon_and_never_move() {
    // Beacon at 2^22: (2^22 * 2) / 65536 = +128.
    let w = one_tick(|w| {
        w.spawn(0, BOID, (0, 0), (2000, 0), 3);
        w.spawn(1, BEACON, (1 << 22, 0), (0, 100), 1);
    });
    assert_eq!(w.ent(0).vel_x_mm_s, 2000 + 128 + w0(0).0);
    let b = w.ent(1);
    assert_eq!((b.pos_x_um, b.pos_y_um, b.vel_x_mm_s, b.vel_y_mm_s), (1 << 22, 0, 0, 0));
    assert_eq!(b.rotation_mrad, 1571, "a beacon keeps the rotation iatan2(0, 100) it was spawned with");
    // d == R_BEACON is outside (strict).
    let w = one_tick(|w| {
        w.spawn(0, BOID, (0, 0), (2000, 0), 3);
        w.spawn(1, BEACON, (R_BEACON as i32, 0), (0, 0), 1);
    });
    assert_eq!(w.ent(0).vel_x_mm_s, 2000 + w0(0).0);
}

// @spec NC-ZOO-SIM-008
#[test]
fn predators_hunt_boids_strictly_inside_r_hunt_with_dv_clamped_to_600() {
    // Boid at R_HUNT - 1: dv_hunt = 6291455 * 24 / 65536 = 2304 -> clamp 600.
    let w = one_tick(|w| {
        w.spawn(0, PREDATOR, (0, 0), (2000, 0), 1);
        w.spawn(1, BOID, (R_HUNT as i32 - 1, 0), (2000, 0), 3);
    });
    assert_eq!(w.ent(0).vel_x_mm_s, 2000 + 600);
    assert_eq!(w.ent(0).vel_y_mm_s, w0(0).1);
    // Boid at exactly R_HUNT: not prey.
    let w = one_tick(|w| {
        w.spawn(0, PREDATOR, (0, 0), (2000, 0), 1);
        w.spawn(1, BOID, (R_HUNT as i32, 0), (2000, 0), 3);
    });
    assert_eq!((w.ent(0).vel_x_mm_s, w.ent(0).vel_y_mm_s), (2000 + w0(0).0, w0(0).1));
    // Hunting is linear below the clamp: boid at 2^18 away -> 262144 * 24 / 65536 = 96.
    let w = one_tick(|w| {
        w.spawn(0, PREDATOR, (0, 0), (2000, 0), 1);
        w.spawn(1, BOID, (1 << 18, 0), (2000, 0), 3);
    });
    assert_eq!(w.ent(0).vel_x_mm_s, 2000 + 96 + w0(0).0);
}

// @spec NC-ZOO-SIM-007
#[test]
fn speed_is_clamped_to_the_type_maximum() {
    for (et, max) in [(BOID, V_MAX), (PREDATOR, VP_MAX)] {
        for v in [(7000, 7000), (-7000, 7000), (7200, 0), (0, -7200)] {
            let w = one_tick(|w| {
                w.spawn(0, et, (0, 0), (0, 0), 1);
                w.put(Cmd::set_vel(0, v));
            });
            let e = w.ent(0);
            let s = speed(&e);
            assert!(s <= (max + 1) as f64 && s >= (max - 2) as f64, "type {et} v {v:?}: speed {s}");
            assert!(e.vel_x_mm_s.abs() as i64 <= max + 1 && e.vel_y_mm_s.abs() as i64 <= max + 1);
        }
    }
}

// @spec NC-ZOO-SIM-007
#[test]
fn slow_entities_are_raised_to_the_minimum_speed() {
    for (et, min) in [(BOID, V_MIN), (PREDATOR, VP_MIN)] {
        let w = one_tick(|w| w.spawn(0, et, (0, 0), (100, 0), 1));
        let s = speed(&w.ent(0));
        assert!(s >= (min - 2) as f64 && s <= (min + 2) as f64, "type {et}: speed {s}");
    }
}

// @spec NC-ZOO-SIM-007
#[test]
fn zero_speed_falls_back_to_the_type_minimum_along_x() {
    for (et, min) in [(BOID, V_MIN as i32), (PREDATOR, VP_MIN as i32)] {
        let slot = 3;
        let wd = w0(slot);
        // v + wander == 0: the speed clamp sees s^2 = 0.
        let w = one_tick(|w| w.spawn(slot, et, (0, 0), (-wd.0, -wd.1), 1));
        let e = w.ent(slot);
        assert_eq!((e.vel_x_mm_s, e.vel_y_mm_s), (min, 0), "type {et}");
        assert_eq!((e.pos_x_um, e.pos_y_um), (min * 50, 0));
    }
}

// @spec NC-ZOO-SIM-009, NC-ZOO-SIM-002
#[test]
fn each_alive_predator_in_range_costs_a_boid_one_health_and_sets_hit_flash() {
    // Boid and predators coincide: nothing steers them apart by more than wander * 50 << R_CATCH.
    for (preds, health_after) in [(1u32, 2), (2, 1)] {
        let w = one_tick(|w| {
            w.spawn(0, BOID, (0, 0), (2000, 0), 3);
            for p in 0..preds {
                w.spawn(1 + p, PREDATOR, (0, 0), (2000, 0), 1);
            }
        });
        let b = w.ent(0);
        assert_eq!(b.health, health_after, "{preds} predators");
        assert_eq!(b.state_flags, ALIVE | HIT_FLASH);
        assert_eq!(w.ent(1).health, 1, "predators are not hurt");
    }
}

// @spec NC-ZOO-SIM-009
#[test]
fn a_boid_whose_health_reaches_zero_loses_alive_after_all_predators_are_considered() {
    let w = one_tick(|w| {
        w.spawn(0, BOID, (0, 0), (2000, 0), 2);
        w.spawn(1, PREDATOR, (0, 0), (2000, 0), 1);
        w.spawn(2, PREDATOR, (0, 0), (2000, 0), 1);
        w.spawn(3, PREDATOR, (0, 0), (2000, 0), 1);
    });
    let b = w.ent(0);
    assert_eq!(b.health, -1, "all three predators decrement before the boid despawns");
    assert_eq!(b.state_flags & ALIVE, 0);
    assert_ne!(b.state_flags & HIT_FLASH, 0);
    assert_eq!(w.sim.alive(BOID), 0);
    assert_eq!(w.sim.alive(PREDATOR), 3);
}

// @spec NC-ZOO-SIM-009, NC-ZOO-SIM-002
#[test]
fn catches_are_resolved_on_integrated_positions() {
    // Far before the move (200000 > R_CATCH = 131072), close after: the predator closes ~150000 um.
    let w = one_tick(|w| {
        w.spawn(0, BOID, (0, 0), (-800, 0), 3);
        w.spawn(1, PREDATOR, (200_000, 0), (-3000, 0), 1);
    });
    assert_eq!(w.ent(0).health, 2, "caught after integration");
    // Close before the move (100000 < R_CATCH), far after: no catch.
    let w = one_tick(|w| {
        w.spawn(0, BOID, (0, 0), (-1500, 0), 3);
        w.spawn(1, PREDATOR, (100_000, 0), (3000, 0), 1);
    });
    assert_eq!(w.ent(0).health, 3, "not caught: the integrated positions are far apart");
    assert_eq!(w.ent(0).state_flags & HIT_FLASH, 0);
}

// @spec NC-ZOO-SIM-010
#[test]
fn rotation_is_iatan2_of_the_integrated_velocity_for_boids_and_predators() {
    let mut w = World::new(256);
    for rec in genesis(&mut w.enc, 0x524F_5441, 60, 3, 2, 3 << 20) {
        assert_eq!(w.sim.ingest(&rec), Ingest::Applied);
    }
    for k in 60..65 {
        let e = w.ent(k);
        assert_eq!(e.rotation_mrad, iatan2(e.vel_y_mm_s as i64, e.vel_x_mm_s as i64), "spawn rotation of slot {k}");
    }
    for _ in 0..8 {
        w.tick();
        for k in 0..65 {
            let e = w.ent(k);
            if e.state_flags & ALIVE != 0 && e.entity_type != BEACON {
                assert_eq!(e.rotation_mrad, iatan2(e.vel_y_mm_s as i64, e.vel_x_mm_s as i64), "slot {k}");
                assert!((-3142..=3142).contains(&e.rotation_mrad));
            }
        }
    }
}

// @spec NC-ZOO-SIM-012
#[test]
fn identical_streams_give_identical_tables_at_every_tick() {
    let stream = flock_stream(0xDE7E_2214, 120, 3, 2, 60, 20);
    let (mut a, mut b) = (Sim::new(256).unwrap(), Sim::new(256).unwrap());
    for (i, r) in stream.iter().enumerate() {
        assert_eq!(a.ingest(r), b.ingest(r), "record {i}");
        assert!(a.table() == b.table(), "tables diverged at record {i}");
    }
    assert_eq!(a.state_root(), b.state_root());
    assert_eq!(a.dlq_digest(), b.dlq_digest());
    assert_eq!(a.current_tick(), 60);
    assert!(a.alive(BOID) > 0);
}

// @spec NC-ZOO-SIM-014
#[test]
fn field_bounds_hold_after_every_record_of_a_stressful_stream() {
    let wi = W as i32;
    let mut w = World::new(128);
    // Corners at maximum velocity, predators and beacons at the walls, and a crowd.
    let corners = [(wi, wi), (-wi, wi), (wi, -wi), (-wi, -wi)];
    for (i, c) in corners.iter().enumerate() {
        w.spawn(i as u32, BOID, *c, (7200 * c.0.signum(), 7200 * c.1.signum()), 3);
        w.spawn(10 + i as u32, PREDATOR, (c.0 / 2, c.1 / 2), (-7200, 7200), 1);
        w.spawn(20 + i as u32, BEACON, (c.0, c.1 / 3), (7200, -7200), 1);
    }
    let mut rng = nc_datagen::SplitMix64::new(0x424F_554E);
    for k in 0..60u32 {
        let pos = ((rng.next() % (2 << 22)) as i32 - (1 << 22), (rng.next() % (2 << 22)) as i32 - (1 << 22));
        w.spawn(40 + k, BOID, pos, ((rng.next() % 14_401) as i32 - 7200, (rng.next() % 14_401) as i32 - 7200), 3);
    }
    assert_field_bounds(w.sim.table(), "after spawns");
    for t in 0..50u64 {
        if t == 25 {
            w.put(Cmd::ability(0, 0)); // cooldown elapsed since the spawn at tick 0
            assert_field_bounds(w.sim.table(), "after the pulse");
        }
        w.tick();
        assert_field_bounds(w.sim.table(), &format!("after tick {t}"));
    }
}

// @spec NC-ZOO-SIM-013
#[test]
fn ingest_tick_rollback_and_audio_drain_allocate_nothing() {
    let mut enc = nc_zoo::encode::Encoder::new();
    let mut stream = genesis(&mut enc, 0xA110C, 40, 2, 1, 2 << 20);
    for t in 0..70u64 {
        match t {
            10 => stream.push(Cmd::set_rot(42, 3).at(3).rec(&mut enc)), // late: rollback and replay
            12 => stream.push(enc.poison()),                            // host DLQ
            14 => stream.push(Cmd::raw(0, 0).rec(&mut enc)), // gate DLQ (category 0)
            20 => stream.push(Cmd::damage(42, 0, 10).at(t).rec(&mut enc)), // kills boid 0 if alive: POP
            25 => stream.push(Cmd::ability(42, 42).at(t).rec(&mut enc)),
            30 => stream.push(Cmd::despawn(42).at(t).rec(&mut enc)),
            _ => {}
        }
        stream.push(tick_rec(&mut enc, t));
    }
    let mut sim = Sim::new(256).unwrap();
    let mut buf = [<AudioEvent as bytemuck::Zeroable>::zeroed(); 64];
    let mut heard = 0;
    let before = allocs();
    for r in &stream {
        sim.ingest(r);
        heard += sim.drain_audio(&mut buf);
    }
    let after = allocs();
    assert!(heard > 0, "the stream must exercise audio");
    assert!(sim.dlq_count() >= 2, "the stream must exercise the DLQ");
    assert_eq!(after - before, 0, "heap allocations while ingesting");
}

// @spec NC-ZOO-SIM-001, NC-ZOO-ABI-005
#[test]
fn helper_queries_alive_counts_lowest_dead_slot_and_nearest_boid() {
    let mut w = World::new(16);
    assert_eq!(w.sim.lowest_dead_slot(0), Some(0));
    assert_eq!(w.sim.entity_near(0, 0), None);
    w.spawn(0, BOID, (0, 0), (0, 0), 1);
    w.spawn(1, BOID, (1000, 0), (0, 0), 1);
    w.spawn(2, PREDATOR, (10, 0), (0, 0), 1);
    w.spawn(3, BEACON, (20, 0), (0, 0), 1);
    w.spawn(5, BOID, (-1000, 0), (0, 0), 1);
    assert_eq!((w.sim.alive(BOID), w.sim.alive(PREDATOR), w.sim.alive(BEACON)), (3, 1, 1));
    assert_eq!(w.sim.lowest_dead_slot(0), Some(4));
    assert_eq!(w.sim.lowest_dead_slot(5), Some(6));
    assert_eq!(w.sim.lowest_dead_slot(16), None);
    // Boids only (the predator at 10 and beacon at 20 are nearer but ignored); lowest slot on ties.
    assert_eq!(w.sim.entity_near(10, 0), Some(0));
    assert_eq!(w.sim.entity_near(0, 0), Some(0));
    assert_eq!(w.sim.entity_near(2000, 0), Some(1));
    assert_eq!(w.sim.entity_near(-5000, 0), Some(5));
    w.put(Cmd::despawn(0));
    assert_eq!(w.sim.lowest_dead_slot(0), Some(0));
    assert_eq!(w.sim.entity_near(0, 0), Some(1), "slots 1 and 5 tie at distance 1000: the lowest wins");
}

// ----------------------------------------------------------------------------------------
// Command application (zoo-design 4.4)
// ----------------------------------------------------------------------------------------

// @spec NC-ZOO-IN-008
#[test]
fn a_command_at_the_current_tick_is_applied_immediately_in_ingress_order() {
    let mut w = World::new(64);
    w.spawn(0, BOID, (0, 0), (500, 500), 3);
    assert_eq!(w.ent(0).state_flags, ALIVE, "visible before any TICK");
    w.put(Cmd::set_vel(0, (111, 222)));
    w.put(Cmd::set_vel(0, (333, 444)));
    assert_eq!((w.ent(0).vel_x_mm_s, w.ent(0).vel_y_mm_s), (333, 444), "the later command of the tick wins");
    // The accepted commands are logged: a replay from the ring re-applies both in order.
    w.tick();
    assert_eq!(w.send(Cmd::set_rot(0, 9).at(0)), Ingest::Replayed);
    let want = {
        let mut r = World::new(64);
        r.spawn(0, BOID, (0, 0), (500, 500), 3);
        r.put(Cmd::set_vel(0, (111, 222)));
        r.put(Cmd::set_vel(0, (333, 444)));
        r.put(Cmd::set_rot(0, 9));
        r.tick();
        r.sim.table().to_vec()
    };
    assert!(w.sim.table() == &want[..]);
}

// @spec NC-ZOO-IN-009
#[test]
fn spawn_writes_every_field_whatever_the_slot_held_before() {
    let mut w = World::new(64);
    w.ticks(7);
    // A dead slot full of junk (flags clear, nonzero reserved bytes).
    let mut junk = [0xA5u8; 64];
    junk[28..32].copy_from_slice(&0xFFFF_FFFEu32.to_le_bytes());
    w.sim.state_table().write_slot(5, &junk);
    let c = Cmd { anim: 33, ..Cmd::spawn(5, PREDATOR, (-123_456, 654_321), (300, -400), 17) }.by(9).at(7);
    assert_eq!(w.send(c), Ingest::Applied);
    let e = w.ent(5);
    assert_eq!((e.pos_x_um, e.pos_y_um), (-123_456, 654_321));
    assert_eq!((e.vel_x_mm_s, e.vel_y_mm_s), (300, -400));
    assert_eq!(e.rotation_mrad, iatan2(-400, 300));
    assert_eq!((e.health, e.entity_type, e.anim_state), (17, PREDATOR, 33));
    assert_eq!((e.state_flags, e.owner_player_id, e.last_ability_tick), (ALIVE, 9, 0), "SPAWN sets last_ability_tick = 0");
    assert!(w.sim.table()[5 * 64 + 40..6 * 64].iter().all(|&b| b == 0));
    // A live (non-junk) re-spawn after a despawn also overwrites everything.
    w.put(Cmd::damage(5, 5, 1).by(9));
    w.put(Cmd::despawn(5).by(9));
    w.put(Cmd::spawn(5, BEACON, (1, 2), (0, 0), 4));
    let e = w.ent(5);
    assert_eq!((e.pos_x_um, e.pos_y_um, e.health, e.entity_type, e.anim_state, e.state_flags, e.owner_player_id), (1, 2, 4, BEACON, 0, ALIVE, 1));
}

// @spec NC-ZOO-IN-010
#[test]
fn set_velocity_despawn_and_set_rotation_change_only_their_fields() {
    let mut w = World::new(64);
    w.spawn(0, BOID, (10, 20), (300, 400), 5);
    let base = w.ent(0);
    w.put(Cmd::set_vel(0, (-111, 222)));
    let e = w.ent(0);
    assert_eq!((e.vel_x_mm_s, e.vel_y_mm_s), (-111, 222));
    assert_eq!((e.rotation_mrad, e.pos_x_um, e.health, e.state_flags), (base.rotation_mrad, 10, 5, ALIVE));
    w.put(Cmd::set_rot(0, -1234));
    assert_eq!(w.ent(0).rotation_mrad, -1234);
    assert_eq!((w.ent(0).vel_x_mm_s, w.ent(0).vel_y_mm_s), (-111, 222));
    let before = w.ent(0);
    w.put(Cmd::despawn(0));
    let mut want = before;
    want.state_flags = 0;
    assert_eq!(w.ent(0), want, "DESPAWN only clears ALIVE");
}

// @spec NC-ZOO-IN-010, NC-ZOO-RB-003
#[test]
fn replayed_commands_on_entities_that_are_no_longer_alive_do_nothing() {
    // Reference: DESPAWN of entity 0 in time at tick 2; the SET_VELOCITY aimed at tick 4 is then
    // rejected by the gate (dead subject).
    let mut a = World::new(64);
    a.spawn(0, BOID, (0, 0), (800, 0), 3);
    a.spawn(1, BOID, (8 << 20, 0), (800, 0), 3);
    a.ticks(2);
    a.put(Cmd::despawn(0));
    a.ticks(2);
    let r = Cmd::set_vel(0, (500, 500)).at(4).rec(&mut a.enc);
    a.assert_gate_rejects(&r, "reference: dead subject");
    // Late: the SET_VELOCITY is accepted while entity 0 is alive, then a late DESPAWN at tick 2
    // makes the replay apply bucket 4's command to a dead entity.
    let mut b = World::new(64);
    b.spawn(0, BOID, (0, 0), (800, 0), 3);
    b.spawn(1, BOID, (8 << 20, 0), (800, 0), 3);
    b.ticks(4);
    b.put(Cmd::set_vel(0, (500, 500)));
    assert_eq!(b.send(Cmd::despawn(0).at(2)), Ingest::Replayed);
    assert_eq!(a.sim.current_tick(), b.sim.current_tick());
    assert_eq!(b.ent(0).state_flags & ALIVE, 0);
    assert!(a.sim.table() == b.sim.table(), "a replayed command on a dead entity must be a no-op");
}

// @spec NC-ZOO-IN-011
#[test]
fn damage_subtracts_flashes_and_clears_alive_at_zero_or_below() {
    let mut w = World::new(64);
    w.spawn(0, BOID, (0, 0), (800, 0), 10);
    w.spawn(1, BOID, (8 << 20, 0), (800, 0), 1);
    w.put(Cmd::damage(1, 0, 4)); // player 1's entity 1 damages entity 0
    assert_eq!(w.ent(0).health, 6);
    assert_eq!(w.ent(0).state_flags, ALIVE | HIT_FLASH);
    w.put(Cmd::damage(1, 0, 6));
    assert_eq!(w.ent(0).health, 0);
    assert_eq!(w.ent(0).state_flags & ALIVE, 0, "health <= 0 clears ALIVE");
    // Very large damage: no overflow trouble, health stays a sane negative number.
    w.put(Cmd::damage(1, 1, i32::MAX));
    assert_eq!(w.ent(1).health, 1i32.wrapping_sub(i32::MAX));
    assert_eq!(w.ent(1).state_flags & ALIVE, 0);
    // The flash is cleared by the next tick for alive entities.
    let mut w = World::new(64);
    w.spawn(0, BOID, (0, 0), (800, 0), 10);
    w.put(Cmd::damage(0, 0, 1));
    w.tick();
    assert_eq!(w.ent(0).state_flags, ALIVE);
}

// @spec NC-ZOO-IN-012
#[test]
fn ability_pulses_alive_boids_strictly_inside_r_pulse_and_clamps_velocity() {
    // Subject and target: beacon 0 at the origin (it never moves). An ABILITY needs the subject's
    // cooldown to have elapsed since its SPAWN (last_ability_tick), hence the 20 ticks.
    let mut w = World::new(64);
    w.spawn(0, BEACON, (0, 0), (0, 0), 1);
    w.ticks(20);
    w.spawn(1, BOID, (1_000_000, 0), (0, 0), 3); // inside: 1_000_000 * 96 / 65536 = 1464.8 -> 1464
    w.spawn(2, BOID, (-1_000_000, 500_000), (0, 0), 3); // inside: -1464 (truncated), +732
    w.spawn(3, BOID, (R_PULSE as i32, 0), (0, 0), 3); // d == R_PULSE: outside
    w.spawn(4, BOID, (R_PULSE as i32 - 1, 0), (0, 0), 3); // just inside: 4194303 * 96 / 65536 = 6143
    w.spawn(5, BOID, (2_000_000, 0), (7000, 0), 3); // +2929 -> 9929, clamped to 7200
    w.spawn(6, PREDATOR, (500_000, 0), (0, 0), 1); // not a boid: untouched
    w.spawn(7, BOID, (3_000_000, 3_000_000), (0, 0), 3); // d = 4242640 > R_PULSE: outside
    assert_eq!(w.ent(0).last_ability_tick, 0);
    w.put(Cmd::ability(0, 0));
    let v = |k| (w.ent(k).vel_x_mm_s, w.ent(k).vel_y_mm_s);
    assert_eq!(v(0), (0, 0));
    assert_eq!(v(1), (1464, 0));
    assert_eq!(v(2), (-1464, 732));
    assert_eq!(v(3), (0, 0));
    assert_eq!(v(4), (6143, 0));
    assert_eq!(v(5), (7200, 0));
    assert_eq!(v(6), (0, 0));
    assert_eq!(v(7), (0, 0));
    assert_eq!(w.ent(0).last_ability_tick, 20);
    assert_eq!(w.ent(1).last_ability_tick, 0, "a SPAWN sets last_ability_tick to 0; only the subject's field is written");
    // Subject and target differ: the pulse is centred on the target's position.
    let mut w = World::new(64);
    w.spawn(1, BEACON, (-3_000_000, 0), (0, 0), 1);
    w.ticks(20);
    w.spawn(3, BOID, (100_000, 0), (0, 0), 3);
    w.spawn(4, BOID, (200_000, 0), (0, 0), 3);
    w.put(Cmd::ability(1, 3));
    assert_eq!(w.ent(1).last_ability_tick, 20);
    assert_eq!(w.ent(4).vel_x_mm_s, 146); // (200000 - 100000) * 96 / 65536 = 146.48
    assert_eq!(w.ent(3).vel_x_mm_s, 0);
}

// ----------------------------------------------------------------------------------------
// End of stream
// ----------------------------------------------------------------------------------------

// @spec NC-ZOO-IN-015
#[test]
fn end_of_stream_stops_the_instance_and_every_later_record_is_ignored() {
    let mut w = World::new(64);
    w.spawn(0, BOID, (0, 0), (800, 0), 3);
    w.tick();
    let eos = eos_rec(&mut w.enc);
    assert_eq!(w.sim.ingest(&eos), Ingest::EndOfStream);
    assert!(w.sim.stopped());
    let table = w.sim.table().to_vec();
    let t = tick_rec(&mut w.enc, 1);
    assert_eq!(w.sim.ingest(&t), Ingest::Stopped);
    let c = Cmd::set_vel(0, (1, 1)).at(1).rec(&mut w.enc);
    assert_eq!(w.sim.ingest(&c), Ingest::Stopped);
    assert!(w.sim.table() == &table[..]);
    assert_eq!(w.sim.current_tick(), 1);
    assert_eq!(w.sim.epoch(), 0, "END_OF_STREAM commits nothing");
    assert!(w.sim.committed_image().is_none());
}
