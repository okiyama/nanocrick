// lane: ops
//! What `engine-design.md` §3.4 demands of every operator, on any slot and any record that passes
//! the host checks, each operator called directly, in the chain of three and in that of four.

use crate::support::*;
use nanocrick::WireRecord;
use nc_datagen::SplitMix64;

/// The chain of rules versions 1 to 4.
pub const NAMES: [&str; 3] = ["card.edge", "card.network", "card.issuer"];

/// Records of every sort, half of them with a route result for `card.issuer` to read, at version 5 with that of a limit test too.
pub fn records(w: &World, seed: u64, count: usize) -> Vec<(WireRecord, [u8; 64])> {
    let mut rng = SplitMix64::new(seed);
    (0..count)
        .map(|_| {
            let mut r = w.any_record(&mut rng);
            r.op_scratch[1] = pick(&mut rng, &[0, 1, 1, 2]);
            if w.r >= 5 {
                r.op_scratch[2] = pick(&mut rng, &[0, 1, 1, 2]);
            }
            (r, any_slot(&mut rng))
        })
        .collect()
}

/// The small world with the chain of three and with the chain of four.
fn both() -> [World; 2] {
    [World::small(), World::small().at(5)]
}

// @spec NC-GYM-CARD-ENGINE-OPS-027, NC-GYM-CARD-ENGINE-OPS-067
#[test]
fn no_operator_depends_on_the_epoch() {
    for (w, mut bench) in both().into_iter().flat_map(|w| Bench::all(&w).into_iter().map(move |b| (w, b))) {
        let name = bench.name();
        for (record, slot) in records(&w, 27, 5_000) {
            let reference = bench.call_at(&record, &slot, 0);
            for epoch in [1, 31, u64::MAX] {
                assert_eq!(bench.call_at(&record, &slot, epoch), reference, "{name}, epoch {epoch}");
            }
        }
    }
}

// @spec NC-GYM-CARD-ENGINE-OPS-034, NC-GYM-CARD-ENGINE-OPS-067
#[test]
fn an_operator_that_has_handled_records_answers_as_a_new_one() {
    for w in both() {
        let inputs = records(&w, 34, 3_000);
        for (k, mut used) in Bench::all(&w).into_iter().enumerate() {
            for (record, slot) in &inputs {
                let mut new = Bench::all(&w).into_iter().nth(k).unwrap();
                assert_eq!(used.call(record, slot), new.call(record, slot), "{}", new.name());
                // The same record again, on the same slot: a repeat is recognised from the slot alone.
                assert_eq!(used.call(record, slot), new.call(record, slot), "{}, repeated", new.name());
            }
        }
    }
}

// @spec NC-GYM-CARD-ENGINE-OPS-028, NC-GYM-CARD-ENGINE-OPS-068
#[test]
fn no_operator_changes_a_record_byte_except_the_result_of_its_own_test() {
    for (w, mut bench) in both().into_iter().flat_map(|w| Bench::all(&w).into_iter().map(move |b| (w, b))) {
        let own = match bench.name() {
            "card.network" => Some(49),
            "card.limit" => Some(50),
            _ => None,
        };
        for (record, slot) in records(&w, 28, 20_000) {
            let (before, after) = (bytes(&record), bytes(&bench.call(&record, &slot).record));
            for b in 0..128 {
                assert!(before[b] == after[b] || own == Some(b), "{} changed record byte {b}", bench.name());
            }
        }
    }
}

// @spec NC-GYM-CARD-ENGINE-OPS-033, NC-GYM-CARD-ENGINE-OPS-067, NC-GYM-CARD-ENGINE-OPS-058
#[test]
fn no_operator_panics_on_any_record_and_any_slot() {
    // The worlds differ in where naive id arithmetic overflows. The slot is made up, so the table's size does not matter.
    let worlds = [(1, World::small()), (2, World::deep()), (3, World::wide()), (4, World::new(1, 1, 1, 1, 1, 1))];
    for (seed, w) in worlds.into_iter().flat_map(|(seed, w)| [(seed, w), (seed, w.at(5))]) {
        for mut bench in Bench::all(&w) {
            let name = bench.name();
            for (record, slot) in records(&w, 33 + seed, 50_000) {
                let verdict = bench.call(&record, &slot).verdict;
                let allowed: &[u8] = match name {
                    "card.edge" => &[PASS, REJECT],
                    "card.network" | "card.limit" => &[PASS],
                    _ => &[EMIT, DROP],
                };
                assert!(allowed.contains(&verdict), "{name} returned {verdict}");
            }
        }
    }
}

// @spec NC-GYM-CARD-ENGINE-OPS-033, NC-GYM-CARD-ENGINE-OPS-067
#[test]
fn no_operator_panics_when_every_field_of_a_leg_is_at_an_extreme() {
    for w in [World::wide(), World::wide().at(5)] {
        every_field_at_an_extreme(w);
    }
}

fn every_field_at_an_extreme(w: World) {
    let ids = [0, 1, w.auth(65_535), w.approval(0, 0), w.approval(65_535, 65_531), u32::MAX];
    for mut bench in Bench::all(&w) {
        let name = bench.name();
        for kind in [0, 1, 2, 3, 4, 5, 6, u16::MAX] {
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
                                r.op_scratch[2] = 1;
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
