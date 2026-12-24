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

use super::args::{MeasureArgs, MeasuredWorld};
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

/// The parameter set of P1 to P5 (PROOF-517, PROOF-671).
// @spec NC-GYM-CARD-PROOF-517, NC-GYM-CARD-PROOF-671
pub fn stream_of(args: &MeasureArgs) -> &'static str {
    args.world.unwrap_or(MeasuredWorld::Slice).name()
}
/// Where the stream and the run directories are, from the current directory.
const SCRATCH: &str = "target/card-year/measure";

/// `card-year measure` (PROOF-383 to PROOF-397, PROOF-517 to PROOF-520).
pub fn measure(args: &MeasureArgs, out: &mut dyn Write) -> Result<CommandEnd, ProofError> {
    let binary = std::env::current_exe().map_err(|e| ProofError::new(74, format!("the running program: {e}")))?;
    measure_fixture(stream_of(args), &binary, Path::new(SCRATCH), args, out)
}

/// [`measure`] over another stream, with the given `card-year` binary and scratch directory. The tests use it:
/// `slice` is too long for them.
pub fn measure_fixture(
    fixture: &str,
    binary: &Path,
    scratch: &Path,
    args: &MeasureArgs,
    out: &mut dyn Write,
) -> Result<CommandEnd, ProofError> {
    bench::run(args, &mut native::Native::new(fixture, binary, scratch, &args.results, args.world), out)
}

/// Today's date in UTC, an epoch day, for the rows of `RESULTS.md` (§12.2).
// @spec NC-GYM-CARD-PROOF-401
pub fn today() -> u32 {
    let since = std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH);
    since.map_or(0, |d| (d.as_secs() / 86_400) as u32)
}
