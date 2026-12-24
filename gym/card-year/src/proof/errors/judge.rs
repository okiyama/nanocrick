// lane: proof-errors
//! The requirements of `proof-design.md` §6.6 as functions of what was observed.

use super::files::{CallMade, Fault, Files};
use crate::proof::sim::judge::{FINISHES, INVARIANTS, NO_HANG, OUTPUTS};
use crate::proof::sim::runner::{Baseline, Ending};
use crate::proof::sim::tally::CaseResult;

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
/// The run without errors agrees with the oracle (PROOF-948).
pub const ORACLE: &str = "oracle-agrees";
/// The command failed at the file size limit as it has to (PROOF-951, PROOF-1112).
pub const LIMIT_FAILS: &str = "limit-fails";
/// The command without the limit gives the reference digest (PROOF-952).
pub const LIMIT_RECOVERS: &str = "limit-recovers";
/// The adapters pass on what the device returns (PROOF-953).
pub const ADAPTER: &str = "adapter-passes-on";
/// Exactly the loss of B-072 happened (PROOF-1118).
pub const LOSES: &str = "loses-both-images";

/// Every assertion of the suite.
pub const ASSERTIONS: [&str; 14] = [NO_HANG, REPORTS, NO_PANIC, NO_CALL_AFTER, COUNTED, RESUMES, FINISHES, OUTPUTS, INVARIANTS, ORACLE, LIMIT_FAILS, LIMIT_RECOVERS, ADAPTER, LOSES];

/// Enters [`REPORTS`]. `injected` is the text the files returned, `None` when they returned none.
pub fn judge_report(_ending: &Ending, _injected: Option<&str>, _result: &mut CaseResult) {
    todo!()
}

/// Enters [`NO_PANIC`].
pub fn judge_panic(_ending: &Ending, _result: &mut CaseResult) {
    todo!()
}

/// Enters [`NO_CALL_AFTER`]. `failed` is the number of the call that was made to fail.
pub fn judge_calls(_calls: &[CallMade], _failed: u64, _result: &mut CaseResult) {
    todo!()
}

/// Enters [`COUNTED`] and returns how many valid images there were to look at.
pub fn judge_counted(_files: &Files, _baseline: &Baseline, _result: &mut CaseResult) -> u64 {
    todo!()
}

/// The position in the barrier list the next run has to resume from when call `failed` of a run from `from` met `fault`
/// (PROOF-946).
pub fn predicted_position(_calls: &[CallMade], _failed: u64, _fault: Fault, _from: u64) -> u64 {
    todo!()
}
