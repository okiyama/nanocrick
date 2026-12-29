// lane: ops
//! The three operators at rules version 4 (`engine-design.md` §3): nothing of version 4 is decided at intake, so each does
//! for any record and any slot what it does at version 3, whatever the term of a hold.

use crate::obligations::{records, NAMES};
use crate::pipeline::{mixed, run, SHAPES};
use crate::support::*;

const TERMS: [u32; 4] = [1, 7, 31, 3_660];

/// The verdict, the record that goes on and the slot, for noise and for records that are nearly right.
// @spec NC-GYM-CARD-ENGINE-OPS-055, NC-GYM-CARD-RULES-LIFE-006
#[test]
fn any_record_on_any_slot_does_at_version_4_what_it_does_at_version_3_whatever_the_term() {
    for (seed, w) in [(1, World::small()), (2, World::deep()), (3, World::wide()), (4, World::new(1, 1, 1, 1, 1, 1))] {
        for (first, repeat) in [(0, 0), (3_000, 4_100)] {
            let three = w.with_fees(3, first, repeat);
            let mut benches: Vec<_> = TERMS.map(|days| Bench::all(&w.with_fees(4, first, repeat).with_hold_days(days))).into_iter().collect();
            for (k, mut at_3) in Bench::all(&three).into_iter().enumerate() {
                for (record, slot) in records(&three, 550 + seed, 10_000) {
                    let want = at_3.call(&record, &slot);
                    for (at_4, days) in benches.iter_mut().zip(TERMS) {
                        assert_eq!(at_4[k].call(&record, &slot), want, "{}, {days} days, category_code {}", NAMES[k], record.category_code);
                    }
                }
            }
        }
    }
}

// @spec NC-GYM-CARD-ENGINE-OPS-055
#[test]
fn every_category_code_is_judged_at_version_4_as_at_version_3() {
    let (three, four) = (World::small().at(3), World::small().at(4));
    for ((mut at_3, mut at_4), name) in Bench::all(&three).into_iter().zip(Bench::all(&four)).zip(NAMES) {
        for code in 0..=u16::MAX {
            for base in [three.payment(2, 0, 100), three.leg(CLEARING, 2, 7, 100)] {
                let r = edited(&base, |r| r.category_code = code);
                assert_eq!(at_4.call(&r, &[0; 64]), at_3.call(&r, &[0; 64]), "{name}, category_code {code}");
            }
        }
    }
}

/// Egress, dead letters and the table, in every partition.
// @spec NC-GYM-CARD-ENGINE-OPS-055, NC-GYM-CARD-ENGINE-OPS-032
#[test]
fn in_the_engine_a_stream_leaves_the_outputs_and_the_slots_of_version_3() {
    let three = World::small().at(3);
    let stream = mixed(&three, 55, 5_000);
    for (i, shape) in SHAPES.into_iter().enumerate() {
        let want = run(&format!("expiry-3-{i}"), &three, &stream, shape);
        assert!(!want.egress.is_empty() && !want.dead.is_empty());
        for days in [1, 3_660] {
            let got = run(&format!("expiry-4-{i}-{days}"), &World::small().at(4).with_hold_days(days), &stream, shape);
            assert!(got.egress == want.egress && got.dead == want.dead && got.table == want.table, "{shape:?}, {days} days");
        }
    }
}
