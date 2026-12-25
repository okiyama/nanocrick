// lane: fix-life
//! Watching a life and waiting for locks, on shell scripts and hand-made directories.

use super::super::super::common::code;
use super::super::{lock_file, DirOps, LIFE_LOCK};
use super::*;
use std::path::PathBuf;

fn scratch(name: &str) -> PathBuf {
    let dir = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../target/tmp").join(format!("process-{name}"));
    let _ = std::fs::remove_dir_all(&dir);
    std::fs::create_dir_all(&dir).unwrap();
    dir
}

fn life(dir: &Path, script: &str, limit: u64) -> (Ended, String) {
    let mut command = Command::new("sh");
    command.args(["-c", script]).current_dir(dir);
    run_life(&mut command, dir, Duration::from_secs(limit)).unwrap()
}

// @spec NC-GYM-CARD-PROOF-970, NC-GYM-CARD-PROOF-978
#[test]
fn a_life_that_runs_far_past_its_limit_is_left_alone_while_a_file_below_its_directory_changes() {
    let dir = scratch("slow");
    std::fs::create_dir(dir.join("images")).unwrap();
    let grows = "for i in 1 2 3 4 5 6 7 8 9 10 11 12; do echo x >> images/f; sleep 1; done; exit 3";
    assert_eq!(life(&dir, grows, 6), (Ended::Exit(3), String::new()));
}

// @spec NC-GYM-CARD-PROOF-115, NC-GYM-CARD-PROOF-971
#[test]
fn a_life_that_stands_still_is_killed_and_the_message_names_the_limit_and_the_directory() {
    let dir = scratch("still");
    let (ended, said) = life(&dir, "echo at work >&2; while :; do sleep 1; done", 2);
    assert_eq!(ended, Ended::TimedOut);
    assert!(said.contains("at work") && said.contains("no file") && said.contains("2 s") && said.contains(dir.to_str().unwrap()), "{said:?}");
}

// @spec NC-GYM-CARD-PROOF-966
#[test]
fn the_lock_of_a_life_is_held_while_it_runs_and_free_once_it_was_waited_for() {
    let dir = scratch("life-lock");
    let held = || lock_file(&dir.join(LIFE_LOCK)).unwrap().is_none();
    std::thread::scope(|scope| {
        // The child takes no lock itself and does not look at its input.
        let running = scope.spawn(|| life(&dir, "echo > begun; while [ ! -e go ]; do sleep 0.05; done", 60));
        while !dir.join("begun").exists() {
            std::thread::sleep(Duration::from_millis(5));
        }
        let during = held();
        std::fs::write(dir.join("go"), "").unwrap();
        assert_eq!(running.join().unwrap().0, Ended::Exit(0));
        assert!(during, "nobody held life.lock");
    });
    assert!(!held());
}

// @spec NC-GYM-CARD-PROOF-966, NC-GYM-CARD-PROOF-967
#[test]
fn a_life_whose_parent_lets_go_without_waiting_keeps_its_lock_and_sees_the_end_of_its_input() {
    let dir = scratch("let-go");
    let mut command = Command::new("sh");
    command.args(["-c", "cat; echo > input-ended; while [ ! -e go ]; do sleep 0.05; done"]).current_dir(&dir);
    drop(start_life(&mut command, &dir, &mut Waiting::new(Duration::ZERO)).unwrap());
    drop(command);
    while !dir.join("input-ended").exists() {
        std::thread::sleep(Duration::from_millis(5));
    }
    let held = lock_file(&dir.join(LIFE_LOCK)).unwrap().is_none();
    std::fs::write(dir.join("go"), "").unwrap();
    assert!(held, "the lock went with the parent's handle");
}

// @spec NC-GYM-CARD-PROOF-106, NC-GYM-CARD-PROOF-965
#[test]
fn every_lock_file_at_any_depth_is_waited_for_and_then_held() {
    for name in [LIFE_LOCK, "lock", "command.lock"] {
        let root = scratch(&format!("below-{name}"));
        let dir = root.join("killed/kill-7-25/killed");
        std::fs::create_dir_all(&dir).unwrap();
        std::fs::write(root.join("command.lock"), "").unwrap();
        let worker = lock_file(&dir.join(name)).unwrap().unwrap();
        let refused = lock_below(&root, &mut Waiting::new(Duration::from_millis(200))).map(|held| held.len());
        let Err(e) = refused else { panic!("{name}: took {refused:?}") };
        assert_eq!((e.exit, e.code), (75, Some(code::LOCKED)));
        assert!(e.message.contains(dir.to_str().unwrap()), "{e}");
        assert!(lock_file(&root.join("command.lock")).unwrap().is_some(), "a refusal lets go of what it took");
        std::thread::scope(|scope| {
            let waiting = scope.spawn(|| lock_below(&root, &mut Waiting::new(Duration::from_secs(60))).unwrap());
            std::thread::sleep(Duration::from_millis(100));
            drop(worker);
            let held = waiting.join().unwrap();
            assert_eq!(held.len(), 2);
            assert!(lock_file(&dir.join(name)).unwrap().is_none(), "{name} is held until the caller lets go");
        });
    }
}

/// Every line of the module `proof` that starts a process, but for the unit tests, with its file.
fn starts(dir: &Path, found: &mut Vec<(String, String)>) {
    for entry in std::fs::read_dir(dir).unwrap() {
        let path = entry.unwrap().path();
        let name = path.strip_prefix(Path::new(env!("CARGO_MANIFEST_DIR")).join("src/proof")).unwrap().to_str().unwrap().to_owned();
        if path.is_dir() {
            starts(&path, found);
        } else if name.ends_with(".rs") && !name.ends_with("tests.rs") {
            let text = std::fs::read_to_string(&path).unwrap();
            let starts = [".output()", ".spawn()", ".status().is_", ".status().map", ".status()?", "spawn_in_group(", "cell::run_limited"];
            let lines = text.lines().map(str::trim).filter(|line| !line.starts_with("//"));
            let other = |line: &&str| starts.iter().any(|s| line.contains(s)) || line.starts_with("use nc_conformance") && line.contains("run_limited");
            found.extend(lines.filter(other).map(|line| (name.clone(), line.to_owned())));
        }
    }
}

// A suite starts its processes with `run_limited` or `run_life` of this module, or hands on `input()` itself.
// @spec NC-GYM-CARD-PROOF-979
#[test]
fn no_suite_starts_a_process_except_through_the_functions_that_hand_on_the_lock() {
    let mut found = Vec::new();
    starts(&Path::new(env!("CARGO_MANIFEST_DIR")).join("src/proof"), &mut found);
    found.retain(|(file, line)| {
        // The command `measure` is no suite, and Git and `cargo --version` end by themselves and work in no directory of one.
        let no_suite = file.starts_with("measure/") || file == "evidence.rs" && line.contains("\"git\"");
        let asks = file == "mutants.rs" && (line.contains("rev-parse") || line.contains("--version"));
        !(no_suite || asks || file == "rundir/process.rs" || file == "probe/toy.rs" || line.contains("input()?)"))
    });
    // `kill_after` sets the input of its command three lines above.
    assert_eq!(found, [("external.rs".to_owned(), "let child = spawn_in_group(command).map_err(failed)?;".to_owned())]);
    let external = std::fs::read_to_string(Path::new(env!("CARGO_MANIFEST_DIR")).join("src/proof/external.rs")).unwrap();
    assert!(external.contains("command.stdin(input()?)"));
}

// @spec NC-GYM-CARD-PROOF-106, NC-GYM-CARD-PROOF-965
#[test]
fn a_lock_file_that_was_made_again_during_the_wait_is_waited_for_as_well() {
    let root = scratch("made-again");
    let path = root.join("command.lock");
    let first = lock_file(&path).unwrap().unwrap();
    std::thread::scope(|scope| {
        let waiting = scope.spawn(|| lock_below(&root, &mut Waiting::new(Duration::from_secs(2))).map(|held| held.len()));
        std::thread::sleep(Duration::from_millis(300));
        std::fs::remove_file(&path).unwrap();
        let _second = lock_file(&path).unwrap().unwrap();
        drop(first);
        let ended = waiting.join().unwrap();
        assert_eq!(ended.map_err(|e| e.exit), Err(75), "another holder has the file that is there");
    });
}

// @spec NC-GYM-CARD-PROOF-966
#[test]
fn a_life_is_not_even_started_while_another_process_holds_its_lock() {
    let dir = scratch("life-refused");
    let _held = lock_file(&dir.join(LIFE_LOCK)).unwrap().unwrap();
    // Starting this program fails with 74, so 75 shows that the lock came first.
    let refused = start_life(&mut Command::new("no such program"), &dir, &mut Waiting::new(Duration::ZERO)).unwrap_err();
    assert_eq!((refused.exit, refused.code), (75, Some(code::LOCKED)), "{refused}");
}

// @spec NC-GYM-CARD-PROOF-966
#[test]
fn a_life_gets_the_lock_of_the_file_that_is_there_when_the_wait_is_over() {
    let dir = scratch("life-made-again");
    let path = dir.join(LIFE_LOCK);
    let first = lock_file(&path).unwrap().unwrap();
    std::thread::scope(|scope| {
        let starting = scope.spawn(|| start_life(Command::new("sleep").arg("600"), &dir, &mut Waiting::new(Duration::from_secs(60))).unwrap());
        std::thread::sleep(Duration::from_millis(300));
        std::fs::remove_file(&path).unwrap();
        drop(first);
        let mut life = starting.join().unwrap();
        let held = path.exists() && lock_file(&path).unwrap().is_none();
        kill_group(life.child.id());
        life.child.wait().unwrap();
        assert!(held, "the life holds the lock of a file that is gone");
    });
}

/// Does something to a directory whenever it is told to remove one, and removes nothing.
struct AtRemoval<F>(F);

impl<F: FnMut(&Path)> DirOps for AtRemoval<F> {
    fn remove(&mut self, path: &Path) -> std::io::Result<()> {
        self.0(path);
        Ok(())
    }
    fn sync_dir(&mut self, _: &Path) -> std::io::Result<()> {
        Ok(())
    }
}

// @spec NC-GYM-CARD-PROOF-106, NC-GYM-CARD-PROOF-998
#[test]
fn the_locks_are_held_while_the_directory_is_judged_and_still_at_the_moment_it_is_removed() {
    let root = scratch("held-at-removal");
    let locks = [root.join("command.lock"), root.join("killed").join(LIFE_LOCK), root.join("killed/lock")];
    std::fs::create_dir(root.join("killed")).unwrap();
    locks.iter().for_each(|path| std::fs::write(path, "").unwrap());
    let all_held = || locks.iter().for_each(|path| assert!(lock_file(path).unwrap().is_none(), "{} is free", path.display()));
    let judged = std::cell::Cell::new(0);
    let mut removed = 0;
    let mut ops = AtRemoval(|path: &Path| {
        assert_eq!((path, judged.get()), (root.as_path(), 2), "removed only after a judgement that let it pass");
        removed += 1;
        all_held();
    });
    let refused = remove_held(&root, &mut Waiting::new(Duration::ZERO), |path| {
        assert_eq!(path, root);
        judged.set(1);
        all_held();
        Err(ProofError::usage("not this one"))
    }, &mut ops);
    assert!(refused.is_err());
    let pass = |_: &Path| {
        judged.set(2);
        Ok(())
    };
    remove_held(&root, &mut Waiting::new(Duration::ZERO), pass, &mut ops).unwrap();
    assert_eq!(removed, 1);
    assert!(locks.iter().all(|path| lock_file(path).unwrap().is_some()));
}

fn sh(dir: &Path, script: &str) {
    assert!(Command::new("sh").args(["-ec", script]).current_dir(dir).status().unwrap().success(), "{script}");
}

// No time passes between the looks, so only their number can count.
// @spec NC-GYM-CARD-PROOF-115, NC-GYM-CARD-PROOF-970, NC-GYM-CARD-PROOF-978
#[test]
fn the_quiet_limit_counts_looks_and_every_kind_of_change_starts_it_again() {
    let dir = scratch("looks");
    sh(&dir, "mkdir -p images/deep; echo one > images/deep/f; touch -d @1000000000 images/deep/f; echo > other");
    let mut looks = Looks::new(&dir, Duration::from_secs(3));
    let changes = [
        ("the size alone", "echo more >> images/deep/f; touch -d @1000000000 images/deep/f"),
        ("the modification time alone", "touch -d @1000000001 images/deep/f"),
        ("the inode alone", "cp images/deep/f new; touch -r images/deep/f new; mv new images/deep/f"),
        ("a file that goes away", "rm other"),
        ("a file that appears", "echo > images/other"),
    ];
    for (what, script) in changes {
        assert_eq!([looks.stands_still(), looks.stands_still()], [false; 2], "before {what}");
        sh(&dir, script);
        assert!(!looks.stands_still(), "{what} is a change");
    }
    assert_eq!([looks.stands_still(), looks.stands_still(), looks.stands_still()], [false, false, true]);
}
