// lane: proof-core
//! The binary over whole streams. Every test here waits for the sibling lanes. The streams are the fixtures
//! `short` (9 epochs, well formed) and `hostile-short`; each is made and run once and copied for every test.
use crate::directory::append;
use crate::support::*;
use nanocrick::abi::{record_crc32, status};
use nanocrick::{savepoint, StateTable, WireRecord};
use nc_gym_card::proof::args::{self, WorldChoice};
use nc_gym_card::proof::cli;
use nc_gym_card::proof::digest::{self, SummaryInput};
use nc_gym_card::proof::fixtures::fixture;
use nc_gym_card::proof::life::LifeArgs;
use nc_gym_card::proof::plan::Plan;
use nc_gym_card::proof::rundir::{DirOps, OsDir};
use nc_gym_card::proof::run_cmd;
use nc_gym_card::run::{check_inputs, Options, ResumePoint, Topology};
use nc_gym_card::world::{self, manifest_for_edited, Kind, Manifest, RecordCountChoice, WorldParams};
use std::path::{Path, PathBuf};
use std::process::{Command, Stdio};
use std::sync::OnceLock;
use std::time::Duration;

pub const SHORT: usize = 0;
pub const HOSTILE: usize = 1;
const NAMES: [&str; 2] = ["short", "hostile-short"];

/// A directory with the stream alone.
pub fn stream(which: usize) -> &'static Path {
    static MADE: [OnceLock<PathBuf>; 2] = [const { OnceLock::new() }; 2];
    MADE[which].get_or_init(|| {
        let dir = scratch(&format!("shared-{}", NAMES[which]));
        let e = on_dir(&dir, &format!("generate --fixture {} --dir {{}}", NAMES[which]));
        assert_eq!(e.code, Some(0), "{e:?}");
        dir
    })
}

/// A directory after one uninterrupted `run`, and how that ended.
pub fn finished(which: usize) -> &'static (PathBuf, Ended) {
    static MADE: [OnceLock<(PathBuf, Ended)>; 2] = [const { OnceLock::new() }; 2];
    MADE[which].get_or_init(|| {
        let dir = copy(stream(which), &format!("shared-run-{}", NAMES[which]));
        let e = on_dir(&dir, "run --dir {}");
        assert_eq!(e.code, Some(0), "{e:?}");
        (dir, e)
    })
}

pub fn copy(from: &Path, name: &str) -> PathBuf {
    let to = scratch(name);
    copy_tree(from, &to);
    to
}

pub fn read(path: impl AsRef<Path>) -> Vec<u8> {
    std::fs::read(path.as_ref()).unwrap_or_else(|e| panic!("{}: {e}", path.as_ref().display()))
}

pub fn text(path: impl AsRef<Path>) -> String {
    String::from_utf8(read(path)).unwrap()
}

pub fn flip(path: PathBuf, at: usize) {
    let mut b = read(&path);
    b[at] ^= 1;
    std::fs::write(path, b).unwrap();
}

/// Positions and epoch ids of the CHECKPOINTs of a stream file.
fn checkpoints(dir: &Path) -> Vec<(u64, u64)> {
    let all = records(&read(dir.join("ingress.bin")));
    (0..).zip(&all).filter(|(_, r)| r.status_flag == status::CHECKPOINT).map(|(i, r)| (i, r.sequence_id)).collect()
}

/// The lines of `epochs.tsv` of one kind, split into fields.
pub fn tsv(dir: &Path, kind: &str) -> Vec<Vec<String>> {
    let all = text(dir.join("epochs.tsv"));
    all.lines().filter(|l| l.split('\t').next() == Some(kind)).map(|l| l.split('\t').map(str::to_owned).collect()).collect()
}

/// A run stopped in the pull that starts at `position`.
pub fn paused(dir: &Path, position: u64) -> std::process::Child {
    let mut child = Command::new(EXE)
        .args(["run", "--dir", dir.to_str().unwrap(), "--pause-at", &position.to_string()])
        .stdin(Stdio::null())
        .stdout(Stdio::null())
        .stderr(Stdio::null())
        .spawn()
        .unwrap();
    wait_for(&dir.join("paused"), &mut child);
    child
}

fn wait_for(path: &Path, child: &mut std::process::Child) {
    for _ in 0..12_000 {
        if path.exists() {
            return;
        }
        assert!(child.try_wait().unwrap().is_none(), "ended before {} appeared", path.display());
        std::thread::sleep(Duration::from_millis(10));
    }
    let _ = child.kill();
    panic!("{} never appeared", path.display());
}

/// A copy of the stream whose run was killed ten records after its fourth barrier, and that barrier's position.
fn interrupted(which: usize, name: &str) -> (PathBuf, u64) {
    let dir = copy(stream(which), name);
    let fourth = checkpoints(&dir)[3].0;
    let mut child = paused(&dir, fourth + 10);
    child.kill().unwrap();
    child.wait().unwrap();
    std::fs::remove_file(dir.join("paused")).unwrap();
    (dir, fourth)
}

/// A stream edited from `short` by `edit`, with the record counts of the base or of the file.
fn edited(name: &str, counts: RecordCountChoice, edit: impl FnOnce(&mut Vec<WireRecord>)) -> PathBuf {
    let base = Manifest::read(&stream(SHORT).join("ingress.manifest")).unwrap();
    let dir = scratch(name);
    let mut all = records(&read(stream(SHORT).join("ingress.bin")));
    edit(&mut all);
    std::fs::write(dir.join("ingress.bin"), bytes_of(&all)).unwrap();
    manifest_for_edited(&base, &dir, name, counts).unwrap();
    dir
}

/// Raises the epoch of the fifth CHECKPOINT, which silences the four after it.
fn raise_fifth_epoch(all: &mut Vec<WireRecord>) {
    let r = all.iter_mut().filter(|r| r.status_flag == status::CHECKPOINT).nth(4).unwrap();
    r.sequence_id = 1 << 40;
    r.record_crc32 = record_crc32(r);
}

// ---- generate, mutate, check-stream ----

// @spec NC-GYM-CARD-PROOF-002
#[test]
fn without_a_world_flag_generate_and_run_make_the_default_world() {
    let dir = scratch("default-world");
    assert_eq!(on_dir(&dir, "generate --dir {}").code, Some(0));
    let m = Manifest::read(&dir.join("ingress.manifest")).unwrap();
    assert_eq!((m.kind(), &m.params), (Kind::WellFormed, &WorldParams::slice()));
    // `run` on a directory without a manifest: the stream is enough, the run is not waited for.
    let dir = scratch("default-world-run");
    let mut child = Command::new(EXE).args(["run", "--dir", dir.to_str().unwrap()]).stdout(Stdio::null()).stderr(Stdio::null()).spawn().unwrap();
    wait_for(&dir.join("ingress.manifest"), &mut child);
    child.kill().unwrap();
    child.wait().unwrap();
    assert!(Manifest::read(&dir.join("ingress.manifest")).unwrap() == m);
}

// @spec NC-GYM-CARD-PROOF-003, NC-GYM-CARD-PROOF-531, NC-GYM-CARD-PROOF-532
#[test]
fn a_fixture_is_the_stream_of_its_name() {
    check_fixture(NAMES[SHORT]);
}

// @spec NC-GYM-CARD-PROOF-003, NC-GYM-CARD-PROOF-531, NC-GYM-CARD-PROOF-532
#[test]
fn a_mutated_fixture_keeps_its_base_inside_its_directory() {
    check_fixture(NAMES[HOSTILE]);
}

fn check_fixture(name: &str) {
    for command in ["generate", "run"] {
        {
            let parent = scratch(&format!("fixture-{command}-{name}"));
            let dir = parent.join("d");
            let e = card_year(&parent, &[command, "--fixture", name, "--dir", "d"]);
            assert_eq!(e.code, Some(0), "{command} {name}: {e:?}");
            let (m, f) = (Manifest::read(&dir.join("ingress.manifest")).unwrap(), fixture(name).unwrap());
            assert_eq!(m.params, f.params);
            assert_eq!(sha256(&read(dir.join("ingress.bin"))), m.ingress_sha256);
            assert_eq!(std::fs::read_dir(&parent).unwrap().count(), 1, "nothing was written beside the directory");
            match f.mutations {
                None => {
                    assert_eq!(m.kind(), Kind::WellFormed);
                    assert!(!dir.join("base").exists());
                }
                Some(request) => {
                    assert_eq!(m.kind(), Kind::Mutated);
                    assert!(text(dir.join("ingress.manifest")).contains(&request.lines().unwrap()));
                    let base: Vec<PathBuf> = tree(&dir.join("base")).into_keys().collect();
                    assert_eq!(base, [PathBuf::from("ingress.bin"), PathBuf::from("ingress.manifest")], "the stream, and no lock file");
                    let b = Manifest::read(&dir.join("base/ingress.manifest")).unwrap();
                    assert_eq!((b.kind(), &b.params), (Kind::WellFormed, &f.params));
                    assert_eq!(sha256(&read(dir.join("base/ingress.bin"))), b.ingress_sha256);
                }
            }
        }
    }
}

// @spec NC-GYM-CARD-PROOF-006, NC-GYM-CARD-PROOF-539
#[test]
fn mutate_fills_its_target_and_neither_takes_nor_minds_a_lock_in_its_base() {
    let parent = scratch("mutate");
    let base = parent.join("base");
    std::fs::create_dir(&base).unwrap();
    for f in ["ingress.bin", "ingress.manifest"] {
        std::fs::copy(stream(SHORT).join(f), base.join(f)).unwrap();
    }
    let before = tree(&base);
    let mutate = |to: &str| card_year(&parent, &["mutate", "--from", "base", "--dir", to, "--mutation", "drop_leg:2", "--mutation-seed", "0000000000000003"]);
    assert_eq!(mutate("one").code, Some(0));
    assert_eq!(tree(&base), before, "no file, not even a lock file, was made in the base");
    let m = Manifest::read(&parent.join("one/ingress.manifest")).unwrap();
    let bytes = read(parent.join("one/ingress.bin"));
    assert_eq!((m.kind(), m.ingress_sha256), (Kind::Mutated, sha256(&bytes)));
    assert!(bytes != read(base.join("ingress.bin")));
    assert!(text(parent.join("one/ingress.manifest")).contains("mutation_seed = 0000000000000003\nmutation = drop_leg:2\n"));
    let (_c, _l) = (hold(&base.join("command.lock")), hold(&base.join("lock")));
    assert_eq!(mutate("two").code, Some(0), "a lock held in the base does not concern `mutate`");
}

// @spec NC-GYM-CARD-PROOF-007, NC-GYM-CARD-PROOF-008, NC-GYM-CARD-PROOF-014
#[test]
fn check_stream_prints_the_id_of_every_broken_property_and_exits_1() {
    let clean = check_stream_of_a_clean_stream();
    let dir = stream(HOSTILE);
    let broken = world::check(&dir.join("ingress.bin"), &Manifest::read(&dir.join("ingress.manifest")).unwrap()).unwrap();
    assert!(broken.len() > 3);
    let e = on_dir(dir, "check-stream {}");
    assert_eq!(e.code, Some(1), "{e:?}");
    let ids = |t: &str| -> Vec<String> {
        let words = t.split(|c: char| !c.is_ascii_alphanumeric()).filter(|w| w.starts_with('W') && w[1..].parse::<u8>().is_ok());
        words.map(str::to_owned).collect()
    };
    assert_eq!(ids(&e.out), broken.iter().map(|b| format!("W{}", b.property)).collect::<Vec<_>>());
    assert!(ids(&clean.out).is_empty());
}

fn check_stream_of_a_clean_stream() -> Ended {
    let clean = on_dir(stream(SHORT), "check-stream {}");
    assert_eq!(clean.code, Some(0), "{clean:?}");
    clean
}

// Two broken properties made by hand, so that this needs no mutation.
// @spec NC-GYM-CARD-PROOF-007, NC-GYM-CARD-PROOF-008
#[test]
fn check_stream_accepts_a_generated_stream_and_names_the_properties_a_changed_one_breaks() {
    check_stream_of_a_clean_stream();
    let dir = copy(stream(SHORT), "check-stream");
    let mut all = records(&read(dir.join("ingress.bin")));
    all.swap(30, 31);
    std::fs::write(dir.join("ingress.bin"), bytes_of(&all)).unwrap();
    let broken = world::check(&dir.join("ingress.bin"), &Manifest::read(&dir.join("ingress.manifest")).unwrap()).unwrap();
    assert!(!broken.is_empty());
    let e = on_dir(&dir, "check-stream {}");
    assert_eq!(e.code, Some(1), "{e:?}");
    for b in broken {
        assert!(e.out.split(|c: char| !c.is_ascii_alphanumeric()).any(|w| w == format!("W{}", b.property)), "{e:?}");
    }
}

// ---- locks ----

// @spec NC-GYM-CARD-PROOF-017, NC-GYM-CARD-PROOF-531
#[test]
fn every_command_that_works_on_a_directory_holds_its_command_lock_meanwhile() {
    for (name, line, fifo) in [
        ("generate", "generate --fixture short --dir {}", "ingress.bin.tmp"),
        ("generate a base", "generate --fixture hostile-short --dir {}", "base/ingress.bin.tmp"),
    ] {
        let dir = scratch("lock-held");
        std::fs::create_dir_all(dir.join("base")).unwrap();
        mkfifo(&dir.join(fifo));
        holds_its_lock(name, &dir, line, fifo, false);
    }
    // These two judge the kind of a file before they open it, so they are stopped by a signal.
    for (name, line, seen) in [("run a base", "run --fixture hostile-short --dir {}", "base"), ("compare", "compare {} --epochs all", "compare.tmp")] {
        let dir = scratch("lock-held-stopped");
        let mut stopped = Stopped::at_sight(
            || {
                if name == "compare" { copy_tree(&finished(SHORT).0, &dir) } else { copy_tree(&scratch("lock-held-empty"), &dir) }
                let mut command = Command::new(EXE);
                command.args(line.split(' ').map(|a| a.replace("{}", dir.to_str().unwrap())));
                command
            },
            &dir.join(seen),
        );
        assert!(is_held(&dir.join("command.lock")), "{name}");
        assert!(!dir.join("base/command.lock").exists(), "{name}: `base/` has no lock of its own");
        stopped.kill().unwrap();
        stopped.wait().unwrap();
    }
    let dir = copy(stream(SHORT), "lock-held-run");
    let mut child = paused(&dir, 100);
    assert!(is_held(&dir.join("command.lock")), "run");
    assert!(is_held(&dir.join("lock")), "the pipeline's own lock is held by `start`");
    child.kill().unwrap();
    child.wait().unwrap();
}

fn holds_its_lock(name: &str, dir: &Path, line: &str, fifo: &str, reads: bool) {
    let args: Vec<String> = line.split(' ').map(|a| a.replace("{}", dir.to_str().unwrap())).collect();
    let stopped = Stopped::at_fifo(Command::new(EXE).args(&args), &dir.join(fifo), reads);
    assert!(is_held(&dir.join("command.lock")), "{name}");
    assert!(!dir.join("base/command.lock").exists(), "{name}: `base/` has no lock of its own");
    stopped.kill();
}

// @spec NC-GYM-CARD-PROOF-017
#[test]
fn mutate_holds_the_command_lock_of_its_target_meanwhile() {
    let dir = scratch("lock-held-mutate");
    mkfifo(&dir.join("ingress.bin.tmp"));
    let line = format!("mutate --from {} --dir {{}} --mutation drop_leg:1 --mutation-seed 0000000000000001", stream(SHORT).display());
    holds_its_lock("mutate", &dir, &line, "ingress.bin.tmp", false);
}

// @spec NC-GYM-CARD-PROOF-020
#[test]
fn every_such_command_refuses_a_directory_whose_command_lock_is_held() {
    let dir = copy(&finished(SHORT).0, "locked");
    let _lock = hold(&dir.join("command.lock"));
    let before = tree(&dir);
    let mutate = format!("mutate --from {} --dir {{}} --mutation drop_leg:1 --mutation-seed 0000000000000001", stream(SHORT).display());
    for line in ["generate --fixture short --dir {}", &mutate, "run --dir {}", "run --fresh --dir {}", "run --dir {} --kill-seed 1", "compare {}", "export {}"] {
        let e = on_dir(&dir, line);
        assert_eq!(e.code, Some(75), "`{line}`: {e:?}");
        assert!(e.last_error_line().contains("CARD-E-LOCKED"), "`{line}`: {e:?}");
        assert_eq!(tree(&dir), before, "`{line}`");
    }
}

// @spec NC-GYM-CARD-PROOF-018
#[test]
fn a_life_runs_while_another_process_holds_the_command_lock() {
    let dir = copy(stream(SHORT), "life");
    let _lock = hold(&dir.join("command.lock"));
    let life = LifeArgs {
        dir: dir.clone(),
        life: None,
        plan: Plan::parse("finish@3/b64/r4/v0+0,0,0x0000000000000001").unwrap(),
        evidence: None,
        pause_at: None,
        stop_at_epoch: None,
        apply_rules: None,
        unchecked_change: false,
        check_invariants: false,
        keep_images: None,
        raw: false,
        life_record: None,
    };
    let e = finish(Command::new(EXE).arg("life").args(life.to_args()));
    assert_eq!(e.code, Some(0), "{e:?}");
    assert!(read(dir.join("egress.bin")) == read(finished(SHORT).0.join("egress.bin")));
}

// ---- what a run prints and leaves ----

/// The lines `responses` to `world`, computed here from the bytes of an export by the tables of `rules-design.md`.
fn state_lines(export: &[u8], p: &WorldParams, c: usize) -> String {
    let (a, n) = (p.accounts as usize, p.approvals_per_account as usize);
    let slot = |i: usize| &export[4_096 + 64 * i..4_096 + 64 * (i + 1)];
    let long = |i: usize, at: usize| i64::from_le_bytes(slot(i)[at..at + 8].try_into().unwrap());
    let word = |i: usize, at: usize| u32::from_le_bytes(slot(i)[at..at + 4].try_into().unwrap());
    let statements = 1 + 2 * a;
    let approvals: Vec<usize> = (statements + a * c..statements + a * (c + n)).filter(|&i| slot(i).iter().any(|&b| b != 0)).collect();
    let having = |at: usize, code: u8| approvals.iter().filter(|&&i| slot(i)[at] == code).count();
    let flagged = |bit: u8| approvals.iter().filter(|&&i| slot(i)[50] & bit != 0).count();
    let sum = |at: usize| (1 + a..statements).map(|i| long(i, at)).sum::<i64>();
    format!(
        "responses  NONE:{} APPROVED:{} DECLINED_FUNDS:{} DECLINED_NOT_OPEN:{} DECLINED_NO_ROUTE:{} UNLOGGED:{}\n\
         states     PENDING:{} OPEN:{} CLEARED:{} DECLINED:{}\n\
         flags      NO_APPROVAL:{} OVER_CLEARED:{}\n\
         statements {} cut\n\
         balances   {} posted, {} held\n\
         world      recon_breaks:{} ticks_ignored:{}\n",
        having(49, 0),
        having(49, 1),
        having(49, 2),
        having(49, 3),
        having(49, 4),
        having(49, 15),
        having(48, 0),
        having(48, 1),
        having(48, 2),
        having(48, 3),
        flagged(1),
        flagged(2),
        (statements..statements + a * c).filter(|&i| slot(i)[40] == 1).count(),
        sum(0),
        sum(8),
        word(0, 28),
        word(0, 24)
    )
}

// Every number is computed again from the files, by code of this test.
// @spec NC-GYM-CARD-PROOF-034, NC-GYM-CARD-PROOF-035, NC-GYM-CARD-PROOF-037, NC-GYM-CARD-PROOF-038, NC-GYM-CARD-PROOF-039
// @spec NC-GYM-CARD-PROOF-041, NC-GYM-CARD-PROOF-042, NC-GYM-CARD-PROOF-044, NC-GYM-CARD-PROOF-420, NC-GYM-CARD-PROOF-427
// @spec NC-GYM-CARD-PROOF-428, NC-GYM-CARD-PROOF-012
#[test]
fn a_finished_run_exits_0_and_its_text_is_what_its_files_say() {
    check_text_against_files(SHORT);
}

// The same over a stream with dead letters.
// @spec NC-GYM-CARD-PROOF-041, NC-GYM-CARD-PROOF-042, NC-GYM-CARD-PROOF-044
#[test]
fn a_finished_run_over_a_mutated_stream_prints_what_its_files_say() {
    check_text_against_files(HOSTILE);
}

fn check_text_against_files(which: usize) {
    let (dir, e) = finished(which);
    let m = Manifest::read(&dir.join("ingress.manifest")).unwrap();
    let (ingress, egress, dlq, export) = (read(dir.join("ingress.bin")), read(dir.join("egress.bin")), read(dir.join("dlq.bin")), read(dir.join("export.bin")));
    let header = savepoint::validate_bytes(&export).unwrap();
    let by_hand = scratch(&format!("export-by-hand-{}", NAMES[which])).join("x");
    savepoint::export(&dir.join("sp"), &by_hand).unwrap();
    assert!(export == read(by_hand), "export.bin is the savepoint export of the newest image");

    let barriers = tsv(dir, "epoch").len();
    let ticks = records(&ingress).iter().filter(|r| r.status_flag == status::TICK).count();
    let letters = records(&dlq);
    let reasons: String = (1..=11).map(|n| format!(" {n}:{}", letters.iter().filter(|r| r.dlq_reason == n).count())).collect();
    let hash = |b: &[u8]| hex(&sha256(b));
    let want = format!(
        "identity   {}\nstream     {} records, {barriers} epochs, {ticks} ticks\nstart      fresh\n{}egress     {} records  {}\ndlq        {} records  {} {reasons}\nexport     epoch {}, {} bytes  {}\ndigest     {}\n",
        hex(&stream_identity(&read(dir.join("ingress.manifest")))),
        ingress.len() / 128,
        state_lines(&export, &m.params, m.statements_per_account as usize),
        egress.len() / 128,
        hash(&egress),
        letters.len(),
        hash(&dlq),
        header.epoch_id,
        export.len(),
        hash(&export),
        hex(&digest::digest(&egress, &dlq, &export)),
    );
    assert_eq!(e.out, want);
    assert_eq!(text(dir.join("digest.txt")), e.out);

    let report = on_dir(dir, "report summary {}");
    assert_eq!((report.code, report.out), (Some(0), state_lines(&export, &m.params, m.statements_per_account as usize)));
    if which == HOSTILE {
        // The dead letters fail their own CRC, and no command minds.
        assert!(letters.iter().any(|r| r.record_flags & 1 == 1 && record_crc32(r) != r.record_crc32));
        assert_eq!(on_dir(dir, "compare {}").code, Some(0));
        assert_eq!(on_dir(&copy(dir, "crc-check"), "check {}").code, Some(0));
    } else {
        assert_eq!((barriers, letters.len()), (9, 0));
    }
}

// @spec NC-GYM-CARD-PROOF-043
#[test]
fn the_counts_follow_the_export_and_nothing_else() {
    let dir = copy(stream(SHORT), "counts");
    assert_eq!(on_dir(&dir, "run --dir {} --keep-images 5").code, Some(0));
    let input = SummaryInput { barriers: 9, resume: ResumePoint { resumed: false, epoch: 0, first_record: 0 }, checked: None, skipped: vec![], kept: None };
    let last = digest::summary(&dir, &input).unwrap();
    assert_eq!(last, text(finished(SHORT).0.join("digest.txt")));
    let fifth = read(dir.join("images/epoch-5.img"));
    std::fs::write(dir.join("export.bin"), &fifth).unwrap();
    let m = Manifest::read(&dir.join("ingress.manifest")).unwrap();
    let earlier = digest::summary(&dir, &input).unwrap();
    let lines = state_lines(&fifth, &m.params, m.statements_per_account as usize);
    assert!(earlier.contains(&lines) && !last.contains(&lines), "{earlier}");
}

// @spec NC-GYM-CARD-PROOF-024, NC-GYM-CARD-PROOF-028, NC-GYM-CARD-PROOF-040, NC-GYM-CARD-PROOF-045, NC-GYM-CARD-PROOF-066
#[test]
fn a_run_resumed_after_a_kill_prints_the_same_text_but_for_the_line_start() {
    check_a_resumed_run(SHORT);
}

// The same over a stream with dead letters.
// @spec NC-GYM-CARD-PROOF-024, NC-GYM-CARD-PROOF-045
#[test]
fn a_resumed_run_over_a_mutated_stream_prints_the_same_text_but_for_the_line_start() {
    check_a_resumed_run(HOSTILE);
}

fn check_a_resumed_run(which: usize) {
    let (dir, fourth) = interrupted(which, &format!("resumed-{}", NAMES[which]));
    assert_eq!(tsv(&dir, "life"), [["life", "0", "0", "0"]]);
    let id = checkpoints(&dir)[3].1;
    let e = on_dir(&dir, "run --dir {}");
    assert_eq!(e.code, Some(0), "{e:?}");
    assert_eq!(e.line("start"), format!("resumed from epoch {id} at record {}", fourth + 1));
    assert_eq!(tsv(&dir, "life")[1], ["life".into(), "1".into(), id.to_string(), (fourth + 1).to_string()]);
    let but_start = |t: &str| t.lines().filter(|l| !l.starts_with("start ")).map(str::to_owned).collect::<Vec<_>>();
    assert_eq!(but_start(&e.out), but_start(&finished(which).1.out));
    // Started again when there is nothing left to do, it resumes at the last barrier and commits nothing.
    let again = on_dir(&dir, "run --dir {}");
    assert_eq!((again.code, but_start(&again.out)), (Some(0), but_start(&e.out)));
    assert_eq!(text(dir.join("digest.txt")), again.out, "`digest.txt` is that of the last run");
    let lives = tsv(&dir, "life");
    assert_eq!((lives.len(), &*lives[2][1]), (3, "2"));
}

// ---- epochs.tsv ----

// @spec NC-GYM-CARD-PROOF-022, NC-GYM-CARD-PROOF-024, NC-GYM-CARD-PROOF-025
#[test]
fn a_run_records_its_resume_point_and_every_commit_with_the_header_it_wrote() {
    let dir = copy(stream(SHORT), "epochs");
    assert_eq!(on_dir(&dir, "run --dir {} --keep-images all").code, Some(0));
    assert!(text(dir.join("epochs.tsv")).starts_with("format 1\nlife\t0\t0\t0\nepoch\tclosed\t0\t1\t"));
    let lines = tsv(&dir, "epoch");
    let positions = checkpoints(&dir);
    assert_eq!(lines.len(), positions.len());
    for (line, (position, id)) in lines.iter().zip(positions) {
        let image = read(dir.join(format!("images/epoch-{id}.img")));
        let h = savepoint::validate_bytes(&image).unwrap();
        let numbers = [id, position + 1, h.egress_record_offset, h.dlq_record_offset].map(|n| n.to_string());
        assert_eq!(line[..3], ["epoch", "closed", "0"]);
        assert_eq!(line[3..7], numbers);
        assert_eq!(line[7..], [hex(&h.state_root), hex(&image[..128])]);
    }
}

// @spec NC-GYM-CARD-PROOF-026, NC-GYM-CARD-PROOF-027, NC-GYM-CARD-PROOF-028
#[test]
fn a_restored_epoch_without_a_line_gets_one_from_the_life_that_restores_it() {
    let dir = copy(&finished(SHORT).0, "restored-line");
    let all = text(dir.join("epochs.tsv"));
    // A kill in the middle of the append leaves the last line partial.
    std::fs::write(dir.join("epochs.tsv"), &all[..all.len() - 300]).unwrap();
    let e = on_dir(&dir, "run --dir {}");
    assert_eq!(e.code, Some(0), "{e:?}");
    let last = tsv(&finished(SHORT).0, "epoch").pop().unwrap();
    let kept: String = all.lines().take(all.lines().count() - 1).map(|l| format!("{l}\n")).collect();
    let restored = format!("epoch\trestored\t1\t{}\n", last[3..].join("\t"));
    assert_eq!(text(dir.join("epochs.tsv")), format!("{kept}life\t1\t{}\t{}\n{restored}", last[3], last[4]));
    // The next life finds the line and adds none.
    assert_eq!(on_dir(&dir, "run --dir {}").code, Some(0));
    assert!(text(dir.join("epochs.tsv")).ends_with(&format!("{restored}life\t2\t{}\t{}\n", last[3], last[4])));
}

// @spec NC-GYM-CARD-PROOF-029
#[test]
fn a_run_that_cannot_append_to_epochs_tsv_ends_with_74_at_once() {
    // Longer than any file the run writes, and the limit on file sizes is exactly its length, or leaves room for
    // the `life` line, so that the first `epoch` line fails.
    let tsv = format!("format 1\n{}", "life\t0\t0\t0\n".repeat(200_000));
    let life = "life\t200000\t0\t0\n";
    for (what, written, commits) in [("life line", "", 0), ("epoch line", life, 1)] {
        let dir = copy(stream(SHORT), "append-fails");
        std::fs::write(dir.join("epochs.tsv"), &tsv).unwrap();
        let e = run_limited(&dir, tsv.len() + written.len());
        assert_eq!(e.code, Some(74), "{what}: {e:?}");
        assert!(e.last_error_line().contains("NC-E-IO"), "{what}: {e:?}");
        assert_eq!(e.out, "", "{what}");
        assert!(text(dir.join("epochs.tsv")) == format!("{tsv}{written}"), "{what}");
        let images = ["sp.a", "sp.b"].iter().filter(|f| dir.join(f).exists()).count();
        assert_eq!(images, commits, "{what}: nothing was committed after the line that could not be written");
    }
}

/// `run --dir` on a directory with a limit on the size of the files it writes, which it meets as an error.
fn run_limited(dir: &Path, bytes: usize) -> Ended {
    let script = r#"trap "" XFSZ; exec prlimit --fsize="$1" "$2" run --dir "$3""#;
    finish(Command::new("sh").args(["-c", script, "sh", &bytes.to_string(), EXE]).arg(dir))
}

// An `epoch` line says that an epoch is committed, so a commit that failed has none.
// @spec NC-GYM-CARD-PROOF-025, NC-GYM-CARD-PROOF-419
#[test]
fn a_commit_that_fails_leaves_no_epoch_line() {
    let dir = copy(stream(SHORT), "commit-fails");
    // Less than one image of the stream's slots.
    let e = run_limited(&dir, 65_536);
    assert_eq!(e.code, Some(74), "{e:?}");
    assert!(e.last_error_line().contains("NC-E-IO"), "{e:?}");
    assert_eq!(text(dir.join("epochs.tsv")), "format 1\nlife\t0\t0\t0\n");
}

// ---- kept images ----

// @spec NC-GYM-CARD-PROOF-030, NC-GYM-CARD-PROOF-031, NC-GYM-CARD-PROOF-423, NC-GYM-CARD-PROOF-424
#[test]
fn kept_images_are_complete_copies_of_the_selected_epochs_put_in_place_by_a_rename() {
    let dir = copy(stream(SHORT), "keep");
    std::fs::create_dir(dir.join("images")).unwrap();
    std::fs::write(dir.join("images/epoch-1.img"), b"older").unwrap();
    // A second name of the old file: a copy written in place would change what it shows.
    std::fs::hard_link(dir.join("images/epoch-1.img"), dir.join("witness")).unwrap();
    let e = on_dir(&dir, "run --dir {} --keep-images all");
    assert_eq!((e.code, e.line("kept")), (Some(0), "9 of 9 images"));
    assert_eq!(read(dir.join("witness")), b"older");
    assert_eq!(std::fs::read_dir(dir.join("images")).unwrap().count(), 9, "no temporary file is left");
    for id in 1..=9 {
        let h = savepoint::validate_bytes(&read(dir.join(format!("images/epoch-{id}.img")))).unwrap();
        assert_eq!(h.epoch_id, id);
    }
    assert!(read(dir.join("images/epoch-9.img")) == read(dir.join("export.bin")));

    let dir = copy(stream(SHORT), "keep-list");
    let e = on_dir(&dir, "run --dir {} --keep-images 7,2");
    assert_eq!((e.code, e.line("kept")), (Some(0), "2 of 2 images"));
    let names: Vec<PathBuf> = tree(&dir.join("images")).into_keys().collect();
    assert_eq!(names, [PathBuf::from("epoch-2.img"), PathBuf::from("epoch-7.img")]);
}

// @spec NC-GYM-CARD-PROOF-032, NC-GYM-CARD-PROOF-424, NC-GYM-CARD-PROOF-425, NC-GYM-CARD-PROOF-015
#[test]
fn a_restored_epoch_is_copied_and_epochs_of_the_past_make_the_run_incomplete() {
    let dir = copy(&finished(SHORT).0, "keep-late");
    let e = on_dir(&dir, "run --dir {} --keep-images 9");
    assert_eq!((e.code, e.line("kept")), (Some(0), "1 of 1 images"), "{e:?}");
    assert!(read(dir.join("images/epoch-9.img")) == read(dir.join("export.bin")));
    let e = on_dir(&dir, "run --dir {} --keep-images all");
    assert_eq!((e.code, e.line("kept")), (Some(2), "1 of 9 images"), "{e:?}");
    assert!(!e.err.trim().is_empty(), "stderr says what was not done");
}

// @spec NC-GYM-CARD-PROOF-422
#[test]
fn an_epoch_to_keep_that_is_no_barrier_ends_the_run_before_the_engine_starts() {
    let dir = copy(stream(SHORT), "keep-unknown");
    let before = tree_but_locks(&dir);
    let e = on_dir(&dir, "run --dir {} --keep-images 2,10");
    assert_eq!(e.code, Some(64), "{e:?}");
    assert!(e.last_error_line().contains("10"), "{e:?}");
    assert_eq!(tree_but_locks(&dir), before);
}

// @spec NC-GYM-CARD-PROOF-033
#[test]
fn a_run_that_cannot_copy_an_image_ends_with_74_at_once() {
    let dir = copy(stream(SHORT), "copy-fails");
    std::fs::create_dir(dir.join("images")).unwrap();
    let writable = |yes: bool| std::fs::set_permissions(dir.join("images"), std::os::unix::fs::PermissionsExt::from_mode(if yes { 0o755 } else { 0o555 })).unwrap();
    writable(false);
    let e = on_dir(&dir, "run --dir {} --keep-images 3");
    writable(true);
    assert_eq!(e.code, Some(74), "{e:?}");
    assert!(e.last_error_line().contains("NC-E-IO"), "{e:?}");
    assert_eq!(e.out, "");
    let last = tsv(&dir, "epoch").pop().unwrap();
    assert_eq!(last[3], "3", "it ended at the commit whose image it could not copy");
}

// ---- streams that are not well formed ----

// @spec NC-GYM-CARD-PROOF-034, NC-GYM-CARD-PROOF-035, NC-GYM-CARD-PROOF-051, NC-GYM-CARD-PROOF-054, NC-GYM-CARD-PROOF-067
// @spec NC-GYM-CARD-PROOF-421, NC-GYM-CARD-PROOF-014
#[test]
fn an_edited_stream_whose_barriers_were_silenced_fails_and_still_leaves_its_export_and_digest() {
    for (name, counts) in [("raised-base", RecordCountChoice::Base), ("raised-file", RecordCountChoice::File)] {
        let dir = edited(name, counts, raise_fifth_epoch);
        let e = on_dir(&dir, "run --dir {}");
        assert_eq!(e.code, Some(1), "{e:?}");
        // The last commit is not at the end, the last epoch is not the manifest's, the oracle accepts fewer
        // barriers than the manifest promises, and the sinks hold more than the last commit covers.
        let header = savepoint::validate_bytes(&read(dir.join("export.bin"))).unwrap();
        let sink = |f: &str, required: u64| format!("records in {f}: required {required} by the export's header, found {}", read(dir.join(f)).len() / 128);
        let records = read(dir.join("ingress.bin")).len() / 128;
        let committed = checkpoints(&dir)[4].0 + 1;
        let required = [
            format!("LastCommit: required {}, found {committed}", records - 1),
            format!("LastEpoch: required 9, found {}", 1u64 << 40),
            "barrier list: required 9 entries by the manifest, found 5".to_owned(),
            sink("egress.bin", header.egress_record_offset),
            sink("dlq.bin", header.dlq_record_offset),
        ];
        assert_eq!(e.failed(), required, "{e:?}");
        assert_eq!(e.out.lines().last().unwrap(), format!("digest     {}", e.line("digest")));
        assert_eq!(text(dir.join("digest.txt")), e.out);
        assert_eq!(savepoint::validate_bytes(&read(dir.join("export.bin"))).unwrap().epoch_id, 1 << 40);
    }
}

// @spec NC-GYM-CARD-PROOF-052, NC-GYM-CARD-PROOF-053, NC-GYM-CARD-PROOF-420
#[test]
fn a_stream_that_lost_a_checkpoint_passes_by_the_oracles_numbers() {
    let dir = edited("lost-checkpoint", RecordCountChoice::File, |all| {
        let third = all.iter().enumerate().filter(|(_, r)| r.status_flag == status::CHECKPOINT).nth(2).unwrap().0;
        all.remove(third);
    });
    let e = on_dir(&dir, "run --dir {}");
    assert_eq!(e.code, Some(0), "{e:?}");
    assert!(e.line("stream").contains(" 8 epochs"), "{e:?}");
    assert!(e.line("export").starts_with("epoch 9,"), "{e:?}");
    // The same file under its base's counts promised nine barriers.
    let dir = edited("lost-checkpoint-base", RecordCountChoice::Base, |all| {
        let third = all.iter().enumerate().filter(|(_, r)| r.status_flag == status::CHECKPOINT).nth(2).unwrap().0;
        all.remove(third);
    });
    let e = on_dir(&dir, "run --dir {}");
    assert_eq!((e.code, e.failed()), (Some(1), vec!["barrier list: required 9 entries by the manifest, found 8"]), "{e:?}");
}

// The stream has as few other faults as one without an image can have. One CHECKPOINT is gone, so that the manifest
// promises no number of barriers; the others are there, since `start` refuses a stream that does not end in one, and
// are rejected. What fails beside the check of this requirement is the engine's `LastCommit`, which fails after every
// run without an image (NC-GYM-CARD-ENGINE-RUN-083): the exit code alone cannot show this check, its line does.
// @spec NC-GYM-CARD-PROOF-426, NC-GYM-CARD-PROOF-053
#[test]
fn a_run_after_which_no_image_exists_prints_no_digest_and_exits_1() {
    let dir = edited("no-commit", RecordCountChoice::File, |all| {
        let first = all.iter().position(|r| r.status_flag == status::CHECKPOINT).unwrap();
        all.remove(first);
        all.iter_mut().filter(|r| r.status_flag == status::CHECKPOINT).for_each(|r| r.record_crc32 ^= 1);
    });
    let records = read(dir.join("ingress.bin")).len() / 128;
    let e = on_dir(&dir, "run --dir {}");
    assert_eq!(e.code, Some(1), "{e:?}");
    let last_commit = format!("LastCommit: required {}, found no image", records - 1);
    let no_image = "savepoint image after the run: required a valid one, found none; there is no digest";
    assert_eq!(e.failed(), [&*last_commit, no_image], "{e:?}");
    assert!(!e.out.lines().any(|l| l.starts_with("digest")), "{e:?}");
    assert!(!dir.join("sp.a").exists() && !dir.join("export.bin").exists());
}

// ---- which stream is run, and refusals ----

// @spec NC-GYM-CARD-PROOF-046
#[test]
fn a_directory_without_a_manifest_gets_the_stream_the_flags_name_whatever_unfinished_files_it_holds() {
    let all = ["ingress.bin", "ingress.bin.tmp", "ingress.manifest.tmp"];
    for (i, leftovers) in [&all[..0], &all[..1], &all[1..2], &all[2..], &all[..]].into_iter().enumerate() {
        let dir = scratch(&format!("unfinished-{i}"));
        for f in leftovers {
            std::fs::write(dir.join(f), b"unfinished").unwrap();
        }
        let e = on_dir(&dir, "run --fixture short --dir {}");
        assert_eq!((e.code, &e.out), (Some(0), &finished(SHORT).1.out), "{leftovers:?}");
        for f in ["ingress.bin", "ingress.manifest"] {
            assert!(read(dir.join(f)) == read(stream(SHORT).join(f)), "{leftovers:?}: {f}");
        }
    }
}

// @spec NC-GYM-CARD-PROOF-047, NC-GYM-CARD-PROOF-048
#[test]
fn a_directory_with_a_manifest_runs_its_own_stream_and_accepts_flags_that_name_it() {
    check_agreeing_flags(SHORT);
}

// The same over a stream with dead letters.
// @spec NC-GYM-CARD-PROOF-047, NC-GYM-CARD-PROOF-048
#[test]
fn a_directory_with_a_mutated_stream_accepts_flags_that_name_it() {
    check_agreeing_flags(HOSTILE);
}

fn check_agreeing_flags(which: usize) {
    let (dir, plain) = finished(which);
    assert_eq!(plain.line("identity"), hex(&stream_identity(&read(dir.join("ingress.manifest")))));
    let dir = copy(stream(which), &format!("agreeing-{}", NAMES[which]));
    let e = on_dir(&dir, &format!("run --fixture {} --dir {{}}", NAMES[which]));
    assert_eq!((e.code, &e.out), (Some(0), &plain.out));
}

/// Changes a directory, given its path.
pub type Prepare = fn(&Path);

pub fn lose(dir: &Path, files: &[&str]) {
    files.iter().for_each(|f| std::fs::remove_file(dir.join(f)).unwrap());
}

// Each row changes a copy of a finished run and names the command and the refusal. `lock` of the engine leaf and
// `command.lock` have one code name.
// @spec NC-GYM-CARD-PROOF-016, NC-GYM-CARD-PROOF-023, NC-GYM-CARD-PROOF-048, NC-GYM-CARD-PROOF-055, NC-GYM-CARD-PROOF-056
// @spec NC-GYM-CARD-PROOF-057, NC-GYM-CARD-PROOF-484, NC-GYM-CARD-PROOF-485, NC-GYM-CARD-PROOF-419
#[test]
fn a_refused_run_names_its_reason_last_and_leaves_every_file_as_it_was() {
    let nothing: Prepare = |_| ();
    let untag: Prepare = |d| {
        for f in ["sp.a", "sp.b"] {
            let bytes = read(d.join(f));
            let h = savepoint::validate_bytes(&bytes).unwrap();
            let table = StateTable::new(h.slot_count);
            table.load(&bytes[4_096..4_096 + 64 * h.slot_count as usize]);
            let mut slot = table.read_slot(0);
            slot[..8].fill(0);
            table.write_slot(0, &slot);
            let header = savepoint::CommitHeader {
                epoch_id: h.epoch_id,
                ingress_record_offset: h.ingress_record_offset,
                egress_record_offset: h.egress_record_offset,
                dlq_record_offset: h.dlq_record_offset,
                barrier_timestamp_ns: h.barrier_timestamp_ns,
                slab_write_offset: h.slab_write_offset,
            };
            std::fs::write(d.join(f), savepoint::image(&table, h.profile_id, &header)).unwrap();
        }
    };
    refused_rows("refused", &[
        (SHORT, nothing, "run --dir {} --fixture golden", 65, &["CARD-E-STREAM-DIFFERS"]),
        (SHORT, nothing, "run --dir {} --fixture hostile-short", 65, &["CARD-E-STREAM-DIFFERS"]),
        (SHORT, nothing, "run --dir {} --world slice", 65, &["CARD-E-STREAM-DIFFERS"]),
        (SHORT, |d| lose(d, &["ingress.manifest"]), "run --dir {}", 65, &["CARD-E-STREAM-LOST"]),
        (SHORT, |d| lose(d, &["ingress.manifest", "sp.a", "sp.b"]), "run --dir {} --fixture short", 65, &["CARD-E-STREAM-LOST"]),
        (SHORT, |d| lose(d, &["ingress.manifest", "sp.a", "epochs.tsv"]), "run --dir {} --fixture short", 65, &["CARD-E-STREAM-LOST"]),
        (SHORT, |d| std::fs::write(d.join("epochs.tsv"), "format 2\n").unwrap(), "run --dir {}", 65, &["CARD-E-EVIDENCE"]),
        (SHORT, |d| std::fs::write(d.join("epochs.tsv"), text(d.join("epochs.tsv")).replace("epoch\tclosed\t0\t9\t", "epoch\tclosed\t0\t1\t")).unwrap(), "run --dir {}", 65, &["CARD-E-EVIDENCE"]),
        (SHORT, |d| lose(d, &["sp.a", "sp.b"]), "run --dir {}", 65, &["CARD-E-IMAGES-LOST", "sp.a", "sp.b", "card-year run --fresh"]),
        (SHORT, |d| flip(d.join("ingress.bin"), 200), "run --dir {}", 65, &["CARD-E-INGRESS-MISMATCH"]),
        (SHORT, |d| lose(d, &["ingress.bin"]), "run --dir {}", 66, &["NC-E-INPUT-MISSING"]),
        (SHORT, |d| lose(d, &["egress.bin"]), "run --dir {}", 65, &["CARD-E-SINK-MISSING"]),
        (SHORT, untag, "run --dir {}", 65, &["CARD-E-IMAGE-UNTAGGED", "card-year run --fresh"]),
        (SHORT, |d| ["sp.a", "sp.b"].iter().for_each(|f| flip(d.join(f), 5_000)), "run --dir {}", 65, &["NC-E-SAVEPOINT-INVALID"]),
        (SHORT, nothing, "run --dir {} --batch 0", 64, &["NC-E-USAGE"]),
    ]);
}

// @spec NC-GYM-CARD-PROOF-048
#[test]
fn a_mutated_stream_is_refused_for_flags_that_ask_for_its_base_or_for_other_mutations() {
    refused_rows(
        "refused-mutated",
        &[
            (HOSTILE, |_| (), "run --dir {} --fixture short", 65, &["CARD-E-STREAM-DIFFERS"]),
            (HOSTILE, |_| (), "run --dir {} --fixture hostile", 65, &["CARD-E-STREAM-DIFFERS"]),
        ],
    );
}

/// Which stream, what is done to its finished directory, the command, its exit code and what its last line names.
pub type Refusal<'a> = (usize, Prepare, &'a str, i32, &'a [&'a str]);

pub fn refused_rows(name: &str, rows: &[Refusal]) {
    for (i, &(which, prepare, line, exit, parts)) in rows.iter().enumerate() {
        let dir = copy(&finished(which).0, name);
        prepare(&dir);
        let before = tree_but_locks(&dir);
        let e = on_dir(&dir, line);
        assert_eq!(e.code, Some(exit), "row {i}: {e:?}");
        for part in parts {
            assert!(e.last_error_line().contains(part), "row {i}: {part} is missing from the last line: {e:?}");
        }
        assert_eq!(e.out, "", "row {i}");
        assert_eq!(tree_but_locks(&dir), before, "row {i}: a file changed");
    }
}

// @spec NC-GYM-CARD-PROOF-540, NC-GYM-CARD-PROOF-016
#[test]
fn a_broken_input_is_reported_as_check_inputs_reports_it_before_anything_else_is_judged() {
    let rows: [Prepare; 5] = [
        |d| std::fs::write(d.join("ingress.manifest"), "no manifest").unwrap(),
        |d| flip(d.join("ingress.bin"), 200),
        |d| lose(d, &["ingress.bin"]),
        |d| std::fs::write(d.join("ingress.bin"), b"").unwrap(),
        // A manifest that parses and describes another stream than the flags name, beside a broken ingress.
        |d| {
            let e = on_dir(&d.join("other"), "generate --accounts 3 --end-date 2028-01-02 --dir {}");
            assert_eq!(e.code, Some(0), "{e:?}");
            std::fs::copy(d.join("other/ingress.manifest"), d.join("ingress.manifest")).unwrap();
        },
    ];
    for (i, prepare) in rows.into_iter().enumerate() {
        let dir = copy(stream(SHORT), "inputs");
        prepare(&dir);
        let want = check_inputs(&dir, &Options::default()).unwrap_err();
        // Flags that disagree and an `epochs.tsv` that would be refused must not be noticed first.
        std::fs::write(dir.join("epochs.tsv"), "format 2\n").unwrap();
        for line in ["run --dir {}", "run --dir {} --fixture golden"] {
            let e = on_dir(&dir, line);
            assert_eq!(e.code, Some(want.exit_code), "row {i}: {e:?}");
            assert!(e.last_error_line().contains(want.code) && e.last_error_line().contains(&want.detail), "row {i}: {e:?}");
        }
    }
}

/// A partition is judged by the version of the manifest, and so after everything `check_inputs` says of the manifest.
// @spec NC-GYM-CARD-PROOF-540, NC-GYM-CARD-ENGINE-RUN-045
#[test]
fn a_manifest_that_is_refused_is_refused_for_itself_whatever_partition_the_run_or_a_plan_has() {
    fn relabel(d: &Path, version: u32) {
        let changed = restated(&text(d.join("ingress.manifest")), |t| t.replace("\nrules_version = 1\n", &format!("\nrules_version = {version}\n")));
        std::fs::write(d.join("ingress.manifest"), changed).unwrap();
    }
    let rows: [(Prepare, &str); 6] = [
        (|d| relabel(d, 0), "rules_version is 0,"),
        (|d| relabel(d, 5), "CARD-E-MANIFEST"),
        (|d| relabel(d, 6), "rules_version is 6,"),
        (|d| std::fs::write(d.join("ingress.manifest"), "no manifest").unwrap(), "CARD-E-MANIFEST"),
        (|d| lose(d, &["ingress.bin"]), "NC-E-INPUT-MISSING"),
        // The partition is judged before the stream, a plan only for a stream that is accepted.
        (|d| flip(d.join("ingress.bin"), 200), "CARD-E-INGRESS-MISMATCH"),
    ];
    for (i, (prepare, named)) in rows.into_iter().enumerate() {
        for partition in ["3", "1,1,1", "4", "2,2"] {
            let sizes = partition.split(',').map(|n| n.parse().unwrap()).collect();
            let options = Options { topology: Topology { partition: Some(sizes), ..Topology::default() }, ..Options::default() };
            let plan = format!("run --dir {{}} --kill-at commit:2:9:57@{partition}/b7/r2/v1+0,0,0x0000000000000000");
            let given = format!("run --dir {{}} --partition {partition}");
            for (line, options) in [(given.clone(), &options), (format!("{given} --fresh"), &options), (plan, &Options::default())] {
                let dir = copy(&finished(SHORT).0, "refused-manifest");
                prepare(&dir);
                let want = check_inputs(&dir, options).unwrap_err();
                let misfit = i == 5 && want.exit_code == 64;
                assert!(misfit || format!("{} {}", want.code, want.detail).contains(named), "row {i}: {want}");
                let before = tree_but_locks(&dir);
                let e = on_dir(&dir, &line);
                assert_eq!(e.code, Some(want.exit_code), "row {i}, `{line}`: {e:?}");
                assert!(e.last_error_line().contains(want.code) && e.last_error_line().contains(&want.detail), "row {i}, `{line}`: {e:?}");
                assert_eq!(tree_but_locks(&dir), before, "row {i}, `{line}`: a file changed");
            }
        }
    }
}

/// The look at the manifest for a partition's sake reports nothing but a partition: of two faults the same one is named
/// with a partition as without.
// @spec NC-GYM-CARD-PROOF-540
#[test]
fn a_partition_that_fits_does_not_bring_the_refusal_of_a_manifest_forward() {
    let dir = copy(&finished(SHORT).0, "two-faults");
    std::fs::write(dir.join("ingress.manifest"), "no manifest").unwrap();
    std::fs::remove_file(dir.join("egress.bin")).unwrap();
    std::fs::create_dir(dir.join("egress.bin")).unwrap();
    let before = tree_but_locks(&dir);
    let without = on_dir(&dir, "run --dir {}");
    assert!(without.code != Some(0) && without.last_error_line().contains("egress.bin"), "{without:?}");
    for given in ["--partition 1,1,1", "--kill-at commit:2:9:57@1,2/b7/r2/v1+0,0,0x0000000000000000"] {
        let with = on_dir(&dir, &format!("run --dir {{}} {given}"));
        assert_eq!((with.code, with.last_error_line()), (without.code, without.last_error_line()), "{given}");
    }
    assert_eq!(tree_but_locks(&dir), before);
}

// @spec NC-GYM-CARD-PROOF-533
#[test]
fn report_check_and_compare_refuse_a_broken_stream_before_they_read_the_run() {
    let dir = copy(&finished(SHORT).0, "read-only-commands");
    flip(dir.join("ingress.bin"), 200);
    // Each of these would be an error of its own.
    for f in ["sp.a", "sp.b", "epochs.tsv", "egress.bin"] {
        std::fs::write(dir.join(f), b"nonsense").unwrap();
    }
    let before = tree_but_locks(&dir);
    for line in ["report summary {}", "report statements {}", "report decisions {} --account 1", "check {}", "compare {}"] {
        let e = on_dir(&dir, line);
        assert_eq!(e.code, Some(65), "`{line}`: {e:?}");
        assert!(e.last_error_line().contains("CARD-E-INGRESS-MISMATCH"), "`{line}`: {e:?}");
        assert_eq!(tree_but_locks(&dir), before, "`{line}`");
    }
}

// @spec NC-GYM-CARD-PROOF-536, NC-GYM-CARD-PROOF-537
#[test]
fn report_check_and_compare_refuse_the_image_of_another_run_in_a_run_directory() {
    // The images of `hostile-short`, which has the slot count of `short`, under the stream of `short`.
    let dir = copy(&finished(SHORT).0, "foreign-image");
    for f in ["sp.a", "sp.b"] {
        std::fs::copy(finished(HOSTILE).0.join(f), dir.join(f)).unwrap();
    }
    for line in ["report summary {}", "check {}", "compare {}"] {
        let e = on_dir(&dir, line);
        assert_eq!(e.code, Some(65), "`{line}`: {e:?}");
        assert!(e.last_error_line().contains("CARD-E-IMAGE-FOREIGN"), "`{line}`: {e:?}");
    }
    // One foreign image beside the last recorded one: known by its run tag, or, of a later epoch, by its slot count.
    let run = &finished(SHORT).0;
    let [_, older] = newer_and_older(run);
    let foreign = [("sp.a", read(finished(HOSTILE).0.join("sp.a"))), ("sp.b", read(finished(HOSTILE).0.join("sp.b"))), ("slot count", plain_image(40))];
    for (what, image) in foreign {
        let dir = copy(run, "one-foreign-image");
        std::fs::write(dir.join(older), image).unwrap();
        for line in ["report summary {}", "report statements {}", "check {}", "check {} --epoch 9"] {
            let e = on_dir(&dir, line);
            assert_eq!(e.code, Some(65), "{what}, `{line}`: {e:?}");
            assert!(e.last_error_line().contains("CARD-E-IMAGE-FOREIGN"), "{what}, `{line}`: {e:?}");
        }
    }
}

// The command stands between its first reading of `epochs.tsv` and the older image while the run records epoch 9.
// @spec NC-GYM-CARD-PROOF-1024
#[test]
fn a_command_beside_a_run_that_records_an_epoch_meanwhile_reads_the_images_again() {
    let run = &finished(SHORT).0;
    let [_, older] = newer_and_older(run);
    for line in ["export {}", "check {}", "report summary {}"] {
        let dir = copy(run, "recorded-meanwhile");
        let whole = text(dir.join("epochs.tsv"));
        let earlier: String = whole.split_inclusive('\n').filter(|l| !(l.starts_with("epoch\t") && l.split('\t').nth(3) == Some("9"))).collect();
        assert_ne!(earlier, whole);
        std::fs::write(dir.join("epochs.tsv"), earlier).unwrap();
        std::fs::remove_file(dir.join(older)).unwrap();
        mkfifo(&dir.join(older));
        let args: Vec<String> = line.split(' ').map(|a| a.replace("{}", dir.to_str().unwrap())).collect();
        let stopped = Stopped::at_fifo(Command::new(EXE).args(&args), &dir.join(older), true);
        std::fs::write(dir.join("epochs.tsv"), &whole).unwrap();
        std::fs::copy(run.join(older), dir.join("whole")).unwrap();
        std::fs::rename(dir.join("whole"), dir.join(older)).unwrap();
        let e = stopped.go_on();
        assert_eq!(e.code, Some(0), "`{line}`: {e:?}");
        assert!(!e.out.contains("epoch 8") && !e.out.contains("no valid image") && !e.out.contains("not a valid"), "`{line}`: {e:?}");
    }
}

/// The savepoint file of a finished run with the greater epoch id, and the other one.
fn newer_and_older(dir: &Path) -> [&'static str; 2] {
    let epoch = |f: &str| savepoint::validate_bytes(&read(dir.join(f))).unwrap().epoch_id;
    if epoch("sp.a") > epoch("sp.b") { ["sp.a", "sp.b"] } else { ["sp.b", "sp.a"] }
}

/// Every report over a directory.
const REPORTS: [&str; 3] = ["summary", "statements", "decisions"];

/// What a report prints for one image of the directory, given as an image.
fn report_of(dir: &Path, kind: &str, image: &str) -> String {
    let e = on_dir(dir, &format!("report {kind} {{}}/{image} --manifest {{}}/ingress.manifest"));
    assert_eq!(e.code, Some(0), "{e:?}");
    e.out
}

/// The lines a report over the directory prints before the report of `image`.
fn lines_before<'a>(e: &'a Ended, report: &str) -> Vec<&'a str> {
    e.out.strip_suffix(report).unwrap_or_else(|| panic!("not the report of that image: {e:?}")).lines().collect()
}

// @spec NC-GYM-CARD-PROOF-742, NC-GYM-CARD-PROOF-743, NC-GYM-CARD-PROOF-744
#[test]
fn a_report_of_an_older_epoch_than_the_last_committed_names_both_and_fails() {
    let run = &finished(SHORT).0;
    let [newer, older] = newer_and_older(run);
    let damages: [(&str, Prepare); 4] = [
        ("emptied", |f| std::fs::write(f, b"").unwrap()),
        ("cut", |f| std::fs::write(f, &read(f)[..5_000]).unwrap()),
        ("a slot byte changed", |f| flip(f.to_path_buf(), 4_096 + 70)),
        ("removed", |f| std::fs::remove_file(f).unwrap()),
    ];
    for (name, damage) in damages {
        let dir = copy(run, "report-older");
        damage(&dir.join(newer));
        for kind in REPORTS {
            let e = on_dir(&dir, &format!("report {kind} {{}}"));
            assert_eq!(e.code, Some(1), "{name}: {e:?}");
            let failed = e.failed();
            assert!(failed.len() == 1 && failed[0].contains("required epoch 9") && failed[0].contains("found epoch 8"), "{name}: {e:?}");
            let report = report_of(&dir, kind, older);
            let lines = lines_before(&e, &report);
            let (epoch, invalid) = lines.split_last().unwrap();
            assert!(epoch.contains("epoch 8") && epoch.contains(older), "{name}: {e:?}");
            match name {
                "removed" => assert!(invalid.is_empty(), "{e:?}"),
                _ => assert!(invalid.len() == 1 && invalid[0].contains(dir.join(newer).to_str().unwrap()), "{name}: {e:?}"),
            }
        }
    }
}

// What a kill during a commit leaves: the file torn, and no line of its epoch.
// @spec NC-GYM-CARD-PROOF-742, NC-GYM-CARD-PROOF-744, NC-GYM-CARD-PROOF-745
#[test]
fn a_report_beside_a_torn_file_of_an_epoch_that_was_not_committed_names_the_file_and_passes() {
    let run = &finished(SHORT).0;
    let [newer, older] = newer_and_older(run);
    // Torn is the file of epoch 9, before or after its line was written, or that of epoch 8, about to be replaced.
    for (name, torn, whole, epoch, line_9) in [("epoch 9 without a line", newer, older, "epoch 8", false), ("the older file", older, newer, "epoch 9", true)] {
        let dir = copy(run, "report-torn");
        flip(dir.join(torn), 4_096 + 70);
        if !line_9 {
            let all = text(dir.join("epochs.tsv"));
            let kept: String = all.split_inclusive('\n').filter(|l| !(l.starts_with("epoch\t") && l.split('\t').nth(3) == Some("9"))).collect();
            assert_ne!(kept, all);
            std::fs::write(dir.join("epochs.tsv"), kept).unwrap();
        }
        for kind in REPORTS {
            let e = on_dir(&dir, &format!("report {kind} {{}}"));
            assert_eq!((e.code, e.failed().len()), (Some(0), 0), "{name}: {e:?}");
            let report = report_of(&dir, kind, whole);
            let lines = lines_before(&e, &report);
            assert_eq!(lines.len(), 2, "{name}: {e:?}");
            assert!(lines[0].contains(dir.join(torn).to_str().unwrap()), "{name}: {e:?}");
            assert!(lines[1].contains(epoch) && lines[1].contains(whole), "{name}: {e:?}");
        }
    }
}

// @spec NC-GYM-CARD-PROOF-742
#[test]
fn a_report_without_a_valid_image_names_every_damaged_file_and_is_refused() {
    let dir = copy(&finished(SHORT).0, "report-none");
    for f in ["sp.a", "sp.b"] {
        flip(dir.join(f), 4_096 + 70);
    }
    let e = on_dir(&dir, "report summary {}");
    assert_eq!(e.code, Some(65), "{e:?}");
    assert!(e.last_error_line().contains("NC-E-SAVEPOINT-INVALID"), "{e:?}");
    let lines: Vec<&str> = e.out.lines().collect();
    assert!(lines.len() == 2 && lines[0].contains("sp.a") && lines[1].contains("sp.b"), "{e:?}");
}

// @spec NC-GYM-CARD-PROOF-746
#[test]
fn a_report_of_a_sound_run_holds_nothing_but_the_report_of_its_newest_image() {
    let dir = copy(&finished(SHORT).0, "report-sound");
    let [newer, older] = newer_and_older(&dir);
    for files in ["both", "the newer alone"] {
        for kind in REPORTS {
            let e = on_dir(&dir, &format!("report {kind} {{}}"));
            assert_eq!((e.code, &e.out, &e.err[..]), (Some(0), &report_of(&dir, kind, newer), ""), "{files}");
        }
        let _ = std::fs::remove_file(dir.join(older));
    }
}

/// Lines to append to a sound `epochs.tsv` and the code name with which they are refused.
const MARKED: [(&[u8], &str); 5] = [
    (b"changed\n", "CARD-E-CHANGED"),
    (b"nonsense\n", "CARD-E-EVIDENCE"),
    // The one that stands first decides, but what is no text is malformed wherever it stands.
    (b"changed\nnonsense\n", "CARD-E-CHANGED"),
    (b"nonsense\nchanged\n", "CARD-E-EVIDENCE"),
    (b"changed\n\xff\n", "CARD-E-EVIDENCE"),
];

const SPEAKERS: [&str; 3] = ["export {}", "check {}", "report summary {}"];

/// Runs a command that has to end with `code` and, when it refuses, with `word` and every file as it was.
fn ends(dir: &Path, line: &str, code: i32, word: &str, case: &str) {
    let before = tree_but_locks(dir);
    let e = on_dir(dir, line);
    assert_eq!(e.code, Some(code), "{case}, `{line}`: {e:?}");
    if code > 1 {
        assert!(e.last_error_line().contains(word), "{case}, `{line}`: {e:?}");
        assert!(tree_but_locks(dir) == before, "{case}, `{line}`: a file was created, changed or removed");
    }
}

// Whatever `epochs.tsv` holds, a command that has no image to speak of says that.
// @spec NC-GYM-CARD-PROOF-417, NC-GYM-CARD-PROOF-418, NC-GYM-CARD-PROOF-994, NC-GYM-CARD-PROOF-1016, NC-GYM-CARD-PROOF-1022, NC-GYM-CARD-PROOF-1154
#[test]
fn a_directory_without_one_newest_valid_image_is_refused_alike_by_export_check_and_report() {
    let run = &finished(SHORT).0;
    let damages: [(&str, Prepare, i32, &str); 3] = [
        ("no image", |d| lose(d, &["sp.a", "sp.b"]), 66, "NC-E-INPUT-MISSING"),
        ("none valid", |d| ["sp.a", "sp.b"].iter().for_each(|f| std::fs::write(d.join(f), b"").unwrap()), 65, "NC-E-SAVEPOINT-INVALID"),
        ("one epoch twice", |d| std::fs::copy(d.join("sp.a"), d.join("sp.b")).map(|_| ()).unwrap(), 70, "NC-E-INVARIANT"),
    ];
    for (name, damage, code, word) in damages {
        for (marks, _) in [(&b""[..], "")].into_iter().chain(MARKED) {
            let dir = copy(run, "no-newest");
            damage(&dir);
            append(dir.join("epochs.tsv"), marks);
            for line in SPEAKERS {
                ends(&dir, line, code, word, &format!("{name}, {}", marks.escape_ascii()));
            }
        }
    }
}

// The other steps of the order: each state is one the commands refuse, or answer with exit 1 or 0, when `epochs.tsv` is sound.
// @spec NC-GYM-CARD-PROOF-009, NC-GYM-CARD-PROOF-536, NC-GYM-CARD-PROOF-537, NC-GYM-CARD-PROOF-721, NC-GYM-CARD-PROOF-743, NC-GYM-CARD-PROOF-745, NC-GYM-CARD-PROOF-746
// @spec NC-GYM-CARD-PROOF-994, NC-GYM-CARD-PROOF-1001, NC-GYM-CARD-PROOF-1011, NC-GYM-CARD-PROOF-1014, NC-GYM-CARD-PROOF-1016, NC-GYM-CARD-PROOF-1022, NC-GYM-CARD-PROOF-1154
#[test]
fn export_check_and_report_make_the_first_refusal_of_one_order() {
    let run = &finished(SHORT).0;
    let foreign = |d: &Path, from: [&str; 2]| ["sp.a", "sp.b"].iter().zip(from).for_each(|(to, from)| std::fs::copy(finished(HOSTILE).0.join(from), d.join(to)).map(|_| ()).unwrap());
    // How a directory with a sound `epochs.tsv` answers each command, and whether that comes before the lines of `epochs.tsv`.
    type Answer = (i32, &'static str, bool);
    const DONE: Answer = (0, "", false);
    const OLDER: Answer = (1, "", false);
    const FOREIGN: Answer = (65, "CARD-E-IMAGE-FOREIGN", true);
    const NOT_LAST: Answer = (65, "CARD-E-NOT-LAST", false);
    type Change<'a> = &'a dyn Fn(&Path);
    let states: [(&str, Change<'_>, [Answer; 3]); 9] = [
        ("sound", &|_| (), [DONE; 3]),
        ("the older file damaged", &|d| std::fs::write(d.join(newer_and_older(run)[1]), b"").unwrap(), [DONE; 3]),
        ("an older image alone", &|d| lose(d, &newer_and_older(run)[..1]), [NOT_LAST, OLDER, OLDER]),
        ("images of another run", &|d| foreign(d, ["sp.a", "sp.b"]), [NOT_LAST, FOREIGN, FOREIGN]),
        (
            "an image of another run and one that cannot be read",
            &|d| {
                foreign(d, ["sp.a", "sp.b"]);
                lose(d, &["sp.b"]);
                std::fs::create_dir(d.join("sp.b")).unwrap();
            },
            [(74, "NC-E-IO", true); 3],
        ),
        ("one epoch of another run twice", &|d| foreign(d, ["sp.a", "sp.a"]), [(70, "NC-E-INVARIANT", true), FOREIGN, FOREIGN]),
        // By its header the file is known as foreign before its slots are looked at.
        (
            "a damaged file with the header of another world alone",
            &|d| {
                lose(d, &["sp.a", "sp.b"]);
                std::fs::write(d.join("sp.a"), plain_image(40)).unwrap();
                flip(d.join("sp.a"), 4_096 + 70);
            },
            [(65, "NC-E-SAVEPOINT-INVALID", true), FOREIGN, FOREIGN],
        ),
        ("no dead letters", &|d| lose(d, &["dlq.bin"]), [DONE, (66, "dlq.bin", false), DONE]),
        ("an older image and no egress", &|d| lose(d, &[newer_and_older(run)[0], "egress.bin"]), [NOT_LAST, (66, "egress.bin", false), OLDER]),
    ];
    for (state, change, answers) in states {
        for (marks, mark) in [(&b""[..], "")].into_iter().chain(MARKED) {
            let dir = copy(run, "order-of-refusals");
            change(&dir);
            append(dir.join("epochs.tsv"), marks);
            for (line, (code, word, first)) in SPEAKERS.into_iter().zip(answers) {
                let (code, word) = if mark.is_empty() || first { (code, word) } else { (65, mark) };
                ends(&dir, line, code, word, &format!("{state}, {}", marks.escape_ascii()));
            }
        }
    }
}

// The command waits at the FIFO in the place of `sp.b` until the test has opened it, and reads its end once the test has
// closed it; in between `epochs.tsv` gets one more sound line, in every try. The other image is of another run.
// @spec NC-GYM-CARD-PROOF-1024, NC-GYM-CARD-PROOF-1154
#[test]
fn a_run_that_keeps_working_is_said_before_what_is_wrong_with_its_images() {
    use std::os::unix::fs::OpenOptionsExt;
    const O_NONBLOCK: i32 = 0o4000;
    for line in SPEAKERS {
        let dir = copy(&finished(SHORT).0, "keeps-working");
        std::fs::copy(finished(HOSTILE).0.join("sp.a"), dir.join("sp.a")).unwrap();
        lose(&dir, &["sp.b"]);
        mkfifo(&dir.join("sp.b"));
        let args: Vec<String> = line.split(' ').map(|a| a.replace("{}", dir.to_str().unwrap())).collect();
        let mut child = Command::new(EXE).args(&args).stdin(Stdio::null()).stdout(Stdio::null()).stderr(Stdio::piped()).spawn().unwrap();
        for _ in 0..60_000 {
            if child.try_wait().unwrap().is_some() {
                break;
            }
            // Fails while nobody reads.
            if let Ok(end) = std::fs::File::options().write(true).custom_flags(O_NONBLOCK).open(dir.join("sp.b")) {
                append(dir.join("epochs.tsv"), b"life\t1\t9\t1\n");
                drop(end);
            }
            std::thread::sleep(Duration::from_millis(1));
        }
        let _ = child.kill();
        let o = child.wait_with_output().unwrap();
        let err = String::from_utf8(o.stderr).unwrap();
        assert!(o.status.code() == Some(75) && err.contains("CARD-E-LOCKED"), "`{line}`: {:?} {err}", o.status);
    }
}

// The open of a FIFO waits for a writer, so a command that opened it would not end; it is killed after a time.
// @spec NC-GYM-CARD-PROOF-1154, NC-GYM-CARD-PROOF-1155
#[test]
fn an_epochs_file_that_is_no_regular_file_is_refused_unopened_by_every_command_that_reads_it() {
    let run = &finished(SHORT).0;
    let end = |dir: &Path, line: &str| {
        let args: Vec<String> = line.split(' ').map(|a| a.replace("{}", dir.to_str().unwrap())).collect();
        let mut child = Command::new(EXE).args(&args).stdin(Stdio::null()).stdout(Stdio::null()).stderr(Stdio::piped()).spawn().unwrap();
        for _ in 0..2_000 {
            if child.try_wait().unwrap().is_some() {
                let o = child.wait_with_output().unwrap();
                return (o.status.code(), String::from_utf8(o.stderr).unwrap());
            }
            std::thread::sleep(Duration::from_millis(10));
        }
        child.kill().unwrap();
        child.wait().unwrap();
        (None, "it did not end".into())
    };
    let mut wrong = vec![];
    let kinds: [(&str, Prepare, i32, &str); 5] = [
        ("a FIFO", |p| mkfifo(p), 65, "CARD-E-FILE-KIND"),
        ("a link to a FIFO", |p| { mkfifo(&p.with_file_name("pipe")); std::os::unix::fs::symlink("pipe", p).unwrap() }, 65, "CARD-E-FILE-KIND"),
        ("a link to a character device", |p| std::os::unix::fs::symlink("/dev/null", p).unwrap(), 65, "CARD-E-FILE-KIND"),
        ("a directory", |p| std::fs::create_dir(p).unwrap(), 74, "NC-E-IO"),
        // What only reads the file may find it under another name.
        ("a link to the file", |p| { std::fs::write(p.with_file_name("elsewhere"), read(finished(SHORT).0.join("epochs.tsv"))).unwrap(); std::os::unix::fs::symlink("elsewhere", p).unwrap() }, 0, ""),
    ];
    for (kind, put, code, word) in kinds {
        for images in [true, false] {
            let dir = copy(run, "epochs-kind");
            lose(&dir, &["epochs.tsv"]);
            put(&dir.join("epochs.tsv"));
            if !images {
                lose(&dir, &["sp.a", "sp.b"]);
            }
            for line in SPEAKERS {
                let (code, word) = if images { (code, word) } else { (66, "no savepoint image") };
                let (found, err) = end(&dir, line);
                if found != Some(code) || !err.contains(word) || (images && code > 1 && !err.contains("epochs.tsv")) {
                    wrong.push(format!("{kind}, images {images}, `{line}`: {found:?} {err}"));
                }
            }
            if images || code > 1 {
                let (found, err) = end(&dir, "compare {}");
                if found != Some(code) || !err.contains(word) {
                    wrong.push(format!("{kind}, images {images}, `compare`: {found:?} {err}"));
                }
            }
            for line in ["export {} --epoch 9", "check {} --epoch 9"].into_iter().filter(|_| images) {
                let (found, err) = end(&dir, line);
                if found != Some(0) {
                    wrong.push(format!("{kind}, `{line}`: {found:?} {err}"));
                }
            }
        }
    }
    assert!(wrong.is_empty(), "{wrong:#?}");
}

// The pipeline's own lock: a run beside another one that holds it.
// @spec NC-GYM-CARD-PROOF-019, NC-GYM-CARD-PROOF-419
#[test]
fn a_plain_run_is_refused_while_the_pipelines_lock_is_held() {
    let dir = copy(&finished(SHORT).0, "pipeline-lock");
    let before = tree_but_locks(&dir);
    let _lock = hold(&dir.join("lock"));
    let e = on_dir(&dir, "run --dir {}");
    assert_eq!(e.code, Some(75), "{e:?}");
    assert!(e.last_error_line().contains("CARD-E-LOCKED"), "{e:?}");
    assert_eq!(tree_but_locks(&dir), before);
}

// ---- --fresh ----

// @spec NC-GYM-CARD-PROOF-046, NC-GYM-CARD-PROOF-061, NC-GYM-CARD-PROOF-572
#[test]
fn a_fresh_run_of_a_directory_that_holds_nothing_makes_the_stream_like_a_plain_one() {
    let parent = scratch("fresh-new");
    let e = on_dir(&parent.join("d"), "run --fresh --fixture short --dir {}");
    assert_eq!((e.code, &e.out), (Some(0), &finished(SHORT).1.out), "{e:?}");
}

// @spec NC-GYM-CARD-PROOF-019, NC-GYM-CARD-PROOF-058, NC-GYM-CARD-PROOF-059, NC-GYM-CARD-PROOF-061
#[test]
fn a_fresh_run_begins_at_record_0_with_nothing_of_the_earlier_one_left() {
    check_fresh(SHORT);
}

// @spec NC-GYM-CARD-PROOF-059
#[test]
fn a_fresh_run_of_a_mutated_stream_begins_at_record_0_and_keeps_its_base() {
    check_fresh(HOSTILE);
}

fn check_fresh(which: usize) {
    let dir = copy(&finished(which).0, &format!("fresh-{}", NAMES[which]));
    if which == SHORT {
        // Not made by this stream; `--fresh` keeps it all the same.
        std::fs::create_dir(dir.join("base")).unwrap();
        for f in ["base/ingress.bin", "base/ingress.manifest"] {
            std::fs::write(dir.join(f), f).unwrap();
        }
    }
    std::fs::create_dir_all(dir.join("images")).unwrap();
    std::fs::create_dir_all(dir.join("kill-1-2")).unwrap();
    for f in ["images/epoch-77.img", "sp.a.tmp", "kill-1-2/kills.txt", "notes.txt"] {
        std::fs::write(dir.join(f), b"earlier").unwrap();
    }
    // Neither the damaged evidence nor the lost images stop a run that starts over.
    std::fs::write(dir.join("epochs.tsv"), "format 2\n").unwrap();
    lose(&dir, &["sp.b"]);
    let stream_files = |d: &Path| ["ingress.bin", "ingress.manifest", "base/ingress.bin", "base/ingress.manifest"].map(|f| read(d.join(f)));
    let before = stream_files(&dir);
    // `start` takes `lock` itself, so it could not have run had the command still held it from the removals.
    let e = on_dir(&dir, "run --fresh --dir {}");
    assert_eq!((e.code, &e.out), (Some(0), &finished(which).1.out), "{}", e.err);
    assert_eq!(e.line("start"), "fresh");
    assert_eq!(tsv(&dir, "life"), [["life", "0", "0", "0"]]);
    assert!(!dir.join("images/epoch-77.img").exists() && !dir.join("sp.a.tmp").exists());
    assert_eq!(read(dir.join("kill-1-2/kills.txt")), b"earlier");
    assert_eq!(read(dir.join("notes.txt")), b"earlier");
    assert!(stream_files(&dir) == before);
}

/// Carries the removals out and notes, at each, whether `lock` was held.
struct Watching {
    dir: PathBuf,
    held: Vec<bool>,
}

impl DirOps for Watching {
    fn remove(&mut self, path: &Path) -> std::io::Result<()> {
        self.held.push(is_held(&self.dir.join("lock")));
        OsDir.remove(path)
    }
    fn sync_dir(&mut self, dir: &Path) -> std::io::Result<()> {
        OsDir.sync_dir(dir)
    }
}

/// Turns a link to another directory at the first removal, then carries the removals out.
struct Turning {
    link: PathBuf,
    to: Option<PathBuf>,
}

/// Lets `link` name another directory.
fn turn(link: &Path, to: &Path) {
    std::fs::remove_file(link).unwrap();
    std::os::unix::fs::symlink(to, link).unwrap();
}

impl DirOps for Turning {
    fn remove(&mut self, path: &Path) -> std::io::Result<()> {
        if let Some(to) = self.to.take() {
            turn(&self.link, &to);
        }
        OsDir.remove(path)
    }
    fn sync_dir(&mut self, dir: &Path) -> std::io::Result<()> {
        OsDir.sync_dir(dir)
    }
}

/// The exit code of a child, `None` for one that does not end by itself and is stopped.
pub fn ended(child: &mut std::process::Child) -> Option<i32> {
    for _ in 0..6_000 {
        if let Some(status) = child.try_wait().unwrap() {
            return status.code();
        }
        std::thread::sleep(Duration::from_millis(10));
    }
    child.kill().unwrap();
    child.wait().unwrap();
    None
}

/// Two finished runs `asked` and `other` and a link to the first. They are over one stream, so what a run wrote anew
/// into the wrong one would look as if it had never been touched; hence the marks in `other`.
fn linked(name: &str) -> [PathBuf; 3] {
    let cwd = scratch(name);
    let [asked, other] = ["asked", "other"].map(|d| copy(&finished(SHORT).0, &format!("{name}/{d}")));
    std::fs::create_dir(other.join("images")).unwrap();
    for f in ["digest.txt", "export.bin", "images/epoch-77.img"] {
        std::fs::write(other.join(f), b"of the other run").unwrap();
    }
    let link = cwd.join("link");
    std::os::unix::fs::symlink(&asked, &link).unwrap();
    [asked, other, link]
}

// The directory is the one the path led to when the command began; a link turned later leads it nowhere else.
// @spec NC-GYM-CARD-PROOF-017, NC-GYM-CARD-PROOF-058, NC-GYM-CARD-PROOF-740
#[test]
fn a_link_turned_before_the_removals_of_a_fresh_run_costs_no_other_directory_a_file() {
    let [asked, other, link] = linked("fresh-turned");
    std::fs::write(asked.join("digest.txt"), b"earlier").unwrap();
    let before = tree(&other);
    let line = ["run", "--fresh", "--dir", link.to_str().unwrap()].map(str::to_owned);
    let Ok(args::Command::Run(args)) = cli::parse(&line) else { panic!("{line:?}") };
    let mut out = Vec::new();
    let mut ops = Turning { link: link.clone(), to: Some(other.clone()) };
    let end = run_cmd::run_with(&args, &mut out, &mut ops).map(|end| end.exit_code());
    assert_eq!(std::fs::read_link(&link).unwrap(), other, "the link was turned");
    assert!(tree(&other) == before, "the other directory changed");
    assert_eq!(end, Ok(0));
    assert_eq!(String::from_utf8(out).unwrap(), finished(SHORT).1.out);
    assert_eq!(tsv(&asked, "life"), [["life", "0", "0", "0"]]);
    assert_eq!(text(asked.join("digest.txt")), finished(SHORT).1.out, "the run was made where it was asked for");
}

// @spec NC-GYM-CARD-PROOF-017, NC-GYM-CARD-PROOF-034, NC-GYM-CARD-PROOF-740
#[test]
fn a_link_turned_during_a_run_leads_its_results_nowhere_else() {
    let [asked, other, link] = linked("run-turned");
    lose(&asked, &["sp.a", "sp.b", "epochs.tsv", "export.bin", "digest.txt"]);
    let before = tree(&other);
    let mut child = Command::new(EXE).args(["run", "--dir", link.to_str().unwrap(), "--pause-at", "700"]).stdout(Stdio::null()).spawn().unwrap();
    wait_for(&asked.join("paused"), &mut child);
    turn(&link, &other);
    std::fs::write(asked.join("continue"), "").unwrap();
    let code = ended(&mut child);
    assert!(tree(&other) == before, "the other directory changed");
    assert_eq!(code, Some(0), "it goes on when `continue` stands in its own directory");
    assert_eq!(text(asked.join("digest.txt")), finished(SHORT).1.out);
    assert!(read(asked.join("export.bin")) == read(finished(SHORT).0.join("export.bin")));
}

// @spec NC-GYM-CARD-PROOF-431, NC-GYM-CARD-PROOF-019
#[test]
fn the_pipelines_lock_is_held_during_every_removal_and_released_before_start() {
    let dir = copy(&finished(SHORT).0, "fresh-lock");
    let mut ops = Watching { dir: dir.clone(), held: vec![] };
    run_cmd::start_over(&dir, &Options::default(), &WorldChoice::Unspecified, None, &mut ops).unwrap();
    assert!(!ops.held.is_empty() && ops.held.iter().all(|h| *h), "{:?}", ops.held);
    assert!(!is_held(&dir.join("lock")));
    assert!(!dir.join("epochs.tsv").exists());
}

// @spec NC-GYM-CARD-PROOF-747
#[test]
fn a_fresh_run_removes_the_scratch_directory_of_a_comparison_that_was_killed() {
    let dir = copy(&finished(SHORT).0, "fresh-compare");
    let left = dir.join("compare.tmp");
    // A comparison that ends before the kill removes the directory itself; then the kill is tried again.
    for _ in 0..50 {
        let mut child = Command::new(EXE).args(["compare", dir.to_str().unwrap(), "--epochs", "all"]).stdout(Stdio::null()).stderr(Stdio::null()).spawn().unwrap();
        while !left.exists() && child.try_wait().unwrap().is_none() {
            std::thread::sleep(Duration::from_millis(1));
        }
        child.kill().unwrap();
        child.wait().unwrap();
        if left.exists() {
            break;
        }
    }
    assert!(left.exists(), "no kill landed while the comparison ran the pipeline again");
    let e = on_dir(&dir, "run --fresh --dir {}");
    assert_eq!((e.code, &e.out), (Some(0), &finished(SHORT).1.out), "{e:?}");
    assert!(!left.exists());
}

// @spec NC-GYM-CARD-PROOF-062, NC-GYM-CARD-PROOF-429, NC-GYM-CARD-PROOF-541
#[test]
fn a_fresh_run_that_is_refused_has_removed_nothing() {
    let rows: [(&str, bool, Prepare, &str, i32, &str); 9] = [
        ("the lock is held", true, |_| (), "run --fresh --dir {}", 75, "CARD-E-LOCKED"),
        // The lock is asked for first, so its refusal hides that of the ingress.
        ("the lock is held and the ingress broken", true, |d| flip(d.join("ingress.bin"), 200), "run --fresh --dir {}", 75, "CARD-E-LOCKED"),
        ("the ingress is broken", false, |d| flip(d.join("ingress.bin"), 200), "run --fresh --dir {}", 65, "CARD-E-INGRESS-MISMATCH"),
        ("the flags disagree", false, |_| (), "run --fresh --dir {} --fixture golden", 65, "CARD-E-STREAM-DIFFERS"),
        ("the stream is lost", false, |d| lose(d, &["ingress.manifest"]), "run --fresh --dir {} --fixture short", 65, "CARD-E-STREAM-LOST"),
        ("an option is out of range", false, |_| (), "run --fresh --batch 0 --dir {}", 64, "NC-E-USAGE"),
        ("a parameter is out of range", false, |_| (), "run --fresh --accounts 0 --dir {}", 64, "accounts"),
        ("an epoch to keep is no barrier", false, |_| (), "run --fresh --keep-images 2,10 --dir {}", 64, "10"),
        ("the lock is held and an epoch is no barrier", true, |_| (), "run --fresh --keep-images 10 --dir {}", 75, "CARD-E-LOCKED"),
    ];
    for (name, locked, prepare, line, exit, code) in rows {
        let dir = copy(&finished(SHORT).0, "fresh-refused");
        prepare(&dir);
        let before = tree_but_locks(&dir);
        let _lock = locked.then(|| hold(&dir.join("lock")));
        let e = on_dir(&dir, line);
        assert_eq!(e.code, Some(exit), "{name}: {e:?}");
        assert!(e.last_error_line().contains(code), "{name}: {e:?}");
        assert_eq!(tree_but_locks(&dir), before, "{name}");
    }
}

// @spec NC-GYM-CARD-PROOF-063
#[test]
fn no_command_without_fresh_removes_a_result_of_the_directory_it_was_given() {
    let dir = copy(&finished(SHORT).0, "nothing-removed");
    let results = ["sp.a", "sp.b", "egress.bin", "dlq.bin"];
    let before = results.map(|f| read(dir.join(f)));
    let mut evidence = text(dir.join("epochs.tsv"));
    for line in [
        "generate --fixture short --dir {}",
        "check-stream {}",
        "mutate --from {} --dir {}/mutant --mutation drop_leg:1 --mutation-seed 0000000000000001",
        "run --dir {}",
        "run --dir {} --keep-images 9",
        "run --dir {} --fixture golden",
        "export {}",
        "report summary {}",
        "check {}",
        "compare {}",
    ] {
        let e = on_dir(&dir, line);
        assert!(!matches!(e.code, None | Some(101)), "`{line}`: {e:?}");
        assert!(results.map(|f| read(dir.join(f))) == before, "`{line}`");
        let now = text(dir.join("epochs.tsv"));
        assert!(now.starts_with(&evidence), "`{line}` took a line away");
        evidence = now;
    }
}

// @spec NC-GYM-CARD-PROOF-063
#[test]
fn a_kill_run_removes_no_result_of_the_directory_it_was_given() {
    let dir = copy(&finished(SHORT).0, "nothing-killed");
    let results = ["sp.a", "sp.b", "egress.bin", "dlq.bin", "epochs.tsv"];
    let before = results.map(|f| read(dir.join(f)));
    let e = on_dir(&dir, "run --dir {} --kill-seed 1 --kills 1");
    assert!(!matches!(e.code, None | Some(101)), "{e:?}");
    assert!(results.map(|f| read(dir.join(f))) == before);
}

// @spec NC-GYM-CARD-PROOF-065
#[test]
fn sinks_left_by_a_kill_before_the_first_commit_do_not_stop_the_next_run() {
    let dir = copy(stream(SHORT), "before-first-commit");
    std::fs::write(dir.join("egress.bin"), [7; 3 * 128 + 5]).unwrap();
    std::fs::write(dir.join("dlq.bin"), [7; 128]).unwrap();
    std::fs::write(dir.join("epochs.tsv"), "format 1\nlife\t0\t0\t0\n").unwrap();
    let e = on_dir(&dir, "run --dir {}");
    assert_eq!((e.code, &e.out), (Some(0), &finished(SHORT).1.out), "{}", e.err);
    assert_eq!(tsv(&dir, "life")[1], ["life", "1", "0", "0"]);
}

// @spec NC-GYM-CARD-PROOF-070, NC-GYM-CARD-PROOF-432
#[test]
fn a_second_line_with_another_state_root_fails_the_next_run() {
    let dir = copy(&finished(SHORT).0, "two-roots");
    let mut line = tsv(&dir, "epoch")[3].clone();
    line[2] = "8".into();
    let agreeing = line.join("\t");
    let root = &line[7];
    line[7] = format!("{}{}", if root.starts_with('0') { '1' } else { '0' }, &root[1..]);
    // The header of the line holds the same root, at byte 64.
    let root = line[7].clone();
    line[8].replace_range(128..192, &root);
    let append = |l: &str| std::fs::write(dir.join("epochs.tsv"), text(dir.join("epochs.tsv")) + l + "\n").unwrap();
    append(&agreeing);
    assert_eq!(on_dir(&dir, "run --dir {}").code, Some(0), "a second line that agrees is no failure");
    append(&line.join("\t"));
    let e = on_dir(&dir, "run --dir {}");
    assert_eq!(e.code, Some(1), "{e:?}");
    let [failed] = e.failed()[..] else { panic!("{e:?}") };
    assert!(failed.starts_with("epochs.tsv, epoch 4 of life 8: state_root required "), "{e:?}");
}
