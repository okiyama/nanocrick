// lane: run-start
//! The start checks 2 to 6 as a function of their own (`engine-design.md` §5.1, §5.4).

use super::Options;
use crate::world::Manifest;
use nanocrick::NcError;
use std::io::{Read, Seek};
use std::path::Path;

#[cfg(test)]
mod tests;

/// Steps 2 to 6 of §5.4: the options, the two input files, the manifest and the stream. Takes no
/// lock, creates and changes nothing, starts nothing. Returns the parsed manifest. `start` performs
/// its steps 2 to 6 by these same checks.
pub fn check_inputs(dir: &Path, options: &Options) -> Result<Manifest, NcError> {
    let _ = (dir, options);
    todo!()
}

/// The part of step 4 that the world leaf's reader leaves to a program: the rules version, then the lines
/// `statements_per_account` and `slot_count` against the values derived from the parameters
/// (RUN-036, RUN-038).
fn check_lines(manifest: &Manifest, statements: u32, slot_count: u64) -> Result<(), NcError> {
    let _ = (manifest, statements, slot_count);
    todo!()
}

/// Steps 5 and 6 on the opened stream: length, SHA-256, whole records, the last two status flags
/// (RUN-039 to RUN-042, RUN-107).
fn check_stream<R: Read + Seek>(ingress: &mut R, manifest: &Manifest) -> Result<(), NcError> {
    let _ = (ingress, manifest);
    todo!()
}
