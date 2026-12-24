# Inspection B: lane sim-v2, tests 256921d on documents 01b7cab

Short ids mean `NC-GYM-CARD-PROOF-...`. Tests are in `gym/card-year/tests/proof-sim/{payments,twice}.rs`.
**Counts:** 5 blocking, 8 non-blocking, 1 fork. All 20 + 5 ids and the four reworded ones are cited by a test; 776 (also reworded, outside the dispatch's list) has none for its new clause. No test is marked ignored.

## Blocking

**B1. No test shows that either suite uses the new verdict functions (876, 877, 878, 879, 848, 885, 886, 1121, 1122, 1123; long: 772, 887).**
The tests call `stream_gaps`, `floor_gaps`, `kind_gaps`, `row_gaps`, `version_trace_gaps`, `found_gaps`, `loss_gaps`, `first_gaps`, `recovery_gap` and `plan_gaps(planned(..))` directly. The lines say "then the suite shall fail"; §6.7 says the subject goes "to the suite or to the function that decides its verdict".
Wrong implementation that passes: all these functions are right, and `sim()`, `power()` and `suite_failures` never call them. The report tests see only a passing suite and its notes. D3 to D7, D12, D13, D15 and D16 are then caught by nothing. The same holds for `in_partitions` and `planned_in_partitions`: `sweep` and `power()` need not use them, and no test runs `long`.
Fix: hand each defect to the verdict function that the suite itself calls, as `power.rs` line 706 does for `suite_failures`; for `long`, one function that lists the cases of a scale and is what the suite runs.

**B2. What fills the counts of 878 and 879 is neither named nor tested.**
`kind_gaps` gets a finished `InCommits` map, `row_gaps` a finished set of rows. No function from case results to these exists in the stubs, and no test looks at the numbers.
Wrong implementations that pass: `row_gaps(&FlipRow::ALL.into())`; a map filled from the planned cases; one that counts traceless tears or faults that did not land. The report test only looks for a line with the kind's name and the fault's name; "0" would do for it.
Fix: a function from results and commit kinds to the map and to the set, tested with a landed fault inside, one outside, one not landed, and a traceless tear.

**B3. 877: the required kinds of most streams are not pinned.**
`the_streams_and_kinds_each_scale_requires_are_written_out` checks kinds only for `short`, `short-payments` and `dense-hostile` in `sim`, and in `power` only who has second cuts. `a_suite_that_lacks_a_stream_or_a_landed_fault...` builds its complete run from `required` itself, so it iterates over whatever is there.
Wrong implementation that passes: `kinds: vec![]` for `hostile-payments`, `payments`, `hostile-short`, `golden`, `hostile`; `power` without "power cut" for any stream. The kinds of 872 and 873 are then demanded by nothing. The rules version of `hostile-payments` and `payments` is not checked either.
Fix: assert the full table (stream, version, kinds) for both suites and all scales.

**B4. 1123: the most likely shortened recovery is not tried.**
The line asks for "the `sync_data` after a header write in place". `commit_in_place` has two `sync_data` calls (`savepoint.rs` 1037 and 1040), the first before the header write. `a_recovery_whose_noted_calls_end_before_its_commit_closes...` removes one call, adds a push, or keeps three calls.
Wrong implementation that passes: "the last call is a `sync_data` or `sync_dir`". A recovery noted up to the first `sync_data` then counts as whole, and the header write is never cut: the defect of finding B4 of the first inspection.
Fix: also truncate each in-place recovery just after its first commit `sync_data` and require a gap; try every proper prefix that contains a storage call of the commit.

**B5. 776, reworded: "counted for the streams of rules version 1 and of rules version 2 apart" has no test.**
The tests that cite 776 are the old ones. `PowerOutcome` has no rules version and `suite_failures` takes none; `suite_failures`' test uses outcomes without one. The present sum over all streams passes everything.
Fix: a rules version in the outcome, and the existing "without" loop run for each version with the other one complete. Without it a model that loses nothing over `short-payments` is not noticed by the sweep.

## Answers to the dispatch

**The 16 subjects of §6.7**
| Row | Caught by the check it names? |
|---|---|
| D1, D2 | Yes, run for real in both suites. An uncredited 2,500 that is lost changes balance and export. See N1 for D1's bytes |
| D3 to D7, D16 | By the function, yes; by the suite, not shown (B1). D5 only for pinned kinds (B3), D6 and D7 not from real results (B2) |
| D8 | Yes. V18, V23 and V22 match the skip lists of `check.rs`. The suites' own path is tried with the barrier notes cleared |
| D9 | Yes. After the commit closes and with nothing kept, the image counts a dead letter the DLQ lacks; the third run cannot finish. Epoch 2 of `short-payments` has one (count 0 to 1), the middle one too (2 to 3) |
| D10 | Yes, also when the run then refuses: `judge_survivor` fails when the source was never positioned |
| D11 | Yes |
| D12 | Cases and first cuts yes; the shortened recovery only in part (B4); wiring B1 |
| D13 | By the function, from hand-made outcomes; wiring B1 |
| D14 | Yes, run for real; 8 gaps is right (4 losses, 2 versions) |
| D15 | By the function; wiring B1 |

**Could a suite whose faults never touch a page with a payment field pass the whole set? For `power` and flips, nothing prevents it; for tears, one test does.**
- Tears: `both_slot_writes_..._show_a_tear_at_half_their_length` takes the suite's own cases and shows both. But at half length pages 1 and 2 (the payments) are always new together; none is torn within or between them.
- 878 counts by commit, not by page. A cut after `exists` or after the closing `sync_data`, where nothing is at stake, is enough for `power`; a torn trailer or header is enough for `sim`.
- A lost-write model that keeps pages 1 and 2 at once passes: 776 and 1121 ask for any lost content. No test asks for a cut that kept page 1 and lost page 2, 10, 14 or 19, though §6.6 claims that `power` can do this.
- Flips: 879 asks for the row only. A flip in header, padding or trailer meets it; no slot flip is shown to hit a LEDGER slot.
Smallest fix: one test over the sweep's outcomes at the commit of position 5 that finds a cut with page 1 new and page 10 old, and one the other way round; or say in §13.2 that this is not counted.

**Counts from what ran instead of from the plan?** `floors` returns a static table: not from the run. `required` is compared with the planning lists, but its independence from them is by comment only. `planned` (885) is by its nature the sum over the recoveries that ran; it is safe only with 1122 and 1123 wired and whole (B1, B4). B2 is the open case.

**Second-cut tests against a correct engine** (by reading; they stop at the stubs): I found none that a correct engine cannot meet. Checked: the `commits` helper against creation and in-place commits and the start of a run; `within..=within + 1`; the nine values of `allowed` against 883; the three partitions; the recovery after the last commit; tail, egress and dead letter at stake at both epochs of `short-payments`. That `hostile-short` has a dead letter before epoch 2 I took from the design. A damaged image at `fast` rests on one seeded subset per call: very likely, not certain.

## The first inspection's seven
1. **Closed in the documents** (1120, §6.7); in the tests only in part (B1 to B4).
2. **Closed**: 845 is for single cuts, 1124 gives the partitions of a run cut twice, and a test checks them.
3. **Closed**: 1121 and D14; the first cuts at epoch 2 bring a dead letter into the recovery.
4. **Closed in the documents** (1122, 1123); the test of 1123 is too weak (B4).
5. **Closed in the text** (877 lists the kinds, tears of 847 excepted); the test pins half of them (B3).
6. **Closed**: 878 and `kind_gaps` hold crash and tear apart.
7. **Closed for tears** (six pages; both halves tested); for single lost pages claimed but not shown (above).

## Non-blocking
- **N1. D1's bytes.** §6.7 says "32 to 39 and 48 to 56". As 32 to 37 is six bytes, the ranges are inclusive, so byte 56 (`past_due`) belongs to D1. `without_payments` clears 48 to 55 and leaves 56. Clear 56 or write "48 to 55".
- **N2. 889 "or a stall"**: no test takes a stall through `judge_evaluated`. The same for `run_twice`: a second-cut runner that skips it passes.
- **N3. 876**: a table of ones passes. The line allows it, but then "once less than its floor" says little. Assert at `fast` that each floor is near the count of a whole run.
- **N4. 875**: the test of the reports looks for words only; `the_counts_of_the_two_rules_versions_are_printed_apart` does check numbers, but on made results.
- **N5. 870**: that all four accounts have cycle day 1 and a limit of 50,000, the declined 25,000 and the refusals' reason and account are not asserted; only the count of dead letters is.
- **N6. 874**: the sweep test does not assert how many cases ran; add `plan_gaps`.
- **N7. 1122**: the gap is looked up by the call number as text (`contains("4")` also matches 41). Compare ids.
- **N8.** In `a_recovery_runs_from_...` the variable `valid` counts invalid files.

## Fork
- **F1 (878, `power`).** `commit_of_call` starts at the first storage call, the code comment says so; §6.4 begins "the calls of a commit" with the `sync` of egress before it, and 881 uses that. Under the first reading a cut after the two sink syncs is in no commit, under the second it counts. 878 says only "a call inside a commit".

## Recomputed and right
2028-01-01 is day 21,184 and the 60th day 21,243; 1,281 slots, LEDGER from 65, STATEMENT from 129, 21 pages; the pages 0, 1, 2, 10, 14, 19 (slots 641, 897, 1,265 for the approvals); two slot writes of 11 and 10 pages (a TICK marks the whole table dirty) and what each half leaves; DLQ counts 0, 1, 2, 2, 3; balances and windows of accounts 0 and 63 at positions 4 to 8; the kinds of the nine commits.

## Run
@@RUN@@

## Not checked
The older tests of the target; the fixtures' contents; run time; the scales `release` and `long`; whether the V-numbers of the rules leaf are complete.
