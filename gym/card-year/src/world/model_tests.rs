// lane: world-gen
//! Unit tests of the adapter between the generator and the oracle.

use super::super::{ActivityClass, Behaviour, Category, LimitBand, PayerClass, PaymentParams, Rules, WorldParams};
use super::{ModelAnswer, OracleModel, ReferenceModel, StatementAsked};
use expected::{auth, end_ms, leg_payload, payments, record, small, DAY_MS, JAN_1, MS_NS};

#[path = "gen_expected.rs"]
mod expected;

// @spec NC-GYM-CARD-WORLD-052
#[test]
fn the_generators_oracle_is_built_from_the_run_parameters_with_run_tag_one() {
    let p = WorldParams { end_date: small().start_date + 35, issuers: 3, ..small() }; // two months: C = 2
    let mut oracle = OracleModel::new(&p).unwrap();
    assert_eq!(oracle.model.slot_count(), 1 + 7 * (2 + 2 + 300));
    let start_ns = u64::from(p.start_date) * DAY_MS * MS_NS;
    let quiet = ModelAnswer { egress: false, dead_lettered: false };
    // The last issuer and the last instant of the range are accepted, so `I`, `DAYS` and `START_DAY` arrived.
    assert_eq!(oracle.push(&record(1, start_ns - 1, auth(5), 1, 1, 0xA0, 100_000, &[28])), quiet);
    assert_eq!(oracle.push(&record(1, start_ns, 0, 0, 0xFC, 0, 0, &[])), quiet);
    assert_eq!(oracle.model.slots()[..8], 1u64.to_le_bytes(), "WORLD.run_tag after the first TICK");
    let first_approval = 1 + 7 * (2 + 2) + 5 * 300;
    let decide = record(2, end_ms(&p) * MS_NS - 1, auth(5), 2, 1, 0xA0, 100_000, &leg_payload(auth(5), first_approval, 1, 5411, 3));
    assert_eq!(oracle.push(&decide), ModelAnswer { egress: true, dead_lettered: false });
    // The same leg stamped at the end of the range is malformed.
    let late = record(3, end_ms(&p) * MS_NS, auth(5), 2, 1, 0xA0, 1, &leg_payload(auth(5), first_approval + 1, 1, 5411, 3));
    assert_eq!(oracle.push(&late), ModelAnswer { egress: false, dead_lettered: true });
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
