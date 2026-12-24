// lane: proof-measure
//! Percentiles, spreads and rates, in integers (`proof-design.md` §12.3).

use crate::proof::ProofError;

/// The least number of timed runs behind a number reported over `slice`, and the number made without `--runs` (PROOF-385).
pub const MIN_RUNS: u32 = 3;

/// The sample of rank `n·p` rounded up in ascending order, `p` in thousandths; the samples come in any order.
/// An error for no samples: a percentile of nothing is no measurement (PROOF-518).
// @spec NC-GYM-CARD-PROOF-518
pub fn percentile(samples: &[u64], permille: u32) -> Result<u64, ProofError> {
    if samples.is_empty() {
        return Err(ProofError::new(70, "a percentile of no samples"));
    }
    let mut sorted = samples.to_vec();
    sorted.sort_unstable();
    let rank = (sorted.len() as u128 * u128::from(permille)).div_ceil(1_000) as usize;
    Ok(sorted[rank.clamp(1, sorted.len()) - 1])
}

/// What is reported of one number over the runs (PROOF-385, PROOF-519).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Spread {
    /// The middle value; of an even number of runs the lower of the two in the middle.
    pub median: u64,
    /// The least.
    pub min: u64,
    /// The greatest.
    pub max: u64,
    /// How many runs.
    pub runs: u32,
}

impl Spread {
    /// Over one value per run. An error for fewer than [`MIN_RUNS`].
    // @spec NC-GYM-CARD-PROOF-385, NC-GYM-CARD-PROOF-519
    pub fn of(values: &[u64]) -> Result<Spread, ProofError> {
        Spread::over(values, MIN_RUNS)
    }
    /// Over one value per run. An error for fewer than `least`, and for none.
    // @spec NC-GYM-CARD-PROOF-519, NC-GYM-CARD-PROOF-672
    pub fn over(values: &[u64], least: u32) -> Result<Spread, ProofError> {
        if values.len() < least as usize {
            return Err(ProofError::new(70, format!("a number needs at least {least} runs, not {}", values.len())));
        }
        Ok(Spread { median: percentile(values, 500)?, min: percentile(values, 0)?, max: percentile(values, 1_000)?, runs: values.len() as u32 })
    }
}

/// `count` per second over `ns` nanoseconds, truncated. An error when no time passed.
pub fn per_second(count: u64, ns: u64) -> Result<u64, ProofError> {
    let rate = (u128::from(count) * 1_000_000_000).checked_div(u128::from(ns));
    rate.and_then(|r| u64::try_from(r).ok()).ok_or_else(|| ProofError::new(70, format!("{count} in {ns} ns is no rate")))
}

/// Thousandths as a decimal number with three places: `1234567` is `1234.567`.
pub fn thousandths(value: u64) -> String {
    format!("{}.{:03}", value / 1_000, value % 1_000)
}
