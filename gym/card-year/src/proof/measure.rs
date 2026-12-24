// lane: proof-measure
//! Measurements P1 to P6 (`proof-design.md` §12.3). The one module that reads the calendar date; every duration
//! comes from `probe::monotonic_raw_ns`.
//!
//! | File | Holds |
//! |---|---|
//! | `stats` | Percentiles, spreads and rates, in integers |
//! | `gate` | The lock, the load bound and the wait |
//! | `seams` | The timed source, the run without files |
//! | `samples` | From instants to durations, from durations to the numbers of one run |
//! | `section` | The tables and the text of the section *Measurements* |
//! | `platform` | What `/proc` says of the machine |
//! | `bench` | The order of the runs and the end of the command |
//! | `native` | The real runs, and the process that recovers |

use super::args::MeasureArgs;
use super::{CommandEnd, ProofError};
use std::io::Write;
use std::path::Path;

pub mod bench;
pub mod gate;
pub mod native;
pub mod platform;
pub mod samples;
pub mod seams;
pub mod section;
pub mod stats;
#[cfg(test)]
mod tests;

/// The stream of P1 to P5 (PROOF-517).
pub const STREAM: &str = "slice";

/// `card-year measure` (PROOF-383 to PROOF-397, PROOF-517 to PROOF-520).
pub fn measure(args: &MeasureArgs, out: &mut dyn Write) -> Result<CommandEnd, ProofError> {
    let _ = (args, out);
    todo!()
}

/// [`measure`] over another fixture, with the given `card-year` binary and scratch directory. The tests use it:
/// `slice` is too long for them.
pub fn measure_fixture(
    fixture: &str,
    binary: &Path,
    scratch: &Path,
    args: &MeasureArgs,
    out: &mut dyn Write,
) -> Result<CommandEnd, ProofError> {
    let _ = (fixture, binary, scratch, args, out);
    todo!()
}

/// Today's date in UTC, an epoch day, for the rows of `RESULTS.md` (§12.2).
pub fn today() -> u32 {
    todo!()
}
