//! Ingress contract: host validation and the two gates (NC-ZOO-IN-001..007, 014, 016; SIM-015; RB-001).
mod common;
use common::*;
use nc_abi::{status, WireRecord};
use nc_zoo::consts::*;
use nc_zoo::encode::Encoder;
use nc_zoo::sim::Ingest;

/// Two boids (slots 0, 1) and a predator (slot 2), all owned by player 1, at tick 0.
fn arena() -> World {
    let mut w = World::new(256);
    w.spawn(0, BOID, (0, 0), (1000, 0), 100);
    w.spawn(1, BOID, (5 << 20, 0), (1000, 0), 100);
    w.spawn(2, PREDATOR, (-(5 << 20), 0), (1200, 0), 1);
    w
}

fn edit(mut r: WireRecord, f: impl FnOnce(&mut WireRecord)) -> WireRecord {
    f(&mut r);
    crc_fix(r)
}

// @spec NC-ZOO-IN-001
#[test]
fn encoder_records_pass_host_validation_as_layout_3() {
    let mut enc = Encoder::new();
    let ctx = nc_core::validate::ValidationCtx { layout_id: 3, slot_count: 256, last_committed_epoch: 0 };
    let c = Cmd::spawn(4, BOID, (1, 2), (3, 4), 5).at(7).rec(&mut enc);
    assert_eq!(nc_core::validate::validate(&c, &ctx), Ok(()));
    assert_eq!((c.layout_id, c.category_code, c.status_flag, c.domain_id), (3, SPAWN, status::NORMAL, 4));
    assert_eq!(c.timestamp_ns, 7 * TICK_NS);
    assert_eq!(c.record_flags & nc_abi::NC_RECFLAG_CRC_PRESENT, 1);
    assert_eq!(c.record_crc32, nc_abi::record_crc32(&c));
    let t = tick_rec(&mut enc, 9);
    assert_eq!(nc_core::validate::validate(&t, &ctx), Ok(()));
    assert_eq!((t.status_flag, t.sequence_id, t.timestamp_ns), (status::TICK, 9, 9 * TICK_NS));
}

// @spec NC-ZOO-IN-001
#[test]
fn host_validation_failures_dead_letter_with_the_host_reason_and_op_0xff() {
    let mut w = arena();
    let good = Cmd::set_vel(0, (5, 5)).rec(&mut w.enc);
    let cases: Vec<(&str, WireRecord, u16)> = vec![
        ("poison", w.enc.poison(), 1),
        ("unknown status", edit(good, |r| r.status_flag = 0x77), 2),
        ("unexpected status ALERT", edit(good, |r| r.status_flag = status::ALERT), 3),
        ("crc mismatch", { let mut r = good; r.record_crc32 ^= 1; r }, 4),
        ("reserved dlq_reason", edit(good, |r| r.dlq_reason = 3), 5),
        ("unknown layout", edit(good, |r| r.layout_id = 9), 6),
        ("wrong layout (fraud)", edit(good, |r| r.layout_id = 1), 7),
        ("domain out of range", Cmd::set_vel(256, (5, 5)).rec(&mut w.enc), 8),
        ("control with nonzero zero-list field", edit(tick_rec(&mut w.enc, 0), |r| r.domain_id = 5), 10),
    ];
    for (what, rec, reason) in cases {
        w.assert_dead_lettered(&rec, reason, 0xFF, what);
    }
}

// @spec NC-ZOO-IN-001, NC-ZOO-IN-016
#[test]
fn checkpoint_epochs_are_checked_against_the_last_committed_epoch_starting_at_zero() {
    let mut w = arena();
    let zero = cp_rec(&mut w.enc, 0, 0);
    w.assert_dead_lettered(&zero, 9, 0xFF, "epoch 0 before the first commit is a regression");
    w.ticks(2);
    assert_eq!(w.checkpoint(), 1);
    let again = cp_rec(&mut w.enc, 1, 2);
    w.assert_dead_lettered(&again, 9, 0xFF, "epoch 1 after epoch 1 committed");
}

// @spec NC-ZOO-IN-002
#[test]
fn a_gate_failure_is_reason_11_op_0_and_changes_nothing() {
    let mut w = arena();
    for category in [0u16, 7, 6000] {
        let r = edit(Cmd::set_vel(0, (5, 5)).rec(&mut w.enc), |r| r.category_code = category);
        w.assert_gate_rejects(&r, &format!("category {category}"));
    }
    let r = Cmd::set_vel(0, (5, 5)).by(2).rec(&mut w.enc);
    w.assert_gate_rejects(&r, "wrong owner");
    assert_eq!(w.sim.dlq_count(), 4);
    // A rejected record never reaches the input log: the entity keeps its velocity and a replay
    // (forced by a later late command) does not resurrect the rejected one.
    w.tick();
    assert_eq!(w.send(Cmd::set_rot(1, 7).at(0)), Ingest::Replayed);
    assert_eq!(w.sim.dlq_count(), 4);
}

// @spec NC-ZOO-IN-003
#[test]
fn clock_gate_rejects_inconsistent_tick_and_checkpoint_records() {
    let mut w = arena();
    let ahead = w.enc.control(status::TICK, 5, 5 * TICK_NS);
    w.assert_dead_lettered(&ahead, 10, 0xFF, "TICK ahead of the clock");
    let bad_ts = w.enc.control(status::TICK, 0, 1);
    w.assert_dead_lettered(&bad_ts, 10, 0xFF, "TICK timestamp");
    w.ticks(3);
    let stale = tick_rec(&mut w.enc, 2);
    w.assert_dead_lettered(&stale, 10, 0xFF, "TICK behind the clock");
    let cp_ts = w.enc.control(status::CHECKPOINT, 1, 2 * TICK_NS);
    w.assert_dead_lettered(&cp_ts, 10, 0xFF, "CHECKPOINT timestamp behind the clock");
    let cp_zero = w.enc.control(status::CHECKPOINT, 1, 0);
    w.assert_dead_lettered(&cp_zero, 10, 0xFF, "CHECKPOINT timestamp zero");
    assert_eq!(w.sim.current_tick(), 3);
    assert_eq!(w.sim.epoch(), 0);
    assert_eq!(w.checkpoint(), 1, "a consistent CHECKPOINT still commits");
}

// @spec NC-ZOO-IN-004
#[test]
fn window_rejects_future_ticks_and_inconsistent_timestamps() {
    let mut w = arena();
    let future = Cmd::set_rot(0, 1).at(1).rec(&mut w.enc);
    w.assert_gate_rejects(&future, "target_tick = current_tick + 1");
    let skew = edit(Cmd::set_rot(0, 1).at(0).rec(&mut w.enc), |r| r.timestamp_ns = TICK_NS);
    w.assert_gate_rejects(&skew, "timestamp_ns != target_tick * TICK_NS");
    let skew0 = edit(Cmd::set_rot(0, 1).at(0).rec(&mut w.enc), |r| r.timestamp_ns += 1);
    w.assert_gate_rejects(&skew0, "timestamp_ns off by one");
}

// @spec NC-ZOO-IN-004, NC-ZOO-SIM-015
#[test]
fn window_lower_bound_is_current_tick_minus_63_saturating() {
    let mut w = arena();
    w.ticks(5);
    // current_tick 5: 5 - 63 would underflow; the bound saturates to 0.
    assert_eq!(w.sim.window_low(), 0);
    assert_eq!(w.send(Cmd::set_rot(0, 1).at(0)), Ingest::Replayed);
    w.ticks(58); // current_tick 63
    assert_eq!(w.sim.window_low(), 0);
    assert_eq!(w.send(Cmd::set_rot(0, 2).at(0)), Ingest::Replayed);
    w.tick(); // current_tick 64
    assert_eq!(w.sim.window_low(), 1);
    let r = Cmd::set_rot(0, 3).at(0).rec(&mut w.enc);
    w.assert_gate_rejects(&r, "tick 0 at current_tick 64");
    assert_eq!(w.send(Cmd::set_rot(0, 3).at(1)), Ingest::Replayed);
    w.ticks(6); // current_tick 70, window [7, 70]
    let r = Cmd::set_rot(0, 3).at(6).rec(&mut w.enc);
    w.assert_gate_rejects(&r, "tick 6 at current_tick 70");
    assert_eq!(w.send(Cmd::set_rot(0, 3).at(7)), Ingest::Replayed);
    assert_eq!(w.send(Cmd::set_rot(0, 3).at(70)), Ingest::Applied);
}

// @spec NC-ZOO-IN-004, NC-ZOO-SP-001
#[test]
fn window_lower_bound_includes_the_last_barrier_tick() {
    let mut w = arena();
    w.ticks(10);
    w.checkpoint();
    assert_eq!(w.sim.last_barrier_tick(), 10);
    w.ticks(3);
    let r = Cmd::set_rot(0, 3).at(9).rec(&mut w.enc);
    w.assert_gate_rejects(&r, "tick before the barrier");
    assert_eq!(w.send(Cmd::set_rot(0, 3).at(10)), Ingest::Replayed, "the barrier tick itself is in the window");
}

// @spec NC-ZOO-IN-005
#[test]
fn shape_rejects_bad_category_target_entity_and_nonzero_reserved_payload_bytes() {
    let mut w = arena();
    let r = Cmd { target: 256, ..Cmd::damage(0, 0, 1) }.rec(&mut w.enc);
    w.assert_gate_rejects(&r, "target_entity = slot_count");
    let r = Cmd { target: u32::MAX, ..Cmd::damage(0, 0, 1) }.rec(&mut w.enc);
    w.assert_gate_rejects(&r, "target_entity = u32::MAX");
    for i in [24usize, 25, 40, 63] {
        let good = Cmd::set_vel(0, (5, 5)).rec(&mut w.enc);
        w.assert_gate_rejects(&with_payload_byte(good, i, 1), &format!("payload byte {i}"));
    }
    let spawn = Cmd::spawn(9, BOID, (0, 0), (0, 0), 1).rec(&mut w.enc);
    w.assert_gate_rejects(&with_payload_byte(spawn, 30, 0x80), "payload byte 30 on a SPAWN");
}

type Setter = (&'static str, fn(&mut Cmd));
const PX: Setter = ("primary x", |c| c.x = 1);
const PY: Setter = ("primary y", |c| c.y = 1);
const SX: Setter = ("secondary x", |c| c.vx = 1);
const SY: Setter = ("secondary y", |c| c.vy = 1);
const AM: Setter = ("amount", |c| c.amount = 1);
const ET: Setter = ("entity_type", |c| c.et = 1);
const AN: Setter = ("anim_state", |c| c.anim = 1);

// @spec NC-ZOO-IN-005
#[test]
fn unused_fields_must_be_zero_for_each_command_kind() {
    // zoo-design 4.4: the "fields that must be zero" column.
    let kinds: Vec<(&str, Cmd, Vec<Setter>)> = vec![
        ("SET_VELOCITY", Cmd::set_vel(0, (10, 10)), vec![PX, PY, AM, ET, AN]),
        ("DAMAGE", Cmd::damage(0, 1, 1), vec![PX, PY, SX, SY, ET, AN]),
        ("DESPAWN", Cmd::despawn(0), vec![PX, PY, SX, SY, AM, ET, AN]),
        ("ABILITY", Cmd::ability(0, 1), vec![PX, PY, SX, SY, AM, ET, AN]),
        ("SET_ROTATION", Cmd::set_rot(0, 5), vec![PX, PY, SX, SY, ET, AN]),
    ];
    for (name, base, setters) in kinds {
        let fresh = || {
            let mut w = arena();
            w.ticks(20); // the ABILITY cooldown has elapsed
            w
        };
        let mut w = fresh();
        let tick = w.sim.current_tick();
        assert_eq!(w.send(base.at(tick)), Ingest::Applied, "{name}: the zero-field form must pass");
        for (field, set) in setters {
            let mut w = fresh();
            let mut c = base.at(tick);
            set(&mut c);
            let r = c.rec(&mut w.enc);
            w.assert_gate_rejects(&r, &format!("{name} with nonzero {field}"));
        }
    }
}

// @spec NC-ZOO-IN-006
#[test]
fn spawn_gate_rejects_each_violation_and_accepts_the_boundaries() {
    let w_ = W as i32;
    let rejects: Vec<(&str, Cmd)> = vec![
        ("slot alive", Cmd::spawn(0, BOID, (0, 0), (0, 0), 1)),
        ("target_entity != domain", Cmd { target: 5, ..Cmd::spawn(4, BOID, (0, 0), (0, 0), 1) }),
        ("entity_type 3", Cmd::spawn(4, 3, (0, 0), (0, 0), 1)),
        ("amount 0", Cmd::spawn(4, BOID, (0, 0), (0, 0), 0)),
        ("amount -1", Cmd::spawn(4, BOID, (0, 0), (0, 0), -1)),
        ("pos x > W", Cmd::spawn(4, BOID, (w_ + 1, 0), (0, 0), 1)),
        ("pos x < -W", Cmd::spawn(4, BOID, (-w_ - 1, 0), (0, 0), 1)),
        ("pos y > W", Cmd::spawn(4, BOID, (0, w_ + 1), (0, 0), 1)),
        ("pos y < -W", Cmd::spawn(4, BOID, (0, -w_ - 1), (0, 0), 1)),
        ("vel x > 7200", Cmd::spawn(4, BOID, (0, 0), (7201, 0), 1)),
        ("vel x < -7200", Cmd::spawn(4, BOID, (0, 0), (-7201, 0), 1)),
        ("vel y > 7200", Cmd::spawn(4, BOID, (0, 0), (0, 7201), 1)),
        ("vel y < -7200", Cmd::spawn(4, BOID, (0, 0), (0, -7201), 1)),
    ];
    for (what, c) in rejects {
        let mut w = arena();
        let r = c.rec(&mut w.enc);
        w.assert_gate_rejects(&r, what);
    }
    let accepts: Vec<(&str, Cmd)> = vec![
        ("pos +W corner", Cmd::spawn(4, BOID, (w_, w_), (0, 0), 1)),
        ("pos -W corner", Cmd::spawn(4, PREDATOR, (-w_, -w_), (0, 0), 1)),
        ("vel +7200", Cmd::spawn(4, BOID, (0, 0), (7200, 7200), 1)),
        ("vel -7200", Cmd::spawn(4, BEACON, (0, 0), (-7200, -7200), i32::MAX)),
    ];
    for (what, c) in accepts {
        let mut w = arena();
        assert_eq!(w.send(c), Ingest::Applied, "{what}");
    }
}

// @spec NC-ZOO-IN-007
#[test]
fn subject_and_target_gate_for_non_spawn_commands() {
    let rejects: Vec<(&str, Cmd)> = vec![
        ("SET_VELOCITY dead subject", Cmd::set_vel(9, (5, 5))),
        ("DESPAWN dead subject", Cmd::despawn(9)),
        ("ABILITY dead subject", Cmd::ability(9, 0)),
        ("DAMAGE dead subject", Cmd::damage(9, 0, 1)),
        ("SET_ROTATION dead subject", Cmd::set_rot(9, 1)),
        ("SET_VELOCITY wrong owner", Cmd::set_vel(0, (5, 5)).by(2)),
        ("DESPAWN wrong owner", Cmd::despawn(0).by(2)),
        ("SET_VELOCITY target != domain", Cmd { target: 1, ..Cmd::set_vel(0, (5, 5)) }),
        ("DESPAWN target != domain", Cmd { target: 1, ..Cmd::despawn(0) }),
        ("SET_ROTATION target != domain", Cmd { target: 1, ..Cmd::set_rot(0, 5) }),
        ("SET_VELOCITY vx 7201", Cmd::set_vel(0, (7201, 0))),
        ("SET_VELOCITY vy -7201", Cmd::set_vel(0, (0, -7201))),
        ("DAMAGE dead target", Cmd::damage(0, 9, 1)),
        ("ABILITY dead target", Cmd::ability(0, 9)),
        ("DAMAGE amount 0", Cmd::damage(0, 1, 0)),
        ("DAMAGE amount -1", Cmd::damage(0, 1, -1)),
        ("SET_ROTATION 3143", Cmd::set_rot(0, 3143)),
        ("SET_ROTATION -3143", Cmd::set_rot(0, -3143)),
    ];
    for (what, c) in rejects {
        let mut w = arena();
        w.ticks(20);
        let r = c.at(20).rec(&mut w.enc);
        w.assert_gate_rejects(&r, what);
    }
    let accepts: Vec<(&str, Cmd)> = vec![
        ("SET_VELOCITY +-7200", Cmd::set_vel(0, (7200, -7200))),
        ("SET_ROTATION 3142", Cmd::set_rot(0, 3142)),
        ("SET_ROTATION -3142", Cmd::set_rot(0, -3142)),
        ("DAMAGE of another player's entity", Cmd::damage(0, 2, 1)),
        ("DAMAGE self", Cmd::damage(0, 0, 1)),
    ];
    for (what, c) in accepts {
        let mut w = arena();
        w.ticks(20);
        assert_eq!(w.send(c.at(20)), Ingest::Applied, "{what}");
    }
}

// @spec NC-ZOO-IN-007
#[test]
fn ability_cooldown_is_twenty_ticks_from_last_ability_tick() {
    let mut w = arena();
    w.ticks(19);
    // A SPAWN leaves last_ability_tick = 0, so the cooldown does not apply to the first ABILITY.
    assert_eq!(w.send(Cmd::ability(0, 1).at(19)), Ingest::Applied);
    assert_eq!(w.ent(0).last_ability_tick, 19);
    w.tick();
    let r = Cmd::ability(0, 1).at(20).rec(&mut w.enc);
    w.assert_gate_rejects(&r, "1 tick after the previous ability");
    w.ticks(18); // current_tick 38
    let r = Cmd::ability(0, 1).at(38).rec(&mut w.enc);
    w.assert_gate_rejects(&r, "19 ticks after the previous ability");
    w.tick();
    assert_eq!(w.send(Cmd::ability(0, 1).at(39)), Ingest::Applied);
    assert_eq!(w.ent(0).last_ability_tick, 39);
    // A late ability is judged against the live last_ability_tick (IN-016).
    w.ticks(5);
    let r = Cmd::ability(0, 1).at(41).rec(&mut w.enc);
    w.assert_gate_rejects(&r, "late ability inside the cooldown");
    // Another entity has its own cooldown.
    assert_eq!(w.send(Cmd::ability(1, 1).at(41)), Ingest::Replayed);
}

// @spec NC-ZOO-IN-016
#[test]
fn gate_conditions_read_the_live_table_whatever_the_target_tick() {
    let mut w = arena();
    w.ticks(10);
    // Entity 0 is despawned at tick 10 (live table: dead) ...
    w.put(Cmd::despawn(0));
    // ... so a late command at tick 5 on entity 0 is rejected even though entity 0 was alive then.
    let r = Cmd::set_rot(0, 9).at(5).rec(&mut w.enc);
    w.assert_gate_rejects(&r, "late command on an entity dead in the live table");
    // And a late SPAWN into the (live-)dead slot is accepted although the slot was alive at tick 5.
    assert_eq!(w.send(Cmd::spawn(0, BOID, (0, 0), (0, 0), 3).at(5)), Ingest::Replayed);
}

// @spec NC-ZOO-IN-014
#[test]
fn dlq_form_is_the_original_bytes_except_45_to_47_oldest_first() {
    let mut w = arena();
    let a = Cmd::set_vel(0, (5, 5)).by(2).rec(&mut w.enc); // gate: reason 11, op 0
    let b = w.enc.poison(); // host: reason 1, op 0xFF
    let c = w.enc.control(status::TICK, 9, 9 * TICK_NS); // clock gate: reason 10, op 0xFF
    for r in [&a, &b, &c] {
        assert!(matches!(w.sim.ingest(r), Ingest::DeadLettered { .. }));
    }
    let dlq = w.sim.dlq_recent();
    assert_eq!(dlq.len(), 3);
    for ((orig, form), (op, reason)) in [&a, &b, &c].into_iter().zip(&dlq).zip([(0u8, 11u16), (0xFF, 1), (0xFF, 10)]) {
        let (o, f) = (rec_bytes(orig), rec_bytes(form));
        assert_eq!(&o[..45], &f[..45]);
        assert_eq!(&o[48..], &f[48..]);
        assert_eq!(f[45], op);
        assert_eq!(u16::from_le_bytes([f[46], f[47]]), reason);
    }
    assert_eq!(w.sim.dlq_count(), 3);
    assert_eq!(w.sim.last_dlq_reason(), 10);
    assert_eq!(w.sim.dlq_digest(), sha(&records_bytes(&dlq)));
}

// @spec NC-ZOO-IN-014
#[test]
fn dlq_ring_keeps_the_most_recent_256_while_the_digest_covers_all() {
    let mut w = World::new(64);
    let mut all = Vec::new();
    for _ in 0..300 {
        let p = w.enc.poison();
        assert_eq!(w.sim.ingest(&p), Ingest::DeadLettered { reason: 1, op_index: 0xFF });
        all.push(nc_core::forms::dlq_record(&p, 0xFF, 1));
    }
    assert_eq!(w.sim.dlq_count(), 300);
    let recent = w.sim.dlq_recent();
    assert_eq!(recent.len(), 256);
    assert!(recent == all[44..], "ring must hold records 44..300 oldest first");
    assert_eq!(w.sim.dlq_digest(), sha(&records_bytes(&all)));
}

// @spec NC-ZOO-RB-001
#[test]
fn an_input_log_bucket_holds_256_commands_and_rejects_the_next() {
    let mut w = World::new(256);
    w.spawn(0, BOID, (0, 0), (1000, 0), 100); // 1 of 256 in bucket 0
    for i in 1..256 {
        w.put(Cmd::set_rot(0, i));
    }
    let r = Cmd::set_rot(0, 999).at(0).rec(&mut w.enc);
    w.assert_gate_rejects(&r, "257th command of tick 0");
    // The bucket of another tick is independent, and a full bucket stays full across a TICK.
    w.tick();
    w.put(Cmd::set_rot(0, 5));
    let r = Cmd::set_rot(0, 999).at(0).rec(&mut w.enc);
    w.assert_gate_rejects(&r, "late 257th command of tick 0");
}
