// lane: proof-attacks
//! The attacks on a table with payments (`proof-design.md` §10.1): their streams, and the cases that no row for a
//! table of rules version 1 has.

use super::super::compare::payments::EdgeStream;

/// The stream of `n1-payment`: payment case P2 with a payment of 1,000, number 1, in the window that ends
/// 2028-01-26T12:00Z.
pub fn waiting() -> EdgeStream {
    todo!()
}

/// The second stream of `n1-payment`: [`waiting`] with payments of 1,000 and 500.
pub fn other_amounts() -> EdgeStream {
    todo!()
}

/// The stream of `n4-payment`: payment case P13 with its payment first and the account opened after the first CHECKPOINT.
pub fn paid_first() -> EdgeStream {
    todo!()
}

/// The stream of `n8-payment`: payment case P1 with a payment of 2,500, number 1, in the last window, and without the
/// final CHECKPOINT.
pub fn uncovered() -> EdgeStream {
    todo!()
}
