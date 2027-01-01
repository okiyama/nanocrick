// lane: proof-change
//! What a stream has that a comparison needs (`mid-year-rule-design.md` §10.2): its barriers, and at which of them each case of
//! `SWITCH-014` to `SWITCH-024`, `SWITCH-051` and `SWITCH-052` stands. All of it is computed from the records and from the
//! tables of the throughout run.

use crate::proof::check::{LimitEvent, PaymentNote, StreamNotes};
use crate::proof::ProofError;
use crate::run::change::Host;
use crate::wire::{civil, log_entry, response, state, ApprovalSlot, AuthSlot, LedgerSlot, LegPayload, RecordKind, RunConstants, SlotKind, StatementSlot, DAY_NS, LATE_FEE_CYCLES, LOG_ENTRIES};
use nanocrick::abi::status;
use nanocrick::WireRecord;
use std::collections::{BTreeMap, BTreeSet};

/// The number of a line `SWITCH-0..` about a case.
pub type Case = u32;

/// An accepted CHECKPOINT.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Barrier {
    /// Its epoch id.
    pub epoch: u64,
    /// The position after it: that of the first record which a run resumed there reads.
    pub next: u64,
    /// Its `timestamp_ns`.
    pub timestamp_ns: u64,
}

/// A request that was decided.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Request {
    /// The position of its `AUTH_DECIDE`.
    pub position: u64,
    /// Its APPROVAL slot.
    pub slot: u32,
    /// The account.
    pub account: u32,
    /// Its number in the account.
    pub number: u32,
    /// The cycle of the account it falls in.
    pub cycle: u16,
    /// Its response code in the last table.
    pub code: u8,
    /// Whether `LIMIT-023` counts it, or `LIMIT-024` refuses it: the account has a limit and no request up to it since.
    pub counts: bool,
}

impl Request {
    /// Whether it was refused at the limit.
    pub fn is_refused(&self) -> bool {
        self.counts && self.code == response::DECLINED_LIMIT
    }
}

/// See the module.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Facts {
    /// `START_DAY`.
    pub start_day: u32,
    /// `DAYS`.
    pub days: u32,
    /// Records of the stream.
    pub records: u64,
    /// The barriers, in order.
    pub barriers: Vec<Barrier>,
    /// The epochs of the offered ones.
    pub offered: Vec<u64>,
    /// The first `LIMIT_SET` that the throughout run accepts: its position and the first epoch after it.
    pub limit: Option<(u64, u64)>,
    /// The requests, each once.
    pub requests: Vec<Request>,
    /// By case, the epochs at which a change meets it.
    pub at: BTreeMap<Case, BTreeSet<u64>>,
    /// By case, the epochs at which a life resumed after a kill meets it, each with the position it has to read.
    pub resumed: BTreeMap<Case, BTreeMap<u64, u64>>,
    /// The cases that the stream has whatever the change is.
    pub whole: BTreeSet<Case>,
    /// The epochs at which an account has a count above 0.
    pub counted: BTreeSet<u64>,
}

impl Facts {
    /// The facts of a stream, with the table of each barrier as `table` gives it, asked for once and in order.
    pub fn of(constants: &RunConstants, records: &[WireRecord], notes: &StreamNotes, table: &mut dyn FnMut(u64) -> Result<Vec<u8>, ProofError>) -> Result<Facts, ProofError> {
        Ok(Facts::default())
    }

    /// The position of the first `LIMIT_SET` that version 5 accepts.
    pub fn first_limit(notes: &StreamNotes) -> Option<u64> {
        None
    }

    /// The barrier of an epoch.
    pub fn barrier(&self, epoch: u64) -> Option<&Barrier> {
        None
    }
    /// Whether a change at this epoch meets a case.
    pub fn stands(&self, case: Case, epoch: u64) -> bool {
        false
    }
    /// Whether a barrier has a `timestamp_ns` in July.
    pub fn in_july(&self, epoch: u64) -> bool {
        false
    }
    /// Whether the range of the stream contains a day of July.
    pub fn has_july(&self) -> bool {
        false
    }
}
