// lane: proof-barriers
//! The payment situations of rules version 2 that a commit can hold, read from the images of the uninterrupted run
//! (`proof-design.md` §5.6, *Payment situations*).

use super::Scale;
use crate::wire::RunConstants;
use std::collections::BTreeSet;

/// What an epoch holds that a wrong recovery could lose or repeat.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub enum Situation {
    /// A payment was taken in and no TICK has credited it.
    UncreditedPayment,
    /// An account was marked past due.
    FailedDueTest,
    /// A due day was closed and the minimum had been paid.
    PassedDueTest,
    /// A statement was cut whose minimum is a percentage of the balance.
    PercentageMinimum,
    /// A payment left an account with a credit balance.
    IntoCredit,
}

impl Situation {
    /// Every situation, in the order of the design's table.
    pub const ALL: [Situation; 5] =
        [Situation::UncreditedPayment, Situation::FailedDueTest, Situation::PassedDueTest, Situation::PercentageMinimum, Situation::IntoCredit];

    /// The name in the design's table.
    pub const fn name(self) -> &'static str {
        match self {
            Situation::UncreditedPayment => "uncredited payment",
            Situation::FailedDueTest => "failed due test",
            Situation::PassedDueTest => "passed due test",
            Situation::PercentageMinimum => "percentage minimum",
            Situation::IntoCredit => "into credit",
        }
    }
}

/// The situations of an epoch, from the slots of its image and of the one before; `before` is empty for the first.
pub fn situations(_before: &[u8], _after: &[u8], _constants: &RunConstants) -> BTreeSet<Situation> {
    todo!("the situations of an image")
}

/// The situations that a scale asks for, by stream.
pub(crate) fn wanted(_scale: Scale) -> &'static [(&'static str, &'static [Situation])] {
    todo!("the table of streams and situations")
}

/// The epoch to attack among those that have a situation: the last above 2 and below the stream's last. Positions.
pub(crate) fn epoch_of(_having: &BTreeSet<u64>, _epochs: u64) -> Option<u64> {
    todo!("the last epoch that has a later one")
}
