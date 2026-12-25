MERGE

Inspected: `claude/io-errors` at `928b9a2`, the part after `7cd4ff2`: requirement NC-GYM-CARD-ENGINE-RUN-194 (`eb186eb`) and
`gym/card-year/tests/proof-errors/starts.rs`. BLOCKING 0, NON-BLOCKING 6.

## Verdict
- **The repair of B-092 is complete for the sinks, on files in memory.** RUN-194 has tests that fail when the behaviour is broken (table below).
- **The lane may merge with the `--fresh` break open.** `remove_results_with` is byte for byte what `origin/cc/card-year` has, so the merge
  does not bring the break in. In every losing cut the restart refuses with `NC-E-SINK-SHORT` and leaves no wrong output, and §13.2 says so.
- **A running test that asserts the break is the right way to keep it.** It has the precedent of B-072 (`attack errors` requires the loss),
  it is exercised on every run, and it goes red under a repair (shown). An ignored test would rot. Its limits are findings 2 and 3.
- The six `unsynced::` tests without a result: all passed. `scratch/io-errors/rest.log` ends `10 passed; 0 failed`, in 1,777 s.

## Plants
Scratch worktree `wt/io-errors-inspect`, one build, plant chosen by the variable `PLANT`. Patch: `scratch/io-errors-inspect/plants.patch`,
output: `plants.log` beside it. To repeat: apply the patch, build with `nc-cargo test -p nc-gym-card --test proof-errors --no-run`, then from
`gym/card-year` run `PLANT=<name> <binary> starts:: --skip inspect_`.
"histories" is `after_any_three_starts...`, "every call" is `a_run_after_a_start_whose_directory_sync_failed...`.

| Plant in `create_sinks` | Result |
|---|---|
| none | the 6 tests pass |
| `keep`: names of an earlier start stay (the unrepaired program) | histories and every call FAIL. Histories fails on its count (23,853, floor 32,768), before it looks at losses; every call fails on 140 of 164 cuts |
| `truncate`: truncated in place, not removed | both FAIL (7,089 of 33,825 histories; 140 of 166 cuts) |
| `egress-only`: the DLQ keeps its name | both FAIL (7,152 of 35,841; 140 of 166) |
| `no-sync`: no directory sync | both FAIL (histories on its count, 22,599; 112 of 155 cuts) |
| `sync-early`: sync before the names change | histories FAILS (33,811 of 40,629); every call and the `KeepsNames` test stop at their premise |
| `repair`: both image names created and removed again before the sync | only the known-break test FAILS, at `!losing.is_empty()`, as intended |
| `repair-one`: the same for `sp.a` only | all pass: see finding 3 |

## Findings, none blocking
1. **Shown: the open break is wider than its text.** §13.2 and `breaks.md` name only a run right after a `--fresh` whose sync failed. Two more ways
   lead to the same 48 losing cuts, all `NC-E-SINK-SHORT`:
   - The `--fresh` fails its sync, **a second `--fresh` reports success**, then the run. The second finds no names to remove, so its sync has
     nothing to write. This is what a person would do after the error, and it does not help before the power cut.
     (`inspect_fresh_repeated_after_failure`: 48 of 166 cuts.)
   - The `--fresh` is killed before its sync, and the directory sync of the next plain start fails.
     (`inspect_fresh_killed_then_start_sync_fails`: 48 of 168 cuts; without the failed sync, 0 of 166.)
   Fix: name both in the §13.2 row and in B-NEW-io-errors-1. "Another `--fresh` finishes" is true only after the power cut.
2. The §13.2 row gives as reason that "the next sync has nothing to write". The next sync does write the new names of the sinks; what it no
   longer holds is the removal of the images.
3. The known-break test asks only that at least one cut loses, none after the second rename. A repair of one image leaves it green
   (`repair-one`), so its comment "a repair turns this test red" holds for a whole repair only. Asserting the exact set would show a partial
   one: every call from the first directory sync to the second rename (calls 6 to 53 here).
4. `a_run_after_a_fresh_that_synced_the_directory...` cites PROOF-430 but its cuts do not guard it: with no sync by `--fresh` at all, no cut
   loses, since the next start syncs the removals (0 of 166, `fresh killed before its sync`). A missing sync would show only as an `unwrap`
   in the helper `fresh`. PROOF-430 has a test of its own in `tests/proof-core/files.rs`, which I read and did not plant against.
5. RUN-193 and RUN-194 are still `[ ]`, and `create_sinks` does not cite RUN-194 in its `@spec`. Mark both at the merge.
6. No requirement line, not even an open `[ ]` one, states what a run after a failed `--fresh` should survive. A repair needs one first.
   The `repair` plant suggests a small one is possible, in `create_sinks`. It is a probe, not a design: a kill between its two steps leaves
   an empty image file, and I did not try that.

## Earlier findings
`m-io-errors-C.md`: B1 and B2 of inspection B are closed there by its own runs. Its non-blocking 1 (the lost sinks) is closed: the plant `keep`
is that defect and turns two tests red. Its 2 and 3 stand; its 4 is finding 5 above.

## Also run
The built binaries of the lane, directly: `run_start` 92 passed, 1 ignored; `sync_calls` 1 passed.

## Not checked
- Any real file system with a failing sync, or a real power cut. All of this rests on the model's rule that a failed sync forgets its changes.
- Power cuts that keep part of the unsynced changes: the model loses all or nothing.
- What the return of the old `epochs.tsv`, `images/`, `export.bin` or `digest.txt` does after a lost removal: only the images and sinks are modelled.
- The other card-year test targets, the library's unit tests, the oracle package, `clippy`, scales release and long.
- The merge with the lanes that land before this one. The branch contains the tip of `origin/cc/card-year` (`71529fc`) as of now.
- The whole `proof-errors` target in one run. The lane's log shows 58 passed and 2 ignored before its time limit; I saw only the last ten
  finish, and ran the `starts::` tests myself.
