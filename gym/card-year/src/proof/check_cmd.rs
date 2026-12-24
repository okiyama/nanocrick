// lane: proof-check
//! `card-year check` (`proof-design.md` §2, §8).

use super::args::CheckArgs;
use super::{CommandEnd, ProofError};
use std::io::Write;

/// Checks a run directory, or an image outside one (PROOF-182 to PROOF-189, PROOF-465, PROOF-466).
pub fn check(args: &CheckArgs, out: &mut dyn Write) -> Result<CommandEnd, ProofError> {
    let _ = (args, out);
    todo!()
}
