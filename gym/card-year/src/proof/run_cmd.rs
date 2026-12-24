// lane: proof-core
//! `card-year run` without a kill (`proof-design.md` §2.2, §2.3). With `--kill-seed` or `--kill-at`, step 1
//! is done here and `parent::kill_run` does the rest.

use super::args::{EpochSelection, RunArgs, WorldChoice};
use super::epochs::{EpochLine, Epochs};
use super::predict::{Barrier, Prediction};
use super::probe::ProbeOptions;
use super::rundir::DirOps;
use super::{CommandEnd, ProofError};
use crate::run::{Expected, Options, Outcome, ResumePoint, Verdict};
use crate::world::Manifest;
use nanocrick::{NcError, RunReport};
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

/// Refuses a directory without a manifest that holds a savepoint image or an `epoch` line, with
/// `CARD-E-STREAM-LOST` (§2.2, step 1; PROOF-484). A directory with a manifest passes.
pub fn guard_stream(dir: &Path) -> Result<(), ProofError> {
    let _ = dir;
    todo!()
}

/// The guard of §2.2, step 2: refuses an `epochs.tsv` that does not begin with `format 1`, with
/// `CARD-E-EVIDENCE`, and one with an `epoch` line beside no savepoint image, with `CARD-E-IMAGES-LOST`
/// (PROOF-023, PROOF-055, PROOF-056). Changes nothing.
pub fn guard_images(dir: &Path) -> Result<(), ProofError> {
    let _ = dir;
    todo!()
}

/// Whether the flags ask for the stream of the manifest: parameters, kind and mutation lines. Otherwise
/// `CARD-E-STREAM-DIFFERS` (§2.2, step 1; PROOF-047, PROOF-048).
pub fn check_choice(world: &WorldChoice, manifest: &Manifest) -> Result<(), ProofError> {
    let _ = (world, manifest);
    todo!()
}

/// `--fresh` up to the call of `start`: `lock_dir`, `check_inputs`, [`check_choice`], the epochs to keep, the
/// removals and the sync under the `DirLock`, which is dropped on return (§2.3; PROOF-058 to PROOF-060, PROOF-422,
/// PROOF-429 to PROOF-431, PROOF-541).
pub fn start_over(dir: &Path, options: &Options, world: &WorldChoice, keep: Option<&EpochSelection>, ops: &mut dyn DirOps) -> Result<Manifest, ProofError> {
    let _ = (dir, options, world, keep, ops);
    todo!()
}

/// The number of barriers a manifest promises: its `records_checkpoint` for a well-formed stream and for one
/// edited with the counts of a well-formed base, else `None` (§2.2; PROOF-051, PROOF-052, PROOF-067).
pub fn promised_barriers(manifest: &Manifest) -> Option<u64> {
    let _ = manifest;
    todo!()
}

/// An error of `start` as `run` reports it: unchanged, but for `CARD-E-IMAGE-UNTAGGED`, whose message also names
/// `card-year run --fresh` (§2.3; PROOF-057).
pub fn explain(error: NcError) -> ProofError {
    let _ = error;
    todo!()
}

/// The failed end checks of a verdict, one text each with the value required and the value found (PROOF-054, PROOF-421).
pub fn verdict_failures(verdict: &Verdict) -> Vec<String> {
    let _ = verdict;
    todo!()
}

/// The epoch ids `--keep-images` selects, ascending; 64 for one that is not in the barrier list (PROOF-030, PROOF-031, PROOF-422).
pub fn select_images(selection: &EpochSelection, barriers: &[Barrier]) -> Result<Vec<u64>, ProofError> {
    let _ = (selection, barriers);
    todo!()
}

/// How many of the selected epochs have a file in `images/` (PROOF-424, PROOF-425).
pub fn kept_images(dir: &Path, selected: &[u64]) -> u64 {
    let _ = (dir, selected);
    todo!()
}

/// What the checks of §2.2, step 4, compare.
#[derive(Clone, Debug)]
pub struct Findings<'a> {
    /// The barrier list.
    pub barriers: &'a [Barrier],
    /// [`promised_barriers`] of the manifest.
    pub promised: Option<u64>,
    /// Where the run began.
    pub resume: ResumePoint,
    /// The engine's report.
    pub report: &'a RunReport,
    /// The epochs the probe saw committed, in order.
    pub committed: &'a [EpochLine],
    /// Egress and DLQ record offsets of the export header; `None` when no image is valid.
    pub export: Option<(u64, u64)>,
    /// Records in the egress and DLQ files.
    pub sinks: (u64, u64),
    /// `epochs.tsv` after the run.
    pub epochs: &'a Epochs,
}

/// The checks of §2.2, step 4: one text for each that failed (PROOF-066 to PROOF-070).
pub fn check_findings(findings: &Findings) -> Vec<String> {
    let _ = findings;
    todo!()
}
