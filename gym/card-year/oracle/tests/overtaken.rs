// lane: a6-oracle
//! Payments that a higher payment number has overtaken, seen through the oracle's public interface:
//! the worked cases T1 to T12 of `rules-design.md` §10.4 with every value they state, the reach of five
//! numbers at every distance (§5.6), and the five bits of `payments_owed` beside the sum of a window
//! (§4.4). T12 has the payments of payment case P11 (`proof-design.md` §9.3) at version 3.
//!
//! What a payment must do is worked out here from the list of the numbers an account has sent, never
//! from the bits a slot holds.

mod support;

use nc_gym_card_oracle::{Model, Outcome, Params};
use support::*;

const NOTHING: Outcome = Outcome {
    egress: false,
    dead_letter: None,
    checkpoint: false,
};

fn model(world: &World, rules_version: u32, fees: [u32; 2]) -> Model {
    let params = Params {
        accounts: world.accounts,
        start_day: world.start_day,
        days: world.days,
        approvals: world.approvals,
        issuers: world.issuers,
        rules_version,
        run_tag: 0xFEED_0000_0000_0005,
        late_fee_first: fees[0],
        late_fee_repeat: fees[1],
        hold_days: 7,
    };
    Model::new(&params).expect("accepted parameters")
}

const FEES: [u32; 2] = [3_000, 4_100];

// ---- the worked cases -----------------------------------------------------------------------------

/// The column "Outcome" of the first table of §10.4.
#[derive(Clone, Copy, Debug, PartialEq)]
enum Fate {
    Taken,
    OutOfTurn,
    Lost,
    Repeat,
}
use Fate::*;

/// A row of the first table: day of January, hour, minute and second; number; amount; outcome;
/// `payments_window`, `payments_owed` and `payment_next` directly after it.
type Paid = ([u64; 4], u16, i64, Fate, u64, u64, u16);

/// A row of the second table: day of January and hour of the TICK; `cycle_payments`, `posted_balance`,
/// `payments_owed`, `past_due`, `cycle_late_fee`.
type Credited = ([u64; 2], i64, i64, u64, u8, u16);

struct Case {
    name: &'static str,
    purchase: i64,
    payments: &'static [Paid],
    credited: &'static [Credited],
    /// The third table, on S1: `payments`, `late_fee`, `new_balance`, `minimum_due`, `flags`.
    s1: (i64, u16, i64, u32, u8),
    /// The third table, on LEDGER slot 3 at the end: `payments_owed`, `payment_next`, `past_due`,
    /// `cycle_late_fee`, `posted_balance`.
    end: (u64, u16, u8, u16, i64),
}

const CASES: [Case; 15] = [
    // @spec NC-GYM-CARD-RULES-AUTH-058
    Case {
        name: "T1",
        purchase: 600_000,
        payments: &[
            ([10, 12, 10, 0], 1, 1_000, Taken, 1_000, 1, 2),
            ([10, 12, 20, 0], 0, 6_000, OutOfTurn, 7_000, 0, 2),
        ],
        credited: &[([10, 13], 7_000, 593_000, 0, 0, 0)],
        s1: (7_000, 0, 593_000, 5_930, 0),
        end: (0, 2, 1, 3_000, 596_000),
    },
    // @spec NC-GYM-CARD-RULES-AUTH-059
    Case {
        name: "T2",
        purchase: 600_000,
        payments: &[
            ([10, 12, 10, 0], 6, 1_000, Taken, 1_000, 31, 7),
            ([10, 12, 20, 0], 5, 2_000, OutOfTurn, 3_000, 30, 7),
            ([10, 12, 30, 0], 1, 4_000, OutOfTurn, 7_000, 14, 7),
            ([10, 12, 40, 0], 0, 8_000, Lost, 7_000, 14, 7),
        ],
        credited: &[([10, 13], 7_000, 593_000, 14, 0, 0)],
        s1: (7_000, 0, 593_000, 5_930, 0),
        end: (14, 7, 1, 3_000, 596_000),
    },
    // @spec NC-GYM-CARD-RULES-AUTH-060
    Case {
        name: "T3a",
        purchase: 600_000,
        payments: &[
            ([10, 12, 10, 0], 9, 1_000, Taken, 1_000, 31, 10),
            ([10, 12, 20, 0], 15, 2_000, Taken, 3_000, 31, 16),
            ([10, 12, 30, 0], 10, 4_000, OutOfTurn, 7_000, 15, 16),
        ],
        credited: &[([10, 13], 7_000, 593_000, 15, 0, 0)],
        s1: (7_000, 0, 593_000, 5_930, 0),
        end: (15, 16, 1, 3_000, 596_000),
    },
    // @spec NC-GYM-CARD-RULES-AUTH-061
    Case {
        name: "T3b",
        purchase: 600_000,
        payments: &[
            ([10, 12, 10, 0], 9, 1_000, Taken, 1_000, 31, 10),
            ([10, 12, 20, 0], 16, 2_000, Taken, 3_000, 31, 17),
            ([10, 12, 30, 0], 10, 4_000, Lost, 3_000, 31, 17),
        ],
        credited: &[([10, 13], 3_000, 597_000, 31, 0, 0)],
        s1: (3_000, 3_000, 600_000, 9_000, 1),
        end: (31, 17, 1, 4_100, 604_100),
    },
    // @spec NC-GYM-CARD-RULES-AUTH-062
    Case {
        name: "T4",
        purchase: 600_000,
        payments: &[
            ([10, 12, 10, 0], 0, 1_000, Taken, 1_000, 0, 1),
            ([11, 12, 10, 0], 2, 1_000, Taken, 1_000, 1, 3),
            ([12, 12, 10, 0], 3, 1_000, Taken, 1_000, 2, 4),
            ([13, 12, 10, 0], 4, 1_000, Taken, 1_000, 4, 5),
            ([14, 12, 10, 0], 5, 1_000, Taken, 1_000, 8, 6),
            ([15, 12, 10, 0], 6, 1_000, Taken, 1_000, 16, 7),
            ([16, 12, 10, 0], 7, 1_000, Taken, 1_000, 0, 8),
        ],
        credited: &[([16, 13], 7_000, 593_000, 0, 0, 0)],
        s1: (7_000, 0, 593_000, 5_930, 0),
        end: (0, 8, 1, 3_000, 596_000),
    },
    // @spec NC-GYM-CARD-RULES-AUTH-063
    Case {
        name: "T5",
        purchase: 600_000,
        payments: &[
            ([10, 12, 10, 0], 0, 1_000, Taken, 1_000, 0, 1),
            ([10, 12, 11, 0], 2, 2_000, Taken, 3_000, 1, 3),
            ([10, 12, 12, 0], 5, 4_000, Taken, 7_000, 11, 6),
            ([10, 12, 13, 0], 1, 8_000, OutOfTurn, 15_000, 3, 6),
            ([10, 12, 14, 0], 4, 16_000, OutOfTurn, 31_000, 2, 6),
            ([10, 12, 15, 0], 3, 32_000, OutOfTurn, 63_000, 0, 6),
        ],
        credited: &[([10, 13], 63_000, 537_000, 0, 0, 0)],
        s1: (63_000, 0, 537_000, 5_370, 0),
        end: (0, 6, 1, 3_000, 540_000),
    },
    // @spec NC-GYM-CARD-RULES-AUTH-064
    Case {
        name: "T6a",
        purchase: 600_000,
        payments: &[
            ([10, 12, 10, 0], 1, 1_000, Taken, 1_000, 1, 2),
            ([24, 23, 59, 59], 0, 6_000, OutOfTurn, 6_000, 0, 2),
        ],
        credited: &[
            ([10, 13], 1_000, 599_000, 1, 0, 0),
            ([25, 0], 7_000, 593_000, 0, 0, 0),
        ],
        s1: (7_000, 0, 593_000, 5_930, 0),
        end: (0, 2, 1, 3_000, 596_000),
    },
    // @spec NC-GYM-CARD-RULES-AUTH-065
    Case {
        name: "T6b",
        purchase: 600_000,
        payments: &[
            ([10, 12, 10, 0], 1, 1_000, Taken, 1_000, 1, 2),
            ([25, 0, 0, 1], 0, 6_000, OutOfTurn, 6_000, 0, 2),
        ],
        credited: &[
            ([10, 13], 1_000, 599_000, 1, 0, 0),
            ([25, 0], 1_000, 602_000, 1, 1, 3_000),
            ([25, 1], 7_000, 596_000, 0, 1, 3_000),
        ],
        s1: (7_000, 3_000, 596_000, 8_960, 1),
        end: (0, 2, 1, 4_100, 600_100),
    },
    // @spec NC-GYM-CARD-RULES-AUTH-066
    Case {
        name: "T7",
        purchase: 600_000,
        payments: &[
            ([10, 12, 10, 0], 1, 1_000, Taken, 1_000, 1, 2),
            ([11, 9, 10, 0], 0, 6_000, OutOfTurn, 6_000, 0, 2),
        ],
        credited: &[
            ([10, 13], 1_000, 599_000, 1, 0, 0),
            ([11, 10], 7_000, 593_000, 0, 0, 0),
        ],
        s1: (7_000, 0, 593_000, 5_930, 0),
        end: (0, 2, 1, 3_000, 596_000),
    },
    // @spec NC-GYM-CARD-RULES-AUTH-067
    Case {
        name: "T8",
        purchase: 600_000,
        payments: &[
            ([11, 0, 0, 0], 1, 1_000, Taken, 1_000, 1, 2),
            ([11, 0, 30, 0], 0, 6_000, OutOfTurn, 7_000, 0, 2),
        ],
        credited: &[([11, 1], 7_000, 593_000, 0, 0, 0)],
        s1: (7_000, 0, 593_000, 5_930, 0),
        end: (0, 2, 1, 3_000, 596_000),
    },
    // @spec NC-GYM-CARD-RULES-AUTH-068
    Case {
        name: "T9a",
        purchase: 600_000,
        payments: &[
            ([10, 12, 10, 0], 2, 1_000, Taken, 1_000, 3, 3),
            ([10, 12, 20, 0], 0, 2_000, OutOfTurn, 3_000, 1, 3),
            ([10, 12, 30, 0], 1, 3_000, OutOfTurn, 6_000, 0, 3),
        ],
        credited: &[([10, 13], 6_000, 594_000, 0, 0, 0)],
        s1: (6_000, 0, 594_000, 5_940, 0),
        end: (0, 3, 1, 3_000, 597_000),
    },
    // @spec NC-GYM-CARD-RULES-AUTH-069
    Case {
        name: "T9b",
        purchase: 600_000,
        payments: &[
            ([10, 12, 10, 0], 2, 1_000, Taken, 1_000, 3, 3),
            ([10, 12, 20, 0], 1, 3_000, OutOfTurn, 4_000, 2, 3),
            ([10, 12, 30, 0], 0, 2_000, OutOfTurn, 6_000, 0, 3),
        ],
        credited: &[([10, 13], 6_000, 594_000, 0, 0, 0)],
        s1: (6_000, 0, 594_000, 5_940, 0),
        end: (0, 3, 1, 3_000, 597_000),
    },
    // @spec NC-GYM-CARD-RULES-AUTH-070
    Case {
        name: "T10",
        purchase: 600_000,
        payments: &[
            ([10, 12, 10, 0], 1, 1_000, Taken, 1_000, 1, 2),
            ([10, 12, 20, 0], 0, 6_000, OutOfTurn, 7_000, 0, 2),
            ([10, 12, 30, 0], 0, 6_000, Repeat, 7_000, 0, 2),
            ([10, 12, 40, 0], 0, 9_000, Repeat, 7_000, 0, 2),
            ([10, 12, 50, 0], 1, 1_000, Repeat, 7_000, 0, 2),
        ],
        credited: &[([10, 13], 7_000, 593_000, 0, 0, 0)],
        s1: (7_000, 0, 593_000, 5_930, 0),
        end: (0, 2, 1, 3_000, 596_000),
    },
    // @spec NC-GYM-CARD-RULES-AUTH-071
    Case {
        name: "T11",
        purchase: 600_000,
        payments: &[
            ([10, 12, 10, 0], 65_534, 1_000, Taken, 1_000, 31, 65_535),
            ([10, 12, 20, 0], 65_533, 2_000, OutOfTurn, 3_000, 30, 65_535),
            ([10, 12, 30, 0], 65_529, 4_000, OutOfTurn, 7_000, 14, 65_535),
            ([10, 12, 40, 0], 65_528, 8_000, Lost, 7_000, 14, 65_535),
        ],
        credited: &[([10, 13], 7_000, 593_000, 14, 0, 0)],
        s1: (7_000, 0, 593_000, 5_930, 0),
        end: (14, 65_535, 1, 3_000, 596_000),
    },
    // @spec NC-GYM-CARD-RULES-AUTH-072
    Case {
        name: "T12",
        purchase: 30_000,
        payments: &[
            ([10, 12, 10, 0], 5, 2_500, Taken, 2_500, 31, 6),
            ([10, 12, 20, 0], 3, 1_000, OutOfTurn, 3_500, 29, 6),
            ([10, 12, 30, 0], 4, 1_000, OutOfTurn, 4_500, 28, 6),
        ],
        credited: &[([10, 13], 4_500, 25_500, 28, 0, 0)],
        s1: (4_500, 0, 25_500, 2_500, 0),
        end: (28, 6, 1, 2_500, 28_000),
    },
];

/// January and February 2028: account 0 has LEDGER slot 3, STATEMENT 5 and 6, its first APPROVAL is 9.
const TWO_MONTHS: World = PAYMENT_EXAMPLE;

impl Case {
    /// The stream in order, each record with the row of the payment it is. In T8 payment 1 stands
    /// between a TICK and its CHECKPOINT; every other leg follows all control records of its instant.
    fn records(&self) -> Vec<(Record, Option<&'static Paid>)> {
        let world = &TWO_MONTHS;
        let mut timed = vec![((0, 0), open(world, 0, 1_000_000, 1), None)];
        for hour in 0..=60 * 24 {
            let at = world.at(hour * 3_600);
            timed.push(((at, 0), control(TICK, hour + 1, at), None));
            if hour % 24 == 0 {
                timed.push(((at, 2), control(CHECKPOINT, 1 + hour / 24, at), None));
            }
        }
        let [morning, afternoon] = [34_200, 54_900].map(|second| world.at(second));
        for (kind, at) in [(DECIDE, morning), (RECORD, morning), (CLEARING, afternoon)] {
            let record = leg_at(world, kind, 0, 0, self.purchase, at);
            timed.push(((at, 3), record, None));
        }
        for row in self.payments {
            let [day, hour, minute, second] = row.0;
            let at = world.at((day - 1) * 86_400 + hour * 3_600 + minute * 60 + second);
            let place = if row.0 == [11, 0, 0, 0] { 1 } else { 3 };
            let record = payment_at(world, 0, row.1, row.2, at);
            timed.push(((at, place), record, Some(row)));
        }
        timed.sort_by_key(|&(place, _, _)| place);
        timed
            .into_iter()
            .map(|(_, record, row)| (record, row))
            .collect()
    }

    fn s0(&self) -> StatementSlot {
        StatementSlot {
            purchases: self.purchase,
            new_balance: self.purchase,
            closing_day: 21_184,
            cut_day: 21_185,
            due_day: 21_207,
            purchase_count: 1,
            status: 1,
            minimum_due: if self.purchase == 30_000 {
                2_500
            } else {
                6_000
            },
            ..StatementSlot::default()
        }
    }

    fn s1(&self) -> StatementSlot {
        let (payments, late_fee, new_balance, minimum_due, flags) = self.s1;
        StatementSlot {
            previous_balance: self.purchase,
            new_balance,
            closing_day: 21_215,
            cut_day: 21_216,
            due_day: 21_238,
            cycle_index: 1,
            status: 1,
            flags,
            late_fee,
            minimum_due,
            payments,
            ..StatementSlot::default()
        }
    }
}

fn hour_of(world: &World, record: &Record) -> u64 {
    let mut stamp = [0; 8];
    stamp.copy_from_slice(&record[8..16]);
    (u64::from_le_bytes(stamp) - world.start_ns()) / (3_600 * SECOND_NS)
}

/// Pushes the stream of `case` at version 3 and compares every value §10.4 states for it, and after
/// every other record whatever follows from them. The purchase is cleared on its day, so versions
/// 4 and 5, which have all rules of version 3, show the same.
fn check(case: &Case) -> Model {
    check_at(5, case);
    check_at(4, case);
    check_at(3, case)
}

fn check_at(rules_version: u32, case: &Case) -> Model {
    let world = &TWO_MONTHS;
    let name = &format!("{} at version {rules_version}", case.name);
    let mut model = model(world, rules_version, FEES);
    // The payments of the window that is open, the owed numbers, and the next number, as last stated.
    let (mut window, mut owed, mut next) = (0, 0, 0);
    let (mut paid, mut credited, mut barriers) = (0, 0, 0);
    let mut before = slot(&model.slots(), 3);
    for (record, row) in case.records() {
        let outcome = model.push(&record);
        let expected = Outcome {
            egress: record[20] == DECIDE as u8 && record[22] == 1,
            checkpoint: record[22] == CHECKPOINT,
            ..NOTHING
        };
        assert_eq!(outcome, expected, "{name}");
        let table = model.slots();
        let ledger = slot(&table, 3);
        if let Some(&(at, number, _, fate, window_after, owed_after, next_after)) = row {
            let what = format!("{name}: payment {number} at {at:?}, {fate:?}");
            if matches!(fate, Lost | Repeat) {
                assert_eq!((window, owed, next), (window_after, owed_after, next_after));
                assert_eq!(ledger, before, "{what} changed the slot");
            }
            (window, owed, next) = (window_after, owed_after, next_after);
            let mut wanted = before;
            wanted[32..38].copy_from_slice(&six_bytes(window, owed));
            wanted[38..40].copy_from_slice(&next.to_le_bytes());
            assert_eq!(ledger, wanted, "{what}");
            paid += 1;
        }
        if record[22] == TICK {
            // What the window held, and nothing else, moves between the fields of the ledger.
            assert_eq!(ledger[32..38], six_bytes(0, owed), "{name}: a step");
            let hour = hour_of(world, &record);
            if hour == 32 * 24 {
                assert_eq!(i64_at(&ledger, 48), 0, "{name}: at the cut");
            } else {
                let sum = i64_at(&before, 48) + window as i64;
                assert_eq!(i64_at(&ledger, 48), sum, "{name}: credited at hour {hour}");
            }
            window = 0;
            for &(at, cycle_payments, posted_balance, stated_owed, past_due, fee) in case.credited {
                if (at[0] - 1) * 24 + at[1] != hour {
                    continue;
                }
                credited += 1;
                let mut wanted = LedgerSlot {
                    posted_balance,
                    cycles_closed: 1,
                    payment_next: next,
                    cycle_payments,
                    past_due,
                    ..LedgerSlot::default()
                }
                .bytes();
                wanted[32..38].copy_from_slice(&six_bytes(0, stated_owed));
                wanted[58..60].copy_from_slice(&fee.to_le_bytes());
                assert_eq!(ledger, wanted, "{name}: after the TICK of {at:?}");
            }
            let cut = |c: u32| slot(&table, 5 + c);
            if hour >= 24 {
                assert_eq!(cut(0), case.s0().bytes(), "{name}: S0");
            }
            if hour >= 32 * 24 {
                assert_eq!(cut(1), case.s1().bytes(), "{name}: S1");
            }
            if hour >= 16 {
                let open_to_buy = i64_at(&slot(&table, 1), 8);
                assert_eq!(open_to_buy, 1_000_000 - i64_at(&ledger, 0), "{name}");
            }
        } else {
            // A payment moves no balance and no credit before the step that ends its window.
            assert_eq!(
                (&ledger[..32], &ledger[40..]),
                (&before[..32], &before[40..])
            );
        }
        assert_eq!(ledger[32..38], six_bytes(window, owed), "{name}");
        assert_eq!(u16_at(&ledger, 38), next, "{name}");
        barriers += u32::from(record[22] == CHECKPOINT);
        before = ledger;
    }
    assert_eq!((paid, credited), (case.payments.len(), case.credited.len()));
    assert_eq!(barriers, 61);
    let (owed, payment_next, past_due, fee, posted_balance) = case.end;
    let mut wanted = LedgerSlot {
        posted_balance,
        cycles_closed: 2,
        payment_next,
        past_due,
        ..LedgerSlot::default()
    }
    .bytes();
    wanted[32..38].copy_from_slice(&six_bytes(0, owed));
    wanted[58..60].copy_from_slice(&fee.to_le_bytes());
    assert_eq!(before, wanted, "{name}: at the end");
    model
}

// @spec NC-GYM-CARD-RULES-AUTH-058, NC-GYM-CARD-RULES-AUTH-059, NC-GYM-CARD-RULES-AUTH-060
// @spec NC-GYM-CARD-RULES-AUTH-061, NC-GYM-CARD-RULES-AUTH-062, NC-GYM-CARD-RULES-AUTH-063
// @spec NC-GYM-CARD-RULES-AUTH-064, NC-GYM-CARD-RULES-AUTH-065, NC-GYM-CARD-RULES-AUTH-066
// @spec NC-GYM-CARD-RULES-AUTH-067, NC-GYM-CARD-RULES-AUTH-068, NC-GYM-CARD-RULES-AUTH-069
// @spec NC-GYM-CARD-RULES-AUTH-070, NC-GYM-CARD-RULES-AUTH-071, NC-GYM-CARD-RULES-AUTH-072
// @spec NC-GYM-CARD-RULES-AUTH-055, NC-GYM-CARD-RULES-AUTH-056, NC-GYM-CARD-RULES-AUTH-057
// @spec NC-GYM-CARD-RULES-AUTH-073, NC-GYM-CARD-RULES-AUTH-074, NC-GYM-CARD-RULES-AUTH-052
// @spec NC-GYM-CARD-RULES-SETTLE-060, NC-GYM-CARD-RULES-SETTLE-061, NC-GYM-CARD-RULES-SETTLE-062
// @spec NC-GYM-CARD-RULES-SETTLE-063, NC-GYM-CARD-RULES-SETTLE-065, NC-GYM-CARD-RULES-SETTLE-092
// @spec NC-GYM-CARD-RULES-SETTLE-093
macro_rules! worked_cases {
    ($($test:ident: $name:literal),* $(,)?) => {$(
        #[test]
        fn $test() {
            check(CASES.iter().find(|case| case.name == $name).expect("a case of §10.4"));
        }
    )*};
}
worked_cases! {
    t1_one_place_behind: "T1",
    t2_the_reach_of_five_numbers: "T2",
    t3a_ten_is_taken_after_fifteen: "T3a",
    t3b_ten_is_lost_after_sixteen: "T3b",
    t4_a_number_that_never_comes: "T4",
    t5_gaps_of_different_age: "T5",
    t6a_credited_by_the_step_that_closes_the_due_day: "T6a",
    t6b_one_second_after_that_step: "T6b",
    t7_across_settlement_steps: "T7",
    t8_between_a_tick_and_its_checkpoint: "T8",
    t9a_two_owed_numbers_the_lower_first: "T9a",
    t9b_two_owed_numbers_the_higher_first: "T9b",
    t10_repeats: "T10",
    t11_the_last_numbers: "T11",
    t12_the_numbers_5_3_and_4: "T12",
}

// @spec NC-GYM-CARD-RULES-WIRE-148, NC-GYM-CARD-RULES-AUTH-067
#[test]
fn t8_holds_the_sum_and_the_owed_number_together_in_the_stated_bytes_at_the_checkpoint() {
    let case = CASES.iter().find(|case| case.name == "T8").unwrap();
    let mut model = model(&TWO_MONTHS, 3, FEES);
    let mut epochs = 0;
    for (record, _) in case.records() {
        model.push(&record);
        epochs += u32::from(record[22] == CHECKPOINT);
        if epochs == 11 {
            break;
        }
    }
    let ledger = slot(&model.slots(), 3);
    assert_eq!(ledger[32..40], [0xE8, 0x03, 0, 0, 0, 0x08, 0x02, 0]);
    let all = u64_at(&ledger, 32) & 0xFFFF_FFFF_FFFF;
    assert_eq!(all, 8_796_093_023_208);
}

// @spec NC-GYM-CARD-RULES-AUTH-068, NC-GYM-CARD-RULES-AUTH-069
#[test]
fn t9_ends_with_the_same_table_in_either_order() {
    let [a, b] = ["T9a", "T9b"].map(|name| CASES.iter().find(|case| case.name == name).unwrap());
    assert_eq!(differences(&check(a).slots(), &check(b).slots()), []);
}

// @spec NC-GYM-CARD-RULES-SETTLE-093, NC-GYM-CARD-RULES-SETTLE-075, NC-GYM-CARD-RULES-STMT-050
#[test]
fn the_fee_of_t6b_does_not_come_when_payment_0_stands_before_payment_1() {
    let in_order = Case {
        name: "T6b in order",
        payments: &[
            ([10, 12, 5, 0], 0, 6_000, Taken, 6_000, 0, 1),
            ([10, 12, 10, 0], 1, 1_000, Taken, 7_000, 0, 2),
        ],
        credited: &[
            ([10, 13], 7_000, 593_000, 0, 0, 0),
            ([25, 0], 7_000, 593_000, 0, 0, 0),
        ],
        purchase: 600_000,
        s1: (7_000, 0, 593_000, 5_930, 0),
        end: (0, 2, 1, 3_000, 596_000),
    };
    check(&in_order);
}

// @spec NC-GYM-CARD-RULES-AUTH-051, NC-GYM-CARD-RULES-AUTH-053, NC-GYM-CARD-RULES-WIRE-138
#[test]
fn at_version_2_the_same_streams_lose_every_overtaken_payment() {
    for case in &CASES {
        let mut model = model(&TWO_MONTHS, 2, FEES);
        let (mut window, mut next) = (0, 0);
        let mut credited_by_the_due_day = 0;
        for (record, row) in case.records() {
            assert_eq!(model.push(&record).dead_letter, None);
            let table = model.slots();
            let ledger = slot(&table, 3);
            if let Some(&(_, number, amount, fate, ..)) = row {
                if fate == Taken {
                    window += amount as u64;
                    next = number + 1;
                }
            }
            if record[22] == TICK {
                window = 0;
                if hour_of(&TWO_MONTHS, &record) == 24 * 24 {
                    credited_by_the_due_day = i64_at(&ledger, 48);
                    let missed = credited_by_the_due_day < i64::from(case.s0().minimum_due);
                    assert_eq!(ledger[56], u8::from(missed), "{}", case.name);
                }
            }
            assert_eq!(ledger[32..38], six_bytes(window, 0), "{}", case.name);
            assert_eq!(u16_at(&ledger, 38), next, "{}", case.name);
            assert_eq!(ledger[57..], [0; 7], "{}", case.name);
        }
        // T1 and T12 are the two whose outcome at version 2 the text states.
        match case.name {
            "T1" => assert_eq!(credited_by_the_due_day, 1_000),
            "T12" => assert_eq!(credited_by_the_due_day, 2_500),
            _ => {}
        }
    }
}

// ---- every distance -------------------------------------------------------------------------------

/// One account, one statement, one approval: AUTH 1, LEDGER 2, STATEMENT 3, APPROVAL 4.
const ONE: World = World {
    accounts: 1,
    start_day: 21_184,
    days: 31,
    statements: 1,
    approvals: 1,
    issuers: 1,
};

/// The numbers one account has sent, in order, and what §5.6 and §4.4 make of them.
#[derive(Default)]
struct Sent(Vec<u16>);

impl Sent {
    fn highest(&self) -> Option<i64> {
        self.0.iter().max().map(|&number| i64::from(number))
    }
    fn came(&self, number: i64) -> bool {
        self.0.iter().any(|&sent| i64::from(sent) == number)
    }
    /// Whether the account's next payment is taken when it has this number.
    fn takes(&self, number: u16) -> bool {
        let number = i64::from(number);
        match self.highest() {
            None => true,
            Some(highest) if number > highest => true,
            Some(highest) => highest - number <= 5 && !self.came(number),
        }
    }
    /// `payments_owed`: the lowest bit is the number directly below the highest.
    fn owed(&self) -> u64 {
        let Some(highest) = self.highest() else {
            return 0;
        };
        (1..=5)
            .filter(|below| highest - below >= 0 && !self.came(highest - below))
            .map(|below| 1 << (below - 1))
            .sum()
    }
    fn next(&self) -> u16 {
        self.highest().map_or(0, |highest| highest as u16 + 1)
    }
}

/// Pushes payments with these numbers to a fresh account, the `k`-th of `2^k` cents, so that a sum
/// says which are in it. With `steps`, a TICK follows each of them.
fn send(numbers: &[u16], steps: bool) {
    let mut model = model(&ONE, 3, FEES);
    let mut sent = Sent::default();
    let (mut window, mut credited) = (0, 0);
    for (k, &number) in numbers.iter().enumerate() {
        let amount = 1 << k;
        let what = format!("{numbers:?}, the one at {k}");
        assert_eq!(
            model.push(&payment(&ONE, 0, number, amount)),
            NOTHING,
            "{what}"
        );
        if sent.takes(number) {
            window += amount;
        }
        sent.0.push(number);
        let mut ledger = LedgerSlot {
            posted_balance: -credited,
            payment_next: sent.next(),
            cycle_payments: credited,
            ..LedgerSlot::default()
        };
        let mut wanted = ledger.bytes();
        wanted[32..38].copy_from_slice(&six_bytes(window as u64, sent.owed()));
        assert_eq!(slot(&model.slots(), 2), wanted, "{what}");
        if steps {
            credited += window;
            window = 0;
            model.push(&control(TICK, 1, ONE.at(k as u64)));
            (ledger.posted_balance, ledger.cycle_payments) = (-credited, credited);
            let mut wanted = ledger.bytes();
            wanted[32..38].copy_from_slice(&six_bytes(0, sent.owed()));
            assert_eq!(slot(&model.slots(), 2), wanted, "{what}, after a step");
        }
    }
}

// @spec NC-GYM-CARD-RULES-AUTH-049, NC-GYM-CARD-RULES-AUTH-050, NC-GYM-CARD-RULES-AUTH-055
// @spec NC-GYM-CARD-RULES-AUTH-056, NC-GYM-CARD-RULES-AUTH-057, NC-GYM-CARD-RULES-AUTH-073
// @spec NC-GYM-CARD-RULES-AUTH-074, NC-GYM-CARD-RULES-WIRE-149, NC-GYM-CARD-RULES-SETTLE-092
// @spec NC-GYM-CARD-RULES-SETTLE-063
#[test]
fn every_order_of_four_of_eight_numbers_is_taken_as_the_text_says_with_and_without_steps_between() {
    // From 0, where some numbers below do not exist; across the byte of the number; up to the last.
    for first in [0, 252, 65_527] {
        for order in 0..8_u16.pow(4) {
            let numbers = [0, 3, 6, 9].map(|shift| first + (order >> shift & 7));
            send(&numbers, false);
            send(&numbers, true);
        }
    }
}

// @spec NC-GYM-CARD-RULES-AUTH-055, NC-GYM-CARD-RULES-AUTH-056, NC-GYM-CARD-RULES-AUTH-073
// @spec NC-GYM-CARD-RULES-AUTH-074
#[test]
fn a_payment_is_taken_up_to_five_below_the_highest_and_lost_from_six_below() {
    for highest in [10, 256, 65_534] {
        for below in 0..=10 {
            // Alone, and after the four numbers next to the highest have all come.
            send(&[highest, highest - below], false);
            let mut crowded = vec![highest - 4, highest - 3, highest - 2, highest - 1, highest];
            crowded.extend([highest - below; 2]);
            send(&crowded, false);
        }
        let mut model = model(&ONE, 3, FEES);
        for (number, window) in [
            (highest, 1),
            (highest - 6, 1),
            (highest - 5, 2),
            (highest - 5, 2),
        ] {
            model.push(&payment(&ONE, 0, number, 1));
            let six = slot(&model.slots(), 2);
            assert_eq!(u64_at(&six, 32) & 0x7FF_FFFF_FFFF, window, "{number}");
        }
    }
}

// @spec NC-GYM-CARD-RULES-AUTH-055, NC-GYM-CARD-RULES-AUTH-056, NC-GYM-CARD-RULES-AUTH-057
// @spec NC-GYM-CARD-RULES-WIRE-149
#[test]
fn long_pseudo_random_orders_are_taken_as_the_text_says() {
    let mix = &mut SplitMix64(0x0077);
    for _ in 0..3_000 {
        let mut highest = mix.below(20);
        let numbers: Vec<u16> = (0..20)
            .map(|_| {
                let number = if mix.one_in(3) {
                    highest + 1 + mix.below(8) * mix.below(2)
                } else {
                    highest.saturating_sub(mix.below(8))
                };
                highest = highest.max(number);
                number as u16
            })
            .collect();
        send(&numbers, mix.one_in(2));
    }
}

// ---- the two fields of the six bytes --------------------------------------------------------------

// @spec NC-GYM-CARD-RULES-WIRE-148, NC-GYM-CARD-RULES-WIRE-126, NC-GYM-CARD-RULES-WIRE-023
#[test]
fn all_payments_an_account_can_make_are_taken_in_blocks_of_six_from_the_highest_down() {
    let mut model = model(&ONE, 3, FEES);
    let order = (0..=65_534_u32).map(|k| ((k - k % 6 + 5).min(65_534) - k % 6) as u16);
    let mut taken = 0;
    for number in order {
        assert_eq!(model.push(&payment(&ONE, 0, number, MAX_AMOUNT)), NOTHING);
        taken += 1;
        if taken == 43 {
            // 0 to 41 and 47: 4,299,999,957 is 0x1_004C_CAD5, and 46 to 42 are owed.
            let ledger = slot(&model.slots(), 2);
            assert_eq!(ledger[32..40], [0xD5, 0xCA, 0x4C, 0, 1, 0xF8, 48, 0]);
        }
    }
    let ledger = slot(&model.slots(), 2);
    assert_eq!(ledger[32..38], six_bytes(6_553_499_934_465, 0));
    assert_eq!(u16_at(&ledger, 38), 65_535);
    assert_eq!(model.push(&control(TICK, 1, ONE.at(0))), NOTHING);
    let expected = LedgerSlot {
        posted_balance: -6_553_499_934_465,
        payment_next: 65_535,
        cycle_payments: 6_553_499_934_465,
        ..LedgerSlot::default()
    };
    assert_eq!(slot(&model.slots(), 2), expected.bytes());
}

// @spec NC-GYM-CARD-RULES-WIRE-145, NC-GYM-CARD-RULES-WIRE-146, NC-GYM-CARD-RULES-WIRE-149
#[test]
fn a_number_left_out_and_never_sent_is_all_that_tells_version_3_from_version_2_without_fees() {
    let world = &TWO_MONTHS;
    let mut models = [2, 3].map(|rules_version| model(world, rules_version, [0, 0]));
    let mut stream = vec![open(world, 0, 1_000_000, 1)];
    for day in 0..=60 {
        stream.push(control(TICK, day + 1, world.at(day * 86_400)));
        // 1, 3, 5, … : every other number is left out.
        if day < 60 {
            stream.push(payment(world, 0, 2 * day as u16 + 1, 700));
        }
    }
    for (step, record) in stream.iter().enumerate() {
        let [two, three] = &mut models;
        assert_eq!(two.push(record), three.push(record));
        let differ = differences(&two.slots(), &three.slots());
        // The owed numbers are in the highest bits of byte 37.
        let owed = if step >= 2 { vec![(3, 37)] } else { vec![] };
        assert_eq!(differ, owed, "record {step}");
        assert_eq!(slot(&two.slots(), 3)[37], 0);
    }
}
