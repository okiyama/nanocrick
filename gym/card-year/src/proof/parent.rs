// lane: proof-kill
//! The parent of a kill run: launches lives, checks every kill, compares with the reference
//! (`proof-design.md` §5.1, §5.5).

use super::args::{KillChoice, RunArgs};
use super::life::Evidence;
use super::plan::{KillClass, Plan};
use super::schedule::CommitKind;
use super::{CommandEnd, ProofError, Scale};
use std::io::Write;
use std::path::{Path, PathBuf};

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
    /// The record the life resumed at.
    pub resumed_at: u64,
}

/// What a kill run found (§5.5).
#[derive(Clone, Debug)]
pub struct KillRun {
    /// The lives, the finishing one last.
    pub lives: Vec<LifeRecord>,
    /// Kills planned; those that landed are the lives with evidence.
    pub planned: u32,
    /// The text of the finishing life, empty when the run did not finish.
    pub summary: String,
    /// Assertion name, evaluations and failures of every check of §5.5.
    pub assertions: Vec<(&'static str, u64, u64)>,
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
pub fn check_survivor(dir: &Path, reference: &super::epochs::Epochs, survivor: u64) -> Result<Vec<String>, ProofError> {
    let _ = (dir, reference, survivor);
    todo!()
}
