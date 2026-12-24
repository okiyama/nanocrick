// lane: run-start
//! What a caller hands to `assemble` and `start` (`engine-design.md` §5.1).

use crate::settle::Settlement;
use nanocrick::savepoint::{FsStorage, Storage};
use nanocrick::{FileSink, FileSource, NcError, Sink, Source, TickHandler};

/// How the pipeline is split and sized. `None` leaves the engine's default (§2, §5.1; RUN-007 to RUN-010, RUN-099).
#[derive(Clone, Debug, Default)]
pub struct Topology {
    /// Stage sizes over the three operators.
    pub partition: Option<Vec<usize>>,
    /// Records per batch.
    pub batch_size: Option<usize>,
    /// Records per stage ring.
    pub ring_capacity: Option<usize>,
    /// Ownership verification.
    pub verify_ownership: bool,
}

/// The options of one run (§5.1).
#[derive(Clone, Debug, Default)]
pub struct Options {
    /// The pipeline's shape.
    pub topology: Topology,
    /// Stop after the first committed epoch not below this one (RUN-014).
    pub stop_at_epoch: Option<u64>,
}

impl Options {
    /// Step 2 of §5.4 alone: the ranges of the options. Touches nothing.
    pub fn validate(&self) -> Result<(), NcError> {
        todo!()
    }
}

/// The caller's wrappers around the file seams and the handler (§5.1; RUN-069, RUN-070, RUN-120 to RUN-123).
/// `start` calls each method once, in the order `source`, `egress`, `dlq`, `storage`, `tick`.
pub trait Wrappers {
    /// What the pipeline reads from.
    type Source: Source + 'static;
    /// Where egress goes.
    type Egress: Sink + 'static;
    /// Where dead letters go.
    type Dlq: Sink + 'static;
    /// What the savepoint store works through.
    type Storage: Storage + Send + 'static;
    /// The registered tick handler.
    type Tick: TickHandler;
    /// Wraps the ingress file.
    fn source(&mut self, inner: FileSource) -> Result<Self::Source, NcError>;
    /// Wraps the egress file, which is not open yet.
    fn egress(&mut self, inner: FileSink) -> Result<Self::Egress, NcError>;
    /// Wraps the dead-letter file, which is not open yet.
    fn dlq(&mut self, inner: FileSink) -> Result<Self::Dlq, NcError>;
    /// Wraps the file system.
    fn storage(&mut self, inner: FsStorage) -> Result<Self::Storage, NcError>;
    /// Wraps settlement; called inside `assemble`.
    fn tick(&mut self, inner: Settlement) -> Result<Self::Tick, NcError>;
}

/// Wraps nothing: every method returns its argument (§5.1; RUN-017).
#[derive(Clone, Copy, Debug, Default)]
pub struct NoWrappers;

impl Wrappers for NoWrappers {
    type Source = FileSource;
    type Egress = FileSink;
    type Dlq = FileSink;
    type Storage = FsStorage;
    type Tick = Settlement;
    fn source(&mut self, inner: FileSource) -> Result<FileSource, NcError> {
        let _ = inner;
        todo!()
    }
    fn egress(&mut self, inner: FileSink) -> Result<FileSink, NcError> {
        let _ = inner;
        todo!()
    }
    fn dlq(&mut self, inner: FileSink) -> Result<FileSink, NcError> {
        let _ = inner;
        todo!()
    }
    fn storage(&mut self, inner: FsStorage) -> Result<FsStorage, NcError> {
        let _ = inner;
        todo!()
    }
    fn tick(&mut self, inner: Settlement) -> Result<Settlement, NcError> {
        let _ = inner;
        todo!()
    }
}

/// Values the caller expects. `None` is not checked (§5.1, §5.5; RUN-086 to RUN-089).
#[derive(Clone, Copy, Debug, Default)]
pub struct Expected {
    /// The run's last epoch.
    pub last_epoch: Option<u64>,
    /// Records in the egress file at the end.
    pub egress_records: Option<u64>,
    /// Records in the dead-letter file at the end.
    pub dead_letters: Option<u64>,
}
