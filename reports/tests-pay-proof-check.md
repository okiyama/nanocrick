# Inspection of the failing tests: payments lane `proof-check` (rules version 2)

Worktree `~/projects/nanocrick-pay-proof-check`, working tree against `29dc0dd`. No file there was changed by me.
Files short: PAY = `src/proof/check/tests/payments.rs`, T = `src/proof/check/tests.rs`, CMD = `src/proof/check_cmd/tests.rs`,
INT = `tests/proof-check.rs` (all under `gym/card-year/`).

## Counts
- Requirement lines in scope: 35 (PROOF 174, 188, 201, 586-596, 643-645, 657-661; RULES-INV 002-004, 013, 019-021,
  030-035). Every one is cited by a test. None has only ignored tests.
- My runs: `--lib proof::`: check + check_cmd 62 pass, 28 fail; scan 23 pass. `--test proof-check`: 20 pass, 2 fail, 2 ignored.
  These are the author's numbers. Every failure is an assertion of the behaviour or the `todo!()` of `stream_notes`.
  No compile error. The stale-fingerprint directory was not removed before the runs (I only read there).
- **BLOCKING 2. NON-BLOCKING 9. Forks 1.**

## BLOCKING

**B1. `run --check-invariants` at version 2 can skip V22 in silence, and no test, ignored or not, covers that path.**
- PROOF-589: "when the invariant checker evaluates an image of a run directory, it shall evaluate the invariant V22".
  PROOF-188: "its output shall name that invariant as skipped".
- `src/proof/probe.rs:630` calls `check_image` without payments and returns `report.violations` alone; `skipped` is dropped.
  The command then prints `checked N of N epochs` and exits 0 although V22 was never evaluated.
- The design of the entry points (`payments` as a second argument of a second function, "to keep other lanes'
  `CheckInput` literals compiling") is what lets a caller forget without a compile error.
- `probe.rs` (`// lane: proof-kill`) belongs in this wave to `proof-suites`. Its dispatch does not mention V22,
  `check_stored` or `stream_notes`, and its worktree does not exist yet, so the order can still be added.
- What the tests do require elsewhere is right: `check_image`, and `check_stored(.., None)` through `judge`, must name V22 as
  skipped (PAY `one_version_2_table_is_enough...`, CMD `a_version_2_image_outside_a_run_directory...`).
- Smallest fix: (a) in the dispatch of `proof-suites`: `RunRecords::check` uses `stream_notes` and `check_stored`, with a test that
  a version-2 directory whose image has a wrong `payment_next` gives V22; or (b) `payments` becomes a field of `CheckInput`
  at the merge, so that every caller has to write `None` itself. (b) also covers `sim/judge.rs:57` and
  `tests/proof-evidence/mutants.rs:193`, which PROOF-641 (V1 to V23 evaluated on P6) needs.

**B2. RULES-INV-033, "or 0 when there is none": no test fails when an account without any payment in the stream is not judged.**
- In every violation test of V22 the account at fault has at least one note. A checker that groups the notes by account
  and loops over the groups, not over the `A` accounts, passes all tests. It is a natural way to write it. It calls sound
  a ledger that was credited with money no PAYMENT brought, and V2, V3 and V4 hold on such a table: only V22 sees it.
- Smallest fix, in PAY `v22_compares_the_ledger_with_the_payments_taken_before_the_barrier`:
  `v22(&t, &[])` = `[(l, "payment_next"), (l, "payments_window")]`, and for account 1, which has no note, `NEXT := 1` gives
  `(ledger(1), "payment_next")` and `WINDOW := 1` gives `(ledger(1), "payments_window")`.

## NON-BLOCKING (wrong checkers that pass every test; each fix is one row)

- **N1. V22, sum over the statements.** Only the payments of `statement(0,1)`, the last one, are ever changed. A checker that
  adds only the last cut statement passes. Add the row `(s0, PAYMENTS, 1)`; V2 and V3 have it.
- **N2. V20, "for each c with c + 1 < m".** Every table and every payment case has `C = 2`, so there is one pair, (0, 1). A
  checker that compares each mark with statement 0, or judges the first pair alone, passes. Needs one hand-made table with
  three cut statements (91 days), with a missed minimum between statements 1 and 2.
- **N3. V19, "each c".** Only `statement(0,1)` is ever wrong. A checker of the last statement only, or of account 0 only,
  passes. Add `(s0, MINIMUM, 2_499)` and one row for `statement(1,0)` (minimum 2,000).
- **N4. V21** is violated for account 0 only. Add one row for account 1.
- **N5. `every_scale_covers_golden_hostile_and_a_kill_run_over_hostile_short`** (changed). It was an exact list; it now drops every
  case whose name contains `payments`. An extra or killed `payments` case at scale `fast` is seen by no test
  (`every_scale_covers_payments_and_hostile_payments` counts only the two not killed). Compare the whole list with the five cases.
- **N6. The two failing suite tests cannot turn green in this lane.** Once `cases()` lists `payments` and `hostile-payments`,
  the suite runs `card-year run --fixture payments`, whose generator, operators and settlement are other lanes' stubs. Both tests
  then stop at `report.passed()` or at the counts, before their version-1 assertions (32 barriers of `golden`, V18 31 times, ...).
  At STOP 2 those guards are off. Expect them red until the merge, and re-run them there. The author did not say this.
- **N7. PROOF-589 at `check DIR`.** `check_dir` passes `payments: None` today. Only the ignored
  `check_judges_a_version_2_run_by_v19_to_v23...` fails if it stays so. Un-ignore it at the merge. The same holds for the suite:
  only the ignored `the_suite_invariants_evaluates_v19_to_v23_over_the_payment_fixtures` notices that V22 was not evaluated in
  `judge_images`. An invariant never evaluated has no entry and no floor, so the whole suite would pass.
- **N8. PROOF-660** rests on a word scan of `check.rs` and `check_cmd.rs`. A new file `check/<x>.rs`, which the dispatch allows,
  is not scanned. Let the test list every non-test file of the module.
- **N9. PROOF-590 list.** 36 bad records, one check at a time. Not tried: `record_flags` bits 2 to 7, `op_scratch` bytes 0 to 14,
  payload bytes between record bytes 70 and 127. A checker that looks at the first and last byte only passes. A loop over the bytes closes it.

## Fork
- **F1. Expected and found value of a V22 violation of the sum** (PROOF-187; design §8 fixes only the field, `payments_window`).
  Reading 1: found = `payments_window`, expected = taken − `cycle_payments` − statements. Reading 2: found = the sum of the three places,
  expected = the sum of the taken payments. No test asserts either, and the author reported no fork.

## Each invariant: what it relates, and what the tests hold
| | Hand-made sound table | Violations: exact place and field | Boundaries held |
|---|---|---|---|
| V2 | `paying` | `posted_balance` of the ledger, from both kinds of payments | uncut statement and `payments_window` do not count |
| V3 | `paying` | `new_balance` of the statement; `cycles_closed` 3 and 65,535 break V3 alone | both statements |
| V4 | `paying` | `posted_balance`, both accounts | - |
| V13 | `paying`, `irregular` | every byte of one slot of each kind, at both versions | - |
| V19 | `paying` | `minimum_due` | 15 balances with minimum ±1, `i64::MIN` to `i64::MAX` |
| V20 | `paying`, `marked` | `flags` of the later statement; `past_due` | `<` at the closing day and at `days_closed`; 2,499/2,500 and 1,999/2,000; exact only at `(due+1)` 00:00, not an hour later; values 2, 3, 0x80, 0x81 |
| V21 | `paying` | `payments_window` | first and sixth byte; `payment_next` excluded; clean false and unknown both skipped |
| V22 | `paying`, `Hand::new` | `payment_next`, `payments_window` | record 98 in, 100 out; number 65,534; window sum above 32 bits |
| V23 | `marked` | `past_due` | mark may appear; other `cycles_closed` is silent |

A 32-bit reading is caught: V21 by byte 37, V22 by the window 4,299,999,957, `cycle_payments` and `payments` by P14.

## Where expected values come from (check 11)
- The oracle supplies **input tables** (payment cases, 593, 594, 645, 661); every expected verdict is written in the test.
- PROOF-590: the oracle only confirms that each edited record is refused; the expected notes are written by hand.
- Every invariant has at least one hand-made sound table (above), so an invariant the oracle itself breaks would show as a violation.

## Version 1 (checks 9 and 10)
- Existing tests changed: three, none named in the dispatch or in `tests-affected.md`; PROOF-595 forces all three.
  Counts 3 to 5 and 2 to 4: smallest change, but see N6. The list of cases: not the smallest, see N5.
- `check_cmd/tests.rs::outside` got the new field `payments: None`: signature only.
- Version-1 side present: 592/INV-035 (also with payments handed over), 643 (exactly one V13 for each of the 7 bytes), 657 (existing
  `v13_reports_every_reserved_byte...` covers LEDGER 28-63 and STATEMENT 41-63 at `R = 1`), 658, 659, 589 (no notes at `R = 1`).
  V2 to V4 at `R = 1`: bytes 48 set to 1 must give V13 alone.
- `fixtures/golden/check.txt` is held by `tests/proof-matrix.rs::a_run_of_golden_and_the_reports_over_it_print_the_committed_texts`, not
  ignored. **Not run by me** (not a target of this lane). By reading it should pass now: `check_stored` only calls the unchanged
  `check_image`. The lane must run it for STOP 2.
- Passing already, with reason: V13 and V18 at version 2 (the skeleton's layout tables take the version), 594 (`compare` is complete),
  the version-1 guards. Accepted.

## Accepted PAYMENT (PROOF-589, 590)
Each host check and each application check has at least one failing record, with its CRC made valid again; each is followed by a good
payment with the same number, which must still be taken. Also: a payment after the first accepted END_OF_STREAM, one after a rejected
END_OF_STREAM (counts), a partial record, both ends of time, amount and number, order 5, 3, 4, 5. Good.

## Recomputed and right
- `paying`: 37,500 − 10,000 − 3,000 = 24,500 = 26,000 + 1,500 − 3,000; open_to_buy 50,000 − 24,500 − 4,000 = 21,500; minimums 2,500, 2,500, 2,000.
- Days: 21,207 = 24 Jan, 21,215 = 1 Feb, 21,229 = 15 Feb; `marked` settles at 21,230 = day 46, one day after the due day.
- All 15 minimums; 43 × 99,999,999 = 4,299,999,957; slot ids 3, 5, 6, 9 and `slot_count` 17 for A = 2, C = 2, N = 4; ledger slot 25 of `golden`.
- 593: after the move V2, V3, V4, V19, V20 and V22 hold (minimum stays 2,500, mark stays 1). 661: first lost epochs 34 and 24.

## Looked hardest at / not checked
Hardest: V20 row by row, V22, the callers of the checker, the PROOF-590 list. Not checked: `proof-matrix`; the ignored tests' bodies
beyond reading; whether the payment fixtures reach three statements in the suite (design §3 promises it, which would soften N2 after the merge).
