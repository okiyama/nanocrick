// lane: proof-core
//! The digest and the run summary (`proof-design.md` §4).

use super::check::io_error;
use super::common::hex;
use super::image::Image;
use super::{rundir, ProofError};
use crate::run::{files, run_constants, ResumePoint};
use crate::wire::{
    flags, response, state, statement_flags, ApprovalSlot, LedgerSlot, RunConstants, SlotKind, StatementSlot, WorldSlot, ACCOUNT_IS_PAST_DUE,
    STATEMENT_IS_CUT,
};
use crate::world::Manifest;
use nanocrick::abi::{bytemuck, status};
use nanocrick::{NcError, WireRecord};
use sha2::{Digest, Sha256};
use std::fmt::Display;
use std::path::Path;

/// The first line of the hashed text, 29 bytes (PROOF-036).
pub const VERSION_LINE: &[u8; 29] = b"nanocrick card-year digest 1\n";

/// The digest of three byte strings (§4; PROOF-036).
// @spec NC-GYM-CARD-PROOF-036
pub fn digest(egress: &[u8], dlq: &[u8], export: &[u8]) -> [u8; 32] {
    let mut hash = Sha256::new_with_prefix(VERSION_LINE);
    for part in [egress, dlq, export] {
        hash.update((part.len() as u64).to_le_bytes());
        hash.update(part);
    }
    hash.finalize().into()
}

/// SHA-256 of bytes.
pub fn sha256(bytes: &[u8]) -> [u8; 32] {
    Sha256::digest(bytes).into()
}

/// The counts read from an image, the lines `responses` to `world` (§4; PROOF-042, PROOF-043).
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct StateCounts {
    /// Approvals by response code, name and count, in code order.
    pub responses: Vec<(&'static str, u64)>,
    /// Approvals by state, in code order.
    pub states: Vec<(&'static str, u64)>,
    /// Approvals by flag, in bit order.
    pub flags: Vec<(&'static str, u64)>,
    /// Statements cut.
    pub statements: u64,
    /// Sum of posted balances, cents.
    pub posted: i64,
    /// Sum of confirmed holds, cents.
    pub held: i64,
    /// The lines `payments` and `minimums`; `None` at rules version 1, which has neither.
    pub payments: Option<PaymentCounts>,
    /// The line `fees`; `None` below rules version 3.
    pub fees: Option<FeeCounts>,
    /// `WORLD.recon_breaks`.
    pub recon_breaks: u32,
    /// `WORLD.ticks_ignored`.
    pub ticks_ignored: u32,
}

/// The counts of the lines `payments` and `minimums`, which rules version 1 does not have (§4; PROOF-583, PROOF-584).
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct PaymentCounts {
    /// Payments on all cut statements and those of the open cycles, cents.
    pub credited: i64,
    /// Payments that wait for the next settlement step, cents.
    pub waiting: u64,
    /// Sum of the minimum payments of all cut statements, cents.
    pub due: u64,
    /// Past-due marks on cut statements and on ledgers.
    pub missed: u64,
}

impl PaymentCounts {
    /// Sums over the cut statements and the ledgers. A STATEMENT slot that was never cut is no statement.
    // @spec NC-GYM-CARD-PROOF-583, NC-GYM-CARD-PROOF-584
    fn of(image: &Image, constants: &RunConstants) -> PaymentCounts {
        let mut counts = PaymentCounts::default();
        for slot in slots_of(image, constants, SlotKind::Statement) {
            let statement = StatementSlot(slot);
            if statement.status() == STATEMENT_IS_CUT {
                counts.credited = counts.credited.wrapping_add(statement.payments());
                counts.due = counts.due.wrapping_add(u64::from(statement.minimum_due()));
                if statement.flags() & statement_flags::PAST_DUE != 0 {
                    add_one(&mut counts.missed);
                }
            }
        }
        for slot in slots_of(image, constants, SlotKind::Ledger) {
            let ledger = LedgerSlot(slot);
            counts.credited = counts.credited.wrapping_add(ledger.cycle_payments());
            counts.waiting = counts.waiting.wrapping_add(ledger.payments_window(constants.rules_version()));
            if ledger.past_due() == ACCOUNT_IS_PAST_DUE {
                add_one(&mut counts.missed);
            }
        }
        counts
    }
}

/// The counts of the line `fees`, which rules version 3 and higher have (§4; PROOF-1055).
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct FeeCounts {
    /// Late fees on all cut statements, cents.
    pub on_statements: u64,
    /// Late fees of the open cycles, which no statement shows yet, cents.
    pub not_on_a_statement: u64,
}

impl FeeCounts {
    /// Sums over the cut statements and the ledgers.
    // @spec NC-GYM-CARD-PROOF-1055
    fn of(image: &Image, constants: &RunConstants) -> FeeCounts {
        let cut = slots_of(image, constants, SlotKind::Statement).map(StatementSlot).filter(|s| s.status() == STATEMENT_IS_CUT);
        let ledgers = slots_of(image, constants, SlotKind::Ledger).map(LedgerSlot);
        // Fewer than 2^32 slots of at most 65,535 cents each.
        FeeCounts { on_statements: cut.map(|s| u64::from(s.late_fee())).sum(), not_on_a_statement: ledgers.map(|l| u64::from(l.cycle_late_fee())).sum() }
    }
}

impl StateCounts {
    /// Counts over an image, which must have the slot count of the constants. An approval counts when its slot
    /// holds a byte other than 0: the slot of a request that was never made is all zero.
    ///
    /// A code the rules do not define is counted under the name `?`, which has an entry only then.
    // @spec NC-GYM-CARD-PROOF-042, NC-GYM-CARD-PROOF-043
    pub fn of(image: &Image, constants: &RunConstants) -> StateCounts {
        let mut responses = [0u64; 256];
        let mut states = [0u64; 256];
        let known_flags = flags_of(constants.rules_version());
        let mut flagged = vec![0u64; known_flags.len()];
        let mut counts = StateCounts::default();
        for slot in slots_of(image, constants, SlotKind::Approval).filter(|slot| slot.iter().any(|&b| b != 0)) {
            let approval = ApprovalSlot(slot);
            add_one(&mut responses[usize::from(approval.response())]);
            add_one(&mut states[usize::from(approval.state())]);
            for ((bit, _), count) in known_flags.iter().zip(&mut flagged) {
                if approval.flags() & bit != 0 {
                    add_one(count);
                }
            }
        }
        for slot in slots_of(image, constants, SlotKind::Statement) {
            if StatementSlot(slot).status() == STATEMENT_IS_CUT {
                add_one(&mut counts.statements);
            }
        }
        for slot in slots_of(image, constants, SlotKind::Ledger) {
            let ledger = LedgerSlot(slot);
            counts.posted = counts.posted.wrapping_add(ledger.posted_balance());
            counts.held = counts.held.wrapping_add(ledger.confirmed_holds());
        }
        counts.payments = (constants.rules_version() >= 2).then(|| PaymentCounts::of(image, constants));
        counts.fees = (constants.rules_version() >= 3).then(|| FeeCounts::of(image, constants));
        let world = WorldSlot(image.slot(0));
        (counts.recon_breaks, counts.ticks_ignored) = (world.recon_breaks(), world.ticks_ignored());
        counts.responses = named(&responses, responses_of(constants.rules_version()), response::name);
        counts.states = named(&states, states_of(constants.rules_version()), state::name);
        counts.flags = known_flags.iter().zip(flagged).map(|((_, name), count)| (*name, count)).collect();
        counts
    }
    /// The lines as §4 prints them, each with its LF; also the text of `report summary` (PROOF-012).
    // @spec NC-GYM-CARD-PROOF-012, NC-GYM-CARD-PROOF-042, NC-GYM-CARD-PROOF-581, NC-GYM-CARD-PROOF-1054, NC-GYM-CARD-PROOF-1055
    pub fn render(&self) -> String {
        let payments = self.payments.as_ref().map_or_else(String::new, |p| {
            line("payments", format_args!("{} credited, {} waiting", p.credited, p.waiting)) + &line("minimums", format_args!("{} due, {} missed", p.due, p.missed))
        });
        let fees = self.fees.as_ref().map_or_else(String::new, |f| {
            line("fees", format_args!("{} charged, {} not on a statement", f.on_statements + f.not_on_a_statement, f.not_on_a_statement))
        });
        [
            line("responses", pairs(&self.responses)),
            line("states", pairs(&self.states)),
            line("flags", pairs(&self.flags)),
            line("statements", format_args!("{} cut", self.statements)),
            line("balances", format_args!("{} posted, {} held", self.posted, self.held)),
            payments,
            fees,
            line("world", format_args!("recon_breaks:{} ticks_ignored:{}", self.recon_breaks, self.ticks_ignored)),
        ]
        .concat()
    }
}

/// The response codes that a rules version can give, in the order of the codes.
// @spec NC-GYM-CARD-PROOF-1240, NC-GYM-CARD-PROOF-1241
fn responses_of(rules_version: u32) -> &'static [u8] {
    const ALL: [u8; 7] = [
        response::NONE,
        response::APPROVED,
        response::DECLINED_FUNDS,
        response::DECLINED_NOT_OPEN,
        response::DECLINED_NO_ROUTE,
        response::DECLINED_LIMIT,
        response::UNLOGGED,
    ];
    const BELOW_5: [u8; 6] =
        [response::NONE, response::APPROVED, response::DECLINED_FUNDS, response::DECLINED_NOT_OPEN, response::DECLINED_NO_ROUTE, response::UNLOGGED];
    if rules_version >= 5 { &ALL } else { &BELOW_5 }
}

/// The states an approval can have at a rules version, in the order of the codes.
// @spec NC-GYM-CARD-PROOF-1194, NC-GYM-CARD-PROOF-1195
fn states_of(rules_version: u32) -> &'static [u8] {
    const ALL: [u8; 5] = [state::PENDING, state::OPEN, state::CLEARED, state::DECLINED, state::EXPIRED];
    if rules_version >= 4 { &ALL } else { &ALL[..4] }
}

/// The bits of `APPROVAL.flags` that a rules version sets, in bit order.
// @spec NC-GYM-CARD-PROOF-1194, NC-GYM-CARD-PROOF-1195
pub(super) fn flags_of(rules_version: u32) -> &'static [(u8, &'static str)] {
    const ALL: [(u8, &str); 3] = [(flags::NO_APPROVAL, "NO_APPROVAL"), (flags::OVER_CLEARED, "OVER_CLEARED"), (flags::AFTER_END, "AFTER_END")];
    if rules_version >= 4 { &ALL } else { &ALL[..2] }
}

/// The slots of one kind, in order.
fn slots_of<'a>(image: &'a Image, constants: &RunConstants, kind: SlotKind) -> impl Iterator<Item = &'a [u8; 64]> {
    // Slot numbers are below 2^32 (`MAX_SLOT_COUNT`).
    constants.slots(kind).map(|slot| image.slot(slot as u32))
}

fn add_one(count: &mut u64) {
    *count = count.wrapping_add(1);
}

/// The counts of the known codes with their names, and what is left under `?`.
fn named(counts: &[u64; 256], known: &[u8], name: fn(u8) -> &'static str) -> Vec<(&'static str, u64)> {
    let mut list: Vec<_> = known.iter().map(|&code| (name(code), counts[usize::from(code)])).collect();
    let unknown = (0..=u8::MAX).filter(|code| !known.contains(code)).fold(0u64, |sum, code| sum.wrapping_add(counts[usize::from(code)]));
    if unknown > 0 {
        list.push(("?", unknown));
    }
    list
}

/// A line of the text: the label padded to 11 characters, the value, an LF.
fn line(label: &str, value: impl Display) -> String {
    format!("{label:<11}{value}\n")
}

/// `<name>:<count>`, separated by spaces.
fn pairs<N: Display>(counts: &[(N, u64)]) -> String {
    counts.iter().map(|(name, count)| format!("{name}:{count}")).collect::<Vec<_>>().join(" ")
}

/// What the text needs that is not in the files of the directory.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct SummaryInput {
    /// Length of the barrier list, `E`.
    pub barriers: u64,
    /// The `start` line.
    pub resume: ResumePoint,
    /// Epochs checked, with `--check-invariants`.
    pub checked: Option<u64>,
    /// The invariants evaluated at fewer epochs than that, each with the number of epochs at which it was.
    pub skipped: Vec<(String, u64)>,
    /// Images kept and images selected, with `--keep-images`.
    pub kept: Option<(u64, u64)>,
}

/// The text `run` prints for a finished directory, `digest` line last (§4; PROOF-037 to PROOF-043, PROOF-427, PROOF-428).
/// Reads the stream, both sinks and `export.bin` of `dir`.
pub fn summary(dir: &Path, input: &SummaryInput) -> Result<String, ProofError> {
    let read = |name: &str| {
        let path = dir.join(name);
        std::fs::read(&path).map_err(|e| io_error(&path, &e))
    };
    let manifest = Manifest::parse(&read(files::MANIFEST)?)?;
    let constants = run_constants(&manifest)?;
    let (records, ticks) = count_records(&read(files::INGRESS)?);
    let (egress, dlq, export) = (read(files::EGRESS)?, read(files::DLQ)?, read(rundir::EXPORT)?);
    let image = Image::from_bytes(&export).map_err(|why| NcError::new("NC-E-SAVEPOINT-INVALID", format!("{}: {why}", dir.join(rundir::EXPORT).display())))?;
    let summary = Summary {
        identity: manifest.identity(),
        rules_version: manifest.rules_version(),
        records,
        barriers: input.barriers,
        ticks,
        resume: input.resume,
        counts: StateCounts::of(&image, &constants),
        egress: SinkSummary::of(&egress),
        dlq: SinkSummary::of(&dlq),
        reasons: dead_letter_reasons(&dlq),
        export_epoch: image.header.epoch_id,
        export_bytes: export.len() as u64,
        export_sha256: sha256(&export),
        checked: input.checked,
        skipped: input.skipped.clone(),
        kept: input.kept,
        digest: digest(&egress, &dlq, &export),
    };
    Ok(summary.render())
}

/// Complete records, and those with the status of a TICK, dead letters included.
// @spec NC-GYM-CARD-PROOF-428
fn count_records(ingress: &[u8]) -> (u64, u64) {
    const STATUS: usize = std::mem::offset_of!(WireRecord, status_flag);
    let records = ingress.as_chunks::<128>().0;
    (records.len() as u64, records.iter().filter(|record| record[STATUS] == status::TICK).count() as u64)
}

/// One sink file as the text shows it (§4; PROOF-041).
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct SinkSummary {
    /// Complete records.
    pub records: u64,
    /// SHA-256 of the file.
    pub sha256: [u8; 32],
}

impl SinkSummary {
    /// Counts and hashes the bytes of a sink file.
    pub fn of(bytes: &[u8]) -> SinkSummary {
        SinkSummary { records: bytes.as_chunks::<128>().0.len() as u64, sha256: sha256(bytes) }
    }
}

/// Dead letters by reason, ascending: every reason the rules define, 1 to 11, a count of 0 included, and any
/// other reason the file holds (§4; PROOF-041). It looks at no CRC (PROOF-044).
// @spec NC-GYM-CARD-PROOF-041, NC-GYM-CARD-PROOF-044
pub fn dead_letter_reasons(dlq: &[u8]) -> Vec<(u16, u64)> {
    let mut counts: std::collections::BTreeMap<u16, u64> = (1..=11).map(|reason| (reason, 0)).collect();
    for letter in dlq.as_chunks::<128>().0 {
        add_one(counts.entry(bytemuck::pod_read_unaligned::<WireRecord>(letter).dlq_reason).or_default());
    }
    counts.into_iter().collect()
}

/// Every value of the text of §4. [`summary`] reads them from a directory; [`Summary::render`] writes the lines.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Summary {
    /// The stream identity.
    pub identity: [u8; 32],
    /// The rules version of the manifest; the text does not name version 1.
    pub rules_version: u32,
    /// Complete records of the ingress.
    pub records: u64,
    /// Length of the barrier list.
    pub barriers: u64,
    /// Records with the status of a TICK.
    pub ticks: u64,
    /// The `start` line.
    pub resume: ResumePoint,
    /// The lines `responses` to `world`.
    pub counts: StateCounts,
    /// The `egress` line.
    pub egress: SinkSummary,
    /// The `dlq` line.
    pub dlq: SinkSummary,
    /// The reasons on it.
    pub reasons: Vec<(u16, u64)>,
    /// Epoch id of the export.
    pub export_epoch: u64,
    /// Its length in bytes.
    pub export_bytes: u64,
    /// Its SHA-256.
    pub export_sha256: [u8; 32],
    /// Epochs checked, with `--check-invariants`.
    pub checked: Option<u64>,
    /// The invariants evaluated at fewer epochs than that, each with the number of epochs at which it was.
    pub skipped: Vec<(String, u64)>,
    /// Images kept and images selected, with `--keep-images`.
    pub kept: Option<(u64, u64)>,
    /// The digest.
    pub digest: [u8; 32],
}

/// The line `start`.
fn start_line(resume: &ResumePoint) -> String {
    match resume {
        ResumePoint { resumed: true, epoch, first_record } => line("start", format_args!("resumed from epoch {epoch} at record {first_record}")),
        _ => line("start", "fresh"),
    }
}

/// What `run` prints for the first part of a changed run (§2, *The first part of a changed run*): the lines `identity`,
/// `rules` and `start` of [`Summary`], the last of them only when a process ran, and the line `stopped`.
// @spec NC-GYM-CARD-PROOF-1249
pub fn first_part(manifest: &Manifest, resume: Option<&ResumePoint>, epoch: u64, applied: u32) -> String {
    [
        line("identity", hex(&manifest.identity())),
        line("rules", manifest.rules_version()),
        resume.map_or_else(String::new, start_line),
        line("stopped", format_args!("at epoch {epoch}, rules {applied} applied")),
    ]
    .concat()
}

impl Summary {
    /// The text of §4, each line with its LF, `digest` last (PROOF-037 to PROOF-042, PROOF-427, PROOF-428).
    // @spec NC-GYM-CARD-PROOF-037, NC-GYM-CARD-PROOF-038, NC-GYM-CARD-PROOF-039, NC-GYM-CARD-PROOF-040, NC-GYM-CARD-PROOF-427, NC-GYM-CARD-PROOF-194, NC-GYM-CARD-PROOF-702
    // @spec NC-GYM-CARD-PROOF-581, NC-GYM-CARD-PROOF-582
    pub fn render(&self) -> String {
        let mut text = [
            line("identity", hex(&self.identity)),
            if self.rules_version >= 2 { line("rules", self.rules_version) } else { String::new() },
            line("stream", format_args!("{} records, {} epochs, {} ticks", self.records, self.barriers, self.ticks)),
            start_line(&self.resume),
            self.counts.render(),
            line("egress", format_args!("{} records  {}", self.egress.records, hex(&self.egress.sha256))),
            line("dlq", format_args!("{} records  {}  {}", self.dlq.records, hex(&self.dlq.sha256), pairs(&self.reasons))),
            line("export", format_args!("epoch {}, {} bytes  {}", self.export_epoch, self.export_bytes, hex(&self.export_sha256))),
        ]
        .concat();
        if let Some(checked) = self.checked {
            let incomplete = if checked < self.barriers { " incomplete, exit 2" } else { "" };
            text += &line("checked", format_args!("{checked} of {} epochs{incomplete}", self.barriers));
        }
        if !self.skipped.is_empty() {
            let each: Vec<String> = self.skipped.iter().map(|(invariant, epochs)| format!("{invariant} (evaluated at {epochs})")).collect();
            text += &line("skipped", each.join(", "));
        }
        if let Some((kept, selected)) = self.kept {
            text += &line("kept", format_args!("{kept} of {selected} images"));
        }
        text + &line("digest", hex(&self.digest))
    }
}
