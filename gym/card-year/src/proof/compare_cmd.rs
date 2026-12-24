// lane: proof-compare
//! `card-year compare`, and a run directory as the subject of a comparison (`proof-design.md` §2, §9.2).

use super::args::{CompareArgs, EpochSelection};
use super::compare::Comparison;
use super::{CommandEnd, ProofError};
use std::io::Write;
use std::path::Path;

/// Compares a finished run directory with the oracle; makes missing images in a scratch directory (§9.2;
/// PROOF-222, PROOF-475). Takes no `command.lock`. The suites call it.
pub fn compare_dir(dir: &Path, epochs: &EpochSelection) -> Result<Comparison, ProofError> {
    let _ = (dir, epochs);
    todo!()
}

/// `card-year compare` (PROOF-216 to PROOF-229).
pub fn compare(args: &CompareArgs, out: &mut dyn Write) -> Result<CommandEnd, ProofError> {
    let _ = (args, out);
    todo!()
}

/// What a comparison means for the exit code: a difference is a failed check, an epoch the run did not commit
/// or a comparison of nothing is something that could not be done (§2; PROOF-224, PROOF-471).
pub fn command_end(comparison: &Comparison) -> CommandEnd {
    let _ = comparison;
    todo!()
}

#[cfg(test)]
mod tests;
