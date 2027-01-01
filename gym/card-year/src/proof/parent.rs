// lane: proof-kill
//! The parent of a kill run: launches lives, checks every kill, compares with the reference
//! (`proof-design.md` §5.1, §5.5).

use super::args::{EpochSelection, KillChoice, RunArgs};
use super::check::not_followed;
use super::compare::Difference;
use super::compare_cmd::compare_dir;
use super::digest::{digest, summary, SummaryInput};
use super::epochs::{EpochLine, Epochs, LifeLine, Mark};
use super::life::{Evidence, LifeArgs, Phase};
use super::plan::{Cut, Kill, KillClass, KillIndex, Plan, PlanTopology, Tail};
use super::predict::{model, predict, Barrier};
use super::rundir::process::{remove_held, run_life, Waiting};
use super::probe::{evaluated_less, Checks, CHECKED, SKIPPED, VIOLATED};
use super::run_cmd::entries::refuse_foreign_kill_run;
use super::schedule::{self, commit_kind, drawn_cut, tail_bytes, CommitKind, Timeline};
use super::{image, rundir, CommandEnd, ProofError, Scale};
use crate::run::change::Host;
use crate::run::{files, kind, ResumePoint};
use crate::world::Manifest;
use nanocrick::{savepoint, SavepointHeader};
use nc_abi::{bytemuck, status};
use std::collections::{BTreeMap, BTreeSet};
use std::io::Write;
use std::path::{Path, PathBuf};
use std::process::Command;
use std::time::Duration;

#[cfg(test)]
mod tests;

/// A kill run to make.
#[derive(Clone, Debug)]
pub struct KillRunSpec {
    /// The directory that holds the stream.
    pub stream: PathBuf,
    /// The kill run's directory, with `reference/` and `killed/` made in it.
    pub dir: PathBuf,
    /// The `card-year` binary.
    pub binary: PathBuf,
    /// The kills.
    pub kill: KillChoice,
    /// Check the invariants in every life (PROOF-196).
    pub check_invariants: bool,
    /// The scale, which sets the quiet limit of a life; `None` for the command (§5.1).
    pub scale: Option<Scale>,
}

/// One life as the kill list shows it (§5.4).
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct LifeRecord {
    /// The plan, resolved.
    pub plan: Plan,
    /// The class drawn; `None` for a given plan.
    pub drawn: Option<KillClass>,
    /// The commit kind, for a `commit` kill.
    pub commit_kind: Option<CommitKind>,
    /// The evidence of the kill, `None` for the finishing life.
    pub evidence: Option<Evidence>,
    /// The survivor's epoch id.
    pub survivor: u64,
    /// The record the life resumed at; 0 also when it died in its restore.
    pub resumed_at: u64,
}

/// What a kill run found (§5.5).
#[derive(Clone, Debug)]
pub struct KillRun {
    /// The lives, the finishing one last.
    pub lives: Vec<LifeRecord>,
    /// For each life, the DLQ offset committed when it was killed: that of the reference's line for the survivor
    /// (PROOF-149).
    pub committed_dlq: Vec<u64>,
    /// Kills planned; those that landed are the lives with evidence.
    pub planned: u32,
    /// The life whose evidence names a call that its commit cannot make. Its kill is counted neither as landed nor as
    /// not landed (PROOF-552), and it has no evidence here.
    pub unjudged: Option<usize>,
    /// The text of the finishing life, empty when the run did not finish.
    pub summary: String,
    /// Assertion name, evaluations and failures of every check of §5.5.
    pub assertions: Vec<(&'static str, u64, u64)>,
    /// Epoch ids whose invariants some life in `killed/` checked, ascending and each once (PROOF-196).
    pub checked: Vec<u64>,
    /// Failed checks and what could not be done.
    pub end: CommandEnd,
}

impl KillRun {
    /// The kill list (§5.4).
    pub fn kill_list(&self) -> String {
        schedule::kill_list(&self.lives)
    }
}

/// Makes a kill run: reference, lives, checks, comparison (§5.1, §5.5; PROOF-102 to PROOF-137).
pub fn kill_run(spec: &KillRunSpec) -> Result<KillRun, ProofError> {
    drive(spec, &mut CardYear::new(spec))
}

/// What a case of the suite `kills` asks of its kill run beside the [`KillRunSpec`].
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub(crate) struct Demands {
    /// Hold `reference/` against the oracle before the first life (PROOF-700).
    pub oracle: bool,
    /// The quiet limit of each life, in the place of that of the scale (PROOF-665).
    pub life_limit: Option<Duration>,
    /// Leave `killed/` of a passed run to the caller (PROOF-623).
    pub keep_killed: bool,
}

/// [`kill_run`] with demands.
pub(crate) fn kill_run_with(spec: &KillRunSpec, demands: Demands) -> Result<KillRun, ProofError> {
    drive(spec, &mut CardYear::with(spec, demands))
}

/// Whether the last epoch and both sinks of a finished run directory are what the oracle expects, as the check `name`.
// @spec NC-GYM-CARD-PROOF-623, NC-GYM-CARD-PROOF-700
pub(crate) fn equals_oracle(name: &'static str, dir: &Path) -> Result<Checked, ProofError> {
    let comparison = compare_dir(dir, &EpochSelection::Last)?;
    Ok(Checked::new(name, comparison.passed(), || {
        comparison.difference.as_ref().map_or_else(|| "the last epoch and both sinks were not compared in full".into(), Difference::summary)
    }))
}

// @spec NC-GYM-CARD-PROOF-112, NC-GYM-CARD-PROOF-448, NC-GYM-CARD-PROOF-449
/// `card-year run --kill-seed` and `--kill-at` on a directory whose stream exists and whose `command.lock`
/// the caller holds; prints and writes the kill run's `digest.txt` (§5.1).
pub fn command(args: &RunArgs, dir: &Path, out: &mut dyn Write) -> Result<CommandEnd, ProofError> {
    let Some(kill) = args.kill.clone() else { return Err(ProofError::usage("run: no kill is planned")) };
    let own = match &kill {
        KillChoice::Seeded { seed, kills } => rundir::seeded_kill_dir(dir, *seed, *kills),
        KillChoice::Plans(plans) => rundir::planned_kill_dir(dir, plans),
    };
    let binary = std::env::current_exe().map_err(|e| ProofError::new(74, format!("the running program: {e}")))?;
    let mut run = kill_run(&KillRunSpec { stream: dir.to_path_buf(), dir: own, binary, kill, check_invariants: args.check_invariants, scale: None })?;
    if args.check_invariants {
        run.end.unavailable.extend(not_followed(Manifest::read(&dir.join(files::MANIFEST))?.rules_version()));
    }
    write!(out, "{}{}", run.kill_list(), run.summary).map_err(|e| ProofError::new(74, format!("stdout: {e}")))?;
    Ok(run.end)
}

/// Checks 2 and 3 of §5.5 on a run directory: the survivor on disk is the epoch id `survivor`, and its header
/// agrees with the reference's line. Returns the failed checks. Shared with the suites `barriers` and `external`.
pub fn check_survivor(dir: &Path, reference: &Epochs, survivor: u64) -> Result<Vec<String>, ProofError> {
    // The barrier list as the reference recorded it: its epochs, each once, in the order of the stream.
    let offsets: BTreeMap<u64, u64> = reference.epochs.iter().map(|e| (e.epoch_id, e.ingress)).collect();
    let barriers: Vec<Barrier> = offsets.iter().map(|(&epoch_id, &ingress)| Barrier { position: ingress.wrapping_sub(1), epoch_id }).collect();
    let position = match survivor {
        0 => 0,
        id => match barriers.iter().position(|b| b.epoch_id == id) {
            Some(i) => i as u64 + 1,
            None => return Ok(vec![format!("the reference has no line for epoch {id}")]),
        },
    };
    let checks = check_disk(newest_header(dir).as_ref(), image_files(dir), position, &barriers, reference);
    Ok(checks.into_iter().filter_map(|c| c.failure).collect())
}

/// The header of the newest valid image, by the engine's own validation.
fn newest_header(dir: &Path) -> Option<SavepointHeader> {
    [files::IMAGE_A, files::IMAGE_B].iter().filter_map(|f| savepoint::verify(&dir.join(f)).ok()).max_by_key(|h| h.epoch_id)
}

/// Whether `sp.a` or `sp.b` exists, valid or not.
fn image_files(dir: &Path) -> bool {
    [files::IMAGE_A, files::IMAGE_B].iter().any(|f| dir.join(f).exists())
}

/// Names of the checks of §5.5, as [`KillRun::assertions`] and the suites report them.
pub mod assertion {
    /// A planned kill landed (PROOF-127, PROOF-128).
    pub const LANDED: &str = "kill landed";
    /// The newest valid image is the predicted survivor (PROOF-130).
    pub const SURVIVOR: &str = "survivor as predicted";
    /// Conditional: the survivor's ingress offset is one past its CHECKPOINT (PROOF-131).
    pub const SURVIVOR_INGRESS: &str = "survivor's ingress offset";
    /// Conditional: the survivor's sink offsets and root are the reference's (PROOF-132).
    pub const SURVIVOR_HEADER: &str = "survivor's header equals the reference";
    /// Conditional: with survivor 0 no image exists (PROOF-133).
    pub const NO_IMAGE: &str = "no image for survivor 0";
    /// Conditional: the next life resumed at the survivor's offset (PROOF-134).
    pub const RESUMED_AT: &str = "resumed at the survivor's offset";
    /// Conditional: the next life's first commit is the epoch after the survivor (PROOF-135).
    pub const FIRST_EPOCH: &str = "first epoch after the survivor";
    /// The finishing life passed (PROOF-109, PROOF-136).
    pub const FINISHED: &str = "finishing life passed";
    /// Conditional: some life resumed above record 0 (PROOF-137).
    pub const RESUMED_ABOVE_0: &str = "a life resumed above record 0";
    /// The digests agree (PROOF-110).
    pub const DIGEST: &str = "digest equals the reference";
    /// The `epoch` lines agree (PROOF-111).
    pub const EPOCHS: &str = "epochs equal the reference";
    /// The reference agrees with the oracle, in the runs that ask (PROOF-700).
    pub const ORACLE: &str = "reference equals the oracle";
    /// The killed run agrees with the oracle, for the schedule over `year` and the aimed ones (PROOF-623, PROOF-725, PROOF-1087, PROOF-1235, PROOF-1293).
    pub const KILLED_ORACLE: &str = "killed run equals the oracle";
    /// A kill aimed right after a commit landed before the life went on (PROOF-725, PROOF-1086, PROOF-1223, PROOF-1291).
    pub const AT_REST: &str = "the aimed kill landed before the next record";
    /// The killed run of F0 ends with the fee of its third charge and with its three charges in the balance, each made once (PROOF-1088).
    pub const FEES: &str = "the killed run ends with the last fee and the balance of F0";
    /// The killed run of L26 ends with each of its two holds expired at the step that had to end it, and with no hold left on the
    /// account (PROOF-1224).
    pub const EXPIRIES: &str = "the killed run ends with both holds of L26 expired and none held";
    /// The killed run of Y1 ends with its limit, with the one request counted after the close and with the number after the last
    /// one tested (PROOF-1295).
    pub const LIMITS: &str = "the killed run ends with the limit, the count and the next number of Y1";

    /// Those that have a condition, and so need a row in `scale::FLOORS` (PROOF-143).
    pub const CONDITIONAL: [&str; 6] = [SURVIVOR_INGRESS, SURVIVOR_HEADER, NO_IMAGE, RESUMED_AT, FIRST_EPOCH, RESUMED_ABOVE_0];
}

/// One evaluated check: its name, and what went wrong when it failed. A check whose condition did not hold is
/// not in a list of these at all (PROOF-141).
#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) struct Checked {
    /// A name of [`assertion`].
    pub assertion: &'static str,
    /// `None` when it held.
    pub failure: Option<String>,
}

impl Checked {
    fn new(assertion: &'static str, holds: bool, failure: impl FnOnce() -> String) -> Checked {
        Checked { assertion, failure: if holds { None } else { Some(failure()) } }
    }
}

/// How a life's process ended.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum Ended {
    /// By this signal.
    Signal(i32),
    /// With this exit code.
    Exit(i32),
    /// It was killed at its quiet limit.
    TimedOut,
}

impl std::fmt::Display for Ended {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Ended::Signal(n) => write!(f, "died of signal {n}"),
            Ended::Exit(n) => write!(f, "exited with {n}"),
            Ended::TimedOut => write!(f, "stood still and was killed at its time limit"),
        }
    }
}

/// The epoch id of a position in the barrier list, 0 for the state before the first commit.
fn id_of(barriers: &[Barrier], position: u64) -> u64 {
    position.checked_sub(1).and_then(|i| barriers.get(i as usize)).map_or(0, |b| b.epoch_id)
}

/// The position of an epoch id in the barrier list.
fn position_of(barriers: &[Barrier], epoch_id: u64) -> Option<u64> {
    barriers.iter().position(|b| b.epoch_id == epoch_id).map(|i| i as u64 + 1)
}

/// Check 1 of §5.5: `Err` is why the kill did not land (PROOF-127, PROOF-128). `before` is the predicted survivor
/// of the life before, a position in the barrier list: the epoch that a `restore` kill has to name, since the
/// evidence of the phase `restore` gives epoch 0.
// @spec NC-GYM-CARD-PROOF-127, NC-GYM-CARD-PROOF-128, NC-GYM-CARD-PROOF-455, NC-GYM-CARD-PROOF-549, NC-GYM-CARD-PROOF-550
pub(crate) fn check_landed(kill: &Kill, ended: Ended, evidence: Option<&Evidence>, before: u64, barriers: &[Barrier]) -> Result<(), String> {
    if ended != Ended::Signal(9) {
        return Err(format!("the life {ended}"));
    }
    let Some(seen) = evidence else { return Err("the life died without evidence".into()) };
    let demand = |what: &str, holds: bool| if holds { Ok(()) } else { Err(format!("the evidence has another {what}: {seen:?}")) };
    if kill.class == KillClass::Restore && kill.epoch_id != id_of(barriers, before) {
        return Err(format!("the plan names epoch {}, and epoch {} was there to restore", kill.epoch_id, id_of(barriers, before)));
    }
    if seen.phase == Phase::After {
        demand("phase", matches!(kill.class, KillClass::Commit | KillClass::Restore))?;
        demand("epoch", seen.epoch_id == kill.epoch_id)?;
        demand("ordinal", seen.calls.is_some_and(|calls| kill.index == KillIndex::After || matches!(kill.index, KillIndex::At(n) if n >= calls)))?;
        return demand("byte count", seen.write.is_none());
    }
    let interval = position_of(barriers, kill.epoch_id);
    let (phase, epoch_id) = match kill.class {
        KillClass::Commit => (Phase::Commit, Some(kill.epoch_id)),
        KillClass::Restore => (Phase::Restore, Some(0)),
        // After the last CHECKPOINT the last epoch is committed.
        KillClass::Source if matches!((kill.index, barriers.last()), (KillIndex::At(p), Some(b)) if p > b.position && b.epoch_id == kill.epoch_id) => {
            (Phase::Source, Some(kill.epoch_id))
        }
        KillClass::Source => (Phase::Source, interval.map(|g| id_of(barriers, g - 1))),
        KillClass::Egress => (Phase::Egress, interval.map(|g| id_of(barriers, g - 1))),
        KillClass::Dlq => (Phase::Dlq, interval.map(|g| id_of(barriers, g - 1))),
        KillClass::Tick => (Phase::Tick, interval.map(|g| id_of(barriers, g - 1))),
    };
    demand("phase", seen.phase == phase)?;
    demand("epoch", epoch_id == Some(seen.epoch_id))?;
    demand("ordinal", kill.index == KillIndex::At(seen.ordinal))?;
    demand(
        "byte count",
        match (kill.cut, seen.write) {
            (Cut::Whole | Cut::Drawn(_), None) => true,
            (Cut::Bytes(_), None) => false,
            (Cut::Whole, Some((_, length, written))) => written == length,
            (Cut::Bytes(n), Some((_, _, written))) => written == n,
            (Cut::Drawn(d3), Some((_, length, written))) => written == drawn_cut(d3, &seen.call, length).unwrap_or(length),
        },
    )
}

/// Checks 2 and 3: what is on disk against the predicted survivor, a position in the barrier list (PROOF-130 to
/// PROOF-133). `image_files`: whether `sp.a` or `sp.b` exists.
// @spec NC-GYM-CARD-PROOF-130, NC-GYM-CARD-PROOF-131, NC-GYM-CARD-PROOF-132, NC-GYM-CARD-PROOF-133
pub(crate) fn check_disk(
    newest: Option<&SavepointHeader>,
    image_files: bool,
    survivor: u64,
    barriers: &[Barrier],
    reference: &Epochs,
) -> Vec<Checked> {
    let (want, found) = (id_of(barriers, survivor), newest.map_or(0, |h| h.epoch_id));
    let mut checks = vec![Checked::new(assertion::SURVIVOR, found == want, || format!("the survivor must be epoch {want}, found {found}"))];
    if survivor == 0 {
        checks.push(Checked::new(assertion::NO_IMAGE, !image_files, || "no image may exist with survivor 0, found one".into()));
    } else if let Some(h) = newest {
        let ingress = barriers.get(survivor as usize - 1).map(|b| b.position + 1);
        checks.push(Checked::new(assertion::SURVIVOR_INGRESS, Some(h.ingress_record_offset) == ingress, || {
            format!("the header of epoch {want} must have ingress offset {ingress:?}, found {}", h.ingress_record_offset)
        }));
        let found = (h.egress_record_offset, h.dlq_record_offset, h.state_root);
        let line = reference.epochs.iter().find(|e| e.epoch_id == want).map(|e| (e.egress, e.dlq, e.state_root));
        checks.push(Checked::new(assertion::SURVIVOR_HEADER, line == Some(found), || {
            format!("the header of epoch {want} must have the reference's sink offsets and root {line:02x?}, found {found:02x?}")
        }));
    }
    checks
}

/// Checks 4 and 5 on the life that followed a kill: its `life` line and its first `closed` line, where it wrote
/// them (PROOF-134, PROOF-135).
// @spec NC-GYM-CARD-PROOF-134, NC-GYM-CARD-PROOF-135
pub(crate) fn check_next_life(survivor: u64, barriers: &[Barrier], line: Option<&LifeLine>, first_closed: Option<&EpochLine>) -> Vec<Checked> {
    let mut checks = Vec::new();
    if line.is_some() || first_closed.is_some() {
        let from = survivor.checked_sub(1).and_then(|i| barriers.get(i as usize)).map_or(0, |b| b.position + 1);
        let want = (id_of(barriers, survivor), from);
        let found = line.map(|l| (l.epoch_id, l.ingress));
        checks.push(Checked::new(assertion::RESUMED_AT, found == Some(want), || {
            format!("the next life must resume at (epoch, record) {want:?}, found {found:?}")
        }));
    }
    if let Some(first) = first_closed {
        let want = barriers.get(survivor as usize).map(|b| b.epoch_id);
        checks.push(Checked::new(assertion::FIRST_EPOCH, want == Some(first.epoch_id), || {
            format!("the first epoch the next life commits must be {want:?}, found {}", first.epoch_id)
        }));
    }
    checks
}

/// Whether both files have lines for the same epochs of the barrier list, with equal offsets and roots (PROOF-111).
// @spec NC-GYM-CARD-PROOF-111
pub(crate) fn check_epochs(reference: &Epochs, killed: &Epochs, barriers: &[Barrier]) -> Checked {
    let state = |e: &EpochLine| (e.ingress, e.egress, e.dlq, e.state_root);
    let mut wrong = Vec::new();
    let mut lines = BTreeMap::new();
    for (whose, line) in reference.epochs.iter().map(|e| ("reference", e)).chain(killed.epochs.iter().map(|e| ("killed", e))) {
        if state(lines.entry(line.epoch_id).or_insert(line)) != state(line) {
            wrong.push(format!("epoch {} differs from its first line in {whose}/", line.epoch_id));
        }
    }
    let want: BTreeSet<u64> = barriers.iter().map(|b| b.epoch_id).collect();
    for (whose, epochs) in [("reference", reference), ("killed", killed)] {
        let found: BTreeSet<u64> = epochs.epochs.iter().map(|e| e.epoch_id).collect();
        wrong.extend(want.difference(&found).map(|id| format!("{whose}/ has no line for epoch {id}")));
        wrong.extend(found.difference(&want).map(|id| format!("{whose}/ has a line for epoch {id}, which no barrier has")));
    }
    Checked::new(assertion::EPOCHS, wrong.is_empty(), || wrong.join("; "))
}

/// PROOF-137; `None` when no survivor was at least 1.
// @spec NC-GYM-CARD-PROOF-137
pub(crate) fn check_resumed(lives: &[LifeRecord]) -> Option<Checked> {
    let resumed = || lives.iter().any(|l| l.resumed_at > 0);
    let why = || "a survivor was at least epoch 1, and every life started at record 0".into();
    lives.iter().any(|l| l.survivor > 0).then(|| Checked::new(assertion::RESUMED_ABOVE_0, resumed(), why))
}

/// What the parent has to know of a stream.
#[derive(Clone, Debug, Default)]
pub(crate) struct StreamFacts {
    /// The rules version of the manifest.
    pub rules_version: u32,
    /// The barrier list.
    pub barriers: Vec<Barrier>,
    /// Positions of the accepted TICKs.
    pub ticks: Vec<u64>,
    /// Records of the ingress.
    pub records: u64,
}

/// Positions of the TICKs of an ingress file that pass host validation, ascending, and the number of its records.
/// These are the targets of a `tick` kill (PROOF-094).
// @spec NC-GYM-CARD-PROOF-094, NC-GYM-CARD-PROOF-555
pub(crate) fn accepted_ticks(ingress: &Path) -> Result<(Vec<u64>, u64), ProofError> {
    let bytes = std::fs::read(ingress).map_err(|e| ProofError::new(74, format!("{}: {e}", ingress.display())))?;
    let (mut host, mut ticks, mut records) = (Host::default(), Vec::new(), 0);
    for record in bytes.chunks_exact(128) {
        if host.accept(&bytemuck::pod_read_unaligned(record)) == Some(status::TICK) {
            ticks.push(records);
        }
        records += 1;
    }
    Ok((ticks, records))
}

/// Appends these bytes to `egress.bin` and `dlq.bin` of a run directory, and creates a file that is not there
/// (PROOF-101).
pub(crate) fn append_garbage(dir: &Path, egress: &[u8], dlq: &[u8]) -> Result<(), ProofError> {
    for (file, bytes) in [(files::EGRESS, egress), (files::DLQ, dlq)] {
        let path = dir.join(file);
        let opened = std::fs::OpenOptions::new().create(true).append(true).open(&path);
        opened.and_then(|mut f| f.write_all(bytes)).map_err(|e| ProofError::new(74, format!("{}: {e}", path.display())))?;
    }
    Ok(())
}

/// A finished run directory.
#[derive(Clone, Debug)]
pub(crate) struct RunResult {
    /// Its digest.
    pub digest: [u8; 32],
    /// The lines of §4, the digest last.
    pub text: String,
}

/// What the parent kills, and every question it asks about it. The card year is one subject; a test puts a toy
/// pipeline, sound or broken, in its place.
pub(crate) trait Subject {
    /// The stream, read before anything is run.
    fn stream(&mut self) -> Result<StreamFacts, ProofError>;
    /// The quiet limit of a life.
    fn time_limit(&self) -> Result<Duration, ProofError>;
    /// Makes the run directory `dir` over the stream (PROOF-107).
    fn prepare(&mut self, dir: &Path) -> Result<(), ProofError>;
    /// The seeded plan of a life; `survivor` is a position in the barrier list.
    fn draw(&mut self, seed: u64, kills: u32, life: u64, survivor: u64, timeline: &Timeline) -> (Plan, KillClass);
    /// Appends a life's garbage tails to the sinks: `schedule::tail_bytes` through [`append_garbage`].
    fn append_tail(&mut self, dir: &Path, tail: &Tail) -> Result<(), ProofError>;
    /// The process of a life.
    fn command(&mut self, life: &LifeArgs) -> Command;
    /// The recorded lives and epochs of a run directory.
    fn epochs(&mut self, dir: &Path) -> Result<Epochs, ProofError>;
    /// The header of the newest valid image.
    fn newest(&mut self, dir: &Path) -> Result<Option<SavepointHeader>, ProofError>;
    /// The predicted survivor, a position in the barrier list. It is given no directory, so it cannot read an image.
    /// An error is a failed check of the run: the evidence names a call that the planned commit cannot make.
    fn survivor(&mut self, kill: &Kill, evidence: &Evidence, before: u64, timeline: &Timeline) -> Result<u64, ProofError>;
    /// Explicit plans with a finishing life at their end: `schedule::with_finish`.
    fn with_finish(&self, plans: Vec<Plan>, rules_version: u32) -> Vec<Plan>;
    /// A plan as it turned out: `schedule::resolved`.
    fn resolved(&self, plan: &Plan, evidence: Option<&Evidence>) -> Plan;
    /// Whether the finished `reference/` equals what the oracle expects; `None` when this run does not ask (PROOF-700).
    fn against_oracle(&mut self, _reference: &Path) -> Result<Option<Checked>, ProofError> {
        Ok(None)
    }
    /// Whether `killed/` of a passed run stays for the caller (PROOF-623).
    fn keeps_killed(&self) -> bool {
        false
    }
    /// The kill list: `schedule::kill_list`.
    fn kill_list(&self, lives: &[LifeRecord]) -> String;
    /// Digest and text of a run directory whose last life has ended. `resume` is where that life started, `checked` the
    /// epochs whose invariants the lives checked, when they were told to.
    fn result(&mut self, dir: &Path, resume: &LifeLine, checked: Option<&Checks>) -> Result<RunResult, ProofError>;
}

/// [`kill_run`] on any subject.
// @spec NC-GYM-CARD-PROOF-102, NC-GYM-CARD-PROOF-103, NC-GYM-CARD-PROOF-104, NC-GYM-CARD-PROOF-106, NC-GYM-CARD-PROOF-107, NC-GYM-CARD-PROOF-113, NC-GYM-CARD-PROOF-114, NC-GYM-CARD-PROOF-450, NC-GYM-CARD-PROOF-451, NC-GYM-CARD-PROOF-454, NC-GYM-CARD-PROOF-965, NC-GYM-CARD-PROOF-969, NC-GYM-CARD-PROOF-998
pub(crate) fn drive(spec: &KillRunSpec, subject: &mut dyn Subject) -> Result<KillRun, ProofError> {
    schedule::check(&spec.kill)?;
    let facts = subject.stream()?;
    if facts.barriers.is_empty() {
        return Err(ProofError::usage("a kill run needs a stream with at least one CHECKPOINT that the host accepts"));
    }
    let plans = match &spec.kill {
        KillChoice::Seeded { .. } => None,
        KillChoice::Plans(plans) => Some(subject.with_finish(plans.clone(), facts.rules_version)),
    };
    let planned = match (&spec.kill, &plans) {
        (KillChoice::Seeded { kills, .. }, _) => *kills,
        (_, plans) => plans.as_ref().map_or(0, |p| p.len() as u32 - 1),
    };
    let limit = subject.time_limit()?;
    let failed = |e: std::io::Error| ProofError::new(74, format!("{}: {e}", spec.dir.display()));
    // A dangling link counts as well.
    if kind::entry(&spec.dir)?.is_some() {
        remove_held(&spec.dir, &mut Waiting::of_command()?, refuse_foreign_kill_run, &mut rundir::OsDir)?;
    }
    std::fs::create_dir_all(&spec.dir).map_err(failed)?;
    let (reference, killed) = (spec.dir.join(rundir::REFERENCE), spec.dir.join(rundir::KILLED));
    subject.prepare(&reference)?;
    subject.prepare(&killed)?;

    let mut parent = Parent {
        spec,
        subject,
        limit,
        killed,
        rules_version: facts.rules_version,
        barriers: facts.barriers,
        checked: Checks::new(),
        stopped: false,
        run: KillRun {
            lives: Vec::new(),
            committed_dlq: Vec::new(),
            planned,
            unjudged: None,
            summary: String::new(),
            assertions: Vec::new(),
            checked: Vec::new(),
            end: CommandEnd::default(),
        },
    };
    if let Some((digest, epochs)) = parent.reference(&reference)? {
        let lines = parent.barriers.iter().filter_map(|b| epochs.epochs.iter().find(|e| e.epoch_id == b.epoch_id).cloned()).collect();
        let timeline = Timeline { rules_version: facts.rules_version, epochs: lines, ticks: facts.ticks, records: facts.records };
        let mut before = 0;
        for j in 0..u64::from(planned) {
            let (plan, drawn) = parent.plan(plans.as_deref(), j, before, &timeline);
            before = parent.kill(j, plan, drawn, before, &timeline, &epochs)?;
            if parent.stopped {
                break;
            }
        }
        if !parent.stopped {
            let (plan, drawn) = parent.plan(plans.as_deref(), u64::from(planned), before, &timeline);
            parent.finish(plan, drawn, before, digest, &timeline, &epochs)?;
        }
    }
    let Parent { subject, checked, mut run, .. } = parent;
    run.checked = checked.into_keys().collect();
    let list = subject.kill_list(&run.lives);
    std::fs::write(spec.dir.join(rundir::KILLS), &list).map_err(failed)?;
    std::fs::write(spec.dir.join(rundir::DIGEST), format!("{list}{}", run.summary)).map_err(failed)?;
    if run.end == CommandEnd::default() {
        std::fs::remove_dir_all(&reference).map_err(failed)?;
        if !subject.keeps_killed() {
            std::fs::remove_dir_all(spec.dir.join(rundir::KILLED)).map_err(failed)?;
        }
    }
    Ok(run)
}

/// A kill run in progress.
struct Parent<'a> {
    spec: &'a KillRunSpec,
    subject: &'a mut dyn Subject,
    limit: Duration,
    /// The directory that is killed.
    killed: PathBuf,
    /// The rules version of the manifest.
    rules_version: u32,
    barriers: Vec<Barrier>,
    /// The epochs whose invariants the lives reported as checked, each with the invariants that all of them skipped there.
    checked: Checks,
    /// A kill did not land or a check failed: no further life (PROOF-452).
    stopped: bool,
    run: KillRun,
}

/// What a life in `killed/` left behind.
struct Ran {
    ended: Ended,
    stderr: String,
    line: Option<LifeLine>,
}

/// How a life ended, with what it last said.
fn ending(ended: Ended, stderr: &str) -> String {
    let said: Vec<&str> = stderr.lines().rev().take(5).collect();
    let said: Vec<&str> = said.into_iter().rev().collect();
    if said.is_empty() { ended.to_string() } else { format!("{ended}: {}", said.join(" | ")) }
}

/// Adds what a life said on stderr of the epochs it checked. An invariant that one life evaluated at an epoch is
/// evaluated there, whatever another skipped.
// @spec NC-GYM-CARD-PROOF-196, NC-GYM-CARD-PROOF-554
fn add_checks(all: &mut Checks, stderr: &str) {
    let mut skipped = Checks::new();
    for line in stderr.lines() {
        if let Some(id) = line.strip_prefix(CHECKED).and_then(|id| id.parse().ok()) {
            let here = skipped.remove(&id).unwrap_or_default();
            all.entry(id).and_modify(|before| before.retain(|name| here.contains(name))).or_insert(here);
        } else if let Some((id, names)) = line.strip_prefix(SKIPPED).and_then(|l| l.split_once(": ")) {
            if let Ok(id) = id.parse() {
                skipped.insert(id, names.split(", ").map(str::to_owned).collect());
            }
        }
    }
}

impl Parent<'_> {
    /// Enters checks of life `j`; the failed ones stop the run.
    fn enter(&mut self, j: u64, checks: Vec<Checked>) {
        for Checked { assertion, failure } in checks {
            let counts = &mut self.run.assertions;
            let at = counts.iter().position(|a| a.0 == assertion).unwrap_or_else(|| {
                counts.push((assertion, 0, 0));
                counts.len() - 1
            });
            counts[at].1 += 1;
            if let Some(why) = failure {
                counts[at].2 += 1;
                self.stopped = true;
                self.run.end.failed.push(format!("life {j}, {assertion}: {why}"));
            }
        }
    }

    /// Runs `reference/` uninterrupted; `None`, with a failure entered, when it did not pass.
    // @spec NC-GYM-CARD-PROOF-105
    fn reference(&mut self, dir: &Path) -> Result<Option<([u8; 32], Epochs)>, ProofError> {
        let life = LifeArgs {
            dir: dir.to_path_buf(),
            life: None,
            plan: Plan { kill: None, topology: PlanTopology::of(self.rules_version), tail: Tail::default() },
            evidence: None,
            pause_at: None,
            stop_at_epoch: None,
            apply_rules: None,
            unchecked_change: false,
            check_invariants: false,
            keep_images: None,
            raw: false,
        };
        let (ended, stderr) = run_life(&mut self.subject.command(&life), &life.dir, self.limit)?;
        if ended != Ended::Exit(0) {
            self.run.end.failed.push(format!("the reference run {}", ending(ended, &stderr)));
            return Ok(None);
        }
        let epochs = self.subject.epochs(dir)?;
        let missing = self.barriers.iter().find(|b| epochs.epochs.iter().all(|e| e.epoch_id != b.epoch_id));
        let (Some(line), None) = (epochs.lives.first().copied(), missing) else {
            self.run.end.failed.push(format!("the reference run left no line for its life or for a barrier: {missing:?}"));
            return Ok(None);
        };
        let digest = self.subject.result(dir, &line, None)?.digest;
        if let Some(Checked { assertion, failure }) = self.subject.against_oracle(dir)? {
            self.run.assertions.push((assertion, 1, u64::from(failure.is_some())));
            if let Some(why) = failure {
                self.run.end.failed.push(format!("{assertion}: {why}"));
                return Ok(None);
            }
        }
        Ok(Some((digest, epochs)))
    }

    /// The plan of life `j` and, for a seeded one, the class drawn.
    fn plan(&mut self, plans: Option<&[Plan]>, j: u64, before: u64, timeline: &Timeline) -> (Plan, Option<KillClass>) {
        match (&self.spec.kill, plans) {
            (KillChoice::Seeded { seed, kills }, _) => {
                let (plan, drawn) = self.subject.draw(*seed, *kills, j, before, timeline);
                (plan, Some(drawn))
            }
            (KillChoice::Plans(given), plans) => (plans.unwrap_or(given)[j as usize].clone(), None),
        }
    }

    /// Runs life `j` in `killed/` and makes the checks on it that belong to the kill before (checks 4 and 5).
    // @spec NC-GYM-CARD-PROOF-196, NC-GYM-CARD-PROOF-554
    fn life(&mut self, j: u64, plan: &Plan, evidence: Option<&Path>, before: u64) -> Result<Ran, ProofError> {
        self.subject.append_tail(&self.killed, &plan.tail)?;
        let life = LifeArgs {
            dir: self.killed.clone(),
            life: Some(j),
            plan: plan.clone(),
            evidence: evidence.map(Path::to_path_buf),
            pause_at: None,
            stop_at_epoch: None,
            apply_rules: None,
            unchecked_change: false,
            check_invariants: self.spec.check_invariants,
            keep_images: None,
            raw: false,
        };
        let (ended, stderr) = run_life(&mut self.subject.command(&life), &life.dir, self.limit)?;
        add_checks(&mut self.checked, &stderr);
        self.run.end.failed.extend(stderr.lines().filter(|line| line.starts_with(VIOLATED)).map(|line| format!("life {j}: {line}")));
        let epochs = self.subject.epochs(&self.killed)?;
        let line = epochs.lives.iter().find(|l| l.life == j).copied();
        if j > 0 {
            let first = epochs.epochs.iter().find(|e| (e.mark, e.life) == (Mark::Closed, j));
            self.enter(j, check_next_life(before, &self.barriers, line.as_ref(), first));
        }
        Ok(Ran { ended, stderr, line })
    }

    /// Runs a life with a kill planned, and checks it. Returns the predicted survivor.
    // @spec NC-GYM-CARD-PROOF-125, NC-GYM-CARD-PROOF-129, NC-GYM-CARD-PROOF-452, NC-GYM-CARD-PROOF-551, NC-GYM-CARD-PROOF-552, NC-GYM-CARD-PROOF-703
    fn kill(&mut self, j: u64, plan: Plan, drawn: Option<KillClass>, before: u64, timeline: &Timeline, reference: &Epochs) -> Result<u64, ProofError> {
        let Some(kill) = plan.kill else { return Err(ProofError::new(70, format!("life {j} has no kill in its plan"))) };
        let path = self.spec.dir.join(format!("life-{j}.tsv"));
        let ran = self.life(j, &plan, Some(&path), before)?;
        let (seen, unreadable) = match Evidence::read(&path) {
            Ok(seen) => (seen, None),
            Err(e) => (None, Some(e.message)),
        };
        let mut survivor = before;
        let mut landed = false;
        match check_landed(&kill, ran.ended, seen.as_ref(), before, &self.barriers) {
            Err(why) => {
                let why = format!("the kill did not land: {}; the life {}", unreadable.unwrap_or(why), ending(ran.ended, &ran.stderr));
                self.enter(j, vec![Checked { assertion: assertion::LANDED, failure: Some(why) }]);
            }
            // The name of the call is judged only now that all the rest agrees with the plan.
            Ok(()) => match seen.as_ref().map(|seen| self.subject.survivor(&kill, seen, before, timeline)) {
                Some(Ok(predicted)) => {
                    landed = true;
                    survivor = predicted;
                    self.enter(j, vec![Checked { assertion: assertion::LANDED, failure: None }]);
                    let newest = self.subject.newest(&self.killed)?;
                    self.enter(j, check_disk(newest.as_ref(), image_files(&self.killed), survivor, &self.barriers, reference));
                }
                unpredictable => {
                    let why = unpredictable.and_then(Result::err).map_or_else(String::new, |e| e.message);
                    self.run.unjudged = Some(j as usize);
                    self.enter(j, vec![Checked { assertion: assertion::SURVIVOR, failure: Some(format!("no survivor can be predicted: {why}")) }]);
                }
            },
        }
        // Dying outside its restore, it had finished it (PROOF-703). A failure above may already say so.
        if landed && !self.stopped && ran.line.is_none() && seen.as_ref().is_some_and(|seen| seen.phase != Phase::Restore) {
            let why = "the life died after its restore, and epochs.tsv has no line of it".to_owned();
            self.enter(j, vec![Checked { assertion: assertion::RESUMED_AT, failure: Some(why) }]);
        }
        self.record(&plan, drawn, seen.filter(|_| landed), before, survivor, ran.line, timeline);
        Ok(survivor)
    }

    /// Enters a life in the list.
    #[allow(clippy::too_many_arguments)]
    fn record(&mut self, plan: &Plan, drawn: Option<KillClass>, evidence: Option<Evidence>, before: u64, survivor: u64, line: Option<LifeLine>, timeline: &Timeline) {
        let target = plan.kill.filter(|k| k.class == KillClass::Commit).and_then(|k| position_of(&self.barriers, k.epoch_id));
        self.run.lives.push(LifeRecord {
            plan: self.subject.resolved(plan, evidence.as_ref()),
            drawn,
            commit_kind: target.map(|g| commit_kind(before, g)),
            evidence,
            survivor: id_of(&self.barriers, survivor),
            resumed_at: line.map_or(0, |l| l.ingress),
        });
        self.run.committed_dlq.push(survivor.checked_sub(1).and_then(|i| timeline.epochs.get(i as usize)).map_or(0, |e| e.dlq));
    }

    /// Runs the finishing life and compares the run with the reference.
    // @spec NC-GYM-CARD-PROOF-108, NC-GYM-CARD-PROOF-109, NC-GYM-CARD-PROOF-110, NC-GYM-CARD-PROOF-136, NC-GYM-CARD-PROOF-195
    fn finish(&mut self, plan: Plan, drawn: Option<KillClass>, before: u64, digest: [u8; 32], timeline: &Timeline, reference: &Epochs) -> Result<(), ProofError> {
        let j = u64::from(self.run.planned);
        let ran = self.life(j, &plan, None, before)?;
        self.record(&plan, drawn, None, before, before, ran.line, timeline);
        // A finishing life that resumed checks the epochs it commits itself, and says with exit 2 that they are not all.
        // Nothing failed in it; whether all lives together checked every epoch is judged below.
        let passed = ran.ended == Ended::Exit(0) || self.spec.check_invariants && ran.ended == Ended::Exit(2);
        let finished = ran.line.filter(|_| passed);
        self.enter(j, vec![Checked::new(assertion::FINISHED, finished.is_some(), || {
            let line = if ran.line.is_none() { ", and there is no line of its restore" } else { "" };
            format!("the finishing life {}{line}", ending(ran.ended, &ran.stderr))
        })]);
        self.enter(j, check_resumed(&self.run.lives).into_iter().collect());
        let Some(resume) = finished else { return Ok(()) };
        let epochs = self.barriers.len() as u64;
        let checks: Checks = self.checked.iter().filter(|(id, _)| position_of(&self.barriers, **id).is_some()).map(|(id, s)| (*id, s.clone())).collect();
        let checked = checks.len() as u64;
        let result = self.subject.result(&self.killed, &resume, self.spec.check_invariants.then_some(&checks))?;
        self.run.summary = result.text;
        self.enter(j, vec![Checked::new(assertion::DIGEST, result.digest == digest, || {
            format!("the digest must be the reference's {digest:02x?}, found {:02x?}", result.digest)
        })]);
        let lines = self.subject.epochs(&self.killed)?;
        self.enter(j, vec![check_epochs(reference, &lines, &self.barriers)]);
        if self.spec.check_invariants && checked < epochs {
            self.run.end.unavailable.push(format!("the invariants of {checked} of {epochs} epochs were checked"));
        }
        Ok(())
    }
}

/// Kill runs of the card year.
struct CardYear {
    stream: PathBuf,
    binary: PathBuf,
    scale: Option<Scale>,
    /// `E`, known once the stream was read.
    barriers: u64,
    /// What the suite `kills` asks beside.
    demands: Demands,
}

impl CardYear {
    /// The subject of [`kill_run`].
    fn new(spec: &KillRunSpec) -> CardYear {
        CardYear::with(spec, Demands::default())
    }
    /// The subject of [`kill_run_with`].
    fn with(spec: &KillRunSpec, demands: Demands) -> CardYear {
        CardYear { stream: spec.stream.clone(), binary: spec.binary.clone(), scale: spec.scale, barriers: 0, demands }
    }
}

/// The barrier list of a stream, by the oracle.
pub(crate) fn barrier_list(stream: &Path) -> Result<Vec<Barrier>, ProofError> {
    let manifest = Manifest::read(&stream.join(files::MANIFEST))?;
    Ok(predict(&mut model(&manifest)?, &stream.join(files::INGRESS))?.barriers)
}

impl Subject for CardYear {
    fn stream(&mut self) -> Result<StreamFacts, ProofError> {
        let barriers = barrier_list(&self.stream)?;
        self.barriers = barriers.len() as u64;
        let (ticks, records) = accepted_ticks(&self.stream.join(files::INGRESS))?;
        Ok(StreamFacts { rules_version: Manifest::read(&self.stream.join(files::MANIFEST))?.rules_version(), barriers, ticks, records })
    }
    // @spec NC-GYM-CARD-PROOF-116, NC-GYM-CARD-PROOF-117, NC-GYM-CARD-PROOF-665
    fn time_limit(&self) -> Result<Duration, ProofError> {
        self.demands.life_limit.map_or_else(|| rundir::life_time_limit(self.scale), Ok)
    }
    fn keeps_killed(&self) -> bool {
        self.demands.keep_killed
    }
    fn prepare(&mut self, dir: &Path) -> Result<(), ProofError> {
        std::fs::create_dir_all(dir).map_err(|e| ProofError::new(74, format!("{}: {e}", dir.display())))?;
        rundir::link_stream(&self.stream, dir)
    }
    fn draw(&mut self, seed: u64, kills: u32, life: u64, survivor: u64, timeline: &Timeline) -> (Plan, KillClass) {
        schedule::plan(seed, kills, life, survivor, timeline)
    }
    // @spec NC-GYM-CARD-PROOF-101
    fn append_tail(&mut self, dir: &Path, tail: &Tail) -> Result<(), ProofError> {
        let (egress, dlq) = tail_bytes(tail);
        append_garbage(dir, &egress, &dlq)
    }
    fn command(&mut self, life: &LifeArgs) -> Command {
        life.command(&self.binary)
    }
    fn epochs(&mut self, dir: &Path) -> Result<Epochs, ProofError> {
        Epochs::read(dir)
    }
    fn newest(&mut self, dir: &Path) -> Result<Option<SavepointHeader>, ProofError> {
        Ok(newest_header(dir))
    }
    fn survivor(&mut self, kill: &Kill, evidence: &Evidence, before: u64, timeline: &Timeline) -> Result<u64, ProofError> {
        schedule::predicted_survivor(kill, evidence, before, timeline)
    }
    fn with_finish(&self, plans: Vec<Plan>, rules_version: u32) -> Vec<Plan> {
        schedule::with_finish(plans, rules_version)
    }
    fn resolved(&self, plan: &Plan, evidence: Option<&Evidence>) -> Plan {
        schedule::resolved(plan, evidence)
    }
    // @spec NC-GYM-CARD-PROOF-700
    fn against_oracle(&mut self, reference: &Path) -> Result<Option<Checked>, ProofError> {
        if !self.demands.oracle {
            return Ok(None);
        }
        equals_oracle(assertion::ORACLE, reference).map(Some)
    }
    fn kill_list(&self, lives: &[LifeRecord]) -> String {
        schedule::kill_list(lives)
    }
    fn result(&mut self, dir: &Path, resume: &LifeLine, checked: Option<&Checks>) -> Result<RunResult, ProofError> {
        let Some((_, newest)) = image::newest(dir)? else { return Err(ProofError::new(65, format!("{}: no valid image", dir.display()))) };
        let export = image::export_bytes(&newest);
        let failed = |file: &str, e: std::io::Error| ProofError::new(74, format!("{}: {e}", dir.join(file).display()));
        std::fs::write(dir.join(rundir::EXPORT), &export).map_err(|e| failed(rundir::EXPORT, e))?;
        let read = |file: &str| std::fs::read(dir.join(file)).map_err(|e| failed(file, e));
        let resume = ResumePoint { resumed: resume.epoch_id > 0, epoch: resume.epoch_id, first_record: resume.ingress };
        let input = SummaryInput {
            barriers: self.barriers,
            resume,
            checked: checked.map(|checks| checks.len() as u64),
            skipped: checked.map_or_else(Vec::new, evaluated_less),
            kept: None,
        };
        Ok(RunResult { digest: digest(&read(files::EGRESS)?, &read(files::DLQ)?, &export), text: summary(dir, &input)? })
    }
}
