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

/// What an account has at a barrier.
#[derive(Clone, Copy, Default)]
struct Books {
    limit: u16,
    requests: u16,
    cycles: u16,
    past_due: bool,
    late_fee: u16,
    owed: u8,
    payment_next: u16,
}

/// A late fee charged after the barrier before: the cycles whose statements made it another amount than it would be.
struct Charge {
    before: usize,
    account: usize,
    newest: u16,
}

fn slot(table: &[u8], id: u32) -> &[u8; 64] {
    &table.as_chunks::<64>().0[id as usize]
}

impl Facts {
    /// The facts of a stream, with the table of each barrier as `table` gives it, asked for once and in order.
    pub fn of(constants: &RunConstants, records: &[WireRecord], notes: &StreamNotes, table: &mut dyn FnMut(u64) -> Result<Vec<u8>, ProofError>) -> Result<Facts, ProofError> {
        let params = constants.params();
        let mut facts = Facts { start_day: params.start_day, days: params.days, records: records.len() as u64, ..Facts::default() };
        facts.barriers_of(records);
        let limits: BTreeMap<u32, (u64, u16)> = notes.limits.iter().filter_map(|note| if let LimitEvent::Set(value) = note.what { Some((note.account, (note.position, value))) } else { None }).collect();
        facts.limit = Facts::first_limit(notes).and_then(|position| Some((position, facts.barriers.iter().find(|b| b.next > position)?.epoch)));

        let accounts = params.accounts;
        let mut books: Vec<Vec<Books>> = Vec::new();
        let mut charges = Vec::new();
        // By APPROVAL slot, the place of the first barrier at which it is open.
        let mut open: BTreeMap<u32, usize> = BTreeMap::new();
        let mut last = Vec::new();
        for (n, barrier) in facts.barriers.clone().into_iter().enumerate() {
            let now = table(barrier.epoch)?;
            let at: Vec<Books> = (0..accounts).map(|account| books_of(&now, constants, account)).collect();
            if at.iter().any(|b| b.requests > 0) {
                facts.counted.insert(barrier.epoch);
            }
            let unclean = notes.barriers.get(&(barrier.next - 1)).is_some_and(|b| !b.clean);
            if unclean && (0..accounts).any(|account| decides(AuthSlot(slot(&now, constants.auth(account))))) {
                facts.meets(15, barrier.epoch);
            }
            for id in constants.slots(SlotKind::Approval) {
                let id = id as u32;
                let found = ApprovalSlot(slot(&now, id)).state();
                if found == state::OPEN {
                    open.entry(id).or_insert(n);
                } else if let Some(since) = open.remove(&id) {
                    let case = if found == state::CLEARED { 16 } else { 51 };
                    (since..n).for_each(|held| facts.meets(case, facts.barriers[held].epoch));
                }
            }
            if let Some(before) = books.last() {
                charges.extend((0..accounts).filter_map(|account| charge(&now, &before[account as usize], constants, account, n - 1)));
            }
            books.push(at);
            last = now;
        }
        let counting = notes.limits.iter().filter(|note| matches!(note.what, LimitEvent::Counts(_))).map(|note| note.position).collect();
        facts.requests_of(constants, records, &books, &last, &counting);
        for (n, at) in books.iter().enumerate() {
            let barrier = facts.barriers[n];
            for account in 0..accounts as usize {
                let (now, end) = (at[account], books[books.len() - 1][account]);
                if now.past_due && now.late_fee > 0 && end.cycles > now.cycles {
                    facts.meets(19, barrier.epoch);
                }
                if notes.payments.iter().any(|p| p.account == account as u32 && p.position >= barrier.next && p.taken && is_owed(&now, p)) {
                    facts.meets(52, barrier.epoch);
                }
                if charges.iter().any(|c| c.account == account && c.before >= n && c.newest < now.cycles) {
                    facts.meets(20, barrier.epoch);
                }
                facts.limited_after(&barrier, account as u32, &now);
            }
        }
        let limits = limits.into_iter().map(|(account, (position, value))| (account, (position, value, facts.cycle(&books, account, position)))).collect();
        facts.counts(accounts, &limits);
        Ok(facts)
    }

    /// The position of the first `LIMIT_SET` that version 5 accepts.
    pub fn first_limit(notes: &StreamNotes) -> Option<u64> {
        notes.limits.iter().find(|note| matches!(note.what, LimitEvent::Set(_))).map(|note| note.position)
    }

    fn meets(&mut self, case: Case, epoch: u64) {
        self.at.entry(case).or_default().insert(epoch);
    }

    /// The accepted CHECKPOINTs, and those before the first record of kind 6, whatever becomes of that record.
    fn barriers_of(&mut self, records: &[WireRecord]) {
        let mut host = Host::default();
        let mut kind_6 = false;
        for (next, record) in (1..).zip(records) {
            kind_6 |= record.status_flag == status::NORMAL && record.category_code == RecordKind::LimitSet.code();
            if host.accept(record) == Some(status::CHECKPOINT) {
                self.barriers.push(Barrier { epoch: record.sequence_id, next, timestamp_ns: record.timestamp_ns });
                if !kind_6 {
                    self.offered.push(record.sequence_id);
                }
            }
        }
    }

    /// The cycle of an account at a position: that of the last barrier before it, since cycles close at midnight, where the
    /// streams have a barrier.
    fn cycle(&self, books: &[Vec<Books>], account: u32, position: u64) -> u16 {
        let passed = self.barriers.partition_point(|b| b.next <= position);
        passed.checked_sub(1).map_or(0, |n| books[n][account as usize].cycles)
    }

    fn requests_of(&mut self, constants: &RunConstants, records: &[WireRecord], books: &[Vec<Books>], last: &[u8], counting: &BTreeSet<u64>) {
        let mut seen = BTreeSet::new();
        for (position, record) in (0..).zip(records) {
            if record.status_flag != status::NORMAL || record.category_code != RecordKind::AuthDecide.code() {
                continue;
            }
            let slot_id = LegPayload(&record.payload).approval_slot();
            let Some(account) = constants.account_of_auth(record.domain_id) else { continue };
            let Some(number) = constants.request_in_block(account, slot_id) else { continue };
            let code = if last.is_empty() { 0 } else { ApprovalSlot(slot(last, slot_id)).response() };
            if code != response::NONE && seen.insert(slot_id) {
                self.requests.push(Request { position, slot: slot_id, account, number, cycle: self.cycle(books, account, position), code, counts: counting.contains(&position) });
            }
        }
    }

    /// The requests of an account in one cycle, from a position on, in order.
    fn of_cycle(&self, account: u32, cycle: u16, from: u64) -> impl Iterator<Item = &Request> {
        self.requests.iter().filter(move |r| r.account == account && r.cycle == cycle && r.position >= from)
    }

    /// `SWITCH-014` and `SWITCH-021` for an account with a count above 0 at a barrier.
    fn limited_after(&mut self, barrier: &Barrier, account: u32, now: &Books) {
        if now.requests == 0 {
            return;
        }
        let refused = self.of_cycle(account, now.cycles, barrier.next).find(|r| r.is_refused()).map(|r| r.position);
        let (mut count, mut used_up, mut after) = (now.requests, false, None);
        for request in self.of_cycle(account, now.cycles, barrier.next) {
            if request.is_refused() {
                after = used_up.then_some(request.position);
                break;
            }
            if request.counts {
                count += 1;
                used_up |= count == now.limit && request.code == response::APPROVED;
            }
        }
        for (case, position) in [(14, refused), (21, after)] {
            if let Some(position) = position {
                let needed = self.resumed.entry(case).or_default().entry(barrier.epoch).or_insert(position);
                *needed = position.min(*needed);
            }
        }
    }

    /// `SWITCH-022` to `SWITCH-024`. By limited account: the position of its limit, the value, and the cycle it falls in.
    fn counts(&mut self, accounts: u32, limits: &BTreeMap<u32, (u64, u16, u16)>) {
        let least = limits.values().map(|(_, value, _)| *value).min();
        let begun = self.limit.map(|(position, _)| position);
        // The different other numbers of the account before a request in its cycle, from a position on.
        let others = |r: &Request, from: u64| self.of_cycle(r.account, r.cycle, from).filter(|o| o.position < r.position && o.number != r.number).count();
        let approved = || self.requests.iter().filter(|r| r.code == response::APPROVED);
        let mut met = BTreeSet::new();
        for account in 0..accounts {
            let mine = || approved().filter(move |r| r.account == account);
            if let Some(&(set, value, cycle)) = limits.get(&account) {
                let refused = self.requests.iter().find(|r| r.account == account && r.is_refused());
                if refused.is_some_and(|refused| mine().any(|r| r.counts && r.cycle > refused.cycle)) {
                    met.insert(22);
                }
                let before = self.of_cycle(account, cycle, 0).any(|r| r.position < set);
                if before && mine().any(|r| r.position > set && r.cycle == cycle && others(r, 0) >= usize::from(value)) {
                    met.insert(23);
                }
            } else if let Some((least, begun)) = least.zip(begun) {
                if mine().any(|r| others(r, begun) >= usize::from(least)) {
                    met.insert(24);
                }
            }
        }
        self.whole = met;
    }

    /// The barrier of an epoch.
    pub fn barrier(&self, epoch: u64) -> Option<&Barrier> {
        self.barriers.iter().find(|b| b.epoch == epoch)
    }
    /// Whether a change at this epoch meets a case.
    pub fn stands(&self, case: Case, epoch: u64) -> bool {
        self.at.get(&case).is_some_and(|epochs| epochs.contains(&epoch))
    }
    /// Whether a barrier has a `timestamp_ns` in July.
    pub fn in_july(&self, epoch: u64) -> bool {
        self.barrier(epoch).is_some_and(|b| is_july((b.timestamp_ns / DAY_NS) as u32))
    }
    /// Whether the range of the stream contains a day of July.
    pub fn has_july(&self) -> bool {
        (self.start_day..self.start_day.saturating_add(self.days)).any(is_july)
    }
}

fn is_july(day: u32) -> bool {
    civil(day).month == 7
}

fn books_of(table: &[u8], constants: &RunConstants, account: u32) -> Books {
    let (auth, ledger) = (AuthSlot(slot(table, constants.auth(account))), LedgerSlot(slot(table, constants.ledger(account))));
    Books {
        limit: auth.request_limit(),
        requests: auth.cycle_requests(),
        cycles: ledger.cycles_closed(),
        past_due: ledger.past_due() == 1,
        late_fee: ledger.cycle_late_fee(),
        owed: ledger.payments_owed(),
        payment_next: ledger.payment_next(),
    }
}

/// `SWITCH-015` for an account: a decision `APPROVED` that no settlement step has confirmed.
fn decides(auth: AuthSlot<&[u8; 64]>) -> bool {
    auth.holds_window() > 0 && (0..LOG_ENTRIES).any(|entry| log_entry(auth.decision_log(), entry) == response::APPROVED)
}

/// Whether an account owes the number of this payment: bit `k` stands for `payment_next - 2 - k`.
fn is_owed(now: &Books, payment: &PaymentNote) -> bool {
    let k = i32::from(now.payment_next) - 2 - i32::from(payment.number);
    (0..5).contains(&k) && now.owed & (1 << k) != 0
}

/// The late fee charged to an account between two barriers, when it would be another one without the late fees on the
/// statements before (`rules-design.md` §6.6).
fn charge(table: &[u8], before: &Books, constants: &RunConstants, account: u32, n: usize) -> Option<Charge> {
    if before.late_fee != 0 || before.cycles == 0 {
        return None;
    }
    let statement = |cycle: u16| StatementSlot(slot(table, constants.statement(account, u32::from(cycle))));
    let ledger = LedgerSlot(slot(table, constants.ledger(account)));
    // A cycle that closed meanwhile took its fee to its statement.
    let fee = if ledger.cycles_closed() == before.cycles { ledger.cycle_late_fee() } else { statement(before.cycles).late_fee() };
    let first = u32::from(constants.params().late_fee_first as u16).min(statement(before.cycles - 1).minimum_due());
    let newest = (before.cycles.saturating_sub(LATE_FEE_CYCLES)..before.cycles).rfind(|cycle| statement(*cycle).late_fee() != 0)?;
    (fee != 0 && u32::from(fee) != first).then_some(Charge { before: n, account: account as usize, newest })
}
