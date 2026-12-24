// lane: proof-evidence
//! Kills from outside the process; not replayable (`proof-design.md` §5.7).

use super::{ProofError, SuiteContext, SuiteReport};

/// `attack external` (PROOF-359 to PROOF-369).
pub fn external(context: &SuiteContext) -> Result<SuiteReport, ProofError> {
    let _ = context;
    todo!()
}
