# Test inspection: payments lane `proof-compare` (rules version 2)

Worktree `~/projects/nanocrick-pay-proof-compare`, working tree against `29dc0dd`. P = `src/proof/compare/payments/tests.rs`,
C = `src/proof/compare/tests.rs`, M = `src/proof/predict/tests.rs`, B = `tests/proof-compare.rs` (all below `gym/card-year/`).

## Counts

- Requirement lines in scope: 21 (206, 211, 216, 566, 602, 603, 604, 606 to 616, 649, 650, 662). All are cited by a test.
- BLOCKING 2. NON-BLOCKING 10. Forks 2 (both small).
- Payment cases recomputed: 22 of 22, 62 stated values and 22 egress counts. Disagreements among mine, the design and the tests: **0**.
- Runs, one per target: lib 78 passed, 57 failed, 5 ignored; binary 22 passed, 1 failed, 41 ignored. As the author reported.
  In the output I read, the lib failures are `todo!()` panics; the binary failure is exit 64 "no case P1-at-version-1". No compile error.
- Existing tests changed, weakened, ignored or deleted: none. The diff of tracked files is 345 insertions and 0 deletions.

## BLOCKING

**B1. Nothing fails when the cases do not run the program a user runs, or are not stopped by the stopping life. PROOF-607, PROOF-611.**
"run every payment case and every rejected case ... through `card-year run`"; "also run its stream with
`card-year life --stop-at-epoch 25` ... and then with `card-year run`".
- The lib tests of the attack use `Twin`, which puts the oracle in the place of the pipeline (P, `impl Programs for Twin`).
- The tests of B call `compare::oracle(&SuiteContext { binary: EXE, .. })` inside the test process and look only at
  `report.passed()` and the counts (1, 0).
- `CardYear`, the one implementation that has to start processes, has no test of its own.
- Wrong implementations that pass every test, the ignored ones included:
  `CardYear::pipeline` through `run_in_memory`/`assemble`, as `run_case` in `compare.rs` does today for the version-1 cases;
  `CardYear::stopped` that makes one uninterrupted run and returns its end; one that stops the process by a signal.
- So the answer to the dispatch's question "do the tests of the binary do that?" is: they would exercise it if it is written so,
  but they do not require it.
- Smallest fix, one test in B that waits for no other lane, since `CardYear`, `payment_cases` and `at_version` are public:
  a small script that appends its arguments to a log and then executes `EXE`, given as `CardYear { binary: script, .. }`.
  Call `pipeline("P0", &p0.at_version(1))` and require a `run` line and no `life`. Call `stopped("P0", &p0.at_version(1), 25)` and
  require exactly `life ... --stop-at-epoch 25` without `--raw`, then `run`, and exit 0 of both. With `binary: "no-such-binary"`
  both must return an error.

**B2. Nothing fails when the invariants are never checked. PROOF-662.**
"it shall require that the invariant checker reports no violation at any barrier of the run".
- `a_violated_invariant_fails_a_payment_case` (P) injects a text into `Ran::violations`, so the judge is tested.
- Where `violations` comes from is not. `CardYear::pipeline` returning `violations: vec![]` passes every test of P and B.
- Smallest fix: in the test of B1 require that the log shows the check (the flag `--check-invariants`, or a `card-year check` over
  the directory), and let the script end that command with a violation once: `Ran::violations` must then not be empty.

## The payment cases, recomputed

Method: by hand from `rules-design.md` §5.6, §6.1 to §6.5 and §10.2, then with a small model of those sections that I wrote for this
purpose outside the repository. Neither the oracle nor the pipeline was read for it or run on the cases.

Working common to all: 1 January is epoch day 21,184 and epoch 1, so 25 January is epoch 25, 2 February 33, 3 February 34,
25 February 56. Statement 0 closes on 21,184 and is cut on 21,185; `e` = 1 + 23 = 24; the first 24th on or after 21,206 is 21,207
(24 January), closed by the TICK of 25 January 00:00. Minimum of 30,000: max(2,500, 300) = 2,500. Statement 1 closes on 21,215, is
cut on 21,216 (2 February) and is due on 21,238 (24 February), closed at epoch 56.
Slots at `A = 2, C = 2, N = 4`: AUTH 1, LEDGER 3 and 4, STATEMENT 5 and 6, first approval 9.

"=" means that the design's table and the value typed in the test both equal mine.

| Case | Field (epoch) | Mine | Design | Test |
|---|---|---|---|---|
| P0 | `past_due` (25); `PAST_DUE`, `minimum_due` on statement 1 (33); `past_due` (33) | 1; 1, 2,500; 0 | = | = |
| P1 | `past_due`, `cycle_payments` (25); mark on statement 1 (33) | 0, 2,500; 0 | = | = |
| P2 | `past_due`, `payments_window`, `payment_next`, `cycle_payments` (25) | 1, 2,500, 1, 0 | = | = |
| P2 | `past_due`, `cycle_payments` (26) | 1, 2,500 | = | = |
| P2 | statement 1 `payments`, `new_balance`, mark (33) | 2,500, 27,500, 1 | = | = |
| P3 | `past_due` (25): 2,499 < 2,500 | 1 | = | = |
| P4 | `past_due` (25): 1,250 + 1,250 | 0 | = | = |
| P5 | as P1 | 0, 2,500; 0 | = | = |
| P6 | statement 1 `payments`, `new_balance`, mark; `cycle_payments` (33) | 2,500, 27,500, 1; 0 | = | = |
| P7 | statement 1 `payments`, `new_balance`, mark (33); `cycle_payments` (34) | 0, 30,000, 1; 2,500 | = | = |
| P8 | `past_due` (26): the step closes 21,207 and 21,208 after crediting 2,500 | 0 | = | = |
| P9 | `posted_balance`, `open_to_buy` (11) | −10,000, 60,000 | = | = |
| P9 | statement 1 `new_balance`, `minimum_due` (33); `past_due` (56) | −10,000, 0; 0 | = | = |
| P10 | `cycle_payments`, `payment_next` (12) | 2,500, 1 | = | = |
| P11 | `cycle_payments`, `payment_next` (11) | 2,500, 6 | = | = |
| P12 | `cycle_payments`, `payment_next` (11) | 2,500, 65,535 | = | = |
| P13 | slot 4 `posted_balance`, `cycle_payments` (11) | −1,000, 1,000 | = | = |
| P14 | `cycle_payments`, `posted_balance`, `payment_next` (11): 43 × 99,999,999 | 4,299,999,957, −4,299,969,957, 43 | = | = |
| P15 | statement 0 `new_balance`, `minimum_due` (2); `past_due` (25) | 250,100, 2,501; 0 | = | = |
| P16 | `past_due` (25): 2,500 < 2,501 | 1 | = | = |
| P17 | statement 0 `new_balance`, `minimum_due` (2); `past_due` (25) | 1,000, 1,000; 0 | = | = |
| P18 | `past_due` (25): 999 < 1,000 | 1 | = | = |
| P19 | slot 11 `response`, `open_to_buy` (12): 50,000 + 10,000 − 55,000 | 1, 5,000 | = | = |
| P20 | `cycle_payments`, `payment_next` (11) | 2, 2 | = | = |
| P21 | `payments_window`, `payment_next`, `cycle_payments` (12); `cycle_payments` (13) | 2,500, 1, 0; 2,500 | = | = |
| all | egress records; dead letters | 1, P19 2; 0 | = | = |

Also recomputed and right:
- 2^32 < 43 × 99,999,999, and 42 payments stay below it, so P14 needs its 43rd.
- From epoch 26 to 61 my tables of P1 and P2 are equal but for the mark; at 25 they differ (PROOF-650).
- `calendar`: due days per cycle day (4 for 1 to 5, 3 for 6 to 28), marks 0/0/4 or 3/4 or 3, every minimum 2,500, 112 egress records,
  123 epochs, the constants 21,153 / +31 / +31 / +29, epochs 56 to 63 for the mark of 24 January, and all six planted damages do
  change a sound table.
- The CRC of the known payment of rules §3.6: 0x97B2CDEF.

## The streams as the tests require them

- P1: stamp 24 January 23:30, next control record the TICK of 25 January 00:00. P2: same stamp, next control record the CHECKPOINT of
  25 January, so behind the TICK. P5: stamp 25 January 00:30, before that TICK. P8: stamp 25 January 12:00, next control record the TICK of
  26 January 00:00; the 24 TICKs from 25 January 00:00 to 23:00 are missing and the CHECKPOINTs stay. P21: stamp 11 January 12:00, next
  control record the CHECKPOINT of 12 January; the TICKs from 10 January 01:00 to 12 January 00:00 are missing. All as §9.3 says.
- Each payment's 128 bytes are rebuilt in the test but for `sequence_id`, which no rule reads: slot, account slot, number, amount,
  layout, CRC. P13 has slot 4 with account slot 2. The CRC function is the oracle's; it gives the known answer (oracle test, and mine).
- P20: the stamps are `OPEN_NS` and `END_NS − 1`. P10: the second and third record are byte for byte the first.
- TICKs (1,441, less those left out), CHECKPOINTs (61, ids 1 to 61) and END_OF_STREAM last are pinned.

## The rejected cases

Fourteen records plus P1 at `R = 1`; the byte changes of the test agree with the list of §9.3. If the record were taken it would set
`payment_next` to 2 and shut out P1's own payment 0, so taking it is always visible.

| Record | Checks of §3.4 that fail |
|---|---|
| number 65,535; `account_slot` 2 | 9 alone |
| `domain_id` 5 with 3; `domain_id` 2 with 0 | 4 alone |
| byte 70; byte 127 | 10 alone |
| amount 0, −1, 100,000,000; `secondary_value` 1 | 5 alone |
| `OPEN_NS − 1`; `END_NS` | 2 alone |
| CRC flag and CRC cleared | 1 alone (host check 1 is passed) |
| `domain_id` 1 | **4 and 9**: 1 + 2 is not 1 either. This is the design's own case; the rows above isolate both checks, so nothing is lost |

Reason 11 and operator index 0 are asserted from the bytes 45 to 47 of the dead letter.

## NON-BLOCKING

1. **PROOF-650, "each by itself" is not required of the attack.** `a_mark_that_influences_anything_else_...` damages the pipeline
   only; an attack that never looks at the oracle's two tables passes. The oracle itself is held by
   `from_26_january_on_p1_and_p2_differ_in_the_mark_alone`. Fix: a second damage through `Twin::oracle`. The one damage stands at
   epoch 50, so an attack that begins at 30 passes as well; put it at 26.
2. **PROOF-649 inside the attack.** `version_difference` is well tested, but no test fails when `attack` never calls it: the assertion
   `VERSIONS` is counted twice whether or not the oracle's half is in it. Fix: a damage of the oracle's half that must fail `VERSIONS`.
3. **PROOF-604, 606: the suite may not use the list.** The tests call `payment_fixture_cases` directly. A suite that asks for it at `fast`
   only passes. Fix: one test, ignored for the generator lanes, of `--scale release --case hostile-payments-payment_flood`.
4. **P8 cannot fail for a program that makes no due test in a step that closes several days:** its only value is `past_due` 0, which is
   also what no test gives. In no other payment case does such a step close a due day (that of P21 closes 10 and 11 January). This is a gap of §9.3, not of the test. Fix in the
   design: a twin of P8 that pays 2,499 and must hold `past_due` 1 at epoch 26.
5. **P9, P13, P19 (and the first record of P10): the window is not pinned.** `OnDay(10)` checks the stamp and that a TICK follows, any TICK. A
   payment stamped 10 January but standing in an earlier window passes the stream test, and the stated values too. Fix: include
   them in the check for the TICK counts 217 to 240.
6. **The purchases are compared by time, category, slot and amount only.** The comment on `purchases` promises the approval slot,
   which is not in the tuple. Also unpinned: `issuer`, `account_slot`, the opening's `cycle_day`, and the side of a TICK on which
   these records stand. The stated values catch most slips, not all. Fix: add payload bytes 0 to 8 and 14 to 16, and the next TICK.
7. **Shared directories (check 6).** `failures("P2", ..)` runs in two tests and `failures("calendar", ..)` in two; each removes and
   makes `one-P2` or `one-calendar` while the other may be using it. Fix: put the test's name into the path.
8. **The six-byte field.** `payments_window` at both versions is tested only in an ignored test (lane wire). Its version-1 half needs no
   other lane, and the existing `a_change_of_any_one_byte_of_any_slot_kind_...` covers it at version 1 through `fields(kind, 1)`.
   Nothing is missing once lane wire lands; the ignore has to go then.
9. **PROOF-602 is a search for a word in four named files.** It fails if the word appears there, and `calendar.rs` has the same
   search. A new file of the module would not be searched. `PaymentModel` has no such method, which is the stronger guard.
10. **The rejected record is pinned to 09:30,** where §9.3 says "on 10 January". Harmless, but the design does not say it.

## The ruled count: 5 cases of the suite at `fast`

With everything wired in, the count is 5 + 2 + 41 = **48** (22 payment cases, 15 rejected, `calendar`, `golden-versions`, `P0-versions`,
`P1-and-P2`).
- **Would the test still fail if a version-1 case were dropped? Yes, if the new count is the literal 48** (47 is not 48). No, if it is
  computed from the lists (`cases(..).len() + ..`), and no if one case is dropped and another added.
- `every_scale_compares_every_barrier_of_the_five_streams_of_the_fast_tier` (C) holds the five names and stays as it is, but it
  tests `cases()`, not that the suite uses it. A line in the binary's test that looks for the notes of all five names would.
- The test is not ignored today. Once the new cases are wired in it needs all the other lanes, so it will be red in this worktree. It
  must not be ignored for that: it is the test that runs the five version-1 cases together.

## The rest of the lane

- **`compare.txt`.** Held by `a_run_of_golden_and_the_reports_over_it_print_the_committed_texts` in `tests/proof-matrix.rs`
  (PROOF-637, 638), byte for byte, not ignored, and in **neither** of this lane's two targets: the author has to run it before the commit. The
  text is that of a pass, so it says nothing about field names; those are held at version 1 by the tests of PROOF-226 and 657 in C.
- **Names (PROOF-226, 657).** Both versions are asserted for each byte tried, with literal names and ranges, which I checked
  against rules §4.4 and §4.5. Bytes 28, 40, 57, 63 of LEDGER and 42, 56, 63 of STATEMENT stay reserved at both.
- **Rules version from the manifest (206, 211, 216).** M checks the parameters at 1 and 2; the test over a manifest of version 2 is
  ignored for lanes world-params and wire. PROOF-211 is tested on P1 at both versions; the oracle crate's own tests cite 206 and 211 too.
- **PROOF-566 as reworded.** Held by the new test with a dead-lettered PAYMENT to slots 3 and 4, and by the existing tests (cited as 228) of a
  control record with `domain_id` 0, one with `domain_id` 1 and a data record to slot 0.
- **"Never seen red": can each fail?** 206/216: yes, when the version is a constant or two fields are exchanged. 566: yes, when the
  list is limited to known kinds or leaves out dead letters. 602: yes, on the word. Field names: yes, when `byte_name` is given a fixed
  version. All four are sound as regression tests.
- **Both sides of the switch.** 603 to 606: `cases()` is untouched and its tests stay. 607 to 610: `P1-at-version-1`. 616, 649: both by
  nature. No line lacks its version-1 side.
- **Lines whose real run is only in ignored tests:** the pipeline's half of 603, 607 to 614, 616, 650, 662. Each names the lanes it waits
  for. `P1-at-version-1` alone runs the pipeline in this lane.

## Forks

1. **P10, "the same record again ... and again a day later".** (a) The identical bytes, so the third stands in a window of 11 January
   with a stamp of 10 January. (b) The same payment number and amount with a stamp of 11 January. The test requires (a). The stated
   values are the same.
2. **PROOF-662, "at any barrier of the run".** (a) The uninterrupted run. (b) Also the stopped and finished run of PROOF-611. The seam gives
   violations for the first only, so the tests exclude (b) silently.

## Where I looked hardest, and what I did not check

Hardest: the 22 cases and their streams; which wrong `CardYear` would pass; the damages in the tests of the judges.
Not checked: whether the oracle gives the stated values (not run on the cases, as told); the 41 ignored tests beyond reading;
`tests/proof-matrix.rs` was read and not run; whether the manifest writer of the world leaf accepts these streams; the time the 41 cases
take at `fast`.
