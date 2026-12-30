// lane: run-start
//! What a caller hands to `assemble` and `start` (`engine-design.md` §5.1).

use crate::ops::chain::chain_len;
use crate::settle::Settlement;
use nanocrick::savepoint::{FsStorage, Storage};
use nanocrick::{FileSink, FileSource, NcError, Sink, Source, TickHandler};

/// The greatest batch size and ring capacity (§5.4, step 2).
const MAX_RECORDS: usize = 1 << 20;

/// How the pipeline is split and sized. `None` leaves the engine's default (§2, §5.1; RUN-007 to RUN-010, RUN-099).
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Topology {
    /// Stage sizes over the operators of the rules version: three, from version 5 on four.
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
    /// The rules version this process applies. `None`: the manifest's (§5.7).
    pub apply_version: Option<u32>,
    /// Switches off two refusals of §5.7, for a comparison of changed runs.
    pub unchecked_change: bool,
}

impl Options {
    /// Step 2 of §5.4 alone: the ranges of the options. Touches nothing. A partition of three or of four operators passes;
    /// which of the two the run has is known once its manifest is read (`fits`).
    // @spec NC-GYM-CARD-ENGINE-RUN-029, NC-GYM-CARD-ENGINE-RUN-030, NC-GYM-CARD-ENGINE-RUN-031, NC-GYM-CARD-ENGINE-RUN-032, NC-GYM-CARD-ENGINE-RUN-134, NC-GYM-CARD-ENGINE-RUN-135
    pub fn validate(&self) -> Result<(), NcError> {
        let refuse = |why: String| Err(NcError::new("NC-E-USAGE", why));
        let Topology { partition, batch_size, ring_capacity, verify_ownership: _ } = &self.topology;
        if let Some(sizes) = partition {
            if !splits(sizes, 3) && !splits(sizes, 4) {
                return refuse(format!("partition {sizes:?} does not split 3 or 4 operators into stages of at least one"));
            }
        }
        if let Some(records) = *batch_size {
            if !(1..=MAX_RECORDS).contains(&records) {
                return refuse(format!("batch_size {records} is outside 1 to {MAX_RECORDS}"));
            }
        }
        if let Some(records) = *ring_capacity {
            if records > MAX_RECORDS || !records.is_power_of_two() {
                return refuse(format!("ring_capacity {records} is not a power of two from 1 to {MAX_RECORDS}"));
            }
        }
        if self.stop_at_epoch == Some(0) {
            return refuse("stop_at_epoch 0 names no epoch; the first is 1".to_string());
        }
        Ok(())
    }

    /// The part of step 4 of §5.4 that concerns the options: whether the partition splits the chain of this rules version.
    // @spec NC-GYM-CARD-ENGINE-RUN-029, NC-GYM-CARD-ENGINE-RUN-210, NC-GYM-CARD-ENGINE-RUN-225
    pub(crate) fn fits(&self, rules_version: u32) -> Result<(), NcError> {
        let operators = chain_len(rules_version);
        match &self.topology.partition {
            Some(sizes) if !splits(sizes, operators) => Err(NcError::new(
                "NC-E-USAGE",
                format!("partition {sizes:?} does not split the {operators} operators of rules version {rules_version} into stages of at least one"),
            )),
            _ => Ok(()),
        }
    }
}

/// Whether the stage sizes split this many operators into stages of at least one.
fn splits(sizes: &[usize], operators: usize) -> bool {
    let sum = sizes.iter().try_fold(0usize, |sum, size| sum.checked_add(*size));
    sum == Some(operators) && !sizes.contains(&0)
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

// @spec NC-GYM-CARD-ENGINE-RUN-017
impl Wrappers for NoWrappers {
    type Source = FileSource;
    type Egress = FileSink;
    type Dlq = FileSink;
    type Storage = FsStorage;
    type Tick = Settlement;
    fn source(&mut self, inner: FileSource) -> Result<FileSource, NcError> {
        Ok(inner)
    }
    fn egress(&mut self, inner: FileSink) -> Result<FileSink, NcError> {
        Ok(inner)
    }
    fn dlq(&mut self, inner: FileSink) -> Result<FileSink, NcError> {
        Ok(inner)
    }
    fn storage(&mut self, inner: FsStorage) -> Result<FsStorage, NcError> {
        Ok(inner)
    }
    fn tick(&mut self, inner: Settlement) -> Result<Settlement, NcError> {
        Ok(inner)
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
