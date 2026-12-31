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

/// The 33 streams, in the order of the page.
pub const EXAMPLES: [Expiry; 33] = [
    // No clearing.
    Expiry {
        id: "L1",
        records: &[((JAN + 1, 9, 30), REQUEST, 7, 30_000)],
        rows: &[
            ((JAN + 1, 10, 0), 7, [OPEN, 1, 30_000, 0, 0, 122_400], [0, 30_000, 0, 0], 20_000),
            ((JAN + 8, 0, 0), 7, [OPEN, 1, 30_000, 0, 0, 122_400], [0, 30_000, 0, 0], 20_000),
            ((JAN + 9, 0, 0), 7, [EXPIRED, 1, 0, 0, 0, 777_600], [0, 0, 0, 0], 50_000),
        ],
        ..USUAL
    },
    // Confirmed at midnight.
    Expiry {
        id: "L2",
        records: &[((JAN + 1, 23, 30), REQUEST, 7, 30_000)],
        rows: &[
            ((JAN + 2, 0, 0), 7, [OPEN, 1, 30_000, 0, 0, 172_800], [0, 30_000, 0, 0], 20_000),
            ((JAN + 8, 0, 0), 7, [OPEN, 1, 30_000, 0, 0, 172_800], [0, 30_000, 0, 0], 20_000),
            ((JAN + 8, 23, 0), 7, [OPEN, 1, 30_000, 0, 0, 172_800], [0, 30_000, 0, 0], 20_000),
            ((JAN + 9, 0, 0), 7, [EXPIRED, 1, 0, 0, 0, 777_600], [0, 0, 0, 0], 50_000),
        ],
        ..USUAL
    },
    // Confirmed one hour after midnight.
    Expiry {
        id: "L3",
        records: &[((JAN + 2, 0, 30), REQUEST, 7, 30_000)],
        rows: &[
            ((JAN + 2, 1, 0), 7, [OPEN, 1, 30_000, 0, 0, 176_400], [0, 30_000, 0, 0], 20_000),
            ((JAN + 9, 0, 0), 7, [OPEN, 1, 30_000, 0, 0, 176_400], [0, 30_000, 0, 0], 20_000),
            ((JAN + 10, 0, 0), 7, [EXPIRED, 1, 0, 0, 0, 864_000], [0, 0, 0, 0], 50_000),
        ],
        ..USUAL
    },
    // Cleared in the last window before the expiry.
    Expiry {
        id: "L4",
        records: &[((JAN + 1, 9, 30), REQUEST, 7, 30_000), ((JAN + 8, 23, 30), CLEARING, 7, 30_000)],
        rows: &[
            ((JAN + 8, 23, 0), 7, [OPEN, 1, 30_000, 0, 0, 122_400], [0, 30_000, 0, 0], 20_000),
            ((JAN + 9, 0, 0), 7, [CLEARED, 1, 0, 30_000, 0, 777_600], [30_000, 0, 30_000, 1], 20_000),
        ],
        ..USUAL
    },
    // Cleared in the first window after the expiry.
    Expiry {
        id: "L5",
        records: &[((JAN + 1, 9, 30), REQUEST, 7, 30_000), ((JAN + 9, 0, 30), CLEARING, 7, 30_000)],
        rows: &[
            ((JAN + 9, 0, 0), 7, [EXPIRED, 1, 0, 0, 0, 777_600], [0, 0, 0, 0], 50_000),
            ((JAN + 9, 1, 0), 7, [EXPIRED, 1, 0, 30_000, 4, 781_200], [30_000, 0, 30_000, 1], 20_000),
        ],
        ..USUAL
    },
    // The same clearing on both sides of the expiry.
    Expiry {
        id: "L6",
        records: &[((JAN + 1, 9, 30), REQUEST, 7, 30_000), ((JAN + 8, 23, 30), CLEARING, 7, 30_000), ((JAN + 9, 0, 30), CLEARING, 7, 30_000)],
        rows: &[
            ((JAN + 9, 0, 0), 7, [CLEARED, 1, 0, 30_000, 0, 777_600], [30_000, 0, 30_000, 1], 20_000),
            ((JAN + 9, 1, 0), 7, [CLEARED, 1, 0, 30_000, 0, 777_600], [30_000, 0, 30_000, 1], 20_000),
        ],
        ..USUAL
    },
    // A late clearing above the approved amount.
    Expiry {
        id: "L7",
        records: &[((JAN + 1, 9, 30), REQUEST, 7, 30_000), ((JAN + 9, 0, 30), CLEARING, 7, 35_000)],
        rows: &[
            ((JAN + 9, 1, 0), 7, [EXPIRED, 1, 0, 35_000, 6, 781_200], [35_000, 0, 35_000, 1], 15_000),
        ],
        ..USUAL
    },
    // A late clearing below the approved amount.
    Expiry {
        id: "L8",
        records: &[((JAN + 1, 9, 30), REQUEST, 7, 30_000), ((JAN + 20, 12, 30), CLEARING, 7, 12_000)],
        rows: &[
            ((JAN + 20, 13, 0), 7, [EXPIRED, 1, 0, 12_000, 4, 1_774_800], [12_000, 0, 12_000, 1], 38_000),
        ],
        ..USUAL
    },
    // No TICK across the expiry, with a clearing.
    Expiry {
        id: "L9",
        ticks: Ticks::Without((JAN + 7, 12, 0), (JAN + 10, 5, 0)),
        records: &[((JAN + 1, 9, 30), REQUEST, 7, 30_000), ((JAN + 9, 12, 0), CLEARING, 7, 30_000)],
        rows: &[
            ((JAN + 7, 12, 0), 7, [OPEN, 1, 30_000, 0, 0, 122_400], [0, 30_000, 0, 0], 20_000),
            ((JAN + 10, 5, 0), 7, [CLEARED, 1, 0, 30_000, 0, 882_000], [30_000, 0, 30_000, 1], 20_000),
        ],
        ..USUAL
    },
    // No TICK across the expiry, without a clearing.
    Expiry {
        id: "L10",
        ticks: Ticks::Without((JAN + 7, 12, 0), (JAN + 10, 5, 0)),
        records: &[((JAN + 1, 9, 30), REQUEST, 7, 30_000)],
        rows: &[
            ((JAN + 7, 12, 0), 7, [OPEN, 1, 30_000, 0, 0, 122_400], [0, 30_000, 0, 0], 20_000),
            ((JAN + 10, 5, 0), 7, [EXPIRED, 1, 0, 0, 0, 882_000], [0, 0, 0, 0], 50_000),
        ],
        ..USUAL
    },
    // A request that needs the held credit.
    Expiry {
        id: "L11",
        records: &[((JAN + 1, 9, 30), REQUEST, 7, 30_000), ((JAN + 8, 23, 30), REQUEST, 8, 40_000), ((JAN + 9, 0, 30), REQUEST, 9, 40_000)],
        rows: &[
            ((JAN + 9, 0, 0), 7, [EXPIRED, 1, 0, 0, 0, 777_600], [0, 0, 0, 0], 50_000),
            ((JAN + 9, 0, 0), 8, [DECLINED, 2, 0, 0, 0, 777_600], [0, 0, 0, 0], 50_000),
            ((JAN + 9, 0, 0), 9, [PENDING, 0, 0, 0, 0, 0], [0, 0, 0, 0], 50_000),
            ((JAN + 9, 1, 0), 7, [EXPIRED, 1, 0, 0, 0, 777_600], [0, 40_000, 0, 0], 10_000),
            ((JAN + 9, 1, 0), 8, [DECLINED, 2, 0, 0, 0, 777_600], [0, 40_000, 0, 0], 10_000),
            ((JAN + 9, 1, 0), 9, [OPEN, 1, 40_000, 0, 0, 781_200], [0, 40_000, 0, 0], 10_000),
        ],
        ..USUAL
    },
    // A late clearing after the released credit was spent.
    Expiry {
        id: "L12",
        records: &[((JAN + 1, 9, 30), REQUEST, 7, 30_000), ((JAN + 9, 0, 30), REQUEST, 8, 40_000), ((JAN + 9, 12, 30), CLEARING, 8, 40_000), ((JAN + 10, 8, 30), CLEARING, 7, 30_000)],
        rows: &[
            ((JAN + 9, 13, 0), 7, [EXPIRED, 1, 0, 0, 0, 777_600], [40_000, 0, 40_000, 1], 10_000),
            ((JAN + 9, 13, 0), 8, [CLEARED, 1, 0, 40_000, 0, 824_400], [40_000, 0, 40_000, 1], 10_000),
            ((JAN + 10, 9, 0), 7, [EXPIRED, 1, 0, 30_000, 4, 896_400], [70_000, 0, 70_000, 2], -20_000),
            ((JAN + 10, 9, 0), 8, [CLEARED, 1, 0, 40_000, 0, 824_400], [70_000, 0, 70_000, 2], -20_000),
        ],
        ..USUAL
    },
    // The record leg a window late.
    Expiry {
        id: "L13",
        records: &[((JAN + 1, 22, 30), DECIDE, 7, 30_000), ((JAN + 2, 0, 10), RECORD, 7, 30_000)],
        rows: &[
            ((JAN + 1, 23, 0), 7, [PENDING, 1, 0, 0, 0, 0], [0, 0, 0, 0], 50_000),
            ((JAN + 2, 1, 0), 7, [OPEN, 1, 30_000, 0, 0, 176_400], [0, 30_000, 0, 0], 20_000),
            ((JAN + 9, 0, 0), 7, [OPEN, 1, 30_000, 0, 0, 176_400], [0, 30_000, 0, 0], 20_000),
            ((JAN + 10, 0, 0), 7, [EXPIRED, 1, 0, 0, 0, 864_000], [0, 0, 0, 0], 50_000),
        ],
        recon_breaks: 1,
        ..USUAL
    },
    // A declined request does not expire.
    Expiry {
        id: "L14",
        records: &[((JAN + 1, 9, 30), REQUEST, 7, 60_000)],
        rows: &[
            ((JAN + 1, 10, 0), 7, [DECLINED, 2, 0, 0, 0, 122_400], [0, 0, 0, 0], 50_000),
            ((JAN + 9, 0, 0), 7, [DECLINED, 2, 0, 0, 0, 122_400], [0, 0, 0, 0], 50_000),
            ((JAN + 20, 0, 0), 7, [DECLINED, 2, 0, 0, 0, 122_400], [0, 0, 0, 0], 50_000),
        ],
        ..USUAL
    },
    // A decision whose record leg never comes.
    Expiry {
        id: "L15",
        records: &[((JAN + 1, 9, 30), DECIDE, 7, 30_000)],
        rows: &[
            ((JAN + 1, 10, 0), 7, [PENDING, 1, 0, 0, 0, 0], [0, 0, 0, 0], 50_000),
            ((JAN + 9, 0, 0), 7, [PENDING, 1, 0, 0, 0, 0], [0, 0, 0, 0], 50_000),
            ((JAN + 20, 0, 0), 7, [PENDING, 1, 0, 0, 0, 0], [0, 0, 0, 0], 50_000),
        ],
        recon_breaks: 1,
        ..USUAL
    },
    // Expiry in the step that closes the cycle.
    Expiry {
        id: "L16",
        cycle_day: 8,
        records: &[((JAN + 1, 9, 30), REQUEST, 7, 30_000)],
        rows: &[
            ((JAN + 9, 0, 0), 7, [EXPIRED, 1, 0, 0, 0, 777_600], [0, 0, 0, 0], 50_000),
        ],
        statements: &[(5, [0, 0, 0, 0, 0, 0, 0, 21_191, 21_192, 21_217, 0])],
        ..USUAL
    },
    // A late clearing on the statement.
    Expiry {
        id: "L17",
        records: &[((JAN + 1, 9, 30), REQUEST, 7, 30_000), ((JAN + 9, 0, 30), CLEARING, 7, 30_000)],
        rows: &[
            ((JAN + 29, 0, 0), 7, [EXPIRED, 1, 0, 30_000, 4, 781_200], [30_000, 0, 0, 0], 20_000),
        ],
        statements: &[(5, [0, 30_000, 1, 0, 30_000, 2_500, 0, 21_211, 21_212, 21_237, 0])],
        ..USUAL
    },
    // A term that spans 29 February.
    Expiry {
        id: "L18",
        start_day: 21_215,
        days: 60,
        cycles: 2,
        records: &[((FEB + 22, 9, 30), REQUEST, 9, 30_000)],
        rows: &[
            ((FEB + 22, 10, 0), 9, [OPEN, 1, 30_000, 0, 0, 1_936_800], [0, 30_000, 0, 0], 20_000),
            ((FEB + 29, 0, 0), 9, [OPEN, 1, 30_000, 0, 0, 1_936_800], [0, 30_000, 0, 0], 20_000),
            ((MAR + 1, 0, 0), 9, [EXPIRED, 1, 0, 0, 0, 2_592_000], [0, 0, 0, 0], 50_000),
        ],
        ..USUAL
    },
    // A term that spans the end of the year.
    Expiry {
        id: "L19",
        start_day: 21_519,
        days: 62,
        cycles: 2,
        records: &[((DEC + 24, 23, 30), REQUEST, 9, 30_000)],
        rows: &[
            ((DEC + 25, 0, 0), 9, [OPEN, 1, 30_000, 0, 0, 2_160_000], [0, 30_000, 0, 0], 20_000),
            ((DEC + 31, 0, 0), 9, [OPEN, 1, 30_000, 0, 0, 2_160_000], [0, 30_000, 0, 0], 20_000),
            ((JAN_2029 + 1, 0, 0), 9, [EXPIRED, 1, 0, 0, 0, 2_764_800], [0, 0, 0, 0], 50_000),
        ],
        ..USUAL
    },
    // The shortest term.
    Expiry {
        id: "L20",
        hold_days: 1,
        records: &[((JAN + 1, 9, 30), REQUEST, 7, 30_000)],
        rows: &[
            ((JAN + 2, 0, 0), 7, [OPEN, 1, 30_000, 0, 0, 122_400], [0, 30_000, 0, 0], 20_000),
            ((JAN + 3, 0, 0), 7, [EXPIRED, 1, 0, 0, 0, 259_200], [0, 0, 0, 0], 50_000),
        ],
        ..USUAL
    },
    // The same stream under version 3.
    Expiry {
        id: "L21",
        rules_version: 3, hold_days: 0,
        records: &[((JAN + 1, 9, 30), REQUEST, 7, 30_000)],
        rows: &[
            ((JAN + 9, 0, 0), 7, [OPEN, 1, 30_000, 0, 0, 122_400], [0, 30_000, 0, 0], 20_000),
            ((JAN + 31, 0, 0), 7, [OPEN, 1, 30_000, 0, 0, 122_400], [0, 30_000, 0, 0], 20_000),
        ],
        // "The hold is kept to the end of the run."
        sentences: &[(JAN + 2, FEB + 1, 7, "state", OPEN), (JAN + 2, FEB + 1, 7, "hold", 30_000)],
        ..USUAL
    },
    // The confirming step is not on a full second.
    Expiry {
        id: "L22",
        ticks: Ticks::Late((JAN + 2, 0, 0), 900_000_000),
        records: &[((JAN + 1, 23, 30), REQUEST, 7, 30_000)],
        rows: &[
            ((JAN + 2, 0, 0), 7, [OPEN, 1, 30_000, 0, 0, 172_800], [0, 30_000, 0, 0], 20_000),
            ((JAN + 9, 0, 0), 7, [EXPIRED, 1, 0, 0, 0, 777_600], [0, 0, 0, 0], 50_000),
        ],
        ..USUAL
    },
    // No TICK for days after the request.
    Expiry {
        id: "L23",
        ticks: Ticks::Without((JAN + 1, 9, 0), (JAN + 5, 5, 0)),
        records: &[((JAN + 1, 9, 30), REQUEST, 7, 30_000)],
        rows: &[
            ((JAN + 5, 5, 0), 7, [OPEN, 1, 30_000, 0, 0, 450_000], [0, 30_000, 0, 0], 20_000),
            ((JAN + 9, 0, 0), 7, [OPEN, 1, 30_000, 0, 0, 450_000], [0, 30_000, 0, 0], 20_000),
            ((JAN + 12, 0, 0), 7, [OPEN, 1, 30_000, 0, 0, 450_000], [0, 30_000, 0, 0], 20_000),
            ((JAN + 13, 0, 0), 7, [EXPIRED, 1, 0, 0, 0, 1_123_200], [0, 0, 0, 0], 50_000),
        ],
        ..USUAL
    },
    // Expiry at the last TICK of the range.
    Expiry {
        id: "L24",
        records: &[((JAN + 24, 9, 30), REQUEST, 7, 30_000)],
        rows: &[
            ((JAN + 31, 0, 0), 7, [OPEN, 1, 30_000, 0, 0, 2_109_600], [0, 30_000, 0, 0], 20_000),
            ((FEB + 1, 0, 0), 7, [EXPIRED, 1, 0, 0, 0, 2_764_800], [0, 0, 0, 0], 50_000),
        ],
        ..USUAL
    },
    // The expiry on the day the clearing arrives.
    Expiry {
        id: "L25",
        records: &[((JAN + 1, 9, 30), REQUEST, 7, 10_000), ((JAN + 1, 9, 40), REQUEST, 8, 20_000), ((JAN + 8, 10, 30), CLEARING, 7, 10_000), ((JAN + 9, 0, 0), CLEARING, 8, 20_000)],
        rows: &[
            ((JAN + 8, 10, 0), 7, [OPEN, 1, 10_000, 0, 0, 122_400], [0, 30_000, 0, 0], 20_000),
            ((JAN + 8, 10, 0), 8, [OPEN, 1, 20_000, 0, 0, 122_400], [0, 30_000, 0, 0], 20_000),
            ((JAN + 8, 11, 0), 7, [CLEARED, 1, 0, 10_000, 0, 730_800], [10_000, 20_000, 10_000, 1], 20_000),
            ((JAN + 8, 11, 0), 8, [OPEN, 1, 20_000, 0, 0, 122_400], [10_000, 20_000, 10_000, 1], 20_000),
            ((JAN + 9, 0, 0), 8, [EXPIRED, 1, 0, 0, 0, 777_600], [10_000, 0, 10_000, 1], 40_000),
            ((JAN + 9, 1, 0), 8, [EXPIRED, 1, 0, 20_000, 4, 781_200], [30_000, 0, 30_000, 2], 20_000),
        ],
        ..USUAL
    },
    // A restart between the approval and the expiry.
    Expiry {
        id: "L26",
        records: &[((JAN + 1, 9, 30), REQUEST, 7, 10_000), ((JAN + 5, 9, 30), REQUEST, 8, 20_000)],
        rows: &[
            ((JAN + 5, 0, 0), 7, [OPEN, 1, 10_000, 0, 0, 122_400], [0, 10_000, 0, 0], 40_000),
            ((JAN + 5, 10, 0), 7, [OPEN, 1, 10_000, 0, 0, 122_400], [0, 30_000, 0, 0], 20_000),
            ((JAN + 5, 10, 0), 8, [OPEN, 1, 20_000, 0, 0, 468_000], [0, 30_000, 0, 0], 20_000),
            ((JAN + 9, 0, 0), 7, [EXPIRED, 1, 0, 0, 0, 777_600], [0, 20_000, 0, 0], 30_000),
            ((JAN + 9, 0, 0), 8, [OPEN, 1, 20_000, 0, 0, 468_000], [0, 20_000, 0, 0], 30_000),
            ((JAN + 13, 0, 0), 7, [EXPIRED, 1, 0, 0, 0, 777_600], [0, 0, 0, 0], 50_000),
            ((JAN + 13, 0, 0), 8, [EXPIRED, 1, 0, 0, 0, 1_123_200], [0, 0, 0, 0], 50_000),
        ],
        ..USUAL
    },
    // A late clearing above the credit limit.
    Expiry {
        id: "L27",
        records: &[((JAN + 1, 9, 30), REQUEST, 7, 30_000), ((JAN + 9, 0, 30), CLEARING, 7, 60_000), ((JAN + 9, 2, 30), REQUEST, 8, 100)],
        rows: &[
            ((JAN + 9, 1, 0), 7, [EXPIRED, 1, 0, 60_000, 6, 781_200], [60_000, 0, 60_000, 1], -10_000),
            ((JAN + 9, 3, 0), 7, [EXPIRED, 1, 0, 60_000, 6, 781_200], [60_000, 0, 60_000, 1], -10_000),
            ((JAN + 9, 3, 0), 8, [DECLINED, 2, 0, 0, 0, 788_400], [60_000, 0, 60_000, 1], -10_000),
        ],
        ..USUAL
    },
    // An expiry and a late fee in one step.
    Expiry {
        id: "L28",
        days: 60,
        cycles: 2,
        cycle_day: 5,
        records: &[((JAN + 1, 9, 30), REQUEST, 9, 20_000), ((JAN + 2, 12, 30), CLEARING, 9, 20_000), ((JAN + 21, 9, 30), REQUEST, 10, 10_000), ((FEB + 2, 12, 30), CLEARING, 10, 10_000)],
        rows: &[
            ((JAN + 6, 0, 0), 9, [CLEARED, 1, 0, 20_000, 0, 219_600], [20_000, 0, 0, 0], 30_000),
            ((JAN + 28, 0, 0), 10, [OPEN, 1, 10_000, 0, 0, 1_850_400], [20_000, 10_000, 0, 0], 20_000),
            ((JAN + 29, 0, 0), 10, [EXPIRED, 1, 0, 0, 0, 2_505_600], [22_500, 0, 0, 0], 27_500),
            ((FEB + 2, 13, 0), 10, [EXPIRED, 1, 0, 10_000, 4, 2_898_000], [32_500, 0, 10_000, 1], 17_500),
            ((FEB + 29, 0, 0), 10, [EXPIRED, 1, 0, 10_000, 4, 2_898_000], [35_325, 0, 0, 0], 14_675),
        ],
        statements: &[(5, [0, 20_000, 1, 0, 20_000, 2_500, 0, 21_188, 21_189, 21_211, 0]), (6, [20_000, 10_000, 1, 0, 32_500, 2_825, 2_500, 21_219, 21_220, 21_242, 1])],
        // The fee of 28 January, "3,000 capped at 2,500", and that of 28 February, "4,100, is capped at" 2,825; each minimum was missed.
        sentences: &[
            (JAN + 29, JAN + 29, 3, "past_due", 1),
            (JAN + 29, JAN + 29, 3, "cycle_late_fee", 2_500),
            (FEB + 29, FEB + 29, 3, "past_due", 1),
            (FEB + 29, FEB + 29, 3, "cycle_late_fee", 2_825),
        ],
        ..USUAL
    },
    // The longest term in a short run.
    Expiry {
        id: "L29",
        hold_days: 3_660,
        records: &[((JAN + 1, 9, 30), REQUEST, 7, 30_000)],
        rows: &[
            ((JAN + 9, 0, 0), 7, [OPEN, 1, 30_000, 0, 0, 122_400], [0, 30_000, 0, 0], 20_000),
            ((FEB + 1, 0, 0), 7, [OPEN, 1, 30_000, 0, 0, 122_400], [0, 30_000, 0, 0], 20_000),
        ],
        ..USUAL
    },
    // The longest term to its end.
    Expiry {
        id: "L30",
        hold_days: 3_660,
        days: 3_660,
        cycles: 121,
        ticks: Ticks::Only(&[(JAN + 1, 0, 0), (JAN_2038 + 7, 0, 0), (JAN_2038 + 8, 0, 0)]),
        records: &[((JAN, 23, 30), REQUEST, 247, 30_000)],
        rows: &[
            ((JAN + 1, 0, 0), 247, [OPEN, 1, 30_000, 0, 0, 86_400], [0, 30_000, 0, 0], 20_000),
            ((JAN_2038 + 7, 0, 0), 247, [OPEN, 1, 30_000, 0, 0, 86_400], [0, 30_000, 0, 0], 20_000),
            ((JAN_2038 + 8, 0, 0), 247, [EXPIRED, 1, 0, 0, 0, 316_310_400], [0, 0, 0, 0], 50_000),
        ],
        ..USUAL
    },
    // The step that closes a day stands at noon.
    Expiry {
        id: "L31",
        ticks: Ticks::Without((JAN + 8, 23, 0), (JAN + 9, 12, 0)),
        barrier_at: Some((JAN + 9, 12, 0)),
        records: &[((JAN + 2, 9, 30), REQUEST, 7, 30_000), ((JAN + 2, 9, 40), REQUEST, 8, 10_000)],
        rows: &[
            ((JAN + 2, 10, 0), 7, [OPEN, 1, 30_000, 0, 0, 208_800], [0, 40_000, 0, 0], 10_000),
            ((JAN + 2, 10, 0), 8, [OPEN, 1, 10_000, 0, 0, 208_800], [0, 40_000, 0, 0], 10_000),
            ((JAN + 8, 23, 0), 7, [OPEN, 1, 30_000, 0, 0, 208_800], [0, 40_000, 0, 0], 10_000),
            ((JAN + 8, 23, 0), 8, [OPEN, 1, 10_000, 0, 0, 208_800], [0, 40_000, 0, 0], 10_000),
            ((JAN + 9, 12, 0), 7, [EXPIRED, 1, 0, 0, 0, 820_800], [0, 0, 0, 0], 50_000),
            ((JAN + 9, 12, 0), 8, [EXPIRED, 1, 0, 0, 0, 820_800], [0, 0, 0, 0], 50_000),
        ],
        ..USUAL
    },
    // The later request number ends first.
    Expiry {
        id: "L32",
        records: &[((JAN + 1, 9, 30), DECIDE, 7, 10_000), ((JAN + 1, 9, 40), REQUEST, 8, 20_000), ((JAN + 3, 9, 30), RECORD, 7, 10_000)],
        rows: &[
            ((JAN + 1, 10, 0), 7, [PENDING, 1, 0, 0, 0, 0], [0, 20_000, 0, 0], 30_000),
            ((JAN + 1, 10, 0), 8, [OPEN, 1, 20_000, 0, 0, 122_400], [0, 20_000, 0, 0], 30_000),
            ((JAN + 3, 10, 0), 7, [OPEN, 1, 10_000, 0, 0, 295_200], [0, 30_000, 0, 0], 20_000),
            ((JAN + 9, 0, 0), 7, [OPEN, 1, 10_000, 0, 0, 295_200], [0, 10_000, 0, 0], 40_000),
            ((JAN + 9, 0, 0), 8, [EXPIRED, 1, 0, 0, 0, 777_600], [0, 10_000, 0, 0], 40_000),
            ((JAN + 10, 0, 0), 7, [OPEN, 1, 10_000, 0, 0, 295_200], [0, 10_000, 0, 0], 40_000),
            ((JAN + 11, 0, 0), 7, [EXPIRED, 1, 0, 0, 0, 950_400], [0, 0, 0, 0], 50_000),
        ],
        recon_breaks: 1,
        ..USUAL
    },
    // No new record.
    Expiry {
        id: "X1",
        records: &[((JAN + 1, 9, 30), REQUEST, 7, 30_000), ((JAN + 2, 12, 10), CLEARING_OF_KIND_6, 7, 30_000), ((JAN + 2, 12, 20), CLEARING_WITH_BYTE_16, 7, 12_000)],
        rows: &[
            ((JAN + 2, 13, 0), 7, [OPEN, 1, 30_000, 0, 0, 122_400], [0, 30_000, 0, 0], 20_000),
        ],
        ..USUAL
    },
];
