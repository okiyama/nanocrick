// lane: oracle-intake
//! Tests that need the inside of the model: slot states that only settlement can produce, written into
//! the table by hand from the layouts of `rules-design.md` §4, and parameter sets whose table no
//! machine should have to hold.

mod limit;
#[path = "../tests/support/mod.rs"]
mod support;

use crate::plan::Plan;
use crate::record::{crc32, Verdict};
use crate::{zeroed, DeadLetter, Model, Outcome, Params};
use support::*;

const DROPPED: Outcome = Outcome {
    egress: false,
    dead_letter: None,
    checkpoint: false,
};
const EMITTED: Outcome = Outcome {
    egress: true,
    dead_letter: None,
    checkpoint: false,
};

fn params(world: &World) -> Params {
    Params {
        accounts: world.accounts,
        start_day: world.start_day,
        days: world.days,
        approvals: world.approvals,
        issuers: world.issuers,
        rules_version: 1,
        run_tag: 1,
        late_fee_first: 3_000,
        late_fee_repeat: 4_100,
        hold_days: 7,
    }
}

/// A model whose slot `id` holds `bytes` and whose every other byte is 0xA5.
fn holding(world: &World, id: u32, bytes: [u8; 64]) -> Model {
    let mut model = Model::new(&params(world)).expect("accepted parameters");
    model.table.fill(0xA5);
    let start = id as usize * 64;
    model.table[start..start + 64].copy_from_slice(&bytes);
    model
}

/// Slot `id` holds `bytes` and no other slot changed.
fn assert_holds(model: &Model, id: u32, bytes: [u8; 64], name: &str) {
    let table = model.slots();
    assert_eq!(slot(&table, id), bytes, "{name}");
    let elsewhere = table
        .iter()
        .enumerate()
        .filter(|(at, _)| at / 64 != id as usize);
    assert!(
        elsewhere.into_iter().all(|(_, &byte)| byte == 0xA5),
        "{name}: another slot changed"
    );
}

// @spec NC-GYM-CARD-RULES-WIRE-034
#[test]
fn the_crc_of_the_nine_check_digits_is_the_published_one() {
    assert_eq!(crc32(b"123456789"), 0xCBF4_3926);
}

// @spec NC-GYM-CARD-RULES-WIRE-007, NC-GYM-CARD-RULES-WIRE-008, NC-GYM-CARD-RULES-WIRE-030
#[test]
fn the_plan_accepts_the_largest_tables_up_to_the_bound_and_refuses_the_next_one() {
    let slice = Params {
        accounts: 0,
        start_day: 21_184,
        days: 31,
        approvals: 0,
        issuers: 65_535,
        rules_version: 1,
        run_tag: u64::MAX,
        late_fee_first: 3_000,
        late_fee_repeat: 4_100,
        hold_days: 7,
    };
    // `1 + A × (2 + C + N)` with C = 1. No product of an accepted width equals 2^32 - 2, so the bound
    // itself is out of reach; 464,773 × 9,241 comes one slot short of it.
    let accepted = [
        (464_773, 9_238, 4_294_967_294),
        (65_536, 65_532, 4_294_901_761),
    ];
    for (accounts, approvals, slot_count) in accepted {
        let plan = Plan::derive(&Params {
            accounts,
            approvals,
            ..slice
        })
        .expect("within the bound");
        assert_eq!((plan.statements, plan.slot_count), (1, slot_count));
    }
    for (accounts, approvals) in [
        (65_537, 65_532),
        (464_774, 9_238),
        (1 << 30, 1),
        (u32::MAX, 65_535),
    ] {
        let refused = Params {
            accounts,
            approvals,
            ..slice
        };
        assert!(Plan::derive(&refused).is_err(), "{refused:?}");
    }
    let year = Params {
        accounts: 1_000_000,
        days: 366,
        approvals: 4_280,
        ..slice
    };
    let plan = Plan::derive(&year).expect("within the bound");
    assert_eq!((plan.statements, plan.slot_count), (12, 4_294_000_001));
    assert!(Plan::derive(&Params {
        approvals: 4_281,
        ..year
    })
    .is_err());
}

// @spec NC-GYM-CARD-PROOF-207
#[test]
fn a_table_that_cannot_be_allocated_is_an_error_that_names_a_and_n_and_no_abort() {
    assert_eq!(zeroed(128), Ok(vec![0; 128]));
    // Beyond the address space of any machine, so nothing is ever reserved. The second is also beyond
    // what a `Vec` may hold.
    for bytes in [1 << 62, u64::MAX] {
        let message = zeroed(bytes).expect_err("no machine has this much memory");
        assert!(message.starts_with("A and N "), "{message}");
    }
}

// @spec NC-GYM-CARD-RULES-WIRE-052, NC-GYM-CARD-RULES-WIRE-053, NC-GYM-CARD-RULES-WIRE-054
#[test]
fn a_tick_that_passes_the_host_checks_is_accepted_at_any_time_with_any_number_and_without_a_crc() {
    let model = Model::new(&params(&SMALL)).expect("accepted parameters");
    for timestamp_ns in [
        0,
        SMALL.at(0) - 1,
        SMALL.at(0),
        SMALL.end_ns(),
        SMALL.end_ns() + 1,
        u64::MAX,
    ] {
        for sequence_id in [0, 1, u64::MAX] {
            let tick = control(TICK, sequence_id, timestamp_ns);
            assert_eq!(model.judge(&tick), Verdict::Tick { timestamp_ns });
            assert_eq!(
                model.judge(&without_crc(&tick)),
                Verdict::Tick { timestamp_ns }
            );
            let faulty = with(&tick, 16, &[1]);
            let expected = Verdict::Rejected(DeadLetter {
                reason: 10,
                op_index: 0xFF,
            });
            assert_eq!(model.judge(&faulty), expected);
        }
    }
}

// @spec NC-GYM-CARD-RULES-AUTH-001, NC-GYM-CARD-RULES-AUTH-002, NC-GYM-CARD-RULES-AUTH-003
// @spec NC-GYM-CARD-RULES-AUTH-004, NC-GYM-CARD-RULES-AUTH-005, NC-GYM-CARD-RULES-AUTH-006
// @spec NC-GYM-CARD-RULES-AUTH-007, NC-GYM-CARD-RULES-WIRE-021
#[test]
fn an_opening_adds_its_limit_to_what_the_postings_left_and_keeps_the_window() {
    let used = AuthSlot {
        window_base: 7,
        window_next: 19,
        open_to_buy: -40_000,
        decision_log: 0x0000_4300_0000_0334,
        holds_window: 123,
        ..AuthSlot::default()
    };
    let rows = [
        ("postings before the opening", used, 10_000),
        (
            "postings above the limit",
            AuthSlot {
                open_to_buy: -50_001,
                ..used
            },
            -1,
        ),
        (
            "postings of more than 32 bits",
            AuthSlot {
                open_to_buy: -6_000_000_000,
                ..used
            },
            -5_999_950_000,
        ),
        // Out of reach of any stream; the line on wrapping covers it all the same.
        (
            "a sum that wraps",
            AuthSlot {
                open_to_buy: i64::MAX,
                ..used
            },
            i64::MIN + 49_999,
        ),
    ];
    for (name, before, open_to_buy) in rows {
        let mut model = holding(&SMALL, 2, before.bytes());
        assert_eq!(model.push(&open(&SMALL, 1, 50_000, 17)), DROPPED, "{name}");
        let after = AuthSlot {
            status: 1,
            cycle_day: 17,
            credit_limit: 50_000,
            open_to_buy,
            ..before
        };
        assert_holds(&model, 2, after.bytes(), name);
        assert_eq!(
            model.push(&open(&SMALL, 1, 60_000, 18)),
            DROPPED,
            "{name}, again"
        );
        assert_holds(&model, 2, after.bytes(), "a second opening changes nothing");
    }
}

/// Account 1 of `SMALL` in a later window: requests 0 to 9 decided for good, 10 approved for 30,000 and
/// 11 declined in this one, 20,000 left.
const LATER: AuthSlot = AuthSlot {
    status: 1,
    cycle_day: 5,
    window_base: 10,
    window_next: 12,
    open_to_buy: 50_000,
    decision_log: 0x21,
    credit_limit: 90_000,
    holds_window: 30_000,
    request_limit: 0,
    cycle_requests: 0,
    limit_next: 0,
};

/// `LATER` after request `n` was logged as `log` and `held` cents were added to the window's holds.
fn decided(before: AuthSlot, log: u64, next: u16, held: u32) -> AuthSlot {
    AuthSlot {
        decision_log: before.decision_log | log,
        window_next: next,
        holds_window: before.holds_window + held,
        ..before
    }
}

// @spec NC-GYM-CARD-RULES-AUTH-008, NC-GYM-CARD-RULES-AUTH-009, NC-GYM-CARD-RULES-AUTH-010
// @spec NC-GYM-CARD-RULES-AUTH-011, NC-GYM-CARD-RULES-AUTH-012, NC-GYM-CARD-RULES-AUTH-013
// @spec NC-GYM-CARD-RULES-AUTH-014, NC-GYM-CARD-RULES-AUTH-015, NC-GYM-CARD-RULES-AUTH-016
// @spec NC-GYM-CARD-RULES-AUTH-017, NC-GYM-CARD-RULES-AUTH-018, NC-GYM-CARD-RULES-AUTH-019
// @spec NC-GYM-CARD-RULES-AUTH-020, NC-GYM-CARD-RULES-AUTH-021, NC-GYM-CARD-RULES-AUTH-022
// @spec NC-GYM-CARD-RULES-AUTH-023, NC-GYM-CARD-RULES-AUTH-025, NC-GYM-CARD-RULES-AUTH-026
// @spec NC-GYM-CARD-RULES-AUTH-027, NC-GYM-CARD-RULES-AUTH-028, NC-GYM-CARD-RULES-AUTH-029
// @spec NC-GYM-CARD-RULES-AUTH-030, NC-GYM-CARD-RULES-AUTH-031, NC-GYM-CARD-RULES-WIRE-107
#[test]
fn a_decision_leg_in_a_later_window_does_what_its_row_of_the_tables_says() {
    let closed = AuthSlot {
        status: 0,
        cycle_day: 0,
        credit_limit: 0,
        open_to_buy: 0,
        ..LATER
    };
    let ahead = AuthSlot {
        window_next: 40,
        ..LATER
    };
    let left = |open_to_buy| AuthSlot {
        open_to_buy,
        ..LATER
    };
    let full = AuthSlot {
        decision_log: 0x4321_4321_4301_4321,
        window_next: 26,
        ..LATER
    };
    // (name, slot before, request number, amount, issuer, slot after, code: 0 when no decision is taken)
    let rows = [
        ("just below the window", LATER, 9, 1, 2, LATER, 0),
        ("the first request of all", LATER, 0, 1, 2, LATER, 0),
        ("below the window, wrong issuer", LATER, 9, 1, 1, LATER, 0),
        ("below the window, not open", closed, 9, 1, 2, closed, 0),
        ("repeats an approval", LATER, 10, 30_000, 2, LATER, 0),
        (
            "repeats a decline with an amount that would pass",
            LATER,
            11,
            1,
            2,
            LATER,
            0,
        ),
        (
            "repeats an approval with another issuer",
            LATER,
            10,
            1,
            1,
            LATER,
            0,
        ),
        (
            "exactly what is left",
            LATER,
            12,
            20_000,
            2,
            decided(LATER, 0x100, 13, 20_000),
            1,
        ),
        (
            "a cent more",
            LATER,
            12,
            20_001,
            2,
            decided(LATER, 0x200, 13, 0),
            2,
        ),
        (
            "leaves a gap",
            LATER,
            14,
            1,
            2,
            decided(LATER, 0x1_0000, 15, 1),
            1,
        ),
        (
            "the sixteenth entry",
            LATER,
            25,
            1,
            2,
            decided(LATER, 1 << 60, 26, 1),
            1,
        ),
        (
            "the sixteenth entry, declined",
            LATER,
            25,
            1,
            1,
            decided(LATER, 4 << 60, 26, 0),
            4,
        ),
        (
            "a seventeenth",
            LATER,
            26,
            1,
            2,
            decided(LATER, 0, 27, 0),
            0,
        ),
        (
            "the last request number",
            LATER,
            39,
            1,
            2,
            decided(LATER, 0, 40, 0),
            0,
        ),
        (
            "beyond the log, not open",
            closed,
            26,
            1,
            2,
            decided(closed, 0, 27, 0),
            0,
        ),
        (
            "beyond the log, below the highest offered",
            ahead,
            27,
            1,
            2,
            ahead,
            0,
        ),
        (
            "in the log, below the highest offered",
            ahead,
            12,
            1,
            2,
            decided(ahead, 0x100, 40, 1),
            1,
        ),
        (
            "the one free entry among fifteen",
            full,
            15,
            1,
            2,
            decided(full, 0x10_0000, 26, 1),
            1,
        ),
        (
            "wrong issuer",
            LATER,
            12,
            1,
            1,
            decided(LATER, 0x400, 13, 0),
            4,
        ),
        ("issuer 0", LATER, 12, 1, 0, decided(LATER, 0x400, 13, 0), 4),
        (
            "wrong issuer and too much",
            LATER,
            12,
            20_001,
            1,
            decided(LATER, 0x400, 13, 0),
            4,
        ),
        (
            "wrong issuer and not open",
            closed,
            12,
            1,
            1,
            decided(closed, 0x400, 13, 0),
            4,
        ),
        (
            "not open",
            closed,
            12,
            1,
            2,
            decided(closed, 0x300, 13, 0),
            3,
        ),
        (
            "nothing left",
            left(30_000),
            12,
            1,
            2,
            decided(left(30_000), 0x200, 13, 0),
            2,
        ),
        (
            "holds above what is left",
            left(10_000),
            12,
            1,
            2,
            decided(left(10_000), 0x200, 13, 0),
            2,
        ),
        (
            "minus one cent",
            left(-1),
            12,
            1,
            2,
            decided(left(-1), 0x200, 13, 0),
            2,
        ),
        (
            "minus one cent, the largest amount",
            left(-1),
            12,
            MAX_AMOUNT,
            2,
            decided(left(-1), 0x200, 13, 0),
            2,
        ),
        (
            "a debt whose low 32 bits look like credit",
            left(50_000 - (1 << 32)),
            12,
            1,
            2,
            decided(left(50_000 - (1 << 32)), 0x200, 13, 0),
            2,
        ),
    ];
    for (name, before, n, amount, issuer, after, code) in rows {
        let mut model = holding(&SMALL, 2, before.bytes());
        let record = with(
            &leg(&SMALL, DECIDE, 1, n, amount),
            78,
            &u16::to_le_bytes(issuer),
        );
        assert_eq!(
            model.push(&record),
            if code == 1 { EMITTED } else { DROPPED },
            "{name}"
        );
        assert_holds(&model, 2, after.bytes(), name);
        if code != 0 {
            let written = u64_at(&after.bytes(), 16) >> (4 * (n - 10)) & 0xF;
            assert_eq!(
                written, code,
                "{name}: the row of this test names the code it logs"
            );
        }
    }
}

// @spec NC-GYM-CARD-RULES-WIRE-024, NC-GYM-CARD-RULES-AUTH-018, NC-GYM-CARD-RULES-AUTH-028
#[test]
fn sixteen_approvals_of_the_largest_amount_fit_the_holds_of_a_window() {
    // More credit than one opening can give, so that the field, not the limit, is what is tested.
    let before = AuthSlot {
        status: 1,
        cycle_day: 1,
        open_to_buy: 1_599_999_984,
        ..AuthSlot::default()
    };
    let mut model = holding(&SMALL, 2, before.bytes());
    for n in 0..16 {
        assert_eq!(
            model.push(&leg(&SMALL, DECIDE, 1, n, MAX_AMOUNT)),
            EMITTED,
            "request {n}"
        );
    }
    let after = AuthSlot {
        decision_log: 0x1111_1111_1111_1111,
        window_next: 16,
        holds_window: 1_599_999_984,
        ..before
    };
    assert_holds(&model, 2, after.bytes(), "sixteen approvals");
}

// @spec NC-GYM-CARD-RULES-WIRE-117, NC-GYM-CARD-RULES-AUTH-010, NC-GYM-CARD-RULES-AUTH-017
#[test]
fn the_window_at_the_top_of_the_request_numbers_is_compared_without_overflow() {
    let world = World {
        accounts: 1,
        approvals: 65_535,
        ..SMALL
    };
    let at = |base| AuthSlot {
        status: 1,
        cycle_day: 1,
        window_base: base,
        window_next: base,
        open_to_buy: 100,
        ..AuthSlot::default()
    };
    // (window_base, request number, code logged or 0)
    let rows = [
        (65_530, 65_534, 1),
        (65_530, 65_530, 1),
        (65_530, 65_529, 0),
        (65_530, 9, 0), // below 65,530 + 16 taken in 16 bits
        (65_519, 65_534, 1),
        (65_518, 65_534, 0),
        (65_535, 65_534, 0),
    ];
    for (base, n, code) in rows {
        let name = format!("request {n} in the window from {base}");
        let before = at(base);
        let mut model = holding(&world, 1, before.bytes());
        let outcome = model.push(&leg(&world, DECIDE, 0, n, 7));
        assert_eq!(outcome, if code == 1 { EMITTED } else { DROPPED }, "{name}");
        let after = if n < u32::from(base) {
            before
        } else if code == 0 {
            decided(before, 0, n as u16 + 1, 0)
        } else {
            decided(before, 1 << (4 * (n - u32::from(base))), n as u16 + 1, 7)
        };
        assert_holds(&model, 1, after.bytes(), &name);
    }
}

/// Every settlement side an APPROVAL slot can show, reachable or not, with every byte distinct.
fn settled_sides() -> Vec<ApprovalSlot> {
    let mut sides = Vec::new();
    for state in 0..=3 {
        for response in [0, 1, 2, 3, 4, 15] {
            for flags in 0..=3 {
                sides.push(ApprovalSlot {
                    state,
                    response,
                    flags,
                    hold: 0x5152_5354,
                    posted: 0x6162_6364,
                    settled_s: 0x7172_7374,
                    ..ApprovalSlot::default()
                });
            }
        }
    }
    sides
}

// @spec NC-GYM-CARD-RULES-AUTH-033, NC-GYM-CARD-RULES-AUTH-034, NC-GYM-CARD-RULES-AUTH-035
// @spec NC-GYM-CARD-RULES-AUTH-036, NC-GYM-CARD-RULES-AUTH-037, NC-GYM-CARD-RULES-AUTH-038
// @spec NC-GYM-CARD-RULES-AUTH-039, NC-GYM-CARD-RULES-AUTH-040, NC-GYM-CARD-RULES-AUTH-042
// @spec NC-GYM-CARD-RULES-AUTH-043, NC-GYM-CARD-RULES-AUTH-044, NC-GYM-CARD-RULES-AUTH-045
// @spec NC-GYM-CARD-RULES-AUTH-046, NC-GYM-CARD-RULES-AUTH-047, NC-GYM-CARD-RULES-WIRE-113
#[test]
fn a_late_record_or_clearing_leg_is_taken_once_in_every_state_and_leaves_the_settlement_bytes() {
    let requested = |slot: ApprovalSlot| ApprovalSlot {
        legs: slot.legs | 1,
        mcc: 0x2122,
        request_amount: 0x0101_0102,
        request_s: 0x0002_0304,
        merchant: 0x3132_3334,
        ..slot
    };
    let cleared = |slot: ApprovalSlot| ApprovalSlot {
        legs: slot.legs | 2,
        clearing_amount: 0x0201_0203,
        clearing_s: 0x0003_0405,
        ..slot
    };
    for side in settled_sides() {
        for before in [
            side,
            requested(side),
            cleared(side),
            cleared(requested(side)),
        ] {
            // Values that differ from everything already in the slot. 09:30 is second 120,600.
            let after_record = if before.legs & 1 == 1 {
                before
            } else {
                ApprovalSlot {
                    legs: before.legs | 1,
                    mcc: MCC,
                    request_amount: 777,
                    request_s: 120_600,
                    merchant: MERCHANT,
                    ..before
                }
            };
            let after_clearing = if before.legs & 2 == 2 {
                before
            } else {
                ApprovalSlot {
                    legs: before.legs | 2,
                    clearing_amount: 777,
                    clearing_s: 120_600,
                    ..before
                }
            };
            for (kind, after) in [(RECORD, after_record), (CLEARING, after_clearing)] {
                let mut model = holding(&SMALL, 98, before.bytes());
                let name = format!("kind {kind} on {before:?}");
                assert_eq!(model.push(&leg(&SMALL, kind, 2, 5, 777)), DROPPED, "{name}");
                assert_holds(&model, 98, after.bytes(), &name);
            }
        }
    }
}

// ---- rules version 2 ------------------------------------------------------------------------

/// Pushes a payment of account 1 to a version 2 model whose LEDGER slot 5 holds `before`.
fn pay(before: LedgerSlot, number: u16, amount: i64, after: LedgerSlot, name: &str) {
    let mut model = Model::new(&Params {
        rules_version: 2,
        ..params(&SMALL)
    })
    .expect("accepted parameters");
    model.table.fill(0xA5);
    model.table[5 * 64..6 * 64].copy_from_slice(&before.bytes());
    let record = payment(&SMALL, 1, number, amount);
    assert_eq!(model.push(&record), DROPPED, "{name}");
    assert_holds(&model, 5, after.bytes(), name);
}

// @spec NC-GYM-CARD-RULES-AUTH-048, NC-GYM-CARD-RULES-AUTH-049, NC-GYM-CARD-RULES-AUTH-050
// @spec NC-GYM-CARD-RULES-AUTH-051, NC-GYM-CARD-RULES-AUTH-054, NC-GYM-CARD-RULES-WIRE-104
#[test]
fn a_payment_in_a_later_window_reads_and_writes_only_its_two_fields_whatever_settlement_left() {
    let owing = LedgerSlot {
        posted_balance: 0x0000_0102_0304_0506,
        confirmed_holds: 0x0000_0112_1314_1516,
        cycle_purchases: 0x0000_0122_2324_2526,
        cycles_closed: 2,
        cycle_purchase_count: 0x3132,
        payments_window: 0,
        payment_next: 100,
        cycle_payments: 0x0000_0142_4344_4546,
        past_due: 0,
    };
    let sides = [
        ("owing", owing),
        (
            "past due",
            LedgerSlot {
                past_due: 1,
                ..owing
            },
        ),
        (
            "in credit",
            LedgerSlot {
                posted_balance: -7,
                ..owing
            },
        ),
        (
            "no statement yet",
            LedgerSlot {
                cycles_closed: 0,
                ..owing
            },
        ),
        (
            "a window already begun",
            LedgerSlot {
                payments_window: 0xFFFF_FFFF,
                ..owing
            },
        ),
    ];
    for (name, before) in sides {
        pay(before, 0, 900, before, name);
        pay(before, 99, 900, before, name);
        for number in [100, 101, 65_534] {
            let after = LedgerSlot {
                payments_window: before.payments_window + 900,
                payment_next: number + 1,
                ..before
            };
            pay(before, number, 900, after, name);
        }
    }
}

// @spec NC-GYM-CARD-RULES-WIRE-021, NC-GYM-CARD-RULES-WIRE-138
#[test]
fn a_window_sum_that_wraps_its_six_bytes_does_not_reach_the_payment_number() {
    // Out of reach of any stream; the line on wrapping covers it all the same.
    let before = LedgerSlot {
        payments_window: (1 << 48) - 1,
        payment_next: 8,
        ..LedgerSlot::default()
    };
    let after = LedgerSlot {
        payments_window: 899,
        payment_next: 9,
        ..before
    };
    pay(before, 8, 900, after, "2^48 - 1 and 900 cents");
}

// ---- rules version 3 ------------------------------------------------------------------------

/// Pushes a payment of account 1 to a version 3 model whose LEDGER slot 5 has 0x6B in every byte but
/// 32 to 39, and compares the whole table. Before and after: `payments_window`, `payments_owed`,
/// `payment_next`.
fn pay_3(before: (u64, u64, u16), number: u16, amount: i64, after: (u64, u64, u16)) {
    let ledger = |(window, owed, next): (u64, u64, u16)| {
        let mut slot = [0x6B; 64];
        slot[32..38].copy_from_slice(&six_bytes(window, owed));
        slot[38..40].copy_from_slice(&next.to_le_bytes());
        slot
    };
    let mut model = Model::new(&Params {
        rules_version: 3,
        ..params(&SMALL)
    })
    .expect("accepted parameters");
    model.table.fill(0xA5);
    model.table[5 * 64..6 * 64].copy_from_slice(&ledger(before));
    let record = payment(&SMALL, 1, number, amount);
    let name = format!("payment {number} on {before:?}");
    assert_eq!(model.push(&record), DROPPED, "{name}");
    assert_holds(&model, 5, ledger(after), &name);
}

// @spec NC-GYM-CARD-RULES-AUTH-049, NC-GYM-CARD-RULES-AUTH-050, NC-GYM-CARD-RULES-AUTH-055
// @spec NC-GYM-CARD-RULES-AUTH-056, NC-GYM-CARD-RULES-AUTH-057, NC-GYM-CARD-RULES-AUTH-073
// @spec NC-GYM-CARD-RULES-AUTH-074, NC-GYM-CARD-RULES-WIRE-104, NC-GYM-CARD-RULES-WIRE-148
#[test]
fn a_payment_at_version_3_writes_only_its_three_fields_for_every_set_of_owed_numbers() {
    // The highest number taken is 99, so 98 to 94 have the bits 0 to 4.
    for owed in 0..32 {
        let owed_numbers: Vec<u16> = (0..5)
            .filter(|k| owed >> k & 1 == 1)
            .map(|k| 98 - k)
            .collect();
        for window in [0, 1_000, 0xFFFF_FFFF, 6_553_499_934_465 - 900] {
            let before = (window, owed, 100);
            for number in [0, 92, 93, 99] {
                pay_3(before, number, 900, before);
            }
            for number in 94..=98 {
                let bit = 1 << (98 - number);
                let after = if owed_numbers.contains(&number) {
                    (window + 900, owed - bit, 100)
                } else {
                    before
                };
                pay_3(before, number, 900, after);
            }
            for number in (100..=107).chain([65_534]) {
                // Owed after it: of the five numbers below it, those passed over and those still owed.
                let owed_after = (1..=5)
                    .filter(|below| {
                        let lower = number - below;
                        lower >= 100 || owed_numbers.contains(&lower)
                    })
                    .map(|below| 1 << (below - 1))
                    .sum();
                pay_3(before, number, 900, (window + 900, owed_after, number + 1));
            }
        }
    }
}

// @spec NC-GYM-CARD-RULES-WIRE-021, NC-GYM-CARD-RULES-WIRE-148
#[test]
fn a_window_sum_that_wraps_its_43_bits_does_not_reach_the_owed_numbers() {
    // Out of reach of any stream; the line on wrapping covers it all the same.
    let widest = (1 << 43) - 1;
    pay_3((widest, 0b00101, 100), 100, 900, (899, 0b01010, 101));
    pay_3((widest, 0b00101, 100), 98, 900, (899, 0b00100, 100));
}

// @spec NC-GYM-CARD-RULES-WIRE-124, NC-GYM-CARD-RULES-WIRE-008, NC-GYM-CARD-RULES-LIFE-002
#[test]
fn the_plan_of_a_table_does_not_depend_on_the_rules_version() {
    let largest = Params {
        accounts: 464_773,
        start_day: 21_184,
        days: 31,
        approvals: 9_238,
        issuers: 4,
        rules_version: 2,
        run_tag: 1,
        late_fee_first: 3_000,
        late_fee_repeat: 4_100,
        hold_days: 7,
    };
    for rules_version in 1..=5 {
        let plan = Plan::derive(&Params {
            rules_version,
            ..largest
        })
        .expect("within the bound");
        assert_eq!((plan.statements, plan.slot_count), (1, 4_294_967_294));
    }
    let refused = Params {
        rules_version: 6,
        ..largest
    };
    assert!(Plan::derive(&refused).is_err());
}

// @spec NC-GYM-CARD-RULES-LIFE-017, NC-GYM-CARD-RULES-LIFE-011
#[test]
fn a_model_that_knows_the_table_alone_ends_a_hold_as_the_one_that_saw_its_request() {
    // The stream of L26, whose process stops after the CHECKPOINT of 5 January 00:00.
    let run = Params {
        rules_version: 4,
        ..params(&EXAMPLE)
    };
    let mut first = Model::new(&run).expect("accepted parameters");
    let mut second: Option<Model> = None;
    let at = |day: u64, hour: u64| EXAMPLE.at((day - 1) * 86_400 + hour * 3_600);
    first.push(&open(&EXAMPLE, 0, 50_000, 28));
    let mut ends = Vec::new();
    for hour in 0..=31 * 24 {
        let (day, hour) = (1 + hour / 24, hour % 24);
        let mut records = vec![control(TICK, 1, at(day, hour))];
        if hour == 0 {
            records.push(control(CHECKPOINT, day, at(day, hour)));
        }
        for (n, asked_on, amount) in [(0, 1, 10_000), (1, 5, 20_000)] {
            if (day, hour) == (asked_on, 9) {
                let noted = at(day, hour) + 1_800 * SECOND_NS;
                records.push(leg_at(&EXAMPLE, DECIDE, 0, n, amount, noted));
                records.push(leg_at(&EXAMPLE, RECORD, 0, n, amount, noted));
            }
        }
        for record in &records {
            let outcome = first.push(record);
            if let Some(second) = &mut second {
                assert_eq!(second.push(record), outcome);
                assert!(second.table == first.table, "{day} January, {hour}:00");
            }
        }
        if (day, hour) == (5, 0) {
            let mut resumed = Model::new(&run).expect("accepted parameters");
            resumed.table = first.slots();
            resumed.last_checkpoint = first.last_checkpoint;
            second = Some(resumed);
        }
        let ended = [7, 8].map(|id| slot(&first.table, id)[48] == 4);
        if ends.last().is_none_or(|&(_, _, before)| before != ended) {
            ends.push((day, hour, ended));
        }
    }
    let wanted = [
        (1, 0, [false, false]),
        (9, 0, [true, false]),
        (13, 0, [true, true]),
    ];
    assert_eq!(ends, wanted);
}
