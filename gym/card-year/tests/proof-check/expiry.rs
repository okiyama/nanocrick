// lane: proof-check
//! The checker at rules version 4, over tables in which holds have ended by time. The tables are the oracle's; every value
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
        payments: None,
    })
}
/// State, response, hold, posted, flags and stored second of an approval.
fn approval(run: &Run, image: &Image, slot: u32) -> [i64; 6] {
    [appr::STATE, appr::RESPONSE, appr::HOLD, appr::POSTED, appr::FLAGS, appr::SETTLED].map(|f| run.get(image, slot, f))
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
        let run = case.run();
        let mut previous = None;
        for image in &run.images {
            assert_eq!(broken(&run.judge(image, previous)), [], "{name}, epoch {}", image.header.epoch_id);
            previous = Some(image);
        }
    }
    let (one, five) = (l1().run(), l5().run());
    for (day, right) in [(2, [1, 1, 30_000, 0, 0, 122_400]), (8, [1, 1, 30_000, 0, 0, 122_400]), (9, [4, 1, 0, 0, 0, 777_600])] {
        assert_eq!(approval(&one, &one.images[one.at(2028, 1, day)], 7), right, "L1, {day} January");
    }
    assert_eq!(approval(&five, &five.images[five.at(2028, 1, 10)], 7), [4, 1, 0, 30_000, 4, 781_200], "L5, 10 January");
}

// ---- V11 and V18 in the form of version 4 --------------------------------------------------------

/// Account 0 of `two_months` has 50,000 approved in slot 11, ended by time and cleared later for 60,000: `OVER_CLEARED` and
/// `AFTER_END`. Slot 9 was cleared in time.
// @spec NC-GYM-CARD-RULES-LIFE-027, NC-GYM-CARD-PROOF-174, NC-GYM-CARD-PROOF-201
#[test]
fn v11_allows_an_over_cleared_approval_to_be_cleared_or_expired() {
    let run = two_months().run();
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

/// The state 4 does not exist below version 4, so a flag beside it is as wrong as beside any other but 2.
// @spec NC-GYM-CARD-RULES-INV-011
#[test]
fn below_version_4_v11_allows_the_state_cleared_alone() {
    let run = two_months().at_version(3).run();
    let image = run.with(run.last(), &[(11, appr::STATE, 4)]);
    let of_11: Vec<_> = broken(&run.alone(&image)).into_iter().filter(|x| x.0 == "V11").collect();
    assert_eq!(of_11, [("V11".to_owned(), 11, "state", "2".to_owned(), "4".to_owned())]);
}

/// Each step from one state to another, in slot 9 of two images one day apart.
// @spec NC-GYM-CARD-RULES-LIFE-028, NC-GYM-CARD-RULES-INV-018, NC-GYM-CARD-PROOF-201
#[test]
fn v18_allows_a_hold_to_end_by_time_at_version_4_only() {
    for version in [3, 4] {
        let run = two_months().at_version(version).run();
        let last = run.last();
        for from in 0..=5 {
            for to in 0..=5 {
                let (before, now) = (run.with(last - 1, &[(9, appr::STATE, from)]), run.with(last, &[(9, appr::STATE, to)]));
                let allowed = from == to || matches!((from, to), (0, 1..=3) | (1, 2)) || version == 4 && matches!((from, to), (0 | 1, 4));
                let expected: &[(u32, &str)] = if allowed { &[] } else { &[(9, "state")] };
                assert_eq!(of(&outside(&run, &now, Some(&before)), 18), expected, "version {version}, {from} to {to}");
            }
        }
    }
}

/// A statement that was cut stays as it is, whichever byte changes; one that was not cut may appear.
// @spec NC-GYM-CARD-RULES-LIFE-028, NC-GYM-CARD-PROOF-201
#[test]
fn v18_reports_any_changed_byte_of_a_cut_statement_at_version_4() {
    let run = two_months().run();
    let (last, s0) = (run.last(), run.constants.statement(0, 0));
    let before = &run.images[last - 1];
    for byte in 0..64 {
        let value = run.get(before, s0, F(byte, 1));
        let got = of(&outside(&run, &run.with(last, &[(s0, F(byte, 1), value ^ 1)]), Some(before)), 18);
        assert!(got.len() == 1 && got[0].0 == s0, "byte {byte}: {got:?}");
    }
}
