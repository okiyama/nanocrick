// lane: proof-compare
//! The stream `calendar` (`proof-design.md` §9.3): every cycle day over a year's end, 29 February and four statements.
//! Its due days come from the table of month lengths in this file, and from neither program.

use super::{EdgeStream, Outputs};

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

/// The due days of a cycle day that lie in the range, as epoch days.
pub fn due_days(cycle_day: u32) -> Vec<u32> {
    todo!("the due days of the cycle day {cycle_day}")
}

/// The stream.
pub fn calendar() -> EdgeStream {
    todo!("2027-12-01 to 2028-03-31")
}

/// Where the marks in the tables of one program are not those the payments of the accounts call for.
pub fn mark_failures(program: &str, outputs: &Outputs) -> Vec<String> {
    todo!("{program}: judge the marks of {} barriers", outputs.tables.len())
}
