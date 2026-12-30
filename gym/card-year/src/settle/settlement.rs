// lane: settle
//! [`Settlement`] (`engine-design.md` §4; `rules-design.md` §6).
//!
//! `SETTLE` and `STMT` ids below are facets of `NC-GYM-CARD-RULES`.

use crate::run::assemble::addressed::{note, Noting, Visits, COMPARED_WITH_THE_SCAN};
use crate::wire::{
    day_of, dom, flags, legs, log_entry, response, state, statement_flags, ApprovalSlot, AuthSlot, LateFees, LedgerSlot, RunConstants,
    StatementSlot, WorldSlot, ACCOUNT_IS_OPEN, ACCOUNT_IS_PAST_DUE, DAY_S, LATE_FEE_CYCLES, LOG_ENTRIES, MAX_AMOUNT,
    MINIMUM_PAYMENT_DIVISOR, MINIMUM_PAYMENT_FLOOR, STATEMENT_IS_CUT,
};
use nanocrick::{SlotRef, Source, StateTable, TickHandler};
use std::ops::Range;

/// Least number of days from the delivery of a statement to its due day (`rules-design.md` §6.4).
const MIN_DAYS_TO_PAY: u32 = 21;

/// Performs `rules-design.md` §6, from rules version 4 on `approval-life-design.md` §5 and from version 5 on
/// `mid-year-rule-design.md` §6 at every accepted TICK. What it
/// remembers decides which approvals it visits and nothing else, so its writes are a function of the TICK's timestamp
/// and the table (§4.1, §4.2; TICK-001 to TICK-038; facets `SETTLE`, `STMT`, `LIFE` and `LIMIT` of the rules leaf).
pub struct Settlement {
    constants: RunConstants,
    visits: Visits,
    /// Approvals visited by the last settlement step.
    visited: u64,
}

impl Settlement {
    /// A handler without a source: it visits every approval at every effective TICK, so it gives the result of the
    /// rules for any table (§4.1).
    pub fn new(constants: RunConstants) -> Settlement {
        Settlement { constants, visits: Visits::everything(), visited: 0 }
    }

    /// The handler for a run that reads `source`, and the source to give to the pipeline in its place (§4.1).
    // @spec NC-GYM-CARD-ENGINE-SETTLE-070, NC-GYM-CARD-ENGINE-SETTLE-071
    pub fn with_source<S: Source>(constants: RunConstants, source: S) -> (Noting<S>, Settlement) {
        let (source, visits) = note(source, &constants);
        (source, Settlement { constants, visits, visited: 0 })
    }

    /// How many approvals the last settlement step visited.
    pub fn visited(&self) -> u64 {
        self.visited
    }
}

/// Shows the run constants alone: what a handler remembers changes nothing it writes.
impl core::fmt::Debug for Settlement {
    fn fmt(&self, f: &mut core::fmt::Formatter<'_>) -> core::fmt::Result {
        f.debug_struct("Settlement").field("constants", &self.constants).finish_non_exhaustive()
    }
}

impl TickHandler for Settlement {
    /// Panics on the two bounds of §4.3, before it writes a byte, and on nothing else (TICK-011, TICK-012,
    /// TICK-014, TICK-015). `tick_id` is not used (TICK-006).
    // @spec NC-GYM-CARD-ENGINE-TICK-001, NC-GYM-CARD-ENGINE-TICK-002, NC-GYM-CARD-ENGINE-TICK-003, NC-GYM-CARD-ENGINE-TICK-004, NC-GYM-CARD-ENGINE-TICK-006, NC-GYM-CARD-ENGINE-TICK-007, NC-GYM-CARD-ENGINE-TICK-008, NC-GYM-CARD-ENGINE-TICK-009, NC-GYM-CARD-ENGINE-TICK-010, NC-GYM-CARD-ENGINE-TICK-013, NC-GYM-CARD-ENGINE-TICK-014, NC-GYM-CARD-ENGINE-TICK-015, NC-GYM-CARD-ENGINE-TICK-016, NC-GYM-CARD-ENGINE-TICK-017, NC-GYM-CARD-ENGINE-TICK-018, NC-GYM-CARD-ENGINE-TICK-019
    // @spec NC-GYM-CARD-RULES-SETTLE-001, NC-GYM-CARD-RULES-SETTLE-002, NC-GYM-CARD-RULES-SETTLE-003, NC-GYM-CARD-RULES-SETTLE-004, NC-GYM-CARD-RULES-SETTLE-005, NC-GYM-CARD-RULES-SETTLE-006
    fn on_tick(&mut self, _tick_id: u64, timestamp_ns: u64, state: &StateTable) {
        let step = Step { k: &self.constants, table: state, now: timestamp_ns };
        let mut world = step.world();
        let last = world.last_settle_ns();
        if (step.k.start_ns()..=step.k.end_ns()).contains(&timestamp_ns) && timestamp_ns > last {
            let settled = step.settle(last, self.visits.take());
            self.visits.settled(settled.due);
            self.visited = settled.visited;
        } else {
            world.set_run_tag(step.k.run_tag());
            world.set_ticks_ignored(world.ticks_ignored().wrapping_add(1));
        }
    }
}

impl Settlement {
    /// The constants this handler works with, those the operators beside it were given.
    pub fn constants(&self) -> &RunConstants {
        &self.constants
    }
}

/// What the approvals of a step came to.
#[derive(Clone, Copy, Default)]
struct Settled {
    /// Approvals visited.
    visited: u64,
    /// Whether one of them is still due.
    due: bool,
}

/// One TICK over one table.
struct Step<'a> {
    k: &'a RunConstants,
    table: &'a StateTable,
    /// `S`.
    now: u64,
}

impl<'a> Step<'a> {
    fn world(&self) -> WorldSlot<SlotRef<'a>> {
        WorldSlot(self.table.slot(0))
    }
    fn auth(&self, account: u32) -> AuthSlot<SlotRef<'a>> {
        AuthSlot(self.table.slot(self.k.auth(account)))
    }
    fn ledger(&self, account: u32) -> LedgerSlot<SlotRef<'a>> {
        LedgerSlot(self.table.slot(self.k.ledger(account)))
    }
    fn statement(&self, account: u32, cycle: u32) -> StatementSlot<SlotRef<'a>> {
        StatementSlot(self.table.slot(self.k.statement(account, cycle)))
    }
    fn approval(&self, account: u32, request: u32) -> ApprovalSlot<SlotRef<'a>> {
        ApprovalSlot(self.table.slot(self.k.approval(account, request)))
    }

    /// Whether the run follows rules version 2 or higher. Where it does not, no field of version 2 is read or written.
    fn has_payments(&self) -> bool {
        self.k.rules_version() >= 2
    }

    /// The settlement step of an effective TICK in the order of `rules-design.md` §6.1; `last` is
    /// `WORLD.last_settle_ns` before it, `listed` the approval slots to visit beside those of the windows, ascending,
    /// or `None` for all.
    // @spec NC-GYM-CARD-RULES-SETTLE-007, NC-GYM-CARD-RULES-SETTLE-008, NC-GYM-CARD-RULES-SETTLE-009, NC-GYM-CARD-RULES-SETTLE-010, NC-GYM-CARD-RULES-SETTLE-011, NC-GYM-CARD-RULES-SETTLE-057
    // @spec NC-GYM-CARD-RULES-STMT-001, NC-GYM-CARD-RULES-STMT-002, NC-GYM-CARD-RULES-STMT-003, NC-GYM-CARD-RULES-STMT-004
    fn settle(&self, last: u64, listed: Option<&[u32]>) -> Settled {
        let from = if last == 0 { self.k.start_ns() } else { last };
        let closed = day_of(from)..day_of(self.now);
        self.assert_bounds();
        if let (true, Some(listed)) = (COMPARED_WITH_THE_SCAN, listed) {
            self.assert_listed(listed);
        }

        let (mut breaks, mut settled, mut listed) = (0u32, Settled::default(), listed);
        for account in 0..self.k.accounts() {
            let window = self.window(account);
            breaks = breaks.wrapping_add(u32::from(self.close_window(account)));
            if let Some(slots) = &mut listed {
                // The blocks follow one another in account order, and so do the slots.
                let end = u64::from(self.k.approval(account, 0)) + u64::from(self.k.approvals());
                let (own, others) = slots.split_at(slots.partition_point(|&slot| u64::from(slot) < end));
                let beside = own.iter().filter_map(|&slot| self.k.request_in_block(account, slot)).filter(|n| !window.contains(n));
                self.settle_approvals(account, (window.start..window.end).chain(beside), &mut settled);
                *slots = others;
            } else {
                self.settle_approvals(account, 0..self.k.approvals(), &mut settled);
            }
            if let (false, Some(hold_days)) = (closed.is_empty(), self.k.hold_days()) {
                self.end_holds(account, hold_days);
            }
            if self.has_payments() {
                self.credit_payments(account);
            }
        }
        for day in closed.start..closed.end {
            if self.has_payments() {
                self.test_due_day(day);
            }
            self.close_day(day);
        }
        for account in 0..self.k.accounts() {
            self.derive_open_to_buy(account);
        }
        let mut world = self.world();
        world.set_run_tag(self.k.run_tag());
        world.set_last_settle_ns(self.now);
        world.set_windows_settled(world.windows_settled().wrapping_add(1));
        world.set_days_closed(world.days_closed().wrapping_add(closed.end - closed.start));
        world.set_recon_breaks(world.recon_breaks().wrapping_add(breaks));
        if COMPARED_WITH_THE_SCAN && listed.is_some() {
            self.assert_none_left_due();
        }
        settled
    }

    /// The second check on the index (§4.1): no visit that was needed is missing. A visit leaves an approval due only
    /// when it posted a clearing of 0 cents.
    // @spec NC-GYM-CARD-ENGINE-SETTLE-076
    fn assert_none_left_due(&self) {
        for account in 0..self.k.accounts() {
            for n in 0..self.k.approvals() {
                let approval = self.approval(account, n);
                assert!(
                    !confirms(&approval) && (!posts(&approval) || approval.clearing_amount() == 0),
                    "approval slot {} is still due after the visits of the TICK of timestamp {}",
                    self.k.approval(account, n),
                    self.now
                );
            }
        }
    }

    /// The request numbers of the account's window.
    fn window(&self, account: u32) -> Range<u32> {
        let auth = self.auth(account);
        u32::from(auth.window_base())..u32::from(auth.window_next())
    }

    /// The first check on the index (§4.1): every approval that a full scan finds due lies in its account's window or is
    /// listed. Before the first write.
    // @spec NC-GYM-CARD-ENGINE-SETTLE-076
    fn assert_listed(&self, listed: &[u32]) {
        for account in 0..self.k.accounts() {
            let window = self.window(account);
            for n in (0..self.k.approvals()).filter(|n| !window.contains(n)) {
                let slot = self.k.approval(account, n);
                assert!(
                    !is_due(&self.approval(account, n)) || listed.binary_search(&slot).is_ok(),
                    "approval slot {slot} is due at the TICK of timestamp {} and no record or window named it",
                    self.now
                );
            }
        }
    }

    /// The two bounds of `engine-design.md` §4.3, for every account, open or not, and before the first write.
    /// No rule leaves a table beyond them.
    // @spec NC-GYM-CARD-ENGINE-TICK-011, NC-GYM-CARD-ENGINE-TICK-012, NC-GYM-CARD-ENGINE-TICK-014
    fn assert_bounds(&self) {
        for account in 0..self.k.accounts() {
            let auth = self.auth(account);
            let (base, next) = (u32::from(auth.window_base()), u32::from(auth.window_next()));
            assert!(
                base <= next && next <= self.k.approvals(),
                "account {account}: window_base {base} <= window_next {next} <= N = {} does not hold",
                self.k.approvals()
            );
            let cut = u32::from(self.ledger(account).cycles_closed());
            assert!(
                cut <= self.k.statements(),
                "account {account}: {cut} statements cut exceed C = {}",
                self.k.statements()
            );
        }
    }

    /// The window close of §6.2. Returns whether the provisional holds differ from the approved records.
    // @spec NC-GYM-CARD-RULES-SETTLE-012, NC-GYM-CARD-RULES-SETTLE-013, NC-GYM-CARD-RULES-SETTLE-014, NC-GYM-CARD-RULES-SETTLE-015, NC-GYM-CARD-RULES-SETTLE-016, NC-GYM-CARD-RULES-SETTLE-017, NC-GYM-CARD-RULES-SETTLE-018, NC-GYM-CARD-RULES-SETTLE-019, NC-GYM-CARD-RULES-SETTLE-020, NC-GYM-CARD-RULES-SETTLE-021, NC-GYM-CARD-RULES-SETTLE-022, NC-GYM-CARD-RULES-LIMIT-038
    fn close_window(&self, account: u32) -> bool {
        let mut auth = self.auth(account);
        let (base, next, log) = (u32::from(auth.window_base()), u32::from(auth.window_next()), auth.decision_log());
        for n in base..next {
            let code = match log_entry(log, n - base) {
                response::NONE => response::UNLOGGED,
                code => code,
            };
            self.approval(account, n).set_response(code);
        }
        // Over the whole log, also past `window_next`, but never past the account's block.
        let mut recorded = 0u64;
        for n in base..(base + LOG_ENTRIES).min(self.k.approvals()) {
            if log_entry(log, n - base) == response::APPROVED {
                let approval = self.approval(account, n);
                if approval.legs() & legs::AUTH_RECORD != 0 {
                    recorded += u64::from(approval.request_amount());
                }
            }
        }
        let broken = recorded != u64::from(auth.holds_window());
        auth.set_decision_log(0);
        auth.set_holds_window(0);
        auth.set_window_base(auth.window_next());
        broken
    }

    /// The confirm rule and the post rule of §6.3 for each of these approvals of the account, each request once.
    /// Their order does not matter: they share the account's sums and nothing else.
    // @spec NC-GYM-CARD-ENGINE-TICK-005, NC-GYM-CARD-RULES-SETTLE-046, NC-GYM-CARD-RULES-SETTLE-047, NC-GYM-CARD-RULES-SETTLE-048, NC-GYM-CARD-RULES-SETTLE-049, NC-GYM-CARD-RULES-SETTLE-058
    fn settle_approvals(&self, account: u32, requests: impl Iterator<Item = u32>, settled: &mut Settled) {
        let mut ledger = self.ledger(account);
        let second = self.k.stored_second(self.now);
        for n in requests {
            let mut approval = self.approval(account, n);
            let confirmed = confirm(&mut approval, &mut ledger);
            let posted = post(&mut approval, &mut ledger, self.k.rules_version());
            if confirmed || posted {
                approval.set_settled_s(second);
                settled.due |= is_due(&approval);
            }
            settled.visited = settled.visited.wrapping_add(1);
        }
    }

    /// The expiry rule (`approval-life-design.md` §5) for every approval of the account, at a step that closes a day: no leg
    /// announces the end of a term. An approval to which the confirm or the post rule still applies, which only a missed
    /// visit leaves, stays as it is.
    // @spec NC-GYM-CARD-ENGINE-TICK-031, NC-GYM-CARD-ENGINE-TICK-032, NC-GYM-CARD-ENGINE-TICK-033, NC-GYM-CARD-ENGINE-TICK-034, NC-GYM-CARD-ENGINE-SETTLE-087, NC-GYM-CARD-ENGINE-SETTLE-088
    // @spec NC-GYM-CARD-RULES-LIFE-009, NC-GYM-CARD-RULES-LIFE-010, NC-GYM-CARD-RULES-LIFE-011, NC-GYM-CARD-RULES-LIFE-012, NC-GYM-CARD-RULES-LIFE-013, NC-GYM-CARD-RULES-LIFE-014, NC-GYM-CARD-RULES-LIFE-015, NC-GYM-CARD-RULES-LIFE-016, NC-GYM-CARD-RULES-LIFE-017, NC-GYM-CARD-RULES-LIFE-018, NC-GYM-CARD-RULES-LIFE-019, NC-GYM-CARD-RULES-LIFE-020
    fn end_holds(&self, account: u32, hold_days: u32) {
        let mut ledger = self.ledger(account);
        let (second, term) = (self.k.stored_second(self.now), i64::from(hold_days) * i64::from(DAY_S));
        for n in 0..self.k.approvals() {
            let mut approval = self.approval(account, n);
            // The second of the step counts, not the end of the day it closes. The difference is negative for a hold confirmed later.
            let over = approval.state() == state::OPEN && i64::from(second) - i64::from(approval.settled_s()) >= term;
            if over && !is_due(&approval) {
                let released = i64::from(approval.hold());
                ledger.set_confirmed_holds(ledger.confirmed_holds().wrapping_sub(released));
                approval.set_hold(0);
                approval.set_state(state::EXPIRED);
                approval.set_settled_s(second);
            }
        }
    }

    /// The credit of the payments taken in the window (§6.5), whatever the account's status and balance.
    // @spec NC-GYM-CARD-ENGINE-TICK-020, NC-GYM-CARD-ENGINE-TICK-021, NC-GYM-CARD-RULES-SETTLE-060, NC-GYM-CARD-RULES-SETTLE-061, NC-GYM-CARD-RULES-SETTLE-062, NC-GYM-CARD-RULES-SETTLE-063, NC-GYM-CARD-RULES-SETTLE-064, NC-GYM-CARD-RULES-WIRE-023, NC-GYM-CARD-RULES-WIRE-126
    fn credit_payments(&self, account: u32) {
        let mut ledger = self.ledger(account);
        // Below 2^48, so the cast keeps the value. The numbers owed, which share its bytes from version 3 on, are no part of it.
        let paid = ledger.payments_window(self.k.rules_version()) as i64;
        if paid == 0 {
            return;
        }
        ledger.set_posted_balance(ledger.posted_balance().wrapping_sub(paid));
        ledger.set_cycle_payments(ledger.cycle_payments().wrapping_add(paid));
        ledger.set_payments_window(0, self.k.rules_version());
    }

    /// The due tests of one closed day (§6.5): marks each account whose last statement is due on it and whose
    /// credits since are below the minimum payment, and from version 3 on charges it a late fee. Before the day's cycle
    /// closes, which copy and clear the mark and the fee.
    // @spec NC-GYM-CARD-ENGINE-TICK-022, NC-GYM-CARD-ENGINE-TICK-023, NC-GYM-CARD-RULES-STMT-045, NC-GYM-CARD-RULES-STMT-046, NC-GYM-CARD-RULES-STMT-047, NC-GYM-CARD-RULES-STMT-048, NC-GYM-CARD-RULES-STMT-049, NC-GYM-CARD-RULES-STMT-050, NC-GYM-CARD-RULES-STMT-051, NC-GYM-CARD-RULES-STMT-052
    fn test_due_day(&self, day: u32) {
        for account in 0..self.k.accounts() {
            let mut ledger = self.ledger(account);
            let Some(last) = u32::from(ledger.cycles_closed()).checked_sub(1) else {
                continue;
            };
            let statement = self.statement(account, last);
            if statement.due_day() == day && ledger.cycle_payments() < i64::from(statement.minimum_due()) {
                ledger.set_past_due(ACCOUNT_IS_PAST_DUE);
                if let Some(amounts) = self.k.late_fees() {
                    self.charge_late_fee(account, &mut ledger, amounts);
                }
            }
        }
    }

    /// The late fee of an account that has just failed the due test of its last statement (§6.6): the repeat amount when
    /// one of the six cycles before the current one has a fee on its statement, at most the minimum payment missed. It is
    /// owed like a purchase and is none.
    // @spec NC-GYM-CARD-RULES-SETTLE-069, NC-GYM-CARD-RULES-SETTLE-070, NC-GYM-CARD-RULES-SETTLE-071
    fn charge_late_fee(&self, account: u32, ledger: &mut LedgerSlot<SlotRef<'a>>, amounts: LateFees) {
        // At least 1, since a statement was tested.
        let current = u32::from(ledger.cycles_closed());
        let mut before = current.saturating_sub(u32::from(LATE_FEE_CYCLES))..current;
        let amount = amounts.amount(before.any(|cycle| self.statement(account, cycle).late_fee() != 0));
        // The lesser of the two is at most the amount, so the cast keeps the value.
        let fee = u32::from(amount).min(self.statement(account, current - 1).minimum_due()) as u16;
        ledger.set_cycle_late_fee(fee);
        ledger.set_posted_balance(ledger.posted_balance().wrapping_add(i64::from(fee)));
    }

    /// The cycle closes of one closed day (§6.4). An account that has all its `C` statements closes no cycle.
    // @spec NC-GYM-CARD-RULES-STMT-010, NC-GYM-CARD-RULES-STMT-005, NC-GYM-CARD-RULES-STMT-006, NC-GYM-CARD-RULES-STMT-007, NC-GYM-CARD-RULES-STMT-008, NC-GYM-CARD-RULES-STMT-011
    fn close_day(&self, day: u32) {
        let day_of_month = dom(day);
        for account in 0..self.k.accounts() {
            let auth = self.auth(account);
            let closes = auth.status() == ACCOUNT_IS_OPEN && auth.cycle_day() == day_of_month;
            if closes && u32::from(self.ledger(account).cycles_closed()) < self.k.statements() {
                self.cut_statement(account, day, due_day(day_of(self.now), day_of_month));
            }
        }
    }

    /// Cuts the account's next statement and starts a new cycle (§6.4).
    // @spec NC-GYM-CARD-RULES-STMT-009, NC-GYM-CARD-RULES-STMT-012, NC-GYM-CARD-RULES-STMT-013, NC-GYM-CARD-RULES-STMT-014, NC-GYM-CARD-RULES-STMT-015, NC-GYM-CARD-RULES-STMT-016, NC-GYM-CARD-RULES-STMT-017, NC-GYM-CARD-RULES-STMT-018, NC-GYM-CARD-RULES-STMT-019, NC-GYM-CARD-RULES-STMT-020, NC-GYM-CARD-RULES-STMT-021, NC-GYM-CARD-RULES-STMT-022, NC-GYM-CARD-RULES-STMT-023, NC-GYM-CARD-RULES-STMT-024, NC-GYM-CARD-RULES-STMT-025, NC-GYM-CARD-RULES-STMT-026, NC-GYM-CARD-RULES-STMT-027, NC-GYM-CARD-RULES-STMT-028, NC-GYM-CARD-RULES-STMT-035, NC-GYM-CARD-RULES-LIMIT-039, NC-GYM-CARD-RULES-LIMIT-040, NC-GYM-CARD-RULES-LIMIT-041, NC-GYM-CARD-ENGINE-TICK-035, NC-GYM-CARD-ENGINE-TICK-036, NC-GYM-CARD-ENGINE-TICK-037, NC-GYM-CARD-ENGINE-TICK-038
    fn cut_statement(&self, account: u32, closing_day: u32, due_day: u32) {
        let mut ledger = self.ledger(account);
        let c = ledger.cycles_closed();
        let mut statement = self.statement(account, u32::from(c));
        let previous = if c == 0 { 0 } else { self.statement(account, u32::from(c) - 1).new_balance() };
        statement.set_previous_balance(previous);
        statement.set_purchases(ledger.cycle_purchases());
        statement.set_new_balance(ledger.posted_balance());
        statement.set_closing_day(closing_day);
        statement.set_cut_day(day_of(self.now));
        statement.set_due_day(due_day);
        statement.set_purchase_count(ledger.cycle_purchase_count());
        statement.set_cycle_index(c);
        statement.set_status(STATEMENT_IS_CUT);
        if self.has_payments() {
            let late_fee = if self.k.late_fees().is_some() { move_late_fee(&mut statement, &mut ledger) } else { 0 };
            close_payments(&mut statement, &mut ledger, late_fee);
        }
        ledger.set_cycle_purchases(0);
        ledger.set_cycle_purchase_count(0);
        ledger.set_cycles_closed(c.wrapping_add(1));
        if self.k.rules_version() >= 5 {
            self.auth(account).set_cycle_requests(0);
        }
    }

    // @spec NC-GYM-CARD-RULES-SETTLE-050, NC-GYM-CARD-RULES-SETTLE-066
    fn derive_open_to_buy(&self, account: u32) {
        let (mut auth, ledger) = (self.auth(account), self.ledger(account));
        let limit = i64::from(auth.credit_limit());
        auth.set_open_to_buy(limit.wrapping_sub(ledger.posted_balance()).wrapping_sub(ledger.confirmed_holds()));
    }
}

/// Whether the confirm rule or the post rule would apply to the approval as it stands (§4.1).
fn is_due(approval: &ApprovalSlot<SlotRef<'_>>) -> bool {
    confirms(approval) || posts(approval)
}

fn confirms(approval: &ApprovalSlot<SlotRef<'_>>) -> bool {
    approval.state() == state::PENDING && approval.legs() & legs::AUTH_RECORD != 0 && approval.response() != response::NONE
}

fn posts(approval: &ApprovalSlot<SlotRef<'_>>) -> bool {
    approval.legs() & legs::CLEARING != 0 && approval.posted() == 0
}

/// The confirm rule (§6.3). Returns whether it applied.
// @spec NC-GYM-CARD-RULES-SETTLE-023, NC-GYM-CARD-RULES-SETTLE-024, NC-GYM-CARD-RULES-SETTLE-025, NC-GYM-CARD-RULES-SETTLE-026, NC-GYM-CARD-RULES-SETTLE-027, NC-GYM-CARD-RULES-SETTLE-028, NC-GYM-CARD-RULES-SETTLE-029, NC-GYM-CARD-RULES-SETTLE-030, NC-GYM-CARD-RULES-SETTLE-031
fn confirm(approval: &mut ApprovalSlot<SlotRef<'_>>, ledger: &mut LedgerSlot<SlotRef<'_>>) -> bool {
    if approval.state() != state::PENDING || approval.legs() & legs::AUTH_RECORD == 0 {
        return false;
    }
    match approval.response() {
        response::NONE => return false,
        response::APPROVED => {
            let hold = approval.request_amount();
            approval.set_state(state::OPEN);
            approval.set_hold(hold);
            ledger.set_confirmed_holds(ledger.confirmed_holds().wrapping_add(i64::from(hold)));
        }
        _ => approval.set_state(state::DECLINED),
    }
    true
}

/// The post rule (§6.3) on what the confirm rule left. Returns whether it applied.
// @spec NC-GYM-CARD-RULES-SETTLE-032, NC-GYM-CARD-RULES-SETTLE-033, NC-GYM-CARD-RULES-SETTLE-034, NC-GYM-CARD-RULES-SETTLE-035, NC-GYM-CARD-RULES-SETTLE-036, NC-GYM-CARD-RULES-SETTLE-037, NC-GYM-CARD-RULES-SETTLE-038, NC-GYM-CARD-RULES-SETTLE-039, NC-GYM-CARD-RULES-SETTLE-040, NC-GYM-CARD-RULES-SETTLE-041, NC-GYM-CARD-RULES-SETTLE-042, NC-GYM-CARD-RULES-SETTLE-043, NC-GYM-CARD-RULES-SETTLE-044, NC-GYM-CARD-RULES-SETTLE-045, NC-GYM-CARD-RULES-SETTLE-056
// @spec NC-GYM-CARD-RULES-LIFE-021, NC-GYM-CARD-RULES-LIFE-022, NC-GYM-CARD-RULES-LIFE-023, NC-GYM-CARD-RULES-LIFE-024
fn post(approval: &mut ApprovalSlot<SlotRef<'_>>, ledger: &mut LedgerSlot<SlotRef<'_>>, rules_version: u32) -> bool {
    if approval.legs() & legs::CLEARING == 0 || approval.posted() != 0 {
        return false;
    }
    let amount = approval.clearing_amount();
    match approval.state() {
        state::OPEN => {
            ledger.set_confirmed_holds(ledger.confirmed_holds().wrapping_sub(i64::from(approval.hold())));
            approval.set_hold(0);
            approval.set_state(state::CLEARED);
            if amount > approval.request_amount() {
                approval.set_flags(flags::OVER_CLEARED);
            }
        }
        state::PENDING => {
            approval.set_state(state::CLEARED);
            approval.set_flags(flags::NO_APPROVAL);
        }
        state::DECLINED => approval.set_flags(flags::NO_APPROVAL),
        // The hold is released already, and the state is final.
        state::EXPIRED if rules_version >= 4 => {
            let over = if amount > approval.request_amount() { flags::OVER_CLEARED } else { 0 };
            approval.set_flags(flags::AFTER_END | over);
        }
        // No stream leaves a cleared approval that is not posted, or another value.
        _ => {}
    }
    approval.set_posted(amount);
    ledger.set_posted_balance(ledger.posted_balance().wrapping_add(i64::from(amount)));
    ledger.set_cycle_purchases(ledger.cycle_purchases().wrapping_add(i64::from(amount)));
    ledger.set_cycle_purchase_count(ledger.cycle_purchase_count().wrapping_add(1));
    true
}

/// Puts the late fee of the cycle on its statement and begins the next cycle without one (§6.4, from version 3 on).
// @spec NC-GYM-CARD-RULES-STMT-057, NC-GYM-CARD-RULES-STMT-058, NC-GYM-CARD-RULES-STMT-061, NC-GYM-CARD-RULES-STMT-062
fn move_late_fee(statement: &mut StatementSlot<SlotRef<'_>>, ledger: &mut LedgerSlot<SlotRef<'_>>) -> u16 {
    let fee = ledger.cycle_late_fee();
    statement.set_late_fee(fee);
    ledger.set_cycle_late_fee(0);
    fee
}

/// What version 2 adds to a cycle close (§6.4), after the statement has its new balance. `late_fee` is the one on the
/// statement, 0 at version 2.
// @spec NC-GYM-CARD-RULES-STMT-036, NC-GYM-CARD-RULES-STMT-037, NC-GYM-CARD-RULES-STMT-040, NC-GYM-CARD-RULES-STMT-041, NC-GYM-CARD-RULES-STMT-042, NC-GYM-CARD-RULES-STMT-043, NC-GYM-CARD-RULES-STMT-044
fn close_payments(statement: &mut StatementSlot<SlotRef<'_>>, ledger: &mut LedgerSlot<SlotRef<'_>>, late_fee: u16) {
    statement.set_payments(ledger.cycle_payments());
    statement.set_minimum_due(minimum_payment(statement.new_balance(), late_fee));
    statement.set_flags(if ledger.past_due() == ACCOUNT_IS_PAST_DUE { statement_flags::PAST_DUE } else { 0 });
    ledger.set_cycle_payments(0);
    ledger.set_past_due(0);
}

/// The minimum payment for a statement's new balance (§6.5): the greater of the floor and 1% with the late fee
/// on the statement, but never above the balance or the greatest amount of one payment, and 0 when nothing is owed.
// @spec NC-GYM-CARD-RULES-STMT-038, NC-GYM-CARD-RULES-STMT-039, NC-GYM-CARD-RULES-STMT-059, NC-GYM-CARD-RULES-STMT-060
fn minimum_payment(balance: i64, late_fee: u16) -> u32 {
    if balance <= 0 {
        return 0;
    }
    // At most `MAX_AMOUNT`, so the cast keeps the value.
    (balance / MINIMUM_PAYMENT_DIVISOR + i64::from(late_fee)).max(MINIMUM_PAYMENT_FLOOR).min(balance).min(MAX_AMOUNT) as u32
}

/// The first day at least 21 days after the cut that falls on the account's due day of the month (§6.4).
/// `cycle_day` is the day of the month of a closed day, 1 to 31, so that day of the month is 1 to 28 and
/// comes within the next 31 days.
// @spec NC-GYM-CARD-RULES-STMT-031, NC-GYM-CARD-RULES-STMT-032
fn due_day(cut_day: u32, cycle_day: u8) -> u32 {
    let due_dom = if cycle_day <= 5 { cycle_day + 23 } else { cycle_day - 5 };
    let mut day = cut_day + MIN_DAYS_TO_PAY;
    while dom(day) != due_dom {
        day += 1;
    }
    day
}

#[cfg(test)]
#[path = "tests.rs"]
mod tests;
