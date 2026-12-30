// lane: settle
//! The settlement step (`engine-design.md` §4, `rules-design.md` §6) on hand-built tables.
//!
//! Most tests state every field a TICK changes and compare the whole table, padding included, so a byte
//! that no requirement names fails them too. The id plan, the calendar and the field access below are the
//! tests' own; field offsets come from the tables of `wire::layout`, those of versions 3 and 5 are typed in. The tests
//! at the end run the worked example through the engine and the intake chain.
//!
//! `SETTLE` and `STMT` ids are `NC-GYM-CARD-RULES`, `TICK` ids are `NC-GYM-CARD-ENGINE`.

use nanocrick::{Pipeline, StateTable, TickHandler, WireRecord};
use nc_datagen::SplitMix64;
use nc_dst::{SimSink, SimSource, SimStorage, SimWorld, SinkKind};
use nc_gym_card::settle::Settlement;
use nc_gym_card::wire::{self, fields, legs, response, state, Field, Leg, RunConstants, RunParams, SlotKind, DAY_NS, SECOND_NS};
use std::panic::{catch_unwind, AssertUnwindSafe};
use std::sync::{Arc, Mutex};

/// Rules version 2.
#[path = "settle/payments.rs"]
mod payments;
/// Rules version 3.
#[path = "settle/fees.rs"]
mod fees;
/// Payments out of turn at rules version 3.
#[path = "settle/overtaken.rs"]
mod overtaken;
/// The end of a hold at rules version 4.
#[path = "settle/expiry.rs"]
mod expiry;
/// The request limit at rules version 5.
#[path = "settle/limits.rs"]
mod limits;
/// Which approvals a step visits.
#[path = "settle/index.rs"]
mod index;

const HOUR: u64 = 3_600 * SECOND_NS;
/// 2028-01-01.
const JAN_1: u32 = 21_184;
const TAG: u64 = 0xCA2D_2028_0000_0001;
const WORLD: u32 = 0;

/// `hour` o'clock of an epoch day.
fn at(day: u32, hour: u64) -> u64 {
    day as u64 * DAY_NS + hour * HOUR
}

/// The calendar date of an epoch day, counted year by year and month by month.
fn calendar(day: u32) -> (u32, u32, u32) {
    let (mut left, mut year) = (day, 1970);
    loop {
        let leap = (year % 4 == 0 && year % 100 != 0) || year % 400 == 0;
        for (m, len) in [31, 28 + leap as u32, 31, 30, 31, 30, 31, 31, 30, 31, 30, 31].into_iter().enumerate() {
            if left < len {
                return (year, m as u32 + 1, left + 1);
            }
            left -= len;
        }
        year += 1;
    }
}

/// The epoch day of a date from 2027 to 2030.
fn date(year: u32, month: u32, day: u32) -> u32 {
    (20_800..22_300).find(|&d| calendar(d) == (year, month, day)).expect("a date near 2028")
}

/// One changed field: slot, field name, new value.
type Change = (u32, &'static str, i128);

/// What rules version 3 adds or lays out anew, typed in from `rules-design.md` §4.4 and §4.5.
static CYCLE_LATE_FEE: Field = Field { name: "cycle_late_fee", offset: 58, width: 2, signed: false, bits: 0..16 };
static LATE_FEE: Field = Field { name: "late_fee", offset: 42, width: 2, signed: false, bits: 0..16 };
static PAYMENTS_WINDOW_OF_43_BITS: Field = Field { name: "payments_window", offset: 32, width: 6, signed: false, bits: 0..43 };
static PAYMENTS_OWED: Field = Field { name: "payments_owed", offset: 32, width: 6, signed: false, bits: 43..48 };
/// What rules version 5 adds to AUTH, from `mid-year-rule-design.md` §3.
static OF_THE_LIMIT: [Field; 3] = [
    Field { name: "request_limit", offset: 40, width: 2, signed: false, bits: 0..16 },
    Field { name: "cycle_requests", offset: 42, width: 2, signed: false, bits: 0..16 },
    Field { name: "limit_next", offset: 44, width: 2, signed: false, bits: 0..16 },
];

/// By the field tables of rules version 2, which begin with the fields of version 1, and the fields above. The fields
/// of a later version can be named at each: tests fill them to see that nothing reads them. `payments_window` is
/// the one whose bits depend on the version.
fn field_of(kind: SlotKind, name: &str, version: u32) -> &'static Field {
    match (kind, name) {
        (SlotKind::Ledger, "cycle_late_fee") => return &CYCLE_LATE_FEE,
        (SlotKind::Ledger, "payments_window") if version >= 3 => return &PAYMENTS_WINDOW_OF_43_BITS,
        (SlotKind::Ledger, "payments_owed") if version >= 3 => return &PAYMENTS_OWED,
        (SlotKind::Statement, "late_fee") => return &LATE_FEE,
        _ => {}
    }
    if let Some(f) = OF_THE_LIMIT.iter().find(|f| kind == SlotKind::Auth && f.name == name) {
        return f;
    }
    fields(kind, 2).iter().find(|f| f.name == name).unwrap_or_else(|| panic!("{} has no field {name}", kind.name()))
}

/// The integer in the bytes of a field, and the mask of its bits in it.
fn raw(slot: &[u8], f: &Field) -> (i128, i128) {
    (slot[f.range()].iter().rev().fold(0, |v, &b| v << 8 | b as i128), ((1 << f.bits.len()) - 1) << f.bits.start)
}

fn read(slot: &[u8], f: &Field) -> i128 {
    let (raw, mask) = raw(slot, f);
    let value = (raw & mask) >> f.bits.start;
    if f.signed && value >> (f.bits.len() - 1) == 1 {
        value - (1 << f.bits.len())
    } else {
        value
    }
}

fn write(slot: &mut [u8], f: &Field, value: i128) {
    let (raw, mask) = raw(slot, f);
    slot[f.range()].copy_from_slice(&(raw & !mask | value << f.bits.start & mask).to_le_bytes()[..f.width]);
    assert_eq!(read(slot, f), value, "{} does not hold {value}", f.name);
}

/// A run and its table.
struct Run {
    constants: RunConstants,
    accounts: u32,
    start_day: u32,
    /// `C`.
    statements: u32,
    /// `N`.
    approvals: u32,
    table: StateTable,
}

impl Run {
    fn new(accounts: u32, start_day: u32, days: u32, approvals: u32) -> Run {
        let params = RunParams { accounts, start_day, days, approvals, issuers: 4, rules_version: 1, late_fee_first: 0, late_fee_repeat: 0, hold_days: 7, run_tag: TAG };
        let mut months: Vec<_> = (start_day..start_day + days).map(|d| (calendar(d).0, calendar(d).1)).collect();
        months.dedup();
        let statements = months.len() as u32;
        let slots = 1 + accounts as u64 * (2 + statements as u64 + approvals as u64);
        let constants = RunConstants::new(&params).expect("accepted parameters");
        Run { constants, accounts, start_day, statements, approvals, table: StateTable::new(slots) }
    }
    /// The parameters of the worked example (`rules-design.md` §10), without its opening.
    fn example() -> Run {
        Run::new(2, JAN_1, 31, 4)
    }

    fn auth(&self, a: u32) -> u32 {
        1 + a
    }
    fn ledger(&self, a: u32) -> u32 {
        1 + self.accounts + a
    }
    fn statement(&self, a: u32, c: u32) -> u32 {
        1 + 2 * self.accounts + a * self.statements + c
    }
    fn approval(&self, a: u32, n: u32) -> u32 {
        1 + self.accounts * (2 + self.statements) + a * self.approvals + n
    }
    fn kind(&self, slot: u32) -> SlotKind {
        match slot {
            0 => SlotKind::World,
            s if s < self.ledger(0) => SlotKind::Auth,
            s if s < self.statement(0, 0) => SlotKind::Ledger,
            s if s < self.approval(0, 0) => SlotKind::Statement,
            _ => SlotKind::Approval,
        }
    }

    /// The field of a slot at the version of the run.
    fn field(&self, slot: u32, name: &str) -> &'static Field {
        field_of(self.kind(slot), name, self.constants.rules_version())
    }
    fn get(&self, slot: u32, name: &str) -> i128 {
        read(&self.table.read_slot(slot), self.field(slot, name))
    }
    fn set(&self, slot: u32, name: &str, value: impl Into<i128>) {
        let mut bytes = self.table.read_slot(slot);
        write(&mut bytes, self.field(slot, name), value.into());
        self.table.write_slot(slot, &bytes);
    }
    fn set_all(&self, changes: &[Change]) {
        for &(slot, name, value) in changes {
            self.set(slot, name, value);
        }
    }
    fn bytes(&self) -> Vec<u8> {
        self.table.as_bytes().to_vec()
    }
    fn load(&self, bytes: &[u8]) {
        self.table.load(&bytes[..self.table.slot_count() as usize * 64]);
    }

    /// What an accepted `ACCOUNT_OPEN` leaves (§5.1).
    fn open(&self, a: u32, limit: u32, cycle_day: u8) {
        let s = self.auth(a);
        let otb = self.get(s, "open_to_buy") + limit as i128;
        self.set_all(&[(s, "status", 1), (s, "cycle_day", cycle_day.into()), (s, "credit_limit", limit.into()), (s, "open_to_buy", otb)]);
    }
    /// What an accepted `AUTH_DECIDE` leaves when the decision is `code` (§5.2).
    fn decide(&self, a: u32, n: u32, code: u8, amount: u32) {
        let s = self.auth(a);
        let i = n - self.get(s, "window_base") as u32;
        let log = self.get(s, "decision_log") as u64 | (code as u64) << (4 * i);
        self.set(s, "decision_log", log);
        self.set(s, "window_next", self.get(s, "window_next").max(n as i128 + 1));
        if code == response::APPROVED {
            self.set(s, "holds_window", self.get(s, "holds_window") + amount as i128);
        }
    }
    /// What an accepted `AUTH_RECORD` leaves (§5.4).
    fn record(&self, a: u32, n: u32, amount: u32) {
        let s = self.approval(a, n);
        self.set(s, "legs", self.get(s, "legs") | legs::AUTH_RECORD as i128);
        self.set_all(&[(s, "request_amount", amount.into()), (s, "request_s", 90_000), (s, "merchant", 77), (s, "mcc", 5_411)]);
    }
    /// What an accepted `CLEARING` leaves (§5.5).
    fn clear(&self, a: u32, n: u32, amount: u32) {
        let s = self.approval(a, n);
        self.set(s, "legs", self.get(s, "legs") | legs::CLEARING as i128);
        self.set_all(&[(s, "clearing_amount", amount.into()), (s, "clearing_s", 95_000)]);
    }
    /// Gives request `n` a response of an earlier window: every number up to `n` lies below `window_base`.
    fn respond(&self, a: u32, n: u32, code: u8) {
        let s = self.auth(a);
        let base = self.get(s, "window_base").max(n as i128 + 1);
        self.set_all(&[(s, "window_base", base), (s, "window_next", base.max(self.get(s, "window_next")))]);
        self.set(self.approval(a, n), "response", code);
    }
    /// An `OPEN` approval of an earlier window with its hold in the ledger and out of the open-to-buy.
    fn hold(&self, a: u32, n: u32, amount: u32) {
        self.record(a, n, amount);
        self.respond(a, n, response::APPROVED);
        let (s, l) = (self.approval(a, n), self.ledger(a));
        self.set_all(&[(s, "state", state::OPEN.into()), (s, "hold", amount.into()), (s, "settled_s", 86_400)]);
        self.set(l, "confirmed_holds", self.get(l, "confirmed_holds") + amount as i128);
        self.set(self.auth(a), "open_to_buy", self.get(self.auth(a), "open_to_buy") - amount as i128);
    }

    fn tick(&self, timestamp_ns: u64) {
        match self.constants.rules_version() {
            2 => return self.tick_at_2_and_3(timestamp_ns),
            3 => return self.tick_at_3_and_4(timestamp_ns),
            4 => return self.tick_at_4_and_5(timestamp_ns),
            _ => {}
        }
        Settlement::new(self.constants).on_tick(1, timestamp_ns, &self.table);
    }

    /// Applies the TICK at version 2 and holds version 3 with both amounts 0 against it. The two leave equal tables
    /// where no payment has a number above the next one (WIRE-146), and there no number is owed: the integer at
    /// LEDGER 32 is below 2^43. So the comparison is made on two copies of the table in which its five high bits are 0,
    /// and so are the late fee fields, which version 2 leaves alone. What version 3 does with these bits set is
    /// tested in `overtaken.rs`.
    fn tick_at_2_and_3(&self, timestamp_ns: u64) {
        let common = |mut bytes: Vec<u8>| {
            for (slot, b) in (0..).zip(bytes.chunks_mut(64)) {
                match self.kind(slot) {
                    SlotKind::Ledger => {
                        b[37] &= 0b0000_0111;
                        b[58..60].fill(0);
                    }
                    SlotKind::Statement => b[42..44].fill(0),
                    _ => {}
                }
            }
            bytes
        };
        let (second, third) = (self.copy(), self.copy().at_version(3));
        for r in [&second, &third] {
            r.load(&common(self.bytes()));
        }
        let calls = [self, &second, &third].map(|r| catch_unwind(AssertUnwindSafe(|| Settlement::new(r.constants).on_tick(1, timestamp_ns, &r.table))));
        assert!(calls.iter().all(|c| c.is_err() == calls[0].is_err()), "versions 2 and 3 panic at the same tables");
        third.assert_changed(&second.bytes(), &[]);
        let [call, ..] = calls;
        call.unwrap_or_else(|panic| std::panic::resume_unwind(panic));
    }

    /// Applies the TICK at version 3 and holds version 4 with the longest term against it: no table here has a hold that
    /// old, and none holds the state that version 3 does not know, so the two leave equal tables.
    fn tick_at_3_and_4(&self, timestamp_ns: u64) {
        let fourth = self.copy().with_hold_days(3_660);
        let calls = [self, &fourth].map(|r| catch_unwind(AssertUnwindSafe(|| Settlement::new(r.constants).on_tick(1, timestamp_ns, &r.table))));
        assert_eq!(calls[0].is_err(), calls[1].is_err(), "versions 3 and 4 panic at the same tables");
        fourth.assert_changed(&self.bytes(), &[]);
        let [call, _] = calls;
        call.unwrap_or_else(|panic| std::panic::resume_unwind(panic));
    }

    /// Asserts that the table is `before` with `changes` made to it and nothing else.
    fn assert_changed(&self, before: &[u8], changes: &[Change]) {
        let mut want = before.to_vec();
        for &(slot, name, value) in changes {
            write(&mut want[slot as usize * 64..][..64], self.field(slot, name), value);
        }
        let got = self.bytes();
        if got == want {
            return;
        }
        let mut lines = Vec::new();
        for (slot, (g, w)) in got.chunks(64).zip(want.chunks(64)).enumerate() {
            if g == w {
                continue;
            }
            let kind = self.kind(slot as u32);
            let named = fields(kind, 2).iter().filter(|f| g[f.range()] != w[f.range()]);
            lines.extend(named.map(|f| format!("slot {slot} {}.{}: {}, expected {}", kind.name(), f.name, read(g, f), read(w, f))));
            let bytes: Vec<_> = (0..64).filter(|&i| g[i] != w[i]).collect();
            lines.push(format!("slot {slot} {}: bytes {bytes:?} differ", kind.name()));
        }
        panic!("the table is not as expected:\n{}", lines.join("\n"));
    }

    /// Applies an effective TICK and asserts that it changes the four WORLD fields every such TICK writes,
    /// `changes`, and nothing else. A change listed twice counts as written last.
    fn settles(&self, timestamp_ns: u64, changes: &[Change]) {
        let before = self.bytes();
        let last = self.get(WORLD, "last_settle_ns") as u64;
        let p = if last == 0 { self.start_day as u64 * DAY_NS } else { last };
        let closed = (timestamp_ns / DAY_NS - p / DAY_NS) as i128;
        let mut all = vec![
            (WORLD, "run_tag", TAG as i128),
            (WORLD, "last_settle_ns", timestamp_ns as i128),
            (WORLD, "windows_settled", self.get(WORLD, "windows_settled") + 1),
            (WORLD, "days_closed", self.get(WORLD, "days_closed") + closed),
        ];
        all.retain(|c| !changes.iter().any(|d| (d.0, d.1) == (c.0, c.1)));
        all.extend_from_slice(changes);
        self.tick(timestamp_ns);
        self.assert_changed(&before, &all);
    }

    /// Applies an accepted TICK that must be ignored.
    fn ignores(&self, timestamp_ns: u64) {
        let before = self.bytes();
        let ignored = self.get(WORLD, "ticks_ignored") + 1;
        self.tick(timestamp_ns);
        self.assert_changed(&before, &[(WORLD, "run_tag", TAG as i128), (WORLD, "ticks_ignored", ignored)]);
    }

    /// Asserts that the TICK panics and leaves every byte as it was.
    fn refuses(&self, timestamp_ns: u64, why: &str) {
        let before = self.bytes();
        let call = catch_unwind(AssertUnwindSafe(|| self.tick(timestamp_ns)));
        assert!(call.is_err(), "{why}: the handler must panic");
        assert!(self.bytes() == before, "{why}: the panic must leave the table as it was");
    }
}

// ---------------------------------------------------------------------------------------------------------
// Effective and ignored TICKs
// ---------------------------------------------------------------------------------------------------------

// @spec NC-GYM-CARD-RULES-SETTLE-001, NC-GYM-CARD-RULES-SETTLE-006, NC-GYM-CARD-RULES-SETTLE-007, NC-GYM-CARD-RULES-SETTLE-008, NC-GYM-CARD-RULES-STMT-003
#[test]
fn the_first_tick_at_start_ns_writes_four_world_fields_and_closes_no_day() {
    let r = Run::example();
    r.set(WORLD, "ticks_ignored", 5);
    r.settles(
        at(JAN_1, 0),
        &[
            (WORLD, "run_tag", TAG as i128),
            (WORLD, "last_settle_ns", 1_830_297_600_000_000_000),
            (WORLD, "windows_settled", 1),
            (WORLD, "days_closed", 0),
        ],
    );
}

/// A table on which an effective TICK has work of every kind for account 0.
fn busy() -> Run {
    let r = Run::example();
    r.open(0, 50_000, 1);
    r.hold(0, 0, 20_000);
    r.clear(0, 0, 20_000);
    r.decide(0, 1, response::APPROVED, 5_000);
    r.record(0, 1, 5_000);
    r.clear(1, 2, 700);
    r
}

// @spec NC-GYM-CARD-RULES-SETTLE-002, NC-GYM-CARD-RULES-SETTLE-004, NC-GYM-CARD-RULES-SETTLE-005, NC-GYM-CARD-ENGINE-TICK-002, NC-GYM-CARD-ENGINE-TICK-003
#[test]
fn a_tick_outside_the_range_or_not_after_the_last_effective_one_changes_only_the_tag_and_the_ignored_count() {
    let last = at(JAN_1 + 3, 7);
    for ts in [0, 1, at(JAN_1, 0) - 1, at(JAN_1, 0), last - 1, last, at(JAN_1 + 31, 0) + 1, u64::MAX] {
        let r = busy();
        r.set(WORLD, "last_settle_ns", last);
        r.set(WORLD, "ticks_ignored", 8);
        r.ignores(ts);
        assert_eq!(r.get(WORLD, "ticks_ignored"), 9);
    }
    // Before any effective TICK only the range decides.
    for ts in [0, at(JAN_1, 0) - 1, at(JAN_1 + 31, 0) + 1] {
        busy().ignores(ts);
    }
}

// @spec NC-GYM-CARD-RULES-SETTLE-002
#[test]
fn both_ends_of_the_range_are_effective_and_the_last_timestamp_is_compared_unsigned() {
    let r = Run::example();
    r.settles(at(JAN_1, 0), &[]);
    r.settles(at(JAN_1 + 31, 0), &[(WORLD, "days_closed", 31)]);
    for last in [1 << 63, u64::MAX] {
        let r = busy();
        r.set(WORLD, "last_settle_ns", last);
        r.ignores(at(JAN_1 + 1, 0));
    }
}

// @spec NC-GYM-CARD-RULES-SETTLE-003
#[test]
fn two_ticks_one_nanosecond_apart_are_both_effective_and_so_is_one_after_weeks() {
    let r = Run::example();
    r.settles(at(JAN_1, 5), &[]);
    r.settles(at(JAN_1, 5) + 1, &[(WORLD, "windows_settled", 2)]);
    r.ignores(at(JAN_1, 5) + 1);
    r.settles(at(JAN_1 + 29, 5), &[(WORLD, "windows_settled", 3), (WORLD, "days_closed", 29)]);
}

// @spec NC-GYM-CARD-ENGINE-TICK-004
#[test]
fn a_foreign_run_tag_is_overwritten_and_changes_nothing_else_about_the_tick() {
    for ts in [at(JAN_1 + 1, 0), at(JAN_1, 0) - 1] {
        let (own, foreign) = (busy(), busy());
        own.set(WORLD, "run_tag", TAG);
        foreign.set(WORLD, "run_tag", !TAG);
        own.tick(ts);
        foreign.tick(ts);
        assert_eq!(foreign.get(WORLD, "run_tag"), TAG as i128);
        assert!(own.bytes() == foreign.bytes(), "the tag found decides nothing");
    }
}

// @spec NC-GYM-CARD-RULES-SETTLE-010
#[test]
fn an_ignored_tick_leaves_the_window_open_and_the_next_effective_one_settles_it_whatever_the_records_times() {
    let r = Run::example();
    r.open(0, 50_000, 20);
    r.set(WORLD, "last_settle_ns", at(JAN_1, 9));
    for n in 0..3 {
        r.decide(0, n, response::APPROVED, 100);
        r.record(0, n, 100);
    }
    // Recorded before the previous step, and long after this one.
    r.set(r.approval(0, 0), "request_s", 3);
    r.set(r.approval(0, 1), "request_s", 2_600_000);
    r.clear(0, 2, 100);
    r.set(r.approval(0, 2), "clearing_s", 2_600_000);
    r.ignores(at(JAN_1, 9));
    let (a, l) = (r.auth(0), r.ledger(0));
    let mut changes = vec![
        (a, "window_base", 3),
        (a, "decision_log", 0),
        (a, "holds_window", 0),
        (a, "open_to_buy", 49_700),
        (l, "confirmed_holds", 200),
        (l, "posted_balance", 100),
        (l, "cycle_purchases", 100),
        (l, "cycle_purchase_count", 1),
    ];
    for n in 0..3 {
        let s = r.approval(0, n);
        changes.extend([(s, "response", 1), (s, "settled_s", 122_400)]);
        changes.extend(if n < 2 { [(s, "state", 1), (s, "hold", 100)] } else { [(s, "state", 2), (s, "posted", 100)] });
    }
    r.settles(at(JAN_1, 10), &changes);
}

// ---------------------------------------------------------------------------------------------------------
// Window close
// ---------------------------------------------------------------------------------------------------------

// @spec NC-GYM-CARD-RULES-SETTLE-012, NC-GYM-CARD-RULES-SETTLE-013, NC-GYM-CARD-RULES-SETTLE-019, NC-GYM-CARD-RULES-SETTLE-020, NC-GYM-CARD-RULES-SETTLE-021, NC-GYM-CARD-RULES-SETTLE-022
#[test]
fn the_window_close_copies_each_log_entry_and_writes_unlogged_for_an_empty_one() {
    let r = Run::new(2, JAN_1, 31, 24);
    r.open(1, 1_000, 28);
    let a = r.auth(1);
    // Requests 3 to 18 fill the log; entries 4 and 15 are empty.
    let codes = [1, 2, 3, 4, 0, 4, 3, 2, 1, 1, 2, 3, 4, 2, 3, 0];
    r.set_all(&[(a, "window_base", 3), (a, "window_next", 19)]);
    for n in 0..3 {
        r.set(r.approval(1, n), "response", 2);
    }
    for (i, code) in codes.into_iter().enumerate() {
        r.decide(1, 3 + i as u32, code, 0);
    }
    r.set(a, "window_next", 19);
    let mut changes = vec![(a, "decision_log", 0), (a, "window_base", 19)];
    changes.extend(codes.iter().enumerate().map(|(i, &c)| (r.approval(1, 3 + i as u32), "response", if c == 0 { 15 } else { c as i128 })));
    r.settles(at(JAN_1, 1), &changes);
}

// @spec NC-GYM-CARD-RULES-SETTLE-014
#[test]
fn requests_from_the_seventeenth_of_a_window_on_are_unlogged() {
    let r = Run::new(1, JAN_1, 31, 40);
    let a = r.auth(0);
    r.set_all(&[(a, "window_base", 2), (a, "window_next", 40), (a, "decision_log", 0x2222_2222_2222_2222)]);
    let mut changes = vec![(a, "decision_log", 0), (a, "window_base", 40)];
    changes.extend((2..40).map(|n| (r.approval(0, n), "response", if n < 18 { 2 } else { 15 })));
    r.settles(at(JAN_1, 1), &changes);
}

// @spec NC-GYM-CARD-RULES-SETTLE-015
#[test]
fn the_response_is_written_whatever_the_legs_and_the_state_of_the_approval() {
    let r = Run::new(1, JAN_1, 31, 8);
    let a = r.auth(0);
    for n in 0..5 {
        r.decide(0, n, response::DECLINED_FUNDS, 0);
    }
    r.set(a, "window_next", 6);
    // Request 0 and 5: never addressed. The others are in a state in which neither rule applies.
    for (n, s) in [(1, state::CLEARED), (2, state::DECLINED), (3, state::OPEN)] {
        let slot = r.approval(0, n);
        r.set_all(&[(slot, "legs", 3), (slot, "state", s.into()), (slot, "posted", 9), (slot, "clearing_amount", 9), (slot, "settled_s", 4)]);
    }
    let mut changes = vec![(a, "decision_log", 0), (a, "window_base", 6)];
    changes.extend((0..6).map(|n| (r.approval(0, n), "response", if n < 5 { 2 } else { 15 })));
    // The rules never touch account 0's books here: the open-to-buy follows from a ledger of zeros.
    r.settles(at(JAN_1, 1), &changes);
}

// @spec NC-GYM-CARD-RULES-SETTLE-016
#[test]
fn responses_below_window_base_and_from_window_next_on_stay() {
    let r = Run::new(2, JAN_1, 31, 6);
    let a = r.auth(0);
    r.set_all(&[(a, "window_base", 2), (a, "window_next", 4), (a, "decision_log", 0x0033)]);
    for (n, code) in [(0, 1), (1, 15), (4, 2), (5, 0)] {
        r.set(r.approval(0, n), "response", code);
    }
    r.settles(
        at(JAN_1, 1),
        &[(a, "decision_log", 0), (a, "window_base", 4), (r.approval(0, 2), "response", 3), (r.approval(0, 3), "response", 3)],
    );
    // An empty window writes no response at all.
    r.settles(at(JAN_1, 2), &[]);
}

// @spec NC-GYM-CARD-RULES-SETTLE-017
#[test]
fn an_account_whose_provisional_holds_differ_from_its_approved_records_counts_one_break() {
    // (amount decided, amount recorded or none) of the approved requests of one window.
    let windows: [&[(u32, Option<u32>)]; 5] = [
        &[(100, Some(99))],
        &[(100, Some(101))],
        &[(100, None)],
        &[(100, Some(100)), (50, None), (70, Some(1))],
        &[(100, Some(100)), (100, Some(300))],
    ];
    for legs_of in windows {
        let r = Run::example();
        r.set(WORLD, "recon_breaks", 6);
        for (n, &(decided, recorded)) in legs_of.iter().enumerate() {
            r.decide(1, n as u32, response::APPROVED, decided);
            if let Some(amount) = recorded {
                r.record(1, n as u32, amount);
            }
        }
        r.tick(at(JAN_1, 1));
        assert_eq!(r.get(WORLD, "recon_breaks"), 7, "{legs_of:?}");
    }
    // Two accounts in one step count two.
    let r = Run::example();
    r.decide(0, 0, response::APPROVED, 100);
    r.decide(1, 0, response::APPROVED, 100);
    r.tick(at(JAN_1, 1));
    assert_eq!(r.get(WORLD, "recon_breaks"), 2);
}

// @spec NC-GYM-CARD-RULES-SETTLE-018
#[test]
fn equal_sums_count_no_break_also_when_single_requests_disagree_or_were_declined() {
    let r = Run::example();
    r.decide(0, 0, response::APPROVED, 100);
    r.record(0, 0, 130);
    r.decide(0, 1, response::APPROVED, 100);
    r.record(0, 1, 70);
    r.decide(0, 2, response::DECLINED_FUNDS, 0);
    r.record(0, 2, 5_000);
    // Offered beyond any decision, with its record there: no part of the sum.
    r.record(0, 3, 9);
    r.set(r.auth(0), "window_next", 4);
    r.tick(at(JAN_1, 1));
    assert_eq!(r.get(WORLD, "recon_breaks"), 0);
    assert_eq!(r.get(r.approval(0, 3), "response"), 15);
}

// @spec NC-GYM-CARD-RULES-SETTLE-017, NC-GYM-CARD-ENGINE-TICK-017
#[test]
fn the_sum_compared_with_the_provisional_holds_does_not_wrap_at_32_bits() {
    let r = Run::example();
    for n in 0..2 {
        r.decide(0, n, response::APPROVED, 0);
        r.record(0, n, 1 << 31);
    }
    r.tick(at(JAN_1, 1));
    assert_eq!(r.get(WORLD, "recon_breaks"), 1, "2^32 is not 0");
}

// @spec NC-GYM-CARD-RULES-SETTLE-017, NC-GYM-CARD-RULES-SETTLE-018, NC-GYM-CARD-RULES-SETTLE-059
#[test]
fn the_sum_covers_all_sixteen_log_entries_but_no_request_beyond_the_accounts_block() {
    // N = 4 and a window of request 2 alone, with entries for requests 2 and 3. No stream leaves this.
    for (provisional, breaks) in [(700, 0), (500, 1)] {
        let r = Run::example();
        let (a, l, s) = (r.auth(0), r.ledger(0), r.approval(0, 2));
        r.set_all(&[(a, "window_base", 2), (a, "window_next", 3), (a, "decision_log", 0x11), (a, "holds_window", provisional)]);
        r.record(0, 2, 500);
        r.record(0, 3, 200);
        let mut changes = vec![
            (a, "window_base", 3),
            (a, "decision_log", 0),
            (a, "holds_window", 0),
            (a, "open_to_buy", -500),
            (l, "confirmed_holds", 500),
            (s, "response", 1),
            (s, "state", 1),
            (s, "hold", 500),
            (s, "settled_s", 90_000),
        ];
        if breaks > 0 {
            changes.push((WORLD, "recon_breaks", breaks));
        }
        // Entries 2 to 15 name requests 4 to 17, beyond the block: account 1's slots lie there.
        let before = r.bytes();
        r.settles(at(JAN_1, 1), &changes);
        r.load(&before);
        r.set(a, "decision_log", 0x1111_1111_1111_1111u64);
        for n in 0..4 {
            r.record(1, n, 40);
        }
        r.settles(at(JAN_1, 1), &changes);
    }
}

// @spec NC-GYM-CARD-ENGINE-TICK-017
#[test]
fn a_window_that_starts_at_request_65530_reads_its_entries_and_no_request_below_it() {
    let r = Run::new(1, JAN_1, 31, 65_535);
    let a = r.auth(0);
    r.set_all(&[(a, "window_base", 65_530), (a, "window_next", 65_535), (a, "decision_log", 0x4_3202)]);
    let answers = [2, 15, 2, 3, 4];
    let mut changes = vec![(a, "decision_log", 0), (a, "window_base", 65_535)];
    changes.extend(answers.into_iter().enumerate().map(|(i, c)| (r.approval(0, 65_530 + i as u32), "response", c)));
    r.settles(at(JAN_1, 1), &changes);
}

// ---------------------------------------------------------------------------------------------------------
// The confirm rule
// ---------------------------------------------------------------------------------------------------------

// @spec NC-GYM-CARD-RULES-SETTLE-023, NC-GYM-CARD-RULES-SETTLE-024, NC-GYM-CARD-RULES-SETTLE-025, NC-GYM-CARD-RULES-SETTLE-047
#[test]
fn an_approved_request_with_its_record_opens_and_holds_the_recorded_amount() {
    let r = Run::example();
    r.open(1, 50_000, 9);
    r.decide(1, 0, response::APPROVED, 30_000);
    r.record(1, 0, 30_000);
    r.decide(1, 1, response::APPROVED, 1_000);
    r.record(1, 1, 1_000);
    let (a, l, s, t) = (r.auth(1), r.ledger(1), r.approval(1, 0), r.approval(1, 1));
    r.settles(
        at(JAN_1, 10),
        &[
            (a, "decision_log", 0),
            (a, "holds_window", 0),
            (a, "window_base", 2),
            (a, "open_to_buy", 19_000),
            (l, "confirmed_holds", 31_000),
            (s, "response", 1),
            (s, "state", 1),
            (s, "hold", 30_000),
            (s, "settled_s", 122_400),
            (t, "response", 1),
            (t, "state", 1),
            (t, "hold", 1_000),
            (t, "settled_s", 122_400),
        ],
    );
}

// @spec NC-GYM-CARD-RULES-SETTLE-026, NC-GYM-CARD-RULES-SETTLE-027, NC-GYM-CARD-RULES-SETTLE-047
#[test]
fn every_other_code_declines_without_a_hold() {
    // The codes 5 to 14 are reserved and decline like the ones the rules give.
    for code in 2..=15 {
        let r = Run::example();
        r.open(0, 50_000, 9);
        r.set(r.ledger(0), "confirmed_holds", 40);
        r.respond(0, 1, code);
        r.record(0, 1, 30_000);
        let s = r.approval(0, 1);
        r.settles(at(JAN_1, 10), &[(r.auth(0), "open_to_buy", 49_960), (s, "state", 3), (s, "settled_s", 122_400)]);
    }
}

// @spec NC-GYM-CARD-RULES-SETTLE-028, NC-GYM-CARD-RULES-SETTLE-029, NC-GYM-CARD-RULES-SETTLE-048, NC-GYM-CARD-RULES-SETTLE-058
#[test]
fn a_request_without_its_record_or_without_a_response_stays_pending_and_its_ledger_is_untouched() {
    for code in [1, 2, 3, 4, 15] {
        let r = Run::example();
        r.respond(0, 1, code);
        r.settles(at(JAN_1, 10), &[]);
    }
    let r = Run::example();
    r.record(0, 1, 30_000);
    r.settles(at(JAN_1, 10), &[]);
    // The same step may write the response and still change neither state nor settled_s.
    r.decide(1, 0, response::APPROVED, 0);
    r.settles(
        at(JAN_1, 11),
        &[(r.auth(1), "decision_log", 0), (r.auth(1), "window_base", 1), (r.approval(1, 0), "response", 1)],
    );
}

// @spec NC-GYM-CARD-RULES-SETTLE-030
#[test]
fn a_record_that_arrives_windows_after_its_approval_creates_the_full_hold_whatever_the_open_to_buy() {
    let r = Run::example();
    r.open(0, 100, 9);
    r.respond(0, 0, response::APPROVED);
    r.settles(at(JAN_1, 1), &[]);
    r.record(0, 0, 90_000);
    let (a, l, s) = (r.auth(0), r.ledger(0), r.approval(0, 0));
    r.settles(
        at(JAN_1, 2),
        &[(a, "open_to_buy", -89_900), (l, "confirmed_holds", 90_000), (s, "state", 1), (s, "hold", 90_000), (s, "settled_s", 93_600)],
    );
}

// @spec NC-GYM-CARD-RULES-SETTLE-030, NC-GYM-CARD-RULES-SETTLE-056
#[test]
fn a_late_record_and_its_clearing_in_one_window_confirm_first_and_then_clear_without_a_flag() {
    let r = Run::example();
    r.open(0, 50_000, 9);
    r.respond(0, 0, response::APPROVED);
    r.clear(0, 0, 400);
    r.record(0, 0, 500);
    let (a, l, s) = (r.auth(0), r.ledger(0), r.approval(0, 0));
    r.settles(
        at(JAN_1, 2),
        &[
            (a, "open_to_buy", 49_600),
            (l, "posted_balance", 400),
            (l, "cycle_purchases", 400),
            (l, "cycle_purchase_count", 1),
            (s, "state", 2),
            (s, "posted", 400),
            (s, "settled_s", 93_600),
        ],
    );
}

// @spec NC-GYM-CARD-RULES-SETTLE-031, NC-GYM-CARD-RULES-SETTLE-046, NC-GYM-CARD-RULES-SETTLE-048
#[test]
fn an_approval_cleared_before_its_decision_and_record_keeps_state_flag_and_posting_when_they_arrive() {
    let r = Run::example();
    r.open(0, 50_000, 9);
    r.clear(0, 0, 400);
    let (a, l, s) = (r.auth(0), r.ledger(0), r.approval(0, 0));
    r.settles(
        at(JAN_1, 2),
        &[
            (a, "open_to_buy", 49_600),
            (l, "posted_balance", 400),
            (l, "cycle_purchases", 400),
            (l, "cycle_purchase_count", 1),
            (s, "state", 2),
            (s, "flags", 1),
            (s, "posted", 400),
            (s, "settled_s", 93_600),
        ],
    );
    r.decide(0, 0, response::APPROVED, 300);
    r.record(0, 0, 300);
    r.settles(at(JAN_1, 3), &[(a, "decision_log", 0), (a, "holds_window", 0), (a, "window_base", 1), (s, "response", 1)]);
    r.settles(at(JAN_1, 4), &[]);
}

// ---------------------------------------------------------------------------------------------------------
// The post rule
// ---------------------------------------------------------------------------------------------------------

// @spec NC-GYM-CARD-RULES-SETTLE-032, NC-GYM-CARD-RULES-SETTLE-033, NC-GYM-CARD-RULES-SETTLE-034, NC-GYM-CARD-RULES-SETTLE-035, NC-GYM-CARD-RULES-SETTLE-036, NC-GYM-CARD-RULES-SETTLE-037, NC-GYM-CARD-RULES-SETTLE-038, NC-GYM-CARD-RULES-SETTLE-039, NC-GYM-CARD-RULES-SETTLE-040, NC-GYM-CARD-RULES-SETTLE-047, NC-GYM-CARD-RULES-SETTLE-056
#[test]
fn a_clearing_of_an_open_approval_is_posted_in_full_and_releases_the_whole_hold() {
    for (k, flag) in [(1, 0), (29_999, 0), (30_000, 0), (30_001, 2), (99_999_999, 2)] {
        let r = Run::example();
        r.open(1, 50_000, 9);
        r.hold(1, 0, 6_000);
        r.hold(1, 2, 30_000);
        let (a, l, s) = (r.auth(1), r.ledger(1), r.approval(1, 2));
        r.set_all(&[(l, "posted_balance", 10), (l, "cycle_purchases", 7), (l, "cycle_purchase_count", 3)]);
        r.clear(1, 2, k);
        let k = k as i128;
        r.settles(
            at(JAN_1, 16),
            &[
                (a, "open_to_buy", 50_000 - 6_000 - 10 - k),
                (l, "posted_balance", 10 + k),
                (l, "confirmed_holds", 6_000),
                (l, "cycle_purchases", 7 + k),
                (l, "cycle_purchase_count", 4),
                (s, "state", 2),
                (s, "flags", flag),
                (s, "hold", 0),
                (s, "posted", k),
                (s, "settled_s", 144_000),
            ],
        );
    }
}

// @spec NC-GYM-CARD-RULES-SETTLE-032, NC-GYM-CARD-RULES-SETTLE-041, NC-GYM-CARD-RULES-SETTLE-042, NC-GYM-CARD-RULES-SETTLE-045
#[test]
fn a_clearing_of_a_pending_approval_clears_it_with_no_approval_alone() {
    // The response when the record is missing, or a record without any response.
    for (code, recorded) in [(0, false), (1, false), (2, false), (15, false), (0, true)] {
        for k in [1, 500, 501, 99_999_999] {
            let r = Run::example();
            r.open(0, 50_000, 9);
            r.set(r.ledger(0), "confirmed_holds", 40);
            if code != 0 {
                r.respond(0, 3, code);
            }
            if recorded {
                r.record(0, 3, 500);
            }
            r.clear(0, 3, k);
            let (l, s, k) = (r.ledger(0), r.approval(0, 3), k as i128);
            r.settles(
                at(JAN_1, 16),
                &[
                    (r.auth(0), "open_to_buy", 50_000 - 40 - k),
                    (l, "posted_balance", k),
                    (l, "cycle_purchases", k),
                    (l, "cycle_purchase_count", 1),
                    (s, "state", 2),
                    (s, "flags", 1),
                    (s, "posted", k),
                    (s, "settled_s", 144_000),
                ],
            );
        }
    }
}

// @spec NC-GYM-CARD-RULES-SETTLE-032, NC-GYM-CARD-RULES-SETTLE-043, NC-GYM-CARD-RULES-SETTLE-044, NC-GYM-CARD-RULES-SETTLE-045
#[test]
fn a_clearing_of_a_declined_approval_is_posted_and_flagged_and_the_approval_stays_declined() {
    // Declined by an earlier step, or by the confirm rule of the step that posts.
    for earlier in [true, false] {
        for k in [1, 500, 501] {
            let r = Run::example();
            r.open(0, 50_000, 9);
            r.set(r.ledger(0), "confirmed_holds", 40);
            r.respond(0, 3, response::DECLINED_FUNDS);
            r.record(0, 3, 500);
            r.clear(0, 3, k);
            let (l, s, k) = (r.ledger(0), r.approval(0, 3), k as i128);
            if earlier {
                r.set_all(&[(s, "state", 3), (s, "settled_s", 86_400)]);
            }
            r.settles(
                at(JAN_1, 16),
                &[
                    (r.auth(0), "open_to_buy", 50_000 - 40 - k),
                    (l, "posted_balance", k),
                    (l, "cycle_purchases", k),
                    (l, "cycle_purchase_count", 1),
                    (s, "state", 3),
                    (s, "flags", 1),
                    (s, "posted", k),
                    (s, "settled_s", 144_000),
                ],
            );
        }
    }
}

// @spec NC-GYM-CARD-RULES-SETTLE-009, NC-GYM-CARD-RULES-SETTLE-056, NC-GYM-CARD-ENGINE-TICK-001
#[test]
fn one_midnight_step_closes_the_window_confirms_posts_cuts_the_statement_and_then_derives_the_open_to_buy() {
    let r = Run::example();
    r.set(WORLD, "last_settle_ns", at(JAN_1, 23));
    r.open(0, 50_000, 1);
    // Request 0 is decided, recorded and cleared within the window, above its amount; 1 stays open; 2 is declined.
    for (n, code, amount) in [(0, 1, 30_000), (1, 1, 4_000), (2, 2, 25_000)] {
        r.decide(0, n, code, amount);
        r.record(0, n, amount);
    }
    r.clear(0, 0, 30_500);
    let (a, l, t) = (r.auth(0), r.ledger(0), r.statement(0, 0));
    let (cleared, open, declined) = (r.approval(0, 0), r.approval(0, 1), r.approval(0, 2));
    r.settles(
        at(JAN_1 + 1, 0),
        &[
            (WORLD, "days_closed", 1),
            (a, "decision_log", 0),
            (a, "holds_window", 0),
            (a, "window_base", 3),
            (a, "open_to_buy", 50_000 - 30_500 - 4_000),
            (l, "posted_balance", 30_500),
            (l, "confirmed_holds", 4_000),
            (l, "cycles_closed", 1),
            (t, "purchases", 30_500),
            (t, "new_balance", 30_500),
            (t, "closing_day", 21_184),
            (t, "cut_day", 21_185),
            (t, "due_day", 21_207),
            (t, "purchase_count", 1),
            (t, "status", 1),
            (cleared, "response", 1),
            (cleared, "state", 2),
            (cleared, "flags", 2),
            (cleared, "posted", 30_500),
            (cleared, "settled_s", 172_800),
            (open, "response", 1),
            (open, "state", 1),
            (open, "hold", 4_000),
            (open, "settled_s", 172_800),
            (declined, "response", 2),
            (declined, "state", 3),
            (declined, "settled_s", 172_800),
        ],
    );
}

// @spec NC-GYM-CARD-RULES-SETTLE-033, NC-GYM-CARD-RULES-SETTLE-034, NC-GYM-CARD-RULES-SETTLE-035, NC-GYM-CARD-RULES-SETTLE-050
#[test]
fn a_clearing_for_an_account_that_is_not_open_is_posted_and_makes_its_open_to_buy_negative() {
    let r = Run::example();
    r.clear(1, 0, 700);
    let (l, s) = (r.ledger(1), r.approval(1, 0));
    r.settles(
        at(JAN_1 + 31, 0),
        &[
            (r.auth(1), "open_to_buy", -700),
            (l, "posted_balance", 700),
            (l, "cycle_purchases", 700),
            (l, "cycle_purchase_count", 1),
            (s, "state", 2),
            (s, "flags", 1),
            (s, "posted", 700),
            (s, "settled_s", 32 * 86_400),
        ],
    );
}

// @spec NC-GYM-CARD-RULES-SETTLE-046, NC-GYM-CARD-RULES-SETTLE-048, NC-GYM-CARD-RULES-SETTLE-058
#[test]
fn a_posted_approval_is_never_posted_again_and_an_open_one_waits_without_a_write() {
    let r = Run::example();
    r.open(0, 50_000, 9);
    r.hold(0, 0, 100);
    r.hold(0, 1, 200);
    r.clear(0, 0, 100);
    r.record(0, 2, 5);
    r.respond(0, 2, response::DECLINED_FUNDS);
    r.clear(0, 2, 5);
    r.tick(at(JAN_1, 1));
    assert_eq!(r.get(r.ledger(0), "posted_balance"), 105);
    for hour in 2..6 {
        r.settles(at(JAN_1, hour), &[]);
    }
}

// @spec NC-GYM-CARD-RULES-SETTLE-047
#[test]
fn the_settled_second_counts_from_the_day_before_the_range_and_is_truncated() {
    for (ts, second) in [
        (at(JAN_1, 0), 86_400),
        (at(JAN_1, 0) + SECOND_NS - 1, 86_400),
        (at(JAN_1, 0) + SECOND_NS, 86_401),
        (at(JAN_1 + 30, 23) + HOUR - 1, 32 * 86_400 - 1),
    ] {
        let r = Run::example();
        r.clear(0, 0, 1);
        r.record(1, 0, 1);
        r.respond(1, 0, response::DECLINED_FUNDS);
        r.tick(ts);
        assert_eq!(r.get(r.approval(0, 0), "settled_s"), second, "post at {ts}");
        assert_eq!(r.get(r.approval(1, 0), "settled_s"), second, "confirm at {ts}");
    }
}

// @spec NC-GYM-CARD-ENGINE-TICK-005, NC-GYM-CARD-RULES-SETTLE-025, NC-GYM-CARD-RULES-SETTLE-033
#[test]
fn every_due_approval_of_a_loaded_table_is_settled_into_the_books_of_its_own_account() {
    let source = Run::new(5, JAN_1, 31, 7);
    for a in 0..5 {
        for n in 0..7 {
            // Due by their bytes alone: odd requests are cleared, even ones only confirmed.
            source.respond(a, n, response::APPROVED);
            source.record(a, n, 10u32.pow(a) * (n + 1));
            if n % 2 == 1 {
                source.clear(a, n, 10u32.pow(a) * (n + 1));
            }
        }
    }
    let r = Run::new(5, JAN_1, 31, 7);
    r.load(&source.bytes());
    r.tick(at(JAN_1, 1));
    for a in 0..5 {
        let unit = 10i128.pow(a);
        assert_eq!(r.get(r.ledger(a), "confirmed_holds"), unit * (1 + 3 + 5 + 7), "account {a}");
        assert_eq!(r.get(r.ledger(a), "posted_balance"), unit * (2 + 4 + 6), "account {a}");
        assert_eq!(r.get(r.ledger(a), "cycle_purchase_count"), 3, "account {a}");
        for n in 0..7 {
            assert_eq!(r.get(r.approval(a, n), "state"), if n % 2 == 1 { 2 } else { 1 }, "account {a} request {n}");
        }
    }
}

// @spec NC-GYM-CARD-RULES-SETTLE-050
#[test]
fn the_open_to_buy_of_every_account_is_derived_from_limit_balance_and_holds_and_not_from_its_old_value() {
    let r = Run::new(3, JAN_1, 31, 2);
    for (a, status, limit, posted, holds) in [(0, 1, 50_000, 20_000, 12_000), (1, 1, 100, 90, 11), (2, 0, 0, -5, 0)] {
        r.set_all(&[
            (r.auth(a), "status", status),
            (r.auth(a), "cycle_day", 28),
            (r.auth(a), "credit_limit", limit),
            (r.auth(a), "open_to_buy", 987_654_321),
            (r.ledger(a), "posted_balance", posted),
            (r.ledger(a), "confirmed_holds", holds),
        ]);
    }
    r.settles(at(JAN_1, 1), &[(r.auth(0), "open_to_buy", 18_000), (r.auth(1), "open_to_buy", -1), (r.auth(2), "open_to_buy", 5)]);
}

// ---------------------------------------------------------------------------------------------------------
// Closed days
// ---------------------------------------------------------------------------------------------------------

/// Account `a` of 28 has cycle day `a + 1`, so the statements cut show which days a step closed.
fn one_account_per_cycle_day(start_day: u32, days: u32) -> Run {
    let r = Run::new(28, start_day, days, 1);
    for a in 0..28 {
        r.open(a, 1_000, a as u8 + 1);
    }
    r
}

// @spec NC-GYM-CARD-RULES-STMT-001, NC-GYM-CARD-RULES-STMT-002, NC-GYM-CARD-RULES-STMT-005, NC-GYM-CARD-RULES-STMT-007
#[test]
fn a_step_closes_exactly_the_days_between_the_last_step_and_its_own_day() {
    let midnight = at(JAN_1 + 5, 0);
    // Last effective TICK (0: none), this one, and the January days that close.
    let cases = [
        (0, at(JAN_1, 0), 1..1),
        (0, at(JAN_1, 23), 1..1),
        (0, at(JAN_1 + 3, 5), 1..4),
        (0, at(JAN_1 + 31, 0), 1..32),
        (at(JAN_1 + 4, 1), midnight - 1, 5..5),
        (midnight - 1, midnight, 5..6),
        (midnight, midnight + 1, 6..6),
        (midnight, at(JAN_1 + 6, 0), 6..7),
        (at(JAN_1 + 2, 12), at(JAN_1 + 6, 1), 3..7),
    ];
    for (last, ts, closed) in cases {
        let r = one_account_per_cycle_day(JAN_1, 31);
        r.set(WORLD, "last_settle_ns", last);
        r.set(WORLD, "days_closed", 9);
        r.tick(ts);
        assert_eq!(r.get(WORLD, "days_closed"), 9 + closed.len() as i128, "from {last} to {ts}");
        for a in 0..28 {
            let day = a + 1;
            let cut = closed.contains(&day);
            assert_eq!(r.get(r.statement(a, 0), "status"), cut as i128, "day {day} from {last} to {ts}");
            assert_eq!(r.get(r.ledger(a), "cycles_closed"), cut as i128, "day {day} from {last} to {ts}");
            assert_eq!(r.get(r.statement(a, 0), "closing_day"), if cut { (JAN_1 + a) as i128 } else { 0 });
        }
    }
}

// @spec NC-GYM-CARD-RULES-STMT-004, NC-GYM-CARD-RULES-STMT-009, NC-GYM-CARD-RULES-STMT-022, NC-GYM-CARD-RULES-STMT-025, NC-GYM-CARD-RULES-STMT-026, NC-GYM-CARD-RULES-STMT-035
#[test]
fn one_step_that_closes_three_cycles_cuts_them_in_order_with_all_its_postings_on_the_first() {
    let r = Run::new(2, JAN_1, 366, 3);
    r.open(1, 50_000, 10);
    r.clear(1, 0, 300);
    r.clear(1, 1, 200);
    // Cleared on 1 April, after all three closing days.
    r.set(r.approval(1, 1), "clearing_s", 92 * 86_400);
    let ts = at(date(2028, 4, 2), 6);
    let (l, settled) = (r.ledger(1), 93 * 86_400 + 21_600);
    let mut changes = vec![
        (WORLD, "days_closed", 92),
        (r.auth(1), "open_to_buy", 49_500),
        (l, "posted_balance", 500),
        (l, "cycles_closed", 3),
    ];
    for (n, k) in [(0, 300), (1, 200)] {
        let s = r.approval(1, n);
        changes.extend([(s, "state", 2), (s, "flags", 1), (s, "posted", k), (s, "settled_s", settled)]);
    }
    for (c, month) in [(0, 1), (1, 2), (2, 3)] {
        let t = r.statement(1, c);
        let first = c == 0;
        changes.extend([
            (t, "previous_balance", if first { 0 } else { 500 }),
            (t, "purchases", if first { 500 } else { 0 }),
            (t, "purchase_count", if first { 2 } else { 0 }),
            (t, "new_balance", 500),
            (t, "closing_day", date(2028, month, 10) as i128),
            (t, "cut_day", date(2028, 4, 2) as i128),
            // Due on the 5th; 2 April + 21 days is 23 April.
            (t, "due_day", date(2028, 5, 5) as i128),
            (t, "cycle_index", c as i128),
            (t, "status", 1),
        ]);
    }
    r.settles(ts, &changes);
}

// @spec NC-GYM-CARD-RULES-STMT-006
#[test]
fn an_account_that_is_not_open_closes_no_cycle() {
    let r = Run::example();
    r.set(r.auth(0), "cycle_day", 5);
    r.set(r.ledger(0), "cycle_purchases", 12);
    r.settles(at(JAN_1 + 31, 0), &[(WORLD, "days_closed", 31)]);
}

// @spec NC-GYM-CARD-RULES-STMT-008
#[test]
fn an_account_opened_in_a_window_that_closes_several_days_closes_its_cycle_also_on_a_day_before_its_opening() {
    let r = Run::new(1, JAN_1, 60, 1);
    r.settles(at(JAN_1, 0), &[]);
    // Opened on 12 February. The slot does not say when.
    r.open(0, 1_000, 10);
    r.tick(at(date(2028, 2, 13), 0));
    assert_eq!(r.get(r.ledger(0), "cycles_closed"), 2);
    assert_eq!(r.get(r.statement(0, 0), "closing_day"), date(2028, 1, 10) as i128);
    assert_eq!(r.get(r.statement(0, 1), "closing_day"), date(2028, 2, 10) as i128);
}

// ---------------------------------------------------------------------------------------------------------
// Statements
// ---------------------------------------------------------------------------------------------------------

// @spec NC-GYM-CARD-RULES-STMT-009, NC-GYM-CARD-RULES-STMT-012, NC-GYM-CARD-RULES-STMT-013, NC-GYM-CARD-RULES-STMT-014, NC-GYM-CARD-RULES-STMT-015, NC-GYM-CARD-RULES-STMT-017, NC-GYM-CARD-RULES-STMT-018, NC-GYM-CARD-RULES-STMT-019, NC-GYM-CARD-RULES-STMT-020, NC-GYM-CARD-RULES-STMT-021, NC-GYM-CARD-RULES-STMT-022, NC-GYM-CARD-RULES-STMT-023, NC-GYM-CARD-RULES-STMT-024
#[test]
fn a_later_statement_copies_the_ledger_and_takes_its_previous_balance_from_the_statement_before() {
    let r = Run::new(3, JAN_1, 366, 1);
    r.set(WORLD, "last_settle_ns", at(date(2028, 5, 17), 23));
    r.open(1, 50_000, 17);
    let (a, l) = (r.auth(1), r.ledger(1));
    r.set_all(&[
        (a, "open_to_buy", 40_000),
        (l, "posted_balance", 9_000),
        (l, "confirmed_holds", 1_000),
        (l, "cycle_purchases", 2_500),
        (l, "cycle_purchase_count", 6),
        (l, "cycles_closed", 4),
        // Not what the ledger would give, so that the source of the value shows.
        (r.statement(1, 3), "new_balance", 6_501),
        (r.statement(1, 3), "status", 1),
    ]);
    let t = r.statement(1, 4);
    r.settles(
        at(date(2028, 5, 18), 0),
        &[
            (WORLD, "days_closed", 1),
            (l, "cycle_purchases", 0),
            (l, "cycle_purchase_count", 0),
            (l, "cycles_closed", 5),
            (t, "previous_balance", 6_501),
            (t, "purchases", 2_500),
            (t, "new_balance", 9_000),
            (t, "closing_day", date(2028, 5, 17) as i128),
            (t, "cut_day", date(2028, 5, 18) as i128),
            (t, "due_day", date(2028, 6, 12) as i128),
            (t, "purchase_count", 6),
            (t, "cycle_index", 4),
            (t, "status", 1),
        ],
    );
}

// @spec NC-GYM-CARD-RULES-STMT-011, NC-GYM-CARD-RULES-STMT-016
#[test]
fn a_first_statement_is_cut_with_zero_balances_and_a_previous_balance_of_zero() {
    let r = Run::example();
    r.open(1, 50_000, 28);
    let t = r.statement(1, 0);
    // Bytes that no stream leaves there: the fields are written, not assumed to be zero.
    r.set_all(&[(t, "previous_balance", -1), (t, "purchases", 7), (t, "purchase_count", 7), (t, "cycle_index", 7)]);
    r.settles(
        at(JAN_1 + 28, 0),
        &[
            (WORLD, "days_closed", 28),
            (r.ledger(1), "cycles_closed", 1),
            (t, "previous_balance", 0),
            (t, "purchases", 0),
            (t, "purchase_count", 0),
            (t, "cycle_index", 0),
            (t, "closing_day", (JAN_1 + 27) as i128),
            (t, "cut_day", (JAN_1 + 28) as i128),
            (t, "due_day", date(2028, 2, 23) as i128),
            (t, "status", 1),
        ],
    );
}

// @spec NC-GYM-CARD-RULES-STMT-027, NC-GYM-CARD-RULES-STMT-028
#[test]
fn each_statement_carries_the_postings_since_the_one_before_and_later_ones_stay_on_the_ledger() {
    let r = Run::new(2, JAN_1, 60, 8);
    r.open(0, 50_000, 3);
    let feb = date(2028, 2, 3);
    // The TICK that posts each clearing.
    for (n, (k, ts)) in [
        (100, at(JAN_1 + 1, 4)),
        (250, at(JAN_1 + 2, 9)),
        (40, at(JAN_1 + 3, 0)),
        (7, at(JAN_1 + 3, 1)),
        (8, at(feb, 23)),
        (9, at(feb + 1, 1)),
        (10, at(JAN_1 + 60, 0)),
    ]
    .into_iter()
    .enumerate()
    {
        if n == 5 {
            r.tick(at(feb + 1, 0));
        }
        r.clear(0, n as u32, k);
        r.tick(ts);
    }
    let (l, s0, s1) = (r.ledger(0), r.statement(0, 0), r.statement(0, 1));
    assert_eq!([r.get(s0, "purchases"), r.get(s0, "purchase_count"), r.get(s0, "new_balance")], [390, 3, 390]);
    assert_eq!([r.get(s1, "purchases"), r.get(s1, "purchase_count"), r.get(s1, "new_balance")], [15, 2, 405]);
    assert_eq!(r.get(s1, "previous_balance"), 390);
    assert_eq!([r.get(l, "cycle_purchases"), r.get(l, "cycle_purchase_count"), r.get(l, "posted_balance")], [19, 2, 424]);
    assert_eq!(r.get(l, "cycles_closed"), 2);
}

// @spec NC-GYM-CARD-RULES-STMT-031
#[test]
fn the_due_day_is_the_first_fixed_day_of_the_month_at_least_21_days_after_the_cut() {
    // Cycle day, day of the step that cuts, due date. Every closing day lies in the month of the cut.
    let cases = [
        (1, (2028, 1, 2), (2028, 1, 24)),
        // 21 days after the cut to the day, and one day too late for January.
        (1, (2028, 1, 3), (2028, 1, 24)),
        (1, (2028, 1, 4), (2028, 2, 24)),
        (5, (2028, 1, 6), (2028, 1, 28)),
        (6, (2028, 1, 7), (2028, 2, 1)),
        (28, (2028, 1, 29), (2028, 2, 23)),
        (28, (2028, 1, 31), (2028, 2, 23)),
        // February 2028 has 29 days.
        (5, (2028, 2, 6), (2028, 2, 28)),
        (5, (2028, 2, 7), (2028, 2, 28)),
        (5, (2028, 2, 8), (2028, 3, 28)),
        (6, (2028, 2, 7), (2028, 3, 1)),
        (6, (2028, 2, 9), (2028, 3, 1)),
        (6, (2028, 2, 10), (2028, 4, 1)),
        (7, (2028, 2, 8), (2028, 3, 2)),
        (28, (2028, 2, 29), (2028, 3, 23)),
        (28, (2028, 12, 29), (2029, 1, 23)),
        (6, (2028, 12, 7), (2029, 1, 1)),
    ];
    for (cycle_day, (y, m, d), (dy, dm, dd)) in cases {
        let r = Run::new(1, JAN_1, 366, 1);
        let cut = date(y, m, d);
        r.set(WORLD, "last_settle_ns", at(date(y, m, cycle_day), 12));
        r.open(0, 1_000, cycle_day as u8);
        r.tick(at(cut, 12));
        let t = r.statement(0, 0);
        assert_eq!(r.get(t, "closing_day"), date(y, m, cycle_day) as i128, "cycle day {cycle_day}, cut {y}-{m}-{d}");
        assert_eq!(r.get(t, "cut_day"), cut as i128, "cycle day {cycle_day}, cut {y}-{m}-{d}");
        assert_eq!(r.get(t, "due_day"), date(dy, dm, dd) as i128, "cycle day {cycle_day}, cut {y}-{m}-{d}");
    }
}

// @spec NC-GYM-CARD-RULES-STMT-005, NC-GYM-CARD-RULES-STMT-007, NC-GYM-CARD-RULES-STMT-009, NC-GYM-CARD-RULES-STMT-014, NC-GYM-CARD-RULES-STMT-023, NC-GYM-CARD-RULES-STMT-031, NC-GYM-CARD-RULES-STMT-032
#[test]
fn over_the_leap_year_2028_every_cycle_day_closes_once_a_month_with_its_due_day() {
    let r = one_account_per_cycle_day(JAN_1, 366);
    for day in JAN_1..=JAN_1 + 366 {
        r.tick(at(day, 0));
    }
    assert_eq!(r.get(WORLD, "days_closed"), 366);
    assert_eq!(r.get(WORLD, "windows_settled"), 367);
    for a in 0..28 {
        assert_eq!(r.get(r.ledger(a), "cycles_closed"), 12);
        let e = if a < 5 { a + 24 } else { a - 4 };
        for c in 0..12 {
            let t = r.statement(a, c);
            let closing = date(2028, c + 1, a + 1);
            let due = (closing + 22..).find(|&d| calendar(d).2 == e).unwrap();
            let got = ["closing_day", "cut_day", "due_day", "cycle_index", "status"].map(|f| r.get(t, f));
            assert_eq!(got, [closing, closing + 1, due, c, 1].map(i128::from), "cycle day {}, cycle {c}", a + 1);
            assert!((23..=26).contains(&(due - closing)), "cycle day {}, cycle {c}: {} days", a + 1, due - closing);
        }
    }
}

// ---------------------------------------------------------------------------------------------------------
// The handler: determinism, bytes, bounds
// ---------------------------------------------------------------------------------------------------------

// @spec NC-GYM-CARD-ENGINE-TICK-006
#[test]
fn the_tick_id_changes_no_byte() {
    for ts in [at(JAN_1 + 1, 0), at(JAN_1, 0) - 1] {
        let tables = [0, 1, 7, u64::MAX].map(|id| {
            let r = busy();
            Settlement::new(r.constants).on_tick(id, ts, &r.table);
            r.bytes()
        });
        assert!(tables[0] != busy().bytes(), "the TICK at {ts} is handled");
        assert!(tables.iter().all(|t| *t == tables[0]), "TICK at {ts}");
    }
}

// @spec NC-GYM-CARD-ENGINE-TICK-007
#[test]
fn a_handler_that_has_settled_other_tables_leaves_what_a_new_one_leaves() {
    let mut used = Settlement::new(busy().constants);
    for ts in [at(JAN_1, 0), at(JAN_1 + 9, 3), at(JAN_1 + 9, 3), at(JAN_1 + 31, 0), at(JAN_1 + 32, 0)] {
        let before = busy();
        used.on_tick(1, ts, &before.table);
    }
    for ts in [at(JAN_1, 1), at(JAN_1 + 1, 0), at(JAN_1 + 20, 0), at(JAN_1 + 32, 0)] {
        let (old, new) = (busy(), busy());
        used.on_tick(1, ts, &old.table);
        new.tick(ts);
        assert!(new.bytes() != busy().bytes(), "the TICK at {ts} is handled");
        assert!(old.bytes() == new.bytes(), "TICK at {ts}");
    }
}

/// A source file without its line comments.
fn code_of(path: &std::path::Path) -> String {
    let source = std::fs::read_to_string(path).unwrap_or_else(|e| panic!("{}: {e}", path.display()));
    source.lines().map(|line| line.split("//").next().unwrap_or("").to_string() + "\n").collect()
}

/// The code of the module `settle`, its unit tests left out, and of the file of the noted slots.
fn handler_source() -> [String; 2] {
    let src = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("src");
    let mut text = String::new();
    for entry in std::fs::read_dir(src.join("settle")).expect("the module's directory") {
        let path = entry.expect("a directory entry").path();
        assert_eq!(path.extension().and_then(|e| e.to_str()), Some("rs"), "{} is scanned too", path.display());
        if !path.ends_with("tests.rs") {
            text += &code_of(&path);
        }
    }
    assert!(text.contains("impl TickHandler for Settlement"), "the scan reads the handler");
    assert!(text.contains("#[cfg(test)]\n#[path = \"tests.rs\"]\nmod tests;"), "the file left out is in no build but that of the tests");
    let noted = code_of(&src.join("run/assemble/addressed.rs"));
    assert!(noted.contains("impl Visits") && noted.contains("for Noting<S>"), "the scan reads both sides of the queue");
    [text, noted]
}

fn assert_names_none_of(texts: &[String], forbidden: &[&str]) {
    for word in texts.iter().flat_map(|t| t.split(|c: char| !c.is_alphanumeric() && c != '_')) {
        assert!(!forbidden.contains(&word), "the source names `{word}`");
    }
}

// @spec NC-GYM-CARD-ENGINE-TICK-008, NC-GYM-CARD-ENGINE-TICK-009
#[test]
fn the_source_of_the_handler_names_no_clock_and_no_io() {
    let texts = handler_source();
    assert_names_none_of(&texts, &["time", "clock", "cadence", "MonotonicClock", "thread", "fs", "net", "io", "process", "env", "os"]);
    assert_names_none_of(&texts, &["print", "println", "eprint", "eprintln", "dbg", "File", "FileSink", "FileSource", "savepoint"]);
}

/// Part of TICK-013 and SETTLE-079: words that allocate, in every file of the module and in that of the noted slots.
/// The latter makes two buffers and the queue they share, once; these places are named here, and so are those that name
/// a type and allocate nothing. The scan does not see an allocation inside a function of another module, nor a buffer
/// that grows; the buffers have a test of their own beside them.
// @spec NC-GYM-CARD-ENGINE-TICK-013, NC-GYM-CARD-ENGINE-SETTLE-079
#[test]
fn the_source_of_the_handler_names_nothing_that_allocates_but_the_two_buffers_and_their_queue() {
    let [handler, mut noted] = handler_source();
    for (allowed, times) in [
        // The allocations, all in `note`.
        ("let slots = Vec::with_capacity(CAPACITY);", 1),
        ("listed: Vec::with_capacity(CAPACITY),", 1),
        ("let queue = Arc::new(Mutex::new(Queue {", 1),
        // A second handle to the queue, and a list without memory.
        ("queue: queue.clone()", 1),
        ("listed: Vec::new(),", 1),
        // Types.
        ("Arc<Mutex<Queue>>", 2),
        ("Vec<u32>", 3),
        ("use std::sync::{Arc,", 1),
    ] {
        assert_eq!(noted.matches(allowed).count(), times, "`{allowed}`");
        noted = noted.replace(allowed, "");
    }
    assert!(!handler.contains("StateTable::new"), "the handler makes no second table");
    let texts = [handler, noted];
    assert_names_none_of(&texts, &["Vec", "vec", "Box", "Rc", "Arc", "String", "Cow", "PathBuf", "VecDeque", "BinaryHeap", "LinkedList", "BTreeMap", "BTreeSet"]);
    assert_names_none_of(&texts, &["format", "collect", "to_vec", "to_owned", "to_string", "clone", "concat", "join", "repeat", "sort", "into", "describe", "format_date"]);
}

/// The bounds stand before the first check of a debug build and under no condition; one constant switches the two checks
/// on the index, and nothing else depends on the build.
// @spec NC-GYM-CARD-ENGINE-TICK-011, NC-GYM-CARD-ENGINE-TICK-012, NC-GYM-CARD-ENGINE-SETTLE-076
#[test]
fn the_handler_asserts_its_bounds_in_every_build_and_only_the_two_checks_on_the_index_in_debug_builds() {
    let texts = handler_source();
    assert_names_none_of(&texts, &["debug_assert", "debug_assert_eq", "debug_assert_ne"]);
    let [handler, noted] = texts;
    assert_eq!(handler.matches("debug_assertions").count(), 0);
    assert_eq!(noted.matches("debug_assertions").count(), 1);
    assert!(noted.contains("pub const COMPARED_WITH_THE_SCAN: bool = cfg!(debug_assertions);"));
    // The import and the two uses.
    assert_eq!(handler.matches("COMPARED_WITH_THE_SCAN").count(), 3);
    let first = "        self.assert_bounds();\n        if let (true, Some(listed)) = (COMPARED_WITH_THE_SCAN, listed) {\n            self.assert_listed(listed);\n        }\n";
    let second = "        if COMPARED_WITH_THE_SCAN && listed.is_some() {\n            self.assert_none_left_due();\n        }\n        settled\n    }";
    assert!(handler.contains(first), "the bounds and the check before the first write");
    assert!(handler.contains(second), "the check after the visits, at the end of the step");
}

// @spec NC-GYM-CARD-ENGINE-TICK-016
#[test]
fn every_stored_sum_wraps_at_the_width_of_its_field() {
    let r = Run::example();
    let (max, min) = (i64::MAX as i128, i64::MIN as i128);
    let (a, l) = (r.auth(0), r.ledger(0));
    r.set_all(&[
        (WORLD, "windows_settled", u32::MAX.into()),
        (WORLD, "days_closed", u32::MAX.into()),
        (WORLD, "recon_breaks", u32::MAX.into()),
        (l, "posted_balance", max),
        (l, "confirmed_holds", max),
        (l, "cycle_purchases", max),
        (l, "cycle_purchase_count", u16::MAX.into()),
    ]);
    r.set(r.ledger(1), "confirmed_holds", min);
    r.clear(0, 3, 5);
    r.decide(0, 0, response::APPROVED, 11);
    r.record(0, 0, 10);
    // Account 1: a hold of 10 leaves a sum that is already the least value.
    let (open, posted, released) = (r.approval(0, 0), r.approval(0, 3), r.approval(1, 0));
    r.record(1, 0, 10);
    r.respond(1, 0, response::APPROVED);
    r.set_all(&[(released, "state", 1), (released, "hold", 10)]);
    r.clear(1, 0, 10);
    let wrapped = |posted: i64, holds: i64| 0i64.wrapping_sub(posted).wrapping_sub(holds) as i128;
    r.settles(
        at(JAN_1 + 1, 0),
        &[
            (WORLD, "windows_settled", 0),
            (WORLD, "days_closed", 0),
            (WORLD, "recon_breaks", 0),
            (a, "decision_log", 0),
            (a, "holds_window", 0),
            (a, "window_base", 1),
            (a, "open_to_buy", wrapped(i64::MIN + 4, i64::MIN + 9)),
            (l, "posted_balance", min + 4),
            (l, "confirmed_holds", min + 9),
            (l, "cycle_purchases", min + 4),
            (l, "cycle_purchase_count", 0),
            (open, "response", 1),
            (open, "state", 1),
            (open, "hold", 10),
            (open, "settled_s", 172_800),
            (posted, "state", 2),
            (posted, "flags", 1),
            (posted, "posted", 5),
            (posted, "settled_s", 172_800),
            (r.auth(1), "open_to_buy", wrapped(10, i64::MAX - 9)),
            (r.ledger(1), "confirmed_holds", max - 9),
            (r.ledger(1), "posted_balance", 10),
            (r.ledger(1), "cycle_purchases", 10),
            (r.ledger(1), "cycle_purchase_count", 1),
            (released, "state", 2),
            (released, "hold", 0),
            (released, "posted", 10),
            (released, "settled_s", 172_800),
        ],
    );
    r.set(WORLD, "ticks_ignored", u32::MAX);
    r.tick(0);
    assert_eq!(r.get(WORLD, "ticks_ignored"), 0);
}

// @spec NC-GYM-CARD-ENGINE-TICK-011, NC-GYM-CARD-ENGINE-TICK-014
#[test]
fn a_window_that_is_not_within_the_accounts_block_panics_before_any_byte_changes() {
    // Base and next of the last account, with N = 4. The accounts before it have work.
    for (base, next) in [(1, 0), (4, 3), (0, 5), (5, 5), (65_535, 65_535), (65_535, 0), (0, 65_535)] {
        let r = busy();
        r.set_all(&[(r.auth(1), "window_base", base), (r.auth(1), "window_next", next)]);
        r.refuses(at(JAN_1 + 1, 0), &format!("window {base}..{next}"));
        // An ignored TICK reads no account.
        r.ignores(at(JAN_1, 0) - 1);
    }
    let r = busy();
    r.set_all(&[(r.auth(1), "window_base", 4), (r.auth(1), "window_next", 4)]);
    r.tick(at(JAN_1 + 1, 0));
}

// @spec NC-GYM-CARD-ENGINE-TICK-012, NC-GYM-CARD-ENGINE-TICK-014, NC-GYM-CARD-RULES-STMT-010
#[test]
fn a_cycle_close_after_the_last_statement_slot_is_skipped_and_only_more_statements_than_slots_panic() {
    // Two months: C = 2. The steps close 10 January, or 10 January and 10 February, for account 1.
    let (one_close, two_closes) = (date(2028, 1, 11), date(2028, 2, 11));
    let table = |cut: u32| {
        let r = Run::new(2, JAN_1, 60, 4);
        r.open(0, 500, 3);
        r.clear(0, 0, 1);
        r.open(1, 500, 10);
        r.clear(1, 0, 20);
        let l = r.ledger(1);
        r.set_all(&[(l, "cycles_closed", cut.into()), (l, "posted_balance", 70), (l, "cycle_purchases", 6), (l, "cycle_purchase_count", 2)]);
        for c in 0..cut.min(2) {
            // What an earlier step cut; the last of them leaves 6 of the 70 on the ledger.
            r.set_all(&[(r.statement(1, c), "status", 1), (r.statement(1, c), "new_balance", 64), (r.statement(1, c), "closing_day", 9)]);
        }
        r
    };
    // Statements cut before, day of the step, statements the step cuts for account 1.
    for (cut, day, cuts) in [(0, one_close, 1), (0, two_closes, 2), (1, one_close, 1), (1, two_closes, 1), (2, one_close, 0), (2, two_closes, 0)] {
        let r = table(cut);
        let (l0, l1, day_s) = (r.ledger(0), r.ledger(1), ((day - JAN_1 + 1) * 86_400) as i128);
        let months: u32 = if day == one_close { 1 } else { 2 };
        // The rest of the step: both clearings are posted, both open-to-buys derived, account 0's cycles closed.
        let mut changes = vec![
            (WORLD, "days_closed", (day - JAN_1) as i128),
            (r.auth(0), "open_to_buy", 499),
            (r.auth(1), "open_to_buy", 410),
            (l0, "posted_balance", 1),
            (l0, "cycles_closed", months as i128),
            (l1, "posted_balance", 90),
            (l1, "cycles_closed", (cut + cuts) as i128),
            // A close that is skipped takes nothing off the ledger.
            (l1, "cycle_purchases", if cuts == 0 { 26 } else { 0 }),
            (l1, "cycle_purchase_count", if cuts == 0 { 3 } else { 0 }),
        ];
        for (a, k) in [(0, 1), (1, 20)] {
            let s = r.approval(a, 0);
            changes.extend([(s, "state", 2), (s, "flags", 1), (s, "posted", k), (s, "settled_s", day_s)]);
        }
        // Due on the 26th for cycle day 3 and on the 5th for cycle day 10.
        let due = if day == one_close { [date(2028, 2, 26), date(2028, 2, 5)] } else { [date(2028, 3, 26), date(2028, 3, 5)] };
        for (account, before, count, cycle_day, balance, purchases, postings) in [(0, 0, months, 3, 1, 1, 1), (1, cut, cuts, 10, 90, 26, 3)] {
            for i in 0..count {
                let (t, first) = (r.statement(account, before + i), i == 0);
                let previous = match (first, before) {
                    (true, 0) => 0,
                    (true, _) => 64,
                    (false, _) => balance,
                };
                changes.extend([
                    (t, "previous_balance", previous),
                    (t, "purchases", if first { purchases } else { 0 }),
                    (t, "purchase_count", if first { postings } else { 0 }),
                    (t, "new_balance", balance),
                    (t, "closing_day", date(2028, i + 1, cycle_day) as i128),
                    (t, "cut_day", day as i128),
                    (t, "due_day", due[account as usize] as i128),
                    (t, "cycle_index", (before + i) as i128),
                    (t, "status", 1),
                ]);
            }
        }
        r.settles(at(day, 0), &changes);
    }
    for cut in [3, 65_535] {
        for day in [one_close - 1, one_close, two_closes] {
            table(cut).refuses(at(day, 0), &format!("{cut} statements cut before day {day}"));
        }
    }
}

/// The bound is one on every account, open or not, and not only on those that close a cycle at the step.
// @spec NC-GYM-CARD-ENGINE-TICK-012
#[test]
fn more_statements_than_slots_panics_also_when_the_step_closes_no_cycle() {
    let r = Run::example();
    r.set(r.ledger(1), "cycles_closed", 1);
    r.settles(at(JAN_1, 0), &[]);
    r.set(r.ledger(1), "cycles_closed", 2);
    r.refuses(at(JAN_1, 1), "2 statements cut with C = 1");
}

/// A table of random bytes whose windows and statement counts are mostly within bounds, and its last TICK.
fn random_table(rng: &mut SplitMix64) -> Run {
    let r = Run::new(3, JAN_1, 60, 5);
    let mut bytes = vec![0; r.table.slot_count() as usize * 64];
    bytes.chunks_mut(8).for_each(|w| w.copy_from_slice(&rng.next().to_le_bytes()));
    r.load(&bytes);
    let last = match rng.next() % 16 {
        0 => rng.next(),
        1 => rng.next() % at(JAN_1, 0),
        2..=4 => 0,
        _ => at(JAN_1, 0) + rng.next() % (60 * DAY_NS),
    };
    r.set(WORLD, "last_settle_ns", last);
    for a in 0..3 {
        let base = rng.next() % 6;
        r.set(r.auth(a), "window_base", base);
        r.set(r.auth(a), "window_next", if rng.next().is_multiple_of(32) { rng.next() % 65_536 } else { base + rng.next() % (6 - base) });
        r.set(r.auth(a), "status", rng.next() % 3);
        r.set(r.auth(a), "cycle_day", rng.next() % 33);
        r.set(r.ledger(a), "cycles_closed", rng.next() % 32 / 10);
        for n in 0..5 {
            let s = r.approval(a, n);
            if !rng.next().is_multiple_of(8) {
                r.set_all(&[(s, "legs", (rng.next() % 4).into()), (s, "state", (rng.next() % 4).into())]);
            }
            for zero in ["posted", "response"] {
                if rng.next().is_multiple_of(2) {
                    r.set(s, zero, 0);
                }
            }
        }
    }
    r
}

// @spec NC-GYM-CARD-ENGINE-TICK-010, NC-GYM-CARD-ENGINE-TICK-014, NC-GYM-CARD-ENGINE-TICK-015, NC-GYM-CARD-RULES-SETTLE-049, NC-GYM-CARD-RULES-SETTLE-057
#[test]
fn on_random_tables_the_handler_panics_on_its_two_bounds_alone_and_writes_only_the_bytes_the_rules_name() {
    let mut rng = SplitMix64::new(0x5E77_1E00);
    let end = JAN_1 + 60;
    let dom: Vec<u32> = (0..=end).map(|d| calendar(d).2).collect();
    let mut seen = [0; 3];
    for case in 0..600 {
        let r = random_table(&mut rng);
        let ts = match rng.next() % 16 {
            0 => rng.next(),
            1 => at(end, 0),
            2 => at(JAN_1, 0),
            _ => at(JAN_1, 0) - DAY_NS + rng.next() % (62 * DAY_NS),
        };
        let last = r.get(WORLD, "last_settle_ns") as u64;
        let effective = (at(JAN_1, 0)..=at(end, 0)).contains(&ts) && ts > last;
        let first = if last == 0 { JAN_1 } else { (last / DAY_NS).min(end as u64) as u32 };
        let closes = |a: u32| -> i128 {
            if !effective || r.get(r.auth(a), "status") != 1 {
                return 0;
            }
            (first..(ts / DAY_NS) as u32).filter(|&d| dom[d as usize] as i128 == r.get(r.auth(a), "cycle_day")).count() as i128
        };
        let cut: Vec<_> = (0..3).map(|a| (r.get(r.ledger(a), "cycles_closed"), closes(a))).collect();
        let bad_window = |a: u32| {
            let (base, next) = (r.get(r.auth(a), "window_base"), r.get(r.auth(a), "window_next"));
            !(base <= next && next <= 5)
        };
        let panics = effective && (0..3).any(|a| bad_window(a) || cut[a as usize].0 > 2);
        seen[if panics { 2 } else { effective as usize }] += 1;

        let before = r.bytes();
        let call = catch_unwind(AssertUnwindSafe(|| r.tick(ts)));
        assert_eq!(call.is_err(), panics, "case {case}: TICK at {ts} after {last}");
        let after = r.bytes();
        for (i, _) in before.iter().zip(&after).enumerate().filter(|(_, (b, a))| b != a) {
            let (slot, byte) = ((i / 64) as u32, i % 64);
            let named = match r.kind(slot) {
                _ if panics => false,
                SlotKind::World if !effective => matches!(byte, 0..=7 | 24..=27),
                _ if !effective => false,
                SlotKind::World => matches!(byte, 0..=23 | 28..=31),
                SlotKind::Auth => matches!(byte, 2..=3 | 8..=23 | 28..=31),
                SlotKind::Ledger => byte < 28,
                SlotKind::Statement => {
                    let (a, c) = ((slot - r.statement(0, 0)) / 2, ((slot - r.statement(0, 0)) % 2) as i128);
                    let (base, n) = cut[a as usize];
                    byte < 41 && (base..(base + n).min(2)).contains(&c)
                }
                SlotKind::Approval => matches!(byte, 48..=50 | 52..=63),
            };
            assert!(named, "case {case}: byte {byte} of slot {slot} ({}) changed", r.kind(slot).name());
        }
        for a in (0..3).filter(|_| !panics) {
            let (base, n) = cut[a as usize];
            assert_eq!(r.get(r.ledger(a), "cycles_closed"), if n == 0 { base } else { (base + n).min(2) }, "case {case}: account {a}");
        }
    }
    assert!(seen.iter().all(|&n| n >= 30), "ignored, settled and refused TICKs all occur: {seen:?}");
}

// ---------------------------------------------------------------------------------------------------------
// The worked example
// ---------------------------------------------------------------------------------------------------------

// @spec NC-GYM-CARD-RULES-SETTLE-051, NC-GYM-CARD-RULES-SETTLE-053, NC-GYM-CARD-RULES-SETTLE-055, NC-GYM-CARD-RULES-STMT-033, NC-GYM-CARD-RULES-STMT-034, NC-GYM-CARD-ENGINE-TICK-001
#[test]
fn the_worked_example_settles_hour_by_hour_on_a_table_filled_as_intake_fills_it() {
    let r = Run::example();
    assert_eq!([r.auth(0), r.ledger(0), r.statement(0, 0), r.approval(0, 0), r.approval(1, 0)], [1, 3, 5, 7, 11]);
    r.open(0, 50_000, 1);
    for hour in 0..10 {
        r.settles(at(JAN_1, hour), &[]);
    }
    r.decide(0, 0, response::APPROVED, 30_000);
    r.record(0, 0, 30_000);
    r.decide(0, 1, response::DECLINED_FUNDS, 25_000);
    r.record(0, 1, 25_000);
    assert_eq!(r.get(1, "decision_log"), 0x21);
    r.settles(
        at(JAN_1, 10),
        &[
            (1, "window_base", 2),
            (1, "open_to_buy", 20_000),
            (1, "decision_log", 0),
            (1, "holds_window", 0),
            (3, "confirmed_holds", 30_000),
            (7, "response", 1),
            (7, "state", 1),
            (7, "hold", 30_000),
            (7, "settled_s", 122_400),
            (8, "response", 2),
            (8, "state", 3),
            (8, "settled_s", 122_400),
        ],
    );
    for hour in 11..16 {
        r.settles(at(JAN_1, hour), &[]);
    }
    r.clear(0, 0, 30_000);
    r.settles(
        at(JAN_1, 16),
        &[
            (3, "posted_balance", 30_000),
            (3, "confirmed_holds", 0),
            (3, "cycle_purchases", 30_000),
            (3, "cycle_purchase_count", 1),
            (7, "state", 2),
            (7, "hold", 0),
            (7, "posted", 30_000),
            (7, "settled_s", 144_000),
        ],
    );
    for hour in 17..24 {
        r.settles(at(JAN_1, hour), &[]);
    }
    r.settles(
        at(JAN_1 + 1, 0),
        &[
            (WORLD, "windows_settled", 25),
            (WORLD, "days_closed", 1),
            (3, "cycle_purchases", 0),
            (3, "cycle_purchase_count", 0),
            (3, "cycles_closed", 1),
            (5, "purchases", 30_000),
            (5, "new_balance", 30_000),
            (5, "closing_day", 21_184),
            (5, "cut_day", 21_185),
            (5, "due_day", 21_207),
            (5, "purchase_count", 1),
            (5, "status", 1),
        ],
    );
}

/// The table before and after one TICK of a pipeline run.
struct Step {
    timestamp_ns: u64,
    before: Vec<u8>,
    after: Vec<u8>,
}

/// Runs records through the engine, the intake chain and `Settlement`, in memory. Returns every step and egress.
fn run_stream(r: &Run, records: Vec<WireRecord>, epochs: Vec<u64>) -> (Vec<Step>, Vec<WireRecord>) {
    let (steps, egress, dlq) = run_records(r, records, epochs);
    assert!(dlq.is_empty(), "every record is accepted");
    (steps, egress)
}

/// [`run_stream`] for any records: also returns the dead letters.
fn run_records(r: &Run, records: Vec<WireRecord>, epochs: Vec<u64>) -> (Vec<Step>, Vec<WireRecord>, Vec<WireRecord>) {
    let (world, steps) = (SimWorld::new(), Arc::new(Mutex::new(Vec::new())));
    world.begin_run(epochs, r.table.slot_count());
    let (log, mut settlement) = (steps.clone(), Settlement::new(r.constants));
    Pipeline::builder()
        .source(SimSource::new(&world, records.into()))
        .sink(SimSink::new(&world, SinkKind::Egress))
        .dlq(SimSink::new(&world, SinkKind::Dlq))
        .savepoint("settle")
        .storage(SimStorage::new(&world))
        .operators(nc_gym_card::ops::chain(&r.constants))
        .profile(wire::PROFILE_ID)
        .layout(wire::LAYOUT_ID)
        .slot_count(r.table.slot_count())
        .tick_handler(move |id: u64, timestamp_ns: u64, table: &StateTable| {
            let before = table.as_bytes().to_vec();
            settlement.on_tick(id, timestamp_ns, table);
            log.lock().unwrap().push(Step { timestamp_ns, before, after: table.as_bytes().to_vec() });
        })
        .build()
        .expect("the pipeline builds")
        .run()
        .expect("the pipeline runs");
    let steps = std::mem::take(&mut *steps.lock().unwrap());
    let world = world.lock();
    (steps, world.egress.clone(), world.dlq.clone())
}

/// The stream of §10, up to the TICK at 00:00 on 2 January and its CHECKPOINT.
fn example_stream() -> Vec<WireRecord> {
    let leg = |sequence_id, minute: u64, approval_slot, amount| Leg {
        sequence_id,
        timestamp_ns: at(JAN_1, 0) + minute * 60 * SECOND_NS,
        amount,
        account_slot: 1,
        approval_slot,
        merchant: 77,
        mcc: 5_411,
        issuer: 1,
    };
    let mut v = vec![
        wire::record::account_open(1, at(JAN_1 - 1, 23), 1, 50_000, 1),
        wire::record::tick(1, at(JAN_1, 0)),
        wire::record::checkpoint(1, at(JAN_1, 0)),
    ];
    for hour in 1..=24 {
        if hour == 10 {
            let (first, second) = (leg(2, 570, 7, 30_000), leg(3, 580, 8, 25_000));
            v.extend([first.auth_decide(), first.auth_record(), second.auth_decide(), second.auth_record()]);
        }
        if hour == 16 {
            v.push(leg(4, 915, 7, 30_000).clearing());
        }
        v.push(wire::record::tick(hour + 1, at(JAN_1, hour)));
    }
    v.extend([wire::record::checkpoint(2, at(JAN_1, 24)), wire::record::end_of_stream(at(JAN_1, 24))]);
    v
}

// @spec NC-GYM-CARD-RULES-SETTLE-011, NC-GYM-CARD-RULES-SETTLE-051, NC-GYM-CARD-RULES-SETTLE-052, NC-GYM-CARD-RULES-SETTLE-053, NC-GYM-CARD-RULES-SETTLE-054, NC-GYM-CARD-RULES-SETTLE-055, NC-GYM-CARD-RULES-STMT-033, NC-GYM-CARD-RULES-STMT-034
#[test]
fn the_worked_example_as_a_stream_through_the_engine_holds_the_values_of_the_rules_at_each_step() {
    let (r, stream) = (Run::example(), example_stream());
    let (steps, egress) = run_stream(&r, stream.clone(), vec![1, 2]);
    assert_eq!(steps.len(), 25);
    let step = |hour: u64| steps.iter().find(|s| s.timestamp_ns == at(JAN_1, hour)).expect("a TICK at every hour");
    let holds = |table: &[u8], want: &[Change]| {
        for &(slot, name, value) in want {
            let got = read(&table[slot as usize * 64..][..64], r.field(slot, name));
            assert_eq!(got, value, "slot {slot} {name}");
        }
    };
    holds(
        &step(10).before,
        &[(1, "decision_log", 0x21), (1, "window_base", 0), (1, "window_next", 2), (1, "holds_window", 30_000), (1, "open_to_buy", 50_000)],
    );
    holds(&step(10).before, &[(3, "confirmed_holds", 0), (7, "state", 0), (7, "response", 0), (8, "state", 0)]);
    holds(&step(10).after, &[(7, "state", 1), (7, "response", 1), (7, "hold", 30_000), (7, "posted", 0), (7, "settled_s", 122_400)]);
    holds(&step(10).after, &[(8, "state", 3), (8, "response", 2), (8, "hold", 0), (8, "posted", 0), (8, "settled_s", 122_400)]);
    holds(&step(10).after, &[(3, "confirmed_holds", 30_000), (3, "posted_balance", 0), (1, "decision_log", 0), (1, "window_base", 2)]);
    holds(&step(10).after, &[(1, "window_next", 2), (1, "holds_window", 0), (1, "open_to_buy", 20_000)]);
    // The clearing has arrived and shows on its own slot alone.
    holds(&step(16).before, &[(7, "legs", 3), (7, "posted", 0), (3, "posted_balance", 0), (3, "confirmed_holds", 30_000), (1, "open_to_buy", 20_000)]);
    holds(&step(16).after, &[(7, "state", 2), (7, "response", 1), (7, "flags", 0), (7, "hold", 0), (7, "posted", 30_000), (7, "settled_s", 144_000)]);
    holds(&step(16).after, &[(3, "posted_balance", 30_000), (3, "confirmed_holds", 0), (3, "cycle_purchases", 30_000), (3, "cycle_purchase_count", 1)]);
    holds(&step(16).after, &[(1, "open_to_buy", 20_000)]);
    holds(&step(24).after, &[(5, "previous_balance", 0), (5, "purchases", 30_000), (5, "new_balance", 30_000), (5, "purchase_count", 1)]);
    holds(&step(24).after, &[(5, "closing_day", 21_184), (5, "cut_day", 21_185), (5, "due_day", 21_207), (5, "cycle_index", 0), (5, "status", 1)]);
    holds(&step(24).after, &[(3, "posted_balance", 30_000), (3, "cycle_purchases", 0), (3, "cycle_purchase_count", 0), (3, "cycles_closed", 1)]);
    holds(&step(24).after, &[(0, "days_closed", 1), (0, "windows_settled", 25), (0, "ticks_ignored", 0), (0, "recon_breaks", 0)]);

    let approved = stream.iter().find(|x| x.category_code == 2).expect("the first AUTH_DECIDE");
    assert_eq!(egress.len(), 1, "one approved leg");
    assert_eq!((egress[0].sequence_id, egress[0].domain_id, egress[0].primary_value), (2, 1, 30_000));
    assert_eq!(egress[0].payload, approved.payload);
}
