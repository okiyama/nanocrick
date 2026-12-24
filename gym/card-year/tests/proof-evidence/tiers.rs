// lane: proof-evidence
//! The tiers (`proof-design.md` §15). The code is that of `cli.rs`, `attack_cmd.rs`, `pool.rs` and the suites.

use super::{executable, read, scratch, Small, ONE_PASSED};
use nc_gym_card::proof::args::{AttackArgs, Command};
use nc_gym_card::proof::pool::run_cases;
use nc_gym_card::proof::{cli, engine_attacks, ProofError, Scale, Suite, SuiteContext, SuiteReport};
use std::collections::BTreeSet;
use std::path::{Path, PathBuf};
use std::sync::{Condvar, Mutex};
use std::time::Duration;

fn attack(line: &str) -> AttackArgs {
    let args: Vec<String> = line.split(' ').map(str::to_owned).collect();
    match cli::parse(&args).unwrap() {
        Command::Attack(args) => args,
        other => panic!("{line}: {other:?}"),
    }
}

// @spec NC-GYM-CARD-PROOF-410
#[test]
#[ignore = "needs lane proof-core"]
fn attack_all_stands_for_every_suite_but_external_and_mutants() {
    use Suite::*;
    let all = [Kills, Barriers, Sim, Power, Matrix, Invariants, Oracle, Determinism, Engine];
    assert_eq!(attack("attack all").suites, all);
    // The long tier names `external` beside it.
    assert_eq!(attack("attack all external --scale long").suites.into_iter().collect::<BTreeSet<_>>(), all.into_iter().chain([External]).collect());
}

/// Runs `args` with `run` in the place of the suites and returns what was printed and how it ended.
// TODO: call the function of `attack_cmd` that takes the suite runner, once lane proof-core has it.
fn dispatch(args: &AttackArgs, run: &mut dyn FnMut(Suite, &SuiteContext) -> Result<SuiteReport, ProofError>) -> (String, i32) {
    let _ = (args, run);
    unimplemented!("lane proof-core")
}

// @spec NC-GYM-CARD-PROOF-410, NC-GYM-CARD-PROOF-415
#[test]
#[ignore = "needs lane proof-core"]
fn attack_all_runs_all_nine_suites_and_prints_a_report_of_each_whatever_the_ones_before_did() {
    #[derive(Clone, Copy, PartialEq)]
    enum Second {
        Passes,
        Fails,
        Errs,
    }
    for second in [Second::Passes, Second::Fails, Second::Errs] {
        let mut ran = Vec::new();
        let (text, exit) = dispatch(&attack("attack all --scale fast"), &mut |suite, context| {
            assert_eq!(context.scale, Scale::Fast);
            ran.push(suite);
            let mut report = SuiteReport::new(suite, context.scale);
            report.cases_passed = 1;
            if ran.len() == 2 && second != Second::Passes {
                if second == Second::Errs {
                    return Err(ProofError::new(74, "a disk is full"));
                }
                report.cases_failed = 1;
                report.failures.push("a case went wrong".into());
            }
            Ok(report)
        });
        assert_eq!(ran, Suite::ALL_IN_PROCESS);
        assert_eq!(exit == 0, second == Second::Passes, "{text}");
        for suite in ran {
            assert!(text.lines().any(|l| l.contains("suite") && l.contains(suite.name())), "no report of {}: {text}", suite.name());
        }
    }
}

// @spec NC-GYM-CARD-PROOF-411
#[test]
#[ignore = "needs lane proof-core"]
fn attack_runs_at_the_scale_release_unless_told_otherwise() {
    assert_eq!(attack("attack all").scale, Scale::Release);
    for scale in [Scale::Fast, Scale::Release, Scale::Long] {
        assert_eq!(attack(&format!("attack kills --scale {}", scale.name())).scale, scale);
    }
}

/// Each `#[test]` of a source text: its name, whether it is ignored, and its body.
pub fn tests_of(source: &str) -> Vec<(String, bool, String)> {
    let code: String = source.lines().filter(|l| !l.trim_start().starts_with("//")).map(|l| format!("{l}\n")).collect();
    code.split("#[test]")
        .skip(1)
        .filter_map(|rest| {
            let (attributes, rest) = rest.split_once("fn ")?;
            let (name, rest) = rest.split_once('(')?;
            let body = rest.split("\n}").next().unwrap_or(rest);
            Some((name.to_owned(), attributes.contains("#[ignore"), body.to_owned()))
        })
        .collect()
}

/// The module and the function of each suite of the fast tier.
const FAST_TIER: [(&str, &str); 9] = [
    ("kills", "kills"),
    ("barriers", "barriers"),
    ("sim", "sim"),
    ("power", "power"),
    ("matrix", "matrix"),
    ("check", "invariants"),
    ("compare", "oracle"),
    ("determinism", "determinism"),
    ("engine_attacks", "engine"),
];

pub fn rust_files(dir: &Path, found: &mut Vec<PathBuf>) {
    for entry in std::fs::read_dir(dir).unwrap() {
        let path = entry.unwrap().path();
        if path.is_dir() {
            rust_files(&path, found);
        } else if path.extension().is_some_and(|e| e == "rs") {
            found.push(path);
        }
    }
}

// A suite whose test is still ignored is not run by `cargo test`, so it does not count.
// @spec NC-GYM-CARD-PROOF-412
#[test]
#[ignore = "needs lanes proof-kill, proof-barriers, proof-sim, proof-attacks, and the ignored suite tests of proof-matrix, proof-check and proof-compare"]
fn cargo_test_runs_each_suite_of_the_fast_tier_at_the_scale_fast() {
    let package = Path::new(env!("CARGO_MANIFEST_DIR"));
    let mut files = Vec::new();
    rust_files(&package.join("src"), &mut files);
    rust_files(&package.join("tests"), &mut files);
    let bodies: Vec<String> = files.iter().flat_map(|f| tests_of(&read(f))).filter(|(_, ignored, _)| !ignored).map(|(_, _, body)| body).collect();
    let missing: Vec<&str> = FAST_TIER
        .iter()
        .filter(|(_, suite)| !bodies.iter().any(|b| b.contains(&format!("{suite}(&")) && b.contains("Scale::Fast") && b.contains(".passed()")))
        .map(|(_, suite)| *suite)
        .collect();
    assert_eq!(missing, Vec::<&str>::new(), "no test that runs requires these suites to pass, with Scale::Fast in its body");
}

// Each of two cases waits until the other has begun, which one thread alone can never see.
// @spec NC-GYM-CARD-PROOF-413
#[test]
#[ignore = "needs lane proof-core"]
fn the_pool_runs_cases_on_more_than_one_thread_where_there_is_more_than_one_core() {
    if std::thread::available_parallelism().map_or(1, |n| n.get()) < 2 {
        return;
    }
    let (begun, changed) = (Mutex::new(0), Condvar::new());
    let met = run_cases(vec![(), ()], |()| {
        let mut count = begun.lock().unwrap();
        *count += 1;
        changed.notify_all();
        let (count, _) = changed.wait_timeout_while(count, Duration::from_secs(20), |count| *count < 2).unwrap();
        *count
    });
    assert_eq!(met, [2, 2]);
}

// `mutants` is exempt: it applies one mutant at a time.
// @spec NC-GYM-CARD-PROOF-413
#[test]
#[ignore = "needs lanes proof-kill, proof-barriers, proof-sim, proof-attacks, and a change in proof-compare, whose suite runs its cases in a loop"]
fn each_suite_of_the_fast_tier_gives_its_cases_to_the_pool() {
    let proof = Path::new(env!("CARGO_MANIFEST_DIR")).join("src/proof");
    let calls = |module: &str| read(&proof.join(format!("{module}.rs"))).lines().any(|l| !l.trim_start().starts_with("//") && l.contains("run_cases("));
    let loops: Vec<&str> = FAST_TIER.iter().filter(|(module, _)| !calls(module)).map(|(_, suite)| *suite).collect();
    assert_eq!(loops, Vec::<&str>::new());
}

// Every mutant survives a `cargo` that always passes. The failing suite is the cheapest there is.
// @spec NC-GYM-CARD-PROOF-415, NC-GYM-CARD-PROOF-416
#[test]
#[ignore = "needs lanes proof-core, proof-kill"]
fn a_failed_case_makes_attack_exit_1_and_prints_the_command_that_runs_it_alone() {
    let small = Small::new("tier-failed", ONE_PASSED);
    let out = small.card_year(&["attack", "mutants", "--scale", "fast"]);
    let text = String::from_utf8_lossy(&out.stdout).into_owned() + &String::from_utf8_lossy(&out.stderr);
    assert_eq!(out.status.code(), Some(1), "{text}");
    for id in ["M-ONE", "M-TWO"] {
        assert!(text.contains(&format!("card-year attack mutants --scale fast --case {id}")), "{text}");
    }
}

// The suite fails without a failed case: the unmutated copy does not pass.
// @spec NC-GYM-CARD-PROOF-415
#[test]
#[ignore = "needs lanes proof-core, proof-kill"]
fn a_suite_that_fails_as_a_whole_makes_attack_exit_1() {
    let small = Small::new("tier-suite-failed", "exit 101\n");
    assert_eq!(small.card_year(&["attack", "mutants"]).status.code(), Some(1));
}

// @spec NC-GYM-CARD-PROOF-524
#[test]
#[ignore = "needs lanes proof-core, proof-kill"]
fn one_case_runs_alone_and_the_cases_left_out_do_not_fail_it() {
    let killed = "case \"$*\" in *guards_two*) grep -q 'two = 3' src/a.rs && { echo 'test guards_two ... FAILED'; echo 'test result: FAILED. 0 passed; 1 failed;'; exit 101; };; esac\n";
    let small = Small::new("tier-case", &format!("{killed}{ONE_PASSED}"));
    let out = small.card_year(&["attack", "mutants", "--case", "M-TWO"]);
    let text = String::from_utf8_lossy(&out.stdout).into_owned() + &String::from_utf8_lossy(&out.stderr);
    assert_eq!(out.status.code(), Some(0), "{text}");
    assert!(small.log().contains("guards_two") && !small.log().contains("guards_one"), "{}", small.log());
    // A case that does not exist did not run, so it cannot have passed.
    assert_eq!(small.card_year(&["attack", "mutants", "--case", "M-THREE"]).status.code(), Some(64));
}

// Against a binary that does nothing, no round of N11(b) can come out right.
// @spec NC-GYM-CARD-PROOF-525
#[test]
#[ignore = "needs lanes proof-core, proof-kill, proof-attacks"]
fn a_failed_round_of_two_processes_started_at_once_is_marked_not_replayable() {
    let dir = scratch("tier-rounds");
    executable(&dir.join("card-year"), "exit 0\n");
    let context = SuiteContext { scale: Scale::Fast, binary: dir.join("card-year"), scratch: dir, case: None };
    let report = engine_attacks::engine(&context).unwrap();
    let rounds: Vec<&String> = report.failures.iter().filter(|f| f.contains("at once")).collect();
    assert!(!rounds.is_empty(), "{}", report.render());
    assert!(rounds.iter().all(|f| f.contains("not replayable")), "{rounds:?}");
}
