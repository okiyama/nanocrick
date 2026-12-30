// lane: oracle-settle
//! Settlement: everything an accepted TICK does to the table (`rules-design.md` §6, facets SETTLE and
//! STMT; `approval-life-design.md` §5, facet LIFE;
//! `mid-year-rule-design.md` §6, facet LIMIT). Written from that text alone.
//!
//! What is stored in a field wraps at the field's width (`wrapping_*`). Slot ids, days, request
//! numbers and comparisons are exact: they are computed in 64 bits, which accepted parameters cannot
//! overflow.

use crate::{LastStatement, Params};

const NS_PER_SECOND: u64 = 1_000_000_000;
const SECONDS_PER_DAY: u64 = 86_400;
const DAY_NS: u64 = SECONDS_PER_DAY * NS_PER_SECOND;

/// The greatest amount of one record, in cents.
const MAX_AMOUNT: i64 = 99_999_999;
/// The least minimum payment on a balance that is not smaller, in cents.
const MINIMUM_FLOOR: i64 = 2_500;
/// Cycles before the current one in which a late fee makes the next one a repeat.
const REPEAT_CYCLES: u64 = 6;
/// The bits of `payments_owed` in the six bytes it shares with `payments_window` in version 3.
const PAYMENTS_OWED: u64 = 0b11111 << 43;

/// Entries of the decision log.
const LOG_ENTRIES: u64 = 16;

/// Byte offsets of the fields settlement reads or writes (`rules-design.md` §4.2 to §4.6).
mod world {
    pub const RUN_TAG: usize = 0; // u64
    pub const LAST_SETTLE_NS: usize = 8; // u64
    pub const WINDOWS_SETTLED: usize = 16; // u32
    pub const DAYS_CLOSED: usize = 20; // u32
    pub const TICKS_IGNORED: usize = 24; // u32
    pub const RECON_BREAKS: usize = 28; // u32
}
mod auth {
    pub const STATUS: usize = 0; // u8
    pub const CYCLE_DAY: usize = 1; // u8
    pub const WINDOW_BASE: usize = 2; // u16
    pub const WINDOW_NEXT: usize = 4; // u16
    pub const OPEN_TO_BUY: usize = 8; // i64
    pub const DECISION_LOG: usize = 16; // u64
    pub const CREDIT_LIMIT: usize = 24; // u32
    pub const HOLDS_WINDOW: usize = 28; // u32
    pub const CYCLE_REQUESTS: usize = 42; // u16, version 5
}
mod ledger {
    pub const POSTED_BALANCE: usize = 0; // i64
    pub const CONFIRMED_HOLDS: usize = 8; // i64
    pub const CYCLE_PURCHASES: usize = 16; // i64
    pub const CYCLES_CLOSED: usize = 24; // u16
    pub const CYCLE_PURCHASE_COUNT: usize = 26; // u16
    /// Version 2; in version 3 its 43 lower bits, below the five of `payments_owed`.
    pub const PAYMENTS_WINDOW: usize = 32; // u48
    pub const CYCLE_PAYMENTS: usize = 48; // i64, version 2
    pub const PAST_DUE: usize = 56; // u8, version 2
    pub const CYCLE_LATE_FEE: usize = 58; // u16, version 3
}
mod statement {
    pub const PREVIOUS_BALANCE: usize = 0; // i64
    pub const PURCHASES: usize = 8; // i64
    pub const NEW_BALANCE: usize = 16; // i64
    pub const CLOSING_DAY: usize = 24; // u32
    pub const CUT_DAY: usize = 28; // u32
    pub const DUE_DAY: usize = 32; // u32
    pub const PURCHASE_COUNT: usize = 36; // u16
    pub const CYCLE_INDEX: usize = 38; // u16
    pub const STATUS: usize = 40; // u8
    pub const FLAGS: usize = 41; // u8, version 2
    pub const LATE_FEE: usize = 42; // u16, version 3
    pub const MINIMUM_DUE: usize = 44; // u32, version 2
    pub const PAYMENTS: usize = 48; // i64, version 2
}
mod approval {
    pub const LEGS: usize = 0; // u8
    pub const REQUEST_AMOUNT: usize = 4; // u32
    pub const CLEARING_AMOUNT: usize = 16; // u32
    pub const STATE: usize = 48; // u8
    pub const RESPONSE: usize = 49; // u8
    pub const FLAGS: usize = 50; // u8
    pub const HOLD: usize = 52; // u32
    pub const POSTED: usize = 56; // u32
    pub const SETTLED_S: usize = 60; // u32
}

// Bits of `legs`.
const AUTH_RECORD_RECEIVED: u8 = 1;
const CLEARING_RECEIVED: u8 = 2;
// Values of `state`.
const PENDING: u8 = 0;
const OPEN: u8 = 1;
const CLEARED: u8 = 2;
const DECLINED: u8 = 3;
/// Version 4.
const EXPIRED: u8 = 4;
// Response codes.
const APPROVED: u8 = 1;
const UNLOGGED: u8 = 15;
// Bits of an approval's `flags`.
const NO_APPROVAL: u8 = 1;
const OVER_CLEARED: u8 = 2;
/// Version 4.
const AFTER_END: u8 = 4;
// Value of a statement's `flags`.
const PAST_DUE: u8 = 1;

/// What `Model::last_statement` returns: the statement `account` cut last, or `None`, also for an
/// account that has closed more cycles than it has statement slots, which no stream produces. Reads
/// the account's LEDGER slot and one STATEMENT slot, whatever the size of the table
/// (`proof-design.md` §9.1).
// @spec NC-GYM-CARD-PROOF-598, NC-GYM-CARD-PROOF-599, NC-GYM-CARD-PROOF-600, NC-GYM-CARD-PROOF-601
pub(crate) fn last_statement(table: &[u8], params: &Params, account: u32) -> Option<LastStatement> {
    let plan = Plan::new(params);
    let a = u64::from(account);
    if a >= plan.accounts {
        return None;
    }
    let cycles_closed = u16::from_le_bytes(read(table, plan.ledger(a), ledger::CYCLES_CLOSED));
    let slot = plan.last_statement(a, cycles_closed)?;
    let day = |offset| u32::from_le_bytes(read(table, slot, offset));
    Some(LastStatement {
        cycle: u32::from(u16::from_le_bytes(read(
            table,
            slot,
            statement::CYCLE_INDEX,
        ))),
        closing_day: day(statement::CLOSING_DAY),
        due_day: day(statement::DUE_DAY),
        new_balance: i64::from_le_bytes(read(table, slot, statement::NEW_BALANCE)),
        minimum_due: if plan.version_2 {
            u32::from_le_bytes(read(table, slot, statement::MINIMUM_DUE))
        } else {
            0
        },
    })
}

/// Applies one accepted TICK stamped `timestamp_ns` to the whole table (`slot_count × 64` bytes, slot
/// `s` at bytes `64 × s ..= 64 × s + 63`), whether or not the TICK is effective.
///
/// Accounts share no slot but WORLD, so each account goes through all its sub-steps in one pass over
/// the table (`rules-design.md` §8).
// @spec NC-GYM-CARD-RULES-SETTLE-001, NC-GYM-CARD-RULES-SETTLE-002, NC-GYM-CARD-RULES-SETTLE-003, NC-GYM-CARD-RULES-SETTLE-004, NC-GYM-CARD-RULES-SETTLE-005, NC-GYM-CARD-RULES-SETTLE-006, NC-GYM-CARD-RULES-SETTLE-007, NC-GYM-CARD-RULES-SETTLE-008, NC-GYM-CARD-RULES-SETTLE-009, NC-GYM-CARD-RULES-SETTLE-010, NC-GYM-CARD-RULES-SETTLE-011, NC-GYM-CARD-RULES-SETTLE-057
// @spec NC-GYM-CARD-RULES-STMT-001, NC-GYM-CARD-RULES-STMT-002, NC-GYM-CARD-RULES-STMT-003, NC-GYM-CARD-RULES-STMT-004
// @spec NC-GYM-CARD-RULES-WIRE-012, NC-GYM-CARD-RULES-WIRE-014, NC-GYM-CARD-RULES-WIRE-016, NC-GYM-CARD-RULES-WIRE-019, NC-GYM-CARD-RULES-WIRE-021, NC-GYM-CARD-RULES-WIRE-022, NC-GYM-CARD-RULES-WIRE-125, NC-GYM-CARD-RULES-WIRE-137
pub(crate) fn apply_tick(table: &mut [u8], params: &Params, timestamp_ns: u64) {
    let mut t = Table { bytes: table };
    let plan = Plan::new(params);
    let start_ns = u64::from(params.start_day) * DAY_NS;
    let end_ns = start_ns + u64::from(params.days) * DAY_NS;
    let last_settle_ns = t.u64(WORLD, world::LAST_SETTLE_NS);

    t.set_u64(WORLD, world::RUN_TAG, params.run_tag);
    let effective =
        start_ns <= timestamp_ns && timestamp_ns <= end_ns && timestamp_ns > last_settle_ns;
    if !effective {
        t.add_u32(WORLD, world::TICKS_IGNORED, 1);
        return;
    }

    let open_ns = start_ns - DAY_NS;
    let settled_s = ((timestamp_ns - open_ns) / NS_PER_SECOND) as u32;
    let since = if last_settle_ns == 0 {
        start_ns
    } else {
        last_settle_ns
    };
    let today = timestamp_ns / DAY_NS;
    let closed_days: Vec<ClosedDay> = (since / DAY_NS..today)
        .map(|day| ClosedDay {
            day,
            day_of_month: civil(day).day_of_month,
        })
        .collect();
    let closes_a_day = !closed_days.is_empty();
    let term_s = plan.hold_term_s.filter(|_| closes_a_day);

    for a in 0..plan.accounts {
        close_window(&mut t, &plan, a);
        for n in 0..plan.approvals {
            let (slot, ledger) = (plan.approval(a, n), plan.ledger(a));
            settle_approval(&mut t, slot, ledger, settled_s);
            if let Some(term_s) = term_s {
                expire(&mut t, slot, ledger, settled_s, term_s);
            }
        }
        if plan.version_2 {
            credit_payments(&mut t, &plan, a);
        }
        close_days(&mut t, &plan, a, &closed_days, today);
        derive_open_to_buy(&mut t, &plan, a);
    }

    t.add_u32(WORLD, world::DAYS_CLOSED, closed_days.len() as u32);
    t.set_u64(WORLD, world::LAST_SETTLE_NS, timestamp_ns);
    t.add_u32(WORLD, world::WINDOWS_SETTLED, 1);
}

/// Gives every request the window passed over its response, compares the provisional holds with the
/// recorded requests, and starts the next window (`rules-design.md` §6.2).
///
/// A request number at or beyond `N` has no slot and is skipped; no stream produces one.
// @spec NC-GYM-CARD-RULES-SETTLE-012, NC-GYM-CARD-RULES-SETTLE-013, NC-GYM-CARD-RULES-SETTLE-014, NC-GYM-CARD-RULES-SETTLE-015, NC-GYM-CARD-RULES-SETTLE-016, NC-GYM-CARD-RULES-SETTLE-017, NC-GYM-CARD-RULES-SETTLE-018, NC-GYM-CARD-RULES-SETTLE-019, NC-GYM-CARD-RULES-SETTLE-020, NC-GYM-CARD-RULES-SETTLE-021, NC-GYM-CARD-RULES-SETTLE-022
// @spec NC-GYM-CARD-RULES-WIRE-107, NC-GYM-CARD-RULES-WIRE-109, NC-GYM-CARD-RULES-WIRE-117
fn close_window(t: &mut Table, plan: &Plan, a: u64) {
    let auth = plan.auth(a);
    let base = u64::from(t.u16(auth, auth::WINDOW_BASE));
    let next = t.u16(auth, auth::WINDOW_NEXT);
    let log = t.u64(auth, auth::DECISION_LOG);
    let entry = |i: u64| ((log >> (4 * i)) & 0xF) as u8;

    for n in base..u64::from(next).min(plan.approvals) {
        let i = n - base;
        let logged = if i < LOG_ENTRIES { entry(i) } else { 0 };
        let response = if logged != 0 { logged } else { UNLOGGED };
        t.set_u8(plan.approval(a, n), approval::RESPONSE, response);
    }

    let mut recorded: u64 = 0;
    for i in 0..LOG_ENTRIES {
        let n = base + i;
        if entry(i) == APPROVED && n < plan.approvals {
            let slot = plan.approval(a, n);
            if t.u8(slot, approval::LEGS) & AUTH_RECORD_RECEIVED != 0 {
                recorded += u64::from(t.u32(slot, approval::REQUEST_AMOUNT));
            }
        }
    }
    if recorded != u64::from(t.u32(auth, auth::HOLDS_WINDOW)) {
        t.add_u32(WORLD, world::RECON_BREAKS, 1);
    }

    t.set_u64(auth, auth::DECISION_LOG, 0);
    t.set_u32(auth, auth::HOLDS_WINDOW, 0);
    t.set_u16(auth, auth::WINDOW_BASE, next);
}

/// The confirm rule and then the post rule on one approval (`rules-design.md` §6.3).
// @spec NC-GYM-CARD-RULES-SETTLE-023, NC-GYM-CARD-RULES-SETTLE-024, NC-GYM-CARD-RULES-SETTLE-025, NC-GYM-CARD-RULES-SETTLE-026, NC-GYM-CARD-RULES-SETTLE-027, NC-GYM-CARD-RULES-SETTLE-028, NC-GYM-CARD-RULES-SETTLE-029, NC-GYM-CARD-RULES-SETTLE-030, NC-GYM-CARD-RULES-SETTLE-031
// @spec NC-GYM-CARD-RULES-SETTLE-032, NC-GYM-CARD-RULES-SETTLE-033, NC-GYM-CARD-RULES-SETTLE-034, NC-GYM-CARD-RULES-SETTLE-035, NC-GYM-CARD-RULES-SETTLE-036, NC-GYM-CARD-RULES-SETTLE-037, NC-GYM-CARD-RULES-SETTLE-038, NC-GYM-CARD-RULES-SETTLE-039, NC-GYM-CARD-RULES-SETTLE-040, NC-GYM-CARD-RULES-SETTLE-041, NC-GYM-CARD-RULES-SETTLE-042, NC-GYM-CARD-RULES-SETTLE-043, NC-GYM-CARD-RULES-SETTLE-044, NC-GYM-CARD-RULES-SETTLE-045, NC-GYM-CARD-RULES-SETTLE-046, NC-GYM-CARD-RULES-SETTLE-047, NC-GYM-CARD-RULES-SETTLE-048, NC-GYM-CARD-RULES-SETTLE-049, NC-GYM-CARD-RULES-SETTLE-056, NC-GYM-CARD-RULES-SETTLE-058
// @spec NC-GYM-CARD-RULES-WIRE-023, NC-GYM-CARD-RULES-WIRE-108, NC-GYM-CARD-RULES-WIRE-110, NC-GYM-CARD-RULES-WIRE-111
// @spec NC-GYM-CARD-RULES-LIFE-007, NC-GYM-CARD-RULES-LIFE-008, NC-GYM-CARD-RULES-LIFE-021, NC-GYM-CARD-RULES-LIFE-022, NC-GYM-CARD-RULES-LIFE-023, NC-GYM-CARD-RULES-LIFE-024, NC-GYM-CARD-RULES-LIFE-025
fn settle_approval(t: &mut Table, slot: u64, ledger: u64, settled_s: u32) {
    let legs = t.u8(slot, approval::LEGS);
    let response = t.u8(slot, approval::RESPONSE);
    let request_amount = t.u32(slot, approval::REQUEST_AMOUNT);

    // Confirm.
    if t.u8(slot, approval::STATE) == PENDING && legs & AUTH_RECORD_RECEIVED != 0 && response != 0 {
        if response == APPROVED {
            t.set_u8(slot, approval::STATE, OPEN);
            t.set_u32(slot, approval::HOLD, request_amount);
            t.add_i64(ledger, ledger::CONFIRMED_HOLDS, i64::from(request_amount));
        } else {
            t.set_u8(slot, approval::STATE, DECLINED);
        }
        t.set_u32(slot, approval::SETTLED_S, settled_s);
    }

    // Post. State and hold are read as the confirm rule left them.
    if legs & CLEARING_RECEIVED != 0 && t.u32(slot, approval::POSTED) == 0 {
        let state = t.u8(slot, approval::STATE);
        let hold = t.u32(slot, approval::HOLD);
        let clearing_amount = t.u32(slot, approval::CLEARING_AMOUNT);

        let over_cleared = if clearing_amount > request_amount {
            OVER_CLEARED
        } else {
            0
        };
        let (new_state, flags) = match state {
            OPEN => {
                t.add_i64(ledger, ledger::CONFIRMED_HOLDS, -i64::from(hold));
                t.set_u32(slot, approval::HOLD, 0);
                (CLEARED, over_cleared)
            }
            // Version 4: the hold is released already.
            EXPIRED => (EXPIRED, AFTER_END | over_cleared),
            DECLINED => (DECLINED, NO_APPROVAL),
            _ => (CLEARED, NO_APPROVAL),
        };
        t.set_u8(slot, approval::STATE, new_state);
        t.set_u8(slot, approval::FLAGS, flags);
        t.set_u32(slot, approval::POSTED, clearing_amount);
        t.add_i64(ledger, ledger::POSTED_BALANCE, i64::from(clearing_amount));
        t.add_i64(ledger, ledger::CYCLE_PURCHASES, i64::from(clearing_amount));
        t.add_u16(ledger, ledger::CYCLE_PURCHASE_COUNT, 1);
        t.set_u32(slot, approval::SETTLED_S, settled_s);
    }
}

/// The expiry rule on one approval, after the confirm rule and the post rule of a step that closes a day
/// and stands at the stored second `now` (`approval-life-design.md` §5; version 4). An open approval
/// ends when its hold has lasted `term_s` seconds since the step that confirmed it. While it is open,
/// `settled_s` is the second of that step. The second of the step counts, not the end of a closed day.
// @spec NC-GYM-CARD-RULES-LIFE-009, NC-GYM-CARD-RULES-LIFE-010, NC-GYM-CARD-RULES-LIFE-011, NC-GYM-CARD-RULES-LIFE-012, NC-GYM-CARD-RULES-LIFE-013, NC-GYM-CARD-RULES-LIFE-014, NC-GYM-CARD-RULES-LIFE-015, NC-GYM-CARD-RULES-LIFE-016, NC-GYM-CARD-RULES-LIFE-017, NC-GYM-CARD-RULES-LIFE-018, NC-GYM-CARD-RULES-LIFE-019, NC-GYM-CARD-RULES-LIFE-020, NC-GYM-CARD-RULES-LIFE-026
fn expire(t: &mut Table, slot: u64, ledger: u64, now: u32, term_s: i64) {
    let confirmed_s = t.u32(slot, approval::SETTLED_S);
    if t.u8(slot, approval::STATE) != OPEN || i64::from(now) - i64::from(confirmed_s) < term_s {
        return;
    }
    let hold = t.u32(slot, approval::HOLD);
    t.add_i64(ledger, ledger::CONFIRMED_HOLDS, -i64::from(hold));
    t.set_u32(slot, approval::HOLD, 0);
    t.set_u8(slot, approval::STATE, EXPIRED);
    t.set_u32(slot, approval::SETTLED_S, now);
}

/// Credits the payments taken in the window that ends (`rules-design.md` §6.5; version 2). In version 3
/// the numbers that are owed stay owed.
// @spec NC-GYM-CARD-RULES-SETTLE-060, NC-GYM-CARD-RULES-SETTLE-061, NC-GYM-CARD-RULES-SETTLE-062, NC-GYM-CARD-RULES-SETTLE-063, NC-GYM-CARD-RULES-SETTLE-064, NC-GYM-CARD-RULES-SETTLE-065
// @spec NC-GYM-CARD-RULES-SETTLE-092, NC-GYM-CARD-RULES-SETTLE-093
// @spec NC-GYM-CARD-RULES-WIRE-126, NC-GYM-CARD-RULES-WIRE-138, NC-GYM-CARD-RULES-WIRE-148
fn credit_payments(t: &mut Table, plan: &Plan, a: u64) {
    let ledger = plan.ledger(a);
    let stored = t.u48(ledger, ledger::PAYMENTS_WINDOW);
    let owed = if plan.version_3() {
        stored & PAYMENTS_OWED
    } else {
        0
    };
    // Below 2^48, so it fits an i64.
    let credit = (stored - owed) as i64;
    t.add_i64(ledger, ledger::POSTED_BALANCE, -credit);
    t.add_i64(ledger, ledger::CYCLE_PAYMENTS, credit);
    t.set_u48(ledger, ledger::PAYMENTS_WINDOW, owed);
}

/// Takes the closed days one after the other: in version 2 the day's due test, in version 3 with the
/// late fee it brings, then a cycle close when the day is the cycle day of an open account
/// (`rules-design.md` §6.4). An account that has cut all its `C` statements closes no further cycle.
// @spec NC-GYM-CARD-RULES-STMT-005, NC-GYM-CARD-RULES-STMT-006, NC-GYM-CARD-RULES-STMT-007, NC-GYM-CARD-RULES-STMT-008, NC-GYM-CARD-RULES-STMT-010
fn close_days(t: &mut Table, plan: &Plan, a: u64, closed_days: &[ClosedDay], cut_day: u64) {
    let auth = plan.auth(a);
    let open = t.u8(auth, auth::STATUS) == 1;
    let cycle_day = u64::from(t.u8(auth, auth::CYCLE_DAY));
    for closed in closed_days {
        if plan.version_2 {
            test_due_day(t, plan, a, closed.day);
        }
        let cycles_closed = u64::from(t.u16(plan.ledger(a), ledger::CYCLES_CLOSED));
        if open && closed.day_of_month == cycle_day && cycles_closed < plan.cycles {
            close_cycle(t, plan, a, cycle_day, closed.day, cut_day);
        }
    }
}

/// Marks the account when `day` is the due day of its last statement and the payments credited since
/// that was cut do not reach its minimum (`rules-design.md` §6.5; version 2). In version 3 a missed
/// minimum also costs a late fee.
// @spec NC-GYM-CARD-RULES-STMT-045, NC-GYM-CARD-RULES-STMT-046, NC-GYM-CARD-RULES-STMT-047, NC-GYM-CARD-RULES-STMT-048, NC-GYM-CARD-RULES-STMT-049, NC-GYM-CARD-RULES-STMT-050, NC-GYM-CARD-RULES-STMT-051, NC-GYM-CARD-RULES-STMT-052, NC-GYM-CARD-RULES-WIRE-140
fn test_due_day(t: &mut Table, plan: &Plan, a: u64, day: u64) {
    let ledger = plan.ledger(a);
    let cycles_closed = t.u16(ledger, ledger::CYCLES_CLOSED);
    let Some(last) = plan.last_statement(a, cycles_closed) else {
        return;
    };
    let minimum_due = i64::from(t.u32(last, statement::MINIMUM_DUE));
    if u64::from(t.u32(last, statement::DUE_DAY)) == day
        && t.i64(ledger, ledger::CYCLE_PAYMENTS) < minimum_due
    {
        t.set_u8(ledger, ledger::PAST_DUE, 1);
        if let Some(amounts) = plan.late_fees {
            charge_late_fee(t, plan, a, u64::from(cycles_closed), amounts);
        }
    }
}

/// Charges account `a` for missing the minimum of its last statement, that of cycle `current - 1`
/// (`rules-design.md` §6.6; version 3). The repeat amount applies when one of the statements of the
/// six cycles before the current one shows a late fee; the account's first statement is that of cycle
/// 0. The whole minimum that was missed is the upper limit.
// @spec NC-GYM-CARD-RULES-SETTLE-069, NC-GYM-CARD-RULES-SETTLE-070, NC-GYM-CARD-RULES-SETTLE-071, NC-GYM-CARD-RULES-SETTLE-072, NC-GYM-CARD-RULES-SETTLE-073, NC-GYM-CARD-RULES-SETTLE-074, NC-GYM-CARD-RULES-SETTLE-075, NC-GYM-CARD-RULES-SETTLE-076, NC-GYM-CARD-RULES-SETTLE-091
// @spec NC-GYM-CARD-RULES-STMT-062, NC-GYM-CARD-RULES-WIRE-145, NC-GYM-CARD-RULES-WIRE-146, NC-GYM-CARD-RULES-WIRE-147
fn charge_late_fee(t: &mut Table, plan: &Plan, a: u64, current: u64, amounts: LateFees) {
    let repeated = (current.saturating_sub(REPEAT_CYCLES)..current)
        .any(|c| t.u16(plan.statement(a, c), statement::LATE_FEE) != 0);
    let amount = if repeated {
        amounts.repeat
    } else {
        amounts.first
    };
    let missed = t.u32(plan.statement(a, current - 1), statement::MINIMUM_DUE);
    // An accepted amount is at most 65,535, so the lesser of the two fits.
    let late_fee = amount.min(missed) as u16;
    let ledger = plan.ledger(a);
    t.set_u16(ledger, ledger::CYCLE_LATE_FEE, late_fee);
    t.add_i64(ledger, ledger::POSTED_BALANCE, i64::from(late_fee));
}

/// Cuts the account's next statement and starts its next cycle (`rules-design.md` §6.4). At version 5
/// the count of its requests starts again (`mid-year-rule-design.md` §6).
// @spec NC-GYM-CARD-RULES-STMT-009, NC-GYM-CARD-RULES-STMT-011, NC-GYM-CARD-RULES-STMT-012, NC-GYM-CARD-RULES-STMT-013, NC-GYM-CARD-RULES-STMT-014, NC-GYM-CARD-RULES-STMT-015, NC-GYM-CARD-RULES-STMT-016, NC-GYM-CARD-RULES-STMT-017, NC-GYM-CARD-RULES-STMT-018, NC-GYM-CARD-RULES-STMT-019, NC-GYM-CARD-RULES-STMT-020, NC-GYM-CARD-RULES-STMT-021, NC-GYM-CARD-RULES-STMT-022, NC-GYM-CARD-RULES-STMT-023, NC-GYM-CARD-RULES-STMT-024, NC-GYM-CARD-RULES-STMT-025, NC-GYM-CARD-RULES-STMT-026, NC-GYM-CARD-RULES-STMT-027, NC-GYM-CARD-RULES-STMT-028, NC-GYM-CARD-RULES-STMT-035
// @spec NC-GYM-CARD-RULES-STMT-036, NC-GYM-CARD-RULES-STMT-037, NC-GYM-CARD-RULES-STMT-040, NC-GYM-CARD-RULES-STMT-041, NC-GYM-CARD-RULES-STMT-042, NC-GYM-CARD-RULES-STMT-043, NC-GYM-CARD-RULES-STMT-044, NC-GYM-CARD-RULES-WIRE-139
// @spec NC-GYM-CARD-RULES-STMT-057, NC-GYM-CARD-RULES-STMT-058, NC-GYM-CARD-RULES-STMT-061
// @spec NC-GYM-CARD-RULES-LIMIT-039, NC-GYM-CARD-RULES-LIMIT-040, NC-GYM-CARD-RULES-LIMIT-041
fn close_cycle(t: &mut Table, plan: &Plan, a: u64, cycle_day: u64, closing_day: u64, cut_day: u64) {
    let ledger = plan.ledger(a);
    let c = t.u16(ledger, ledger::CYCLES_CLOSED);
    let slot = plan.statement(a, u64::from(c));
    let new_balance = t.i64(ledger, ledger::POSTED_BALANCE);
    let previous_balance = match c {
        0 => 0,
        _ => t.i64(plan.statement(a, u64::from(c) - 1), statement::NEW_BALANCE),
    };
    t.set_i64(slot, statement::PREVIOUS_BALANCE, previous_balance);
    t.set_i64(
        slot,
        statement::PURCHASES,
        t.i64(ledger, ledger::CYCLE_PURCHASES),
    );
    t.set_i64(slot, statement::NEW_BALANCE, new_balance);
    t.set_u32(slot, statement::CLOSING_DAY, closing_day as u32);
    t.set_u32(slot, statement::CUT_DAY, cut_day as u32);
    t.set_u32(slot, statement::DUE_DAY, due_day(cycle_day, cut_day) as u32);
    t.set_u16(
        slot,
        statement::PURCHASE_COUNT,
        t.u16(ledger, ledger::CYCLE_PURCHASE_COUNT),
    );
    t.set_u16(slot, statement::CYCLE_INDEX, c);
    t.set_u8(slot, statement::STATUS, 1);

    t.set_i64(ledger, ledger::CYCLE_PURCHASES, 0);
    t.set_u16(ledger, ledger::CYCLE_PURCHASE_COUNT, 0);
    t.add_u16(ledger, ledger::CYCLES_CLOSED, 1);

    // The late fee of the cycle that closes, already part of the balance; 0 below version 3.
    let late_fee = if plan.version_3() {
        t.u16(ledger, ledger::CYCLE_LATE_FEE)
    } else {
        0
    };
    if plan.version_3() {
        t.set_u16(slot, statement::LATE_FEE, late_fee);
        t.set_u16(ledger, ledger::CYCLE_LATE_FEE, 0);
    }
    if plan.version_2 {
        let payments = t.i64(ledger, ledger::CYCLE_PAYMENTS);
        let past_due = t.u8(ledger, ledger::PAST_DUE) == 1;
        t.set_i64(slot, statement::PAYMENTS, payments);
        t.set_u32(
            slot,
            statement::MINIMUM_DUE,
            minimum_due(new_balance, late_fee),
        );
        t.set_u8(slot, statement::FLAGS, if past_due { PAST_DUE } else { 0 });
        t.set_i64(ledger, ledger::CYCLE_PAYMENTS, 0);
        t.set_u8(ledger, ledger::PAST_DUE, 0);
    }
    if plan.request_limits {
        t.set_u16(plan.auth(a), auth::CYCLE_REQUESTS, 0);
    }
}

/// The minimum payment for a statement's new balance and late fee (`rules-design.md` §6.5; version 2,
/// where the late fee is 0, and version 3).
// @spec NC-GYM-CARD-RULES-STMT-038, NC-GYM-CARD-RULES-STMT-039, NC-GYM-CARD-RULES-STMT-059, NC-GYM-CARD-RULES-STMT-060
fn minimum_due(balance: i64, late_fee: u16) -> u32 {
    if balance <= 0 {
        return 0;
    }
    let asked = (balance / 100 + i64::from(late_fee)).max(MINIMUM_FLOOR);
    asked.min(balance).min(MAX_AMOUNT) as u32
}

/// The earliest day at least 21 days after the cut that falls on the account's due day of the month.
/// That day lies between 1 and 28 for every accepted cycle day, so 31 days in a row contain it.
// @spec NC-GYM-CARD-RULES-STMT-031, NC-GYM-CARD-RULES-STMT-032
fn due_day(cycle_day: u64, cut_day: u64) -> u64 {
    let due_day_of_month = if cycle_day <= 5 {
        cycle_day + 23
    } else {
        cycle_day - 5
    };
    let mut day = cut_day + 21;
    while civil(day).day_of_month != due_day_of_month {
        day += 1;
    }
    day
}

/// `rules-design.md` §6.1, step 3.3.
// @spec NC-GYM-CARD-RULES-SETTLE-050, NC-GYM-CARD-RULES-SETTLE-066
fn derive_open_to_buy(t: &mut Table, plan: &Plan, a: u64) {
    let (auth, ledger) = (plan.auth(a), plan.ledger(a));
    let open_to_buy = i64::from(t.u32(auth, auth::CREDIT_LIMIT))
        .wrapping_sub(t.i64(ledger, ledger::POSTED_BALANCE))
        .wrapping_sub(t.i64(ledger, ledger::CONFIRMED_HOLDS));
    t.set_i64(auth, auth::OPEN_TO_BUY, open_to_buy);
}

struct ClosedDay {
    day: u64,
    day_of_month: u64,
}

struct Civil {
    /// 1 to 31.
    day_of_month: u64,
    /// Number of the calendar month, counted without a gap.
    month: u64,
}

/// The proleptic Gregorian date of an epoch day. Years are counted from 1 March, so that the leap day
/// is the last day of a year; 400 such years have 146,097 days, and 1970-01-01 is day 719,468 of the
/// count that begins on 1 March of the year 0.
// @spec NC-GYM-CARD-RULES-WIRE-015
fn civil(epoch_day: u64) -> Civil {
    let days = epoch_day + 719_468;
    let (era, day_of_era) = (days / 146_097, days % 146_097);
    let year_of_era =
        (day_of_era - day_of_era / 1_460 + day_of_era / 36_524 - day_of_era / 146_096) / 365;
    let day_of_year = day_of_era - (365 * year_of_era + year_of_era / 4 - year_of_era / 100);
    // March is month 0; the months from March on have 31, 30, 31, 30, 31 days, over and over.
    let month_of_year = (5 * day_of_year + 2) / 153;
    Civil {
        day_of_month: day_of_year - (153 * month_of_year + 2) / 5 + 1,
        month: 12 * (400 * era + year_of_era) + month_of_year,
    }
}

const WORLD: u64 = 0;

/// The slot ids (`rules-design.md` §2.4).
struct Plan {
    accounts: u64,
    approvals: u64,
    /// `C`, the number of calendar months with a day in the range.
    cycles: u64,
    /// The run follows rules version 2 or a later one: payments, minimum payment, due test.
    version_2: bool,
    /// The two amounts where the run follows version 3, the late fee; `None` below it.
    late_fees: Option<LateFees>,
    /// Version 5: a cycle close starts the count of an account's requests again.
    request_limits: bool,
    /// The term of a hold in seconds, `HOLD_DAYS` days, where the run follows version 4; `None` below
    /// it, where no hold ends but by its clearing.
    hold_term_s: Option<i64>,
}

/// The run parameters of the late fee, in cents, each at most 65,535.
#[derive(Clone, Copy)]
struct LateFees {
    /// `LATE_FEE_FIRST`.
    first: u32,
    /// `LATE_FEE_REPEAT`.
    repeat: u32,
}

// @spec NC-GYM-CARD-RULES-WIRE-010, NC-GYM-CARD-RULES-WIRE-025, NC-GYM-CARD-RULES-WIRE-026, NC-GYM-CARD-RULES-WIRE-027, NC-GYM-CARD-RULES-WIRE-028, NC-GYM-CARD-RULES-WIRE-029, NC-GYM-CARD-RULES-WIRE-030, NC-GYM-CARD-RULES-WIRE-031
impl Plan {
    fn new(params: &Params) -> Plan {
        let first_day = u64::from(params.start_day);
        let last_day = first_day + u64::from(params.days) - 1;
        Plan {
            accounts: u64::from(params.accounts),
            approvals: u64::from(params.approvals),
            cycles: civil(last_day).month - civil(first_day).month + 1,
            version_2: params.rules_version >= 2,
            request_limits: params.rules_version >= 5,
            late_fees: (params.rules_version >= 3).then_some(LateFees {
                first: params.late_fee_first,
                repeat: params.late_fee_repeat,
            }),
            hold_term_s: (params.rules_version >= 4)
                .then_some(i64::from(params.hold_days) * SECONDS_PER_DAY as i64),
        }
    }

    /// The run follows rules version 3: the late fee, and payment numbers that are owed.
    fn version_3(&self) -> bool {
        self.late_fees.is_some()
    }

    fn auth(&self, a: u64) -> u64 {
        1 + a
    }

    fn ledger(&self, a: u64) -> u64 {
        1 + self.accounts + a
    }

    fn statement(&self, a: u64, c: u64) -> u64 {
        1 + 2 * self.accounts + a * self.cycles + c
    }

    /// The slot of the statement cut last by an account with this `cycles_closed`; `None` when it is 0
    /// or above `C`.
    fn last_statement(&self, a: u64, cycles_closed: u16) -> Option<u64> {
        let cycles_closed = u64::from(cycles_closed);
        (1..=self.cycles)
            .contains(&cycles_closed)
            .then(|| self.statement(a, cycles_closed - 1))
    }

    fn approval(&self, a: u64, n: u64) -> u64 {
        1 + 2 * self.accounts + self.accounts * self.cycles + a * self.approvals + n
    }
}

fn read<const W: usize>(table: &[u8], slot: u64, offset: usize) -> [u8; W] {
    let at = 64 * slot as usize + offset;
    let mut value = [0; W];
    value.copy_from_slice(&table[at..at + W]);
    value
}

/// The table by slot and byte offset, little-endian. Every `add` wraps.
// @spec NC-GYM-CARD-RULES-WIRE-102, NC-GYM-CARD-RULES-WIRE-103, NC-GYM-CARD-RULES-WIRE-104, NC-GYM-CARD-RULES-WIRE-105, NC-GYM-CARD-RULES-WIRE-106, NC-GYM-CARD-RULES-WIRE-123
struct Table<'a> {
    bytes: &'a mut [u8],
}

impl Table<'_> {
    fn read<const W: usize>(&self, slot: u64, offset: usize) -> [u8; W] {
        read(self.bytes, slot, offset)
    }

    fn write<const W: usize>(&mut self, slot: u64, offset: usize, value: [u8; W]) {
        let at = 64 * slot as usize + offset;
        self.bytes[at..at + W].copy_from_slice(&value);
    }

    fn u8(&self, slot: u64, offset: usize) -> u8 {
        u8::from_le_bytes(self.read(slot, offset))
    }
    fn u16(&self, slot: u64, offset: usize) -> u16 {
        u16::from_le_bytes(self.read(slot, offset))
    }
    fn u32(&self, slot: u64, offset: usize) -> u32 {
        u32::from_le_bytes(self.read(slot, offset))
    }
    fn u48(&self, slot: u64, offset: usize) -> u64 {
        let [a, b, c, d, e, f] = self.read(slot, offset);
        u64::from_le_bytes([a, b, c, d, e, f, 0, 0])
    }
    fn u64(&self, slot: u64, offset: usize) -> u64 {
        u64::from_le_bytes(self.read(slot, offset))
    }
    fn i64(&self, slot: u64, offset: usize) -> i64 {
        i64::from_le_bytes(self.read(slot, offset))
    }

    fn set_u8(&mut self, slot: u64, offset: usize, value: u8) {
        self.write(slot, offset, value.to_le_bytes());
    }
    fn set_u16(&mut self, slot: u64, offset: usize, value: u16) {
        self.write(slot, offset, value.to_le_bytes());
    }
    fn set_u32(&mut self, slot: u64, offset: usize, value: u32) {
        self.write(slot, offset, value.to_le_bytes());
    }
    fn set_u64(&mut self, slot: u64, offset: usize, value: u64) {
        self.write(slot, offset, value.to_le_bytes());
    }
    fn set_i64(&mut self, slot: u64, offset: usize, value: i64) {
        self.write(slot, offset, value.to_le_bytes());
    }

    /// The two highest bytes of `value` are not written.
    fn set_u48(&mut self, slot: u64, offset: usize, value: u64) {
        let [a, b, c, d, e, f, _, _] = value.to_le_bytes();
        self.write(slot, offset, [a, b, c, d, e, f]);
    }

    fn add_u16(&mut self, slot: u64, offset: usize, value: u16) {
        self.set_u16(slot, offset, self.u16(slot, offset).wrapping_add(value));
    }
    fn add_u32(&mut self, slot: u64, offset: usize, value: u32) {
        self.set_u32(slot, offset, self.u32(slot, offset).wrapping_add(value));
    }
    fn add_i64(&mut self, slot: u64, offset: usize, value: i64) {
        self.set_i64(slot, offset, self.i64(slot, offset).wrapping_add(value));
    }
}

#[cfg(test)]
mod tests;
