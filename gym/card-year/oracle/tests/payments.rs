// lane: oracle-intake
//! Rules version 2 at intake: the run parameter `R`, the `PAYMENT` record and what it does to the
//! LEDGER slot (`rules-design.md` §2.1, §3 and §5.6), and that at `R = 1` all of it is as it was. What
//! a TICK makes of a payment is in `payments_with_settlement.rs`.

mod support;

use nc_gym_card_oracle::{record_crc, DeadLetter, LastStatement, Model, Outcome, Params};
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

fn dead(reason: u16, op_index: u8) -> Outcome {
    Outcome {
        dead_letter: Some(DeadLetter { reason, op_index }),
        ..NOTHING
    }
}
fn host(reason: u16) -> Outcome {
    dead(reason, 0xFF)
}
fn application() -> Outcome {
    dead(11, 0)
}

fn params(world: &World, rules_version: u32) -> Params {
    Params {
        accounts: world.accounts,
        start_day: world.start_day,
        days: world.days,
        approvals: world.approvals,
        issuers: world.issuers,
        rules_version,
        run_tag: 0xFEED_0000_0000_0002,
        late_fee_first: 3_000,
        late_fee_repeat: 4_100,
        hold_days: 7,
    }
}
fn model(world: &World, rules_version: u32) -> Model {
    Model::new(&params(world, rules_version)).expect("accepted parameters")
}

/// A model of `SMALL` in which account 0 is open, owes for a clearing to come and holds an approval.
/// At version 2 it has also taken payment 3, of 250 cents: a rejected record has something to spoil.
fn lived_in(rules_version: u32) -> Model {
    let mut model = model(&SMALL, rules_version);
    assert_eq!(model.push(&open(&SMALL, 0, 50_000, 9)), NOTHING);
    assert_eq!(model.push(&leg(&SMALL, DECIDE, 0, 0, 10_000)), EMITTED);
    assert_eq!(model.push(&leg(&SMALL, CLEARING, 0, 0, 10_000)), NOTHING);
    if rules_version == 2 {
        assert_eq!(model.push(&payment(&SMALL, 0, 3, 250)), NOTHING);
    }
    model
}

/// Pushes `record` to a lived-in model and checks the outcome and that no slot changed.
fn assert_rejected(rules_version: u32, name: &str, record: &Record, expected: Outcome) {
    let mut model = lived_in(rules_version);
    let before = model.slots();
    assert_eq!(model.push(record), expected, "{name}");
    assert_eq!(
        differences(&before, &model.slots()),
        [],
        "{name}: a rejected record changes no slot"
    );
}

/// Every slot is zero but the listed ones, which hold exactly the listed bytes.
fn assert_table(model: &Model, expected: &[(u32, [u8; 64])], name: &str) {
    let table = model.slots();
    for id in 0..(table.len() / 64) as u32 {
        let wanted = expected
            .iter()
            .find(|(slot, _)| *slot == id)
            .map_or([0; 64], |(_, bytes)| *bytes);
        assert_eq!(slot(&table, id), wanted, "{name}: slot {id}");
    }
}

/// A LEDGER slot no TICK has touched.
fn taken(payments_window: u64, payment_next: u16) -> [u8; 64] {
    LedgerSlot {
        payments_window,
        payment_next,
        ..LedgerSlot::default()
    }
    .bytes()
}

// ---- the run parameter R --------------------------------------------------------------------

// @spec NC-GYM-CARD-RULES-WIRE-008, NC-GYM-CARD-PROOF-206
#[test]
fn both_rules_versions_are_accepted_and_start_from_the_same_empty_table() {
    let _: fn(&Model, u32) -> Option<LastStatement> = Model::last_statement;
    let longest = World {
        start_day: 60_000,
        days: 3_660,
        statements: 121,
        ..SMALL
    };
    for world in [SMALL, EXAMPLE, PAYMENT_EXAMPLE, SLICE, longest] {
        for rules_version in [1, 2] {
            let model = model(&world, rules_version);
            assert_eq!(model.slot_count(), u64::from(world.slot_count()));
            let table = model.slots();
            assert_eq!(table.len(), world.slot_count() as usize * 64);
            assert!(table.iter().all(|&byte| byte == 0));
        }
    }
}

/// The names a refusal can use that occur as whole words in `message`.
fn named_parameters(message: &str) -> Vec<&'static str> {
    let words: Vec<&str> = message
        .split(|c: char| !(c.is_ascii_alphanumeric() || c == '_'))
        .collect();
    let names = [
        "A",
        "START_DAY",
        "DAYS",
        "N",
        "I",
        "rules_version",
        "RUN_TAG",
    ];
    names
        .into_iter()
        .filter(|name| words.contains(name))
        .collect()
}

// @spec NC-GYM-CARD-RULES-WIRE-124, NC-GYM-CARD-RULES-WIRE-009, NC-GYM-CARD-PROOF-597
// @spec NC-GYM-CARD-PROOF-207
#[test]
fn any_other_rules_version_is_refused_by_name_whatever_else_is_wrong() {
    let refusal = |refused: Params| {
        let message = Model::new(&refused)
            .err()
            .unwrap_or_else(|| panic!("accepted {refused:?}"));
        named_parameters(&message)
    };
    // 257 and 65,538 are 1 and 2 in fewer bits.
    for rules_version in [0, 6, 257, 65_538, u32::MAX] {
        let bad = params(&SMALL, rules_version);
        assert_eq!(refusal(bad), ["rules_version"]);
        assert_eq!(refusal(Params { run_tag: 0, ..bad }), ["rules_version"]);
        // Judged first of all: it decides which rules the other parameters are read under.
        assert_eq!(refusal(Params { issuers: 0, ..bad }), ["rules_version"]);
        assert_eq!(refusal(Params { accounts: 0, ..bad }), ["rules_version"]);
        let accounts = u32::MAX; // too large a table
        assert_eq!(refusal(Params { accounts, ..bad }), ["rules_version"]);
    }
    let good = params(&SMALL, 2);
    assert_eq!(refusal(Params { run_tag: 0, ..good }), ["RUN_TAG"]);
    assert_eq!(
        refusal(Params {
            days: 3_661,
            ..good
        }),
        ["DAYS"]
    );
    let accounts = u32::MAX;
    assert_eq!(refusal(Params { accounts, ..good }), ["A", "N"]);
}

/// Records of the four version 1 kinds, a CHECKPOINT and an END_OF_STREAM that a lived-in model accepts.
fn version_1_records() -> [Record; 6] {
    [
        open(&SMALL, 1, 50_000, 9),
        leg(&SMALL, DECIDE, 0, 1, 10_000),
        leg(&SMALL, RECORD, 0, 0, 10_000),
        leg(&SMALL, CLEARING, 0, 1, 10_000),
        control(CHECKPOINT, 1, 0),
        control(END, 0, 0),
    ]
}

// @spec NC-GYM-CARD-RULES-WIRE-125, NC-GYM-CARD-RULES-WIRE-070
#[test]
fn a_record_of_no_payment_has_the_same_outcome_and_effect_under_both_versions_whatever_byte_is_changed(
) {
    // Between TICKs there is no exception: the three fields that may differ are written by TICKs only.
    let start = || {
        let mut model = model(&SMALL, 2);
        for record in [
            open(&SMALL, 0, 50_000, 9),
            leg(&SMALL, DECIDE, 0, 0, 10_000),
            leg(&SMALL, CLEARING, 0, 0, 10_000),
        ] {
            model.push(&record);
        }
        model
    };
    let (mut accepted, mut rejected) = (0, 0);
    for record in version_1_records() {
        for at in 0..128 {
            for flip in [0x00, 0x01, 0x04, 0x80, 0xFF] {
                let mut changed = record;
                changed[at] ^= flip;
                if (changed[20], changed[21]) == (5, 0) {
                    continue; // a payment
                }
                for changed in [sealed(changed), changed] {
                    let (mut one, mut two) = (lived_in(1), start());
                    let outcome = two.push(&changed);
                    assert_eq!(one.push(&changed), outcome, "byte {at} ^ {flip:#04x}");
                    assert_eq!(differences(&one.slots(), &two.slots()), []);
                    if outcome.dead_letter.is_some() {
                        rejected += 1;
                    } else {
                        accepted += 1;
                    }
                }
            }
        }
    }
    assert!(accepted > 100 && rejected > 1_000, "{accepted}, {rejected}");
}

// @spec NC-GYM-CARD-RULES-WIRE-129, NC-GYM-CARD-RULES-WIRE-137, NC-GYM-CARD-RULES-WIRE-070
// @spec NC-GYM-CARD-RULES-WIRE-086
#[test]
fn at_version_1_a_payment_is_an_unknown_kind_that_changes_nothing_after_the_host_checks() {
    let good = payment(&SMALL, 0, 4, 10_000);
    assert_rejected(1, "a payment", &good, application());
    assert_rejected(
        1,
        "the first payment",
        &payment(&SMALL, 0, 0, 1),
        application(),
    );
    assert_rejected(1, "no CRC", &without_crc(&good), application());
    assert_rejected(1, "to an AUTH slot", &with(&good, 16, &[1]), application());
    // The payload and address of a leg, under the kind of a payment.
    for kind in [DECIDE, RECORD, CLEARING] {
        let record = with(&leg(&SMALL, kind, 0, 1, 10_000), 20, &[5]);
        assert_rejected(1, "a leg renamed", &record, application());
    }
    let opening = with(&open(&SMALL, 1, 50_000, 9), 20, &[5]);
    assert_rejected(1, "an opening renamed", &opening, application());

    let mut wrong_crc = good;
    wrong_crc[64] ^= 1;
    assert_rejected(1, "a wrong CRC", &wrong_crc, host(4));
    assert_rejected(1, "a scratch byte", &with(&good, 48, &[1]), host(5));
    assert_rejected(1, "layout 9", &with(&good, 23, &[9]), host(6));
    assert_rejected(1, "layout 1", &with(&good, 23, &[1]), host(7));
    assert_rejected(1, "slot 133", &with(&good, 16, &[133]), host(8));
}

// ---- the PAYMENT record ---------------------------------------------------------------------

// @spec NC-GYM-CARD-RULES-WIRE-136
#[test]
fn the_known_answer_payment_has_the_printed_crc() {
    assert_eq!(record_crc(&known_payment()), 0x97B2_CDEF);
}

// @spec NC-GYM-CARD-RULES-WIRE-127, NC-GYM-CARD-RULES-WIRE-128, NC-GYM-CARD-RULES-WIRE-104
// @spec NC-GYM-CARD-RULES-AUTH-049, NC-GYM-CARD-RULES-AUTH-050, NC-GYM-CARD-RULES-AUTH-054
// @spec NC-GYM-CARD-PROOF-211
#[test]
fn the_known_answer_payment_is_read_from_its_printed_bytes_into_ledger_slot_3() {
    let mut model = model(&PAYMENT_EXAMPLE, 2);
    assert_eq!(model.push(&known_payment()), NOTHING);
    let mut expected = [0; 64];
    expected[32..40].copy_from_slice(&[0x10, 0x27, 0, 0, 0, 0, 1, 0]);
    assert_table(&model, &[(3, expected)], "after the payment");

    // Bytes that tell every field and its order apart: account 1, number 0x0201, 0x030405 cents.
    let mut second = with(&known_payment(), 16, &[4]);
    second = with(&second, 24, &[5, 4, 3]);
    second = with(&second, 64, &[2, 0, 0, 0, 1, 2]);
    assert_eq!(model.push(&second), NOTHING);
    let mut other = [0; 64];
    other[32..40].copy_from_slice(&[5, 4, 3, 0, 0, 0, 2, 2]);
    assert_table(&model, &[(3, expected), (4, other)], "after a second");
}

// @spec NC-GYM-CARD-RULES-WIRE-130, NC-GYM-CARD-RULES-WIRE-131, NC-GYM-CARD-RULES-WIRE-127
// @spec NC-GYM-CARD-RULES-WIRE-134
#[test]
fn of_every_pair_of_slots_only_a_ledger_slot_and_the_auth_slot_of_its_account_make_a_payment() {
    // `SMALL`: AUTH 1 to 3, LEDGER 4 to 6. The pairs whose difference is A while the addressed slot is
    // no LEDGER slot are among these: (0, 3), (4, 7), (10, 13) and so on.
    let ids = (0..=134).chain([257, 65_537, 16_777_217, u32::MAX - 2, u32::MAX]);
    let mut accepted = Vec::new();
    for account_slot in ids {
        for domain in 0..133 {
            let mut record = with(&payment(&SMALL, 0, 4, 10), 16, &u32::to_le_bytes(domain));
            record = with(&record, 64, &account_slot.to_le_bytes());
            let mut model = model(&SMALL, 2);
            let outcome = model.push(&record);
            let name = format!("to slot {domain}, account slot {account_slot}");
            if outcome == NOTHING {
                accepted.push((account_slot, domain));
                assert_table(&model, &[(domain, taken(10, 5))], &name);
            } else {
                assert_eq!(outcome, application(), "{name}");
                assert_table(&model, &[], &name);
            }
        }
    }
    assert_eq!(accepted, [(1, 4), (2, 5), (3, 6)]);
}

// @spec NC-GYM-CARD-RULES-WIRE-127, NC-GYM-CARD-RULES-WIRE-131, NC-GYM-CARD-RULES-WIRE-134
#[test]
fn a_payment_reaches_the_ledger_of_an_account_whose_slots_need_more_than_one_byte() {
    // `SLICE`: AUTH 1 to 1,000, LEDGER 1,001 to 2,000.
    for (a, account_slot, domain) in [(255, 256_u32, 1_256_u32), (999, 1_000, 2_000)] {
        let record = payment(&SLICE, a, 0, 10);
        assert_eq!(record[16..20], domain.to_le_bytes());
        assert_eq!(record[64..68], account_slot.to_le_bytes());
        let mut model = model(&SLICE, 2);
        assert_eq!(model.push(&record), NOTHING);
        assert_table(
            &model,
            &[(domain, taken(10, 1))],
            "account slot and ledger agree",
        );
        // The same number in the low byte only.
        let other = with(&record, 64, &(account_slot - 256).to_le_bytes());
        assert_eq!(model.push(&other), application());
    }
}

// @spec NC-GYM-CARD-RULES-WIRE-132, NC-GYM-CARD-RULES-WIRE-133, NC-GYM-CARD-RULES-WIRE-128
// @spec NC-GYM-CARD-RULES-WIRE-068, NC-GYM-CARD-RULES-WIRE-069, NC-GYM-CARD-RULES-WIRE-073
// @spec NC-GYM-CARD-RULES-WIRE-074, NC-GYM-CARD-RULES-WIRE-086, NC-GYM-CARD-RULES-WIRE-087
#[test]
fn a_payment_with_a_field_out_of_range_is_dead_lettered_with_reason_11_and_changes_nothing() {
    let good = payment(&SMALL, 0, 4, 10_000);
    let mut taker = lived_in(2);
    assert_eq!(taker.push(&good), NOTHING, "without a fault it is taken");
    assert_eq!(slot(&taker.slots(), 4), taken(10_250, 5));

    let time = |ns: u64| with(&good, 8, &ns.to_le_bytes());
    let amount = |cents: i64| with(&good, 24, &cents.to_le_bytes());
    let secondary = |value: u64| with(&good, 32, &value.to_le_bytes());
    let rows = [
        ("no CRC", without_crc(&good)),
        ("a nanosecond too early", time(SMALL.open_ns() - 1)),
        ("at the end of the range", time(SMALL.end_ns())),
        ("the largest time", time(u64::MAX)),
        ("amount 0", amount(0)),
        ("amount -1", amount(-1)),
        ("the smallest amount", amount(i64::MIN)),
        ("a cent above the largest", amount(MAX_AMOUNT + 1)),
        ("2^32 + 1, which is 1 in 32 bits", amount((1 << 32) + 1)),
        ("secondary 1", secondary(1)),
        ("secondary 2^63", secondary(1 << 63)),
        ("payment number 65,535", with(&good, 68, &[0xFF, 0xFF])),
    ];
    for (name, record) in rows {
        assert_rejected(2, name, &record, application());
    }
    for at in 70..128 {
        for value in [0x01, 0x80] {
            let used = with(&good, at, &[value]);
            assert_rejected(2, &format!("byte {at} = {value}"), &used, application());
        }
    }
}

// @spec NC-GYM-CARD-RULES-WIRE-127, NC-GYM-CARD-RULES-WIRE-041, NC-GYM-CARD-RULES-WIRE-056
#[test]
fn at_version_2_a_payment_passes_through_the_same_host_checks_first() {
    let good = payment(&SMALL, 0, 4, 10_000);
    let mut wrong_crc = good;
    wrong_crc[68] ^= 1;
    let faulty = with(&good, 127, &[1]); // fails an application check as well
    let rows = [
        ("a wrong CRC", wrong_crc, 4),
        ("status 0x02", with(&faulty, 22, &[0x02]), 3),
        ("status 0xEE", with(&faulty, 22, &[0xEE]), 1),
        ("status 0x03", with(&faulty, 22, &[0x03]), 2),
        ("a scratch byte", with(&faulty, 63, &[1]), 5),
        ("layout 6", with(&faulty, 23, &[6]), 6),
        ("layout 5", with(&faulty, 23, &[5]), 7),
        ("slot 133", with(&faulty, 16, &[133]), 8),
    ];
    for (name, record, reason) in rows {
        assert_rejected(2, name, &record, host(reason));
    }
}

// @spec NC-GYM-CARD-RULES-WIRE-041, NC-GYM-CARD-RULES-WIRE-127, NC-GYM-CARD-RULES-WIRE-129
#[test]
fn a_payment_with_every_fault_gets_the_reason_of_the_first_check_and_each_repair_reveals_the_next()
{
    let mut record = payment(&SMALL, 0, 4, 0);
    record[22] = 0x02;
    record[23] = 0x77;
    record[48] = 1;
    put(&mut record, 16, &133_u32.to_le_bytes());
    assert_ne!(sealed(record), record, "the chain starts with a wrong CRC");
    // (offset, byte that repairs one field, outcome once it is in place)
    let repairs = [
        (40, 0, host(3)), // `with` seals: the first repair is the CRC alone
        (22, 0x01, host(5)),
        (48, 0, host(6)),
        (23, 0x05, host(7)),
        (23, 0xA0, host(8)),
        (16, 4, application()),
    ];
    for rules_version in [1, 2] {
        assert_rejected(rules_version, "every fault", &record, host(4));
        let mut record = record;
        for (at, byte, expected) in repairs {
            record = with(&record, at, &[byte]);
            let name = format!("version {rules_version}, byte {at} repaired");
            assert_rejected(rules_version, &name, &record, expected);
        }
        // The amount is the last fault; without it version 2 takes the payment.
        let expected = if rules_version == 2 {
            NOTHING
        } else {
            application()
        };
        assert_eq!(
            lived_in(rules_version).push(&with(&record, 24, &[1])),
            expected
        );
    }
}

// @spec NC-GYM-CARD-RULES-WIRE-070
#[test]
fn at_version_2_a_kind_other_than_1_to_5_is_dead_lettered_whatever_it_looks_like() {
    let shapes = [
        payment(&SMALL, 0, 4, 10_000),
        open(&SMALL, 1, 50_000, 9),
        leg(&SMALL, DECIDE, 0, 1, 10_000),
        leg(&SMALL, CLEARING, 0, 1, 10_000),
    ];
    let kinds = (0..=600).filter(|kind| !(1..=5).contains(kind));
    for kind in kinds.chain([0x0500, 0x8005, u16::MAX]) {
        for shape in shapes {
            let record = with(&shape, 20, &kind.to_le_bytes());
            assert_rejected(2, &format!("kind {kind}"), &record, application());
        }
    }
}

// @spec NC-GYM-CARD-RULES-WIRE-134, NC-GYM-CARD-RULES-WIRE-017, NC-GYM-CARD-RULES-WIRE-018
// @spec NC-GYM-CARD-PROOF-211
#[test]
fn a_payment_at_the_edge_of_every_range_is_taken_and_neither_time_nor_message_number_is_stored() {
    let good = payment(&SMALL, 0, 4, 10_000);
    let rows = [
        ("as built", good, 10_000, 5),
        (
            "the first nanosecond",
            with(&good, 8, &SMALL.open_ns().to_le_bytes()),
            10_000,
            5,
        ),
        (
            "the last nanosecond",
            with(&good, 8, &(SMALL.end_ns() - 1).to_le_bytes()),
            10_000,
            5,
        ),
        ("message number 0", with(&good, 0, &[0; 8]), 10_000, 5),
        (
            "the largest message number",
            with(&good, 0, &[0xFF; 8]),
            10_000,
            5,
        ),
        ("one cent", payment(&SMALL, 0, 4, 1), 1, 5),
        (
            "the largest amount",
            payment(&SMALL, 0, 4, MAX_AMOUNT),
            99_999_999,
            5,
        ),
        (
            "the largest number",
            payment(&SMALL, 0, 65_534, 7),
            7,
            65_535,
        ),
    ];
    for (name, record, amount, next) in rows {
        let mut model = lived_in(2);
        let mut expected = model.slots();
        expected[4 * 64..5 * 64].copy_from_slice(&taken(250 + amount, next));
        assert_eq!(model.push(&record), NOTHING, "{name}");
        assert_eq!(differences(&expected, &model.slots()), [], "{name}");
    }
}

// ---- the payment leg ------------------------------------------------------------------------

// @spec NC-GYM-CARD-RULES-AUTH-049, NC-GYM-CARD-RULES-AUTH-050, NC-GYM-CARD-RULES-AUTH-051
// @spec NC-GYM-CARD-RULES-AUTH-052, NC-GYM-CARD-RULES-AUTH-053, NC-GYM-CARD-RULES-WIRE-134
// @spec NC-GYM-CARD-RULES-WIRE-020, NC-GYM-CARD-PROOF-211
#[test]
fn a_payment_counts_when_its_number_is_at_or_above_the_next_and_changes_nothing_when_it_is_below() {
    // Per run: (payment number, amount, payments_window after, payment_next after).
    let runs: [&[(u16, i64, u64, u16)]; 5] = [
        // In order, all with one timestamp.
        &[(3, 10, 10, 4), (4, 200, 210, 5), (5, 3_000, 3_210, 6)],
        // Overtaken: 3 and 4 were never taken and never will be.
        &[(5, 10, 10, 6), (3, 200, 10, 6), (4, 3_000, 10, 6)],
        // Repeated, with the same and with other amounts, then the next.
        &[
            (0, 10, 10, 1),
            (0, 10, 10, 1),
            (0, MAX_AMOUNT, 10, 1),
            (1, 5, 15, 2),
            (0, 1, 15, 2),
            (1, 5, 15, 2),
        ],
        // Gaps, and across the byte boundary of the number.
        &[
            (255, 1, 1, 256),
            (256, 1, 2, 257),
            (255, 1, 2, 257),
            (1_000, 1, 3, 1_001),
        ],
        // The end of the numbers: after 65,534 nothing is ever taken again.
        &[
            (65_533, 1, 1, 65_534),
            (65_534, 2, 3, 65_535),
            (65_534, 4, 3, 65_535),
            (0, 8, 3, 65_535),
            (65_533, 16, 3, 65_535),
        ],
    ];
    for run in runs {
        let mut model = model(&SMALL, 2);
        for &(number, amount, window, next) in run {
            let record = payment(&SMALL, 1, number, amount);
            assert_eq!(model.push(&record), NOTHING, "number {number} in {run:?}");
            assert_table(
                &model,
                &[(5, taken(window, next))],
                &format!("number {number} in {run:?}"),
            );
        }
    }
}

// @spec NC-GYM-CARD-RULES-WIRE-138, NC-GYM-CARD-RULES-WIRE-126, NC-GYM-CARD-RULES-AUTH-053
#[test]
fn the_window_holds_more_than_32_bits_and_every_payment_an_account_can_make() {
    let mut model = model(&SMALL, 2);
    for number in 0..=65_534 {
        assert_eq!(model.push(&payment(&SMALL, 2, number, MAX_AMOUNT)), NOTHING);
        if number == 42 {
            // 43 payments: 4,299,999,957 is 0x1_004C_CAD5.
            let ledger = slot(&model.slots(), 6);
            assert_eq!(ledger[32..40], [0xD5, 0xCA, 0x4C, 0x00, 0x01, 0x00, 43, 0]);
            assert_eq!(ledger, taken(4_299_999_957, 43));
        }
    }
    let all = [(6, taken(6_553_499_934_465, 65_535))];
    assert_table(&model, &all, "65,535 payments of the largest amount");
    assert_eq!(model.push(&payment(&SMALL, 2, 65_534, MAX_AMOUNT)), NOTHING);
    assert_table(&model, &all, "and one more");
}

// @spec NC-GYM-CARD-RULES-AUTH-054, NC-GYM-CARD-RULES-WIRE-134, NC-GYM-CARD-RULES-WIRE-112
#[test]
fn a_payment_to_an_account_that_is_not_open_is_taken_and_touches_neither_its_limit_nor_its_log() {
    let mut model = model(&SMALL, 2);
    assert_eq!(model.push(&payment(&SMALL, 0, 0, 500)), NOTHING);
    assert_table(&model, &[(4, taken(500, 1))], "before the opening");
    assert_eq!(model.push(&open(&SMALL, 0, 1_000, 9)), NOTHING);
    let mut auth = AuthSlot {
        status: 1,
        cycle_day: 9,
        open_to_buy: 1_000,
        credit_limit: 1_000,
        ..AuthSlot::default()
    };
    let expected = [(1, auth.bytes()), (4, taken(500, 1))];
    assert_table(&model, &expected, "the opening leaves the payment");

    assert_eq!(model.push(&payment(&SMALL, 0, 1, 70)), NOTHING);
    let decline = leg(&SMALL, DECIDE, 0, 0, 1_001);
    assert_eq!(
        model.push(&decline),
        NOTHING,
        "it frees nothing before a TICK"
    );
    assert_eq!(model.push(&leg(&SMALL, DECIDE, 0, 1, 1_000)), EMITTED);
    auth.decision_log = 0x12;
    auth.window_next = 2;
    auth.holds_window = 1_000;
    let expected = [(1, auth.bytes()), (4, taken(570, 2))];
    assert_table(&model, &expected, "after two payments and two requests");
}

// @spec NC-GYM-CARD-RULES-AUTH-048, NC-GYM-CARD-RULES-AUTH-052, NC-GYM-CARD-RULES-WIRE-112
// @spec NC-GYM-CARD-RULES-WIRE-114, NC-GYM-CARD-RULES-WIRE-126
#[test]
fn in_a_hostile_stream_with_payments_a_leg_changes_only_the_bytes_of_its_kind_in_its_slot() {
    let numbers = [0, 1, 2, 7, 8, 300, 299, 40_000];
    let amounts = [1, 255, 70_000, MAX_AMOUNT];
    let total = 5 * 3 * 8 * 4;
    let mut model = model(&SMALL, 2);
    let mut before = model.slots();
    let mut changed_by_kind = [0; 6];
    // The last model of the LEDGER slots: (payments_window, payment_next) of each account.
    let mut ledgers = [(0, 0); 3];
    for step in 0..total {
        let pick = (step * 7_919 + 13) % total; // 7,919 is prime and divides no factor of `total`
        let kind = 1 + (pick % 5) as u16;
        let a = (pick / 5 % 3) as u32;
        let choice = pick / 15 % 8;
        let amount = amounts[pick / 120 % 4];
        let record = match kind {
            OPEN => open(&SMALL, a, amount, 1 + (pick % 28) as u8),
            PAYMENT => payment(&SMALL, a, numbers[choice], amount),
            _ => leg(&SMALL, kind, a, 5 * choice as u32, amount),
        };
        if kind == PAYMENT {
            let (window, next) = &mut ledgers[a as usize];
            if numbers[choice] >= *next {
                *window += amount as u64;
                *next = numbers[choice] + 1;
            }
        }
        let outcome = model.push(&record);
        assert!(outcome == NOTHING || (kind == DECIDE && outcome == EMITTED));
        let after = model.slots();
        let domain = u32::from_le_bytes([record[16], record[17], record[18], record[19]]);
        for (id, byte) in differences(&before, &after) {
            let allowed = match kind {
                OPEN => matches!(byte, 0 | 1 | 8..=15 | 24..=27),
                DECIDE => matches!(byte, 4..=5 | 16..=23 | 28..=31),
                RECORD => matches!(byte, 0 | 2..=15),
                CLEARING => matches!(byte, 0 | 16..=23),
                _ => matches!(byte, 32..=39),
            };
            assert!(
                id == domain && allowed,
                "kind {kind} to slot {domain} changed byte {byte} of slot {id}"
            );
            changed_by_kind[usize::from(kind)] += 1;
        }
        for (id, (window, next)) in (4..=6).zip(ledgers) {
            assert_eq!(slot(&after, id), taken(window, next), "slot {id}");
        }
        before = after;
    }
    assert!(changed_by_kind[1..].iter().all(|&count| count > 0));
}

// @spec NC-GYM-CARD-PROOF-212, NC-GYM-CARD-PROOF-467, NC-GYM-CARD-PROOF-215
#[test]
fn a_payment_after_the_end_does_nothing_and_a_run_tag_changes_nothing_about_payments() {
    let mut one = model(&SMALL, 2);
    let mut other = Model::new(&Params {
        run_tag: 1,
        ..params(&SMALL, 2)
    })
    .expect("accepted parameters");
    let stream = [
        (payment(&SMALL, 0, 0, 5), NOTHING),
        (payment(&SMALL, 0, 1, 0), application()),
        (control(END, 0, 0), NOTHING),
        (payment(&SMALL, 0, 1, 5), NOTHING),
        (payment(&SMALL, 0, 1, 0), NOTHING),
    ];
    for (record, expected) in stream {
        assert_eq!(one.push(&record), expected);
        assert_eq!(other.push(&record), expected);
    }
    assert_table(&one, &[(4, taken(5, 1))], "only the first was taken");
    assert_eq!(differences(&one.slots(), &other.slots()), []);
}
