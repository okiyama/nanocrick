// lane: proof-matrix
//! The suite `determinism` (`proof-design.md` §11.1).

use super::epochs::Epochs;
use super::{ProofError, Scale, SuiteContext, SuiteReport};

/// The two files of a generated stream.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct StreamFiles {
    /// `ingress.bin`.
    pub ingress: Vec<u8>,
    /// `ingress.manifest`.
    pub manifest: Vec<u8>,
}

/// What one process left.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ProcessRun {
    /// The digest.
    pub digest: [u8; 32],
    /// `epochs.tsv`.
    pub epochs: Epochs,
}

/// The streams run in two processes at a scale (PROOF-239 to PROOF-241).
pub fn streams(scale: Scale) -> Vec<&'static str> {
    let _ = scale;
    todo!()
}

/// Whether one set of parameters gave the same two files twice; the error names the file and the first byte that differs (PROOF-237).
pub fn same_stream(first: &StreamFiles, second: &StreamFiles) -> Result<(), String> {
    let _ = (first, second);
    todo!()
}

/// Whether two seeds gave different ingress files; a different manifest is not enough (PROOF-238).
pub fn different_ingress(first: &StreamFiles, second: &StreamFiles) -> Result<(), String> {
    let _ = (first, second);
    todo!()
}

/// Whether two processes left the same digest and the same `epoch` lines apart from the life (PROOF-239).
pub fn same_run(first: &ProcessRun, second: &ProcessRun) -> Result<(), String> {
    let _ = (first, second);
    todo!()
}

/// Whether two runs of one schedule gave byte-identical kill lists; two empty ones prove nothing and fail (PROOF-478).
pub fn same_kill_list(first: &[u8], second: &[u8]) -> Result<(), String> {
    let _ = (first, second);
    todo!()
}

/// `attack determinism` (PROOF-237 to PROOF-241, PROOF-478). Its assertions are `stream-repeats`,
/// `seeds-differ`, `runs-agree` and `kill-lists-agree`. The source scan is a test of [`super::scan`].
pub fn determinism(context: &SuiteContext) -> Result<SuiteReport, ProofError> {
    let _ = context;
    todo!()
}
