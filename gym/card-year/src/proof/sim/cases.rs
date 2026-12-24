// lane: proof-sim
//! The cases of a scale, planned from the run without faults (`proof-design.md` §3, §6.1 to §6.3). A larger scale
//! plans every case of the smaller ones under the same id.

use super::runner::{baseline, baseline_gaps, is_tmp, run, Baseline, Ending, RunSetup, StallPlan, SweepStream, PARTITIONS};
use super::tally::Plan;
use crate::proof::{scale, ProofError, Scale};
use nanocrick::StopReason;
use nc_datagen::splitmix64_once;
use nc_dst::case::{flip_bit, valid_images, Region};
use nc_dst::world::{Method, OpEntry};
use nc_dst::{SimWorld, SinkKind};
use std::path::PathBuf;
use std::time::Duration;

/// The streams of the crashes, torn writes and bit flips (PROOF-276, PROOF-277, PROOF-280, PROOF-281).
// @spec NC-GYM-CARD-PROOF-276, NC-GYM-CARD-PROOF-277, NC-GYM-CARD-PROOF-280, NC-GYM-CARD-PROOF-281
pub fn fault_streams(scale: Scale) -> Vec<&'static str> {
    let mut streams = vec!["short"];
    if scale >= Scale::Release {
        streams.push("hostile-short");
    }
    if scale >= Scale::Long {
        streams.extend(["golden", "hostile"]);
    }
    streams
}

/// The lengths of the stalls, in ingress records (PROOF-295).
pub const STALL_LENGTHS: [u64; 3] = [1, 64, 100_000];

/// The streams of the stalls, each with its partitions (PROOF-278 to PROOF-280).
// @spec NC-GYM-CARD-PROOF-278, NC-GYM-CARD-PROOF-279, NC-GYM-CARD-PROOF-280
pub fn stall_streams(scale: Scale) -> Vec<(&'static str, Vec<&'static [usize]>)> {
    // `PARTITIONS` ends with the one that only the larger scales stall.
    let partitions = if scale >= Scale::Release { &PARTITIONS[..] } else { &PARTITIONS[..3] };
    let mut streams = vec![("dense-hostile", partitions.to_vec())];
    if scale >= Scale::Long {
        streams.push(("hostile", PARTITIONS.to_vec()));
    }
    streams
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
    /// The only valid image, the older one being gone.
    Only,
}

impl FlipRow {
    /// The four rows.
    pub const ALL: [FlipRow; 4] = [FlipRow::Older, FlipRow::Newer, FlipRow::Both, FlipRow::Only];
    /// The name in ids and counts.
    pub fn name(self) -> &'static str {
        match self {
            FlipRow::Older => "older",
            FlipRow::Newer => "newer",
            FlipRow::Both => "both",
            FlipRow::Only => "only",
        }
    }
    /// How many images it names.
    pub fn images(self) -> usize {
        1 + usize::from(self == FlipRow::Both)
    }
    /// The position the restart has to resume from after a stop at `stop`; `None` when it has to refuse
    /// (PROOF-288 to PROOF-290).
    pub fn restores(self, stop: u64) -> Option<u64> {
        match self {
            FlipRow::Older => Some(stop),
            FlipRow::Newer => Some(stop - 1),
            FlipRow::Both | FlipRow::Only => None,
        }
    }
}

/// The position of the middle epoch of `epochs`: every flip is made after it (PROOF-491), and one of the restarted
/// runs begins there (PROOF-283, PROOF-349).
// @spec NC-GYM-CARD-PROOF-491
pub fn middle(epochs: u64) -> u64 {
    epochs.div_ceil(2)
}

/// Removes the older of two images, so that one valid image is left whose epoch counts records in the sinks. After
/// the first commit one is left as well, but on a well-formed stream both sinks are still empty then.
// @spec NC-GYM-CARD-PROOF-491
pub fn remove_older(world: &SimWorld) -> Option<PathBuf> {
    let valid = valid_images(world);
    let (path, _) = valid.iter().min_by_key(|(_, header)| header.epoch_id).filter(|_| valid.len() == 2)?;
    world.lock().files.paths.remove(path).map(|_| path.clone())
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
        match self {
            CaseKind::Crash { .. } => "crash".into(),
            CaseKind::TornWrite { .. } => "torn write".into(),
            CaseKind::TornHeader { .. } => "torn header".into(),
            CaseKind::Flip { row, region, .. } => format!("flip {} {}", region_name(*region), row.name()),
            CaseKind::Stall { stall, .. } => format!("stall {}", sink_name(stall.sink)),
        }
    }
}

/// Every kind of fault the suite has to land (PROOF-299).
// @spec NC-GYM-CARD-PROOF-299
pub fn required_faults() -> Vec<String> {
    let flips = FlipRow::ALL.into_iter().flat_map(|row| Region::ALL.map(|region| CaseKind::Flip { row, region, pick: 0 }.fault()));
    let others = ["crash", "torn write", "torn header", "stall egress", "stall dlq"].map(str::to_owned);
    others.into_iter().chain(flips).collect()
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
// @spec NC-GYM-CARD-PROOF-489
pub fn reference(stream: &SweepStream, limit: Duration) -> Result<Reference, ProofError> {
    let baseline = baseline(stream, limit)?;
    let gaps = baseline_gaps(&baseline);
    if !gaps.is_empty() {
        return Err(ProofError::new(1, format!("{}: {}", stream.name, gaps.join("; "))));
    }
    let restarts = [1, middle(baseline.timeline.epochs.len() as u64)].into_iter().map(|from| Ok((from, first_commit_ends(stream, &baseline, from, limit)?))).collect::<Result<_, ProofError>>()?;
    Ok(Reference { baseline, restarts })
}

/// The epoch id of a position in the barrier list.
pub(in crate::proof) fn epoch_id(baseline: &Baseline, position: u64) -> u64 {
    baseline.timeline.epochs[position as usize - 1].epoch_id
}

/// Storage operations of the restore and the first commit of a run restarted from the position `from`.
fn first_commit_ends(stream: &SweepStream, baseline: &Baseline, from: u64, limit: Duration) -> Result<u64, ProofError> {
    let world = SimWorld::new();
    let setup = RunSetup { limit, ..RunSetup::new(stream, PARTITIONS[0]) };
    let ended = |ending: &Ending, stop| matches!(ending, Ending::Returned(report) if report.stop == stop);
    let id = epoch_id(baseline, from);
    let first = run(&world, &RunSetup { stop_at: Some(id), ..setup });
    let second = run(&world, &setup);
    if !ended(&first.ending, StopReason::StopAtEpoch(id)) || !ended(&second.ending, StopReason::EndOfStream) {
        return Err(ProofError::new(1, format!("{}: a run stopped at epoch {id} and restarted without a fault did not finish: {:?}, {:?}", stream.name, first.ending, second.ending)));
    }
    let log = &second.obs.log;
    // The second commit begins with the second question whether a target exists.
    let second_commit = log.iter().filter(|o| o.method == Method::Exists).nth(1);
    Ok(second_commit.map_or(log.len() as u64, |o| o.index))
}

/// The crashes, torn writes, torn headers and bit flips of a stream (PROOF-282 to PROOF-287, PROOF-292, PROOF-490).
// @spec NC-GYM-CARD-PROOF-282, NC-GYM-CARD-PROOF-283, NC-GYM-CARD-PROOF-284, NC-GYM-CARD-PROOF-286, NC-GYM-CARD-PROOF-287, NC-GYM-CARD-PROOF-292, NC-GYM-CARD-PROOF-490
pub fn fault_cases(stream: &str, reference: &Reference, scale: Scale) -> Vec<Case> {
    let log = &reference.baseline.log;
    let mut kinds: Vec<(String, CaseKind)> = Vec::new();
    kinds.extend(log.iter().map(|o| (format!("crash:{}", o.index), CaseKind::Crash { from: 0, op: o.index })));
    if scale >= Scale::Release {
        for &(from, ops) in &reference.restarts {
            kinds.extend((0..ops).map(|op| (format!("crash-from-{from}:{op}"), CaseKind::Crash { from, op })));
        }
    }
    for write in log.iter().filter(|o| o.method == Method::WriteAt) {
        let op = write.index;
        kinds.extend([1, write.length / 2, write.length - 1].map(|at| (format!("tear:{op}:{at}"), CaseKind::TornWrite { op, at })));
    }
    let step = scale::constants(scale).header_tear_step;
    for op in attacked_headers(log) {
        let lengths = (0..=128).step_by(step as usize).chain([4095]);
        kinds.extend(lengths.map(|at| (format!("tear-header:{op}:{at}"), CaseKind::TornHeader { op, at })));
    }
    let picks = picks(scale);
    for row in FlipRow::ALL {
        for region in Region::ALL {
            kinds.extend((0..picks).map(|pick| (format!("flip:{}:{}:{pick}", row.name(), region_name(region)), CaseKind::Flip { row, region, pick })));
        }
    }
    kinds.into_iter().map(|(id, kind)| Case { id: format!("{stream}:{id}"), kind }).collect()
}

/// The seeded bits of a region and row (PROOF-490).
fn picks(scale: Scale) -> u64 {
    match scale {
        Scale::Fast => 1,
        Scale::Release => 4,
        Scale::Long => 16,
    }
}

/// The kind under which a flip in a run directory is counted.
pub fn directory_fault(row: FlipRow) -> String {
    format!("flip in a run directory {}", row.name())
}

/// What the kind of a tear that left no trace in its file ends with; it is counted apart (PROOF-847).
pub const NO_TRACE: &str = " without a trace";

/// The group of a case in [`planned_faults`]: its stream and its kind of fault.
pub fn fault_group(stream: &str, kind: &str) -> String {
    format!("{stream}: {kind}")
}

/// How many faults of each kind the run without faults of a stream fixes. It is computed from the log and the scale
/// and not from the list of cases, so that a list cut short is noticed.
// @spec NC-GYM-CARD-PROOF-771, NC-GYM-CARD-PROOF-773
pub fn planned_faults(stream: &str, reference: &Reference, scale: Scale) -> Plan {
    let log = &reference.baseline.log;
    let mut crashes = log.len() as u64;
    if scale >= Scale::Release {
        crashes += reference.restarts.iter().map(|(_, ops)| ops).sum::<u64>();
    }
    let writes = log.iter().filter(|o| o.method == Method::WriteAt).count() as u64;
    // Three headers, each at the lengths from 0 to 128 and at 4,095.
    let lengths = 128 / u64::from(scale::constants(scale).header_tear_step) + 2;
    let mut plan = vec![("crash".to_owned(), crashes), ("torn write".to_owned(), 3 * writes), ("torn header".to_owned(), 3 * lengths)];
    for row in FlipRow::ALL {
        plan.extend(Region::ALL.map(|region| (CaseKind::Flip { row, region, pick: 0 }.fault(), picks(scale))));
        if stream == DIRECTORY_STREAM {
            plan.push((directory_fault(row), 1));
        }
    }
    plan.into_iter().map(|(kind, count)| (fault_group(stream, &kind), count)).collect()
}

/// The stalls of a stream in a number of partitions: three lengths at three records of each sink.
// @spec NC-GYM-CARD-PROOF-771
pub fn planned_stalls(stream: &str, partitions: usize) -> Plan {
    ["stall egress", "stall dlq"].map(|kind| (fault_group(stream, kind), 9 * partitions as u64)).into()
}

/// The stream whose flips are made in a run directory too.
pub const DIRECTORY_STREAM: &str = "short";

/// The header writes that are torn at a series of lengths: that of the second creation, whose survivor is an
/// epoch and not record 0, and those of the first two commits in place, one to each file (PROOF-285).
// @spec NC-GYM-CARD-PROOF-285
fn attacked_headers(log: &[OpEntry]) -> Vec<u64> {
    let headers = |created: bool| log.iter().filter(move |o| o.method == Method::WriteAt && o.offset == 0 && is_tmp(&o.path) == created).map(|o| o.index);
    headers(true).skip(1).take(1).chain(headers(false).take(2)).collect()
}

/// The name of a region in ids and counts.
fn region_name(region: Region) -> &'static str {
    match region {
        Region::Header => "header",
        Region::HeaderTail => "header-tail",
        Region::Slots => "slots",
        Region::SlotTail => "slot-tail",
        Region::Leaves => "leaves",
        Region::TrailerTail => "trailer-tail",
    }
}

/// The 18 stalls of a stream in a partition, for the records the run without faults wrote (PROOF-295).
// @spec NC-GYM-CARD-PROOF-295
pub fn stall_cases(stream: &str, baseline: &Baseline, partition: &'static [usize]) -> Vec<Case> {
    let partition_name = partition.iter().map(usize::to_string).collect::<Vec<_>>().join("-");
    let mut cases = Vec::new();
    for (sink, bytes) in [(SinkKind::Egress, &baseline.outputs.egress), (SinkKind::Dlq, &baseline.outputs.dlq)] {
        for length in STALL_LENGTHS {
            for (place, record) in ["first", "middle", "last"].into_iter().zip(places(bytes.len() as u64 / 128)) {
                let id = format!("{stream}:stall:{partition_name}:{}:{length}:{place}", sink_name(sink));
                cases.push(Case { id, kind: CaseKind::Stall { partition, stall: StallPlan { sink, record, length } } });
            }
        }
    }
    cases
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
// @spec NC-GYM-CARD-PROOF-292
pub fn flip(world: &SimWorld, row: FlipRow, region: Region, pick: u64, slot_count: u64) -> Vec<Flipped> {
    if region.range(slot_count).is_empty() {
        return Vec::new();
    }
    let mut valid = valid_images(world);
    valid.sort_by_key(|(_, header)| header.epoch_id);
    let targets = match (row, valid.len()) {
        (FlipRow::Older, 2) => &valid[..1],
        (FlipRow::Newer, 2) => &valid[1..],
        (FlipRow::Both, 2) | (FlipRow::Only, 1) => &valid[..],
        _ => return Vec::new(),
    };
    let seed = splitmix64_once(splitmix64_once(pick) ^ ((row as u64) << 8 | region as u64));
    let mut flipped = Vec::new();
    // `flip_bit` chooses among the images that are still valid; the newer one is flipped first.
    for (path, header) in targets.iter().rev() {
        let draw = splitmix64_once(seed ^ header.epoch_id);
        if flip_bit(world, row != FlipRow::Older, region, draw, slot_count).is_some() {
            flipped.push(Flipped { path: path.clone(), epoch_id: header.epoch_id });
        }
    }
    flipped
}

/// The records of a sink that a stall is placed at: the first, the middle and the last of `records` (PROOF-295).
// @spec NC-GYM-CARD-PROOF-295
pub fn places(records: u64) -> [u64; 3] {
    [0, records / 2, records.saturating_sub(1)]
}

/// The name of a sink in ids and counts.
pub fn sink_name(sink: SinkKind) -> &'static str {
    match sink {
        SinkKind::Egress => "egress",
        SinkKind::Dlq => "dlq",
    }
}
