// lane: proof-sim
//! The stream of rules version 2 that both sweeps write themselves, and the commits that matter in one
//! (`proof-design.md` §6.6).

use super::cases::FlipRow;
use super::runner::{Baseline, SweepStream};
use crate::proof::compare::payments::EdgeStream;
use crate::proof::image::Image;
use crate::proof::{ProofError, Scale};
use crate::wire::RunConstants;
use nc_dst::world::OpEntry;
use std::collections::{BTreeMap, BTreeSet};
use std::time::Duration;

/// The name of the stream. It is no fixture.
pub const SHORT_PAYMENTS: &str = "short-payments";

/// The stream (§6.6).
pub fn short_payments() -> EdgeStream {
    todo!("PROOF-870")
}

/// The streams of rules version 2 of the crashes, torn writes and bit flips of `attack sim`.
pub fn payment_streams(_scale: Scale) -> Vec<&'static str> {
    todo!("PROOF-871 to PROOF-873")
}

/// What makes a commit matter, read from its image.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub enum CommitKind {
    /// Some `LEDGER.payments_window` is above 0.
    Uncredited,
    /// Since the epoch before, a step closed the due day of a statement with a minimum payment.
    DueTest,
    /// A statement with a minimum payment that the image of the epoch before does not hold.
    StatementCut,
}

impl CommitKind {
    /// The three kinds.
    pub const ALL: [CommitKind; 3] = [CommitKind::Uncredited, CommitKind::DueTest, CommitKind::StatementCut];
    /// The name in the report.
    pub const fn name(self) -> &'static str {
        match self {
            CommitKind::Uncredited => "an uncredited payment",
            CommitKind::DueTest => "a due test just made",
            CommitKind::StatementCut => "a statement just cut",
        }
    }
}

/// The image of every barrier of an uninterrupted run, in order.
pub fn images(_stream: &SweepStream, _baseline: &Baseline, _limit: Duration) -> Result<Vec<Image>, ProofError> {
    todo!("PROOF-878")
}

/// The kinds of each commit, from the images of all of them in order.
pub fn commit_kinds(_constants: &RunConstants, _images: &[Image]) -> Vec<BTreeSet<CommitKind>> {
    todo!("PROOF-878")
}

/// The position of the commit that operation `op` of a run from the position `from` belongs to.
pub fn commit_of_op(_log: &[OpEntry], _restore_ops: u64, _from: u64, _op: u64) -> Option<u64> {
    todo!("PROOF-878")
}

/// Landed faults inside the commits of each kind, by the kind of fault.
pub type InCommits = BTreeMap<(CommitKind, &'static str), u64>;

/// Each kind of commit in which one of `faults` never landed.
pub fn kind_gaps(_faults: &[&'static str], _landed: &InCommits) -> Vec<String> {
    todo!("PROOF-878")
}

/// Each row of which no flip followed a stop at an epoch with an uncredited payment; `flipped` are those that did.
pub fn row_gaps(_flipped: &BTreeSet<FlipRow>) -> Vec<String> {
    todo!("PROOF-879")
}
