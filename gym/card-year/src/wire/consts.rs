// lane: wire
//! Constants of the rules leaf (`rules-design.md` §2 to §5, §11). Status flags, dead-letter reasons and
//! `CRC_PRESENT` are the engine's and are used from `nc_abi::{status, dlq, NC_RECFLAG_CRC_PRESENT}`.

/// The rules version (§1, HR-24; WIRE-013).
// @spec NC-GYM-CARD-RULES-WIRE-013
pub const RULES_VERSION: u32 = 1;
/// Application layout of every data record (`card-year-design.md` §4, HR-20; WIRE-049 to WIRE-051).
pub const LAYOUT_ID: u8 = 0xA0;
/// Application profile of the slot table (`card-year-design.md` §4).
pub const PROFILE_ID: u16 = 0x8020;

/// Greatest amount and credit limit on a data record, in cents (§2.3, HR-4; WIRE-073).
pub const MAX_AMOUNT: i64 = 99_999_999;
/// Nanoseconds in a day (§2.2; WIRE-014).
pub const DAY_NS: u64 = 86_400_000_000_000;
/// Nanoseconds in a second (§2.2; WIRE-016).
pub const SECOND_NS: u64 = 1_000_000_000;
/// Seconds in a day (§2.2).
pub const DAY_S: u32 = 86_400;
/// Entries of the decision log, which is also the number of decisions per account and window (HR-7; WIRE-107).
pub const LOG_ENTRIES: u32 = 16;
/// Greatest `cycle_day` (HR-13; WIRE-075). The least is 1.
pub const MAX_CYCLE_DAY: u8 = 28;

/// Accepted range of `START_DAY` (§2.1, HR-18; WIRE-002).
pub const START_DAY_RANGE: core::ops::RangeInclusive<u32> = 1..=60_000;
/// Accepted range of `DAYS` (§2.1, HR-18; WIRE-003).
pub const DAYS_RANGE: core::ops::RangeInclusive<u32> = 1..=3_660;
/// Accepted range of `N` (§2.1, HR-18; WIRE-004).
pub const APPROVALS_RANGE: core::ops::RangeInclusive<u32> = 1..=65_535;
/// Accepted range of `I` (§2.1, HR-18; WIRE-005).
pub const ISSUERS_RANGE: core::ops::RangeInclusive<u32> = 1..=65_535;
/// Greatest accepted `slot_count` (§2.4; WIRE-007).
pub const MAX_SLOT_COUNT: u64 = u32::MAX as u64;

/// Response codes, in `APPROVAL.response` and in decision log entries (§5.3; WIRE-109). 0 is "no code".
// @spec NC-GYM-CARD-RULES-WIRE-109
pub mod response {
    /// No code yet.
    pub const NONE: u8 = 0;
    /// Approved.
    pub const APPROVED: u8 = 1;
    /// The amount exceeds what is left of the open-to-buy.
    pub const DECLINED_FUNDS: u8 = 2;
    /// The account is not open.
    pub const DECLINED_NOT_OPEN: u8 = 3;
    /// The issuer on the leg does not hold the account.
    pub const DECLINED_NO_ROUTE: u8 = 4;
    /// The window passed over the request without a log entry. Never in the log itself.
    pub const UNLOGGED: u8 = 15;

    /// The name of a code for output, `"?"` for a value the rules do not define.
    pub const fn name(code: u8) -> &'static str {
        match code {
            NONE => "NONE",
            APPROVED => "APPROVED",
            DECLINED_FUNDS => "DECLINED_FUNDS",
            DECLINED_NOT_OPEN => "DECLINED_NOT_OPEN",
            DECLINED_NO_ROUTE => "DECLINED_NO_ROUTE",
            UNLOGGED => "UNLOGGED",
            _ => "?",
        }
    }
}

/// Values of `APPROVAL.state` (§4.6; WIRE-108).
// @spec NC-GYM-CARD-RULES-WIRE-108
pub mod state {
    /// No outcome yet.
    pub const PENDING: u8 = 0;
    /// Approved, holding the request's amount.
    pub const OPEN: u8 = 1;
    /// Posted; final.
    pub const CLEARED: u8 = 2;
    /// Declined; final.
    pub const DECLINED: u8 = 3;

    /// The name of a state for output, `"?"` for a value the rules do not define.
    pub const fn name(state: u8) -> &'static str {
        match state {
            PENDING => "PENDING",
            OPEN => "OPEN",
            CLEARED => "CLEARED",
            DECLINED => "DECLINED",
            _ => "?",
        }
    }
}

/// Bits of `APPROVAL.legs` (§4.6; WIRE-110).
// @spec NC-GYM-CARD-RULES-WIRE-110
pub mod legs {
    /// An accepted `AUTH_RECORD` was received.
    pub const AUTH_RECORD: u8 = 1 << 0;
    /// An accepted `CLEARING` was received.
    pub const CLEARING: u8 = 1 << 1;
}

/// Bits of `APPROVAL.flags` (§4.6; WIRE-111).
// @spec NC-GYM-CARD-RULES-WIRE-111
pub mod flags {
    /// Posted without a confirmed approval.
    pub const NO_APPROVAL: u8 = 1 << 0;
    /// Posted above the approved amount.
    pub const OVER_CLEARED: u8 = 1 << 1;
}

/// `AUTH.status` of an open account; 0 is "not open" (§4.3, HR-21).
pub const ACCOUNT_IS_OPEN: u8 = 1;
/// `STATEMENT.status` of a cut statement; 0 is "not cut" (§4.5, HR-21).
pub const STATEMENT_IS_CUT: u8 = 1;
