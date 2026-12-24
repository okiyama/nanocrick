// lane: world-mutate
//! What a base stream offers each mutation kind: the columns "Targets" and "Touches" of
//! `world-design.md` §8.3.

use super::MutationKind;
use crate::wire::record::classify;
use crate::wire::{Leg, RecordClass, RecordKind, RunConstants, RunParams, DAY_NS, MAX_AMOUNT};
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
    /// account's previous request, kind 21 the request the clearing names.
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
    /// Account and request number, of a request or clearing.
    account: u32,
    request: u32,
}

impl Message {
    fn is(&self, kind: RecordKind) -> bool {
        self.kind == kind
    }
}

/// The base stream with its messages and control records found.
pub(super) struct Index<'a> {
    pub base: &'a [WireRecord],
    pub plan: RunConstants,
    messages: Vec<Message>,
    ticks: Vec<usize>,
    checkpoints: Vec<usize>,
    /// First leg of each request, by account and request number.
    requests: BTreeMap<(u32, u32), usize>,
}

impl<'a> Index<'a> {
    /// Reads a well-formed base. 65 where the stream lacks the structure the targets and places rely on:
    /// its manifest vouches for its bytes, not for their meaning.
    pub(super) fn new(base: &'a [WireRecord], params: &WorldParams) -> Result<Index<'a>, WorldError> {
        // The tag influences no id and no time (`rules-design.md` §2.1).
        let plan = RunConstants::new(&RunParams {
            accounts: params.accounts,
            start_day: params.start_date,
            days: params.days(),
            approvals: params.approvals_per_account,
            issuers: params.issuers,
            rules_version: params.rules.version(),
            run_tag: 1,
        })
        .map_err(|e| WorldError::new(65, format!("the base's parameters are not accepted: {e}")))?;
        let mut index = Index {
            base,
            plan,
            messages: Vec::new(),
            ticks: Vec::new(),
            checkpoints: Vec::new(),
            requests: BTreeMap::new(),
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
                        self.requests.insert((message.account, message.request), at);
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
            RecordKind::AccountOpen => return Some(Message { first, kind, account: 0, request: 0 }),
            RecordKind::AuthRecord => return None,
            RecordKind::AuthDecide => {
                let second = self.base.get(first + 1)?;
                if classify(second, self.plan.rules_version()) != RecordClass::Data(RecordKind::AuthRecord) || Leg::read(second) != leg {
                    return None;
                }
            }
            RecordKind::Clearing => {}
            RecordKind::Payment => todo!("rules version 2: a payment in the base"),
        }
        let account = self.plan.account_of_auth(leg.account_slot)?;
        let request = self.plan.request_in_block(account, leg.approval_slot)?;
        Some(Message { first, kind, account, request })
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

    /// The targets of a kind in stream order, whatever has been touched.
    // @spec NC-GYM-CARD-WORLD-144, NC-GYM-CARD-WORLD-145, NC-GYM-CARD-WORLD-185
    pub(super) fn targets(&self, kind: MutationKind) -> Vec<Target> {
        use MutationKind as K;
        use RecordKind::{AccountOpen, AuthDecide, Clearing};
        let messages = |of: &dyn Fn(&Message) -> bool| -> Vec<Target> {
            self.messages.iter().filter(|m| of(m)).map(|m| Target::whole(m.first)).collect()
        };
        match kind {
            K::DuplicateLeg | K::UnknownKind | K::WrongSlotKind | K::SlotOutOfPlan => messages(&|_| true),
            K::DuplicateMessage | K::AmountOutOfRange | K::BadTimestamp => messages(&|m| !m.is(AccountOpen)),
            K::DropLeg | K::SwapLegs | K::WrongIssuer => messages(&|m| m.is(AuthDecide)),
            K::WrongAccount | K::RequestNumberForeign => {
                messages(&|m| m.is(AuthDecide) && self.plan.accounts() >= 2)
            }
            K::SwapMessages => self.with_later_successor(),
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
                let previous = |m: &Message| self.requests.get(&(m.account, m.request.checked_sub(1)?)).copied();
                let requests = self.messages.iter().filter(|m| m.is(AuthDecide));
                requests.filter_map(|m| Some(Target::with(m.first, previous(m)?))).collect()
            }
            K::RequestNumberBeyondLog => {
                messages(&|m| m.is(AuthDecide) && u64::from(m.request) + 31 < u64::from(self.plan.approvals()))
            }
            K::OrphanClearing => {
                let clearings = self.messages.iter().filter(|m| m.is(Clearing));
                let cleared: BTreeSet<(u32, u32)> = clearings.map(|m| (m.account, m.request)).collect();
                messages(&|m| {
                    m.is(AuthDecide)
                        && !cleared.contains(&(m.account, m.request))
                        && Some(&self.next_tick(m.first)) != self.ticks.last()
                })
            }
            K::EarlyClearing => {
                let clearings = self.messages.iter().filter(|m| m.is(Clearing));
                clearings
                    .filter_map(|m| Some(Target::with(m.first, *self.requests.get(&(m.account, m.request))?)))
                    .collect()
            }
            K::ClearingAboveApproval => {
                messages(&|m| m.is(Clearing) && self.base[m.first].primary_value <= MAX_AMOUNT - 100)
            }
            K::DropOpening => messages(&|m| m.is(AccountOpen)),
            // No other version has a payment to aim at (§8.3).
            K::PaymentRepeated
            | K::PaymentNumbersExchanged
            | K::PaymentNumberAhead
            | K::PaymentNumberUnusable
            | K::PaymentAmountOutOfRange
            | K::PaymentWrongAccount
            | K::PaymentBadTimestamp
            | K::PaymentAfterTick
            | K::PaymentBeforeOpening
            | K::PaymentWithoutOpening
            | K::PaymentBeforeStatement
            | K::PaymentFlood => {
                if self.plan.rules_version() == 2 {
                    todo!("rules version 2: the targets of {}", kind.name());
                }
                Vec::new()
            }
        }
    }

    /// Requests and clearings whose account's next request or clearing has a later timestamp, with that one.
    fn with_later_successor(&self) -> Vec<Target> {
        let mut next: BTreeMap<u32, usize> = BTreeMap::new();
        let mut found = Vec::new();
        for m in self.messages.iter().rev().filter(|m| !m.is(RecordKind::AccountOpen)) {
            if let Some(partner) = next.insert(m.account, m.first) {
                if self.base[partner].timestamp_ns > self.base[m.first].timestamp_ns {
                    found.push(Target::with(m.first, partner));
                }
            }
        }
        found.reverse();
        found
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
