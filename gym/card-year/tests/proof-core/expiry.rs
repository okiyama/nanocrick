// lane: proof-core
//! What rules version 4 adds to the command line (`proof-design.md` §2): the version, the set `expiry`, and the term of a
//! hold with the share of purchases never cleared. The defaults are typed in from `approval-life-design.md` §3 and
//! `world-design.md` §2.5 and §2.6.
use crate::args::{refused_before_anything_exists, split};
use crate::pipeline::{read, refused_rows, text, Prepare, SHORT};
use crate::support::*;
use nc_gym_card::proof::args::{Command, WorldChoice};
use nc_gym_card::proof::{cli, run_cmd, rundir};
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
    for version in 1..=4 {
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
                    assert!(exit == 64 && named && message.contains("rules version 4") && !message.contains("unexpected"), "{line}: {exit} {message}");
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
    for word in ["slice|year|payments|fees|expiry", "1|2|3|4", "--hold-days", "--uncleared-permille"] {
        assert!(words.contains(&word), "{word} is missing from:\n{usage}");
    }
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
    // Directories of versions 1 to 4 under each version. Where the two agree, the refusal is about the set `slice`.
    let parent = scratch("four-versions");
    for of in 1..=4 {
        let dir = parent.join(format!("d{of}"));
        let made = on_dir(&dir, &format!("run --rules-version {of} {SMALL} --dir {{}}"));
        assert_eq!(made.code, Some(0), "{made:?}");
        let before = tree_but_locks(&dir);
        for asked in 1..=4 {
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
