// lane: proof-barriers
//! The payment situations, on slots written by hand at the offsets of `rules-design.md` §4.

use super::super::situations::{epoch_of, situations, wanted, Situation};
use super::*;
use crate::wire::{RunConstants, RunParams};
use Situation::*;

/// Two accounts, January and February 2028: WORLD 0, AUTH 1 and 2, LEDGER 3 and 4, STATEMENT 5, 6 and 7, 8.
fn constants() -> RunConstants {
    RunConstants::new(&RunParams { accounts: 2, start_day: START, days: 60, approvals: 4, issuers: 4, rules_version: 2, run_tag: 1 }).unwrap()
}
const START: u32 = 21_184;

/// A field: slot, offset, bytes.
type Field = (usize, usize, Vec<u8>);

fn posted(account: usize, cents: i64) -> Field {
    (3 + account, 0, cents.to_le_bytes().into())
}
fn cycles_closed(account: usize, n: u16) -> Field {
    (3 + account, 24, n.to_le_bytes().into())
}
fn waiting(account: usize, cents: u64) -> Field {
    (3 + account, 32, cents.to_le_bytes()[..6].into())
}
fn payment_next(account: usize, n: u16) -> Field {
    (3 + account, 38, n.to_le_bytes().into())
}
fn past_due(account: usize) -> Field {
    (3 + account, 56, vec![1])
}
fn days_closed(n: u32) -> Field {
    (0, 20, n.to_le_bytes().into())
}
/// A cut statement: its due day counted from the first day of the run, and its minimum.
fn statement(account: usize, cycle: usize, due: u32, minimum: u32) -> Vec<Field> {
    let slot = 5 + 2 * account + cycle;
    vec![(slot, 32, (START + due).to_le_bytes().into()), (slot, 40, vec![1]), (slot, 44, minimum.to_le_bytes().into())]
}

fn slots(fields: &[Vec<Field>]) -> Vec<u8> {
    let mut slots = vec![0; 64 * constants().slot_count() as usize];
    for (slot, offset, bytes) in fields.iter().flatten() {
        slots[64 * slot + offset..][..bytes.len()].copy_from_slice(bytes);
    }
    slots
}

fn found(before: &[Vec<Field>], after: &[Vec<Field>]) -> Vec<Situation> {
    situations(&slots(before), &slots(after), &constants()).into_iter().collect()
}

// @spec NC-GYM-CARD-PROOF-890
#[test]
fn an_uncredited_payment_is_one_that_waits_in_the_window_of_any_account() {
    assert_eq!(found(&[], &[vec![waiting(1, 1)]]), [UncreditedPayment]);
    assert_eq!(found(&[], &[vec![waiting(0, 1 << 47)]]), [UncreditedPayment]);
    assert_eq!(found(&[], &[vec![waiting(0, (1 << 48) - 1)]]), [UncreditedPayment]);
    // The number of the next payment stands in the same eight bytes and is no payment.
    assert_eq!(found(&[], &[vec![payment_next(0, 7)]]), []);
    // The image before does not matter, and it may be missing: the first epoch has none.
    assert_eq!(found(&[vec![waiting(0, 5)]], &[]), []);
    assert_eq!(situations(&[], &slots(&[vec![waiting(0, 5)]]), &constants()).into_iter().collect::<Vec<_>>(), [UncreditedPayment]);
}

// @spec NC-GYM-CARD-PROOF-890
#[test]
fn a_failed_due_test_is_a_mark_that_was_not_there_before() {
    let cut = || vec![vec![cycles_closed(0, 1), days_closed(24)], statement(0, 0, 23, 2_500)];
    let marked = || [cut(), vec![vec![past_due(0)]]].concat();
    assert_eq!(found(&[vec![cycles_closed(0, 1), days_closed(23)]], &marked()), [FailedDueTest]);
    assert_eq!(found(&marked(), &marked()), []);
    // The mark of one account does not hide the mark that another one gets.
    assert_eq!(found(&marked(), &[marked(), vec![vec![past_due(1)]]].concat()), [FailedDueTest]);
}

// @spec NC-GYM-CARD-PROOF-890
#[test]
fn a_passed_due_test_is_a_due_day_closed_since_the_image_before_with_a_minimum_and_without_a_mark() {
    let at = |closed: u32, minimum| [vec![vec![cycles_closed(1, 1), days_closed(closed)]], vec![statement(1, 0, 23, minimum)]].concat();
    // Due day 23 is closed when 24 days are.
    assert_eq!(found(&at(23, 2_500), &at(24, 2_500)), [PassedDueTest]);
    assert_eq!(found(&at(20, 2_500), &at(30, 2_500)), [PassedDueTest]);
    assert_eq!(found(&at(22, 2_500), &at(23, 2_500)), []);
    assert_eq!(found(&at(24, 2_500), &at(25, 2_500)), []);
    // Nobody who owes nothing passes anything.
    assert_eq!(found(&at(23, 0), &at(24, 0)), []);
    assert_eq!(found(&at(23, 2_500), &[at(24, 2_500), vec![vec![past_due(1)]]].concat()), [FailedDueTest]);
    // A statement cut since the image before took the place of the one that was due.
    let next = [vec![vec![cycles_closed(1, 2), days_closed(24)]], vec![statement(1, 0, 23, 2_500), statement(1, 1, 52, 2_500)]].concat();
    assert_eq!(found(&at(23, 2_500), &next), []);
}

// @spec NC-GYM-CARD-PROOF-890
#[test]
fn a_percentage_minimum_is_one_above_2500_on_a_statement_cut_since_the_image_before() {
    let cut = |minimum| [vec![vec![cycles_closed(0, 1)]], vec![statement(0, 0, 23, minimum)]].concat();
    assert_eq!(found(&[], &cut(2_501)), [PercentageMinimum]);
    assert_eq!(found(&[], &cut(2_500)), []);
    assert_eq!(found(&cut(2_501), &cut(2_501)), []);
}

// @spec NC-GYM-CARD-PROOF-890
#[test]
fn into_credit_is_a_balance_that_falls_below_0_since_the_image_before() {
    assert_eq!(found(&[vec![posted(1, 5)]], &[vec![posted(1, -1)]]), [IntoCredit]);
    assert_eq!(found(&[], &[vec![posted(0, -1)]]), [IntoCredit]);
    assert_eq!(found(&[vec![posted(0, i64::MAX)]], &[vec![posted(0, i64::MIN)]]), [IntoCredit]);
    assert_eq!(found(&[vec![posted(0, i64::MIN)]], &[vec![posted(0, i64::MAX)]]), []);
    assert_eq!(found(&[vec![posted(0, 5)]], &[vec![posted(0, 0)]]), []);
    assert_eq!(found(&[vec![posted(0, -5)]], &[vec![posted(0, -9)]]), []);
}

// @spec NC-GYM-CARD-PROOF-890, NC-GYM-CARD-PROOF-891
#[test]
fn the_epoch_of_a_situation_is_the_last_one_above_2_that_has_a_later_epoch() {
    let of = |having: &[u64], epochs| epoch_of(&having.iter().copied().collect(), epochs);
    assert_eq!(of(&[1, 4, 7, 9], 9), Some(7));
    assert_eq!(of(&[3], 4), Some(3));
    assert_eq!(of(&[3], 3), None);
    assert_eq!(of(&[1, 2, 9], 9), None);
    assert_eq!(of(&[], 9), None);
}

// @spec NC-GYM-CARD-PROOF-890, NC-GYM-CARD-PROOF-891
#[test]
fn the_situations_of_each_stream_are_those_of_the_table_in_the_design() {
    let table = |scale| wanted(scale).iter().map(|(s, w)| (*s, w.iter().copied().collect())).collect::<BTreeMap<&str, BTreeSet<Situation>>>();
    let set = |of: &[Situation]| of.iter().copied().collect::<BTreeSet<_>>();
    let fast = BTreeMap::from([
        ("P2", set(&[UncreditedPayment])),
        ("P21", set(&[UncreditedPayment])),
        ("calendar", set(&[FailedDueTest, PassedDueTest])),
        ("payments", set(&[PercentageMinimum])),
        ("hostile-payments", set(&[IntoCredit])),
    ]);
    let more = BTreeMap::from([
        ("P2", set(&[UncreditedPayment, FailedDueTest])),
        ("P21", set(&[UncreditedPayment, FailedDueTest, PassedDueTest])),
        ("calendar", set(&[FailedDueTest, PassedDueTest])),
        ("payments", set(&[FailedDueTest, PassedDueTest, PercentageMinimum, IntoCredit])),
        ("hostile-payments", set(&[FailedDueTest, PassedDueTest, PercentageMinimum, IntoCredit])),
    ]);
    assert_eq!(table(Scale::Fast), fast);
    assert_eq!((table(Scale::Release), table(Scale::Long)), (more.clone(), more));
}
