// lane: world-gen
//! Purchase attempts and the pre-pass (`world-design.md` §3.2, §4.3, §4.4; WORLD-009 to WORLD-011,
//! WORLD-019 to WORLD-021, WORLD-032 to WORLD-042, WORLD-202, WORLD-203). Items here are the generator's
//! own; nothing outside the lane uses them.

use super::draw::{Concern, Draws};
use super::population::{account, Merchant};
use super::{WorldError, WorldParams};
use crate::wire::{APPROVALS_RANGE, MAX_SLOT_COUNT};

/// Milliseconds in a day.
pub(crate) const DAY_MS: u64 = 86_400_000;
/// Milliseconds in an hour.
const HOUR_MS: u64 = 3_600_000;

/// A purchase the world makes, before it is numbered (§4.3).
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub(crate) struct Attempt {
    /// Milliseconds since 1970-01-01.
    pub time_ms: u64,
    /// The account.
    pub account: u32,
    /// The UTC day the attempt is generated for.
    pub key_day: u32,
    /// Its number among the candidates of the key day; a burst's begin at `candidates_per_day`.
    pub candidate: u32,
    /// The merchant.
    pub merchant: u32,
    /// Cents.
    pub amount: i64,
}

/// 00:00 UTC of a day number, in milliseconds since 1970-01-01.
pub(crate) fn midnight_ms(day: u32) -> u64 {
    u64::from(day).wrapping_mul(DAY_MS)
}

/// 00:00 UTC of the day after the last, in milliseconds since 1970-01-01.
pub(crate) fn end_ms(params: &WorldParams) -> u64 {
    midnight_ms(params.end_date.wrapping_add(1))
}

/// Calls `found(candidate, time_ms, merchant of its burst)` for every attempt of an account and key day that
/// lies inside the range: the ordinary ones, then the burst (§4.3).
// @spec NC-GYM-CARD-WORLD-018, NC-GYM-CARD-WORLD-032, NC-GYM-CARD-WORLD-033, NC-GYM-CARD-WORLD-035, NC-GYM-CARD-WORLD-036
// @spec NC-GYM-CARD-WORLD-037, NC-GYM-CARD-WORLD-038, NC-GYM-CARD-WORLD-039, NC-GYM-CARD-WORLD-040, NC-GYM-CARD-WORLD-042
fn each_time(params: &WorldParams, a: u32, rate: u32, key_day: u32, found: &mut dyn FnMut(u32, u64, Option<u32>)) {
    let (midnight, end) = (midnight_ms(key_day), end_ms(params));
    let time_of_day = |draws: &mut Draws| {
        let hour = draws.weighted(params.hour_weights.iter().copied()) as u64;
        hour.wrapping_mul(HOUR_MS).wrapping_add(draws.below(HOUR_MS))
    };
    let one_in = u64::from(params.candidates_per_day).wrapping_mul(1000);
    for candidate in 0..params.candidates_per_day {
        let mut draws = Draws::new(params.seed, Concern::Purchase, &[u64::from(a), u64::from(key_day), u64::from(candidate)]);
        if draws.below(one_in) < u64::from(rate) {
            // The key day lies in the range, so an ordinary purchase does too.
            found(candidate, midnight.wrapping_add(time_of_day(&mut draws)), None);
        }
    }
    let mut draws = Draws::new(params.seed, Concern::Burst, &[u64::from(a), u64::from(key_day)]);
    if !draws.chance(params.burst_permille) {
        return;
    }
    let sizes = u64::from(params.burst_size_max.wrapping_sub(params.burst_size_min)).wrapping_add(1);
    let size = params.burst_size_min.wrapping_add(draws.below(sizes) as u32);
    let mut time_ms = midnight.wrapping_add(time_of_day(&mut draws));
    let merchant = draws.below(u64::from(params.merchants)) as u32;
    for i in 0..size {
        if i > 0 {
            let gap_s = draws.below(u64::from(params.burst_gap_max_s)).wrapping_add(1);
            time_ms = time_ms.wrapping_add(gap_s.wrapping_mul(1000));
        }
        if time_ms >= end {
            return;
        }
        found(params.candidates_per_day.wrapping_add(i), time_ms, Some(merchant));
    }
}

/// Calls `found` for every attempt of an account and key day that lies inside the range (§4.3). `rate` is
/// the account's, `merchants` the whole table.
// @spec NC-GYM-CARD-WORLD-034, NC-GYM-CARD-WORLD-041
pub(crate) fn each_attempt(params: &WorldParams, a: u32, rate: u32, key_day: u32, merchants: &[Merchant], found: &mut dyn FnMut(Attempt)) {
    each_time(params, a, rate, key_day, &mut |candidate, time_ms, of_burst| {
        let mut draws = Draws::new(params.seed, Concern::Basket, &[u64::from(a), u64::from(key_day), u64::from(candidate)]);
        let own = draws.below(u64::from(params.merchants)) as u32;
        let merchant = of_burst.unwrap_or(own);
        let Merchant { low, high, .. } = merchants[merchant as usize];
        let width = high.wrapping_sub(low).wrapping_add(1) as u64;
        let (x, y) = (draws.below(width), draws.below(width));
        found(Attempt { time_ms, account: a, key_day, candidate, merchant, amount: low.wrapping_add(x.min(y) as i64) });
    });
}

/// The pre-pass (§4.4): the largest number of attempts inside the range that any account has.
// @spec NC-GYM-CARD-WORLD-009
pub(crate) fn largest_count(params: &WorldParams) -> u64 {
    let count = |a| {
        let (rate, mut n) = (account(params, a).rate, 0u64);
        for key_day in params.start_date..=params.end_date {
            each_time(params, a, rate, key_day, &mut |_, _, _| n += 1);
        }
        n
    };
    (0..params.accounts).map(count).max().unwrap_or(0)
}

/// `check_approvals` until lane world-params brings its own.
// TODO: delete this trait once `WorldParams::check_approvals` of lane world-params is merged. That method is
// inherent, so every call takes it from then on, and the compiler reports this one as unused.
pub(crate) trait ApprovalsCheck {
    /// Refuses `approvals_per_account` when `largest` exceeds it (§4.4; WORLD-009 to WORLD-011).
    fn check_approvals(&self, largest: u64) -> Result<(), WorldError>;
}

impl ApprovalsCheck for WorldParams {
    fn check_approvals(&self, largest: u64) -> Result<(), WorldError> {
        if largest <= u64::from(self.approvals_per_account) {
            return Ok(());
        }
        let accepted = u32::try_from(largest).ok().filter(|n| {
            APPROVALS_RANGE.contains(n) && WorldParams { approvals_per_account: *n, ..self.clone() }.slot_count() <= MAX_SLOT_COUNT
        });
        let remedy = match accepted {
            Some(n) => format!("the smallest sufficient value is {n}"),
            None => "no accepted value suffices".to_owned(),
        };
        Err(WorldError::new(64, format!("approvals_per_account is too small for the busiest account; {remedy}")))
    }
}
