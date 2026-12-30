// lane: proof-schedule
//! From seed to plan, the plan grammar, the kill list and the predicted survivor (`proof-design.md` §5.3, §5.4).
//!
//! Known answers were computed apart from the crate, by hand or by a short script that follows the text of §5.3.
use nc_conformance::cell::run_limited;
use nc_gym_card::proof::args::KillChoice;
use nc_gym_card::proof::epochs::{EpochLine, Mark};
use nc_gym_card::proof::fixtures;
use nc_gym_card::proof::life::{Evidence, Phase};
use nc_gym_card::proof::parent::{kill_run, KillRun, KillRunSpec, LifeRecord};
use nc_gym_card::proof::plan::{Cut, Kill, KillClass, KillIndex, Plan, PlanTopology, Tail};
use nc_gym_card::proof::schedule::{
    check, commit_kind, drawn_cut, draws, kill_list, plan, plan_from_draws, predicted_survivor, resolved, tail_bytes, with_finish, CommitKind, Timeline, CLOSING_SYNC,
};
use nc_gym_card::proof::Scale;
use std::path::{Path, PathBuf};
use std::process::Command;
use std::time::Duration;

const CLASSES: [KillClass; 6] = [KillClass::Commit, KillClass::Restore, KillClass::Source, KillClass::Egress, KillClass::Dlq, KillClass::Tick];

/// Length of a header `write_at`: one page.
const PAGE: u64 = 4096;

// ---------------------------------------------------------------- the reference run the tests plan against

fn epoch_line(epoch_id: u64, ingress: u64, egress: u64, dlq: u64, header: [u8; 128]) -> EpochLine {
    EpochLine { mark: Mark::Closed, life: 0, epoch_id, ingress, egress, dlq, state_root: [epoch_id as u8; 32], header }
}

/// A header that differs from every other epoch's in bytes 0 to 125. Byte 126 is 0x7E in all of them and byte 127 is
/// 0, except in the third, so a tail can equal an old header from byte 126 and zeros from byte 127.
fn header(g: usize) -> [u8; 128] {
    let mut h = [g as u8; 128];
    h[126] = 0x7E;
    h[127] = if g == 3 { 0x33 } else { 0 };
    h
}

/// Five epochs whose ids have gaps, so that an epoch id and a position in the barrier list cannot be confused.
///
/// | g | id | ingress positions | egress | DLQ | accepted TICKs |
/// |---|---|---|---|---|---|
/// | 1 | 10 | 0 to 9 | 0 to 3 | none | 5 |
/// | 2 | 20 | 10 to 24 | none | 0 to 2 | 12, 20 |
/// | 3 | 30 | 25 | none | none | none |
/// | 4 | 50 | 26 to 39 | 4 to 8 | none | 30 |
/// | 5 | 70 | 40 to 59 | 9 to 19 | 3 to 4 | 45, 55 |
///
/// END_OF_STREAM is record 60.
fn timeline() -> Timeline {
    Timeline {
        rules_version: 1,
        epochs: vec![
            epoch_line(10, 10, 4, 0, header(1)),
            epoch_line(20, 25, 4, 3, header(2)),
            epoch_line(30, 26, 4, 3, header(3)),
            epoch_line(50, 40, 9, 3, header(4)),
            epoch_line(70, 60, 20, 5, header(5)),
        ],
        ticks: vec![5, 12, 20, 30, 45, 55],
        records: 61,
    }
}

/// `n` epochs with the ids 1 to `n`, ten records each, with one egress record, one dead letter and one TICK.
fn uniform(n: u64) -> Timeline {
    Timeline {
        rules_version: 1,
        epochs: (1..=n).map(|g| epoch_line(g, 10 * g, g, g, header((g % 100) as usize + 4))).collect(),
        ticks: (0..n).map(|g| 10 * g + 4).collect(),
        records: 10 * n + 1,
    }
}

/// Draws with the first four given and the rest 0.
fn first_four(d0: u64, d1: u64, d2: u64, d3: u64) -> [u64; 11] {
    [d0, d1, d2, d3, 0, 0, 0, 0, 0, 0, 0]
}

/// The kill planned from four draws. With 1,000 kills left the window `w` is 2, or 1 for the last epoch, so `d1`
/// 0 aims at the first epoch after the survivor and 1 at the second.
fn kill_of(d0: u64, d1: u64, d2: u64, d3: u64, survivor: u64) -> Kill {
    plan_from_draws(&first_four(d0, d1, d2, d3), 1000, survivor, &timeline()).0.kill.expect("a kill")
}

fn kill(class: KillClass, epoch_id: u64, index: u64, cut: Cut) -> Kill {
    Kill { class, epoch_id, index: KillIndex::At(index), cut }
}

fn default_topology() -> PlanTopology {
    PlanTopology { partition: vec![3], batch: 4096, ring: 1024, verify: false }
}

fn parsed(text: &str) -> Plan {
    Plan::parse(text).unwrap_or_else(|e| panic!("{text}: {e}"))
}

// ---------------------------------------------------------------- the draws

// @spec NC-GYM-CARD-PROOF-082
#[test]
fn a_life_draws_eleven_values_from_a_generator_seeded_by_the_schedule_seed_and_its_number() {
    assert_eq!(
        draws(0, 0),
        [
            0x238275bc38fcbe91,
            0xf89a2566b5822c54,
            0x47200e1d9780fa44,
            0xe710dc7a64e2470a,
            0xa8638de0a181ac7f,
            0x50a9c0499f748350,
            0xdea82430cee0c93a,
            0x2c4897beba42690d,
            0x2f35d591d24feba6,
            0xa52e631175ab8128,
            0xab76a0c8f52247ee
        ]
    );
    assert_eq!(
        draws(1, 1),
        [
            0x5775264a9a7e1b09,
            0x9c0002e01d4a175e,
            0xf029a3fa23f10e5a,
            0xbe47469392a573ad,
            0x5abcdf663a6ed24d,
            0x7bc65cc68c34e247,
            0x580cdb31fe108be2,
            0x5290622819cd9037,
            0x4c7d6be02495dd70,
            0x234e8655ed70c529,
            0x944d36f0c2f1b843
        ]
    );
    assert_eq!(
        draws(u64::MAX, u64::MAX),
        [
            0xf14a310831123e0a,
            0x673f30f72147ad25,
            0x690df2e16b347af3,
            0xfddf6f778d2c80db,
            0x1980c6cad65da79a,
            0xa992093ae5f807d5,
            0xc4e405976d772bdd,
            0x8b0aedcd78c07135,
            0x1c81319c2533ee01,
            0x06c44eca8a50bc09,
            0xc5f28dd54062ff3b
        ]
    );
}

// @spec NC-GYM-CARD-PROOF-082, NC-GYM-CARD-PROOF-126
#[test]
fn a_seed_a_life_and_a_survivor_give_the_plans_a_second_implementation_gives() {
    let t = timeline();
    // seed, kills, life, survivor, plan, class drawn. Three of them fall back from `egress` to `source` or have no epoch left.
    let known: [(u64, u32, u64, u64, &str, KillClass); 13] = [
        (1, 3, 0, 0, "commit:10:13:~14871899889091618673@2,1/b2/r1/v0+23,250,0x62066530bfa1767c", KillClass::Commit),
        (1, 3, 1, 1, "source:20:19:-@2,1/b2/r16/v1+368,297,0x944d36f0c2f1b843", KillClass::Source),
        (1, 3, 2, 2, "commit:70:5:~3042388159972110417@1,1,1/b1/r1/v1+240,41,0xdaa3ccdcd4372364", KillClass::Commit),
        (1, 3, 3, 3, "finish@3/b333/r1024/v1+63,189,0x1bc32b8c52c8c665", KillClass::Commit),
        (2026, 9, 7, 4, "commit:70:10:~15116807236569715595@3/b333/r4/v1+174,93,0xfd96d373ea930564", KillClass::Commit),
        (7, 4, 0, 0, "restore:0:9:-@1,2/b333/r4/v0+456,0,0x3748e7a14375dd52", KillClass::Restore),
        (7, 4, 1, 0, "source:20:21:-@3/b3/r16/v1+256,144,0x31af580956479177", KillClass::Egress),
        (7, 4, 2, 5, "source:70:60:-@2,1/b4096/r2/v0+430,412,0xdc896084707ab7f3", KillClass::Dlq),
        (7, 4, 3, 5, "source:70:60:-@2,1/b3/r16/v0+381,61,0xd3589d4b66f7082f", KillClass::Commit),
        (9, 6, 2, 1, "tick:20:20:-@1,1,1/b1/r1024/v0+342,489,0x1d77d99deb0057f6", KillClass::Tick),
        (9, 6, 3, 3, "commit:50:7:~16592885628388094885@1,1,1/b1/r1024/v1+334,461,0x47603ac7ea1670b9", KillClass::Commit),
        (9, 6, 5, 2, "commit:70:4:~3384237704661316831@3/b4096/r1/v1+390,267,0xb386d867de711fa8", KillClass::Commit),
        (u64::MAX, 25, 3, 0, "egress:10:2:62@1,1,1/b333/r1024/v1+215,194,0x1026a0f177abe741", KillClass::Egress),
    ];
    for (seed, kills, life, survivor, text, class) in known {
        let (p, drawn) = plan(seed, kills, life, survivor, &t);
        assert_eq!(p.to_string(), text, "seed {seed}, life {life}");
        assert_eq!(drawn, class, "seed {seed}, life {life}");
    }
}

// @spec NC-GYM-CARD-PROOF-083
#[test]
fn the_first_draw_picks_the_class_by_its_remainder_of_sixteen() {
    use KillClass::*;
    let table = [Commit, Commit, Commit, Commit, Commit, Commit, Restore, Restore, Restore, Source, Source, Egress, Egress, Dlq, Tick, Tick];
    // Interval 5 holds an egress record, a dead letter and a TICK, so no class falls back.
    for high in [0u64, 16, 1 << 40, u64::MAX - 15] {
        for (rest, class) in table.into_iter().enumerate() {
            let (p, drawn) = plan_from_draws(&first_four(high + rest as u64, 0, 0, 0), 1000, 4, &timeline());
            assert_eq!(drawn, class, "d0 = {high} + {rest}");
            assert_eq!(p.kill.unwrap().class, class, "d0 = {high} + {rest}");
        }
    }
}

// @spec NC-GYM-CARD-PROOF-084
#[test]
fn the_target_epoch_lies_in_a_window_that_spreads_the_kills_left_over_the_epochs_left() {
    let t = uniform(40);
    // survivor, kills left, w
    let windows = [
        (0, 25, 3),    // 80 / 26 = 3
        (0, 1, 40),    // 80 / 2, all of them
        (0, 2, 26),    // 80 / 3 = 26
        (0, 79, 2),    // 80 / 80 = 1, raised to 2
        (0, 1000, 2),  // 0, raised to 2
        (10, 7, 7),    // 60 / 8 = 7
        (38, 5, 2),    // 4 / 6 = 0, raised to 2
        (39, 1, 1),    // one epoch left
        (39, 1000, 1), // one epoch left
    ];
    for (s, k, w) in windows {
        for d1 in 0..2 * w {
            let (p, _) = plan_from_draws(&first_four(0, d1, 0, 0), k, s, &t);
            assert_eq!(p.kill.unwrap().epoch_id, s + 1 + d1 % w, "survivor {s}, {k} kills left, d1 = {d1}");
        }
    }
    // The draw is unsigned: 2^64 - 1 leaves 1 when divided by 7.
    assert_eq!(plan_from_draws(&first_four(0, u64::MAX, 0, 0), 7, 10, &t).0.kill.unwrap().epoch_id, 12);
}

// @spec NC-GYM-CARD-PROOF-087, NC-GYM-CARD-PROOF-482
#[test]
fn a_commit_kill_takes_its_index_from_the_third_draw_and_hands_the_fourth_on_unresolved() {
    for (d2, index) in [(0, 0), (1, 1), (15, 15), (16, 0), (35, 3), (u64::MAX, 15)] {
        assert_eq!(kill_of(3, 1, d2, 99, 2), kill(KillClass::Commit, 50, index, Cut::Drawn(99)), "d2 = {d2}");
    }
    for d3 in [0, 1, 128, u64::MAX] {
        assert_eq!(kill_of(0, 0, 9, d3, 0), kill(KillClass::Commit, 10, 9, Cut::Drawn(d3)));
    }
    assert!(plan_from_draws(&first_four(0, 0, 9, 114), 1000, 0, &timeline()).0.to_string().starts_with("commit:10:9:~114@"));
}

// @spec NC-GYM-CARD-PROOF-088
#[test]
fn a_restore_kill_names_the_epoch_being_restored_and_takes_its_index_from_the_third_draw() {
    for (d2, index) in [(0, 0), (19, 19), (20, 0), (47, 7), (u64::MAX, 15)] {
        assert_eq!(kill_of(6, 1, d2, 5, 0), kill(KillClass::Restore, 0, index, Cut::Whole), "nothing restored, d2 = {d2}");
        assert_eq!(kill_of(8, 1, d2, 5, 4), kill(KillClass::Restore, 50, index, Cut::Whole), "epoch 4 restored, d2 = {d2}");
    }
}

// @spec NC-GYM-CARD-PROOF-090
#[test]
fn a_source_kill_aims_at_a_position_of_the_target_interval_its_barrier_included() {
    // Interval 1 is 0 to 9, interval 2 is 10 to 24, interval 3 is the CHECKPOINT 25 alone.
    for (d2, p) in [(0, 0), (9, 9), (10, 0), (u64::MAX, 5)] {
        assert_eq!(kill_of(9, 0, d2, 7, 0), kill(KillClass::Source, 10, p, Cut::Whole), "d2 = {d2}");
    }
    for (d2, p) in [(0, 10), (14, 24), (15, 10)] {
        assert_eq!(kill_of(10, 1, d2, 7, 0), kill(KillClass::Source, 20, p, Cut::Whole), "d2 = {d2}");
    }
    for d2 in [0, 1, 12345] {
        assert_eq!(kill_of(9, 0, d2, 7, 2), kill(KillClass::Source, 30, 25, Cut::Whole), "d2 = {d2}");
    }
}

// @spec NC-GYM-CARD-PROOF-091
#[test]
fn a_sink_kill_aims_at_a_record_of_the_file_and_cuts_it_below_128_bytes() {
    // Egress records of interval 4 are 4 to 8; dead letters of interval 5 are 3 and 4.
    for (d2, d3, record, cut) in [(0, 0, 4, 0), (4, 127, 8, 127), (5, 128, 4, 0), (7, 300, 6, 44)] {
        assert_eq!(kill_of(11, 1, d2, d3, 2), kill(KillClass::Egress, 50, record, Cut::Bytes(cut)), "d2 = {d2}, d3 = {d3}");
    }
    for (d2, d3, record, cut) in [(0, 1, 3, 1), (1, 129, 4, 1), (2, u64::MAX, 3, 127)] {
        assert_eq!(kill_of(13, 0, d2, d3, 4), kill(KillClass::Dlq, 70, record, Cut::Bytes(cut)), "d2 = {d2}, d3 = {d3}");
    }
}

// @spec NC-GYM-CARD-PROOF-092
#[test]
fn a_tick_kill_names_the_ingress_position_of_a_tick_of_the_target_interval() {
    for (d2, position) in [(0, 12), (1, 20), (2, 12), (u64::MAX, 20)] {
        assert_eq!(kill_of(14, 1, d2, 9, 0), kill(KillClass::Tick, 20, position, Cut::Whole), "d2 = {d2}");
    }
    assert_eq!(kill_of(15, 0, 0, 9, 0), kill(KillClass::Tick, 10, 5, Cut::Whole));
}

// @spec NC-GYM-CARD-PROOF-093
#[test]
fn a_kill_with_nothing_to_hit_in_its_interval_becomes_a_source_kill_there_and_keeps_the_class_drawn() {
    // d0, d1, survivor, target id, first position, length, class drawn
    let cases = [
        (11, 1, 0, 20, 10, 15, KillClass::Egress),
        (12, 0, 2, 30, 25, 1, KillClass::Egress),
        (13, 0, 0, 10, 0, 10, KillClass::Dlq),
        (13, 1, 2, 50, 26, 14, KillClass::Dlq),
        (14, 0, 2, 30, 25, 1, KillClass::Tick),
        (15, 0, 2, 30, 25, 1, KillClass::Tick),
    ];
    for (d0, d1, s, id, first, length, class) in cases {
        for d2 in [0, 1, 13, 1000] {
            let (p, drawn) = plan_from_draws(&first_four(d0, d1, d2, 77), 1000, s, &timeline());
            assert_eq!(p.kill, Some(kill(KillClass::Source, id, first + d2 % length, Cut::Whole)), "d0 = {d0}, d2 = {d2}");
            assert_eq!(drawn, class);
        }
    }
}

// @spec NC-GYM-CARD-PROOF-094
#[test]
fn a_tick_that_host_validation_rejects_is_no_target() {
    // The timeline lists accepted TICKs only. With the TICK at 12 rejected, interval 2 has one target; with both, none.
    let mut t = timeline();
    t.ticks = vec![5, 20, 30, 45, 55];
    for d2 in 0..4 {
        assert_eq!(plan_from_draws(&first_four(14, 1, d2, 0), 1000, 0, &t).0.kill, Some(kill(KillClass::Tick, 20, 20, Cut::Whole)));
    }
    t.ticks = vec![5, 30, 45, 55];
    assert_eq!(plan_from_draws(&first_four(14, 1, 3, 0), 1000, 0, &t).0.kill, Some(kill(KillClass::Source, 20, 13, Cut::Whole)));
}

// @spec NC-GYM-CARD-PROOF-095
#[test]
fn with_every_epoch_committed_an_even_draw_kills_the_restore_and_an_odd_one_the_last_pull() {
    for d0 in 0..32 {
        let expected = if d0 % 2 == 0 { kill(KillClass::Restore, 70, 27 % 20, Cut::Whole) } else { kill(KillClass::Source, 70, 60, Cut::Whole) };
        for kills_left in [1, 9] {
            let (p, _) = plan_from_draws(&first_four(d0, 3, 27, 5), kills_left, 5, &timeline());
            assert_eq!(p.kill, Some(expected), "d0 = {d0}");
        }
    }
}

// @spec NC-GYM-CARD-PROOF-099
#[test]
fn the_fifth_draw_picks_the_partition() {
    let table: [&[u64]; 4] = [&[3], &[2, 1], &[1, 2], &[1, 1, 1]];
    for d4 in 0..12u64 {
        let mut d = first_four(0, 0, 0, 0);
        d[4] = d4;
        assert_eq!(plan_from_draws(&d, 3, 0, &timeline()).0.topology.partition, table[(d4 % 4) as usize], "d4 = {d4}");
    }
}

// @spec NC-GYM-CARD-PROOF-1253, NC-GYM-CARD-PROOF-099
#[test]
fn from_version_5_on_the_fifth_draw_picks_among_the_eight_partitions_of_four_operators() {
    let table: [&[u64]; 8] = [&[4], &[3, 1], &[2, 2], &[1, 3], &[2, 1, 1], &[1, 2, 1], &[1, 1, 2], &[1, 1, 1, 1]];
    for d4 in (0..24u64).chain([u64::MAX]) {
        let mut d = first_four(0, 0, 0, 0);
        d[4] = d4;
        let of = |rules_version| plan_from_draws(&d, 3, 0, &Timeline { rules_version, ..timeline() }).0;
        assert_eq!(of(5).topology.partition, table[(d4 % 8) as usize], "d4 = {d4}");
        for lower in 2..=4 {
            assert_eq!(of(lower), of(1), "version {lower}, d4 = {d4}");
        }
        // Nothing else of the plan depends on the version.
        assert_eq!(Plan { topology: of(1).topology, ..of(5) }, of(1), "d4 = {d4}");
    }
}

// @spec NC-GYM-CARD-PROOF-100
#[test]
fn the_sixth_and_seventh_draws_pick_the_batch_size_and_the_ring_capacity() {
    for n in 0..35u64 {
        let mut d = first_four(0, 0, 0, 0);
        d[5] = n;
        d[6] = n;
        let topology = plan_from_draws(&d, 3, 0, &timeline()).0.topology;
        assert_eq!(topology.batch, [1, 2, 3, 7, 64, 333, 4096][(n % 7) as usize], "d5 = {n}");
        assert_eq!(topology.ring, [1, 2, 4, 16, 1024][(n % 5) as usize], "d6 = {n}");
    }
}

// @spec NC-GYM-CARD-PROOF-445
#[test]
fn an_odd_eighth_draw_turns_ownership_verification_on() {
    for (d7, on) in [(0, false), (1, true), (2, false), (u64::MAX, true)] {
        let mut d = first_four(0, 0, 0, 0);
        d[7] = d7;
        assert_eq!(plan_from_draws(&d, 3, 0, &timeline()).0.topology.verify, on, "d7 = {d7}");
    }
}

// @spec NC-GYM-CARD-PROOF-101
#[test]
fn a_life_has_tails_below_512_bytes_that_are_one_stream_split_between_egress_and_dlq() {
    let mut d = first_four(0, 0, 0, 0);
    (d[8], d[9], d[10]) = (1000, 511, 0xABCD);
    assert_eq!(plan_from_draws(&d, 3, 0, &timeline()).0.tail, Tail { egress: 488, dlq: 511, fill_seed: 0xABCD }, "the first life has tails too");
    (d[8], d[9]) = (512, u64::MAX);
    assert_eq!(plan_from_draws(&d, 3, 2, &timeline()).0.tail, Tail { egress: 0, dlq: 511, fill_seed: 0xABCD });

    // The first four draws of SplitMix64 from state 0, little-endian: 0xe220a8397b1dcdaf, 0x6e789e6aa1b965f4, ...
    let stream = [
        0xaf, 0xcd, 0x1d, 0x7b, 0x39, 0xa8, 0x20, 0xe2, 0xf4, 0x65, 0xb9, 0xa1, 0x6a, 0x9e, 0x78, 0x6e, 0x4f, 0x45, 0x09, 0x80, 0x18, 0x5d, 0xc4, 0x06, 0xec, 0x81, 0x4c,
        0x72, 0xa8, 0xb8, 0x8b, 0xf8,
    ];
    for egress in 0..=16 {
        for dlq in 0..=16 {
            let (e, q) = tail_bytes(&Tail { egress: egress as u64, dlq: dlq as u64, fill_seed: 0 });
            assert_eq!(e, stream[..egress], "{egress}, {dlq}");
            assert_eq!(q, stream[egress..egress + dlq], "{egress}, {dlq}");
        }
    }

    // The longest tails, from another seed: bytes 480 to 487 of the stream end egress, 488 to 495 begin the DLQ tail and 991 to 998 end it.
    let (e, q) = tail_bytes(&Tail { egress: 488, dlq: 511, fill_seed: 0xABCD });
    assert_eq!((e.len(), q.len()), (488, 511));
    assert_eq!(e[..8], [0x6c, 0x3c, 0xa0, 0x6d, 0xb4, 0x74, 0x40, 0x7f]);
    assert_eq!(e[480..], [0x10, 0x16, 0x32, 0xef, 0x16, 0x45, 0xd8, 0x67]);
    assert_eq!(q[..8], [0xe8, 0x75, 0xc5, 0xc1, 0xba, 0x6f, 0x6d, 0x3b]);
    assert_eq!(q[503..], [0x9e, 0xd3, 0x4c, 0x17, 0x10, 0xc3, 0x28, 0x64]);
}

// @spec NC-GYM-CARD-PROOF-446
#[test]
fn the_finishing_life_of_a_seeded_run_takes_topology_and_tails_from_its_own_draws() {
    let d = [0, 1, 2, 3, 6, 11, 8, 13, 700, 514, 0x0123_4567_89AB_CDEF];
    for survivor in [0, 3, 5] {
        let (p, _) = plan_from_draws(&d, 0, survivor, &timeline());
        assert_eq!(p.to_string(), "finish@1,2/b64/r16/v1+188,2,0x0123456789abcdef", "survivor {survivor}");
    }
    assert_eq!(plan(1, 3, 3, 5, &timeline()).0.kill, None);
}

// ---------------------------------------------------------------- the cut

// @spec NC-GYM-CARD-PROOF-096
#[test]
fn a_drawn_cut_leaves_a_write_whole_when_even_and_tears_it_below_its_length_when_odd() {
    for d3 in [0, 2, 8192, u64::MAX - 1] {
        assert_eq!(drawn_cut(d3, "write_at", 4096), None, "d3 = {d3}");
    }
    // (d3 >> 1) mod length
    for (d3, length, bytes) in [(1, 4096, 0), (3, 4096, 1), (8191, 4096, 4095), (8193, 4096, 0), (115, 65536, 57), (u64::MAX, 1000, 807)] {
        assert_eq!(drawn_cut(d3, "write_at", length), Some(bytes), "d3 = {d3}, length {length}");
    }
}

// @spec NC-GYM-CARD-PROOF-097
#[test]
fn a_drawn_cut_of_a_header_write_falls_within_or_just_after_its_128_bytes() {
    for d3 in [0, 2, 258, u64::MAX - 1] {
        assert_eq!(drawn_cut(d3, "header", PAGE), None, "d3 = {d3}");
    }
    // (d3 >> 1) mod 129; 2^63 - 1 leaves 127 when divided by 129
    for (d3, bytes) in [(1, 0), (3, 1), (255, 127), (257, 128), (259, 0), (u64::MAX, 127)] {
        assert_eq!(drawn_cut(d3, "header", PAGE), Some(bytes), "d3 = {d3}");
    }
}

// ---------------------------------------------------------------- the predicted survivor

fn evidence(phase: Phase, epoch_id: u64, ordinal: u64, call: &str) -> Evidence {
    Evidence { phase, epoch_id, ordinal, call: call.into(), file: "sp.a".into(), write: None, calls: None }
}

/// Evidence of a `commit` kill at a write, `written` of `length` bytes.
fn write(epoch_id: u64, ordinal: u64, call: &str, length: u64, written: u64) -> Evidence {
    let offset = if call == "header" { 0 } else { PAGE };
    Evidence { write: Some((offset, length, written)), ..evidence(Phase::Commit, epoch_id, ordinal, call) }
}

fn is_write(call: &str) -> bool {
    call == "write_at" || call == "header"
}

/// Every cut within the 128 meaningful bytes of a header write, and cuts in the zeros after them.
fn header_cuts() -> impl Iterator<Item = u64> {
    (0..=128).chain([129, PAGE / 2, PAGE - 1])
}

/// The calls of a commit that writes every page, from the table of §5.3, and the ordinal of the installing one.
fn commit_calls(kind: CommitKind) -> (&'static [&'static str], usize) {
    match kind {
        CommitKind::Creation | CommitKind::Replacement => (&["sync", "sync", "exists", "open", "set_len", "write_at", "write_at", "header", "sync_data", "rename", "sync_dir"], 9),
        CommitKind::Cached => (&["sync", "sync", "exists", "open", "write_at", "write_at", "start_writeback", "write_at", "sync_data", "header", CLOSING_SYNC], 9),
    }
}

/// Target and survivor before the life, positions, for commits of each kind.
const COMMITS: [(CommitKind, u64, u64); 9] = [
    (CommitKind::Creation, 1, 0),
    (CommitKind::Creation, 2, 0),
    (CommitKind::Creation, 2, 1),
    (CommitKind::Replacement, 3, 2),
    (CommitKind::Replacement, 4, 3),
    (CommitKind::Replacement, 5, 4),
    (CommitKind::Cached, 3, 0),
    (CommitKind::Cached, 4, 2),
    (CommitKind::Cached, 5, 1),
];

fn id(g: u64) -> u64 {
    [0, 10, 20, 30, 50, 70][g as usize]
}

fn after_commit(g: u64, before: u64, e: &Evidence) -> u64 {
    let k = kill(KillClass::Commit, id(g), e.ordinal, Cut::Whole);
    predicted_survivor(&k, e, before, &timeline()).unwrap_or_else(|err| panic!("{e:?}: {err}"))
}

// @spec NC-GYM-CARD-PROOF-439, NC-GYM-CARD-PROOF-440
#[test]
fn a_commit_kill_leaves_the_new_epoch_from_the_installing_call_on_and_the_one_before_it_earlier() {
    for (kind, g, before) in COMMITS {
        assert_eq!(commit_kind(before, g), kind, "epoch {g} from {before}");
        let (calls, installing) = commit_calls(kind);
        for (n, call) in calls.iter().enumerate() {
            let e = if is_write(call) { write(id(g), n as u64, call, PAGE, PAGE) } else { evidence(Phase::Commit, id(g), n as u64, call) };
            let expected = if n >= installing { g } else { g - 1 };
            assert_eq!(after_commit(g, before, &e), expected, "{kind:?} of epoch {g} from {before}, call {n} {call}");
        }
        let past = Evidence { calls: Some(calls.len() as u64), ..evidence(Phase::After, id(g), 15, "pull") };
        assert_eq!(after_commit(g, before, &past), g, "{kind:?} of epoch {g} from {before}, after");
    }
}

// @spec NC-GYM-CARD-PROOF-444
#[test]
fn the_survivor_of_a_commit_kill_follows_the_name_of_the_call_and_not_its_number() {
    assert_eq!(CLOSING_SYNC, "sync_header");
    // Scattered dirty pages make more writes, so the header of a cached commit can be call 40 or call 6.
    for n in [6, 9, 15, 40] {
        assert_eq!(after_commit(5, 1, &write(70, n, "header", PAGE, PAGE)), 5, "header at {n}");
        assert_eq!(after_commit(5, 1, &write(70, n, "write_at", PAGE, PAGE)), 4, "write_at at {n}");
        assert_eq!(after_commit(5, 1, &evidence(Phase::Commit, 70, n, "sync_data")), 4, "sync_data at {n}");
        assert_eq!(after_commit(5, 1, &evidence(Phase::Commit, 70, n, CLOSING_SYNC)), 5, "closing sync at {n}");
    }
}

// @spec NC-GYM-CARD-PROOF-444
#[test]
fn evidence_that_names_no_call_of_the_planned_commit_is_an_error() {
    let cases = [
        (1, 0, evidence(Phase::Commit, 10, 6, "start_writeback")), // a creation commit starts no writeback
        (4, 3, evidence(Phase::Commit, 50, 6, "start_writeback")), // nor does a replacement,
        (4, 3, evidence(Phase::Commit, 50, 10, CLOSING_SYNC)),     // which ends with a sync of the directory
        (4, 2, evidence(Phase::Commit, 50, 9, "rename")),          // a commit in place renames nothing
        (4, 2, evidence(Phase::Commit, 50, 4, "set_len")),         // one from the cache cuts nothing
        (4, 2, evidence(Phase::Commit, 50, 4, "pull")),
        (4, 2, evidence(Phase::Commit, 50, 4, "")),
        (4, 2, evidence(Phase::Source, 50, 4, "pull")),
    ];
    for (g, before, e) in cases {
        let k = kill(KillClass::Commit, id(g), e.ordinal, Cut::Whole);
        assert!(predicted_survivor(&k, &e, before, &timeline()).is_err(), "{e:?}");
    }
}

// @spec NC-GYM-CARD-PROOF-438
#[test]
fn a_torn_write_of_a_creation_or_a_replacement_leaves_the_epoch_before_even_with_all_128_header_bytes() {
    for (g, before) in [(1, 0), (2, 0), (2, 1), (3, 2), (4, 3), (5, 4)] {
        for cut in header_cuts() {
            assert_eq!(after_commit(g, before, &write(id(g), 7, "header", PAGE, cut)), g - 1, "epoch {g}, header cut at {cut}");
        }
        for cut in [0, 1, PAGE / 2, PAGE - 1] {
            assert_eq!(after_commit(g, before, &write(id(g), 5, "write_at", PAGE, cut)), g - 1, "epoch {g}, write cut at {cut}");
        }
    }
}

// @spec NC-GYM-CARD-PROOF-440
#[test]
fn a_torn_slot_or_trailer_write_in_place_leaves_the_epoch_before() {
    for (g, before) in [(3, 0), (4, 2), (5, 2), (5, 1)] {
        for cut in [0, 1, 128, PAGE - 1] {
            assert_eq!(after_commit(g, before, &write(id(g), 6, "write_at", PAGE, cut)), g - 1, "epoch {g} from {before}, cut at {cut}");
        }
    }
}

// @spec NC-GYM-CARD-PROOF-098
#[test]
fn a_torn_header_from_the_cache_installs_the_epoch_when_the_old_header_two_epochs_back_ends_alike() {
    // Epoch 4 over the header of epoch 2: bytes 126 and 127 are the same in both, byte 125 is not.
    for cut in header_cuts() {
        let expected = if cut >= 126 { 4 } else { 3 };
        assert_eq!(after_commit(4, 2, &write(50, 9, "header", PAGE, cut)), expected, "epoch 4, cut at {cut}");
    }
    // Epoch 5 over the header of epoch 3, whose last byte differs.
    for cut in header_cuts() {
        let expected = if cut >= 128 { 5 } else { 4 };
        assert_eq!(after_commit(5, 1, &write(70, 9, "header", PAGE, cut)), expected, "epoch 5, cut at {cut}");
    }
}

// @spec NC-GYM-CARD-PROOF-441
#[test]
fn a_restore_kill_leaves_the_epoch_being_restored() {
    for before in 0..=5 {
        // Until its restore ends, a life has restored nothing and its evidence says epoch 0.
        for (phase, epoch_id, ordinal, call) in
            [(Phase::Restore, 0, 0, "remove"), (Phase::Restore, 0, 16, "restore_sidecar"), (Phase::After, id(before), 19, "pull")]
        {
            let k = kill(KillClass::Restore, id(before), ordinal, Cut::Whole);
            assert_eq!(predicted_survivor(&k, &evidence(phase, epoch_id, ordinal, call), before, &timeline()), Ok(before), "{call} after {before}");
        }
    }
}

// @spec NC-GYM-CARD-PROOF-442
#[test]
fn a_kill_among_the_records_of_an_interval_leaves_the_epoch_before_it() {
    let cases = [
        (kill(KillClass::Source, 10, 9, Cut::Whole), Phase::Source, "pull", 0, 0),
        (kill(KillClass::Source, 70, 59, Cut::Whole), Phase::Source, "pull", 1, 4), // the last CHECKPOINT itself
        (kill(KillClass::Egress, 50, 6, Cut::Bytes(44)), Phase::Egress, "push", 1, 3),
        (kill(KillClass::Dlq, 20, 0, Cut::Bytes(0)), Phase::Dlq, "push", 0, 1),
        (kill(KillClass::Tick, 50, 30, Cut::Whole), Phase::Tick, "on_tick", 2, 3),
    ];
    for (k, phase, call, before, survivor) in cases {
        let KillIndex::At(ordinal) = k.index else { unreachable!() };
        assert_eq!(predicted_survivor(&k, &evidence(phase, id(survivor), ordinal, call), before, &timeline()), Ok(survivor), "{k:?}");
    }
}

// @spec NC-GYM-CARD-PROOF-443
#[test]
fn a_source_kill_at_the_end_of_stream_record_leaves_the_last_epoch() {
    for before in [3, 5] {
        let k = kill(KillClass::Source, 70, 60, Cut::Whole);
        assert_eq!(predicted_survivor(&k, &evidence(Phase::Source, 70, 60, "pull"), before, &timeline()), Ok(5));
    }
}

// ---------------------------------------------------------------- the grammar

// @spec NC-GYM-CARD-PROOF-119
#[test]
fn every_form_of_the_grammar_is_read_and_printed_back_unchanged() {
    let kills = [
        "finish",
        "commit:17:9:57",
        "commit:17:9:~57",
        "commit:17:9:-",
        "commit:3:after:-",
        "commit:1:0:~18446744073709551615",
        "restore:0:0:-",
        "restore:16:after:-",
        "source:17:81240:-",
        "egress:4:120:0",
        "dlq:4:7:127",
        "tick:18446744073709551615:18446744073709551615:-",
    ];
    let topologies = ["3/b4096/r1024/v0", "2,1/b7/r2/v1", "1,2/b1/r1/v0", "1,1,1/b333/r16/v1", "1,1,1/b1048576/r1048576/v0"];
    let tails = ["0,0,0x0000000000000000", "311,45,0x9f3c61d2a7b80e14", "1048576,1048576,0xffffffffffffffff"];
    for k in kills {
        for topology in topologies {
            for tail in tails {
                let text = format!("{k}@{topology}+{tail}");
                assert_eq!(parsed(&text).to_string(), text);
            }
        }
    }
}

// @spec NC-GYM-CARD-PROOF-119
#[test]
fn a_plan_is_read_into_the_values_it_names() {
    assert_eq!(
        parsed("commit:17:9:~57@2,1/b7/r2/v1+311,45,0x9f3c61d2a7b80e14"),
        Plan {
            kill: Some(kill(KillClass::Commit, 17, 9, Cut::Drawn(57))),
            topology: PlanTopology { partition: vec![2, 1], batch: 7, ring: 2, verify: true },
            tail: Tail { egress: 311, dlq: 45, fill_seed: 0x9f3c_61d2_a7b8_0e14 },
        }
    );
    assert_eq!(parsed("finish@3/b4096/r1024/v0+0,0,0x0000000000000000"), Plan { kill: None, topology: default_topology(), tail: Tail::default() });
    let after = parsed("restore:16:after:-@3/b1/r1/v0+0,0,0x0000000000000000").kill.unwrap();
    assert_eq!(after, Kill { class: KillClass::Restore, epoch_id: 16, index: KillIndex::After, cut: Cut::Whole });
    for (name, class) in ["commit", "restore", "source", "egress", "dlq", "tick"].into_iter().zip(CLASSES) {
        let (text, cut) = match class {
            KillClass::Commit | KillClass::Egress | KillClass::Dlq => ("3", Cut::Bytes(3)),
            KillClass::Restore | KillClass::Source | KillClass::Tick => ("-", Cut::Whole),
        };
        assert_eq!(parsed(&format!("{name}:1:2:{text}@3/b1/r1/v0+0,0,0x0000000000000000")).kill, Some(kill(class, 1, 2, cut)));
    }
    let t = PlanTopology { partition: vec![1, 2], batch: 64, ring: 4, verify: true }.to_topology();
    assert_eq!((t.partition, t.batch_size, t.ring_capacity, t.verify_ownership), (Some(vec![1, 2]), Some(64), Some(4), true));
}

// @spec NC-GYM-CARD-PROOF-119, NC-GYM-CARD-PROOF-547, NC-GYM-CARD-PROOF-710, NC-GYM-CARD-PROOF-711
#[test]
fn a_text_outside_the_grammar_or_a_field_that_does_not_fit_its_class_is_a_usage_error() {
    let rest = "@3/b1/r1/v0+0,0,0x0000000000000000";
    let kills = [
        "",
        "Finish",
        "finish:",
        "finish:1:2:-",
        "commit",
        "commit:1:2",
        "commit:1:2:-:",
        "commit:1:2:3:4",
        "Commit:1:2:-",
        "pull:1:2:-",
        ":1:2:-",
        "commit::2:-",
        "commit:1::-",
        "commit:1:2:",
        "commit:01:2:-",
        "commit:1:02:-",
        "commit:1:2:00",
        "commit:1:2:~",
        "commit:1:2:~07",
        "commit:1:2:~-",
        "commit:+1:2:-",
        "commit:-1:2:-",
        "commit:1:2:+3",
        "commit:after:2:-",
        "commit:1:After:-",
        "commit:1:2:after",
        "commit:18446744073709551616:2:-",
        "commit:1:18446744073709551616:-",
        "commit:1:2:~18446744073709551616",
        "commit:0x1:2:-",
        "commit:1:2:--",
        "commit:1:\u{0663}:-",
        "source:1:after:-",
        "egress:1:after:0",
        "dlq:1:after:0",
        "tick:1:after:-",
        "restore:1:2:~3",
        "source:1:2:~3",
        "egress:1:2:~3",
        "dlq:1:2:~3",
        "tick:1:2:~3",
        // Fields that do not fit the row of their class.
        "restore:1:2:3",
        "source:1:2:3",
        "tick:1:2:3",
        "egress:1:2:-",
        "dlq:1:2:-",
        "egress:1:2:128",
        "dlq:1:2:500",
        "commit:1:after:5",
        "commit:1:after:~5",
        "restore:1:after:5",
        "commit:1:2:18446744073709551616",
        " finish",
        "finish ",
        "commit:1: 2:-",
    ];
    for k in kills {
        let text = format!("{k}{rest}");
        assert_eq!(Plan::parse(&text).map_err(|e| e.exit), Err(64), "{text:?}");
    }
    let tails = [
        // Topologies the engine refuses and tail lengths past the limit.
        "@1,2,3,4/b1/r1/v0+0,0,0x0000000000000000",
        "@2/b1/r1/v0+0,0,0x0000000000000000",
        "@0,3/b1/r1/v0+0,0,0x0000000000000000",
        "@18446744073709551615,4/b1/r1/v0+0,0,0x0000000000000000",
        "@3/b0/r1/v0+0,0,0x0000000000000000",
        "@3/b1048577/r1/v0+0,0,0x0000000000000000",
        "@3/b18446744073709551615/r1/v0+0,0,0x0000000000000000",
        "@3/b1/r0/v0+0,0,0x0000000000000000",
        "@3/b1/r3/v0+0,0,0x0000000000000000",
        "@3/b1/r2097152/v0+0,0,0x0000000000000000",
        "@3/b1/r9223372036854775808/v0+0,0,0x0000000000000000",
        "@3/b1/r1/v0+1048577,0,0x0000000000000000",
        "@3/b1/r1/v0+0,1048577,0x0000000000000000",
        "@3/b1/r1/v0+18446744073709551615,0,0x0000000000000000",
        "@3/b1/r1/v0+0,18446744073709551615,0x0000000000000000",
        "",
        "@",
        "@3/b1/r1/v0",
        "@3/b1/r1/v0+",
        "@3/b1/r1/v0+0,0",
        "@3/b1/r1/v0+0,0,",
        "@3/b1/r1/v0+0,0,0",
        "@3/b1/r1/v0+0,0,0x0",
        "@3/b1/r1/v0+0,0,0x00000000000000000",
        "@3/b1/r1/v0+0,0,0X0000000000000000",
        "@3/b1/r1/v0+0,0,0x000000000000000A",
        "@3/b1/r1/v0+0,0,0x+00000000000000f",
        "@3/b1/r1/v0+0,0,0000000000000000",
        "@3/b1/r1/v0+0,0,0x0000000000000000,1",
        "@3/b1/r1/v0+0,0,0x0000000000000000 ",
        "@3/b1/r1/v0+0,0,0x0000000000000000\n",
        "@3/b1/r1/v0+00,0,0x0000000000000000",
        "@3/b1/r1/v0+0,,0x0000000000000000",
        "@3/b1/r1/v0+0,0x0000000000000000",
        "@/b1/r1/v0+0,0,0x0000000000000000",
        "@3,/b1/r1/v0+0,0,0x0000000000000000",
        "@,3/b1/r1/v0+0,0,0x0000000000000000",
        "@2, 1/b1/r1/v0+0,0,0x0000000000000000",
        "@03/b1/r1/v0+0,0,0x0000000000000000",
        "@3/b/r1/v0+0,0,0x0000000000000000",
        "@3/b01/r1/v0+0,0,0x0000000000000000",
        "@3/1/r1/v0+0,0,0x0000000000000000",
        "@3/r1/b1/v0+0,0,0x0000000000000000",
        "@3/b1/v0+0,0,0x0000000000000000",
        "@3/b1/r1+0,0,0x0000000000000000",
        "@3/b1/r1/v+0,0,0x0000000000000000",
        "@3/b1/r1/v2+0,0,0x0000000000000000",
        "@3/b1/r1/v01+0,0,0x0000000000000000",
        "@3/b1/r1/v0/+0,0,0x0000000000000000",
        "@18446744073709551616/b1/r1/v0+0,0,0x0000000000000000",
        "@3/b18446744073709551616/r1/v0+0,0,0x0000000000000000",
        "@3/b1/r18446744073709551616/v0+0,0,0x0000000000000000",
        "@3/b1/r1/v0+18446744073709551616,0,0x0000000000000000",
        "@3/b1/r1/v0+0,18446744073709551616,0x0000000000000000",
        "@3/b1/r1/v0@3/b1/r1/v0+0,0,0x0000000000000000",
        "@3/b1/r1/v0+0,0,0x0000000000000000+0,0,0x0000000000000000",
    ];
    for tail in tails {
        for k in ["finish", "commit:1:2:-"] {
            let text = format!("{k}{tail}");
            assert_eq!(Plan::parse(&text).map_err(|e| e.exit), Err(64), "{text:?}");
        }
    }
    assert_eq!(Plan::parse("").map_err(|e| e.exit), Err(64));
}

// @spec NC-GYM-CARD-PROOF-124
#[test]
fn explicit_plans_that_do_not_end_in_finish_get_a_finishing_life_with_defaults_and_no_tail() {
    let a = parsed("source:1:0:-@2,1/b7/r2/v1+311,45,0x9f3c61d2a7b80e14");
    let end = parsed("finish@1,2/b64/r4/v0+0,77,0x03d1b2c4e5f60718");
    let added = parsed("finish@3/b4096/r1024/v0+0,0,0x0000000000000000");
    assert_eq!(with_finish(vec![a.clone()], 1), vec![a.clone(), added.clone()]);
    assert_eq!(with_finish(vec![a.clone(), a.clone()], 1), vec![a.clone(), a.clone(), added.clone()]);
    assert_eq!(with_finish(Vec::new(), 1), vec![added]);
    assert_eq!(with_finish(vec![a.clone(), end.clone()], 1), vec![a, end], "a given finish stays as it is");
    let of_four = parsed("finish@4/b4096/r1024/v0+0,0,0x0000000000000000");
    for (rules_version, stages) in [(4, 3), (5, 4)] {
        assert_eq!(with_finish(Vec::new(), rules_version)[0].topology.partition, [stages], "version {rules_version}");
    }
    assert_eq!(with_finish(Vec::new(), 5), vec![of_four], "all four operators of version 5 in one stage");
}

// ---------------------------------------------------------------- the kill list

fn life(plan: &str, drawn: Option<KillClass>, commit_kind: Option<CommitKind>, evidence: Option<Evidence>, survivor: u64) -> LifeRecord {
    LifeRecord { plan: parsed(plan), drawn, commit_kind, evidence, survivor, resumed_at: 0 }
}

// @spec NC-GYM-CARD-PROOF-118, NC-GYM-CARD-PROOF-120, NC-GYM-CARD-PROOF-121, NC-GYM-CARD-PROOF-453, NC-GYM-CARD-PROOF-548
#[test]
fn the_kill_list_has_a_line_per_life_with_the_class_drawn_the_commit_kind_the_call_and_the_survivor() {
    use KillClass::*;
    let lives = [
        life("restore:0:4:-@3/b1/r1/v0+1,2,0x00000000000000ff", Some(Restore), None, Some(evidence(Phase::Restore, 0, 4, "seek")), 0),
        life("commit:1:after:-@3/b1/r1/v0+0,0,0x0000000000000000", Some(Commit), Some(CommitKind::Creation), Some(evidence(Phase::After, 1, 14, "pull")), 1),
        life("commit:4:0:-@3/b1/r1/v0+0,0,0x0000000000000000", Some(Commit), Some(CommitKind::Cached), Some(evidence(Phase::Commit, 4, 0, "sync")), 3),
        life("commit:17:6:57@2,1/b7/r2/v1+311,45,0x9f3c61d2a7b80e14", Some(Commit), Some(CommitKind::Replacement), Some(write(17, 6, "write_at", PAGE, 57)), 16),
        life("source:17:81240:-@3/b4096/r16/v0+12,500,0x51f00c9b7d2e6a83", Some(Dlq), None, Some(evidence(Phase::Source, 16, 81240, "pull")), 16),
        life("restore:16:after:-@3/b1/r1/v0+0,0,0x0000000000000000", Some(Restore), None, Some(evidence(Phase::After, 16, 19, "pull")), 16),
        life("egress:17:40:0@3/b1/r1/v0+0,0,0x0000000000000000", Some(Egress), None, Some(evidence(Phase::Egress, 16, 40, "push")), 16),
        life("tick:17:81300:-@3/b1/r1/v0+0,0,0x0000000000000000", Some(Tick), None, Some(evidence(Phase::Tick, 16, 81300, "on_tick")), 16),
        life("finish@1,2/b64/r4/v0+0,77,0x03d1b2c4e5f60718", Some(Commit), None, None, 20),
    ];
    assert_eq!(
        kill_list(&lives),
        "\
--kill-at restore:0:4:-@3/b1/r1/v0+1,2,0x00000000000000ff  # life 0: drew restore, seek, survivor 0
--kill-at commit:1:after:-@3/b1/r1/v0+0,0,0x0000000000000000  # life 1: drew commit, creation, survivor 1
--kill-at commit:4:0:-@3/b1/r1/v0+0,0,0x0000000000000000  # life 2: drew commit, cached, sync, survivor 3
--kill-at commit:17:6:57@2,1/b7/r2/v1+311,45,0x9f3c61d2a7b80e14  # life 3: drew commit, replacement, write_at, survivor 16
--kill-at source:17:81240:-@3/b4096/r16/v0+12,500,0x51f00c9b7d2e6a83  # life 4: drew dlq, survivor 16
--kill-at restore:16:after:-@3/b1/r1/v0+0,0,0x0000000000000000  # life 5: drew restore, survivor 16
--kill-at egress:17:40:0@3/b1/r1/v0+0,0,0x0000000000000000  # life 6: drew egress, survivor 16
--kill-at tick:17:81300:-@3/b1/r1/v0+0,0,0x0000000000000000  # life 7: drew tick, survivor 16
--kill-at finish@1,2/b64/r4/v0+0,77,0x03d1b2c4e5f60718  # life 8: finish
"
    );
}

// @spec NC-GYM-CARD-PROOF-120, NC-GYM-CARD-PROOF-121, NC-GYM-CARD-PROOF-548
#[test]
fn a_line_of_an_explicit_plan_says_given_in_place_of_the_class_drawn() {
    let lives = [
        life("commit:3:9:-@3/b1/r1/v0+0,0,0x0000000000000000", None, Some(CommitKind::Replacement), Some(evidence(Phase::Commit, 3, 9, "rename")), 3),
        life("source:4:9:-@3/b1/r1/v0+0,0,0x0000000000000000", None, None, Some(evidence(Phase::Source, 3, 9, "pull")), 3),
        life("finish@3/b4096/r1024/v0+0,0,0x0000000000000000", None, None, None, 9),
    ];
    assert_eq!(
        kill_list(&lives),
        "\
--kill-at commit:3:9:-@3/b1/r1/v0+0,0,0x0000000000000000  # life 0: given, replacement, rename, survivor 3
--kill-at source:4:9:-@3/b1/r1/v0+0,0,0x0000000000000000  # life 1: given, survivor 3
--kill-at finish@3/b4096/r1024/v0+0,0,0x0000000000000000  # life 2: finish
"
    );
}

// @spec NC-GYM-CARD-PROOF-483
#[test]
fn the_kill_list_shows_a_drawn_cut_as_the_bytes_written_or_a_dash() {
    let rest = "@3/b1/r1/v0+5,6,0x0000000000000007";
    let cases = [
        ("commit:50:6:~115", write(50, 6, "write_at", 65536, 57), "commit:50:6:57"),
        ("commit:50:6:~1", write(50, 6, "write_at", 65536, 0), "commit:50:6:0"),
        ("commit:50:6:~114", write(50, 6, "write_at", 65536, 65536), "commit:50:6:-"),
        ("commit:50:9:~257", write(50, 9, "header", PAGE, 128), "commit:50:9:128"),
        ("commit:50:9:~256", write(50, 9, "header", PAGE, PAGE), "commit:50:9:-"),
        ("commit:50:2:~115", evidence(Phase::Commit, 50, 2, "exists"), "commit:50:2:-"),
        ("egress:50:6:44", Evidence { write: Some((768, 128, 44)), ..evidence(Phase::Egress, 30, 6, "push") }, "egress:50:6:44"),
    ];
    for (planned, e, printed) in cases {
        assert_eq!(resolved(&parsed(&format!("{planned}{rest}")), Some(&e)).to_string(), format!("{printed}{rest}"));
    }
    let finish = parsed(&format!("finish{rest}"));
    assert_eq!(resolved(&finish, None), finish);
}

// @spec NC-GYM-CARD-PROOF-122
#[test]
fn the_kill_list_shows_an_index_past_the_last_call_as_after() {
    let rest = "@3/b1/r1/v0+5,6,0x0000000000000007";
    for (planned, epoch_id, calls, printed) in [
        ("commit:50:15:~115", 50, 11, "commit:50:after:-"),
        ("commit:50:11:-", 50, 11, "commit:50:after:-"),
        ("commit:50:15:57", 50, 11, "commit:50:after:-"),
        ("restore:20:19:-", 20, 17, "restore:20:after:-"),
        ("restore:20:after:-", 20, 17, "restore:20:after:-"),
    ] {
        let e = Evidence { calls: Some(calls), ..evidence(Phase::After, epoch_id, calls, "pull") };
        assert_eq!(resolved(&parsed(&format!("{planned}{rest}")), Some(&e)).to_string(), format!("{printed}{rest}"));
    }
}

// ---------------------------------------------------------------- whole schedules, on a model of the lives

/// What a life that carries `plan` out would leave in its evidence file, by the tables of §5.3 with every page dirty.
fn model_evidence(k: &Kill, before: u64, t: &Timeline) -> Evidence {
    let g = 1 + t.epochs.iter().position(|e| e.epoch_id == k.epoch_id).unwrap_or(0) as u64;
    let id_of = |g: u64| {
        if g == 0 {
            0
        } else {
            t.epochs[g as usize - 1].epoch_id
        }
    };
    let phase = match k.class {
        KillClass::Commit => Phase::Commit,
        KillClass::Restore => Phase::Restore,
        KillClass::Source => Phase::Source,
        KillClass::Egress => Phase::Egress,
        KillClass::Dlq => Phase::Dlq,
        KillClass::Tick => Phase::Tick,
    };
    let calls: Vec<&str> = match k.class {
        KillClass::Commit => commit_calls(commit_kind(before, g)).0.to_vec(),
        KillClass::Restore => vec!["restore call"; [10, 15, 17][before.min(2) as usize]],
        _ => {
            let KillIndex::At(n) = k.index else { panic!("{k:?}") };
            let end_of_stream = k.class == KillClass::Source && n == t.records - 1;
            let write = if let Cut::Bytes(cut) = k.cut { Some((n * 128, 128, cut)) } else { None };
            return Evidence { write, ..evidence(phase, if end_of_stream { k.epoch_id } else { id_of(g - 1) }, n, "record call") };
        }
    };
    let n = match k.index {
        KillIndex::At(n) if n < calls.len() as u64 => n,
        _ => return Evidence { calls: Some(calls.len() as u64), ..evidence(Phase::After, k.epoch_id, calls.len() as u64, "pull") },
    };
    let call = calls[n as usize];
    if !is_write(call) {
        // Nothing has been restored in this life until its restore ends.
        return evidence(phase, if k.class == KillClass::Restore { 0 } else { k.epoch_id }, n, call);
    }
    let written = match k.cut {
        Cut::Whole => PAGE,
        Cut::Bytes(b) => b,
        Cut::Drawn(d3) => drawn_cut(d3, call, PAGE).unwrap_or(PAGE),
    };
    write(k.epoch_id, n, call, PAGE, written)
}

/// Runs a schedule on the model: `next(life, survivor)` gives each plan and the class drawn, until a `finish`.
fn model_run(t: &Timeline, mut next: impl FnMut(u64, u64) -> (Plan, Option<KillClass>)) -> Vec<LifeRecord> {
    let mut lives = Vec::new();
    let mut before = 0;
    loop {
        let (p, drawn) = next(lives.len() as u64, before);
        let Some(k) = p.kill else {
            lives.push(LifeRecord { plan: p, drawn, commit_kind: None, evidence: None, survivor: t.epochs.last().unwrap().epoch_id, resumed_at: 0 });
            return lives;
        };
        let e = model_evidence(&k, before, t);
        let g = 1 + t.epochs.iter().position(|e| e.epoch_id == k.epoch_id).unwrap_or(0) as u64;
        let kind = (k.class == KillClass::Commit).then(|| commit_kind(before, g));
        let after = predicted_survivor(&k, &e, before, t).unwrap_or_else(|err| panic!("{k:?}: {err}"));
        assert!(after >= before, "{k:?} lost epoch {before}");
        lives.push(LifeRecord {
            plan: resolved(&p, Some(&e)),
            drawn,
            commit_kind: kind,
            evidence: Some(e),
            survivor: if after == 0 { 0 } else { t.epochs[after as usize - 1].epoch_id },
            resumed_at: 0,
        });
        before = after;
    }
}

fn seeded_model_run(seed: u64, kills: u32, t: &Timeline) -> Vec<LifeRecord> {
    model_run(t, |j, s| {
        let (p, class) = plan(seed, kills, j, s, t);
        (p, Some(class))
    })
}

// @spec NC-GYM-CARD-PROOF-126, NC-GYM-CARD-PROOF-453
#[test]
fn a_schedule_derived_twice_gives_byte_identical_lists_of_one_line_per_life() {
    for t in [timeline(), uniform(9), uniform(60)] {
        for seed in 0..20 {
            let list = kill_list(&seeded_model_run(seed, 25, &t));
            assert_eq!(list, kill_list(&seeded_model_run(seed, 25, &t)), "seed {seed}");
            assert_eq!(list.lines().count(), 26, "seed {seed}");
            assert!(list.lines().last().unwrap().ends_with("  # life 25: finish"), "seed {seed}");
        }
    }
    let t = uniform(60);
    assert_ne!(kill_list(&seeded_model_run(1, 25, &t)), kill_list(&seeded_model_run(2, 25, &t)));
}

// @spec NC-GYM-CARD-PROOF-123
#[test]
fn the_plans_of_a_printed_list_given_back_land_at_the_same_instants_with_the_same_survivors() {
    for t in [timeline(), uniform(9), uniform(60)] {
        for seed in 0..20 {
            let first = seeded_model_run(seed, 25, &t);
            let plans: Vec<Plan> = kill_list(&first).lines().map(|l| parsed(l.strip_prefix("--kill-at ").unwrap().split("  # ").next().unwrap())).collect();
            let again = model_run(&t, |j, _| (plans[j as usize].clone(), None));
            assert_eq!(again.len(), first.len());
            for (a, b) in first.iter().zip(&again) {
                assert_eq!((&a.plan, &a.evidence, a.survivor), (&b.plan, &b.evidence, b.survivor), "seed {seed}");
            }
        }
    }
}

// @spec NC-GYM-CARD-PROOF-084, NC-GYM-CARD-PROOF-093
#[test]
fn every_seeded_plan_aims_at_something_that_is_there_and_every_class_occurs() {
    let mut seen = Vec::new();
    for t in [timeline(), uniform(9)] {
        for seed in 0..40 {
            let mut before = 0u64;
            for l in seeded_model_run(seed, 25, &t) {
                let Some(k) = l.plan.kill else { continue };
                let g = t.epochs.iter().position(|e| e.epoch_id == k.epoch_id).map_or(0, |i| i as u64 + 1);
                let offsets = |g: u64| {
                    if g == 0 {
                        (0, 0, 0)
                    } else {
                        (t.epochs[g as usize - 1].ingress, t.epochs[g as usize - 1].egress, t.epochs[g as usize - 1].dlq)
                    }
                };
                let at = if let KillIndex::At(n) = k.index { n } else { 0 };
                let (from, to) = (offsets(g.saturating_sub(1)), offsets(g));
                let there = match k.class {
                    KillClass::Commit => g > before,
                    KillClass::Restore => g == before,
                    KillClass::Source => (g > before && (from.0..to.0).contains(&at)) || (before == t.epochs.len() as u64 && at == t.records - 1),
                    KillClass::Egress => g > before && (from.1..to.1).contains(&at),
                    KillClass::Dlq => g > before && (from.2..to.2).contains(&at),
                    KillClass::Tick => g > before && (from.0..to.0).contains(&at) && t.ticks.contains(&at),
                };
                assert!(there, "seed {seed}: {k:?} after epoch {before}");
                if !seen.contains(&k.class) {
                    seen.push(k.class);
                }
                before = t.epochs.iter().position(|e| e.epoch_id == l.survivor).map_or(0, |i| i as u64 + 1);
            }
        }
    }
    seen.sort();
    assert_eq!(seen, CLASSES);
}

// ---------------------------------------------------------------- requests that are refused

// @spec NC-GYM-CARD-PROOF-712, NC-GYM-CARD-PROOF-713, NC-GYM-CARD-PROOF-714
#[test]
fn a_kill_run_has_at_most_10_000_kills_and_finish_only_as_its_last_plan() {
    let exit = |choice: KillChoice| check(&choice).map_err(|e| e.exit);
    for (kills, expected) in [(0, Err(64)), (1, Ok(())), (10_000, Ok(())), (10_001, Err(64)), (u32::MAX, Err(64))] {
        assert_eq!(exit(KillChoice::Seeded { seed: 1, kills }), expected, "{kills} kills");
    }
    let lists: [(Vec<&str>, Result<(), i32>); 8] = [
        (vec!["finish"], Ok(())),
        (vec!["source:1:0:-"; 10_000], Ok(())),
        ([vec!["source:1:0:-"; 10_000], vec!["finish"]].concat(), Ok(())),
        (vec!["source:1:0:-"; 10_001], Err(64)),
        (vec!["finish", "source:1:0:-"], Err(64)),
        (vec!["finish", "finish"], Err(64)),
        (vec!["source:1:0:-", "finish", "source:1:1:-", "finish"], Err(64)),
        (vec![], Err(64)),
    ];
    for (kills, expected) in lists {
        let (first, count) = (kills.first().copied(), kills.len());
        assert_eq!(exit(explicit(&kills)), expected, "{count} plans from {first:?}");
    }
}

// @spec NC-GYM-CARD-PROOF-119, NC-GYM-CARD-PROOF-547, NC-GYM-CARD-PROOF-710, NC-GYM-CARD-PROOF-711, NC-GYM-CARD-PROOF-713, NC-GYM-CARD-PROOF-714
#[test]
fn a_kill_run_that_cannot_be_asked_for_exits_64_and_leaves_nothing_behind() {
    let rest = "@3/b1/r1/v0+0,0,0x0000000000000000";
    let (finish, kill) = (format!("finish{rest}"), format!("source:1:0:-{rest}"));
    let mut requests: Vec<Vec<String>> = vec![
        vec!["--kill-seed".into(), "1".into(), "--kills".into(), "10001".into()],
        vec!["--kill-seed".into(), "1".into(), "--kills".into(), "4294967295".into()],
        vec!["--kill-at".into(), finish, "--kill-at".into(), kill.clone()],
        (0..10_001).flat_map(|_| ["--kill-at".to_owned(), kill.clone()]).collect(),
    ];
    let plans = [
        "restore:0:1:5@3/b1/r1/v0+0,0,0x0000000000000000",
        "source:1:0:5@3/b1/r1/v0+0,0,0x0000000000000000",
        "tick:1:0:5@3/b1/r1/v0+0,0,0x0000000000000000",
        "egress:1:0:-@3/b1/r1/v0+0,0,0x0000000000000000",
        "dlq:1:0:128@3/b1/r1/v0+0,0,0x0000000000000000",
        "commit:1:after:5@3/b1/r1/v0+0,0,0x0000000000000000",
        "finish@3/b1/r1/v0+18446744073709551615,0,0x0000000000000000",
        "finish@3/b1/r1/v0+0,18446744073709551615,0x0000000000000000",
        "finish@3/b1/r1/v0+1048577,0,0x0000000000000000",
        "finish@3/b18446744073709551615/r1/v0+0,0,0x0000000000000000",
        "finish@3/b1/r9223372036854775808/v0+0,0,0x0000000000000000",
        "finish@2/b1/r1/v0+0,0,0x0000000000000000",
    ];
    requests.extend(plans.map(|p| vec!["--kill-at".into(), p.into()]));
    let at = Path::new(env!("CARGO_TARGET_TMPDIR")).join("proof-schedule-refused");
    let _ = std::fs::remove_dir_all(&at);
    std::fs::create_dir_all(&at).unwrap();
    for request in requests {
        let shown = request.iter().take(4).cloned().collect::<Vec<_>>().join(" ");
        let mut command = Command::new(env!("CARGO_BIN_EXE_card-year"));
        command.current_dir(&at).args(["run", "--fixture", "short", "--dir", "d"]).args(request);
        // A command that carries such a request out would take hours.
        let out = run_limited(&mut command, Some(Duration::from_secs(60))).unwrap_or_else(|e| panic!("{shown}: {e}"));
        assert_eq!(out.status.code(), Some(64), "{shown}: {}", out.stderr);
        assert_eq!(std::fs::read_dir(&at).unwrap().count(), 0, "{shown}");
    }
}

// ---------------------------------------------------------------- with real lives

// @spec NC-GYM-CARD-PROOF-712
#[test]
fn finish_alone_runs_the_stream_in_one_life_without_a_kill() {
    let (run, dir) = real_run("finish-alone", explicit(&["finish"]));
    assert_eq!((run.end.exit_code(), run.planned, run.lives.len()), (0, 0, 1), "{:?}", run.end);
    assert_eq!(run.lives[0].plan.kill, None);
    assert_eq!(std::fs::read_to_string(dir.join("kills.txt")).unwrap(), "--kill-at finish@3/b4096/r1024/v0+0,0,0x0000000000000000  # life 0: finish\n");
}

/// A kill run over the fixture `short`, in a directory of its own.
fn real_run(name: &str, choice: KillChoice) -> (KillRun, PathBuf) {
    let dir = Path::new(env!("CARGO_TARGET_TMPDIR")).join(format!("proof-schedule-{name}"));
    let _ = std::fs::remove_dir_all(&dir);
    let (stream, runs) = (dir.join("stream"), dir.join("kill"));
    std::fs::create_dir_all(&stream).unwrap();
    fixtures::make(&fixtures::fixture("short").unwrap(), &stream).unwrap();
    let spec = KillRunSpec { stream, dir: runs.clone(), binary: env!("CARGO_BIN_EXE_card-year").into(), kill: choice, check_invariants: false, scale: Some(Scale::Fast) };
    (kill_run(&spec).unwrap(), runs)
}

fn explicit(kills: &[&str]) -> KillChoice {
    KillChoice::Plans(kills.iter().map(|k| parsed(&format!("{k}@3/b4096/r1024/v0+0,0,0x0000000000000000"))).collect())
}

// @spec NC-GYM-CARD-PROOF-089, NC-GYM-CARD-PROOF-455
#[test]
fn an_index_past_the_last_call_lands_on_the_next_call_of_any_seam() {
    let (run, _) = real_run("after", explicit(&["restore:0:99:-", "commit:1:99:-", "commit:2:after:-"]));
    assert_eq!(run.end.failed, Vec::<String>::new());
    let shown: Vec<_> = run.lives.iter().take(3).map(|l| (l.evidence.as_ref().unwrap().phase, l.plan.kill.unwrap().index, l.survivor)).collect();
    assert_eq!(shown, [(Phase::After, KillIndex::After, 0), (Phase::After, KillIndex::After, 1), (Phase::After, KillIndex::After, 2)]);
}

// @spec NC-GYM-CARD-PROOF-090, NC-GYM-CARD-PROOF-436, NC-GYM-CARD-PROOF-437
#[test]
fn a_source_kill_lands_in_a_pull_that_starts_at_its_position_inside_a_batch() {
    // One batch would hold all three positions, so each pull before the kill had to end early, and none was empty.
    let (run, _) = real_run("source", explicit(&["source:1:0:-", "source:1:1:-", "source:1:7:-"]));
    assert_eq!(run.end.failed, Vec::<String>::new());
    let at: Vec<_> = run.lives.iter().filter_map(|l| l.evidence.as_ref()).map(|e| (e.phase, e.ordinal)).collect();
    assert_eq!(at, [(Phase::Source, 0), (Phase::Source, 1), (Phase::Source, 7)]);
}

// @spec NC-GYM-CARD-PROOF-091, NC-GYM-CARD-PROOF-092, NC-GYM-CARD-PROOF-123, NC-GYM-CARD-PROOF-126, NC-GYM-CARD-PROOF-454
#[test]
fn a_seeded_run_lands_where_planned_prints_one_list_twice_and_replays_from_it() {
    let seeded = || KillChoice::Seeded { seed: 1, kills: 25 };
    let (first, dir) = real_run("seeded", seeded());
    assert_eq!(first.end.failed, Vec::<String>::new());
    for (j, l) in first.lives.iter().enumerate().filter(|(_, l)| l.evidence.is_some()) {
        let (k, e) = (l.plan.kill.unwrap(), l.evidence.as_ref().unwrap());
        if let KillIndex::At(n) = k.index {
            assert_eq!(e.ordinal, n, "{}", l.plan);
        }
        // The listed cut of a commit kill may come from the evidence, so the bytes are compared with the draw itself.
        let d3 = draws(1, j as u64)[3];
        match (k.class, e.phase, e.write) {
            (KillClass::Commit, Phase::Commit, Some((_, length, written))) => assert_eq!(written, drawn_cut(d3, &e.call, length).unwrap_or(length), "{}", l.plan),
            (KillClass::Egress | KillClass::Dlq, _, write) => assert_eq!(write.unwrap().2, d3 % 128, "{}", l.plan),
            _ => {}
        }
    }
    let list = kill_list(&first.lives);
    assert_eq!(std::fs::read_to_string(dir.join("kills.txt")).unwrap(), list);
    assert_eq!(kill_list(&real_run("seeded-again", seeded()).0.lives), list);

    let plans = first.lives.iter().map(|l| l.plan.clone()).collect();
    let (replayed, _) = real_run("replayed", KillChoice::Plans(plans));
    assert_eq!(replayed.end.failed, Vec::<String>::new());
    for (a, b) in first.lives.iter().zip(&replayed.lives) {
        assert_eq!((&a.plan, &a.evidence, a.survivor), (&b.plan, &b.evidence, b.survivor));
    }
}

// @spec NC-GYM-CARD-PROOF-125
#[test]
fn a_plan_that_cannot_land_ends_the_run_with_exit_1() {
    // Epoch 1 is committed when the second life starts.
    let (run, _) = real_run("cannot-land", explicit(&["commit:1:after:-", "commit:1:0:-"]));
    assert_eq!(run.end.exit_code(), 1);
    assert!(run.end.failed.iter().any(|f| f.contains("did not land")), "{:?}", run.end.failed);
}
