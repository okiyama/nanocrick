// lane: oracle-intake
//! What an accepted data record does to the slot it is addressed to (`rules-design.md` §5;
//! `mid-year-rule-design.md` §3 to §5).

use crate::plan::Plan;

/// An accepted data record: well addressed, its amount in `1 ..= 99,999,999`.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) struct Leg {
    /// The addressed slot, `domain_id`.
    pub(crate) slot: u32,
    /// Cents: the credit limit of an opening, the amount of any other leg. For a `LIMIT_SET`, requests.
    pub(crate) amount: u32,
    pub(crate) kind: Kind,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum Kind {
    Open {
        cycle_day: u8,
    },
    Decide {
        account: u64,
        request: u64,
        issuer: u16,
    },
    Record {
        second: u32,
        merchant: u32,
        mcc: u16,
    },
    Clearing {
        second: u32,
    },
    /// Version 2.
    Payment {
        number: u16,
    },
    /// Version 5: the account may make this many requests in a cycle.
    LimitSet {
        requests: u16,
    },
}

const APPROVED: u64 = 1;
const DECLINED_FUNDS: u64 = 2;
const DECLINED_NOT_OPEN: u64 = 3;
const DECLINED_NO_ROUTE: u64 = 4;
const DECLINED_LIMIT: u64 = 5;

const LOG_ENTRIES: u64 = 16;

/// The limit of an AUTH slot, `u16` each (`mid-year-rule-design.md` §3).
const REQUEST_LIMIT: usize = 40;
const CYCLE_REQUESTS: usize = 42;
const LIMIT_NEXT: usize = 44;

/// One slot of the table. Offsets are those of `rules-design.md` §4.3, §4.4 and §4.6, and of
/// `mid-year-rule-design.md` §3.
struct Slot<'a>(&'a mut [u8]);

impl Slot<'_> {
    fn read<const W: usize>(&self, offset: usize) -> [u8; W] {
        let mut bytes = [0; W];
        bytes.copy_from_slice(&self.0[offset..offset + W]);
        bytes
    }
    fn write<const W: usize>(&mut self, offset: usize, bytes: [u8; W]) {
        self.0[offset..offset + W].copy_from_slice(&bytes);
    }
}

/// Applies `leg` to its slot and says whether the record is emitted.
// @spec NC-GYM-CARD-RULES-WIRE-112, NC-GYM-CARD-RULES-WIRE-113, NC-GYM-CARD-RULES-AUTH-048
// @spec NC-GYM-CARD-RULES-AUTH-007, NC-GYM-CARD-RULES-AUTH-040, NC-GYM-CARD-RULES-AUTH-047
// @spec NC-GYM-CARD-RULES-WIRE-017, NC-GYM-CARD-RULES-WIRE-018, NC-GYM-CARD-RULES-AUTH-052
pub(crate) fn apply(table: &mut [u8], plan: &Plan, leg: &Leg) -> bool {
    let start = leg.slot as usize * 64;
    let mut slot = Slot(&mut table[start..start + 64]);
    match leg.kind {
        Kind::Open { cycle_day } => {
            open(&mut slot, leg.amount, cycle_day);
            false
        }
        Kind::Decide {
            account,
            request,
            issuer,
        } => {
            let routed = u64::from(issuer) == plan.issuer(account);
            // The limit sees every accepted request, whatever becomes of it.
            let within = !plan.request_limits || count_request(&mut slot, request);
            decide(&mut slot, leg.amount, request, routed, within)
        }
        Kind::Record {
            second,
            merchant,
            mcc,
        } => {
            record(&mut slot, leg.amount, second, merchant, mcc);
            false
        }
        Kind::Clearing { second } => {
            clearing(&mut slot, leg.amount, second);
            false
        }
        Kind::Payment { number } => {
            payment(&mut slot, leg.amount, number, plan.owed_numbers);
            false
        }
        Kind::LimitSet { requests } => {
            limit_set(&mut slot, requests);
            false
        }
    }
}

/// `ACCOUNT_OPEN` (§5.1).
// @spec NC-GYM-CARD-RULES-AUTH-001, NC-GYM-CARD-RULES-AUTH-002, NC-GYM-CARD-RULES-AUTH-003
// @spec NC-GYM-CARD-RULES-AUTH-004, NC-GYM-CARD-RULES-AUTH-005, NC-GYM-CARD-RULES-AUTH-006
// @spec NC-GYM-CARD-RULES-WIRE-021, NC-GYM-CARD-RULES-WIRE-103
fn open(slot: &mut Slot, limit: u32, cycle_day: u8) {
    if slot.0[0] != 0 {
        return;
    }
    let open_to_buy = i64::from_le_bytes(slot.read(8));
    slot.0[0] = 1;
    slot.0[1] = cycle_day;
    slot.write(8, open_to_buy.wrapping_add(i64::from(limit)).to_le_bytes());
    slot.write(24, limit.to_le_bytes());
}

/// `AUTH_DECIDE` (§5.2). True when the request is approved now.
// @spec NC-GYM-CARD-RULES-AUTH-008, NC-GYM-CARD-RULES-AUTH-009, NC-GYM-CARD-RULES-AUTH-010
// @spec NC-GYM-CARD-RULES-AUTH-011, NC-GYM-CARD-RULES-AUTH-012, NC-GYM-CARD-RULES-AUTH-013
// @spec NC-GYM-CARD-RULES-AUTH-014, NC-GYM-CARD-RULES-AUTH-015, NC-GYM-CARD-RULES-AUTH-016
// @spec NC-GYM-CARD-RULES-AUTH-017, NC-GYM-CARD-RULES-AUTH-018, NC-GYM-CARD-RULES-AUTH-019
// @spec NC-GYM-CARD-RULES-AUTH-020, NC-GYM-CARD-RULES-AUTH-021, NC-GYM-CARD-RULES-AUTH-022
// @spec NC-GYM-CARD-RULES-AUTH-023, NC-GYM-CARD-RULES-AUTH-024, NC-GYM-CARD-RULES-AUTH-032
// @spec NC-GYM-CARD-RULES-WIRE-024, NC-GYM-CARD-RULES-WIRE-107, NC-GYM-CARD-RULES-WIRE-117
fn decide(slot: &mut Slot, amount: u32, request: u64, routed: bool, within: bool) -> bool {
    let window_base = u64::from(u16::from_le_bytes(slot.read(2)));
    let Some(entry) = request.checked_sub(window_base) else {
        return false;
    };
    let log = u64::from_le_bytes(slot.read(16));
    let decidable = entry < LOG_ENTRIES;
    if decidable && log >> (4 * entry) & 0xF != 0 {
        return false;
    }

    // `request` is at most 65,534, so its successor fits the field.
    let window_next = u16::from_le_bytes(slot.read(4)).max((request + 1) as u16);
    slot.write(4, window_next.to_le_bytes());
    if !decidable {
        return false;
    }

    let code = response_code(slot, amount, routed, within);
    slot.write(16, (log | code << (4 * entry)).to_le_bytes());
    if code != APPROVED {
        return false;
    }
    let holds_window = u32::from_le_bytes(slot.read(28));
    slot.write(28, holds_window.wrapping_add(amount).to_le_bytes());
    true
}

/// The credit decision (§5.3): the code of the first test that fails.
// @spec NC-GYM-CARD-RULES-AUTH-025, NC-GYM-CARD-RULES-AUTH-026, NC-GYM-CARD-RULES-AUTH-027
// @spec NC-GYM-CARD-RULES-AUTH-028, NC-GYM-CARD-RULES-AUTH-029, NC-GYM-CARD-RULES-AUTH-030
// @spec NC-GYM-CARD-RULES-AUTH-031, NC-GYM-CARD-RULES-WIRE-109
// @spec NC-GYM-CARD-RULES-LIMIT-028, NC-GYM-CARD-RULES-LIMIT-029, NC-GYM-CARD-RULES-LIMIT-030
// @spec NC-GYM-CARD-RULES-LIMIT-031, NC-GYM-CARD-RULES-LIMIT-032, NC-GYM-CARD-RULES-LIMIT-033
fn response_code(slot: &Slot, amount: u32, routed: bool, within: bool) -> u64 {
    // In 128 bits the difference is exact for every value the two fields can hold.
    let open_to_buy = i128::from(i64::from_le_bytes(slot.read(8)));
    let holds_window = i128::from(u32::from_le_bytes(slot.read(28)));
    if !routed {
        DECLINED_NO_ROUTE
    } else if slot.0[0] != 1 {
        DECLINED_NOT_OPEN
    } else if !within {
        DECLINED_LIMIT
    } else if i128::from(amount) > open_to_buy - holds_window {
        DECLINED_FUNDS
    } else {
        APPROVED
    }
}

/// `LIMIT_SET` (`mid-year-rule-design.md` §4), version 5: the first one sets the limit, a later one
/// changes nothing.
// @spec NC-GYM-CARD-RULES-LIMIT-016, NC-GYM-CARD-RULES-LIMIT-017, NC-GYM-CARD-RULES-LIMIT-018
// @spec NC-GYM-CARD-RULES-LIMIT-019, NC-GYM-CARD-RULES-LIMIT-037
fn limit_set(slot: &mut Slot, requests: u16) {
    if slot.read(REQUEST_LIMIT) == [0; 2] {
        slot.write(REQUEST_LIMIT, requests.to_le_bytes());
    }
}

/// The limit test of an accepted request (`mid-year-rule-design.md` §5), version 5: counts the request
/// if it is a new one, and says whether it is within the limit of its account. A table whose count is
/// above its limit, which no stream produces, is read as a limit that is used up.
// @spec NC-GYM-CARD-RULES-LIMIT-020, NC-GYM-CARD-RULES-LIMIT-021, NC-GYM-CARD-RULES-LIMIT-022
// @spec NC-GYM-CARD-RULES-LIMIT-023, NC-GYM-CARD-RULES-LIMIT-024, NC-GYM-CARD-RULES-LIMIT-025
// @spec NC-GYM-CARD-RULES-LIMIT-026, NC-GYM-CARD-RULES-LIMIT-027, NC-GYM-CARD-RULES-LIMIT-012
fn count_request(slot: &mut Slot, request: u64) -> bool {
    let request_limit = u16::from_le_bytes(slot.read(REQUEST_LIMIT));
    let cycle_requests = u16::from_le_bytes(slot.read(CYCLE_REQUESTS));
    let limit_next = u16::from_le_bytes(slot.read(LIMIT_NEXT));
    if request_limit == 0 {
        return true;
    }
    if request < u64::from(limit_next) {
        return false;
    }
    // `request` is at most 65,534, so its successor fits the field.
    slot.write(LIMIT_NEXT, ((request + 1) as u16).to_le_bytes());
    if cycle_requests >= request_limit {
        return false;
    }
    slot.write(CYCLE_REQUESTS, (cycle_requests + 1).to_le_bytes());
    true
}

/// `AUTH_RECORD` (§5.4).
// @spec NC-GYM-CARD-RULES-AUTH-033, NC-GYM-CARD-RULES-AUTH-034, NC-GYM-CARD-RULES-AUTH-035
// @spec NC-GYM-CARD-RULES-AUTH-036, NC-GYM-CARD-RULES-AUTH-037, NC-GYM-CARD-RULES-AUTH-038
// @spec NC-GYM-CARD-RULES-AUTH-039, NC-GYM-CARD-RULES-AUTH-041
// @spec NC-GYM-CARD-RULES-WIRE-106, NC-GYM-CARD-RULES-WIRE-110
fn record(slot: &mut Slot, amount: u32, second: u32, merchant: u32, mcc: u16) {
    if slot.0[0] & 0b01 != 0 {
        return;
    }
    slot.0[0] |= 0b01;
    slot.write(2, mcc.to_le_bytes());
    slot.write(4, amount.to_le_bytes());
    slot.write(8, second.to_le_bytes());
    slot.write(12, merchant.to_le_bytes());
}

/// `CLEARING` (§5.5).
// @spec NC-GYM-CARD-RULES-AUTH-042, NC-GYM-CARD-RULES-AUTH-043, NC-GYM-CARD-RULES-AUTH-044
// @spec NC-GYM-CARD-RULES-AUTH-045, NC-GYM-CARD-RULES-AUTH-046
// @spec NC-GYM-CARD-RULES-WIRE-106, NC-GYM-CARD-RULES-WIRE-110
fn clearing(slot: &mut Slot, amount: u32, second: u32) {
    if slot.0[0] & 0b10 != 0 {
        return;
    }
    slot.0[0] |= 0b10;
    slot.write(16, amount.to_le_bytes());
    slot.write(20, second.to_le_bytes());
}

/// `PAYMENT` (§5.6), version 2. With `owed_numbers`, version 3, a number that others have overtaken is
/// taken too while it is owed.
// @spec NC-GYM-CARD-RULES-AUTH-049, NC-GYM-CARD-RULES-AUTH-050, NC-GYM-CARD-RULES-AUTH-051
// @spec NC-GYM-CARD-RULES-AUTH-053, NC-GYM-CARD-RULES-AUTH-054, NC-GYM-CARD-RULES-AUTH-055
// @spec NC-GYM-CARD-RULES-AUTH-056, NC-GYM-CARD-RULES-AUTH-057, NC-GYM-CARD-RULES-AUTH-073
// @spec NC-GYM-CARD-RULES-AUTH-074
// @spec NC-GYM-CARD-RULES-WIRE-104, NC-GYM-CARD-RULES-WIRE-126, NC-GYM-CARD-RULES-WIRE-138
// @spec NC-GYM-CARD-RULES-WIRE-148, NC-GYM-CARD-RULES-WIRE-149
fn payment(slot: &mut Slot, amount: u32, number: u16, owed_numbers: bool) {
    let next = u16::from_le_bytes(slot.read(38));
    let [a, b, c, d, e, f] = slot.read(32);
    let stored = u64::from_le_bytes([a, b, c, d, e, f, 0, 0]);
    // The sum of the window has all 48 bits at version 2, and the owed numbers the highest five of
    // them at version 3.
    let sum_bits = if owed_numbers { OWED_SHIFT } else { 48 };
    let window = stored & ((1 << sum_bits) - 1);
    let owed = Owed {
        next,
        bits: stored >> sum_bits,
    };

    let owed_after = if number >= next {
        // `number` is at most 65,534, so its successor fits the field.
        slot.write(38, number.wrapping_add(1).to_le_bytes());
        if owed_numbers {
            owed.after_passing_to(number)
        } else {
            0
        }
    } else if owed.contains(number) {
        owed.without(number)
    } else {
        return;
    };
    // The sum wraps at its own width and never reaches what stands above it.
    let sum = window.wrapping_add(u64::from(amount)) & ((1 << sum_bits) - 1);
    let [a, b, c, d, e, f, _, _] = (sum | owed_after << sum_bits).to_le_bytes();
    slot.write(32, [a, b, c, d, e, f]);
}

/// `payments_owed` starts at this bit of the six bytes at 32 of a LEDGER slot (§4.4).
const OWED_SHIFT: u32 = 43;
/// How many numbers below the highest one can be owed.
const REACH: u32 = 5;

/// `payments_owed` beside the `payment_next` it is read with: bit `k` stands for the number
/// `next - 2 - k` (§4.4).
struct Owed {
    next: u16,
    bits: u64,
}

impl Owed {
    /// The bit of `number`, for the five numbers that have one.
    fn bit(&self, number: u16) -> Option<u64> {
        let k = u32::from(self.next).checked_sub(2 + u32::from(number))?;
        (k < REACH).then(|| 1 << k)
    }

    fn contains(&self, number: u16) -> bool {
        self.bit(number).is_some_and(|bit| self.bits & bit != 0)
    }

    fn without(&self, number: u16) -> u64 {
        self.bits & !self.bit(number).unwrap_or(0)
    }

    /// The bits once `highest`, not below `next`, has been taken: of the numbers directly below it,
    /// those it passes over and those that are owed already.
    fn after_passing_to(&self, highest: u16) -> u64 {
        let after = Owed {
            next: highest.wrapping_add(1),
            bits: 0,
        };
        (1..=REACH as u16)
            .filter_map(|below| highest.checked_sub(below))
            .filter(|&number| number >= self.next || self.contains(number))
            .filter_map(|number| after.bit(number))
            .sum()
    }
}
