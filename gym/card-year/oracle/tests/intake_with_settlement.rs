// lane: oracle-intake
//! Tests of the intake half that need the settlement half behind an accepted TICK
//! (`rules-design.md` §6 and the worked example of §10).

mod support;

use nc_gym_card_oracle::{Model, Outcome, Params};
use support::*;

const NOTHING: Outcome = Outcome {
    egress: false,
    dead_letter: None,
    checkpoint: false,
};
const EMITTED: Outcome = Outcome {
    egress: true,
    dead_letter: None,
    checkpoint: false,
};
const BARRIER: Outcome = Outcome {
    egress: false,
    dead_letter: None,
    checkpoint: true,
};

const RUN_TAG: u64 = 0xFEED_BEEF_0123_4567;

fn tagged(world: &World, run_tag: u64) -> Model {
    let params = Params {
        accounts: world.accounts,
        start_day: world.start_day,
        days: world.days,
        approvals: world.approvals,
        issuers: world.issuers,
        run_tag,
    };
    Model::new(&params).expect("accepted parameters")
}

/// A TICK `hours` after the start of the range.
fn tick(world: &World, hours: u64) -> Record {
    control(TICK, hours + 1, world.at(hours * 3_600))
}

/// The worked example up to and including the TICK at `last_hour`, with the outcome of each record.
fn worked_example(last_hour: u64) -> (Model, Vec<(Record, Outcome)>) {
    let world = &EXAMPLE;
    let mut stream = vec![open(world, 0, 50_000, 1)];
    for hour in 0..=last_hour {
        match hour {
            10 => stream.extend([
                leg_at(world, DECIDE, 0, 0, 30_000, world.at(34_200)),
                leg_at(world, RECORD, 0, 0, 30_000, world.at(34_200)),
                leg_at(world, DECIDE, 0, 1, 25_000, world.at(34_800)),
                leg_at(world, RECORD, 0, 1, 25_000, world.at(34_800)),
            ]),
            16 => stream.push(leg_at(world, CLEARING, 0, 0, 30_000, world.at(54_900))),
            _ => {}
        }
        stream.push(tick(world, hour));
        if hour == 0 {
            stream.push(control(CHECKPOINT, 1, world.at(0)));
        }
    }
    let mut model = tagged(world, RUN_TAG);
    let outcomes = stream
        .into_iter()
        .map(|record| (record, model.push(&record)))
        .collect();
    (model, outcomes)
}

// @spec NC-GYM-CARD-RULES-SETTLE-051, NC-GYM-CARD-RULES-SETTLE-053, NC-GYM-CARD-RULES-SETTLE-054
// @spec NC-GYM-CARD-RULES-SETTLE-055, NC-GYM-CARD-RULES-STMT-033, NC-GYM-CARD-RULES-STMT-034
// @spec NC-GYM-CARD-RULES-WIRE-016, NC-GYM-CARD-RULES-WIRE-102, NC-GYM-CARD-RULES-WIRE-104
// @spec NC-GYM-CARD-RULES-WIRE-105, NC-GYM-CARD-RULES-WIRE-106, NC-GYM-CARD-RULES-WIRE-108
#[test]
#[ignore = "needs lane oracle-settle"]
fn the_worked_example_gives_every_slot_it_names_at_every_step_it_shows() {
    let request = ApprovalSlot {
        legs: 1,
        mcc: MCC,
        request_amount: 30_000,
        request_s: 120_600,
        merchant: MERCHANT,
        state: 1,
        response: 1,
        hold: 30_000,
        settled_s: 122_400,
        ..ApprovalSlot::default()
    };
    let declined = ApprovalSlot {
        request_amount: 25_000,
        request_s: 121_200,
        state: 3,
        response: 2,
        hold: 0,
        ..request
    };
    let cleared = ApprovalSlot {
        legs: 3,
        clearing_amount: 30_000,
        clearing_s: 141_300,
        state: 2,
        hold: 0,
        posted: 30_000,
        settled_s: 144_000,
        ..request
    };
    let auth = AuthSlot {
        status: 1,
        cycle_day: 1,
        window_base: 2,
        window_next: 2,
        open_to_buy: 20_000,
        credit_limit: 50_000,
        ..AuthSlot::default()
    };

    let (model, _) = worked_example(10);
    let table = model.slots();
    assert_eq!(slot(&table, 7), request.bytes(), "slot 7 after 10:00");
    assert_eq!(slot(&table, 8), declined.bytes(), "slot 8 after 10:00");
    assert_eq!(slot(&table, 1), auth.bytes(), "slot 1 after 10:00");
    let ledger = slot(&table, 3);
    assert_eq!(
        (i64_at(&ledger, 0), i64_at(&ledger, 8)),
        (0, 30_000),
        "slot 3 after 10:00"
    );

    let (model, _) = worked_example(16);
    let table = model.slots();
    assert_eq!(slot(&table, 7), cleared.bytes(), "slot 7 after 16:00");
    assert_eq!(slot(&table, 1), auth.bytes(), "slot 1 after 16:00");
    let ledger = slot(&table, 3);
    assert_eq!(
        (i64_at(&ledger, 0), i64_at(&ledger, 8), i64_at(&ledger, 16)),
        (30_000, 0, 30_000)
    );
    assert_eq!((u16_at(&ledger, 24), u16_at(&ledger, 26)), (0, 1));

    let (model, outcomes) = worked_example(24);
    let table = model.slots();
    let statement = slot(&table, 5);
    assert_eq!(
        (
            i64_at(&statement, 0),
            i64_at(&statement, 8),
            i64_at(&statement, 16)
        ),
        (0, 30_000, 30_000)
    );
    assert_eq!(
        (
            u32_at(&statement, 24),
            u32_at(&statement, 28),
            u32_at(&statement, 32)
        ),
        (21_184, 21_185, 21_207)
    );
    assert_eq!(
        (
            u16_at(&statement, 36),
            u16_at(&statement, 38),
            statement[40]
        ),
        (1, 0, 1)
    );
    assert!(statement[41..].iter().all(|&byte| byte == 0));
    let ledger = slot(&table, 3);
    assert_eq!(
        (i64_at(&ledger, 0), i64_at(&ledger, 8), i64_at(&ledger, 16)),
        (30_000, 0, 0)
    );
    assert_eq!((u16_at(&ledger, 24), u16_at(&ledger, 26)), (1, 0));
    assert!(ledger[28..].iter().all(|&byte| byte == 0));
    let world = slot(&table, 0);
    assert_eq!(
        (u64_at(&world, 0), u64_at(&world, 8)),
        (RUN_TAG, EXAMPLE.at(86_400))
    );
    assert_eq!(
        (
            u32_at(&world, 16),
            u32_at(&world, 20),
            u32_at(&world, 24),
            u32_at(&world, 28)
        ),
        (25, 1, 0, 0)
    );
    assert!(world[32..].iter().all(|&byte| byte == 0));
    for id in [2, 4, 6, 9, 10, 11, 12, 13, 14] {
        assert_eq!(
            slot(&table, id),
            [0; 64],
            "slot {id} belongs to nobody the stream names"
        );
    }

    let emitted: Vec<&Record> = outcomes
        .iter()
        .filter(|(_, outcome)| outcome.egress)
        .map(|(record, _)| record)
        .collect();
    assert_eq!(
        emitted,
        [&leg_at(&EXAMPLE, DECIDE, 0, 0, 30_000, EXAMPLE.at(34_200))]
    );
    assert!(outcomes
        .iter()
        .all(|(_, outcome)| outcome.dead_letter.is_none()));
    assert_eq!(
        outcomes
            .iter()
            .filter(|(_, outcome)| outcome.checkpoint)
            .count(),
        1
    );
}

// @spec NC-GYM-CARD-RULES-SETTLE-052
#[test]
#[ignore = "needs lane oracle-settle"]
fn the_worked_example_holds_its_log_in_the_window_that_the_tick_at_ten_ends() {
    let (mut model, _) = worked_example(9);
    for (n, amount, seconds, expected) in
        [(0, 30_000, 34_200, EMITTED), (1, 25_000, 34_800, NOTHING)]
    {
        let at = EXAMPLE.at(seconds);
        assert_eq!(
            model.push(&leg_at(&EXAMPLE, DECIDE, 0, n, amount, at)),
            expected
        );
        assert_eq!(
            model.push(&leg_at(&EXAMPLE, RECORD, 0, n, amount, at)),
            NOTHING
        );
    }
    let expected = AuthSlot {
        status: 1,
        cycle_day: 1,
        window_base: 0,
        window_next: 2,
        open_to_buy: 50_000,
        decision_log: 0x21,
        credit_limit: 50_000,
        holds_window: 30_000,
    };
    assert_eq!(slot(&model.slots(), 1), expected.bytes());
}

// @spec NC-GYM-CARD-RULES-WIRE-025, NC-GYM-CARD-RULES-WIRE-052, NC-GYM-CARD-RULES-WIRE-053
// @spec NC-GYM-CARD-RULES-WIRE-054, NC-GYM-CARD-RULES-WIRE-062, NC-GYM-CARD-RULES-WIRE-102
// @spec NC-GYM-CARD-PROOF-211
#[test]
#[ignore = "needs lane oracle-settle"]
fn every_accepted_tick_reaches_settlement_effective_or_not_and_a_dead_lettered_one_does_not() {
    let mut model = tagged(&SMALL, RUN_TAG);
    // (record, windows_settled, ticks_ignored) after it
    let steps = [
        (control(TICK, 9, 0), 0, 1),
        (control(TICK, 0, u64::MAX), 0, 2),
        (without_crc(&control(TICK, 0, SMALL.at(0))), 1, 2),
        (control(TICK, 0, SMALL.at(0)), 1, 3),
        (control(TICK, u64::MAX, SMALL.at(1)), 2, 3),
        (control(TICK, 3, SMALL.at(0)), 2, 4),
    ];
    for (record, settled, ignored) in steps {
        assert_eq!(model.push(&record), NOTHING);
        let world = slot(&model.slots(), 0);
        assert_eq!(u64_at(&world, 0), RUN_TAG);
        assert_eq!((u32_at(&world, 16), u32_at(&world, 24)), (settled, ignored));
    }
    let before = model.slots();
    let mut wrong_crc = tick(&SMALL, 5);
    wrong_crc[90] ^= 1;
    for (record, reason) in [
        (wrong_crc, 4),
        (with(&tick(&SMALL, 5), 63, &[1]), 5),
        (with(&tick(&SMALL, 5), 23, &[0xA0]), 10),
    ] {
        let letter = model.push(&record).dead_letter.expect("a dead letter");
        assert_eq!((letter.reason, letter.op_index), (reason, 0xFF));
        assert_eq!(differences(&before, &model.slots()), []);
    }
}

/// Trouble across the first windows of `SMALL`: late, orphaned, repeated and
/// over-cleared legs and one request beyond the log.
fn troubled_stream() -> Vec<Record> {
    let w = &SMALL;
    vec![
        open(w, 0, 100_000, 9),
        tick(w, 0),
        leg(w, DECIDE, 0, 0, 10_000),
        leg(w, RECORD, 0, 0, 10_000),
        leg(w, DECIDE, 0, 1, 20_000), // its record leg comes a window late
        leg(w, DECIDE, 0, 16, 5),     // beyond the log
        leg(w, RECORD, 0, 16, 5),
        leg(w, CLEARING, 0, 30, 7),     // no request ever
        leg(w, CLEARING, 1, 0, 40_000), // account 1 is not open yet
        tick(w, 1),
        leg(w, RECORD, 0, 1, 20_000),
        leg(w, CLEARING, 0, 0, 10_001), // above the approved amount
        open(w, 1, 50_000, 2),
        control(CHECKPOINT, 1, 0),
        tick(w, 2),
        leg(w, CLEARING, 0, 16, 5),   // against a declined request
        leg(w, DECIDE, 0, 0, 10_000), // repeated two windows late
        tick(w, 3),
        control(CHECKPOINT, 2, 0),
    ]
}

// @spec NC-GYM-CARD-RULES-WIRE-102, NC-GYM-CARD-RULES-WIRE-108
// @spec NC-GYM-CARD-RULES-WIRE-109, NC-GYM-CARD-RULES-WIRE-111
// @spec NC-GYM-CARD-RULES-WIRE-114, NC-GYM-CARD-RULES-AUTH-008, NC-GYM-CARD-RULES-AUTH-009
// @spec NC-GYM-CARD-RULES-AUTH-024
#[test]
#[ignore = "needs lane oracle-settle"]
fn a_troubled_stream_shows_every_state_response_and_flag_and_settlement_bytes_move_only_at_ticks() {
    let mut model = tagged(&SMALL, RUN_TAG);
    let mut before = model.slots();
    let mut emitted = Vec::new();
    for record in troubled_stream() {
        let outcome = model.push(&record);
        assert_eq!(outcome.dead_letter, None);
        if outcome.egress {
            emitted.push(record[68]);
        }
        let after = model.slots();
        if record[22] != TICK {
            for (id, byte) in differences(&before, &after) {
                let intake = (1..=3).contains(&id) || (id >= 13 && byte < 32);
                assert!(
                    intake,
                    "a record that is no TICK changed byte {byte} of slot {id}"
                );
            }
        }
        before = after;
    }
    assert_eq!(
        emitted,
        [13, 14],
        "each approved request once, although request 0 came again"
    );
    // (slot, state, response, flags, hold, posted)
    for (id, state, response, flags, hold, posted) in [
        (13, 2, 1, 2, 0, 10_001),
        (14, 1, 1, 0, 20_000, 0),
        (29, 3, 15, 1, 0, 5),
        (43, 2, 0, 1, 0, 7),
        (53, 2, 0, 1, 0, 40_000),
        (15, 0, 15, 0, 0, 0),
    ] {
        let approval = slot(&before, id);
        assert_eq!(
            (approval[48], approval[49], approval[50]),
            (state, response, flags),
            "slot {id}"
        );
        assert_eq!(
            (u32_at(&approval, 52), u32_at(&approval, 56)),
            (hold, posted),
            "slot {id}"
        );
    }
    // Four effective TICKs, and one window whose holds no record leg matched: that of request 1.
    let world = slot(&before, 0);
    assert_eq!(
        (
            u32_at(&world, 16),
            u32_at(&world, 20),
            u32_at(&world, 24),
            u32_at(&world, 28)
        ),
        (4, 0, 0, 1)
    );
    assert!(world[32..].iter().all(|&byte| byte == 0));
}

// @spec NC-GYM-CARD-RULES-WIRE-028, NC-GYM-CARD-RULES-WIRE-105
#[test]
#[ignore = "needs lane oracle-settle"]
fn a_second_statement_shows_every_field_with_a_value_of_its_own() {
    let mut model = tagged(&SMALL, RUN_TAG);
    let steps = [
        open(&SMALL, 0, 100_000, 9),
        leg(&SMALL, CLEARING, 0, 0, 300),
        tick(&SMALL, 9 * 24), // closes 2028-01-09
        leg(&SMALL, CLEARING, 0, 1, 500),
        tick(&SMALL, 40 * 24), // closes 2028-02-09
    ];
    for record in steps {
        assert_eq!(model.push(&record), NOTHING);
    }
    let statement = slot(&model.slots(), 8);
    assert_eq!(
        (
            i64_at(&statement, 0),
            i64_at(&statement, 8),
            i64_at(&statement, 16)
        ),
        (300, 500, 800)
    );
    // Cut on 2028-02-10; the 4th is the due day of cycle day 9, and 4 March is 23 days later.
    assert_eq!(
        (
            u32_at(&statement, 24),
            u32_at(&statement, 28),
            u32_at(&statement, 32)
        ),
        (21_223, 21_224, 21_247)
    );
    assert_eq!(
        (
            u16_at(&statement, 36),
            u16_at(&statement, 38),
            statement[40]
        ),
        (1, 1, 1)
    );
    assert!(statement[41..].iter().all(|&byte| byte == 0));
}

// @spec NC-GYM-CARD-RULES-AUTH-004, NC-GYM-CARD-RULES-AUTH-028, NC-GYM-CARD-RULES-AUTH-029
#[test]
#[ignore = "needs lane oracle-settle"]
fn an_account_that_opens_with_postings_can_spend_only_what_they_leave_of_its_limit() {
    let mut model = tagged(&SMALL, RUN_TAG);
    assert_eq!(model.push(&leg(&SMALL, CLEARING, 0, 3, 40_000)), NOTHING);
    assert_eq!(model.push(&tick(&SMALL, 0)), NOTHING);
    assert_eq!(i64_at(&slot(&model.slots(), 1), 8), -40_000);
    assert_eq!(model.push(&open(&SMALL, 0, 50_000, 9)), NOTHING);
    assert_eq!(i64_at(&slot(&model.slots(), 1), 8), 10_000);
    assert_eq!(model.push(&leg(&SMALL, DECIDE, 0, 0, 10_001)), NOTHING);
    assert_eq!(model.push(&leg(&SMALL, DECIDE, 0, 1, 10_000)), EMITTED);
}

// @spec NC-GYM-CARD-RULES-WIRE-012, NC-GYM-CARD-RULES-WIRE-019, NC-GYM-CARD-PROOF-215
#[test]
#[ignore = "needs lane oracle-settle"]
fn a_run_tag_reaches_only_the_first_eight_bytes_of_the_world_slot_and_a_tick_number_none() {
    let run = |run_tag: u64, tick_number: Option<u64>| {
        let mut model = tagged(&SMALL, run_tag);
        let outcomes: Vec<Outcome> = troubled_stream()
            .iter()
            .map(|record| match tick_number {
                Some(number) if record[22] == TICK => {
                    model.push(&with(record, 0, &number.to_le_bytes()))
                }
                _ => model.push(record),
            })
            .collect();
        (outcomes, model.slots())
    };
    let (outcomes, table) = run(1, None);
    let (other_outcomes, other_table) = run(u64::MAX, None);
    assert_eq!(outcomes, other_outcomes);
    let expected: Vec<(u32, usize)> = (0..8).map(|byte| (0, byte)).collect();
    assert_eq!(differences(&table, &other_table), expected);
    for number in [0, 77, u64::MAX] {
        assert_eq!(
            run(1, Some(number)),
            (outcomes.clone(), table.clone()),
            "every TICK numbered {number}"
        );
    }
}

// @spec NC-GYM-CARD-RULES-WIRE-023
#[test]
#[ignore = "needs lane oracle-settle"]
fn an_account_whose_every_approval_clears_at_the_largest_amount_owes_n_times_that_amount() {
    let mut model = tagged(&SMALL, RUN_TAG);
    for n in 0..40 {
        assert_eq!(
            model.push(&leg(&SMALL, CLEARING, 0, n, MAX_AMOUNT)),
            NOTHING
        );
        assert_eq!(
            model.push(&leg(&SMALL, CLEARING, 0, n, MAX_AMOUNT)),
            NOTHING
        );
    }
    assert_eq!(model.push(&open(&SMALL, 1, MAX_AMOUNT, 1)), NOTHING);
    assert_eq!(model.push(&leg(&SMALL, DECIDE, 1, 0, MAX_AMOUNT)), EMITTED);
    assert_eq!(model.push(&leg(&SMALL, RECORD, 1, 0, MAX_AMOUNT)), NOTHING);
    assert_eq!(model.push(&tick(&SMALL, 0)), NOTHING);
    let table = model.slots();
    assert_eq!(i64_at(&slot(&table, 4), 0), 3_999_999_960);
    assert_eq!(i64_at(&slot(&table, 5), 8), 99_999_999);
}

// @spec NC-GYM-CARD-RULES-WIRE-014, NC-GYM-CARD-RULES-WIRE-015, NC-GYM-CARD-RULES-WIRE-027
// @spec NC-GYM-CARD-RULES-WIRE-028, NC-GYM-CARD-RULES-WIRE-104, NC-GYM-CARD-RULES-WIRE-105
#[test]
#[ignore = "needs lane oracle-settle"]
fn cycles_close_on_their_day_of_the_month_across_a_leap_day_in_the_accounts_own_slots() {
    // 2028-02-27 (21,241) to 2028-03-02: two months, with 29 February between 28 and 1.
    let world = World {
        accounts: 2,
        start_day: 21_241,
        days: 5,
        statements: 2,
        approvals: 1,
        issuers: 1,
    };
    let mut model = tagged(&world, RUN_TAG);
    assert_eq!(model.push(&open(&world, 0, 10, 28)), NOTHING);
    assert_eq!(model.push(&open(&world, 1, 10, 1)), NOTHING);
    for day in 0..=5 {
        assert_eq!(model.push(&tick(&world, day * 24)), NOTHING);
        assert_eq!(model.push(&control(CHECKPOINT, day + 1, 0)), BARRIER);
    }
    let table = model.slots();
    assert_eq!(table.len(), 11 * 64);
    // LEDGER 3 and 4, STATEMENT 5 and 6 for account 0, 7 and 8 for account 1.
    assert_eq!(
        (u16_at(&slot(&table, 3), 24), u16_at(&slot(&table, 4), 24)),
        (1, 1)
    );
    for (id, closing_day) in [(5, 21_242), (7, 21_244)] {
        let statement = slot(&table, id);
        assert_eq!(
            (u32_at(&statement, 24), u32_at(&statement, 28)),
            (closing_day, closing_day + 1)
        );
        assert_eq!(statement[40], 1);
    }
    for id in [6, 8, 9, 10] {
        assert_eq!(slot(&table, id), [0; 64], "slot {id}");
    }
}
