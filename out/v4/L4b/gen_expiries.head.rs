// lane: proof-compare
//! The worked examples L1 to L32 and X1 of `approval-life-examples.md` (`proof-design.md` §9.5): what each stream has, and
//! every slot value the page states of it, under the TICK behind which it stands there.
//!
//! The file imports nothing and names nothing outside itself, so no value in it can come from a program that is held to
//! it. Days are epoch days, times UTC, amounts cents.

/// An epoch day, an hour and a minute.
pub type At = (u32, u32, u32);

/// What a row of the first table brings into the stream.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum What {
    /// Both legs, with one time.
    Request,
    /// `AUTH_DECIDE` alone.
    Decide,
    /// `AUTH_RECORD` alone.
    Record,
    /// `CLEARING`.
    Clearing,
    /// A `CLEARING` with this `category_code` in place of its own.
    ClearingOfKind(u16),
    /// A `CLEARING` with this payload byte set to 1.
    ClearingWithByte(usize),
}

/// The TICKs of a stream. The usual ones stand at each full hour from `START_NS` to `END_NS`.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Ticks {
    /// The usual ones.
    Hourly,
    /// The usual ones but for those after the first instant and before the second.
    Without(At, At),
    /// The usual ones, that of this instant stamped so many nanoseconds later.
    Late(At, u64),
    /// These alone.
    Only(&'static [At]),
}

/// The table after a TICK: the instant; the approval's slot; its `state`, `response`, `hold`, `posted`, `flags`,
/// `settled_s`; `posted_balance`, `confirmed_holds`, `cycle_purchases`, `cycle_purchase_count` of LEDGER slot 3;
/// `open_to_buy` of AUTH slot 1.
pub type Row = (At, u32, [i64; 6], [i64; 4], i64);

/// The fields of a [`Row`], in its order.
pub const FIELDS: ([&str; 6], [&str; 4], &str) = (
    ["state", "response", "hold", "posted", "flags", "settled_s"],
    ["posted_balance", "confirmed_holds", "cycle_purchases", "cycle_purchase_count"],
    "open_to_buy",
);

/// The fields of a statement, in the order of the page.
pub const STATEMENT: [&str; 11] =
    ["previous_balance", "purchases", "purchase_count", "payments", "new_balance", "minimum_due", "late_fee", "closing_day", CUT_DAY, "due_day", "flags"];

/// The field that says from which day on a statement stands.
pub const CUT_DAY: &str = "cut_day";

/// A worked example. Account 0 alone is opened, at 23:00 on the day before the range.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Expiry {
    /// The name on the page.
    pub id: &'static str,
    /// `R`.
    pub rules_version: u32,
    /// `HOLD_DAYS`, 0 where the version has none.
    pub hold_days: u32,
    /// `START_DAY`.
    pub start_day: u32,
    /// `DAYS`.
    pub days: u32,
    /// `C`, the statement slots of an account.
    pub cycles: u32,
    /// The cycle day of account 0.
    pub cycle_day: u8,
    /// The TICKs. A CHECKPOINT stands after each one of 00:00.
    pub ticks: Ticks,
    /// A TICK of another hour with a CHECKPOINT after it.
    pub barrier_at: Option<At>,
    /// The records: time, kind, the approval's slot, amount.
    pub records: &'static [(At, What, u32, i64)],
    /// The second table.
    pub rows: &'static [Row],
    /// The statements: the slot and the fields of [`STATEMENT`].
    pub statements: &'static [(u32, [i64; 11])],
    /// What the sentences state beyond the tables: first and last day of the barriers, slot, field, value.
    pub sentences: &'static [(u32, u32, u32, &'static str, i64)],
    /// `WORLD.recon_breaks` at the end of the run.
    pub recon_breaks: i64,
}

/// The run of every example, unless its line "Run" says otherwise.
const USUAL: Expiry = Expiry {
    id: "",
    rules_version: 4,
    hold_days: 7,
    start_day: 21_184,
    days: 31,
    cycles: 1,
    cycle_day: 28,
    ticks: Ticks::Hourly,
    barrier_at: None,
    records: &[],
    rows: &[],
    statements: &[],
    sentences: &[],
    recon_breaks: 0,
};

/// The credit limit of account 0.
pub const LIMIT: i64 = 50_000;
/// `LATE_FEE_FIRST` and `LATE_FEE_REPEAT`.
pub const LATE_FEES: [u32; 2] = [3_000, 4_100];

/// The days before the first of a month: of 2028, but for the two with a year.
const JAN: u32 = 21_183;
const FEB: u32 = 21_214;
const MAR: u32 = 21_243;
const DEC: u32 = 21_518;
const JAN_2029: u32 = 21_549;
const JAN_2038: u32 = 24_836;

const PENDING: i64 = 0;
const OPEN: i64 = 1;
const CLEARED: i64 = 2;
const DECLINED: i64 = 3;
const EXPIRED: i64 = 4;

const REQUEST: What = What::Request;
const DECIDE: What = What::Decide;
const RECORD: What = What::Record;
const CLEARING: What = What::Clearing;
const CLEARING_OF_KIND_6: What = What::ClearingOfKind(6);
const CLEARING_WITH_BYTE_16: What = What::ClearingWithByte(16);

