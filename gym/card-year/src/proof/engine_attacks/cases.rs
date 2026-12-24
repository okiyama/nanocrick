// lane: proof-attacks
//! The cases of the engine attacks (`proof-design.md` §10). The same at every scale (§3).

use super::super::ProofError;
use super::judge::Check;
use super::sides::Sides;
use std::path::Path;

/// One case.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Case {
    /// The id `--case` takes.
    pub id: &'static str,
    /// The row of §10, `N1` to `N12`.
    pub attack: &'static str,
    /// Whether it needs processes of its own (N11).
    pub processes: bool,
    /// Its assertions, each with the least number of evaluations.
    pub assertions: &'static [(&'static str, u64)],
}

/// Every case, in the order they run.
pub const CASES: &[Case] = &[];

/// Runs one case without processes of its own, in directories it makes below `scratch`. An error is a case that
/// could not be made, never a pass.
pub fn run(id: &str, sides: &mut dyn Sides, scratch: &Path) -> Result<Vec<Check>, ProofError> {
    let _ = (id, sides, scratch);
    todo!()
}
