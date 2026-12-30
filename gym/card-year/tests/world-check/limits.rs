// lane: world-check
//! `world::check` on streams of rules version 5 with request limits: what the properties of the lower versions say of a
//! `LIMIT_SET`, and W20 (`world-design.md` §7).
//!
//! The clean stream is that of the parent file with three limits more:
//!
//! | Position | Record | Time | Limit |
//! |---|---|---|---|
//! | 7 | limit of a1 | S + 150 s | 9 |
//! | 16 to 19 | requests a0 n2 and a2 n0 | S + 24 h 5 s | |
//! | 20, 21 | limits of a0 and a2 | S + 24 h 5 s | 12, 41 |
//! | 22 | TICK 4 | S + 36 h | |
//! | 23, 24 | clearings of a0 n1 and a1 n0 | S + 36 h 30 s | |
//! | 25, 26, 27 | TICK 5, CHECKPOINT 3, END_OF_STREAM | S + 48 h | |

use super::payments::{version_4, version_5};
use super::*;
use nanocrick::abi::status;

fn limit(message: u64, offset_ns: u64, a: u32, value: i64) -> WireRecord {
    record::limit_set(message, S + offset_ns, auth(a), value)
}

/// The clean stream after `edit`, with its messages numbered again when `edit` is done. Every CRC is made valid.
fn limited(edit: impl FnOnce(&mut Vec<WireRecord>)) -> Vec<WireRecord> {
    let mut r = limited_as_numbered(|_| {});
    edit(&mut r);
    renumber(&mut r);
    r.iter_mut().for_each(record::reseal);
    r
}

/// As [`limited`], with the numbers that `edit` leaves.
fn limited_as_numbered(edit: impl FnOnce(&mut Vec<WireRecord>)) -> Vec<WireRecord> {
    let mut r = clean();
    r.splice(19..19, [limit(1_001, DAY_NS + 5 * SEC, 0, 12), limit(1_002, DAY_NS + 5 * SEC, 2, 41)]);
    r.insert(7, limit(1_000, 150 * SEC, 1, 9));
    renumber(&mut r);
    assert_eq!(r.len(), 28);
    edit(&mut r);
    r.iter_mut().for_each(record::reseal);
    r
}

/// The true counts at version 5.
fn counts_5(records: &[WireRecord]) -> RecordCounts {
    let mut c = counts(records);
    c.payment = records.iter().filter(|r| !is_control(r.status_flag) && r.category_code == 5).count() as u64;
    c.limit_set = records.iter().filter(|r| !is_control(r.status_flag) && r.category_code == 6).count() as u64;
    c.other -= c.payment + c.limit_set;
    c
}

fn manifest_under(rules: Rules, bytes: &[u8], records: &[WireRecord]) -> Manifest {
    let mut m = manifest(bytes, if rules.version() == 5 { counts_5(records) } else { counts(records) });
    m.params.rules = rules;
    m
}

/// What `check` finds in `records` under a truthful manifest of version 5 whose limits lie in 9 to 41.
fn found(records: &[WireRecord]) -> Vec<Finding> {
    found_under(version_5(3_660, 9, 41), records)
}

fn found_under(rules: Rules, records: &[WireRecord]) -> Vec<Finding> {
    let bytes = file_bytes(records);
    check_bytes("limited", &bytes, &manifest_under(rules, &bytes, records))
}

// @spec NC-GYM-CARD-WORLD-106, NC-GYM-CARD-WORLD-432, NC-GYM-CARD-WORLD-433, NC-GYM-CARD-WORLD-438
#[test]
fn the_clean_hand_written_stream_with_limits_breaks_no_property() {
    assert_eq!(found(&limited(|_| {})), vec![]);
}

// @spec NC-GYM-CARD-WORLD-108
#[test]
fn arbitrary_bytes_with_limits_are_judged_without_a_panic() {
    let mut rng = SplitMix64::new(0x5748_4543_4B35);
    let mut seen = false;
    for round in 0..600 {
        let mut bytes = garbage(&mut rng, round * 11);
        for r in bytes.chunks_exact_mut(128) {
            if rng.next() % 3 == 0 {
                r[20..22].copy_from_slice(&[6, 0]);
            }
        }
        let complete = bytes.len() as u64 / 128;
        let found = check_bytes("limited-garbage", &bytes, &manifest_under(version_5(1, 1, 65_535), &bytes, &[]));
        assert!(found.windows(2).all(|w| w[0].0 < w[1].0), "ascending, each once: {found:?}");
        for (property, position) in found {
            assert!((1..=20).contains(&property), "W{property} in round {round}");
            assert!(position.is_none_or(|p| p <= complete), "W{property} in round {round}");
            assert!(property != 20 || position.is_some_and(|p| p < complete), "a limit breaks W20, by its place");
            seen |= property == 20;
        }
    }
    assert!(seen, "W20 is broken by some round");
}

// ---- limits in the properties of the lower versions ----

// @spec NC-GYM-CARD-WORLD-435, NC-GYM-CARD-WORLD-111
#[test]
fn a_data_record_of_category_6_is_counted_as_a_limit_at_version_5_and_as_other_elsewhere() {
    let mut r = limited(|r| r[22].category_code = 6); // still a TICK
    r[20].record_crc32 ^= 1; // still a LIMIT_SET
    let bytes = file_bytes(&r);
    let right = RecordCounts {
        total: 28,
        account_open: 3,
        auth_decide: 5,
        auth_record: 5,
        clearing: 3,
        payment: 0,
        limit_set: 3,
        tick: 5,
        checkpoint: 3,
        end_of_stream: 1,
        other: 0,
    };
    let rest = [at(2, 20), at(3, 22)];
    let under = |rules: Rules, records: &RecordCounts| {
        let m = Manifest { records: records.clone(), ..manifest_under(rules, &bytes, &r) };
        check_bytes("limited", &bytes, &m)
    };
    assert_eq!(under(version_5(3_660, 9, 41), &right), rest);
    for wrong in [RecordCounts { limit_set: 2, ..right.clone() }, RecordCounts { limit_set: 0, other: 3, ..right.clone() }] {
        assert_eq!(under(version_5(3_660, 9, 41), &wrong), [&[W1][..], &rest].concat());
    }
    let elsewhere = RecordCounts { limit_set: 0, other: 3, ..right };
    for rules in [Rules::V1, version_4(3_660), Rules::of(0), Rules::of(6)] {
        assert_eq!(under(rules.clone(), &elsewhere), vec![at(2, 20), at(3, 7), at(9, 7)], "{rules:?}");
    }
}

// @spec NC-GYM-CARD-WORLD-432
#[test]
fn w3_is_reported_for_a_field_no_limit_has_every_payload_byte_included_and_for_a_category_above_6() {
    let edits: [(&str, fn(&mut WireRecord)); 4] = [
        ("status", |r| r.status_flag = 0x02),
        ("layout", |r| r.layout_id = 0x01),
        ("secondary_value", |r| r.secondary_value = 1),
        ("a payload with the account's slot, as other legs have it", |r| r.payload[0] = 1),
    ];
    for (name, edit) in edits {
        assert_eq!(found(&limited(|r| edit(&mut r[20]))), vec![at(3, 20)], "{name}");
    }
    for byte in 0..64 {
        assert_eq!(found(&limited(|r| r[20].payload[byte] = 0x80)), vec![at(3, 20)], "payload byte {byte}");
    }
    for category in [0, 7, 0x0106, 65_535] {
        assert_eq!(found(&limited(|r| r[20].category_code = category)), vec![at(3, 20), at(9, 20)], "category {category}");
    }
}

// @spec NC-GYM-CARD-WORLD-115, NC-GYM-CARD-WORLD-117, NC-GYM-CARD-WORLD-122, NC-GYM-CARD-WORLD-112
#[test]
fn a_limit_is_judged_like_any_data_record_by_crc_time_window_and_message_number() {
    let mut r = limited(|_| {});
    r[7].record_crc32 ^= 1;
    assert_eq!(found(&r), vec![at(2, 7)]);
    assert_eq!(found(&limited(|r| r[7].timestamp_ns = S + 100 * SEC - 1)), vec![at(4, 7)]);
    assert_eq!(found(&limited(|r| r[21].timestamp_ns = S + DAY_NS + HALF_DAY)), vec![at(5, 21), at(15, 22)]);
    assert_eq!(found(&limited_as_numbered(|r| r[7].sequence_id = 6)), vec![at(9, 8), at(10, 7), at(14, 24)], "the number of the request behind it, which then is none");
    assert_eq!(found(&limited_as_numbered(|r| r[20].sequence_id = 1_000)), vec![at(10, 20)]);
}

// @spec NC-GYM-CARD-WORLD-433
#[test]
fn w9_is_reported_for_a_limit_that_shares_its_message() {
    let two_limits = limited(|r| r[21].sequence_id = r[20].sequence_id);
    assert_eq!(found(&two_limits), vec![at(9, 21)]);
    let behind_a_request = limited(|r| r[20].sequence_id = r[19].sequence_id);
    assert_eq!(found(&behind_a_request), vec![at(9, 20)]);
    // A copy agrees with the first leg in everything and is still one leg too many.
    assert_eq!(found(&limited(|r| r.insert(21, r[20]))), vec![at(9, 21), at(20, 21)]);
}

// @spec NC-GYM-CARD-WORLD-437
#[test]
fn w11_is_reported_for_a_limit_not_addressed_to_an_auth_slot_and_w20_does_not_judge_it() {
    // A ledger slot, an approval slot and none at all. The other two accounts have their limits.
    for slot in [0, 4, 6, approval(0, 0), 22, u32::MAX] {
        assert_eq!(found(&limited(|r| r[7].domain_id = slot)), vec![at(11, 7)], "slot {slot}");
        // Neither its amount nor a second one with that address counts for W20.
        assert_eq!(found(&limited(|r| (r[7].domain_id, r[7].primary_value) = (slot, 42))), vec![at(11, 7)], "slot {slot}");
        let twice = limited(|r| {
            r[7].domain_id = slot;
            r.insert(8, r[7]);
            r[8].sequence_id = 1_000;
        });
        assert_eq!(found(&twice), vec![at(11, 7)], "slot {slot}");
    }
}

// @spec NC-GYM-CARD-WORLD-434
#[test]
fn w15_places_limits_after_every_other_message_and_before_the_end_by_domain_id() {
    assert_eq!(found(&limited(|r| r.swap(20, 21))), vec![at(15, 21)], "account 2, then account 0");
    assert_eq!(found(&limited(|r| r[18..21].rotate_right(1))), vec![at(15, 19)], "a limit, then a request");
    let at_a_clearing = |place: usize| {
        limited(|r| {
            let mut moved = r.remove(21);
            moved.timestamp_ns = S + DAY_NS + HALF_DAY + 30 * SEC;
            r.insert(place, moved);
        })
    };
    assert_eq!(found(&at_a_clearing(24)), vec![], "behind both clearings");
    assert_eq!(found(&at_a_clearing(23)), vec![at(15, 24)], "a limit, then a clearing");
    let end_first = limited(|r| r.insert(20, record::end_of_stream(r[20].timestamp_ns)));
    assert_eq!(found(&end_first), vec![at(7, 20), at(15, 21)], "END_OF_STREAM, then a limit");
    // The address is a number here, whatever slot it names.
    assert_eq!(found(&limited(|r| r[21].domain_id = 0)), vec![at(11, 21), at(15, 21)]);
    // Two of one address are in order as they stand; W20 is another matter.
    assert_eq!(found(&limited(|r| r[21].domain_id = auth(0))), vec![at(20, 21)]);
    // A record of no known kind between them hides nothing.
    let across = limited(|r| {
        r.swap(20, 21);
        r.insert(21, unknown(r[20], 1_000));
    });
    assert_eq!(found(&across), vec![at(3, 21), at(9, 21), at(15, 22)]);
}

// @spec NC-GYM-CARD-WORLD-434
#[test]
fn w15_places_a_limit_after_a_payment_of_its_instant() {
    // The payment itself breaks W18: its account has had no closing day.
    let with_payment = |place: usize| {
        limited(|r| {
            let mut payment = record::payment(1_000, r[20].timestamp_ns, 6, auth(2), 0, 100);
            payment.sequence_id = 1_000;
            r.insert(place, payment);
        })
    };
    let of = |r: &[WireRecord]| {
        let bytes = file_bytes(r);
        let mut m = manifest_under(version_5(3_660, 9, 41), &bytes, r);
        m.world.payments = 1;
        check_bytes("limited", &bytes, &m)
    };
    assert_eq!(of(&with_payment(20)), vec![at(18, 20)]);
    assert_eq!(of(&with_payment(21)), vec![at(15, 21), at(18, 21)]);
}

// @spec NC-GYM-CARD-WORLD-118
#[test]
fn w6_is_reported_at_a_limit_between_a_midnight_tick_and_its_checkpoint() {
    let between = limited(|r| {
        let mut moved = r.remove(21);
        moved.timestamp_ns = S + 2 * DAY_NS;
        r.insert(25, moved);
    });
    assert_eq!((between[24].status_flag, between[26].status_flag), (status::TICK, status::CHECKPOINT));
    let broken = found(&between);
    assert!(broken.contains(&at(6, 25)), "W6 at the limit, not at the CHECKPOINT behind it: {broken:?}");
}

// @spec NC-GYM-CARD-WORLD-119
#[test]
fn w7_is_reported_at_a_limit_behind_the_end_of_the_stream() {
    let behind = limited(|r| {
        let mut moved = r.remove(21);
        moved.timestamp_ns = S + 2 * DAY_NS;
        r.push(moved);
    });
    assert_eq!((behind[26].status_flag, behind[27].category_code), (status::END_OF_STREAM, 6));
    let broken = found(&behind);
    assert!(broken.contains(&at(7, 27)), "{broken:?}");
}

// ---- W20 ----

// @spec NC-GYM-CARD-WORLD-438, NC-GYM-CARD-WORLD-124
#[test]
fn w20_is_reported_for_a_limit_outside_the_range_of_the_manifest() {
    let with = |value: i64| limited(|r| r[20].primary_value = value);
    for value in [9, 10, 40, 41] {
        assert_eq!(found(&with(value)), vec![], "{value}");
    }
    for value in [1, 8, 42, 65_535, 65_536, 65_536 + 12, MAX_AMOUNT] {
        assert_eq!(found(&with(value)), vec![at(20, 20)], "{value}");
    }
    for value in [0, -1, -12, MAX_AMOUNT + 1, (1 << 32) + 12, i64::MAX, i64::MIN] {
        assert_eq!(found(&with(value)), vec![at(12, 20), at(20, 20)], "{value}");
    }
    // The range is that of the manifest and no other.
    let clean = limited(|_| {});
    for (min, max, first) in [(9, 40, Some(21)), (10, 41, Some(7)), (12, 12, Some(7)), (1, 65_535, None)] {
        assert_eq!(found_under(version_5(3_660, min, max), &clean), first.map(|i| at(20, i)).into_iter().collect::<Vec<_>>(), "{min} to {max}");
    }
}

// @spec NC-GYM-CARD-WORLD-438
#[test]
fn w20_is_reported_for_a_second_limit_of_an_account_wherever_and_whatever_it_is() {
    let second = |place: usize, offset_ns: u64, a: u32, value: i64| limited(|r| r.insert(place, limit(1_000, offset_ns, a, value)));
    for value in [9, 10, 41] {
        assert_eq!(found(&second(25, DAY_NS + HALF_DAY + 31 * SEC, 1, value)), vec![at(20, 25)], "{value}");
    }
    // One before the first makes the first a second one.
    assert_eq!(found(&second(5, 50 * SEC, 1, 10)), vec![at(20, 8)]);
    // A limit that breaks W20 itself is one all the same, and the first position is reported.
    let r = limited(|r| {
        r[7].primary_value = 8;
        r.insert(25, limit(1_000, DAY_NS + HALF_DAY + 31 * SEC, 1, 10));
    });
    assert_eq!(found(&r), vec![at(20, 7)]);
    let r = limited(|r| {
        r.insert(25, limit(1_001, DAY_NS + HALF_DAY + 32 * SEC, 0, 10));
        r.insert(25, limit(1_000, DAY_NS + HALF_DAY + 31 * SEC, 1, 10));
    });
    assert_eq!(found(&r), vec![at(20, 25)]);
}

// @spec NC-GYM-CARD-WORLD-438
#[test]
fn w20_is_reported_for_a_limit_before_its_accounts_opening_or_of_an_account_that_never_opens() {
    let r = limited(|r| {
        let mut first = r.remove(7);
        first.timestamp_ns = S - HALF_DAY;
        r.insert(1, first);
    });
    // Openings stand first at an instant.
    assert_eq!(found(&r), vec![at(8, 1), at(15, 2), at(20, 1)]);
    let r = limited(|r| {
        r.remove(1);
    });
    assert_eq!(found(&r), vec![at(8, 1), at(20, 6)], "account 1 never opens");
    // Directly behind the opening is after it.
    let r = limited(|r| {
        let mut first = r.remove(7);
        first.timestamp_ns = S - HALF_DAY;
        r.insert(3, first);
    });
    assert_eq!(found(&r), vec![at(8, 3)]);
    // An opening counts by its address, whatever its cycle day is.
    let r = limited(|r| AccountOpenPayload(&mut r[1].payload).set_cycle_day(29));
    assert_eq!(found(&r), vec![at(13, 1)]);
}

// @spec NC-GYM-CARD-WORLD-436
#[test]
fn w11_w13_w14_and_w20_pass_over_a_record_of_no_known_kind_at_version_5() {
    let wild = limited(|r| {
        r[20].category_code = 7;
        r[20].domain_id = u32::MAX;
        r[20].payload = [0xFF; 64];
    });
    assert_eq!(found(&wild), vec![at(3, 20), at(9, 20)]);
    // It is no limit of the account it seems to name, and no opening.
    let r = limited(|r| r.insert(5, unknown(limit(1_000, 50 * SEC, 1, 7), 1_000)));
    assert_eq!(found(&r), vec![at(3, 5), at(9, 5)]);
    let r = limited(|r| r[1].category_code = 7);
    assert_eq!(found(&r), vec![at(3, 1), at(8, 1), at(9, 1), at(20, 7)]);
}

// @spec NC-GYM-CARD-WORLD-439
#[test]
fn w20_is_not_reported_at_another_rules_version_than_5() {
    // Out of range, twice and before the opening.
    let r = limited(|r| {
        r[20].primary_value = 42;
        r.insert(21, limit(1_000, DAY_NS + 5 * SEC, 0, 12));
    });
    assert_eq!(found(&r), vec![at(20, 20)]);
    let Rules::V4(payments, fees, _) = version_4(3_660) else { unreachable!() };
    let lower = [Rules::V1, Rules::V2(payments.clone()), Rules::V3(payments, fees), version_4(3_660)];
    for rules in lower.into_iter().chain([Rules::of(0), Rules::of(6)]) {
        assert_eq!(found_under(rules.clone(), &r), vec![at(3, 7), at(9, 7)], "{rules:?}");
    }
}
