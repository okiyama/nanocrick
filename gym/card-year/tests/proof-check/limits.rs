// lane: proof-check
//! VL1 to VL5 and V13 around a request limit (`mid-year-rule-design.md` §7). The tables are the oracle's, over K2, Y1 and
//! streams written here; every value that is planted or required is typed in from `mid-year-rule-examples.md` and
//! `proof-design.md` §9.6 or worked out beside it.

use crate::{card, ends, kept, s, scratch};
use crate::streams_of_4::{k2, two_months, with_dead_letters, y1, Case};
use crate::version_3::{ns, Run, Time, F};
use nanocrick::abi::{NC_RECFLAG_CRC_PRESENT, status};
use nanocrick::WireRecord;
use nc_gym_card::proof::check::{check_image, stream_notes, CheckInput, CheckReport};
use nc_gym_card::proof::digest::sha256;
use nc_gym_card::proof::image::Image;
use nc_gym_card::wire::record::{limit_set, reseal};
use nc_gym_card::run::run_constants;
use nc_gym_card::wire::{Leg, RunConstants, RunParams};
use nc_gym_card::world::Manifest;
use std::path::{Path, PathBuf};

const REQUEST_LIMIT: F = F(40, 2);
const CYCLE_REQUESTS: F = F(42, 2);
const LIMIT_NEXT: F = F(44, 2);
const CLAIMED: [(&str, F); 3] = [("request_limit", REQUEST_LIMIT), ("cycle_requests", CYCLE_REQUESTS), ("limit_next", LIMIT_NEXT)];
const STATUS: F = F(0, 1);
const WINDOW_NEXT: F = F(4, 2);
const LOG: F = F(16, 8);
const RESPONSE: F = F(49, 1);
const VL: [&str; 5] = ["VL1", "VL2", "VL3", "VL4", "VL5"];

type Broken = (String, u32, &'static str, String, String);
fn broken(report: &CheckReport) -> Vec<Broken> {
    report.violations.iter().map(|x| (x.invariant.name(), x.slot, x.field, x.expected.clone(), x.found.clone())).collect()
}
fn one(name: &str, slot: u32, field: &'static str, expected: impl ToString, found: impl ToString) -> Vec<Broken> {
    vec![(name.to_owned(), slot, field, expected.to_string(), found.to_string())]
}
/// The violations of one invariant.
fn of(report: &CheckReport, name: &str) -> Vec<Broken> {
    broken(report).into_iter().filter(|x| x.0 == name).collect()
}
/// Judges an image outside a run directory, against an earlier one if one is given.
fn outside(run: &Run, image: &Image, previous: Option<&Image>) -> CheckReport {
    check_image(&CheckInput {
        constants: &run.constants,
        well_formed: false,
        header: &image.header,
        slots: &image.slots,
        clean: None,
        egress: None,
        previous: previous.map(|p| &p.slots[..]),
        notes: None,
    })
}
/// The names of VL1 to VL5 that were evaluated, and those skipped with the reason.
fn limits_named(report: &CheckReport) -> (Vec<String>, Vec<(String, &'static str)>) {
    let evaluated = report.evaluated.iter().map(|i| i.name()).filter(|n| n.starts_with("VL")).collect();
    let skipped = report.skipped.iter().map(|(i, why)| (i.name(), *why)).filter(|s| s.0.starts_with("VL")).collect();
    (evaluated, skipped)
}
fn at(month: u8, day: u8, hour: u64, minute: u64) -> Time {
    (2028, month, day, hour, minute, 0)
}
/// The image of an epoch.
fn epoch(run: &Run, id: usize) -> &Image {
    assert_eq!(run.images[id - 1].header.epoch_id, id as u64);
    &run.images[id - 1]
}
fn claimed(run: &Run, image: &Image, slot: u32) -> [i64; 3] {
    CLAIMED.map(|(_, f)| run.get(image, slot, f))
}

// ---- correct runs --------------------------------------------------------------------------------

/// The tables are those of the page: the fields it states, and the digest of the whole table where it gives one.
// @spec NC-GYM-CARD-PROOF-1270, NC-GYM-CARD-PROOF-1271, NC-GYM-CARD-PROOF-1272
#[test]
fn vl1_to_vl5_are_evaluated_and_hold_at_every_barrier_of_k2_and_y1() {
    for (name, case) in [("K2", k2()), ("Y1", y1())] {
        let run = case.run();
        let mut previous: Option<&Image> = None;
        for image in &run.images {
            let report = run.judge(image, previous);
            assert_eq!(broken(&report), [], "{name}, epoch {}", image.header.epoch_id);
            let wanted: Vec<&str> = VL.into_iter().filter(|n| previous.is_some() || *n != "VL4").collect();
            assert_eq!(limits_named(&report).0, wanted, "{name}, epoch {}", image.header.epoch_id);
            previous = Some(image);
        }
    }
    let run = y1().run();
    for (id, values) in [(38, [0, 0, 0]), (39, [2, 0, 0]), (40, [2, 2, 5]), (41, [2, 2, 6]), (42, [2, 0, 6]), (61, [2, 1, 7])] {
        assert_eq!(claimed(&run, epoch(&run, id), 1), values, "epoch {id}");
    }
    for (id, digest) in [
        (38, "180300032a39d563e1b5dd220680e999ecee61605080f1447d726cfb2219dea0"),
        (39, "6cb2d532b7cb445f741ef7d27c70e940e0c581a030504322aaab6f2ffb7689fe"),
        (40, "7bbd70c1f5b10c66fa3921ac56447dee1cdc6c20bfd78a2973ccfa49f26a8d85"),
        (41, "87d9636579ecb13d93e6eb831d4eb7edc42c67afbd681cfcd905266a15688f5c"),
        (42, "173970283465779b4a3e11e23ef4a76c2d997117d2149d10fd8ecfc783a48913"),
        (61, "07ec8ad788bfca27dd773f3141e787109acde5830bb0c65937752cd6c1651aa6"),
    ] {
        let found: String = sha256(&epoch(&run, id).slots).iter().map(|b| format!("{b:02x}")).collect();
        assert_eq!(found, digest, "epoch {id}");
    }
}

// ---- planted images ------------------------------------------------------------------------------

/// The table of planted images of `proof-design.md` §9.6, over the three runs it names: K2, Y1, and the first part of Y1 at
/// version 4. Only the fifth is judged with its ingress.
fn planted_rows(k2: &Run, y1: &Run, before: &Run) {
    let reserved = F(46, 1);
    // Run, epoch, the epoch before, whether the ingress is given, the field, what is right, what is planted, the violation.
    let rows: [(&Run, u64, Option<u64>, bool, F, [i64; 2], Vec<Broken>); 7] = [
        (k2, 13, None, false, LIMIT_NEXT, [0, 1], one("VL1", 1, "limit_next", 0, 1)),
        (y1, 40, None, false, CYCLE_REQUESTS, [2, 3], one("VL2", 1, "cycle_requests", "at most 2", 3)),
        (y1, 41, None, false, LIMIT_NEXT, [6, 5], one("VL3", 1, "limit_next", "more than 5", 5)),
        (y1, 41, Some(40), false, CYCLE_REQUESTS, [2, 1], one("VL4", 1, "cycle_requests", "at least 2", 1)),
        (y1, 40, Some(39), true, CYCLE_REQUESTS, [2, 1], one("VL5", 1, "cycle_requests", 2, 1)),
        (y1, 40, None, false, reserved, [0, 1], one("V13", 1, "reserved", 0, "0x01 at byte 46")),
        (before, 38, None, false, CYCLE_REQUESTS, [0, 1], one("V13", 1, "reserved", 0, "0x01 at byte 42")),
    ];
    for (i, (run, id, earlier, with_ingress, field, [right, planted], expected)) in rows.into_iter().enumerate() {
        let place = |id: u64| run.images.iter().position(|image| image.header.epoch_id == id).expect("an image of this epoch");
        let (image, previous) = (&run.images[place(id)], earlier.map(|id| &run.images[place(id)]));
        let judged = |image: &Image| broken(&if with_ingress { run.judge(image, previous) } else { outside(run, image, previous) });
        assert_eq!(run.get(image, 1, field), right, "row {i}");
        assert_eq!(judged(image), [], "row {i}");
        assert_eq!(judged(&run.with(place(id), &[(1, field, planted)])), expected, "row {i}");
    }
}

/// Over the tables of the oracle.
// @spec NC-GYM-CARD-PROOF-1270, NC-GYM-CARD-PROOF-1271, NC-GYM-CARD-PROOF-1272, NC-GYM-CARD-PROOF-1273, NC-GYM-CARD-PROOF-1275
// @spec NC-GYM-CARD-RULES-LIMIT-048, NC-GYM-CARD-RULES-LIMIT-049, NC-GYM-CARD-RULES-LIMIT-051, NC-GYM-CARD-RULES-INV-013
#[test]
fn each_planted_limit_breaks_its_own_invariant_and_no_other() {
    planted_rows(&k2().run(), &y1().run(), &Case { request_limits: vec![], ..y1() }.at_version(4).run());
}

/// What `card-year` left in a directory: these images, the egress and the notes of its ingress, for a life of this version.
fn left_by_a_run(d: &Path, rules_version: u32, images: &[PathBuf]) -> Run {
    let of_manifest = run_constants(&Manifest::read(&d.join("ingress.manifest")).unwrap()).unwrap();
    let constants = RunConstants::new(&RunParams { rules_version, ..*of_manifest.params() }).unwrap();
    let notes = stream_notes(&mut std::fs::File::open(d.join("ingress.bin")).unwrap(), &constants).unwrap();
    let images = images.iter().map(|path| Image::read(path).unwrap().unwrap().unwrap()).collect();
    Run { constants, notes, egress: std::fs::read(d.join("egress.bin")).unwrap(), images }
}

/// Over the images that runs of `card-year` have committed.
// @spec NC-GYM-CARD-PROOF-1296, NC-GYM-CARD-RULES-LIMIT-048, NC-GYM-CARD-RULES-LIMIT-049
#[test]
fn each_planted_limit_in_an_image_of_a_run_breaks_its_own_invariant_and_no_other() {
    let whole = |name: &str, case: Case| {
        let d = scratch(name).join("run");
        case.write(&d);
        ends(&card(&["run", "--dir", s(&d), "--keep-images", "all"]), 0);
        left_by_a_run(&d, 5, &(1..=61).map(|epoch| kept(&d, epoch)).collect::<Vec<_>>())
    };
    // The first part of a changed run: its last two images are the savepoint files.
    let d = scratch("planted-before").join("run");
    y1().write(&d);
    ends(&card(&["run", "--dir", s(&d), "--apply-rules", "4", "--stop-at-epoch", "38"]), 0);
    let before = left_by_a_run(&d, 4, &["sp.a", "sp.b"].map(|file| d.join(file)));
    planted_rows(&whole("planted-k2", k2()), &whole("planted-y1", y1()), &before);
}

/// An account without a limit, in a table that is right but for the two fields. What VL2 asks of them as well is its own.
// @spec NC-GYM-CARD-PROOF-1270, NC-GYM-CARD-PROOF-1273
#[test]
fn vl1_requires_both_numbers_of_an_account_without_a_limit_to_be_0() {
    let run = k2().run();
    for slot in [1, 2] {
        for (count, next, expected) in [(0, 0, vec![]), (1, 0, one("VL1", slot, "cycle_requests", 0, 1)), (0, 2, one("VL1", slot, "limit_next", 0, 2)), (3, 2, one("VL1", slot, "cycle_requests", 0, 3))] {
            let image = run.with(12, &[(slot, CYCLE_REQUESTS, count), (slot, LIMIT_NEXT, next)]);
            assert_eq!(of(&run.alone(&image), "VL1"), expected, "slot {slot}: {count}, {next}");
        }
    }
    // With a limit it asks nothing.
    let image = run.with(12, &[(1, REQUEST_LIMIT, 1), (1, CYCLE_REQUESTS, 1), (1, LIMIT_NEXT, 3)]);
    assert_eq!(broken(&run.alone(&image)), []);
}

/// Epoch 41 of Y1 has `window_next` 6. Each bound holds with equality; the field is that on the left of the first bound broken.
// @spec NC-GYM-CARD-PROOF-1270, NC-GYM-CARD-PROOF-1273
#[test]
fn vl2_bounds_the_count_by_the_limit_and_by_the_numbers_tested_and_those_by_the_numbers_offered() {
    let run = y1().run();
    let judged = |limit: i64, count: i64, next: i64| {
        let image = run.with(40, &[(1, REQUEST_LIMIT, limit), (1, CYCLE_REQUESTS, count), (1, LIMIT_NEXT, next)]);
        of(&run.alone(&image), "VL2")
    };
    for (limit, count, next) in [(2, 2, 6), (6, 6, 6), (1, 0, 0), (65_535, 1, 1), (9, 0, 6)] {
        assert_eq!(judged(limit, count, next), [], "{limit}, {count}, {next}");
    }
    assert_eq!(judged(5, 6, 6), one("VL2", 1, "cycle_requests", "at most 5", 6));
    assert_eq!(judged(9, 6, 5), one("VL2", 1, "cycle_requests", "at most 5", 6));
    assert_eq!(judged(9, 2, 7), one("VL2", 1, "limit_next", "at most 6", 7));
    // Above 32,767 as well, and one line where more than one bound is broken.
    assert_eq!(judged(40_000, 40_001, 50_000), one("VL2", 1, "cycle_requests", "at most 40000", 40_001));
    assert_eq!(judged(50_000, 40_000, 39_999), one("VL2", 1, "cycle_requests", "at most 39999", 40_000));
}

/// The code stands in an APPROVAL slot or still in the decision log; the account is named. Request 5 of Y1 has code 5.
// @spec NC-GYM-CARD-PROOF-1270, NC-GYM-CARD-PROOF-1273, NC-GYM-CARD-RULES-LIMIT-051
#[test]
fn vl3_requires_of_the_account_of_a_code_5_a_limit_an_open_account_and_a_tested_number() {
    let run = y1().run();
    let judged = |changes: &[(u32, F, i64)]| of(&run.alone(&run.with(40, changes)), "VL3");
    assert_eq!(run.get(epoch(&run, 41), 14, RESPONSE), 5);
    assert_eq!(judged(&[]), []);
    assert_eq!(judged(&[(1, REQUEST_LIMIT, 0)]), one("VL3", 1, "request_limit", "not 0, as request 5 has code 5", 0));
    assert_eq!(judged(&[(1, STATUS, 0)]), one("VL3", 1, "status", "1, as request 5 has code 5", 0));
    assert_eq!(judged(&[(1, STATUS, 2)]), one("VL3", 1, "status", "1, as request 5 has code 5", 2));
    assert_eq!(judged(&[(1, LIMIT_NEXT, 5)]), one("VL3", 1, "limit_next", "more than 5", 5));
    // Request 2 has the code as well: the greater number asks for more.
    assert_eq!(judged(&[(11, RESPONSE, 5), (1, LIMIT_NEXT, 4)]), one("VL3", 1, "limit_next", "more than 5", 4));
    assert_eq!(judged(&[(1, LIMIT_NEXT, 6)]), []);
    // The first that is wrong is named, once for the account, and of several requests the one that asks the most.
    assert_eq!(judged(&[(1, REQUEST_LIMIT, 0), (1, STATUS, 0), (1, LIMIT_NEXT, 0)]).len(), 1);
    assert_eq!(judged(&[(11, RESPONSE, 5), (1, LIMIT_NEXT, 2)]), one("VL3", 1, "limit_next", "more than 5", 2));
    // Another code asks for nothing.
    assert_eq!(judged(&[(14, RESPONSE, 2), (1, REQUEST_LIMIT, 0), (1, LIMIT_NEXT, 0), (1, CYCLE_REQUESTS, 0)]), []);
    // Entry 2 of the log is request `window_base + 2`, 8 at this barrier.
    let in_log = |code: i64, next: i64| judged(&[(14, RESPONSE, 2), (1, LOG, code << 8), (1, WINDOW_NEXT, 9), (1, LIMIT_NEXT, next)]);
    assert_eq!(in_log(5, 8), one("VL3", 1, "limit_next", "more than 8", 8));
    assert_eq!((in_log(5, 9), in_log(2, 0)), (vec![], vec![]));
    // The last entry, and account 1, which nobody opened.
    assert_eq!(judged(&[(2, LOG, 5 << 60)]), one("VL3", 2, "request_limit", "not 0, as request 15 has code 5", 0));
    assert_eq!(judged(&[(41, RESPONSE, 5)]), one("VL3", 2, "request_limit", "not 0, as request 0 has code 5", 0));
}

/// Two barriers: 10 February, with 2, 2 and 6, and the one after it, where the cycle has closed.
// @spec NC-GYM-CARD-PROOF-1271, NC-GYM-CARD-PROOF-1273
#[test]
fn vl4_lets_no_limit_change_no_number_fall_and_no_count_fall_within_a_cycle() {
    let run = y1().run();
    let judged = |id: usize, before: [i64; 3], now: [i64; 3]| {
        let changes = |values: [i64; 3]| CLAIMED.iter().zip(values).map(|(&(_, f), value)| (1, f, value)).collect::<Vec<_>>();
        of(&outside(&run, &run.with(id - 1, &changes(now)), Some(&run.with(id - 2, &changes(before)))), "VL4")
    };
    // Within a cycle, epochs 40 and 41.
    for (before, now) in [([2, 2, 5], [2, 2, 5]), ([0, 0, 0], [9, 0, 0]), ([2, 1, 5], [2, 2, 6]), ([0, 0, 0], [0, 0, 0])] {
        assert_eq!(judged(41, before, now), [], "{before:?}, {now:?}");
    }
    assert_eq!(judged(41, [2, 2, 5], [3, 2, 5]), one("VL4", 1, "request_limit", 2, 3));
    assert_eq!(judged(41, [2, 2, 5], [0, 0, 0]), one("VL4", 1, "request_limit", 2, 0));
    assert_eq!(judged(41, [2, 2, 5], [2, 1, 4]), one("VL4", 1, "cycle_requests", "at least 2", 1));
    assert_eq!(judged(41, [2, 2, 5], [2, 2, 4]), one("VL4", 1, "limit_next", "at least 5", 4));
    // Over the close of 11 February the count may fall, and nothing else.
    assert_eq!(judged(42, [2, 2, 6], [2, 0, 6]), []);
    assert_eq!(judged(42, [2, 2, 6], [2, 0, 5]), one("VL4", 1, "limit_next", "at least 6", 5));
    assert_eq!(judged(42, [2, 2, 6], [1, 0, 6]), one("VL4", 1, "request_limit", 2, 1));
}

/// Account 1 in AUTH slot 2, whose numbers the table of K2 has at 0. It has a limit of 5, a count of 3 and 4 numbers tested
/// at the earlier barrier, and 4 numbers offered at both.
// @spec NC-GYM-CARD-PROOF-1270, NC-GYM-CARD-PROOF-1271
#[test]
fn vl2_and_vl4_judge_every_account() {
    let run = k2().run();
    let given = |barrier: usize, [limit, count, next]: [i64; 3]| {
        run.with(barrier, &[(2, WINDOW_NEXT, 4), (2, REQUEST_LIMIT, limit), (2, CYCLE_REQUESTS, count), (2, LIMIT_NEXT, next)])
    };
    let before = given(20, [5, 3, 4]);
    let judged = |now: [i64; 3]| {
        let report = outside(&run, &given(21, now), Some(&before));
        [of(&report, "VL2"), of(&report, "VL4")].concat()
    };
    assert_eq!(judged([5, 3, 4]), []);
    assert_eq!(judged([5, 5, 4]), one("VL2", 2, "cycle_requests", "at most 4", 5));
    assert_eq!(judged([5, 3, 5]), one("VL2", 2, "limit_next", "at most 4", 5));
    assert_eq!(judged([6, 3, 4]), one("VL4", 2, "request_limit", 5, 6));
    assert_eq!(judged([5, 3, 3]), one("VL4", 2, "limit_next", "at least 4", 3));
    assert_eq!(judged([5, 2, 4]), one("VL4", 2, "cycle_requests", "at least 3", 2));
}

// ---- VL5 -----------------------------------------------------------------------------------------

/// Streams around a count, each with what its account has at some barriers.
fn counted() -> Vec<(&'static str, Run, Vec<(usize, [i64; 3])>)> {
    let asked = |list: &[(Time, u32)]| list.iter().map(|&(t, n)| (0, t, n, 1_000)).collect::<Vec<_>>();
    let limited = |limit: i64, list: &[(Time, u32)]| Case { request_limits: vec![(0, at(1, 12, 9, 0), limit)], requests: asked(list), ..k2() };
    let noon = |day: u8, n: u32| (at(1, day, 12, n.into()), n);
    // Cycles close at 00:00 on 11 January and 11 February, which ends the window of the 10th.
    let close = |h, m, s| (2028, 2, h, m, s, 0);
    let silent = |case: Case, after: Time, before: Time| {
        let kept: Vec<WireRecord> = case.records().into_iter().filter(|r| !matches!(r.status_flag, status::TICK | status::CHECKPOINT) || r.timestamp_ns <= ns(after) || r.timestamp_ns >= ns(before)).collect();
        with_dead_letters(&kept, &case.params()).0
    };
    vec![
        ("overtaken, as K8", limited(5, &[noon(12, 1), (at(1, 12, 12, 2), 0), noon(13, 3)]).run(), vec![(13, [5, 1, 2]), (14, [5, 2, 4])]),
        ("repeated", limited(5, &[noon(12, 0), (at(1, 12, 12, 1), 0), (at(1, 14, 9, 0), 0)]).run(), vec![(13, [5, 1, 1]), (15, [5, 1, 1])]),
        // Requests 0 to 2 stand before the limit; 2 comes again after it and counts.
        ("before the limit", limited(5, &[(at(1, 11, 9, 0), 0), (at(1, 11, 9, 1), 1), (at(1, 11, 9, 2), 2), (at(1, 12, 9, 1), 2)]).run(), vec![(12, [0, 0, 0]), (13, [5, 1, 3])]),
        ("more than the limit", limited(2, &(0..6).map(|n| noon(13, n)).collect::<Vec<_>>()).run(), vec![(13, [2, 0, 0]), (14, [2, 2, 6])]),
        ("either side of the close", limited(9, &[(close(10, 23, 59), 0), (close(11, 0, 0), 1), (close(11, 0, 1), 2)]).run(), vec![(41, [9, 0, 0]), (42, [9, 0, 1]), (43, [9, 2, 3])]),
        (
            "a second limit, as K19",
            Case { request_limits: vec![(0, at(1, 12, 9, 0), 3), (0, at(1, 12, 9, 1), 7)], requests: asked(&[noon(12, 0)]), ..k2() }.run(),
            vec![(13, [3, 1, 1])],
        ),
        ("the greatest limit, as K13", limited(65_535, &[noon(12, 31)]).run(), vec![(13, [65_535, 1, 32])]),
        // One step on 13 February closes the cycles of January and of February: both statements have that `cut_day`.
        (
            "two closes in one step, as K24",
            silent(Case { request_limits: vec![(0, at(1, 2, 9, 0), 9)], requests: asked(&[(at(1, 5, 9, 0), 0), (at(2, 12, 9, 0), 1), (at(2, 13, 9, 0), 2)]), ..k2() }, at(1, 9, 0, 0), at(2, 13, 0, 0)),
            vec![(9, [9, 1, 1]), (10, [9, 0, 2]), (11, [9, 1, 3])],
        ),
        // Nobody opened account 0, so no cycle of it closes.
        (
            "not open, as K26",
            Case { limits: vec![], request_limits: vec![(0, at(1, 2, 9, 0), 2)], requests: asked(&[(at(1, 5, 9, 0), 0), (at(2, 12, 9, 0), 1)]), ..k2() }.run(),
            vec![(6, [2, 1, 1]), (42, [2, 1, 1]), (44, [2, 2, 2])],
        ),
    ]
}

/// At every barrier the three fields are what the records give; each of them one off breaks VL5 with the right value named.
// @spec NC-GYM-CARD-PROOF-1272, NC-GYM-CARD-PROOF-1273
#[test]
fn vl5_expects_what_the_records_before_the_barrier_give() {
    for (name, run, stated) in counted().into_iter().chain([("Y1", y1().run(), vec![])]) {
        for (id, values) in stated {
            assert_eq!(claimed(&run, &run.images[id - 1], 1), values, "{name}, epoch {id}: not the table that was meant");
        }
        let mut limited = 0;
        for (i, image) in run.images.iter().enumerate() {
            assert_eq!(broken(&run.judge(image, i.checked_sub(1).map(|i| &run.images[i]))), [], "{name}, epoch {}", i + 1);
            for (field, f) in CLAIMED {
                let right = run.get(image, 1, f);
                for wrong in [right - 1, right + 1].into_iter().filter(|w| (0..=65_535).contains(w)) {
                    let found = of(&run.judge(&run.with(i, &[(1, f, wrong)]), None), "VL5");
                    assert_eq!(found, one("VL5", 1, field, right, wrong), "{name}, epoch {}", i + 1);
                }
            }
            limited += u32::from(run.get(image, 1, REQUEST_LIMIT) != 0);
        }
        assert!(limited > 5, "{name}");
    }
}

/// A program that refused request 4 of Y1 without a note of it: the fields agree with one another and not with the records.
// @spec NC-GYM-CARD-PROOF-1272
#[test]
fn vl5_does_not_take_the_counting_requests_from_the_image() {
    let run = y1().run();
    let image = run.with(39, &[(1, CYCLE_REQUESTS, 1), (1, LIMIT_NEXT, 4)]);
    assert_eq!(broken(&outside(&run, &image, Some(epoch(&run, 39)))), []);
    assert_eq!(broken(&run.judge(&image, Some(epoch(&run, 39)))), one("VL5", 1, "cycle_requests", 2, 1));
    // An account that the stream gives nothing has nothing.
    let image = run.with(39, &[(2, REQUEST_LIMIT, 5)]);
    assert_eq!(broken(&run.judge(&image, None)), one("VL5", 2, "request_limit", 0, 5));
}

/// A request on the second of the TICK of 9 February stands between that TICK and the CHECKPOINT after it.
// @spec NC-GYM-CARD-PROOF-1270, NC-GYM-CARD-PROOF-1271, NC-GYM-CARD-PROOF-1272
#[test]
fn vl1_to_vl5_are_evaluated_at_an_unclean_barrier_too() {
    let mut case = Case { before_checkpoint: true, ..y1() };
    case.requests[4].1 = at(2, 9, 0, 0);
    let run = case.run();
    let (image, previous) = (epoch(&run, 40), Some(epoch(&run, 39)));
    assert_eq!(claimed(&run, image, 1), [2, 2, 5]);
    let report = run.judge(image, previous);
    assert_eq!(broken(&report), []);
    assert!(report.skipped.iter().any(|(i, _)| i.name() == "V14"));
    assert_eq!(limits_named(&report), (VL.map(str::to_owned).to_vec(), vec![]));
    assert_eq!(broken(&run.judge(&run.with(39, &[(1, CYCLE_REQUESTS, 1)]), previous)), one("VL5", 1, "cycle_requests", 2, 1));
    assert_eq!(broken(&run.judge(&run.with(39, &[(1, CYCLE_REQUESTS, 3)]), previous))[0], one("VL2", 1, "cycle_requests", "at most 2", 3)[0]);
}

type Change = (&'static str, fn(&mut WireRecord));
/// What makes a record of either kind one that the rules refuse (`rules-design.md` §3.3 and §3.4).
const REFUSED: [Change; 7] = [
    ("no CRC flag", |r| r.record_flags &= !NC_RECFLAG_CRC_PRESENT),
    ("before the opening", |r| r.timestamp_ns = ns((2027, 12, 30, 23, 59, 59))),
    ("at the end", |r| r.timestamp_ns = ns((2028, 3, 1, 0, 0, 0))),
    ("no amount", |r| r.primary_value = 0),
    ("a negative amount", |r| r.primary_value = -1),
    ("a second amount", |r| r.secondary_value = 1),
    ("an unknown kind", |r| r.category_code = 7),
];

/// A refused limit of 5 before the one of 2, and a refused request 9 after request 4: the oracle dead-letters each and its
/// tables are those without it. A checker that took the record as accepted would expect another limit or another number.
// @spec NC-GYM-CARD-PROOF-1272
#[test]
fn vl5_counts_no_record_that_the_rules_refuse() {
    let case = y1();
    let c = case.constants();
    let t = ns(at(2, 7, 8, 0));
    let limit = limit_set(1, t, 1, 5);
    let limits: [Change; 7] = [
        ("65,536", |r| r.primary_value = 65_536),
        ("its first payload byte", |r| r.payload[0] = 1),
        ("its last payload byte", |r| r.payload[63] = 1),
        ("addressed to slot 0", |r| r.domain_id = 0),
        ("addressed to a ledger", |r| r.domain_id = 3),
        ("addressed to an approval", |r| r.domain_id = 9),
        ("no slot", |r| r.domain_id = 73),
    ];
    let t = ns(at(2, 8, 11, 0));
    let leg = Leg { sequence_id: 1, timestamp_ns: t, amount: 1_000, account_slot: 1, approval_slot: c.approval(0, 9), merchant: 77, mcc: 5_411, issuer: 1 }.auth_decide();
    let legs: [Change; 7] = [
        ("100,000,000 cents", |r| r.primary_value = 100_000_000),
        ("its first reserved byte", |r| r.payload[16] = 1),
        ("its last reserved byte", |r| r.payload[63] = 1),
        ("addressed to the other account", |r| r.domain_id = 2),
        ("an account slot that is none", |r| r.payload[0] = 3),
        ("the approval of the other account", |r| r.payload[4] = 41),
        ("an approval slot that is none", |r| r.payload[4] = 8),
    ];
    let right = case.run();
    for (record, own) in [(limit, limits), (leg, legs)] {
        for (what, change) in REFUSED.into_iter().chain(own) {
            let mut refused = record;
            change(&mut refused);
            reseal(&mut refused);
            if what == "no CRC flag" {
                // Sealing sets the flag.
                change(&mut refused);
            }
            let mut records = case.records();
            // Behind what is stamped before the time of its place.
            let place = records.iter().position(|r| r.timestamp_ns > record.timestamp_ns).unwrap();
            records.insert(place, refused);
            let (run, dead_letters) = with_dead_letters(&records, &case.params());
            assert_eq!(dead_letters, 1, "{what}");
            for (image, same) in run.images.iter().zip(&right.images) {
                assert!(image.slots == same.slots, "{what}");
                assert_eq!(broken(&run.judge(image, None)), [], "{what}, epoch {}", image.header.epoch_id);
            }
        }
        // The record itself is accepted, and counts.
        let mut records = case.records();
        let place = records.iter().position(|r| r.timestamp_ns > record.timestamp_ns).unwrap();
        records.insert(place, record);
        let (run, dead_letters) = with_dead_letters(&records, &case.params());
        assert!(dead_letters == 0 && run.images[40].slots != right.images[40].slots);
        assert_eq!(broken(&run.judge(&run.images[40], None)), []);
        assert!(!of(&Run { images: right.images.clone(), ..run }.judge_same_place(40), "VL5").is_empty());
    }
}

trait SamePlace {
    fn judge_same_place(&self, index: usize) -> CheckReport;
}
impl SamePlace for Run {
    /// Judges an image of a stream that is one record shorter, as if it stood at its barrier in this one.
    fn judge_same_place(&self, index: usize) -> CheckReport {
        let mut image = self.images[index].clone();
        image.header.ingress_record_offset += 1;
        self.judge(&image, None)
    }
}

// ---- what is named, and the versions below -------------------------------------------------------

// @spec NC-GYM-CARD-PROOF-1278, NC-GYM-CARD-PROOF-1270, NC-GYM-CARD-PROOF-188, NC-GYM-CARD-RULES-LIMIT-048
#[test]
fn vl4_and_vl5_are_named_as_skipped_where_the_earlier_table_or_the_ingress_is_missing() {
    let run = y1().run();
    let (image, previous) = (epoch(&run, 41), epoch(&run, 40));
    let (no_image, no_ingress) = (("VL4".to_owned(), "no image of an earlier epoch"), ("VL5".to_owned(), "no ingress"));
    for (report, evaluated, skipped) in [
        (run.alone(image), vec!["VL1", "VL2", "VL3"], vec![no_image.clone(), no_ingress.clone()]),
        (outside(&run, image, Some(previous)), vec!["VL1", "VL2", "VL3", "VL4"], vec![no_ingress]),
        (run.judge(image, None), vec!["VL1", "VL2", "VL3", "VL5"], vec![no_image]),
        (run.judge(image, Some(previous)), VL.to_vec(), vec![]),
    ] {
        assert_eq!(limits_named(&report), (evaluated.into_iter().map(str::to_owned).collect(), skipped));
        // Each invariant once, in one of the two lists.
        let mut all: Vec<String> = report.evaluated.iter().copied().chain(report.skipped.iter().map(|s| s.0)).map(|i| i.name()).collect();
        assert_eq!(all.len(), 30 + 5 + 4);
        (all.sort(), all.dedup());
        assert_eq!(all.len(), 30 + 5 + 4);
    }
}

/// Each byte of an AUTH slot that no field has, at every version.
// @spec NC-GYM-CARD-PROOF-1274, NC-GYM-CARD-PROOF-1275, NC-GYM-CARD-RULES-LIMIT-049, NC-GYM-CARD-RULES-INV-013
#[test]
fn the_bytes_40_to_45_of_auth_are_reserved_below_version_5_alone() {
    for version in 1..=5 {
        // At version 1 the payments would be refused.
        let case = Case { payments: if version == 1 { vec![] } else { two_months().payments }, ..two_months() };
        let run = case.at_version(version).run();
        let last = run.last();
        for (image, previous) in run.images.iter().skip(1).zip(&run.images) {
            for report in [run.judge(image, Some(previous)), run.alone(image)] {
                assert_eq!(broken(&report), [], "version {version}");
                assert!(version == 5 || limits_named(&report) == (vec![], vec![]), "version {version}");
            }
        }
        for byte in (6..8).chain(32..64) {
            let report = run.judge(&run.with(last, &[(1, F(byte, 1), 1)]), Some(&run.images[last - 1]));
            let free = version == 5 && (40..46).contains(&byte);
            if free {
                assert!(of(&report, "V13").is_empty() && !broken(&report).is_empty(), "version {version}, byte {byte}");
            } else {
                assert_eq!(broken(&report), one("V13", 1, "reserved", 0, format!("0x01 at byte {byte}")), "version {version}");
            }
        }
    }
}

/// Bytes that no program wrote, against the notes of a stream with a limit.
// @spec NC-GYM-CARD-PROOF-1270, NC-GYM-CARD-PROOF-1271, NC-GYM-CARD-PROOF-1272
#[test]
fn a_version_5_table_of_arbitrary_bytes_is_judged_against_its_stream_and_never_panics() {
    let run = y1().run();
    let mut x = 0x9E37_79B9_7F4A_7C15u64;
    let mut noise = |image: &Image| {
        let mut image = image.clone();
        for byte in &mut image.slots {
            x = x.wrapping_mul(0x5851_F42D_4C95_7F2D).wrapping_add(1);
            *byte = (x >> 56) as u8;
        }
        image
    };
    for at in 1..run.images.len() {
        let (mut image, previous) = (noise(&run.images[at]), noise(&run.images[at - 1]));
        // Without a statement, with one and with more than there can be.
        image.slots[3 * 64 + 24..][..2].copy_from_slice(&[(at % 4) as u8, 0]);
        let report = run.judge(&image, Some(&previous));
        assert!(!of(&report, "VL5").is_empty(), "epoch {}", at + 1);
    }
}
