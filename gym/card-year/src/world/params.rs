// lane: world-params
//! The parameters of the world (`world-design.md` §2, §11).

use super::WorldError;
use crate::wire::{format_date, months_touched, parse_date, APPROVALS_RANGE, DAYS_RANGE, DAY_S, ISSUERS_RANGE, MAX_AMOUNT, MAX_CYCLE_DAY, MAX_SLOT_COUNT};
use std::fmt::Display;
use std::ops::RangeInclusive;

/// 2000-01-01, the first accepted day (§2.1).
const FIRST_DAY: u32 = 10_957;
/// 2099-12-31, the last accepted day (§2.1).
const LAST_DAY: u32 = 47_481;
/// Accepted weights (§2.2).
const WEIGHTS: RangeInclusive<u32> = 1..=1_000_000;

/// One row of `limit_bands` (§2.2).
#[derive(Clone, Debug, PartialEq)]
pub struct LimitBand {
    /// Weight of the row.
    pub weight: u32,
    /// Lowest limit, cents.
    pub low: i64,
    /// Highest limit, cents.
    pub high: i64,
}

/// One row of `activity_classes` (§2.2).
#[derive(Clone, Debug, PartialEq)]
pub struct ActivityClass {
    /// Weight of the row.
    pub weight: u32,
    /// Ordinary purchases per 1,000 account-days.
    pub rate: u32,
}

/// One row of `categories` (§2.2, §4.2).
#[derive(Clone, Debug, PartialEq)]
pub struct Category {
    /// Merchant category code.
    pub code: u16,
    /// Weight of the row.
    pub weight: u32,
    /// Lowest amount, cents.
    pub low: i64,
    /// Highest amount, cents.
    pub high: i64,
}

/// What an account's cardholder does with a statement (§2.4).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Behaviour {
    /// Pays the balance by the due day.
    Full,
    /// Pays the minimum payment by the due day.
    Minimum,
    /// Pays 1 cent up to the balance by the due day.
    Part,
    /// Pays one cent less than the minimum payment by the due day.
    Short,
    /// Pays the balance after the due day.
    Late,
    /// Pays the balance of the first statements, then nothing.
    Stop,
    /// Pays more than the balance by the due day.
    Over,
}

impl Behaviour {
    /// The behaviours in the order of the table of §2.4.
    const ALL: [Behaviour; 7] =
        [Behaviour::Full, Behaviour::Minimum, Behaviour::Part, Behaviour::Short, Behaviour::Late, Behaviour::Stop, Behaviour::Over];

    /// The behaviour as `payer_classes` writes it.
    const fn name(self) -> &'static str {
        match self {
            Behaviour::Full => "full",
            Behaviour::Minimum => "minimum",
            Behaviour::Part => "part",
            Behaviour::Short => "short",
            Behaviour::Late => "late",
            Behaviour::Stop => "stop",
            Behaviour::Over => "over",
        }
    }
    fn from_name(name: &str) -> Option<Behaviour> {
        Behaviour::ALL.into_iter().find(|b| b.name() == name)
    }
}

/// One row of `payer_classes` (§2.4).
#[derive(Clone, Debug, PartialEq)]
pub struct PayerClass {
    /// What the accounts of the class do.
    pub behaviour: Behaviour,
    /// Weight of the row.
    pub weight: u32,
}

/// The payment settings of §2.4, in the order of their lines.
#[derive(Clone, Debug, PartialEq)]
pub struct PaymentParams {
    /// How the accounts pay.
    pub payer_classes: Vec<PayerClass>,
    /// Weight of paying `i` days before the due day, `i` from 0.
    pub payment_lead_weights: Vec<u32>,
    /// Most days after the due day on which a late payer pays.
    pub payment_late_max_days: u32,
    /// Most statements an account pays before it stops.
    pub payment_stop_max: u32,
    /// Most cents paid beyond the balance.
    pub payment_over_max: i64,
    /// Payments per 1,000 made as two at one instant.
    pub payment_split_permille: u32,
    /// Payments per 1,000 moved to the edge of a cut-off.
    pub payment_edge_permille: u32,
}

impl Default for PaymentParams {
    /// The defaults of §2.4.
    fn default() -> Self {
        PaymentParams {
            payer_classes: payer_classes([35, 20, 15, 5, 12, 8, 5]),
            payment_lead_weights: vec![30, 15, 10, 8, 6, 5, 4, 4, 3, 3, 2, 2, 2, 1, 1, 1, 1, 1, 1, 1, 1, 1],
            payment_late_max_days: 10,
            payment_stop_max: 6,
            payment_over_max: 20_000,
            payment_split_permille: 100,
            payment_edge_permille: 100,
        }
    }
}

impl PaymentParams {
    /// Sets one payment setting from its text form; `None` when the text is malformed.
    fn set(&mut self, name: &str, value: &str) -> Option<()> {
        match name {
            "payer_classes" => put(
                &mut self.payer_classes,
                table(value, |[behaviour, weight]| Some(PayerClass { behaviour: Behaviour::from_name(behaviour)?, weight: decimal(weight)? })),
            ),
            "payment_lead_weights" => put(&mut self.payment_lead_weights, table(value, |[weight]| decimal(weight))),
            "payment_late_max_days" => put(&mut self.payment_late_max_days, decimal(value)),
            "payment_stop_max" => put(&mut self.payment_stop_max, decimal(value)),
            "payment_over_max" => put(&mut self.payment_over_max, decimal(value)),
            "payment_split_permille" => put(&mut self.payment_split_permille, decimal(value)),
            "payment_edge_permille" => put(&mut self.payment_edge_permille, decimal(value)),
            _ => None,
        }
    }
    /// The refusals of §2.4, in the order of the lines. 64.
    fn validate(&self) -> Result<(), WorldError> {
        within("payer_classes: number of rows", self.payer_classes.len(), 1..=7)?;
        for (i, class) in self.payer_classes.iter().enumerate() {
            if self.payer_classes[..i].iter().any(|earlier| earlier.behaviour == class.behaviour) {
                return Err(usage(format!("payer_classes: behaviour {} stands in two rows", class.behaviour.name())));
            }
            within(format_args!("payer_classes: weight of row {}", i + 1), class.weight, WEIGHTS)?;
        }
        // At most 21 days before the due day, so no payment comes before its statement.
        weights("payment_lead_weights", &self.payment_lead_weights, 1..=22)?;
        within("payment_late_max_days", self.payment_late_max_days, 1..=31)?;
        within("payment_stop_max", self.payment_stop_max, 0..=120)?;
        within("payment_over_max", self.payment_over_max, 1..=MAX_AMOUNT)?;
        within("payment_split_permille", self.payment_split_permille, 0..=1_000)?;
        within("payment_edge_permille", self.payment_edge_permille, 0..=1_000)
    }
    /// Name and text form of every payment setting, in the order of [`PAYMENT_SETTINGS`].
    // @spec NC-GYM-CARD-WORLD-096, NC-GYM-CARD-WORLD-273
    fn fields(&self) -> [(&'static str, String); 7] {
        let values = [
            joined(&self.payer_classes, |c| format!("{}:{}", c.behaviour.name(), c.weight)),
            joined(&self.payment_lead_weights, u32::to_string),
            self.payment_late_max_days.to_string(),
            self.payment_stop_max.to_string(),
            self.payment_over_max.to_string(),
            self.payment_split_permille.to_string(),
            self.payment_edge_permille.to_string(),
        ];
        let mut names = PAYMENT_SETTINGS.into_iter();
        values.map(|value| (names.next().expect("as many names as settings"), value))
    }
}

/// The amounts of the late fee (§2.5), in the order of their lines.
#[derive(Clone, Debug, PartialEq)]
pub struct LateFeeParams {
    /// Cents charged when none of the statements searched has a late fee.
    pub late_fee_first: u32,
    /// Cents charged when one of them has.
    pub late_fee_repeat: u32,
}

impl Default for LateFeeParams {
    /// The defaults of §2.5.
    fn default() -> Self {
        LateFeeParams { late_fee_first: 3_000, late_fee_repeat: 4_100 }
    }
}

impl LateFeeParams {
    /// Sets one amount from its text form; `None` when the text is malformed.
    fn set(&mut self, name: &str, value: &str) -> Option<()> {
        match name {
            "late_fee_first" => put(&mut self.late_fee_first, decimal(value)),
            "late_fee_repeat" => put(&mut self.late_fee_repeat, decimal(value)),
            _ => None,
        }
    }
    /// The refusals of §2.5, in the order of the lines. 64.
    // @spec NC-GYM-CARD-WORLD-345, NC-GYM-CARD-WORLD-346
    fn validate(&self) -> Result<(), WorldError> {
        self.values().into_iter().try_for_each(|(name, cents)| within(name, cents, 0..=u32::from(u16::MAX)))
    }
    /// Name and value of both amounts, in the order of [`LATE_FEE_SETTINGS`].
    fn values(&self) -> [(&'static str, u32); 2] {
        let [first, repeat] = LATE_FEE_SETTINGS;
        [(first, self.late_fee_first), (repeat, self.late_fee_repeat)]
    }
}

/// The term of a hold and the share of purchases never cleared (§2.6), in the order of their lines.
#[derive(Clone, Debug, PartialEq)]
pub struct HoldParams {
    /// Days after which a hold without a clearing expires.
    pub hold_days: u32,
    /// Approved purchases per 1,000 for which no clearing is ever submitted.
    pub uncleared_permille: u32,
}

impl Default for HoldParams {
    /// The defaults of §2.6.
    fn default() -> Self {
        HoldParams { hold_days: 7, uncleared_permille: 10 }
    }
}

impl HoldParams {
    /// Sets one setting from its text form; `None` when the text is malformed.
    fn set(&mut self, name: &str, value: &str) -> Option<()> {
        match name {
            "hold_days" => put(&mut self.hold_days, decimal(value)),
            "uncleared_permille" => put(&mut self.uncleared_permille, decimal(value)),
            _ => None,
        }
    }
    /// The refusals of §2.6 that join no other parameter, in the order of the lines. 64.
    // @spec NC-GYM-CARD-WORLD-375, NC-GYM-CARD-WORLD-377
    fn validate(&self) -> Result<(), WorldError> {
        within("hold_days", self.hold_days, 1..=3_660)?;
        within("uncleared_permille", self.uncleared_permille, 0..=1_000)
    }
    /// Name and value of both settings, in the order of [`HOLD_SETTINGS`].
    fn values(&self) -> [(&'static str, u32); 2] {
        let [days, permille] = HOLD_SETTINGS;
        [(days, self.hold_days), (permille, self.uncleared_permille)]
    }
}

/// Which accounts get a request limit, how high and when (§2.7), in the order of their lines.
#[derive(Clone, Debug, PartialEq)]
pub struct LimitParams {
    /// Accounts per 1,000 that get a request limit.
    pub request_limit_permille: u32,
    /// Lowest request limit, requests per cycle.
    pub request_limit_min: u32,
    /// Highest request limit, requests per cycle.
    pub request_limit_max: u32,
    /// Days after `start_date` before which no limit is set.
    pub request_limit_first_day: u32,
    /// Days over which the limits are spread.
    pub request_limit_spread_days: u32,
}

impl Default for LimitParams {
    /// The defaults of §2.7.
    fn default() -> Self {
        LimitParams {
            request_limit_permille: 500,
            request_limit_min: 10,
            request_limit_max: 40,
            request_limit_first_day: 14,
            request_limit_spread_days: 14,
        }
    }
}

impl LimitParams {
    /// Sets one setting from its text form; `None` when the text is malformed.
    fn set(&mut self, name: &str, value: &str) -> Option<()> {
        match name {
            "request_limit_permille" => put(&mut self.request_limit_permille, decimal(value)),
            "request_limit_min" => put(&mut self.request_limit_min, decimal(value)),
            "request_limit_max" => put(&mut self.request_limit_max, decimal(value)),
            "request_limit_first_day" => put(&mut self.request_limit_first_day, decimal(value)),
            "request_limit_spread_days" => put(&mut self.request_limit_spread_days, decimal(value)),
            _ => None,
        }
    }
    /// The refusals of §2.7 that join no other parameter, in the order of the lines. 64.
    // @spec NC-GYM-CARD-WORLD-410, NC-GYM-CARD-WORLD-412
    fn validate(&self) -> Result<(), WorldError> {
        within("request_limit_permille", self.request_limit_permille, 0..=1_000)?;
        within("request_limit_min", self.request_limit_min, 1..=u32::from(u16::MAX))?;
        within("request_limit_max", self.request_limit_max, 1..=u32::from(u16::MAX))?;
        within("request_limit_first_day", self.request_limit_first_day, 0..=3_660)?;
        within("request_limit_spread_days", self.request_limit_spread_days, 1..=366)
    }
    /// Name and value of every setting, in the order of [`LIMIT_SETTINGS`].
    fn values(&self) -> [(&'static str, u32); 5] {
        let [permille, min, max, first_day, spread_days] = LIMIT_SETTINGS;
        [
            (permille, self.request_limit_permille),
            (min, self.request_limit_min),
            (max, self.request_limit_max),
            (first_day, self.request_limit_first_day),
            (spread_days, self.request_limit_spread_days),
        ]
    }
}

/// All seven behaviours in the order of the table of §2.4, with these weights.
fn payer_classes(weights: [u32; 7]) -> Vec<PayerClass> {
    Behaviour::ALL.into_iter().zip(weights).map(|(behaviour, weight)| PayerClass { behaviour, weight }).collect()
}

/// The names of the payment settings, in the order of their lines (§2.4, §6.1).
pub const PAYMENT_SETTINGS: [&str; 7] = [
    "payer_classes",
    "payment_lead_weights",
    "payment_late_max_days",
    "payment_stop_max",
    "payment_over_max",
    "payment_split_permille",
    "payment_edge_permille",
];

/// The names of the late fee amounts, in the order of their lines (§2.5, §6.1).
pub const LATE_FEE_SETTINGS: [&str; 2] = ["late_fee_first", "late_fee_repeat"];

/// The names of the hold settings, in the order of their lines (§2.6, §6.1).
pub const HOLD_SETTINGS: [&str; 2] = ["hold_days", "uncleared_permille"];

/// The names of the limit settings, in the order of their lines (§2.7, §6.1).
pub const LIMIT_SETTINGS: [&str; 5] =
    ["request_limit_permille", "request_limit_min", "request_limit_max", "request_limit_first_day", "request_limit_spread_days"];

/// The rules version with what belongs to it. Versions 2 to 5 always carry their payment settings, versions 3 to 5 their
/// late fee amounts, versions 4 and 5 their hold settings and version 5 its limit settings, and no other version can
/// (§11; WORLD-303, WORLD-409).
#[derive(Clone, Debug, PartialEq)]
pub enum Rules {
    /// Version 1.
    V1,
    /// Version 2.
    V2(PaymentParams),
    /// Version 3.
    V3(PaymentParams, LateFeeParams),
    /// Version 4.
    V4(PaymentParams, LateFeeParams, HoldParams),
    /// Version 5.
    V5(PaymentParams, LateFeeParams, HoldParams, LimitParams),
    /// Any other number, as a manifest can name it.
    Unknown(UnknownRules),
}

/// A rules version that is none of 1, 2, 3, 4 and 5. Only [`Rules::of`] makes one.
#[derive(Clone, Debug, PartialEq)]
pub struct UnknownRules(u32);

impl Rules {
    /// `V1` for 1, `V2` to `V5` with the default settings for 2 to 5, `Unknown` for any other number (WORLD-304).
    // @spec NC-GYM-CARD-WORLD-304, NC-GYM-CARD-WORLD-413
    pub fn of(version: u32) -> Rules {
        match version {
            1 => Rules::V1,
            2 => Rules::V2(PaymentParams::default()),
            3 => Rules::V3(PaymentParams::default(), LateFeeParams::default()),
            4 => Rules::V4(PaymentParams::default(), LateFeeParams::default(), HoldParams::default()),
            5 => Rules::V5(PaymentParams::default(), LateFeeParams::default(), HoldParams::default(), LimitParams::default()),
            other => Rules::Unknown(UnknownRules(other)),
        }
    }
    /// The payment settings, `None` at a version that has none.
    pub fn payments(&self) -> Option<&PaymentParams> {
        match self {
            Rules::V2(payments) | Rules::V3(payments, _) | Rules::V4(payments, ..) | Rules::V5(payments, ..) => Some(payments),
            Rules::V1 | Rules::Unknown(_) => None,
        }
    }
    /// The amounts of the late fee, `None` at a version that has none.
    pub fn late_fees(&self) -> Option<&LateFeeParams> {
        match self {
            Rules::V3(_, fees) | Rules::V4(_, fees, _) | Rules::V5(_, fees, ..) => Some(fees),
            Rules::V1 | Rules::V2(_) | Rules::Unknown(_) => None,
        }
    }
    /// The term of a hold and the share never cleared, `None` at a version that has none.
    pub fn holds(&self) -> Option<&HoldParams> {
        match self {
            Rules::V4(.., holds) | Rules::V5(_, _, holds, _) => Some(holds),
            Rules::V1 | Rules::V2(_) | Rules::V3(..) | Rules::Unknown(_) => None,
        }
    }
    /// The limit settings, `None` at a version that has none.
    pub fn limits(&self) -> Option<&LimitParams> {
        match self {
            Rules::V5(.., limits) => Some(limits),
            Rules::V1 | Rules::V2(_) | Rules::V3(..) | Rules::V4(..) | Rules::Unknown(_) => None,
        }
    }
    /// The number.
    pub fn version(&self) -> u32 {
        match self {
            Rules::V1 => 1,
            Rules::V2(_) => 2,
            Rules::V3(..) => 3,
            Rules::V4(..) => 4,
            Rules::V5(..) => 5,
            Rules::Unknown(UnknownRules(other)) => *other,
        }
    }
}

/// The rules version with what belongs to it, and the parameters of §2 in the order of the parameter lines.
#[derive(Clone, Debug, PartialEq)]
pub struct WorldParams {
    /// `R`.
    pub rules: Rules,
    /// Root of every draw.
    pub seed: u64,
    /// `A`.
    pub accounts: u32,
    /// UTC day number since 1970-01-01; `START_DAY`.
    pub start_date: u32,
    /// UTC day number since 1970-01-01, inclusive.
    pub end_date: u32,
    /// `P`, seconds.
    pub settlement_period_s: u32,
    /// `N`.
    pub approvals_per_account: u32,
    /// `I`.
    pub issuers: u32,
    /// `M`.
    pub merchants: u32,
    /// Credit limit bands.
    pub limit_bands: Vec<LimitBand>,
    /// Step of the credit limits, cents.
    pub limit_step: i64,
    /// Least cycle day.
    pub cycle_day_min: u8,
    /// Greatest cycle day.
    pub cycle_day_max: u8,
    /// Ordinary purchase rates.
    pub activity_classes: Vec<ActivityClass>,
    /// `Q`.
    pub candidates_per_day: u32,
    /// Weight of each UTC hour; 24 entries.
    pub hour_weights: Vec<u32>,
    /// Account-days per 1,000 on which a burst starts.
    pub burst_permille: u32,
    /// Least requests in a burst.
    pub burst_size_min: u32,
    /// Most requests in a burst.
    pub burst_size_max: u32,
    /// Largest spacing in a burst, seconds.
    pub burst_gap_max_s: u32,
    /// The merchant category table.
    pub categories: Vec<Category>,
    /// Step of the clearing submission times, seconds.
    pub submission_step_s: u32,
    /// Weight of clearing `i` days after the purchase, `i` from 1.
    pub clearing_lag_weights: Vec<u32>,
    /// Purchases per 1,000 cleared within minutes.
    pub prompt_permille: u32,
    /// Longest prompt delay, seconds.
    pub prompt_max_s: u32,
}

impl WorldParams {
    /// The defaults of §2.1 and §2.2 (WORLD-001).
    // @spec NC-GYM-CARD-WORLD-001
    pub fn slice() -> Self {
        let band = |weight, low, high| LimitBand { weight, low, high };
        let class = |weight, rate| ActivityClass { weight, rate };
        let category = |code, weight, low, high| Category { code, weight, low, high };
        WorldParams {
            rules: Rules::V1,
            seed: u64::from_be_bytes(*b"CARDYEAR"),
            accounts: 1_000,
            start_date: 21_184, // 2028-01-01
            end_date: 21_214,   // 2028-01-31
            settlement_period_s: 3_600,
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
    /// The full year 2028 (§2.1; WORLD-002).
    // @spec NC-GYM-CARD-WORLD-002, NC-GYM-CARD-WORLD-239
    pub fn year() -> Self {
        let band = |weight, low, high| LimitBand { weight, low, high };
        let class = |weight, rate| ActivityClass { weight, rate };
        WorldParams {
            rules: Rules::V2(PaymentParams { payer_classes: payer_classes([65, 6, 10, 2, 10, 3, 4]), ..PaymentParams::default() }),
            end_date: 21_549, // 2028-12-31
            approvals_per_account: 2_048,
            limit_bands: vec![band(20, 300_000, 800_000), band(40, 810_000, 2_000_000), band(40, 2_010_000, 4_000_000)],
            activity_classes: vec![class(60, 300), class(30, 900), class(10, 2_000)],
            ..WorldParams::slice()
        }
    }
    /// The small world of rules version 2 (§2.4).
    // @spec NC-GYM-CARD-WORLD-238, NC-GYM-CARD-WORLD-239
    pub fn payments() -> Self {
        let class = |weight, rate| ActivityClass { weight, rate };
        WorldParams {
            rules: Rules::V2(PaymentParams {
                payer_classes: payer_classes([1; 7]),
                payment_stop_max: 2,
                payment_over_max: 50_000,
                payment_split_permille: 300,
                payment_edge_permille: 400,
                ..PaymentParams::default()
            }),
            accounts: 32,
            end_date: 21_249, // 2028-03-06
            settlement_period_s: 14_400,
            approvals_per_account: 192,
            cycle_day_min: 5,
            cycle_day_max: 8,
            activity_classes: vec![class(1, 300), class(1, 600), class(1, 1_200)],
            burst_permille: 10,
            ..WorldParams::slice()
        }
    }
    /// The small world of rules version 3 (§2.5).
    // @spec NC-GYM-CARD-WORLD-239, NC-GYM-CARD-WORLD-340
    pub fn fees() -> Self {
        let class = |weight, rate| ActivityClass { weight, rate };
        let payments = PaymentParams {
            payer_classes: payer_classes([4, 4, 1, 1, 1, 2, 1]),
            payment_stop_max: 2,
            payment_edge_permille: 250,
            ..PaymentParams::default()
        };
        WorldParams {
            rules: Rules::V3(payments, LateFeeParams { late_fee_first: 2_000, late_fee_repeat: 2_900 }),
            accounts: 48,
            start_date: 21_336, // 2028-06-01
            end_date: 21_700,   // 2029-05-31
            settlement_period_s: 86_400,
            approvals_per_account: 128,
            limit_bands: vec![LimitBand { weight: 1, low: 2_000_000, high: 4_000_000 }],
            activity_classes: vec![class(1, 50), class(1, 200)],
            burst_permille: 0,
            ..WorldParams::slice()
        }
    }
    /// The small world of rules version 4 (§2.6).
    // @spec NC-GYM-CARD-WORLD-239, NC-GYM-CARD-WORLD-369
    pub fn expiry() -> Self {
        let class = |weight, rate| ActivityClass { weight, rate };
        let payer = |behaviour, weight| PayerClass { behaviour, weight };
        let payments = PaymentParams {
            payer_classes: vec![
                payer(Behaviour::Full, 2),
                payer(Behaviour::Minimum, 1),
                payer(Behaviour::Short, 1),
                payer(Behaviour::Late, 1),
                payer(Behaviour::Stop, 1),
            ],
            payment_stop_max: 2,
            ..PaymentParams::default()
        };
        WorldParams {
            rules: Rules::V4(payments, LateFeeParams::default(), HoldParams { hold_days: 3, uncleared_permille: 200 }),
            accounts: 24,
            end_date: 21_253, // 2028-03-10
            settlement_period_s: 14_400,
            limit_bands: vec![LimitBand { weight: 1, low: 50_000, high: 150_000 }],
            cycle_day_min: 5,
            cycle_day_max: 8,
            activity_classes: vec![class(1, 1_200), class(1, 2_000)],
            clearing_lag_weights: vec![40, 30, 30],
            ..WorldParams::slice()
        }
    }
    /// The small world of rules version 5 (§2.7).
    // @spec NC-GYM-CARD-WORLD-405
    pub fn limits() -> Self {
        let class = |weight, rate| ActivityClass { weight, rate };
        let payer = |behaviour, weight| PayerClass { behaviour, weight };
        let payments = PaymentParams {
            payer_classes: vec![
                payer(Behaviour::Full, 4),
                payer(Behaviour::Minimum, 3),
                payer(Behaviour::Part, 1),
                payer(Behaviour::Short, 1),
                payer(Behaviour::Late, 2),
                payer(Behaviour::Stop, 1),
            ],
            payment_stop_max: 4,
            payment_edge_permille: 250,
            ..PaymentParams::default()
        };
        let limits = LimitParams {
            request_limit_permille: 700,
            request_limit_min: 4,
            request_limit_max: 12,
            request_limit_first_day: 213, // 2028-08-01
            request_limit_spread_days: 28,
        };
        let holds = HoldParams { uncleared_permille: 50, ..HoldParams::default() };
        WorldParams {
            rules: Rules::V5(payments, LateFeeParams::default(), holds, limits),
            accounts: 24,
            end_date: 21_549, // 2028-12-31
            settlement_period_s: 86_400,
            limit_bands: vec![LimitBand { weight: 1, low: 300_000, high: 900_000 }],
            activity_classes: vec![class(1, 200), class(1, 600)],
            burst_size_max: 8,
            ..WorldParams::slice()
        }
    }
    /// Gives the parameters the settings of this version: missing ones at their defaults, present ones kept, those of
    /// a higher version removed. 64 for a value other than 1, 2, 3, 4 and 5 (§2.4 to §2.7, §11).
    // @spec NC-GYM-CARD-WORLD-240, NC-GYM-CARD-WORLD-241, NC-GYM-CARD-WORLD-242, NC-GYM-CARD-WORLD-243
    // @spec NC-GYM-CARD-WORLD-341, NC-GYM-CARD-WORLD-342, NC-GYM-CARD-WORLD-343, NC-GYM-CARD-WORLD-370, NC-GYM-CARD-WORLD-371, NC-GYM-CARD-WORLD-372, NC-GYM-CARD-WORLD-373
    // @spec NC-GYM-CARD-WORLD-406, NC-GYM-CARD-WORLD-407, NC-GYM-CARD-WORLD-408
    pub fn set_rules_version(&mut self, version: u32) -> Result<(), WorldError> {
        let payments = || self.rules.payments().cloned().unwrap_or_default();
        let late_fees = || self.rules.late_fees().cloned().unwrap_or_default();
        let holds = || self.rules.holds().cloned().unwrap_or_default();
        self.rules = match version {
            1 => Rules::V1,
            2 => Rules::V2(payments()),
            3 => Rules::V3(payments(), late_fees()),
            4 => Rules::V4(payments(), late_fees(), holds()),
            5 => Rules::V5(payments(), late_fees(), holds(), self.rules.limits().cloned().unwrap_or_default()),
            _ => return Err(usage(format!("rules_version = {version} is none of 1, 2, 3, 4 and 5"))),
        };
        Ok(())
    }
    /// Sets one parameter from its manifest name and text form. 64 for an unknown name, a malformed value, or a
    /// setting of §2.4 to §2.7 that the rules version does not have (WORLD-201).
    // @spec NC-GYM-CARD-WORLD-012, NC-GYM-CARD-WORLD-201, NC-GYM-CARD-WORLD-244, NC-GYM-CARD-WORLD-306, NC-GYM-CARD-WORLD-344, NC-GYM-CARD-WORLD-374, NC-GYM-CARD-WORLD-409
    pub fn set(&mut self, name: &str, value: &str) -> Result<(), WorldError> {
        let read = match name {
            "seed" => put(&mut self.seed, hex_u64(value)),
            "accounts" => put(&mut self.accounts, decimal(value)),
            "start_date" => put(&mut self.start_date, parse_date(value)),
            "end_date" => put(&mut self.end_date, parse_date(value)),
            "settlement_period_s" => put(&mut self.settlement_period_s, decimal(value)),
            "approvals_per_account" => put(&mut self.approvals_per_account, decimal(value)),
            "issuers" => put(&mut self.issuers, decimal(value)),
            "merchants" => put(&mut self.merchants, decimal(value)),
            "limit_bands" => put(
                &mut self.limit_bands,
                table(value, |[weight, low, high]| Some(LimitBand { weight: decimal(weight)?, low: decimal(low)?, high: decimal(high)? })),
            ),
            "limit_step" => put(&mut self.limit_step, decimal(value)),
            "cycle_day_min" => put(&mut self.cycle_day_min, decimal(value)),
            "cycle_day_max" => put(&mut self.cycle_day_max, decimal(value)),
            "activity_classes" => {
                put(&mut self.activity_classes, table(value, |[weight, rate]| Some(ActivityClass { weight: decimal(weight)?, rate: decimal(rate)? })))
            }
            "candidates_per_day" => put(&mut self.candidates_per_day, decimal(value)),
            "hour_weights" => put(&mut self.hour_weights, table(value, |[weight]| decimal(weight))),
            "burst_permille" => put(&mut self.burst_permille, decimal(value)),
            "burst_size_min" => put(&mut self.burst_size_min, decimal(value)),
            "burst_size_max" => put(&mut self.burst_size_max, decimal(value)),
            "burst_gap_max_s" => put(&mut self.burst_gap_max_s, decimal(value)),
            "categories" => put(
                &mut self.categories,
                table(value, |[code, weight, low, high]| {
                    Some(Category { code: decimal(code)?, weight: decimal(weight)?, low: decimal(low)?, high: decimal(high)? })
                }),
            ),
            "submission_step_s" => put(&mut self.submission_step_s, decimal(value)),
            "clearing_lag_weights" => put(&mut self.clearing_lag_weights, table(value, |[weight]| decimal(weight))),
            "prompt_permille" => put(&mut self.prompt_permille, decimal(value)),
            "prompt_max_s" => put(&mut self.prompt_max_s, decimal(value)),
            _ if PAYMENT_SETTINGS.contains(&name) => match &mut self.rules {
                Rules::V2(payments) | Rules::V3(payments, _) | Rules::V4(payments, ..) | Rules::V5(payments, ..) => payments.set(name, value),
                _ => return Err(usage(format!("{name} is a setting of rules versions 2, 3, 4 and 5, and these are parameters of version {}", self.rules.version()))),
            },
            _ if LATE_FEE_SETTINGS.contains(&name) => match &mut self.rules {
                Rules::V3(_, fees) | Rules::V4(_, fees, _) | Rules::V5(_, fees, ..) => fees.set(name, value),
                _ => return Err(usage(format!("{name} is a setting of rules versions 3, 4 and 5, and these are parameters of version {}", self.rules.version()))),
            },
            _ if HOLD_SETTINGS.contains(&name) => match &mut self.rules {
                Rules::V4(.., holds) | Rules::V5(_, _, holds, _) => holds.set(name, value),
                _ => return Err(usage(format!("{name} is a setting of rules versions 4 and 5, and these are parameters of version {}", self.rules.version()))),
            },
            _ if LIMIT_SETTINGS.contains(&name) => match &mut self.rules {
                Rules::V5(.., limits) => limits.set(name, value),
                _ => return Err(usage(format!("{name} is a setting of rules version 5, and these are parameters of version {}", self.rules.version()))),
            },
            _ => return Err(usage(format!("unknown parameter {name:?}"))),
        };
        read.ok_or_else(|| usage(format!("{name}: {value:?} is not in the text form of this parameter")))
    }
    /// The refusals of §2.3 that need no draw. 64 (WORLD-004 to WORLD-008, WORLD-198).
    ///
    /// Every parameter's own range comes first, in the order of the parameter lines; then the rules that join
    /// two parameters; `slot_count` last.
    // @spec NC-GYM-CARD-WORLD-004, NC-GYM-CARD-WORLD-005, NC-GYM-CARD-WORLD-007, NC-GYM-CARD-WORLD-198, NC-GYM-CARD-WORLD-235, NC-GYM-CARD-WORLD-305
    pub fn validate(&self) -> Result<(), WorldError> {
        if let Rules::Unknown(_) = self.rules {
            return Err(usage(format!("rules_version = {} is none of 1, 2, 3, 4 and 5", self.rules.version())));
        }
        self.validate_settings()
    }
    /// [`WorldParams::validate`] without the refusal of a rules version other than 1, 2, 3, 4 and 5, for the reader of a manifest.
    pub(super) fn validate_settings(&self) -> Result<(), WorldError> {
        within("accounts", self.accounts, 1..=u32::MAX)?;
        if !(FIRST_DAY..=LAST_DAY).contains(&self.start_date) {
            return Err(usage(format!("start_date = {} is outside 2000-01-01 to 2099-12-31", format_date(self.start_date))));
        }
        if self.end_date > LAST_DAY {
            return Err(usage(format!("end_date = {} is after 2099-12-31", format_date(self.end_date))));
        }
        divides_the_day("settlement_period_s", self.settlement_period_s, 60)?;
        within("approvals_per_account", self.approvals_per_account, APPROVALS_RANGE)?;
        within("issuers", self.issuers, ISSUERS_RANGE)?;
        within("merchants", self.merchants, 1..=1_048_576)?;
        within("limit_bands: number of rows", self.limit_bands.len(), 1..=16)?;
        for (i, band) in self.limit_bands.iter().enumerate() {
            within(format_args!("limit_bands: weight of row {}", i + 1), band.weight, WEIGHTS)?;
            amounts("limit_bands", i, band.low, band.high)?;
        }
        within("limit_step", self.limit_step, 1..=MAX_AMOUNT)?;
        within("cycle_day_min", self.cycle_day_min, 1..=MAX_CYCLE_DAY)?;
        within("cycle_day_max", self.cycle_day_max, 1..=MAX_CYCLE_DAY)?;
        within("activity_classes: number of rows", self.activity_classes.len(), 1..=16)?;
        for (i, class) in self.activity_classes.iter().enumerate() {
            within(format_args!("activity_classes: weight of row {}", i + 1), class.weight, WEIGHTS)?;
        }
        within("candidates_per_day", self.candidates_per_day, 1..=1_440)?;
        weights("hour_weights", &self.hour_weights, 24..=24)?;
        within("burst_permille", self.burst_permille, 0..=1_000)?;
        within("burst_size_min", self.burst_size_min, 1..=1_000)?;
        within("burst_size_max", self.burst_size_max, 1..=1_000)?;
        within("burst_gap_max_s", self.burst_gap_max_s, 1..=DAY_S)?;
        within("categories: number of rows", self.categories.len(), 1..=64)?;
        for (i, category) in self.categories.iter().enumerate() {
            within(format_args!("categories: code of row {}", i + 1), category.code, 1..=9_999)?;
            if self.categories[..i].iter().any(|earlier| earlier.code == category.code) {
                return Err(usage(format!("categories: code {} stands in two rows", category.code)));
            }
            within(format_args!("categories: weight of row {}", i + 1), category.weight, WEIGHTS)?;
            amounts("categories", i, category.low, category.high)?;
        }
        divides_the_day("submission_step_s", self.submission_step_s, 1)?;
        weights("clearing_lag_weights", &self.clearing_lag_weights, 1..=31)?;
        within("prompt_permille", self.prompt_permille, 0..=1_000)?;
        within("prompt_max_s", self.prompt_max_s, 1..=DAY_S)?;
        if let Some(payments) = self.rules.payments() {
            payments.validate()?;
        }
        if let Some(fees) = self.rules.late_fees() {
            fees.validate()?;
        }
        if let Some(holds) = self.rules.holds() {
            holds.validate()?;
        }
        if let Some(limits) = self.rules.limits() {
            limits.validate()?;
        }

        if self.end_date < self.start_date {
            return Err(usage(format!("end_date = {} is before start_date = {}", format_date(self.end_date), format_date(self.start_date))));
        }
        if !DAYS_RANGE.contains(&self.days()) {
            return Err(usage(format!("end_date = {} makes a range of {} days, more than {}", format_date(self.end_date), self.days(), DAYS_RANGE.end())));
        }
        ordered("cycle_day_min", self.cycle_day_min, "cycle_day_max", self.cycle_day_max)?;
        // `candidates_per_day` and the burst sizes are within their ranges here, so nothing below can overflow.
        for (i, class) in self.activity_classes.iter().enumerate() {
            within(format_args!("activity_classes: rate of row {}", i + 1), class.rate, 0..=1_000 * self.candidates_per_day)?;
        }
        ordered("burst_size_min", self.burst_size_min, "burst_size_max", self.burst_size_max)?;
        if (self.burst_size_max - 1) * self.burst_gap_max_s > DAY_S {
            return Err(usage(format!(
                "burst_gap_max_s = {} lets a burst of burst_size_max = {} requests last longer than a day",
                self.burst_gap_max_s, self.burst_size_max
            )));
        }
        // @spec NC-GYM-CARD-WORLD-376, NC-GYM-CARD-WORLD-377
        let longest_lag = self.clearing_lag_weights.len();
        if let Some(holds) = self.rules.holds().filter(|holds| (holds.hold_days as usize) < longest_lag) {
            return Err(usage(format!("hold_days = {} is below {longest_lag}, the longest delay that clearing_lag_weights gives a clearing", holds.hold_days)));
        }
        // @spec NC-GYM-CARD-WORLD-411
        if let Some(limits) = self.rules.limits() {
            ordered("request_limit_min", limits.request_limit_min, "request_limit_max", limits.request_limit_max)?;
        }
        if self.slot_count() > MAX_SLOT_COUNT {
            return Err(usage(format!(
                "slot_count = {} is above {MAX_SLOT_COUNT}: accounts = {} and approvals_per_account = {} need too many slots",
                self.slot_count(),
                self.accounts,
                self.approvals_per_account
            )));
        }
        Ok(())
    }
    /// Refuses `approvals_per_account` when `largest`, the most attempts any account has inside the range,
    /// exceeds it. 64; the message names `largest` when that value would be accepted, and otherwise says that
    /// no accepted value suffices (§4.4; WORLD-009 to WORLD-011). For the pre-pass of `generate`.
    // @spec NC-GYM-CARD-WORLD-009, NC-GYM-CARD-WORLD-010, NC-GYM-CARD-WORLD-011
    pub(crate) fn check_approvals(&self, largest: u64) -> Result<(), WorldError> {
        if largest <= u64::from(self.approvals_per_account) {
            return Ok(());
        }
        let suffices = u32::try_from(largest)
            .is_ok_and(|n| APPROVALS_RANGE.contains(&n) && WorldParams { approvals_per_account: n, ..self.clone() }.slot_count() <= MAX_SLOT_COUNT);
        let advice = if suffices { format!("the smallest sufficient value is {largest}") } else { "no accepted value suffices".to_owned() };
        Err(usage(format!("approvals_per_account = {} is too small for the busiest account; {advice}", self.approvals_per_account)))
    }
    /// The parameter lines of §6.1, each with its LF (WORLD-219).
    // @spec NC-GYM-CARD-WORLD-219, NC-GYM-CARD-WORLD-274, NC-GYM-CARD-WORLD-358, NC-GYM-CARD-WORLD-381, NC-GYM-CARD-WORLD-428
    pub fn lines(&self) -> String {
        self.fields().iter().map(|(name, value)| format!("{name} = {value}\n")).collect()
    }
    /// Name and text form of every parameter, in the order of the parameter lines (§6.1).
    // @spec NC-GYM-CARD-WORLD-092, NC-GYM-CARD-WORLD-093, NC-GYM-CARD-WORLD-095, NC-GYM-CARD-WORLD-096
    pub(super) fn fields(&self) -> Vec<(&'static str, String)> {
        let mut fields = vec![
            ("seed", format!("{:016x}", self.seed)),
            ("accounts", self.accounts.to_string()),
            ("start_date", format_date(self.start_date)),
            ("end_date", format_date(self.end_date)),
            ("settlement_period_s", self.settlement_period_s.to_string()),
            ("approvals_per_account", self.approvals_per_account.to_string()),
            ("issuers", self.issuers.to_string()),
            ("merchants", self.merchants.to_string()),
            ("limit_bands", joined(&self.limit_bands, |b| format!("{}:{}:{}", b.weight, b.low, b.high))),
            ("limit_step", self.limit_step.to_string()),
            ("cycle_day_min", self.cycle_day_min.to_string()),
            ("cycle_day_max", self.cycle_day_max.to_string()),
            ("activity_classes", joined(&self.activity_classes, |c| format!("{}:{}", c.weight, c.rate))),
            ("candidates_per_day", self.candidates_per_day.to_string()),
            ("hour_weights", joined(&self.hour_weights, u32::to_string)),
            ("burst_permille", self.burst_permille.to_string()),
            ("burst_size_min", self.burst_size_min.to_string()),
            ("burst_size_max", self.burst_size_max.to_string()),
            ("burst_gap_max_s", self.burst_gap_max_s.to_string()),
            ("categories", joined(&self.categories, |c| format!("{}:{}:{}:{}", c.code, c.weight, c.low, c.high))),
            ("submission_step_s", self.submission_step_s.to_string()),
            ("clearing_lag_weights", joined(&self.clearing_lag_weights, u32::to_string)),
            ("prompt_permille", self.prompt_permille.to_string()),
            ("prompt_max_s", self.prompt_max_s.to_string()),
        ];
        if let Some(payments) = self.rules.payments() {
            fields.extend(payments.fields());
        }
        if let Some(fees) = self.rules.late_fees() {
            fields.extend(fees.values().map(|(name, cents)| (name, cents.to_string())));
        }
        if let Some(holds) = self.rules.holds() {
            fields.extend(holds.values().map(|(name, value)| (name, value.to_string())));
        }
        if let Some(limits) = self.rules.limits() {
            fields.extend(limits.values().map(|(name, value)| (name, value.to_string())));
        }
        fields
    }
    /// `D`; `DAYS`. 0 when the range ends before it starts, which [`WorldParams::validate`] refuses.
    pub fn days(&self) -> u32 {
        self.end_date.checked_sub(self.start_date).map_or(0, |d| d.saturating_add(1))
    }
    /// The boundary, counted from 0 at `START_DAY` 00:00 UTC, whose TICK ends the term of a request that the TICK of
    /// boundary `confirmed` confirms: the first one at 00:00 UTC that stands at least `hold_days` days after it (§7.2, W19).
    /// It can lie beyond the range. `None` at a version whose holds have no term.
    pub(super) fn term_boundary(&self, confirmed: u64) -> Option<u64> {
        let a_day = u64::from(DAY_S / self.settlement_period_s);
        Some((confirmed.div_ceil(a_day) + u64::from(self.rules.holds()?.hold_days)) * a_day)
    }
    /// `C` (WORLD-099).
    // @spec NC-GYM-CARD-WORLD-099
    pub fn statements_per_account(&self) -> u32 {
        months_touched(self.start_date, self.days())
    }
    /// `slot_count`, without overflow for any accepted parameters (§5.2; WORLD-008, WORLD-100).
    // @spec NC-GYM-CARD-WORLD-008, NC-GYM-CARD-WORLD-100
    pub fn slot_count(&self) -> u64 {
        // The sum of three values below 2^32 fits; the product can overflow only far outside the accepted values.
        let per_account = 2 + u64::from(self.statements_per_account()) + u64::from(self.approvals_per_account);
        u64::from(self.accounts).saturating_mul(per_account).saturating_add(1)
    }
}

fn usage(message: String) -> WorldError {
    WorldError::new(64, message)
}

fn within<T: PartialOrd + Display>(what: impl Display, value: T, accepted: RangeInclusive<T>) -> Result<(), WorldError> {
    if accepted.contains(&value) {
        return Ok(());
    }
    Err(usage(format!("{what} = {value} is outside {} to {}", accepted.start(), accepted.end())))
}

fn divides_the_day(name: &str, seconds: u32, least: u32) -> Result<(), WorldError> {
    within(name, seconds, least..=DAY_S)?;
    if DAY_S % seconds != 0 {
        return Err(usage(format!("{name} = {seconds} does not divide {DAY_S}")));
    }
    Ok(())
}

fn ordered(min_name: &str, min: impl Into<u32>, max_name: &str, max: impl Into<u32>) -> Result<(), WorldError> {
    let (min, max) = (min.into(), max.into());
    if min > max {
        return Err(usage(format!("{min_name} = {min} is above {max_name} = {max}")));
    }
    Ok(())
}

fn weights(name: &str, weights: &[u32], entries: RangeInclusive<usize>) -> Result<(), WorldError> {
    within(format_args!("{name}: number of entries"), weights.len(), entries)?;
    weights.iter().enumerate().try_for_each(|(i, weight)| within(format_args!("{name}: entry {}", i + 1), *weight, WEIGHTS))
}

/// `1 <= low <= high <= MAX_AMOUNT` of row `i`, from 0.
fn amounts(name: &str, i: usize, low: i64, high: i64) -> Result<(), WorldError> {
    if 1 <= low && low <= high && high <= MAX_AMOUNT {
        return Ok(());
    }
    Err(usage(format!("{name}: row {} breaks 1 <= low = {low} <= high = {high} <= {MAX_AMOUNT}", i + 1)))
}

fn joined<T>(rows: &[T], text: impl Fn(&T) -> String) -> String {
    rows.iter().map(text).collect::<Vec<_>>().join(",")
}

/// Stores a value that could be read; `None` when it could not.
fn put<T>(field: &mut T, value: Option<T>) -> Option<()> {
    *field = value?;
    Some(())
}

/// An integer in the one form of §6.1: digits only, no leading zero.
pub(super) fn decimal<T: TryFrom<u64>>(text: &str) -> Option<T> {
    if text.is_empty() || !text.bytes().all(|b| b.is_ascii_digit()) || (text.len() > 1 && text.starts_with('0')) {
        return None;
    }
    T::try_from(text.parse().ok()?).ok()
}

/// The value of one lowercase hexadecimal digit.
pub(super) fn hex_digit(digit: u8) -> Option<u8> {
    match digit {
        b'0'..=b'9' => Some(digit - b'0'),
        b'a'..=b'f' => Some(digit - b'a' + 10),
        _ => None,
    }
}

/// A seed in the one form of §6.1: 16 lowercase hexadecimal digits.
pub(super) fn hex_u64(text: &str) -> Option<u64> {
    if text.len() != 16 {
        return None;
    }
    text.bytes().try_fold(0, |value, digit| Some(value << 4 | u64::from(hex_digit(digit)?)))
}

/// The rows of a table, each of exactly `N` columns; an empty text is a row without a value.
fn table<const N: usize, T>(text: &str, row: impl Fn([&str; N]) -> Option<T>) -> Option<Vec<T>> {
    text.split(',').map(|r| row(r.split(':').collect::<Vec<_>>().try_into().ok()?)).collect()
}

#[cfg(test)]
mod tests;
