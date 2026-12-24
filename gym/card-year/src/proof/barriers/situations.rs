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

use Situation::*;

impl Situation {
    /// Every situation, in the order of the design's table.
    pub const ALL: [Situation; 5] = [UncreditedPayment, FailedDueTest, PassedDueTest, PercentageMinimum, IntoCredit];

    /// The name in the design's table.
    pub const fn name(self) -> &'static str {
        match self {
            UncreditedPayment => "uncredited payment",
            FailedDueTest => "failed due test",
            PassedDueTest => "passed due test",
            PercentageMinimum => "percentage minimum",
            IntoCredit => "into credit",
        }
    }
}

/// The least minimum payment in cents that is not a percentage of the balance.
const LEAST_MINIMUM: u32 = 2_500;

/// The `N` bytes at `offset` of a slot; zeros where the image has no such slot.
fn field<const N: usize>(slots: &[u8], slot: u32, offset: usize) -> [u8; N] {
    slots.get(64 * slot as usize + offset..).and_then(|rest| rest.first_chunk()).copied().unwrap_or([0; N])
}

/// The fields of a LEDGER slot that a situation shows in.
struct Ledger {
    posted: i64,
    cycles_closed: u16,
    waiting: [u8; 6],
    past_due: bool,
}

impl Ledger {
    fn of(slots: &[u8], constants: &RunConstants, account: u32) -> Ledger {
        let slot = constants.ledger(account);
        Ledger {
            posted: i64::from_le_bytes(field(slots, slot, 0)),
            cycles_closed: u16::from_le_bytes(field(slots, slot, 24)),
            waiting: field(slots, slot, 32),
            past_due: field::<1>(slots, slot, 56) != [0],
        }
    }
}

/// The situations of an epoch, from the slots of its image and of the one before; `before` is empty for the first.
// @spec NC-GYM-CARD-PROOF-890, NC-GYM-CARD-PROOF-891
pub fn situations(before: &[u8], after: &[u8], constants: &RunConstants) -> BTreeSet<Situation> {
    let mut found = BTreeSet::new();
    let days = |slots: &[u8]| constants.params().start_day + u32::from_le_bytes(field(slots, 0, 20));
    let closed = days(before)..days(after);
    for account in 0..constants.accounts() {
        let [old, new] = [before, after].map(|slots| Ledger::of(slots, constants, account));
        if new.waiting != [0; 6] {
            found.insert(UncreditedPayment);
        }
        if new.past_due && !old.past_due {
            found.insert(FailedDueTest);
        }
        if new.posted < 0 && old.posted >= 0 {
            found.insert(IntoCredit);
        }
        let minimum = |slot| u32::from_le_bytes(field(after, slot, 44));
        // A statement cut since would have taken the place of the one that was due.
        if new.cycles_closed > 0 && new.cycles_closed == old.cycles_closed && !new.past_due {
            let slot = constants.statement(account, u32::from(new.cycles_closed) - 1);
            if minimum(slot) > 0 && closed.contains(&u32::from_le_bytes(field(after, slot, 32))) {
                found.insert(PassedDueTest);
            }
        }
        for slot in (0..constants.statements()).map(|cycle| constants.statement(account, cycle)) {
            let cut = |slots| field::<1>(slots, slot, 40) != [0];
            if cut(after) && !cut(before) && minimum(slot) > LEAST_MINIMUM {
                found.insert(PercentageMinimum);
            }
        }
    }
    found
}

/// The situations that a scale asks for, by stream.
// @spec NC-GYM-CARD-PROOF-890, NC-GYM-CARD-PROOF-891
pub(crate) fn wanted(scale: Scale) -> &'static [(&'static str, &'static [Situation])] {
    match scale {
        Scale::Fast => &[
            ("P2", &[UncreditedPayment]),
            ("P21", &[UncreditedPayment]),
            ("calendar", &[FailedDueTest, PassedDueTest]),
            ("payments", &[PercentageMinimum]),
            ("hostile-payments", &[IntoCredit]),
        ],
        Scale::Release | Scale::Long => &[
            ("P2", &[UncreditedPayment, FailedDueTest]),
            ("P21", &[UncreditedPayment, FailedDueTest, PassedDueTest]),
            ("calendar", &[FailedDueTest, PassedDueTest]),
            ("payments", &[FailedDueTest, PassedDueTest, PercentageMinimum, IntoCredit]),
            ("hostile-payments", &[FailedDueTest, PassedDueTest, PercentageMinimum, IntoCredit]),
        ],
    }
}

/// The epoch to attack among those that have a situation: the last above 2 and below the stream's last. Positions.
pub(crate) fn epoch_of(having: &BTreeSet<u64>, epochs: u64) -> Option<u64> {
    having.iter().copied().rfind(|&g| g > 2 && g < epochs)
}
