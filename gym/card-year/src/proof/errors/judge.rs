// lane: proof-errors
//! The requirements of `proof-design.md` §6.6 as functions of what was observed.

use super::cases::{installs, writes_header};
use super::files::{CallMade, Fault, Files, DLQ, EGRESS};
use crate::proof::sim::judge::{FINISHES, INVARIANTS, NO_HANG, OUTPUTS};
use crate::proof::sim::runner::{Baseline, Ending};
use crate::proof::sim::tally::CaseResult;
use nanocrick::savepoint::validate_bytes;
use nc_dst::scenario::image_paths;
use std::path::Path;

/// The run ended with the text of the injected error, `NC-E-IO` and exit 74 (PROOF-942).
pub const REPORTS: &str = "reports-the-error";
/// Neither run panicked (PROOF-943).
pub const NO_PANIC: &str = "no-panic";
/// No call of the storage seam followed the failed one (PROOF-944).
pub const NO_CALL_AFTER: &str = "no-call-after";
/// Every record a valid image counts is durable (PROOF-945).
pub const COUNTED: &str = "counted-output-synced";
/// The next run resumed from the predicted epoch (PROOF-946).
pub const RESUMES: &str = "resumes-from-predicted";
/// What the next run finished with survives a power cut (PROOF-947).
pub const DURABLE: &str = "outputs-durable";
/// The run without errors agrees with the oracle (PROOF-948).
pub const ORACLE: &str = "oracle-agrees";
/// The command failed at the file size limit as it has to (PROOF-951, PROOF-1112).
pub const LIMIT_FAILS: &str = "limit-fails";
/// The command without the limit gives the reference digest (PROOF-952).
pub const LIMIT_RECOVERS: &str = "limit-recovers";
/// The adapters pass on what the device returns (PROOF-953).
pub const ADAPTER: &str = "adapter-passes-on";
/// A power cut after a restart from an image whose header is not durable loses nothing (PROOF-1118).
pub const SURVIVES: &str = "survives-the-cut";
/// Exactly the accepted loss of B-072 happened (PROOF-1160).
pub const LOSES: &str = "loses-both-images";

/// Every assertion of the suite.
pub const ASSERTIONS: [&str; 16] = [NO_HANG, REPORTS, NO_PANIC, NO_CALL_AFTER, COUNTED, RESUMES, FINISHES, OUTPUTS, DURABLE, INVARIANTS, ORACLE, LIMIT_FAILS, LIMIT_RECOVERS, ADAPTER, SURVIVES, LOSES];

/// Enters [`REPORTS`]. `injected` is the text the files returned, `None` when they returned none.
// @spec NC-GYM-CARD-PROOF-942
pub fn judge_report(ending: &Ending, injected: Option<&str>, result: &mut CaseResult) {
    let holds = matches!((ending, injected), (Ending::Failed(e), Some(text)) if e.code == "NC-E-IO" && e.exit_code == 74 && names(&e.detail, text));
    result.check(REPORTS, holds, || format!("required NC-E-IO, exit 74, with the text {injected:?}, found {ending:?}"));
}

/// Whether `detail` holds `text`, and not as the beginning of a longer number.
fn names(detail: &str, text: &str) -> bool {
    detail.match_indices(text).any(|(at, _)| !detail[at + text.len()..].starts_with(|c: char| c.is_ascii_digit()))
}

/// Enters [`NO_PANIC`].
// @spec NC-GYM-CARD-PROOF-943
pub fn judge_panic(ending: &Ending, result: &mut CaseResult) {
    let panicked = match ending {
        Ending::Panicked(_) => true,
        Ending::Failed(e) => e.code == "NC-E-OPERATOR-TRAP" || e.detail.contains("panicked"),
        Ending::Returned(_) | Ending::Hung => false,
    };
    result.check(NO_PANIC, !panicked, || format!("required an end without a panic, found {ending:?}"));
}

/// Enters [`NO_CALL_AFTER`]. `failed` is the number of the call that was made to fail.
// @spec NC-GYM-CARD-PROOF-944
pub fn judge_calls(calls: &[CallMade], failed: u64, result: &mut CaseResult) {
    let after = calls.iter().skip(failed as usize + 1).find(|c| c.kind.is_storage());
    result.check(NO_CALL_AFTER, after.is_none(), || format!("required no call of the storage seam after call {failed}, found {after:?}"));
}

/// Enters [`COUNTED`] and returns how many valid images there were to look at.
// @spec NC-GYM-CARD-PROOF-945
pub fn judge_counted(files: &Files, baseline: &Baseline, result: &mut CaseResult) -> u64 {
    let headers = image_paths().into_iter().filter_map(|path| validate_bytes(&files.read(&path)?).ok());
    let mut images = 0;
    let mut wrong = Vec::new();
    for header in headers {
        images += 1;
        let id = header.epoch_id;
        let Some(epoch) = baseline.timeline.epochs.iter().find(|e| e.epoch_id == id) else {
            wrong.push(format!("an image of epoch {id}, which the run without errors does not commit"));
            continue;
        };
        for (sink, counted, required, whole) in [(EGRESS, header.egress_record_offset, epoch.egress, &baseline.outputs.egress), (DLQ, header.dlq_record_offset, epoch.dlq, &baseline.outputs.dlq)] {
            if counted != required {
                wrong.push(format!("the image of epoch {id} counts {counted} records of {sink}, the run without errors {required}"));
                continue;
            }
            let durable = files.durable(Path::new(sink)).unwrap_or_default();
            let bytes = counted as usize * 128;
            if durable.get(..bytes).is_none_or(|counted| whole.get(..bytes) != Some(counted)) {
                wrong.push(format!("the image of epoch {id} counts {counted} records of {sink}, and they are not all durable with the bytes of the run without errors"));
            }
        }
    }
    result.check(COUNTED, wrong.is_empty(), || wrong.join("; "));
    images
}

/// Enters [`DURABLE`] for the files of a run that reached the end of the stream.
// @spec NC-GYM-CARD-PROOF-947
pub fn judge_durable(files: &Files, baseline: &Baseline, result: &mut CaseResult) {
    let left = files.after_power_cut();
    let mut lost: Vec<&str> = [(EGRESS, &baseline.outputs.egress), (DLQ, &baseline.outputs.dlq)].into_iter().filter(|(sink, whole)| left.read(Path::new(sink)).as_ref() != Some(*whole)).map(|(sink, _)| sink).collect();
    if !image_paths().iter().filter_map(|path| left.read(path)).any(|bytes| validate_bytes(&bytes).is_ok()) {
        lost.push("every valid image");
    }
    result.check(DURABLE, lost.is_empty(), || format!("a power cut at the end of the next run loses {}", lost.join(" and ")));
}

/// The position in the barrier list the next run has to resume from when call `failed` of a run from `from` met `fault`
/// (PROOF-946).
// @spec NC-GYM-CARD-PROOF-946
pub fn predicted_position(calls: &[CallMade], failed: u64, fault: Fault, from: u64) -> u64 {
    let failed = failed as usize;
    let before = calls[..failed].iter().filter(|c| installs(c)).count() as u64;
    // Half of the header page holds the whole header.
    let took_effect = calls.get(failed).is_some_and(|c| installs(c) && (fault == Fault::Late || fault == Fault::Short && writes_header(c)));
    from + before + u64::from(took_effect)
}
