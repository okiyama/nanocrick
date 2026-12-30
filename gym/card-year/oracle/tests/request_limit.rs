// lane: v5-oracle
//! Rules version 5 seen through the oracle's public interface: the worked examples of
//! `mid-year-rule-examples.md` that have records of their own, with every value they state, the run
//! parameter, and the record `LIMIT_SET` (`mid-year-rule-design.md` §3). Hand-built slots and runs that
//! begin with a table are in `src/state_tests/limit.rs`, the cycle close in
//! `src/settle/tests/request_limit.rs`, pseudo-random streams in `tests/request_limit_streams.rs`.

mod limit_cases;
mod support;

use limit_cases::{example, run, Said, Subject, EXAMPLES};
use nc_gym_card_oracle::{record_crc, DeadLetter, Model, Outcome, Params};
use support::*;

impl Subject for Model {
    fn take(&mut self, record: &Record) -> Said {
        let outcome = self.push(record);
        Said {
            egress: outcome.egress,
            dead_letter: outcome.dead_letter.map(|d| (d.reason, d.op_index)),
            checkpoint: outcome.checkpoint,
        }
    }
    fn table(&self) -> Vec<u8> {
        self.slots()
    }
}

const DROPPED: Outcome = Outcome {
    egress: false,
    dead_letter: None,
    checkpoint: false,
};

fn rejected(reason: u16, op_index: u8) -> Outcome {
    Outcome {
        dead_letter: Some(DeadLetter { reason, op_index }),
        ..DROPPED
    }
}

/// Dead-lettered by an application check.
fn unknown() -> Outcome {
    rejected(11, 0)
}

fn params(world: &World, rules_version: u32) -> Params {
    Params {
        accounts: world.accounts,
        start_day: world.start_day,
        days: world.days,
        approvals: world.approvals,
        issuers: world.issuers,
        rules_version,
        run_tag: 77,
        late_fee_first: 3_000,
        late_fee_repeat: 4_100,
        hold_days: 7,
    }
}

fn model(world: &World, rules_version: u32) -> Model {
    Model::new(&params(world, rules_version)).expect("accepted parameters")
}

// ---- the worked examples --------------------------------------------------------------------------

/// A model with the run parameters of an example.
fn model_of(name: &str) -> Model {
    let example = example(name);
    Model::new(&Params {
        hold_days: example.hold_days,
        ..params(&example.world(), example.rules_version)
    })
    .expect("accepted parameters")
}

/// Runs an example and compares every value it states.
fn check(name: &str) {
    let ran = run(example(name), &mut model_of(name));
    let faults = ran.faults();
    assert!(faults.is_empty(), "{name}:\n{}", faults.join("\n"));
}

macro_rules! worked_examples {
    ($($(#[$note:meta])* $test:ident: $name:literal),* $(,)?) => {$(
        $(#[$note])*
        #[test]
        fn $test() {
            check($name);
        }
    )*};
}
worked_examples! {
    // @spec NC-GYM-CARD-RULES-LIMIT-016, NC-GYM-CARD-RULES-LIMIT-023, NC-GYM-CARD-RULES-LIMIT-024
    // @spec NC-GYM-CARD-RULES-LIMIT-028, NC-GYM-CARD-RULES-LIMIT-032, NC-GYM-CARD-RULES-LIMIT-033
    // @spec NC-GYM-CARD-RULES-LIMIT-034, NC-GYM-CARD-RULES-LIMIT-038, NC-GYM-CARD-PROOF-1280
    k1_the_request_after_the_last_within_the_limit_gets_code_5: "K1",
    // @spec NC-GYM-CARD-RULES-LIMIT-021
    k2_an_account_without_a_limit_is_not_counted: "K2",
    // @spec NC-GYM-CARD-RULES-LIMIT-025, NC-GYM-CARD-RULES-LIMIT-026, NC-GYM-CARD-RULES-LIMIT-030
    k3_a_request_declined_for_another_reason_uses_one_up: "K3",
    // @spec NC-GYM-CARD-RULES-LIMIT-028, NC-GYM-CARD-RULES-LIMIT-029
    k4_the_limit_is_tested_after_the_route_and_before_the_amount: "K4",
    // @spec NC-GYM-CARD-RULES-LIMIT-016, NC-GYM-CARD-RULES-LIMIT-017
    k5_requests_of_the_same_window_before_the_limit_do_not_count: "K5",
    // @spec NC-GYM-CARD-RULES-LIMIT-010, NC-GYM-CARD-RULES-LIMIT-026, NC-GYM-CARD-RULES-LIMIT-029
    // @spec NC-GYM-CARD-RULES-LIMIT-037
    k6_an_account_that_is_not_open_has_a_limit_and_a_count: "K6",
    // @spec NC-GYM-CARD-RULES-LIMIT-022, NC-GYM-CARD-RULES-LIMIT-035
    k7_a_leg_repeated_in_its_window_changes_nothing: "K7",
    // @spec NC-GYM-CARD-RULES-LIMIT-022, NC-GYM-CARD-RULES-LIMIT-028
    k8_an_overtaken_request_is_refused_whatever_is_left: "K8",
    // @spec NC-GYM-CARD-RULES-LIMIT-023
    k9_numbers_left_out_are_not_counted: "K9",
    // @spec NC-GYM-CARD-RULES-LIMIT-020, NC-GYM-CARD-RULES-LIMIT-027, NC-GYM-CARD-RULES-LIMIT-035
    k10_a_leg_from_before_the_limit_counts_when_it_is_repeated: "K10",
    // @spec NC-GYM-CARD-RULES-LIMIT-020, NC-GYM-CARD-RULES-LIMIT-026, NC-GYM-CARD-RULES-LIMIT-036
    k11_a_request_beyond_the_log_counts: "K11",
    // @spec NC-GYM-CARD-RULES-LIMIT-020, NC-GYM-CARD-RULES-LIMIT-036
    k12_a_refused_request_beyond_the_log_gets_no_code: "K12",
    // @spec NC-GYM-CARD-RULES-LIMIT-010, NC-GYM-CARD-RULES-LIMIT-016
    k13_the_greatest_limit: "K13",
    // @spec NC-GYM-CARD-RULES-LIMIT-020, NC-GYM-CARD-RULES-LIMIT-027, NC-GYM-CARD-RULES-LIMIT-035
    k14_a_leg_below_the_window_counts_when_the_limit_has_not_seen_it: "K14",
    // @spec NC-GYM-CARD-RULES-LIMIT-027
    k15_three_repeated_legs_use_up_a_limit_of_three: "K15",
    // @spec NC-GYM-CARD-RULES-LIMIT-022, NC-GYM-CARD-RULES-LIMIT-035
    k16_an_overtaken_request_below_the_window_gets_no_code: "K16",
    // @spec NC-GYM-CARD-RULES-LIMIT-020, NC-GYM-CARD-RULES-LIMIT-024, NC-GYM-CARD-RULES-LIMIT-036
    k17_the_count_made_beyond_the_log_holds_in_the_next_window: "K17",
    // @spec NC-GYM-CARD-RULES-LIMIT-022
    k18_a_leg_repeated_in_later_windows_changes_nothing: "K18",
    // @spec NC-GYM-CARD-RULES-LIMIT-018
    k19_a_limit_is_set_once: "K19",
    // @spec NC-GYM-CARD-RULES-LIMIT-038
    k20_a_clearing_for_a_refused_request_is_posted_in_full: "K20",
    // @spec NC-GYM-CARD-RULES-LIMIT-039, NC-GYM-CARD-RULES-LIMIT-040
    k21_the_count_starts_again_at_the_cycle_close: "K21",
    // @spec NC-GYM-CARD-RULES-LIMIT-039, NC-GYM-CARD-RULES-LIMIT-041
    k22_a_second_before_and_a_second_after_the_close: "K22",
    // @spec NC-GYM-CARD-RULES-LIMIT-041
    k23_the_position_and_not_the_timestamp_decides_the_cycle: "K23",
    // @spec NC-GYM-CARD-RULES-LIMIT-039, NC-GYM-CARD-RULES-LIMIT-041
    k24_a_step_that_closes_two_cycles_starts_the_count_again: "K24",
    // @spec NC-GYM-CARD-RULES-LIMIT-039, NC-GYM-CARD-RULES-LIMIT-042
    k25_each_account_has_its_own_cycle: "K25",
    // @spec NC-GYM-CARD-RULES-LIMIT-039, NC-GYM-CARD-RULES-LIMIT-042
    k26_an_account_that_is_not_open_keeps_its_count: "K26",
    // @spec NC-GYM-CARD-RULES-LIMIT-042
    k27_after_the_last_close_the_count_runs_to_the_end: "K27",
    // @spec NC-GYM-CARD-RULES-LIMIT-005, NC-GYM-CARD-RULES-LIMIT-007, NC-GYM-CARD-RULES-LIMIT-008
    // @spec NC-GYM-CARD-RULES-LIMIT-009
    k28_nine_records_that_are_dead_lettered: "K28",
    // @spec NC-GYM-CARD-RULES-WIRE-070, NC-GYM-CARD-RULES-WIRE-113
    k29_at_version_4_the_kind_is_unknown_and_nobody_is_refused: "K29",
    // @spec NC-GYM-CARD-RULES-LIMIT-042
    k30_an_expiry_gives_no_place_back: "K30",
    // @spec NC-GYM-CARD-RULES-LIMIT-022, NC-GYM-CARD-RULES-LIMIT-040
    k31_limit_next_outlives_the_cycle: "K31",
    // @spec NC-GYM-CARD-RULES-LIMIT-010
    k32_a_limit_may_be_stamped_in_the_day_before_the_range: "K32",
    // @spec NC-GYM-CARD-RULES-LIMIT-023
    k33_request_numbers_above_255: "K33",
    // @spec NC-GYM-CARD-RULES-LIMIT-039, NC-GYM-CARD-RULES-LIMIT-042
    y1_a_limit_beside_holds_a_late_fee_and_an_owed_payment: "Y1",
    // @spec NC-GYM-CARD-RULES-LIMIT-042
    y5_a_barrier_inside_a_window: "Y5",
    // @spec NC-GYM-CARD-RULES-LIMIT-022
    y6_a_leg_repeated_after_the_limit_is_used_up: "Y6",
    // @spec NC-GYM-CARD-RULES-LIMIT-023, NC-GYM-CARD-RULES-LIMIT-024
    y7_the_last_request_within_the_limit_is_approved: "Y7",
    // @spec NC-GYM-CARD-RULES-LIMIT-008
    y8_a_malformed_limit_before_a_good_one: "Y8",
    // @spec NC-GYM-CARD-RULES-LIMIT-042
    y9_a_hold_approved_before_the_limit_ends_after_it: "Y9",
    // @spec NC-GYM-CARD-RULES-LIMIT-015
    y12_an_owed_payment_is_taken_once_beside_a_limit: "Y12",
    // @spec NC-GYM-CARD-RULES-LIMIT-016
    y13_a_limit_that_never_bites: "Y13",
    // @spec NC-GYM-CARD-RULES-LIMIT-021, NC-GYM-CARD-RULES-LIMIT-039
    y16_an_account_with_a_limit_beside_one_without: "Y16",
}

/// The comparison of the examples has to be able to fail, for every number they state.
#[test]
fn every_stated_number_of_the_examples_is_noticed_when_it_is_one_higher() {
    let mut raised = 0;
    for example in &EXAMPLES {
        let ran = run(example, &mut model_of(example.name));
        let (numbers, unnoticed) = ran.raised_unnoticed();
        assert_eq!(unnoticed, Vec::<String>::new(), "{}", example.name);
        raised += numbers;
    }
    println!("{raised} stated numbers");
    assert!(raised >= 1_000, "{raised}");
}

#[test]
fn sha256_of_the_tests_gives_the_published_digests() {
    let of = |text: &str| sha256(text.as_bytes());
    assert_eq!(
        of("abc"),
        "ba7816bf8f01cfea414140de5dae2223b00361a396177a9cb410ff61f20015ad"
    );
    assert_eq!(
        of("abcdbcdecdefdefgefghfghighijhijkijkljklmklmnlmnomnopnopq"),
        "248d6a61d20638b8e5c026930c3e6039a33ce45964ff2167f6ecedd419db06c1"
    );
}

/// K15 with its three legs in descending order.
// @spec NC-GYM-CARD-RULES-LIMIT-022, NC-GYM-CARD-RULES-LIMIT-027
#[test]
fn legs_from_before_the_limit_repeated_in_descending_order_count_once() {
    let world = &SMALL;
    let mut model = model(world, 5);
    model.push(&open(world, 0, 1_000_000, 10));
    for n in 0..4 {
        assert!(model.push(&leg(world, DECIDE, 0, n, 1_000)).egress);
    }
    model.push(&control(TICK, 0, world.at(36_000)));
    model.push(&limit_set(world, 0, 3));
    for n in [3, 2, 1] {
        assert_eq!(model.push(&leg(world, DECIDE, 0, n, 1_000)), DROPPED);
    }
    let limit = |model: &Model| {
        let auth = slot(&model.slots(), 1);
        [40, 42, 44].map(|byte| u16_at(&auth, byte))
    };
    assert_eq!(limit(&model), [3, 1, 4]);
    assert!(model.push(&leg(world, DECIDE, 0, 4, 1_000)).egress);
    assert_eq!(limit(&model), [3, 2, 5]);
}

// ---- the run parameter ----------------------------------------------------------------------------

/// The parameters that occur as whole words in the message of a refusal.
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

/// A change of accepted parameters, and what the refusal names; nothing where they stay accepted.
type Change = (fn(&mut Params), &'static [&'static str]);

/// What `Model::new` says of `R = 5` is what it says of `R = 4`, word for word.
// @spec NC-GYM-CARD-RULES-LIMIT-001, NC-GYM-CARD-PROOF-1280, NC-GYM-CARD-PROOF-206
// @spec NC-GYM-CARD-PROOF-207, NC-GYM-CARD-PROOF-1065, NC-GYM-CARD-PROOF-1205
#[test]
fn version_5_accepts_and_refuses_the_parameters_that_version_4_does() {
    let good = params(&SMALL, 5);
    let changes: [Change; 22] = [
        (|_| {}, &[]),
        (|p| p.accounts = 1, &[]),
        (|p| p.accounts = 0, &["A"]),
        (|p| p.accounts = u32::MAX, &["A", "N"]),
        (|p| p.start_day = 0, &["START_DAY"]),
        (|p| p.start_day = 60_000, &[]),
        (|p| p.start_day = 60_001, &["START_DAY"]),
        (|p| p.days = 0, &["DAYS"]),
        (|p| p.days = 3_660, &[]),
        (|p| p.days = 3_661, &["DAYS"]),
        (|p| p.approvals = 0, &["N"]),
        (|p| p.approvals = 65_535, &[]),
        (|p| p.approvals = 65_536, &["N"]),
        (|p| p.issuers = 0, &["I"]),
        (|p| p.run_tag = 0, &["RUN_TAG"]),
        (|p| p.late_fee_first = 0, &[]),
        (|p| p.late_fee_first = 65_536, &["LATE_FEE_FIRST"]),
        (|p| p.late_fee_repeat = 65_536, &["LATE_FEE_REPEAT"]),
        (|p| p.hold_days = 0, &["HOLD_DAYS"]),
        (|p| p.hold_days = 1, &[]),
        (|p| p.hold_days = 3_660, &[]),
        (|p| p.hold_days = 3_661, &["HOLD_DAYS"]),
    ];
    for (change, named) in changes {
        let mut five = good;
        change(&mut five);
        let four = Params {
            rules_version: 4,
            ..five
        };
        match (Model::new(&five), Model::new(&four)) {
            (Ok(new), Ok(old)) => {
                assert!(named.is_empty(), "accepted {five:?}");
                assert_eq!(new.slot_count(), old.slot_count());
                assert!(new.slots().iter().all(|&byte| byte == 0));
            }
            (Err(new), Err(old)) => {
                assert_eq!(new, old);
                assert_eq!(named_in_refusal(five), named);
            }
            _ => panic!("the versions differ on {five:?}"),
        }
    }
}

// ---- the record -----------------------------------------------------------------------------------

/// A model at version 5 with an open account 0, a request in its window and a limit on account 1.
fn lived_in(rules_version: u32) -> Model {
    let mut model = model(&SMALL, rules_version);
    model.push(&open(&SMALL, 0, 1_000_000, 10));
    model.push(&leg(&SMALL, DECIDE, 0, 0, 1_000));
    model.push(&limit_set(&SMALL, 1, 4));
    model
}

/// Pushes `record` to a lived-in model: the outcome, and what changed.
fn effect(rules_version: u32, record: &Record) -> (Outcome, Vec<(u32, usize)>) {
    let mut model = lived_in(rules_version);
    let before = model.slots();
    let outcome = model.push(record);
    (outcome, differences(&before, &model.slots()))
}

/// The known-answer record of `LIMIT-011`, from its printed bytes.
fn known_limit() -> Record {
    let mut record = [0; 128];
    let printed: [u128; 3] = [
        0x0c0000000000000000a02800e9fe7119,
        0x01000000060001a00200000000000000,
        0x0000000000000000c9f7d75101000000,
    ];
    for (row, bytes) in printed.iter().enumerate() {
        put(&mut record, row * 16, &bytes.to_be_bytes());
    }
    record
}

// @spec NC-GYM-CARD-RULES-LIMIT-004, NC-GYM-CARD-RULES-LIMIT-016, NC-GYM-CARD-RULES-LIMIT-019
#[test]
fn the_known_answer_limit_is_read_from_its_printed_bytes_into_auth_slot_1() {
    let known = known_limit();
    assert_eq!(record_crc(&known), 0x51D7_F7C9);
    let day = 21_221 * DAY_NS + 9 * 3_600 * SECOND_NS;
    let built = with(&limit_set_at(&PAYMENT_EXAMPLE, 0, 2, day), 0, &[12]);
    assert_eq!(built, known);
    let mut model = model(&PAYMENT_EXAMPLE, 5);
    assert_eq!(model.push(&known), DROPPED);
    let mut expected = vec![0; 64 * PAYMENT_EXAMPLE.slot_count() as usize];
    expected[64 + 40] = 2;
    assert_eq!(model.slots(), expected);
}

/// The three bytes of the value and of the field that hold it are told apart, and the value of a second
/// record does not matter.
// @spec NC-GYM-CARD-RULES-LIMIT-008, NC-GYM-CARD-RULES-LIMIT-010, NC-GYM-CARD-RULES-LIMIT-016
// @spec NC-GYM-CARD-RULES-LIMIT-018
#[test]
fn a_limit_of_1_to_65_535_is_taken_and_any_other_is_dead_lettered() {
    let far = [i64::MIN, -65_535, -1, 0, 65_536, 65_537, 131_071]
        .into_iter()
        .chain([(1 << 32) + 1, MAX_AMOUNT, 1 << 48, i64::MAX]);
    for value in far {
        for a in 0..3 {
            let record = limit_set(&SMALL, a, value);
            assert_eq!(effect(5, &record), (unknown(), vec![]), "{value}");
        }
    }
    for value in (1..=65_535).step_by(127).chain([255, 256, 257, 65_535]) {
        for a in [0, 2] {
            let mut model = lived_in(5);
            let mut expected = model.slots();
            let at = 64 * SMALL.auth(a) as usize + 40;
            expected[at..at + 2].copy_from_slice(&(value as u16).to_le_bytes());
            for next in [value, 1, 65_535] {
                assert_eq!(model.push(&limit_set(&SMALL, a, next)), DROPPED);
                assert!(model.slots() == expected, "{value} for account {a}");
            }
        }
    }
}

// @spec NC-GYM-CARD-RULES-LIMIT-007, NC-GYM-CARD-RULES-LIMIT-010
#[test]
fn only_an_auth_slot_takes_a_limit() {
    for id in 0..SMALL.slot_count() {
        let record = with(&limit_set(&SMALL, 0, 9), 16, &id.to_le_bytes());
        let expected = match id {
            1 | 3 => (DROPPED, vec![(id, 40)]),
            // Account 1 has a limit already.
            2 => (DROPPED, vec![]),
            _ => (unknown(), vec![]),
        };
        assert_eq!(effect(5, &record), expected, "slot {id}");
    }
    let beyond = with(&limit_set(&SMALL, 0, 9), 16, &133_u32.to_le_bytes());
    assert_eq!(effect(5, &beyond), (rejected(8, 0xFF), vec![]));
}

// @spec NC-GYM-CARD-RULES-LIMIT-005, NC-GYM-CARD-RULES-LIMIT-009
#[test]
fn every_payload_byte_and_every_byte_of_the_secondary_value_has_to_be_zero() {
    for byte in (32..40).chain(64..128) {
        for value in [1, 0x80, 0xFF] {
            let record = with(&limit_set(&SMALL, 0, 9), byte, &[value]);
            assert_eq!(effect(5, &record), (unknown(), vec![]), "byte {byte}");
        }
    }
}

// @spec NC-GYM-CARD-RULES-LIMIT-010
#[test]
fn a_limit_needs_its_crc_and_a_timestamp_of_the_range_or_of_the_day_before() {
    let at = |ns| limit_set_at(&SMALL, 0, 9, ns);
    for ns in [
        SMALL.open_ns(),
        SMALL.start_ns() - 1,
        SMALL.start_ns(),
        SMALL.end_ns() - 1,
    ] {
        assert_eq!(effect(5, &at(ns)), (DROPPED, vec![(1, 40)]), "{ns}");
    }
    for ns in [0, SMALL.open_ns() - 1, SMALL.end_ns(), u64::MAX] {
        assert_eq!(effect(5, &at(ns)), (unknown(), vec![]), "{ns}");
    }
    let good = limit_set(&SMALL, 0, 9);
    assert_eq!(effect(5, &without_crc(&good)), (unknown(), vec![]));
    let mut damaged = good;
    damaged[24] ^= 1;
    assert_eq!(effect(5, &damaged), (rejected(4, 0xFF), vec![]));
    // The host checks come before the kind is looked at.
    let scratch = with(&good, 48, &[1]);
    assert_eq!(effect(5, &scratch), (rejected(5, 0xFF), vec![]));
    assert_eq!(
        effect(5, &with(&good, 23, &[9])),
        (rejected(6, 0xFF), vec![])
    );
    // The sequence number is not read.
    let numbered = with(&good, 0, &u64::MAX.to_le_bytes());
    assert_eq!(effect(5, &numbered), (DROPPED, vec![(1, 40)]));
}

// @spec NC-GYM-CARD-RULES-LIMIT-006, NC-GYM-CARD-RULES-WIRE-070
#[test]
fn kind_6_is_known_from_version_5_on_and_no_kind_above_it() {
    let good = limit_set(&SMALL, 0, 9);
    for rules_version in 1..=4 {
        assert_eq!(effect(rules_version, &good), (unknown(), vec![]));
    }
    assert_eq!(effect(5, &good), (DROPPED, vec![(1, 40)]));
    // 262 and 1,542 are 6 in one of their bytes.
    for kind in [0, 7, 8, 255, 262, 1_536, 1_542, u16::MAX] {
        let shapes = [
            good,
            open(&SMALL, 1, 50_000, 9),
            leg(&SMALL, DECIDE, 0, 1, 1_000),
            leg(&SMALL, CLEARING, 0, 1, 1_000),
            payment(&SMALL, 0, 1, 1_000),
        ];
        for shape in shapes {
            let record = with(&shape, 20, &kind.to_le_bytes());
            assert_eq!(effect(5, &record), (unknown(), vec![]), "kind {kind}");
        }
    }
    // The other kinds under the number 6: each has a payload.
    for shape in [
        open(&SMALL, 1, 50_000, 9),
        leg(&SMALL, DECIDE, 0, 1, 1_000),
        payment(&SMALL, 0, 1, 1_000),
    ] {
        let record = with(&shape, 20, &LIMIT_SET.to_le_bytes());
        assert_eq!(effect(5, &record), (unknown(), vec![]));
    }
}

// @spec NC-GYM-CARD-PROOF-212, NC-GYM-CARD-PROOF-467
#[test]
fn a_limit_after_the_end_of_the_stream_has_no_outcome_and_no_effect() {
    let mut model = lived_in(5);
    model.push(&control(END, 0, 0));
    let before = model.slots();
    for record in [limit_set(&SMALL, 0, 9), limit_set(&SMALL, 0, 0)] {
        assert_eq!(model.push(&record), DROPPED);
        assert!(model.slots() == before);
    }
}

// @spec NC-GYM-CARD-RULES-WIRE-048
#[test]
fn a_limit_does_not_let_the_epoch_before_it_be_repeated() {
    let mut model = lived_in(5);
    let at = SMALL.start_ns();
    let accepted = Outcome {
        checkpoint: true,
        ..DROPPED
    };
    assert_eq!(model.push(&control(CHECKPOINT, 1, at)), accepted);
    assert_eq!(model.push(&control(CHECKPOINT, 2, at)), accepted);
    assert_eq!(model.push(&limit_set(&SMALL, 0, 9)), DROPPED);
    for epoch in [1, 2] {
        assert_eq!(
            model.push(&control(CHECKPOINT, epoch, at)),
            rejected(9, 0xFF)
        );
    }
    assert_eq!(model.push(&control(CHECKPOINT, 3, at)), accepted);
}
