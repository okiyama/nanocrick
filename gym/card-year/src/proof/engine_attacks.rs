// lane: proof-attacks
//! Attacks N1 to N12, which need no payment rule (`proof-design.md` §10).

use super::{ProofError, SuiteContext, SuiteReport};

/// `attack engine` (PROOF-301 to PROOF-341, PROOF-495 to PROOF-508).
pub fn engine(context: &SuiteContext) -> Result<SuiteReport, ProofError> {
    let _ = context;
    todo!()
}
