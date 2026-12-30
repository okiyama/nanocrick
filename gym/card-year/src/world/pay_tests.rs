// lane: world-gen
//! Unit tests of the cardholders who pay: who pays what and when, and where payments stand in the stream
//! (`world-design.md` §2.4, §4.5, §4.6, §5.1). Statements come from a model built by hand; the last tests use
//! the oracle, fed with records that `gen_expected.rs` encodes, so that they need no other lane.

use super::super::{Listener, Place};
use super::*;

#[path = "limit_tests.rs"]
mod limits;

/// Hears the world and answers as a model built by hand: `approve(account, number)` and
/// `bill(account, closing day)`, the closing day being the one that the last TICK ended.
struct ByHand<'a> {
    approve: &'a dyn Fn(u32, u32) -> bool,
    bill: &'a dyn Fn(u32, u32) -> Option<Bill>,
    events: Vec<Want>,
    /// The number of events told before each question, and the account asked about.
    asked: Vec<(usize, u32)>,
}

fn stated(bill: Bill) -> StatementAsked {
    StatementAsked { closing_day: bill.closing, due_day: bill.due, new_balance: bill.balance, minimum_due: bill.minimum }
}

impl Listener for ByHand<'_> {
    fn tell(&mut self, event: &Event) -> Result<bool, WorldError> {
        let w = flat(event);
        self.events.push(w);
        Ok(w.rank == REQUEST && (self.approve)(w.account, w.number))
    }
    fn statement(&mut self, account: u32) -> Option<StatementAsked> {
        self.asked.push((self.events.len(), account));
        let tick = self.events.iter().rev().find(|w| w.rank == TICK).expect("a statement is cut by a TICK");
        (self.bill)(account, (tick.at_ns / MS_NS / DAY_MS) as u32 - 1).map(stated)
    }
}

type Heard = (Vec<Want>, Vec<(usize, u32)>, Result<WorldCounts, WorldError>);

fn hear_once(p: &WorldParams, approve: &dyn Fn(u32, u32) -> bool, bill: &dyn Fn(u32, u32) -> Option<Bill>) -> Heard {
    let mut model = ByHand { approve, bill, events: Vec::new(), asked: Vec::new() };
    let counts = play(p, &mut model);
    (model.events, model.asked, counts)
}

/// What happens in this world, and what the model is asked. A world of version 2 is played at version 3 as well, at
/// version 4 without a purchase never cleared, and at version 5 without an account that is given a limit. With these answers
/// it has to be the same one whatever the late fee and the term are, so every test of this file holds at all four.
fn hear(p: &WorldParams, approve: &dyn Fn(u32, u32) -> bool, bill: &dyn Fn(u32, u32) -> Option<Bill>) -> Heard {
    let heard = hear_once(p, approve, bill);
    if p.rules.version() == 2 {
        assert!(hear_once(&at_3(p, 65_535, 1), approve, bill) == heard, "version 3 tells another world than version 2");
        assert!(hear_once(&at_4(p, 40, 0), approve, bill) == heard, "version 4 tells another world than version 2");
        let five = at_5(&at_4(p, 40, 0), limit_settings(0, (1, 65_535), 0, 1));
        assert!(hear_once(&five, approve, bill) == heard, "version 5 tells another world than version 2");
    }
    heard
}

/// The payments of the generator's stream, and its counts.
fn payments_told(p: &WorldParams, bill: &dyn Fn(u32, u32) -> Bill) -> (Vec<Want>, WorldCounts) {
    let (events, _, counts) = hear(p, &|_, _| false, &|a, closing| Some(bill(a, closing)));
    (of_rank(&events, PAYMENT), counts.expect("the statements are in order"))
}

/// Accounts that buy nothing, all with the cycle day 5, one window a day: only the payments happen.
fn quiet(accounts: u32, days: u32, set: PaymentParams) -> WorldParams {
    WorldParams {
        rules: Rules::V2(set),
        accounts,
        end_date: JAN_1 + days - 1,
        settlement_period_s: 86_400,
        approvals_per_account: 1,
        merchants: 1,
        cycle_day_min: 5,
        cycle_day_max: 5,
        activity_classes: vec![ActivityClass { weight: 1, rate: 0 }],
        candidates_per_day: 1,
        burst_permille: 0,
        ..slice()
    }
}

/// Neither edges nor splits: one payment at the drawn hour of the drawn day.
fn plain(behaviour: Behaviour) -> PaymentParams {
    PaymentParams { payment_split_permille: 0, payment_edge_permille: 0, ..settings(&[behaviour]) }
}

/// The closing day of the first statement of a [`quiet`] world, 5 January, and its due day, 30 January.
const FIRST: u32 = JAN_1 + 4;
const DUE: u32 = FIRST + 25;

/// The first statement asks for this; every later one shows a balance of 0.
fn only_first(balance: i64, minimum: u32) -> impl Fn(u32, u32) -> Bill {
    move |_, closing| {
        let (balance, minimum) = if closing == FIRST { (balance, minimum) } else { (0, 0) };
        Bill { closing, due: closing + 25, balance, minimum }
    }
}

/// The payments for that first statement, by account; an account without one has an empty list.
fn first_payments(p: &WorldParams, balance: i64, minimum: u32) -> Vec<Vec<Want>> {
    let mut by_account = vec![Vec::new(); p.accounts as usize];
    for w in payments_told(p, &only_first(balance, minimum)).0 {
        by_account[w.account as usize].push(w);
    }
    by_account
}

/// The `PAYMENT` stream of an account for the first statement (§3.1).
fn draws(p: &WorldParams, a: u32) -> nc_datagen::SplitMix64 {
    stream(p.seed, &[11, u64::from(a), u64::from(FIRST)])
}

/// Statements without a rhythm: balances of every sign and size, due days from 22 to 31 days after closing,
/// and a minimum that no rule gives, so that only the statement can be its source.
fn varied(account: u32, closing: u32) -> Bill {
    let h = splitmix64_once(u64::from(account) << 32 | u64::from(closing));
    let balance = [0, -500, 1, 2, 1 + (h >> 20) as i64 % 2_499, 1 + (h >> 20) as i64 % 3_000_000, 150_000_000][(h % 7) as usize];
    let minimum = if balance > 0 { 1 + (h >> 40) as u32 % balance.min(5_000) as u32 } else { 0 };
    Bill { closing, due: closing + 22 + (h >> 8) as u32 % 10, balance, minimum }
}

// ---- the whole stream

// @spec NC-GYM-CARD-WORLD-065, NC-GYM-CARD-WORLD-068, NC-GYM-CARD-WORLD-251, NC-GYM-CARD-WORLD-252, NC-GYM-CARD-WORLD-266, NC-GYM-CARD-WORLD-267, NC-GYM-CARD-WORLD-271, NC-GYM-CARD-WORLD-277
#[test]
fn a_world_with_payments_is_the_world_told_a_second_time_event_by_event() {
    let on = |start_date, days: u32, seed| WorldParams { start_date, end_date: start_date + days - 1, accounts: 14, seed, ..payments() };
    // The set itself, the first and the last accepted days, a turn of the year, every cycle day.
    let every_day = WorldParams { cycle_day_min: 1, cycle_day_max: 28, ..on(JAN_1 + 330, 90, 3) };
    for (i, p) in [payments(), on(10_957, 70, 1), on(47_482 - 70, 70, 2), every_day].into_iter().enumerate() {
        let (want, [clearings, payments]) = events_with(&p, &mixed, &varied);
        assert!(of_rank(&want, PAYMENT).len() > 10 && payments > 0, "world {i} exercises payments and the end of the range");
        let (got, _, counts) = hear(&p, &mixed, &|a, closing| Some(varied(a, closing)));
        let counts = counts.unwrap();
        for (k, (got, want)) in got.iter().zip(&want).enumerate() {
            assert_eq!(got, want, "world {i}, event {k}");
        }
        assert_eq!(got.len(), want.len(), "world {i}");
        let written = [CLEARING, PAYMENT].map(|rank| of_rank(&want, rank).len() as u64);
        assert_eq!([counts.clearings, counts.payments], written, "world {i}");
        assert_eq!([counts.clearings_beyond_range, counts.payments_beyond_range], [clearings, payments], "world {i}");
    }
}

// @spec NC-GYM-CARD-WORLD-378, NC-GYM-CARD-WORLD-379, NC-GYM-CARD-WORLD-386
#[test]
fn a_version_four_world_leaves_out_the_clearings_its_own_draw_names_and_counts_them_apart() {
    let bill = |a, closing| Some(varied(a, closing));
    let one = WorldParams { accounts: 14, ..payments() };
    let (all, _, _) = hear_once(&at_4(&one, 7, 0), &mixed, &bill);
    for permille in [0, 1, 10, 300, 999, 1_000] {
        let p = at_4(&one, 7, permille);
        let approved: Vec<_> = requests(&p).into_iter().filter(|(x, n)| mixed(x.account, *n)).collect();
        let is_late = |x: &Purchase| clearing(&p, x).1 >= end_ms(&p);
        let left_out = approved.iter().filter(|(x, _)| never_cleared(&p, x)).count() as u64;
        let late = |never: bool| approved.iter().filter(|(x, _)| is_late(x) && never_cleared(&p, x) == never).count() as u64;
        // Some that nobody clears would have been cleared beyond the range: they count as never cleared.
        assert!(late(false) + late(true) > 10 && (permille < 300 || late(true) > 2), "{permille}");
        let (want, [clearings_beyond, payments_beyond]) = events_with(&p, &mixed, &varied);
        let (got, _, counts) = hear_once(&p, &mixed, &bill);
        assert_eq!(got.len(), want.len(), "{permille}");
        assert!(got == want, "{permille}: another world than the one told a second time");
        let counts = counts.unwrap();
        assert_eq!([counts.approvals_never_cleared, counts.clearings_beyond_range, counts.payments_beyond_range], [left_out, late(false), payments_beyond], "{permille}");
        assert_eq!((counts.clearings_beyond_range, counts.clearings), (clearings_beyond, of_rank(&want, CLEARING).len() as u64));
        assert_eq!(counts.requests_expected_approved, counts.clearings + counts.clearings_beyond_range + counts.approvals_never_cleared, "{permille}");
        // Nothing but clearings is missing.
        let others = |events: &[Want]| events.iter().filter(|w| w.rank != CLEARING).map(|w| Want { sequence: 0, ..*w }).collect::<Vec<_>>();
        assert!(others(&got) == others(&all), "{permille}");
    }
}

// @spec NC-GYM-CARD-WORLD-378
#[test]
fn a_purchase_of_a_burst_that_runs_past_midnight_is_never_cleared_by_the_draw_of_its_key_day() {
    let two = WorldParams { accounts: 6, hour_weights: hours(&[23]), burst_permille: 1000, burst_gap_max_s: 400, ..payments() };
    let p = at_4(&two, 7, 500);
    let approved = requests(&p).into_iter().filter(|(x, n)| mixed(x.account, *n));
    let own_day = |x: &Purchase| Purchase { key_day: (x.time_ms / DAY_MS) as u32, ..*x };
    let other_by_own_day = approved.filter(|(x, _)| never_cleared(&p, x) != never_cleared(&p, &own_day(x))).count();
    assert!(other_by_own_day > 20, "{other_by_own_day}");
    let (want, _) = events_with(&p, &mixed, &varied);
    let (got, _, _) = hear_once(&p, &mixed, &|a, closing| Some(varied(a, closing)));
    assert!(got == want, "another world than the one told a second time");
}

// @spec NC-GYM-CARD-WORLD-249, NC-GYM-CARD-WORLD-250
#[test]
fn a_version_one_world_has_no_payment_and_asks_for_no_statement() {
    let p = WorldParams { rules: Rules::V1, ..payments() };
    let (events, asked, counts) = hear(&p, &mixed, &|_, _| panic!("a statement is asked for"));
    let counts = counts.unwrap();
    assert!(of_rank(&events, CLEARING).len() > 100);
    assert_eq!((of_rank(&events, PAYMENT), asked), (vec![], vec![]));
    assert_eq!((counts.payments, counts.payments_beyond_range), (0, 0));
}

// ---- what does not change

/// Account, time, merchant, amount and request number of every request.
fn purchases(events: &[Want]) -> Vec<(u32, u64, u32, i64, u32)> {
    of_rank(events, REQUEST).iter().map(|w| (w.account, w.at_ns, w.merchant, w.value, w.number)).collect()
}

// @spec NC-GYM-CARD-WORLD-245, NC-GYM-CARD-WORLD-419
#[test]
fn the_rules_version_and_every_setting_of_versions_2_to_5_leave_each_purchase_attempt_as_it_was() {
    let one = WorldParams { rules: Rules::V1, ..payments() };
    let before = purchases(&hear(&one, &mixed, &|_, _| None).0);
    assert!(before.len() > 500);
    let base = settings(&BEHAVIOURS);
    let mut payments_seen = BTreeSet::new();
    for set in [
        base.clone(),
        PaymentParams { payer_classes: vec![PayerClass { behaviour: Behaviour::Late, weight: 9 }], ..base.clone() },
        PaymentParams { payment_lead_weights: vec![1], ..base.clone() },
        PaymentParams { payment_late_max_days: 31, ..base.clone() },
        PaymentParams { payment_stop_max: 0, ..base.clone() },
        PaymentParams { payment_over_max: 1, ..base.clone() },
        PaymentParams { payment_split_permille: 1000, ..base.clone() },
        PaymentParams { payment_edge_permille: 1000, ..base },
    ] {
        let events = hear(&WorldParams { rules: Rules::V2(set.clone()), ..one.clone() }, &mixed, &|a, closing| Some(varied(a, closing))).0;
        assert_eq!(purchases(&events), before, "{set:?}");
        payments_seen.insert(of_rank(&events, PAYMENT).iter().map(|w| (w.at_ns, w.account, w.value)).collect::<Vec<_>>());
    }
    assert_eq!(payments_seen.len(), 8, "each setting changes the payments");
    let two = WorldParams { rules: Rules::V2(settings(&BEHAVIOURS)), ..one };
    for (first, repeat) in [(0, 0), (3_000, 4_100), (65_535, 1)] {
        let events = hear(&at_3(&two, first, repeat), &mixed, &|a, closing| Some(varied(a, closing))).0;
        assert_eq!(purchases(&events), before, "late fees of {first} and {repeat}");
    }
    for (hold_days, permille) in [(7, 10), (3_660, 10), (7, 1_000)] {
        let events = hear(&at_4(&two, hold_days, permille), &mixed, &|a, closing| Some(varied(a, closing))).0;
        assert_eq!(purchases(&events), before, "a term of {hold_days} days, {permille} per 1,000 never cleared");
    }
    for (permille, range, first_day, spread_days) in [(0, (10, 40), 14, 14), (1_000, (1, 1), 0, 1), (1_000, (1, 65_535), 0, 60), (500, (10, 40), 3_660, 366)] {
        let five = at_5(&at_4(&two, 7, 10), limit_settings(permille, range, first_day, spread_days));
        let events = hear(&five, &mixed, &|a, closing| Some(varied(a, closing))).0;
        assert_eq!(purchases(&events), before, "{permille} per 1,000 are given a limit in {range:?}");
        assert_eq!(of_rank(&events, LIMIT).is_empty(), permille == 0 || first_day == 3_660);
    }
}

// @spec NC-GYM-CARD-WORLD-246
#[test]
fn more_accounts_leave_time_amount_and_number_of_the_existing_accounts_payments_as_they_were() {
    let few = WorldParams { accounts: 9, ..payments() };
    let of_the_nine = |p: &WorldParams| -> (Vec<_>, usize) {
        let all = payments_told(p, &varied).0;
        let mut kept: Vec<_> = all.iter().filter(|w| w.account < 9).map(|w| (w.account, w.number, w.at_ns, w.value)).collect();
        kept.sort_unstable();
        (kept, all.len())
    };
    let (before, all_before) = of_the_nine(&few);
    let (after, all_after) = of_the_nine(&WorldParams { accounts: 31, ..few });
    assert!(before.len() > 10 && before.len() == all_before && all_after > all_before);
    assert_eq!(after, before);
}

// ---- the question to the model

// @spec NC-GYM-CARD-WORLD-253
#[test]
fn a_statement_is_asked_for_once_directly_after_the_tick_that_ends_the_closing_day_in_account_order() {
    // Two windows a day. The range begins on the 6th, a day after a closing day outside it, and ends on the 7th.
    let set = settings(&BEHAVIOURS);
    let p = WorldParams {
        start_date: JAN_1 + 5,
        end_date: JAN_1 + 37,
        settlement_period_s: 43_200,
        cycle_day_min: 5,
        cycle_day_max: 7,
        ..quiet(12, 38, set)
    };
    let (events, asked, counts) = hear(&p, &|_, _| false, &|a, closing| Some(varied(a, closing)));
    counts.unwrap();
    let mut want = Vec::new();
    for (i, w) in events.iter().enumerate().filter(|(_, w)| w.rank == TICK && w.at_ns % (DAY_MS * MS_NS) == 0) {
        let ended = (w.at_ns / MS_NS / DAY_MS) as u32 - 1;
        for a in 0..12 {
            if closings(&p, a).iter().any(|(closing, _)| *closing == ended) {
                want.push((i + 1, a));
            }
        }
        assert_eq!(events[i + 1].rank, CHECKPOINT);
    }
    let days: BTreeSet<usize> = want.iter().map(|(i, _)| *i).collect();
    assert_eq!(days.len(), 5, "the 6th and 7th of January and the 5th, 6th and 7th of February close cycles");
    assert!(days.contains(&(events.len() - 2)), "the TICK at the end of the range is one of them");
    assert_eq!(asked, want);
}

// @spec NC-GYM-CARD-WORLD-254
#[test]
fn a_statement_that_the_calendar_or_the_rules_exclude_ends_the_world_with_70() {
    // Whoever never pays is judged like everyone else.
    for behaviour in [Behaviour::Full, Behaviour::Stop] {
        let p = quiet(4, 70, PaymentParams { payment_stop_max: 0, ..plain(behaviour) });
        let second = FIRST + 31;
        let good = |closing| Bill { closing, due: closing + 25, balance: 40_000, minimum: 2_500 };
        let answer = |odd: Option<Bill>| {
            hear(&p, &|_, _| false, &|a, closing| if (a, closing) == (2, second) { odd } else { Some(good(closing)) })
        };
        let good = good(second);
        let wrong = [
            None,
            Some(Bill { closing: FIRST, due: FIRST + 25, ..good }),
            Some(Bill { closing: second - 1, ..good }),
            Some(Bill { closing: second + 1, ..good }),
            Some(Bill { due: second + 21, ..good }),
            Some(Bill { due: second + 32, ..good }),
            Some(Bill { due: 0, ..good }),
            Some(Bill { due: u32::MAX, ..good }),
            Some(Bill { minimum: 0, ..good }),
            Some(Bill { minimum: 0, balance: 1, ..good }),
        ];
        for odd in wrong {
            let (events, asked, result) = answer(odd);
            assert_eq!(result.expect_err("refused").exit, 70, "{odd:?}");
            assert_eq!(events.last().unwrap().at_ns, u64::from(second + 1) * DAY_MS * MS_NS, "{odd:?}");
            assert_eq!((events.last().unwrap().rank, asked.last()), (TICK, Some(&(events.len(), 2))), "nothing is told after it: {odd:?}");
        }
        let right = [
            Bill { due: second + 22, ..good },
            Bill { due: second + 31, ..good },
            Bill { balance: 0, minimum: 0, ..good },
            Bill { balance: -1, minimum: 0, ..good },
        ];
        for bill in right {
            assert!(answer(Some(bill)).2.is_ok(), "{bill:?}");
        }
    }
}

// ---- who pays what

/// The amounts paid for the first statement, by account.
fn amounts(p: &WorldParams, balance: i64, minimum: u32) -> Vec<Vec<i64>> {
    first_payments(p, balance, minimum).iter().map(|of| of.iter().map(|w| w.value).collect()).collect()
}

// @spec NC-GYM-CARD-WORLD-251
#[test]
fn an_account_pays_like_the_payer_class_its_first_payer_draw_chooses() {
    let classes = [(Behaviour::Over, 3), (Behaviour::Short, 1), (Behaviour::Minimum, 2), (Behaviour::Stop, 1), (Behaviour::Full, 4)];
    let set = PaymentParams {
        payer_classes: classes.map(|(behaviour, weight)| PayerClass { behaviour, weight }).to_vec(),
        payment_stop_max: 0,
        ..plain(Behaviour::Full)
    };
    let p = quiet(150, 70, set);
    let mut seen = BTreeSet::new();
    for (a, got) in amounts(&p, 700_000, 7_000).into_iter().enumerate() {
        let class = row(&[3, 1, 2, 1, 4], stream(p.seed, &[10, a as u64]).next());
        match class {
            0 => assert!(got.len() == 1 && (700_001..=720_000).contains(&got[0]), "account {a}: {got:?}"),
            _ => assert_eq!(got, [&[][..], &[6_999], &[7_000], &[], &[700_000]][class], "account {a}"),
        }
        seen.insert(class);
    }
    assert_eq!(seen.len(), 5, "every class occurs");
}

// @spec NC-GYM-CARD-WORLD-256
#[test]
fn a_statement_without_a_balance_above_zero_is_answered_by_no_payment_whoever_receives_it() {
    let p = quiet(60, 70, PaymentParams { payment_split_permille: 1000, ..settings(&BEHAVIOURS) });
    for balance in [0, -1, -2_500, i64::MIN] {
        let (payments, counts) = payments_told(&p, &only_first(balance, 0));
        assert_eq!((payments, counts.payments, counts.payments_beyond_range), (vec![], 0, 0), "balance {balance}");
    }
    assert!(amounts(&p, 1_000, 900).iter().filter(|of| !of.is_empty()).count() > 40, "the same accounts pay a balance");
}

// @spec NC-GYM-CARD-WORLD-257
#[test]
fn full_and_late_payers_pay_the_balance_up_to_the_largest_payment() {
    for behaviour in [Behaviour::Full, Behaviour::Late] {
        let p = quiet(4, 80, plain(behaviour));
        for (balance, paid) in [(1, 1), (250_100, 250_100), (99_999_999, 99_999_999), (100_000_000, 99_999_999), (i64::MAX, 99_999_999)] {
            assert_eq!(amounts(&p, balance, 1), vec![vec![paid]; 4], "{behaviour:?}, balance {balance}");
        }
    }
}

// @spec NC-GYM-CARD-WORLD-258
#[test]
fn a_minimum_payer_pays_the_minimum_the_statement_asks_for_up_to_the_largest_payment() {
    let p = quiet(4, 70, plain(Behaviour::Minimum));
    // The minimum is the statement's, also where the rules would ask for another.
    for (minimum, paid) in [(1, 1), (2_500, 2_500), (7_777, 7_777), (99_999_999, 99_999_999), (100_000_000, 99_999_999), (u32::MAX, 99_999_999)] {
        assert_eq!(amounts(&p, 20_000_000_000, minimum), vec![vec![paid]; 4], "minimum {minimum}");
    }
}

// @spec NC-GYM-CARD-WORLD-259
#[test]
fn a_part_payer_pays_one_cent_up_to_the_balance_by_the_first_draw_of_the_statement() {
    let p = quiet(60, 70, plain(Behaviour::Part));
    for balance in [1, 3, 180_000, 150_000_000, i64::MAX] {
        let want: Vec<Vec<i64>> =
            (0..60).map(|a| vec![(1 + (draws(&p, a).next() % balance as u64) as i64).min(99_999_999)]).collect();
        assert_eq!(amounts(&p, balance, 1), want, "balance {balance}");
        if balance == 3 {
            assert_eq!(want.iter().flatten().collect::<BTreeSet<_>>().len(), 3, "1 cent, 2 cents and the whole balance occur");
        }
        if balance == 150_000_000 {
            assert!(want.contains(&vec![99_999_999]) && want.iter().any(|of| of[0] < 99_999_999));
        }
    }
}

// @spec NC-GYM-CARD-WORLD-260
#[test]
fn a_short_payer_pays_one_cent_less_than_the_minimum_and_nothing_when_that_is_zero() {
    let p = quiet(4, 70, plain(Behaviour::Short));
    assert_eq!(amounts(&p, 1, 1), vec![vec![]; 4]);
    for (minimum, paid) in [(2, 1), (2_500, 2_499), (100_000_000, 99_999_999), (100_000_001, 99_999_999), (u32::MAX, 99_999_999)] {
        assert_eq!(amounts(&p, 20_000_000_000, minimum), vec![vec![paid]; 4], "minimum {minimum}");
    }
}

// @spec NC-GYM-CARD-WORLD-252, NC-GYM-CARD-WORLD-261, NC-GYM-CARD-WORLD-262
#[test]
fn a_payer_who_stops_pays_the_balance_of_the_drawn_number_of_first_statements_and_then_nothing() {
    for most in [0, 3] {
        // Closing days from January to June. The second statement has no balance and still counts as one.
        let p = quiet(60, 200, PaymentParams { payment_stop_max: most, ..plain(Behaviour::Stop) });
        let days: Vec<u32> = closings(&p, 0).into_iter().map(|(closing, _)| closing).collect();
        assert_eq!(days.len(), 7);
        let balance = |nth: usize| if nth == 1 { 0 } else { 100_000_000 - nth as i64 };
        let bill = |_, closing| {
            let balance = balance(days.iter().position(|d| *d == closing).unwrap());
            Bill { closing, due: closing + 25, balance, minimum: u32::from(balance > 0) }
        };
        let paid = payments_told(&p, &bill).0;
        let mut seen = BTreeSet::new();
        for a in 0..60 {
            let mut s = stream(p.seed, &[10, u64::from(a)]);
            s.next();
            let pays = (s.next() % (u64::from(most) + 1)) as usize;
            let want: Vec<i64> = (0..pays).map(balance).filter(|b| *b > 0).map(|b| b.min(99_999_999)).collect();
            assert_eq!(paid.iter().filter(|w| w.account == a).map(|w| w.value).collect::<Vec<_>>(), want, "account {a} pays {pays}");
            seen.insert(pays);
        }
        assert_eq!(seen.len() as u32, most + 1, "from no statement to the most");
    }
}

// @spec NC-GYM-CARD-WORLD-263
#[test]
fn an_over_payer_pays_the_balance_and_one_cent_up_to_the_most_beyond_it_without_overflow() {
    for most in [1, 5, 20_000, 99_999_999] {
        let p = quiet(60, 70, PaymentParams { payment_over_max: most, ..plain(Behaviour::Over) });
        for balance in [1, 640_000, 99_999_996, 99_999_999, i64::MAX - 1, i64::MAX] {
            let beyond: Vec<i64> = (0..60).map(|a| 1 + (draws(&p, a).next() % most as u64) as i64).collect();
            let want: Vec<Vec<i64>> = beyond.iter().map(|b| vec![balance.saturating_add(*b).min(99_999_999)]).collect();
            assert_eq!(amounts(&p, balance, 1), want, "balance {balance}, most {most}");
            if most == 5 {
                assert_eq!(beyond.into_iter().collect::<BTreeSet<_>>().len(), 5, "both ends of the draw occur");
            }
        }
    }
}

// ---- when

/// What precedes the day in the stream of a statement: one draw for `part` and `over`, none for the others.
fn after_the_amount(p: &WorldParams, a: u32, behaviour: Behaviour) -> nc_datagen::SplitMix64 {
    let mut s = draws(p, a);
    if matches!(behaviour, Behaviour::Part | Behaviour::Over) {
        s.next();
    }
    s
}

// @spec NC-GYM-CARD-WORLD-264, NC-GYM-CARD-WORLD-265, NC-GYM-CARD-WORLD-267
#[test]
fn a_payment_away_from_the_edges_has_the_drawn_day_hour_and_millisecond() {
    for behaviour in BEHAVIOURS {
        let set = PaymentParams { payment_late_max_days: 3, payment_stop_max: 0, ..plain(behaviour) };
        let p = quiet(80, 70, set);
        let mut days = BTreeSet::new();
        for (a, got) in first_payments(&p, 90_000, 2_500).iter().enumerate() {
            if behaviour == Behaviour::Stop {
                assert!(got.is_empty());
                continue;
            }
            let mut s = after_the_amount(&p, a as u32, behaviour);
            let day = if behaviour == Behaviour::Late {
                DUE + 1 + (s.next() % 3) as u32
            } else {
                DUE - row(&[30, 15, 10, 8, 6, 5, 4, 4, 3, 3, 2, 2, 2, 1, 1, 1, 1, 1, 1, 1, 1, 1], s.next()) as u32
            };
            s.next(); // decides that there is no edge
            let hour = row(&p.hour_weights, s.next()) as u64;
            let at_ms = u64::from(day) * DAY_MS + hour * 3_600_000 + s.next() % 3_600_000;
            assert_eq!(got.iter().map(|w| w.at_ns).collect::<Vec<_>>(), [at_ms * MS_NS], "{behaviour:?}, account {a}");
            days.insert(day);
        }
        match behaviour {
            Behaviour::Late => assert_eq!(days.into_iter().collect::<Vec<_>>(), [DUE + 1, DUE + 2, DUE + 3]),
            Behaviour::Stop => {}
            _ => assert!(days.contains(&DUE) && days.len() > 8 && days.last() == Some(&DUE), "{days:?}"),
        }
    }
    // One weight leaves the due day only; the 22nd is 21 days before it, still behind the statement.
    for (weights, day) in [(vec![7], DUE), ([vec![1; 21], vec![1_000_000]].concat(), DUE - 21)] {
        let p = quiet(20, 70, PaymentParams { payment_lead_weights: weights, ..plain(Behaviour::Full) });
        let on_the_day = first_payments(&p, 90_000, 2_500).iter().filter(|of| of[0].at_ns / MS_NS / DAY_MS == u64::from(day)).count();
        assert!(on_the_day >= 19, "{on_the_day}");
    }
}

// @spec NC-GYM-CARD-WORLD-266
#[test]
fn a_payment_at_an_edge_stands_on_one_of_the_four_milliseconds_around_the_due_day_and_the_next_closing_day() {
    // 5 February is the next closing day; for the behaviour the day drawn before plays no part.
    let after = |day: u32| (u64::from(day) + 1) * DAY_MS;
    let next = FIRST + 31;
    let instants = [after(DUE) - 1, after(DUE), after(next) - 1, after(next)];
    for behaviour in [Behaviour::Full, Behaviour::Part, Behaviour::Late] {
        let p = quiet(80, 70, PaymentParams { payment_edge_permille: 400, ..plain(behaviour) });
        let mut seen = BTreeSet::new();
        for (a, got) in first_payments(&p, 90_000, 2_500).iter().enumerate() {
            let mut s = after_the_amount(&p, a as u32, behaviour);
            s.next(); // the day
            if s.next() % 1000 < 400 {
                let k = (s.next() % 4) as usize;
                assert_eq!(got.iter().map(|w| w.at_ns).collect::<Vec<_>>(), [instants[k] * MS_NS], "{behaviour:?}, account {a}");
                seen.insert(k);
            } else {
                assert!(!instants.contains(&(got[0].at_ns / MS_NS)), "{behaviour:?}, account {a}");
            }
        }
        assert_eq!(seen.len(), 4, "{behaviour:?}: every instant occurs");
    }
    // The next closing day comes from the calendar: February has 29 days in 2028, 28 in 2029.
    for (start, closing, next) in [(JAN_1 + 31, JAN_1 + 35, JAN_1 + 64), (JAN_1 + 397, JAN_1 + 401, JAN_1 + 429)] {
        let always = PaymentParams { payment_edge_permille: 1000, ..plain(Behaviour::Full) };
        let p = WorldParams { start_date: start, end_date: start + 60, ..quiet(30, 1, always) };
        let bill = |_, c| Bill { closing: c, due: c + 25, balance: i64::from(c == closing), minimum: u32::from(c == closing) };
        let times: BTreeSet<u64> = payments_told(&p, &bill).0.iter().map(|w| w.at_ns / MS_NS).collect();
        let want = [after(closing + 25) - 1, after(closing + 25), after(next) - 1, after(next)];
        assert_eq!(times.into_iter().collect::<Vec<_>>(), want);
    }
}

// @spec NC-GYM-CARD-WORLD-268, NC-GYM-CARD-WORLD-272
#[test]
fn a_split_payment_is_two_at_one_instant_the_first_of_half_the_cents_truncated() {
    // Split or not is the last draw, behind two draws at an edge and three elsewhere.
    let p = quiet(80, 70, PaymentParams { payment_split_permille: 300, payment_edge_permille: 500, ..settings(&[Behaviour::Full]) });
    for (balance, halves) in [(2, vec![1, 1]), (3, vec![1, 2]), (90_001, vec![45_000, 45_001]), (i64::MAX, vec![49_999_999, 50_000_000])] {
        let mut seen = BTreeSet::new();
        for (a, got) in first_payments(&p, balance, 1).iter().enumerate() {
            let mut s = draws(&p, a as u32);
            s.next();
            let edge = s.next() % 1000 < 500;
            s.next();
            if !edge {
                s.next();
            }
            let split = s.next() % 1000 < 300;
            let want = if split { halves.clone() } else { vec![balance.min(99_999_999)] };
            assert_eq!(got.iter().map(|w| w.value).collect::<Vec<_>>(), want, "balance {balance}, account {a}");
            assert!(got.iter().all(|w| w.at_ns == got[0].at_ns));
            seen.insert((edge, split));
        }
        assert_eq!(seen.len(), 4, "both at an edge and elsewhere, split and whole");
    }
    let always = quiet(10, 70, PaymentParams { payment_split_permille: 1000, ..settings(&[Behaviour::Full]) });
    assert_eq!(amounts(&always, 1, 1), vec![vec![1]; 10], "a cent is not split");
}

// @spec NC-GYM-CARD-WORLD-269, NC-GYM-CARD-WORLD-277
#[test]
fn a_payment_at_or_after_the_end_of_the_range_is_not_written_and_each_half_is_counted() {
    // The due day is the last day: one instant is its last millisecond, the next is the end itself.
    let set = PaymentParams { payment_split_permille: 1000, payment_edge_permille: 1000, ..settings(&[Behaviour::Full]) };
    let p = quiet(60, DUE - JAN_1 + 1, set);
    assert_eq!(end_ms(&p), u64::from(DUE + 1) * DAY_MS);
    let inside = (0..60)
        .filter(|a| {
            let mut s = draws(&p, *a);
            s.next();
            s.next();
            s.next() % 4 == 0
        })
        .count();
    assert!(inside > 5 && inside < 30);
    let (payments, counts) = payments_told(&p, &only_first(90_000, 2_500));
    assert_eq!(payments.len(), 2 * inside);
    assert!(payments.iter().all(|w| w.at_ns == (end_ms(&p) - 1) * MS_NS));
    assert_eq!((counts.payments, counts.payments_beyond_range), (2 * inside as u64, 2 * (60 - inside as u64)));
}

// ---- number and place

// @spec NC-GYM-CARD-WORLD-271
#[test]
fn payments_are_numbered_from_zero_in_stream_order_also_when_a_late_one_is_overtaken() {
    let set = PaymentParams { payment_late_max_days: 31, payment_split_permille: 500, ..plain(Behaviour::Late) };
    let p = quiet(120, 160, set);
    // The balance tells the statement. Due days 31 and 22 days after closing by turns, so that many are overtaken.
    let bill = |_, closing: u32| {
        let due = closing + if closings(&p, 0).iter().position(|(c, _)| *c == closing).unwrap() % 2 == 0 { 31 } else { 22 };
        Bill { closing, due, balance: 2 * i64::from(closing), minimum: 1 }
    };
    let payments = payments_told(&p, &bill).0;
    let mut overtaken = 0;
    for a in 0..120 {
        let of: Vec<&Want> = payments.iter().filter(|w| w.account == a).collect();
        assert_eq!(of.iter().map(|w| w.number).collect::<Vec<_>>(), (0..of.len() as u32).collect::<Vec<_>>(), "account {a}");
        let statement = |w: &Want| if w.value > i64::from(JAN_1 + 365) { w.value } else { 2 * w.value };
        overtaken += of.windows(2).filter(|w| statement(w[0]) > statement(w[1])).count();
    }
    assert!(overtaken > 0, "no payment is overtaken");
}

// @spec NC-GYM-CARD-WORLD-065, NC-GYM-CARD-WORLD-272
#[test]
fn the_place_of_a_payment_goes_by_account_then_closing_day_then_half_behind_every_clearing() {
    let of = |account, closing_day, second| Place::Payment { account, closing_day, second };
    let places = [
        Place::Request { account: u32::MAX, key_day: u32::MAX, candidate: u32::MAX },
        Place::Clearing { account: u32::MAX, number: u32::MAX },
        of(0, 40, false),
        of(0, 40, true),
        of(0, 50, false),
        of(1, 30, false),
        of(1, 30, true),
        of(256, 10, false),
    ];
    assert!(places.windows(2).all(|pair| pair[0] < pair[1]), "{places:?}");
}

// @spec NC-GYM-CARD-WORLD-272
#[test]
fn payments_of_one_instant_stand_by_account_with_the_first_half_before_the_second() {
    let set = PaymentParams { payment_split_permille: 500, payment_edge_permille: 1000, ..settings(&[Behaviour::Full]) };
    let p = quiet(60, 70, set);
    // An odd balance tells the first half from the second, and the account from every other.
    let bill = |a, closing| Bill { closing, due: closing + 25, balance: 100_001 + 10 * i64::from(a), minimum: 1 };
    let payments = payments_told(&p, &bill).0;
    let (mut accounts, mut halves) = (0, 0);
    for pair in payments.windows(2).filter(|pair| pair[0].at_ns == pair[1].at_ns) {
        assert!(pair[0].account <= pair[1].account, "{pair:?}");
        if pair[0].account == pair[1].account {
            assert_eq!(pair[1].value, pair[0].value + 1, "{pair:?}");
            halves += 1;
        } else {
            accounts += 1;
        }
    }
    assert!(accounts > 40 && halves > 20, "{accounts} {halves}");
}

// @spec NC-GYM-CARD-WORLD-065, NC-GYM-CARD-WORLD-068
#[test]
fn a_payment_on_a_boundary_follows_the_tick_the_checkpoint_the_requests_and_the_clearings_of_its_instant() {
    // One account whose daily burst of 1,000 one second apart runs past midnight; clearings fall on midnight.
    // Wanted is a burst with an attempt exactly at the first millisecond after the due day, and the payment there.
    let base = WorldParams {
        start_date: FIRST,
        end_date: DUE + 2,
        burst_permille: 1000,
        burst_size_min: 1000,
        burst_size_max: 1000,
        burst_gap_max_s: 1,
        hour_weights: hours(&[23]),
        prompt_permille: 0,
        clearing_lag_weights: vec![1],
        submission_step_s: 86_400,
        ..quiet(1, 1, PaymentParams { payment_edge_permille: 1000, ..plain(Behaviour::Full) })
    };
    let midnight = u64::from(DUE + 1) * DAY_MS;
    let p = seed_where(&base, &|p| {
        let mut s = draws(p, 0);
        s.next();
        s.next();
        s.next() % 4 == 1 && burst(p, 0, DUE).unwrap().0.contains(&midnight)
    });
    let (events, _, counts) = hear(&p, &|_, _| true, &|a, closing| Some(only_first(90_000, 2_500)(a, closing)));
    assert_eq!(counts.unwrap().payments, 1);
    let mut ranks: Vec<u8> = events.iter().filter(|w| w.at_ns == midnight * MS_NS).map(|w| w.rank).collect();
    ranks.dedup();
    assert_eq!(ranks, [TICK, CHECKPOINT, REQUEST, CLEARING, PAYMENT]);
    let messages: Vec<u64> = events.iter().filter(|w| (OPEN..=PAYMENT).contains(&w.rank)).map(|w| w.sequence).collect();
    assert_eq!(messages, (1..=messages.len() as u64).collect::<Vec<_>>(), "payments share the count of the other messages");
}

// ---- the leg

/// The payment of `rules-design.md` §3.6.
const KNOWN: [&str; 5] = [
    "09000000000000000090b0dce3d16d19",
    "03000000050001a01027000000000000",
    "0000000000000000efcdb29701000000",
    "00000000000000000000000000000000",
    "01000000000000000000000000000000",
];

fn hex(bytes: &[u8]) -> String {
    bytes.iter().map(|b| format!("{b:02x}")).collect()
}

#[test]
fn the_test_helper_encodes_the_known_payment_of_the_rules() {
    let known = record(9, 1_832_351_400_000_000_000, 3, 5, 1, 0xA0, 10_000, &payment_payload(1, 0));
    assert_eq!(hex(&known[..80]), KNOWN.concat());
}

// @spec NC-GYM-CARD-WORLD-270
#[test]
fn a_payment_is_encoded_as_one_leg_to_the_ledger_slot_with_account_number_amount_and_time() {
    use crate::wire::record::to_bytes;
    let run = crate::wire::RunParams { accounts: 2, start_day: JAN_1, days: 31, approvals: 4, issuers: 1, rules_version: 2, late_fee_first: 0, late_fee_repeat: 0, hold_days: 0, run_tag: 1 };
    let ids = crate::wire::RunConstants::new(&run).unwrap();
    let payment = |message, at_ns, account, number, amount| {
        let (leg, second) = super::super::encode(&ids, &Event::Payment { message, at_ns, account, number, amount });
        assert!(second.is_none());
        *to_bytes(&leg)
    };
    assert_eq!(hex(&payment(9, 1_832_351_400_000_000_000, 0, 0, 10_000)[..80]), KNOWN.concat());
    let want = record(70_000, 1_832_351_400_001_000_000, 4, 5, 1, 0xA0, 99_999_999, &payment_payload(2, 241));
    assert_eq!(payment(70_000, 1_832_351_400_001_000_000, 1, 241, 99_999_999), want);
}

// ---- with the oracle

/// Hears the world, encodes it with the test helper and lets the oracle answer.
struct Oracle<'a> {
    p: &'a WorldParams,
    model: crate::world::OracleModel,
    events: Vec<Want>,
    approved: BTreeSet<(u32, u32)>,
    bills: BTreeMap<(u32, u32), Bill>,
}

impl Listener for Oracle<'_> {
    fn tell(&mut self, event: &Event) -> Result<bool, WorldError> {
        let w = flat(event);
        let mut egress = false;
        for r in records(self.p, &[w]) {
            let answer = self.model.push(&r);
            assert!(!answer.dead_lettered, "event {}: {w:?}", self.events.len());
            egress |= answer.egress;
        }
        self.events.push(w);
        if egress {
            self.approved.insert((w.account, w.number));
        }
        Ok(egress)
    }
    fn statement(&mut self, account: u32) -> Option<StatementAsked> {
        let s = self.model.last_statement(account)?;
        let bill = Bill { closing: s.closing_day, due: s.due_day, balance: s.new_balance, minimum: s.minimum_due };
        assert_eq!(self.bills.insert((account, s.closing_day), bill), None, "asked twice");
        Some(s)
    }
}

/// The world as the oracle judges it, compared with the second telling under the same answers.
fn judged(p: &WorldParams) -> Oracle<'_> {
    let mut oracle =
        Oracle { p, model: crate::world::OracleModel::new(p).unwrap(), events: Vec::new(), approved: BTreeSet::new(), bills: BTreeMap::new() };
    let counts = play(p, &mut oracle).unwrap();
    let (want, [_, beyond]) = events_with(p, &|a, n| oracle.approved.contains(&(a, n)), &|a, closing| oracle.bills[&(a, closing)]);
    assert!(oracle.events == want, "the oracle's world is the second telling under its answers");
    assert_eq!(counts.payments_beyond_range, beyond);
    oracle
}

// @spec NC-GYM-CARD-WORLD-311
#[test]
fn the_set_payments_reaches_a_minimum_above_the_floor_and_a_whole_balance_below_it() {
    let p = payments();
    assert!(largest_count(&p) <= 192, "N holds the busiest account");
    let bills = judged(&p).bills;
    assert!(bills.values().any(|b| b.balance > 250_000 && b.minimum > 2_500), "{bills:?}");
    assert!(bills.values().any(|b| (1..=2_499).contains(&b.balance) && i64::from(b.minimum) == b.balance), "{bills:?}");
}

// @spec NC-GYM-CARD-WORLD-310
#[test]
fn late_payers_with_a_month_to_be_late_overtake_themselves_in_the_variant_of_128_accounts() {
    let set = PaymentParams { payer_classes: vec![PayerClass { behaviour: Behaviour::Late, weight: 1 }], payment_late_max_days: 31, ..{
        let Rules::V2(set) = payments().rules else { unreachable!() };
        set
    } };
    let p = WorldParams { accounts: 128, rules: Rules::V2(set), ..payments() };
    let oracle = judged(&p);
    assert!(overtaken(&p, &|a, closing| oracle.bills[&(a, closing)]) > 0, "a payment for a statement stands before one for an earlier statement");
}
