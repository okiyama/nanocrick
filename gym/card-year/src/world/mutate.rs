// lane: world-mutate
//! `mutate` and its kinds (`world-design.md` §8, §11). The request type is in `request.rs`.

use super::files::FileFacts;
use super::{Applied, Manifest, MutationRequest, RecordCounts, WorldError, WorldParams, MUTATION_KINDS};
use nanocrick::WireRecord;
use std::path::Path;

#[cfg(test)]
pub(crate) mod fixture;
#[cfg(test)]
mod tests;

/// The kinds of §8.3; the discriminant is the kind number, which is also a component of the draw key (§8.2).
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
#[repr(u8)]
pub enum MutationKind {
    /// `duplicate_leg`.
    DuplicateLeg = 1,
    /// `duplicate_message`.
    DuplicateMessage = 2,
    /// `drop_leg`.
    DropLeg = 3,
    /// `swap_legs`.
    SwapLegs = 4,
    /// `swap_messages`.
    SwapMessages = 5,
    /// `split_by_tick`.
    SplitByTick = 6,
    /// `split_by_checkpoint`.
    SplitByCheckpoint = 7,
    /// `corrupt_record`.
    CorruptRecord = 8,
    /// `corrupt_tick`.
    CorruptTick = 9,
    /// `corrupt_checkpoint`.
    CorruptCheckpoint = 10,
    /// `clear_crc_flag`.
    ClearCrcFlag = 11,
    /// `amount_out_of_range`.
    AmountOutOfRange = 12,
    /// `unknown_kind`.
    UnknownKind = 13,
    /// `wrong_slot_kind`.
    WrongSlotKind = 14,
    /// `slot_out_of_plan`.
    SlotOutOfPlan = 15,
    /// `wrong_account`.
    WrongAccount = 16,
    /// `request_number_repeated`.
    RequestNumberRepeated = 17,
    /// `request_number_beyond_log`.
    RequestNumberBeyondLog = 18,
    /// `request_number_foreign`.
    RequestNumberForeign = 19,
    /// `orphan_clearing`.
    OrphanClearing = 20,
    /// `early_clearing`.
    EarlyClearing = 21,
    /// `bad_timestamp`.
    BadTimestamp = 22,
    /// `status_alert`.
    StatusAlert = 23,
    /// `status_poison`.
    StatusPoison = 24,
    /// `status_unknown`.
    StatusUnknown = 25,
    /// `reserved_nonzero`.
    ReservedNonzero = 26,
    /// `layout_unknown`.
    LayoutUnknown = 27,
    /// `layout_catalogue`.
    LayoutCatalogue = 28,
    /// `checkpoint_repeated`.
    CheckpointRepeated = 29,
    /// `control_nonzero`.
    ControlNonzero = 30,
    /// `wrong_issuer`.
    WrongIssuer = 31,
    /// `clearing_above_approval`.
    ClearingAboveApproval = 32,
    /// `drop_opening`.
    DropOpening = 33,
}

impl MutationKind {
    /// The kinds in table order.
    pub const ALL: [MutationKind; 33] = [MutationKind::DuplicateLeg, MutationKind::DuplicateMessage, MutationKind::DropLeg, MutationKind::SwapLegs, MutationKind::SwapMessages, MutationKind::SplitByTick, MutationKind::SplitByCheckpoint, MutationKind::CorruptRecord, MutationKind::CorruptTick, MutationKind::CorruptCheckpoint, MutationKind::ClearCrcFlag, MutationKind::AmountOutOfRange, MutationKind::UnknownKind, MutationKind::WrongSlotKind, MutationKind::SlotOutOfPlan, MutationKind::WrongAccount, MutationKind::RequestNumberRepeated, MutationKind::RequestNumberBeyondLog, MutationKind::RequestNumberForeign, MutationKind::OrphanClearing, MutationKind::EarlyClearing, MutationKind::BadTimestamp, MutationKind::StatusAlert, MutationKind::StatusPoison, MutationKind::StatusUnknown, MutationKind::ReservedNonzero, MutationKind::LayoutUnknown, MutationKind::LayoutCatalogue, MutationKind::CheckpointRepeated, MutationKind::ControlNonzero, MutationKind::WrongIssuer, MutationKind::ClearingAboveApproval, MutationKind::DropOpening];

    /// The kind number of §8.3, from 1.
    pub const fn number(self) -> u8 {
        self as u8
    }
    /// The kind's name in requests and manifests.
    pub const fn name(self) -> &'static str {
        MUTATION_KINDS[self as usize - 1]
    }
    /// The kind of a name, `None` for an unknown one (WORLD-130).
    pub fn from_name(name: &str) -> Option<MutationKind> {
        let _ = name;
        todo!()
    }
}

/// Applies `request` to the well-formed stream in `base_dir`, writes the mutated stream and its manifest
/// into `dir`, or finds them there, and returns the manifest (§8; WORLD-130 to WORLD-185, WORLD-226 to WORLD-232).
pub fn mutate(base_dir: &Path, dir: &Path, request: &MutationRequest) -> Result<Manifest, WorldError> {
    let _ = (base_dir, dir, request);
    todo!()
}

/// What the applications of a request make of a base stream, before anything is written.
#[derive(Clone, Debug, PartialEq)]
pub(crate) struct MutatedStream {
    /// The records of the mutated stream.
    pub records: Vec<WireRecord>,
    /// One entry per application, in table order and then by number.
    pub applied: Vec<Applied>,
    /// The `records_…` lines.
    pub counts: RecordCounts,
}

/// Chooses the targets of `request` on `base` and applies the edits (§8.2, §8.3). 64 for a request that
/// §8.1 refuses and for one with more applications than eligible targets.
pub(crate) fn mutate_records(
    base: &[WireRecord],
    params: &WorldParams,
    request: &MutationRequest,
) -> Result<MutatedStream, WorldError> {
    let _ = (base, params, request);
    todo!()
}

/// The manifest of a mutated stream whose file has these facts (§6.2). `request` is in table order.
pub(crate) fn mutated_manifest(
    base: &Manifest,
    request: &MutationRequest,
    stream: &MutatedStream,
    facts: FileFacts,
) -> Manifest {
    let _ = (base, request, stream, facts);
    todo!()
}

/// Whether `found` is the manifest that `mutate` was asked for (§5.4). `request` is in table order.
pub(crate) fn is_requested(base: &Manifest, request: &MutationRequest, found: &Manifest) -> bool {
    let _ = (base, request, found);
    todo!()
}
