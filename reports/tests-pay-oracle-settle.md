# Inspection of the failing tests: lane `oracle-settle`, second wave (rules version 2)

Inspected in `~/projects/nanocrick-pay-oracle-settle`, uncommitted on 4bc120b:
`gym/card-year/oracle/src/settle/tests/payments.rs` (21 unit tests), the part "Rules version 2" of
`gym/card-year/oracle/tests/settle.rs` (3 stream tests), and the stub in `src/settle.rs`.

## Counts

| | |
|---|---|
| BLOCKING | **0** |
| NON-BLOCKING | 6 (N1 is worth fixing before the implementation) |
| Forks | 2, neither reachable by a stream |
| Lines in scope / cited / cited only by an ignored test | 37 / 37 / 0 (plus WIRE-125 and 137, both cited) |
| Unit tests now | 19 fail (18 on an assertion of the behaviour, 1 on `todo!()`), 2 pass (guards, see (f)) |
| Stream tests now | 1 fails on `todo!()`, 2 ignored: "needs lane oracle-intake" |
| Compile errors in this crate | 0 |
| Expected values found wrong | 0 |
| Deliberate defects tried / caught | 74 / 71 (the 3 that survive are one gap, N1) |

## Method

1. Read every test against its line and `rules-design.md` §4, §5.6, §6, §10.2 and `proof-design.md` §9.1.
2. Copied the crate to `~/projects/card-year-run/scratch/insp-pay-oracle-settle/crate` and wrote there my own
   settlement of version 2, `last_statement` and a minimal `PAYMENT` intake, from the rules text. All tests of the
   crate, the 2 ignored ones included, passed on it at the first run.
3. Built 74 single defects into that model, switched on one at a time, and ran the unit tests and the settlement
   stream tests on each. Results: `mutants.txt` in the same scratch folder.

Caveat: my model is one more reading of the same text, written after I had read the tests. It shows that the tests
can be met and agree with that reading, not that the text says what its authors meant.

## BLOCKING

None.

## NON-BLOCKING

**N1. No statement ever carries payments above 32 bits (STMT-036, STMT-037).** The largest `STATEMENT.payments` in
any test is 100,000. Three defects pass everything: writing only the low 4 bytes of `payments`; copying
`cycle_payments` through an `i32`; clearing only the low 4 bytes of `cycle_payments` at the close. A stream reaches
this: 43 greatest payments in one cycle, as in case P14 of `proof-design.md` §9.3.
Smallest fix, tried on my model (passes there, catches all three), in
`a_cycle_close_moves_the_payments_and_the_mark_to_the_statement_and_asks_for_a_minimum`:
`(CYCLE_PAYMENTS, 4_321)` becomes `(CYCLE_PAYMENTS, (1 << 33) + 4_321)`, and `(PAYMENTS, 4_400)` becomes
`(PAYMENTS, (1 << 33) + 4_400)`.

**N2. The cost bound of `last_statement` has no test, as the lane says.** `proof-design.md` §9.1: "its cost must not
grow with the number of slots". No requirement line states it, so this is a gap in the specs as much as in the
tests. An implementation that copies or scans the table passes. To be checked by reading the code.

**N3. SETTLE-065, 067 and 068 are really exercised only by the ignored stream test.** They speak of an accepted
`PAYMENT` record. The unit test `the_settlement_steps_of_the_payment_example_leave_the_stated_table` writes
`payments_window` 10,000 and `payment_next` 1 itself and then asserts them, and it stands in for the repeated
payment of 20:30 with nothing. `an_ignored_tick_credits_nothing_and_tests_nothing` cites SETTLE-065 but no record is
applied. The settlement half of the three lines is tested. The two `#[ignore]`s must go when `oracle-intake` lands;
they also wait for `plan.rs`, whose `derive` is a `todo!()` for `R = 2`.

**N4. The clause on late timestamps in STMT-042 has no test** ("also when the payment's timestamp lies after the end
of the closing day"). The twin clause in STMT-048 has one, ignored: the payment there is stamped 40 days into the
range. `apply_tick` never sees a payment's timestamp, so only intake could break it. A stream row that pays in the
window of a cycle close with a later stamp would cover it.

**N5. PROOF-601 is tested at version 1 only.** The signature takes `&self` and `Model` has no interior mutability,
so the risk is small.

**N6. Order of crediting against posting (SETTLE-009) cannot be tested and is not.** Both only add to
`posted_balance`, so no table shows which came first. The name `one_step_posts_then_credits_then_cuts_...` promises
more than the test can show; it does prove posting and credit before the close, and the close before open-to-buy.

## The six questions of the dispatch

**(a) Minimum payment.** Right, and not the trap described. Expected minimums besides 0 and 2,500 are 1, 2,499,
2,501, 3,000, 3,101, 8,999, 99,999,998 and 99,999,999. Each of these defects is caught: no percentage branch, no cap
at the balance, no cap at `MAX_AMOUNT`, rounding up, rounding to nearest, `b / 100` or `b` cut to 32 bits, a minimum
on a credit balance, a minimum on the balance before payments. 249,999 is not in a test; 2,501, 30,000 and 250,000
stand on the same branch.

**(b) Due test.** Exactly the minimum, one cent less, one cent more, split between earlier steps and this one: all in
`the_step_that_closes_the_due_day_marks_...`. Which step tests: 12 rows in
`only_a_step_that_closes_the_due_day_makes_the_due_test`. Paid one step late: `a_mark_stays_until_...`, and STMT-051's
test.
- Order on a day that is both: `the_due_test_of_a_day_comes_before_the_cycle_close_of_the_same_day` fails when it is
  reversed, and so does `a_step_of_version_2_changes_no_byte_outside_...`.
- All due tests first and then all closes, over several days, is caught by
  `a_step_that_closes_several_days_makes_each_due_test_and_each_close_in_the_order_of_the_days` alone.
- A late payment that clears the mark, and a missed amount added to the next minimum, are both caught.

**(c) Credit.** Reading the window as 4 or 8 bytes, or with a sign, is caught; so is clearing `payment_next` with it.
Also caught: crediting only open accounts, only accounts that owe or only after a first statement; capping the credit
at what is owed; capping open-to-buy at the limit; crediting after the close or after the due test; not emptying the
window (credited twice); crediting or testing on an ignored TICK.

**(d) Effects written by hand.** They match §4.4, §4.5 and §5.6: `payments_window` 6 bytes at 32, `payment_next` 2 at
38, `cycle_payments` 8 at 48, `past_due` 1 at 56; `flags` 1 at 41, `minimum_due` 4 at 44, `payments` 8 at 48; all
little-endian, and the helper refuses a value that does not fit. `pay` adds 1 to `payment_next`, which is what intake
writes when numbers run without a gap, as they do in every use. The `AUTH_RECORD` and `CLEARING` legs written by hand
leave out merchant, category code and seconds, which settlement never reads. The stream tests' `PAYMENT` has slot 3,
kind 5, `account_slot` at record byte 64 and `payment_number` at 68, as §3.2 says.

**(e) Version 1.** Yes. `at_version_1_a_step_neither_reads_nor_writes_a_field_of_version_2` compares the whole table,
with work for every rule of version 2 waiting in it. At version 1 it catches the credit, the minimum, the due test,
the flags, the copy of payments and the clearing of either field. For the due test it is the only test that does, so
it must not be weakened. The existing version 1 tests catch most of the others too.
`without_payments_the_two_versions_differ_in_...` requires that all three new fields were in use, so it is not empty.

**(f) Tests that pass today.** `an_ignored_tick_credits_nothing_and_tests_nothing` and the version 1 test under (e).
Both are real guards: each is the only test that catches at least one defect (credit or due test on an ignored TICK;
due test at version 1).

## Forks (reported, not chosen; no stream reaches either)

**F1. `last_statement` when `cycles_closed` is above `C` (PROOF-598, 599).** Reading 1: the statement of cycle
`C − 1`, the last one that exists. Reading 2: `None`, as the due test treats such an account (STMT-052). No test
decides, as the lane says. Whatever is chosen, code that indexes with `cycles_closed − 1` unchecked would return
another account's statement or panic.

**F2. `past_due` other than 0 or 1 at a close (STMT-040).** The line says 1 when it is 1 "and otherwise" 0; copying
the byte would write 2 for 2. WIRE-140 excludes the value, and no test tries it.

## Recomputed and found right

- With a separate script: every pair in the table of minimums, and 3,000, 3,101 and 8,999.
- With a separate calendar: 21,184 = 1 January 2028, 21,207 = 24 January, 21,215 = 1 February, 21,216, 21,238 = 24
  February; the due dates 19 February (cycle day 24), 23 February and 23 April (28), 24 March and 24 April (1),
  5 April (10).
- By hand: the ten rows of the credit test; the wrap at the ends of `i64`; the step of 2 February (30,000 − 1,000 +
  8,000 − 40,000 = −3,000, payments 41,000, open-to-buy 53,000); the series 300 / 1,200 / 4,800; the marks for all 28
  cycle days, by daily steps and by one long step; approval at exactly 45,000 in the stream test of STMT-051.
- Every cited id exists. No floating point, wall clock, hash map, real name or measured number. No test depends on
  order, files, clock or network. `rustfmt --check` is clean on both files.

## Where I looked hardest, and what I did not check

Hardest: the order of due test and close, version 1, the widths of the fields, `last_statement` at its bounds.
Not checked: `PAYMENT` acceptance and intake (`oracle-intake`), the crate `nc-gym-card`, the cases P0 to P21 of
`proof-design.md` §9.3 as such, and the unchanged version 1 tests beyond running them.
