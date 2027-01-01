// lane: a6-oracle
//! Rules version 3 seen through the oracle's public interface: the worked cases F0 to F22 of
//! `rules-design.md` §10.3 with their numbers written out, the two fee amounts as run parameters
//! (§2.1), a payment at version 3 (§3.4, §5.6), and version 3 beside version 2 on pseudo-random years
//! (§1). The rule itself, on hand-built tables, is tested in `src/settle/tests/late_fee.rs`.

mod support;

use nc_gym_card_oracle::{DeadLetter, LastStatement, Model, Outcome, Params};
use support::*;

const NOTHING: Outcome = Outcome {
    egress: false,
    dead_letter: None,
    checkpoint: false,
};
const EMITTED: Outcome = Outcome {
    egress: true,
    ..NOTHING
};
const BARRIER: Outcome = Outcome {
    checkpoint: true,
    ..NOTHING
};

fn dead(reason: u16, op_index: u8) -> Outcome {
    Outcome {
        dead_letter: Some(DeadLetter { reason, op_index }),
        ..NOTHING
    }
}

/// `LATE_FEE_FIRST` and `LATE_FEE_REPEAT` of every worked case but F14, F20 and F22.
const FEES: [u32; 2] = [3_000, 4_100];

fn params(world: &World, rules_version: u32, fees: [u32; 2]) -> Params {
    Params {
        accounts: world.accounts,
        start_day: world.start_day,
        days: world.days,
        approvals: world.approvals,
        issuers: world.issuers,
        rules_version,
        run_tag: 0xFEED_0000_0000_0003,
        late_fee_first: fees[0],
        late_fee_repeat: fees[1],
        hold_days: 7,
    }
}

fn model(world: &World, rules_version: u32, fees: [u32; 2]) -> Model {
    Model::new(&params(world, rules_version, fees)).expect("accepted parameters")
}

// ---- the streams of the worked cases --------------------------------------------------------------

/// January and February 2028: account 0 has LEDGER slot 3, STATEMENT 5 and 6, its first APPROVAL is 9.
const TWO_MONTHS: World = PAYMENT_EXAMPLE;
/// January to March 2028.
const THREE_MONTHS: World = World {
    days: 91,
    statements: 3,
    ..EXAMPLE
};
/// January to September 2028.
const NINE_MONTHS: World = World {
    days: 274,
    statements: 9,
    ..EXAMPLE
};
/// October 2028 to January 2029.
const TURN_OF_THE_YEAR: World = World {
    start_day: 21_458,
    days: 123,
    statements: 4,
    ..EXAMPLE
};

/// One case of §10.3 as its deviations from what the section says of all of them.
struct Run {
    world: World,
    cycle_day: u8,
    fees: [u32; 2],
    /// Account, request number, day of the range counted from 0, cents.
    purchases: Vec<(u32, u32, u64, i64)>,
    /// Account, second of the range, cents. An account's payments take the numbers 0, 1, 2, …
    payments: Vec<(u32, u64, i64)>,
    /// Hours of the range without a TICK: the first, and the one after the last.
    silent: Vec<(u64, u64)>,
}

fn run(world: World, purchase: i64) -> Run {
    Run {
        world,
        cycle_day: 1,
        fees: FEES,
        purchases: vec![(0, 0, 0, purchase)],
        payments: vec![],
        silent: vec![],
    }
}

/// The second of the range at which epoch day `day` begins.
fn second_of(world: &World, day: u32) -> u64 {
    u64::from(day - world.start_day) * 86_400
}

/// Payments of account 0 of 10,000 cents at 12:00 on these epoch days.
fn ten_thousand_at_noon_on(world: &World, days: &[u32]) -> Vec<(u32, u64, i64)> {
    days.iter()
        .map(|&day| (0, second_of(world, day) + 43_200, 10_000))
        .collect()
}

impl Run {
    fn is_silent(&self, hour: u64) -> bool {
        self.silent
            .iter()
            .any(|&(from, to)| (from..to).contains(&hour))
    }

    /// Account 0 is open in every case, account 1 where it buys something.
    fn opened(&self) -> u32 {
        1 + u32::from(self.purchases.iter().any(|purchase| purchase.0 == 1))
    }

    /// The stream in order. A leg stands after every TICK stamped at or before its own time.
    fn records(&self) -> Vec<Record> {
        let world = &self.world;
        let mut timed = Vec::new();
        for a in 0..self.opened() {
            timed.push((world.at(0) - 1, open(world, a, 1_000_000, self.cycle_day)));
        }
        let mut epoch = 0;
        for hour in 0..=u64::from(world.days) * 24 {
            let at = world.at(hour * 3_600);
            if self.is_silent(hour) {
                continue;
            }
            timed.push((at, control(TICK, hour + 1, at)));
            if hour % 24 == 0 {
                epoch += 1;
                timed.push((at, control(CHECKPOINT, epoch, at)));
            }
        }
        for &(a, n, day, amount) in &self.purchases {
            let [morning, afternoon] = [34_200, 54_900].map(|s| world.at(day * 86_400 + s));
            for (kind, at) in [(DECIDE, morning), (RECORD, morning), (CLEARING, afternoon)] {
                timed.push((at, leg_at(world, kind, a, n, amount, at)));
            }
        }
        let mut numbers = [0; 2];
        for &(a, second, amount) in &self.payments {
            let at = world.at(second);
            let number = &mut numbers[a as usize];
            timed.push((at, payment_at(world, a, *number, amount, at)));
            *number += 1;
        }
        // Stable: at one instant the TICK, its CHECKPOINT, then the legs as listed.
        timed.sort_by_key(|&(at, _)| at);
        timed.into_iter().map(|(_, record)| record).collect()
    }
}

// ---- what a worked case must show -----------------------------------------------------------------

/// `closing_day`, `cut_day` and `due_day` of the statements that close on the first of January to
/// September 2028 and are cut on the day after.
const MONTHS: [[u32; 3]; 9] = [
    [21_184, 21_185, 21_207],
    [21_215, 21_216, 21_238],
    [21_244, 21_245, 21_267],
    [21_275, 21_276, 21_298],
    [21_305, 21_306, 21_328],
    [21_336, 21_337, 21_359],
    [21_366, 21_367, 21_389],
    [21_397, 21_398, 21_420],
    [21_428, 21_429, 21_451],
];

/// The first statement of a case with a purchase on it.
fn s0(purchase: i64, minimum_due: u32, days: [u32; 3]) -> StatementSlot {
    StatementSlot {
        purchases: purchase,
        purchase_count: 1,
        ..later(0, 0, 0, purchase, minimum_due, days, 0)
    }
}

/// A statement without purchases: `previous_balance`, `payments`, `late_fee`, `new_balance`,
/// `minimum_due`, the three days, `flags`. The check fills in `cycle_index`.
fn later(
    previous_balance: i64,
    payments: i64,
    late_fee: u16,
    new_balance: i64,
    minimum_due: u32,
    [closing_day, cut_day, due_day]: [u32; 3],
    flags: u8,
) -> StatementSlot {
    StatementSlot {
        previous_balance,
        payments,
        late_fee,
        new_balance,
        minimum_due,
        closing_day,
        cut_day,
        due_day,
        flags,
        status: 1,
        ..StatementSlot::default()
    }
}

/// A LEDGER slot of version 3: the fields of version 2, and the late fee of the current cycle.
#[derive(Clone, Copy, Debug)]
struct Books {
    ledger: LedgerSlot,
    cycle_late_fee: u16,
}

impl Books {
    fn bytes(&self) -> [u8; 64] {
        let mut slot = self.ledger.bytes();
        slot[58..60].copy_from_slice(&self.cycle_late_fee.to_le_bytes());
        slot
    }
}

/// `posted_balance`, `cycles_closed`, `past_due`, `cycle_late_fee`; nothing else on the ledger.
fn books(posted_balance: i64, cycles_closed: u16, past_due: u8, cycle_late_fee: u16) -> Books {
    Books {
        ledger: LedgerSlot {
            posted_balance,
            cycles_closed,
            past_due,
            ..LedgerSlot::default()
        },
        cycle_late_fee,
    }
}

/// The ledger of an account that has paid: `payment_next` and `cycle_payments` as well.
fn paid(mut books: Books, payment_next: u16, cycle_payments: i64) -> Books {
    books.ledger.payment_next = payment_next;
    books.ledger.cycle_payments = cycle_payments;
    books
}

/// What one account must show. The statements are those of the whole run; a view compares the first
/// `cycles_closed` of them, and the others must be zero.
struct Account<'a> {
    a: u32,
    statements: &'a [StatementSlot],
    /// After the TICK at 00:00 of this epoch day: the LEDGER slot and `open_to_buy`.
    views: &'a [(u32, Books, i64)],
}

/// Pushes the stream of `run` at version 3 and compares every byte of the accounts' LEDGER and
/// STATEMENT slots at the views, and `open_to_buy` after every TICK. Returns the model at the end.
/// Every purchase is cleared on its day, so versions 4 and 5, which have all rules of version 3, show
/// the same.
fn check(run: &Run, name: &str, accounts: &[Account]) -> Model {
    for rules_version in [4, 5] {
        let name = format!("{name} at version {rules_version}");
        check_at(rules_version, run, &name, accounts);
    }
    check_at(3, run, name, accounts)
}

fn check_at(rules_version: u32, run: &Run, name: &str, accounts: &[Account]) -> Model {
    let world = &run.world;
    let mut model = model(world, rules_version, run.fees);
    let mut seen = 0;
    for record in run.records() {
        let expected = match (record[22], record[20]) {
            (CHECKPOINT, _) => BARRIER,
            (0x01, 2) => EMITTED,
            _ => NOTHING,
        };
        assert_eq!(model.push(&record), expected, "{name}");
        if record[22] != TICK {
            continue;
        }
        let mut stamp = [0; 8];
        stamp.copy_from_slice(&record[8..16]);
        let hour = (u64::from_le_bytes(stamp) - world.start_ns()) / (3_600 * SECOND_NS);
        let table = model.slots();
        for a in 0..run.opened() {
            let posted = i64_at(&slot(&table, world.ledger(a)), 0);
            let held: i64 = run
                .purchases
                .iter()
                .filter(|p| p.0 == a && (p.2 * 24 + 10..p.2 * 24 + 16).contains(&hour))
                .map(|p| p.3)
                .sum();
            assert_eq!(
                i64_at(&slot(&table, world.auth(a)), 8),
                1_000_000 - posted - held,
                "{name}: open_to_buy of account {a} after hour {hour}"
            );
        }
        for account in accounts {
            for (day, ledger, open_to_buy) in account.views {
                if u64::from(day - world.start_day) * 24 != hour {
                    continue;
                }
                seen += 1;
                let at = format!("{name}: account {}, day {day}", account.a);
                let found = slot(&table, world.ledger(account.a));
                assert_eq!(found, ledger.bytes(), "{at}: want {ledger:?}");
                let found = i64_at(&slot(&table, world.auth(account.a)), 8);
                assert_eq!(found, *open_to_buy, "{at}: open_to_buy");
                for c in 0..world.statements {
                    let wanted = if c < u32::from(ledger.ledger.cycles_closed) {
                        StatementSlot {
                            cycle_index: c as u16,
                            ..account.statements[c as usize]
                        }
                    } else {
                        StatementSlot::default()
                    };
                    let found = slot(&table, world.statement(account.a, c));
                    assert_eq!(found, wanted.bytes(), "{at}: S{c}, want {wanted:?}");
                }
            }
        }
    }
    let views: usize = accounts.iter().map(|account| account.views.len()).sum();
    assert_eq!(seen, views, "{name}: every view was reached");
    model
}

/// `check` for a case that says something of account 0 alone.
fn check_one(
    run: &Run,
    name: &str,
    statements: &[StatementSlot],
    views: &[(u32, Books, i64)],
) -> Model {
    let account = Account {
        a: 0,
        statements,
        views,
    };
    check(run, name, &[account])
}

/// A case of two cycles: its views are at 25 January, 2 February, 25 February and the end of the
/// range, 1 March; the last two show the same.
fn check_two_cycles(
    name: &str,
    run: &Run,
    statements: [StatementSlot; 2],
    after_the_test: (Books, i64),
    after_the_cut: (Books, i64),
    at_the_end: (Books, i64),
) -> Model {
    let views = [
        (21_208, after_the_test.0, after_the_test.1),
        (21_216, after_the_cut.0, after_the_cut.1),
        (21_239, at_the_end.0, at_the_end.1),
        (21_244, at_the_end.0, at_the_end.1),
    ];
    check_one(run, name, &statements, &views)
}

/// The calendar year of an epoch day.
fn year_of(day: u32) -> u32 {
    let (mut left, mut year) = (day, 1970);
    loop {
        let leap = year % 4 == 0 && (year % 100 != 0 || year % 400 == 0);
        let length = if leap { 366 } else { 365 };
        if left < length {
            return year;
        }
        left -= length;
        year += 1;
    }
}

/// The year-to-date total of fees of each cut statement of account 0, as a program that shows them
/// derives it from the STATEMENT slots (§6.6). The oracle has no such program; this checks its slots.
fn totals_to_date(model: &Model, world: &World) -> Vec<u32> {
    let table = model.slots();
    let cut: Vec<(u32, u32)> = (0..world.statements)
        .map(|c| slot(&table, world.statement(0, c)))
        .filter(|statement| statement[40] == 1)
        .map(|statement| {
            (
                year_of(u32_at(&statement, 24)),
                u32::from(u16_at(&statement, 42)),
            )
        })
        .collect();
    (0..cut.len())
        .map(|c| {
            let same_year = cut[..=c].iter().filter(|fee| fee.0 == cut[c].0);
            same_year.map(|fee| fee.1).sum()
        })
        .collect()
}

// ---- F0 to F22 ------------------------------------------------------------------------------------

// @spec NC-GYM-CARD-RULES-SETTLE-077, NC-GYM-CARD-RULES-SETTLE-078, NC-GYM-CARD-RULES-STMT-065
// @spec NC-GYM-CARD-RULES-STMT-066, NC-GYM-CARD-RULES-STMT-078, NC-GYM-CARD-RULES-STMT-062
#[test]
fn f0_and_f1_a_first_fee_and_in_the_next_cycles_the_repeat_fee() {
    let run = run(THREE_MONTHS, 600_000);
    let statements = [
        s0(600_000, 6_000, MONTHS[0]),
        later(600_000, 0, 3_000, 603_000, 9_030, MONTHS[1], 1),
        later(603_000, 0, 4_100, 607_100, 10_171, MONTHS[2], 1),
    ];
    let views = [
        (21_185, books(600_000, 1, 0, 0), 400_000),
        (21_207, books(600_000, 1, 0, 0), 400_000),
        (21_208, books(603_000, 1, 1, 3_000), 397_000),
        (21_215, books(603_000, 1, 1, 3_000), 397_000),
        (21_216, books(603_000, 2, 0, 0), 397_000),
        (21_239, books(607_100, 2, 1, 4_100), 392_900),
        (21_245, books(607_100, 3, 0, 0), 392_900),
        (21_268, books(611_200, 3, 1, 4_100), 388_800),
        // The end of the range: the last fee stands on no statement.
        (21_275, books(611_200, 3, 1, 4_100), 388_800),
    ];
    let model = check_one(&run, "F0, F1", &statements, &views);
    assert_eq!(totals_to_date(&model, &run.world), [0, 3_000, 7_100]);
    let last = LastStatement {
        cycle: 2,
        closing_day: 21_244,
        due_day: 21_267,
        new_balance: 607_100,
        minimum_due: 10_171,
    };
    assert_eq!(model.last_statement(0), Some(last));
}

/// S0 to S6 of F2 and F3.
fn one_fee_and_five_payments() -> Vec<StatementSlot> {
    vec![
        s0(600_000, 6_000, MONTHS[0]),
        later(600_000, 0, 3_000, 603_000, 9_030, MONTHS[1], 1),
        later(603_000, 10_000, 0, 593_000, 5_930, MONTHS[2], 0),
        later(593_000, 10_000, 0, 583_000, 5_830, MONTHS[3], 0),
        later(583_000, 10_000, 0, 573_000, 5_730, MONTHS[4], 0),
        later(573_000, 10_000, 0, 563_000, 5_630, MONTHS[5], 0),
        later(563_000, 10_000, 0, 553_000, 5_530, MONTHS[6], 0),
    ]
}

/// The 20th of February to June 2028.
const FIVE_DAYS: [u32; 5] = [21_234, 21_263, 21_294, 21_324, 21_355];

// @spec NC-GYM-CARD-RULES-SETTLE-079, NC-GYM-CARD-RULES-STMT-067, NC-GYM-CARD-RULES-STMT-079
#[test]
fn f2_a_repeat_fee_six_cycles_after_the_first_and_again_after_the_repeat_fee() {
    let run = Run {
        payments: ten_thousand_at_noon_on(&NINE_MONTHS, &FIVE_DAYS),
        ..run(NINE_MONTHS, 600_000)
    };
    let mut statements = one_fee_and_five_payments();
    statements.extend([
        later(553_000, 0, 4_100, 557_100, 9_671, MONTHS[7], 1),
        later(557_100, 0, 4_100, 561_200, 9_712, MONTHS[8], 1),
    ]);
    let views = [
        (21_239, paid(books(593_000, 2, 0, 0), 1, 10_000), 407_000),
        (21_367, paid(books(553_000, 7, 0, 0), 5, 0), 447_000),
        (21_390, paid(books(557_100, 7, 1, 4_100), 5, 0), 442_900),
        (21_398, paid(books(557_100, 8, 0, 0), 5, 0), 442_900),
        (21_421, paid(books(561_200, 8, 1, 4_100), 5, 0), 438_800),
        (21_429, paid(books(561_200, 9, 0, 0), 5, 0), 438_800),
        (21_458, paid(books(565_300, 9, 1, 4_100), 5, 0), 434_700),
    ];
    let model = check_one(&run, "F2", &statements, &views);
    assert_eq!(totals_to_date(&model, &run.world)[7], 7_100);
}

// @spec NC-GYM-CARD-RULES-SETTLE-080, NC-GYM-CARD-RULES-STMT-068, NC-GYM-CARD-RULES-STMT-080
#[test]
fn f3_the_first_fee_again_in_the_seventh_cycle() {
    let mut days = FIVE_DAYS.to_vec();
    days.push(21_385);
    let run = Run {
        payments: ten_thousand_at_noon_on(&NINE_MONTHS, &days),
        ..run(NINE_MONTHS, 600_000)
    };
    let mut statements = one_fee_and_five_payments();
    statements.extend([
        later(553_000, 10_000, 0, 543_000, 5_430, MONTHS[7], 0),
        later(543_000, 0, 3_000, 546_000, 8_460, MONTHS[8], 1),
    ]);
    let views = [
        (21_390, paid(books(543_000, 7, 0, 0), 6, 10_000), 457_000),
        (21_421, paid(books(546_000, 8, 1, 3_000), 6, 0), 454_000),
        (21_429, paid(books(546_000, 9, 0, 0), 6, 0), 454_000),
        (21_458, paid(books(550_100, 9, 1, 4_100), 6, 0), 449_900),
    ];
    let model = check_one(&run, "F3", &statements, &views);
    assert_eq!(totals_to_date(&model, &run.world)[8], 6_000);
}

// @spec NC-GYM-CARD-RULES-SETTLE-081, NC-GYM-CARD-RULES-SETTLE-082, NC-GYM-CARD-RULES-SETTLE-083
// @spec NC-GYM-CARD-RULES-STMT-069, NC-GYM-CARD-RULES-STMT-070, NC-GYM-CARD-RULES-STMT-081
// @spec NC-GYM-CARD-RULES-STMT-082
#[test]
fn f4_and_f5_the_first_and_the_repeat_fee_are_capped_by_the_minimum_payment_that_was_missed() {
    check_two_cycles(
        "F4",
        &run(TWO_MONTHS, 30_000),
        [
            s0(30_000, 2_500, MONTHS[0]),
            later(30_000, 0, 2_500, 32_500, 2_825, MONTHS[1], 1),
        ],
        (books(32_500, 1, 1, 2_500), 967_500),
        (books(32_500, 2, 0, 0), 967_500),
        (books(35_325, 2, 1, 2_825), 964_675),
    );
    check_two_cycles(
        "F5",
        &run(TWO_MONTHS, 1_500),
        [
            s0(1_500, 1_500, MONTHS[0]),
            later(1_500, 0, 1_500, 3_000, 2_500, MONTHS[1], 1),
        ],
        (books(3_000, 1, 1, 1_500), 997_000),
        (books(3_000, 2, 0, 0), 997_000),
        (books(5_500, 2, 1, 2_500), 994_500),
    );
}

// @spec NC-GYM-CARD-RULES-SETTLE-084, NC-GYM-CARD-RULES-STMT-071, NC-GYM-CARD-RULES-STMT-083
// @spec NC-GYM-CARD-RULES-SETTLE-072
#[test]
fn f6_an_account_one_cent_short_is_charged_up_to_the_whole_minimum() {
    let run = Run {
        payments: vec![(0, second_of(&TWO_MONTHS, 21_203) + 43_200, 2_499)],
        ..run(TWO_MONTHS, 30_000)
    };
    check_two_cycles(
        "F6",
        &run,
        [
            s0(30_000, 2_500, MONTHS[0]),
            later(30_000, 2_499, 2_500, 30_001, 2_800, MONTHS[1], 1),
        ],
        (paid(books(30_001, 1, 1, 2_500), 1, 2_499), 969_999),
        (paid(books(30_001, 2, 0, 0), 1, 0), 969_999),
        (paid(books(32_801, 2, 1, 2_800), 1, 0), 967_199),
    );
}

// @spec NC-GYM-CARD-RULES-SETTLE-085, NC-GYM-CARD-RULES-STMT-084, NC-GYM-CARD-RULES-STMT-085
// @spec NC-GYM-CARD-RULES-SETTLE-073
#[test]
fn f7_a_statement_that_asks_for_nothing_brings_no_fee() {
    let in_credit = Run {
        purchases: vec![],
        payments: vec![(0, 54_900, 10_000)],
        ..run(TWO_MONTHS, 0)
    };
    let ledger = |cycles_closed| {
        let ledger = paid(books(-10_000, cycles_closed, 0, 0), 1, 0);
        (ledger, 1_010_000)
    };
    check_two_cycles(
        "F7",
        &in_credit,
        [
            later(0, 10_000, 0, -10_000, 0, MONTHS[0], 0),
            later(-10_000, 0, 0, -10_000, 0, MONTHS[1], 0),
        ],
        ledger(1),
        ledger(2),
        ledger(2),
    );
    let idle = Run {
        payments: vec![],
        ..in_credit
    };
    check_two_cycles(
        "F7 without the payment",
        &idle,
        [
            later(0, 0, 0, 0, 0, MONTHS[0], 0),
            later(0, 0, 0, 0, 0, MONTHS[1], 0),
        ],
        (books(0, 1, 0, 0), 1_000_000),
        (books(0, 2, 0, 0), 1_000_000),
        (books(0, 2, 0, 0), 1_000_000),
    );
}

// @spec NC-GYM-CARD-RULES-SETTLE-086, NC-GYM-CARD-RULES-SETTLE-087, NC-GYM-CARD-RULES-STMT-072
// @spec NC-GYM-CARD-RULES-STMT-073, NC-GYM-CARD-RULES-STMT-086, NC-GYM-CARD-RULES-STMT-087
// @spec NC-GYM-CARD-RULES-STMT-088, NC-GYM-CARD-RULES-SETTLE-075
#[test]
fn f8_and_f9_the_end_of_the_due_day_is_the_cut_off_to_the_second() {
    let midnight = second_of(&TWO_MONTHS, 21_208);
    let paying_at = |second| Run {
        payments: vec![(0, second, 30_000)],
        ..run(TWO_MONTHS, 30_000)
    };
    check_two_cycles(
        "F8",
        &paying_at(midnight - 1),
        [
            s0(30_000, 2_500, MONTHS[0]),
            later(30_000, 30_000, 0, 0, 0, MONTHS[1], 0),
        ],
        (paid(books(0, 1, 0, 0), 1, 30_000), 1_000_000),
        (paid(books(0, 2, 0, 0), 1, 0), 1_000_000),
        (paid(books(0, 2, 0, 0), 1, 0), 1_000_000),
    );
    for (name, second) in [("F9", midnight + 1), ("F9 on the second", midnight)] {
        let run = paying_at(second);
        check_two_cycles(
            name,
            &run,
            [
                s0(30_000, 2_500, MONTHS[0]),
                later(30_000, 30_000, 2_500, 2_500, 2_500, MONTHS[1], 1),
            ],
            (books(32_500, 1, 1, 2_500), 967_500),
            (paid(books(2_500, 2, 0, 0), 1, 0), 997_500),
            (paid(books(5_000, 2, 1, 2_500), 1, 0), 995_000),
        );
        // The TICK at 01:00 credits the payment and leaves the mark and the fee.
        let mut model = model(&run.world, 3, FEES);
        let one = control(TICK, 578, run.world.at(midnight + 3_600));
        for record in run.records() {
            model.push(&record);
            if record == one {
                break;
            }
        }
        let table = model.slots();
        let ledger = paid(books(2_500, 1, 1, 2_500), 1, 30_000);
        assert_eq!(slot(&table, 3), ledger.bytes(), "{name} at 01:00");
        assert_eq!(i64_at(&slot(&table, 1), 8), 997_500, "{name} at 01:00");
    }
}

// @spec NC-GYM-CARD-RULES-SETTLE-088, NC-GYM-CARD-RULES-SETTLE-089, NC-GYM-CARD-RULES-STMT-089
// @spec NC-GYM-CARD-RULES-STMT-090
#[test]
fn f10_a_due_day_at_the_end_of_february_brings_its_fee_on_the_next_day_of_the_calendar() {
    // The range, the days of S0 and S1, the day whose first TICK charges for S0 (1 March 2027 and
    // 29 February 2028), the same for S1, and the end of the range.
    for (start_day, days, first, second, charged, again, end) in [
        (
            20_850,
            59,
            [20_854, 20_855, 20_877],
            [20_882, 20_883, 20_905],
            20_878,
            20_906,
            20_909,
        ),
        (
            21_215,
            60,
            [21_219, 21_220, 21_242],
            [21_248, 21_249, 21_271],
            21_243,
            21_272,
            21_275,
        ),
    ] {
        let world = World {
            start_day,
            days,
            ..TWO_MONTHS
        };
        let run = Run {
            cycle_day: 5,
            ..run(world, 600_000)
        };
        let statements = [
            s0(600_000, 6_000, first),
            later(600_000, 0, 3_000, 603_000, 9_030, second, 1),
        ];
        let views = [
            (charged - 1, books(600_000, 1, 0, 0), 400_000),
            (charged, books(603_000, 1, 1, 3_000), 397_000),
            (second[1], books(603_000, 2, 0, 0), 397_000),
            (again, books(607_100, 2, 1, 4_100), 392_900),
            (end, books(607_100, 2, 1, 4_100), 392_900),
        ];
        check_one(&run, &format!("F10 from {start_day}"), &statements, &views);
    }
}

// @spec NC-GYM-CARD-RULES-STMT-074, NC-GYM-CARD-RULES-STMT-091
#[test]
fn f11_the_look_back_crosses_the_end_of_the_year_and_the_total_to_date_does_not() {
    let run = run(TURN_OF_THE_YEAR, 600_000);
    let [d0, d1, d2, d3] = [
        [21_458, 21_459, 21_481],
        [21_489, 21_490, 21_512],
        [21_519, 21_520, 21_542],
        [21_550, 21_551, 21_573],
    ];
    let statements = [
        s0(600_000, 6_000, d0),
        later(600_000, 0, 3_000, 603_000, 9_030, d1, 1),
        later(603_000, 0, 4_100, 607_100, 10_171, d2, 1),
        later(607_100, 0, 4_100, 611_200, 10_212, d3, 1),
    ];
    let views = [
        (21_482, books(603_000, 1, 1, 3_000), 397_000),
        (21_513, books(607_100, 2, 1, 4_100), 392_900),
        (21_543, books(611_200, 3, 1, 4_100), 388_800),
        (21_551, books(611_200, 4, 0, 0), 388_800),
        (21_574, books(615_300, 4, 1, 4_100), 384_700),
        (21_581, books(615_300, 4, 1, 4_100), 384_700),
    ];
    let model = check_one(&run, "F11", &statements, &views);
    assert_eq!(totals_to_date(&model, &run.world), [0, 3_000, 7_100, 4_100]);
}

/// No TICK after 24 January 23:00 and before 2 February 00:00.
const NINE_DAYS_OF_SILENCE: (u64, u64) = (24 * 24, 32 * 24);

// @spec NC-GYM-CARD-RULES-SETTLE-090, NC-GYM-CARD-RULES-STMT-076, NC-GYM-CARD-RULES-STMT-092
// @spec NC-GYM-CARD-RULES-STMT-061
#[test]
fn f12_a_step_that_closes_the_due_day_and_the_cycle_puts_the_fee_on_the_statement_it_cuts() {
    let run = Run {
        silent: vec![NINE_DAYS_OF_SILENCE],
        ..run(TWO_MONTHS, 600_000)
    };
    let statements = [
        s0(600_000, 6_000, MONTHS[0]),
        later(600_000, 0, 3_000, 603_000, 9_030, MONTHS[1], 1),
    ];
    let views = [
        (21_207, books(600_000, 1, 0, 0), 400_000),
        (21_216, books(603_000, 2, 0, 0), 397_000),
        (21_244, books(607_100, 2, 1, 4_100), 392_900),
    ];
    check_one(&run, "F12", &statements, &views);
}

// @spec NC-GYM-CARD-RULES-STMT-077, NC-GYM-CARD-RULES-STMT-093, NC-GYM-CARD-RULES-SETTLE-073
#[test]
fn f13_a_late_step_credits_the_payment_before_the_test_and_charges_nothing() {
    let run = Run {
        silent: vec![NINE_DAYS_OF_SILENCE],
        payments: vec![(0, second_of(&TWO_MONTHS, 21_209) + 43_200, 6_000)],
        ..run(TWO_MONTHS, 600_000)
    };
    let statements = [
        s0(600_000, 6_000, MONTHS[0]),
        later(600_000, 6_000, 0, 594_000, 5_940, MONTHS[1], 0),
    ];
    let views = [
        (21_216, paid(books(594_000, 2, 0, 0), 1, 0), 406_000),
        (21_244, paid(books(597_000, 2, 1, 3_000), 1, 0), 403_000),
    ];
    check_one(&run, "F13", &statements, &views);
}

// @spec NC-GYM-CARD-RULES-STMT-094, NC-GYM-CARD-RULES-SETTLE-091
#[test]
fn f14_with_a_first_amount_of_0_a_missed_minimum_sets_the_mark_and_never_brings_a_fee() {
    let run = Run {
        fees: [0, 4_100],
        ..run(TWO_MONTHS, 600_000)
    };
    check_two_cycles(
        "F14",
        &run,
        [
            s0(600_000, 6_000, MONTHS[0]),
            later(600_000, 0, 0, 600_000, 6_000, MONTHS[1], 1),
        ],
        (books(600_000, 1, 1, 0), 400_000),
        (books(600_000, 2, 0, 0), 400_000),
        (books(600_000, 2, 1, 0), 400_000),
    );
}

// @spec NC-GYM-CARD-RULES-STMT-095, NC-GYM-CARD-RULES-SETTLE-069
#[test]
fn f15_a_capped_fee_counts_as_a_fee_in_the_cycles_after_it() {
    let run = Run {
        purchases: vec![(0, 0, 0, 30_000), (0, 1, 2, 600_000)],
        ..run(TWO_MONTHS, 0)
    };
    let second = StatementSlot {
        purchases: 600_000,
        purchase_count: 1,
        ..later(30_000, 0, 2_500, 632_500, 8_825, MONTHS[1], 1)
    };
    let mut after_the_test = books(632_500, 1, 1, 2_500);
    after_the_test.ledger.cycle_purchases = 600_000;
    after_the_test.ledger.cycle_purchase_count = 1;
    check_two_cycles(
        "F15",
        &run,
        [s0(30_000, 2_500, MONTHS[0]), second],
        (after_the_test, 367_500),
        (books(632_500, 2, 0, 0), 367_500),
        (books(636_600, 2, 1, 4_100), 363_400),
    );
}

// @spec NC-GYM-CARD-RULES-STMT-096, NC-GYM-CARD-RULES-SETTLE-070
#[test]
fn f16_the_look_back_of_an_account_does_not_reach_the_statements_of_the_account_before_it() {
    let run = Run {
        purchases: vec![(0, 0, 0, 600_000), (1, 0, 0, 600_000)],
        payments: vec![(1, second_of(&TWO_MONTHS, 21_203) + 43_200, 10_000)],
        ..run(TWO_MONTHS, 0)
    };
    let accounts = [
        Account {
            a: 0,
            statements: &[
                s0(600_000, 6_000, MONTHS[0]),
                later(600_000, 0, 3_000, 603_000, 9_030, MONTHS[1], 1),
            ],
            views: &[
                (21_208, books(603_000, 1, 1, 3_000), 397_000),
                (21_239, books(607_100, 2, 1, 4_100), 392_900),
                (21_244, books(607_100, 2, 1, 4_100), 392_900),
            ],
        },
        Account {
            a: 1,
            statements: &[
                s0(600_000, 6_000, MONTHS[0]),
                later(600_000, 10_000, 0, 590_000, 5_900, MONTHS[1], 0),
            ],
            views: &[
                (21_208, paid(books(590_000, 1, 0, 0), 1, 10_000), 410_000),
                (21_239, paid(books(593_000, 2, 1, 3_000), 1, 0), 407_000),
                (21_244, paid(books(593_000, 2, 1, 3_000), 1, 0), 407_000),
            ],
        },
    ];
    check(&run, "F16", &accounts);
}

// @spec NC-GYM-CARD-RULES-STMT-097, NC-GYM-CARD-RULES-STMT-061, NC-GYM-CARD-RULES-STMT-058
#[test]
fn f17_a_step_that_cuts_two_statements_puts_the_fee_on_the_first_alone() {
    let world = World {
        days: 61,
        ..THREE_MONTHS
    };
    let run = Run {
        silent: vec![(24 * 24, 61 * 24)],
        ..run(world, 600_000)
    };
    let [d1, d2] = [[21_215, 21_245, 21_267], [21_244, 21_245, 21_267]];
    let statements = [
        s0(600_000, 6_000, MONTHS[0]),
        later(600_000, 0, 3_000, 603_000, 9_030, d1, 1),
        later(603_000, 0, 0, 603_000, 6_030, d2, 0),
    ];
    let views = [
        (21_207, books(600_000, 1, 0, 0), 400_000),
        (21_245, books(603_000, 3, 0, 0), 397_000),
    ];
    check_one(&run, "F17", &statements, &views);
}

// @spec NC-GYM-CARD-RULES-STMT-098, NC-GYM-CARD-RULES-STMT-049
#[test]
fn f18_a_statement_replaced_before_its_due_day_is_never_tested_and_brings_no_fee() {
    let run = Run {
        silent: vec![(24, 14 * 24), (31 * 24, 56 * 24)],
        ..run(TWO_MONTHS, 600_000)
    };
    let statements = [
        s0(600_000, 6_000, [21_184, 21_198, 21_238]),
        later(600_000, 0, 0, 600_000, 6_000, [21_215, 21_240, 21_267], 0),
    ];
    let views = [
        (21_198, books(600_000, 1, 0, 0), 400_000),
        (21_240, books(600_000, 2, 0, 0), 400_000),
        (21_244, books(600_000, 2, 0, 0), 400_000),
    ];
    check_one(&run, "F18", &statements, &views);
}

// @spec NC-GYM-CARD-RULES-STMT-099
#[test]
fn f19_the_year_of_a_fee_is_that_of_the_closing_day_and_not_of_the_due_day() {
    let run = Run {
        cycle_day: 28,
        ..run(TURN_OF_THE_YEAR, 600_000)
    };
    let [d0, d1, d2, d3] = [
        [21_485, 21_486, 21_511],
        [21_516, 21_517, 21_541],
        [21_546, 21_547, 21_572],
        [21_577, 21_578, 21_603],
    ];
    let statements = [
        s0(600_000, 6_000, d0),
        later(600_000, 0, 3_000, 603_000, 9_030, d1, 1),
        later(603_000, 0, 4_100, 607_100, 10_171, d2, 1),
        later(607_100, 0, 4_100, 611_200, 10_212, d3, 1),
    ];
    let views = [
        (21_512, books(603_000, 1, 1, 3_000), 397_000),
        (21_542, books(607_100, 2, 1, 4_100), 392_900),
        (21_573, books(611_200, 3, 1, 4_100), 388_800),
        (21_581, books(611_200, 4, 0, 0), 388_800),
    ];
    let model = check_one(&run, "F19", &statements, &views);
    assert_eq!(totals_to_date(&model, &run.world), [0, 3_000, 7_100, 4_100]);
}

// @spec NC-GYM-CARD-RULES-STMT-100, NC-GYM-CARD-RULES-SETTLE-091
#[test]
fn f20_with_a_repeat_amount_of_0_the_first_fee_comes_back_after_six_cycles_without_one() {
    let run = Run {
        fees: [3_000, 0],
        ..run(NINE_MONTHS, 600_000)
    };
    let mut statements = vec![
        s0(600_000, 6_000, MONTHS[0]),
        later(600_000, 0, 3_000, 603_000, 9_030, MONTHS[1], 1),
    ];
    statements.extend((2..=7).map(|c| later(603_000, 0, 0, 603_000, 6_030, MONTHS[c], 1)));
    statements.push(later(603_000, 0, 3_000, 606_000, 9_060, MONTHS[8], 1));
    let views = [
        (21_208, books(603_000, 1, 1, 3_000), 397_000),
        (21_239, books(603_000, 2, 1, 0), 397_000),
        (21_390, books(603_000, 7, 1, 0), 397_000),
        (21_421, books(606_000, 8, 1, 3_000), 394_000),
        (21_458, books(606_000, 9, 1, 0), 394_000),
    ];
    check_one(&run, "F20", &statements, &views);
}

// @spec NC-GYM-CARD-RULES-STMT-102, NC-GYM-CARD-RULES-SETTLE-069, NC-GYM-CARD-RULES-STMT-064
#[test]
fn f21_a_fee_on_a_statement_of_the_year_before_makes_the_next_one_a_repeat() {
    let run = Run {
        // The 20th of November and of December 2028.
        payments: ten_thousand_at_noon_on(&TURN_OF_THE_YEAR, &[21_508, 21_538]),
        ..run(TURN_OF_THE_YEAR, 600_000)
    };
    let statements = [
        s0(600_000, 6_000, [21_458, 21_459, 21_481]),
        later(
            600_000,
            0,
            3_000,
            603_000,
            9_030,
            [21_489, 21_490, 21_512],
            1,
        ),
        later(
            603_000,
            10_000,
            0,
            593_000,
            5_930,
            [21_519, 21_520, 21_542],
            0,
        ),
        later(
            593_000,
            10_000,
            0,
            583_000,
            5_830,
            [21_550, 21_551, 21_573],
            0,
        ),
    ];
    let views = [
        (21_482, books(603_000, 1, 1, 3_000), 397_000),
        (21_490, books(603_000, 2, 0, 0), 397_000),
        (21_513, paid(books(593_000, 2, 0, 0), 1, 10_000), 407_000),
        (21_543, paid(books(583_000, 3, 0, 0), 2, 10_000), 417_000),
        (21_551, paid(books(583_000, 4, 0, 0), 2, 0), 417_000),
        // 25 January 2029: the only fee among the four statements stands on one that closed in 2028.
        (21_574, paid(books(587_100, 4, 1, 4_100), 2, 0), 412_900),
        (21_581, paid(books(587_100, 4, 1, 4_100), 2, 0), 412_900),
    ];
    let model = check_one(&run, "F21", &statements, &views);
    assert_eq!(totals_to_date(&model, &run.world), [0, 3_000, 3_000, 0]);
}

// @spec NC-GYM-CARD-RULES-STMT-104, NC-GYM-CARD-RULES-STMT-105, NC-GYM-CARD-RULES-SETTLE-091
#[test]
fn f22_the_repeat_amount_may_be_the_smaller_one_and_both_may_be_0() {
    let repeat_is_less = Run {
        fees: [4_100, 3_000],
        ..run(TWO_MONTHS, 600_000)
    };
    let model = check_two_cycles(
        "F22",
        &repeat_is_less,
        [
            s0(600_000, 6_000, MONTHS[0]),
            later(600_000, 0, 4_100, 604_100, 10_141, MONTHS[1], 1),
        ],
        (books(604_100, 1, 1, 4_100), 395_900),
        (books(604_100, 2, 0, 0), 395_900),
        (books(607_100, 2, 1, 3_000), 392_900),
    );
    assert_eq!(totals_to_date(&model, &TWO_MONTHS), [0, 4_100]);
    let free = Run {
        fees: [0, 0],
        ..run(TWO_MONTHS, 600_000)
    };
    let model = check_two_cycles(
        "F22 with both amounts 0",
        &free,
        [
            s0(600_000, 6_000, MONTHS[0]),
            later(600_000, 0, 0, 600_000, 6_000, MONTHS[1], 1),
        ],
        (books(600_000, 1, 1, 0), 400_000),
        (books(600_000, 2, 0, 0), 400_000),
        (books(600_000, 2, 1, 0), 400_000),
    );
    assert_eq!(totals_to_date(&model, &TWO_MONTHS), [0, 0]);
}

// @spec NC-GYM-CARD-PROOF-1067, NC-GYM-CARD-PROOF-598
#[test]
fn at_version_3_the_last_statement_asks_for_the_late_fee_as_well() {
    the_last_statement_asks_for_the_late_fee_as_well(3);
}

// @spec NC-GYM-CARD-PROOF-1067, NC-GYM-CARD-PROOF-598
#[test]
fn at_version_4_the_last_statement_asks_for_the_late_fee_as_well() {
    the_last_statement_asks_for_the_late_fee_as_well(4);
}

// @spec NC-GYM-CARD-PROOF-1067, NC-GYM-CARD-PROOF-598
#[test]
fn at_version_5_the_last_statement_asks_for_the_late_fee_as_well() {
    the_last_statement_asks_for_the_late_fee_as_well(5);
}

fn the_last_statement_asks_for_the_late_fee_as_well(rules_version: u32) {
    // F0 on 2 February: 1% of 603,000 is 6,030, and the fee is 3,000.
    let run = run(TWO_MONTHS, 600_000);
    let mut f0 = model(&TWO_MONTHS, rules_version, FEES);
    for record in run.records() {
        f0.push(&record);
        if record == control(TICK, 769, TWO_MONTHS.at(second_of(&TWO_MONTHS, 21_216))) {
            break;
        }
    }
    let last = LastStatement {
        cycle: 1,
        closing_day: 21_215,
        due_day: 21_238,
        new_balance: 603_000,
        minimum_due: 9_030,
    };
    assert_eq!(f0.last_statement(0), Some(last));

    // On pseudo-random years: the field of the slot, whatever the fee does to it.
    let world = year(12, YEARS[0]);
    let mut random = model(&world, rules_version, FEES);
    let mut raised = 0;
    random_year(&world, 11, false, |record| {
        random.push(record);
        if record[22] != TICK {
            return;
        }
        let table = random.slots();
        for a in 0..world.accounts {
            let cut = u32::from(u16_at(&slot(&table, world.ledger(a)), 24));
            let Some(last) = random.last_statement(a) else {
                assert_eq!(cut, 0);
                continue;
            };
            let shown = slot(&table, world.statement(a, cut - 1));
            assert_eq!(last.minimum_due, u32_at(&shown, 44));
            let balance = i64_at(&shown, 16);
            let without_fee = (balance / 100).max(2_500).min(balance.max(0));
            raised += u32::from(i64::from(last.minimum_due) > without_fee);
        }
    });
    assert!(
        raised >= 20,
        "{raised} answers with a minimum above that of the balance alone"
    );
}

// ---- the run parameters ---------------------------------------------------------------------------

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
    ]
    .into_iter()
    .filter(|name| words.contains(name))
    .collect()
}

// @spec NC-GYM-CARD-RULES-WIRE-008, NC-GYM-CARD-RULES-WIRE-124, NC-GYM-CARD-RULES-WIRE-141
// @spec NC-GYM-CARD-RULES-WIRE-142, NC-GYM-CARD-PROOF-206
#[test]
fn version_3_is_accepted_with_every_pair_of_amounts_up_to_65_535_in_either_order() {
    for world in [SMALL, EXAMPLE, TWO_MONTHS, SLICE] {
        for fees in [
            [0, 0],
            [0, 65_535],
            [65_535, 0],
            [65_535, 65_535],
            [1, 1],
            FEES,
            [4_100, 3_000],
        ] {
            let model = model(&world, 3, fees);
            assert_eq!(model.slot_count(), u64::from(world.slot_count()));
            assert!(model.slots().iter().all(|&byte| byte == 0));
        }
    }
}

// @spec NC-GYM-CARD-RULES-WIRE-141, NC-GYM-CARD-RULES-WIRE-142, NC-GYM-CARD-RULES-WIRE-009
// @spec NC-GYM-CARD-PROOF-1065
#[test]
fn at_version_3_an_amount_above_65_535_is_refused_by_name() {
    // 65,536 and 68,536 are 0 and 3,000 in sixteen bits.
    for amount in [65_536, 68_536, 99_999_999, u32::MAX] {
        for other in [0, 3_000, 65_535] {
            let first = params(&SMALL, 3, [amount, other]);
            assert_eq!(named_in_refusal(first), ["LATE_FEE_FIRST"], "{amount}");
            let repeat = params(&SMALL, 3, [other, amount]);
            assert_eq!(named_in_refusal(repeat), ["LATE_FEE_REPEAT"], "{amount}");
        }
        // Both wrong: the first is named.
        let both = params(&SMALL, 3, [amount, 65_536]);
        assert_eq!(named_in_refusal(both), ["LATE_FEE_FIRST"], "{amount}");
    }
}

// @spec NC-GYM-CARD-RULES-WIRE-124, NC-GYM-CARD-RULES-WIRE-009
#[test]
fn at_version_3_every_other_parameter_is_judged_as_at_version_2() {
    let good = params(&SMALL, 3, FEES);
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
    // 259 is 3 in eight bits, 65,539 in sixteen.
    for rules_version in [0, 6, 259, 65_539, u32::MAX] {
        for fees in [FEES, [u32::MAX, u32::MAX]] {
            let bad = params(&SMALL, rules_version, fees);
            assert_eq!(named_in_refusal(bad), ["rules_version"]);
        }
    }
}

// @spec NC-GYM-CARD-RULES-WIRE-144, NC-GYM-CARD-RULES-WIRE-147, NC-GYM-CARD-PROOF-1066
#[test]
fn at_versions_1_and_2_the_two_amounts_change_nothing_whatever_they_hold() {
    // The stream of F2: missed minimums, and payments that version 1 rejects.
    let run = Run {
        payments: ten_thousand_at_noon_on(&NINE_MONTHS, &FIVE_DAYS),
        ..run(NINE_MONTHS, 600_000)
    };
    let world = &run.world;
    let records = run.records();
    for rules_version in [1, 2] {
        let mut models = [
            [0, 0],
            FEES,
            [65_535, 65_535],
            [65_536, 68_536],
            [u32::MAX, 0],
            [0, u32::MAX],
        ]
        .map(|fees| model(world, rules_version, fees));
        for record in &records {
            let [without, others @ ..] = &mut models;
            let outcome = without.push(record);
            let table = without.slots();
            for other in others {
                assert_eq!(other.push(record), outcome);
                if record[22] == TICK {
                    assert!(other.slots() == table, "version {rules_version}");
                }
            }
            assert_eq!(slot(&table, world.ledger(0))[58..60], [0; 2]);
            for c in 0..world.statements {
                assert_eq!(slot(&table, world.statement(0, c))[42..44], [0; 2]);
            }
        }
        let ledger = slot(&models[0].slots(), world.ledger(0));
        assert_eq!(u32::from(ledger[56]), rules_version - 1, "a missed minimum");
    }
}

// ---- a payment at version 3 -----------------------------------------------------------------------

// @spec NC-GYM-CARD-RULES-WIRE-127, NC-GYM-CARD-RULES-WIRE-128, NC-GYM-CARD-RULES-WIRE-130
// @spec NC-GYM-CARD-RULES-WIRE-131, NC-GYM-CARD-RULES-WIRE-132, NC-GYM-CARD-RULES-WIRE-133
// @spec NC-GYM-CARD-RULES-WIRE-134, NC-GYM-CARD-RULES-AUTH-049, NC-GYM-CARD-RULES-AUTH-050
// @spec NC-GYM-CARD-RULES-AUTH-052, NC-GYM-CARD-RULES-AUTH-053, NC-GYM-CARD-RULES-AUTH-054
// @spec NC-GYM-CARD-RULES-AUTH-055, NC-GYM-CARD-RULES-AUTH-056, NC-GYM-CARD-RULES-AUTH-057
// @spec NC-GYM-CARD-RULES-AUTH-073
#[test]
fn a_payment_is_judged_at_version_3_as_at_version_2_and_taken_up_to_five_numbers_late() {
    let good = payment(&SMALL, 1, 3, 700);
    let numbered = |number, amount| payment(&SMALL, 1, number, amount);
    let addressed = |slot: u32| with(&good, 16, &slot.to_le_bytes());
    let rejected = dead(11, 0);
    for (name, record, expected) in [
        ("well addressed", good, NOTHING),
        ("to an AUTH slot", addressed(2), rejected),
        ("to another ledger", addressed(6), rejected),
        ("to a statement", addressed(7), rejected),
        ("to no slot", addressed(133), dead(8, 0xFF)),
        ("from another account", with(&good, 64, &[3]), rejected),
        ("number 65,534", numbered(65_534, 700), NOTHING),
        ("number 65,535", numbered(65_535, 700), rejected),
        ("a byte after the number", with(&good, 70, &[1]), rejected),
        ("the last byte", with(&good, 127, &[1]), rejected),
        ("no cents", numbered(3, 0), rejected),
        ("the greatest amount", numbered(3, MAX_AMOUNT), NOTHING),
        ("one cent above it", numbered(3, MAX_AMOUNT + 1), rejected),
        ("the next kind", with(&good, 20, &[6]), rejected),
        ("no CRC", without_crc(&good), rejected),
    ] {
        let mut model = model(&SMALL, 3, FEES);
        assert_eq!(model.push(&record), expected, "{name}");
        let touched = model.slots().iter().any(|&byte| byte != 0);
        assert_eq!(touched, expected == NOTHING, "{name}");
    }

    // The numbers of one window, what is taken, and which of the five below the highest are owed: the
    // lowest bit is the number directly below it. Account 1 is not open.
    for (numbers, payments_window, payments_owed, payment_next) in [
        (vec![3, 4, 5], 111, 0b11100, 6),
        (vec![5, 3, 4], 111, 0b11100, 6),
        (vec![0, 0], 1, 0, 1),
        (vec![2, 1, 7], 111, 0b01111, 8),
    ] {
        let mut model = model(&SMALL, 3, FEES);
        for (number, amount) in numbers.iter().zip([1, 10, 100]) {
            assert_eq!(model.push(&numbered(*number, amount)), NOTHING);
        }
        let mut expected = LedgerSlot {
            payment_next,
            ..LedgerSlot::default()
        }
        .bytes();
        expected[32..38].copy_from_slice(&six_bytes(payments_window, payments_owed));
        assert_eq!(slot(&model.slots(), 5), expected, "{numbers:?}");
    }
}

// ---- version 3 beside version 2 on pseudo-random years --------------------------------------------

/// Four ranges of twelve calendar months, by first day and length: from 1 January 2028, 1 July 2027,
/// 1 October 2028 and 1 July 2099. The last ends on 30 June 2100, a year without a leap day.
const YEARS: [(u32, u32); 4] = [(21_184, 366), (21_000, 366), (21_458, 365), (47_298, 365)];

fn year(accounts: u32, (start_day, days): (u32, u32)) -> World {
    World {
        accounts,
        start_day,
        days,
        statements: 12,
        approvals: 24,
        issuers: 4,
    }
}

/// Where an account of a pseudo-random year stands.
#[derive(Clone, Copy, Default)]
struct Progress {
    requests: u32,
    payments: u16,
    statements_seen: u32,
    /// A payment to come: day of the range and cents.
    promise: Option<(u64, i64)>,
}

/// One pseudo-random year, record by record: up to 28 accounts, each with a cycle day of its own, of
/// which some open late or never, purchases with clearings that may be missing, repeated or above the
/// request, payments, some repeated, and TICKs at midnight, some left out, some at noon.
///
/// With `obedient`, every account also pays the minimum of each statement, or a little more, between
/// the cut and the end of the due day, so that no due test can fail. A model of version 2 inside this
/// function says what the statements ask for.
fn random_year(world: &World, seed: u64, obedient: bool, mut each: impl FnMut(&Record)) {
    let mix = &mut SplitMix64(seed);
    let mut guide = model(world, 2, [0, 0]);
    assert_eq!(guide.slot_count(), u64::from(world.slot_count()));
    let mut push = |guide: &mut Model, record: Record| {
        guide.push(&record);
        each(&record);
    };
    let mut accounts = vec![Progress::default(); world.accounts as usize];
    let days = u64::from(world.days);
    for a in (0..world.accounts).filter(|a| a % 9 != 8) {
        let limit = 10_000 + mix.below(1_000_000) as i64;
        push(&mut guide, open(world, a, limit, (a + 1) as u8));
    }
    push(&mut guide, control(TICK, 1, world.at(0)));
    for day in 0..days {
        for a in 0..world.accounts {
            let at = world.at(day * 86_400 + mix.below(43_200));
            let account = &mut accounts[a as usize];
            if [8, 17].contains(&a) && day == 100 {
                push(&mut guide, open(world, a, 500_000, (a + 1) as u8));
            }
            if mix.one_in(12) && account.requests < world.approvals {
                let (n, amount) = (account.requests, 1 + mix.below(90_000) as i64);
                account.requests += 1;
                push(&mut guide, leg_at(world, DECIDE, a, n, amount, at));
                push(&mut guide, leg_at(world, RECORD, a, n, amount, at));
                if !mix.one_in(5) {
                    let amount = amount + mix.below(3) as i64;
                    push(&mut guide, leg_at(world, CLEARING, a, n, amount, at));
                }
                if mix.one_in(5) {
                    push(&mut guide, leg_at(world, CLEARING, a, n, 1, at));
                }
            }
            let mut amounts = Vec::new();
            if mix.one_in(40) {
                amounts.push(1 + mix.below(20_000) as i64);
            }
            if let Some((_, amount)) = account.promise.filter(|promise| promise.0 == day) {
                amounts.push(amount);
            }
            for amount in amounts {
                let record = payment_at(world, a, account.payments, amount, at);
                account.payments += 1;
                push(&mut guide, record);
                if mix.one_in(6) {
                    push(&mut guide, record);
                }
            }
        }
        let noon = mix.one_in(8).then_some(day * 86_400 + 43_200);
        let midnight = (day + 1 == days || !mix.one_in(12)).then_some((day + 1) * 86_400);
        for second in [noon, midnight].into_iter().flatten() {
            push(&mut guide, control(TICK, second, world.at(second)));
            for a in 0..world.accounts {
                let account = &mut accounts[a as usize];
                let Some(last) = guide.last_statement(a) else {
                    continue;
                };
                if last.cycle + 1 == account.statements_seen {
                    continue;
                }
                account.statements_seen = last.cycle + 1;
                account.promise = None;
                if obedient && last.minimum_due > 0 {
                    // Any day from the next one to the due day itself, at least 20 days later.
                    let due = u64::from(last.due_day - world.start_day);
                    let pay_day = day + 1 + mix.below(due - day);
                    let extra = if mix.one_in(2) { 0 } else { mix.below(500) };
                    account.promise = Some((pay_day, i64::from(last.minimum_due) + extra as i64));
                }
            }
        }
    }
}

/// All late fees in a table: those on statements and those of the current cycles.
fn fees_in(world: &World, table: &[u8]) -> u64 {
    let on_ledgers = (0..world.accounts).map(|a| (world.ledger(a), 58));
    let on_statements = (0..world.accounts * world.statements).map(|k| (world.statement(0, k), 42));
    on_ledgers
        .chain(on_statements)
        .map(|(id, byte)| u64::from(u16_at(&slot(table, id), byte)))
        .sum()
}

/// The condition of WIRE-145 and WIRE-146 on a payment: its number is not above `payment_next` of the
/// slot it goes to, as `model` holds it before the record. True for every other record.
fn leaves_no_number_out(model: &Model, record: &Record) -> bool {
    let slot_id = u32::from_le_bytes([record[16], record[17], record[18], record[19]]);
    let number = u16::from_le_bytes([record[68], record[69]]);
    record[20] != 5 || number <= u16_at(&slot(&model.slots(), slot_id), 38)
}

// @spec NC-GYM-CARD-RULES-WIRE-146, NC-GYM-CARD-RULES-SETTLE-091
#[test]
fn with_both_amounts_0_version_3_gives_the_bytes_of_version_2_on_pseudo_random_years() {
    let (mut settlements, mut charged) = (0, 0);
    for (seed, range) in YEARS.into_iter().enumerate() {
        let world = year(28, range);
        let mut two = model(&world, 2, FEES);
        let mut free = model(&world, 3, [0, 0]);
        let mut charging = model(&world, 3, FEES);
        let mut fees = 0;
        random_year(&world, seed as u64, false, |record| {
            assert!(leaves_no_number_out(&two, record));
            assert_eq!(two.push(record), free.push(record));
            charging.push(record);
            if record[22] == TICK {
                assert!(two.slots() == free.slots(), "year {seed}");
                let now = fees_in(&world, &charging.slots());
                settlements += 1;
                charged += u32::from(now > fees);
                fees = now;
            }
        });
    }
    // Every TICK of these streams is effective. In this many of them the run with fees charged one.
    println!("WIRE-146: {settlements} settlements, {charged} charged a fee in the run with fees");
    assert!(settlements >= 1_000, "{settlements} settlements");
    assert!(charged >= 200, "{charged} settlements charged a fee");
}

// @spec NC-GYM-CARD-RULES-WIRE-145
#[test]
fn while_every_minimum_is_met_version_3_gives_the_bytes_of_version_2_on_pseudo_random_years() {
    let (mut settlements, mut met, mut charged) = (0, 0, 0);
    for (seed, range) in YEARS.into_iter().enumerate() {
        let world = year(28, range);
        let mut two = model(&world, 2, FEES);
        let mut three = model(&world, 3, FEES);
        // The same stream without its payments, to show that there was something to miss.
        let mut unpaid = model(&world, 3, FEES);
        let mut fees = 0;
        let mut today = world.start_day;
        random_year(&world, 100 + seed as u64, true, |record| {
            // The statements that stand before the record, of which a TICK tests those that fall due.
            let asked: Vec<LastStatement> = if record[22] == TICK {
                let last = (0..world.accounts).filter_map(|a| three.last_statement(a));
                last.filter(|last| last.minimum_due > 0).collect()
            } else {
                vec![]
            };
            assert!(leaves_no_number_out(&two, record));
            assert_eq!(two.push(record), three.push(record));
            if record[20] != 5 {
                unpaid.push(record);
            }
            if record[22] == TICK {
                let table = two.slots();
                assert!(table == three.slots(), "year {seed}");
                for a in 0..world.accounts {
                    assert_eq!(slot(&table, world.ledger(a))[56], 0, "a missed minimum");
                }
                let now = fees_in(&world, &unpaid.slots());
                settlements += 1;
                let since = today;
                today = (u64_at(&slot(&table, 0), 8) / DAY_NS) as u32;
                let due = |last: &LastStatement| (since..today).contains(&last.due_day);
                met += u32::from(asked.iter().any(due));
                charged += u32::from(now > fees);
                fees = now;
            }
        });
        // No mark was set and cut away within one step either.
        let table = two.slots();
        for k in 0..world.accounts * world.statements {
            assert_eq!(slot(&table, world.statement(0, k))[41], 0);
        }
    }
    println!(
        "WIRE-145: {settlements} settlements, {met} met a minimum, {charged} charged if unpaid"
    );
    assert!(settlements >= 1_000, "{settlements} settlements");
    assert!(met >= 200, "{met} settlements with a minimum that was met");
    assert!(charged >= 200, "{charged} settlements charged a fee");
}

// @spec NC-GYM-CARD-RULES-WIRE-104, NC-GYM-CARD-RULES-WIRE-105, NC-GYM-CARD-RULES-WIRE-114
#[test]
fn at_version_3_only_a_tick_changes_the_bytes_of_the_late_fee_and_the_reserved_bytes_stay_zero() {
    // AUTH 1 to 9, LEDGER 10 to 18, STATEMENT 19 to 126, then APPROVAL.
    let world = year(9, YEARS[0]);
    let mut model = model(&world, 3, FEES);
    let mut before = model.slots();
    random_year(&world, 7, false, |record| {
        model.push(record);
        let after = model.slots();
        if record[22] != TICK {
            for (id, byte) in differences(&before, &after) {
                let intake = match id {
                    1..=9 => byte < 32,
                    10..=18 => (32..40).contains(&byte),
                    127.. => byte < 32,
                    _ => false,
                };
                assert!(intake, "a leg changed byte {byte} of slot {id}");
            }
        }
        for id in 10..=18 {
            let ledger = slot(&after, id);
            for reserved in [28..32, 40..48, 57..58, 60..64] {
                assert!(ledger[reserved].iter().all(|&byte| byte == 0));
            }
        }
        for id in 19..=126 {
            assert_eq!(slot(&after, id)[56..], [0; 8]);
        }
        before = after;
    });
    assert!(fees_in(&world, &before) > 0, "fees were charged");
}

#[test]
fn the_pseudo_random_generator_gives_the_published_values() {
    let mut mix = SplitMix64(1_234_567);
    for value in [
        6_457_827_717_110_365_317,
        3_203_168_211_198_807_973,
        9_817_491_932_198_370_423,
    ] {
        assert_eq!(mix.next(), value);
    }
}
