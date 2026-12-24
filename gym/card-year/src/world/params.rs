// lane: world-params
//! The parameters of the world (`world-design.md` §2, §11).

use super::WorldError;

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

/// The parameters of §2, in the order of the parameter lines.
#[derive(Clone, Debug, PartialEq)]
pub struct WorldParams {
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
    pub fn slice() -> Self {
        todo!()
    }
    /// The full year 2028 (§2.1; WORLD-002).
    pub fn year() -> Self {
        todo!()
    }
    /// Sets one parameter from its manifest name and text form. 64 for an unknown name or a malformed value (WORLD-201).
    pub fn set(&mut self, name: &str, value: &str) -> Result<(), WorldError> {
        let _ = (name, value);
        todo!()
    }
    /// The refusals of §2.3 that need no draw. 64 (WORLD-004 to WORLD-008, WORLD-198).
    pub fn validate(&self) -> Result<(), WorldError> {
        todo!()
    }
    /// Refuses `approvals_per_account` when `largest`, the most attempts any account has inside the range,
    /// exceeds it. 64; the message names `largest` when that value would be accepted, and otherwise says that
    /// no accepted value suffices (§4.4; WORLD-009 to WORLD-011). For the pre-pass of `generate`.
    pub(crate) fn check_approvals(&self, largest: u64) -> Result<(), WorldError> {
        let _ = largest;
        todo!()
    }
    /// The parameter lines of §6.1, each with its LF (WORLD-219).
    pub fn lines(&self) -> String {
        todo!()
    }
    /// `D`; `DAYS`.
    pub fn days(&self) -> u32 {
        todo!()
    }
    /// `C` (WORLD-099).
    pub fn statements_per_account(&self) -> u32 {
        todo!()
    }
    /// `slot_count`, without overflow for any accepted parameters (§5.2; WORLD-008, WORLD-100).
    pub fn slot_count(&self) -> u64 {
        todo!()
    }
}

#[cfg(test)]
mod tests;
