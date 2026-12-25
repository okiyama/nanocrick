MERGE

Inspected: `git diff e163cb9..claude/oracle-year` at `ec4e531`, against both parents of the merge `9dafda7` (`e163cb9`, `71529fc`). BLOCKING 0, NON-BLOCKING 5.

## The merge

- Clean. `git merge-tree --write-tree e163cb9 71529fc` against `9dafda7` differs in `proof-design.md` alone, 1 line added and 8 removed: the conflict markers and the duplicate row. Both claim rows are kept; the second `X13` is `X14`; nothing refers to either.
- `git diff 71529fc ec4e531 -- crates conformance` is empty: no engine change.
- After the merge the only change to non-test code is a comment in `World::take`. What it says is true: `crates/nanocrick-core/src/validate.rs:76`. The error behaviour was therefore already in the code at `e163cb9`; the finisher settled the reading in the documents and added the test.

## Can the new error test fail? Yes

`a_run_that_ends_with_an_error_fails_the_case_with_that_error_and_no_number`, defects planted in a scratch worktree, one switch each (`plants.patch`; output `plants.log`; both in `/home/claude/nc/scratch/oracle-year-inspect/`):

| Plant | Test |
|---|---|
| none | passes |
| error of the first run dropped | FAILS (reports epoch 6 instead) |
| error of the second run dropped in the middle (`World::take`) | FAILS (reports epoch 6 instead) |
| error of the second run dropped after its last commit (`World::finish`) | FAILS: the case would have passed, 1 passed / 0 failed |
| suite prints "3 epochs compared" beside the error | FAILS |
| suite does not count the case as failed | FAILS |
| the error's own text also names an epoch and "3 savepoints" | **passes**: N1 |

Repeat: apply the patch in a worktree of `ec4e531`, build the lib tests, run that test with `INSPECT_PLANT=first-swallowed` (or `take-swallowed`, `finish-swallowed`, `number-too`, `not-counted`, `named-too`).

## Findings, none blocking

- **N1. The test holds "no number" only for the words "epochs compared".** Design 9.2 also says the report states no epoch. An epoch or a count added to the error's text goes unseen. Fix: compare the failure with the exact expected text and require `notes` to be empty.
- **N2. Design 9.2, "that error is what the case reports, wherever the run was", is wider than the code.** If the first run misses epoch 5 and the second would fail after its last commit, the case reports epoch 5: the comparison ends before the second run reaches its error. Same when a header differs first. Shown by `inspect_probe_combinations` in the patch. The case fails either way. Fix: "unless a difference was found first".
- **N3. The 14 lines 925 to 934 and 1045 to 1048 read `[ ]`; the card-year line has none in this file.** Whoever merges must tick them.
- **N4. `FOR-INSPECTOR.md` says the error assertion was never seen to fail.** It now has been.
- **N5. `year.log` calls `25774010…` a tree; it is the commit `2577401`.** The binary in `target/release` has the hash the log names, and `ec4e531` differs from that commit by one design row and one `@spec` comment.

## Earlier inspections

C had no blocking finding. F1 and N1 are closed by the rewording and the test, N2 by the comment. N3 is closed for the set's own seed only: `year.log` shows 367 epochs and exit 0. Seeds 9001 and 9002 have no saved output, so the claim of three seeds stays unproved. I did not re-verify the blocking findings of A and B; C reports B's two closed, B reports A's six closed.

## Tests run on the merge (debug, built once, binaries run directly, plants compiled in but switched off)

Pass: `compare::worlds` without the January cases (24), `proof::scan` (23), limits 18, alloc 5, run-start 90, world-params 95, run-assemble 25, world-gen 23, ops 126, proof-core 158 (without the default-world test), wire 79, world-mutate 7, proof-schedule 47, proof-evidence 109, settle 90, world-check 82. Logs: `tests.log`, `tests2.log` in the same scratch folder.

## Not checked

- The year at any seed: not rerun, as told. I read its log.
- `proof-check`: cut off by my own 150 s limit, no result.
- proof-attacks, proof-barriers, proof-compare, proof-kill, proof-matrix, proof-measure, proof-sim, sync-calls, the rest of `--lib`, the oracle package, and every ignored (`scale_release`, `scale_long`) test. The finisher has logs for proof-compare and four release tests.
- `without_a_world_flag_generate_and_run_make_the_default_world`: failed once for the finisher under load, passed when rerun; I skipped it.
- The code the card-year line brought in, beyond its tests passing here: it was inspected in its own lanes.
