// lane: ops
//! `card.network` (`engine-design.md` §3.2): the route result in `op_scratch[1]`.

use crate::support::*;
use nanocrick::WireRecord;
use nc_datagen::SplitMix64;

/// A decision leg of account `a` that carries `issuer`.
fn routed(w: &World, a: u32, issuer: u16) -> WireRecord {
    edited(&w.leg(AUTH_DECIDE, a, 0, 12_345), |r| set_u16(r, 14, issuer))
}

// @spec NC-GYM-CARD-ENGINE-OPS-010, NC-GYM-CARD-RULES-WIRE-032
#[test]
#[ignore = "needs lane wire"]
fn a_decision_leg_with_the_account_s_issuer_gets_route_result_1() {
    let w = World::small();
    let mut b = Bench::network(&w);
    for (a, issuer) in [(0, 1), (1, 2), (2, 3), (3, 1), (4, 2)] {
        assert_eq!(b.call(&routed(&w, a, issuer), &[0; 64]).record.op_scratch[1], 1, "account {a}, issuer {issuer}");
    }
    // Account 41 of the slice is held by issuer 2 (the known-answer record).
    let w = World::slice();
    assert_eq!(Bench::network(&w).call(&routed(&w, 41, 2), &[0; 64]).record.op_scratch[1], 1);
    // I = 65,535: the greatest issuer number, and the first one again for the account after it.
    let w = World::wide();
    let mut b = Bench::network(&w);
    for (a, issuer) in [(0, 1), (65_534, 65_535), (65_535, 1)] {
        assert_eq!(b.call(&routed(&w, a, issuer), &[0; 64]).record.op_scratch[1], 1, "account {a}, issuer {issuer}");
    }
}

// @spec NC-GYM-CARD-ENGINE-OPS-011
#[test]
#[ignore = "needs lane wire"]
fn a_decision_leg_with_any_other_issuer_gets_route_result_2() {
    let w = World::small();
    let mut b = Bench::network(&w);
    for a in 0..5 {
        for issuer in (0..=u16::MAX).filter(|i| u32::from(*i) != 1 + a % 3) {
            assert_eq!(b.call(&routed(&w, a, issuer), &[0; 64]).record.op_scratch[1], 2, "account {a}, issuer {issuer}");
        }
    }
}

// @spec NC-GYM-CARD-ENGINE-OPS-010, NC-GYM-CARD-ENGINE-OPS-011
#[test]
#[ignore = "needs lane wire"]
fn the_route_result_replaces_whatever_the_scratch_byte_held() {
    let w = World::small();
    let mut b = Bench::network(&w);
    for found in 0..=u8::MAX {
        for (issuer, expected) in [(3, 1), (1, 2)] {
            let mut r = routed(&w, 2, issuer);
            r.op_scratch[1] = found;
            assert_eq!(b.call(&r, &[0; 64]).record.op_scratch[1], expected, "found {found}, issuer {issuer}");
        }
    }
}

// @spec NC-GYM-CARD-ENGINE-OPS-012
#[test]
#[ignore = "needs lane wire"]
fn a_record_that_is_no_decision_leg_keeps_its_scratch_byte_whatever_its_category() {
    let w = World::small();
    let mut b = Bench::network(&w);
    for code in (0..=u16::MAX).filter(|c| *c != AUTH_DECIDE) {
        // The payload of a decision leg, so that only the code keeps the operator from judging it.
        let mut r = edited(&w.leg(AUTH_DECIDE, 2, 7, 1), |r| r.category_code = code);
        for found in [0, 1, 2, 0xAB] {
            r.op_scratch[1] = found;
            assert_eq!(b.call(&r, &[0; 64]).record.op_scratch[1], found, "category_code {code}");
        }
    }
    for kind in [ACCOUNT_OPEN, AUTH_RECORD, CLEARING] {
        assert_eq!(b.call(&w.record(kind, 2, 7, 1), &[0; 64]).record.op_scratch, [0; 16], "kind {kind}");
    }
}

// @spec NC-GYM-CARD-ENGINE-OPS-013, NC-GYM-CARD-ENGINE-OPS-014
#[test]
#[ignore = "needs lane wire"]
fn card_network_passes_every_record_and_changes_no_slot_byte() {
    let w = World::small();
    let mut b = Bench::network(&w);
    let mut rng = SplitMix64::new(13);
    for _ in 0..20_000 {
        let (record, slot) = (w.any_record(&mut rng), any_slot(&mut rng));
        let did = b.call(&record, &slot);
        assert_eq!(did.verdict, PASS);
        // Its own bytes 32 to 39 included: the slice writes none of them.
        assert!(did.slot == slot, "card.network changed the slot");
    }
}

// @spec NC-GYM-CARD-ENGINE-OPS-015
#[test]
#[ignore = "needs lane wire"]
fn the_route_result_does_not_depend_on_the_slot() {
    let w = World::small();
    let mut b = Bench::network(&w);
    let mut rng = SplitMix64::new(15);
    for a in 0..5 {
        for issuer in 0..=4 {
            let r = routed(&w, a, issuer);
            let expected = if u32::from(issuer) == 1 + a % 3 { 1 } else { 2 };
            for _ in 0..200 {
                assert_eq!(b.call(&r, &any_slot(&mut rng)).record.op_scratch[1], expected, "account {a}, issuer {issuer}");
            }
        }
    }
}
