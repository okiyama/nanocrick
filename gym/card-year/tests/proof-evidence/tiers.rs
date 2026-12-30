// lane: proof-evidence
//! The tiers (`proof-design.md` §15). The code is that of `cli.rs`, `attack_cmd.rs`, `pool.rs` and the suites.

use super::{executable, read, scratch, Small, ONE_PASSED};
use nc_gym_card::proof::args::{AttackArgs, Command};
use nc_gym_card::proof::pool::run_cases;
use nc_gym_card::proof::attack_cmd::{attack_with, SuiteEnd};
use nc_gym_card::proof::{cli, engine_attacks, CommandEnd, ProofError, Scale, Suite, SuiteContext};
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
fn attack_all_stands_for_every_suite_but_external_and_mutants() {
    use Suite::*;
    let all = [Kills, Barriers, Sim, Power, Errors, Matrix, Invariants, Oracle, Determinism, Engine];
    assert_eq!(attack("attack all").suites, all);
    // The long tier names `external` beside it.
    assert_eq!(attack("attack all external --scale long").suites.into_iter().collect::<BTreeSet<_>>(), all.into_iter().chain([External]).collect());
}

// @spec NC-GYM-CARD-PROOF-410, NC-GYM-CARD-PROOF-415
#[test]
fn attack_all_runs_all_ten_suites_and_prints_a_report_of_each_whatever_the_ones_before_did() {
    #[derive(Clone, Copy, PartialEq)]
    enum Second {
        Passes,
        Fails,
        Errs,
    }
    for second in [Second::Passes, Second::Fails, Second::Errs] {
        let (mut ran, mut out) = (Vec::new(), Vec::new());
        let end = attack_with(&attack("attack all --scale fast"), &mut out, &mut |suite| {
            ran.push(suite);
            let mut end = CommandEnd::default();
            if ran.len() == 2 && second == Second::Errs {
                return SuiteEnd { report: None, end: Err(ProofError::new(74, "a disk is full")) };
            }
            if ran.len() == 2 && second == Second::Fails {
                end.failed.push("a case went wrong".into());
            }
            SuiteEnd { report: Some(format!("suite {}: its report\n", suite.name())), end: Ok(end) }
        });
        let text = String::from_utf8(out).unwrap();
        let exit = end.map_or_else(|e| e.exit, |end| end.exit_code());
        assert_eq!(exit, [0, 1, 74][second as usize], "{text}");
        assert_eq!(ran, Suite::ALL_IN_PROCESS);
        assert_eq!(exit == 0, second == Second::Passes, "{text}");
        for suite in ran {
            assert!(text.lines().any(|l| l.contains("suite") && l.contains(suite.name())), "no report of {}: {text}", suite.name());
        }
    }
}

// @spec NC-GYM-CARD-PROOF-411
#[test]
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
const FAST_TIER: [(&str, &str); 10] = [
    ("kills", "kills"),
    ("barriers", "barriers"),
    ("sim", "sim"),
    ("power", "power"),
    ("errors", "errors"),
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

/// The functions at the top level of a source text that are no tests: name and body.
fn helpers_of(source: &str) -> Vec<(String, String)> {
    let tests: Vec<String> = tests_of(source).into_iter().map(|(name, _, _)| name).collect();
    let code: String = source.lines().filter(|l| !l.trim_start().starts_with("//")).map(|l| format!("\n{l}")).collect();
    let functions = code.split("\nfn ").skip(1).filter_map(|rest| {
        let name: String = rest.chars().take_while(|c| c.is_alphanumeric() || *c == '_').collect();
        Some((name, rest.split("\n}").next()?.to_owned()))
    });
    functions.filter(|(name, _)| !tests.contains(name)).collect()
}

/// Whether a text calls the function `name`, and not one whose name only ends like it.
fn calls(text: &str, name: &str) -> bool {
    text.match_indices(&format!("{name}(")).any(|(at, _)| !text[..at].ends_with(|c: char| c.is_alphanumeric() || c == '_' || c == '.'))
}

/// The suites of the fast tier that no running test of these sources requires to pass at the scale `fast`. The test
/// says `.passed()` itself. The call of the suite and the scale stand in its body, or in a function of its file that it
/// calls and that is no test, one level deep; the scale may also stand in the function `context` that either calls. A test
/// that names a case there runs that case and not the suite.
fn suites_nobody_requires(sources: &[String]) -> Vec<&'static str> {
    let mut bodies: Vec<String> = Vec::new();
    for source in sources {
        let helpers = helpers_of(source);
        let context = helpers.iter().find(|(name, _)| name == "context").map_or("", |(_, body)| body);
        for (_, _, test) in tests_of(source).into_iter().filter(|(_, ignored, body)| !ignored && body.contains(".passed()")) {
            let called = helpers.iter().filter(|(name, _)| calls(&test, name)).map(|(_, body)| body.as_str());
            let mut body: String = [test.as_str()].into_iter().chain(called).collect::<Vec<_>>().join("\n");
            if calls(&body, "context") {
                body.push_str(context);
            }
            bodies.push(body);
        }
    }
    let whole: Vec<&String> = bodies.iter().filter(|b| !b.contains("case: Some(")).collect();
    let required = |suite: &str| whole.iter().any(|b| b.contains(&format!("{suite}(&")) && b.contains("Scale::Fast"));
    FAST_TIER.iter().map(|(_, suite)| *suite).filter(|suite| !required(suite)).collect()
}

// A suite whose test is still ignored is not run by `cargo test`, so it does not count.
// @spec NC-GYM-CARD-PROOF-412
#[test]
fn cargo_test_runs_each_suite_of_the_fast_tier_at_the_scale_fast() {
    let package = Path::new(env!("CARGO_MANIFEST_DIR"));
    let mut files = Vec::new();
    rust_files(&package.join("src"), &mut files);
    rust_files(&package.join("tests"), &mut files);
    let sources: Vec<String> = files.iter().map(|f| read(f)).collect();
    assert_eq!(suites_nobody_requires(&sources), Vec::<&str>::new(), "no test that runs requires these suites to pass, at Scale::Fast");
}

// @spec NC-GYM-CARD-PROOF-412
#[test]
fn a_suite_required_only_by_an_ignored_test_or_for_one_case_or_two_calls_away_is_reported_as_not_run() {
    let missing = |source: &str| suites_nobody_requires(&[source.to_owned()]).contains(&"sim");
    let report = "\nfn fast_report() -> &'static SuiteReport {\n    REPORT.get_or_init(|| sim(&context(\"suite\", Scale::Fast)).unwrap())\n}\n";
    let test = "\n#[test]\nfn it_passes() {\n    let report = fast_report();\n    assert!(report.passed());\n}\n";
    assert!(!missing(&format!("{report}{test}")));
    // The scale from `context`, which the helper calls.
    let context = "\nfn context(name: &str) -> SuiteContext {\n    SuiteContext { scale: Scale::Fast }\n}\n";
    assert!(!missing(&format!("{context}{}{test}", report.replace(", Scale::Fast", ""))));
    for (what, source) in [
        ("ignored", format!("{report}{}", test.replace("#[test]", "#[test]\n#[ignore = \"slow\"]"))),
        ("not required to pass", format!("{report}{}", test.replace("assert!(report.passed())", "drop(report)"))),
        ("another scale", format!("{}{test}", report.replace("Fast", "Release"))),
        ("one case", format!("{}{test}", report.replace("&context(\"suite\", Scale::Fast)", "&SuiteContext { case: Some(\"c\".to_owned()), ..context(\"suite\", Scale::Fast) }"))),
        ("not called", format!("{report}{}", test.replace("fast_report", "other"))),
        ("a name that ends alike", format!("{report}{}", test.replace("fast_report", "not_fast_report"))),
        ("two calls away", format!("{report}\nfn middle() -> &'static SuiteReport {{\n    fast_report()\n}}\n{}", test.replace("fast_report", "middle"))),
        ("in another test", format!("{}{test}", report.replace("\nfn", "\n#[test]\nfn"))),
    ] {
        assert!(missing(&source), "{what}");
    }
}

// Each of two cases waits until the other has begun, which one thread alone can never see.
// @spec NC-GYM-CARD-PROOF-413
#[test]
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

/// The suites of the fast tier whose source never hands cases to the pool, directly or through `sim::on_pool`.
fn suites_without_the_pool() -> Vec<&'static str> {
    let proof = Path::new(env!("CARGO_MANIFEST_DIR")).join("src/proof");
    let pooled = |line: &str| !line.trim_start().starts_with("//") && !line.contains("fn ") && ["run_cases(", "on_pool("].iter().any(|call| line.contains(call));
    let loops = |module: &str| !read(&proof.join(format!("{module}.rs"))).lines().any(pooled);
    FAST_TIER.iter().filter(|(module, _)| loops(module)).map(|(_, suite)| *suite).collect()
}

// `mutants` is exempt: it applies one mutant at a time.
// @spec NC-GYM-CARD-PROOF-413
#[test]
fn each_suite_of_the_fast_tier_but_determinism_gives_its_cases_to_the_pool() {
    let loops: Vec<&str> = suites_without_the_pool().into_iter().filter(|suite| *suite != "determinism").collect();
    assert_eq!(loops, Vec::<&str>::new());
}

// @spec NC-GYM-CARD-PROOF-413
#[test]
fn every_suite_of_the_fast_tier_gives_its_cases_to_the_pool() {
    assert_eq!(suites_without_the_pool(), Vec::<&str>::new());
}

// Every mutant survives a `cargo` that always passes. The failing suite is the cheapest there is.
// @spec NC-GYM-CARD-PROOF-415, NC-GYM-CARD-PROOF-416
#[test]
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
fn a_suite_that_fails_as_a_whole_makes_attack_exit_1() {
    let small = Small::new("tier-suite-failed", "exit 101\n");
    assert_eq!(small.card_year(&["attack", "mutants"]).status.code(), Some(1));
}

// @spec NC-GYM-CARD-PROOF-524
#[test]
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
fn a_failed_round_of_two_processes_started_at_once_is_marked_not_replayable() {
    let dir = scratch("tier-rounds");
    executable(&dir.join("card-year"), "exit 0\n");
    let context = SuiteContext { scale: Scale::Fast, binary: dir.join("card-year"), scratch: dir, case: None };
    let report = engine_attacks::engine(&context).unwrap();
    // `no round … was made` tells of rounds that did not take place, and none of those failed.
    let rounds: Vec<&String> = report.failures.iter().filter(|f| f.contains("at once") && !f.contains("no round of two processes")).collect();
    assert!(!rounds.is_empty(), "{}", report.render());
    assert!(rounds.iter().all(|f| f.contains("not replayable")), "{rounds:?}");
}
