// lane: proof-errors
//! The two groups of `attack errors` over real files: a file size limit and `/dev/full` (`proof-design.md` §6.6).

use super::cases::Reference;
use crate::proof::sim::runner::SweepStream;
use crate::proof::sim::tally::CaseResult;
use crate::proof::SuiteContext;
use nanocrick::savepoint::Storage;
use nanocrick::{NcError, Sink};
use std::ops::Range;
use std::path::Path;
use std::time::Duration;

/// `ulimit -f` counts units of so many bytes.
pub const LIMIT_UNIT: u64 = 512;

/// What the limit strikes.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum LimitAt {
    /// The first image of an empty directory.
    Image,
    /// A push to egress after the middle epoch.
    Egress,
}

/// A limit in bytes that lies inside one of these pushes, at least one record from either end; `None` when none has room
/// for one (PROOF-1112).
pub fn egress_limit(_pushes: &[Range<u64>]) -> Option<u64> {
    todo!()
}

/// What a command left behind.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct LimitSeen {
    pub exit: Option<i32>,
    pub stdout: String,
    pub stderr: String,
    /// The text of `digest.txt`, when there is one.
    pub digest_file: Option<String>,
    /// The length of `egress.bin`.
    pub egress_bytes: u64,
}

/// Enters `limit-fails`. `limit` is in bytes.
pub fn judge_limited(_at: LimitAt, _limit: u64, _seen: &LimitSeen, _result: &mut CaseResult) {
    todo!()
}

/// Enters `limit-recovers`.
pub fn judge_unlimited(_digest: &[u8; 32], _seen: &LimitSeen, _result: &mut CaseResult) {
    todo!()
}

/// Runs the command under the limit and again without it.
pub fn run_limit_case(_context: &SuiteContext, _stream: &SweepStream, _reference: &Reference, _at: LimitAt, _limit: Duration) -> CaseResult {
    todo!()
}

/// One case for each of `push`, `sync` and `truncate` of a sink opened on `/dev/full`.
pub fn run_full_sink(_open: &dyn Fn(&Path) -> Result<Box<dyn Sink>, NcError>) -> Vec<CaseResult> {
    todo!()
}

/// One case for each of `write_at`, `sync_data` and `set_len` of a storage over `/dev/full`.
pub fn run_full_storage<S: Storage>(_storage: S) -> Vec<CaseResult> {
    todo!()
}
