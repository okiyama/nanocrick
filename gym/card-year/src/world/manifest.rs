// lane: world-params
//! The manifest: its one text form, its reader and the stream identity (`world-design.md` §6, §11).

use super::params::{decimal, hex_digit, hex_u64};
use super::{mutation_kinds, MutationRequest, Rules, WorldError, WorldParams};
use crate::wire::{RecordClass, RecordKind};
use sha2::{Digest, Sha256};
use std::fmt::Write;
use std::io::ErrorKind;
use std::path::Path;
use std::str::SplitInclusive;

/// The kind of a stream (§6.2; WORLD-215).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Kind {
    /// From `generate`.
    WellFormed,
    /// From `mutate`.
    Mutated,
    /// From a harness, described by `manifest_for_edited`.
    Edited,
}

impl Kind {
    /// The kind as the lines `kind` and `base_kind` write it.
    const fn name(self) -> &'static str {
        match self {
            Kind::WellFormed => "well-formed",
            Kind::Mutated => "mutated",
            Kind::Edited => "edited",
        }
    }
}

/// The `records_…` lines (§6.1; WORLD-101).
#[derive(Clone, Debug, Default, PartialEq)]
pub struct RecordCounts {
    /// `records_total`.
    pub total: u64,
    /// `records_account_open`.
    pub account_open: u64,
    /// `records_auth_decide`.
    pub auth_decide: u64,
    /// `records_auth_record`.
    pub auth_record: u64,
    /// `records_clearing`.
    pub clearing: u64,
    /// `records_payment`: a line at rules versions 2, 3, 4 and 5 only, 0 at version 1.
    pub payment: u64,
    /// `records_limit_set`: a line at rules version 5 only, 0 at any other.
    pub limit_set: u64,
    /// `records_tick`.
    pub tick: u64,
    /// `records_checkpoint`.
    pub checkpoint: u64,
    /// `records_end_of_stream`.
    pub end_of_stream: u64,
    /// `records_other`.
    pub other: u64,
}

impl RecordCounts {
    /// Counts one record of this class, in its own line and in `total` (§7.1; WORLD-101, WORLD-149, WORLD-191, WORLD-223).
    // @spec NC-GYM-CARD-WORLD-101, NC-GYM-CARD-WORLD-440
    pub fn add(&mut self, class: RecordClass) {
        let line = match class {
            RecordClass::Tick => &mut self.tick,
            RecordClass::Checkpoint => &mut self.checkpoint,
            RecordClass::EndOfStream => &mut self.end_of_stream,
            RecordClass::Data(RecordKind::AccountOpen) => &mut self.account_open,
            RecordClass::Data(RecordKind::AuthDecide) => &mut self.auth_decide,
            RecordClass::Data(RecordKind::AuthRecord) => &mut self.auth_record,
            RecordClass::Data(RecordKind::Clearing) => &mut self.clearing,
            RecordClass::Data(RecordKind::Payment) => &mut self.payment,
            RecordClass::Data(RecordKind::LimitSet) => &mut self.limit_set,
            RecordClass::Other => &mut self.other,
        };
        *line = line.wrapping_add(1);
        self.total = self.total.wrapping_add(1);
    }
}

/// The lines from `requests` to the one before `ingress_bytes` (§6.1, §6.3; WORLD-102, WORLD-103).
#[derive(Clone, Debug, Default, PartialEq)]
pub struct WorldCounts {
    /// `requests`.
    pub requests: u64,
    /// `requests_expected_approved`.
    pub requests_expected_approved: u64,
    /// `requests_expected_declined`.
    pub requests_expected_declined: u64,
    /// `clearings`.
    pub clearings: u64,
    /// `clearings_beyond_range`.
    pub clearings_beyond_range: u64,
    /// `payments`: a line at rules versions 2, 3, 4 and 5 only, 0 at version 1.
    pub payments: u64,
    /// `payments_beyond_range`: a line at rules versions 2, 3, 4 and 5 only, 0 at version 1.
    pub payments_beyond_range: u64,
    /// `approvals_never_cleared`: a line at rules versions 4 and 5 only, 0 at any other.
    pub approvals_never_cleared: u64,
    /// `limits_beyond_range`: a line at rules version 5 only, 0 at any other.
    pub limits_beyond_range: u64,
}

/// One `applied` line (§6.2; WORLD-148).
#[derive(Clone, Debug, PartialEq)]
pub struct Applied {
    /// The kind's name.
    pub kind: String,
    /// The application's number within its kind, from 0.
    pub application: u32,
    /// Position in the base stream of the target's first record.
    pub position: u64,
}

/// The further lines of §6.2.
#[derive(Clone, Debug, PartialEq)]
pub enum Derivation {
    /// A well-formed stream has none.
    None,
    /// A mutated stream.
    Mutated {
        /// `ingress_sha256` of the base manifest.
        base_ingress_sha256: [u8; 32],
        /// The request, in table order.
        request: MutationRequest,
        /// One entry per application, in table order and then by number.
        applied: Vec<Applied>,
    },
    /// An edited stream.
    Edited {
        /// `ingress_sha256` of the base manifest.
        base_ingress_sha256: [u8; 32],
        /// `WellFormed` or `Mutated`.
        base_kind: Kind,
        /// The `edit` line.
        label: String,
    },
}

/// A manifest whose parameters are within their accepted values when it came from [`Manifest::parse`] (§6; WORLD-216).
#[derive(Clone, Debug, PartialEq)]
pub struct Manifest {
    /// The generator's version.
    pub generator_version: u32,
    /// The rules version and the parameters.
    pub params: WorldParams,
    /// The line as read; the parameters give the value that counts.
    pub statements_per_account: u32,
    /// The line as read; the parameters give the value that counts.
    pub slot_count: u64,
    /// The `records_…` lines.
    pub records: RecordCounts,
    /// The world's counts.
    pub world: WorldCounts,
    /// Length of the stream file.
    pub ingress_bytes: u64,
    /// SHA-256 of the stream file.
    pub ingress_sha256: [u8; 32],
    /// The further lines of a derived stream.
    pub derivation: Derivation,
}

impl Manifest {
    /// Reads the text of a manifest. 65 (§6.1; WORLD-097, WORLD-214 to WORLD-218).
    ///
    /// Versions, counts and the slot plan are read as they stand; `check` judges them.
    // @spec NC-GYM-CARD-WORLD-097, NC-GYM-CARD-WORLD-214, NC-GYM-CARD-WORLD-215, NC-GYM-CARD-WORLD-216, NC-GYM-CARD-WORLD-217, NC-GYM-CARD-WORLD-218
    // @spec NC-GYM-CARD-WORLD-278, NC-GYM-CARD-WORLD-279, NC-GYM-CARD-WORLD-280, NC-GYM-CARD-WORLD-313
    // @spec NC-GYM-CARD-WORLD-324, NC-GYM-CARD-WORLD-325, NC-GYM-CARD-WORLD-339
    // @spec NC-GYM-CARD-WORLD-359, NC-GYM-CARD-WORLD-360, NC-GYM-CARD-WORLD-361
    // @spec NC-GYM-CARD-WORLD-383, NC-GYM-CARD-WORLD-384, NC-GYM-CARD-WORLD-385
    // @spec NC-GYM-CARD-WORLD-425, NC-GYM-CARD-WORLD-426, NC-GYM-CARD-WORLD-427, NC-GYM-CARD-WORLD-431
    pub fn parse(bytes: &[u8]) -> Result<Manifest, WorldError> {
        let stated = stated_lines(bytes)?;
        let text = std::str::from_utf8(stated).map_err(|_| refusal("it is not ASCII text"))?;
        let mut lines = Lines { rest: text.split_inclusive('\n') };
        lines.read("format", |v| (v == "1").then_some(()))?;
        let kind = lines.read("kind", |v| [Kind::WellFormed, Kind::Mutated, Kind::Edited].into_iter().find(|k| k.name() == v))?;
        let generator_version = lines.read("generator_version", decimal)?;
        let rules_version: u32 = lines.read("rules_version", decimal)?;
        let mut params = WorldParams { rules: Rules::of(rules_version), ..WorldParams::slice() };
        for (name, _) in params.fields() {
            let value = lines.value(name)?;
            params.set(name, value).map_err(|e| refusal(e.message))?;
        }
        params.validate_settings().map_err(|e| refusal(e.message))?;
        // Lines that not every rules version has; at any other version the next line must be another one.
        let has_payments = params.rules.payments().is_some();
        let payment_line = |lines: &mut Lines, name| if has_payments { lines.read(name, decimal) } else { Ok(0) };
        let has_holds = params.rules.holds().is_some();
        let has_limits = params.rules.limits().is_some();
        let manifest = Manifest {
            generator_version,
            params,
            statements_per_account: lines.read("statements_per_account", decimal)?,
            slot_count: lines.read("slot_count", decimal)?,
            records: RecordCounts {
                total: lines.read("records_total", decimal)?,
                account_open: lines.read("records_account_open", decimal)?,
                auth_decide: lines.read("records_auth_decide", decimal)?,
                auth_record: lines.read("records_auth_record", decimal)?,
                clearing: lines.read("records_clearing", decimal)?,
                payment: payment_line(&mut lines, "records_payment")?,
                limit_set: if has_limits { lines.read("records_limit_set", decimal)? } else { 0 },
                tick: lines.read("records_tick", decimal)?,
                checkpoint: lines.read("records_checkpoint", decimal)?,
                end_of_stream: lines.read("records_end_of_stream", decimal)?,
                other: lines.read("records_other", decimal)?,
            },
            world: WorldCounts {
                requests: lines.read("requests", decimal)?,
                requests_expected_approved: lines.read("requests_expected_approved", decimal)?,
                requests_expected_declined: lines.read("requests_expected_declined", decimal)?,
                clearings: lines.read("clearings", decimal)?,
                clearings_beyond_range: lines.read("clearings_beyond_range", decimal)?,
                payments: payment_line(&mut lines, "payments")?,
                payments_beyond_range: payment_line(&mut lines, "payments_beyond_range")?,
                approvals_never_cleared: if has_holds { lines.read("approvals_never_cleared", decimal)? } else { 0 },
                limits_beyond_range: if has_limits { lines.read("limits_beyond_range", decimal)? } else { 0 },
            },
            ingress_bytes: lines.read("ingress_bytes", decimal)?,
            ingress_sha256: lines.read("ingress_sha256", sha256_of_hex)?,
            derivation: match kind {
                Kind::WellFormed => Derivation::None,
                Kind::Mutated => lines.mutated(rules_version)?,
                Kind::Edited => Derivation::Edited {
                    base_ingress_sha256: lines.read("base_ingress_sha256", sha256_of_hex)?,
                    base_kind: lines.read("base_kind", |v| [Kind::WellFormed, Kind::Mutated].into_iter().find(|k| k.name() == v))?,
                    label: lines.read("edit", |v| is_edit_label(v).then(|| v.to_owned()))?,
                },
            },
        };
        if let Some(line) = lines.rest.next() {
            return Err(refusal(format!("{line:?} stands where the line {IDENTITY} belongs")));
        }
        // The identity is a hash of the text, so whatever the steps above let through, only the canonical text passes.
        if manifest.lines_before_identity().as_bytes() != stated {
            return Err(refusal("it is not the text its own values give"));
        }
        Ok(manifest)
    }
    /// Reads a manifest file. 66, 74, 65 (WORLD-210, WORLD-211).
    // @spec NC-GYM-CARD-WORLD-210, NC-GYM-CARD-WORLD-211
    pub fn read(path: &Path) -> Result<Manifest, WorldError> {
        let bytes = std::fs::read(path).map_err(|e| input_error(path, &e))?;
        Manifest::parse(&bytes).map_err(|e| WorldError::manifest(format!("{}: {}", path.display(), e.message)))
    }
    /// The canonical text, the line `identity` last (§6.1; WORLD-090 to WORLD-096, WORLD-321).
    // @spec NC-GYM-CARD-WORLD-321
    pub fn to_bytes(&self) -> Vec<u8> {
        let mut text = self.lines_before_identity();
        let identity = hex(&Sha256::digest(&text).into());
        writeln!(text, "{IDENTITY} = {identity}").expect("a String takes every write");
        text.into_bytes()
    }
    /// The canonical text without its last line: what the stream identity is the hash of.
    // @spec NC-GYM-CARD-WORLD-090, NC-GYM-CARD-WORLD-091, NC-GYM-CARD-WORLD-092, NC-GYM-CARD-WORLD-094, NC-GYM-CARD-WORLD-214
    // @spec NC-GYM-CARD-WORLD-274, NC-GYM-CARD-WORLD-275, NC-GYM-CARD-WORLD-276, NC-GYM-CARD-WORLD-277, NC-GYM-CARD-WORLD-303
    // @spec NC-GYM-CARD-WORLD-358, NC-GYM-CARD-WORLD-381, NC-GYM-CARD-WORLD-382
    // @spec NC-GYM-CARD-WORLD-423, NC-GYM-CARD-WORLD-424, NC-GYM-CARD-WORLD-429
    fn lines_before_identity(&self) -> String {
        let has_payments = self.params.rules.payments().is_some();
        let has_limits = self.params.rules.limits().is_some();
        let mut text = String::new();
        let mut line = |name: &str, value: &dyn std::fmt::Display| writeln!(text, "{name} = {value}").expect("a String takes every write");
        line("format", &1);
        line("kind", &self.kind().name());
        line("generator_version", &self.generator_version);
        line("rules_version", &self.rules_version());
        for (name, value) in self.params.fields() {
            line(name, &value);
        }
        line("statements_per_account", &self.statements_per_account);
        line("slot_count", &self.slot_count);
        line("records_total", &self.records.total);
        line("records_account_open", &self.records.account_open);
        line("records_auth_decide", &self.records.auth_decide);
        line("records_auth_record", &self.records.auth_record);
        line("records_clearing", &self.records.clearing);
        if has_payments {
            line("records_payment", &self.records.payment);
        }
        if has_limits {
            line("records_limit_set", &self.records.limit_set);
        }
        line("records_tick", &self.records.tick);
        line("records_checkpoint", &self.records.checkpoint);
        line("records_end_of_stream", &self.records.end_of_stream);
        line("records_other", &self.records.other);
        line("requests", &self.world.requests);
        line("requests_expected_approved", &self.world.requests_expected_approved);
        line("requests_expected_declined", &self.world.requests_expected_declined);
        line("clearings", &self.world.clearings);
        line("clearings_beyond_range", &self.world.clearings_beyond_range);
        if has_payments {
            line("payments", &self.world.payments);
            line("payments_beyond_range", &self.world.payments_beyond_range);
        }
        if self.params.rules.holds().is_some() {
            line("approvals_never_cleared", &self.world.approvals_never_cleared);
        }
        if has_limits {
            line("limits_beyond_range", &self.world.limits_beyond_range);
        }
        line("ingress_bytes", &self.ingress_bytes);
        line("ingress_sha256", &hex(&self.ingress_sha256));
        match &self.derivation {
            Derivation::None => {}
            Derivation::Mutated { base_ingress_sha256, request, applied } => {
                line("base_ingress_sha256", &hex(base_ingress_sha256));
                line("mutation_seed", &format_args!("{:016x}", request.seed));
                for (kind, count) in &request.kinds {
                    line("mutation", &format_args!("{kind}:{count}"));
                }
                for a in applied {
                    line("applied", &format_args!("{}:{}:{}", a.kind, a.application, a.position));
                }
            }
            Derivation::Edited { base_ingress_sha256, base_kind, label } => {
                line("base_ingress_sha256", &hex(base_ingress_sha256));
                line("base_kind", &base_kind.name());
                line("edit", label);
            }
        }
        text
    }
    /// The stream identity: SHA-256 of `to_bytes()` without its last line (§6.3; WORLD-105, WORLD-221).
    // @spec NC-GYM-CARD-WORLD-105, NC-GYM-CARD-WORLD-221
    pub fn identity(&self) -> [u8; 32] {
        Sha256::digest(self.lines_before_identity()).into()
    }
    /// The rules version: that of the parameters (§11).
    pub fn rules_version(&self) -> u32 {
        self.params.rules.version()
    }
    /// The kind, from the derivation.
    pub fn kind(&self) -> Kind {
        match self.derivation {
            Derivation::None => Kind::WellFormed,
            Derivation::Mutated { .. } => Kind::Mutated,
            Derivation::Edited { .. } => Kind::Edited,
        }
    }
    /// The base's kind, of an edited stream.
    pub fn base_kind(&self) -> Option<Kind> {
        match self.derivation {
            Derivation::Edited { base_kind, .. } => Some(base_kind),
            _ => None,
        }
    }
}

/// Whether `label` is 1 to 64 characters from `a … z`, `0 … 9` and `-` (§8.4; WORLD-196, WORLD-218).
pub(crate) fn is_edit_label(label: &str) -> bool {
    (1..=64).contains(&label.len()) && label.bytes().all(|b| matches!(b, b'a'..=b'z' | b'0'..=b'9' | b'-'))
}

/// The error for a file that a function has to read: 66 when it does not exist, 74 otherwise (§5.4, *Inputs*).
pub(super) fn input_error(path: &Path, e: &std::io::Error) -> WorldError {
    let exit = if e.kind() == ErrorKind::NotFound { 66 } else { 74 };
    WorldError::new(exit, format!("cannot read {}: {e}", path.display()))
}

fn refusal(why: impl std::fmt::Display) -> WorldError {
    WorldError::manifest(format!("not a manifest of the card year: {why}"))
}

/// The name of a manifest's last line, which states the SHA-256 of all bytes before it.
const IDENTITY: &str = "identity";

/// The lines of a manifest before its last one, once that one was found to state their hash (§6.1; WORLD-322, WORLD-323).
/// Nothing else of the text has been judged.
// @spec NC-GYM-CARD-WORLD-322, NC-GYM-CARD-WORLD-323
pub(crate) fn stated_lines(manifest: &[u8]) -> Result<&[u8], WorldError> {
    let damaged = |why: &str| WorldError::manifest(format!("damaged or incomplete manifest: {why}; generate the stream again into another directory"));
    let end = manifest.strip_suffix(b"\n").and_then(|text| Some(text.iter().rposition(|b| *b == b'\n')?.wrapping_add(1)));
    let (lines, last) = manifest.split_at(end.unwrap_or(0));
    let value = std::str::from_utf8(last).ok().and_then(|l| l.strip_suffix('\n')?.strip_prefix(IDENTITY)?.strip_prefix(" = "));
    let stated = value.and_then(sha256_of_hex).ok_or_else(|| damaged("it does not end with a line identity and the SHA-256 of the lines before"))?;
    if stated != <[u8; 32]>::from(Sha256::digest(lines)) {
        return Err(damaged("the SHA-256 in its last line is not that of the lines before, so it was changed after it was written"));
    }
    Ok(lines)
}

fn hex(sha256: &[u8; 32]) -> String {
    sha256.iter().map(|b| format!("{b:02x}")).collect()
}

/// A SHA-256 in the one form of §6.1: 64 lowercase hexadecimal digits.
fn sha256_of_hex(text: &str) -> Option<[u8; 32]> {
    let digits: &[u8; 64] = text.as_bytes().try_into().ok()?;
    let mut sha256 = [0; 32];
    for (byte, pair) in sha256.iter_mut().zip(digits.chunks_exact(2)) {
        *byte = hex_digit(pair[0])? << 4 | hex_digit(pair[1])?;
    }
    Some(sha256)
}

/// The lines of a manifest that have not been read yet, each still with its LF.
struct Lines<'a> {
    rest: SplitInclusive<'a, char>,
}

impl<'a> Lines<'a> {
    /// The value of the next line, which must be the one called `name`.
    fn value(&mut self, name: &str) -> Result<&'a str, WorldError> {
        let line = self.rest.next().ok_or_else(|| refusal(format!("it ends before the line {name}")))?;
        let value = line.strip_suffix('\n').and_then(|l| l.strip_prefix(name)).and_then(|l| l.strip_prefix(" = "));
        value.ok_or_else(|| refusal(format!("{line:?} stands where the line {name} belongs")))
    }
    fn read<T>(&mut self, name: &str, parse: impl FnOnce(&'a str) -> Option<T>) -> Result<T, WorldError> {
        let value = self.value(name)?;
        parse(value).ok_or_else(|| refusal(format!("{name} cannot be {value:?}")))
    }
    /// The further lines of a mutated stream: kinds in table order, each once and with a count of at least 1,
    /// then exactly the applications these counts ask for (§6.2).
    fn mutated(&mut self, rules_version: u32) -> Result<Derivation, WorldError> {
        let base_ingress_sha256 = self.read("base_ingress_sha256", sha256_of_hex)?;
        let seed = self.read("mutation_seed", hex_u64)?;
        let mut kinds: Vec<(String, u32)> = Vec::new();
        let mut later_kinds = mutation_kinds(rules_version).iter();
        while kinds.is_empty() || self.rest.clone().next().is_some_and(|l| l.starts_with("mutation = ")) {
            kinds.push(self.read("mutation", |v| {
                let (kind, count) = v.split_once(':')?;
                later_kinds.find(|k| **k == kind)?;
                Some((kind.to_owned(), decimal(count).filter(|n| *n >= 1)?))
            })?);
        }
        let mut applied = Vec::new();
        for (kind, count) in &kinds {
            for application in 0..*count {
                let position = self.read("applied", |v| {
                    let (number, position) = v.strip_prefix(kind.as_str())?.strip_prefix(':')?.split_once(':')?;
                    (decimal::<u32>(number)? == application).then_some(())?;
                    decimal(position)
                })?;
                applied.push(Applied { kind: kind.clone(), application, position });
            }
        }
        Ok(Derivation::Mutated { base_ingress_sha256, request: MutationRequest { seed, kinds }, applied })
    }
}
