# Inspection B: lane a6-oracle, failing tests for rules version 3 (tests 92e0816)

**Counts.** 0 blocking, 6 non-blocking, 2 forks. New tests: 38 (11 in `src/settle/tests/late_fee.rs`,
27 in `tests/late_fee.rs`). 35 fail, 3 pass, 0 ignored, no compile error. Lines in scope: 74, of which 70
are cited by a test and 4 bind a program that shows statements, not the oracle (STMT-063, 064, 075, 101).

HEAD moved to dcaee54 while I worked (the ruled 3 -> 4 change in `src/state_tests.rs` and
`tests/payments.rs`, one line each). I did not establish which of the two commits my run compiled. The
late fee test files are the same in both.

## Blocking
None.

## Non-blocking
1. **Three new tests pass before the implementation.**
   - `a_step_without_a_failed_test_leaves_a_fee_that_is_there_and_charges_none` (SETTLE-073): passes because
     nothing charges yet. It is a real guard: it kills "clear the fee on a test that holds" and "test a
     day that was closed before".
   - `at_versions_1_and_2_the_two_amounts_change_nothing_whatever_they_hold` (WIRE-144, 147): passes because
     the amounts are not read yet. It is a guard against reading or range-checking them at R <= 2.
   - `the_pseudo_random_generator_gives_the_published_values`: a complete helper. It has no `@spec`, rightly.
2. **Refusals before the right reason.** The 23 tests in `tests/late_fee.rs` that build a version 3 model
   stop at "rules_version is 3, neither 1 nor 2". That is right for now, but it shows nothing yet about
   the assertions behind it. The 10 failing unit tests do stop on the behaviour itself.
3. **WIRE-145, count.** `while_every_minimum_is_met...` counts fees in a copy of the stream without
   payments, not due tests with a minimum above 0 in the obedient run itself. The table test beside it does
   count those (`met >= 1_000`, minimum always >= 1). Smallest fix, if wanted: count due days reached
   with `minimum_due > 0` in the obedient run.
4. **WIRE-141/142 with both amounts out of range at once** is not tried at version 3.
   Smallest fix: one more case that expects both names, or at least a refusal.
5. **`the_minimum_payment_adds...`, row `i64::MIN`:** lies outside the range of WIRE-023 and needs wrapping
   arithmetic for `open_to_buy` (`0 - i64::MIN`). The version 2 tests already have such a row and pass, so
   nothing new is asked; STMT-059/060 just do not say it.
6. **Expected values that lean on version 2.** `on_pseudo_random_tables...` takes "was the minimum missed"
   from the version 2 run of the code under test. A due test wrong in both versions passes there. The
   hand-written cases (`a_fee_is_due_when...`, F6, F8, F9) catch it.

## Forks
1. **R = 4 with fee amounts above 65,535.** `at_version_3_every_other_parameter...` wants a refusal that names
   `rules_version` alone. WIRE-141/142 say "where R is 3 or higher", so a refusal that also names the
   amounts is defensible. Both readings refuse the run.
2. **Bytes 58-59 of LEDGER at R = 2 when they are not zero** (hand-built table only). The test wants them left
   as found at a cycle close. WIRE-147 says "zero at all times", so clearing them is defensible too. No
   stream produces the case.

## Wrong fees I tried against the tests, and what stops each (by reading, not by mutation)
| Wrong implementation | Stopped by |
|---|---|
| fee charged at the close, not at the due test | F0 view 25 Jan; `a_fee_stays...` hour 576 |
| look back over five or seven statements | table cases "six/seven cycles ago"; F2, F3 |
| look back over marks, not fees | "marks without a fee"; F14, F20 |
| look back not bounded at 0, or reaching index v at v = C | F16; case "seven cycles ago, later" (account 2 has fees) |
| look back stops at the year's end | F11 |
| only first, uncapped, or low-byte fees count | F2 (S8), F15, "a fee of 256 cents" |
| cap from the unpaid part | F6; `a_fee_is_due_when...` |
| cap from the new balance, or none | "a minimum below the first/repeat amount"; F4 |
| cap cut to 16 bits | "a minimum of 65,536 and more" |
| a fee of 0 counted as earlier | F14, F20 |
| fee added before the division, or after the floor of 2,500 | STMT-060 rows 603,000 and 5,000 |
| fee in the minimum of two statements | F17, F20 (S2), `a_step_that_closes_three_cycles...` |
| fee cleared at the end of the step, not at each close | F17 |
| all due tests before all closes | F18 |
| open-to-buy not lowered | `check` after every TICK; `finish` in the table tests |
| account not open, or without a record in the window, skipped | account 1 in `a_fee_is_due_when...`; F0 |
| payment after the test waives the fee | F9 at 01:00; `a_fee_stays...` |
| fee counted as a purchase | table cases with `cycle_purchases` 70, count 2 |

## The random comparisons
Both prove by a count that fees were due. WIRE-146: a third run with 3,000/4,100 on the same stream must
charge in at least 200 settlements. WIRE-145: the same stream without its payments must do so, no `past_due`
is seen after any TICK and no statement carries the mark. The table test needs 1,000 tables with a due test
that held and 1,000 with a fee charged. These counts are not reached yet, so I cannot say that they hold; by
my estimate of the generators they do (about 1,290 expected against the 1,000 for missed minimums).

## Recomputed and found right
- Minimums, with my own formula: all 20 rows of the minimum payment test, versions 3 and 2, by script, and
  those of F0 to F6, F11, F13, F15, F16, F20 and the three-close step.
- Days: F10 (both years), F18, F19, the payment days of F2 and F3, first and last day of the four random
  ranges, first due day and the 16/15 fee counts of the 28 cycle days.
- Balances: `a_fee_stays...` hour by hour, the three-close step (597,001), F13, F15.
- Expected numbers are written out and agree with §10.3 and the lines; I found none computed with the code
  under test, except the mark in non-blocking 6 and the version 2 side of the comparisons.
- Account 1 of F16 is routed to issuer 2, as STMT-096 says. The SplitMix64 values are the published ones.

## House rules
No floating point, clock, hash map or brand name in the two new files. No dependence on order, files or
network seen.

## Hardest looked at, and not checked
Hardest: the look back, the cap, the order of test and close, the random comparisons.
Not checked: that the slot numbers in `a_payment_is_judged...` match the lines it cites (outside the scope);
`cycles_closed` above `C`, which no late fee test tries and SETTLE-069 excludes; the implementation in
`src/` beyond grep hits; clippy; mutations (no file may be changed).
