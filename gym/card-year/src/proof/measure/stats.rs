// lane: proof-measure
//! Percentiles, spreads and rates, in integers (`proof-design.md` §12.3).

use crate::proof::ProofError;

/// The least number of timed runs behind a reported number (PROOF-385).
pub const MIN_RUNS: u32 = 3;

/// The sample of rank `n·p` rounded up in ascending order, `p` in thousandths; the samples come in any order.
/// An error for no samples: a percentile of nothing is no measurement (PROOF-518).
pub fn percentile(samples: &[u64], permille: u32) -> Result<u64, ProofError> {
    let _ = (samples, permille);
    todo!()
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
    pub fn of(values: &[u64]) -> Result<Spread, ProofError> {
        let _ = values;
        todo!()
    }
}

/// `count` per second over `ns` nanoseconds, truncated. An error when no time passed.
pub fn per_second(count: u64, ns: u64) -> Result<u64, ProofError> {
    let _ = (count, ns);
    todo!()
}

/// Thousandths as a decimal number with three places: `1234567` is `1234.567`.
pub fn thousandths(value: u64) -> String {
    let _ = value;
    todo!()
}
