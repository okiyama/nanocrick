// lane: proof-measure
//! `card-year measure` as a command, and its real runs over a small fixture (`proof-design.md` §12.3). The tests
//! judge the form of what is written and that every number was measured, never a speed.

use nc_gym_card::proof::args::{MeasureArgs, MeasuredWorld};
use nc_gym_card::proof::evidence::write_measurements;
use nc_gym_card::proof::fixtures::fixture;
use nc_gym_card::proof::measure::section::TABLES;
use nc_gym_card::proof::measure::measure_fixture;
use nc_gym_card::proof::probe::{Probe, ProbeOptions, Timing};
use nc_gym_card::proof::CommandEnd;
use nc_gym_card::run::{start, Expected, Options};
use nc_gym_card::world::{generate, Rules, WorldParams};
use std::fs::File;
use std::path::{Path, PathBuf};
use std::process::Command;

const EXE: &str = env!("CARGO_BIN_EXE_card-year");

fn scratch(name: &str) -> PathBuf {
    let d = Path::new(env!("CARGO_TARGET_TMPDIR")).join(format!("proof-measure-{name}"));
    let _ = std::fs::remove_dir_all(&d);
    std::fs::create_dir_all(&d).unwrap();
    d
}

// @spec NC-GYM-CARD-PROOF-520
#[test]
fn a_measurement_that_cannot_have_the_lock_exits_2_and_leaves_the_results_as_they_were() {
    let dir = scratch("locked");
    let (results, lock) = (dir.join("RESULTS.md"), dir.join("measure.lock"));
    std::fs::write(&results, "# before\n").unwrap();
    let held = File::create(&lock).unwrap();
    held.lock().unwrap();
    let o = Command::new(EXE)
        .args(["measure", "--results", results.to_str().unwrap(), "--lock", lock.to_str().unwrap(), "--wait", "0"])
        .current_dir(&dir)
        .output()
        .unwrap();
    assert_eq!(o.status.code(), Some(2), "{}", String::from_utf8_lossy(&o.stderr));
    assert_eq!(std::fs::read_to_string(&results).unwrap(), "# before\n");
}

// @spec NC-GYM-CARD-PROOF-385
#[test]
fn fewer_than_three_runs_exit_64_and_make_no_file() {
    let dir = scratch("few");
    let o = Command::new(EXE).args(["measure", "--results", "RESULTS.md", "--runs", "2"]).current_dir(&dir).output().unwrap();
    assert_eq!(o.status.code(), Some(64), "{}", String::from_utf8_lossy(&o.stderr));
    assert_eq!(std::fs::read_dir(&dir).unwrap().count(), 0);
}

// @spec NC-GYM-CARD-PROOF-395
#[test]
fn the_recovering_process_is_a_command_of_the_binary_that_the_usage_text_does_not_name() {
    let run = |args: &[&str]| Command::new(EXE).args(args).output().unwrap();
    let text = |bytes: &[u8]| String::from_utf8_lossy(bytes).into_owned();
    let refused = run(&["timed-life", "--dir", "nowhere"]);
    assert_eq!(refused.status.code(), Some(64));
    assert!(text(&refused.stderr).contains("--split-at"), "{}", text(&refused.stderr));
    let dir = scratch("timed-life");
    let (missing, report) = (dir.join("missing"), dir.join("report"));
    let ended = run(&["timed-life", "--dir", missing.to_str().unwrap(), "--split-at", "3", "--report", report.to_str().unwrap()]);
    assert_eq!(ended.status.code(), Some(66), "{}", text(&ended.stderr));
    assert!(!missing.exists() && !report.exists());
    assert!(!text(&run(&["help"]).stdout).contains("timed-life"));
}

// The real runs: processes, files, the probe's instants, a kill and a recovery, each with the digest of the untimed run.
// @spec NC-GYM-CARD-PROOF-383, NC-GYM-CARD-PROOF-384, NC-GYM-CARD-PROOF-389, NC-GYM-CARD-PROOF-390, NC-GYM-CARD-PROOF-391, NC-GYM-CARD-PROOF-392, NC-GYM-CARD-PROOF-393, NC-GYM-CARD-PROOF-394, NC-GYM-CARD-PROOF-395, NC-GYM-CARD-PROOF-396
#[test]
fn every_measurement_is_made_over_a_small_stream_and_written_with_its_conditions() {
    let dir = scratch("real");
    let args = MeasureArgs {
        results: dir.join("RESULTS.md"),
        world: None,
        lock: Some(dir.join("measure.lock")),
        // The test judges no speed, so any load will do.
        max_load_hundredths: Some(u32::MAX),
        wait_s: Some(0),
        runs: None,
    };
    let before = "# Results\n\nBy hand.\n\n## Attack runs\n\n| a |\n|---|\n| b |\n";
    std::fs::write(&args.results, before).unwrap();
    // Twice, so that the second section replaces the first.
    for _ in 0..2 {
        let mut out = Vec::new();
        let end = measure_fixture("short", Path::new(EXE), &dir.join("runs"), &args, &mut out).unwrap();
        assert_eq!(end, CommandEnd::default());
    }
    let text = std::fs::read_to_string(&args.results).unwrap();
    assert_eq!(text.lines().filter(|l| *l == "## Measurements").count(), 1);
    assert_eq!(text.matches("### P1").count(), 1, "old tables are left");
    // The rates depend on these two counts.
    let manifest = generate(&fixture("short").unwrap().params, &dir.join("expected")).unwrap();
    let stream = text.lines().find(|l| l.starts_with("- **Stream**")).unwrap();
    assert!(stream.contains(&format!("{} authorizations", manifest.world.requests)), "{stream}");
    assert!(stream.contains(&format!("{} records", manifest.records.total)), "{stream}");
    let mut cpu = 0;
    for table in TABLES {
        for (key, label, _) in table.rows {
            let row = text.lines().find(|l| l.starts_with(&format!("| {label} |"))).unwrap_or_else(|| panic!("no row {label}"));
            let cells: Vec<&str> = row.trim_matches('|').split('|').map(str::trim).collect();
            let digits = |cell: &str| cell.replace('.', "").parse::<u64>().unwrap();
            let (median, min, max) = (digits(cells[2]), digits(cells[3]), digits(cells[4]));
            assert!(min <= median && median <= max, "{row}");
            // The kernel counts CPU time in ticks of 10 ms, and a small run may use less of one kind.
            assert!(max > 0 || key.starts_with("cpu_"), "{row}");
            cpu += if key.starts_with("cpu_") { max } else { 0 };
            assert_eq!(cells[5], "3");
        }
    }
    assert!(!text.contains("Rules version"), "{text}");
    // A program built by `cargo test` carries no revision unless the build was given one.
    let revision = text.lines().find(|l| l.starts_with("- **Revision**")).unwrap();
    assert_eq!(revision.contains("not compiled into the program measured"), option_env!("CARD_YEAR_REVISION").is_none(), "{revision}");
    assert!(cpu > 0, "the CPU time was never read");
    assert!(text.contains(if cfg!(debug_assertions) { "debug build" } else { "release build" }));
}

// Rules version 2 end to end, over the small world that has payments in the place of the year. `did_all_the_work`, the
// digest in the last line of the run and the pairing of legs and answers all have to hold for it.
// @spec NC-GYM-CARD-PROOF-642, NC-GYM-CARD-PROOF-671, NC-GYM-CARD-PROOF-672, NC-GYM-CARD-PROOF-673
#[test]
fn a_stream_with_payments_is_measured_into_the_section_of_the_year_and_its_rules_version_is_written() {
    let dir = scratch("payments");
    let args = MeasureArgs {
        results: dir.join("RESULTS.md"),
        world: Some(MeasuredWorld::Year),
        lock: Some(dir.join("measure.lock")),
        max_load_hundredths: Some(u32::MAX),
        wait_s: Some(0),
        runs: Some(1),
    };
    let before = "# Results\n\n## Measurements\n\nof the slice\n";
    std::fs::write(&args.results, before).unwrap();
    let end = measure_fixture("payments", Path::new(EXE), &dir.join("runs"), &args, &mut Vec::new()).unwrap();
    assert_eq!(end, CommandEnd::default());
    let text = std::fs::read_to_string(&args.results).unwrap();
    let (slice, year) = text.split_once("\n## Measurements, year\n").unwrap();
    assert_eq!(slice, before);
    assert_eq!(year.lines().filter(|l| *l == "- **Rules version**: 2").count(), 1, "{year}");
    for (_, label, _) in TABLES.iter().flat_map(|t| t.rows) {
        assert!(year.lines().any(|l| l.starts_with(&format!("| {label} |")) && l.ends_with("| 1 |")), "no row {label}");
    }
}

// The figures of `RESULTS.md` on the look at every approval: `year` at version 3, whose steps do not look, and at version 4,
// in turn. They are printed and not judged; what is judged is that both runs made the same steps.
#[test]
#[ignore = "takes long; run with --release"]
fn scale_long_the_settlement_steps_of_the_year_are_timed_without_and_with_the_look_at_every_approval() {
    const DAY_NS: u64 = 86_400_000_000_000;
    let load = || std::fs::read_to_string("/proc/loadavg").unwrap().split(' ').next().unwrap().to_owned();
    let dir = scratch("look");
    let streams = [3, 4].map(|version| {
        let stream = dir.join(format!("year-{version}"));
        (version, generate(&WorldParams { rules: Rules::of(version), ..WorldParams::year() }, &stream).unwrap(), stream)
    });
    println!("version round | first step us | each that closes a day: steps, median us, maximum us, sum us | other: steps, median us, sum us | sum of the commits us | load");
    for round in 1..=3 {
        let steps = streams.each_ref().map(|(version, manifest, stream)| {
            let run = dir.join("run");
            std::fs::create_dir(&run).unwrap();
            for file in ["ingress.bin", "ingress.manifest"] {
                std::fs::hard_link(stream.join(file), run.join(file)).unwrap();
            }
            let before = load();
            let mut probe = Probe::new(&run, manifest, ProbeOptions { timed: true, ..ProbeOptions::default() }).unwrap();
            start(&run, &Options::default(), &Expected::default(), &mut probe).unwrap();
            let (mut midnight, mut other, mut opened, mut commits) = (vec![], vec![], 0, 0);
            for timing in probe.observed().timings {
                match timing {
                    // `year` has a TICK at every midnight. Each of them but the first closes a day, and no other step does.
                    Timing::Settled { timestamp_ns, took_ns } => if timestamp_ns % DAY_NS == 0 { &mut midnight } else { &mut other }.push(took_ns),
                    Timing::CommitOpened { ns } => opened = ns,
                    Timing::CommitClosed { ns } => commits += ns - opened,
                    _ => {}
                }
            }
            drop(probe);
            std::fs::remove_dir_all(&run).unwrap();
            let first = midnight.remove(0);
            midnight.sort_unstable();
            other.sort_unstable();
            let sum = |steps: &[u64]| steps.iter().sum::<u64>() / 1_000;
            println!(
                "{version} {round} | {} | {}, {}, {}, {} | {}, {}, {} | {} | {before} to {}",
                first / 1_000,
                midnight.len(), midnight[midnight.len() / 2] / 1_000, midnight[midnight.len() - 1] / 1_000, sum(&midnight),
                other.len(), other[other.len() / 2] / 1_000, sum(&other), commits / 1_000, load(),
            );
            (midnight.len(), other.len())
        });
        assert_eq!(steps[0], steps[1]);
        assert_eq!(steps[0].0, 366);
    }
    std::fs::remove_dir_all(&dir).unwrap();
}

// The text of this lane and the function of the other fit together.
// @spec NC-GYM-CARD-PROOF-398, NC-GYM-CARD-PROOF-399, NC-GYM-CARD-PROOF-400
#[test]
fn a_section_written_twice_stands_once_and_every_other_byte_is_as_it_was() {
    let dir = scratch("twice");
    let results = dir.join("RESULTS.md");
    let (head, tail) = ("# Results\n\nBy hand.\n\n", "## Attack runs\n\n| a |\n|---|\n| b |\n");
    std::fs::write(&results, format!("{head}## Measurements\n\nold\n\n{tail}")).unwrap();
    let body = |n: u32| format!("- **Platform**: {n}\n\n### P1: throughput\n\n| {n} |\n");
    for n in [1, 2] {
        write_measurements(&results, &body(n)).unwrap();
    }
    let text = std::fs::read_to_string(&results).unwrap();
    assert_eq!(text.lines().filter(|l| *l == "## Measurements").count(), 1);
    assert!(text.starts_with(head) && text.ends_with(tail), "{text}");
    assert!(text.contains(body(2).trim_end()) && !text.contains(": 1\n") && !text.contains("old"), "{text}");
}
