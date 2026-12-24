// lane: proof-evidence
//! The two evidence files, `BREAKS.md` and `RESULTS.md` (`proof-design.md` §12.1, §12.2).

use super::{ProofError, SuiteReport};
use std::path::Path;

/// `RESULTS.md`, from the workspace root.
pub const RESULTS: &str = "gym/card-year/RESULTS.md";
/// `BREAKS.md`, from the workspace root.
pub const BREAKS: &str = "gym/card-year/BREAKS.md";

/// Appends the row of one suite to *Attack runs*, making the file or the section when it is missing (§12.2;
/// `attack --record`).
pub fn record_attack(results: &Path, report: &SuiteReport) -> Result<(), ProofError> {
    let _ = (results, report);
    todo!()
}

/// Rewrites the section *Measurements* and keeps the rest of the file (§12.2; `measure`).
pub fn write_measurements(results: &Path, section: &str) -> Result<(), ProofError> {
    let _ = (results, section);
    todo!()
}

/// The ids listed under *Surviving mutants* (§11.2, §12.1).
pub fn surviving_mutants(breaks: &Path) -> Result<Vec<String>, ProofError> {
    let _ = breaks;
    todo!()
}
