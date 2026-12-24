// lane: proof-compare
//! The comparison of a run with the oracle and its report (`proof-design.md` §9.2).

use super::args::EpochSelection;
use super::epochs::Epochs;
use super::image::Image;
use super::predict::PaymentModel;
use super::{ProofError, Scale, SuiteContext, SuiteReport};
use crate::wire::{RunConstants, SlotId};
use std::io::Read;

/// The outputs of the engine that are compared: a run directory, or a run in memory.
pub trait Subject {
    /// The ingress from its first byte, a trailing partial record included.
    fn ingress(&self) -> Result<Box<dyn Read + '_>, ProofError>;
    /// What the run committed.
    fn epochs(&self) -> &Epochs;
    /// The image of a committed epoch, `Err` in the inner result when the file found is no valid image of it (PROOF-475, PROOF-476).
    fn image(&mut self, epoch_id: u64) -> Result<Result<Image, String>, ProofError>;
    /// The egress file.
    fn egress(&self) -> Result<Vec<u8>, ProofError>;
    /// The DLQ file.
    fn dlq(&self) -> Result<Vec<u8>, ProofError>;
}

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
        /// The first slot that differs.
        slot: u32,
        /// What the slot is.
        id: SlotId,
        /// First differing field, or `reserved`.
        field: &'static str,
        /// Its first byte and the byte after its last.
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
}

impl Comparison {
    /// At least one epoch and the sinks were compared, nothing requested was missing, and nothing differed.
    pub fn passed(&self) -> bool {
        todo!()
    }
    /// The report of §9.2, with the records it names decoded from the subject's ingress.
    pub fn render(&self, subject: &dyn Subject) -> Result<String, ProofError> {
        self.render_with(subject, &|bytes| crate::wire::record::describe(&crate::wire::record::from_bytes(bytes)))
    }
    /// [`Comparison::render`] with the function that decodes a record as one line of text.
    pub fn render_with(&self, subject: &dyn Subject, describe: &dyn Fn(&[u8; 128]) -> String) -> Result<String, ProofError> {
        let _ = (subject, describe);
        todo!()
    }
}

/// What the comparison asks the id plan. [`RunConstants`] answers it in every run.
pub trait SlotPlan {
    /// As `RunConstants::slot_count`.
    fn slot_count(&self) -> u64;
    /// As `RunConstants::locate`.
    fn locate(&self, slot: u32) -> Option<SlotId>;
}

impl SlotPlan for RunConstants {
    fn slot_count(&self) -> u64 {
        RunConstants::slot_count(self)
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
pub fn compare_core(
    model: &mut dyn PaymentModel,
    plan: &dyn SlotPlan,
    subject: &mut dyn Subject,
    epochs: &EpochSelection,
) -> Result<Comparison, ProofError> {
    let _ = (model, plan, subject, epochs);
    todo!()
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
    let _ = (scale, hostile_kinds);
    todo!()
}

/// Enters the result of one case in the suite's report. A comparison that compared nothing fails its case.
pub fn judge(report: &mut SuiteReport, case: &OracleCase, comparison: &Comparison) {
    let _ = (report, case, comparison);
    todo!()
}

/// `attack oracle` (PROOF-231 to PROOF-236).
pub fn oracle(context: &SuiteContext) -> Result<SuiteReport, ProofError> {
    let _ = context;
    todo!()
}

#[cfg(test)]
pub(crate) mod fakes;
#[cfg(test)]
mod tests;
