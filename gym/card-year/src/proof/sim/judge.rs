// lane: proof-sim
//! The requirements of both sweeps as functions of what was observed (`proof-design.md` §6). None of them runs
//! anything, so each can be shown a run that breaks it.

use super::cases::FlipRow;
use super::runner::{Ending, StallSeen, SweepStream};
use super::tally::CaseResult;
use crate::proof::check::CheckReport;
use nc_dst::scenario::Outputs;
use nc_dst::world::OpEntry;
use nc_dst::SinkKind;

/// The run reached END_OF_STREAM (PROOF-487).
pub const FINISHES: &str = "restart-finishes";
/// No run exceeded the limit (PROOF-275).
pub const NO_HANG: &str = "no-hang";
/// Egress, DLQ and export are those of the run without faults (PROOF-271, PROOF-296, PROOF-353).
pub const OUTPUTS: &str = "outputs-equal";
/// The source was positioned at the predicted survivor's offset (PROOF-272, PROOF-288, PROOF-289).
pub const RESUME: &str = "resume-offset";
/// The operation log keeps the commit order (PROOF-273).
pub const ORDER: &str = "commit-order";
/// No invariant is violated on the final image (PROOF-274).
pub const INVARIANTS: &str = "invariants";
/// The restart failed with `NC-E-SAVEPOINT-INVALID` (PROOF-290).
pub const REFUSED: &str = "refused";
/// A refused restart left both sinks as they were (PROOF-291).
pub const SINKS_KEPT: &str = "sinks-unchanged";
/// `validate_bytes` rejects each flipped image (PROOF-300).
pub const FLIP_REJECTED: &str = "flip-rejected";
/// `card-year run` ended as the row requires (PROOF-293, PROOF-492).
pub const COMMAND: &str = "command-exit";

/// A finished or failed run as it is judged.
#[derive(Clone, Debug)]
pub struct Observed {
    /// How it ended.
    pub ending: Ending,
    /// Where the source was last positioned.
    pub last_seek: Option<u64>,
    /// The files it left.
    pub outputs: Outputs,
    /// The invariants of its final image; `None` when there was no image to check.
    pub checked: Option<CheckReport>,
}

/// The invariants of the newest valid one of two savepoint files, with the other as the earlier image (PROOF-274).
pub fn check_final(stream: &SweepStream, files: [Option<Vec<u8>>; 2], egress: &[u8]) -> Option<CheckReport> {
    let _ = (stream, files, egress);
    todo!()
}

/// Enters [`NO_HANG`] for any run.
pub fn judge_ending(ending: &Ending, result: &mut CaseResult) {
    let _ = (ending, result);
    todo!()
}

/// Enters [`ORDER`] for the operation log of any run.
pub fn judge_order(log: &[OpEntry], result: &mut CaseResult) {
    let _ = (log, result);
    todo!()
}

/// Enters [`RESUME`]: the restart has to be positioned at `offset`.
pub fn judge_resume(offset: u64, observed: &Observed, result: &mut CaseResult) {
    let _ = (offset, observed, result);
    todo!()
}

/// Enters [`NO_HANG`], [`FINISHES`] and, for a run that finished, [`OUTPUTS`] and [`INVARIANTS`].
pub fn judge_finish(expected: &Outputs, observed: &Observed, result: &mut CaseResult) {
    let _ = (expected, observed, result);
    todo!()
}

/// Enters [`NO_HANG`], [`REFUSED`] and, for a run that refused, [`SINKS_KEPT`].
pub fn judge_refusal(before: &Outputs, observed: &Observed, result: &mut CaseResult) {
    let _ = (before, observed, result);
    todo!()
}

/// Enters [`FLIP_REJECTED`] for the bytes of a flipped image.
pub fn judge_flipped(file: &[u8], result: &mut CaseResult) {
    let _ = (file, result);
    todo!()
}

/// What `card-year run` did in a directory with flipped images.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct CommandSeen {
    /// Its exit code; `None` when a signal ended it.
    pub exit: Option<i32>,
    /// The digest it left, when it left one.
    pub digest: Option<[u8; 32]>,
    /// What it wrote to stderr.
    pub stderr: String,
}

/// Enters [`COMMAND`] (PROOF-293, PROOF-492).
pub fn judge_command(row: FlipRow, digest: &[u8; 32], seen: &CommandSeen, result: &mut CaseResult) {
    let _ = (row, digest, seen, result);
    todo!()
}

/// The line that says how a stall ended (PROOF-297).
pub fn stall_note(id: &str, seen: &StallSeen) -> String {
    let _ = (id, seen);
    todo!()
}

/// A sink for which the source handed out 64 records or more during no stall of a multi-stage partition (PROOF-298).
pub fn stall_reach_gaps(stalls: &[(SinkKind, &'static [usize], StallSeen)]) -> Vec<String> {
    let _ = stalls;
    todo!()
}
