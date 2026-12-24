// lane: proof-core
//! `card-year export` (`proof-design.md` §2).

use super::{CommandEnd, ProofError};
use std::io::Write;
use std::path::Path;

/// Writes the export of the newest valid image of `dir` to `to`, or to `export.bin` (PROOF-009, PROOF-417, PROOF-418).
pub fn export(dir: &Path, to: Option<&Path>, out: &mut dyn Write) -> Result<CommandEnd, ProofError> {
    let _ = (dir, to, out);
    todo!()
}
