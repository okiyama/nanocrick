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

/// The 42 streams, in the order of the page.
pub const EXAMPLES: [LimitExample; 42] = [
    // Used up and refused.
    LimitExample {
        id: "K1",
        records: &[
            ((JAN + 12, 9, 0, 0), Limit(0, 2)),
            ((JAN + 12, 10, 5, 0), Request(0, 0, 1_000)),
            ((JAN + 12, 10, 6, 0), Request(0, 1, 1_000)),
            ((JAN + 12, 10, 7, 0), Request(0, 2, 1_000)),
        ],
        tables: &[
            (
                &["request_limit", "cycle_requests", "limit_next", "window_next", "decision_log", "holds_window", "open_to_buy"],
                &[
                    ((JAN + 12, 10, 0, 0), 1, &[2, 0, 0, 0, 0x0, 0, 1_000_000]),
                    ((JAN + 12, 10, 6, 0), 1, &[2, 2, 2, 2, 0x11, 2_000, 1_000_000]),
                    ((JAN + 12, 10, 7, 0), 1, &[2, 2, 3, 3, 0x511, 2_000, 1_000_000]),
                    ((JAN + 12, 11, 0, 0), 1, &[2, 2, 3, 3, 0x0, 0, 998_000]),
                ],
            ),
            (
                &["state", "response", "hold", "flags", "settled_s"],
                &[
                    ((JAN + 12, 11, 0, 0), 10, &[1, 1, 1_000, 0, 1_076_400]),
                    ((JAN + 12, 11, 0, 0), 11, &[3, 5, 0, 0, 1_076_400]),
                ],
            ),
        ],
        responses: &[
            ((JAN + 12, 11, 0, 0), 1, &[(1, 1), (1, 1), (5, 1)]),
        ],
        egress: 2,
        ..USUAL
    },
    // No limit.
    LimitExample {
        id: "K2",
        records: &[
            ((JAN + 12, 10, 5, 0), Request(0, 0, 1_000)),
            ((JAN + 12, 10, 6, 0), Request(0, 1, 1_000)),
            ((JAN + 12, 10, 7, 0), Request(0, 2, 1_000)),
        ],
        tables: &[
            (
                &["request_limit", "cycle_requests", "limit_next", "window_next", "decision_log", "holds_window", "open_to_buy"],
                &[
                    ((JAN + 12, 10, 7, 0), 1, &[0, 0, 0, 3, 0x111, 3_000, 1_000_000]),
                    ((JAN + 12, 11, 0, 0), 1, &[0, 0, 0, 3, 0x0, 0, 997_000]),
                ],
            ),
        ],
        responses: &[
            ((JAN + 12, 11, 0, 0), 1, &[(1, 1), (1, 1), (1, 1)]),
        ],
        egress: 3,
        ..USUAL
    },
    // Declined for another reason and counted.
    LimitExample {
        id: "K3",
        records: &[
            ((JAN + 12, 9, 0, 0), Limit(0, 2)),
            ((JAN + 12, 10, 5, 0), Request(0, 0, 2_000_000)),
            ((JAN + 12, 10, 6, 0), RequestTo(2, 1, 1_000)),
            ((JAN + 12, 10, 7, 0), Request(0, 2, 1_000)),
        ],
        tables: &[
            (
                &["request_limit", "cycle_requests", "limit_next", "window_next", "decision_log", "holds_window", "open_to_buy"],
                &[
                    ((JAN + 12, 10, 5, 0), 1, &[2, 1, 1, 1, 0x2, 0, 1_000_000]),
                    ((JAN + 12, 10, 6, 0), 1, &[2, 2, 2, 2, 0x42, 0, 1_000_000]),
                    ((JAN + 12, 11, 0, 0), 1, &[2, 2, 3, 3, 0x0, 0, 1_000_000]),
                ],
            ),
        ],
        responses: &[
            ((JAN + 12, 11, 0, 0), 1, &[(2, 1), (4, 1), (5, 1)]),
        ],
        egress: 0,
        ..USUAL
    },
    // The order of the tests.
    LimitExample {
        id: "K4",
        records: &[
            ((JAN + 12, 9, 0, 0), Limit(0, 1)),
            ((JAN + 12, 10, 5, 0), Request(0, 0, 1_000)),
            ((JAN + 12, 10, 6, 0), Request(0, 1, 2_000_000)),
            ((JAN + 12, 10, 7, 0), RequestTo(2, 2, 1_000)),
        ],
        tables: &[
            (
                &["request_limit", "cycle_requests", "limit_next", "window_next", "decision_log", "holds_window", "open_to_buy"],
                &[
                    ((JAN + 12, 10, 7, 0), 1, &[1, 1, 3, 3, 0x451, 1_000, 1_000_000]),
                    ((JAN + 12, 11, 0, 0), 1, &[1, 1, 3, 3, 0x0, 0, 999_000]),
                ],
            ),
        ],
        responses: &[
            ((JAN + 12, 11, 0, 0), 1, &[(1, 1), (5, 1), (4, 1)]),
        ],
        egress: 1,
        ..USUAL
    },
    // Set in the middle of a window.
    LimitExample {
        id: "K5",
        records: &[
            ((JAN + 12, 10, 1, 0), Request(0, 0, 1_000)),
            ((JAN + 12, 10, 2, 0), Request(0, 1, 1_000)),
            ((JAN + 12, 10, 3, 0), Limit(0, 1)),
            ((JAN + 12, 10, 4, 0), Request(0, 2, 1_000)),
            ((JAN + 12, 10, 6, 0), Request(0, 3, 1_000)),
        ],
        tables: &[
            (
                &["request_limit", "cycle_requests", "limit_next", "window_next", "decision_log", "holds_window", "open_to_buy"],
                &[
                    ((JAN + 12, 10, 2, 0), 1, &[0, 0, 0, 2, 0x11, 2_000, 1_000_000]),
                    ((JAN + 12, 10, 3, 0), 1, &[1, 0, 0, 2, 0x11, 2_000, 1_000_000]),
                    ((JAN + 12, 10, 4, 0), 1, &[1, 1, 3, 3, 0x111, 3_000, 1_000_000]),
                    ((JAN + 12, 11, 0, 0), 1, &[1, 1, 4, 4, 0x0, 0, 997_000]),
                ],
            ),
        ],
        responses: &[
            ((JAN + 12, 11, 0, 0), 1, &[(1, 1), (1, 1), (1, 1), (5, 1)]),
        ],
        egress: 3,
        ..USUAL
    },
    // An account opened after its limit was set.
    LimitExample {
        id: "K6",
        records: &[
            ((JAN + 12, 9, 0, 0), Limit(1, 1)),
            ((JAN + 12, 10, 5, 0), Request(1, 0, 1_000)),
            ((JAN + 12, 10, 6, 0), Request(1, 1, 1_000)),
            ((JAN + 12, 10, 7, 0), Open(1, 1_000_000, 20)),
            ((JAN + 12, 10, 8, 0), Request(1, 2, 1_000)),
        ],
        tables: &[
            (
                &["request_limit", "cycle_requests", "limit_next", "window_next", "decision_log", "holds_window", "open_to_buy"],
                &[
                    ((JAN + 12, 10, 6, 0), 2, &[1, 1, 2, 2, 0x33, 0, 0]),
                    ((JAN + 12, 10, 7, 0), 2, &[1, 1, 2, 2, 0x33, 0, 1_000_000]),
                    ((JAN + 12, 11, 0, 0), 2, &[1, 1, 3, 3, 0x0, 0, 1_000_000]),
                ],
            ),
        ],
        responses: &[
            ((JAN + 12, 11, 0, 0), 2, &[(3, 1), (3, 1), (5, 1)]),
        ],
        egress: 0,
        ..USUAL
    },
    // Repeated in its window.
    LimitExample {
        id: "K7",
        records: &[
            ((JAN + 12, 9, 0, 0), Limit(0, 2)),
            ((JAN + 12, 10, 5, 0), Request(0, 0, 1_000)),
            ((JAN + 12, 10, 6, 0), Leg(0, 0, 1_000)),
            ((JAN + 12, 10, 7, 0), Request(0, 1, 1_000)),
        ],
        tables: &[
            (
                &["request_limit", "cycle_requests", "limit_next", "window_next", "decision_log", "holds_window", "open_to_buy"],
                &[
                    ((JAN + 12, 10, 6, 0), 1, &[2, 1, 1, 1, 0x1, 1_000, 1_000_000]),
                    ((JAN + 12, 11, 0, 0), 1, &[2, 2, 2, 2, 0x0, 0, 998_000]),
                ],
            ),
        ],
        responses: &[
            ((JAN + 12, 11, 0, 0), 1, &[(1, 1), (1, 1)]),
        ],
        egress: 2,
        ..USUAL
    },
    // Overtaken.
    LimitExample {
        id: "K8",
        records: &[
            ((JAN + 12, 9, 0, 0), Limit(0, 5)),
            ((JAN + 12, 10, 5, 0), Request(0, 1, 1_000)),
            ((JAN + 12, 10, 6, 0), Request(0, 0, 1_000)),
        ],
        tables: &[
            (
                &["request_limit", "cycle_requests", "limit_next", "window_next", "decision_log", "holds_window", "open_to_buy"],
                &[
                    ((JAN + 12, 10, 6, 0), 1, &[5, 1, 2, 2, 0x15, 1_000, 1_000_000]),
                    ((JAN + 12, 11, 0, 0), 1, &[5, 1, 2, 2, 0x0, 0, 999_000]),
                ],
            ),
        ],
        responses: &[
            ((JAN + 12, 11, 0, 0), 1, &[(5, 1), (1, 1)]),
        ],
        egress: 1,
        ..USUAL
    },
    // Numbers left out.
    LimitExample {
        id: "K9",
        records: &[
            ((JAN + 12, 9, 0, 0), Limit(0, 5)),
            ((JAN + 12, 10, 5, 0), Request(0, 3, 1_000)),
        ],
        tables: &[
            (
                &["request_limit", "cycle_requests", "limit_next", "window_next", "decision_log", "holds_window", "open_to_buy"],
                &[
                    ((JAN + 12, 10, 5, 0), 1, &[5, 1, 4, 4, 0x1000, 1_000, 1_000_000]),
                    ((JAN + 12, 11, 0, 0), 1, &[5, 1, 4, 4, 0x0, 0, 999_000]),
                ],
            ),
        ],
        responses: &[
            ((JAN + 12, 11, 0, 0), 1, &[(15, 3), (1, 1)]),
        ],
        egress: 1,
        ..USUAL
    },
    // Repeated after the limit was set.
    LimitExample {
        id: "K10",
        records: &[
            ((JAN + 12, 8, 5, 0), Request(0, 0, 1_000)),
            ((JAN + 12, 8, 30, 0), Limit(0, 1)),
            ((JAN + 12, 8, 40, 0), Leg(0, 0, 1_000)),
            ((JAN + 12, 8, 50, 0), Request(0, 1, 1_000)),
        ],
        tables: &[
            (
                &["request_limit", "cycle_requests", "limit_next", "window_next", "decision_log", "holds_window", "open_to_buy"],
                &[
                    ((JAN + 12, 8, 40, 0), 1, &[1, 1, 1, 1, 0x1, 1_000, 1_000_000]),
                    ((JAN + 12, 9, 0, 0), 1, &[1, 1, 2, 2, 0x0, 0, 999_000]),
                ],
            ),
        ],
        responses: &[
            ((JAN + 12, 9, 0, 0), 1, &[(1, 1), (5, 1)]),
        ],
        egress: 1,
        ..USUAL
    },
    // Beyond the log.
    LimitExample {
        id: "K11",
        records: &[
            ((JAN + 12, 9, 0, 0), Limit(0, 5)),
            ((JAN + 12, 10, 5, 0), Request(0, 16, 1_000)),
            ((JAN + 12, 10, 6, 0), Request(0, 0, 1_000)),
        ],
        tables: &[
            (
                &["request_limit", "cycle_requests", "limit_next", "window_next", "decision_log", "holds_window", "open_to_buy"],
                &[
                    ((JAN + 12, 10, 5, 0), 1, &[5, 1, 17, 17, 0x0, 0, 1_000_000]),
                    ((JAN + 12, 11, 0, 0), 1, &[5, 1, 17, 17, 0x0, 0, 1_000_000]),
                ],
            ),
            (
                &["state", "response", "hold", "flags", "settled_s"],
                &[
                    ((JAN + 12, 11, 0, 0), 10, &[0, 15, 0, 0, 0]),
                    ((JAN + 12, 11, 0, 0), 25, &[3, 15, 0, 0, 1_076_400]),
                ],
            ),
        ],
        responses: &[
            ((JAN + 12, 11, 0, 0), 1, &[(5, 1), (15, 16)]),
        ],
        egress: 0,
        ..USUAL
    },
    // Limit and log full at once.
    LimitExample {
        id: "K12",
        records: &[
            ((JAN + 12, 9, 0, 0), Limit(0, 16)),
            ((JAN + 12, 10, 5, 0), Requests(0, [0, 15], 1_000)),
            ((JAN + 12, 10, 6, 0), Request(0, 16, 1_000)),
            ((JAN + 12, 10, 7, 0), Request(0, 17, 1_000)),
        ],
        tables: &[
            (
                &["request_limit", "cycle_requests", "limit_next", "window_next", "decision_log", "holds_window", "open_to_buy"],
                &[
                    ((JAN + 12, 10, 5, 0), 1, &[16, 16, 16, 16, 0x1111111111111111, 16_000, 1_000_000]),
                    ((JAN + 12, 11, 0, 0), 1, &[16, 16, 18, 18, 0x0, 0, 984_000]),
                ],
            ),
        ],
        responses: &[
            ((JAN + 12, 11, 0, 0), 1, &[(1, 16), (15, 2)]),
        ],
        egress: 16,
        ..USUAL
    },
    // The greatest limit.
    LimitExample {
        id: "K13",
        records: &[
            ((JAN + 12, 9, 0, 0), Limit(0, 65_535)),
            ((JAN + 12, 10, 5, 0), Request(0, 0, 1_000)),
            ((JAN + 12, 10, 6, 0), Request(0, 1, 1_000)),
        ],
        tables: &[
            (
                &["request_limit", "cycle_requests", "limit_next", "window_next", "decision_log", "holds_window", "open_to_buy"],
                &[
                    ((JAN + 12, 11, 0, 0), 1, &[65_535, 2, 2, 2, 0x0, 0, 998_000]),
                ],
            ),
        ],
        responses: &[
            ((JAN + 12, 11, 0, 0), 1, &[(1, 1), (1, 1)]),
        ],
        egress: 2,
        ..USUAL
    },
    // Repeated after its window closed and the limit was set.
    LimitExample {
        id: "K14",
        records: &[
            ((JAN + 12, 9, 5, 0), Request(0, 0, 1_000)),
            ((JAN + 12, 10, 10, 0), Limit(0, 1)),
            ((JAN + 12, 10, 20, 0), Leg(0, 0, 1_000)),
            ((JAN + 12, 10, 30, 0), Request(0, 1, 1_000)),
        ],
        tables: &[
            (
                &["request_limit", "cycle_requests", "limit_next", "window_next", "decision_log", "holds_window", "open_to_buy"],
                &[
                    ((JAN + 12, 10, 20, 0), 1, &[1, 1, 1, 1, 0x0, 0, 999_000]),
                    ((JAN + 12, 11, 0, 0), 1, &[1, 1, 2, 2, 0x0, 0, 999_000]),
                ],
            ),
        ],
        responses: &[
            ((JAN + 12, 10, 20, 0), 1, &[(1, 1)]),
            ((JAN + 12, 11, 0, 0), 1, &[(1, 1), (5, 1)]),
        ],
        egress: 1,
        ..USUAL
    },
    // A limit used up by repeated legs.
    LimitExample {
        id: "K15",
        records: &[
            ((JAN + 12, 8, 5, 0), Requests(0, [0, 3], 1_000)),
            ((JAN + 12, 9, 0, 0), Limit(0, 3)),
            ((JAN + 12, 10, 5, 0), Leg(0, 1, 1_000)),
            ((JAN + 12, 10, 6, 0), Leg(0, 2, 1_000)),
            ((JAN + 12, 10, 7, 0), Leg(0, 3, 1_000)),
            ((JAN + 12, 10, 8, 0), Request(0, 4, 1_000)),
        ],
        tables: &[
            (
                &["request_limit", "cycle_requests", "limit_next", "window_next", "decision_log", "holds_window", "open_to_buy"],
                &[
                    ((JAN + 12, 10, 7, 0), 1, &[3, 3, 4, 4, 0x0, 0, 996_000]),
                    ((JAN + 12, 11, 0, 0), 1, &[3, 3, 5, 5, 0x0, 0, 996_000]),
                ],
            ),
        ],
        responses: &[
            ((JAN + 12, 10, 7, 0), 1, &[(1, 4)]),
            ((JAN + 12, 11, 0, 0), 1, &[(1, 4), (5, 1)]),
        ],
        egress: 4,
        ..USUAL
    },
    // Overtaken, after the window closed.
    LimitExample {
        id: "K16",
        records: &[
            ((JAN + 12, 9, 0, 0), Limit(0, 5)),
            ((JAN + 12, 10, 5, 0), Request(0, 1, 1_000)),
            ((JAN + 12, 11, 5, 0), Request(0, 0, 1_000)),
        ],
        tables: &[
            (
                &["request_limit", "cycle_requests", "limit_next", "window_next", "decision_log", "holds_window", "open_to_buy"],
                &[
                    ((JAN + 12, 12, 0, 0), 1, &[5, 1, 2, 2, 0x0, 0, 999_000]),
                ],
            ),
        ],
        responses: &[
            ((JAN + 12, 12, 0, 0), 1, &[(15, 1), (1, 1)]),
        ],
        egress: 1,
        ..USUAL
    },
    // Beyond the log, and the next window.
    LimitExample {
        id: "K17",
        records: &[
            ((JAN + 12, 9, 0, 0), Limit(0, 1)),
            ((JAN + 12, 10, 5, 0), Leg(0, 16, 1_000)),
            ((JAN + 12, 10, 6, 0), Request(0, 17, 1_000)),
            ((JAN + 12, 11, 5, 0), Request(0, 18, 1_000)),
        ],
        tables: &[
            (
                &["request_limit", "cycle_requests", "limit_next", "window_next", "decision_log", "holds_window", "open_to_buy"],
                &[
                    ((JAN + 12, 10, 5, 0), 1, &[1, 1, 17, 17, 0x0, 0, 1_000_000]),
                    ((JAN + 12, 11, 5, 0), 1, &[1, 1, 19, 19, 0x5, 0, 1_000_000]),
                    ((JAN + 12, 12, 0, 0), 1, &[1, 1, 19, 19, 0x0, 0, 1_000_000]),
                ],
            ),
        ],
        responses: &[
            ((JAN + 12, 11, 5, 0), 1, &[(15, 18)]),
            ((JAN + 12, 12, 0, 0), 1, &[(15, 18), (5, 1)]),
        ],
        egress: 0,
        ..USUAL
    },
    // Repeated in later windows.
    LimitExample {
        id: "K18",
        records: &[
            ((JAN + 12, 9, 0, 0), Limit(0, 2)),
            ((JAN + 12, 10, 5, 0), Request(0, 0, 1_000)),
            ((JAN + 12, 12, 5, 0), Leg(0, 0, 1_000)),
            ((JAN + 15, 12, 5, 0), Leg(0, 0, 1_000)),
            ((JAN + 16, 10, 7, 0), Request(0, 1, 1_000)),
        ],
        tables: &[
            (
                &["request_limit", "cycle_requests", "limit_next", "window_next", "decision_log", "holds_window", "open_to_buy"],
                &[
                    ((JAN + 15, 12, 5, 0), 1, &[2, 1, 1, 1, 0x0, 0, 999_000]),
                    ((JAN + 16, 11, 0, 0), 1, &[2, 2, 2, 2, 0x0, 0, 998_000]),
                ],
            ),
        ],
        responses: &[
            ((JAN + 15, 12, 5, 0), 1, &[(1, 1)]),
            ((JAN + 16, 11, 0, 0), 1, &[(1, 1), (1, 1)]),
        ],
        egress: 2,
        ..USUAL
    },
    // Set once.
    LimitExample {
        id: "K19",
        records: &[
            ((JAN + 12, 9, 0, 0), Limit(0, 2)),
            ((JAN + 12, 9, 30, 0), Limit(0, 9)),
            ((JAN + 12, 10, 5, 0), Request(0, 0, 1_000)),
            ((JAN + 12, 10, 6, 0), Request(0, 1, 1_000)),
            ((JAN + 12, 10, 7, 0), Request(0, 2, 1_000)),
            ((JAN + 13, 9, 30, 0), Limit(0, 1)),
        ],
        tables: &[
            (
                &["request_limit", "cycle_requests", "limit_next", "window_next", "decision_log", "holds_window", "open_to_buy"],
                &[
                    ((JAN + 12, 9, 30, 0), 1, &[2, 0, 0, 0, 0x0, 0, 1_000_000]),
                    ((JAN + 13, 10, 0, 0), 1, &[2, 2, 3, 3, 0x0, 0, 998_000]),
                ],
            ),
        ],
        responses: &[
            ((JAN + 13, 10, 0, 0), 1, &[(1, 1), (1, 1), (5, 1)]),
        ],
        changed: &[((JAN + 12, 9, 30, 0), 1, &["cycle_requests", "limit_next", "window_next", "decision_log", "holds_window", "open_to_buy"])],
        egress: 2,
        ..USUAL
    },
    // A clearing for a refused request.
    LimitExample {
        id: "K20",
        records: &[
            ((JAN + 12, 9, 0, 0), Limit(0, 1)),
            ((JAN + 12, 10, 5, 0), Request(0, 0, 1_000)),
            ((JAN + 12, 10, 6, 0), Request(0, 1, 2_500)),
            ((JAN + 12, 12, 0, 1), Clearing(0, 1, 2_500)),
        ],
        tables: &[
            (
                &["request_limit", "cycle_requests", "limit_next", "window_next", "decision_log", "holds_window", "open_to_buy"],
                &[
                    ((JAN + 12, 13, 0, 0), 1, &[1, 1, 2, 2, 0x0, 0, 996_500]),
                ],
            ),
            (
                &["state", "response", "hold", "posted", "flags", "settled_s"],
                &[
                    ((JAN + 12, 13, 0, 0), 10, &[3, 5, 0, 2_500, 1, 1_083_600]),
                ],
            ),
            (
                &["posted_balance", "confirmed_holds", "cycle_purchases", "cycle_purchase_count"],
                &[
                    ((JAN + 12, 13, 0, 0), 3, &[2_500, 1_000, 2_500, 1]),
                ],
            ),
        ],
        responses: &[
            ((JAN + 12, 13, 0, 0), 1, &[(1, 1), (5, 1)]),
        ],
        egress: 1,
        ..USUAL
    },
    // Used up, refused, and free again.
    LimitExample {
        id: "K21",
        records: &[
            ((JAN + 5, 9, 0, 0), Limit(0, 2)),
            ((JAN + 10, 10, 5, 0), Request(0, 0, 1_000)),
            ((JAN + 10, 10, 6, 0), Request(0, 1, 1_000)),
            ((JAN + 10, 23, 59, 59), Request(0, 2, 1_000)),
            ((JAN + 11, 0, 0, 0), Request(0, 3, 1_000)),
        ],
        tables: &[
            (
                &["request_limit", "cycle_requests", "limit_next", "window_next", "decision_log", "holds_window", "open_to_buy"],
                &[
                    ((JAN + 10, 11, 0, 0), 1, &[2, 2, 2, 2, 0x0, 0, 998_000]),
                    ((JAN + 11, 0, 0, 0), 1, &[2, 0, 3, 3, 0x0, 0, 998_000]),
                    ((JAN + 11, 1, 0, 0), 1, &[2, 1, 4, 4, 0x0, 0, 997_000]),
                ],
            ),
        ],
        responses: &[
            ((JAN + 10, 11, 0, 0), 1, &[(1, 1), (1, 1)]),
            ((JAN + 11, 0, 0, 0), 1, &[(1, 1), (1, 1), (5, 1)]),
            ((JAN + 11, 1, 0, 0), 1, &[(1, 1), (1, 1), (5, 1), (1, 1)]),
        ],
        egress: 3,
        ..USUAL
    },
    // One second before and after the close.
    LimitExample {
        id: "K22",
        records: &[
            ((JAN + 5, 9, 0, 0), Limit(0, 1)),
            ((JAN + 10, 23, 59, 59), Request(0, 0, 1_000)),
            ((JAN + 11, 0, 0, 1), Request(0, 1, 1_000)),
        ],
        tables: &[
            (
                &["request_limit", "cycle_requests", "limit_next", "window_next", "decision_log", "holds_window", "open_to_buy"],
                &[
                    ((JAN + 11, 0, 0, 0), 1, &[1, 0, 1, 1, 0x0, 0, 999_000]),
                    ((JAN + 11, 1, 0, 0), 1, &[1, 1, 2, 2, 0x0, 0, 998_000]),
                ],
            ),
        ],
        responses: &[
            ((JAN + 11, 0, 0, 0), 1, &[(1, 1)]),
            ((JAN + 11, 1, 0, 0), 1, &[(1, 1), (1, 1)]),
        ],
        egress: 2,
        ..USUAL
    },
    // A timestamp of the next cycle.
    LimitExample {
        id: "K23",
        records: &[
            ((JAN + 5, 9, 0, 0), Limit(0, 1)),
            ((JAN + 10, 23, 10, 0), Request(0, 0, 1_000)),
            ((JAN + 11, 0, 10, 0), Request(0, 1, 1_000)),
        ],
        stamped: Some(((JAN + 10, 23, 10, 0), (JAN + 11, 0, 0, 5))),
        tables: &[
            (
                &["request_limit", "cycle_requests", "limit_next", "window_next", "decision_log", "holds_window", "open_to_buy"],
                &[
                    ((JAN + 11, 0, 0, 0), 1, &[1, 0, 1, 1, 0x0, 0, 999_000]),
                    ((JAN + 11, 1, 0, 0), 1, &[1, 1, 2, 2, 0x0, 0, 998_000]),
                ],
            ),
        ],
        responses: &[
            ((JAN + 11, 0, 0, 0), 1, &[(1, 1)]),
            ((JAN + 11, 1, 0, 0), 1, &[(1, 1), (1, 1)]),
        ],
        egress: 2,
        ..USUAL
    },
    // Two cycle closes in one step.
    LimitExample {
        id: "K24",
        ticks: Ticks::Without((JAN + 10, 21, 0, 0), (FEB + 12, 0, 0, 0)),
        records: &[
            ((JAN + 5, 9, 0, 0), Limit(0, 2)),
            ((JAN + 10, 21, 5, 0), Request(0, 0, 1_000)),
            ((FEB + 11, 21, 5, 0), Request(0, 1, 1_000)),
            ((FEB + 12, 0, 10, 0), Request(0, 2, 1_000)),
        ],
        tables: &[
            (
                &["request_limit", "cycle_requests", "limit_next", "window_next", "decision_log", "holds_window", "open_to_buy"],
                &[
                    ((FEB + 11, 21, 5, 0), 1, &[2, 2, 2, 2, 0x11, 2_000, 1_000_000]),
                    ((FEB + 12, 0, 0, 0), 1, &[2, 0, 2, 2, 0x0, 0, 998_000]),
                    ((FEB + 12, 1, 0, 0), 1, &[2, 1, 3, 3, 0x0, 0, 997_000]),
                ],
            ),
        ],
        responses: &[
            ((FEB + 12, 0, 0, 0), 1, &[(1, 1), (1, 1)]),
            ((FEB + 12, 1, 0, 0), 1, &[(1, 1), (1, 1), (1, 1)]),
        ],
        // "Both statements have cut_day 21,226."
        sentences: &[((FEB + 12, 0, 0, 0), 5, "cut_day", 21_226), ((FEB + 12, 0, 0, 0), 6, "cut_day", 21_226)],
        egress: 3,
        ..USUAL
    },
    // Each account has its own cycle.
    LimitExample {
        id: "K25",
        records: &[
            ((JAN + 5, 8, 0, 0), Open(1, 1_000_000, 20)),
            ((JAN + 5, 9, 0, 0), Limit(0, 3)),
            ((JAN + 5, 9, 0, 0), Limit(1, 3)),
            ((JAN + 10, 10, 5, 0), Request(0, 0, 1_000)),
            ((JAN + 10, 10, 5, 0), Request(1, 0, 1_000)),
        ],
        tables: &[
            (
                &["request_limit", "cycle_requests", "limit_next", "window_next", "decision_log", "holds_window", "open_to_buy"],
                &[
                    ((JAN + 11, 0, 0, 0), 1, &[3, 0, 1, 1, 0x0, 0, 999_000]),
                    ((JAN + 11, 0, 0, 0), 2, &[3, 1, 1, 1, 0x0, 0, 999_000]),
                    ((JAN + 21, 0, 0, 0), 1, &[3, 0, 1, 1, 0x0, 0, 1_000_000]),
                    ((JAN + 21, 0, 0, 0), 2, &[3, 0, 1, 1, 0x0, 0, 1_000_000]),
                ],
            ),
        ],
        responses: &[
            ((JAN + 11, 0, 0, 0), 1, &[(1, 1)]),
            ((JAN + 11, 0, 0, 0), 2, &[(1, 1)]),
            ((JAN + 21, 0, 0, 0), 1, &[(1, 1)]),
            ((JAN + 21, 0, 0, 0), 2, &[(1, 1)]),
        ],
        egress: 2,
        ..USUAL
    },
    // No reset while the account is not open.
    LimitExample {
        id: "K26",
        records: &[
            ((JAN + 5, 9, 0, 0), Limit(1, 1)),
            ((JAN + 6, 10, 5, 0), Request(1, 0, 1_000)),
            ((JAN + 12, 9, 0, 0), Open(1, 1_000_000, 10)),
            ((JAN + 12, 10, 8, 0), Request(1, 1, 1_000)),
            ((FEB + 11, 0, 10, 0), Request(1, 2, 1_000)),
        ],
        tables: &[
            (
                &["request_limit", "cycle_requests", "limit_next", "window_next", "decision_log", "holds_window", "open_to_buy"],
                &[
                    ((JAN + 11, 0, 0, 0), 2, &[1, 1, 1, 1, 0x0, 0, 0]),
                    ((JAN + 12, 11, 0, 0), 2, &[1, 1, 2, 2, 0x0, 0, 1_000_000]),
                    ((FEB + 11, 0, 0, 0), 2, &[1, 0, 2, 2, 0x0, 0, 1_000_000]),
                    ((FEB + 11, 1, 0, 0), 2, &[1, 1, 3, 3, 0x0, 0, 999_000]),
                ],
            ),
        ],
        responses: &[
            ((JAN + 11, 0, 0, 0), 2, &[(3, 1)]),
            ((JAN + 12, 11, 0, 0), 2, &[(3, 1), (5, 1)]),
            ((FEB + 11, 0, 0, 0), 2, &[(3, 1), (5, 1)]),
            ((FEB + 11, 1, 0, 0), 2, &[(3, 1), (5, 1), (1, 1)]),
        ],
        egress: 1,
        ..USUAL
    },
    // No close before the range ends.
    LimitExample {
        id: "K27",
        records: &[
            ((FEB + 15, 9, 0, 0), Limit(0, 1)),
            ((FEB + 15, 10, 5, 0), Request(0, 0, 1_000)),
            ((FEB + 29, 10, 5, 0), Request(0, 1, 1_000)),
        ],
        tables: &[
            (
                &["request_limit", "cycle_requests", "limit_next", "window_next", "decision_log", "holds_window", "open_to_buy"],
                &[
                    ((MAR + 1, 0, 0, 0), 1, &[1, 1, 2, 2, 0x0, 0, 1_000_000]),
                ],
            ),
        ],
        responses: &[
            ((MAR + 1, 0, 0, 0), 1, &[(1, 1), (5, 1)]),
        ],
        egress: 1,
        ..USUAL
    },
    // Records that are refused.
    LimitExample {
        id: "K28",
        records: &[
            ((JAN + 12, 9, 0, 0), Limit(0, 0)),
            ((JAN + 12, 9, 1, 0), Limit(0, 65_536)),
            ((JAN + 12, 9, 2, 0), Limit(0, -1)),
            ((JAN + 12, 9, 3, 0), LimitWithByte(64)),
            ((JAN + 12, 9, 4, 0), LimitWithByte(127)),
            ((JAN + 12, 9, 5, 0), LimitWithByte(32)),
            ((JAN + 12, 9, 6, 0), LimitOfSlot(3)),
            ((JAN + 12, 9, 7, 0), LimitOfSlot(0)),
            ((JAN + 12, 9, 8, 0), LimitOfSlot(9)),
        ],
        tables: &[
            (
                &["request_limit", "cycle_requests", "limit_next", "window_next", "decision_log", "holds_window", "open_to_buy"],
                &[
                    ((JAN + 12, 10, 0, 0), 1, &[0, 0, 0, 0, 0x0, 0, 1_000_000]),
                    ((JAN + 12, 10, 0, 0), 2, &[0, 0, 0, 0, 0x0, 0, 0]),
                ],
            ),
        ],
        egress: 0,
        dead_letters: 9,
        ..USUAL
    },
    // The version before.
    LimitExample {
        id: "K29",
        rules_version: 4,
        records: &[
            ((JAN + 12, 9, 0, 0), Limit(0, 2)),
            ((JAN + 12, 10, 5, 0), Request(0, 0, 1_000)),
            ((JAN + 12, 10, 6, 0), Request(0, 1, 1_000)),
            ((JAN + 12, 10, 7, 0), Request(0, 2, 1_000)),
        ],
        tables: &[
            (
                &["request_limit", "cycle_requests", "limit_next", "window_next", "decision_log", "holds_window", "open_to_buy"],
                &[
                    ((JAN + 12, 10, 7, 0), 1, &[0, 0, 0, 3, 0x111, 3_000, 1_000_000]),
                    ((JAN + 12, 11, 0, 0), 1, &[0, 0, 0, 3, 0x0, 0, 997_000]),
                ],
            ),
        ],
        responses: &[
            ((JAN + 12, 11, 0, 0), 1, &[(1, 1), (1, 1), (1, 1)]),
        ],
        egress: 3,
        dead_letters: 1,
        ..USUAL
    },
    // An expiry gives no place back.
    LimitExample {
        id: "K30",
        records: &[
            ((JAN + 12, 9, 0, 0), Limit(0, 1)),
            ((JAN + 12, 10, 5, 0), Request(0, 0, 1_000)),
            ((JAN + 21, 10, 5, 0), Request(0, 1, 1_000)),
        ],
        tables: &[
            (
                &["request_limit", "cycle_requests", "limit_next", "window_next", "decision_log", "holds_window", "open_to_buy"],
                &[
                    ((JAN + 19, 0, 0, 0), 1, &[1, 1, 1, 1, 0x0, 0, 999_000]),
                    ((JAN + 20, 0, 0, 0), 1, &[1, 1, 1, 1, 0x0, 0, 1_000_000]),
                    ((JAN + 21, 11, 0, 0), 1, &[1, 1, 2, 2, 0x0, 0, 1_000_000]),
                ],
            ),
            (
                &["state", "response", "hold", "posted", "flags", "settled_s"],
                &[
                    ((JAN + 20, 0, 0, 0), 9, &[4, 1, 0, 0, 0, 1_728_000]),
                ],
            ),
        ],
        responses: &[
            ((JAN + 19, 0, 0, 0), 1, &[(1, 1)]),
            ((JAN + 20, 0, 0, 0), 1, &[(1, 1)]),
            ((JAN + 21, 11, 0, 0), 1, &[(1, 1), (5, 1)]),
        ],
        egress: 1,
        ..USUAL
    },
    // A request overtaken across the cycle close.
    LimitExample {
        id: "K31",
        records: &[
            ((JAN + 5, 9, 0, 0), Limit(0, 2)),
            ((JAN + 10, 10, 5, 0), Request(0, 1, 1_000)),
            ((JAN + 11, 0, 10, 0), Request(0, 3, 1_000)),
            ((JAN + 11, 0, 20, 0), Request(0, 2, 1_000)),
            ((JAN + 11, 0, 30, 0), Request(0, 4, 1_000)),
            ((JAN + 11, 0, 40, 0), Request(0, 5, 1_000)),
        ],
        tables: &[
            (
                &["request_limit", "cycle_requests", "limit_next", "window_next", "decision_log", "holds_window", "open_to_buy"],
                &[
                    ((JAN + 11, 0, 0, 0), 1, &[2, 0, 2, 2, 0x0, 0, 999_000]),
                    ((JAN + 11, 0, 20, 0), 1, &[2, 1, 4, 4, 0x15, 1_000, 999_000]),
                    ((JAN + 11, 1, 0, 0), 1, &[2, 2, 6, 6, 0x0, 0, 997_000]),
                ],
            ),
        ],
        responses: &[
            ((JAN + 11, 0, 0, 0), 1, &[(15, 1), (1, 1)]),
            ((JAN + 11, 0, 20, 0), 1, &[(15, 1), (1, 1)]),
            ((JAN + 11, 1, 0, 0), 1, &[(15, 1), (1, 1), (5, 1), (1, 1), (1, 1), (5, 1)]),
        ],
        egress: 3,
        ..USUAL
    },
    // A limit from the day before the range.
    LimitExample {
        id: "K32",
        records: &[
            ((DEC + 31, 23, 30, 0), Limit(0, 2)),
            ((JAN + 5, 10, 5, 0), Request(0, 0, 1_000)),
            ((JAN + 5, 10, 6, 0), Request(0, 1, 1_000)),
            ((JAN + 5, 10, 7, 0), Request(0, 2, 1_000)),
        ],
        tables: &[
            (
                &["request_limit", "cycle_requests", "limit_next", "window_next", "decision_log", "holds_window", "open_to_buy"],
                &[
                    ((JAN + 1, 0, 0, 0), 1, &[2, 0, 0, 0, 0x0, 0, 1_000_000]),
                    ((JAN + 5, 10, 7, 0), 1, &[2, 2, 3, 3, 0x511, 2_000, 1_000_000]),
                    ((JAN + 5, 11, 0, 0), 1, &[2, 2, 3, 3, 0x0, 0, 998_000]),
                ],
            ),
        ],
        responses: &[
            ((JAN + 5, 11, 0, 0), 1, &[(1, 1), (1, 1), (5, 1)]),
        ],
        egress: 2,
        ..USUAL
    },
    // Request numbers above 255.
    LimitExample {
        id: "K33",
        approvals: 512,
        records: &[
            ((JAN + 12, 9, 0, 0), Limit(0, 3)),
            ((JAN + 12, 10, 5, 0), Request(0, 255, 1_000)),
            ((JAN + 12, 11, 5, 0), Request(0, 256, 1_000)),
            ((JAN + 12, 11, 6, 0), Leg(0, 255, 1_000)),
            ((JAN + 12, 11, 7, 0), Request(0, 257, 1_000)),
            ((JAN + 12, 11, 8, 0), Request(0, 258, 1_000)),
        ],
        tables: &[
            (
                &["request_limit", "cycle_requests", "limit_next", "window_next", "decision_log", "holds_window", "open_to_buy"],
                &[
                    ((JAN + 12, 10, 5, 0), 1, &[3, 1, 256, 256, 0x0, 0, 1_000_000]),
                    ((JAN + 12, 11, 5, 0), 1, &[3, 2, 257, 257, 0x1, 1_000, 1_000_000]),
                    ((JAN + 12, 11, 6, 0), 1, &[3, 2, 257, 257, 0x1, 1_000, 1_000_000]),
                    ((JAN + 12, 11, 8, 0), 1, &[3, 3, 259, 259, 0x511, 2_000, 1_000_000]),
                    ((JAN + 12, 12, 0, 0), 1, &[3, 3, 259, 259, 0x0, 0, 998_000]),
                ],
            ),
            (
                &["state", "response", "hold", "settled_s"],
                &[
                    ((JAN + 12, 11, 0, 0), 264, &[3, 15, 0, 1_076_400]),
                    ((JAN + 12, 12, 0, 0), 265, &[1, 1, 1_000, 1_080_000]),
                    ((JAN + 12, 12, 0, 0), 267, &[3, 5, 0, 1_080_000]),
                ],
            ),
        ],
        egress: 2,
        ..USUAL
    },
    // The throughout run.
    LimitExample {
        id: "Y1",
        hold_days: 14,
        records: &[
            ((JAN + 5, 9, 30, 0), Request(0, 0, 600_000)),
            ((JAN + 5, 15, 15, 0), Clearing(0, 0, 600_000)),
            ((JAN + 26, 10, 5, 0), Request(0, 1, 40_000)),
            ((JAN + 30, 10, 5, 0), Request(0, 2, 50_000)),
            ((FEB + 3, 12, 5, 0), Payment(0, 1, 1_000)),
            ((FEB + 7, 9, 0, 0), Limit(0, 2)),
            ((FEB + 8, 10, 5, 0), Request(0, 3, 1_000)),
            ((FEB + 8, 10, 6, 0), Request(0, 4, 1_000)),
            ((FEB + 8, 12, 5, 0), Payment(0, 0, 2_000)),
            ((FEB + 9, 10, 5, 0), Request(0, 5, 1_000)),
            ((FEB + 10, 12, 5, 0), Clearing(0, 2, 50_000)),
            ((FEB + 12, 10, 5, 0), Request(0, 6, 1_000)),
        ],
        tables: &[
            (
                &["request_limit", "cycle_requests", "limit_next", "window_next", "open_to_buy"],
                &[
                    ((FEB + 7, 0, 0, 0), 1, &[0, 0, 0, 3, 308_000]),
                    ((FEB + 8, 0, 0, 0), 1, &[2, 0, 0, 3, 308_000]),
                    ((FEB + 9, 0, 0, 0), 1, &[2, 2, 5, 5, 308_000]),
                    ((FEB + 10, 0, 0, 0), 1, &[2, 2, 6, 6, 348_000]),
                    ((FEB + 11, 0, 0, 0), 1, &[2, 0, 6, 6, 348_000]),
                    ((MAR + 1, 0, 0, 0), 1, &[2, 1, 7, 7, 350_000]),
                ],
            ),
            (
                &["posted_balance", "confirmed_holds", "cycles_closed", "cycle_payments", "payments_owed", "payment_next", "past_due", "cycle_late_fee"],
                &[
                    ((FEB + 7, 0, 0, 0), 3, &[602_000, 90_000, 1, 1_000, 1, 2, 1, 3_000]),
                    ((FEB + 9, 0, 0, 0), 3, &[600_000, 92_000, 1, 3_000, 0, 2, 1, 3_000]),
                    ((FEB + 10, 0, 0, 0), 3, &[600_000, 52_000, 1, 3_000, 0, 2, 1, 3_000]),
                    ((FEB + 11, 0, 0, 0), 3, &[650_000, 2_000, 2, 0, 0, 2, 0, 0]),
                    ((MAR + 1, 0, 0, 0), 3, &[650_000, 0, 2, 0, 0, 2, 0, 0]),
                ],
            ),
            (
                &["previous_balance", "purchases", "payments", "late_fee", "new_balance", "minimum_due", "flags", "closing_day", "cut_day", "due_day"],
                &[
                    ((JAN + 11, 0, 0, 0), 5, &[0, 600_000, 0, 0, 600_000, 6_000, 0, 21_193, 21_194, 21_219]),
                    ((FEB + 11, 0, 0, 0), 6, &[600_000, 50_000, 3_000, 3_000, 650_000, 9_500, 1, 21_224, 21_225, 21_248]),
                ],
            ),
        ],
        responses: &[
            ((FEB + 7, 0, 0, 0), 1, &[(1, 3)]),
            ((FEB + 8, 0, 0, 0), 1, &[(1, 3)]),
            ((FEB + 9, 0, 0, 0), 1, &[(1, 5)]),
            ((FEB + 10, 0, 0, 0), 1, &[(1, 5), (5, 1)]),
            ((FEB + 11, 0, 0, 0), 1, &[(1, 5), (5, 1)]),
            ((MAR + 1, 0, 0, 0), 1, &[(1, 5), (5, 1), (1, 1)]),
        ],
        digests: &[
            (38, "180300032a39d563e1b5dd220680e999ecee61605080f1447d726cfb2219dea0"),
            (39, "6cb2d532b7cb445f741ef7d27c70e940e0c581a030504322aaab6f2ffb7689fe"),
            (40, "7bbd70c1f5b10c66fa3921ac56447dee1cdc6c20bfd78a2973ccfa49f26a8d85"),
            (41, "87d9636579ecb13d93e6eb831d4eb7edc42c67afbd681cfcd905266a15688f5c"),
            (42, "173970283465779b4a3e11e23ef4a76c2d997117d2149d10fd8ecfc783a48913"),
            (61, "07ec8ad788bfca27dd773f3141e787109acde5830bb0c65937752cd6c1651aa6"),
        ],
        egress: 6,
        ..USUAL
    },
    // The change inside a window.
    LimitExample {
        id: "Y5",
        hold_days: 14,
        records: &[
            ((JAN + 5, 9, 30, 0), Request(0, 0, 600_000)),
            ((JAN + 5, 15, 15, 0), Clearing(0, 0, 600_000)),
            ((JAN + 26, 10, 5, 0), Request(0, 1, 40_000)),
            ((JAN + 30, 10, 5, 0), Request(0, 2, 50_000)),
            ((JAN + 30, 10, 10, 0), Barrier),
            ((FEB + 3, 12, 5, 0), Payment(0, 1, 1_000)),
            ((FEB + 7, 9, 0, 0), Limit(0, 2)),
            ((FEB + 8, 10, 5, 0), Request(0, 3, 1_000)),
            ((FEB + 8, 10, 6, 0), Request(0, 4, 1_000)),
            ((FEB + 8, 12, 5, 0), Payment(0, 0, 2_000)),
            ((FEB + 9, 10, 5, 0), Request(0, 5, 1_000)),
            ((FEB + 10, 12, 5, 0), Clearing(0, 2, 50_000)),
            ((FEB + 12, 10, 5, 0), Request(0, 6, 1_000)),
        ],
        tables: &[
            (
                &["window_base", "window_next", "decision_log", "holds_window", "open_to_buy"],
                &[
                    ((JAN + 30, 10, 10, 0), 1, &[2, 3, 0x1, 50_000, 360_000]),
                    ((JAN + 30, 11, 0, 0), 1, &[3, 3, 0x0, 0, 310_000]),
                ],
            ),
            (
                &["legs", "state", "response", "hold"],
                &[
                    ((JAN + 30, 10, 10, 0), 11, &[1, 0, 0, 0]),
                    ((JAN + 30, 11, 0, 0), 11, &[1, 1, 1, 50_000]),
                ],
            ),
            (
                &["confirmed_holds"],
                &[
                    ((JAN + 30, 10, 10, 0), 3, &[40_000]),
                    ((JAN + 30, 11, 0, 0), 3, &[90_000]),
                ],
            ),
        ],
        egress: 6,
        ..USUAL
    },
    // A kill between counting and refusing.
    LimitExample {
        id: "Y6",
        hold_days: 14,
        records: &[
            ((JAN + 5, 9, 30, 0), Request(0, 0, 600_000)),
            ((JAN + 5, 15, 15, 0), Clearing(0, 0, 600_000)),
            ((JAN + 26, 10, 5, 0), Request(0, 1, 40_000)),
            ((JAN + 30, 10, 5, 0), Request(0, 2, 50_000)),
            ((FEB + 3, 12, 5, 0), Payment(0, 1, 1_000)),
            ((FEB + 7, 9, 0, 0), Limit(0, 2)),
            ((FEB + 8, 10, 5, 0), Request(0, 3, 1_000)),
            ((FEB + 8, 10, 6, 0), Request(0, 4, 1_000)),
            ((FEB + 8, 12, 5, 0), Payment(0, 0, 2_000)),
            ((FEB + 9, 9, 10, 0), Leg(0, 4, 1_000)),
            ((FEB + 9, 10, 5, 0), Request(0, 5, 1_000)),
            ((FEB + 10, 12, 5, 0), Clearing(0, 2, 50_000)),
            ((FEB + 12, 10, 5, 0), Request(0, 6, 1_000)),
        ],
        tables: &[
            (
                &["request_limit", "cycle_requests", "limit_next", "window_next", "open_to_buy"],
                &[
                    ((FEB + 9, 0, 0, 0), 1, &[2, 2, 5, 5, 308_000]),
                    ((FEB + 9, 9, 10, 0), 1, &[2, 2, 5, 5, 308_000]),
                    ((FEB + 10, 0, 0, 0), 1, &[2, 2, 6, 6, 348_000]),
                ],
            ),
        ],
        egress: 6,
        ..USUAL
    },
    // A kill with one request left.
    LimitExample {
        id: "Y7",
        hold_days: 14,
        records: &[
            ((FEB + 7, 9, 0, 0), Limit(0, 3)),
            ((FEB + 8, 10, 5, 0), Request(0, 0, 1_000)),
            ((FEB + 8, 10, 6, 0), Request(0, 1, 1_000)),
            ((FEB + 9, 10, 5, 0), Request(0, 2, 1_000)),
            ((FEB + 9, 10, 6, 0), Request(0, 3, 1_000)),
        ],
        tables: &[
            (
                &["request_limit", "cycle_requests", "limit_next", "open_to_buy"],
                &[
                    ((FEB + 9, 0, 0, 0), 1, &[3, 2, 2, 998_000]),
                    ((FEB + 10, 0, 0, 0), 1, &[3, 3, 4, 997_000]),
                ],
            ),
        ],
        egress: 3,
        ..USUAL
    },
    // A malformed `LIMIT_SET` before the change.
    LimitExample {
        id: "Y8",
        hold_days: 14,
        records: &[
            ((JAN + 5, 9, 30, 0), Request(0, 0, 600_000)),
            ((JAN + 5, 15, 15, 0), Clearing(0, 0, 600_000)),
            ((JAN + 20, 9, 0, 0), Limit(0, 0)),
            ((JAN + 26, 10, 5, 0), Request(0, 1, 40_000)),
            ((JAN + 30, 10, 5, 0), Request(0, 2, 50_000)),
            ((FEB + 3, 12, 5, 0), Payment(0, 1, 1_000)),
            ((FEB + 7, 9, 0, 0), Limit(0, 2)),
            ((FEB + 8, 10, 5, 0), Request(0, 3, 1_000)),
            ((FEB + 8, 10, 6, 0), Request(0, 4, 1_000)),
            ((FEB + 8, 12, 5, 0), Payment(0, 0, 2_000)),
            ((FEB + 9, 10, 5, 0), Request(0, 5, 1_000)),
            ((FEB + 10, 12, 5, 0), Clearing(0, 2, 50_000)),
            ((FEB + 12, 10, 5, 0), Request(0, 6, 1_000)),
        ],
        egress: 6,
        dead_letters: 1,
        ..USUAL
    },
    // A hold approved before the change that ends after it.
    LimitExample {
        id: "Y9",
        hold_days: 14,
        records: &[
            ((JAN + 5, 9, 30, 0), Request(0, 0, 600_000)),
            ((JAN + 5, 15, 15, 0), Clearing(0, 0, 600_000)),
            ((JAN + 26, 10, 5, 0), Request(0, 1, 40_000)),
            ((JAN + 30, 10, 5, 0), Request(0, 2, 50_000)),
            ((FEB + 3, 12, 5, 0), Payment(0, 1, 1_000)),
            ((FEB + 7, 9, 0, 0), Limit(0, 2)),
            ((FEB + 8, 10, 5, 0), Request(0, 3, 1_000)),
            ((FEB + 8, 10, 6, 0), Request(0, 4, 1_000)),
            ((FEB + 8, 12, 5, 0), Payment(0, 0, 2_000)),
            ((FEB + 9, 10, 5, 0), Request(0, 5, 1_000)),
            ((FEB + 10, 12, 5, 0), Clearing(0, 2, 50_000)),
            ((FEB + 12, 10, 5, 0), Request(0, 6, 1_000)),
            ((FEB + 20, 12, 5, 0), Clearing(0, 1, 40_000)),
        ],
        tables: &[
            (
                &["state", "response", "hold", "posted", "flags", "settled_s"],
                &[
                    ((FEB + 7, 0, 0, 0), 10, &[1, 1, 40_000, 0, 0, 2_286_000]),
                    ((FEB + 9, 0, 0, 0), 10, &[1, 1, 40_000, 0, 0, 2_286_000]),
                    ((FEB + 10, 0, 0, 0), 10, &[4, 1, 0, 0, 0, 3_542_400]),
                    ((FEB + 20, 13, 0, 0), 10, &[4, 1, 0, 40_000, 4, 4_453_200]),
                ],
            ),
            (
                &["posted_balance", "confirmed_holds"],
                &[
                    ((FEB + 9, 0, 0, 0), 3, &[600_000, 92_000]),
                    ((FEB + 10, 0, 0, 0), 3, &[600_000, 52_000]),
                    ((FEB + 20, 13, 0, 0), 3, &[690_000, 3_000]),
                ],
            ),
            (
                &["request_limit", "cycle_requests", "limit_next", "open_to_buy"],
                &[
                    ((FEB + 20, 13, 0, 0), 1, &[2, 1, 7, 307_000]),
                ],
            ),
        ],
        egress: 6,
        ..USUAL
    },
    // A payment owed across the change.
    LimitExample {
        id: "Y12",
        hold_days: 14,
        records: &[
            ((JAN + 5, 9, 30, 0), Request(0, 0, 600_000)),
            ((JAN + 5, 15, 15, 0), Clearing(0, 0, 600_000)),
            ((JAN + 26, 10, 5, 0), Request(0, 1, 40_000)),
            ((JAN + 30, 10, 5, 0), Request(0, 2, 50_000)),
            ((FEB + 3, 12, 5, 0), Payment(0, 1, 1_000)),
            ((FEB + 7, 9, 0, 0), Limit(0, 2)),
            ((FEB + 8, 10, 5, 0), Request(0, 3, 1_000)),
            ((FEB + 8, 10, 6, 0), Request(0, 4, 1_000)),
            ((FEB + 8, 12, 5, 0), Payment(0, 0, 2_000)),
            ((FEB + 8, 12, 10, 0), Payment(0, 0, 2_000)),
            ((FEB + 9, 10, 5, 0), Request(0, 5, 1_000)),
            ((FEB + 10, 12, 5, 0), Clearing(0, 2, 50_000)),
            ((FEB + 12, 10, 5, 0), Request(0, 6, 1_000)),
        ],
        tables: &[
            (
                &["payments_window", "payments_owed", "payment_next", "cycle_payments", "posted_balance"],
                &[
                    ((FEB + 3, 12, 5, 0), 3, &[1_000, 1, 2, 0, 600_000]),
                    ((FEB + 7, 0, 0, 0), 3, &[0, 1, 2, 1_000, 602_000]),
                    ((FEB + 8, 12, 5, 0), 3, &[2_000, 0, 2, 1_000, 602_000]),
                    ((FEB + 8, 12, 10, 0), 3, &[2_000, 0, 2, 1_000, 602_000]),
                    ((FEB + 8, 13, 0, 0), 3, &[0, 0, 2, 3_000, 600_000]),
                ],
            ),
        ],
        changed: &[((FEB + 3, 12, 5, 0), 3, &["payments_window", "cycle_payments", "posted_balance"])],
        egress: 6,
        ..USUAL
    },
    // A limit that never bites.
    LimitExample {
        id: "Y13",
        hold_days: 14,
        records: &[
            ((JAN + 5, 9, 30, 0), Request(0, 0, 600_000)),
            ((JAN + 5, 15, 15, 0), Clearing(0, 0, 600_000)),
            ((JAN + 26, 10, 5, 0), Request(0, 1, 40_000)),
            ((JAN + 30, 10, 5, 0), Request(0, 2, 50_000)),
            ((FEB + 3, 12, 5, 0), Payment(0, 1, 1_000)),
            ((FEB + 7, 9, 0, 0), Limit(0, 65_535)),
            ((FEB + 8, 10, 5, 0), Request(0, 3, 1_000)),
            ((FEB + 8, 10, 6, 0), Request(0, 4, 1_000)),
            ((FEB + 8, 12, 5, 0), Payment(0, 0, 2_000)),
            ((FEB + 9, 10, 5, 0), Request(0, 5, 1_000)),
            ((FEB + 10, 12, 5, 0), Clearing(0, 2, 50_000)),
            ((FEB + 12, 10, 5, 0), Request(0, 6, 1_000)),
        ],
        tables: &[
            (
                &["request_limit", "cycle_requests", "limit_next", "window_next", "open_to_buy"],
                &[
                    ((FEB + 12, 11, 0, 0), 1, &[65_535, 1, 7, 7, 346_000]),
                    ((MAR + 1, 0, 0, 0), 1, &[65_535, 1, 7, 7, 350_000]),
                ],
            ),
        ],
        responses: &[
            ((FEB + 12, 11, 0, 0), 1, &[(1, 7)]),
            ((MAR + 1, 0, 0, 0), 1, &[(1, 7)]),
        ],
        egress: 7,
        ..USUAL
    },
    // The throughout run of Z.
    LimitExample {
        id: "Y16",
        hold_days: 14,
        days: 91,
        ticks: Ticks::Halves,
        records: &[
            ((DEC + 31, 23, 0, 0), Open(1, 1_000_000, 20)),
            ((JAN + 5, 9, 30, 0), Request(0, 0, 600_000)),
            ((JAN + 5, 15, 15, 0), Clearing(0, 0, 600_000)),
            ((JAN + 30, 10, 5, 0), Request(0, 1, 50_000)),
            ((JAN + 30, 10, 10, 0), Barrier),
            ((FEB + 10, 15, 5, 0), Clearing(0, 1, 50_000)),
            ((FEB + 18, 15, 5, 0), Payment(1, 1, 1_000)),
            ((FEB + 20, 10, 5, 0), Request(0, 2, 1_000)),
            ((FEB + 21, 9, 0, 0), Limit(0, 3)),
            ((FEB + 21, 10, 5, 0), Request(0, 3, 1_000)),
            ((FEB + 21, 10, 6, 0), Request(0, 4, 1_000)),
            ((FEB + 22, 10, 5, 0), Request(0, 5, 1_000)),
            ((FEB + 22, 10, 6, 0), Request(0, 6, 1_000)),
            ((FEB + 23, 10, 5, 0), Requests(1, [0, 3], 1_000)),
            ((FEB + 24, 15, 5, 0), Payment(1, 0, 2_000)),
            ((MAR + 12, 10, 5, 0), Request(0, 7, 1_000)),
        ],
        tables: &[
            (
                &["request_limit", "cycle_requests", "limit_next", "window_next", "decision_log", "holds_window", "open_to_buy"],
                &[
                    ((JAN + 30, 10, 10, 0), 1, &[0, 0, 0, 2, 0x1, 50_000, 400_000]),
                    ((FEB + 6, 0, 0, 0), 1, &[0, 0, 0, 2, 0x0, 0, 347_000]),
                    ((FEB + 21, 0, 0, 0), 1, &[0, 0, 0, 3, 0x0, 0, 346_000]),
                    ((FEB + 22, 0, 0, 0), 1, &[3, 2, 5, 5, 0x0, 0, 344_000]),
                    ((FEB + 23, 0, 0, 0), 1, &[3, 3, 7, 7, 0x0, 0, 343_000]),
                    ((FEB + 24, 0, 0, 0), 2, &[0, 0, 0, 4, 0x0, 0, 997_000]),
                    ((MAR + 11, 0, 0, 0), 1, &[3, 0, 7, 7, 0x0, 0, 342_900]),
                    ((MAR + 12, 12, 0, 0), 1, &[3, 1, 8, 8, 0x0, 0, 341_900]),
                ],
            ),
            (
                &["posted_balance", "confirmed_holds", "cycles_closed", "cycle_payments", "payments_owed", "payment_next", "past_due", "cycle_late_fee"],
                &[
                    ((JAN + 30, 10, 10, 0), 3, &[600_000, 0, 1, 0, 0, 0, 0, 0]),
                    ((FEB + 6, 0, 0, 0), 3, &[603_000, 50_000, 1, 0, 0, 0, 1, 3_000]),
                    ((FEB + 21, 0, 0, 0), 3, &[653_000, 1_000, 2, 0, 0, 0, 0, 0]),
                    ((FEB + 21, 0, 0, 0), 4, &[-1_000, 0, 2, 0, 1, 2, 0, 0]),
                    ((FEB + 25, 0, 0, 0), 4, &[-3_000, 4_000, 2, 2_000, 0, 2, 0, 0]),
                    ((MAR + 6, 0, 0, 0), 3, &[657_100, 3_000, 2, 0, 0, 0, 1, 4_100]),
                    ((MAR + 11, 0, 0, 0), 3, &[657_100, 0, 3, 0, 0, 0, 0, 0]),
                ],
            ),
        ],
        responses: &[
            ((JAN + 30, 10, 10, 0), 1, &[(1, 1)]),
            ((FEB + 6, 0, 0, 0), 1, &[(1, 2)]),
            ((FEB + 21, 0, 0, 0), 1, &[(1, 3)]),
            ((FEB + 22, 0, 0, 0), 1, &[(1, 5)]),
            ((FEB + 23, 0, 0, 0), 1, &[(1, 6), (5, 1)]),
            ((FEB + 24, 0, 0, 0), 2, &[(1, 4)]),
            ((MAR + 11, 0, 0, 0), 1, &[(1, 6), (5, 1)]),
            ((MAR + 12, 12, 0, 0), 1, &[(1, 6), (5, 1), (1, 1)]),
        ],
        digests: &[
            (31, "7c2c7cb7f65016249c0562f7229c3ad276ec80cc0ffc00c4b3c7b817d0034586"),
            (38, "4c8985df9838a9517808572f74d26734644a997b3dd5c8c75400f6b6167523df"),
            (53, "4138f400d92c18da9a53de5d5417ec936b8a1c2d2e2227b7dcc2bde043ff257b"),
            (54, "dc72be94736c139071538d95528d14fa56b56aa9b01358a740aa25f3c00bab83"),
            (55, "7af331ed7a92f380f98bd27466c9149ddf8aaf667134ea5b00579ea4c1a3b888"),
            (72, "c38c6b1c7c9370f9e08e7c06faabe3d2dbbb56223578125cc496dc70e3fc3a8c"),
            (93, "557605fc13bf5b954bb4f56c7ec12de8724bae0aa3acc9eb41124866d99b3fc7"),
        ],
        egress: 11,
        ..USUAL
    },
];
