// lane: world-mutate
//! `mutate` and its kinds (`world-design.md` §8, §11). The request type is in `request.rs`.

use super::draw::{Concern, Draws};
use super::files::{inspect_target, read_stream, write_manifest, FileFacts, Files, OsFiles, StreamWriter, Target};
use super::{
    Applied, Derivation, Kind, Manifest, MutationRequest, RecordCounts, Rules, WorldError, WorldParams, GENERATOR_VERSION,
    MUTATION_KINDS,
};
use crate::run::files::{INGRESS, MANIFEST};
use crate::wire::record::from_bytes;
use nanocrick::WireRecord;
use std::path::Path;

mod edit;
mod targets;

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
    /// `payment_repeated`, the first kind that rules version 1 does not have.
    PaymentRepeated = 34,
    /// `payment_numbers_exchanged`.
    PaymentNumbersExchanged = 35,
    /// `payment_number_ahead`.
    PaymentNumberAhead = 36,
    /// `payment_number_unusable`.
    PaymentNumberUnusable = 37,
    /// `payment_amount_out_of_range`.
    PaymentAmountOutOfRange = 38,
    /// `payment_wrong_account`.
    PaymentWrongAccount = 39,
    /// `payment_bad_timestamp`.
    PaymentBadTimestamp = 40,
    /// `payment_after_tick`.
    PaymentAfterTick = 41,
    /// `payment_before_opening`.
    PaymentBeforeOpening = 42,
    /// `payment_without_opening`.
    PaymentWithoutOpening = 43,
    /// `payment_before_statement`.
    PaymentBeforeStatement = 44,
    /// `payment_flood`.
    PaymentFlood = 45,
    /// `clearing_after_expiry`, the first kind that rules version 3 does not have.
    ClearingAfterExpiry = 46,
    /// `limit_repeated`, the first kind that rules version 4 does not have.
    LimitRepeated = 47,
    /// `limit_changed`.
    LimitChanged = 48,
    /// `limit_out_of_range`.
    LimitOutOfRange = 49,
    /// `limit_bad_timestamp`.
    LimitBadTimestamp = 50,
    /// `limit_payload_nonzero`.
    LimitPayloadNonzero = 51,
    /// `limit_before_opening`.
    LimitBeforeOpening = 52,
    /// `request_repeated_after_limit`.
    RequestRepeatedAfterLimit = 53,
}

impl MutationKind {
    /// The kinds in table order.
    pub const ALL: [MutationKind; 53] = [MutationKind::DuplicateLeg, MutationKind::DuplicateMessage, MutationKind::DropLeg, MutationKind::SwapLegs, MutationKind::SwapMessages, MutationKind::SplitByTick, MutationKind::SplitByCheckpoint, MutationKind::CorruptRecord, MutationKind::CorruptTick, MutationKind::CorruptCheckpoint, MutationKind::ClearCrcFlag, MutationKind::AmountOutOfRange, MutationKind::UnknownKind, MutationKind::WrongSlotKind, MutationKind::SlotOutOfPlan, MutationKind::WrongAccount, MutationKind::RequestNumberRepeated, MutationKind::RequestNumberBeyondLog, MutationKind::RequestNumberForeign, MutationKind::OrphanClearing, MutationKind::EarlyClearing, MutationKind::BadTimestamp, MutationKind::StatusAlert, MutationKind::StatusPoison, MutationKind::StatusUnknown, MutationKind::ReservedNonzero, MutationKind::LayoutUnknown, MutationKind::LayoutCatalogue, MutationKind::CheckpointRepeated, MutationKind::ControlNonzero, MutationKind::WrongIssuer, MutationKind::ClearingAboveApproval, MutationKind::DropOpening, MutationKind::PaymentRepeated, MutationKind::PaymentNumbersExchanged, MutationKind::PaymentNumberAhead, MutationKind::PaymentNumberUnusable, MutationKind::PaymentAmountOutOfRange, MutationKind::PaymentWrongAccount, MutationKind::PaymentBadTimestamp, MutationKind::PaymentAfterTick, MutationKind::PaymentBeforeOpening, MutationKind::PaymentWithoutOpening, MutationKind::PaymentBeforeStatement, MutationKind::PaymentFlood, MutationKind::ClearingAfterExpiry, MutationKind::LimitRepeated, MutationKind::LimitChanged, MutationKind::LimitOutOfRange, MutationKind::LimitBadTimestamp, MutationKind::LimitPayloadNonzero, MutationKind::LimitBeforeOpening, MutationKind::RequestRepeatedAfterLimit];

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
        let i = MUTATION_KINDS.iter().position(|k| *k == name)?;
        Some(MutationKind::ALL[i])
    }
}

/// Applies `request` to the well-formed stream in `base_dir`, writes the mutated stream and its manifest
/// into `dir`, or finds them there, and returns the manifest (§8; WORLD-130 to WORLD-185, WORLD-226 to WORLD-232).
// @spec NC-GYM-CARD-WORLD-135
pub fn mutate(base_dir: &Path, dir: &Path, request: &MutationRequest) -> Result<Manifest, WorldError> {
    mutate_with(&mut OsFiles, base_dir, dir, request)
}

/// As [`mutate`], writing through the given seam (§5.4). The order of the checks is that of §8.1.
// @spec NC-GYM-CARD-WORLD-130, NC-GYM-CARD-WORLD-134, NC-GYM-CARD-WORLD-226, NC-GYM-CARD-WORLD-227, NC-GYM-CARD-WORLD-228, NC-GYM-CARD-WORLD-229, NC-GYM-CARD-WORLD-230
pub(crate) fn mutate_with(
    files: &mut dyn Files,
    base_dir: &Path,
    dir: &Path,
    request: &MutationRequest,
) -> Result<Manifest, WorldError> {
    let request = request.canonical()?;
    let (base, stream) = read_base(base_dir)?;
    match inspect_target(dir, &|found| is_requested(&base, &request, found))? {
        Target::Done(found) => return Ok(found),
        Target::Write => {}
    }
    let mutated = mutate_records(&stream, &base.params, &request)?;

    let mut out = StreamWriter::create(files, dir)?;
    for record in &mutated.records {
        if let Err(e) = out.push(record) {
            out.abandon();
            return Err(e);
        }
    }
    let facts = out.finish()?;
    let manifest = mutated_manifest(&base, &request, &mutated, facts);
    write_manifest(files, dir, &manifest)?;
    Ok(manifest)
}

/// The manifest of a base that §8.1, step 2 accepts, and the records whose length and hash it was accepted for.
// @spec NC-GYM-CARD-WORLD-132, NC-GYM-CARD-WORLD-320
pub(crate) fn read_base(base_dir: &Path) -> Result<(Manifest, Vec<WireRecord>), WorldError> {
    let refuse = |why: &str| Err(WorldError::new(65, format!("the base {} {why}", base_dir.display())));
    let base = Manifest::read(&base_dir.join(MANIFEST))?;
    if base.kind() != Kind::WellFormed {
        return refuse("is not of kind well-formed");
    }
    if base.generator_version != GENERATOR_VERSION || matches!(base.params.rules, Rules::Unknown(_)) {
        return refuse("has another generator or rules version than this program");
    }
    let (bytes, facts) = read_stream(&base_dir.join(INGRESS))?;
    if (facts.bytes, facts.sha256) != (base.ingress_bytes, base.ingress_sha256) {
        return refuse("has a stream that differs from its manifest in length or SHA-256");
    }
    let records = bytes.as_chunks::<128>().0.iter().map(from_bytes).collect();
    Ok((base, records))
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
/// §8.1 refuses and for one with more applications than eligible targets; 65 for a base without the
/// structure of a well-formed stream.
// @spec NC-GYM-CARD-WORLD-133, NC-GYM-CARD-WORLD-136, NC-GYM-CARD-WORLD-137, NC-GYM-CARD-WORLD-138, NC-GYM-CARD-WORLD-139, NC-GYM-CARD-WORLD-140, NC-GYM-CARD-WORLD-141, NC-GYM-CARD-WORLD-148, NC-GYM-CARD-WORLD-231, NC-GYM-CARD-WORLD-393
pub(crate) fn mutate_records(
    base: &[WireRecord],
    params: &WorldParams,
    request: &MutationRequest,
) -> Result<MutatedStream, WorldError> {
    let request = request.canonical()?;
    let index = targets::Index::new(base, params)?;
    let mut edits = edit::Edits::new(&index);
    let mut touched = vec![false; base.len()];
    let mut applied = Vec::new();
    for (name, count) in &request.kinds {
        let kind = MutationKind::from_name(name).ok_or_else(|| WorldError::new(64, format!("unknown kind {name}")))?;
        let mut eligible = index.targets(kind);
        for application in 0..*count {
            eligible.retain(|t| t.touches().all(|at| !touched[at]));
            if eligible.is_empty() {
                let why = format!("{name}: {count} applications requested, and no target is left for number {application}");
                return Err(WorldError::new(64, why));
            }
            let key = [u64::from(kind.number()), u64::from(application)];
            let mut draws = Draws::new(request.seed, Concern::Mutation, &key);
            let target = eligible[draws.below(eligible.len() as u64) as usize];
            target.touches().for_each(|at| touched[at] = true);
            // Applications touch disjoint records, so each edit reads its target in the unchanged base.
            edits.apply(kind, target, &mut draws);
            applied.push(Applied { kind: name.clone(), application, position: target.position as u64 });
        }
    }
    let (records, counts) = edits.finish();
    Ok(MutatedStream { records, applied, counts })
}

/// The manifest of a mutated stream whose file has these facts (§6.2). `request` is in table order.
// @spec NC-GYM-CARD-WORLD-146, NC-GYM-CARD-WORLD-147, NC-GYM-CARD-WORLD-150, NC-GYM-CARD-WORLD-394, NC-GYM-CARD-WORLD-447
pub(crate) fn mutated_manifest(
    base: &Manifest,
    request: &MutationRequest,
    stream: &MutatedStream,
    facts: FileFacts,
) -> Manifest {
    Manifest {
        records: stream.counts.clone(),
        ingress_bytes: facts.bytes,
        ingress_sha256: facts.sha256,
        derivation: Derivation::Mutated {
            base_ingress_sha256: base.ingress_sha256,
            request: request.clone(),
            applied: stream.applied.clone(),
        },
        ..base.clone()
    }
}

/// Whether `found` is the manifest that `mutate` was asked for (§5.4). `request` is in table order.
// @spec NC-GYM-CARD-WORLD-131
pub(crate) fn is_requested(base: &Manifest, request: &MutationRequest, found: &Manifest) -> bool {
    let Derivation::Mutated { base_ingress_sha256, request: found_request, .. } = &found.derivation else {
        return false;
    };
    found.generator_version == base.generator_version
        && found.params == base.params
        && *base_ingress_sha256 == base.ingress_sha256
        && found_request == request
}
