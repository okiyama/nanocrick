// lane: proof-core
//! `card-year run` without a kill (`proof-design.md` §2.2, §2.3). With `--kill-seed` or `--kill-at`, step 1
//! is done here and `parent::kill_run` does the rest.

use super::args::RunArgs;
use super::epochs::EpochLine;
use super::predict::Prediction;
use super::probe::ProbeOptions;
use super::{CommandEnd, ProofError};
use crate::run::{Expected, Options, Outcome};
use crate::world::Manifest;
use std::io::Write;
use std::path::Path;

/// `card-year run` in every form (§2, §2.2; PROOF-046 to PROOF-070).
pub fn run(args: &RunArgs, out: &mut dyn Write) -> Result<CommandEnd, ProofError> {
    let _ = (args, out);
    todo!()
}

/// What `start` is told to expect (§2.2, step 3; PROOF-050 to PROOF-053). `prediction` is needed unless the stream is well formed.
pub fn expected(manifest: &Manifest, prediction: Option<&Prediction>) -> Result<Expected, ProofError> {
    let _ = (manifest, prediction);
    todo!()
}

/// A run directory after `start` returned an outcome.
#[derive(Clone, Debug)]
pub struct Finished {
    /// What `start` returned.
    pub outcome: Outcome,
    /// The epochs the probe saw committed, in order.
    pub committed: Vec<EpochLine>,
    /// Epoch ids whose invariants were checked.
    pub checked: Vec<u64>,
    /// Every failed check of §2.2, steps 3 and 4, and every violated invariant.
    pub end: CommandEnd,
}

/// Steps 2 to 4 of §2.2 on a directory that holds its stream: the guard, `start` with the probe, the checks.
/// `card-year run` and `card-year life` share it. It takes no `command.lock` and prints nothing (PROOF-018, PROOF-049).
pub fn run_directory(dir: &Path, options: &Options, probe: ProbeOptions) -> Result<Finished, ProofError> {
    let _ = (dir, options, probe);
    todo!()
}
