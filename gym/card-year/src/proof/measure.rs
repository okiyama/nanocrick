// lane: proof-evidence
//! Measurements P1 to P6 (`proof-design.md` §12.3). The one module that reads the calendar date.

use super::args::MeasureArgs;
use super::{CommandEnd, ProofError};
use std::io::Write;

/// `card-year measure` (PROOF-383 to PROOF-397, PROOF-517 to PROOF-520).
pub fn measure(args: &MeasureArgs, out: &mut dyn Write) -> Result<CommandEnd, ProofError> {
    let _ = (args, out);
    todo!()
}

/// Today's date in UTC, an epoch day, for the rows of `RESULTS.md` (§12.2).
pub fn today() -> u32 {
    todo!()
}
