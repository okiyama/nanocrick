# Inspection of the failing tests of lane `proof-barriers`

Worktree `~/projects/nanocrick-cy-proof-barriers`, 05b877b plus three uncommitted files. No source file there was changed.

## Counts
- Requirement lines in scope: 15 (PROOF-153 to 164, 462, 463, 464). Without a test: 0. Tested only by ignored tests: 0.
- Tests: 30. Library 27: 25 fail, all on `todo!()`; 2 ignored (need `proof-kill`). `tests/proof-barriers.rs`: 3, all ignored (need `proof-core`, `proof-kill`). No compile error, no test passes early. The source scan passes.
- **5 BLOCKING, 12 non-blocking, 2 forks.**

**How I checked.** In a scratch copy I wrote a straightforward `drive`, `judge`, `report` and the rest, except `barriers()` and the real `Target`, plus a simple `SuiteReport`. All 27 library tests pass with it, the 2 ignored ones included, so the expectations agree with each other. Then I ran 34 wrong versions of that code: **19 caught, 15 survived**. I also ran 8 wrong versions of the merged survivor prediction: 7 caught, 1 survived. "Survives" means run, with all 27 tests still passing; "by reading" means not run.

## BLOCKING

**B1. A kill whose evidence names an impossible call is counted as landed (PROOF-462, against PROOF-552).**
`evidence_of_a_call_the_commit_cannot_make_is_a_failed_check_and_the_kill_has_landed` requires `kills.len() == 1` and a `LANDED` check without failure. PROOF-552: the parent "shall count the kill neither as landed nor as not landed"; design §5.5 says the same, and PROOF-462 asks for the parent's checks. The sibling test in `proof-kill/parent/tests.rs:530` requires `LANDED` evaluated (0, 0). The lane's worktree has older documents without PROOF-551 and 552.
Fix: rename the test; require no `LANDED` check, the failed `SURVIVOR` check, one kill marked as not judged and in neither count, and no text "did not land". Adjust the comment on `Landed::survivor`.

**B2. `report` need not contain what `judge` found (PROOF-159, 153, 158).**
`barriers()` returns only the report, but both report tests use faults that also show in the kill or check counts. A `report` that never calls `judge` survives. With it I got `passed() == true` for a run in which restore call 5 was never hit, for one in which commit call 9 was never planned, and for one whose second kill fell behind the restore.
Fix: in `the_report_of_a_run_with_any_failure_...`, build the report of the altered run of `a_restore_call_that_was_never_hit_...` and of a run with `restore_calls: None`. Require `!passed()`, and every line of `judge(&run)` in `failures`.

**B3. The test for a second kill behind the restore passes for another reason (PROOF-158 "during its restore").**
`a_second_kill_that_falls_behind_the_end_...` asserts only that `failures` is not empty. Under `ShorterRestore` the calls 15 and 16 are never hit, so the coverage check fails the run by itself. A `judge` that accepts second kills in the phase `after` survives; with it, a run with one such kill has no failure at all.
Fix: require a failure naming the id of each case whose `kills[1].evidence.phase` is `After`. Also change one such kill in a sound run by hand and require a failure.

**B4. A case that ends in an error can vanish (PROOF-463; design §1.3 "a case that did not run is never a pass").**
The model never returns `Err` from `copy`, `kill`, `finish`, `check_disk` or `compare`, and no test looks at `CaseResult::error`. A `drive` that drops cases with an error from both `planned` and `results` survives: a full disk or a missing evidence file would shrink the suite without a word.
Fix: a `Fault::Errs(method, n)`. Either `drive` returns the error, or `planned.len() == CASES`, `error` is set and `judge` names the case.

**B5. Nothing shows that the real `Target` can report a failure (PROOF-462, 164, 464; by reading).**
All negative tests run over the model. The three tests over the card year need everything to pass. A real `Target` whose `check_disk`, `check_next_life` and `compare` return the expected names with `failure: None`, without opening a file, or whose `compare` reads the reference twice, passes all 30 tests.
Fix: one more ignored test on the real target, over `short`: `check_disk` at epoch 2 with the survivors 1 and 3, and with a damaged `sp.b`; `check_next_life` with a `life` line at offset 0; `compare` on a finished directory with one egress record altered and with one `epoch` line missing. Each must fail under its own name. An empty directory with a junk `sp.a` must fail `NO_IMAGE`.

## NON-BLOCKING, in order of weight
- **N1. The guard "a commit call never hit" has no test (PROOF-153).** The comment on `judge` promises it; a `judge` without it survives. So do a count that stops at 16 calls without having seen `after`, and a `drive` that tears no write after call 11, because the model's longest commit has 13 calls. Today's streams stay below that (see (a)). Fix: remove call 9 of one attack from `planned` and `results` and require a failure; give the model one commit of 20 or more calls.
- **N2. `golden` and `hostile` at `long` (PROOF-157, 162).** One id per epoch is required. Versions that tear nothing there, or attack only from the epoch before, survive. Run the per-attack comparison of `every_write_...` over all streams at `long`.
- **N3. `--case`.** A `judge` that for a single case looks only at failed checks survives: a case with no check at all then passes. Test a single case with a skipped check.
- **N4. Restore length.** `restore_calls == Some(17)` is commented "learned from the evidence", but the constants 10, 15, 17 survive. Let one model fault make every restore, that of a prepared directory included, one call longer.
- **N5. The argument `before` of `Target::kill` is ignored by the model** (`_: u64`); always passing 0 survives. In the real harness that would fail loudly. Assert it in the model.
- **N6. More landed than planned (PROOF-463 "differs").** A `judge` that accepts a result nobody planned survives.
- **N7. The floor.** A report whose floor is the number of evaluations survives. Harmless while `judge` reaches the report (B2), and only then.
- **N8. Directories of failed cases.** A version that removes the directory after a failed `compare` survives; only `Fails(SURVIVOR)` is tested.
- **N9. Model headers.** Bytes 120 to 127 are zero in every epoch, so a prediction that treats a torn rewrite like a torn commit from the cache survives here (it is tested in lane `proof-schedule`). Fill them with a constant other than zero: then cut 120 installs from the cache and not in a rewrite.
- **N10. Life numbers (by reading).** The preparing life is life 0 (the second ignored test requires it) and so is the first killed life. The real target must not take the preparing life's `life` or `epoch` line for that of the killed one, or `lives_fresh` and `resumed` are wrong. No test has both.
- **N11. Restores with one image or none** are killed at rotating calls, but no test or check asks that all 15 or 10 are hit. PROOF-159 asks for two images only.
- **N12. Small.** The comment "scattered pages only add to that" is wrong for a single dirty page (10 calls). The suite test requires the note text `1, 2, 3, 6, 9`, which no line asks for.

## The dispatch's questions

**(a) Is the model faithful?** Yes, call for call, with one flaw in the lengths. I counted from `savepoint.rs`, `restore.rs` and `exec.rs`, then recorded every seam call of the real engine over the generated `short` and `golden`:

| | Calls | Model |
|---|---|---|
| creation (epochs 1, 2) | 11: sync, sync, exists, open, set_len, write_at x2, header, sync_data, rename, sync_dir | same |
| rewrite (first commit of a life, epoch 3 or later) | 13: sync, sync, exists, open, set_len x2, write_at x2, start_writeback, write_at, sync_data, header, sync_data | same |
| from the cache | 11: the same without the two set_len | 12, with one more slot write |
| restore with 2 / 1 / 0 images | 17 / 15 / 10, also with an `sp.a` cut to 0 bytes | same |

- The flaw: the model's cached slot writes of 4096, 8192 and 4096 bytes cannot come from the engine, which always splits at half of the dirty pages. Runs of 1, 2 and 1 pages give four writes of 4096. Lengths such as 4096, 4096, 8192 are possible. It hides nothing.
- In both streams every page is dirty in every interval, so each cached commit makes 11 calls. The bound of the ignored suite test, 659 kills, is therefore exact for `short`: one missing call at scale `fast` would fail it. The other scales have no such bound.
- `hostile` was not recorded: `mutate` is not merged in this worktree.

**(b) Can it pass having killed less than every call?** Over the model at `fast`: no. A missing call, tear, case or check, a kill that did not land and an empty plan are all caught. The openings are B2 to B5 and N1 to N4. The full product is not empty: the test requires all pairs with 17 restore calls, for both ways to commit one epoch. Whether a tear was really applied is decided by the real `LANDED` check of lane `proof-kill`; the model always writes the evidence the plan asks for.

**(c) Is the expected survivor independent?** Yes. The model keeps its own two files and changes them call by call; it never calls `schedule`. The 7 wrong predictions caught: rename, closing sync or `after` not installing; `sync_data`, a creation header or any torn header installing; equal old bytes ignored. `owed` in the tests counts from the predicted survivor, but `check_disk` compares that with the model's disk. `Target` gives `drive` no way to read the survivor.

**(d) Wrong versions that survived (15):** report without `judge`; second kill in `after` accepted; cases with an error dropped; no commit coverage; count capped at 16; no tears after call 11; no tears, or one start only, on `golden` and `hostile`; single case judged by failed checks only; constant restore length; `before` always 0; unplanned results accepted; floor equal to evaluations; directory always removed; `error` ignored by `judge`. The last is harmless alone, since the missing kills and checks are reported.

## Forks
- **F1 (PROOF-163, "for one epoch committed in place").** (i) The product for one epoch and one way to commit it. (ii) For one epoch, both as a rewrite and from the cache. The test requires (ii), about twice the cases.
- **F2 (PROOF-160, "the first epoch with a statement").** For a stream without one: (i) the suite fails, as the test requires (exit 1); (ii) it attacks the other epochs and says so. The line covers neither.

## Recomputed and found right
Cuts: 20 per header at `fast`, 131 above; 1, half, one short for the lengths 12288, 4097 and 2. Attacks (8 at `fast`). 340 chains, 343 cases, 683 kills over the model. The bound 659. Every `// @spec` id exists.

## Where I looked hardest, and what I did not check
Hardest: what `judge` and `report` let through, and the call sequences. Not checked: `barriers()` and the real `Target`, which do not exist yet; the three ignored tests over the card year, which cannot run; run time at `release` and `long`.

My trial code is in `~/projects/card-year-run/scratch/insp-proof-barriers/`, without `target/`. Wrong versions are chosen with the variables `MUT` and `SCH`; `tests/zz-calls.rs` records the engine's calls.
