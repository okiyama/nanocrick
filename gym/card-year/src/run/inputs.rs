// lane: run-start
//! The start checks 2 to 6 as a function of their own (`engine-design.md` §5.1, §5.4).

use super::Options;
use crate::world::Manifest;
use nanocrick::NcError;
use std::path::Path;

/// Steps 2 to 6 of §5.4: the options, the two input files, the manifest and the stream. Takes no
/// lock, creates and changes nothing, starts nothing. Returns the parsed manifest. `start` performs
/// its steps 2 to 6 by these same checks.
pub fn check_inputs(dir: &Path, options: &Options) -> Result<Manifest, NcError> {
    let _ = (dir, options);
    todo!()
}
