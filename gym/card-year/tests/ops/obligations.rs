// lane: ops
//! What `engine-design.md` §3.4 demands of all three operators, on any slot and any record that passes
//! the host checks, each operator called directly.

use crate::support::*;
use nanocrick::WireRecord;
use nc_datagen::SplitMix64;

const NAMES: [&str; 3] = ["card.edge", "card.network", "card.issuer"];

/// Records of every sort, half of them with a route result for `card.issuer` to read.
fn records(w: &World, seed: u64, count: usize) -> Vec<(WireRecord, [u8; 64])> {
    let mut rng = SplitMix64::new(seed);
    (0..count)
        .map(|_| {
            let mut r = w.any_record(&mut rng);
            r.op_scratch[1] = pick(&mut rng, &[0, 1, 1, 2]);
            (r, any_slot(&mut rng))
        })
        .collect()
}

// @spec NC-GYM-CARD-ENGINE-OPS-027
#[test]
#[ignore = "needs lane wire"]
fn no_operator_depends_on_the_epoch() {
    let w = World::small();
    for (mut bench, name) in Bench::all(&w).into_iter().zip(NAMES) {
        for (record, slot) in records(&w, 27, 5_000) {
            let reference = bench.call_at(&record, &slot, 0);
            for epoch in [1, 31, u64::MAX] {
                assert_eq!(bench.call_at(&record, &slot, epoch), reference, "{name}, epoch {epoch}");
            }
        }
    }
}

// @spec NC-GYM-CARD-ENGINE-OPS-034
#[test]
#[ignore = "needs lane wire"]
fn an_operator_that_has_handled_records_answers_as_a_new_one() {
    let w = World::small();
    let inputs = records(&w, 34, 3_000);
    for k in 0..3 {
        let mut used = Bench::all(&w).into_iter().nth(k).unwrap();
        for (record, slot) in &inputs {
            let mut new = Bench::all(&w).into_iter().nth(k).unwrap();
            assert_eq!(used.call(record, slot), new.call(record, slot), "{}", NAMES[k]);
            // The same record again, on the same slot: a repeat is recognised from the slot alone.
            assert_eq!(used.call(record, slot), new.call(record, slot), "{}, repeated", NAMES[k]);
        }
    }
}

// @spec NC-GYM-CARD-ENGINE-OPS-028
#[test]
#[ignore = "needs lane wire"]
fn no_operator_changes_a_record_byte_except_the_route_result() {
    let w = World::small();
    for (k, mut bench) in Bench::all(&w).into_iter().enumerate() {
        for (record, slot) in records(&w, 28, 20_000) {
            let (before, after) = (bytes(&record), bytes(&bench.call(&record, &slot).record));
            for b in 0..128 {
                assert!(before[b] == after[b] || (k == 1 && b == 49), "{} changed record byte {b}", NAMES[k]);
            }
        }
    }
}

// @spec NC-GYM-CARD-ENGINE-OPS-033
#[test]
#[ignore = "needs lane wire"]
fn no_operator_panics_on_any_record_and_any_slot() {
    // The worlds differ in where naive id arithmetic overflows. The slot is made up, so the table's size does not matter.
    for (seed, w) in [(1, World::small()), (2, World::deep()), (3, World::wide()), (4, World::new(1, 1, 1, 1, 1, 1))] {
        for (mut bench, name) in Bench::all(&w).into_iter().zip(NAMES) {
            for (record, slot) in records(&w, 33 + seed, 50_000) {
                let verdict = bench.call(&record, &slot).verdict;
                let allowed: &[u8] = match name {
                    "card.edge" => &[PASS, REJECT],
                    "card.network" => &[PASS],
                    _ => &[EMIT, DROP],
                };
                assert!(allowed.contains(&verdict), "{name} returned {verdict}");
            }
        }
    }
}

// @spec NC-GYM-CARD-ENGINE-OPS-033
#[test]
#[ignore = "needs lane wire"]
fn no_operator_panics_when_every_field_of_a_leg_is_at_an_extreme() {
    let w = World::wide();
    let ids = [0, 1, w.auth(65_535), w.approval(0, 0), w.approval(65_535, 65_531), u32::MAX];
    for (mut bench, name) in Bench::all(&w).into_iter().zip(NAMES) {
        for kind in [0, 1, 2, 3, 4, 5, u16::MAX] {
            for domain in ids {
                for account_slot in ids {
                    for approval_slot in ids {
                        for (amount, ts) in [(i64::MIN, 0), (i64::MAX, u64::MAX), (0, 1), (-1, w.open_ns() - 1)] {
                            for slot in [[0; 64], [0xFF; 64], [0x80; 64], [0x7F; 64], Auth::open(1).bytes()] {
                                let mut r = w.leg(AUTH_DECIDE, 0, 0, amount);
                                r.category_code = kind;
                                r.domain_id = domain;
                                r.timestamp_ns = ts;
                                set_u32(&mut r, 0, account_slot);
                                set_u32(&mut r, 4, approval_slot);
                                r.op_scratch[1] = 1;
                                let verdict = bench.call(&r, &slot).verdict;
                                assert!(verdict <= REJECT, "{name} returned {verdict}");
                            }
                        }
                    }
                }
            }
        }
    }
}
