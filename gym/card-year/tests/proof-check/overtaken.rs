// lane: proof-check
//! V21, V22 and V23 over the cases of overtaken payments of `rules-design.md` §10.4. The tables are the oracle's; which
//! payments are taken, the owed numbers and every changed value are typed in from the page or worked out here.

use crate::late_fees::runs;
use crate::version_3::*;
use nc_gym_card::proof::check::{CheckReport, Invariant};

fn broken(report: &CheckReport) -> Vec<(String, u32, &'static str, String, String)> {
    report.violations.iter().map(|x| (x.invariant.name(), x.slot, x.field, x.expected.clone(), x.found.clone())).collect()
}
fn broke(name: &str, slot: u32, field: &'static str, expected: i64, found: i64) -> (String, u32, &'static str, String, String) {
    (name.to_owned(), slot, field, expected.to_string(), found.to_string())
}
/// `payments_owed` of an image, by the bytes.
fn owed(run: &Run, image: &nc_gym_card::proof::image::Image) -> i64 {
    run.get(image, run.constants.ledger(0), ledger::PAYMENTS) >> 43
}

// @spec NC-GYM-CARD-PROOF-1171, NC-GYM-CARD-PROOF-589, NC-GYM-CARD-PROOF-590, NC-GYM-CARD-RULES-INV-033
#[test]
fn the_payments_taken_are_those_the_page_names() {
    for t in overtaken_cases() {
        for run in runs(&t.case) {
            let got: Vec<_> = run.notes.payments.iter().map(|p| (p.account, p.number, p.amount, p.taken)).collect();
            let want: Vec<_> = t.case.payments.iter().zip(&t.after).map(|(p, after)| (p.0, p.2, p.3, after.0)).collect();
            assert_eq!(got, want, "{}", t.name);
        }
    }
    // At version 2 only a number above all before it: of 0, 2, 5, 1, 4, 3 the first three.
    let two = overtaken_case("T5").at_version(2).run();
    assert_eq!(two.notes.payments.iter().map(|p| p.taken).collect::<Vec<_>>(), [true, true, true, false, false, false]);
}

/// The reach is counted from the highest number, and a number that has come is not taken again, whatever became of it.
// @spec NC-GYM-CARD-PROOF-1171, NC-GYM-CARD-RULES-INV-033
#[test]
fn a_number_is_taken_once_and_within_five_of_the_highest() {
    let rows: [(&[u16], &[bool]); 11] = [
        (&[5, 0, 0], &[true, true, false]),
        (&[6, 0], &[true, false]),
        // 1 is taken out of turn; the highest stays 6, so 2 is four below it.
        (&[6, 1, 2, 0], &[true, true, true, false]),
        // The highest before 4 is 9.
        (&[4, 9, 4, 8], &[true, true, false, true]),
        (&[0, 0, 1], &[true, false, true]),
        // Far behind: a distance of which only some bits are read would be taken. 32,770 is 2 in every width below 16 bits.
        (&[8, 0], &[true, false]),
        (&[10, 0], &[true, false]),
        (&[18, 0], &[true, false]),
        (&[258, 0], &[true, false]),
        (&[32_770, 0], &[true, false]),
        (&[65_534, 0], &[true, false]),
    ];
    for (numbers, taken) in rows {
        let mut case = bought(60, 600_000);
        case.payments = (0..).zip(numbers).map(|(minute, &n)| (0, (2028, 1, 10, 12, minute, 0), n, 100)).collect();
        for run in runs(&case) {
            assert_eq!(run.notes.payments.iter().map(|p| p.taken).collect::<Vec<_>>(), taken, "{numbers:?}");
            assert_eq!(broken(&run.judge(&run.images[run.last()], None)), [], "{numbers:?}");
        }
    }
    // Each account counts by itself.
    let mut case = bought(60, 600_000);
    case.purchases.push((1, JAN_1, 0, 600_000));
    case.payments = vec![(0, (2028, 1, 10, 12, 0, 0), 9, 100), (1, (2028, 1, 10, 12, 1, 0), 0, 100), (1, (2028, 1, 10, 12, 2, 0), 9, 100), (0, (2028, 1, 10, 12, 3, 0), 0, 100)];
    for run in runs(&case) {
        assert_eq!(run.notes.payments.iter().map(|p| p.taken).collect::<Vec<_>>(), [true, true, true, false]);
        assert_eq!(broken(&run.judge(&run.images[run.last()], None)), []);
    }
}

/// Whether a payment out of turn is taken does not depend on its amount, up to the largest there is.
// @spec NC-GYM-CARD-PROOF-1171, NC-GYM-CARD-PROOF-590, NC-GYM-CARD-RULES-INV-033
#[test]
fn a_large_payment_out_of_turn_is_taken_like_a_small_one() {
    // The amount and `posted_balance` at the end. 32,001 pays the minimum of S0 and leaves 567,899, whose minimum is
    // missed on 24 February: a first fee of 3,000. The others leave a credit balance.
    for (amount, posted) in [(32_001, 570_899), (1_000_000, -400_100), (99_999_999, -99_400_099)] {
        let mut case = bought(60, 600_000);
        case.payments = vec![(0, (2028, 1, 10, 12, 0, 0), 1, 100), (0, (2028, 1, 10, 12, 1, 0), 0, amount)];
        for run in runs(&case) {
            assert_eq!(run.notes.payments.iter().map(|p| (p.amount, p.taken)).collect::<Vec<_>>(), [(100, true), (amount, true)]);
            for image in &run.images {
                assert_eq!(broken(&run.judge(image, None)), [], "{amount}, epoch {}", image.header.epoch_id);
            }
            assert_eq!(run.get(&run.images[run.last()], run.constants.ledger(0), ledger::POSTED), posted, "{amount}");
        }
    }
}

// @spec NC-GYM-CARD-PROOF-174, NC-GYM-CARD-PROOF-587, NC-GYM-CARD-PROOF-588, NC-GYM-CARD-PROOF-589, NC-GYM-CARD-PROOF-644, NC-GYM-CARD-PROOF-1056
// @spec NC-GYM-CARD-PROOF-1171, NC-GYM-CARD-RULES-INV-032, NC-GYM-CARD-RULES-INV-019
#[test]
fn every_invariant_holds_at_every_barrier_of_the_cases_of_overtaken_payments() {
    for t in overtaken_cases() {
        for run in runs(&t.case) {
            for (i, image) in run.images.iter().enumerate() {
                let report = run.judge(image, i.checked_sub(1).map(|p| &run.images[p]));
                assert_eq!(broken(&report), [], "{}, epoch {}", t.name, i + 1);
                // T8 has the one barrier with a payment that waits: that of 11 January.
                let clean = !(t.name == "T8" && i == 10);
                let named = |n| (report.evaluated.contains(&Invariant::V(n)), report.skipped.iter().any(|s| s.0 == Invariant::V(n)));
                for (n, evaluated) in [(21, clean), (22, true), (23, i > 0), (24, true), (25, true)] {
                    assert_eq!(named(n), (evaluated, !evaluated), "{}, epoch {}, V{n}", t.name, i + 1);
                }
            }
            let (l, last) = (run.constants.ledger(0), &run.images[run.last()]);
            let got = [owed(&run, last), run.get(last, l, ledger::NEXT), run.get(last, l, ledger::PAST_DUE), run.get(last, l, ledger::CYCLE_FEE), run.get(last, l, ledger::POSTED)];
            assert_eq!(got, t.end, "{}: the table is not that of the page", t.name);
        }
    }
}

/// T4 has a payment a day, so each barrier from 11 January on shows the owed number one place further.
// @spec NC-GYM-CARD-PROOF-1171, NC-GYM-CARD-PROOF-1173, NC-GYM-CARD-PROOF-201, NC-GYM-CARD-RULES-INV-033
#[test]
fn v22_expects_the_owed_numbers_of_the_payments_before_the_barrier() {
    for run in runs(&overtaken_case("T4")) {
        let l = run.constants.ledger(0);
        for (day, right) in [(10, 0), (11, 0), (12, 1), (13, 2), (14, 4), (15, 8), (16, 16), (17, 0)] {
            let at = run.at(2028, 1, day);
            for bit in 0..5 {
                let wrong = right ^ 1 << bit;
                let report = run.judge(&run.with(at, &[(l, ledger::PAYMENTS, wrong * OWED_1)]), None);
                assert_eq!(broken(&report), [broke("V22", l, "payments_owed", right, wrong)], "{day} January, bit {bit}");
            }
        }
    }
}

/// For each case the value of the page after its last payment, and every other value of the five bits in its place.
// @spec NC-GYM-CARD-PROOF-1172, NC-GYM-CARD-PROOF-1173, NC-GYM-CARD-PROOF-1171
#[test]
fn what_v22_expects_of_payments_owed_does_not_depend_on_what_the_image_holds() {
    for t in overtaken_cases() {
        for run in runs(&t.case) {
            let (l, right) = (run.constants.ledger(0), t.after.last().unwrap().1);
            // Every payment of these cases stands before the barrier of 26 January.
            let at = run.at(2028, 1, 26);
            for found in 0..32 {
                let report = run.judge(&run.with(at, &[(l, ledger::PAYMENTS, found * OWED_1)]), None);
                let expected = if found == right { vec![] } else { vec![broke("V22", l, "payments_owed", right, found)] };
                assert_eq!(broken(&report), expected, "{}, {found}", t.name);
            }
        }
    }
}

// @spec NC-GYM-CARD-PROOF-1174, NC-GYM-CARD-PROOF-587, NC-GYM-CARD-PROOF-201, NC-GYM-CARD-RULES-INV-032
#[test]
fn v21_reads_the_43_bits_of_the_sum_and_not_the_owed_numbers() {
    for run in runs(&overtaken_case("T3b")) {
        let (l, at) = (run.constants.ledger(0), run.at(2028, 1, 11));
        let of_21 = |value: i64| {
            let report = run.judge(&run.with(at, &[(l, ledger::PAYMENTS, value)]), None);
            assert!(report.evaluated.contains(&Invariant::V(21)));
            broken(&report).into_iter().filter(|x| x.0 == "V21").collect::<Vec<_>>()
        };
        assert_eq!(owed(&run, &run.images[at]), 31);
        for owed in 0..32 {
            assert_eq!(of_21(owed * OWED_1), [], "{owed}");
        }
        for window in [1, 1 << 42] {
            assert_eq!(of_21(31 * OWED_1 + window), [broke("V21", l, "payments_window", 0, window)]);
        }
    }
}

/// At version 2 the six bytes are one sum, and nobody knows the name `payments_owed`.
// @spec NC-GYM-CARD-PROOF-587, NC-GYM-CARD-PROOF-589, NC-GYM-CARD-PROOF-1057
#[test]
fn at_version_2_the_five_bits_belong_to_the_sum_that_waits() {
    let run = overtaken_case("T5").at_version(2).run();
    let (l, at) = (run.constants.ledger(0), run.at(2028, 1, 11));
    assert_eq!(broken(&run.judge(&run.images[at], None)), []);
    let report = run.judge(&run.with(at, &[(l, ledger::PAYMENTS, OWED_1)]), None);
    assert_eq!(broken(&report), [broke("V21", l, "payments_window", 0, OWED_1), broke("V22", l, "payments_window", 0, OWED_1)]);
}

/// A program that ignores a payment out of turn: its amount is credited nowhere and its number still owed. The
/// barrier is that of 11 January, before the due test of 24 January and the close of 1 February.
// @spec NC-GYM-CARD-PROOF-1176, NC-GYM-CARD-PROOF-1171, NC-GYM-CARD-PROOF-1173, NC-GYM-CARD-RULES-INV-033
#[test]
fn an_ignored_payment_out_of_turn_breaks_v22_and_no_other_invariant() {
    // Case, the cents ignored, what is credited without them, and `payments_owed` as it should be and with the bit.
    let rows = [
        ("T1", 6_000, 1_000, 0, 1),
        // 1, 4 and 3 are 4, 1 and 2 below 5.
        ("T5", 8_000, 55_000, 0, 8),
        ("T5", 16_000, 47_000, 0, 1),
        ("T5", 32_000, 31_000, 0, 2),
        // 5 beside 4, 3 and 2.
        ("T2", 2_000, 5_000, 14, 15),
        ("T12", 1_000, 3_500, 28, 29),
    ];
    for (name, ignored, left, right, still) in rows {
        for run in runs(&overtaken_case(name)) {
            let (l, at) = (run.constants.ledger(0), run.at(2028, 1, 11));
            assert_eq!(run.get(&run.images[at], l, ledger::CYCLE_PAYMENTS), left + ignored, "{name}");
            let image = run.moved(at, 0, ignored, &[(l, ledger::CYCLE_PAYMENTS, left), (l, ledger::PAYMENTS, still * OWED_1)]);
            let mut got = broken(&run.judge(&image, None));
            got.sort_by_key(|x| x.2);
            assert_eq!(got, [broke("V22", l, "payments_owed", right, still), broke("V22", l, "payments_window", ignored, 0)], "{name}, {ignored}");
        }
    }
}

/// The other way round: a payment that is lost or a repeat, and that a program credited all the same.
// @spec NC-GYM-CARD-PROOF-1171, NC-GYM-CARD-PROOF-589
#[test]
fn a_lost_payment_or_a_repeat_that_was_credited_breaks_v22_and_no_other_invariant() {
    for (name, cents, credited) in [
        ("T2", 8_000, 7_000),
        ("T3b", 4_000, 3_000),
        ("T10", 9_000, 7_000),
        // Seven behind, nine behind, and both.
        ("T13", 2_000, 1_000),
        ("T13", 4_000, 1_000),
        ("T13", 6_000, 1_000),
    ] {
        for run in runs(&overtaken_case(name)) {
            let (l, at) = (run.constants.ledger(0), run.at(2028, 1, 11));
            assert_eq!(run.get(&run.images[at], l, ledger::CYCLE_PAYMENTS), credited, "{name}");
            let image = run.moved(at, 0, -cents, &[(l, ledger::CYCLE_PAYMENTS, credited + cents)]);
            assert_eq!(broken(&run.judge(&image, None)), [broke("V22", l, "payments_window", -cents, 0)], "{name}");
        }
    }
}

/// `payment_next` is one more than the highest number, whichever payment came last.
// @spec NC-GYM-CARD-PROOF-589, NC-GYM-CARD-RULES-INV-033
#[test]
fn v22_expects_payment_next_above_the_highest_number_and_not_above_the_last_one() {
    for run in runs(&overtaken_case("T1")) {
        let (l, at) = (run.constants.ledger(0), run.at(2028, 1, 11));
        let report = run.judge(&run.with(at, &[(l, ledger::NEXT, 1)]), None);
        assert_eq!(broken(&report), [broke("V22", l, "payment_next", 2, 1)]);
    }
}

/// T6b from 25 January 01:00 on: 7,000 have been credited and the minimum of 6,000 is there, a second late. A table
/// without mark and fee is then right by itself.
// @spec NC-GYM-CARD-PROOF-644, NC-GYM-CARD-PROOF-201, NC-GYM-CARD-RULES-INV-034
#[test]
fn a_mark_lost_with_its_fee_is_found_by_v23_alone_and_a_mark_lost_without_it_by_v25_too() {
    for run in runs(&overtaken_case("T6b")) {
        let (l, at) = (run.constants.ledger(0), run.at(2028, 1, 27));
        let earlier = &run.images[at - 1];
        assert_eq!([ledger::PAST_DUE, ledger::CYCLE_FEE].map(|f| run.get(&run.images[at], l, f)), [1, 3_000]);
        let with_fee = run.moved(at, 0, -3_000, &[(l, ledger::PAST_DUE, 0), (l, ledger::CYCLE_FEE, 0)]);
        assert_eq!(broken(&run.judge(&with_fee, None)), []);
        let lost = ("V23".to_owned(), l, "past_due", "1, as at the earlier barrier of the same cycle".to_owned(), "0".to_owned());
        assert_eq!(broken(&run.judge(&with_fee, Some(earlier))), [lost.clone()]);
        let alone = run.with(at, &[(l, ledger::PAST_DUE, 0)]);
        assert_eq!(broken(&run.judge(&alone, Some(earlier))), [lost, broke("V25", l, "cycle_late_fee", 0, 3_000)]);
    }
}
