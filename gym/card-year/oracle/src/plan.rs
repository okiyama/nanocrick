// lane: oracle-intake
//! The run parameters checked, and the range and id plan derived from them (`rules-design.md` §2).

use crate::Params;

pub(crate) const DAY_NS: u64 = 86_400_000_000_000;
const SECOND_NS: u64 = 1_000_000_000;

/// What the rules derive from an accepted parameter set, and the version they follow. Slot ids are `u64`, so that none wraps.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) struct Plan {
    /// `R >= 2`: the run knows the `PAYMENT` record.
    pub(crate) payments: bool,
    /// `R >= 3`: a payment that was overtaken by at most five numbers is still taken.
    pub(crate) owed_numbers: bool,
    /// `R >= 5`: the run knows the `LIMIT_SET` record, and an account may have a limit on its requests.
    pub(crate) request_limits: bool,
    /// `A`.
    accounts: u64,
    /// `N`.
    approvals: u64,
    /// `I`.
    issuers: u64,
    /// `C`, statement slots per account.
    pub(crate) statements: u64,
    /// `1 + A × (2 + C + N)`.
    pub(crate) slot_count: u64,
    /// The first nanosecond a data record may carry.
    pub(crate) open_ns: u64,
    /// The first nanosecond after the range.
    pub(crate) end_ns: u64,
}

impl Plan {
    /// Checks the rules version, then the other parameters in the order the rules list them, and derives
    /// the plan. Allocates no table, so that the largest accepted parameter sets can be judged on any
    /// machine.
    // @spec NC-GYM-CARD-RULES-WIRE-001, NC-GYM-CARD-RULES-WIRE-002, NC-GYM-CARD-RULES-WIRE-003
    // @spec NC-GYM-CARD-RULES-WIRE-004, NC-GYM-CARD-RULES-WIRE-005, NC-GYM-CARD-RULES-WIRE-006
    // @spec NC-GYM-CARD-RULES-WIRE-007, NC-GYM-CARD-RULES-WIRE-008, NC-GYM-CARD-RULES-WIRE-010
    // @spec NC-GYM-CARD-RULES-WIRE-030, NC-GYM-CARD-RULES-WIRE-124, NC-GYM-CARD-PROOF-597
    // @spec NC-GYM-CARD-RULES-WIRE-141, NC-GYM-CARD-RULES-WIRE-142, NC-GYM-CARD-RULES-WIRE-144
    // @spec NC-GYM-CARD-RULES-LIFE-001, NC-GYM-CARD-RULES-LIFE-002, NC-GYM-CARD-RULES-LIFE-005
    // @spec NC-GYM-CARD-PROOF-1065, NC-GYM-CARD-PROOF-1205, NC-GYM-CARD-PROOF-1206
    // @spec NC-GYM-CARD-RULES-LIMIT-001, NC-GYM-CARD-PROOF-1280
    pub(crate) fn derive(params: &Params) -> Result<Plan, String> {
        if !(1..=5).contains(&params.rules_version) {
            return Err(format!(
                "rules_version is {}, none of 1, 2, 3, 4 and 5",
                params.rules_version
            ));
        }
        let ranges = [
            ("A", params.accounts, u32::MAX),
            ("START_DAY", params.start_day, 60_000),
            ("DAYS", params.days, 3_660),
            ("N", params.approvals, 65_535),
            ("I", params.issuers, 65_535),
        ];
        for (name, value, largest) in ranges {
            if value < 1 || value > largest {
                return Err(format!("{name} is {value}, outside 1 ..= {largest}"));
            }
        }
        if params.run_tag == 0 {
            return Err("RUN_TAG is 0".to_string());
        }
        // At versions 1 and 2 the two amounts are no parameters of the run.
        if params.rules_version >= 3 {
            let amounts = [
                ("LATE_FEE_FIRST", params.late_fee_first),
                ("LATE_FEE_REPEAT", params.late_fee_repeat),
            ];
            for (name, value) in amounts {
                if value > 65_535 {
                    return Err(format!("{name} is {value}, outside 0 ..= 65535"));
                }
            }
        }
        // Below version 4 a hold has no term, whatever the field says.
        if params.rules_version >= 4 && !(1..=3_660).contains(&params.hold_days) {
            return Err(format!(
                "HOLD_DAYS is {}, outside 1 ..= 3660",
                params.hold_days
            ));
        }

        let accounts = u64::from(params.accounts);
        let approvals = u64::from(params.approvals);
        let start_day = u64::from(params.start_day);
        let end_day = start_day + u64::from(params.days);
        // The months of a range without gaps are all those from its first to its last.
        let statements = month_number(end_day - 1) - month_number(start_day) + 1;
        // Below 2^32 × 2^17: no overflow.
        let slot_count = 1 + accounts * (2 + statements + approvals);
        if slot_count > u64::from(u32::MAX) {
            return Err(format!(
                "A and N give {slot_count} slots, more than {}",
                u32::MAX
            ));
        }
        Ok(Plan {
            payments: params.rules_version >= 2,
            owed_numbers: params.rules_version >= 3,
            request_limits: params.rules_version >= 5,
            accounts,
            approvals,
            issuers: u64::from(params.issuers),
            statements,
            slot_count,
            open_ns: (start_day - 1) * DAY_NS,
            end_ns: end_day * DAY_NS,
        })
    }

    /// The account whose AUTH slot `slot` is.
    // @spec NC-GYM-CARD-RULES-WIRE-026
    pub(crate) fn account_of_auth(&self, slot: u32) -> Option<u64> {
        let slot = u64::from(slot);
        (1..=self.accounts).contains(&slot).then(|| slot - 1)
    }

    /// The account whose LEDGER slot `slot` is.
    // @spec NC-GYM-CARD-RULES-WIRE-027
    pub(crate) fn account_of_ledger(&self, slot: u32) -> Option<u64> {
        let slot = u64::from(slot);
        (1 + self.accounts..=2 * self.accounts)
            .contains(&slot)
            .then(|| slot - 1 - self.accounts)
    }

    /// The account and request number whose APPROVAL slot `slot` is.
    // @spec NC-GYM-CARD-RULES-WIRE-029, NC-GYM-CARD-RULES-WIRE-031, NC-GYM-CARD-RULES-WIRE-115
    pub(crate) fn request_of_approval(&self, slot: u32) -> Option<(u64, u64)> {
        let slot = u64::from(slot);
        let first = 1 + 2 * self.accounts + self.accounts * self.statements;
        (first..self.slot_count).contains(&slot).then(|| {
            (
                (slot - first) / self.approvals,
                (slot - first) % self.approvals,
            )
        })
    }

    /// The issuer that holds `account`.
    // @spec NC-GYM-CARD-RULES-WIRE-032
    pub(crate) fn issuer(&self, account: u64) -> u64 {
        1 + account % self.issuers
    }

    /// The stored second of a timestamp in `OPEN_NS .. END_NS`; at most 3,661 days, so it fits.
    // @spec NC-GYM-CARD-RULES-WIRE-016, NC-GYM-CARD-RULES-WIRE-022
    pub(crate) fn stored_second(&self, timestamp_ns: u64) -> u32 {
        (timestamp_ns.wrapping_sub(self.open_ns) / SECOND_NS) as u32
    }
}

/// Calendar months from January 1970 to the month of epoch day `day`, proleptic Gregorian.
fn month_number(day: u64) -> u64 {
    let mut left = day;
    let mut year = 1970;
    let mut months = 0;
    loop {
        let leap = year % 4 == 0 && (year % 100 != 0 || year % 400 == 0);
        let february = if leap { 29 } else { 28 };
        for length in [31, february, 31, 30, 31, 30, 31, 31, 30, 31, 30, 31] {
            if left < length {
                return months;
            }
            left -= length;
            months += 1;
        }
        year += 1;
    }
}
