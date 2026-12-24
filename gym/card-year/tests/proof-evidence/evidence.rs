// lane: proof-evidence
//! `BREAKS.md` and `RESULTS.md`: their form, and that writing one section leaves the rest alone.

use super::{commit, read, scratch, shell, workspace, write, Small, ONE_PASSED};
use nc_gym_card::proof::evidence::*;
use nc_gym_card::proof::suite::{AssertionCount, FaultCount};
use nc_gym_card::proof::{Scale, Suite, SuiteReport};
use nc_gym_card::wire::parse_date;
use std::collections::{BTreeMap, BTreeSet};
use std::path::Path;
use std::process::Command;

// ---- RESULTS.md ---------------------------------------------------------------------------------

/// A report as the suite `suite` leaves it, with two kinds of fault if it `plans` any.
fn report(suite: Suite, plans: bool) -> SuiteReport {
    let mut faults = BTreeMap::new();
    if plans {
        faults.insert("kill".to_owned(), FaultCount { planned: 30, landed: 29 });
        faults.insert("tear".to_owned(), FaultCount { planned: 12, landed: 12 });
    }
    let count = |evaluated, failed| AssertionCount { evaluated, failed, floor: 1 };
    SuiteReport {
        suite,
        scale: Scale::Release,
        cases_passed: 7,
        cases_failed: 2,
        faults,
        assertions: BTreeMap::from([("a".to_owned(), count(100, 0)), ("b".to_owned(), count(23, 2)), ("c".to_owned(), count(0, 0))]),
        lives_resumed: 0,
        lives_fresh: 0,
        failures: vec![],
        notes: vec![],
        unavailable: None,
    }
}

const DAY: &str = "2026-12-24";

fn row(suite: Suite, plans: bool) -> String {
    attack_row(parse_date(DAY).unwrap(), "0123456789ab+", "release", &report(suite, plans))
}

// @spec NC-GYM-CARD-PROOF-401, NC-GYM-CARD-PROOF-522
#[test]
fn a_row_has_the_columns_of_the_table_with_faults_and_evaluations_summed() {
    assert_eq!(row(Suite::Kills, true), "| 2026-12-24 | 0123456789ab+ | release | `card-year attack kills --scale release` | 42 | 41 | 123 | 7 | 2 |");
    let columns = |line: &str| line.matches('|').count();
    assert!(ATTACK_TABLE.lines().all(|line| columns(line) == columns(&row(Suite::Kills, true))));
}

// @spec NC-GYM-CARD-PROOF-523
#[test]
fn a_suite_that_plans_no_fault_has_dashes_for_planned_and_landed() {
    assert_eq!(row(Suite::Oracle, false), "| 2026-12-24 | 0123456789ab+ | release | `card-year attack oracle --scale release` | - | - | 123 | 7 | 2 |");
    // A suite that planned faults of which none landed has a 0.
    let mut none = report(Suite::Kills, true);
    none.faults.values_mut().for_each(|f| f.landed = 0);
    assert!(attack_row(0, "0", "debug", &none).contains("| 42 | 0 |"));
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

    // The section is there without a table.
    write(&file, "# Results\n\n## Attack runs\n\n## Measurements\n");
    append_row(&file, &first).unwrap();
    let text = read(&file);
    assert!(text.contains(&format!("{ATTACK_TABLE}\n{first}\n")) && text.find(&first) < text.find("## Measurements"), "{text}");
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

fn platform() -> Platform {
    let s = |text: &str| text.to_owned();
    Platform {
        kernel: s("6.18.0-example"),
        wsl2: true,
        cpu: s("Example CPU"),
        memory: s("26 GiB"),
        file_system: s("ext4"),
        revision: s("0123456789ab"),
        build: s("release"),
        clock: s("CLOCK_MONOTONIC_RAW"),
        lock: s("target/card-year/measure.lock"),
        max_load: s("1.00"),
        highest_load: s("0.42"),
    }
}

// @spec NC-GYM-CARD-PROOF-398
#[test]
fn the_measurements_name_the_platform_and_every_condition_they_were_made_under() {
    let text = measurements(&platform(), &[]).unwrap();
    for what in ["6.18.0-example", "WSL2", "Example CPU", "26 GiB", "ext4", "0123456789ab", "release", "CLOCK_MONOTONIC_RAW", "target/card-year/measure.lock", "1.00", "0.42"] {
        assert!(text.contains(what), "{what} is missing:\n{text}");
    }
    let native = measurements(&Platform { wsl2: false, ..platform() }, &[]).unwrap();
    assert!(native.contains("native Linux") && !native.contains("WSL2"), "{native}");
    // A condition nobody found out is not passed over in silence.
    assert!(measurements(&Platform { cpu: String::new(), ..platform() }, &[]).is_err());
}

// @spec NC-GYM-CARD-PROOF-399
#[test]
fn each_table_of_the_measurements_stands_under_the_command_that_produced_it() {
    let table = |n: u32| Table { command: format!("card-year measure --part {n}"), markdown: format!("| P{n} |\n|---|\n| {n} |\n") };
    let text = measurements(&platform(), &[table(1), table(2)]).unwrap();
    let at = |what: &str| text.find(what).unwrap_or_else(|| panic!("{what} is missing:\n{text}"));
    assert!(at("card-year measure --part 1") < at("| P1 |") && at("| P1 |") < at("card-year measure --part 2") && at("card-year measure --part 2") < at("| P2 |"));
    assert!(measurements(&platform(), &[Table { command: String::new(), ..table(1) }]).is_err());
}

// @spec NC-GYM-CARD-PROOF-398, NC-GYM-CARD-PROOF-399, NC-GYM-CARD-PROOF-400
#[test]
#[ignore = "needs lanes proof-core, proof-kill, proof-measure; hours in a debug build"]
fn the_command_measure_writes_platform_and_tables_and_keeps_the_attack_runs() {
    let dir = scratch("results-command");
    let kept = format!("## Attack runs\n\n{ATTACK_TABLE}\n{}\n", row(Suite::Kills, true));
    write(&dir.join("RESULTS.md"), &format!("## Measurements\n\nold numbers\n\n{kept}"));
    let out = Command::new(env!("CARGO_BIN_EXE_card-year")).args(["measure", "--results", "RESULTS.md", "--max-load", "99"]).current_dir(&dir).output().unwrap();
    assert!(out.status.success(), "{}", String::from_utf8_lossy(&out.stderr));
    let text = read(&dir.join("RESULTS.md"));
    let kernel = String::from_utf8(shell(&dir, "uname -r").stdout).unwrap();
    assert!(text.ends_with(&kept) && !text.contains("old numbers") && text.contains(kernel.trim()) && text.contains("card-year measure"), "{text}");
}

// @spec NC-GYM-CARD-PROOF-401
#[test]
fn a_revision_is_twelve_digits_with_a_plus_for_a_changed_tree() {
    let dir = scratch("revision");
    write(&dir.join("a"), "1");
    write(&dir.join(RESULTS), "# Results\n");
    commit(&dir);
    let head = String::from_utf8(shell(&dir, "git rev-parse HEAD").stdout).unwrap();
    assert_eq!(revision(&dir).unwrap(), head[..12]);
    // FORK: the rows `--record` writes are no change of the source.
    append_row(&dir.join(RESULTS), &row(Suite::Kills, true)).unwrap();
    assert_eq!(revision(&dir).unwrap(), head[..12]);
    write(&dir.join("new"), "not added");
    assert_eq!(revision(&dir).unwrap(), format!("{}+", &head[..12]));
    std::fs::remove_file(dir.join("new")).unwrap();
    write(&dir.join("a"), "2");
    assert_eq!(revision(&dir).unwrap(), format!("{}+", &head[..12]));
}

// @spec NC-GYM-CARD-PROOF-401, NC-GYM-CARD-PROOF-521, NC-GYM-CARD-PROOF-522
#[test]
#[ignore = "needs lanes proof-core, proof-kill, proof-measure"]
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
        let cells: Vec<&str> = found[0].split('|').map(str::trim).collect();
        assert_eq!((cells.len(), cells[8], cells[9]), (11, "0", "2"), "two mutants, both failed: {text}");
        assert!(cells[7].parse::<u64>().unwrap() > 0 && !cells[2].ends_with('+'), "{text}");
    }
}

// @spec NC-GYM-CARD-PROOF-402
#[test]
fn rerun_sh_builds_in_release_mode_and_writes_the_measurements_of_results_md() {
    let script = Path::new(env!("CARGO_MANIFEST_DIR")).join("rerun.sh");
    assert!(script.is_file(), "{} is missing", script.display());
    let dir = scratch("rerun");
    let log = dir.join("log");
    let said = format!("echo \"$(pwd) :: $0 $*\" >> '{}'\n", log.display());
    // The build is the scripted `cargo`; it leaves a `card-year` that logs as well.
    let program = dir.join("target/release/card-year");
    std::fs::create_dir_all(program.parent().unwrap()).unwrap();
    super::executable(&program, &said);
    std::fs::create_dir_all(dir.join("bin")).unwrap();
    super::executable(&dir.join("bin/cargo"), &said);
    let path = format!("{}:{}", dir.join("bin").display(), std::env::var("PATH").unwrap());
    let before = std::fs::read(workspace().join(RESULTS)).ok();
    let out = Command::new("bash").arg(&script).current_dir(&dir).env("PATH", path).env("CARGO_TARGET_DIR", dir.join("target")).output().unwrap();
    assert!(out.status.success(), "{}", String::from_utf8_lossy(&out.stderr));
    let log = read(&log);
    let lines: Vec<&str> = log.lines().collect();
    assert!(lines[0].contains("cargo ") && lines[0].contains("--release") && lines[0].contains("nc-gym-card"), "{log}");
    let measure = lines.iter().find(|l| l.contains("measure")).unwrap_or_else(|| panic!("no measuring:\n{log}"));
    assert!(measure.starts_with(&format!("{} :: ", workspace().display())) && measure.contains(&format!("--results {RESULTS}")), "{log}");
    assert_eq!(std::fs::read(workspace().join(RESULTS)).ok(), before, "the scripts of this test write nothing");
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
    for status in ["closed", "Fixed", "fixed in the probe", "not", "opened"] {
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

/// A file with an entry of the class `engine` for each of the nine behaviours.
fn nine() -> String {
    let entry = |(n, (what, attack)): (usize, &(&str, &str))| {
        let status = if *attack == "N2" { "open" } else { "mitigated" };
        format!("## B-{n:03} {what}\n\n- Class: engine\n- Status: {status}\n- Guard: engine attack {attack}\n\n")
    };
    ENGINE_BREAKS.iter().enumerate().map(entry).collect()
}

// @spec NC-GYM-CARD-PROOF-407, NC-GYM-CARD-PROOF-408
#[test]
fn a_behaviour_of_the_engine_without_an_entry_and_a_closed_entry_for_altered_sinks_are_reported() {
    assert_eq!(missing_breaks(&nine()), Vec::<String>::new());
    for (what, attack) in ENGINE_BREAKS {
        for (from, to) in [(format!("attack {attack}\n"), "attack N99\n".to_owned()), (format!("{what}\n\n- Class: engine"), format!("{what}\n\n- Class: harness"))] {
            let found = missing_breaks(&nine().replace(&from, &to));
            assert!(found.len() == 1 && found[0].contains(what), "{what}: {found:?}");
        }
    }
    for status in ["fixed", "mitigated", "not reproduced"] {
        let found = missing_breaks(&nine().replace("Status: open", &format!("Status: {status}")));
        assert!(found.len() == 1 && found[0].contains("altered committed sinks") && found[0].contains("open"), "{status}: {found:?}");
    }
}

// @spec NC-GYM-CARD-PROOF-403, NC-GYM-CARD-PROOF-404, NC-GYM-CARD-PROOF-405, NC-GYM-CARD-PROOF-406
#[test]
fn every_entry_of_breaks_md_has_its_fields_a_known_class_and_status_and_a_guard_when_fixed() {
    let text = read(&workspace().join(BREAKS));
    assert!(breaks(&text).len() >= 5, "entries are never deleted");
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
    // The committed file can be read.
    surviving_mutants(&workspace().join(BREAKS)).unwrap();
}
