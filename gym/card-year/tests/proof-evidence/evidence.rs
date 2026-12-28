// lane: proof-evidence
//! `BREAKS.md` and `RESULTS.md`: their form, and that writing one section leaves the rest alone.

use super::{commit, read, scratch, shell, workspace, write, Small, ONE_PASSED};
use nc_gym_card::proof::evidence::*;
use nc_gym_card::proof::mutants::{parse, LIST};
use nc_gym_card::proof::suite::{AssertionCount, FaultCount};
use nc_gym_card::proof::{Scale, Suite, SuiteReport};
use nc_gym_card::wire::parse_date;
use std::collections::BTreeSet;
use std::path::{Path, PathBuf};
use std::process::Command;

// ---- RESULTS.md ---------------------------------------------------------------------------------

/// A report with two kinds of fault if it `plans` any, three assertions and nine cases of which none failed.
fn report(suite: Suite, plans: bool) -> SuiteReport {
    let mut report = SuiteReport::new(suite, Scale::Release);
    if plans {
        report.faults.insert("kill".to_owned(), FaultCount { planned: 30, landed: 30 });
        report.faults.insert("tear".to_owned(), FaultCount { planned: 12, landed: 12 });
    }
    for (name, evaluated) in [("a", 100), ("b", 23)] {
        report.assertions.insert(name.to_owned(), AssertionCount { evaluated, failed: 0, floor: 1 });
    }
    report.cases_passed = 9;
    report
}

const DAY: &str = "2026-12-24";

fn row(suite: Suite, plans: bool) -> String {
    let row = Row { suite, scale: Scale::Release, faults: plans.then_some((42, 41)), evaluated: 123, passed: 7, failed: 2, reason: Some("2 cases failed".into()) };
    row.line(parse_date(DAY).unwrap(), "0123456789ab+", "release")
}

// @spec NC-GYM-CARD-PROOF-401
#[test]
fn a_row_has_the_columns_of_the_table_and_ends_with_the_verdict_of_the_suite() {
    assert_eq!(row(Suite::Kills, true), "| 2026-12-24 | 0123456789ab+ | release | `card-year attack kills --scale release` | 42 | 41 | 123 | 7 | 2 | FAIL: 2 cases failed |");
    let passed = Row { suite: Suite::Sim, scale: Scale::Long, faults: Some((1, 1)), evaluated: 1, passed: 1, failed: 0, reason: None };
    assert!(passed.line(0, "0", "debug").ends_with("| 1 | 1 | 1 | 1 | 0 | pass |"));
    // A reason cannot break the table.
    let odd = Row { reason: Some("a | b\nc".into()), ..passed }.line(0, "0", "debug");
    let columns = |line: &str| line.matches('|').count() - line.matches("\\|").count();
    assert!(ATTACK_TABLE.lines().all(|line| columns(line) == 11) && columns(&odd) == 11 && !odd.contains('\n'), "{odd}");
}

// @spec NC-GYM-CARD-PROOF-523
#[test]
fn a_suite_that_plans_no_fault_has_dashes_for_planned_and_landed() {
    assert_eq!(row(Suite::Oracle, false), "| 2026-12-24 | 0123456789ab+ | release | `card-year attack oracle --scale release` | - | - | 123 | 7 | 2 | FAIL: 2 cases failed |");
}

// @spec NC-GYM-CARD-PROOF-522, NC-GYM-CARD-PROOF-523
#[test]
fn the_row_of_a_report_sums_its_faults_and_its_evaluations() {
    let found = Row::of(&report(Suite::Kills, true));
    assert_eq!((found.faults, found.evaluated, found.passed, found.failed), (Some((42, 42)), 123, 9, 0));
    assert_eq!(Row::of(&report(Suite::Oracle, false)).faults, None);
    // A suite that planned faults of which none landed has a 0.
    let mut none = report(Suite::Kills, true);
    none.faults.values_mut().for_each(|f| f.landed = 0);
    assert_eq!(Row::of(&none).faults, Some((42, 0)));
}

// Each of these has no failed case, so `Failed` alone would read as a pass.
// @spec NC-GYM-CARD-PROOF-401
#[test]
fn a_suite_that_fails_as_a_whole_or_could_not_run_never_reads_as_a_pass() {
    let of = |change: fn(&mut SuiteReport)| {
        let mut report = report(Suite::Mutants, true);
        change(&mut report);
        Row::of(&report).reason
    };
    assert_eq!(of(|_| ()), None);
    let cases: [(fn(&mut SuiteReport), &str); 6] = [
        (|r| r.assertions.get_mut("b").unwrap().floor = 24, "b"),
        (|r| r.faults.get_mut("tear").unwrap().landed = 11, "tear"),
        (|r| r.failures.push("the unmutated copy fails: x".into()), "the unmutated copy fails"),
        (|r| r.unavailable = Some("cargo cannot be started".into()), "cargo cannot be started"),
        (|r| r.cases_passed = 0, "no case"),
        (|r| r.cases_failed = 3, "3 cases failed"),
    ];
    for (change, word) in cases {
        let reason = of(change).unwrap_or_else(|| panic!("a pass, in spite of: {word}"));
        assert!(reason.contains(word) && reason.chars().count() <= 100, "{word}: {reason}");
    }
}

// @spec NC-GYM-CARD-PROOF-401, NC-GYM-CARD-PROOF-521
#[test]
fn a_row_goes_below_the_last_one_and_the_file_and_the_section_are_made_when_missing() {
    let file = scratch("results-append").join("RESULTS.md");
    let (first, second) = (row(Suite::Kills, true), row(Suite::Oracle, false));
    append_row(&file, &first).unwrap();
    append_row(&file, &second).unwrap();
    let text = read(&file);
    assert!(text.contains(&format!("\n## Attack runs\n\n{ATTACK_TABLE}\n{first}\n{second}\n")), "{text}");

    // The section is missing.
    let kept = "# Results\n\n## Measurements\n\nnumbers";
    write(&file, kept);
    append_row(&file, &first).unwrap();
    let text = read(&file);
    assert!(text.starts_with(kept) && text.contains(&format!("\n## Attack runs\n\n{ATTACK_TABLE}\n{first}\n")), "{text}");

    // The section is there, in the middle, with text around its table.
    let (before, after) = (format!("# Results\n\n## Attack runs\n\nRead this first.\n\n{ATTACK_TABLE}\n{first}\n"), "\nA remark.\n\n## Measurements\n\n| a |\n");
    write(&file, &format!("{before}{after}"));
    append_row(&file, &second).unwrap();
    assert_eq!(read(&file), format!("{before}{second}\n{after}"));

    // A heading inside a code fence is none, and the table of another section is not this one's.
    let fence = format!("# Results\n\n```\n## Attack runs\n\n{ATTACK_TABLE}\n```\n\n");
    let other = "## Other\n\n| x |\n|---|\n| y |\n";
    write(&file, &format!("{fence}## Attack runs\n\n{other}"));
    append_row(&file, &first).unwrap();
    let text = read(&file);
    assert!(text.starts_with(&fence) && text.ends_with(other), "{text}");
    assert!(text[fence.len()..text.len() - other.len()].contains(&format!("{ATTACK_TABLE}\n{first}\n")), "{text}");

    // The section is there without a table.
    write(&file, "# Results\n\n## Attack runs\n\n## Measurements\n");
    append_row(&file, &first).unwrap();
    let text = read(&file);
    assert!(text.contains(&format!("{ATTACK_TABLE}\n{first}\n")) && text.find(&first) < text.find("## Measurements"), "{text}");
}

// The old file stays whole under its name until the new one is: a second name of it still has the old text.
// @spec NC-GYM-CARD-PROOF-400, NC-GYM-CARD-PROOF-401
#[test]
fn an_interrupted_write_cannot_lose_the_file() {
    let dir = scratch("results-atomic");
    let (file, old) = (dir.join("RESULTS.md"), dir.join("old"));
    write(&file, "# Results\n");
    let writes: [&dyn Fn(); 2] = [&|| append_row(&file, &row(Suite::Kills, true)).unwrap(), &|| write_measurements(&file, "numbers\n").unwrap()];
    for write in writes {
        let _ = std::fs::remove_file(&old);
        std::fs::hard_link(&file, &old).unwrap();
        let before = read(&file);
        write();
        assert_eq!(read(&old), before);
        assert_ne!(read(&file), before);
        assert_eq!(std::fs::read_dir(&dir).unwrap().count(), 2, "no temporary file is left");
    }
}

// @spec NC-GYM-CARD-PROOF-400
#[test]
fn writing_the_measurements_replaces_their_section_and_no_other_byte() {
    let file = scratch("results-measure").join("RESULTS.md");
    // A line of code that looks like a heading ends no section; neither does a deeper heading.
    let old = "## Measurements\n\nold\n\n### P1\n\n```\n## no heading\n```\nold end\n\n";
    for (before, after) in [("# Results  \r\n\nIntro\n\n", "## Attack runs\n\n| x |\r\n\n\n## Else \n no newline at the end"), ("", "")] {
        write(&file, &format!("{before}{old}{after}"));
        write_measurements(&file, "new\n\n### P1\n").unwrap();
        let text = read(&file);
        assert!(text.starts_with(before) && text.ends_with(after), "{text:?}");
        let section = &text[before.len()..text.len() - after.len()];
        assert!(section.starts_with("## Measurements\n") && section.contains("new\n\n### P1\n") && !section.contains("old"), "{section:?}");
        // Once more with the same text changes nothing.
        write_measurements(&file, "new\n\n### P1\n").unwrap();
        assert_eq!(read(&file), text);
    }
}

// @spec NC-GYM-CARD-PROOF-521, NC-GYM-CARD-PROOF-400
#[test]
fn measurements_are_added_to_a_file_without_them_and_make_a_file_that_is_missing() {
    let file = scratch("results-new").join("RESULTS.md");
    write_measurements(&file, "numbers\n").unwrap();
    assert!(read(&file).contains("## Measurements\n") && read(&file).contains("numbers\n"));
    let kept = format!("# Results\n\n## Attack runs\n\n{ATTACK_TABLE}\n{}\n", row(Suite::Kills, true));
    write(&file, &kept);
    write_measurements(&file, "numbers\n").unwrap();
    let text = read(&file);
    // Every line that was there is there, in its order.
    let mut lines = text.lines();
    assert!(kept.lines().all(|line| lines.any(|l| l == line)), "{text}");
    assert!(text.contains("## Measurements\n") && text.contains("numbers\n"));
    // The next row still goes to the table.
    append_row(&file, &row(Suite::Oracle, false)).unwrap();
    assert!(read(&file).contains(&format!("{}\n{}\n", row(Suite::Kills, true), row(Suite::Oracle, false))));
}

// @spec NC-GYM-CARD-PROOF-400, NC-GYM-CARD-PROOF-673, NC-GYM-CARD-PROOF-521
#[test]
fn the_measurements_of_the_slice_and_of_the_year_are_two_sections_and_writing_one_keeps_the_other() {
    let file = scratch("results-year").join("RESULTS.md");
    let (slice, year) = ("## Measurements\n\nslice 1\n\n### P1\n\n", "## Measurements, year\n\nyear 1\n\n### P1\n\n");
    let runs = "## Attack runs\n\n| x |\r\nno newline at the end";
    for both in [format!("{slice}{year}"), format!("{year}{slice}")] {
        let whole = format!("# Results\n\n{both}{runs}");
        write(&file, &whole);
        write_year_measurements(&file, "year 2\n\n### P1\n").unwrap();
        assert_eq!(read(&file), whole.replace("year 1", "year 2"));
        write_measurements(&file, "slice 2\n\n### P1\n").unwrap();
        assert_eq!(read(&file), whole.replace("year 1", "year 2").replace("slice 1", "slice 2"));
    }
    // Whichever is written first, the slice stands before the year and both before the attack runs.
    let writes: [&dyn Fn(); 2] = [&|| write_measurements(&file, "of slice\n").unwrap(), &|| write_year_measurements(&file, "of year\n").unwrap()];
    let mut texts = Vec::new();
    for order in [[0_usize, 1], [1, 0]] {
        for start in ["# Results\n".to_owned(), format!("# Results\n\n{runs}")] {
            write(&file, &start);
            for i in order {
                writes[i]();
            }
            let text = read(&file);
            let at = |what: &str| text.find(what).unwrap_or_else(|| panic!("no {what:?}: {text}"));
            assert!(at("## Measurements\n\nof slice\n") < at("## Measurements, year\n\nof year\n"), "{text}");
            assert!(!start.contains(runs) || (text.ends_with(runs) && at("of year") < at("## Attack runs")), "{text}");
            texts.push(text);
        }
    }
    assert_eq!(texts[..2], texts[2..], "the order of writing shows");
}

// @spec NC-GYM-CARD-PROOF-400
#[test]
#[ignore = "run by hand: `measure` takes hours in a debug build"]
fn the_command_measure_replaces_its_section_and_keeps_the_attack_runs() {
    let dir = scratch("results-command");
    let kept = format!("## Attack runs\n\n{ATTACK_TABLE}\n{}\n", row(Suite::Kills, true));
    write(&dir.join("RESULTS.md"), &format!("## Measurements\n\nold numbers\n\n{kept}"));
    let out = Command::new(env!("CARGO_BIN_EXE_card-year")).args(["measure", "--results", "RESULTS.md", "--max-load", "99"]).current_dir(&dir).output().unwrap();
    assert!(out.status.success(), "{}", String::from_utf8_lossy(&out.stderr));
    let text = read(&dir.join("RESULTS.md"));
    assert!(text.ends_with(&kept) && !text.contains("old numbers"), "{text}");
}

// @spec NC-GYM-CARD-PROOF-401
#[test]
fn a_revision_is_twelve_digits_with_a_plus_for_a_changed_tree() {
    let dir = scratch("revision");
    write(&dir.join("a"), "1");
    write(&dir.join(RESULTS), "# Results\n");
    commit(&dir);
    let head = String::from_utf8(shell(&dir, "git rev-parse HEAD").stdout).unwrap();
    assert_eq!(revision(&dir, Path::new(RESULTS)).unwrap(), head[..12]);
    // The file being written does not count; any other results file does.
    append_row(&dir.join(RESULTS), &row(Suite::Kills, true)).unwrap();
    assert_eq!(revision(&dir, Path::new(RESULTS)).unwrap(), head[..12]);
    assert_eq!(revision(&dir, Path::new("RESULTS.md")).unwrap(), format!("{}+", &head[..12]));
    write(&dir.join("new"), "not added");
    assert_eq!(revision(&dir, Path::new(RESULTS)).unwrap(), format!("{}+", &head[..12]));
    std::fs::remove_file(dir.join("new")).unwrap();
    // Of another size: Git may take a file of the same size for unchanged when the clock has stepped back.
    write(&dir.join("a"), "22");
    assert_eq!(revision(&dir, Path::new(RESULTS)).unwrap(), format!("{}+", &head[..12]));
}

// @spec NC-GYM-CARD-PROOF-401, NC-GYM-CARD-PROOF-521, NC-GYM-CARD-PROOF-522
#[test]
fn attack_with_record_appends_one_row_per_suite_and_without_it_none() {
    let small = Small::new("record", ONE_PASSED);
    let results = small.root.join(RESULTS);
    small.card_year(&["attack", "mutants"]);
    assert!(!results.exists());
    for rows in 1..=2 {
        // Every mutant survives here: a suite that failed is recorded as well.
        let out = small.card_year(&["attack", "mutants", "--record"]);
        assert_eq!(out.status.code(), Some(1), "{}", String::from_utf8_lossy(&out.stderr));
        let text = read(&results);
        let found: Vec<&str> = text.lines().filter(|l| l.contains("`card-year attack mutants --scale release`")).collect();
        assert_eq!(found.len(), rows, "{text}");
        let cells: Vec<&str> = found[rows - 1].split('|').map(str::trim).collect();
        assert_eq!((cells.len(), cells[8], cells[9]), (12, "0", "2"), "two mutants, both failed: {text}");
        assert!(cells[7].parse::<u64>().unwrap() > 0 && !cells[2].ends_with('+') && cells[10].starts_with("FAIL"), "{text}");
    }
}

/// The script under test.
fn rerun_sh() -> PathBuf {
    let script = Path::new(env!("CARGO_MANIFEST_DIR")).join("rerun.sh");
    assert!(script.is_file(), "{} is missing", script.display());
    script
}

// The scripted `cargo` builds only where it finds nothing it built before, wherever a release of Cargo may keep that:
// the script has to give it an empty directory each time, and to run what this build left there.
// @spec NC-GYM-CARD-PROOF-402, NC-GYM-CARD-PROOF-674, NC-GYM-CARD-PROOF-791, NC-GYM-CARD-PROOF-1153
#[test]
fn rerun_sh_builds_in_release_mode_and_writes_the_measurements_of_results_md() {
    let dir = scratch("rerun");
    let log = dir.join("log");
    let said = format!("echo \"$(pwd) :: $0 $*\" >> '{}'\n", log.display());
    let cargo = format!(
        "{said}echo \"carries $CARD_YEAR_REVISION and $CARD_YEAR_COMPILER\" >> '{log}'
for dir in \"$CARGO_TARGET_DIR\" \"$CARGO_BUILD_BUILD_DIR\"; do
    [ ! -e \"$dir/any/place/built\" ] || exit 0
done
mkdir -p \"$CARGO_BUILD_BUILD_DIR/any/place\" \"$CARGO_TARGET_DIR/release\"
: > \"$CARGO_BUILD_BUILD_DIR/any/place/built\"
cp '{source}' \"$CARGO_TARGET_DIR/release/card-year\"
",
        log = log.display(),
        source = dir.join("source").display(),
    );
    std::fs::create_dir_all(dir.join("bin")).unwrap();
    super::executable(&dir.join("bin/cargo"), &cargo);
    let path = format!("{}:{}", dir.join("bin").display(), std::env::var("PATH").unwrap());
    // The user's own builds stay, and so does the directory the user has for intermediate output.
    let kept = [dir.join("target/debug/program"), dir.join("target/release/another-program")];
    kept.iter().for_each(|program| write(program, ""));
    let before = std::fs::read(workspace().join(RESULTS)).ok();
    for version in ["first", "second"] {
        super::executable(&dir.join("source"), &format!("{said}echo 'measured by the {version}' >> '{}'\n", log.display()));
        let _ = std::fs::remove_file(&log);
        let mut script = Command::new("bash");
        script.arg(rerun_sh()).current_dir(&dir).env("PATH", &path);
        script.env("CARGO_TARGET_DIR", dir.join("target")).env("CARGO_BUILD_BUILD_DIR", dir.join("intermediate"));
        let out = script.output().unwrap();
        assert!(out.status.success(), "{}", String::from_utf8_lossy(&out.stderr));
        let log = read(&log);
        let lines: Vec<&str> = log.lines().collect();
        assert!(lines[0].contains("cargo ") && lines[0].contains("--release") && lines[0].contains("nc-gym-card"), "{log}");
        let compiler = shell(&workspace(), "rustc -V").stdout;
        let carried = format!("carries {} and {}", revision(&workspace(), Path::new(RESULTS)).unwrap(), String::from_utf8(compiler).unwrap().trim());
        assert!(lines.contains(&carried.as_str()), "no {carried:?}:\n{log}");
        let measure = lines.iter().find(|l| l.contains(" measure ")).unwrap_or_else(|| panic!("no measuring:\n{log}"));
        assert!(measure.starts_with(&format!("{} :: ", workspace().display())) && measure.contains(&format!("--results {RESULTS}")), "{log}");
        assert!(lines.contains(&format!("measured by the {version}").as_str()), "the {version} build was not the one measured:\n{log}");
    }
    assert!(kept.iter().all(|program| program.exists()) && !dir.join("intermediate").exists());
    assert_eq!(std::fs::read(workspace().join(RESULTS)).ok(), before, "the scripts of this test write nothing");
}

// The real Cargo, over a workspace of two small packages: the engine changes after a build whose files are dated an
// hour ahead, as if the clock had stepped back since. The user's configuration names a directory for intermediate
// output, which the removal would not reach.
// @spec NC-GYM-CARD-PROOF-674, NC-GYM-CARD-PROOF-1153
#[test]
fn rerun_sh_measures_the_engine_as_it_is_when_every_file_time_calls_the_old_build_current() {
    let root = scratch("rerun-real").join("workspace");
    write(&root.join("Cargo.toml"), "[workspace]\nresolver = \"2\"\nmembers = [\"engine\", \"gym/card-year\"]\n");
    write(&root.join("engine/Cargo.toml"), "[package]\nname = \"engine\"\nversion = \"0.0.0\"\nedition = \"2021\"\n");
    write(
        &root.join("gym/card-year/Cargo.toml"),
        "[package]\nname = \"nc-gym-card\"\nversion = \"0.0.0\"\nedition = \"2021\"\n[[bin]]\nname = \"card-year\"\npath = \"src/main.rs\"\n[dependencies]\nengine = { path = \"../../engine\" }\n",
    );
    write(&root.join("gym/card-year/src/main.rs"), "fn main() {\n    println!(\"engine {}\", engine::VERSION);\n}\n");
    write(&root.join("gym/card-year/rerun.sh"), &read(&rerun_sh()));
    write(&root.join(".cargo/config.toml"), "[build]\nbuild-dir = \"elsewhere\"\n");
    write(&root.join(".gitignore"), "target/\n");
    commit(&root);
    for version in [1, 2] {
        write(&root.join("engine/src/lib.rs"), &format!("pub const VERSION: u8 = {version};\n"));
        let mut script = Command::new("bash");
        script.arg(root.join("gym/card-year/rerun.sh")).current_dir(&root).env_remove("CARGO_TARGET_DIR").env_remove("CARGO_BUILD_BUILD_DIR");
        let out = script.output().unwrap();
        assert!(out.status.success(), "{}", String::from_utf8_lossy(&out.stderr));
        assert_eq!(String::from_utf8_lossy(&out.stdout), format!("engine {version}\n"));
        assert!(!root.join("elsewhere").exists(), "intermediate output went where the configuration says");
        shell(&root, "find target -type f -exec touch -d '+1 hour' {} +");
    }
}

// ---- BREAKS.md ----------------------------------------------------------------------------------

const ENTRY: &str = "\
## B-007 Something broke

- Class: engine
- Status: fixed
- Claim: R1
- Found by: attack kills, 0123456789ab
- Reproduce: `card-year run --kill-at x`
- What happened: expected this,
  observed that
- Root cause: a line
- Fix: 0123456789ab
- Guard: `the_line_holds`
";
const FIELDS: [&str; 9] = ["Class", "Status", "Claim", "Found by", "Reproduce", "What happened", "Root cause", "Fix", "Guard"];

fn tests() -> BTreeSet<String> {
    BTreeSet::from(["the_line_holds".to_owned()])
}

/// Requires exactly the named entry to be reported, with every word.
fn reported(text: &str, words: &[&str]) {
    let found = check_breaks(text, &tests());
    assert!(!found.is_empty(), "nothing was reported of:\n{text}");
    assert!(found.iter().any(|l| l.contains("B-007") && words.iter().all(|w| l.contains(w))), "{words:?}: {found:?}");
}

// @spec NC-GYM-CARD-PROOF-403
#[test]
fn an_entry_without_one_of_its_nine_fields_is_reported() {
    assert_eq!(check_breaks(&format!("# Breaks\n\nIntro\n\n{ENTRY}\n## Surviving mutants\n\nNone.\n"), &tests()), Vec::<String>::new());
    let entry = &breaks(ENTRY)[0];
    assert_eq!((entry.id.as_str(), entry.title.as_str()), ("B-007", "Something broke"));
    assert_eq!(entry.fields.keys().map(String::as_str).collect::<BTreeSet<_>>(), FIELDS.into());
    assert!(entry.fields["What happened"].contains("expected this") && entry.fields["What happened"].contains("observed that"));
    for field in FIELDS {
        reported(&ENTRY.replace(&format!("- {field}:"), "- Else:"), &[field]);
        // A field that is there and says nothing.
        let line = ENTRY.lines().find(|l| l.starts_with(&format!("- {field}:"))).unwrap();
        reported(&ENTRY.replace(line, &format!("- {field}:")).replace("  observed that\n", ""), &[field]);
    }
    // The second entry is looked at as well.
    let second = ENTRY.replace("- Claim: R1\n", "");
    reported(&format!("{}\n{second}", ENTRY.replace("B-007", "B-006")), &["Claim"]);
}

// @spec NC-GYM-CARD-PROOF-405, NC-GYM-CARD-PROOF-406
#[test]
fn a_status_or_a_class_outside_its_list_is_reported() {
    for status in ["fixed", "mitigated", "open", "not reproduced", "open (a remark)"] {
        assert_eq!(check_breaks(&ENTRY.replace("Status: fixed", &format!("Status: {status}")), &tests()), Vec::<String>::new(), "{status}");
    }
    for status in ["closed", "Fixed", "fixed in the probe", "not", "opened", "open; a remark", "open (a remark) and more"] {
        reported(&ENTRY.replace("Status: fixed", &format!("Status: {status}")), &["Status"]);
    }
    for class in ["card year", "engine", "rules text", "oracle", "harness"] {
        assert_eq!(check_breaks(&ENTRY.replace("Class: engine", &format!("Class: {class}")), &tests()), Vec::<String>::new(), "{class}");
    }
    for class in ["rules", "Engine", "engines", "card-year"] {
        reported(&ENTRY.replace("Class: engine", &format!("Class: {class}")), &["Class"]);
    }
}

// @spec NC-GYM-CARD-PROOF-404
#[test]
fn a_fixed_break_without_an_existing_test_as_its_guard_is_reported() {
    for guard in ["`the_line_is_gone`", "none yet", "`the_line_holds_too`"] {
        reported(&ENTRY.replace("`the_line_holds`", guard), &["Guard"]);
        // Only `fixed` promises a guard.
        assert_eq!(check_breaks(&ENTRY.replace("`the_line_holds`", guard).replace("Status: fixed", "Status: open"), &tests()), Vec::<String>::new());
    }
    let found = workspace_tests(&workspace().join("gym/card-year")).unwrap();
    assert!(found.contains("a_fixed_break_without_an_existing_test_as_its_guard_is_reported"));
    assert!(!found.contains("reported") && !found.contains("workspace_tests"), "helpers are no tests");
}

// @spec NC-GYM-CARD-PROOF-403
#[test]
fn an_entry_left_out_or_with_a_heading_of_another_form_is_reported() {
    let file = |ids: &[&str]| -> String { ids.iter().map(|id| ENTRY.replace("B-007", id)).collect() };
    assert_eq!(check_ids(&file(&["B-001", "B-002", "B-003"])), Vec::<String>::new());
    for (ids, wrong) in [(["B-001", "B-003", "B-004"], "B-002"), (["B-001", "B-002", "B-002"], "B-002"), (["B-001", "B-2", "B-003"], "B-2"), (["B-001", "B 002", "B-003"], "B 002")] {
        let found = check_ids(&file(&ids));
        assert!(found.iter().any(|l| l.contains(wrong)), "{ids:?}: {found:?}");
    }
}

/// A file with an entry of the class `engine` for each of the ten behaviours.
fn ten() -> String {
    let entry = |(n, (what, attack)): (usize, &(&str, &str))| {
        let status = if attack.ends_with("N2") { "open" } else { "mitigated" };
        format!("## B-{n:03} {what}\n\n- Class: engine\n- Status: {status}\n- Guard: none; see\n  {attack}.\n\n")
    };
    ENGINE_BREAKS.iter().enumerate().map(entry).collect()
}

// @spec NC-GYM-CARD-PROOF-407, NC-GYM-CARD-PROOF-408
#[test]
fn a_behaviour_of_the_engine_without_an_entry_and_a_closed_entry_for_altered_sinks_are_reported() {
    assert_eq!(missing_breaks(&ten()), Vec::<String>::new());
    for (what, attack) in ENGINE_BREAKS {
        for (from, to) in [(format!("{attack}."), "engine attack N99.".to_owned()), (format!("{what}\n\n- Class: engine"), format!("{what}\n\n- Class: harness"))] {
            let found = missing_breaks(&ten().replace(&from, &to));
            assert!(found.len() == 1 && found[0].contains(what), "{what}: {found:?}");
        }
    }
    for status in ["fixed", "mitigated", "not reproduced"] {
        let found = missing_breaks(&ten().replace("Status: open", &format!("Status: {status}")));
        assert!(found.len() == 1 && found[0].contains("altered committed sinks") && found[0].contains("open"), "{status}: {found:?}");
    }
}

// @spec NC-GYM-CARD-PROOF-403, NC-GYM-CARD-PROOF-404, NC-GYM-CARD-PROOF-405, NC-GYM-CARD-PROOF-406
#[test]
fn every_entry_of_breaks_md_has_its_fields_a_known_class_and_status_and_a_guard_when_fixed() {
    let text = read(&workspace().join(BREAKS));
    assert!(breaks(&text).len() >= 11, "entries are never deleted");
    assert_eq!(check_ids(&text), Vec::<String>::new());
    assert_eq!(check_breaks(&text, &workspace_tests(&workspace()).unwrap()), Vec::<String>::new());
}

// @spec NC-GYM-CARD-PROOF-407, NC-GYM-CARD-PROOF-408
#[test]
fn breaks_md_has_an_entry_for_each_behaviour_of_the_engine_that_is_unsafe_on_its_own() {
    assert_eq!(missing_breaks(&read(&workspace().join(BREAKS))), Vec::<String>::new());
}

// @spec NC-GYM-CARD-PROOF-409
#[test]
fn the_ids_under_surviving_mutants_are_read_from_their_section_alone() {
    let file = scratch("surviving").join("BREAKS.md");
    write(&file, &format!("{ENTRY}\n- M-NOT-HERE: x\n\n## Surviving mutants\n\nText about M-NEITHER.\n\n- M-ONE: no test\n  reads it\n- `M-TWO`\n\n## Later\n\n- M-NOR-HERE\n"));
    assert_eq!(surviving_mutants(&file).unwrap(), ["M-ONE", "M-TWO"]);
    write(&file, "## Surviving mutants\n\nNone recorded: the mutant suite has not been run.\n");
    assert_eq!(surviving_mutants(&file).unwrap(), Vec::<String>::new());
}

/// The section as it stood in `BREAKS.md` when 28 mutants were listed and all of them killed.
const NO_SURVIVOR: &str = r#"## Surviving mutants

None of the suite's mutants survives. The lane's run of `card-year attack mutants` (release build, 1,241 s on a busy
machine) killed 28 of 28.

- **M-RUN-NO-IMAGE** (NC-GYM-CARD-PROOF-426): killed since `3e12d23`. It survived the first run of the suite at
  `2c4b5dd`, 21 of 22 killed: with the "no valid image" check of `gym/card-year/src/proof/run_cmd.rs` disabled, every
  test of the fast tier passed. Its named test,
  `a_run_after_which_no_image_exists_prints_no_digest_and_exits_1` in `gym/card-year/tests/proof-core/pipeline.rs`, used
  a stream that also failed its barrier count, so its exit 1 did not prove this check. The test now uses a stream on
  which the count is right and requires the exact failed checks. Run alone afterwards, the mutant was killed.

The suite holds only the mutants listed in `gym/card-year/mutants/mutants.txt`. Defects that inspectors planted by hand
and that survived are not among them:

- **Order of refusals in `gym/card-year/src/world/params.rs`** (NC-GYM-CARD-WORLD-235), planted at `84745a5`: two swaps
  passed all 266 world tests that were run. The code was right, the line had no test. Closed by `f72e913`:
  `of_two_broken_rules_the_first_in_the_order_of_the_design_decides_the_refusal` in
  `gym/card-year/tests/world-params.rs`.
- **A call with type arguments in an operator**: open, B-018.
- **Defects of the engine and the injectors that the fault suites passed**: open, B-041 to B-044.
- **A wrong prediction for the `rename`** in `attack kills`: open there, caught by `attack barriers`, B-033.
"#;

// @spec NC-GYM-CARD-PROOF-409, NC-GYM-CARD-PROOF-838
#[test]
fn a_mutant_in_bold_is_a_listed_survivor_unless_its_item_says_that_it_was_killed() {
    let file = scratch("surviving-bold").join("BREAKS.md");
    write(&file, NO_SURVIVOR);
    assert_eq!(surviving_mutants(&file).unwrap(), Vec::<String>::new());
    let alive = NO_SURVIVOR.replacen("killed since `3e12d23`. It survived", "no test notices it; other mutants were killed. It survived", 1);
    let more = "- **M-ONE**: killed\n  since yesterday.\n- **M-TWO** (NC-GYM-CARD-PROOF-426,\n  NC-GYM-CARD-PROOF-427):\n  killed since today.\n- `M-THREE`\n- M-FOUR: survives.\n";
    write(&file, &format!("{alive}{more}"));
    assert_eq!(surviving_mutants(&file).unwrap(), ["M-RUN-NO-IMAGE", "M-THREE", "M-FOUR"]);
    // The committed file names only ids of the list.
    let known: Vec<String> = parse(&read(&workspace().join(LIST))).unwrap().into_iter().map(|m| m.id).collect();
    let listed = surviving_mutants(&workspace().join(BREAKS)).unwrap();
    assert!(listed.iter().all(|id| known.contains(id)), "{listed:?}");
}

// @spec NC-GYM-CARD-PROOF-972, NC-GYM-CARD-PROOF-974
#[test]
fn rows_and_sections_written_at_the_same_time_are_all_in_the_file_afterwards() {
    let dir = scratch("writers");
    let file = dir.join("RESULTS.md");
    std::fs::write(&file, "# Results\n").unwrap();
    let row = |writer: usize, n: usize| format!("| row {writer}-{n} | {} |", if writer == 0 { "FAIL: 1 cases failed" } else { "pass" });
    std::thread::scope(|scope| {
        for writer in 0..3 {
            let (file, row) = (&file, &row);
            scope.spawn(move || (0..25).for_each(|n| append_row(file, &row(writer, n)).unwrap()));
        }
        scope.spawn(|| (0..25).for_each(|n| write_measurements(&file, &format!("numbers {n}\n")).unwrap()));
        scope.spawn(|| (0..25).for_each(|n| write_year_measurements(&file, &format!("year {n}\n")).unwrap()));
    });
    let text = std::fs::read_to_string(&file).unwrap();
    let lost: Vec<String> = (0..3).flat_map(|w| (0..25).map(move |n| (w, n))).map(|(w, n)| row(w, n)).filter(|row| !text.contains(row.as_str())).collect();
    assert!(lost.is_empty(), "lost {lost:?}");
    assert!(text.contains("## Measurements\n\nnumbers 24\n") && text.contains("## Measurements, year\n\nyear 24\n"), "{text}");
}
