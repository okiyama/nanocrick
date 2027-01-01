// lane: proof-compare
//! The stream `calendar` (`proof-design.md` §9.3): every cycle day over a year's end, 29 February and four statements.
//! Its due days come from the table of month lengths in this file, and from neither program.

use super::{account_open, payment, slot_of, woven, EdgeStream, Leg, Outputs, Place, DAY_NS, SECOND_NS};

/// How an account of the stream pays; the account is `4 × (cycle day − 1)` plus the place in this list.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Payer {
    /// The minimum in the last window of the due day.
    OnTime,
    /// 1,000 a day earlier and 1,500 in the last window of the due day.
    InParts,
    /// The minimum in the first window after the due day.
    Late,
    /// 2,499 in the last window of the due day.
    Short,
}

/// The payers in the order of their accounts.
pub const PAYERS: [Payer; 4] = [Payer::OnTime, Payer::InParts, Payer::Late, Payer::Short];

const ACCOUNTS: u32 = 4 * 28;
/// 2027-12-01 as an epoch day.
const START_DAY: u32 = 21_153;
/// Days of December 2027 to March 2028.
const MONTHS: [u32; 4] = [31, 31, 29, 31];
const DAYS: u32 = 31 + 31 + 29 + 31;
const PERIOD_S: u32 = 43_200;

/// Every purchase, which makes every minimum 2,500 cents.
const PURCHASE: i64 = 100_000;

/// The epoch day of the day with this number in each month of the range.
fn in_each_month(number: u32) -> [u32; 4] {
    let mut first = START_DAY;
    MONTHS.map(|days| {
        let day = first + number - 1;
        first += days;
        day
    })
}

/// The due days of a cycle day that lie in the range, as epoch days, by statement. A cycle day of 1 to 5 is due on day
/// 24 to 28 of the same month, a later one on day 1 to 23 of the month after.
// @spec NC-GYM-CARD-PROOF-615
pub fn due_days(cycle_day: u32) -> Vec<u32> {
    if cycle_day <= 5 {
        in_each_month(cycle_day + 23).into()
    } else {
        in_each_month(cycle_day - 5)[1..].into()
    }
}

fn payer(account: u32) -> Payer {
    PAYERS[account as usize % 4]
}

/// The stream.
// @spec NC-GYM-CARD-PROOF-612, NC-GYM-CARD-PROOF-615
pub fn calendar() -> EdgeStream {
    let midnight = |day: u32| u64::from(day) * DAY_NS;
    let half = DAY_NS / 2;
    let hour = 3_600 * SECOND_NS;
    let start = midnight(START_DAY);
    let mut placed = vec![];
    for account in 0..ACCOUNTS {
        // One approval an account: WORLD, AUTH, LEDGER, four STATEMENT and one APPROVAL slot each.
        let (auth, ledger, approval) = (1 + account, 1 + ACCOUNTS + account, 1 + (2 + 4) * ACCOUNTS + account);
        let cycle_day = account / 4 + 1;
        placed.push((Place::Tick(start), account_open(1, start - hour, auth, 500_000, cycle_day as u8)));
        let leg = Leg {
            sequence_id: 2,
            timestamp_ns: start + 9 * hour,
            amount: PURCHASE,
            account_slot: auth,
            approval_slot: approval,
            merchant: 77,
            mcc: 5411,
            issuer: 1,
        };
        placed.extend([(Place::Tick(start + half), leg.auth_decide()), (Place::Tick(start + half), leg.auth_record())]);
        placed.push((Place::Tick(start + DAY_NS), Leg { sequence_id: 3, timestamp_ns: start + 15 * hour, ..leg }.clearing()));

        // The amount and the end of its window, for each due day.
        let mut number = 0;
        for due in due_days(cycle_day) {
            let end = midnight(due + 1);
            let paid: &[(i64, u64)] = match payer(account) {
                Payer::OnTime => &[(2_500, end)],
                Payer::InParts => &[(1_000, end - DAY_NS), (1_500, end)],
                Payer::Late => &[(2_500, end + half)],
                Payer::Short => &[(2_499, end)],
            };
            for &(amount, tick) in paid {
                placed.push((Place::Tick(tick), payment(4, tick - hour, ledger, auth, number, amount)));
                number += 1;
            }
        }
    }
    EdgeStream {
        accounts: ACCOUNTS,
        start_day: START_DAY,
        days: DAYS,
        approvals: 1,
        issuers: 1,
        rules_version: 2,
        late_fees: [0, 0],
        hold_days: 0,
        period_s: PERIOD_S,
        records: woven(START_DAY, DAYS, PERIOD_S, None, &placed),
    }
}

/// Where the marks in the tables of one program are not those the payments of the accounts call for: the first place
/// of each account, over all barriers.
// @spec NC-GYM-CARD-PROOF-613, NC-GYM-CARD-PROOF-614
pub fn mark_failures(program: &str, outputs: &Outputs) -> Vec<String> {
    let mut failures = vec![];
    for account in 0..ACCOUNTS {
        let cycle_day = account / 4 + 1;
        let (due, closing) = (due_days(cycle_day), in_each_month(cycle_day));
        let misses = matches!(payer(account), Payer::Late | Payer::Short);
        let wrong = (START_DAY..=START_DAY + DAYS).find_map(|today| {
            let epoch = u64::from(today - START_DAY + 1);
            let place = format!("{program}: account {account}, cycle day {cycle_day}, epoch {epoch}");
            let Some(table) = outputs.tables.get(&epoch) else { return Some(format!("{place}: no table of this barrier")) };
            let byte = |slot: u32, offset: usize| slot_of(table, slot).map(|bytes| bytes[offset]);
            // The barrier at 00:00 of a day comes after the step that closed the day before.
            let closed = |day: u32| day < today;
            let marked = |statement: usize| misses && due.get(statement).is_some_and(|&day| closed(day));
            // LEDGER.past_due is the mark of the last statement cut, STATEMENT.flags of one that of the statement before.
            let cut = closing.iter().filter(|&&day| closed(day)).count();
            let required = u8::from(cut > 0 && marked(cut - 1));
            let found = byte(1 + ACCOUNTS + account, 56);
            if found != Some(required) {
                return Some(format!("{place}, LEDGER past_due: required {required}, found {found:?}"));
            }
            (0..4).find_map(|statement| {
                let required = u8::from(statement > 0 && statement < cut && marked(statement - 1));
                let found = byte(1 + 2 * ACCOUNTS + 4 * account + statement as u32, 41);
                (found != Some(required)).then(|| format!("{place}, flags of statement {statement}: required {required}, found {found:?}"))
            })
        });
        failures.extend(wrong);
    }
    failures
}

/// The late fees of an account that pays late or short, by the statement whose due day it misses. The minimums are 2,500,
/// 3,500, 4,510 and 5,126, and the amounts of the late fee 3,000 and 4,100 (`proof-design.md` §9.4).
pub const FEES: [i64; 4] = [2_500, 3_500, 4_100, 4_100];

/// Where the late fees in the tables of one program are not those the payments of the accounts call for: the first place
/// of each account, over all barriers.
// @spec NC-GYM-CARD-PROOF-1078, NC-GYM-CARD-PROOF-1079
pub fn fee_failures(program: &str, outputs: &Outputs) -> Vec<String> {
    let mut failures = vec![];
    for account in 0..ACCOUNTS {
        let cycle_day = account / 4 + 1;
        let (due, closing) = (due_days(cycle_day), in_each_month(cycle_day));
        let misses = matches!(payer(account), Payer::Late | Payer::Short);
        let wrong = (START_DAY..=START_DAY + DAYS).find_map(|today| {
            let epoch = u64::from(today - START_DAY + 1);
            let place = format!("{program}: account {account}, cycle day {cycle_day}, epoch {epoch}");
            let Some(table) = outputs.tables.get(&epoch) else { return Some(format!("{place}: no table of this barrier")) };
            let read = |slot: u32, offset: usize| slot_of(table, slot).map(|bytes| i64::from(u16::from_le_bytes([bytes[offset], bytes[offset + 1]])));
            // What the due test of a statement has charged by this barrier.
            let charged = |statement: usize| if misses && due.get(statement).is_some_and(|&day| day < today) { FEES[statement] } else { 0 };
            // The fee for a statement stands in the ledger until the next one is cut, and then on that one.
            let cut = closing.iter().filter(|&&day| day < today).count();
            let required = if cut > 0 { charged(cut - 1) } else { 0 };
            let found = read(1 + ACCOUNTS + account, 58);
            if found != Some(required) {
                return Some(format!("{place}, LEDGER cycle_late_fee: required {required}, found {found:?}"));
            }
            (0..4).find_map(|statement| {
                let required = if statement > 0 && statement < cut { charged(statement - 1) } else { 0 };
                let found = read(1 + 2 * ACCOUNTS + 4 * account + statement as u32, 42);
                (found != Some(required)).then(|| format!("{place}, late_fee of statement {statement}: required {required}, found {found:?}"))
            })
        });
        failures.extend(wrong);
    }
    failures
}
