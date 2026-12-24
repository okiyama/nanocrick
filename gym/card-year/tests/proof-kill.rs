// lane: proof-kill
//! Kill runs of the card year itself, through the `card-year` binary and `start` (`proof-design.md` §5).
//! The checks alone, and kill runs of a toy pipeline, are in `src/proof/{probe,life,parent,suite,kills}/tests.rs`.

use std::os::unix::fs::MetadataExt;
use std::path::{Path, PathBuf};
use std::process::{Command, Output};

const EXE: &str = env!("CARGO_BIN_EXE_card-year");

fn scratch(name: &str) -> PathBuf {
    let d = Path::new(env!("CARGO_TARGET_TMPDIR")).join(format!("proof-kill-{name}"));
    let _ = std::fs::remove_dir_all(&d);
    std::fs::create_dir_all(&d).unwrap();
    d
}

fn card_year(dir: &Path, args: &[&str]) -> Output {
    Command::new(EXE).args(args).current_dir(dir).output().unwrap()
}

fn text(o: &Output) -> String {
    format!("{}{}", String::from_utf8_lossy(&o.stdout), String::from_utf8_lossy(&o.stderr))
}

fn stdout(o: &Output) -> String {
    String::from_utf8_lossy(&o.stdout).into_owned()
}

/// A directory with the stream of a fixture in `d/`.
fn stream(name: &str, fixture: &str) -> PathBuf {
    let at = scratch(name);
    let o = card_year(&at, &["generate", "--fixture", fixture, "--dir", "d"]);
    assert_eq!(o.status.code(), Some(0), "{}", text(&o));
    at
}

fn listing(dir: &Path) -> Vec<String> {
    let mut names: Vec<String> = std::fs::read_dir(dir).unwrap().map(|e| e.unwrap().file_name().into_string().unwrap()).collect();
    names.sort();
    names
}

// @spec NC-GYM-CARD-PROOF-102, NC-GYM-CARD-PROOF-105, NC-GYM-CARD-PROOF-108, NC-GYM-CARD-PROOF-110, NC-GYM-CARD-PROOF-111, NC-GYM-CARD-PROOF-112, NC-GYM-CARD-PROOF-113, NC-GYM-CARD-PROOF-448, NC-GYM-CARD-PROOF-450, NC-GYM-CARD-PROOF-451, NC-GYM-CARD-PROOF-094
#[test]
#[ignore = "needs every lane of ops, settle, run, world, proof-core and proof-compare"]
fn a_seeded_kill_run_without_a_count_kills_25_times_and_ends_with_the_digest_of_a_plain_run() {
    for fixture in ["short", "hostile-short"] {
        let at = stream(&format!("seeded-{fixture}"), fixture);
        let before = listing(&at.join("d"));
        let o = card_year(&at, &["run", "--dir", "d", "--kill-seed", "7"]);
        assert_eq!(o.status.code(), Some(0), "{}", text(&o));
        let out = stdout(&o);
        let kills: Vec<&str> = out.lines().filter(|l| l.starts_with("--kill-at ")).collect();
        assert_eq!(kills.len(), 26, "25 kills and the finishing life:\n{out}");
        assert!(kills[..25].iter().all(|l| !l.starts_with("--kill-at finish")) && kills[25].starts_with("--kill-at finish"));
        assert!(out.lines().take(26).eq(kills.iter().copied()), "the kill list comes first");
        let after: Vec<String> = listing(&at.join("d")).into_iter().filter(|f| !before.contains(f)).collect();
        assert!(after.iter().all(|f| f == "command.lock" || f == "kill-7-25"), "{after:?}");
        let mut want: Vec<String> = (0..25).map(|j| format!("life-{j}.tsv")).chain(["digest.txt".into(), "kills.txt".into()]).collect();
        want.sort();
        assert_eq!(listing(&at.join("d/kill-7-25")), want);
        assert_eq!(std::fs::read_to_string(at.join("d/kill-7-25/digest.txt")).unwrap(), out);
        let plain = card_year(&at, &["run", "--dir", "d"]);
        assert_eq!(plain.status.code(), Some(0), "{}", text(&plain));
        assert_eq!(stdout(&plain).lines().last(), out.lines().last(), "{fixture}");
    }
}

// @spec NC-GYM-CARD-PROOF-125, NC-GYM-CARD-PROOF-129, NC-GYM-CARD-PROOF-114, NC-GYM-CARD-PROOF-107, NC-GYM-CARD-PROOF-449, NC-GYM-CARD-PROOF-452, NC-GYM-CARD-PROOF-106
#[test]
#[ignore = "needs every lane of ops, settle, run, world, proof-core and proof-compare"]
fn a_plan_that_cannot_land_exits_1_and_keeps_two_run_directories_over_one_ingress() {
    let at = stream("not-landed", "short");
    // Epoch 9999 is in no stream of eight days.
    let never = "commit:9999:0:-@3/b64/r4/v0+0,0,0x0000000000000000";
    let next = "source:1:0:-@3/b64/r4/v0+0,0,0x0000000000000000";
    for _ in 0..2 {
        let o = card_year(&at, &["run", "--dir", "d", "--kill-at", never, "--kill-at", next]);
        assert_eq!(o.status.code(), Some(1), "{}", text(&o));
        let made: Vec<String> = listing(&at.join("d")).into_iter().filter(|f| f.starts_with("kill-at-")).collect();
        assert_eq!(made.len(), 1, "the second run took the place of the first: {made:?}");
        let dir = at.join("d").join(&made[0]);
        assert!(!dir.join("left-over").exists(), "the directory was made again");
        assert!(!dir.join("life-1.tsv").exists(), "no life after the kill that did not land");
        let ino = |p: PathBuf| std::fs::metadata(p).unwrap().ino();
        for run in ["reference", "killed"] {
            assert_eq!(ino(dir.join(run).join("ingress.bin")), ino(at.join("d/ingress.bin")));
            assert_ne!(ino(dir.join(run).join("ingress.manifest")), ino(at.join("d/ingress.manifest")));
        }
        std::fs::write(dir.join("left-over"), "").unwrap();
    }
}

// @spec NC-GYM-CARD-PROOF-103, NC-GYM-CARD-PROOF-447
#[test]
#[ignore = "needs lane proof-core"]
fn no_kills_or_a_topology_flag_with_a_kill_flag_is_a_usage_error() {
    let at = scratch("usage");
    let plan = "source:1:0:-@3/b64/r4/v0+0,0,0x0000000000000000";
    for args in [
        &["--kill-seed", "1", "--kills", "0"][..],
        &["--kill-seed", "1", "--partition", "3"],
        &["--kill-seed", "1", "--batch", "7"],
        &["--kill-seed", "1", "--ring", "2"],
        &["--kill-seed", "1", "--verify-ownership"],
        &["--kill-at", plan, "--batch", "7"],
    ] {
        let o = card_year(&at, &[&["run", "--dir", "d"], args].concat());
        assert_eq!(o.status.code(), Some(64), "{args:?}: {}", text(&o));
        assert!(!at.join("d").exists());
    }
}

// @spec NC-GYM-CARD-PROOF-543, NC-GYM-CARD-PROOF-544
#[test]
#[ignore = "needs every lane of ops, settle, run, world, proof-core and proof-compare"]
fn a_life_that_stops_at_an_epoch_leaves_a_directory_that_a_plain_run_finishes() {
    // No expected value fits a run that ends early, least of all over a mutated stream; exit 0 shows that none was given.
    for fixture in ["short", "hostile-short"] {
        let at = stream(&format!("stop-{fixture}"), fixture);
        let whole = card_year(&stream(&format!("stop-whole-{fixture}"), fixture), &["run", "--dir", "d"]);
        let o = card_year(&at, &["life", "d", "--plan", "finish@3/b64/r4/v0+0,0,0x0000000000000000", "--stop-at-epoch", "2"]);
        assert_eq!(o.status.code(), Some(0), "{}", text(&o));
        let lines = std::fs::read_to_string(at.join("d/epochs.tsv")).unwrap();
        // The id of a barrier that a mutation made the host reject is not committed; the run stops at the next one.
        let ids: Vec<u64> = lines.lines().filter_map(|l| l.strip_prefix("epoch\tclosed\t0\t")?.split('\t').next()?.parse().ok()).collect();
        assert!(ids.len() < 8 && ids.last().is_some_and(|&id| id >= 2), "{lines}");
        assert!(ids[..ids.len() - 1].iter().all(|&id| id < 2), "{lines}");
        let rest = card_year(&at, &["run", "--dir", "d"]);
        assert_eq!(rest.status.code(), Some(0), "{}", text(&rest));
        assert_eq!(stdout(&rest).lines().last(), stdout(&whole).lines().last());
    }
}

// @spec NC-GYM-CARD-PROOF-145, NC-GYM-CARD-PROOF-146, NC-GYM-CARD-PROOF-147, NC-GYM-CARD-PROOF-148, NC-GYM-CARD-PROOF-149, NC-GYM-CARD-PROOF-150, NC-GYM-CARD-PROOF-459, NC-GYM-CARD-PROOF-460
#[test]
#[ignore = "needs every lane of ops, settle, run, world, proof-core, proof-matrix and proof-compare"]
fn the_suite_kills_passes_at_scale_fast_with_every_class_commit_kind_and_survivor_0_reached() {
    use nc_gym_card::proof::{kills, Scale, SuiteContext};
    let context = SuiteContext { scale: Scale::Fast, binary: EXE.into(), scratch: scratch("suite"), case: None };
    let report = kills::kills(&context).unwrap();
    println!("{}", report.render());
    assert!(report.passed(), "{}", report.render());
    assert_eq!(report.cases_passed, 2 * (3 + 1));
    let landed: u64 = report.faults.values().map(|f| f.landed).sum();
    assert_eq!(landed, 2 * (3 * 25 + 2));
}
