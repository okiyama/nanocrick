// lane: wire
//! Constants of the rules leaf (`rules-design.md` §2 to §5, §11). Status flags, dead-letter reasons and
//! `CRC_PRESENT` are the engine's and are used from `nc_abi::{status, dlq, NC_RECFLAG_CRC_PRESENT}`.

/// The rules versions a run can follow: the accepted values of the run parameter `R` (§1, §2.1; WIRE-008, WIRE-124).
pub const RULES_VERSIONS: core::ops::RangeInclusive<u32> = 1..=5;
/// Accepted values of `LATE_FEE_FIRST` and `LATE_FEE_REPEAT` from version 3 on, cents (§2.1; WIRE-141, WIRE-142).
pub const LATE_FEE_RANGE: core::ops::RangeInclusive<u32> = 0..=65_535;
/// Accepted values of `HOLD_DAYS` from version 4 on (`approval-life-design.md` §3; LIFE-001, LIFE-002).
pub const HOLD_DAYS_RANGE: core::ops::RangeInclusive<u32> = 1..=3_660;
/// From version 3 on: how many statements before the unpaid one are searched for a late fee (§6.6).
pub const LATE_FEE_CYCLES: u16 = 6;
/// Accepted request limits, the `primary_value` of a `LIMIT_SET`. From version 5 on (`mid-year-rule-design.md` §3; LIMIT-008, LIMIT-010).
pub const REQUEST_LIMITS: core::ops::RangeInclusive<i64> = 1..=65_535;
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

/// Response codes, in `APPROVAL.response` and in decision log entries (§5.3; WIRE-109, LIMIT-013). 0 is "no code".
// @spec NC-GYM-CARD-RULES-WIRE-109, NC-GYM-CARD-RULES-LIMIT-013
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
    /// The cycle's requests have reached the account's request limit. From rules version 5 on.
    pub const DECLINED_LIMIT: u8 = 5;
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
            DECLINED_LIMIT => "DECLINED_LIMIT",
            UNLOGGED => "UNLOGGED",
            _ => "?",
        }
    }
}

/// Values of `APPROVAL.state` (§4.6; WIRE-108, LIFE-007).
// @spec NC-GYM-CARD-RULES-WIRE-108, NC-GYM-CARD-RULES-LIFE-007
pub mod state {
    /// No outcome yet.
    pub const PENDING: u8 = 0;
    /// Approved, holding the request's amount.
    pub const OPEN: u8 = 1;
    /// Posted; final.
    pub const CLEARED: u8 = 2;
    /// Declined; final.
    pub const DECLINED: u8 = 3;
    /// The hold ended because its term ran out; final. From rules version 4 on.
    pub const EXPIRED: u8 = 4;

    /// The name of a state for output, `"?"` for a value the rules do not define.
    pub const fn name(state: u8) -> &'static str {
        match state {
            PENDING => "PENDING",
            OPEN => "OPEN",
            CLEARED => "CLEARED",
            DECLINED => "DECLINED",
            EXPIRED => "EXPIRED",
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

/// Bits of `APPROVAL.flags` (§4.6; WIRE-111, LIFE-008).
// @spec NC-GYM-CARD-RULES-WIRE-111, NC-GYM-CARD-RULES-LIFE-008
pub mod flags {
    /// Posted without a confirmed approval.
    pub const NO_APPROVAL: u8 = 1 << 0;
    /// Posted above the approved amount.
    pub const OVER_CLEARED: u8 = 1 << 1;
    /// Posted after the hold had expired. From rules version 4 on.
    pub const AFTER_END: u8 = 1 << 2;
}

/// `AUTH.status` of an open account; 0 is "not open" (§4.3, HR-21).
pub const ACCOUNT_IS_OPEN: u8 = 1;
/// `STATEMENT.status` of a cut statement; 0 is "not cut" (§4.5, HR-21).
pub const STATEMENT_IS_CUT: u8 = 1;
/// `LEDGER.past_due` of an account whose last statement failed its due test; 0 otherwise (§4.4; WIRE-140). From version 2 on.
// @spec NC-GYM-CARD-RULES-WIRE-140
pub const ACCOUNT_IS_PAST_DUE: u8 = 1;

/// Bits of `STATEMENT.flags` (§4.5; WIRE-139). From version 2 on.
// @spec NC-GYM-CARD-RULES-WIRE-139
pub mod statement_flags {
    /// The statement before this one failed its due test.
    pub const PAST_DUE: u8 = 1 << 0;
}

/// Greatest `payment_number` of an accepted `PAYMENT` (§3.2; WIRE-132). From version 2 on.
pub const MAX_PAYMENT_NUMBER: u16 = 65_534;
/// Least minimum payment of a balance that is not below it, in cents. Version 2.
pub const MINIMUM_PAYMENT_FLOOR: i64 = 2_500;
/// The minimum payment is the balance divided by this, 1% of it, where that is above the floor. Version 2.
pub const MINIMUM_PAYMENT_DIVISOR: i64 = 100;
