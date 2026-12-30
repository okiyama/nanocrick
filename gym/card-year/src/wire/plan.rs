// lane: wire
//! The run parameters, the constants derived from them, and the id plan (`rules-design.md` §2.1, §2.2, §2.4).

use super::consts::{APPROVALS_RANGE, DAYS_RANGE, DAY_NS, HOLD_DAYS_RANGE, ISSUERS_RANGE, LATE_FEE_RANGE, MAX_SLOT_COUNT, RULES_VERSIONS, SECOND_NS, START_DAY_RANGE};
use super::date::months_touched;
use core::ops::Range;

/// The run parameters of §2.1, as a caller gives them; nothing is checked yet.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct RunParams {
    /// `A`: number of accounts.
    pub accounts: u32,
    /// `START_DAY`: first day of the range, an epoch day.
    pub start_day: u32,
    /// `DAYS`: days in the range.
    pub days: u32,
    /// `N`: approvals per account.
    pub approvals: u32,
    /// `I`: number of issuers.
    pub issuers: u32,
    /// `R`: the rules version the run follows, 1 to 5.
    pub rules_version: u32,
    /// `LATE_FEE_FIRST`, cents; judged and used from version 3 on.
    pub late_fee_first: u32,
    /// `LATE_FEE_REPEAT`, cents; judged and used from version 3 on.
    pub late_fee_repeat: u32,
    /// `HOLD_DAYS`, days; judged and used from version 4 on.
    pub hold_days: u32,
    /// `RUN_TAG`: not 0; derived from the manifest by `run::run_tag`.
    pub run_tag: u64,
}

impl RunParams {
    /// The slice's defaults of §2.1 with the given tag (WIRE-011).
    // @spec NC-GYM-CARD-RULES-WIRE-011, NC-GYM-CARD-RULES-WIRE-116
    pub const fn slice(run_tag: u64) -> RunParams {
        RunParams {
            accounts: 1_000,
            start_day: 21_184,
            days: 31,
            approvals: 256,
            issuers: 4,
            rules_version: 1,
            late_fee_first: 0,
            late_fee_repeat: 0,
            hold_days: 0,
            run_tag,
        }
    }
}

/// The amounts of a late fee from rules version 3 on, cents (§2.1, §6.6).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct LateFees {
    /// `LATE_FEE_FIRST`: the amount when none of the statements searched has a late fee.
    pub first: u16,
    /// `LATE_FEE_REPEAT`: the amount when one of them has.
    pub repeat: u16,
}

impl LateFees {
    /// The amount that applies, by whether one of the statements searched has a late fee.
    #[inline]
    pub const fn amount(self, charged_before: bool) -> u16 {
        if charged_before {
            self.repeat
        } else {
            self.first
        }
    }
}

/// A run parameter outside its accepted range (§2.1, §2.4; WIRE-001 to WIRE-007, WIRE-141, WIRE-142, LIFE-001).
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ParamError {
    /// The rules' name of what is out of range: `A`, `START_DAY`, `DAYS`, `N`, `I`, `R`, `LATE_FEE_FIRST`,
    /// `LATE_FEE_REPEAT`, `HOLD_DAYS`, `RUN_TAG` or `slot_count`.
    pub name: &'static str,
    /// The refusal in words, the name included.
    pub message: String,
}

impl core::fmt::Display for ParamError {
    fn fmt(&self, f: &mut core::fmt::Formatter<'_>) -> core::fmt::Result {
        f.write_str(&self.message)
    }
}

impl std::error::Error for ParamError {}

/// The five kinds of slot (§2.4).
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub enum SlotKind {
    /// Slot 0, the run.
    World,
    /// An account's real-time side.
    Auth,
    /// An account's books.
    Ledger,
    /// One statement of one account.
    Statement,
    /// One authorization request.
    Approval,
}

impl SlotKind {
    /// The kinds in slot order.
    pub const ALL: [SlotKind; 5] = [SlotKind::World, SlotKind::Auth, SlotKind::Ledger, SlotKind::Statement, SlotKind::Approval];

    /// The kind as the rules write it: `WORLD`, `AUTH`, `LEDGER`, `STATEMENT`, `APPROVAL`.
    pub const fn name(self) -> &'static str {
        match self {
            SlotKind::World => "WORLD",
            SlotKind::Auth => "AUTH",
            SlotKind::Ledger => "LEDGER",
            SlotKind::Statement => "STATEMENT",
            SlotKind::Approval => "APPROVAL",
        }
    }
}

/// What a slot id stands for (§2.4): the inverse of [`RunConstants::auth`] and its siblings.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum SlotId {
    /// Slot 0.
    World,
    /// `auth(account)`.
    Auth {
        /// The account, from 0.
        account: u32,
    },
    /// `ledger(account)`.
    Ledger {
        /// The account, from 0.
        account: u32,
    },
    /// `statement(account, cycle)`.
    Statement {
        /// The account, from 0.
        account: u32,
        /// The cycle, from 0.
        cycle: u32,
    },
    /// `approval(account, request)`.
    Approval {
        /// The account, from 0.
        account: u32,
        /// The request number, from 0.
        request: u32,
    },
}

impl SlotId {
    /// The kind of the slot.
    pub const fn kind(self) -> SlotKind {
        match self {
            SlotId::World => SlotKind::World,
            SlotId::Auth { .. } => SlotKind::Auth,
            SlotId::Ledger { .. } => SlotKind::Ledger,
            SlotId::Statement { .. } => SlotKind::Statement,
            SlotId::Approval { .. } => SlotKind::Approval,
        }
    }

    /// The account of the slot, `None` for WORLD.
    pub const fn account(self) -> Option<u32> {
        match self {
            SlotId::World => None,
            SlotId::Auth { account }
            | SlotId::Ledger { account }
            | SlotId::Statement { account, .. }
            | SlotId::Approval { account, .. } => Some(account),
        }
    }
}

/// `1 + accounts × (2 + statements + approvals)` without overflow for any arguments: a value above
/// `u64::MAX` saturates (§2.4; WIRE-007, WIRE-030; `NC-GYM-CARD-WORLD-008`). It judges nothing.
// @spec NC-GYM-CARD-RULES-WIRE-007, NC-GYM-CARD-RULES-WIRE-030, NC-GYM-CARD-RULES-WIRE-117
pub fn slot_count_of(accounts: u32, statements: u32, approvals: u32) -> u64 {
    // Below 2^66, so exact in 128 bits.
    let exact = 1 + u128::from(accounts) * (2 + u128::from(statements) + u128::from(approvals));
    u64::try_from(exact).unwrap_or(u64::MAX)
}

/// The accepted parameters of one run with everything derived from them: the constants that operators,
/// settlement and every checker hold. `Copy`, so each holder has its own.
///
/// The id functions do not check their arguments against `A`, `C` and `N`: they wrap like all arithmetic
/// of the rules and never panic. Slot ids are `u32`, since `slot_count <= 2^32 − 1`.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct RunConstants {
    params: RunParams,
    /// `C`.
    statements: u32,
    slot_count: u64,
    first_ledger: u32,
    first_statement: u32,
    first_approval: u32,
    open_ns: u64,
    start_ns: u64,
    end_ns: u64,
}

impl RunConstants {
    /// The amounts of the late fee, `None` at a rules version without one (§2.1).
    // @spec NC-GYM-CARD-ENGINE-RUN-204
    #[inline]
    pub const fn late_fees(&self) -> Option<LateFees> {
        if self.params.rules_version >= 3 {
            // `new` refused what does not fit.
            Some(LateFees { first: self.params.late_fee_first as u16, repeat: self.params.late_fee_repeat as u16 })
        } else {
            None
        }
    }
    /// The term of a hold in days, `None` at a rules version without one (`approval-life-design.md` §3).
    // @spec NC-GYM-CARD-ENGINE-RUN-209, NC-GYM-CARD-RULES-LIFE-005
    #[inline]
    pub const fn hold_days(&self) -> Option<u32> {
        if self.params.rules_version >= 4 {
            Some(self.params.hold_days)
        } else {
            None
        }
    }
    /// Checks the parameters and derives the constants (§2.1, §2.4; WIRE-001 to WIRE-010, WIRE-030).
    /// The first refusal in the order `A`, `START_DAY`, `DAYS`, `N`, `I`, `R`, `LATE_FEE_FIRST`, `LATE_FEE_REPEAT`, `HOLD_DAYS`,
    /// `RUN_TAG`, `slot_count` is returned. The amounts of the late fee are judged from version 3 on, the term of a hold from version 4 on.
    // @spec NC-GYM-CARD-RULES-WIRE-001, NC-GYM-CARD-RULES-WIRE-002, NC-GYM-CARD-RULES-WIRE-003, NC-GYM-CARD-RULES-WIRE-004, NC-GYM-CARD-RULES-WIRE-005, NC-GYM-CARD-RULES-WIRE-006, NC-GYM-CARD-RULES-WIRE-007, NC-GYM-CARD-RULES-WIRE-008, NC-GYM-CARD-RULES-WIRE-010, NC-GYM-CARD-RULES-WIRE-124, NC-GYM-CARD-RULES-WIRE-141, NC-GYM-CARD-RULES-WIRE-142, NC-GYM-CARD-RULES-WIRE-144, NC-GYM-CARD-ENGINE-RUN-202, NC-GYM-CARD-ENGINE-RUN-203, NC-GYM-CARD-ENGINE-RUN-207, NC-GYM-CARD-ENGINE-RUN-208, NC-GYM-CARD-RULES-LIFE-001, NC-GYM-CARD-RULES-LIFE-002, NC-GYM-CARD-RULES-LIMIT-001
    pub fn new(params: &RunParams) -> Result<RunConstants, ParamError> {
        let p = *params;
        let refuse = |name, message| Err(ParamError { name, message });
        if p.accounts < 1 {
            return refuse("A", "A, the number of accounts, must be at least 1, got 0".to_string());
        }
        let amounts = if p.rules_version >= 3 { [p.late_fee_first, p.late_fee_repeat] } else { [0, 0] };
        // Below version 4 the field is not read, so an accepted value stands in for it.
        let hold_days = if p.rules_version >= 4 { p.hold_days } else { *HOLD_DAYS_RANGE.start() };
        for (name, value, range) in [
            ("START_DAY", p.start_day, START_DAY_RANGE),
            ("DAYS", p.days, DAYS_RANGE),
            ("N", p.approvals, APPROVALS_RANGE),
            ("I", p.issuers, ISSUERS_RANGE),
            ("R", p.rules_version, RULES_VERSIONS),
            ("LATE_FEE_FIRST", amounts[0], LATE_FEE_RANGE),
            ("LATE_FEE_REPEAT", amounts[1], LATE_FEE_RANGE),
            ("HOLD_DAYS", hold_days, HOLD_DAYS_RANGE),
        ] {
            if !range.contains(&value) {
                return refuse(name, format!("{name} must lie in {} ..= {}, got {value}", range.start(), range.end()));
            }
        }
        if p.run_tag == 0 {
            return refuse("RUN_TAG", "RUN_TAG must not be 0".to_string());
        }
        let statements = months_touched(p.start_day, p.days);
        let slot_count = slot_count_of(p.accounts, statements, p.approvals);
        if slot_count > MAX_SLOT_COUNT {
            return refuse("slot_count", format!("slot_count must be at most {MAX_SLOT_COUNT}, and these parameters give {slot_count}"));
        }
        // Every id is below `slot_count`, so nothing from here on leaves 32 bits; every time is below 2^63.
        let first_statement = 1 + 2 * p.accounts;
        let start_ns = u64::from(p.start_day) * DAY_NS;
        Ok(RunConstants {
            params: p,
            statements,
            slot_count,
            first_ledger: 1 + p.accounts,
            first_statement,
            first_approval: first_statement + p.accounts * statements,
            open_ns: start_ns - DAY_NS,
            start_ns,
            end_ns: start_ns + u64::from(p.days) * DAY_NS,
        })
    }

    /// The parameters the constants were made from.
    #[inline]
    pub const fn params(&self) -> &RunParams {
        &self.params
    }
    /// `A`.
    #[inline]
    pub const fn accounts(&self) -> u32 {
        self.params.accounts
    }
    /// `C`, the statement slots per account (WIRE-010).
    #[inline]
    pub const fn statements(&self) -> u32 {
        self.statements
    }
    /// `N`, the approval slots per account.
    #[inline]
    pub const fn approvals(&self) -> u32 {
        self.params.approvals
    }
    /// `R`, the rules version the run follows.
    // @spec NC-GYM-CARD-RULES-WIRE-013
    #[inline]
    pub const fn rules_version(&self) -> u32 {
        self.params.rules_version
    }
    /// `RUN_TAG`.
    #[inline]
    pub const fn run_tag(&self) -> u64 {
        self.params.run_tag
    }
    /// `slot_count` (WIRE-030).
    #[inline]
    pub const fn slot_count(&self) -> u64 {
        self.slot_count
    }
    /// `OPEN_NS`, the least timestamp of an accepted data record (§2.2; WIRE-069).
    #[inline]
    pub const fn open_ns(&self) -> u64 {
        self.open_ns
    }
    /// `START_NS`, the least timestamp of an effective TICK (§2.2; `NC-GYM-CARD-RULES-SETTLE-002`).
    #[inline]
    pub const fn start_ns(&self) -> u64 {
        self.start_ns
    }
    /// `END_NS`: above every accepted data record, and the greatest timestamp of an effective TICK (§2.2; WIRE-069).
    #[inline]
    pub const fn end_ns(&self) -> u64 {
        self.end_ns
    }

    /// `auth(a)` (WIRE-026).
    // @spec NC-GYM-CARD-RULES-WIRE-026
    #[inline]
    pub fn auth(&self, account: u32) -> u32 {
        account.wrapping_add(1)
    }
    /// `ledger(a)` (WIRE-027).
    // @spec NC-GYM-CARD-RULES-WIRE-027
    #[inline]
    pub fn ledger(&self, account: u32) -> u32 {
        self.first_ledger.wrapping_add(account)
    }
    /// `statement(a, c)` (WIRE-028).
    // @spec NC-GYM-CARD-RULES-WIRE-028
    #[inline]
    pub fn statement(&self, account: u32, cycle: u32) -> u32 {
        self.first_statement.wrapping_add(account.wrapping_mul(self.statements)).wrapping_add(cycle)
    }
    /// `approval(a, n)` (WIRE-029).
    // @spec NC-GYM-CARD-RULES-WIRE-029
    #[inline]
    pub fn approval(&self, account: u32, request: u32) -> u32 {
        self.first_approval.wrapping_add(account.wrapping_mul(self.params.approvals)).wrapping_add(request)
    }
    /// The issuer that holds account `a`, `1 + (a mod I)` (WIRE-032). `I <= 65,535`, so it fits a `u16`.
    // @spec NC-GYM-CARD-RULES-WIRE-032
    #[inline]
    pub fn issuer_of(&self, account: u32) -> u16 {
        (1 + account % self.params.issuers) as u16
    }

    /// What slot `slot` is, `None` at or above `slot_count` (§2.4; WIRE-025 to WIRE-031). Divides; for reports and checkers.
    // @spec NC-GYM-CARD-RULES-WIRE-025, NC-GYM-CARD-RULES-WIRE-026, NC-GYM-CARD-RULES-WIRE-027, NC-GYM-CARD-RULES-WIRE-028, NC-GYM-CARD-RULES-WIRE-029, NC-GYM-CARD-RULES-WIRE-030, NC-GYM-CARD-RULES-WIRE-031, NC-GYM-CARD-RULES-WIRE-115
    pub fn locate(&self, slot: u32) -> Option<SlotId> {
        if u64::from(slot) >= self.slot_count {
            None
        } else if slot >= self.first_approval {
            let k = slot - self.first_approval;
            Some(SlotId::Approval { account: k / self.params.approvals, request: k % self.params.approvals })
        } else if slot >= self.first_statement {
            let k = slot - self.first_statement;
            Some(SlotId::Statement { account: k / self.statements, cycle: k % self.statements })
        } else if slot >= self.first_ledger {
            Some(SlotId::Ledger { account: slot - self.first_ledger })
        } else if slot >= 1 {
            Some(SlotId::Auth { account: slot - 1 })
        } else {
            Some(SlotId::World)
        }
    }
    /// The slot ids of one kind, a contiguous range (§2.4): its start is the kind's first slot, its length
    /// their number (also `f` and `z` of `world-design.md` §8.3, kind 14).
    // @spec NC-GYM-CARD-RULES-WIRE-025, NC-GYM-CARD-RULES-WIRE-030
    pub fn slots(&self, kind: SlotKind) -> Range<u64> {
        let [ledger, statement, approval] = [self.first_ledger, self.first_statement, self.first_approval].map(u64::from);
        match kind {
            SlotKind::World => 0..1,
            SlotKind::Auth => 1..ledger,
            SlotKind::Ledger => ledger..statement,
            SlotKind::Statement => statement..approval,
            SlotKind::Approval => approval..self.slot_count,
        }
    }
    /// The account whose AUTH slot `slot` is, `None` when it is no AUTH slot (WIRE-071, WIRE-077). No division.
    // @spec NC-GYM-CARD-RULES-WIRE-026
    #[inline]
    pub fn account_of_auth(&self, slot: u32) -> Option<u32> {
        let account = slot.wrapping_sub(1);
        (account < self.params.accounts).then_some(account)
    }
    /// The request number of `slot` when it lies in the approval block of `account`, else `None`
    /// (`engine-design.md` §3.1; WIRE-078, WIRE-079). No division.
    // @spec NC-GYM-CARD-RULES-WIRE-031, NC-GYM-CARD-RULES-WIRE-115
    #[inline]
    pub fn request_in_block(&self, account: u32, slot: u32) -> Option<u32> {
        // In 64 bits, so that an account outside the plan cannot wrap onto another's block.
        let block = u64::from(self.first_approval) + u64::from(account) * u64::from(self.params.approvals);
        let request = u64::from(slot).wrapping_sub(block);
        (account < self.params.accounts && request < u64::from(self.params.approvals)).then_some(request as u32)
    }

    /// The stored second of a timestamp, `(ts − OPEN_NS) / 10^9` as a `u32` (§2.2; WIRE-016).
    ///
    /// Below `OPEN_NS` the value is unspecified: no accepted data record and no effective TICK has such a
    /// timestamp, so no output can show it. This function wraps there and does not panic.
    // @spec NC-GYM-CARD-RULES-WIRE-016, NC-GYM-CARD-RULES-WIRE-022
    #[inline]
    pub fn stored_second(&self, timestamp_ns: u64) -> u32 {
        (timestamp_ns.wrapping_sub(self.open_ns) / SECOND_NS) as u32
    }
}
