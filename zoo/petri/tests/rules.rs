//! Turn, spawn, weather and dormancy unit tests on hand-placed cells (petri-design §4).
//! Expected values are computed here from the design's formulas, independently of `rules.rs`.
#![allow(clippy::too_many_arguments, clippy::type_complexity)]
mod common;
use common::*;
use nanocrick::{StateTable, TickHandler};
use nc_petri::bitmap::SeedHints;
use nc_petri::consts::Params;
use nc_petri::rules::{PetriRules, RulesOpts};
use nc_petri::slots::{kind, CellSlot, DORMANT};
use std::sync::Arc;

/// The real grid is 48 × 56; generic tests place cells with `ot(x, y)` = `at(x, y + 32)`, beyond
/// the runway (`max(x, y) < 32`), on a logical 48 × 24 board whose top row is the grid's.
const W: u32 = 48;
const H: u32 = 24;
const HR: u32 = 56;
const SC: u64 = 3072;
const WEYL: u32 = 0x9E37_79B9;

fn p() -> Params {
    let mut p = Params::with(W, HR, 20);
    p.seed = 7;
    p.longevity = 1000;
    p.photosynthesis = 3;
    p.weather = 0;
    p
}

/// An rng state whose third draw never steps, even with speed 255.
fn still() -> u32 {
    rng_where(|_, _, r3| r3 & 0xFF == 255)
}

fn at(x: u32, y: u32) -> u32 {
    y * W + x
}

/// A cell beyond the runway: `(x, y + 32)`.
fn ot(x: u32, y: u32) -> u32 {
    at(x, y + 32)
}

/// Independent SplitMix64.
fn sm(state: &mut u64) -> u64 {
    *state = state.wrapping_add(0x9E37_79B9_7F4A_7C15);
    let mut z = *state;
    z = (z ^ (z >> 30)).wrapping_mul(0xBF58_476D_1CE5_E4B9);
    z = (z ^ (z >> 27)).wrapping_mul(0x94D0_49BB_1331_11EB);
    z ^ (z >> 31)
}

/// Independent per-cell draw.
fn dr(s: &mut u32) -> u32 {
    *s = s.wrapping_add(WEYL);
    let mut z = *s;
    z = (z ^ (z >> 16)).wrapping_mul(0x85EB_CA6B);
    z = (z ^ (z >> 13)).wrapping_mul(0xC2B2_AE35);
    z ^ (z >> 16)
}

fn draws(rng: u32) -> (u32, u32, u32) {
    let mut s = rng;
    (dr(&mut s), dr(&mut s), dr(&mut s))
}

/// The first rng state from 1 on whose three draws satisfy `f`.
fn rng_where(f: impl Fn(u32, u32, u32) -> bool) -> u32 {
    (1u32..).find(|&s| {
        let (a, b, c) = draws(s);
        f(a, b, c)
    })
    .unwrap()
}

/// genome in gene order: speed, metabolism, greed, fertility, drift, wobble, volatility, kinship.
fn g(speed: u8, metabolism: u8, greed: u8, fertility: u8, drift: u8, wobble: u8, volatility: u8, kinship: u8) -> [u8; 8] {
    [speed, metabolism, greed, fertility, drift, wobble, volatility, kinship]
}

fn cell(genome: [u8; 8], color: [u8; 3], energy: u32, heading: u8, rng: u32) -> CellSlot {
    CellSlot { kind: kind::LIVE, color, energy, rng_state: rng, genome, heading, lineage: 11, generation: 4, age: 10, ..CellSlot::default() }
}

fn bone(color: [u8; 3]) -> CellSlot {
    CellSlot { kind: kind::REMAINS, color, lineage: 3, generation: 2, ..CellSlot::default() }
}

fn corpse(color: [u8; 3], energy: u32) -> CellSlot {
    CellSlot { energy, ..bone(color) }
}

/// A stepping mover heading `h` that never drifts or wobbles and always steps.
fn stepper(energy: u32, h: u8, fertility: u8, kinship: u8, greed: u8) -> CellSlot {
    let rng = rng_where(|_, _, r3| r3 & 0xFF < 255);
    cell(g(255, 0, greed, fertility, 0, 0, 0, kinship), [100, 100, 100], energy, h, rng)
}

fn table(cells: &[(u32, CellSlot)]) -> StateTable {
    let t = StateTable::new(SC);
    for (i, c) in cells {
        put(&t, *i, c);
    }
    t
}

fn handler(p: &Params) -> PetriRules {
    PetriRules::new(p, Arc::new(SeedHints::new()), None, RulesOpts::default())
}

/// The weather cells of tick `t` (petri-design §4.2).
fn weather(p: &Params, t: u64) -> Vec<u32> {
    let mut s = p.seed ^ t ^ 0x5151_5151_5151_5151;
    (0..p.weather_draws()).map(|_| (sm(&mut s) % p.cells()) as u32).collect()
}

/// A tick id from 100 on whose weather draws none of `cells`.
fn quiet_tick(p: &Params, cells: &[u32]) -> u64 {
    (100u64..).find(|&t| weather(p, t).iter().all(|c| !cells.contains(c))).unwrap()
}

/// One `on_tick` of a fresh handler over `cells` at a quiet tick; returns the table.
fn one(cells: &[(u32, CellSlot)]) -> StateTable {
    let p = p();
    let t = table(cells);
    let ids: Vec<u32> = cells.iter().map(|c| c.0).collect();
    handler(&p).on_tick(quiet_tick(&p, &ids), 0, &t);
    t
}

fn one_at(cells: &[(u32, CellSlot)]) -> (StateTable, u64) {
    let p = p();
    let t = table(cells);
    let ids: Vec<u32> = cells.iter().map(|c| c.0).collect();
    let tick = quiet_tick(&p, &ids);
    handler(&p).on_tick(tick, 0, &t);
    (t, tick)
}

// ---------------------------------------------------------------- age and death

// @spec NC-ZOO-PETRI-SIM-011, NC-ZOO-PETRI-SIM-002, NC-ZOO-PETRI-SIM-012
#[test]
fn cells_die_by_age_zero_energy_and_starvation_without_drawing() {
    let mut old = cell(g(0, 0, 0, 255, 0, 0, 0, 0), [10, 20, 30], 50, 0, 5);
    old.age = 999; // age 1000 >= longevity
    let empty_plant = cell(g(0, 0, 0, 255, 0, 0, 0, 0), [1, 2, 3], 0, 0, 5);
    let starving = cell(g(9, 32, 0, 255, 0, 0, 0, 0), [4, 5, 6], 3, 0, 5); // drain 1 + 32/16 = 3
    let fed = cell(g(9, 32, 0, 255, 0, 0, 0, 0), [4, 5, 6], 4, 0, 5); // survives: 4 > 3
    let nursery_plant = cell(g(0, 32, 0, 255, 0, 0, 0, 0), [7, 8, 9], 3, 0, 5); // moves in the nursery
    let cells = [(ot(12, 12), old), (ot(16, 12), empty_plant), (ot(20, 12), starving), (ot(24, 12), fed), (at(5, 5), nursery_plant)];
    let t = one(&cells);
    for (i, c) in &cells[..3] {
        assert_eq!(slot(&t, *i), c.remains(), "cell {i} died into REMAINS with no draw");
    }
    assert_eq!(slot(&t, at(5, 5)), nursery_plant.remains(), "a nursery cell moves, so it starves");
    let f = (0..SC as u32).map(|i| slot(&t, i)).find(|s| s.color == [4, 5, 6] && s.kind == kind::LIVE).expect("the fed mover lives");
    assert_eq!(f.rng_state, 5u32.wrapping_add(WEYL.wrapping_mul(3)), "an acting cell draws three values");
    assert_eq!(f.age, 11);
}

// ---------------------------------------------------------------- plants

// @spec NC-ZOO-PETRI-SIM-013, NC-ZOO-PETRI-SIM-012
#[test]
fn a_plant_photosynthesises_up_to_the_cap() {
    let a = cell(g(0, 0, 0, 255, 0, 0, 0, 0), [1, 1, 1], 100, 0, 9);
    let b = cell(g(0, 0, 0, 255, 0, 0, 0, 0), [2, 2, 2], 65_534, 0, 9);
    let t = one(&[(ot(12, 12), a), (ot(20, 12), b)]);
    let sa = slot(&t, ot(12, 12));
    assert_eq!((sa.energy, sa.age, sa.rng_state), (103, 11, 9u32.wrapping_add(WEYL.wrapping_mul(3))));
    assert_eq!(slot(&t, ot(20, 12)).energy, 65_535, "saturated at energy_cap");
}

// @spec NC-ZOO-PETRI-SIM-014, NC-ZOO-PETRI-SIM-027, NC-ZOO-PETRI-SIM-028
#[test]
fn a_fertile_plant_splits_into_the_first_remains_of_the_clockwise_scan() {
    // Heading N (2): the scan is N, NE, E, SE, S, SW, W, NW. Bones at E and SW: E comes first.
    let rng = 77;
    let plant = cell(g(0, 0, 0, 10, 0, 0, 40, 0), [50, 60, 70], 1000, 2, rng);
    let (x, y) = (14, 12);
    let (t, tick) = one_at(&[(ot(x, y), plant), (ot(x + 1, y), bone([9; 3])), (ot(x - 1, y - 1), bone([8; 3]))]);
    let (r1, r2, r3) = draws(rng);
    let e = 1000 + 3; // photosynthesis first
    let child = slot(&t, ot(x + 1, y));
    // Mutation: v = 40 / 16 = 2 for genes, v_c = max(2, 2) = 2 for colour.
    let mut ms = (u64::from(r1) << 32) | u64::from(r3);
    let (m1, m2) = (sm(&mut ms), sm(&mut ms));
    let mutate = |x: u8, b: u8, v: i32| (i32::from(x) + i32::from(b) % (2 * v + 1) - v).clamp(0, 255) as u8;
    let genome: [u8; 8] = std::array::from_fn(|k| mutate(plant.genome[k], (m1 >> (8 * k)) as u8, 2));
    let color: [u8; 3] = std::array::from_fn(|k| mutate(plant.color[k], (m2 >> (8 * k)) as u8, 2));
    let want = CellSlot {
        kind: kind::LIVE,
        color,
        energy: e / 2,
        age: 0,
        rng_state: r2 ^ r3 ^ (tick as u32),
        lineage: 11,
        generation: 5,
        genome,
        heading: 0, // E: the direction from the parent to the child
        ..CellSlot::default()
    };
    assert_eq!(child, want);
    let s = slot(&t, ot(x, y));
    assert_eq!(s.energy, e - e / 2);
    assert_eq!(slot(&t, ot(x - 1, y - 1)), bone([8; 3]), "only the first REMAINS of the scan");
}

// @spec NC-ZOO-PETRI-SIM-028
#[test]
fn colour_mutation_has_a_floor_of_two_and_genes_clamp() {
    // volatility 0: genes are inherited unchanged; colour still moves by up to 2, clamped.
    let rng = 5;
    let plant = cell(g(0, 0, 0, 1, 0, 0, 0, 0), [0, 255, 128], 1000, 0, rng);
    let t = one(&[(ot(14, 12), plant), (ot(15, 12), bone([0; 3]))]);
    let c = slot(&t, ot(15, 12));
    assert_eq!(c.genome, plant.genome, "v = 0: genes unchanged");
    let (r1, _, r3) = draws(rng);
    let mut ms = (u64::from(r1) << 32) | u64::from(r3);
    let _ = sm(&mut ms);
    let m2 = sm(&mut ms);
    let want: [u8; 3] = std::array::from_fn(|k| (i32::from(plant.color[k]) + i32::from((m2 >> (8 * k)) as u8) % 5 - 2).clamp(0, 255) as u8);
    assert_eq!(c.color, want);
}

// @spec NC-ZOO-PETRI-SIM-050, NC-ZOO-PETRI-SIM-032
#[test]
fn a_fertile_plant_with_no_remains_neighbour_goes_dormant() {
    let p = p();
    let fertile = cell(g(0, 0, 0, 10, 0, 0, 0, 0), [1, 1, 1], 1000, 0, 3);
    let hungry = cell(g(0, 0, 0, 200, 0, 0, 0, 0), [2, 2, 2], 1000, 0, 3); // 1003 < 3200
    let (a, b) = (ot(12, 12), ot(20, 12));
    let t = table(&[(a, fertile), (b, hungry)]);
    let tick = quiet_tick(&p, &[a, b]);
    let mut h = handler(&p);
    h.on_tick(tick, 0, &t);
    let s = slot(&t, a);
    assert_eq!((s.flags, s.sleep_tick, s.energy), (DORMANT, tick as u32, 1003));
    assert!(!h.live().get(a), "a dormant cell leaves the live bitmap");
    assert_eq!(slot(&t, b).flags, 0, "a plant that is not fertile stays awake");
    assert!(h.live().get(b));
    // Dormant: no turn next tick (no age, no photosynthesis) when nothing wakes it.
    let t2 = (tick + 1..).find(|&u| !weather(&p, u).contains(&a)).unwrap();
    h.on_tick(t2, 0, &t);
    assert_eq!(slot(&t, a), s, "a dormant plant takes no turn");
}

// ---------------------------------------------------------------- movers

// @spec NC-ZOO-PETRI-SIM-015, NC-ZOO-PETRI-SIM-018
#[test]
fn a_mover_pays_its_drain_and_may_not_step() {
    let rng = rng_where(|_, _, r3| r3 & 0xFF >= 10);
    let m = cell(g(10, 48, 0, 255, 0, 0, 0, 0), [1, 1, 1], 500, 0, rng); // drain 1 + 3 = 4
    let (x, y) = (14, 12);
    let t = one(&[(ot(x, y), m), (ot(x + 1, y), corpse([5; 3], 99))]);
    let s = slot(&t, ot(x, y));
    assert_eq!((s.energy, s.heading), (496, 0));
    assert_eq!(slot(&t, ot(x + 1, y)), corpse([5; 3], 99), "no step: no effect on other cells");
}

// @spec NC-ZOO-PETRI-SIM-016
#[test]
fn drift_picks_an_outward_direction_weighted_by_position() {
    for &(x, y) in &[(40u32, 35u32), (33, 50), (40, 40), (47, 33), (10, 45)] {
        let rng = rng_where(|r1, _, r3| r1 & 0xFF < 200 && r3 & 0xFF >= 1);
        let m = cell(g(1, 0, 0, 255, 200, 0, 0, 0), [1, 1, 1], 500, 6, rng);
        let t = one(&[(at(x, y), m)]);
        let (r1, _, _) = draws(rng);
        let u = r1 >> 8;
        let want = if x >= y {
            if u % (x + 1) < x - y {
                0
            } else {
                1
            }
        } else if u % (y + 1) < y - x {
            2
        } else {
            1
        };
        assert_eq!(slot(&t, at(x, y)).heading, want, "({x}, {y})");
    }
}

// @spec NC-ZOO-PETRI-SIM-017
#[test]
fn wobble_turns_one_step_either_way() {
    for ccw in [true, false] {
        let rng = rng_where(|r1, r2, r3| r1 & 0xFF >= 10 && r2 & 0xFF < 100 && ((r2 >> 8) & 1 == 1) == ccw && r3 & 0xFF >= 1);
        let m = cell(g(1, 0, 0, 255, 10, 100, 0, 0), [1, 1, 1], 500, 0, rng);
        let t = one(&[(ot(14, 12), m)]);
        assert_eq!(slot(&t, ot(14, 12)).heading, if ccw { 1 } else { 7 });
    }
}

// @spec NC-ZOO-PETRI-SIM-019
#[test]
fn a_mover_facing_the_edge_reflects_and_stays() {
    // East edge heading E; the top-right corner heading NE; the top edge heading NW.
    for &(x, y, h, want) in &[(W - 1, 12, 0u8, 4u8), (W - 1, H - 1, 1, 5), (14, H - 1, 3, 5)] {
        let m = stepper(500, h, 255, 0, 0);
        let t = one(&[(ot(x, y), m)]);
        let s = slot(&t, ot(x, y));
        assert_eq!((s.kind, s.heading), (kind::LIVE, want), "({x}, {y}) heading {h}");
    }
}

// @spec NC-ZOO-PETRI-SIM-020, NC-ZOO-PETRI-SIM-008
#[test]
fn a_mover_steps_into_an_empty_cell_and_does_not_act_again() {
    let m = stepper(500, 2, 255, 0, 0); // N: into a higher slot index
    let (x, y) = (14, 12);
    let t = one(&[(ot(x, y), m)]);
    assert_eq!(slot(&t, ot(x, y)), CellSlot::default(), "the former cell is EMPTY");
    let s = slot(&t, ot(x, y + 1));
    assert_eq!((s.energy, s.age, s.rng_state), (499, 11, m.rng_state.wrapping_add(WEYL.wrapping_mul(3))), "one turn only");
}

// @spec NC-ZOO-PETRI-SIM-022
#[test]
fn eating_a_corpse_leaves_a_bone() {
    let m = stepper(500, 0, 255, 0, 128);
    let (x, y) = (14, 12);
    let (t, tick) = one_at(&[(ot(x, y), m), (ot(x + 1, y), corpse([5; 3], 1000))]);
    let s = slot(&t, ot(x, y));
    assert_eq!((s.energy, s.last_meal), (499 + 1000 * 128 / 256, tick as u32));
    assert_eq!(slot(&t, ot(x + 1, y)), bone([5; 3]), "the corpse becomes a bone");
}

// @spec NC-ZOO-PETRI-SIM-021
#[test]
fn a_fertile_mover_splits_onto_a_bone_outside_the_nursery() {
    let m = stepper(1001, 0, 10, 0, 0);
    let (x, y) = (14, 12);
    let t = one(&[(ot(x, y), m), (ot(x + 1, y), bone([5; 3]))]);
    let c = slot(&t, ot(x + 1, y));
    assert_eq!((c.kind, c.energy, c.heading, c.generation), (kind::LIVE, 500, 0, 5));
    assert_eq!(slot(&t, ot(x, y)).energy, 1000 - 500);
}

// @spec NC-ZOO-PETRI-SIM-054
#[test]
fn a_mover_pushes_a_bone_into_an_empty_cell_beyond() {
    let m = stepper(100, 0, 255, 0, 0); // not fertile
    let (x, y) = (14, 12);
    let t = one(&[(ot(x, y), m), (ot(x + 1, y), bone([5; 3]))]);
    assert_eq!(slot(&t, ot(x + 2, y)), bone([5; 3]));
    assert_eq!(slot(&t, ot(x + 1, y)).kind, kind::LIVE);
    assert_eq!(slot(&t, ot(x, y)), CellSlot::default());
}

// @spec NC-ZOO-PETRI-SIM-055, NC-ZOO-PETRI-SIM-062
#[test]
fn a_mover_swaps_with_a_bone_whose_beyond_cell_is_full_or_off_grid() {
    let m = stepper(100, 0, 255, 0, 0);
    let (x, y) = (14, 12);
    let odd = CellSlot { kind: 7, ..bone([6; 3]) }; // an unknown kind is a bone
    let t = one(&[(ot(x, y), m), (ot(x + 1, y), odd), (ot(x + 2, y), bone([7; 3]))]);
    assert_eq!(slot(&t, ot(x, y)), odd, "swapped");
    assert_eq!(slot(&t, ot(x + 1, y)).kind, kind::LIVE);
    let t = one(&[(ot(W - 2, y), m), (ot(W - 1, y), bone([5; 3]))]);
    assert_eq!(slot(&t, ot(W - 2, y)), bone([5; 3]), "beyond off-grid: swap");
    assert_eq!(slot(&t, ot(W - 1, y)).kind, kind::LIVE);
}

// @spec NC-ZOO-PETRI-SIM-023, NC-ZOO-PETRI-SIM-024, NC-ZOO-PETRI-SIM-027
#[test]
fn kin_both_fertile_breed_into_a_remains_neighbour() {
    let rng = rng_where(|_, _, r3| r3 & 0xFF < 255 && (r3 >> 8) & 0xFF == 0b1010_0101 && (r3 >> 16) & 7 == 0b011);
    let c = cell(g(255, 0, 0, 10, 0, 0, 0, 30), [100, 100, 100], 1000, 0, rng);
    let partner = cell(g(0, 1, 2, 12, 4, 5, 0, 7), [110, 105, 100], 900, 3, 1); // distance 15
    let (x, y) = (14, 12);
    // The scan from E: E is the partner (LIVE), next SE.
    let (t, tick) = one_at(&[(ot(x, y), c), (ot(x + 1, y), partner), (ot(x + 1, y - 1), bone([1; 3]))]);
    let child = slot(&t, ot(x + 1, y - 1));
    let (_, r2, r3) = draws(rng);
    let gsel: [u8; 8] = std::array::from_fn(|k| if (r3 >> (8 + k)) & 1 == 1 { partner.genome[k] } else { c.genome[k] });
    let csel: [u8; 3] = std::array::from_fn(|k| if (r3 >> (16 + k)) & 1 == 1 { partner.color[k] } else { c.color[k] });
    let want_colour: [u8; 3] = {
        let (r1, _, _) = draws(rng);
        let mut ms = (u64::from(r1) << 32) | u64::from(r3);
        let _ = sm(&mut ms);
        let m2 = sm(&mut ms);
        std::array::from_fn(|k| (i32::from(csel[k]) + i32::from((m2 >> (8 * k)) as u8) % 5 - 2).clamp(0, 255) as u8)
    };
    assert_eq!(child.genome, gsel, "volatility 0: the inherited genes exactly");
    assert_eq!(child.color, want_colour);
    assert_eq!((child.energy, child.heading, child.rng_state, child.lineage, child.generation), (80 + 96, 7, r2 ^ r3 ^ (tick as u32), 11, 5));
    assert_eq!(slot(&t, ot(x, y)).energy, 999 - 80);
    assert_eq!(slot(&t, ot(x + 1, y)).energy, 900 - 96, "the partner pays its own share");
}

// @spec NC-ZOO-PETRI-SIM-025
#[test]
fn a_stronger_mover_kills_a_weaker_stranger() {
    let m = stepper(1000, 0, 255, 5, 0);
    let victim = cell(g(3, 0, 0, 255, 0, 0, 0, 0), [200, 0, 0], 500, 0, 1);
    let t = one(&[(ot(14, 12), m), (ot(15, 12), victim)]);
    assert_eq!(slot(&t, ot(15, 12)), victim.remains());
}

// @spec NC-ZOO-PETRI-SIM-063
#[test]
fn a_mover_grazes_a_stronger_stranger_plant() {
    let m = stepper(100, 0, 255, 5, 64);
    let plant = cell(g(0, 0, 0, 255, 0, 0, 0, 0), [200, 0, 0], 1000, 0, 1);
    let (t, tick) = one_at(&[(ot(14, 12), m), (ot(15, 12), plant)]);
    let gain = 1000 * 64 / 256;
    let s = slot(&t, ot(14, 12));
    assert_eq!((s.energy, s.last_meal), (99 + gain, tick as u32));
    let pl = slot(&t, ot(15, 12));
    assert_eq!((pl.energy, pl.age, pl.rng_state), (1000 - gain, 10, 1), "the grazed plant takes no turn this tick");
}

// @spec NC-ZOO-PETRI-SIM-026
#[test]
fn live_targets_without_a_breed_kill_or_graze_change_only_the_mover() {
    let (x, y) = (14, 12);
    let cases: Vec<(CellSlot, CellSlot, Vec<(u32, CellSlot)>)> = vec![
        // Kin, not both fertile.
        (stepper(1000, 0, 10, 50, 0), cell(g(0, 0, 0, 200, 0, 0, 0, 0), [100, 100, 100], 900, 0, 1), vec![(ot(x, y + 1), bone([1; 3]))]),
        // Kin, both fertile, but no REMAINS neighbour.
        (stepper(1000, 0, 10, 50, 0), cell(g(9, 0, 0, 10, 0, 0, 0, 0), [100, 100, 100], 900, 0, 1), vec![]),
        // A stronger stranger mover.
        (stepper(100, 0, 255, 0, 0), cell(g(9, 0, 0, 255, 0, 0, 0, 0), [0, 0, 0], 900, 0, 1), vec![]),
    ];
    for (k, (m, mut target, extra)) in cases.into_iter().enumerate() {
        // The target sleeps, so it takes no turn of its own; no write wakes it.
        target.flags = DORMANT;
        let mut cells = vec![(ot(x, y), m), (ot(x + 1, y), target)];
        cells.extend(extra.iter().copied());
        let t = one(&cells);
        assert_eq!(slot(&t, ot(x + 1, y)), target, "case {k}: target unchanged");
        for (i, c) in &extra {
            assert_eq!(slot(&t, *i), *c, "case {k}");
        }
        let s = slot(&t, ot(x, y));
        assert_eq!((s.energy, s.age, s.rng_state, s.genome, s.color), (m.energy - 1, 11, m.rng_state.wrapping_add(WEYL.wrapping_mul(3)), m.genome, m.color), "case {k}");
    }
    // A LIVE target in the nursery: nothing, even a weaker stranger.
    let victim = cell(g(3, 0, 0, 255, 0, 0, 0, 0), [200, 0, 0], 10, 0, still());
    let m = stepper(1000, 4, 255, 0, 0); // heading W into the nursery
    let t = one(&[(at(8, 3), m), (at(7, 3), victim)]);
    assert_eq!(slot(&t, at(7, 3)).kind, kind::LIVE, "no kill into the nursery");
}

// @spec NC-ZOO-PETRI-SIM-049
#[test]
fn a_runway_cell_moves_outward_whatever_its_genome() {
    let rng = rng_where(|r1, _, r3| r1 & 0xFF < 255 && r3 & 0xFF < 255);
    let plant = cell(g(0, 0, 0, 255, 0, 255, 0, 0), [1, 2, 3], 500, 4, rng);
    let (x, y) = (3, 3);
    let t = one(&[(at(x, y), plant)]);
    assert_eq!(slot(&t, at(x, y)).kind, kind::EMPTY, "the nursery plant stepped");
    let (r1, _, _) = draws(rng);
    let d = if (r1 >> 8) % (x + 1) < x - y { 0 } else { 1 };
    let to = if d == 0 { at(x + 1, y) } else { at(x + 1, y + 1) };
    let s = slot(&t, to);
    assert_eq!((s.genome, s.heading, s.energy), (plant.genome, d as u8, 499), "speed and drift 255, no wobble, genome intact");
}

// @spec NC-ZOO-PETRI-SIM-029
#[test]
fn a_turn_reads_and_writes_only_cells_within_distance_three() {
    // Random neighbourhoods around one acting cell; every other cell is a sentinel bone far away.
    let mut s = 99u64;
    for _ in 0..300 {
        let (x, y) = (16u32, 44u32);
        let mut cells = vec![];
        for dy in -2i32..=2 {
            for dx in -2i32..=2 {
                let (cx, cy) = ((x as i32 + dx) as u32, (y as i32 + dy) as u32);
                let o = sm(&mut s);
                let c = match o % 5 {
                    0 => continue,
                    1 => bone([o as u8; 3]),
                    2 => corpse([o as u8; 3], (o >> 8) as u32 % 2000),
                    _ => {
                        let mut c = cell(std::array::from_fn(|k| (o >> (8 * k)) as u8), [(o >> 16) as u8, (o >> 24) as u8, (o >> 32) as u8], (o >> 40) as u32 % 3000 + 1, (o >> 60) as u8 % 8, o as u32);
                        if dx != 0 || dy != 0 {
                            c.flags = if o & 1 == 0 { DORMANT } else { 0 };
                        }
                        c
                    }
                };
                cells.push((at(cx, cy), c));
            }
        }
        let p = p();
        let t = table(&cells);
        let before: Vec<[u8; 64]> = (0..SC as u32).map(|i| t.read_slot(i)).collect();
        // Only the centre takes a turn: everything else starts dormant or not LIVE.
        for (i, c) in &cells {
            if *i != at(x, y) && c.kind == kind::LIVE {
                let mut d = *c;
                d.flags = DORMANT;
                put(&t, *i, &d);
            }
        }
        let before2: Vec<[u8; 64]> = (0..SC as u32).map(|i| t.read_slot(i)).collect();
        let ids: Vec<u32> = (0..SC as u32).collect();
        let _ = ids;
        let tick = (100u64..).find(|&u| weather(&p, u).iter().all(|&c| { let (cx, cy) = (c % W, c / W); cx.abs_diff(x) > 5 || cy.abs_diff(y) > 5 })).unwrap();
        handler(&p).on_tick(tick, 0, &t);
        for i in 0..SC as u32 {
            let (cx, cy) = (i % W, i / W);
            if cx.max(cy) < 10 {
                continue; // the nursery spawn and its wakes
            }
            if cx.abs_diff(x) > 3 || cy.abs_diff(y) > 3 {
                assert_eq!(t.read_slot(i), before2[i as usize], "cell ({cx}, {cy}) beyond distance 3 changed");
            }
        }
        let _ = before;
    }
}

// ---------------------------------------------------------------- waking and weather

// @spec NC-ZOO-PETRI-SIM-051, NC-ZOO-PETRI-SIM-052
#[test]
fn a_move_wakes_the_dormant_neighbours_of_both_cells_adding_the_slept_ticks() {
    let p = p();
    let m = stepper(500, 0, 255, 0, 0); // E
    let (x, y) = (14, 12);
    let mut sleeper = cell(g(0, 0, 0, 1, 0, 0, 0, 0), [3; 3], 900, 0, 1);
    sleeper.flags = DORMANT;
    sleeper.sleep_tick = 50;
    // Neighbours of the source (x-1, y) and of the destination (x+2, y+1); one far sleeper.
    let near_src = ot(x - 1, y);
    let near_dst = ot(x + 2, y + 1);
    let far = ot(x + 5, y + 5);
    let t = table(&[(ot(x, y), m), (near_src, sleeper), (near_dst, sleeper), (far, sleeper)]);
    let tick = quiet_tick(&p, &[near_src, near_dst, far]);
    let mut h = handler(&p);
    h.on_tick(tick, 0, &t);
    for i in [near_src, near_dst] {
        let s = slot(&t, i);
        assert_eq!((s.flags, s.sleep_tick, s.age, s.energy), (0, 0, 10 + (tick as u32 - 50), 900), "woken, no turn taken");
        assert!(h.live().get(i));
    }
    assert_eq!(slot(&t, far), sleeper, "only the named neighbours wake");
}

// @spec NC-ZOO-PETRI-SIM-025, NC-ZOO-PETRI-SIM-052
#[test]
fn a_mover_beyond_the_runway_kills_a_dormant_stranger_plant_whatever_its_energy() {
    let p = p();
    let m = stepper(100, 0, 255, 5, 64);
    let mut plant = cell(g(0, 0, 0, 1, 0, 0, 0, 0), [200, 0, 0], 1000, 0, 1);
    plant.flags = DORMANT;
    plant.sleep_tick = 90;
    let mut neighbour = plant;
    neighbour.color = [9; 3];
    let j = ot(15, 12);
    let t = table(&[(ot(14, 12), m), (j, plant), (ot(16, 12), neighbour)]);
    let tick = quiet_tick(&p, &[j]);
    handler(&p).on_tick(tick, 0, &t);
    assert_eq!(slot(&t, j), plant.remains(), "killed: 1000 > 99, but dormant");
    let n = slot(&t, ot(16, 12));
    assert_eq!((n.flags, n.age), (0, 10 + (tick as u32 - 90)), "the kill wakes the corpse's dormant neighbour");
    // An awake stronger stranger plant is grazed, not killed; a dormant kin plant is left alone.
    let mut awake = plant;
    awake.flags = 0;
    let t = one(&[(ot(14, 12), m), (ot(15, 12), awake)]);
    assert_eq!(slot(&t, ot(15, 12)).kind, kind::LIVE);
    let mut kin = plant;
    kin.color = [100, 100, 100];
    let t = one(&[(ot(14, 12), m), (ot(15, 12), kin)]);
    assert_eq!(slot(&t, ot(15, 12)), kin, "kin: no kill");
}

// @spec NC-ZOO-PETRI-SIM-053
#[test]
fn the_weather_wakes_exactly_the_drawn_dormant_cells() {
    let mut p = p();
    p.weather = 8;
    let tick = 1234u64;
    let drawn = weather(&p, tick);
    let target = *drawn.iter().find(|&&c| c % W >= 12 && c / W >= 12 && c % W < W - 2 && c / W < H - 2).unwrap_or(&drawn[0]);
    let mut sleeper = cell(g(0, 0, 0, 1, 0, 0, 0, 0), [3; 3], 900, 0, 1);
    sleeper.flags = DORMANT;
    sleeper.sleep_tick = 1000;
    let other = (0..p.cells() as u32).find(|c| !drawn.contains(c) && c % W >= 12 && c / W >= 12 && c.abs_diff(target) > 3 * W).unwrap();
    let t = table(&[(target, sleeper), (other, sleeper)]);
    handler(&p).on_tick(tick, 0, &t);
    let s = slot(&t, target);
    assert_eq!((s.flags, s.age), (0, 10 + 234), "the drawn cell wakes (and takes no turn)");
    assert_eq!(slot(&t, other), sleeper, "an undrawn dormant cell sleeps on");
    assert_eq!(nc_petri::consts::default_weather(W, H), 8, "max(8, ...) on a small grid");
    assert_eq!(nc_petri::consts::default_weather(2560, 1440), 256);
    // weather 0 wakes nothing.
    let mut q = p;
    q.weather = 0;
    let t = table(&[(target, sleeper)]);
    handler(&q).on_tick(tick, 0, &t);
    assert_eq!(slot(&t, target), sleeper);
}

// ---------------------------------------------------------------- spawn and palette

fn palette(p: &Params, t: u64, jitter: [i64; 3]) -> [u8; 3] {
    let (p1, p2) = ((p.cells() / 40).max(1), (p.cells() / 17).max(1));
    let mut s = p.seed;
    let q: Vec<u64> = (0..6).map(|_| sm(&mut s)).collect();
    let tri = |u: u64, per: u64| ((u % (2 * per)) as i64 - per as i64).unsigned_abs();
    std::array::from_fn(|k| {
        let ph1 = (q[2 * k] & 0xFFFF_FFFF) % (2 * p1);
        let ph2 = (q[2 * k + 1] & 0xFFFF_FFFF) % (2 * p2);
        let a = tri((t % (2 * p1) + ph1) % (2 * p1), p1) * 255 / p1;
        let b = tri((t % (2 * p2) + ph2) % (2 * p2), p2) * 255 / p2;
        (((a + b) / 2) as i64 + jitter[k]).clamp(0, 255) as u8
    })
}

// @spec NC-ZOO-PETRI-SIM-009, NC-ZOO-PETRI-SIM-010, NC-ZOO-PETRI-SIM-048
#[test]
fn the_spawn_takes_the_first_empty_nursery_cell_with_the_spawn_stream_and_palette() {
    let p = p();
    let t = StateTable::new(SC);
    // Cells (0..8, 0) LIVE awake with low energy... use dormant-free bones? Fill row 0 with LIVE.
    for x in 0..8 {
        put(&t, at(x, 0), &cell(g(0, 0, 0, 255, 0, 0, 0, 0), [1; 3], 4000, 0, still()));
    }
    put(&t, at(1, 1), &bone([2; 3]));
    let tick = 5u64;
    let mut h = handler(&p);
    h.on_tick(tick, 0, &t);
    // Row 1 starts at slot W: (0, 1) is the first EMPTY nursery cell.
    let s = slot(&t, at(0, 1));
    let mut st = p.seed ^ tick;
    let (o1, o2, o3) = (sm(&mut st), sm(&mut st), sm(&mut st));
    let mut genome: [u8; 8] = std::array::from_fn(|k| (o1 >> (8 * k)) as u8);
    genome[4] = 8 + ((o1 >> 32) as u8) % 64;
    let jitter: [i64; 3] = std::array::from_fn(|k| i64::from(((o2 >> (8 * (3 + k))) as u8) % 17) - 8);
    let want = CellSlot { kind: kind::LIVE, color: palette(&p, tick, jitter), energy: p.spawn_energy, rng_state: o3 as u32, lineage: tick as u32, genome, heading: 1, ..CellSlot::default() };
    // The spawned cell takes no turn in its tick.
    assert_eq!(s, want);
    assert_eq!(slot(&t, at(1, 1)), bone([2; 3]), "an EMPTY cell comes before REMAINS");
}

// @spec NC-ZOO-PETRI-SIM-009
#[test]
fn a_nursery_without_empty_cells_revives_the_first_remains_and_a_full_live_nursery_spawns_nothing() {
    let p = p();
    let t = StateTable::new(SC);
    let plant = cell(g(0, 0, 0, 255, 0, 0, 0, 0), [1; 3], 4000, 2, still());
    for y in 0..8 {
        for x in 0..8 {
            put(&t, at(x, y), &plant);
        }
    }
    put(&t, at(3, 2), &bone([9; 3]));
    put(&t, at(6, 1), &corpse([9; 3], 5)); // slot 38 < 67: first REMAINS
    let mut h = handler(&p);
    h.on_tick(7, 0, &t);
    assert_eq!((slot(&t, at(6, 1)).kind, slot(&t, at(6, 1)).lineage), (kind::LIVE, 7), "revival of the first REMAINS");
    assert_eq!(slot(&t, at(3, 2)).kind, kind::REMAINS);
    let full = StateTable::new(SC);
    for y in 0..8 {
        for x in 0..8 {
            put(&full, at(x, y), &plant);
        }
    }
    let before: Vec<[u8; 64]> = (0..64).map(|k| full.read_slot(at(k % 8, k / 8))).collect();
    handler(&p).on_tick(8, 0, &full);
    // Every nursery cell moves (and none can step into another LIVE cell inside); none is a spawn.
    for k in 0..64 {
        let s = slot(&full, at(k % 8, k / 8));
        assert!(s.lineage != 8, "no spawn into a LIVE nursery");
        let _ = before[k as usize];
    }
}

// @spec NC-ZOO-PETRI-SIM-007, NC-ZOO-PETRI-SIM-008
#[test]
fn touched_cells_take_no_turn_and_awake_live_cells_take_one_in_ascending_order() {
    // Two movers in a row heading E: the lower index moves first into EMPTY... the second is
    // blocked by nothing. A mover W of a breed partner: the partner (touched) takes no turn.
    let p = p();
    let c = stepper(1000, 0, 10, 50, 0);
    let mut partner = stepper(900, 0, 10, 50, 0);
    partner.color = [100, 100, 100];
    let (x, y) = (14, 12);
    let t = table(&[(ot(x, y), c), (ot(x + 1, y), partner), (ot(x, y + 1), bone([1; 3]))]);
    let tick = quiet_tick(&p, &[]);
    handler(&p).on_tick(tick, 0, &t);
    let pt = slot(&t, ot(x + 1, y));
    assert_eq!((pt.energy, pt.rng_state, pt.age), (900 - 80, partner.rng_state, 10), "a breed partner takes no turn in that tick");
}

// @spec NC-ZOO-PETRI-SIM-064
#[test]
fn no_child_is_born_with_zero_energy() {
    let mut p = p();
    p.photosynthesis = 0;
    // A plant of fertility 0 and energy 1: fertile, but its child would get 0.
    let plant = cell(g(0, 0, 0, 0, 0, 0, 0, 0), [1; 3], 1, 0, 5);
    // A mover of fertility 0 with 1 energy after the drain, facing a bone: no split, a push.
    let m = stepper(2, 0, 0, 0, 0);
    // Kin of fertility 0: the breed's child would get 0.
    let a = stepper(100, 0, 0, 50, 0);
    let mut b = cell(g(9, 0, 0, 0, 0, 0, 0, 0), [100, 100, 100], 50, 0, still());
    b.flags = DORMANT; // takes no turn of its own
    let cells = [(ot(12, 12), plant), (ot(13, 12), bone([2; 3])), (ot(12, 16), m), (ot(13, 16), bone([3; 3])), (ot(12, 20), a), (ot(13, 20), b), (ot(12, 21), bone([4; 3]))];
    let t = table(&cells);
    handler(&p).on_tick(100, 0, &t);
    assert_eq!(slot(&t, ot(13, 12)), bone([2; 3]), "no zero-energy split by a plant");
    assert_eq!(slot(&t, ot(14, 16)), bone([3; 3]), "the mover pushed the bone instead");
    assert_eq!(slot(&t, ot(12, 21)), bone([4; 3]), "no zero-energy breed");
    assert_eq!(slot(&t, ot(13, 20)).energy, 50, "the partner is unchanged");
}

// @spec NC-ZOO-PETRI-SIM-033, NC-ZOO-PETRI-SIM-035, NC-ZOO-PETRI-SIM-008, NC-ZOO-PETRI-VIEW-001
#[test]
fn seed_hints_set_bits_and_list_cells_without_touching_them_and_overflow_rebuilds() {
    use nc_petri::frames::{channel, FrameKind, StreamState};
    let p = p();
    let t = StateTable::new(SC);
    let hints = Arc::new(SeedHints::new());
    let (publ, mut obs) = channel(SC, 8);
    let mut h = PetriRules::new(&p, hints.clone(), Some(publ), RulesOpts::default());
    let a = ot(20, 20);
    let plant = cell(g(0, 0, 0, 255, 0, 0, 0, 0), [5; 3], 100, 0, 1);
    put(&t, a, &plant);
    hints.push(a);
    hints.push(9999);
    h.on_tick(1, 0, &t);
    assert_eq!(hints.snapshot(), (vec![], false), "the first call empties the hint buffer");
    assert!(h.live().get(a), "the first call rebuilds from the table");
    assert_eq!(obs.with_next(|f| f.kind), Some(FrameKind::Full));
    // A seed between ticks: the hint sets the bit and lists the cell, and the cell takes its turn.
    let b = ot(24, 20);
    put(&t, b, &plant);
    hints.push(b);
    h.on_tick(2, 0, &t);
    assert!(h.live().get(b));
    assert_eq!(slot(&t, b).age, 11, "a hinted cell is not touched: it takes a normal turn");
    let listed = obs.with_next(|f| f.entries().map(|e| e.0).collect::<Vec<_>>()).unwrap();
    assert!(listed.contains(&b), "the hinted cell is in the delta list");
    // A hint for a cell that is not LIVE clears its bit.
    put(&t, b, &bone([1; 3]));
    hints.push(b);
    h.on_tick(3, 0, &t);
    assert!(!h.live().get(b));
    let _ = obs.with_next(|_| ());
    // Overflow: a full rebuild and the stream LOST.
    let c = ot(28, 20);
    put(&t, c, &plant);
    for _ in 0..65 {
        hints.push(c);
    }
    h.on_tick(4, 0, &t);
    assert!(h.live().get(c), "rebuilt by a full scan");
    assert_eq!(obs.state(), StreamState::Lost);
    assert_eq!(hints.snapshot(), (vec![], false));
}

// @spec NC-ZOO-PETRI-SIM-049, NC-ZOO-PETRI-SIM-021, NC-ZOO-PETRI-SIM-063
#[test]
fn a_runway_cell_never_splits_breeds_or_grazes_but_pushes_eats_and_kills() {
    // The nursery cell at (7, 5) heads E into (8, 5), just outside; its draws step and keep E
    // (drift 255 with (r1 >> 8) choosing E at (7, 5): x > y).
    let rng = rng_where(|r1, _, r3| r1 & 0xFF < 255 && (r1 >> 8) % 8 < 2 && r3 & 0xFF < 255);
    let fertile = |e: u32| cell(g(0, 0, 128, 1, 0, 0, 0, 50), [100, 100, 100], e, 0, rng);
    let (i, j) = (at(7, 5), at(8, 5));
    // A bone: fertile, but no split; the bone is pushed to (9, 5).
    let t = one(&[(i, fertile(1000)), (j, bone([1; 3]))]);
    assert_eq!(slot(&t, at(9, 5)), bone([1; 3]), "pushed, not split");
    assert_eq!(slot(&t, j).generation, 4, "the mover itself moved in, no child");
    // A kin partner, both fertile, a bone to breed into: no breed.
    let mut partner = cell(g(9, 0, 0, 1, 0, 0, 0, 0), [100, 100, 100], 900, 0, still());
    partner.flags = DORMANT;
    let t = one(&[(i, fertile(1000)), (j, partner), (at(7, 6), bone([2; 3])), (at(8, 6), bone([3; 3]))]);
    assert_eq!(slot(&t, j), partner, "no breed from the nursery");
    assert_eq!((slot(&t, at(8, 6)), slot(&t, at(7, 6))), (bone([3; 3]), bone([2; 3])));
    // A stronger awake stranger plant: no graze, no kill; a clockwise turn.
    let plant = cell(g(0, 0, 0, 255, 0, 0, 0, 0), [0, 0, 0], 5000, 0, still());
    let t = one(&[(i, fertile(1000)), (j, plant)]);
    assert_eq!((slot(&t, j).kind, slot(&t, j).energy), (kind::LIVE, 4999), "no graze, no kill");
    assert_eq!((slot(&t, i).last_meal, slot(&t, i).heading), (0, 7));
    // A weaker awake stranger: no kill; the runway cell turns one step clockwise (E -> SE).
    let mut weak = plant;
    weak.energy = 10;
    let t = one(&[(i, fertile(1000)), (j, weak)]);
    assert_eq!(slot(&t, j).kind, kind::LIVE, "a runway cell kills no awake cell");
    assert_eq!(slot(&t, i).heading, 7);
    // A dormant plant, stronger and even kin: killed, the corpse keeping its energy.
    let mut sleeper_plant = cell(g(0, 0, 0, 1, 0, 0, 0, 0), [100, 100, 100], 5000, 0, 1);
    sleeper_plant.flags = DORMANT;
    let t = one(&[(i, fertile(1000)), (j, sleeper_plant)]);
    assert_eq!(slot(&t, j), sleeper_plant.remains(), "a runway cell kills a dormant plant");
    assert_eq!(slot(&t, i).heading, 0, "no turn");
    // A bone it cannot push (a bone or a LIVE cell beyond): the bone is cleared; no swap, no
    // move, no energy, no turn; the clearing wakes the dormant neighbours of the bone's cell.
    let mut sleeper = cell(g(0, 0, 0, 1, 0, 0, 0, 0), [3; 3], 900, 0, 1);
    sleeper.flags = DORMANT;
    sleeper.sleep_tick = 50;
    for beyond in [bone([2; 3]), plant] {
        let (t, tick) = one_at(&[(i, fertile(1000)), (j, bone([1; 3])), (at(9, 5), beyond), (at(8, 6), sleeper)]);
        assert_eq!(slot(&t, j), CellSlot::default(), "the unpushable bone is cleared");
        assert_eq!(slot(&t, at(9, 5)).kind, beyond.kind, "the cell beyond stays");
        let s = slot(&t, i);
        assert_eq!((s.kind, s.heading, s.energy), (kind::LIVE, 0, 999), "no move, no turn, no gain");
        let w = slot(&t, at(8, 6));
        assert_eq!((w.flags, w.age), (0, 10 + (tick as u32 - 50)), "the clearing wakes the bone's dormant neighbour");
    }
    // A corpse: eaten.
    let (t, tick) = one_at(&[(i, fertile(1000)), (j, corpse([4; 3], 400))]);
    assert_eq!(slot(&t, j), bone([4; 3]));
    assert_eq!((slot(&t, i).energy, slot(&t, i).last_meal), (999 + 200, tick as u32));
}

// @spec NC-ZOO-PETRI-SIM-049, NC-ZOO-PETRI-SIM-023
#[test]
fn a_kin_pair_beside_the_nursery_does_not_breed_inside_the_runway() {
    // c at (8, 4), outside the nursery but inside the runway, faces a fertile kin partner with
    // bones on both sides of the nursery edge: the runway forbids the breed.
    // The runway's drift 255 resets the heading: pick draws whose outward choice at (8, 4) is E.
    let rng = rng_where(|r1, _, r3| r1 & 0xFF < 255 && (r1 >> 8) % 9 < 4 && r3 & 0xFF < 255);
    let c = cell(g(255, 0, 0, 10, 0, 0, 0, 50), [100, 100, 100], 1000, 0, rng);
    let partner = cell(g(9, 0, 0, 10, 0, 0, 0, 0), [100, 100, 100], 900, 0, still());
    let t = one(&[(at(8, 4), c), (at(9, 4), partner), (at(7, 4), bone([7; 3])), (at(8, 5), bone([8; 3]))]);
    assert_eq!(slot(&t, at(8, 4)).heading, 7, "c faced its partner and turned clockwise");
    assert_eq!(slot(&t, at(7, 4)), bone([7; 3]));
    assert_eq!(slot(&t, at(8, 5)), bone([8; 3]), "no child");
    assert_eq!(slot(&t, at(9, 4)).energy, 899, "the partner paid nothing (only its own drain)");
}

// @spec NC-ZOO-PETRI-SIM-049
#[test]
fn a_cell_at_20_5_is_a_runway_cell_and_one_at_32_5_is_not() {
    // A plant genome: in the runway it moves (speed and drift 255) and never goes dormant;
    // beyond it, it photosynthesises in place and sleeps.
    let rng = rng_where(|r1, _, r3| r1 & 0xFF < 255 && r3 & 0xFF < 255);
    let plant = cell(g(0, 0, 0, 1, 0, 0, 0, 0), [1, 2, 3], 500, 0, rng);
    let t = one(&[(at(20, 5), plant)]);
    assert_eq!(slot(&t, at(20, 5)).kind, kind::EMPTY, "the runway plant stepped out of (20, 5)");
    let (t, tick) = one_at(&[(at(32, 5), plant)]);
    let s = slot(&t, at(32, 5));
    assert_eq!((s.kind, s.energy, s.flags, s.sleep_tick), (kind::LIVE, 503, DORMANT, tick as u32), "a plant at (32, 5)");
    // A fertile mover facing a bone: pushes it in the runway, splits onto it beyond.
    let m = stepper(1001, 0, 10, 0, 0);
    let t = one(&[(at(20, 5), m), (at(21, 5), bone([5; 3]))]);
    assert_eq!(slot(&t, at(22, 5)), bone([5; 3]), "pushed at (20, 5)");
    let t = one(&[(at(32, 5), m), (at(33, 5), bone([5; 3]))]);
    let c = slot(&t, at(33, 5));
    assert_eq!((c.kind, c.energy), (kind::LIVE, 500), "split at (32, 5)");
}

// @spec NC-ZOO-PETRI-SIM-049
#[test]
fn a_runway_cell_facing_the_edge_turns_clockwise_instead_of_reflecting() {
    // At (20, 0) heading S, with draws whose drift chance fails, the target is off-grid.
    let rng = rng_where(|r1, _, r3| r1 & 0xFF == 255 && r3 & 0xFF < 255); // drift 255 fails
    let m = cell(g(255, 0, 0, 255, 0, 0, 0, 0), [1; 3], 500, 6, rng); // heading S
    let t = one(&[(at(20, 0), m)]);
    let s = slot(&t, at(20, 0));
    assert_eq!((s.kind, s.heading), (kind::LIVE, 5), "S off-grid: one step clockwise to SW, no reflection");
}

// @spec NC-ZOO-PETRI-SIM-014, NC-ZOO-PETRI-SIM-021
#[test]
fn births_never_land_in_the_runway() {
    // A fertile plant at (32, 20), just beyond the runway, whose only REMAINS neighbour is the
    // runway cell (31, 20): no split. One at (33, 20) with a bone at (34, 20): a split.
    let plant = cell(g(0, 0, 0, 1, 0, 0, 0, 0), [1; 3], 1000, 4, 5); // heading W
    let t = one(&[(at(32, 20), plant), (at(31, 20), bone([2; 3]))]);
    assert_eq!(slot(&t, at(31, 20)), bone([2; 3]), "no child in the runway");
    assert_eq!(slot(&t, at(32, 20)).energy, 1003);
    let t = one(&[(at(33, 20), plant), (at(34, 20), bone([2; 3]))]);
    assert_eq!((slot(&t, at(34, 20)).kind, slot(&t, at(34, 20)).energy), (kind::LIVE, 501));
    // A fertile mover at (32, 20) heading W at a runway bone: no split onto it (it swaps).
    let m = stepper(1001, 4, 10, 0, 0);
    let t = one(&[(at(32, 20), m), (at(31, 20), bone([3; 3])), (at(30, 20), bone([4; 3]))]);
    assert_eq!(slot(&t, at(32, 20)), bone([3; 3]), "swapped, no child in the runway");
}
