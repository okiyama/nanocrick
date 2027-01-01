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
    let all = [Kills, Barriers, Sim, Power, Errors, Matrix, Invariants, Oracle, Change, Determinism, Engine];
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

/// Each `#[test]` of a source text: its name, whether an attribute before or after `#[test]` can keep it from running, and
/// its body.
pub fn tests_of(source: &str) -> Vec<(String, bool, String)> {
    let code: String = source.lines().filter(|l| !l.trim_start().starts_with("//")).map(|l| format!("{l}\n")).collect();
    let parts: Vec<&str> = code.split("#[test]").collect();
    let kept_back = |line: &str| line.contains("ignore") || line.contains("cfg");
    parts
        .windows(2)
        .filter_map(|pair| {
            let mut above = pair[0].lines().rev().take_while(|l| l.trim_start().starts_with("#[") || l.trim().is_empty());
            let (attributes, rest) = pair[1].split_once("fn ")?;
            let (name, rest) = rest.split_once('(')?;
            let body = rest.split("\n}").next().unwrap_or(rest);
            Some((name.to_owned(), above.any(kept_back) || attributes.lines().any(kept_back), body.to_owned()))
        })
        .collect()
}

/// The module and the function of each suite of the fast tier.
const FAST_TIER: [(&str, &str); 11] = [
    ("kills", "kills"),
    ("barriers", "barriers"),
    ("sim", "sim"),
    ("power", "power"),
    ("errors", "errors"),
    ("matrix", "matrix"),
    ("check", "invariants"),
    ("compare", "oracle"),
    ("change", "change"),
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

/// The text up to the bracket that closes the one opened just before it.
fn enclosed(text: &str) -> &str {
    let mut open = 0;
    let end = text.find(|c: char| {
        open += i32::from("([{".contains(c)) - i32::from(")]}".contains(c));
        open < 0
    });
    &text[..end.unwrap_or(text.len())]
}

/// Whether a text calls the suite over all of its cases at the scale `fast`. The context has to say both in one of three
/// forms: `SuiteContext { .. }` in full; a call of the function `context`, whose body is given; a variable bound to one of the
/// two in the same text. Any other form counts as something else, so that a new spelling of one case is not taken for the suite.
fn runs_the_whole_suite(text: &str, suite: &str, context: &str) -> bool {
    let whole = |value: &str| {
        let fields = |text: &str| text.rsplit_once("SuiteContext {").map_or(String::new(), |(_, rest)| format!("{},", enclosed(rest).trim()));
        let (fields, arguments) = match value.strip_prefix("context(") {
            Some(rest) => (fields(context), enclosed(rest)),
            None if value.starts_with("SuiteContext {") => (fields(value), ""),
            None => return false,
        };
        let fast = fields.contains("scale: Scale::Fast,") || fields.starts_with("scale,") && arguments.ends_with(", Scale::Fast");
        let every_case = fields.contains("case: None,") || fields.contains("case: case.map(") && arguments.ends_with(", None");
        fast && every_case && !fields.contains("..")
    };
    text.match_indices(&format!("{suite}(&")).any(|(at, call)| {
        let argument = enclosed(&text[at + call.len()..]);
        let bound = text[..at].rsplit_once(&format!("let {argument} = ")).and_then(|(_, rest)| rest.split_once(';'));
        // Nothing may change the variable between the two.
        let value = bound.map_or(argument, |(value, between)| if between.contains(&format!("{argument}.case")) { "" } else { value });
        !text[..at].ends_with(|c: char| c.is_alphanumeric() || c == '_' || c == '.') && whole(value)
    })
}

/// The suites of the fast tier that no running test of these sources, each with its path, requires to pass at the scale
/// `fast`. The test says `assert!(<report>.passed()` as a statement of its own that nothing before it can skip, and binds that
/// report to the whole suite: called there, or in a function of its file that is no test, one level deep. `context` may
/// also stand in the file that has this one as a module.
// @spec NC-GYM-CARD-PROOF-412
fn suites_nobody_requires(sources: &[(PathBuf, String)]) -> Vec<&'static str> {
    let context_in = |path: &Path| {
        let (_, source) = sources.iter().find(|(p, _)| p == path)?;
        helpers_of(source).into_iter().find(|(name, _)| name == "context").map(|(_, body)| body)
    };
    let required = |suite: &str| {
        sources.iter().any(|(path, source)| {
            let helpers = helpers_of(source);
            let parent = path.parent().map(|dir| dir.with_extension("rs")).unwrap_or_default();
            let context = context_in(path).or_else(|| context_in(&parent)).unwrap_or_default();
            let whole = |text: &str| runs_the_whole_suite(text, suite, &context);
            tests_of(source).iter().filter(|(_, ignored, _)| !ignored).any(|(_, _, body)| {
                body.match_indices("\n    assert!(").any(|(at, assert)| {
                    let (before, rest) = (&body[..at], &body[at + assert.len()..]);
                    let Some((report, after)) = rest.split_once(".passed()") else { return false };
                    let Some((_, bound)) = before.rsplit_once(&format!("\n    let {report} = ")) else { return false };
                    // The whole of `before` holds what the variables of the call are bound to.
                    let end = before.len() - bound.len() + bound.find(';').unwrap_or(bound.len());
                    let statement = &before[before.len() - bound.len()..end];
                    let made_here = statement.contains(&format!("{suite}(&")) && whole(&before[..end]);
                    let made_by_a_helper = helpers.iter().any(|(name, text)| calls(statement, name) && whole(text));
                    after.starts_with([',', ')']) && !before.contains("return") && (made_here || made_by_a_helper)
                })
            })
        })
    };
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
    let sources: Vec<(PathBuf, String)> = files.iter().map(|f| (f.clone(), read(f))).collect();
    assert_eq!(suites_nobody_requires(&sources), Vec::<&str>::new(), "no test that runs requires these suites to pass, at Scale::Fast");
}

// @spec NC-GYM-CARD-PROOF-412
#[test]
fn a_suite_is_reported_as_not_run_unless_a_running_test_requires_the_whole_of_it_to_pass_at_the_scale_fast() {
    let missing = |source: &str| suites_nobody_requires(&[("tests/a.rs".into(), source.to_owned())]).contains(&"sim");
    let report = "\nfn fast_report() -> &'static SuiteReport {\n    REPORT.get_or_init(|| sim(&context(\"suite\", Scale::Fast)).unwrap())\n}\n";
    let with_scale = "\nfn context(name: &str, scale: Scale) -> SuiteContext {\n    SuiteContext { scale, scratch: scratch(name), case: None }\n}\n";
    let with_case = "\nfn context(name: &str, case: Option<&str>) -> SuiteContext {\n    SuiteContext { scale: Scale::Fast, scratch: scratch(name), case: case.map(str::to_owned) }\n}\n";
    let helped = "\n#[test]\nfn it_passes() {\n    let report = fast_report();\n    assert!(report.passed());\n}\n";
    let direct = |context: &str| format!("\n#[test]\nfn it_passes() {{\n    let context = {context};\n    let report = sim(&context).unwrap();\n    assert!(report.passed(), \"{{}}\", report.render());\n}}\n");
    let in_full = "SuiteContext { scale: Scale::Fast, scratch: scratch(\"suite\"), case: None }";
    let (by_helper, by_scale, by_case) = (format!("{with_scale}{report}{helped}"), with_scale.to_owned() + &direct("context(\"suite\", Scale::Fast)"), with_case.to_owned() + &direct("context(\"suite\", None)"));
    // The forms the tests of the suites have.
    for source in [&by_helper, &by_scale, &by_case, &direct(in_full), &by_scale.replace("sim(&context)", "sim(&context(\"suite\", Scale::Fast))")] {
        assert!(!missing(source), "{source}");
    }
    // `context` in the file above.
    let module = [("tests/a.rs".into(), with_scale.to_owned()), ("tests/a/b.rs".into(), format!("{report}{helped}"))];
    assert!(!suites_nobody_requires(&module).contains(&"sim"));

    for (what, source) in [
        ("ignored", by_helper.replace("#[test]", "#[test]\n#[ignore = \"slow\"]")),
        ("ignored before it is a test", by_helper.replace("#[test]", "#[ignore]\n#[test]")),
        ("ignored on a condition", by_helper.replace("#[test]", "#[test]\n#[cfg_attr(debug_assertions, ignore)]")),
        ("not required to pass", by_helper.replace("assert!(report.passed())", "drop(report)")),
        ("required to fail", by_helper.replace("report.passed()", "!report.passed()")),
        ("required to fail, called in the test", by_scale.replace("report.passed()", "!report.passed()")),
        ("required to pass or something else", by_scale.replace("report.passed(),", "report.passed() || report.cases_failed == 1,")),
        ("required under a condition", by_helper.replace("    assert!(report.passed());", "    if slow() {\n        assert!(report.passed());\n    }")),
        ("left before", by_helper.replace("    let report", "    if slow() {\n        return;\n    }\n    let report")),
        ("another report required to pass", by_scale.replace("    assert!(", "    let report = other();\n    assert!(")),
        ("another scale", by_helper.replace("Fast", "Release")),
        ("another scale in full", direct(in_full).replace("Fast", "Release")),
        ("one case in full", direct(&in_full.replace("None", "Some(\"c\".to_owned())"))),
        ("one case in a variable", direct(&in_full.replace("case: None", "case"))),
        ("one case through the function", by_case.replace("None)", "Some(\"c\"))")),
        ("one case through the function, in a variable", by_case.replace("None)", "wanted)")),
        ("one case through the function, in the call", by_case.replace("sim(&context)", "sim(&context(\"one\", Some(\"c\")))")),
        ("one case over the function", by_scale.replace("sim(&context)", "sim(&SuiteContext { case: Some(\"c\".to_owned()), ..context })")),
        ("one case set afterwards", by_scale.replace("    let report", "    context.case = wanted();\n    let report")),
        ("one case from another function", by_scale.replace("= context(", "= one_case(")),
        ("not called", by_helper.replace("= fast_report", "= other")),
        ("a name that ends alike", by_helper.replace("= fast_report", "= not_fast_report")),
        ("two calls away", by_helper.replace("= fast_report", "= middle") + "\nfn middle() -> &'static SuiteReport {\n    fast_report()\n}\n"),
        ("in another test", by_helper.replace("\nfn fast_report", "\n#[test]\nfn fast_report")),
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
