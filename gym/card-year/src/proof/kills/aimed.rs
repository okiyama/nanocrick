// lane: proof-kill
//! The kills aimed at a payment around its credit (`proof-design.md` §5.5, *Kills aimed at a payment*).

use super::super::image::Image;
use super::super::parent::{Checked, KillRun};
use super::super::plan::Plan;
use super::super::predict::Prediction;

/// The payment stands in the image of an aimed epoch as stated.
pub(crate) const VALUES: &str = "the payment stands in the image as stated";
/// Statement 1 has the payment once.
pub(crate) const STATEMENT: &str = "statement 1 has the payment once";
/// The kills of the list landed, each and in order.
pub(crate) const ALL_LANDED: &str = "every aimed kill landed";

/// A payment case under aimed kills, with what its images must hold.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) struct Aimed {
    /// The payment case.
    pub stream: &'static str,
    /// The first aimed epoch; the second is the next.
    pub first: u64,
    /// Whether the first aimed interval has a TICK.
    pub ticks: bool,
    /// The fields of [`FIELDS`] in the images of the two aimed epochs.
    pub values: [[i64; 5]; 2],
    /// `flags` of statement 1 at the end.
    pub flags: i64,
}

/// The fields of the LEDGER slot of account 0 whose values are stated.
pub(crate) const FIELDS: [&str; 5] = ["payments_window", "payment_next", "cycle_payments", "posted_balance", "past_due"];

/// The table of `proof-design.md` §5.5, worked out by hand from the rules.
pub(crate) const AIMED: [Aimed; 3] = [
    Aimed { stream: "P1", first: 25, ticks: true, values: [[0, 1, 2_500, 27_500, 0], [0, 1, 2_500, 27_500, 0]], flags: 0 },
    Aimed { stream: "P2", first: 25, ticks: true, values: [[2_500, 1, 0, 30_000, 1], [0, 1, 2_500, 27_500, 1]], flags: 1 },
    Aimed { stream: "P21", first: 12, ticks: false, values: [[2_500, 1, 0, 30_000, 0], [0, 1, 2_500, 27_500, 0]], flags: 0 },
];

/// The explicit plans of an aimed case over its stream.
pub(crate) fn plans(_aimed: &Aimed, _stream: &Prediction) -> Vec<Plan> {
    todo!()
}

/// Whether an image holds the values stated for its epoch; `None` for an epoch that is not aimed at.
pub(crate) fn values_held(_aimed: &Aimed, _image: &Image) -> Option<Checked> {
    todo!()
}

/// Whether the last image has the payment on statement 1 once.
pub(crate) fn statement_held(_aimed: &Aimed, _image: &Image) -> Checked {
    todo!()
}

/// Whether the kills of a run are those of the list, by their evidence and not by their plans.
pub(crate) fn all_landed(_aimed: &Aimed, _run: &KillRun) -> Checked {
    todo!()
}
