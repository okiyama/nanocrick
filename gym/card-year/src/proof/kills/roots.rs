// lane: proof-kill
//! The `epoch` lines of a killed run against the oracle at every barrier (`proof-design.md` §5.5, *Every barrier of a killed run*).

use super::super::parent::Checked;
use super::super::ProofError;
use std::path::Path;

/// Each `epoch` line has the oracle's root and offsets.
pub(crate) const EVERY_BARRIER: &str = "every epoch line equals the oracle";

/// The `state_root` of a slot region, from the text of the state leaf.
pub(crate) fn state_root(_slots: &[u8]) -> [u8; 32] {
    todo!()
}

/// Holds the `epoch` lines of a run directory against the oracle at every barrier of its stream.
pub(crate) fn every_barrier(_dir: &Path) -> Result<Checked, ProofError> {
    todo!()
}
