// lane: proof-measure
//! The order of the runs, their digests and the end of the command (`proof-design.md` §12.3).

use super::gate::Machine;
use super::platform::Platform;
use super::samples::Values;
use crate::proof::args::MeasureArgs;
use crate::proof::{CommandEnd, ProofError};
use std::io::Write;

/// The kinds of timed run. One run of a kind feeds every table that names it.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub enum Timed {
    /// A process of `card-year run`: P1, P5.
    Whole,
    /// In memory at batch size 1: P2(a).
    WithoutFiles,
    /// Files, batch size 1: P2(b).
    BatchOfOne,
    /// Files, default batch: P2(b), P3.
    DefaultBatch,
    /// A process that recovers a killed directory: P4.
    Recovery,
}

/// One timed run.
#[derive(Clone, Debug)]
pub struct Sample {
    /// The digest it ended with.
    pub digest: [u8; 32],
    /// Its numbers.
    pub values: Values,
}

/// The stream the runs are made over.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct StreamFacts {
    /// Its name.
    pub name: String,
    /// Authorizations, approved and declined.
    pub authorizations: u64,
    /// Records.
    pub records: u64,
}

/// What makes the runs. The command uses real ones; the tests a script.
pub trait Bench: Machine {
    /// Makes the stream, or finds it. Nothing is timed.
    fn stream(&mut self) -> Result<StreamFacts, ProofError>;
    /// Runs the stream untimed and returns the digest (PROOF-383).
    fn untimed(&mut self) -> Result<[u8; 32], ProofError>;
    /// Makes one timed run.
    fn timed(&mut self, kind: Timed) -> Result<Sample, ProofError>;
    /// The platform lines.
    fn platform(&mut self) -> Result<Platform, ProofError>;
    /// Writes the section into `--results`.
    fn write(&mut self, section: &str) -> Result<(), ProofError>;
}

/// The whole command over a bench: usage, lock, the untimed run, the timed runs, the section (PROOF-383 to PROOF-387,
/// PROOF-520). Any end but a pass leaves `--results` alone.
pub fn run(args: &MeasureArgs, bench: &mut dyn Bench, out: &mut dyn Write) -> Result<CommandEnd, ProofError> {
    let _ = (args, bench, out);
    todo!()
}

/// The command line with every flag given (PROOF-399).
pub fn command_line(args: &MeasureArgs) -> String {
    let _ = args;
    todo!()
}
