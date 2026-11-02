//! Barriers, committed images and restore (NC-ZOO-SP-001, 003, 004; NC-ZOO-IN-013).
mod common;
use common::*;
use nc_abi::{bytemuck, profile, status, EntityState, SavepointHeader, WireRecord};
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
    let mut w = World::new(128);
    w.spawn(B, BOID, P0, (800, 0, 0), 3);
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
fn restore_reports_the_first_failing_check_of_the_order() {
    let (donor_world, _) = donor();
    let mut target = World::new(256);
    flock_records(&mut target);
    let before = snap(&target.sim);
    // slot_count and barrier timestamp both wrong: the configuration check precedes the timestamp check
    let both = forge(donor_world.sim.table(), 128, profile::ENTITY, 10 * TICK_NS + 1);
    assert_eq!(target.sim.restore(&both), Err(RestoreError::Config));
    assert_unchanged(&target.sim, &before, "config before timestamp");
    // profile and barrier timestamp both wrong: still the configuration check
    let both = forge(donor_world.sim.table(), 256, profile::ACCOUNT, 1);
    assert_eq!(target.sim.restore(&both), Err(RestoreError::Config));
    assert_unchanged(&target.sim, &before, "profile before timestamp");
}

// @spec NC-ZOO-SP-004, NC-ZOO-SIM-014
#[test]
fn restore_refuses_slots_that_violate_the_field_bounds() {
    let (donor_world, _) = donor();
    let (dead, live) = (3usize, B as usize + 1); // slot 3 is dead (all zero); slot B + 1 is an alive boid
    assert_eq!(donor_world.ent(dead as u32).state_flags & ALIVE, 0);
    assert_eq!(donor_world.ent(live as u32).state_flags & ALIVE, ALIVE);
    let set32 = |t: &mut [u8], slot: usize, off: usize, v: i32| t[slot * 64 + off..slot * 64 + off + 4].copy_from_slice(&v.to_le_bytes());
    let (wi, zm) = (W as i32, Z_MAX as i32);
    let mut mutations: Vec<(String, Box<dyn Fn(&mut [u8])>)> = Vec::new();
    // Field bounds apply to every slot, alive or dead (only the health bound is limited to alive slots).
    for (name, slot) in [("dead", dead), ("alive", live)] {
        for (field, off, v) in [
            ("pos_x > W", 0, wi + 1),
            ("pos_x < -W", 0, -wi - 1),
            ("pos_y > W", 4, wi + 1),
            ("pos_y < -W", 4, -wi - 1),
            ("vel_x > 7200", 8, 7201),
            ("vel_x < -7200", 8, -7201),
            ("vel_y > 7200", 12, 7201),
            ("vel_y < -7200", 12, -7201),
            ("pos_z > Z_MAX", 40, zm + 1),
            ("pos_z < 0", 40, -1),
            ("pos_z i32::MIN", 40, i32::MIN),
            ("vel_z > 7200", 44, 7201),
            ("vel_z < -7200", 44, -7201),
        ] {
            mutations.push((format!("{name} slot: {field}"), Box::new(move |t| set32(t, slot, off, v))));
        }
        mutations.push((format!("{name} slot: entity_type 4"), Box::new(move |t| t[slot * 64 + 24] = 4)));
        mutations.push((format!("{name} slot: entity_type 0x100"), Box::new(move |t| t[slot * 64 + 25] = 1)));
        mutations.push((format!("{name} slot: entity_type 0xFFFF"), Box::new(move |t| t[slot * 64 + 24..slot * 64 + 26].copy_from_slice(&[0xFF, 0xFF]))));
        mutations.push((format!("{name} slot: anim_state 4"), Box::new(move |t| t[slot * 64 + 26] = 4)));
        mutations.push((format!("{name} slot: anim_state 5"), Box::new(move |t| t[slot * 64 + 26] = 5)));
        mutations.push((format!("{name} slot: anim_state 0x100"), Box::new(move |t| t[slot * 64 + 27] = 1)));
        mutations.push((format!("{name} slot: a BOID with anim_state 4"), Box::new(move |t| { t[slot * 64 + 24] = BOID as u8; t[slot * 64 + 26] = 4; })));
        mutations.push((format!("{name} slot: a BUG with anim_state 4"), Box::new(move |t| { t[slot * 64 + 24] = BUG as u8; t[slot * 64 + 26] = 4; })));
        mutations.push((format!("{name} slot: a PREDATOR with anim_state 2"), Box::new(move |t| { t[slot * 64 + 24] = PREDATOR as u8; t[slot * 64 + 26] = 2; })));
        mutations.push((format!("{name} slot: a PREDATOR with anim_state 3"), Box::new(move |t| { t[slot * 64 + 24] = PREDATOR as u8; t[slot * 64 + 26] = 3; })));
        mutations.push((format!("{name} slot: SHIELDED bit"), Box::new(move |t| set32(t, slot, 28, (ALIVE | SHIELDED) as i32))));
        mutations.push((format!("{name} slot: flag bit 3"), Box::new(move |t| set32(t, slot, 28, (ALIVE | 8) as i32))));
        mutations.push((format!("{name} slot: flag bit 31"), Box::new(move |t| set32(t, slot, 28, i32::MIN | ALIVE as i32))));
        for byte in [48usize, 55, 63] {
            mutations.push((format!("{name} slot: reserved byte {byte}"), Box::new(move |t| t[slot * 64 + byte] = 0x80)));
        }
    }
    mutations.push(("alive with health 0".into(), Box::new(move |t| { set32(t, dead, 20, 0); set32(t, dead, 28, ALIVE as i32); })));
    mutations.push(("alive with health < 0".into(), Box::new(move |t| { set32(t, dead, 20, -4); set32(t, dead, 28, ALIVE as i32); })));
    let mut target = World::new(256);
    flock_records(&mut target);
    let before = snap(&target.sim);
    for (what, m) in mutations {
        let mut table = donor_world.sim.table().to_vec();
        m(&mut table);
        let bad = forge(&table, 256, profile::ENTITY, 10 * TICK_NS);
        assert_eq!(target.sim.restore(&bad), Err(RestoreError::SlotBounds), "{what}");
        assert_unchanged(&target.sim, &before, &what);
    }
    // The boundary values themselves are valid, a dead slot may hold health <= 0, and bytes 40..47
    // (the third axis) are no longer reserved.
    // (They stand in the dynamic region, from slot 64 on; the static region has its own rules, below.)
    let (alive_slot, dead_slot) = (210usize, 211usize);
    let mut table = donor_world.sim.table().to_vec();
    let mut e = entity_at(&table, alive_slot);
    e.pos_x_um = wi;
    e.pos_y_um = -wi;
    e.pos_z_um = zm;
    e.vel_x_mm_s = 7200;
    e.vel_y_mm_s = -7200;
    e.vel_z_mm_s = -7200;
    e.health = 1;
    e.state_flags = ALIVE | HIT_FLASH;
    table[alive_slot * 64..(alive_slot + 1) * 64].copy_from_slice(bytemuck::bytes_of(&e));
    e.health = -5;
    e.state_flags = 0;
    e.pos_z_um = 0;
    e.vel_z_mm_s = 7200;
    table[dead_slot * 64..(dead_slot + 1) * 64].copy_from_slice(bytemuck::bytes_of(&e));
    // Species at their limits and every type in its region: a tree of species 3 in the static
    // region (zero velocity), a bug of species 3, a harrier and a boid of species 3 in the dynamic one.
    let still = EntityState { vel_x_mm_s: 0, vel_y_mm_s: 0, vel_z_mm_s: 0, ..e };
    let tree = EntityState { entity_type: TREE, anim_state: 3, health: 1, state_flags: ALIVE, ..still };
    table[5 * 64..6 * 64].copy_from_slice(bytemuck::bytes_of(&tree));
    let species = |entity_type, anim_state| EntityState { entity_type, anim_state, health: 1, state_flags: ALIVE, ..e };
    for (slot, s) in [(200usize, species(BUG, 3)), (201, species(PREDATOR, 1)), (202, species(BOID, 3)), (203, species(PREDATOR, 0)), (204, species(BUG, 0))] {
        table[slot * 64..(slot + 1) * 64].copy_from_slice(bytemuck::bytes_of(&s));
    }
    let ok = forge(&table, 256, profile::ENTITY, 10 * TICK_NS);
    assert_eq!(target.sim.restore(&ok), Ok(()));
}

/// `table` with slot `k` replaced by `e`.
fn with_slot(table: &[u8], k: usize, e: EntityState) -> Vec<u8> {
    let mut t = table.to_vec();
    t[k * 64..(k + 1) * 64].copy_from_slice(bytemuck::bytes_of(&e));
    t
}

// @spec NC-ZOO-SP-004, NC-ZOO-SIM-014
#[test]
fn restore_refuses_a_mobile_entity_in_the_static_region_a_tree_outside_it_and_a_moving_tree() {
    let (donor_world, _) = donor();
    let base = donor_world.ent(B + 1); // an alive boid of the donor's flock
    assert_eq!(base.state_flags & ALIVE, ALIVE);
    let still = EntityState { vel_x_mm_s: 0, vel_y_mm_s: 0, vel_z_mm_s: 0, ..base };
    let tree = EntityState { entity_type: TREE, health: 1, state_flags: ALIVE, anim_state: 0, ..still };
    let cases: Vec<(&str, Vec<u8>)> = vec![
        ("an alive BOID at slot 3", with_slot(donor_world.sim.table(), 3, EntityState { entity_type: BOID, ..base })),
        ("an alive BOID at slot 63", with_slot(donor_world.sim.table(), 63, EntityState { entity_type: BOID, ..base })),
        ("an alive PREDATOR at slot 3", with_slot(donor_world.sim.table(), 3, EntityState { entity_type: PREDATOR, anim_state: 1, ..base })),
        ("an alive BUG at slot 3", with_slot(donor_world.sim.table(), 3, EntityState { entity_type: BUG, anim_state: 2, ..base })),
        ("an alive TREE at slot 64", with_slot(donor_world.sim.table(), B as usize, tree)),
        ("an alive TREE at slot 200", with_slot(donor_world.sim.table(), 200, tree)),
        ("an alive TREE with vx", with_slot(donor_world.sim.table(), 5, EntityState { vel_x_mm_s: 1, ..tree })),
        ("an alive TREE with vy", with_slot(donor_world.sim.table(), 5, EntityState { vel_y_mm_s: -1, ..tree })),
        ("an alive TREE with vz", with_slot(donor_world.sim.table(), 5, EntityState { vel_z_mm_s: 1, ..tree })),
        ("the donor's own tree with a velocity", with_slot(donor_world.sim.table(), 0, EntityState { vel_x_mm_s: 5, ..donor_world.ent(0) })),
    ];
    let mut target = World::new(256);
    flock_records(&mut target);
    let before = snap(&target.sim);
    for (what, table) in cases {
        let bad = forge(&table, 256, profile::ENTITY, 10 * TICK_NS);
        assert_eq!(target.sim.restore(&bad), Err(RestoreError::SlotBounds), "{what}");
        assert_unchanged(&target.sim, &before, what);
    }
    // The same entities in their own regions restore: the tree below slot 64, the boid, bug and predator from 64 on.
    let mut table = donor_world.sim.table().to_vec();
    table = with_slot(&table, 5, tree);
    table = with_slot(&table, 200, EntityState { entity_type: BUG, anim_state: 2, ..base });
    table = with_slot(&table, 201, EntityState { entity_type: PREDATOR, anim_state: 1, ..base });
    assert_eq!(target.sim.restore(&forge(&table, 256, profile::ENTITY, 10 * TICK_NS)), Ok(()));
}

// @spec NC-ZOO-SP-004, NC-ZOO-SIM-014
#[test]
fn restore_applies_the_placement_rules_to_alive_slots_only() {
    // Slots 4..63 of the donor are all zero: entity_type 0 (a BOID by encoding) in the static region,
    // dead. They are the construction default and restore. Any dead slot's placement is immaterial
    // (nothing reads or draws it), so a dead tree beyond the static region, a dead tree with a stale
    // velocity, and dead mobile entities inside the static region all restore; the same entities alive
    // are refused (the previous test).
    let (donor_world, _) = donor();
    for k in 4..64usize {
        assert!(donor_world.sim.table()[k * 64..(k + 1) * 64].iter().all(|&b| b == 0), "slot {k} is the all-zero default");
    }
    let dead_tree = EntityState { entity_type: TREE, health: 0, state_flags: 0, ..donor_world.ent(0) };
    let dead_boid = EntityState { entity_type: BOID, health: 0, state_flags: 0, pos_x_um: 7, ..donor_world.ent(0) };
    let cases: Vec<(&str, Vec<u8>)> = vec![
        ("a dead TREE at slot 200", with_slot(donor_world.sim.table(), 200, dead_tree)),
        ("a dead TREE with a velocity at slot 5", with_slot(donor_world.sim.table(), 5, EntityState { vel_z_mm_s: 3, ..dead_tree })),
        ("a dead BOID with content at slot 3", with_slot(donor_world.sim.table(), 3, dead_boid)),
        ("a dead PREDATOR with content at slot 3", with_slot(donor_world.sim.table(), 3, EntityState { entity_type: PREDATOR, ..dead_boid })),
        ("a dead BUG with content at slot 3", with_slot(donor_world.sim.table(), 3, EntityState { entity_type: BUG, ..dead_boid })),
    ];
    for (what, table) in cases {
        let mut target = World::new(256);
        let ok = forge(&table, 256, profile::ENTITY, 10 * TICK_NS);
        assert_eq!(target.sim.restore(&ok), Ok(()), "{what}");
        assert!(target.sim.table() == &table[..], "{what}: the table is loaded as given");
    }
    let mut target = World::new(256);
    let img = donor_world.sim.committed_image().expect("the donor committed").to_vec();
    assert_eq!(target.sim.restore(&img), Ok(()), "the donor's own image, full of all-zero static slots, restores");
}

// @spec NC-ZOO-SP-004, NC-ZOO-SP-007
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
    let mut w = World::new(128);
    w.spawn(B, BOID, P0, (800, 0, 0), 100);
    w.spawn(B + 1, BOID, off(P0, (-8 << 20, 0, 0)), (800, 0, 0), 100);
    w.ticks(10);
    w.put(Cmd::damage(B, B, 5));
    w.checkpoint();
    let img = w.sim.committed_image().unwrap().to_vec();
    assert_eq!(w.ent(B).health, 95);
    assert_eq!(w.sim.restore(&img), Ok(()));
    w.tick();
    assert_eq!(w.send(Cmd::set_rot(B + 1, 5).at(10)), Ingest::Replayed);
    assert_eq!(w.ent(B).health, 95, "bucket 10 must be empty after restore");
}

// @spec NC-ZOO-SP-004, NC-ZOO-IN-004
#[test]
fn a_restored_run_accepts_and_rejects_the_same_commands_and_ends_in_the_same_state() {
    let mut enc = nc_zoo::encode::Encoder::new();
    let mut s = genesis(&mut enc, 0x5245_5354, 60, 0, 1, 3 << 20);
    for t in 0..20 {
        s.push(tick_rec(&mut enc, t));
    }
    s.push(Cmd::set_vel(B, (700, 700, 100)).at(20).rec(&mut enc)); // bucket 20, before the barrier
    s.push(cp_rec(&mut enc, 1, 20));
    let barrier_index = s.len() - 1;
    s.push(tick_rec(&mut enc, 20));
    s.push(tick_rec(&mut enc, 21));
    s.push(Cmd::set_rot(B + 1, 77).at(20).rec(&mut enc)); // late, in window: replays from the barrier
    s.push(Cmd::set_rot(B + 1, 78).at(19).rec(&mut enc)); // before the barrier: rejected
    s.push(Cmd::set_vel(B + 2, (-500, 500, -100)).at(21).rec(&mut enc));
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
