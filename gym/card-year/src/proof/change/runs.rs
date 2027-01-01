// lane: proof-change
//! The runs of a comparison (`proof-design.md` §9.7, *The runs*): which lives each has, and how they are made, each a process
//! of its own.

use super::facts::{Barrier, Facts};
use super::record::{LifePhase, LifeText, Sha};
use crate::ops::chain::chain_len;
use crate::proof::args::EpochSelection;
use crate::proof::check::{at_version, check_image, io_error, stream_notes_of, CheckInput, StreamNotes};
use crate::proof::digest::sha256;
use crate::proof::epochs::version_that_committed;
use crate::proof::fixtures::read;
use crate::proof::image::{self, Image};
use crate::proof::life::{Evidence, LifeArgs, Phase};
use crate::proof::parent::Ended;
use crate::proof::plan::{Cut, Kill, KillClass, KillIndex, Plan, PlanTopology, Tail};
use crate::proof::predict::{self, PaymentModel};
use crate::proof::rundir::{self, process::run_life};
use crate::proof::{ProofError, Scale};
use crate::run::change::{AFTER, BEFORE};
use crate::run::{files, run_constants};
use crate::wire::record::{from_bytes, to_bytes};
use crate::wire::{response, ApprovalSlot, AuthSlot, RecordKind, RunConstants, SlotKind};
use crate::world::{Kind, Manifest};
use nanocrick::abi::dlq;
use nanocrick::WireRecord;
use sha2::{Digest, Sha256};
use std::collections::BTreeMap;
use std::fmt::{self, Display};
use std::io::Read;
use std::path::{Path, PathBuf};
use std::time::Duration;

/// Where a run of T2 is killed.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub enum KillPlace {
    /// In the first part while it reads the records before `E`.
    Reading,
    /// In the commit of `E`.
    Commit,
    /// In the restore of `E` by the second part.
    Restore,
    /// Right after the first commit with a count above 0.
    After,
}

/// A run of the table in §9.7.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub enum RunId {
    /// The throughout run.
    T0,
    /// Changed at this epoch.
    T1(u64),
    /// Changed at the last offered epoch, with a kill.
    T2(KillPlace),
    /// Back and forth.
    T3,
    /// One of N1 to N5.
    N(u32),
}

impl Display for RunId {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            RunId::T0 => f.write_str("T0"),
            RunId::T1(epoch) => write!(f, "T1-{epoch}"),
            RunId::T2(KillPlace::Reading) => f.write_str("T2-reading"),
            RunId::T2(KillPlace::Commit) => f.write_str("T2-commit"),
            RunId::T2(KillPlace::Restore) => f.write_str("T2-restore"),
            RunId::T2(KillPlace::After) => f.write_str("T2-after"),
            RunId::T3 => f.write_str("T3"),
            RunId::N(n) => write!(f, "N{n}"),
        }
    }
}

/// What is done to the image on disk before a life begins.
pub type Edit = fn(&RunConstants, &mut [u8]);

/// A life to start.
#[derive(Clone, Copy, Debug)]
pub struct PlannedLife {
    /// The version it applies.
    pub version: u32,
    /// The epoch at which it stops.
    pub stop: Option<u64>,
    /// Where it is killed.
    pub kill: Option<Kill>,
    /// What is done to its table before.
    pub edit: Option<Edit>,
}

/// A run to make.
#[derive(Clone, Debug)]
pub struct PlannedRun {
    /// Which one.
    pub id: RunId,
    /// Its lives.
    pub lives: Vec<PlannedLife>,
}

/// Sets every count of requests to 0 (N2).
pub fn without_counts(constants: &RunConstants, table: &mut [u8]) {
    for id in constants.slots(SlotKind::Auth) {
        let at = id as usize * 64;
        let slot: &mut [u8; 64] = (&mut table[at..at + 64]).try_into().expect("64 bytes");
        AuthSlot(slot).set_cycle_requests(0);
    }
}

/// Sets every byte to 0 but those of the run tag, which the start checks ask for (N3).
pub fn blank(_: &RunConstants, table: &mut [u8]) {
    table[8..].fill(0);
}

/// An orderly life.
pub fn whole(version: u32, stop: Option<u64>) -> PlannedLife {
    PlannedLife { version, stop, kill: None, edit: None }
}

fn killed(life: PlannedLife, class: KillClass, epoch_id: u64, index: KillIndex) -> PlannedLife {
    PlannedLife { kill: Some(Kill { class, epoch_id, index, cut: Cut::Whole }), ..life }
}

/// The first storage call of a commit: both sinks are synced and no byte of the image is written.
const FIRST_STORAGE_CALL: u64 = 2;
/// A call inside every restore that finds an image (§5.3).
const IN_A_RESTORE: u64 = 8;
/// What a stream is called that the rules' example Y1 gives.
pub const Y1: &str = "Y1";
/// The stream of the example Y16, which the page calls Z.
pub const Z: &str = "Z";
/// The well-formed stream.
pub const LIMITS: &str = "limits";

/// The barriers at which T3 changes, the first one to version 5.
fn back_and_forth(stream: &str, offered: &[u64]) -> Vec<u64> {
    if stream == Y1 {
        return vec![10, 20, 30, 35, 38];
    }
    [offered.get(2), offered.get(5), offered.last()].into_iter().flatten().copied().collect()
}

/// The epochs of T1: every offered one for a short stream and at `long`, else the first, the one in July and the last.
// @spec NC-GYM-CARD-PROOF-1300, NC-GYM-CARD-PROOF-1301, NC-GYM-CARD-PROOF-1302
fn changed_at(facts: &Facts, scale: Scale) -> Vec<u64> {
    if facts.days <= 92 || scale == Scale::Long {
        return facts.offered.clone();
    }
    let july = || facts.offered.iter().copied().filter(|&e| facts.in_july(e));
    let with_cases = july().find(|&e| [16, 19, 51].iter().all(|case| facts.stands(*case, e)));
    let mut epochs: Vec<u64> = [facts.offered.first().copied(), with_cases.or_else(|| july().next()), facts.offered.last().copied()].into_iter().flatten().collect();
    epochs.dedup();
    epochs
}

/// The runs of a stream at a scale, T0 first. A run whose barriers the stream does not have is left out, and the judge then
/// finds it missing.
// @spec NC-GYM-CARD-PROOF-1300, NC-GYM-CARD-PROOF-1301, NC-GYM-CARD-PROOF-1302
pub fn plan(stream: &str, facts: &Facts, scale: Scale) -> Vec<PlannedRun> {
    let run = |id, lives: Vec<PlannedLife>| PlannedRun { id, lives };
    let (old, new) = (|stop| whole(BEFORE, stop), |stop| whole(AFTER, stop));
    let mut runs = vec![run(RunId::T0, vec![new(None)])];
    runs.extend(changed_at(facts, scale).into_iter().map(|e| run(RunId::T1(e), vec![old(Some(e)), new(None)])));
    runs.push(run(RunId::N(1), vec![old(None)]));
    if let Some(&last) = facts.offered.last() {
        let part = old(Some(last));
        let before = facts.barriers.iter().take_while(|b| b.epoch != last).last().map_or(0, |b| b.next);
        let end = facts.barrier(last).map_or(0, |b| b.next - 1);
        // Before the CHECKPOINT of `E`, and never a position that the life begins at with nothing read.
        let middle = before + (end - before) / 2;
        runs.push(run(RunId::T2(KillPlace::Reading), vec![killed(part, KillClass::Source, last, KillIndex::At(middle)), part, new(None)]));
        runs.push(run(RunId::T2(KillPlace::Commit), vec![killed(part, KillClass::Commit, last, KillIndex::At(FIRST_STORAGE_CALL)), part, new(None)]));
        runs.push(run(RunId::T2(KillPlace::Restore), vec![part, killed(new(None), KillClass::Restore, 0, KillIndex::At(IN_A_RESTORE)), new(None)]));
        runs.push(run(RunId::N(3), vec![part, PlannedLife { edit: Some(blank), ..new(None) }]));
        if let Some(&counted) = facts.counted.first() {
            let cut = killed(new(None), KillClass::Commit, counted, KillIndex::After);
            runs.push(run(RunId::T2(KillPlace::After), vec![part, cut, new(None)]));
            let edit = Some(without_counts as Edit);
            runs.push(run(RunId::N(2), vec![part, PlannedLife { edit, ..cut }, PlannedLife { edit, ..new(None) }]));
            runs.push(run(RunId::N(5), vec![new(Some(counted)), old(None)]));
        }
        let stops = back_and_forth(stream, &facts.offered).into_iter().zip([BEFORE, AFTER].into_iter().cycle());
        runs.push(run(RunId::T3, stops.map(|(stop, version)| whole(version, Some(stop))).chain([new(None)]).collect()));
    }
    if let Some((_, after)) = facts.limit {
        runs.push(run(RunId::N(4), vec![old(Some(after)), new(None)]));
    }
    runs.sort_by_key(|run| run.id);
    runs
}

/// A stream of a comparison, in a directory of its own.
pub struct Stream {
    /// Its name.
    pub name: String,
    /// The directory.
    pub dir: PathBuf,
    /// Its manifest.
    pub manifest: Manifest,
    /// The constants of the manifest.
    pub constants: RunConstants,
    /// Its records.
    pub records: Vec<WireRecord>,
    /// The SHA-256 of `ingress.bin`.
    pub sha256: Sha,
    /// What the checker notes of it.
    pub notes: StreamNotes,
}

impl Stream {
    /// Reads the stream of a directory.
    pub fn read(name: &str, dir: &Path) -> Result<Stream, ProofError> {
        let manifest = Manifest::read(&dir.join(files::MANIFEST))?;
        let constants = run_constants(&manifest)?;
        let bytes = read(&dir.join(files::INGRESS))?;
        let records = bytes.as_chunks::<128>().0.iter().map(from_bytes).collect();
        let notes = stream_notes_of(dir, &constants)?;
        Ok(Stream { name: name.to_owned(), dir: dir.to_owned(), manifest, constants, records, sha256: sha256(&bytes), notes })
    }
}

/// The SHA-256 of everything a run leaves.
// @spec NC-GYM-CARD-RULES-SWITCH-012
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Outputs {
    /// The table at each barrier.
    pub tables: BTreeMap<u64, Sha>,
    /// The last table.
    pub last: Option<Sha>,
    /// Egress.
    pub egress: Sha,
    /// The dead letters.
    pub dlq: Sha,
    /// Records in egress and among the dead letters.
    pub records: (u64, u64),
}

/// The last table a run had committed when a life began, as the suite found it on disk.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Stood {
    /// Its epoch.
    pub epoch: u64,
    /// The position after its barrier.
    pub position: u64,
    /// Its SHA-256.
    pub table: Sha,
    /// The SHA-256 it has without its counts.
    pub without_counts: Sha,
    /// The SHA-256 it has with nothing but the run tag.
    pub blank: Sha,
}

/// The record of a life (`SWITCH-018`, `SWITCH-045`).
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Life {
    /// Whether the suite started it.
    pub started: bool,
    /// The SHA-256 of the file it was started from.
    pub executable: Sha,
    /// Its arguments.
    pub arguments: Vec<String>,
    /// The phase in which it was to be killed.
    pub killed_in: Option<LifePhase>,
    /// Whether its evidence names the planned place.
    pub landed: bool,
    /// The signal that ended it.
    pub signal: Option<i32>,
    /// The code it exited with.
    pub exit: Option<i32>,
    /// What it wrote down; `None` where that is missing or no life record.
    pub text: Option<LifeText>,
    /// The SHA-256 of that when the life had ended.
    pub record_sha256: Sha,
    /// The same when the comparison is judged, `None` where the file is gone.
    pub record_now: Option<Sha>,
    /// What it began with by the files.
    pub stood: Option<Stood>,
    /// What it printed as its errors.
    pub stderr: String,
}

/// A run that was made.
#[derive(Clone, Debug)]
pub struct Run {
    /// Which one.
    pub id: RunId,
    /// Whether its directory held the stream alone before its first life.
    pub fresh: bool,
    /// Its lives.
    pub lives: Vec<Life>,
    /// What it left.
    pub outputs: Outputs,
    /// The response of each request in the last table, by APPROVAL slot.
    pub responses: BTreeMap<u32, u8>,
    /// Whether the first `LIMIT_SET` that version 5 accepts is a dead letter of reason 11 at operator 0.
    pub limit_dead: bool,
    /// The violations of the invariants in its images; looked for in T1, T2 and T3.
    pub violations: Vec<String>,
}

/// A program and its hash. It is hashed again only when its file has changed.
pub struct Executable {
    path: PathBuf,
    sha256: Sha,
    seen: (u64, i64, i64, u64),
}

impl Executable {
    /// Hashes the file.
    // @spec NC-GYM-CARD-PROOF-1298, NC-GYM-CARD-RULES-SWITCH-047
    pub fn of(path: &Path) -> Result<Executable, ProofError> {
        Ok(Executable { path: path.to_owned(), seen: seen(path)?, sha256: hash_of(path)? })
    }
    /// The SHA-256 of the file as it is now.
    fn now(&self) -> Result<Sha, ProofError> {
        if seen(&self.path)? == self.seen {
            return Ok(self.sha256);
        }
        hash_of(&self.path)
    }
}

fn seen(path: &Path) -> Result<(u64, i64, i64, u64), ProofError> {
    use std::os::unix::fs::MetadataExt;
    let found = std::fs::metadata(path).map_err(|e| io_error(path, &e))?;
    Ok((found.len(), found.mtime(), found.mtime_nsec(), found.ino()))
}

fn hash_of(path: &Path) -> Result<Sha, ProofError> {
    let mut hash = Sha256::new();
    let mut file = std::fs::File::open(path).map_err(|e| io_error(path, &e))?;
    let mut buffer = vec![0; 1 << 20];
    loop {
        match file.read(&mut buffer).map_err(|e| io_error(path, &e))? {
            0 => break,
            n => hash.update(&buffer[..n]),
        }
    }
    Ok(hash.finalize().into())
}

/// What every run of a comparison is made with.
pub struct Maker {
    /// The program of the lives.
    pub executable: Executable,
    /// The directory of the runs.
    pub scratch: PathBuf,
    /// The quiet limit of a life.
    pub quiet: Duration,
}

impl Maker {
    /// The directory of a run.
    pub fn dir(&self, stream: &Stream, id: &str) -> PathBuf {
        self.scratch.join(format!("{}-{id}", stream.name))
    }
    /// Makes a run from nothing and reads what it left. The directory stays.
    // @spec NC-GYM-CARD-PROOF-1298, NC-GYM-CARD-PROOF-1299, NC-GYM-CARD-PROOF-1308
    pub fn make(&self, stream: &Stream, planned: &PlannedRun) -> Result<Run, ProofError> {
        self.make_as(stream, planned, &planned.id.to_string())
    }
    /// [`Maker::make`] in the directory of another name.
    pub fn make_as(&self, stream: &Stream, planned: &PlannedRun, name: &str) -> Result<Run, ProofError> {
        let dir = self.dir(stream, name);
        rundir::link_stream(&stream.dir, &dir)?;
        let fresh = std::fs::read_dir(&dir).map_err(|e| io_error(&dir, &e))?.count() == 2;
        let mut lives = Vec::new();
        for (n, life) in planned.lives.iter().enumerate() {
            lives.push(self.life(stream, &dir, n, life)?);
        }
        let id = planned.id;
        let outputs = outputs_of(&dir, stream)?;
        let last = image::newest(&dir)?.map(|(_, image)| image.slots).unwrap_or_default();
        let responses = responses_of(&last, &stream.constants);
        let compared = matches!(id, RunId::T1(_) | RunId::T2(_) | RunId::T3);
        let violations = if compared { violations_of(&dir, stream)? } else { vec![] };
        Ok(Run { id, fresh, lives, outputs, responses, limit_dead: limit_dead(&dir, stream)?, violations })
    }

    fn life(&self, stream: &Stream, dir: &Path, n: usize, planned: &PlannedLife) -> Result<Life, ProofError> {
        let found = image::newest(dir)?;
        let stood = found.as_ref().map(|(_, image)| stood(image, &stream.constants));
        if let (Some(edit), Some((path, mut image))) = (planned.edit, found) {
            edit(&stream.constants, &mut image.slots);
            std::fs::write(&path, image::export_bytes(&image)).map_err(|e| io_error(&path, &e))?;
        }
        let beside = |kind: &str| dir.with_file_name(format!("{}.life-{n}.{kind}", dir.file_name().unwrap_or_default().to_string_lossy()));
        let (record, evidence) = (beside("record"), beside("evidence"));
        let args = LifeArgs {
            dir: dir.to_owned(),
            life: None,
            plan: Plan { kill: planned.kill, topology: one_stage(planned.version), tail: Tail::default() },
            evidence: planned.kill.map(|_| evidence.clone()),
            pause_at: None,
            stop_at_epoch: planned.stop,
            apply_rules: (planned.version != AFTER).then_some(planned.version),
            unchecked_change: true,
            check_invariants: false,
            keep_images: Some(EpochSelection::All),
            raw: false,
            life_record: Some(record.clone()),
        };
        let executable = self.executable.now()?;
        let (ended, stderr) = run_life(&mut args.command(&self.executable.path), dir, self.quiet)?;
        let text = std::fs::read(&record).unwrap_or_default();
        let read = std::str::from_utf8(&text).ok().and_then(LifeText::parse);
        let (signal, exit) = match ended {
            Ended::Signal(signal) => (Some(signal), None),
            Ended::Exit(code) => (None, Some(code)),
            Ended::TimedOut => (None, None),
        };
        let landed = match planned.kill {
            Some(kill) => signal == Some(9) && Evidence::read(&evidence)?.is_some_and(|found| is_at(&found, &kill)),
            None => false,
        };
        Ok(Life {
            started: true,
            executable,
            arguments: args.to_args(),
            killed_in: planned.kill.map(|kill| phase_of(&kill, stood.as_ref())),
            landed,
            signal,
            exit,
            text: read,
            record_sha256: sha256(&text),
            record_now: std::fs::read(&record).ok().map(|now| sha256(&now)),
            stood,
            stderr,
        })
    }

    /// Hashes the records of a run again, before the comparison is judged.
    pub fn look_again(&self, stream: &Stream, name: &str, run: &mut Run) {
        for (n, life) in run.lives.iter_mut().enumerate() {
            let path = self.scratch.join(format!("{}-{name}.life-{n}.record", stream.name));
            life.record_now = std::fs::read(path).ok().map(|now| sha256(&now));
        }
    }
}

/// One stage with every operator of a version, batch size 1 and ring capacity 1.
pub(super) fn one_stage(version: u32) -> PlanTopology {
    PlanTopology { partition: vec![chain_len(version) as u64], batch: 1, ring: 1, verify: false }
}

/// The phase in which a planned kill falls.
fn phase_of(kill: &Kill, stood: Option<&Stood>) -> LifePhase {
    match (kill.class, kill.index) {
        (KillClass::Commit, KillIndex::At(_)) => LifePhase::Commit(kill.epoch_id),
        (KillClass::Restore, _) => LifePhase::Restore(stood.map_or(0, |s| s.epoch)),
        _ => LifePhase::Reading,
    }
}

/// Whether the evidence of a kill names the planned place.
// @spec NC-GYM-CARD-PROOF-693
fn is_at(found: &Evidence, kill: &Kill) -> bool {
    match (kill.class, kill.index) {
        (KillClass::Commit, KillIndex::At(n)) => (found.phase, found.epoch_id, found.ordinal) == (Phase::Commit, kill.epoch_id, n),
        (KillClass::Commit, KillIndex::After) => (found.phase, found.epoch_id) == (Phase::After, kill.epoch_id),
        (KillClass::Restore, KillIndex::At(n)) => (found.phase, found.ordinal) == (Phase::Restore, n),
        (KillClass::Source, KillIndex::At(n)) => (found.phase, found.ordinal) == (Phase::Source, n),
        _ => false,
    }
}

fn stood(image: &Image, constants: &RunConstants) -> Stood {
    let edited = |edit: Edit| {
        let mut table = image.slots.clone();
        edit(constants, &mut table);
        sha256(&table)
    };
    Stood {
        epoch: image.header.epoch_id,
        position: image.header.ingress_record_offset,
        table: sha256(&image.slots),
        without_counts: edited(without_counts),
        blank: edited(blank),
    }
}

/// The kept image of an epoch, `None` where the run has none.
fn kept(dir: &Path, epoch: u64) -> Result<Option<Image>, ProofError> {
    let path = rundir::image_path(dir, epoch);
    match Image::read(&path)? {
        None => Ok(None),
        Some(Ok(image)) => Ok(Some(image)),
        Some(Err(why)) => Err(ProofError::new(1, format!("{}: {why}", path.display()))),
    }
}

/// The table of an epoch that a run left; the run has to have one.
pub fn table_of(dir: &Path, epoch: u64) -> Result<Vec<u8>, ProofError> {
    let missing = || ProofError::new(1, format!("{}: the run left no image of epoch {epoch}", dir.display()));
    Ok(kept(dir, epoch)?.ok_or_else(missing)?.slots)
}

fn epochs_of(stream: &Stream) -> impl Iterator<Item = u64> + '_ {
    stream.notes.barriers.values().map(|barrier| barrier.epoch_id)
}

fn outputs_of(dir: &Path, stream: &Stream) -> Result<Outputs, ProofError> {
    let mut outputs = Outputs::default();
    for epoch in epochs_of(stream) {
        if let Some(image) = kept(dir, epoch)? {
            outputs.tables.insert(epoch, sha256(&image.slots));
        }
    }
    outputs.last = image::newest(dir)?.map(|(_, image)| sha256(&image.slots));
    let [egress, dead] = [files::EGRESS, files::DLQ].map(|name| std::fs::read(dir.join(name)).unwrap_or_default());
    (outputs.egress, outputs.dlq) = (sha256(&egress), sha256(&dead));
    outputs.records = (egress.len() as u64 / 128, dead.len() as u64 / 128);
    Ok(outputs)
}

/// What the oracle makes of a stream, in the same form.
// @spec NC-GYM-CARD-RULES-SWITCH-044
pub fn outputs_of_the_oracle(stream: &Stream) -> Result<Outputs, ProofError> {
    Ok(outputs_of_a_model(&mut predict::model(&stream.manifest)?, &stream.records))
}

/// What a model makes of these records.
pub fn outputs_of_a_model(model: &mut dyn PaymentModel, records: &[WireRecord]) -> Outputs {
    let mut outputs = Outputs::default();
    let (mut egress, mut dead) = (Sha256::new(), Sha256::new());
    for record in records {
        let bytes = to_bytes(record);
        let outcome = model.push(bytes);
        if outcome.egress {
            outputs.records.0 += 1;
            egress.update(crate::proof::compare::egress_form(model, bytes));
        }
        if let Some(reason) = outcome.dead_letter {
            outputs.records.1 += 1;
            dead.update(crate::proof::compare::dead_letter_form(bytes, reason));
        }
        if outcome.checkpoint {
            outputs.last = Some(sha256(&model.slots()));
            outputs.tables.extend(outputs.last.map(|table| (record.sequence_id, table)));
        }
    }
    (outputs.egress, outputs.dlq) = (egress.finalize().into(), dead.finalize().into());
    outputs
}

/// The response of every request that has one.
pub fn responses_of(table: &[u8], constants: &RunConstants) -> BTreeMap<u32, u8> {
    let slots = table.as_chunks::<64>().0;
    let code = |id: u64| slots.get(id as usize).map_or(response::NONE, |slot| ApprovalSlot(slot).response());
    constants.slots(SlotKind::Approval).map(|id| (id as u32, code(id))).filter(|(_, code)| *code != response::NONE).collect()
}

/// Whether the first `LIMIT_SET` that version 5 accepts was dead-lettered as a kind that the rules do not know.
// @spec NC-GYM-CARD-RULES-SWITCH-029
fn limit_dead(dir: &Path, stream: &Stream) -> Result<bool, ProofError> {
    let Some(first) = Facts::first_limit(&stream.notes).and_then(|at| stream.records.get(at as usize)) else { return Ok(false) };
    let dead = std::fs::read(dir.join(files::DLQ)).map_err(|e| io_error(dir, &e))?;
    let is_it = |found: WireRecord| {
        let key = |r: &WireRecord| (r.sequence_id, r.timestamp_ns, r.domain_id, r.category_code, r.primary_value);
        key(&found) == key(first) && found.category_code == RecordKind::LimitSet.code() && (found.dlq_reason, found.dlq_op_index) == (dlq::OPERATOR_REJECT, 0)
    };
    Ok(dead.as_chunks::<128>().0.iter().map(from_bytes).any(is_it))
}

/// Judges the image of every barrier by the invariants, by the version of the life that committed it.
// @spec NC-GYM-CARD-PROOF-1308
fn violations_of(dir: &Path, stream: &Stream) -> Result<Vec<String>, ProofError> {
    let egress = read(&dir.join(files::EGRESS))?;
    let (mut found, mut previous): (Vec<String>, Option<Vec<u8>>) = (vec![], None);
    for barrier in stream.notes.barriers.values() {
        let Some(image) = kept(dir, barrier.epoch_id)? else { continue };
        let Some(version) = version_that_committed(dir, &image.header, &stream.manifest)? else {
            found.push(format!("epoch {}: no record says which version committed it", barrier.epoch_id));
            continue;
        };
        let report = check_image(&CheckInput {
            constants: &at_version(&stream.constants, version)?,
            well_formed: stream.manifest.kind() == Kind::WellFormed,
            header: &image.header,
            slots: &image.slots,
            clean: Some(barrier.clean),
            egress: Some(&egress),
            previous: previous.as_deref(),
            notes: Some(&stream.notes),
        });
        if report.evaluated.is_empty() {
            found.push(format!("epoch {}: no invariant was evaluated", barrier.epoch_id));
        }
        found.extend(report.violations.iter().map(ToString::to_string));
        previous = Some(image.slots);
    }
    Ok(found)
}

/// The facts of a stream from the directory of its throughout run.
pub fn facts_of(stream: &Stream, dir: &Path) -> Result<Facts, ProofError> {
    Facts::of(&stream.constants, &stream.records, &stream.notes, &mut |epoch| table_of(dir, epoch))
}

/// The barrier of an epoch, for the report.
pub(super) fn stamp(barrier: &Barrier) -> String {
    format!("{}", crate::wire::format_date((barrier.timestamp_ns / crate::wire::DAY_NS) as u32))
}
