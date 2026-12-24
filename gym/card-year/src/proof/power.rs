// lane: proof-sim
//! The in-memory file system that forgets unsynced writes, and its sweep (`proof-design.md` §6.4).

use super::{ProofError, SuiteContext, SuiteReport};

/// `attack power` (PROOF-342 to PROOF-358, PROOF-509 to PROOF-514).
pub fn power(context: &SuiteContext) -> Result<SuiteReport, ProofError> {
    let _ = context;
    todo!()
}
