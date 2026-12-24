// lane: proof-errors
//! Storage and sinks that answer a call with an error while the process lives on (`proof-design.md` §6.6).
//!
//! [`files`] is the storage in memory, [`cases`] plans, [`judge`] holds the requirements as functions of plain values,
//! [`real`] reaches the real adapters, [`unsynced`] holds the two ways into B-072.

pub mod cases;
pub mod files;
pub mod judge;
pub mod real;
pub mod unsynced;

use super::memory::MemoryRun;
use super::sim::runner::{Ending, SweepStream};
use super::sim::tally::{CaseResult, Plan};
use super::{ProofError, SuiteContext, SuiteReport};
use cases::{ErrorCase, Reference};
use files::Files;
use nanocrick::savepoint::Storage;
use nanocrick::Sink;
use std::time::Duration;

/// One run to make.
#[derive(Clone, Copy, Debug)]
pub struct Order {
    pub partition: &'static [usize],
    /// Stop at this epoch id.
    pub stop_at: Option<u64>,
    /// The time limit.
    pub limit: Duration,
}

/// How a run ended and where its source was last positioned.
#[derive(Clone, Debug)]
pub struct Ran {
    pub ending: Ending,
    pub last_seek: Option<u64>,
}

/// A program that runs a stream over files. The suite attacks [`Engine`]; its tests hand it programs with a defect.
pub trait Subject: Sync {
    /// Starts or resumes the stream.
    fn run(&self, files: &Files, stream: &SweepStream, order: &Order) -> Ran;
}

/// The assembled pipeline, with what `start` does through the storage before it.
#[derive(Clone, Copy, Debug)]
pub struct Engine;

impl Subject for Engine {
    fn run(&self, files: &Files, stream: &SweepStream, order: &Order) -> Ran {
        launch(stream, order, files.storage(), files.egress(), files.dlq())
    }
}

/// Runs the pipeline over the given seams: the look at the images, the creation of the sinks, then the run.
pub fn launch<St, E, D>(_stream: &SweepStream, _order: &Order, _storage: St, _egress: E, _dlq: D) -> Ran
where
    St: Storage + Send + 'static,
    E: Sink + 'static,
    D: Sink + 'static,
{
    todo!()
}

/// The run that meets the error and the one after it.
#[derive(Clone, Copy)]
pub struct Programs<'a> {
    pub first: &'a dyn Subject,
    pub next: &'a dyn Subject,
}

/// What an error led to.
#[derive(Clone, Debug)]
pub struct ErrorOutcome {
    /// The case; its faults are its two splits.
    pub result: CaseResult,
    /// The valid images the failed run left.
    pub images: u64,
}

/// Injects the error of a case, judges the run that met it and the next one. A case that panics has failed.
pub fn run_case(_stream: &SweepStream, _reference: &Reference, _case: &ErrorCase, _programs: Programs<'_>, _limit: Duration) -> ErrorOutcome {
    todo!()
}

/// Compares the run without errors of a stream with the oracle, and with the reference its cases are compared with.
/// `run` must have kept its images.
pub fn run_oracle_case(_stream: &SweepStream, _reference: &Reference, _run: MemoryRun) -> CaseResult {
    todo!()
}

/// Why the suite fails apart from its cases.
pub fn suite_failures(_results: &[CaseResult], _references: &[(String, Reference)], _payments: &[usize], _plan: &Plan) -> Vec<String> {
    todo!()
}

/// `attack errors` (PROOF-935 to PROOF-954, PROOF-1110 to PROOF-1119).
pub fn errors(_context: &SuiteContext) -> Result<SuiteReport, ProofError> {
    todo!()
}
