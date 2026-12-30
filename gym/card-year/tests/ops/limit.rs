// lane: ops
//! Rules version 5 at intake: the request limit of an account (`mid-year-rule-design.md` §3 to §5) in
//! `card.edge`, in `card.limit` (`engine-design.md` §3.5) and `card.issuer` called directly, in the chain of
//! four and in the engine. What a limit test does is written out here from the table of §5.2.

use crate::obligations::records;
use crate::pipeline::{as_dead, as_egress, mixed, run, Shape, PARTITIONS_5, SHAPES};
use crate::support::*;
use nanocrick::WireRecord;
use nc_datagen::SplitMix64;

const WITHIN: u8 = 1;
const REFUSED: u8 = 2;

fn small() -> World {
    World::small().at(5)
}

/// Scratch byte 2 of a record.
fn noted(r: &WireRecord) -> u8 {
    r.op_scratch[2]
}
fn with_scratch(r: &WireRecord, at: usize, value: u8) -> WireRecord {
    let mut r = *r;
    r.op_scratch[at] = value;
    r
}

/// The limit test for request `n` (§5.2): the fields after it and its result.
fn tested(l: Limited, n: u32) -> (Limited, u8) {
    let next = (n + 1) as u16;
    if l.request_limit == 0 {
        (l, WITHIN)
    } else if n < u32::from(l.limit_next) {
        (l, REFUSED)
    } else if l.cycle_requests < l.request_limit {
        (Limited { cycle_requests: l.cycle_requests + 1, limit_next: next, ..l }, WITHIN)
    } else {
        (Limited { limit_next: next, ..l }, REFUSED)
    }
}

/// Noise with fields of a limit that the small world's requests can meet: a third of the slots have no limit, and of the
/// others some are used up and some have a `limit_next` among the request numbers.
fn limited_slot(rng: &mut SplitMix64) -> [u8; 64] {
    let (slot, any) = (any_slot(rng), rng.next() as u16);
    let request_limit = pick(rng, &[0, 0, 0, 1, 2, 3, 40, 65_535, any]);
    let used = if request_limit == 0 { 0 } else { (rng.next() % (u64::from(request_limit) + 1)) as u16 };
    let cycle_requests = pick(rng, &[used, used, request_limit]);
    let limit_next = if request_limit == 0 { 0 } else { below(rng, 42) as u16 };
    Limited { request_limit, cycle_requests, limit_next }.on(&slot)
}

// ---- card.edge ----

// @spec NC-GYM-CARD-RULES-LIMIT-010, NC-GYM-CARD-ENGINE-OPS-007, NC-GYM-CARD-ENGINE-OPS-009
#[test]
fn a_limit_is_accepted_at_every_bound_of_every_field_whatever_the_slot_holds() {
    let w = small();
    let mut b = Bench::edge(&w);
    let mut rng = SplitMix64::new(10);
    for a in 0..5 {
        for limit in [1, 2, 255, 256, 65_534, 65_535] {
            for ts in [w.open_ns(), w.open_ns() + 1, w.end_ns() - 1] {
                let r = edited(&w.limit(a, limit), |r| r.timestamp_ns = ts);
                assert_eq!(b.verdict(&r), PASS, "account {a}, limit {limit}, time {ts}");
                for slot in [Auth::open(1).bytes(), limited_slot(&mut rng), [0xFF; 64]] {
                    assert_eq!(b.call(&r, &slot).verdict, PASS, "account {a}, limit {limit}, time {ts}");
                }
            }
        }
    }
}

// @spec NC-GYM-CARD-RULES-LIMIT-010, NC-GYM-CARD-RULES-LIMIT-011
#[test]
fn the_known_answer_limit_is_accepted_in_the_world_of_the_examples() {
    let w = World::new(2, 21_184, 60, 32, 4, 2).at(5);
    let known = from_hex(&format!("0c0000000000000000a02800e9fe7119 01000000060001a00200000000000000 0000000000000000c9f7d75101000000 {}", "00".repeat(80)));
    assert_eq!(Bench::edge(&w).verdict(&known), PASS);
    let did = Bench::limit(&w).call(&known, &[0; 64]);
    assert_eq!((did.verdict, did.slot), (PASS, Limited { request_limit: 2, ..Limited::default() }.on(&[0; 64])));
}

// @spec NC-GYM-CARD-RULES-LIMIT-008, NC-GYM-CARD-ENGINE-OPS-006
#[test]
fn a_limit_below_1_or_above_65535_is_rejected() {
    let w = small();
    let mut b = Bench::edge(&w);
    for limit in [0, -1, -2, 65_536, 65_537, 99_999_999, 100_000_000, 1 << 32, (1 << 32) + 1, -65_535, i64::MIN, i64::MIN + 1, i64::MAX] {
        assert_eq!(b.verdict(&w.limit(2, limit)), REJECT, "limit {limit}");
    }
}

// @spec NC-GYM-CARD-RULES-LIMIT-007, NC-GYM-CARD-ENGINE-OPS-006
#[test]
fn a_limit_addressed_to_any_slot_that_is_no_auth_slot_is_rejected() {
    for w in [small(), World::wide().at(5), World::new(1, 1, 1, 1, 1, 1).at(5)] {
        let mut b = Bench::edge(&w);
        for slot in (0..w.slot_count().min(300) as u32).chain([w.a, w.a + 1, 2 * w.a, 2 * w.a + 1, w.slot_count() as u32 - 1]) {
            let r = edited(&w.limit(0, 2), |r| r.domain_id = slot);
            let want = if (1..=w.a).contains(&slot) { PASS } else { REJECT };
            assert_eq!(b.verdict(&r), want, "slot {slot} of {}", w.slot_count());
        }
    }
}

// @spec NC-GYM-CARD-RULES-LIMIT-009, NC-GYM-CARD-RULES-LIMIT-005, NC-GYM-CARD-ENGINE-OPS-006
#[test]
fn a_limit_with_any_bit_set_in_its_payload_is_rejected() {
    let w = small();
    let mut b = Bench::edge(&w);
    for at in 0..64 {
        for bit in 0..8 {
            let r = edited(&w.limit(2, 2), |r| r.payload[at] = 1 << bit);
            assert_eq!(b.verdict(&r), REJECT, "record byte {} bit {bit}", 64 + at);
        }
    }
    // Also with the payload of a leg or of a payment, which names the same account.
    for other in [w.leg(AUTH_DECIDE, 2, 7, 2), w.payment(2, 0, 2)] {
        assert_eq!(b.verdict(&edited(&w.limit(2, 2), |r| r.payload = other.payload)), REJECT);
    }
}

// @spec NC-GYM-CARD-RULES-LIMIT-010, NC-GYM-CARD-ENGINE-OPS-006, NC-GYM-CARD-RULES-WIRE-068, NC-GYM-CARD-RULES-WIRE-069, NC-GYM-CARD-RULES-WIRE-074
#[test]
fn a_limit_out_of_the_range_of_time_without_a_crc_or_with_a_secondary_value_is_rejected() {
    let w = small();
    let mut b = Bench::edge(&w);
    let good = w.limit(2, 2);
    for ts in [0, 1, w.open_ns() - 1, w.end_ns(), w.end_ns() + 1, 1 << 63, u64::MAX] {
        assert_eq!(b.verdict(&edited(&good, |r| r.timestamp_ns = ts)), REJECT, "time {ts}");
    }
    for bit in 0..64 {
        assert_eq!(b.verdict(&edited(&good, |r| r.secondary_value = 1 << bit)), REJECT, "secondary_value bit {bit}");
    }
    for crc in [good.record_crc32, 0, u32::MAX] {
        let mut r = good;
        (r.record_flags, r.record_crc32) = (0, crc);
        assert_eq!(b.verdict(&r), REJECT, "without CRC_PRESENT, CRC field {crc:#x}");
    }
}

// @spec NC-GYM-CARD-RULES-LIMIT-006, NC-GYM-CARD-ENGINE-OPS-006
#[test]
fn at_version_5_every_category_code_but_1_to_6_is_rejected() {
    let w = small();
    let mut b = Bench::edge(&w);
    for base in KINDS_5 {
        let good = w.record(base, 2, 7, 12_345);
        assert_eq!(b.verdict(&good), PASS, "kind {base}");
        for code in (0..=u16::MAX).filter(|c| !KINDS_5.contains(c)) {
            assert_eq!(b.verdict(&edited(&good, |r| r.category_code = code)), REJECT, "kind {base} as category_code {code}");
        }
    }
}

// @spec NC-GYM-CARD-ENGINE-OPS-075, NC-GYM-CARD-RULES-WIRE-070, NC-GYM-CARD-RULES-WIRE-129
#[test]
fn below_version_5_category_code_6_is_rejected_whatever_the_rest_of_the_record_holds() {
    for v in 1..=4 {
        let w = World::small().at(v);
        let mut b = Bench::edge(&w);
        let mut rng = SplitMix64::new(75);
        for a in 0..5 {
            for limit in [1, 2, 65_535] {
                assert_eq!(b.verdict(&w.limit(a, limit)), REJECT, "version {v}, account {a}, limit {limit}");
            }
        }
        for kind in KINDS_5 {
            assert_eq!(b.verdict(&edited(&w.record(kind, 2, 7, 2), |r| r.category_code = 6)), REJECT, "version {v}, the fields of kind {kind}");
        }
        for _ in 0..20_000 {
            assert_eq!(b.verdict(&edited(&w.any_record(&mut rng), |r| r.category_code = 6)), REJECT, "version {v}");
        }
    }
}

/// Every bound of the other kinds lies where it lies at version 4: the greatest amount is not the greatest limit.
// @spec NC-GYM-CARD-ENGINE-OPS-077, NC-GYM-CARD-ENGINE-OPS-071
#[test]
fn card_edge_and_card_network_treat_every_other_category_code_at_version_5_as_at_version_4() {
    let (four, five) = (World::small().at(4), small());
    let (mut edges, mut networks) = ([Bench::edge(&four), Bench::edge(&five)], [Bench::network(&four), Bench::network(&five)]);
    let mut verdicts = [0u32; 4];
    let mut same = |r: &WireRecord, slot: &[u8; 64]| {
        let [at_4, at_5] = &mut edges;
        let did = at_4.call(r, slot);
        assert_eq!(at_5.call(r, slot), did, "card.edge, category_code {}", r.category_code);
        verdicts[usize::from(did.verdict)] += 1;
        let [at_4, at_5] = &mut networks;
        assert_eq!(at_5.call(r, slot), at_4.call(r, slot), "card.network, category_code {}", r.category_code);
    };
    for w in [&four, &five] {
        for (r, slot) in records(w, 77, 40_000) {
            if r.category_code != LIMIT_SET {
                same(&r, &slot);
            }
        }
    }
    for kind in KINDS_2 {
        for amount in [i64::MIN, 0, 1, 65_535, 65_536, 99_999_999, 100_000_000] {
            same(&four.record(kind, 2, 7, amount), &[0; 64]);
        }
        for code in (0..=u16::MAX).filter(|c| *c != LIMIT_SET) {
            same(&edited(&four.record(kind, 2, 7, 100), |r| r.category_code = code), &[0; 64]);
        }
    }
    assert!(verdicts[usize::from(PASS)] > 1_000 && verdicts[usize::from(REJECT)] > 1_000, "{verdicts:?}");
}

// @spec NC-GYM-CARD-ENGINE-OPS-071
#[test]
fn card_network_notes_nothing_and_writes_nothing_for_a_limit() {
    let w = small();
    let mut b = Bench::network(&w);
    let mut rng = SplitMix64::new(71);
    for _ in 0..5_000 {
        let r = with_scratch(&edited(&w.any_record(&mut rng), |r| r.category_code = 6), 1, pick(&mut rng, &[0, 1, 2, 255]));
        let slot = any_slot(&mut rng);
        let did = b.call(&r, &slot);
        assert_eq!((did.verdict, did.slot, bytes(&did.record)), (PASS, slot, bytes(&r)));
    }
}

// ---- card.limit ----

// @spec NC-GYM-CARD-ENGINE-OPS-059, NC-GYM-CARD-ENGINE-OPS-058, NC-GYM-CARD-ENGINE-OPS-062, NC-GYM-CARD-RULES-LIMIT-016, NC-GYM-CARD-RULES-LIMIT-017, NC-GYM-CARD-RULES-LIMIT-018
#[test]
fn the_first_limit_of_an_account_is_set_and_a_later_one_changes_nothing() {
    let w = small();
    let mut b = Bench::limit(&w);
    let mut rng = SplitMix64::new(59);
    for value in [1u16, 2, 255, 256, 65_534, 65_535] {
        for _ in 0..200 {
            let noise = any_slot(&mut rng);
            let r = with_scratch(&w.limit(below(&mut rng, 5), i64::from(value)), 2, pick(&mut rng, &[0, 1, 2, 255]));
            // Also over a count and a `limit_next` that no stream leaves beside a limit of 0.
            let none = Limited { request_limit: 0, ..Limited::read(&noise) }.on(&noise);
            let did = b.call(&r, &none);
            assert_eq!((did.verdict, bytes(&did.record)), (PASS, bytes(&r)));
            assert_eq!(did.slot, Limited { request_limit: value, ..Limited::read(&noise) }.on(&noise), "limit {value}");
            for limited in [did.slot, Limited { request_limit: 1, ..Limited::read(&noise) }.on(&noise), Limited { request_limit: 65_535, ..Limited::read(&noise) }.on(&noise)] {
                let did = b.call(&r, &limited);
                assert_eq!((did.verdict, did.slot, bytes(&did.record)), (PASS, limited, bytes(&r)), "limit {value} on a limited account");
            }
        }
    }
}

/// Every small state of the fields with every small request number, and the ends of the fields.
// @spec NC-GYM-CARD-ENGINE-OPS-060, NC-GYM-CARD-ENGINE-OPS-061, NC-GYM-CARD-ENGINE-OPS-058, NC-GYM-CARD-ENGINE-OPS-067, NC-GYM-CARD-ENGINE-OPS-037, NC-GYM-CARD-RULES-LIMIT-020, NC-GYM-CARD-RULES-LIMIT-021, NC-GYM-CARD-RULES-LIMIT-022, NC-GYM-CARD-RULES-LIMIT-023, NC-GYM-CARD-RULES-LIMIT-024
#[test]
fn a_request_is_tested_against_the_limit_by_the_first_row_of_the_table_that_applies() {
    let ends = [0u16, 1, 2, 254, 255, 256, 257, 32_767, 32_768, 65_533, 65_534, 65_535];
    let small_states = (0..4u16).flat_map(|l| (0..6u16).flat_map(move |c| (0..7u16).map(move |x| (l, c, x))));
    let extreme = ends.into_iter().flat_map(|l| ends.into_iter().flat_map(move |c| ends.into_iter().map(move |x| (l, c, x))));
    let w = World::deep().at(5);
    let mut b = Bench::limit(&w);
    let mut rng = SplitMix64::new(60);
    let mut results = [[0u32; 2]; 2];
    for (request_limit, cycle_requests, limit_next) in small_states.chain(extreme) {
        let before = Limited { request_limit, cycle_requests, limit_next };
        for n in (0..8).chain([254, 255, 256, 257, 32_767, 32_768, 65_533, 65_534]) {
            let noise = any_slot(&mut rng);
            let (after, result) = tested(before, n);
            let did = b.call(&w.leg(AUTH_DECIDE, 0, n, 1), &before.on(&noise));
            assert_eq!((did.verdict, noted(&did.record), Limited::read(&did.slot)), (PASS, result, after), "request {n} on {before:?}");
            assert_eq!(did.slot, after.on(&noise), "request {n} on {before:?}");
            results[usize::from(result == WITHIN)][usize::from(after != before)] += 1;
        }
    }
    assert!(results.iter().flatten().all(|&n| n > 100), "every row of the table: {results:?}");
}

/// The scratch byte is written and not added to; the record byte the issuer reads next to it stays the network's.
// @spec NC-GYM-CARD-ENGINE-OPS-061, NC-GYM-CARD-ENGINE-OPS-068
#[test]
fn the_result_replaces_what_scratch_byte_2_held_and_no_other_record_byte_changes() {
    let w = small();
    let mut b = Bench::limit(&w);
    for old in 0..=255u8 {
        for (l, result) in [(Limited::default(), WITHIN), (Limited { request_limit: 1, ..Limited::default() }, WITHIN), (Limited { request_limit: 1, cycle_requests: 1, limit_next: 0 }, REFUSED)] {
            let mut r = w.leg(AUTH_DECIDE, 2, 7, 100);
            r.op_scratch = [old; 16];
            let did = b.call(&r, &l.on(&[0; 64]));
            assert_eq!(bytes(&did.record), bytes(&with_scratch(&r, 2, result)), "{l:?}, scratch {old}");
        }
    }
}

// @spec NC-GYM-CARD-ENGINE-OPS-062, NC-GYM-CARD-ENGINE-OPS-063, NC-GYM-CARD-ENGINE-OPS-058
#[test]
fn a_record_of_any_other_category_code_leaves_slot_and_scratch_as_they_are() {
    let w = small();
    let mut b = Bench::limit(&w);
    let mut rng = SplitMix64::new(63);
    for code in (0..=u16::MAX).filter(|c| ![AUTH_DECIDE, LIMIT_SET].contains(c)) {
        for base in [w.leg(AUTH_DECIDE, 2, 7, 100), w.limit(2, 2)] {
            let mut r = edited(&base, |r| r.category_code = code);
            r.op_scratch[2] = pick(&mut rng, &[0, 1, 2, 255]);
            for limit in [Limited::default(), Limited { request_limit: 3, cycle_requests: 1, limit_next: 2 }] {
                let slot = limit.on(&any_slot(&mut rng));
                let did = b.call(&r, &slot);
                assert_eq!((did.verdict, did.slot, bytes(&did.record)), (PASS, slot, bytes(&r)), "category_code {code}");
            }
        }
    }
}

/// The engine's ownership check cannot see this: the operator's mask holds for a slot of every kind.
// @spec NC-GYM-CARD-ENGINE-OPS-064, NC-GYM-CARD-RULES-LIMIT-015
#[test]
fn on_a_slot_that_is_no_auth_slot_card_limit_changes_nothing_whatever_the_record() {
    let mut rng = SplitMix64::new(64);
    for w in [small(), World::wide().at(5), World::deep().at(5), World::new(1, 1, 1, 1, 1, 1).at(5)] {
        let mut b = Bench::limit(&w);
        let mut on_auth = 0;
        for domain in (0..w.slot_count().min(400) as u32).chain([w.ledger(0), w.ledger(w.a - 1), w.approval(0, 0), w.slot_count() as u32 - 1, u32::MAX]) {
            for kind in KINDS_5 {
                let r = edited(&w.record(kind, w.a - 1, w.n - 1, 2), |r| r.domain_id = domain);
                for slot in [[0; 64], Limited { request_limit: 7, ..Limited::default() }.on(&any_slot(&mut rng)), limited_slot(&mut rng)] {
                    let did = b.call(&r, &slot);
                    if (1..=w.a).contains(&domain) {
                        on_auth += u32::from(did.slot != slot);
                    } else {
                        assert_eq!((did.verdict, did.slot), (PASS, slot), "slot {domain}, category_code {kind}");
                    }
                }
            }
        }
        assert!(on_auth > 1, "the same records change AUTH slots");
    }
}

// @spec NC-GYM-CARD-ENGINE-OPS-065, NC-GYM-CARD-RULES-LIMIT-025
#[test]
fn the_limit_test_reads_the_request_number_and_bytes_40_to_45_and_nothing_else() {
    let w = small();
    let mut b = Bench::limit(&w);
    let mut rng = SplitMix64::new(65);
    for _ in 0..20_000 {
        let (a, n) = (below(&mut rng, 5), below(&mut rng, 40));
        let limit = Limited::read(&limited_slot(&mut rng));
        let first = b.call(&w.leg(AUTH_DECIDE, a, n, 1), &limit.on(&[0; 64]));
        // Another amount, merchant, category, issuer, time and message number, and another slot around the fields.
        let other = edited(&w.leg(AUTH_DECIDE, a, n, 1 + i64::from(below(&mut rng, 99_999_999))), |r| {
            r.payload[8..16].copy_from_slice(&rng.next().to_le_bytes());
            (r.sequence_id, r.timestamp_ns) = (rng.next(), rng.next());
        });
        let other = with_scratch(&other, 1, pick(&mut rng, &[0, 1, 2]));
        // Bytes 46 and 47 as well.
        let slot = limit.on(&any_slot(&mut rng));
        let second = b.call(&other, &slot);
        assert_eq!((noted(&second.record), Limited::read(&second.slot)), (noted(&first.record), Limited::read(&first.slot)), "request {n} on {limit:?}");
        assert_eq!(second.slot, Limited::read(&first.slot).on(&slot), "request {n} on {limit:?}");
    }
}

// @spec NC-GYM-CARD-ENGINE-OPS-066, NC-GYM-CARD-ENGINE-OPS-067, NC-GYM-CARD-ENGINE-OPS-030
#[test]
fn request_number_65535_on_a_direct_call_wraps_limit_next_to_0_without_a_panic() {
    let w = World::deep().at(5);
    let mut b = Bench::limit(&w);
    let mut rng = SplitMix64::new(66);
    // One above the last request of the account: the id after its block.
    let leg = w.leg(AUTH_DECIDE, 0, 65_535, 1);
    for limit_next in [0, 1, 65_534, 65_535] {
        for (request_limit, cycle_requests, count, result) in [(1, 0, 1, WITHIN), (65_535, 65_534, 65_535, WITHIN), (1, 1, 1, REFUSED), (65_535, 65_535, 65_535, REFUSED)] {
            let noise = any_slot(&mut rng);
            let did = b.call(&leg, &Limited { request_limit, cycle_requests, limit_next }.on(&noise));
            assert_eq!((did.verdict, noted(&did.record)), (PASS, result));
            assert_eq!(did.slot, Limited { request_limit, cycle_requests: count, limit_next: 0 }.on(&noise));
        }
    }
}

/// A leg that names no request number of 16 bits, which `card.edge` rejects, uses nothing up, and a limited account does not
/// have it within its limit.
// @spec NC-GYM-CARD-ENGINE-OPS-061, NC-GYM-CARD-ENGINE-OPS-067, NC-GYM-CARD-ENGINE-OPS-033
#[test]
fn a_leg_that_names_no_request_of_the_account_changes_no_field_of_the_limit() {
    let wide = World::wide().at(5);
    let far = [0, 1, wide.approval(4, 0) - 1, wide.approval(4, 0) + 65_536, wide.approval(wide.a - 1, wide.n - 1), u32::MAX];
    // Here the first approval of the last account is a slot so near to 2^32 that a difference in 32 bits would be a small number.
    let full = World::new(1_073_741_823, 21_184, 31, 1, 1, 1).at(5);
    assert_eq!(full.approval(full.a - 1, 0), u32::MAX - 3);
    let near = [0, 1, 1_000];
    for (w, a, approval_slot) in far.map(|slot| (wide, 4, slot)).into_iter().chain(near.map(|slot| (full, full.a - 1, slot))) {
        let mut b = Bench::limit(&w);
        let leg = edited(&w.leg(AUTH_DECIDE, a, 0, 1), |r| set_u32(r, 4, approval_slot));
        for (l, result) in [(Limited::default(), WITHIN), (Limited { request_limit: 5, cycle_requests: 1, limit_next: 0 }, REFUSED)] {
            let did = b.call(&leg, &l.on(&[0; 64]));
            assert_eq!((did.verdict, noted(&did.record), did.slot), (PASS, result, l.on(&[0; 64])), "approval_slot {approval_slot}");
        }
    }
}

// ---- card.issuer ----

/// The credit decision of version 5 on an open or a closed account, by the four tests in their order (§5.3).
fn code(route: u8, status: u8, limit: u8, amount: i64, left: i64) -> u64 {
    if route != 1 {
        4
    } else if status != 1 {
        3
    } else if limit != 1 {
        5
    } else if amount > left {
        2
    } else {
        1
    }
}

// @spec NC-GYM-CARD-ENGINE-OPS-069, NC-GYM-CARD-ENGINE-OPS-070, NC-GYM-CARD-ENGINE-OPS-018, NC-GYM-CARD-RULES-LIMIT-028, NC-GYM-CARD-RULES-LIMIT-029, NC-GYM-CARD-RULES-LIMIT-030, NC-GYM-CARD-RULES-LIMIT-031, NC-GYM-CARD-RULES-LIMIT-032, NC-GYM-CARD-RULES-LIMIT-033, NC-GYM-CARD-RULES-LIMIT-034
#[test]
fn the_issuer_tests_route_account_limit_and_amount_in_this_order() {
    let w = small();
    let mut b = Bench::issuer(&w);
    let mut seen = [0u32; 6];
    for route in [0u8, 1, 2, 3, 255] {
        for limit in 0..=255u8 {
            for status in [0u8, 1, 2, 255] {
                for (amount, open_to_buy, holds_window) in [(1i64, 1i64, 0u32), (2, 1, 0), (500, 1_000, 500), (501, 1_000, 500), (1, 0, 0), (1, -5, 0)] {
                    let auth = Auth { status, open_to_buy, holds_window, window_next: 7, window_base: 5, decision_log: 0x21, ..Auth::open(1_000) };
                    let r = with_scratch(&with_scratch(&w.leg(AUTH_DECIDE, 2, 7, amount), 1, route), 2, limit);
                    let did = b.call(&r, &auth.bytes());
                    let want = code(route, status, limit, amount, open_to_buy - i64::from(holds_window));
                    let holds = if want == 1 { holds_window + amount as u32 } else { holds_window };
                    let after = Auth { window_next: 8, decision_log: 0x21 | want << 8, holds_window: holds, ..auth };
                    assert_eq!(Auth::read(&did.slot), after, "route {route}, limit {limit}, status {status}, {amount} of {open_to_buy}");
                    assert_eq!((did.verdict, did.slot), (if want == 1 { EMIT } else { DROP }, after.bytes()));
                    seen[want as usize] += 1;
                }
            }
        }
    }
    assert!(seen[1..].iter().all(|&n| n > 0), "every code: {seen:?}");
}

// @spec NC-GYM-CARD-ENGINE-OPS-076
#[test]
fn below_version_5_the_issuer_does_not_look_at_scratch_byte_2() {
    let mut approved = 0;
    for v in 1..=4 {
        let w = World::small().at(v);
        let mut b = Bench::issuer(&w);
        let open = (0..40).map(|n| (with_scratch(&w.leg(AUTH_DECIDE, 1, n, 100), 1, 1), Auth::open(50_000).bytes()));
        for (r, slot) in records(&w, 76, 5_000).into_iter().chain(open) {
            let want = b.call(&r, &slot);
            approved += u32::from(want.verdict == EMIT);
            for other in [1, 2, 3, 255] {
                let did = b.call(&with_scratch(&r, 2, other), &slot);
                assert_eq!((did.verdict, did.slot), (want.verdict, want.slot), "version {v}, scratch {other}, category_code {}", r.category_code);
            }
        }
    }
    assert!(approved >= 4 * 16);
}

// @spec NC-GYM-CARD-ENGINE-OPS-072, NC-GYM-CARD-ENGINE-OPS-073, NC-GYM-CARD-ENGINE-OPS-035, NC-GYM-CARD-ENGINE-OPS-036, NC-GYM-CARD-RULES-LIMIT-019
#[test]
fn the_issuer_drops_a_limit_and_every_unknown_kind_and_changes_no_slot_byte() {
    let w = small();
    let mut b = Bench::issuer(&w);
    let mut rng = SplitMix64::new(72);
    let inputs = KINDS_5.into_iter().flat_map(|kind| [6].into_iter().chain(7..=u16::MAX).chain([0]).map(move |code| (kind, code)));
    for (kind, code) in inputs {
        let mut r = edited(&w.record(kind, 2, 7, 100), |r| r.category_code = code);
        (r.op_scratch[1], r.op_scratch[2]) = (1, 1);
        let slots = if code == 6 { vec![[0; 64], Auth::open(50_000).bytes(), any_slot(&mut rng), limited_slot(&mut rng)] } else { vec![Auth::open(50_000).bytes()] };
        for slot in slots {
            let did = b.call(&r, &slot);
            assert_eq!((did.verdict, did.slot), (DROP, slot), "category_code {code} with the fields of kind {kind}");
        }
    }
    for _ in 0..5_000 {
        let mut r = edited(&w.any_record(&mut rng), |r| r.category_code = 6);
        (r.op_scratch[1], r.op_scratch[2]) = (1, 1);
        let slot = any_slot(&mut rng);
        let did = b.call(&r, &slot);
        assert_eq!((did.verdict, did.slot), (DROP, slot));
    }
}

// ---- the chain ----

/// What an accepted `AUTH_DECIDE` leaves of its slot, by §5: the limit test, then the cases of `rules-design.md` §5.2 with
/// the credit decision of §5.3. Also the code it was given, if any.
fn decided(w: &World, r: &WireRecord, n: u32, slot: &[u8; 64]) -> ([u8; 64], Option<u64>) {
    let (limit, result) = tested(Limited::read(slot), n);
    let mut auth = Auth::read(slot);
    let issuer = u16::from_le_bytes([r.payload[14], r.payload[15]]);
    let i = i64::from(n) - i64::from(auth.window_base);
    let mut given = None;
    if i >= 16 || i >= 0 && auth.decision_log >> (4 * i) & 0xF == 0 {
        auth.window_next = auth.window_next.max(n as u16 + 1);
        if i < 16 {
            let route = if issuer == w.issuer(r.domain_id - 1) { 1 } else { 2 };
            let left = i128::from(auth.open_to_buy) - i128::from(auth.holds_window);
            let code = code(route, auth.status, result, i64::from(i128::from(r.primary_value) > left), 0);
            auth.decision_log |= code << (4 * i);
            if code == 1 {
                auth.holds_window = auth.holds_window.wrapping_add(r.primary_value as u32);
            }
            given = Some(code);
        }
    }
    let mut after = limit.on(slot);
    after[..6].copy_from_slice(&auth.bytes()[..6]);
    after[8..32].copy_from_slice(&auth.bytes()[8..32]);
    (after, given)
}

// @spec NC-GYM-CARD-RULES-LIMIT-020, NC-GYM-CARD-RULES-LIMIT-026, NC-GYM-CARD-RULES-LIMIT-028, NC-GYM-CARD-RULES-LIMIT-029, NC-GYM-CARD-RULES-LIMIT-030, NC-GYM-CARD-RULES-LIMIT-031, NC-GYM-CARD-RULES-LIMIT-032, NC-GYM-CARD-RULES-LIMIT-033, NC-GYM-CARD-RULES-LIMIT-034, NC-GYM-CARD-RULES-LIMIT-035, NC-GYM-CARD-RULES-LIMIT-036, NC-GYM-CARD-ENGINE-OPS-069
#[test]
fn a_decision_leg_leaves_the_slot_and_the_output_of_the_text_on_any_slot() {
    let mut rig = Rig::new(small());
    let w = rig.world;
    let mut rng = SplitMix64::new(20);
    // By code, 0 for none: how often, and how often with a request counted.
    let mut seen = [[0u32; 2]; 6];
    for _ in 0..200_000 {
        let (a, n) = (below(&mut rng, 5), below(&mut rng, 40));
        let mut slot = limited_slot(&mut rng);
        if rng.next() % 4 != 0 {
            // An account with money, and the request somewhere in or beyond its window.
            let base = n.saturating_sub(below(&mut rng, 20)) as u16;
            let log = rng.next() & rng.next() & rng.next();
            let auth = Auth { status: pick(&mut rng, &[0, 1, 1, 1]), window_base: base, window_next: base, decision_log: log, open_to_buy: i64::from(below(&mut rng, 3_000)), ..Auth::open(9_000) };
            slot[..32].copy_from_slice(&auth.bytes()[..32]);
        }
        let mut r = w.leg(AUTH_DECIDE, a, n, 1 + i64::from(below(&mut rng, 2_000)));
        if rng.next() % 8 == 0 {
            r = edited(&r, |r| set_u16(r, 14, below(&mut rng, 5) as u16));
        }
        rig.table.write_slot(w.auth(a), &slot);
        let fate = rig.apply(&r);
        let (after, given) = decided(&w, &r, n, &slot);
        assert_eq!(rig.table.read_slot(w.auth(a)), after, "request {n}, {:?}, {:?}", Limited::read(&slot), Auth::read(&slot));
        assert_eq!(fate, if given == Some(1) { Fate::Emitted } else { Fate::Dropped });
        seen[given.unwrap_or(0) as usize][usize::from(slot[42..44] != after[42..44])] += 1;
    }
    for (code, [untouched, counted]) in seen.into_iter().enumerate() {
        assert!(untouched > 100 && (counted > 100 || code == 5), "code {code}: {untouched} not counted, {counted} counted");
    }
    assert_eq!(seen[5][1], 0, "a request that is counted is within the limit");
}

/// Each leg offered again and again finds its log entry taken or its window closed, and the limit used up by it once.
// @spec NC-GYM-CARD-RULES-LIMIT-022, NC-GYM-CARD-RULES-LIMIT-027, NC-GYM-CARD-RULES-LIMIT-035
#[test]
fn a_repeated_leg_counts_once_after_the_limit_was_set_and_in_ascending_order_each_number_does() {
    // The numbers offered before the limit of 3, those offered after it, and the fields then.
    for (before, after, count, next) in [
        (&[0u32][..], &[0u32, 0, 0][..], 1, 1),
        (&[0, 1, 2, 3], &[1, 2, 3], 3, 4),
        (&[0, 1, 2, 3], &[3, 2, 1], 1, 4),
        (&[0, 1, 2, 3], &[0, 1, 2, 3, 4], 3, 5),
        (&[], &[3, 3], 1, 4),
        (&[5], &[20, 5, 21], 2, 22),
    ] {
        let mut rig = Rig::new(small());
        let w = rig.world;
        rig.apply(&w.opening(1, 1_000_000, 15));
        for &n in before {
            assert_eq!(rig.apply(&w.leg(AUTH_DECIDE, 1, n, 10)), Fate::Emitted);
        }
        assert_eq!(Limited::read(&rig.table.read_slot(w.auth(1))), Limited::default(), "nothing is counted before the limit");
        assert_eq!(rig.apply(&w.limit(1, 3)), Fate::Dropped);
        for &n in after {
            rig.apply(&w.leg(AUTH_DECIDE, 1, n, 10));
        }
        assert_eq!(Limited::read(&rig.table.read_slot(w.auth(1))), Limited { request_limit: 3, cycle_requests: count, limit_next: next }, "{before:?}, then {after:?}");
    }
}

// @spec NC-GYM-CARD-RULES-LIMIT-014, NC-GYM-CARD-RULES-LIMIT-015, NC-GYM-CARD-RULES-LIMIT-017, NC-GYM-CARD-RULES-LIMIT-037, NC-GYM-CARD-RULES-WIRE-114, NC-GYM-CARD-ENGINE-OPS-064
#[test]
fn no_data_record_at_version_5_changes_a_byte_that_the_rules_do_not_name_for_its_kind() {
    let named = |ranges: &[(u32, u32)]| ranges.iter().flat_map(|&(first, last)| first..=last).fold(0u64, |bits, b| bits | 1 << b);
    let allowed = [
        named(&[(0, 1), (8, 15), (24, 27)]),
        named(&[(4, 5), (16, 23), (28, 31), (42, 45)]),
        named(&[(0, 0), (2, 15)]),
        named(&[(0, 0), (16, 23)]),
        named(&[(32, 39)]),
        named(&[(40, 41)]),
    ];
    let mut rng = SplitMix64::new(37);
    let mut rig = Rig::new(small());
    let w = rig.world;
    let mut changes = [0u64; 6];
    for round in 0..60_000u32 {
        // The slots are filled again now and then, so that limits are set and used up all along.
        if round % 1_000 == 0 {
            for slot in 0..w.slot_count() as u32 {
                rig.table.write_slot(slot, &if slot % 2 == 0 { any_slot(&mut rng) } else { limited_slot(&mut rng) });
            }
        }
        let r = w.any_record(&mut rng);
        // `slots_around` checks that no slot but the addressed one changes.
        let (fate, before, after) = rig.slots_around(&r);
        let changed = (0..64).filter(|&b| before[b] != after[b]).fold(0u64, |bits, b| bits | 1 << b);
        if fate == Fate::Rejected {
            assert_eq!(changed, 0);
        } else {
            let k = usize::from(r.category_code) - 1;
            assert_eq!(changed & !allowed[k], 0, "kind {} changed {changed:#x}", r.category_code);
            changes[k] |= changed;
        }
    }
    // Every named byte does change; the high byte of a field may not have.
    for (k, changed) in changes.into_iter().enumerate() {
        assert!(changed != 0 && (k != 1 || changed >> 42 & 0b101 == 0b101) && (k != 5 || changed == allowed[5]), "kind {}: {changed:#x}", k + 1);
    }
}

// @spec NC-GYM-CARD-RULES-LIMIT-008, NC-GYM-CARD-RULES-LIMIT-010, NC-GYM-CARD-RULES-LIMIT-018
#[test]
fn a_limit_is_accepted_for_an_account_that_is_not_open_or_already_limited_and_a_refused_one_sets_none() {
    let mut rig = Rig::new(small());
    let w = rig.world;
    for bad in [w.limit(3, 0), w.limit(3, 65_536), edited(&w.limit(3, 2), |r| r.payload[63] = 1)] {
        assert_eq!(rig.apply(&bad), Fate::Rejected);
        assert_eq!(rig.table.read_slot(w.auth(3)), [0; 64]);
    }
    for value in [9, 9, 1, 65_535] {
        assert_eq!(rig.apply(&w.limit(3, value)), Fate::Dropped);
        assert_eq!(rig.table.read_slot(w.auth(3)), Limited { request_limit: 9, ..Limited::default() }.on(&[0; 64]));
    }
}

// ---- in the engine ----

/// One window of account 0 with a limit of 2, records that are refused, and account 1 without a limit.
// @spec NC-GYM-CARD-ENGINE-OPS-056, NC-GYM-CARD-ENGINE-RUN-210, NC-GYM-CARD-RULES-LIMIT-019, NC-GYM-CARD-RULES-LIMIT-034, NC-GYM-CARD-RULES-LIMIT-006, NC-GYM-CARD-RULES-LIMIT-007, NC-GYM-CARD-RULES-LIMIT-008, NC-GYM-CARD-RULES-LIMIT-009
#[test]
fn in_the_engine_a_limit_reaches_its_slot_or_the_dead_letters_in_every_partition_of_four() {
    let w = small();
    let refused = [
        w.limit(0, 0),
        w.limit(0, 65_536),
        edited(&w.limit(0, 1), |r| r.domain_id = w.ledger(0)),
        edited(&w.limit(0, 1), |r| r.payload[0] = 1),
        edited(&w.limit(0, 1), |r| r.category_code = 7),
    ];
    let request = |n| w.leg(AUTH_DECIDE, 0, n, 100);
    let mut stream = vec![w.opening(0, 50_000, 15), w.opening(1, 50_000, 15)];
    stream.extend(refused);
    stream.extend([w.limit(0, 2), w.limit(0, 9), request(0), request(0), request(1), request(2), w.leg(AUTH_DECIDE, 1, 0, 100), w.limit(3, 7)]);
    for (k, r) in stream.iter_mut().enumerate() {
        *r = edited(r, |r| r.sequence_id = k as u64 + 1);
    }
    let dead: Vec<_> = stream[2..7].iter().map(|r| as_dead(r, 0, 11)).collect();
    let egress = [stream[9], stream[11], stream[13]].map(|r| as_egress(&r));
    let mut table = vec![0u8; w.slot_count() as usize * 64];
    for (a, slot) in [
        (0, Limited { request_limit: 2, cycle_requests: 2, limit_next: 3 }.on(&Auth { window_next: 3, decision_log: 0x511, holds_window: 200, ..Auth::open(50_000) }.bytes())),
        (1, Auth { window_next: 1, decision_log: 1, holds_window: 100, ..Auth::open(50_000) }.bytes()),
        (3, Limited { request_limit: 7, ..Limited::default() }.on(&[0; 64])),
    ] {
        table[w.auth(a) as usize * 64..][..64].copy_from_slice(&slot);
    }
    for (i, partition) in PARTITIONS_5.into_iter().enumerate() {
        for (batch, ring, verify) in [(4_096, 1_024, false), (1, 1, true), (3, 2, false)] {
            let shape = Shape { partition, batch, ring, verify };
            let ran = run(&format!("limit-{i}-{batch}"), &w, &stream, shape);
            assert_eq!(ran.egress, egress, "{shape:?}");
            assert_eq!(ran.dead, dead, "{shape:?}");
            assert!(ran.table[..table.len()] == table[..], "{shape:?}: the table differs");
        }
    }
}

// @spec NC-GYM-CARD-ENGINE-OPS-032, NC-GYM-CARD-ENGINE-OPS-057, NC-GYM-CARD-ENGINE-RUN-210
#[test]
fn at_version_5_ownership_verification_reports_nothing_and_every_partition_leaves_the_same() {
    let w = small();
    for seed in 0..3 {
        let stream = mixed(&w, seed, 5_000);
        let whole = run(&format!("verify-limit-{seed}"), &w, &stream, Shape { partition: &[4], batch: 64, ring: 16, verify: true });
        assert!(!whole.egress.is_empty() && !whole.dead.is_empty(), "the stream reaches both outputs");
        let limited = (0..5).filter(|&a| whole.table[w.auth(a) as usize * 64 + 40..][..6].iter().filter(|b| **b != 0).count() >= 3).count();
        assert!(limited >= 3, "{limited} accounts have a limit, a count and a next number");
        for (i, partition) in PARTITIONS_5.into_iter().enumerate() {
            let ran = run(&format!("verify-limit-{seed}-{i}"), &w, &stream, Shape { partition, batch: 64, ring: 16, verify: true });
            assert!(ran.egress == whole.egress && ran.dead == whole.dead && ran.table == whole.table, "{partition:?}");
        }
    }
}

/// A limit that is a dead letter at version 4 changes nothing there, and without one version 5 does what version 4 does.
// @spec NC-GYM-CARD-RULES-LIMIT-002, NC-GYM-CARD-ENGINE-OPS-001, NC-GYM-CARD-ENGINE-OPS-075
#[test]
fn a_stream_without_an_accepted_limit_leaves_at_version_5_what_it_leaves_at_version_4() {
    let (four, five) = (World::small().at(4), small());
    for seed in 0..3 {
        let bad = [five.limit(0, 0), five.limit(6, 1), edited(&five.limit(1, 1), |r| r.payload[9] = 9)];
        let mut stream = mixed(&four, 200 + seed, 4_000);
        for (i, r) in bad.into_iter().enumerate() {
            stream.insert(500 * (i + 1), r);
        }
        let want = run(&format!("without-4-{seed}"), &four, &stream, SHAPES[0]);
        let got = run(&format!("without-5-{seed}"), &five, &stream, Shape { partition: &[1, 1, 1, 1], ..SHAPES[0] });
        assert!(got.egress == want.egress && got.dead == want.dead && got.table == want.table, "seed {seed}");
        assert!(want.dead.iter().filter(|r| r.category_code == LIMIT_SET).count() >= 3);
        // The same stream with good ones: at version 4 each is a dead letter and no other output changes.
        let mut limited = stream.clone();
        limited.insert(10, five.limit(2, 1));
        let more = run(&format!("without-4-more-{seed}"), &four, &limited, SHAPES[0]);
        assert!(more.egress == want.egress && more.table == want.table && more.dead.len() == want.dead.len() + 1, "seed {seed}");
        assert!(run(&format!("without-5-more-{seed}"), &five, &limited, Shape { partition: &[4], ..SHAPES[0] }).egress != want.egress, "a limit of 1 shows");
    }
}
