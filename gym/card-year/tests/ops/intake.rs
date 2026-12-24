// lane: ops
//! Facet AUTH of the rules leaf (`rules-design.md` §5), one leg at a time through the whole chain over a
//! table. "Writes nothing to egress" is a leg that is not emitted. Every call also checks that no other
//! slot changes and that a rejected record changes none (`Rig::apply`).

use crate::support::*;
use nc_datagen::SplitMix64;

/// The account the tests use, held by issuer 3; its AUTH slot is 3, its approvals are 101 to 140.
const A: u32 = 2;

/// An open account in the middle of a window: requests 10 to 13 decided 1, 2, open, 4; 14 on open.
fn mid_window() -> Auth {
    Auth { window_base: 10, window_next: 14, decision_log: 0x4021, holds_window: 700, ..Auth::open(50_000) }
}

// ---- account opening ----

// @spec NC-GYM-CARD-RULES-AUTH-001, NC-GYM-CARD-RULES-AUTH-002, NC-GYM-CARD-RULES-AUTH-003, NC-GYM-CARD-RULES-AUTH-007
#[test]
#[ignore = "needs lane wire"]
fn an_opening_sets_status_cycle_day_and_limit_and_is_not_emitted() {
    for (limit, day) in [(1, 1), (50_000, 15), (99_999_999, 28)] {
        let mut rig = Rig::small();
        assert_eq!(rig.apply(&rig.world.opening(A, limit, day)), Fate::Dropped);
        let auth = rig.auth(A);
        assert_eq!((auth.status, auth.cycle_day, i64::from(auth.credit_limit)), (1, day, limit));
    }
}

// @spec NC-GYM-CARD-RULES-AUTH-004
#[test]
#[ignore = "needs lane wire"]
fn an_opening_adds_the_limit_to_the_open_to_buy_the_account_already_has() {
    for (before, limit, after) in [(0, 50_000, 50_000), (-40_000, 50_000, 10_000), (-50_000, 50_000, 0), (-60_000, 50_000, -10_000)] {
        let mut rig = Rig::with_auth(A, Auth { open_to_buy: before, ..Auth::default() });
        rig.apply(&rig.world.opening(A, limit, 15));
        assert_eq!(rig.auth(A).open_to_buy, after, "{before} and a limit of {limit}");
    }
}

// @spec NC-GYM-CARD-RULES-AUTH-005
#[test]
#[ignore = "needs lane wire"]
fn an_opening_leaves_the_window_the_log_and_the_holds_as_they_are() {
    let before = Auth { window_base: 3, window_next: 6, decision_log: 0x343, holds_window: 9, open_to_buy: -40_000, ..Auth::default() };
    let mut rig = Rig::with_auth(A, before);
    rig.apply(&rig.world.opening(A, 50_000, 15));
    assert_eq!(rig.auth(A), Auth { status: 1, cycle_day: 15, credit_limit: 50_000, open_to_buy: 10_000, ..before });
}

// @spec NC-GYM-CARD-RULES-AUTH-006, NC-GYM-CARD-RULES-AUTH-007
#[test]
#[ignore = "needs lane wire"]
fn a_repeated_opening_changes_nothing_whatever_its_limit_and_cycle_day() {
    for (limit, day) in [(50_000, 15), (1, 1), (99_999_999, 28)] {
        let mut rig = Rig::with_auth(A, mid_window());
        let (fate, before, after) = rig.slots_around(&rig.world.opening(A, limit, day));
        assert_eq!((fate, after), (Fate::Dropped, before), "limit {limit}, cycle day {day}");
    }
}

// ---- the decision leg: which row of the table applies ----

// @spec NC-GYM-CARD-RULES-AUTH-008, NC-GYM-CARD-RULES-AUTH-009
#[test]
#[ignore = "needs lane wire"]
fn a_request_number_below_window_base_changes_nothing_and_is_not_emitted() {
    for n in [0, 1, 8, 9] {
        let mut rig = Rig::with_auth(A, mid_window());
        let (fate, before, after) = rig.slots_around(&rig.world.leg(AUTH_DECIDE, A, n, 100));
        assert_eq!((fate, after), (Fate::Dropped, before), "request {n}");
    }
}

// @spec NC-GYM-CARD-RULES-AUTH-010, NC-GYM-CARD-RULES-AUTH-011, NC-GYM-CARD-RULES-AUTH-012
#[test]
#[ignore = "needs lane wire"]
fn a_request_beyond_the_sixteen_log_entries_only_moves_window_next_and_is_not_emitted() {
    // Request 25 is the last with an entry, 26 the first without.
    for (n, next_before, next_after) in [(26, 14, 27), (27, 14, 28), (39, 14, 40), (26, 27, 27), (26, 40, 40), (39, u16::MAX, u16::MAX)] {
        let before = Auth { window_next: next_before, ..mid_window() };
        let mut rig = Rig::with_auth(A, before);
        assert_eq!(rig.apply(&rig.world.leg(AUTH_DECIDE, A, n, 100)), Fate::Dropped);
        assert_eq!(rig.auth(A), Auth { window_next: next_after, ..before }, "request {n}, window_next {next_before}");
    }
    let mut rig = Rig::with_auth(A, mid_window());
    assert_eq!(rig.apply(&rig.world.leg(AUTH_DECIDE, A, 25, 100)), Fate::Emitted, "request 25 has log entry 15");
    assert_eq!(rig.auth(A).decision_log, 0x1000_0000_0000_4021);
}

// @spec NC-GYM-CARD-RULES-AUTH-013, NC-GYM-CARD-RULES-AUTH-014
#[test]
#[ignore = "needs lane wire"]
fn a_request_with_a_log_entry_changes_nothing_and_is_not_emitted_again() {
    for entry in 1..=15u64 {
        for i in [0, 7, 15] {
            let before = Auth { decision_log: entry << (4 * i), ..mid_window() };
            // Another amount and another issuer than any first leg could have had.
            for (amount, issuer) in [(100, 3), (99_999_999, 3), (1, 0)] {
                let mut rig = Rig::with_auth(A, before);
                let r = edited(&rig.world.leg(AUTH_DECIDE, A, 10 + i, amount), |r| set_u16(r, 14, issuer));
                let (fate, slot, after) = rig.slots_around(&r);
                assert_eq!((fate, after), (Fate::Dropped, slot), "entry {i} = {entry}, amount {amount}, issuer {issuer}");
            }
        }
    }
}

/// The legs that get each response code from an open account with 49,300 left, and from a closed one.
fn one_leg_per_code() -> [(u64, Auth, i64, u16); 4] {
    let open = mid_window();
    let closed = Auth { status: 0, ..open };
    [(1, open, 49_300, 3), (2, open, 49_301, 3), (3, closed, 1, 3), (4, open, 1, 2)]
}

// @spec NC-GYM-CARD-RULES-AUTH-015, NC-GYM-CARD-RULES-AUTH-016, NC-GYM-CARD-RULES-WIRE-107
#[test]
#[ignore = "needs lane wire"]
fn the_response_code_goes_into_the_request_s_own_log_entry_and_into_no_other() {
    for (code, before, amount, issuer) in one_leg_per_code() {
        for i in 0..16u32 {
            // Every other entry holds something, among it codes that no decision gives.
            let others = 0xFEDC_BA98_7654_3214u64 & !(0xF << (4 * i));
            let mut rig = Rig::with_auth(A, Auth { decision_log: others, ..before });
            let r = edited(&rig.world.leg(AUTH_DECIDE, A, 10 + i, amount), |r| set_u16(r, 14, issuer));
            rig.apply(&r);
            assert_eq!(rig.auth(A).decision_log, others | code << (4 * i), "code {code} in entry {i}");
        }
    }
}

// @spec NC-GYM-CARD-RULES-AUTH-017
#[test]
#[ignore = "needs lane wire"]
fn a_decided_request_moves_window_next_to_the_greater_of_its_value_and_n_plus_1_whatever_the_code() {
    for (code, before, amount, issuer) in one_leg_per_code() {
        for (n, next_before, next_after) in [(12, 10, 13), (12, 12, 13), (12, 13, 13), (12, 14, 14), (25, 14, 26), (12, u16::MAX, u16::MAX), (12, 0, 13)] {
            let mut rig = Rig::with_auth(A, Auth { window_next: next_before, ..before });
            let r = edited(&rig.world.leg(AUTH_DECIDE, A, n, amount), |r| set_u16(r, 14, issuer));
            rig.apply(&r);
            assert_eq!(rig.auth(A).window_next, next_after, "code {code}, request {n}, window_next {next_before}");
        }
    }
}

// @spec NC-GYM-CARD-RULES-AUTH-018, NC-GYM-CARD-RULES-AUTH-019, NC-GYM-CARD-RULES-AUTH-020, NC-GYM-CARD-RULES-AUTH-021
#[test]
#[ignore = "needs lane wire"]
fn an_approval_adds_its_amount_to_the_holds_and_is_emitted_and_a_decline_does_neither() {
    for (code, before, amount, issuer) in one_leg_per_code() {
        let mut rig = Rig::with_auth(A, before);
        let r = edited(&rig.world.leg(AUTH_DECIDE, A, 12, amount), |r| set_u16(r, 14, issuer));
        let (fate, holds) = if code == 1 { (Fate::Emitted, 50_000) } else { (Fate::Dropped, 700) };
        assert_eq!(rig.apply(&r), fate, "code {code}");
        assert_eq!(rig.auth(A).holds_window, holds, "code {code}");
    }
}

// @spec NC-GYM-CARD-RULES-AUTH-022
#[test]
#[ignore = "needs lane wire"]
fn no_decision_leg_changes_status_cycle_day_window_base_open_to_buy_or_limit() {
    // Late, decided, repeated, decided, beyond the log.
    for n in [9, 12, 13, 25, 26] {
        for (_, before, amount, issuer) in one_leg_per_code() {
            let mut rig = Rig::with_auth(A, before);
            rig.apply(&edited(&rig.world.leg(AUTH_DECIDE, A, n, amount), |r| set_u16(r, 14, issuer)));
            let after = rig.auth(A);
            let kept = |x: &Auth| (x.status, x.cycle_day, x.window_base, x.open_to_buy, x.credit_limit);
            assert_eq!(kept(&after), kept(&before), "request {n}");
        }
    }
}

// @spec NC-GYM-CARD-RULES-AUTH-023
#[test]
#[ignore = "needs lane wire"]
fn an_account_that_is_not_open_logs_requests_by_the_same_table() {
    let closed = Auth { status: 0, cycle_day: 0, credit_limit: 0, open_to_buy: 0, holds_window: 0, ..mid_window() };
    for (n, expected) in [
        (9, closed),
        (10, closed),
        (12, Auth { decision_log: 0x4321, ..closed }),
        (15, Auth { decision_log: 0x30_4021, window_next: 16, ..closed }),
        (26, Auth { window_next: 27, ..closed }),
    ] {
        let mut rig = Rig::with_auth(A, closed);
        assert_eq!(rig.apply(&rig.world.leg(AUTH_DECIDE, A, n, 100)), Fate::Dropped, "request {n}");
        assert_eq!(rig.auth(A), expected, "request {n}");
    }
}

// @spec NC-GYM-CARD-RULES-AUTH-024
#[test]
#[ignore = "needs lane wire"]
fn an_approved_request_is_emitted_once_also_when_it_is_repeated_after_its_window() {
    let mut rig = Rig::with_auth(A, Auth::open(50_000));
    let r = rig.world.leg(AUTH_DECIDE, A, 0, 100);
    assert_eq!(rig.apply(&r), Fate::Emitted);
    assert_eq!(rig.apply(&r), Fate::Dropped, "within the window");
    // The window close of §6.2, written by hand.
    rig.put_auth(A, Auth { window_base: 1, window_next: 1, decision_log: 0, holds_window: 0, open_to_buy: 49_900, ..rig.auth(A) });
    assert_eq!(rig.apply(&r), Fate::Dropped, "in a later window");
}

// ---- the credit decision ----

/// The code the account's log gets for one leg as request 12.
fn code_for(before: Auth, amount: i64, issuer: u16) -> u64 {
    let mut rig = Rig::with_auth(A, before);
    let r = edited(&rig.world.leg(AUTH_DECIDE, A, 12, amount), |r| set_u16(r, 14, issuer));
    rig.apply(&r);
    rig.auth(A).decision_log >> 8 & 0xF
}

// @spec NC-GYM-CARD-RULES-AUTH-025
#[test]
#[ignore = "needs lane wire"]
fn a_wrong_issuer_gives_code_4_also_on_a_closed_account_and_above_what_is_left() {
    let open = mid_window();
    for issuer in [0, 1, 2, 4, 258, 259, u16::MAX] {
        assert_eq!(code_for(open, 1, issuer), 4, "issuer {issuer}");
        assert_eq!(code_for(open, 99_999_999, issuer), 4, "issuer {issuer}, too much");
        assert_eq!(code_for(Auth { status: 0, ..open }, 1, issuer), 4, "issuer {issuer}, closed");
        assert_eq!(code_for(Auth { status: 0, ..open }, 99_999_999, issuer), 4, "issuer {issuer}, closed, too much");
    }
}

// @spec NC-GYM-CARD-RULES-AUTH-026
#[test]
#[ignore = "needs lane wire"]
fn a_closed_account_gives_code_3_also_above_what_is_left() {
    let closed = Auth { status: 0, ..mid_window() };
    for (open_to_buy, amount) in [(50_000, 1), (50_000, 99_999_999), (0, 1), (-40_000, 1)] {
        assert_eq!(code_for(Auth { open_to_buy, ..closed }, amount, 3), 3, "{amount} of {open_to_buy}");
    }
}

// @spec NC-GYM-CARD-RULES-AUTH-027, NC-GYM-CARD-RULES-AUTH-028, NC-GYM-CARD-RULES-AUTH-029
#[test]
#[ignore = "needs lane wire"]
fn an_amount_is_approved_up_to_and_including_what_is_left_and_declined_with_code_2_above() {
    for (open_to_buy, holds_window, amount, code) in [
        (50_000, 0, 50_000, 1),
        (50_000, 0, 50_001, 2),
        (50_000, 30_000, 20_000, 1),
        (50_000, 30_000, 20_001, 2),
        (50_000, 49_999, 1, 1),
        (50_000, 50_000, 1, 2),
        // Holds above the open-to-buy, and an open-to-buy below zero: an unsigned difference would approve.
        (50_000, 50_001, 1, 2),
        (0, 0, 1, 2),
        (-1, 0, 1, 2),
        (-40_000, 0, 99_999_999, 2),
        (-1, u32::MAX, 1, 2),
        // Above 32 bits: a comparison cut to 32 bits would decline the first.
        (1 << 33, 0, 99_999_999, 1),
        ((1 << 32) + 5, u32::MAX, 7, 2),
        ((1 << 32) + 5, u32::MAX, 6, 1),
        (1_699_999_983, 1_599_999_984, 99_999_999, 1),
        (1_699_999_982, 1_599_999_984, 99_999_999, 2),
    ] {
        let before = Auth { open_to_buy, holds_window, ..mid_window() };
        assert_eq!(code_for(before, amount, 3), code, "{amount} of {open_to_buy} with {holds_window} held");
    }
}

// @spec NC-GYM-CARD-RULES-AUTH-029
#[test]
#[ignore = "needs lane wire"]
fn a_negative_open_to_buy_declines_every_amount() {
    for open_to_buy in [-1, -2, -99_999_999, -(1 << 32), -(1 << 32) + 1, -(1 << 43), i64::MIN / 2] {
        for holds_window in [0, 1, 1_599_999_984] {
            for amount in [1, 2, 12_345, 99_999_999] {
                assert_eq!(code_for(Auth { open_to_buy, holds_window, ..mid_window() }, amount, 3), 2, "{amount} of {open_to_buy}");
            }
        }
    }
}

// @spec NC-GYM-CARD-RULES-AUTH-030
#[test]
#[ignore = "needs lane wire"]
fn an_approval_holds_the_whole_amount_and_a_decline_holds_no_part_of_it() {
    // 100 are left. 100 are held whole; 150 are not held in part.
    for (amount, holds, fate) in [(100, 50_000, Fate::Emitted), (150, 49_900, Fate::Dropped)] {
        let mut rig = Rig::with_auth(A, Auth { holds_window: 49_900, ..mid_window() });
        assert_eq!(rig.apply(&rig.world.leg(AUTH_DECIDE, A, 12, amount)), fate);
        assert_eq!(rig.auth(A).holds_window, holds, "{amount} asked");
    }
}

// @spec NC-GYM-CARD-RULES-AUTH-031, NC-GYM-CARD-RULES-WIRE-109
#[test]
#[ignore = "needs lane wire"]
fn no_decision_leaves_a_log_entry_other_than_0_to_4() {
    let mut rng = SplitMix64::new(31);
    let mut seen = [0u32; 5];
    let mut rig = Rig::small();
    for _ in 0..300 {
        let auth = Auth { status: pick(&mut rng, &[0, 1, 1]), window_base: below(&mut rng, 40) as u16, ..Auth::open(1_000_000) };
        rig.put_auth(A, auth);
        for _ in 0..20 {
            let r = rig.world.leg(AUTH_DECIDE, A, below(&mut rng, 40), 1 + i64::from(below(&mut rng, 500_000)));
            let issuer = pick(&mut rng, &[3, 3, 3, 1]);
            rig.apply(&edited(&r, |r| set_u16(r, 14, issuer)));
        }
        for i in 0..16 {
            let entry = (rig.auth(A).decision_log >> (4 * i) & 0xF) as usize;
            assert!(entry <= 4, "entry {i} holds {entry}");
            seen[entry] += 1;
        }
    }
    assert!(seen.iter().all(|&k| k > 20), "every code is exercised: {seen:?}");
}

// @spec NC-GYM-CARD-RULES-AUTH-032
#[test]
#[ignore = "needs lane wire"]
fn the_order_of_the_two_legs_of_a_request_changes_neither_the_answer_nor_the_slots() {
    for (code, before, amount, issuer) in one_leg_per_code() {
        let run = |record_first: bool| {
            let mut rig = Rig::with_auth(A, before);
            let decide = edited(&rig.world.leg(AUTH_DECIDE, A, 12, amount), |r| set_u16(r, 14, issuer));
            let record = edited(&rig.world.leg(AUTH_RECORD, A, 12, amount), |r| set_u16(r, 14, issuer));
            let fate = if record_first {
                rig.apply(&record);
                rig.apply(&decide)
            } else {
                let fate = rig.apply(&decide);
                rig.apply(&record);
                fate
            };
            (fate, rig.auth(A).decision_log >> 8 & 0xF, rig.table.as_bytes().to_vec())
        };
        let (decide_first, record_first) = (run(false), run(true));
        assert_eq!(decide_first.1, code);
        assert!(decide_first == record_first, "code {code} depends on the order of the legs");
    }
}

// ---- the record leg and the clearing ----

/// `AUTH_RECORD` for request 7 of account `A` with fields that differ from every default.
fn record_leg(w: &World, amount: i64) -> nanocrick::WireRecord {
    edited(&w.leg(AUTH_RECORD, A, 7, amount), |r| {
        set_u32(r, 8, 0xDEAD_BEEF);
        set_u16(r, 12, 0xFFFE);
    })
}

// @spec NC-GYM-CARD-RULES-AUTH-033, NC-GYM-CARD-RULES-AUTH-034, NC-GYM-CARD-RULES-AUTH-035, NC-GYM-CARD-RULES-AUTH-037, NC-GYM-CARD-RULES-AUTH-038, NC-GYM-CARD-RULES-AUTH-040
#[test]
#[ignore = "needs lane wire"]
fn a_first_record_leg_writes_its_fields_whatever_the_state_the_response_and_the_clearing_bit() {
    let mut rig = Rig::small();
    let slot = rig.world.approval(A, 7);
    for shape in Approval::settled_shapes() {
        // Bits 2 to 7 of `legs` are never set by the rules; if they are, they stay.
        for legs in [0, 2, 0b1010_1000, 0b1111_1110] {
            let before = Approval { legs, clearing_amount: 444, clearing_s: 555, ..shape };
            rig.table.write_slot(slot, &before.bytes());
            assert_eq!(rig.apply(&record_leg(&rig.world, 99_999_999)), Fate::Dropped);
            let expected = Approval {
                legs: legs | 1,
                mcc: 0xFFFE,
                request_amount: 99_999_999,
                request_s: LEG_SECOND,
                merchant: 0xDEAD_BEEF,
                ..before
            };
            assert_eq!(rig.table.read_slot(slot), expected.bytes(), "{before:?}");
        }
    }
}

// @spec NC-GYM-CARD-RULES-AUTH-036, NC-GYM-CARD-RULES-AUTH-044, NC-GYM-CARD-RULES-WIRE-016
#[test]
#[ignore = "needs lane wire"]
fn the_stored_second_counts_whole_seconds_from_open_ns_and_is_truncated() {
    let w = World::small();
    // 61 days, the day before the range included, are 5,270,400 seconds.
    for (after_open, second) in [
        (0, 0),
        (1, 0),
        (SECOND - 1, 0),
        (SECOND, 1),
        (DAY - 1, 86_399),
        (DAY, 86_400),
        (120_600 * SECOND + 999_999_999, 120_600),
        (61 * DAY - 1, 5_270_399),
    ] {
        for (kind, at) in [(AUTH_RECORD, 8), (CLEARING, 20)] {
            let mut rig = Rig::new(w);
            let r = edited(&w.leg(kind, A, 7, 100), |r| r.timestamp_ns = w.open_ns() + after_open);
            let (_, _, slot) = rig.slots_around(&r);
            assert_eq!(u32_at(&slot, at), second, "kind {kind}, {after_open} ns after OPEN_NS");
        }
    }
}

// @spec NC-GYM-CARD-RULES-AUTH-039, NC-GYM-CARD-RULES-AUTH-040
#[test]
#[ignore = "needs lane wire"]
fn a_second_record_leg_changes_nothing_whatever_it_carries() {
    let mut rig = Rig::small();
    let w = rig.world;
    let slot = w.approval(A, 7);
    rig.apply(&w.leg(AUTH_RECORD, A, 7, 100));
    let first = rig.table.read_slot(slot);
    assert_eq!(first[0], 1);
    let later = edited(&record_leg(&w, 100), |r| r.timestamp_ns += DAY);
    for r in [w.leg(AUTH_RECORD, A, 7, 100), w.leg(AUTH_RECORD, A, 7, 101), record_leg(&w, 99_999_999), later] {
        assert_eq!(rig.apply(&r), Fate::Dropped);
        assert_eq!(rig.table.read_slot(slot), first);
    }
    for shape in Approval::settled_shapes() {
        for legs in [1, 3, 0xFF] {
            let before = Approval { legs, ..shape }.bytes();
            rig.table.write_slot(slot, &before);
            assert_eq!(rig.apply(&record_leg(&w, 5)), Fate::Dropped);
            assert_eq!(rig.table.read_slot(slot), before);
        }
    }
}

// @spec NC-GYM-CARD-RULES-AUTH-041
#[test]
#[ignore = "needs lane wire"]
fn a_record_leg_with_another_issuer_is_applied_as_if_the_issuer_matched() {
    let w = World::small();
    let run = |issuer: u16| {
        let mut rig = Rig::new(w);
        rig.put_auth(A, mid_window());
        let fate = rig.apply(&edited(&w.leg(AUTH_RECORD, A, 7, 100), |r| set_u16(r, 14, issuer)));
        (fate, rig.table.as_bytes().to_vec())
    };
    let matching = run(3);
    let slot = w.approval(A, 7) as usize * 64;
    assert_eq!(matching.1[slot], 1, "the leg was applied");
    for issuer in [0, 1, 2, 4, u16::MAX] {
        assert!(run(issuer) == matching, "issuer {issuer}");
    }
}

// @spec NC-GYM-CARD-RULES-AUTH-042, NC-GYM-CARD-RULES-AUTH-043, NC-GYM-CARD-RULES-AUTH-045, NC-GYM-CARD-RULES-AUTH-047
#[test]
#[ignore = "needs lane wire"]
fn a_first_clearing_writes_its_fields_whatever_the_state_the_response_and_the_record_bit() {
    let mut rig = Rig::small();
    let w = rig.world;
    let slot = w.approval(A, 7);
    let r = edited(&w.leg(CLEARING, A, 7, 99_999_999), |r| {
        set_u32(r, 8, 0xDEAD_BEEF);
        set_u16(r, 12, 0xFFFE);
        set_u16(r, 14, 0xABCD);
    });
    for shape in Approval::settled_shapes() {
        for legs in [0, 1, 0b1010_1000, 0b1111_1101] {
            let before = Approval { legs, mcc: 1, request_amount: 2, request_s: 3, merchant: 4, ..shape };
            rig.table.write_slot(slot, &before.bytes());
            assert_eq!(rig.apply(&r), Fate::Dropped);
            let expected = Approval { legs: legs | 2, clearing_amount: 99_999_999, clearing_s: LEG_SECOND, ..before };
            assert_eq!(rig.table.read_slot(slot), expected.bytes(), "{before:?}");
        }
    }
}

// @spec NC-GYM-CARD-RULES-AUTH-046, NC-GYM-CARD-RULES-AUTH-047
#[test]
#[ignore = "needs lane wire"]
fn a_second_presentment_changes_nothing_whatever_its_amount() {
    let mut rig = Rig::small();
    let w = rig.world;
    let slot = w.approval(A, 7);
    for shape in Approval::settled_shapes() {
        for legs in [2, 3, 0xFF] {
            let before = Approval { legs, clearing_amount: 100, clearing_s: 9, ..shape }.bytes();
            rig.table.write_slot(slot, &before);
            for amount in [1, 100, 99_999_999] {
                assert_eq!(rig.apply(&w.leg(CLEARING, A, 7, amount)), Fate::Dropped);
                assert_eq!(rig.table.read_slot(slot), before);
            }
        }
    }
}

// ---- nothing else ----

// @spec NC-GYM-CARD-RULES-AUTH-048, NC-GYM-CARD-RULES-WIRE-112, NC-GYM-CARD-RULES-WIRE-113, NC-GYM-CARD-RULES-WIRE-114
#[test]
#[ignore = "needs lane wire"]
fn an_accepted_leg_changes_only_the_bytes_the_rules_list_for_its_kind() {
    // Bit b: byte b may change. ACCOUNT_OPEN 0, 1, 8 to 15, 24 to 27; AUTH_DECIDE 4, 5, 16 to 23, 28 to 31;
    // AUTH_RECORD 0, 2 to 15; CLEARING 0, 16 to 23.
    let allowed: [u64; 4] = [0x0F00_FF03, 0xF0FF_0030, 0x0000_FFFD, 0x00FF_0001];
    // Byte 5 is the high byte of `window_next`, which forty requests per account never reach.
    let reachable: [u64; 4] = [0x0F00_FF03, 0xF0FF_0010, 0x0000_FFFD, 0x00FF_0001];
    let mut rng = SplitMix64::new(48);
    let mut rig = Rig::small();
    let w = rig.world;
    let mut changed = [0u64; 4];
    for _ in 0..40_000 {
        let kind = pick(&mut rng, &KINDS);
        let (a, n) = (below(&mut rng, 5), below(&mut rng, 40));
        let r = edited(&w.record(kind, a, n, 1 + i64::from(below(&mut rng, 99_999_999))), |r| {
            r.timestamp_ns = w.open_ns() + rng.next() % (w.end_ns() - w.open_ns());
            if kind != ACCOUNT_OPEN {
                set_u32(r, 8, rng.next() as u32);
                set_u16(r, 12, rng.next() as u16);
                set_u16(r, 14, (rng.next() % 5) as u16);
            }
        });
        let mut slot = any_slot(&mut rng);
        if rng.next() % 4 == 0 {
            // An open-to-buy just below zero, so that an opening carries into every byte of it, and a low `window_next`.
            slot[0] = u8::from(kind == AUTH_DECIDE);
            slot[4..6].fill(0);
            slot[8..16].fill(0xFF);
        }
        rig.table.write_slot(r.domain_id, &slot);
        let (fate, before, after) = rig.slots_around(&r);
        assert_ne!(fate, Fate::Rejected, "the record is well addressed");
        assert!(fate == Fate::Dropped || kind == AUTH_DECIDE, "kind {kind} was emitted");
        for b in (0..64).filter(|&b| before[b] != after[b]) {
            changed[usize::from(kind) - 1] |= 1 << b;
        }
    }
    for k in 0..4 {
        let (kind, changed) = (KINDS[k], changed[k]);
        assert_eq!(changed & !allowed[k], 0, "kind {kind} changed bytes outside its list: {changed:#x}");
        assert_eq!(changed & reachable[k], reachable[k], "kind {kind}: some byte of the list never changed: {changed:#x}");
    }
}

// @spec NC-GYM-CARD-RULES-WIRE-115
#[test]
#[ignore = "needs lane wire"]
fn the_request_number_comes_from_the_approval_slot_id_for_every_request_of_every_account() {
    let mut rig = Rig::small();
    let w = rig.world;
    for a in 0..5 {
        for n in 0..40u32 {
            let base = n.saturating_sub(5) as u16;
            rig.put_auth(a, Auth { window_base: base, ..Auth::open(50_000) });
            assert_eq!(rig.apply(&w.leg(AUTH_DECIDE, a, n, 100)), Fate::Emitted, "account {a}, request {n}");
            let auth = rig.auth(a);
            assert_eq!((u32::from(auth.window_next), auth.decision_log), (n + 1, 1 << (4 * (n - u32::from(base)))), "account {a}, request {n}");
        }
    }
}

// @spec NC-GYM-CARD-RULES-WIRE-017, NC-GYM-CARD-RULES-WIRE-018
#[test]
#[ignore = "needs lane wire"]
fn neither_sequence_id_nor_timestamp_changes_what_a_decision_leg_or_an_opening_does() {
    let w = World::small();
    for r in [w.leg(AUTH_DECIDE, A, 12, 49_300), w.leg(AUTH_DECIDE, A, 12, 49_301), w.opening(1, 50_000, 15)] {
        let run = |sequence_id: u64, timestamp_ns: u64| {
            let mut rig = Rig::with_auth(A, mid_window());
            let fate = rig.apply(&edited(&r, |r| (r.sequence_id, r.timestamp_ns) = (sequence_id, timestamp_ns)));
            (fate, rig.table.as_bytes().to_vec())
        };
        let reference = run(1, w.open_ns());
        for (sequence_id, ts) in [(0, w.open_ns()), (u64::MAX, w.open_ns()), (1, w.end_ns() - 1), (7, w.open_ns() + DAY)] {
            assert!(run(sequence_id, ts) == reference, "sequence_id {sequence_id}, time {ts}");
        }
    }
}
