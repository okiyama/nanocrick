// lane: proof-sim
//! The cases of a scale, planned from the run without faults (`proof-design.md` §3, §6.1 to §6.3). A larger scale
//! plans every case of the smaller ones under the same id.

use super::runner::{Baseline, StallPlan, SweepStream};
use crate::proof::{ProofError, Scale};
use nc_dst::case::Region;
use nc_dst::{SimWorld, SinkKind};
use std::path::PathBuf;
use std::time::Duration;

/// The streams of the crashes, torn writes and bit flips (PROOF-276, PROOF-277, PROOF-280, PROOF-281).
pub fn fault_streams(scale: Scale) -> Vec<&'static str> {
    let _ = scale;
    todo!()
}

/// The streams of the stalls, each with its partitions (PROOF-278 to PROOF-280).
pub fn stall_streams(scale: Scale) -> Vec<(&'static str, Vec<&'static [usize]>)> {
    let _ = scale;
    todo!()
}

/// A row of the table of §6.2.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub enum FlipRow {
    /// The older of two valid images.
    Older,
    /// The newer of two valid images.
    Newer,
    /// Each of two valid images.
    Both,
    /// The only valid image.
    Only,
}

impl FlipRow {
    /// The four rows.
    pub const ALL: [FlipRow; 4] = [FlipRow::Older, FlipRow::Newer, FlipRow::Both, FlipRow::Only];
    /// The position in the barrier list after which the flip is made, of `epochs` (PROOF-491).
    pub fn stop(self, epochs: u64) -> u64 {
        let _ = epochs;
        todo!()
    }
    /// The position the restart has to resume from after a stop at `stop`; `None` when it has to refuse
    /// (PROOF-288 to PROOF-290).
    pub fn restores(self, stop: u64) -> Option<u64> {
        let _ = stop;
        todo!()
    }
}

/// What a case does to a run.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum CaseKind {
    /// A crash after operation `op` has taken effect, in a run that started from the position `from`.
    Crash { from: u64, op: u64 },
    /// The write `op` torn after `at` bytes.
    TornWrite { op: u64, at: u64 },
    /// The header write `op` torn after `at` bytes.
    TornHeader { op: u64, at: u64 },
    /// One bit flipped in each image the row names; `pick` numbers the seeded bits of a region and row.
    Flip { row: FlipRow, region: Region, pick: u64 },
    /// A stall.
    Stall { partition: &'static [usize], stall: StallPlan },
}

/// One case.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Case {
    /// `<stream>:<kind>:<values>`; unique in the suite and the same at every scale.
    pub id: String,
    /// What it does.
    pub kind: CaseKind,
}

impl CaseKind {
    /// The kind of fault under which it is counted: `crash`, `torn write`, `torn header`, `flip <region> <row>`,
    /// `stall egress` or `stall dlq` (§6.5).
    pub fn fault(&self) -> String {
        todo!()
    }
}

/// Every kind of fault the suite has to land (PROOF-299).
pub fn required_faults() -> Vec<String> {
    todo!()
}

/// What the cases of a stream are planned from.
#[derive(Clone, Debug)]
pub struct Reference {
    /// The run without faults.
    pub baseline: Baseline,
    /// For a run restarted from epoch 1 and for one from the middle epoch: that position, and the storage
    /// operations of its restore and first commit (PROOF-283).
    pub restarts: Vec<(u64, u64)>,
}

/// Makes the reference runs of a stream.
pub fn reference(stream: &SweepStream, limit: Duration) -> Result<Reference, ProofError> {
    let _ = (stream, limit);
    todo!()
}

/// The crashes, torn writes, torn headers and bit flips of a stream (PROOF-282 to PROOF-287, PROOF-292, PROOF-490).
pub fn fault_cases(stream: &str, reference: &Reference, scale: Scale) -> Vec<Case> {
    let _ = (stream, reference, scale);
    todo!()
}

/// The 18 stalls of a stream in a partition, for the records the run without faults wrote (PROOF-295).
pub fn stall_cases(stream: &str, baseline: &Baseline, partition: &'static [usize]) -> Vec<Case> {
    let _ = (stream, baseline, partition);
    todo!()
}

/// A bit that was flipped.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Flipped {
    /// The image.
    pub path: PathBuf,
    /// The epoch id it held.
    pub epoch_id: u64,
}

/// Flips one bit of `region` in each image `row` names. Fewer entries than the row names images means that a flip
/// did not land: an image was missing or invalid, or the region is empty for this slot count.
pub fn flip(world: &SimWorld, row: FlipRow, region: Region, pick: u64, slot_count: u64) -> Vec<Flipped> {
    let _ = (world, row, region, pick, slot_count);
    todo!()
}

/// The records of a sink that a stall is placed at: the first, the middle and the last of `records` (PROOF-295).
pub fn places(records: u64) -> [u64; 3] {
    let _ = records;
    todo!()
}

/// The name of a sink in ids and counts.
pub fn sink_name(sink: SinkKind) -> &'static str {
    match sink {
        SinkKind::Egress => "egress",
        SinkKind::Dlq => "dlq",
    }
}
