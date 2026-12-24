// lane: proof-check
//! The invariant checker (`proof-design.md` §8; `rules-design.md` §7). It judges bytes and calls no function
//! of the oracle, of `ops` or of `settle` (PROOF-179).

use super::attack_cmd::failed_case;
use super::image::Image;
use super::{pool, rundir, ProofError, Scale, Suite, SuiteContext, SuiteReport};
use crate::run::{files, run_constants};
use crate::wire::{
    dom, fields, flags, legs, log_entry, record, reserved, response, state, ApprovalSlot, AuthSlot, LedgerSlot, RunConstants, SlotKind,
    StatementSlot, WorldSlot, DAY_NS, LAYOUT_ID, LOG_ENTRIES, STATEMENT_IS_CUT,
};
use crate::world::{mutation_kinds, Kind, Manifest};
use nanocrick::abi::status;
use nanocrick::validate::{is_control, validate, ValidationCtx};
use nanocrick::{NcError, SavepointHeader};
use std::collections::BTreeMap;
use std::fmt::Display;
use std::io::{BufReader, ErrorKind, Read};
use std::path::Path;
use std::process::Command;

/// What the checker evaluates (§8, first table).
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub enum Invariant {
    /// `V1` to `V18` of `rules-design.md` §7, by number.
    V(u8),
    /// `window_next >= window_base`, `INV-029` of the rules leaf, which has no V number (PROOF-545).
    WindowOrder,
    /// `recon_breaks = 0` in a well-formed stream (PROOF-186).
    ReconBreaks,
    /// `ticks_ignored = 0` in a well-formed stream (PROOF-186).
    TicksIgnored,
    /// No approval flag in a well-formed stream (PROOF-186).
    ApprovalFlags,
}

impl Invariant {
    /// The name every output uses: `V1` to `V18`, `INV-029`, `recon_breaks`, `ticks_ignored`, `approval_flags`.
    pub fn name(self) -> String {
        match self {
            Invariant::V(n) => format!("V{n}"),
            Invariant::WindowOrder => "INV-029".into(),
            Invariant::ReconBreaks => "recon_breaks".into(),
            Invariant::TicksIgnored => "ticks_ignored".into(),
            Invariant::ApprovalFlags => "approval_flags".into(),
        }
    }
}

/// One violation (§8; PROOF-187).
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Violation {
    /// The invariant.
    pub invariant: Invariant,
    /// The epoch id of the image.
    pub epoch_id: u64,
    /// The slot.
    pub slot: u32,
    /// The field, by the rules' name.
    pub field: &'static str,
    /// The value the invariant requires.
    pub expected: String,
    /// The value in the image.
    pub found: String,
}

/// The one line every output prints for a violation.
// @spec NC-GYM-CARD-PROOF-187
impl Display for Violation {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        let Violation { invariant, epoch_id, slot, field, expected, found } = self;
        write!(f, "{}: epoch {epoch_id}, slot {slot}, field {field}: expected {expected}, found {found}", invariant.name())
    }
}

/// One image and what is known about it. A `None` makes the invariants that need it be skipped.
#[derive(Clone, Copy)]
pub struct CheckInput<'a> {
    /// The run constants, from the manifest.
    pub constants: &'a RunConstants,
    /// Whether the manifest's kind is `well-formed`.
    pub well_formed: bool,
    /// The image's header.
    pub header: &'a SavepointHeader,
    /// Its slot region, `slot_count × 64` bytes of any content.
    pub slots: &'a [u8],
    /// Whether the barrier is clean, from [`clean_barriers`]; for V14 to V16.
    pub clean: Option<bool>,
    /// The egress file, at least up to the header's offset; for V17.
    pub egress: Option<&'a [u8]>,
    /// The slot region of the latest image of an earlier epoch; for V18.
    pub previous: Option<&'a [u8]>,
}

/// The result for one image (§8; PROOF-174 to PROOF-188).
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct CheckReport {
    /// Violations, by invariant and then by slot.
    pub violations: Vec<Violation>,
    /// The invariants evaluated.
    pub evaluated: Vec<Invariant>,
    /// The invariants skipped, each with the reason; never counted as passed (PROOF-188).
    pub skipped: Vec<(Invariant, &'static str)>,
}

/// An accepted PAYMENT of an ingress, as V22 needs it (§8, *Payments the stream holds*).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct PaymentNote {
    /// Its position in the ingress.
    pub position: u64,
    /// The account it is addressed to.
    pub account: u32,
    /// `payment_number`.
    pub number: u16,
    /// `primary_value`, cents.
    pub amount: i64,
    /// Whether its number is above that of every accepted PAYMENT of the account before it.
    pub taken: bool,
}

/// What the checker notes in one pass over an ingress.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct StreamNotes {
    /// The barriers, as [`clean_barriers`] gives them.
    pub barriers: BTreeMap<u64, bool>,
    /// The accepted PAYMENTs in stream order; none at rules version 1.
    pub payments: Vec<PaymentNote>,
}

/// Reads an ingress once and notes its barriers and its accepted PAYMENTs (§8; PROOF-589, PROOF-590).
pub fn stream_notes(ingress: &mut dyn Read, constants: &RunConstants) -> Result<StreamNotes, ProofError> {
    let _ = (ingress, constants);
    todo!("rules version 2: note the accepted payments")
}

/// [`check_image`] for an image of a run directory: `payments` are those of its whole ingress, for V22. With `None`
/// V22 is skipped.
pub fn check_stored(input: &CheckInput<'_>, payments: Option<&[PaymentNote]>) -> CheckReport {
    // Rules version 2 is still to come.
    let _ = payments;
    check_image(input)
}

/// The 64 bytes of a slot.
fn slot(slots: &[u8], id: u32) -> &[u8; 64] {
    let at = id as usize * 64;
    slots[at..at + 64].try_into().expect("64 bytes")
}

/// The violations of one image as they are found.
struct Finder {
    epoch_id: u64,
    violations: Vec<Violation>,
}

impl Finder {
    /// Notes a violation unless `holds`. The slot and the field are those on the left of the spec's formula.
    fn require(&mut self, holds: bool, invariant: Invariant, slot: u32, field: &'static str, expected: impl Display, found: impl Display) {
        if !holds {
            let (expected, found) = (expected.to_string(), found.to_string());
            self.violations.push(Violation { invariant, epoch_id: self.epoch_id, slot, field, expected, found });
        }
    }
    /// Requires two values to be equal.
    fn equal(&mut self, invariant: Invariant, slot: u32, field: &'static str, expected: i128, found: i128) {
        self.require(expected == found, invariant, slot, field, expected, found);
    }
}

/// Evaluates the invariants over one image. Reads no file; accepts any slot bytes. Sums and bounds are
/// computed in a width that cannot overflow (`rules-design.md` §2.3).
// @spec NC-GYM-CARD-PROOF-174, NC-GYM-CARD-PROOF-175, NC-GYM-CARD-PROOF-176, NC-GYM-CARD-PROOF-179, NC-GYM-CARD-PROOF-186, NC-GYM-CARD-PROOF-187, NC-GYM-CARD-PROOF-188, NC-GYM-CARD-PROOF-545
// @spec NC-GYM-CARD-RULES-INV-019, NC-GYM-CARD-RULES-INV-020, NC-GYM-CARD-RULES-INV-021
pub fn check_image(input: &CheckInput<'_>) -> CheckReport {
    let mut report = CheckReport::default();
    let mut f = Finder { epoch_id: input.header.epoch_id, violations: Vec::new() };
    let clean = input.clean == Some(true);

    world(input, &mut f);
    for account in 0..input.constants.accounts() {
        books(input, account, &mut f);
        statements(input, account, &mut f);
        approvals(input, account, clean, &mut f);
    }
    reserved_bytes(input, &mut f);
    report.evaluated.extend((1..=13).map(Invariant::V));

    match input.clean {
        Some(true) => report.evaluated.extend((14..=16).map(Invariant::V)),
        Some(false) => report.skipped.extend((14..=16).map(|n| (Invariant::V(n), "the barrier is not clean"))),
        None => report.skipped.extend((14..=16).map(|n| (Invariant::V(n), "nothing says whether the barrier is clean"))),
    }
    match input.egress {
        Some(egress) => {
            egress_records(input, egress, &mut f);
            report.evaluated.push(Invariant::V(17));
        }
        None => report.skipped.push((Invariant::V(17), "no egress file")),
    }
    match input.previous {
        Some(previous) => {
            f.violations.extend(transitions(input, previous));
            report.evaluated.push(Invariant::V(18));
        }
        None => report.skipped.push((Invariant::V(18), "no image of an earlier epoch")),
    }
    report.evaluated.push(Invariant::WindowOrder);
    let well_formed_only = [Invariant::ReconBreaks, Invariant::TicksIgnored, Invariant::ApprovalFlags];
    if input.well_formed {
        report.evaluated.extend(well_formed_only);
    } else {
        report.skipped.extend(well_formed_only.map(|i| (i, "the stream is not well formed")));
    }

    f.violations.sort_by_key(|v| (v.invariant, v.slot));
    report.violations = f.violations;
    report
}

/// V12 and the two counts of WORLD that stay 0 in a well-formed stream.
// @spec NC-GYM-CARD-RULES-INV-012, NC-GYM-CARD-RULES-INV-022, NC-GYM-CARD-RULES-INV-023
fn world(input: &CheckInput<'_>, f: &mut Finder) {
    let w = WorldSlot(slot(input.slots, 0));
    let p = if w.last_settle_ns() == 0 { input.constants.start_ns() } else { w.last_settle_ns() };
    let days = i128::from(p / DAY_NS) - i128::from(input.constants.params().start_day);
    f.equal(Invariant::V(12), 0, "days_closed", days, w.days_closed().into());
    if input.well_formed {
        f.equal(Invariant::ReconBreaks, 0, "recon_breaks", 0, w.recon_breaks().into());
        f.equal(Invariant::TicksIgnored, 0, "ticks_ignored", 0, w.ticks_ignored().into());
    }
}

/// The sums and figures of one account: V1, V2, V14, V15 and INV-029.
// @spec NC-GYM-CARD-RULES-INV-001, NC-GYM-CARD-RULES-INV-002, NC-GYM-CARD-RULES-INV-014, NC-GYM-CARD-RULES-INV-015, NC-GYM-CARD-RULES-INV-029
fn books(input: &CheckInput<'_>, account: u32, f: &mut Finder) {
    let c = input.constants;
    let (auth_id, ledger_id) = (c.auth(account), c.ledger(account));
    let (auth, ledger) = (AuthSlot(slot(input.slots, auth_id)), LedgerSlot(slot(input.slots, ledger_id)));
    let (mut held, mut posted) = (0i128, 0i128);
    for n in 0..c.approvals() {
        let approval = ApprovalSlot(slot(input.slots, c.approval(account, n)));
        held += i128::from(approval.hold());
        posted += i128::from(approval.posted());
    }
    let (balance, holds) = (i128::from(ledger.posted_balance()), i128::from(ledger.confirmed_holds()));
    f.equal(Invariant::V(1), ledger_id, "confirmed_holds", held, holds);
    f.equal(Invariant::V(2), ledger_id, "posted_balance", posted, balance);
    if input.clean == Some(true) {
        let left = i128::from(auth.credit_limit()) - balance - holds;
        f.equal(Invariant::V(14), auth_id, "open_to_buy", left, auth.open_to_buy().into());
        f.require(auth.decision_log() == 0, Invariant::V(15), auth_id, "decision_log", 0, format_args!("{:#x}", auth.decision_log()));
        f.equal(Invariant::V(15), auth_id, "holds_window", 0, auth.holds_window().into());
        f.equal(Invariant::V(15), auth_id, "window_base", auth.window_next().into(), auth.window_base().into());
    }
    let (base, next) = (auth.window_base(), auth.window_next());
    f.require(next >= base, Invariant::WindowOrder, auth_id, "window_next", format_args!("at least {base}"), next);
}

/// The statements of one account: V3 to V6. A `cycles_closed` above `C` breaks V3 alone, at the LEDGER slot; V3, V4
/// and V6 are judged over the statements below both, and no slot beyond them is read.
///
/// Known limit of V6: it asks for a fitting due day, not for the earliest one (INV-006 against §6.4), so a due
/// date one month late passes every invariant and only the comparison with the oracle finds it.
// @spec NC-GYM-CARD-RULES-INV-003, NC-GYM-CARD-RULES-INV-004, NC-GYM-CARD-RULES-INV-005, NC-GYM-CARD-RULES-INV-006
fn statements(input: &CheckInput<'_>, account: u32, f: &mut Finder) {
    let c = input.constants;
    let ledger_id = c.ledger(account);
    let ledger = LedgerSlot(slot(input.slots, ledger_id));
    let cycle_day = AuthSlot(slot(input.slots, c.auth(account))).cycle_day();
    let due_dom = if cycle_day <= 5 { i32::from(cycle_day) + 23 } else { i32::from(cycle_day) - 5 };
    let closed = u32::from(ledger.cycles_closed());
    f.require(closed <= c.statements(), Invariant::V(3), ledger_id, "cycles_closed", format_args!("at most {}", c.statements()), closed);

    let mut last = 0i128;
    for cycle in 0..closed.min(c.statements()) {
        let id = c.statement(account, cycle);
        let s = StatementSlot(slot(input.slots, id));
        let (previous, new) = (i128::from(s.previous_balance()), i128::from(s.new_balance()));
        f.equal(Invariant::V(3), id, "status", STATEMENT_IS_CUT.into(), s.status().into());
        f.equal(Invariant::V(3), id, "cycle_index", cycle.into(), s.cycle_index().into());
        f.equal(Invariant::V(3), id, "previous_balance", last, previous);
        f.equal(Invariant::V(3), id, "new_balance", previous + i128::from(s.purchases()), new);
        last = new;

        let (closing, cut, due) = (s.closing_day(), s.cut_day(), s.due_day());
        let v6 = Invariant::V(6);
        let expected = format_args!("a day {cycle_day} of a month, before day {cut}");
        f.require(dom(closing) == cycle_day && closing < cut, v6, id, "closing_day", expected, closing);
        let earliest = u64::from(cut) + 21;
        let expected = format_args!("a day {due_dom} of a month, not before day {earliest}");
        f.require(i32::from(dom(due)) == due_dom && u64::from(due) >= earliest, v6, id, "due_day", expected, due);
    }
    let expected = last + i128::from(ledger.cycle_purchases());
    f.equal(Invariant::V(4), ledger_id, "posted_balance", expected, ledger.posted_balance().into());
    for cycle in closed..c.statements() {
        let id = c.statement(account, cycle);
        let bytes = slot(input.slots, id);
        for field in fields(SlotKind::Statement, c.rules_version()) {
            f.equal(Invariant::V(5), id, field.name, 0, field.read(bytes));
        }
        reserved_is_zero(Invariant::V(5), SlotKind::Statement, c.rules_version(), id, bytes, f);
    }
}

/// Each approval of one account by itself: V7 to V11, V16 and the flags of a well-formed stream.
// @spec NC-GYM-CARD-RULES-INV-007, NC-GYM-CARD-RULES-INV-008, NC-GYM-CARD-RULES-INV-009, NC-GYM-CARD-RULES-INV-010, NC-GYM-CARD-RULES-INV-011, NC-GYM-CARD-RULES-INV-016, NC-GYM-CARD-RULES-INV-024
fn approvals(input: &CheckInput<'_>, account: u32, clean: bool, f: &mut Finder) {
    let c = input.constants;
    let base = u32::from(AuthSlot(slot(input.slots, c.auth(account))).window_base());
    for n in 0..c.approvals() {
        let id = c.approval(account, n);
        let a = ApprovalSlot(slot(input.slots, id));
        let (code, posted, request) = (a.response(), a.posted(), a.request_amount());
        let recorded = a.legs() & legs::AUTH_RECORD != 0;
        let presented = a.legs() & legs::CLEARING != 0;
        let no_approval = a.flags() & flags::NO_APPROVAL != 0;

        let expected = if n < base { "a code" } else { "0" };
        f.require((code != response::NONE) == (n < base), Invariant::V(7), id, "response", expected, code);

        let v8 = Invariant::V(8);
        if a.state() == state::OPEN {
            f.require(a.hold() != 0 && a.hold() == request, v8, id, "hold", format_args!("the request amount {request}, and not 0"), a.hold());
            f.require(recorded, v8, id, "legs", "bit 0 set", a.legs());
            f.equal(v8, id, "response", response::APPROVED.into(), code.into());
        } else {
            f.equal(v8, id, "hold", 0, a.hold().into());
        }

        let amount_fits = posted == 0 || posted == a.clearing_amount();
        let state_fits = match a.state() {
            state::CLEARED => posted != 0,
            state::PENDING | state::OPEN => posted == 0,
            _ => true,
        };
        let expected = format_args!("0 or {}, as state {} allows", a.clearing_amount(), a.state());
        f.require(amount_fits && state_fits, Invariant::V(9), id, "posted", expected, posted);

        if a.state() == state::DECLINED {
            let v10 = Invariant::V(10);
            f.require(recorded, v10, id, "legs", "bit 0 set", a.legs());
            f.require(!matches!(code, response::NONE | response::APPROVED), v10, id, "response", "a code of a decline", code);
            let expected = if no_approval { "not 0, as NO_APPROVAL is set" } else { "0, as NO_APPROVAL is clear" };
            f.require((posted != 0) == no_approval, v10, id, "posted", expected, posted);
        }
        if a.flags() & flags::OVER_CLEARED != 0 {
            let v11 = Invariant::V(11);
            f.equal(v11, id, "state", state::CLEARED.into(), a.state().into());
            f.equal(v11, id, "response", response::APPROVED.into(), code.into());
            f.require(posted > request, v11, id, "posted", format_args!("more than {request}"), posted);
            f.require(!no_approval, v11, id, "flags", "NO_APPROVAL clear", a.flags());
        }
        if clean {
            let v16 = Invariant::V(16);
            let expected = if presented { "not 0, as a clearing was received" } else { "0, as no clearing was received" };
            f.require((posted != 0) == presented, v16, id, "posted", expected, posted);
            let waiting = a.state() == state::PENDING && recorded && code != response::NONE;
            f.require(!waiting, v16, id, "state", "not PENDING, as record and response are there", a.state());
        }
        if input.well_formed {
            f.equal(Invariant::ApprovalFlags, id, "flags", 0, a.flags().into());
        }
    }
}

/// V13 over every slot.
// @spec NC-GYM-CARD-RULES-INV-013
fn reserved_bytes(input: &CheckInput<'_>, f: &mut Finder) {
    for kind in SlotKind::ALL {
        for id in input.constants.slots(kind) {
            let id = id as u32;
            reserved_is_zero(Invariant::V(13), kind, input.constants.rules_version(), id, slot(input.slots, id), f);
        }
    }
}

/// Notes the first byte of a slot that is reserved at this rules version and not zero.
fn reserved_is_zero(invariant: Invariant, kind: SlotKind, rules_version: u32, id: u32, bytes: &[u8; 64], f: &mut Finder) {
    if let Some(at) = reserved(kind, rules_version).iter().flat_map(Clone::clone).find(|&at| bytes[at] != 0) {
        f.require(false, invariant, id, "reserved", 0, format_args!("{:#04x} at byte {at}", bytes[at]));
    }
}

/// V17: the approvals the table counts as approved, each with one egress record, and no other record. A
/// violation names the approval's slot id and the record field `approval_slot`. An `APPROVED` log entry of a
/// request number from `N` on has no approval and is reported at its AUTH slot. A file that ends before the
/// image's offset is reported at slot 0 as well as by the records it lacks.
// @spec NC-GYM-CARD-RULES-INV-017, NC-GYM-CARD-PROOF-184
fn egress_records(input: &CheckInput<'_>, egress: &[u8], f: &mut Finder) {
    let c = input.constants;
    let v17 = Invariant::V(17);
    let promised = input.header.egress_record_offset;
    let there = (egress.len() / 128) as u64;
    f.require(there >= promised, v17, 0, "egress_record_offset", format_args!("{promised} records in the egress file"), there);

    // Per approval slot id: whether the table counts it as approved, and its records.
    let mut seen: BTreeMap<u32, (bool, u64)> = BTreeMap::new();
    for record in egress.chunks_exact(128).take(usize::try_from(promised).unwrap_or(usize::MAX)) {
        let id = u32::from_le_bytes(record[68..72].try_into().expect("4 bytes"));
        seen.entry(id).or_default().1 += 1;
    }
    for account in 0..c.accounts() {
        for n in 0..c.approvals() {
            let id = c.approval(account, n);
            if ApprovalSlot(slot(input.slots, id)).response() == response::APPROVED {
                seen.entry(id).or_default().0 = true;
            }
        }
        let auth = AuthSlot(slot(input.slots, c.auth(account)));
        for i in (0..LOG_ENTRIES).filter(|&i| log_entry(auth.decision_log(), i) == response::APPROVED) {
            let n = u32::from(auth.window_base()) + i;
            if n < c.approvals() {
                seen.entry(c.approval(account, n)).or_default().0 = true;
            } else {
                let expected = format_args!("no approval of a request from {} on", c.approvals());
                f.require(false, v17, c.auth(account), "decision_log", expected, format_args!("request {n} approved"));
            }
        }
    }
    for (id, (approved, records)) in seen {
        f.require(records == u64::from(approved), v17, id, "approval_slot", format_args!("{} egress records", u64::from(approved)), records);
    }
}

/// V18 between an image and one of an earlier epoch: nothing but what changed without leave.
// @spec NC-GYM-CARD-RULES-INV-018
pub(crate) fn transitions(input: &CheckInput<'_>, previous: &[u8]) -> Vec<Violation> {
    let v18 = Invariant::V(18);
    let rules_version = input.constants.rules_version();
    let mut f = Finder { epoch_id: input.header.epoch_id, violations: Vec::new() };
    for id in input.constants.slots(SlotKind::Statement) {
        let id = id as u32;
        let (before, now) = (slot(previous, id), slot(input.slots, id));
        if StatementSlot(before).status() != STATEMENT_IS_CUT || before == now {
            continue;
        }
        for field in fields(SlotKind::Statement, rules_version) {
            f.equal(v18, id, field.name, field.read(before), field.read(now));
        }
        if let Some(at) = reserved(SlotKind::Statement, rules_version).iter().flat_map(Clone::clone).find(|&at| before[at] != now[at]) {
            f.require(false, v18, id, "reserved", format_args!("{:#04x} at byte {at}", before[at]), format_args!("{:#04x}", now[at]));
        }
    }
    for id in input.constants.slots(SlotKind::Approval) {
        let id = id as u32;
        let (from, to) = (ApprovalSlot(slot(previous, id)).state(), ApprovalSlot(slot(input.slots, id)).state());
        let allowed = match from {
            _ if from == to => true,
            state::PENDING => matches!(to, state::OPEN | state::CLEARED | state::DECLINED),
            state::OPEN => to == state::CLEARED,
            _ => false,
        };
        f.require(allowed, v18, id, "state", format_args!("{from} or a state that may follow it"), to);
    }
    f.violations
}

/// An accepted CHECKPOINT of an ingress.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) struct Barrier {
    /// Its `sequence_id`.
    pub epoch_id: u64,
    /// Whether it is clean.
    pub clean: bool,
}

/// [`barriers`] without the epoch ids.
pub fn clean_barriers(ingress: &mut dyn Read, constants: &RunConstants) -> Result<BTreeMap<u64, bool>, ProofError> {
    Ok(barriers(ingress, constants)?.into_iter().map(|(position, barrier)| (position, barrier.clean)).collect())
}

/// For each accepted CHECKPOINT record of an ingress, by its position: its epoch id, and whether the barrier is clean, decided by
/// structure alone (§8, *Clean barriers*; PROOF-177, PROOF-178). An image's CHECKPOINT is at
/// `ingress_record_offset − 1`. Bytes after the last complete record are no record.
// @spec NC-GYM-CARD-PROOF-177, NC-GYM-CARD-PROOF-178
pub(crate) fn barriers(ingress: &mut dyn Read, constants: &RunConstants) -> Result<BTreeMap<u64, Barrier>, ProofError> {
    let mut ingress = BufReader::with_capacity(1 << 16, ingress);
    let mut host = ValidationCtx { layout_id: LAYOUT_ID, slot_count: constants.slot_count(), last_committed_epoch: 0 };
    let mut barriers = BTreeMap::new();
    let mut last_tick = None;
    // Whether only control records stand after the last effective TICK, or after the start without one.
    let mut clean = true;
    let mut bytes = [0u8; 128];
    for position in 0.. {
        match ingress.read_exact(&mut bytes) {
            Ok(()) => {}
            Err(e) if e.kind() == ErrorKind::UnexpectedEof => break,
            Err(e) => return Err(io_error(Path::new(files::INGRESS), &e)),
        }
        let record = record::from_bytes(&bytes);
        if !is_control(record.status_flag) {
            clean = false;
            continue;
        }
        if validate(&record, &host).is_err() {
            continue;
        }
        let ts = record.timestamp_ns;
        match record.status_flag {
            status::TICK if (constants.start_ns()..=constants.end_ns()).contains(&ts) && last_tick.is_none_or(|last| ts > last) => {
                last_tick = Some(ts);
                clean = true;
            }
            status::CHECKPOINT => {
                host.last_committed_epoch = record.sequence_id;
                barriers.insert(position, Barrier { epoch_id: record.sequence_id, clean });
            }
            status::END_OF_STREAM => break,
            _ => {}
        }
    }
    Ok(barriers)
}

/// The error of a file that cannot be read: 66 when it does not exist, else 74.
pub(crate) fn io_error(path: &Path, e: &std::io::Error) -> ProofError {
    let code = if e.kind() == ErrorKind::NotFound { "NC-E-INPUT-MISSING" } else { "NC-E-IO" };
    NcError::new(code, format!("{}: {e}", path.display())).into()
}

/// One stream of the suite `invariants`, by fixture name, run once uninterrupted or as a kill run.
#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) struct Case {
    pub fixture: String,
    pub killed: bool,
}

impl Case {
    /// The case id of `--case`, and the first part of the names of its assertions.
    fn id(&self) -> String {
        if self.killed {
            format!("{}-killed", self.fixture)
        } else {
            self.fixture.clone()
        }
    }
}

/// The cases of a scale, those of the smaller scales first (§3; PROOF-197 to PROOF-200).
// @spec NC-GYM-CARD-PROOF-198, NC-GYM-CARD-PROOF-199
pub(crate) fn cases(scale: Scale) -> Vec<Case> {
    let whole = |fixture: &str| Case { fixture: fixture.into(), killed: false };
    let mut cases = vec![whole("golden"), whole("hostile"), Case { fixture: "hostile-short".into(), killed: true }];
    if scale >= Scale::Release {
        cases.extend(mutation_kinds(1).iter().map(|kind| whole(&format!("hostile-{kind}"))));
        cases.push(whole("dense"));
    }
    if scale >= Scale::Long {
        cases.push(whole("slice"));
    }
    cases
}

/// Kills of the suite's kill run, under seed 1.
const KILLS: u32 = 25;

/// `attack invariants` (PROOF-197 to PROOF-200). Every assertion is named `<case>: <invariant>` and counted per
/// barrier, so that an invariant that was never evaluated over a stream is below its floor.
// @spec NC-GYM-CARD-PROOF-197, NC-GYM-CARD-PROOF-200, NC-GYM-CARD-PROOF-524
pub fn invariants(context: &SuiteContext) -> Result<SuiteReport, ProofError> {
    let mut cases = cases(context.scale);
    if let Some(id) = &context.case {
        cases.retain(|case| case.id() == *id);
        if cases.is_empty() {
            return Err(ProofError::usage(format!("the suite invariants has no case {id} at this scale")));
        }
    }
    let mut report = SuiteReport::new(Suite::Invariants, context.scale);
    report.single_case = context.case.is_some();
    for (id, part) in pool::run_cases(cases, |case| (case.id(), run_case(context, &case))) {
        match part {
            Ok(part) => report.merge(part),
            Err(e) => failed_case(&mut report, &id, &e),
        }
    }
    Ok(report)
}

/// Runs one stream through the command and judges what it left.
fn run_case(context: &SuiteContext, case: &Case) -> Result<SuiteReport, ProofError> {
    let mut report = SuiteReport::new(Suite::Invariants, context.scale);
    let dir = context.scratch.join(case.id());
    match std::fs::remove_dir_all(&dir) {
        Err(e) if e.kind() != ErrorKind::NotFound => return Err(io_error(&dir, &e)),
        _ => {}
    }
    let mut command = Command::new(&context.binary);
    command.arg("run").args(["--fixture", &case.fixture]).arg("--dir").arg(&dir);
    if case.killed {
        command.args(["--check-invariants", "--kill-seed", "1", "--kills", &KILLS.to_string()]);
    } else {
        command.args(["--keep-images", "all"]);
    }
    let output = command.output().map_err(|e| io_error(&context.binary, &e))?;
    let ended = output.status.code() == Some(0);
    let name = |assertion: &str| format!("{}: {assertion}", case.id());
    report.assert(&name("run"), ended, || format!("{}: {command:?}: {}", case.id(), String::from_utf8_lossy(&output.stderr)));
    report.floor(&name("run"), 1);
    if ended {
        if case.killed {
            judge_kill_run(&dir, &String::from_utf8_lossy(&output.stdout), &name, &mut report)?;
        } else {
            judge_images(&dir, &name, context.case.is_none(), &mut report)?;
        }
    }
    if report.failures.is_empty() {
        report.cases_passed += 1;
    } else {
        report.cases_failed += 1;
    }
    Ok(report)
}

/// The lives of a kill run check each image themselves as it is committed or restored, so the run's exit code 0
/// says that none was violated and its line `checked` how many were checked (PROOF-190 to PROOF-196).
fn judge_kill_run(dir: &Path, stdout: &str, name: &dyn Fn(&str) -> String, report: &mut SuiteReport) -> Result<(), ProofError> {
    let (_, barriers) = stream(dir)?;
    let expected = barriers.len() as u64;
    // The last such line is that of the killed run; a reference run may print one before it.
    let line = stdout.lines().rfind(|l| l.starts_with("checked")).unwrap_or("");
    let checked = line.split_whitespace().nth(1).and_then(|n| n.parse().ok()).unwrap_or(0);
    let what = name("epoch checked");
    for n in 0..expected {
        report.assert(&what, n < checked, || format!("{what}: {checked} of {expected} epochs"));
    }
    report.floor(&what, expected);
    // Each line of the kill list is a life; the one after a survivor above 0 resumed there.
    let mut survivor = 0u64;
    for life in stdout.lines().filter(|l| l.starts_with("--kill-at ")) {
        match survivor {
            0 => report.lives_fresh += 1,
            _ => report.lives_resumed += 1,
        }
        if !life.starts_with("--kill-at finish") {
            report.fault("kill", life.contains("survivor "));
        }
        if let Some((_, after)) = life.split_once("survivor ") {
            survivor = after.trim().parse().unwrap_or(0);
        }
    }
    let resumed = report.lives_resumed;
    report.assert(&name("a life resumed"), resumed > 0, || format!("{}: no life resumed above record 0", name("a life resumed")));
    report.floor(&name("a life resumed"), 1);
    Ok(())
}

/// The manifest and the barriers of the stream in `dir`.
fn stream(dir: &Path) -> Result<(Manifest, BTreeMap<u64, bool>), ProofError> {
    let manifest = Manifest::read(&dir.join(files::MANIFEST))?;
    let barriers = clean_barriers_of(dir, &run_constants(&manifest)?)?;
    Ok((manifest, barriers))
}

/// [`clean_barriers`] of the ingress of a run directory.
pub(crate) fn clean_barriers_of(dir: &Path, constants: &RunConstants) -> Result<BTreeMap<u64, bool>, ProofError> {
    let path = dir.join(files::INGRESS);
    clean_barriers(&mut std::fs::File::open(&path).map_err(|e| io_error(&path, &e))?, constants)
}

/// Checks the kept image of every barrier, in order, each against the one before it.
fn judge_images(dir: &Path, name: &dyn Fn(&str) -> String, floors: bool, report: &mut SuiteReport) -> Result<(), ProofError> {
    let (manifest, barriers) = stream(dir)?;
    let constants = run_constants(&manifest)?;
    let well_formed = manifest.kind() == Kind::WellFormed;
    let path = dir.join(files::EGRESS);
    let egress = std::fs::read(&path).map_err(|e| io_error(&path, &e))?;
    let mut kept = BTreeMap::new();
    for epoch_id in kept_epochs(dir)? {
        let path = rundir::image_path(dir, epoch_id);
        let image = match Image::read(&path)? {
            Some(Ok(image)) => image,
            Some(Err(why)) => return Err(ProofError::new(65, format!("{}: {why}", path.display()))),
            None => continue,
        };
        // The position of the image's CHECKPOINT.
        kept.insert(image.header.ingress_record_offset.wrapping_sub(1), image);
    }
    let mut previous: Option<&Image> = None;
    for (position, &clean) in &barriers {
        let image = kept.get(position);
        report.assert(&name("image kept"), image.is_some(), || format!("{}: none for the barrier at {position}", name("image kept")));
        if well_formed {
            report.assert(&name("barrier clean"), clean, || format!("{}: not at {position}", name("barrier clean")));
        }
        let Some(image) = image else { continue };
        let checked = check_image(&CheckInput {
            constants: &constants,
            well_formed,
            header: &image.header,
            slots: &image.slots,
            clean: Some(clean),
            egress: Some(&egress),
            previous: previous.map(|p| &p.slots[..]),
        });
        for &invariant in &checked.evaluated {
            let first = checked.violations.iter().find(|v| v.invariant == invariant);
            report.assert(&name(&invariant.name()), first.is_none(), || {
                let violation = first.map(Violation::to_string).unwrap_or_default();
                format!("{}: {violation}", name("violated"))
            });
        }
        previous = Some(image);
    }
    if floors {
        let all = barriers.len() as u64;
        let clean = barriers.values().filter(|&&clean| clean).count() as u64;
        report.floor(&name("image kept"), all.max(1));
        for n in (1..=13).chain([17]) {
            report.floor(&name(&Invariant::V(n).name()), all.max(1));
        }
        report.floor(&name(&Invariant::WindowOrder.name()), all.max(1));
        // The conditional ones: a stream without a clean barrier or with a single one fails the suite.
        for n in 14..=16 {
            report.floor(&name(&Invariant::V(n).name()), clean.max(1));
        }
        report.floor(&name(&Invariant::V(18).name()), all.saturating_sub(1).max(1));
        if well_formed {
            report.floor(&name("barrier clean"), all.max(1));
            for invariant in [Invariant::ReconBreaks, Invariant::TicksIgnored, Invariant::ApprovalFlags] {
                report.floor(&name(&invariant.name()), all.max(1));
            }
        }
    }
    Ok(())
}

/// The epoch ids of the files `epoch-<id>.img` in `images/`, ascending; none when there is no such directory.
pub(crate) fn kept_epochs(dir: &Path) -> Result<Vec<u64>, ProofError> {
    let images = dir.join(rundir::IMAGES);
    let entries = match std::fs::read_dir(&images) {
        Ok(entries) => entries,
        Err(e) if e.kind() == ErrorKind::NotFound => return Ok(Vec::new()),
        Err(e) => return Err(io_error(&images, &e)),
    };
    let mut epochs = Vec::new();
    for entry in entries {
        let file = entry.map_err(|e| io_error(&images, &e))?.file_name();
        let id = file.to_str().and_then(|n| n.strip_prefix("epoch-")?.strip_suffix(".img")?.parse::<u64>().ok());
        epochs.extend(id);
    }
    epochs.sort_unstable();
    Ok(epochs)
}

#[cfg(test)]
pub(crate) mod tests;
