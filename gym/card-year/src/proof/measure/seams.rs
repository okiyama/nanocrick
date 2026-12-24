// lane: proof-measure
//! The seams `measure` adds to those of the probe: a source that notes when it is called, and a run without files
//! (`proof-design.md` §12.3, P2(a) and P4).

use crate::proof::ProofError;
use crate::world::Manifest;
use nanocrick::{NcError, Source, WireRecord};
use std::sync::{Arc, Mutex};

/// Reads nanoseconds. Real runs pass `probe::monotonic_raw_ns`, tests a counter.
pub type Clock = Arc<dyn Fn() -> u64 + Send + Sync>;

/// One call of `pull`.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Pull {
    /// Ingress position it started at.
    pub at: u64,
    /// Records it delivered.
    pub records: u64,
    /// When it was called.
    pub called_ns: u64,
    /// When it returned.
    pub returned_ns: u64,
}

/// A source that notes each pull. A pull that would cross `split_at` ends there, so that the next one starts at it.
pub struct TimedSource<S> {
    /// The source it forwards to.
    pub inner: S,
    /// The position a pull has to start at.
    pub split_at: Option<u64>,
    /// The next position.
    pub at: u64,
    /// The clock.
    pub clock: Clock,
    /// The pulls, in order.
    pub log: Arc<Mutex<Vec<Pull>>>,
}

impl<S: Source> Source for TimedSource<S> {
    fn pull(&mut self, buf: &mut [WireRecord]) -> Result<usize, NcError> {
        let _ = buf;
        todo!()
    }
    fn seek(&mut self, record_index: u64) -> Result<(), NcError> {
        let _ = record_index;
        todo!()
    }
    fn len_records(&self) -> Option<u64> {
        todo!()
    }
    fn sidecar_offset(&self) -> u64 {
        todo!()
    }
    fn restore_sidecar(&mut self, committed: u64) -> Result<(), NcError> {
        let _ = committed;
        todo!()
    }
}

/// What a run without files leaves.
#[derive(Clone, Debug)]
pub struct WithoutFiles {
    /// Its pulls.
    pub pulls: Vec<Pull>,
    /// Egress bytes.
    pub egress: Vec<u8>,
    /// DLQ bytes.
    pub dlq: Vec<u8>,
    /// The file of the newest valid image.
    pub image: Vec<u8>,
}

/// Runs the stream in memory, at partition `3` and batch size 1 (PROOF-390).
pub fn run_without_files(manifest: &Manifest, ingress: Arc<[WireRecord]>, clock: Clock) -> Result<WithoutFiles, ProofError> {
    let _ = (manifest, ingress, clock);
    todo!()
}

/// The cost of one reading of the clock in picoseconds: the time of many readings in a row over their number (PROOF-392).
pub fn clock_cost_ps(clock: &Clock) -> u64 {
    let _ = clock;
    todo!()
}
