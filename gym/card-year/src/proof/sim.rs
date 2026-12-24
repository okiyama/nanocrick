// lane: proof-sim
//! The runner over `SimWorld`, and the sweeps of storage faults, bit flips and stalls (`proof-design.md` §6,
//! §6.1 to §6.3, §6.5).

use super::{ProofError, SuiteContext, SuiteReport};

/// `attack sim` (PROOF-269 to PROOF-300, PROOF-486 to PROOF-494).
pub fn sim(context: &SuiteContext) -> Result<SuiteReport, ProofError> {
    let _ = context;
    todo!()
}
