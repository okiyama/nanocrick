// lane: proof-barriers
//! The suite `barriers` over the card year itself (`proof-design.md` §5.6). What it plans, counts and demands is
//! tested over a model in `src/proof/barriers/tests.rs`.

use nc_gym_card::proof::barriers::parts::{attack, ALL_LANDED, LOADED, PARTITION, RESTORED};
use nc_gym_card::proof::barriers::situations::Situation;
use nc_gym_card::proof::barriers::{assertion, barriers, CardYear, Check, Facts, Images, Seen, Target};
use nc_gym_card::proof::compare::payments::payment_cases;
use nc_gym_card::proof::epochs::{Epochs, LifeLine};
use nc_gym_card::proof::image::{export_bytes, newest};
use nc_gym_card::proof::plan::{Cut, Kill, KillClass, KillIndex, Plan, PlanTopology, Tail};
use nc_gym_card::proof::{ProofError, Scale, SuiteContext};
use nc_gym_card::run::constants::run_constants;
use nc_gym_card::proof::life::topology_line;
use nc_gym_card::run::{files, start, Expected, NoWrappers, Options};
use nc_gym_card::world::Manifest;
use std::collections::{BTreeMap, BTreeSet};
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
// @spec NC-GYM-CARD-PROOF-890, NC-GYM-CARD-PROOF-893, NC-GYM-CARD-PROOF-894, NC-GYM-CARD-PROOF-898, NC-GYM-CARD-PROOF-899, NC-GYM-CARD-PROOF-1105, NC-GYM-CARD-PROOF-1108
#[test]
fn the_suite_barriers_passes_at_scale_fast_and_every_planned_kill_landed() {
    let report = barriers(&context("suite", None)).unwrap();
    let text = report.render();
    println!("{text}");
    assert!(report.passed(), "{text}");
    let planned: u64 = report.faults.values().map(|f| f.planned).sum();
    let landed: u64 = report.faults.values().map(|f| f.landed).sum();
    assert_eq!(planned, landed);
    // In `short` every interval dirties every page, so the three kinds make 11, 13 and 11 calls and write 3, 4 and 4
    // times, the header included. Whole kills with the one past the end, torn body writes, torn headers; two kills for each.
    let (creation, rewrite, cached) = (12 + 6 + 20, 14 + 9 + 20, 12 + 9 + 20);
    assert!(landed >= 2 * (2 * creation + 4 * (rewrite + cached)) + 3, "{landed}\n{text}");
    // The epochs of `short` that the scale asks for; its first statements are in epoch 6.
    assert!(report.notes.iter().any(|n| n.contains("short") && n.contains("1, 2, 3, 6, 9")), "{:?}", report.notes);
    // The first with dead letters before it and in it.
    assert!(report.notes.iter().any(|n| n == "hostile-short: epochs 4"), "{:?}", report.notes);
    assert!(report.lives_fresh > 0 && report.lives_resumed > report.lives_fresh);
    for group in ["rules version 1", "rules version 2", "partition 3", "partition 2,1", "partition 1,2", "partition 1,1,1"] {
        let count = &report.assertions[&format!("{ALL_LANDED}, {group}")];
        assert!(count.floor >= 1 && count.evaluated >= count.floor && count.failed == 0, "{group}: {count:?}");
        let line = report.notes.iter().find(|n| n.starts_with(&format!("{group}: "))).unwrap_or_else(|| panic!("no counts for {group}"));
        assert!(!line.contains(" 0 landed"), "{line}");
    }
    for name in [PARTITION, LOADED, RESTORED] {
        assert!(report.assertions[name].evaluated > 0, "{name}");
    }
    for epochs in ["P2: epochs 25", "P21: epochs 12", "payments: epochs 66", "hostile-payments: epochs 58", "calendar: epochs "] {
        assert!(report.notes.iter().any(|n| n.starts_with(epochs)), "{epochs}: {:?}", report.notes);
    }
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
    // The header of a creation, of a rewrite and of a commit from the cache: cut inside its 128 bytes and behind them.
    for (from, epoch, header) in [(1, 2, 7), (2, 3, 11), (1, 3, 9)] {
        for (cut, shows) in [(8, true), (2048, false)] {
            let (landed, seen) = kill(from, header, cut, epoch, &format!("header-{from}-{epoch}-{cut}"));
            assert_eq!((landed.failure, seen.tear_shows), (None, Some(shows)), "{from} {epoch} {cut}");
        }
    }
    // The same life, judged against an uninterrupted run whose image has other bytes before the cut, and one whose
    // image has behind the cut what a rewrite leaves there: zeros.
    let image = Path::new(env!("CARGO_TARGET_TMPDIR")).join("proof-barriers-tears/barriers/short/reference/images/epoch-3.img");
    let sound = std::fs::read(&image).unwrap();
    let mut other = sound.clone();
    other[3] ^= 1;
    std::fs::write(&image, other).unwrap();
    let (landed, seen) = kill(2, 11, 8, 3, "other");
    assert!(landed.failure.is_some_and(|why| why.contains("neither the old nor the new")));
    assert_eq!(seen.tear_shows, None);
    let mut zeros = sound.clone();
    zeros[8..4096].fill(0);
    std::fs::write(&image, zeros).unwrap();
    let (landed, seen) = kill(2, 11, 8, 3, "zeros");
    assert_eq!((landed.failure, seen.tear_shows), (None, Some(false)));
}

// ---------------------------------------------------------------- rules version 2 and the partitions

// @spec NC-GYM-CARD-PROOF-890, NC-GYM-CARD-PROOF-891
#[test]
fn the_situations_of_the_five_streams_lie_at_the_epochs_that_the_attacks_rest_on() {
    use Situation::*;
    let year = CardYear::new(&context("situations", None)).unwrap();
    let found = |stream: &'static str| {
        let epochs = year.facts(stream).unwrap().timeline.epochs.len() as u64;
        (epochs, year.situations(stream).unwrap())
    };
    let at = |positions: &[u64]| positions.iter().copied().collect::<BTreeSet<u64>>();
    let (epochs, p2) = found("P2");
    assert_eq!((epochs, &p2[&UncreditedPayment], &p2[&FailedDueTest]), (61, &at(&[25]), &at(&[25, 56])));
    let (_, p21) = found("P21");
    assert_eq!((&p21[&UncreditedPayment], &p21[&PassedDueTest], &p21[&FailedDueTest]), (&at(&[12]), &at(&[25]), &at(&[56])));
    let due = |last: &[u64]| at(&[&[29, 33, 34, 35], last].concat());
    let (epochs, payments) = found("payments");
    assert_eq!((epochs, &payments[&PercentageMinimum], &payments[&IntoCredit]), (67, &at(&[37, 38, 39, 40, 66]), &at(&[34])));
    assert_eq!((&payments[&FailedDueTest], &payments[&PassedDueTest]), (&due(&[60, 62, 63, 64]), &due(&[60, 62, 63, 64])));
    let (epochs, hostile) = found("hostile-payments");
    assert_eq!((epochs, &hostile[&PercentageMinimum], &hostile[&IntoCredit]), (65, &at(&[37, 38, 39, 40, 64]), &at(&[1, 2, 34, 57])));
    assert_eq!((&hostile[&FailedDueTest], &hostile[&PassedDueTest]), (&due(&[59, 61, 62]), &due(&[59, 61, 62])));
    let (epochs, calendar) = found("calendar");
    assert_eq!((epochs, calendar[&FailedDueTest].last(), calendar[&PassedDueTest].last()), (123, Some(&120), Some(&120)));
    // Every barrier of these three stands behind an effective TICK, so no payment waits there.
    for stream in [&payments, &hostile, &calendar] {
        assert!(stream.get(&UncreditedPayment).is_none_or(BTreeSet::is_empty));
    }
}

/// What a wrong recovery makes of the slots it loads.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
enum Defect {
    None,
    /// The payment fields of every LEDGER slot are zeros.
    LosesPaymentBytes,
    /// A payment in the window is credited as the image is loaded and stays in the window.
    CreditsTwice,
}

/// The card year with a defective recovery: before the last life starts, the newest image is replaced by what that
/// recovery would load, with roots that fit.
struct Recovery {
    year: CardYear,
    defect: Defect,
}

/// Returns how many LEDGER slots changed.
fn spoil(dir: &Path, defect: Defect) -> usize {
    let accounts = run_constants(&Manifest::read(&dir.join(files::MANIFEST)).unwrap()).unwrap().accounts() as usize;
    let (path, mut image) = newest(dir).unwrap().unwrap();
    let mut changed = 0;
    for slot in image.slots.as_chunks_mut::<64>().0[1 + accounts..][..accounts].iter_mut() {
        let before = *slot;
        let mut waiting = [0; 8];
        waiting[..6].copy_from_slice(&slot[32..38]);
        let cents = i64::from_le_bytes(waiting);
        match defect {
            Defect::None => {}
            Defect::LosesPaymentBytes => {
                slot[32..40].fill(0);
                slot[48..57].fill(0);
            }
            Defect::CreditsTwice => {
                for (at, change) in [(0, -cents), (48, cents)] {
                    let field: &mut [u8; 8] = (&mut slot[at..at + 8]).try_into().unwrap();
                    *field = i64::from_le_bytes(*field).wrapping_add(change).to_le_bytes();
                }
            }
        }
        changed += usize::from(*slot != before);
    }
    std::fs::write(path, export_bytes(&image)).unwrap();
    changed
}

impl Target for Recovery {
    fn run_all<J: Send, R: Send>(&self, jobs: Vec<J>, run: impl Fn(J) -> R + Sync) -> Vec<R> {
        self.year.run_all(jobs, run)
    }
    fn facts(&self, stream: &'static str) -> Result<Facts, ProofError> {
        self.year.facts(stream)
    }
    fn situations(&self, stream: &'static str) -> Result<BTreeMap<Situation, BTreeSet<u64>>, ProofError> {
        self.year.situations(stream)
    }
    fn prepare(&self, stream: &'static str, from: u64) -> Result<(), ProofError> {
        self.year.prepare(stream, from)
    }
    fn copy(&self, stream: &'static str, from: u64, case: &str) -> Result<PathBuf, ProofError> {
        self.year.copy(stream, from, case)
    }
    fn kill(&self, stream: &'static str, dir: &Path, life: u64, plan: &Plan, before: u64) -> Result<(Check, Seen), ProofError> {
        self.year.kill(stream, dir, life, plan, before)
    }
    fn finish(&self, stream: &'static str, dir: &Path, life: u64, plan: &Plan) -> Result<(Check, Seen), ProofError> {
        let changed = spoil(dir, self.defect);
        assert_eq!(changed > 0, self.defect != Defect::None, "the defect has to touch a slot of this image");
        self.year.finish(stream, dir, life, plan)
    }
    fn images(&self, dir: &Path) -> Result<Images, ProofError> {
        self.year.images(dir)
    }
    fn check_disk(&self, stream: &'static str, dir: &Path, survivor: u64) -> Result<Vec<Check>, ProofError> {
        self.year.check_disk(stream, dir, survivor)
    }
    fn check_next_life(&self, stream: &'static str, survivor: u64, seen: &Seen) -> Vec<Check> {
        self.year.check_next_life(stream, survivor, seen)
    }
    fn compare(&self, stream: &'static str, dir: &Path) -> Result<Vec<Check>, ProofError> {
        self.year.compare(stream, dir)
    }
    fn discard(&self, dir: &Path) {
        self.year.discard(dir);
    }
}

// @spec NC-GYM-CARD-PROOF-1107, NC-GYM-CARD-PROOF-1106
#[test]
fn a_recovery_that_loses_the_payment_bytes_or_credits_a_payment_twice_fails_the_version_2_cases_by_name() {
    // The first kill lies past the end of the commit, so the image with the uncredited payment is the one restored.
    for (n, case) in [
        "P2-epoch25-from24-call99-whole-restore3",
        "P2-epoch25-from23-call99-whole-restore16-partition2,1",
        "P21-epoch12-from11-call99-whole-restore0",
    ]
    .into_iter()
    .enumerate()
    {
        for defect in [Defect::None, Defect::LosesPaymentBytes, Defect::CreditsTwice] {
            let year = CardYear::new(&context(&format!("recovery-{n}-{defect:?}"), Some(case))).unwrap();
            let report = attack(&Recovery { year, defect }, Scale::Fast, Some(case)).unwrap();
            let text = report.render();
            assert_eq!(report.passed(), defect == Defect::None, "{case} {defect:?}: {text}");
            for name in [assertion::DIGEST, assertion::EPOCHS] {
                let named = report.failures.iter().any(|f| f.contains(case) && f.contains(name));
                assert_eq!(named, defect != Defect::None, "{case} {defect:?} {name}: {text}");
            }
        }
    }
}

// @spec NC-GYM-CARD-PROOF-1109
#[test]
fn a_life_with_a_number_names_the_topology_it_passes_on_even_when_it_is_killed_in_its_restore() {
    let p2 = payment_cases().into_iter().find(|case| case.id == "P2").unwrap();
    let life = |partition: &str, kill: &str, numbered: bool| {
        let dir = scratch(&format!("topology-{}-{}", partition.replace(',', ""), kill.split(':').next().unwrap()));
        p2.stream.write(&dir, "p2").unwrap();
        let plan = format!("{kill}@{partition}/b512/r64/v1+0,0,0x0000000000000000");
        let mut command = Command::new(EXE);
        command.arg("life").arg(&dir).args(["--plan", &plan]);
        if numbered {
            command.args(["--life", "1"]);
        }
        if kill != "finish" {
            command.arg("--evidence").arg(dir.join("life-1.tsv"));
        }
        let ended = command.output().unwrap();
        let said = String::from_utf8(ended.stderr).unwrap();
        let named: Vec<String> = said.lines().filter(|l| l.starts_with("topology ")).map(str::to_string).collect();
        (ended.status.code(), named)
    };
    for partition in ["3", "2,1", "1,2", "1,1,1"] {
        let line = format!("topology {partition}/b512/r64/v1");
        for (kill, code) in [("restore:0:0:-", None), ("commit:2:4:-", None), ("finish", Some(0))] {
            assert_eq!(life(partition, kill, true), (code, vec![line.clone()]), "{partition} {kill}");
        }
    }
    assert_eq!(life("2,1", "finish", false), (Some(0), vec![]));
}

// @spec NC-GYM-CARD-PROOF-1109
#[test]
fn the_topology_line_of_the_options_is_the_topology_that_start_gives_the_engine() {
    let p2 = payment_cases().into_iter().find(|case| case.id == "P2").unwrap();
    for partition in [vec![3], vec![2, 1], vec![1, 2], vec![1, 1, 1]] {
        let dir = scratch(&format!("given-{}", partition.len() * 10 + partition[0] as usize));
        p2.stream.write(&dir, "p2").unwrap();
        let told = PlanTopology { partition, batch: 512, ring: 64, verify: true };
        let options = Options { topology: told.to_topology(), stop_at_epoch: Some(2) };
        let given = start(&dir, &options, &Expected::default(), &mut NoWrappers).unwrap().topology;
        assert_eq!(topology_line(&options), topology_line(&Options { topology: given, stop_at_epoch: None }));
        assert_eq!(topology_line(&options), format!("topology {}/b512/r64/v1", told.partition.iter().map(u64::to_string).collect::<Vec<_>>().join(",")));
    }
}

/// A stand-in for the binary: a shell script that changes the arguments and then becomes the card year.
fn stand_in(name: &str, script: &str) -> PathBuf {
    use std::os::unix::fs::PermissionsExt;
    let path = scratch(&format!("stand-in-{name}")).join("card-year");
    std::fs::write(&path, format!("#!/bin/bash\n{}\n", script.replace("EXE", EXE))).unwrap();
    std::fs::set_permissions(&path, std::fs::Permissions::from_mode(0o755)).unwrap();
    path
}

// @spec NC-GYM-CARD-PROOF-1108, NC-GYM-CARD-PROOF-1106
#[test]
fn a_card_year_that_runs_every_life_in_one_stage_or_names_no_topology_fails_the_case_by_name() {
    let case = "P2-epoch25-from24-call5-whole-restore3-partition2,1";
    let run = |name: &str, script: &str| {
        let binary = stand_in(name, script);
        attack(&CardYear::new(&SuiteContext { binary, ..context(&format!("stood-{name}"), Some(case)) }).unwrap(), Scale::Fast, Some(case)).unwrap()
    };
    let sound = run("sound", r#"exec "EXE" "$@""#);
    assert!(sound.passed(), "{}", sound.render());
    for (name, script) in [
        ("one-stage", r#"exec "EXE" "${@/@2,1\//@3/}""#),
        ("silent", r#"exec "EXE" "$@" 2> >(grep -v '^topology ' >&2)"#),
    ] {
        let report = run(name, script);
        assert!(!report.passed() && report.failures.iter().any(|f| f.contains(case) && f.contains(PARTITION)), "{name}: {}", report.render());
        // The outputs are right, so nothing else would have shown it.
        assert_eq!(report.failures.len(), 1, "{name}: {}", report.render());
    }
}

// @spec NC-GYM-CARD-PROOF-1109
#[test]
fn a_life_that_stops_early_and_a_raw_one_name_their_topology_too() {
    let p2 = payment_cases().into_iter().find(|case| case.id == "P2").unwrap();
    for (n, more) in [&["--stop-at-epoch", "2"][..], &["--raw"]].into_iter().enumerate() {
        let dir = scratch(&format!("short-life-{n}"));
        p2.stream.write(&dir, "p2").unwrap();
        // `--raw` is `assemble` alone, which makes no sinks.
        for sink in [files::EGRESS, files::DLQ] {
            std::fs::write(dir.join(sink), []).unwrap();
        }
        let plan = "finish@1,2/b512/r64/v0+0,0,0x0000000000000000";
        let ended = Command::new(EXE).arg("life").arg(&dir).args(["--plan", plan, "--life", "1"]).args(more).output().unwrap();
        let said = String::from_utf8(ended.stderr).unwrap();
        assert_eq!((ended.status.code(), said.lines().filter(|l| *l == "topology 1,2/b512/r64/v0").count()), (Some(0), 1), "{more:?}: {said}");
    }
}
