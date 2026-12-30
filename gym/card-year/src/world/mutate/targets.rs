// lane: world-mutate
//! What a base stream offers each mutation kind: the columns "Targets" and "Touches" of
//! `world-design.md` §8.3.

use super::edit::FLOOD;
use super::MutationKind;
use crate::wire::record::classify;
use crate::wire::{
    Leg, PaymentPayload, RecordClass, RecordKind, RunConstants, RunParams, DAY_NS, MAX_AMOUNT, MAX_PAYMENT_NUMBER,
};
use crate::world::{WorldError, WorldParams};
use nanocrick::WireRecord;
use std::collections::{BTreeMap, BTreeSet};

/// One target. A message is named by the position of its first leg, a control record by its own.
#[derive(Clone, Copy, Debug)]
pub(super) struct Target {
    /// The `POSITION` of the `applied` line.
    pub position: usize,
    /// The message or control record that holds `position`.
    pub unit: usize,
    /// The other message the application touches: kind 5 the one to change places with, kind 17 the
    /// account's previous request, kind 21 the request the clearing names, kind 35 the account's next
    /// payment, kinds 42, 43 and 52 the account's opening, kind 53 the account's last request before the limit.
    pub partner: Option<usize>,
}

impl Target {
    fn whole(unit: usize) -> Target {
        Target { position: unit, unit, partner: None }
    }
    fn with(unit: usize, partner: usize) -> Target {
        Target { position: unit, unit, partner: Some(partner) }
    }
    /// Everything the application touches.
    pub(super) fn touches(&self) -> impl Iterator<Item = usize> {
        [Some(self.unit), self.partner].into_iter().flatten()
    }
}

/// A message of the base.
#[derive(Clone, Copy, Debug)]
struct Message {
    first: usize,
    kind: RecordKind,
    /// Account and request number of a request or clearing, account and payment number of a payment, account of a
    /// limit.
    account: u32,
    number: u32,
}

impl Message {
    fn is(&self, kind: RecordKind) -> bool {
        self.kind == kind
    }
    fn is_request_or_clearing(&self) -> bool {
        self.is(RecordKind::AuthDecide) || self.is(RecordKind::Clearing)
    }
}

/// The base stream with its messages and control records found.
pub(super) struct Index<'a> {
    pub base: &'a [WireRecord],
    pub plan: RunConstants,
    params: &'a WorldParams,
    messages: Vec<Message>,
    ticks: Vec<usize>,
    checkpoints: Vec<usize>,
    /// First leg of each request, by account and request number.
    requests: BTreeMap<(u32, u32), usize>,
    /// Opening of each account.
    openings: BTreeMap<u32, usize>,
}

impl<'a> Index<'a> {
    /// Reads a well-formed base. 65 where the stream lacks the structure the targets and places rely on:
    /// its manifest vouches for its bytes, not for their meaning.
    pub(super) fn new(base: &'a [WireRecord], params: &'a WorldParams) -> Result<Index<'a>, WorldError> {
        // The tag influences no id and no time (`rules-design.md` §2.1).
        let plan = RunConstants::new(&RunParams {
            accounts: params.accounts,
            start_day: params.start_date,
            days: params.days(),
            approvals: params.approvals_per_account,
            issuers: params.issuers,
            rules_version: params.rules.version(),
            late_fee_first: 0,
            late_fee_repeat: 0,
            hold_days: params.rules.holds().map_or(0, |holds| holds.hold_days),
            run_tag: 1,
        })
        .map_err(|e| WorldError::new(65, format!("the base's parameters are not accepted: {e}")))?;
        let mut index = Index {
            base,
            plan,
            params,
            messages: Vec::new(),
            ticks: Vec::new(),
            checkpoints: Vec::new(),
            requests: BTreeMap::new(),
            openings: BTreeMap::new(),
        };
        index.read().map_err(|at| WorldError::new(65, format!("the base is not well formed at record {at}")))?;
        Ok(index)
    }

    /// Fills the index, or gives the position at which the stream is not what a base must be.
    fn read(&mut self) -> Result<(), usize> {
        let base = self.base;
        let mut at = 0;
        while at < base.len() {
            match classify(&base[at], self.plan.rules_version()) {
                RecordClass::Tick => self.ticks.push(at),
                RecordClass::Checkpoint if !self.ticks.is_empty() => self.checkpoints.push(at),
                RecordClass::EndOfStream if at + 1 == base.len() => {}
                RecordClass::Data(kind) => {
                    let message = self.message(kind, at).ok_or(at)?;
                    if message.is(RecordKind::AuthDecide) {
                        self.requests.insert((message.account, message.number), at);
                    }
                    if message.is(RecordKind::AccountOpen) {
                        if let Some(account) = self.plan.account_of_auth(base[at].domain_id) {
                            self.openings.entry(account).or_insert(at);
                        }
                    }
                    self.messages.push(message);
                    at += self.legs(at) - 1;
                }
                _ => return Err(at),
            }
            at += 1;
        }
        // The stream ends TICK, CHECKPOINT, END_OF_STREAM, so there is a next TICK after every message and
        // after every CHECKPOINT but the last.
        let n = base.len();
        let ends = n >= 3
            && classify(&base[n - 1], self.plan.rules_version()) == RecordClass::EndOfStream
            && self.checkpoints.last() == Some(&(n - 2))
            && self.ticks.last() == Some(&(n - 3));
        if ends { Ok(()) } else { Err(n) }
    }
    /// The message whose first leg, of this kind, stands at `first`.
    fn message(&self, kind: RecordKind, first: usize) -> Option<Message> {
        let leg = Leg::read(&self.base[first]);
        match kind {
            RecordKind::AccountOpen => return Some(Message { first, kind, account: 0, number: 0 }),
            RecordKind::AuthRecord => return None,
            RecordKind::LimitSet => {
                let account = self.plan.account_of_auth(self.base[first].domain_id)?;
                return self.openings.contains_key(&account).then_some(Message { first, kind, account, number: 0 });
            }
            RecordKind::AuthDecide => {
                let second = self.base.get(first + 1)?;
                if classify(second, self.plan.rules_version()) != RecordClass::Data(RecordKind::AuthRecord) || Leg::read(second) != leg {
                    return None;
                }
            }
            RecordKind::Clearing => {}
            RecordKind::Payment => {
                let payload = PaymentPayload(&self.base[first].payload);
                let account = self.plan.account_of_auth(payload.account_slot())?;
                let number = u32::from(payload.payment_number());
                return self.openings.contains_key(&account).then_some(Message { first, kind, account, number });
            }
        }
        let account = self.plan.account_of_auth(leg.account_slot)?;
        let number = self.plan.request_in_block(account, leg.approval_slot)?;
        Some(Message { first, kind, account, number })
    }

    /// Number of legs of the message whose first leg stands at `first`.
    pub(super) fn legs(&self, first: usize) -> usize {
        if classify(&self.base[first], self.plan.rules_version()) == RecordClass::Data(RecordKind::AuthDecide) { 2 } else { 1 }
    }
    /// The next TICK of the base after `at`, which is not in the last three records.
    pub(super) fn next_tick(&self, at: usize) -> usize {
        self.ticks[self.ticks.partition_point(|&t| t <= at)]
    }
    /// The next CHECKPOINT of the base after `at`, which is before the last one.
    pub(super) fn next_checkpoint(&self, at: usize) -> usize {
        self.checkpoints[self.checkpoints.partition_point(|&c| c <= at)]
    }

    /// The TICK at which the hold of the request that this clearing names would expire; `None` where that is the last TICK or
    /// none of the range, and at a rules version whose holds do not expire.
    fn term_tick(&self, clearing: &Message) -> Option<usize> {
        let request = *self.requests.get(&(clearing.account, clearing.number))?;
        let confirmed = self.ticks.partition_point(|&t| t <= request);
        let end = usize::try_from(self.params.term_boundary(confirmed as u64)?).ok()?;
        self.ticks.get(end).copied().filter(|tick| Some(tick) != self.ticks.last())
    }
    /// [`Index::term_tick`] of the clearing at `at`.
    pub(super) fn expiry_tick(&self, at: usize) -> Option<usize> {
        self.term_tick(&self.messages[self.messages.binary_search_by_key(&at, |m| m.first).ok()?])
    }

    /// The first CHECKPOINT of the base.
    pub(super) fn first_checkpoint(&self) -> usize {
        self.checkpoints[0]
    }

    /// The targets of a kind in stream order, whatever has been touched.
    // @spec NC-GYM-CARD-WORLD-144, NC-GYM-CARD-WORLD-145, NC-GYM-CARD-WORLD-185, NC-GYM-CARD-WORLD-289, NC-GYM-CARD-WORLD-302, NC-GYM-CARD-WORLD-445
    pub(super) fn targets(&self, kind: MutationKind) -> Vec<Target> {
        use MutationKind as K;
        use RecordKind::{AccountOpen, AuthDecide, Clearing, LimitSet, Payment};
        let messages = |of: &dyn Fn(&Message) -> bool| -> Vec<Target> {
            self.messages.iter().filter(|m| of(m)).map(|m| Target::whole(m.first)).collect()
        };
        match kind {
            K::DuplicateLeg | K::UnknownKind | K::WrongSlotKind | K::SlotOutOfPlan => messages(&|_| true),
            K::DuplicateMessage | K::AmountOutOfRange | K::BadTimestamp => messages(&Message::is_request_or_clearing),
            K::DropLeg | K::SwapLegs | K::WrongIssuer => messages(&|m| m.is(AuthDecide)),
            K::WrongAccount | K::RequestNumberForeign => {
                messages(&|m| m.is(AuthDecide) && self.plan.accounts() >= 2)
            }
            K::SwapMessages => self.with_successor(&Message::is_request_or_clearing, &|message, next| {
                self.base[next].timestamp_ns > self.base[message].timestamp_ns
            }),
            K::SplitByTick => self.last_requests().map(|(_, first)| Target::whole(first)).collect(),
            K::SplitByCheckpoint => self
                .last_requests()
                .filter(|(tick, _)| self.base[*tick].timestamp_ns % DAY_NS == 0 && Some(tick) != self.ticks.last())
                .map(|(_, first)| Target::whole(first))
                .collect(),
            K::CorruptRecord
            | K::ClearCrcFlag
            | K::StatusAlert
            | K::StatusPoison
            | K::StatusUnknown
            | K::ReservedNonzero
            | K::LayoutUnknown
            | K::LayoutCatalogue => {
                let legs = |unit: usize| {
                    (unit..unit + self.legs(unit)).map(move |position| Target { position, ..Target::whole(unit) })
                };
                self.messages.iter().flat_map(|m| legs(m.first)).collect()
            }
            K::CorruptTick => self.later_ticks().map(Target::whole).collect(),
            K::CorruptCheckpoint | K::CheckpointRepeated => self.earlier_checkpoints().map(Target::whole).collect(),
            K::ControlNonzero => {
                let mut at: Vec<usize> = self.later_ticks().chain(self.earlier_checkpoints()).collect();
                at.sort_unstable();
                at.into_iter().map(Target::whole).collect()
            }
            K::RequestNumberRepeated => {
                let previous = |m: &Message| self.requests.get(&(m.account, m.number.checked_sub(1)?)).copied();
                let requests = self.messages.iter().filter(|m| m.is(AuthDecide));
                requests.filter_map(|m| Some(Target::with(m.first, previous(m)?))).collect()
            }
            K::RequestNumberBeyondLog => {
                messages(&|m| m.is(AuthDecide) && u64::from(m.number) + 31 < u64::from(self.plan.approvals()))
            }
            K::OrphanClearing => {
                let clearings = self.messages.iter().filter(|m| m.is(Clearing));
                let cleared: BTreeSet<(u32, u32)> = clearings.map(|m| (m.account, m.number)).collect();
                messages(&|m| {
                    m.is(AuthDecide)
                        && !cleared.contains(&(m.account, m.number))
                        && Some(&self.next_tick(m.first)) != self.ticks.last()
                })
            }
            K::EarlyClearing => {
                let clearings = self.messages.iter().filter(|m| m.is(Clearing));
                clearings
                    .filter_map(|m| Some(Target::with(m.first, *self.requests.get(&(m.account, m.number))?)))
                    .collect()
            }
            K::ClearingAboveApproval => {
                messages(&|m| m.is(Clearing) && self.base[m.first].primary_value <= MAX_AMOUNT - 100)
            }
            K::DropOpening => messages(&|m| m.is(AccountOpen)),
            // A version 1 base has no payment, so no target either.
            // @spec NC-GYM-CARD-WORLD-288
            K::PaymentRepeated
            | K::PaymentNumberUnusable
            | K::PaymentAmountOutOfRange
            | K::PaymentBadTimestamp
            | K::PaymentAfterTick => messages(&|m| m.is(Payment)),
            K::PaymentNumbersExchanged => self.with_successor(&|m| m.is(Payment), &|_, _| true),
            K::PaymentNumberAhead => messages(&|m| m.is(Payment) && m.number + 16 <= u32::from(MAX_PAYMENT_NUMBER)),
            K::PaymentWrongAccount => messages(&|m| m.is(Payment) && self.plan.accounts() >= 2),
            K::PaymentBeforeOpening => self.with_opening(self.first_payments()),
            K::PaymentWithoutOpening => self.with_opening(self.messages.iter().filter(|m| m.is(Payment)).collect()),
            K::PaymentBeforeStatement => self.first_payments().iter().map(|m| Target::whole(m.first)).collect(),
            K::PaymentFlood => {
                messages(&|m| m.is(Payment) && m.number + u32::from(FLOOD) <= u32::from(MAX_PAYMENT_NUMBER))
            }
            // @spec NC-GYM-CARD-WORLD-391, NC-GYM-CARD-WORLD-392
            K::ClearingAfterExpiry => messages(&|m| m.is(Clearing) && self.term_tick(m).is_some()),
            // Below rules version 5 no base has a limit, so no target either.
            // @spec NC-GYM-CARD-WORLD-444, NC-GYM-CARD-WORLD-455
            K::LimitRepeated | K::LimitChanged | K::LimitOutOfRange | K::LimitBadTimestamp | K::LimitPayloadNonzero => {
                messages(&|m| m.is(LimitSet))
            }
            K::LimitBeforeOpening => self.with_opening(self.messages.iter().filter(|m| m.is(LimitSet)).collect()),
            K::RequestRepeatedAfterLimit => {
                let mut last: BTreeMap<u32, usize> = BTreeMap::new();
                let mut found = Vec::new();
                for m in &self.messages {
                    if m.is(AuthDecide) {
                        last.insert(m.account, m.first);
                    } else if let Some(request) = last.get(&m.account).filter(|_| m.is(LimitSet)) {
                        found.push(Target::with(m.first, *request));
                    }
                }
                found
            }
        }
    }

    /// The chosen messages after which another chosen one of their account stands, each with the first such
    /// one, where `pair` accepts the positions of the two.
    fn with_successor(&self, of: &dyn Fn(&Message) -> bool, pair: &dyn Fn(usize, usize) -> bool) -> Vec<Target> {
        let mut next: BTreeMap<u32, usize> = BTreeMap::new();
        let mut found = Vec::new();
        for m in self.messages.iter().rev().filter(|m| of(m)) {
            if let Some(partner) = next.insert(m.account, m.first) {
                if pair(m.first, partner) {
                    found.push(Target::with(m.first, partner));
                }
            }
        }
        found.reverse();
        found
    }
    /// Each account's first payment, in stream order.
    fn first_payments(&self) -> Vec<&Message> {
        let mut paid = BTreeSet::new();
        self.messages.iter().filter(|m| m.is(RecordKind::Payment) && paid.insert(m.account)).collect()
    }
    /// These payments or limits, each with its account's opening.
    fn with_opening(&self, messages: Vec<&Message>) -> Vec<Target> {
        messages.iter().filter_map(|m| Some(Target::with(m.first, *self.openings.get(&m.account)?))).collect()
    }
    /// The TICK that closes each window with a request, and the window's last request.
    fn last_requests(&self) -> impl Iterator<Item = (usize, usize)> {
        let requests = self.messages.iter().filter(|m| m.is(RecordKind::AuthDecide));
        let last: BTreeMap<usize, usize> = requests.map(|m| (self.next_tick(m.first), m.first)).collect();
        last.into_iter()
    }
    /// Every TICK but the first.
    fn later_ticks(&self) -> impl Iterator<Item = usize> + '_ {
        self.ticks.iter().skip(1).copied()
    }
    /// Every CHECKPOINT but the last.
    fn earlier_checkpoints(&self) -> impl Iterator<Item = usize> + '_ {
        self.checkpoints.iter().rev().skip(1).rev().copied()
    }
}
