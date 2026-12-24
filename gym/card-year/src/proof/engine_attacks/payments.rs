// lane: proof-attacks
//! The streams of the attacks on a table with payments (`proof-design.md` §10.1), made from the payment cases of §9.3
//! as `attack oracle` makes them: edits of an empty stream with the counts of the file.

use super::super::compare::payments::{payment_cases, EdgeStream};
use super::super::ProofError;
use crate::wire::record::{payment, reseal};
use crate::wire::{PaymentPayload, RecordKind, DAY_NS, SECOND_NS};
use nanocrick::abi::status;
use nanocrick::WireRecord;

const HOUR_NS: u64 = 3_600 * SECOND_NS;

/// The stream of a payment case.
pub fn of_case(id: &str) -> Result<EdgeStream, ProofError> {
    let found = payment_cases().into_iter().find(|case| case.id == id);
    Ok(found.ok_or_else(|| ProofError::new(70, format!("no payment case is named {id:?}")))?.stream)
}

/// Whether the record is a PAYMENT.
pub fn is_payment(record: &WireRecord) -> bool {
    RecordKind::from_code(record.category_code, 2) == Some(RecordKind::Payment)
}

/// The position of the first record for which `wanted` holds.
fn position(records: &[WireRecord], what: &str, wanted: impl Fn(&WireRecord) -> bool) -> Result<usize, ProofError> {
    records.iter().position(wanted).ok_or_else(|| ProofError::new(70, format!("the stream of a payment case has no {what}")))
}

/// The position of the first PAYMENT.
pub fn first_payment(records: &[WireRecord]) -> Result<usize, ProofError> {
    position(records, "PAYMENT", is_payment)
}

/// A payment like the first of the stream, with number 1, in the window that ends with the TICK of `ns` and directly
/// before that TICK.
fn add_second(stream: &mut EdgeStream, ns: u64, amount: i64) -> Result<(), ProofError> {
    let mut first = stream.records[first_payment(&stream.records)?];
    let account_slot = PaymentPayload(&mut first.payload).account_slot();
    let at = position(&stream.records, "TICK of that instant", |r| r.status_flag == status::TICK && r.timestamp_ns == ns)?;
    stream.records.insert(at, payment(first.sequence_id, ns.wrapping_sub(HOUR_NS / 2), first.domain_id, account_slot, 1, amount));
    Ok(())
}

/// The stream of `n1-payment`: payment case P2 with a payment of 1,000, number 1, in the window that ends
/// 2028-01-26T12:00Z.
pub fn waiting() -> Result<EdgeStream, ProofError> {
    let mut stream = of_case("P2")?;
    let noon = u64::from(stream.start_day).wrapping_add(25).wrapping_mul(DAY_NS).wrapping_add(HOUR_NS.wrapping_mul(12));
    add_second(&mut stream, noon, 1_000)?;
    Ok(stream)
}

/// The second stream of `n1-payment`: [`waiting`] with payments of 1,000 and 500.
pub fn other_amounts() -> Result<EdgeStream, ProofError> {
    let mut stream = waiting()?;
    for (record, amount) in stream.records.iter_mut().filter(|r| is_payment(r)).zip([1_000, 500]) {
        record.primary_value = amount;
        reseal(record);
    }
    Ok(stream)
}

/// The stream of `n4-payment`: payment case P13 with its payment first and the account opened after the first CHECKPOINT.
pub fn paid_first() -> Result<EdgeStream, ProofError> {
    let mut stream = of_case("P13")?;
    let records = &mut stream.records;
    let opened = records.remove(position(records, "ACCOUNT_OPEN", |r| RecordKind::from_code(r.category_code, 2) == Some(RecordKind::AccountOpen))?);
    let first = position(records, "CHECKPOINT", |r| r.status_flag == status::CHECKPOINT)?;
    records.insert(first.wrapping_add(1), opened);
    let paid = records.remove(first_payment(records)?);
    records.insert(0, paid);
    Ok(stream)
}

/// The stream of `n8-payment`: payment case P1 with a payment of 2,500, number 1, in the last window, and without the
/// final CHECKPOINT.
pub fn uncovered() -> Result<EdgeStream, ProofError> {
    let mut stream = of_case("P1")?;
    let end = u64::from(stream.start_day).wrapping_add(u64::from(stream.days)).wrapping_mul(DAY_NS);
    add_second(&mut stream, end, 2_500)?;
    let last = position(&stream.records, "final CHECKPOINT", |r| r.status_flag == status::CHECKPOINT && r.timestamp_ns == end)?;
    stream.records.remove(last);
    Ok(stream)
}
