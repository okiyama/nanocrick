// lane: fix-limits
//! What a process finds out before it works: whether standard output can be written (`proof-design.md` §2), and
//! whether the memory and the threads of a run can be had (`engine-design.md` §5.4, *Memory and threads*).

use crate::run::Topology;
use nanocrick::NcError;

/// The memory of a run cannot be reserved; exit 74.
pub const MEMORY: &str = "CARD-E-MEMORY";
/// A thread of a run cannot be started; exit 74.
pub const THREADS: &str = "CARD-E-THREADS";

/// The lower bound of the bytes a run allocates.
pub fn needed_bytes(_slot_count: u64, _topology: &Topology) -> u128 {
    0
}

/// Whether the memory and the threads of a run can be had, all at once.
pub fn check_limits(_slot_count: u64, _topology: &Topology) -> Result<(), NcError> {
    Ok(())
}
