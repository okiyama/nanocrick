// lane: proof-compare
//! The worked examples of `mid-year-rule-examples.md` that are streams of their own (`proof-design.md` §9.6): what each
//! stream has, and every slot value the page states of it, at the instant the page names.
//!
//! The file imports nothing and names nothing outside itself, so no value in it can come from a program that is held to
//! it. Days are epoch days, times UTC, amounts cents.

/// An epoch day, an hour, a minute and a second.
pub type At = (u32, u32, u32, u32);

/// What a row of the first table brings into the stream. An account, a number and an amount stand in this order.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum What {
    /// Both legs of a request, to the account's own issuer.
    Request(u32, u32, i64),
    /// Both legs of a request of account 0 to this issuer.
    RequestTo(u16, u32, i64),
    /// The requests from the first number to the second.
    Requests(u32, [u32; 2], i64),
    /// `AUTH_DECIDE` alone.
    Leg(u32, u32, i64),
    /// `CLEARING`.
    Clearing(u32, u32, i64),
    /// `PAYMENT`.
    Payment(u32, u32, i64),
    /// `LIMIT_SET` for the account.
    Limit(u32, i64),
    /// `LIMIT_SET` 2 for account 0 with this byte of the record set to 1.
    LimitWithByte(usize),
    /// `LIMIT_SET` 2 with this `domain_id`.
    LimitOfSlot(u32),
    /// `ACCOUNT_OPEN` for the account with a credit limit and a cycle day.
    Open(u32, i64, u8),
    /// A CHECKPOINT without a TICK.
    Barrier,
}

/// The TICKs of a stream.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Ticks {
    /// At each full hour from `START_NS` to `END_NS`.
    Hourly,
    /// The hourly ones but for those after the first instant and before the second.
    Without(At, At),
    /// At each 00:00 and 12:00.
    Halves,
}

/// A table of slot values: its fields, and for each row the instant, the slot and the value of each field.
pub type Table = (&'static [&'static str], &'static [(At, u32, &'static [i64])]);

/// A cell of the column "Responses": the instant, the AUTH slot, and the responses of the account's requests from 0 on,
/// each with the number of its repetitions. Every further request has 0.
pub type Responses = (At, u32, &'static [(i64, usize)]);

/// A worked example. Account 0 is opened at 23:00 on the day before the range.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct LimitExample {
    /// The name on the page.
    pub id: &'static str,
    /// `R`.
    pub rules_version: u32,
    /// `HOLD_DAYS`.
    pub hold_days: u32,
    /// `DAYS`.
    pub days: u32,
    /// `N`.
    pub approvals: u32,
    /// The TICKs. A CHECKPOINT stands after each one of 00:00.
    pub ticks: Ticks,
    /// The records, each with the time of its place in the stream.
    pub records: &'static [(At, What)],
    /// The place of the one request whose timestamp is another than that, and the timestamp.
    pub stamped: Option<(At, At)>,
    /// The tables of slot values.
    pub tables: &'static [Table],
    /// The column "Responses".
    pub responses: &'static [Responses],
    /// The values of a row that stand in no image: a later record, or the step that ends the window, changes them before
    /// the next barrier, and no later row says what the barrier shows.
    pub changed: &'static [(At, u32, &'static [&'static str])],
    /// What the sentences state beyond the tables, from this instant on: slot, field, value.
    pub sentences: &'static [(At, u32, &'static str, i64)],
    /// The SHA-256 of a table with `RUN_TAG` 77, by epoch.
    pub digests: &'static [(u64, &'static str)],
    /// Egress records at the end.
    pub egress: u64,
    /// Dead letters at the end.
    pub dead_letters: u64,
}

/// The run of every example, unless its line "Run" says otherwise.
const USUAL: LimitExample = LimitExample {
    id: "",
    rules_version: 5,
    hold_days: 7,
    days: 60,
    approvals: 32,
    ticks: Ticks::Hourly,
    records: &[],
    stamped: None,
    tables: &[],
    responses: &[],
    changed: &[],
    sentences: &[],
    digests: &[],
    egress: 0,
    dead_letters: 0,
};

/// `START_DAY`, 1 January 2028.
pub const START_DAY: u32 = 21_184;
/// The credit limit and the cycle day of account 0.
pub const ACCOUNT_0: (i64, u8) = (1_000_000, 10);
/// `LATE_FEE_FIRST` and `LATE_FEE_REPEAT`.
pub const LATE_FEES: [u32; 2] = [3_000, 4_100];
/// The run tag under which the page gives its digests.
pub const RUN_TAG: u64 = 77;

/// The days before the first of a month of 2028, and before December 2027.
const DEC: u32 = 21_152;
const JAN: u32 = 21_183;
const FEB: u32 = 21_214;
const MAR: u32 = 21_243;

use What::{Barrier, Clearing, Leg, Limit, LimitOfSlot, LimitWithByte, Open, Payment, Request, RequestTo, Requests};

