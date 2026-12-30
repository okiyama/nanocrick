// lane: world-check
//! The stream checker (`world-design.md` §7, §11). A function of a file and a manifest: this file names
//! neither the generator nor a model (WORLD-107).
//!
//! The file is read once, record by record. Each property has one method that judges the next record
//! against what the property needs to know of the records before it, and notes the first position at
//! which it fails. Since records are judged in order, that is the smallest one (WORLD-110). What can
//! only be missing is judged after the last record.

use super::{Manifest, RecordCounts, Rules, WorldError, WorldParams};
use crate::wire::record::{classify, from_bytes, is_sealed};
use crate::wire::{
    dom, AccountOpenPayload, Leg, LegPayload, PaymentPayload, RecordClass, RecordKind, RunConstants, RunParams, DAY_NS, DAY_S, LAYOUT_ID, MAX_AMOUNT,
    MAX_CYCLE_DAY, SECOND_NS,
};
use nanocrick::WireRecord;
use nc_abi::{status, NC_RECFLAG_CRC_PRESENT};
use sha2::{Digest, Sha256};
use std::collections::{BTreeMap, BTreeSet};
use std::fs::File;
use std::io::{BufReader, ErrorKind, Read};
use std::path::Path;

/// A well-formed property by its number in §7, 1 to 20, and the position of §7.1.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Broken {
    /// 1 to 20 for W1 to W20.
    pub property: u8,
    /// `None` for W1 and W16 (WORLD-110, WORLD-224).
    pub position: Option<u64>,
}

/// Every property the stream file `ingress` breaks, in ascending order; empty means well formed.
/// 66, 74 (§7; WORLD-106 to WORLD-129, WORLD-223 to WORLD-225, WORLD-281 to WORLD-286, WORLD-312, WORLD-388, WORLD-389, WORLD-432 to WORLD-439).
///
/// A manifest the reader would refuse, which only a caller that builds one by hand can have, is 65 when
/// the rules refuse its parameters, a term of a hold outside 1 to 3,660 days among them, or they give no boundaries.
// @spec NC-GYM-CARD-WORLD-106, NC-GYM-CARD-WORLD-107, NC-GYM-CARD-WORLD-108, NC-GYM-CARD-WORLD-109, NC-GYM-CARD-WORLD-110, NC-GYM-CARD-WORLD-210, NC-GYM-CARD-WORLD-211
pub fn check(ingress: &Path, manifest: &Manifest) -> Result<Vec<Broken>, WorldError> {
    let failed = |e: std::io::Error| {
        let exit = if e.kind() == ErrorKind::NotFound { 66 } else { 74 };
        WorldError::new(exit, format!("cannot read the stream {}: {e}", ingress.display()))
    };
    let mut checker = Checker::new(&manifest.params)?;
    let mut file = BufReader::with_capacity(1 << 16, File::open(ingress).map_err(failed)?);
    let mut hash = Sha256::new();
    let mut length = 0u64;
    let mut bytes = [0u8; 128];
    loop {
        let filled = read_record(&mut file, &mut bytes).map_err(failed)?;
        hash.update(&bytes[..filled]);
        length += filled as u64;
        if filled < bytes.len() {
            break;
        }
        checker.record(&from_bytes(&bytes));
    }
    Ok(checker.finish(manifest, length, hash.finalize().into()))
}

/// Fills `bytes` from the file and returns how many there were: fewer than 128 only at its end.
fn read_record(file: &mut impl Read, bytes: &mut [u8; 128]) -> std::io::Result<usize> {
    let mut filled = 0;
    while filled < bytes.len() {
        match file.read(&mut bytes[filled..]) {
            Ok(0) => break,
            Ok(n) => filled += n,
            Err(e) if e.kind() == ErrorKind::Interrupted => {}
            Err(e) => return Err(e),
        }
    }
    Ok(filled)
}

/// The message that the last record belongs to (W9).
struct Message {
    sequence_id: u64,
    first: WireRecord,
    first_class: RecordClass,
    legs: u64,
}

impl Message {
    /// Whether an `AUTH_RECORD` leg has to come next.
    fn is_half_a_request(&self) -> bool {
        self.legs == 1 && self.first_class == RecordClass::Data(RecordKind::AuthDecide)
    }
}

/// The latest request with some `approval_slot` (W14).
struct Request {
    timestamp_ns: u64,
    amount: i64,
    payload: [u8; 64],
    /// A clearing has named it.
    cleared: bool,
    /// TICKs before its first leg, which is the boundary of the TICK that confirms it (W19).
    ticks: u64,
}

/// What the properties need to know of the records judged so far.
struct Checker<'a> {
    params: &'a WorldParams,
    plan: RunConstants,
    period_ns: u64,
    /// `k` of the last boundary.
    last_boundary: u64,
    /// Entry `p - 1` is property `p`.
    broken: [Option<Broken>; 20],

    counts: RecordCounts,
    /// The two records before this one, latest first.
    before: [Option<(WireRecord, RecordClass)>; 2],
    /// The timestamp and place of the last record that is not of an unknown kind (W15).
    last_place: Option<(u64, (u8, u32, u16))>,
    message: Option<Message>,
    messages: u64,
    /// Requests so far, by account (W10).
    requests_of: BTreeMap<u32, u32>,
    /// By `approval_slot` (W14).
    requests: BTreeMap<u32, Request>,
    /// The first `mcc` of each merchant (W13).
    mccs: BTreeMap<u32, u16>,
    /// Entry `e` is the number of TICKs up to the one that ends the first closing day of cycle day `e` in the
    /// range, `None` where the range has no such day (W18).
    ticks_to_close: [Option<u64>; MAX_CYCLE_DAY as usize + 1],
    /// The cycle day of each account's first opening (W18, W20).
    cycle_days: BTreeMap<u32, u8>,
    /// Payments so far, by account (W17).
    payments_of: BTreeMap<u32, u64>,
    /// The accounts with a limit so far (W20).
    limited: BTreeSet<u32>,
}

impl<'a> Checker<'a> {
    fn new(params: &'a WorldParams) -> Result<Checker<'a>, WorldError> {
        let refuse = |what: String| WorldError::new(65, format!("the manifest's parameters are not accepted ones: {what}"));
        let days = params.end_date.checked_sub(params.start_date).and_then(|d| d.checked_add(1));
        let plan = RunConstants::new(&RunParams {
            accounts: params.accounts,
            start_day: params.start_date,
            days: days.ok_or_else(|| refuse("end_date".into()))?,
            approvals: params.approvals_per_account,
            issuers: params.issuers,
            // A version this program does not know is judged by the kinds and the slot plan of version 1.
            // The late fee amounts show in no property, so their values do not matter here.
            rules_version: if matches!(params.rules, Rules::Unknown(_)) { 1 } else { params.rules.version() }, // @spec NC-GYM-CARD-WORLD-312, NC-GYM-CARD-WORLD-362
            late_fee_first: 0,
            late_fee_repeat: 0,
            hold_days: params.rules.holds().map_or(0, |holds| holds.hold_days),
            run_tag: 1, // no id and no time depends on it
        })
        .map_err(|e| refuse(e.message))?;
        let period = params.settlement_period_s;
        if period == 0 || DAY_S % period != 0 {
            return Err(refuse("settlement_period_s".into()));
        }
        let period_ns = u64::from(period) * SECOND_NS;
        // Every day of the month from 1 to 28 that the range has at all is among its first 31 days.
        let mut ticks_to_close = [None; MAX_CYCLE_DAY as usize + 1];
        for d in 0..plan.params().days.min(31) {
            if let Some(ticks) = ticks_to_close.get_mut(usize::from(dom(params.start_date + d))) {
                ticks.get_or_insert(u64::from(d + 1) * u64::from(DAY_S / period) + 1);
            }
        }
        Ok(Checker {
            params,
            period_ns,
            last_boundary: (plan.end_ns() - plan.start_ns()) / period_ns,
            plan,
            broken: [None; 20],
            counts: RecordCounts::default(),
            before: [None, None],
            last_place: None,
            message: None,
            messages: 0,
            requests_of: BTreeMap::new(),
            requests: BTreeMap::new(),
            mccs: BTreeMap::new(),
            ticks_to_close,
            cycle_days: BTreeMap::new(),
            payments_of: BTreeMap::new(),
            limited: BTreeSet::new(),
        })
    }

    /// Notes that a property is broken. The first position noted stays.
    fn note(&mut self, property: u8, position: Option<u64>) {
        self.broken[usize::from(property) - 1].get_or_insert(Broken { property, position });
    }

    /// Notes that property `property` is broken at `position` unless `holds`.
    fn expect(&mut self, holds: bool, property: u8, position: u64) {
        if !holds {
            self.note(property, Some(position));
        }
    }

    /// Judges the next complete record.
    fn record(&mut self, r: &WireRecord) {
        let i = self.counts.total;
        let class = classify(r, self.plan.rules_version());
        self.expect(is_sealed(r), 2, i); // @spec NC-GYM-CARD-WORLD-112
        self.expect(fields_are_right(r, class), 3, i);
        self.expect(self.before[0].is_none_or(|(b, _)| b.timestamp_ns <= r.timestamp_ns), 4, i); // @spec NC-GYM-CARD-WORLD-115
        self.boundaries(r, class, i);
        self.checkpoints(r, class, i);
        self.end(r, class, i);
        self.openings(r, class, i);
        self.messages(r, class, i);
        if let RecordClass::Data(kind) = class {
            self.expect(self.is_addressed_right(r, kind), 11, i);
            match kind {
                RecordKind::AccountOpen => {
                    self.credit_terms(r, i);
                    if let Some(account) = self.plan.account_of_auth(r.domain_id) {
                        self.cycle_days.entry(account).or_insert(AccountOpenPayload(&r.payload).cycle_day());
                    }
                }
                RecordKind::AuthDecide | RecordKind::AuthRecord => self.sale(r, i),
                RecordKind::Clearing => {
                    self.sale(r, i);
                    self.clearing(r, i);
                }
                RecordKind::Payment => self.payment(r, i),
                RecordKind::LimitSet => self.limit(r, i),
            }
        }
        if is_data(class) {
            self.expect((1..=MAX_AMOUNT).contains(&r.primary_value), 12, i); // @spec NC-GYM-CARD-WORLD-124
        }
        self.order(r, class, i);
        self.before = [Some((*r, class)), self.before[0]];
        self.count(class);
    }

    /// Counts a record under its kind (§7.1).
    // @spec NC-GYM-CARD-WORLD-223, NC-GYM-CARD-WORLD-435
    fn count(&mut self, class: RecordClass) {
        let c = &mut self.counts;
        c.total += 1;
        *match class {
            RecordClass::Tick => &mut c.tick,
            RecordClass::Checkpoint => &mut c.checkpoint,
            RecordClass::EndOfStream => &mut c.end_of_stream,
            RecordClass::Data(RecordKind::AccountOpen) => &mut c.account_open,
            RecordClass::Data(RecordKind::AuthDecide) => &mut c.auth_decide,
            RecordClass::Data(RecordKind::AuthRecord) => &mut c.auth_record,
            RecordClass::Data(RecordKind::Clearing) => &mut c.clearing,
            RecordClass::Data(RecordKind::Payment) => &mut c.payment,
            RecordClass::Data(RecordKind::LimitSet) => &mut c.limit_set,
            RecordClass::Other => &mut c.other,
        } += 1;
    }

    /// The instant of boundary `k`, for `k` up to the last.
    fn boundary(&self, k: u64) -> u64 {
        self.plan.start_ns() + k * self.period_ns
    }

    /// W5. The next TICK is that of boundary `counts.tick`, whatever the stamps of the earlier ones.
    // @spec NC-GYM-CARD-WORLD-116, NC-GYM-CARD-WORLD-117
    fn boundaries(&mut self, r: &WireRecord, class: RecordClass, i: u64) {
        let (k, t) = (self.counts.tick, r.timestamp_ns);
        let holds = match class {
            RecordClass::Tick => k <= self.last_boundary && t == self.boundary(k) && r.sequence_id == k + 1,
            RecordClass::Checkpoint | RecordClass::EndOfStream => true,
            // One TICK too many has broken the property already.
            _ if k > self.last_boundary + 1 => true,
            _ => (k == 0 || t >= self.boundary(k - 1)) && (k > self.last_boundary || t < self.boundary(k)),
        };
        self.expect(holds, 5, i);
    }

    /// Whether the last record is a TICK stamped 00:00 UTC, and its timestamp.
    fn midnight_tick_before(&self) -> Option<u64> {
        match self.before[0] {
            Some((b, RecordClass::Tick)) if b.timestamp_ns % DAY_NS == 0 => Some(b.timestamp_ns),
            _ => None,
        }
    }

    /// W6.
    // @spec NC-GYM-CARD-WORLD-118
    fn checkpoints(&mut self, r: &WireRecord, class: RecordClass, i: u64) {
        let holds = match (self.midnight_tick_before(), class) {
            (Some(t), RecordClass::Checkpoint) => r.timestamp_ns == t && r.sequence_id == self.counts.checkpoint + 1,
            (None, RecordClass::Checkpoint) | (Some(_), _) => false,
            (None, _) => true,
        };
        self.expect(holds, 6, i);
    }

    /// W7. Nothing follows an END_OF_STREAM, so the record after the first one breaks it.
    // @spec NC-GYM-CARD-WORLD-119
    fn end(&mut self, r: &WireRecord, class: RecordClass, i: u64) {
        let mut holds = self.counts.end_of_stream == 0;
        if class == RecordClass::EndOfStream {
            holds &= matches!(self.before, [Some((_, RecordClass::Checkpoint)), Some((_, RecordClass::Tick))]);
            holds &= r.timestamp_ns == self.plan.end_ns() && r.sequence_id == 0;
        }
        self.expect(holds, 7, i);
    }

    /// W8. Before the first TICK, position `a` is the opening of account `a`.
    // @spec NC-GYM-CARD-WORLD-120
    fn openings(&mut self, r: &WireRecord, class: RecordClass, i: u64) {
        let is_opening = class == RecordClass::Data(RecordKind::AccountOpen);
        let all_open = i >= u64::from(self.plan.accounts());
        let holds = if self.counts.tick > 0 {
            !is_opening
        } else if class == RecordClass::Tick {
            all_open
        } else {
            is_opening && !all_open && u64::from(r.domain_id) == i + 1 && r.timestamp_ns == self.plan.start_ns() - self.period_ns
        };
        self.expect(holds, 8, i);
    }

    /// W9, and at the first leg of a message W10.
    // @spec NC-GYM-CARD-WORLD-121, NC-GYM-CARD-WORLD-433
    fn messages(&mut self, r: &WireRecord, class: RecordClass, i: u64) {
        if let Some(m) = self.message.as_mut().filter(|m| is_data(class) && m.sequence_id == r.sequence_id) {
            let holds = m.is_half_a_request()
                && class == RecordClass::Data(RecordKind::AuthRecord)
                && m.first.timestamp_ns == r.timestamp_ns
                && m.first.primary_value == r.primary_value
                && m.first.payload == r.payload;
            m.legs += 1;
            self.expect(holds, 9, i);
            return;
        }
        let cut_short = self.message.take().is_some_and(|m| m.is_half_a_request());
        self.expect(!cut_short, 9, i);
        if is_data(class) {
            self.expect(!matches!(class, RecordClass::Data(RecordKind::AuthRecord) | RecordClass::Other), 9, i);
            self.first_leg(r, class, i);
            self.message = Some(Message { sequence_id: r.sequence_id, first: *r, first_class: class, legs: 1 });
        }
    }

    /// W10, and what W14 has to know of a request.
    // @spec NC-GYM-CARD-WORLD-122
    fn first_leg(&mut self, r: &WireRecord, class: RecordClass, i: u64) {
        self.messages += 1;
        self.expect(r.sequence_id == self.messages, 10, i);
        if !matches!(class, RecordClass::Data(RecordKind::AuthDecide | RecordKind::AuthRecord)) {
            return;
        }
        let leg = Leg::read(r);
        if let Some(account) = self.plan.account_of_auth(leg.account_slot) {
            let number = self.requests_of.entry(account).or_insert(0);
            let expected = *number;
            *number = number.saturating_add(1);
            // A number from `N` on lies in no account's block, so it never holds.
            self.expect(self.plan.request_in_block(account, leg.approval_slot) == Some(expected), 10, i);
        }
        let request = Request { timestamp_ns: r.timestamp_ns, amount: r.primary_value, payload: r.payload, cleared: false, ticks: self.counts.tick };
        self.requests.insert(leg.approval_slot, request);
    }

    /// W11, for one leg.
    // @spec NC-GYM-CARD-WORLD-123, NC-GYM-CARD-WORLD-225, NC-GYM-CARD-WORLD-281, NC-GYM-CARD-WORLD-437
    fn is_addressed_right(&self, r: &WireRecord, kind: RecordKind) -> bool {
        if matches!(kind, RecordKind::AccountOpen | RecordKind::LimitSet) {
            return self.plan.account_of_auth(r.domain_id).is_some();
        }
        if kind == RecordKind::Payment {
            let account = self.plan.account_of_auth(PaymentPayload(&r.payload).account_slot());
            return account.is_some_and(|a| r.domain_id == self.plan.ledger(a));
        }
        let leg = Leg::read(r);
        let slot = if kind == RecordKind::AuthDecide { leg.account_slot } else { leg.approval_slot };
        r.domain_id == slot
            && self
                .plan
                .account_of_auth(leg.account_slot)
                .is_some_and(|a| self.plan.request_in_block(a, leg.approval_slot).is_some() && leg.issuer == self.plan.issuer_of(a))
    }

    /// W13, for one `ACCOUNT_OPEN` leg.
    // @spec NC-GYM-CARD-WORLD-125, NC-GYM-CARD-WORLD-225
    fn credit_terms(&mut self, r: &WireRecord, i: u64) {
        let p = self.params;
        let limit = r.primary_value;
        let given = |low: i64, high: i64| (low..=high).contains(&limit) && limit.wrapping_sub(low).checked_rem(p.limit_step) == Some(0);
        let holds = p.limit_bands.iter().any(|b| given(b.low, b.high))
            && (p.cycle_day_min..=p.cycle_day_max).contains(&AccountOpenPayload(&r.payload).cycle_day());
        self.expect(holds, 13, i);
    }

    /// W13, for one leg of a request or a clearing.
    // @spec NC-GYM-CARD-WORLD-126, NC-GYM-CARD-WORLD-225
    fn sale(&mut self, r: &WireRecord, i: u64) {
        let (p, leg) = (self.params, Leg::read(r));
        let holds = leg.merchant < p.merchants
            && p.categories.iter().any(|c| c.code == leg.mcc)
            && *self.mccs.entry(leg.merchant).or_insert(leg.mcc) == leg.mcc;
        self.expect(holds, 13, i);
    }

    /// W14 and W19, for one `CLEARING` leg.
    // @spec NC-GYM-CARD-WORLD-127, NC-GYM-CARD-WORLD-225, NC-GYM-CARD-WORLD-388, NC-GYM-CARD-WORLD-389
    fn clearing(&mut self, r: &WireRecord, i: u64) {
        // A request whose own message holds this leg counts as earlier (§7.1).
        let request = self.requests.get_mut(&Leg::read(r).approval_slot);
        // The TICK of boundary `b` has passed once there were `b + 1` of them, whatever their stamps say.
        let end = request.as_ref().and_then(|q| self.params.term_boundary(q.ticks)).filter(|b| *b <= self.last_boundary);
        let holds = request.is_some_and(|q| {
            let first = !std::mem::replace(&mut q.cleared, true);
            first && q.timestamp_ns < r.timestamp_ns && q.amount == r.primary_value && q.payload == r.payload
        });
        self.expect(holds, 14, i);
        self.expect(end.is_none_or(|b| self.counts.tick <= b), 19, i);
    }

    /// W17 and W18, for one `PAYMENT` leg, a kind that rules version 1 does not have. A leg whose `account_slot` is
    /// no AUTH slot is left to W11.
    // @spec NC-GYM-CARD-WORLD-283, NC-GYM-CARD-WORLD-284, NC-GYM-CARD-WORLD-285, NC-GYM-CARD-WORLD-286
    fn payment(&mut self, r: &WireRecord, i: u64) {
        let payload = PaymentPayload(&r.payload);
        let Some(account) = self.plan.account_of_auth(payload.account_slot()) else { return };
        let made = self.payments_of.entry(account).or_insert(0);
        let expected = *made;
        *made += 1;
        self.expect(u64::from(payload.payment_number()) == expected, 17, i);

        let holds = match self.cycle_days.get(&account) {
            None => false,
            // A cycle day no month is sure to have is W13's business: only the place after the opening counts.
            Some(day) if !(1..=MAX_CYCLE_DAY).contains(day) => true,
            Some(&day) => self.ticks_to_close[usize::from(day)].is_some_and(|ticks| self.counts.tick >= ticks),
        };
        self.expect(holds, 18, i);
    }

    /// W20, for one `LIMIT_SET` leg, a kind that only rules version 5 has. A leg whose `domain_id` is no AUTH slot is left
    /// to W11.
    // @spec NC-GYM-CARD-WORLD-436, NC-GYM-CARD-WORLD-437, NC-GYM-CARD-WORLD-438, NC-GYM-CARD-WORLD-439
    fn limit(&mut self, r: &WireRecord, i: u64) {
        let Some((account, settings)) = self.plan.account_of_auth(r.domain_id).zip(self.params.rules.limits()) else { return };
        let holds = self.limited.insert(account)
            && self.cycle_days.contains_key(&account)
            && (i64::from(settings.request_limit_min)..=i64::from(settings.request_limit_max)).contains(&r.primary_value);
        self.expect(holds, 20, i);
    }

    /// W15. A record of no known kind is skipped as if absent.
    // @spec NC-GYM-CARD-WORLD-128, NC-GYM-CARD-WORLD-434
    fn order(&mut self, r: &WireRecord, class: RecordClass, i: u64) {
        let approval_slot = || LegPayload(&r.payload).approval_slot();
        let place = match class {
            RecordClass::Tick => (0, 0, 0),
            RecordClass::Checkpoint => (1, 0, 0),
            RecordClass::Data(RecordKind::AccountOpen) => (2, r.domain_id, 0),
            RecordClass::Data(RecordKind::AuthDecide | RecordKind::AuthRecord) => (3, approval_slot(), 0),
            RecordClass::Data(RecordKind::Clearing) => (4, approval_slot(), 0),
            RecordClass::Data(RecordKind::Payment) => {
                let payload = PaymentPayload(&r.payload);
                (5, payload.account_slot(), payload.payment_number())
            }
            RecordClass::Data(RecordKind::LimitSet) => (6, r.domain_id, 0),
            RecordClass::EndOfStream => (7, 0, 0),
            RecordClass::Other => return,
        };
        let holds = self.last_place.is_none_or(|(t, before)| t != r.timestamp_ns || before <= place);
        self.expect(holds, 15, i);
        self.last_place = Some((r.timestamp_ns, place));
    }

    /// Judges what is missing at the end of the file, and the file as a whole.
    fn finish(mut self, manifest: &Manifest, length: u64, sha256: [u8; 32]) -> Vec<Broken> {
        let n = self.counts.total;
        self.expect(self.counts.tick > self.last_boundary, 5, n);
        self.expect(self.midnight_tick_before().is_none(), 6, n);
        self.expect(self.counts.end_of_stream > 0, 7, n);
        self.expect(self.counts.tick > 0 || n >= u64::from(self.plan.accounts()), 8, n);
        self.expect(!self.message.as_ref().is_some_and(Message::is_half_a_request), 9, n);
        if !self.file_is_the_manifests(manifest, length, sha256) {
            self.note(1, None);
        }
        if !self.derived_lines_follow(manifest) {
            self.note(16, None);
        }
        self.broken.into_iter().flatten().collect()
    }

    /// W1.
    // @spec NC-GYM-CARD-WORLD-111, NC-GYM-CARD-WORLD-224
    fn file_is_the_manifests(&self, manifest: &Manifest, length: u64, sha256: [u8; 32]) -> bool {
        length % 128 == 0 && length == manifest.ingress_bytes && sha256 == manifest.ingress_sha256 && self.counts == manifest.records
    }

    /// W16.
    // @spec NC-GYM-CARD-WORLD-129, NC-GYM-CARD-WORLD-224, NC-GYM-CARD-WORLD-282
    fn derived_lines_follow(&self, manifest: &Manifest) -> bool {
        // FORK: `requests_expected_approved = clearings + clearings_beyond_range`, true of every well-formed stream as it is first written, is not judged (§7.2).
        let world = &manifest.world;
        manifest.statements_per_account == self.plan.statements()
            && manifest.slot_count == self.plan.slot_count()
            && world.requests == self.counts.auth_decide
            && world.requests_expected_approved.checked_add(world.requests_expected_declined) == Some(world.requests)
            && world.clearings == self.counts.clearing
            && (!RecordKind::all(self.plan.rules_version()).contains(&RecordKind::Payment) || world.payments == self.counts.payment)
    }
}

/// Whether a record is a data record, of a known kind or not.
fn is_data(class: RecordClass) -> bool {
    matches!(class, RecordClass::Data(_) | RecordClass::Other)
}

/// W3, for one record.
// @spec NC-GYM-CARD-WORLD-113, NC-GYM-CARD-WORLD-114, NC-GYM-CARD-WORLD-432
fn fields_are_right(r: &WireRecord, class: RecordClass) -> bool {
    let unused_are_zero = r.record_flags & !NC_RECFLAG_CRC_PRESENT == 0 && r.dlq_op_index == 0 && r.dlq_reason == 0 && r.op_scratch == [0; 16];
    let is_normal = r.status_flag == status::NORMAL && r.layout_id == LAYOUT_ID && r.secondary_value == 0;
    unused_are_zero
        && match class {
            RecordClass::Data(RecordKind::AccountOpen) => is_normal && AccountOpenPayload(&r.payload).reserved_is_zero(),
            RecordClass::Data(RecordKind::Payment) => is_normal && PaymentPayload(&r.payload).reserved_is_zero(),
            RecordClass::Data(RecordKind::LimitSet) => is_normal && r.payload == [0; 64],
            RecordClass::Data(_) => is_normal && LegPayload(&r.payload).reserved_is_zero(),
            RecordClass::Other => false,
            RecordClass::Tick | RecordClass::Checkpoint | RecordClass::EndOfStream => {
                r.domain_id == 0
                    && r.category_code == 0
                    && r.layout_id == 0
                    && r.primary_value == 0
                    && r.secondary_value == 0
                    && r.payload == [0; 64]
            }
        }
}
