// lane: proof-sim
//! The runner over `SimWorld`, and the sweeps of storage faults, bit flips and stalls (`proof-design.md` §6,
//! §6.1 to §6.3, §6.5).
//!
//! [`runner`] runs one pipeline and notes what a judge needs, [`cases`] plans the cases of a scale from the run
//! without faults, [`judge`] holds the requirements as functions of plain values, [`tally`] counts.

pub mod cases;
pub mod judge;
pub mod runner;
pub mod tally;

use super::{ProofError, Scale, SuiteContext, SuiteReport};
use cases::{Case, Reference};
use runner::SweepStream;
use std::time::Duration;
use tally::CaseResult;

/// How a list of cases is worked through: `pool::run_cases`, or one after another in a test.
pub type Executor<C, R> = fn(Vec<C>, &(dyn Fn(C) -> R + Sync)) -> Vec<R>;

/// `attack sim` (PROOF-269 to PROOF-300, PROOF-486 to PROOF-494).
pub fn sim(context: &SuiteContext) -> Result<SuiteReport, ProofError> {
    let _ = context;
    todo!()
}

/// Runs one case in a world of its own and judges it. `limit` bounds each of its runs.
pub fn run_case(stream: &SweepStream, reference: &Reference, case: &Case, limit: Duration) -> CaseResult {
    let _ = (stream, reference, case, limit);
    todo!()
}

/// The sweep of crashes, torn writes and bit flips over one stream (§6.1, §6.2).
pub fn sweep_faults(stream: &SweepStream, reference: &Reference, scale: Scale, executor: Executor<Case, CaseResult>) -> Vec<CaseResult> {
    let _ = (stream, reference, scale, executor);
    todo!()
}

/// The stalls over one stream in the given partitions (§6.3).
pub fn sweep_stalls(stream: &SweepStream, reference: &Reference, partitions: &[&'static [usize]], executor: Executor<Case, CaseResult>) -> Vec<CaseResult> {
    let _ = (stream, reference, partitions, executor);
    todo!()
}

/// One row of the flip table through `card-year run` on real files (§6.2, last paragraph; PROOF-293, PROOF-492).
pub fn run_directory_case(context: &SuiteContext, stream: &SweepStream, reference: &Reference, row: cases::FlipRow) -> Result<CaseResult, ProofError> {
    let _ = (context, stream, reference, row);
    todo!()
}
