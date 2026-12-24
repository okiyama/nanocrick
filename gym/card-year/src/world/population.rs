// lane: world-gen
//! Accounts and merchants (`world-design.md` §4.1, §4.2; WORLD-024 to WORLD-031). Items here are the
//! generator's own; nothing outside the lane uses them.

use super::draw::{Concern, Draws};
use super::WorldParams;
use crate::wire::DAY_S;

/// What the draws fix about an account (§4.1).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) struct Account {
    /// Credit limit, cents.
    pub limit: i64,
    /// Day of the month on which the cycle closes.
    pub cycle_day: u8,
    /// Ordinary purchases per 1,000 account-days.
    pub rate: u32,
}

/// What the draws fix about a merchant (§4.2).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) struct Merchant {
    /// Category code.
    pub mcc: u16,
    /// Lowest amount, cents.
    pub low: i64,
    /// Highest amount, cents.
    pub high: i64,
    /// Clearing submission time, seconds after 00:00 UTC.
    pub submission_s: u32,
}

/// Account `a`, from its `LIMIT`, `CYCLE` and `CLASS` streams.
// @spec NC-GYM-CARD-WORLD-024, NC-GYM-CARD-WORLD-025, NC-GYM-CARD-WORLD-026
pub(crate) fn account(params: &WorldParams, a: u32) -> Account {
    let draws = |concern| Draws::new(params.seed, concern, &[u64::from(a)]);
    let mut limit = draws(Concern::Limit);
    let band = &params.limit_bands[limit.weighted(params.limit_bands.iter().map(|b| b.weight))];
    let steps = (band.high.wrapping_sub(band.low) / params.limit_step).wrapping_add(1);
    let cycle_days = u64::from(params.cycle_day_max.wrapping_sub(params.cycle_day_min)).wrapping_add(1);
    let class = draws(Concern::Class).weighted(params.activity_classes.iter().map(|c| c.weight));
    Account {
        limit: band.low.wrapping_add(params.limit_step.wrapping_mul(limit.below(steps as u64) as i64)),
        cycle_day: params.cycle_day_min.wrapping_add(draws(Concern::Cycle).below(cycle_days) as u8),
        rate: params.activity_classes[class].rate,
    }
}

/// Merchant `m`, from its `MERCHANT` stream.
// @spec NC-GYM-CARD-WORLD-030, NC-GYM-CARD-WORLD-031
pub(crate) fn merchant(params: &WorldParams, m: u32) -> Merchant {
    let mut draws = Draws::new(params.seed, Concern::Merchant, &[u64::from(m)]);
    let category = &params.categories[draws.weighted(params.categories.iter().map(|c| c.weight))];
    let step = params.submission_step_s;
    Merchant {
        mcc: category.code,
        low: category.low,
        high: category.high,
        submission_s: step.wrapping_mul(draws.below(u64::from(DAY_S / step)) as u32),
    }
}
