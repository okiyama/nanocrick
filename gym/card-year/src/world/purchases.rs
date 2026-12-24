// lane: world-gen
//! Purchase attempts and the pre-pass (`world-design.md` §3.2, §4.3, §4.4; WORLD-009 to WORLD-011,
//! WORLD-019 to WORLD-021, WORLD-032 to WORLD-042, WORLD-202, WORLD-203). Items here are the generator's
//! own; nothing outside the lane uses them.

use super::{WorldError, WorldParams};

/// A purchase the world makes, before it is numbered (§4.3).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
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

/// The pre-pass (§4.4): the largest number of attempts inside the range that any account has.
pub(crate) fn largest_count(params: &WorldParams) -> u64 {
    let _ = params;
    todo!()
}

/// The refusal for an account with `largest` attempts, `None` when `approvals_per_account` holds them
/// (§4.4; WORLD-009 to WORLD-011).
pub(crate) fn refusal(params: &WorldParams, largest: u64) -> Option<WorldError> {
    let _ = (params, largest);
    todo!()
}
