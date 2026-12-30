// lane: proof-measure
//! The seams `measure` adds to those of the probe: a source that notes when it is called, and a run without files
//! (`proof-design.md` §12.3, P2(a) and P4).

use crate::proof::ProofError;
use crate::run::{assemble, Options, Seams, Topology};
use crate::world::Manifest;
use nanocrick::{NcError, Sink, Source, WireRecord};
use nc_dst::scenario::{bytes_of, export, BASE};
use nc_dst::{SimSource, SimStorage, SimWorld};
use std::path::Path;
use std::sync::{Arc, Mutex, PoisonError};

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
        let room = match self.split_at {
            Some(split) if self.at < split => buf.len().min((split - self.at) as usize),
            _ => buf.len(),
        };
        let called_ns = (self.clock)();
        let n = self.inner.pull(&mut buf[..room])?;
        let returned_ns = (self.clock)();
        self.log.lock().unwrap_or_else(PoisonError::into_inner).push(Pull { at: self.at, records: n as u64, called_ns, returned_ns });
        self.at += n as u64;
        Ok(n)
    }
    fn seek(&mut self, record_index: u64) -> Result<(), NcError> {
        self.inner.seek(record_index)?;
        self.at = record_index;
        Ok(())
    }
    fn len_records(&self) -> Option<u64> {
        self.inner.len_records()
    }
    fn sidecar_offset(&self) -> u64 {
        self.inner.sidecar_offset()
    }
    fn restore_sidecar(&mut self, committed: u64) -> Result<(), NcError> {
        self.inner.restore_sidecar(committed)
    }
}

/// A sink that keeps its records in memory and does nothing else, so that it adds little to a latency.
#[derive(Clone)]
struct MemorySink(Arc<Mutex<Vec<WireRecord>>>);

impl MemorySink {
    /// With room for `records`, so that no push has to grow it.
    fn new(records: usize) -> MemorySink {
        MemorySink(Arc::new(Mutex::new(Vec::with_capacity(records))))
    }
    fn bytes(&self) -> Vec<u8> {
        bytes_of(&self.0.lock().unwrap_or_else(PoisonError::into_inner))
    }
}

impl Sink for MemorySink {
    fn push(&mut self, recs: &[WireRecord]) -> Result<(), NcError> {
        self.0.lock().unwrap_or_else(PoisonError::into_inner).extend_from_slice(recs);
        Ok(())
    }
    fn sync(&mut self) -> Result<u64, NcError> {
        self.len_records()
    }
    fn truncate(&mut self, record_count: u64) -> Result<(), NcError> {
        self.0.lock().unwrap_or_else(PoisonError::into_inner).truncate(record_count as usize);
        Ok(())
    }
    fn len_records(&self) -> Result<u64, NcError> {
        Ok(self.0.lock().unwrap_or_else(PoisonError::into_inner).len() as u64)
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
// @spec NC-GYM-CARD-PROOF-390
pub fn run_without_files(manifest: &Manifest, ingress: Arc<[WireRecord]>, clock: Clock) -> Result<WithoutFiles, ProofError> {
    let topology = Topology { partition: Some(vec![3]), batch_size: Some(1), ..Topology::default() };
    let options = Options { topology, ..Options::default() };
    let world = SimWorld::new();
    // One pull for each record, and one that finds the end.
    let log = Arc::new(Mutex::new(Vec::with_capacity(ingress.len() + 1)));
    let (egress, dlq) = (MemorySink::new(ingress.len()), MemorySink::new(ingress.len()));
    let source = TimedSource { inner: SimSource::new(&world, ingress), split_at: None, at: 0, clock, log: log.clone() };
    let seams = Seams { source, egress: egress.clone(), dlq: dlq.clone(), storage: SimStorage::new(&world) };
    assemble(manifest, &options, Path::new(BASE), seams, Ok)?.run()?;
    let pulls = std::mem::take(&mut *log.lock().unwrap_or_else(PoisonError::into_inner));
    let image = export(&world).map(|(bytes, _)| bytes).unwrap_or_default();
    Ok(WithoutFiles { pulls, egress: egress.bytes(), dlq: dlq.bytes(), image })
}

/// Readings in a row behind one cost, and one step, of the clock.
const READINGS: u64 = 100_000;

/// The cost of one reading of the clock in picoseconds: the time of many readings in a row over their number (PROOF-392).
// @spec NC-GYM-CARD-PROOF-392
pub fn clock_cost_ps(clock: &Clock) -> u64 {
    let first = clock();
    let mut last = first;
    for _ in 0..READINGS {
        last = clock();
    }
    last.saturating_sub(first).saturating_mul(1_000) / READINGS
}

/// The step of the clock in nanoseconds: the smallest non-zero difference between two successive readings of many. An
/// error for a clock that never advanced (PROOF-670).
// @spec NC-GYM-CARD-PROOF-670
pub fn clock_step_ns(clock: &Clock) -> Result<u64, ProofError> {
    let mut last = clock();
    let steps = (0..READINGS).map(|_| {
        let now = clock();
        now.abs_diff(std::mem::replace(&mut last, now))
    });
    steps.filter(|step| *step > 0).min().ok_or_else(|| ProofError::new(70, format!("the clock did not advance over {READINGS} readings")))
}
