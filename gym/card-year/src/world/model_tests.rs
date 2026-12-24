// lane: world-gen
//! Unit tests of the adapter between the generator and the oracle.

use super::super::{ActivityClass, Category, LimitBand, WorldParams};
use super::{ModelAnswer, OracleModel, ReferenceModel};
use expected::{auth, end_ms, leg_payload, record, small, DAY_MS, MS_NS};

#[path = "gen_expected.rs"]
mod expected;

// @spec NC-GYM-CARD-WORLD-052
#[test]
#[ignore = "needs lanes world-params, oracle-intake, oracle-settle"]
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
#[ignore = "needs lanes world-params, oracle-intake"]
fn parameters_the_oracle_refuses_are_a_disagreement_inside_the_program() {
    for p in [WorldParams { accounts: 0, ..small() }, WorldParams { issuers: 65_536, ..small() }] {
        assert_eq!(OracleModel::new(&p).err().map(|e| e.exit), Some(70));
    }
}
