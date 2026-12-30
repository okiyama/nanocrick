// lane: world-gen
//! Unit tests of the generator's own files: the keyed draws, the population, the purchases and the order
//! of the stream before it is encoded. They need no other lane. The bytes are tested in `tests/world-gen.rs`.

use super::super::draw::{Concern, Draws};
use super::super::population::{account, merchant};
use super::super::files::{Files, OutFile};
use super::super::purchases::largest_count;
use super::super::{
    ActivityClass, Behaviour, Category, HoldParams, LateFeeParams, LimitBand, LimitParams, ModelAnswer, PayerClass, PaymentParams, ReferenceModel, Rules, StatementAsked, WorldCounts, WorldError,
    WorldParams,
};
use super::{generate_through, generate_with_files, play, Event, Listener, GENERATOR_VERSION};
use expected::*;
use nc_datagen::splitmix64_once;
use std::cell::RefCell;
use std::collections::{BTreeMap, BTreeSet};
use std::io;
use std::path::{Path, PathBuf};
use std::rc::Rc;

#[path = "gen_expected.rs"]
mod expected;
#[path = "pay_tests.rs"]
mod payments;

/// A closure hears a version 1 world, which asks for no statement.
impl<F: FnMut(&Event) -> Result<bool, WorldError>> Listener for F {
    fn tell(&mut self, event: &Event) -> Result<bool, WorldError> {
        self(event)
    }
    fn statement(&mut self, account: u32) -> Option<StatementAsked> {
        panic!("a version 1 world asks for the statement of account {account}")
    }
}

fn flat(event: &Event) -> Want {
    match *event {
        Event::Tick { number, at_ns } => Want { rank: TICK, at_ns, sequence: number, ..NOTHING },
        Event::Checkpoint { epoch, at_ns } => Want { rank: CHECKPOINT, at_ns, sequence: epoch, ..NOTHING },
        Event::Open { message, at_ns, account, holder } => {
            Want { rank: OPEN, at_ns, sequence: message, account, value: holder.limit, cycle_day: holder.cycle_day, ..NOTHING }
        }
        Event::Request { message, number, mcc, attempt } => Want {
            rank: REQUEST,
            at_ns: attempt.time_ms * MS_NS,
            sequence: message,
            account: attempt.account,
            number,
            value: attempt.amount,
            merchant: attempt.merchant,
            mcc,
            ..NOTHING
        },
        Event::Clearing { message, at_ns, number, mcc, attempt } => Want {
            rank: CLEARING,
            at_ns,
            sequence: message,
            account: attempt.account,
            number,
            value: attempt.amount,
            merchant: attempt.merchant,
            mcc,
            ..NOTHING
        },
        Event::Payment { message, at_ns, account, number, amount } => {
            Want { rank: PAYMENT, at_ns, sequence: message, account, number: u32::from(number), value: amount, ..NOTHING }
        }
        Event::Limit { message, at_ns, account, limit } => Want { rank: LIMIT, at_ns, sequence: message, account, value: limit, ..NOTHING },
        Event::End { at_ns } => Want { rank: END, at_ns, ..NOTHING },
    }
}

/// The generator's stream when the model approves `approve(account, number)`, and its counts.
fn told(p: &WorldParams, approve: &dyn Fn(u32, u32) -> bool) -> (Vec<Event>, WorldCounts) {
    let mut events = Vec::new();
    let counts = play(p, &mut |event: &Event| {
        events.push(*event);
        Ok(match event {
            Event::Request { number, attempt, .. } => approve(attempt.account, *number),
            _ => false,
        })
    });
    (events, counts.expect("the parameters are accepted and nothing fails"))
}

fn flat_told(p: &WorldParams, approve: &dyn Fn(u32, u32) -> bool) -> Vec<Want> {
    told(p, approve).0.iter().map(flat).collect()
}

/// The attempts the generator made requests of, with their request numbers, in stream order.
fn told_requests(p: &WorldParams) -> Vec<(Purchase, u32)> {
    let requests = told(p, &|_, _| false).0;
    requests
        .iter()
        .filter_map(|e| match e {
            Event::Request { number, attempt: x, .. } => Some((
                Purchase { time_ms: x.time_ms, account: x.account, key_day: x.key_day, candidate: x.candidate, merchant: x.merchant, amount: x.amount },
                *number,
            )),
            _ => None,
        })
        .collect()
}

fn of_rank(events: &[Want], rank: u8) -> Vec<Want> {
    events.iter().copied().filter(|w| w.rank == rank).collect()
}

fn days(p: &WorldParams) -> std::ops::RangeInclusive<u32> {
    p.start_date..=p.end_date
}

fn is_burst(p: &WorldParams, x: &Purchase) -> bool {
    x.candidate >= p.candidates_per_day
}

// ---- keyed draws

// @spec NC-GYM-CARD-WORLD-013
#[test]
fn a_draw_stream_is_seeded_by_folding_the_seed_the_concern_and_every_key_component_through_splitmix() {
    assert_eq!(splitmix64_once(0), 0xE220_A839_7B1D_CDAF);
    // Worked out by a separate program from the text of the requirement, for the seed of the slice.
    let known: [(Concern, &[u64], [u64; 3]); 4] = [
        (Concern::Class, &[], [0x5B8D_EB9C_6E34_D232, 0x4BB0_72F4_B538_5148, 0xD468_6B16_6FCE_B820]),
        (Concern::Limit, &[0], [0x9A4E_6002_AF91_6551, 0x28ED_EC94_79A0_81AB, 0x8AD8_8667_109E_1BC2]),
        (Concern::Purchase, &[41, 21_190, 3], [0xD3CC_7A4A_F48C_E147, 0xF0B7_667B_9908_3740, 0x4D57_5FD6_5BD0_E9E8]),
        (Concern::Mutation, &[33, 0], [0xF7A7_AF47_FF94_9D04, 0xEB3A_0A9A_2165_B477, 0xEED7_FBC5_B540_6A1F]),
    ];
    for (concern, key, raw) in known {
        let mut draws = Draws::new(0x4341_5244_5945_4152, concern, key);
        for value in raw {
            assert_eq!(draws.below(u64::MAX), value, "{concern:?} {key:?}");
        }
    }
    // The largest seed and the largest components are folded like any other.
    let mut draws = Draws::new(u64::MAX, Concern::Basket, &[u64::MAX, 0, u64::from(u32::MAX)]);
    assert_eq!(draws.below(1 << 40), stream(u64::MAX, &[6, u64::MAX, 0, u64::from(u32::MAX)]).next() % (1 << 40));
}

// @spec NC-GYM-CARD-WORLD-014
#[test]
fn below_is_the_remainder_of_one_draw_and_consumes_a_draw_also_when_only_zero_is_possible() {
    let mut draws = Draws::new(9, Concern::Burst, &[1, 2]);
    let mut raw = stream(9, &[7, 1, 2]);
    for n in [1, 2, 1, 1000, 3_600_000, 1, u64::MAX, 1 << 63, 7] {
        assert_eq!(draws.below(n), raw.next() % n, "below({n})");
    }
}

// @spec NC-GYM-CARD-WORLD-015
#[test]
fn weighted_picks_the_first_row_whose_cumulative_weight_exceeds_one_draw() {
    let mut seen = BTreeSet::new();
    for key in 0..200 {
        let mut draws = Draws::new(5, Concern::Class, &[key]);
        let mut raw = stream(5, &[3, key]);
        let x = raw.next() % 6;
        assert_eq!(draws.weighted([3u32, 1, 2].into_iter()), [0, 0, 0, 1, 2, 2][x as usize], "remainder {x}");
        seen.insert(x);
        assert_eq!(draws.weighted([7u32].into_iter()), 0);
        raw.next();
        assert_eq!(draws.below(1_000_000), raw.next() % 1_000_000, "each choice takes one draw");
    }
    assert_eq!(seen.len(), 6, "every remainder occurs");
    // 64 rows of the greatest weight.
    let mut draws = Draws::new(6, Concern::Merchant, &[0]);
    assert_eq!(draws.weighted([1_000_000u32; 64].into_iter()) as u64, stream(6, &[4, 0]).next() % 64_000_000 / 1_000_000);
}

// @spec NC-GYM-CARD-WORLD-016
#[test]
fn chance_is_true_exactly_below_its_permille_and_takes_one_draw_also_when_it_is_certain() {
    let mut at_the_edge = BTreeSet::new();
    for key in 0..20_000 {
        let mut raw = stream(1, &[8, key]);
        let x = raw.next() % 1000;
        if (299..=300).contains(&x) || key < 50 {
            at_the_edge.insert(x);
            let mut draws = Draws::new(1, Concern::Clearing, &[key]);
            assert_eq!(draws.chance(300), x < 300, "remainder {x}");
            assert!(!draws.chance(0));
            assert!(draws.chance(1000));
            raw.next();
            raw.next();
            assert_eq!(draws.below(1 << 50), raw.next() % (1 << 50));
        }
    }
    assert!(at_the_edge.contains(&299) && at_the_edge.contains(&300), "both sides of the bound occur");
}

// @spec NC-GYM-CARD-WORLD-017
#[test]
fn every_decision_of_the_world_comes_from_the_concern_key_and_draw_the_table_gives() {
    use Concern::*;
    let numbers = [Limit, Cycle, Class, Merchant, Purchase, Basket, Burst, Clearing, Mutation].map(|c| c as u64);
    assert_eq!(numbers, [1, 2, 3, 4, 5, 6, 7, 8, 9]);
    let unlike_the_defaults = WorldParams {
        seed: 77,
        start_date: JAN_1 + 30,
        end_date: JAN_1 + 33,
        issuers: 3,
        limit_bands: vec![LimitBand { weight: 1, low: 1, high: 99_999_999 }, LimitBand { weight: 2, low: 5, high: 5 }],
        limit_step: 7,
        activity_classes: vec![ActivityClass { weight: 1, rate: 0 }, ActivityClass { weight: 3, rate: 5_000 }],
        candidates_per_day: 5,
        burst_size_max: 60,
        burst_gap_max_s: 1_000,
        submission_step_s: 1,
        clearing_lag_weights: vec![1, 1],
        prompt_max_s: 86_400,
        ..small()
    };
    let on = |start_date, end_date| WorldParams { start_date, end_date, ..small() };
    let worlds = [
        small(),
        unlike_the_defaults,
        midnight_clearings(),
        burst_across(JAN_1),
        burst_across(JAN_1 + 1),
        // The ends of the accepted dates, a 29 February and a turn of the year.
        on(10_957, 10_959),
        on(47_479, 47_481),
        on(JAN_1 + 57, JAN_1 + 60),
        on(JAN_1 + 364, JAN_1 + 367),
    ];
    for p in worlds {
        let (want, beyond) = events(&p, &mixed);
        assert!(beyond > 0, "the world exercises the end of the range");
        let (got, counts) = told(&p, &mixed);
        assert_eq!(got.len(), want.len());
        for (i, (got, want)) in got.iter().zip(&want).enumerate() {
            assert_eq!(flat(got), *want, "event {i}");
        }
        assert_eq!(counts.clearings_beyond_range, beyond);
    }
}

// @spec NC-GYM-CARD-WORLD-017, NC-GYM-CARD-WORLD-032, NC-GYM-CARD-WORLD-043
#[test]
fn the_default_world_makes_the_number_of_requests_that_the_design_prints_whatever_the_model_answers() {
    // `requests`, `records_tick`, `records_checkpoint` and `records_account_open` of `world-design.md` §6.1.
    for approve in [false, true] {
        let (events, counts) = told(&slice(), &|_, _| approve);
        let events: Vec<Want> = events.iter().map(flat).collect();
        assert_eq!([REQUEST, TICK, CHECKPOINT, OPEN, END].map(|rank| of_rank(&events, rank).len()), [30_131, 745, 32, 1000, 1]);
        assert_eq!(counts.requests, 30_131);
    }
}

// @spec NC-GYM-CARD-WORLD-018
#[test]
fn a_world_that_starts_later_makes_the_same_purchases_on_the_days_both_worlds_have() {
    let early = small();
    let late = WorldParams { start_date: early.start_date + 2, ..early.clone() };
    let shared: Vec<Purchase> = told_requests(&early).into_iter().map(|(x, _)| x).filter(|x| x.key_day >= late.start_date).collect();
    assert!(shared.len() > 50 && shared.iter().any(|x| is_burst(&early, x)), "both sources occur in the shared days");
    assert_eq!(told_requests(&late).into_iter().map(|(x, _)| x).collect::<Vec<_>>(), shared);
}

fn by_account(p: &WorldParams) -> BTreeMap<u32, Vec<(Purchase, u32)>> {
    let mut map: BTreeMap<u32, Vec<(Purchase, u32)>> = BTreeMap::new();
    for (x, n) in told_requests(p) {
        map.entry(x.account).or_default().push((x, n));
    }
    map
}

// @spec NC-GYM-CARD-WORLD-019, NC-GYM-CARD-WORLD-202
#[test]
fn more_accounts_leave_the_attempts_and_request_numbers_of_the_existing_accounts_as_they_were() {
    let few = small();
    let many = WorldParams { accounts: 19, ..few.clone() };
    let (before, mut after) = (by_account(&few), by_account(&many));
    assert_eq!(before.len(), 7);
    assert!(after.len() > 7, "the added accounts buy something too");
    after.retain(|a, _| *a < 7);
    assert_eq!(after, before);
}

// @spec NC-GYM-CARD-WORLD-020, NC-GYM-CARD-WORLD-202
#[test]
fn a_later_end_leaves_every_attempt_and_request_number_before_the_old_end_as_it_was() {
    // Purchases around midnight, so that bursts of the last day run past the old end.
    let short = WorldParams { hour_weights: hours(&[23]), burst_gap_max_s: 1_000, ..small() };
    for approvals in [short.approvals_per_account, 2_000] {
        let long = WorldParams { end_date: short.end_date + 3, approvals_per_account: approvals, ..short.clone() };
        let (before, after) = (told_requests(&short), told_requests(&long));
        let crossing = after.iter().filter(|(x, _)| x.time_ms >= end_ms(&short) && x.key_day <= short.end_date).count();
        assert!(crossing > 0, "a burst that the old end cut goes on in the longer range");
        let kept: Vec<_> = after.into_iter().filter(|(x, _)| x.time_ms < end_ms(&short)).collect();
        assert_eq!(kept, before);
    }
}

// @spec NC-GYM-CARD-WORLD-021, NC-GYM-CARD-WORLD-202
#[test]
fn period_approvals_per_account_and_issuers_change_no_attempt_and_no_request_number() {
    let p = small();
    let before = told_requests(&p);
    assert_eq!(before, requests(&p));
    for other in [
        WorldParams { settlement_period_s: 60, ..p.clone() },
        WorldParams { settlement_period_s: 86_400, ..p.clone() },
        WorldParams { approvals_per_account: 65_535, ..p.clone() },
        WorldParams { issuers: 1, ..p.clone() },
        WorldParams { issuers: 65_535, ..p.clone() },
    ] {
        assert_eq!(told_requests(&other), before);
    }
}

// @spec NC-GYM-CARD-WORLD-203
#[test]
fn an_accounts_attempts_depend_on_no_other_account_period_or_plan() {
    let one = WorldParams { accounts: 1, ..small() };
    let other = WorldParams { accounts: 30, settlement_period_s: 3600, approvals_per_account: 999, issuers: 9, ..small() };
    let (one, other) = (by_account(&one), by_account(&other));
    assert!(one[&0].len() > 5);
    assert_eq!(one[&0], other[&0]);
    // And the last account of a world is the same account in the middle of a larger one.
    let seven = by_account(&small());
    assert_eq!(seven[&6], other[&6]);
}

// ---- accounts and merchants

// @spec NC-GYM-CARD-WORLD-024, NC-GYM-CARD-WORLD-025, NC-GYM-CARD-WORLD-026
#[test]
fn limits_cycle_days_and_rates_of_the_default_world_are_the_ones_worked_out_by_hand() {
    // From a separate program written from §3.1 and §4.1.
    for (a, limit, cycle_day, rate) in
        [(0, 230_000, 6, 300), (1, 1_030_000, 19, 4_000), (2, 2_240_000, 1, 1_200), (3, 760_000, 17, 1_200), (999, 80_000, 25, 4_000)]
    {
        let got = account(&slice(), a);
        assert_eq!((got.limit, got.cycle_day, got.rate), (limit, cycle_day, rate), "account {a}");
    }
}

// @spec NC-GYM-CARD-WORLD-024
#[test]
fn a_credit_limit_is_the_bands_low_end_plus_whole_steps_and_never_above_the_band() {
    // Widths that are no multiple of the step, a band of one value, a step wider than a band.
    let bands = vec![
        LimitBand { weight: 1, low: 100, high: 129 },
        LimitBand { weight: 1, low: 500, high: 500 },
        LimitBand { weight: 1, low: 1_000, high: 1_005 },
    ];
    let p = WorldParams { limit_bands: bands, limit_step: 10, ..slice() };
    let mut seen = BTreeSet::new();
    for a in 0..400 {
        let limit = account(&p, a).limit;
        assert_eq!(limit, expected::account(&p, a).0, "account {a}");
        seen.insert(limit);
    }
    assert_eq!(seen.into_iter().collect::<Vec<_>>(), [100, 110, 120, 500, 1_000]);
}

// @spec NC-GYM-CARD-WORLD-025
#[test]
fn a_cycle_day_lies_in_its_range_with_both_ends_reached() {
    let p = WorldParams { cycle_day_min: 5, cycle_day_max: 7, ..slice() };
    let seen: BTreeSet<u8> = (0..200)
        .map(|a| {
            let day = account(&p, a).cycle_day;
            assert_eq!(u64::from(day), 5 + stream(p.seed, &[2, u64::from(a)]).next() % 3);
            day
        })
        .collect();
    assert_eq!(seen.into_iter().collect::<Vec<_>>(), [5, 6, 7]);
    let fixed = WorldParams { cycle_day_min: 28, cycle_day_max: 28, ..slice() };
    assert!((0..50).all(|a| account(&fixed, a).cycle_day == 28));
}

// @spec NC-GYM-CARD-WORLD-026
#[test]
fn an_accounts_purchase_rate_is_the_rate_of_its_drawn_activity_class() {
    let p = slice();
    let mut seen = BTreeSet::new();
    for a in 0..200 {
        let row = row(&[60, 30, 10], stream(p.seed, &[3, u64::from(a)]).next());
        assert_eq!(account(&p, a).rate, [300, 1_200, 4_000][row], "account {a}");
        seen.insert(row);
    }
    assert_eq!(seen.len(), 3, "every class occurs");
}

// @spec NC-GYM-CARD-WORLD-027, NC-GYM-CARD-WORLD-028, NC-GYM-CARD-WORLD-029
#[test]
fn every_account_is_opened_once_in_account_order_one_period_before_the_range_and_before_the_first_tick() {
    for period in [60, 21_600, 86_400] {
        let p = WorldParams { settlement_period_s: period, ..small() };
        let events = flat_told(&p, &|_, _| true);
        let at_ns = (u64::from(JAN_1) * 86_400 - u64::from(period)) * 1_000_000_000;
        for a in 0..7 {
            let (value, cycle_day, _) = expected::account(&p, a);
            let want = Want { rank: OPEN, at_ns, sequence: u64::from(a) + 1, account: a, value, cycle_day, ..NOTHING };
            assert_eq!(events[a as usize], want);
        }
        assert_eq!(events[7].rank, TICK, "nothing but the openings stands before the first TICK");
        assert_eq!(of_rank(&events, OPEN).len(), 7);
    }
}

// @spec NC-GYM-CARD-WORLD-030, NC-GYM-CARD-WORLD-031
#[test]
fn a_merchants_category_and_submission_time_are_the_two_draws_of_its_stream() {
    let p = slice();
    // From a separate program written from §3.1 and §4.2.
    for (m, mcc, low, high, submission_s) in
        [(0, 5812, 800, 12_000, 39_600), (1, 5411, 500, 20_000, 54_000), (2, 5411, 500, 20_000, 31_500), (499, 4111, 200, 1_000, 68_400)]
    {
        let got = merchant(&p, m);
        assert_eq!((got.mcc, got.low, got.high, got.submission_s), (mcc, low, high, submission_s), "merchant {m}");
    }
    let mut categories = BTreeSet::new();
    for m in 0..500 {
        let got = merchant(&p, m);
        assert_eq!((got.mcc, got.low, got.high, got.submission_s), expected::merchant(&p, m), "merchant {m}");
        categories.insert(got.mcc);
    }
    assert_eq!(categories.len(), 8, "every category occurs");
    let midnight = WorldParams { submission_step_s: 86_400, ..slice() };
    assert!((0..50).all(|m| merchant(&midnight, m).submission_s == 0));
}

// ---- purchase attempts

// @spec NC-GYM-CARD-WORLD-032
#[test]
fn a_candidate_becomes_a_purchase_exactly_when_its_first_draw_is_below_the_class_rate() {
    let p = small();
    let got: BTreeSet<_> =
        told_requests(&p).into_iter().filter(|(x, _)| !is_burst(&p, x)).map(|(x, _)| (x.account, x.key_day, x.candidate)).collect();
    let mut want = BTreeSet::new();
    for a in 0..p.accounts {
        for day in days(&p) {
            for j in 0..24 {
                if stream(p.seed, &[5, u64::from(a), u64::from(day), u64::from(j)]).next() % 24_000 < u64::from(expected::account(&p, a).2) {
                    want.insert((a, day, j));
                }
            }
        }
    }
    assert!(want.len() > 20);
    assert_eq!(got, want);
    // The two ends of the accepted rates: no purchase, and every candidate of every day.
    for (rate, count) in [(0, 0), (24_000, 7 * 6 * 24)] {
        let p = WorldParams { activity_classes: vec![ActivityClass { weight: 1, rate }], burst_permille: 0, ..small() };
        assert_eq!(told_requests(&p).len(), count, "rate {rate}");
    }
}

// @spec NC-GYM-CARD-WORLD-033, NC-GYM-CARD-WORLD-034
#[test]
fn an_ordinary_purchase_has_the_drawn_hour_and_millisecond_of_its_day_and_its_own_merchant() {
    let p = small();
    let ordinary: Vec<Purchase> = told_requests(&p).into_iter().map(|(x, _)| x).filter(|x| !is_burst(&p, x)).collect();
    assert!(ordinary.len() > 20);
    for x in ordinary {
        let key = [u64::from(x.account), u64::from(x.key_day), u64::from(x.candidate)];
        let mut s = stream(p.seed, &[5, key[0], key[1], key[2]]);
        s.next();
        let hour = row(&p.hour_weights, s.next()) as u64;
        assert_eq!(x.time_ms, key[1] * 86_400_000 + hour * 3_600_000 + s.next() % 3_600_000, "{x:?}");
        assert_eq!(u64::from(x.merchant), stream(p.seed, &[6, key[0], key[1], key[2]]).next() % 40, "{x:?}");
    }
}

/// The bursts the generator made: their attempts by candidate, by account and key day.
fn told_bursts(p: &WorldParams) -> BTreeMap<(u32, u32), Vec<Purchase>> {
    let mut map: BTreeMap<(u32, u32), Vec<Purchase>> = BTreeMap::new();
    for (x, _) in told_requests(p) {
        if is_burst(p, &x) {
            map.entry((x.account, x.key_day)).or_default().push(x);
        }
    }
    map.values_mut().for_each(|b| b.sort_by_key(|x| x.candidate));
    map
}

// @spec NC-GYM-CARD-WORLD-035
#[test]
fn a_burst_starts_exactly_on_the_account_days_whose_first_burst_draw_says_so() {
    for (permille, least, most) in [(0, 0, 0), (400, 5, 37), (1000, 42, 42)] {
        let p = WorldParams { burst_permille: permille, ..small() };
        let mut want = BTreeSet::new();
        for a in 0..7u32 {
            for day in days(&p) {
                if stream(p.seed, &[7, u64::from(a), u64::from(day)]).next() % 1000 < u64::from(permille) {
                    want.insert((a, day));
                }
            }
        }
        assert!((least..=most).contains(&want.len()));
        assert_eq!(told_bursts(&p).into_keys().collect::<BTreeSet<_>>(), want, "permille {permille}");
    }
}

/// Bursts late in the day with wide gaps: many run past midnight.
fn late_bursts() -> WorldParams {
    WorldParams { hour_weights: hours(&[23]), burst_permille: 1000, burst_gap_max_s: 400, ..small() }
}

// @spec NC-GYM-CARD-WORLD-036
#[test]
fn a_burst_has_its_drawn_size_between_the_two_bounds_and_reaches_both() {
    for (min, max) in [(2, 4), (1, 1), (17, 19)] {
        let p = WorldParams { burst_size_min: min, burst_size_max: max, hour_weights: hours(&[9]), burst_permille: 1000, ..small() };
        let mut seen = BTreeSet::new();
        for ((a, day), burst) in told_bursts(&p) {
            let mut s = stream(p.seed, &[7, u64::from(a), u64::from(day)]);
            s.next();
            assert_eq!(burst.len() as u64, u64::from(min) + s.next() % u64::from(max - min + 1), "account {a}, day {day}");
            seen.insert(burst.len() as u32);
        }
        assert_eq!(seen.into_iter().collect::<Vec<_>>(), (min..=max).collect::<Vec<_>>());
    }
}

// @spec NC-GYM-CARD-WORLD-037, NC-GYM-CARD-WORLD-038, NC-GYM-CARD-WORLD-039, NC-GYM-CARD-WORLD-040
#[test]
fn a_burst_runs_from_its_drawn_start_by_its_drawn_gaps_at_one_merchant_also_past_midnight() {
    let p = late_bursts();
    let bursts = told_bursts(&p);
    assert_eq!(bursts.len(), 42);
    let mut past_midnight = 0;
    for ((a, day), burst) in bursts {
        let mut s = stream(p.seed, &[7, u64::from(a), u64::from(day)]);
        s.next();
        let size = 2 + s.next() % 19;
        let hour = row(&p.hour_weights, s.next()) as u64;
        let mut time_ms = u64::from(day) * 86_400_000 + hour * 3_600_000 + s.next() % 3_600_000;
        let m = (s.next() % 40) as u32;
        for i in 0..size {
            if i > 0 {
                time_ms += (1 + s.next() % 400) * 1000;
            }
            let got = burst.get(i as usize);
            if time_ms >= end_ms(&p) {
                assert_eq!(got, None, "beyond the range");
                continue;
            }
            let got = got.expect("every attempt of the burst inside the range is there");
            assert_eq!((got.time_ms, got.merchant, got.candidate, got.key_day), (time_ms, m, 24 + i as u32, day));
            past_midnight += u32::from(time_ms / 86_400_000 != u64::from(day));
        }
    }
    assert!(past_midnight > 20, "attempts after midnight keep the day the burst began as their key day");
}

// @spec NC-GYM-CARD-WORLD-041, NC-GYM-CARD-WORLD-040
#[test]
fn an_amount_is_the_smaller_of_two_draws_above_the_category_low_after_a_first_draw_that_a_burst_discards() {
    let p = late_bursts();
    let (mut ordinary, mut in_burst, mut differs) = (0, 0, 0);
    for (x, _) in told_requests(&p) {
        let mut s = stream(p.seed, &[6, u64::from(x.account), u64::from(x.key_day), u64::from(x.candidate)]);
        let first = (s.next() % 40) as u32;
        let (_, low, high, _) = expected::merchant(&p, x.merchant);
        let w = (high - low + 1) as u64;
        let (a, b) = (s.next() % w, s.next() % w);
        assert_eq!(x.amount, low + a.min(b) as i64, "{x:?}");
        if is_burst(&p, &x) {
            in_burst += 1;
            differs += u32::from(first != x.merchant);
        } else {
            ordinary += 1;
        }
    }
    assert!(ordinary > 20 && in_burst > 100 && differs > 50, "{ordinary} {in_burst} {differs}");
    // A category of one amount leaves no choice and still consumes both draws.
    let one = vec![Category { code: 1, weight: 1, low: 99_999_999, high: 99_999_999 }];
    let p = WorldParams { categories: one, ..small() };
    let got = told_requests(&p);
    assert!(!got.is_empty() && got.iter().all(|(x, _)| x.amount == 99_999_999));
}

/// One account whose only purchases are a burst of 1,000 one second apart, one of them exactly at 00:00 UTC
/// of 2028-01-02; the range ends on `end_date`.
fn burst_across(end_date: u32) -> WorldParams {
    let p = WorldParams {
        accounts: 1,
        end_date,
        settlement_period_s: 86_400,
        activity_classes: vec![ActivityClass { weight: 1, rate: 0 }],
        burst_permille: 1000,
        burst_size_min: 1000,
        burst_size_max: 1000,
        burst_gap_max_s: 1,
        hour_weights: hours(&[23]),
        approvals_per_account: 2000,
        ..slice()
    };
    seed_where(&p, &|p| burst(p, 0, JAN_1).unwrap().0.contains(&(u64::from(JAN_1 + 1) * DAY_MS)))
}

// @spec NC-GYM-CARD-WORLD-042
#[test]
fn an_attempt_at_or_after_the_end_of_the_range_does_not_exist_not_even_one_exactly_at_the_end() {
    let p = burst_across(JAN_1);
    assert_eq!(end_ms(&p), u64::from(JAN_1 + 1) * DAY_MS);
    let inside = burst(&p, 0, JAN_1).unwrap().0.iter().filter(|t| **t < end_ms(&p)).count();
    assert!(inside > 0 && inside < 1000);
    let got = told_requests(&p);
    assert_eq!(got.len(), inside);
    assert_eq!(got.last().unwrap().0.time_ms, end_ms(&p) - 1000, "the attempt one second before the end is the last");
}

// ---- requests

// @spec NC-GYM-CARD-WORLD-043
#[test]
fn every_attempt_becomes_a_request_also_the_seventeenth_and_later_ones_of_an_account_in_one_window() {
    let p = WorldParams { settlement_period_s: 86_400, burst_size_min: 40, burst_size_max: 40, burst_gap_max_s: 1, burst_permille: 1000, ..small() };
    let got = told_requests(&p);
    let mut in_window: BTreeMap<(u32, u64), u32> = BTreeMap::new();
    for (x, _) in &got {
        *in_window.entry((x.account, x.time_ms / 86_400_000)).or_default() += 1;
    }
    assert!(in_window.values().any(|n| *n >= 40));
    assert_eq!(got, requests(&p));
}

// @spec NC-GYM-CARD-WORLD-044
#[test]
fn an_accounts_requests_are_numbered_from_zero_without_a_gap_over_the_whole_run() {
    let mut next = [0u32; 7];
    let mut last = 0;
    for (x, n) in told_requests(&small()) {
        assert_eq!(n, next[x.account as usize], "{x:?}");
        next[x.account as usize] += 1;
        assert!(x.time_ms >= last, "numbers follow the stream's order");
        last = x.time_ms;
    }
    assert!(next.iter().all(|n| *n > 5), "{next:?}");
}

// ---- clearings

/// Requests and clearings of the generator's stream by account and request number, with their events.
fn cleared(p: &WorldParams, approve: &dyn Fn(u32, u32) -> bool) -> (BTreeMap<(u32, u32), Want>, BTreeMap<(u32, u32), Want>, WorldCounts) {
    let (events, counts) = told(p, approve);
    let (mut asked, mut cleared) = (BTreeMap::new(), BTreeMap::new());
    for (i, w) in events.iter().map(flat).enumerate() {
        match w.rank {
            REQUEST => assert_eq!(asked.insert((w.account, w.number), w), None, "event {i}"),
            CLEARING => {
                assert!(asked.contains_key(&(w.account, w.number)), "event {i} clears a request that stands earlier");
                assert_eq!(cleared.insert((w.account, w.number), w), None, "event {i} is the only clearing of its request");
            }
            _ => {}
        }
    }
    (asked, cleared, counts)
}

// @spec NC-GYM-CARD-WORLD-056, NC-GYM-CARD-WORLD-057, NC-GYM-CARD-WORLD-058, NC-GYM-CARD-WORLD-059, NC-GYM-CARD-WORLD-062, NC-GYM-CARD-WORLD-063
#[test]
fn an_approved_request_is_cleared_once_with_its_own_contents_unless_its_clearing_falls_beyond_the_range() {
    let p = small();
    let (asked, got, counts) = cleared(&p, &mixed);
    let (mut inside, mut beyond, mut declined) = (0, 0, 0);
    for (x, n) in requests(&p) {
        let id = (x.account, n);
        let at_ms = clearing(&p, &x).1;
        if !mixed(id.0, id.1) {
            assert!(!got.contains_key(&id), "a declined request is not cleared");
            declined += 1;
        } else if at_ms >= end_ms(&p) {
            assert!(!got.contains_key(&id), "a clearing beyond the range is not written");
            beyond += 1;
        } else {
            let (r, c) = (asked[&id], got[&id]);
            assert_eq!(c, Want { rank: CLEARING, at_ns: at_ms * MS_NS, sequence: c.sequence, ..r });
            inside += 1;
        }
    }
    assert!(inside > 50 && beyond > 5 && declined > 50, "{inside} {beyond} {declined}");
    assert_eq!(got.len() as u64, inside);
    let requests = asked.len() as u64;
    assert_eq!(
        counts,
        WorldCounts {
            payments: 0,
            payments_beyond_range: 0,
            approvals_never_cleared: 0,
            limits_beyond_range: 0,
            requests,
            requests_expected_approved: inside + beyond,
            requests_expected_declined: declined,
            clearings: inside,
            clearings_beyond_range: beyond
        }
    );
}

// @spec NC-GYM-CARD-WORLD-057, NC-GYM-CARD-WORLD-063
#[test]
fn a_model_that_approves_nothing_gets_no_clearing_and_none_beyond_the_range() {
    let (asked, got, counts) = cleared(&small(), &|_, _| false);
    assert!(got.is_empty());
    let requests = asked.len() as u64;
    assert!(requests > 100);
    let want = WorldCounts { requests, requests_expected_declined: requests, ..WorldCounts::default() };
    assert_eq!(counts, want);
}

// @spec NC-GYM-CARD-WORLD-060
#[test]
fn a_prompt_clearing_follows_its_request_by_one_second_to_the_longest_delay() {
    let p = WorldParams { prompt_permille: 1000, prompt_max_s: 5, ..small() };
    let (_, got, _) = cleared(&p, &|_, _| true);
    let mut delays = BTreeSet::new();
    for (x, n) in requests(&p) {
        let mut s = stream(p.seed, &[8, u64::from(x.account), u64::from(x.key_day), u64::from(x.candidate)]);
        s.next();
        let delay = 1 + s.next() % 5;
        if x.time_ms + delay * 1000 < end_ms(&p) {
            assert_eq!(got[&(x.account, n)].at_ns, (x.time_ms + delay * 1000) * MS_NS, "{x:?}");
            delays.insert(delay);
        }
    }
    assert_eq!(delays.into_iter().collect::<Vec<_>>(), [1, 2, 3, 4, 5]);
}

// @spec NC-GYM-CARD-WORLD-060, NC-GYM-CARD-WORLD-061
#[test]
fn whether_a_clearing_is_prompt_is_decided_by_the_first_draw_of_the_attempts_own_clearing_stream() {
    let p = small();
    let (_, got, _) = cleared(&p, &|_, _| true);
    let (mut prompt, mut lagged) = (0, 0);
    for (x, n) in requests(&p) {
        let first = stream(p.seed, &[8, u64::from(x.account), u64::from(x.key_day), u64::from(x.candidate)]).next() % 1000;
        let Some(c) = got.get(&(x.account, n)) else { continue };
        let on_a_quarter_hour = c.at_ns % 900_000_000_000 == 0;
        let within_ten_minutes = c.at_ns - x.time_ms * MS_NS <= 600_000_000_000;
        if first < 300 {
            assert!(within_ten_minutes, "{x:?}");
            prompt += 1;
        } else {
            assert!(on_a_quarter_hour && c.at_ns / DAY_MS / MS_NS > x.time_ms / DAY_MS, "{x:?}");
            lagged += 1;
        }
    }
    assert!(prompt > 20 && lagged > 50, "{prompt} {lagged}");
}

// @spec NC-GYM-CARD-WORLD-061
#[test]
fn a_clearing_with_a_lag_counts_its_days_from_the_requests_own_day_not_from_the_day_its_burst_began() {
    let p = WorldParams { prompt_permille: 0, end_date: JAN_1 + 11, ..late_bursts() };
    let (_, got, _) = cleared(&p, &|_, _| true);
    let mut lags = BTreeSet::new();
    let mut after_midnight = 0;
    for (x, n) in requests(&p) {
        let mut s = stream(p.seed, &[8, u64::from(x.account), u64::from(x.key_day), u64::from(x.candidate)]);
        s.next();
        let lag = 1 + row(&[55, 30, 10, 3, 2], s.next()) as u64;
        let submission_ms = u64::from(expected::merchant(&p, x.merchant).3) * 1000;
        let at_ms = (x.time_ms / DAY_MS + lag) * DAY_MS + submission_ms;
        if at_ms < end_ms(&p) {
            assert_eq!(got[&(x.account, n)].at_ns, at_ms * MS_NS, "{x:?}");
            lags.insert(lag);
            after_midnight += u32::from(x.time_ms / DAY_MS > u64::from(x.key_day));
        }
    }
    assert_eq!(lags.into_iter().collect::<Vec<_>>(), [1, 2, 3, 4, 5]);
    assert!(after_midnight > 20);
}

/// Every clearing falls at 00:00 UTC of the day after its request: for the last day that is the end.
fn midnight_clearings() -> WorldParams {
    WorldParams { prompt_permille: 0, clearing_lag_weights: vec![1], submission_step_s: 86_400, ..small() }
}

// @spec NC-GYM-CARD-WORLD-062, NC-GYM-CARD-WORLD-063
#[test]
fn a_clearing_drawn_exactly_at_the_end_of_the_range_is_counted_as_beyond_and_not_written() {
    let p = midnight_clearings();
    let (asked, got, counts) = cleared(&p, &|_, _| true);
    let last_day_ns = u64::from(p.end_date) * DAY_MS * MS_NS;
    let on_the_last_day = asked.values().filter(|r| r.at_ns >= last_day_ns).count();
    assert!(on_the_last_day > 5);
    assert_eq!(counts.clearings_beyond_range, on_the_last_day as u64);
    assert_eq!(got.len(), asked.len() - on_the_last_day);
    assert_eq!(got.values().map(|c| c.at_ns).max(), Some(last_day_ns), "the day before clears at the last boundary but one day");
}

// ---- order and control records

// @spec NC-GYM-CARD-WORLD-064, NC-GYM-CARD-WORLD-065
#[test]
fn events_never_step_back_in_time_and_equal_times_follow_the_ranks() {
    let one_day = WorldParams {
        accounts: 1,
        end_date: JAN_1,
        settlement_period_s: 60,
        candidates_per_day: 1440,
        activity_classes: vec![ActivityClass { weight: 1, rate: 1_440_000 }],
        hour_weights: vec![1; 24],
        burst_permille: 0,
        approvals_per_account: 1440,
        prompt_permille: 1000,
        ..slice()
    };
    // Two rare cases: a request exactly on a boundary, and a request at the instant of a clearing.
    let on_a_boundary = seed_where(&one_day, &|p| requests(p).iter().any(|(x, _)| x.time_ms % 60_000 == 0));
    let with_a_clearing = seed_where(&one_day, &|p| {
        let all = requests(p);
        let clearings: BTreeSet<u64> = all.iter().map(|(x, _)| clearing(p, x).1).collect();
        all.iter().any(|(x, _)| clearings.contains(&x.time_ms))
    });
    // And the common ones: clearings on a boundary with a CHECKPOINT, and the end.
    let at_midnight = WorldParams { prompt_permille: 0, submission_step_s: 86_400, ..small() };
    let mut ties = BTreeSet::new();
    for p in [on_a_boundary, with_a_clearing, at_midnight, burst_across(JAN_1 + 1)] {
        for pair in flat_told(&p, &|_, _| true).windows(2) {
            assert!(pair[0].at_ns <= pair[1].at_ns, "{pair:?}");
            if pair[0].at_ns == pair[1].at_ns {
                assert!(pair[0].rank <= pair[1].rank, "{pair:?}");
                ties.insert((pair[0].rank, pair[1].rank));
            }
        }
    }
    for tie in [(TICK, REQUEST), (REQUEST, CLEARING), (TICK, CHECKPOINT), (CHECKPOINT, REQUEST), (CHECKPOINT, CLEARING), (CHECKPOINT, END)] {
        assert!(ties.contains(&tie), "{tie:?} is not among {ties:?}");
    }
}

// @spec NC-GYM-CARD-WORLD-066
#[test]
fn requests_of_one_instant_stand_by_account_then_key_day_then_candidate() {
    let only_bursts = WorldParams {
        accounts: 1,
        end_date: JAN_1 + 1,
        activity_classes: vec![ActivityClass { weight: 1, rate: 0 }],
        hour_weights: hours(&[0, 23]),
        burst_permille: 1000,
        burst_size_min: 1000,
        burst_size_max: 1000,
        burst_gap_max_s: 86,
        approvals_per_account: 2000,
        ..slice()
    };
    // The burst of the first day runs past midnight and meets the burst of the second at one instant.
    let two_days = seed_where(&only_bursts, &|p| {
        let (first, second) = (burst(p, 0, JAN_1).unwrap().0, burst(p, 0, JAN_1 + 1).unwrap().0);
        first[0] % 1000 == second[0] % 1000 && second.iter().any(|t| first.binary_search(t).is_ok_and(|i| i > 0 && second[0] < *t))
    });
    let every_minute = WorldParams {
        end_date: JAN_1,
        candidates_per_day: 1440,
        activity_classes: vec![ActivityClass { weight: 1, rate: 1_440_000 }],
        hour_weights: hours(&[12]),
        burst_permille: 0,
        approvals_per_account: 1440,
        ..slice()
    };
    let one_account = seed_where(&WorldParams { accounts: 1, ..every_minute.clone() }, &|p| {
        requests(p).windows(2).any(|w| w[0].0.time_ms == w[1].0.time_ms)
    });
    let many_accounts = WorldParams { accounts: 9, ..every_minute };
    let mut decided_by = BTreeSet::new();
    for p in [two_days, one_account, many_accounts] {
        let got = told_requests(&p);
        for pair in got.windows(2) {
            let (a, b) = (pair[0].0, pair[1].0);
            if a.time_ms == b.time_ms {
                assert!((a.account, a.key_day, a.candidate) < (b.account, b.key_day, b.candidate), "{pair:?}");
                decided_by.insert(if a.account != b.account { "account" } else if a.key_day != b.key_day { "key day" } else { "candidate" });
            }
        }
        assert_eq!(got, requests(&p));
    }
    assert_eq!(decided_by.len(), 3, "each of the three keys decides somewhere: {decided_by:?}");
}

// @spec NC-GYM-CARD-WORLD-067
#[test]
fn clearings_of_one_instant_stand_by_account_and_request_number() {
    let p = WorldParams { prompt_permille: 0, submission_step_s: 86_400, ..small() };
    let clearings = of_rank(&flat_told(&p, &|_, _| true), CLEARING);
    let (mut accounts, mut numbers, mut later_request_first) = (0, 0, 0);
    let times: BTreeMap<(u32, u32), u64> = requests(&p).iter().map(|(x, n)| ((x.account, *n), x.time_ms)).collect();
    for pair in clearings.windows(2).filter(|pair| pair[0].at_ns == pair[1].at_ns) {
        let (a, b) = ((pair[0].account, pair[0].number), (pair[1].account, pair[1].number));
        assert!(a < b, "{pair:?}");
        accounts += u32::from(a.0 != b.0);
        numbers += u32::from(a.0 == b.0);
        later_request_first += u32::from(times[&a] > times[&b]);
    }
    assert!(accounts > 5 && numbers > 5 && later_request_first > 0, "{accounts} {numbers} {later_request_first}");
}

// @spec NC-GYM-CARD-WORLD-068
#[test]
fn messages_of_every_kind_share_one_count_from_one_in_stream_order() {
    let events = flat_told(&small(), &mixed);
    let messages: Vec<Want> = events.into_iter().filter(|w| (OPEN..=CLEARING).contains(&w.rank)).collect();
    for rank in [OPEN, REQUEST, CLEARING] {
        assert!(messages.iter().any(|w| w.rank == rank));
    }
    for (i, w) in messages.iter().enumerate() {
        assert_eq!(w.sequence, i as u64 + 1, "{w:?}");
    }
}

// @spec NC-GYM-CARD-WORLD-069, NC-GYM-CARD-WORLD-070, NC-GYM-CARD-WORLD-071, NC-GYM-CARD-WORLD-072
#[test]
fn ticks_stand_on_every_boundary_and_a_checkpoint_directly_after_each_tick_at_midnight() {
    let start_s = u64::from(JAN_1) * 86_400;
    for (period, last_day) in [(60, 0), (3_600, 5), (43_200, 1), (86_400, 0), (86_400, 40)] {
        let p = WorldParams { settlement_period_s: period, end_date: JAN_1 + last_day, approvals_per_account: 2_000, ..small() };
        let events = flat_told(&p, &mixed);
        let ticks = of_rank(&events, TICK);
        assert_eq!(ticks.len() as u32, (last_day + 1) * (86_400 / period) + 1);
        for (k, tick) in ticks.iter().enumerate() {
            let at_ns = (start_s + k as u64 * u64::from(period)) * 1_000_000_000;
            assert_eq!(*tick, Want { rank: TICK, at_ns, sequence: k as u64 + 1, ..NOTHING });
        }
        let mut epoch = 0;
        for (i, w) in events.iter().enumerate() {
            let after_midnight_tick = i > 0 && events[i - 1].rank == TICK && events[i - 1].at_ns % (DAY_MS * MS_NS) == 0;
            assert_eq!(w.rank == CHECKPOINT, after_midnight_tick, "event {i}");
            if w.rank == CHECKPOINT {
                epoch += 1;
                assert_eq!(*w, Want { rank: CHECKPOINT, at_ns: events[i - 1].at_ns, sequence: epoch, ..NOTHING });
            }
        }
        assert_eq!(epoch, u64::from(last_day) + 2);
    }
}

// @spec NC-GYM-CARD-WORLD-073
#[test]
fn the_stream_ends_with_the_last_tick_its_checkpoint_and_one_end_of_stream_at_the_end_of_the_range() {
    for p in [small(), WorldParams { end_date: JAN_1, settlement_period_s: 86_400, ..small() }] {
        let events = flat_told(&p, &|_, _| true);
        let at_ns = end_ms(&p) * MS_NS;
        let tail: Vec<_> = events[events.len() - 3..].iter().map(|w| (w.rank, w.at_ns)).collect();
        assert_eq!(tail, [(TICK, at_ns), (CHECKPOINT, at_ns), (END, at_ns)]);
        assert_eq!(of_rank(&events, END), [Want { rank: END, at_ns, ..NOTHING }]);
    }
}

// @spec NC-GYM-CARD-WORLD-053
#[test]
fn an_error_of_the_listener_ends_the_world_at_that_event() {
    let mut heard = 0;
    let result = play(&small(), &mut |_: &Event| {
        heard += 1;
        if heard == 30 { Err(WorldError::new(70, "stop here")) } else { Ok(true) }
    });
    assert_eq!(result, Err(WorldError::new(70, "stop here")));
    assert_eq!(heard, 30);
}

// ---- the pre-pass

// @spec NC-GYM-CARD-WORLD-009
#[test]
fn the_pre_pass_finds_the_busiest_account_and_counts_no_attempt_beyond_the_range() {
    let idle = WorldParams { activity_classes: vec![ActivityClass { weight: 1, rate: 0 }], burst_permille: 0, ..small() };
    // The third has an attempt exactly at the end, which does not count.
    for p in [small(), late_bursts(), burst_across(JAN_1), idle] {
        let mut counts = [0u64; 7];
        requests(&p).iter().for_each(|(x, _)| counts[x.account as usize] += 1);
        assert_eq!(largest_count(&p), counts.into_iter().max().unwrap());
    }
}

// @spec NC-GYM-CARD-WORLD-009, NC-GYM-CARD-WORLD-010, NC-GYM-CARD-WORLD-011
#[test]
fn too_few_approvals_per_account_are_refused_with_the_number_that_suffices_or_the_news_that_none_does() {
    let p = |accounts, approvals_per_account| WorldParams { accounts, approvals_per_account, ..slice() };
    assert_eq!(p(1000, 256).check_approvals(256), Ok(()), "as many as the busiest account needs");
    assert_eq!(p(1000, 256).check_approvals(0), Ok(()));
    let numbers = |message: &str| message.split(|c: char| !c.is_ascii_digit()).map(str::to_owned).collect::<Vec<_>>();
    // (accounts, N, largest count, whether that count is an accepted value): C is 1 in January.
    // 65,536 × (2 + 1 + 65,532) + 1 is 2^32 − 65,535; one more approval slot for each account is 2^32 + 1.
    for (accounts, approvals, largest, suffices) in [
        (1000, 256, 257, true),
        (1000, 1, 65_535, true),
        (1000, 65_535, 65_536, false),
        (1000, 1, 65_536, false),
        (65_536, 1, 65_532, true),
        (65_536, 1, 65_533, false),
    ] {
        let error = p(accounts, approvals).check_approvals(largest).expect_err("refused");
        assert_eq!(error.exit, 64);
        assert!(error.message.contains("approvals_per_account"), "{}", error.message);
        assert_eq!(error.message.contains("no accepted value suffices"), !suffices, "{}", error.message);
        if suffices {
            assert!(numbers(&error.message).contains(&largest.to_string()), "{}", error.message);
        }
    }
}

// ---- the files, through the seam

/// Files in memory that list their operations, consecutive writes as one, and fail the one with number `fail`.
#[derive(Default)]
struct Disk {
    ops: Vec<String>,
    files: BTreeMap<String, Vec<u8>>,
    fail: Option<usize>,
}

impl Disk {
    fn step(&mut self, op: String) -> io::Result<()> {
        if self.ops.last() != Some(&op) {
            self.ops.push(op);
        }
        if self.fail == Some(self.ops.len() - 1) { Err(io::Error::other("injected")) } else { Ok(()) }
    }
}

#[derive(Clone, Default)]
struct Recorder(Rc<RefCell<Disk>>);

fn file_name(path: &Path) -> String {
    path.file_name().unwrap().to_str().unwrap().to_owned()
}

impl Files for Recorder {
    fn create_dir(&mut self, _: &Path) -> io::Result<()> {
        self.0.borrow_mut().step("create_dir".into())
    }
    fn create(&mut self, path: &Path) -> io::Result<Box<dyn OutFile>> {
        let name = file_name(path);
        let mut disk = self.0.borrow_mut();
        disk.step(format!("create {name}"))?;
        disk.files.insert(name.clone(), Vec::new());
        Ok(Box::new(RecordedFile { disk: self.0.clone(), name }))
    }
    fn rename(&mut self, from: &Path, to: &Path) -> io::Result<()> {
        let (from, to) = (file_name(from), file_name(to));
        let mut disk = self.0.borrow_mut();
        disk.step(format!("rename {from} to {to}"))?;
        let bytes = disk.files.remove(&from).ok_or(io::ErrorKind::NotFound)?;
        disk.files.insert(to, bytes);
        Ok(())
    }
    fn sync_dir(&mut self, _: &Path) -> io::Result<()> {
        self.0.borrow_mut().step("sync_dir".into())
    }
    fn remove(&mut self, path: &Path) -> io::Result<()> {
        let name = file_name(path);
        let mut disk = self.0.borrow_mut();
        disk.step(format!("remove {name}"))?;
        disk.files.remove(&name).map(|_| ()).ok_or_else(|| io::ErrorKind::NotFound.into())
    }
}

struct RecordedFile {
    disk: Rc<RefCell<Disk>>,
    name: String,
}

impl io::Write for RecordedFile {
    fn write(&mut self, bytes: &[u8]) -> io::Result<usize> {
        let mut disk = self.disk.borrow_mut();
        disk.step(format!("write {}", self.name))?;
        disk.files.get_mut(&self.name).unwrap().extend_from_slice(bytes);
        Ok(bytes.len())
    }
    fn flush(&mut self) -> io::Result<()> {
        Ok(())
    }
}

impl OutFile for RecordedFile {
    fn sync(&mut self) -> io::Result<()> {
        self.disk.borrow_mut().step(format!("sync {}", self.name))
    }
}

struct ApprovesAll;

impl ReferenceModel for ApprovesAll {
    fn last_statement(&self, account: u32) -> Option<StatementAsked> {
        panic!("a version 1 stream asks for the statement of account {account}")
    }
    fn push(&mut self, _: &[u8; 128]) -> ModelAnswer {
        ModelAnswer { egress: true, dead_lettered: false }
    }
}

// @spec NC-GYM-CARD-WORLD-079, NC-GYM-CARD-WORLD-080, NC-GYM-CARD-WORLD-081, NC-GYM-CARD-WORLD-082, NC-GYM-CARD-WORLD-208
#[test]
fn generate_writes_syncs_and_renames_the_stream_before_the_manifest_and_a_failure_of_any_step_is_74() {
    let steps = [
        "create_dir",
        "create ingress.bin.tmp",
        "write ingress.bin.tmp",
        "sync ingress.bin.tmp",
        "rename ingress.bin.tmp to ingress.bin",
        "sync_dir",
        "create ingress.manifest.tmp",
        "write ingress.manifest.tmp",
        "sync ingress.manifest.tmp",
        "rename ingress.manifest.tmp to ingress.manifest",
        "sync_dir",
    ];
    let dir = unit_dir("seam"); // never made: every write goes to the recorder
    let run = |fail| {
        let files = Recorder(Rc::new(RefCell::new(Disk { fail, ..Disk::default() })));
        let result = generate_with_files(&small(), &dir, &mut ApprovesAll, &mut files.clone());
        assert!(!dir.exists(), "a file operation went past the seam");
        (result, files.0.take())
    };
    let (result, disk) = run(None);
    assert_eq!(disk.ops, steps);
    assert_eq!(disk.files.keys().collect::<Vec<_>>(), ["ingress.bin", "ingress.manifest"]);
    assert_eq!(disk.files["ingress.bin"], records(&small(), &events(&small(), &|_, _| true).0).concat());
    assert_eq!(disk.files["ingress.manifest"], result.unwrap().to_bytes());
    for (i, step) in steps.iter().enumerate() {
        let (result, disk) = run(Some(i));
        assert_eq!(result.expect_err(step).exit, 74, "step {i}, {step}");
        assert_eq!(disk.ops[..=i], steps[..=i]);
        assert!(disk.ops[i + 1..].iter().all(|op| op.starts_with("remove ")), "after step {i} only cleaning up: {:?}", disk.ops);
        assert!(disk.files.keys().all(|name| name == "ingress.bin"), "after step {i}: {:?}", disk.files.keys());
    }
}

// @spec NC-GYM-CARD-WORLD-205
#[test]
fn the_generator_version_is_one() {
    assert_eq!(GENERATOR_VERSION, 1);
}

/// A directory of this test below `target/`, not there yet. `CARGO_TARGET_TMPDIR` is set for integration tests only.
fn unit_dir(name: &str) -> PathBuf {
    let dir = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../target/tmp").join(format!("world-gen-unit-{name}"));
    let _ = std::fs::remove_dir_all(&dir);
    dir
}

// ---- the oracle behind `generate`

// @spec NC-GYM-CARD-WORLD-207
#[test]
fn a_model_that_cannot_be_built_ends_generate_with_70_and_changes_no_file() {
    let dir = unit_dir("refused-model");
    let refuse = |_: &WorldParams| -> Result<Box<dyn ReferenceModel>, WorldError> { Err(WorldError::new(70, "the oracle refuses A")) };
    let error = generate_through(&small(), &dir, &refuse).unwrap_err();
    assert_eq!(error, WorldError::new(70, "the oracle refuses A"));
    assert!(!dir.exists(), "no directory is made");
    std::fs::create_dir_all(&dir).unwrap();
    std::fs::write(dir.join("ingress.bin"), b"left by a killed call").unwrap();
    assert_eq!(generate_through(&small(), &dir, &refuse).unwrap_err().exit, 70);
    let names: Vec<_> = std::fs::read_dir(&dir).unwrap().map(|e| e.unwrap().file_name()).collect();
    assert_eq!(names, ["ingress.bin"]);
    assert_eq!(std::fs::read(dir.join("ingress.bin")).unwrap(), b"left by a killed call");
    // Parameters that are wrong in themselves are refused before the model is asked for.
    let wrong = WorldParams { settlement_period_s: 7, ..small() };
    assert_eq!(generate_through(&wrong, &dir, &refuse).unwrap_err().exit, 64);
}

// ---- the sources

/// The index after the raw string literal that begins at `i`, if one does.
fn raw_string_end(b: &[char], i: usize) -> Option<usize> {
    let before = if i == 0 { ' ' } else { b[i - 1] };
    if b[i] != 'r' || (before.is_alphanumeric() && before != 'b') || before == '_' {
        return None;
    }
    let hashes = b[i + 1..].iter().take_while(|c| **c == '#').count();
    let open = i + 1 + hashes;
    if b.get(open) != Some(&'"') {
        return None;
    }
    let closes = |j: &usize| b[*j] == '"' && b[*j + 1..].iter().take_while(|c| **c == '#').count() >= hashes;
    (open + 1..b.len()).find(closes).map(|j| j + 1 + hashes)
}

/// A source text without line comments and without the contents of string and character literals.
fn code_of(text: &str) -> String {
    let b: Vec<char> = text.chars().collect();
    let (mut out, mut i) = (String::new(), 0);
    while i < b.len() {
        let next = b.get(i + 1).copied().unwrap_or(' ');
        if b[i] == '/' && next == '/' {
            while i < b.len() && b[i] != '\n' {
                i += 1;
            }
        } else if let Some(end) = raw_string_end(&b, i) {
            i = end;
            out.push(' ');
        } else if b[i] == '"' {
            i += 1;
            while i < b.len() && b[i] != '"' {
                i += if b[i] == '\\' { 2 } else { 1 };
            }
            i += 1;
            out.push(' ');
        } else if b[i] == '\'' && (next == '\\' || b.get(i + 2) == Some(&'\'')) {
            i += if next == '\\' { 3 } else { 2 };
            while i < b.len() && b[i] != '\'' {
                i += 1;
            }
            i += 1;
            out.push(' ');
        } else {
            out.push(b[i]);
            i += 1;
        }
    }
    out
}

/// Every `.rs` file below a directory, at any depth.
fn sources_below(dir: &Path) -> Vec<PathBuf> {
    let mut found = Vec::new();
    for entry in std::fs::read_dir(dir).unwrap() {
        let path = entry.unwrap().path();
        if path.is_dir() {
            found.extend(sources_below(&path));
        } else if path.extension().is_some_and(|e| e == "rs") {
            found.push(path);
        }
    }
    found
}

/// The forbidden words and literals in a source text.
fn offences(text: &str) -> Vec<String> {
    // Put together here so that this file does not hold them itself.
    let words = [
        ["System", "Time"], ["Inst", "ant"], ["UNIX", "_EPOCH"], ["Hash", "Map"], ["Hash", "Set"], ["Random", "State"],
        ["f", "32"], ["f", "64"], ["thr", "ead"], ["spa", "wn"], ["ray", "on"],
    ]
    .map(|w| w.concat());
    let code: Vec<char> = code_of(text).chars().collect();
    let word = |c: char| c.is_alphanumeric() || c == '_';
    let (mut found, mut i) = (Vec::new(), 0);
    while i < code.len() {
        if !word(code[i]) {
            i += 1;
            continue;
        }
        let from = i;
        while i < code.len() && word(code[i]) {
            i += 1;
        }
        let mut token: String = code[from..i].iter().collect();
        let field = from > 0 && code[from - 1] == '.' && !(from > 1 && code[from - 2] == '.');
        if token.starts_with(|c: char| c.is_ascii_digit()) && !field && !token.starts_with("0x") {
            let (dot, after) = (code.get(i) == Some(&'.'), code.get(i + 1).copied().unwrap_or(' '));
            let point = dot && after != '.' && !(after.is_alphabetic() || after == '_');
            let exponent = token.split_once(['e', 'E']).is_some_and(|(a, b)| a.chars().all(|c| c.is_ascii_digit() || c == '_') && !b.contains("size"));
            if point || exponent || words[6..8].iter().any(|w| token.ends_with(w.as_str())) {
                token.push_str(" (floating-point literal)");
                found.push(token);
            }
        } else if words.contains(&token) {
            found.push(token);
        }
    }
    found
}

// @spec NC-GYM-CARD-WORLD-022, NC-GYM-CARD-WORLD-204
#[test]
fn no_source_file_of_the_module_reads_a_clock_floats_hashes_into_a_map_or_starts_a_thread() {
    let caught = |parts: &[&str]| !offences(&parts.concat()).is_empty();
    assert!(caught(&["let t = std::time::Inst", "ant::now();"]));
    assert!(caught(&["use std::collections::{BTreeMap, Hash", "Map};"]));
    assert!(caught(&["let x: f", "64 = y;"]) && caught(&["let x = 1", ".5;"]) && caught(&["let x = 1", "e9;"]) && caught(&["f(2", ".)"]));
    assert!(caught(&["std::thr", "ead::spa", "wn(|| ())"]));
    assert!(caught(&["let s = r\"a\\\"; let t = Inst", "ant::now(); // \""]), "a raw string ends at its quote");
    assert!(!caught(&["let s = r#\"a \" 1", ".5\"#;"]));
    assert!(!caught(&["let y = x.0.1 + a[0..16].len() + 0x1e5; // an Inst", "ant of 1", ".5\nlet s = \"1", ".5\"; 1.max(2);"]));

    let root = Path::new(env!("CARGO_MANIFEST_DIR")).join("src/world");
    let files = sources_below(&root);
    assert!(files.len() >= 13 && files.contains(&root.join("generate.rs")), "{files:?}");
    for path in files {
        assert_eq!(offences(&std::fs::read_to_string(&path).unwrap()), Vec::<String>::new(), "{path:?}");
    }
}
