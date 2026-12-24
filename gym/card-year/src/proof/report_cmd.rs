// lane: proof-core
//! `card-year report` (`proof-design.md` §2).

use super::args::ReportArgs;
use super::{CommandEnd, ProofError};
use std::io::Write;

/// Renders statements, decisions or the summary counts of an image (PROOF-010 to PROOF-012).
pub fn report(args: &ReportArgs, out: &mut dyn Write) -> Result<CommandEnd, ProofError> {
    let _ = (args, out);
    todo!()
}
