// lane: settle
//! [`Settlement`] (`engine-design.md` §4; `rules-design.md` §6).
//!
//! `SETTLE` and `STMT` ids below are facets of `NC-GYM-CARD-RULES`.

use crate::wire::{
    day_of, dom, flags, legs, log_entry, response, state, ApprovalSlot, AuthSlot, LedgerSlot, RunConstants, StatementSlot, WorldSlot,
    ACCOUNT_IS_OPEN, LOG_ENTRIES, STATEMENT_IS_CUT,
};
use core::ops::Range;
use nanocrick::{SlotRef, StateTable, TickHandler};

/// Least number of days from the delivery of a statement to its due day (`rules-design.md` §6.4).
const MIN_DAYS_TO_PAY: u32 = 21;

/// Performs `rules-design.md` §6 at every accepted TICK. It holds the run constants and no variable, so
/// its writes are a function of the TICK's timestamp and the table (§4.2; TICK-001 to TICK-016; facets
/// `SETTLE` and `STMT` of the rules leaf).
#[derive(Clone, Debug)]
pub struct Settlement {
    constants: RunConstants,
}

impl Settlement {
    /// The handler for a run (§4.2, §5.1).
    pub fn new(constants: RunConstants) -> Settlement {
        Settlement { constants }
    }
}

impl TickHandler for Settlement {
    /// Panics on the two bounds of §4.3, before it writes a byte, and on nothing else (TICK-011, TICK-012,
    /// TICK-014, TICK-015). `tick_id` is not used (TICK-006).
    // @spec NC-GYM-CARD-ENGINE-TICK-001, NC-GYM-CARD-ENGINE-TICK-002, NC-GYM-CARD-ENGINE-TICK-003, NC-GYM-CARD-ENGINE-TICK-004, NC-GYM-CARD-ENGINE-TICK-006, NC-GYM-CARD-ENGINE-TICK-007, NC-GYM-CARD-ENGINE-TICK-008, NC-GYM-CARD-ENGINE-TICK-009, NC-GYM-CARD-ENGINE-TICK-010, NC-GYM-CARD-ENGINE-TICK-013, NC-GYM-CARD-ENGINE-TICK-014, NC-GYM-CARD-ENGINE-TICK-015, NC-GYM-CARD-ENGINE-TICK-016, NC-GYM-CARD-ENGINE-TICK-017
    // @spec NC-GYM-CARD-RULES-SETTLE-001, NC-GYM-CARD-RULES-SETTLE-002, NC-GYM-CARD-RULES-SETTLE-003, NC-GYM-CARD-RULES-SETTLE-004, NC-GYM-CARD-RULES-SETTLE-005, NC-GYM-CARD-RULES-SETTLE-006
    fn on_tick(&mut self, _tick_id: u64, timestamp_ns: u64, state: &StateTable) {
        let step = Step { k: &self.constants, table: state, now: timestamp_ns };
        let mut world = step.world();
        let last = world.last_settle_ns();
        if (step.k.start_ns()..=step.k.end_ns()).contains(&timestamp_ns) && timestamp_ns > last {
            step.settle(last);
        } else {
            world.set_run_tag(step.k.run_tag());
            world.set_ticks_ignored(world.ticks_ignored().wrapping_add(1));
        }
    }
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

    /// The settlement step of an effective TICK in the order of `rules-design.md` §6.1; `last` is
    /// `WORLD.last_settle_ns` before it.
    // @spec NC-GYM-CARD-RULES-SETTLE-007, NC-GYM-CARD-RULES-SETTLE-008, NC-GYM-CARD-RULES-SETTLE-009, NC-GYM-CARD-RULES-SETTLE-010, NC-GYM-CARD-RULES-SETTLE-011, NC-GYM-CARD-RULES-SETTLE-057
    // @spec NC-GYM-CARD-RULES-STMT-001, NC-GYM-CARD-RULES-STMT-002, NC-GYM-CARD-RULES-STMT-003, NC-GYM-CARD-RULES-STMT-004
    fn settle(&self, last: u64) {
        let from = if last == 0 { self.k.start_ns() } else { last };
        let closed = day_of(from)..day_of(self.now);
        self.assert_bounds(&closed);

        let mut breaks = 0u32;
        for account in 0..self.k.accounts() {
            breaks = breaks.wrapping_add(u32::from(self.close_window(account)));
            self.settle_approvals(account);
        }
        for day in closed.start..closed.end {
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
    }

    /// The two bounds of `engine-design.md` §4.3, for every account and before the first write. Beyond them
    /// the step would write into the slots of another account.
    // @spec NC-GYM-CARD-ENGINE-TICK-011, NC-GYM-CARD-ENGINE-TICK-012, NC-GYM-CARD-ENGINE-TICK-014, NC-GYM-CARD-RULES-STMT-010
    fn assert_bounds(&self, closed: &Range<u32>) {
        // How many closed days fall on each day of the month.
        let mut closes = [0u32; 32];
        for day in closed.start..closed.end {
            closes[usize::from(dom(day))] += 1;
        }
        for account in 0..self.k.accounts() {
            let auth = self.auth(account);
            let (base, next) = (u32::from(auth.window_base()), u32::from(auth.window_next()));
            assert!(
                base <= next && next <= self.k.approvals(),
                "account {account}: window_base {base} <= window_next {next} <= N = {} does not hold",
                self.k.approvals()
            );
            let cut = u32::from(self.ledger(account).cycles_closed());
            let due = match closes.get(usize::from(auth.cycle_day())) {
                Some(&n) if auth.status() == ACCOUNT_IS_OPEN => n,
                _ => 0,
            };
            assert!(
                cut + due <= self.k.statements(),
                "account {account}: {cut} statements cut and {due} more due exceed C = {}",
                self.k.statements()
            );
        }
    }

    /// The window close of §6.2. Returns whether the provisional holds differ from the approved records.
    // @spec NC-GYM-CARD-RULES-SETTLE-012, NC-GYM-CARD-RULES-SETTLE-013, NC-GYM-CARD-RULES-SETTLE-014, NC-GYM-CARD-RULES-SETTLE-015, NC-GYM-CARD-RULES-SETTLE-016, NC-GYM-CARD-RULES-SETTLE-017, NC-GYM-CARD-RULES-SETTLE-018, NC-GYM-CARD-RULES-SETTLE-019, NC-GYM-CARD-RULES-SETTLE-020, NC-GYM-CARD-RULES-SETTLE-021, NC-GYM-CARD-RULES-SETTLE-022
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

    /// The confirm rule and the post rule of §6.3 for each approval of the account.
    // @spec NC-GYM-CARD-ENGINE-TICK-005, NC-GYM-CARD-RULES-SETTLE-046, NC-GYM-CARD-RULES-SETTLE-047, NC-GYM-CARD-RULES-SETTLE-048, NC-GYM-CARD-RULES-SETTLE-049, NC-GYM-CARD-RULES-SETTLE-058
    fn settle_approvals(&self, account: u32) {
        let mut ledger = self.ledger(account);
        let second = self.k.stored_second(self.now);
        for n in 0..self.k.approvals() {
            let mut approval = self.approval(account, n);
            let confirmed = confirm(&mut approval, &mut ledger);
            let posted = post(&mut approval, &mut ledger);
            if confirmed || posted {
                approval.set_settled_s(second);
            }
        }
    }

    /// The cycle closes of one closed day (§6.4).
    // @spec NC-GYM-CARD-RULES-STMT-005, NC-GYM-CARD-RULES-STMT-006, NC-GYM-CARD-RULES-STMT-007, NC-GYM-CARD-RULES-STMT-008, NC-GYM-CARD-RULES-STMT-011
    fn close_day(&self, day: u32) {
        let day_of_month = dom(day);
        for account in 0..self.k.accounts() {
            let auth = self.auth(account);
            if auth.status() == ACCOUNT_IS_OPEN && auth.cycle_day() == day_of_month {
                self.cut_statement(account, day, due_day(day_of(self.now), day_of_month));
            }
        }
    }

    /// Cuts the account's next statement and starts a new cycle (§6.4).
    // @spec NC-GYM-CARD-RULES-STMT-009, NC-GYM-CARD-RULES-STMT-012, NC-GYM-CARD-RULES-STMT-013, NC-GYM-CARD-RULES-STMT-014, NC-GYM-CARD-RULES-STMT-015, NC-GYM-CARD-RULES-STMT-016, NC-GYM-CARD-RULES-STMT-017, NC-GYM-CARD-RULES-STMT-018, NC-GYM-CARD-RULES-STMT-019, NC-GYM-CARD-RULES-STMT-020, NC-GYM-CARD-RULES-STMT-021, NC-GYM-CARD-RULES-STMT-022, NC-GYM-CARD-RULES-STMT-023, NC-GYM-CARD-RULES-STMT-024, NC-GYM-CARD-RULES-STMT-025, NC-GYM-CARD-RULES-STMT-026, NC-GYM-CARD-RULES-STMT-027, NC-GYM-CARD-RULES-STMT-028, NC-GYM-CARD-RULES-STMT-035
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
        ledger.set_cycle_purchases(0);
        ledger.set_cycle_purchase_count(0);
        ledger.set_cycles_closed(c.wrapping_add(1));
    }

    // @spec NC-GYM-CARD-RULES-SETTLE-050
    fn derive_open_to_buy(&self, account: u32) {
        let (mut auth, ledger) = (self.auth(account), self.ledger(account));
        let limit = i64::from(auth.credit_limit());
        auth.set_open_to_buy(limit.wrapping_sub(ledger.posted_balance()).wrapping_sub(ledger.confirmed_holds()));
    }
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
fn post(approval: &mut ApprovalSlot<SlotRef<'_>>, ledger: &mut LedgerSlot<SlotRef<'_>>) -> bool {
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
        // No stream leaves a cleared approval that is not posted, or another value.
        _ => {}
    }
    approval.set_posted(amount);
    ledger.set_posted_balance(ledger.posted_balance().wrapping_add(i64::from(amount)));
    ledger.set_cycle_purchases(ledger.cycle_purchases().wrapping_add(i64::from(amount)));
    ledger.set_cycle_purchase_count(ledger.cycle_purchase_count().wrapping_add(1));
    true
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
