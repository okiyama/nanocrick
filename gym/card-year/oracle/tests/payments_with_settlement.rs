// lane: oracle-intake
//! Rules version 2 where intake and settlement meet: payments seen through accepted TICKs, the slot
//! bytes of version 2 on whole streams, and `Model::last_statement` (`rules-design.md` §6.5 and §10.2,
//! `proof-design.md` §9.1).

mod support;

use nc_gym_card_oracle::{DeadLetter, LastStatement, Model, Outcome, Params};
use support::*;

const NOTHING: Outcome = Outcome {
    egress: false,
    dead_letter: None,
    checkpoint: false,
};
const REJECTED: Outcome = Outcome {
    dead_letter: Some(DeadLetter {
        reason: 11,
        op_index: 0,
    }),
    ..NOTHING
};

fn model(world: &World, rules_version: u32) -> Model {
    let params = Params {
        accounts: world.accounts,
        start_day: world.start_day,
        days: world.days,
        approvals: world.approvals,
        issuers: world.issuers,
        rules_version,
        run_tag: 0xFEED_BEEF_0123_4567,
    };
    Model::new(&params).expect("accepted parameters")
}

/// A TICK at 00:00 of day `day` of the range, 0 being the first.
fn midnight(world: &World, day: u64) -> Record {
    control(TICK, day + 1, world.at(day * 86_400))
}

/// What a STATEMENT slot holds, in the order of its table.
#[derive(Debug, PartialEq)]
struct Statement {
    previous_balance: i64,
    purchases: i64,
    new_balance: i64,
    /// `closing_day`, `cut_day`, `due_day`.
    days: [u32; 3],
    purchase_count: u16,
    cycle_index: u16,
    status: u8,
    flags: u8,
    minimum_due: u32,
    payments: i64,
}

fn statement(table: &[u8], id: u32) -> Statement {
    let bytes = slot(table, id);
    assert_eq!(bytes[42..44], [0; 2], "reserved bytes 42 and 43");
    assert_eq!(bytes[56..64], [0; 8], "reserved bytes 56 to 63");
    Statement {
        previous_balance: i64_at(&bytes, 0),
        purchases: i64_at(&bytes, 8),
        new_balance: i64_at(&bytes, 16),
        days: [u32_at(&bytes, 24), u32_at(&bytes, 28), u32_at(&bytes, 32)],
        purchase_count: u16_at(&bytes, 36),
        cycle_index: u16_at(&bytes, 38),
        status: bytes[40],
        flags: bytes[41],
        minimum_due: u32_at(&bytes, 44),
        payments: i64_at(&bytes, 48),
    }
}

// @spec NC-GYM-CARD-RULES-WIRE-104, NC-GYM-CARD-RULES-WIRE-105, NC-GYM-CARD-RULES-AUTH-051
// @spec NC-GYM-CARD-PROOF-598
#[test]
#[ignore = "needs lane oracle-settle"]
fn the_worked_example_of_a_payment_gives_every_slot_it_names_at_every_step_it_shows() {
    let world = &PAYMENT_EXAMPLE;
    let hour = 3_600;
    let mut model = model(world, 2);
    let mut epoch = 0;
    let mut next_hour = 0;
    // Pushes the TICKs of every full hour up to and including `last`, a CHECKPOINT after each midnight.
    let mut ticks_to = |model: &mut Model, last: u64| {
        while next_hour <= last {
            let at = world.at(next_hour * hour);
            assert_eq!(model.push(&control(TICK, next_hour + 1, at)), NOTHING);
            if next_hour % 24 == 0 {
                epoch += 1;
                assert!(model.push(&control(CHECKPOINT, epoch, at)).checkpoint);
            }
            next_hour += 1;
        }
    };
    let push = |model: &mut Model, record: Record, emitted: bool| {
        let outcome = Outcome {
            egress: emitted,
            ..NOTHING
        };
        assert_eq!(model.push(&record), outcome);
    };

    push(&mut model, open(world, 0, 50_000, 1), false);
    ticks_to(&mut model, 9);
    for (n, amount, seconds, emitted) in [(0, 30_000, 34_200, true), (1, 25_000, 34_800, false)] {
        let at = world.at(seconds);
        push(&mut model, leg_at(world, DECIDE, 0, n, amount, at), emitted);
        push(&mut model, leg_at(world, RECORD, 0, n, amount, at), false);
    }
    ticks_to(&mut model, 15);
    push(
        &mut model,
        leg_at(world, CLEARING, 0, 0, 30_000, world.at(54_900)),
        false,
    );
    assert_eq!(model.last_statement(0), None);

    ticks_to(&mut model, 24);
    let first = Statement {
        previous_balance: 0,
        purchases: 30_000,
        new_balance: 30_000,
        days: [21_184, 21_185, 21_207],
        purchase_count: 1,
        cycle_index: 0,
        status: 1,
        flags: 0,
        minimum_due: 2_500,
        payments: 0,
    };
    let mut ledger = LedgerSlot {
        posted_balance: 30_000,
        cycles_closed: 1,
        ..LedgerSlot::default()
    };
    let table = model.slots();
    assert_eq!(statement(&table, 5), first);
    assert_eq!(slot(&table, 3), ledger.bytes(), "after 2 January 00:00");
    let last = LastStatement {
        cycle: 0,
        closing_day: 21_184,
        due_day: 21_207,
        new_balance: 30_000,
        minimum_due: 2_500,
    };
    assert_eq!(model.last_statement(0), Some(last));

    // 24 January is day 23 of the range, counted from 0.
    let day = 23 * 24;
    ticks_to(&mut model, day + 18);
    push(&mut model, known_payment(), false); // stamped 18:30
    (ledger.payments_window, ledger.payment_next) = (10_000, 1);
    assert_eq!(slot(&model.slots(), 3), ledger.bytes(), "after the payment");
    ticks_to(&mut model, day + 19);
    (ledger.payments_window, ledger.posted_balance) = (0, 20_000);
    ledger.cycle_payments = 10_000;
    let table = model.slots();
    assert_eq!(slot(&table, 3), ledger.bytes(), "after 19:00");
    assert_eq!(i64_at(&slot(&table, 1), 8), 30_000, "open_to_buy");
    ticks_to(&mut model, day + 20);
    let again = with(
        &known_payment(),
        8,
        &world.at(day * hour + 73_800).to_le_bytes(),
    );
    push(&mut model, again, false);
    ticks_to(&mut model, day + 24);
    assert_eq!(
        slot(&model.slots(), 3),
        ledger.bytes(),
        "on 25 January 00:00"
    );

    ticks_to(&mut model, 32 * 24);
    let second = Statement {
        previous_balance: 30_000,
        purchases: 0,
        new_balance: 20_000,
        days: [21_215, 21_216, 21_238],
        purchase_count: 0,
        cycle_index: 1,
        status: 1,
        flags: 0,
        minimum_due: 2_500,
        payments: 10_000,
    };
    (ledger.cycle_payments, ledger.cycles_closed) = (0, 2);
    let table = model.slots();
    assert_eq!(
        statement(&table, 5),
        first,
        "a cut statement does not change"
    );
    assert_eq!(statement(&table, 6), second);
    assert_eq!(slot(&table, 3), ledger.bytes(), "after 2 February 00:00");

    ticks_to(&mut model, 55 * 24);
    ledger.past_due = 1;
    let table = model.slots();
    assert_eq!(slot(&table, 3), ledger.bytes(), "after 25 February 00:00");
    assert_eq!(statement(&table, 6), second);
    for id in [2, 4, 7, 8, 11, 12, 13, 14, 15, 16] {
        assert_eq!(
            slot(&table, id),
            [0; 64],
            "slot {id} belongs to nobody the stream names"
        );
    }
}

/// Two months of `SMALL` with a TICK at every midnight. Account 0 closes on the 9th and account 1 on
/// the 1st; both owe 3,000 dollars and pay nothing. Account 2 never opens but is billed a clearing.
fn unpaid_stream() -> Vec<Record> {
    let w = &SMALL;
    let mut stream = vec![
        open(w, 0, 500_000, 9),
        open(w, 1, 500_000, 1),
        leg(w, CLEARING, 0, 0, 300_000),
        leg(w, CLEARING, 1, 0, 300_000),
        leg(w, CLEARING, 2, 0, 300_000),
    ];
    stream.extend((0..=60).map(|day| midnight(w, day)));
    stream
}

// @spec NC-GYM-CARD-RULES-WIRE-125, NC-GYM-CARD-RULES-WIRE-139, NC-GYM-CARD-RULES-WIRE-140
#[test]
#[ignore = "needs lane oracle-settle"]
fn without_payments_the_two_versions_differ_in_exactly_the_minimum_the_flag_and_the_mark() {
    let (mut one, mut two) = (model(&SMALL, 1), model(&SMALL, 2));
    let mut seen = Vec::new();
    let mut stream = unpaid_stream();
    // Requests of account 0, an approved and a declined one, in the first window and six days later.
    // They move no balance, so the minimum stays as it is. The later pair goes in first.
    for (at, n) in [(12, 3), (5, 1)] {
        let pair = [(n, 10_000), (n + 1, 600_000)];
        let legs =
            pair.map(|(n, amount)| [DECIDE, RECORD].map(|kind| leg(&SMALL, kind, 0, n, amount)));
        stream.splice(at..at, legs.concat());
    }
    let mut emitted = 0;
    for record in stream {
        let outcome = one.push(&record);
        assert_eq!(outcome, two.push(&record));
        emitted += u32::from(outcome.egress);
        let table = two.slots();
        for (id, byte) in differences(&one.slots(), &table) {
            let named = match id {
                4..=6 => byte == 56,
                7..=12 => matches!(byte, 41 | 44..=47),
                _ => false,
            };
            assert!(named, "byte {byte} of slot {id} differs");
            if !seen.contains(&(id, byte)) {
                seen.push((id, byte));
            }
        }
        for id in 4..=6 {
            assert!(slot(&table, id)[56] <= 1, "past_due is 0 or 1");
        }
        for id in 7..=12 {
            assert!(slot(&table, id)[41] <= 1, "only bit 0 of flags is used");
        }
    }
    assert_eq!(emitted, 2, "one request of each pair was approved");
    seen.sort_unstable();
    // Marks on accounts 0 and 1; the minimum 3,000 (0x0BB8) on four statements; `PAST_DUE` on the
    // second statement of each.
    let expected = [
        (4, 56),
        (5, 56),
        (7, 44),
        (7, 45),
        (8, 41),
        (8, 44),
        (8, 45),
        (9, 44),
        (9, 45),
        (10, 41),
        (10, 44),
        (10, 45),
    ];
    assert_eq!(seen, expected);
}

/// `unpaid_stream` with payments among its TICKs: taken, repeated and overtaken, and to every account.
fn paid_stream() -> Vec<Record> {
    let mut stream = Vec::new();
    for (step, record) in unpaid_stream().into_iter().enumerate() {
        stream.push(record);
        let number = step as u16;
        match step % 6 {
            0 => stream.push(payment(&SMALL, 0, number, 1_000)),
            2 => stream.push(payment(&SMALL, 0, number / 2, 9_000)), // often below the next
            3 => stream.push(payment(&SMALL, 1, number, MAX_AMOUNT)),
            5 => stream.push(payment(&SMALL, 2, number, 1)),
            _ => {}
        }
    }
    stream
}

// @spec NC-GYM-CARD-RULES-WIRE-129, NC-GYM-CARD-RULES-WIRE-137, NC-GYM-CARD-RULES-WIRE-114
#[test]
fn at_version_1_a_stream_with_payments_leaves_the_table_of_the_stream_without_them() {
    let (mut with_payments, mut without) = (model(&SMALL, 1), model(&SMALL, 1));
    for record in paid_stream() {
        let before = with_payments.slots();
        let is_payment = record[20] == 5;
        let outcome = with_payments.push(&record);
        let after = with_payments.slots();
        if is_payment {
            assert_eq!(outcome, REJECTED);
            assert_eq!(differences(&before, &after), []);
        } else {
            assert_eq!(outcome, without.push(&record));
        }
        for id in 4..=6 {
            assert_eq!(slot(&after, id)[28..], [0; 36], "LEDGER bytes 28 to 63");
        }
        for id in 7..=12 {
            assert_eq!(slot(&after, id)[41..], [0; 23], "STATEMENT bytes 41 to 63");
        }
    }
    let table = with_payments.slots();
    assert_eq!(differences(&table, &without.slots()), []);
    assert_eq!(slot(&table, 8)[40], 1, "two statements were cut");
}

// @spec NC-GYM-CARD-RULES-WIRE-114, NC-GYM-CARD-RULES-WIRE-104, NC-GYM-CARD-RULES-WIRE-105
// @spec NC-GYM-CARD-RULES-WIRE-139, NC-GYM-CARD-RULES-WIRE-140
#[test]
#[ignore = "needs lane oracle-settle"]
fn at_version_2_only_a_tick_changes_a_ledger_slot_outside_the_two_fields_a_payment_writes() {
    let mut model = model(&SMALL, 2);
    let mut before = model.slots();
    for record in paid_stream() {
        assert_eq!(model.push(&record), NOTHING);
        let after = model.slots();
        for (id, byte) in differences(&before, &after) {
            if record[22] == TICK {
                let next = (4..=6).contains(&id) && (38..40).contains(&byte);
                assert!(!next, "a TICK changed payment_next of slot {id}");
            } else {
                let intake = match id {
                    1..=3 => byte < 32,
                    4..=6 => (32..40).contains(&byte),
                    13.. => byte < 32,
                    _ => false,
                };
                assert!(intake, "a leg changed byte {byte} of slot {id}");
            }
        }
        for id in 4..=6 {
            let ledger = slot(&after, id);
            assert_eq!(
                (&ledger[28..32], &ledger[40..48], &ledger[57..]),
                (&[0; 4][..], &[0; 8][..], &[0; 7][..])
            );
            assert!(ledger[56] <= 1);
        }
        for id in 7..=12 {
            let cut = slot(&after, id);
            assert_eq!((&cut[42..44], &cut[56..]), (&[0; 2][..], &[0; 8][..]));
            assert!(cut[41] <= 1);
        }
        before = after;
    }
}

// @spec NC-GYM-CARD-RULES-WIRE-023, NC-GYM-CARD-RULES-WIRE-126
#[test]
#[ignore = "needs lane oracle-settle"]
fn every_payment_an_account_can_make_is_credited_down_to_the_lowest_balance_there_is() {
    let mut model = model(&SMALL, 2);
    for number in 0..=65_534 {
        assert_eq!(model.push(&payment(&SMALL, 1, number, MAX_AMOUNT)), NOTHING);
        if number == 30_000 {
            assert_eq!(model.push(&midnight(&SMALL, 0)), NOTHING);
        }
    }
    assert_eq!(model.push(&midnight(&SMALL, 1)), NOTHING);
    let expected = LedgerSlot {
        posted_balance: -6_553_499_934_465,
        payment_next: 65_535,
        cycle_payments: 6_553_499_934_465,
        ..LedgerSlot::default()
    };
    let table = model.slots();
    assert_eq!(slot(&table, 5), expected.bytes());
    // The credit is not cut off at the limit, here 0.
    assert_eq!(
        i64_at(&slot(&table, 2), 8),
        6_553_499_934_465,
        "open_to_buy"
    );
}

// @spec NC-GYM-CARD-PROOF-598, NC-GYM-CARD-PROOF-599, NC-GYM-CARD-PROOF-600
#[test]
#[ignore = "needs lane oracle-settle"]
fn the_last_statement_is_that_of_the_account_asked_for_and_none_without_one() {
    for (rules_version, minimum) in [(1, 0), (2, 3_000)] {
        let mut model = model(&SMALL, rules_version);
        let owed = |cycle, closing_day, due_day| {
            Some(LastStatement {
                cycle,
                closing_day,
                due_day,
                new_balance: 300_000,
                minimum_due: minimum,
            })
        };
        for (step, record) in unpaid_stream().into_iter().enumerate() {
            assert_eq!(model.push(&record), NOTHING);
            // The TICK of day `d` is the record at 5 + d. A day closes with the TICK of the next.
            let day = step as i64 - 5;
            let account_0 = match day {
                ..=8 => None,
                9..=39 => owed(0, 21_192, 21_218),
                _ => owed(1, 21_223, 21_247),
            };
            let account_1 = match day {
                ..=0 => None,
                1..=31 => owed(0, 21_184, 21_207),
                _ => owed(1, 21_215, 21_238),
            };
            let name = format!("version {rules_version}, day {day}");
            assert_eq!(model.last_statement(0), account_0, "account 0, {name}");
            assert_eq!(model.last_statement(1), account_1, "account 1, {name}");
            for account in [2, 3, 4, 133, u32::MAX] {
                assert_eq!(
                    model.last_statement(account),
                    None,
                    "account {account}, {name}"
                );
            }
        }
    }
}

// @spec NC-GYM-CARD-PROOF-598
#[test]
#[ignore = "needs lane oracle-settle"]
fn the_last_statement_of_an_account_in_credit_shows_a_negative_balance_and_asks_for_nothing() {
    let mut model = model(&SMALL, 2);
    assert_eq!(model.push(&open(&SMALL, 0, 1_000, 1)), NOTHING);
    assert_eq!(model.push(&midnight(&SMALL, 0)), NOTHING);
    assert_eq!(model.push(&payment(&SMALL, 0, 0, 700)), NOTHING);
    assert_eq!(model.push(&midnight(&SMALL, 1)), NOTHING);
    let expected = LastStatement {
        cycle: 0,
        closing_day: 21_184,
        due_day: 21_207,
        new_balance: -700,
        minimum_due: 0,
    };
    assert_eq!(model.last_statement(0), Some(expected));
}

// @spec NC-GYM-CARD-PROOF-601
#[test]
#[ignore = "needs lane oracle-settle"]
fn asking_for_the_last_statement_changes_no_slot_and_no_later_outcome() {
    let (mut asked, mut silent) = (model(&SMALL, 2), model(&SMALL, 2));
    for record in paid_stream() {
        assert_eq!(asked.push(&record), silent.push(&record));
        for account in [0, 1, 2, 3, u32::MAX] {
            let answer = asked.last_statement(account);
            assert_eq!(asked.last_statement(account), answer);
        }
        assert_eq!(differences(&asked.slots(), &silent.slots()), []);
    }
}
