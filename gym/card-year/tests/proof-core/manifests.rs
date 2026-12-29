// lane: fix-manifest
//! The commands over a manifest that was changed after it was written, and over a directory that holds a run and no
//! manifest (`docs/intent/gym/card-year/world/world-design.md` §5.4, §6.1).
use crate::pipeline::{finished, read, stream, text, HOSTILE, SHORT};
use crate::support::*;
use std::path::{Path, PathBuf};

/// What `run --fresh` removes, written out.
const RESULTS: [&str; 13] =
    ["sp.a", "sp.b", "sp.a.tmp", "sp.b.tmp", "egress.bin", "dlq.bin", "images", "export.bin", "export.bin.tmp", "digest.txt", "digest.txt.tmp", "compare.tmp", "epochs.tsv"];

fn copied(from: &Path, name: &str) -> PathBuf {
    let to = scratch(&format!("manifests-{name}"));
    copy_tree(from, &to);
    to
}

/// Raises `clearings_beyond_range` by one and leaves the line `identity` as it was. No command compares that count with anything.
fn damage(manifest: &Path) {
    let good = text(manifest);
    let old = good.lines().find(|l| l.starts_with("clearings_beyond_range = ")).unwrap();
    let count: u64 = old.split(" = ").nth(1).unwrap().parse().unwrap();
    std::fs::write(manifest, good.replacen(old, &format!("clearings_beyond_range = {}", count + 1), 1)).unwrap();
}

/// Inode, modification and change time of every entry but the lock files: a file written again with the same bytes shows.
fn written(dir: &Path) -> Vec<(PathBuf, [i64; 5])> {
    use std::os::unix::fs::MetadataExt;
    let stamp = |path: PathBuf| {
        let m = std::fs::symlink_metadata(dir.join(&path)).unwrap();
        (path, [m.ino().cast_signed(), m.mtime(), m.mtime_nsec(), m.ctime(), m.ctime_nsec()])
    };
    tree_but_locks(dir).into_keys().map(stamp).collect()
}

/// Runs a command that must refuse with 65, these words in its last line, nothing on stdout and no file of `dir` changed.
#[track_caller]
fn refuses(dir: &Path, line: &str, words: &[&str]) {
    let before = tree_but_locks(dir);
    let e = on_dir(dir, line);
    assert_eq!((e.code, e.out.as_str()), (Some(65), ""), "{line}: {e:?}");
    for word in words {
        assert!(e.last_error_line().contains(word), "{line}: {word} is missing: {e:?}");
    }
    assert_eq!(tree_but_locks(dir), before, "{line} changed a file");
}

const DAMAGED: [&str; 2] = ["CARD-E-MANIFEST", "generate the stream again into another directory"];
const MUTATION: &str = "--mutation drop_leg:1 --mutation-seed 0000000000000001";

// The reproduction of the break: the count is raised before the first run.
// @spec NC-GYM-CARD-WORLD-327, NC-GYM-CARD-WORLD-334, NC-GYM-CARD-ENGINE-RUN-187
#[test]
fn a_digit_changed_in_the_manifest_before_the_first_run_is_refused_by_every_command_that_reads_the_directory() {
    let dir = copied(stream(SHORT), "first-run");
    damage(&dir.join("ingress.manifest"));
    for line in ["run --dir {}", "run --fixture short --dir {}", "run --fresh --dir {}", "run --dir {} --kill-seed 1 --kills 1", "check-stream {}", "check {}", "compare {}", "report summary {}", "generate --fixture short --dir {}"] {
        refuses(&dir, line, &DAMAGED);
    }
}

// @spec NC-GYM-CARD-PROOF-666, NC-GYM-CARD-ENGINE-RUN-187
#[test]
fn a_damaged_line_rules_version_is_damage_and_no_unknown_version() {
    let dir = copied(&finished(SHORT).0, "version");
    let good = text(dir.join("ingress.manifest"));
    std::fs::write(dir.join("ingress.manifest"), good.replace("\nrules_version = 1\n", "\nrules_version = 3\n")).unwrap();
    for line in ["run --dir {}", "compare {}", "report summary {}", "check {}", "check-stream {}", "generate --fixture short --dir {}"] {
        refuses(&dir, line, &DAMAGED);
        assert!(!on_dir(&dir, line).last_error_line().contains("rules_version"), "{line}");
    }
}

// @spec NC-GYM-CARD-WORLD-332, NC-GYM-CARD-WORLD-333
#[test]
fn mutate_names_a_damaged_manifest_of_its_base_and_of_its_target() {
    let root = scratch("manifests-mutate");
    copy_tree(stream(SHORT), &root.join("good"));
    copy_tree(stream(SHORT), &root.join("bad"));
    damage(&root.join("bad/ingress.manifest"));
    std::fs::create_dir(root.join("new")).unwrap();
    let but_locks = || tree(&root).into_iter().filter(|(path, _)| !path.ends_with("command.lock")).collect::<Tree>();
    let before = but_locks();
    for (from, to) in [("bad", "new"), ("good", "bad")] {
        let e = card_year(&root, &format!("mutate --from {from} --dir {to} {MUTATION}").split(' ').collect::<Vec<_>>());
        assert_eq!((e.code, e.out.as_str()), (Some(65), ""), "{from} to {to}: {e:?}");
        assert!(DAMAGED.iter().all(|word| e.last_error_line().contains(word)), "{from} to {to}: {e:?}");
        assert!(but_locks() == before, "{from} to {to}: a file changed");
    }
}

// @spec NC-GYM-CARD-WORLD-336
#[test]
fn report_and_check_name_a_damaged_manifest_file() {
    let dir = copied(&finished(SHORT).0, "file");
    damage(&dir.join("ingress.manifest"));
    for command in ["report statements", "report decisions", "report summary", "check"] {
        refuses(&dir, &format!("{command} {{}}/sp.a --manifest {{}}/ingress.manifest"), &DAMAGED);
    }
}

// @spec NC-GYM-CARD-WORLD-337
#[test]
fn a_damaged_manifest_of_the_base_of_a_mutated_fixture_is_named() {
    let dir = copied(stream(HOSTILE), "base");
    damage(&dir.join("base/ingress.manifest"));
    refuses(&dir, "generate --fixture hostile-short --dir {}", &DAMAGED);
    std::fs::remove_file(dir.join("ingress.manifest")).unwrap();
    refuses(&dir, "generate --fixture hostile-short --dir {}", &DAMAGED);
}

// @spec NC-GYM-CARD-WORLD-335
#[test]
fn the_target_of_a_mutated_fixture_is_judged_before_its_base_is_made() {
    let line = "generate --fixture hostile-short --dir {}";
    let without_base = |name: &str, which: usize| {
        let dir = copied(stream(which), name);
        let _ = std::fs::remove_dir_all(dir.join("base"));
        dir
    };
    // The requested stream passes, and gets its base again.
    let dir = without_base("target-good", HOSTILE);
    assert_eq!(on_dir(&dir, line).code, Some(0));
    assert!(tree_but_locks(&dir) == tree_but_locks(stream(HOSTILE)));
    let dir = without_base("target-damaged", HOSTILE);
    damage(&dir.join("ingress.manifest"));
    refuses(&dir, line, &DAMAGED);
    let dir = without_base("target-stream", HOSTILE);
    std::fs::remove_file(dir.join("ingress.bin")).unwrap();
    refuses(&dir, line, &["ingress.bin"]);
    // Another stream: of another base, of another kind, and of the same kind with another request.
    let bases = [("target-other-base", false), ("target-other-base-no-stream", true)].map(|(name, lose)| {
        let dir = without_base(name, HOSTILE);
        let old = text(dir.join("ingress.manifest"));
        let zeros = format!("base_ingress_sha256 = {}", "0".repeat(64));
        let line = old.lines().find(|l| l.starts_with("base_ingress_sha256 = ")).unwrap();
        std::fs::write(dir.join("ingress.manifest"), restated(&old, |lines| lines.replace(line, &zeros))).unwrap();
        if lose {
            // The table names another stream before it looks for `ingress.bin`.
            std::fs::remove_file(dir.join("ingress.bin")).unwrap();
        }
        dir
    });
    let dir = without_base("target-other-kind", SHORT);
    let other = without_base("target-other-request", SHORT);
    let made = card_year(&other, &format!("mutate --from . --dir m {MUTATION}").split(' ').collect::<Vec<_>>());
    assert_eq!(made.code, Some(0), "{made:?}");
    for dir in bases.into_iter().chain([dir, other.join("m")]) {
        let before = tree_but_locks(&dir);
        let e = on_dir(&dir, line);
        assert_eq!(e.code, Some(64), "{e:?}");
        assert!(e.last_error_line().contains(dir.to_str().unwrap()), "{e:?}");
        assert_eq!(tree_but_locks(&dir), before);
    }
}

// The reproduction of the break is the first pass of the loop over the whole of a finished run; then each result alone.
// @spec NC-GYM-CARD-WORLD-328, NC-GYM-CARD-WORLD-330
#[test]
fn generate_writes_no_stream_beside_any_result_of_a_run_that_lost_its_manifest() {
    let dir = copied(&finished(SHORT).0, "over-a-run");
    std::fs::remove_file(dir.join("ingress.manifest")).unwrap();
    for line in ["generate --dir {} --world payments", "generate --dir {} --fixture short", "generate --dir {} --fixture hostile-short"] {
        refuses(&dir, line, &["CARD-E-STREAM-LOST", "sp.a"]);
    }
    for name in RESULTS {
        let dir = scratch("manifests-one-result");
        for make in [|p: &Path| std::fs::write(p, "x"), |p: &Path| std::fs::create_dir(p), |p: &Path| std::os::unix::fs::symlink("nowhere", p)] {
            make(&dir.join(name)).unwrap();
            for world in ["--accounts 3 --end-date 2028-01-02", "--fixture hostile-short"] {
                let e = on_dir(&dir, &format!("generate --dir {{}} {world}"));
                assert_eq!((e.code, e.out.as_str()), (Some(65), ""), "{name}: {e:?}");
                assert!(["CARD-E-STREAM-LOST", name].iter().all(|w| e.last_error_line().contains(w)), "{name}: {e:?}");
                let left: Vec<_> = std::fs::read_dir(&dir).unwrap().map(|f| f.unwrap().file_name().into_string().unwrap()).filter(|f| f != "command.lock").collect();
                assert_eq!(left, [name]);
            }
            let p = dir.join(name);
            if p.is_dir() { std::fs::remove_dir(p).unwrap() } else { std::fs::remove_file(p).unwrap() }
        }
    }
}

// @spec NC-GYM-CARD-WORLD-328, NC-GYM-CARD-WORLD-329
#[test]
fn a_manifest_that_leads_to_no_file_is_none() {
    let dir = copied(&finished(SHORT).0, "no-file");
    let manifest = dir.join("ingress.manifest");
    std::fs::remove_file(&manifest).unwrap();
    std::fs::create_dir(dir.join("base")).unwrap();
    let ingress = read(dir.join("ingress.bin"));
    let mutate = format!("mutate --from {} --dir {{}} {MUTATION}", stream(SHORT).display());
    // A link to nothing, to itself, through a file and to a directory.
    for target in ["nowhere", "ingress.manifest", "ingress.bin/below", "base"] {
        std::os::unix::fs::symlink(target, &manifest).unwrap();
        for line in ["generate --dir {} --world payments", "generate --dir {} --fixture hostile-short", &mutate] {
            let e = on_dir(&dir, line);
            assert_eq!(e.code, Some(65), "{target}: {line}: {e:?}");
            assert!(["CARD-E-STREAM-LOST", "sp.a"].iter().all(|w| e.last_error_line().contains(w)), "{target}: {line}: {e:?}");
            assert!(read(dir.join("ingress.bin")) == ingress && std::fs::read_link(&manifest).unwrap() == Path::new(target), "{target}: {line}");
            assert_eq!(std::fs::read_dir(dir.join("base")).unwrap().count(), 0, "{target}: {line}");
        }
        std::fs::remove_file(&manifest).unwrap();
    }
    std::fs::create_dir(&manifest).unwrap();
    refuses(&dir, "generate --dir {} --world payments", &["CARD-E-STREAM-LOST", "sp.a"]);
    refuses(&dir, &mutate, &["CARD-E-STREAM-LOST", "sp.a"]);
}

// `run` keeps an `epochs.tsv` that records no epoch, which `generate` counts as a result like any other.
// @spec NC-GYM-CARD-PROOF-046, NC-GYM-CARD-PROOF-984, NC-GYM-CARD-WORLD-328
#[test]
fn run_makes_the_stream_beside_evidence_without_an_epoch_and_beside_no_other_leftover() {
    let dir = scratch("manifests-run-beside-epochs");
    std::fs::write(dir.join("epochs.tsv"), "format 1\n").unwrap();
    refuses(&dir, "generate --fixture short --dir {}", &["CARD-E-STREAM-LOST", "epochs.tsv"]);
    let e = on_dir(&dir, "run --fixture short --dir {}");
    assert_eq!((e.code, e.line("digest")), (Some(0), finished(SHORT).1.line("digest")), "{e:?}");
    for name in ["egress.bin", "digest.txt"] {
        let dir = scratch(&format!("manifests-run-beside-{name}"));
        std::fs::write(dir.join(name), "x").unwrap();
        for command in ["generate", "run", "run --fresh"] {
            refuses(&dir, &format!("{command} --fixture short --dir {{}}"), &["CARD-E-STREAM-LOST", name]);
        }
    }
}

// @spec NC-GYM-CARD-WORLD-329, NC-GYM-CARD-WORLD-330
#[test]
fn mutate_writes_no_stream_beside_the_results_of_a_run_and_judges_its_base_first() {
    let dir = copied(&finished(SHORT).0, "mutate-over-a-run");
    std::fs::remove_file(dir.join("ingress.manifest")).unwrap();
    refuses(&dir, &format!("mutate --from {} --dir {{}} {MUTATION}", stream(SHORT).display()), &["CARD-E-STREAM-LOST", "sp.a"]);
    let before = tree_but_locks(&dir);
    let e = on_dir(&dir, &format!("mutate --from {{}}/missing --dir {{}} {MUTATION}"));
    assert_eq!(e.code, Some(66), "{e:?}");
    let damaged = copied(stream(SHORT), "mutate-damaged-base");
    damage(&damaged.join("ingress.manifest"));
    refuses(&dir, &format!("mutate --from {} --dir {{}} {MUTATION}", damaged.display()), &DAMAGED);
    assert_eq!(tree_but_locks(&dir), before);
}

// @spec NC-GYM-CARD-WORLD-331
#[test]
fn generate_over_a_finished_run_of_the_requested_stream_succeeds_and_changes_nothing() {
    for (which, line) in [(SHORT, "generate --fixture short --dir {}"), (HOSTILE, "generate --fixture hostile-short --dir {}")] {
        let dir = copied(&finished(which).0, "again");
        let before = (tree_but_locks(&dir), written(&dir));
        let e = on_dir(&dir, line);
        assert_eq!(e.code, Some(0), "{e:?}");
        assert!((tree_but_locks(&dir), written(&dir)) == before, "{line}");
    }
}
