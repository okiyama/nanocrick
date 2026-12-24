# Inspection of the failing tests: lane `proof-compare`

Judged against `proof-specs.md` "Comparison with the oracle", `proof-design.md` §2 and §9, `rules-design.md` §2 to §4 and §6.1, and the six rulings in the dispatch.
Holes are found by reading: I name an implementation that would pass, but I did not write and run one.

## Counts
- Tests: 64. Runnable 44 (`compare` 37, `predict` 4, `compare_cmd` 3); ignored 20 (4 + 1 + 0 + 15 in `tests/proof-compare.rs`).
- Runnable tests that fail now: 44 of 44, on a `todo!()` of this lane (`compare_core`, `Comparison::passed`, `cases`, `predict`, `command_end`). Compile errors: 0. Tests that already pass: 0.
- Requirement lines in scope: 30. Cited by a test: 30. Cited only by ignored tests: 3 (216, 222, 475).
- BLOCKING 3, NON-BLOCKING 14, forks 5.

## BLOCKING

**B1. Ruling 2, sink half: no test. PROOF-471, PROOF-474.**
Test: `an_epoch_the_run_did_not_commit_is_named_and_the_others_are_still_compared`.
Ruling: "the other epochs **and the sinks** are still compared; any difference gives exit 1". The test checks `compared`, `not_committed` and `difference == None`, never `sinks_whole`. `a_difference_is_found_although_another_requested_epoch_was_not_committed` damages a slot only. Every sink test on a run that stopped early requests `Ids([1])`, so nothing requested is missing there.
Wrong implementation that passes: skip the sinks whenever `not_committed` is not empty. A run with damaged committed egress then ends with 2 ("not checked") instead of 1.
Smallest fix: in the first test assert `c.sinks_whole == Some(false)` for `All` and for `Last`. In the second add, for each sink, `uncommit(7)`, one flipped byte in a record below the offset of epoch 3, selections `All` and `Last`, and require that sink difference. Also add `uncommit(3)` with 7 committed: the sinks are then compared whole.

**B2. Ruling 6: exit 2 for a run without a barrier is not tied to what the comparison returns. PROOF-224, design §2.**
Tests: `a_pass_ends_clean_and_a_comparison_of_nothing_does_not`, `a_comparison_that_had_nothing_to_compare_does_not_pass`.
`command_end` is tried only on `Comparison::default()`, where `sinks_whole` is `None`. The barrier-free test looks only at `passed()`, and it leaves `sinks_whole` open. No integration test covers the case.
Wrong implementation that passes: `compare_core` returns `compared: []`, `sinks_whole: Some(true)` for a stream without a barrier, and `command_end` reports "nothing compared" only when `sinks_whole` is `None`. The command then exits 0 having compared no table.
Smallest fix: in the `command_end` test loop over `compared: []` with `sinks_whole` `None`, `Some(false)` and `Some(true)`, and over `compared: [1]` with `None`; require `failed` empty and `unavailable` not empty each time. Better still, also feed `command_end` the results of the barrier-free streams.

**B3. A test asserts exit 1 where ruling 5 says refusal. PROOF-218, PROOF-536.**
Test: `an_image_with_fewer_or_more_slots_than_the_model_does_not_pass` requires `Some(Difference::BadImage { epoch_id: 3, .. })`, and `command_end` makes that a failed check, exit 1. Ruling 5: "a wrong slot count or profile is a refusal (exit 65)". The ignored `an_image_with_another_profile_or_slot_count_is_refused_as_foreign` wants 65 for the same thing through the command, so the core and the command would disagree, and a suite calling `compare_with` would get the ruled-out answer.
Smallest fix: expect `Err(e)` with `e.exit == 65` from `compare_core`, and set `header.slot_count` in the test as well as the length of `slots`.

## NON-BLOCKING

1. **`every_kind_of_difference_is_a_failed_check_…` tries two kinds of four** (PROOF-224). `Slot` and `Sink` are missing, the two that matter most. A `command_end` that maps only `StateRoot` and `BadImage` passes every runnable test; only ignored integration tests catch it. Add both.
2. **Ruling 1, the direction not tried** (PROOF-474). `an_offset_that_is_not_the_oracles_count_…` has offset −1 with the file cut, and offset +1 with the file whole. Offset −1 with the file whole is missing. An implementation that compares the file up to the larger of the two counts passes, although the recorded offset is wrong. Add it, and say what `Difference::Sink.engine` holds there.
3. **"Greatest epoch id" against "last line"** (PROOF-474). `FakeRun` always writes ascending lines without repetition. `epochs.epochs.last()` passes. `Epochs` documents "repetitions included", and lives restart. Add a run whose last line has a smaller or repeated id.
4. **An `epoch` line for an epoch the oracle calls no barrier** is never tried, for example a committed epoch 2 or 99. With 99 as the greatest id of a stopped run there is no oracle count to compare with; the implementation may panic, skip the sinks or pass. It should be a difference (ruling 5).
5. **No committed epoch at all**, with barriers in the stream: untested. It must give all ids in `not_committed` and exit 2, without a panic on the missing "greatest" line.
6. **The effective TICK is modelled without the range rule.** `rules-design.md` §6.1: effective when `START_NS <= S <= END_NS` **and** `S > last_settle_ns`. The fake knows only the second half, and `SlotPlan` does not carry the range, so "timestamp above the largest so far" passes and names a wrong TICK on a stream with one out of range. Let the fake ignore times above a cap. The right answer is available from `last_settle_ns` in the oracle's own slot 0 at the barrier.
7. **First differing byte is reserved, a later field differs too** (PROOF-226, ruling 3): untested. An implementation that searches fields first and reserved bytes second passes. Add AUTH bytes 6 and 8 together, expecting `reserved`, 6..7; and two reserved bytes together, expecting only the first.
8. **`attack oracle` could ignore the epochs of its cases** (PROOF-231). `the_oracle_agrees_with_the_engine_at_every_barrier_of_the_fast_tier` checks 5 passed cases. An `oracle` that always compares `Last` passes, since only `cases()` is tested for `All`. Assert the number of barriers compared, through an assertion count or a note.
9. **`a_finished_run_of_a_clean_and_of_a_hostile_stream_…`** checks for "epochs compared: " without a number. For `short` require `9   (1, 2, … 9)`; for `hostile-short` the count of its barrier list.
10. **`slots` per record.** Design §9.1: "called at barriers, never per record". The fake does not count the calls. A counter equal to the number of requested epochs costs one line.
11. **PROOF-216**: the ignored test checks `slot_count` and `run_tag`. Swapped or wrong `start_day` and `issuers` pass it; only the end-to-end tests would notice.
12. **A scratch run that fails, or makes no image of the epoch** (PROOF-222): no test that this is an error and not silence. The contract of `Subject::image` has no value for "none found".
13. **Dependencies on siblings inside "runnable" tests.** `Epochs::epoch`, `Field::read` and `byte_name` are `todo!()` in this worktree (`proof-core`, `wire`). The core tests can go green here only with private readers or after a merge. The team should expect that and not mistake it for its own failure.
14. **Annotations.** The `// FORK:` comment above the PROOF-474 test is settled by ruling 1 and should state the rule. PROOF-535 concerns "a manifest file and separate files", which `compare DIR` never takes; the test exercises PROOF-533. PROOF-052 and 053 are about what `run` passes to `start`; the `predict` tests supply the numbers but do not exercise those lines. In `the_kept_image_is_taken_before_…` the second half also passes if the image is made again, so it does not show that `sp.a`/`sp.b` are read.

## Forks (not chosen)
- **F1. Which slot is "the" slot of the report** (PROOF-226, 230). The test takes the lowest differing id (3 of 3, 9, 14). The example in §9.2 reports slot 1399 while listing `3   (6, 30, 1399)`. Lowest id, or the most telling slot (there the APPROVAL that explains the AUTH and LEDGER differences). If lowest, the design example is wrong and should be corrected.
- **F2. Reach of ruling 1.** "The offset the engine recorded for a barrier": only the greatest barrier of a stopped run (what the tests do), or every compared barrier, runs that committed the last epoch included. Under the second reading a finished run with a wrong offset in a middle line passes all tests.
- **F3. Which offsets.** Egress and dead letters only (the tests), or also the line's `ingress` offset against barrier position + 1. The fake fills it; no test damages it.
- **F4. Repeated `epoch` lines that disagree** (PROOF-223, "the compared run's line"). Compare with the first line, as `Epochs::epoch` returns it, or require every line of that epoch to match. No test has two lines.
- **F5. Control records with a non-zero `domain_id`** (reason 10; the mutation `control_nonzero` makes `domain_id = 1`). Ruling 4 says a dead letter counts for its slot, and that control records do not count for slot 0. A dead-lettered TICK addressed to slot 1 is both. Untested.

## Recomputed and found right
- The fake stream: barriers 4, 11, 17; egress 1, 6, 12, 14; dead letters 5, 13, 15; TICKs 3, 8, 9, 10, 16; effective ones 3, 9, 16; 19 records. At epoch 3: 2 egress records, 1 dead letter.
- The addressed records of slot 8: 0, 2, … 20 and the dead letter 22, so the last eight are 8 … 22. For slot 7 at epoch 3: 2 and 7.
- Values −50 (`open_to_buy`), 100 (`request_amount`), and every field offset the tests name, against `rules-design.md` §4.2 to §4.6. The plan `A = 2, C = 1, N = 4` gives 15 slots with the kinds listed.
- `short`: 1 + 24 × (2 + 1 + 64) = 1,609 slots; LEDGER of account 0 is slot 25; 8 days give epochs 1 to 9.
- Output forms: egress status `0x02` with a new CRC; a dead letter changes bytes 45 to 47 only (§3.5).
- `alter`: trailer offset, leaves, root and header CRC agree with `savepoint.rs`.
- Exit codes 1, 2, 64, 65, 66, 75 in the integration tests against §2. Scales and streams of `cases` against §3.
- The broken comparisons named in the dispatch: a table with itself, only the last table, only the first sink record, a sink that ends early: each is caught by a runnable test. Zero epochs is caught by `passed()`, but see B2 for the exit code.

## Hygiene
- No clock, network, floating point or hash collection. Files stay below `target/`. Integration tests share one run per fixture behind a mutex and copy it, so order does not matter.
- Test names say what is tested, except non-blocking 1.

## Where I looked hardest, and what I did not check
- Hardest: `compare_core` against rulings 1, 2, 5 and 6; `command_end`; the fake model against the rules.
- Not checked: the 20 ignored tests were compiled, never run, so their exact output strings are judged against the design only. That `hostile-short` has at least 3 dead letters (needed by the sink test) is inferred from the coverage floor in §3. I did not read the oracle beyond its interface.
