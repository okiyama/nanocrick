//! Seeds and cases (sim-design §3.1): `NC_SIM_SEED`, `NC_SIM_CASES`, case seeds and the
//! `proptest` generator a case seed drives.
use nc_datagen::SplitMix64;
use proptest::test_runner::{Config, RngAlgorithm, TestRng, TestRunner};

/// `NC_SIM_SEED` when unset.
pub const DEFAULT_SEED: u64 = 42;
/// `NC_SIM_CASES` when unset.
pub const DEFAULT_CASES: u64 = 64;

/// The suite's seed and case count.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct SimEnv {
    /// `NC_SIM_SEED`.
    pub seed: u64,
    /// `NC_SIM_CASES`.
    pub cases: u64,
}

/// Parses `NC_SIM_SEED`: a `u64` in decimal or `0x`-prefixed hexadecimal.
pub fn parse_seed(v: &str) -> Option<u64> {
    match v.strip_prefix("0x").or_else(|| v.strip_prefix("0X")) {
        Some(h) => u64::from_str_radix(&h.replace('_', ""), 16).ok(),
        None => v.parse().ok(),
    }
}

/// Parses `NC_SIM_CASES`: a positive decimal integer.
pub fn parse_cases(v: &str) -> Option<u64> {
    v.parse().ok().filter(|&n| n > 0)
}

impl SimEnv {
    /// The values given (`None` for an unset variable), or an error naming the variable whose
    /// value does not parse.
    // @spec NC-DST-SIM-RUN-001, NC-DST-SIM-RUN-002, NC-DST-SIM-RUN-003
    pub fn from_values(seed: Option<&str>, cases: Option<&str>) -> Result<SimEnv, String> {
        let seed = match seed {
            None => DEFAULT_SEED,
            Some(v) => parse_seed(v).ok_or_else(|| format!("NC_SIM_SEED: {v:?} is not a u64 in decimal or 0x-prefixed hexadecimal"))?,
        };
        let cases = match cases {
            None => DEFAULT_CASES,
            Some(v) => parse_cases(v).ok_or_else(|| format!("NC_SIM_CASES: {v:?} is not a positive decimal integer"))?,
        };
        Ok(SimEnv { seed, cases })
    }

    /// Reads `NC_SIM_SEED` and `NC_SIM_CASES` from the environment.
    pub fn from_env() -> Result<SimEnv, String> {
        let get = |k: &str| match std::env::var(k) {
            Ok(v) => Ok(Some(v)),
            Err(std::env::VarError::NotPresent) => Ok(None),
            Err(e) => Err(format!("{k}: {e}")),
        };
        let (s, c) = (get("NC_SIM_SEED")?, get("NC_SIM_CASES")?);
        SimEnv::from_values(s.as_deref(), c.as_deref())
    }
}

/// The seeds of cases `0..n`: case 0 runs on `seed` itself, case `i ≥ 1` on the `i`-th output of
/// `SplitMix64::new(seed)`, so `NC_SIM_SEED=<seed of case i> NC_SIM_CASES=1` re-runs case `i`.
// @spec NC-DST-SIM-RUN-004
pub fn case_seeds(seed: u64, n: u64) -> Vec<u64> {
    let mut g = SplitMix64::new(seed);
    (0..n).map(|i| if i == 0 { seed } else { g.next() }).collect()
}

/// The `proptest` runner of a case: a ChaCha `TestRng` seeded with the little-endian bytes of
/// four SplitMix64 words of the case seed, with failure persistence off.
// @spec NC-DST-SIM-RUN-005, NC-DST-SIM-RUN-007
pub fn case_runner(case_seed: u64) -> TestRunner {
    let mut g = SplitMix64::new(case_seed);
    let mut bytes = [0u8; 32];
    for c in bytes.chunks_mut(8) {
        c.copy_from_slice(&g.next().to_le_bytes());
    }
    let config = Config { failure_persistence: None, cases: 1, ..Config::default() };
    TestRunner::new_with_rng(config, TestRng::from_seed(RngAlgorithm::ChaCha, &bytes))
}
