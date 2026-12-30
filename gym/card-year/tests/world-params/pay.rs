// lane: world-params
//! The payment settings of rules versions 2 to 5 (`world-design.md` §2.4, §6.1): the named sets, the further lines of
//! the manifest and what its reader does with versions it knows and does not know.

use super::fees::{default_fees, manifest_3, text_3, FEE_NAMES};
use super::holds::{default_holds, manifest_4, text_4, HOLD_NAMES, NEVER_CLEARED};
use super::limits::{default_limits, manifest_5, text_5, BEYOND, LIMIT_NAMES, LIMIT_SET};
use super::*;
use nc_datagen::{splitmix64_once, SplitMix64};
use nc_gym_card::wire::{civil, day_of, record, Leg};
use nc_gym_card::world::{Behaviour, LateFeeParams, PayerClass, GENERATOR_VERSION};
use std::collections::BTreeSet;
use std::sync::OnceLock;

const BEHAVIOURS: [(Behaviour, &str); 7] = [
    (Behaviour::Full, "full"),
    (Behaviour::Minimum, "minimum"),
    (Behaviour::Part, "part"),
    (Behaviour::Short, "short"),
    (Behaviour::Late, "late"),
    (Behaviour::Stop, "stop"),
    (Behaviour::Over, "over"),
];

/// All seven behaviours in the order of the table of §2.4, with these weights.
pub fn payers(weights: [u32; 7]) -> Vec<PayerClass> {
    BEHAVIOURS.iter().zip(weights).map(|((behaviour, _), weight)| PayerClass { behaviour: *behaviour, weight }).collect()
}

/// The defaults of §2.4.
pub fn defaults() -> PaymentParams {
    PaymentParams {
        payer_classes: payers([35, 20, 15, 5, 12, 8, 5]),
        payment_lead_weights: vec![30, 15, 10, 8, 6, 5, 4, 4, 3, 3, 2, 2, 2, 1, 1, 1, 1, 1, 1, 1, 1, 1],
        payment_late_max_days: 10,
        payment_stop_max: 6,
        payment_over_max: 20_000,
        payment_split_permille: 100,
        payment_edge_permille: 100,
    }
}

/// The lines of the defaults, as §6.1 prints them.
pub(super) const PAYMENT_LINES: &str = "\
payer_classes = full:35,minimum:20,part:15,short:5,late:12,stop:8,over:5
payment_lead_weights = 30,15,10,8,6,5,4,4,3,3,2,2,2,1,1,1,1,1,1,1,1,1
payment_late_max_days = 10
payment_stop_max = 6
payment_over_max = 20000
payment_split_permille = 100
payment_edge_permille = 100
";

/// The names of the ten lines that rules versions 2 to 5 have and version 1 does not.
pub(super) const ADDED: [&str; 10] = [
    "payer_classes",
    "payment_lead_weights",
    "payment_late_max_days",
    "payment_stop_max",
    "payment_over_max",
    "payment_split_permille",
    "payment_edge_permille",
    "records_payment",
    "payments",
    "payments_beyond_range",
];

pub(super) fn after(text: &str, name: &str, further: &str) -> String {
    let old = format!("\n{name} = {}\n", line(text, name));
    assert_eq!(text.matches(&old).count(), 1, "{name}");
    text.replace(&old, &format!("{old}{further}"))
}

/// The printed manifest with the ten further lines at their three places, under any rules version.
pub(super) fn text_with_additions(rules_version: &str) -> String {
    let text = with(SLICE_MANIFEST, "rules_version", rules_version);
    let text = after(&text, "prompt_max_s", PAYMENT_LINES);
    let text = after(&text, "records_clearing", "records_payment = 1500\n");
    after(&text, "clearings_beyond_range", "payments = 1499\npayments_beyond_range = 37\n")
}

fn text_2() -> String {
    text_with_additions("2")
}

/// The values of [`text_2`].
pub(super) fn manifest_2() -> Manifest {
    let mut m = slice_manifest();
    m.params.rules = Rules::V2(defaults());
    (m.records.payment, m.world.payments, m.world.payments_beyond_range) = (1_500, 1_499, 37);
    m
}

/// The lines of a manifest before `identity`, as [`stated`] takes them.
pub(super) fn text_of(m: &Manifest) -> String {
    unstated(m.to_bytes())
}

/// `text` without the line called `name`.
pub(super) fn without(text: &str, name: &str) -> String {
    let old = format!("\n{name} = {}\n", line(text, name));
    assert_eq!(text.matches(&old).count(), 1, "{name}");
    text.replace(&old, "\n")
}

/// These parameters of rules version 2 at version 3, with the default late fee amounts.
fn at_3(p: WorldParams) -> WorldParams {
    WorldParams { rules: Rules::V3(payments_of(&p).clone(), default_fees()), ..p }
}

/// These parameters of rules version 2 at version 4, with the default settings of both later versions.
fn at_4(p: WorldParams) -> WorldParams {
    WorldParams { rules: Rules::V4(payments_of(&p).clone(), default_fees(), default_holds()), ..p }
}

/// These parameters of rules version 2 at version 5, with the default settings of the later versions.
fn at_5(p: WorldParams) -> WorldParams {
    WorldParams { rules: Rules::V5(payments_of(&p).clone(), default_fees(), default_holds(), default_limits()), ..p }
}

fn payments_of(p: &WorldParams) -> &PaymentParams {
    match &p.rules {
        Rules::V2(payments) | Rules::V3(payments, _) | Rules::V4(payments, ..) | Rules::V5(payments, ..) => payments,
        other => panic!("{other:?} has no payment settings"),
    }
}

/// Version 4 with every setting at its default.
fn of_4() -> Rules {
    Rules::V4(defaults(), default_fees(), default_holds())
}

/// Version 5 with every setting at its default.
fn of_5() -> Rules {
    Rules::V5(defaults(), default_fees(), default_holds(), default_limits())
}

// ----------------------------------------------------------------------------------------- the named sets

// @spec NC-GYM-CARD-WORLD-238
#[test]
fn the_set_payments_is_the_small_world_that_the_design_describes() {
    let expected = WorldParams {
        rules: Rules::V2(PaymentParams {
            payer_classes: payers([1; 7]),
            payment_stop_max: 2,
            payment_over_max: 50_000,
            payment_split_permille: 300,
            payment_edge_permille: 400,
            ..defaults()
        }),
        accounts: 32,
        end_date: 21_249, // 2028-03-06
        settlement_period_s: 14_400,
        approvals_per_account: 192,
        cycle_day_min: 5,
        cycle_day_max: 8,
        activity_classes: [300, 600, 1_200].map(|rate| ActivityClass { weight: 1, rate }).to_vec(),
        burst_permille: 10,
        ..slice_literal()
    };
    assert_eq!(WorldParams::payments(), expected);
    assert_eq!(expected.days(), 66);
    assert_eq!(expected.validate(), Ok(()));
}

// @spec NC-GYM-CARD-WORLD-239
#[test]
fn the_slice_has_rules_version_1_the_sets_year_and_payments_have_2_the_set_fees_has_3_the_set_expiry_4_and_the_set_limits_5() {
    let versions = [WorldParams::slice(), WorldParams::year(), WorldParams::payments(), WorldParams::fees(), WorldParams::expiry(), WorldParams::limits()].map(|p| p.rules.version());
    assert_eq!(versions, [1, 2, 2, 3, 4, 5]);
}

// ------------------------------------------------------------------------------------- the rules version

// @spec NC-GYM-CARD-WORLD-304, NC-GYM-CARD-WORLD-413
#[test]
fn rules_of_a_number_are_version_1_a_version_from_2_to_5_with_the_defaults_or_unknown_with_that_number() {
    assert_eq!(Rules::of(1), Rules::V1);
    assert_eq!(Rules::of(2), Rules::V2(defaults()));
    assert_eq!(Rules::of(3), Rules::V3(defaults(), default_fees()));
    assert_eq!(Rules::of(4), Rules::V4(defaults(), default_fees(), default_holds()));
    assert_eq!(Rules::of(5), Rules::V5(defaults(), default_fees(), default_holds(), default_limits()));
    assert_eq!(PaymentParams::default(), defaults());
    for other in [0, 6, 7, 258, 259, 260, 261, u32::MAX] {
        assert!(matches!(Rules::of(other), Rules::Unknown(_)), "{other}");
        assert_eq!(Rules::of(other).version(), other);
    }
    assert_eq!([1, 2, 3, 4, 5].map(|version| Rules::of(version).version()), [1, 2, 3, 4, 5]);
}

// @spec NC-GYM-CARD-WORLD-240
#[test]
fn rules_version_2_gives_parameters_without_payment_settings_the_defaults_and_changes_nothing_else() {
    for before in [Rules::V1, Rules::of(0), Rules::of(6)] {
        let mut p = WorldParams { rules: before, ..small() };
        assert_eq!(p.set_rules_version(2), Ok(()));
        assert_eq!(p, WorldParams { rules: Rules::V2(defaults()), ..small() });
    }
}

// @spec NC-GYM-CARD-WORLD-241
#[test]
fn rules_version_2_leaves_payment_settings_that_are_there_as_they_are() {
    // None of the seven has its default value.
    let settings = PaymentParams {
        payer_classes: payers([1; 7]),
        payment_lead_weights: vec![5, 6],
        payment_late_max_days: 7,
        payment_stop_max: 0,
        payment_over_max: 8,
        payment_split_permille: 9,
        payment_edge_permille: 11,
    };
    let own = WorldParams { rules: Rules::V2(settings), ..small() };
    let mut p = own.clone();
    assert_eq!(p.set_rules_version(2), Ok(()));
    assert_eq!(p, own);
}

// @spec NC-GYM-CARD-WORLD-242
#[test]
fn rules_version_1_removes_the_settings_of_every_later_version_and_changes_nothing_else() {
    for before in [Rules::V1, Rules::V2(defaults()), Rules::V3(defaults(), default_fees()), of_4(), of_5(), Rules::of(6)] {
        let mut p = WorldParams { rules: before, ..small() };
        assert_eq!(p.set_rules_version(1), Ok(()));
        assert_eq!(p, small());
    }
}

// @spec NC-GYM-CARD-WORLD-243
#[test]
fn any_other_rules_version_is_exit_64_and_changes_nothing() {
    for before in [Rules::V1, Rules::V2(defaults()), Rules::V3(defaults(), default_fees()), of_4(), of_5(), Rules::of(6)] {
        for version in [0, 6, 7, u32::MAX] {
            let own = WorldParams { rules: before.clone(), ..small() };
            let mut p = own.clone();
            refused(p.set_rules_version(version), 64, &format!("{version}"));
            assert_eq!(p, own, "{version}");
        }
    }
}

// @spec NC-GYM-CARD-WORLD-305
#[test]
fn parameters_of_an_unknown_rules_version_are_refused_by_validate_and_generate_with_exit_64() {
    let root = scratch("unknown-version");
    for version in [0, 6, u32::MAX] {
        let p = WorldParams { rules: Rules::of(version), ..small() };
        let dir = root.join("never");
        for (what, result) in [
            ("validate", p.validate()),
            ("generate", generate(&p, &dir).map(|_| ())),
            ("generate_with", make(&p, &dir).map(|_| ())),
        ] {
            let message = refused(result, 64, &format!("{what} at version {version}"));
            assert!(names(&message, "rules_version"), "{what}: {message}");
        }
        assert!(!dir.exists());
    }
}

// ------------------------------------------------------------------------------- setting payment settings

// @spec NC-GYM-CARD-WORLD-244
#[test]
fn a_payment_setting_at_any_version_but_2_to_5_is_exit_64_names_the_setting_and_changes_nothing() {
    for rules in [Rules::V1, Rules::of(0), Rules::of(6)] {
        for l in PAYMENT_LINES.lines() {
            let (name, value) = l.split_once(" = ").unwrap();
            for value in [value, "", "nonsense"] {
                let own = WorldParams { rules: rules.clone(), ..small() };
                let mut p = own.clone();
                let message = refused(p.set(name, value), 64, name);
                assert!(names(&message, name), "{message:?} does not name {name}");
                assert_eq!(p, own, "{name}");
            }
        }
    }
}

// @spec NC-GYM-CARD-WORLD-306
#[test]
fn no_parameter_that_set_knows_changes_the_rules_version() {
    for rules in [Rules::V1, Rules::V2(defaults()), Rules::V3(defaults(), default_fees()), of_4(), of_5(), Rules::of(6)] {
        let mut p = WorldParams { rules: rules.clone(), ..small() };
        for l in parameter_lines().lines() {
            let (name, value) = l.split_once(" = ").unwrap();
            p.set(name, value).unwrap();
            assert_eq!(p.rules, rules, "{name}");
        }
        assert_eq!(p, WorldParams { rules, ..slice_literal() });
        refused(p.set("rules_version", "2"), 64, "rules_version is no parameter line");
    }
    for rules in [Rules::V2(defaults()), Rules::V3(defaults(), default_fees()), of_4(), of_5()] {
        let mut p = WorldParams { rules: rules.clone(), ..small() };
        for l in PAYMENT_LINES.lines() {
            let (name, value) = l.split_once(" = ").unwrap();
            p.set(name, value).unwrap();
            assert_eq!(p.rules, rules, "{name}");
        }
    }
}

// @spec NC-GYM-CARD-WORLD-201
#[test]
fn setting_every_payment_line_gives_the_settings_that_were_written() {
    let other = PaymentParams {
        payer_classes: vec![PayerClass { behaviour: Behaviour::Full, weight: 9 }],
        payment_lead_weights: vec![9],
        payment_late_max_days: 9,
        payment_stop_max: 9,
        payment_over_max: 9,
        payment_split_permille: 9,
        payment_edge_permille: 9,
    };
    let mut p = WorldParams { rules: Rules::V2(other), ..small() };
    for l in PAYMENT_LINES.lines() {
        let (name, value) = l.split_once(" = ").unwrap();
        p.set(name, value).unwrap();
    }
    assert_eq!(p, WorldParams { rules: Rules::V2(defaults()), ..small() });
    // Rows keep the order they were given in, and the range is left to `validate`.
    p.set("payer_classes", "over:0,full:2,over:3").unwrap();
    let rows: Vec<_> = payments_of(&p).payer_classes.iter().map(|c| (c.behaviour, c.weight)).collect();
    assert_eq!(rows, [(Behaviour::Over, 0), (Behaviour::Full, 2), (Behaviour::Over, 3)]);
    p.set("payment_late_max_days", "0").unwrap();
    assert_eq!(payments_of(&p).payment_late_max_days, 0);
}

// @spec NC-GYM-CARD-WORLD-201
#[test]
fn a_payment_setting_that_is_not_in_the_manifests_text_form_is_exit_64() {
    let integers = ["", " ", "-1", "+1", "01", "1 ", " 1", "1_0", "ten", "99999999999999999999999"];
    let cases: [(&str, &[&str]); 8] = [
        (
            "payer_classes",
            &["", "full", "full:", ":1", "full:1:2", "full:1,", ",full:1", "full:01", "full:+1", "full:-1", "Full:1", "FULL:1", "fully:1", " full:1", "full :1", "full:1, late:1", "1:full", "0:1", "full:4294967296", "caf\u{e9}:1"],
        ),
        ("payment_lead_weights", &["", "1,", ",1", "1,,1", "1:1", "1, 1", "01", "+1"]),
        ("payment_late_max_days", &integers),
        ("payment_stop_max", &integers),
        ("payment_stop_max", &["4294967302"]),
        ("payment_over_max", &integers),
        ("payment_split_permille", &integers),
        ("payment_edge_permille", &integers),
    ];
    for (name, values) in cases {
        for value in values {
            let mut p = WorldParams { rules: Rules::V2(defaults()), ..small() };
            refused(p.set(name, value), 64, &format!("{name} = {value:?}"));
        }
    }
}

type Change = fn(&mut PaymentParams);

fn changed(change: Change) -> WorldParams {
    let mut payments = defaults();
    change(&mut payments);
    WorldParams { rules: Rules::V2(payments), ..slice_literal() }
}

/// One value outside the accepted ones of §2.4, with the name of its row.
const REFUSED_PAYMENTS: &[(&str, Change)] = &[
    ("payer_classes", |p| p.payer_classes.clear()),
    ("payer_classes", |p| p.payer_classes.push(PayerClass { behaviour: Behaviour::Full, weight: 1 })),
    ("payer_classes", |p| p.payer_classes[6].behaviour = Behaviour::Full),
    ("payer_classes", |p| p.payer_classes = vec![PayerClass { behaviour: Behaviour::Late, weight: 1 }; 2]),
    ("payer_classes", |p| p.payer_classes[6].weight = 0),
    ("payer_classes", |p| p.payer_classes[0].weight = 1_000_001),
    ("payment_lead_weights", |p| p.payment_lead_weights.clear()),
    ("payment_lead_weights", |p| p.payment_lead_weights = vec![1; 23]),
    ("payment_lead_weights", |p| p.payment_lead_weights[21] = 0),
    ("payment_lead_weights", |p| p.payment_lead_weights[0] = 1_000_001),
    ("payment_late_max_days", |p| p.payment_late_max_days = 0),
    ("payment_late_max_days", |p| p.payment_late_max_days = 32),
    ("payment_late_max_days", |p| p.payment_late_max_days = u32::MAX),
    ("payment_stop_max", |p| p.payment_stop_max = 121),
    ("payment_stop_max", |p| p.payment_stop_max = u32::MAX),
    ("payment_over_max", |p| p.payment_over_max = 0),
    ("payment_over_max", |p| p.payment_over_max = -1),
    ("payment_over_max", |p| p.payment_over_max = 100_000_000),
    ("payment_split_permille", |p| p.payment_split_permille = 1_001),
    ("payment_edge_permille", |p| p.payment_edge_permille = 1_001),
];

/// Values on the edge of the accepted ones of §2.4.
const ACCEPTED_PAYMENTS: &[Change] = &[
    |_| (),
    |p| p.payer_classes = vec![PayerClass { behaviour: Behaviour::Stop, weight: 1 }],
    |p| p.payer_classes = payers([1_000_000; 7]),
    |p| p.payer_classes.reverse(),
    |p| p.payment_lead_weights = vec![1],
    |p| p.payment_lead_weights = vec![1_000_000; 22],
    |p| p.payment_late_max_days = 1,
    |p| p.payment_late_max_days = 31,
    |p| p.payment_stop_max = 0,
    |p| p.payment_stop_max = 120,
    |p| p.payment_over_max = 1,
    |p| p.payment_over_max = 99_999_999,
    |p| p.payment_split_permille = 0,
    |p| p.payment_split_permille = 1_000,
    |p| p.payment_edge_permille = 0,
    |p| p.payment_edge_permille = 1_000,
];

// @spec NC-GYM-CARD-WORLD-004, NC-GYM-CARD-WORLD-005
#[test]
fn a_payment_setting_outside_its_accepted_values_is_exit_64_and_named_by_validate_and_generate() {
    let dir = scratch("refused-payments").join("never");
    for (i, (name, change)) in REFUSED_PAYMENTS.iter().enumerate() {
        for params in [changed(*change), at_3(changed(*change)), at_4(changed(*change))] {
            for result in [params.validate(), make(&params, &dir).map(|_| ())] {
                let message = refused(result, 64, &format!("case {i}, {name}"));
                assert!(names(&message, name), "case {i}: {message:?} does not name {name}");
            }
        }
        assert!(!dir.exists(), "case {i}");
    }
}

// @spec NC-GYM-CARD-WORLD-004
#[test]
fn a_payment_setting_on_the_edge_of_its_accepted_values_is_accepted_and_read_back() {
    for (i, change) in ACCEPTED_PAYMENTS.iter().enumerate() {
        for params in [changed(*change), at_3(changed(*change)), at_4(changed(*change))] {
            assert_eq!(params.validate(), Ok(()), "case {i}");
            let m = Manifest { params, ..manifest_2() };
            assert_eq!(Manifest::parse(&m.to_bytes()), Ok(m), "case {i}");
        }
    }
}

// @spec NC-GYM-CARD-WORLD-235
#[test]
fn the_rules_version_is_judged_first_and_the_payment_settings_in_line_order_between_the_other_ranges_and_the_joined_rules() {
    let judged = |p: &WorldParams, first: &str, second: &str| {
        let message = refused(p.validate(), 64, &format!("{first} before {second}"));
        assert!(names(&message, first) && !names(&message, second), "{first} before {second}: {message}");
    };
    // The same at every version that has payment settings.
    let first_only = |p: WorldParams, first: &str, second: &str| {
        judged(&p, first, second);
        judged(&at_3(p.clone()), first, second);
        judged(&at_4(p.clone()), first, second);
        judged(&at_5(p), first, second);
    };
    judged(&WorldParams { rules: Rules::of(6), accounts: 0, ..slice_literal() }, "rules_version", "accounts");
    let no_payers = changed(|p| p.payer_classes.clear());
    first_only(WorldParams { prompt_max_s: 0, ..no_payers }, "prompt_max_s", "payer_classes");
    let broken: [(&str, Change); 7] = [
        ("payer_classes", |p| p.payer_classes.clear()),
        ("payment_lead_weights", |p| p.payment_lead_weights.clear()),
        ("payment_late_max_days", |p| p.payment_late_max_days = 0),
        ("payment_stop_max", |p| p.payment_stop_max = 121),
        ("payment_over_max", |p| p.payment_over_max = 0),
        ("payment_split_permille", |p| p.payment_split_permille = 1_001),
        ("payment_edge_permille", |p| p.payment_edge_permille = 1_001),
    ];
    for pair in broken.windows(2) {
        let mut payments = defaults();
        pair[0].1(&mut payments);
        pair[1].1(&mut payments);
        first_only(WorldParams { rules: Rules::V2(payments), ..slice_literal() }, pair[0].0, pair[1].0);
    }
    let edge = || changed(|p| p.payment_edge_permille = 1_001);
    first_only(WorldParams { cycle_day_min: 6, cycle_day_max: 5, ..edge() }, "payment_edge_permille", "cycle_day_min");
    first_only(WorldParams { accounts: 65_537, approvals_per_account: 65_532, ..edge() }, "payment_edge_permille", "slot_count");
}

// --------------------------------------------------------------------------------- the manifest's writer

// @spec NC-GYM-CARD-WORLD-091, NC-GYM-CARD-WORLD-273, NC-GYM-CARD-WORLD-276
#[test]
fn a_version_2_manifest_is_the_version_1_text_with_ten_further_lines_at_three_places() {
    let text = text_2();
    assert_eq!(text.lines().count(), SLICE_MANIFEST.lines().count() + 10);
    assert_eq!(text_of(&manifest_2()), text);
    let next = |name: &str| text.lines().skip_while(|l| !l.starts_with(&format!("{name} = "))).nth(1).unwrap().split_once(" = ").unwrap().0;
    assert_eq!(next("prompt_max_s"), "payer_classes");
    assert_eq!(next("payment_edge_permille"), "statements_per_account");
    assert_eq!(next("records_clearing"), "records_payment");
    assert_eq!(next("clearings_beyond_range"), "payments");
    assert_eq!(next("payments_beyond_range"), "ingress_bytes");
}

// @spec NC-GYM-CARD-WORLD-219, NC-GYM-CARD-WORLD-273, NC-GYM-CARD-WORLD-274
#[test]
fn the_parameter_lines_end_with_the_payment_settings_at_version_2_and_without_them_at_version_1_and_an_unknown_one() {
    let at = |rules| WorldParams { rules, ..slice_literal() }.lines();
    assert_eq!(at(Rules::V2(defaults())), format!("{}{PAYMENT_LINES}", parameter_lines()));
    assert_eq!(at(Rules::V1), parameter_lines());
    assert_eq!(at(Rules::of(6)), parameter_lines());
}

// @spec NC-GYM-CARD-WORLD-096
#[test]
fn the_payer_classes_are_written_as_behaviour_and_weight_in_the_order_they_have() {
    let mut payer_classes = payers([1, 2, 3, 4, 5, 6, 1_000_000]);
    payer_classes.reverse();
    let rules = Rules::V2(PaymentParams { payer_classes, payment_lead_weights: vec![7, 8], ..defaults() });
    let text = WorldParams { rules, ..slice_literal() }.lines();
    assert_eq!(line(&text, "payer_classes"), "over:1000000,stop:6,late:5,short:4,part:3,minimum:2,full:1");
    assert_eq!(line(&text, "payment_lead_weights"), "7,8");
}

// @spec NC-GYM-CARD-WORLD-274, NC-GYM-CARD-WORLD-303, NC-GYM-CARD-WORLD-429
#[test]
fn every_manifest_value_has_a_text_with_the_lines_of_its_version_and_with_none_of_another() {
    // What no reader accepts can still be built: empty tables, negative amounts, a range that ends before it starts.
    let odd = PaymentParams {
        payer_classes: vec![],
        payment_lead_weights: vec![],
        payment_late_max_days: u32::MAX,
        payment_stop_max: u32::MAX,
        payment_over_max: i64::MIN,
        payment_split_permille: u32::MAX,
        payment_edge_permille: u32::MAX,
    };
    let odd_params = WorldParams { start_date: u32::MAX, end_date: 0, limit_step: i64::MIN, limit_bands: vec![], hour_weights: vec![], ..slice_literal() };
    let derivations = [slice_manifest().derivation, mutated_manifest().derivation, edited_manifest().derivation];
    let odd_fees = LateFeeParams { late_fee_first: u32::MAX, late_fee_repeat: 65_536 };
    let odd_holds = HoldParams { hold_days: u32::MAX, uncleared_permille: u32::MAX };
    let later = [Rules::V3(defaults(), default_fees()), Rules::V3(odd.clone(), odd_fees.clone()), of_4(), Rules::V4(odd.clone(), odd_fees.clone(), odd_holds.clone())];
    let odd_limits = LimitParams {
        request_limit_permille: u32::MAX,
        request_limit_min: u32::MAX,
        request_limit_max: 0,
        request_limit_first_day: u32::MAX,
        request_limit_spread_days: 0,
    };
    let latest = [of_5(), Rules::V5(odd.clone(), odd_fees, odd_holds, odd_limits)];
    for rules in [Rules::V1, Rules::V2(defaults()), Rules::V2(odd), Rules::of(0), Rules::of(6), Rules::of(u32::MAX)].into_iter().chain(later).chain(latest) {
        for params in [slice_literal(), odd_params.clone()] {
            for derivation in &derivations {
                let params = WorldParams { rules: rules.clone(), ..params.clone() };
                // The counts of the later versions are not 0, whatever the version.
                let text = text_of(&Manifest { params, derivation: derivation.clone(), ..manifest_5() });
                assert_eq!(line(&text, "rules_version"), rules.version().to_string());
                let count = |name: &str| text.lines().filter(|l| l.starts_with(&format!("{name} = "))).count();
                for name in ADDED {
                    assert_eq!(count(name), usize::from([2, 3, 4, 5].contains(&rules.version())), "{name} under {rules:?}");
                }
                for name in FEE_NAMES {
                    assert_eq!(count(name), usize::from([3, 4, 5].contains(&rules.version())), "{name} under {rules:?}");
                }
                for name in HOLD_NAMES.into_iter().chain([NEVER_CLEARED]) {
                    assert_eq!(count(name), usize::from([4, 5].contains(&rules.version())), "{name} under {rules:?}");
                }
                for name in LIMIT_NAMES.into_iter().chain([LIMIT_SET, BEYOND]) {
                    assert_eq!(count(name), usize::from(rules.version() == 5), "{name} under {rules:?}");
                }
                assert_eq!(count("records_clearing"), 1);
            }
        }
    }
}

// @spec NC-GYM-CARD-WORLD-276
#[test]
fn a_payment_record_is_counted_in_its_own_line_and_in_the_total() {
    let mut counts = RecordCounts::default();
    counts.add(RecordClass::Data(RecordKind::Payment));
    counts.add(RecordClass::Data(RecordKind::Payment));
    counts.add(RecordClass::Data(RecordKind::Clearing));
    assert_eq!(counts, RecordCounts { total: 3, payment: 2, clearing: 1, ..RecordCounts::default() });
}

// --------------------------------------------------------------------------------- the manifest's reader

// @spec NC-GYM-CARD-WORLD-091, NC-GYM-CARD-WORLD-097, NC-GYM-CARD-WORLD-221
#[test]
fn a_manifest_of_version_2_to_5_and_of_every_kind_is_read_to_its_values_and_identified_by_the_hash_of_its_text() {
    for (kind, further, derivation) in [
        ("well-formed", "", Derivation::None),
        ("mutated", MUTATED_LINES, mutated_manifest().derivation),
        ("edited", EDITED_LINES, edited_manifest().derivation),
    ] {
        for (version, base, values) in [(2, text_2(), manifest_2()), (3, text_3(), manifest_3()), (4, text_4(), manifest_4()), (5, text_5(), manifest_5())] {
            let text = with(&base, "kind", kind) + further;
            let m = Manifest::parse(stated(&text).as_bytes()).unwrap();
            assert_eq!(m, Manifest { derivation: derivation.clone(), ..values });
            assert_eq!(m.rules_version(), version);
            assert_eq!(text_of(&m), text);
            assert_eq!(m.identity(), sha256(text.as_bytes()));
        }
    }
}

// @spec NC-GYM-CARD-WORLD-278
#[test]
fn a_manifest_of_another_version_with_any_line_of_version_2_is_exit_65() {
    let full = text_2();
    for version in ["1", "0", "6", "4294967295"] {
        let base = with(SLICE_MANIFEST, "rules_version", version);
        let mut texts = vec![(format!("all ten at version {version}"), text_with_additions(version))];
        for name in ADDED {
            // Each line alone, at the place version 2 gives it.
            let text = ADDED.iter().filter(|other| **other != name).fold(text_with_additions(version), |t, other| without(&t, other));
            assert_eq!(line(&text, name), line(&full, name));
            texts.push((format!("{name} at version {version}"), text));
        }
        all_refused(&base, texts);
    }
}

// @spec NC-GYM-CARD-WORLD-279
#[test]
fn a_version_2_manifest_that_lacks_a_line_of_version_2_is_exit_65() {
    let full = text_2();
    let mut texts: Vec<_> = ADDED.iter().map(|name| (format!("without {name}"), without(&full, name))).collect();
    texts.push(("without all ten".to_owned(), with(SLICE_MANIFEST, "rules_version", "2")));
    all_refused(&full, texts);
}

// @spec NC-GYM-CARD-WORLD-280
#[test]
fn a_manifest_of_an_unknown_rules_version_with_the_lines_of_version_1_is_read_and_keeps_its_number() {
    for version in [0, 6, 7, 257, 258, 259, 260, 261, u32::MAX] {
        for (kind, further) in [("well-formed", ""), ("edited", EDITED_LINES)] {
            let text = with(&with(SLICE_MANIFEST, "rules_version", &version.to_string()), "kind", kind) + further;
            let m = Manifest::parse(stated(&text).as_bytes()).unwrap_or_else(|e| panic!("{version}, {kind}: {e:?}"));
            assert_eq!(m.rules_version(), version);
            assert_eq!(m.params, WorldParams { rules: Rules::of(version), ..slice_literal() });
            assert_eq!(text_of(&m), text);
        }
    }
}

// @spec NC-GYM-CARD-WORLD-313
#[test]
fn the_reader_refuses_under_an_unknown_rules_version_what_validate_refuses_under_a_known_one() {
    let unknown = |params| Manifest { params: WorldParams { rules: Rules::of(6), ..params }, ..slice_manifest() };
    let base = text_of(&unknown(slice_literal()));
    let mut texts = Vec::new();
    for (names, change) in REFUSED {
        let params = super::changed(*change);
        // As at version 1, a negative amount and a day beyond the year 9999 have no text.
        if params.limit_step >= 0 && params.limit_bands.iter().all(|b| b.low >= 0) && params.start_date < 100_000 && params.end_date < 100_000 {
            texts.push((format!("{names:?}"), text_of(&unknown(params))));
        }
    }
    assert_eq!(texts.len(), REFUSED.len() - 4);
    texts.push(("slot_count".to_owned(), text_of(&unknown(WorldParams { accounts: 65_537, approvals_per_account: 65_532, ..slice_literal() }))));
    all_refused(&base, texts);
}

// @spec NC-GYM-CARD-WORLD-216, NC-GYM-CARD-WORLD-313
#[test]
fn a_manifest_of_version_2_to_5_with_a_parameter_outside_its_accepted_values_is_exit_65() {
    let text = |params| text_of(&Manifest { params, ..manifest_2() });
    let written = REFUSED_PAYMENTS.iter().map(|(name, change)| (*name, changed(*change))).filter(|(_, p)| payments_of(p).payment_over_max >= 0);
    let mut broken: Vec<_> = written.collect();
    assert_eq!(broken.len(), REFUSED_PAYMENTS.len() - 1);
    let rules = || Rules::V2(defaults());
    broken.push(("accounts", WorldParams { rules: rules(), accounts: 0, ..slice_literal() }));
    broken.push(("slot_count", WorldParams { rules: rules(), accounts: 65_537, approvals_per_account: 65_532, ..slice_literal() }));
    all_refused(&text_2(), broken.iter().map(|(name, params)| ((*name).to_owned(), text(params.clone()))));
    all_refused(&text_3(), broken.iter().map(|(name, params)| ((*name).to_owned(), text(at_3(params.clone())))));
    all_refused(&text_4(), broken.iter().map(|(name, params)| ((*name).to_owned(), text_of(&Manifest { params: at_4(params.clone()), ..manifest_4() }))));
    all_refused(&text_5(), broken.into_iter().map(|(name, params)| (name.to_owned(), text_of(&Manifest { params: at_5(params), ..manifest_5() }))));
}

// @spec NC-GYM-CARD-WORLD-217
#[test]
fn a_mutated_manifest_may_name_the_kinds_of_its_own_rules_version_only() {
    let payment = MUTATED_LINES.replace("corrupt_tick", "payment_flood");
    let accepted = with(&text_2(), "kind", "mutated") + &payment;
    let later = [text_3(), text_4(), text_5()].map(|text| with(&text, "kind", "mutated") + &payment);
    for accepted in [accepted].into_iter().chain(later) {
        let m = Manifest::parse(stated(&accepted).as_bytes()).unwrap();
        assert_eq!(text_of(&m), accepted);
        // Unknown, or out of table order, at the later versions as well.
        all_refused(
            &accepted,
            [
                ("an unknown kind".to_owned(), accepted.replace("payment_flood", "payment_storm")),
                ("a payment kind before an older one".to_owned(), accepted.replace("drop_leg", "payment_repeated").replace("payment_flood", "drop_leg")),
            ],
        );
    }
    let mutated = |version: &str, further: &str| with(&mutated_text(further), "rules_version", version);
    all_refused(
        &mutated_text(MUTATED_LINES),
        [
            ("a payment kind at version 1".to_owned(), mutated("1", &payment)),
            ("a payment kind at version 6".to_owned(), mutated("6", &payment)),
            ("an old kind at version 6, which has none".to_owned(), mutated("6", MUTATED_LINES)),
            ("an old kind at version 0, which has none".to_owned(), mutated("0", MUTATED_LINES)),
        ],
    );
}

// @spec NC-GYM-CARD-WORLD-097
#[test]
fn a_manifest_of_version_2_to_5_with_a_line_missing_repeated_or_out_of_order_is_exit_65() {
    every_line_counts(&text_2());
    every_line_counts(&text_3());
    every_line_counts(&text_4());
    every_line_counts(&text_5());
}

fn every_line_counts(base: &str) {
    let lines: Vec<&str> = base.split_inclusive('\n').collect();
    let mut changed = Vec::new();
    for i in 0..lines.len() {
        let what = lines[i].trim_end();
        let (before, rest) = (lines[..i].concat(), lines[i + 1..].concat());
        changed.push((format!("without {what:?}"), format!("{before}{rest}")));
        changed.push((format!("twice {what:?}"), format!("{before}{0}{0}{rest}", lines[i])));
        if let Some(next) = lines.get(i + 1) {
            changed.push((format!("{what:?} after its successor"), format!("{before}{next}{}{}", lines[i], lines[i + 2..].concat())));
        }
    }
    all_refused(base, changed);
}

// @spec NC-GYM-CARD-WORLD-097, NC-GYM-CARD-WORLD-221
#[test]
fn a_line_of_version_2_to_5_with_any_one_byte_deleted_inserted_or_replaced_is_exit_65_or_canonical_itself() {
    every_byte_counts(&text_2(), &["rules_version"]);
    every_byte_counts(&text_3(), &["rules_version", "late_fee_first", "late_fee_repeat"]);
    every_byte_counts(&text_4(), &["rules_version", "late_fee_first", "late_fee_repeat", "hold_days", "uncleared_permille", "approvals_never_cleared"]);
    let own: Vec<&str> = ["rules_version", LIMIT_SET, BEYOND].into_iter().chain(LIMIT_NAMES).collect();
    every_byte_counts(&text_5(), &own);
}

fn every_byte_counts(base: &str, further: &[&str]) {
    let others = ["+", "-", "0", "1", "a", "F", " ", "\t", "\r", "\n", ",", ":", "\0", "\u{e9}"];
    let (mut accepted, mut refused) = (0, 0);
    for name in ADDED.iter().chain(further) {
        let from = base.find(&format!("\n{name} = ")).unwrap() + 1;
        let to = from + base[from..].find('\n').unwrap();
        for at in from..=to {
            let (before, after) = base.split_at(at);
            let rest = &after[1..];
            let mut texts = vec![format!("{before}{rest}")];
            texts.extend(others.iter().flat_map(|o| [format!("{before}{o}{after}"), format!("{before}{o}{rest}")]));
            for text in texts {
                let text = stated(&text);
                match Manifest::parse(text.as_bytes()) {
                    Ok(m) => {
                        assert!(m.to_bytes() == text.as_bytes(), "accepted, but not canonical: byte {at} of\n{text}");
                        accepted += 1;
                    }
                    Err(e) => {
                        assert_eq!(e.exit, 65, "byte {at}: {e:?}");
                        refused += 1;
                    }
                }
            }
        }
    }
    assert!(accepted > 50 && refused > 10 * accepted, "{accepted} accepted, {refused} refused");
}

// @spec NC-GYM-CARD-WORLD-097
#[test]
fn a_version_2_number_that_would_fit_after_cutting_its_high_bits_is_exit_65() {
    let base = text_2();
    let mut changed = Vec::new();
    for name in ["rules_version", "payment_late_max_days", "payment_stop_max", "payment_split_permille", "payment_edge_permille"] {
        let value: u64 = line(&base, name).parse().unwrap();
        changed.push((name.to_owned(), with(&base, name, &(value + (1 << 32)).to_string())));
    }
    for name in ["payment_over_max", "records_payment", "payments", "payments_beyond_range"] {
        changed.push((name.to_owned(), with(&base, name, "18446744073709551617")));
    }
    changed.push(("payer_classes".to_owned(), base.replace("full:35", "full:4294967331")));
    all_refused(&base, changed);
}

// ---------------------------------------------------------------------------------- through the generator

/// A directory that holds `stream` and the manifest of these parameters for it.
fn finished(dir: &Path, params: &WorldParams, stream: &[u8]) -> Manifest {
    let m = Manifest {
        generator_version: GENERATOR_VERSION,
        params: params.clone(),
        ingress_bytes: stream.len() as u64,
        ingress_sha256: sha256(stream),
        ..manifest_5()
    };
    write_target(dir, &m.to_bytes(), stream);
    // As it is on disk: without the counts for which the version has no line.
    let (mut records, mut world, version) = (m.records.clone(), m.world.clone(), params.rules.version());
    if version != 5 {
        (records.limit_set, world.limits_beyond_range) = (0, 0);
    }
    if ![4, 5].contains(&version) {
        world.approvals_never_cleared = 0;
    }
    if ![2, 3, 4, 5].contains(&version) {
        (records.payment, world.payments, world.payments_beyond_range) = (0, 0, 0);
    }
    Manifest { records, world, ..m }
}

// @spec NC-GYM-CARD-WORLD-088, NC-GYM-CARD-WORLD-212
#[test]
fn generate_keeps_a_finished_stream_of_the_requested_rules_version_be_it_1_2_3_4_or_5() {
    let dir = scratch("kept").join("t");
    for rules in [Rules::V1, Rules::V2(defaults()), Rules::V3(defaults(), default_fees()), of_4(), of_5()] {
        let params = WorldParams { rules, ..small() };
        let m = finished(&dir, &params, &[7; 256]);
        let before = snapshot(&dir);
        assert_eq!(make(&params, &dir), Ok(m), "version {}", params.rules.version());
        assert_eq!(snapshot(&dir), before);
    }
}

// @spec NC-GYM-CARD-WORLD-085, NC-GYM-CARD-WORLD-086
#[test]
fn generate_refuses_a_target_of_another_rules_version_or_other_settings_of_its_version_with_exit_64() {
    let dir = scratch("other-version").join("t");
    let at = |rules| WorldParams { rules, ..small() };
    let one_day_more = PaymentParams { payment_late_max_days: 11, ..defaults() };
    for (requested, found) in [
        (Rules::V1, Rules::V2(defaults())),
        (Rules::V1, Rules::of(6)),
        (Rules::V2(defaults()), Rules::V1),
        (Rules::V2(defaults()), Rules::of(6)),
        (Rules::V2(defaults()), Rules::V2(one_day_more.clone())),
        (Rules::V1, Rules::V3(defaults(), default_fees())),
        (Rules::V2(defaults()), Rules::V3(defaults(), default_fees())),
        (Rules::V3(defaults(), default_fees()), Rules::V1),
        (Rules::V3(defaults(), default_fees()), Rules::V2(defaults())),
        (Rules::V3(defaults(), default_fees()), Rules::of(6)),
        (Rules::V3(defaults(), default_fees()), Rules::V3(one_day_more.clone(), default_fees())),
        (Rules::V3(defaults(), default_fees()), Rules::V3(defaults(), LateFeeParams { late_fee_first: 3_001, ..default_fees() })),
        (Rules::V3(defaults(), default_fees()), Rules::V3(defaults(), LateFeeParams { late_fee_repeat: 4_099, ..default_fees() })),
        (Rules::V1, of_4()),
        (Rules::V2(defaults()), of_4()),
        (Rules::V3(defaults(), default_fees()), of_4()),
        (of_4(), Rules::V1),
        (of_4(), Rules::V2(defaults())),
        (of_4(), Rules::V3(defaults(), default_fees())),
        (of_4(), Rules::of(6)),
        (of_4(), Rules::V4(one_day_more, default_fees(), default_holds())),
        (of_4(), Rules::V4(defaults(), LateFeeParams { late_fee_first: 3_001, ..default_fees() }, default_holds())),
        (of_4(), Rules::V4(defaults(), default_fees(), HoldParams { hold_days: 8, ..default_holds() })),
        (of_4(), Rules::V4(defaults(), default_fees(), HoldParams { uncleared_permille: 11, ..default_holds() })),
        (Rules::V1, of_5()),
        (Rules::V2(defaults()), of_5()),
        (Rules::V3(defaults(), default_fees()), of_5()),
        (of_4(), of_5()),
        (of_5(), Rules::V1),
        (of_5(), Rules::V2(defaults())),
        (of_5(), Rules::V3(defaults(), default_fees())),
        (of_5(), of_4()),
        (of_5(), Rules::of(6)),
        (of_5(), another_5(|p, _, _, _| p.payment_late_max_days = 11)),
        (of_5(), another_5(|_, fees, _, _| fees.late_fee_first = 3_001)),
        (of_5(), another_5(|_, _, holds, _| holds.hold_days = 8)),
        (of_5(), another_5(|_, _, _, limits| limits.request_limit_permille = 501)),
        (of_5(), another_5(|_, _, _, limits| limits.request_limit_min = 11)),
        (of_5(), another_5(|_, _, _, limits| limits.request_limit_max = 41)),
        (of_5(), another_5(|_, _, _, limits| limits.request_limit_first_day = 15)),
        (of_5(), another_5(|_, _, _, limits| limits.request_limit_spread_days = 15)),
    ] {
        finished(&dir, &at(found.clone()), &[7; 256]);
        let before = snapshot(&dir);
        let what = format!("{requested:?} over {found:?}");
        let message = refused(make(&at(requested), &dir), 64, &what);
        assert!(message.contains(dir.to_str().unwrap()), "{what}: {message}");
        assert_eq!(snapshot(&dir), before, "{what}");
    }
}

/// Version 5 with one setting changed.
fn another_5(edit: fn(&mut PaymentParams, &mut LateFeeParams, &mut HoldParams, &mut LimitParams)) -> Rules {
    let (mut payments, mut fees, mut holds, mut limits) = (defaults(), default_fees(), default_holds(), default_limits());
    edit(&mut payments, &mut fees, &mut holds, &mut limits);
    Rules::V5(payments, fees, holds, limits)
}

/// Approves nothing, and gives every account that is asked for a statement of the day that has just ended:
/// 100 dollars, due 25 days later.
#[derive(Default)]
pub(super) struct SameStatement {
    last_timestamp: u64,
}

impl ReferenceModel for SameStatement {
    fn push(&mut self, record: &[u8; 128]) -> ModelAnswer {
        self.last_timestamp = u64::from_le_bytes(record[8..16].try_into().unwrap());
        ModelAnswer { egress: false, dead_lettered: false }
    }
    fn last_statement(&self, _account: u32) -> Option<StatementAsked> {
        let closing_day = day_of(self.last_timestamp) - 1;
        Some(StatementAsked { closing_day, due_day: closing_day + 25, new_balance: 10_000, minimum_due: 2_500 })
    }
}

// @spec NC-GYM-CARD-WORLD-275, NC-GYM-CARD-WORLD-276, NC-GYM-CARD-WORLD-277
#[test]
fn a_generated_manifest_of_version_2_to_5_counts_the_payments_written_and_those_beyond_the_range() {
    for version in ["2", "3", "4", "5"] {
        counts_the_payments(version);
    }
}

fn counts_the_payments(version: &str) {
    let dir = scratch(&format!("payment-counts-{version}"));
    // Every account closes on 5 January, 5 February and 5 March and pays each statement in two halves on its due
    // day: 30 January, 1 March, and 30 March, which lies beyond the range.
    let payments = PaymentParams {
        payer_classes: vec![PayerClass { behaviour: Behaviour::Full, weight: 1 }],
        payment_lead_weights: vec![1],
        payment_split_permille: 1_000,
        payment_edge_permille: 0,
        ..defaults()
    };
    let params = WorldParams {
        rules: match version {
            "2" => Rules::V2(payments),
            "3" => Rules::V3(payments, default_fees()),
            "4" => Rules::V4(payments, default_fees(), default_holds()),
            _ => Rules::V5(payments, default_fees(), default_holds(), default_limits()),
        },
        end_date: 21_253, // 2028-03-10
        cycle_day_min: 5,
        cycle_day_max: 5,
        activity_classes: vec![ActivityClass { weight: 1, rate: 0 }],
        ..small()
    };
    let m = generate_with(&params, &dir, &mut SameStatement::default()).unwrap();
    let text = std::fs::read_to_string(dir.join("ingress.manifest")).unwrap();
    assert_eq!(text.as_bytes(), m.to_bytes());
    assert_eq!(line(&text, "rules_version"), version);
    let written = file_records(&dir.join("ingress.bin")).iter().filter(|r| class(r) == RecordClass::Data(RecordKind::Payment)).count();
    assert_eq!(written, 3 * 2 * 2);
    for (name, count) in [("records_payment", "12"), ("payments", "12"), ("payments_beyond_range", "6")] {
        assert_eq!(line(&text, name), count, "{name} at version {version}");
    }
}

// @spec NC-GYM-CARD-WORLD-275
#[test]
fn a_generated_manifest_of_version_1_says_so_and_has_no_line_of_version_2() {
    let dir = scratch("version-1");
    make(&small(), &dir).unwrap();
    let text = std::fs::read_to_string(dir.join("ingress.manifest")).unwrap();
    assert_eq!(line(&text, "rules_version"), "1");
    assert!(ADDED.iter().all(|name| !text.contains(&format!("\n{name} = "))));
}

// ------------------------------------------------------------------------ the year, mostly at scale release

/// The stream of the set `year`, generated once for all tests of this process.
fn year() -> &'static (Manifest, PathBuf) {
    static YEAR: OnceLock<(Manifest, PathBuf)> = OnceLock::new();
    YEAR.get_or_init(|| {
        let dir = scratch("scale-release-year");
        (generate(&WorldParams::year(), &dir).unwrap(), dir)
    })
}

// @spec NC-GYM-CARD-WORLD-307
#[test]
#[ignore = "scale release: generates the set year"]
fn scale_release_the_year_expects_90_to_97_percent_of_its_requests_approved() {
    let text = std::fs::read_to_string(year().1.join("ingress.manifest")).unwrap();
    let count = |name: &str| line(&text, name).parse::<u64>().unwrap();
    let (approved, requests) = (count("requests_expected_approved"), count("requests"));
    assert!(requests > 0 && 90 * requests <= 100 * approved && 100 * approved <= 97 * requests, "{approved} of {requests}");
}

// @spec NC-GYM-CARD-WORLD-308
#[test]
#[ignore = "scale release: generates the set year"]
fn scale_release_every_month_of_the_year_holds_a_request_declined_for_funds() {
    let records = file_records(&year().1.join("ingress.bin"));
    let legs = |kind| records.iter().filter(move |r| class(r) == RecordClass::Data(kind)).map(|r| Leg::read(&record::from_bytes(r)));
    let cleared: BTreeSet<u32> = legs(RecordKind::Clearing).map(|leg| leg.approval_slot).collect();
    let mut in_window: BTreeMap<u32, u32> = BTreeMap::new();
    let mut declined: BTreeMap<(u32, u8), u64> = BTreeMap::new();
    for r in &records {
        match class(r) {
            RecordClass::Tick => in_window.clear(),
            RecordClass::Data(RecordKind::AuthDecide) => {
                let leg = Leg::read(&record::from_bytes(r));
                let earlier = in_window.entry(leg.account_slot).or_default();
                let date = civil(day_of(leg.timestamp_ns));
                // Later requests may be cleared beyond the range, and from the 17th on no decision is logged.
                if *earlier < 16 && (date.month, date.day) < (12, 26) && !cleared.contains(&leg.approval_slot) {
                    *declined.entry((date.year, date.month)).or_default() += 1;
                }
                *earlier += 1;
            }
            _ => {}
        }
    }
    assert_eq!(declined.keys().copied().collect::<Vec<_>>(), (1..=12).map(|month| (2028, month)).collect::<Vec<_>>(), "{declined:?}");
}

// @spec NC-GYM-CARD-WORLD-309
#[test]
fn every_payment_behaviour_has_an_account_in_the_year() {
    let params = WorldParams::year();
    let classes = &payments_of(&params).payer_classes;
    let sum: u64 = classes.iter().map(|c| u64::from(c.weight)).sum();
    let mut accounts = [0u32; 7];
    for account in 0..params.accounts {
        // The key of §3.1, written out: the root, the concern PAYER, the account.
        let k = [10, u64::from(account)].iter().fold(splitmix64_once(params.seed), |k, v| splitmix64_once(k ^ v));
        let mut left = SplitMix64::new(k).next() % sum;
        let drawn = classes.iter().find(|c| {
            let here = left < u64::from(c.weight);
            left = left.saturating_sub(u64::from(c.weight));
            here
        });
        let behaviour = drawn.expect("the draw is below the sum").behaviour;
        accounts[BEHAVIOURS.iter().position(|(b, _)| *b == behaviour).unwrap()] += 1;
    }
    assert!(accounts.iter().all(|n| *n > 0), "{accounts:?}");
}
