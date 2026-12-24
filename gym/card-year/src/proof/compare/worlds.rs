// lane: proof-compare
//! The world sets `slice` and `year` against the oracle at every barrier (`proof-design.md` §9.2): two runs in memory,
//! the second of which hands over its images one at a time.

use super::handover::Tap;
use super::{Comparison, OracleCase};
use crate::proof::image::Image;
use crate::proof::{ProofError, Scale};
use crate::run::{assemble, Options, Seams};
use crate::world::{Manifest, WorldParams};
use nanocrick::{NcError, Pipeline, WireRecord};
use nc_dst::scenario::BASE;
use nc_dst::{SimSink, SimSource, SimStorage};
use std::path::Path;
use std::sync::Arc;

/// One of the two runs of a case.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Which {
    /// The run whose outputs and headers are compared.
    First,
    /// The run whose images are compared.
    Second,
}

impl Which {
    /// The word in reports.
    pub const fn name(self) -> &'static str {
        match self {
            Which::First => "first",
            Which::Second => "second",
        }
    }
}

/// The seams of a run in memory.
pub(crate) type WorldSeams = Seams<SimSource, SimSink, SimSink, Tap<SimStorage>>;

/// How the pipeline of a run is put together; a seam, so that a test can give the comparison a defective one.
pub(crate) trait Assembly: Sync {
    /// The pipeline over the seams.
    fn assemble(&self, which: Which, manifest: &Manifest, seams: WorldSeams) -> Result<Pipeline, NcError>;
}

/// The pipeline of the card year, in the default topology.
pub(crate) struct CardYearPipeline;

impl Assembly for CardYearPipeline {
    fn assemble(&self, _: Which, manifest: &Manifest, seams: WorldSeams) -> Result<Pipeline, NcError> {
        assemble(manifest, &Options::default(), Path::new(BASE), seams, Ok)
    }
}

/// The cases over world sets and over further seeds that a scale adds to those of the fixtures; the longest come first.
pub fn world_cases(scale: Scale) -> Vec<OracleCase> {
    todo!("{scale:?}")
}

/// The savepoints a case has to compare: those of its world set, `None` for a case that keeps its images.
pub fn required_savepoints(case: &OracleCase) -> Option<u64> {
    todo!("{case:?}")
}

/// Makes the stream of the parameters in `dir` and compares it with [`compare_world`].
pub(crate) fn run_world(params: &WorldParams, dir: &Path, required: u64, assembly: &dyn Assembly) -> Result<(Comparison, String), ProofError> {
    let _ = (params, dir, required, assembly);
    todo!()
}

/// Runs the pipeline twice over the stream and compares every barrier and both outputs with the oracle; the comparison
/// and its report.
pub(crate) fn compare_world(
    manifest: &Manifest,
    ingress: &Arc<[WireRecord]>,
    required: u64,
    assembly: &dyn Assembly,
) -> Result<(Comparison, String), ProofError> {
    let _ = (manifest, ingress, required, assembly);
    todo!()
}

/// The second run, on a thread of its own. It stands still from the close of a commit until the next image is asked for.
pub(crate) struct SecondRun;

impl SecondRun {
    /// Starts the run.
    pub(crate) fn start<'scope, 'env: 'scope>(
        scope: &'scope std::thread::Scope<'scope, 'env>,
        manifest: &'env Manifest,
        ingress: &Arc<[WireRecord]>,
        assembly: &'env dyn Assembly,
    ) -> SecondRun {
        let _ = (scope, manifest, ingress, assembly);
        todo!()
    }
    /// Lets the run go on to its next commit and gives that image with its epoch, `None` when the run has ended.
    pub(crate) fn next(&mut self) -> Option<(u64, Result<Image, String>)> {
        todo!()
    }
    /// Commits that have closed so far.
    pub(crate) fn closed(&self) -> u64 {
        todo!()
    }
}

#[cfg(test)]
mod tests;
