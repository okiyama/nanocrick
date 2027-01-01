// lane: proof-check
//! The checker over the fee cases of `rules-design.md` §10.3: V24 and V25, and the late fee in V2, V3, V4, V13 and V19.
//! The tables are the oracle's; every value that is planted or required is typed in from the page or worked out here.

use crate::streams_of_4::at_version;
use crate::version_3::*;
use crate::{card, check_image, ends, kept, names_in, newest, read, s, scratch, stdout, text, write, EXE, PROFILE};
use nc_gym_card::proof::check::{invariants, CheckReport, Invariant};
use nc_gym_card::proof::image::Image;
use nc_gym_card::proof::{Scale, SuiteContext};
use nc_gym_card::world::{generate, WorldParams};
use std::path::PathBuf;

/// A stream of rules version 3 through the oracle at the versions 3, 4 and 5, where nothing in it lives as long as the term:
/// each table is the same but for its run tag, and so is all that the checker has to say.
pub fn runs(case: &Case) -> [Run; 3] {
    [case.run(), at_version(case, 4), at_version(case, 5)]
}

fn v(n: u8) -> Invariant {
    Invariant::V(n)
}
/// Invariant, slot, field, expected and found of each violation.
fn broken(report: &CheckReport) -> Vec<(String, u32, &'static str, String, String)> {
    report.violations.iter().map(|x| (x.invariant.name(), x.slot, x.field, x.expected.clone(), x.found.clone())).collect()
}
/// Slot and field of each violation of one invariant.
fn of(report: &CheckReport, n: u8) -> Vec<(u32, &'static str)> {
    report.violations.iter().filter(|x| x.invariant == v(n)).map(|x| (x.slot, x.field)).collect()
}
fn names(report: &CheckReport) -> (Vec<Invariant>, Vec<Invariant>) {
    (report.evaluated.clone(), report.skipped.iter().map(|s| s.0).collect())
}

// ---- every barrier of the cases ------------------------------------------------------------------

// @spec NC-GYM-CARD-PROOF-174, NC-GYM-CARD-PROOF-586, NC-GYM-CARD-PROOF-587, NC-GYM-CARD-PROOF-589, NC-GYM-CARD-PROOF-644, NC-GYM-CARD-PROOF-1056
// @spec NC-GYM-CARD-RULES-INV-002, NC-GYM-CARD-RULES-INV-003, NC-GYM-CARD-RULES-INV-004, NC-GYM-CARD-RULES-INV-030, NC-GYM-CARD-RULES-INV-036, NC-GYM-CARD-RULES-INV-037
#[test]
fn every_invariant_of_version_3_is_evaluated_and_holds_at_every_barrier_of_the_fee_cases() {
    for (name, case, end) in fee_cases() {
        for run in runs(&case) {
            let mut previous: Option<&Image> = None;
            for image in &run.images {
                let (report, epoch) = (run.judge(image, previous), image.header.epoch_id);
                assert_eq!(broken(&report), [], "{name}, epoch {epoch}");
                let (evaluated, skipped) = names(&report);
                // No record stands between a TICK at 00:00 and its CHECKPOINT, so every barrier is clean.
                for n in 1..=25 {
                    let there = previous.is_some() || ![18, 23].contains(&n);
                    assert_eq!((evaluated.contains(&v(n)), skipped.contains(&v(n))), (there, !there), "{name}, epoch {epoch}, V{n}");
                }
                previous = Some(image);
            }
            let last = &run.images[run.last()];
            for &(account, [past_due, fee, posted]) in &end {
                let l = run.constants.ledger(account);
                let got = [ledger::PAST_DUE, ledger::CYCLE_FEE, ledger::POSTED].map(|f| run.get(last, l, f));
                assert_eq!(got, [past_due, fee, posted], "{name}, account {account}: the table is not that of the page");
            }
        }
    }
}

// @spec NC-GYM-CARD-PROOF-1056, NC-GYM-CARD-PROOF-586, NC-GYM-CARD-PROOF-591, NC-GYM-CARD-PROOF-188, NC-GYM-CARD-RULES-INV-021
#[test]
fn one_version_3_table_is_enough_for_v1_to_v13_v19_v20_v24_and_v25() {
    for run in runs(&fee_case("F0")) {
        for image in &run.images {
            let report = run.alone(image);
            assert_eq!(broken(&report), []);
            let (evaluated, skipped) = names(&report);
            for n in 1..=25 {
                let alone = n <= 13 || [19, 20, 24, 25].contains(&n);
                assert_eq!((evaluated.contains(&v(n)), skipped.contains(&v(n))), (alone, !alone), "V{n}");
            }
        }
    }
}

// ---- V25 and V24 in tables whose sums are right --------------------------------------------------

/// The table of planted fees of `proof-design.md` §9.4: case, account, barrier, the right fee and the planted one.
// @spec NC-GYM-CARD-PROOF-1061, NC-GYM-CARD-PROOF-1060, NC-GYM-CARD-PROOF-201, NC-GYM-CARD-RULES-INV-037
#[test]
fn a_planted_fee_of_the_open_cycle_breaks_v25_and_no_other_invariant() {
    let rows = [
        ("F4", 0, (1, 25), 2_500, 3_000),
        ("F2", 0, (7, 25), 4_100, 3_000),
        ("F3", 0, (8, 25), 3_000, 4_100),
        ("F2", 0, (8, 25), 4_100, 3_000),
        ("F14", 0, (2, 25), 0, 4_100),
        ("F15", 0, (2, 25), 4_100, 3_000),
        ("F16", 1, (2, 25), 3_000, 4_100),
    ];
    for (name, account, (month, day), right, planted) in rows {
        for run in runs(&fee_case(name)) {
            let (at, l) = (run.at(2028, month, day), run.constants.ledger(account));
            assert_eq!(run.get(&run.images[at], l, ledger::CYCLE_FEE), right, "{name}");
            let image = run.moved(at, account, planted - right, &[(l, ledger::CYCLE_FEE, planted)]);
            let expected = [("V25".to_owned(), l, "cycle_late_fee", right.to_string(), planted.to_string())];
            assert_eq!(broken(&run.judge(&image, None)), expected, "{name}, {day}.{month}.");
            assert_eq!(broken(&run.alone(&image)), expected, "{name}, {day}.{month}., alone");
        }
    }
}

// @spec NC-GYM-CARD-PROOF-1062, NC-GYM-CARD-PROOF-1060, NC-GYM-CARD-PROOF-201, NC-GYM-CARD-RULES-INV-036
#[test]
fn a_planted_fee_on_the_last_statement_of_f2_breaks_v24_and_no_other_invariant() {
    for run in runs(&fee_case("F2")) {
        let (at, s8) = (run.at(2028, 9, 2), run.constants.statement(0, 8));
        let right = [(stmt::FEE, 4_100), (stmt::NEW, 561_200), (stmt::MINIMUM, 9_712)];
        assert_eq!(right.map(|(f, _)| run.get(&run.images[at], s8, f)), right.map(|(_, value)| value));
        let image = run.moved(at, 0, -1_100, &[(s8, stmt::FEE, 3_000), (s8, stmt::NEW, 560_100), (s8, stmt::MINIMUM, 8_601)]);
        let expected = [("V24".to_owned(), s8, "late_fee", "4100".to_owned(), "3000".to_owned())];
        assert_eq!(broken(&run.judge(&image, None)), expected);
        assert_eq!(broken(&run.alone(&image)), expected);
        let line = run.alone(&image).violations[0].to_string();
        assert_eq!(line, format!("V24: epoch {}, slot {s8}, field late_fee: expected 4100, found 3000", at + 1));
    }
}

// ---- every field that V24 and V25 read -----------------------------------------------------------

/// F2 at its end: a fee of 3,000 on S1 and of 4,100 on S7, on S8 and on the ledger; the marks are where the fees are.
// @spec NC-GYM-CARD-RULES-INV-036, NC-GYM-CARD-PROOF-201, NC-GYM-CARD-PROOF-1060
#[test]
fn v24_reads_fee_mark_minimum_and_the_fees_of_six_statements_before() {
    for run in runs(&fee_case("F2")) {
        let st = |c| run.constants.statement(0, c);
        let rows: [(&str, &[(u32, F, i64)], &[u32]); 11] = [
            ("nothing changed", &[], &[]),
            ("another fee", &[(st(8), stmt::FEE, 3_000)], &[8]),
            ("no fee where there is a mark", &[(st(8), stmt::FEE, 0)], &[8]),
            ("a fee where there is no mark", &[(st(3), stmt::FEE, 1)], &[3]),
            ("no mark where there is a fee", &[(st(8), stmt::FLAGS, 0)], &[8]),
            ("bit 1 is no mark", &[(st(8), stmt::FLAGS, 2)], &[8]),
            ("a cap below the amount", &[(st(7), stmt::MINIMUM, 4_099)], &[8]),
            ("a cap of the amount", &[(st(7), stmt::MINIMUM, 4_100)], &[]),
            // S7 looks back to S1, which is six before it; S8 still sees the fee of S7.
            ("the oldest fee gone", &[(st(1), stmt::FEE, 0)], &[1, 7]),
            // S8 looks back to S2 and not to S1.
            ("only the fee seven before", &[(st(7), stmt::FEE, 0)], &[7, 8]),
            // S0 can have none, and S1 looks back to it.
            ("a fee on the first statement", &[(st(0), stmt::FEE, 1), (st(0), stmt::FLAGS, 1)], &[0, 1]),
        ];
        for (what, changes, statements) in rows {
            let report = run.alone(&run.with(run.last(), changes));
            let expected: Vec<_> = statements.iter().map(|&c| (st(c.into()), "late_fee")).collect();
            assert_eq!(of(&report, 24), expected, "{what}");
        }
    }
}

// @spec NC-GYM-CARD-RULES-INV-037, NC-GYM-CARD-PROOF-201, NC-GYM-CARD-PROOF-1060
#[test]
fn v25_reads_fee_mark_minimum_and_the_fees_of_the_last_six_statements() {
    for run in runs(&fee_case("F2")) {
        let (l, st) = (run.constants.ledger(0), |c| run.constants.statement(0, c));
        let no_fee_since = |c| (c..=8).map(|c| (st(c), stmt::FEE, 0)).collect::<Vec<_>>();
        let rows: [(&str, Vec<(u32, F, i64)>, Option<&str>); 10] = [
            ("nothing changed", vec![], None),
            ("a cent less", vec![(l, ledger::CYCLE_FEE, 4_099)], Some("4100")),
            ("none", vec![(l, ledger::CYCLE_FEE, 0)], Some("4100")),
            ("no mark", vec![(l, ledger::PAST_DUE, 0)], Some("0")),
            ("a mark that is none", vec![(l, ledger::PAST_DUE, 2)], Some("0")),
            ("a cap below the amount", vec![(st(8), stmt::MINIMUM, 4_099)], Some("4099")),
            ("a cap of the amount", vec![(st(8), stmt::MINIMUM, 4_100)], None),
            ("one of the two fees gone", no_fee_since(8), None),
            // The current cycle is 9 and looks back to S3; the fee of S1 is too old.
            ("no fee in the last six", no_fee_since(7), Some("3000")),
            ("a fee six before", [no_fee_since(7), vec![(st(3), stmt::FEE, 1)]].concat(), None),
        ];
        for (what, changes, expected) in rows {
            let report = run.alone(&run.with(run.last(), &changes));
            let got: Vec<_> = report.violations.iter().filter(|x| x.invariant == v(25)).map(|x| (x.slot, x.field, x.expected.as_str())).collect();
            assert_eq!(got, expected.map(|e| (l, "cycle_late_fee", e)).into_iter().collect::<Vec<_>>(), "{what}");
        }
        // Before the first close there is no statement to miss.
        let before = run.alone(&run.with(0, &[(l, ledger::CYCLE_FEE, 1), (l, ledger::PAST_DUE, 1)]));
        assert_eq!(of(&before, 25), [(l, "cycle_late_fee")]);
    }
}

/// F2 and F3 seven statements later: 10,000 is paid on the 20th of every month but August 2028 and February or March 2029.
/// The minimum of S7 is missed and costs the first fee, on S8. S14 looks back to S8, and S15 no more.
// @spec NC-GYM-CARD-RULES-INV-036, NC-GYM-CARD-RULES-INV-037, NC-GYM-CARD-PROOF-1061, NC-GYM-CARD-PROOF-1060
#[test]
fn the_look_back_reaches_six_statements_behind_the_twelfth_too() {
    // The month of 2029 without a payment, the statement with the second fee, the fee, and a wrong one.
    for (missed, second, fee, other) in [(2, 14, 4_100, 3_000), (3, 15, 3_000, 4_100)] {
        let mut case = bought(471, 600_000);
        let months = (1..=12).map(|m| (2028, m)).chain((1..=3).map(|m| (2029, m))).filter(|m| ![(2028, 8), (2029, missed)].contains(m));
        case.payments = (0..).zip(months).map(|(n, (year, month))| (0, (year, month, 20, 12, 0, 0), n, 10_000)).collect();
        for run in runs(&case) {
            let (l, st) = (run.constants.ledger(0), |c| run.constants.statement(0, c));
            for image in &run.images {
                assert_eq!(broken(&run.judge(image, None)), [], "S{second}, epoch {}", image.header.epoch_id);
            }
            let last = run.last();
            let with_a_fee: Vec<_> = (0..=second).map(|c| (c, run.get(&run.images[last], st(c), stmt::FEE))).filter(|f| f.1 != 0).collect();
            assert_eq!(with_a_fee, [(8, 3_000), (second, fee)]);
            assert_eq!(of(&run.alone(&run.with(last, &[(st(second), stmt::FEE, other)])), 24), [(st(second), "late_fee")]);
            // While the fee is in the open cycle.
            let open = run.at(2029, missed, 25);
            let expected = [("V25".to_owned(), l, "cycle_late_fee", fee.to_string(), other.to_string())];
            assert_eq!(broken(&run.alone(&run.moved(open, 0, other - fee, &[(l, ledger::CYCLE_FEE, other)]))), expected);
        }
    }
}

/// F0 with a payment between the TICK of 26 February and its CHECKPOINT.
// @spec NC-GYM-CARD-RULES-INV-036, NC-GYM-CARD-RULES-INV-037, NC-GYM-CARD-PROOF-1056
#[test]
fn a_wrong_fee_is_found_at_an_unclean_barrier_too() {
    let mut case = fee_case("F0");
    (case.before_checkpoint, case.payments) = (true, vec![(0, (2028, 2, 26, 0, 0, 0), 0, 1_000)]);
    for run in runs(&case) {
        let (at, l, s1) = (run.at(2028, 2, 26), run.constants.ledger(0), run.constants.statement(0, 1));
        let right = run.judge(&run.images[at], None);
        assert_eq!(broken(&right), []);
        assert_eq!((names(&right).0.contains(&v(24)), names(&right).1.contains(&v(14))), (true, true), "the barrier is unclean");
        // The fee of the open cycle, and that of S1 with the balance and the minimum that follow from it: 6,029 + 2,999.
        let rows = [
            (vec![(l, ledger::CYCLE_FEE, 4_099)], ("V25".to_owned(), l, "cycle_late_fee", "4100".to_owned(), "4099".to_owned())),
            (
                vec![(s1, stmt::FEE, 2_999), (s1, stmt::NEW, 602_999), (s1, stmt::MINIMUM, 9_028)],
                ("V24".to_owned(), s1, "late_fee", "3000".to_owned(), "2999".to_owned()),
            ),
        ];
        for (changes, expected) in rows {
            assert_eq!(broken(&run.judge(&run.moved(at, 0, -1, &changes), None)), [expected]);
        }
    }
}

/// 26 February has a payment between its TICK and its CHECKPOINT; 27 February has none.
// @spec NC-GYM-CARD-RULES-INV-019, NC-GYM-CARD-RULES-INV-020, NC-GYM-CARD-RULES-INV-032
#[test]
fn v14_v15_v16_and_v21_are_judged_at_version_3_only_at_a_barrier_known_to_be_clean() {
    let mut case = fee_case("F0");
    (case.before_checkpoint, case.payments) = (true, vec![(0, (2028, 2, 26, 0, 0, 0), 0, 1_000)]);
    for run in runs(&case) {
        let c = &run.constants;
        let (a, l, bought) = (c.auth(0), c.ledger(0), c.approval(0, 0));
        let (unclean, clean) = (run.at(2028, 2, 26), run.at(2028, 2, 27));
        for (n, slot, f, value) in [
            (14, a, auth::OTB, 1),
            // `delta_log`.
            (15, a, F(16, 8), 1),
            // `legs` without the clearing, though it is posted.
            (16, bought, F(0, 1), 1),
            (21, l, F(32, 1), 1),
        ] {
            let judged = |barrier, change: &[(u32, F, i64)]| run.judge(&run.with(barrier, change), None);
            assert_eq!(of(&judged(clean, &[]), n), [], "V{n}");
            assert_ne!(of(&judged(clean, &[(slot, f, value)]), n), [], "V{n}: a clean barrier");
            for report in [judged(unclean, &[(slot, f, value)]), run.alone(&run.with(clean, &[(slot, f, value)]))] {
                assert_eq!(of(&report, n), [], "V{n}");
                assert_eq!((names(&report).0.contains(&v(n)), names(&report).1.contains(&v(n))), (false, true), "V{n}");
            }
        }
    }
}

/// F0 misses the minimum of S0, S1 and S2, so the statement after each has the mark and after S2 the ledger; S0 has none.
// @spec NC-GYM-CARD-RULES-INV-031, NC-GYM-CARD-PROOF-201
#[test]
fn v20_judges_the_mark_of_every_statement_and_of_the_ledger_at_version_3() {
    for run in runs(&fee_case("F0")) {
        let (c, last) = (&run.constants, run.last());
        let rows = [
            (c.statement(0, 0), stmt::FLAGS, 0, "flags"),
            (c.statement(0, 1), stmt::FLAGS, 1, "flags"),
            (c.statement(0, 2), stmt::FLAGS, 1, "flags"),
            (c.ledger(0), ledger::PAST_DUE, 1, "past_due"),
        ];
        for (slot, f, right, field) in rows {
            assert_eq!(run.get(&run.images[last], slot, f), right, "slot {slot}");
            let report = run.alone(&run.with(last, &[(slot, f, 1 - right)]));
            assert!(of(&report, 20).contains(&(slot, field)), "slot {slot}: {:?}", broken(&report));
        }
    }
}

/// `cycles_closed` one above the number of statements is a break of V3; the ledger's fee is still held to the statements there are.
// @spec NC-GYM-CARD-RULES-INV-037, NC-GYM-CARD-PROOF-201
#[test]
fn v25_judges_an_account_that_claims_more_closed_cycles_than_there_are() {
    const CYCLES_CLOSED: F = F(24, 2);
    for run in runs(&fee_case("F0")) {
        let (l, all) = (run.constants.ledger(0), i64::from(run.constants.statements()));
        assert_eq!(run.get(&run.images[run.last()], l, CYCLES_CLOSED), all, "every statement is cut");
        let judged = |fee| run.alone(&run.with(run.last(), &[(l, CYCLES_CLOSED, all + 1), (l, ledger::CYCLE_FEE, fee)]));
        assert_eq!((of(&judged(4_100), 25), of(&judged(4_099), 25)), (vec![], vec![(l, "cycle_late_fee")]));
        assert!(of(&judged(4_100), 3).contains(&(l, "cycles_closed")));
    }
}

// ---- the late fee in the invariants of version 1 and 2 -------------------------------------------

// @spec NC-GYM-CARD-RULES-INV-002, NC-GYM-CARD-RULES-INV-003, NC-GYM-CARD-RULES-INV-004, NC-GYM-CARD-PROOF-174, NC-GYM-CARD-PROOF-201
#[test]
fn v2_v3_and_v4_add_the_fees_of_the_statements_and_of_the_open_cycle() {
    for run in runs(&fee_case("F0")) {
        let (l, s1, s2) = (run.constants.ledger(0), run.constants.statement(0, 1), run.constants.statement(0, 2));
        let judged = |slot, f, value| run.alone(&run.with(run.last(), &[(slot, f, value)]));
        let posted = [(l, "posted_balance")];
        for (slot, fee) in [(s1, 3_000), (s2, 4_100)] {
            let report = judged(slot, stmt::FEE, fee - 1);
            assert_eq!((of(&report, 2), of(&report, 3), of(&report, 4)), (posted.to_vec(), vec![(slot, "new_balance")], vec![]));
        }
        let report = judged(l, ledger::CYCLE_FEE, 4_099);
        assert_eq!((of(&report, 2), of(&report, 3), of(&report, 4)), (posted.to_vec(), vec![], posted.to_vec()));
        // V3 counts the fee of a statement whether or not it has the mark.
        assert_eq!(of(&judged(s1, stmt::FLAGS, 0), 3), []);
        // 611,200 is 600,000 and three fees.
        let report = judged(l, ledger::POSTED, 600_000);
        assert_eq!(broken(&report)[0], ("V2".to_owned(), l, "posted_balance", "611200".to_owned(), "600000".to_owned()));
    }
}

/// `min(b, 99,999,999, max(2,500, b / 100 + f))` for `b > 0`, each worked out by hand.
// @spec NC-GYM-CARD-RULES-INV-030, NC-GYM-CARD-PROOF-586, NC-GYM-CARD-PROOF-201
#[test]
fn v19_requires_a_minimum_that_contains_the_late_fee_of_the_statement() {
    for run in runs(&fee_case("F0")) {
        let s1 = run.constants.statement(0, 1);
        for (balance, fee, minimum) in [
            (-1, 3_000, 0),
            (0, 3_000, 0),
            (1, 3_000, 1),
            // 29 + 3,000 is more than the balance.
            (2_999, 3_000, 2_999),
            // 31 + 3,000.
            (3_100, 3_000, 3_031),
            // 100 + 2,399 is below the floor, 100 + 2,401 above it.
            (10_000, 2_399, 2_500),
            (10_000, 2_401, 2_501),
            (250_000, 0, 2_500),
            // S1 of F0.
            (603_000, 3_000, 9_030),
            // 65,536 + 65,535 needs more than 16 bits.
            (6_553_600, 65_535, 131_071),
            // 99,999,998 + 1 and + 2.
            (9_999_999_800, 1, 99_999_999),
            (9_999_999_800, 2, 99_999_999),
            (i64::MAX, 65_535, 99_999_999),
        ] {
            let judged = |minimum| {
                let image = run.with(run.last(), &[(s1, stmt::NEW, balance), (s1, stmt::FEE, fee), (s1, stmt::MINIMUM, minimum)]);
                of(&run.alone(&image), 19)
            };
            assert_eq!(judged(minimum), [], "{balance}, {fee}");
            assert_eq!(judged(minimum + 1), [(s1, "minimum_due")], "{balance}, {fee}");
            if minimum > 0 {
                assert_eq!(judged(minimum - 1), [(s1, "minimum_due")], "{balance}, {fee}");
            }
        }
    }
}

// @spec NC-GYM-CARD-RULES-INV-013, NC-GYM-CARD-RULES-INV-005, NC-GYM-CARD-RULES-INV-018, NC-GYM-CARD-PROOF-174
#[test]
fn v13_leaves_the_fee_bytes_out_at_version_3_and_v5_and_v18_name_the_field() {
    for run in runs(&fee_case("F0")) {
        let (c, last) = (&run.constants, &run.images[run.last()]);
        let kinds: [(u32, Vec<usize>); 2] =
            [(c.ledger(0), (28..32).chain(40..48).chain([57]).chain(60..64).collect()), (c.statement(0, 1), (56..64).collect())];
        for (slot, reserved) in kinds {
            for byte in 0..64 {
                let changed = run.with(run.last(), &[(slot, F(byte, 1), run.get(last, slot, F(byte, 1)) ^ 0x80)]);
                let expected: &[(u32, &str)] = if reserved.contains(&byte) { &[(slot, "reserved")] } else { &[] };
                assert_eq!(of(&run.alone(&changed), 13), expected, "slot {slot} byte {byte}");
            }
        }
        // At the first barrier no statement is cut.
        let uncut = c.statement(0, 0);
        assert_eq!(broken(&run.alone(&run.with(0, &[(uncut, stmt::FEE, 1)]))), [("V5".to_owned(), uncut, "late_fee", "0".to_owned(), "1".to_owned())]);
        let cut = c.statement(0, 1);
        assert_eq!(of(&run.judge(&run.with(run.last(), &[(cut, stmt::FEE, 9)]), Some(last)), 18), [(cut, "late_fee")]);
    }
}

// ---- versions 1 and 2 ----------------------------------------------------------------------------

// @spec NC-GYM-CARD-PROOF-1057, NC-GYM-CARD-RULES-INV-038
#[test]
fn below_version_3_neither_v24_nor_v25_is_evaluated_or_skipped() {
    for version in [1, 2] {
        let run = fee_case("F0").at_version(version).run();
        for (image, previous) in run.images.iter().skip(1).zip(&run.images) {
            for report in [run.judge(image, Some(previous)), run.alone(image)] {
                assert_eq!(broken(&report), [], "version {version}");
                let (evaluated, skipped) = names(&report);
                assert!([24, 25].iter().all(|&n| !evaluated.contains(&v(n)) && !skipped.contains(&v(n))), "version {version}");
            }
        }
    }
}

// @spec NC-GYM-CARD-PROOF-1058, NC-GYM-CARD-PROOF-1059, NC-GYM-CARD-RULES-INV-038
#[test]
fn at_version_2_a_fee_byte_breaks_v13_alone_and_is_named_as_reserved() {
    let run = fee_case("F0").at_version(2).run();
    let c = &run.constants;
    for (slot, bytes) in [(c.ledger(0), [58, 59]), (c.ledger(1), [58, 59]), (c.statement(0, 0), [42, 43]), (c.statement(0, 2), [42, 43])] {
        for byte in bytes {
            let image = run.with(run.last(), &[(slot, F(byte, 1), 1)]);
            let expected = [("V13".to_owned(), slot, "reserved", "0".to_owned(), format!("0x01 at byte {byte}"))];
            assert_eq!(broken(&run.judge(&image, None)), expected);
            assert_eq!(broken(&run.alone(&image)), expected);
        }
    }
    // V5 and V18 call them reserved as well.
    let (uncut, cut) = (c.statement(0, 0), c.statement(0, 1));
    assert_eq!(of(&run.alone(&run.with(0, &[(uncut, stmt::FEE, 1)])), 5), [(uncut, "reserved")]);
    let last = &run.images[run.last()];
    assert_eq!(of(&run.judge(&run.with(run.last(), &[(cut, stmt::FEE, 1)]), Some(last)), 18), [(cut, "reserved")]);
}

// ---- the command ---------------------------------------------------------------------------------

// @spec NC-GYM-CARD-PROOF-1059, NC-GYM-CARD-PROOF-1057
#[test]
fn check_and_compare_name_a_fee_byte_of_a_version_2_run_as_a_reserved_one() {
    let d = scratch("reserved-fee").join("run");
    fee_case("F0").at_version(2).write(&d);
    ends(&card(&["run", "--dir", s(&d)]), 0);
    let newest = newest(&d);
    let (h, slots) = read(&newest);
    let epoch = h.epoch_id.to_string();
    // LEDGER of account 0 and `statement(0, 1)`.
    for (slot, kind, bytes) in [(3, "LEDGER", [58, 59]), (6, "STATEMENT", [42, 43])] {
        for byte in bytes {
            let mut changed = slots.clone();
            changed[slot * 64 + byte] = 1;
            write(&newest, &h, PROFILE, &changed);
            let o = card(&["check", s(&d), "--epoch", &epoch]);
            ends(&o, 1);
            let reserved = format!("epoch {epoch}, slot {slot}, field reserved: ");
            let err = String::from_utf8_lossy(&o.stderr).into_owned();
            let failed: Vec<&str> = err.lines().filter_map(|l| l.strip_prefix("failed: ")).collect();
            assert!(!failed.is_empty() && failed.iter().all(|l| l.contains(&reserved)), "{err}");
            assert!(failed.contains(&format!("V13: {reserved}expected 0, found 0x01 at byte {byte}").as_str()), "{err}");
            assert!([24, 25].iter().all(|n| !text(&o).contains(&format!("V{n}"))), "{}", text(&o));
            let o = card(&["compare", s(&d)]);
            ends(&o, 1);
            let out = stdout(&o);
            let lines: Vec<&str> = out.lines().skip_while(|l| !l.starts_with(&format!("epoch {epoch} "))).collect();
            assert!(lines.len() > 3 && lines[0].contains(&format!("slot {slot}, {kind}, account 0")), "{out}");
            assert_eq!(lines[1..4], [&format!("field      reserved   bytes {byte}..{}", byte + 1), "engine     1", "oracle     0"], "{out}");
        }
    }
}

/// `run --check-invariants` and `check` over the world `fees`, whose stream comes from the generator and whose images come
/// from the pipeline.
// @spec NC-GYM-CARD-PROOF-1056, NC-GYM-CARD-PROOF-174, NC-GYM-CARD-PROOF-586, NC-GYM-CARD-PROOF-587, NC-GYM-CARD-PROOF-589, NC-GYM-CARD-PROOF-591
// @spec NC-GYM-CARD-PROOF-644, NC-GYM-CARD-PROOF-188, NC-GYM-CARD-PROOF-1060
#[test]
fn check_judges_a_version_3_run_by_v1_to_v25_and_an_image_alone_by_those_that_need_no_other_file() {
    let d = scratch("fees").join("run");
    std::fs::create_dir(&d).unwrap();
    generate(&WorldParams::fees(), &d).unwrap();
    let o = card(&["run", "--dir", s(&d), "--keep-images", "all", "--check-invariants"]);
    ends(&o, 0);
    // Only what compares two images is missing, and only at the first barrier.
    let skipped = stdout(&o).lines().find(|l| l.starts_with("skipped")).map(str::to_owned);
    let one_less = 365;
    assert_eq!(skipped, Some(format!("skipped    V18 (evaluated at {one_less}), V23 (evaluated at {one_less})")), "{}", text(&o));

    let o = card(&["check", s(&d)]);
    ends(&o, 0);
    let evaluated = names_in(&stdout(&o), "evaluated");
    assert!((1..=25).all(|n| evaluated.contains(&format!("V{n}"))), "{}", text(&o));
    let newest = newest(&d);
    let o = check_image(&d, &newest, &[]);
    ends(&o, 0);
    let (evaluated, skipped) = (names_in(&stdout(&o), "evaluated"), names_in(&stdout(&o), "skipped"));
    for n in 1..=25 {
        let (name, alone) = (format!("V{n}"), n <= 13 || [19, 20, 24, 25].contains(&n));
        assert_eq!((evaluated.contains(&name), skipped.contains(&name)), (alone, !alone), "{name}: {}", text(&o));
    }
    // One cent more on a ledger that holds a fee.
    let (h, mut slots) = read(&newest);
    let accounts = 48;
    let ledger = (1 + accounts..1 + 2 * accounts).find(|l| slots[l * 64 + 58..l * 64 + 60] != [0, 0]).expect("somebody has a fee in the open cycle");
    slots[ledger * 64 + 58] ^= 1;
    write(&newest, &h, PROFILE, &slots);
    let o = check_image(&d, &newest, &[]);
    ends(&o, 1);
    assert!(text(&o).contains(&format!("failed: V25: epoch {}, slot {ledger}, field cycle_late_fee: expected ", h.epoch_id)), "{}", text(&o));
}

/// The lives of a kill run judge every epoch of a version 3 run between them, and nothing is left undone.
// @spec NC-GYM-CARD-PROOF-196, NC-GYM-CARD-PROOF-194
#[test]
fn a_kill_run_over_fees_checks_every_epoch_and_exits_0() {
    let d = scratch("fees-killed").join("run");
    let o = card(&["run", "--fixture", "fees", "--dir", s(&d), "--check-invariants", "--kill-seed", "7", "--kills", "5"]);
    ends(&o, 0);
    assert!(stdout(&o).lines().any(|l| l == "checked    366 of 366 epochs"), "{}", text(&o));
    assert!(!text(&o).contains("not done"), "{}", text(&o));
}

// ---- the fixtures ----

// @spec NC-GYM-CARD-PROOF-1063, NC-GYM-CARD-PROOF-1056, NC-GYM-CARD-PROOF-586, NC-GYM-CARD-PROOF-587, NC-GYM-CARD-PROOF-589, NC-GYM-CARD-PROOF-644, NC-GYM-CARD-PROOF-676
#[test]
fn the_suite_invariants_evaluates_v1_to_v25_at_every_barrier_of_the_fee_fixtures() {
    for (id, barriers) in [("fees", 366), ("hostile-fees", 364)] {
        let context = SuiteContext { scale: Scale::Fast, binary: EXE.into(), scratch: scratch(&format!("suite-{id}")), case: Some(id.to_owned()) };
        let report = invariants(&context).unwrap();
        assert!(report.passed(), "{}", report.render());
        let count = |name: &str| report.assertions.get(&format!("{id}: {name}")).map_or(0, |a| a.evaluated);
        for name in (1..=13).chain([17, 19, 20, 22, 24, 25]).map(|n| format!("V{n}")).chain(["INV-029".into()]) {
            assert_eq!(count(&name), barriers, "{id}: {name}");
        }
        assert_eq!((count("V18"), count("V23")), (barriers - 1, barriers - 1), "{id}");
        assert_eq!(count("image judged"), barriers, "{id}: an image that no invariant judged");
        let clean = count("V14");
        assert!(if id == "fees" { clean == barriers } else { clean > 300 && clean < barriers }, "{id}: {clean}");
        assert_eq!([count("V15"), count("V16"), count("V21")], [clean; 3], "{id}");
    }
}

/// A finished run of a fixture with every image kept, and its epochs.
pub fn whole_run(fixture: &str, name: &str) -> (PathBuf, Vec<u64>) {
    let d = scratch(name).join("run");
    ends(&card(&["run", "--fixture", fixture, "--dir", s(&d), "--keep-images", "all"]), 0);
    let files = std::fs::read_dir(d.join("images")).unwrap().map(|e| e.unwrap().file_name().into_string().unwrap());
    let mut epochs: Vec<u64> = files.map(|f| f.strip_prefix("epoch-").unwrap().strip_suffix(".img").unwrap().parse().unwrap()).collect();
    epochs.sort_unstable();
    (d, epochs)
}

/// Between the run and the judgement of the suite an image of the run is replaced by one with a fee one cent higher.
// @spec NC-GYM-CARD-PROOF-1064
#[test]
fn a_fee_one_cent_higher_in_an_image_of_fees_fails_the_suite_invariants() {
    use std::os::unix::fs::PermissionsExt;
    let (d, epochs) = whole_run("fees", "suite-one-cent");
    let c = nc_gym_card::run::run_constants(&nc_gym_card::world::Manifest::read(&d.join("ingress.manifest")).unwrap()).unwrap();
    let fee = |slots: &[u8], a: u32| u16::from_le_bytes(slots[c.ledger(a) as usize * 64 + 58..][..2].try_into().unwrap());
    let mut charged = epochs.iter().flat_map(|&epoch| {
        let (h, slots) = read(&kept(&d, epoch));
        (0..c.accounts()).filter(|&a| fee(&slots, a) > 0).map(|a| (epoch, a, h, slots.clone())).collect::<Vec<_>>()
    });
    let (epoch, account, h, mut slots) = charged.next().expect("an account that is charged");
    let more = fee(&slots, account) + 1;
    slots[c.ledger(account) as usize * 64 + 58..][..2].copy_from_slice(&more.to_le_bytes());
    let changed = d.with_file_name("changed.img");
    write(&changed, &h, PROFILE, &slots);
    // The suite calls `run --fixture fees --dir DIR --keep-images all`.
    let script = d.with_file_name("card-year.sh");
    let text = format!("#!/bin/bash\n'{EXE}' \"$@\" || exit\ncp '{}' \"$5/images/epoch-{epoch}.img\"\n", changed.display());
    std::fs::write(&script, text).unwrap();
    std::fs::set_permissions(&script, std::fs::Permissions::from_mode(0o755)).unwrap();
    let report = invariants(&SuiteContext { scale: Scale::Fast, binary: script, scratch: d.with_file_name("suite"), case: Some("fees".into()) }).unwrap();
    assert!(!report.passed() && report.cases_failed == 1, "{}", report.render());
    assert_eq!(report.assertions["fees: V25"].failed, 1, "{}", report.render());
    let (at, found) = (format!("epoch {epoch}, slot {}, field cycle_late_fee", c.ledger(account)), format!("found {more}"));
    assert!(report.failures.iter().any(|f| f.contains("V25: ") && f.contains(&at) && f.contains(&found)), "{:?}", report.failures);
}

/// At the last barrier, in a slot with owed numbers and in one without.
// @spec NC-GYM-CARD-PROOF-1175, NC-GYM-CARD-PROOF-1173
#[test]
fn each_owed_bit_turned_over_in_an_image_of_hostile_fees_breaks_v22_alone() {
    let (d, epochs) = whole_run("hostile-fees", "owed-bits");
    let last = *epochs.last().unwrap();
    let c = nc_gym_card::run::run_constants(&nc_gym_card::world::Manifest::read(&d.join("ingress.manifest")).unwrap()).unwrap();
    // The file that `check` reads the newest epoch from.
    let image = newest(&d);
    let (h, slots) = read(&image);
    ends(&card(&["check", s(&d), "--epoch", &last.to_string()]), 0);
    let owed = |a: u32| slots[c.ledger(a) as usize * 64 + 37] >> 3;
    let of = |wanted: &dyn Fn(u32) -> bool| (0..c.accounts()).find(|&a| wanted(a)).expect("an account of this kind");
    for account in [of(&|a| owed(a) != 0), of(&|a| owed(a) == 0)] {
        let slot = c.ledger(account) as usize;
        for bit in 0..5 {
            let mut changed = slots.clone();
            changed[slot * 64 + 37] ^= 8 << bit;
            write(&image, &h, PROFILE, &changed);
            let o = card(&["check", s(&d), "--epoch", &last.to_string()]);
            ends(&o, 1);
            let err = String::from_utf8_lossy(&o.stderr).into_owned();
            let failed: Vec<&str> = err.lines().filter_map(|l| l.strip_prefix("failed: ")).collect();
            let right = owed(account);
            let only = format!("V22: epoch {last}, slot {slot}, field payments_owed: expected {right}, found {}", right ^ 1 << bit);
            assert_eq!(failed, [only.as_str()], "account {account}, bit {bit}");
        }
    }
}
