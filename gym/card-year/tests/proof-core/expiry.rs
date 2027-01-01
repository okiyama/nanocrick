// lane: proof-core
//! What rules version 4 adds to the commands (`proof-design.md` §2, §4): the version, the set `expiry`, and the term of a
//! hold with the share of purchases never cleared on the command line, and the state and the flag of an expired approval in
//! the output. The defaults are typed in from `approval-life-design.md` §3 and `world-design.md` §2.5 and §2.6; what the
//! commands print of the streams of `version-4` is worked out by hand from their records.
use crate::args::{refused_before_anything_exists, split};
use crate::fees::image_with;
use crate::pipeline::{read, refused_rows, text, Prepare, SHORT};
use crate::support::*;
use crate::version_4::{over_the_new_year, two_months, y1, Case};
use nc_gym_card::proof::args::{Command, WorldChoice};
use nc_gym_card::proof::digest::{StateCounts, VERSION_LINE};
use nc_gym_card::proof::image::Image;
use nc_gym_card::proof::{cli, report_cmd, run_cmd, rundir};
use nc_gym_card::wire::{RunConstants, RunParams};
use nc_gym_card::world::{Derivation, HoldParams, LateFeeParams, Manifest, MutationRequest, PaymentParams, Rules, WorldParams};

const HOLD_FLAGS: [&str; 2] = ["--hold-days 9", "--uncleared-permille 5"];
const SMALL: &str = "--accounts 3 --end-date 2028-01-02";

/// The set and the parameters that a command line names, or the exit code and the message of its refusal.
fn choice(line: &str) -> Result<(String, WorldParams), (i32, String)> {
    let world = match cli::parse(&split(line)) {
        Ok(Command::Generate(g)) => g.world,
        Ok(Command::Run(r)) => r.world,
        Ok(other) => panic!("`{line}` is {other:?}"),
        Err(e) => return Err((e.exit, e.message)),
    };
    match world {
        WorldChoice::Params { name, params } => Ok((name, params)),
        other => panic!("`{line}`: {other:?}"),
    }
}
fn params(line: &str) -> WorldParams {
    choice(line).unwrap_or_else(|e| panic!("`{line}`: {e:?}")).1
}
/// Version 4 with the default payment settings and fee amounts.
fn version_4(hold_days: u32, uncleared_permille: u32) -> Rules {
    let fees = LateFeeParams { late_fee_first: 3_000, late_fee_repeat: 4_100 };
    Rules::V4(PaymentParams::default(), fees, HoldParams { hold_days, uncleared_permille })
}

// ---- the flags ----

// @spec NC-GYM-CARD-PROOF-575, NC-GYM-CARD-PROOF-1191, NC-GYM-CARD-PROOF-1193, NC-GYM-CARD-RULES-LIFE-003, NC-GYM-CARD-RULES-WIRE-143
#[test]
fn generate_and_run_make_a_stream_of_version_4_that_states_its_defaults() {
    let parent = scratch("version-4-stream");
    // A directory that exists and holds no manifest is one without a stream.
    std::fs::create_dir(parent.join("d3")).unwrap();
    let defaults = ["\nlate_fee_first = 3000\nlate_fee_repeat = 4100\n", "\nhold_days = 7\nuncleared_permille = 10\n"];
    for (i, (line, stated)) in [
        (format!("generate --rules-version 4 {SMALL}"), defaults),
        (format!("run --rules-version 4 {SMALL}"), defaults),
        ("generate --world payments --rules-version 4".to_owned(), defaults),
        (format!("run {SMALL} --rules-version 4 --world slice"), defaults),
        // The set `fees` keeps its own amounts.
        ("generate --rules-version 4 --world fees".to_owned(), ["\nlate_fee_first = 2000\nlate_fee_repeat = 2900\n", defaults[1]]),
    ]
    .iter()
    .enumerate()
    {
        let e = card_year(&parent, &split(&format!("{line} --dir d{i}")));
        assert_eq!(e.code, Some(0), "{line}: {e:?}");
        let manifest = text(parent.join(format!("d{i}/ingress.manifest")));
        for wanted in ["\nrules_version = 4\n"].iter().chain(stated) {
            assert!(manifest.contains(wanted), "{line}: {wanted:?} is missing from:\n{manifest}");
        }
    }
    let lower = card_year(&parent, &split("generate --world expiry --rules-version 3 --dir lower"));
    assert_eq!(lower.code, Some(0), "{lower:?}");
    let manifest = Manifest::read(&parent.join("lower/ingress.manifest")).unwrap();
    assert_eq!((manifest.rules_version(), manifest.params.accounts), (3, 24));
}

/// The manifest that a command writes and the line `rules` of a run, at every version; a mutated stream has the version of
/// its base. A run of version 1 prints no such line.
// @spec NC-GYM-CARD-RULES-WIRE-013, NC-GYM-CARD-PROOF-575
#[test]
fn a_manifest_and_the_output_of_a_run_record_the_version_that_the_run_follows() {
    let parent = scratch("recorded-version");
    for version in 1..=5 {
        for line in [
            format!("generate --rules-version {version} {SMALL} --dir g{version}"),
            format!("mutate --from g{version} --dir m{version} --mutation drop_leg:1 --mutation-seed 0000000000000001"),
        ] {
            let e = card_year(&parent, &split(&line));
            assert_eq!(e.code, Some(0), "{line}: {e:?}");
        }
        let e = card_year(&parent, &split(&format!("run --rules-version {version} {SMALL} --dir r{version}")));
        assert_eq!(e.code, Some(0), "{version}: {e:?}");
        let rules: Vec<&str> = e.out.lines().filter(|l| l.starts_with("rules")).collect();
        let want = format!("rules      {version}");
        assert_eq!(rules, if version == 1 { vec![] } else { vec![want.as_str()] }, "{}", e.out);
        for dir in ["g", "m", "r"] {
            let manifest = text(parent.join(format!("{dir}{version}/ingress.manifest")));
            let lines: Vec<&str> = manifest.lines().filter(|l| l.starts_with("rules_version")).collect();
            assert_eq!(lines, [format!("rules_version = {version}")], "{dir}{version}");
        }
    }
}

// @spec NC-GYM-CARD-PROOF-575, NC-GYM-CARD-PROOF-576, NC-GYM-CARD-PROOF-1191, NC-GYM-CARD-PROOF-1193, NC-GYM-CARD-RULES-LIFE-003, NC-GYM-CARD-RULES-WIRE-143
#[test]
fn the_set_and_the_flags_give_version_4_and_its_settings_wherever_they_stand() {
    for command in ["generate", "run"] {
        assert_eq!(params(&format!("{command} --rules-version 4")), WorldParams { rules: version_4(7, 10), ..WorldParams::slice() });
        assert_eq!(choice(&format!("{command} --world expiry")), Ok(("expiry".to_owned(), WorldParams::expiry())));
        assert_eq!(params(&format!("{command} --world year --rules-version 4")).rules.holds(), Some(&HoldParams { hold_days: 7, uncleared_permille: 10 }));
        // The set `expiry` keeps its own settings, 3 and 200, but for the one that is given.
        for (line, hold_days, uncleared_permille) in [
            ("--world expiry --rules-version 4", 3, 200),
            ("--hold-days 9 --world expiry", 9, 200),
            ("--world expiry --uncleared-permille 0", 3, 0),
            ("--rules-version 4 --hold-days 3660", 3_660, 10),
            ("--uncleared-permille 1000 --hold-days 5 --rules-version 4", 5, 1_000),
            ("--uncleared-permille 5 --world fees --rules-version 4", 7, 5),
        ] {
            let got = params(&format!("{command} {line}")).rules.holds().cloned();
            assert_eq!(got, Some(HoldParams { hold_days, uncleared_permille }), "{command} {line}");
        }
        for (line, first, repeat) in [("--late-fee-first 5 --rules-version 4", 5, 4_100), ("--rules-version 4 --late-fee-repeat 6", 3_000, 6)] {
            let got = params(&format!("{command} {line}")).rules.late_fees().cloned();
            assert_eq!(got, Some(LateFeeParams { late_fee_first: first, late_fee_repeat: repeat }), "{command} {line}");
        }
    }
}

// @spec NC-GYM-CARD-PROOF-1192
#[test]
fn a_hold_flag_below_version_4_is_refused_as_such_before_anything_exists() {
    let mut lines = Vec::new();
    for flag in HOLD_FLAGS {
        for command in ["generate", "run"] {
            let below = ["", "--rules-version 1 ", "--rules-version 2 ", "--rules-version 3 ", "--world year ", "--world payments ", "--world fees ", "--world expiry --rules-version 3 "];
            for of_a_lower in below {
                for line in [format!("{command} {of_a_lower}{flag}"), format!("{command} {flag} {of_a_lower}")] {
                    let (exit, message) = choice(&line).unwrap_err();
                    let named = message.replace('_', "-").contains(flag[2..].split_once(' ').unwrap().0);
                    assert!(exit == 64 && named && message.contains("rules versions 4 and 5") && !message.contains("unexpected"), "{line}: {exit} {message}");
                    lines.push(format!("{} --dir d", line.trim_end()));
                }
            }
        }
    }
    let lines: Vec<&str> = lines.iter().map(String::as_str).step_by(3).collect();
    refused_before_anything_exists("hold-flag", &lines);
}

/// The directory holds a stream of version 4, but the flags name `slice` or another set below version 4.
// @spec NC-GYM-CARD-PROOF-1192
#[test]
fn a_hold_flag_below_version_4_is_refused_whatever_stream_the_directory_holds() {
    let dir = scratch("hold-flag-over-version-4").join("d");
    let made = on_dir(&dir, &format!("generate --rules-version 4 {SMALL} --hold-days 9 --dir {{}}"));
    assert_eq!(made.code, Some(0), "{made:?}");
    // The command that made the stream left its lock file; the refused ones shall not make one.
    let locks: Vec<_> = tree(&dir).into_keys().filter(|path| !tree_but_locks(&dir).contains_key(path)).collect();
    assert!(!locks.is_empty(), "no lock file to take away: {:?}", tree(&dir).keys());
    locks.iter().for_each(|lock| std::fs::remove_file(dir.join(lock)).unwrap());
    let before = tree(&dir);
    for line in ["run --hold-days 9", "run --rules-version 3 --hold-days 9", "generate --uncleared-permille 5", "run --world fees --hold-days 9", "run --fresh --hold-days 9"] {
        let e = on_dir(&dir, &format!("{line} --dir {{}}"));
        assert_eq!((e.code, e.out.as_str()), (Some(64), ""), "{line}: {e:?}");
        assert!(["hold_days", "uncleared_permille"].iter().any(|name| e.last_error_line().contains(name)), "{line}: {e:?}");
        assert_eq!(tree(&dir), before, "{line} changed a file or made a lock file");
    }
}

// @spec NC-GYM-CARD-PROOF-575, NC-GYM-CARD-PROOF-1191, NC-GYM-CARD-PROOF-1192
#[test]
fn the_usage_text_names_version_4_the_set_expiry_and_both_settings_of_a_hold() {
    let usage = cli::usage();
    let words: Vec<&str> = usage.split([' ', '\n', ',', ';']).collect();
    for word in ["slice|year|payments|fees|expiry|limits", "1|2|3|4|5", "--hold-days", "--uncleared-permille"] {
        assert!(words.contains(&word), "{word} is missing from:\n{usage}");
    }
    let text = usage.split_whitespace().collect::<Vec<_>>().join(" ");
    assert!(text.contains("the term of a hold and the share of purchases never cleared, which need version 4 or higher:"), "{usage}");
}

// ---- the default directory ----

// @spec NC-GYM-CARD-PROOF-004
#[test]
fn the_default_directory_name_of_version_4_hashes_its_settings_and_its_own_version_line() {
    let slice = WorldParams { rules: version_4(7, 10), ..WorldParams::slice() };
    // The first 16 digits that another SHA-256 gives for the parameter lines of `world-design.md` §6.1, those of versions 2, 3
    // and 4 included, `generator_version = 1` and `rules_version = 4`.
    assert_eq!(rundir::default_name("slice", &slice, None).unwrap(), "slice-316a355ccf642b46");
    let cwd = scratch("version-4-no-dir");
    for command in ["generate", "run"] {
        let line = format!("{command} --rules-version 4 {SMALL}");
        let e = card_year(&cwd, &split(&line));
        assert_eq!(e.code, Some(0), "{e:?}");
        let hashed = params(&line).lines() + "generator_version = 1\nrules_version = 4\n";
        let dir = cwd.join(format!("target/card-year/slice-{}", &hex(&sha256(hashed.as_bytes()))[..16]));
        assert!(dir.join("ingress.manifest").exists(), "{command}: {:?}", tree(&cwd).keys());
    }
    assert_eq!(std::fs::read_dir(cwd.join("target/card-year")).unwrap().count(), 1, "one stream, one directory");
}

/// The version line stands before the lines of the request, as at the versions below.
// @spec NC-GYM-CARD-PROOF-004, NC-GYM-CARD-PROOF-005
#[test]
fn the_default_directory_name_of_a_mutated_stream_of_version_4_hashes_the_version_before_the_mutations() {
    let slice = WorldParams { rules: version_4(7, 10), ..WorldParams::slice() };
    let request = MutationRequest { seed: 7, kinds: vec![("clearing_after_expiry".into(), 2)] };
    let hashed = slice.lines() + "generator_version = 1\nrules_version = 4\nmutation_seed = 0000000000000007\nmutation = clearing_after_expiry:2\n";
    let name = rundir::default_name("hostile", &slice, Some(&request)).unwrap();
    assert_eq!(name, format!("hostile-{}", &hex(&sha256(hashed.as_bytes()))[..16]));
}

// ---- the stream in the directory ----

// @spec NC-GYM-CARD-PROOF-646
#[test]
fn run_with_another_rules_version_than_that_of_the_directory_is_refused_at_version_4_too() {
    let nothing: Prepare = |_| ();
    refused_rows("refused-version-4", &[
        (SHORT, nothing, "run --dir {} --rules-version 4", 65, &["CARD-E-STREAM-DIFFERS"]),
        (SHORT, nothing, "run --dir {} --rules-version 4 --fresh", 65, &["CARD-E-STREAM-DIFFERS"]),
    ]);
    // Directories of versions 1 to 5 under each version. Where the two agree, the refusal is about the set `slice`.
    let parent = scratch("five-versions");
    for of in 1..=5 {
        let dir = parent.join(format!("d{of}"));
        let made = on_dir(&dir, &format!("run --rules-version {of} {SMALL} --dir {{}}"));
        assert_eq!(made.code, Some(0), "{made:?}");
        let before = tree_but_locks(&dir);
        for asked in 1..=5 {
            let e = on_dir(&dir, &format!("run --dir {{}} --rules-version {asked}"));
            assert_eq!((e.code, e.out.as_str()), (Some(65), ""), "{asked} over {of}: {e:?}");
            let why = if asked == of { "their parameters differ" } else { "their rules versions differ" };
            assert!(e.last_error_line().contains("CARD-E-STREAM-DIFFERS") && e.last_error_line().contains(why), "{asked} over {of}: {e:?}");
            assert_eq!(tree_but_locks(&dir), before, "{asked} over {of}");
        }
        let same = on_dir(&dir, &format!("run --rules-version {of} {SMALL} --dir {{}}"));
        assert_eq!(same.code, Some(0), "the stream that the directory holds, {of}: {same:?}");
    }
    // `slice` at version 4 is what the flag alone names, and with another setting it is another stream.
    let held = |rules| manifest(WorldParams { rules, ..WorldParams::slice() }, 9, Derivation::None, &[0; 1_280]);
    let asked = |line: &str| WorldChoice::Params { name: "slice".into(), params: params(line) };
    run_cmd::check_choice(&asked("run --rules-version 4"), &held(version_4(7, 10))).unwrap();
    for (line, rules) in [
        ("run --rules-version 4", version_4(8, 10)),
        ("run --rules-version 4", version_4(7, 11)),
        ("run --rules-version 4 --hold-days 8", version_4(7, 10)),
    ] {
        let e = run_cmd::check_choice(&asked(line), &held(rules)).unwrap_err();
        assert_eq!((e.exit, e.code), (65, Some("CARD-E-STREAM-DIFFERS")), "{line}");
    }
}

/// The stream that the command makes from the name of the set is the one that the generator makes from its parameters.
// @spec NC-GYM-CARD-PROOF-1191, NC-GYM-CARD-PROOF-576
#[test]
fn the_world_expiry_is_the_stream_of_the_set() {
    let parent = scratch("world-expiry");
    let e = card_year(&parent, &split("generate --world expiry --dir named"));
    assert_eq!(e.code, Some(0), "{e:?}");
    nc_gym_card::world::generate(&WorldParams::expiry(), &parent.join("made")).unwrap();
    for file in ["ingress.manifest", "ingress.bin"] {
        assert!(read(parent.join("named").join(file)) == read(parent.join("made").join(file)), "{file} differs");
    }
}

// ---- the text of a run and of the reports, over images made by hand ----

/// The constants of `inputs::world()` at a version, with a term where the version has one.
fn constants(rules_version: u32, late_fee_first: u32, late_fee_repeat: u32) -> RunConstants {
    let hold_days = if rules_version >= 4 { 7 } else { 0 };
    RunConstants::new(&RunParams { accounts: 3, start_day: 21_184, days: 40, approvals: 4, issuers: 2, rules_version, late_fee_first, late_fee_repeat, hold_days, run_tag: 1 }).unwrap()
}
fn statements(image: &Image, constants: &RunConstants) -> String {
    let mut text = String::new();
    (0..3).for_each(|account| report_cmd::statements(image, constants, account, &mut text));
    text
}
fn label<'a>(text: &'a str, label: &str) -> &'a str {
    text.lines().find(|l| l.starts_with(label)).unwrap_or_else(|| panic!("no line {label}: {text}"))
}

/// The image has a request in each state that version 3 knows, `CLEARED` three times, and each flag of version 3 once.
// @spec NC-GYM-CARD-PROOF-1194
#[test]
fn the_counts_of_version_4_end_with_the_expired_and_with_those_cleared_after_the_end() {
    for version in [4, 5] {
        let of = |image: &Image| StateCounts::of(image, &constants(version, 3_000, 4_100)).render();
        let none = of(&image_with(&[]));
        assert_eq!(label(&none, "states"), "states     PENDING:1 OPEN:1 CLEARED:3 DECLINED:1 EXPIRED:0");
        assert_eq!(label(&none, "flags"), "flags      NO_APPROVAL:1 OVER_CLEARED:1 AFTER_END:0");
        // Slots 17 and 19 were `CLEARED` and `OPEN`, slot 24 `CLEARED` with `OVER_CLEARED`.
        let some = of(&image_with(&[(17, 48, &[4, 1, 0]), (19, 48, &[4, 1, 4]), (24, 48, &[4, 1, 6])]));
        assert_eq!(label(&some, "states"), "states     PENDING:1 OPEN:0 CLEARED:1 DECLINED:1 EXPIRED:3");
        assert_eq!(label(&some, "flags"), "flags      NO_APPROVAL:1 OVER_CLEARED:1 AFTER_END:2");
    }
}

/// Two ledgers hold owed numbers above their sums; the third holds the largest sum there is.
// @spec NC-GYM-CARD-PROOF-583, NC-GYM-CARD-PROOF-584, NC-GYM-CARD-PROOF-1055
#[test]
fn the_payment_and_fee_counts_of_version_4_are_sums_without_the_owed_numbers() {
    let most = (1u64 << 43) - 1;
    let owed = |bits: u64, window: u64| (bits << 43 | window).to_le_bytes();
    let image = image_with(&[
        (4, 32, &owed(31, 5)[..6]),
        (5, 32, &owed(16, 0)[..6]),
        (6, 32, &owed(0, most)[..6]),
        (4, 48, &10i64.to_le_bytes()),
        (9, 48, &5_000_000_000i64.to_le_bytes()),
        (4, 58, &[0xFF, 0xFF]),
        (6, 58, &3u16.to_le_bytes()),
        (9, 42, &[0xFF, 0xFF]),
        (10, 42, &1_000u16.to_le_bytes()),
        (9, 44, &2_500u32.to_le_bytes()),
        (10, 41, &[1]),
        (5, 56, &[1]),
    ]);
    for version in [4, 5] {
        let text = StateCounts::of(&image, &constants(version, 0, 0)).render();
        // 2^43 - 1 + 5 waits. Charged are 65,535 + 1,000 on statements and 65,535 + 3 on ledgers.
        assert_eq!(label(&text, "payments"), "payments   5000000010 credited, 8796093022212 waiting");
        assert_eq!(label(&text, "minimums"), "minimums   2500 due, 2 missed");
        assert_eq!(label(&text, "fees"), "fees       132073 charged, 65538 not on a statement");
    }
}

/// The bytes of a statement and the fee amounts decide the line; the term of a hold and the approvals do not.
// @spec NC-GYM-CARD-PROOF-1196, NC-GYM-CARD-PROOF-1242, NC-GYM-CARD-PROOF-579, NC-GYM-CARD-PROOF-580, NC-GYM-CARD-PROOF-1052, NC-GYM-CARD-PROOF-1053
// @spec NC-GYM-CARD-PROOF-1170, NC-GYM-CARD-RULES-STMT-063, NC-GYM-CARD-RULES-STMT-064, NC-GYM-CARD-RULES-STMT-103
#[test]
fn a_statement_of_version_4_has_the_line_of_version_3() {
    let image = image_with(&[
        (9, 42, &[0xFF, 0xFF]),
        (9, 48, &900i64.to_le_bytes()),
        (10, 42, &[0xFF, 0xFF]),
        (10, 41, &[3]),
        (10, 44, &2_500u32.to_le_bytes()),
        (11, 41, &[2]),
        (19, 48, &[4, 1, 4]),
    ]);
    for (first, repeat, most) in [(3_000, 4_100, 4_100), (4_100, 3_000, 4_100), (0, 65_535, 65_535), (0, 0, 0)] {
        let text = statements(&image, &constants(4, first, repeat));
        for version in [3, 5] {
            assert_eq!(text, statements(&image, &constants(version, first, repeat)), "version {version}: {first}, {repeat}");
        }
        let ends = [
            format!(", payments 900, minimum due 0, late fee 65535, fees this year 65535, late fee up to {most}"),
            format!(", payments 0, minimum due 2500, late fee 65535, fees this year 131070, late fee up to {most} PAST_DUE"),
            format!(", payments 0, minimum due 0, late fee 0, fees this year 0, late fee up to {most}"),
        ];
        assert_eq!(text.lines().count(), 3);
        for (line, end) in text.lines().zip(ends) {
            assert_eq!(&line[line.find(", payments ").unwrap_or(line.len())..], end, "{first}, {repeat}");
        }
    }
}

// ---- over whole runs ----

/// A finished run of a stream written by hand, and how it ended.
fn finished_case(name: &str, case: &Case) -> (std::path::PathBuf, Ended) {
    let dir = scratch(name).join("run");
    case.write(&dir);
    let e = on_dir(&dir, "run --dir {}");
    assert_eq!(e.code, Some(0), "{name}: {e:?}");
    (dir, e)
}
fn printed(dir: &std::path::Path, line: &str) -> String {
    let e = on_dir(dir, line);
    assert_eq!(e.code, Some(0), "{line}: {e:?}");
    e.out
}

/// The working, in cents. Account 0: S0 closes on 5 January at 400,000, minimum 4,000, due 28 January. 1,500 is paid, so the step of
/// 29 January charges the first fee, 3,000. The holds of 7 and 10 January end on 15 and 18 January; the clearing of 60,000 on
/// 20 January is a purchase all the same. S1: 400,000 + 60,000 + 3,000 - 1,500 - 100,000 = 361,500, minimum 3,615 + 3,000.
/// 5,000 is paid by 28 February, so the step of 29 February charges 4,100, which no statement shows. The balance is
/// 361,500 - 5,000 + 4,100 = 360,600, and the hold of 26 February is open. Account 1: S0 is empty; S1 is 5,000, minimum 2,500, and
/// nothing is paid, so the first fee, 3,000, is capped at 2,500 and the balance is 7,500. Its request for 1,000,000 finds
/// 5,000 of the limit in use.
// @spec NC-GYM-CARD-PROOF-582, NC-GYM-CARD-PROOF-583, NC-GYM-CARD-PROOF-584, NC-GYM-CARD-PROOF-1055, NC-GYM-CARD-PROOF-1194
// @spec NC-GYM-CARD-PROOF-579, NC-GYM-CARD-PROOF-580, NC-GYM-CARD-PROOF-1052, NC-GYM-CARD-PROOF-1053, NC-GYM-CARD-PROOF-1170
// @spec NC-GYM-CARD-RULES-STMT-063, NC-GYM-CARD-RULES-STMT-064, NC-GYM-CARD-RULES-STMT-103
#[test]
fn a_run_of_version_4_prints_the_figures_worked_out_by_hand() {
    for (version, limited) in [(4, ""), (5, " DECLINED_LIMIT:0")] {
        let (dir, e) = finished_case(&format!("worked-{version}"), &two_months().at_version(version));
        let lines: Vec<&str> = e.out.lines().collect();
        assert!(lines[0].starts_with("identity ") && lines[1] == format!("rules      {version}"), "{}", e.out);
        let counts = format!("\
responses  NONE:0 APPROVED:5 DECLINED_FUNDS:1 DECLINED_NOT_OPEN:0 DECLINED_NO_ROUTE:0{limited} UNLOGGED:0
states     PENDING:0 OPEN:1 CLEARED:2 DECLINED:1 EXPIRED:2
flags      NO_APPROVAL:0 OVER_CLEARED:1 AFTER_END:1
statements 4 cut
balances   368100 posted, 20000 held
payments   106500 credited, 0 waiting
minimums   13115 due, 3 missed
fees       9600 charged, 6600 not on a statement
world      recon_breaks:0 ticks_ignored:0
");
        let from = e.out.find("responses ").unwrap();
        assert_eq!(&e.out[from..e.out.find("egress ").unwrap()], counts);
        assert_eq!(printed(&dir, "report summary {}"), counts);
        let statements = "\
statement account 0 cycle 0 closed 2028-01-05 due 2028-01-28 previous 0 purchases 400000 in 1 postings, new balance 400000, payments 0, minimum due 4000, late fee 0, fees this year 0, late fee up to 4100
statement account 0 cycle 1 closed 2028-02-05 due 2028-02-28 previous 400000 purchases 60000 in 1 postings, new balance 361500, payments 101500, minimum due 6615, late fee 3000, fees this year 3000, late fee up to 4100 PAST_DUE
statement account 1 cycle 0 closed 2028-01-05 due 2028-01-28 previous 0 purchases 0 in 0 postings, new balance 0, payments 0, minimum due 0, late fee 0, fees this year 0, late fee up to 4100
statement account 1 cycle 1 closed 2028-02-05 due 2028-02-28 previous 0 purchases 5000 in 1 postings, new balance 5000, payments 0, minimum due 2500, late fee 0, fees this year 0, late fee up to 4100
";
        assert_eq!(printed(&dir, "report statements {}"), statements);
        let decisions = "\
request account 0 number 0 APPROVED CLEARED requested 400000 held 0 posted 400000
request account 0 number 1 APPROVED EXPIRED requested 30000 held 0 posted 0
request account 0 number 2 APPROVED EXPIRED requested 50000 held 0 posted 60000 OVER_CLEARED AFTER_END
request account 0 number 3 APPROVED OPEN requested 20000 held 20000 posted 0
request account 1 number 0 APPROVED CLEARED requested 5000 held 0 posted 5000
request account 1 number 1 DECLINED_FUNDS DECLINED requested 1000000 held 0 posted 0
";
        assert_eq!(printed(&dir, "report decisions {}"), decisions);
    }
}

/// Y1 of `mid-year-rule-examples.md`, in cents. S0 closes on 10 January at 600,000, minimum 6,000, due 5 February. Only 1,000
/// is paid by then, so the step of 6 February charges 3,000. That payment and the 2,000 of 8 February stand on S1, 10 February:
/// 600,000 + 50,000 + 3,000 - 3,000 = 650,000, minimum 6,500 + 3,000, due 5 March, after the range. The limit of 2 counts the
/// requests 3 and 4, refuses 5 and, in the next cycle, lets 6 pass. Holds of fourteen days end by 27 February for all but
/// request 2, which is cleared on the 10th.
// @spec NC-GYM-CARD-PROOF-582, NC-GYM-CARD-PROOF-583, NC-GYM-CARD-PROOF-584, NC-GYM-CARD-PROOF-1055, NC-GYM-CARD-PROOF-1242
// @spec NC-GYM-CARD-PROOF-579, NC-GYM-CARD-PROOF-580, NC-GYM-CARD-PROOF-1052, NC-GYM-CARD-PROOF-1053, NC-GYM-CARD-PROOF-1170
#[test]
fn a_run_of_version_5_with_a_request_limit_prints_the_figures_worked_out_by_hand() {
    let (dir, e) = finished_case("worked-limit", &y1());
    assert_eq!(e.line("rules"), "5");
    let counts = "\
responses  NONE:0 APPROVED:6 DECLINED_FUNDS:0 DECLINED_NOT_OPEN:0 DECLINED_NO_ROUTE:0 DECLINED_LIMIT:1 UNLOGGED:0
states     PENDING:0 OPEN:0 CLEARED:2 DECLINED:1 EXPIRED:4
flags      NO_APPROVAL:0 OVER_CLEARED:0 AFTER_END:0
statements 2 cut
balances   650000 posted, 0 held
payments   3000 credited, 0 waiting
minimums   15500 due, 1 missed
fees       3000 charged, 0 not on a statement
world      recon_breaks:0 ticks_ignored:0
";
    assert_eq!(printed(&dir, "report summary {}"), counts);
    assert!(e.out.contains(counts), "{}", e.out);
    let statements = "\
statement account 0 cycle 0 closed 2028-01-10 due 2028-02-05 previous 0 purchases 600000 in 1 postings, new balance 600000, payments 0, minimum due 6000, late fee 0, fees this year 0, late fee up to 4100
statement account 0 cycle 1 closed 2028-02-10 due 2028-03-05 previous 600000 purchases 50000 in 1 postings, new balance 650000, payments 3000, minimum due 9500, late fee 3000, fees this year 3000, late fee up to 4100 PAST_DUE
";
    assert_eq!(printed(&dir, "report statements {} --account 0"), statements);
    let decisions = "\
request account 0 number 0 APPROVED CLEARED requested 600000 held 0 posted 600000
request account 0 number 1 APPROVED EXPIRED requested 40000 held 0 posted 0
request account 0 number 2 APPROVED CLEARED requested 50000 held 0 posted 50000
request account 0 number 3 APPROVED EXPIRED requested 1000 held 0 posted 0
request account 0 number 4 APPROVED EXPIRED requested 1000 held 0 posted 0
request account 0 number 5 DECLINED_LIMIT DECLINED requested 1000 held 0 posted 0
request account 0 number 6 APPROVED EXPIRED requested 1000 held 0 posted 0
";
    assert_eq!(printed(&dir, "report decisions {}"), decisions);
}

/// Account 0 owes 600,000 and never pays. The fees of the steps of 24 November, 24 December and 24 January are 3,000, 4,100
/// and 4,100; the minimum is 1% of the balance and the fee of the statement. S3 closes in 2029, so its total starts again.
// @spec NC-GYM-CARD-PROOF-1053, NC-GYM-CARD-RULES-STMT-064, NC-GYM-CARD-PROOF-1052, NC-GYM-CARD-RULES-STMT-063, NC-GYM-CARD-PROOF-1170
#[test]
fn the_fees_of_a_year_start_again_at_version_4_with_the_first_statement_that_closes_in_the_next() {
    for version in [4, 5] {
        let (dir, e) = finished_case(&format!("new-year-{version}"), &over_the_new_year().at_version(version));
        assert_eq!(e.line("states"), "PENDING:0 OPEN:0 CLEARED:1 DECLINED:0 EXPIRED:1");
        assert_eq!(e.line("fees"), "11200 charged, 0 not on a statement");
        let want = "\
statement account 0 cycle 0 closed 2028-10-28 due 2028-11-23 previous 0 purchases 600000 in 1 postings, new balance 600000, payments 0, minimum due 6000, late fee 0, fees this year 0, late fee up to 4100
statement account 0 cycle 1 closed 2028-11-28 due 2028-12-23 previous 600000 purchases 0 in 0 postings, new balance 603000, payments 0, minimum due 9030, late fee 3000, fees this year 3000, late fee up to 4100 PAST_DUE
statement account 0 cycle 2 closed 2028-12-28 due 2029-01-23 previous 603000 purchases 0 in 0 postings, new balance 607100, payments 0, minimum due 10171, late fee 4100, fees this year 7100, late fee up to 4100 PAST_DUE
statement account 0 cycle 3 closed 2029-01-28 due 2029-02-23 previous 607100 purchases 0 in 0 postings, new balance 611200, payments 0, minimum due 10212, late fee 4100, fees this year 4100, late fee up to 4100 PAST_DUE
";
        assert_eq!(printed(&dir, "report statements {} --account 0"), want);
    }
}

/// Under version 3 the hold of 20 December is never given back.
// @spec NC-GYM-CARD-PROOF-1195
#[test]
fn below_version_4_no_line_names_the_expiry_or_a_clearing_after_the_end() {
    for version in 1..=3 {
        let text = StateCounts::of(&image_with(&[]), &constants(version, 3_000, 4_100)).render();
        assert_eq!(label(&text, "states"), "states     PENDING:1 OPEN:1 CLEARED:3 DECLINED:1", "version {version}");
        assert_eq!(label(&text, "flags"), "flags      NO_APPROVAL:1 OVER_CLEARED:1", "version {version}");
    }
    let (kept, run) = finished_case("new-year-3", &over_the_new_year().at_version(3));
    assert_eq!(run.line("states"), "PENDING:0 OPEN:1 CLEARED:1 DECLINED:0");
    let mut runs = vec![(3, kept, run.out)];
    for version in 1..=3 {
        let dir = scratch(&format!("no-expiry-at-{version}")).join("run");
        let e = on_dir(&dir, &format!("run --rules-version {version} {SMALL} --check-invariants --dir {{}}"));
        assert_eq!(e.code, Some(0), "{version}: {e:?}");
        runs.push((version, dir, e.out));
    }
    for (version, dir, run) in runs {
        let commands = ["report statements {}", "report decisions {}", "report summary {}", "check {}", "compare {}"];
        for (line, out) in [("run", run)].into_iter().chain(commands.map(|line| (line, printed(&dir, line)))) {
            assert!(!out.contains("EXPIRED") && !out.contains("AFTER_END"), "`{line}` at version {version}: {out}");
        }
    }
}

/// Everything is computed again from the files of a run of the set `expiry`, by code of this test.
// @spec NC-GYM-CARD-PROOF-585, NC-GYM-CARD-PROOF-582, NC-GYM-CARD-PROOF-583, NC-GYM-CARD-PROOF-584, NC-GYM-CARD-PROOF-1055, NC-GYM-CARD-PROOF-1194
#[test]
fn a_finished_run_of_version_4_prints_what_its_files_say_and_the_digest_of_version_1() {
    for version in [4, 5] {
        let dir = scratch(&format!("version-{version}-run")).join("run");
        let e = on_dir(&dir, &format!("run --world expiry --rules-version {version} --dir {{}}"));
        assert_eq!(e.code, Some(0), "{e:?}");
        let labels: Vec<&str> = e.out.lines().map(|l| l.split(' ').next().unwrap()).collect();
        let want = "identity rules stream start responses states flags statements balances payments minimums fees world egress dlq export digest";
        assert_eq!(labels.join(" "), want);
        assert_eq!(e.line("rules"), version.to_string());

        let export = read(dir.join("export.bin"));
        let slot = |i: usize| &export[4_096 + 64 * i..4_096 + 64 * (i + 1)];
        let number = |s: &[u8], at: usize, bytes: usize| (0..bytes).fold(0u64, |n, i| n | u64::from(s[at + i]) << (8 * i));
        let m = Manifest::read(&dir.join("ingress.manifest")).unwrap();
        let (accounts, cycles) = (m.params.accounts as usize, m.statements_per_account as usize);
        let approvals = 1 + (2 + cycles) * accounts;
        let ledgers: Vec<&[u8]> = (1 + accounts..1 + 2 * accounts).map(slot).collect();
        let cut: Vec<&[u8]> = (1 + 2 * accounts..approvals).map(slot).filter(|s| s[40] == 1).collect();
        let asked: Vec<&[u8]> = (approvals..m.slot_count as usize).map(slot).filter(|s| s.iter().any(|&b| b != 0)).collect();
        let sum = |of: &[&[u8]], at, bytes| of.iter().map(|s| number(s, at, bytes)).fold(0, u64::wrapping_add);
        let of_state = |code: u8| asked.iter().filter(|s| s[48] == code).count();
        let flagged = |bit: u8| asked.iter().filter(|s| s[50] & bit != 0).count();
        let states = format!("PENDING:{} OPEN:{} CLEARED:{} DECLINED:{} EXPIRED:{}", of_state(0), of_state(1), of_state(2), of_state(3), of_state(4));
        assert!(of_state(4) > 0, "no hold ended: {states}");
        assert_eq!(e.line("states"), states);
        assert_eq!(e.line("flags"), format!("NO_APPROVAL:{} OVER_CLEARED:{} AFTER_END:{}", flagged(1), flagged(2), flagged(4)));
        let missed = cut.iter().filter(|s| s[41] & 1 == 1).count() + ledgers.iter().filter(|s| s[56] == 1).count();
        let waiting: u64 = ledgers.iter().map(|s| number(s, 32, 6) & ((1 << 43) - 1)).sum();
        let (billed, open) = (sum(&cut, 42, 2), sum(&ledgers, 58, 2));
        assert!(missed > 0 && billed > 0, "the stream shows nothing: {missed} {billed}");
        assert_eq!(e.line("payments"), format!("{} credited, {waiting} waiting", sum(&cut, 48, 8).wrapping_add(sum(&ledgers, 48, 8))));
        assert_eq!(e.line("minimums"), format!("{} due, {missed} missed", sum(&cut, 44, 4)));
        assert_eq!(e.line("fees"), format!("{} charged, {open} not on a statement", billed + open));

        let mut bytes = VERSION_LINE.to_vec();
        assert_eq!(bytes, b"nanocrick card-year digest 1\n");
        for file in ["egress.bin", "dlq.bin", "export.bin"] {
            let content = read(dir.join(file));
            bytes.extend((content.len() as u64).to_le_bytes());
            bytes.extend(content);
        }
        assert_eq!(e.line("digest"), hex(&sha256(&bytes)));
    }
}
