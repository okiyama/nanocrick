//! Deterministic SplitMix64 fixture generator (conformance-design §4–5).
use nc_abi::WireRecord;
use std::path::Path;

/// SplitMix64 with wrapping 64-bit arithmetic.
pub struct SplitMix64 {
    pub state: u64,
}

impl SplitMix64 {
    pub fn new(seed: u64) -> SplitMix64 {
        SplitMix64 { state: seed }
    }
    pub fn next(&mut self) -> u64 {
        todo!("NC-LIB-CONF-010")
    }
}

/// One SplitMix64 step from `state = x`.
pub fn splitmix64_once(_x: u64) -> u64 {
    todo!("NC-LIB-CONF-010")
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Dist {
    Uniform,
    Zipf,
}

#[derive(Clone, Copy, Debug)]
pub struct Config {
    pub seed: u64,
    /// Number of positions `i = 0..record_count` before the optional final CHECKPOINT and END_OF_STREAM.
    pub record_count: u64,
    pub slot_count: u64,
    pub barrier_every: u64,
    pub poison_every: u64,
    pub dist: Dist,
    /// `--zipf-layout contiguous`: `perm[k] = k`.
    pub zipf_contiguous: bool,
    /// `--crc on`.
    pub crc: bool,
}

/// The golden-fixture seed `0x4E41_4E4F_4352_4B01`.
pub const GOLDEN_SEED: u64 = 0x4E41_4E4F_4352_4B01;

/// Generates the full record stream for `cfg`.
pub fn generate(_cfg: &Config) -> Vec<WireRecord> {
    todo!("NC-LIB-CONF-010..014")
}

/// G1: uniform golden fixture (10,001 records).
pub fn g1() -> Vec<WireRecord> {
    todo!("NC-LIB-CONF-020")
}
/// G2: Zipf golden fixture.
pub fn g2() -> Vec<WireRecord> {
    todo!("NC-LIB-CONF-020")
}
/// G3: G1 with the bad records of conformance-design §5.
pub fn g3() -> Vec<WireRecord> {
    todo!("NC-LIB-CONF-020")
}
/// K1: crash fixture — G1 parameters with `barrier_every = 1000` (10 epochs).
pub fn k1() -> Vec<WireRecord> {
    todo!("NC-LIB-CONF-023")
}

/// Writes records back to back, 128 bytes each.
pub fn write_file(_path: &Path, _recs: &[WireRecord]) -> std::io::Result<()> {
    todo!()
}
