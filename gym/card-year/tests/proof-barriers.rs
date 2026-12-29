// lane: proof-barriers
//! The suite `barriers` over the card year itself (`proof-design.md` §5.6). What it plans, counts and demands is
//! tested over a model in `src/proof/barriers/tests.rs`.

use nc_gym_card::proof::barriers::{assertion, barriers, CardYear, Check, Images, Seen, Target};
use nc_gym_card::proof::epochs::{Epochs, LifeLine};
use nc_gym_card::proof::plan::{Cut, Kill, KillClass, KillIndex, Plan, PlanTopology, Tail};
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
// @spec NC-GYM-CARD-PROOF-780, NC-GYM-CARD-PROOF-781, NC-GYM-CARD-PROOF-782, NC-GYM-CARD-PROOF-783, NC-GYM-CARD-PROOF-784, NC-GYM-CARD-PROOF-785, NC-GYM-CARD-PROOF-786
#[test]
fn the_suite_barriers_passes_at_scale_fast_and_every_planned_kill_landed() {
    let report = barriers(&context("suite", None)).unwrap();
    let text = report.render();
    println!("{text}");
    assert!(report.passed(), "{text}");
    let planned: u64 = report.faults.values().map(|f| f.planned).sum();
    let landed: u64 = report.faults.values().map(|f| f.landed).sum();
    assert_eq!(planned, landed);
    // In `short` every interval dirties every page, so every kind makes 11 calls, and a creation, a replacement and a commit from the cache write 3, 3 and 4
    // times, the header included. Whole kills with the one past the end, torn body writes, torn headers; two kills for each.
    let (creation, replacement, cached) = (12 + 6 + 20, 12 + 6 + 20, 12 + 9 + 20);
    assert!(landed >= 2 * (2 * creation + 4 * (replacement + cached)) + 3, "{landed}\n{text}");
    // The epochs of `short` that the scale asks for; its first statements are in epoch 6.
    assert!(report.notes.iter().any(|n| n.contains("short") && n.contains("1, 2, 3, 6, 9")), "{:?}", report.notes);
    // The first with dead letters before it and in it.
    assert!(report.notes.iter().any(|n| n == "hostile-short: epochs 4"), "{:?}", report.notes);
    assert!(report.lives_fresh > 0 && report.lives_resumed > report.lives_fresh);
}

// @spec NC-GYM-CARD-PROOF-464
#[test]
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

/// The names of the checks that failed.
fn failed(checks: &[Check]) -> Vec<&'static str> {
    checks.iter().filter(|c| c.failure.is_some()).map(|c| c.assertion).collect()
}

// @spec NC-GYM-CARD-PROOF-462, NC-GYM-CARD-PROOF-164, NC-GYM-CARD-PROOF-160
#[test]
fn each_check_of_the_card_year_fails_under_its_own_name_on_a_directory_that_deserves_it() {
    let year = CardYear::new(&context("checks", None)).unwrap();
    let facts = year.facts("short").unwrap();
    assert_eq!((facts.timeline.epochs.len(), facts.first_statement), (9, Some(6)));

    year.prepare("short", 2).unwrap();
    let dir = year.copy("short", 2, "disk").unwrap();
    let disk = |dir: &Path, survivor| year.check_disk("short", dir, survivor).unwrap();
    assert_eq!((failed(&disk(&dir, 2)), disk(&dir, 2).len()), (vec![], 3));
    assert!(failed(&disk(&dir, 1)).contains(&assertion::SURVIVOR));
    assert!(failed(&disk(&dir, 3)).contains(&assertion::SURVIVOR));
    assert_eq!(year.images(&dir).unwrap(), Images { files: 2, valid: 2 });
    let mut image = std::fs::read(dir.join("sp.b")).unwrap();
    image[5000] ^= 1;
    std::fs::write(dir.join("sp.b"), image).unwrap();
    assert!(failed(&disk(&dir, 2)).contains(&assertion::SURVIVOR), "epoch 2 is damaged");
    assert_eq!(year.images(&dir).unwrap(), Images { files: 2, valid: 1 });

    year.prepare("short", 0).unwrap();
    let empty = year.copy("short", 0, "empty").unwrap();
    assert_eq!(failed(&disk(&empty, 0)), Vec::<&str>::new());
    std::fs::write(empty.join("sp.a"), "junk").unwrap();
    assert_eq!(failed(&disk(&empty, 0)), [assertion::NO_IMAGE]);

    let line = |epoch_id, ingress| Some(LifeLine { life: 1, epoch_id, ingress });
    let next = |resumed, first: usize| {
        let seen = Seen { resumed, first_closed: Some(facts.timeline.epochs[first - 1].clone()), ..Seen::default() };
        failed(&year.check_next_life("short", 2, &seen))
    };
    let right = facts.timeline.epochs[1].ingress;
    assert_eq!(next(line(2, right), 3), Vec::<&str>::new());
    assert_eq!(next(line(0, 0), 3), [assertion::RESUMED_AT]);
    assert_eq!(next(line(2, right), 1), [assertion::FIRST_EPOCH]);

    let whole = year.copy("short", 2, "whole").unwrap();
    let finish = Plan { kill: None, topology: PlanTopology::default(), tail: Tail::default() };
    let (finished, seen) = year.finish("short", &whole, 1, &finish).unwrap();
    assert_eq!(finished.failure, None);
    // Its own lines, not those of the life that prepared the directory.
    assert_eq!((seen.resumed, seen.first_closed.map(|e| e.epoch_id)), (line(2, right), Some(3)));
    let compared = || year.compare("short", &whole).unwrap();
    assert_eq!((failed(&compared()), compared().len()), (vec![], 2));
    let (egress, epochs) = (whole.join("egress.bin"), whole.join("epochs.tsv"));
    let sound = std::fs::read(&egress).unwrap();
    let mut altered = sound.clone();
    altered[300] ^= 1;
    std::fs::write(&egress, altered).unwrap();
    assert_eq!(failed(&compared()), [assertion::DIGEST]);
    std::fs::write(&egress, sound).unwrap();
    let text = std::fs::read_to_string(&epochs).unwrap();
    let short: String = text.lines().filter(|l| !l.starts_with("epoch\tclosed\t1\t5\t")).map(|l| format!("{l}\n")).collect();
    std::fs::write(&epochs, short).unwrap();
    assert_eq!(Epochs::read(&whole).unwrap().epochs.len(), 8);
    assert_eq!(failed(&compared()), [assertion::EPOCHS]);
}

// @spec NC-GYM-CARD-PROOF-784
#[test]
fn a_torn_write_is_judged_by_the_bytes_in_the_file_and_not_by_what_the_probe_says() {
    let year = CardYear::new(&context("tears", None)).unwrap();
    year.facts("short").unwrap();
    let kill = |from: u64, call: u64, cut: u64, epoch_id: u64, name: &str| {
        year.prepare("short", from).unwrap();
        let dir = year.copy("short", from, name).unwrap();
        let kill = Kill { class: KillClass::Commit, epoch_id, index: KillIndex::At(call), cut: Cut::Bytes(cut) };
        let plan = Plan { kill: Some(kill), topology: PlanTopology::default(), tail: Tail::default() };
        year.kill("short", &dir, 1, &plan, from).unwrap()
    };
    // The header of a creation, of a replacement and of a commit from the cache: cut inside its 128 bytes and behind them.
    for (from, epoch, header) in [(1, 2, 7), (2, 3, 7), (1, 3, 9)] {
        for (cut, shows) in [(8, true), (2048, false)] {
            let (landed, seen) = kill(from, header, cut, epoch, &format!("header-{from}-{epoch}-{cut}"));
            assert_eq!((landed.failure, seen.tear_shows), (None, Some(shows)), "{from} {epoch} {cut}");
        }
    }
    // The same life, judged against an uninterrupted run whose image has other bytes before the cut, and one whose
    // image has behind the cut what a replacement has there: zeros.
    let image = Path::new(env!("CARGO_TARGET_TMPDIR")).join("proof-barriers-tears/barriers/short/reference/images/epoch-3.img");
    let sound = std::fs::read(&image).unwrap();
    let mut other = sound.clone();
    other[3] ^= 1;
    std::fs::write(&image, other).unwrap();
    let (landed, seen) = kill(2, 7, 8, 3, "other");
    assert!(landed.failure.is_some_and(|why| why.contains("neither the old nor the new")));
    assert_eq!(seen.tear_shows, None);
    let mut zeros = sound.clone();
    zeros[8..4096].fill(0);
    std::fs::write(&image, zeros).unwrap();
    let (landed, seen) = kill(2, 7, 8, 3, "zeros");
    assert_eq!((landed.failure, seen.tear_shows), (None, Some(false)));
}
