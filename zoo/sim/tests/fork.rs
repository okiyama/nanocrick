//! Fork instances (NC-ZOO-SIM-032 to 035, and the clauses they amend: NC-ZOO-ABI-003 to 005, RB-002, SIM-002, SIM-014,
//! SIM-017, IN-004, SP-001). A fork instance is a simulation without a rollback ring and without an image buffer whose
//! table is loaded from a verbatim table and a tick (`Sim::new_fork`, `Sim::load_fork`); `entity_pos` and `diff_count`
//! are the Rust forms of `nz_entity_pos` and `nz_diff_count`.
mod common;
use common::*;
use nc_abi::{bytemuck, AudioEvent, EntityState, SavepointHeader, WireRecord};
use nc_zoo::consts::*;
use nc_zoo::encode::Encoder;
use nc_zoo::gen::{generate, Scenario};
use nc_zoo::sim::{Ingest, RestoreError, Sim};
use sha2::{Digest, Sha256};
use std::alloc::{GlobalAlloc, Layout, System};
use std::cell::Cell;

// Per-thread allocation counter (tests run in parallel threads).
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

/// The generator's genesis for a small park: 28 trees, 600 boids, 60 bugs and the harrier in 1,024 slots (slots `64 ..= 723`
/// hold boids and bugs, the harrier takes slot 724 and three genesis ticks leave `current_tick = 3`).
const SC: Scenario = Scenario { seed: 0x464F_524B, slot_count: 1024, boids: 600, bugs: 60, ticks: 0, checkpoint_every: 0, genesis_only: true };
const N: u32 = SC.slot_count;
const G: u64 = 3;
/// The first slot after the harrier: dead after the genesis.
const SPARE: u32 = B + SC.boids + SC.bugs + 1;

/// A live instance after the generator's genesis: no barrier, `current_tick = 3`.
fn genesis_world() -> World {
    let mut w = World::new(N);
    for r in generate(&SC) {
        let o = w.sim.ingest(&r);
        assert!(matches!(o, Ingest::Applied | Ingest::Tick), "genesis record: {o:?}");
    }
    assert_eq!(w.sim.current_tick(), G);
    w
}

fn fork_world(slot_count: u32) -> World {
    World { sim: Sim::new_fork(slot_count).expect("a fork instance"), enc: Encoder::new() }
}

/// A fork instance loaded with `table` at `tick`.
fn fork_from(table: &[u8], tick: u64) -> World {
    let mut f = fork_world((table.len() / 64) as u32);
    assert_eq!(f.sim.load_fork(table, tick), Ok(()));
    f
}

fn empty_digest() -> [u8; 32] {
    Sha256::new().finalize().into()
}

/// Everything observable about an instance that a refused call must leave alone.
struct Snap {
    table: Vec<u8>,
    tick: u64,
    barrier: u64,
    epoch: u64,
    index: u64,
    dlq: u64,
    reason: u16,
    dlq_len: usize,
    digest: [u8; 32],
    dropped: u64,
    stopped: bool,
    image: Option<Vec<u8>>,
}
fn snap(s: &Sim) -> Snap {
    Snap {
        table: s.table().to_vec(),
        tick: s.current_tick(),
        barrier: s.last_barrier_tick(),
        epoch: s.epoch(),
        index: s.ingress_index(),
        dlq: s.dlq_count(),
        reason: s.last_dlq_reason(),
        dlq_len: s.dlq_len(),
        digest: s.dlq_digest(),
        dropped: s.audio_dropped(),
        stopped: s.stopped(),
        image: s.committed_image().map(<[u8]>::to_vec),
    }
}
fn assert_same(a: &Snap, b: &Snap, what: &str) {
    assert!(a.table == b.table, "{what}: table");
    assert_eq!((a.tick, a.barrier, a.epoch, a.index), (b.tick, b.barrier, b.epoch, b.index), "{what}: tick, barrier tick, epoch, ingress index");
    assert_eq!((a.dlq, a.reason, a.dlq_len, a.digest), (b.dlq, b.reason, b.dlq_len, b.digest), "{what}: DLQ");
    assert_eq!((a.dropped, a.stopped), (b.dropped, b.stopped), "{what}: audio_dropped, stopped");
    assert!(a.image == b.image, "{what}: committed image");
}

/// Uses a fork instance hard: five ticks of 128 predator spawns and 128 despawns (an audio ring that overflows, every one of those
/// ticks' buckets full), a poison record, a gate reject, a checkpoint, and a full bucket at the final tick. Leaves it running.
fn dirty(f: &mut World) {
    for _ in 0..5 {
        for k in 0..128u32 {
            f.put(Cmd::spawn(800 + k, PREDATOR, (0, 0, 11 << 20), (1200, 0, 0), 1));
        }
        for k in 0..128u32 {
            f.put(Cmd::despawn(800 + k));
        }
        f.tick();
    }
    let t = f.sim.current_tick();
    let poison = f.enc.poison();
    assert_eq!(f.sim.ingest(&poison), Ingest::DeadLettered { reason: 1, op_index: 0xFF });
    let past = f.rec(Cmd::set_rot(B, 1).at(t - 1));
    f.assert_gate_rejects(&past, "a command for a past tick");
    let cp = cp_rec(&mut f.enc, 1, t);
    f.assert_dead_lettered(&cp, 10, 0xFF, "a checkpoint");
    for k in 0..MAX_COMMANDS_PER_TICK as i32 {
        f.put(Cmd::set_rot(B, k));
    }
    let full = f.rec(Cmd::set_rot(B, 1).at(t));
    f.assert_gate_rejects(&full, "a command for a full bucket");
}

// ---- construction (NC-ZOO-SIM-032, NC-ZOO-SIM-017) ----------------------------------------------------------------

// @spec NC-ZOO-SIM-032
#[test]
fn a_fork_instance_is_constructed_exactly_when_a_live_instance_is() {
    for n in [0u32, 1, 2, 64, 1000, MAX_SLOT_COUNT + 1, u32::MAX] {
        assert_eq!(Sim::new_fork(n).is_some(), Sim::new(n).is_some(), "slot_count {n}");
    }
    assert!(Sim::new_fork(0).is_none());
    assert!(Sim::new_fork(MAX_SLOT_COUNT + 1).is_none());
    assert!(Sim::new_fork(MAX_SLOT_COUNT).is_some());
    let f = Sim::new_fork(130).unwrap();
    assert!(f.is_fork());
    assert_eq!(f.slot_count(), 130);
    assert!(!Sim::new(130).unwrap().is_fork());
}

// @spec NC-ZOO-SIM-032, NC-ZOO-SIM-017, NC-ZOO-SIM-002, NC-ZOO-RB-002
#[test]
fn a_fresh_fork_holds_the_construction_state_of_a_live_instance_but_has_no_ring_and_no_image() {
    let (f, l) = (Sim::new_fork(300).unwrap(), Sim::new(300).unwrap());
    assert_eq!(f.table().len(), 300 * 64);
    assert!(f.table().iter().all(|&b| b == 0), "an all-zero table");
    assert_eq!(f.state_root(), l.state_root());
    assert_eq!((f.current_tick(), f.last_barrier_tick(), f.epoch(), f.ingress_index()), (0, 0, 0, 0));
    assert_eq!((f.dlq_count(), f.last_dlq_reason(), f.dlq_len(), f.audio_dropped()), (0, 0, 0, 0));
    assert_eq!(f.dlq_digest(), empty_digest());
    assert!(!f.stopped());
    assert!(f.committed_image().is_none(), "no committed image");
    assert!(l.ring_slot(0).is_some(), "a live instance holds ring slot 0 (NC-ZOO-SIM-017)");
    assert!(f.ring_slot(0).is_none(), "a fork instance has no ring");
}

// ---- load_fork (NC-ZOO-SIM-032) ------------------------------------------------------------------------------------

// @spec NC-ZOO-SIM-032
#[test]
fn load_fork_copies_the_table_and_sets_every_named_field_of_a_used_instance() {
    let mut donor = genesis_world();
    donor.ticks(4);
    let table = donor.sim.table().to_vec();
    let mut f = fork_from(&table, G); // another table and clock first
    dirty(&mut f);
    let eos = eos_rec(&mut f.enc);
    assert_eq!(f.sim.ingest(&eos), Ingest::EndOfStream);
    assert!(f.sim.stopped());
    let c0 = G; // the first of the full buckets; tick 3 + 64 shares its index
    assert!(f.sim.audio_dropped() > 0 && f.sim.dlq_count() > 0 && f.sim.ingress_index() > 0 && f.sim.last_dlq_reason() != 0);
    let lt = c0 + 64;
    assert_eq!(f.sim.load_fork(&table, lt), Ok(()));
    assert!(f.sim.table() == &table[..], "the table is the given bytes");
    assert_eq!((f.sim.current_tick(), f.sim.last_barrier_tick()), (lt, lt));
    assert_eq!((f.sim.epoch(), f.sim.ingress_index()), (0, 0));
    assert_eq!((f.sim.dlq_count(), f.sim.last_dlq_reason(), f.sim.audio_dropped()), (0, 0, 0));
    assert_eq!((f.sim.dlq_len(), f.sim.dlq_recent().len()), (0, 0), "an empty DLQ ring");
    assert!(f.sim.dlq_at(0).is_none());
    assert_eq!(f.sim.dlq_digest(), empty_digest(), "a fresh dlq_digest");
    assert!(f.sim.committed_image().is_none());
    let mut buf = [<AudioEvent as bytemuck::Zeroable>::zeroed(); 64];
    assert_eq!(f.sim.drain_audio(&mut buf), 0, "an empty audio ring");
    assert!(!f.sim.stopped(), "the stopped state is cleared");
    // The input log's buckets are empty: the load tick shares its bucket with a full one, and takes 256 commands.
    for k in 0..MAX_COMMANDS_PER_TICK as i32 {
        f.put(Cmd::set_rot(B, k));
    }
    let full = f.rec(Cmd::set_rot(B, 1).at(lt));
    f.assert_gate_rejects(&full, "the 257th command of the tick");
    f.tick();
    assert_eq!(f.sim.current_tick(), lt + 1);
}

// @spec NC-ZOO-SIM-032
#[test]
fn a_load_may_be_repeated_on_the_same_instance_after_any_records_and_equals_a_fresh_fork() {
    let mut donor = genesis_world();
    donor.ticks(4);
    let first = donor.sim.table().to_vec();
    donor.ticks(12);
    let second = donor.sim.table().to_vec();
    let lt = donor.sim.current_tick();

    let mut used = fork_from(&first, G);
    dirty(&mut used);
    let eos = eos_rec(&mut used.enc);
    assert_eq!(used.sim.ingest(&eos), Ingest::EndOfStream);
    assert_eq!(used.sim.load_fork(&second, lt), Ok(()));
    let mut fresh = fork_from(&second, lt);
    assert_same(&snap(&used.sim), &snap(&fresh.sim), "after the repeated load");

    // The same records give the same results and the same states, an END_OF_STREAM included, and a third load does it again.
    let mut enc = Encoder::new();
    let recs: Vec<WireRecord> = vec![
        Cmd::set_vel(B + 2, (900, 0, 0)).at(lt).rec(&mut enc),
        Cmd::spawn(SPARE, PREDATOR, (0, 0, 11 << 20), (1200, 0, 0), 1).at(lt).rec(&mut enc),
        tick_rec(&mut enc, lt),
        enc.poison(),
        Cmd::set_rot(B + 3, 77).at(lt + 1).rec(&mut enc),
        Cmd::set_rot(B + 3, 78).at(lt).rec(&mut enc), // a past tick
        cp_rec(&mut enc, 1, lt + 1),
        tick_rec(&mut enc, lt + 1),
        tick_rec(&mut enc, lt + 2),
        eos_rec(&mut enc),
        tick_rec(&mut enc, lt + 3), // ignored: stopped
    ];
    for round in 0..2 {
        for (i, r) in recs.iter().enumerate() {
            let (x, y) = (used.sim.ingest(r), fresh.sim.ingest(r));
            assert_eq!(x, y, "round {round}, record {i}");
            assert_same(&snap(&used.sim), &snap(&fresh.sim), &format!("round {round}, record {i}"));
        }
        assert!(used.sim.stopped() && fresh.sim.stopped());
        assert_eq!(used.sim.load_fork(&second, lt), Ok(()));
        assert_eq!(fresh.sim.load_fork(&second, lt), Ok(()));
        assert_same(&snap(&used.sim), &snap(&fresh.sim), &format!("after load {round}"));
    }
}

// @spec NC-ZOO-SIM-032
#[test]
fn a_load_with_a_wrong_length_or_into_a_live_instance_is_refused_as_config_and_changes_nothing() {
    let mut donor = genesis_world();
    donor.ticks(2);
    let table = donor.sim.table().to_vec();
    let mut f = fork_from(&table, G);
    dirty(&mut f);
    let mut twin = fork_from(&table, G);
    dirty(&mut twin);
    let before = snap(&f.sim);
    assert_same(&before, &snap(&twin.sim), "the twins start alike");
    let n64 = N as usize * 64;
    for len in [0, 1, n64 - 64, n64 - 1, n64 + 1, n64 + 64, 2 * n64, n64 / 2] {
        assert_eq!(f.sim.load_fork(&vec![0u8; len], 99), Err(RestoreError::Config), "length {len}");
        assert_same(&snap(&f.sim), &before, &format!("length {len}"));
    }
    // A live instance refuses a well-formed table, and is not changed.
    let mut live = genesis_world();
    live.ticks(3);
    let live_before = snap(&live.sim);
    assert_eq!(live.sim.load_fork(&table, 99), Err(RestoreError::Config));
    assert_same(&snap(&live.sim), &live_before, "a live instance");
    // The refusals left the fork exactly as an untouched twin: the same records give the same results.
    let mut enc = Encoder::new();
    let recs = [Cmd::set_vel(B + 1, (500, 500, 0)).at(f.sim.current_tick()).rec(&mut enc), tick_rec(&mut enc, f.sim.current_tick()), enc.poison()];
    for r in &recs {
        assert_eq!(f.sim.ingest(r), twin.sim.ingest(r));
    }
    assert_same(&snap(&f.sim), &snap(&twin.sim), "after the refusals");
}

/// `table` with `mutate` applied to a copy.
fn mutated(table: &[u8], mutate: impl Fn(&mut [u8])) -> Vec<u8> {
    let mut t = table.to_vec();
    mutate(&mut t);
    t
}

// @spec NC-ZOO-SIM-032, NC-ZOO-SIM-014
#[test]
fn a_load_with_a_slot_out_of_bounds_is_refused_as_slot_bounds_and_changes_nothing() {
    let mut donor = genesis_world();
    donor.ticks(2);
    let table = donor.sim.table().to_vec();
    let (dead, live) = (40usize, B as usize + 1); // slot 40 is dead (static region, all zero); slot 65 is an alive boid
    assert_eq!(entity_at(&table, dead).state_flags & ALIVE, 0);
    assert_eq!(entity_at(&table, live).state_flags & ALIVE, ALIVE);
    let set32 = |t: &mut [u8], slot: usize, off: usize, v: i32| t[slot * 64 + off..slot * 64 + off + 4].copy_from_slice(&v.to_le_bytes());
    let (wi, zm) = (W as i32, Z_MAX as i32);
    let mut cases: Vec<(String, Vec<u8>)> = Vec::new();
    for (name, slot) in [("dead", dead), ("alive", live)] {
        for (field, off, v) in [
            ("pos_x > W", 0, wi + 1),
            ("pos_x < -W", 0, -wi - 1),
            ("pos_y > W", 4, wi + 1),
            ("pos_y < -W", 4, -wi - 1),
            ("vel_x > 7200", 8, 7201),
            ("vel_y < -7200", 12, -7201),
            ("pos_z > Z_MAX", 40, zm + 1),
            ("pos_z < 0", 40, -1),
            ("vel_z > 7200", 44, 7201),
            ("vel_z < -7200", 44, -7201),
        ] {
            cases.push((format!("{name}: {field}"), mutated(&table, |t| set32(t, slot, off, v))));
        }
        cases.push((format!("{name}: entity_type 4"), mutated(&table, |t| t[slot * 64 + 24] = 4)));
        cases.push((format!("{name}: entity_type 0x100"), mutated(&table, |t| t[slot * 64 + 25] = 1)));
        cases.push((format!("{name}: anim_state 4"), mutated(&table, |t| t[slot * 64 + 26] = 4)));
        cases.push((format!("{name}: a PREDATOR with anim_state 2"), mutated(&table, |t| { t[slot * 64 + 24] = PREDATOR as u8; t[slot * 64 + 26] = 2; })));
        cases.push((format!("{name}: SHIELDED bit"), mutated(&table, |t| set32(t, slot, 28, (ALIVE | SHIELDED) as i32))));
        cases.push((format!("{name}: flag bit 31"), mutated(&table, |t| set32(t, slot, 28, i32::MIN | ALIVE as i32))));
        for byte in [48usize, 63] {
            cases.push((format!("{name}: reserved byte {byte}"), mutated(&table, |t| t[slot * 64 + byte] = 0x80)));
        }
    }
    cases.push(("alive with health 0".into(), mutated(&table, |t| set32(t, live, 20, 0))));
    cases.push(("alive with health < 0".into(), mutated(&table, |t| set32(t, live, 20, -4))));
    // The static region: a mobile entity alive at a static slot, a tree alive at a mobile slot, a moving tree.
    let boid = entity_at(&table, live);
    let place = |t: &mut [u8], slot: usize, e: EntityState| t[slot * 64..(slot + 1) * 64].copy_from_slice(bytemuck::bytes_of(&e));
    cases.push(("an alive BOID at slot 3".into(), mutated(&table, |t| place(t, 3, boid))));
    cases.push(("an alive TREE at slot 64".into(), mutated(&table, |t| place(t, 64, EntityState { entity_type: TREE, vel_x_mm_s: 0, vel_y_mm_s: 0, vel_z_mm_s: 0, ..boid }))));
    cases.push(("an alive TREE that moves".into(), mutated(&table, |t| place(t, 5, EntityState { entity_type: TREE, vel_x_mm_s: 1, vel_y_mm_s: 0, vel_z_mm_s: 0, ..boid }))));

    let mut f = fork_from(&table, G);
    dirty(&mut f);
    let before = snap(&f.sim);
    for (what, bad) in &cases {
        assert_eq!(f.sim.load_fork(bad, 99), Err(RestoreError::SlotBounds), "{what}");
        assert_same(&snap(&f.sim), &before, what);
    }
    // Both refusals at once: the length (a configuration matter) decides first, as does a live instance with a bad slot.
    let long = [mutated(&table, |t| set32(t, live, 0, wi + 1)), vec![0u8; 64]].concat();
    assert_eq!(f.sim.load_fork(&long, 99), Err(RestoreError::Config));
    let mut live_world = genesis_world();
    assert_eq!(live_world.sim.load_fork(&cases[0].1, 99), Err(RestoreError::Config));
    assert_same(&snap(&f.sim), &before, "length before bounds");
    // The boundary values are valid, a dead slot may hold health <= 0, and the generated park (trees, boids, bugs, a harrier) loads.
    let mut e = entity_at(&table, 210);
    e.pos_x_um = wi;
    e.pos_y_um = -wi;
    e.pos_z_um = zm;
    e.vel_x_mm_s = 7200;
    e.vel_y_mm_s = -7200;
    e.vel_z_mm_s = -7200;
    e.health = 1;
    e.state_flags = ALIVE | HIT_FLASH;
    let ok = mutated(&table, |t| {
        place(t, 210, e);
        place(t, 211, EntityState { health: -5, state_flags: 0, pos_z_um: 0, ..e });
        place(t, 5, EntityState { entity_type: TREE, anim_state: 3, vel_x_mm_s: 0, vel_y_mm_s: 0, vel_z_mm_s: 0, ..e });
    });
    assert_eq!(f.sim.load_fork(&ok, 99), Ok(()));
    assert!(f.sim.table() == &ok[..]);
    assert_eq!(f.sim.load_fork(&table, 99), Ok(()));
}

// @spec NC-ZOO-SIM-032, NC-ZOO-SIM-013
#[test]
fn a_load_and_the_ingest_and_tick_paths_of_a_fork_allocate_nothing() {
    let mut donor = genesis_world();
    donor.ticks(6);
    let table = donor.sim.table().to_vec();
    let t = donor.sim.current_tick();
    let mut f = fork_from(&table, t);
    let mut enc = Encoder::new();
    let stream: Vec<WireRecord> = vec![
        Cmd::spawn(SPARE, PREDATOR, (0, 0, 11 << 20), (1200, 0, 0), 1).at(t).rec(&mut enc), // ROAR
        Cmd::ability(B + 1, B + 1).at(t).rec(&mut enc),                                      // WHOOSH
        Cmd::damage(B + 2, B + 3, 5).at(t).rec(&mut enc),                                    // POP
        Cmd::despawn(B + 4).at(t).rec(&mut enc),                                             // BLIP
        enc.poison(),
        Cmd::set_rot(B + 5, 9).at(t - 1).rec(&mut enc), // a past tick: the gate
        cp_rec(&mut enc, 1, t),                         // a checkpoint: refused
        tick_rec(&mut enc, t),
        Cmd::set_vel(B + 6, (300, -300, 0)).at(t + 1).rec(&mut enc),
        tick_rec(&mut enc, t + 1),
        tick_rec(&mut enc, t + 2),
        eos_rec(&mut enc),
        tick_rec(&mut enc, t + 3), // ignored
    ];
    let mut buf = [<AudioEvent as bytemuck::Zeroable>::zeroed(); 64];
    let mut heard = 0;
    let before = allocs();
    for _ in 0..3 {
        f.sim.load_fork(&table, t).unwrap();
        for r in &stream {
            f.sim.ingest(r);
            heard += f.sim.drain_audio(&mut buf);
        }
    }
    let after = allocs();
    assert!(heard >= 12, "the stream must exercise audio, heard {heard}");
    assert!(f.sim.dlq_count() >= 3 && f.sim.stopped(), "the stream must exercise the DLQ and the stop");
    assert_eq!(after - before, 0, "heap allocations while loading and ingesting");
}

// @spec NC-ZOO-SIM-032, NC-ZOO-ABI-004
#[test]
fn a_restore_on_a_fork_instance_is_refused_as_config_whatever_the_image_and_changes_nothing() {
    let mut donor = genesis_world();
    donor.ticks(4);
    donor.checkpoint();
    let img = donor.sim.committed_image().unwrap().to_vec();
    assert_eq!(Sim::new(N).unwrap().restore(&img), Ok(()), "a live instance takes the image");
    let mut f = fork_from(donor.sim.table(), donor.sim.current_tick());
    dirty(&mut f);
    let before = snap(&f.sim);
    let header: SavepointHeader = bytemuck::pod_read_unaligned(&img[..128]);
    let mut flipped = img.clone();
    flipped[4096 + 100] ^= 1;
    for (what, bad) in [("a valid image", img.clone()), ("a corrupt image", flipped), ("garbage", vec![0xAB; 8192]), ("an empty image", Vec::new())] {
        assert_eq!(f.sim.restore(&bad), Err(RestoreError::Config), "{what}");
        assert_same(&snap(&f.sim), &before, what);
    }
    assert_eq!(f.sim.adopt_restored(&header), Err(RestoreError::Config), "the native restore path");
    assert_same(&snap(&f.sim), &before, "adopt_restored");
}

// ---- the command gate, CHECKPOINT, ring, TICK and END_OF_STREAM (NC-ZOO-SIM-033, NC-ZOO-IN-004, NC-ZOO-SP-001) ---------

// @spec NC-ZOO-SIM-033, NC-ZOO-IN-004
#[test]
fn a_fork_accepts_a_command_only_for_the_current_tick() {
    let mut live = genesis_world();
    live.ticks(5);
    let t = live.sim.current_tick();
    let mut f = fork_from(live.sim.table(), t);
    assert_eq!(f.sim.window_low(), t, "the window is the single tick [current_tick, current_tick]");
    f.ticks(5);
    live.ticks(5);
    let now = f.sim.current_tick();
    assert_eq!(f.sim.window_low(), now);
    // Past ticks (the load tick and the ticks the live instance still takes), a future tick and a stamp that is not target * TICK_NS.
    for target in [now - 1, now - 4, t, t - 1, 2, 1, 0] {
        let r = f.rec(Cmd::set_rot(B, 5).at(target));
        f.assert_gate_rejects(&r, &format!("a command for tick {target}"));
        if target >= 2 {
            // (the generator's genesis fills the buckets of ticks 0 and 1 with 256 SPAWNs each)
            let r = live.rec(Cmd::set_rot(B, 5).at(target));
            assert_eq!(live.sim.ingest(&r), Ingest::Replayed, "the live instance takes tick {target} late (control)");
        }
    }
    for target in [now + 1, now + 64, u64::MAX] {
        let r = f.rec(Cmd::set_rot(B, 5).at(target));
        f.assert_gate_rejects(&r, &format!("a command for tick {target}"));
    }
    let mut stamped = f.rec(Cmd::set_rot(B, 5).at(now));
    stamped.timestamp_ns += 1;
    let r = crc_fix(stamped);
    f.assert_gate_rejects(&r, "a command whose timestamp is not target_tick * TICK_NS");
    // The current tick is accepted and applied at once, in ingress order.
    assert_eq!(f.send(Cmd::set_rot(B, 5).at(now)), Ingest::Applied);
    assert_eq!(f.send(Cmd::set_rot(B, 6).at(now)), Ingest::Applied);
    assert_eq!(f.ent(B).rotation_mrad, 6);
}

// @spec NC-ZOO-SIM-033, NC-ZOO-SP-001, NC-ZOO-ABI-003
#[test]
fn a_fork_dead_letters_every_checkpoint_that_passes_host_validation_with_reason_10_and_never_commits() {
    let mut live = genesis_world();
    live.ticks(3);
    let t = live.sim.current_tick();
    let mut f = fork_from(live.sim.table(), t);
    f.ticks(2);
    let now = t + 2;
    // The record a live instance commits at this tick is dead-lettered by a fork.
    let committing = cp_rec(&mut f.enc, 1, now);
    f.assert_dead_lettered(&committing, 10, 0xFF, "a CHECKPOINT at the current tick");
    let mut control = genesis_world();
    control.ticks(5);
    let cp = cp_rec(&mut control.enc, 1, control.sim.current_tick());
    assert_eq!(control.sim.ingest(&cp), Ingest::Barrier, "the live instance commits the same record");
    // Other CHECKPOINTs that pass host validation: a stale stamp, a future stamp, a high epoch.
    for (epoch, at) in [(2u64, now - 1), (3, now + 1), (4, 0), (u64::MAX, now)] {
        let r = cp_rec(&mut f.enc, epoch, at);
        f.assert_dead_lettered(&r, 10, 0xFF, &format!("CHECKPOINT epoch {epoch} stamped {at}"));
    }
    // One that fails host validation keeps the reason host validation gives (epoch 0 is not above the last committed epoch 0).
    let regress = cp_rec(&mut f.enc, 0, now);
    f.assert_dead_lettered(&regress, 9, 0xFF, "a CHECKPOINT that fails host validation");
    assert_eq!((f.sim.epoch(), f.sim.last_barrier_tick()), (0, t), "nothing committed");
    assert!(f.sim.committed_image().is_none());
    let last = f.sim.dlq_at(f.sim.dlq_len() - 2).unwrap();
    assert_eq!((last.dlq_reason, last.dlq_op_index), (10, 0xFF), "the DLQ form carries reason 10 and op index 0xFF");
    // The fork goes on.
    f.tick();
    assert_eq!(f.sim.current_tick(), now + 1);
    assert_eq!(f.sim.ingress_index(), 9, "two ticks, five checkpoints, one failed checkpoint, one tick");
}

// @spec NC-ZOO-SIM-033, NC-ZOO-ABI-005, NC-ZOO-RB-002
#[test]
fn a_fork_has_no_ring_slot_for_any_tick() {
    let mut live = genesis_world();
    live.ticks(5);
    let t = live.sim.current_tick();
    let mut f = fork_world(N);
    let ticks: Vec<u64> = (0..=200).chain([u64::MAX - 1, u64::MAX]).collect();
    assert!(ticks.iter().all(|&k| f.sim.ring_slot(k).is_none()), "a new fork");
    f.sim.load_fork(live.sim.table(), t).unwrap();
    assert!(ticks.iter().all(|&k| f.sim.ring_slot(k).is_none()), "a loaded fork");
    f.ticks(70);
    assert!(ticks.iter().all(|&k| f.sim.ring_slot(k).is_none()), "after 70 ticks, whose window a live instance would hold");
    assert!(live.sim.ring_slot(t).is_some(), "a live instance holds its current tick (control)");
}

// @spec NC-ZOO-SIM-033, NC-ZOO-ABI-003, NC-ZOO-SIM-002
#[test]
fn a_fork_processes_tick_and_end_of_stream_like_a_live_instance_given_the_same_table_and_clock() {
    let mut live = genesis_world();
    live.ticks(5);
    let t = live.sim.current_tick();
    let start = live.sim.table().to_vec();
    let mut f = fork_from(live.sim.table(), t);
    let mut enc = Encoder::new();
    let mut bad_stamp = tick_rec(&mut enc, t + 2);
    bad_stamp.timestamp_ns += 1;
    let recs: Vec<WireRecord> = vec![
        tick_rec(&mut enc, t),
        tick_rec(&mut enc, t + 1),
        tick_rec(&mut enc, t + 5), // not current_tick
        crc_fix(bad_stamp),        // the right sequence_id, a stamp that is not sequence_id * TICK_NS
        tick_rec(&mut enc, t + 2),
        enc.poison(),
        tick_rec(&mut enc, t + 2), // a replayed TICK
        tick_rec(&mut enc, t + 3),
        eos_rec(&mut enc),
        tick_rec(&mut enc, t + 4), // ignored: stopped
        enc.poison(),              // ignored: stopped
    ];
    let mut codes = Vec::new();
    for (i, r) in recs.iter().enumerate() {
        let (a, b) = (live.sim.ingest(r), f.sim.ingest(r));
        assert_eq!(a, b, "record {i}: the same nz_ingest code");
        assert!(live.sim.table() == f.sim.table(), "record {i}: the same table");
        assert_eq!(live.sim.current_tick(), f.sim.current_tick(), "record {i}: the same clock");
        assert_eq!((live.sim.dlq_count(), live.sim.last_dlq_reason(), live.sim.stopped()), (f.sim.dlq_count(), f.sim.last_dlq_reason(), f.sim.stopped()), "record {i}");
        codes.push(a);
    }
    assert_eq!(codes[0], Ingest::Tick);
    assert_eq!(codes[2], Ingest::DeadLettered { reason: 10, op_index: 0xFF });
    assert_eq!(codes[8], Ingest::EndOfStream);
    assert_eq!((codes[9], codes[10]), (Ingest::Stopped, Ingest::Stopped));
    assert_eq!(live.sim.state_root(), f.sim.state_root());
    assert!(f.sim.table() != &start[..], "the ticks moved the flock");
    assert_eq!(f.sim.current_tick(), t + 4);
}

// ---- the fork invariant (NC-ZOO-SIM-034) ---------------------------------------------------------------------------

const F: u64 = 70;

fn alive_boid(table: &[u8], k: u32) -> bool {
    let e = entity_at(table, k as usize);
    is_alive(&e) && e.entity_type == BOID
}

/// The centroid of the alive boids of `table`, truncating.
fn centroid(table: &[u8]) -> V3 {
    let (mut sum, mut n) = ([0i64; 3], 0i64);
    for k in B..N {
        if alive_boid(table, k) {
            let p = pos_of(&entity_at(table, k as usize));
            sum = [sum[0] + p.0, sum[1] + p.1, sum[2] + p.2];
            n += 1;
        }
    }
    ((sum[0] / n) as i32, (sum[1] / n) as i32, (sum[2] / n) as i32)
}

/// The commands `C` for `target_tick = t`: a hunter `SPAWN` into the lowest slot `>= 64` that is dead at `t` and a pulse on the boid
/// nearest the flock's centroid among those alive at `t` and at the late ingest; `rich` adds one command of every other kind,
/// a second `SPAWN` of a boid and a `SPAWN` of a tree, each on an entity alive in both tables.
fn invariant_commands(t: u64, at_t: &[u8], at_late: &[u8], rich: bool) -> Vec<Cmd> {
    let both: Vec<u32> = (B..N).filter(|&k| alive_boid(at_t, k) && alive_boid(at_late, k)).collect();
    assert!(both.len() > 500, "the flock keeps most of its boids: {}", both.len());
    let c = centroid(at_t);
    let d2 = |k: &u32| {
        let p = pos_of(&entity_at(at_t, *k as usize));
        (p.0 - c.0 as i64).pow(2) + (p.1 - c.1 as i64).pow(2) + (p.2 - c.2 as i64).pow(2)
    };
    let nearest = *both.iter().min_by_key(|k| d2(k)).unwrap();
    let dead: Vec<u32> = (B..N).filter(|&k| !is_alive(&entity_at(at_t, k as usize))).collect();
    let mut cmds = vec![Cmd::spawn(dead[0], PREDATOR, c, (1200, 0, 0), 1).at(t), Cmd::ability(nearest, nearest).at(t)];
    if rich {
        let others: Vec<u32> = both.iter().copied().filter(|&k| k != nearest).collect();
        let bug = B + SC.boids + 5;
        assert!(is_alive(&entity_at(at_t, bug as usize)) && entity_at(at_t, bug as usize).entity_type == BUG);
        assert!(!is_alive(&entity_at(at_t, 40)), "a dead static slot");
        cmds.extend([
            Cmd::set_vel(others[10], (-900, 400, 100)).at(t),
            Cmd::set_rot(bug, 1200).at(t),
            Cmd::damage(others[60], others[61], 2).at(t),
            Cmd::damage(others[120], others[121], 5).at(t), // kills
            Cmd::despawn(others[200]).at(t),
            Cmd::spawn(dead[1], BOID, (c.0 + 500_000, c.1, c.2), (1500, 0, 0), 3).anim(2).at(t),
            Cmd::spawn(40, TREE, (c.0 + 2_000_000, c.1, c.2), (0, 0, 0), 1).at(t),
        ]);
    }
    cmds
}

/// How many boid slots differ between two tables.
fn boid_slots_differing(a: &[u8], b: &[u8]) -> usize {
    (B..N).filter(|&k| a[k as usize * 64..(k as usize + 1) * 64] != b[k as usize * 64..(k as usize + 1) * 64]).count()
}

/// A live instance `A` run to tick `t` (a hunter already in the park, no barrier) and a fork instance `B` loaded from its table: `B`
/// ingests `C` on time and runs `F` ticks; `A` runs `d` ticks, takes `C` late (rollback and replay when `d > 0`) and runs `F - d` more.
fn check_fork_invariant(d: u64, rich: bool) {
    let mut a = genesis_world();
    a.put(Cmd::spawn(SPARE, PREDATOR, (3 << 20, -(2 << 20), 11 << 20), (0, 1200, 0), 1));
    a.ticks(22);
    let t = a.sim.current_tick();
    assert_eq!(a.sim.last_barrier_tick(), 0, "no barrier");
    let table_t = a.sim.table().to_vec();
    a.ticks(d);
    let table_late = a.sim.table().to_vec();
    let cmds = invariant_commands(t, &table_t, &table_late, rich);

    let mut b = fork_from(&table_t, t);
    for c in &cmds {
        assert_eq!(b.send(*c), Ingest::Applied, "the fork's gate accepts {c:?}");
    }
    b.ticks(d);
    let (b_mid, b_mid_root) = (b.sim.table().to_vec(), b.sim.state_root());
    b.ticks(F - d);

    for c in &cmds {
        let want = if d == 0 { Ingest::Applied } else { Ingest::Replayed };
        assert_eq!(a.send(*c), want, "the live instance's gate accepts {c:?} at its ingest");
    }
    assert_eq!(a.sim.current_tick(), t + d);
    assert!(a.sim.table() == &b_mid[..], "d = {d}: A after the late ingest equals B after {d} ticks");
    assert_eq!(a.sim.state_root(), b_mid_root);
    a.ticks(F - d);
    assert_eq!(a.sim.current_tick(), b.sim.current_tick());
    assert!(a.sim.table() == b.sim.table(), "d = {d}: A after {F} ticks equals B after {F} ticks");
    assert_eq!(a.sim.state_root(), b.sim.state_root(), "d = {d}: equal state_root");

    // C matters: the same fork without it ends elsewhere, with many boids moved by the pulse and the second hunter.
    let mut control = fork_from(&table_t, t);
    control.ticks(F);
    let moved = boid_slots_differing(b.sim.table(), control.sim.table());
    assert!(moved >= 20, "d = {d}: only {moved} boid slots differ from the run without C");
    assert!(b.sim.alive(PREDATOR) >= 3, "the harrier, the hunter in the park and the hunter of C");
    assert_field_bounds(b.sim.table(), "the fork after its ticks");
}

// @spec NC-ZOO-SIM-034
#[test]
fn the_fork_invariant_holds_for_d_0() {
    check_fork_invariant(0, false);
}
// @spec NC-ZOO-SIM-034
#[test]
fn the_fork_invariant_holds_for_d_1() {
    check_fork_invariant(1, false);
}
// @spec NC-ZOO-SIM-034
#[test]
fn the_fork_invariant_holds_for_d_39() {
    check_fork_invariant(39, false);
}
// @spec NC-ZOO-SIM-034
#[test]
fn the_fork_invariant_holds_for_d_63_the_edge_of_the_window() {
    check_fork_invariant(63, false);
}
// @spec NC-ZOO-SIM-034, NC-ZOO-SIM-014
#[test]
fn the_fork_invariant_holds_for_a_command_of_every_kind() {
    check_fork_invariant(0, true);
    check_fork_invariant(1, true);
    check_fork_invariant(39, true);
}

// ---- entity_pos and diff_count (NC-ZOO-SIM-035) --------------------------------------------------------------------

// @spec NC-ZOO-SIM-035
#[test]
fn entity_pos_reads_the_position_of_any_slot_alive_or_dead_and_zeros_beyond_the_table() {
    let mut w = World::new(128);
    w.spawn(B, BOID, (-1_234_567, 7_654_321, 9_876_543), (100, 0, 0), 3);
    w.spawn(B + 1, BUG, (5, -6, 7), (0, 0, 0), 1);
    w.spawn(B + 2, PREDATOR, (-W as i32, W as i32, Z_MAX as i32), (0, 0, 0), 1);
    w.spawn(3, TREE, (2_000_000, 3_000_000, 4_000_000), (0, 0, 0), 1);
    w.spawn(B + 3, BOID, (10, 20, 30), (0, 0, 0), 1);
    w.spawn(B + 4, BOID, (-10, -20, 30), (0, 0, 0), 1);
    assert_eq!(w.sim.entity_pos(B), ([-1_234_567, 7_654_321, 9_876_543], true));
    assert_eq!(w.sim.entity_pos(B + 1), ([5, -6, 7], true));
    assert_eq!(w.sim.entity_pos(B + 2), ([-(W as i32), W as i32, Z_MAX as i32], true));
    assert_eq!(w.sim.entity_pos(3), ([2_000_000, 3_000_000, 4_000_000], true));
    // A slot never used: zeros, not alive.
    assert_eq!(w.sim.entity_pos(B + 9), ([0, 0, 0], false));
    // A dead slot keeps its position: despawned, killed by DAMAGE.
    w.put(Cmd::despawn(B));
    assert_eq!(w.sim.entity_pos(B), ([-1_234_567, 7_654_321, 9_876_543], false));
    w.put(Cmd::damage(B + 1, B + 3, 5));
    assert_eq!(w.sim.entity_pos(B + 3), ([10, 20, 30], false));
    // Beyond the table: zeros and not alive.
    for slot in [128, 129, 1 << 20, u32::MAX] {
        assert_eq!(w.sim.entity_pos(slot), ([0, 0, 0], false), "slot {slot}");
    }
    // After ticks, every slot of a flock reads the three position fields of its 64 bytes (offsets 0, 4 and 40).
    let mut flock = genesis_world();
    flock.ticks(6);
    let table = flock.sim.table();
    for k in 0..N {
        let e = entity_at(table, k as usize);
        assert_eq!(flock.sim.entity_pos(k), ([e.pos_x_um, e.pos_y_um, e.pos_z_um], is_alive(&e)), "slot {k}");
    }
    // A fork instance reads the same.
    let f = fork_from(table, flock.sim.current_tick());
    assert!((0..N).all(|k| f.sim.entity_pos(k) == flock.sim.entity_pos(k)));
    assert_eq!(f.sim.entity_pos(N), ([0, 0, 0], false));
}

/// A world with boids at slots `B ..= B + 5`, a bug, a predator and a tree, the table `mine` and the slots to vary.
fn diff_world() -> (World, Vec<u8>) {
    let mut w = World::new(128);
    for k in 0..6u32 {
        w.spawn(B + k, BOID, (k as i32 * 1_000_000 - 2_000_000, -500_000, 5_000_000 + k as i32 * 100_000), (100, 0, 0), 3);
    }
    w.spawn(B + 6, BUG, (0, 0, 1_000_000), (0, 0, 0), 1);
    w.spawn(B + 7, PREDATOR, (1_000_000, 1_000_000, 8_000_000), (0, 0, 0), 1);
    w.spawn(1, TREE, (4_000_000, 4_000_000, 5_000_000), (0, 0, 0), 1);
    w.put(Cmd::despawn(B + 5)); // a dead boid
    let mine = w.sim.table().to_vec();
    (w, mine)
}

/// `mine` with slot `k` edited by `edit`.
fn other_with(mine: &[u8], k: u32, edit: impl Fn(&mut EntityState)) -> Vec<u8> {
    let mut e = entity_at(mine, k as usize);
    edit(&mut e);
    mutated(mine, |t| t[k as usize * 64..(k as usize + 1) * 64].copy_from_slice(bytemuck::bytes_of(&e)))
}

// @spec NC-ZOO-SIM-035
#[test]
fn diff_count_counts_alive_boids_that_moved_beyond_the_threshold_or_are_not_alive_boids_in_the_other_table() {
    let (w, mine) = diff_world();
    let th = 10_000;
    assert_eq!(w.sim.alive(BOID), 5);
    assert_eq!(w.sim.diff_count(&mine, th), 0, "a table against itself");
    // The distance on one axis, in either direction, on each axis: more than the threshold counts, up to it does not.
    type Move = fn(&mut EntityState, i32);
    let axes: [(&str, Move); 3] = [
        ("x", |e, d| e.pos_x_um += d),
        ("y", |e, d| e.pos_y_um += d),
        ("z", |e, d| e.pos_z_um += d),
    ];
    for (name, mv) in axes {
        for sign in [1, -1] {
            let count = |d: i32| w.sim.diff_count(&other_with(&mine, B + 2, |e| mv(e, sign * d)), th);
            assert_eq!(count(11_000), 1, "{name}: 11 mm");
            assert_eq!(count(10_001), 1, "{name}: 10.001 mm");
            assert_eq!(count(10_000), 0, "{name}: exactly the threshold is not more than it");
            assert_eq!(count(9_000), 0, "{name}: 9 mm");
            assert_eq!(count(0), 0);
        }
    }
    // No single axis passes the threshold: not counted, although the Euclidean distance does.
    assert_eq!(w.sim.diff_count(&other_with(&mine, B + 1, |e| { e.pos_x_um += 9_000; e.pos_y_um += 9_000; e.pos_z_um += 9_000; }), th), 0);
    // A boid moved on every axis counts once; three boids moved count three.
    assert_eq!(w.sim.diff_count(&other_with(&mine, B + 1, |e| { e.pos_x_um += 50_000; e.pos_y_um -= 50_000; e.pos_z_um += 50_000; }), th), 1);
    let three = mutated(&mine, |t| {
        for k in [B, B + 2, B + 4] {
            let mut e = entity_at(t, k as usize);
            e.pos_y_um += 20_000;
            t[k as usize * 64..(k as usize + 1) * 64].copy_from_slice(bytemuck::bytes_of(&e));
        }
    });
    assert_eq!(w.sim.diff_count(&three, th), 3);
    // Not an alive boid in the other table: dead there (position and everything else equal), another type, a zeroed slot.
    assert_eq!(w.sim.diff_count(&other_with(&mine, B + 1, |e| e.state_flags &= !ALIVE), th), 1, "dead there");
    assert_eq!(w.sim.diff_count(&other_with(&mine, B + 1, |e| e.entity_type = BUG), th), 1, "a bug there");
    assert_eq!(w.sim.diff_count(&other_with(&mine, B + 1, |e| e.entity_type = PREDATOR), th), 1, "a predator there");
    assert_eq!(w.sim.diff_count(&mutated(&mine, |t| t[(B as usize + 1) * 64..(B as usize + 2) * 64].fill(0)), th), 1, "an empty slot there");
    // A slot that is not an alive boid in this table never counts, whatever the other table holds there.
    assert_eq!(w.sim.diff_count(&other_with(&mine, B + 5, |e| { e.state_flags = ALIVE; e.health = 3; }), th), 0, "dead here, alive boid there");
    assert_eq!(w.sim.diff_count(&other_with(&mine, B + 5, |e| e.pos_x_um += 5_000_000), th), 0, "dead here, elsewhere there");
    assert_eq!(w.sim.diff_count(&other_with(&mine, B + 9, |e| { *e = entity_at(&mine, (B + 1) as usize); }), th), 0, "empty here, a boid there");
    for k in [B + 6, B + 7, 1] {
        assert_eq!(w.sim.diff_count(&other_with(&mine, k, |e| { e.pos_x_um += 3_000_000; e.state_flags = 0; }), th), 0, "slot {k} is a bug, a predator or a tree");
    }
    // Extreme positions in the other table do not overflow: the difference is taken in 64 bits.
    assert_eq!(w.sim.diff_count(&other_with(&mine, B + 3, |e| e.pos_x_um = i32::MIN), th), 1);
    assert_eq!(w.sim.diff_count(&other_with(&mine, B + 3, |e| e.pos_z_um = i32::MAX), th), 1);
    assert_eq!(w.sim.diff_count(&other_with(&mine, B + 3, |e| e.pos_x_um = i32::MIN), i32::MAX), 1, "1e6 + 2^31 exceeds i32::MAX");
    assert_eq!(w.sim.diff_count(&other_with(&mine, B + 3, |e| e.pos_y_um = i32::MAX), i32::MAX), 1, "2^31 - 1 + 5e5 exceeds i32::MAX");
    assert_eq!(w.sim.diff_count(&other_with(&mine, B + 3, |e| e.pos_y_um = i32::MIN), i32::MAX), 0, "2^31 - 5e5 does not");
    assert_eq!(w.sim.diff_count(&other_with(&mine, B + 3, |e| e.pos_x_um += 1), 0), 1, "a threshold of 0 counts 1 um");
    assert_eq!(w.sim.diff_count(&mine, 0), 0);
}

// @spec NC-ZOO-SIM-035
#[test]
fn a_negative_threshold_counts_every_alive_boid_of_this_table() {
    let (w, mine) = diff_world();
    for th in [-1, -10_000, i32::MIN] {
        assert_eq!(w.sim.diff_count(&mine, th), 5, "against itself at {th}");
        assert_eq!(w.sim.diff_count(&other_with(&mine, B, |e| e.pos_x_um += 1), th), 5);
        assert_eq!(w.sim.diff_count(&vec![0u8; mine.len()], th), 5, "against an empty table");
    }
    let empty = World::new(128);
    assert_eq!(empty.sim.diff_count(&mine, -1), 0, "no alive boid here");
    // A large threshold counts only the slots that are no longer alive boids.
    assert_eq!(w.sim.diff_count(&other_with(&mine, B + 1, |e| e.pos_x_um = i32::MAX), i32::MAX), 1, "1e6 + 2^31 - 1 exceeds i32::MAX");
    assert_eq!(w.sim.diff_count(&other_with(&mine, B + 1, |e| e.state_flags = 0), i32::MAX), 1);
    assert_eq!(w.sim.diff_count(&mine, i32::MAX), 0);
}

// @spec NC-ZOO-SIM-035
#[test]
fn diff_count_of_a_table_of_the_wrong_length_is_u32_max() {
    let (w, mine) = diff_world();
    assert_eq!(mine.len(), 128 * 64);
    for len in [0, 1, 64, 127 * 64, mine.len() - 1, mine.len() + 1, mine.len() + 64, 2 * mine.len()] {
        for th in [10_000, -1, 0] {
            assert_eq!(w.sim.diff_count(&vec![0u8; len], th), u32::MAX, "length {len}, threshold {th}");
        }
    }
    assert_eq!(w.sim.diff_count(&vec![0u8; mine.len()], 10_000), 5, "the right length with no alive boids there counts them all");
}

// @spec NC-ZOO-SIM-035
#[test]
fn diff_count_on_a_fork_instance_scores_a_future_against_a_baseline() {
    let mut live = genesis_world();
    live.ticks(10);
    let t = live.sim.current_tick();
    let mut baseline = fork_from(live.sim.table(), t);
    baseline.ticks(30);
    let mut future = fork_from(live.sim.table(), t);
    future.put(Cmd::spawn(SPARE, PREDATOR, centroid(live.sim.table()), (1200, 0, 0), 1));
    future.ticks(30);
    let base = baseline.sim.table().to_vec();
    assert_eq!(baseline.sim.diff_count(&base, 10_000), 0);
    let differing = future.sim.diff_count(&base, 10_000);
    assert!(differing > 0 && differing <= future.sim.alive(BOID), "{differing} of {}", future.sim.alive(BOID));
    assert_eq!(future.sim.diff_count(&base, -1), future.sim.alive(BOID));
}
