// lane: run-start
//! `start`, the only way a run directory is run (`engine-design.md` §5.4, §5.5).

use super::{Expected, Options, Outcome, Wrappers};
use nanocrick::NcError;
use std::path::Path;

mod resume;
#[cfg(test)]
mod tests;

/// Starts or resumes the run of `dir`: lock, start checks, the caller's wrappers, `assemble`, sinks, the
/// run, the end checks (§5.4, §5.5; RUN-020 to RUN-047, RUN-063 to RUN-096, RUN-101 to RUN-133). A failed
/// end check is a verdict in the outcome, never an error.
pub fn start<W: Wrappers>(
    dir: &Path,
    options: &Options,
    expected: &Expected,
    wrappers: &mut W,
) -> Result<Outcome, NcError> {
    let _ = (dir, options, expected, wrappers);
    todo!()
}

/// Step 8: with a valid image, both sinks must exist (RUN-112).
fn check_sinks(dir: &Path) -> Result<(), NcError> {
    let _ = dir;
    todo!()
}
