//! Rule-stage unit tests on hand-placed configurations (ants-design §4, §10.1).
mod common;
use common::*;
use nanocrick::TickHandler;
use nc_ants::consts::RuleSet;
use nc_ants::grid::{nearest_brute, Grid};
use nc_ants::prng::{draw, SplitMix64};
use nc_ants::rules::Stage;
use nc_ants::slots::{pack_cas, state, AntSlot, COMBAT_MASK, MOVE_MASK, PHEROMONE_MASK};
use std::sync::{Arc, Mutex};

const SC: u64 = 1024;

fn tick(rules: RuleSet, w: &nc_ants::WorldSlot, ants: &[(u32, AntSlot)]) -> nanocrick::StateTable {
    let t = table(SC, w, ants);
    handler(rules, SC).on_tick(1, 0, &t);
    t
}

fn toward(dx: i64, dy: i64, s: i64) -> (i64, i64) {
    let m = dx.abs().max(dy.abs());
    if m == 0 {
        (0, 0)
    } else {
        (dx * s / m, dy * s / m)
    }
}

// @spec NC-ZOO-ANTS-SIM-008
#[test]
fn rule_sets_run_their_stages_in_order() {
    assert_eq!(RuleSet::Basic.stages(), &[Stage::Move]);
    assert_eq!(RuleSet::Berserker.stages(), &[Stage::Move, Stage::Combat, Stage::Pheromone]);
    // Under basic only the move bytes change: a fighting, alarmed ant keeps health, timer, rage.
    let mut w = world();
    w.jitter_mm_s = 0;
    let mut a = ant(0, state::FIGHT, 50_000, 40_000);
    a.pheromone_timer = 7;
    let b = ant(1, state::FORAGE, 50_300, 40_000);
    let t = tick(RuleSet::Basic, &w, &[(1, a), (2, b)]);
    let s = slot(&t, 2);
    assert_eq!(s.health, 100);
    let s1 = slot(&t, 1);
    assert_eq!(s1.pheromone_timer, 7, "basic runs no pheromone stage");
    let t = tick(RuleSet::Berserker, &w, &[(1, a), (2, b)]);
    assert_eq!(slot(&t, 1).pheromone_timer, w.pheromone_ticks, "berserker runs pheromone");
}

// @spec NC-ZOO-ANTS-SIM-009
#[test]
fn move_draws_exactly_two_values_per_alive_ant_with_health() {
    let w = world();
    let mut dead = ant(0, state::DEAD, 10_000, 10_000);
    dead.health = 0;
    let mut dying = ant(0, state::FORAGE, 20_000, 10_000);
    dying.health = 0;
    let fighter = ant(0, state::FORAGE, 50_000, 40_000);
    let enemy = ant(1, state::CARRY, 50_100, 40_000);
    let lone = ant(1, state::IDLE, 90_000, 70_000);
    let ants = [(1, dead), (2, dying), (3, fighter), (4, enemy), (5, lone)];
    let t = tick(RuleSet::Basic, &w, &ants);
    for (i, a) in ants {
        let mut s = a.rng_state;
        if a.alive() && a.health > 0 {
            draw(&mut s);
            draw(&mut s);
        }
        assert_eq!(slot(&t, i).rng_state, s, "slot {i}");
    }
}

// @spec NC-ZOO-ANTS-SIM-010
#[test]
fn an_alive_ant_without_health_dies_in_place() {
    let w = world();
    for st in [state::IDLE, state::FORAGE, state::CARRY, state::FIGHT] {
        let mut a = ant(1, st, 30_000, 20_000);
        a.colony_and_state = pack_cas(1, st, 7);
        a.vel_x_mm_s = 500;
        a.vel_y_mm_s = -300;
        a.health = if st == state::FIGHT { -4 } else { 0 };
        let t = tick(RuleSet::Basic, &w, &[(3, a), (7, ant(0, state::FORAGE, 30_100, 20_000))]);
        let s = slot(&t, 3);
        assert_eq!(s.state(), state::DEAD);
        assert_eq!(s.colony(), 1);
        assert_eq!(s.target(), 0);
        assert_eq!((s.vel_x_mm_s, s.vel_y_mm_s), (0, 0));
        assert_eq!((s.pos_x_mm, s.pos_y_mm, s.rng_state), (a.pos_x_mm, a.pos_y_mm, a.rng_state));
    }
    // A corpse is never touched again.
    let mut d = ant(0, state::DEAD, 1_000, 1_000);
    d.health = -3;
    d.vel_x_mm_s = 9;
    let t = tick(RuleSet::Berserker, &w, &[(2, d)]);
    let mut expect = d;
    expect.rage = 0;
    expect.swarm_bias = 0;
    assert_eq!(slot(&t, 2), expect);
}

// @spec NC-ZOO-ANTS-SIM-011
#[test]
fn move_targets_the_nearest_alive_enemy_in_sense_range() {
    let mut w = world();
    w.jitter_mm_s = 0;
    let p = ant(0, state::FORAGE, 50_000, 40_000);
    let ants = [
        (1, p),
        (2, ant(1, state::FORAGE, 50_000 + 900, 40_000)), // 900
        (3, ant(0, state::FORAGE, 50_000 + 100, 40_000)), // same colony, ignored
        (4, {
            let mut d = ant(1, state::DEAD, 50_000 + 50, 40_000);
            d.health = 0;
            d
        }), // dead, ignored
        (5, ant(1, state::IDLE, 50_000, 40_000 - 600)), // 600: nearest
        (6, ant(1, state::FORAGE, 50_000 + 1_999, 40_000 + 100)), // 2001.5 > sense
    ];
    let t = tick(RuleSet::Basic, &w, &ants);
    let s = slot(&t, 1);
    assert_eq!((s.state(), s.target()), (state::FIGHT, 5));
    let (vx, vy) = toward(0, -600, 10_000);
    assert_eq!((s.vel_x_mm_s, s.vel_y_mm_s), (vx as i32, vy as i32));
    // Ties go to the lower slot index.
    let ants = [(9, p), (12, ant(1, state::FORAGE, 50_000 - 700, 40_000)), (11, ant(1, state::FORAGE, 50_000 + 700, 40_000))];
    let t = tick(RuleSet::Basic, &w, &ants);
    assert_eq!(slot(&t, 9).target(), 11);
    // Exactly at the sense radius counts.
    let ants = [(1, p), (2, ant(1, state::FORAGE, 50_000, 40_000 + 2_000))];
    let t = tick(RuleSet::Basic, &w, &ants);
    assert_eq!(slot(&t, 1).target(), 2);
}

// @spec NC-ZOO-ANTS-SIM-012
#[test]
fn move_runs_the_state_machine_without_an_enemy() {
    let mut w = world();
    w.jitter_mm_s = 0;
    w.forage_radius_mm = 10_000;
    w.nest_radius_mm = 3_000;
    let at = |st: u32, dx: i32| {
        let mut a = ant(0, st, 20_000 + dx, 40_000);
        a.home_x_mm = 20_000;
        a.colony_and_state = pack_cas(0, st, 33);
        a
    };
    let cases = [
        (at(state::IDLE, 0), state::FORAGE),
        (at(state::FIGHT, 0), state::FORAGE),
        (at(state::FORAGE, 9_999), state::FORAGE),
        (at(state::FORAGE, 10_000), state::CARRY),
        (at(state::CARRY, 3_000), state::FORAGE),
        (at(state::CARRY, 3_001), state::CARRY),
    ];
    for (k, (a, want)) in cases.into_iter().enumerate() {
        let t = tick(RuleSet::Basic, &w, &[(1, a)]);
        let s = slot(&t, 1);
        assert_eq!((s.state(), s.target()), (want, 0), "case {k}");
        if (a.state(), want) == (state::FORAGE, state::CARRY) || (a.state(), want) == (state::CARRY, state::CARRY) {
            let (vx, _) = toward(i64::from(a.home_x_mm - a.pos_x_mm), 0, 10_000);
            assert_eq!(s.vel_x_mm_s, vx as i32, "case {k} steers home");
        }
    }
}

// @spec NC-ZOO-ANTS-SIM-013
#[test]
fn move_clamps_integrates_and_reflects_at_walls() {
    let mut w = world();
    w.jitter_mm_s = 0;
    // Clamp and integrate: v = vel + bias, clamped to ±max, pos += v * dt / 1000.
    let mut a = ant(0, state::FORAGE, 50_000, 40_000);
    a.vel_x_mm_s = 30_000;
    a.vel_y_mm_s = -5_001;
    a.swarm_bias = ((-7i16 as u16 as u32) | (3u16 as u32) << 16) as i32;
    let t = tick(RuleSet::Basic, &w, &[(1, a)]);
    let s = slot(&t, 1);
    let (vx, vy) = (10_000i64, -5_001 + 3);
    assert_eq!((s.vel_x_mm_s, s.vel_y_mm_s), (vx as i32, vy as i32));
    assert_eq!((s.pos_x_mm, s.pos_y_mm), ((50_000 + vx * 50 / 1000) as i32, (40_000 + vy * 50 / 1000) as i32));
    // Truncating division toward zero for negative steps.
    let mut a = ant(0, state::FORAGE, 50_000, 40_000);
    a.vel_x_mm_s = -39;
    let s = slot(&tick(RuleSet::Basic, &w, &[(1, a)]), 1);
    assert_eq!(s.pos_x_mm, 50_000 + (-39 * 50 / 1000));
    // Walls: clamp into [0, extent - 1] and negate the clamped component.
    let mut a = ant(0, state::FORAGE, W - 100, 100);
    a.vel_x_mm_s = 10_000;
    a.vel_y_mm_s = -10_000;
    let s = slot(&tick(RuleSet::Basic, &w, &[(1, a)]), 1);
    assert_eq!((s.pos_x_mm, s.pos_y_mm), (W - 1, 0));
    assert_eq!((s.vel_x_mm_s, s.vel_y_mm_s), (-10_000, 10_000));
    // Jitter: r % (2J + 1) − J per component, from the two draws.
    let mut w = world();
    w.jitter_mm_s = 2_000;
    let a = ant(1, state::FORAGE, 50_000, 40_000);
    let s = slot(&tick(RuleSet::Basic, &w, &[(1, a)]), 1);
    let mut r = a.rng_state;
    let (r1, r2) = (draw(&mut r), draw(&mut r));
    let j = (r1 % 4001) as i32 - 2_000;
    let k = (r2 % 4001) as i32 - 2_000;
    assert_eq!((s.vel_x_mm_s, s.vel_y_mm_s), (j, k));
    assert_eq!((s.pos_x_mm, s.pos_y_mm), (50_000 + j * 50 / 1000, 40_000 + k * 50 / 1000));
}

fn fighter(colony: u32, x: i32, target: u32, rage: u32) -> AntSlot {
    let mut a = ant(colony, state::FIGHT, x, 40_000);
    a.colony_and_state = pack_cas(colony, state::FIGHT, target);
    a.rage = rage;
    a
}

// @spec NC-ZOO-ANTS-SIM-014
#[test]
fn combat_sums_bites_and_floors_health_at_zero() {
    let w = world(); // bite_damage 2, bite_radius 500, rage_div 8
    let mut victim = ant(1, state::FORAGE, 50_000, 40_000);
    victim.health = 10;
    let ants = [
        (1, victim),
        (2, fighter(0, 50_000 - 400, 1, 16)), // 2 + 2
        (3, fighter(0, 50_000 + 500, 1, 0)),  // 2 + 0 (exactly at bite radius)
        (4, fighter(0, 50_000 + 501, 1, 80)), // out of bite range
        (5, {
            let mut f = fighter(0, 50_000 + 10, 1, 80);
            f.health = 0;
            f
        }), // no health
        (6, fighter(1, 50_000 + 10, 1, 80)), // same colony
        (7, {
            let mut f = fighter(0, 50_000 + 10, 1, 80);
            f.colony_and_state = pack_cas(0, state::FORAGE, 1);
            f
        }), // not fighting
    ];
    let t = tick(RuleSet::Berserker, &w, &ants);
    assert_eq!(slot(&t, 1).health, 4);
    // A mobbed ant falls to 0, never below; negative health stays.
    let mut weak = victim;
    weak.health = 3;
    let t = tick(RuleSet::Berserker, &w, &[(1, weak), (2, fighter(0, 50_000, 1, 800))]);
    assert_eq!(slot(&t, 1).health, 0);
    let mut neg = victim;
    neg.health = -5;
    let t = tick(RuleSet::Berserker, &w, &[(1, neg), (2, fighter(0, 50_000, 1, 800))]);
    assert_eq!(slot(&t, 1).health, -5);
}

// @spec NC-ZOO-ANTS-SIM-015
#[test]
fn combat_grows_rage_while_fighting_and_clears_it_otherwise() {
    let mut w = world();
    w.rage_max = 255;
    let t = tick(
        RuleSet::Berserker,
        &w,
        &[(1, fighter(0, 10_000, 0, 254)), (2, fighter(0, 20_000, 0, 255)), (3, fighter(0, 30_000, 0, 999)), (4, {
            let mut a = ant(0, state::CARRY, 40_000, 40_000);
            a.rage = 77;
            a
        })],
    );
    assert_eq!(slot(&t, 1).rage, 255);
    assert_eq!(slot(&t, 2).rage, 255);
    assert_eq!(slot(&t, 3).rage, 255);
    assert_eq!(slot(&t, 4).rage, 0);
}

// @spec NC-ZOO-ANTS-SIM-016
#[test]
fn pheromone_timer_is_set_by_fighting_and_counts_down() {
    let w = world();
    let mut a = ant(0, state::FORAGE, 10_000, 10_000);
    a.pheromone_timer = 5;
    let mut b = ant(0, state::FORAGE, 30_000, 10_000);
    b.pheromone_timer = 0;
    let mut c = fighter(0, 50_000, 0, 0);
    c.pheromone_timer = 3;
    let mut d = ant(0, state::DEAD, 70_000, 10_000);
    d.health = 0;
    d.pheromone_timer = 9;
    let t = tick(RuleSet::Berserker, &w, &[(1, a), (2, b), (3, c), (4, d)]);
    assert_eq!(slot(&t, 1).pheromone_timer, 4);
    assert_eq!(slot(&t, 2).pheromone_timer, 0);
    assert_eq!(slot(&t, 3).pheromone_timer, w.pheromone_ticks);
    assert_eq!(slot(&t, 4).pheromone_timer, 8);
}

fn bias(bx: i16, by: i16) -> i32 {
    ((bx as u16 as u32) | (by as u16 as u32) << 16) as i32
}

// @spec NC-ZOO-ANTS-SIM-017
#[test]
fn pheromone_steers_foragers_toward_the_nearest_alarmed_nest_mate() {
    let w = world(); // sense 2000, swarm speed 5000
    let p = ant(0, state::FORAGE, 50_000, 40_000);
    let alarmed = |x: i32, y: i32| {
        let mut a = ant(0, state::CARRY, x, y);
        a.pheromone_timer = 2;
        a
    };
    let mut me = p;
    me.pheromone_timer = 9; // its own alarm does not count
    let ants = [
        (1, me),
        (2, alarmed(50_000 + 1_500, 40_000)),
        (3, alarmed(50_000, 40_000 - 300)), // nearest
        (4, ant(0, state::FORAGE, 50_000 + 10, 40_000)), // not alarmed
        (5, {
            let mut e = alarmed(50_000 + 5, 40_000);
            e.colony_and_state = pack_cas(1, state::CARRY, 0);
            e
        }), // other colony
    ];
    let t = tick(RuleSet::Berserker, &w, &ants);
    assert_eq!(slot(&t, 1).swarm_bias, bias(0, -5_000));
    // Diagonal: L∞ normalisation.
    let t = tick(RuleSet::Berserker, &w, &[(1, p), (2, alarmed(50_000 + 1_000, 40_000 + 500))]);
    assert_eq!(slot(&t, 1).swarm_bias, bias(5_000, 2_500));
    // Not foraging, or nobody alarmed in range: zero.
    let mut carry = p;
    carry.colony_and_state = pack_cas(0, state::CARRY, 0);
    carry.swarm_bias = 12345;
    let t = tick(RuleSet::Berserker, &w, &[(1, carry), (2, alarmed(50_000 + 100, 40_000))]);
    assert_eq!(slot(&t, 1).swarm_bias, 0);
    let mut lone = p;
    lone.swarm_bias = 12345;
    let t = tick(RuleSet::Berserker, &w, &[(1, lone), (2, alarmed(50_000 + 2_001, 40_000))]);
    assert_eq!(slot(&t, 1).swarm_bias, 0);
}

/// Bytes `i` of `a` and `b` that differ.
fn changed(a: &AntSlot, b: &AntSlot) -> u64 {
    let (x, y) = (bytemuck::bytes_of(a), bytemuck::bytes_of(b));
    (0..64).filter(|&i| x[i] != y[i]).fold(0, |m, i| m | 1 << i)
}

// @spec NC-ZOO-ANTS-SIM-007
#[test]
fn each_stage_writes_only_its_own_bytes_and_never_slot_zero_or_empty_slots() {
    assert_eq!(MOVE_MASK & COMBAT_MASK, 0);
    assert_eq!(MOVE_MASK & PHEROMONE_MASK, 0);
    assert_eq!(COMBAT_MASK & PHEROMONE_MASK, 0);
    assert_eq!(Stage::Move.mask(), 0x0000_0000_F00F_FFFF);
    assert_eq!(Stage::Combat.mask(), 0x0000_0F00_00F0_0000);
    assert_eq!(Stage::Pheromone.mask(), 0x0000_F000_0F00_0000);
    let w = world();
    for seed in 0..20 {
        let ants = random_ants(seed, 600, SC);
        for stage in [Stage::Move, Stage::Combat, Stage::Pheromone] {
            let t = table(SC, &w, &ants);
            let mut h = handler(RuleSet::Berserker, SC).with_stages(&[stage]);
            h.on_tick(1, 0, &t);
            assert_eq!(t.read_slot(0), *bytemuck::bytes_of(&w).first_chunk::<64>().unwrap(), "slot 0 is never written");
            let mut by_slot = vec![AntSlot::default(); SC as usize];
            for (i, a) in &ants {
                by_slot[*i as usize] = *a;
            }
            for i in 1..SC as u32 {
                let c = changed(&by_slot[i as usize], &slot(&t, i));
                assert_eq!(c & !stage.mask(), 0, "seed {seed} stage {stage:?} slot {i} changed bytes {c:#x}");
                if by_slot[i as usize].state() == state::EMPTY {
                    assert_eq!(c, 0, "empty slot {i} written");
                }
            }
        }
    }
}

// @spec NC-ZOO-ANTS-SIM-006
#[test]
fn every_stage_order_gives_the_same_table_because_stages_read_the_tick_start_copy() {
    let w = world();
    let orders: [[Stage; 3]; 6] = [
        [Stage::Move, Stage::Combat, Stage::Pheromone],
        [Stage::Move, Stage::Pheromone, Stage::Combat],
        [Stage::Combat, Stage::Move, Stage::Pheromone],
        [Stage::Combat, Stage::Pheromone, Stage::Move],
        [Stage::Pheromone, Stage::Move, Stage::Combat],
        [Stage::Pheromone, Stage::Combat, Stage::Move],
    ];
    for seed in 0..25 {
        let ants = random_ants(100 + seed, 800, SC);
        let mut results = Vec::new();
        for o in &orders {
            let t = table(SC, &w, &ants);
            let mut h = handler(RuleSet::Berserker, SC).with_stages(o);
            for k in 1..=3 {
                h.on_tick(k, 0, &t);
            }
            results.push(t.as_bytes().to_vec());
        }
        for r in &results[1..] {
            assert!(r == &results[0], "seed {seed}: stage order changed the table");
        }
    }
}

// @spec NC-ZOO-ANTS-SIM-006
#[test]
fn the_tick_start_copy_is_taken_after_a_pending_dvr_load() {
    let w = world();
    let bytes = SC as usize * 64;
    let dvr = Arc::new(Mutex::new(nc_ants::dvr::DvrRing::new(4, bytes)));
    let frames = Arc::new(nc_ants::frames::Frames::new(bytes));
    let snap = table(SC, &w, &[(1, ant(0, state::FORAGE, 1_234, 5_678))]);
    dvr.lock().unwrap().capture(1, 4, &snap.as_bytes()[..bytes]);
    dvr.lock().unwrap().set_pending_load(Some(0));
    let seen = Arc::new(Mutex::new(None));
    let seen2 = seen.clone();
    let mut h = nc_ants::rules::AntRules::new(RuleSet::Basic, consts(), SC, 20, dvr.clone(), frames).with_probe(move |_, prev| {
        *seen2.lock().unwrap() = Some((prev[1].pos_x_mm, prev[1].pos_y_mm));
    });
    let live = table(SC, &w, &[(1, ant(0, state::FORAGE, 9_999, 9_999))]);
    h.on_tick(5, 0, &live);
    assert_eq!(*seen.lock().unwrap(), Some((1_234, 5_678)));
    assert_eq!(dvr.lock().unwrap().pending_load(), None);
}

// @spec NC-ZOO-ANTS-SIM-018
#[test]
fn grid_queries_equal_a_brute_force_scan() {
    let mut r = SplitMix64(99);
    for round in 0..200 {
        let c = [1u32, 7, 500, 2_000, 4_096][round % 5];
        let (w, h) = ([1i32, 50, 10_000, 99_999][round % 4], [1i32, 3_000, 77_777][round % 3]);
        let n = 1 + (r.next() % 900) as usize;
        let mut prev = vec![AntSlot::default(); n + 1];
        for a in prev.iter_mut().skip(1) {
            let pick = |r: &mut SplitMix64, ext: i32| match r.next() % 6 {
                0 => 0,
                1 => ext - 1,
                2 => ((r.next() % (ext as u64 / c as u64 + 1)) as i64 * c as i64).min(ext as i64 - 1) as i32, // cell edge
                3 => (((r.next() % (ext as u64 / c as u64 + 1)) as i64 * c as i64) - 1).clamp(0, ext as i64 - 1) as i32,
                _ => (r.next() % ext as u64) as i32,
            };
            a.pos_x_mm = pick(&mut r, w);
            a.pos_y_mm = pick(&mut r, h);
            let st = [state::EMPTY, state::IDLE, state::FORAGE, state::CARRY, state::FIGHT, state::DEAD][(r.next() % 6) as usize];
            a.colony_and_state = pack_cas((r.next() & 1) as u32, st, 0);
            a.pheromone_timer = (r.next() % 2) as u32;
        }
        let mut g = Grid::new(n + 1);
        g.rebuild(&prev, c, w, h);
        for _ in 0..50 {
            let i = 1 + (r.next() % n as u64) as usize;
            let (px, py) = (prev[i].pos_x_mm, prev[i].pos_y_mm);
            let colony = prev[i].colony();
            let radius = (r.next() % (u64::from(c) + 1)) as u32;
            let enemy = |_: u32, a: &AntSlot| a.alive() && a.colony() != colony;
            let mate = |j: u32, a: &AntSlot| j != i as u32 && a.alive() && a.colony() == colony && a.pheromone_timer > 0;
            assert_eq!(g.nearest(&prev, px, py, radius, enemy), nearest_brute(&prev, px, py, radius, enemy), "round {round}");
            assert_eq!(g.nearest(&prev, px, py, radius, mate), nearest_brute(&prev, px, py, radius, mate), "round {round}");
            // The per-query grids the rule stages use.
            let mut ge = Grid::new(n + 1);
            ge.rebuild_where(&prev, c, w, h, |a| a.colony() != colony);
            assert_eq!(ge.nearest_except(px, py, radius, 0), nearest_brute(&prev, px, py, radius, enemy), "round {round}");
            let mut gm = Grid::new(n + 1);
            gm.rebuild_where(&prev, c, w, h, |a| a.colony() == colony && a.pheromone_timer > 0);
            assert_eq!(gm.nearest_except(px, py, radius, i as u32), nearest_brute(&prev, px, py, radius, mate), "round {round}");
        }
    }
}

// @spec NC-ZOO-ANTS-SIM-001
#[test]
fn slot_views_are_64_byte_pod_structs_with_the_designed_offsets() {
    use nc_ants::slots::WorldSlot;
    assert_eq!((std::mem::size_of::<AntSlot>(), std::mem::align_of::<AntSlot>()), (64, 64));
    assert_eq!((std::mem::size_of::<WorldSlot>(), std::mem::align_of::<WorldSlot>()), (64, 64));
    let a = AntSlot {
        pos_x_mm: 0x0302_0100,
        pos_y_mm: 0x0706_0504,
        vel_x_mm_s: 0x0B0A_0908,
        vel_y_mm_s: 0x0F0E_0D0C,
        colony_and_state: 0x1312_1110,
        health: 0x1716_1514,
        pheromone_timer: 0x1B1A_1918,
        rng_state: 0x1F1E_1D1C,
        home_x_mm: 0x2322_2120,
        home_y_mm: 0x2726_2524,
        rage: 0x2B2A_2928,
        swarm_bias: 0x2F2E_2D2C,
        _reserved: std::array::from_fn(|i| 48 + i as u8),
    };
    let b = bytemuck::bytes_of(&a);
    assert!(b.iter().enumerate().all(|(i, &x)| x == i as u8), "little-endian fields at bytes 0..64 in order");
    let w: WorldSlot = bytemuck::cast(std::array::from_fn::<u32, 16, _>(|i| i as u32));
    assert_eq!((w.version, w.sense_radius_mm, w.dt_ms, w.max_speed_mm_s, w.jitter_mm_s), (0, 1, 2, 3, 4));
    assert_eq!((w.bite_damage, w.bite_radius_mm, w.rage_div, w.rage_max), (5, 6, 7, 8));
    assert_eq!((w.forage_radius_mm, w.nest_radius_mm, w.pheromone_ticks, w.swarm_speed_mm_s, w._reserved), (9, 10, 11, 12, [13, 14, 15]));
}
