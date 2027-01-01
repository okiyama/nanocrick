// lane: proof-compare
//! The comparison of a run with the oracle and its report (`proof-design.md` §9.2).

use super::args::EpochSelection;
use super::epochs::{EpochLine, Epochs};
use super::fixtures;
use super::image::Image;
use super::memory::{run_in_memory, MemoryRun};
use super::pool::{guarded, run_cases};
use super::predict::{self, read_error, Barrier, PaymentModel, Prediction, STATUS};
use super::{ProofError, Scale, Suite, SuiteContext, SuiteReport};
use crate::run::{error::IMAGE_FOREIGN, files, run_constants, Topology};
use crate::wire::record::{describe, from_bytes};
use crate::world::mutation_kinds;
use crate::wire::{fields, Field, RunConstants, SlotId, SlotKind, PROFILE_ID};
use nanocrick::abi::status;
use nanocrick::{SavepointHeader, WireRecord};
use std::collections::{BTreeMap, BTreeSet};
use std::fmt::Write;
use std::io::Read;
use std::sync::Arc;

/// The outputs of the engine that are compared: a run directory, or a run in memory.
pub trait Subject {
    /// The ingress from its first byte, a trailing partial record included.
    fn ingress(&self) -> Result<Box<dyn Read + '_>, ProofError>;
    /// What the run committed.
    fn epochs(&self) -> &Epochs;
    /// The image of a committed epoch, `Err` in the inner result when the file found is no valid image of it (PROOF-475, PROOF-476).
    fn image(&mut self, epoch_id: u64) -> Result<Result<Image, String>, ProofError>;
    /// Shows the image of a committed epoch to `look`. It exists no longer than that where the subject can see to it.
    fn with_image(&mut self, epoch_id: u64, look: &mut dyn FnMut(&Image) -> Looked) -> Result<Result<Looked, String>, ProofError> {
        Ok(self.image(epoch_id)?.map(|image| look(&image)))
    }
    /// The egress file.
    fn egress(&self) -> Result<Vec<u8>, ProofError>;
    /// The DLQ file.
    fn dlq(&self) -> Result<Vec<u8>, ProofError>;
}

/// What the comparison of one image found.
pub type Looked = Result<Option<Difference>, ProofError>;

/// Which of the two outputs.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum SinkName {
    /// Egress.
    Egress,
    /// Dead letters.
    Dlq,
}

/// The first difference; it ends the walk (§9.2; PROOF-223 to PROOF-229).
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Difference {
    /// A slot differs.
    Slot {
        /// The epoch id.
        epoch_id: u64,
        /// Ingress position of its CHECKPOINT.
        position: u64,
        /// The lowest slot that differs.
        slot: u32,
        /// What the slot is.
        id: SlotId,
        /// The field that holds the first differing byte, or `reserved`.
        field: &'static str,
        /// The field's first byte and the byte after its last; of reserved bytes, the first differing one alone.
        bytes: (usize, usize),
        /// The engine's value.
        engine: i128,
        /// The oracle's value.
        oracle: i128,
        /// Every slot that differs at this epoch.
        slots: Vec<u32>,
        /// Ingress positions of the last records addressed to the slot, at most eight, ascending.
        addressed: Vec<u64>,
        /// Position of the last effective TICK before the barrier.
        last_tick: Option<u64>,
    },
    /// The image's `state_root` is not that of the run's `epoch` line.
    StateRoot {
        /// The epoch id.
        epoch_id: u64,
    },
    /// The image found is not a valid one of its epoch.
    BadImage {
        /// The epoch id.
        epoch_id: u64,
        /// The file and what is wrong.
        detail: String,
    },
    /// Two `epoch` lines of one epoch differ in more than the mark and the life.
    EpochLines {
        /// The epoch id.
        epoch_id: u64,
    },
    /// The run committed an epoch that is not in the oracle's barrier list.
    NotABarrier {
        /// The epoch id.
        epoch_id: u64,
    },
    /// An offset of an `epoch` line is not the oracle's count at that barrier.
    Offset {
        /// The epoch id.
        epoch_id: u64,
        /// `ingress`, `egress` or `dead letters`.
        offset: &'static str,
        /// The run's.
        engine: u64,
        /// The oracle's; for `ingress`, the position of the barrier plus one.
        oracle: u64,
    },
    /// The header of the image is not the one in the run's `epoch` line.
    Header {
        /// The epoch id.
        epoch_id: u64,
        /// The first header field that differs.
        field: &'static str,
        /// Its first byte in the header and the byte after its last.
        bytes: (usize, usize),
    },
    /// The barrier timestamp in the header is not that of the CHECKPOINT record.
    Timestamp {
        /// The epoch id.
        epoch_id: u64,
        /// The image's.
        engine: u64,
        /// The record's.
        record: u64,
    },
    /// Only one of the two runs of a world set committed the epoch.
    OneRun {
        /// The epoch id.
        epoch_id: u64,
        /// The run that committed it.
        committed_by: worlds::Which,
    },
    /// Nothing differs, but the comparison did not have the savepoints its world set has.
    Savepoints {
        /// Whose slots were compared.
        compared: u64,
        /// Those of the set.
        required: u64,
    },
    /// A sink differs, a missing or an extra record included.
    Sink {
        /// Which.
        sink: SinkName,
        /// Index of the first differing record.
        index: u64,
        /// The engine's bytes there; fewer than 128, or none, at the end of its file.
        engine: Vec<u8>,
        /// The oracle's record there, `None` past its last.
        oracle: Option<Box<[u8; 128]>>,
        /// The ingress position the oracle derived it from.
        position: Option<u64>,
    },
}

/// The result of a comparison (§9.2). Nothing compared is not a pass: see [`Comparison::passed`].
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Comparison {
    /// Epoch ids whose slots were compared.
    pub compared: Vec<u64>,
    /// Requested epoch ids the run did not commit (PROOF-471).
    pub not_committed: Vec<u64>,
    /// Whether the sinks were compared over their whole length; `None` when they were not reached.
    pub sinks_whole: Option<bool>,
    /// Bytes after the last complete record of the ingress (PROOF-470).
    pub trailing_bytes: u64,
    /// The first difference.
    pub difference: Option<Difference>,
    /// The last epoch the run committed, when its directory holds no valid image of it (PROOF-732).
    pub lost: Option<u64>,
    /// Lines to print about what was compared, such as an image without a run tag (PROOF-538).
    pub notes: Vec<String>,
}

impl Comparison {
    /// Lists an epoch as compared, unless its image could not be read: then none of its slots were.
    // @spec NC-GYM-CARD-PROOF-737
    fn enter(&mut self, epoch_id: u64) {
        if !matches!(self.difference, Some(Difference::BadImage { .. })) {
            self.compared.push(epoch_id);
        }
    }
    /// At least one epoch and the sinks were compared, nothing requested was missing, and nothing differed.
    pub fn passed(&self) -> bool {
        !self.compared.is_empty() && self.sinks_whole.is_some() && self.not_committed.is_empty() && self.difference.is_none() && self.lost.is_none()
    }
    /// The report of §9.2, with the records it names decoded from the subject's ingress at the stream's rules version.
    pub fn render(&self, subject: &dyn Subject, rules_version: u32) -> Result<String, ProofError> {
        self.render_with(subject, &|bytes| describe(&from_bytes(bytes), rules_version))
    }
    /// [`Comparison::render`] with the function that decodes a record as one line of text.
    // @spec NC-GYM-CARD-PROOF-226, NC-GYM-CARD-PROOF-227, NC-GYM-CARD-PROOF-228, NC-GYM-CARD-PROOF-229, NC-GYM-CARD-PROOF-470, NC-GYM-CARD-PROOF-471
    pub fn render_with(&self, subject: &dyn Subject, describe: &dyn Fn(&[u8; 128]) -> String) -> Result<String, ProofError> {
        let mut lines = vec![format!("epochs compared: {}   ({})", self.compared.len(), list(&self.compared, usize::MAX))];
        lines.extend(self.notes.iter().cloned());
        lines.extend(self.not_committed.iter().map(|id| format!("epoch {id} was not committed by this run and is not compared")));
        if self.trailing_bytes > 0 {
            lines.push(format!("{} bytes follow the last complete record of the ingress", self.trailing_bytes));
        }
        match (&self.difference, self.sinks_whole) {
            (Some(d), _) => d.render(subject, describe, &mut lines)?,
            (None, Some(true)) => lines.push("egress and dead letters are equal over their whole length".into()),
            (None, Some(false)) => lines.push("egress and dead letters are equal up to the last committed epoch".into()),
            (None, None) => lines.push("egress and dead letters were not compared".into()),
        }
        lines.extend(self.lost.map(lost));
        Ok(lines.iter().fold(String::new(), |mut text, l| {
            let _ = writeln!(text, "{l}");
            text
        }))
    }
}

/// What is said about a run whose directory holds no valid image of its last epoch.
// @spec NC-GYM-CARD-PROOF-732
pub(super) fn lost(epoch_id: u64) -> String {
    format!("the run directory holds no valid image of epoch {epoch_id}, the last the run committed: its final state is lost")
}

/// Numbers separated by commas, at most `most` of them.
fn list<T: std::fmt::Display>(items: &[T], most: usize) -> String {
    let mut words: Vec<String> = items.iter().take(most).map(T::to_string).collect();
    if items.len() > most {
        words.push("…".into());
    }
    words.join(", ")
}

/// Slot ids printed of those that differ; their number is always printed.
const SLOTS_PRINTED: usize = 16;

impl SinkName {
    /// The name in reports, which is also that of the offset.
    const fn words(self) -> &'static str {
        match self {
            SinkName::Egress => "egress",
            SinkName::Dlq => "dead letters",
        }
    }
}

impl Difference {
    /// The difference in one line, with the value required and the value found.
    pub fn summary(&self) -> String {
        match self {
            Difference::Slot { epoch_id, slot, field, engine, oracle, .. } => {
                format!("epoch {epoch_id}, slot {slot}, {field}: required {oracle}, found {engine}")
            }
            Difference::StateRoot { epoch_id } => {
                format!("epoch {epoch_id}: the state_root of the image is not the one of the run's epoch line")
            }
            Difference::BadImage { epoch_id, detail } => format!("epoch {epoch_id}: no valid image of it: {detail}"),
            Difference::EpochLines { epoch_id } => format!("epoch {epoch_id}: two epoch lines of the run differ from each other"),
            Difference::NotABarrier { epoch_id } => {
                format!("epoch {epoch_id}: committed by the run, but the oracle accepts no CHECKPOINT with this id")
            }
            Difference::Offset { epoch_id, offset, engine, oracle } => {
                format!("epoch {epoch_id}, {offset} offset of the epoch line: required {oracle}, found {engine}")
            }
            Difference::Header { epoch_id, field, bytes } => {
                format!("epoch {epoch_id}: {field}, bytes {}..{} of the image's header, is not the one in the run's epoch line", bytes.0, bytes.1)
            }
            Difference::Timestamp { epoch_id, engine, record } => {
                format!("epoch {epoch_id}, barrier_timestamp_ns of the image's header: required {record}, found {engine}")
            }
            Difference::OneRun { epoch_id, committed_by } => format!("epoch {epoch_id}: committed by the {} of the two runs alone", committed_by.name()),
            Difference::Savepoints { compared, required } => format!("compared {compared} savepoints, required {required}"),
            Difference::Sink { sink, index, position, .. } => match position {
                Some(position) => format!("{}, record {index}, from ingress record {position}: not what the oracle expects", sink.words()),
                None => format!("{}, record {index}: the oracle expects no further record", sink.words()),
            },
        }
    }

    fn render(&self, subject: &dyn Subject, describe: &dyn Fn(&[u8; 128]) -> String, lines: &mut Vec<String>) -> Result<(), ProofError> {
        match self {
            Difference::Slot { epoch_id, position, slot, id, field, bytes, engine, oracle, slots, addressed, last_tick } => {
                let place = match *id {
                    SlotId::World => String::new(),
                    SlotId::Auth { account } | SlotId::Ledger { account } => format!(", account {account}"),
                    SlotId::Statement { account, cycle } => format!(", account {account}, cycle {cycle}"),
                    SlotId::Approval { account, request } => format!(", account {account}, request {request}"),
                };
                lines.push(format!("epoch {epoch_id} (record {position}), slot {slot}, {}{place}", id.kind().name()));
                lines.push(format!("field      {field}   bytes {}..{}", bytes.0, bytes.1));
                lines.push(format!("engine     {engine}"));
                lines.push(format!("oracle     {oracle}"));
                lines.push(format!("slots differing at this epoch: {}   ({})", slots.len(), list(slots, SLOTS_PRINTED)));
                lines.push(format!("records addressed to slot {slot}:{}", if addressed.is_empty() { " none" } else { "" }));
                let ingress = if addressed.is_empty() { vec![] } else { read_all(subject)? };
                for &p in addressed {
                    let record = record_at(&ingress, p).ok_or_else(|| ProofError::new(74, format!("ingress record {p} is gone")))?;
                    lines.push(format!("  {p}  {}", describe(record)));
                }
                let tick = last_tick.map_or("none".to_string(), |p| format!("record {p}"));
                lines.push(format!("last effective TICK before the barrier: {tick}"));
            }
            Difference::Sink { engine, oracle, .. } => {
                lines.push(self.summary());
                let found: Option<&[u8; 128]> = engine.as_slice().try_into().ok();
                lines.push(match (found, engine.len()) {
                    (Some(record), _) => format!("engine     {}", describe(record)),
                    (None, 0) => "engine     no record".into(),
                    (None, n) => format!("engine     {n} bytes, no complete record"),
                });
                lines.push(oracle.as_deref().map_or("oracle     no record".into(), |record| format!("oracle     {}", describe(record))));
                if let (Some(a), Some(b)) = (found, oracle.as_deref()) {
                    if let Some(byte) = first_difference(a, b) {
                        lines.push(format!("first differing byte {byte}"));
                    }
                }
            }
            _ => lines.push(self.summary()),
        }
        Ok(())
    }
}

fn first_difference(a: &[u8], b: &[u8]) -> Option<usize> {
    a.iter().zip(b).position(|(a, b)| a != b)
}

fn read_all(subject: &dyn Subject) -> Result<Vec<u8>, ProofError> {
    let mut bytes = Vec::new();
    subject.ingress()?.read_to_end(&mut bytes).map_err(|e| read_error("the ingress", &e))?;
    Ok(bytes)
}

fn record_at(ingress: &[u8], position: u64) -> Option<&[u8; 128]> {
    ingress.chunks_exact(128).nth(position as usize)?.try_into().ok()
}

/// What the comparison asks the id plan. [`RunConstants`] answers it in every run.
pub trait SlotPlan {
    /// As `RunConstants::slot_count`.
    fn slot_count(&self) -> u64;
    /// As `RunConstants::rules_version`: it says which bytes of a slot are fields.
    fn rules_version(&self) -> u32;
    /// As `RunConstants::locate`.
    fn locate(&self, slot: u32) -> Option<SlotId>;
}

impl SlotPlan for RunConstants {
    fn slot_count(&self) -> u64 {
        RunConstants::slot_count(self)
    }
    fn rules_version(&self) -> u32 {
        RunConstants::rules_version(self)
    }
    fn locate(&self, slot: u32) -> Option<SlotId> {
        RunConstants::locate(self, slot)
    }
}

/// Compares the selected epochs in ascending order, then the sinks (§9.2; PROOF-216 to PROOF-229). `model` is
/// fresh. An epoch id that is not in the barrier list is a usage error (PROOF-473).
pub fn compare_with(
    model: &mut dyn PaymentModel,
    constants: &RunConstants,
    subject: &mut dyn Subject,
    epochs: &EpochSelection,
) -> Result<Comparison, ProofError> {
    compare_core(model, constants, subject, epochs)
}

/// [`compare_with`] over any id plan.
// @spec NC-GYM-CARD-PROOF-220, NC-GYM-CARD-PROOF-221, NC-GYM-CARD-PROOF-225, NC-GYM-CARD-PROOF-471, NC-GYM-CARD-PROOF-472, NC-GYM-CARD-PROOF-473, NC-GYM-CARD-PROOF-561
pub fn compare_core(
    model: &mut dyn PaymentModel,
    plan: &dyn SlotPlan,
    subject: &mut dyn Subject,
    epochs: &EpochSelection,
) -> Result<Comparison, ProofError> {
    let slot_count = plan.slot_count();
    if model.slot_count() != slot_count {
        let message = format!("the oracle derives {} slots from the manifest's parameters, the id plan {slot_count}", model.slot_count());
        return Err(ProofError::new(1, message));
    }
    // Held whole: the subject is asked for images while the records are walked.
    let ingress = read_all(subject)?;
    let lines = Lines::of(subject.epochs());
    let wanted: Option<BTreeSet<u64>> = match epochs {
        // Which barrier is the last shows only at the end. The run's greatest epoch is that one, or the last
        // barrier was not committed, or the run committed an epoch that is no barrier.
        EpochSelection::Last => Some(lines.greatest().into_iter().collect()),
        EpochSelection::All => None,
        EpochSelection::Ids(ids) => Some(ids.iter().copied().collect()),
    };
    let mut c = Comparison { trailing_bytes: ingress.len() as u64 % 128, ..Comparison::default() };
    let mut expected = Expected::default();
    let mut ended = false;
    // The table of the oracle's last barrier so far, for `last`.
    let mut held = None;
    // The walk goes on after a difference: the barrier list decides whether the request was a valid one.
    for record in ingress.chunks_exact(128) {
        let record: &[u8; 128] = record.try_into().expect("128 bytes");
        if !expected.push(model, &mut ended, record) {
            continue;
        }
        let at = *expected.counts.last().expect("a barrier was entered");
        let id = at.barrier.epoch_id;
        if wanted.as_ref().is_some_and(|w| !w.contains(&id)) {
            continue;
        }
        if lines.get(id).is_empty() {
            c.not_committed.push(id);
        } else if c.difference.is_some() {
            // No later epoch is compared; those the run did not commit are still named.
            continue;
        } else if *epochs == EpochSelection::Last {
            held = Some((at, model.slots()));
        } else {
            c.difference = epoch_difference(plan, subject, &ingress, &expected.prediction, &lines, &at, &model.slots())?;
            c.enter(id);
        }
    }
    match epochs {
        EpochSelection::Ids(ids) => {
            if let Some(id) = ids.iter().find(|id| expected.at(**id).is_none()) {
                return Err(ProofError::usage(format!("--epochs: {id} is not the id of a barrier of this stream")));
            }
        }
        EpochSelection::Last => {
            let last = expected.counts.last().map(|at| at.barrier.epoch_id);
            match (last, held) {
                (Some(id), Some((at, table))) if at.barrier.epoch_id == id => {
                    c.difference = epoch_difference(plan, subject, &ingress, &expected.prediction, &lines, &at, &table)?;
                    c.enter(id);
                }
                (Some(id), _) if lines.get(id).is_empty() => c.not_committed.push(id),
                // The last barrier is committed and a greater epoch, too: `Lines::difference` reports that one.
                _ => {}
            }
        }
        EpochSelection::All => {}
    }
    if c.difference.is_none() {
        c.difference = lines.difference(&expected);
    }
    // Without a committed epoch no byte of the sinks is final.
    let greatest = lines.greatest().and_then(|id| expected.at(id));
    if let (None, Some(at)) = (&c.difference, greatest) {
        let whole = expected.counts.last() == Some(at);
        c.sinks_whole = Some(whole);
        c.difference = expected.sink_difference(SinkName::Egress, &subject.egress()?, (!whole).then_some(at.egress));
        if c.difference.is_none() {
            c.difference = expected.sink_difference(SinkName::Dlq, &subject.dlq()?, (!whole).then_some(at.dlq));
        }
    }
    Ok(c)
}

/// The oracle's counts at a barrier.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
struct Counts {
    barrier: Barrier,
    /// Egress records before it.
    egress: u64,
    /// Dead letters before it.
    dlq: u64,
}

impl Counts {
    /// The first offset of the line that is not the oracle's.
    // @spec NC-GYM-CARD-PROOF-474
    fn difference(&self, line: &EpochLine) -> Option<Difference> {
        [
            ("ingress", line.ingress, self.barrier.position + 1),
            (SinkName::Egress.words(), line.egress, self.egress),
            (SinkName::Dlq.words(), line.dlq, self.dlq),
        ]
        .into_iter()
        .find(|(_, engine, oracle)| engine != oracle)
        .map(|(offset, engine, oracle)| Difference::Offset { epoch_id: line.epoch_id, offset, engine, oracle })
    }
}

/// What the oracle expects of the stream read so far.
#[derive(Default)]
struct Expected {
    prediction: Prediction,
    counts: Vec<Counts>,
    egress: Vec<u8>,
    dlq: Vec<u8>,
}

/// A passed record as egress holds it: an alert with a new CRC.
pub(super) fn egress_form(model: &dyn PaymentModel, record: &[u8; 128]) -> [u8; 128] {
    let mut out = *record;
    out[STATUS] = status::ALERT;
    let crc = model.record_crc(&out);
    out[40..44].copy_from_slice(&crc.to_le_bytes());
    out
}

/// A rejected record as the dead letters hold it.
pub(super) fn dead_letter_form(record: &[u8; 128], dead: nc_gym_card_oracle::DeadLetter) -> [u8; 128] {
    let mut out = *record;
    out[45] = dead.op_index;
    out[46..48].copy_from_slice(&dead.reason.to_le_bytes());
    out
}

impl Expected {
    /// Takes the next record; whether it is a barrier. The output forms are those of `rules-design.md` §3.5.
    // @spec NC-GYM-CARD-PROOF-217, NC-GYM-CARD-PROOF-469
    fn push(&mut self, model: &mut dyn PaymentModel, ended: &mut bool, record: &[u8; 128]) -> bool {
        let outcome = self.prediction.push(model, ended, record);
        if outcome.egress {
            self.egress.extend_from_slice(&egress_form(model, record));
        }
        if let Some(dead) = outcome.dead_letter {
            self.dlq.extend_from_slice(&dead_letter_form(record, dead));
        }
        if outcome.checkpoint {
            let barrier = *self.prediction.barriers.last().expect("the barrier just entered");
            self.counts.push(Counts { barrier, egress: self.egress.len() as u64 / 128, dlq: self.dlq.len() as u64 / 128 });
        }
        outcome.checkpoint
    }
    fn at(&self, epoch_id: u64) -> Option<&Counts> {
        self.counts.iter().find(|c| c.barrier.epoch_id == epoch_id)
    }
    /// The first record of a sink file that is not the expected one, over the whole file or its first `records`.
    // @spec NC-GYM-CARD-PROOF-219, NC-GYM-CARD-PROOF-474
    fn sink_difference(&self, sink: SinkName, file: &[u8], records: Option<u64>) -> Option<Difference> {
        let expected = if sink == SinkName::Egress { &self.egress } else { &self.dlq };
        let upto = |bytes: &'_ [u8]| records.map_or(bytes.len(), |n| bytes.len().min(n as usize * 128));
        let (engine, oracle) = (&file[..upto(file)], &expected[..upto(expected)]);
        if engine == oracle {
            return None;
        }
        let index = first_difference(engine, oracle).unwrap_or(engine.len().min(oracle.len())) / 128;
        let at = |bytes: &[u8]| bytes.chunks(128).nth(index).unwrap_or(&[]).to_vec();
        let oracle = at(oracle).try_into().ok().map(Box::new);
        let position = oracle.as_ref().and_then(|_| match sink {
            SinkName::Egress => self.prediction.egress.get(index).copied(),
            SinkName::Dlq => self.prediction.dead_letters.get(index).map(|(p, _)| *p),
        });
        Some(Difference::Sink { sink, index: index as u64, engine: at(engine), oracle, position })
    }
}

/// The `epoch` lines of the run by epoch id, in file order within each.
struct Lines(BTreeMap<u64, Vec<EpochLine>>);

impl Lines {
    fn of(epochs: &Epochs) -> Lines {
        let mut lines: BTreeMap<u64, Vec<EpochLine>> = BTreeMap::new();
        for line in &epochs.epochs {
            lines.entry(line.epoch_id).or_default().push(line.clone());
        }
        Lines(lines)
    }
    fn get(&self, epoch_id: u64) -> &[EpochLine] {
        self.0.get(&epoch_id).map_or(&[], Vec::as_slice)
    }
    fn greatest(&self) -> Option<u64> {
        self.0.keys().next_back().copied()
    }
    /// Whether two lines of an epoch differ in more than the mark and the life.
    fn disagree(&self, epoch_id: u64) -> bool {
        let state = |l: &EpochLine| (l.ingress, l.egress, l.dlq, l.state_root, l.header);
        self.get(epoch_id).windows(2).any(|pair| state(&pair[0]) != state(&pair[1]))
    }
    /// What is wrong in the lines whichever epochs were asked for: an epoch committed twice with different
    /// content, one that is no barrier, and the offsets of the greatest, up to which the sinks are compared.
    fn difference(&self, expected: &Expected) -> Option<Difference> {
        for &epoch_id in self.0.keys() {
            if self.disagree(epoch_id) {
                return Some(Difference::EpochLines { epoch_id });
            }
            if expected.at(epoch_id).is_none() {
                return Some(Difference::NotABarrier { epoch_id });
            }
        }
        let greatest = self.greatest()?;
        expected.at(greatest)?.difference(self.get(greatest).first()?)
    }
}

/// Compares one committed epoch: its image, then its lines. `table` is the oracle's at the barrier.
// @spec NC-GYM-CARD-PROOF-218, NC-GYM-CARD-PROOF-223, NC-GYM-CARD-PROOF-476
fn epoch_difference(
    plan: &dyn SlotPlan,
    subject: &mut dyn Subject,
    ingress: &[u8],
    prediction: &Prediction,
    lines: &Lines,
    at: &Counts,
    table: &[u8],
) -> Result<Option<Difference>, ProofError> {
    let epoch_id = at.barrier.epoch_id;
    let size = plan.slot_count() as usize * 64;
    if table.len() != size {
        return Err(ProofError::new(1, format!("the oracle's table has {} bytes instead of {size}", table.len())));
    }
    match subject.with_image(epoch_id, &mut |image| image_difference(plan, image, ingress, prediction, lines, at, table))? {
        Ok(looked) => looked,
        Err(detail) => Ok(Some(Difference::BadImage { epoch_id, detail })),
    }
}

/// Compares the image of an epoch, then the lines of the run. `table` has as many bytes as the plan has slots.
fn image_difference(
    plan: &dyn SlotPlan,
    image: &Image,
    ingress: &[u8],
    prediction: &Prediction,
    lines: &Lines,
    at: &Counts,
    table: &[u8],
) -> Looked {
    let Barrier { position, epoch_id } = at.barrier;
    let size = table.len();
    let header = &image.header;
    if header.slot_count != plan.slot_count() || image.slots.len() != size || header.profile_id != PROFILE_ID {
        let message = format!(
            "the image of epoch {epoch_id} has {} slots in {} bytes and profile {:#06x}, the run {} slots and profile {PROFILE_ID:#06x}",
            header.slot_count,
            image.slots.len(),
            header.profile_id,
            plan.slot_count()
        );
        return Err(ProofError { exit: 65, code: Some(IMAGE_FOREIGN), message });
    }
    if header.epoch_id != epoch_id {
        let detail = format!("the image is of epoch {}", header.epoch_id);
        return Ok(Some(Difference::BadImage { epoch_id, detail }));
    }
    let slots: Vec<u32> = image.slots.chunks_exact(64).zip(table.chunks_exact(64)).zip(0..).filter(|((a, b), _)| a != b).map(|(_, i)| i).collect();
    if let Some(&slot) = slots.first() {
        let range = slot as usize * 64..slot as usize * 64 + 64;
        let engine: &[u8; 64] = image.slots[range.clone()].try_into().expect("64 bytes");
        let oracle: &[u8; 64] = table[range].try_into().expect("64 bytes");
        let id = plan.locate(slot).ok_or_else(|| ProofError::new(1, format!("the id plan does not know slot {slot}")))?;
        let byte = first_difference(engine, oracle).expect("the slot differs");
        let (field, bytes, engine, oracle) = match differing_field(id.kind(), byte, plan.rules_version(), engine, oracle) {
            Some(f) => (f.name, (f.offset, f.offset + f.width), f.read(engine), f.read(oracle)),
            None => ("reserved", (byte, byte + 1), engine[byte] as i128, oracle[byte] as i128),
        };
        return Ok(Some(Difference::Slot {
            epoch_id,
            position,
            slot,
            id,
            field,
            bytes,
            engine,
            oracle,
            slots,
            addressed: addressed(ingress, position, slot),
            last_tick: last_effective_tick(ingress, prediction, table),
        }));
    }
    if lines.disagree(epoch_id) {
        return Ok(Some(Difference::EpochLines { epoch_id }));
    }
    let line = &lines.get(epoch_id)[0];
    if header.state_root != line.state_root {
        return Ok(Some(Difference::StateRoot { epoch_id }));
    }
    Ok(at.difference(line).or_else(|| header_difference(header, line, at, ingress)))
}

/// The field that holds the first differing byte of two slots, `None` for a reserved byte. Of two fields in the same bytes
/// it is the one whose values differ, and where both do, the one with the lower bits.
// @spec NC-GYM-CARD-PROOF-226, NC-GYM-CARD-PROOF-1177
fn differing_field(kind: SlotKind, byte: usize, rules_version: u32, a: &[u8; 64], b: &[u8; 64]) -> Option<&'static Field> {
    fields(kind, rules_version).iter().find(|f| f.range().contains(&byte) && f.read(a) != f.read(b))
}

/// Compares the header of an image with the run's line, the oracle's counts and the CHECKPOINT record.
// @spec NC-GYM-CARD-PROOF-735, NC-GYM-CARD-PROOF-736, NC-GYM-CARD-PROOF-739
fn header_difference(header: &SavepointHeader, line: &EpochLine, at: &Counts, ingress: &[u8]) -> Option<Difference> {
    let Barrier { position, epoch_id } = at.barrier;
    let found: [u8; 128] = nc_abi::bytemuck::cast(*header);
    if let Some(byte) = found.iter().zip(&line.header).position(|(a, b)| a != b) {
        let next = HEADER_FIELDS.partition_point(|(_, start)| *start <= byte);
        let (field, start) = HEADER_FIELDS[next - 1];
        let end = HEADER_FIELDS.get(next).map_or(128, |f| f.1);
        return Some(Difference::Header { epoch_id, field, bytes: (start, end) });
    }
    if let Some(difference) = at.difference(&EpochLine::from_header(line.mark, line.life, header)) {
        return Some(difference);
    }
    let record = record_at(ingress, position).expect("the barrier is a record of the ingress");
    let record = u64::from_le_bytes(record[8..16].try_into().expect("8 bytes"));
    let engine = header.barrier_timestamp_ns;
    (engine != record).then_some(Difference::Timestamp { epoch_id, engine, record })
}

/// The fields of the savepoint header and their first bytes.
const HEADER_FIELDS: [(&str, usize); 17] = [
    ("magic", 0),
    ("layout_version", 8),
    ("header_size", 10),
    ("slot_size", 12),
    ("profile_id", 14),
    ("chunk_size", 16),
    ("chunk_count", 20),
    ("slot_count", 24),
    ("epoch_id", 32),
    ("ingress_record_offset", 40),
    ("egress_record_offset", 48),
    ("dlq_record_offset", 56),
    ("state_root", 64),
    ("barrier_timestamp_ns", 96),
    ("slab_write_offset", 104),
    ("reserved", 112),
    ("header_crc32", 124),
];

/// Positions of the last eight records before `position` whose `domain_id` names the slot. A control record
/// with the `domain_id` 0 every control record has is addressed to no slot.
// @spec NC-GYM-CARD-PROOF-228
fn addressed(ingress: &[u8], position: u64, slot: u32) -> Vec<u64> {
    let mut found: Vec<u64> = ingress[..position as usize * 128]
        .chunks_exact(128)
        .enumerate()
        .rev()
        .filter(|(_, r)| r[16..20] == slot.to_le_bytes())
        .filter(|(_, r)| slot != 0 || ![status::TICK, status::END_OF_STREAM, status::CHECKPOINT].contains(&r[STATUS]))
        .map(|(p, _)| p as u64)
        .take(8)
        .collect();
    found.reverse();
    found
}

/// The accepted TICK that set `WORLD.last_settle_ns`, bytes 8 to 15 of the oracle's table: the first with that
/// timestamp, since a later one with the same is not effective (`rules-design.md` §6.1). 0 is "none yet".
fn last_effective_tick(ingress: &[u8], prediction: &Prediction, table: &[u8]) -> Option<u64> {
    let last = &table[8..16];
    if last == [0; 8] {
        return None;
    }
    prediction.ticks.iter().copied().find(|&p| record_at(ingress, p).is_some_and(|r| r[8..16] == *last))
}

/// One comparison of `attack oracle` (§3, last table).
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct OracleCase {
    /// The case id of `--case`.
    pub id: String,
    /// The fixture whose parameters and mutations make the stream.
    pub fixture: String,
    /// A seed in place of the fixture's.
    pub seed: Option<u64>,
    /// The epochs compared.
    pub epochs: EpochSelection,
}

/// The cases of `attack oracle` at a scale. `hostile_kinds` is `fixtures::hostile_kinds()`.
pub fn cases(scale: Scale, hostile_kinds: &[String]) -> Vec<OracleCase> {
    let case = |fixture: &str, epochs| OracleCase { id: fixture.into(), fixture: fixture.into(), seed: None, epochs };
    let mut cases: Vec<OracleCase> =
        ["short", "hostile-short", "golden", "hostile", "dense"].map(|f| case(f, EpochSelection::All)).into();
    if scale >= Scale::Release {
        cases.extend(hostile_kinds.iter().map(|f| case(f, EpochSelection::All)));
        cases.push(case("dense-hostile", EpochSelection::All));
        cases.push(case("slice", if scale == Scale::Long { EpochSelection::All } else { EpochSelection::Last }));
    }
    if scale == Scale::Long {
        cases.extend(FURTHER_SEEDS.map(|seed| OracleCase { id: format!("golden-seed-{seed}"), seed: Some(seed), ..case("golden", EpochSelection::All) }));
    }
    cases
}

/// The cases over the fixtures of the rules versions 2 to 5 at a scale. `hostile_kinds` is [`hostile_payment_kinds`].
// @spec NC-GYM-CARD-PROOF-1083, NC-GYM-CARD-PROOF-1221, NC-GYM-CARD-PROOF-1222, NC-GYM-CARD-PROOF-1264, NC-GYM-CARD-PROOF-1265
pub fn payment_fixture_cases(scale: Scale, hostile_kinds: &[String]) -> Vec<OracleCase> {
    let case = |id: String, fixture: &str, seed| OracleCase { id, fixture: fixture.to_owned(), seed, epochs: EpochSelection::All };
    let whole = |name: &str| case(name.to_owned(), name, None);
    let of_every_scale = ["payments", "hostile-payments", "fees", "hostile-fees", "expiry", "hostile-expiry", "limits", "hostile-limits"];
    let mut cases: Vec<OracleCase> = of_every_scale.map(whole).into();
    if scale != Scale::Fast {
        cases.extend(hostile_kinds.iter().map(|name| whole(name)));
        cases.push(whole(fixtures::LATE_CLEARINGS));
        cases.extend(fixtures::hostile_limits_kinds().iter().map(|name| whole(name)));
    }
    if scale == Scale::Long {
        cases.extend(FURTHER_SEEDS.map(|seed| case(format!("payments-seed-{seed}"), "payments", Some(seed))));
    }
    cases
}

/// The fixtures `hostile-payments-<kind>`: one for each mutation kind that only rules version 2 has.
pub fn hostile_payment_kinds() -> Vec<String> {
    let before = mutation_kinds(1);
    mutation_kinds(2).iter().filter(|kind| !before.contains(kind)).map(|kind| format!("hostile-payments-{kind}")).collect()
}

/// The seeds of the ten further streams of the long scale (PROOF-236).
const FURTHER_SEEDS: [u64; 10] = [9_001, 9_002, 9_003, 9_004, 9_005, 9_006, 9_007, 9_008, 9_009, 9_010];

/// The assertion of the suite `oracle`, which has no condition: its floor is the number of cases.
const AGREES: &str = "engine and oracle agree at every requested barrier and in both sinks";

/// A failure of a case, with the command that runs it alone.
fn failure(scale: Scale, id: &str, what: &str) -> String {
    format!("case {}: {what}; again: card-year attack oracle --scale {} --case {}", id, scale.name(), id)
}

/// Enters the result of one case in the suite's report and raises the floor of the assertion by that case. A
/// comparison that compared nothing fails its case.
// @spec NC-GYM-CARD-PROOF-933
pub fn judge(report: &mut SuiteReport, case: &OracleCase, comparison: &Comparison) {
    let passed = comparison.passed();
    *(if passed { &mut report.cases_passed } else { &mut report.cases_failed }) += 1;
    report.notes.push(format!("{}: {} epochs compared", case.id, comparison.compared.len()));
    let scale = report.scale;
    report.count(AGREES).floor += 1;
    report.assert(AGREES, passed, || {
        let what = match &comparison.difference {
            Some(d) => Some(d.summary()),
            None => None,
        };
        let missing = (!comparison.not_committed.is_empty()).then(|| format!("not committed: epochs {}", list(&comparison.not_committed, usize::MAX)));
        // A difference ends the comparison; the number of savepoints is none, and the epochs that lack say why it is short.
        let missing = missing.filter(|_| matches!(comparison.difference, None | Some(Difference::Savepoints { .. })));
        let what: Vec<String> = what.into_iter().chain(missing).collect();
        let what = if what.is_empty() { "nothing was compared".to_owned() } else { what.join("; ") };
        failure(scale, &case.id, &what)
    });
}

/// `attack oracle` (PROOF-231 to PROOF-236).
// @spec NC-GYM-CARD-PROOF-231, NC-GYM-CARD-PROOF-232, NC-GYM-CARD-PROOF-233, NC-GYM-CARD-PROOF-234, NC-GYM-CARD-PROOF-235, NC-GYM-CARD-PROOF-236
pub fn oracle(context: &SuiteContext) -> Result<SuiteReport, ProofError> {
    let edges = |context| payments::attack(context, &payments::CardYear { binary: context.binary.clone(), scratch: context.scratch.clone() });
    if context.case.as_ref().is_some_and(|id| payments::case_ids().contains(id)) {
        return edges(context);
    }
    let mut report = oracle_with(context, stream_cases(context.scale), &|case| run_case(context, case))?;
    if context.case.is_none() {
        report.merge(edges(context)?);
    }
    Ok(report)
}

/// Every case over a stream of a fixture or a world set at a scale, in the order they are handed out: the longest first.
fn stream_cases(scale: Scale) -> Vec<OracleCase> {
    let mut all = worlds::world_cases(scale);
    all.extend(cases(scale, &fixtures::hostile_kinds()));
    all.extend(payment_fixture_cases(scale, &hostile_payment_kinds()));
    all
}

/// What a case gives: its comparison and the text of it.
type Compared = Result<(Comparison, String), ProofError>;

/// [`oracle`] over any cases and any way to run one. A case that ends with an error is a failed case, and the
/// others are still reported.
// @spec NC-GYM-CARD-PROOF-413, NC-GYM-CARD-PROOF-416, NC-GYM-CARD-PROOF-458, NC-GYM-CARD-PROOF-524, NC-GYM-CARD-PROOF-738
fn oracle_with(context: &SuiteContext, mut cases: Vec<OracleCase>, run: &(dyn Fn(&OracleCase) -> Compared + Sync)) -> Result<SuiteReport, ProofError> {
    if let Some(id) = &context.case {
        cases.retain(|c| c.id == *id);
        if cases.is_empty() {
            return Err(ProofError::usage(format!("the suite oracle has no case {id} at the scale {}", context.scale.name())));
        }
    }
    let mut report = SuiteReport::new(Suite::Oracle, context.scale);
    report.single_case = context.case.is_some();
    let ran = cases.len() as u64;
    // The pool gives the results back in the order of the cases, so the report does not depend on the threads.
    for (case, result) in run_cases(cases, |case| (case.clone(), guarded(|| run(&case)))) {
        match result {
            Ok((comparison, text)) => {
                judge(&mut report, &case, &comparison);
                if !comparison.passed() {
                    report.notes.push(text);
                }
            }
            Err(e) => {
                report.cases_failed += 1;
                report.failures.push(failure(report.scale, &case.id, &e.to_string()));
            }
        }
    }
    // What was run, not what was judged: a case that never reached its judgement leaves the assertion below this.
    report.floor(AGREES, ran);
    Ok(report)
}

/// Runs the stream of a case in memory and compares the run; the comparison and its report.
fn run_case(context: &SuiteContext, case: &OracleCase) -> Compared {
    run_case_with(context, case, &worlds::CardYearPipeline)
}

/// [`run_case`] with the way the pipeline is put together, where the case is one of a world set at every barrier.
fn run_case_with(context: &SuiteContext, case: &OracleCase, assembly: &dyn worlds::Assembly) -> Compared {
    if let Some(required) = worlds::required_savepoints(case) {
        let mut params = worlds::world_params(&case.fixture).ok_or_else(|| ProofError::usage(format!("no world set {}", case.fixture)))?;
        params.seed = case.seed.unwrap_or(params.seed);
        return worlds::run_world(&params, &context.scratch.join(format!("oracle-{}", case.id)), required, assembly);
    }
    let mut fixture = fixtures::fixture(&case.fixture).ok_or_else(|| ProofError::usage(format!("no fixture {}", case.fixture)))?;
    if let Some(seed) = case.seed {
        fixture.params.seed = seed;
    }
    let dir = context.scratch.join(format!("oracle-{}", case.id));
    let manifest = fixtures::make(&fixture, &dir)?;
    let path = dir.join(files::INGRESS);
    let ingress = std::fs::read(&path).map_err(|e| read_error(&path.display().to_string(), &e))?;
    let records: Arc<[WireRecord]> = ingress.chunks_exact(128).map(|r| from_bytes(r.try_into().expect("128 bytes"))).collect();
    let run = run_in_memory(&manifest, records, &Topology::default(), true)?;
    let mut subject = InMemory { ingress, run };
    let comparison = compare_with(&mut predict::model(&manifest)?, &run_constants(&manifest)?, &mut subject, &case.epochs)?;
    let text = comparison.render(&subject, manifest.rules_version())?;
    Ok((comparison, text))
}

/// A run in memory as the subject of a comparison.
struct InMemory {
    ingress: Vec<u8>,
    run: MemoryRun,
}

impl Subject for InMemory {
    fn ingress(&self) -> Result<Box<dyn Read + '_>, ProofError> {
        Ok(Box::new(self.ingress.as_slice()))
    }
    fn epochs(&self) -> &Epochs {
        &self.run.epochs
    }
    fn image(&mut self, epoch_id: u64) -> Result<Result<Image, String>, ProofError> {
        let found = self.run.images.iter().find(|(id, _)| *id == epoch_id);
        Ok(found.map(|(_, image)| image.clone()).ok_or_else(|| "the run in memory kept none".into()))
    }
    fn egress(&self) -> Result<Vec<u8>, ProofError> {
        Ok(self.run.egress.clone())
    }
    fn dlq(&self) -> Result<Vec<u8>, ProofError> {
        Ok(self.run.dlq.clone())
    }
}

pub(crate) mod handover;
pub mod payments;
pub(crate) mod worlds;
#[cfg(test)]
pub(crate) mod fakes;
#[cfg(test)]
mod tests;
