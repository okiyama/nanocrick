// lane: settle
//! The check after the visits of a step (`engine-design.md` §4.1). No call of the handler reaches its panic, because a
//! step visits all it should; these tests hand it the tables that a missed visit would leave.

use super::*;
use crate::wire::RunParams;

const NOW: u64 = 1_830_300_000_000_000_000;

/// Runs the check on a table whose approval `(1, 4)` a test has filled.
fn check(fill: impl Fn(&mut ApprovalSlot<SlotRef<'_>>)) {
    let k = RunConstants::new(&RunParams { accounts: 2, days: 31, approvals: 5, ..RunParams::slice(1) }).unwrap();
    let table = StateTable::new(k.slot_count());
    let step = Step { k: &k, table: &table, now: NOW };
    fill(&mut step.approval(1, 4));
    step.assert_none_left_due();
}

// @spec NC-GYM-CARD-ENGINE-SETTLE-076
#[test]
#[should_panic(expected = "approval slot 16 is still due after the visits of the TICK of timestamp 1830300000000000000")]
fn a_clearing_that_no_visit_posted_panics_with_its_slot_and_the_tick() {
    check(|a| {
        a.set_legs(legs::CLEARING);
        a.set_clearing_amount(40);
    });
}

// @spec NC-GYM-CARD-ENGINE-SETTLE-076
#[test]
#[should_panic(expected = "is still due after the visits of the TICK of timestamp 1830300000000000000")]
fn a_record_that_no_visit_confirmed_panics_although_it_has_no_clearing() {
    check(|a| {
        a.set_legs(legs::AUTH_RECORD);
        a.set_response(response::APPROVED);
    });
}

/// What a visit can leave: nothing, a record that waits for its decision, all done, or the clearing of 0 cents of
/// SETTLE-075.
// @spec NC-GYM-CARD-ENGINE-SETTLE-075, NC-GYM-CARD-ENGINE-SETTLE-076
#[test]
fn what_a_visit_can_leave_passes_the_check() {
    check(|_| {});
    check(|a| a.set_legs(legs::AUTH_RECORD));
    check(|a| {
        a.set_legs(legs::AUTH_RECORD | legs::CLEARING);
        a.set_response(response::APPROVED);
        a.set_state(state::CLEARED);
        a.set_clearing_amount(40);
        a.set_posted(40);
    });
    check(|a| {
        a.set_legs(legs::CLEARING);
        a.set_state(state::CLEARED);
    });
}
