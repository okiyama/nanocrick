// lane: world-gen
//! Unit tests of the request limits: who is given one, how high it is, when it comes and where it stands in the stream
//! (`world-design.md` §2.7, §3.1, §4.7, §5.1).

use super::*;

/// The limits of the generator's stream by account, with their time in milliseconds, and its counts. The model approves
/// nothing and shows no balance.
fn limits_told(p: &WorldParams) -> (BTreeMap<u32, (u64, i64)>, WorldCounts) {
    let (events, _, counts) = hear(p, &|_, _| false, &|_, closing| Some(Bill { closing, due: closing + 25, balance: 0, minimum: 0 }));
    let mut limits = BTreeMap::new();
    for w in of_rank(&events, LIMIT) {
        assert_eq!(limits.insert(w.account, (w.at_ns / MS_NS, w.value)), None, "account {} is given a second limit", w.account);
        assert_eq!(w.at_ns % MS_NS, 0);
    }
    (limits, counts.unwrap())
}

/// A quiet world of version 5 with these settings of §2.7.
fn limited(accounts: u32, days: u32, limits: LimitParams) -> WorldParams {
    at_5(&at_4(&quiet(accounts, days, plain(Behaviour::Full)), 7, 10), limits)
}

// @spec NC-GYM-CARD-WORLD-414, NC-GYM-CARD-WORLD-415, NC-GYM-CARD-WORLD-416, NC-GYM-CARD-WORLD-417, NC-GYM-CARD-WORLD-418
// @spec NC-GYM-CARD-WORLD-378, NC-GYM-CARD-WORLD-379
#[test]
fn a_version_five_world_is_the_world_told_a_second_time_event_by_event() {
    let base = |start_date, days: u32, seed| at_4(&WorldParams { start_date, end_date: start_date + days - 1, accounts: 14, seed, ..payments() }, 7, 100);
    // The set, limits on every day of the range and behind it, one day for all, the first and the last accepted days.
    let worlds = [
        limits(),
        at_5(&base(JAN_1, 70, 3), limit_settings(1_000, (1, 65_535), 0, 90)),
        at_5(&base(JAN_1 + 330, 70, 4), limit_settings(600, (7, 7), 40, 1)),
        at_5(&base(10_957, 70, 5), limit_settings(999, (1, 2), 0, 80)),
        at_5(&base(47_482 - 70, 70, 6), limit_settings(900, (10, 40), 60, 20)),
    ];
    let mut beyond_in_all = 0;
    for (i, p) in worlds.into_iter().enumerate() {
        let (want, [clearings, payments]) = events_with(&p, &mixed, &varied);
        let (got, _, counts) = hear(&p, &mixed, &|a, closing| Some(varied(a, closing)));
        let counts = counts.unwrap();
        for (k, (got, want)) in got.iter().zip(&want).enumerate() {
            assert_eq!(got, want, "world {i}, event {k}");
        }
        assert_eq!(got.len(), want.len(), "world {i}");
        assert!(of_rank(&got, LIMIT).len() > 4, "world {i} holds limits");
        let beyond = [counts.clearings_beyond_range, counts.payments_beyond_range, counts.limits_beyond_range];
        assert_eq!(beyond, [clearings, payments, limits_beyond(&p)], "world {i}");
        beyond_in_all += limits_beyond(&p);
    }
    assert!(beyond_in_all > 5, "{beyond_in_all}");
}

// @spec NC-GYM-CARD-WORLD-414, NC-GYM-CARD-WORLD-415, NC-GYM-CARD-WORLD-416
#[test]
fn who_is_given_a_limit_how_high_and_when_are_the_four_draws_of_the_accounts_own_stream_in_order() {
    let p = limited(1_500, 60, limit_settings(300, (100, 149), 20, 30));
    let (told, counts) = limits_told(&p);
    let (mut heights, mut days_seen) = (BTreeSet::new(), BTreeSet::new());
    for a in 0..1_500 {
        let mut s = stream(p.seed, &[13, u64::from(a)]);
        let given = s.next() % 1_000 < 300;
        let (height, day, ms) = (s.next() % 50, s.next() % 30, s.next() % 86_400_000);
        let want = given.then_some(((u64::from(JAN_1) + 20 + day) * DAY_MS + ms, 100 + height as i64));
        assert_eq!(told.get(&a).copied(), want, "account {a}");
        if given {
            heights.insert(height);
            days_seen.insert(day);
        }
    }
    assert!(told.len() > 400 && counts.limits_beyond_range == 0);
    assert!(heights.contains(&0) && heights.contains(&49) && days_seen.len() == 30, "both ends of the range and every day occur: {heights:?}, {days_seen:?}");
}

// @spec NC-GYM-CARD-WORLD-414
#[test]
fn the_share_the_range_and_the_spread_change_only_what_their_own_draw_decides() {
    let told = |permille, range, first_day, spread_days| limits_told(&limited(200, 60, limit_settings(permille, range, first_day, spread_days))).0;
    let all = told(1_000, (10, 40), 5, 30);
    assert_eq!(all.len(), 200);
    assert_eq!(told(0, (10, 40), 5, 30), BTreeMap::new());
    // Fewer accounts, each with the limit it had, in the order of their first draws.
    let mut before = 0;
    for permille in [1, 200, 500, 999] {
        let some = told(permille, (10, 40), 5, 30);
        assert!(some.iter().all(|(a, limit)| all[a] == *limit) && some.len() >= before, "{permille}");
        before = some.len();
    }
    assert!(before > 150);
    let times = |limits: &BTreeMap<u32, (u64, i64)>| limits.values().map(|(at_ms, _)| *at_ms).collect::<Vec<_>>();
    let heights = |limits: &BTreeMap<u32, (u64, i64)>| limits.values().map(|(_, height)| *height).collect::<Vec<_>>();
    // A range of one value takes its draw as well.
    let one_height = told(1_000, (7, 7), 5, 30);
    assert_eq!((times(&one_height), heights(&one_height)), (times(&all), vec![7; 200]));
    // So does a spread of one day; the time within the day stays.
    let one_day = told(1_000, (10, 40), 9, 1);
    assert_eq!(heights(&one_day), heights(&all));
    let day = u64::from(JAN_1 + 9) * DAY_MS;
    assert_eq!(times(&one_day), times(&all).iter().map(|t| day + t % DAY_MS).collect::<Vec<_>>());
}

// @spec NC-GYM-CARD-WORLD-414
#[test]
fn a_share_of_0_gives_no_account_a_limit_and_one_of_1000_every_account_whatever_the_first_draw_is() {
    let given = |permille| {
        let p = limited(3_000, 2, limit_settings(permille, (10, 40), 0, 1));
        let first_draws: BTreeSet<u64> = (0..3_000).map(|a| stream(p.seed, &[13, a]).next() % 1_000).collect();
        assert!(first_draws.contains(&0) && first_draws.contains(&999), "the seed gives both ends");
        limits_told(&p).0.len()
    };
    assert_eq!([0, 1_000].map(given), [0, 3_000]);
}

// @spec NC-GYM-CARD-WORLD-414
#[test]
fn more_accounts_and_other_settings_leave_the_limits_of_the_existing_accounts_as_they_were() {
    let p = limited(50, 60, limit_settings(700, (4, 12), 10, 28));
    let before = limits_told(&p).0;
    assert!(before.len() > 20);
    for other in [
        WorldParams { accounts: 90, ..p.clone() },
        WorldParams { settlement_period_s: 3_600, approvals_per_account: 9, issuers: 3, ..p.clone() },
        WorldParams { end_date: p.end_date + 40, ..p.clone() },
        WorldParams { limit_bands: vec![LimitBand { weight: 1, low: 10_000, high: 20_000 }], ..p.clone() },
    ] {
        let mut after = limits_told(&other).0;
        after.retain(|a, _| *a < 50);
        assert_eq!(after, before);
    }
    assert_ne!(limits_told(&WorldParams { seed: p.seed + 1, ..p }).0, before);
}

/// Both numbers of days are above what a byte holds.
// @spec NC-GYM-CARD-WORLD-415
#[test]
fn a_first_day_and_a_spread_above_255_days_time_the_limits_as_the_draws_say() {
    let p = limited(40, 700, limit_settings(1_000, (1, 9), 300, 390));
    let (told, counts) = limits_told(&p);
    assert_eq!((told.len(), counts.limits_beyond_range), (40, 0));
    let mut latest = 0;
    for a in 0..40 {
        let mut s = stream(p.seed, &[13, u64::from(a)]);
        let (_, _, day, ms) = (s.next(), s.next(), s.next() % 390, s.next() % 86_400_000);
        assert_eq!(told[&a].0, (u64::from(JAN_1) + 300 + day) * DAY_MS + ms, "account {a}");
        latest = latest.max(day);
    }
    assert!(latest > 256, "a spread cut to a byte would show: {latest}");
}

/// A seed under which the time of day of an account's limit is 00:00:00.000. Found by a search over the seeds from 0 on.
const AT_MIDNIGHT: (u64, u32) = (1_138_451, 40);

// @spec NC-GYM-CARD-WORLD-417
#[test]
fn a_limit_exactly_at_the_end_of_the_range_is_counted_as_beyond_and_not_written() {
    let (seed, account) = AT_MIDNIGHT;
    for (days, inside) in [(20, false), (21, true)] {
        let p = WorldParams { seed, ..limited(account + 1, days, limit_settings(1_000, (1, 9), 20, 1)) };
        assert_eq!(request_limit(&p, account).unwrap().0, u64::from(JAN_1 + 20) * DAY_MS, "the seed gives the case");
        let (told, counts) = limits_told(&p);
        assert_eq!((told.contains_key(&account), told.len() as u64 + counts.limits_beyond_range), (inside, u64::from(account) + 1), "{days} days");
        assert_eq!(counts.limits_beyond_range, if inside { 0 } else { u64::from(account) + 1 }, "{days} days");
    }
}

/// A seed under which the time of day of an account's limit is 23:59:59.999, found in the same way.
const BEFORE_MIDNIGHT: (u64, u32) = (1_649_104, 14);

// @spec NC-GYM-CARD-WORLD-417
#[test]
fn a_limit_in_the_last_millisecond_of_the_range_is_written() {
    let (seed, account) = BEFORE_MIDNIGHT;
    let p = WorldParams { seed, ..limited(account + 1, 21, limit_settings(1_000, (1, 9), 20, 1)) };
    let last = u64::from(JAN_1 + 21) * DAY_MS - 1;
    assert_eq!(request_limit(&p, account).unwrap().0, last, "the seed gives the case");
    let (told, counts) = limits_told(&p);
    assert_eq!((told[&account].0, told.len(), counts.limits_beyond_range), (last, account as usize + 1, 0));
}

/// The ranks of adjacent events of one instant.
fn ties(events: &[Want]) -> BTreeSet<(u8, u8)> {
    let mut ties = BTreeSet::new();
    for pair in events.windows(2) {
        assert!(pair[0].at_ns <= pair[1].at_ns, "{pair:?}");
        if pair[0].at_ns == pair[1].at_ns {
            assert!(pair[0].rank <= pair[1].rank, "{pair:?}");
            assert!((pair[0].rank, pair[1].rank) != (LIMIT, LIMIT) || pair[0].account < pair[1].account, "{pair:?}");
            ties.insert((pair[0].rank, pair[1].rank));
        }
    }
    ties
}

/// A day on which ten accounts buy about a thousand times each and clear within a second, under a seed that puts a limit
/// at the instant of a request, and one that puts it at that of a clearing. Found by a search over the seeds from 0 on.
const AT_A_REQUEST: u64 = 472;
const AT_A_CLEARING: u64 = 1_583;
/// A seed under which two of fifty accounts have their limits at one time of day.
const TWO_AT_ONCE: u64 = 6_809;

fn busy_day(seed: u64) -> WorldParams {
    let p = WorldParams {
        seed,
        activity_classes: vec![ActivityClass { weight: 1, rate: 1_000_000 }],
        hour_weights: vec![1; 24],
        candidates_per_day: 1_440,
        approvals_per_account: 1_440,
        prompt_permille: 1_000,
        prompt_max_s: 1,
        ..quiet(10, 1, plain(Behaviour::Full))
    };
    at_5(&at_4(&p, 7, 0), limit_settings(1_000, (1, 9), 0, 1))
}

// @spec NC-GYM-CARD-WORLD-418, NC-GYM-CARD-WORLD-065
#[test]
fn a_limit_stands_behind_every_other_message_of_its_instant_and_limits_of_one_instant_by_account() {
    let told = |p: &WorldParams| {
        let bill = |a: u32, closing| Some(Bill { closing, due: closing + 25, balance: 100_000 + i64::from(a), minimum: 2_500 });
        let events = hear(p, &|_, _| true, &bill).0;
        assert!(events == events_with(p, &|_, _| true, &|a, closing| bill(a, closing).unwrap()).0, "another world than the one told a second time");
        ties(&events)
    };
    for (seed, tie) in [(AT_A_REQUEST, (REQUEST, LIMIT)), (AT_A_CLEARING, (CLEARING, LIMIT))] {
        let ties = told(&busy_day(seed));
        assert!(ties.contains(&tie), "{tie:?} is not among {ties:?}");
    }
    let two = WorldParams { seed: TWO_AT_ONCE, ..limited(50, 3, limit_settings(1_000, (1, 9), 1, 1)) };
    assert!(told(&two).contains(&(LIMIT, LIMIT)));
    // Every payment falls on an edge: the account's own due day ends on 30 January, its next closing day on 5 February.
    let (seed, account) = AT_MIDNIGHT;
    let edges = PaymentParams { payment_split_permille: 0, payment_edge_permille: 1_000, ..settings(&[Behaviour::Full]) };
    let mut seen = BTreeSet::new();
    for midnight in [30, 36] {
        let four = at_4(&WorldParams { seed, ..quiet(account.max(60) + 1, 70, edges.clone()) }, 7, 10);
        seen.extend(told(&at_5(&four, limit_settings(1_000, (1, 9), midnight, 1))));
    }
    assert!(seen.contains(&(PAYMENT, LIMIT)), "{seen:?}");
    // On a day without a payment the limit stands behind the CHECKPOINT.
    let quiet_day = WorldParams { seed, ..limited(account + 1, 20, limit_settings(1_000, (1, 9), 9, 1)) };
    assert!(told(&quiet_day).contains(&(CHECKPOINT, LIMIT)));
}

// @spec NC-GYM-CARD-WORLD-416, NC-GYM-CARD-WORLD-068
#[test]
fn a_limit_is_a_message_of_its_own_in_the_one_count_of_the_messages() {
    let p = at_5(&at_4(&WorldParams { accounts: 14, ..payments() }, 7, 10), limit_settings(1_000, (1, 9), 0, 60));
    let events = hear(&p, &mixed, &|a, closing| Some(varied(a, closing))).0;
    let messages: Vec<Want> = events.into_iter().filter(|w| (OPEN..=LIMIT).contains(&w.rank)).collect();
    for rank in OPEN..=LIMIT {
        assert!(messages.iter().any(|w| w.rank == rank), "rank {rank}");
    }
    for (i, w) in messages.iter().enumerate() {
        assert_eq!(w.sequence, i as u64 + 1, "{w:?}");
    }
}
