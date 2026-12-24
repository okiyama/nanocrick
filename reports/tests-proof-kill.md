# Inspection of the failing tests of lane `proof-kill`

Worktree `~/projects/nanocrick-cy-proof-kill`, 9f84e07 plus six uncommitted files. Nothing there was changed.

## Counts
- Requirement lines in scope: 71. Without a test: 0. Tested only by ignored tests: 7 (102, 107, 116, 117, 447, 448, 449).
- Tests: 75. Library 70: 66 fail, 3 ignored, 1 passes. `tests/proof-kill.rs` 5: all ignored. No compile error.
- The failures are `todo!()`, directly or through a toy child that died of it, and one assertion (the empty floor table). The one pass is `the_process_of_a_toy_life`, the entry of the child process: no finding.
- **5 BLOCKING, 13 non-blocking, 4 forks.**

**How I checked.** In a scratch copy I wrote a straightforward probe, evidence file, parent, suite report and suite `kills`. Of the 64 tests that touch them and are not ignored, 63 pass; the other is the floor table (N1). So the expectations agree with each other and with the real engine. Not implemented, so not shown satisfiable: `LifeArgs` and `carry_out` (3 tests of `life`). Then I made 33 wrong versions, one at a time. The tests caught 11; 22 passed. "Survives" below means such a version was run and every test that passed before still passed. "By reading" means it was not run.

## BLOCKING

**B1. The finishing life may fail (PROOF-136, PROOF-109).** "fail the run unless the verdict of `start` for that life is a pass". The only bad ending tested is a timeout (`a_life_past_its_time_limit_...`). A parent that takes any exit code of the finishing life as a pass survives.
Fix: a `Fault` whose finishing life does all its work and then exits 1. Require `FINISHED` = (1, 1) and a non-empty `end.failed`. The digest is right in that case, so only this check can see it.

**B2. A kill run whose checks never ran can count as a pass (PROOF-142, PROOF-458).** This is the fault of the earlier harness. No test gives `tally` a run in which a check is missing. A `tally` that sets each floor to the number of evaluations survives.
Fix: `tally` a run with all kills landed, `end` empty and `assertions: vec![]`, and one that lacks only `DIGEST`; both must give `passed_with(..) == false`. State the floors: `LANDED` and `SURVIVOR` one per planned kill, `FINISHED`, `DIGEST`, `EPOCHS` one per run.

**B3. The tests require an empty report to pass, and let `--case` pass whatever happened (PROOF-142, PROOF-456, PROOF-524).** `suite/tests.rs:61` asserts that a new `Suite::Sim` report with no case, fault or evaluation passes. No line says so, and design §14 X9 says landed counts "must not be zero". Line 65 asserts the same for `single_case`. Two versions survive: `if single_case { return true }`, and one where `--case` ignores its own kill that did not land. PROOF-524 lifts only the floors and "landed count of other cases".
Fix: line 61 gets one case and one evaluated assertion with its floor. Add: a report with no case fails; a `single_case` report with a failed assertion, a failed case or a fault that did not land fails.

**B4. Nothing pins ruling 1, the kill at a closing call (PROOF-081, PROOF-026).** `Commit:3:10:-` is checked for its evidence only. The test of the `restored` line kills at the rename (call 9), not at the closing call. Probes that write the `closed` line and then die survive, for `sync_header` and for `sync_dir`.
Fix: in `an_epoch_installed_by_a_life_that_died_...` add `Commit:1:10:-` and `Commit:3:10:-`. After the kill there is no line for that epoch; after the next life there is one, marked `restored`.

**B5. No test can see whether the evidence is synced (PROOF-073 "and sync", PROOF-542 "cannot write or sync").** A probe without the sync survives. A test that reads the file after SIGKILL cannot tell, because the page cache outlives the process.
Fix: a life with the evidence path `/dev/null`. Opening and writing succeed and `fsync` returns EINVAL (I checked that with a small Python script, not in Rust). A probe that syncs must exit 74 with `NC-E-IO`; one that does not dies of signal 9.

## NON-BLOCKING, in order of weight

- **N1. The floor table.** `every_conditional_assertion_of_the_table_...` stays red until `scale::FLOORS` (lane `proof-core`) has six rows, so this lane cannot be green at stop 2. Its first loop runs over an empty table. The direction is safe: an assertion with neither row nor floor fails the suite (`"undeclared"`), so `kills` cannot pass with an empty table. Put rows of `[1, 1, 1]` in now and raise them after the full run.
- **N2. Survivor 0 in the parent (PROOF-133).** `check_disk` is tested well alone. A `drive` that derives `image_files` from the newest *valid* image survives, so a damaged `sp.a` would go unseen. Add a toy fault that leaves a junk `sp.a` with survivor 0.
- **N3. `check_survivor` has no test**, not even an ignored one. It is public, and the suites `barriers` and `external` will rely on it for checks 2 and 3.
- **N4. The real `Subject` does not exist in the skeleton.** All `drive` tests use the toy's answers. By reading: a card-year `append_tail` that appends nothing passes every test, the ignored ones too, because a restore cuts the tails anyway. Test it against `schedule::tail_bytes`.
- **N5. Merging floors (PROOF-458).** Taking the larger floor instead of the sum survives; two threads of 3 cases then need only 3 evaluations. Only one side has a floor in the test. See F2.
- **N6. "The call takes effect" (PROOF-072)** is shown for the slot write, the header write, the rename, the tick handler and the pull. Probes that die *before* `open`, `set_len`, `remove`, a storage sync or a sink sync survive. Use the fakes and a pipe as `a_tick_kill_strikes_...` does: the fake must have recorded the call.
- **N7. The reference may fail (PROOF-105).** A parent that ignores how `reference/` ended survives.
- **N8. Drawn counts (PROOF-145).** Counting the finishing life's class as drawn survives; so does counting explicit plans (ruling 3). `complete()` has neither kind of life. The sound run should also assert `drawn == None`.
- **N9. Tails of the finishing life (PROOF-101, PROOF-446).** A parent that appends none there survives. Look at `toy.ends[4]` in the seeded test.
- **N10. Smaller versions that survive:** `after` in a restore without comparing the plan's epoch; epochs checked in `reference/` counted as checked in `killed/` (PROOF-196); check 5 reading a `restored` line as `closed` (fails too often, not too rarely); a storage `write_at` not blocked behind a kill (PROOF-074 is tested with one method per seam); the finishing life counted as a landed fault (the ignored suite test would catch it, 154 landed).
- **N11. By reading:** a next life that wrote a `closed` line but no `life` line skips check 4 silently; `carry_out` may drop `pause_at` and `check_invariants`, which the fake runner does not record; `unavailable` is in no test of `passed`; the torn cut 12287 lies in zero padding (slots end at 8320), so only cuts 1 and 1000 and the header cut 70 test the bytes.
- **N12. `a_run_with_the_probe_leaves_the_files_...`** compares runs that all have the probe. Add one bare pipeline as the baseline (PROOF-071). The DLQ wrapper is never held against the fake.
- **N13. Time.** `a_call_on_every_other_seam_...` sleeps 200 ms and then expects the pull to have happened; poll instead. `hangs` gives every life 5 s, the reference too. No failure in 3 normal runs and 3 with 48 busy loops on 16 threads.

## The dispatch's questions
- **(a) Landing.** Sound. Caught: a timeout with good evidence, and landing recorded without looking. The table also refuses exit 0, 1, 9, 74, signals 6 and 15, missing evidence, and a wrong phase, epoch, ordinal or byte count. A life that finished before its kill is counted (2, 1) and stops the run. No path in `drive` reports a check that did not run, since the sound run pins all 11 counts; `tally` can (B2).
- **(b) Checks after a kill.** Caught: header compared with `killed/`'s own lines, epochs with themselves, digest with itself. Each sink offset and the root is varied alone. Gaps: N2, N3, N11. §5.5 asks for no look at sink *contents* after a kill; only the final digest covers them.
- **(c) Probe.** Death by signal 9, evidence before the signal and the exact prefix are shown; the sync is not (B5). The toy runs the real `Pipeline`, `Store` and `FsStorage`, so the commit and restore calls are the real engine's. Shown nowhere, ignored tests included: a commit with scattered dirty pages, since the toy dirties all three pages in every interval. Only on the toy: `epochs.tsv` and `images/` (replaced by `toy.tsv`), `Probe::new`, the `Wrappers` impl, the process `card-year life`. After the merge the ignored seeded, stop-at-epoch and suite tests exercise all of these but `images/`, in the passing direction only; no ignored test has a broken card-year subject that must be caught.
- **(d) Counts and floors.** Planned but none landed fails. Wrong passes: B2, B3, N5.
- **(e) Final comparison.** Sound. A digest compared with itself is caught by the in-memory counter; starting over is caught by checks 4 and 5 and by the resume points 75, 100, 125.
- **(f) Hangs and leftovers.** The finishing life's hang is tested, with its grandchild; I found no process left. A life with a planned kill that hangs is covered in `check_landed`, not in `drive`. A passed run leaves only its evidence files.

## The rulings
| Ruling | Pinned? |
|---|---|
| 1. closing call dies before `closed`; next life writes `restored` | **No** (B4) |
| 2. checked epochs on standard error | Yes, `the_epochs_checked_by_all_lives_...` (but N10) |
| 3. explicit plans draw nothing | **No** (N8) |
| 4. `slice` gets the survivor-0 run at `long` | Yes, 406 cases |
| Restore evidence has epoch 0; plan must name the survivor before | Yes, in probe and parent; for `after` only half (N10) |
| Impossible call: failed check, not "not landed" | Yes in `drive`, with a stubbed prediction; exit 1 itself is `proof-core`'s |
| `sync_header` in place, `sync_data` in a creation | Yes |
| Cut from `schedule::drawn_cut` only | Values yes, at 3 points in the probe and 3 in the parent; "nothing else" cannot be tested by behaviour |
| PROOF-094, rejected TICK is no target | Yes, `accepted_ticks` and the probe |
| PROOF-101, tails really appended, first life too | Yes for `drive` and `append_garbage` on the toy; not for the real subject (N4) or the finishing life (N9) |

## Forks
- **F1. PROOF-459, "in a pull before the first CHECKPOINT".** (a) Any position below it, 0 included. (b) The test wants a position above 0, which leaves no plan when the first CHECKPOINT is at position 1.
- **F2. PROOF-458, floors of merged reports.** (a) They add up. (b) The caller sets the total once, and the larger one holds. The test fits both.
- **F3. PROOF-145, "kills drawn".** (a) Lives with a planned kill only. (b) Every seeded life; the finishing one draws a class too.
- **F4. PROOF-456 with `--case`.** (a) The case's own kill must land. (b) No landed count applies. The tests fit both; PROOF-524 reads like (a).

## Recomputed and right
- Commit calls 11, 13, 11 and restore calls 17, 15, 10, against `savepoint.rs` and `restore.rs`; the ordinals of all 16 kill cases.
- Survivors [0, 0, 3, 3, 4, 5], resume points and all 11 evaluation counts of the sound run; DLQ counts by epoch (6 after the fourth).
- Cuts: 2001 gives 1000; 261 gives 1 (mod 129); 24577 gives 0 (mod 12288). Pull lengths of the four cut-pull cases. Case counts 8, 84, 406.

## House rules and independence
All cited ids exist. No clock type, hash map, floating point or real name in the lane's files. Directory names are distinct; tests share no state and stay below `target/`. `a_suite_is_found_by_its_name_...` has no `@spec`.

## Where I looked hardest, and what I did not check
Hardest: landing, the wiring of `drive`, the closing calls, floors. The 8 ignored tests were read, not run. `kills()`, `command`, `check_survivor`, `Probe::new` and the real subject have no implementation, so nothing is known of them beyond reading. The scratch copy (`scratch/tests-proof-kill/`, `target/` removed) holds my trial implementation and `mut.py`; it is not reviewed code and should not be copied into the lane.
