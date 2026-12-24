# Inspection of the failing tests: lane `proof-check`

## Counts
- 63 tests: 51 in the library (40 checker + 8 `judge` + 1 source scan + 2 ignored), 12 in `tests/proof-check.rs` (all ignored).
- Now: 48 fail, all on `todo!()`; 1 passes; 14 ignored, each naming what it waits for; no compile error.
- Requirement lines in scope: 58 (33 PROOF, 25 INV). Lines with no test: 0. Lines whose only test is ignored: PROOF-190 to 196, 198, 199, 203.
- BLOCKING 1. NON-BLOCKING 13. Forks 3 (new ones; the four accepted readings are not repeated).

## How the tables were checked
I wrote a checker from `rules-design.md` §2, §4, §7 and `rules-specs.md` alone, in a scratch copy of the tree, and ran the lane's
own tests against it. **All 49 non-ignored tests pass: every "holds" table holds, every "broken" table is reported at the slot and
field the test names.** I then switched off or bent one clause at a time (88 variants). A checker that always answers "no violation" fails 34 tests,
among them every test of V1 to V18 and INV-029. The clause variants that survive are findings N1 to N5.
The copy included `oracle/`, `src/ops/` and `src/settle/` because the crate does not compile without them; I opened none of them.

## BLOCKING

**B1. `the_suite_invariants_holds_at_every_barrier_of_its_streams` (PROOF-197, PROOF-200): V14 to V18 and INV-029 may never be evaluated.**
Requirement: "it shall evaluate the invariants at every barrier of `golden` and `hostile`". The test asks for counts of V1 to V13 only,
each `>= 32`. Wrong implementations that pass:
- a suite that passes `clean: None`, `egress: None`, `previous: None`: V14 to V18 are skipped at every barrier of every stream, and the suite is green;
- a suite that never evaluates INV-029 or the three well-formed checks (`recon_breaks`, `ticks_ignored`, `approval_flags`);
- a suite that evaluates `golden` alone: its 32 barriers already meet the bound, and `hostile` and the kill run may contribute nothing.
No floor catches it: `FLOORS` in `scale.rs` is empty, and the floor of an unconditional assertion is the number of cases, 3.
This is the trap of design §1.3 ("a check that is made only when some other condition holds and so is never made").
Smallest fix, in the same test:
- V1 to V13, V17, INV-029: `evaluated` equals the total number of barriers of the three streams (or at least is well above 32, with a count per stream);
- V14, V15, V16: `evaluated >= 32` (every barrier of `golden` is clean); V18: `>= 31`;
- `recon_breaks`, `ticks_ignored`, `approval_flags`: `>= 32`.

## NON-BLOCKING

Clauses a wrong checker can miss (each confirmed: the variant passes all 49 tests)
- **N1. V5 beyond the first uncut statement** (INV-005, "each `c` with `cycles_closed <= c < C`"). Every table has `C <= 2`, and no change
  touches a statement with `c > cycles_closed`. A checker that looks only at `c = cycles_closed` passes, and it is silent: with `C = 12` a stray
  statement is never seen. Fix: a table with `cycles_closed = 0`, `C = 2` and one byte set in `statement(a, 1)`, only that slot expected.
- **N2. V17 and an approved request that is still PENDING** (INV-017). Legal and expected in `hostile`: decided `APPROVED`, its `AUTH_RECORD`
  missing, window closed: `legs 0, state 0, response 1`, one egress record. No table has it; a checker that counts only approvals with `state != PENDING`
  passes. Fix: give one approval of `irregular` that row and an egress record. The likewise legal row `state 2, response 1, flags 1` (decision after the clearing) is missing too.
- **N3. V8 with `hold = 0` and `request_amount = 0` in state OPEN** (INV-008, "non-zero if and only if `state` is 1"). A checker that only compares
  `hold` with `request_amount` passes. Fix: request 6 of account 0 with `legs 1, state 1, response 1`, all amounts 0; expect `hold`.
- **N4. V6 stricter than its text.** INV-006 asks `due_day >= cut_day + 21` and the right day of the month, not the earliest such day. A checker that
  also refuses a due day one month later passes. Fix: `statement(0, 0).due_day = 21,238` gives no V6 violation (or see fork F3).
- **N5. Overflow with a valid `cycles_closed`** ("accepts any slot bytes"). All four fills of `a_table_of_arbitrary_bytes_...` give
  `cycles_closed > C`, so a checker that then skips the statements never computes `cut_day + 21` or `previous_balance + purchases` on extreme values.
  With `cycles_closed = 1`, `cut_day = u32::MAX` or `previous_balance = i64::MAX` it may panic in a debug build. Fix: fill, then set `cycles_closed` to 1.

Output and files
- **N6. The printed slot cannot be missed** (PROOF-187). In `a_violation_is_a_failed_check_...` the slot is 3, and the line must contain "3", which
  "34" and "37500" already do. A line without the slot passes (confirmed). The struct test covers `Violation.slot`, not the output. Fix: violate at a slot whose
  digits occur nowhere else, for example an APPROVAL slot such as 12, and match whole words.
- **N7. An egress file shorter than the image's offset** (PROOF-184). `check_inputs` does not look at sinks, so a truncated `egress.bin` reaches the
  checker. No test says whether that is a V17 violation, an error or a panic. My own checker panics there and passes everything.
- **N8. V18 from the other savepoint file** (PROOF-185, "kept in `images/` or held by the other savepoint file"). `judge` is given `others` by hand, and
  every run directory in the integration tests keeps all images. A `check` that reads only `images/` passes. Fix: one run without `--keep-images`,
  then `check DIR` must not name V18 as skipped.
- **N9. No violation on real files for V14 to V18.** Only V12 is broken on disk. Fix: in a finished run, exchange two `approval_slot`s or cut a record in
  `egress.bin`, and expect exit 1 with V17.
- **N10. First violating epoch** (PROOF-193). `text.contains("epoch 3")` is also met by a line such as "resumed at epoch 3" or by a list of all
  violations. Match the line that names the first violating epoch.
- **N11. Kill run count** (PROOF-196). `checked_line` takes the first line starting with `checked`. The kill run also makes an uninterrupted reference run
  with 9 of 9 epochs; if that line is printed first, or its count is used, the test passes though the lives' counts are never joined.
  PROOF-190 "read back from disk" has no test that tells it from checking the live table.

Annotations and independence
- **N12.** `a_well_formed_stream_allows_...` cites INV-022 to INV-024. Those lines are about what the card year does on a class of streams; the test
  shows that the checker reports a changed field in a hand-built table. The suite test (B1) is what would exercise them, for well-formed streams; it does not cite them.
  Two tests have no `@spec`: `the_table_of_a_run_that_has_applied_nothing_...`, which alone covers `p = START_NS` in INV-012 as a holding table and should
  cite it, and `a_table_of_arbitrary_bytes_...`.
- **N13.** `the_checker_names_neither_the_oracle_...` (PROOF-179) passes today. That is right for a source scan, but it reads two named files and would
  miss a new file in `src/proof/check/` and an import written `use crate::{ops, settle}`. `the_larger_scales_add_...` is ignored for `proof-matrix`, but uses only
  `world::MUTATION_KINDS`, a finished constant; if `cases` uses that constant too, it needs no other lane.

"Breaks exactly one": most changes necessarily break others as well, and the tests do not say so
- The tests filter by the invariant under test, so a checker that reports extra invariants for a broken table passes. Complete sets, from my checker:
  - V2 is never broken alone: `posted_balance` breaks V2, V4, V14; `APPROVAL.posted` breaks V2, V9 (and V16 when set to 0).
  - V1 is never broken alone: `confirmed_holds` breaks V1, V14; `hold` breaks V1, V8.
  - INV-029 is never broken alone at a clean barrier (V15 too); at the others it is.
  - V3 to V12 and V14 to V17 each have at least one change that breaks them alone (for V4 `cycle_purchases`, for V9 `clearing_amount`, for V17 `response` 1 to 2). I did not list the complete sets for V13 and V18.
- No assertion is wrong because of this. Asserting the complete set for one change per invariant would close it cheaply.

## Forks (both readings; not chosen)
- **F1. A decision log entry past the last request** (INV-017). At a barrier that is not clean, entry `i` with `window_base + i >= N` is `APPROVED`.
  Read literally, the formula `approval(a, n)` gives the first approval of the *next account*, which may well have its own egress record, so a comparison of sets
  is silent. The line's last words ("the number of egress records equals the number of such approvals") make it a violation. No test has such an entry; both variants pass.
- **F2. The three well-formed checks on a stream that is not well formed** (PROOF-186, PROOF-188). The first test requires `skipped` to be exactly V14 to V18,
  so they are neither evaluated nor skipped. Other reading: they "could not be evaluated" and must be named as skipped.
- **F3. V6 and the earliest due day.** §6.4 defines `due_day` as the *earliest* fitting day; V6 and INV-006 ask only for a fitting one. The checker follows INV-006,
  so a due date a month too late passes every invariant and only `compare` finds it.

## Recomputed and found right
- `irregular`: ids and `slot_count` 25; sums 37,500 and 4,000, 2,000 and 0; statement chains 0 / 30,000 / 36,000 and 0 / 2,000; open-to-buy 8,500 and 8,000;
  793 windows, 33 days; egress of 4 records; V1 to V18 and INV-029 all hold. `mid_window`, `earlier`, `worked_example` (all values of §10), and the never-opened account with
  open-to-buy −500 hold as well.
- Dates: 21,184 = 1 Jan 2028; 21,207 = 24 Jan; 21,211 = 28 Jan; 21,215 = 1 Feb; 21,229 = 15 Feb; 21,238 = 24 Feb; 21,176 = 24 Dec 2027. Both sides of `e` at cycle days 5 and 6.
- Slot offsets against WIRE-102 to 106; reserved bytes of all five kinds, byte by byte; all 25 state pairs of V18.
- Clean barriers: both range ends, one nanosecond outside, repeated and earlier TICKs, a TICK outside the range before one inside, rejected TICKs and CHECKPOINTs,
  records after END_OF_STREAM. Dropping the host checks, the range, the "later than" rule or the END_OF_STREAM stop each fails a test.
- `golden` has 32 barriers; `7 of 9 epochs` in the restored run; profile `0x8020`; exit codes 64, 65, 66 and their code names.
- House rules: no float, clock or hash container in the three files; scratch only under `CARGO_TARGET_TMPDIR`, one directory per test.

## Where I looked hardest, and what I did not check
- Hardest: V1, V2, V4, V14 (conservation), V17, and the rule for clean barriers.
- Not checked: the 14 ignored tests were read and never run, so their expectations about real runs (that `short` holds a decline for funds, that the engine accepts the hand-made
  `resumed` directory) rest on the design text. A partial last record in `clean_barriers` has no test; I did not pursue it because `check_inputs` compares the length first.
