// lane: world-params
//! What rules version 4 adds (`world-design.md` §2.6, §6.1): the term of a hold and the share never cleared, the set
//! `expiry`, the three further lines of the manifest, and what the reader and the commands do with a manifest of version 4
//! that lacks one.

use super::fees::{card_year, default_fees, files_but_locks, own_payments, refused_text, text_with_fees, FEE_LINES, FEE_NAMES};
use super::limits::default_limits;
use super::pay::{after, defaults, payers, text_of, text_with_additions, without, ADDED, PAYMENT_LINES};
use super::*;
use nc_gym_card::world::PayerClass;

/// The names of the two parameter lines that rules versions 4 and 5 have and no other version.
pub(super) const HOLD_NAMES: [&str; 2] = ["hold_days", "uncleared_permille"];
/// The name of its line among the world's counts.
pub(super) const NEVER_CLEARED: &str = "approvals_never_cleared";

/// The defaults of §2.6.
pub(super) fn default_holds() -> HoldParams {
    HoldParams { hold_days: 7, uncleared_permille: 10 }
}

/// The lines of the defaults, as §6.1 prints them.
pub(super) const HOLD_LINES: &str = "\
hold_days = 7
uncleared_permille = 10
";
pub(super) const NEVER_CLEARED_LINE: &str = "approvals_never_cleared = 205\n";

/// The printed manifest with the lines of version 4, under any rules version.
pub(super) fn text_with_holds(rules_version: &str) -> String {
    let text = after(&text_with_fees(rules_version), "late_fee_repeat", HOLD_LINES);
    after(&text, "payments_beyond_range", NEVER_CLEARED_LINE)
}

pub(super) fn text_4() -> String {
    text_with_holds("4")
}

/// The values of [`text_4`].
pub(super) fn manifest_4() -> Manifest {
    let mut m = pay::manifest_2();
    m.params.rules = Rules::V4(defaults(), default_fees(), default_holds());
    m.world.approvals_never_cleared = 205;
    m
}

/// The default world at version 4 with these hold settings.
fn with_holds(hold_days: u32, uncleared_permille: u32) -> WorldParams {
    WorldParams { rules: Rules::V4(defaults(), default_fees(), HoldParams { hold_days, uncleared_permille }), ..slice_literal() }
}

/// As [`with_holds`], at version 5 with the default limit settings.
fn with_holds_at_5(hold_days: u32, uncleared_permille: u32) -> WorldParams {
    WorldParams { rules: Rules::V5(defaults(), default_fees(), HoldParams { hold_days, uncleared_permille }, default_limits()), ..slice_literal() }
}

/// Fee amounts that are not the defaults.
pub(super) fn own_fees() -> LateFeeParams {
    LateFeeParams { late_fee_first: 7, late_fee_repeat: 0 }
}

// ----------------------------------------------------------------------- the set and the rules version

// @spec NC-GYM-CARD-WORLD-369
#[test]
fn the_set_expiry_is_the_small_world_of_ten_weeks_that_the_design_describes() {
    let payer = |name: usize, weight| PayerClass { behaviour: payers([1; 7])[name].behaviour, weight };
    let payments = PaymentParams {
        // full, minimum, short, late, stop
        payer_classes: vec![payer(0, 2), payer(1, 1), payer(3, 1), payer(4, 1), payer(5, 1)],
        payment_stop_max: 2,
        ..defaults()
    };
    let expected = WorldParams {
        rules: Rules::V4(payments, default_fees(), HoldParams { hold_days: 3, uncleared_permille: 200 }),
        accounts: 24,
        end_date: 21_253, // 2028-03-10
        settlement_period_s: 14_400,
        approvals_per_account: 256,
        limit_bands: vec![LimitBand { weight: 1, low: 50_000, high: 150_000 }],
        cycle_day_min: 5,
        cycle_day_max: 8,
        activity_classes: [1_200, 2_000].map(|rate| ActivityClass { weight: 1, rate }).to_vec(),
        clearing_lag_weights: vec![40, 30, 30],
        ..slice_literal()
    };
    assert_eq!(WorldParams::expiry(), expected);
    let lines = expected.lines();
    assert_eq!((line(&lines, "start_date"), line(&lines, "end_date")), ("2028-01-01", "2028-03-10"));
    assert_eq!((expected.days(), expected.statements_per_account()), (70, 3));
    assert_eq!(expected.validate(), Ok(()));
}

// @spec NC-GYM-CARD-WORLD-370
#[test]
fn rules_version_4_gives_the_default_settings_a_version_lacks_keeps_those_it_has_and_changes_nothing_else() {
    assert_eq!(HoldParams::default(), default_holds());
    for (before, payments, fees) in [
        (Rules::V1, defaults(), default_fees()),
        (Rules::V2(own_payments()), own_payments(), default_fees()),
        (Rules::V3(own_payments(), own_fees()), own_payments(), own_fees()),
        (Rules::of(6), defaults(), default_fees()),
    ] {
        let mut p = WorldParams { rules: before, ..small() };
        assert_eq!(p.set_rules_version(4), Ok(()));
        assert_eq!(p, WorldParams { rules: Rules::V4(payments, fees, default_holds()), ..small() });
    }
}

// @spec NC-GYM-CARD-WORLD-371
#[test]
fn rules_version_4_changes_nothing_of_parameters_that_have_it() {
    let own = WorldParams { rules: Rules::V4(own_payments(), own_fees(), HoldParams { hold_days: 9, uncleared_permille: 0 }), ..small() };
    let mut p = own.clone();
    assert_eq!(p.set_rules_version(4), Ok(()));
    assert_eq!(p, own);
}

// @spec NC-GYM-CARD-WORLD-372, NC-GYM-CARD-WORLD-373, NC-GYM-CARD-WORLD-343
#[test]
fn a_lower_rules_version_removes_the_settings_above_it_and_keeps_those_it_has() {
    for (version, rules) in [(3, Rules::V3(own_payments(), own_fees())), (2, Rules::V2(own_payments())), (1, Rules::V1)] {
        let mut p = WorldParams { rules: Rules::V4(own_payments(), own_fees(), HoldParams { hold_days: 9, uncleared_permille: 0 }), ..small() };
        assert_eq!(p.set_rules_version(version), Ok(()));
        assert_eq!(p, WorldParams { rules, ..small() }, "version {version}");
    }
}

// ------------------------------------------------------------------------------- setting the hold settings

// @spec NC-GYM-CARD-WORLD-374
#[test]
fn a_hold_setting_at_any_version_but_4_and_5_is_exit_64_names_the_setting_and_changes_nothing() {
    for rules in [Rules::V1, Rules::V2(defaults()), Rules::V3(defaults(), default_fees()), Rules::of(0), Rules::of(6)] {
        for name in HOLD_NAMES {
            for value in ["7", "10", "0", "", "nonsense"] {
                let own = WorldParams { rules: rules.clone(), ..small() };
                let mut p = own.clone();
                let message = refused(p.set(name, value), 64, name);
                assert!(names(&message, name), "{message:?} does not name {name}");
                assert_eq!(p, own, "{name}");
            }
        }
    }
}

// @spec NC-GYM-CARD-WORLD-201, NC-GYM-CARD-WORLD-244, NC-GYM-CARD-WORLD-344
#[test]
fn at_version_4_every_setting_of_every_version_can_be_set_each_alone() {
    let mut p = WorldParams { rules: Rules::V4(own_payments(), own_fees(), HoldParams { hold_days: 1, uncleared_permille: 2 }), ..small() };
    let set = |p: &mut WorldParams, lines: &str| {
        for l in lines.lines() {
            let (name, value) = l.split_once(" = ").unwrap();
            assert_eq!(p.set(name, value), Ok(()), "{name}");
        }
    };
    set(&mut p, PAYMENT_LINES);
    assert_eq!(p.rules, Rules::V4(defaults(), own_fees(), HoldParams { hold_days: 1, uncleared_permille: 2 }));
    set(&mut p, FEE_LINES);
    assert_eq!(p.rules, Rules::V4(defaults(), default_fees(), HoldParams { hold_days: 1, uncleared_permille: 2 }));
    set(&mut p, "hold_days = 7\n");
    assert_eq!(p.rules, Rules::V4(defaults(), default_fees(), HoldParams { hold_days: 7, uncleared_permille: 2 }));
    set(&mut p, "uncleared_permille = 10\n");
    assert_eq!(p, WorldParams { rules: Rules::V4(defaults(), default_fees(), default_holds()), ..small() });
    // The range and the joined rule are left to `validate`.
    set(&mut p, "hold_days = 0\nuncleared_permille = 4294967295\n");
    assert_eq!(p.rules, Rules::V4(defaults(), default_fees(), HoldParams { hold_days: 0, uncleared_permille: u32::MAX }));
}

// @spec NC-GYM-CARD-WORLD-201
#[test]
fn a_hold_setting_that_is_not_in_the_manifests_text_form_is_exit_64_and_changes_nothing() {
    let own = with_holds(9, 2);
    for name in HOLD_NAMES {
        for value in ["", " ", "-1", "+1", "01", "1 ", " 1", "1_0", "1.5", "ten", "4294967303", "99999999999999999999999"] {
            let mut p = own.clone();
            refused(p.set(name, value), 64, &format!("{name} = {value:?}"));
            assert_eq!(p, own, "{name} = {value:?}");
        }
    }
}

/// Asserts that `validate` and both ways to generate refuse `params` with 64, name `name` and not `other`, and make nothing.
#[track_caller]
pub(super) fn refused_everywhere(test: &str, params: &WorldParams, name: &str, other: &str) {
    let dir = scratch(&format!("refused-{test}")).join("never");
    let held = scratch(&format!("refused-{test}-held"));
    write_target(&held, b"no manifest", b"");
    for result in [
        params.validate(),
        generate(params, &dir).map(|_| ()),
        make(params, &dir).map(|_| ()),
        make(params, &held).map(|_| ()),
    ] {
        let message = refused(result, 64, &format!("{:?}", params.rules));
        assert!(names(&message, name) && !names(&message, other), "{message}");
    }
    assert!(!dir.exists());
}

// @spec NC-GYM-CARD-WORLD-375, NC-GYM-CARD-WORLD-005, NC-GYM-CARD-WORLD-199
#[test]
fn a_hold_setting_outside_its_range_is_exit_64_and_named_by_validate_and_generate_whatever_the_target_holds() {
    for world in [with_holds, with_holds_at_5] {
        let one_lag = |hold_days, permille| WorldParams { clearing_lag_weights: vec![1], ..world(hold_days, permille) };
        for value in [0, 3_661, 1 << 16, u32::MAX] {
            refused_everywhere("hold-range", &world(value, 10), "hold_days", "uncleared_permille");
            refused_everywhere("hold-range", &one_lag(value, 10), "hold_days", "uncleared_permille");
        }
        for value in [1_001, 1 << 16, u32::MAX] {
            refused_everywhere("hold-range", &world(7, value), "uncleared_permille", "hold_days");
        }
    }
}

// @spec NC-GYM-CARD-WORLD-376
#[test]
fn a_term_shorter_than_the_longest_clearing_lag_is_exit_64_and_named() {
    for (hold_days, lags) in [(4, 5), (1, 2), (30, 31), (1, 31)] {
        // Also where no purchase is ever cleared, so that no clearing could come too late.
        for permille in [0, 10, 1_000] {
            for world in [with_holds, with_holds_at_5] {
                let params = WorldParams { clearing_lag_weights: vec![1; lags], ..world(hold_days, permille) };
                refused_everywhere("short-term", &params, "hold_days", "uncleared_permille");
            }
        }
    }
}

// @spec NC-GYM-CARD-WORLD-377, NC-GYM-CARD-WORLD-004
#[test]
fn hold_settings_on_the_edge_of_their_accepted_values_are_accepted_and_read_back() {
    for (hold_days, lags) in [(5, 5), (1, 1), (31, 31), (3_660, 5), (3_660, 31)] {
        for permille in [0, 1, 999, 1_000] {
            for world in [with_holds, with_holds_at_5] {
                let params = WorldParams { clearing_lag_weights: vec![1; lags], ..world(hold_days, permille) };
                assert_eq!(params.validate(), Ok(()), "{hold_days} days, {lags} lags, {permille}");
                let m = Manifest { params, ..manifest_4() };
                assert_eq!(Manifest::parse(&m.to_bytes()), Ok(m), "{hold_days} days, {lags} lags, {permille}");
            }
        }
    }
}

// @spec NC-GYM-CARD-WORLD-235
#[test]
fn the_ranges_of_the_hold_settings_come_after_the_amounts_and_their_joined_rule_last_but_for_the_slot_count() {
    let first_only = |p: WorldParams, first: &str, second: &str| {
        let message = refused(p.validate(), 64, &format!("{first} before {second}"));
        assert!(names(&message, first) && !names(&message, second), "{first} before {second}: {message}");
    };
    let fee = LateFeeParams { late_fee_repeat: 65_536, ..default_fees() };
    first_only(WorldParams { rules: Rules::V4(defaults(), fee, HoldParams { hold_days: 0, uncleared_permille: 1_001 }), ..slice_literal() }, "late_fee_repeat", "hold_days");
    first_only(with_holds(0, 1_001), "hold_days", "uncleared_permille");
    first_only(WorldParams { prompt_max_s: 0, ..with_holds(0, 10) }, "prompt_max_s", "hold_days");
    // The range of the share comes before the rule that joins the term with the lags, and before every other joined rule.
    first_only(with_holds(4, 1_001), "uncleared_permille", "hold_days");
    first_only(WorldParams { end_date: 21_183, ..with_holds(0, 10) }, "hold_days", "end_date");
    first_only(WorldParams { end_date: 21_183, ..with_holds(7, 1_001) }, "uncleared_permille", "end_date");
    // Too short a term is judged behind the joined rules of §2.1 and §2.2, and before the limit on `slot_count`.
    let short = || with_holds(4, 10);
    first_only(WorldParams { end_date: 21_183, ..short() }, "end_date", "hold_days");
    first_only(WorldParams { cycle_day_min: 6, cycle_day_max: 5, ..short() }, "cycle_day_min", "hold_days");
    first_only(WorldParams { activity_classes: vec![ActivityClass { weight: 1, rate: 24_001 }], ..short() }, "activity_classes", "hold_days");
    first_only(WorldParams { burst_size_min: 4, burst_size_max: 3, ..short() }, "burst_size_min", "hold_days");
    first_only(WorldParams { burst_size_max: 3, burst_gap_max_s: 43_201, ..short() }, "burst_gap_max_s", "hold_days");
    first_only(WorldParams { accounts: 65_537, approvals_per_account: 65_532, ..short() }, "hold_days", "slot_count");
}

// --------------------------------------------------------------------------------- the manifest's writer

// @spec NC-GYM-CARD-WORLD-381, NC-GYM-CARD-WORLD-382, NC-GYM-CARD-WORLD-091, NC-GYM-CARD-WORLD-273, NC-GYM-CARD-WORLD-276
#[test]
fn a_version_4_manifest_is_the_version_3_text_with_two_parameters_and_one_count_more() {
    let text = text_4();
    assert_eq!(text.lines().count(), SLICE_MANIFEST.lines().count() + 15);
    assert_eq!(text_of(&manifest_4()), text);
    let names: Vec<_> = text.lines().map(|l| l.split_once(" = ").unwrap().0).collect();
    let at = |name: &str| names.iter().position(|n| *n == name).unwrap();
    let from = at("payment_edge_permille");
    assert_eq!(names[from..from + 6], ["payment_edge_permille", "late_fee_first", "late_fee_repeat", "hold_days", "uncleared_permille", "statements_per_account"]);
    let from = at("clearings_beyond_range");
    assert_eq!(names[from..from + 5], ["clearings_beyond_range", "payments", "payments_beyond_range", NEVER_CLEARED, "ingress_bytes"]);
    let whole = String::from_utf8(manifest_4().to_bytes()).unwrap();
    assert_eq!(whole, stated(&text));
}

// @spec NC-GYM-CARD-WORLD-219, NC-GYM-CARD-WORLD-273, NC-GYM-CARD-WORLD-381
#[test]
fn the_parameter_lines_of_version_4_go_on_to_the_share_never_cleared() {
    assert_eq!(with_holds(7, 10).lines(), format!("{}{PAYMENT_LINES}{FEE_LINES}{HOLD_LINES}", parameter_lines()));
    let own = with_holds(3_660, 0).lines();
    assert!(own.ends_with("\nhold_days = 3660\nuncleared_permille = 0\n"), "{own}");
}

// --------------------------------------------------------------------------------- the manifest's reader

// A reader that takes 4 for an unknown version reads the lines of version 1.
// @spec NC-GYM-CARD-WORLD-279, NC-GYM-CARD-WORLD-360, NC-GYM-CARD-WORLD-384
#[test]
fn a_manifest_that_says_version_4_with_the_lines_of_a_lower_version_alone_is_exit_65() {
    refused_text("the lines of version 1", &with(SLICE_MANIFEST, "rules_version", "4"));
    refused_text("the lines of version 2", &text_with_additions("4"));
    refused_text("the lines of version 3", &text_with_fees("4"));
    for (kind, further) in [("mutated", MUTATED_LINES), ("edited", EDITED_LINES)] {
        for base in [with(SLICE_MANIFEST, "rules_version", "4"), text_with_additions("4"), text_with_fees("4")] {
            refused_text(kind, &(with(&base, "kind", kind) + further));
        }
    }
}

// @spec NC-GYM-CARD-WORLD-279, NC-GYM-CARD-WORLD-360, NC-GYM-CARD-WORLD-384, NC-GYM-CARD-WORLD-339
#[test]
fn a_version_4_manifest_that_lacks_any_line_that_a_lower_version_does_not_have_is_exit_65() {
    let full = text_4();
    let own = HOLD_NAMES.iter().chain([&NEVER_CLEARED]);
    let mut texts: Vec<_> = ADDED.iter().chain(&FEE_NAMES).chain(own).map(|name| (format!("without {name}"), without(&full, name))).collect();
    texts.push(("without both settings".to_owned(), HOLD_NAMES.iter().fold(full.clone(), |text, name| without(&text, name))));
    all_refused(&full, texts);
    for (kind, further) in [("mutated", MUTATED_LINES), ("edited", EDITED_LINES)] {
        let full = with(&full, "kind", kind) + further;
        all_refused(&full, HOLD_NAMES.iter().chain([&NEVER_CLEARED]).map(|name| (format!("{kind} without {name}"), without(&full, name))));
    }
}

// @spec NC-GYM-CARD-WORLD-383, NC-GYM-CARD-WORLD-339
#[test]
fn a_manifest_of_another_version_with_a_line_of_version_4_is_exit_65_whatever_its_value() {
    for version in ["1", "2", "3", "0", "6", "4294967295"] {
        let base = match version {
            "2" => text_with_additions("2"),
            "3" => text_with_fees("3"),
            other => with(SLICE_MANIFEST, "rules_version", other),
        };
        // Where version 4 has the lines, as far as this version has a line there.
        let (parameter, count) = match version {
            "2" => ("payment_edge_permille", "payments_beyond_range"),
            "3" => ("late_fee_repeat", "payments_beyond_range"),
            _ => ("prompt_max_s", "clearings_beyond_range"),
        };
        let mut texts = Vec::new();
        for value in ["0", "7", "10", "205", "1001", "18446744073709551615", ""] {
            for (place, further) in [
                (parameter, format!("hold_days = {value}\n")),
                (parameter, format!("uncleared_permille = {value}\n")),
                (parameter, format!("hold_days = {value}\nuncleared_permille = {value}\n")),
                (count, format!("{NEVER_CLEARED} = {value}\n")),
            ] {
                texts.push((format!("{further:?} at version {version}"), after(&base, place, &further)));
                texts.push((format!("{further:?} at the end, at version {version}"), format!("{base}{further}")));
            }
        }
        texts.push((format!("all three at version {version}"), after(&after(&base, parameter, HOLD_LINES), count, NEVER_CLEARED_LINE)));
        all_refused(&base, texts);
    }
}

// @spec NC-GYM-CARD-WORLD-385, NC-GYM-CARD-WORLD-339, NC-GYM-CARD-WORLD-361, NC-GYM-CARD-WORLD-216, NC-GYM-CARD-WORLD-313
#[test]
fn a_version_4_manifest_with_a_setting_that_validate_refuses_or_none_at_all_is_exit_65() {
    let base = text_4();
    let mut texts = Vec::new();
    // Below 5 the term is shorter than the five lags of the base.
    let days = ["0", "1", "4", "3661", "65543", "4294967295", "4294967303", "18446744073709551623", "-1", "", "07"];
    let share = ["1001", "65546", "4294967295", "4294967306", "18446744073709551626", "-1", "", "010"];
    let fee = ["65536", "4294970296", "-1", ""];
    for (name, values) in [("hold_days", &days[..]), ("uncleared_permille", &share[..]), ("late_fee_first", &fee[..]), ("late_fee_repeat", &fee[..])] {
        texts.extend(values.iter().map(|value| (format!("{name} = {value:?}"), with(&base, name, value))));
    }
    for value in ["-1", "", "0205", "18446744073709551821"] {
        texts.push((format!("{NEVER_CLEARED} = {value:?}"), with(&base, NEVER_CLEARED, value)));
    }
    texts.push(("eight lags and a term of 7".to_owned(), with(&base, "clearing_lag_weights", "1,1,1,1,1,1,1,1")));
    all_refused(&base, texts);
    // The bound itself, and a count that adds up to nothing: `check` is the one that judges counts.
    for (name, value) in [("hold_days", "5"), ("hold_days", "3660"), ("uncleared_permille", "1000"), (NEVER_CLEARED, "18446744073709551615")] {
        let text = with(&base, name, value);
        assert_eq!(text_of(&Manifest::parse(stated(&text).as_bytes()).unwrap()), text, "{name} = {value}");
    }
}

// @spec NC-GYM-CARD-WORLD-217
#[test]
fn a_mutated_manifest_may_name_the_kind_of_version_4_at_versions_4_and_5_only() {
    let further = MUTATED_LINES.replace("corrupt_tick", "clearing_after_expiry");
    for text in [text_4(), super::limits::text_5()] {
        let accepted = with(&text, "kind", "mutated") + &further;
        let m = Manifest::parse(stated(&accepted).as_bytes()).unwrap();
        assert_eq!(text_of(&m), accepted);
        all_refused(&accepted, [("before an older kind".to_owned(), accepted.replace("drop_leg", "payment_flood").replace("clearing_after_expiry", "drop_leg"))]);
    }
    for (version, text) in [("1", SLICE_MANIFEST.to_owned()), ("2", text_with_additions("2")), ("3", text_with_fees("3")), ("6", with(SLICE_MANIFEST, "rules_version", "6"))] {
        refused_text(&format!("version {version}"), &(with(&text, "kind", "mutated") + &further));
    }
}

// ------------------------------------------------------------------------------------ through the generator

// @spec NC-GYM-CARD-WORLD-382, NC-GYM-CARD-WORLD-386, NC-GYM-CARD-WORLD-379
#[test]
fn a_generated_version_4_manifest_states_its_settings_and_counts_every_approval_once() {
    let dir = scratch("never-cleared-counts");
    for (permille, share) in [(0, 0..=0), (500, 5..=100), (1_000, 1..=u64::MAX)] {
        let rules = Rules::V4(defaults(), default_fees(), HoldParams { hold_days: 5, uncleared_permille: permille });
        // No cycle closes in the two days, so the model is asked for no statement.
        let params = WorldParams { rules, accounts: 9, approvals_per_account: 40, cycle_day_min: 10, cycle_day_max: 10, ..small() };
        let dir = dir.join(permille.to_string());
        let m = generate_with(&params, &dir, &mut TwoOfThree::default()).unwrap();
        let text = std::fs::read_to_string(dir.join("ingress.manifest")).unwrap();
        assert_eq!(text.as_bytes(), m.to_bytes());
        assert_eq!((line(&text, "hold_days"), line(&text, "uncleared_permille")), ("5", permille.to_string().as_str()));
        let count = |name: &str| line(&text, name).parse::<u64>().unwrap();
        assert!(share.contains(&count(NEVER_CLEARED)), "{permille}: {}", count(NEVER_CLEARED));
        assert_eq!(count("requests_expected_approved"), count("clearings") + count("clearings_beyond_range") + count(NEVER_CLEARED), "{permille}");
        assert!(count("requests_expected_approved") > 20);
        if permille == 1_000 {
            assert_eq!((count("clearings"), count("clearings_beyond_range"), count("records_clearing")), (0, 0, 0));
        } else {
            assert!(count("clearings") > 0 && count("clearings_beyond_range") > 0, "{permille}");
        }
    }
}

// ------------------------------------------------------------------------- the commands over such a manifest

const COMMANDS: [&str; 7] =
    ["run --dir {}", "compare {}", "report statements {}", "report decisions {}", "report summary {}", "check {}", "check-stream {}"];

/// Asserts that every command that reads the manifest in `dir` refuses it with 65 and changes no file.
pub(super) fn every_command_refuses(dir: &Path, what: &str) {
    let before = files_but_locks(dir);
    for line in COMMANDS {
        let ended = card_year(dir, line);
        let last = String::from_utf8_lossy(&ended.stderr).lines().last().unwrap_or_default().to_owned();
        assert_eq!(ended.status.code(), Some(65), "{line}, {what}: {ended:?}");
        assert!(last.contains("CARD-E-MANIFEST"), "{line}, {what}: {last}");
        assert!(files_but_locks(dir) == before, "{line}, {what}, changed a file");
    }
    let target = scratch(&format!("mutated-from-{}", dir.file_name().unwrap().display())).join("t");
    let refusal = mutate(dir, &target, &one_tick()).expect_err(what);
    assert_eq!((refusal.exit, refusal.code), (65, Some("CARD-E-MANIFEST")), "mutate, {what}");
    assert!(!target.exists());
}

// @spec NC-GYM-CARD-WORLD-384, NC-GYM-CARD-WORLD-368
#[test]
fn every_command_over_a_manifest_that_says_version_4_with_the_lines_of_a_lower_one_exits_65_and_changes_no_file() {
    let root = scratch("says-4");
    for rules in [Rules::V1, Rules::V2(defaults()), Rules::V3(defaults(), default_fees())] {
        for has_run in [false, true] {
            let dir = root.join(format!("says-4-{}-{has_run}", rules.version()));
            generate(&WorldParams { rules: rules.clone(), ..small() }, &dir).unwrap();
            if has_run {
                let run = card_year(&dir, "run --dir {}");
                assert_eq!(run.status.code(), Some(0), "{run:?}");
            }
            let manifest = dir.join("ingress.manifest");
            let lines = unstated(std::fs::read(&manifest).unwrap());
            std::fs::write(&manifest, stated(&with(&lines, "rules_version", "4"))).unwrap();
            every_command_refuses(&dir, &format!("the lines of version {}, a run before: {has_run}", rules.version()));
        }
    }
}

// @spec NC-GYM-CARD-WORLD-384, NC-GYM-CARD-WORLD-383
#[test]
fn every_command_over_a_generated_version_4_manifest_with_one_of_its_lines_gone_exits_65_and_changes_no_file() {
    let root = scratch("lacks-one-of-4");
    let params = WorldParams { rules: Rules::V4(defaults(), default_fees(), default_holds()), ..small() };
    for name in HOLD_NAMES.iter().chain([&NEVER_CLEARED]) {
        let dir = root.join(format!("lacks-{name}"));
        generate(&params, &dir).unwrap();
        let manifest = dir.join("ingress.manifest");
        let lines = unstated(std::fs::read(&manifest).unwrap());
        std::fs::write(&manifest, stated(&without(&lines, name))).unwrap();
        every_command_refuses(&dir, &format!("without {name}"));
        // The whole text said to be of a lower version, or of none.
        for version in ["3", "2", "1", "6"] {
            std::fs::write(&manifest, stated(&with(&lines, "rules_version", version))).unwrap();
            every_command_refuses(&dir, &format!("the lines of version 4 at version {version}"));
        }
    }
}
