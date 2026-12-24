// lane: proof-kill
//! `card-year life`, the internal command that is one process of a kill run or of an attack, and the
//! evidence file of a kill (`proof-design.md` §2, §5.2).

use super::args::EpochSelection;
use super::plan::{Plan, PlanTopology};
use super::probe::ProbeOptions;
use super::{CommandEnd, ProofError};
use crate::run::Expected;
use std::path::{Path, PathBuf};
use std::process::Command;

#[cfg(test)]
mod tests;

/// What a life is told, as arguments of `card-year life`.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct LifeArgs {
    /// The run directory.
    pub dir: PathBuf,
    /// The life's number; `None` as for a plain run.
    pub life: Option<u64>,
    /// What to do, with which topology; its tail is the parent's affair.
    pub plan: Plan,
    /// The evidence file; needed when the plan holds a kill.
    pub evidence: Option<PathBuf>,
    /// `--pause-at`.
    pub pause_at: Option<u64>,
    /// `--stop-at-epoch`: prepares a directory for the suite `barriers` (§5.6).
    pub stop_at_epoch: Option<u64>,
    /// `--check-invariants`.
    pub check_invariants: bool,
    /// `--keep-images`.
    pub keep_images: Option<EpochSelection>,
    /// `--raw`: `assemble` with the probe and nothing else (§2, §10).
    pub raw: bool,
}

impl LifeArgs {
    /// The arguments after `life`.
    pub fn to_args(&self) -> Vec<String> {
        todo!()
    }
    /// Reads those arguments; `cli::parse` calls it.
    pub fn parse(args: &[String]) -> Result<LifeArgs, ProofError> {
        let _ = args;
        todo!()
    }
    /// The process to start.
    pub fn command(&self, binary: &Path) -> Command {
        let _ = binary;
        todo!()
    }
}

/// `card-year life`: carries the plan out. Takes no `command.lock`; returns the exit code (PROOF-018).
pub fn life(args: &LifeArgs) -> i32 {
    let _ = args;
    todo!()
}

/// The three ways a life runs its directory; a seam, so that what a life passes on can be tested alone.
pub(crate) trait Runner {
    /// Through `run_cmd::run_directory`.
    fn run_directory(&mut self, dir: &Path, topology: &PlanTopology, probe: ProbeOptions) -> Result<CommandEnd, ProofError>;
    /// Through `start` with the probe as wrappers.
    fn start(
        &mut self,
        dir: &Path,
        topology: &PlanTopology,
        stop_at_epoch: Option<u64>,
        expected: &Expected,
        probe: ProbeOptions,
    ) -> Result<CommandEnd, ProofError>;
    /// Through `assemble` with the probe and nothing else.
    fn raw(&mut self, dir: &Path, topology: &PlanTopology, stop_at_epoch: Option<u64>, probe: ProbeOptions) -> Result<CommandEnd, ProofError>;
}

/// Chooses how the life runs and with which probe (§2; PROOF-543, PROOF-544).
pub(crate) fn carry_out(args: &LifeArgs, runner: &mut dyn Runner) -> Result<CommandEnd, ProofError> {
    let _ = (args, runner);
    todo!()
}

/// `phase` of the evidence file (§5.2).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Phase {
    /// In a commit.
    Commit,
    /// In a restore.
    Restore,
    /// In a pull.
    Source,
    /// In an egress push.
    Egress,
    /// In a DLQ push.
    Dlq,
    /// At the return of the settlement handler.
    Tick,
    /// Past the end of a commit or restore.
    After,
}

/// `life-<j>.tsv`: what the probe observed at the kill, nothing copied from the plan (§5.2; PROOF-076 to PROOF-078).
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Evidence {
    /// `phase`.
    pub phase: Phase,
    /// `epoch`, an epoch id.
    pub epoch_id: u64,
    /// `ordinal`.
    pub ordinal: u64,
    /// `call`.
    pub call: String,
    /// `file`.
    pub file: String,
    /// `offset`, `length` and `written` of a write.
    pub write: Option<(u64, u64, u64)>,
    /// `calls`, for `after`.
    pub calls: Option<u64>,
}

impl Evidence {
    /// The text of the file.
    pub fn to_text(&self) -> String {
        todo!()
    }
    /// Reads the file; `Ok(None)` when it does not exist.
    pub fn read(path: &Path) -> Result<Option<Evidence>, ProofError> {
        let _ = path;
        todo!()
    }
}
