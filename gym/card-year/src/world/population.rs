// lane: world-gen
//! Accounts and merchants (`world-design.md` §4.1, §4.2; WORLD-024 to WORLD-031). Items here are the
//! generator's own; nothing outside the lane uses them.

use super::WorldParams;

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
pub(crate) fn account(params: &WorldParams, a: u32) -> Account {
    let _ = (params, a);
    todo!()
}

/// Merchant `m`, from its `MERCHANT` stream.
pub(crate) fn merchant(params: &WorldParams, m: u32) -> Merchant {
    let _ = (params, m);
    todo!()
}
