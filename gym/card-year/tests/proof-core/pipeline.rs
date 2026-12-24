// lane: proof-core
//! The binary over whole streams. Every test here waits for the sibling lanes. The streams are the fixtures
//! `short` (9 epochs, well formed) and `hostile-short`; each is made and run once and copied for every test.
use crate::support::*;
use nanocrick::abi::{record_crc32, status};
use nanocrick::{savepoint, StateTable, WireRecord};
use nc_gym_card::proof::args::WorldChoice;
use nc_gym_card::proof::digest::{self, SummaryInput};
use nc_gym_card::proof::fixtures::fixture;
use nc_gym_card::proof::life::LifeArgs;
use nc_gym_card::proof::plan::Plan;
use nc_gym_card::proof::rundir::{DirOps, OsDir};
use nc_gym_card::proof::run_cmd;
use nc_gym_card::run::{check_inputs, Options, ResumePoint};
use nc_gym_card::world::{self, manifest_for_edited, Kind, Manifest, RecordCountChoice, WorldParams};
use std::path::{Path, PathBuf};
use std::process::{Command, Stdio};
use std::sync::OnceLock;
use std::time::Duration;

const SHORT: usize = 0;
const HOSTILE: usize = 1;
const NAMES: [&str; 2] = ["short", "hostile-short"];

/// A directory with the stream alone.
fn stream(which: usize) -> &'static Path {
    static MADE: [OnceLock<PathBuf>; 2] = [const { OnceLock::new() }; 2];
    MADE[which].get_or_init(|| {
        let dir = scratch(&format!("shared-{}", NAMES[which]));
        let e = on_dir(&dir, &format!("generate --fixture {} --dir {{}}", NAMES[which]));
        assert_eq!(e.code, Some(0), "{e:?}");
        dir
    })
}

/// A directory after one uninterrupted `run`, and how that ended.
fn finished(which: usize) -> &'static (PathBuf, Ended) {
    static MADE: [OnceLock<(PathBuf, Ended)>; 2] = [const { OnceLock::new() }; 2];
    MADE[which].get_or_init(|| {
        let dir = copy(stream(which), &format!("shared-run-{}", NAMES[which]));
        let e = on_dir(&dir, "run --dir {}");
        assert_eq!(e.code, Some(0), "{e:?}");
        (dir, e)
    })
}

fn copy(from: &Path, name: &str) -> PathBuf {
    let to = scratch(name);
    copy_tree(from, &to);
    to
}

fn read(path: impl AsRef<Path>) -> Vec<u8> {
    std::fs::read(path.as_ref()).unwrap_or_else(|e| panic!("{}: {e}", path.as_ref().display()))
}

fn text(path: impl AsRef<Path>) -> String {
    String::from_utf8(read(path)).unwrap()
}

fn flip(path: PathBuf, at: usize) {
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
fn tsv(dir: &Path, kind: &str) -> Vec<Vec<String>> {
    let all = text(dir.join("epochs.tsv"));
    all.lines().filter(|l| l.split('\t').next() == Some(kind)).map(|l| l.split('\t').map(str::to_owned).collect()).collect()
}

/// A run stopped in the pull that starts at `position`.
fn paused(dir: &Path, position: u64) -> std::process::Child {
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
#[ignore = "needs lanes wire, world-params, world-gen, oracle-*"]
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
#[ignore = "needs lanes wire, world-*, oracle-*, ops, settle, run-*, proof-kill, proof-matrix, proof-compare"]
fn a_fixture_is_the_stream_of_its_name_and_a_mutated_one_keeps_its_base_inside_its_directory() {
    for command in ["generate", "run"] {
        for name in NAMES {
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
#[ignore = "needs lanes wire, world-*, oracle-*, proof-matrix"]
fn mutate_fills_its_target_and_neither_takes_nor_minds_a_lock_in_its_base() {
    let parent = scratch("mutate");
    let base = parent.join("base");
    std::fs::create_dir(&base).unwrap();
    for f in ["ingress.bin", "ingress.manifest"] {
        std::fs::copy(stream(SHORT).join(f), base.join(f)).unwrap();
    }
    let before = tree(&base);
    let mutate = |to: &str| card_year(&parent, &["mutate", "--from", "base", "--dir", to, "--mutation", "drop_leg:2", "--mutation-seed", "3"]);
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
#[ignore = "needs lanes wire, world-*, oracle-*, proof-matrix"]
fn check_stream_prints_the_id_of_every_broken_property_and_exits_1() {
    let clean = on_dir(stream(SHORT), "check-stream {}");
    assert_eq!(clean.code, Some(0), "{clean:?}");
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

// ---- locks ----

// @spec NC-GYM-CARD-PROOF-017, NC-GYM-CARD-PROOF-531
#[test]
#[ignore = "needs lanes wire, world-*, oracle-*, ops, settle, run-*, proof-kill, proof-matrix, proof-compare"]
fn every_command_that_works_on_a_directory_holds_its_command_lock_meanwhile() {
    let (short, hostile) = (stream(SHORT).to_str().unwrap(), finished(HOSTILE).0.clone());
    let mutate = format!("mutate --from {short} --dir {{}} --mutation drop_leg:1 --mutation-seed 1");
    for (name, line, fifo, reads) in [
        ("generate", "generate --fixture short --dir {}", "ingress.bin.tmp", false),
        ("generate a base", "generate --fixture hostile-short --dir {}", "base/ingress.bin.tmp", false),
        ("run a base", "run --fixture hostile-short --dir {}", "base/ingress.bin.tmp", false),
        ("mutate", &*mutate, "ingress.bin.tmp", false),
        ("compare", "compare {}", "ingress.manifest", true),
    ] {
        let dir = scratch("lock-held");
        if name == "compare" {
            copy_tree(&hostile, &dir);
            std::fs::remove_file(dir.join(fifo)).unwrap();
        }
        std::fs::create_dir_all(dir.join("base")).unwrap();
        mkfifo(&dir.join(fifo));
        let args: Vec<String> = line.split(' ').map(|a| a.replace("{}", dir.to_str().unwrap())).collect();
        let stopped = Stopped::at_fifo(Command::new(EXE).args(&args), &dir.join(fifo), reads);
        assert!(is_held(&dir.join("command.lock")), "{name}");
        assert!(!dir.join("base/command.lock").exists(), "{name}: `base/` has no lock of its own");
        stopped.kill();
    }
    let dir = copy(stream(SHORT), "lock-held-run");
    let mut child = paused(&dir, 100);
    assert!(is_held(&dir.join("command.lock")), "run");
    assert!(is_held(&dir.join("lock")), "the pipeline's own lock is held by `start`");
    child.kill().unwrap();
    child.wait().unwrap();
}

// @spec NC-GYM-CARD-PROOF-020
#[test]
#[ignore = "needs lanes wire, world-*, oracle-*, ops, settle, run-*, proof-kill, proof-matrix, proof-compare"]
fn every_such_command_refuses_a_directory_whose_command_lock_is_held() {
    let dir = copy(&finished(SHORT).0, "locked");
    let _lock = hold(&dir.join("command.lock"));
    let before = tree(&dir);
    let mutate = format!("mutate --from {} --dir {{}} --mutation drop_leg:1 --mutation-seed 1", stream(SHORT).display());
    for line in ["generate --fixture short --dir {}", &mutate, "run --dir {}", "run --fresh --dir {}", "run --dir {} --kill-seed 1", "compare {}", "export {}"] {
        let e = on_dir(&dir, line);
        assert_eq!(e.code, Some(75), "`{line}`: {e:?}");
        assert!(e.last_error_line().contains("CARD-E-LOCKED"), "`{line}`: {e:?}");
        assert_eq!(tree(&dir), before, "`{line}`");
    }
}

// @spec NC-GYM-CARD-PROOF-018
#[test]
#[ignore = "needs lanes wire, world-*, oracle-*, ops, settle, run-*, proof-kill, proof-schedule, proof-matrix"]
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
        check_invariants: false,
        keep_images: None,
        raw: false,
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
#[ignore = "needs lanes wire, world-*, oracle-*, ops, settle, run-*, proof-kill, proof-matrix, proof-compare"]
fn a_finished_run_exits_0_and_its_text_is_what_its_files_say() {
    for which in [SHORT, HOSTILE] {
        let (dir, e) = finished(which);
        let m = Manifest::read(&dir.join("ingress.manifest")).unwrap();
        let (ingress, egress, dlq, export) = (read(dir.join("ingress.bin")), read(dir.join("egress.bin")), read(dir.join("dlq.bin")), read(dir.join("export.bin")));
        let header = savepoint::validate_bytes(&export).unwrap();
        let by_hand = scratch("export-by-hand").join("x");
        savepoint::export(&dir.join("sp"), &by_hand).unwrap();
        assert!(export == read(by_hand), "export.bin is the savepoint export of the newest image");

        let barriers = tsv(dir, "epoch").len();
        let ticks = records(&ingress).iter().filter(|r| r.status_flag == status::TICK).count();
        let letters = records(&dlq);
        let reasons: String = (1..=11).map(|n| format!(" {n}:{}", letters.iter().filter(|r| r.dlq_reason == n).count())).collect();
        let hash = |b: &[u8]| hex(&sha256(b));
        let want = format!(
            "identity   {}\nstream     {} records, {barriers} epochs, {ticks} ticks\nstart      fresh\n{}egress     {} records  {}\ndlq        {} records  {} {reasons}\nexport     epoch {}, {} bytes  {}\ndigest     {}\n",
            hash(&read(dir.join("ingress.manifest"))),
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
}

// @spec NC-GYM-CARD-PROOF-043
#[test]
#[ignore = "needs lanes wire, world-*, oracle-*, ops, settle, run-*, proof-kill, proof-matrix, proof-compare"]
fn the_counts_follow_the_export_and_nothing_else() {
    let dir = copy(stream(SHORT), "counts");
    assert_eq!(on_dir(&dir, "run --dir {} --keep-images 5").code, Some(0));
    let input = SummaryInput { barriers: 9, resume: ResumePoint { resumed: false, epoch: 0, first_record: 0 }, checked: None, kept: None };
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
#[ignore = "needs lanes wire, world-*, oracle-*, ops, settle, run-*, proof-kill, proof-matrix, proof-compare"]
fn a_run_resumed_after_a_kill_prints_the_same_text_but_for_the_line_start() {
    for which in [SHORT, HOSTILE] {
        let (dir, fourth) = interrupted(which, "resumed");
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
        let lives = tsv(&dir, "life");
        assert_eq!((lives.len(), &*lives[2][1]), (3, "2"));
    }
}

// ---- epochs.tsv ----

// @spec NC-GYM-CARD-PROOF-022, NC-GYM-CARD-PROOF-024, NC-GYM-CARD-PROOF-025
#[test]
#[ignore = "needs lanes wire, world-*, oracle-*, ops, settle, run-*, proof-kill, proof-matrix, proof-compare"]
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
#[ignore = "needs lanes wire, world-*, oracle-*, ops, settle, run-*, proof-kill, proof-matrix, proof-compare"]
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
#[ignore = "needs lanes wire, world-*, oracle-*, ops, settle, run-*, proof-kill, proof-matrix, proof-compare"]
fn a_run_that_cannot_append_to_epochs_tsv_ends_with_74_at_once() {
    let dir = copy(stream(SHORT), "append-fails");
    // Longer than any file the run writes, and the limit on file sizes is exactly its length.
    let tsv = format!("format 1\n{}", "life\t0\t0\t0\n".repeat(200_000));
    std::fs::write(dir.join("epochs.tsv"), &tsv).unwrap();
    let script = r#"trap "" XFSZ; exec prlimit --fsize="$1" "$2" run --dir "$3""#;
    let e = finish(Command::new("sh").args(["-c", script, "sh", &tsv.len().to_string(), EXE]).arg(&dir));
    assert_eq!(e.code, Some(74), "{e:?}");
    assert!(e.last_error_line().contains("NC-E-IO"), "{e:?}");
    assert_eq!(e.out, "");
    assert!(text(dir.join("epochs.tsv")) == tsv);
    assert!(!dir.join("sp.a").exists(), "nothing was committed after the line that could not be written");
}

// ---- kept images ----

// @spec NC-GYM-CARD-PROOF-030, NC-GYM-CARD-PROOF-031, NC-GYM-CARD-PROOF-423, NC-GYM-CARD-PROOF-424
#[test]
#[ignore = "needs lanes wire, world-*, oracle-*, ops, settle, run-*, proof-kill, proof-matrix, proof-compare"]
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
#[ignore = "needs lanes wire, world-*, oracle-*, ops, settle, run-*, proof-kill, proof-matrix, proof-compare"]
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
#[ignore = "needs lanes wire, world-*, oracle-*, run-*, proof-matrix, proof-compare"]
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
#[ignore = "needs lanes wire, world-*, oracle-*, ops, settle, run-*, proof-kill, proof-matrix, proof-compare"]
fn a_run_that_cannot_copy_an_image_ends_with_74_at_once() {
    let dir = copy(stream(SHORT), "copy-fails");
    std::fs::write(dir.join("images"), b"a file where the directory belongs").unwrap();
    let e = on_dir(&dir, "run --dir {} --keep-images 3");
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
#[ignore = "needs lanes wire, world-*, oracle-*, ops, settle, run-*, proof-kill, proof-matrix, proof-compare"]
fn an_edited_stream_whose_barriers_were_silenced_fails_and_still_leaves_its_export_and_digest() {
    for (name, counts) in [("raised-base", RecordCountChoice::Base), ("raised-file", RecordCountChoice::File)] {
        let dir = edited(name, counts, raise_fifth_epoch);
        let e = on_dir(&dir, "run --dir {}");
        assert_eq!(e.code, Some(1), "{e:?}");
        // The last epoch required by the manifest and the one found.
        assert!(e.err.lines().any(|l| l.contains('9') && l.contains(&(1u64 << 40).to_string())), "{e:?}");
        // The barriers promised and those the oracle accepts.
        assert!(e.err.lines().any(|l| l.contains("barrier") && l.contains('9') && l.contains('5')), "{e:?}");
        assert_eq!(e.out.lines().last().unwrap(), format!("digest     {}", e.line("digest")));
        assert_eq!(text(dir.join("digest.txt")), e.out);
        assert_eq!(savepoint::validate_bytes(&read(dir.join("export.bin"))).unwrap().epoch_id, 1 << 40);
    }
}

// @spec NC-GYM-CARD-PROOF-052, NC-GYM-CARD-PROOF-053, NC-GYM-CARD-PROOF-420
#[test]
#[ignore = "needs lanes wire, world-*, oracle-*, ops, settle, run-*, proof-kill, proof-matrix, proof-compare"]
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
    assert_eq!(on_dir(&dir, "run --dir {}").code, Some(1));
}

// @spec NC-GYM-CARD-PROOF-426
#[test]
#[ignore = "needs lanes wire, world-*, oracle-*, ops, settle, run-*, proof-kill, proof-matrix, proof-compare"]
fn a_run_after_which_no_image_exists_prints_no_digest_and_exits_1() {
    let dir = edited("no-commit", RecordCountChoice::Base, |all| {
        all.iter_mut().filter(|r| r.status_flag == status::CHECKPOINT).for_each(|r| r.record_crc32 ^= 1);
    });
    let e = on_dir(&dir, "run --dir {}");
    assert_eq!(e.code, Some(1), "{e:?}");
    assert!(!e.out.lines().any(|l| l.starts_with("digest")), "{e:?}");
    assert!(!dir.join("sp.a").exists() && !dir.join("export.bin").exists());
}

// ---- which stream is run, and refusals ----

// @spec NC-GYM-CARD-PROOF-046
#[test]
#[ignore = "needs lanes wire, world-*, oracle-*, ops, settle, run-*, proof-kill, proof-matrix, proof-compare"]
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
#[ignore = "needs lanes wire, world-*, oracle-*, ops, settle, run-*, proof-kill, proof-matrix, proof-compare"]
fn a_directory_with_a_manifest_runs_its_own_stream_and_accepts_flags_that_name_it() {
    for which in [SHORT, HOSTILE] {
        let (dir, plain) = finished(which);
        assert_eq!(plain.line("identity"), hex(&sha256(&read(dir.join("ingress.manifest")))));
        let dir = copy(stream(which), "agreeing");
        let e = on_dir(&dir, &format!("run --fixture {} --dir {{}}", NAMES[which]));
        assert_eq!((e.code, &e.out), (Some(0), &plain.out));
    }
}

/// Changes a directory, given its path.
type Prepare = fn(&Path);

fn lose(dir: &Path, files: &[&str]) {
    files.iter().for_each(|f| std::fs::remove_file(dir.join(f)).unwrap());
}

// Each row changes a copy of a finished run and names the command and the refusal. `lock` of the engine leaf and
// `command.lock` have one code name.
// @spec NC-GYM-CARD-PROOF-016, NC-GYM-CARD-PROOF-023, NC-GYM-CARD-PROOF-048, NC-GYM-CARD-PROOF-055, NC-GYM-CARD-PROOF-056
// @spec NC-GYM-CARD-PROOF-057, NC-GYM-CARD-PROOF-484, NC-GYM-CARD-PROOF-485, NC-GYM-CARD-PROOF-419
#[test]
#[ignore = "needs lanes wire, world-*, oracle-*, ops, settle, run-*, proof-kill, proof-matrix, proof-compare"]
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
    let rows: [(usize, Prepare, &str, i32, &[&str]); 16] = [
        (SHORT, nothing, "run --dir {} --fixture golden", 65, &["CARD-E-STREAM-DIFFERS"]),
        (SHORT, nothing, "run --dir {} --fixture hostile-short", 65, &["CARD-E-STREAM-DIFFERS"]),
        (SHORT, nothing, "run --dir {} --world slice", 65, &["CARD-E-STREAM-DIFFERS"]),
        (HOSTILE, nothing, "run --dir {} --fixture short", 65, &["CARD-E-STREAM-DIFFERS"]),
        (HOSTILE, nothing, "run --dir {} --fixture hostile", 65, &["CARD-E-STREAM-DIFFERS"]),
        (SHORT, |d| lose(d, &["ingress.manifest"]), "run --dir {}", 65, &["CARD-E-STREAM-LOST"]),
        (SHORT, |d| lose(d, &["ingress.manifest", "sp.a", "sp.b"]), "run --dir {} --fixture short", 65, &["CARD-E-STREAM-LOST"]),
        (SHORT, |d| lose(d, &["ingress.manifest", "sp.a", "epochs.tsv"]), "run --dir {} --fixture short", 65, &["CARD-E-STREAM-LOST"]),
        (SHORT, |d| std::fs::write(d.join("epochs.tsv"), "format 2\n").unwrap(), "run --dir {}", 65, &["CARD-E-EVIDENCE"]),
        (SHORT, |d| lose(d, &["sp.a", "sp.b"]), "run --dir {}", 65, &["CARD-E-IMAGES-LOST", "sp.a", "sp.b", "card-year run --fresh"]),
        (SHORT, |d| flip(d.join("ingress.bin"), 200), "run --dir {}", 65, &["CARD-E-INGRESS-MISMATCH"]),
        (SHORT, |d| lose(d, &["ingress.bin"]), "run --dir {}", 66, &["NC-E-INPUT-MISSING"]),
        (SHORT, |d| lose(d, &["egress.bin"]), "run --dir {}", 65, &["CARD-E-SINK-MISSING"]),
        (SHORT, untag, "run --dir {}", 65, &["CARD-E-IMAGE-UNTAGGED", "card-year run --fresh"]),
        (SHORT, |d| ["sp.a", "sp.b"].iter().for_each(|f| flip(d.join(f), 5_000)), "run --dir {}", 65, &["NC-E-SAVEPOINT-INVALID"]),
        (SHORT, nothing, "run --dir {} --batch 0", 64, &["NC-E-USAGE"]),
    ];
    for (i, (which, prepare, line, exit, parts)) in rows.into_iter().enumerate() {
        let dir = copy(&finished(which).0, "refused");
        prepare(&dir);
        let before = tree_but_locks(&dir);
        let e = on_dir(&dir, line);
        assert_eq!(e.code, Some(exit), "row {i}: {e:?}");
        for part in parts {
            assert!(e.last_error_line().contains(part), "row {i}: {part} is missing from the last line: {e:?}");
        }
        assert_eq!(e.out, "", "row {i}");
        let mut after = tree_but_locks(&dir);
        if parts[0] == "NC-E-SAVEPOINT-INVALID" {
            // Refused by the engine itself, after the probe has begun its evidence; images and sinks stay.
            after.insert("epochs.tsv".into(), before[Path::new("epochs.tsv")].clone());
        }
        assert_eq!(after, before, "row {i}: a file changed");
    }
}

// @spec NC-GYM-CARD-PROOF-540, NC-GYM-CARD-PROOF-016
#[test]
#[ignore = "needs lanes wire, world-*, oracle-*, run-*, proof-matrix"]
fn a_broken_input_is_reported_as_check_inputs_reports_it_before_anything_else_is_judged() {
    let rows: [Prepare; 5] = [
        |d| std::fs::write(d.join("ingress.manifest"), "no manifest").unwrap(),
        |d| flip(d.join("ingress.bin"), 200),
        |d| lose(d, &["ingress.bin"]),
        |d| std::fs::write(d.join("ingress.bin"), b"").unwrap(),
        // A manifest that parses and describes another stream than the flags name, beside a broken ingress.
        |d| std::fs::copy(stream(HOSTILE).join("ingress.manifest"), d.join("ingress.manifest")).map(|_| ()).unwrap(),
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

// @spec NC-GYM-CARD-PROOF-533
#[test]
#[ignore = "needs lanes wire, world-*, oracle-*, ops, settle, run-*, proof-kill, proof-matrix, proof-check, proof-compare"]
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
#[ignore = "needs lanes wire, world-*, oracle-*, ops, settle, run-*, proof-kill, proof-matrix, proof-check, proof-compare"]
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
}

// ---- --fresh ----

// @spec NC-GYM-CARD-PROOF-019, NC-GYM-CARD-PROOF-058, NC-GYM-CARD-PROOF-059, NC-GYM-CARD-PROOF-061
#[test]
#[ignore = "needs lanes wire, world-*, oracle-*, ops, settle, run-*, proof-kill, proof-matrix, proof-compare"]
fn a_fresh_run_begins_at_record_0_with_nothing_of_the_earlier_one_left() {
    let dir = copy(&finished(HOSTILE).0, "fresh");
    std::fs::create_dir_all(dir.join("images")).unwrap();
    std::fs::create_dir_all(dir.join("kill-1-2")).unwrap();
    for f in ["images/epoch-77.img", "sp.a.tmp", "kill-1-2/kills.txt"] {
        std::fs::write(dir.join(f), b"earlier").unwrap();
    }
    // Neither the damaged evidence nor the lost images stop a run that starts over.
    std::fs::write(dir.join("epochs.tsv"), "format 2\n").unwrap();
    lose(&dir, &["sp.b"]);
    let stream_files = |d: &Path| ["ingress.bin", "ingress.manifest", "base/ingress.bin", "base/ingress.manifest"].map(|f| read(d.join(f)));
    let before = stream_files(&dir);
    // `start` takes `lock` itself, so it could not have run had the command still held it from the removals.
    let e = on_dir(&dir, "run --fresh --dir {}");
    assert_eq!((e.code, &e.out), (Some(0), &finished(HOSTILE).1.out), "{}", e.err);
    assert_eq!(e.line("start"), "fresh");
    assert_eq!(tsv(&dir, "life"), [["life", "0", "0", "0"]]);
    assert!(!dir.join("images/epoch-77.img").exists() && !dir.join("sp.a.tmp").exists());
    assert_eq!(read(dir.join("kill-1-2/kills.txt")), b"earlier");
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

// @spec NC-GYM-CARD-PROOF-431, NC-GYM-CARD-PROOF-019
#[test]
#[ignore = "needs lanes wire, world-*, oracle-*, ops, settle, run-*, proof-kill, proof-matrix, proof-compare"]
fn the_pipelines_lock_is_held_during_every_removal_and_released_before_start() {
    let dir = copy(&finished(SHORT).0, "fresh-lock");
    let mut ops = Watching { dir: dir.clone(), held: vec![] };
    run_cmd::start_over(&dir, &Options::default(), &WorldChoice::Unspecified, &mut ops).unwrap();
    assert!(!ops.held.is_empty() && ops.held.iter().all(|h| *h), "{:?}", ops.held);
    assert!(!is_held(&dir.join("lock")));
    assert!(!dir.join("epochs.tsv").exists());
}

// @spec NC-GYM-CARD-PROOF-062, NC-GYM-CARD-PROOF-429, NC-GYM-CARD-PROOF-541
#[test]
#[ignore = "needs lanes wire, world-*, oracle-*, ops, settle, run-*, proof-kill, proof-matrix, proof-compare"]
fn a_fresh_run_that_is_refused_has_removed_nothing() {
    let rows: [(&str, bool, Prepare, &str, i32, &str); 5] = [
        ("the lock is held", true, |_| (), "run --fresh --dir {}", 75, "CARD-E-LOCKED"),
        // The lock is asked for first, so its refusal hides that of the ingress.
        ("the lock is held and the ingress broken", true, |d| flip(d.join("ingress.bin"), 200), "run --fresh --dir {}", 75, "CARD-E-LOCKED"),
        ("the ingress is broken", false, |d| flip(d.join("ingress.bin"), 200), "run --fresh --dir {}", 65, "CARD-E-INGRESS-MISMATCH"),
        ("the flags disagree", false, |_| (), "run --fresh --dir {} --fixture golden", 65, "CARD-E-STREAM-DIFFERS"),
        ("the stream is lost", false, |d| lose(d, &["ingress.manifest"]), "run --fresh --dir {} --fixture short", 65, "CARD-E-STREAM-LOST"),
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
#[ignore = "needs lanes wire, world-*, oracle-*, ops, settle, run-*, proof-kill, proof-matrix, proof-check, proof-compare"]
fn no_command_without_fresh_removes_a_result_of_the_directory_it_was_given() {
    let dir = copy(&finished(SHORT).0, "nothing-removed");
    let results = ["sp.a", "sp.b", "egress.bin", "dlq.bin"];
    let before = results.map(|f| read(dir.join(f)));
    let mut evidence = text(dir.join("epochs.tsv"));
    for line in [
        "generate --fixture short --dir {}",
        "check-stream {}",
        "run --dir {}",
        "run --dir {} --keep-images 9",
        "run --dir {} --fixture golden",
        "run --dir {} --kill-seed 1 --kills 1",
        "export {}",
        "report summary {}",
        "check {}",
        "compare {}",
    ] {
        let e = on_dir(&dir, line);
        assert_ne!(e.code, None, "`{line}`: {e:?}");
        assert!(results.map(|f| read(dir.join(f))) == before, "`{line}`");
        let now = text(dir.join("epochs.tsv"));
        assert!(now.starts_with(&evidence), "`{line}` took a line away");
        evidence = now;
    }
}

// @spec NC-GYM-CARD-PROOF-065
#[test]
#[ignore = "needs lanes wire, world-*, oracle-*, ops, settle, run-*, proof-kill, proof-matrix, proof-compare"]
fn sinks_left_by_a_kill_before_the_first_commit_do_not_stop_the_next_run() {
    let dir = copy(stream(HOSTILE), "before-first-commit");
    std::fs::write(dir.join("egress.bin"), [7; 3 * 128 + 5]).unwrap();
    std::fs::write(dir.join("dlq.bin"), [7; 128]).unwrap();
    std::fs::write(dir.join("epochs.tsv"), "format 1\nlife\t0\t0\t0\n").unwrap();
    let e = on_dir(&dir, "run --dir {}");
    assert_eq!((e.code, &e.out), (Some(0), &finished(HOSTILE).1.out), "{}", e.err);
    assert_eq!(tsv(&dir, "life")[1], ["life", "1", "0", "0"]);
}

// @spec NC-GYM-CARD-PROOF-070, NC-GYM-CARD-PROOF-432
#[test]
#[ignore = "needs lanes wire, world-*, oracle-*, ops, settle, run-*, proof-kill, proof-matrix, proof-compare"]
fn a_second_line_with_another_state_root_fails_the_next_run() {
    let dir = copy(&finished(SHORT).0, "two-roots");
    let mut line = tsv(&dir, "epoch")[3].clone();
    line[2] = "8".into();
    let agreeing = line.join("\t");
    let root = &line[7];
    line[7] = format!("{}{}", if root.starts_with('0') { '1' } else { '0' }, &root[1..]);
    let append = |l: &str| std::fs::write(dir.join("epochs.tsv"), text(dir.join("epochs.tsv")) + l + "\n").unwrap();
    append(&agreeing);
    assert_eq!(on_dir(&dir, "run --dir {}").code, Some(0), "a second line that agrees is no failure");
    append(&line.join("\t"));
    let e = on_dir(&dir, "run --dir {}");
    assert_eq!(e.code, Some(1), "{e:?}");
    assert!(e.err.contains("epoch 4"), "{e:?}");
}
