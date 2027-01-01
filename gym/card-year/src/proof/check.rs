// lane: proof-check
//! The invariant checker (`proof-design.md` §8; `rules-design.md` §7). It judges bytes and calls no function
//! of the oracle, of `ops` or of `settle` (PROOF-179).

use super::attack_cmd::failed_case;
use super::image::Image;
use super::{pool, rundir, ProofError, Scale, Suite, SuiteContext, SuiteReport};
use crate::run::{files, run_constants};
use crate::wire::{
    dom, fields, flags, legs, log_entry, record, reserved, response, state, statement_flags, ApprovalSlot, AuthSlot, LedgerSlot, LegPayload, PaymentPayload,
    RecordKind, RunConstants, RunParams, SlotKind, StatementSlot, WorldSlot, DAY_NS, LAYOUT_ID, SECOND_NS, LOG_ENTRIES, MAX_AMOUNT, MAX_PAYMENT_NUMBER,
    MINIMUM_PAYMENT_DIVISOR, MINIMUM_PAYMENT_FLOOR, ACCOUNT_IS_PAST_DUE, REQUEST_LIMITS, STATEMENT_IS_CUT,
};
use crate::world::{mutation_kinds, Kind, Manifest};
use nanocrick::abi::{status, NC_RECFLAG_CRC_PRESENT};
use nanocrick::validate::{is_control, validate, ValidationCtx};
use nanocrick::{NcError, SavepointHeader, WireRecord};
use std::collections::{BTreeMap, BTreeSet};
use std::fmt::Display;
use std::io::{BufReader, ErrorKind, Read};
use std::path::Path;
use std::process::Command;

/// The highest rules version whose invariants the checker evaluates. At a higher one it evaluates none of them and names
/// each as skipped, since those it knows may have another form there.
const FOLLOWED: u32 = 5;
/// Why every invariant is skipped above [`FOLLOWED`].
pub const NOT_FOLLOWED: &str = "the checker follows rules versions 1 to 5 alone";

/// What a command that was asked for the invariants could not do in a run of this rules version, for its `not done` line.
// @spec NC-GYM-CARD-PROOF-188
pub(crate) fn not_followed(rules_version: u32) -> Option<String> {
    (rules_version > FOLLOWED).then(|| format!("V1 to V{LAST}, VL1 to VL{LAST_LIMIT}, INV-029, recon_breaks, ticks_ignored and approval_flags are skipped: {NOT_FOLLOWED}"))
}
/// The last V number the checker knows, that of rules version 4.
const LAST: u8 = 30;
/// The last VL number, of rules version 5.
const LAST_LIMIT: u8 = 5;

/// What the checker evaluates (§8, first table).
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub enum Invariant {
    /// `V1` to `V25` of `rules-design.md` §7 and `V26` to `V30` of `approval-life-design.md` §6, by number; `V19` to `V23`
    /// need rules version 2, `V24` and `V25` version 3, `V26` to `V30` version 4.
    V(u8),
    /// `VL1` to `VL5` of `mid-year-rule-design.md` §7, by number; they need rules version 5.
    Limit(u8),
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
    /// The name every output uses: `V1` to `V30`, `VL1` to `VL5`, `INV-029`, `recon_breaks`, `ticks_ignored`, `approval_flags`.
    pub fn name(self) -> String {
        match self {
            Invariant::V(n) => format!("V{n}"),
            Invariant::Limit(n) => format!("VL{n}"),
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
    /// Whether the barrier is clean, from [`stream_notes`]; for V14 to V16 and V21.
    pub clean: Option<bool>,
    /// The egress file, at least up to the header's offset; for V17.
    pub egress: Option<&'a [u8]>,
    /// The slot region of the latest image of an earlier epoch; for V18, V23, V29, V30 and VL4.
    pub previous: Option<&'a [u8]>,
    /// The notes of the whole ingress, from [`stream_notes`]; for V22 and VL5.
    pub notes: Option<&'a StreamNotes>,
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
    /// Whether it is credited: its number is above that of every accepted PAYMENT of the account before it or, from rules
    /// version 3 on, is that of none of them and at most five below the highest.
    pub taken: bool,
}

/// What VL5 needs of an accepted `LIMIT_SET` or `AUTH_DECIDE` (`mid-year-rule-design.md` §7).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct LimitNote {
    /// Its position in the ingress.
    pub position: u64,
    /// The account it is addressed to.
    pub account: u32,
    /// What it says.
    pub what: LimitEvent,
}

/// See [`LimitNote`].
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum LimitEvent {
    /// The first accepted `LIMIT_SET` of the account, with its value.
    Set(u16),
    /// The number of an accepted `AUTH_DECIDE` after it, above that of every such one before it: a *counting* request.
    Counts(u32),
}

/// What the checker notes in one pass over an ingress.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct StreamNotes {
    /// The accepted CHECKPOINTs by position. An image's is at `ingress_record_offset − 1`.
    pub barriers: BTreeMap<u64, Barrier>,
    /// The accepted PAYMENTs in stream order; none at rules version 1.
    pub payments: Vec<PaymentNote>,
    /// What VL5 needs of the limits and the requests, in stream order; nothing below rules version 5.
    pub limits: Vec<LimitNote>,
    /// The position of the first effective TICK of each UTC day that has one.
    pub first_ticks: BTreeMap<u64, u64>,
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

/// Seconds a hold lives, by the run parameters.
fn term(constants: &RunConstants) -> i64 {
    i64::from(constants.params().hold_days) * (DAY_NS / SECOND_NS) as i64
}

/// Evaluates the invariants over one image. Reads no file; accepts any slot bytes. Sums and bounds are
/// computed in a width that cannot overflow (`rules-design.md` §2.3).
// @spec NC-GYM-CARD-PROOF-174, NC-GYM-CARD-PROOF-175, NC-GYM-CARD-PROOF-176, NC-GYM-CARD-PROOF-179, NC-GYM-CARD-PROOF-186, NC-GYM-CARD-PROOF-187, NC-GYM-CARD-PROOF-188, NC-GYM-CARD-PROOF-545
// @spec NC-GYM-CARD-PROOF-586, NC-GYM-CARD-PROOF-587, NC-GYM-CARD-PROOF-588, NC-GYM-CARD-PROOF-589, NC-GYM-CARD-PROOF-592
// @spec NC-GYM-CARD-PROOF-591, NC-GYM-CARD-PROOF-1056, NC-GYM-CARD-PROOF-1057, NC-GYM-CARD-PROOF-1197, NC-GYM-CARD-PROOF-1198, NC-GYM-CARD-PROOF-1199, NC-GYM-CARD-PROOF-1200
// @spec NC-GYM-CARD-RULES-INV-019, NC-GYM-CARD-RULES-INV-020, NC-GYM-CARD-RULES-INV-021, NC-GYM-CARD-RULES-INV-035, NC-GYM-CARD-RULES-INV-038
// @spec NC-GYM-CARD-RULES-LIFE-034, NC-GYM-CARD-RULES-LIFE-035, NC-GYM-CARD-RULES-LIFE-036
// @spec NC-GYM-CARD-PROOF-1270, NC-GYM-CARD-PROOF-1271, NC-GYM-CARD-PROOF-1272, NC-GYM-CARD-PROOF-1274, NC-GYM-CARD-PROOF-1275, NC-GYM-CARD-PROOF-1278
// @spec NC-GYM-CARD-RULES-LIMIT-048, NC-GYM-CARD-RULES-LIMIT-049
pub fn check_image(input: &CheckInput<'_>) -> CheckReport {
    let mut report = CheckReport::default();
    if input.constants.rules_version() > FOLLOWED {
        let others = [Invariant::WindowOrder, Invariant::ReconBreaks, Invariant::TicksIgnored, Invariant::ApprovalFlags];
        report.skipped = (1..=LAST).map(Invariant::V).chain((1..=LAST_LIMIT).map(Invariant::Limit)).chain(others).map(|i| (i, NOT_FOLLOWED)).collect();
        return report;
    }
    let mut f = Finder { epoch_id: input.header.epoch_id, violations: Vec::new() };
    let clean = input.clean == Some(true);
    let [version_2, version_3, version_4, version_5] = [2, 3, 4, 5].map(|version| input.constants.rules_version() >= version);

    world(input, &mut f);
    for account in 0..input.constants.accounts() {
        books(input, account, &mut f);
        statements(input, account, &mut f);
        if version_2 {
            dues(input, account, &mut f);
        }
        if version_3 {
            late_fees(input, account, &mut f);
        }
        approvals(input, account, clean, &mut f);
        if version_4 {
            expiries(input, account, &mut f);
        }
        if version_5 {
            request_limit(input, account, &mut f);
        }
    }
    reserved_bytes(input, &mut f);
    report.evaluated.extend((1..=13).map(Invariant::V));
    if version_2 {
        report.evaluated.extend([19, 20].map(Invariant::V));
    }
    if version_3 {
        report.evaluated.extend([24, 25].map(Invariant::V));
    }
    if version_4 {
        report.evaluated.extend([26, 27, 28].map(Invariant::V));
    }
    if version_5 {
        report.evaluated.extend([1, 2, 3].map(Invariant::Limit));
    }

    let when_clean = (14..=16).chain(version_2.then_some(21)).map(Invariant::V);
    match input.clean {
        Some(true) => report.evaluated.extend(when_clean),
        Some(false) => report.skipped.extend(when_clean.map(|i| (i, "the barrier is not clean"))),
        None => report.skipped.extend(when_clean.map(|i| (i, "nothing says whether the barrier is clean"))),
    }
    match input.egress {
        Some(egress) => {
            egress_records(input, egress, &mut f);
            report.evaluated.push(Invariant::V(17));
        }
        None => report.skipped.push((Invariant::V(17), "no egress file")),
    }
    let between = [Some(18), version_2.then_some(23), version_4.then_some(29), version_4.then_some(30)].into_iter().flatten().map(Invariant::V).chain(version_5.then_some(Invariant::Limit(4)));
    match input.previous {
        Some(previous) => {
            f.violations.extend(transitions(input, previous));
            report.evaluated.extend(between);
        }
        None => report.skipped.extend(between.map(|i| (i, "no image of an earlier epoch"))),
    }
    match input.notes {
        _ if !version_2 => {}
        Some(notes) => {
            arrived_payments(input, &notes.payments, &mut f);
            report.evaluated.push(Invariant::V(22));
        }
        None => report.skipped.push((Invariant::V(22), "no ingress")),
    }
    match input.notes {
        _ if !version_5 => {}
        Some(notes) => {
            arrived_requests(input, notes, &mut f);
            report.evaluated.push(Invariant::Limit(5));
        }
        None => report.skipped.push((Invariant::Limit(5), "no ingress")),
    }
    report.evaluated.push(Invariant::WindowOrder);
    let well_formed_only = [Invariant::ReconBreaks, Invariant::TicksIgnored, Invariant::ApprovalFlags];
    if input.well_formed {
        report.evaluated.extend(well_formed_only);
    } else {
        report.skipped.extend(well_formed_only.map(|i| (i, "the stream is not well formed")));
    }

    report.evaluated.sort();
    report.skipped.sort_by_key(|(invariant, _)| *invariant);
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

/// The sums and figures of one account: V1, V2, V14, V15, V21 and INV-029.
// @spec NC-GYM-CARD-RULES-INV-001, NC-GYM-CARD-RULES-INV-002, NC-GYM-CARD-RULES-INV-014, NC-GYM-CARD-RULES-INV-015, NC-GYM-CARD-RULES-INV-029, NC-GYM-CARD-RULES-INV-032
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
    let paid = statement_payments(input, account) + cycle_payments(input, account);
    let charged = statement_fees(input, account) + cycle_fee(input, account);
    f.equal(Invariant::V(2), ledger_id, "posted_balance", posted - paid + charged, balance);
    if input.clean == Some(true) {
        let left = i128::from(auth.credit_limit()) - balance - holds;
        f.equal(Invariant::V(14), auth_id, "open_to_buy", left, auth.open_to_buy().into());
        f.require(auth.decision_log() == 0, Invariant::V(15), auth_id, "decision_log", 0, format_args!("{:#x}", auth.decision_log()));
        f.equal(Invariant::V(15), auth_id, "holds_window", 0, auth.holds_window().into());
        f.equal(Invariant::V(15), auth_id, "window_base", auth.window_next().into(), auth.window_base().into());
        if c.rules_version() >= 2 {
            f.equal(Invariant::V(21), ledger_id, "payments_window", 0, ledger.payments_window(c.rules_version()).into());
        }
    }
    let (base, next) = (auth.window_base(), auth.window_next());
    f.require(next >= base, Invariant::WindowOrder, auth_id, "window_next", format_args!("at least {base}"), next);
}

/// The cut statements of an account that exist: those below both `cycles_closed` and `C`.
fn cut_statements<'a>(input: &CheckInput<'a>, account: u32) -> impl Iterator<Item = StatementSlot<&'a [u8; 64]>> {
    let CheckInput { constants: c, slots, .. } = *input;
    let cut = u32::from(LedgerSlot(slot(slots, c.ledger(account))).cycles_closed()).min(c.statements());
    (0..cut).map(move |cycle| StatementSlot(slot(slots, c.statement(account, cycle))))
}

/// The sum of `payments` over the cut statements of an account; 0 at rules version 1, where no byte of them is read.
fn statement_payments(input: &CheckInput<'_>, account: u32) -> i128 {
    match input.constants.rules_version() {
        1 => 0,
        _ => cut_statements(input, account).map(|s| i128::from(s.payments())).sum(),
    }
}

/// `cycle_payments` of an account; 0 at rules version 1, where no byte of it is read.
fn cycle_payments(input: &CheckInput<'_>, account: u32) -> i128 {
    match input.constants.rules_version() {
        1 => 0,
        _ => LedgerSlot(slot(input.slots, input.constants.ledger(account))).cycle_payments().into(),
    }
}

/// The sum of `late_fee` over the cut statements of an account; 0 below rules version 3, where no byte of them is read.
fn statement_fees(input: &CheckInput<'_>, account: u32) -> i128 {
    match input.constants.rules_version() {
        1 | 2 => 0,
        _ => cut_statements(input, account).map(|s| i128::from(s.late_fee())).sum(),
    }
}

/// `cycle_late_fee` of an account; 0 below rules version 3, where no byte of it is read.
fn cycle_fee(input: &CheckInput<'_>, account: u32) -> i128 {
    match input.constants.rules_version() {
        1 | 2 => 0,
        _ => LedgerSlot(slot(input.slots, input.constants.ledger(account))).cycle_late_fee().into(),
    }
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
        let payments = if c.rules_version() >= 2 { i128::from(s.payments()) } else { 0 };
        let late_fee = if c.rules_version() >= 3 { i128::from(s.late_fee()) } else { 0 };
        f.equal(Invariant::V(3), id, "new_balance", previous + i128::from(s.purchases()) - payments + late_fee, new);
        last = new;

        let (closing, cut, due) = (s.closing_day(), s.cut_day(), s.due_day());
        let v6 = Invariant::V(6);
        let expected = format_args!("a day {cycle_day} of a month, before day {cut}");
        f.require(dom(closing) == cycle_day && closing < cut, v6, id, "closing_day", expected, closing);
        let earliest = u64::from(cut) + 21;
        let expected = format_args!("a day {due_dom} of a month, not before day {earliest}");
        f.require(i32::from(dom(due)) == due_dom && u64::from(due) >= earliest, v6, id, "due_day", expected, due);
    }
    let expected = last + i128::from(ledger.cycle_purchases()) - cycle_payments(input, account) + cycle_fee(input, account);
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

/// The minimum payment for a balance that contains this late fee (`rules-design.md` §6.5).
fn minimum_payment(balance: i64, late_fee: u16) -> i64 {
    if balance <= 0 {
        return 0;
    }
    balance.min(MAX_AMOUNT).min((balance / MINIMUM_PAYMENT_DIVISOR + i64::from(late_fee)).max(MINIMUM_PAYMENT_FLOOR))
}

/// What one table says about the due test of a statement.
struct DueTest {
    /// The statement's due day lies before the day up to which the credits are known.
    tested: bool,
    /// The last settlement step was the one that ended the due day, so that the credits are those the test saw.
    exact: bool,
    minimum: i64,
    credits: i64,
}

impl DueTest {
    /// Requires a past-due mark that this test can have left.
    fn judge(&self, mark: u8, slot: u32, field: &'static str, f: &mut Finder) {
        let missed = self.credits < self.minimum;
        let must = missed && (self.tested || self.exact);
        let may = self.tested && self.minimum > 0 && (missed || !self.exact);
        let expected = match (must, may) {
            (true, true) => "1",
            (false, true) => "0 or 1",
            (false, false) => "0",
            (true, false) => "no value: the credits miss the minimum, and the table does not allow a mark",
        };
        let holds = match mark {
            0 => !must,
            1 => may,
            _ => false,
        };
        f.require(holds, Invariant::V(20), slot, field, expected, mark);
    }
}

/// The minimum payments and past-due marks of one account from rules version 2 on: V19 and V20, over the statements below
/// both `cycles_closed` and `C`.
// @spec NC-GYM-CARD-RULES-INV-030, NC-GYM-CARD-RULES-INV-031
fn dues(input: &CheckInput<'_>, account: u32, f: &mut Finder) {
    let c = input.constants;
    let (world, ledger_id) = (WorldSlot(slot(input.slots, 0)), c.ledger(account));
    let ledger = LedgerSlot(slot(input.slots, ledger_id));
    let v20 = Invariant::V(20);
    let mut before: Option<StatementSlot<&[u8; 64]>> = None;
    for cycle in 0..u32::from(ledger.cycles_closed()).min(c.statements()) {
        let id = c.statement(account, cycle);
        let s = StatementSlot(slot(input.slots, id));
        let late_fee = if c.rules_version() >= 3 { s.late_fee() } else { 0 };
        f.equal(Invariant::V(19), id, "minimum_due", minimum_payment(s.new_balance(), late_fee).into(), s.minimum_due().into());
        // `PAST_DUE` is bit 0 and the only one, so the byte is the mark.
        const _: () = assert!(statement_flags::PAST_DUE == 1);
        match before {
            None => f.equal(v20, id, "flags", 0, s.flags().into()),
            Some(z) => {
                let test = DueTest { tested: z.due_day() < s.closing_day(), exact: false, minimum: z.minimum_due().into(), credits: s.payments() };
                test.judge(s.flags(), id, "flags", f);
            }
        }
        before = Some(s);
    }
    match before {
        None => f.equal(v20, ledger_id, "past_due", 0, ledger.past_due().into()),
        Some(z) => {
            let today = u64::from(c.params().start_day) + u64::from(world.days_closed());
            let test = DueTest {
                tested: u64::from(z.due_day()) < today,
                exact: u128::from(world.last_settle_ns()) == (u128::from(z.due_day()) + 1) * u128::from(DAY_NS),
                minimum: z.minimum_due().into(),
                credits: ledger.cycle_payments(),
            };
            test.judge(ledger.past_due(), ledger_id, "past_due", f);
        }
    }
}

/// How many statements before a missed minimum's cycle are searched for a late fee (`rules-design.md` §6.6).
const CYCLES_LOOKED_BACK: u32 = 6;

/// The late fees of one account at rules version 3, each derived again from the statements before it: V24 on every cut
/// statement, V25 on the ledger.
// @spec NC-GYM-CARD-RULES-INV-036, NC-GYM-CARD-RULES-INV-037, NC-GYM-CARD-PROOF-1056, NC-GYM-CARD-PROOF-1060
fn late_fees(input: &CheckInput<'_>, account: u32, f: &mut Finder) {
    let c = input.constants;
    let cut: Vec<_> = cut_statements(input, account).collect();
    // What the missed minimum of the statement before this cycle costs. The first cycle has none before it.
    let charged = |missed: bool, cycle: usize| -> u32 {
        let Some(last) = cycle.checked_sub(1).filter(|_| missed) else { return 0 };
        let searched = &cut[cycle.saturating_sub(CYCLES_LOOKED_BACK as usize)..cycle];
        let again = searched.iter().any(|s| s.late_fee() != 0);
        let amount = if again { c.params().late_fee_repeat } else { c.params().late_fee_first };
        amount.min(cut[last].minimum_due())
    };
    for (cycle, s) in cut.iter().enumerate() {
        let expected = charged(s.flags() & statement_flags::PAST_DUE != 0, cycle);
        f.equal(Invariant::V(24), c.statement(account, cycle as u32), "late_fee", expected.into(), s.late_fee().into());
    }
    let ledger = LedgerSlot(slot(input.slots, c.ledger(account)));
    let expected = charged(ledger.past_due() == ACCOUNT_IS_PAST_DUE, cut.len());
    f.equal(Invariant::V(25), c.ledger(account), "cycle_late_fee", expected.into(), ledger.cycle_late_fee().into());
}

/// How far below the highest number of an account a payment is still taken from rules version 3 on
/// (`rules-design.md` §5.6), and so how many numbers `payments_owed` has a bit for.
const NUMBERS_OWED: u16 = 5;

/// V22: every account's ledger against the payments that arrived before the image's CHECKPOINT. An account that was
/// paid nothing is judged like any other. What `payments_owed` has to be follows from the numbers of the stream and from
/// no byte of the image.
// @spec NC-GYM-CARD-RULES-INV-033, NC-GYM-CARD-PROOF-589, NC-GYM-CARD-PROOF-1171, NC-GYM-CARD-PROOF-1172, NC-GYM-CARD-PROOF-1173
fn arrived_payments(input: &CheckInput<'_>, payments: &[PaymentNote], f: &mut Finder) {
    let c = input.constants;
    let v22 = Invariant::V(22);
    let arrived = || payments.iter().filter(|note| note.position < input.header.ingress_record_offset);
    // Per account: one more than the highest number taken, and the sum taken.
    let mut taken = vec![(0u32, 0i128); c.accounts() as usize];
    for note in arrived().filter(|note| note.taken) {
        let (next, sum) = &mut taken[note.account as usize];
        *next = (*next).max(u32::from(note.number) + 1);
        *sum += i128::from(note.amount);
    }
    if c.rules_version() >= 3 {
        // Bit `k` is that of the number `next - 2 - k`. A number has none once it has arrived.
        let mut owed: Vec<u8> = taken.iter().map(|&(next, _)| (0..NUMBERS_OWED).filter(|&k| next >= 2 + u32::from(k)).map(|k| 1 << k).sum()).collect();
        for note in arrived() {
            let (next, _) = taken[note.account as usize];
            if let Some(k) = next.checked_sub(2 + u32::from(note.number)).filter(|&k| k < NUMBERS_OWED.into()) {
                owed[note.account as usize] &= !(1 << k);
            }
        }
        for (account, expected) in (0..).zip(owed) {
            let id = c.ledger(account);
            f.equal(v22, id, "payments_owed", expected.into(), LedgerSlot(slot(input.slots, id)).payments_owed().into());
        }
    }
    for (account, (next, sum)) in (0..).zip(taken) {
        let id = c.ledger(account);
        let ledger = LedgerSlot(slot(input.slots, id));
        f.equal(v22, id, "payment_next", next.into(), ledger.payment_next().into());
        let waiting = sum - cycle_payments(input, account) - statement_payments(input, account);
        f.equal(v22, id, "payments_window", waiting, ledger.payments_window(c.rules_version()).into());
    }
}

/// Each approval of one account by itself: V7 to V11, V16 and the flags of a well-formed stream. From rules version 4 on V11
/// allows a purchase above the approval to have come after the hold had ended by time.
// @spec NC-GYM-CARD-RULES-INV-007, NC-GYM-CARD-RULES-INV-008, NC-GYM-CARD-RULES-INV-009, NC-GYM-CARD-RULES-INV-010, NC-GYM-CARD-RULES-INV-011, NC-GYM-CARD-RULES-INV-016, NC-GYM-CARD-RULES-INV-024, NC-GYM-CARD-RULES-LIFE-027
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
            if c.rules_version() >= 4 {
                let expected = format_args!("{} or {}", state::CLEARED, state::EXPIRED);
                f.require(matches!(a.state(), state::CLEARED | state::EXPIRED), v11, id, "state", expected, a.state());
            } else {
                f.equal(v11, id, "state", state::CLEARED.into(), a.state().into());
            }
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

/// What one table shows of the holds of one account that end by time, from rules version 4 on: V26, V27 and V28.
// @spec NC-GYM-CARD-RULES-LIFE-029, NC-GYM-CARD-RULES-LIFE-030, NC-GYM-CARD-RULES-LIFE-031, NC-GYM-CARD-PROOF-1197, NC-GYM-CARD-PROOF-1201
fn expiries(input: &CheckInput<'_>, account: u32, f: &mut Finder) {
    let c = input.constants;
    let last = WorldSlot(slot(input.slots, 0)).last_settle_ns();
    let p = if last == 0 { c.start_ns() } else { last };
    // The stored second at which the last closed day ended. A table of any bytes may put it before the first one.
    let ended = (i128::from(p / DAY_NS) * i128::from(DAY_NS) - i128::from(c.open_ns())).div_euclid(SECOND_NS.into());
    let over = ended - i128::from(term(c));
    for n in 0..c.approvals() {
        let id = c.approval(account, n);
        let a = ApprovalSlot(slot(input.slots, id));
        let expired = a.state() == state::EXPIRED;
        if a.state() == state::OPEN {
            f.require(i128::from(a.settled_s()) > over, Invariant::V(26), id, "settled_s", format_args!("more than {over}"), a.settled_s());
        }
        let late = expired && a.posted() != 0;
        let expected = if late { "AFTER_END set" } else { "AFTER_END clear" };
        f.require((a.flags() & flags::AFTER_END != 0) == late, Invariant::V(27), id, "flags", expected, a.flags());
        if expired {
            let v28 = Invariant::V(28);
            if a.legs() & legs::AUTH_RECORD == 0 {
                f.require(false, v28, id, "legs", "bit 0 set", a.legs());
            } else if a.response() != response::APPROVED {
                f.require(false, v28, id, "response", response::APPROVED, a.response());
            } else if a.hold() != 0 {
                f.require(false, v28, id, "hold", 0, a.hold());
            } else {
                f.require(a.flags() & flags::NO_APPROVAL == 0, v28, id, "flags", "NO_APPROVAL clear", a.flags());
            }
        }
    }
}

/// What one table shows of the request limit of one account: VL1, VL2 and VL3, each with the first field that breaks it.
// @spec NC-GYM-CARD-RULES-LIMIT-043, NC-GYM-CARD-RULES-LIMIT-044, NC-GYM-CARD-RULES-LIMIT-045, NC-GYM-CARD-RULES-LIMIT-051, NC-GYM-CARD-PROOF-1270, NC-GYM-CARD-PROOF-1273
fn request_limit(input: &CheckInput<'_>, account: u32, f: &mut Finder) {
    let c = input.constants;
    let id = c.auth(account);
    let a = AuthSlot(slot(input.slots, id));
    let (limit, count, next) = (a.request_limit(), a.cycle_requests(), a.limit_next());
    if limit == 0 {
        if let Some((field, found)) = [("cycle_requests", count), ("limit_next", next)].into_iter().find(|(_, value)| *value != 0) {
            f.require(false, Invariant::Limit(1), id, field, 0, found);
        }
    }
    let bounds = [("cycle_requests", count, limit), ("cycle_requests", count, next), ("limit_next", next, a.window_next())];
    if let Some((field, found, most)) = bounds.into_iter().find(|(_, value, most)| value > most) {
        f.require(false, Invariant::Limit(2), id, field, format_args!("at most {most}"), found);
    }
    // The highest request number with the code 5, whose slot or log entry asks the most of `limit_next`.
    let in_slots = (0..c.approvals()).rfind(|&n| ApprovalSlot(slot(input.slots, c.approval(account, n))).response() == response::DECLINED_LIMIT);
    let in_log = (0..LOG_ENTRIES).rfind(|&i| log_entry(a.decision_log(), i) == response::DECLINED_LIMIT).map(|i| u32::from(a.window_base()) + i);
    if let Some(n) = in_slots.max(in_log) {
        let vl3 = Invariant::Limit(3);
        if limit == 0 {
            f.require(false, vl3, id, "request_limit", format_args!("not 0, as request {n} has code 5"), limit);
        } else if a.status() != 1 {
            f.require(false, vl3, id, "status", format_args!("1, as request {n} has code 5"), a.status());
        } else {
            f.require(n < u32::from(next), vl3, id, "limit_next", format_args!("more than {n}"), next);
        }
    }
}

/// VL5: the limit and the two numbers of every account are those that its records before the barrier give.
// @spec NC-GYM-CARD-RULES-LIMIT-047, NC-GYM-CARD-PROOF-1272, NC-GYM-CARD-PROOF-1273
fn arrived_requests(input: &CheckInput<'_>, notes: &StreamNotes, f: &mut Finder) {
    let c = input.constants;
    let before = |position: u64| position < input.header.ingress_record_offset;
    // By account: the limit, one more than the greatest number, and the counting requests of the open cycle.
    let mut given = vec![(0u16, 0u32, 0u32); c.accounts() as usize];
    // The position of the last step that closed a cycle of the account, if one did.
    let closed = |account: u32| cut_statements(input, account).last().and_then(|s| notes.first_ticks.get(&s.cut_day().into())).copied();
    let closed: Vec<Option<u64>> = (0..c.accounts()).map(closed).collect();
    for note in notes.limits.iter().take_while(|note| before(note.position)) {
        let (limit, next, count) = &mut given[note.account as usize];
        match note.what {
            LimitEvent::Set(value) => *limit = value,
            LimitEvent::Counts(number) => {
                *next = number + 1;
                *count += u32::from(closed[note.account as usize].is_none_or(|step| note.position > step));
            }
        }
    }
    for (account, (limit, next, count)) in (0..c.accounts()).zip(given) {
        let id = c.auth(account);
        let a = AuthSlot(slot(input.slots, id));
        let fields = [
            ("request_limit", u32::from(limit), a.request_limit()),
            ("cycle_requests", count.min(limit.into()), a.cycle_requests()),
            ("limit_next", next, a.limit_next()),
        ];
        if let Some((field, expected, found)) = fields.into_iter().find(|(_, expected, found)| *expected != u32::from(*found)) {
            f.require(false, Invariant::Limit(5), id, field, expected, found);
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

/// V18, from rules version 2 on V23, from version 4 on V29 and V30 and from version 5 on VL4, between an image and one of an
/// earlier epoch: nothing but what changed without leave.
// @spec NC-GYM-CARD-RULES-INV-018, NC-GYM-CARD-RULES-INV-034, NC-GYM-CARD-RULES-LIFE-028, NC-GYM-CARD-PROOF-644
// @spec NC-GYM-CARD-RULES-LIFE-032, NC-GYM-CARD-RULES-LIFE-033, NC-GYM-CARD-PROOF-1198, NC-GYM-CARD-PROOF-1201
// @spec NC-GYM-CARD-RULES-LIMIT-046, NC-GYM-CARD-PROOF-1271, NC-GYM-CARD-PROOF-1273
pub(crate) fn transitions(input: &CheckInput<'_>, previous: &[u8]) -> Vec<Violation> {
    if input.constants.rules_version() > FOLLOWED {
        return Vec::new();
    }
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
        let (before, now) = (ApprovalSlot(slot(previous, id)), ApprovalSlot(slot(input.slots, id)));
        let (from, to) = (before.state(), now.state());
        let allowed = match from {
            _ if from == to => true,
            state::PENDING => matches!(to, state::OPEN | state::CLEARED | state::DECLINED) || to == state::EXPIRED && rules_version >= 4,
            state::OPEN => to == state::CLEARED || to == state::EXPIRED && rules_version >= 4,
            _ => false,
        };
        f.require(allowed, v18, id, "state", format_args!("{from} or a state that may follow it"), to);
        if rules_version >= 4 && from == state::OPEN {
            let (confirmed, second) = (i64::from(before.settled_s()), i64::from(now.settled_s()));
            let end = confirmed + term(input.constants);
            f.require(to != state::EXPIRED || second >= end, Invariant::V(29), id, "settled_s", format_args!("at least {end}"), second);
            f.require(to != state::OPEN || second == confirmed, Invariant::V(30), id, "settled_s", confirmed, second);
        }
    }
    for id in input.constants.slots(SlotKind::Ledger).filter(|_| rules_version >= 2) {
        let id = id as u32;
        let (before, now) = (LedgerSlot(slot(previous, id)), LedgerSlot(slot(input.slots, id)));
        let lost = before.cycles_closed() == now.cycles_closed() && before.past_due() == 1 && now.past_due() == 0;
        f.require(!lost, Invariant::V(23), id, "past_due", "1, as at the earlier barrier of the same cycle", now.past_due());
    }
    for account in (0..input.constants.accounts()).filter(|_| rules_version >= 5) {
        let (id, ledger) = (input.constants.auth(account), input.constants.ledger(account));
        let (before, now) = (AuthSlot(slot(previous, id)), AuthSlot(slot(input.slots, id)));
        let [closed, closed_now] = [previous, input.slots].map(|slots| LedgerSlot(slot(slots, ledger)).cycles_closed());
        let vl4 = Invariant::Limit(4);
        if before.request_limit() != 0 && now.request_limit() != before.request_limit() {
            f.require(false, vl4, id, "request_limit", before.request_limit(), now.request_limit());
        } else if closed == closed_now && now.cycle_requests() < before.cycle_requests() {
            f.require(false, vl4, id, "cycle_requests", format_args!("at least {}", before.cycle_requests()), now.cycle_requests());
        } else {
            let (least, next) = (before.limit_next(), now.limit_next());
            f.require(next >= least, vl4, id, "limit_next", format_args!("at least {least}"), next);
        }
    }
    f.violations
}

/// An accepted CHECKPOINT of an ingress.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Barrier {
    /// Its `sequence_id`.
    pub epoch_id: u64,
    /// Whether it is clean.
    pub clean: bool,
}

/// The barriers of [`stream_notes`], each clean or not.
pub fn clean_barriers(ingress: &mut dyn Read, constants: &RunConstants) -> Result<BTreeMap<u64, bool>, ProofError> {
    Ok(stream_notes(ingress, constants)?.barriers.into_iter().map(|(position, barrier)| (position, barrier.clean)).collect())
}

/// The account and the number of a PAYMENT that passes the application checks of `rules-design.md` §3.4, written out
/// here and not taken from the operators (PROOF-590). The host checks are the engine's.
fn payment_of(record: &WireRecord, c: &RunConstants) -> Option<(u32, u16)> {
    let payload = PaymentPayload(&record.payload);
    let first = c.ledger(0);
    let account = record.domain_id.checked_sub(first).filter(|&a| a < c.accounts())?;
    let accepted = record.record_flags & NC_RECFLAG_CRC_PRESENT != 0
        && (c.open_ns()..c.end_ns()).contains(&record.timestamp_ns)
        && record.category_code == RecordKind::Payment.code()
        && (1..=MAX_AMOUNT).contains(&record.primary_value)
        && record.secondary_value == 0
        && payload.account_slot() == c.auth(account)
        && payload.payment_number() <= MAX_PAYMENT_NUMBER
        && payload.reserved_is_zero();
    accepted.then(|| (account, payload.payment_number()))
}

/// The account and the value of a `LIMIT_SET` that passes the application checks of `rules-design.md` §3.3 and §3.4, or the
/// account and the number of such an `AUTH_DECIDE`, written out here and not taken from the operators (PROOF-1272). The host
/// checks are the engine's.
// @spec NC-GYM-CARD-PROOF-1272
fn limit_or_request_of(record: &WireRecord, c: &RunConstants) -> Option<(u32, LimitEvent)> {
    let account = record.domain_id.checked_sub(c.auth(0)).filter(|&a| a < c.accounts())?;
    let sound = record.record_flags & NC_RECFLAG_CRC_PRESENT != 0
        && (c.open_ns()..c.end_ns()).contains(&record.timestamp_ns)
        && record.secondary_value == 0;
    if !sound {
        return None;
    }
    if record.category_code == RecordKind::LimitSet.code() {
        let value = Some(record.primary_value).filter(|v| REQUEST_LIMITS.contains(v) && record.payload == [0; 64])?;
        return Some((account, LimitEvent::Set(u16::try_from(value).ok()?)));
    }
    let payload = LegPayload(&record.payload);
    let number = payload.approval_slot().checked_sub(c.approval(account, 0)).filter(|&n| n < c.approvals())?;
    let accepted = record.category_code == RecordKind::AuthDecide.code()
        && (1..=MAX_AMOUNT).contains(&record.primary_value)
        && payload.account_slot() == record.domain_id
        && payload.reserved_is_zero();
    accepted.then_some((account, LimitEvent::Counts(number)))
}

/// Reads an ingress once and notes its accepted CHECKPOINTs and PAYMENTs, its effective TICKs, and the limits and requests of VL5. Whether a barrier is clean is decided by
/// structure alone (§8, *Clean barriers*; PROOF-177, PROOF-178). Bytes after the last complete record are no record.
// @spec NC-GYM-CARD-PROOF-177, NC-GYM-CARD-PROOF-178, NC-GYM-CARD-PROOF-590, NC-GYM-CARD-PROOF-1171, NC-GYM-CARD-PROOF-1172, NC-GYM-CARD-PROOF-1272
pub fn stream_notes(ingress: &mut dyn Read, constants: &RunConstants) -> Result<StreamNotes, ProofError> {
    let mut ingress = BufReader::with_capacity(1 << 16, ingress);
    let mut host = ValidationCtx { layout_id: LAYOUT_ID, slot_count: constants.slot_count(), last_committed_epoch: 0 };
    let mut notes = StreamNotes::default();
    // The numbers accepted so far, by account.
    let mut numbers: BTreeMap<u32, BTreeSet<u16>> = BTreeMap::new();
    // By limited account, one more than the greatest request number since its limit.
    let mut limited: BTreeMap<u32, u32> = BTreeMap::new();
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
            if constants.rules_version() >= 2 && validate(&record, &host).is_ok() {
                if let Some((account, number)) = payment_of(&record, constants) {
                    let before = numbers.entry(account).or_default();
                    let out_of_turn = |highest: u16| constants.rules_version() >= 3 && !before.contains(&number) && highest - number <= NUMBERS_OWED;
                    let taken = before.last().is_none_or(|&highest| number > highest || out_of_turn(highest));
                    before.insert(number);
                    notes.payments.push(PaymentNote { position, account, number, amount: record.primary_value, taken });
                }
                if constants.rules_version() >= 5 {
                    if let Some((account, what)) = limit_or_request_of(&record, constants) {
                        let new = match (what, limited.get_mut(&account)) {
                            (LimitEvent::Set(_), None) => limited.insert(account, 0).is_none(),
                            (LimitEvent::Counts(number), Some(next)) if number >= *next => {
                                *next = number + 1;
                                true
                            }
                            _ => false,
                        };
                        if new {
                            notes.limits.push(LimitNote { position, account, what });
                        }
                    }
                }
            }
            continue;
        }
        if validate(&record, &host).is_err() {
            continue;
        }
        let ts = record.timestamp_ns;
        match record.status_flag {
            status::TICK if (constants.start_ns()..=constants.end_ns()).contains(&ts) && last_tick.is_none_or(|last| ts > last) => {
                last_tick = Some(ts);
                notes.first_ticks.entry(ts / DAY_NS).or_insert(position);
                clean = true;
            }
            status::CHECKPOINT => {
                host.last_committed_epoch = record.sequence_id;
                notes.barriers.insert(position, Barrier { epoch_id: record.sequence_id, clean });
            }
            status::END_OF_STREAM => break,
            _ => {}
        }
    }
    Ok(notes)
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

/// The cases of a scale, those of the smaller scales first (§3; PROOF-197 to PROOF-200, PROOF-595, PROOF-596).
// @spec NC-GYM-CARD-PROOF-198, NC-GYM-CARD-PROOF-199, NC-GYM-CARD-PROOF-595, NC-GYM-CARD-PROOF-596, NC-GYM-CARD-PROOF-1063, NC-GYM-CARD-PROOF-1203, NC-GYM-CARD-PROOF-1266
pub(crate) fn cases(scale: Scale) -> Vec<Case> {
    let whole = |fixture: &str| Case { fixture: fixture.into(), killed: false };
    let mut cases = vec![whole("golden"), whole("hostile"), Case { fixture: "hostile-short".into(), killed: true }];
    cases.extend(["payments", "hostile-payments", "fees", "hostile-fees", "expiry", "hostile-expiry", "limits", "hostile-limits"].map(whole));
    if scale >= Scale::Release {
        cases.extend(mutation_kinds(1).iter().map(|kind| whole(&format!("hostile-{kind}"))));
        cases.push(whole("dense"));
        let of_version_2 = mutation_kinds(2).iter().filter(|kind| !mutation_kinds(1).contains(kind));
        cases.extend(of_version_2.map(|kind| whole(&format!("hostile-payments-{kind}"))));
        cases.push(whole("hostile-expiry-clearing_after_expiry"));
        cases.extend(super::fixtures::hostile_limits_kinds().iter().map(|name| whole(name)));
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
    for (id, part) in pool::run_cases(cases, |case| (case.id(), pool::guarded(|| run_case(context, &case)))) {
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
    let output = command.stdin(super::rundir::process::input()?).output().map_err(|e| io_error(&context.binary, &e))?;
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
    let (_, notes) = stream(dir)?;
    let expected = notes.barriers.len() as u64;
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

/// The manifest and the notes of the stream in `dir`.
fn stream(dir: &Path) -> Result<(Manifest, StreamNotes), ProofError> {
    let manifest = Manifest::read(&dir.join(files::MANIFEST))?;
    let notes = stream_notes_of(dir, &run_constants(&manifest)?)?;
    Ok((manifest, notes))
}

/// The constants of the same run under another rules version.
pub(crate) fn at_version(constants: &RunConstants, rules_version: u32) -> Result<RunConstants, ProofError> {
    RunConstants::new(&RunParams { rules_version, ..*constants.params() }).map_err(|e| ProofError::new(65, e.to_string()))
}

/// [`stream_notes`] of the ingress of a run directory.
pub(crate) fn stream_notes_of(dir: &Path, constants: &RunConstants) -> Result<StreamNotes, ProofError> {
    let path = dir.join(files::INGRESS);
    stream_notes(&mut std::fs::File::open(&path).map_err(|e| io_error(&path, &e))?, constants)
}

/// Requires that the checker evaluated something on the image of a barrier. A single case has no floors, so without this an
/// image that every invariant skipped would pass.
// @spec NC-GYM-CARD-PROOF-676
fn image_judged(report: &mut SuiteReport, name: &dyn Fn(&str) -> String, position: u64, checked: &CheckReport) {
    report.assert(&name("image judged"), !checked.evaluated.is_empty(), || format!("{}: no invariant was evaluated at {position}", name("image judged")));
}

/// Checks the kept image of every barrier, in order, each against the one before it.
fn judge_images(dir: &Path, name: &dyn Fn(&str) -> String, floors: bool, report: &mut SuiteReport) -> Result<(), ProofError> {
    let (manifest, notes) = stream(dir)?;
    let barriers = &notes.barriers;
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
    for (position, &Barrier { clean, .. }) in barriers {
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
            notes: Some(&notes),
        });
        image_judged(report, name, *position, &checked);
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
        let clean = barriers.values().filter(|barrier| barrier.clean).count() as u64;
        report.floor(&name("image kept"), all.max(1));
        report.floor(&name("image judged"), all.max(1));
        let version_2 = |n: u8| (constants.rules_version() >= 2).then_some(n);
        let version_3 = |n: u8| (constants.rules_version() >= 3).then_some(n);
        let version_4 = |n: u8| (constants.rules_version() >= 4).then_some(n);
        let of_one_image = [19, 20, 22].into_iter().filter_map(version_2).chain([24, 25].into_iter().filter_map(version_3)).chain((26..=28).filter_map(version_4));
        for n in (1..=13).chain([17]).chain(of_one_image) {
            report.floor(&name(&Invariant::V(n).name()), all.max(1));
        }
        report.floor(&name(&Invariant::WindowOrder.name()), all.max(1));
        let limits: &[(u8, u64)] = if constants.rules_version() >= 5 { &[(1, all), (2, all), (3, all), (4, all.saturating_sub(1)), (5, all)] } else { &[] };
        for &(n, barriers) in limits {
            report.floor(&name(&Invariant::Limit(n).name()), barriers.max(1));
        }
        // The conditional ones: a stream without a clean barrier or with a single one fails the suite.
        for n in (14..=16).chain(version_2(21)) {
            report.floor(&name(&Invariant::V(n).name()), clean.max(1));
        }
        for n in [18].into_iter().chain(version_2(23)).chain([29, 30].into_iter().filter_map(version_4)) {
            report.floor(&name(&Invariant::V(n).name()), all.saturating_sub(1).max(1));
        }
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
