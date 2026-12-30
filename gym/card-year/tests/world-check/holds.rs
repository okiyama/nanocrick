// lane: world-check
//! W19: `world::check` on streams of rules version 4, and by `check_bytes` of version 5, with a clearing before and after the end of its request's term
//! (`world-design.md` §7).
//!
//! The clean stream: the 3 accounts, 4 approvals per account and merchants of the parent file, the 5 days from 2028-01-01, a
//! TICK every 12 hours, no clearing. TICK `k` below is the one of boundary `k`, from 0: `S` + `k` × 12 h.
//!
//! | Position | Record | Time | Window ends with | Term of 2 days ends at |
//! |---|---|---|---|---|
//! | 5, 6 | request a0 n0 | S + 100 s | TICK 1 | TICK 6: 60 h is no midnight, 72 h is |
//! | 8, 9 | request a0 n1 | S + 12 h 20 s | TICK 2, at 00:00 UTC | TICK 6: 72 h exactly |
//! | 12, 13 | request a1 n0 | S + 24 h 5 s | TICK 3 | TICK 8 |
//! | 18, 19 | request a2 n0 | S + 60 h 5 s | TICK 6, at 00:00 UTC | TICK 10, the last |

use super::payments::version_4;
use super::*;

const LAST_TICK: usize = 10;

/// The requests, as account, number and time.
const REQUESTS: [(u32, u32, u64); 4] = [(0, 0, 100 * SEC), (0, 1, HALF_DAY + 20 * SEC), (1, 0, DAY_NS + 5 * SEC), (2, 0, 5 * HALF_DAY + 5 * SEC)];

fn leg_of(a: u32, n: u32, offset_ns: u64) -> Leg {
    leg(0, offset_ns, a, n, 1_000 + i64::from(a), a)
}

fn unnumbered() -> Vec<WireRecord> {
    let mut r = vec![open(1, 0, 50_000, 2), open(2, 1, 150_000, 15), open(3, 2, 800_000, 27)];
    for k in 0..=LAST_TICK as u64 {
        let at = k * HALF_DAY;
        r.push(record::tick(k + 1, S + at));
        if k % 2 == 0 {
            r.push(record::checkpoint(k / 2 + 1, S + at));
        }
        for (message, (a, n, offset_ns)) in (1_000..).zip(REQUESTS) {
            if (at..at + HALF_DAY).contains(&offset_ns) {
                r.extend(request(Leg { sequence_id: message, ..leg_of(a, n, offset_ns) }));
            }
        }
    }
    r.push(record::end_of_stream(S + 5 * DAY_NS));
    assert_eq!(r.len(), 29);
    r
}

fn numbered(mut r: Vec<WireRecord>) -> Vec<WireRecord> {
    renumber(&mut r);
    r.iter_mut().for_each(record::reseal);
    r
}

/// The position of TICK `k`.
fn tick(records: &[WireRecord], k: usize) -> usize {
    (0..records.len()).filter(|i| records[*i].status_flag == TICK).nth(k).unwrap()
}

/// The clearing of request `n` of account `a` with this time, `behind` records after TICK `k`, and its position.
fn cleared(a: u32, n: u32, k: usize, behind: usize, offset_ns: u64) -> (Vec<WireRecord>, u64) {
    let mut r = unnumbered();
    let at = tick(&r, k) + 1 + behind;
    r.insert(at, Leg { sequence_id: 2_000, ..leg_of(a, n, offset_ns) }.clearing());
    (numbered(r), at as u64)
}

fn findings_at(rules: Rules, records: &[WireRecord]) -> Vec<Finding> {
    let bytes = file_bytes(records);
    let mut m = manifest(&bytes, counts(records));
    m.params = WorldParams { rules, end_date: START_DAY + 4, ..params() };
    check_bytes("holds", &bytes, &m)
}

/// What `check` says of W19 under a term of `hold_days`.
fn w19(hold_days: u32, records: &[WireRecord]) -> Option<Finding> {
    findings_at(version_4(hold_days), records).into_iter().find(|f| f.0 == 19)
}

/// No reader accepts such a manifest (`NC-GYM-CARD-WORLD-385`); a caller that builds one by hand is told what is wrong.
#[test]
fn a_term_that_no_manifest_can_state_is_refused_and_not_judged() {
    let bytes = file_bytes(&unnumbered());
    let mut m = manifest(&bytes, counts(&unnumbered()));
    let path = scratch("holds-no-term");
    std::fs::write(&path, &bytes).unwrap();
    for hold_days in [0, 3_661, u32::MAX] {
        m.params.rules = version_4(hold_days);
        let e = world::check(&path, &m).unwrap_err();
        assert!(e.exit == 65 && e.message.contains("HOLD_DAYS"), "{hold_days} days: {e}");
    }
}

// @spec NC-GYM-CARD-WORLD-388, NC-GYM-CARD-WORLD-106
#[test]
fn w19_is_reported_for_a_clearing_behind_the_tick_that_ends_its_term_and_not_before_it() {
    assert_eq!(findings_at(version_4(2), &numbered(unnumbered())), vec![]);
    // Request, TICK that ends its term.
    for (a, n, term) in [(0, 0, 6), (0, 1, 6), (1, 0, 8)] {
        for k in 4..LAST_TICK {
            // Behind the CHECKPOINT where one stands there.
            let (r, at_position) = cleared(a, n, k, usize::from(k % 2 == 0), k as u64 * HALF_DAY + 2 * SEC);
            let expected = if k >= term { vec![at(19, at_position)] } else { vec![] };
            assert_eq!(findings_at(version_4(2), &r), expected, "a{a} n{n} cleared behind TICK {k}");
        }
        // Directly behind the TICK, before its CHECKPOINT, and as the last record before the TICK.
        let (r, at_position) = cleared(a, n, term, 0, term as u64 * HALF_DAY);
        assert_eq!(findings_at(version_4(2), &r), vec![at(6, at_position), at(15, at_position + 1), at(19, at_position)], "a{a} n{n}");
        let window = tick(&unnumbered(), term) - tick(&unnumbered(), term - 1) - 1;
        let (r, _) = cleared(a, n, term - 1, window, term as u64 * HALF_DAY - 1);
        assert_eq!(findings_at(version_4(2), &r), vec![], "a{a} n{n}");
    }
}

// @spec NC-GYM-CARD-WORLD-388
#[test]
fn w19_follows_the_term_of_the_manifest() {
    // a0 n0 is confirmed after 12 hours, a0 n1 after 24.
    for (hold_days, n, term) in [(1, 0, 4), (1, 1, 4), (2, 0, 6), (2, 1, 6), (3, 0, 8), (3, 1, 8), (4, 0, 10), (4, 1, 10)] {
        for k in 3..LAST_TICK {
            let (r, at_position) = cleared(0, n, k, usize::from(k % 2 == 0), k as u64 * HALF_DAY + 2 * SEC);
            assert_eq!(w19(hold_days, &r), (k >= term).then_some(at(19, at_position)), "{hold_days} days, n{n} behind TICK {k}");
        }
    }
}

// @spec NC-GYM-CARD-WORLD-388
#[test]
fn w19_goes_by_the_number_of_the_ticks_and_not_by_a_stamp() {
    // The clearing's own stamp says nothing: one that stands behind TICK 6 with the time of the request, and one that stands
    // before it with a time of the last day.
    let (r, at_position) = cleared(0, 0, 6, 1, 100 * SEC);
    assert_eq!(w19(2, &r), Some(at(19, at_position)));
    let (r, _) = cleared(0, 0, 5, 0, 4 * DAY_NS);
    assert_eq!(w19(2, &r), None);
    // Nor do the stamps of the TICKs, the first one behind the request and the one that ends the term.
    for (k, stamp) in [(1, S), (1, S + 4 * DAY_NS), (6, 0), (6, S + 5 * DAY_NS)] {
        let (mut r, at_position) = cleared(0, 0, 6, 1, 6 * HALF_DAY + SEC);
        let position = tick(&r, k);
        r[position].timestamp_ns = stamp;
        assert_eq!(w19(2, &numbered(r)), Some(at(19, at_position)), "TICK {k} stamped {stamp}");
    }
    // Without TICK 4 the one of boundary 6 is the sixth in the file, that of boundary 5 by its number.
    let (mut r, _) = cleared(0, 0, 6, 1, 6 * HALF_DAY + SEC);
    let gone = tick(&r, 4);
    r.remove(gone);
    assert_eq!(w19(2, &numbered(r)), None);
    let (mut r, at_position) = cleared(0, 0, 7, 0, 7 * HALF_DAY + SEC);
    r.remove(gone);
    assert_eq!(w19(2, &numbered(r)), Some(at(19, at_position - 1)));
}

// @spec NC-GYM-CARD-WORLD-388
#[test]
fn w19_counts_the_term_from_the_nearest_earlier_request() {
    // The second leg of a0 n1 stands behind TICK 2 and is a request of its own there, the nearest one before the clearing (§7.1).
    // TICK 3 follows it, so a term of one day ends at 60 h, TICK 6. From the first leg, which TICK 2 follows, it would be TICK 4.
    let mut r = unnumbered();
    let second = r.remove(9);
    let behind = tick(&r, 2) + 2;
    r.insert(behind, second);
    for k in 4..8 {
        let mut r = r.clone();
        let place = tick(&r, k) + 1 + usize::from(k % 2 == 0);
        r.insert(place, Leg { sequence_id: 2_000, ..leg_of(0, 1, k as u64 * HALF_DAY + SEC) }.clearing());
        assert_eq!(w19(1, &numbered(r)), (k >= 6).then_some(at(19, place as u64)), "behind TICK {k}");
    }
}

// @spec NC-GYM-CARD-WORLD-388, NC-GYM-CARD-WORLD-110
#[test]
fn w19_is_reported_at_the_first_late_clearing_also_when_an_earlier_one_was_in_time() {
    let mut r = unnumbered();
    for (message, k, a, n) in [(2_002, 9, 1, 0), (2_001, 7, 0, 1), (2_000, 6, 0, 0)] {
        let place = tick(&r, k) + 1 + usize::from(k % 2 == 0);
        r.insert(place, Leg { sequence_id: message, ..leg_of(a, n, k as u64 * HALF_DAY + SEC) }.clearing());
    }
    let first = tick(&r, 6) as u64 + 2;
    assert_eq!(findings_at(version_4(2), &numbered(r.clone())), vec![at(19, first)]);
    // A second clearing of one request is late too, whatever the first was.
    let mut r = unnumbered();
    for (message, k) in [(2_001, 7), (2_000, 5)] {
        let place = tick(&r, k) + 1;
        r.insert(place, Leg { sequence_id: message, ..leg_of(0, 0, k as u64 * HALF_DAY + SEC) }.clearing());
    }
    let second = tick(&r, 7) as u64 + 1;
    assert_eq!(findings_at(version_4(2), &numbered(r)), vec![at(14, second), at(19, second)]);
}

// @spec NC-GYM-CARD-WORLD-388, NC-GYM-CARD-WORLD-127
#[test]
fn w19_is_reported_beside_w14_for_a_late_clearing_that_does_not_match_its_request() {
    let (clean, i) = cleared(0, 0, 6, 1, 6 * HALF_DAY + SEC);
    let with = |edit: &dyn Fn(&mut WireRecord)| {
        let mut r = clean.clone();
        edit(&mut r[i as usize]);
        findings_at(version_4(2), &numbered(r))
    };
    assert_eq!(with(&|_| {}), vec![at(19, i)]);
    assert_eq!(with(&|r| r.primary_value += 1), vec![at(14, i), at(19, i)], "another amount");
    // The time of the request itself, which breaks W4 and W5 as well.
    assert_eq!(with(&|r| r.timestamp_ns = S + 100 * SEC), vec![at(4, i), at(5, i), at(14, i), at(19, i)], "no later than its request");
}

// @spec NC-GYM-CARD-WORLD-388, NC-GYM-CARD-WORLD-389
#[test]
fn a_term_that_ends_with_the_range_is_judged_and_one_that_ends_after_it_is_not() {
    // a2 n0 is confirmed at 72 h: two days end at 120 h, with the last TICK, three days a day after it.
    let (r, at_position) = cleared(2, 0, LAST_TICK, 0, 5 * DAY_NS);
    assert_eq!(w19(2, &r), Some(at(19, at_position)));
    // The longest term a manifest can state included.
    for hold_days in [3, 4, 3_660] {
        assert_eq!(w19(hold_days, &r), None, "{hold_days} days");
    }
}

// @spec NC-GYM-CARD-WORLD-389
#[test]
fn w19_is_not_reported_for_a_clearing_that_names_no_earlier_request_or_one_that_no_tick_follows() {
    // Request 3 of account 0 does not exist; the request a2 n0 stands behind its clearing.
    let (r, _) = cleared(0, 3, 9, 0, 9 * HALF_DAY + SEC);
    assert_eq!(findings_at(version_4(1), &r).iter().map(|f| f.0).collect::<Vec<_>>(), [14]);
    let mut r = unnumbered();
    let place = tick(&r, 4) + 2;
    r.insert(place, Leg { sequence_id: 2_000, ..leg_of(2, 0, 4 * HALF_DAY + SEC) }.clearing());
    assert_eq!(findings_at(version_4(1), &numbered(r)), vec![at(14, place as u64)]);
    // A request behind the last TICK, and its clearing behind it, under the shortest and the longest term of a manifest too.
    let mut r = unnumbered();
    let place = r.len() - 1;
    r.insert(place, Leg { sequence_id: 2_001, ..leg_of(1, 1, 5 * DAY_NS + 2 * SEC) }.clearing());
    r.splice(place..place, request(Leg { sequence_id: 2_000, ..leg_of(1, 1, 5 * DAY_NS + SEC) }));
    for hold_days in [1, 2, 3_660] {
        assert_eq!(w19(hold_days, &numbered(r.clone())), None, "{hold_days} days");
    }
}

// @spec NC-GYM-CARD-WORLD-389, NC-GYM-CARD-WORLD-312
#[test]
fn w19_is_not_reported_at_another_rules_version_than_4_and_5() {
    let (r, at_position) = cleared(0, 0, 9, 0, 9 * HALF_DAY + SEC);
    assert_eq!(findings_at(version_4(2), &r), vec![at(19, at_position)]);
    let Rules::V4(payments, fees, _) = version_4(2) else { unreachable!() };
    for rules in [Rules::V1, Rules::V2(payments.clone()), Rules::V3(payments, fees), Rules::of(0), Rules::of(6)] {
        assert_eq!(findings_at(rules.clone(), &r), vec![], "{rules:?}");
    }
}
