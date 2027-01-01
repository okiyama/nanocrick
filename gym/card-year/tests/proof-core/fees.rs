// lane: proof-core
//! What rules version 3 adds to the commands (`proof-design.md` §2, §4): the version and the fee amounts on the command
//! line, the late fee on a statement, and the lines of a run. The streams of the statements are the worked examples of
//! `rules-design.md` §10.3, whose lines and totals are typed in from the page.
use crate::args::{refused_before_anything_exists, split};
use crate::inputs::{beside, slots, AT, LINES};
use crate::pipeline::{copy, finished, read, refused_rows, text, Prepare, SHORT};
use crate::support::*;
use crate::version_3::{bought, fee_case, fee_cases, overtaken_case, Case, F, OCT_1};
use nc_gym_card::proof::args::{Command, WorldChoice};
use nc_gym_card::proof::digest::{StateCounts, VERSION_LINE};
use nc_gym_card::proof::image::Image;
use nc_gym_card::proof::{cli, report_cmd, run_cmd, rundir};
use nc_gym_card::wire::{RunConstants, RunParams};
use nc_gym_card::world::{Derivation, HoldParams, LateFeeParams, Manifest, MutationRequest, PaymentParams, Rules, WorldParams};
use std::path::PathBuf;
use std::sync::OnceLock;

const FEE_FLAGS: [&str; 2] = ["--late-fee-first 5", "--late-fee-repeat 5"];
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
fn version_3(late_fee_first: u32, late_fee_repeat: u32) -> Rules {
    Rules::V3(PaymentParams::default(), LateFeeParams { late_fee_first, late_fee_repeat })
}

// ---- the flags ----

// @spec NC-GYM-CARD-PROOF-575, NC-GYM-CARD-PROOF-1051, NC-GYM-CARD-RULES-WIRE-013, NC-GYM-CARD-RULES-WIRE-143
#[test]
fn generate_and_run_make_a_stream_of_version_3_with_the_default_amounts() {
    let parent = scratch("version-3-stream");
    // A directory that exists and holds no manifest is one without a stream.
    std::fs::create_dir(parent.join("d3")).unwrap();
    for (i, line) in [
        format!("generate --rules-version 3 {SMALL}"),
        format!("run --rules-version 3 {SMALL}"),
        "generate --world payments --rules-version 3".to_owned(),
        format!("run {SMALL} --rules-version 3 --world slice"),
    ]
    .iter()
    .enumerate()
    {
        let e = card_year(&parent, &split(&format!("{line} --dir d{i}")));
        assert_eq!(e.code, Some(0), "{line}: {e:?}");
        let manifest = text(parent.join(format!("d{i}/ingress.manifest")));
        for wanted in ["\nrules_version = 3\n", "\nlate_fee_first = 3000\nlate_fee_repeat = 4100\n"] {
            assert!(manifest.contains(wanted), "{line}:\n{manifest}");
        }
    }
    let lower = card_year(&parent, &split("generate --world fees --rules-version 2 --dir lower"));
    assert_eq!(lower.code, Some(0), "{lower:?}");
    let manifest = Manifest::read(&parent.join("lower/ingress.manifest")).unwrap();
    assert_eq!((manifest.rules_version(), manifest.params.accounts), (2, 48));
}

// @spec NC-GYM-CARD-PROOF-575, NC-GYM-CARD-PROOF-576, NC-GYM-CARD-PROOF-1051, NC-GYM-CARD-RULES-WIRE-143
#[test]
fn the_set_and_the_flags_give_the_version_and_the_amounts_wherever_they_stand() {
    for command in ["generate", "run"] {
        assert_eq!(params(&format!("{command} --rules-version 3")), WorldParams { rules: version_3(3_000, 4_100), ..WorldParams::slice() });
        assert_eq!(choice(&format!("{command} --world fees")), Ok(("fees".to_owned(), WorldParams::fees())));
        // The set `fees` keeps its own amounts, 2,000 and 2,900, but for the one that is given.
        for (line, first, repeat) in [
            ("--world fees --rules-version 3", 2_000, 2_900),
            ("--late-fee-first 5 --world fees", 5, 2_900),
            ("--world fees --late-fee-repeat 0", 2_000, 0),
            ("--rules-version 3 --late-fee-first 65535", 65_535, 4_100),
            ("--late-fee-repeat 7 --late-fee-first 6 --rules-version 3", 6, 7),
            ("--late-fee-repeat 7 --world payments --rules-version 3", 3_000, 7),
        ] {
            let got = params(&format!("{command} {line}")).rules.late_fees().cloned();
            assert_eq!(got, Some(LateFeeParams { late_fee_first: first, late_fee_repeat: repeat }), "{command} {line}");
        }
    }
}

// @spec NC-GYM-CARD-PROOF-577
#[test]
fn the_refusal_of_a_rules_version_names_the_five_that_exist() {
    for command in ["generate", "run"] {
        for value in ["0", "6", "04", "4.0", "44"] {
            let (exit, message) = choice(&format!("{command} --rules-version {value}")).unwrap_err();
            assert!(exit == 64 && message.contains("--rules-version") && message.contains("none of 1, 2, 3, 4 and 5"), "{command} {value}: {exit} {message}");
        }
    }
}

// @spec NC-GYM-CARD-PROOF-1050
#[test]
fn a_fee_flag_at_version_1_or_2_is_refused_as_such_before_anything_exists() {
    let mut lines = Vec::new();
    for flag in FEE_FLAGS {
        for command in ["generate", "run"] {
            for of_1_or_2 in ["", "--rules-version 1 ", "--rules-version 2 ", "--world year ", "--world payments ", "--world fees --rules-version 2 "] {
                for line in [format!("{command} {of_1_or_2}{flag}"), format!("{command} {flag} {of_1_or_2}")] {
                    let (exit, message) = choice(&line).unwrap_err();
                    let named = message.replace('_', "-").contains(flag[2..].split_once(' ').unwrap().0);
                    assert!(exit == 64 && named && message.contains("versions 3, 4 and 5") && !message.contains("unexpected"), "{line}: {exit} {message}");
                    lines.push(format!("{} --dir d", line.trim_end()));
                }
            }
        }
    }
    let lines: Vec<&str> = lines.iter().map(String::as_str).step_by(3).collect();
    refused_before_anything_exists("fee-flag", &lines);
}

/// The directory holds a stream of version 3, but the flags name `slice` or another set below version 3.
// @spec NC-GYM-CARD-PROOF-1050
#[test]
fn a_fee_flag_below_version_3_is_refused_whatever_stream_the_directory_holds() {
    let dir = scratch("fee-flag-over-version-3").join("d");
    let made = on_dir(&dir, &format!("generate --rules-version 3 {SMALL} --late-fee-first 5 --dir {{}}"));
    assert_eq!(made.code, Some(0), "{made:?}");
    let before = tree(&dir);
    for line in ["run --late-fee-first 5", "run --rules-version 2 --late-fee-first 5", "generate --late-fee-repeat 5", "run --world payments --late-fee-first 5"] {
        let e = on_dir(&dir, &format!("{line} --dir {{}}"));
        assert_eq!((e.code, e.out.as_str()), (Some(64), ""), "{line}: {e:?}");
        assert!(e.last_error_line().contains("late_fee_"), "{line}: {e:?}");
        assert_eq!(tree(&dir), before, "{line} changed a file or made a lock file");
    }
}

// @spec NC-GYM-CARD-PROOF-575, NC-GYM-CARD-PROOF-1050
#[test]
fn the_usage_text_names_the_versions_the_sets_and_both_amounts_of_a_late_fee() {
    let usage = cli::usage();
    let words: Vec<&str> = usage.split([' ', '\n', ',', ';']).collect();
    for word in ["slice|year|payments|fees|expiry|limits", "1|2|3|4|5", "--late-fee-first", "--late-fee-repeat"] {
        assert!(words.contains(&word), "{word} is missing from:\n{usage}");
    }
}

// ---- the default directory ----

// @spec NC-GYM-CARD-PROOF-004
#[test]
fn the_default_directory_name_of_version_3_hashes_its_own_version_line() {
    let slice = WorldParams { rules: version_3(3_000, 4_100), ..WorldParams::slice() };
    // The first 16 digits that `sha256sum` gives for the parameter lines of `world-design.md` §6.1, those of version 2 and 3
    // included, `generator_version = 1` and `rules_version = 3`.
    assert_eq!(rundir::default_name("slice", &slice, None).unwrap(), "slice-b2d86a3c6481e187");
    let cwd = scratch("version-3-no-dir");
    let line = format!("generate --rules-version 3 {SMALL}");
    let e = card_year(&cwd, &split(&line));
    assert_eq!(e.code, Some(0), "{e:?}");
    let own = params(&line);
    let hashed = own.lines() + "generator_version = 1\nrules_version = 3\n";
    let dir = cwd.join(format!("target/card-year/slice-{}", &hex(&sha256(hashed.as_bytes()))[..16]));
    assert!(dir.join("ingress.manifest").exists(), "{:?}", tree(&cwd).keys());
}

/// The version line stands before the lines of the request, as at version 2.
// @spec NC-GYM-CARD-PROOF-004, NC-GYM-CARD-PROOF-005
#[test]
fn the_default_directory_name_of_a_mutated_stream_of_version_3_hashes_the_version_before_the_mutations() {
    let slice = WorldParams { rules: version_3(3_000, 4_100), ..WorldParams::slice() };
    let request = MutationRequest { seed: 7, kinds: vec![("drop_leg".into(), 2)] };
    let hashed = slice.lines() + "generator_version = 1\nrules_version = 3\nmutation_seed = 0000000000000007\nmutation = drop_leg:2\n";
    let name = rundir::default_name("hostile", &slice, Some(&request)).unwrap();
    assert_eq!(name, format!("hostile-{}", &hex(&sha256(hashed.as_bytes()))[..16]));
}

// ---- the stream in the directory ----

// @spec NC-GYM-CARD-PROOF-646
#[test]
fn run_with_another_rules_version_than_that_of_the_directory_is_refused_at_version_3_too() {
    let nothing: Prepare = |_| ();
    refused_rows("refused-version-3", &[
        (SHORT, nothing, "run --dir {} --rules-version 3", 65, &["CARD-E-STREAM-DIFFERS"]),
        (SHORT, nothing, "run --dir {} --rules-version 3 --fresh", 65, &["CARD-E-STREAM-DIFFERS"]),
    ]);
    // A directory of version 3 under each version. The last one is not refused for its version but for the set `slice`.
    let dir = finished_fees().0.clone();
    let before = tree_but_locks(&dir);
    for version in 1..=3 {
        let e = on_dir(&dir, &format!("run --dir {{}} --rules-version {version}"));
        assert_eq!((e.code, e.out.as_str()), (Some(65), ""), "{version}: {e:?}");
        assert!(e.last_error_line().contains("CARD-E-STREAM-DIFFERS"), "{version}: {e:?}");
        assert_eq!(tree_but_locks(&dir), before, "{version}");
    }
    // `slice` at version 3 is what the flag names, and with other amounts it is another stream.
    let held = |rules| manifest(WorldParams { rules, ..WorldParams::slice() }, 9, Derivation::None, &[0; 1_280]);
    let asked = |line: &str| WorldChoice::Params { name: "slice".into(), params: params(line) };
    run_cmd::check_choice(&asked("run --rules-version 3"), &held(version_3(3_000, 4_100))).unwrap();
    for (line, rules) in [("run --rules-version 3", version_3(3_000, 4_101)), ("run --rules-version 3 --late-fee-first 1", version_3(3_000, 4_100))] {
        let e = run_cmd::check_choice(&asked(line), &held(rules)).unwrap_err();
        assert_eq!((e.exit, e.code), (65, Some("CARD-E-STREAM-DIFFERS")), "{line}");
    }
}

/// The manifest of a stream of version 3 under another version number: the reader refuses it for its lines.
// @spec NC-GYM-CARD-PROOF-666
#[test]
fn every_command_names_the_unknown_version_of_a_manifest_with_the_lines_of_version_3() {
    unknown_versions_are_named(version_3(3_000, 4_100));
}
/// The same with the lines of version 4, which has one more.
// @spec NC-GYM-CARD-PROOF-666
#[test]
fn every_command_names_the_unknown_version_of_a_manifest_with_the_lines_of_version_4() {
    let fees = LateFeeParams { late_fee_first: 3_000, late_fee_repeat: 4_100 };
    unknown_versions_are_named(Rules::V4(PaymentParams::default(), fees, HoldParams::default()));
}
fn unknown_versions_are_named(rules: Rules) {
    let of = rules.version();
    let made = manifest(WorldParams { rules, ..small_params(8) }, 9, Derivation::None, &[0; 1_280]);
    let known = String::from_utf8(made.to_bytes()).unwrap();
    for version in [0, 6, u32::MAX] {
        let relabelled = restated(&known, |t| t.replace(&format!("\nrules_version = {of}\n"), &format!("\nrules_version = {version}\n")));
        let dir = copy(&finished(SHORT).0, &format!("unknown-version-of-{of}"));
        std::fs::write(dir.join("ingress.manifest"), &relabelled).unwrap();
        let beside = beside(&format!("unknown-version-of-{of}-file"), |t| t, 25);
        std::fs::write(beside.join("m"), &relabelled).unwrap();
        let before = (tree_but_locks(&dir), tree(&beside));
        let of_dir = ["run --dir {}", "run --dir {} --fresh", "compare {}", "report statements {}", "report decisions {}", "report summary {}", "check {}"];
        let of_file = ["report statements", "report decisions", "report summary", "check"].map(|c| format!("{c} {{}}/i.img --manifest {{}}/m"));
        for (line, at) in of_dir.iter().map(|&l| (l, &dir)).chain(of_file.iter().map(|l| (l.as_str(), &beside))) {
            let e = on_dir(at, line);
            assert_eq!((e.code, e.out.as_str()), (Some(65), ""), "{line}, version {version}: {e:?}");
            for part in ["CARD-E-MANIFEST", &format!("rules_version is {version},")] {
                assert!(e.last_error_line().contains(part), "{line}, version {version}: {part} is missing: {e:?}");
            }
            assert_eq!((tree_but_locks(&dir), tree(&beside)), before, "{line} changed a file");
        }
    }
}

// ---- statements ----

/// `report statements` over a finished run of a fee case, by lines.
fn statements_of(name: &str) -> Vec<String> {
    statements_of_case(name, &fee_case(name))
}
fn statements_of_case(name: &str, case: &Case) -> Vec<String> {
    let dir = scratch(&format!("statements-{}", name.to_lowercase().replace([' ', ','], "-"))).join("run");
    case.write(&dir);
    let e = on_dir(&dir, "run --dir {}");
    assert_eq!(e.code, Some(0), "{name}: {e:?}");
    let e = on_dir(&dir, "report statements {}");
    assert_eq!(e.code, Some(0), "{name}: {e:?}");
    e.out.lines().map(str::to_owned).collect()
}

/// The lines of a stream of version 3 run through the oracle at a later version.
fn statements_at(rules_version: u32, case: &Case) -> Vec<String> {
    let run = crate::version_4::at_version(case, rules_version);
    let mut text = String::new();
    for account in 0..2 {
        nc_gym_card::proof::report_cmd::statements(&run.images[run.last()], &run.constants, account, &mut text);
    }
    text.lines().map(str::to_owned).collect()
}

/// The lines that §10.3 writes out for F0 and F22.
// @spec NC-GYM-CARD-PROOF-1052, NC-GYM-CARD-PROOF-1053, NC-GYM-CARD-PROOF-1170, NC-GYM-CARD-PROOF-579, NC-GYM-CARD-PROOF-580
// @spec NC-GYM-CARD-RULES-STMT-063, NC-GYM-CARD-RULES-STMT-103, NC-GYM-CARD-RULES-STMT-106, NC-GYM-CARD-RULES-STMT-107, NC-GYM-CARD-RULES-STMT-108
#[test]
fn report_prints_the_statements_of_f0_and_f22_as_the_page_has_them() {
    let s0 = "statement account 0 cycle 0 closed 2028-01-01 due 2028-01-24 previous 0 purchases 600000 in 1 postings, new balance 600000, payments 0, minimum due 6000, late fee 0, fees this year 0, late fee up to";
    let s1 = "statement account 0 cycle 1 closed 2028-02-01 due 2028-02-24 previous 600000 purchases 0 in 0 postings, new balance";
    let f0 = statements_of("F0");
    assert_eq!(f0[..2], [format!("{s0} 4100"), format!("{s1} 603000, payments 0, minimum due 9030, late fee 3000, fees this year 3000, late fee up to 4100 PAST_DUE")]);
    // S2 of F1, which is the same run: 4,100, and with the fee of S1 7,100 in the year.
    assert!(f0[2].ends_with(", payments 0, minimum due 10171, late fee 4100, fees this year 7100, late fee up to 4100 PAST_DUE"), "{}", f0[2]);
    let f22 = statements_of("F22");
    assert_eq!(f22[..2], [format!("{s0} 4100"), format!("{s1} 604100, payments 0, minimum due 10141, late fee 4100, fees this year 4100, late fee up to 4100 PAST_DUE")]);
    let without = statements_of("F22, both amounts 0");
    assert_eq!(without[..2], [format!("{s0} 0"), format!("{s1} 600000, payments 0, minimum due 6000, late fee 0, fees this year 0, late fee up to 0 PAST_DUE")]);
}

/// The totals of the calendar year: of the closing day and not of the due day, of one account, over statements without a
/// fee, and from 0 again in a new year.
// @spec NC-GYM-CARD-PROOF-1053, NC-GYM-CARD-PROOF-1052, NC-GYM-CARD-RULES-STMT-064, NC-GYM-CARD-RULES-STMT-075, NC-GYM-CARD-RULES-STMT-101
#[test]
fn fees_this_year_adds_up_the_fees_of_the_account_by_the_year_of_the_closing_day() {
    // Case and account, then late fee and total of each statement.
    let rows: [(&str, u32, &[(u32, u32)]); 7] = [
        ("F11", 0, &[(0, 0), (3_000, 3_000), (4_100, 7_100), (4_100, 4_100)]),
        ("F19", 0, &[(0, 0), (3_000, 3_000), (4_100, 7_100), (4_100, 4_100)]),
        ("F21", 0, &[(0, 0), (3_000, 3_000), (0, 3_000), (0, 0)]),
        // S7 of F2: 7,100; S8 of F3: 6,000.
        ("F2", 0, &[(0, 0), (3_000, 3_000), (0, 3_000), (0, 3_000), (0, 3_000), (0, 3_000), (0, 3_000), (4_100, 7_100), (4_100, 11_200)]),
        ("F3", 0, &[(0, 0), (3_000, 3_000), (0, 3_000), (0, 3_000), (0, 3_000), (0, 3_000), (0, 3_000), (0, 3_000), (3_000, 6_000)]),
        ("F16", 0, &[(0, 0), (3_000, 3_000)]),
        ("F16", 1, &[(0, 0), (0, 0)]),
    ];
    for (name, account, amounts) in rows {
        let lines = statements_of(name);
        let own: Vec<&String> = lines.iter().filter(|l| l.starts_with(&format!("statement account {account} "))).collect();
        assert_eq!(own.len(), amounts.len(), "{name}");
        for (line, (fee, total)) in own.into_iter().zip(amounts) {
            assert!(line.contains(&format!(", late fee {fee}, fees this year {total}, late fee up to 4100")), "{name}, {fee}, {total}: {line}");
        }
    }
}

/// F19 without a TICK from 28 December 23:00 to 3 January 00:00: S2 closes on 28 December and is cut in the new year. Its
/// due day is the first 23rd at least 21 days after that, 23 February, so nothing is missed before S3 closes.
// @spec NC-GYM-CARD-PROOF-1053, NC-GYM-CARD-RULES-STMT-064
#[test]
fn a_statement_that_is_cut_in_the_year_after_its_closing_day_counts_in_the_year_of_the_closing_day() {
    let mut case = fee_case("F19");
    case.silent.push(((2028, 12, 28, 23, 0, 0), (2029, 1, 3, 0, 0, 0)));
    let run = case.run();
    let last = &run.images[run.last()];
    // `closing_day` and `cut_day` of S2: 28 December 2028 and 3 January 2029.
    let days = [F(24, 4), F(28, 4)].map(|f| run.get(last, run.constants.statement(0, 2), f));
    assert_eq!(days, [21_546, 21_552]);
    let rows = [("2028-10-28", 0, 0), ("2028-11-28", 3_000, 3_000), ("2028-12-28", 4_100, 7_100), ("2029-01-28", 0, 0)];
    for lines in [statements_of_case("cut-in-the-new-year", &case), statements_at(4, &case), statements_at(5, &case)] {
        assert!(lines[2].contains(" due 2029-02-23 "), "{}", lines[2]);
        for (cycle, (closed, fee, total)) in rows.into_iter().enumerate() {
            let line = &lines[cycle];
            assert!(line.starts_with(&format!("statement account 0 cycle {cycle} closed {closed} ")), "{line}");
            assert!(line.contains(&format!(", late fee {fee}, fees this year {total}, ")), "{line}");
        }
    }
}

/// Nothing is ever paid from 1 October 2028 on. S3 closes on 1 January 2029 and S12 on 1 October 2029, ten fees of 4,100 later.
// @spec NC-GYM-CARD-PROOF-1053, NC-GYM-CARD-RULES-STMT-064
#[test]
fn the_total_of_a_year_runs_on_past_the_twelfth_statement_of_the_account() {
    let case = Case { start: OCT_1, purchases: vec![(0, OCT_1, 0, 600_000)], ..bought(400, 600_000) };
    let totals = [0, 3_000, 7_100, 4_100, 8_200, 12_300, 16_400, 20_500, 24_600, 28_700, 32_800, 36_900, 41_000, 45_100];
    for lines in [statements_of_case("fourteen-statements", &case), statements_at(4, &case), statements_at(5, &case)] {
        let own: Vec<&String> = lines.iter().filter(|l| l.starts_with("statement account 0 ")).collect();
        assert_eq!(own.len(), totals.len());
        for (line, total) in own.into_iter().zip(totals) {
            assert!(line.contains(&format!(", fees this year {total}, ")), "{total}: {line}");
        }
    }
}

/// `report statements` of every account of a handmade image under these run parameters.
fn statements(image: &Image, rules_version: u32, late_fee_first: u32, late_fee_repeat: u32) -> String {
    let constants = constants(rules_version, late_fee_first, late_fee_repeat);
    let mut text = String::new();
    (0..3).for_each(|account| report_cmd::statements(image, &constants, account, &mut text));
    text
}
fn constants(rules_version: u32, late_fee_first: u32, late_fee_repeat: u32) -> RunConstants {
    RunConstants::new(&RunParams { accounts: 3, start_day: 21_184, days: 40, approvals: 4, issuers: 2, rules_version, late_fee_first, late_fee_repeat, hold_days: 0, run_tag: 1 }).unwrap()
}
/// An image of `inputs::slots` with these fields added; no slot is new.
pub fn image_with(fields: &[(u32, usize, &[u8])]) -> Image {
    let mut all = slots(1);
    for (id, offset, bytes) in fields {
        put(&mut all.iter_mut().find(|(have, _)| have == id).unwrap().1, *offset, bytes);
    }
    Image::from_bytes(&image_bytes(25, PROFILE, AT, &all)).unwrap()
}

/// The largest amounts, a mark without a fee and a fee without a mark, bit 1 of the flags, and a minimum of 0. Account 1
/// has the statements in slots 9 and 10, account 2 the one in slot 11.
// @spec NC-GYM-CARD-PROOF-1052, NC-GYM-CARD-PROOF-1053, NC-GYM-CARD-PROOF-1170, NC-GYM-CARD-PROOF-580, NC-GYM-CARD-RULES-STMT-103
#[test]
fn a_statement_of_version_3_shows_the_fee_the_total_and_the_greater_amount_before_the_mark() {
    let image = image_with(&[(9, 42, &[0xFF, 0xFF]), (10, 42, &[0xFF, 0xFF]), (10, 41, &[3]), (10, 44, &2_500u32.to_le_bytes()), (11, 41, &[2])]);
    for (first, repeat, most) in [(3_000, 4_100, 4_100), (4_100, 3_000, 4_100), (0, 65_535, 65_535), (7, 7, 7), (0, 0, 0)] {
        let ends = [
            format!(", payments 0, minimum due 0, late fee 65535, fees this year 65535, late fee up to {most}"),
            format!(", payments 0, minimum due 2500, late fee 65535, fees this year 131070, late fee up to {most} PAST_DUE"),
            format!(", payments 0, minimum due 0, late fee 0, fees this year 0, late fee up to {most}"),
        ];
        let text = statements(&image, 3, first, repeat);
        assert_eq!(text.lines().count(), 3);
        for (line, end) in text.lines().zip(ends) {
            assert_eq!(&line[line.find(", payments ").unwrap_or(line.len())..], end, "{first}, {repeat}");
        }
    }
}

/// Whatever the bytes of the fee hold, and in the output of whole runs.
// @spec NC-GYM-CARD-PROOF-1054
#[test]
fn below_version_3_no_line_names_a_late_fee_or_a_total_of_fees() {
    let image = image_with(&[(4, 58, &[1; 2]), (9, 42, &[1; 2]), (10, 42, &[1; 2])]);
    for version in [1, 2] {
        let counts = StateCounts::of(&image, &constants(version, 3_000, 4_100)).render();
        let lines = statements(&image, version, 3_000, 4_100);
        assert!(!format!("{counts}{lines}").contains("fee"), "version {version}: {counts}{lines}");
    }
    let of_2 = scratch("no-fee-at-version-2");
    let run = on_dir(&of_2, "run --world payments --dir {}");
    assert_eq!(run.code, Some(0), "{run:?}");
    for (dir, run) in [(&finished(SHORT).0, &finished(SHORT).1), (&of_2, &run)] {
        assert!(!run.out.contains("fee"), "{}", run.out);
        for kind in ["statements", "summary", "decisions"] {
            let e = on_dir(dir, &format!("report {kind} {{}}"));
            assert!(e.code == Some(0) && !e.out.is_empty() && !e.out.contains("fee"), "{kind}: {e:?}");
        }
    }
}

// ---- the text of a run ----

/// Two ledgers hold owed numbers above their sums; the third holds the largest sum there is.
// @spec NC-GYM-CARD-PROOF-583, NC-GYM-CARD-PROOF-584, NC-GYM-CARD-PROOF-1055
#[test]
fn the_counts_of_version_3_leave_the_owed_numbers_out_and_add_the_line_of_the_fees() {
    let most = (1u64 << 43) - 1;
    let owed = |bits: u64, window: u64| (bits << 43 | window).to_le_bytes();
    let image = image_with(&[
        (4, 32, &owed(31, 5)[..6]),
        (5, 32, &owed(16, 0)[..6]),
        (6, 32, &owed(0, most)[..6]),
        (4, 58, &[0xFF, 0xFF]),
        (6, 58, &3u16.to_le_bytes()),
        (9, 42, &[0xFF, 0xFF]),
        (10, 42, &1_000u16.to_le_bytes()),
        (9, 44, &2_500u32.to_le_bytes()),
        (10, 41, &[1]),
        (5, 56, &[1]),
    ]);
    // 2^43 - 1 + 5 waits. Charged are 65,535 + 1,000 on statements and 65,535 + 3 on ledgers.
    let lines = "payments   0 credited, 8796093022212 waiting\nminimums   2500 due, 2 missed\nfees       132073 charged, 65538 not on a statement\nworld ";
    assert_eq!(StateCounts::of(&image, &constants(3, 0, 0)).render(), LINES.replace("world ", lines));
}

/// A finished run of the world `fees`, and how it ended.
fn finished_fees() -> &'static (PathBuf, Ended) {
    static MADE: OnceLock<(PathBuf, Ended)> = OnceLock::new();
    MADE.get_or_init(|| {
        let dir = scratch("version-3-run");
        let e = on_dir(&dir, "run --world fees --dir {}");
        assert_eq!(e.code, Some(0), "{e:?}");
        (dir, e)
    })
}

/// Everything is computed again from the files, by code of this test.
// @spec NC-GYM-CARD-PROOF-582, NC-GYM-CARD-PROOF-583, NC-GYM-CARD-PROOF-584, NC-GYM-CARD-PROOF-585, NC-GYM-CARD-PROOF-1055
// @spec NC-GYM-CARD-PROOF-579, NC-GYM-CARD-PROOF-580, NC-GYM-CARD-PROOF-1052, NC-GYM-CARD-PROOF-1170
#[test]
fn a_finished_run_of_version_3_prints_what_its_files_say_and_the_digest_of_version_1() {
    let (dir, e) = finished_fees();
    let labels: Vec<&str> = e.out.lines().map(|l| l.split(' ').next().unwrap()).collect();
    let want = "identity rules stream start responses states flags statements balances payments minimums fees world egress dlq export digest";
    assert_eq!(labels.join(" "), want);
    assert_eq!(e.line("rules"), "3");

    let export = read(dir.join("export.bin"));
    let slot = |i: usize| &export[4_096 + 64 * i..4_096 + 64 * (i + 1)];
    let number = |s: &[u8], at: usize, bytes: usize| (0..bytes).fold(0u64, |n, i| n | u64::from(s[at + i]) << (8 * i));
    let m = Manifest::read(&dir.join("ingress.manifest")).unwrap();
    let (accounts, cycles) = (m.params.accounts as usize, m.statements_per_account as usize);
    let ledgers: Vec<&[u8]> = (1 + accounts..1 + 2 * accounts).map(slot).collect();
    let cut: Vec<&[u8]> = (1 + 2 * accounts..1 + (2 + cycles) * accounts).map(slot).filter(|s| s[40] == 1).collect();
    let sum = |of: &[&[u8]], at, bytes| of.iter().map(|s| number(s, at, bytes)).fold(0, u64::wrapping_add);
    let missed = cut.iter().filter(|s| s[41] & 1 == 1).count() + ledgers.iter().filter(|s| s[56] == 1).count();
    let waiting: u64 = ledgers.iter().map(|s| number(s, 32, 6) & ((1 << 43) - 1)).sum();
    let credited = sum(&cut, 48, 8).wrapping_add(sum(&ledgers, 48, 8));
    let (billed, open) = (sum(&cut, 42, 2), sum(&ledgers, 58, 2));
    assert!(credited > 0 && missed > 0 && billed > 0 && open > 0, "the stream shows nothing: {credited} {missed} {billed} {open}");
    assert_eq!(e.line("payments"), format!("{credited} credited, {waiting} waiting"));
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

    let summary = on_dir(dir, "report summary {}");
    let from = e.out.find("responses ").unwrap();
    assert_eq!((summary.code, summary.out.as_str()), (Some(0), &e.out[from..e.out.find("egress ").unwrap()]));
    let report = on_dir(dir, "report statements {}").out;
    assert_eq!(report.lines().count(), cut.len());
    for (line, s) in report.lines().zip(&cut) {
        let mark = if s[41] & 1 == 1 { " PAST_DUE" } else { "" };
        let amounts = format!(", payments {}, minimum due {}, late fee {}, fees this year ", number(s, 48, 8), number(s, 44, 4), number(s, 42, 2));
        assert!(line.contains(&amounts) && line.ends_with(&format!(", late fee up to 2900{mark}")), "{line}");
    }
}

/// F0: 3,000 on S1 and 4,100 on S2, and 4,100 on the ledger at the end. T2: 1,000 + 2,000 + 4,000 credited and 8,000
/// lost, with owed numbers on the ledger; minimums of 6,000 and 5,930, of which the second is missed and costs 3,000.
// @spec NC-GYM-CARD-PROOF-1055, NC-GYM-CARD-PROOF-583, NC-GYM-CARD-PROOF-584, NC-GYM-CARD-PROOF-582
#[test]
fn a_run_of_a_worked_example_prints_the_sums_of_the_page() {
    let rows = [
        ("f0", fee_case("F0"), "0 credited, 0 waiting", "25201 due, 3 missed", "11200 charged, 4100 not on a statement"),
        ("t2", overtaken_case("T2"), "7000 credited, 0 waiting", "11930 due, 1 missed", "3000 charged, 3000 not on a statement"),
    ];
    for (name, case, payments, minimums, fees) in rows {
        let dir = scratch(&format!("sums-{name}")).join("run");
        case.write(&dir);
        let e = on_dir(&dir, "run --dir {}");
        assert_eq!(e.code, Some(0), "{e:?}");
        assert_eq!([e.line("rules"), e.line("payments"), e.line("minimums"), e.line("fees")], ["3", payments, minimums, fees], "{name}");
    }
}

/// The posted balance of the page is what was bought, less what was paid, plus the fees that the line gives as charged.
// @spec NC-GYM-CARD-PROOF-1055
#[test]
fn purchases_payments_and_fees_account_for_the_posted_balances_of_every_fee_case() {
    for (name, case, ends) in fee_cases() {
        let last = case.run().images.pop().unwrap();
        let counts = StateCounts::of(&last, &case.constants());
        let text = counts.render();
        let first = |label: &str| line_of(&text, label).split(' ').next().unwrap().parse::<i64>().unwrap();
        let bought: i64 = case.purchases.iter().map(|p| p.3).sum();
        let posted: i64 = ends.iter().map(|(_, [_, _, posted])| posted).sum();
        assert_eq!((first("balances"), bought - first("payments") + first("fees")), (posted, posted), "{name}");
    }
}
