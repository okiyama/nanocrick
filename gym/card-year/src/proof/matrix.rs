// lane: proof-matrix
//! The topology matrix (`proof-design.md` §7).

use super::fixtures::Golden;
use super::{CommandEnd, ProofError, Scale, SuiteContext, SuiteReport};
use crate::run::Topology;
use std::io::Write;
use std::path::Path;

/// One cell of the matrix over one stream. `None` leaves the engine's default.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub struct Cell {
    /// Stage sizes.
    pub partition: &'static [usize],
    /// Records per batch.
    pub batch_size: Option<usize>,
    /// Records per ring.
    pub ring_capacity: Option<usize>,
    /// Ownership verification.
    pub verify_ownership: bool,
}

impl Cell {
    /// The topology to assemble.
    pub fn topology(&self) -> Topology {
        todo!()
    }
}

/// The partitions that also run as processes over real files (PROOF-173).
pub fn process_partitions() -> Vec<&'static [usize]> {
    todo!()
}

/// The cells of one stream at a scale (PROOF-165, PROOF-166).
pub fn cells(scale: Scale) -> Vec<Cell> {
    let _ = scale;
    todo!()
}

/// The streams of a scale (PROOF-170 to PROOF-172).
pub fn streams(scale: Scale) -> Vec<&'static str> {
    let _ = scale;
    todo!()
}

/// The failure of a stream over which another number of cells ran than its matrix has (PROOF-167).
pub fn wrong_cell_count(stream: &str, scale: Scale, ran: usize) -> Option<String> {
    let _ = (stream, scale, ran);
    todo!()
}

/// What the cells of a stream have to equal (§7, *Equality*).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Expectation {
    /// The committed goldens (PROOF-168).
    Committed,
    /// A separate run with the partition `3` and default settings, which is no cell (PROOF-169).
    SeparateRun,
}

/// The expectation of a stream.
pub fn expectation(stream: &str) -> Expectation {
    let _ = stream;
    todo!()
}

/// The names of the outputs of a cell that differ from the expected ones: `egress`, `dlq`, `export`, `digest` (PROOF-168, PROOF-169).
pub fn differing_outputs(expected: &Golden, found: &Golden) -> Vec<&'static str> {
    let _ = (expected, found);
    todo!()
}

/// The failures of a run over a stream with goldens. When the ingress differs, that is the one failure and
/// `outputs` is not asked for (PROOF-266).
pub fn golden_failures(golden: &Golden, ingress: &[u8; 32], outputs: impl FnOnce() -> Result<Golden, ProofError>) -> Result<Vec<String>, ProofError> {
    let _ = (golden, ingress, outputs);
    todo!()
}

/// `attack matrix` (PROOF-165 to PROOF-173). Its assertions are `cells-equal`, `processes-equal` and `cell-count`.
pub fn matrix(context: &SuiteContext) -> Result<SuiteReport, ProofError> {
    let _ = context;
    todo!()
}

/// What `--write-golden` found for one stream.
#[derive(Clone, Debug)]
pub struct Candidate {
    /// `golden` or `hostile`.
    pub name: &'static str,
    /// Every cell, with a name for the report.
    pub cells: Vec<(String, Golden)>,
    /// The oracle's first disagreement with the new outputs, `None` when it agrees at every barrier.
    pub disagreement: Option<String>,
}

/// Writes the goldens of all candidates below `fixtures`, or, when any cell of any of them differs from
/// another or the oracle disagrees, none (PROOF-267, PROOF-480, PROOF-481).
pub fn write_agreed(fixtures: &Path, candidates: &[Candidate], out: &mut dyn Write) -> Result<CommandEnd, ProofError> {
    let _ = (fixtures, candidates, out);
    todo!()
}

/// `attack matrix --write-golden`: refuses unless all cells and the oracle agree (§3, *Goldens*).
pub fn write_golden(out: &mut dyn Write) -> Result<CommandEnd, ProofError> {
    let _ = out;
    todo!()
}
