// lane: proof-check
//! The checker at the rules versions 4 and 5, over tables in which holds have ended by time. The tables are the oracle's; every value
//! that is planted or required is typed in from `approval-life-examples.md` and `proof-design.md` §9.5 or worked out here.

use crate::streams_of_4::{l1, l5, over_the_new_year, two_months, Case};
use crate::version_3::{Run, F};
use nc_gym_card::proof::check::{check_image, CheckInput, CheckReport, Invariant};
use nc_gym_card::proof::image::Image;

/// Offsets of an APPROVAL slot.
mod appr {
    use super::F;
    pub const REQUEST: F = F(4, 4);
    pub const STATE: F = F(48, 1);
    pub const RESPONSE: F = F(49, 1);
    pub const FLAGS: F = F(50, 1);
    pub const HOLD: F = F(52, 4);
    pub const POSTED: F = F(56, 4);
    pub const SETTLED: F = F(60, 4);
}

fn v(n: u8) -> Invariant {
    Invariant::V(n)
}
/// Invariant, slot, field, expected and found of each violation.
type Broken = (String, u32, &'static str, String, String);
fn broken(report: &CheckReport) -> Vec<Broken> {
    report.violations.iter().map(|x| (x.invariant.name(), x.slot, x.field, x.expected.clone(), x.found.clone())).collect()
}
/// Slot and field of each violation of one invariant.
fn of(report: &CheckReport, n: u8) -> Vec<(u32, &'static str)> {
    report.violations.iter().filter(|x| x.invariant == v(n)).map(|x| (x.slot, x.field)).collect()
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
/// State, response, hold, posted, flags and stored second of an approval.
fn approval(run: &Run, image: &Image, slot: u32) -> [i64; 6] {
    [appr::STATE, appr::RESPONSE, appr::HOLD, appr::POSTED, appr::FLAGS, appr::SETTLED].map(|f| run.get(image, slot, f))
}
/// The stream at the versions 4 and 5. Without a request limit the tables of the two are the same.
fn both(case: Case) -> [Run; 2] {
    [4, 5].map(|version| case.at_version(version).run())
}
fn cases() -> [(&'static str, Case); 4] {
    [("L1", l1()), ("L5", l5()), ("two months", two_months()), ("over the new year", over_the_new_year())]
}

// ---- every barrier of correct runs ---------------------------------------------------------------

/// The values of L1 and L5 are those of the page, so the tables that are changed below are the right ones.
// @spec NC-GYM-CARD-RULES-LIFE-027, NC-GYM-CARD-RULES-LIFE-028, NC-GYM-CARD-PROOF-174
#[test]
fn no_invariant_is_broken_where_holds_end_by_time() {
    for (name, case) in cases() {
        for run in both(case) {
            let mut previous = None;
            for image in &run.images {
                assert_eq!(broken(&run.judge(image, previous)), [], "{name}, epoch {}", image.header.epoch_id);
                previous = Some(image);
            }
        }
    }
    for (one, five) in both(l1()).into_iter().zip(both(l5())) {
        for (day, right) in [(2, [1, 1, 30_000, 0, 0, 122_400]), (8, [1, 1, 30_000, 0, 0, 122_400]), (9, [4, 1, 0, 0, 0, 777_600])] {
            assert_eq!(approval(&one, &one.images[one.at(2028, 1, day)], 7), right, "L1, {day} January");
        }
        assert_eq!(approval(&five, &five.images[five.at(2028, 1, 10)], 7), [4, 1, 0, 30_000, 4, 781_200], "L5, 10 January");
    }
}

// ---- V11 and V18 in the form of version 4 --------------------------------------------------------

/// Account 0 of `two_months` has 50,000 approved in slot 11, ended by time and cleared later for 60,000: `OVER_CLEARED` and
/// `AFTER_END`. Slot 9 was cleared in time.
// @spec NC-GYM-CARD-RULES-LIFE-027, NC-GYM-CARD-PROOF-174, NC-GYM-CARD-PROOF-201
#[test]
fn v11_allows_an_over_cleared_approval_to_be_cleared_or_expired() {
    for run in both(two_months()) {
        let last = run.last();
        assert_eq!(approval(&run, &run.images[last], 11)[..5], [4, 1, 0, 60_000, 6]);
        let judged = |changes: &[(u32, F, i64)]| {
            let found = broken(&run.alone(&run.with(last, changes)));
            found.into_iter().filter(|x| x.0 == "V11").map(|x| (x.1, x.2, x.3, x.4)).collect::<Vec<_>>()
        };
        let one = |slot, field, expected: &str, found: &str| vec![(slot, field, expected.to_owned(), found.to_owned())];
        assert_eq!(judged(&[(11, appr::STATE, 2)]), []);
        for state in [0, 1, 3, 5] {
            assert_eq!(judged(&[(11, appr::STATE, state)]), one(11, "state", "2 or 4", &state.to_string()));
        }
        assert_eq!(judged(&[(11, appr::RESPONSE, 2)]), one(11, "response", "1", "2"));
        assert_eq!(judged(&[(11, appr::REQUEST, 60_000)]), one(11, "posted", "more than 60000", "60000"));
        assert_eq!(judged(&[(11, appr::FLAGS, 7)]), one(11, "flags", "NO_APPROVAL clear", "7"));
        // Without the flag nothing is asked.
        assert_eq!(judged(&[(11, appr::FLAGS, 4), (11, appr::REQUEST, 60_000)]), []);
        // A flag on a purchase that was cleared for what was asked, reported by V11 alone.
        let flagged = run.alone(&run.with(last, &[(9, appr::FLAGS, 2)]));
        assert_eq!(broken(&flagged), [("V11".to_owned(), 9, "posted", "more than 400000".to_owned(), "400000".to_owned())]);
    }
}

/// The state 4 does not exist below version 4, so a flag beside it is as wrong as beside any other but 2.
// @spec NC-GYM-CARD-RULES-INV-011
#[test]
fn below_version_4_v11_allows_the_state_cleared_alone() {
    for version in [2, 3] {
        let run = two_months().at_version(version).run();
        let image = run.with(run.last(), &[(11, appr::STATE, 4)]);
        let of_11: Vec<_> = broken(&run.alone(&image)).into_iter().filter(|x| x.0 == "V11").collect();
        assert_eq!(of_11, [("V11".to_owned(), 11, "state", "2".to_owned(), "4".to_owned())], "version {version}");
    }
}

/// Each step from one state to another, in slot 9 of two images one day apart.
// @spec NC-GYM-CARD-RULES-LIFE-028, NC-GYM-CARD-RULES-INV-018, NC-GYM-CARD-PROOF-201
#[test]
fn v18_allows_a_hold_to_end_by_time_from_version_4_on_only() {
    for version in [2, 3, 4, 5] {
        let run = two_months().at_version(version).run();
        let last = run.last();
        for from in 0..=5 {
            for to in 0..=5 {
                let (before, now) = (run.with(last - 1, &[(9, appr::STATE, from)]), run.with(last, &[(9, appr::STATE, to)]));
                let allowed = from == to || matches!((from, to), (0, 1..=3) | (1, 2)) || version >= 4 && matches!((from, to), (0 | 1, 4));
                let expected: &[(u32, &str)] = if allowed { &[] } else { &[(9, "state")] };
                assert_eq!(of(&outside(&run, &now, Some(&before)), 18), expected, "version {version}, {from} to {to}");
            }
        }
    }
}

/// A statement that was cut stays as it is, whichever byte changes; one that was not cut may appear.
// @spec NC-GYM-CARD-RULES-LIFE-028, NC-GYM-CARD-PROOF-201
#[test]
fn v18_reports_any_changed_byte_of_a_cut_statement_from_version_4_on() {
    for run in both(two_months()) {
        let (last, s0) = (run.last(), run.constants.statement(0, 0));
        let before = &run.images[last - 1];
        for byte in 0..64 {
            let value = run.get(before, s0, F(byte, 1));
            let got = of(&outside(&run, &run.with(last, &[(s0, F(byte, 1), value ^ 1)]), Some(before)), 18);
            assert!(got.len() == 1 && got[0].0 == s0, "byte {byte}: {got:?}");
        }
    }
}

// ---- V26 to V30 ----------------------------------------------------------------------------------

const TERM: i64 = 604_800;
const L_HOLDS: F = F(8, 8);
const OTB: F = F(8, 8);

fn one(n: u8, slot: u32, field: &'static str, expected: impl ToString, found: impl ToString) -> Vec<Broken> {
    vec![(format!("V{n}"), slot, field, expected.to_string(), found.to_string())]
}

/// The table of planted expiries of `proof-design.md` §9.5, judged outside a run directory. Slot 7 is the approval.
// @spec NC-GYM-CARD-PROOF-1202, NC-GYM-CARD-PROOF-1201, NC-GYM-CARD-PROOF-1197, NC-GYM-CARD-PROOF-1198
// @spec NC-GYM-CARD-RULES-LIFE-029, NC-GYM-CARD-RULES-LIFE-030, NC-GYM-CARD-RULES-LIFE-031, NC-GYM-CARD-RULES-LIFE-032, NC-GYM-CARD-RULES-LIFE-033, NC-GYM-CARD-RULES-LIFE-034
#[test]
fn each_planted_expiry_breaks_its_own_invariant_and_no_other() {
    use appr::*;
    const LEGS: F = F(0, 1);
    type Fields<'a> = &'a [(F, i64)];
    // Run, day of January, the day of the image before, what is right there, what is planted, and the one violation.
    let rows: [(Case, u8, Option<u8>, Fields, Fields, Vec<Broken>); 8] = [
        (
            l1(),
            9,
            None,
            &[(STATE, 4), (HOLD, 0), (SETTLED, 777_600)],
            &[(STATE, 1), (HOLD, 30_000), (SETTLED, 122_400)],
            // The last closed day ended at second 777,600.
            one(26, 7, "settled_s", "more than 172800", 122_400),
        ),
        (l5(), 10, None, &[(FLAGS, 4)], &[(FLAGS, 0)], one(27, 7, "flags", "AFTER_END set", 0)),
        (l1(), 9, None, &[(FLAGS, 0)], &[(FLAGS, 4)], one(27, 7, "flags", "AFTER_END clear", 4)),
        (l1(), 9, None, &[(RESPONSE, 1)], &[(RESPONSE, 2)], one(28, 7, "response", 1, 2)),
        (l1(), 9, None, &[(LEGS, 1)], &[(LEGS, 0)], one(28, 7, "legs", "bit 0 set", 0)),
        (l5(), 10, None, &[(FLAGS, 4)], &[(FLAGS, 5)], one(28, 7, "flags", "NO_APPROVAL clear", 5)),
        (
            l1(),
            8,
            Some(7),
            &[(STATE, 1), (HOLD, 30_000), (SETTLED, 122_400)],
            &[(STATE, 4), (HOLD, 0), (SETTLED, 691_200)],
            one(29, 7, "settled_s", "at least 727200", 691_200),
        ),
        (l1(), 6, Some(5), &[(SETTLED, 122_400)], &[(SETTLED, 518_400)], one(30, 7, "settled_s", 122_400, 518_400)),
    ];
    for (i, (case, day, before, right, planted, expected)) in rows.into_iter().enumerate() {
        for run in both(case) {
            let at = run.at(2028, 1, day);
            let previous = before.map(|day| &run.images[run.at(2028, 1, day)]);
            for &(f, value) in right {
                assert_eq!(run.get(&run.images[at], 7, f), value, "row {i}");
            }
            assert_eq!(broken(&outside(&run, &run.images[at], previous)), [], "row {i}");
            let of_hold = |fields: Fields| fields.iter().find(|x| x.0 .0 == HOLD.0).map_or(0, |x| x.1);
            let more = of_hold(planted) - of_hold(right);
            let (a, l) = (run.constants.auth(0), run.constants.ledger(0));
            let sums = [(l, L_HOLDS, run.get(&run.images[at], l, L_HOLDS) + more), (a, OTB, run.get(&run.images[at], a, OTB) - more)];
            let changes: Vec<_> = planted.iter().map(|&(f, value)| (7, f, value)).chain(sums).collect();
            let image = run.with(at, &changes);
            assert_eq!(broken(&outside(&run, &image, previous)), expected, "row {i}");
            // The sums are right, so the image breaks no more where the barrier, the egress and the payments are known.
            let of_the_run = broken(&run.judge(&image, previous));
            assert!(of_the_run.iter().all(|x| expected.contains(x) || x.0 == "V17"), "row {i}: {of_the_run:?}");
        }
    }
}

fn names(report: &CheckReport) -> (Vec<Invariant>, Vec<Invariant>) {
    (report.evaluated.clone(), report.skipped.iter().map(|s| s.0).collect())
}

/// What needs one table, what needs a second one, and what needs the stream.
// @spec NC-GYM-CARD-PROOF-1197, NC-GYM-CARD-PROOF-1198, NC-GYM-CARD-PROOF-1200, NC-GYM-CARD-PROOF-174, NC-GYM-CARD-PROOF-175, NC-GYM-CARD-PROOF-545
// @spec NC-GYM-CARD-PROOF-586, NC-GYM-CARD-PROOF-587, NC-GYM-CARD-PROOF-588, NC-GYM-CARD-PROOF-589, NC-GYM-CARD-PROOF-591, NC-GYM-CARD-PROOF-644, NC-GYM-CARD-PROOF-1056
// @spec NC-GYM-CARD-RULES-LIFE-034, NC-GYM-CARD-RULES-LIFE-036, NC-GYM-CARD-RULES-INV-020, NC-GYM-CARD-RULES-INV-021
#[test]
fn the_invariants_of_version_4_are_evaluated_wherever_what_they_read_is_given() {
    for run in both(l5()) {
        let alone: Vec<u8> = (1..=13).chain([19, 20, 24, 25, 26, 27, 28]).collect();
        let between = [18, 23, 29, 30];
        for (i, image) in run.images.iter().enumerate() {
            let previous = i.checked_sub(1).map(|i| &run.images[i]);
            for (report, wanted) in [
                (run.alone(image), alone.clone()),
                (outside(&run, image, previous), if i > 0 { [&alone[..], &between].concat() } else { alone.clone() }),
                // Every barrier of L5 is clean.
                (run.judge(image, previous), (1..=30).filter(|n| i > 0 || !between.contains(n)).collect()),
            ] {
                let (evaluated, skipped) = names(&report);
                for n in 1..=30 {
                    assert_eq!((evaluated.contains(&v(n)), skipped.contains(&v(n))), (wanted.contains(&n), !wanted.contains(&n)), "epoch {}, V{n}", i + 1);
                }
                assert!(evaluated.contains(&Invariant::WindowOrder));
            }
        }
        let reasons = |report: CheckReport| report.skipped.into_iter().filter(|s| [v(29), v(30)].contains(&s.0)).collect::<Vec<_>>();
        assert_eq!(reasons(run.alone(&run.images[5])), [(v(29), "no image of an earlier epoch"), (v(30), "no image of an earlier epoch")]);
    }
}

/// An image that breaks V29 and one that breaks V30 against the day before, judged without it.
// @spec NC-GYM-CARD-RULES-LIFE-036, NC-GYM-CARD-PROOF-1200
#[test]
fn without_an_earlier_table_neither_v29_nor_v30_is_reported() {
    for run in both(l1()) {
        let (at, a, l) = (run.at(2028, 1, 8), run.constants.auth(0), run.constants.ledger(0));
        let ended = run.with(at, &[(7, appr::STATE, 4), (7, appr::HOLD, 0), (7, appr::SETTLED, 691_200), (l, L_HOLDS, 0), (a, OTB, 50_000)]);
        let renewed = run.with(at, &[(7, appr::SETTLED, 518_400)]);
        for (image, n) in [(ended, 29), (renewed, 30)] {
            assert_eq!(broken(&run.judge(&image, None)), []);
            assert_eq!(of(&run.judge(&image, Some(&run.images[at - 1])), n), [(7, "settled_s")]);
        }
    }
}

// @spec NC-GYM-CARD-PROOF-1199, NC-GYM-CARD-RULES-LIFE-035
#[test]
fn below_version_4_none_of_v26_to_v30_is_evaluated_or_skipped() {
    // The payments of the case would be refused at version 1.
    let case = Case { payments: vec![], ..two_months() };
    for version in 1..=3 {
        let run = case.at_version(version).run();
        for (image, previous) in run.images.iter().skip(1).zip(&run.images) {
            for report in [run.judge(image, Some(previous)), run.judge(image, None), run.alone(image)] {
                assert_eq!(broken(&report), [], "version {version}");
                let (evaluated, skipped) = names(&report);
                assert!((26..=30).all(|n| !evaluated.contains(&v(n)) && !skipped.contains(&v(n))), "version {version}");
            }
        }
        // What would break each of them at version 4 breaks none of them here: open for ever, renewed, ended a day after it began.
        let at = run.last() - 1;
        let earlier = run.with(at - 1, &[(12, appr::STATE, 1)]);
        for changes in [vec![(12, appr::SETTLED, 0)], vec![(12, appr::STATE, 4)], vec![(12, appr::FLAGS, 4)]] {
            let report = outside(&run, &run.with(at, &changes), Some(&earlier));
            assert!(report.violations.iter().all(|x| !(26..=30).map(v).any(|n| n == x.invariant)), "version {version}: {:?}", broken(&report));
        }
    }
}

/// The hold of L1 was confirmed at second 122,400, and each barrier stands at the end of a closed day.
// @spec NC-GYM-CARD-RULES-LIFE-029, NC-GYM-CARD-PROOF-1197
#[test]
fn v26_measures_from_the_end_of_the_last_closed_day_with_the_term_of_the_manifest() {
    const LAST_SETTLE: F = F(8, 8);
    const HOUR: i64 = 3_600_000_000_000;
    for run in both(l1()) {
        let at = run.at(2028, 1, 8);
        let judged = |run: &Run, changes: &[(u32, F, i64)]| of(&run.alone(&run.with(at, changes)), 26);
        let late = [(7, "settled_s")];
        // 8 January at 00:00 is second 691,200, so a hold of second 86,400 is exactly as old as the term.
        assert_eq!(judged(&run, &[(7, appr::SETTLED, 86_400)]), late);
        assert_eq!(judged(&run, &[(7, appr::SETTLED, 86_401)]), []);
        // Confirmed after the end of the day: the difference is negative, and no term is over.
        assert_eq!(judged(&run, &[(7, appr::SETTLED, 694_800)]), []);
        assert_eq!(judged(&run, &[(7, appr::SETTLED, i64::from(u32::MAX))]), []);
        // The last step of 8 January closes no day, and the hold of 1 January at 10:00 is over its term by then.
        let midnight = run.get(&run.images[at], 0, LAST_SETTLE);
        assert_eq!(judged(&run, &[(0, LAST_SETTLE, midnight + 23 * HOUR)]), []);
        // Only an open approval has a term.
        for state in [0, 2, 3, 4] {
            assert_eq!(judged(&run, &[(7, appr::STATE, state), (7, appr::SETTLED, 0)]), [], "state {state}");
        }
        // The term is that of the manifest: the hold is 568,800 seconds old, less than seven days and more than six.
        let of_term = |hold_days| {
            let constants = nc_gym_card::wire::RunConstants::new(&nc_gym_card::wire::RunParams { hold_days, ..*run.constants.params() }).unwrap();
            Run { constants, notes: run.notes.clone(), egress: vec![], images: run.images.clone() }
        };
        for (days, expected) in [(1, &late[..]), (6, &late), (7, &[]), (8, &[]), (3_660, &[])] {
            assert_eq!(judged(&of_term(days), &[]), expected, "a term of {days} days");
        }
        // Before the first step the last closed day is that before the range: second 86,400 of a stream that has applied nothing.
        let first = |settled| of(&of_term(1).alone(&run.with(0, &[(0, LAST_SETTLE, 0), (7, appr::STATE, 1), (7, appr::SETTLED, settled)])), 26);
        assert_eq!((first(0), first(1)), (late.to_vec(), vec![]));
    }
}

/// As `run --check-invariants` asks it at every barrier but the first of a life.
// @spec NC-GYM-CARD-PROOF-1197, NC-GYM-CARD-RULES-LIFE-029
#[test]
fn v26_is_judged_beside_an_earlier_image_and_in_a_well_formed_stream() {
    for run in both(l1()) {
        let (at, a, l) = (run.at(2028, 1, 9), run.constants.auth(0), run.constants.ledger(0));
        let open = [(7, appr::STATE, 1), (7, appr::HOLD, 30_000), (7, appr::SETTLED, 122_400), (l, L_HOLDS, 30_000), (a, OTB, 20_000)];
        let image = run.with(at, &open);
        let expected = one(26, 7, "settled_s", "more than 172800", 122_400);
        assert_eq!(broken(&run.judge(&image, Some(&run.images[at - 1]))), expected);
        let report = check_image(&CheckInput { constants: &run.constants, well_formed: true, header: &image.header, slots: &image.slots, clean: None, egress: None, previous: None, notes: None });
        assert_eq!(broken(&report), expected);
    }
}

/// The last step stands a day before the barrier, so a hold whose term ends between the two is still open.
// @spec NC-GYM-CARD-RULES-LIFE-029
#[test]
fn v26_reads_the_last_step_and_not_the_barrier() {
    for run in both(l1()) {
        let at = run.at(2028, 1, 8);
        let image = run.with(at, &[(0, F(8, 8), run.get(&run.images[at], 0, F(8, 8)) - 86_400_000_000_000), (7, appr::SETTLED, 86_400)]);
        assert_eq!(of(&run.alone(&image), 26), []);
    }
}

/// The mark goes with the state and the posting and with nothing else.
// @spec NC-GYM-CARD-RULES-LIFE-030, NC-GYM-CARD-PROOF-1197, NC-GYM-CARD-PROOF-1201
#[test]
fn v27_requires_the_mark_exactly_on_an_expired_approval_with_a_posting() {
    for run in both(l5()) {
        let at = run.at(2028, 1, 10);
        for state in 0..=4 {
            for posted in [0, 1, 30_000] {
                for flags in 0..=7 {
                    let image = run.with(at, &[(7, appr::STATE, state), (7, appr::POSTED, posted), (7, appr::FLAGS, flags)]);
                    let right = (flags & 4 != 0) == (state == 4 && posted != 0);
                    let expected: &[(u32, &str)] = if right { &[] } else { &[(7, "flags")] };
                    assert_eq!(of(&run.alone(&image), 27), expected, "state {state}, posted {posted}, flags {flags}");
                }
            }
        }
    }
}

/// Every combination of right and wrong fields: the first wrong one is named, and once.
// @spec NC-GYM-CARD-RULES-LIFE-031, NC-GYM-CARD-PROOF-1201, NC-GYM-CARD-PROOF-1197
#[test]
fn v28_names_the_first_wrong_field_of_an_expired_approval() {
    for run in both(l5()) {
        let at = run.at(2028, 1, 10);
        // `legs` keeps the bit of the clearing.
        let fields = [("legs", F(0, 1), 2, "bit 0 set"), ("response", appr::RESPONSE, 0, "1"), ("hold", appr::HOLD, 1, "0"), ("flags", appr::FLAGS, 5, "NO_APPROVAL clear")];
        for wrong in 0..16u8 {
            let changes: Vec<_> = (0..).zip(&fields).filter(|(i, _)| wrong >> i & 1 != 0).map(|(_, x)| (7, x.1, x.2)).collect();
            let found: Vec<_> = broken(&run.alone(&run.with(at, &changes))).into_iter().filter(|x| x.0 == "V28").collect();
            let expected = (0..).zip(&fields).find(|(i, _)| wrong >> i & 1 != 0).map(|(_, x)| one(28, 7, x.0, x.3, x.2)).unwrap_or_default();
            assert_eq!(found, expected, "{wrong:04b}");
            // In no other state does V28 ask for anything.
            for state in 0..=3 {
                let image = run.with(at, &[&changes[..], &[(7, appr::STATE, state)]].concat());
                assert_eq!(of(&run.alone(&image), 28), [], "{wrong:04b}, state {state}");
            }
        }
    }
}

/// Slot 7 is `OPEN` with second 122,400 at the earlier barrier.
// @spec NC-GYM-CARD-RULES-LIFE-032, NC-GYM-CARD-RULES-LIFE-033, NC-GYM-CARD-PROOF-1198
#[test]
fn v29_and_v30_compare_the_second_of_an_approval_that_was_open() {
    for run in both(l1()) {
        let (at, earlier) = (run.at(2028, 1, 8), run.at(2028, 1, 7));
        let judged = |from: i64, state: i64, settled: i64| {
            let (before, now) = (run.with(earlier, &[(7, appr::STATE, from)]), run.with(at, &[(7, appr::STATE, state), (7, appr::SETTLED, settled)]));
            let report = outside(&run, &now, Some(&before));
            [29, 30].map(|n| of(&report, n).len())
        };
        let ends = 122_400 + TERM;
        for (state, settled, expected) in [
            (4, ends, [0, 0]),
            (4, ends + 1, [0, 0]),
            (4, ends - 1, [1, 0]),
            // Earlier than it was confirmed, and at the same second.
            (4, 0, [1, 0]),
            (4, 122_400, [1, 0]),
            (1, 122_400, [0, 0]),
            (1, 122_399, [0, 1]),
            (1, 122_401, [0, 1]),
            (1, ends, [0, 1]),
            // A clearing sets the second anew, whenever it comes.
            (2, 126_000, [0, 0]),
        ] {
            assert_eq!(judged(1, state, settled), expected, "OPEN to {state} at {settled}");
        }
        // What was not open before had no term that these two could see.
        for from in [0, 2, 3, 4] {
            assert_eq!([judged(from, 4, 0), judged(from, 1, 0)], [[0, 0]; 2], "from {from}");
        }
        // The term of the manifest counts for V29.
        let six = nc_gym_card::wire::RunConstants::new(&nc_gym_card::wire::RunParams { hold_days: 6, ..*run.constants.params() }).unwrap();
        let six = Run { constants: six, notes: run.notes.clone(), egress: vec![], images: run.images.clone() };
        let now = six.with(at, &[(7, appr::STATE, 4), (7, appr::SETTLED, 122_400 + 6 * 86_400)]);
        assert_eq!(of(&outside(&six, &now, Some(&six.images[earlier])), 29), []);
        assert_eq!(of(&outside(&run, &now, Some(&run.images[earlier])), 29), [(7, "settled_s")]);
    }
}

/// A clearing on the second of the TICK of 10 January stands between that TICK and the CHECKPOINT after it.
// @spec NC-GYM-CARD-PROOF-1197, NC-GYM-CARD-PROOF-588, NC-GYM-CARD-PROOF-175, NC-GYM-CARD-RULES-INV-019
#[test]
fn v26_to_v28_are_evaluated_at_an_unclean_barrier_too() {
    for run in both(Case { clearings: vec![(0, (2028, 1, 10, 0, 0, 0), 0, 30_000)], before_checkpoint: true, ..l1() }) {
        let (at, a, l) = (run.at(2028, 1, 10), run.constants.auth(0), run.constants.ledger(0));
        let earlier = &run.images[at - 1];
        let report = run.judge(&run.images[at], Some(earlier));
        assert_eq!(broken(&report), []);
        let (evaluated, skipped) = names(&report);
        for n in 1..=30 {
            assert_eq!((evaluated.contains(&v(n)), skipped.contains(&v(n))), (![14, 15, 16, 21].contains(&n), [14, 15, 16, 21].contains(&n)), "V{n}");
        }
        let open = [(7, appr::STATE, 1), (7, appr::HOLD, 30_000), (7, appr::SETTLED, 122_400), (l, L_HOLDS, 30_000), (a, OTB, 20_000)];
        assert_eq!(broken(&run.judge(&run.with(at, &open), None)), one(26, 7, "settled_s", "more than 259200", 122_400));
        assert_eq!(broken(&run.judge(&run.with(at, &[(7, appr::FLAGS, 4)]), Some(earlier))), one(27, 7, "flags", "AFTER_END clear", 4));
        assert_eq!(broken(&run.judge(&run.with(at, &[(7, F(0, 1), 2)]), Some(earlier))), one(28, 7, "legs", "bit 0 set", 2));
    }
}

// ---- V1 to V25 and INV-029 from version 4 on ----------------------------------------------------

mod auth {
    use super::F;
    pub const NEXT: F = F(4, 2);
    pub const OTB: F = F(8, 8);
    pub const LOG: F = F(16, 8);
    pub const HOLDS_WINDOW: F = F(28, 4);
}
mod ledger {
    use super::F;
    pub const POSTED: F = F(0, 8);
    pub const HOLDS: F = F(8, 8);
    pub const PURCHASES: F = F(16, 8);
    pub const CLOSED: F = F(24, 2);
    pub const WINDOW: F = F(32, 5);
    pub const OWED: F = F(37, 1);
    pub const NEXT: F = F(38, 2);
    pub const PAYMENTS: F = F(48, 8);
    pub const PAST_DUE: F = F(56, 1);
    pub const FEE: F = F(58, 2);
}
mod stmt {
    use super::F;
    pub const PREVIOUS: F = F(0, 8);
    pub const PURCHASES: F = F(8, 8);
    pub const NEW: F = F(16, 8);
    pub const CLOSING: F = F(24, 4);
    pub const CUT: F = F(28, 4);
    pub const DUE: F = F(32, 4);
    pub const COUNT: F = F(36, 2);
    pub const INDEX: F = F(38, 2);
    pub const STATUS: F = F(40, 1);
    pub const FLAGS: F = F(41, 1);
    pub const FEE: F = F(42, 2);
    pub const MINIMUM: F = F(44, 4);
}

/// Adds these amounts to fields of the image of a barrier.
fn with_more(run: &Run, barrier: usize, more: &[(u32, F, i64)]) -> Image {
    let values: Vec<_> = more.iter().map(|&(slot, f, by)| (slot, f, run.get(&run.images[barrier], slot, f) + by)).collect();
    run.with(barrier, &values)
}

/// `two_months` has two statements per account: AUTH 1, LEDGER 3, statements 5 and 6 and approvals 9 to 12 for account 0; the
/// declined request of account 1 is slot 14, and nobody ever asked for slots 15 and 16. What is planted moves every other
/// sum along, so that one invariant is broken (a reserved byte of a
/// statement that is not cut breaks V5 and V13 by their own words, and is left out): the image is judged as one of its run, every invariant evaluated. A change of
/// a cut statement stands in the image before as well, or V18 would see it.
// @spec NC-GYM-CARD-PROOF-174, NC-GYM-CARD-PROOF-175, NC-GYM-CARD-PROOF-201, NC-GYM-CARD-PROOF-586, NC-GYM-CARD-PROOF-587, NC-GYM-CARD-PROOF-589, NC-GYM-CARD-PROOF-644, NC-GYM-CARD-PROOF-1056
// @spec NC-GYM-CARD-RULES-INV-001, NC-GYM-CARD-RULES-INV-002, NC-GYM-CARD-RULES-INV-003, NC-GYM-CARD-RULES-INV-004, NC-GYM-CARD-RULES-INV-005, NC-GYM-CARD-RULES-INV-006, NC-GYM-CARD-RULES-INV-007
// @spec NC-GYM-CARD-RULES-INV-008, NC-GYM-CARD-RULES-INV-009, NC-GYM-CARD-RULES-INV-010, NC-GYM-CARD-RULES-INV-012, NC-GYM-CARD-RULES-INV-013, NC-GYM-CARD-RULES-INV-014, NC-GYM-CARD-RULES-INV-015
// @spec NC-GYM-CARD-RULES-INV-016, NC-GYM-CARD-RULES-INV-030, NC-GYM-CARD-RULES-INV-031, NC-GYM-CARD-RULES-INV-032, NC-GYM-CARD-RULES-INV-033, NC-GYM-CARD-RULES-INV-036, NC-GYM-CARD-RULES-INV-037
#[test]
fn a_fault_with_its_sums_moved_along_breaks_one_invariant_from_version_4_on() {
    for run in both(two_months()) {
        let last = run.last();
        let (january, february) = (run.at(2028, 1, 20), run.at(2028, 2, 10));
        type More<'a> = &'a [(u32, F, i64)];
        // Barrier, what is added where, and the invariant, slot and field that is broken.
        let rows: [(usize, More, (u8, u32, &str)); 44] = [
            (last, &[(3, ledger::HOLDS, 1), (1, auth::OTB, -1)], (1, 3, "confirmed_holds")),
            (last, &[(3, ledger::POSTED, 1), (3, ledger::PURCHASES, 1), (1, auth::OTB, -1)], (2, 3, "posted_balance")),
            (last, &[(6, stmt::PURCHASES, 1)], (3, 6, "new_balance")),
            (last, &[(6, stmt::PREVIOUS, 1), (6, stmt::PURCHASES, -1)], (3, 6, "previous_balance")),
            (last, &[(6, stmt::INDEX, 1)], (3, 6, "cycle_index")),
            (last, &[(6, stmt::STATUS, 1)], (3, 6, "status")),
            (last, &[(3, ledger::CLOSED, 1)], (3, 3, "cycles_closed")),
            (last, &[(3, ledger::PURCHASES, 1)], (4, 3, "posted_balance")),
            (january, &[(6, stmt::COUNT, 1)], (5, 6, "purchase_count")),
            (february, &[(6, stmt::DUE, 1)], (6, 6, "due_day")),
            (february, &[(6, stmt::CUT, 2)], (6, 6, "due_day")),
            (february, &[(6, stmt::CLOSING, 1)], (6, 6, "closing_day")),
            (last, &[(15, appr::RESPONSE, 2)], (7, 15, "response")),
            (last, &[(12, appr::REQUEST, 1)], (8, 12, "hold")),
            (last, &[(12, appr::HOLD, 1), (3, ledger::HOLDS, 1), (1, auth::OTB, -1)], (8, 12, "hold")),
            (last, &[(12, F(0, 1), -1)], (8, 12, "legs")),
            (last, &[(9, appr::HOLD, 1), (3, ledger::HOLDS, 1), (1, auth::OTB, -1)], (8, 9, "hold")),
            (last, &[(9, F(16, 4), 1)], (9, 9, "posted")),
            (last, &[(14, F(0, 1), -1)], (10, 14, "legs")),
            (last, &[(14, appr::FLAGS, 1)], (10, 14, "posted")),
            (last, &[(9, appr::FLAGS, 2)], (11, 9, "posted")),
            (last, &[(0, F(20, 4), 1)], (12, 0, "days_closed")),
            (last, &[(0, F(32, 1), 1)], (13, 0, "reserved")),
            (last, &[(2, F(6, 1), 1)], (13, 2, "reserved")),
            (last, &[(3, F(28, 1), 1)], (13, 3, "reserved")),
            (last, &[(4, F(57, 1), 1)], (13, 4, "reserved")),
            (last, &[(6, F(56, 1), 1)], (13, 6, "reserved")),
            (last, &[(16, F(51, 1), 1)], (13, 16, "reserved")),
            (last, &[(1, auth::OTB, 1)], (14, 1, "open_to_buy")),
            // An entry that is a decline.
            (last, &[(1, auth::LOG, 2)], (15, 1, "decision_log")),
            (last, &[(1, auth::HOLDS_WINDOW, 1)], (15, 1, "holds_window")),
            (last, &[(2, auth::NEXT, 1)], (15, 2, "window_base")),
            (last, &[(9, F(0, 1), -2)], (16, 9, "posted")),
            (february, &[(6, stmt::MINIMUM, 1)], (19, 6, "minimum_due")),
            (february, &[(3, ledger::PAST_DUE, 2)], (20, 3, "past_due")),
            (last, &[(5, stmt::FLAGS, 1)], (20, 5, "flags")),
            // A mark that nothing earned, with the fee it costs, on an account whose due day has not come.
            (february, &[(3, ledger::PAST_DUE, 1), (3, ledger::FEE, 4_100), (3, ledger::POSTED, 4_100), (1, auth::OTB, -4_100)], (20, 3, "past_due")),
            (last, &[(3, ledger::WINDOW, 1), (3, ledger::PAYMENTS, -1), (3, ledger::POSTED, 1), (1, auth::OTB, -1)], (21, 3, "payments_window")),
            (last, &[(3, ledger::NEXT, 1)], (22, 3, "payment_next")),
            (last, &[(3, ledger::OWED, 8)], (22, 3, "payments_owed")),
            (last, &[(3, ledger::PAYMENTS, 1), (3, ledger::POSTED, -1), (1, auth::OTB, 1)], (22, 3, "payments_window")),
            // The balance of 361,500 becomes 361,499, and its minimum 3,614 + 2,999.
            (
                february,
                &[(6, stmt::FEE, -1), (6, stmt::NEW, -1), (6, stmt::MINIMUM, -2), (3, ledger::POSTED, -1), (1, auth::OTB, 1)],
                (24, 6, "late_fee"),
            ),
            (last, &[(3, ledger::FEE, -1), (3, ledger::POSTED, -1), (1, auth::OTB, 1)], (25, 3, "cycle_late_fee")),
            (last, &[(4, ledger::FEE, 1), (4, ledger::POSTED, 1), (2, auth::OTB, -1)], (25, 4, "cycle_late_fee")),
        ];
        // Version 5 has five more.
        let all = if run.constants.rules_version() == 5 { 36 } else { 31 };
        for (barrier, more, (n, slot, field)) in rows {
            assert_eq!(broken(&run.judge(&run.images[barrier], Some(&run.images[barrier - 1]))), []);
            let report = run.judge(&with_more(&run, barrier, more), Some(&with_more(&run, barrier - 1, more)));
            assert!(report.evaluated.len() == all && report.evaluated.contains(&v(n)), "V{n}: {:?}", report.evaluated);
            let got: Vec<_> = report.violations.iter().map(|x| (x.invariant, x.slot, x.field)).collect();
            assert_eq!(got, [(v(n), slot, field)], "V{n}, {more:?}: {:?}", broken(&report));
        }
    }
}

/// What only a second table, the egress or an unknown barrier shows.
// @spec NC-GYM-CARD-PROOF-184, NC-GYM-CARD-PROOF-545, NC-GYM-CARD-PROOF-644, NC-GYM-CARD-PROOF-201, NC-GYM-CARD-RULES-INV-017, NC-GYM-CARD-RULES-INV-029, NC-GYM-CARD-RULES-INV-034, NC-GYM-CARD-RULES-LIFE-028
#[test]
fn v17_v18_v23_and_inv_029_are_broken_alone_from_version_4_on() {
    for mut run in both(two_months()) {
        let (last, february) = (run.last(), run.at(2028, 2, 10));
        let only = |report: CheckReport| report.violations.iter().map(|x| (x.invariant, x.slot, x.field)).collect::<Vec<_>>();
        // Cleared now and declined the day before.
        assert_eq!(only(run.judge(&run.images[last], Some(&with_more(&run, last - 1, &[(9, appr::STATE, 1)])))), [(v(18), 9, "state")]);
        assert_eq!(only(run.judge(&run.images[last], Some(&with_more(&run, last - 1, &[(6, stmt::COUNT, 1)])))), [(v(18), 6, "purchase_count")]);
        // Not marked now and marked the day before, with no cycle closed in between.
        let marked = with_more(&run, february - 1, &[(3, ledger::PAST_DUE, 1)]);
        assert_eq!(only(run.judge(&run.images[february], Some(&marked))), [(v(23), 3, "past_due")]);
        let window = with_more(&run, last, &[(1, auth::NEXT, -1)]);
        assert_eq!(only(run.alone(&window)), [(Invariant::WindowOrder, 1, "window_next")]);
        // The egress holds one record of each of the five approved requests, slot 9 the first. Its place is taken by the second.
        assert_eq!(run.egress.len(), 5 * 128);
        run.egress.copy_within(128..256, 0);
        assert_eq!(only(run.judge(&run.images[last], Some(&run.images[last - 1]))), [(v(17), 9, "approval_slot"), (v(17), 10, "approval_slot")]);
    }
}

/// Bytes that no program wrote are judged like any others. A multiplicative generator fills the table.
// @spec NC-GYM-CARD-PROOF-174, NC-GYM-CARD-PROOF-1197, NC-GYM-CARD-PROOF-1198
#[test]
fn a_table_of_arbitrary_bytes_is_reported_from_version_4_on_and_never_panics() {
    for run in both(two_months()) {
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
            let (mut image, mut previous) = (noise(&run.images[at]), noise(&run.images[at - 1]));
            // States that exist, so that each branch is entered.
            for slot in 9..17 {
                image.slots[slot * 64 + 48] %= 5;
                previous.slots[slot * 64 + 48] %= 5;
            }
            assert!(run.judge(&image, Some(&previous)).violations.len() > 50);
        }
    }
}
