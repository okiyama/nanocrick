// lane: v4-oracle
//! Rules version 4 seen through the oracle's public interface: the worked examples L1 to L32, X1 and X2
//! of `approval-life-examples.md` with their numbers written out, the term of a hold as a run parameter
//! (`approval-life-design.md` §3), and versions 1 to 3, which do not read it. The rule itself, on
//! hand-built tables, is tested in `src/settle/tests/approval_life.rs`; long pseudo-random streams are
//! in `tests/approval_life_streams.rs`.

mod support;

use nc_gym_card_oracle::{DeadLetter, Model, Outcome, Params};
use support::*;

const NOTHING: Outcome = Outcome {
    egress: false,
    dead_letter: None,
    checkpoint: false,
};

/// `EXAMPLE` with two months, so that account 0 has statements 5 and 6 and its first approval is 9.
const TWO_MONTHS: World = PAYMENT_EXAMPLE;

fn params(world: &World, rules_version: u32, hold_days: u32) -> Params {
    Params {
        accounts: world.accounts,
        start_day: world.start_day,
        days: world.days,
        approvals: world.approvals,
        issuers: world.issuers,
        rules_version,
        run_tag: 0xFEED_0000_0000_0004,
        late_fee_first: 3_000,
        late_fee_repeat: 4_100,
        hold_days,
    }
}

fn model(world: &World, rules_version: u32, hold_days: u32) -> Model {
    Model::new(&params(world, rules_version, hold_days)).expect("accepted parameters")
}

// ---- the worked examples --------------------------------------------------------------------------

/// The epoch day before the first of a month, so that `JAN + 9` is the ninth. The year is 2028 where
/// the name has none.
const JAN: u32 = 21_183;
const FEB: u32 = 21_214;
const MAR: u32 = 21_243;
const DEC: u32 = 21_518;
const JAN_2029: u32 = 21_549;
const JAN_2038: u32 = 24_836;

/// An instant: epoch day, hour, minute.
type At = (u32, u64, u64);

fn ns((day, hour, minute): At) -> u64 {
    u64::from(day) * DAY_NS + (hour * 60 + minute) * 60 * SECOND_NS
}

/// The first column "Record".
#[derive(Clone, Copy, Debug, PartialEq)]
enum What {
    /// `AUTH_DECIDE`, then `AUTH_RECORD`.
    Request,
    DecideAlone,
    RecordAlone,
    Clearing,
    /// `CLEARING` with `category_code` 6.
    ClearingOfKind6,
    /// `CLEARING` with payload byte 16 set to 1.
    ClearingWithByte16,
}
use What::*;

/// The column "Outcome at intake": of the `AUTH_DECIDE` in a request, whose `AUTH_RECORD` is dropped.
#[derive(Clone, Copy, Debug, PartialEq)]
enum Fate {
    Emitted,
    Dropped,
    /// Dead-lettered, reason 11.
    Rejected,
}
use Fate::*;

/// Which full hours from `START_NS` to `END_NS` have a TICK.
#[derive(Clone, Copy, Debug)]
enum Ticks {
    Hourly,
    /// None after the first instant and before the second.
    Without(At, At),
    /// All, the one at this instant stamped so many nanoseconds later.
    Late(At, u64),
    Only(&'static [At]),
}
use Ticks::*;

// Values of `APPROVAL.state`.
const PENDING: u32 = 0;
const OPEN: u32 = 1;
const CLEARED: u32 = 2;
const DECLINED: u32 = 3;
const EXPIRED: u32 = 4;

/// A row of the second table: the TICK; the approval's slot; its `state`, `response`, `hold`, `posted`,
/// `flags`, `settled_s`; `posted_balance`, `confirmed_holds`, `cycle_purchases`, `cycle_purchase_count`
/// of LEDGER slot 3; `open_to_buy` of AUTH slot 1.
type View = (At, u32, [u32; 6], [i64; 4], i64);

/// A statement at the end of the run: its slot; `previous_balance`, `purchases`, `purchase_count`,
/// `payments`, `new_balance`, `minimum_due`, `late_fee`; `closing_day`, `cut_day`, `due_day`; `flags`.
type Statement = (u32, [i64; 7], [u32; 3], u8);

struct Example {
    name: &'static str,
    rules_version: u32,
    hold_days: u32,
    world: World,
    cycle_day: u8,
    ticks: Ticks,
    /// A CHECKPOINT after the TICK of this instant, beside those at 00:00.
    barrier_at: Option<At>,
    records: &'static [(At, What, u32, i64, Fate)],
    views: &'static [View],
    statements: &'static [Statement],
    /// `WORLD.recon_breaks` at the end of the run.
    recon_breaks: u32,
}

/// The run of every example, unless it says otherwise.
const ANY: Example = Example {
    name: "",
    rules_version: 4,
    hold_days: 7,
    world: EXAMPLE,
    cycle_day: 28,
    ticks: Hourly,
    barrier_at: None,
    records: &[],
    views: &[],
    statements: &[],
    recon_breaks: 0,
};

const EXAMPLES: [Example; 33] = [
    // no clearing
    Example {
        name: "L1",
        records: &[((JAN + 1, 9, 30), Request, 7, 30_000, Emitted)],
        views: &[
            (
                (JAN + 1, 10, 0),
                7,
                [OPEN, 1, 30_000, 0, 0, 122_400],
                [0, 30_000, 0, 0],
                20_000,
            ),
            (
                (JAN + 8, 0, 0),
                7,
                [OPEN, 1, 30_000, 0, 0, 122_400],
                [0, 30_000, 0, 0],
                20_000,
            ),
            (
                (JAN + 9, 0, 0),
                7,
                [EXPIRED, 1, 0, 0, 0, 777_600],
                [0, 0, 0, 0],
                50_000,
            ),
        ],
        ..ANY
    },
    // confirmed at midnight
    Example {
        name: "L2",
        records: &[((JAN + 1, 23, 30), Request, 7, 30_000, Emitted)],
        views: &[
            (
                (JAN + 2, 0, 0),
                7,
                [OPEN, 1, 30_000, 0, 0, 172_800],
                [0, 30_000, 0, 0],
                20_000,
            ),
            (
                (JAN + 8, 0, 0),
                7,
                [OPEN, 1, 30_000, 0, 0, 172_800],
                [0, 30_000, 0, 0],
                20_000,
            ),
            (
                (JAN + 8, 23, 0),
                7,
                [OPEN, 1, 30_000, 0, 0, 172_800],
                [0, 30_000, 0, 0],
                20_000,
            ),
            (
                (JAN + 9, 0, 0),
                7,
                [EXPIRED, 1, 0, 0, 0, 777_600],
                [0, 0, 0, 0],
                50_000,
            ),
        ],
        ..ANY
    },
    // confirmed one hour after midnight
    Example {
        name: "L3",
        records: &[((JAN + 2, 0, 30), Request, 7, 30_000, Emitted)],
        views: &[
            (
                (JAN + 2, 1, 0),
                7,
                [OPEN, 1, 30_000, 0, 0, 176_400],
                [0, 30_000, 0, 0],
                20_000,
            ),
            (
                (JAN + 9, 0, 0),
                7,
                [OPEN, 1, 30_000, 0, 0, 176_400],
                [0, 30_000, 0, 0],
                20_000,
            ),
            (
                (JAN + 10, 0, 0),
                7,
                [EXPIRED, 1, 0, 0, 0, 864_000],
                [0, 0, 0, 0],
                50_000,
            ),
        ],
        ..ANY
    },
    // cleared in the last window before the expiry
    Example {
        name: "L4",
        records: &[
            ((JAN + 1, 9, 30), Request, 7, 30_000, Emitted),
            ((JAN + 8, 23, 30), Clearing, 7, 30_000, Dropped),
        ],
        views: &[
            (
                (JAN + 8, 23, 0),
                7,
                [OPEN, 1, 30_000, 0, 0, 122_400],
                [0, 30_000, 0, 0],
                20_000,
            ),
            (
                (JAN + 9, 0, 0),
                7,
                [CLEARED, 1, 0, 30_000, 0, 777_600],
                [30_000, 0, 30_000, 1],
                20_000,
            ),
        ],
        ..ANY
    },
    // cleared in the first window after the expiry
    Example {
        name: "L5",
        records: &[
            ((JAN + 1, 9, 30), Request, 7, 30_000, Emitted),
            ((JAN + 9, 0, 30), Clearing, 7, 30_000, Dropped),
        ],
        views: &[
            (
                (JAN + 9, 0, 0),
                7,
                [EXPIRED, 1, 0, 0, 0, 777_600],
                [0, 0, 0, 0],
                50_000,
            ),
            (
                (JAN + 9, 1, 0),
                7,
                [EXPIRED, 1, 0, 30_000, 4, 781_200],
                [30_000, 0, 30_000, 1],
                20_000,
            ),
        ],
        ..ANY
    },
    // the same clearing on both sides of the expiry
    Example {
        name: "L6",
        records: &[
            ((JAN + 1, 9, 30), Request, 7, 30_000, Emitted),
            ((JAN + 8, 23, 30), Clearing, 7, 30_000, Dropped),
            ((JAN + 9, 0, 30), Clearing, 7, 30_000, Dropped),
        ],
        views: &[
            (
                (JAN + 9, 0, 0),
                7,
                [CLEARED, 1, 0, 30_000, 0, 777_600],
                [30_000, 0, 30_000, 1],
                20_000,
            ),
            (
                (JAN + 9, 1, 0),
                7,
                [CLEARED, 1, 0, 30_000, 0, 777_600],
                [30_000, 0, 30_000, 1],
                20_000,
            ),
        ],
        ..ANY
    },
    // a late clearing above the approved amount
    Example {
        name: "L7",
        records: &[
            ((JAN + 1, 9, 30), Request, 7, 30_000, Emitted),
            ((JAN + 9, 0, 30), Clearing, 7, 35_000, Dropped),
        ],
        views: &[(
            (JAN + 9, 1, 0),
            7,
            [EXPIRED, 1, 0, 35_000, 6, 781_200],
            [35_000, 0, 35_000, 1],
            15_000,
        )],
        ..ANY
    },
    // a late clearing below the approved amount
    Example {
        name: "L8",
        records: &[
            ((JAN + 1, 9, 30), Request, 7, 30_000, Emitted),
            ((JAN + 20, 12, 30), Clearing, 7, 12_000, Dropped),
        ],
        views: &[(
            (JAN + 20, 13, 0),
            7,
            [EXPIRED, 1, 0, 12_000, 4, 1_774_800],
            [12_000, 0, 12_000, 1],
            38_000,
        )],
        ..ANY
    },
    // no TICK across the expiry, with a clearing
    Example {
        name: "L9",
        ticks: Without((JAN + 7, 12, 0), (JAN + 10, 5, 0)),
        records: &[
            ((JAN + 1, 9, 30), Request, 7, 30_000, Emitted),
            ((JAN + 9, 12, 0), Clearing, 7, 30_000, Dropped),
        ],
        views: &[
            (
                (JAN + 7, 12, 0),
                7,
                [OPEN, 1, 30_000, 0, 0, 122_400],
                [0, 30_000, 0, 0],
                20_000,
            ),
            (
                (JAN + 10, 5, 0),
                7,
                [CLEARED, 1, 0, 30_000, 0, 882_000],
                [30_000, 0, 30_000, 1],
                20_000,
            ),
        ],
        ..ANY
    },
    // no TICK across the expiry, without a clearing
    Example {
        name: "L10",
        ticks: Without((JAN + 7, 12, 0), (JAN + 10, 5, 0)),
        records: &[((JAN + 1, 9, 30), Request, 7, 30_000, Emitted)],
        views: &[
            (
                (JAN + 7, 12, 0),
                7,
                [OPEN, 1, 30_000, 0, 0, 122_400],
                [0, 30_000, 0, 0],
                20_000,
            ),
            (
                (JAN + 10, 5, 0),
                7,
                [EXPIRED, 1, 0, 0, 0, 882_000],
                [0, 0, 0, 0],
                50_000,
            ),
        ],
        ..ANY
    },
    // a request that needs the held credit
    Example {
        name: "L11",
        records: &[
            ((JAN + 1, 9, 30), Request, 7, 30_000, Emitted),
            ((JAN + 8, 23, 30), Request, 8, 40_000, Dropped),
            ((JAN + 9, 0, 30), Request, 9, 40_000, Emitted),
        ],
        views: &[
            (
                (JAN + 9, 0, 0),
                7,
                [EXPIRED, 1, 0, 0, 0, 777_600],
                [0, 0, 0, 0],
                50_000,
            ),
            (
                (JAN + 9, 0, 0),
                8,
                [DECLINED, 2, 0, 0, 0, 777_600],
                [0, 0, 0, 0],
                50_000,
            ),
            (
                (JAN + 9, 0, 0),
                9,
                [PENDING, 0, 0, 0, 0, 0],
                [0, 0, 0, 0],
                50_000,
            ),
            (
                (JAN + 9, 1, 0),
                7,
                [EXPIRED, 1, 0, 0, 0, 777_600],
                [0, 40_000, 0, 0],
                10_000,
            ),
            (
                (JAN + 9, 1, 0),
                8,
                [DECLINED, 2, 0, 0, 0, 777_600],
                [0, 40_000, 0, 0],
                10_000,
            ),
            (
                (JAN + 9, 1, 0),
                9,
                [OPEN, 1, 40_000, 0, 0, 781_200],
                [0, 40_000, 0, 0],
                10_000,
            ),
        ],
        ..ANY
    },
    // a late clearing after the released credit was spent
    Example {
        name: "L12",
        records: &[
            ((JAN + 1, 9, 30), Request, 7, 30_000, Emitted),
            ((JAN + 9, 0, 30), Request, 8, 40_000, Emitted),
            ((JAN + 9, 12, 30), Clearing, 8, 40_000, Dropped),
            ((JAN + 10, 8, 30), Clearing, 7, 30_000, Dropped),
        ],
        views: &[
            (
                (JAN + 9, 13, 0),
                7,
                [EXPIRED, 1, 0, 0, 0, 777_600],
                [40_000, 0, 40_000, 1],
                10_000,
            ),
            (
                (JAN + 9, 13, 0),
                8,
                [CLEARED, 1, 0, 40_000, 0, 824_400],
                [40_000, 0, 40_000, 1],
                10_000,
            ),
            (
                (JAN + 10, 9, 0),
                7,
                [EXPIRED, 1, 0, 30_000, 4, 896_400],
                [70_000, 0, 70_000, 2],
                -20_000,
            ),
            (
                (JAN + 10, 9, 0),
                8,
                [CLEARED, 1, 0, 40_000, 0, 824_400],
                [70_000, 0, 70_000, 2],
                -20_000,
            ),
        ],
        ..ANY
    },
    // the record leg a window late
    Example {
        name: "L13",
        records: &[
            ((JAN + 1, 22, 30), DecideAlone, 7, 30_000, Emitted),
            ((JAN + 2, 0, 10), RecordAlone, 7, 30_000, Dropped),
        ],
        views: &[
            (
                (JAN + 1, 23, 0),
                7,
                [PENDING, 1, 0, 0, 0, 0],
                [0, 0, 0, 0],
                50_000,
            ),
            (
                (JAN + 2, 1, 0),
                7,
                [OPEN, 1, 30_000, 0, 0, 176_400],
                [0, 30_000, 0, 0],
                20_000,
            ),
            (
                (JAN + 9, 0, 0),
                7,
                [OPEN, 1, 30_000, 0, 0, 176_400],
                [0, 30_000, 0, 0],
                20_000,
            ),
            (
                (JAN + 10, 0, 0),
                7,
                [EXPIRED, 1, 0, 0, 0, 864_000],
                [0, 0, 0, 0],
                50_000,
            ),
        ],
        recon_breaks: 1,
        ..ANY
    },
    // a declined request does not expire
    Example {
        name: "L14",
        records: &[((JAN + 1, 9, 30), Request, 7, 60_000, Dropped)],
        views: &[
            (
                (JAN + 1, 10, 0),
                7,
                [DECLINED, 2, 0, 0, 0, 122_400],
                [0, 0, 0, 0],
                50_000,
            ),
            (
                (JAN + 9, 0, 0),
                7,
                [DECLINED, 2, 0, 0, 0, 122_400],
                [0, 0, 0, 0],
                50_000,
            ),
            (
                (JAN + 20, 0, 0),
                7,
                [DECLINED, 2, 0, 0, 0, 122_400],
                [0, 0, 0, 0],
                50_000,
            ),
        ],
        ..ANY
    },
    // a decision whose record leg never comes
    Example {
        name: "L15",
        records: &[((JAN + 1, 9, 30), DecideAlone, 7, 30_000, Emitted)],
        views: &[
            (
                (JAN + 1, 10, 0),
                7,
                [PENDING, 1, 0, 0, 0, 0],
                [0, 0, 0, 0],
                50_000,
            ),
            (
                (JAN + 9, 0, 0),
                7,
                [PENDING, 1, 0, 0, 0, 0],
                [0, 0, 0, 0],
                50_000,
            ),
            (
                (JAN + 20, 0, 0),
                7,
                [PENDING, 1, 0, 0, 0, 0],
                [0, 0, 0, 0],
                50_000,
            ),
        ],
        recon_breaks: 1,
        ..ANY
    },
    // expiry in the step that closes the cycle
    Example {
        name: "L16",
        cycle_day: 8,
        statements: &[(5, [0, 0, 0, 0, 0, 0, 0], [21_191, 21_192, 21_217], 0)],
        records: &[((JAN + 1, 9, 30), Request, 7, 30_000, Emitted)],
        views: &[(
            (JAN + 9, 0, 0),
            7,
            [EXPIRED, 1, 0, 0, 0, 777_600],
            [0, 0, 0, 0],
            50_000,
        )],
        ..ANY
    },
    // a late clearing on the statement
    Example {
        name: "L17",
        statements: &[(
            5,
            [0, 30_000, 1, 0, 30_000, 2_500, 0],
            [21_211, 21_212, 21_237],
            0,
        )],
        records: &[
            ((JAN + 1, 9, 30), Request, 7, 30_000, Emitted),
            ((JAN + 9, 0, 30), Clearing, 7, 30_000, Dropped),
        ],
        views: &[(
            (JAN + 29, 0, 0),
            7,
            [EXPIRED, 1, 0, 30_000, 4, 781_200],
            [30_000, 0, 0, 0],
            20_000,
        )],
        ..ANY
    },
    // a term that spans 29 February
    Example {
        name: "L18",
        world: World {
            start_day: 21_215,
            ..TWO_MONTHS
        },
        records: &[((FEB + 22, 9, 30), Request, 9, 30_000, Emitted)],
        views: &[
            (
                (FEB + 22, 10, 0),
                9,
                [OPEN, 1, 30_000, 0, 0, 1_936_800],
                [0, 30_000, 0, 0],
                20_000,
            ),
            (
                (FEB + 29, 0, 0),
                9,
                [OPEN, 1, 30_000, 0, 0, 1_936_800],
                [0, 30_000, 0, 0],
                20_000,
            ),
            (
                (MAR + 1, 0, 0),
                9,
                [EXPIRED, 1, 0, 0, 0, 2_592_000],
                [0, 0, 0, 0],
                50_000,
            ),
        ],
        ..ANY
    },
    // a term that spans the end of the year
    Example {
        name: "L19",
        world: World {
            start_day: 21_519,
            days: 62,
            ..TWO_MONTHS
        },
        records: &[((DEC + 24, 23, 30), Request, 9, 30_000, Emitted)],
        views: &[
            (
                (DEC + 25, 0, 0),
                9,
                [OPEN, 1, 30_000, 0, 0, 2_160_000],
                [0, 30_000, 0, 0],
                20_000,
            ),
            (
                (DEC + 31, 0, 0),
                9,
                [OPEN, 1, 30_000, 0, 0, 2_160_000],
                [0, 30_000, 0, 0],
                20_000,
            ),
            (
                (JAN_2029 + 1, 0, 0),
                9,
                [EXPIRED, 1, 0, 0, 0, 2_764_800],
                [0, 0, 0, 0],
                50_000,
            ),
        ],
        ..ANY
    },
    // the shortest term
    Example {
        name: "L20",
        hold_days: 1,
        records: &[((JAN + 1, 9, 30), Request, 7, 30_000, Emitted)],
        views: &[
            (
                (JAN + 2, 0, 0),
                7,
                [OPEN, 1, 30_000, 0, 0, 122_400],
                [0, 30_000, 0, 0],
                20_000,
            ),
            (
                (JAN + 3, 0, 0),
                7,
                [EXPIRED, 1, 0, 0, 0, 259_200],
                [0, 0, 0, 0],
                50_000,
            ),
        ],
        ..ANY
    },
    // the same stream under version 3
    Example {
        name: "L21",
        rules_version: 3,
        records: &[((JAN + 1, 9, 30), Request, 7, 30_000, Emitted)],
        views: &[
            (
                (JAN + 9, 0, 0),
                7,
                [OPEN, 1, 30_000, 0, 0, 122_400],
                [0, 30_000, 0, 0],
                20_000,
            ),
            (
                (JAN + 31, 0, 0),
                7,
                [OPEN, 1, 30_000, 0, 0, 122_400],
                [0, 30_000, 0, 0],
                20_000,
            ),
        ],
        ..ANY
    },
    // the confirming step is not on a full second
    Example {
        name: "L22",
        ticks: Late((JAN + 2, 0, 0), 900_000_000),
        records: &[((JAN + 1, 23, 30), Request, 7, 30_000, Emitted)],
        views: &[
            (
                (JAN + 2, 0, 0),
                7,
                [OPEN, 1, 30_000, 0, 0, 172_800],
                [0, 30_000, 0, 0],
                20_000,
            ),
            (
                (JAN + 9, 0, 0),
                7,
                [EXPIRED, 1, 0, 0, 0, 777_600],
                [0, 0, 0, 0],
                50_000,
            ),
        ],
        ..ANY
    },
    // no TICK for days after the request
    Example {
        name: "L23",
        ticks: Without((JAN + 1, 9, 0), (JAN + 5, 5, 0)),
        records: &[((JAN + 1, 9, 30), Request, 7, 30_000, Emitted)],
        views: &[
            (
                (JAN + 5, 5, 0),
                7,
                [OPEN, 1, 30_000, 0, 0, 450_000],
                [0, 30_000, 0, 0],
                20_000,
            ),
            (
                (JAN + 9, 0, 0),
                7,
                [OPEN, 1, 30_000, 0, 0, 450_000],
                [0, 30_000, 0, 0],
                20_000,
            ),
            (
                (JAN + 12, 0, 0),
                7,
                [OPEN, 1, 30_000, 0, 0, 450_000],
                [0, 30_000, 0, 0],
                20_000,
            ),
            (
                (JAN + 13, 0, 0),
                7,
                [EXPIRED, 1, 0, 0, 0, 1_123_200],
                [0, 0, 0, 0],
                50_000,
            ),
        ],
        ..ANY
    },
    // expiry at the last TICK of the range
    Example {
        name: "L24",
        records: &[((JAN + 24, 9, 30), Request, 7, 30_000, Emitted)],
        views: &[
            (
                (JAN + 31, 0, 0),
                7,
                [OPEN, 1, 30_000, 0, 0, 2_109_600],
                [0, 30_000, 0, 0],
                20_000,
            ),
            (
                (FEB + 1, 0, 0),
                7,
                [EXPIRED, 1, 0, 0, 0, 2_764_800],
                [0, 0, 0, 0],
                50_000,
            ),
        ],
        ..ANY
    },
    // the expiry on the day the clearing arrives
    Example {
        name: "L25",
        records: &[
            ((JAN + 1, 9, 30), Request, 7, 10_000, Emitted),
            ((JAN + 1, 9, 40), Request, 8, 20_000, Emitted),
            ((JAN + 8, 10, 30), Clearing, 7, 10_000, Dropped),
            ((JAN + 9, 0, 0), Clearing, 8, 20_000, Dropped),
        ],
        views: &[
            (
                (JAN + 8, 10, 0),
                7,
                [OPEN, 1, 10_000, 0, 0, 122_400],
                [0, 30_000, 0, 0],
                20_000,
            ),
            (
                (JAN + 8, 10, 0),
                8,
                [OPEN, 1, 20_000, 0, 0, 122_400],
                [0, 30_000, 0, 0],
                20_000,
            ),
            (
                (JAN + 8, 11, 0),
                7,
                [CLEARED, 1, 0, 10_000, 0, 730_800],
                [10_000, 20_000, 10_000, 1],
                20_000,
            ),
            (
                (JAN + 8, 11, 0),
                8,
                [OPEN, 1, 20_000, 0, 0, 122_400],
                [10_000, 20_000, 10_000, 1],
                20_000,
            ),
            (
                (JAN + 9, 0, 0),
                8,
                [EXPIRED, 1, 0, 0, 0, 777_600],
                [10_000, 0, 10_000, 1],
                40_000,
            ),
            (
                (JAN + 9, 1, 0),
                8,
                [EXPIRED, 1, 0, 20_000, 4, 781_200],
                [30_000, 0, 30_000, 2],
                20_000,
            ),
        ],
        ..ANY
    },
    // a restart between the approval and the expiry
    Example {
        name: "L26",
        records: &[
            ((JAN + 1, 9, 30), Request, 7, 10_000, Emitted),
            ((JAN + 5, 9, 30), Request, 8, 20_000, Emitted),
        ],
        views: &[
            (
                (JAN + 5, 0, 0),
                7,
                [OPEN, 1, 10_000, 0, 0, 122_400],
                [0, 10_000, 0, 0],
                40_000,
            ),
            (
                (JAN + 5, 10, 0),
                7,
                [OPEN, 1, 10_000, 0, 0, 122_400],
                [0, 30_000, 0, 0],
                20_000,
            ),
            (
                (JAN + 5, 10, 0),
                8,
                [OPEN, 1, 20_000, 0, 0, 468_000],
                [0, 30_000, 0, 0],
                20_000,
            ),
            (
                (JAN + 9, 0, 0),
                7,
                [EXPIRED, 1, 0, 0, 0, 777_600],
                [0, 20_000, 0, 0],
                30_000,
            ),
            (
                (JAN + 9, 0, 0),
                8,
                [OPEN, 1, 20_000, 0, 0, 468_000],
                [0, 20_000, 0, 0],
                30_000,
            ),
            (
                (JAN + 13, 0, 0),
                7,
                [EXPIRED, 1, 0, 0, 0, 777_600],
                [0, 0, 0, 0],
                50_000,
            ),
            (
                (JAN + 13, 0, 0),
                8,
                [EXPIRED, 1, 0, 0, 0, 1_123_200],
                [0, 0, 0, 0],
                50_000,
            ),
        ],
        ..ANY
    },
    // a late clearing above the credit limit
    Example {
        name: "L27",
        records: &[
            ((JAN + 1, 9, 30), Request, 7, 30_000, Emitted),
            ((JAN + 9, 0, 30), Clearing, 7, 60_000, Dropped),
            ((JAN + 9, 2, 30), Request, 8, 100, Dropped),
        ],
        views: &[
            (
                (JAN + 9, 1, 0),
                7,
                [EXPIRED, 1, 0, 60_000, 6, 781_200],
                [60_000, 0, 60_000, 1],
                -10_000,
            ),
            (
                (JAN + 9, 3, 0),
                7,
                [EXPIRED, 1, 0, 60_000, 6, 781_200],
                [60_000, 0, 60_000, 1],
                -10_000,
            ),
            (
                (JAN + 9, 3, 0),
                8,
                [DECLINED, 2, 0, 0, 0, 788_400],
                [60_000, 0, 60_000, 1],
                -10_000,
            ),
        ],
        ..ANY
    },
    // an expiry and a late fee in one step
    Example {
        name: "L28",
        world: TWO_MONTHS,
        cycle_day: 5,
        statements: &[
            (
                5,
                [0, 20_000, 1, 0, 20_000, 2_500, 0],
                [21_188, 21_189, 21_211],
                0,
            ),
            (
                6,
                [20_000, 10_000, 1, 0, 32_500, 2_825, 2_500],
                [21_219, 21_220, 21_242],
                1,
            ),
        ],
        records: &[
            ((JAN + 1, 9, 30), Request, 9, 20_000, Emitted),
            ((JAN + 2, 12, 30), Clearing, 9, 20_000, Dropped),
            ((JAN + 21, 9, 30), Request, 10, 10_000, Emitted),
            ((FEB + 2, 12, 30), Clearing, 10, 10_000, Dropped),
        ],
        views: &[
            (
                (JAN + 6, 0, 0),
                9,
                [CLEARED, 1, 0, 20_000, 0, 219_600],
                [20_000, 0, 0, 0],
                30_000,
            ),
            (
                (JAN + 28, 0, 0),
                10,
                [OPEN, 1, 10_000, 0, 0, 1_850_400],
                [20_000, 10_000, 0, 0],
                20_000,
            ),
            (
                (JAN + 29, 0, 0),
                10,
                [EXPIRED, 1, 0, 0, 0, 2_505_600],
                [22_500, 0, 0, 0],
                27_500,
            ),
            (
                (FEB + 2, 13, 0),
                10,
                [EXPIRED, 1, 0, 10_000, 4, 2_898_000],
                [32_500, 0, 10_000, 1],
                17_500,
            ),
            (
                (FEB + 29, 0, 0),
                10,
                [EXPIRED, 1, 0, 10_000, 4, 2_898_000],
                [35_325, 0, 0, 0],
                14_675,
            ),
        ],
        ..ANY
    },
    // the longest term in a short run
    Example {
        name: "L29",
        hold_days: 3_660,
        records: &[((JAN + 1, 9, 30), Request, 7, 30_000, Emitted)],
        views: &[
            (
                (JAN + 9, 0, 0),
                7,
                [OPEN, 1, 30_000, 0, 0, 122_400],
                [0, 30_000, 0, 0],
                20_000,
            ),
            (
                (FEB + 1, 0, 0),
                7,
                [OPEN, 1, 30_000, 0, 0, 122_400],
                [0, 30_000, 0, 0],
                20_000,
            ),
        ],
        ..ANY
    },
    // the longest term to its end
    Example {
        name: "L30",
        hold_days: 3_660,
        world: World {
            days: 3_660,
            statements: 121,
            ..EXAMPLE
        },
        ticks: Only(&[(JAN + 1, 0, 0), (JAN_2038 + 7, 0, 0), (JAN_2038 + 8, 0, 0)]),
        records: &[((JAN, 23, 30), Request, 247, 30_000, Emitted)],
        views: &[
            (
                (JAN + 1, 0, 0),
                247,
                [OPEN, 1, 30_000, 0, 0, 86_400],
                [0, 30_000, 0, 0],
                20_000,
            ),
            (
                (JAN_2038 + 7, 0, 0),
                247,
                [OPEN, 1, 30_000, 0, 0, 86_400],
                [0, 30_000, 0, 0],
                20_000,
            ),
            (
                (JAN_2038 + 8, 0, 0),
                247,
                [EXPIRED, 1, 0, 0, 0, 316_310_400],
                [0, 0, 0, 0],
                50_000,
            ),
        ],
        ..ANY
    },
    // the step that closes a day stands at noon
    Example {
        name: "L31",
        ticks: Without((JAN + 8, 23, 0), (JAN + 9, 12, 0)),
        barrier_at: Some((JAN + 9, 12, 0)),
        records: &[
            ((JAN + 2, 9, 30), Request, 7, 30_000, Emitted),
            ((JAN + 2, 9, 40), Request, 8, 10_000, Emitted),
        ],
        views: &[
            (
                (JAN + 2, 10, 0),
                7,
                [OPEN, 1, 30_000, 0, 0, 208_800],
                [0, 40_000, 0, 0],
                10_000,
            ),
            (
                (JAN + 2, 10, 0),
                8,
                [OPEN, 1, 10_000, 0, 0, 208_800],
                [0, 40_000, 0, 0],
                10_000,
            ),
            (
                (JAN + 8, 23, 0),
                7,
                [OPEN, 1, 30_000, 0, 0, 208_800],
                [0, 40_000, 0, 0],
                10_000,
            ),
            (
                (JAN + 8, 23, 0),
                8,
                [OPEN, 1, 10_000, 0, 0, 208_800],
                [0, 40_000, 0, 0],
                10_000,
            ),
            (
                (JAN + 9, 12, 0),
                7,
                [EXPIRED, 1, 0, 0, 0, 820_800],
                [0, 0, 0, 0],
                50_000,
            ),
            (
                (JAN + 9, 12, 0),
                8,
                [EXPIRED, 1, 0, 0, 0, 820_800],
                [0, 0, 0, 0],
                50_000,
            ),
        ],
        ..ANY
    },
    // the later request number ends first
    Example {
        name: "L32",
        records: &[
            ((JAN + 1, 9, 30), DecideAlone, 7, 10_000, Emitted),
            ((JAN + 1, 9, 40), Request, 8, 20_000, Emitted),
            ((JAN + 3, 9, 30), RecordAlone, 7, 10_000, Dropped),
        ],
        views: &[
            (
                (JAN + 1, 10, 0),
                7,
                [PENDING, 1, 0, 0, 0, 0],
                [0, 20_000, 0, 0],
                30_000,
            ),
            (
                (JAN + 1, 10, 0),
                8,
                [OPEN, 1, 20_000, 0, 0, 122_400],
                [0, 20_000, 0, 0],
                30_000,
            ),
            (
                (JAN + 3, 10, 0),
                7,
                [OPEN, 1, 10_000, 0, 0, 295_200],
                [0, 30_000, 0, 0],
                20_000,
            ),
            (
                (JAN + 9, 0, 0),
                7,
                [OPEN, 1, 10_000, 0, 0, 295_200],
                [0, 10_000, 0, 0],
                40_000,
            ),
            (
                (JAN + 9, 0, 0),
                8,
                [EXPIRED, 1, 0, 0, 0, 777_600],
                [0, 10_000, 0, 0],
                40_000,
            ),
            (
                (JAN + 10, 0, 0),
                7,
                [OPEN, 1, 10_000, 0, 0, 295_200],
                [0, 10_000, 0, 0],
                40_000,
            ),
            (
                (JAN + 11, 0, 0),
                7,
                [EXPIRED, 1, 0, 0, 0, 950_400],
                [0, 0, 0, 0],
                50_000,
            ),
        ],
        recon_breaks: 1,
        ..ANY
    },
    // no new record
    Example {
        name: "X1",
        records: &[
            ((JAN + 1, 9, 30), Request, 7, 30_000, Emitted),
            ((JAN + 2, 12, 10), ClearingOfKind6, 7, 30_000, Rejected),
            ((JAN + 2, 12, 20), ClearingWithByte16, 7, 12_000, Rejected),
        ],
        views: &[(
            (JAN + 2, 13, 0),
            7,
            [OPEN, 1, 30_000, 0, 0, 122_400],
            [0, 30_000, 0, 0],
            20_000,
        )],
        ..ANY
    },
];

impl Example {
    fn ticks(&self) -> Vec<u64> {
        let hours = (0..=u64::from(self.world.days) * 24).map(|h| self.world.at(h * 3_600));
        match self.ticks {
            Hourly => hours.collect(),
            Without(after, before) => hours
                .filter(|&at| at <= ns(after) || at >= ns(before))
                .collect(),
            Late(late, by) => hours
                .map(|at| if at == ns(late) { at + by } else { at })
                .collect(),
            Only(these) => these.iter().map(|&at| ns(at)).collect(),
        }
    }

    /// The stream in order, each record with its outcome. A record stands after every TICK stamped at
    /// or before its own time.
    fn stream(&self) -> Vec<(Record, Outcome)> {
        let world = &self.world;
        let first_approval = world.approval(0, 0);
        let opening = open(world, 0, 50_000, self.cycle_day);
        let mut timed = vec![(world.start_ns() - 3_600 * SECOND_NS, opening, NOTHING)];
        let mut epoch = 0;
        for (k, at) in self.ticks().into_iter().enumerate() {
            timed.push((at, control(TICK, k as u64 + 1, at), NOTHING));
            let midnight = at % DAY_NS < SECOND_NS;
            if midnight || self.barrier_at.map(ns) == Some(at) {
                epoch += 1;
                let accepted = Outcome {
                    checkpoint: true,
                    ..NOTHING
                };
                timed.push((at, control(CHECKPOINT, epoch, at), accepted));
            }
        }
        for &(at, what, slot, amount, fate) in self.records {
            let at = ns(at);
            let outcome = Outcome {
                egress: fate == Emitted,
                dead_letter: (fate == Rejected).then_some(DeadLetter {
                    reason: 11,
                    op_index: 0,
                }),
                checkpoint: false,
            };
            let leg = |kind| leg_at(world, kind, 0, slot - first_approval, amount, at);
            match what {
                Request => {
                    timed.push((at, leg(DECIDE), outcome));
                    timed.push((at, leg(RECORD), NOTHING));
                }
                DecideAlone => timed.push((at, leg(DECIDE), outcome)),
                RecordAlone => timed.push((at, leg(RECORD), outcome)),
                Clearing => timed.push((at, leg(CLEARING), outcome)),
                ClearingOfKind6 => timed.push((at, with(&leg(CLEARING), 20, &[6]), outcome)),
                ClearingWithByte16 => timed.push((at, with(&leg(CLEARING), 80, &[1]), outcome)),
            }
        }
        // Stable: at one instant the TICK, its CHECKPOINT, then the records as listed.
        timed.sort_by_key(|&(at, ..)| at);
        timed
            .into_iter()
            .map(|(_, r, outcome)| (r, outcome))
            .collect()
    }

    /// The instant a view names, with the stamp of its TICK.
    fn stamp(&self, at: At) -> u64 {
        match self.ticks {
            Late(late, by) if late == at => ns(at) + by,
            _ => ns(at),
        }
    }
}

/// Runs an example and compares every value it states.
fn check(example: &Example) {
    check_at(example.rules_version, example);
}

fn check_at(rules_version: u32, example: &Example) {
    let Example { name, world, .. } = example;
    let mut model = model(world, rules_version, example.hold_days);
    let mut seen = 0;
    for (record, expected) in example.stream() {
        assert_eq!(model.push(&record), expected, "{name}");
        if record[22] != TICK {
            continue;
        }
        let table = model.slots();
        let mut stamp = [0; 8];
        stamp.copy_from_slice(&record[8..16]);
        let stamp = u64::from_le_bytes(stamp);
        for &(at, id, approval, ledger, open_to_buy) in example.views {
            if example.stamp(at) != stamp {
                continue;
            }
            seen += 1;
            let label = format!("{name}: slot {id} after the TICK of {at:?}");
            let found = slot(&table, id);
            let [state, response, flags] = [48, 49, 50].map(|byte| u32::from(found[byte]));
            let [hold, posted, settled_s] = [52, 56, 60].map(|byte| u32_at(&found, byte));
            let found = [state, response, hold, posted, flags, settled_s];
            assert_eq!(found, approval, "{label}: state to settled_s");
            let books = slot(&table, 3);
            let [balance, holds, purchases] = [0, 8, 16].map(|byte| i64_at(&books, byte));
            let found = [balance, holds, purchases, i64::from(u16_at(&books, 26))];
            assert_eq!(found, ledger, "{label}: the ledger");
            assert_eq!(i64_at(&slot(&table, 1), 8), open_to_buy, "{label}");
        }
    }
    assert_eq!(seen, example.views.len(), "{name}: every view was reached");

    let table = model.slots();
    assert_eq!(u32_at(&slot(&table, 0), 28), example.recon_breaks, "{name}");
    let cut = u16_at(&slot(&table, 3), 24);
    for (c, &(id, amounts, [closing_day, cut_day, due_day], flags)) in
        example.statements.iter().enumerate()
    {
        let [previous_balance, purchases, count, payments, new_balance, minimum_due, late_fee] =
            amounts;
        let wanted = StatementSlot {
            previous_balance,
            purchases,
            new_balance,
            closing_day,
            cut_day,
            due_day,
            purchase_count: count as u16,
            cycle_index: c as u16,
            status: 1,
            flags,
            late_fee: late_fee as u16,
            minimum_due: minimum_due as u32,
            payments,
        };
        assert_eq!(slot(&table, id), wanted.bytes(), "{name}: want {wanted:?}");
        assert!(c < usize::from(cut), "{name}: statement {c} is cut");
    }
}

/// No example has a limit, so the examples of version 4 show the same at version 5.
// @spec NC-GYM-CARD-RULES-LIMIT-002
#[test]
fn the_examples_of_version_4_hold_at_version_5() {
    let of_version_4 = EXAMPLES.iter().filter(|example| example.rules_version == 4);
    let checked = of_version_4.map(|example| check_at(5, example)).count();
    assert!(checked >= 30, "{checked}");
}

macro_rules! worked_examples {
    ($($(#[$note:meta])* $test:ident: $name:literal),* $(,)?) => {$(
        $(#[$note])*
        #[test]
        fn $test() {
            check(EXAMPLES.iter().find(|example| example.name == $name).expect("an example"));
        }
    )*};
}
worked_examples! {

    // @spec NC-GYM-CARD-RULES-LIFE-011, NC-GYM-CARD-RULES-LIFE-012, NC-GYM-CARD-RULES-LIFE-013
    // @spec NC-GYM-CARD-RULES-LIFE-014, NC-GYM-CARD-RULES-LIFE-015, NC-GYM-CARD-RULES-LIFE-016
    // @spec NC-GYM-CARD-RULES-LIFE-017, NC-GYM-CARD-RULES-LIFE-020
    l1_without_a_clearing_the_hold_ends_on_the_first_day_boundary_after_its_term: "L1",
    // @spec NC-GYM-CARD-RULES-LIFE-011, NC-GYM-CARD-RULES-LIFE-014, NC-GYM-CARD-RULES-LIFE-017
    l2_confirmed_at_midnight_it_ends_exactly_seven_days_later: "L2",
    // @spec NC-GYM-CARD-RULES-LIFE-014, NC-GYM-CARD-RULES-LIFE-017
    l3_confirmed_an_hour_after_midnight_it_lasts_a_day_longer: "L3",
    // @spec NC-GYM-CARD-RULES-LIFE-009, NC-GYM-CARD-RULES-LIFE-010, NC-GYM-CARD-RULES-LIFE-019
    l4_a_clearing_in_the_window_that_ends_with_the_expiring_step_is_in_time: "L4",
    // @spec NC-GYM-CARD-RULES-LIFE-021, NC-GYM-CARD-RULES-LIFE-022, NC-GYM-CARD-RULES-LIFE-023
    // @spec NC-GYM-CARD-RULES-LIFE-024
    l5_a_clearing_in_the_first_window_after_the_expiry_is_posted_and_marked: "L5",
    // @spec NC-GYM-CARD-RULES-LIFE-009, NC-GYM-CARD-RULES-LIFE-019
    l6_a_second_clearing_after_the_day_boundary_does_nothing: "L6",
    // @spec NC-GYM-CARD-RULES-LIFE-023
    l7_a_late_clearing_above_the_approved_amount_has_both_flags: "L7",
    // @spec NC-GYM-CARD-RULES-LIFE-021, NC-GYM-CARD-RULES-LIFE-023
    l8_a_late_clearing_below_the_approved_amount_is_posted_as_it_is: "L8",
    // @spec NC-GYM-CARD-RULES-LIFE-009, NC-GYM-CARD-RULES-LIFE-010
    l9_a_step_after_missing_ticks_posts_the_clearing_first: "L9",
    // @spec NC-GYM-CARD-RULES-LIFE-014
    l10_an_expiry_after_missing_ticks_carries_the_second_of_its_step: "L10",
    // @spec NC-GYM-CARD-RULES-LIFE-012, NC-GYM-CARD-RULES-LIFE-020, NC-GYM-CARD-RULES-LIFE-019
    l11_a_request_that_needs_the_held_credit_is_declined_before_and_approved_after: "L11",
    // @spec NC-GYM-CARD-RULES-LIFE-021, NC-GYM-CARD-RULES-LIFE-024
    l12_a_late_clearing_after_the_credit_was_spent_takes_open_to_buy_below_0: "L12",
    // @spec NC-GYM-CARD-RULES-LIFE-014, NC-GYM-CARD-RULES-LIFE-017
    l13_a_record_leg_a_window_late_starts_the_term_late: "L13",
    // @spec NC-GYM-CARD-RULES-LIFE-019, NC-GYM-CARD-RULES-LIFE-025
    l14_a_declined_request_does_not_expire: "L14",
    // @spec NC-GYM-CARD-RULES-LIFE-019
    l15_a_decision_without_its_record_leg_does_not_expire: "L15",
    // @spec NC-GYM-CARD-RULES-LIFE-015
    l16_an_expiry_leaves_no_trace_on_the_statement_cut_by_its_step: "L16",
    // @spec NC-GYM-CARD-RULES-LIFE-021, NC-GYM-CARD-RULES-LIFE-022
    l17_a_late_clearing_is_a_purchase_of_the_cycle_that_posts_it: "L17",
    // @spec NC-GYM-CARD-RULES-LIFE-011
    l18_a_term_spans_the_29th_of_february: "L18",
    // @spec NC-GYM-CARD-RULES-LIFE-011
    l19_a_term_spans_the_end_of_the_year: "L19",
    // @spec NC-GYM-CARD-RULES-LIFE-002, NC-GYM-CARD-RULES-LIFE-011, NC-GYM-CARD-RULES-LIFE-018
    l20_the_shortest_term_is_one_day: "L20",
    // @spec NC-GYM-CARD-RULES-LIFE-005
    l21_at_version_3_the_hold_stays: "L21",
    // @spec NC-GYM-CARD-RULES-LIFE-011
    l22_the_term_is_counted_on_truncated_seconds: "L22",
    // @spec NC-GYM-CARD-RULES-LIFE-017, NC-GYM-CARD-RULES-LIFE-018
    l23_the_term_runs_from_a_late_confirming_step: "L23",
    // @spec NC-GYM-CARD-RULES-LIFE-011
    l24_the_tick_at_the_end_of_the_range_expires: "L24",
    // @spec NC-GYM-CARD-RULES-LIFE-016, NC-GYM-CARD-RULES-LIFE-023
    l25_a_term_that_is_over_waits_for_a_step_that_closes_a_day: "L25",
    // @spec NC-GYM-CARD-RULES-LIFE-011, NC-GYM-CARD-RULES-LIFE-017
    l26_two_terms_of_one_account_end_on_their_own_days: "L26",
    // @spec NC-GYM-CARD-RULES-LIFE-021, NC-GYM-CARD-RULES-LIFE-023
    l27_a_late_clearing_above_the_limit_is_posted_in_full: "L27",
    // @spec NC-GYM-CARD-RULES-LIFE-009, NC-GYM-CARD-RULES-LIFE-020, NC-GYM-CARD-RULES-LIFE-021
    l28_an_expiry_and_a_late_fee_come_in_one_step: "L28",
    // @spec NC-GYM-CARD-RULES-LIFE-002, NC-GYM-CARD-RULES-LIFE-017
    l29_the_longest_term_outlasts_a_short_run: "L29",
    // @spec NC-GYM-CARD-RULES-LIFE-002, NC-GYM-CARD-RULES-LIFE-011, NC-GYM-CARD-RULES-LIFE-017
    l30_the_longest_term_ends_with_the_longest_range: "L30",
    // @spec NC-GYM-CARD-RULES-LIFE-011, NC-GYM-CARD-RULES-LIFE-014
    l31_a_step_at_noon_ends_every_term_that_is_over_at_its_own_second: "L31",
    // @spec NC-GYM-CARD-RULES-LIFE-011, NC-GYM-CARD-RULES-LIFE-017
    l32_the_later_request_number_ends_first: "L32",
    // @spec NC-GYM-CARD-RULES-WIRE-070, NC-GYM-CARD-RULES-WIRE-082
    x1_version_4_knows_no_new_record: "X1",
}

// @spec NC-GYM-CARD-RULES-LIFE-006
#[test]
fn l29_ends_after_every_record_with_the_table_of_l21() {
    let find = |name| {
        EXAMPLES
            .iter()
            .find(|example| example.name == name)
            .unwrap()
    };
    let [short, long] = [find("L21"), find("L29")];
    let world = &short.world;
    let mut models = [short, long].map(|e| model(world, e.rules_version, e.hold_days));
    let streams = [short, long].map(Example::stream);
    assert_eq!(streams[0], streams[1]);
    for (record, outcome) in &streams[0] {
        for model in &mut models {
            assert_eq!(model.push(record), *outcome);
        }
        assert!(models[0].slots() == models[1].slots());
    }
}

// ---- the run parameter ----------------------------------------------------------------------------

/// The parameters of §2.1 that occur as whole words in the message of a refusal.
fn named_in_refusal(refused: Params) -> Vec<&'static str> {
    let message = Model::new(&refused)
        .err()
        .unwrap_or_else(|| panic!("accepted {refused:?}"));
    let words: Vec<&str> = message
        .split(|c: char| !(c.is_ascii_alphanumeric() || c == '_'))
        .collect();
    [
        "A",
        "START_DAY",
        "DAYS",
        "N",
        "I",
        "rules_version",
        "RUN_TAG",
        "LATE_FEE_FIRST",
        "LATE_FEE_REPEAT",
        "HOLD_DAYS",
    ]
    .into_iter()
    .filter(|name| words.contains(name))
    .collect()
}

// @spec NC-GYM-CARD-RULES-LIFE-001, NC-GYM-CARD-RULES-LIFE-002, NC-GYM-CARD-RULES-LIFE-005
// @spec NC-GYM-CARD-RULES-WIRE-124
#[test]
fn x2_run_parameters_at_their_bounds() {
    for (rules_version, hold_days, refused_for) in [
        (4, 0, Some("HOLD_DAYS")),
        (4, 1, None),
        (4, 3_660, None),
        (4, 3_661, Some("HOLD_DAYS")),
        (3, 0, None),
        (1, 3_661, None),
        (5, 0, Some("HOLD_DAYS")),
        (5, 7, None),
        (6, 7, Some("rules_version")),
    ] {
        let row = params(&EXAMPLE, rules_version, hold_days);
        match refused_for {
            Some(name) => assert_eq!(named_in_refusal(row), [name], "{row:?}"),
            None => assert!(Model::new(&row).is_ok(), "{row:?}"),
        }
    }
}

// @spec NC-GYM-CARD-RULES-LIFE-002, NC-GYM-CARD-PROOF-206
#[test]
fn version_4_is_accepted_with_every_term_from_1_to_3_660_days_and_starts_from_an_empty_table() {
    for hold_days in 1..=3_660 {
        assert!(Model::new(&params(&EXAMPLE, 4, hold_days)).is_ok());
    }
    for world in [SMALL, EXAMPLE, TWO_MONTHS, SLICE] {
        for fees in [[0, 0], [0, 65_535], [65_535, 0], [4_100, 3_000]] {
            for hold_days in [1, 7, 3_660] {
                let model = Model::new(&Params {
                    late_fee_first: fees[0],
                    late_fee_repeat: fees[1],
                    ..params(&world, 4, hold_days)
                })
                .expect("accepted parameters");
                assert_eq!(model.slot_count(), u64::from(world.slot_count()));
                assert!(model.slots().iter().all(|&byte| byte == 0));
            }
        }
    }
}

// @spec NC-GYM-CARD-RULES-LIFE-001, NC-GYM-CARD-PROOF-1205, NC-GYM-CARD-RULES-WIRE-009
#[test]
fn at_version_4_a_term_outside_1_to_3_660_days_is_refused_by_name() {
    // 65,543 is 7 in sixteen bits, 263 in eight.
    for hold_days in [0, 3_661, 65_543, 86_400, 604_800, 1 << 31, u32::MAX] {
        for world in [SMALL, EXAMPLE, SLICE] {
            // Neither amount is above 65,535.
            for fees in [[0, 0], [3_000, 4_100], [65_535, 65_535]] {
                let refused = Params {
                    late_fee_first: fees[0],
                    late_fee_repeat: fees[1],
                    ..params(&world, 4, hold_days)
                };
                assert_eq!(named_in_refusal(refused), ["HOLD_DAYS"], "{refused:?}");
            }
        }
    }
}

// @spec NC-GYM-CARD-PROOF-1065, NC-GYM-CARD-RULES-WIRE-141, NC-GYM-CARD-RULES-WIRE-142
#[test]
fn from_version_4_on_an_amount_above_65_535_is_named_whether_the_term_is_good_or_bad() {
    // 65,536 is 0 in sixteen bits.
    for (rules_version, hold_days) in [4, 5]
        .into_iter()
        .flat_map(|version| [7, 0, 3_661, u32::MAX].map(|days| (version, days)))
    {
        for amount in [65_536, u32::MAX] {
            for (first, repeat, name) in [
                (amount, 4_100, "LATE_FEE_FIRST"),
                (3_000, amount, "LATE_FEE_REPEAT"),
                (amount, amount, "LATE_FEE_FIRST"),
            ] {
                let refused = Params {
                    late_fee_first: first,
                    late_fee_repeat: repeat,
                    ..params(&SMALL, rules_version, hold_days)
                };
                assert_eq!(named_in_refusal(refused), [name], "{refused:?}");
            }
        }
    }
}

// @spec NC-GYM-CARD-PROOF-597
#[test]
fn an_unknown_rules_version_is_named_before_a_bad_amount_and_a_bad_term() {
    // 260 is 4 in eight bits, 65,540 in sixteen.
    for rules_version in [0, 6, 260, 65_540, u32::MAX] {
        for hold_days in [7, 0, 3_661, u32::MAX] {
            for amount in [3_000, 65_536] {
                let refused = Params {
                    late_fee_first: amount,
                    ..params(&SMALL, rules_version, hold_days)
                };
                assert_eq!(named_in_refusal(refused), ["rules_version"], "{refused:?}");
            }
        }
    }
}

// @spec NC-GYM-CARD-RULES-WIRE-009, NC-GYM-CARD-RULES-WIRE-124, NC-GYM-CARD-PROOF-207
#[test]
fn at_version_4_every_other_parameter_is_judged_as_at_version_3() {
    let good = params(&SMALL, 4, 7);
    let with = |change: fn(&mut Params)| {
        let mut bad = good;
        change(&mut bad);
        named_in_refusal(bad)
    };
    assert_eq!(with(|p| p.accounts = 0), ["A"]);
    assert_eq!(with(|p| p.start_day = 60_001), ["START_DAY"]);
    assert_eq!(with(|p| p.days = 3_661), ["DAYS"]);
    assert_eq!(with(|p| p.approvals = 65_536), ["N"]);
    assert_eq!(with(|p| p.issuers = 0), ["I"]);
    assert_eq!(with(|p| p.run_tag = 0), ["RUN_TAG"]);
    assert_eq!(with(|p| p.accounts = u32::MAX), ["A", "N"]);
    // Of several the first in the order of the rules is named, and the size of the table comes last.
    let with_no_term = |change: fn(&mut Params)| {
        let mut bad = params(&SMALL, 4, 0);
        change(&mut bad);
        named_in_refusal(bad)
    };
    assert_eq!(with_no_term(|p| p.run_tag = 0), ["RUN_TAG"]);
    assert_eq!(with_no_term(|p| p.accounts = u32::MAX), ["HOLD_DAYS"]);
}

// @spec NC-GYM-CARD-RULES-LIFE-005, NC-GYM-CARD-PROOF-1206
#[test]
fn at_versions_1_to_3_the_term_changes_nothing_whatever_it_holds() {
    for example in &EXAMPLES {
        let world = &example.world;
        for rules_version in [1, 2, 3] {
            let mut models =
                [7, 0, 1, 3_660, 3_661, u32::MAX].map(|days| model(world, rules_version, days));
            for (record, _) in example.stream() {
                let [first, others @ ..] = &mut models;
                let outcome = first.push(&record);
                let table = (record[22] == TICK).then(|| first.slots());
                for other in others {
                    assert_eq!(other.push(&record), outcome, "{}", example.name);
                    if let Some(table) = &table {
                        assert!(other.slots() == *table, "{}", example.name);
                    }
                }
            }
            let table = models[0].slots();
            for n in 0..world.approvals {
                let approval = slot(&table, world.approval(0, n));
                assert!(approval[48] <= 3 && approval[50] <= 3, "{}", example.name);
            }
        }
    }
}
