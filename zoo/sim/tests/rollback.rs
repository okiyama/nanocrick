//! Input log and rollback ring (NC-ZOO-RB-*, NC-ZOO-SP-006).
mod common;
use common::*;
use nc_datagen::SplitMix64;
use nc_zoo::consts::*;
use nc_zoo::sim::Ingest;

/// 16 non-predator entities in a 3 m square (interacting flock), spawned at tick 0.
fn flock(w: &mut World, seed: u64) {
    let recs = genesis(&mut w.enc, seed, 16, 0, 0, 2 << 20);
    for r in recs {
        assert_eq!(w.sim.ingest(&r), Ingest::Applied);
    }
}

// @spec NC-ZOO-RB-002
#[test]
fn ring_slot_t_holds_the_table_at_the_start_of_tick_t_for_every_tick_of_the_window() {
    let mut w = World::new(128);
    flock(&mut w, 0x52_4E47);
    assert!(w.sim.ring_slot(0).is_some());
    assert!(w.sim.ring_slot(1).is_none());
    let mut starts = vec![w.sim.ring_slot(0).unwrap().to_vec()];
    for t in 0..70u64 {
        w.tick();
        starts.push(w.sim.table().to_vec()); // table of tick t + 1 before its commands
        w.put(Cmd::set_rot(B + (t % 16) as u32, t as i32)); // commands never alter ring slots
    }
    assert_eq!(w.sim.current_tick(), 70);
    assert_eq!(w.sim.window_low(), 7);
    for t in 0..=80u64 {
        let slot = w.sim.ring_slot(t);
        if (7..=70).contains(&t) {
            let slot = slot.unwrap_or_else(|| panic!("tick {t} must be in the window"));
            assert_eq!(slot.len(), 128 * 64);
            assert!(slot == &starts[t as usize][..], "ring slot {t}");
        } else {
            assert!(slot.is_none(), "tick {t} is outside [7, 70]");
        }
    }
}

/// Commands that all pass the gate in every arrival order: SET_VELOCITY and SET_ROTATION on
/// entities 0..4 (same-tick collisions on one entity are common), plus a few ABILITYs of distinct
/// subjects (each at most once, so the cooldown gate is order-independent) when `lo >= 20`.
fn plan(seed: u64, lo: u64, hi: u64, n: usize) -> Vec<Cmd> {
    let mut rng = SplitMix64::new(seed);
    let mut cmds = Vec::new();
    for _ in 0..n {
        let tick = lo + rng.next() % (hi - lo + 1);
        let slot = B + (rng.next() % 4) as u32;
        let c = if rng.next() % 3 == 0 {
            Cmd::set_rot(slot, (rng.next() % 6001) as i32 - 3000)
        } else {
            Cmd::set_vel(slot, ((rng.next() % 6001) as i32 - 3000, (rng.next() % 6001) as i32 - 3000, (rng.next() % 6001) as i32 - 3000))
        };
        cmds.push(c.at(tick));
    }
    if lo >= 20 {
        for subject in B + 4..B + 8 {
            let tick = lo + rng.next() % (hi - lo + 1);
            cmds.push(Cmd::ability(subject, subject).at(tick));
        }
    }
    // Canonical order: ascending tick, ties in generation order.
    cmds.sort_by_key(|c| c.tick);
    cmds
}

/// A random arrival order of `cmds` that keeps the relative order of commands sharing a tick.
fn shuffled_keeping_tick_order(cmds: &[Cmd], seed: u64) -> Vec<Cmd> {
    let mut rng = SplitMix64::new(seed);
    let mut order: Vec<usize> = (0..cmds.len()).collect();
    for i in (1..order.len()).rev() {
        order.swap(i, (rng.next() % (i as u64 + 1)) as usize);
    }
    // Positions of each tick in the arrival sequence, refilled with that tick's commands in
    // canonical order.
    let mut out: Vec<Option<Cmd>> = vec![None; cmds.len()];
    let mut by_tick: std::collections::BTreeMap<u64, Vec<usize>> = Default::default();
    for (pos, &i) in order.iter().enumerate() {
        by_tick.entry(cmds[i].tick).or_default().push(pos);
    }
    for (tick, positions) in by_tick {
        let mut positions = positions;
        positions.sort_unstable();
        let canon: Vec<Cmd> = cmds.iter().copied().filter(|c| c.tick == tick).collect();
        for (p, c) in positions.into_iter().zip(canon) {
            out[p] = Some(c);
        }
    }
    out.into_iter().map(Option::unwrap).collect()
}

/// In-time delivery to `n_ticks`, returning the final world.
fn in_time(seed: u64, n_ticks: u64, cmds: &[Cmd]) -> World {
    let mut w = World::new(128);
    flock(&mut w, seed);
    for t in 0..=n_ticks {
        for c in cmds.iter().filter(|c| c.tick == t) {
            let r = w.send(*c);
            assert_eq!(r, Ingest::Applied, "in time {c:?}");
        }
        if t < n_ticks {
            w.tick();
        }
    }
    w
}

/// Ticks first, then every command late in `arrival` order.
fn all_late(seed: u64, n_ticks: u64, arrival: &[Cmd]) -> World {
    let mut w = World::new(128);
    flock(&mut w, seed);
    w.ticks(n_ticks);
    for c in arrival {
        let want = if c.tick < n_ticks { Ingest::Replayed } else { Ingest::Applied };
        assert_eq!(w.send(*c), want, "late {c:?}");
        assert_eq!(w.sim.current_tick(), n_ticks, "a late command leaves current_tick unchanged");
    }
    w
}

// @spec NC-ZOO-RB-003, NC-ZOO-RB-004
#[test]
fn late_commands_in_any_interleaving_give_the_same_table_as_in_time_delivery() {
    for seed in 1..=4u64 {
        let n = 30;
        let cmds = plan(0xB0B0 + seed, 0, n, 40);
        let want = in_time(0xF10C, n, &cmds);
        let got = all_late(0xF10C, n, &shuffled_keeping_tick_order(&cmds, seed));
        assert!(got.sim.table() == want.sim.table(), "seed {seed}: late delivery diverged");
        assert_eq!(got.sim.state_root(), want.sim.state_root());
    }
}

// @spec NC-ZOO-RB-004, NC-ZOO-RB-005
#[test]
fn equivalence_holds_when_the_window_wraps_the_64_slot_ring_and_the_input_log() {
    for seed in 1..=3u64 {
        let n = 100;
        let cmds = plan(0xC0DE + seed, 37, n, 60); // window [37, 100] spans two ring revolutions
        let want = in_time(0xF10D, n, &cmds);
        let got = all_late(0xF10D, n, &shuffled_keeping_tick_order(&cmds, seed * 7));
        assert!(got.sim.table() == want.sim.table(), "seed {seed}: wrapped late delivery diverged");
        assert_eq!(got.sim.state_root(), want.sim.state_root());
    }
}

// @spec NC-ZOO-RB-004
#[test]
fn a_mixed_in_time_and_late_arrival_is_equivalent_too() {
    // Even-indexed commands arrive as the clock passes their tick; the odd ones arrive late, at
    // the end, in a shuffled order. Per-tick relative order is kept by construction: the in-time
    // ones of a tick come first in canonical order, so only odd commands may be moved behind them.
    let n = 40;
    let cmds = plan(0x4D49_5845, 0, n, 50);
    let want = in_time(0xF10E, n, &cmds);
    let mut w = World::new(128);
    flock(&mut w, 0xF10E);
    // Commands of one tick must keep canonical order, so a command can arrive late only if every
    // later command of its tick also arrives late: mark per tick a suffix as late.
    let mut late: Vec<Cmd> = Vec::new();
    for t in 0..=n {
        let same: Vec<Cmd> = cmds.iter().copied().filter(|c| c.tick == t).collect();
        let keep = if t % 2 == 0 { same.len() / 2 } else { same.len() };
        for c in &same[..keep] {
            assert_eq!(w.send(*c), Ingest::Applied);
        }
        late.extend_from_slice(&same[keep..]);
        if t < n {
            w.tick();
        }
    }
    for c in shuffled_keeping_tick_order(&late, 99) {
        let want = if c.tick < n { Ingest::Replayed } else { Ingest::Applied };
        assert_eq!(w.send(c), want, "{c:?}");
    }
    assert!(w.sim.table() == want.sim.table(), "mixed delivery diverged");
}

// @spec NC-ZOO-RB-005
#[test]
fn a_bucket_is_cleared_when_the_clock_reaches_t_plus_64_and_never_by_replay() {
    let mut w = World::new(128);
    w.spawn(B, BOID, P0, (800, 0, 0), 100);
    w.spawn(B + 1, BOID, off(P0, (-8 << 20, 0, 0)), (800, 0, 0), 100);
    w.ticks(3);
    w.put(Cmd::damage(B, B, 5)); // bucket 3
    w.ticks(64); // current_tick 67: bucket 3 now serves tick 67
    assert_eq!(w.sim.current_tick(), 67);
    assert_eq!(w.ent(B).health, 95);
    w.put(Cmd::damage(B, B, 2)); // tick 67 shares bucket index 3
    assert_eq!(w.ent(B).health, 93);
    // A late command forces replay from tick 60 and a re-application of bucket 67: the old
    // damage (tick 3) must be gone, the new one applied exactly once.
    assert_eq!(w.send(Cmd::set_rot(B + 1, 5).at(60)), Ingest::Replayed);
    assert_eq!(w.ent(B).health, 93);
    assert_eq!(w.send(Cmd::set_rot(B + 1, 6).at(61)), Ingest::Replayed, "replay does not discard live buckets");
    assert_eq!(w.ent(B).health, 93);
}

// @spec NC-ZOO-SP-006
#[test]
fn a_barrier_modifies_neither_the_ring_nor_the_input_log() {
    let build = |barrier: bool| {
        let mut w = World::new(128);
        flock(&mut w, 0x42_4152);
        w.ticks(10);
        w.put(Cmd::set_vel(B, (700, -300, 120))); // bucket 10, before the barrier
        let ring10 = w.sim.ring_slot(10).unwrap().to_vec();
        if barrier {
            w.checkpoint();
            assert!(w.sim.ring_slot(10).unwrap() == &ring10[..], "ring slot 10 changed by the barrier");
            assert_eq!(w.sim.window_low(), 10);
            assert!(w.sim.ring_slot(9).is_none(), "the window now starts at the barrier tick");
        }
        w.ticks(3);
        // Late commands inside the new window replay from ring slot 10 and re-apply bucket 10,
        // which still holds the pre-barrier command.
        assert_eq!(w.send(Cmd::set_rot(B + 1, 77).at(10)), Ingest::Replayed);
        assert_eq!(w.send(Cmd::set_vel(B + 2, (-900, 900, -400)).at(11)), Ingest::Replayed);
        w
    };
    let (plain, with_barrier) = (build(false), build(true));
    assert!(plain.sim.table() == with_barrier.sim.table(), "the barrier changed the replay result");
    assert_eq!(plain.sim.state_root(), with_barrier.sim.state_root());
    assert_eq!(with_barrier.sim.last_barrier_tick(), 10);
}
