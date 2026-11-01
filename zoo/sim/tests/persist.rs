//! Barriers, committed images and restore (NC-ZOO-SP-001, 003, 004; NC-ZOO-IN-013).
mod common;
use common::*;
use nc_abi::{bytemuck, profile, status, SavepointHeader, WireRecord};
use nc_core::savepoint::{file_size, image, merkle_root, validate_bytes, CommitHeader};
use nc_core::state::StateTable;
use nc_zoo::consts::*;
use nc_zoo::sim::{Ingest, RestoreError, Sim};

fn header_of(img: &[u8]) -> SavepointHeader {
    bytemuck::pod_read_unaligned(&img[..128])
}

/// A stream with DLQ'd records in it: genesis, a poison record, `ticks` ticks, a gate reject.
fn dirty_stream(ticks: u64) -> (Vec<WireRecord>, nc_zoo::encode::Encoder) {
    let mut enc = nc_zoo::encode::Encoder::new();
    let mut s = genesis(&mut enc, 0x5350_3031, 20, 1, 1, 2 << 20);
    s.push(enc.poison());
    for t in 0..ticks {
        s.push(tick_rec(&mut enc, t));
    }
    s.push(Cmd::raw(0, 0).rec(&mut enc)); // category 0: gate reject
    (s, enc)
}

fn feed(sim: &mut Sim, recs: &[WireRecord]) {
    for r in recs {
        sim.ingest(r);
    }
}

// @spec NC-ZOO-SP-001, NC-ZOO-IN-013
#[test]
fn a_checkpoint_commits_the_header_fields_of_the_design() {
    let (mut s, mut enc) = dirty_stream(8);
    let mut sim = Sim::new(256).unwrap();
    assert!(sim.committed_image().is_none());
    assert_eq!(sim.epoch(), 0);
    feed(&mut sim, &s);
    assert_eq!(sim.ingress_index(), s.len() as u64);
    let cp = cp_rec(&mut enc, 1, 8);
    assert_eq!(sim.ingest(&cp), Ingest::Barrier);
    s.push(cp);
    let img = sim.committed_image().expect("a committed image after the first barrier").to_vec();
    let h = header_of(&img);
    assert_eq!(h.profile_id, profile::ENTITY);
    assert_eq!(h.slot_count, 256);
    assert_eq!(h.epoch_id, 1);
    assert_eq!(h.ingress_record_offset, s.len() as u64, "records consumed through the barrier = ingress_index + 1");
    assert_eq!(h.egress_record_offset, 0);
    assert_eq!(h.dlq_record_offset, 2, "poison and gate reject");
    assert_eq!(h.dlq_record_offset, sim.dlq_count());
    assert_eq!(h.barrier_timestamp_ns, 8 * TICK_NS);
    assert_eq!(h.state_root, merkle_root(sim.table()));
    assert_eq!(h.state_root, sim.state_root());
    assert_eq!((sim.epoch(), sim.last_barrier_tick(), sim.window_low()), (1, 8, 8));
    assert_eq!(sim.ingress_index(), s.len() as u64);
    // A second barrier replaces the committed image.
    for t in 8..13 {
        sim.ingest(&tick_rec(&mut enc, t));
    }
    let cp2 = cp_rec(&mut enc, 2, 13);
    assert_eq!(sim.ingest(&cp2), Ingest::Barrier);
    let img2 = sim.committed_image().unwrap();
    let h2 = header_of(img2);
    assert_eq!((h2.epoch_id, h2.barrier_timestamp_ns, h2.ingress_record_offset), (2, 13 * TICK_NS, s.len() as u64 + 5 + 1));
    assert_eq!(img2.len(), img.len());
    assert!(img2 != &img[..]);
}

// @spec NC-ZOO-SP-001
#[test]
fn a_checkpoint_that_fails_a_gate_commits_nothing() {
    let mut w = World::new(64);
    w.spawn(0, BOID, (0, 0), (800, 0), 3);
    w.ticks(3);
    let bad = w.enc.control(status::CHECKPOINT, 1, 2 * TICK_NS);
    w.assert_dead_lettered(&bad, 10, 0xFF, "CHECKPOINT with a stale timestamp");
    assert!(w.sim.committed_image().is_none());
    assert_eq!((w.sim.epoch(), w.sim.last_barrier_tick()), (0, 0));
}

// @spec NC-ZOO-SP-003
#[test]
fn the_committed_image_is_a_canonical_savepoint_image() {
    let mut w = World::new(1500); // 1500 slots: not a page multiple, two Merkle chunks
    flock_records(&mut w);
    w.ticks(6);
    w.checkpoint();
    let img = w.sim.committed_image().unwrap();
    let h = validate_bytes(img).expect("canonical image");
    assert_eq!(img.len() as u64, file_size(1500));
    assert_eq!(h.chunk_count, 2);
    assert_eq!(&img[4096..4096 + 1500 * 64], w.sim.table());
    // And it equals nc-core's own image of the same table and header.
    let t = StateTable::new(1500);
    t.load(w.sim.table());
    let hdr = CommitHeader {
        epoch_id: h.epoch_id,
        ingress_record_offset: h.ingress_record_offset,
        egress_record_offset: h.egress_record_offset,
        dlq_record_offset: h.dlq_record_offset,
        barrier_timestamp_ns: h.barrier_timestamp_ns,
    };
    assert!(image(&t, profile::ENTITY, &hdr) == img);
}

fn flock_records(w: &mut World) {
    for r in genesis(&mut w.enc, 0x494D_4147, 100, 2, 1, 4 << 20) {
        assert_eq!(w.sim.ingest(&r), Ingest::Applied);
    }
}

/// A 256-slot world after 10 ticks and one barrier, with its committed image.
fn donor() -> (World, Vec<u8>) {
    let mut w = World::new(256);
    flock_records(&mut w);
    w.ticks(10);
    w.checkpoint();
    let img = w.sim.committed_image().unwrap().to_vec();
    (w, img)
}

/// An image of `table` with the given geometry and barrier timestamp (valid structure).
fn forge(table: &[u8], slots: u64, profile_id: u16, barrier_ns: u64) -> Vec<u8> {
    let st = StateTable::new(slots);
    st.load(&table[..slots as usize * 64]);
    image(&st, profile_id, &CommitHeader { epoch_id: 1, ingress_record_offset: 5, egress_record_offset: 0, dlq_record_offset: 0, barrier_timestamp_ns: barrier_ns })
}

struct Snapshot {
    table: Vec<u8>,
    tick: u64,
    epoch: u64,
    index: u64,
    dlq: u64,
    image: Option<Vec<u8>>,
    stopped: bool,
}
fn snap(sim: &Sim) -> Snapshot {
    Snapshot {
        table: sim.table().to_vec(),
        tick: sim.current_tick(),
        epoch: sim.epoch(),
        index: sim.ingress_index(),
        dlq: sim.dlq_count(),
        image: sim.committed_image().map(<[u8]>::to_vec),
        stopped: sim.stopped(),
    }
}
fn assert_unchanged(sim: &Sim, before: &Snapshot, what: &str) {
    let now = snap(sim);
    assert!(now.table == before.table, "{what}: table");
    assert_eq!((now.tick, now.epoch, now.index, now.dlq, now.stopped), (before.tick, before.epoch, before.index, before.dlq, before.stopped), "{what}");
    assert!(now.image == before.image, "{what}: committed image");
}

// @spec NC-ZOO-SP-004
#[test]
fn restore_refuses_an_invalid_image() {
    let (_, img) = donor();
    let mut target = World::new(256);
    flock_records(&mut target);
    let before = snap(&target.sim);
    let mut flipped = img.clone();
    flipped[4096 + 100] ^= 1; // slot byte: the Merkle leaf no longer matches
    let mut short = img.clone();
    short.truncate(100);
    let mut magic = img.clone();
    magic[0] ^= 1;
    for (what, bad) in [("flipped slot byte", flipped), ("truncated", short), ("empty", Vec::new()), ("magic", magic)] {
        assert_eq!(target.sim.restore(&bad), Err(RestoreError::Invalid), "{what}");
        assert_unchanged(&target.sim, &before, what);
    }
}

// @spec NC-ZOO-SP-004
#[test]
fn restore_refuses_a_slot_count_or_profile_mismatch_as_config() {
    let (donor_world, _) = donor();
    let mut target = World::new(256);
    flock_records(&mut target);
    let before = snap(&target.sim);
    let other_slots = forge(donor_world.sim.table(), 128, profile::ENTITY, 10 * TICK_NS);
    let other_profile = forge(donor_world.sim.table(), 256, profile::ACCOUNT, 10 * TICK_NS);
    for (what, bad) in [("slot_count 128", other_slots), ("profile ACCOUNT", other_profile)] {
        assert_eq!(target.sim.restore(&bad), Err(RestoreError::Config), "{what}");
        assert_unchanged(&target.sim, &before, what);
    }
}

// @spec NC-ZOO-SP-004
#[test]
fn restore_refuses_a_barrier_timestamp_that_is_not_a_tick_multiple() {
    let (donor_world, _) = donor();
    let mut target = World::new(256);
    let before = snap(&target.sim);
    for ts in [10 * TICK_NS + 1, 10 * TICK_NS - 1, 1] {
        let bad = forge(donor_world.sim.table(), 256, profile::ENTITY, ts);
        assert_eq!(target.sim.restore(&bad), Err(RestoreError::Timestamp), "{ts}");
        assert_unchanged(&target.sim, &before, "timestamp");
    }
}

// @spec NC-ZOO-SP-004
#[test]
fn restore_refuses_slots_that_violate_the_field_bounds() {
    let (donor_world, _) = donor();
    let set32 = |t: &mut [u8], off: usize, v: i32| t[3 * 64 + off..3 * 64 + off + 4].copy_from_slice(&v.to_le_bytes());
    let mutations: Vec<(&str, Box<dyn Fn(&mut [u8])>)> = vec![
        ("pos_x > W", Box::new(move |t| set32(t, 0, W as i32 + 1))),
        ("pos_x < -W", Box::new(move |t| set32(t, 0, -(W as i32) - 1))),
        ("pos_y > W", Box::new(move |t| set32(t, 4, W as i32 + 1))),
        ("pos_y < -W", Box::new(move |t| set32(t, 4, -(W as i32) - 1))),
        ("vel_x > 7200", Box::new(move |t| set32(t, 8, 7201))),
        ("vel_x < -7200", Box::new(move |t| set32(t, 8, -7201))),
        ("vel_y > 7200", Box::new(move |t| set32(t, 12, 7201))),
        ("vel_y < -7200", Box::new(move |t| set32(t, 12, -7201))),
        ("alive with health 0", Box::new(move |t| { set32(t, 20, 0); set32(t, 28, ALIVE as i32); })),
        ("alive with health < 0", Box::new(move |t| { set32(t, 20, -4); set32(t, 28, ALIVE as i32); })),
        ("entity_type 3", Box::new(|t| t[3 * 64 + 24] = 3)),
        ("entity_type 0x100", Box::new(|t| t[3 * 64 + 25] = 1)),
        ("SHIELDED bit", Box::new(move |t| set32(t, 28, (ALIVE | SHIELDED) as i32))),
        ("flag bit 3", Box::new(move |t| set32(t, 28, (ALIVE | 8) as i32))),
        ("flag bit 31", Box::new(move |t| set32(t, 28, i32::MIN | ALIVE as i32))),
        ("reserved byte 40", Box::new(|t| t[3 * 64 + 40] = 1)),
        ("reserved byte 63", Box::new(|t| t[3 * 64 + 63] = 0x80)),
    ];
    let mut target = World::new(256);
    flock_records(&mut target);
    let before = snap(&target.sim);
    for (what, m) in mutations {
        let mut table = donor_world.sim.table().to_vec();
        m(&mut table);
        let bad = forge(&table, 256, profile::ENTITY, 10 * TICK_NS);
        assert_eq!(target.sim.restore(&bad), Err(RestoreError::SlotBounds), "{what}");
        assert_unchanged(&target.sim, &before, what);
    }
    // The boundary values themselves are valid, and a dead slot may hold health <= 0.
    let mut table = donor_world.sim.table().to_vec();
    let mut e = entity_at(&table, 3);
    e.pos_x_um = W as i32;
    e.pos_y_um = -(W as i32);
    e.vel_x_mm_s = 7200;
    e.vel_y_mm_s = -7200;
    e.health = 1;
    e.state_flags = ALIVE | HIT_FLASH;
    table[3 * 64..4 * 64].copy_from_slice(bytemuck::bytes_of(&e));
    e.health = -5;
    e.state_flags = 0;
    table[4 * 64..5 * 64].copy_from_slice(bytemuck::bytes_of(&e));
    let ok = forge(&table, 256, profile::ENTITY, 10 * TICK_NS);
    assert_eq!(target.sim.restore(&ok), Ok(()));
}

// @spec NC-ZOO-SP-004
#[test]
fn restore_sets_the_clock_counters_rings_and_committed_image() {
    let (donor_world, img) = donor();
    let h = header_of(&img);
    // The target has history: ticks, a DLQ'd record, queued audio, and has stopped.
    let mut t = World::new(256);
    flock_records(&mut t);
    t.ticks(5);
    let p = t.enc.poison();
    t.sim.ingest(&p);
    let eos = eos_rec(&mut t.enc);
    assert_eq!(t.sim.ingest(&eos), Ingest::EndOfStream);
    assert!(t.sim.stopped());
    assert_eq!(t.sim.restore(&img), Ok(()));
    let sim = &t.sim;
    assert!(sim.table() == &img[4096..4096 + 256 * 64]);
    assert_eq!(sim.current_tick(), h.barrier_timestamp_ns / TICK_NS);
    assert_eq!(sim.current_tick(), 10);
    assert_eq!(sim.last_barrier_tick(), 10);
    assert_eq!(sim.window_low(), 10);
    assert_eq!(sim.epoch(), h.epoch_id);
    assert_eq!(sim.ingress_index(), h.ingress_record_offset);
    assert_eq!(sim.dlq_count(), h.dlq_record_offset);
    assert!(sim.dlq_recent().is_empty());
    assert_eq!(sim.dlq_digest(), sha(&[]));
    assert!(sim.committed_image() == Some(&img[..]));
    assert!(!sim.stopped());
    assert_eq!(sim.state_root(), h.state_root);
    assert!(sim.ring_slot(10) == Some(sim.table()));
    assert!(sim.ring_slot(9).is_none());
    assert_eq!(sim.state_root(), donor_world.sim.state_root());
    let audio = t.audio();
    assert!(audio.is_empty(), "the audio ring is empty after a restore");
    // The restored instance runs: a TICK is accepted, and a DLQ'd record starts a fresh digest.
    let tk = tick_rec(&mut t.enc, 10);
    assert_eq!(t.sim.ingest(&tk), Ingest::Tick);
    let bad = Cmd::raw(0, 0).rec(&mut t.enc);
    assert!(matches!(t.sim.ingest(&bad), Ingest::DeadLettered { .. }));
    assert_eq!(t.sim.dlq_count(), h.dlq_record_offset + 1);
    assert_eq!(t.sim.dlq_digest(), sha(rec_bytes(&nc_core::forms::dlq_record(&bad, 0, 11))));
}

// @spec NC-ZOO-SP-004
#[test]
fn restore_empties_the_input_log() {
    // Bucket 10 holds a DAMAGE applied before the barrier. After restoring this very sim from its
    // own image and ticking, a late command at tick 10 replays from the loaded ring slot and
    // re-applies bucket 10: it must be empty, or the DAMAGE would land twice.
    let mut w = World::new(64);
    w.spawn(0, BOID, (0, 0), (800, 0), 100);
    w.spawn(1, BOID, (8 << 20, 0), (800, 0), 100);
    w.ticks(10);
    w.put(Cmd::damage(0, 0, 5));
    w.checkpoint();
    let img = w.sim.committed_image().unwrap().to_vec();
    assert_eq!(w.ent(0).health, 95);
    assert_eq!(w.sim.restore(&img), Ok(()));
    w.tick();
    assert_eq!(w.send(Cmd::set_rot(1, 5).at(10)), Ingest::Replayed);
    assert_eq!(w.ent(0).health, 95, "bucket 10 must be empty after restore");
}

// @spec NC-ZOO-SP-004, NC-ZOO-IN-004
#[test]
fn a_restored_run_accepts_and_rejects_the_same_commands_and_ends_in_the_same_state() {
    let mut enc = nc_zoo::encode::Encoder::new();
    let mut s = genesis(&mut enc, 0x5245_5354, 60, 0, 1, 3 << 20);
    for t in 0..20 {
        s.push(tick_rec(&mut enc, t));
    }
    s.push(Cmd::set_vel(0, (700, 700)).at(20).rec(&mut enc)); // bucket 20, before the barrier
    s.push(cp_rec(&mut enc, 1, 20));
    let barrier_index = s.len() - 1;
    s.push(tick_rec(&mut enc, 20));
    s.push(tick_rec(&mut enc, 21));
    s.push(Cmd::set_rot(1, 77).at(20).rec(&mut enc)); // late, in window: replays from the barrier
    s.push(Cmd::set_rot(1, 78).at(19).rec(&mut enc)); // before the barrier: rejected
    s.push(Cmd::set_vel(2, (-500, 500)).at(21).rec(&mut enc));
    s.push(tick_rec(&mut enc, 22));
    s.push(tick_rec(&mut enc, 23));
    s.push(cp_rec(&mut enc, 2, 24));
    s.push(eos_rec(&mut enc));

    let mut full = Sim::new(256).unwrap();
    feed(&mut full, &s);

    let mut donor = Sim::new(256).unwrap();
    feed(&mut donor, &s[..=barrier_index]);
    let img = donor.committed_image().unwrap().to_vec();
    let mut resumed = Sim::new(256).unwrap();
    assert_eq!(resumed.restore(&img), Ok(()));
    assert_eq!(resumed.ingress_index(), barrier_index as u64 + 1);
    let next = resumed.ingress_index() as usize;
    feed(&mut resumed, &s[next..]);

    assert!(resumed.table() == full.table());
    assert_eq!(resumed.state_root(), full.state_root());
    assert_eq!(resumed.dlq_count(), full.dlq_count());
    assert_eq!(full.dlq_count(), 1, "only the pre-barrier late command is rejected");
    assert!(resumed.committed_image() == full.committed_image());
    assert_eq!((resumed.current_tick(), resumed.epoch()), (full.current_tick(), full.epoch()));
}
