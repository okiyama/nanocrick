// lane: oracle-intake
//! What accepted legs do to their slot, through the public interface and from an empty table
//! (`rules-design.md` §5). Slot states that only settlement can produce are in `src/state_tests.rs`.

mod support;

use nc_gym_card_oracle::{Model, Outcome, Params};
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

fn tagged(world: &World, run_tag: u64) -> Model {
    let params = Params {
        accounts: world.accounts,
        start_day: world.start_day,
        days: world.days,
        approvals: world.approvals,
        issuers: world.issuers,
        rules_version: 1,
        run_tag,
        late_fee_first: 3_000,
        late_fee_repeat: 4_100,
        hold_days: 7,
    };
    Model::new(&params).expect("accepted parameters")
}
fn model(world: &World) -> Model {
    tagged(world, 0xFEED_0000_0000_0001)
}

/// Routes `record` to `issuer`.
fn routed(record: &Record, issuer: u16) -> Record {
    with(record, 78, &issuer.to_le_bytes())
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

// @spec NC-GYM-CARD-RULES-AUTH-001, NC-GYM-CARD-RULES-AUTH-002, NC-GYM-CARD-RULES-AUTH-003
// @spec NC-GYM-CARD-RULES-AUTH-004, NC-GYM-CARD-RULES-AUTH-006, NC-GYM-CARD-RULES-AUTH-007
// @spec NC-GYM-CARD-RULES-WIRE-020, NC-GYM-CARD-RULES-WIRE-026, NC-GYM-CARD-RULES-WIRE-035
// @spec NC-GYM-CARD-RULES-WIRE-039, NC-GYM-CARD-RULES-WIRE-103, NC-GYM-CARD-RULES-WIRE-112
#[test]
fn the_first_opening_writes_status_cycle_day_limit_and_open_to_buy_and_a_second_writes_nothing() {
    let mut model = model(&SMALL);
    let opened = |cycle_day, limit: u32| {
        AuthSlot {
            status: 1,
            cycle_day,
            open_to_buy: i64::from(limit),
            credit_limit: limit,
            ..AuthSlot::default()
        }
        .bytes()
    };
    assert_eq!(model.push(&open(&SMALL, 0, 1, 1)), DROPPED);
    assert_eq!(model.push(&open(&SMALL, 2, MAX_AMOUNT, 28)), DROPPED);
    let expected = [(1, opened(1, 1)), (3, opened(28, 99_999_999))];
    assert_table(&model, &expected, "two openings");

    for (limit, cycle_day) in [(1, 1), (50_000, 1), (1, 9), (MAX_AMOUNT, 28)] {
        assert_eq!(model.push(&open(&SMALL, 0, limit, cycle_day)), DROPPED);
        assert_table(&model, &expected, "a repeated opening, whatever its values");
    }
}

// @spec NC-GYM-CARD-RULES-AUTH-013, NC-GYM-CARD-RULES-AUTH-014, NC-GYM-CARD-RULES-AUTH-015
// @spec NC-GYM-CARD-RULES-AUTH-017, NC-GYM-CARD-RULES-AUTH-018, NC-GYM-CARD-RULES-AUTH-019
// @spec NC-GYM-CARD-RULES-AUTH-020, NC-GYM-CARD-RULES-AUTH-021, NC-GYM-CARD-RULES-AUTH-027
// @spec NC-GYM-CARD-RULES-AUTH-028, NC-GYM-CARD-RULES-AUTH-030, NC-GYM-CARD-RULES-WIRE-103
// @spec NC-GYM-CARD-RULES-WIRE-106, NC-GYM-CARD-RULES-WIRE-107, NC-GYM-CARD-RULES-WIRE-109
#[test]
fn the_requests_of_the_worked_example_leave_its_log_and_holds_before_the_first_settlement_step() {
    // The legs of `rules-design.md` §10 up to 09:40, without the TICKs between them.
    let mut model = model(&EXAMPLE);
    let at_0930 = EXAMPLE.at(34_200);
    let at_0940 = EXAMPLE.at(34_800);
    let steps = [
        (open(&EXAMPLE, 0, 50_000, 1), DROPPED),
        (leg_at(&EXAMPLE, DECIDE, 0, 0, 30_000, at_0930), EMITTED),
        (leg_at(&EXAMPLE, RECORD, 0, 0, 30_000, at_0930), DROPPED),
        (leg_at(&EXAMPLE, DECIDE, 0, 1, 25_000, at_0940), DROPPED),
        (leg_at(&EXAMPLE, RECORD, 0, 1, 25_000, at_0940), DROPPED),
    ];
    for (record, expected) in steps {
        assert_eq!(model.push(&record), expected);
    }
    let auth = AuthSlot {
        status: 1,
        cycle_day: 1,
        window_next: 2,
        open_to_buy: 50_000,
        decision_log: 0x21,
        credit_limit: 50_000,
        holds_window: 30_000,
        ..AuthSlot::default()
    };
    let request = |request_amount, request_s| {
        ApprovalSlot {
            legs: 1,
            mcc: MCC,
            request_amount,
            request_s,
            merchant: MERCHANT,
            ..ApprovalSlot::default()
        }
        .bytes()
    };
    // 09:30 on the first day is 86,400 + 34,200 seconds after OPEN_NS.
    let expected = [
        (1, auth.bytes()),
        (7, request(30_000, 120_600)),
        (8, request(25_000, 121_200)),
    ];
    assert_table(&model, &expected, "before the TICK at 10:00");

    for (n, amount) in [(0, 30_000), (0, 1), (1, 25_000), (1, 1)] {
        for issuer in [1, 2] {
            let again = routed(&leg(&EXAMPLE, DECIDE, 0, n, amount), issuer);
            assert_eq!(
                model.push(&again),
                DROPPED,
                "request {n} was answered already"
            );
        }
    }
    assert_table(&model, &expected, "after repeated requests");
    assert_eq!(
        model.push(&leg(&EXAMPLE, DECIDE, 0, 2, 20_000)),
        EMITTED,
        "exactly what is left"
    );
    assert_eq!(
        model.push(&leg(&EXAMPLE, DECIDE, 0, 3, 1)),
        DROPPED,
        "nothing is left"
    );
    let full = AuthSlot {
        window_next: 4,
        decision_log: 0x2121,
        holds_window: 50_000,
        ..auth
    };
    assert_eq!(slot(&model.slots(), 1), full.bytes());
}

// @spec NC-GYM-CARD-RULES-AUTH-010, NC-GYM-CARD-RULES-AUTH-011, NC-GYM-CARD-RULES-AUTH-012
// @spec NC-GYM-CARD-RULES-AUTH-015, NC-GYM-CARD-RULES-AUTH-016, NC-GYM-CARD-RULES-AUTH-017
// @spec NC-GYM-CARD-RULES-WIRE-024, NC-GYM-CARD-RULES-WIRE-107
#[test]
fn requests_out_of_order_take_their_own_log_entry_and_those_past_the_sixteenth_none() {
    let mut model = model(&SMALL);
    let mut expected = AuthSlot {
        status: 1,
        cycle_day: 2,
        open_to_buy: 1_000,
        credit_limit: 1_000,
        ..AuthSlot::default()
    };
    assert_eq!(model.push(&open(&SMALL, 1, 1_000, 2)), DROPPED);
    // (request number, outcome, log, window_next)
    let steps = [
        (15, EMITTED, 0x1000_0000_0000_0000, 16),
        (3, EMITTED, 0x1000_0000_0000_1000, 16),
        (16, DROPPED, 0x1000_0000_0000_1000, 17),
        (39, DROPPED, 0x1000_0000_0000_1000, 40),
        (17, DROPPED, 0x1000_0000_0000_1000, 40),
        (0, EMITTED, 0x1000_0000_0000_1001, 40),
        (3, DROPPED, 0x1000_0000_0000_1001, 40),
        (16, DROPPED, 0x1000_0000_0000_1001, 40),
        (14, EMITTED, 0x1100_0000_0000_1001, 40),
    ];
    for (n, outcome, decision_log, window_next) in steps {
        assert_eq!(
            model.push(&leg(&SMALL, DECIDE, 1, n, 10)),
            outcome,
            "request {n}"
        );
        expected.decision_log = decision_log;
        expected.window_next = window_next;
        expected.holds_window += if outcome.egress { 10 } else { 0 };
        assert_table(&model, &[(2, expected.bytes())], &format!("request {n}"));
    }
}

// @spec NC-GYM-CARD-RULES-WIRE-032, NC-GYM-CARD-RULES-WIRE-109, NC-GYM-CARD-RULES-AUTH-021
// @spec NC-GYM-CARD-RULES-AUTH-023, NC-GYM-CARD-RULES-AUTH-025, NC-GYM-CARD-RULES-AUTH-026
#[test]
fn an_account_answers_only_to_the_issuer_one_plus_a_mod_i_and_only_when_it_is_open() {
    let world = World {
        accounts: 9,
        issuers: 4,
        ..SMALL
    };
    let owners: [u16; 9] = [1, 2, 3, 4, 1, 2, 3, 4, 1];
    for (a, &owner) in owners.iter().enumerate() {
        let a = a as u32;
        for (n, issuer) in [0, 1, 2, 3, 4, 5, 257, u16::MAX].into_iter().enumerate() {
            for (is_open, right_code) in [(true, 1), (false, 3)] {
                let mut model = model(&world);
                if is_open {
                    assert_eq!(model.push(&open(&world, a, 50_000, 9)), DROPPED);
                }
                let code = if issuer == owner { right_code } else { 4 };
                let record = routed(&leg(&world, DECIDE, a, n as u32, 10), issuer);
                let outcome = model.push(&record);
                assert_eq!(outcome, if code == 1 { EMITTED } else { DROPPED });
                let auth = slot(&model.slots(), world.auth(a));
                assert_eq!(
                    u64_at(&auth, 16),
                    code << (4 * n),
                    "account {a}, issuer {issuer}, open {is_open}"
                );
                assert_eq!(u16_at(&auth, 4), n as u16 + 1);
            }
        }
    }

    // The largest number of issuers: the last one, and the first again.
    let world = World {
        accounts: 65_536,
        days: 31,
        statements: 1,
        approvals: 1,
        issuers: 65_535,
        ..SMALL
    };
    let mut model = model(&world);
    for (a, issuer) in [(65_534, 65_535), (65_535, 1)] {
        assert_eq!(model.push(&open(&world, a, 10, 1)), DROPPED);
        assert_eq!(
            model.push(&routed(&leg(&world, DECIDE, a, 0, 10), issuer)),
            EMITTED,
            "account {a}"
        );
    }
}

// @spec NC-GYM-CARD-RULES-AUTH-025, NC-GYM-CARD-RULES-AUTH-026, NC-GYM-CARD-RULES-AUTH-027
#[test]
fn a_request_that_fails_several_tests_gets_the_code_of_the_first() {
    // (account open, right issuer, amount, code); an open account has 100 left.
    let rows = [
        (false, false, 101, 4),
        (false, true, 101, 3),
        (true, false, 101, 4),
        (true, false, 100, 4),
        (true, true, 101, 2),
        (true, true, 100, 1),
    ];
    for (is_open, right_issuer, amount, code) in rows {
        let mut model = model(&SMALL);
        if is_open {
            assert_eq!(model.push(&open(&SMALL, 1, 100, 9)), DROPPED);
        }
        let record = routed(
            &leg(&SMALL, DECIDE, 1, 0, amount),
            if right_issuer { 2 } else { 1 },
        );
        assert_eq!(
            model.push(&record),
            if code == 1 { EMITTED } else { DROPPED }
        );
        assert_eq!(
            u64_at(&slot(&model.slots(), 2), 16),
            code,
            "{is_open} {right_issuer} {amount}"
        );
    }
}

// @spec NC-GYM-CARD-RULES-AUTH-023, NC-GYM-CARD-RULES-AUTH-013, NC-GYM-CARD-RULES-AUTH-005
#[test]
fn an_account_that_opens_after_its_first_requests_keeps_their_declines_in_the_log() {
    let mut model = model(&SMALL);
    for n in [0, 2, 16] {
        assert_eq!(model.push(&leg(&SMALL, DECIDE, 0, n, 10)), DROPPED);
    }
    let mut expected = AuthSlot {
        window_next: 17,
        decision_log: 0x303,
        ..AuthSlot::default()
    };
    assert_table(&model, &[(1, expected.bytes())], "before the opening");

    assert_eq!(model.push(&open(&SMALL, 0, 25, 9)), DROPPED);
    (expected.status, expected.cycle_day) = (1, 9);
    (expected.open_to_buy, expected.credit_limit) = (25, 25);
    assert_table(
        &model,
        &[(1, expected.bytes())],
        "the opening changes neither log nor window",
    );

    assert_eq!(
        model.push(&leg(&SMALL, DECIDE, 0, 0, 10)),
        DROPPED,
        "declined for good"
    );
    assert_eq!(model.push(&leg(&SMALL, DECIDE, 0, 1, 10)), EMITTED);
    (expected.decision_log, expected.holds_window) = (0x313, 10);
    assert_table(
        &model,
        &[(1, expected.bytes())],
        "a request after the opening",
    );
}

/// The slot of account 2's request 5 after an `AUTH_RECORD` of 700 and a `CLEARING` of 900.
const BOTH: ApprovalSlot = ApprovalSlot {
    legs: 3,
    mcc: MCC,
    request_amount: 700,
    request_s: 120_600,
    merchant: MERCHANT,
    clearing_amount: 900,
    clearing_s: 120_600,
    state: 0,
    response: 0,
    flags: 0,
    hold: 0,
    posted: 0,
    settled_s: 0,
};

// @spec NC-GYM-CARD-RULES-AUTH-033, NC-GYM-CARD-RULES-AUTH-034, NC-GYM-CARD-RULES-AUTH-035
// @spec NC-GYM-CARD-RULES-AUTH-036, NC-GYM-CARD-RULES-AUTH-037, NC-GYM-CARD-RULES-AUTH-038
// @spec NC-GYM-CARD-RULES-AUTH-039, NC-GYM-CARD-RULES-AUTH-040, NC-GYM-CARD-RULES-AUTH-041
// @spec NC-GYM-CARD-RULES-AUTH-042, NC-GYM-CARD-RULES-AUTH-043, NC-GYM-CARD-RULES-AUTH-044
// @spec NC-GYM-CARD-RULES-AUTH-045, NC-GYM-CARD-RULES-AUTH-046, NC-GYM-CARD-RULES-AUTH-047
// @spec NC-GYM-CARD-RULES-WIRE-020, NC-GYM-CARD-RULES-WIRE-029, NC-GYM-CARD-RULES-WIRE-037
// @spec NC-GYM-CARD-RULES-WIRE-038, NC-GYM-CARD-RULES-WIRE-106, NC-GYM-CARD-RULES-WIRE-110
#[test]
fn record_and_clearing_legs_in_either_order_repeated_or_orphaned_each_count_once() {
    let record = leg(&SMALL, RECORD, 2, 5, 700);
    let clearing = leg(&SMALL, CLEARING, 2, 5, 900);
    // A repeat with every value different, and an issuer that is not the account's.
    let differs = |leg: &Record, amount: i64| {
        let mut other = with(leg, 24, &amount.to_le_bytes());
        put(&mut other, 8, &SMALL.at(50_000).to_le_bytes());
        put(&mut other, 72, &[9; 8]);
        sealed(other)
    };
    let only_record = ApprovalSlot {
        legs: 1,
        clearing_amount: 0,
        clearing_s: 0,
        ..BOTH
    };
    let only_clearing = ApprovalSlot {
        legs: 2,
        mcc: 0,
        request_amount: 0,
        request_s: 0,
        merchant: 0,
        ..BOTH
    };
    let orders = [
        [(record, only_record), (clearing, BOTH)],
        [(clearing, only_clearing), (record, BOTH)],
    ];
    for order in orders {
        let mut model = model(&SMALL);
        for (leg, expected) in order {
            assert_eq!(model.push(&leg), DROPPED);
            assert_table(
                &model,
                &[(98, expected.bytes())],
                "slot 98 is request 5 of account 2",
            );
            for repeat in [leg, differs(&leg, 1), differs(&leg, MAX_AMOUNT)] {
                assert_eq!(model.push(&repeat), DROPPED);
                assert_table(&model, &[(98, expected.bytes())], "after a repeat");
            }
        }
        for repeat in [differs(&record, 1), differs(&clearing, 1)] {
            assert_eq!(model.push(&repeat), DROPPED);
        }
        assert_table(&model, &[(98, BOTH.bytes())], "after repeats of both");
    }
}

// @spec NC-GYM-CARD-RULES-AUTH-034, NC-GYM-CARD-RULES-AUTH-037, NC-GYM-CARD-RULES-AUTH-041
// @spec NC-GYM-CARD-RULES-AUTH-045, NC-GYM-CARD-RULES-WIRE-084, NC-GYM-CARD-RULES-WIRE-085
#[test]
fn merchant_and_category_are_stored_as_carried_by_the_record_leg_and_its_issuer_is_ignored() {
    for (merchant, mcc) in [(0, 0), (u32::MAX, u16::MAX), (0x8000_0001, 0x8001)] {
        for issuer in [0, 1, 2, u16::MAX] {
            let carried = |kind| {
                let mut record = leg(&SMALL, kind, 1, 0, 5);
                put(&mut record, 72, &merchant.to_le_bytes());
                put(&mut record, 76, &mcc.to_le_bytes());
                put(&mut record, 78, &issuer.to_le_bytes());
                sealed(record)
            };
            let mut model = model(&SMALL);
            assert_eq!(model.push(&carried(CLEARING)), DROPPED);
            let mut expected = ApprovalSlot {
                legs: 2,
                clearing_amount: 5,
                clearing_s: 120_600,
                ..ApprovalSlot::default()
            };
            assert_table(
                &model,
                &[(53, expected.bytes())],
                "a clearing stores neither",
            );
            assert_eq!(model.push(&carried(RECORD)), DROPPED);
            expected = ApprovalSlot {
                legs: 3,
                mcc,
                merchant,
                request_amount: 5,
                request_s: 120_600,
                ..expected
            };
            assert_table(
                &model,
                &[(53, expected.bytes())],
                "a record leg stores both",
            );
        }
    }
}

// @spec NC-GYM-CARD-RULES-WIRE-014, NC-GYM-CARD-RULES-WIRE-016, NC-GYM-CARD-RULES-WIRE-022
// @spec NC-GYM-CARD-RULES-AUTH-036, NC-GYM-CARD-RULES-AUTH-044
#[test]
fn a_stored_second_counts_whole_seconds_from_the_day_before_the_range() {
    let longest = World {
        days: 3_660,
        statements: 121,
        ..SMALL
    };
    for (nanoseconds, second) in [
        (0, 0),
        (999_999_999, 0),
        (1_000_000_000, 1),
        (1_999_999_999, 1),
        (DAY_NS - 1, 86_399),
        (DAY_NS, 86_400),
        (3_661 * DAY_NS - 1, 316_310_399),
    ] {
        let now = longest.open_ns() + nanoseconds;
        let mut model = model(&longest);
        assert_eq!(model.push(&leg_at(&longest, RECORD, 0, 0, 1, now)), DROPPED);
        assert_eq!(
            model.push(&leg_at(&longest, CLEARING, 0, 1, 1, now)),
            DROPPED
        );
        let table = model.slots();
        assert_eq!(u32_at(&slot(&table, longest.approval(0, 0)), 8), second);
        assert_eq!(u32_at(&slot(&table, longest.approval(0, 1)), 20), second);
    }
}

// @spec NC-GYM-CARD-RULES-AUTH-032
#[test]
fn a_decision_is_the_same_whether_its_record_leg_came_before_or_after_or_never() {
    // Amounts that are approved, declined for funds, and approved again.
    let amounts = [60, 50, 40];
    let decide =
        |model: &mut Model, n: usize| model.push(&leg(&SMALL, DECIDE, 0, n as u32, amounts[n]));
    let mut alone = model(&SMALL);
    let mut record_first = model(&SMALL);
    let mut disagreeing = model(&SMALL);
    for model in [&mut alone, &mut record_first, &mut disagreeing] {
        assert_eq!(model.push(&open(&SMALL, 0, 100, 9)), DROPPED);
    }
    for (n, expected) in [EMITTED, DROPPED, EMITTED].into_iter().enumerate() {
        assert_eq!(
            record_first.push(&leg(&SMALL, RECORD, 0, n as u32, amounts[n])),
            DROPPED
        );
        assert_eq!(
            disagreeing.push(&leg(&SMALL, RECORD, 0, n as u32, MAX_AMOUNT)),
            DROPPED
        );
        for model in [&mut alone, &mut record_first, &mut disagreeing] {
            assert_eq!(decide(model, n), expected, "request {n}");
        }
    }
    let auth = slot(&alone.slots(), 1);
    assert_eq!(u64_at(&auth, 16), 0x121);
    assert_eq!(slot(&record_first.slots(), 1), auth);
    assert_eq!(slot(&disagreeing.slots(), 1), auth);
}

// @spec NC-GYM-CARD-RULES-WIRE-031, NC-GYM-CARD-RULES-WIRE-115, NC-GYM-CARD-RULES-WIRE-029
#[test]
fn every_approval_slot_id_names_its_account_and_request_number() {
    // Slots 13 to 132 in order: 40 requests for each of three accounts.
    let mut a_and_n = (0..3).flat_map(|a| (0..40).map(move |n| (a, n)));
    for id in 13..=132_u32 {
        let (a, n) = a_and_n.next().expect("120 approvals");
        let mut model = model(&SMALL);
        let mut decide = leg(&SMALL, DECIDE, a, 0, 10);
        put(&mut decide, 68, &id.to_le_bytes());
        assert_eq!(
            model.push(&sealed(decide)),
            DROPPED,
            "slot {id}: the account is not open"
        );
        let log = if n < 16 { 3 << (4 * n) } else { 0 };
        let expected = AuthSlot {
            window_next: n as u16 + 1,
            decision_log: log,
            ..AuthSlot::default()
        };
        assert_table(&model, &[(1 + a, expected.bytes())], &format!("slot {id}"));
    }
}

/// Every combination of four kinds, three accounts, eight request numbers, five amounts and three
/// routings, in an order that mixes them: well addressed, but in no way well formed. The accounts open
/// after 0, 60 and 200 records, so that some requests find them closed.
fn hostile_legs() -> Vec<Record> {
    let requests = [0, 1, 2, 9, 14, 15, 16, 39];
    let amounts = [1, 400, 1_000, 3_000, MAX_AMOUNT];
    let opens_at = [0, 60, 200];
    let total = 4 * 3 * 8 * 5 * 3;
    (0..total)
        .map(|step| {
            let pick = (step * 1_009 + 77) % total; // 1,009 is prime and divides no factor of `total`
            let a = (pick / 4 % 3) as u32;
            let n = requests[pick / 12 % 8];
            let amount = amounts[pick / 96 % 5];
            // Two of three requests go to the right issuer.
            let issuer = if pick / 480 % 3 == 0 {
                3 - SMALL.issuer(a)
            } else {
                SMALL.issuer(a)
            };
            match pick % 4 {
                0 if step >= opens_at[a as usize] => open(&SMALL, a, 1_200, 1 + (pick % 28) as u8),
                0 => leg(&SMALL, CLEARING, a, n, amount),
                1 => routed(&leg(&SMALL, DECIDE, a, n, amount), issuer),
                2 => leg(&SMALL, RECORD, a, n, amount),
                _ => leg(&SMALL, CLEARING, a, n, amount),
            }
        })
        .collect()
}

// @spec NC-GYM-CARD-RULES-AUTH-022, NC-GYM-CARD-RULES-AUTH-024, NC-GYM-CARD-RULES-AUTH-031
// @spec NC-GYM-CARD-RULES-AUTH-048, NC-GYM-CARD-RULES-WIRE-024, NC-GYM-CARD-RULES-WIRE-096
// @spec NC-GYM-CARD-RULES-WIRE-097, NC-GYM-CARD-RULES-WIRE-109, NC-GYM-CARD-RULES-WIRE-110
// @spec NC-GYM-CARD-RULES-WIRE-112, NC-GYM-CARD-RULES-WIRE-113, NC-GYM-CARD-RULES-WIRE-114
#[test]
fn in_a_hostile_stream_a_leg_changes_only_the_bytes_of_its_kind_in_the_slot_it_addresses() {
    let mut model = model(&SMALL);
    let mut before = model.slots();
    let mut emitted = Vec::new();
    let mut changed_by_kind = [0; 5];
    for record in hostile_legs() {
        let kind = record[20];
        let domain = u32::from_le_bytes([record[16], record[17], record[18], record[19]]);
        let outcome = model.push(&record);
        assert_eq!(outcome.dead_letter, None);
        assert!(!outcome.checkpoint);
        assert!(
            !outcome.egress || kind == 2,
            "only a decision leg is ever emitted"
        );
        if outcome.egress {
            emitted.push(u32::from_le_bytes([
                record[68], record[69], record[70], record[71],
            ]));
        }
        let after = model.slots();
        for (id, byte) in differences(&before, &after) {
            let allowed = match kind {
                1 => matches!(byte, 0 | 1 | 8..=15 | 24..=27),
                2 => matches!(byte, 4..=5 | 16..=23 | 28..=31),
                3 => matches!(byte, 0 | 2..=15),
                _ => matches!(byte, 0 | 16..=23),
            };
            assert!(
                id == domain && allowed,
                "kind {kind} to slot {domain} changed byte {byte} of {id}"
            );
            changed_by_kind[usize::from(kind)] += 1;
        }
        for a in 0..3 {
            let auth = slot(&after, 1 + a);
            assert!(u32_at(&auth, 28) <= 16 * 99_999_999, "holds_window");
            assert!(
                (0..16).all(|i| u64_at(&auth, 16) >> (4 * i) & 0xF <= 4),
                "log codes"
            );
        }
        assert!(
            (13..=132).all(|id| slot(&after, id)[0] <= 3),
            "legs bits 2 to 7"
        );
        before = after;
    }
    assert!(
        changed_by_kind[1..].iter().all(|&count| count > 0),
        "every kind changed something"
    );

    // No window closed, so the logs hold every decision: exactly the approved requests were emitted,
    // each once, and every code was given.
    let mut approved = Vec::new();
    let mut codes = [0; 5];
    for a in 0..3 {
        let log = u64_at(&slot(&before, 1 + a), 16);
        for n in 0..16 {
            let code = (log >> (4 * n) & 0xF) as usize;
            codes[code] += 1;
            if code == 1 {
                approved.push(SMALL.approval(a, n));
            }
        }
    }
    emitted.sort_unstable();
    assert_eq!(emitted, approved);
    assert!(
        codes[1..].iter().all(|&count| count > 0),
        "codes 1 to 4 were given {:?} times",
        &codes[1..]
    );
}

// @spec NC-GYM-CARD-RULES-WIRE-012, NC-GYM-CARD-PROOF-215
#[test]
fn two_models_that_differ_only_in_run_tag_give_the_same_outcomes_and_slots() {
    // Before a TICK the WORLD slot is zero in both; with TICKs, see the settlement tests.
    let mut one = tagged(&SMALL, 1);
    let mut other = tagged(&SMALL, u64::MAX);
    let mut stream = hostile_legs();
    stream.push(control(CHECKPOINT, 1, 0));
    stream.push(control(CHECKPOINT, 1, 0));
    stream.push([0; 128]);
    stream.push(leg(&SMALL, DECIDE, 0, 5, 0));
    for record in stream {
        assert_eq!(one.push(&record), other.push(&record));
    }
    assert_eq!(differences(&one.slots(), &other.slots()), []);
}

// @spec NC-GYM-CARD-RULES-WIRE-017, NC-GYM-CARD-RULES-WIRE-018
#[test]
fn another_timestamp_or_message_number_on_one_leg_changes_only_its_own_stored_second() {
    let stream = [
        open(&SMALL, 0, 1_000, 9),
        leg(&SMALL, DECIDE, 0, 0, 400),
        leg(&SMALL, RECORD, 0, 0, 400),
        leg(&SMALL, CLEARING, 0, 0, 400),
        leg(&SMALL, DECIDE, 0, 1, 600),
        leg(&SMALL, RECORD, 0, 1, 600),
        leg(&SMALL, DECIDE, 0, 2, 1),
    ];
    let run = |stream: &[Record]| {
        let mut model = model(&SMALL);
        let outcomes: Vec<Outcome> = stream.iter().map(|record| model.push(record)).collect();
        (outcomes, model.slots())
    };
    let (outcomes, table) = run(&stream);
    assert_eq!(outcomes.iter().filter(|outcome| outcome.egress).count(), 2);
    for at in 0..stream.len() {
        for (offset, value) in [
            (8, SMALL.open_ns()),
            (8, SMALL.end_ns() - 1),
            (0, 0),
            (0, u64::MAX),
        ] {
            let mut changed = stream;
            changed[at] = with(&stream[at], offset, &value.to_le_bytes());
            let (other_outcomes, other_table) = run(&changed);
            assert_eq!(other_outcomes, outcomes, "record {at}, byte {offset}");
            let domain = stream[at][16];
            let stored = match (offset, stream[at][20]) {
                (8, 3) => 8..12,
                (8, 4) => 20..24,
                _ => 0..0,
            };
            let differ = differences(&table, &other_table);
            assert!(
                differ
                    .iter()
                    .all(|(id, byte)| *id == u32::from(domain) && stored.contains(byte)),
                "record {at}, byte {offset}: {differ:?}"
            );
            assert_eq!(
                differ.is_empty(),
                stored.is_empty(),
                "record {at}, byte {offset}"
            );
        }
    }
}
