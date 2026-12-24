// lane: proof-barriers
//! The suite `barriers` over the card year itself (`proof-design.md` §5.6). What it plans, counts and demands is
//! tested over a model in `src/proof/barriers/tests.rs`.

use nc_gym_card::proof::barriers::barriers;
use nc_gym_card::proof::{Scale, SuiteContext};
use std::path::{Path, PathBuf};
use std::process::Command;

const EXE: &str = env!("CARGO_BIN_EXE_card-year");

fn scratch(name: &str) -> PathBuf {
    let dir = Path::new(env!("CARGO_TARGET_TMPDIR")).join(format!("proof-barriers-{name}"));
    let _ = std::fs::remove_dir_all(&dir);
    std::fs::create_dir_all(&dir).unwrap();
    dir
}

fn context(name: &str, case: Option<&str>) -> SuiteContext {
    SuiteContext { scale: Scale::Fast, binary: EXE.into(), scratch: scratch(name), case: case.map(str::to_string) }
}

// @spec NC-GYM-CARD-PROOF-153, NC-GYM-CARD-PROOF-154, NC-GYM-CARD-PROOF-156, NC-GYM-CARD-PROOF-157, NC-GYM-CARD-PROOF-158, NC-GYM-CARD-PROOF-159, NC-GYM-CARD-PROOF-160, NC-GYM-CARD-PROOF-164, NC-GYM-CARD-PROOF-462, NC-GYM-CARD-PROOF-463
#[test]
#[ignore = "needs lanes proof-core and proof-kill"]
fn the_suite_barriers_passes_at_scale_fast_and_every_planned_kill_landed() {
    let report = barriers(&context("suite", None)).unwrap();
    let text = report.render();
    println!("{text}");
    assert!(report.passed(), "{text}");
    let planned: u64 = report.faults.values().map(|f| f.planned).sum();
    let landed: u64 = report.faults.values().map(|f| f.landed).sum();
    assert_eq!(planned, landed);
    // With every page dirty the three kinds make 11, 13 and 11 calls and write 3, 4 and 4 times; scattered pages only
    // add to that. Whole kills with the one past the end, torn body writes, torn headers; two kills for each.
    let (creation, rewrite, cached) = (12 + 6 + 20, 14 + 9 + 20, 12 + 9 + 20);
    assert!(landed >= 2 * (2 * creation + 3 * (rewrite + cached)) + 3, "{landed}\n{text}");
    // The epochs of `short` that the scale asks for; its first statements are in epoch 6.
    assert!(report.notes.iter().any(|n| n.contains("short") && n.contains("1, 2, 3, 6, 9")), "{:?}", report.notes);
    assert!(report.lives_fresh > 0 && report.lives_resumed > report.lives_fresh);
}

// @spec NC-GYM-CARD-PROOF-464
#[test]
#[ignore = "needs lanes proof-core and proof-kill"]
fn the_killed_lives_start_from_what_a_life_that_stopped_at_the_epoch_left() {
    let context = context("prepared", Some("short-epoch3-from1-call4-whole-restore5"));
    let report = barriers(&context).unwrap();
    assert!(report.passed(), "{}", report.render());
    assert_eq!(report.faults.values().map(|f| f.landed).sum::<u64>(), 2);
    let lines = std::fs::read_to_string(context.scratch.join("barriers/short/from-1/epochs.tsv")).unwrap();
    let epochs: Vec<&str> = lines.lines().filter(|l| l.starts_with("epoch\t")).collect();
    assert_eq!(epochs.len(), 1, "{lines}");
    assert!(epochs[0].starts_with("epoch\tclosed\t0\t1\t"), "{lines}");
}

// @spec NC-GYM-CARD-PROOF-462
#[test]
#[ignore = "needs lanes proof-core and proof-kill"]
fn a_case_runs_from_the_command_line_and_an_unknown_one_is_a_usage_error() {
    let at = scratch("command");
    let attack = |case: &str| {
        let o = Command::new(EXE).args(["attack", "barriers", "--scale", "fast", "--case", case]).current_dir(&at).output().unwrap();
        (o.status.code(), format!("{}{}", String::from_utf8_lossy(&o.stdout), String::from_utf8_lossy(&o.stderr)))
    };
    let (code, text) = attack("short-epoch1-from0-call9-whole-restore3");
    assert_eq!(code, Some(0), "{text}");
    assert_eq!(attack("short-epoch1-from0").0, Some(64));
}
