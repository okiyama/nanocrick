// lane: fix-files
//! What `run` accepts, refuses and changes in its directory (`proof-design.md` §2 to §2.3): kinds of files, foreign
//! files, refusals that leave nothing behind, and files that something else changes under a run.
use crate::pipeline::*;
use crate::support::*;
use nc_gym_card::proof::rundir::{DirOps, OsDir};
use nc_gym_card::proof::{args, cli, digest, run_cmd, ProofError};
use nc_gym_card::run::{check_inputs, Begun, Options};
use std::collections::BTreeMap;
use std::os::unix::fs::{symlink, FileTypeExt};
use std::path::{Path, PathBuf};
use std::process::Command;

/// Every path below a directory with what stands there; nothing is followed and no FIFO is opened.
fn listing(dir: &Path) -> BTreeMap<PathBuf, String> {
    fn walk(root: &Path, at: &Path, into: &mut BTreeMap<PathBuf, String>) {
        for entry in std::fs::read_dir(at).unwrap() {
            let path = entry.unwrap().path();
            let kind = std::fs::symlink_metadata(&path).unwrap().file_type();
            let what = if kind.is_symlink() {
                format!("link to {}", std::fs::read_link(&path).unwrap().display())
            } else if kind.is_dir() {
                walk(root, &path, into);
                "directory".to_owned()
            } else if kind.is_fifo() {
                "fifo".to_owned()
            } else {
                hex(&sha256(&read(&path)))
            };
            into.insert(path.strip_prefix(root).unwrap().to_path_buf(), what);
        }
    }
    let mut all = BTreeMap::new();
    walk(dir, dir, &mut all);
    all
}

/// Asserts that a command is refused with this exit code and code name, names `names`, and changes and creates nothing.
fn refused(dir: &Path, line: &str, exit: i32, code: &str, names: &str, case: &str) {
    let before = listing(dir);
    let e = on_dir(dir, line);
    assert_eq!(e.code, Some(exit), "{case}, `{line}`: {e:?}");
    let last = e.last_error_line();
    assert!(last.contains(code) && last.contains(names), "{case}, `{line}`: {e:?}");
    assert_eq!(e.out, "", "{case}, `{line}`");
    assert_eq!(listing(dir), before, "{case}, `{line}`: a file was created, changed or removed");
}

/// Asserts the same for a refusal that comes after the locks, which may have added empty lock files.
fn refused_under_locks(dir: &Path, line: &str, exit: i32, code: &str, names: &str, case: &str) {
    for lock in ["lock", "command.lock"] {
        if !dir.join(lock).exists() {
            std::fs::write(dir.join(lock), b"").unwrap();
        }
    }
    refused(dir, line, exit, code, names, case);
}

/// A finished run without its lock files.
fn unlocked(name: &str) -> PathBuf {
    let dir = copy(&finished(SHORT).0, name);
    for lock in ["lock", "command.lock"] {
        let _ = std::fs::remove_file(dir.join(lock));
    }
    dir
}

// ---- refusals of the command line ----

// @spec NC-GYM-CARD-PROOF-980
#[test]
fn a_world_that_cannot_be_made_is_refused_before_a_directory_or_a_lock_file_exists() {
    let cwd = scratch("no-trace");
    for line in ["generate", "run", "run --fresh"] {
        for exists in [false, true] {
            let d = cwd.join("d");
            let _ = std::fs::remove_dir_all(&d);
            if exists {
                std::fs::create_dir(&d).unwrap();
            }
            let e = on_dir(&d, &format!("{line} --accounts 24 --approvals-per-account 1 --dir {{}}"));
            assert_eq!(e.code, Some(64), "`{line}`: {e:?}");
            assert_eq!(d.exists(), exists, "`{line}` made the directory");
            assert!(!exists || listing(&d).is_empty(), "`{line}`");
        }
    }
}

// The oracle checks the same ranges as the parameters do and beyond them refuses only a table it has no memory for:
// here 4 GiB in an address space of one.
// @spec NC-GYM-CARD-PROOF-980
#[test]
fn a_world_too_large_for_the_oracles_table_exits_70_before_a_directory_exists() {
    let cwd = scratch("no-trace-memory");
    for line in ["generate", "run", "run --fresh"] {
        let command = format!("ulimit -v 1048576; exec '{EXE}' {line} --accounts 262144 --approvals-per-account 256 --dir d");
        let o = Command::new("sh").args(["-c", &command]).current_dir(&cwd).output().unwrap();
        let said = String::from_utf8(o.stderr).unwrap();
        assert_eq!(o.status.code(), Some(70), "`{line}`: {said}");
        assert!(said.contains("the oracle refuses"), "`{line}`: {said}");
        assert!(!cwd.join("d").exists(), "`{line}` made the directory");
    }
}

// @spec NC-GYM-CARD-PROOF-981
#[test]
fn an_epoch_to_keep_that_the_new_stream_cannot_have_is_refused_before_a_directory_exists() {
    let cwd = scratch("no-trace-keep");
    for ids in ["10", "2,10", "0"] {
        for line in ["run", "run --fresh"] {
            let e = on_dir(&cwd.join("d"), &format!("{line} --fixture short --keep-images {ids} --dir {{}}"));
            assert_eq!(e.code, Some(64), "{ids}: {e:?}");
            assert!(!cwd.join("d").exists(), "{ids}");
        }
    }
    // The last epoch of the stream is one.
    let e = on_dir(&cwd.join("d"), "run --fixture short --keep-images 9 --dir {}");
    assert_eq!((e.code, e.line("kept")), (Some(0), "1 of 1 images"), "{e:?}");
}

// The ids of a mutated fixture are known only when it exists (proof-design §2).
// @spec NC-GYM-CARD-PROOF-422
#[test]
fn an_unknown_epoch_of_a_mutated_fixture_is_refused_beside_its_complete_stream() {
    let dir = scratch("keep-mutated").join("d");
    let e = on_dir(&dir, "run --fixture hostile-short --keep-images 99 --dir {}");
    assert_eq!(e.code, Some(64), "{e:?}");
    check_inputs(&dir, &Options::default()).unwrap();
    assert!(!dir.join("sp.a").exists() && !dir.join("egress.bin").exists());
}

// ---- kinds of files ----

const KINDS: [&str; 6] = ["link to the ingress", "link to a directory", "dangling link", "link to itself", "second name of the ingress", "fifo"];

/// Puts something that is no plain file at `file`.
fn put(dir: &Path, file: &str, kind: &str) {
    let path = dir.join(file);
    let _ = std::fs::remove_file(&path);
    match kind {
        "link to the ingress" => symlink(dir.join("ingress.bin"), &path).unwrap(),
        "link to a directory" => symlink(dir, &path).unwrap(),
        "dangling link" => symlink("elsewhere", &path).unwrap(),
        "link to itself" => symlink(path.file_name().unwrap(), &path).unwrap(),
        "second name of the ingress" => std::fs::hard_link(dir.join("ingress.bin"), &path).unwrap(),
        "fifo" => mkfifo(&path),
        _ => unreachable!(),
    }
}

const RESULT_FILES: [&str; 12] =
    ["epochs.tsv", "export.bin", "export.bin.tmp", "digest.txt", "digest.txt.tmp", "sp.a", "sp.b", "sp.a.tmp", "sp.b.tmp", "egress.bin", "dlq.bin", "lock"];

// @spec NC-GYM-CARD-PROOF-985
#[test]
fn a_file_that_run_writes_must_be_a_plain_file_or_nothing_is_touched() {
    for kind in KINDS {
        for file in RESULT_FILES {
            let dir = unlocked("kind");
            put(&dir, file, kind);
            refused(&dir, "run --dir {}", 65, "CARD-E-FILE-KIND", file, kind);
        }
        for line in ["run --dir {}", "run --fresh --dir {}"] {
            let dir = unlocked("kind-lock");
            put(&dir, "command.lock", kind);
            refused(&dir, line, 65, "CARD-E-FILE-KIND", "command.lock", kind);
        }
    }
}

// @spec NC-GYM-CARD-PROOF-986, NC-GYM-CARD-PROOF-985
#[test]
fn without_a_manifest_the_files_of_the_stream_to_be_made_are_judged_as_well() {
    let line = "run --fixture hostile-short --dir {}";
    for kind in KINDS {
        for file in ["ingress.bin.tmp", "ingress.manifest.tmp", "base/ingress.bin.tmp", "base/ingress.manifest.tmp", "egress.bin", "dlq.bin", "sp.a.tmp"] {
            let dir = scratch("kind-stream");
            std::fs::create_dir(dir.join("base")).unwrap();
            std::fs::write(dir.join("ingress.bin"), b"unfinished").unwrap();
            put(&dir, file, kind);
            refused(&dir, line, 65, "CARD-E-FILE-KIND", file, kind);
        }
        for file in ["base/ingress.bin", "base/ingress.manifest"] {
            if kind != "second name of the ingress" {
                let dir = scratch("kind-base");
                std::fs::create_dir(dir.join("base")).unwrap();
                put(&dir, file, kind);
                refused(&dir, line, 65, "CARD-E-FILE-KIND", file, kind);
            }
        }
    }
    let dir = scratch("kind-base-link");
    let outside = scratch("kind-base-outside");
    symlink(&outside, dir.join("base")).unwrap();
    refused(&dir, line, 65, "CARD-E-FILE-KIND", "base", "a link to a directory");
    assert!(listing(&outside).is_empty());
}

// @spec NC-GYM-CARD-PROOF-987
#[test]
fn the_directory_of_the_kept_images_and_what_run_opens_in_it_are_judged_when_it_will_be_used() {
    let outside = scratch("kind-images-outside");
    let lines = ["run --keep-images 9 --dir {}", "run --check-invariants --dir {}"];
    for line in lines {
        let dir = unlocked("kind-images");
        symlink(&outside, dir.join("images")).unwrap();
        refused(&dir, line, 65, "CARD-E-FILE-KIND", "images", "a link to a directory");
        std::fs::remove_file(dir.join("images")).unwrap();
        std::fs::write(dir.join("images"), b"a file").unwrap();
        refused(&dir, line, 65, "CARD-E-FILE-KIND", "images", "a file");
        for (file, kinds) in [("images/epoch-3.img", &KINDS[..4]), ("images/epoch-3.img", &KINDS[5..]), ("images/epoch-9.img.tmp", &KINDS[..])] {
            for kind in kinds {
                let dir = unlocked("kind-images");
                std::fs::create_dir(dir.join("images")).unwrap();
                put(&dir, file, kind);
                refused(&dir, line, 65, "CARD-E-FILE-KIND", file, kind);
            }
        }
    }
    assert!(listing(&outside).is_empty());
    // A run that keeps no image does not look there.
    let dir = unlocked("kind-images");
    symlink(&outside, dir.join("images")).unwrap();
    assert_eq!(on_dir(&dir, "run --dir {}").code, Some(0));
}

// @spec NC-GYM-CARD-PROOF-990
#[test]
fn a_directory_at_the_name_of_a_file_is_an_io_error_before_anything_is_changed() {
    let files = RESULT_FILES.into_iter().chain(["command.lock", "images/epoch-3.img", "images/epoch-3.img.tmp"]);
    for file in files {
        let dir = unlocked("directory-at-file");
        let _ = std::fs::remove_file(dir.join(file));
        std::fs::create_dir_all(dir.join(file)).unwrap();
        refused(&dir, "run --keep-images 9 --dir {}", 74, "NC-E-IO", file, "a directory");
    }
    for file in ["ingress.bin.tmp", "ingress.manifest.tmp", "base/ingress.bin", "base/ingress.manifest", "base/ingress.bin.tmp", "digest.txt"] {
        let dir = scratch("directory-at-stream");
        std::fs::create_dir_all(dir.join(file)).unwrap();
        refused(&dir, "run --fixture hostile-short --dir {}", 74, "NC-E-IO", file, "a directory");
    }
}

// @spec NC-GYM-CARD-PROOF-991
#[test]
fn usage_errors_come_before_kinds_kinds_before_locks_and_locks_before_what_the_directory_holds() {
    let dir = unlocked("order");
    put(&dir, "digest.txt", "dangling link");
    refused(&dir, "run --batch 0 --dir {}", 64, "NC-E-USAGE", "", "usage before a kind");
    std::fs::write(dir.join("command.lock"), b"").unwrap();
    let held = hold(&dir.join("command.lock"));
    refused(&dir, "run --dir {}", 65, "CARD-E-FILE-KIND", "digest.txt", "a kind before the lock");
    std::fs::remove_file(dir.join("digest.txt")).unwrap();
    lose(&dir, &["ingress.manifest"]);
    refused(&dir, "run --dir {}", 75, "CARD-E-LOCKED", "", "the lock before a lost stream");
    drop(held);
    refused(&dir, "run --dir {}", 65, "CARD-E-STREAM-LOST", "", "a lost stream");
    refused(&dir, "run --accounts 24 --approvals-per-account 1 --dir {}", 64, "", "", "a world that cannot be made before a lost stream");
    refused(&dir, "run --fixture short --keep-images 99 --dir {}", 64, "", "99", "an unknown epoch before a lost stream");
    put(&dir, "sp.b", "fifo");
    refused(&dir, "run --dir {}", 65, "CARD-E-FILE-KIND", "sp.b", "a kind before a lost stream");
}

// ---- a run without its stream ----

// @spec NC-GYM-CARD-PROOF-984
#[test]
fn no_stream_is_made_beside_anything_a_run_left() {
    for name in ["sp.a.tmp", "sp.b.tmp", "egress.bin", "dlq.bin", "export.bin", "export.bin.tmp", "digest.txt", "digest.txt.tmp", "images", "compare.tmp"] {
        for line in ["run --fixture short --dir {}", "run --fresh --fixture short --dir {}"] {
            let dir = scratch("lost");
            if ["images", "compare.tmp"].contains(&name) {
                std::fs::create_dir(dir.join(name)).unwrap();
            } else {
                std::fs::write(dir.join(name), b"").unwrap();
            }
            refused_under_locks(&dir, line, 65, "CARD-E-STREAM-LOST", name, name);
        }
    }
}

// ---- what --fresh removes ----

// @spec NC-GYM-CARD-PROOF-983, NC-GYM-CARD-PROOF-429
#[test]
fn a_fresh_run_refuses_what_no_command_of_this_program_makes_and_removes_nothing() {
    // What is made, and whether it is a directory with a file in it.
    let foreign = [
        ("images/notes.txt", false),
        ("images/epoch-1.img", true),
        ("images/epoch-007.img", false),
        ("images/epoch-0.img", false),
        ("images/epoch-.img", false),
        ("images/epoch-+1.img", false),
        ("images/epoch-1.img.tmp.tmp", false),
        ("images/epoch-99999999999999999999.img", false),
        ("images/holiday", true),
        ("compare.tmp/notes.txt", false),
        ("compare.tmp/base", true),
        ("compare.tmp/sp.a", true),
        ("compare.tmp/images/notes.txt", false),
        ("compare.tmp/images/epoch-3.img", true),
        ("digest.txt", true),
        ("sp.a.tmp", true),
        ("epochs.tsv", true),
    ];
    for (name, directory) in foreign {
        let dir = copy(&finished(SHORT).0, "foreign");
        let path = dir.join(name);
        std::fs::create_dir_all(path.parent().unwrap()).unwrap();
        let _ = std::fs::remove_file(&path);
        if directory {
            std::fs::create_dir_all(&path).unwrap();
            std::fs::write(path.join("mine"), b"mine").unwrap();
        } else {
            std::fs::write(&path, b"mine").unwrap();
        }
        refused_under_locks(&dir, "run --fresh --dir {}", 65, "CARD-E-FOREIGN-FILE", name, name);
    }
    for name in ["images", "compare.tmp"] {
        let dir = copy(&finished(SHORT).0, "foreign");
        std::fs::write(dir.join(name), b"mine").unwrap();
        refused_under_locks(&dir, "run --fresh --dir {}", 65, "CARD-E-FOREIGN-FILE", name, "a file");
        std::fs::remove_file(dir.join(name)).unwrap();
        std::fs::create_dir(dir.join(name)).unwrap();
        mkfifo(&dir.join(name).join(if name == "images" { "epoch-1.img" } else { "sp.a" }));
        refused_under_locks(&dir, "run --fresh --dir {}", 65, "CARD-E-FOREIGN-FILE", name, "a fifo inside");
    }
}

// Every name a killed `compare` or a killed `--keep-images` can leave.
// @spec NC-GYM-CARD-PROOF-995, NC-GYM-CARD-PROOF-983, NC-GYM-CARD-PROOF-058
#[test]
fn a_fresh_run_removes_every_file_that_a_killed_command_can_leave() {
    let dir = copy(&finished(SHORT).0, "own");
    for d in ["images", "compare.tmp/images"] {
        std::fs::create_dir_all(dir.join(d)).unwrap();
        for f in ["epoch-1.img", "epoch-2.img.tmp", "epoch-18446744073709551615.img"] {
            std::fs::write(dir.join(d).join(f), b"image").unwrap();
        }
    }
    let inside = ["ingress.bin", "ingress.manifest", "command.lock"];
    for f in RESULT_FILES.iter().chain(&inside) {
        std::fs::write(dir.join("compare.tmp").join(f), b"x").unwrap();
    }
    for f in ["sp.a.tmp", "sp.b.tmp", "export.bin.tmp", "digest.txt.tmp"] {
        std::fs::write(dir.join(f), b"x").unwrap();
    }
    let e = on_dir(&dir, "run --fresh --dir {}");
    assert_eq!((e.code, &e.out), (Some(0), &finished(SHORT).1.out), "{e:?}");
    let names = |d: &Path| listing(d).into_keys().collect::<Vec<_>>();
    assert_eq!(names(&dir), names(&finished(SHORT).0));
}

// @spec NC-GYM-CARD-PROOF-995
#[test]
fn a_comparison_killed_early_or_late_never_stands_in_the_way_of_a_fresh_run() {
    let dir = copy(&finished(SHORT).0, "killed-compare");
    for wait in 0..8u64 {
        let mut child = Command::new(EXE).args(["compare", dir.to_str().unwrap(), "--epochs", "all"]).stdout(std::process::Stdio::null()).stderr(std::process::Stdio::null()).spawn().unwrap();
        while !dir.join("compare.tmp").exists() && child.try_wait().unwrap().is_none() {
            std::thread::yield_now();
        }
        std::thread::sleep(std::time::Duration::from_millis(3 * wait * wait));
        let _ = child.kill();
        child.wait().unwrap();
        let e = on_dir(&dir, "run --fresh --dir {}");
        assert_eq!((e.code, &e.out), (Some(0), &finished(SHORT).1.out), "{e:?}");
        assert!(!dir.join("compare.tmp").exists());
    }
}

// @spec NC-GYM-CARD-PROOF-996
#[test]
fn a_fresh_run_removes_a_link_at_the_name_of_a_result_and_leaves_what_it_names() {
    let outside = scratch("fresh-links-outside");
    std::fs::write(outside.join("notes.txt"), b"of someone else").unwrap();
    let before = listing(&outside);
    let dir = copy(&finished(SHORT).0, "fresh-links");
    for name in RESULT_FILES.iter().filter(|f| **f != "lock") {
        let _ = std::fs::remove_file(dir.join(name));
        symlink(outside.join("notes.txt"), dir.join(name)).unwrap();
    }
    for name in ["images", "compare.tmp"] {
        symlink(&outside, dir.join(name)).unwrap();
    }
    let e = on_dir(&dir, "run --fresh --keep-images 9 --dir {}");
    assert_eq!((e.code, e.line("kept")), (Some(0), "1 of 1 images"), "{e:?}");
    assert_eq!(listing(&outside), before);
    assert!(dir.join("images").is_dir() && !dir.join("images").is_symlink());
    assert!(listing(&dir).values().all(|what| !what.starts_with("link")));
}

// ---- what a kill run and `compare` remove ----

/// Fills `at` with every file that a run directory can have, `images/` included.
fn leave_a_run(at: &Path) {
    std::fs::create_dir_all(at.join("images")).unwrap();
    for f in RESULT_FILES.iter().chain(&["ingress.bin", "ingress.manifest", "command.lock", "images/epoch-1.img", "images/epoch-2.img.tmp"]) {
        std::fs::write(at.join(f), b"x").unwrap();
    }
}

/// Puts a file, or a directory with a file in it, at `path`, whatever stood there.
fn leave_foreign(path: &Path, directory: bool) {
    std::fs::create_dir_all(path.parent().unwrap()).unwrap();
    let _ = std::fs::remove_file(path);
    let _ = std::fs::remove_dir_all(path);
    if directory {
        std::fs::create_dir(path).unwrap();
        std::fs::write(path.join("mine"), b"mine").unwrap();
    } else {
        std::fs::write(path, b"mine").unwrap();
    }
}

const KILL_RUN: &str = "run --kill-seed 1 --kills 3 --dir {}";

// @spec NC-GYM-CARD-PROOF-998
#[test]
fn a_kill_run_refuses_a_directory_with_something_no_kill_run_makes_and_removes_nothing() {
    let foreign = [
        ("holiday.jpg", false),
        ("holiday", true),
        ("life-01.tsv", false),
        ("life-.tsv", false),
        ("life-+1.tsv", false),
        ("life-1.tsv.tmp", false),
        ("life-2.tsv", true),
        ("kills.txt", true),
        ("digest.txt", true),
        ("reference", false),
        ("killed", false),
        ("reference/notes.txt", false),
        ("reference/sp.a", true),
        ("killed/base", true),
        ("killed/life.lock", true),
        ("life.lock", false),
        ("killed/images/notes.txt", false),
        ("killed/images/epoch-3.img", true),
    ];
    for (name, directory) in foreign {
        let dir = copy(&finished(SHORT).0, "foreign-kill");
        let own = dir.join("kill-1-3");
        leave_a_run(&own.join("reference"));
        leave_a_run(&own.join("killed"));
        leave_foreign(&own.join(name), directory);
        refused_under_locks(&dir, KILL_RUN, 65, "CARD-E-FOREIGN-FILE", &format!("kill-1-3/{name}"), name);
    }
    let dir = copy(&finished(SHORT).0, "foreign-kill");
    leave_foreign(&dir.join("kill-1-3"), false);
    refused_under_locks(&dir, KILL_RUN, 65, "CARD-E-FOREIGN-FILE", "kill-1-3", "a file");
    std::fs::remove_file(dir.join("kill-1-3")).unwrap();
    std::fs::create_dir(dir.join("kill-1-3")).unwrap();
    mkfifo(&dir.join("kill-1-3/kills.txt"));
    refused_under_locks(&dir, KILL_RUN, 65, "CARD-E-FOREIGN-FILE", "kills.txt", "a fifo");
}

// @spec NC-GYM-CARD-PROOF-998, NC-GYM-CARD-PROOF-107
#[test]
fn a_kill_run_removes_everything_that_an_earlier_one_can_leave_and_a_link_without_what_it_names() {
    let dir = copy(&finished(SHORT).0, "own-kill");
    let own = dir.join("kill-1-3");
    leave_a_run(&own.join("reference"));
    leave_a_run(&own.join("killed"));
    for f in ["reference/life.lock", "killed/life.lock", "kills.txt", "digest.txt", "life-0.tsv", "life-9.tsv", "life-10.tsv", "life-18446744073709551615.tsv"] {
        std::fs::write(own.join(f), b"earlier").unwrap();
    }
    let e = on_dir(&dir, KILL_RUN);
    assert_eq!(e.code, Some(0), "{e:?}");
    assert!(!own.join("life-9.tsv").exists() && !own.join("reference").exists() && !own.join("killed").exists());
    // What a passed kill run left is no obstacle either.
    let again = on_dir(&dir, KILL_RUN);
    assert_eq!((again.code, again.out), (Some(0), e.out));

    let outside = scratch("own-kill-outside");
    std::fs::write(outside.join("notes.txt"), b"of someone else").unwrap();
    let before = listing(&outside);
    for target in [outside.clone(), dir.join("nowhere")] {
        std::fs::remove_dir_all(&own).unwrap();
        symlink(&target, &own).unwrap();
        let e = on_dir(&dir, KILL_RUN);
        assert_eq!(e.code, Some(0), "{e:?}");
        assert!(!own.is_symlink() && own.join("kills.txt").exists());
    }
    assert_eq!(listing(&outside), before);
}

// @spec NC-GYM-CARD-PROOF-997
#[test]
fn compare_refuses_a_scratch_directory_with_something_no_command_makes_and_removes_nothing() {
    for (name, directory) in [("holiday.jpg", false), ("base", true), ("sp.a", true), ("images/notes.txt", false), ("images", false)] {
        for line in ["compare {}", "compare {} --epochs all"] {
            let dir = copy(&finished(SHORT).0, "foreign-compare");
            leave_foreign(&dir.join("compare.tmp").join(name), directory);
            refused(&dir, line, 65, "CARD-E-FOREIGN-FILE", &format!("compare.tmp/{name}"), name);
        }
    }
    let dir = copy(&finished(SHORT).0, "foreign-compare");
    leave_foreign(&dir.join("compare.tmp"), false);
    refused(&dir, "compare {}", 65, "CARD-E-FOREIGN-FILE", "compare.tmp", "a file");
}

// @spec NC-GYM-CARD-PROOF-733
#[test]
fn compare_removes_every_file_that_a_killed_comparison_can_leave() {
    let dir = copy(&finished(SHORT).0, "own-compare");
    leave_a_run(&dir.join("compare.tmp"));
    let e = on_dir(&dir, "compare {}");
    assert_eq!(e.code, Some(0), "{e:?}");
    assert!(!dir.join("compare.tmp").exists());
}

// ---- the results, and files changed under a run ----

type Change = Box<dyn FnMut(&Path)>;

/// Notes the calls that write results and lets a test change files at the two moments between them.
pub struct Interfering {
    calls: Vec<String>,
    after_the_run: Change,
    after_the_reading: Change,
    fail_rename: bool,
}

impl Interfering {
    pub fn new(after_the_run: impl FnMut(&Path) + 'static, after_the_reading: impl FnMut(&Path) + 'static) -> Interfering {
        Interfering { calls: vec![], after_the_run: Box::new(after_the_run), after_the_reading: Box::new(after_the_reading), fail_rename: false }
    }
}

fn name(path: &Path) -> String {
    path.file_name().unwrap().to_string_lossy().into_owned()
}

impl DirOps for Interfering {
    fn remove(&mut self, path: &Path) -> std::io::Result<()> {
        OsDir.remove(path)
    }
    fn sync_dir(&mut self, dir: &Path) -> std::io::Result<()> {
        OsDir.sync_dir(dir)
    }
    fn write(&mut self, path: &Path, bytes: &[u8]) -> std::io::Result<()> {
        self.calls.push(format!("write {}", name(path)));
        OsDir.write(path, bytes)
    }
    fn rename(&mut self, from: &Path, to: &Path) -> std::io::Result<()> {
        self.calls.push(format!("rename {} {}", name(from), name(to)));
        if self.fail_rename {
            return Err(std::io::Error::other("planned"));
        }
        OsDir.rename(from, to)
    }
    fn stream_run(&mut self, dir: &Path) {
        self.calls.push("run".into());
        (self.after_the_run)(dir);
    }
    fn results_read(&mut self, dir: &Path) {
        self.calls.push("read".into());
        (self.after_the_reading)(dir);
    }
}

/// `card-year run --dir DIR` in this process through `ops`: exit code or error, and what it printed.
fn run_through(dir: &Path, ops: &mut Interfering) -> (Result<i32, ProofError>, String) {
    let line = ["run", "--dir", dir.to_str().unwrap()].map(str::to_owned);
    let Ok(args::Command::Run(args)) = cli::parse(&line) else { panic!("{line:?}") };
    let mut out = Vec::new();
    let end = run_cmd::run_with(&args, &mut out, ops).map(|end| end.exit_code());
    (end, String::from_utf8(out).unwrap())
}

// @spec NC-GYM-CARD-PROOF-982
#[test]
fn the_digest_is_written_beside_its_file_and_then_renamed() {
    let dir = copy(stream(SHORT), "digest-order");
    std::fs::write(dir.join("digest.txt"), b"earlier").unwrap();
    // What a kill between the two calls leaves, longer than the text.
    std::fs::write(dir.join("digest.txt.tmp"), [b'x'; 9_000]).unwrap();
    std::fs::write(dir.join("export.bin.tmp"), b"left by a kill").unwrap();
    let mut ops = Interfering::new(|_| (), |_| ());
    ops.fail_rename = true;
    let (end, _) = run_through(&dir, &mut ops);
    assert_eq!(end.unwrap_err().exit, 74);
    assert_eq!(ops.calls, ["run", "read", "write digest.txt.tmp", "rename digest.txt.tmp digest.txt"]);
    assert_eq!(read(dir.join("digest.txt")), b"earlier", "a kill between the calls leaves the earlier text");
    assert_eq!(read(dir.join("digest.txt.tmp")).len(), finished(SHORT).1.out.len());
    let e = on_dir(&dir, "run --dir {}");
    assert_eq!((e.code, text(dir.join("digest.txt"))), (Some(0), e.out.clone()));
    assert!(!dir.join("digest.txt.tmp").exists() && !dir.join("export.bin.tmp").exists());
}

pub fn append(path: PathBuf, bytes: &[u8]) {
    let old = read(&path);
    std::fs::write(path, [&old[..], bytes].concat()).unwrap();
}

/// Runs a new copy of the stream under `ops` and requires the refusal, its silence and its mark; then that a plain run
/// and every reader of `epochs.tsv` refuse the directory, and that `--fresh` ends all that.
fn found(case: &str, ops: &mut Interfering, code: &str, repair: impl Fn(&Path)) {
    // Two tests come here at the same time.
    let dir = copy(stream(SHORT), &format!("changed-{}", case.replace(' ', "-")));
    std::fs::write(dir.join("digest.txt"), b"earlier").unwrap();
    let (end, out) = run_through(&dir, ops);
    let e = end.expect_err(case);
    assert_eq!((e.exit, e.code), (65, Some(code)), "{case}: {e}");
    assert_eq!((out.as_str(), &read(dir.join("digest.txt"))[..]), ("", &b"earlier"[..]), "{case}");
    assert!(text(dir.join("epochs.tsv")).ends_with("\nchanged\n"), "{case}");
    repair(&dir);
    for line in ["run --dir {}", "check {}", "compare {}", "report summary {}", "export {}"] {
        refused_under_locks(&dir, line, 65, "CARD-E-CHANGED", "card-year run --fresh", case);
    }
    let e = on_dir(&dir, "run --fresh --dir {}");
    assert_eq!((e.code, &e.out), (Some(0), &finished(SHORT).1.out), "{case}: {e:?}");
}

// The change comes after the last reading, so a comparison made any earlier would miss it.
// @spec NC-GYM-CARD-PROOF-988, NC-GYM-CARD-PROOF-993, NC-GYM-CARD-PROOF-994
#[test]
fn a_file_changed_after_the_digest_was_made_and_before_it_is_printed_costs_the_digest() {
    let none = |_: &Path| ();
    let on = |change: fn(&Path)| Interfering::new(none, change);
    found("a part of a record in egress", &mut on(|d| append(d.join("egress.bin"), &[7; 10])), "CARD-E-CHANGED", none);
    found("a dead letter", &mut on(|d| append(d.join("dlq.bin"), &[7; 128])), "CARD-E-CHANGED", none);
    found("egress gone", &mut on(|d| lose(d, &["egress.bin"])), "CARD-E-CHANGED", none);
    found("a bit of the ingress", &mut on(|d| flip(d.join("ingress.bin"), 200)), "CARD-E-INGRESS-MISMATCH", |d| flip(d.join("ingress.bin"), 200));
}

// A subject that compares when the pipeline has ended, and reads the files for the digest afterwards, prints a text
// that is not the run's: the place of the comparison is what the test above holds.
// @spec NC-GYM-CARD-PROOF-988
#[test]
fn a_comparison_made_before_the_files_are_read_would_accept_a_wrong_digest() {
    let dir = copy(stream(SHORT), "changed-early");
    let options = Options::default();
    let begun = Begun::note(&dir, &check_inputs(&dir, &options).unwrap()).unwrap();
    let finished_here = run_cmd::run_directory(&dir, &options, Default::default()).unwrap();
    begun.check(&options, &finished_here.outcome.written).unwrap();
    append(dir.join("egress.bin"), &[7; 10]);
    nanocrick::savepoint::export(&dir.join("sp"), &dir.join("export.bin")).unwrap();
    let wrong = digest::summary(&dir, &finished_here.summary.unwrap()).unwrap();
    assert_ne!(line_of(&wrong, "digest"), finished(SHORT).1.line("digest"));
    assert_eq!(begun.check(&options, &finished_here.outcome.written).unwrap_err().code, "CARD-E-CHANGED");
}

// @spec NC-GYM-CARD-PROOF-992, NC-GYM-CARD-PROOF-993
#[test]
fn an_export_of_another_state_than_the_last_commit_costs_the_digest() {
    fn none(_: &Path) {}
    // The newest image is damaged before the export, which is then made from the epoch before.
    let newest = |d: &Path| flip(newest_image(d), 5_000);
    // Put right afterwards, since `check` also prints a line for a damaged image; the ninth epoch is in `sp.a`.
    found("the newest image", &mut Interfering::new(newest, none), "CARD-E-CHANGED", |d| flip(d.join("sp.a"), 5_000));
    // The export is replaced by that of the epoch before, whole and valid, after it was read.
    let older = |d: &Path| {
        let other = if newest_image(d).ends_with("sp.a") { "sp.b" } else { "sp.a" };
        std::fs::copy(d.join(other), d.join("export.bin")).unwrap();
    };
    found("the export", &mut Interfering::new(none, older), "CARD-E-CHANGED", none);
    // Whole, valid and of the right epoch, and yet another state.
    let same_epoch = |d: &Path| {
        let epoch = nanocrick::savepoint::verify(&d.join("export.bin")).unwrap().epoch_id;
        std::fs::write(d.join("export.bin"), plain_image(epoch)).unwrap();
    };
    found("another state of the epoch", &mut Interfering::new(none, same_epoch), "CARD-E-CHANGED", none);
    found("a byte of the export", &mut Interfering::new(none, |d| flip(d.join("export.bin"), 5_000)), "CARD-E-CHANGED", none);
    // The same for a run that commits nothing.
    let dir = copy(&finished(SHORT).0, "changed-resumed");
    let (end, out) = run_through(&dir, &mut Interfering::new(newest, none));
    assert_eq!((end.unwrap_err().code, out.as_str()), (Some("CARD-E-CHANGED"), ""));
}

pub fn newest_image(dir: &Path) -> PathBuf {
    ["sp.a", "sp.b"].map(|f| dir.join(f)).into_iter().max_by_key(|p| nanocrick::savepoint::verify(p).unwrap().epoch_id).unwrap()
}

// @spec NC-GYM-CARD-PROOF-988, NC-GYM-CARD-PROOF-426
#[test]
fn changed_files_win_over_a_missing_image() {
    let gone = |d: &Path| lose(d, &["sp.a", "sp.b", "dlq.bin"]);
    let dir = copy(stream(SHORT), "changed-no-image");
    let (end, out) = run_through(&dir, &mut Interfering::new(gone, |_| ()));
    assert_eq!((end.unwrap_err().code, out.as_str()), (Some("CARD-E-CHANGED"), ""));
}

// @spec NC-GYM-CARD-PROOF-993
#[test]
fn a_directory_put_in_the_place_of_the_runs_own_gets_no_mark() {
    let dir = copy(stream(SHORT), "replaced");
    let (other, away) = (copy(&finished(SHORT).0, "replaced-other"), scratch("replaced-away"));
    let before = listing(&other);
    std::fs::remove_dir_all(&away).unwrap();
    let swap = move |d: &Path| {
        std::fs::rename(d, &away).unwrap();
        std::fs::rename(&other, d).unwrap();
    };
    let (end, out) = run_through(&dir, &mut Interfering::new(|_| (), swap));
    assert_eq!((end.unwrap_err().code, out.as_str()), (Some("CARD-E-CHANGED"), ""));
    assert_eq!(listing(&dir), before);
}

// An error of reading says nothing about the results.
// @spec NC-GYM-CARD-PROOF-993
#[test]
fn a_file_that_cannot_be_read_at_the_end_exits_74_and_leaves_no_mark() {
    let dir = copy(stream(SHORT), "unreadable");
    let unreadable = |d: &Path| {
        std::fs::rename(d.join("ingress.bin"), d.join("aside")).unwrap();
        std::fs::create_dir(d.join("ingress.bin")).unwrap();
    };
    let (end, out) = run_through(&dir, &mut Interfering::new(|_| (), unreadable));
    assert_eq!((end.unwrap_err().exit, out.as_str()), (74, ""));
    assert!(tsv(&dir, "changed").is_empty());
}

// @spec NC-GYM-CARD-PROOF-993
#[test]
fn the_mark_is_written_through_no_link_and_waits_for_no_fifo() {
    let outside = scratch("mark-outside").join("epochs.tsv");
    for fifo in [false, true] {
        let dir = copy(stream(SHORT), "mark-kind");
        std::fs::write(&outside, b"format 1\n").unwrap();
        let named = outside.clone();
        let change = move |d: &Path| {
            append(d.join("egress.bin"), &[7; 10]);
            std::fs::remove_file(d.join("epochs.tsv")).unwrap();
            if fifo {
                mkfifo(&d.join("epochs.tsv"));
            } else {
                symlink(&named, d.join("epochs.tsv")).unwrap();
            }
        };
        let (end, out) = run_through(&dir, &mut Interfering::new(|_| (), change));
        let e = end.unwrap_err();
        assert_eq!((e.code, out.as_str()), (Some("CARD-E-CHANGED"), ""));
        assert!(e.message.contains("could not be marked"), "{e}");
        assert_eq!(text(&outside), "format 1\n");
    }
}

// The refusal comes at the first commit after the change, so the images of the directory never count the ten bytes: a
// run that dies before it can leave its mark is resumed to the right digest.
// @spec NC-GYM-CARD-ENGINE-RUN-175, NC-GYM-CARD-PROOF-993
#[test]
fn no_image_counts_a_damaged_sink_so_a_run_killed_after_the_damage_resumes_to_the_right_digest() {
    for sink in ["egress.bin", "dlq.bin"] {
        let dir = copy(stream(SHORT), "damaged-then-killed");
        let mut child = paused(&dir, 700);
        let images = |d: &Path| ["sp.a", "sp.b"].map(|f| std::fs::read(d.join(f)).ok());
        // The pipeline may still be at work on what came before the pause: epoch 5 ends at record 604, epoch 6 at 803.
        while tsv(&dir, "epoch").last().is_none_or(|line| line[3] != "5") {
            assert!(child.try_wait().unwrap().is_none(), "ended before the pause");
            std::thread::sleep(std::time::Duration::from_millis(5));
        }
        let before = images(&dir);
        append(dir.join(sink), &[7; 10]);
        std::fs::write(dir.join("continue"), "").unwrap();
        assert_eq!(ended(&mut child), Some(65), "{sink}");
        assert!(images(&dir) == before, "{sink}: an image was made after the damage");
        assert_eq!(tsv(&dir, "changed").len(), 1);
        assert_eq!(on_dir(&dir, "run --dir {}").code, Some(65), "{sink}");
        assert_eq!(tsv(&dir, "changed").len(), 1, "{sink}: a refusal of the mark adds none");
        let epochs = text(dir.join("epochs.tsv"));
        std::fs::write(dir.join("epochs.tsv"), epochs.strip_suffix("changed\n").unwrap()).unwrap();
        let e = on_dir(&dir, "run --dir {}");
        assert_eq!((e.code, e.line("digest")), (Some(0), finished(SHORT).1.line("digest")), "{sink}: {e:?}");
    }
}

// The life dies between two commits. Without the comparison before a push it would have filled up the sink by then,
// and the next run would restore the epoch over shifted records.
// @spec NC-GYM-CARD-ENGINE-RUN-176, NC-GYM-CARD-PROOF-993
#[test]
fn a_sink_cut_below_the_last_image_is_not_filled_up_by_a_life_that_dies_before_its_next_commit() {
    let dir = copy(stream(SHORT), "cut-then-killed");
    // Epoch 5 ends at record 604 and epoch 6 at record 803.
    let evidence = scratch("cut-then-killed-evidence").join("life.tsv");
    let mut child = Command::new(EXE)
        .args(["life", dir.to_str().unwrap(), "--plan", "source:5:780:-@3/b16/r4/v0+0,0,0x0000000000000001", "--pause-at", "700"])
        .args(["--evidence", evidence.to_str().unwrap()])
        .stderr(std::process::Stdio::null())
        .spawn()
        .unwrap();
    while !dir.join("paused").exists() {
        assert!(child.try_wait().unwrap().is_none(), "ended before the pause");
        std::thread::sleep(std::time::Duration::from_millis(5));
    }
    let last = tsv(&dir, "epoch").pop().unwrap();
    let committed = 128 * last[5].parse::<u64>().unwrap();
    assert_eq!(last[3], "5");
    let egress = std::fs::OpenOptions::new().write(true).open(dir.join("egress.bin")).unwrap();
    assert!(egress.metadata().unwrap().len() > committed && committed > 0);
    egress.set_len(committed - 10).unwrap();
    std::fs::write(dir.join("continue"), "").unwrap();
    assert_eq!(ended(&mut child), Some(65), "the life went on");
    assert_eq!(egress.metadata().unwrap().len(), committed - 10);
    assert_eq!(tsv(&dir, "changed").len(), 1);
    // Without the mark, as if the life had been killed while it wrote it, the sink is still too short.
    let epochs = text(dir.join("epochs.tsv"));
    std::fs::write(dir.join("epochs.tsv"), epochs.strip_suffix("changed\n").unwrap()).unwrap();
    let e = on_dir(&dir, "run --dir {}");
    assert_eq!((e.code, e.out.as_str()), (Some(65), ""));
    assert!(e.last_error_line().contains("NC-E-SINK-SHORT"), "{e:?}");
}

// Paused between the last commit and END_OF_STREAM, a life has every length right at its end, and the newest valid
// image is that of the epoch before.
// @spec NC-GYM-CARD-PROOF-989, NC-GYM-CARD-PROOF-993
#[test]
fn a_life_whose_newest_image_is_damaged_after_its_last_commit_ends_with_65() {
    let dir = copy(stream(SHORT), "life-image");
    let last = (read(dir.join("ingress.bin")).len() / 128 - 1).to_string();
    let mut child = Command::new(EXE)
        .args(["life", dir.to_str().unwrap(), "--plan", "finish@3/b64/r4/v0+0,0,0x0000000000000001", "--pause-at", &last])
        .stderr(std::process::Stdio::null())
        .spawn()
        .unwrap();
    while !dir.join("paused").exists() || tsv(&dir, "epoch").len() < 9 {
        assert!(child.try_wait().unwrap().is_none(), "ended before the pause");
        std::thread::sleep(std::time::Duration::from_millis(5));
    }
    flip(newest_image(&dir), 5_000);
    std::fs::write(dir.join("continue"), "").unwrap();
    assert_eq!(ended(&mut child), Some(65));
    assert_eq!(tsv(&dir, "changed").len(), 1);
}

// The break as it was found: ten bytes appended while the run is alive.
// @spec NC-GYM-CARD-PROOF-988, NC-GYM-CARD-PROOF-989, NC-GYM-CARD-PROOF-993
#[test]
fn bytes_appended_to_egress_under_a_living_run_or_life_end_it_with_65() {
    let dir = copy(stream(SHORT), "appended");
    let mut child = paused(&dir, 700);
    append(dir.join("egress.bin"), &[7; 10]);
    std::fs::write(dir.join("continue"), "").unwrap();
    assert_eq!(ended(&mut child), Some(65));
    assert!(!dir.join("digest.txt").exists());
    assert_eq!(tsv(&dir, "changed").len(), 1);

    let dir = copy(stream(SHORT), "appended-life");
    let mut child = Command::new(EXE)
        .args(["life", dir.to_str().unwrap(), "--plan", "finish@3/b64/r4/v0+0,0,0x0000000000000001", "--pause-at", "700"])
        .stderr(std::process::Stdio::null())
        .spawn()
        .unwrap();
    while !dir.join("paused").exists() {
        assert!(child.try_wait().unwrap().is_none(), "ended before the pause");
        std::thread::sleep(std::time::Duration::from_millis(5));
    }
    append(dir.join("egress.bin"), &[7; 10]);
    std::fs::write(dir.join("continue"), "").unwrap();
    assert_eq!(ended(&mut child), Some(65));
    assert_eq!(tsv(&dir, "changed").len(), 1);
}
