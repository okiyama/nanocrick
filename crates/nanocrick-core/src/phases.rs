//! Phase timers (runtime-design §5.1): where a pipeline run spends its time. Off unless
//! [`enable`] is called; when off, each timed block costs one relaxed atomic load.
//!
//! The counters are process-wide and sum over threads: in a multi-stage partition, stages run at
//! once, so the phases of different stages overlap in time. Partition `3` runs every phase on one
//! thread, where the phases add up to the run.
use std::sync::atomic::{AtomicBool, AtomicU64, Ordering::Relaxed};
use std::time::Instant;

/// One phase of a run.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Phase {
    /// Stage 0 reading ingress records from the source.
    Read,
    /// Stage 0 validating records and building their ring envelopes.
    Validate,
    /// Operator-major execution of sub-batches, with the copies in and out of the batch buffers.
    Operators,
    /// Handing sub-batches to the next stage's ring, including waits on a full ring.
    RingSend,
    /// Taking sub-batches from the input ring, including waits on an empty ring.
    RingRecv,
    /// Stage 0 waiting for the terminal stage to finish a commit or a tick.
    AckWait,
    /// The terminal stage's per-record work: egress forms, DLQ forms, counters.
    Terminal,
    /// Appending egress and DLQ records to their sinks.
    SinkWrite,
    /// `fdatasync` of the egress and DLQ sinks before a commit and at the end of input.
    SinkSync,
    /// Merging the dirty bitmaps at a barrier.
    CommitMerge,
    /// Merkle leaf and root hashing of a commit.
    CommitHash,
    /// Slot, trailer and header page writes of a commit, with its truncations.
    CommitWrite,
    /// The `fdatasync` calls of a commit, and a creation commit's rename and directory `fsync`.
    CommitSync,
    /// The restore protocol at start-up (state-design §6 steps 1–10), or its fresh-start branch.
    Restore,
}

/// Every phase, in report order.
pub const PHASES: [Phase; 14] = [
    Phase::Read,
    Phase::Validate,
    Phase::Operators,
    Phase::RingSend,
    Phase::RingRecv,
    Phase::AckWait,
    Phase::Terminal,
    Phase::SinkWrite,
    Phase::SinkSync,
    Phase::CommitMerge,
    Phase::CommitHash,
    Phase::CommitWrite,
    Phase::CommitSync,
    Phase::Restore,
];

impl Phase {
    /// The phase's name in the `phases_ns` report.
    pub fn name(self) -> &'static str {
        match self {
            Phase::Read => "read",
            Phase::Validate => "validate",
            Phase::Operators => "operators",
            Phase::RingSend => "ring_send",
            Phase::RingRecv => "ring_recv",
            Phase::AckWait => "ack_wait",
            Phase::Terminal => "terminal",
            Phase::SinkWrite => "sink_write",
            Phase::SinkSync => "sink_sync",
            Phase::CommitMerge => "commit_merge",
            Phase::CommitHash => "commit_hash",
            Phase::CommitWrite => "commit_write",
            Phase::CommitSync => "commit_sync",
            Phase::Restore => "restore",
        }
    }
}

static ENABLED: AtomicBool = AtomicBool::new(false);
static NS: [AtomicU64; PHASES.len()] = [const { AtomicU64::new(0) }; PHASES.len()];

/// Starts timing phases for every later run in this process.
// @spec NC-CORE-RT-062
pub fn enable() {
    ENABLED.store(true, Relaxed);
}

/// Nanoseconds spent in each phase since the process started (or the last [`reset`]), in
/// [`PHASES`] order; all zero unless [`enable`] was called.
// @spec NC-CORE-RT-062
pub fn snapshot() -> [(Phase, u64); PHASES.len()] {
    PHASES.map(|p| (p, NS[p as usize].load(Relaxed)))
}

/// Sets every phase's time back to zero.
pub fn reset() {
    NS.iter().for_each(|n| n.store(0, Relaxed));
}

/// A started timing of one phase, or nothing while the timers are off.
pub(crate) struct Span(Option<(Phase, Instant)>);

/// Starts timing `phase`.
#[inline]
pub(crate) fn start(phase: Phase) -> Span {
    Span(ENABLED.load(Relaxed).then(|| (phase, Instant::now())))
}

impl Span {
    /// Adds the time since `start` to the phase.
    #[inline]
    pub(crate) fn stop(self) {
        if let Some((p, t)) = self.0 {
            NS[p as usize].fetch_add(t.elapsed().as_nanos() as u64, Relaxed);
        }
    }
    /// Adds the time since `start` to the phase, minus `inner`, the time of nested phases.
    #[inline]
    pub(crate) fn stop_excluding(self, inner: u64) {
        if let Some((p, t)) = self.0 {
            NS[p as usize].fetch_add((t.elapsed().as_nanos() as u64).saturating_sub(inner), Relaxed);
        }
    }
}

/// Times `f` as `phase`.
#[inline]
pub(crate) fn time<R>(phase: Phase, f: impl FnOnce() -> R) -> R {
    let s = start(phase);
    let r = f();
    s.stop();
    r
}

/// The total time of `phases` so far (to subtract nested phases from an enclosing one).
#[inline]
pub(crate) fn total(phases: &[Phase]) -> u64 {
    if !ENABLED.load(Relaxed) {
        return 0;
    }
    phases.iter().map(|&p| NS[p as usize].load(Relaxed)).sum()
}
