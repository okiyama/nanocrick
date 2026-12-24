// lane: proof-barriers
//! The suite over a model of the savepoint pair: the calls of each commit kind and what each call leaves on disk are
//! written here from `proof-design.md` §5.3, apart from `schedule`, which predicts the survivor.

use super::super::epochs::Mark;
use super::super::life::Phase;
use super::super::plan::{Cut, Kill, KillClass, KillIndex, PlanTopology, Tail};
use super::super::suite::{FaultCount, Suite};
use super::assertion::*;
use super::*;
use std::collections::BTreeSet;
use std::sync::Mutex;

mod parts;
mod situations;

const SCALES: [Scale; 3] = [Scale::Fast, Scale::Release, Scale::Long];

/// Epoch ids of `short`: gaps, so that an id is not mistaken for a position.
const SHORT: [u64; 9] = [1, 2, 3, 14, 15, 16, 27, 28, 29];
const OTHER: [u64; 4] = [5, 6, 7, 9];
/// Its third epoch is the first with dead letters before it and in it.
const DEAD: [u64; 5] = [1, 3, 4, 5, 8];
/// The streams of rules version 2, and the one of them with gaps in its ids.
const PAID: [u64; 6] = [1, 2, 3, 4, 5, 6];
const PAID_HOSTILE: [u64; 6] = [1, 2, 4, 5, 7, 8];
/// Bytes of an image of the model: its header page, five pages of slots and a page of trailer.
const IMAGE: u64 = 28672;

/// The epochs of a version 2 stream of the model that have each situation, positions. The first, the second and the last
/// epoch have some too, which no attack may take.
fn having(stream: &str) -> &'static [(Situation, &'static [u64])] {
    use Situation::*;
    match stream {
        "P2" => &[(UncreditedPayment, &[4]), (FailedDueTest, &[4, 5])],
        "P21" => &[(UncreditedPayment, &[3]), (FailedDueTest, &[5]), (PassedDueTest, &[4])],
        "calendar" => &[(FailedDueTest, &[3, 4, 6]), (PassedDueTest, &[4, 6])],
        "payments" => &[(FailedDueTest, &[1, 4]), (PassedDueTest, &[4]), (PercentageMinimum, &[3, 5]), (IntoCredit, &[3])],
        "hostile-payments" => &[(FailedDueTest, &[4]), (PassedDueTest, &[4]), (PercentageMinimum, &[3]), (IntoCredit, &[1, 2, 5, 6])],
        _ => &[],
    }
}

fn ids(stream: &str) -> &'static [u64] {
    match stream {
        "short" => &SHORT,
        "hostile-short" => &DEAD,
        "golden" | "hostile" => &OTHER,
        "P2" | "P21" | "calendar" | "payments" => &PAID,
        "hostile-payments" => &PAID_HOSTILE,
        _ => panic!("the suite has no business with {stream}"),
    }
}

/// The header of the epoch at position `g`. Its last eight bytes are the same in every epoch and not zero, so a tear at
/// 120 installs it over an older header and not in a file that was cut first.
fn header(g: u64) -> [u8; 128] {
    let mut h = [g as u8; 128];
    h[120..].fill(0xEE);
    h
}

fn timeline(stream: &str) -> Timeline {
    let line = |(i, &epoch_id): (usize, &u64)| {
        let g = i as u64 + 1;
        EpochLine { mark: Mark::Closed, life: 0, epoch_id, ingress: 10 * g, egress: 4 * g, dlq: g, state_root: [g as u8; 32], header: header(g) }
    };
    let epochs: Vec<EpochLine> = ids(stream).iter().enumerate().map(line).collect();
    Timeline { records: 10 * epochs.len() as u64 + 1, epochs, ticks: vec![] }
}

#[derive(Clone, Copy, Debug)]
struct Image {
    header: [u8; 128],
    /// The epoch whose slots and trailer the file holds in whole; 0 when it holds a mixture.
    body: u64,
}

#[derive(Clone, Debug, Default)]
struct Disk {
    files: [Option<Image>; 2],
}

impl Disk {
    /// A sound directory at epoch `g`.
    fn at(g: u64) -> Disk {
        let mut disk = Disk::default();
        for e in g.saturating_sub(1).max(1)..=g {
            disk.files[(e as usize + 1) % 2] = Some(Image { header: header(e), body: e });
        }
        disk
    }
    fn newest(&self) -> u64 {
        self.files.iter().flatten().filter(|f| f.body > 0 && f.header == header(f.body)).map(|f| f.body).max().unwrap_or(0)
    }
    fn images(&self) -> usize {
        self.files.iter().flatten().count()
    }
}

/// The calls of each kind, with the lengths of the writes. The model's dirty pages are scattered: a commit from the
/// cache writes its slots in runs of one, one and two pages.
const CREATION: [(&str, u64); 11] = [
    ("sync", 0),
    ("sync", 0),
    ("exists", 0),
    ("open", 0),
    ("set_len", 0),
    ("write_at", 20480),
    ("write_at", 4096),
    ("header", 4096),
    ("sync_data", 0),
    ("rename", 0),
    ("sync_dir", 0),
];
const REWRITE: [(&str, u64); 13] = [
    ("sync", 0),
    ("sync", 0),
    ("exists", 0),
    ("open", 0),
    ("set_len", 0),
    ("set_len", 0),
    ("write_at", 12288),
    ("write_at", 8192),
    ("start_writeback", 0),
    ("write_at", 4096),
    ("sync_data", 0),
    ("header", 4096),
    ("sync_header", 0),
];
const CACHED: [(&str, u64); 12] = [
    ("sync", 0),
    ("sync", 0),
    ("exists", 0),
    ("open", 0),
    ("write_at", 4096),
    ("write_at", 4096),
    ("write_at", 8192),
    ("start_writeback", 0),
    ("write_at", 4096),
    ("sync_data", 0),
    ("header", 4096),
    ("sync_header", 0),
];

/// The commit of the sixth epoch from the cache: twelve runs of one dirty page.
const CACHED_LONG: [(&str, u64); 21] = {
    let mut calls = [("write_at", 4096); 21];
    let ends = [("sync", 0), ("sync", 0), ("exists", 0), ("open", 0)];
    let mut n = 0;
    while n < 4 {
        calls[n] = ends[n];
        n += 1;
    }
    calls[16] = ("start_writeback", 0);
    calls[18] = ("sync_data", 0);
    calls[19] = ("header", 4096);
    calls[20] = ("sync_header", 0);
    calls
};

fn cached_calls(g: u64) -> &'static [(&'static str, u64)] {
    if g == 6 {
        &CACHED_LONG
    } else {
        &CACHED
    }
}

/// Calls of a restore by the number of image files (§5.3, *The calls of a restore*).
const RESTORE: [u64; 3] = [10, 15, 17];

/// What is wrong with the model.
#[derive(Clone, Copy, Debug, PartialEq)]
enum Fault {
    None,
    /// The kill of this class with this number, from 0, comes too late: the life ends by itself.
    NotLanded(KillClass, usize),
    /// The first evaluation of this check fails.
    Fails(&'static str),
    /// The first evaluation of this check is left out.
    Skips(&'static str),
    /// Every life forgets the savepoint and replays from record 0. Its outputs are right.
    Replays,
    /// The last call of a commit from the cache is named as one that such a commit does not make.
    NamesRename,
    /// After a kill a restore makes fewer calls than one of a prepared directory, so late indices fall behind its end.
    ShorterRestore,
    /// Every restore makes one call more than the design's table says.
    LongerRestore,
    /// The header of a commit in place never reaches the disk, though its call returns.
    LosesHeader,
    /// The first life of a chain leaves no `life` line.
    NoLifeLine,
    /// The commits leave out the `sync` of the DLQ. Nothing on disk shows it after a kill.
    NoDlqSync,
    /// A rewrite leaves the last page of its slots out.
    ShortWrite,
    /// Nobody reads the file after a torn write.
    TearNotRead,
    /// The files are read after torn writes, and every one holds what the whole write leaves.
    TearsShowNothing,
    /// Every life runs in one stage and says so, whatever it is told.
    OneStage,
    /// No life says in which topology it runs.
    NamesNoTopology,
    /// The images of this stream never have this situation.
    Lacks(&'static str, Situation),
    /// This method of the target returns an error at its call with this number, from 0.
    Errs(&'static str, usize),
    /// The same, and it panics.
    Panics(&'static str, usize),
}

#[derive(Clone, Debug, PartialEq)]
enum Event {
    Prepared(&'static str, u64),
    Copied(&'static str, u64, String),
    Life(String, u64, Plan),
    Compared(String),
    Discarded(String),
}

struct Model {
    fault: Fault,
    disks: Mutex<BTreeMap<PathBuf, Disk>>,
    log: Mutex<Vec<Event>>,
    /// Kills asked for, by class.
    kills: Mutex<BTreeMap<KillClass, usize>>,
    /// Calls of the method that `Errs` or `Panics` names.
    asked: Mutex<usize>,
    /// Whether `Fails` or `Skips` has struck.
    struck: Mutex<bool>,
}

impl Model {
    fn new(fault: Fault) -> Model {
        Model { fault, disks: Mutex::default(), log: Mutex::default(), kills: Mutex::default(), asked: Mutex::default(), struck: Mutex::default() }
    }
    fn log(&self, event: Event) {
        self.log.lock().unwrap().push(event);
    }
    fn events(&self) -> Vec<Event> {
        self.log.lock().unwrap().clone()
    }
    fn errs(&self, method: &str) -> Result<(), ProofError> {
        if !matches!(self.fault, Fault::Errs(m, _) | Fault::Panics(m, _) if m == method) {
            return Ok(());
        }
        let asked = {
            let mut asked = self.asked.lock().unwrap();
            *asked += 1;
            *asked
        };
        match self.fault {
            Fault::Errs(_, n) if n + 1 == asked => Err(ProofError::new(74, format!("planted error of {method}"))),
            Fault::Panics(_, n) if n + 1 == asked => panic!("planted panic of {method}"),
            _ => Ok(()),
        }
    }
    /// The checks as a harness would hand them over, with the planted fault.
    fn checks(&self, made: Vec<(&'static str, bool)>) -> Vec<Check> {
        let mut struck = self.struck.lock().unwrap();
        let mut out = Vec::new();
        for (assertion, holds) in made {
            let mut failure = (!holds).then(|| format!("{assertion}: found otherwise"));
            if !*struck && self.fault == Fault::Skips(assertion) {
                *struck = true;
                continue;
            }
            if !*struck && self.fault == Fault::Fails(assertion) {
                *struck = true;
                failure = Some(format!("planted failure of {assertion}"));
            }
            out.push(Check { assertion, failure });
        }
        out
    }
    /// What a life left, with the topology it says it runs in.
    fn named(&self, seen: Seen, plan: &Plan) -> Seen {
        let topology = match self.fault {
            Fault::OneStage => Some(PlanTopology::default()),
            Fault::NamesNoTopology => None,
            _ => Some(plan.topology.clone()),
        };
        Seen { topology, ..seen }
    }
    /// One life. Returns whether its planned kill landed; a finishing life has none.
    fn life(&self, stream: &'static str, dir: &Path, life: u64, plan: &Plan) -> (bool, Seen) {
        assert!(life > 0, "life 0 is the one that prepared the directory, and its lines are in epochs.tsv");
        self.log(Event::Life(name(dir), life, plan.clone()));
        let strikes = plan.kill.is_some_and(|k| {
            let mut kills = self.kills.lock().unwrap();
            let n = kills.entry(k.class).or_default();
            *n += 1;
            self.fault != Fault::NotLanded(k.class, *n - 1)
        });
        let kill = plan.kill.filter(|_| strikes);
        let (ids, lines) = (ids(stream), timeline(stream).epochs);
        let mut disks = self.disks.lock().unwrap();
        let disk = disks.get_mut(dir).unwrap();
        let mut seen = Seen::default();
        let mut calls = RESTORE[disk.images()];
        match self.fault {
            Fault::ShorterRestore if life > 1 => calls -= 3,
            Fault::LongerRestore => calls += 1,
            _ => {}
        }
        let start = if self.fault == Fault::Replays { 0 } else { disk.newest() };
        let id = |g: u64| if g == 0 { 0 } else { ids[g as usize - 1] };
        let evidence = |phase, epoch_id, ordinal, call: &str, write, calls| Evidence {
            phase,
            epoch_id,
            ordinal,
            call: call.into(),
            file: if call == "sync" { ["egress.bin", "dlq.bin"][ordinal as usize % 2] } else { "sp.a" }.into(),
            write,
            calls,
        };
        if let Some(Kill { class: KillClass::Restore, epoch_id, index, .. }) = kill {
            assert_eq!(epoch_id, id(disk.newest()), "a restore kill names the epoch restored");
            match index {
                KillIndex::At(n) if n < calls => {
                    seen.evidence = Some(evidence(Phase::Restore, 0, n, "open", None, None));
                    return (true, seen);
                }
                _ => seen.evidence = Some(evidence(Phase::After, epoch_id, calls, "pull", None, Some(calls))),
            }
        }
        seen.resumed = Some(LifeLine { life, epoch_id: id(start), ingress: 10 * start }).filter(|_| self.fault != Fault::NoLifeLine || life > 1);
        if seen.evidence.is_some() {
            return (true, seen);
        }
        if start == 0 {
            *disk = Disk::default();
        }
        // The file restored from has its leaves in the cache, and so has every file written since.
        let mut cached = [false; 2];
        if start > 0 {
            cached[(start as usize + 1) % 2] = true;
        }
        for g in start + 1..=ids.len() as u64 {
            let file = (g as usize + 1) % 2;
            let commit: &[(&str, u64)] = match (disk.files[file].is_some(), cached[file]) {
                (false, _) => &CREATION,
                (true, false) => &REWRITE,
                (true, true) => cached_calls(g),
            };
            let aim = kill.filter(|k| k.class == KillClass::Commit && k.epoch_id == id(g));
            let mut temporary = false;
            let mut calls: Vec<(&str, u64)> = commit.to_vec();
            if self.fault == Fault::NoDlqSync {
                calls.remove(1);
            }
            if self.fault == Fault::ShortWrite && !cached[file] && disk.files[file].is_some() {
                calls[7].1 -= 4096;
            }
            let mut end = 4096;
            for (n, &(call, length)) in calls.iter().enumerate() {
                let offset = if call == "header" { 0 } else { end };
                end += if call == "header" { 0 } else { length };
                let here = aim.is_some_and(|k| k.index == KillIndex::At(n as u64));
                let torn = aim.filter(|_| here).and_then(|k| match k.cut {
                    Cut::Whole => None,
                    Cut::Bytes(b) => Some(b),
                    Cut::Drawn(_) => panic!("this suite draws nothing"),
                });
                assert!(torn.is_none() || torn.unwrap() < length, "a cut of {torn:?} in {call} of {length}");
                let old = disk.files[file];
                match call {
                    "open" => temporary = old.is_none(),
                    "rename" => disk.files[file] = Some(Image { header: header(g), body: g }),
                    _ if temporary => {}
                    "set_len" => disk.files[file] = Some(Image { header: [0; 128], body: 0 }),
                    // The write after `start_writeback` is the trailer, the last piece of the body.
                    "write_at" => {
                        let whole = torn.is_none() && calls[n - 1].0 == "start_writeback";
                        disk.files[file] = Some(Image { body: if whole { g } else { 0 }, ..old.unwrap() });
                    }
                    "header" if self.fault != Fault::LosesHeader => {
                        let mut image = old.unwrap();
                        let upto = torn.unwrap_or(length).min(128) as usize;
                        image.header[..upto].copy_from_slice(&header(g)[..upto]);
                        disk.files[file] = Some(image);
                    }
                    _ => {}
                }
                if here {
                    let call = if self.fault == Fault::NamesRename && cached[file] && call == "sync_header" { "rename" } else { call };
                    let write = (length > 0).then(|| (offset, length, torn.unwrap_or(length)));
                    seen.evidence = Some(evidence(Phase::Commit, id(g), n as u64, call, write, None));
                    // A header cut behind its 128 bytes is as good as whole.
                    seen.tear_shows = torn.filter(|_| self.fault != Fault::TearNotRead).map(|b| self.fault != Fault::TearsShowNothing && (call != "header" || b < 128));
                    return (true, seen);
                }
            }
            cached[file] = true;
            seen.first_closed.get_or_insert_with(|| EpochLine { life, ..lines[g as usize - 1].clone() });
            if aim.is_some() {
                let calls = calls.len() as u64;
                seen.evidence = Some(evidence(Phase::After, id(g), calls, "pull", None, Some(calls)));
                return (true, seen);
            }
        }
        (plan.kill.is_none(), seen)
    }
}

fn name(dir: &Path) -> String {
    dir.to_str().unwrap().to_string()
}

impl Target for Model {
    /// In reverse, so that nothing can lean on the order.
    fn run_all<J: Send, R: Send>(&self, jobs: Vec<J>, run: impl Fn(J) -> R + Sync) -> Vec<R> {
        let mut out: Vec<R> = jobs.into_iter().rev().map(run).collect();
        out.reverse();
        out
    }
    fn facts(&self, stream: &'static str) -> Result<Facts, ProofError> {
        Ok(Facts { timeline: timeline(stream), first_statement: (stream == "short").then_some(6), image_bytes: IMAGE })
    }
    fn situations(&self, stream: &'static str) -> Result<BTreeMap<Situation, BTreeSet<u64>>, ProofError> {
        let lacks = |s: Situation| self.fault == Fault::Lacks(stream, s);
        Ok(having(stream).iter().filter(|(s, _)| !lacks(*s)).map(|(s, at)| (*s, at.iter().copied().collect())).collect())
    }
    fn prepare(&self, stream: &'static str, from: u64) -> Result<(), ProofError> {
        self.errs("prepare")?;
        assert!(from == 0 || ids(stream).contains(&from), "{from} is no epoch id of {stream}");
        self.log(Event::Prepared(stream, from));
        Ok(())
    }
    fn copy(&self, stream: &'static str, from: u64, case: &str) -> Result<PathBuf, ProofError> {
        self.errs("copy")?;
        assert!(self.log.lock().unwrap().contains(&Event::Prepared(stream, from)), "{stream} at {from} was never prepared");
        self.log(Event::Copied(stream, from, case.into()));
        let g = ids(stream).iter().position(|&id| id == from).map_or(0, |i| i as u64 + 1);
        let there = self.disks.lock().unwrap().insert(case.into(), Disk::at(g));
        assert!(there.is_none(), "two cases share the directory {case}");
        Ok(case.into())
    }
    fn kill(&self, stream: &'static str, dir: &Path, life: u64, plan: &Plan, before: u64) -> Result<(Check, Seen), ProofError> {
        self.errs("kill")?;
        assert!(plan.kill.is_some());
        let newest = self.disks.lock().unwrap()[dir].newest();
        assert!(before == newest || matches!(self.fault, Fault::Replays | Fault::LosesHeader), "before {before}, on disk {newest}");
        let (landed, seen) = self.life(stream, dir, life, plan);
        let seen = self.named(seen, plan);
        Ok((Check { assertion: LANDED, failure: (!landed).then(|| "exited 0".into()) }, seen))
    }
    fn finish(&self, stream: &'static str, dir: &Path, life: u64, plan: &Plan) -> Result<(Check, Seen), ProofError> {
        self.errs("finish")?;
        assert!(plan.kill.is_none());
        let (_, seen) = self.life(stream, dir, life, plan);
        let seen = self.named(seen, plan);
        let failure = (self.fault == Fault::Fails(FINISHED)).then(|| "exited 1".into());
        Ok((Check { assertion: FINISHED, failure }, seen))
    }
    fn images(&self, dir: &Path) -> Result<Images, ProofError> {
        self.errs("images")?;
        let disk = self.disks.lock().unwrap()[dir].clone();
        let valid = disk.files.iter().flatten().filter(|f| f.body > 0 && f.header == header(f.body)).count();
        Ok(Images { files: disk.images() as u64, valid: valid as u64 })
    }
    fn check_disk(&self, _: &'static str, dir: &Path, survivor: u64) -> Result<Vec<Check>, ProofError> {
        self.errs("check_disk")?;
        let disk = self.disks.lock().unwrap()[dir].clone();
        let right = disk.newest() == survivor;
        Ok(self.checks(match survivor {
            0 => vec![(SURVIVOR, right), (NO_IMAGE, disk.images() == 0)],
            _ => vec![(SURVIVOR, right), (SURVIVOR_INGRESS, right), (SURVIVOR_HEADER, right)],
        }))
    }
    fn check_next_life(&self, stream: &'static str, survivor: u64, seen: &Seen) -> Vec<Check> {
        let resumed = seen.resumed.map(|l| (RESUMED_AT, l.ingress == 10 * survivor));
        let first = seen.first_closed.as_ref().map(|e| (FIRST_EPOCH, ids(stream).get(survivor as usize) == Some(&e.epoch_id)));
        self.checks(resumed.into_iter().chain(first).collect())
    }
    fn compare(&self, _: &'static str, dir: &Path) -> Result<Vec<Check>, ProofError> {
        self.errs("compare")?;
        self.log(Event::Compared(name(dir)));
        Ok(self.checks(vec![(DIGEST, true), (EPOCHS, true)]))
    }
    fn discard(&self, dir: &Path) {
        self.log(Event::Discarded(name(dir)));
    }
}

fn ran(fault: Fault, scale: Scale) -> (Run, Vec<String>) {
    let run = drive(&Model::new(fault), scale, None).unwrap();
    let failures = judge(&run);
    (run, failures)
}

/// The checks of a run that failed, by name.
fn failed_checks(run: &Run) -> BTreeSet<&'static str> {
    run.results.iter().flat_map(|r| &r.checks).filter(|c| c.failure.is_some()).map(|c| c.assertion).collect()
}

/// The chains of a run, with their results.
fn chains(run: &Run) -> Vec<(&'static str, Attack, u64, Option<u64>, u64, &CaseResult)> {
    let position = |stream: &str, id: u64| ids(stream).iter().position(|&i| i == id).map_or(0, |i| i as u64 + 1);
    let of = |r: &'_ CaseResult| match r.case {
        Case::Chain { stream, epoch, from, call, cut, restore } => {
            Some((stream, Attack { epoch: position(stream, epoch), from: position(stream, from) }, call, cut, restore.unwrap()))
        }
        Case::Restore { .. } => None,
    };
    run.results.iter().filter_map(|r| of(r).map(|(s, a, c, t, k)| (s, a, c, t, k, r))).collect()
}

fn calls_of(a: Attack) -> &'static [(&'static str, u64)] {
    match (a.epoch, a.epoch - a.from) {
        (1 | 2, _) => &CREATION,
        (_, 1) => &REWRITE,
        _ => cached_calls(a.epoch),
    }
}

fn header_cuts(scale: Scale) -> Vec<u64> {
    match scale {
        Scale::Fast => (0..=16).map(|n| 8 * n).collect(),
        _ => (0..=128).collect(),
    }
}

// ---------------------------------------------------------------- what is planned

fn attacked(scale: Scale, stream: &str, epochs: u64, statement: Option<u64>) -> Vec<(u64, u64)> {
    attacks(scale, stream, epochs, statement).iter().map(|a| (a.epoch, a.from)).collect()
}

// @spec NC-GYM-CARD-PROOF-160, NC-GYM-CARD-PROOF-157
#[test]
fn at_scale_fast_the_first_three_epochs_the_first_with_a_statement_and_the_last_are_attacked() {
    assert_eq!(streams(Scale::Fast), ["short", "hostile-short"]);
    assert_eq!(attacked(Scale::Fast, "short", 9, Some(6)), [(1, 0), (2, 1), (3, 1), (3, 2), (6, 4), (6, 5), (9, 7), (9, 8)]);
    // It is the epoch the stream has, not the number 6; and one that is there twice is attacked once.
    assert_eq!(attacked(Scale::Fast, "short", 5, Some(4)), [(1, 0), (2, 1), (3, 1), (3, 2), (4, 2), (4, 3), (5, 3), (5, 4)]);
    assert_eq!(attacked(Scale::Fast, "short", 3, Some(3)), [(1, 0), (2, 1), (3, 1), (3, 2)]);
}

// @spec NC-GYM-CARD-PROOF-161, NC-GYM-CARD-PROOF-162, NC-GYM-CARD-PROOF-157
#[test]
fn above_scale_fast_every_epoch_is_attacked_and_every_one_above_2_from_both_epochs_before_it() {
    assert_eq!(streams(Scale::Release), ["short", "hostile-short"]);
    assert_eq!(streams(Scale::Long).iter().copied().collect::<BTreeSet<_>>(), BTreeSet::from(["golden", "hostile", "hostile-short", "short"]));
    let all = |epochs: u64| {
        let mut want = vec![(1, 0), (2, 1)];
        want.extend((3..=epochs).flat_map(|g| [(g, g - 2), (g, g - 1)]));
        want
    };
    assert_eq!(attacked(Scale::Release, "short", 9, Some(6)), all(9));
    for stream in ["short", "golden", "hostile"] {
        assert_eq!(attacked(Scale::Long, stream, 31, Some(30)), all(31), "{stream}");
    }
}

// @spec NC-GYM-CARD-PROOF-780, NC-GYM-CARD-PROOF-157
#[test]
fn at_every_scale_one_epoch_with_dead_letters_before_it_and_in_it_is_attacked() {
    // Dead letters after each epoch, and the position of the epoch to attack.
    for (dlq, want) in [
        (vec![1, 8, 12, 15], Some(3)),
        (vec![0, 8, 12, 15], Some(4)),
        (vec![1, 8, 8, 9], Some(4)),
        (vec![0, 0, 0, 0], None),
        (vec![2, 2, 2, 2], None),
        (vec![1, 2], None),
    ] {
        let mut timeline = timeline("short");
        timeline.epochs.truncate(dlq.len());
        for (line, &dlq) in timeline.epochs.iter_mut().zip(&dlq) {
            line.dlq = dlq;
        }
        let facts = Facts { timeline, first_statement: Some(1), image_bytes: IMAGE };
        assert_eq!(facts.named("hostile-short"), want, "{dlq:?}");
    }
    for scale in SCALES {
        assert_eq!(attacked(scale, "hostile-short", 5, Some(3)), [(3, 1), (3, 2)]);
        let made: BTreeSet<Attack> = chains(&ran(Fault::None, scale).0).iter().filter(|c| c.0 == "hostile-short").map(|c| c.1).collect();
        assert_eq!(made, BTreeSet::from([Attack { epoch: 3, from: 1 }, Attack { epoch: 3, from: 2 }]), "{scale:?}");
    }
}

// @spec NC-GYM-CARD-PROOF-781
#[test]
fn an_attack_the_scale_asks_for_and_the_plan_lost_fails_the_suite_and_so_does_a_lost_stream() {
    for scale in SCALES {
        let (sound, _) = ran(Fault::None, scale);
        let attacks: BTreeSet<_> = chains(&sound).iter().map(|c| (c.0, c.1)).collect();
        for (stream, a) in attacks {
            let id = |g: u64| if g == 0 { 0 } else { ids(stream)[g as usize - 1] };
            let gone = |case: &Case| matches!(case, Case::Chain { stream: s, epoch, from, .. } if (*s, *epoch, *from) == (stream, id(a.epoch), id(a.from)));
            let mut run = sound.clone();
            run.planned.retain(|c| !gone(c));
            run.results.retain(|r| !gone(&r.case));
            let name = format!("{stream}-epoch{}-from{}: the scale asks for this attack", id(a.epoch), id(a.from));
            assert!(judge(&run).iter().any(|f| f.starts_with(&name)), "{scale:?} {name}");
            assert!(!report(&run).passed());
        }
        for stream in streams(scale) {
            let mut run = sound.clone();
            run.facts.remove(stream);
            run.planned.retain(|c| c.stream() != *stream);
            run.results.retain(|r| r.case.stream() != *stream);
            assert!(judge(&run).iter().any(|f| f.starts_with(&format!("{stream}: the scale asks"))), "{scale:?} {stream}");
        }
    }
    // What a larger scale attacks is too much for a smaller one.
    let run = Run { scale: Scale::Fast, ..ran(Fault::None, Scale::Release).0 };
    assert!(judge(&run).iter().any(|f| f.contains("does not ask for it")));
}

// @spec NC-GYM-CARD-PROOF-782, NC-GYM-CARD-PROOF-783
#[test]
fn a_commit_that_leaves_out_the_sync_of_the_dlq_or_a_page_of_its_image_fails_the_suite_although_every_check_holds() {
    for (fault, why) in [(Fault::NoDlqSync, "sync dlq.bin"), (Fault::ShortWrite, "do not cover")] {
        let (run, failures) = ran(fault, Scale::Fast);
        assert_eq!(failed_checks(&run), BTreeSet::new(), "{fault:?}");
        assert!(failures.iter().any(|f| f.contains(why)), "{fault:?}: {failures:?}");
        assert!(!report(&run).passed());
    }
}

// @spec NC-GYM-CARD-PROOF-784, NC-GYM-CARD-PROOF-785, NC-GYM-CARD-PROOF-786
#[test]
fn a_torn_write_whose_file_nobody_read_and_a_write_no_tear_of_which_shows_fail_the_suite() {
    let (_, failures) = ran(Fault::TearNotRead, Scale::Fast);
    assert!(failures.iter().any(|f| f.contains("nobody looked at the file")), "{failures:?}");
    let (_, failures) = ran(Fault::TearsShowNothing, Scale::Fast);
    assert!(failures.iter().any(|f| f.contains("no tear of commit call 7 left other bytes")), "{failures:?}");
    // The cuts of a header at 128, 2048 and 4095 bytes leave what the whole write leaves, and are counted apart.
    let (run, _) = ran(Fault::None, Scale::Fast);
    let torn = run.planned.iter().filter(|c| matches!(c, Case::Chain { cut: Some(_), .. })).count();
    let attacks = chains(&run).iter().map(|c| (c.0, c.1)).collect::<BTreeSet<_>>().len();
    let want = format!("{} of {torn} left other bytes", torn - 3 * attacks);
    assert!(report(&run).notes.iter().any(|n| n.contains(&want)), "{want}: {:?}", report(&run).notes);
}

// @spec NC-GYM-CARD-PROOF-830
#[test]
fn the_judge_asks_for_the_cuts_of_the_lines_and_not_for_those_of_the_plan() {
    let header = |step: usize| (0..=128).step_by(step).chain([1, 2048, 4095]).collect::<BTreeSet<u64>>().into_iter().collect::<Vec<_>>();
    assert_eq!(tears_due("header", 4096, Scale::Fast), header(8));
    assert_eq!(tears_due("header", 4096, Scale::Release), header(1));
    assert_eq!(tears_due("header", 4096, Scale::Long), header(1));
    assert_eq!(tears_due("write_at", 4097, Scale::Long), [1, 2048, 4096]);
    assert_eq!(tears_due("write_at", 2, Scale::Fast), [1]);
    // A cut that neither the plan nor the results hold.
    let (mut run, _) = ran(Fault::None, Scale::Fast);
    let lost = |case: &Case| matches!(case, Case::Chain { cut: Some(24), .. });
    run.planned.retain(|c| !lost(c));
    run.results.retain(|r| !lost(&r.case));
    let failures = judge(&run);
    // Creations in epochs 1 and 2, both kinds in place in the epochs 3, 6 and 9 and in that of `hostile-short`.
    assert_eq!(failures.iter().filter(|f| f.contains("after 24 bytes was never made")).count(), 10, "{failures:?}");
}

// @spec NC-GYM-CARD-PROOF-787
#[test]
fn a_pair_of_the_full_product_that_was_not_run_fails_the_suite_at_scale_long() {
    let (sound, _) = ran(Fault::None, Scale::Long);
    let is = |r: &CaseResult| matches!(r.case, Case::Chain { stream: "short", epoch: 3, from: 2, call: 9, cut: None, .. }) && r.kills[1].evidence.ordinal == 11;
    let mut run = sound.clone();
    run.results.retain(|r| !is(r));
    assert_eq!(run.results.len() + 1, sound.results.len());
    run.planned = run.results.iter().map(|r| r.case.clone()).collect();
    assert_eq!(judge(&run), ["short-from2: commit call 9 was never paired with restore call 11"]);
}

// @spec NC-GYM-CARD-PROOF-462
#[test]
fn a_life_that_died_after_its_restore_and_left_no_life_line_fails_its_case() {
    let (run, failures) = ran(Fault::NoLifeLine, Scale::Fast);
    assert!(failed_checks(&run).contains(RESUMED_AT), "{failures:?}");
}

// @spec NC-GYM-CARD-PROOF-160
#[test]
fn a_stream_without_a_statement_cannot_be_attacked_as_the_scale_asks_and_fails_the_suite() {
    struct Bare(Model);
    impl Target for Bare {
        fn run_all<J: Send, R: Send>(&self, jobs: Vec<J>, run: impl Fn(J) -> R + Sync) -> Vec<R> {
            self.0.run_all(jobs, run)
        }
        fn facts(&self, stream: &'static str) -> Result<Facts, ProofError> {
            Ok(Facts { first_statement: None, ..self.0.facts(stream)? })
        }
        fn prepare(&self, stream: &'static str, from: u64) -> Result<(), ProofError> {
            self.0.prepare(stream, from)
        }
        fn copy(&self, stream: &'static str, from: u64, case: &str) -> Result<PathBuf, ProofError> {
            self.0.copy(stream, from, case)
        }
        fn kill(&self, stream: &'static str, dir: &Path, life: u64, plan: &Plan, before: u64) -> Result<(Check, Seen), ProofError> {
            self.0.kill(stream, dir, life, plan, before)
        }
        fn finish(&self, stream: &'static str, dir: &Path, life: u64, plan: &Plan) -> Result<(Check, Seen), ProofError> {
            self.0.finish(stream, dir, life, plan)
        }
        fn images(&self, dir: &Path) -> Result<Images, ProofError> {
            self.0.images(dir)
        }
        fn check_disk(&self, stream: &'static str, dir: &Path, survivor: u64) -> Result<Vec<Check>, ProofError> {
            self.0.check_disk(stream, dir, survivor)
        }
        fn check_next_life(&self, stream: &'static str, survivor: u64, seen: &Seen) -> Vec<Check> {
            self.0.check_next_life(stream, survivor, seen)
        }
        fn compare(&self, stream: &'static str, dir: &Path) -> Result<Vec<Check>, ProofError> {
            self.0.compare(stream, dir)
        }
        fn discard(&self, dir: &Path) {
            self.0.discard(dir)
        }
    }
    let failed = drive(&Bare(Model::new(Fault::None)), Scale::Fast, None).unwrap_err();
    assert!(failed.exit == 1 && failed.message.contains("statement"), "{failed:?}");
}

// @spec NC-GYM-CARD-PROOF-154
#[test]
fn a_write_is_torn_at_1_byte_at_half_its_length_rounded_down_and_one_byte_short() {
    for scale in SCALES {
        assert_eq!(cuts("write_at", 12288, scale), [1, 6144, 12287]);
        assert_eq!(cuts("write_at", 4097, scale), [1, 2048, 4096]);
        // Cuts that coincide are made once.
        assert_eq!(cuts("write_at", 2, scale), [1]);
    }
}

// @spec NC-GYM-CARD-PROOF-155, NC-GYM-CARD-PROOF-156, NC-GYM-CARD-PROOF-154
#[test]
fn a_header_write_is_torn_at_every_eighth_or_every_length_up_to_128_and_like_any_other_write() {
    let want = |series: Vec<u64>| series.into_iter().chain([1, 2048, 4095]).collect::<BTreeSet<_>>().into_iter().collect::<Vec<_>>();
    assert_eq!(cuts("header", 4096, Scale::Fast), want((0..=16).map(|n| 8 * n).collect()));
    assert_eq!(cuts("header", 4096, Scale::Fast).len(), 20);
    for scale in [Scale::Release, Scale::Long] {
        assert_eq!(cuts("header", 4096, scale), want((0..=128).collect()));
        assert_eq!(cuts("header", 4096, scale).len(), 131);
    }
}

#[test]
fn an_id_names_its_case_and_is_read_back_only_when_it_says_everything() {
    let chain = |cut, restore| Case::Chain { stream: "short", epoch: 14, from: 3, call: 9, cut, restore };
    for (case, id) in [
        (chain(Some(57), Some(4)), "short-epoch14-from3-call9-cut57-restore4"),
        (chain(Some(0), Some(0)), "short-epoch14-from3-call9-cut0-restore0"),
        (chain(None, Some(16)), "short-epoch14-from3-call9-whole-restore16"),
        (Case::Restore { stream: "hostile", from: 0 }, "hostile-from0-restore"),
        (Case::Restore { stream: "hostile-short", from: 3 }, "hostile-short-from3-restore"),
    ] {
        assert_eq!(case.id(), id);
        assert_eq!(Case::parse(id), Some(case));
    }
    assert_eq!(chain(None, None).id(), "short-epoch14-from3-call9-whole");
    for text in ["", "short", "short-epoch14-from3-call9-whole", "dense-from0-restore", "short-epoch-from3-call9-whole-restore1", "short-from0-restore-"] {
        assert_eq!(Case::parse(text), None, "{text:?}");
    }
}

// ---------------------------------------------------------------- what is run

// @spec NC-GYM-CARD-PROOF-153
#[test]
fn every_call_of_the_attacked_commit_is_killed_once_and_the_count_ends_with_the_kill_past_its_end() {
    let (run, failures) = ran(Fault::None, Scale::Fast);
    assert_eq!(failures, Vec::<String>::new());
    let chains = chains(&run);
    for a in attacks(Scale::Fast, "short", 9, Some(6)) {
        let whole: Vec<_> = chains.iter().filter(|c| (c.0, c.1) == ("short", a) && c.3.is_none()).collect();
        let mut inside: Vec<(u64, &str)> = Vec::new();
        for (_, _, call, _, _, result) in &whole {
            let seen = &result.kills[0].evidence;
            match seen.phase {
                Phase::Commit => inside.push((seen.ordinal, &seen.call)),
                Phase::After => assert_eq!(*call, calls_of(a).len() as u64, "{a:?}: counting went on past the end"),
                _ => panic!("{seen:?}"),
            }
        }
        inside.sort();
        let want: Vec<(u64, &str)> = calls_of(a).iter().enumerate().map(|(n, c)| (n as u64, c.0)).collect();
        assert_eq!(inside, want, "{a:?}");
        assert_eq!(whole.len(), want.len() + 1, "{a:?}: one kill past the end");
    }
}

// @spec NC-GYM-CARD-PROOF-154, NC-GYM-CARD-PROOF-155, NC-GYM-CARD-PROOF-156
#[test]
fn every_write_the_evidence_shows_is_torn_at_every_cut_and_nothing_else_is_torn() {
    for scale in SCALES {
        let (run, failures) = ran(Fault::None, scale);
        assert_eq!(failures, Vec::<String>::new());
        let chains = chains(&run);
        let named = |stream| if stream == "hostile-short" { 3 } else { 6 };
        let everywhere = |stream: &'static str| attacks(scale, stream, ids(stream).len() as u64, Some(named(stream))).into_iter().map(move |a| (stream, a));
        for (stream, a) in streams(scale).iter().copied().flat_map(everywhere) {
            let mine = || chains.iter().filter(move |c| (c.0, c.1) == (stream, a));
            let whole: BTreeSet<u64> = mine().filter(|c| c.3.is_none()).map(|c| c.2).collect();
            assert_eq!(whole, (0..=calls_of(a).len() as u64).collect(), "{scale:?} {stream} {a:?}");
            let mut torn: Vec<(u64, u64)> = mine().filter_map(|c| Some((c.2, c.3?))).collect();
            torn.sort();
            let mut want = Vec::new();
            for (n, &(call, length)) in calls_of(a).iter().enumerate().filter(|(_, c)| c.1 > 0) {
                let mut at = BTreeSet::from([1, length / 2, length - 1]);
                if call == "header" {
                    at.extend(header_cuts(scale));
                }
                want.extend(at.into_iter().map(|c| (n as u64, c)));
            }
            assert_eq!(torn, want, "{scale:?} {stream} {a:?}");
        }
        // The bytes in the evidence are those of the plan.
        for (_, _, _, cut, _, r) in chains.iter().filter(|c| c.3.is_some()) {
            assert_eq!(r.kills[0].evidence.write.map(|w| w.2), *cut);
        }
    }
}

// @spec NC-GYM-CARD-PROOF-158, NC-GYM-CARD-PROOF-464
#[test]
fn each_chain_is_a_copy_a_kill_in_the_commit_a_kill_in_the_restore_and_a_life_that_finishes() {
    let model = Model::new(Fault::None);
    let run = drive(&model, Scale::Fast, None).unwrap();
    let mut by_dir: BTreeMap<String, Vec<Event>> = BTreeMap::new();
    for event in model.events() {
        let dir = match &event {
            Event::Prepared(..) => continue,
            Event::Copied(_, _, d) | Event::Life(d, ..) | Event::Compared(d) | Event::Discarded(d) => d.clone(),
        };
        by_dir.entry(dir).or_default().push(event);
    }
    let plain = |kill| Plan { kill, topology: PlanTopology::default(), tail: Tail::default() };
    let mut expected = 0;
    for r in &run.results {
        let Case::Chain { stream, epoch, from, call, cut, restore } = r.case else { continue };
        expected += 1;
        // The directory was made for this case, from the epoch the case names.
        let is_mine = |events: &&Vec<Event>| {
            let commit = Kill { class: KillClass::Commit, epoch_id: epoch, index: KillIndex::At(call), cut: cut.map_or(Cut::Whole, Cut::Bytes) };
            matches!(&events[..2], [Event::Copied(s, f, _), Event::Life(_, 1, p)] if *s == stream && *f == from && *p == plain(Some(commit)))
        };
        let mine: Vec<_> = by_dir.values().filter(|e| e.len() > 1).filter(is_mine).collect();
        assert_eq!(mine.len(), 1, "{}", r.case.id());
        let survivor = r.kills[0].survivor.unwrap();
        let restored = if survivor == 0 { 0 } else { ids(stream)[survivor as usize - 1] };
        let second = Kill { class: KillClass::Restore, epoch_id: restored, index: KillIndex::At(restore.unwrap()), cut: Cut::Whole };
        let dir = match &mine[0][0] {
            Event::Copied(_, _, d) => d.clone(),
            other => panic!("{other:?}"),
        };
        let want = [
            Event::Life(dir.clone(), 2, plain(Some(second))),
            Event::Life(dir.clone(), 3, plain(None)),
            Event::Compared(dir.clone()),
            Event::Discarded(dir),
        ];
        assert_eq!(mine[0][2..], want);
        assert_eq!(r.kills[1].evidence.phase, Phase::Restore, "{}: not after it", r.case.id());
    }
    assert_eq!(expected, CASES - 3);
}

// @spec NC-GYM-CARD-PROOF-159
#[test]
fn the_kills_during_restore_cover_every_call_of_a_restore_that_finds_two_images_at_every_scale() {
    for scale in SCALES {
        let (run, failures) = ran(Fault::None, scale);
        assert_eq!(failures, Vec::<String>::new(), "{scale:?}");
        assert_eq!(run.restore_calls, Some(17), "learned from the evidence");
        let hit: BTreeSet<u64> = run
            .results
            .iter()
            .filter(|r| r.kills.len() == 2 && r.kills[1].images.is_some_and(|i| i.files == 2))
            .map(|r| r.kills[1].evidence.ordinal)
            .collect();
        assert_eq!(hit, (0..17).collect(), "{scale:?}");
    }
}

// @spec NC-GYM-CARD-PROOF-159
#[test]
fn a_restore_call_that_was_never_hit_fails_the_suite_and_so_does_a_restore_of_unknown_length() {
    let (sound, _) = ran(Fault::None, Scale::Fast);
    // Only restores of two images count, so a hit at 5 with one image does not stand in for the missing one.
    let mut run = sound.clone();
    for r in run.results.iter_mut().filter(|r| r.kills.len() == 2 && r.kills[1].images.is_some_and(|i| i.files == 2)) {
        if r.kills[1].evidence.ordinal == 5 {
            r.kills[1].evidence.ordinal = 6;
        }
    }
    let failures = judge(&run);
    assert!(failures.iter().any(|f| f.contains("restore call 5")), "{failures:?}");
    let reported = report(&run).failures;
    assert!(failures.iter().all(|f| reported.contains(f)), "{reported:?}");
    let unknown = Run { restore_calls: None, ..sound.clone() };
    assert!(!judge(&unknown).is_empty() && !report(&unknown).failures.is_empty());
    assert!(!judge(&Run { restore_calls: Some(18), ..sound }).is_empty());
}

// @spec NC-GYM-CARD-PROOF-159
#[test]
fn the_length_of_a_restore_is_what_the_evidence_says_and_not_what_the_design_says() {
    let (run, failures) = ran(Fault::LongerRestore, Scale::Fast);
    assert_eq!((run.restore_calls, failures), (Some(18), vec![]));
    assert!(run.results.iter().any(|r| r.kills.len() == 2 && r.kills[1].evidence.ordinal == 17));
}

// @spec NC-GYM-CARD-PROOF-159
#[test]
fn restore_calls_covered_with_two_valid_images_are_printed_apart_from_those_with_a_damaged_one() {
    let (run, _) = ran(Fault::None, Scale::Fast);
    let hit = |valid| -> BTreeSet<u64> {
        let second = run.results.iter().filter(|r| r.kills.len() == 2).map(|r| &r.kills[1]);
        second.filter(|k| k.images == Some(Images { files: 2, valid })).map(|k| k.evidence.ordinal).collect()
    };
    let (sound, damaged) = (hit(2).len(), hit(1).len());
    assert!(sound > 0 && damaged > 0);
    let notes = report(&run).notes;
    for text in [format!("{sound} of 17 with two valid images"), format!("{damaged} of 17 with one of them damaged")] {
        assert!(notes.iter().any(|n| n.contains(&text)), "{text}: {notes:?}");
    }
}

// @spec NC-GYM-CARD-PROOF-153, NC-GYM-CARD-PROOF-154
#[test]
fn a_commit_call_never_killed_or_a_tear_never_made_fails_the_suite_although_nobody_planned_it() {
    let (sound, _) = ran(Fault::None, Scale::Fast);
    let is = |case: &Case, at: u64, torn: Option<u64>| matches!(case, Case::Chain { stream: "short", epoch: 3, from: 1, call, cut, .. } if *call == at && *cut == torn);
    // Call 9 whole, the kill past the end, and one byte of the header.
    for (call, cut) in [(9, None), (12, None), (10, Some(1))] {
        let mut run = sound.clone();
        run.planned.retain(|c| !is(c, call, cut));
        run.results.retain(|r| !is(&r.case, call, cut));
        assert_eq!((run.planned.len(), run.results.len()), (CASES - 1, CASES - 1));
        let failures = judge(&run);
        assert!(!failures.is_empty(), "{call} {cut:?}");
        assert!(failures.iter().all(|f| report(&run).failures.contains(f)));
    }
}

// @spec NC-GYM-CARD-PROOF-158
#[test]
fn a_second_kill_that_falls_behind_the_end_of_the_restore_was_not_during_it_and_fails_the_suite() {
    let behind = |r: &&CaseResult| r.kills.len() == 2 && r.kills[1].evidence.phase == Phase::After;
    let (run, failures) = ran(Fault::ShorterRestore, Scale::Fast);
    assert!(run.results.iter().filter(behind).count() > 0);
    for r in run.results.iter().filter(behind) {
        assert!(failures.iter().any(|f| f.contains(&r.case.id())), "{}", r.case.id());
    }
    // One alone, in a run that is sound in every other way.
    let (mut run, _) = ran(Fault::None, Scale::Fast);
    let one = run.results.iter_mut().find(|r| r.case.id().starts_with("short-epoch3-from2-call5-whole")).unwrap();
    one.kills[1].evidence.phase = Phase::After;
    let id = one.case.id();
    let failures = judge(&run);
    assert!(failures.iter().any(|f| f.contains(&id)), "{failures:?}");
    assert!(failures.iter().all(|f| report(&run).failures.contains(f)));
}

// @spec NC-GYM-CARD-PROOF-163
#[test]
fn at_scale_long_every_pair_of_a_commit_call_and_a_restore_call_is_run_for_one_epoch_in_place() {
    let pairs = |scale| {
        let (run, failures) = ran(Fault::None, scale);
        assert_eq!(failures, Vec::<String>::new());
        let mut full = BTreeSet::new();
        for a in attacks(scale, "short", 9, Some(6)).into_iter().filter(|a| a.epoch > 2) {
            let hit: BTreeSet<(u64, u64)> =
                chains(&run).iter().filter(|c| c.0 == "short" && c.1 == a && c.3.is_none()).map(|c| (c.2, c.5.kills[1].evidence.ordinal)).collect();
            let all: BTreeSet<(u64, u64)> = (0..calls_of(a).len() as u64).flat_map(|c| (0..17).map(move |r| (c, r))).collect();
            if all.is_subset(&hit) {
                full.insert(a);
            }
        }
        full
    };
    // Both ways to commit an epoch in place, of one epoch.
    let full = pairs(Scale::Long);
    assert_eq!(full.iter().map(|a| a.epoch - a.from).collect::<Vec<_>>(), [2, 1], "{full:?}");
    assert_eq!(full.iter().map(|a| a.epoch).collect::<BTreeSet<_>>().len(), 1);
    assert!(pairs(Scale::Release).is_empty());
}

// @spec NC-GYM-CARD-PROOF-161, NC-GYM-CARD-PROOF-162
#[test]
fn a_larger_scale_runs_every_case_of_the_smaller_ones_under_the_same_id_and_none_twice() {
    let ids = |scale| {
        let run = ran(Fault::None, scale).0;
        let ids: BTreeSet<String> = run.results.iter().map(|r| r.case.id()).collect();
        assert_eq!(ids.len(), run.results.len(), "{scale:?}");
        ids
    };
    let (fast, release, long) = (ids(Scale::Fast), ids(Scale::Release), ids(Scale::Long));
    assert!(fast.is_subset(&release) && release.is_subset(&long));
    for stream in ["golden", "hostile"] {
        for epoch in OTHER {
            assert!(long.iter().any(|id| id.starts_with(&format!("{stream}-epoch{epoch}-"))), "{stream} {epoch}");
        }
    }
}

// ---------------------------------------------------------------- what is counted

/// Cases at scale fast over the model: 3 that measure a restore, 2 creations of 12 + 6 + 20, 3 epochs attacked as a
/// rewrite (14 + 9 + 20) and from the cache, two of them with 13 + 12 + 20 and the sixth with 22 + 39 + 20;
/// and one epoch of `hostile-short` in both ways.
const CASES: usize = 3 + 2 * 38 + 4 * 43 + 3 * 45 + 81;
const KILLS: u64 = 3 + 2 * (CASES as u64 - 3);

fn landed(run: &Run) -> u64 {
    run.results.iter().flat_map(|r| &r.kills).filter(|k| k.survivor.is_some()).count() as u64
}

fn planned(run: &Run) -> u64 {
    run.planned.iter().map(Case::kills).sum()
}

// @spec NC-GYM-CARD-PROOF-463
#[test]
fn a_kill_that_did_not_land_leaves_fewer_landed_than_planned_and_fails_the_suite() {
    let (sound, failures) = ran(Fault::None, Scale::Fast);
    assert_eq!((sound.planned.len(), sound.results.len(), failures.len()), (CASES, CASES, 0));
    assert_eq!((planned(&sound), landed(&sound)), (KILLS, KILLS));
    for (class, nth) in [(KillClass::Commit, 0), (KillClass::Commit, 7), (KillClass::Commit, 200), (KillClass::Restore, 1), (KillClass::Restore, 300)] {
        let (run, failures) = ran(Fault::NotLanded(class, nth), Scale::Fast);
        assert!(landed(&run) < planned(&run), "{class:?} {nth}");
        assert!(failures.iter().any(|f| f.contains("did not land")), "{class:?} {nth}: {failures:?}");
    }
}

// @spec NC-GYM-CARD-PROOF-463
#[test]
fn a_planned_case_without_a_result_fails_the_suite_although_every_result_is_good() {
    let (sound, _) = ran(Fault::None, Scale::Fast);
    for gone in [0, 100, CASES - 1] {
        let mut run = sound.clone();
        let case = run.results.remove(gone).case;
        let failures = judge(&run);
        assert!(!failures.is_empty(), "without {}", case.id());
    }
    // A result twice does not make up for one that is missing.
    let mut run = sound.clone();
    run.results[100] = run.results[101].clone();
    assert!(!judge(&run).is_empty());
    // Nor does one that nobody planned.
    let mut run = sound.clone();
    run.planned.remove(100);
    assert!(!judge(&run).is_empty(), "more landed than planned");
    let nothing = Run { planned: vec![], results: vec![], ..sound };
    assert!(!judge(&nothing).is_empty(), "a suite that ran nothing has not passed");
}

// @spec NC-GYM-CARD-PROOF-463
#[test]
fn a_case_that_ends_in_an_error_keeps_its_place_fails_the_suite_by_name_and_leaves_its_directory() {
    for method in ["copy", "kill", "finish", "images", "check_disk", "compare"] {
        for nth in [0, 150] {
            let model = Model::new(Fault::Errs(method, nth));
            let run = drive(&model, Scale::Fast, None).unwrap();
            let bad: Vec<_> = run.results.iter().filter(|r| r.error.is_some()).collect();
            assert!(!bad.is_empty() && bad[0].error.as_ref().unwrap().contains("planted error"), "{method} {nth}");
            if nth == 150 {
                assert_eq!(bad.len(), 1);
                // An error in counting the calls of a commit ends the count; anywhere else the plan stays whole.
                assert!(run.planned.len() == CASES || method == "copy" || method == "kill", "{method}: {}", run.planned.len());
            }
            assert_eq!(run.planned.len(), run.results.len());
            let failures = judge(&run);
            for r in bad {
                assert!(failures.iter().any(|f| f.contains(&r.case.id()) && f.contains(r.error.as_ref().unwrap())), "{failures:?}");
            }
            assert!(failures.iter().all(|f| report(&run).failures.contains(f)));
        }
    }
    // Without a prepared directory there is no suite.
    assert_eq!(drive(&Model::new(Fault::Errs("prepare", 2)), Scale::Fast, None).unwrap_err().exit, 74);
}

// @spec NC-GYM-CARD-PROOF-821
#[test]
fn a_case_that_panics_fails_the_suite_by_name_with_the_message_and_every_other_case_is_run() {
    for method in ["kill", "finish", "compare"] {
        let run = drive(&Model::new(Fault::Panics(method, 150)), Scale::Fast, None).unwrap();
        let bad: Vec<_> = run.results.iter().filter(|r| r.error.is_some()).collect();
        let [bad] = bad.as_slice() else { panic!("{method}: {} cases ended with an error", bad.len()) };
        let message = format!("panicked: planted panic of {method}");
        assert!(bad.error.as_ref().unwrap().contains(&message), "{method}: {:?}", bad.error);
        assert_eq!(run.planned.len(), run.results.len());
        assert!(judge(&run).iter().any(|f| f.contains(&bad.case.id()) && f.contains(&message)), "{method}");
    }
}

/// In how many cases each check has to be made.
fn cases_owed(run: &Run) -> BTreeMap<&'static str, u64> {
    let mut cases = BTreeMap::new();
    for r in &run.results {
        for name in owed(&Run { results: vec![r.clone()], ..run.clone() }).into_iter().filter(|&(_, n)| n > 0).map(|(name, _)| name) {
            *cases.entry(name).or_insert(0) += 1;
        }
    }
    cases
}

/// How often each check has to be made: by the survivors of the kills, worked out from the model's tables.
fn owed(run: &Run) -> BTreeMap<&'static str, u64> {
    let mut owed = BTreeMap::new();
    let mut add = |name, n: u64| *owed.entry(name).or_insert(0) += n;
    for r in &run.results {
        for kill in &r.kills {
            add(LANDED, 1);
            add(SURVIVOR, 1);
            match kill.survivor.unwrap() {
                0 => add(NO_IMAGE, 1),
                _ => {
                    add(SURVIVOR_INGRESS, 1);
                    add(SURVIVOR_HEADER, 1);
                }
            }
        }
        for name in [FINISHED, RESUMED_AT, DIGEST, EPOCHS] {
            add(name, 1);
        }
        add(FIRST_EPOCH, u64::from(r.kills.last().unwrap().survivor.unwrap() < ids(r.case.stream()).len() as u64));
    }
    owed
}

fn made(run: &Run) -> BTreeMap<&'static str, u64> {
    let mut made = BTreeMap::new();
    for check in run.results.iter().flat_map(|r| &r.checks) {
        *made.entry(check.assertion).or_insert(0) += 1;
    }
    made
}

const ALL: [&str; 10] = [LANDED, SURVIVOR, SURVIVOR_INGRESS, SURVIVOR_HEADER, NO_IMAGE, RESUMED_AT, FIRST_EPOCH, FINISHED, DIGEST, EPOCHS];

// @spec NC-GYM-CARD-PROOF-462
#[test]
fn after_each_kill_every_check_whose_condition_holds_is_really_made() {
    let (run, _) = ran(Fault::None, Scale::Fast);
    let made = made(&run);
    assert_eq!(made, owed(&run));
    assert_eq!(made.keys().copied().collect::<BTreeSet<_>>(), BTreeSet::from(ALL));
    assert_eq!((made[LANDED], made[SURVIVOR], made[FINISHED]), (KILLS, KILLS, CASES as u64));
}

// @spec NC-GYM-CARD-PROOF-462, NC-GYM-CARD-PROOF-164
#[test]
fn a_check_that_fails_once_fails_the_suite_and_the_failure_names_the_case() {
    for name in ALL.into_iter().filter(|n| *n != LANDED) {
        let (run, failures) = ran(Fault::Fails(name), Scale::Fast);
        let bad: Vec<_> = run.results.iter().filter(|r| r.checks.iter().any(|c| c.failure.is_some())).collect();
        assert!(!bad.is_empty(), "{name}");
        for r in bad {
            assert!(failures.iter().any(|f| f.contains(&r.case.id()) && f.contains(name)), "{name}: {failures:?}");
        }
    }
}

// @spec NC-GYM-CARD-PROOF-462, NC-GYM-CARD-PROOF-164
#[test]
fn a_check_that_is_left_out_once_fails_the_suite_although_no_check_failed() {
    for name in ALL.into_iter().filter(|n| ![LANDED, FINISHED].contains(n)) {
        let (run, failures) = ran(Fault::Skips(name), Scale::Fast);
        assert!(run.results.iter().flat_map(|r| &r.checks).all(|c| c.failure.is_none()), "{name}");
        assert!(failures.iter().any(|f| f.contains(name)), "{name}: {failures:?}");
    }
    // The two that come with a life: taken out of the results by hand.
    for name in [LANDED, FINISHED] {
        let (mut run, _) = ran(Fault::None, Scale::Fast);
        let checks = &mut run.results[50].checks;
        let at = checks.iter().position(|c| c.assertion == name).unwrap();
        checks.remove(at);
        assert!(!judge(&run).is_empty(), "{name}");
    }
}

// @spec NC-GYM-CARD-PROOF-158, NC-GYM-CARD-PROOF-462
#[test]
fn after_a_failed_check_no_further_life_is_started_in_that_directory_and_it_is_kept() {
    for name in ALL.into_iter().filter(|n| ![LANDED, FINISHED].contains(n)) {
        let model = Model::new(Fault::Fails(name));
        drive(&model, Scale::Fast, None).unwrap();
        let events = model.events();
        let count = |f: fn(&Event) -> bool| events.iter().filter(|e| f(e)).count();
        assert_eq!(count(|e| matches!(e, Event::Copied(..))), count(|e| matches!(e, Event::Discarded(_))) + 1, "{name}");
    }
    let model = Model::new(Fault::Fails(SURVIVOR));
    let run = drive(&model, Scale::Fast, None).unwrap();
    let bad: Vec<_> = run.results.iter().filter(|r| r.checks.iter().any(|c| c.failure.is_some())).collect();
    assert_eq!(bad.len(), 1);
    let events = model.events();
    let kept: Vec<&String> = events
        .iter()
        .filter_map(|e| match e {
            Event::Copied(_, _, d) if !events.contains(&Event::Discarded(d.clone())) => Some(d),
            _ => None,
        })
        .collect();
    assert_eq!(kept.len(), 1);
    let lives = events.iter().filter(|e| matches!(e, Event::Life(d, ..) if d == kept[0])).count();
    assert_eq!(lives, 1, "the check of the first kill failed");
}

// @spec NC-GYM-CARD-PROOF-462
#[test]
fn a_recovery_from_record_0_and_a_header_that_never_reached_the_disk_are_caught() {
    let (run, failures) = ran(Fault::Replays, Scale::Fast);
    assert!(!failures.is_empty());
    assert!(failed_checks(&run).contains(RESUMED_AT));
    let (run, failures) = ran(Fault::LosesHeader, Scale::Fast);
    assert!(!failures.is_empty());
    assert!(failed_checks(&run).contains(SURVIVOR));
}

// @spec NC-GYM-CARD-PROOF-462, NC-GYM-CARD-PROOF-551, NC-GYM-CARD-PROOF-552
#[test]
fn evidence_of_a_call_the_commit_cannot_make_is_a_failed_check_and_the_kill_is_counted_neither_as_landed_nor_as_not_landed() {
    let (run, failures) = ran(Fault::NamesRename, Scale::Fast);
    let odd: Vec<_> = run.results.iter().filter(|r| r.kills.first().is_some_and(|k| k.survivor.is_none())).collect();
    // One commit from the cache for each of the epochs 3, 6 and 9 of `short` and the one of `hostile-short`.
    assert_eq!(odd.len(), 4);
    for r in odd {
        assert_eq!(r.kills.len(), 1, "no life after it");
        assert!(r.checks.iter().all(|c| c.assertion != LANDED));
        assert!(r.checks.iter().any(|c| c.assertion == SURVIVOR && c.failure.is_some()));
        assert!(failures.iter().any(|f| f.contains(&r.case.id())));
    }
    assert!(!failures.iter().any(|f| f.contains("did not land")), "{failures:?}");
    // The kills never tried after them are planned and did not land; they themselves are in neither number.
    let faults = report(&run).faults;
    assert_eq!(faults["commit"].planned, faults["commit"].landed);
    assert_eq!(faults["restore"].planned, faults["restore"].landed + 4);
    assert!(report(&run).notes.iter().any(|n| n.contains("4 kills") && n.contains("neither")));
}

// ---------------------------------------------------------------- one case, and the report

#[test]
fn one_case_is_run_alone_and_nothing_is_asked_of_the_others() {
    for id in ["short-epoch14-from2-call10-cut64-restore16", "short-epoch1-from0-call5-whole-restore9", "short-from1-restore"] {
        let model = Model::new(Fault::None);
        let run = drive(&model, Scale::Fast, Some(id)).unwrap();
        assert_eq!(run.results.iter().map(|r| r.case.id()).collect::<Vec<_>>(), [id]);
        assert!(run.single_case);
        assert_eq!(judge(&run), Vec::<String>::new());
        assert_eq!(model.events().iter().filter(|e| matches!(e, Event::Copied(..))).count(), 1);
    }
    // Its own failure still counts.
    let run = drive(&Model::new(Fault::Fails(DIGEST)), Scale::Fast, Some("short-from1-restore")).unwrap();
    assert!(!judge(&run).is_empty());
    let run = drive(&Model::new(Fault::Skips(DIGEST)), Scale::Fast, Some("short-from1-restore")).unwrap();
    assert!(!judge(&run).is_empty(), "a check left out");
    let run = drive(&Model::new(Fault::NotLanded(KillClass::Commit, 0)), Scale::Fast, Some("short-epoch1-from0-call5-whole-restore9")).unwrap();
    assert!(!judge(&run).is_empty(), "a kill that did not land");
    // An unknown id, an epoch the stream does not have, and a start that is not before the epoch.
    for id in ["no-such-case", "short-epoch4-from3-call1-whole-restore0", "short-epoch14-from15-call1-whole-restore0"] {
        assert_eq!(drive(&Model::new(Fault::None), Scale::Fast, Some(id)).unwrap_err().exit, 64, "{id}");
    }
}

// @spec NC-GYM-CARD-PROOF-463, NC-GYM-CARD-PROOF-462, NC-GYM-CARD-PROOF-140, NC-GYM-CARD-PROOF-458
#[test]
fn the_report_counts_planned_and_landed_kills_and_the_cases_in_which_each_check_was_made() {
    let (run, _) = ran(Fault::None, Scale::Fast);
    let good = report(&run);
    assert_eq!((good.suite, good.scale), (Suite::Barriers, Scale::Fast));
    assert_eq!(good.failures, Vec::<String>::new());
    assert_eq!((good.cases_passed, good.cases_failed), (CASES as u64, 0));
    assert_eq!(good.faults.values().map(|f| f.planned).sum::<u64>(), KILLS);
    assert_eq!(good.faults.values().map(|f| f.landed).sum::<u64>(), KILLS);
    assert_eq!(good.faults["restore"], FaultCount { planned: CASES as u64, landed: CASES as u64 });
    for (name, count) in cases_owed(&run) {
        let c = good.assertions[name];
        assert_eq!((c.evaluated, c.failed, c.floor), (count, 0, count), "{name}");
    }
    for name in [LANDED, SURVIVOR, FINISHED, DIGEST, EPOCHS] {
        assert_eq!(good.assertions[name].floor, CASES as u64, "{name}");
    }
    let resumed = run.results.iter().flat_map(|r| &r.resumed);
    assert_eq!(good.lives_resumed, resumed.clone().filter(|&&at| at > 0).count() as u64);
    assert_eq!(good.lives_fresh, resumed.filter(|&&at| at == 0).count() as u64);
    assert!(good.lives_fresh > 0 && good.lives_resumed > 0);
}

// @spec NC-GYM-CARD-PROOF-463, NC-GYM-CARD-PROOF-462
#[test]
fn the_report_of_a_run_with_any_failure_shows_it_in_its_counts_and_prints_the_command_of_the_case() {
    let r = report(&ran(Fault::NotLanded(KillClass::Restore, 300), Scale::Fast).0);
    assert_eq!(r.faults["restore"].planned, r.faults["restore"].landed + 1);
    assert!(r.cases_failed == 1 && !r.failures.is_empty());
    for name in ALL.into_iter().filter(|n| ![LANDED, FINISHED].contains(n)) {
        let skipped = report(&ran(Fault::Skips(name), Scale::Fast).0);
        let count = skipped.assertions[name];
        // A case that makes a check after each of two kills is still one in which it was made.
        assert!(count.failed == 0 && count.evaluated <= count.floor, "{name} left out");
        assert!(skipped.cases_failed == 1 && !skipped.failures.is_empty());
        let (run, _) = ran(Fault::Fails(name), Scale::Release);
        let failed = report(&run);
        assert!(failed.cases_failed >= 1 && failed.assertions[name].failed == 1, "{name}");
        let id = run.results.iter().find(|r| r.checks.iter().any(|c| c.failure.is_some())).unwrap().case.id();
        let command = format!("card-year attack barriers --scale release --case {id}");
        assert!(failed.failures.iter().any(|f| f.contains(&command)), "{:?}", failed.failures);
        assert!(Case::parse(&id).is_some());
    }
}

// @spec NC-GYM-CARD-PROOF-463, NC-GYM-CARD-PROOF-462, NC-GYM-CARD-PROOF-159
#[test]
fn a_sound_run_passes_as_a_report_and_one_with_any_failure_does_not() {
    let (sound, _) = ran(Fault::None, Scale::Fast);
    assert!(report(&sound).passed(), "{}", report(&sound).render());
    let faults = [Fault::NotLanded(KillClass::Restore, 300), Fault::ShorterRestore, Fault::NamesRename, Fault::Errs("compare", 9), Fault::NoLifeLine];
    let named = ALL.into_iter().filter(|n| ![LANDED, FINISHED].contains(n)).flat_map(|n| [Fault::Skips(n), Fault::Fails(n)]);
    for fault in faults.into_iter().chain(named) {
        assert!(!report(&ran(fault, Scale::Fast).0).passed(), "{fault:?}");
    }
    assert!(!report(&Run { restore_calls: None, ..sound.clone() }).passed());
    assert!(!report(&Run { planned: vec![], results: vec![], ..sound }).passed());
}

// @spec NC-GYM-CARD-PROOF-462
#[test]
fn every_check_with_a_condition_has_a_row_for_this_suite_in_the_table_of_floors() {
    for name in [SURVIVOR_INGRESS, SURVIVOR_HEADER, NO_IMAGE, RESUMED_AT, FIRST_EPOCH] {
        let row = super::super::scale::FLOORS.iter().find(|f| f.suite == Suite::Barriers && f.assertion == name);
        assert!(row.is_some_and(|f| f.floors.iter().all(|&n| n >= 1)), "{name}");
    }
}

// ---------------------------------------------------------------- directories

// @spec NC-GYM-CARD-PROOF-464
#[test]
fn a_directory_is_prepared_by_a_life_that_stops_at_the_epoch_and_kills_nothing() {
    let args = stopping_life(Path::new("d"), 14);
    let plan = Plan { kill: None, topology: PlanTopology::default(), tail: Tail::default() };
    // `raw` would leave out `start`, whose sound directory is the point.
    let want = LifeArgs {
        dir: "d".into(),
        life: None,
        plan,
        evidence: None,
        pause_at: None,
        stop_at_epoch: Some(14),
        check_invariants: false,
        keep_images: None,
        raw: false,
    };
    assert_eq!(args, want);
}

// @spec NC-GYM-CARD-PROOF-464
#[test]
fn a_copied_run_directory_has_every_file_and_a_life_in_it_changes_nothing_in_the_original() {
    use std::os::unix::fs::MetadataExt;
    // CARGO_TARGET_TMPDIR exists for integration tests only; this is the same place.
    let at = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../target/tmp/proof-barriers-copy");
    let _ = std::fs::remove_dir_all(&at);
    let (from, to) = (at.join("from"), at.join("to"));
    std::fs::create_dir_all(&from).unwrap();
    let files = ["ingress.bin", "ingress.manifest", "sp.a", "sp.b", "egress.bin", "dlq.bin", "epochs.tsv"];
    for f in files {
        std::fs::write(from.join(f), format!("content of {f}")).unwrap();
    }
    copy_run(&from, &to).unwrap();
    let inode = |d: &Path, f: &str| std::fs::metadata(d.join(f)).unwrap().ino();
    for f in files {
        assert_eq!(std::fs::read_to_string(to.join(f)).unwrap(), format!("content of {f}"));
        assert_eq!(inode(&from, f) == inode(&to, f), f == "ingress.bin", "{f}");
    }
    // The next copy of one place starts clean.
    std::fs::write(to.join("sp.b.tmp"), "left by a killed life").unwrap();
    std::fs::write(to.join("sp.a"), "torn").unwrap();
    copy_run(&from, &to).unwrap();
    assert!(!to.join("sp.b.tmp").exists());
    assert_eq!(std::fs::read_to_string(to.join("sp.a")).unwrap(), "content of sp.a");
    // A directory without a savepoint is copied as such.
    std::fs::remove_file(from.join("sp.a")).unwrap();
    std::fs::remove_file(from.join("sp.b")).unwrap();
    copy_run(&from, &to).unwrap();
    assert!(!to.join("sp.a").exists() && !to.join("sp.b").exists());
}
