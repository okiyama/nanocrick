// lane: world-gen
//! Test support: the world a second time, written from `world-design.md` §3 to §5 and `rules-design.md`
//! §2.4 and §3 alone, in the plainest form: everything is held in memory and sorted at the end. It calls
//! nothing of the generator, of `wire` or of another module of this crate. The unit tests of `generate.rs`
//! and `tests/world-gen.rs` both include this file; the includer names `WorldParams` and its rows.
#![allow(dead_code)]

use super::{ActivityClass, Behaviour, Category, HoldParams, LateFeeParams, LimitBand, LimitParams, PayerClass, PaymentParams, Rules, WorldParams};
use nc_datagen::{splitmix64_once, SplitMix64};

pub const DAY_MS: u64 = 86_400_000;
pub const MS_NS: u64 = 1_000_000;
/// 2028-01-01.
pub const JAN_1: u32 = 21_184;

pub const TICK: u8 = 0;
pub const CHECKPOINT: u8 = 1;
pub const OPEN: u8 = 2;
pub const REQUEST: u8 = 3;
pub const CLEARING: u8 = 4;
pub const PAYMENT: u8 = 5;
pub const LIMIT: u8 = 6;
pub const END: u8 = 7;

/// The behaviours of §2.4, in the order of its table.
pub const BEHAVIOURS: [Behaviour; 7] =
    [Behaviour::Full, Behaviour::Minimum, Behaviour::Part, Behaviour::Short, Behaviour::Late, Behaviour::Stop, Behaviour::Over];

/// The set `slice`, typed from the tables of §2.1, §2.2 and §4.2.
pub fn slice() -> WorldParams {
    let band = |weight, low, high| LimitBand { weight, low, high };
    let class = |weight, rate| ActivityClass { weight, rate };
    let category = |code, weight, low, high| Category { code, weight, low, high };
    WorldParams {
        rules: Rules::V1,
        seed: 0x4341_5244_5945_4152,
        accounts: 1000,
        start_date: JAN_1,
        end_date: JAN_1 + 30,
        settlement_period_s: 3600,
        approvals_per_account: 256,
        issuers: 4,
        merchants: 500,
        limit_bands: vec![band(40, 50_000, 150_000), band(40, 160_000, 800_000), band(20, 810_000, 2_500_000)],
        limit_step: 10_000,
        cycle_day_min: 1,
        cycle_day_max: 28,
        activity_classes: vec![class(60, 300), class(30, 1_200), class(10, 4_000)],
        candidates_per_day: 24,
        hour_weights: vec![1, 1, 1, 1, 1, 2, 4, 8, 10, 10, 10, 12, 16, 14, 10, 10, 12, 16, 18, 16, 12, 8, 5, 3],
        burst_permille: 5,
        burst_size_min: 2,
        burst_size_max: 20,
        burst_gap_max_s: 90,
        categories: vec![
            category(5411, 30, 500, 20_000),
            category(5812, 22, 800, 12_000),
            category(5541, 12, 1_500, 9_000),
            category(5999, 12, 500, 25_000),
            category(4111, 10, 200, 1_000),
            category(4899, 8, 500, 6_000),
            category(5732, 4, 2_000, 150_000),
            category(4511, 2, 8_000, 120_000),
        ],
        submission_step_s: 900,
        clearing_lag_weights: vec![55, 30, 10, 3, 2],
        prompt_permille: 20,
        prompt_max_s: 600,
    }
}

/// The payment settings of §2.4 at their defaults, but every behaviour of `behaviours` with weight 1.
pub fn settings(behaviours: &[Behaviour]) -> PaymentParams {
    PaymentParams {
        payer_classes: behaviours.iter().map(|b| PayerClass { behaviour: *b, weight: 1 }).collect(),
        payment_lead_weights: vec![30, 15, 10, 8, 6, 5, 4, 4, 3, 3, 2, 2, 2, 1, 1, 1, 1, 1, 1, 1, 1, 1],
        payment_late_max_days: 10,
        payment_stop_max: 6,
        payment_over_max: 20_000,
        payment_split_permille: 100,
        payment_edge_permille: 100,
    }
}

/// The set `payments`, typed from §2.4.
pub fn payments() -> WorldParams {
    let settings = PaymentParams {
        payment_stop_max: 2,
        payment_over_max: 50_000,
        payment_split_permille: 300,
        payment_edge_permille: 400,
        ..settings(&BEHAVIOURS)
    };
    WorldParams {
        rules: Rules::V2(settings),
        accounts: 32,
        end_date: JAN_1 + 65,
        settlement_period_s: 14_400,
        approvals_per_account: 192,
        cycle_day_min: 5,
        cycle_day_max: 8,
        activity_classes: [300, 600, 1_200].map(|rate| ActivityClass { weight: 1, rate }).to_vec(),
        burst_permille: 10,
        ..slice()
    }
}

/// `p`, a world of version 2, at version 3 with these late fee amounts.
pub fn at_3(p: &WorldParams, late_fee_first: u32, late_fee_repeat: u32) -> WorldParams {
    let Rules::V2(set) = &p.rules else { panic!("a world of version 2") };
    WorldParams { rules: Rules::V3(set.clone(), LateFeeParams { late_fee_first, late_fee_repeat }), ..p.clone() }
}

/// `p`, a world of version 2, at version 4 with these settings of §2.6 and the default late fee amounts.
pub fn at_4(p: &WorldParams, hold_days: u32, uncleared_permille: u32) -> WorldParams {
    let Rules::V2(set) = &p.rules else { panic!("a world of version 2") };
    let fees = LateFeeParams { late_fee_first: 3_000, late_fee_repeat: 4_100 };
    WorldParams { rules: Rules::V4(set.clone(), fees, HoldParams { hold_days, uncleared_permille }), ..p.clone() }
}

/// `p`, a world of version 4, at version 5 with these settings of §2.7.
pub fn at_5(p: &WorldParams, limits: LimitParams) -> WorldParams {
    let Rules::V4(set, fees, holds) = &p.rules else { panic!("a world of version 4") };
    WorldParams { rules: Rules::V5(set.clone(), fees.clone(), holds.clone(), limits), ..p.clone() }
}

/// Settings of §2.7: accounts per 1,000, the range of the limit, the first day and the number of days.
pub fn limit_settings(permille: u32, (min, max): (u32, u32), first_day: u32, spread_days: u32) -> LimitParams {
    LimitParams {
        request_limit_permille: permille,
        request_limit_min: min,
        request_limit_max: max,
        request_limit_first_day: first_day,
        request_limit_spread_days: spread_days,
    }
}

/// The set `limits`, typed from §2.7.
pub fn limits() -> WorldParams {
    let payer = |behaviour, weight| PayerClass { behaviour, weight };
    let payer_classes = vec![
        payer(Behaviour::Full, 4),
        payer(Behaviour::Minimum, 3),
        payer(Behaviour::Part, 1),
        payer(Behaviour::Short, 1),
        payer(Behaviour::Late, 2),
        payer(Behaviour::Stop, 1),
    ];
    let set = PaymentParams { payer_classes, payment_stop_max: 4, payment_edge_permille: 250, ..settings(&BEHAVIOURS) };
    let two = WorldParams {
        rules: Rules::V2(set),
        accounts: 24,
        end_date: JAN_1 + 365, // 2028-12-31
        settlement_period_s: 86_400,
        limit_bands: vec![LimitBand { weight: 1, low: 300_000, high: 900_000 }],
        activity_classes: [200, 600].map(|rate| ActivityClass { weight: 1, rate }).to_vec(),
        burst_size_max: 8,
        ..slice()
    };
    at_5(&at_4(&two, 7, 50), limit_settings(700, (4, 12), 213, 28))
}

/// The set `expiry`, typed from §2.6.
pub fn expiry() -> WorldParams {
    let payer = |behaviour, weight| PayerClass { behaviour, weight };
    let payer_classes = vec![
        payer(Behaviour::Full, 2),
        payer(Behaviour::Minimum, 1),
        payer(Behaviour::Short, 1),
        payer(Behaviour::Late, 1),
        payer(Behaviour::Stop, 1),
    ];
    let set = PaymentParams { payer_classes, payment_stop_max: 2, ..settings(&BEHAVIOURS) };
    let two = WorldParams {
        rules: Rules::V2(set),
        accounts: 24,
        end_date: JAN_1 + 69, // 2028-03-10
        settlement_period_s: 14_400,
        approvals_per_account: 256,
        limit_bands: vec![LimitBand { weight: 1, low: 50_000, high: 150_000 }],
        cycle_day_min: 5,
        cycle_day_max: 8,
        activity_classes: [1_200, 2_000].map(|rate| ActivityClass { weight: 1, rate }).to_vec(),
        clearing_lag_weights: vec![40, 30, 30],
        ..slice()
    };
    at_4(&two, 3, 200)
}

/// The set `fees`, typed from §2.5.
pub fn fees() -> WorldParams {
    let payer = |behaviour, weight| PayerClass { behaviour, weight };
    let payer_classes = vec![
        payer(Behaviour::Full, 4),
        payer(Behaviour::Minimum, 4),
        payer(Behaviour::Part, 1),
        payer(Behaviour::Short, 1),
        payer(Behaviour::Late, 1),
        payer(Behaviour::Stop, 2),
        payer(Behaviour::Over, 1),
    ];
    let set = PaymentParams { payer_classes, payment_stop_max: 2, payment_edge_permille: 250, ..settings(&BEHAVIOURS) };
    WorldParams {
        rules: Rules::V3(set, LateFeeParams { late_fee_first: 2_000, late_fee_repeat: 2_900 }),
        accounts: 48,
        start_date: JAN_1 + 152, // 2028-06-01
        end_date: JAN_1 + 516,   // 2029-05-31
        settlement_period_s: 86_400,
        approvals_per_account: 128,
        limit_bands: vec![LimitBand { weight: 1, low: 2_000_000, high: 4_000_000 }],
        activity_classes: [50, 200].map(|rate| ActivityClass { weight: 1, rate }).to_vec(),
        burst_permille: 0,
        ..slice()
    }
}

/// A small busy world: 7 accounts, 6 days, bursts on two days of five, both kinds of clearing common.
pub fn small() -> WorldParams {
    WorldParams {
        accounts: 7,
        end_date: JAN_1 + 5,
        settlement_period_s: 21_600,
        approvals_per_account: 300,
        merchants: 40,
        burst_permille: 400,
        prompt_permille: 300,
        ..slice()
    }
}

/// Hour weights that put (nearly) every purchase into the given hours.
pub fn hours(chosen: &[usize]) -> Vec<u32> {
    (0..24).map(|h| if chosen.contains(&h) { 1_000_000 } else { 1 }).collect()
}

/// `key(concern, x1, …, xn)` of §3.1; `parts` begins with the concern number.
pub fn stream(seed: u64, parts: &[u64]) -> SplitMix64 {
    let mut k = splitmix64_once(seed);
    for v in parts {
        k = splitmix64_once(k ^ v);
    }
    SplitMix64::new(k)
}

/// `weighted` of §3.1 on one raw draw.
pub fn row(weights: &[u32], raw: u64) -> usize {
    let x = raw % weights.iter().map(|w| u64::from(*w)).sum::<u64>();
    (0..weights.len()).find(|i| weights[..=*i].iter().map(|w| u64::from(*w)).sum::<u64>() > x).unwrap()
}

/// Limit, cycle day and rate of an account (§4.1).
pub fn account(p: &WorldParams, a: u32) -> (i64, u8, u32) {
    let mut s = stream(p.seed, &[1, u64::from(a)]);
    let band = &p.limit_bands[row(&p.limit_bands.iter().map(|b| b.weight).collect::<Vec<_>>(), s.next())];
    let steps = (band.high - band.low) / p.limit_step + 1;
    let limit = band.low + p.limit_step * (s.next() % steps as u64) as i64;
    let cycle_day = u64::from(p.cycle_day_min) + stream(p.seed, &[2, u64::from(a)]).next() % u64::from(p.cycle_day_max - p.cycle_day_min + 1);
    let weights: Vec<u32> = p.activity_classes.iter().map(|c| c.weight).collect();
    let rate = p.activity_classes[row(&weights, stream(p.seed, &[3, u64::from(a)]).next())].rate;
    (limit, cycle_day as u8, rate)
}

/// Category code, amount range and submission second of a merchant (§4.2).
pub fn merchant(p: &WorldParams, m: u32) -> (u16, i64, i64, u32) {
    let mut s = stream(p.seed, &[4, u64::from(m)]);
    let c = &p.categories[row(&p.categories.iter().map(|c| c.weight).collect::<Vec<_>>(), s.next())];
    let submission = u64::from(p.submission_step_s) * (s.next() % u64::from(86_400 / p.submission_step_s));
    (c.code, c.low, c.high, submission as u32)
}

/// A purchase attempt (§4.3).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Purchase {
    pub time_ms: u64,
    pub account: u32,
    pub key_day: u32,
    pub candidate: u32,
    pub merchant: u32,
    pub amount: i64,
}

/// 00:00 UTC of the day after `end_date`, in milliseconds.
pub fn end_ms(p: &WorldParams) -> u64 {
    (u64::from(p.end_date) + 1) * DAY_MS
}

/// Start of a burst, when the key has one: its times in milliseconds and its merchant (§4.3).
pub fn burst(p: &WorldParams, a: u32, day: u32) -> Option<(Vec<u64>, u32)> {
    let mut s = stream(p.seed, &[7, u64::from(a), u64::from(day)]);
    if s.next() % 1000 >= u64::from(p.burst_permille) {
        return None;
    }
    let size = u64::from(p.burst_size_min) + s.next() % u64::from(p.burst_size_max - p.burst_size_min + 1);
    let hour = row(&p.hour_weights, s.next()) as u64;
    let mut t = u64::from(day) * DAY_MS + hour * 3_600_000 + s.next() % 3_600_000;
    let m = (s.next() % u64::from(p.merchants)) as u32;
    let mut times = vec![t];
    for _ in 1..size {
        t += (1 + s.next() % u64::from(p.burst_gap_max_s)) * 1000;
        times.push(t);
    }
    Some((times, m))
}

/// Every attempt of one account and key day, those at or after the end of the range included.
pub fn drawn(p: &WorldParams, a: u32, day: u32) -> Vec<Purchase> {
    let mut out = Vec::new();
    let mut add = |candidate: u32, time_ms: u64, of_burst: Option<u32>| {
        let mut s = stream(p.seed, &[6, u64::from(a), u64::from(day), u64::from(candidate)]);
        let first = (s.next() % u64::from(p.merchants)) as u32;
        let m = of_burst.unwrap_or(first);
        let (_, low, high, _) = merchant(p, m);
        let w = (high - low + 1) as u64;
        let (x, y) = (s.next() % w, s.next() % w);
        out.push(Purchase { time_ms, account: a, key_day: day, candidate, merchant: m, amount: low + x.min(y) as i64 });
    };
    let rate = account(p, a).2;
    for j in 0..p.candidates_per_day {
        let mut s = stream(p.seed, &[5, u64::from(a), u64::from(day), u64::from(j)]);
        if s.next() % (1000 * u64::from(p.candidates_per_day)) < u64::from(rate) {
            let hour = row(&p.hour_weights, s.next()) as u64;
            add(j, u64::from(day) * DAY_MS + hour * 3_600_000 + s.next() % 3_600_000, None);
        }
    }
    if let Some((times, m)) = burst(p, a, day) {
        for (i, t) in times.iter().enumerate() {
            add(p.candidates_per_day + i as u32, *t, Some(m));
        }
    }
    out
}

/// The attempts inside the range in stream order, each with its request number (§4.4, §5.1).
pub fn requests(p: &WorldParams) -> Vec<(Purchase, u32)> {
    let mut all = Vec::new();
    for a in 0..p.accounts {
        for day in p.start_date..=p.end_date {
            all.extend(drawn(p, a, day).into_iter().filter(|x| x.time_ms < end_ms(p)));
        }
    }
    all.sort_by_key(|x| (x.time_ms, x.account, x.key_day, x.candidate));
    let mut next = vec![0u32; p.accounts as usize];
    all.into_iter()
        .map(|x| {
            let n = next[x.account as usize];
            next[x.account as usize] += 1;
            (x, n)
        })
        .collect()
}

/// Whether the clearing of an attempt is prompt, and its time in milliseconds, also beyond the range (§4.4).
pub fn clearing(p: &WorldParams, x: &Purchase) -> (bool, u64) {
    let mut s = stream(p.seed, &[8, u64::from(x.account), u64::from(x.key_day), u64::from(x.candidate)]);
    if s.next() % 1000 < u64::from(p.prompt_permille) {
        return (true, x.time_ms + (1 + s.next() % u64::from(p.prompt_max_s)) * 1000);
    }
    let lag = 1 + row(&p.clearing_lag_weights, s.next()) as u64;
    (false, (x.time_ms / DAY_MS + lag) * DAY_MS + u64::from(merchant(p, x.merchant).3) * 1000)
}

/// Whether nobody ever submits the clearing of this attempt, should it be approved (§3.1, §4.4).
pub fn never_cleared(p: &WorldParams, x: &Purchase) -> bool {
    let (Rules::V4(.., holds) | Rules::V5(.., holds, _)) = &p.rules else { return false };
    stream(p.seed, &[12, u64::from(x.account), u64::from(x.key_day), u64::from(x.candidate)]).next() % 1000 < u64::from(holds.uncleared_permille)
}

/// The request limit of an account and its time in milliseconds, also beyond the range; none for an account that is given
/// none (§3.1, §4.7).
pub fn request_limit(p: &WorldParams, a: u32) -> Option<(u64, i64)> {
    let Rules::V5(.., set) = &p.rules else { return None };
    let mut s = stream(p.seed, &[13, u64::from(a)]);
    let [given, height, day, ms] = [1_000, u64::from(set.request_limit_max - set.request_limit_min) + 1, u64::from(set.request_limit_spread_days), DAY_MS].map(|n| s.next() % n);
    let at_ms = (u64::from(p.start_date) + u64::from(set.request_limit_first_day) + day) * DAY_MS + ms;
    (given < u64::from(set.request_limit_permille)).then_some((at_ms, i64::from(set.request_limit_min) + height as i64))
}

/// Limits of the world that fall beyond the range (§4.7).
pub fn limits_beyond(p: &WorldParams) -> u64 {
    (0..p.accounts).filter_map(|a| request_limit(p, a)).filter(|(at_ms, _)| *at_ms >= end_ms(p)).count() as u64
}

/// What a statement says (§4.5): closing day, due day, balance and minimum payment.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Bill {
    pub closing: u32,
    pub due: u32,
    pub balance: i64,
    pub minimum: u32,
}

/// Every day from 2000-01-01 to `last` that is the `dom`-th of its month, by walking the calendar.
pub fn days_of_month(dom: u32, last: u32) -> Vec<u32> {
    let (mut first, mut y, mut m) = (10_957u32, 2000u32, 0usize);
    let mut out = Vec::new();
    while first + dom - 1 <= last {
        out.push(first + dom - 1);
        let leap = (y % 4 == 0 && y % 100 != 0) || y % 400 == 0;
        first += [31, if leap { 29 } else { 28 }, 31, 30, 31, 30, 31, 31, 30, 31, 30, 31][m];
        (y, m) = if m == 11 { (y + 1, 0) } else { (y, m + 1) };
    }
    out
}

/// The closing days of an account in the range, each with the next one by the calendar, which can lie beyond it.
pub fn closings(p: &WorldParams, a: u32) -> Vec<(u32, u32)> {
    let all = days_of_month(u32::from(account(p, a).1), p.end_date + 31);
    all.windows(2).map(|w| (w[0], w[1])).filter(|(day, _)| (p.start_date..=p.end_date).contains(day)).collect()
}

/// Behaviour of an account and the number of statements it pays if it is one that stops (§3.1, §2.4).
pub fn payer(p: &WorldParams, a: u32) -> (Behaviour, u64) {
    let (Rules::V2(set) | Rules::V3(set, _) | Rules::V4(set, ..) | Rules::V5(set, ..)) = &p.rules else { panic!("a world with payments") };
    let mut s = stream(p.seed, &[10, u64::from(a)]);
    let class = row(&set.payer_classes.iter().map(|c| c.weight).collect::<Vec<_>>(), s.next());
    (set.payer_classes[class].behaviour, s.next() % (u64::from(set.payment_stop_max) + 1))
}

/// Time in milliseconds and amount of each payment for a statement, also beyond the range (§4.6). `nth`
/// statements of the account precede it; `next` is the account's next closing day.
pub fn paid(p: &WorldParams, a: u32, nth: u64, next: u32, bill: &Bill) -> Vec<(u64, i64)> {
    let (Rules::V2(set) | Rules::V3(set, _) | Rules::V4(set, ..) | Rules::V5(set, ..)) = &p.rules else { panic!("a world with payments") };
    let (behaviour, pays) = payer(p, a);
    let mut s = stream(p.seed, &[11, u64::from(a), u64::from(bill.closing)]);
    let balance = i128::from(bill.balance);
    if balance <= 0 {
        return Vec::new();
    }
    let wanted = match behaviour {
        Behaviour::Full | Behaviour::Late => balance,
        Behaviour::Minimum => i128::from(bill.minimum),
        Behaviour::Part => 1 + i128::from(s.next()) % balance,
        Behaviour::Short => i128::from(bill.minimum) - 1,
        Behaviour::Stop => if nth < pays { balance } else { 0 },
        Behaviour::Over => balance + 1 + i128::from(s.next()) % i128::from(set.payment_over_max),
    };
    let amount = wanted.min(99_999_999) as i64;
    if amount == 0 {
        return Vec::new();
    }
    let day = if behaviour == Behaviour::Late {
        u64::from(bill.due) + 1 + s.next() % u64::from(set.payment_late_max_days)
    } else {
        u64::from(bill.due) - row(&set.payment_lead_weights, s.next()) as u64
    };
    let at_ms = if s.next() % 1000 < u64::from(set.payment_edge_permille) {
        let after = |day: u32| (u64::from(day) + 1) * DAY_MS;
        [after(bill.due) - 1, after(bill.due), after(next) - 1, after(next)][(s.next() % 4) as usize]
    } else {
        let hour = row(&p.hour_weights, s.next()) as u64;
        day * DAY_MS + hour * 3_600_000 + s.next() % 3_600_000
    };
    if s.next() % 1000 < u64::from(set.payment_split_permille) && amount >= 2 {
        vec![(at_ms, amount / 2), (at_ms, amount - amount / 2)]
    } else {
        vec![(at_ms, amount)]
    }
}

/// Payments of `p` that are written after a payment for a later statement of their account.
pub fn overtaken(p: &WorldParams, bill: &dyn Fn(u32, u32) -> Bill) -> usize {
    let mut found = 0;
    for a in 0..p.accounts {
        let mut latest = 0;
        for (nth, (closing, next)) in closings(p, a).into_iter().enumerate() {
            let times = paid(p, a, nth as u64, next, &bill(a, closing));
            let written: Vec<u64> = times.into_iter().map(|(at_ms, _)| at_ms).filter(|t| *t < end_ms(p)).collect();
            found += usize::from(written.iter().any(|t| *t < latest));
            latest = written.into_iter().fold(latest, u64::max);
        }
    }
    found
}

/// One event of the stream, flat: a control record, or a message with all its legs.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Want {
    pub rank: u8,
    pub at_ns: u64,
    /// `sequence_id`: tick number, epoch, message number or 0.
    pub sequence: u64,
    /// The account of a message and its request or payment number; 0 where there is none.
    pub account: u32,
    pub number: u32,
    /// Credit limit or amount.
    pub value: i64,
    pub cycle_day: u8,
    pub merchant: u32,
    pub mcc: u16,
}

pub const NOTHING: Want = Want { rank: END, at_ns: 0, sequence: 0, account: 0, number: 0, value: 0, cycle_day: 0, merchant: 0, mcc: 0 };

/// The whole stream when the model approves the requests `approve(account, number)` (§5), and the number
/// of approved requests whose clearing falls beyond the range.
pub fn events(p: &WorldParams, approve: &dyn Fn(u32, u32) -> bool) -> (Vec<Want>, u64) {
    let (all, [clearings, _]) = events_with(p, approve, &|_, _| panic!("a version 1 world asks for no statement"));
    (all, clearings)
}

/// As [`events`], for a world of version 1 to 5 whose model gives `bill(account, closing day)` for each
/// closing day. The second value counts the clearings and the payments beyond the range.
pub fn events_with(p: &WorldParams, approve: &dyn Fn(u32, u32) -> bool, bill: &dyn Fn(u32, u32) -> Bill) -> (Vec<Want>, [u64; 2]) {
    let start_ns = u64::from(p.start_date) * DAY_MS * MS_NS;
    let period_ns = u64::from(p.settlement_period_s) * 1_000_000_000;
    let mut all: Vec<(Want, u64)> = Vec::new(); // with the place among requests of one time
    let ticks = u64::from(p.end_date - p.start_date + 1) * 86_400 / u64::from(p.settlement_period_s);
    let mut epoch = 0;
    for k in 0..=ticks {
        let at_ns = start_ns + k * period_ns;
        all.push((Want { rank: TICK, at_ns, sequence: k + 1, ..NOTHING }, 0));
        if at_ns % (DAY_MS * MS_NS) == 0 {
            epoch += 1;
            all.push((Want { rank: CHECKPOINT, at_ns, sequence: epoch, ..NOTHING }, 0));
        }
    }
    for a in 0..p.accounts {
        let (limit, cycle_day, _) = account(p, a);
        all.push((Want { rank: OPEN, at_ns: start_ns - period_ns, account: a, value: limit, cycle_day, ..NOTHING }, u64::from(a)));
    }
    let mut beyond = 0;
    for (i, (x, n)) in requests(p).iter().enumerate() {
        let mcc = merchant(p, x.merchant).0;
        let request = Want {
            rank: REQUEST,
            at_ns: x.time_ms * MS_NS,
            account: x.account,
            number: *n,
            value: x.amount,
            merchant: x.merchant,
            mcc,
            ..NOTHING
        };
        all.push((request, i as u64));
        if approve(x.account, *n) && !never_cleared(p, x) {
            let (_, at_ms) = clearing(p, x);
            if at_ms < end_ms(p) {
                all.push((Want { rank: CLEARING, at_ns: at_ms * MS_NS, ..request }, u64::from(x.account) << 32 | u64::from(*n)));
            } else {
                beyond += 1;
            }
        }
    }
    let mut payments_beyond = 0;
    if let Rules::V2(_) | Rules::V3(..) | Rules::V4(..) | Rules::V5(..) = p.rules {
        for a in 0..p.accounts {
            for (nth, (closing, next)) in closings(p, a).into_iter().enumerate() {
                for (half, (at_ms, value)) in paid(p, a, nth as u64, next, &bill(a, closing)).into_iter().enumerate() {
                    if at_ms < end_ms(p) {
                        let place = u64::from(a) << 32 | u64::from(closing) << 1 | half as u64;
                        all.push((Want { rank: PAYMENT, at_ns: at_ms * MS_NS, account: a, value, ..NOTHING }, place));
                    } else {
                        payments_beyond += 1;
                    }
                }
            }
        }
    }
    for a in 0..p.accounts {
        if let Some((at_ms, value)) = request_limit(p, a).filter(|(at_ms, _)| *at_ms < end_ms(p)) {
            all.push((Want { rank: LIMIT, at_ns: at_ms * MS_NS, account: a, value, ..NOTHING }, u64::from(a)));
        }
    }
    all.push((Want { rank: END, at_ns: end_ms(p) * MS_NS, ..NOTHING }, 0));
    all.sort_by_key(|(w, place)| (w.at_ns, w.rank, *place));
    let mut message = 0;
    let mut next_payment = vec![0; p.accounts as usize];
    for (w, _) in &mut all {
        if (OPEN..=LIMIT).contains(&w.rank) {
            message += 1;
            w.sequence = message;
        }
        if w.rank == PAYMENT {
            w.number = next_payment[w.account as usize];
            next_payment[w.account as usize] += 1;
        }
    }
    (all.into_iter().map(|(w, _)| w).collect(), [beyond, payments_beyond])
}

/// Calendar months the range touches (§5.2), by walking the days since 2000-01-01.
pub fn months(p: &WorldParams) -> u32 {
    let (mut day, mut y, mut m, mut d) = (10_957u32, 2000u32, 1usize, 1u32);
    let mut touched = 0;
    while day <= p.end_date {
        if day >= p.start_date && (day == p.start_date || d == 1) {
            touched += 1;
        }
        let leap = (y % 4 == 0 && y % 100 != 0) || y % 400 == 0;
        let length = [31, if leap { 29 } else { 28 }, 31, 30, 31, 30, 31, 31, 30, 31, 30, 31][m - 1];
        (day, d) = (day + 1, d + 1);
        if d > length {
            (d, m) = (1, m + 1);
        }
        if m > 12 {
            (m, y) = (1, y + 1);
        }
    }
    touched
}

/// `auth(a)` (`rules-design.md` §2.4).
pub fn auth(a: u32) -> u32 {
    1 + a
}

/// `ledger(a)` (`rules-design.md` §2.4).
pub fn ledger(p: &WorldParams, a: u32) -> u32 {
    1 + p.accounts + a
}

/// `approval(a, n)` (`rules-design.md` §2.4).
pub fn approval(p: &WorldParams, a: u32, n: u32) -> u32 {
    1 + 2 * p.accounts + p.accounts * months(p) + a * p.approvals_per_account + n
}

/// CRC-32/ISO-HDLC over the record with bytes 40 to 43 taken as zero (`rules-design.md` §3.1), bit by bit.
pub fn crc(record: &[u8; 128]) -> u32 {
    let mut c = u32::MAX;
    for (i, b) in record.iter().enumerate() {
        c ^= if (40..44).contains(&i) { 0 } else { u32::from(*b) };
        for _ in 0..8 {
            c = if c & 1 == 1 { c >> 1 ^ 0xEDB8_8320 } else { c >> 1 };
        }
    }
    !c
}

/// A record from the envelope table of `rules-design.md` §3.1, with its CRC.
pub fn record(sequence: u64, at_ns: u64, domain: u32, kind: u16, status: u8, layout: u8, value: i64, payload: &[u8]) -> [u8; 128] {
    let mut r = [0u8; 128];
    r[0..8].copy_from_slice(&sequence.to_le_bytes());
    r[8..16].copy_from_slice(&at_ns.to_le_bytes());
    r[16..20].copy_from_slice(&domain.to_le_bytes());
    r[20..22].copy_from_slice(&kind.to_le_bytes());
    r[22] = status;
    r[23] = layout;
    r[24..32].copy_from_slice(&value.to_le_bytes());
    r[44] = 1;
    r[64..64 + payload.len()].copy_from_slice(payload);
    let c = crc(&r);
    r[40..44].copy_from_slice(&c.to_le_bytes());
    r
}

/// The 16 payload bytes the payment legs use (`rules-design.md` §3.2).
pub fn leg_payload(account_slot: u32, approval_slot: u32, merchant: u32, mcc: u16, issuer: u16) -> Vec<u8> {
    let mut b = Vec::new();
    b.extend(account_slot.to_le_bytes());
    b.extend(approval_slot.to_le_bytes());
    b.extend(merchant.to_le_bytes());
    b.extend(mcc.to_le_bytes());
    b.extend(issuer.to_le_bytes());
    b
}

/// The 6 payload bytes a payment uses (`rules-design.md` §3.2).
pub fn payment_payload(account_slot: u32, number: u16) -> Vec<u8> {
    [&account_slot.to_le_bytes()[..], &number.to_le_bytes()[..]].concat()
}

/// The records of the stream (§5).
pub fn records(p: &WorldParams, events: &[Want]) -> Vec<[u8; 128]> {
    let mut out = Vec::new();
    for w in events {
        let (h, issuer) = (approval(p, w.account, w.number), (1 + w.account % p.issuers) as u16);
        let payload = leg_payload(auth(w.account), h, w.merchant, w.mcc, issuer);
        let mut leg = |kind: u16, domain: u32, payload: &[u8]| out.push(record(w.sequence, w.at_ns, domain, kind, 0x01, 0xA0, w.value, payload));
        match w.rank {
            OPEN => leg(1, auth(w.account), &[w.cycle_day]),
            REQUEST => {
                leg(2, auth(w.account), &payload);
                leg(3, h, &payload);
            }
            CLEARING => leg(4, h, &payload),
            PAYMENT => leg(5, ledger(p, w.account), &payment_payload(auth(w.account), w.number as u16)),
            LIMIT => leg(6, auth(w.account), &[]),
            rank => {
                let status = [0xFC, 0xFF, 0, 0, 0, 0, 0, 0xFE][rank as usize];
                out.push(record(w.sequence, w.at_ns, 0, 0, status, 0, 0, &[]));
            }
        }
    }
    out
}

/// An approval pattern without a rhythm: about two requests in three.
pub fn mixed(account: u32, number: u32) -> bool {
    splitmix64_once(u64::from(account) << 32 | u64::from(number)) % 3 != 0
}

/// The first seed from 0 on that `wanted` accepts. Tests use it to find a world that holds a rare case.
pub fn seed_where(p: &WorldParams, wanted: &dyn Fn(&WorldParams) -> bool) -> WorldParams {
    (0..100_000).map(|seed| WorldParams { seed, ..p.clone() }).find(|p| wanted(p)).expect("no seed below 100,000 gives the case")
}
