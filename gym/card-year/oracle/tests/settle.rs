// lane: oracle-settle
//! Settlement seen through the oracle's public interface, on whole streams. These tests need the intake
//! half of the oracle; the settlement half alone is tested in `src/settle/tests.rs`.

use nc_gym_card_oracle::{LastStatement, Model, Outcome, Params};

const SECOND: u64 = 1_000_000_000;
const MINUTE: u64 = 60 * SECOND;
const HOUR: u64 = 60 * MINUTE;
const DAY: u64 = 24 * HOUR;
const START: u64 = 21_184 * DAY;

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

/// The worked example's parameters: AUTH 1 and 2, LEDGER 3 and 4, STATEMENT 5 and 6, APPROVAL 7 to 14.
const PARAMS: Params = Params {
    accounts: 2,
    start_day: 21_184,
    days: 31,
    approvals: 4,
    issuers: 4,
    rules_version: 1,
    run_tag: 0xC0FFEE,
};

fn sealed(mut record: [u8; 128]) -> [u8; 128] {
    record[44] = 1;
    let mut crc = u32::MAX;
    for byte in record {
        crc ^= u32::from(byte);
        for _ in 0..8 {
            crc = (crc >> 1) ^ (0xEDB8_8320 & (crc & 1).wrapping_neg());
        }
    }
    record[40..44].copy_from_slice(&(!crc).to_le_bytes());
    record
}

fn control(status: u8, sequence_id: u64, timestamp_ns: u64) -> [u8; 128] {
    let mut r = [0; 128];
    r[0..8].copy_from_slice(&sequence_id.to_le_bytes());
    r[8..16].copy_from_slice(&timestamp_ns.to_le_bytes());
    r[22] = status;
    sealed(r)
}

fn tick(timestamp_ns: u64) -> [u8; 128] {
    control(0xFC, 1, timestamp_ns)
}

fn data(kind: u16, slot: u32, timestamp_ns: u64, value: i64) -> [u8; 128] {
    let mut r = [0; 128];
    r[8..16].copy_from_slice(&timestamp_ns.to_le_bytes());
    r[16..20].copy_from_slice(&slot.to_le_bytes());
    r[20..22].copy_from_slice(&kind.to_le_bytes());
    r[22] = 1;
    r[23] = 0xA0;
    r[24..32].copy_from_slice(&value.to_le_bytes());
    r
}

fn open(account: u32, timestamp_ns: u64, limit: i64, cycle_day: u8) -> [u8; 128] {
    let mut r = data(1, 1 + account, timestamp_ns, limit);
    r[64] = cycle_day;
    sealed(r)
}

/// A leg of kind 2, 3 or 4 for an approval slot of the worked example.
fn leg(kind: u16, approval_slot: u32, timestamp_ns: u64, amount: i64) -> [u8; 128] {
    let account = (approval_slot - 7) / 4;
    let slot = if kind == 2 {
        1 + account
    } else {
        approval_slot
    };
    let mut r = data(kind, slot, timestamp_ns, amount);
    r[64..68].copy_from_slice(&(1 + account).to_le_bytes());
    r[68..72].copy_from_slice(&approval_slot.to_le_bytes());
    r[78..80].copy_from_slice(&(1 + account as u16).to_le_bytes());
    sealed(r)
}

fn number(slots: &[u8], slot: usize, off: usize, width: usize) -> u64 {
    let mut raw = [0; 8];
    raw[..width].copy_from_slice(&slots[64 * slot + off..64 * slot + off + width]);
    u64::from_le_bytes(raw)
}

fn fields<const K: usize>(slots: &[u8], slot: usize, at: [(usize, usize); K]) -> [u64; K] {
    at.map(|(off, width)| number(slots, slot, off, width))
}

/// `state`, `response`, `flags`, `hold`, `posted`, `settled_s`.
const APPROVAL: [(usize, usize); 6] = [(48, 1), (49, 1), (50, 1), (52, 4), (56, 4), (60, 4)];
/// `decision_log`, `window_base`, `window_next`, `holds_window`, `open_to_buy`.
const AUTH: [(usize, usize); 5] = [(16, 8), (2, 2), (4, 2), (28, 4), (8, 8)];
/// `posted_balance`, `confirmed_holds`, `cycle_purchases`, `cycles_closed`, `cycle_purchase_count`.
const LEDGER: [(usize, usize); 5] = [(0, 8), (8, 8), (16, 8), (24, 2), (26, 2)];
/// `previous_balance`, `purchases`, `new_balance`, `closing_day`, `cut_day`, `due_day`,
/// `purchase_count`, `cycle_index`, `status`.
const STATEMENT: [(usize, usize); 9] = [
    (0, 8),
    (8, 8),
    (16, 8),
    (24, 4),
    (28, 4),
    (32, 4),
    (36, 2),
    (38, 2),
    (40, 1),
];
/// `last_settle_ns`, `windows_settled`, `days_closed`, `ticks_ignored`, `recon_breaks`.
const WORLD: [(usize, usize); 5] = [(8, 8), (16, 4), (20, 4), (24, 4), (28, 4)];

fn run(records: &[[u8; 128]]) -> Vec<u8> {
    let mut model = Model::new(&PARAMS).unwrap();
    for record in records {
        assert_eq!(model.push(record).dead_letter, None);
    }
    model.slots()
}

// @spec NC-GYM-CARD-RULES-SETTLE-051, NC-GYM-CARD-RULES-SETTLE-052, NC-GYM-CARD-RULES-SETTLE-053, NC-GYM-CARD-RULES-SETTLE-054, NC-GYM-CARD-RULES-SETTLE-055, NC-GYM-CARD-RULES-SETTLE-011, NC-GYM-CARD-RULES-STMT-033, NC-GYM-CARD-RULES-STMT-034
#[test]
fn the_worked_example_leaves_the_stated_table_at_every_stated_point() {
    let mut model = Model::new(&PARAMS).unwrap();
    let mut egress = Vec::new();
    let mut push = |model: &mut Model, record: [u8; 128], want: Outcome| {
        let got = model.push(&record);
        assert_eq!(got, want);
        if got.egress {
            egress.push(u32::from_le_bytes(record[68..72].try_into().unwrap()));
        }
    };
    push(&mut model, open(0, START - HOUR, 50_000, 1), NOTHING);
    push(&mut model, tick(START), NOTHING);
    push(&mut model, control(0xFF, 1, START), BARRIER);
    for hour in 1..=9 {
        push(&mut model, tick(START + hour * HOUR), NOTHING);
    }
    let (first, second) = (
        START + 9 * HOUR + 30 * MINUTE,
        START + 9 * HOUR + 40 * MINUTE,
    );
    push(&mut model, leg(2, 7, first, 30_000), EMITTED);
    push(&mut model, leg(3, 7, first, 30_000), NOTHING);
    push(&mut model, leg(2, 8, second, 25_000), NOTHING);
    push(&mut model, leg(3, 8, second, 25_000), NOTHING);
    let slots = model.slots();
    assert_eq!(slots.len(), 15 * 64);
    assert_eq!(fields(&slots, 1, AUTH), [0x21, 0, 2, 30_000, 50_000]);

    push(&mut model, tick(START + 10 * HOUR), NOTHING);
    let slots = model.slots();
    assert_eq!(fields(&slots, 7, APPROVAL), [1, 1, 0, 30_000, 0, 122_400]);
    assert_eq!(fields(&slots, 8, APPROVAL), [3, 2, 0, 0, 0, 122_400]);
    assert_eq!(fields(&slots, 3, LEDGER), [0, 30_000, 0, 0, 0]);
    assert_eq!(fields(&slots, 1, AUTH), [0, 2, 2, 0, 20_000]);

    for hour in 11..=15 {
        push(&mut model, tick(START + hour * HOUR), NOTHING);
    }
    push(
        &mut model,
        leg(4, 7, START + 15 * HOUR + 15 * MINUTE, 30_000),
        NOTHING,
    );
    let slots = model.slots();
    assert_eq!(
        fields(&slots, 3, LEDGER),
        [0, 30_000, 0, 0, 0],
        "not posted before the TICK"
    );
    assert_eq!(number(&slots, 1, 8, 8), 20_000);

    push(&mut model, tick(START + 16 * HOUR), NOTHING);
    let slots = model.slots();
    assert_eq!(fields(&slots, 7, APPROVAL), [2, 1, 0, 0, 30_000, 144_000]);
    assert_eq!(fields(&slots, 3, LEDGER), [30_000, 0, 30_000, 0, 1]);
    assert_eq!(number(&slots, 1, 8, 8), 20_000);

    for hour in 17..=24 {
        push(&mut model, tick(START + hour * HOUR), NOTHING);
    }
    let slots = model.slots();
    assert_eq!(
        fields(&slots, 5, STATEMENT),
        [0, 30_000, 30_000, 21_184, 21_185, 21_207, 1, 0, 1]
    );
    assert_eq!(fields(&slots, 3, LEDGER), [30_000, 0, 0, 1, 0]);
    assert_eq!(fields(&slots, 0, WORLD), [START + DAY, 25, 1, 0, 0]);
    assert_eq!(egress, [7]);
}

// @spec NC-GYM-CARD-RULES-SETTLE-010, NC-GYM-CARD-RULES-SETTLE-011, NC-GYM-CARD-RULES-STMT-008, NC-GYM-CARD-RULES-STMT-025, NC-GYM-CARD-RULES-STMT-035
#[test]
fn position_between_effective_ticks_and_not_the_timestamp_decides_when_a_leg_is_settled() {
    // The account is opened "on 9 January" and its clearing is stamped "on 30 January", both in the
    // window that ends at midnight of 6 January and closes the 1st to the 5th. Cycle day 3.
    let s = START + 5 * DAY;
    let records = [
        tick(START),
        open(0, START + 8 * DAY, 50_000, 3),
        leg(4, 9, START + 29 * DAY, 1_200),
        tick(START - 1), // ignored: the window stays open
    ];
    let slots = run(&records);
    assert_eq!(
        fields(&slots, 3, LEDGER),
        [0; 5],
        "nothing before the effective TICK"
    );
    assert_eq!(number(&slots, 1, 8, 8), 50_000);
    assert_eq!(fields(&slots, 0, WORLD), [START, 1, 0, 1, 0]);

    let slots = run(&[&records[..], &[tick(s)]].concat());
    assert_eq!(fields(&slots, 9, APPROVAL), [2, 0, 1, 0, 1_200, 6 * 86_400]);
    assert_eq!(fields(&slots, 3, LEDGER), [1_200, 0, 0, 1, 0]);
    // Cut on 6 January: at least 21 days later is the 27th, and the due day is the 26th of February.
    assert_eq!(
        fields(&slots, 5, STATEMENT),
        [0, 1_200, 1_200, 21_186, 21_189, 21_240, 1, 0, 1]
    );
    assert_eq!(number(&slots, 1, 8, 8), 48_800);
}

// @spec NC-GYM-CARD-RULES-WIRE-017
#[test]
fn the_timestamp_of_a_leg_changes_only_the_second_stored_for_it() {
    let stream = |record_at: u64, clearing_at: u64| {
        run(&[
            open(0, START - HOUR, 50_000, 1),
            leg(2, 7, START, 30_000),
            leg(3, 7, record_at, 30_000),
            tick(START + HOUR),
            leg(4, 7, clearing_at, 30_000),
            tick(START + DAY),
        ])
    };
    let mut plain = stream(START, START + 2 * HOUR);
    let mut moved = stream(START + 30 * DAY, START - DAY);
    assert_eq!(fields(&plain, 7, [(8, 4), (20, 4)]), [86_400, 93_600]);
    assert_eq!(fields(&moved, 7, [(8, 4), (20, 4)]), [31 * 86_400, 0]);
    for slots in [&mut plain, &mut moved] {
        slots[64 * 7 + 8..64 * 7 + 12].fill(0);
        slots[64 * 7 + 20..64 * 7 + 24].fill(0);
    }
    assert!(plain == moved);
}

// @spec NC-GYM-CARD-RULES-WIRE-019
#[test]
fn the_sequence_number_of_a_tick_changes_nothing() {
    let stream = |sequence_id: u64| {
        run(&[
            open(0, START - HOUR, 50_000, 1),
            leg(4, 7, START, 30_000),
            control(0xFC, sequence_id, START + DAY),
        ])
    };
    let plain = stream(1);
    assert_eq!(number(&plain, 3, 0, 8), 30_000);
    for sequence_id in [0, 2, u64::MAX] {
        assert!(stream(sequence_id) == plain, "sequence_id {sequence_id}");
    }
}

// ---------------------------------------------------------------------------------------------
// Rules version 2
// ---------------------------------------------------------------------------------------------

/// The payment example's parameters: AUTH 1 and 2, LEDGER 3 and 4, STATEMENT 5 and 6 for account 0 and
/// 7 and 8 for account 1, APPROVAL 9 to 16.
const PARAMS_2: Params = Params {
    days: 60,
    rules_version: 2,
    ..PARAMS
};

/// A leg of kind 2, 3 or 4 of account 0, for an approval slot of the payment example.
fn leg_2(kind: u16, approval_slot: u32, timestamp_ns: u64, amount: i64) -> [u8; 128] {
    let slot = if kind == 2 { 1 } else { approval_slot };
    let mut r = data(kind, slot, timestamp_ns, amount);
    r[64..68].copy_from_slice(&1u32.to_le_bytes());
    r[68..72].copy_from_slice(&approval_slot.to_le_bytes());
    r[78..80].copy_from_slice(&1u16.to_le_bytes());
    sealed(r)
}

/// A `PAYMENT` to account 0.
fn payment(number: u16, timestamp_ns: u64, amount: i64) -> [u8; 128] {
    let mut r = data(5, 3, timestamp_ns, amount);
    r[64..68].copy_from_slice(&1u32.to_le_bytes());
    r[68..70].copy_from_slice(&number.to_le_bytes());
    sealed(r)
}

/// `payments_window`, `payment_next`, `cycle_payments`, `posted_balance`, `past_due`.
const LEDGER_2: [(usize, usize); 5] = [(32, 6), (38, 2), (48, 8), (0, 8), (56, 1)];
/// `previous_balance`, `purchases`, `payments`, `new_balance`, `minimum_due`, `closing_day`, `cut_day`,
/// `due_day`, `purchase_count`, `cycle_index`, `status`, `flags`.
const STATEMENT_2: [(usize, usize); 12] = [
    (0, 8),
    (8, 8),
    (48, 8),
    (16, 8),
    (44, 4),
    (24, 4),
    (28, 4),
    (32, 4),
    (36, 2),
    (38, 2),
    (40, 1),
    (41, 1),
];

// @spec NC-GYM-CARD-RULES-SETTLE-065, NC-GYM-CARD-RULES-SETTLE-067, NC-GYM-CARD-RULES-SETTLE-068, NC-GYM-CARD-RULES-STMT-053, NC-GYM-CARD-RULES-STMT-054, NC-GYM-CARD-RULES-STMT-055, NC-GYM-CARD-RULES-STMT-056, NC-GYM-CARD-PROOF-598
#[test]
#[ignore = "needs lane oracle-intake"]
fn the_payment_example_leaves_the_stated_table_at_every_stated_point() {
    let mut model = Model::new(&PARAMS_2).unwrap();
    assert_eq!(model.slot_count(), 17);
    let at = |day: u64, hour: u64, minute: u64| day * DAY + hour * HOUR + minute * MINUTE;
    let legs = [
        leg_2(2, 9, at(21_184, 9, 30), 30_000),
        leg_2(3, 9, at(21_184, 9, 30), 30_000),
        leg_2(2, 10, at(21_184, 9, 40), 25_000),
        leg_2(3, 10, at(21_184, 9, 40), 25_000),
        leg_2(4, 9, at(21_184, 15, 15), 30_000),
        payment(0, at(21_207, 18, 30), 10_000),
        payment(0, at(21_207, 20, 30), 10_000),
    ];
    let mut waiting = legs.iter().peekable();
    let mut egress = 0;
    assert_eq!(model.push(&open(0, START - HOUR, 50_000, 1)), NOTHING);
    for hour in 0..=(21_239 - 21_184) * 24 {
        let now = START + hour * HOUR;
        let stamped = |r: &[u8; 128]| u64::from_le_bytes(r[8..16].try_into().unwrap());
        while let Some(record) = waiting.next_if(|r| stamped(r) < now) {
            let outcome = model.push(record);
            assert_eq!((outcome.dead_letter, outcome.checkpoint), (None, false));
            egress += u32::from(outcome.egress);
        }
        if now == at(21_207, 19, 0) {
            let slots = model.slots();
            assert_eq!(
                fields(&slots, 3, LEDGER_2),
                [10_000, 1, 0, 30_000, 0],
                "before the TICK"
            );
            assert_eq!(number(&slots, 1, 8, 8), 20_000);
        }
        assert_eq!(model.push(&tick(now)), NOTHING);
        if now % DAY == 0 {
            assert_eq!(model.push(&control(0xFF, 1 + hour / 24, now)), BARRIER);
        }
        if now == at(21_185, 0, 0) {
            assert_eq!(
                fields(&model.slots(), 5, STATEMENT_2),
                [0, 30_000, 0, 30_000, 2_500, 21_184, 21_185, 21_207, 1, 0, 1, 0]
            );
        }
        if [at(21_207, 19, 0), at(21_207, 21, 0)].contains(&now) {
            let slots = model.slots();
            assert_eq!(fields(&slots, 3, LEDGER_2), [0, 1, 10_000, 20_000, 0]);
            assert_eq!(number(&slots, 1, 8, 8), 30_000);
        }
        if now == at(21_208, 0, 0) {
            assert_eq!(number(&model.slots(), 3, 56, 1), 0, "paid by the due day");
        }
        if now == at(21_216, 0, 0) {
            let slots = model.slots();
            assert_eq!(
                fields(&slots, 6, STATEMENT_2),
                [30_000, 0, 10_000, 20_000, 2_500, 21_215, 21_216, 21_238, 0, 1, 1, 0]
            );
            assert_eq!(fields(&slots, 3, [(48, 8), (24, 2)]), [0, 2]);
            let last = LastStatement {
                cycle: 1,
                closing_day: 21_215,
                due_day: 21_238,
                new_balance: 20_000,
                minimum_due: 2_500,
            };
            assert_eq!(model.last_statement(0), Some(last));
        }
    }
    let slots = model.slots();
    assert_eq!(fields(&slots, 3, LEDGER_2), [0, 1, 0, 20_000, 1]);
    assert_eq!(number(&slots, 1, 8, 8), 30_000);
    assert_eq!((waiting.next(), egress), (None, 1));
}

// @spec NC-GYM-CARD-RULES-STMT-051, NC-GYM-CARD-RULES-STMT-048
#[test]
#[ignore = "needs lane oracle-intake"]
fn a_payment_directly_after_the_step_of_the_due_day_changes_the_mark_and_no_decision() {
    // The payment is stamped after the due day in both streams: its position decides.
    let run = |in_time: bool, last_day: u64| {
        let paid = payment(0, START + 40 * DAY, 25_000);
        let due_day_over = tick(START + 24 * DAY);
        let around = if in_time {
            [paid, due_day_over]
        } else {
            [due_day_over, paid]
        };
        let mut records = vec![
            open(0, START - HOUR, 50_000, 1),
            leg_2(4, 9, START, 30_000),
            tick(START),
            tick(START + DAY),
        ];
        records.extend(around);
        records.push(tick(START + 24 * DAY + HOUR));
        // Approved only with the payment credited, then declined.
        records.push(leg_2(2, 10, START + 25 * DAY, 45_000));
        records.push(leg_2(2, 11, START + 25 * DAY, 1));
        records.extend((26..=last_day).map(|day| tick(START + day * DAY)));
        let mut model = Model::new(&PARAMS_2).unwrap();
        let outcomes: Vec<Outcome> = records.iter().map(|r| model.push(r)).collect();
        assert!(outcomes.iter().all(|o| o.dead_letter.is_none()));
        let emitted: Vec<[u8; 128]> = records
            .iter()
            .zip(&outcomes)
            .filter_map(|(r, o)| o.egress.then_some(*r))
            .collect();
        (emitted, model.slots())
    };
    for (last_day, slot, byte) in [(26, 3, 56), (32, 6, 41), (58, 6, 41)] {
        let (in_time, late) = (run(true, last_day), run(false, last_day));
        assert_eq!(in_time.0, [leg_2(2, 10, START + 25 * DAY, 45_000)]);
        assert_eq!(in_time.0, late.0);
        let differ: Vec<usize> = (0..late.1.len())
            .filter(|&k| in_time.1[k] != late.1[k])
            .collect();
        assert_eq!(differ, [64 * slot + byte], "up to day {last_day}");
        assert_eq!(late.1[64 * slot + byte], 1);
    }
}

// @spec NC-GYM-CARD-RULES-STMT-042, NC-GYM-CARD-RULES-STMT-043
#[test]
#[ignore = "needs lane oracle-intake"]
fn a_payment_stamped_after_the_closing_day_is_on_the_statement_that_ends_its_window() {
    let mut model = Model::new(&PARAMS_2).unwrap();
    for record in [
        open(0, START - HOUR, 50_000, 1),
        tick(START),
        payment(0, START + 40 * DAY, 10_000),
        tick(START + DAY),
        payment(1, START, 700),
        tick(START + 32 * DAY),
    ] {
        assert_eq!(model.push(&record), NOTHING);
    }
    let slots = model.slots();
    assert_eq!(fields(&slots, 5, [(48, 8), (24, 4)]), [10_000, 21_184]);
    assert_eq!(fields(&slots, 6, [(48, 8), (24, 4)]), [700, 21_215]);
}

// @spec NC-GYM-CARD-PROOF-598, NC-GYM-CARD-PROOF-599, NC-GYM-CARD-PROOF-600, NC-GYM-CARD-PROOF-601
#[test]
fn asking_for_the_last_statement_of_a_version_1_run_changes_nothing_and_finds_no_minimum() {
    let records = [
        open(0, START - HOUR, 50_000, 1),
        leg(2, 7, START, 30_000),
        leg(3, 7, START, 30_000),
        tick(START),
        leg(4, 7, START + HOUR, 30_000),
        tick(START + DAY),
        leg(2, 8, START + DAY, 20_001),
        leg(2, 9, START + DAY, 20_000),
        tick(START + 31 * DAY),
    ];
    let (mut asked, mut plain) = (Model::new(&PARAMS).unwrap(), Model::new(&PARAMS).unwrap());
    let cut = LastStatement {
        cycle: 0,
        closing_day: 21_184,
        due_day: 21_207,
        new_balance: 30_000,
        minimum_due: 0,
    };
    for (k, record) in records.iter().enumerate() {
        assert_eq!(asked.push(record), plain.push(record), "record {k}");
        assert_eq!(
            asked.last_statement(0),
            (k >= 5).then_some(cut),
            "record {k}"
        );
        for account in [1, 2, u32::MAX] {
            assert_eq!(
                asked.last_statement(account),
                None,
                "record {k}, account {account}"
            );
        }
        assert!(asked.slots() == plain.slots(), "record {k}");
    }
}
