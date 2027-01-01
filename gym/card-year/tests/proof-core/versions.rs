// lane: proof-core
//! What rules version 2 adds to the commands (`proof-design.md` §2, §4), and that version 1 shows none of it. A test
//! that needs work of a sibling lane is ignored under that lane's name.
use crate::args::{refused_before_anything_exists, split};
use crate::inputs::{beside, slots, AT, LINES};
use crate::pipeline::{copy, finished, read, refused_rows, stream, text, Prepare, HOSTILE, SHORT};
use crate::support::*;
use nc_gym_card::proof::args::{Command, WorldChoice};
use nc_gym_card::proof::digest::{PaymentCounts, StateCounts, VERSION_LINE};
use nc_gym_card::proof::image::Image;
use nc_gym_card::proof::{cli, evidence, report_cmd, run_cmd, rundir};
use nc_gym_card::wire::{RunConstants, RunParams};
use nc_gym_card::world::{
    Behaviour, Derivation, Manifest, MutationRequest, PayerClass, PaymentParams, Rules, WorldParams, HOLD_SETTINGS, LATE_FEE_SETTINGS, LIMIT_SETTINGS,
    PAYMENT_SETTINGS,
};
use std::path::{Path, PathBuf};

/// Every payment setting as a flag, with a value it accepts.
const PAYMENT_FLAGS: [&str; 7] = [
    "--payer-classes full:1",
    "--payment-lead-weights 1",
    "--payment-late-max-days 3",
    "--payment-stop-max 3",
    "--payment-over-max 3",
    "--payment-split-permille 3",
    "--payment-edge-permille 3",
];

/// The stream that a command line names, or the exit code and the message of its refusal.
fn choice(line: &str) -> Result<WorldChoice, (i32, String)> {
    match cli::parse(&split(line)) {
        Ok(Command::Generate(g)) => Ok(g.world),
        Ok(Command::Run(r)) => Ok(r.world),
        Ok(other) => panic!("`{line}` is {other:?}"),
        Err(e) => Err((e.exit, e.message)),
    }
}

/// The set and the parameters that a command line names.
fn params(line: &str) -> (String, WorldParams) {
    match choice(line) {
        Ok(WorldChoice::Params { name, params }) => (name, params),
        other => panic!("`{line}`: {other:?}"),
    }
}

/// Version 2 with settings made here, since its defaults belong to another lane.
fn version_2() -> Rules {
    Rules::V2(PaymentParams {
        payer_classes: vec![PayerClass { behaviour: Behaviour::Full, weight: 1 }],
        payment_lead_weights: vec![1],
        payment_late_max_days: 1,
        payment_stop_max: 1,
        payment_over_max: 1,
        payment_split_permille: 0,
        payment_edge_permille: 0,
    })
}

/// The constants of `inputs::world()` under this rules version.
fn constants(rules_version: u32) -> RunConstants {
    RunConstants::new(&RunParams { accounts: 3, start_day: 21_184, days: 40, approvals: 4, issuers: 2, rules_version, late_fee_first: 0, late_fee_repeat: 0, hold_days: 0, run_tag: 1 }).unwrap()
}

// ---- the flags ----

// @spec NC-GYM-CARD-PROOF-575, NC-GYM-CARD-PROOF-576
#[test]
fn rules_version_1_names_the_stream_that_the_set_slice_has_without_the_flag() {
    let small = "--accounts 3 --end-date 2028-01-02";
    let parent = scratch("version-1-flag");
    for (dir, line) in [
        ("plain", format!("generate {small}")),
        ("generated", format!("generate --rules-version 1 {small}")),
        ("run", format!("run {small} --rules-version 1")),
    ] {
        let e = card_year(&parent, &split(&format!("{line} --dir {dir}")));
        assert_eq!(e.code, Some(0), "{line}: {e:?}");
        assert_eq!(Manifest::read(&parent.join(dir).join("ingress.manifest")).unwrap().rules_version(), 1, "{line}");
        for file in ["ingress.manifest", "ingress.bin"] {
            assert!(read(parent.join(dir).join(file)) == read(parent.join("plain").join(file)), "{line}: {file}");
        }
    }
}

// @spec NC-GYM-CARD-PROOF-575, NC-GYM-CARD-PROOF-576
#[test]
fn generate_and_run_make_a_stream_of_the_version_asked_for_or_else_of_the_set() {
    let parent = scratch("version-2-stream");
    for (i, (line, version)) in [
        ("generate --rules-version 2 --accounts 3 --end-date 2028-01-02", 2),
        ("run --rules-version 2 --accounts 3 --end-date 2028-01-02", 2),
        ("generate --world payments", 2),
        ("run --world payments", 2),
        ("generate --world payments --rules-version 1", 1),
    ]
    .into_iter()
    .enumerate()
    {
        let e = card_year(&parent, &split(&format!("{line} --dir d{i}")));
        assert_eq!(e.code, Some(0), "{line}: {e:?}");
        assert_eq!(Manifest::read(&parent.join(format!("d{i}/ingress.manifest"))).unwrap().rules_version(), version, "{line}");
    }
}

// @spec NC-GYM-CARD-PROOF-577
#[test]
fn a_rules_version_that_is_none_of_1_to_5_is_a_usage_error_about_that_flag() {
    for command in ["generate", "run"] {
        for value in ["0", "6", "12", "x", "''", "01", "+1", "-1", "1,2", "4294967297"] {
            let (exit, message) = choice(&format!("{command} --rules-version {value}")).unwrap_err();
            // An unknown flag is refused with 64 too, and with its name.
            assert!(exit == 64 && message.contains("--rules-version") && !message.contains("unexpected"), "{command} {value:?}: {exit} {message}");
        }
        for line in ["--rules-version", "--rules-version 1 --rules-version 1"] {
            let (exit, message) = choice(&format!("{command} {line}")).unwrap_err();
            assert!(exit == 64 && message.contains("--rules-version") && !message.contains("unexpected"), "{command} {line}: {exit} {message}");
        }
    }
    refused_before_anything_exists("version-6", &["generate --rules-version 6 --dir d", "run --rules-version 6 --dir d", "generate --rules-version 0"]);
}

// @spec NC-GYM-CARD-PROOF-647
#[test]
fn a_fixture_excludes_the_flag_rules_version_in_either_order() {
    for command in ["generate", "run"] {
        for flags in ["--fixture short --rules-version 1", "--rules-version 1 --fixture short", "--rules-version 2 --fixture short", "--rules-version 3 --fixture short", "--fixture fees --rules-version 3", "--rules-version 4 --fixture short"] {
            let (exit, message) = choice(&format!("{command} {flags}")).unwrap_err();
            assert!(exit == 64 && message.contains("--fixture") && message.contains("--rules-version"), "{command} {flags}: {exit} {message}");
        }
    }
}

// @spec NC-GYM-CARD-PROOF-646, NC-GYM-CARD-PROOF-648
#[test]
fn the_flag_rules_version_alone_names_the_set_slice_and_its_place_on_the_line_does_not_matter() {
    for command in ["generate", "run"] {
        assert_eq!(params(&format!("{command} --rules-version 1")), ("slice".to_owned(), WorldParams::slice()));
        let first = params(&format!("{command} --rules-version 1 --world year --accounts 7"));
        assert_eq!((first.0.as_str(), first.1.accounts, first.1.rules.version()), ("year", 7, 1));
        assert_eq!(params(&format!("{command} --accounts 7 --world year --rules-version 1")), first);
    }
}

// @spec NC-GYM-CARD-PROOF-576, NC-GYM-CARD-PROOF-648
#[test]
fn payment_settings_are_read_under_version_2_wherever_the_version_stands() {
    let mut want = WorldParams::slice();
    want.set_rules_version(2).unwrap();
    assert_eq!(params("run --rules-version 2"), ("slice".to_owned(), want.clone()));
    for flag in PAYMENT_FLAGS {
        let (name, value) = flag[2..].split_once(' ').unwrap();
        let mut one = want.clone();
        one.set(&name.replace('-', "_"), value).unwrap();
        assert_ne!(one, want, "{flag} changes nothing");
        for line in [format!("generate {flag} --rules-version 2"), format!("generate --rules-version 2 {flag}")] {
            assert_eq!(params(&line).1, one, "{line}");
        }
    }
    // The set decides without the flag, and version 1 takes the settings away.
    assert_eq!(params("generate --world payments"), ("payments".to_owned(), WorldParams::payments()));
    assert_eq!(params("generate --payment-stop-max 3 --world payments").1.rules.version(), 2);
    let mut one = WorldParams::payments();
    one.set_rules_version(1).unwrap();
    assert_eq!(params("generate --world payments --rules-version 1"), ("payments".to_owned(), one));
}

// @spec NC-GYM-CARD-PROOF-654, NC-GYM-CARD-PROOF-648
#[test]
fn a_payment_flag_at_version_1_is_refused_as_such_before_anything_exists() {
    for flag in PAYMENT_FLAGS {
        let name = flag[2..].split_once(' ').unwrap().0;
        for command in ["generate", "run"] {
            for line in [format!("{flag}"), format!("--rules-version 1 {flag}"), format!("{flag} --rules-version 1"), format!("--world slice {flag}")] {
                let (exit, message) = choice(&format!("{command} {line}")).unwrap_err();
                assert_eq!(exit, 64, "{command} {line}: {message}");
                let named = message.replace('_', "-").contains(name);
                assert!(named && message.contains("version") && !message.contains("unexpected"), "{command} {line}: {message}");
            }
        }
    }
    // The version is lowered before the setting is read, so the setting is refused and not dropped.
    for command in ["generate", "run"] {
        for line in ["--world payments --payment-stop-max 3 --rules-version 1", "--rules-version 1 --payment-stop-max 3 --world payments"] {
            let (exit, message) = choice(&format!("{command} {line}")).unwrap_err();
            assert!(exit == 64 && message.replace('_', "-").contains("payment-stop-max"), "{command} {line}: {exit} {message}");
        }
    }
    let lines = ["generate --payment-stop-max 3 --dir d", "run --payment-stop-max 3 --dir d", "generate --payer-classes full:1", "run --rules-version 1 --payer-classes full:1"];
    refused_before_anything_exists("payment-flag", &lines);
}

// @spec NC-GYM-CARD-PROOF-654
#[test]
fn a_payment_flag_given_twice_or_without_a_value_is_a_usage_error() {
    for flag in PAYMENT_FLAGS {
        let name = flag.split(' ').next().unwrap();
        for (line, why) in [(format!("{flag} {flag}"), "twice"), (name.to_owned(), "needs a value")] {
            let (exit, message) = choice(&format!("generate --rules-version 2 {line}")).unwrap_err();
            assert!(exit == 64 && message.contains(name) && message.contains(why), "{line}: {exit} {message}");
        }
    }
}

// @spec NC-GYM-CARD-PROOF-575, NC-GYM-CARD-PROOF-576
#[test]
fn the_usage_text_names_the_version_flag_the_six_sets_and_the_flag_of_every_setting() {
    let usage = cli::usage();
    let words: Vec<&str> = usage.split([' ', '\n', ',', ';']).collect();
    let of_a_version = PAYMENT_SETTINGS.iter().chain(&LATE_FEE_SETTINGS).chain(&HOLD_SETTINGS).chain(&LIMIT_SETTINGS);
    let flags: Vec<String> = of_a_version.map(|name| format!("--{}", name.replace('_', "-"))).collect();
    assert_eq!(flags.len(), 16);
    for word in ["--rules-version", "1|2|3|4|5", "slice|year|payments|fees|expiry|limits"].into_iter().chain(flags.iter().map(String::as_str)) {
        assert!(words.contains(&word), "{word} is missing from:\n{usage}");
    }
}

// ---- the default directory ----

// @spec NC-GYM-CARD-PROOF-004
#[test]
fn the_default_directory_name_of_version_2_hashes_the_version_line_too() {
    let mut slice = WorldParams::slice();
    slice.set_rules_version(2).unwrap();
    // Known answers, computed with another SHA-256 over the text of the design documents.
    assert_eq!(rundir::default_name("slice", &slice, None).unwrap(), "slice-df4288c514488068");
    let request = MutationRequest { seed: 1, kinds: vec![("corrupt_tick".into(), 1), ("drop_leg".into(), 2)] };
    assert_eq!(rundir::default_name("hostile", &slice, Some(&request)).unwrap(), "hostile-59a2acec1ce1cabc");
}

// @spec NC-GYM-CARD-PROOF-004
#[test]
fn the_default_directory_name_of_versions_3_to_5_hashes_their_settings_and_the_version_line() {
    // Known answers, computed with another SHA-256 over the text of the design documents.
    for (version, name) in [(3, "slice-b2d86a3c6481e187"), (4, "slice-316a355ccf642b46"), (5, "slice-37547e668ccc45c9")] {
        let mut slice = WorldParams::slice();
        slice.set_rules_version(version).unwrap();
        assert_eq!(rundir::default_name("slice", &slice, None).unwrap(), name, "version {version}");
    }
}

// The stream in the directory is a smaller one, so the run is short. That it runs shows the directory was used.
// @spec NC-GYM-CARD-PROOF-655, NC-GYM-CARD-PROOF-047
#[test]
fn run_without_a_directory_and_without_a_stream_flag_works_in_the_directory_of_slice() {
    let cwd = scratch("no-flag-no-dir");
    let dir = cwd.join("target/card-year/slice-4487ca82fbc8fe73");
    copy_tree(stream(SHORT), &dir);
    let e = card_year(&cwd, &["run"]);
    assert_eq!((e.code, &e.out), (Some(0), &finished(SHORT).1.out), "{e:?}");
    assert_eq!(text(dir.join("digest.txt")), e.out);
    assert_eq!(std::fs::read_dir(cwd.join("target/card-year")).unwrap().count(), 1);
}

// ---- the stream in the directory ----

// @spec NC-GYM-CARD-PROOF-047, NC-GYM-CARD-PROOF-048, NC-GYM-CARD-PROOF-646
#[test]
fn a_rules_version_that_differs_from_the_manifest_is_another_stream() {
    let two = WorldParams { rules: version_2(), ..small_params(8) };
    let held = |params: &WorldParams| manifest(params.clone(), 9, Derivation::None, &[0; 1_280]);
    let asked = |params: &WorldParams| WorldChoice::Params { name: "slice".into(), params: params.clone() };
    for (in_flags, in_directory) in [(&two, &small_params(8)), (&small_params(8), &two)] {
        let e = run_cmd::check_choice(&asked(in_flags), &held(in_directory)).unwrap_err();
        assert_eq!((e.exit, e.code), (65, Some("CARD-E-STREAM-DIFFERS")));
        assert!(e.message.contains("rules version"), "{}", e.message);
        run_cmd::check_choice(&asked(in_flags), &held(in_flags)).unwrap();
        run_cmd::check_choice(&WorldChoice::Unspecified, &held(in_flags)).unwrap();
    }
    // One setting of version 2 makes another stream as well.
    let mut other = two.clone();
    let Rules::V2(payments) = &mut other.rules else { unreachable!() };
    payments.payment_stop_max = 2;
    let e = run_cmd::check_choice(&asked(&other), &held(&two)).unwrap_err();
    assert_eq!((e.exit, e.code), (65, Some("CARD-E-STREAM-DIFFERS")));
    // The flag alone names `slice` at that version, so it agrees with a directory that holds it.
    run_cmd::check_choice(&choice("run --rules-version 1").unwrap(), &held(&WorldParams::slice())).unwrap();
}

// @spec NC-GYM-CARD-PROOF-646, NC-GYM-CARD-PROOF-048
#[test]
fn run_with_a_rules_version_refuses_a_directory_that_holds_another_stream() {
    let nothing: Prepare = |_| ();
    refused_rows("refused-version", &[
        (SHORT, nothing, "run --dir {} --rules-version 1", 65, &["CARD-E-STREAM-DIFFERS"]),
        (SHORT, nothing, "run --dir {} --rules-version 1 --fresh", 65, &["CARD-E-STREAM-DIFFERS"]),
        (HOSTILE, nothing, "run --dir {} --rules-version 1", 65, &["CARD-E-STREAM-DIFFERS"]),
    ]);
}

// @spec NC-GYM-CARD-PROOF-646, NC-GYM-CARD-PROOF-048
#[test]
fn run_with_rules_version_2_refuses_a_directory_that_holds_a_stream_of_version_1() {
    let nothing: Prepare = |_| ();
    refused_rows("refused-version-2", &[
        (SHORT, nothing, "run --dir {} --rules-version 2", 65, &["CARD-E-STREAM-DIFFERS"]),
        (SHORT, nothing, "run --dir {} --rules-version 2 --fresh", 65, &["CARD-E-STREAM-DIFFERS"]),
    ]);
}

// ---- a rules version nobody knows ----

fn set_version(manifest: PathBuf, version: u32) {
    let known = text(&manifest);
    let changed = restated(&known, |t| t.replace("\nrules_version = 1\n", &format!("\nrules_version = {version}\n")));
    std::fs::write(manifest, changed).unwrap();
}

// @spec NC-GYM-CARD-PROOF-666
#[test]
fn every_command_refuses_a_run_directory_of_an_unknown_rules_version() {
    // The scratch of a `compare` that was killed counts as well: nothing is removed before the refusal.
    let unknown: Prepare = |d| {
        set_version(d.join("ingress.manifest"), 6);
        std::fs::create_dir_all(d.join("compare.tmp")).unwrap();
        std::fs::write(d.join("compare.tmp/left"), "left by a killed compare").unwrap();
    };
    let lines = [
        "run --dir {}",
        "run --dir {} --fresh",
        "run --dir {} --kill-seed 1 --kills 1",
        // Before the flags are compared with the manifest.
        "run --dir {} --fixture golden",
        "run --dir {} --rules-version 1",
        "compare {}",
        "report statements {}",
        "report decisions {}",
        "report summary {}",
        "check {}",
    ];
    for line in lines {
        refused_rows("unknown-version", &[(SHORT, unknown, line, 65, &["CARD-E-MANIFEST"])]);
    }
}

/// No run constants follow from any of the manifests; all have the lines of version 1. Those that say versions 4 and 5 state no
/// term of a hold, and the reader refuses them. The one that says version 6 passes the reader, which accepts any number there; of
/// the manifests it accepts, only those of an unknown version give no run constants (`engine-design.md` §5.1). Every command
/// that removes something of an earlier command refuses all three first: a run started over, a comparison with the scratch of a
/// killed one, and a kill run in the directory of the one before.
// @spec NC-GYM-CARD-PROOF-429, NC-GYM-CARD-ENGINE-RUN-037, NC-GYM-CARD-ENGINE-RUN-136
#[test]
fn a_command_removes_nothing_before_it_refuses_a_manifest_that_gives_no_run_constants() {
    let kill = "run --dir {} --kill-seed 1 --kills 1";
    let mut wrong = Vec::new();
    for (version, line) in [4, 5, 6].into_iter().flat_map(|v| ["run --fresh --dir {}", "compare {}", kill].map(|line| (v, line))) {
        let dir = copy(&finished(SHORT).0, "no-run-constants");
        std::fs::create_dir(dir.join("compare.tmp")).unwrap();
        std::fs::write(dir.join("compare.tmp/epochs.tsv"), "left by a killed compare").unwrap();
        if line == kill {
            assert_eq!(on_dir(&dir, kill).code, Some(0));
        }
        set_version(dir.join("ingress.manifest"), version);
        assert_eq!(Manifest::read(&dir.join("ingress.manifest")).is_ok(), version > 5, "what the reader says of version {version}");
        let before = tree_but_locks(&dir);
        let e = on_dir(&dir, line);
        assert_eq!((e.code, e.out.as_str()), (Some(65), ""), "{line}: {e:?}");
        assert!(e.last_error_line().contains("CARD-E-MANIFEST"), "{line}: {e:?}");
        let after = tree_but_locks(&dir);
        let changed: Vec<_> = before.iter().filter(|(p, bytes)| after.get(*p) != Some(*bytes)).map(|(p, _)| p).collect();
        if after != before {
            wrong.push(format!("version {version}: `{line}` refused with {:?} and had removed or changed {changed:?}", e.last_error_line()));
        }
    }
    assert!(wrong.is_empty(), "{}", wrong.join("\n"));
}

/// The manifest of a stream with the lines of version 2, relabelled.
fn relabelled_version_2(version: u32) -> String {
    let two = manifest(WorldParams { rules: version_2(), ..small_params(8) }, 9, Derivation::None, &[0; 1_280]);
    let known = String::from_utf8(two.to_bytes()).unwrap();
    restated(&known, |t| t.replace("\nrules_version = 2\n", &format!("\nrules_version = {version}\n")))
}

// The reader refuses such a manifest first, for its payment lines; the command still names the version.
// @spec NC-GYM-CARD-PROOF-666
#[test]
fn every_command_names_the_unknown_version_of_a_run_directory_whose_manifest_has_the_lines_of_version_2() {
    let rows: [(Prepare, &str); 3] = [
        (|d| std::fs::write(d.join("ingress.manifest"), relabelled_version_2(0)).unwrap(), "rules_version is 0,"),
        (|d| std::fs::write(d.join("ingress.manifest"), relabelled_version_2(6)).unwrap(), "rules_version is 6,"),
        (|d| std::fs::write(d.join("ingress.manifest"), relabelled_version_2(u32::MAX)).unwrap(), "rules_version is 4294967295,"),
    ];
    for (prepare, named) in rows {
        for line in ["run --dir {}", "run --dir {} --fresh", "compare {}", "report statements {}", "report decisions {}", "report summary {}", "check {}"] {
            refused_rows("unknown-version-of-2-dir", &[(SHORT, prepare, line, 65, &["CARD-E-MANIFEST", named])]);
        }
    }
}

// The version is judged before the image is looked at, so a missing or damaged image is not what the command names.
// @spec NC-GYM-CARD-PROOF-666
#[test]
fn report_and_check_refuse_a_manifest_file_of_an_unknown_rules_version_whatever_the_image_is() {
    let images: [(&str, Prepare); 3] = [
        ("its own", |_| ()),
        ("missing", |d| std::fs::remove_file(d.join("i.img")).unwrap()),
        ("no image", |d| std::fs::write(d.join("i.img"), "no image").unwrap()),
    ];
    for (image, prepare) in images {
        for version in [0, 6] {
            let dir = beside("unknown-version-file", |t| t, 25);
            set_version(dir.join("m"), version);
            prepare(&dir);
            let before = tree(&dir);
            for command in ["report statements", "report decisions", "report summary", "check"] {
                let e = card_year(&dir, &split(&format!("{command} i.img --manifest m")));
                assert_eq!((e.code, e.out.as_str()), (Some(65), ""), "{command}, version {version}, image {image}: {e:?}");
                assert!(e.last_error_line().contains("CARD-E-MANIFEST"), "{command}, version {version}, image {image}: {e:?}");
                assert_eq!(tree(&dir), before, "{command} changed a file");
            }
        }
    }
}

// The reader refuses such a file first, for its payment lines; the command still names the version.
// @spec NC-GYM-CARD-PROOF-666
#[test]
fn report_and_check_name_the_unknown_version_of_a_manifest_file_that_has_the_lines_of_version_2() {
    for version in [0, 6, u32::MAX] {
        let dir = beside("unknown-version-of-2", |t| t, 25);
        std::fs::write(dir.join("m"), relabelled_version_2(version)).unwrap();
        let before = tree(&dir);
        for command in ["report statements", "report decisions", "report summary", "check"] {
            let e = card_year(&dir, &split(&format!("{command} i.img --manifest m")));
            assert_eq!((e.code, e.out.as_str()), (Some(65), ""), "{command}, version {version}: {e:?}");
            for part in ["CARD-E-MANIFEST", &format!("rules_version is {version},")] {
                assert!(e.last_error_line().contains(part), "{command}, version {version}: {part} is missing: {e:?}");
            }
            assert_eq!(tree(&dir), before, "{command} changed a file");
        }
    }
}

// ---- statements ----

/// An image of `inputs::slots` with these fields added.
fn image_with(fields: &[(u32, usize, &[u8])]) -> Image {
    let mut all = slots(1);
    for (id, offset, bytes) in fields {
        if !all.iter().any(|(have, _)| have == id) {
            all.push((*id, [0; 64]));
        }
        put(&mut all.iter_mut().find(|(have, _)| have == id).unwrap().1, *offset, bytes);
    }
    Image::from_bytes(&image_bytes(25, PROFILE, AT, &all)).unwrap()
}

/// `report statements` of all three accounts under a rules version.
fn statements(image: &Image, rules_version: u32) -> String {
    let mut text = String::new();
    (0..3).for_each(|account| report_cmd::statements(image, &constants(rules_version), account, &mut text));
    text
}

/// Payments, minimum payment and flags on the three cut statements. Bit 1 is no mark, and bit 0 is one beside it.
fn paid_statements() -> Image {
    image_with(&[
        (9, 28, &21_199u32.to_le_bytes()),
        (9, 32, &21_223u32.to_le_bytes()),
        (9, 36, &6u16.to_le_bytes()),
        (9, 0, &(-7i64).to_le_bytes()),
        (9, 48, &5_000_000_000i64.to_le_bytes()),
        (9, 44, &4_000_000_000u32.to_le_bytes()),
        (10, 48, &900i64.to_le_bytes()),
        (10, 44, &2_500u32.to_le_bytes()),
        (10, 41, &[3]),
        (11, 41, &[2]),
    ])
}

/// The three lines of version 1 for [`paid_statements`], by the design's form. Day 21,184 is 2028-01-01, and an
/// unset day is 1970-01-01.
const STATEMENT_LINES: [&str; 3] = [
    "statement account 1 cycle 0 closed 2028-01-15 due 2028-02-09 previous -7 purchases 1234 in 6 postings, new balance 5678",
    "statement account 1 cycle 1 closed 2028-02-15 due 1970-01-01 previous 0 purchases 4321 in 0 postings, new balance 8765",
    "statement account 2 cycle 0 closed 2028-01-07 due 1970-01-01 previous 0 purchases 77 in 0 postings, new balance 88",
];

// @spec NC-GYM-CARD-PROOF-578
#[test]
fn a_statement_of_version_1_says_nothing_of_payments_whatever_their_bytes_hold() {
    assert_eq!(statements(&paid_statements(), 1), STATEMENT_LINES.map(|l| format!("{l}\n")).concat());
}

// @spec NC-GYM-CARD-PROOF-579, NC-GYM-CARD-PROOF-580
#[test]
fn a_statement_of_version_2_goes_on_with_its_payments_its_minimum_and_the_mark_of_bit_0() {
    let more = [", payments 5000000000, minimum due 4000000000", ", payments 900, minimum due 2500 PAST_DUE", ", payments 0, minimum due 0"];
    let want: String = STATEMENT_LINES.iter().zip(more).map(|(line, more)| format!("{line}{more}\n")).collect();
    assert_eq!(statements(&paid_statements(), 2), want);
}

// ---- the text of a run ----

// @spec NC-GYM-CARD-PROOF-581
#[test]
fn the_counts_of_version_1_have_no_payment_lines_whatever_their_bytes_hold() {
    let image = image_with(&[(4, 48, &[1; 9]), (9, 41, &[1; 15])]);
    let counts = StateCounts::of(&image, &constants(1));
    assert_eq!((counts.payments.clone(), counts.render().as_str()), (None, LINES));
}

// A statement is a slot that has been cut; what another slot holds counts nowhere. A ledger is past due at 1 only.
// @spec NC-GYM-CARD-PROOF-583, NC-GYM-CARD-PROOF-584
#[test]
fn the_payment_counts_of_version_2_are_sums_over_cut_statements_and_ledgers() {
    let window = 1u64 << 47;
    let image = image_with(&[
        // Bytes 38 and 39 are the payment number, which is no part of the sum that waits.
        (4, 32, &(window | 7 << 48).to_le_bytes()),
        (5, 32, &(window + 3).to_le_bytes()),
        (4, 48, &10i64.to_le_bytes()),
        (6, 48, &200i64.to_le_bytes()),
        (5, 56, &[1]),
        (6, 56, &[2]),
        (9, 48, &5_000_000_000i64.to_le_bytes()),
        (9, 44, &u32::MAX.to_le_bytes()),
        (10, 44, &u32::MAX.to_le_bytes()),
        (10, 41, &[3]),
        (11, 48, &4_000i64.to_le_bytes()),
        (11, 41, &[2]),
        // Not cut.
        (12, 41, &[1; 15]),
    ]);
    let counts = StateCounts::of(&image, &constants(2));
    let want = PaymentCounts { credited: 5_000_004_210, waiting: 2 * window + 3, due: 2 * u64::from(u32::MAX), missed: 2 };
    assert_eq!(counts.payments, Some(want));
    let lines = "payments   5000004210 credited, 281474976710659 waiting\nminimums   8589934590 due, 2 missed\nworld ";
    assert_eq!(counts.render(), LINES.replace("world ", lines));
}

// Everything is computed again from the files, by code of this test.
// @spec NC-GYM-CARD-PROOF-047, NC-GYM-CARD-PROOF-048, NC-GYM-CARD-PROOF-646
// @spec NC-GYM-CARD-PROOF-579, NC-GYM-CARD-PROOF-580, NC-GYM-CARD-PROOF-582, NC-GYM-CARD-PROOF-583
// @spec NC-GYM-CARD-PROOF-584, NC-GYM-CARD-PROOF-585
#[test]
fn a_finished_run_of_version_2_prints_what_its_files_say_and_the_digest_of_version_1() {
    let dir = scratch("version-2-run");
    let e = on_dir(&dir, "run --world payments --dir {}");
    assert_eq!(e.code, Some(0), "{e:?}");
    let labels: Vec<&str> = e.out.lines().map(|l| l.split(' ').next().unwrap()).collect();
    let want = "identity rules stream start responses states flags statements balances payments minimums world egress dlq export digest";
    assert_eq!(labels.join(" "), want);
    assert_eq!(e.line("rules"), "2");

    let export = read(dir.join("export.bin"));
    let slot = |i: usize| &export[4_096 + 64 * i..4_096 + 64 * (i + 1)];
    let number = |s: &[u8], at: usize, bytes: usize| (0..bytes).fold(0u64, |n, i| n | u64::from(s[at + i]) << (8 * i));
    let m = Manifest::read(&dir.join("ingress.manifest")).unwrap();
    let (accounts, cycles) = (m.params.accounts as usize, m.statements_per_account as usize);
    let ledgers: Vec<&[u8]> = (1 + accounts..1 + 2 * accounts).map(slot).collect();
    let cut: Vec<&[u8]> = (1 + 2 * accounts..1 + (2 + cycles) * accounts).map(slot).filter(|s| s[40] == 1).collect();
    let sum = |of: &[&[u8]], at, bytes| of.iter().map(|s| number(s, at, bytes)).fold(0, u64::wrapping_add);
    let marks = cut.iter().filter(|s| s[41] & 1 == 1).count();
    let (credited, due) = (sum(&cut, 48, 8).wrapping_add(sum(&ledgers, 48, 8)), sum(&cut, 44, 4));
    let missed = marks + ledgers.iter().filter(|s| s[56] == 1).count();
    assert!(credited > 0 && due > 0 && marks > 0, "the stream shows nothing: {credited} {due} {marks}");
    assert_eq!(e.line("payments"), format!("{credited} credited, {} waiting", sum(&ledgers, 32, 6)));
    assert_eq!(e.line("minimums"), format!("{due} due, {missed} missed"));

    let mut bytes = VERSION_LINE.to_vec();
    assert_eq!(bytes, b"nanocrick card-year digest 1\n");
    for file in ["egress.bin", "dlq.bin", "export.bin"] {
        let content = read(dir.join(file));
        bytes.extend((content.len() as u64).to_le_bytes());
        bytes.extend(content);
    }
    assert_eq!(e.line("digest"), hex(&sha256(&bytes)));

    let summary = on_dir(&dir, "report summary {}");
    let from = e.out.find("responses ").unwrap();
    assert_eq!((summary.code, summary.out.as_str()), (Some(0), &e.out[from..e.out.find("egress ").unwrap()]));
    let report = on_dir(&dir, "report statements {}").out;
    assert_eq!(report.lines().count(), cut.len());
    for (line, s) in report.lines().zip(&cut) {
        let mark = if s[41] & 1 == 1 { " PAST_DUE" } else { "" };
        assert!(line.ends_with(&format!(", payments {}, minimum due {}{mark}", number(s, 48, 8), number(s, 44, 4))), "{line}");
    }

    // The directory's own stream is run without a flag that names one, and refused for the other version.
    let start = |t: &str| t.lines().filter(|l| !l.starts_with("start ")).map(str::to_owned).collect::<Vec<_>>();
    let again = on_dir(&dir, "run --dir {}");
    assert_eq!((again.code, start(&again.out)), (Some(0), start(&e.out)), "{again:?}");
    let before = tree_but_locks(&dir);
    for line in ["run --dir {} --rules-version 1", "run --dir {} --world payments --rules-version 1"] {
        let refused = on_dir(&dir, line);
        assert_eq!((refused.code, refused.out.as_str()), (Some(65), ""), "{line}: {refused:?}");
        assert!(refused.last_error_line().contains("CARD-E-STREAM-DIFFERS"), "{line}: {refused:?}");
        assert_eq!(tree_but_locks(&dir), before, "{line}");
    }
}

// ---- lines that bind files of other lanes ----

// @spec NC-GYM-CARD-PROOF-407
#[test]
fn the_breaks_that_must_be_recorded_include_an_image_of_epoch_0_resumed() {
    assert!(evidence::ENGINE_BREAKS.iter().any(|(what, _)| *what == "an image of epoch 0 resumed"));
    let breaks = text(Path::new(env!("CARGO_MANIFEST_DIR")).join("BREAKS.md"));
    assert_eq!(evidence::missing_breaks(&breaks), Vec::<String>::new());
}

/// The Rust sources below a directory.
fn sources(dir: &Path, into: &mut Vec<String>) {
    for entry in std::fs::read_dir(dir).unwrap() {
        let path = entry.unwrap().path();
        if path.is_dir() {
            sources(&path, into);
        } else if path.extension().is_some_and(|e| e == "rs") {
            into.push(text(path));
        }
    }
}

// The filter `scale_release` with `--ignored` finds a test by its name and its mark, so every test of such a line
// must have both.
// @spec NC-GYM-CARD-PROOF-667
#[test]
fn every_line_of_the_world_leaf_at_scale_release_has_an_ignored_test_that_the_release_filter_finds() {
    let root = Path::new(env!("CARGO_MANIFEST_DIR"));
    let specs = text(root.join("../../docs/intent/gym/card-year/world/world-specs.md"));
    let assigned = specs.lines().filter(|l| l.contains("scale `release`"));
    let ids: Vec<&str> = assigned.map(|l| l.split("**").nth(1).unwrap()).collect();
    assert!(!ids.is_empty());
    let mut all = Vec::new();
    sources(&root.join("src"), &mut all);
    sources(&root.join("tests"), &mut all);
    for id in ids {
        let mut found = 0;
        for source in &all {
            let lines: Vec<&str> = source.lines().map(str::trim).collect();
            for (at, _) in lines.iter().enumerate().filter(|(_, l)| l.starts_with("// @spec ") && l.split([' ', ',']).any(|word| word == id)) {
                // From the annotation to the function it stands on; an empty line ends an item that is none. One on an implementation has no `#[test]`.
                let head: Vec<&str> = lines[at..].iter().copied().take_while(|l| !l.is_empty() && !l.contains("fn ")).collect();
                if head.contains(&"#[test]") {
                    let name = lines[at + head.len()];
                    assert!(name.contains("scale_release") && head.iter().any(|l| l.starts_with("#[ignore")), "{id}: {name}");
                    found += 1;
                }
            }
        }
        assert!(found > 0, "{id} has no test");
    }
}
