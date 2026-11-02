//! Simulation tick, rules and command application (NC-ZOO-SIM-*, NC-ZOO-IN-008..012, NC-ZOO-ABI-005).
//!
//! Hand-computed pins steer one entity at a calm point: `P0 = (0, 0, Z_CRUISE)` has no cruise,
//! ground, wall or home term for a starling or a hunter, so wander (computed here from
//! `splitmix64_once`), the breeze, the speed control and the lift (added by `expect_boid_v` from the
//! oracles of `common/refsim.rs`, which `rules.rs` pins by hand) and the term under test move it.
//! `PB` is the same for a bug. The `expect_*` helpers assert that the summed delta stays inside the
//! steering clamp (150 mm/s per component, 120 for a bug), so a pin sees its term exactly; the
//! `_clamped` forms are for the tests of the clamp itself. The terms new to a rule set are pinned
//! with literals. Larger scenarios are compared with the test-local reference tick.
mod common;
use common::refsim::*;
use common::*;
use nc_abi::{bytemuck, AudioEvent, EntityState};
use nc_zoo::consts::*;
use nc_zoo::rules::iatan2;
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

type D3 = (i64, i64, i64);

/// A 256-slot world idled to tick `t0`, then `setup`, then `tick(t0)`.
fn run_at(t0: u64, setup: impl FnOnce(&mut World)) -> World {
    let mut w = World::new(256);
    w.ticks(t0);
    setup(&mut w);
    w.tick();
    w
}
fn one_tick(setup: impl FnOnce(&mut World)) -> World {
    run_at(0, setup)
}
fn add3(a: D3, b: D3) -> D3 {
    (a.0 + b.0, a.1 + b.1, a.2 + b.2)
}
/// Asserts `slot` has velocity `expect` and moved by exactly `v' * 50` from `p` (no reflection).
fn assert_moved(w: &World, slot: u32, p: V3, expect: D3, what: &str) {
    let e = w.ent(slot);
    assert_eq!(vel_of(&e), expect, "{what}: velocity of slot {slot}");
    assert_eq!(pos_of(&e), (p.0 as i64 + expect.0 * 50, p.1 as i64 + expect.1 * 50, p.2 as i64 + expect.2 * 50), "{what}: position of slot {slot}");
}

/// The reference table of a world: zeroed slots, filled by `spawn`.
struct Mirror(Vec<EntityState>);
impl Mirror {
    fn new(n: usize) -> Mirror {
        Mirror(vec![bytemuck::Zeroable::zeroed(); n])
    }
    /// Spawns in both the simulation (through the gate) and the reference.
    fn spawn(&mut self, w: &mut World, slot: u32, et: u16, anim: u16, pos: V3, vel: V3, health: i32) {
        w.put(Cmd { anim, ..Cmd::spawn(slot, et, pos, vel, health) });
        self.0[slot as usize] = r_spawn(et, anim, 1, pos, vel, health);
    }
    fn assert_same(&self, w: &World, what: &str) {
        for (k, want) in self.0.iter().enumerate() {
            assert_eq!(w.ent(k as u32), *want, "{what}: slot {k}");
        }
    }
    /// Ticks both for `n` ticks, comparing the whole table after each. Returns the dead boids.
    fn step(&mut self, w: &mut World, n: u64, what: &str) -> Vec<u32> {
        let mut dead = Vec::new();
        for _ in 0..n {
            let t = w.sim.current_tick();
            w.tick();
            dead.extend(ref_tick(&mut self.0, t));
            self.assert_same(w, &format!("{what}, after tick {t}"));
        }
        dead
    }
}
fn rnd(rng: &mut nc_datagen::SplitMix64, lo: i64, hi: i64) -> i32 {
    (lo + (rng.next() % (hi - lo + 1) as u64) as i64) as i32
}
/// The calm point of a bug: on flat ground at the edge of the garden (`R_HOME_BUG`, no home term),
/// at the bugs' preferred height above the ground (`Z_BUG`: no ground or cruise term).
const PB: V3 = (8 << 20, 0, 3 << 19);
/// The first slot at or above `B` whose wander at tick `t` (a bug's when `bug`) satisfies `ok`, so
/// that a pin can keep the sum of its terms inside the steering clamp.
fn slot_where(t: u64, bug: bool, ok: impl Fn((i64, i64, i64)) -> bool) -> u32 {
    (B..B + 190).find(|&s| ok(if bug { wnd_bug(t, s) } else { wnd(t, s) })).expect("a slot with a suitable wander")
}

// ----------------------------------------------------------------------------------------
// Table, clock and tick procedure
// ----------------------------------------------------------------------------------------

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
    w.spawn(77, PREDATOR, (123, -456, 7_000_000), (10, 20, -30), 9);
    let e = w.sim.entities()[77];
    assert_eq!((e.pos_x_um, e.pos_y_um, e.pos_z_um, e.vel_x_mm_s, e.vel_y_mm_s, e.vel_z_mm_s), (123, -456, 7_000_000, 10, 20, -30));
    assert_eq!((e.health, e.entity_type), (9, PREDATOR));
    assert_eq!(bytemuck::bytes_of(&e), &w.sim.table()[77 * 64..78 * 64]);
    assert_eq!(&w.sim.table()[77 * 64 + 40..77 * 64 + 44], &7_000_000i32.to_le_bytes(), "pos_z_um at 40");
    assert_eq!(&w.sim.table()[77 * 64 + 44..77 * 64 + 48], &(-30i32).to_le_bytes(), "vel_z_mm_s at 44");
    assert_eq!(&w.sim.state_table().as_bytes()[..100 * 64], w.sim.table());
}

// @spec NC-ZOO-SIM-002, NC-ZOO-IN-017
#[test]
fn tick_clears_hit_flash_writes_ring_slot_t_plus_1_and_advances_the_clock_when_live() {
    let mut w = World::new(128);
    w.spawn(B, BOID, P0, (1500, 0, 0), 50);
    assert!(w.sim.ring_slot(0).unwrap().iter().all(|&b| b == 0), "ring slot 0 is the construction-time table");
    w.put(Cmd::damage(B, B, 1)); // non-lethal: sets HIT_FLASH
    assert_ne!(w.ent(B).state_flags & HIT_FLASH, 0);
    assert_eq!(w.ent(B).health, 49);
    let before = w.sim.table().to_vec();
    assert!(w.sim.ring_slot(1).is_none(), "tick 1 has not started");
    w.tick();
    assert_eq!(w.sim.current_tick(), 1);
    assert_eq!(w.ent(B).state_flags, ALIVE, "HIT_FLASH is cleared at the start of the tick");
    assert!(w.sim.table() != &before[..]);
    assert!(w.sim.ring_slot(1).unwrap() == w.sim.table(), "ring slot (t+1) holds the table after tick t");
    // The ring snapshot is the table *before* tick-1 commands: a command changes the live table only.
    w.put(Cmd::set_vel(B, (10, 20, 30)));
    assert!(w.sim.ring_slot(1).unwrap() != w.sim.table());
    // A replayed tick leaves current_tick alone.
    assert_eq!(w.send(Cmd::set_rot(B, 5).at(0)), Ingest::Replayed);
    assert_eq!(w.sim.current_tick(), 1);
}

// @spec NC-ZOO-IN-017
#[test]
fn an_accepted_tick_record_runs_tick_current_tick_live() {
    let mut w = World::new(128);
    w.spawn(B, BOID, P0, (2000, 0, 500), 3);
    let t = tick_rec(&mut w.enc, 0);
    assert_eq!(w.sim.ingest(&t), Ingest::Tick);
    assert_eq!(w.sim.current_tick(), 1);
    let e = w.ent(B);
    assert_eq!(vel_of(&e), expect_boid_v(P0, (2000, 0, 500), (0, 0, 0), 0, B), "tick(0) steered the boid");
    assert_eq!(pos_of(&e), (P0.0 as i64 + e.vel_x_mm_s as i64 * 50, P0.1 as i64 + e.vel_y_mm_s as i64 * 50, P0.2 as i64 + e.vel_z_mm_s as i64 * 50));
    // A TICK failing the clock gate runs no tick.
    let table = w.sim.table().to_vec();
    let bad = tick_rec(&mut w.enc, 5);
    assert!(matches!(w.sim.ingest(&bad), Ingest::DeadLettered { reason: 10, .. }));
    assert!(w.sim.table() == &table[..] && w.sim.current_tick() == 1);
}

// @spec NC-ZOO-SIM-002, NC-ZOO-SIM-006
#[test]
fn steering_reads_a_copy_of_the_table_so_update_order_cannot_matter() {
    // Boid B+1 must see boid B at its old position; an in-place update would show it moved.
    // Both are neighbours at 3-D distance 300000 (> R_SEP): cohesion K_COH(0) = 3 and
    // alignment K_ALI(0) = 32 over 1024, all vertical-free.
    let (pa, pb) = (P0, off(P0, (-300_000, 0, 0)));
    let w = one_tick(|w| {
        w.spawn(B, BOID, pa, (2000, 0, 0), 3);
        w.spawn(B + 1, BOID, pb, (1001, 0, 0), 3);
    });
    // Boid B: cohesion (-300000 * 3) / 65536 = -13.7 -> -13, alignment (1001 - 2000) * 32 / 1024 = -31.2 -> -31.
    // Boid B+1 mirrors: +13 and +(2000 - 1001) * 32 / 1024 = +31.
    assert_moved(&w, B, pa, expect_boid_v(pa, (2000, 0, 0), (-13 - 31, 0, 0), 0, B), "boid B");
    // Boid B+1 is steered by the same terms, mirrored: compare both with the reference.
    let mut m = Mirror::new(128);
    let mut w2 = World::new(128);
    m.spawn(&mut w2, B, BOID, 0, pa, (2000, 0, 0), 3);
    m.spawn(&mut w2, B + 1, BOID, 0, pb, (1001, 0, 0), 3);
    m.step(&mut w2, 1, "copy semantics");
}

// @spec NC-ZOO-SIM-003
#[test]
fn integration_advances_a_position_by_exactly_vel_times_50_micrometers_per_axis() {
    let cases: [(u32, V3, V3); 3] = [
        (B, (-5_000_000, 3_000_000, 9_000_000), (2000, -1000, 500)),
        (B + 7, (2_123_456, -9_654_321, 12_000_000), (-1500, 1800, -700)),
        (B + 9, (-9_000_000, -6_000_000, 5_000_000), (0, 2400, 900)),
    ];
    let w = one_tick(|w| {
        for (slot, p, v) in cases {
            w.spawn(slot, BOID, p, v, 3);
        }
    });
    // The boids are far apart (no neighbour) and away from every wall and the ground.
    for (slot, p, _) in cases {
        let e = w.ent(slot);
        assert_eq!(
            pos_of(&e),
            (p.0 as i64 + e.vel_x_mm_s as i64 * 50, p.1 as i64 + e.vel_y_mm_s as i64 * 50, p.2 as i64 + e.vel_z_mm_s as i64 * 50),
            "slot {slot}"
        );
        assert_ne!(e.vel_z_mm_s, 0, "the vertical axis is integrated too");
    }
}

// @spec NC-ZOO-SIM-004
#[test]
fn horizontal_walls_clamp_the_position_and_reflect_the_velocity_component() {
    // E = W - 2^21. Near a wall the wall and home terms are far beyond DV_MAX, so dv clamps
    // to 150 toward the centre: v' = 2000 - 150 = 1850 outward, the move (92,500 um) overshoots the
    // wall, p' = W and v'_a = -1850.
    let wi = W as i32;
    let zc = Z_CRUISE as i32;
    let cases = [
        ((wi - 10_000, 0, zc), (2000, 0, 0), 0usize, wi, -1850),
        ((-wi + 10_000, 0, zc), (-2000, 0, 0), 0, -wi, 1850),
        ((0, wi - 10_000, zc), (0, 2000, 0), 1, wi, -1850),
        ((0, -wi + 10_000, zc), (0, -2000, 0), 1, -wi, 1850),
    ];
    for (p, v, axis, want_p, want_v) in cases {
        let w = one_tick(|w| w.spawn(B, BOID, p, v, 3));
        let e = w.ent(B);
        let (got_p, got_v) = if axis == 0 { (e.pos_x_um, e.vel_x_mm_s) } else { (e.pos_y_um, e.vel_y_mm_s) };
        assert_eq!((got_p, got_v), (want_p, want_v), "{p:?}");
    }
}

// @spec NC-ZOO-SIM-004
#[test]
fn the_ceiling_clamps_the_altitude_to_z_max_and_reflects_vel_z_downward() {
    // Wall and cruise both push down: dv_z clamps to -150, v'_z = 2000 - 150 = 1850,
    // p'_z = Z_MAX - 10000 + 92500 > Z_MAX -> Z_MAX and v'_z = -1850.
    let zmax = Z_MAX as i32;
    let w = one_tick(|w| w.spawn(B, BOID, (-8_000_000, -8_000_000, zmax - 10_000), (0, 0, 2000), 3));
    let e = w.ent(B);
    assert_eq!((e.pos_z_um, e.vel_z_mm_s), (zmax, -1850));
    // The same for a predator (ceiling wall term applies to both).
    let w = one_tick(|w| w.spawn(B, PREDATOR, (-8_000_000, -8_000_000, zmax - 10_000), (0, 0, 2000), 1));
    let e = w.ent(B);
    assert_eq!((e.pos_z_um, e.vel_z_mm_s), (zmax, -1850));
    // And for a bug, whose own clamp is 120: v'_z = 1500 - ... the speed clamp keeps it at 1500,
    // so start slower: v_z = 1000, dv_z = -120, v'_z = 880, p'_z = Z_MAX - 10000 + 44000 -> Z_MAX.
    let w = one_tick(|w| w.spawn(B, BUG, (-8_000_000, -8_000_000, zmax - 10_000), (0, 0, 1000), 1));
    let e = w.ent(B);
    assert_eq!((e.pos_z_um, e.vel_z_mm_s), (zmax, -880));
}

// @spec NC-ZOO-SIM-004
#[test]
fn the_ground_is_a_floor_flat_outside_the_hill_and_the_dome_over_it() {
    // Flat: ground + margin + cruise push up by more than 150; v'_z = -2000 + 150 =
    // -1850, p'_z = 10000 - 92500 < 0 = ground -> 0 and v'_z = +1850.
    let w = one_tick(|w| w.spawn(B, BOID, (0, 9 << 20, 10_000), (0, 0, -2000), 3));
    let e = w.ent(B);
    assert_eq!((e.pos_z_um, e.vel_z_mm_s), (0, 1850));
    // On the dome: the floor is ground(x', y') at the integrated horizontal position.
    let (g, x0) = (r_ground(1 << 22, 0) as i32, 1 << 22);
    let w = one_tick(|w| w.spawn(B, BOID, (x0, 0, g + 1000), (0, 0, -2000), 3));
    let e = w.ent(B);
    assert_eq!(e.vel_z_mm_s, 1850, "reflected upward");
    assert_eq!(e.pos_z_um as i64, r_ground(e.pos_x_um as i64, e.pos_y_um as i64), "p'_z = ground(x', y')");
    assert!(e.pos_z_um > g - 100_000, "the floor is the dome, not z = 0");
    // A predator is held by the same floor, and so is a bug (its own floor margin is 2^19).
    let w = one_tick(|w| w.spawn(B, PREDATOR, (x0, 0, g + 1000), (0, 0, -2000), 1));
    let e = w.ent(B);
    assert_eq!(e.pos_z_um as i64, r_ground(e.pos_x_um as i64, e.pos_y_um as i64));
    assert!(e.vel_z_mm_s > 0);
    let w = one_tick(|w| w.spawn(B, BUG, (x0, 0, g + 1000), (0, 0, -1400), 1));
    let e = w.ent(B);
    assert_eq!(e.pos_z_um as i64, r_ground(e.pos_x_um as i64, e.pos_y_um as i64));
    assert!(e.vel_z_mm_s > 0);
}

// @spec NC-ZOO-SIM-002, NC-ZOO-SIM-010
#[test]
fn the_heading_is_taken_from_the_velocity_after_the_reflection() {
    // The wall flips v_x to -1850 before the heading is computed (steer -> clamp -> integrate ->
    // reflect -> heading).
    let wi = W as i32;
    let w = one_tick(|w| w.spawn(B, BOID, (wi - 10_000, 0, Z_CRUISE as i32), (2000, 0, 0), 3));
    let e = w.ent(B);
    assert_eq!(e.vel_x_mm_s, -1850);
    assert_eq!(e.rotation_mrad, iatan2(e.vel_y_mm_s as i64, -1850));
    assert!(e.rotation_mrad.abs() > 1500, "heading points back into the park");
}

// ----------------------------------------------------------------------------------------
// Grid, neighbours and the scan
// ----------------------------------------------------------------------------------------

// @spec NC-ZOO-SIM-005, NC-ZOO-SIM-024
#[test]
fn neighbour_test_is_inclusive_at_exactly_cell_distance_on_every_axis() {
    // Equal velocities: alignment 0; separation 0 (d > R_SEP); the only neighbour term is
    // cohesion CELL * K_COH(0) / 65536 = 48 along the offset axis. P0 sits on a cell boundary in
    // z (11) and the offsets cross into the next cell on every axis.
    for axis in 0..3 {
        for (dist, coh) in [(CELL, 48i64), (CELL + 1, 0)] {
            let mut d = [0i32; 3];
            d[axis] = dist as i32;
            let w = one_tick(|w| {
                w.spawn(B, BOID, P0, (2000, 0, 0), 3);
                w.spawn(B + 1, BOID, off(P0, (d[0], d[1], d[2])), (2000, 0, 0), 3);
            });
            let mut dv = [0i64; 3];
            dv[axis] = coh;
            assert_moved(&w, B, P0, expect_boid_v(P0, (2000, 0, 0), (dv[0], dv[1], dv[2]), 0, B), &format!("axis {axis} distance {dist}"));
        }
    }
}

// @spec NC-ZOO-SIM-005
#[test]
fn the_neighbour_distance_is_three_dimensional() {
    // (0.7 CELL, 0, 0.7 CELL): d^2 = 0.98 CELL^2 -> neighbour; (0.8 CELL, 0, 0.8 CELL): d^2 =
    // 1.28 CELL^2 -> not a neighbour although both horizontal and vertical offsets are < CELL.
    let near = (734_003, 0, 734_003);
    let w = one_tick(|w| {
        w.spawn(B, BOID, P0, (2000, 0, 0), 3);
        w.spawn(B + 1, BOID, off(P0, near), (2000, 0, 0), 3);
    });
    // cohesion: 734003 * 3 / 65536 = 33.6 -> 33 on x and z.
    assert_moved(&w, B, P0, expect_boid_v(P0, (2000, 0, 0), (33, 0, 33), 0, B), "0.7 CELL");
    let far = (838_861, 0, 838_861);
    let w = one_tick(|w| {
        w.spawn(B, BOID, P0, (2000, 0, 0), 3);
        w.spawn(B + 1, BOID, off(P0, far), (2000, 0, 0), 3);
    });
    assert_moved(&w, B, P0, expect_boid_v(P0, (2000, 0, 0), (0, 0, 0), 0, B), "0.8 CELL");
}

// @spec NC-ZOO-SIM-005
#[test]
fn edge_cells_are_clamped_and_cells_outside_the_grid_are_skipped() {
    // East edge (raw cell 32 -> 31), ceiling (raw cell 16 -> 15), the west and south corners and
    // the floor: pairs exactly CELL apart across the clamped cells, compared with the reference.
    let wi = W as i32;
    let zm = Z_MAX as i32;
    let pairs: Vec<(V3, V3)> = vec![
        ((wi, 0, 6 << 20), (wi - (1 << 20), 0, 6 << 20)),
        ((-wi, 3 << 20, 6 << 20), (-wi + (1 << 20), 3 << 20, 6 << 20)),
        ((0, wi, 7 << 20), (0, wi - (1 << 20), 7 << 20)),
        ((5 << 20, -wi, 7 << 20), (5 << 20, -wi + (1 << 20), 7 << 20)),
        ((-5 << 20, 2 << 20, zm), (-5 << 20, 2 << 20, zm - (1 << 20))),
        ((-wi, -wi, zm), (-wi + (1 << 20), -wi, zm)),
        ((wi, wi, 9 << 20), (wi, wi - (1 << 20), 9 << 20)),
    ];
    for (n, (a, b)) in pairs.into_iter().enumerate() {
        let mut m = Mirror::new(128);
        let mut w = World::new(128);
        m.spawn(&mut w, B, BOID, 0, a, (-1500, 700, 100), 3);
        m.spawn(&mut w, B + 1, BOID, 0, b, (-1500, 700, 100), 3);
        m.step(&mut w, 3, &format!("edge pair {n}"));
    }
}

/// `n` boids in one cell, spread over the cell's lower corner region (cell (16, 25, 11)), all
/// within CELL of each other; `species(k)` is the species of the `k`-th.
fn clump_with(m: &mut Mirror, w: &mut World, n: u32, species: impl Fn(u32) -> u16) {
    for k in 0..n {
        let p = (50_000 + k as i32 * 20_000, (9 << 20) + 30_000 + (k as i32 * 37 % 20) * 10_000, (11 << 20) + 40_000 + (k as i32 * 13 % 17) * 9_000);
        m.spawn(w, B + k, BOID, species(k), p, (1000, 0, 0), 3);
    }
}
/// Forty boids in one cell, all of species 0.
fn clump(m: &mut Mirror, w: &mut World, n: u32) {
    clump_with(m, w, n, |_| 0);
}

/// The hits of entity `probe` in the table `es` as the reference scan finds them.
fn ref_hits(es: &[EntityState], probe: usize, grid_type: u16) -> Vec<usize> {
    let mut grid: Vec<Vec<u32>> = vec![Vec::new(); 32 * 32 * 16];
    for (k, e) in es.iter().enumerate() {
        if e.state_flags & ALIVE != 0 && e.entity_type == grid_type {
            grid[cell_index(e)].push(k as u32);
        }
    }
    scan(es, &grid, probe, 1, K_NBR, false, CELL * CELL)
}

// @spec NC-ZOO-SIM-005, NC-ZOO-SIM-012, NC-ZOO-SIM-024
#[test]
fn a_dense_clump_sample_depends_on_the_entity_alone_and_not_on_the_tick() {
    // 40 boids in one cell, all within CELL of each other: every probe has 39 candidates and
    // keeps the first 24 from the `(slot mod 40)`-th member of the cell's list, wrapping. The
    // sample is the same at every tick (a sample that rotated with the tick would give a dense bird a new
    // neighbour set every tick),
    // and the table matches the reference after the tick whatever the clock reads.
    let mut samples = std::collections::BTreeSet::new();
    for t0 in [0u64, 1, 2, 5, 8, 33, 100, 1337] {
        let mut w = World::new(256);
        w.ticks(t0);
        let mut m = Mirror::new(256);
        clump(&mut m, &mut w, 40);
        let hits = ref_hits(&m.0, B as usize, BOID);
        assert_eq!(hits.len(), 24, "a clump of 40 gives exactly K_NBR = 24 hits at t = {t0}");
        let dead = m.step(&mut w, 1, &format!("clump at t = {t0}"));
        assert!(dead.is_empty());
        let mut hs = hits;
        hs.sort_unstable();
        samples.insert(hs);
    }
    assert_eq!(samples.len(), 1, "the neighbour set of a boid in a clump must not change with t, saw {} distinct sets", samples.len());
    // The rule itself, spelled out: members of the cell are slots B..B+39 in ascending order; the
    // probe in slot B + k starts at list index (B + k) mod 40 and skips itself.
    let mut w = World::new(256);
    let mut m = Mirror::new(256);
    clump(&mut m, &mut w, 40);
    let mut distinct = std::collections::BTreeSet::new();
    for k in [0usize, 1, 5, 17, 39] {
        let probe = B as usize + k;
        let start = probe % 40;
        let want: Vec<usize> = (0..40).map(|j| B as usize + (start + j) % 40).filter(|&s| s != probe).take(24).collect();
        assert_eq!(ref_hits(&m.0, probe, BOID), want, "probe in slot {probe}");
        let mut sorted = want;
        sorted.sort_unstable();
        distinct.insert(sorted);
    }
    assert!(distinct.len() >= 4, "different members of a dense cell must see different samples, saw {} sets", distinct.len());
}

// @spec NC-ZOO-SIM-005, NC-ZOO-SIM-012
#[test]
fn the_scan_visits_the_27_block_positions_from_the_slot_modulo_27_wrapping() {
    // The probe sits exactly on the corner shared by 8 cells (cell block positions 0, 1, 3, 4, 9, 10,
    // 12 and 13 of its 3 x 3 x 3 block, 13 being its own); four boids in each of the other seven
    // cells and four more in its own are all within CELL: 32 candidates, 24 kept. Which 24 depends
    // on where the visit starts, `slot mod 27`, and on the in-cell start, `slot mod count`.
    let corner = (0i32, 0i32, 10i32 << 20);
    let occupied = [0usize, 1, 3, 4, 9, 10, 12, 13];
    for probe in [64u32, 70, 75, 80, 85, 90, 95] {
        let mut w = World::new(256);
        let mut m = Mirror::new(256);
        m.spawn(&mut w, probe, BOID, 0, corner, (1000, 0, 0), 3);
        let mut cells: Vec<Vec<u32>> = vec![Vec::new(); 27];
        for (rank, &pidx) in occupied.iter().enumerate() {
            // The block coordinates of the position: 0 is the cell below the corner (offset negative
            // on that axis), 1 the cell that holds the corner and the probe.
            let (bz, by, bx) = ((pidx / 9) as i32, ((pidx / 3) % 3) as i32, (pidx % 3) as i32);
            let sgn = |b: i32| if b == 0 { -1 } else { 1 };
            for j in 0..4u32 {
                let slot = 100 + 4 * rank as u32 + j;
                let o = 100_000 + 60_000 * j as i32;
                let p = (corner.0 + sgn(bx) * o, corner.1 + sgn(by) * o, corner.2 + sgn(bz) * o);
                m.spawn(&mut w, slot, BOID, 0, p, (1000 + 10 * rank as i32, 0, 0), 3);
                cells[pidx].push(slot);
            }
        }
        cells[13].push(probe);
        cells[13].sort_unstable();
        let start = probe as usize % 27;
        let mut want = Vec::new();
        'visit: for q in 0..27 {
            let list = &cells[(start + q) % 27];
            if list.is_empty() {
                continue;
            }
            let m_ = list.len();
            for k in 0..m_ {
                let j = list[(probe as usize % m_ + k) % m_];
                if j == probe {
                    continue;
                }
                want.push(j as usize);
                if want.len() == K_NBR {
                    break 'visit;
                }
            }
        }
        assert_eq!(want.len(), 24, "probe {probe}");
        assert_eq!(ref_hits(&m.0, probe as usize, BOID), want, "probe {probe} starts at block position {start}");
        m.step(&mut w, 2, &format!("block scan, probe {probe}"));
    }
}

// @spec NC-ZOO-SIM-005
#[test]
fn candidates_out_of_range_are_skipped_without_counting_toward_the_24() {
    // A probe in the upper corner of its cell with 12 boids in the opposite lower corner (same
    // cell, farther than CELL away: they are skipped, not counted) and 30 close boids.
    for t0 in [0u64, 1, 5, 11] {
        let mut w = World::new(256);
        w.ticks(t0);
        let mut m = Mirror::new(256);
        let base = (0, 9 << 20, 11 << 20);
        let top = off(base, ((1 << 20) - 1000, (1 << 20) - 1000, (1 << 20) - 1000));
        for k in 0..12u32 {
            m.spawn(&mut w, B + k, BOID, 0, off(base, (1000 + k as i32 * 500, 1000, 1000)), (1000, 0, 0), 3);
        }
        for k in 0..30u32 {
            m.spawn(&mut w, B + 12 + k, BOID, 0, off(top, (-(k as i32) * 7_000, -((k as i32 * 3) % 11) * 5_000, -((k as i32 * 5) % 7) * 6_000)), (1000, 0, 0), 3);
        }
        m.step(&mut w, 1, &format!("far candidates at t = {t0}"));
    }
}

// @spec NC-ZOO-SIM-005, NC-ZOO-SIM-008, NC-ZOO-SIM-012
#[test]
fn a_predator_surrounded_by_100_boids_steers_by_64_of_them_from_a_start_of_its_own() {
    // 100 boids within 2.5 m of a hunter: it hunts the first 64 met by its 2197-position scan, which
    // starts at `slot mod 2197` and, within a cell, at `slot mod count`; the set is the same at
    // every tick and the table matches the reference at each.
    let mut sets = std::collections::BTreeSet::new();
    for t0 in 0..6u64 {
        let mut w = World::new(256);
        w.ticks(t0);
        let mut m = Mirror::new(256);
        let mut rng = nc_datagen::SplitMix64::new(0x5052_4559);
        let c = P0;
        for k in 0..100u32 {
            let d = (rnd(&mut rng, -2_500_000, 2_500_000), rnd(&mut rng, -2_500_000, 2_500_000), rnd(&mut rng, -2_000_000, 2_000_000));
            m.spawn(&mut w, B + k, BOID, 0, off(c, d), (800, 0, 0), 3);
        }
        m.spawn(&mut w, B + 100, PREDATOR, 0, c, (1200, 0, 0), 1);
        let hits = {
            let mut grid: Vec<Vec<u32>> = vec![Vec::new(); 32 * 32 * 16];
            for (k, e) in m.0.iter().enumerate() {
                if e.state_flags & ALIVE != 0 && e.entity_type == BOID {
                    grid[cell_index(e)].push(k as u32);
                }
            }
            scan(&m.0, &grid, (B + 100) as usize, 6, K_PREY, true, R_HUNT * R_HUNT)
        };
        assert_eq!(hits.len(), 64, "all 100 boids lie inside R_HUNT; the scan stops at the 64th");
        sets.insert(hits);
        m.step(&mut w, 1, &format!("predator prey scan at t = {t0}"));
    }
    assert_eq!(sets.len(), 1, "the prey set of a predator depends on the predator alone");
}

// ----------------------------------------------------------------------------------------
// Per-term pins (hand-computed; one entity at the calm point P0)
// ----------------------------------------------------------------------------------------

// @spec NC-ZOO-SIM-006, NC-ZOO-SIM-024
#[test]
fn cohesion_and_alignment_use_truncating_means_and_the_mood_gains_at_t_0() {
    // Probe v = (2000, 100, -100); N1 at +(300000, -200000, 100000) v = (1001, -2, 5);
    // N2 at +(-250001, 150000, 100001) v = (1000, -3, 6). Both are in (R_SEP, CELL].
    // Sum p / 2 - p per component (truncating): (24999, -25000, 100000) -> * 3 / 65536 = (1, -1, 4).
    // Sum v / 2 - v = (1000 - 2000, -2 - 100, 5 + 100) = (-1000, -102, 105) -> * 32 / 1024 = (-31, -3, 3).
    let v = (2000, 100, -100);
    let w = one_tick(|w| {
        w.spawn(B, BOID, P0, v, 3);
        w.spawn(B + 1, BOID, off(P0, (300_000, -200_000, 100_000)), (1001, -2, 5), 3);
        w.spawn(B + 2, BOID, off(P0, (-250_001, 150_000, 100_001)), (1000, -3, 6), 3);
    });
    assert_moved(&w, B, P0, expect_boid_v(P0, v, (1 - 31, -1 - 3, 4 + 3), 0, B), "cohesion + alignment");
}

// @spec NC-ZOO-SIM-025
#[test]
fn separation_pushes_apart_in_three_dimensions_with_truncating_division() {
    // Neighbour 200000 along +x: sep = (-200000 * (262144 - 200000)) / 200000 = -62144,
    // * K_SEP(0) = 40 / 65536 = -37.9 -> -37; cohesion 200000 * 3 / 65536 = 9; alignment 0.
    let v = (2000, 0, 0);
    let w = one_tick(|w| {
        w.spawn(B, BOID, P0, v, 3);
        w.spawn(B + 1, BOID, off(P0, (200_000, 0, 0)), v, 3);
    });
    assert_moved(&w, B, P0, expect_boid_v(P0, v, (9 - 37, 0, 0), 0, B), "neighbour on +x");
    // Neighbour 200000 below: the push is vertical, +62144 * 40 / 65536 = +37; cohesion -9.
    let w = one_tick(|w| {
        w.spawn(B, BOID, P0, v, 3);
        w.spawn(B + 1, BOID, off(P0, (0, 0, -200_000)), v, 3);
    });
    assert_moved(&w, B, P0, expect_boid_v(P0, v, (0, 0, -9 + 37), 0, B), "neighbour below");
    // A mixed offset (120000, -90000, 100000): d = 180277, sep = (-54494, 40870, -45411) ->
    // (-33, 24, -27); cohesion (5, -4, 4).
    let w = one_tick(|w| {
        w.spawn(B, BOID, P0, v, 3);
        w.spawn(B + 1, BOID, off(P0, (120_000, -90_000, 100_000)), v, 3);
    });
    assert_moved(&w, B, P0, expect_boid_v(P0, v, (5 - 33, -4 + 24, 4 - 27), 0, B), "mixed offset");
}

// @spec NC-ZOO-SIM-025, NC-ZOO-SIM-006
#[test]
fn coincident_neighbours_repel_by_r_sep_along_x_and_the_steering_delta_clamps_to_150() {
    // d = 0 contributes (R_SEP, 0, 0): 262144 * K_SEP / 65536 = 4 K_SEP, i.e. 160 at t = 0 and 512 at
    // the peak of the mood (K_SEP(2101) = 128). Either way the sum with wander (at most 40 in
    // magnitude), the breeze and the speed control is clamped as a whole to DV_MAX = 150 in x at
    // the peak, and the whole table agrees with the clamped expectation at t = 0.
    let v = (2000, 0, 0);
    for t0 in [0u64, 2101] {
        let w = run_at(t0, |w| {
            w.spawn(B, BOID, P0, v, 3);
            w.spawn(B + 1, BOID, P0, v, 3);
        });
        let ksep = r_k_sep(t0);
        for slot in [B, B + 1] {
            assert_moved(&w, slot, P0, expect_boid_v_clamped(P0, v, (4 * ksep, 0, 0), t0, slot), &format!("coincident at t = {t0}"));
            assert!(w.ent(slot).vel_x_mm_s as i64 > 2000 + 100, "pushed along +x at t = {t0}");
        }
        if t0 == 2101 {
            assert_eq!(ksep, 128);
            assert_eq!(w.ent(B).vel_x_mm_s, 2000 + 150, "the delta clamps to DV_MAX");
        }
    }
}

// @spec NC-ZOO-SIM-025
#[test]
fn separation_acts_strictly_inside_r_sep() {
    let v = (2000, 0, 0);
    // d == R_SEP: no separation, cohesion only: 262144 * 3 / 65536 = 12.
    let w = one_tick(|w| {
        w.spawn(B, BOID, P0, v, 3);
        w.spawn(B + 1, BOID, off(P0, (R_SEP as i32, 0, 0)), v, 3);
    });
    assert_moved(&w, B, P0, expect_boid_v(P0, v, (12, 0, 0), 0, B), "d == R_SEP");
}

// @spec NC-ZOO-SIM-026
#[test]
fn flee_acts_strictly_inside_r_flee_in_three_dimensions() {
    let v = (2000, 0, 0);
    // Predator 3.1 m below: (p - q) = (0, 0, 3100000); flee_z = 3100000 * (3145728 - 3100000) / 3145728
    // = 45060; * 64 / 65536 = 44.0 -> 44. (The push peaks at 768 half-way out; near the edge of
    // R_FLEE it stays inside the 150 clamp, where it can be pinned exactly.)
    let w = one_tick(|w| {
        w.spawn(B, BOID, P0, v, 3);
        w.spawn(B + 1, PREDATOR, off(P0, (0, 0, -3_100_000)), (1200, 0, 0), 1);
    });
    assert_moved(&w, B, P0, expect_boid_v(P0, v, (0, 0, 44), 0, B), "predator below");
    // Predator at 3120000 on +x: flee_x = -3120000 * 25728 / 3145728 = -25516 -> * 64 / 65536 = -24.9 -> -24.
    let w = one_tick(|w| {
        w.spawn(B, BOID, P0, v, 3);
        w.spawn(B + 1, PREDATOR, off(P0, (3_120_000, 0, 0)), (1200, 0, 0), 1);
    });
    assert_moved(&w, B, P0, expect_boid_v(P0, v, (-24, 0, 0), 0, B), "predator on +x");
    // Mixed: predator at (-2000000, 1500000, -1800000): d = 3080584, flee = (41418, -31063, 37276) -> (40, -30, 36).
    let w = one_tick(|w| {
        w.spawn(B, BOID, P0, v, 3);
        w.spawn(B + 1, PREDATOR, off(P0, (-2_000_000, 1_500_000, -1_800_000)), (1200, 0, 0), 1);
    });
    assert_moved(&w, B, P0, expect_boid_v(P0, v, (40, -30, 36), 0, B), "mixed");
    // The harrier scatters birds exactly like a hunter does (a bird flees both species).
    let w = one_tick(|w| {
        w.spawn(B, BOID, P0, v, 3);
        w.spawn_a(B + 1, PREDATOR, 1, off(P0, (-2_000_000, 1_500_000, -1_800_000)), (1200, 0, 0), 1);
    });
    assert_moved(&w, B, P0, expect_boid_v(P0, v, (40, -30, 36), 0, B), "harrier");
    // d == R_FLEE: outside.
    let w = one_tick(|w| {
        w.spawn(B, BOID, P0, v, 3);
        w.spawn(B + 1, PREDATOR, off(P0, (R_FLEE as i32, 0, 0)), (1200, 0, 0), 1);
    });
    assert_moved(&w, B, P0, expect_boid_v(P0, v, (0, 0, 0), 0, B), "d == R_FLEE");
}

/// A tree on the horizontal axis of `p`, `2_981_888` µm toward the centre, at the altitude of `p`:
/// its canopy pushes `p` away with `163840 * 320 / 65536 = +800` (hand-computed: `(R_TREE - d)`
/// with `d = 2_981_888` is exactly `163_840`), which nearly cancels the home term and so lets the
/// wall term be seen under the `DV_MAX` clamp.
fn counterweight(w: &mut World, p: V3, axis: usize, sign: i32) {
    let mut t = [p.0, p.1, p.2];
    t[axis] -= sign * 2_981_888;
    w.spawn(0, TREE, (t[0], t[1], t[2]), (0, 0, 0), 1);
}

// @spec NC-ZOO-SIM-027, NC-ZOO-SIM-006
#[test]
fn horizontal_wall_term_pushes_inside_e_with_truncation_for_boids() {
    // E = W - MARGIN = 14680064. 100000 beyond E: (E - p) * 32 / 65536 = -48.8 -> -48 (and +48
    // beyond -E). The home term there is about -780 and the wall's -48 adds to it, so a single
    // boid would sit under the DV_MAX clamp; a tree 2981888 µm inside adds +800 (see `counterweight`)
    // and leaves the sum within the clamp. Hand-computed per axis: wall (-48 | +48), tree (+800 | -800).
    let e = (W - MARGIN) as i32;
    let zc = Z_CRUISE as i32;
    let cases: [(V3, usize, i32, D3); 4] = [
        ((e + 100_000, 0, zc), 0, 1, (-48 + 800, 0, 0)),
        ((-e - 100_000, 0, zc), 0, -1, (48 - 800, 0, 0)),
        ((0, e + 100_000, zc), 1, 1, (0, -48 + 800, 0)),
        ((0, -e - 100_000, zc), 1, -1, (0, 48 - 800, 0)),
    ];
    for (p, axis, sign, extra) in cases {
        let v = (1600, 0, 0);
        let w = one_tick(|w| {
            counterweight(w, p, axis, sign);
            w.spawn(B, BOID, p, v, 3);
        });
        let e_ = w.ent(B);
        assert_eq!(vel_of(&e_), expect_boid_v(p, v, extra, 0, B), "p = {p:?}");
    }
    // At exactly E the wall term is zero, and one micrometer beyond it the truncated quotient is
    // still zero: only the tree (+800) and the home term (-768 at E) remain.
    for x in [e, e + 1] {
        let p = (x, 0, zc);
        let v = (1600, 0, 0);
        let w = one_tick(|w| {
            counterweight(w, p, 0, 1);
            w.spawn(B, BOID, p, v, 3);
        });
        assert_eq!(vel_of(&w.ent(B)), expect_boid_v(p, v, (800, 0, 0), 0, B), "x = {x}");
    }
}

// @spec NC-ZOO-SIM-027, NC-ZOO-SIM-008
#[test]
fn horizontal_wall_term_applies_to_predators_as_well() {
    let e = (W - MARGIN) as i32;
    let zc = Z_CRUISE as i32;
    let cases: [(V3, usize, i32, D3); 4] = [
        ((e + 100_000, 0, zc), 0, 1, (-48 + 800, 0, 0)),
        ((-e - 100_000, 0, zc), 0, -1, (48 - 800, 0, 0)),
        ((0, e + 100_000, zc), 1, 1, (0, -48 + 800, 0)),
        ((0, -e - 100_000, zc), 1, -1, (0, 48 - 800, 0)),
    ];
    for (p, axis, sign, extra) in cases {
        let v = (2000, 0, 0);
        let w = one_tick(|w| {
            counterweight(w, p, axis, sign);
            w.spawn(B, PREDATOR, p, v, 1);
        });
        assert_eq!(vel_of(&w.ent(B)), expect_pred_v(p, v, extra, 0, B), "predator at {p:?}");
    }
}

// @spec NC-ZOO-SIM-019
#[test]
fn ground_cruise_and_ceiling_terms_for_predators() {
    let v = (2000, 0, 0);
    // FLAT = (R_HOME, 0): flat ground (ground = 0) with a zero home term, so the vertical terms stand alone.
    let pzs = |z: i32| (FLAT.0, FLAT.1, z);
    // Near the ground the push saturates the 150 clamp: 2000000 above flat ground the ground term
    // (2097152 - 2000000) * 96 / 65536 = 142.3 -> 142 and the cruise term (11534336 - 2000000) / 65536
    // = 145.5 -> 145 add to 287; the clamp keeps dv_z = +150, so v'_z = 150.
    let w = one_tick(|w| w.spawn(B, PREDATOR, pzs(2_000_000), v, 1));
    assert_eq!(w.ent(B).vel_z_mm_s, 150, "clamped");
    assert_moved(&w, B, pzs(2_000_000), expect_pred_v_clamped(pzs(2_000_000), v, (0, 0, 142 + 145), 0, B), "ground + cruise, saturated");
    // Just under the margin the ground term is small and the sum stays inside the clamp, where it
    // can be pinned exactly. The slot is picked for a wander that keeps it there.
    let slot = slot_where(0, false, |w| (-30..=-5).contains(&w.2));
    // Strict: 3000 below the margin: (3000 * 96) / 65536 = 4.4 -> 4; cruise (11534336 - 2094152) / 65536 = 144.05 -> 144.
    let z = (Z_MARGIN - 3000) as i32;
    let w = one_tick(|w| w.spawn(slot, PREDATOR, pzs(z), v, 1));
    assert_moved(&w, slot, pzs(z), expect_pred_v(pzs(z), v, (0, 0, 4 + 144), 0, slot), "just below the margin");
    // At the margin exactly the ground term is 0: cruise (11534336 - 2097152) / 65536 = 144 exactly.
    let z = Z_MARGIN as i32;
    let w = one_tick(|w| w.spawn(slot, PREDATOR, pzs(z), v, 1));
    assert_moved(&w, slot, pzs(z), expect_pred_v(pzs(z), v, (0, 0, 144), 0, slot), "at the margin");
    // Over the summit the margin is measured from the hill: ground(0, 0) = 4194304, so 2000 below
    // (ground + margin) = 6291456 is z = 6289456: ground (2000 * 96) / 65536 = 2.9 -> 2; cruise
    // (11534336 - 6289456) / 65536 = 80.03 -> 80. Measured from flat ground there would be no ground term.
    let z = 6_289_456;
    let w = one_tick(|w| w.spawn(slot, PREDATOR, (0, 0, z), v, 1));
    assert_moved(&w, slot, (0, 0, z), expect_pred_v((0, 0, z), v, (0, 0, 2 + 80), 0, slot), "summit");
    // Cruise alone, below and above: (3 * 2^20) * 1 / 65536 = +48 and (-2^20) * 1 / 65536 = -16.
    for (dz, c) in [(-(3 << 20), 48i64), (1 << 20, -16)] {
        let p = off(P0, (0, 0, dz));
        let w = one_tick(|w| w.spawn(B, PREDATOR, p, v, 1));
        assert_moved(&w, B, p, expect_pred_v(p, v, (0, 0, c), 0, B), &format!("cruise dz = {dz}"));
    }
    // A harrier cruises at the same altitude as a hunter (Z_CRUISE_S[0]), not at a species altitude.
    let p = off(P0, (0, 0, -(3 << 20)));
    let w = one_tick(|w| w.spawn_a(B, PREDATOR, 1, p, v, 1));
    assert_moved(&w, B, p, expect_pred_v(p, v, (0, 0, 48), 0, B), "harrier cruise");
    // Ceiling wall: 100000 above Z_MAX - MARGIN: wall -48.8 -> -48, cruise (11534336 - 14780064) / 65536 = -49.5 -> -49.
    let z = (Z_MAX - MARGIN) as i32 + 100_000;
    let w = one_tick(|w| w.spawn(B, PREDATOR, pzs(z), v, 1));
    assert_moved(&w, B, pzs(z), expect_pred_v(pzs(z), v, (0, 0, -48 - 49), 0, B), "ceiling");
    // At Z_MAX - MARGIN: no wall term, cruise (11534336 - 14680064) / 65536 = -48 exactly.
    let z = (Z_MAX - MARGIN) as i32;
    let w = one_tick(|w| w.spawn(B, PREDATOR, pzs(z), v, 1));
    assert_moved(&w, B, pzs(z), expect_pred_v(pzs(z), v, (0, 0, -48), 0, B), "at Z_MAX - MARGIN: no wall term");
}

// @spec NC-ZOO-SIM-019
#[test]
fn cruise_and_the_ceiling_pull_a_boid_toward_the_cruise_altitude() {
    // 2^20 above the cruise altitude: cruise (Z_CRUISE - p_z) * 1 / 65536 = -16.
    let v = (2000, 0, 0);
    let p = off(P0, (0, 0, 1 << 20));
    let w = one_tick(|w| w.spawn(B, BOID, p, v, 3));
    assert_moved(&w, B, p, expect_boid_v(p, v, (0, 0, -16), 0, B), "above cruise");
    // Ceiling wall on a boid: 100000 above Z_MAX - MARGIN: wall -48, cruise -49.
    let p = (0, 0, (Z_MAX - MARGIN) as i32 + 100_000);
    let w = one_tick(|w| w.spawn(B, BOID, p, v, 3));
    assert_moved(&w, B, p, expect_boid_v(p, v, (0, 0, -48 - 49), 0, B), "boid ceiling");
}

// @spec NC-ZOO-SIM-020, NC-ZOO-SIM-006
#[test]
fn the_breeze_pushes_a_boid_by_the_hand_computed_field_of_position_and_tick() {
    // A boid at speed 1600 (no speed control, no lift) inside R_HOME, at Z_CRUISE, alone: wander plus
    // the breeze only. (t, p, breeze): hand-computed in `rules.rs` (the gust level multiplies the
    // field: 512 at t = 0, 784 at 1201, 1424 at 5000, 580 at 300, 1534 at 4500); here through the whole tick.
    let zc = Z_CRUISE as i32;
    let cases: [(u64, V3, D3); 6] = [
        (0, (0, 0, zc), (0, 20, 0)),
        (1201, (0, 0, zc), (0, 0, -8)),
        (5000, (-3 << 20, 5 << 20, zc), (-54, -1, -19)),
        (300, (-6 << 20, 2 << 20, zc), (0, -20, -6)),
        (5000, (5 << 20, -6 << 20, zc), (29, -1, 11)),
        (4500, (2 << 20, -2 << 20, zc), (1, 55, 29)),
    ];
    for (t0, p, br) in cases {
        let v = (1600, 0, 0);
        let w = run_at(t0, |w| w.spawn(B, BOID, p, v, 3));
        assert_moved(&w, B, p, expect_v(v, br, t0, B, V_MIN, V_MAX), &format!("breeze at t = {t0}, p = {p:?}"));
    }
}

// @spec NC-ZOO-SIM-028, NC-ZOO-SIM-006
#[test]
fn the_home_term_pulls_boids_and_predators_toward_the_summit_axis_outside_r_home() {
    let zc = Z_CRUISE as i32;
    // (p, home, breeze at t = 0): hand-computed in `rules.rs`; just outside R_HOME the pull is small
    // enough for the sums to stay inside the 150 clamp: 600000 beyond the circle gives
    // 600000 * 8 / 65536 = 73.2 -> 73 inward, 700000 beyond gives 85.4 -> 85.
    let cases: [(V3, D3, D3); 3] = [
        (((8 << 20) + 600_000, 0, zc), (-73, 0, 0), (0, 18, -2)),
        ((0, (8 << 20) + 700_000, zc), (0, -85, 0), (9, 20, -2)),
        ((-6_200_000, 6_200_000, zc), (32, -32, 0), (-19, 0, 0)),
    ];
    for (p, home, br) in cases {
        let v = (1600, 0, 0);
        let w = one_tick(|w| w.spawn(B, BOID, p, v, 3));
        let dv = add3(home, br);
        assert_moved(&w, B, p, expect_v(v, dv, 0, B, V_MIN, V_MAX), &format!("boid home at {p:?}"));
        // A predator takes the home term too, without the breeze.
        let v = (2000, 0, 0);
        let w = one_tick(|w| w.spawn(B, PREDATOR, p, v, 1));
        assert_moved(&w, B, p, expect_v(v, home, 0, B, VP_MIN, VP_MAX), &format!("predator home at {p:?}"));
    }
    // Far out the pull (10 m: -256) saturates the clamp: dv_x = -150 whatever the wander.
    let p = (10 << 20, 0, zc);
    let w = one_tick(|w| w.spawn(B, BOID, p, (1600, 0, 0), 3));
    assert_eq!(w.ent(B).vel_x_mm_s, 1600 - 150);
    // Exactly R_HOME from the axis is inside: the home term is zero (the predator has no breeze).
    let p = (R_HOME as i32, 0, zc);
    let v = (2000, 0, 0);
    let w = one_tick(|w| w.spawn(B, PREDATOR, p, v, 1));
    assert_moved(&w, B, p, expect_v(v, (0, 0, 0), 0, B, VP_MIN, VP_MAX), "predator at R_HOME");
}

// @spec NC-ZOO-SIM-029, NC-ZOO-SIM-006
#[test]
fn speed_control_relaxes_a_boid_toward_v_cruise_and_leaves_a_predator_alone() {
    // At P0, t = 0 the breeze is (0, 20, 0); hand-computed speed control in `rules.rs`:
    // (1000, 0, 0) -> (14, 0, 0), (2000, 0, 0) -> (-9, 0, 0), (-2000, 1000, 500) -> (14, -7, -3), (1600, 0, 0) -> 0;
    // the lift term, vertical, is (48 sigma) / 1600 - 48 = -18, 12, 20 and 0 at those speeds.
    for (v, sc, lift) in [((1000, 0, 0), (14, 0, 0), -18), ((2000, 0, 0), (-9, 0, 0), 12), ((-2000, 1000, 500), (14, -7, -3), 20), ((1600, 0, 0), (0, 0, 0), 0)] {
        let w = one_tick(|w| w.spawn(B, BOID, P0, v, 3));
        assert_moved(&w, B, P0, expect_v(v, add3(sc, (0, 20, lift)), 0, B, V_MIN, V_MAX), &format!("boid v = {v:?}"));
    }
    // A predator at the same speeds gets neither term: wander only.
    for v in [(1000, 0, 0), (2000, 0, 0), (-2000, 1000, 500)] {
        let w = one_tick(|w| w.spawn(B, PREDATOR, P0, v, 1));
        assert_moved(&w, B, P0, expect_v(v, (0, 0, 0), 0, B, VP_MIN, VP_MAX), &format!("predator v = {v:?}"));
    }
}

// @spec NC-ZOO-SIM-006, NC-ZOO-SIM-008
#[test]
fn a_predator_has_no_breeze_speed_control_cohesion_or_flee_term() {
    // A second predator 400000 µm away, a boid beyond R_HUNT: the predator's steering is wander only
    // (the breeze would add (0, ~40, 0), the speed control (-25, 0, 0), flee up to ~190 away from the other predator).
    let p = off(P0, (1 << 20, 0, 0));
    let v = (2000, 0, 0);
    let w = one_tick(|w| {
        w.spawn(B, PREDATOR, p, v, 1);
        w.spawn(B + 1, PREDATOR, off(p, (0, 400_000, 0)), v, 1);
        w.spawn(B + 2, BOID, off(p, (0, 0, -(R_HUNT as i32) - 1000)), v, 3);
    });
    assert_moved(&w, B, p, expect_pred_v(p, v, (0, 0, 0), 0, B), "predator terms");
}

// @spec NC-ZOO-SIM-008
#[test]
fn predators_hunt_the_centroid_of_boids_strictly_inside_r_hunt_in_three_dimensions() {
    let v = (2000, 0, 0);
    // One boid at (262144, 0, 262143): dv_hunt = (262144, 0, 262143) * 24 / 65536 = (96, 0, 95).
    let w = one_tick(|w| {
        w.spawn(B + 1, PREDATOR, P0, v, 1);
        w.spawn(B, BOID, off(P0, (262_144, 0, 262_143)), (2000, 0, 0), 3);
    });
    assert_moved(&w, B + 1, P0, expect_pred_v(P0, v, (96, 0, 95), 0, B + 1), "hunt");
    // Two boids: the centroid is the truncated mean.
    let w = one_tick(|w| {
        w.spawn(B + 2, PREDATOR, P0, v, 1);
        w.spawn(B, BOID, off(P0, (400_001, 0, 0)), (2000, 0, 0), 3);
        w.spawn(B + 1, BOID, off(P0, (0, 300_000, -300_001)), (2000, 0, 0), 3);
    });
    // Sum p / 2 - p = (200000, 150000, -150000) (the odd units truncate toward zero) -> * 24 / 65536.
    assert_moved(&w, B + 2, P0, expect_pred_v(P0, v, (73, 54, -54), 0, B + 2), "centroid");
    // Boid at exactly R_HUNT (below the predator, in 3-D): not prey; one micrometer less: dv clamps to -600.
    let w = one_tick(|w| {
        w.spawn(B + 1, PREDATOR, P0, v, 1);
        w.spawn(B, BOID, off(P0, (0, 0, -(R_HUNT as i32))), (2000, 0, 0), 3);
    });
    assert_moved(&w, B + 1, P0, expect_pred_v(P0, v, (0, 0, 0), 0, B + 1), "d == R_HUNT");
    let w = one_tick(|w| {
        w.spawn(B + 1, PREDATOR, P0, v, 1);
        w.spawn(B, BOID, off(P0, (0, 0, -(R_HUNT as i32) + 1)), (2000, 0, 0), 3);
    });
    assert_moved(&w, B + 1, P0, expect_pred_v_clamped(P0, v, (0, 0, -2304), 0, B + 1), "d == R_HUNT - 1");
}

// @spec NC-ZOO-SIM-018, NC-ZOO-SIM-008
#[test]
fn a_predator_avoids_trees_like_a_boid() {
    let tree = off(P0, (3_135_000, 0, 0));
    let v = (2000, 0, 0);
    let w = one_tick(|w| {
        w.spawn(0, TREE, tree, (0, 0, 0), 1);
        w.spawn(B, PREDATOR, P0, v, 1);
    });
    assert_moved(&w, B, P0, expect_pred_v(P0, v, (-52, 0, 0), 0, B), "predator canopy");
    // A harrier avoids them too.
    let w = one_tick(|w| {
        w.spawn(0, TREE, tree, (0, 0, 0), 1);
        w.spawn_a(B, PREDATOR, 1, P0, v, 1);
    });
    assert_moved(&w, B, P0, expect_pred_v(P0, v, (-52, 0, 0), 0, B), "harrier canopy");
}

// @spec NC-ZOO-SIM-007
#[test]
fn speed_is_clamped_in_three_dimensions_to_the_type_maximum() {
    for (et, max) in [(BOID, V_MAX), (PREDATOR, VP_MAX), (BUG, VB_MAX)] {
        for v in [(7000, 7000, 0), (-7000, 7000, 3000), (0, 0, 7200), (0, 0, -7200), (4000, 4000, 4000)] {
            let w = one_tick(|w| {
                w.spawn(B, et, P0, (0, 0, 0), 1);
                w.put(Cmd::set_vel(B, v));
            });
            let e = w.ent(B);
            let s = speed(&e);
            assert!(s <= (max + 1) as f64 && s >= (max - 3) as f64, "type {et} v {v:?}: speed {s}");
            assert!([e.vel_x_mm_s, e.vel_y_mm_s, e.vel_z_mm_s].iter().all(|c| c.abs() as i64 <= max));
        }
    }
}

// @spec NC-ZOO-SIM-007
#[test]
fn slow_entities_are_raised_to_the_minimum_speed_and_exact_values_follow_the_formula() {
    // A bug's minimum is small beside its wander (80) and its speed control (25 at 100 mm/s), so the
    // slot is picked for a wander that leaves it under VB_MIN before the clamp.
    let calm_bug = slot_where(0, true, |w| {
        let br = r_breeze(0, [PB.0 as i64, PB.1 as i64, PB.2 as i64]);
        [(100i64, 0i64, 0i64), (0, 0, 60), (-50, 40, 30)].iter().all(|&v| {
            let sc = r_speed([v.0, v.1, v.2], 500);
            let n = [v.0 + sc[0] + br[0] / 2 + w.0, v.1 + sc[1] + br[1] / 2 + w.1, v.2 + sc[2] + br[2] / 2 + w.2];
            n[0] * n[0] + n[1] * n[1] + n[2] * n[2] < 140 * 140
        })
    });
    for (et, min) in [(BOID, V_MIN), (PREDATOR, VP_MIN), (BUG, VB_MIN)] {
        for v in [(100, 0, 0), (0, 0, 60), (-50, 40, 30)] {
            let (p, slot) = if et == BUG { (PB, calm_bug) } else { (P0, B) };
            let w = one_tick(|w| w.spawn(slot, et, p, v, 1));
            let want = match et {
                BOID => expect_boid_v(p, v, (0, 0, 0), 0, slot),
                PREDATOR => expect_pred_v(p, v, (0, 0, 0), 0, slot),
                _ => expect_bug_v(p, v, (0, 0, 0), 0, slot, 0),
            };
            assert_moved(&w, slot, p, want, &format!("type {et} v {v:?}"));
            let s = speed(&w.ent(slot));
            assert!((min - 3) as f64 <= s && s <= min as f64 * 1.02, "type {et} speed {s}");
        }
    }
}

/// A slot and a velocity `v` for which an entity at its calm point steers to exactly zero at tick 0:
/// `v + u + speed_control(v, cruise) [+ lift(v) on z] == 0`, `u` being the slot's wander plus
/// `ambient` (the breeze, halved for a bug). The velocity is searched around the solution of the
/// continuous model (speed `sigma` along `-u`, `sigma * (1 - g) = |u + lift| - cruise * g` with
/// `g = K_SPEED / 1024`), which exists when `|u + lift| > cruise * g`. `lift_cruise` is the bird's
/// reference speed for the lift term, `None` for a bug.
fn cancelling_velocity(wander: impl Fn(u32) -> (i64, i64, i64), ambient: [i64; 3], cruise: i64, lift_cruise: Option<i64>) -> (u32, [i64; 3]) {
    let g = K_SPEED as f64 / 1024.0;
    for slot in B..B + 190 {
        let wd = wander(slot);
        let u0 = [wd.0 + ambient[0], wd.1 + ambient[1], wd.2 + ambient[2]];
        let (mut sigma, mut guess, mut reachable) = (0.0f64, [0.0f64; 3], true);
        for _ in 0..4 {
            let lift = lift_cruise.map_or(0.0, |c| (G_LIFT as f64 * sigma) / c as f64 - G_LIFT as f64);
            let ut = [u0[0] as f64, u0[1] as f64, u0[2] as f64 + lift];
            let un = (ut[0] * ut[0] + ut[1] * ut[1] + ut[2] * ut[2]).sqrt();
            if un <= cruise as f64 * g {
                reachable = false;
                break;
            }
            sigma = (un - cruise as f64 * g) / (1.0 - g);
            guess = ut.map(|c| -c * sigma / un);
        }
        if !reachable {
            continue;
        }
        let c = guess.map(|x| x.round() as i64);
        for dx in -5..=5i64 {
            for dy in -5..=5i64 {
                for dz in -5..=5i64 {
                    let v = [c[0] + dx, c[1] + dy, c[2] + dz];
                    let sc = r_speed(v, cruise);
                    let lift = lift_cruise.map_or(0, |cr| r_lift(v, cr));
                    if v[0] + u0[0] + sc[0] == 0 && v[1] + u0[1] + sc[1] == 0 && v[2] + u0[2] + sc[2] + lift == 0 {
                        return (slot, v);
                    }
                }
            }
        }
    }
    panic!("some slot has an exactly cancelling velocity");
}

// @spec NC-ZOO-SIM-007
#[test]
fn zero_speed_falls_back_to_the_type_minimum_along_x() {
    // Predator: v + wander == 0 in all three components (no other term at P0): the speed clamp sees s^2 = 0.
    let slot = B + 3;
    let wd = wnd(0, slot);
    let w = one_tick(|w| w.spawn(slot, PREDATOR, P0, (-wd.0 as i32, -wd.1 as i32, -wd.2 as i32), 1));
    let e = w.ent(slot);
    assert_eq!(vel_of(&e), (VP_MIN, 0, 0), "predator");
    assert_eq!(pos_of(&e), (P0.0 as i64 + VP_MIN * 50, P0.1 as i64, P0.2 as i64));
    // Boid: the breeze, the speed control (a slow bird is pulled toward its cruise speed by up to
    // 1600 * 24 / 1024 = 37 per tick) and the lift (-48 at rest) also act, so v is searched for an exact
    // cancellation v + u + speed_control(v) + lift(v) == 0 at some slot of tick 0.
    let br = r_breeze(0, [P0.0 as i64, P0.1 as i64, P0.2 as i64]);
    let (slot, v) = cancelling_velocity(|s| wnd(0, s), br, 1600, Some(1600));
    let w = one_tick(|w| w.spawn(slot, BOID, P0, (v[0] as i32, v[1] as i32, v[2] as i32), 1));
    let e = w.ent(slot);
    assert_eq!(vel_of(&e), (V_MIN, 0, 0), "boid with v = {v:?} at slot {slot}");
    assert_eq!(pos_of(&e), (P0.0 as i64 + V_MIN * 50, P0.1 as i64, P0.2 as i64));
    // Bug: the same search at its calm point, against its wander (A = 80), half the breeze and the
    // speed control toward V_BUG_S[0] = 500, with no lift: the clamp makes the zero (VB_MIN, 0, 0).
    let br = r_breeze(0, [PB.0 as i64, PB.1 as i64, PB.2 as i64]);
    let (slot, v) = cancelling_velocity(|s| wnd_bug(0, s), [br[0] / 2, br[1] / 2, br[2] / 2], 500, None);
    let w = one_tick(|w| w.spawn(slot, BUG, PB, (v[0] as i32, v[1] as i32, v[2] as i32), 1));
    let e = w.ent(slot);
    assert_eq!(vel_of(&e), (VB_MIN, 0, 0), "bug with v = {v:?} at slot {slot}");
    assert_eq!(pos_of(&e), (PB.0 as i64 + VB_MIN * 50, PB.1 as i64, PB.2 as i64));
}

// ----------------------------------------------------------------------------------------
// Species, lift, bugs and the harrier
// ----------------------------------------------------------------------------------------

// @spec NC-ZOO-SIM-024, NC-ZOO-SIM-005
#[test]
fn cohesion_and_alignment_read_neighbours_of_the_boids_own_species_only() {
    let v = (2000, 100, -100);
    // A neighbour of another species at (300000, 0, 0): a hit (past R_SEP, inside CELL) that feeds
    // neither cohesion nor alignment.
    for other in [1u16, 2, 3] {
        let w = one_tick(|w| {
            w.spawn(B, BOID, P0, v, 3);
            w.spawn_a(B + 1, BOID, other, off(P0, (300_000, 0, 0)), (1000, 0, 0), 3);
        });
        assert_moved(&w, B, P0, expect_boid_v(P0, v, (0, 0, 0), 0, B), &format!("species 0 beside species {other}"));
    }
    // Two neighbours: only the one of the boid's own species counts (n_s = 1).
    // N1 at +(300000, -200000, 100000) v = (1001, -2, 5): cohesion (900000, -600000, 300000) / 65536 =
    // (13, -9, 4); alignment (1001 - 2000, -2 - 100, 5 + 100) * 32 / 1024 = (-31, -3, 3).
    // N2 (another species) at (-250001, 150000, 100001) v = (1000, -3, 6) adds nothing.
    for other in [1u16, 3] {
        let w = one_tick(|w| {
            w.spawn(B, BOID, P0, v, 3);
            w.spawn(B + 1, BOID, off(P0, (300_000, -200_000, 100_000)), (1001, -2, 5), 3);
            w.spawn_a(B + 2, BOID, other, off(P0, (-250_001, 150_000, 100_001)), (1000, -3, 6), 3);
        });
        assert_moved(&w, B, P0, expect_boid_v(P0, v, (13 - 31, -9 - 3, 4 + 3), 0, B), &format!("mixed neighbours, other species {other}"));
    }
}

// @spec NC-ZOO-SIM-025
#[test]
fn separation_pushes_apart_from_the_neighbours_of_every_species() {
    // A neighbour 200000 along +x: separation -37 whatever its species; cohesion +9 only when it is
    // of the boid's own species (the same pin as the same-species test above).
    let v = (2000, 0, 0);
    for other in 0..4u16 {
        let w = one_tick(|w| {
            w.spawn(B, BOID, P0, v, 3);
            w.spawn_a(B + 1, BOID, other, off(P0, (200_000, 0, 0)), v, 3);
        });
        let coh = if other == 0 { 9 } else { 0 };
        assert_moved(&w, B, P0, expect_boid_v(P0, v, (coh - 37, 0, 0), 0, B), &format!("neighbour of species {other}"));
    }
}

// @spec NC-ZOO-SIM-005, NC-ZOO-SIM-024
#[test]
fn the_neighbour_cap_counts_every_hit_whatever_its_species() {
    // A 3 x 3 x 3 lattice (spacing 300000, past R_SEP, so no separation) in one cell, probe in the
    // middle (slot B + 13, species 0, v = 2000). The cell holds 27 boids, so the probe starts at list
    // index (B + 13) mod 27 = 23 and meets indices 23 ..= 26, 0 ..= 12 and 14 ..= 20 first: 24 hits,
    // the cap. Indices 21 and 22 are cut. With every other boid of species 1 and only 21 and 22 of
    // the probe's own species, the cap is spent on foreign hits: n_s = 0, so no cohesion and no
    // alignment (a cap that counted own-species hits only would have let them in).
    let (x0, y0, z0) = (100_000, 100_000, 11 << 20);
    let mut w = World::new(256);
    let mut m = Mirror::new(256);
    for idx in 0..27u32 {
        let (ix, iy, iz) = ((idx % 3) as i32, ((idx / 3) % 3) as i32, (idx / 9) as i32);
        let p = (x0 + 300_000 * ix, y0 + 300_000 * iy, z0 + 300_000 * iz + 100_000);
        let (species, v) = match idx {
            13 => (0, (2000, 0, 0)),
            21 | 22 => (0, (1000, 0, 0)),
            _ => (1, (1000, 0, 0)),
        };
        m.spawn(&mut w, B + idx, BOID, species, p, v, 3);
    }
    let probe = (B + 13) as usize;
    let hits = ref_hits(&m.0, probe, BOID);
    let want: Vec<usize> = (23..=26).chain(0..=12).chain(14..=20).map(|k| B as usize + k).collect();
    assert_eq!(hits, want, "the reference meets indices 23-26, 0-12, 14-20");
    let p = (x0 + 300_000, y0 + 300_000, z0 + 400_000);
    let before = w.ent(B + 13);
    assert_eq!(pos_of(&before), (p.0 as i64, p.1 as i64, p.2 as i64));
    m.step(&mut w, 1, "cap of mixed species");
    // (The probe sits 400000 above the base of the lattice's cell column, above Z_CRUISE: the cruise term is
    // (11534336 - 11934336) / 65536 = -6.)
    assert_eq!(vel_of(&w.ent(B + 13)), expect_boid_v(p, (2000, 0, 0), (0, 0, -6), 0, B + 13), "no cohesion, alignment or separation");
    m.step(&mut w, 2, "cap of mixed species, later ticks");
}

// @spec NC-ZOO-SIM-006, NC-ZOO-SIM-019, NC-ZOO-SIM-029, NC-ZOO-SIM-030
#[test]
fn each_species_cruises_at_its_own_altitude_and_speed_and_glides_by_its_own_lift() {
    // At P0 (altitude 11 * 2^20) with v = (1600, 0, 0), t = 0: the cruise term (Z_CRUISE_S[s] - 11 * 2^20) / 65536
    // = 0, 32, -48, 16; the speed control toward 1600, 2300, 1100, 1300 gives (1600 * (C - 1600) / 1600) * 24 / 1024
    // = 0, 16, -11, -7; the lift (48 * 1600) / C - 48 = 0, -15, 21, 11; the breeze is (0, 20, 0).
    let v = (1600, 0, 0);
    for (s, cruise, sc, lift) in [(0u16, 0i64, 0i64, 0i64), (1, 32, 16, -15), (2, -48, -11, 21), (3, 16, -7, 11)] {
        let w = one_tick(|w| w.spawn_a(B, BOID, s, P0, v, 3));
        assert_moved(&w, B, P0, expect_v(v, (sc, 20, cruise + lift), 0, B, V_MIN, V_MAX), &format!("species {s}"));
    }
    // A bird at its species' cruise altitude and cruise speed feels neither a cruise nor a speed or
    // lift term: species 2 at 8 * 2^20 flying at 1100 mm/s; only wander and the breeze move it.
    let (p, v) = ((0, 0, 8 << 20), (1100, 0, 0));
    let w = one_tick(|w| w.spawn_a(B, BOID, 2, p, v, 3));
    assert_moved(&w, B, p, expect_v(v, (0, 20, 0), 0, B, V_MIN, V_MAX), "species 2 at its own cruise");
}

// @spec NC-ZOO-SIM-030
#[test]
fn lift_climbs_a_boid_faster_than_its_cruise_and_sinks_a_slower_one() {
    // Species 0, cruise 1600: lift = (48 * sigma) / 1600 - 48 = 3 sigma / 100 - 48 (truncated), i.e. zero from
    // 1600 to 1633 mm/s. The speed control is the oracle's; the lift is the literal.
    for (sx, lift) in [(800i64, -24i64), (1599, -1), (1600, 0), (1633, 0), (1634, 1), (2000, 12), (2400, 24), (3000, 42)] {
        let v = (sx as i32, 0, 0);
        let w = one_tick(|w| w.spawn(B, BOID, P0, v, 3));
        let sc = r_speed([sx, 0, 0], 1600);
        assert_moved(&w, B, P0, expect_v(v, (sc[0], 20, lift), 0, B, V_MIN, V_MAX), &format!("sigma = {sx}"));
    }
    // Only boids glide: a hunter, a harrier and a bug at 2400 mm/s have no vertical term at all.
    let v = (2400, 0, 0);
    // (The harrier soars at t = 0; on the summit axis the rim term is zero.)
    let h = off(P0, (0, 0, 7 * 65_536));
    let w = one_tick(|w| {
        w.spawn(B, PREDATOR, P0, v, 1);
        w.spawn_a(B + 1, PREDATOR, 1, h, v, 1);
    });
    assert_moved(&w, B, P0, expect_pred_v(P0, v, (0, 0, 0), 0, B), "hunter");
    assert_moved(&w, B + 1, h, expect_harrier_v(h, v, (0, 0, -7), 0, B + 1), "harrier");
    let v = (1400, 0, 0);
    let w = one_tick(|w| w.spawn(B, BUG, PB, v, 1));
    assert_moved(&w, B, PB, expect_bug_v(PB, v, (0, 0, 0), 0, B, 0), "bug");
}

// @spec NC-ZOO-SIM-019, NC-ZOO-SIM-031
#[test]
fn a_bug_keeps_z_bug_above_the_ground_below_it_and_clear_of_it_by_its_own_margin() {
    let v = (500, 0, 0); // species 0 at its cruise speed: no speed term
    // The slot is picked for a wander that keeps the vertical sum inside the 120 clamp.
    let slot = slot_where(0, true, |w| (-30..=-5).contains(&w.2));
    let hill = r_ground(4 << 20, 0) as i32;
    assert_eq!(hill, 3 << 20);
    // (position, vertical term): cruise (g + Z_BUG - p_z) * 4 / 65536 above the cruise height is -32 at
    // 2^19 above it, over the flat meadow and over the hill alike; just under the floor margin
    // (g + 2^19) the ground term (g + 2^19 - p_z) * 96 / 65536 = 5 joins the cruise term 64; at the margin only 64.
    let cases: [(V3, i64); 5] = [
        ((PB.0, PB.1, PB.2 + (1 << 19)), -32),
        ((4 << 20, 0, hill + (3 << 19) + (1 << 19)), -32),
        ((PB.0, PB.1, (1 << 19) - 4000), 69),
        ((4 << 20, 0, hill + (1 << 19) - 4000), 69),
        ((PB.0, PB.1, 1 << 19), 64),
    ];
    for (p, dz) in cases {
        let w = one_tick(|w| w.spawn_a(slot, BUG, 0, p, v, 1));
        assert_moved(&w, slot, p, expect_bug_v(p, v, (0, 0, dz), 0, slot, 0), &format!("bug at {p:?}"));
    }
}

// @spec NC-ZOO-SIM-020, NC-ZOO-SIM-006
#[test]
fn a_bug_feels_half_the_breeze_truncated_toward_zero() {
    // At t = 5000, p = (-3 * 2^20, 5 * 2^20) the breeze is (-54, -1, -19): half is (-27, 0, -9) (a shift
    // would give (-27, -1, -10)). The bug flies at its cruise height at its cruise speed.
    let (x, y) = (-3 << 20, 5 << 20);
    let p = (x, y, r_ground(x as i64, y as i64) as i32 + 3 * (1 << 19));
    let v = (500, 0, 0);
    let slot = slot_where(5000, true, |w| w.0.abs() <= 30 && w.1.abs() <= 30 && w.2.abs() <= 30);
    let w = run_at(5000, |w| w.spawn_a(slot, BUG, 0, p, v, 1));
    assert_moved(&w, slot, p, expect_bug_lit(v, (-27, 0, -9), 5000, slot), "half breeze");
}

// @spec NC-ZOO-SIM-029, NC-ZOO-SIM-006
#[test]
fn a_bug_relaxes_toward_the_cruise_speed_of_its_species() {
    // At PB, t = 0: half the breeze is (0, 10, 0). v = (500, 0, 0): speed control (500 * (C - 500) / 500) * 24 / 1024
    // for C = 500, 900, 350, 700 is 0, 9, -3, 4.
    let v = (500, 0, 0);
    for (s, sc) in [(0u16, 0i64), (1, 9), (2, -3), (3, 4)] {
        let w = one_tick(|w| w.spawn_a(B, BUG, s, PB, v, 1));
        assert_moved(&w, B, PB, expect_bug_lit(v, (sc, 10, 0), 0, B), &format!("bug species {s}"));
    }
}

// @spec NC-ZOO-SIM-024, NC-ZOO-SIM-025, NC-ZOO-SIM-031
#[test]
fn bugs_cohere_with_their_own_species_and_separate_from_every_bug_inside_their_own_radius() {
    // Neighbour 100000 away on +x (inside R_SEP_BUG = 131072): separation (-100000 * 31072 / 100000) = -31072 *
    // 64 / 65536 = -30; cohesion 100000 * 2 / 65536 = 3 for the same species, none for another.
    let v = (500, 0, 0);
    for other in 0..4u16 {
        let w = one_tick(|w| {
            w.spawn(B, BUG, PB, v, 1);
            w.spawn_a(B + 1, BUG, other, off(PB, (100_000, 0, 0)), v, 1);
        });
        let coh = if other == 0 { 3 } else { 0 };
        assert_moved(&w, B, PB, expect_bug_v(PB, v, (coh - 30, 0, 0), 0, B, 0), &format!("bug neighbour of species {other}"));
    }
    // 200000 away is outside R_SEP_BUG (a boid would be pushed): cohesion alone, 200000 * 2 / 65536 = 6.
    let w = one_tick(|w| {
        w.spawn(B, BUG, PB, v, 1);
        w.spawn(B + 1, BUG, off(PB, (200_000, 0, 0)), v, 1);
    });
    assert_moved(&w, B, PB, expect_bug_v(PB, v, (6, 0, 0), 0, B, 0), "outside R_SEP_BUG");
    // No alignment: a same-species neighbour flying the other way changes nothing.
    let w = one_tick(|w| {
        w.spawn(B, BUG, PB, v, 1);
        w.spawn(B + 1, BUG, off(PB, (200_000, 0, 0)), (-400, 300, 0), 1);
    });
    assert_moved(&w, B, PB, expect_bug_v(PB, v, (6, 0, 0), 0, B, 0), "no alignment");
}

// @spec NC-ZOO-SIM-031, NC-ZOO-SIM-026
#[test]
fn a_bug_has_no_flee_term_and_ignores_boids_and_predators_beside_it() {
    let v = (500, 0, 0);
    let w = one_tick(|w| {
        w.spawn(B, BUG, PB, v, 1);
        w.spawn(B + 1, PREDATOR, off(PB, (1 << 20, 0, 0)), (1200, 0, 0), 1); // a hunter well inside R_FLEE
        w.spawn_a(B + 2, PREDATOR, 1, off(PB, (0, 1 << 20, 0)), (1200, 0, 0), 1); // and a harrier
        w.spawn(B + 3, BOID, off(PB, (100_000, 0, 0)), v, 3); // a boid inside both separation radii
        w.spawn(B + 4, BOID, off(PB, (0, 0, 300_000)), (1000, 0, 0), 3);
    });
    assert_moved(&w, B, PB, expect_bug_v(PB, v, (0, 0, 0), 0, B, 0), "a lone bug among birds");
}

// @spec NC-ZOO-SIM-031, NC-ZOO-SIM-006
#[test]
fn the_bug_steering_delta_clamps_to_120_and_the_bug_wander_has_its_own_amplitude() {
    // A canopy centred on the bug pushes (R_TREE, 0, 0) * 320 / 65536 = 15360: the bug's delta clamps to 120.
    let v = (500, 0, 0);
    let w = one_tick(|w| {
        w.spawn(0, TREE, PB, (0, 0, 0), 1);
        w.spawn(B, BUG, PB, v, 1);
    });
    assert_eq!(w.ent(B).vel_x_mm_s, 500 + 120);
    // Wander alone moves an otherwise calm bug by up to 80 per axis per tick (a bird by 40): over
    // a few thousand slots at one tick some bug exceeds a bird's bound, none exceeds its own.
    let mut peak = 0;
    for slot in B..B + 190 {
        let wd = wnd_bug(0, slot);
        peak = peak.max(wd.0.abs()).max(wd.1.abs()).max(wd.2.abs());
        assert!(wd.0.abs() <= 80 && wd.1.abs() <= 80 && wd.2.abs() <= 80);
    }
    assert!(peak > 40, "bug wander reaches beyond a bird's amplitude, peak {peak}");
}

// @spec NC-ZOO-SIM-008
#[test]
fn a_harrier_hunts_only_inside_its_window_and_a_hunter_always() {
    // A boid 250000 from the point P0 at (200000, 0, 150000): the hunt term is (200000, 0, 150000) *
    // 24 / 65536 = (73, 0, 54). P0 lies on the summit axis, where the rim term is zero (r = 0) and the
    // home term is zero too, so the only difference between the two regimes is the hunt.
    // The window is 2253 ..= 3760 of every 6007 ticks (tri(t, 6007) >= 768).
    let prey = off(P0, (200_000, 0, 150_000));
    let v = (2000, 0, 0);
    for (t0, hunts) in [(0u64, false), (2252, false), (2253, true), (3000, true), (3760, true), (3761, false), (6007, false), (6007 + 2253, true), (6007 + 3760, true), (6007 + 3761, false)] {
        assert_eq!(r_hunting(t0), hunts, "the oracle's schedule at {t0}");
        let w = run_at(t0, |w| {
            w.spawn(B, BOID, prey, (1600, 0, 0), 3);
            w.spawn_a(B + 1, PREDATOR, 1, P0, v, 1);
        });
        let hunt = if hunts { (73, 0, 54) } else { (0, 0, 0) };
        assert_moved(&w, B + 1, P0, expect_harrier_v(P0, v, hunt, t0, B + 1), &format!("harrier at t = {t0}"));
        // A hunter always hunts.
        let w = run_at(t0, |w| {
            w.spawn(B, BOID, prey, (1600, 0, 0), 3);
            w.spawn(B + 1, PREDATOR, P0, v, 1);
        });
        assert_moved(&w, B + 1, P0, expect_pred_v(P0, v, (73, 0, 54), t0, B + 1), &format!("hunter at t = {t0}"));
    }
}

// @spec NC-ZOO-SIM-008, NC-ZOO-SIM-028
#[test]
fn a_soaring_harrier_is_pulled_to_the_rim_circle_and_pushed_around_it() {
    // t = 0 is outside the hunting window, so the rim term replaces the hunt and home terms.
    // (p, rim): on the circle (r = 12 * 2^20) the pull is zero and the push (-y, x) * 30 / r is (0, 30) at
    // +x; 11.5 m out the pull is 524288 * 8 / 65536 = +64 outward; 12.5 m out it is -64; the axis itself is 0.
    let zc = Z_CRUISE as i32;
    let cases: [(V3, D3); 7] = [
        ((12 << 20, 0, zc), (0, 30, 0)),
        ((-(12 << 20), 0, zc), (0, -30, 0)),
        ((0, 12 << 20, zc), (-30, 0, 0)),
        ((12_058_624, 0, zc), (64, 30, 0)),
        ((13_107_200, 0, zc), (-64, 30, 0)),
        ((0, -12_058_624, zc), (30, -64, 0)),
        ((0, 0, zc), (0, 0, 0)),
    ];
    for (p, rim) in cases {
        let v = (0, 2000, 0);
        let w = one_tick(|w| w.spawn_a(B, PREDATOR, 1, p, v, 1));
        assert_eq!(r_hunting(0), false);
        assert_moved(&w, B, p, expect_v(v, rim, 0, B, VP_MIN, VP_MAX), &format!("rim at {p:?}"));
    }
}

// @spec NC-ZOO-SIM-031, NC-ZOO-SIM-009
#[test]
fn bugs_and_birds_cannot_see_each_other() {
    // The same birds and predators with and without 80 bugs placed on top of the boids, beside
    // the hunters and among the trees tick identically in every non-bug slot (SIM-031), then the
    // same bugs with and without the birds tick identically in the bug slots.
    for seed in [0x4255_4731u64, 0x4255_4732] {
        let build = |with_bugs: bool, with_birds: bool| {
            let mut w = World::new(512);
            let mut rng = nc_datagen::SplitMix64::new(seed);
            for k in 0..8u32 {
                let (x, y) = (rnd(&mut rng, -9 << 20, 9 << 20), rnd(&mut rng, -9 << 20, 9 << 20));
                w.spawn_a(k, TREE, (k % 4) as u16, (x, y, r_ground(x as i64, y as i64) as i32 + (1 << 22)), (0, 0, 0), 1);
            }
            let mut boids = Vec::new();
            for k in 0..150u32 {
                let pos = (rnd(&mut rng, -(5 << 20), 5 << 20), rnd(&mut rng, -(5 << 20), 5 << 20), rnd(&mut rng, 3 << 20, 12 << 20));
                let vel = (rnd(&mut rng, -2000, 2000), rnd(&mut rng, -2000, 2000), rnd(&mut rng, -500, 500));
                boids.push((pos, vel, (rng.next() % 4) as u16));
                if with_birds {
                    w.spawn_a(B + k, BOID, boids[k as usize].2, pos, vel, 3);
                }
            }
            if with_birds {
                w.spawn(B + 150, PREDATOR, (0, 0, 8 << 20), (1200, 0, 0), 1);
                w.spawn(B + 151, PREDATOR, (3 << 20, 3 << 20, 5 << 20), (-1200, 0, 0), 1);
                w.spawn_a(B + 152, PREDATOR, 1, (10 << 20, 0, 11 << 20), (0, 1200, 0), 1);
            }
            if with_bugs {
                for k in 0..80u32 {
                    // Bugs on the boids' own positions (and so beside the hunters and trees too).
                    let (pos, _, _) = boids[k as usize];
                    let z = (r_ground(pos.0 as i64, pos.1 as i64) as i32 + (1 << 20)).max(0);
                    w.spawn_a(B + 200 + k, BUG, (k % 4) as u16, (pos.0, pos.1, if k % 2 == 0 { pos.2 } else { z }), (rnd(&mut rng, -500, 500), rnd(&mut rng, -500, 500), 0), 1);
                }
            }
            w
        };
        let (mut birds, mut both, mut bugs) = (build(false, true), build(true, true), build(true, false));
        for t in 0..60u64 {
            birds.tick();
            both.tick();
            bugs.tick();
            for k in 0..B + 153 {
                assert_eq!(birds.ent(k), both.ent(k), "seed {seed:#x} tick {t}: slot {k} differs with bugs present");
            }
            for k in B + 200..B + 280 {
                assert_eq!(bugs.ent(k), both.ent(k), "seed {seed:#x} tick {t}: bug slot {k} differs with birds present");
            }
        }
        assert!(both.sim.alive(BUG) == 80 && both.sim.alive(BOID) > 0);
    }
}

// ----------------------------------------------------------------------------------------
// Trees
// ----------------------------------------------------------------------------------------

// @spec NC-ZOO-SIM-018
#[test]
fn a_canopy_within_reach_pushes_away_from_the_canopy_centre() {
    // Tree 3135000 away on +x: d = 3135000 < R_TREE = 3145728; (p - t) * (R_TREE - d) / d =
    // -10728 on x; * 320 / 65536 = -52.4 -> -52. The trunk (d_h > 2^20) is out of reach.
    // (Nearer in, the push passes the 150 clamp: 3100000 away it is -223.)
    let v = (2000, 0, 0);
    let w = one_tick(|w| {
        w.spawn(0, TREE, off(P0, (3_135_000, 0, 0)), (0, 0, 0), 1);
        w.spawn(B, BOID, P0, v, 3);
    });
    assert_moved(&w, B, P0, expect_boid_v(P0, v, (-52, 0, 0), 0, B), "canopy");
    let w = one_tick(|w| {
        w.spawn(0, TREE, off(P0, (3_100_000, 0, 0)), (0, 0, 0), 1);
        w.spawn(B, BOID, P0, v, 3);
    });
    assert_moved(&w, B, P0, expect_boid_v_clamped(P0, v, (-223, 0, 0), 0, B), "saturated canopy");
    assert_eq!(w.ent(B).vel_x_mm_s, 2000 - 150, "the push saturates the clamp whatever the wander");
    // d == R_TREE: outside (strict).
    let w = one_tick(|w| {
        w.spawn(0, TREE, off(P0, (R_TREE as i32, 0, 0)), (0, 0, 0), 1);
        w.spawn(B, BOID, P0, v, 3);
    });
    assert_moved(&w, B, P0, expect_boid_v(P0, v, (0, 0, 0), 0, B), "d == R_TREE");
}

// @spec NC-ZOO-SIM-018
#[test]
fn a_trunk_below_the_canopy_centre_pushes_horizontally_only() {
    // Tree 4194304 above (canopy out of reach), 1040000 away on +x: d_h < R_TRUNK_AVOID and
    // p_z < t_z; (p - t) * (2^20 - d_h) / d_h = -8576 on x; * 320 / 65536 = -41.9 -> -41.
    let v = (2000, 0, 0);
    let w = one_tick(|w| {
        w.spawn(0, TREE, off(P0, (1_040_000, 0, 4_194_304)), (0, 0, 0), 1);
        w.spawn(B, BOID, P0, v, 3);
    });
    assert_moved(&w, B, P0, expect_boid_v(P0, v, (-41, 0, 0), 0, B), "trunk");
    // The same tree below the boid: p_z >= t_z, so no trunk term at all (and the canopy is out of reach).
    let w = one_tick(|w| {
        w.spawn(0, TREE, off(P0, (1_040_000, 0, -4_194_304)), (0, 0, 0), 1);
        w.spawn(B, BOID, P0, v, 3);
    });
    assert_moved(&w, B, P0, expect_boid_v(P0, v, (0, 0, 0), 0, B), "above the tree");
}

// @spec NC-ZOO-SIM-018
#[test]
fn canopy_and_trunk_vectors_are_summed_before_the_single_scaling() {
    // Tree at (1040000, 0, 2960000) above the boid: d = 3137388, canopy x -2764, z -7869; trunk x -8576.
    // Summed: (-11340, 0, -7869) * 320 / 65536 = (-55.4, 0, -38.4) -> (-55, 0, -38).
    // Scaling each part separately would give -13 - 41 = -54 on x.
    let v = (2000, 0, 0);
    let w = one_tick(|w| {
        w.spawn(0, TREE, off(P0, (1_040_000, 0, 2_960_000)), (0, 0, 0), 1);
        w.spawn(B, BOID, P0, v, 3);
    });
    assert_moved(&w, B, P0, expect_boid_v(P0, v, (-55, 0, -38), 0, B), "canopy + trunk");
    // With the boid above the tree centre only the canopy remains: (-2764, 0, 7869) -> (-13, 0, 38).
    let w = one_tick(|w| {
        w.spawn(0, TREE, off(P0, (1_040_000, 0, -2_960_000)), (0, 0, 0), 1);
        w.spawn(B, BOID, P0, v, 3);
    });
    assert_moved(&w, B, P0, expect_boid_v(P0, v, (-13, 0, 38), 0, B), "canopy only");
}

// @spec NC-ZOO-SIM-018
#[test]
fn coincident_trees_repel_along_plus_x() {
    let v = (0, 500, 0);
    // Canopy: the boid at the canopy centre: (R_TREE, 0, 0) * 320 / 65536 = 15360 -> clamp 150 on x.
    let w = one_tick(|w| {
        w.spawn(0, TREE, P0, (0, 0, 0), 1);
        w.spawn(B, BOID, P0, v, 3);
    });
    assert_moved(&w, B, P0, expect_boid_v_clamped(P0, v, (15_360, 0, 0), 0, B), "coincident canopy");
    assert!(w.ent(B).vel_x_mm_s >= 150, "dv_x clamps to +150 (the speed clamp then scales a slow bird up)");
    // Trunk: directly below the canopy centre (canopy out of reach, d_h = 0): (R_TRUNK_AVOID, 0)
    // -> 5120 -> clamp 150 on x and nothing on y.
    let w = one_tick(|w| {
        w.spawn(0, TREE, off(P0, (0, 0, 4_194_304)), (0, 0, 0), 1);
        w.spawn(B, BOID, P0, v, 3);
    });
    assert_moved(&w, B, P0, expect_boid_v_clamped(P0, v, (5_120, 0, 0), 0, B), "coincident trunk");
    assert!(w.ent(B).vel_x_mm_s >= 150);
}

// @spec NC-ZOO-SIM-018, NC-ZOO-SIM-023
#[test]
fn a_dead_tree_is_no_obstacle() {
    let v = (2000, 0, 0);
    let w = one_tick(|w| {
        w.spawn(0, TREE, off(P0, (3_100_000, 0, 0)), (0, 0, 0), 1);
        w.spawn(B, BOID, P0, v, 3);
        w.put(Cmd::despawn(0));
    });
    assert_moved(&w, B, P0, expect_boid_v(P0, v, (0, 0, 0), 0, B), "despawned tree");
}

// @spec NC-ZOO-SIM-023
#[test]
fn trees_keep_position_and_heading_and_get_zero_velocity() {
    let mut w = World::new(128);
    // Static slots can hold nonzero velocities in a restored or hand-built table; the tick
    // forces them to zero without touching anything else.
    let mut tree = r_spawn(TREE, 2, 1, (3 << 20, -2 << 20, 6 << 20), (0, 0, 0), 1);
    tree.rotation_mrad = 1234;
    tree.vel_x_mm_s = 100;
    tree.vel_y_mm_s = -200;
    tree.vel_z_mm_s = 300;
    let mut other = r_spawn(TREE, 0, 1, (-5 << 20, 4 << 20, 3 << 20), (0, 0, 0), 1);
    other.rotation_mrad = -77;
    other.vel_z_mm_s = -9;
    w.sim.state_table().write_slot(0, bytemuck::bytes_of(&tree).try_into().unwrap());
    w.sim.state_table().write_slot(1, bytemuck::bytes_of(&other).try_into().unwrap());
    w.spawn(B, BOID, P0, (2000, 0, 0), 3);
    w.ticks(5);
    for (slot, orig) in [(0u32, tree), (1, other)] {
        let e = w.ent(slot);
        let want = EntityState { vel_x_mm_s: 0, vel_y_mm_s: 0, vel_z_mm_s: 0, ..orig };
        assert_eq!(e, want, "static slot {slot}: only the velocity changes");
    }
}

// ----------------------------------------------------------------------------------------
// Mood
// ----------------------------------------------------------------------------------------

// @spec NC-ZOO-SIM-021, NC-ZOO-SIM-024
#[test]
fn cohesion_uses_the_mood_gain_k_coh_of_t() {
    // The neighbour 300000 above (past R_SEP, so no separation, and inside the 150 clamp at the
    // peak of the gain).
    for t0 in [0u64, 300, 1499, 1500, 3000] {
        let v = (2000, 0, 0);
        let w = run_at(t0, |w| {
            w.spawn(B, BOID, P0, v, 3);
            w.spawn(B + 1, BOID, off(P0, (0, 0, 300_000)), v, 3);
        });
        let coh = (300_000 * r_k_coh(t0)) / 65536;
        let dv = (0, 0, coh);
        assert_eq!(vel_of(&w.ent(B)), expect_boid_v(P0, v, dv, t0, B), "t = {t0}, K_COH = {}", r_k_coh(t0));
    }
    // Hand-computed anchors: K_COH(1500) = 12 -> 300000 * 12 / 65536 = 54; K_COH(0) = 3 -> 13.
    let w = run_at(1500, |w| {
        w.spawn(B, BOID, P0, (2000, 0, 0), 3);
        w.spawn(B + 1, BOID, off(P0, (0, 0, 300_000)), (2000, 0, 0), 3);
    });
    assert_eq!(vel_of(&w.ent(B)), expect_boid_v(P0, (2000, 0, 0), (0, 0, 54), 1500, B));
}

// @spec NC-ZOO-SIM-021, NC-ZOO-SIM-025
#[test]
fn separation_uses_the_mood_gain_k_sep_of_t() {
    // The neighbour 240000 away on +x: the separation vector is (-240000 * (262144 - 240000)) / 240000 = -22144.
    for t0 in [0u64, 400, 2101, 3000, 4000] {
        let v = (2000, 0, 0);
        let w = run_at(t0, |w| {
            w.spawn(B, BOID, P0, v, 3);
            w.spawn(B + 1, BOID, off(P0, (240_000, 0, 0)), v, 3);
        });
        let sepx = (-22_144i64 * r_k_sep(t0)) / 65536;
        let coh = 240_000 * r_k_coh(t0) / 65536;
        let dv = (sepx + coh, 0, 0);
        assert_eq!(vel_of(&w.ent(B)), expect_boid_v(P0, v, dv, t0, B), "t = {t0}, K_SEP = {}", r_k_sep(t0));
    }
    // K_SEP(2101) = 128: -22144 * 128 / 65536 = -43.25 -> -43; K_SEP(0) = 40: -13.5 -> -13.
    assert_eq!(r_k_sep(2101), 128);
}

// @spec NC-ZOO-SIM-021, NC-ZOO-SIM-024
#[test]
fn alignment_uses_the_mood_gain_k_ali_of_t() {
    for t0 in [0u64, 500, 2700, 4000, 5000] {
        let (v, vn) = (2000, 1600);
        let w = run_at(t0, |w| {
            w.spawn(B, BOID, P0, (v, 0, 0), 3);
            w.spawn(B + 1, BOID, off(P0, (0, 0, 300_000)), (vn, 0, 0), 3);
        });
        let ali = ((vn - v) as i64 * r_k_ali(t0)) / 1024;
        let coh = 300_000 * r_k_coh(t0) / 65536;
        let dv = (ali, 0, coh);
        assert_eq!(vel_of(&w.ent(B)), expect_boid_v(P0, (v, 0, 0), dv, t0, B), "t = {t0}, K_ALI = {}", r_k_ali(t0));
    }
    // K_ALI(2700) = 128: (1600 - 2000) * 128 / 1024 = -50.
    assert_eq!(r_k_ali(2700), 128);
}

// ----------------------------------------------------------------------------------------
// Differential tests against the reference tick
// ----------------------------------------------------------------------------------------

/// A park: trees on and around the hill, `n` boids of the four species (a clustered half and a
/// spread half, some near trees, walls, floor and ceiling), `nb` bugs (most over the garden, some
/// anywhere) and three predators: two hunters and a harrier. Slots: trees `0..13`, boids from
/// `B`, bugs from `B + n`, predators from `B + n + nb`.
fn park(m: &mut Mirror, w: &mut World, seed: u64, n: u32, nb: u32) {
    let mut rng = nc_datagen::SplitMix64::new(seed);
    let mut trees = Vec::new();
    for k in 0..12u32 {
        let (x, y) = (rnd(&mut rng, -9 << 20, 9 << 20), rnd(&mut rng, -9 << 20, 9 << 20));
        let z = r_ground(x as i64, y as i64) as i32 + T_TRUNK as i32 + R_CANOPY as i32;
        trees.push((x, y, z));
        m.spawn(w, k, TREE, (rng.next() % 4) as u16, (x, y, z), (0, 0, 0), 1);
    }
    m.spawn(w, 12, TREE, 1, (2 << 20, -3 << 20, r_ground(2 << 20, -3 << 20) as i32 + 4 * (1 << 20)), (0, 0, 0), 1);
    for k in 0..n {
        let pos = match k % 4 {
            0 => (rnd(&mut rng, -(2 << 20), 2 << 20), rnd(&mut rng, -(2 << 20), 2 << 20), rnd(&mut rng, 6 << 20, 9 << 20)), // a flock over the summit
            1 => {
                let t = trees[(k / 4) as usize % trees.len()];
                (t.0 + rnd(&mut rng, -(3 << 20), 3 << 20), t.1 + rnd(&mut rng, -(3 << 20), 3 << 20), (t.2 + rnd(&mut rng, -(4 << 20), 4 << 20)).clamp(0, Z_MAX as i32))
            }
            2 => (rnd(&mut rng, -W + 1, W - 1), rnd(&mut rng, -W + 1, W - 1), rnd(&mut rng, 0, Z_MAX)), // anywhere, incl. walls
            _ => (rnd(&mut rng, -(15 << 20), 15 << 20), rnd(&mut rng, -(15 << 20), 15 << 20), rnd(&mut rng, 10 << 20, Z_MAX)),
        };
        let vel = (rnd(&mut rng, -3000, 3000), rnd(&mut rng, -3000, 3000), rnd(&mut rng, -1500, 1500));
        m.spawn(w, B + k, BOID, (rng.next() % 4) as u16, pos, vel, 3);
    }
    for k in 0..nb {
        let pos = if k % 5 != 4 {
            let (x, y) = (rnd(&mut rng, -(7 << 20), 7 << 20), rnd(&mut rng, -(7 << 20), 7 << 20));
            (x, y, r_ground(x as i64, y as i64) as i32 + rnd(&mut rng, 0, 2 << 20))
        } else {
            (rnd(&mut rng, -W + 1, W - 1), rnd(&mut rng, -W + 1, W - 1), rnd(&mut rng, 0, Z_MAX))
        };
        let vel = (rnd(&mut rng, -1500, 1500), rnd(&mut rng, -1500, 1500), rnd(&mut rng, -700, 700));
        m.spawn(w, B + n + k, BUG, (rng.next() % 4) as u16, pos, vel, 1);
    }
    for k in 0..3u32 {
        let pos = (rnd(&mut rng, -(3 << 20), 3 << 20), rnd(&mut rng, -(3 << 20), 3 << 20), rnd(&mut rng, 6 << 20, 10 << 20));
        m.spawn(w, B + n + nb + k, PREDATOR, (k == 2) as u16, pos, (rnd(&mut rng, -3000, 3000), rnd(&mut rng, -3000, 3000), 0), 1);
    }
}

// @spec NC-ZOO-SIM-002, NC-ZOO-SIM-003, NC-ZOO-SIM-004, NC-ZOO-SIM-005, NC-ZOO-SIM-006, NC-ZOO-SIM-007, NC-ZOO-SIM-008, NC-ZOO-SIM-009, NC-ZOO-SIM-010
// @spec NC-ZOO-SIM-018, NC-ZOO-SIM-019, NC-ZOO-SIM-020, NC-ZOO-SIM-021, NC-ZOO-SIM-023, NC-ZOO-SIM-024, NC-ZOO-SIM-025, NC-ZOO-SIM-026, NC-ZOO-SIM-027
// @spec NC-ZOO-SIM-028, NC-ZOO-SIM-029, NC-ZOO-SIM-030, NC-ZOO-SIM-031
#[test]
fn the_tick_matches_the_reference_on_a_park_of_trees_boids_bugs_and_predators() {
    for seed in [0x5041_524Bu64, 0x5041_524C] {
        let mut w = World::new(512);
        let mut m = Mirror::new(512);
        park(&mut m, &mut w, seed, 170, 60);
        m.assert_same(&w, "after spawns");
        m.step(&mut w, 40, &format!("park {seed:#x}"));
    }
}

// @spec NC-ZOO-SIM-009, NC-ZOO-SIM-014
#[test]
fn the_reference_comparison_survives_catches_and_late_ticks_of_the_mood_cycle() {
    // Start late in the mood schedule so K_COH/K_SEP/K_ALI, the gust level, the breeze phase and
    // the wander knots are off their t = 0 values.
    let mut w = World::new(256);
    w.ticks(1337);
    let mut m = Mirror::new(256);
    park(&mut m, &mut w, 0x4C41_5445, 100, 30);
    // Three boids on top of a hunter so catches really happen.
    for k in 0..3u32 {
        m.spawn(&mut w, B + 140 + k, BOID, 0, (1 << 20, 1 << 20, 8 << 20), (0, 0, 0), 1);
    }
    m.spawn(&mut w, B + 150, PREDATOR, 0, (1 << 20, 1 << 20, 8 << 20), (0, 0, 0), 1);
    let dead = m.step(&mut w, 10, "late schedule");
    assert!(!dead.is_empty(), "the stream must exercise catches");
}

// @spec NC-ZOO-SIM-008, NC-ZOO-SIM-009
#[test]
fn the_reference_comparison_crosses_both_edges_of_the_harriers_hunting_window() {
    // The harrier hunts from tick 2253 to tick 3760 of every 6007; the park's harrier is near the
    // summit with 120 boids around it, so its steering changes from the rim term to the hunt and
    // back again within these runs.
    for (idle, label) in [(2238u64, "opening"), (3745, "closing")] {
        let mut w = World::new(512);
        w.ticks(idle);
        let mut m = Mirror::new(512);
        park(&mut m, &mut w, 0x4841_5252, 120, 40);
        let harrier = (B + 120 + 40 + 2) as usize;
        assert_eq!((m.0[harrier].entity_type, m.0[harrier].anim_state), (PREDATOR, 1));
        let before = m.0[harrier];
        m.step(&mut w, 30, &format!("window {label}"));
        assert!(m.0[harrier] != before, "the harrier moved");
    }
}

// ----------------------------------------------------------------------------------------
// Catches
// ----------------------------------------------------------------------------------------

// @spec NC-ZOO-SIM-009, NC-ZOO-SIM-002
#[test]
fn each_alive_predator_in_range_costs_a_boid_one_health_and_sets_hit_flash() {
    // Boid and predators coincide: nothing steers them apart by more than wander * 50 << R_CATCH.
    for (preds, health_after) in [(1u32, 2), (2, 1)] {
        let w = one_tick(|w| {
            w.spawn(B, BOID, P0, (2000, 0, 0), 3);
            for p in 0..preds {
                w.spawn(B + 1 + p, PREDATOR, P0, (2000, 0, 0), 1);
            }
        });
        let b = w.ent(B);
        assert_eq!(b.health, health_after, "{preds} predators");
        assert_eq!(b.state_flags, ALIVE | HIT_FLASH);
        assert_eq!(w.ent(B + 1).health, 1, "predators are not hurt");
    }
}

// @spec NC-ZOO-SIM-009
#[test]
fn a_harrier_never_costs_a_boid_health_whether_it_hunts_or_soars() {
    // Tick 100 is outside the hunting window, tick 2300 inside it (2253 ..= 3760). A boid and a
    // harrier coincide: after the tick they are still inside R_CATCH, and the boid is untouched.
    for t0 in [100u64, 2300] {
        let w = run_at(t0, |w| {
            w.spawn(B, BOID, P0, (2000, 0, 0), 3);
            w.spawn_a(B + 1, PREDATOR, 1, P0, (2000, 0, 0), 1);
        });
        let (b, q) = (w.ent(B), w.ent(B + 1));
        let d2: i64 = [(b.pos_x_um, q.pos_x_um), (b.pos_y_um, q.pos_y_um), (b.pos_z_um, q.pos_z_um)].iter().map(|(a, c)| (*a as i64 - *c as i64).pow(2)).sum();
        assert!(d2 < R_CATCH * R_CATCH, "t = {t0}: the harrier ends within R_CATCH ({d2})");
        assert_eq!((b.health, b.state_flags), (3, ALIVE), "t = {t0}: a harrier takes no part in catches");
    }
    // With a hunter on the same spot the boid loses exactly one health: the hunter's.
    let w = one_tick(|w| {
        w.spawn(B, BOID, P0, (2000, 0, 0), 3);
        w.spawn_a(B + 1, PREDATOR, 1, P0, (2000, 0, 0), 1);
        w.spawn(B + 2, PREDATOR, P0, (2000, 0, 0), 1);
    });
    assert_eq!((w.ent(B).health, w.ent(B).state_flags), (2, ALIVE | HIT_FLASH));
    // A lone harrier cannot kill: a boid with health 1 survives it.
    let w = one_tick(|w| {
        w.spawn(B, BOID, P0, (2000, 0, 0), 1);
        w.spawn_a(B + 1, PREDATOR, 1, P0, (2000, 0, 0), 1);
    });
    assert_eq!((w.sim.alive(BOID), w.ent(B).health), (1, 1));
}

// @spec NC-ZOO-SIM-009, NC-ZOO-SIM-031
#[test]
fn a_hunter_catches_boids_only_never_bugs_or_trees() {
    let w = one_tick(|w| {
        w.spawn(B, PREDATOR, P0, (2000, 0, 0), 1);
        w.spawn(B + 1, BUG, P0, (300, 0, 0), 1);
        w.spawn(0, TREE, P0, (0, 0, 0), 1);
    });
    assert_eq!((w.ent(B + 1).health, w.ent(B + 1).state_flags & HIT_FLASH), (1, 0));
    assert_eq!((w.sim.alive(BUG), w.sim.alive(TREE)), (1, 1));
}

// @spec NC-ZOO-SIM-009
#[test]
fn catches_use_three_dimensional_distance_below_r_catch() {
    // Predator right below the boid, 3-D distance after integration just under / over R_CATCH.
    // Both start with the same velocity so the offset is preserved up to wander differences
    // (|w| <= 150 * 50 = 7500 um): use offsets well on either side of R_CATCH = 131072.
    for (dz, caught) in [(60_000, true), (100_000, true), (190_000, false), (400_000, false)] {
        let w = one_tick(|w| {
            w.spawn(B, BOID, P0, (2000, 0, 0), 3);
            w.spawn(B + 1, PREDATOR, off(P0, (0, 0, -dz)), (2000, 0, 0), 1);
        });
        let (b, q) = (w.ent(B), w.ent(B + 1));
        let d2: i64 = [(b.pos_x_um, q.pos_x_um), (b.pos_y_um, q.pos_y_um), (b.pos_z_um, q.pos_z_um)].iter().map(|(a, c)| (*a as i64 - *c as i64).pow(2)).sum();
        assert_eq!(b.health == 2, d2 < R_CATCH * R_CATCH, "dz {dz}: d2 = {d2}");
        assert_eq!(b.health == 2, caught, "dz {dz}");
        assert_eq!(b.state_flags & HIT_FLASH != 0, caught);
    }
}

// @spec NC-ZOO-SIM-009
#[test]
fn a_boid_whose_health_reaches_zero_loses_alive_after_all_predators_are_considered() {
    let w = one_tick(|w| {
        w.spawn(B, BOID, P0, (2000, 0, 0), 2);
        for p in 1..=3 {
            w.spawn(B + p, PREDATOR, P0, (2000, 0, 0), 1);
        }
    });
    let b = w.ent(B);
    assert_eq!(b.health, -1, "all three predators decrement before the boid despawns");
    assert_eq!(b.state_flags & ALIVE, 0);
    assert_ne!(b.state_flags & HIT_FLASH, 0);
    assert_eq!(w.sim.alive(BOID), 0);
    assert_eq!(w.sim.alive(PREDATOR), 3);
}

// @spec NC-ZOO-SIM-009, NC-ZOO-SIM-002
#[test]
fn catches_are_resolved_on_integrated_positions() {
    // Far before the move (200000 > R_CATCH), close after: the predator closes ~150000 um.
    let w = one_tick(|w| {
        w.spawn(B, BOID, P0, (-800, 0, 0), 3);
        w.spawn(B + 1, PREDATOR, off(P0, (200_000, 0, 0)), (-3000, 0, 0), 1);
    });
    assert_eq!(w.ent(B).health, 2, "caught after integration");
    // Close before the move (100000 < R_CATCH), far after: no catch.
    let w = one_tick(|w| {
        w.spawn(B, BOID, P0, (-1500, 0, 0), 3);
        w.spawn(B + 1, PREDATOR, off(P0, (100_000, 0, 0)), (3000, 0, 0), 1);
    });
    assert_eq!(w.ent(B).health, 3, "not caught: the integrated positions are far apart");
    assert_eq!(w.ent(B).state_flags & HIT_FLASH, 0);
}

// ----------------------------------------------------------------------------------------
// Heading, determinism, bounds, allocation
// ----------------------------------------------------------------------------------------

// @spec NC-ZOO-SIM-010
#[test]
fn rotation_is_iatan2_of_the_integrated_velocity_and_zero_for_purely_vertical_flight() {
    let mut w = World::new(256);
    for rec in genesis(&mut w.enc, 0x524F_5441, 60, 3, 2, 3 << 20) {
        assert_eq!(w.sim.ingest(&rec), Ingest::Applied);
    }
    let preds = B + 60;
    for k in B..preds + 3 {
        let e = w.ent(k);
        assert_eq!(e.rotation_mrad, iatan2(e.vel_y_mm_s as i64, e.vel_x_mm_s as i64), "spawn rotation of slot {k}");
    }
    for _ in 0..8 {
        w.tick();
        for k in B..preds + 3 {
            let e = w.ent(k);
            if e.state_flags & ALIVE != 0 {
                assert_eq!(e.rotation_mrad, iatan2(e.vel_y_mm_s as i64, e.vel_x_mm_s as i64), "slot {k}");
                assert!((-3142..=3142).contains(&e.rotation_mrad));
            }
        }
    }
    // Purely vertical flight: v + wander = (0, 0, 2000 + w_z) for a predator at the calm point
    // (no breeze, no speed control) reads heading 0.
    let wd = wnd(0, B);
    let w = one_tick(|w| w.spawn(B, PREDATOR, P0, (-wd.0 as i32, -wd.1 as i32, 2000), 1));
    let e = w.ent(B);
    assert_eq!((e.vel_x_mm_s, e.vel_y_mm_s), (0, 0));
    assert_eq!(e.rotation_mrad, 0);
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
    assert_eq!(a.dlq_count(), 0, "every record of the stream passes the gate");
}

// @spec NC-ZOO-SIM-014
#[test]
fn field_bounds_hold_after_every_record_of_a_stressful_stream() {
    let wi = W as i32;
    let zm = Z_MAX as i32;
    let mut w = World::new(192);
    // Corners at maximum velocity, floor and ceiling, predators and trees at the walls, a crowd.
    let corners = [(wi, wi), (-wi, wi), (wi, -wi), (-wi, -wi)];
    for (i, c) in corners.iter().enumerate() {
        let z = if i % 2 == 0 { zm } else { 0 };
        let vz = if z == 0 { -7200 } else { 7200 };
        w.spawn_a(B + i as u32, BOID, i as u16, (c.0, c.1, z), (7200 * c.0.signum(), 7200 * c.1.signum(), vz), 3);
        w.spawn_a(B + 10 + i as u32, PREDATOR, (i % 2) as u16, (c.0 / 2, c.1 / 2, zm / 2), (-7200, 7200, -7200), 1);
        w.spawn_a(B + 20 + i as u32, BUG, i as u16, (c.0, c.1, z), (7200 * c.0.signum(), 7200 * c.1.signum(), vz), 1);
        w.spawn(i as u32, TREE, (c.0, c.1 / 3, 0), (0, 0, 0), 1);
        w.spawn(10 + i as u32, TREE, (c.0 / 2, c.1 / 3, zm), (0, 0, 0), 1);
    }
    let mut rng = nc_datagen::SplitMix64::new(0x424F_554E);
    for k in 0..60u32 {
        let pos = (rnd(&mut rng, -(1 << 22), 1 << 22), rnd(&mut rng, -(1 << 22), 1 << 22), rnd(&mut rng, 0, 1 << 23));
        let species = (rng.next() % 4) as u16;
        let et = if k % 3 == 2 { BUG } else { BOID };
        w.spawn_a(B + 40 + k, et, species, pos, (rnd(&mut rng, -7200, 7200), rnd(&mut rng, -7200, 7200), rnd(&mut rng, -7200, 7200)), 3);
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
    stream.push(Cmd::spawn(1, TREE, (6 << 20, 6 << 20, 9 << 20), (0, 0, 0), 1).rec(&mut enc));
    // Bugs of every species (their own grid) and a harrier (the rim term), in the same flock.
    for k in 0..6u32 {
        stream.push(Cmd::spawn(B + 50 + k, BUG, (k as i32 * 200_000, 100_000, 3 << 20), (300, -200, 50), 1).anim((k % 4) as u16).rec(&mut enc));
    }
    stream.push(Cmd::spawn(B + 60, PREDATOR, (9 << 20, 0, 11 << 20), (0, 1200, 0), 1).anim(1).rec(&mut enc));
    for t in 0..70u64 {
        match t {
            10 => stream.push(Cmd::set_rot(B + 1, 3).at(3).rec(&mut enc)), // late: rollback and replay
            12 => stream.push(enc.poison()),                                // host DLQ
            14 => stream.push(Cmd::raw(0, 0).rec(&mut enc)),                // gate DLQ (category 0)
            20 => stream.push(Cmd::damage(B + 1, B, 10).at(t).rec(&mut enc)), // kills boid B if alive: POP
            25 => stream.push(Cmd::ability(B + 1, B + 1).at(t).rec(&mut enc)),
            30 => stream.push(Cmd::despawn(B + 1).at(t).rec(&mut enc)),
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

// ----------------------------------------------------------------------------------------
// Queries (the Rust analogs of the module's helper exports, NC-ZOO-ABI-005)
// ----------------------------------------------------------------------------------------

// @spec NC-ZOO-ABI-005
#[test]
fn entity_near_is_three_dimensional_boids_only_and_the_lowest_slot_wins_ties() {
    let mut w = World::new(128);
    assert_eq!(w.sim.lowest_dead_slot(0), Some(0));
    assert_eq!(w.sim.entity_near(0, 0, 0), None);
    w.spawn(B, BOID, (0, 0, 0), (0, 0, 0), 1);
    w.spawn(B + 1, BOID, (0, 0, 1_000_000), (0, 0, 0), 1);
    w.spawn(B + 2, PREDATOR, (0, 0, 900_000), (0, 0, 0), 1);
    w.spawn(2, TREE, (0, 0, 950_000), (0, 0, 0), 1);
    w.spawn(3, TREE, (0, 0, 990_000), (0, 0, 0), 1);
    w.spawn(B + 5, BOID, (0, 0, 2_000_000), (0, 0, 0), 1);
    w.spawn(B + 6, BUG, (0, 0, 1_700_000), (0, 0, 0), 1);
    assert_eq!((w.sim.alive(BOID), w.sim.alive(PREDATOR), w.sim.alive(BUG), w.sim.alive(TREE)), (3, 1, 1, 2));
    // The vertical offset decides: the predator, the bug and the trees nearer to the query are ignored.
    assert_eq!(w.sim.entity_near(0, 0, 900_000), Some(B + 1));
    assert_eq!(w.sim.entity_near(0, 0, 1_650_000), Some(B + 5), "the bug at 1.7 m is not a boid");
    assert_eq!(w.sim.entity_near(0, 0, 400_000), Some(B));
    assert_eq!(w.sim.entity_near(0, 0, 1_800_000), Some(B + 5));
    // Equidistant from B and B+1 (500000 each): the lowest slot.
    assert_eq!(w.sim.entity_near(0, 0, 500_000), Some(B));
    // A query off the vertical axis: the 3-D distance counts every axis.
    assert_eq!(w.sim.entity_near(700_000, 0, 1_000_000), Some(B + 1));
    assert_eq!(w.sim.entity_near(-3_000_000, 0, 0), Some(B));
    w.put(Cmd::despawn(B));
    assert_eq!(w.sim.entity_near(0, 0, 0), Some(B + 1));
    // lowest_dead_slot and counts are unchanged in meaning.
    assert_eq!(w.sim.lowest_dead_slot(0), Some(0));
    assert_eq!(w.sim.lowest_dead_slot(B), Some(B));
    assert_eq!(w.sim.lowest_dead_slot(B + 1), Some(B + 3));
    assert_eq!(w.sim.lowest_dead_slot(128), None);
}

// @spec NC-ZOO-ABI-005
#[test]
fn ground_z_is_the_hill_function_in_micrometers() {
    assert_eq!(Sim::ground_z(0, 0), H_HILL as i32);
    assert_eq!(Sim::ground_z(1 << 22, 0), 3 << 20);
    assert_eq!(Sim::ground_z(0, -(1 << 22)), 3 << 20);
    assert_eq!(Sim::ground_z(R_HILL as i32, 0), 0);
    assert_eq!(Sim::ground_z(W as i32, -(W as i32)), 0);
    let mut rng = nc_datagen::SplitMix64::new(0x4752_5A21);
    for _ in 0..2000 {
        let (x, y) = (rnd(&mut rng, -W, W), rnd(&mut rng, -W, W));
        assert_eq!(Sim::ground_z(x, y) as i64, r_ground(x as i64, y as i64), "ground_z({x}, {y})");
    }
}

// ----------------------------------------------------------------------------------------
// Command application (zoo-design 4.4)
// ----------------------------------------------------------------------------------------

// @spec NC-ZOO-IN-008
#[test]
fn a_command_at_the_current_tick_is_applied_immediately_in_ingress_order() {
    let mut w = World::new(128);
    w.spawn(B, BOID, P0, (500, 500, 500), 3);
    assert_eq!(w.ent(B).state_flags, ALIVE, "visible before any TICK");
    w.put(Cmd::set_vel(B, (111, 222, -333)));
    w.put(Cmd::set_vel(B, (333, 444, 555)));
    assert_eq!(vel_of(&w.ent(B)), (333, 444, 555), "the later command of the tick wins");
    // The accepted commands are logged: a replay from the ring re-applies both in order.
    w.tick();
    assert_eq!(w.send(Cmd::set_rot(B, 9).at(0)), Ingest::Replayed);
    let want = {
        let mut r = World::new(128);
        r.spawn(B, BOID, P0, (500, 500, 500), 3);
        r.put(Cmd::set_vel(B, (111, 222, -333)));
        r.put(Cmd::set_vel(B, (333, 444, 555)));
        r.put(Cmd::set_rot(B, 9));
        r.tick();
        r.sim.table().to_vec()
    };
    assert!(w.sim.table() == &want[..]);
}

// @spec NC-ZOO-IN-009
#[test]
fn spawn_writes_every_field_including_the_third_axis_whatever_the_slot_held_before() {
    let mut w = World::new(128);
    w.ticks(7);
    // A dead slot full of junk (flags clear, nonzero bytes everywhere including 40..63).
    let slot = B + 5;
    let mut junk = [0xA5u8; 64];
    junk[28..32].copy_from_slice(&0xFFFF_FFFEu32.to_le_bytes());
    w.sim.state_table().write_slot(slot, &junk);
    let c = Cmd { anim: 1, ..Cmd::spawn(slot, PREDATOR, (-123_456, 654_321, 7_777_777), (300, -400, -500), 17) }.by(9).at(7);
    assert_eq!(w.send(c), Ingest::Applied);
    let e = w.ent(slot);
    assert_eq!(pos_of(&e), (-123_456, 654_321, 7_777_777));
    assert_eq!(vel_of(&e), (300, -400, -500));
    assert_eq!(e.rotation_mrad, iatan2(-400, 300));
    assert_eq!((e.health, e.entity_type, e.anim_state), (17, PREDATOR, 1));
    assert_eq!((e.state_flags, e.owner_player_id, e.last_ability_tick), (ALIVE, 9, 0), "SPAWN sets last_ability_tick = 0");
    assert!(w.sim.table()[slot as usize * 64 + 48..(slot as usize + 1) * 64].iter().all(|&b| b == 0), "reserved bytes 48..63 are zero");
    assert_eq!(e, r_spawn(PREDATOR, 1, 9, (-123_456, 654_321, 7_777_777), (300, -400, -500), 17));
    // A re-spawn after a despawn also overwrites everything; a tree keeps its species in anim_state.
    w.put(Cmd::damage(slot, slot, 1).by(9));
    w.put(Cmd::despawn(slot).by(9));
    w.put(Cmd::spawn(slot, BOID, (1, 2, 3), (0, 0, 0), 4));
    assert_eq!(w.ent(slot), r_spawn(BOID, 0, 1, (1, 2, 3), (0, 0, 0), 4));
    w.put(Cmd { anim: 3, ..Cmd::spawn(9, TREE, (5, 6, 7), (0, 0, 0), 1) });
    assert_eq!(w.ent(9), r_spawn(TREE, 3, 1, (5, 6, 7), (0, 0, 0), 1));
    // A bug keeps its species (anim_state) and is written like any other entity.
    w.put(Cmd { anim: 2, ..Cmd::spawn(B + 6, BUG, (8, 9, 10), (11, 12, 13), 2) });
    assert_eq!(w.ent(B + 6), r_spawn(BUG, 2, 1, (8, 9, 10), (11, 12, 13), 2));
}

// @spec NC-ZOO-IN-010
#[test]
fn set_velocity_despawn_and_set_rotation_change_only_their_fields() {
    let mut w = World::new(128);
    w.spawn(B, BOID, (10, 20, 30), (300, 400, 500), 5);
    let base = w.ent(B);
    w.put(Cmd::set_vel(B, (-111, 222, -333)));
    let e = w.ent(B);
    assert_eq!(vel_of(&e), (-111, 222, -333), "SET_VELOCITY sets the vertical velocity too");
    assert_eq!((e.rotation_mrad, pos_of(&e), e.health, e.state_flags), (base.rotation_mrad, (10, 20, 30), 5, ALIVE));
    w.put(Cmd::set_rot(B, -1234));
    assert_eq!(w.ent(B).rotation_mrad, -1234);
    assert_eq!(vel_of(&w.ent(B)), (-111, 222, -333));
    let before = w.ent(B);
    w.put(Cmd::despawn(B));
    let mut want = before;
    want.state_flags = 0;
    assert_eq!(w.ent(B), want, "DESPAWN only clears ALIVE");
}

// @spec NC-ZOO-IN-010, NC-ZOO-RB-003
#[test]
fn replayed_commands_on_entities_that_are_no_longer_alive_do_nothing() {
    // Reference: DESPAWN of entity B in time at tick 2; the SET_VELOCITY aimed at tick 4 is then
    // rejected by the gate (dead subject).
    let mut a = World::new(128);
    a.spawn(B, BOID, P0, (800, 0, 0), 3);
    a.spawn(B + 1, BOID, off(P0, (-8 << 20, 0, 0)), (800, 0, 0), 3);
    a.ticks(2);
    a.put(Cmd::despawn(B));
    a.ticks(2);
    let r = Cmd::set_vel(B, (500, 500, 500)).at(4).rec(&mut a.enc);
    a.assert_gate_rejects(&r, "reference: dead subject");
    // Late: the SET_VELOCITY is accepted while the entity is alive, then a late DESPAWN at tick 2
    // makes the replay apply bucket 4's command to a dead entity.
    let mut b = World::new(128);
    b.spawn(B, BOID, P0, (800, 0, 0), 3);
    b.spawn(B + 1, BOID, off(P0, (-8 << 20, 0, 0)), (800, 0, 0), 3);
    b.ticks(4);
    b.put(Cmd::set_vel(B, (500, 500, 500)));
    assert_eq!(b.send(Cmd::despawn(B).at(2)), Ingest::Replayed);
    assert_eq!(a.sim.current_tick(), b.sim.current_tick());
    assert_eq!(b.ent(B).state_flags & ALIVE, 0);
    assert!(a.sim.table() == b.sim.table(), "a replayed command on a dead entity must be a no-op");
}

// @spec NC-ZOO-IN-011
#[test]
fn damage_subtracts_flashes_and_clears_alive_at_zero_or_below() {
    let mut w = World::new(128);
    w.spawn(B, BOID, P0, (800, 0, 0), 10);
    w.spawn(B + 1, BOID, off(P0, (-8 << 20, 0, 0)), (800, 0, 0), 1);
    w.put(Cmd::damage(B + 1, B, 4)); // player 1's entity B+1 damages entity B
    assert_eq!(w.ent(B).health, 6);
    assert_eq!(w.ent(B).state_flags, ALIVE | HIT_FLASH);
    w.put(Cmd::damage(B + 1, B, 6));
    assert_eq!(w.ent(B).health, 0);
    assert_eq!(w.ent(B).state_flags & ALIVE, 0, "health <= 0 clears ALIVE");
    // Very large damage: no overflow trouble, health stays a sane negative number.
    w.put(Cmd::damage(B + 1, B + 1, i32::MAX));
    assert_eq!(w.ent(B + 1).health, 1i32.wrapping_sub(i32::MAX));
    assert_eq!(w.ent(B + 1).state_flags & ALIVE, 0);
    // The flash is cleared by the next tick for alive entities.
    let mut w = World::new(128);
    w.spawn(B, BOID, P0, (800, 0, 0), 10);
    w.put(Cmd::damage(B, B, 1));
    w.tick();
    assert_eq!(w.ent(B).state_flags, ALIVE);
}

// @spec NC-ZOO-IN-012
#[test]
fn ability_pulses_alive_boids_strictly_inside_r_pulse_in_three_dimensions_and_clamps_velocity() {
    // Subject and target: tree 0 at c (static entities may be subject and target of an ABILITY).
    let c: V3 = (0, 0, 6 << 20);
    let mut w = World::new(128);
    w.spawn(0, TREE, c, (0, 0, 0), 1);
    w.ticks(20);
    let pulse = |d: V3| -> V3 { (d.0 * 96 / 65536, d.1 * 96 / 65536, d.2 * 96 / 65536) };
    w.spawn(B + 1, BOID, off(c, (1_000_000, 0, 0)), (0, 0, 0), 3); // inside: 1464
    w.spawn(B + 2, BOID, off(c, (-1_000_000, 500_000, 300_000)), (0, 0, 0), 3); // -1464, 732, 439
    w.spawn(B + 3, BOID, off(c, (0, 0, R_PULSE as i32)), (0, 0, 0), 3); // d == R_PULSE: outside
    w.spawn(B + 4, BOID, off(c, (0, 0, R_PULSE as i32 - 1)), (0, 0, 0), 3); // just inside, along z only: 6143
    w.spawn(B + 5, BOID, off(c, (2_000_000, 0, 0)), (7000, 0, 0), 3); // +2929 -> 9929, clamped to 7200
    w.spawn(B + 6, PREDATOR, off(c, (500_000, 0, 0)), (0, 0, 0), 1); // not a boid: untouched
    w.spawn(B + 7, BOID, off(c, (3_000_000, 3_000_000, 0)), (0, 0, 0), 3); // d = 4242640 > R_PULSE: outside
    w.spawn(B + 8, BOID, off(c, (2_400_000, 2_400_000, 2_400_000)), (0, 0, 0), 3); // 3-D d = 4156922 < R_PULSE: inside
    w.spawn(B + 9, BOID, off(c, (2_500_000, 2_500_000, 2_500_000)), (0, 0, 0), 3); // 3-D d = 4330127 > R_PULSE: outside
    w.spawn(B + 10, BUG, off(c, (500_000, 0, 0)), (0, 0, 0), 1); // a bug is not a boid: untouched
    assert_eq!(w.ent(0).last_ability_tick, 0);
    w.put(Cmd::ability(0, 0));
    let v = |k| vel_of(&w.ent(k));
    assert_eq!(v(0), (0, 0, 0));
    assert_eq!(v(B + 1), (1464, 0, 0));
    assert_eq!(v(B + 2), (-1464, 732, 439));
    assert_eq!(v(B + 3), (0, 0, 0));
    assert_eq!(v(B + 4), (0, 0, pulse((0, 0, R_PULSE as i32 - 1)).2 as i64));
    assert_eq!(v(B + 5), (7200, 0, 0));
    assert_eq!(v(B + 6), (0, 0, 0));
    assert_eq!(v(B + 7), (0, 0, 0));
    assert_eq!(v(B + 8), (3515, 3515, 3515));
    assert_eq!(v(B + 9), (0, 0, 0));
    assert_eq!(v(B + 10), (0, 0, 0));
    assert_eq!(w.ent(0).last_ability_tick, 20);
    assert_eq!(w.ent(B + 1).last_ability_tick, 0, "a SPAWN sets last_ability_tick to 0; only the subject's field is written");
    // Vertical velocities clamp too, and subject and target may differ: the pulse is centred on the target.
    let mut w = World::new(128);
    w.spawn(1, TREE, (-3_000_000, 0, 6 << 20), (0, 0, 0), 1);
    w.ticks(20);
    w.spawn(B + 3, BOID, (100_000, 0, 6 << 20), (0, 0, 0), 3);
    w.spawn(B + 4, BOID, (200_000, 0, (6 << 20) + 300_000), (0, 0, 7000), 3);
    w.put(Cmd::ability(1, B + 3));
    assert_eq!(w.ent(1).last_ability_tick, 20);
    assert_eq!(vel_of(&w.ent(B + 4)), (146, 0, 7200)); // (100000, 0, 300000) * 96 / 65536 = (146, 0, 439) -> 7439 clamped
    assert_eq!(vel_of(&w.ent(B + 3)), (0, 0, 0));
}

// ----------------------------------------------------------------------------------------
// End of stream
// ----------------------------------------------------------------------------------------

// @spec NC-ZOO-IN-015
#[test]
fn end_of_stream_stops_the_instance_and_every_later_record_is_ignored() {
    let mut w = World::new(128);
    w.spawn(B, BOID, P0, (800, 0, 0), 3);
    w.tick();
    let eos = eos_rec(&mut w.enc);
    assert_eq!(w.sim.ingest(&eos), Ingest::EndOfStream);
    assert!(w.sim.stopped());
    let table = w.sim.table().to_vec();
    let t = tick_rec(&mut w.enc, 1);
    assert_eq!(w.sim.ingest(&t), Ingest::Stopped);
    let c = Cmd::set_vel(B, (1, 1, 1)).at(1).rec(&mut w.enc);
    assert_eq!(w.sim.ingest(&c), Ingest::Stopped);
    assert!(w.sim.table() == &table[..]);
    assert_eq!(w.sim.current_tick(), 1);
    assert_eq!(w.sim.epoch(), 0, "END_OF_STREAM commits nothing");
    assert!(w.sim.committed_image().is_none());
}
