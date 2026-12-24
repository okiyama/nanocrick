// lane: proof-attacks
//! Attacks N1 to N12, which need no payment rule (`proof-design.md` §10).
//!
//! Each attack is made twice: raw, against the pipeline `assemble` builds, and guarded, against
//! `card-year run`. The two have verdicts of their own. A raw half fails when the engine no longer shows
//! the documented behaviour, because the entry in `BREAKS.md` is then stale.
//!
//! | Module | Holds |
//! |---|---|
//! | [`edit`] | the altered streams |
//! | [`sides`] | how a raw and a guarded run are made, and what each leaves |
//! | [`judge`] | the table of assertions, and the counts of how often each was evaluated |
//! | [`cases`] | the cases that run in one process |
//! | [`pair`] | two processes on one directory (N11) |

pub mod cases;
pub mod edit;
pub mod judge;
pub mod pair;
pub mod sides;

use super::{ProofError, SuiteContext, SuiteReport};

/// `attack engine` (PROOF-301 to PROOF-341, PROOF-495 to PROOF-508).
pub fn engine(context: &SuiteContext) -> Result<SuiteReport, ProofError> {
    let _ = context;
    todo!()
}
