// lane: wire
//! The run parameters, the constants derived from them, and the id plan (`rules-design.md` §2.1, §2.2, §2.4).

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
    /// `RUN_TAG`: not 0; derived from the manifest by `run::run_tag`.
    pub run_tag: u64,
}

impl RunParams {
    /// The slice's defaults of §2.1 with the given tag (WIRE-011).
    pub const fn slice(run_tag: u64) -> RunParams {
        RunParams { accounts: 1_000, start_day: 21_184, days: 31, approvals: 256, issuers: 4, run_tag }
    }
}

/// A run parameter outside its accepted range (§2.1, §2.4; WIRE-001 to WIRE-007).
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ParamError {
    /// The rules' name of what is out of range: `A`, `START_DAY`, `DAYS`, `N`, `I`, `RUN_TAG` or `slot_count`.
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
pub fn slot_count_of(accounts: u32, statements: u32, approvals: u32) -> u64 {
    let _ = (accounts, statements, approvals);
    todo!()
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
    /// Checks the parameters and derives the constants (§2.1, §2.4; WIRE-001 to WIRE-010, WIRE-030).
    /// The first refusal in the order `A`, `START_DAY`, `DAYS`, `N`, `I`, `RUN_TAG`, `slot_count` is returned.
    pub fn new(params: &RunParams) -> Result<RunConstants, ParamError> {
        let _ = params;
        todo!()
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
    #[inline]
    pub fn auth(&self, account: u32) -> u32 {
        let _ = account;
        todo!()
    }
    /// `ledger(a)` (WIRE-027).
    #[inline]
    pub fn ledger(&self, account: u32) -> u32 {
        let _ = account;
        todo!()
    }
    /// `statement(a, c)` (WIRE-028).
    #[inline]
    pub fn statement(&self, account: u32, cycle: u32) -> u32 {
        let _ = (account, cycle);
        todo!()
    }
    /// `approval(a, n)` (WIRE-029).
    #[inline]
    pub fn approval(&self, account: u32, request: u32) -> u32 {
        let _ = (account, request);
        todo!()
    }
    /// The issuer that holds account `a`, `1 + (a mod I)` (WIRE-032). `I <= 65,535`, so it fits a `u16`.
    #[inline]
    pub fn issuer_of(&self, account: u32) -> u16 {
        let _ = account;
        todo!()
    }

    /// What slot `slot` is, `None` at or above `slot_count` (§2.4; WIRE-025 to WIRE-031). Divides; for reports and checkers.
    pub fn locate(&self, slot: u32) -> Option<SlotId> {
        let _ = slot;
        todo!()
    }
    /// The slot ids of one kind, a contiguous range (§2.4): its start is the kind's first slot, its length
    /// their number (also `f` and `z` of `world-design.md` §8.3, kind 14).
    pub fn slots(&self, kind: SlotKind) -> Range<u64> {
        let _ = kind;
        todo!()
    }
    /// The account whose AUTH slot `slot` is, `None` when it is no AUTH slot (WIRE-071, WIRE-077). No division.
    #[inline]
    pub fn account_of_auth(&self, slot: u32) -> Option<u32> {
        let _ = slot;
        todo!()
    }
    /// The request number of `slot` when it lies in the approval block of `account`, else `None`
    /// (`engine-design.md` §3.1; WIRE-078, WIRE-079). No division.
    #[inline]
    pub fn request_in_block(&self, account: u32, slot: u32) -> Option<u32> {
        let _ = (account, slot);
        todo!()
    }

    /// The stored second of a timestamp, `(ts − OPEN_NS) / 10^9` as a `u32` (§2.2; WIRE-016). Wraps below `OPEN_NS`.
    #[inline]
    pub fn stored_second(&self, timestamp_ns: u64) -> u32 {
        let _ = timestamp_ns;
        todo!()
    }
}
