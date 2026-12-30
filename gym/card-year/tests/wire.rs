// lane: wire
//! Tests of the module `wire`: constants, dates, the id plan, records and slot layouts
//! (`docs/intent/gym/card-year/rules/rules-design.md` §2 to §4).
//!
//! Offsets, codes and known answers below are typed in from the requirement lines, never taken from the
//! module, and the CRC and the calendar have a second, slower implementation here.

use nanocrick::{StateTable, WireRecord};
use nc_datagen::SplitMix64;
use nc_gym_card::wire::{self, record, *};
use std::ops::Range;

// ---------------------------------------------------------------- helpers

const SLICE: RunParams = RunParams { accounts: 1_000, start_day: 21_184, days: 31, approvals: 256, issuers: 4, rules_version: 1, late_fee_first: 0, late_fee_repeat: 0, hold_days: 0, run_tag: 9 };

/// A plan small enough to write down: A = 3, C = 2 (31 January and 1 February 2028), N = 4, 25 slots.
const SMALL: RunParams = RunParams { accounts: 3, start_day: 21_214, days: 2, approvals: 4, issuers: 2, rules_version: 1, late_fee_first: 0, late_fee_repeat: 0, hold_days: 0, run_tag: 1 };

fn constants(p: RunParams) -> RunConstants {
    RunConstants::new(&p).unwrap_or_else(|e| panic!("{p:?} refused: {e}"))
}

fn refused_name(p: RunParams) -> &'static str {
    match RunConstants::new(&p) {
        Ok(_) => panic!("{p:?} accepted"),
        Err(e) => {
            assert!(e.message.contains(e.name), "message {:?} does not name {}", e.message, e.name);
            e.name
        }
    }
}

/// CRC-32/ISO-HDLC, one bit at a time.
fn slow_crc(bytes: impl IntoIterator<Item = u8>) -> u32 {
    let mut crc = 0xFFFF_FFFFu32;
    for b in bytes {
        crc ^= u32::from(b);
        for _ in 0..8 {
            crc = if crc & 1 == 1 { (crc >> 1) ^ 0xEDB8_8320 } else { crc >> 1 };
        }
    }
    !crc
}

fn slow_record_crc(b: &[u8; 128]) -> u32 {
    slow_crc(b.iter().enumerate().map(|(i, &x)| if (40..44).contains(&i) { 0 } else { x }))
}

fn random_bytes<const L: usize>(g: &mut SplitMix64) -> [u8; L] {
    let mut out = [0u8; L];
    for c in out.chunks_mut(8) {
        let w = g.next().to_le_bytes();
        c.copy_from_slice(&w[..c.len()]);
    }
    out
}

/// The 128 bytes of a record from (offset, little-endian bytes) pairs; everything else is zero.
fn bytes_with(parts: &[(usize, &[u8])]) -> [u8; 128] {
    let mut b = [0u8; 128];
    for (at, v) in parts {
        b[*at..*at + v.len()].copy_from_slice(v);
    }
    b
}

/// The same, with `CRC_PRESENT` and the CRC of the slow implementation.
fn sealed_with(parts: &[(usize, &[u8])]) -> [u8; 128] {
    let mut b = bytes_with(parts);
    b[44] = 1;
    let crc = slow_record_crc(&b);
    b[40..44].copy_from_slice(&crc.to_le_bytes());
    b
}

fn hex(b: &[u8]) -> String {
    b.iter().map(|x| format!("{x:02x}")).collect()
}

fn leap(y: u32) -> bool {
    y % 4 == 0 && (y % 100 != 0 || y % 400 == 0)
}

/// Every day from 1970-01-01 on, by counting: (epoch day, year, month, day of month).
fn calendar(days: u32) -> Vec<(u32, u32, u8, u8)> {
    let (mut y, mut m, mut d) = (1970u32, 1u8, 1u8);
    let mut out = Vec::new();
    for e in 0..days {
        out.push((e, y, m, d));
        let last = match m {
            2 => 28 + u8::from(leap(y)),
            4 | 6 | 9 | 11 => 30,
            _ => 31,
        };
        if d < last {
            d += 1;
        } else if m < 12 {
            (m, d) = (m + 1, 1);
        } else {
            (y, m, d) = (y + 1, 1, 1);
        }
    }
    out
}

/// The last epoch day an accepted run can hold, plus one.
const ALL_DAYS: u32 = 60_000 + 3_660 + 1;

// ---------------------------------------------------------------- run parameters

// @spec NC-GYM-CARD-RULES-WIRE-001
#[test]
fn zero_accounts_are_refused_and_one_is_accepted() {
    assert_eq!(refused_name(RunParams { accounts: 0, ..SLICE }), "A");
    assert_eq!(constants(RunParams { accounts: 1, ..SLICE }).accounts(), 1);
}

// @spec NC-GYM-CARD-RULES-WIRE-002
#[test]
fn a_start_day_outside_1_to_60000_is_refused_and_both_ends_are_accepted() {
    for d in [0, 60_001, u32::MAX] {
        assert_eq!(refused_name(RunParams { start_day: d, ..SLICE }), "START_DAY", "{d}");
    }
    for d in [1, 60_000] {
        assert_eq!(constants(RunParams { start_day: d, ..SLICE }).params().start_day, d);
    }
}

// @spec NC-GYM-CARD-RULES-WIRE-003
#[test]
fn a_number_of_days_outside_1_to_3660_is_refused_and_both_ends_are_accepted() {
    for d in [0, 3_661, u32::MAX] {
        assert_eq!(refused_name(RunParams { days: d, ..SLICE }), "DAYS", "{d}");
    }
    for d in [1, 3_660] {
        assert_eq!(constants(RunParams { days: d, ..SLICE }).params().days, d);
    }
}

// @spec NC-GYM-CARD-RULES-WIRE-004
#[test]
fn a_number_of_approvals_outside_1_to_65535_is_refused_and_both_ends_are_accepted() {
    for n in [0, 65_536, u32::MAX] {
        assert_eq!(refused_name(RunParams { approvals: n, ..SLICE }), "N", "{n}");
    }
    for n in [1, 65_535] {
        assert_eq!(constants(RunParams { approvals: n, ..SLICE }).approvals(), n);
    }
}

// @spec NC-GYM-CARD-RULES-WIRE-005
#[test]
fn a_number_of_issuers_outside_1_to_65535_is_refused_and_both_ends_are_accepted() {
    for i in [0, 65_536, u32::MAX] {
        assert_eq!(refused_name(RunParams { issuers: i, ..SLICE }), "I", "{i}");
    }
    for i in [1, 65_535] {
        assert_eq!(constants(RunParams { issuers: i, ..SLICE }).params().issuers, i);
    }
}

// @spec NC-GYM-CARD-RULES-WIRE-006
#[test]
fn a_run_tag_of_zero_is_refused_and_every_other_kind_of_value_is_accepted() {
    assert_eq!(refused_name(RunParams { run_tag: 0, ..SLICE }), "RUN_TAG");
    for t in [1, 1 << 32, u64::MAX] {
        assert_eq!(constants(RunParams { run_tag: t, ..SLICE }).run_tag(), t);
    }
}

// @spec NC-GYM-CARD-RULES-WIRE-007, NC-GYM-CARD-RULES-WIRE-008
#[test]
fn the_greatest_number_of_accounts_a_table_can_hold_is_accepted_and_one_more_is_refused() {
    for (days, statements) in [(1, 1u64), (31, 1), (366, 12)] {
        for n in [1u64, 2, 255, 9_238, 65_535] {
            let per_account = 2 + statements + n;
            let most = (u64::from(u32::MAX) - 1) / per_account;
            let p = RunParams { accounts: most as u32, days, approvals: n as u32, ..SLICE };
            let c = constants(p);
            assert_eq!(u64::from(c.statements()), statements);
            assert_eq!(c.slot_count(), 1 + most * per_account);
            assert!(c.slot_count() <= u64::from(u32::MAX));
            assert_eq!(refused_name(RunParams { accounts: most as u32 + 1, ..p }), "slot_count");
        }
    }
}

// @spec NC-GYM-CARD-RULES-WIRE-007, NC-GYM-CARD-RULES-WIRE-117
#[test]
fn a_slot_count_that_would_wrap_to_a_small_number_is_refused() {
    // 1 + 2^31 × (2 + 1 + 1) is 1 modulo 2^32.
    let p = RunParams { accounts: 1 << 31, days: 1, approvals: 1, ..SLICE };
    assert_eq!(refused_name(p), "slot_count");
    assert_eq!(refused_name(RunParams { accounts: u32::MAX, days: 3_660, approvals: 65_535, ..SLICE }), "slot_count");
}

// @spec NC-GYM-CARD-RULES-WIRE-007, NC-GYM-CARD-RULES-WIRE-030
#[test]
fn the_unchecked_slot_count_is_exact_or_saturates() {
    assert_eq!(slot_count_of(3, 2, 4), 25);
    assert_eq!(slot_count_of(1_000, 1, 256), 259_001);
    assert_eq!(slot_count_of(0, 5, 5), 1);
    assert_eq!(slot_count_of(u32::MAX, 0, 0), 1 + 2 * u64::from(u32::MAX));
    for (a, s, n) in [(u32::MAX, u32::MAX, u32::MAX), (u32::MAX, 121, 65_535), (1 << 31, 1, 1)] {
        let exact = 1 + u128::from(a) * (2 + u128::from(s) + u128::from(n));
        assert_eq!(u128::from(slot_count_of(a, s, n)), exact.min(u128::from(u64::MAX)));
    }
}

// @spec NC-GYM-CARD-RULES-WIRE-008
#[test]
fn every_combination_of_accepted_ends_is_accepted() {
    for start_day in [1, 60_000] {
        for days in [1, 3_660] {
            for approvals in [1, 65_535] {
                for issuers in [1, 65_535] {
                    for run_tag in [1, u64::MAX] {
                        let p = RunParams { accounts: 1, start_day, days, approvals, issuers, rules_version: 1, late_fee_first: 0, late_fee_repeat: 0, hold_days: 0, run_tag };
                        assert_eq!(*constants(p).params(), p);
                    }
                }
            }
        }
    }
}

#[test]
fn of_several_refused_parameters_the_first_in_the_rules_order_is_named() {
    let mut p = RunParams { accounts: 0, start_day: 0, days: 0, approvals: 0, issuers: 0, rules_version: 1, late_fee_first: 0, late_fee_repeat: 0, hold_days: 0, run_tag: 0 };
    assert_eq!(refused_name(p), "A");
    p.accounts = u32::MAX;
    assert_eq!(refused_name(p), "START_DAY");
    p.start_day = 1;
    assert_eq!(refused_name(p), "DAYS");
    p.days = 1;
    assert_eq!(refused_name(p), "N");
    p.approvals = 65_535;
    assert_eq!(refused_name(p), "I");
    p.issuers = 1;
    assert_eq!(refused_name(p), "RUN_TAG");
    p.run_tag = 1;
    assert_eq!(refused_name(p), "slot_count");
}

// @spec NC-GYM-CARD-RULES-WIRE-010
#[test]
fn the_statements_per_account_are_the_calendar_months_the_range_touches() {
    // (start day, days, months): whole months, a year, single days, and ranges across month and year ends.
    for (start, days, months) in [
        (21_184, 31, 1),       // January 2028
        (21_184, 32, 2),       // and 1 February
        (21_184, 366, 12),     // the year 2028
        (21_184, 367, 13),     // and 1 January 2029
        (21_214, 1, 1),        // 31 January
        (21_214, 2, 2),        // 31 January and 1 February
        (21_214, 31, 3),       // 31 January to 1 March: February lies inside
        (21_183, 2, 2),        // 31 December 2027 and 1 January 2028
        (1, 3_660, 121),       // 2 January 1970 to 9 January 1980
    ] {
        assert_eq!(months_touched(start, days), months, "{start} + {days}");
        assert_eq!(constants(RunParams { start_day: start, days, ..SLICE }).statements(), months);
    }
}

// @spec NC-GYM-CARD-RULES-WIRE-010
#[test]
fn the_statements_per_account_agree_with_a_count_over_the_calendar() {
    let cal = calendar(ALL_DAYS);
    for start in (1..=60_000usize).step_by(397).chain([60_000]) {
        for days in [1usize, 2, 27, 28, 29, 30, 31, 32, 59, 60, 61, 62, 365, 366, 367, 3_660] {
            let mut months: Vec<(u32, u8)> = cal[start..start + days].iter().map(|&(_, y, m, _)| (y, m)).collect();
            months.dedup();
            assert_eq!(months_touched(start as u32, days as u32) as usize, months.len(), "{start} + {days}");
        }
    }
}

#[test]
fn counting_months_never_panics() {
    assert_eq!(months_touched(5, 0), 0);
    assert_eq!(months_touched(u32::MAX, 1), 1);
    assert!(months_touched(u32::MAX, u32::MAX) > 0);
}

// @spec NC-GYM-CARD-RULES-WIRE-011
#[test]
fn the_slice_defaults_are_those_of_the_rules_and_give_the_constants_of_january_2028() {
    let p = RunParams::slice(7);
    assert_eq!((p.accounts, p.start_day, p.days, p.approvals, p.issuers, p.run_tag), (1_000, 21_184, 31, 256, 4, 7));
    assert_eq!((p.rules_version, p.late_fee_first, p.late_fee_repeat, p.hold_days), (1, 0, 0, 0));
    let c = constants(p);
    assert_eq!((c.accounts(), c.statements(), c.approvals(), c.slot_count()), (1_000, 1, 256, 259_001));
    assert_eq!(c.open_ns(), 1_830_211_200_000_000_000);
    assert_eq!(c.start_ns(), 1_830_297_600_000_000_000);
    assert_eq!(c.end_ns(), 1_832_976_000_000_000_000);
}

// @spec NC-GYM-CARD-RULES-WIRE-116
#[test]
fn run_parameters_have_no_default_and_a_tag_of_zero_does_not_stand_for_one() {
    // Compiles only while `RunParams` has no `Default`: with one, `_` below would be ambiguous.
    trait HasNoDefault<A> {
        fn holds() {}
    }
    struct IfDefault;
    impl<T> HasNoDefault<()> for T {}
    impl<T: Default> HasNoDefault<IfDefault> for T {}
    <RunParams as HasNoDefault<_>>::holds();
    assert_eq!(refused_name(RunParams::slice(0)), "RUN_TAG");
}

// @spec NC-GYM-CARD-RULES-WIRE-012
#[test]
fn the_run_tag_changes_no_constant_but_itself() {
    let (a, b) = (constants(RunParams::slice(1)), constants(RunParams::slice(u64::MAX)));
    assert_eq!((a.run_tag(), b.run_tag()), (1, u64::MAX));
    assert_eq!((a.slot_count(), a.open_ns(), a.start_ns(), a.end_ns()), (b.slot_count(), b.open_ns(), b.start_ns(), b.end_ns()));
    for s in (0..259_001).step_by(101) {
        assert_eq!(a.locate(s), b.locate(s));
    }
}

// @spec NC-GYM-CARD-RULES-WIRE-013
// Getter only: what a manifest, a report or an output records is tested where it is written.
#[test]
fn the_rules_version_a_run_records_is_its_parameter_r() {
    for r in [1, 2, 3, 4, 5] {
        let c = constants(RunParams { rules_version: r, hold_days: 7, ..SLICE });
        assert_eq!((c.rules_version(), c.params().rules_version), (r, r));
    }
}

// @spec NC-GYM-CARD-RULES-WIRE-008, NC-GYM-CARD-RULES-WIRE-124, NC-GYM-CARD-RULES-LIMIT-001
#[test]
fn a_rules_version_of_1_to_5_is_accepted_and_every_other_is_refused() {
    let ends = RunParams { accounts: 1, start_day: 60_000, days: 3_660, approvals: 65_535, issuers: 65_535, rules_version: 2, late_fee_first: 0, late_fee_repeat: 0, hold_days: 0, run_tag: u64::MAX };
    for p in [SLICE, SMALL, LARGEST, ends] {
        for r in [1, 2, 3, 4, 5] {
            let p = RunParams { rules_version: r, hold_days: 7, ..p };
            assert_eq!(*constants(p).params(), p);
        }
        for r in [0, 6, 7, 257, 65_537, 65_538, 65_539, 65_540, 65_541, 1 << 31, u32::MAX] {
            assert_eq!(refused_name(RunParams { rules_version: r, hold_days: 7, ..p }), "R", "{r}");
        }
    }
    // Its place among several refused parameters: after I, before RUN_TAG.
    assert_eq!(refused_name(RunParams { issuers: 0, rules_version: 6, run_tag: 0, ..SLICE }), "I");
    assert_eq!(refused_name(RunParams { rules_version: 6, run_tag: 0, ..SLICE }), "R");
}

// @spec NC-GYM-CARD-RULES-WIRE-008, NC-GYM-CARD-RULES-WIRE-141, NC-GYM-CARD-RULES-WIRE-142, NC-GYM-CARD-ENGINE-RUN-202
#[test]
fn from_version_3_on_a_late_fee_amount_above_65535_is_refused_by_its_name() {
    late_fee_amounts(3, 0);
    late_fee_amounts(4, 7);
    late_fee_amounts(5, 7);
}

fn late_fee_amounts(rules_version: u32, hold_days: u32) {
    let fees = |first, repeat| RunParams { rules_version, late_fee_first: first, late_fee_repeat: repeat, hold_days, ..SLICE };
    for (first, repeat) in [(0, 0), (0, 65_535), (65_535, 0), (65_535, 65_535), (3_000, 4_100), (4_100, 3_000)] {
        let c = constants(fees(first, repeat));
        assert_eq!(*c.params(), fees(first, repeat));
        assert_eq!(c.late_fees(), Some(LateFees { first: first as u16, repeat: repeat as u16 }));
    }
    for above in [65_536, 65_537, 1 << 31, u32::MAX] {
        assert_eq!(refused_name(fees(above, 0)), "LATE_FEE_FIRST", "{above}");
        assert_eq!(refused_name(fees(0, above)), "LATE_FEE_REPEAT", "{above}");
        assert_eq!(refused_name(fees(above, above)), "LATE_FEE_FIRST", "{above}");
        let e = RunConstants::new(&fees(0, above)).unwrap_err();
        assert!(e.message.contains("LATE_FEE_REPEAT"), "{e}");
    }
}

// @spec NC-GYM-CARD-ENGINE-RUN-202, NC-GYM-CARD-ENGINE-RUN-207
#[test]
fn the_late_fee_amounts_and_the_term_are_judged_after_the_rules_version_and_before_the_tag_and_the_slot_count() {
    // `slot_count` is far above its limit, and one parameter after the other is mended.
    let refused = RunParams {
        accounts: 0,
        start_day: 0,
        days: 0,
        approvals: 0,
        issuers: 0,
        rules_version: 6,
        late_fee_first: 65_536,
        late_fee_repeat: 65_536,
        hold_days: 0,
        run_tag: 0,
    };
    let mends: [(&str, fn(&mut RunParams)); 11] = [
        ("A", |p| p.accounts = u32::MAX),
        ("START_DAY", |p| p.start_day = 1),
        ("DAYS", |p| p.days = 1),
        ("N", |p| p.approvals = 65_535),
        ("I", |p| p.issuers = 1),
        ("R", |_| {}),
        ("LATE_FEE_FIRST", |p| p.late_fee_first = 65_535),
        ("LATE_FEE_REPEAT", |p| p.late_fee_repeat = 65_535),
        ("HOLD_DAYS", |p| p.hold_days = 1),
        ("RUN_TAG", |p| p.run_tag = 1),
        ("slot_count", |p| p.accounts = 1),
    ];
    // Version 3 has no term, so its `hold_days` of 0 is passed over.
    for r in [3, 4, 5] {
        let mut p = refused;
        for (name, mend) in mends {
            if (r, name) == (3, "HOLD_DAYS") {
                continue;
            }
            assert_eq!(refused_name(p), name, "version {r}");
            mend(&mut p);
            if name == "R" {
                p.rules_version = r;
            }
        }
        constants(p);
    }
}

// @spec NC-GYM-CARD-RULES-WIRE-144, NC-GYM-CARD-ENGINE-RUN-203, NC-GYM-CARD-ENGINE-RUN-204
#[test]
fn at_versions_1_and_2_any_late_fee_amounts_are_accepted_and_no_late_fee_exists() {
    for r in [1, 2] {
        let plain = constants(RunParams { rules_version: r, ..SLICE });
        assert_eq!(plain.late_fees(), None);
        for (first, repeat) in [(3_000, 4_100), (65_535, 65_536), (65_536, 0), (u32::MAX, u32::MAX)] {
            let p = RunParams { rules_version: r, late_fee_first: first, late_fee_repeat: repeat, ..SLICE };
            let c = constants(p);
            assert_eq!((*c.params(), c.late_fees()), (p, None), "version {r}");
            assert_eq!((c.statements(), c.slot_count(), c.run_tag()), (plain.statements(), plain.slot_count(), plain.run_tag()));
        }
        // The refusals of version 1 and 2 do not mention the amounts.
        assert_eq!(refused_name(RunParams { rules_version: r, late_fee_first: u32::MAX, late_fee_repeat: u32::MAX, run_tag: 0, ..SLICE }), "RUN_TAG");
    }
}

// @spec NC-GYM-CARD-RULES-LIFE-001, NC-GYM-CARD-RULES-LIFE-002, NC-GYM-CARD-RULES-LIFE-005, NC-GYM-CARD-ENGINE-RUN-207, NC-GYM-CARD-ENGINE-RUN-208, NC-GYM-CARD-ENGINE-RUN-209
#[test]
fn x2_the_run_parameters_at_their_bounds_are_accepted_or_refused_as_the_examples_say() {
    let examples = RunParams { accounts: 2, start_day: 21_184, days: 31, approvals: 4, issuers: 4, late_fee_first: 3_000, late_fee_repeat: 4_100, ..SLICE };
    let at = |rules_version, hold_days| RunParams { rules_version, hold_days, ..examples };
    assert_eq!(refused_name(at(4, 0)), "HOLD_DAYS");
    assert_eq!(constants(at(4, 1)).hold_days(), Some(1));
    assert_eq!(constants(at(4, 3_660)).hold_days(), Some(3_660));
    assert_eq!(refused_name(at(4, 3_661)), "HOLD_DAYS");
    assert_eq!(constants(at(3, 0)).hold_days(), None);
    assert_eq!(constants(at(1, 3_661)).hold_days(), None);
    assert_eq!(refused_name(at(6, 7)), "R");
}

// @spec NC-GYM-CARD-RULES-LIFE-001, NC-GYM-CARD-RULES-LIFE-002, NC-GYM-CARD-ENGINE-RUN-207, NC-GYM-CARD-ENGINE-RUN-209, NC-GYM-CARD-RULES-LIMIT-001
#[test]
fn from_version_4_on_every_term_of_1_to_3660_days_is_accepted_and_every_other_is_refused_by_its_name() {
    let ends = RunParams { accounts: 1, start_day: 60_000, days: 3_660, approvals: 65_535, issuers: 65_535, late_fee_first: 65_535, late_fee_repeat: 65_535, run_tag: u64::MAX, ..SLICE };
    for hold_days in 1..=3_660 {
        for (p, rules_version) in [SLICE, SMALL, LARGEST, ends].into_iter().flat_map(|p| [(p, 4), (p, 5)]) {
            let p = RunParams { rules_version, hold_days, ..p };
            let c = constants(p);
            assert_eq!((*c.params(), c.hold_days()), (p, Some(hold_days)));
        }
    }
    for (hold_days, rules_version) in [0, 3_661, 65_536, 65_537, 1 << 31, u32::MAX].into_iter().flat_map(|d| [(d, 4), (d, 5)]) {
        let p = RunParams { rules_version, hold_days, ..SLICE };
        assert_eq!(refused_name(p), "HOLD_DAYS", "{hold_days} at version {rules_version}");
        assert_eq!(refused_name(RunParams { run_tag: 0, ..p }), "HOLD_DAYS", "{hold_days} at version {rules_version}");
        let e = RunConstants::new(&p).unwrap_err();
        assert!(e.message.contains("HOLD_DAYS"), "{e}");
    }
    // At version 5 too the table has at most 2^32 - 1 slots.
    let too_large = RunParams { rules_version: 5, hold_days: 7, accounts: LARGEST.accounts + 1, ..LARGEST };
    assert_eq!(refused_name(too_large), "slot_count");
}

// @spec NC-GYM-CARD-RULES-LIFE-005, NC-GYM-CARD-ENGINE-RUN-208, NC-GYM-CARD-ENGINE-RUN-209
#[test]
fn below_version_4_any_term_is_accepted_and_no_term_exists() {
    for r in [1, 2, 3] {
        let plain = constants(RunParams { rules_version: r, ..SLICE });
        assert_eq!(plain.hold_days(), None);
        for hold_days in [1, 7, 3_660, 3_661, 1 << 31, u32::MAX] {
            let p = RunParams { rules_version: r, hold_days, ..SLICE };
            let c = constants(p);
            assert_eq!((*c.params(), c.hold_days()), (p, None), "version {r}");
            assert_eq!((c.statements(), c.slot_count(), c.run_tag(), c.late_fees()), (plain.statements(), plain.slot_count(), plain.run_tag(), plain.late_fees()));
        }
        // The refusals of these versions do not mention the term.
        assert_eq!(refused_name(RunParams { rules_version: r, hold_days: u32::MAX, run_tag: 0, ..SLICE }), "RUN_TAG");
    }
}

// @spec NC-GYM-CARD-RULES-WIRE-012, NC-GYM-CARD-RULES-WIRE-124
#[test]
fn the_rules_version_changes_no_constant_but_itself() {
    for (p, r) in [(SMALL, 2), (SMALL, 3), (SMALL, 4), (SMALL, 5), (SLICE, 2), (SLICE, 3), (SLICE, 4), (SLICE, 5)] {
        let (a, b) = (constants(p), constants(RunParams { rules_version: r, late_fee_first: 3_000, late_fee_repeat: 4_100, hold_days: 7, ..p }));
        assert_eq!((a.run_tag(), a.statements(), a.slot_count()), (b.run_tag(), b.statements(), b.slot_count()));
        assert_eq!((a.open_ns(), a.start_ns(), a.end_ns()), (b.open_ns(), b.start_ns(), b.end_ns()));
        for s in 0..=a.slot_count() as u32 {
            assert_eq!(a.locate(s), b.locate(s), "slot {s}");
        }
    }
}

// @spec NC-GYM-CARD-RULES-WIRE-002, NC-GYM-CARD-RULES-WIRE-003, NC-GYM-CARD-RULES-WIRE-004, NC-GYM-CARD-RULES-WIRE-005, NC-GYM-CARD-RULES-WIRE-007, NC-GYM-CARD-RULES-WIRE-014, NC-GYM-CARD-RULES-WIRE-016
#[test]
fn the_public_bounds_and_units_are_those_of_the_rules() {
    assert_eq!((START_DAY_RANGE, DAYS_RANGE), (1..=60_000, 1..=3_660));
    assert_eq!((APPROVALS_RANGE, ISSUERS_RANGE), (1..=65_535, 1..=65_535));
    assert_eq!(MAX_SLOT_COUNT, 4_294_967_295);
    assert_eq!((DAY_NS, SECOND_NS, DAY_S), (86_400_000_000_000, 1_000_000_000, 86_400));
}

// ---------------------------------------------------------------- time and money

// @spec NC-GYM-CARD-RULES-WIRE-014, NC-GYM-CARD-RULES-WIRE-022
#[test]
fn the_day_of_a_timestamp_is_the_truncated_quotient_for_every_u64() {
    let day = 86_400_000_000_000u64;
    assert_eq!(DAY_NS, day);
    for (ts, d) in [(0, 0), (day - 1, 0), (day, 1), (1_830_331_800_000_000_000, 21_184), (21_185 * day - 1, 21_184), (u64::MAX, 213_503)] {
        assert_eq!(day_of(ts), d, "{ts}");
    }
}

// @spec NC-GYM-CARD-RULES-WIRE-015
#[test]
fn the_named_days_have_the_day_of_month_the_rules_give() {
    assert_eq!(dom(0), 1);
    assert_eq!(dom(21_184), 1);
    assert_eq!(dom(21_243), 29);
    assert_eq!(dom(21_244), 1);
    assert_eq!(civil(21_184), Date { year: 2028, month: 1, day: 1 });
    assert_eq!(civil(21_243), Date { year: 2028, month: 2, day: 29 });
}

// @spec NC-GYM-CARD-RULES-WIRE-015
#[test]
fn dates_agree_with_a_day_by_day_calendar_over_every_day_a_run_can_hold() {
    for (e, year, month, day) in calendar(ALL_DAYS) {
        let date = Date { year, month, day };
        assert_eq!(civil(e), date, "day {e}");
        assert_eq!(dom(e), day, "day {e}");
        assert_eq!(epoch_day(date), Some(e), "{date:?}");
    }
}

// @spec NC-GYM-CARD-RULES-WIRE-015
#[test]
fn every_u32_day_has_a_date_that_leads_back_to_it() {
    let mut g = SplitMix64::new(3);
    for e in (0..100_000).map(|_| g.next() as u32).chain([u32::MAX - 1, u32::MAX]) {
        let d = civil(e);
        assert_eq!(epoch_day(d), Some(e), "{d:?}");
        assert_eq!(dom(e), d.day);
        assert!((1..=12).contains(&d.month) && (1..=31).contains(&d.day));
    }
}

// @spec NC-GYM-CARD-RULES-WIRE-015
#[test]
fn dates_that_do_not_exist_have_no_epoch_day() {
    for (year, month, day) in [
        (2028, 0, 1), (2028, 13, 1), (2028, 1, 0), (2028, 1, 32), (2028, 4, 31), (2028, 2, 30), (2027, 2, 29), (2100, 2, 29),
        (2028, 255, 255), (1969, 12, 31), (0, 1, 1), (u32::MAX, 12, 31),
    ] {
        assert_eq!(epoch_day(Date { year, month, day }), None, "{year}-{month}-{day}");
    }
    assert_eq!(epoch_day(Date { year: 2000, month: 2, day: 29 }), Some(11_016));
    // The day after the last one a `u32` can number, and the same day a year later.
    let last = civil(u32::MAX);
    assert!(last.day < 28, "{last:?} is not at a month end, so the next day is day + 1");
    assert_eq!(epoch_day(Date { day: last.day + 1, ..last }), None);
    assert_eq!(epoch_day(Date { year: last.year + 1, ..last }), None);
}

// @spec NC-GYM-CARD-WORLD-012, NC-GYM-CARD-WORLD-095
#[test]
fn dates_are_written_and_read_as_yyyy_mm_dd_and_as_nothing_else() {
    for (text, day) in [("1970-01-01", 0), ("2028-01-01", 21_184), ("2028-02-29", 21_243), ("2028-03-01", 21_244)] {
        assert_eq!(parse_date(text), Some(day), "{text}");
        assert_eq!(format_date(day), text);
    }
    for (e, y, m, d) in calendar(ALL_DAYS) {
        let text = format!("{y:04}-{m:02}-{d:02}");
        assert_eq!(format_date(e), text);
        assert_eq!(parse_date(&text), Some(e));
    }
    for bad in [
        "", "2028", "2028-1-1", "2028-01-1", "2028-01-001", " 2028-01-01", "2028-01-01 ", "2028-01-01\n", "2028/01/01", "20280101",
        "+028-01-01", "2028-+1-01", "2028-01-+1", "2028-02-30", "2027-02-29", "2028-13-01", "2028-00-01", "2028-01-00", "1969-12-31",
        "12028-01-01", "２028-01-01", "2028-01-0é", "-028-01-01",
    ] {
        assert_eq!(parse_date(bad), None, "{bad:?}");
    }
    assert!(!format_date(u32::MAX).is_empty());
}

// @spec NC-GYM-CARD-RULES-WIRE-016, NC-GYM-CARD-RULES-WIRE-022
#[test]
fn a_stored_second_counts_whole_seconds_from_the_day_before_the_range() {
    let c = constants(SLICE);
    let open = c.open_ns();
    for (after_open, s) in [(0, 0), (999_999_999, 0), (1_000_000_000, 1), (1_999_999_999, 1), (86_400_000_000_000, 86_400)] {
        assert_eq!(c.stored_second(open + after_open), s, "{after_open}");
    }
    // 2028-01-01T09:30:00Z.
    assert_eq!(c.stored_second(1_830_331_800_000_000_000), 86_400 + 34_200);
    assert_eq!(c.stored_second(c.end_ns()), 32 * 86_400);
}

// @spec NC-GYM-CARD-RULES-WIRE-016
#[test]
fn stored_seconds_of_the_longest_and_latest_run_fit_and_no_timestamp_panics() {
    let c = constants(RunParams { start_day: 60_000, days: 3_660, ..SLICE });
    assert_eq!(c.open_ns(), 59_999 * 86_400_000_000_000);
    assert_eq!(c.end_ns(), 63_660 * 86_400_000_000_000);
    assert_eq!(c.stored_second(c.end_ns() - 1), 3_661 * 86_400 - 1);
    for ts in [0, 1, c.open_ns() - 1, u64::MAX] {
        let exact = (u128::from(ts.wrapping_sub(c.open_ns())) / 1_000_000_000) as u32;
        assert_eq!(c.stored_second(ts), exact);
    }
}

// ---------------------------------------------------------------- identifiers

/// The table of `SMALL`, written down.
fn small_plan() -> Vec<SlotId> {
    let mut v = vec![SlotId::World];
    v.extend((0..3).map(|account| SlotId::Auth { account }));
    v.extend((0..3).map(|account| SlotId::Ledger { account }));
    v.extend((0..3).flat_map(|account| (0..2).map(move |cycle| SlotId::Statement { account, cycle })));
    v.extend((0..3).flat_map(|account| (0..4).map(move |request| SlotId::Approval { account, request })));
    v
}

// @spec NC-GYM-CARD-RULES-WIRE-025, NC-GYM-CARD-RULES-WIRE-026, NC-GYM-CARD-RULES-WIRE-027, NC-GYM-CARD-RULES-WIRE-028, NC-GYM-CARD-RULES-WIRE-029, NC-GYM-CARD-RULES-WIRE-030, NC-GYM-CARD-RULES-WIRE-031
#[test]
fn a_small_table_holds_world_auth_ledger_statement_and_approval_slots_in_that_order() {
    let c = constants(SMALL);
    let plan = small_plan();
    assert_eq!(c.slot_count(), 25);
    assert_eq!(plan.len(), 25);
    for (s, id) in plan.iter().enumerate() {
        let s = s as u32;
        assert_eq!(c.locate(s), Some(*id), "slot {s}");
        let back = match *id {
            SlotId::World => 0,
            SlotId::Auth { account } => c.auth(account),
            SlotId::Ledger { account } => c.ledger(account),
            SlotId::Statement { account, cycle } => c.statement(account, cycle),
            SlotId::Approval { account, request } => c.approval(account, request),
        };
        assert_eq!(back, s, "{id:?}");
    }
    assert_eq!((c.auth(0), c.ledger(0), c.statement(0, 0), c.approval(0, 0)), (1, 4, 7, 13));
    for s in [25, 26, u32::MAX] {
        assert_eq!(c.locate(s), None, "slot {s}");
    }
}

// @spec NC-GYM-CARD-RULES-WIRE-026, NC-GYM-CARD-RULES-WIRE-027, NC-GYM-CARD-RULES-WIRE-028, NC-GYM-CARD-RULES-WIRE-029
#[test]
fn the_slots_of_the_slice_are_those_of_the_formulas() {
    let c = constants(SLICE);
    assert_eq!((c.auth(0), c.auth(41), c.auth(999)), (1, 42, 1_000));
    assert_eq!((c.ledger(0), c.ledger(999)), (1_001, 2_000));
    assert_eq!((c.statement(0, 0), c.statement(999, 0)), (2_001, 3_000));
    assert_eq!((c.approval(0, 0), c.approval(41, 7), c.approval(999, 255)), (3_001, 13_504, 259_000));
}

// @spec NC-GYM-CARD-RULES-WIRE-025, NC-GYM-CARD-RULES-WIRE-030
#[test]
fn the_ranges_of_the_five_kinds_cover_the_table_without_gap_or_overlap() {
    for p in [SMALL, SLICE, RunParams { accounts: 1, days: 1, approvals: 1, ..SLICE }, LARGEST] {
        let c = constants(p);
        let mut next = 0;
        for kind in SlotKind::ALL {
            let r = c.slots(kind);
            assert_eq!(r.start, next, "{kind:?}");
            assert!(r.end > r.start);
            for s in [r.start, r.end - 1] {
                assert_eq!(c.locate(s as u32).map(SlotId::kind), Some(kind));
            }
            next = r.end;
        }
        assert_eq!(next, c.slot_count());
        assert_eq!(c.slots(SlotKind::World), 0..1);
    }
}

/// `slot_count = 2^32 − 2`, two below the first refused value: 2 + C + N = 9,241.
const LARGEST: RunParams = RunParams { accounts: 464_773, start_day: 21_184, days: 31, approvals: 9_238, issuers: 65_535, rules_version: 1, late_fee_first: 0, late_fee_repeat: 0, hold_days: 0, run_tag: 1 };

// @spec NC-GYM-CARD-RULES-WIRE-029, NC-GYM-CARD-RULES-WIRE-031
#[test]
fn ids_at_the_top_of_the_largest_table_are_exact() {
    let c = constants(LARGEST);
    assert_eq!(c.slot_count(), u64::from(u32::MAX) - 1);
    let (a, n) = (464_772, 9_237);
    let last = c.approval(a, n);
    assert_eq!(last, u32::MAX - 2);
    assert_eq!(c.locate(last), Some(SlotId::Approval { account: a, request: n }));
    assert_eq!(c.request_in_block(a, last), Some(n));
    // The next id is no slot, and the greatest `u32` is no slot of any table.
    assert_eq!(c.request_in_block(a, last + 1), None);
    assert_eq!(c.request_in_block(a, u32::MAX), None);
    assert_eq!(c.request_in_block(a, 0), None);
    assert_eq!(c.locate(last + 1), None);
}

// @spec NC-GYM-CARD-RULES-WIRE-031, NC-GYM-CARD-RULES-WIRE-115
#[test]
fn account_and_request_number_come_from_the_approval_slot_by_division() {
    for p in [SMALL, SLICE, LARGEST] {
        let c = constants(p);
        let first = u64::from(c.approval(0, 0));
        assert_eq!(first, 1 + 2 * u64::from(p.accounts) + u64::from(p.accounts) * u64::from(c.statements()));
        let mut g = SplitMix64::new(11);
        for _ in 0..20_000 {
            let h = first + g.next() % (c.slot_count() - first);
            let account = ((h - first) / u64::from(p.approvals)) as u32;
            let request = ((h - first) % u64::from(p.approvals)) as u32;
            let leg = Leg { approval_slot: h as u32, account_slot: c.auth(account), ..KNOWN };
            for r in [leg.auth_decide(), leg.auth_record(), leg.clearing()] {
                let h = Leg::read(&r).approval_slot;
                assert_eq!(c.locate(h), Some(SlotId::Approval { account, request }));
                assert_eq!(c.request_in_block(account, h), Some(request));
            }
        }
    }
}

// @spec NC-GYM-CARD-RULES-WIRE-031
#[test]
fn a_slot_is_in_the_block_of_its_own_account_and_of_no_other() {
    let c = constants(SMALL);
    for s in (0..30).chain([u32::MAX - 1, u32::MAX]) {
        for account in (0..5).chain([1 << 30, u32::MAX]) {
            let want = match c.locate(s) {
                Some(SlotId::Approval { account: a, request }) if a == account => Some(request),
                _ => None,
            };
            assert_eq!(c.request_in_block(account, s), want, "account {account}, slot {s}");
        }
    }
}

// @spec NC-GYM-CARD-RULES-WIRE-026
#[test]
fn an_auth_slot_names_its_account_and_every_other_slot_names_none() {
    let c = constants(SMALL);
    for s in (0..30).chain([u32::MAX]) {
        let want = if (1..=3).contains(&s) { Some(s - 1) } else { None };
        assert_eq!(c.account_of_auth(s), want, "slot {s}");
    }
    assert_eq!(constants(LARGEST).account_of_auth(464_773), Some(464_772));
    assert_eq!(constants(LARGEST).account_of_auth(464_774), None);
}

// @spec NC-GYM-CARD-RULES-WIRE-032
#[test]
fn accounts_go_round_the_issuers_starting_at_1() {
    let c = constants(SLICE);
    assert_eq!((0..6).map(|a| c.issuer_of(a)).collect::<Vec<_>>(), [1, 2, 3, 4, 1, 2]);
    assert_eq!(c.issuer_of(41), 2);
    let c = constants(LARGEST);
    assert_eq!((c.issuer_of(65_534), c.issuer_of(65_535), c.issuer_of(464_772)), (65_535, 1, 6_028));
    let c = constants(RunParams { issuers: 1, ..SLICE });
    assert_eq!((c.issuer_of(0), c.issuer_of(999)), (1, 1));
}

#[test]
fn ids_of_accounts_outside_the_plan_do_not_panic() {
    let c = constants(LARGEST);
    for x in [464_773, 1 << 31, u32::MAX] {
        let _ = (c.auth(x), c.ledger(x), c.statement(x, x), c.approval(x, x), c.issuer_of(x), c.request_in_block(x, x));
    }
}

#[test]
fn slot_ids_know_their_kind_and_account_and_kinds_their_names() {
    let kinds = small_plan().into_iter().map(|id| (id.kind().name(), id.account())).collect::<Vec<_>>();
    assert_eq!(kinds[0], ("WORLD", None));
    assert_eq!(kinds[1], ("AUTH", Some(0)));
    assert_eq!(kinds[6], ("LEDGER", Some(2)));
    assert_eq!(kinds[12], ("STATEMENT", Some(2)));
    assert_eq!(kinds[24], ("APPROVAL", Some(2)));
}

// ---------------------------------------------------------------- records

/// The leg of the known-answer record (`rules-design.md` §3.6).
const KNOWN: Leg = Leg {
    sequence_id: 1_008,
    timestamp_ns: 1_830_331_800_000_000_000,
    amount: 12_345,
    account_slot: 42,
    approval_slot: 13_504,
    merchant: 77,
    mcc: 5_411,
    issuer: 2,
};

/// Its first 80 bytes, from the requirement line; 48 zero bytes follow.
const KNOWN_HEX: &str = "f00300000000000000f0191813a566192a000000020001a03930000000000000000000000000000068c01b9801000000000000000000000000000000000000002a000000c03400004d00000023150200";

// @spec NC-GYM-CARD-RULES-WIRE-098, NC-GYM-CARD-RULES-WIRE-099, NC-GYM-CARD-RULES-WIRE-036, NC-GYM-CARD-RULES-WIRE-040
#[test]
fn the_known_answer_record_is_encoded_byte_for_byte() {
    let c = constants(RunParams::slice(1));
    let leg = Leg { account_slot: c.auth(41), approval_slot: c.approval(41, 7), issuer: c.issuer_of(41), ..KNOWN };
    assert_eq!(leg, KNOWN);
    let r = leg.auth_decide();
    assert_eq!(hex(record::to_bytes(&r)), format!("{KNOWN_HEX}{}", "00".repeat(48)));
    assert_eq!(r.record_crc32, 0x981B_C068);
    assert!(record::is_sealed(&r));
}

// @spec NC-GYM-CARD-RULES-WIRE-092, NC-GYM-CARD-RULES-WIRE-093, NC-GYM-CARD-RULES-WIRE-094, NC-GYM-CARD-RULES-WIRE-100
#[test]
fn the_engines_egress_form_of_the_known_answer_record_is_the_one_the_rules_give() {
    let r = KNOWN.auth_decide();
    let e = nc_core::forms::egress_record(&r);
    let mut want = *record::to_bytes(&r);
    want[22] = 0x02;
    want[40..44].copy_from_slice(&[0x99, 0x04, 0xC7, 0x09]);
    assert_eq!(record::to_bytes(&e), &want);
    assert_eq!(e.record_crc32, 0x09C7_0499);
    assert!(record::is_sealed(&e));
    assert_eq!(Leg::read(&e), KNOWN);
}

// @spec NC-GYM-CARD-RULES-WIRE-088, NC-GYM-CARD-RULES-WIRE-089, NC-GYM-CARD-RULES-WIRE-090
#[test]
fn the_engines_dead_letter_form_changes_the_reason_and_the_operator_index_only() {
    let mut g = SplitMix64::new(5);
    for (op, reason) in [(0xFF, 4u16), (0x00, 11), (0xFF, 0x0A05)] {
        let input: [u8; 128] = random_bytes(&mut g);
        let mut want = input;
        want[45] = op;
        want[46..48].copy_from_slice(&reason.to_le_bytes());
        let d = nc_core::forms::dlq_record(&record::from_bytes(&input), op, reason);
        assert_eq!(record::to_bytes(&d), &want);
    }
}

// @spec NC-GYM-CARD-RULES-WIRE-033
#[test]
fn every_envelope_field_is_read_from_its_bytes_and_written_back() {
    let b: [u8; 128] = std::array::from_fn(|i| i as u8 + 1);
    let r = record::from_bytes(&b);
    let le = |at: usize, n: usize| b[at..at + n].iter().rev().fold(0u64, |v, &x| v << 8 | u64::from(x));
    assert_eq!(r.sequence_id, le(0, 8));
    assert_eq!(r.timestamp_ns, le(8, 8));
    assert_eq!(u64::from(r.domain_id), le(16, 4));
    assert_eq!(u64::from(r.category_code), le(20, 2));
    assert_eq!((r.status_flag, r.layout_id), (b[22], b[23]));
    assert_eq!(r.primary_value as u64, le(24, 8));
    assert_eq!(r.secondary_value, le(32, 8));
    assert_eq!(u64::from(r.record_crc32), le(40, 4));
    assert_eq!((r.record_flags, r.dlq_op_index), (b[44], b[45]));
    assert_eq!(u64::from(r.dlq_reason), le(46, 2));
    assert_eq!(r.op_scratch[..], b[48..64]);
    assert_eq!(r.payload[..], b[64..128]);
    assert_eq!(record::to_bytes(&r), &b);
}

// @spec NC-GYM-CARD-RULES-WIRE-033
#[test]
fn any_128_bytes_are_a_record_and_come_back_unchanged() {
    let mut g = SplitMix64::new(1);
    for _ in 0..1_000 {
        let b: [u8; 128] = random_bytes(&mut g);
        assert_eq!(record::to_bytes(&record::from_bytes(&b)), &b);
    }
    // Also from an address that is not aligned.
    let mut long = [0u8; 129];
    long[1..].copy_from_slice(&random_bytes::<128>(&mut g));
    let b: &[u8; 128] = long[1..].try_into().unwrap();
    assert_eq!(record::to_bytes(&record::from_bytes(b)), b);
}

// @spec NC-GYM-CARD-RULES-WIRE-034
#[test]
fn sealing_writes_the_crc_of_the_rules() {
    assert_eq!(slow_crc(*b"123456789"), 0xCBF4_3926);
    let mut g = SplitMix64::new(2);
    for _ in 0..2_000 {
        let b: [u8; 128] = random_bytes(&mut g);
        let mut r = record::from_bytes(&b);
        record::reseal(&mut r);
        let mut want = b;
        want[40..44].copy_from_slice(&slow_record_crc(&b).to_le_bytes());
        assert_eq!(record::to_bytes(&r), &want, "reseal changes the CRC alone");

        let mut r = record::from_bytes(&b);
        record::seal(&mut r);
        want[44] = 1;
        let crc = slow_record_crc(&want);
        want[40..44].copy_from_slice(&crc.to_le_bytes());
        assert_eq!(record::to_bytes(&r), &want, "seal sets the flags to CRC_PRESENT and the CRC");
    }
}

// @spec NC-GYM-CARD-RULES-WIRE-034, NC-GYM-CARD-RULES-WIRE-118
#[test]
fn a_record_is_sealed_when_bit_0_of_the_flags_is_set_and_the_crc_matches() {
    let good = KNOWN.clearing();
    assert_eq!(good.record_flags, 1);
    assert!(record::is_sealed(&good));
    for byte in 0..128 {
        let mut b = *record::to_bytes(&good);
        b[byte] ^= 0x10;
        assert!(!record::is_sealed(&record::from_bytes(&b)), "byte {byte} changed");
    }
    // The bit counts, not the value of the byte.
    for (flags, sealed) in [(0x00, false), (0xFE, false), (0x02, false), (0x03, true), (0xFF, true)] {
        let mut r = WireRecord { record_flags: flags, ..good };
        record::reseal(&mut r);
        assert_eq!(r.record_flags, flags);
        assert_eq!(record::is_sealed(&r), sealed, "{flags:#04x}");
    }
}

// @spec NC-GYM-CARD-RULES-WIRE-035, NC-GYM-CARD-RULES-WIRE-039
#[test]
fn an_account_opening_is_built_with_every_byte_at_its_place() {
    let r = record::account_open(5, 1_830_211_200_000_000_001, 42, 500_000, 28);
    let want = sealed_with(&[
        (0, &5u64.to_le_bytes()),
        (8, &1_830_211_200_000_000_001u64.to_le_bytes()),
        (16, &42u32.to_le_bytes()),
        (20, &1u16.to_le_bytes()),
        (22, &[0x01, 0xA0]),
        (24, &500_000i64.to_le_bytes()),
        (64, &[28]),
    ]);
    assert_eq!(hex(record::to_bytes(&r)), hex(&want));
    assert_eq!(AccountOpenPayload(&r.payload).cycle_day(), 28);
    assert!(AccountOpenPayload(&r.payload).reserved_is_zero());
}

// @spec NC-GYM-CARD-RULES-WIRE-036, NC-GYM-CARD-RULES-WIRE-037, NC-GYM-CARD-RULES-WIRE-038, NC-GYM-CARD-RULES-WIRE-040
#[test]
fn the_three_legs_differ_in_their_code_and_in_the_slot_they_are_addressed_to() {
    let leg = Leg {
        sequence_id: 0x0102_0304_0506_0708,
        timestamp_ns: 0x1112_1314_1516_1718,
        amount: 0x2122_2324,
        account_slot: 0x3132_3334,
        approval_slot: 0x4142_4344,
        merchant: 0x5152_5354,
        mcc: 0x6162,
        issuer: 0x7172,
    };
    for (r, code, domain) in [
        (leg.auth_decide(), 2u16, leg.account_slot),
        (leg.auth_record(), 3, leg.approval_slot),
        (leg.clearing(), 4, leg.approval_slot),
    ] {
        let want = sealed_with(&[
            (0, &leg.sequence_id.to_le_bytes()),
            (8, &leg.timestamp_ns.to_le_bytes()),
            (16, &domain.to_le_bytes()),
            (20, &code.to_le_bytes()),
            (22, &[0x01, 0xA0]),
            (24, &leg.amount.to_le_bytes()),
            (64, &leg.account_slot.to_le_bytes()),
            (68, &leg.approval_slot.to_le_bytes()),
            (72, &leg.merchant.to_le_bytes()),
            (76, &leg.mcc.to_le_bytes()),
            (78, &leg.issuer.to_le_bytes()),
        ]);
        assert_eq!(hex(record::to_bytes(&r)), hex(&want), "code {code}");
        assert_eq!(Leg::read(&r), leg);
        assert!(LegPayload(&r.payload).reserved_is_zero());
    }
}

// @spec NC-GYM-CARD-RULES-WIRE-020, NC-GYM-CARD-RULES-WIRE-040
#[test]
fn a_leg_is_read_from_any_bytes_with_its_amount_as_the_integer_the_record_holds() {
    let mut g = SplitMix64::new(8);
    for _ in 0..1_000 {
        let b: [u8; 128] = random_bytes(&mut g);
        let le = |at: usize, n: usize| b[at..at + n].iter().rev().fold(0u64, |v, &x| v << 8 | u64::from(x));
        let want = Leg {
            sequence_id: le(0, 8),
            timestamp_ns: le(8, 8),
            amount: le(24, 8) as i64,
            account_slot: le(64, 4) as u32,
            approval_slot: le(68, 4) as u32,
            merchant: le(72, 4) as u32,
            mcc: le(76, 2) as u16,
            issuer: le(78, 2) as u16,
        };
        assert_eq!(Leg::read(&record::from_bytes(&b)), want);
    }
    for amount in [i64::MIN, -1, 0, 1, 99_999_999, i64::MAX] {
        assert_eq!(Leg::read(&Leg { amount, ..KNOWN }.clearing()).amount, amount);
    }
}

// @spec NC-GYM-CARD-RULES-WIRE-033, NC-GYM-CARD-RULES-WIRE-118
#[test]
fn control_records_hold_their_status_number_time_and_crc_and_zeros() {
    let ts = 1_830_384_000_000_000_000u64;
    for (r, status, id) in [(record::tick(17, ts), 0xFCu8, 17u64), (record::checkpoint(3, ts), 0xFF, 3), (record::end_of_stream(ts), 0xFE, 0)] {
        let want = sealed_with(&[(0, &id.to_le_bytes()), (8, &ts.to_le_bytes()), (22, &[status])]);
        assert_eq!(hex(record::to_bytes(&r)), hex(&want), "{status:#04x}");
    }
}

// @spec NC-GYM-CARD-RULES-WIRE-035, NC-GYM-CARD-RULES-WIRE-036, NC-GYM-CARD-RULES-WIRE-037, NC-GYM-CARD-RULES-WIRE-038
#[test]
fn every_built_record_passes_the_engines_host_checks() {
    let c = constants(SLICE);
    let ctx = nc_core::validate::ValidationCtx { layout_id: LAYOUT_ID, slot_count: c.slot_count(), last_committed_epoch: 0 };
    let ts = c.start_ns();
    for r in [
        record::account_open(1, c.open_ns(), c.auth(999), 1, 1),
        KNOWN.auth_decide(),
        KNOWN.auth_record(),
        KNOWN.clearing(),
        record::tick(0, ts),
        record::checkpoint(1, ts),
        record::end_of_stream(ts),
    ] {
        assert_eq!(nc_core::validate::validate(&r, &ctx), Ok(()), "{}", record::describe(&r, 1));
    }
}

// @spec NC-GYM-CARD-RULES-WIRE-035, NC-GYM-CARD-RULES-WIRE-036, NC-GYM-CARD-RULES-WIRE-037, NC-GYM-CARD-RULES-WIRE-038
#[test]
fn the_four_kinds_have_their_codes_and_every_other_code_is_none() {
    for code in 0..=u16::MAX {
        let want = match code {
            1 => Some(RecordKind::AccountOpen),
            2 => Some(RecordKind::AuthDecide),
            3 => Some(RecordKind::AuthRecord),
            4 => Some(RecordKind::Clearing),
            _ => None,
        };
        assert_eq!(RecordKind::from_code(code, 1), want, "{code}");
    }
    let table: Vec<_> = RecordKind::all(1).iter().map(|k| (k.code(), k.name(), k.addressed_to())).collect();
    assert_eq!(
        table,
        [
            (1, "ACCOUNT_OPEN", SlotKind::Auth),
            (2, "AUTH_DECIDE", SlotKind::Auth),
            (3, "AUTH_RECORD", SlotKind::Approval),
            (4, "CLEARING", SlotKind::Approval),
        ]
    );
}

// @spec NC-GYM-CARD-WORLD-191, NC-GYM-CARD-WORLD-223
#[test]
fn a_record_is_classed_by_its_status_then_by_its_code_whatever_its_crc() {
    for status in 0..=255u8 {
        for code in [0u16, 1, 2, 3, 4, 5, 0x0101, u16::MAX] {
            let r = WireRecord { status_flag: status, category_code: code, record_crc32: 1, ..record::from_bytes(&[0; 128]) };
            let want = match (status, code) {
                (0xFC, _) => RecordClass::Tick,
                (0xFF, _) => RecordClass::Checkpoint,
                (0xFE, _) => RecordClass::EndOfStream,
                (_, 1) => RecordClass::Data(RecordKind::AccountOpen),
                (_, 2) => RecordClass::Data(RecordKind::AuthDecide),
                (_, 3) => RecordClass::Data(RecordKind::AuthRecord),
                (_, 4) => RecordClass::Data(RecordKind::Clearing),
                _ => RecordClass::Other,
            };
            assert_eq!(record::classify(&r, 1), want, "status {status:#04x}, code {code}");
        }
    }
}

/// The first 80 bytes of the known-answer `PAYMENT` (`rules-design.md` §3.6), from the requirement line; 48 zero
/// bytes follow.
const KNOWN_PAYMENT_HEX: &str = "09000000000000000090b0dce3d16d1903000000050001a010270000000000000000000000000000efcdb297010000000000000000000000000000000000000001000000000000000000000000000000";

fn known_payment() -> WireRecord {
    let c = constants(RunParams { accounts: 2, rules_version: 2, ..SLICE });
    assert_eq!((c.ledger(0), c.auth(0)), (3, 1));
    record::payment(9, 1_832_351_400_000_000_000, c.ledger(0), c.auth(0), 0, 10_000)
}

// @spec NC-GYM-CARD-RULES-WIRE-135, NC-GYM-CARD-RULES-WIRE-136, NC-GYM-CARD-RULES-WIRE-127, NC-GYM-CARD-RULES-WIRE-128
#[test]
fn the_known_answer_payment_is_encoded_byte_for_byte() {
    let want = format!("{KNOWN_PAYMENT_HEX}{}", "00".repeat(48));
    let r = known_payment();
    assert_eq!(hex(record::to_bytes(&r)), want);
    assert_eq!(r.record_crc32, 0x97B2_CDEF);
    assert_eq!(slow_record_crc(record::to_bytes(&r)), 0x97B2_CDEF);
    assert!(record::is_sealed(&r));
}

// @spec NC-GYM-CARD-RULES-WIRE-136
#[test]
fn the_crc_of_the_known_answer_payment_is_computed_from_its_bytes() {
    let mut b = [0u8; 128];
    for (i, x) in b[..80].iter_mut().enumerate() {
        *x = u8::from_str_radix(&KNOWN_PAYMENT_HEX[2 * i..2 * i + 2], 16).unwrap();
    }
    b[40..44].fill(0);
    let mut r = record::from_bytes(&b);
    record::reseal(&mut r);
    assert_eq!(r.record_crc32, 0x97B2_CDEF);
}

// @spec NC-GYM-CARD-RULES-WIRE-127, NC-GYM-CARD-RULES-WIRE-128, NC-GYM-CARD-RULES-WIRE-033
#[test]
fn a_payment_is_built_with_every_byte_at_its_place() {
    // Any number and any amount is encoded as given, the refused ones too: streams of refused records are built with this.
    for (number, amount) in [(0x5152u16, 0x2122_2324i64), (0, 1), (65_534, 99_999_999), (65_535, 0), (1, -1), (2, i64::MIN), (3, i64::MAX)] {
        let r = record::payment(0x0102_0304_0506_0708, 0x1112_1314_1516_1718, 0x3132_3334, 0x4142_4344, number, amount);
        let want = sealed_with(&[
            (0, &0x0102_0304_0506_0708u64.to_le_bytes()),
            (8, &0x1112_1314_1516_1718u64.to_le_bytes()),
            (16, &0x3132_3334u32.to_le_bytes()),
            (20, &5u16.to_le_bytes()),
            (22, &[0x01, 0xA0]),
            (24, &amount.to_le_bytes()),
            (64, &0x4142_4344u32.to_le_bytes()),
            (68, &number.to_le_bytes()),
        ]);
        assert_eq!(hex(record::to_bytes(&r)), hex(&want), "number {number}, amount {amount}");
        let p = PaymentPayload(&r.payload);
        assert_eq!((p.account_slot(), p.payment_number()), (0x4142_4344, number));
        assert!(p.reserved_is_zero());
    }
}

// @spec NC-GYM-CARD-RULES-WIRE-127
#[test]
fn a_built_payment_passes_the_engines_host_checks() {
    let c = constants(RunParams { rules_version: 2, ..SLICE });
    let ctx = nc_core::validate::ValidationCtx { layout_id: LAYOUT_ID, slot_count: c.slot_count(), last_committed_epoch: 0 };
    for (account, number, amount) in [(0, 0, 1), (999, 65_534, 99_999_999)] {
        let r = record::payment(1, c.start_ns(), c.ledger(account), c.auth(account), number, amount);
        assert_eq!(nc_core::validate::validate(&r, &ctx), Ok(()));
    }
}

// @spec NC-GYM-CARD-RULES-WIRE-127, NC-GYM-CARD-RULES-WIRE-070, NC-GYM-CARD-RULES-WIRE-129
// Kind only, for WIRE-070 and WIRE-129: the dead letter is tested with the operators.
#[test]
fn code_5_is_a_payment_at_versions_2_to_5_and_no_kind_at_any_other() {
    for code in 0..=u16::MAX {
        let want = match code {
            1 => Some(RecordKind::AccountOpen),
            2 => Some(RecordKind::AuthDecide),
            3 => Some(RecordKind::AuthRecord),
            4 => Some(RecordKind::Clearing),
            5 => Some(RecordKind::Payment),
            _ => None,
        };
        for r in [2, 3, 4] {
            assert_eq!(RecordKind::from_code(code, r), want, "{code} at version {r}");
        }
    }
    assert_eq!([3, 4].map(RecordKind::all), [RecordKind::all(2); 2]);
    assert_eq!(RecordKind::from_code(5, 5), Some(RecordKind::Payment));
    for r in [0, 1, 6, u32::MAX] {
        assert_eq!(RecordKind::from_code(5, r), None, "version {r}");
        assert_eq!(RecordKind::all(r), RecordKind::all(1), "version {r}");
    }
    let table: Vec<_> = RecordKind::all(2).iter().map(|k| (k.code(), k.name(), k.addressed_to())).collect();
    assert_eq!(
        table,
        [
            (1, "ACCOUNT_OPEN", SlotKind::Auth),
            (2, "AUTH_DECIDE", SlotKind::Auth),
            (3, "AUTH_RECORD", SlotKind::Approval),
            (4, "CLEARING", SlotKind::Approval),
            (5, "PAYMENT", SlotKind::Ledger),
        ]
    );
}

// @spec NC-GYM-CARD-RULES-WIRE-127, NC-GYM-CARD-RULES-WIRE-129, NC-GYM-CARD-WORLD-191
#[test]
fn a_record_of_code_5_is_classed_by_its_status_first_and_by_the_rules_version_then() {
    for status in 0..=255u8 {
        let r = WireRecord { status_flag: status, category_code: 5, record_crc32: 1, ..record::from_bytes(&[0; 128]) };
        let control = match status {
            0xFC => Some(RecordClass::Tick),
            0xFF => Some(RecordClass::Checkpoint),
            0xFE => Some(RecordClass::EndOfStream),
            _ => None,
        };
        for v in [2, 3, 4, 5] {
            assert_eq!(record::classify(&r, v), control.unwrap_or(RecordClass::Data(RecordKind::Payment)), "status {status:#04x}, version {v}");
        }
        assert_eq!(record::classify(&r, 1), control.unwrap_or(RecordClass::Other), "status {status:#04x}");
        let r = WireRecord { category_code: 6, ..r };
        for v in [2, 3, 4] {
            assert_eq!(record::classify(&r, v), control.unwrap_or(RecordClass::Other), "status {status:#04x}, version {v}");
        }
    }
}

// @spec NC-GYM-CARD-RULES-WIRE-127, NC-GYM-CARD-RULES-WIRE-129
#[test]
fn a_payment_is_described_with_its_amount_slots_and_number_and_at_version_1_as_an_unknown_code() {
    let r = record::payment(1_234, 77, 1_042, 42, 678, 4_321);
    let line = record::describe(&r, 2);
    assert_eq!(line, "PAYMENT 4321 cents, slot 1042, account slot 42, payment number 678, message 1234 at 77 ns, status 0x01");
    for v in [3, 4, 5] {
        assert_eq!(record::describe(&r, v), line, "version {v}");
    }
    assert_eq!(record::describe(&r, 1), "UNKNOWN code 5, slot 1042, message 1234 at 77 ns, status 0x01");
    let mut g = SplitMix64::new(6);
    for _ in 0..1_000 {
        let r = WireRecord { category_code: 5, status_flag: 1, ..record::from_bytes(&random_bytes(&mut g)) };
        let line = record::describe(&r, 2);
        assert!(line.starts_with(&format!("PAYMENT {} cents", r.primary_value)) && !line.contains('\n'), "{line}");
        assert!(line.ends_with(", not sealed"), "{line}");
    }
}

// @spec NC-GYM-CARD-RULES-LIMIT-004, NC-GYM-CARD-RULES-LIMIT-006
// Kind only, for LIMIT-006: the dead letter is tested with the operators.
#[test]
fn code_6_sets_a_request_limit_at_version_5_and_is_no_kind_at_any_other() {
    for code in 0..=u16::MAX {
        let want = match code {
            1 => Some(RecordKind::AccountOpen),
            2 => Some(RecordKind::AuthDecide),
            3 => Some(RecordKind::AuthRecord),
            4 => Some(RecordKind::Clearing),
            5 => Some(RecordKind::Payment),
            6 => Some(RecordKind::LimitSet),
            _ => None,
        };
        assert_eq!(RecordKind::from_code(code, 5), want, "{code}");
    }
    for r in [0, 1, 2, 3, 4, 6, 7, 261, u32::MAX] {
        assert_eq!(RecordKind::from_code(6, r), None, "version {r}");
        assert!(!RecordKind::all(r).contains(&RecordKind::LimitSet), "version {r}");
    }
    let (last, before) = RecordKind::all(5).split_last().unwrap();
    assert_eq!(before, RecordKind::all(4));
    assert_eq!((*last, last.code(), last.name(), last.addressed_to()), (RecordKind::LimitSet, 6, "LIMIT_SET", SlotKind::Auth));
}

// @spec NC-GYM-CARD-RULES-LIMIT-004, NC-GYM-CARD-WORLD-191
#[test]
fn a_record_of_code_6_is_classed_by_its_status_first_and_by_the_rules_version_then() {
    for status in 0..=255u8 {
        let r = WireRecord { status_flag: status, category_code: 6, record_crc32: 1, ..record::from_bytes(&[0; 128]) };
        let control = match status {
            0xFC => Some(RecordClass::Tick),
            0xFF => Some(RecordClass::Checkpoint),
            0xFE => Some(RecordClass::EndOfStream),
            _ => None,
        };
        assert_eq!(record::classify(&r, 5), control.unwrap_or(RecordClass::Data(RecordKind::LimitSet)), "status {status:#04x}");
        for v in [1, 2, 3, 4, 6] {
            assert_eq!(record::classify(&r, v), control.unwrap_or(RecordClass::Other), "status {status:#04x}, version {v}");
        }
        let r = WireRecord { category_code: 7, ..r };
        assert_eq!(record::classify(&r, 5), control.unwrap_or(RecordClass::Other), "status {status:#04x}");
    }
}

// @spec NC-GYM-CARD-RULES-LIMIT-011
#[test]
fn the_known_answer_limit_is_encoded_byte_for_byte() {
    let c = constants(RunParams { accounts: 2, rules_version: 5, hold_days: 7, ..SLICE });
    assert_eq!(c.auth(0), 1);
    let r = record::limit_set(12, 1_833_526_800_000_000_000, c.auth(0), 2);
    let want = concat!("0c0000000000000000a02800e9fe7119", "01000000060001a00200000000000000", "0000000000000000c9f7d75101000000");
    assert_eq!(hex(record::to_bytes(&r)), format!("{want}{}", "00".repeat(80)));
    assert_eq!(r.record_crc32, 0x51D7_F7C9);
    assert_eq!(slow_record_crc(record::to_bytes(&r)), 0x51D7_F7C9);
    assert!(record::is_sealed(&r));
}

// @spec NC-GYM-CARD-RULES-LIMIT-004, NC-GYM-CARD-RULES-LIMIT-005
#[test]
fn a_limit_is_built_with_every_byte_at_its_place_and_a_payload_of_zeros() {
    // Any limit is encoded as given, the refused ones too: streams of refused records are built with this.
    for limit in [0x2122_2324i64, 1, 65_535, 65_536, 0, -1, i64::MIN, i64::MAX] {
        let r = record::limit_set(0x0102_0304_0506_0708, 0x1112_1314_1516_1718, 0x3132_3334, limit);
        let want = sealed_with(&[
            (0, &0x0102_0304_0506_0708u64.to_le_bytes()),
            (8, &0x1112_1314_1516_1718u64.to_le_bytes()),
            (16, &0x3132_3334u32.to_le_bytes()),
            (20, &6u16.to_le_bytes()),
            (22, &[0x01, 0xA0]),
            (24, &limit.to_le_bytes()),
        ]);
        assert_eq!(hex(record::to_bytes(&r)), hex(&want), "limit {limit}");
        assert_eq!(r.payload, [0; 64]);
    }
    assert_eq!(REQUEST_LIMITS, 1..=65_535);
}

// @spec NC-GYM-CARD-RULES-LIMIT-004
#[test]
fn a_built_limit_passes_the_engines_host_checks() {
    let c = constants(RunParams { rules_version: 5, hold_days: 7, ..SLICE });
    let ctx = nc_core::validate::ValidationCtx { layout_id: LAYOUT_ID, slot_count: c.slot_count(), last_committed_epoch: 0 };
    for (account, limit) in [(0, 1), (999, 65_535)] {
        let r = record::limit_set(1, c.open_ns(), c.auth(account), limit);
        assert_eq!(nc_core::validate::validate(&r, &ctx), Ok(()));
    }
}

// @spec NC-GYM-CARD-RULES-LIMIT-004
#[test]
fn a_limit_is_described_with_its_requests_and_slot_and_below_version_5_as_an_unknown_code() {
    let r = record::limit_set(1_234, 77, 42, 6);
    assert_eq!(record::describe(&r, 5), "LIMIT_SET 6 requests, slot 42, message 1234 at 77 ns, status 0x01");
    for v in [1, 2, 3, 4, 6] {
        assert_eq!(record::describe(&r, v), "UNKNOWN code 6, slot 42, message 1234 at 77 ns, status 0x01", "version {v}");
    }
    let mut g = SplitMix64::new(7);
    for _ in 0..1_000 {
        let r = WireRecord { category_code: 6, status_flag: 1, ..record::from_bytes(&random_bytes(&mut g)) };
        let line = record::describe(&r, 5);
        assert!(line.starts_with(&format!("LIMIT_SET {} requests", r.primary_value)) && !line.contains('\n'), "{line}");
        assert!(line.ends_with(", not sealed"), "{line}");
    }
}

#[test]
fn a_description_is_one_line_and_names_kind_and_amount_of_any_record() {
    let line = record::describe(&KNOWN.auth_record(), 1);
    assert!(line.starts_with("AUTH_RECORD "), "{line}");
    assert!(line.contains("12345 cents") && line.contains("1008") && line.contains("13504"), "{line}");
    for (r, name) in [(record::tick(1, 2), "TICK"), (record::checkpoint(1, 2), "CHECKPOINT"), (record::end_of_stream(2), "END_OF_STREAM")] {
        assert!(record::describe(&r, 1).starts_with(name));
    }
    let mut g = SplitMix64::new(4);
    for _ in 0..1_000 {
        let line = record::describe(&record::from_bytes(&random_bytes(&mut g)), 1);
        assert!(!line.is_empty() && !line.contains('\n'));
    }
}

// ---------------------------------------------------------------- slots

/// One field as the requirement line gives it: name, first byte, width, signed.
type Row = (&'static str, usize, usize, bool);

const WORLD: &[Row] = &[
    ("run_tag", 0, 8, false),
    ("last_settle_ns", 8, 8, false),
    ("windows_settled", 16, 4, false),
    ("days_closed", 20, 4, false),
    ("ticks_ignored", 24, 4, false),
    ("recon_breaks", 28, 4, false),
];
const AUTH: &[Row] = &[
    ("status", 0, 1, false),
    ("cycle_day", 1, 1, false),
    ("window_base", 2, 2, false),
    ("window_next", 4, 2, false),
    ("open_to_buy", 8, 8, true),
    ("decision_log", 16, 8, false),
    ("credit_limit", 24, 4, false),
    ("holds_window", 28, 4, false),
];
/// AUTH at rules version 5; the first eight are those of every version.
const AUTH_5: &[Row] = &[
    ("status", 0, 1, false),
    ("cycle_day", 1, 1, false),
    ("window_base", 2, 2, false),
    ("window_next", 4, 2, false),
    ("open_to_buy", 8, 8, true),
    ("decision_log", 16, 8, false),
    ("credit_limit", 24, 4, false),
    ("holds_window", 28, 4, false),
    ("request_limit", 40, 2, false),
    ("cycle_requests", 42, 2, false),
    ("limit_next", 44, 2, false),
];
const LEDGER: &[Row] = &[
    ("posted_balance", 0, 8, true),
    ("confirmed_holds", 8, 8, true),
    ("cycle_purchases", 16, 8, true),
    ("cycles_closed", 24, 2, false),
    ("cycle_purchase_count", 26, 2, false),
];
const STATEMENT: &[Row] = &[
    ("previous_balance", 0, 8, true),
    ("purchases", 8, 8, true),
    ("new_balance", 16, 8, true),
    ("closing_day", 24, 4, false),
    ("cut_day", 28, 4, false),
    ("due_day", 32, 4, false),
    ("purchase_count", 36, 2, false),
    ("cycle_index", 38, 2, false),
    ("status", 40, 1, false),
];
/// LEDGER at rules version 2; the first five are those of version 1.
const LEDGER_2: &[Row] = &[
    ("posted_balance", 0, 8, true),
    ("confirmed_holds", 8, 8, true),
    ("cycle_purchases", 16, 8, true),
    ("cycles_closed", 24, 2, false),
    ("cycle_purchase_count", 26, 2, false),
    ("payments_window", 32, 6, false),
    ("payment_next", 38, 2, false),
    ("cycle_payments", 48, 8, true),
    ("past_due", 56, 1, false),
];
/// STATEMENT at rules version 2; the first nine are those of version 1.
const STATEMENT_2: &[Row] = &[
    ("previous_balance", 0, 8, true),
    ("purchases", 8, 8, true),
    ("new_balance", 16, 8, true),
    ("closing_day", 24, 4, false),
    ("cut_day", 28, 4, false),
    ("due_day", 32, 4, false),
    ("purchase_count", 36, 2, false),
    ("cycle_index", 38, 2, false),
    ("status", 40, 1, false),
    ("flags", 41, 1, false),
    ("minimum_due", 44, 4, false),
    ("payments", 48, 8, true),
];
/// LEDGER at rules version 3. The two fields at byte 32 share its six bytes; [`bits`] says which bits each has.
const LEDGER_3: &[Row] = &[
    ("posted_balance", 0, 8, true),
    ("confirmed_holds", 8, 8, true),
    ("cycle_purchases", 16, 8, true),
    ("cycles_closed", 24, 2, false),
    ("cycle_purchase_count", 26, 2, false),
    ("payments_window", 32, 6, false),
    ("payments_owed", 32, 6, false),
    ("payment_next", 38, 2, false),
    ("cycle_payments", 48, 8, true),
    ("past_due", 56, 1, false),
    ("cycle_late_fee", 58, 2, false),
];
/// STATEMENT at rules version 3.
const STATEMENT_3: &[Row] = &[
    ("previous_balance", 0, 8, true),
    ("purchases", 8, 8, true),
    ("new_balance", 16, 8, true),
    ("closing_day", 24, 4, false),
    ("cut_day", 28, 4, false),
    ("due_day", 32, 4, false),
    ("purchase_count", 36, 2, false),
    ("cycle_index", 38, 2, false),
    ("status", 40, 1, false),
    ("flags", 41, 1, false),
    ("late_fee", 42, 2, false),
    ("minimum_due", 44, 4, false),
    ("payments", 48, 8, true),
];
const APPROVAL: &[Row] = &[
    ("legs", 0, 1, false),
    ("mcc", 2, 2, false),
    ("request_amount", 4, 4, false),
    ("request_s", 8, 4, false),
    ("merchant", 12, 4, false),
    ("clearing_amount", 16, 4, false),
    ("clearing_s", 20, 4, false),
    ("state", 48, 1, false),
    ("response", 49, 1, false),
    ("flags", 50, 1, false),
    ("hold", 52, 4, false),
    ("posted", 56, 4, false),
    ("settled_s", 60, 4, false),
];
const ACCOUNT_OPEN: &[Row] = &[("cycle_day", 0, 1, false)];
const LEG: &[Row] =
    &[("account_slot", 0, 4, false), ("approval_slot", 4, 4, false), ("merchant", 8, 4, false), ("mcc", 12, 2, false), ("issuer", 14, 2, false)];

const PAYMENT: &[Row] = &[("account_slot", 0, 4, false), ("payment_number", 4, 2, false)];

fn rows(kind: SlotKind, rules_version: u32) -> &'static [Row] {
    match kind {
        SlotKind::World => WORLD,
        SlotKind::Auth if rules_version == 5 => AUTH_5,
        SlotKind::Auth => AUTH,
        SlotKind::Ledger if rules_version == 2 => LEDGER_2,
        SlotKind::Ledger if matches!(rules_version, 3..=5) => LEDGER_3,
        SlotKind::Ledger => LEDGER,
        SlotKind::Statement if rules_version == 2 => STATEMENT_2,
        SlotKind::Statement if matches!(rules_version, 3..=5) => STATEMENT_3,
        SlotKind::Statement => STATEMENT,
        SlotKind::Approval => APPROVAL,
    }
}

/// The bits of a field in the little-endian integer of its bytes: all, but for the two that share six bytes of a
/// LEDGER slot at version 3.
fn bits(rows: &[Row], row: &Row) -> Range<u32> {
    match row.0 {
        "payments_window" if rows.iter().any(|r| r.0 == "payments_owed") => 0..43,
        "payments_owed" => 43..48,
        _ => 0..8 * row.2 as u32,
    }
}

/// The integer in `width` bytes from `at`, and the bytes with some of its bits replaced.
fn raw(slot: &[u8; 64], at: usize, width: usize) -> u64 {
    slot[at..at + width].iter().rev().fold(0, |v, &x| v << 8 | u64::from(x))
}
fn with_bits(slot: &[u8; 64], (at, width): (usize, usize), bits: Range<u32>, value: u64) -> [u8; 64] {
    let mask = (u64::MAX >> (64 - bits.len())) << bits.start;
    let changed = raw(slot, at, width) & !mask | value << bits.start & mask;
    let mut out = *slot;
    out[at..at + width].copy_from_slice(&changed.to_le_bytes()[..width]);
    out
}

fn row_of(rows: &[Row], byte: usize) -> Option<&Row> {
    rows.iter().find(|r| (r.1..r.1 + r.2).contains(&byte))
}

/// Holds the accessors of a view against the rows of its requirement line, over image bytes, over mutable
/// bytes and over the engine's `SlotRef`. Naming every accessor here also requires that none is missing. A
/// field is held in the least type that has its bits, and its writer takes as many low bits of a value. A type
/// followed by `(R)` marks accessors that take the rules version.
macro_rules! check_accessors {
    ($view:ident, $rows:expr, $($get:ident $set:ident $t:ident $(($version:literal))?),* $(,)?) => {{
        let rows: &[Row] = $rows;
        let names = [$(stringify!($get)),*];
        assert_eq!(names.to_vec(), rows.iter().map(|r| r.0).collect::<Vec<_>>(), "fields of {}", stringify!($view));
        let mut g = SplitMix64::new(0xC4);
        for _ in 0..64 {
            let before: [u8; 64] = random_bytes(&mut g);
            $({
                let row = rows.iter().find(|r| r.0 == stringify!($get)).unwrap();
                let (&(name, at, width, signed), bits) = (row, bits(rows, row));
                let held = bits.len().div_ceil(8).next_power_of_two();
                assert_eq!((std::mem::size_of::<$t>(), <$t>::MIN != 0), (held, signed), "type of {name}");
                let value_in = |slot: &[u8; 64]| (raw(slot, at, width) >> bits.start & u64::MAX >> (64 - bits.len())) as $t;
                let old = value_in(&before);
                assert_eq!($view(&before).$get($($version)?), old, "{name} read");

                let value = g.next() as $t;
                let want = with_bits(&before, (at, width), bits.clone(), value as u64);
                let mut bytes = before;
                $view(&mut bytes).$set(value $(, $version)?);
                assert_eq!(bytes, want, "{name} written");
                assert_eq!($view(&mut bytes).$get($($version)?), value_in(&want), "{name} read back");

                let table = StateTable::new(3);
                table.write_slot(1, &before);
                let mut view = $view(table.slot(1));
                assert_eq!(view.$get($($version)?), old, "{name} read through a SlotRef");
                view.$set(value $(, $version)?);
                assert_eq!(table.read_slot(1), want, "{name} written through a SlotRef");
                assert_eq!((table.read_slot(0), table.read_slot(2)), ([0; 64], [0; 64]));
            })*
        }
    }};
}

/// `check_accessors!`, and the reserved ranges of a slot kind at rules version 1 over every byte.
macro_rules! check_slot_view {
    ($kind:ident, $view:ident, $rows:expr, $($accessors:tt)*) => {{
        check_accessors!($view, $rows, $($accessors)*);
        let zero_there = |b: &[u8; 64]| reserved(SlotKind::$kind, 1).iter().all(|r| r.clone().all(|i| b[i] == 0));
        for byte in 0..64 {
            let mut b = [0u8; 64];
            b[byte] = 0x80;
            assert_eq!(zero_there(&b), row_of($rows, byte).is_some(), "byte {byte} of {}", stringify!($view));
        }
        assert!(zero_there(&[0u8; 64]));
    }};
}

/// `check_accessors!`, and `reserved_is_zero` over every byte of a payload view.
macro_rules! check_view {
    ($view:ident, $rows:expr, $($accessors:tt)*) => {{
        check_accessors!($view, $rows, $($accessors)*);
        for byte in 0..64 {
            let mut b = [0u8; 64];
            b[byte] = 0x80;
            assert_eq!($view(&b).reserved_is_zero(), row_of($rows, byte).is_some(), "byte {byte} of {}", stringify!($view));
        }
        assert!($view(&[0u8; 64]).reserved_is_zero());
    }};
}

// @spec NC-GYM-CARD-RULES-WIRE-102
#[test]
fn the_world_slot_is_laid_out_as_the_rules_say() {
    check_slot_view!(
        World, WorldSlot, WORLD, run_tag set_run_tag u64, last_settle_ns set_last_settle_ns u64, windows_settled set_windows_settled u32,
        days_closed set_days_closed u32, ticks_ignored set_ticks_ignored u32, recon_breaks set_recon_breaks u32,
    );
}

// @spec NC-GYM-CARD-RULES-WIRE-103
#[test]
fn an_auth_slot_is_laid_out_as_the_rules_say() {
    check_slot_view!(
        Auth, AuthSlot, AUTH, status set_status u8, cycle_day set_cycle_day u8, window_base set_window_base u16, window_next set_window_next u16,
        open_to_buy set_open_to_buy i64, decision_log set_decision_log u64, credit_limit set_credit_limit u32, holds_window set_holds_window u32,
    );
}

// @spec NC-GYM-CARD-RULES-LIMIT-012
#[test]
fn an_auth_slot_of_version_5_is_laid_out_as_the_rules_say() {
    check_accessors!(
        AuthSlot, AUTH_5, status set_status u8, cycle_day set_cycle_day u8, window_base set_window_base u16, window_next set_window_next u16,
        open_to_buy set_open_to_buy i64, decision_log set_decision_log u64, credit_limit set_credit_limit u32, holds_window set_holds_window u32,
        request_limit set_request_limit u16, cycle_requests set_cycle_requests u16, limit_next set_limit_next u16,
    );
}

// @spec NC-GYM-CARD-RULES-LIMIT-012
#[test]
fn only_version_5_has_the_fields_of_the_request_limit() {
    assert_eq!(reserved(SlotKind::Auth, 5), [6..8, 32..40, 46..64]);
    for r in [0, 1, 2, 3, 4, 6, u32::MAX] {
        assert_eq!(reserved(SlotKind::Auth, r), [6..8, 32..64], "version {r}");
        assert_eq!(fields(SlotKind::Auth, r), fields(SlotKind::Auth, 1), "version {r}");
        for name in ["request_limit", "cycle_requests", "limit_next"] {
            assert_eq!(field(SlotKind::Auth, name, r), None, "{name} at version {r}");
        }
    }
    // The other kinds of slot are those of version 4.
    for kind in [SlotKind::World, SlotKind::Ledger, SlotKind::Statement, SlotKind::Approval] {
        assert_eq!((fields(kind, 5), reserved(kind, 5)), (fields(kind, 4), reserved(kind, 4)), "{kind:?}");
    }
}

// @spec NC-GYM-CARD-RULES-WIRE-104
#[test]
fn a_ledger_slot_is_laid_out_as_the_rules_say() {
    check_slot_view!(
        Ledger, LedgerSlot, LEDGER, posted_balance set_posted_balance i64, confirmed_holds set_confirmed_holds i64, cycle_purchases set_cycle_purchases i64,
        cycles_closed set_cycles_closed u16, cycle_purchase_count set_cycle_purchase_count u16,
    );
}

// @spec NC-GYM-CARD-RULES-WIRE-105
#[test]
fn a_statement_slot_is_laid_out_as_the_rules_say() {
    check_slot_view!(
        Statement, StatementSlot, STATEMENT, previous_balance set_previous_balance i64, purchases set_purchases i64, new_balance set_new_balance i64,
        closing_day set_closing_day u32, cut_day set_cut_day u32, due_day set_due_day u32, purchase_count set_purchase_count u16,
        cycle_index set_cycle_index u16, status set_status u8,
    );
}

// @spec NC-GYM-CARD-RULES-WIRE-104, NC-GYM-CARD-RULES-WIRE-138
#[test]
fn a_ledger_slot_of_version_2_is_laid_out_as_the_rules_say() {
    check_accessors!(
        LedgerSlot, LEDGER_2, posted_balance set_posted_balance i64, confirmed_holds set_confirmed_holds i64, cycle_purchases set_cycle_purchases i64,
        cycles_closed set_cycles_closed u16, cycle_purchase_count set_cycle_purchase_count u16, payments_window set_payments_window u64 (2),
        payment_next set_payment_next u16, cycle_payments set_cycle_payments i64, past_due set_past_due u8,
    );
}

// @spec NC-GYM-CARD-RULES-WIRE-105
#[test]
fn a_statement_slot_of_version_2_is_laid_out_as_the_rules_say() {
    check_accessors!(
        StatementSlot, STATEMENT_2, previous_balance set_previous_balance i64, purchases set_purchases i64, new_balance set_new_balance i64,
        closing_day set_closing_day u32, cut_day set_cut_day u32, due_day set_due_day u32, purchase_count set_purchase_count u16,
        cycle_index set_cycle_index u16, status set_status u8, flags set_flags u8, minimum_due set_minimum_due u32, payments set_payments i64,
    );
}

// @spec NC-GYM-CARD-RULES-WIRE-128
#[test]
fn the_payload_of_a_payment_is_laid_out_as_the_rules_say() {
    check_view!(PaymentPayload, PAYMENT, account_slot set_account_slot u32, payment_number set_payment_number u16);
}

// @spec NC-GYM-CARD-RULES-WIRE-138, NC-GYM-CARD-RULES-WIRE-126
// Width only, for WIRE-126: the bound fits the field; that a run keeps to it is not tested here.
#[test]
fn the_payments_of_a_window_stand_in_six_bytes_and_may_exceed_32_bits() {
    // 43 payments of the greatest amount; the greatest sum the rules allow; the ends of the field; more than 48 bits.
    for (value, bytes) in [
        (4_299_999_957u64, [0xD5, 0xCA, 0x4C, 0x00, 0x01, 0x00]),
        (65_535 * 99_999_999, [0x01, 0x1F, 0x09, 0xDB, 0xF5, 0x05]),
        (0, [0; 6]),
        ((1 << 48) - 1, [0xFF; 6]),
        (0xFFFF_0000_0000_0001, [1, 0, 0, 0, 0, 0]),
    ] {
        for around in [0x00u8, 0xA5, 0xFF] {
            let mut want = [around; 64];
            want[32..38].copy_from_slice(&bytes);
            let mut b = [around; 64];
            LedgerSlot(&mut b).set_payments_window(value, 2);
            assert_eq!(b, want, "{value}: the neighbours of bytes 32 to 37 keep their {around:#04x}");
            assert_eq!(LedgerSlot(&b).payments_window(2), value & 0xFFFF_FFFF_FFFF);
            assert_eq!(LedgerSlot(&b).payment_next(), u16::from_le_bytes([around; 2]));
        }
    }
    let mut b = [0u8; 64];
    for _ in 0..43 {
        let sum = LedgerSlot(&b).payments_window(2) + 99_999_999;
        LedgerSlot(&mut b).set_payments_window(sum, 2);
    }
    assert_eq!(b[32..38], [0xD5, 0xCA, 0x4C, 0x00, 0x01, 0x00]);
}

// @spec NC-GYM-CARD-RULES-WIRE-138
#[test]
fn a_48_bit_load_or_store_touches_its_six_bytes_and_no_other_wherever_they_start() {
    let mut g = SplitMix64::new(0x48);
    for at in 0..=58usize {
        let before: [u8; 64] = random_bytes(&mut g);
        let old = before[at..at + 6].iter().rev().fold(0u64, |v, &x| v << 8 | u64::from(x));
        let value = g.next();
        let mut want = before;
        want[at..at + 6].copy_from_slice(&value.to_le_bytes()[..6]);

        assert_eq!((&before).load_u48(at), old, "offset {at}");
        let mut b = before;
        (&mut b).store_u48(at, value);
        assert_eq!(b, want, "offset {at}");
        assert_eq!((&mut b).load_u48(at), value & 0xFFFF_FFFF_FFFF, "offset {at}");

        // In a debug build a SlotRef panics on an access outside its mask, which is these six bytes alone.
        let table = StateTable::new(1);
        table.write_slot(0, &before);
        let mut slot = table.slot(0).with_owned(0x3F << at);
        assert_eq!(slot.load_u48(at), old, "offset {at} through a SlotRef");
        slot.store_u48(at, value);
        assert_eq!(table.read_slot(0), want, "offset {at} through a SlotRef");
    }
}

// @spec NC-GYM-CARD-RULES-WIRE-023
// Sign and width only: that a run keeps to the bounds is not tested here.
#[test]
fn a_posted_balance_below_zero_is_read_back_with_its_sign() {
    for value in [-1i64, -65_535 * 99_999_999, 65_535 * 99_999_999] {
        let mut b = [0u8; 64];
        LedgerSlot(&mut b).set_posted_balance(value);
        assert_eq!(b[..8], value.to_le_bytes());
        assert_eq!(LedgerSlot(&b).posted_balance(), value);
        assert_eq!(field(SlotKind::Ledger, "posted_balance", 2).unwrap().read(&b), i128::from(value));
    }
}

// @spec NC-GYM-CARD-RULES-WIRE-104
#[test]
fn a_ledger_slot_of_version_3_is_laid_out_as_the_rules_say() {
    check_accessors!(
        LedgerSlot, LEDGER_3, posted_balance set_posted_balance i64, confirmed_holds set_confirmed_holds i64, cycle_purchases set_cycle_purchases i64,
        cycles_closed set_cycles_closed u16, cycle_purchase_count set_cycle_purchase_count u16, payments_window set_payments_window u64 (3),
        payments_owed set_payments_owed u8,
        payment_next set_payment_next u16, cycle_payments set_cycle_payments i64, past_due set_past_due u8, cycle_late_fee set_cycle_late_fee u16,
    );
    let mut g = SplitMix64::new(0xC5);
    for _ in 0..64 {
        let (before, value): ([u8; 64], u64) = (random_bytes(&mut g), g.next());
        let mut at_3 = before;
        LedgerSlot(&mut at_3).set_payments_window(value, 3);
        for r in [4, 5] {
            assert_eq!(LedgerSlot(&before).payments_window(r), LedgerSlot(&before).payments_window(3), "version {r}");
            let mut later = before;
            LedgerSlot(&mut later).set_payments_window(value, r);
            assert_eq!(later, at_3, "version {r}");
        }
    }
}

// @spec NC-GYM-CARD-RULES-WIRE-105
#[test]
fn a_statement_slot_of_version_3_is_laid_out_as_the_rules_say() {
    check_accessors!(
        StatementSlot, STATEMENT_3, previous_balance set_previous_balance i64, purchases set_purchases i64, new_balance set_new_balance i64,
        closing_day set_closing_day u32, cut_day set_cut_day u32, due_day set_due_day u32, purchase_count set_purchase_count u16,
        cycle_index set_cycle_index u16, status set_status u8, flags set_flags u8, late_fee set_late_fee u16, minimum_due set_minimum_due u32,
        payments set_payments i64,
    );
}

// @spec NC-GYM-CARD-RULES-WIRE-104, NC-GYM-CARD-RULES-WIRE-105, NC-GYM-CARD-RULES-WIRE-137, NC-GYM-CARD-RULES-INV-013
// Table only, for WIRE-137 and INV-013: that a run keeps these bytes zero is tested with the operators, settlement and
// the invariant checker.
#[test]
fn the_reserved_bytes_of_ledger_and_statement_are_those_of_the_rules_version() {
    assert_eq!(reserved(SlotKind::Ledger, 2), [28..32, 40..48, 57..64]);
    assert_eq!(reserved(SlotKind::Statement, 2), [42..44, 56..64]);
    assert_eq!(reserved(SlotKind::Ledger, 3), [28..32, 40..48, 57..58, 60..64]);
    assert_eq!(reserved(SlotKind::Statement, 3), [56..64]);
    for kind in [SlotKind::World, SlotKind::Auth, SlotKind::Approval] {
        assert_eq!((fields(kind, 3), reserved(kind, 3)), (fields(kind, 1), reserved(kind, 1)), "{kind:?}");
    }
    // Version 4 has no byte of its own.
    for kind in SlotKind::ALL {
        assert_eq!((fields(kind, 4), reserved(kind, 4)), (fields(kind, 3), reserved(kind, 3)), "{kind:?}");
    }
    for (kind, name) in [(SlotKind::Ledger, "payments_owed"), (SlotKind::Ledger, "cycle_late_fee"), (SlotKind::Statement, "late_fee")] {
        assert_eq!([0, 1, 2, 6, u32::MAX].map(|r| field(kind, name, r)), [None; 5], "{name}");
        assert!(field(kind, name, 3).is_some(), "{name}");
    }
    for r in [0, 1, 6, u32::MAX] {
        assert_eq!(reserved(SlotKind::Ledger, r), [28..64], "version {r}");
        assert_eq!(reserved(SlotKind::Statement, r), [41..64], "version {r}");
        for kind in SlotKind::ALL {
            assert_eq!(fields(kind, r), fields(kind, 1), "version {r}");
        }
        for (kind, name) in [
            (SlotKind::Ledger, "payments_window"),
            (SlotKind::Ledger, "payment_next"),
            (SlotKind::Ledger, "cycle_payments"),
            (SlotKind::Ledger, "past_due"),
            (SlotKind::Statement, "flags"),
            (SlotKind::Statement, "minimum_due"),
            (SlotKind::Statement, "payments"),
        ] {
            assert_eq!(field(kind, name, r), None, "{name} at version {r}");
            assert!(field(kind, name, 2).is_some(), "{name}");
        }
    }
}

// @spec NC-GYM-CARD-RULES-WIRE-132, NC-GYM-CARD-RULES-WIRE-139, NC-GYM-CARD-RULES-WIRE-140, NC-GYM-CARD-RULES-STMT-038
// Constants only: the refusal of a payment number, the values settlement writes and the minimum payment are tested with
// the operators and settlement.
#[test]
fn the_constants_of_version_2_are_those_of_the_rules() {
    assert_eq!((statement_flags::PAST_DUE, ACCOUNT_IS_PAST_DUE), (0b0000_0001, 1));
    assert_eq!(MAX_PAYMENT_NUMBER, 65_534);
    assert_eq!((MINIMUM_PAYMENT_FLOOR, MINIMUM_PAYMENT_DIVISOR), (2_500, 100));
}

// @spec NC-GYM-CARD-RULES-SETTLE-069
// The constant only: which statements are searched is tested with settlement.
#[test]
fn a_repeated_late_fee_is_looked_for_in_six_statements() {
    assert_eq!(LATE_FEE_CYCLES, 6);
}

// @spec NC-GYM-CARD-RULES-WIRE-106
#[test]
fn an_approval_slot_is_laid_out_as_the_rules_say() {
    check_slot_view!(
        Approval, ApprovalSlot, APPROVAL, legs set_legs u8, mcc set_mcc u16, request_amount set_request_amount u32, request_s set_request_s u32,
        merchant set_merchant u32, clearing_amount set_clearing_amount u32, clearing_s set_clearing_s u32, state set_state u8,
        response set_response u8, flags set_flags u8, hold set_hold u32, posted set_posted u32, settled_s set_settled_s u32,
    );
}

// @spec NC-GYM-CARD-RULES-WIRE-039, NC-GYM-CARD-RULES-WIRE-040
#[test]
fn the_two_payloads_are_laid_out_as_the_rules_say() {
    check_view!(AccountOpenPayload, ACCOUNT_OPEN, cycle_day set_cycle_day u8);
    check_view!(
        LegPayload, LEG, account_slot set_account_slot u32, approval_slot set_approval_slot u32, merchant set_merchant u32, mcc set_mcc u16,
        issuer set_issuer u16,
    );
}

// @spec NC-GYM-CARD-RULES-WIRE-102, NC-GYM-CARD-RULES-WIRE-103, NC-GYM-CARD-RULES-WIRE-104, NC-GYM-CARD-RULES-WIRE-105, NC-GYM-CARD-RULES-WIRE-106
#[test]
fn a_byte_of_a_slot_is_named_by_its_field_or_as_reserved() {
    for (kind, version) in SlotKind::ALL.into_iter().flat_map(|k| [(k, 1), (k, 2), (k, 3), (k, 4), (k, 5)]) {
        let table: Vec<Row> = fields(kind, version).iter().map(|f| (f.name, f.offset, f.width, f.signed)).collect();
        assert_eq!(table, rows(kind, version), "{kind:?} at version {version}");
        for (f, r) in fields(kind, version).iter().zip(rows(kind, version)) {
            assert_eq!(f.bits, bits(rows(kind, version), r), "{} at version {version}", f.name);
        }
        for byte in 0..64 {
            match (byte_name(kind, byte, version), row_of(rows(kind, version), byte)) {
                (Some(ByteName::Field(f)), Some(r)) => assert_eq!((f.name, f.range()), (r.0, r.1..r.1 + r.2), "version {version}"),
                (Some(ByteName::Reserved(r)), None) => {
                    assert!(r.contains(&byte) && reserved(kind, version).contains(&r), "{kind:?} at version {version}, byte {byte}");
                    assert!(r.clone().all(|b| row_of(rows(kind, version), b).is_none()), "{kind:?} at version {version}, byte {byte}");
                }
                (got, want) => panic!("{kind:?} at version {version}, byte {byte}: {got:?}, expected {want:?}"),
            }
        }
        assert_eq!(byte_name(kind, 64, version), None, "{kind:?} at version {version}");
        assert_eq!(byte_name(kind, usize::MAX, version), None, "{kind:?} at version {version}");
    }
}

// @spec NC-GYM-CARD-RULES-WIRE-102, NC-GYM-CARD-RULES-WIRE-103, NC-GYM-CARD-RULES-WIRE-104, NC-GYM-CARD-RULES-WIRE-105, NC-GYM-CARD-RULES-WIRE-106
#[test]
fn a_field_is_found_by_name_read_with_its_sign_and_written_at_its_width() {
    for (kind, version) in SlotKind::ALL.into_iter().flat_map(|k| [(k, 1), (k, 2), (k, 3), (k, 4), (k, 5)]) {
        for row in rows(kind, version) {
            let (&(name, at, width, signed), bits) = (row, bits(rows(kind, version), row));
            let f = field(kind, name, version).unwrap_or_else(|| panic!("{kind:?} has no {name}"));
            assert_eq!((f.name, f.offset, f.width, f.signed), (name, at, width, signed));
            let ones = [0xFFu8; 64];
            let all = (1i128 << bits.len()) - 1;
            assert_eq!(f.read(&ones), if signed { -1 } else { all }, "{name}");
            let mut b = ones;
            f.write(&mut b, 0x1_0000_0000_0000_0000_i128 + 5);
            assert_eq!(b, with_bits(&ones, (at, width), bits, 5), "{name} writes its low bits and no other bit");
            assert_eq!(f.read(&b), 5, "{name}");
            f.write(&mut b, -2);
            assert_eq!(f.read(&b), if signed { -2 } else { all - 1 }, "{name}");
        }
        assert_eq!(field(kind, "no_such_field", version), None);
        assert_eq!(field(kind, "", version), None);
    }
    assert_eq!(field(SlotKind::World, "hold", 1), None);
}

// @spec NC-GYM-CARD-RULES-WIRE-107, NC-GYM-CARD-RULES-WIRE-109
#[test]
fn entry_i_of_the_decision_log_is_bits_4i_to_4i_plus_3() {
    let log = 0xFEDC_BA98_7654_3210u64;
    for i in 0..16 {
        assert_eq!(u32::from(log_entry(log, i)), i);
        for code in 0..16u8 {
            let want = log & !(0xF << (4 * i)) | u64::from(code) << (4 * i);
            assert_eq!(with_log_entry(log, i, code), want, "entry {i}, code {code}");
            assert_eq!(log_entry(want, i), code);
        }
    }
    assert_eq!(with_log_entry(0, 15, response::DECLINED_NO_ROUTE), 0x4000_0000_0000_0000);
    assert_eq!(with_log_entry(0, 1, 0xF3), 0x30, "only the low 4 bits of a code are taken");
    for i in [16, 17, 32, u32::MAX] {
        assert_eq!(log_entry(u64::MAX, i), 0);
        assert_eq!(with_log_entry(log, i, 9), log);
    }
    assert_eq!(LOG_ENTRIES, 16);
}

// @spec NC-GYM-CARD-RULES-WIRE-108, NC-GYM-CARD-RULES-WIRE-109, NC-GYM-CARD-RULES-WIRE-110, NC-GYM-CARD-RULES-WIRE-111, NC-GYM-CARD-RULES-LIFE-007, NC-GYM-CARD-RULES-LIFE-008, NC-GYM-CARD-RULES-LIMIT-013
// Codes only, for LIFE-007, LIFE-008 and LIMIT-013: that a run holds no other value is tested with settlement.
#[test]
fn codes_states_and_bits_have_the_values_and_names_of_the_rules() {
    assert_eq!([state::PENDING, state::OPEN, state::CLEARED, state::DECLINED, state::EXPIRED], [0, 1, 2, 3, 4]);
    assert_eq!([0, 1, 2, 3, 4, 5, 255].map(state::name), ["PENDING", "OPEN", "CLEARED", "DECLINED", "EXPIRED", "?", "?"]);
    assert_eq!(
        [
            response::NONE,
            response::APPROVED,
            response::DECLINED_FUNDS,
            response::DECLINED_NOT_OPEN,
            response::DECLINED_NO_ROUTE,
            response::DECLINED_LIMIT,
            response::UNLOGGED
        ],
        [0, 1, 2, 3, 4, 5, 15]
    );
    assert_eq!(
        [1, 2, 3, 4, 5, 15, 6].map(response::name),
        ["APPROVED", "DECLINED_FUNDS", "DECLINED_NOT_OPEN", "DECLINED_NO_ROUTE", "DECLINED_LIMIT", "UNLOGGED", "?"]
    );
    assert_eq!((legs::AUTH_RECORD, legs::CLEARING), (0b01, 0b10));
    assert_eq!((wire::flags::NO_APPROVAL, wire::flags::OVER_CLEARED, wire::flags::AFTER_END), (0b001, 0b010, 0b100));
    assert_eq!(response::name(0), "NONE");
    assert_eq!((ACCOUNT_IS_OPEN, STATEMENT_IS_CUT), (1, 1));
    assert_eq!((MAX_AMOUNT, MAX_CYCLE_DAY, LAYOUT_ID, PROFILE_ID), (99_999_999, 28, 0xA0, 0x8020));
}
