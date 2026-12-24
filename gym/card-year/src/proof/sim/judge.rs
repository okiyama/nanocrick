// lane: proof-sim
//! The requirements of both sweeps as functions of what was observed (`proof-design.md` §6). None of them runs
//! anything, so each can be shown a run that breaks it.

use super::cases::{FlipRow, STALL_LENGTHS};
use super::runner::{Ending, StallPlan, StallSeen, SweepStream};
use super::tally::CaseResult;
use crate::proof::check::{check_image, CheckInput, CheckReport};
use crate::proof::image::Image;
use crate::world::Kind;
use nanocrick::savepoint::validate_bytes;
use nanocrick::StopReason;
use nc_abi::NC_WIRE_RECORD_SIZE;
use nc_dst::scenario::{differing, order_violations, Outputs};
use nc_dst::world::{OpEntry, StallEnd};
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
    let mut images: Vec<Image> = files.into_iter().flatten().filter_map(|bytes| Image::from_bytes(&bytes).ok()).collect();
    images.sort_by_key(|image| image.header.epoch_id);
    let newest = images.pop()?;
    let barrier = newest.header.ingress_record_offset.checked_sub(1);
    Some(check_image(&CheckInput {
        constants: &stream.constants,
        well_formed: stream.manifest.kind() == Kind::WellFormed,
        header: &newest.header,
        slots: &newest.slots,
        clean: barrier.and_then(|at| stream.notes.barriers.get(&at)).map(|b| b.clean),
        egress: Some(egress),
        previous: images.last().map(|image| &image.slots[..]),
        payments: Some(&stream.notes.payments),
    }))
}

/// Enters [`NO_HANG`] for any run.
// @spec NC-GYM-CARD-PROOF-275
pub fn judge_ending(ending: &Ending, result: &mut CaseResult) {
    result.check(NO_HANG, !matches!(ending, Ending::Hung), || "the run had not returned within the limit: hang".to_owned());
}

/// Enters [`ORDER`] for the operation log of any run.
// @spec NC-GYM-CARD-PROOF-273
pub fn judge_order(log: &[OpEntry], result: &mut CaseResult) {
    let violations = order_violations(log);
    result.check(ORDER, violations.is_empty(), || violations.join("; "));
}

/// Whether a write of `whole`'s bytes at `offset` was torn after `at` of them: `found` has these, and past them what
/// `before` had. `whole` is the file after the same write in one piece.
// @spec NC-GYM-CARD-PROOF-774
pub fn is_torn(before: &[u8], whole: &[u8], found: &[u8], offset: usize, at: usize) -> bool {
    let mut torn = before.to_vec();
    torn.resize(before.len().max(offset + at), 0);
    let Some(written) = whole.get(offset..offset + at) else { return false };
    torn[offset..offset + at].copy_from_slice(written);
    torn == found
}

/// What a tear left in its file.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Tear {
    /// Not a torn write.
    Not,
    /// The first bytes of the write before the old ones, which is also the file after the whole write or before it.
    NoTrace,
    /// A file that only a tear leaves.
    Shown,
}

/// What a write that was to be torn after `at` bytes left, by [`is_torn`].
// @spec NC-GYM-CARD-PROOF-774, NC-GYM-CARD-PROOF-847
pub fn tear(before: &[u8], whole: &[u8], found: &[u8], offset: usize, at: usize) -> Tear {
    match is_torn(before, whole, found, offset, at) {
        false => Tear::Not,
        true if found == whole || found == before => Tear::NoTrace,
        true => Tear::Shown,
    }
}

/// Enters [`RESUME`]: the restart has to be positioned at `offset`, that of the predicted survivor.
// @spec NC-GYM-CARD-PROOF-272
pub fn judge_resume(offset: Option<u64>, observed: &Observed, result: &mut CaseResult) {
    let found = observed.last_seek;
    result.check(RESUME, offset.is_some() && found == offset, || format!("required the source at record {offset:?}, found it at {found:?}"));
}

/// Enters [`NO_HANG`], [`FINISHES`] and, for a run that finished, [`OUTPUTS`] and [`INVARIANTS`].
// @spec NC-GYM-CARD-PROOF-271, NC-GYM-CARD-PROOF-274, NC-GYM-CARD-PROOF-296, NC-GYM-CARD-PROOF-353, NC-GYM-CARD-PROOF-487
pub fn judge_finish(expected: &Outputs, observed: &Observed, result: &mut CaseResult) {
    judge_ending(&observed.ending, result);
    let finished = matches!(&observed.ending, Ending::Returned(report) if report.stop == StopReason::EndOfStream);
    result.check(FINISHES, finished, || format!("required END_OF_STREAM, found {:?}", observed.ending));
    if !finished {
        return;
    }
    let differ = differing(expected, &observed.outputs);
    result.check(OUTPUTS, differ.is_empty(), || format!("differ from the run without faults in {}", differ.join(", ")));
    // An image that was not checked leaves the assertion unevaluated, which fails the case.
    if let Some(checked) = observed.checked.as_ref().filter(|c| !c.evaluated.is_empty()) {
        result.check(INVARIANTS, checked.violations.is_empty(), || {
            let first: Vec<String> = checked.violations.iter().take(3).map(ToString::to_string).collect();
            format!("{} violated, first {}", checked.violations.len(), first.join("; "))
        });
    }
}

/// Enters [`INVARIANTS`] as failed when the checker left out an invariant of the stream's rules version that it could
/// have evaluated, and notes every one it left out.
pub fn judge_evaluated(_stream: &SweepStream, _observed: &Observed, _result: &mut CaseResult) {
    todo!("PROOF-889")
}

/// Enters [`NO_HANG`], [`REFUSED`] and, for a run that refused, [`SINKS_KEPT`].
// @spec NC-GYM-CARD-PROOF-290, NC-GYM-CARD-PROOF-291
pub fn judge_refusal(before: &Outputs, observed: &Observed, result: &mut CaseResult) {
    judge_ending(&observed.ending, result);
    let refused = matches!(&observed.ending, Ending::Failed(e) if e.code == "NC-E-SAVEPOINT-INVALID");
    result.check(REFUSED, refused, || format!("required NC-E-SAVEPOINT-INVALID, found {:?}, source at {:?}", observed.ending, observed.last_seek));
    if refused {
        let same = (&before.egress, &before.dlq) == (&observed.outputs.egress, &observed.outputs.dlq);
        let lengths = |o: &Outputs| (o.egress.len(), o.dlq.len());
        let held = before.egress.len().min(before.dlq.len()) >= NC_WIRE_RECORD_SIZE;
        result.check(SINKS_KEPT, held && same, || format!("bytes in egress and DLQ before {:?}, after {:?}; required the same, and a record or more in each", lengths(before), lengths(&observed.outputs)));
    }
}

/// Enters [`FLIP_REJECTED`] for the bytes of a flipped image.
// @spec NC-GYM-CARD-PROOF-300
pub fn judge_flipped(file: &[u8], result: &mut CaseResult) {
    let accepted = validate_bytes(file).ok().map(|header| header.epoch_id);
    result.check(FLIP_REJECTED, accepted.is_none(), || format!("validate_bytes accepts the flipped image as epoch {accepted:?}"));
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
// @spec NC-GYM-CARD-PROOF-293, NC-GYM-CARD-PROOF-492
pub fn judge_command(row: FlipRow, digest: &[u8; 32], seen: &CommandSeen, result: &mut CaseResult) {
    let refuses = matches!(row, FlipRow::Both | FlipRow::Only);
    let holds = if refuses { seen.exit == Some(65) && seen.stderr.contains("NC-E-SAVEPOINT-INVALID") } else { seen.exit == Some(0) && seen.digest == Some(*digest) };
    result.check(COMMAND, holds, || {
        let required = if refuses { "exit 65 with NC-E-SAVEPOINT-INVALID" } else { "exit 0 with the digest of the run without faults" };
        format!("required {required}, found {seen:?}")
    });
}

/// The line that says how a stall ended (PROOF-297).
// @spec NC-GYM-CARD-PROOF-297
pub fn stall_note(id: &str, seen: &StallSeen) -> String {
    let why = match seen.end {
        StallEnd::Ticks => "by its length",
        StallEnd::Exhausted => "by the end of the input",
        StallEnd::Saturated => "because the source stopped moving",
    };
    format!("{id}: ended {why}, {} records handed out", seen.handed_out)
}

/// Each sink for which the source handed out 64 records or more during no stall of a multi-stage partition (PROOF-298),
/// and each sink and length for which it handed out none during any (PROOF-777).
// @spec NC-GYM-CARD-PROOF-298, NC-GYM-CARD-PROOF-777
pub fn stall_reach_gaps(stalls: &[(StallPlan, &'static [usize], StallSeen)]) -> Vec<String> {
    let gap = |sink: SinkKind, lengths: &[u64], required: u64| {
        let of = stalls.iter().filter(|(plan, partition, _)| plan.sink == sink && lengths.contains(&plan.length) && partition.len() > 1);
        let most = of.map(|(_, _, seen)| seen.handed_out).max().unwrap_or(0);
        let name = super::cases::sink_name(sink);
        (most < required).then(|| format!("stalls of the sink {name} for {lengths:?} records in a multi-stage partition: required {required} records handed out during one, found at most {most}"))
    };
    let of_sink = |sink| STALL_LENGTHS.map(|length| gap(sink, &[length], 1)).into_iter().chain([gap(sink, &STALL_LENGTHS, 64)]);
    [SinkKind::Egress, SinkKind::Dlq].into_iter().flat_map(of_sink).flatten().collect()
}
