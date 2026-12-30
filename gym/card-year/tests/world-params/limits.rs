// lane: world-params
//! What rules version 5 adds (`world-design.md` §2.7, §6.1): the settings of the request limits, the set `limits`, the
//! seven further lines of the manifest, and what the reader and the commands do with a manifest of version 5 that lacks one.

use super::fees::{default_fees, own_payments, refused_text, text_with_fees, FEE_LINES};
use super::holds::{default_holds, every_command_refuses, own_fees, refused_everywhere, text_with_holds, HOLD_LINES, HOLD_NAMES, NEVER_CLEARED};
use super::pay::{after, defaults, payers, text_of, text_with_additions, without, ADDED, PAYMENT_LINES};
use super::*;
use nc_gym_card::world::{PayerClass, LIMIT_SETTINGS};

/// The names of the five parameter lines that only rules version 5 has.
pub(super) const LIMIT_NAMES: [&str; 5] =
    ["request_limit_permille", "request_limit_min", "request_limit_max", "request_limit_first_day", "request_limit_spread_days"];
/// The names of its lines among the record counts and among the world's counts.
pub(super) const LIMIT_SET: &str = "records_limit_set";
pub(super) const BEYOND: &str = "limits_beyond_range";

/// The defaults of §2.7.
pub(super) fn default_limits() -> LimitParams {
    LimitParams {
        request_limit_permille: 500,
        request_limit_min: 10,
        request_limit_max: 40,
        request_limit_first_day: 14,
        request_limit_spread_days: 14,
    }
}

/// The lines of the defaults, as §6.1 prints them.
pub(super) const LIMIT_LINES: &str = "\
request_limit_permille = 500
request_limit_min = 10
request_limit_max = 40
request_limit_first_day = 14
request_limit_spread_days = 14
";
pub(super) const LIMIT_SET_LINE: &str = "records_limit_set = 488\n";
pub(super) const BEYOND_LINE: &str = "limits_beyond_range = 23\n";

/// The printed manifest with the lines of version 5, under any rules version.
fn text_with_limits(rules_version: &str) -> String {
    let text = after(&text_with_holds(rules_version), "uncleared_permille", LIMIT_LINES);
    let text = after(&text, "records_payment", LIMIT_SET_LINE);
    after(&text, NEVER_CLEARED, BEYOND_LINE)
}

pub(super) fn text_5() -> String {
    text_with_limits("5")
}

/// The values of [`text_5`].
pub(super) fn manifest_5() -> Manifest {
    let mut m = holds::manifest_4();
    m.params.rules = Rules::V5(defaults(), default_fees(), default_holds(), default_limits());
    (m.records.limit_set, m.world.limits_beyond_range) = (488, 23);
    m
}

/// The default world at version 5 with these limit settings.
fn with_limits(limits: LimitParams) -> WorldParams {
    WorldParams { rules: Rules::V5(defaults(), default_fees(), default_holds(), limits), ..slice_literal() }
}

/// The default limit settings with one of them at `value`.
fn one(name: &str, value: u32) -> LimitParams {
    let mut limits = default_limits();
    let field = match name {
        "request_limit_permille" => &mut limits.request_limit_permille,
        "request_limit_min" => &mut limits.request_limit_min,
        "request_limit_max" => &mut limits.request_limit_max,
        "request_limit_first_day" => &mut limits.request_limit_first_day,
        "request_limit_spread_days" => &mut limits.request_limit_spread_days,
        other => panic!("{other} is no limit setting"),
    };
    *field = value;
    limits
}

/// Limit settings of which none has its default value.
fn own_limits() -> LimitParams {
    LimitParams { request_limit_permille: 1, request_limit_min: 2, request_limit_max: 3, request_limit_first_day: 4, request_limit_spread_days: 5 }
}

fn own_holds() -> HoldParams {
    HoldParams { hold_days: 9, uncleared_permille: 0 }
}

// ----------------------------------------------------------------------- the set and the rules version

// @spec NC-GYM-CARD-WORLD-405
#[test]
fn the_set_limits_is_the_small_world_of_a_year_that_the_design_describes() {
    let payer = |name: usize, weight| PayerClass { behaviour: payers([1; 7])[name].behaviour, weight };
    let payments = PaymentParams {
        // full, minimum, part, short, late, stop
        payer_classes: vec![payer(0, 4), payer(1, 3), payer(2, 1), payer(3, 1), payer(4, 2), payer(5, 1)],
        payment_stop_max: 4,
        payment_edge_permille: 250,
        ..defaults()
    };
    let limits = LimitParams {
        request_limit_permille: 700,
        request_limit_min: 4,
        request_limit_max: 12,
        request_limit_first_day: 213,
        request_limit_spread_days: 28,
    };
    let expected = WorldParams {
        rules: Rules::V5(payments, default_fees(), HoldParams { hold_days: 7, uncleared_permille: 50 }, limits),
        accounts: 24,
        end_date: 21_549, // 2028-12-31
        settlement_period_s: 86_400,
        approvals_per_account: 256,
        limit_bands: vec![LimitBand { weight: 1, low: 300_000, high: 900_000 }],
        activity_classes: [200, 600].map(|rate| ActivityClass { weight: 1, rate }).to_vec(),
        burst_size_max: 8,
        ..slice_literal()
    };
    assert_eq!(WorldParams::limits(), expected);
    let lines = expected.lines();
    assert_eq!((line(&lines, "start_date"), line(&lines, "end_date")), ("2028-01-01", "2028-12-31"));
    assert_eq!((expected.days(), expected.statements_per_account()), (366, 12));
    assert_eq!(expected.validate(), Ok(()));
}

// @spec NC-GYM-CARD-WORLD-406
#[test]
fn rules_version_5_gives_the_default_settings_a_version_lacks_keeps_those_it_has_and_changes_nothing_else() {
    assert_eq!(LimitParams::default(), default_limits());
    assert_eq!(LIMIT_SETTINGS, LIMIT_NAMES);
    for (before, payments, fees, holds) in [
        (Rules::V1, defaults(), default_fees(), default_holds()),
        (Rules::V2(own_payments()), own_payments(), default_fees(), default_holds()),
        (Rules::V3(own_payments(), own_fees()), own_payments(), own_fees(), default_holds()),
        (Rules::V4(own_payments(), own_fees(), own_holds()), own_payments(), own_fees(), own_holds()),
        (Rules::of(6), defaults(), default_fees(), default_holds()),
    ] {
        let mut p = WorldParams { rules: before, ..small() };
        assert_eq!(p.set_rules_version(5), Ok(()));
        assert_eq!(p, WorldParams { rules: Rules::V5(payments, fees, holds, default_limits()), ..small() });
    }
}

// @spec NC-GYM-CARD-WORLD-407
#[test]
fn rules_version_5_changes_nothing_of_parameters_that_have_it() {
    let own = WorldParams { rules: Rules::V5(own_payments(), own_fees(), own_holds(), own_limits()), ..small() };
    let mut p = own.clone();
    assert_eq!(p.set_rules_version(5), Ok(()));
    assert_eq!(p, own);
}

// @spec NC-GYM-CARD-WORLD-408, NC-GYM-CARD-WORLD-343, NC-GYM-CARD-WORLD-372, NC-GYM-CARD-WORLD-373
#[test]
fn a_lower_rules_version_removes_the_limit_settings_and_what_it_does_not_have_and_keeps_the_rest() {
    for (version, rules) in [
        (4, Rules::V4(own_payments(), own_fees(), own_holds())),
        (3, Rules::V3(own_payments(), own_fees())),
        (2, Rules::V2(own_payments())),
        (1, Rules::V1),
    ] {
        let mut p = WorldParams { rules: Rules::V5(own_payments(), own_fees(), own_holds(), own_limits()), ..small() };
        assert_eq!(p.set_rules_version(version), Ok(()));
        assert_eq!(p, WorldParams { rules, ..small() }, "version {version}");
    }
}

// ------------------------------------------------------------------------------ setting the limit settings

// @spec NC-GYM-CARD-WORLD-409
#[test]
fn a_limit_setting_at_any_version_but_5_is_exit_64_names_the_setting_and_changes_nothing() {
    let of_4 = Rules::V4(defaults(), default_fees(), default_holds());
    for rules in [Rules::V1, Rules::V2(defaults()), Rules::V3(defaults(), default_fees()), of_4, Rules::of(0), Rules::of(6)] {
        for name in LIMIT_NAMES {
            for value in ["10", "0", "", "nonsense"] {
                let own = WorldParams { rules: rules.clone(), ..small() };
                let mut p = own.clone();
                let message = refused(p.set(name, value), 64, name);
                // Known, and not of this version: not the answer to a name that no version has.
                assert!(names(&message, name) && !message.contains("unknown"), "{message:?}");
                assert_eq!(p, own, "{name}");
            }
        }
    }
}

// @spec NC-GYM-CARD-WORLD-201, NC-GYM-CARD-WORLD-244, NC-GYM-CARD-WORLD-344, NC-GYM-CARD-WORLD-374
#[test]
fn at_version_5_every_setting_of_every_version_can_be_set_each_alone() {
    let mut p = WorldParams { rules: Rules::V5(own_payments(), own_fees(), own_holds(), own_limits()), ..small() };
    let set = |p: &mut WorldParams, lines: &str| {
        for l in lines.lines() {
            let (name, value) = l.split_once(" = ").unwrap();
            assert_eq!(p.set(name, value), Ok(()), "{name}");
        }
    };
    set(&mut p, PAYMENT_LINES);
    assert_eq!(p.rules, Rules::V5(defaults(), own_fees(), own_holds(), own_limits()));
    set(&mut p, FEE_LINES);
    assert_eq!(p.rules, Rules::V5(defaults(), default_fees(), own_holds(), own_limits()));
    set(&mut p, HOLD_LINES);
    assert_eq!(p.rules, Rules::V5(defaults(), default_fees(), default_holds(), own_limits()));
    let mut limits = own_limits();
    for name in LIMIT_NAMES {
        // The ranges and the joined rule are left to `validate`.
        for value in [u32::MAX, 0, 77] {
            p.set(name, &value.to_string()).unwrap();
            let field = match name {
                "request_limit_permille" => &mut limits.request_limit_permille,
                "request_limit_min" => &mut limits.request_limit_min,
                "request_limit_max" => &mut limits.request_limit_max,
                "request_limit_first_day" => &mut limits.request_limit_first_day,
                _ => &mut limits.request_limit_spread_days,
            };
            *field = value;
            assert_eq!(p.rules, Rules::V5(defaults(), default_fees(), default_holds(), limits.clone()), "{name} = {value}");
        }
    }
    set(&mut p, LIMIT_LINES);
    assert_eq!(p, WorldParams { rules: Rules::V5(defaults(), default_fees(), default_holds(), default_limits()), ..small() });
}

// @spec NC-GYM-CARD-WORLD-201
#[test]
fn a_limit_setting_that_is_not_in_the_manifests_text_form_is_exit_64_and_changes_nothing() {
    let own = with_limits(own_limits());
    for name in LIMIT_NAMES {
        for value in ["", " ", "-1", "+1", "01", "1 ", " 1", "1_0", "1.5", "ten", "4294967306", "99999999999999999999999"] {
            let mut p = own.clone();
            refused(p.set(name, value), 64, &format!("{name} = {value:?}"));
            assert_eq!(p, own, "{name} = {value:?}");
        }
    }
}

// @spec NC-GYM-CARD-WORLD-410, NC-GYM-CARD-WORLD-005, NC-GYM-CARD-WORLD-199
#[test]
fn a_limit_setting_outside_its_range_is_exit_64_and_named_by_validate_and_generate_whatever_the_target_holds() {
    let no_other = "hold_days";
    for value in [1_001, 1 << 16, u32::MAX] {
        refused_everywhere("limit-range", &with_limits(one("request_limit_permille", value)), "request_limit_permille", no_other);
    }
    // A lowest limit of 0 is below the highest and one above 65,535 above it; a highest of 0 the other way round. The other
    // of the two is chosen so that the joined rule would let the pair pass.
    for value in [0, 65_536, u32::MAX] {
        let min = LimitParams { request_limit_min: value, request_limit_max: if value == 0 { 40 } else { 65_535 }, ..default_limits() };
        refused_everywhere("limit-range", &with_limits(min), "request_limit_min", "request_limit_max");
        let max = LimitParams { request_limit_min: 1, request_limit_max: value, ..default_limits() };
        refused_everywhere("limit-range", &with_limits(max), "request_limit_max", "request_limit_min");
    }
    for value in [3_661, 1 << 16, u32::MAX] {
        refused_everywhere("limit-range", &with_limits(one("request_limit_first_day", value)), "request_limit_first_day", no_other);
    }
    for value in [0, 367, 1 << 16, u32::MAX] {
        refused_everywhere("limit-range", &with_limits(one("request_limit_spread_days", value)), "request_limit_spread_days", no_other);
    }
    // Also where no account is given a limit.
    let nobody = LimitParams { request_limit_permille: 0, request_limit_spread_days: 0, ..default_limits() };
    refused_everywhere("limit-range", &with_limits(nobody), "request_limit_spread_days", no_other);
}

// @spec NC-GYM-CARD-WORLD-411
#[test]
fn a_lowest_limit_above_the_highest_is_exit_64_and_named() {
    for (min, max) in [(41, 40), (2, 1), (65_535, 65_534), (65_535, 1)] {
        for permille in [0, 1_000] {
            let limits = LimitParams { request_limit_permille: permille, request_limit_min: min, request_limit_max: max, ..default_limits() };
            refused_everywhere("limit-order", &with_limits(limits), "request_limit_min", "request_limit_first_day");
        }
    }
}

// @spec NC-GYM-CARD-WORLD-412, NC-GYM-CARD-WORLD-004, NC-GYM-CARD-WORLD-216
#[test]
fn limit_settings_on_the_edge_of_their_accepted_values_are_accepted_and_read_back() {
    let pair = |min, max| LimitParams { request_limit_min: min, request_limit_max: max, ..default_limits() };
    let mut all = vec![pair(1, 1), pair(65_535, 65_535), pair(1, 65_535), pair(17, 17)];
    for (name, values) in [
        ("request_limit_permille", [0, 1, 1_000]),
        // The range has 31 days: from 31 on a limit would lie beyond it.
        ("request_limit_first_day", [0, 31, 3_660]),
        ("request_limit_spread_days", [1, 2, 366]),
    ] {
        all.extend(values.map(|value| one(name, value)));
    }
    for limits in all {
        let params = with_limits(limits);
        assert_eq!(params.validate(), Ok(()), "{:?}", params.rules.limits());
        let m = Manifest { params, ..manifest_5() };
        assert_eq!(Manifest::parse(&m.to_bytes()), Ok(m));
    }
}

// @spec NC-GYM-CARD-WORLD-235, NC-GYM-CARD-WORLD-411
#[test]
fn the_ranges_of_the_limit_settings_come_after_the_term_and_their_joined_rule_last_but_for_the_slot_count() {
    let first_only = |p: WorldParams, first: &str, second: &str| {
        let message = refused(p.validate(), 64, &format!("{first} before {second}"));
        assert!(names(&message, first) && !names(&message, second), "{first} before {second}: {message}");
    };
    let wrong = [
        ("request_limit_permille", 1_001),
        ("request_limit_min", 0),
        ("request_limit_max", 0),
        ("request_limit_first_day", 3_661),
        ("request_limit_spread_days", 0),
    ];
    // In line order among themselves.
    for pair in wrong.windows(2) {
        let mut p = with_limits(default_limits());
        for (name, value) in pair {
            p.set(name, &value.to_string()).unwrap();
        }
        first_only(p, pair[0].0, pair[1].0);
    }
    let all_wrong = LimitParams { request_limit_permille: 1_001, request_limit_min: 0, request_limit_max: 0, request_limit_first_day: 3_661, request_limit_spread_days: 0 };
    let holds = HoldParams { uncleared_permille: 1_001, ..default_holds() };
    let rules = Rules::V5(defaults(), default_fees(), holds, all_wrong);
    first_only(WorldParams { rules, ..slice_literal() }, "uncleared_permille", "request_limit_permille");
    // Every range comes before every joined rule, that of the term included.
    let spread = one("request_limit_spread_days", 0);
    first_only(WorldParams { end_date: 21_183, ..with_limits(spread.clone()) }, "request_limit_spread_days", "end_date");
    let short_term = |limits| WorldParams { rules: Rules::V5(defaults(), default_fees(), HoldParams { hold_days: 4, ..default_holds() }, limits), ..slice_literal() };
    first_only(short_term(spread), "request_limit_spread_days", "hold_days");
    // The lowest above the highest is judged behind every other joined rule, and before the limit on `slot_count`.
    let above = || with_limits(one("request_limit_min", 41));
    first_only(short_term(one("request_limit_min", 41)), "hold_days", "request_limit_min");
    first_only(WorldParams { end_date: 21_183, ..above() }, "end_date", "request_limit_min");
    first_only(WorldParams { cycle_day_min: 6, cycle_day_max: 5, ..above() }, "cycle_day_min", "request_limit_min");
    first_only(WorldParams { activity_classes: vec![ActivityClass { weight: 1, rate: 24_001 }], ..above() }, "activity_classes", "request_limit_min");
    first_only(WorldParams { burst_size_min: 4, burst_size_max: 3, ..above() }, "burst_size_min", "request_limit_min");
    first_only(WorldParams { burst_size_max: 3, burst_gap_max_s: 43_201, ..above() }, "burst_gap_max_s", "request_limit_min");
    first_only(WorldParams { accounts: 65_537, approvals_per_account: 65_532, ..above() }, "request_limit_min", "slot_count");
}

// --------------------------------------------------------------------------------- the manifest's writer

// @spec NC-GYM-CARD-WORLD-423, NC-GYM-CARD-WORLD-424, NC-GYM-CARD-WORLD-091, NC-GYM-CARD-WORLD-273, NC-GYM-CARD-WORLD-276, NC-GYM-CARD-WORLD-358, NC-GYM-CARD-WORLD-381, NC-GYM-CARD-WORLD-382
#[test]
fn a_version_5_manifest_is_the_version_4_text_with_five_parameters_and_two_counts_more() {
    let text = text_5();
    assert_eq!(text.lines().count(), SLICE_MANIFEST.lines().count() + 22);
    assert_eq!(text_of(&manifest_5()), text);
    let names: Vec<_> = text.lines().map(|l| l.split_once(" = ").unwrap().0).collect();
    let at = |name: &str| names.iter().position(|n| *n == name).unwrap();
    let from = at("payment_edge_permille");
    let parameters = ["payment_edge_permille", "late_fee_first", "late_fee_repeat", "hold_days", "uncleared_permille"];
    assert_eq!(names[from..from + 11], [&parameters[..], &LIMIT_NAMES, &["statements_per_account"]].concat());
    let from = at("records_clearing");
    assert_eq!(names[from..from + 4], ["records_clearing", "records_payment", LIMIT_SET, "records_tick"]);
    let from = at("payments_beyond_range");
    assert_eq!(names[from..from + 4], ["payments_beyond_range", NEVER_CLEARED, BEYOND, "ingress_bytes"]);
    let whole = String::from_utf8(manifest_5().to_bytes()).unwrap();
    assert_eq!(whole, stated(&text));
}

// @spec NC-GYM-CARD-WORLD-428, NC-GYM-CARD-WORLD-219
#[test]
fn the_parameter_lines_of_version_5_go_on_to_the_days_of_the_spread() {
    let lines = with_limits(default_limits()).lines();
    assert_eq!(lines, format!("{}{PAYMENT_LINES}{FEE_LINES}{HOLD_LINES}{LIMIT_LINES}", parameter_lines()));
    assert!(text_5().contains(&format!("\n{lines}statements_per_account")), "as the manifest holds them");
    let own = with_limits(own_limits()).lines();
    let end = "\nrequest_limit_permille = 1\nrequest_limit_min = 2\nrequest_limit_max = 3\nrequest_limit_first_day = 4\nrequest_limit_spread_days = 5\n";
    assert!(own.ends_with(end), "{own}");
}

// @spec NC-GYM-CARD-WORLD-435, NC-GYM-CARD-WORLD-101
#[test]
fn a_limit_record_is_counted_in_its_own_line_and_in_the_total() {
    let mut counts = RecordCounts::default();
    for kind in [RecordKind::LimitSet, RecordKind::LimitSet, RecordKind::Payment] {
        counts.add(RecordClass::Data(kind));
    }
    counts.add(RecordClass::Other);
    assert_eq!(counts, RecordCounts { total: 4, limit_set: 2, payment: 1, other: 1, ..RecordCounts::default() });
}

// --------------------------------------------------------------------------------- the manifest's reader

// A reader that takes 5 for an unknown version reads the lines of version 1.
// @spec NC-GYM-CARD-WORLD-426, NC-GYM-CARD-WORLD-431, NC-GYM-CARD-WORLD-279, NC-GYM-CARD-WORLD-360, NC-GYM-CARD-WORLD-384
#[test]
fn a_manifest_that_says_version_5_with_the_lines_of_a_lower_version_alone_is_exit_65() {
    let lower = || [with(SLICE_MANIFEST, "rules_version", "5"), text_with_additions("5"), text_with_fees("5"), text_with_holds("5")];
    for (text, version) in lower().iter().zip(1..) {
        refused_text(&format!("the lines of version {version}"), text);
    }
    for (kind, further) in [("mutated", MUTATED_LINES), ("edited", EDITED_LINES)] {
        for base in lower() {
            refused_text(kind, &(with(&base, "kind", kind) + further));
        }
    }
}

// @spec NC-GYM-CARD-WORLD-426, NC-GYM-CARD-WORLD-431, NC-GYM-CARD-WORLD-279, NC-GYM-CARD-WORLD-360, NC-GYM-CARD-WORLD-384, NC-GYM-CARD-WORLD-339
#[test]
fn a_version_5_manifest_that_lacks_any_line_that_a_lower_version_does_not_have_is_exit_65() {
    let full = text_5();
    let own: Vec<&str> = LIMIT_NAMES.into_iter().chain([LIMIT_SET, BEYOND]).collect();
    let older = ADDED.into_iter().chain(["late_fee_first", "late_fee_repeat"]).chain(HOLD_NAMES).chain([NEVER_CLEARED]);
    let mut texts: Vec<_> = older.chain(own.iter().copied()).map(|name| (format!("without {name}"), without(&full, name))).collect();
    texts.push(("without the five settings".to_owned(), LIMIT_NAMES.iter().fold(full.clone(), |text, name| without(&text, name))));
    texts.push(("without both counts".to_owned(), without(&without(&full, LIMIT_SET), BEYOND)));
    all_refused(&full, texts);
    for (kind, further) in [("mutated", MUTATED_LINES), ("edited", EDITED_LINES)] {
        let full = with(&full, "kind", kind) + further;
        all_refused(&full, own.iter().map(|name| (format!("{kind} without {name}"), without(&full, name))));
    }
}

// @spec NC-GYM-CARD-WORLD-425, NC-GYM-CARD-WORLD-431, NC-GYM-CARD-WORLD-339
#[test]
fn a_manifest_of_another_version_with_a_line_of_version_5_is_exit_65_whatever_its_value() {
    for version in ["1", "2", "3", "4", "0", "6", "4294967295"] {
        let base = match version {
            "2" => text_with_additions("2"),
            "3" => text_with_fees("3"),
            "4" => text_with_holds("4"),
            other => with(SLICE_MANIFEST, "rules_version", other),
        };
        // Where version 5 has the lines, as far as this version has a line there.
        let (parameter, records, count) = match version {
            "2" => ("payment_edge_permille", "records_payment", "payments_beyond_range"),
            "3" => ("late_fee_repeat", "records_payment", "payments_beyond_range"),
            "4" => ("uncleared_permille", "records_payment", NEVER_CLEARED),
            _ => ("prompt_max_s", "records_clearing", "clearings_beyond_range"),
        };
        let mut texts = Vec::new();
        for value in ["0", "10", "500", "65536", "18446744073709551615", ""] {
            let places = LIMIT_NAMES.map(|name| (parameter, name)).into_iter().chain([(records, LIMIT_SET), (count, BEYOND)]);
            for (place, name) in places {
                let further = format!("{name} = {value}\n");
                texts.push((format!("{further:?} at version {version}"), after(&base, place, &further)));
                texts.push((format!("{further:?} at the end, at version {version}"), format!("{base}{further}")));
            }
        }
        let settings = after(&base, parameter, LIMIT_LINES);
        texts.push((format!("the five settings at version {version}"), settings.clone()));
        texts.push((format!("all seven at version {version}"), after(&after(&settings, records, LIMIT_SET_LINE), count, BEYOND_LINE)));
        all_refused(&base, texts);
    }
}

// @spec NC-GYM-CARD-WORLD-427, NC-GYM-CARD-WORLD-431, NC-GYM-CARD-WORLD-216, NC-GYM-CARD-WORLD-339, NC-GYM-CARD-WORLD-361, NC-GYM-CARD-WORLD-385
#[test]
fn a_version_5_manifest_with_a_setting_that_validate_refuses_or_none_at_all_is_exit_65() {
    let base = text_5();
    let mut texts = Vec::new();
    // Values that are accepted ones once their high bits are cut off stand among them.
    let permille = ["1001", "66036", "4294967796", "18446744073709552116", "-1", "", "0500"];
    let min = ["0", "41", "65536", "65546", "4294967306", "18446744073709551626", "-1", "", "010"];
    let max = ["0", "9", "65536", "65576", "4294967336", "18446744073709551656", "-1", "", "040"];
    let first = ["3661", "65550", "4294967310", "18446744073709551630", "-1", "", "014"];
    let spread = ["0", "367", "65550", "4294967310", "18446744073709551630", "-1", "", "014"];
    for (name, values) in LIMIT_NAMES.into_iter().zip([&permille[..], &min, &max, &first, &spread]) {
        texts.extend(values.iter().map(|value| (format!("{name} = {value:?}"), with(&base, name, value))));
    }
    for (name, values) in [("hold_days", ["0", "4", "3661"]), ("uncleared_permille", ["1001", "", "-1"]), ("late_fee_first", ["65536", "", "-1"])] {
        texts.extend(values.iter().map(|value| (format!("{name} = {value:?}"), with(&base, name, value))));
    }
    for name in [LIMIT_SET, BEYOND] {
        for value in ["-1", "", "07", "18446744073709551616"] {
            texts.push((format!("{name} = {value:?}"), with(&base, name, value)));
        }
    }
    all_refused(&base, texts);
    // The bounds themselves, and counts that add up to nothing: `check` is the one that judges counts.
    for (name, value) in [
        ("request_limit_permille", "0"),
        ("request_limit_permille", "1000"),
        ("request_limit_min", "1"),
        ("request_limit_min", "40"),
        ("request_limit_max", "10"),
        ("request_limit_max", "65535"),
        ("request_limit_first_day", "0"),
        ("request_limit_first_day", "3660"),
        ("request_limit_spread_days", "1"),
        ("request_limit_spread_days", "366"),
        (LIMIT_SET, "18446744073709551615"),
        (BEYOND, "18446744073709551615"),
    ] {
        let text = with(&base, name, value);
        assert_eq!(text_of(&Manifest::parse(stated(&text).as_bytes()).unwrap()), text, "{name} = {value}");
    }
}

// @spec NC-GYM-CARD-WORLD-217, NC-GYM-CARD-WORLD-443
#[test]
fn a_mutated_manifest_may_name_the_kinds_of_version_5_at_version_5_only() {
    for kind in [
        "limit_repeated",
        "limit_changed",
        "limit_out_of_range",
        "limit_bad_timestamp",
        "limit_payload_nonzero",
        "limit_before_opening",
        "request_repeated_after_limit",
    ] {
        let further = MUTATED_LINES.replace("corrupt_tick", kind);
        let accepted = with(&text_5(), "kind", "mutated") + &further;
        let m = Manifest::parse(stated(&accepted).as_bytes()).unwrap_or_else(|e| panic!("{kind}: {e:?}"));
        assert_eq!(text_of(&m), accepted);
        all_refused(&accepted, [("before an older kind".to_owned(), accepted.replace("drop_leg", "clearing_after_expiry").replace(kind, "drop_leg"))]);
        let lower = [("1", SLICE_MANIFEST.to_owned()), ("2", text_with_additions("2")), ("3", text_with_fees("3")), ("4", text_with_holds("4"))];
        for (version, text) in lower.into_iter().chain([("6", with(SLICE_MANIFEST, "rules_version", "6"))]) {
            refused_text(&format!("{kind} at version {version}"), &(with(&text, "kind", "mutated") + &further));
        }
    }
}

// ------------------------------------------------------------------------------------ through the generator

/// The records of a stream whose data records have this `category_code`.
fn of_code(dir: &Path, code: u16) -> usize {
    let records = file_records(&dir.join("ingress.bin"));
    records.iter().filter(|r| r[22] == 0x01 && r[20..22] == code.to_le_bytes()).count()
}

// @spec NC-GYM-CARD-WORLD-417, NC-GYM-CARD-WORLD-424, NC-GYM-CARD-WORLD-382, NC-GYM-CARD-WORLD-386
#[test]
fn a_generated_version_5_manifest_states_its_settings_and_counts_every_limit_once() {
    let root = scratch("limit-counts");
    // The range has two days, 0 and 1. No cycle closes in them, so the model is asked for no statement.
    for (permille, first, spread, written, beyond) in [(0, 0, 1, 0, 0), (1_000, 0, 2, 9, 0), (1_000, 1, 1, 9, 0), (1_000, 2, 1, 0, 9), (1_000, 3_660, 366, 0, 9)] {
        let limits = LimitParams { request_limit_permille: permille, request_limit_first_day: first, request_limit_spread_days: spread, ..default_limits() };
        let rules = Rules::V5(defaults(), default_fees(), default_holds(), limits);
        let params = WorldParams { rules, accounts: 9, approvals_per_account: 40, cycle_day_min: 10, cycle_day_max: 10, ..small() };
        let dir = root.join(format!("{permille}-{first}-{spread}"));
        let m = generate_with(&params, &dir, &mut TwoOfThree::default()).unwrap();
        let text = std::fs::read_to_string(dir.join("ingress.manifest")).unwrap();
        assert_eq!(text.as_bytes(), m.to_bytes());
        assert_eq!((line(&text, "rules_version"), line(&text, "request_limit_permille")), ("5", permille.to_string().as_str()));
        assert_eq!((line(&text, "request_limit_first_day"), line(&text, "request_limit_spread_days")), (first.to_string().as_str(), spread.to_string().as_str()));
        let count = |name: &str| line(&text, name).parse::<usize>().unwrap();
        assert_eq!((of_code(&dir, 6), count(LIMIT_SET), count(BEYOND)), (written, written, beyond), "{permille}, {first}, {spread}");
        assert_eq!(count("records_other"), 0);
        assert_eq!(count("requests_expected_approved"), count("clearings") + count("clearings_beyond_range") + count(NEVER_CLEARED));
    }
    // Some on each side of the end.
    let limits = LimitParams { request_limit_permille: 1_000, request_limit_first_day: 0, request_limit_spread_days: 4, ..default_limits() };
    let rules = Rules::V5(defaults(), default_fees(), default_holds(), limits);
    let params = WorldParams { rules, accounts: 40, approvals_per_account: 40, cycle_day_min: 10, cycle_day_max: 10, ..small() };
    let m = generate_with(&params, &root.join("both"), &mut TwoOfThree::default()).unwrap();
    assert_eq!(of_code(&root.join("both"), 6) as u64, m.records.limit_set);
    assert_eq!(m.records.limit_set + m.world.limits_beyond_range, 40);
    assert!(m.records.limit_set > 5 && m.world.limits_beyond_range > 5, "{m:?}");
}

// ------------------------------------------------------------------------- the commands over such a manifest

// @spec NC-GYM-CARD-WORLD-430, NC-GYM-CARD-WORLD-426
#[test]
fn every_command_over_a_manifest_that_says_version_5_with_the_lines_of_a_lower_one_exits_65_and_changes_no_file() {
    let root = scratch("says-5");
    for rules in [Rules::V1, Rules::V2(defaults()), Rules::V3(defaults(), default_fees()), Rules::V4(defaults(), default_fees(), default_holds())] {
        for has_run in [false, true] {
            let dir = root.join(format!("says-5-{}-{has_run}", rules.version()));
            generate(&WorldParams { rules: rules.clone(), ..small() }, &dir).unwrap();
            if has_run {
                let run = fees::card_year(&dir, "run --dir {}");
                assert_eq!(run.status.code(), Some(0), "{run:?}");
            }
            let manifest = dir.join("ingress.manifest");
            let lines = unstated(std::fs::read(&manifest).unwrap());
            std::fs::write(&manifest, stated(&with(&lines, "rules_version", "5"))).unwrap();
            every_command_refuses(&dir, &format!("the lines of version {}, a run before: {has_run}", rules.version()));
        }
    }
}

// @spec NC-GYM-CARD-WORLD-425, NC-GYM-CARD-WORLD-426, NC-GYM-CARD-WORLD-427
#[test]
fn every_command_over_a_generated_version_5_manifest_with_a_line_gone_or_out_of_range_exits_65_and_changes_no_file() {
    let root = scratch("lacks-one-of-5");
    let limits = LimitParams { request_limit_permille: 1_000, request_limit_first_day: 0, request_limit_spread_days: 1, ..default_limits() };
    let params = WorldParams { rules: Rules::V5(defaults(), default_fees(), default_holds(), limits), ..small() };
    let dir = root.join("damaged-5");
    let m = generate(&params, &dir).unwrap();
    assert_eq!(m.records.limit_set, 3);
    let manifest = dir.join("ingress.manifest");
    let lines = unstated(std::fs::read(&manifest).unwrap());
    let over = |text: &str, what: &str| {
        std::fs::write(&manifest, stated(text)).unwrap();
        every_command_refuses(&dir, what);
    };
    for name in LIMIT_NAMES.into_iter().chain([LIMIT_SET, BEYOND]) {
        over(&without(&lines, name), &format!("without {name}"));
    }
    over(&with(&lines, "request_limit_min", "41"), "the lowest limit above the highest");
    over(&with(&lines, "request_limit_spread_days", "0"), "a spread of no day");
    // The whole text said to be of a lower version, or of none.
    for version in ["4", "3", "2", "1", "6"] {
        over(&with(&lines, "rules_version", version), &format!("the lines of version 5 at version {version}"));
    }
    // The generator meets such a manifest in its target, and changes nothing either.
    let before = snapshot(&dir);
    assert_eq!(generate(&params, &dir).unwrap_err().exit, 65);
    assert_eq!(snapshot(&dir), before);
}
