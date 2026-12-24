// lane: proof-matrix
//! The topology matrix (`proof-design.md` §7).

use super::{CommandEnd, ProofError, SuiteContext, SuiteReport};
use std::io::Write;

/// `attack matrix` (PROOF-165 to PROOF-173).
pub fn matrix(context: &SuiteContext) -> Result<SuiteReport, ProofError> {
    let _ = context;
    todo!()
}

/// `attack matrix --write-golden`: refuses unless all cells and the oracle agree (§3, *Goldens*).
pub fn write_golden(out: &mut dyn Write) -> Result<CommandEnd, ProofError> {
    let _ = out;
    todo!()
}
