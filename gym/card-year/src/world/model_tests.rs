// lane: world-gen
//! Unit tests of the adapter between the generator and the oracle.

use super::super::{ActivityClass, Behaviour, Category, HoldParams, LateFeeParams, LimitParams, LimitBand, PayerClass, PaymentParams, Rules, WorldParams};
use super::{ModelAnswer, OracleModel, ReferenceModel, StatementAsked};
use expected::{at_3, at_4, at_5, auth, end_ms, leg_payload, limit_settings, payments, record, small, DAY_MS, JAN_1, MS_NS};

#[path = "gen_expected.rs"]
mod expected;

// @spec NC-GYM-CARD-WORLD-052
#[test]
fn the_generators_oracle_is_built_from_the_run_parameters_with_run_tag_one() {
    let one = WorldParams { end_date: small().start_date + 35, issuers: 3, ..small() }; // two months: C = 2
    let two = WorldParams { rules: payments().rules, ..one.clone() };
    let (three, four) = (at_3(&two, 2_345, 1_234), at_4(&two, 5, 0));
    for p in [one, two, three, four] {
        is_built_from_the_run_parameters(&p);
    }
}

fn is_built_from_the_run_parameters(p: &WorldParams) {
    let mut oracle = OracleModel::new(p).unwrap();
    assert_eq!(oracle.model.slot_count(), 1 + 7 * (2 + 2 + 300));
    let start_ns = u64::from(p.start_date) * DAY_MS * MS_NS;
    let quiet = ModelAnswer { egress: false, dead_lettered: false };
    // The last issuer and the last instant of the range are accepted, so `I`, `DAYS` and `START_DAY` arrived.
    assert_eq!(oracle.push(&record(1, start_ns - 1, auth(5), 1, 1, 0xA0, 100_000, &[28])), quiet);
    assert_eq!(oracle.push(&record(1, start_ns, 0, 0, 0xFC, 0, 0, &[])), quiet);
    assert_eq!(oracle.model.slots()[..8], 1u64.to_le_bytes(), "WORLD.run_tag after the first TICK");
    let first_approval = 1 + 7 * (2 + 2) + 5 * 300;
    let decide = record(2, end_ms(p) * MS_NS - 1, auth(5), 2, 1, 0xA0, 100_000, &leg_payload(auth(5), first_approval, 1, 5411, 3));
    assert_eq!(oracle.push(&decide), ModelAnswer { egress: true, dead_lettered: false });
    // The same leg stamped at the end of the range is malformed.
    let late = record(3, end_ms(p) * MS_NS, auth(5), 2, 1, 0xA0, 1, &leg_payload(auth(5), first_approval + 1, 1, 5411, 3));
    assert_eq!(oracle.push(&late), ModelAnswer { egress: false, dead_lettered: true });
}

// @spec NC-GYM-CARD-WORLD-349, NC-GYM-CARD-WORLD-052
#[test]
fn the_generators_oracle_charges_the_late_fee_amounts_of_a_world_of_version_three_to_five_and_none_below_it() {
    // The account of `rules-design.md` §10.4, F0 and F1: cycle day 1, a purchase of 600,000 cents, no payment. The balance on
    // its third statement is the purchase, the first fee and the repeat fee.
    let two = WorldParams { accounts: 1, end_date: JAN_1 + 90, ..payments() };
    let third_balance = |p: &WorldParams| {
        let mut oracle = OracleModel::new(p).unwrap();
        let at = |day: u32, hour: u64| (u64::from(day) * DAY_MS + hour * 3_600_000) * MS_NS;
        let mut tell = |r: [u8; 128]| assert!(!oracle.push(&r).dead_lettered);
        let approval = 1 + (2 + 3);
        let payload = leg_payload(auth(0), approval, 1, 5411, 1);
        tell(record(1, at(JAN_1, 0) - 1, auth(0), 1, 1, 0xA0, 1_000_000, &[1]));
        tell(record(1, at(JAN_1, 0), 0, 0, 0xFC, 0, 0, &[]));
        tell(record(2, at(JAN_1, 9), auth(0), 2, 1, 0xA0, 600_000, &payload));
        tell(record(2, at(JAN_1, 9), approval, 3, 1, 0xA0, 600_000, &payload));
        tell(record(3, at(JAN_1, 10), approval, 4, 1, 0xA0, 600_000, &payload));
        for day in 1..=61 {
            tell(record(u64::from(day) + 1, at(JAN_1 + day, 0), 0, 0, 0xFC, 0, 0, &[]));
        }
        let last = oracle.last_statement(0).expect("three cycles have closed");
        assert_eq!(last.closing_day, JAN_1 + 60);
        last.new_balance
    };
    assert_eq!(third_balance(&two), 600_000);
    // Where the first fee is 0, no statement has a fee and the second one is a first fee again. A fee of 65,535
    // is cut to the minimum of the statement before: 1% of 600,001 and the fee of 1 on it.
    for (first, repeat, charged) in [(3_000, 4_100, 7_100), (4_100, 3_000, 7_100), (3_000, 0, 3_000), (1, 65_535, 6_002), (0, 4_100, 0), (0, 0, 0)] {
        let three = at_3(&two, first, repeat);
        assert_eq!(third_balance(&three), 600_000 + charged, "{first}, {repeat}");
        let Rules::V3(set, fees) = three.rules.clone() else { unreachable!() };
        let four = WorldParams { rules: Rules::V4(set, fees, HoldParams { hold_days: 7, uncleared_permille: 10 }), ..three };
        assert_eq!(third_balance(&four), 600_000 + charged, "{first}, {repeat} at version 4");
        let five = at_5(&four, limit_settings(500, (10, 40), 14, 14));
        assert_eq!(third_balance(&five), 600_000 + charged, "{first}, {repeat} at version 5");
    }
}

// @spec NC-GYM-CARD-WORLD-387, NC-GYM-CARD-WORLD-052
#[test]
fn the_generators_oracle_ends_a_hold_after_the_term_of_a_world_of_version_four_or_five() {
    // A purchase of 40,000 cents on 1 January against a limit of 50,000, never cleared, and another try on each later day.
    // The step at the end of 1 January confirms it, so with a term of H days the step at the beginning of day 1 + H releases it.
    let world = WorldParams { accounts: 1, ..payments() };
    let first_approved = |p: &WorldParams| {
        let mut oracle = OracleModel::new(p).unwrap();
        let at = |day: u32, hour: u64| (u64::from(day) * DAY_MS + hour * 3_600_000) * MS_NS;
        let mut tell = |r: [u8; 128]| {
            let answer = oracle.push(&r);
            assert!(!answer.dead_lettered);
            answer.egress
        };
        tell(record(1, at(JAN_1, 0) - 1, auth(0), 1, 1, 0xA0, 50_000, &[28]));
        for day in 0..12 {
            tell(record(u64::from(day) + 1, at(JAN_1 + day, 0), 0, 0, 0xFC, 0, 0, &[]));
            let approval = 1 + (2 + 3) + day;
            let payload = leg_payload(auth(0), approval, 1, 5411, 1);
            let approved = tell(record(u64::from(day) + 2, at(JAN_1 + day, 9), auth(0), 2, 1, 0xA0, 40_000, &payload));
            tell(record(u64::from(day) + 2, at(JAN_1 + day, 9), approval, 3, 1, 0xA0, 40_000, &payload));
            assert!(approved || day > 0, "the first purchase is within the limit");
            if approved && day > 0 {
                return Some(day);
            }
        }
        None
    };
    for hold_days in [1, 3, 7] {
        assert_eq!(first_approved(&at_4(&world, hold_days, 0)), Some(1 + hold_days), "{hold_days} days");
        let five = at_5(&at_4(&world, hold_days, 0), limit_settings(500, (10, 40), 14, 14));
        assert_eq!(first_approved(&five), Some(1 + hold_days), "{hold_days} days at version 5");
    }
    assert_eq!(first_approved(&at_3(&world, 3_000, 4_100)), None, "a hold of version 3 does not end");
}

// @spec NC-GYM-CARD-WORLD-052
#[test]
fn the_generators_oracle_refuses_at_a_request_limit_in_a_version_five_world_alone() {
    // Three purchases of one cent after a limit of two.
    let four = at_4(&WorldParams { accounts: 1, ..payments() }, 7, 0);
    let approved = |p: &WorldParams| {
        let mut oracle = OracleModel::new(p).unwrap();
        let at = |hour: u64| (u64::from(JAN_1) * DAY_MS + hour * 3_600_000) * MS_NS;
        oracle.push(&record(1, at(0) - 1, auth(0), 1, 1, 0xA0, 50_000, &[28]));
        oracle.push(&record(1, at(0), 0, 0, 0xFC, 0, 0, &[]));
        let limit_rejected = oracle.push(&record(2, at(1), auth(0), 6, 1, 0xA0, 2, &[])).dead_lettered;
        let answers = [0, 1, 2].map(|n| {
            let approval = 1 + (2 + 3) + n;
            let payload = leg_payload(auth(0), approval, 1, 5411, 1);
            let answer = oracle.push(&record(3 + u64::from(n), at(2), auth(0), 2, 1, 0xA0, 1, &payload));
            oracle.push(&record(3 + u64::from(n), at(2), approval, 3, 1, 0xA0, 1, &payload));
            answer.egress
        });
        (limit_rejected, answers)
    };
    assert_eq!(approved(&at_5(&four, limit_settings(500, (10, 40), 14, 14))), (false, [true, true, false]));
    assert_eq!(approved(&four), (true, [true, true, true]));
}

// @spec NC-GYM-CARD-WORLD-207
#[test]
fn parameters_the_oracle_refuses_are_a_disagreement_inside_the_program() {
    for p in [WorldParams { accounts: 0, ..small() }, WorldParams { issuers: 65_536, ..small() }] {
        assert_eq!(OracleModel::new(&p).err().map(|e| e.exit), Some(70));
    }
}

// @spec NC-GYM-CARD-WORLD-052
#[test]
fn the_generators_oracle_gives_the_last_statement_of_an_account_of_a_version_two_world() {
    // The account of `rules-design.md` §10.1: cycle day 1, a purchase of 30,000 cents on 1 January, cleared that day.
    let p = WorldParams { accounts: 2, ..payments() };
    let mut oracle = OracleModel::new(&p).unwrap();
    let at = |day: u32, hour: u64| (u64::from(day) * DAY_MS + hour * 3_600_000) * MS_NS;
    let tell = |oracle: &mut OracleModel, r: [u8; 128]| assert!(!oracle.push(&r).dead_lettered);
    let payload = leg_payload(auth(0), 1 + 2 * (2 + 3), 1, 5411, 1);
    tell(&mut oracle, record(1, at(JAN_1, 0) - 1, auth(0), 1, 1, 0xA0, 50_000, &[1]));
    tell(&mut oracle, record(1, at(JAN_1, 0), 0, 0, 0xFC, 0, 0, &[]));
    tell(&mut oracle, record(2, at(JAN_1, 9), auth(0), 2, 1, 0xA0, 30_000, &payload));
    tell(&mut oracle, record(2, at(JAN_1, 9), 1 + 2 * (2 + 3), 3, 1, 0xA0, 30_000, &payload));
    tell(&mut oracle, record(3, at(JAN_1, 10), 1 + 2 * (2 + 3), 4, 1, 0xA0, 30_000, &payload));
    assert_eq!(oracle.last_statement(0), None, "no cycle has closed");
    tell(&mut oracle, record(2, at(JAN_1 + 1, 0), 0, 0, 0xFC, 0, 0, &[]));
    let first = StatementAsked { closing_day: JAN_1, due_day: JAN_1 + 23, new_balance: 30_000, minimum_due: 2_500 };
    assert_eq!(oracle.last_statement(0), Some(first));
    assert_eq!(oracle.last_statement(1), None, "an account that never opened");
    // One step to the end of 1 February: the last statement is the second.
    tell(&mut oracle, record(33, at(JAN_1 + 32, 0), 0, 0, 0xFC, 0, 0, &[]));
    assert_eq!(oracle.last_statement(0), Some(StatementAsked { closing_day: JAN_1 + 31, due_day: JAN_1 + 54, ..first }));
}
