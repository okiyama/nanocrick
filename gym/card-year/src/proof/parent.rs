// lane: proof-kill
//! The parent of a kill run: launches lives, checks every kill, compares with the reference
//! (`proof-design.md` §5.1, §5.5).

use super::args::{KillChoice, RunArgs};
use super::epochs::{EpochLine, Epochs, LifeLine};
use super::life::{Evidence, LifeArgs};
use super::plan::{Kill, KillClass, Plan, Tail};
use super::predict::Barrier;
use super::schedule::{CommitKind, Timeline};
use super::{CommandEnd, ProofError, Scale};
use nanocrick::SavepointHeader;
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
    /// The scale, which sets the time limit of a life; `None` for the command (§5.1).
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
    /// For each life, the DLQ offset committed when it was killed, from the reference's line for the last epoch its
    /// evidence knows (PROOF-149).
    pub committed_dlq: Vec<u64>,
    /// Kills planned; those that landed are the lives with evidence.
    pub planned: u32,
    /// The text of the finishing life, empty when the run did not finish.
    pub summary: String,
    /// Assertion name, evaluations and failures of every check of §5.5.
    pub assertions: Vec<(&'static str, u64, u64)>,
    /// Epoch ids whose invariants some life in `killed/` checked, ascending and each once (PROOF-196).
    // FORK: the design does not say how a life that was killed tells what it checked; here by a line on its stderr.
    pub checked: Vec<u64>,
    /// Failed checks and what could not be done.
    pub end: CommandEnd,
}

impl KillRun {
    /// The kill list (§5.4).
    pub fn kill_list(&self) -> String {
        todo!()
    }
}

/// Makes a kill run: reference, lives, checks, comparison (§5.1, §5.5; PROOF-102 to PROOF-137).
pub fn kill_run(spec: &KillRunSpec) -> Result<KillRun, ProofError> {
    let _ = spec;
    todo!()
}

/// `card-year run --kill-seed` and `--kill-at` on a directory whose stream exists and whose `command.lock`
/// the caller holds; prints and writes the kill run's `digest.txt` (§5.1).
pub fn command(args: &RunArgs, dir: &Path, out: &mut dyn Write) -> Result<CommandEnd, ProofError> {
    let _ = (args, dir, out);
    todo!()
}

/// Checks 2 and 3 of §5.5 on a run directory: the survivor on disk is the epoch id `survivor`, and its header
/// agrees with the reference's line. Returns the failed checks. Shared with the suites `barriers` and `external`.
pub fn check_survivor(dir: &Path, reference: &Epochs, survivor: u64) -> Result<Vec<String>, ProofError> {
    let _ = (dir, reference, survivor);
    todo!()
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

/// How a life's process ended.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum Ended {
    /// By this signal.
    Signal(i32),
    /// With this exit code.
    Exit(i32),
    /// It was killed at its time limit.
    TimedOut,
}

/// Runs a life in its own process group and returns how it ended, with its stderr (PROOF-115).
pub(crate) fn run_life(command: &mut Command, limit: Duration) -> Result<(Ended, String), ProofError> {
    let _ = (command, limit);
    todo!()
}

/// Check 1 of §5.5: `Err` is why the kill did not land (PROOF-127, PROOF-128). `before` is the predicted survivor
/// of the life before, a position in the barrier list: the epoch that a `restore` kill has to name, since the
/// evidence of the phase `restore` gives epoch 0.
pub(crate) fn check_landed(kill: &Kill, ended: Ended, evidence: Option<&Evidence>, before: u64, barriers: &[Barrier]) -> Result<(), String> {
    let _ = (kill, ended, evidence, before, barriers);
    todo!()
}

/// Checks 2 and 3: what is on disk against the predicted survivor, a position in the barrier list (PROOF-130 to
/// PROOF-133). `image_files`: whether `sp.a` or `sp.b` exists.
pub(crate) fn check_disk(
    newest: Option<&SavepointHeader>,
    image_files: bool,
    survivor: u64,
    barriers: &[Barrier],
    reference: &Epochs,
) -> Vec<Checked> {
    let _ = (newest, image_files, survivor, barriers, reference);
    todo!()
}

/// Checks 4 and 5 on the life that followed a kill: its `life` line and its first `closed` line, where it wrote
/// them (PROOF-134, PROOF-135).
pub(crate) fn check_next_life(survivor: u64, barriers: &[Barrier], line: Option<&LifeLine>, first_closed: Option<&EpochLine>) -> Vec<Checked> {
    let _ = (survivor, barriers, line, first_closed);
    todo!()
}

/// Whether both files have lines for the same epochs of the barrier list, with equal offsets and roots (PROOF-111).
pub(crate) fn check_epochs(reference: &Epochs, killed: &Epochs, barriers: &[Barrier]) -> Checked {
    let _ = (reference, killed, barriers);
    todo!()
}

/// PROOF-137; `None` when no survivor was at least 1.
pub(crate) fn check_resumed(lives: &[LifeRecord]) -> Option<Checked> {
    let _ = lives;
    todo!()
}

/// What the parent has to know of a stream.
#[derive(Clone, Debug, Default)]
pub(crate) struct StreamFacts {
    /// The barrier list.
    pub barriers: Vec<Barrier>,
    /// Positions of the accepted TICKs.
    pub ticks: Vec<u64>,
    /// Records of the ingress.
    pub records: u64,
}

/// Positions of the TICKs of an ingress file that pass host validation, ascending, and the number of its records.
/// These are the targets of a `tick` kill (PROOF-094).
pub(crate) fn accepted_ticks(ingress: &Path) -> Result<(Vec<u64>, u64), ProofError> {
    let _ = ingress;
    todo!()
}

/// Appends these bytes to `egress.bin` and `dlq.bin` of a run directory, and creates a file that is not there
/// (PROOF-101).
pub(crate) fn append_garbage(dir: &Path, egress: &[u8], dlq: &[u8]) -> Result<(), ProofError> {
    let _ = (dir, egress, dlq);
    todo!()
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
    /// The time limit of a life.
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
    fn with_finish(&self, plans: Vec<Plan>) -> Vec<Plan>;
    /// A plan as it turned out: `schedule::resolved`.
    fn resolved(&self, plan: &Plan, evidence: Option<&Evidence>) -> Plan;
    /// The kill list: `schedule::kill_list`.
    fn kill_list(&self, lives: &[LifeRecord]) -> String;
    /// Digest and text of a run directory whose last life has ended.
    fn result(&mut self, dir: &Path) -> Result<RunResult, ProofError>;
}

/// [`kill_run`] on any subject.
pub(crate) fn drive(spec: &KillRunSpec, subject: &mut dyn Subject) -> Result<KillRun, ProofError> {
    let _ = (spec, subject);
    todo!()
}
