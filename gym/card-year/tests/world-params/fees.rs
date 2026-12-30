// lane: world-params
//! What rules version 3 adds (`world-design.md` §2.5, §6.1): the late fee amounts, the set `fees`, the two further lines of the
//! manifest, and what the reader and the commands do with a manifest of version 3 that lacks a line.

use super::holds::default_holds;
use super::limits::default_limits;
use super::pay::{after, defaults, payers, text_of, text_with_additions, without, ADDED, PAYMENT_LINES};
use super::*;
use nc_gym_card::world::{LateFeeParams, PayerClass};
use std::process::Output;

/// The names of the two lines that rules versions 3, 4 and 5 have and no other version.
pub(super) const FEE_NAMES: [&str; 2] = ["late_fee_first", "late_fee_repeat"];

/// The defaults of §2.5.
pub(super) fn default_fees() -> LateFeeParams {
    LateFeeParams { late_fee_first: 3_000, late_fee_repeat: 4_100 }
}

/// The lines of the defaults, as §6.1 prints them.
pub(super) const FEE_LINES: &str = "\
late_fee_first = 3000
late_fee_repeat = 4100
";

/// The printed manifest with the lines of version 3, under any rules version.
pub(super) fn text_with_fees(rules_version: &str) -> String {
    after(&text_with_additions(rules_version), "payment_edge_permille", FEE_LINES)
}

pub(super) fn text_3() -> String {
    text_with_fees("3")
}

/// The values of [`text_3`].
pub(super) fn manifest_3() -> Manifest {
    let mut m = pay::manifest_2();
    m.params.rules = Rules::V3(defaults(), default_fees());
    m
}

/// The default world at version 3 with these amounts.
fn with_fees(late_fee_first: u32, late_fee_repeat: u32) -> WorldParams {
    WorldParams { rules: Rules::V3(defaults(), LateFeeParams { late_fee_first, late_fee_repeat }), ..slice_literal() }
}

/// As [`with_fees`], at version 4 with the default hold settings.
fn with_fees_at_4(late_fee_first: u32, late_fee_repeat: u32) -> WorldParams {
    WorldParams { rules: Rules::V4(defaults(), LateFeeParams { late_fee_first, late_fee_repeat }, default_holds()), ..slice_literal() }
}

/// As [`with_fees_at_4`], at version 5 with the default limit settings.
fn with_fees_at_5(late_fee_first: u32, late_fee_repeat: u32) -> WorldParams {
    let fees = LateFeeParams { late_fee_first, late_fee_repeat };
    WorldParams { rules: Rules::V5(defaults(), fees, default_holds(), default_limits()), ..slice_literal() }
}

/// Payment settings of which none has its default value.
pub(super) fn own_payments() -> PaymentParams {
    PaymentParams {
        payer_classes: payers([1; 7]),
        payment_lead_weights: vec![5, 6],
        payment_late_max_days: 7,
        payment_stop_max: 0,
        payment_over_max: 8,
        payment_split_permille: 9,
        payment_edge_permille: 11,
    }
}

// ----------------------------------------------------------------------- the set and the rules version

// @spec NC-GYM-CARD-WORLD-340
#[test]
fn the_set_fees_is_the_small_world_of_twelve_cycles_that_the_design_describes() {
    let payer = |name: usize, weight| PayerClass { behaviour: payers([1; 7])[name].behaviour, weight };
    let payments = PaymentParams {
        // full, minimum, part, short, late, stop, over
        payer_classes: vec![payer(0, 4), payer(1, 4), payer(2, 1), payer(3, 1), payer(4, 1), payer(5, 2), payer(6, 1)],
        payment_stop_max: 2,
        payment_edge_permille: 250,
        ..defaults()
    };
    let expected = WorldParams {
        rules: Rules::V3(payments, LateFeeParams { late_fee_first: 2_000, late_fee_repeat: 2_900 }),
        accounts: 48,
        start_date: 21_336, // 2028-06-01
        end_date: 21_700,   // 2029-05-31
        settlement_period_s: 86_400,
        approvals_per_account: 128,
        limit_bands: vec![LimitBand { weight: 1, low: 2_000_000, high: 4_000_000 }],
        activity_classes: [50, 200].map(|rate| ActivityClass { weight: 1, rate }).to_vec(),
        burst_permille: 0,
        ..slice_literal()
    };
    assert_eq!(WorldParams::fees(), expected);
    let lines = expected.lines();
    assert_eq!((line(&lines, "start_date"), line(&lines, "end_date")), ("2028-06-01", "2029-05-31"));
    assert_eq!((expected.days(), expected.statements_per_account()), (365, 12));
    assert_eq!(expected.validate(), Ok(()));
}

#[test]
fn the_default_amounts_are_those_of_the_design() {
    assert_eq!(LateFeeParams::default(), default_fees());
}

// @spec NC-GYM-CARD-WORLD-303
#[test]
fn each_group_of_settings_belongs_to_the_version_that_brings_it_and_to_every_later_known_one() {
    let (payments, fees) = (own_payments(), LateFeeParams { late_fee_first: 1, late_fee_repeat: 2 });
    let holds = HoldParams { hold_days: 3, uncleared_permille: 4 };
    let limits = LimitParams { request_limit_permille: 5, ..default_limits() };
    for (rules, has) in [
        (Rules::V1, (None, None, None, None)),
        (Rules::V2(payments.clone()), (Some(&payments), None, None, None)),
        (Rules::V3(payments.clone(), fees.clone()), (Some(&payments), Some(&fees), None, None)),
        (Rules::V4(payments.clone(), fees.clone(), holds.clone()), (Some(&payments), Some(&fees), Some(&holds), None)),
        (Rules::V5(payments.clone(), fees.clone(), holds.clone(), limits.clone()), (Some(&payments), Some(&fees), Some(&holds), Some(&limits))),
        (Rules::of(6), (None, None, None, None)),
        (Rules::of(0), (None, None, None, None)),
    ] {
        assert_eq!((rules.payments(), rules.late_fees(), rules.holds(), rules.limits()), has, "{rules:?}");
    }
}

// @spec NC-GYM-CARD-WORLD-341
#[test]
fn rules_version_3_gives_the_default_amounts_keeps_payment_settings_and_changes_nothing_else() {
    for (before, payments) in [(Rules::V1, defaults()), (Rules::V2(own_payments()), own_payments()), (Rules::of(6), defaults())] {
        let mut p = WorldParams { rules: before, ..small() };
        assert_eq!(p.set_rules_version(3), Ok(()));
        assert_eq!(p, WorldParams { rules: Rules::V3(payments, default_fees()), ..small() });
    }
}

// @spec NC-GYM-CARD-WORLD-342
#[test]
fn rules_version_3_changes_nothing_of_parameters_that_have_it() {
    let own = WorldParams { rules: Rules::V3(own_payments(), LateFeeParams { late_fee_first: 7, late_fee_repeat: 0 }), ..small() };
    let mut p = own.clone();
    assert_eq!(p.set_rules_version(3), Ok(()));
    assert_eq!(p, own);
}

// @spec NC-GYM-CARD-WORLD-343
#[test]
fn rules_version_2_removes_the_amounts_of_version_3_and_keeps_its_payment_settings() {
    let mut p = WorldParams { rules: Rules::V3(own_payments(), default_fees()), ..small() };
    assert_eq!(p.set_rules_version(2), Ok(()));
    assert_eq!(p, WorldParams { rules: Rules::V2(own_payments()), ..small() });
}

// --------------------------------------------------------------------------------- setting the amounts

// @spec NC-GYM-CARD-WORLD-344
#[test]
fn a_late_fee_amount_at_any_version_but_3_4_and_5_is_exit_64_names_the_amount_and_changes_nothing() {
    for rules in [Rules::V1, Rules::V2(defaults()), Rules::of(0), Rules::of(6)] {
        for name in FEE_NAMES {
            for value in ["3000", "4100", "0", "", "nonsense"] {
                let own = WorldParams { rules: rules.clone(), ..small() };
                let mut p = own.clone();
                let message = refused(p.set(name, value), 64, name);
                assert!(names(&message, name), "{message:?} does not name {name}");
                assert_eq!(p, own, "{name}");
            }
        }
    }
}

// @spec NC-GYM-CARD-WORLD-201, NC-GYM-CARD-WORLD-244
#[test]
fn at_version_3_every_payment_setting_and_both_amounts_can_be_set_each_alone() {
    let mut p = WorldParams { rules: Rules::V3(own_payments(), LateFeeParams { late_fee_first: 1, late_fee_repeat: 2 }), ..small() };
    for l in PAYMENT_LINES.lines() {
        let (name, value) = l.split_once(" = ").unwrap();
        assert_eq!(p.set(name, value), Ok(()), "{name}");
    }
    assert_eq!(p.rules, Rules::V3(defaults(), LateFeeParams { late_fee_first: 1, late_fee_repeat: 2 }));
    p.set("late_fee_first", "3000").unwrap();
    assert_eq!(p.rules, Rules::V3(defaults(), LateFeeParams { late_fee_first: 3_000, late_fee_repeat: 2 }));
    p.set("late_fee_repeat", "4100").unwrap();
    assert_eq!(p, WorldParams { rules: Rules::V3(defaults(), default_fees()), ..small() });
    // The range is left to `validate`.
    p.set("late_fee_first", "65536").unwrap();
    assert_eq!(p.rules, Rules::V3(defaults(), LateFeeParams { late_fee_first: 65_536, late_fee_repeat: 4_100 }));
}

// @spec NC-GYM-CARD-WORLD-201
#[test]
fn a_late_fee_amount_that_is_not_in_the_manifests_text_form_is_exit_64_and_changes_nothing() {
    let own = with_fees(1, 2);
    for name in FEE_NAMES {
        for value in ["", " ", "-1", "+1", "01", "1 ", " 1", "1_0", "1.5", "ten", "4294967296", "99999999999999999999999"] {
            let mut p = own.clone();
            refused(p.set(name, value), 64, &format!("{name} = {value:?}"));
            assert_eq!(p, own, "{name} = {value:?}");
        }
    }
}

// @spec NC-GYM-CARD-WORLD-345, NC-GYM-CARD-WORLD-005, NC-GYM-CARD-WORLD-199
#[test]
fn an_amount_above_65535_is_exit_64_and_named_by_validate_and_generate_whatever_the_target_holds() {
    let dir = scratch("refused-fees").join("never");
    let held = scratch("refused-fees-held");
    write_target(&held, b"no manifest", b"");
    for value in [65_536, 65_537, 1 << 31, u32::MAX] {
        for (params, name, other) in [
            (with_fees(value, 1), "late_fee_first", "late_fee_repeat"),
            (with_fees(1, value), "late_fee_repeat", "late_fee_first"),
            (with_fees_at_4(value, 1), "late_fee_first", "late_fee_repeat"),
            (with_fees_at_4(1, value), "late_fee_repeat", "late_fee_first"),
            (with_fees_at_5(value, 1), "late_fee_first", "late_fee_repeat"),
            (with_fees_at_5(1, value), "late_fee_repeat", "late_fee_first"),
        ] {
            for result in [
                params.validate(),
                generate(&params, &dir).map(|_| ()),
                make(&params, &dir).map(|_| ()),
                make(&params, &held).map(|_| ()),
            ] {
                let message = refused(result, 64, &format!("{name} = {value}"));
                assert!(names(&message, name) && !names(&message, other), "{name} = {value}: {message}");
            }
            assert!(!dir.exists());
        }
    }
}

// @spec NC-GYM-CARD-WORLD-346
#[test]
fn any_two_amounts_of_0_to_65535_are_accepted_and_read_back_whichever_is_the_larger() {
    let values = [0, 1, 2_499, 2_500, 3_000, 4_100, 65_534, 65_535];
    for first in values {
        for repeat in values {
            for params in [with_fees(first, repeat), with_fees_at_4(first, repeat), with_fees_at_5(first, repeat)] {
                assert_eq!(params.validate(), Ok(()), "{first}, {repeat}");
                let m = Manifest { params, ..manifest_3() };
                assert_eq!(Manifest::parse(&m.to_bytes()), Ok(m), "{first}, {repeat}");
            }
        }
    }
}

// @spec NC-GYM-CARD-WORLD-235
#[test]
fn the_amounts_are_judged_in_line_order_after_the_payment_settings_and_before_the_joined_rules() {
    let first_only = |p: WorldParams, first: &str, second: &str| {
        let message = refused(p.validate(), 64, &format!("{first} before {second}"));
        assert!(names(&message, first) && !names(&message, second), "{first} before {second}: {message}");
    };
    let high = || with_fees(65_536, 65_536);
    let edge = PaymentParams { payment_edge_permille: 1_001, ..defaults() };
    let both = LateFeeParams { late_fee_first: 65_536, late_fee_repeat: 65_536 };
    first_only(WorldParams { rules: Rules::V3(edge, both), ..slice_literal() }, "payment_edge_permille", "late_fee_first");
    first_only(high(), "late_fee_first", "late_fee_repeat");
    first_only(WorldParams { prompt_max_s: 0, ..high() }, "prompt_max_s", "late_fee_first");
    let repeat = || with_fees(0, 65_536);
    first_only(WorldParams { end_date: 21_183, ..repeat() }, "late_fee_repeat", "end_date");
    first_only(WorldParams { cycle_day_min: 6, cycle_day_max: 5, ..repeat() }, "late_fee_repeat", "cycle_day_min");
    first_only(WorldParams { accounts: 65_537, approvals_per_account: 65_532, ..repeat() }, "late_fee_repeat", "slot_count");
}

// --------------------------------------------------------------------------------- the manifest's writer

// @spec NC-GYM-CARD-WORLD-358, NC-GYM-CARD-WORLD-091, NC-GYM-CARD-WORLD-273, NC-GYM-CARD-WORLD-276
#[test]
fn a_version_3_manifest_is_the_version_2_text_with_the_two_amounts_after_the_last_payment_setting() {
    let text = text_3();
    assert_eq!(text.lines().count(), SLICE_MANIFEST.lines().count() + 12);
    assert_eq!(text_of(&manifest_3()), text);
    let names: Vec<_> = text.lines().map(|l| l.split_once(" = ").unwrap().0).collect();
    let at = |name: &str| names.iter().position(|n| *n == name).unwrap();
    let from = at("payment_edge_permille");
    assert_eq!(names[from..from + 4], ["payment_edge_permille", "late_fee_first", "late_fee_repeat", "statements_per_account"]);
    // The whole text once more: the line `identity` stays the last one, so nothing can follow it.
    let whole = String::from_utf8(manifest_3().to_bytes()).unwrap();
    assert_eq!(whole, stated(&text));
    assert!(whole.lines().last().unwrap().starts_with("identity = "));
}

// @spec NC-GYM-CARD-WORLD-219, NC-GYM-CARD-WORLD-273, NC-GYM-CARD-WORLD-358
#[test]
fn the_parameter_lines_of_version_3_go_on_to_the_repeat_amount() {
    assert_eq!(with_fees(3_000, 4_100).lines(), format!("{}{PAYMENT_LINES}{FEE_LINES}", parameter_lines()));
    let own = with_fees(0, 65_535).lines();
    assert!(own.ends_with("\nlate_fee_first = 0\nlate_fee_repeat = 65535\n"), "{own}");
}

// --------------------------------------------------------------------------------- the manifest's reader

/// Asserts that the reader refuses this text, the hash of which is right, and for another reason than the hash.
#[track_caller]
pub(super) fn refused_text(what: &str, text: &str) {
    let e = Manifest::parse(stated(text).as_bytes()).expect_err(what);
    assert_eq!((e.exit, e.code), (65, Some("CARD-E-MANIFEST")), "{what}: {e:?}");
    assert!(!e.message.contains(DAMAGED), "{what}: {e:?}");
}

// The reproduction of the break: a reader that takes 3 for an unknown version reads the lines of version 1.
// @spec NC-GYM-CARD-WORLD-279, NC-GYM-CARD-WORLD-339, NC-GYM-CARD-WORLD-360
#[test]
fn a_manifest_that_says_version_3_with_the_lines_of_version_1_or_2_alone_is_exit_65() {
    refused_text("the lines of version 1", &with(SLICE_MANIFEST, "rules_version", "3"));
    refused_text("the lines of version 2", &text_with_additions("3"));
    for (kind, further) in [("mutated", MUTATED_LINES), ("edited", EDITED_LINES)] {
        let text = with(&with(SLICE_MANIFEST, "rules_version", "3"), "kind", kind) + further;
        refused_text(kind, &text);
    }
}

// @spec NC-GYM-CARD-WORLD-279, NC-GYM-CARD-WORLD-339, NC-GYM-CARD-WORLD-360
#[test]
fn a_version_3_manifest_that_lacks_any_line_that_version_1_does_not_have_is_exit_65() {
    let full = text_3();
    let mut texts: Vec<_> = ADDED.iter().chain(&FEE_NAMES).map(|name| (format!("without {name}"), without(&full, name))).collect();
    texts.push(("without the payment lines".to_owned(), ADDED.iter().fold(full.clone(), |text, name| without(&text, name))));
    all_refused(&full, texts);
}

// @spec NC-GYM-CARD-WORLD-359, NC-GYM-CARD-WORLD-339
#[test]
fn a_manifest_of_another_version_with_a_line_of_an_amount_is_exit_65_whatever_its_value() {
    for version in ["1", "2", "0", "6", "4294967295"] {
        let base = if version == "2" { text_with_additions("2") } else { with(SLICE_MANIFEST, "rules_version", version) };
        // Where version 3 has the lines, as far as this version has a line there.
        let before = if version == "2" { "payment_edge_permille" } else { "prompt_max_s" };
        let mut texts = Vec::new();
        for value in ["0", "3000", "4100", "65535", "65536", ""] {
            for further in [
                format!("late_fee_first = {value}\n"),
                format!("late_fee_repeat = {value}\n"),
                format!("late_fee_first = {value}\nlate_fee_repeat = {value}\n"),
            ] {
                texts.push((format!("{further:?} at version {version}"), after(&base, before, &further)));
                texts.push((format!("{further:?} at the end, at version {version}"), format!("{base}{further}")));
            }
        }
        all_refused(&base, texts);
    }
}

// @spec NC-GYM-CARD-WORLD-361, NC-GYM-CARD-WORLD-339, NC-GYM-CARD-WORLD-216, NC-GYM-CARD-WORLD-313
#[test]
fn a_version_3_manifest_with_an_amount_above_65535_or_none_at_all_is_exit_65() {
    let base = text_3();
    let mut texts = Vec::new();
    for name in FEE_NAMES {
        // The last one is 3,000 or 4,100 once its high bits are cut off.
        let wrapped = (line(&base, name).parse::<u64>().unwrap() + (1 << 32)).to_string();
        for value in ["65536", "69636", "4294967295", &wrapped, "18446744073709551617", "-1", "", "03000"] {
            texts.push((format!("{name} = {value:?}"), with(&base, name, value)));
        }
    }
    all_refused(&base, texts);
}

// @spec NC-GYM-CARD-WORLD-339
#[test]
fn a_version_3_manifest_with_a_line_behind_or_before_its_identity_that_belongs_elsewhere_is_exit_65() {
    let base = text_3();
    let moved = |name: &str| format!("{}{name} = {}\n", without(&base, name), line(&base, name));
    let mut texts: Vec<_> = FEE_NAMES.iter().map(|name| (format!("{name} as the last line before identity"), moved(name))).collect();
    texts.push(("a second line identity".to_owned(), stated(&base)));
    all_refused(&base, texts);
    // Behind it: the text does not end with the line `identity`.
    let behind = format!("{}late_fee_repeat = 4100\n", stated(&without(&base, "late_fee_repeat")));
    refused(Manifest::parse(behind.as_bytes()), 65, "a fee line behind identity");
}

// ------------------------------------------------------------------------- the commands over such a manifest

pub(super) fn card_year(dir: &Path, line: &str) -> Output {
    let arguments = line.split(' ').map(|a| a.replace("{}", dir.to_str().unwrap()));
    Command::new(env!("CARGO_BIN_EXE_card-year")).args(arguments).output().unwrap()
}

/// Every file below `dir` but the lock files, with its bytes, inode and time of change.
pub(super) fn files_but_locks(dir: &Path) -> BTreeMap<PathBuf, (Vec<u8>, u64, i64, i64)> {
    let mut found = BTreeMap::new();
    for entry in std::fs::read_dir(dir).unwrap() {
        let path = entry.unwrap().path();
        let m = path.symlink_metadata().unwrap();
        if m.is_dir() {
            found.extend(files_but_locks(&path));
        } else if path.extension().is_none_or(|e| e != "lock") {
            found.insert(path.clone(), (std::fs::read(&path).unwrap(), m.ino(), m.mtime(), m.mtime_nsec()));
        }
    }
    found
}

// @spec NC-GYM-CARD-WORLD-368
#[test]
fn every_command_over_a_directory_whose_manifest_says_version_3_and_lacks_lines_exits_65_and_changes_no_file() {
    let root = scratch("says-3");
    for rules in [Rules::V1, Rules::V2(defaults())] {
        for has_run in [false, true] {
            let dir = root.join(format!("{}-{has_run}", rules.version()));
            generate(&WorldParams { rules: rules.clone(), ..small() }, &dir).unwrap();
            if has_run {
                let run = card_year(&dir, "run --dir {}");
                assert_eq!(run.status.code(), Some(0), "{run:?}");
            }
            let manifest = dir.join("ingress.manifest");
            let lines = unstated(std::fs::read(&manifest).unwrap());
            std::fs::write(&manifest, stated(&with(&lines, "rules_version", "3"))).unwrap();
            let before = files_but_locks(&dir);
            for line in ["run --dir {}", "compare {}", "report statements {}", "report decisions {}", "report summary {}", "check {}", "check-stream {}"] {
                let what = format!("{line} with the lines of version {}, a run before: {has_run}", rules.version());
                let ended = card_year(&dir, line);
                let last = String::from_utf8_lossy(&ended.stderr).lines().last().unwrap_or_default().to_owned();
                assert_eq!(ended.status.code(), Some(65), "{what}: {ended:?}");
                assert!(last.contains("CARD-E-MANIFEST"), "{what}: {last}");
                assert!(files_but_locks(&dir) == before, "{what} changed a file");
            }
        }
    }
}
