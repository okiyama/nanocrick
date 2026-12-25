# Lane fix-life: for the inspector

Branch `claude/fix-life`, on top of all of `origin/cc/card-year` (merge `c41f73a`). Breaks B-073, B-086, B-087, B-091 and one
new one (`breaks.md`). Earlier inspections: `run-notes/reports/m-fix-life-A.md` (design), `m-fix-life-C.md` (code and tests).
No change under `crates/` or `conformance/`. The lane's 20 requirement lines are still marked `[ ]`; by the lane rules the
coordinator marks them after the merge.

## The stops

| Stop | Commit | What changed |
|---|---|---|
| A | `543f442` | Design and requirement lines |
| A, after its inspection | `aaaa44b` | B1 to B6 and the forks F1 to F3 answered in the documents |
| B | `2d67537` | Failing tests, on today's behaviour under the new signatures |
| C | `dc5459d`, `04a0af2`, `89d5985` | The code; a test that pinned the emptying by a mistyped case; one row of what is not covered |
| C, after its inspection | `0908867` | Design sentence and failing tests for C1 and C2 |
| | `72373da` | The code for C1 and C2; tests for the gaps the inspector listed; the flaky test of B-091 |
| | `7567d05` | One older test, see "Older tests changed" |
| | `c41f73a` | Merge of the card-year line |
| | `7207b38` | One comment |
| | `905a7bc` | A second flaky test, B-NEW-fix-life-1 |
| | `f778f98` | A test for 967 that a planted defect showed to be missing |

## The findings of inspection C

| Finding | How it is closed | What shows it |
|---|---|---|
| **C1** a lock file removed and made again | `take` compares device and inode of the locked file with those at its path and starts over when they differ. `lock_below`, `wait_below`, `start_life`, `hold_for_suite` and `rundir::lock_file` all do this | `a_lock_file_that_was_made_again…`, `a_life_gets_the_lock_of_the_file_that_is_there…`. Not shown end to end, as the inspector says of the defect too |
| **C2** a typing mistake in `NC_CONFORMANCE_TIMEOUT_S` | `one_suite` reads both variables before it touches a directory, and ends with 64 | `a_variable_that_cannot_be_read…`, on the built program |
| The flaky test (B-091) | `kill_after` takes the pause as a function; the two tests wait for what they need, not 3 s | Both tests in `proof-evidence/external.rs` |
| Gap 106 | Test with a `DirOps` that looks at the locks at the moment of the removal | see the table below |
| Gap 977 | Test that stops a replay in the middle of each removal | same |
| Gaps 970, 115, 978 | `Looks` is a type of its own, tested without time passing | same |
| Gap 966 | Test in which the program to start does not exist, so the order of lock and start shows | same |
| Gap 979 | The scan reads every file of `src/proof` and looks for every way to start a process | same |
| Non-blocking 1 | `input()` returns the error of `try_clone` | by reading; no test makes `try_clone` fail |
| Non-blocking 2 | `sim`: closed, the suite stops after its one case. `power`: left open, stated as a **False** row in §13.2, since its cases leave nothing but generated streams. `matrix` with a changed ingress: no case has run then, so 976 asks for the older evidence | by reading |
| Non-blocking 3 | With gap 979 | same |
| **Fork** 976 against 977 | The older evidence, as the code had it. 976 now says so: the directory "shall afterwards hold what `.before/` held before the command" | `whatever_moment_a_replay_was_killed_at…` |

## Every new assertion and the defective subject that makes it fail

Run by this lane on 25 December, logs beside this file.

`before-2d67537.log` and `before-0908867.log`: the tests on the code without the fix (`before-fix.sh`).

| Line | Test | How it fails there |
|---|---|---|
| 970 | `a_life_that_runs_far_past_its_limit…` | the slow life is killed |
| 115, 971 | `a_life_that_stands_still…` | the message is empty |
| 966 | `the_lock_of_a_life_is_held_while_it_runs…` | nobody held `life.lock` |
| 966 | `a_life_whose_parent_lets_go…` | the lock went with the parent |
| 106, 965 | `every_lock_file_at_any_depth…` | `lock_below` takes nothing |
| 117 | `a_life_has_300_seconds_of_quiet…` | 60 |
| 973 | `a_section_that_cannot_be_written_is_printed…` | not printed |
| 976 | `a_mistyped_case_removes_nothing…` | a directory is left |
| 976, 977 | `whatever_moment_a_replay_was_killed_at…` | other evidence |
| 975 | `a_suite_whose_scratch_directory…` | the suite runs |
| 975, 979 | `a_process_that_outlives_a_killed_attack…` | its input is not the lock file |
| 972, 973 | `a_suite_that_cannot_get_at_the_results_file…` | 74 |
| 972, 974 | `rows_and_sections_written_at_the_same_time…` | a writer fails |
| 106, 965, 969 | `a_kill_run_whose_parent_was_killed…` | no 75 |
| 106, 965 | `a_lock_file_that_was_made_again…` (at `0908867`) | the lock of the removed file counts |
| 976 | `a_variable_that_cannot_be_read…` (at `0908867`) | exit 1, evidence gone |

The test of 968, `a_life_that_nobody_asked…`, passes there, since it guards a behaviour that did not change. Its defect is in the
next table.

`mutants.log`: one defect at a time planted in a copy of the tree (`plant.py`, `run-mutants.sh`). Each test also ran there
without the defect and passed.

| Planted defect | Line | Test that fails |
|---|---|---|
| the locks are dropped before the directory is removed | 106 | `the_locks_are_still_held_at_the_moment…` |
| the older evidence is removed in place, without `.rubbish/` | 977 | `a_replay_stopped_in_the_middle_of_any_removal…` |
| a look without the size, the modification time, the inode, files that went, files that came (five defects) | 115, 970 | `the_quiet_limit_counts_looks…`, each time at the change of that name |
| the limit measured by a clock | 978 | the same, at its last line |
| a life started without its lock being had | 966 | `a_life_is_not_even_started…` |
| the lock on any file counts | 106, 965 | `a_lock_file_that_was_made_again…` |
| the same | 966 | `a_life_gets_the_lock…` |
| the time limit is read by the case | 976 | `a_variable_that_cannot_be_read…` |
| a new file of the module that starts a process by itself | 979 | `no_suite_starts_a_process…` |
| a life always watches its input (`mutants-parent.log`) | 968 | `a_life_that_nobody_asked…` |
| a life never watches its input (`mutants-parent.log`) | 967 | `a_life_that_was_asked_to_watch_its_input…`. **`a_kill_run_whose_parent_was_killed…` passes with this defect**: the life over `short` ends by itself within its 10 seconds. So `f778f98` added the test with a paused life |
| the child of a life leaves its process group (`mutant-group.log`) | 115 | `a_life_past_its_time_limit…` |

Not planted: 116 and 665 (that the limit of the scale or of `year` reaches a life). 116 is read by the test of 117; 665 has an older
test, `a_life_limit_that_a_case_demands…`.

## Older tests changed

| Test | Why |
|---|---|
| `cases_that_end_with_an_error_are_failed_cases…` (`proof-attacks.rs`) | It made the cases fail with `NC_CONFORMANCE_TIMEOUT_S=soon`, which 976 now refuses before any case. It now runs the program from a removed file, so that it cannot start itself. All its assertions stay |
| `attack_sim_and_attack_power_are_not_run…` (`proof-sim.rs`) | It required that a mistyped case empties the scratch directory, the defect of B-087 (976) |
| `a_life_has_60_seconds…`, now `…300_seconds_of_quiet…` (`parent/tests.rs`) | The parameter of 117 |
| `the_end_of_a_life_is_told_apart…` (`parent/tests.rs`) | `run_life` takes the run directory |
| two tests of `proof-evidence/external.rs` | B-091 |
| `a_life_past_its_time_limit…` (`parent/tests.rs`) | B-NEW-fix-life-1 |

## Where to look hardest

- `power` loses the new scratch in one error path (§13.2). An inspector may want that closed instead of stated.
- `wait_below` takes the locks one after another and does not hold them. It is sound only because `processes.lock` is held.
- The waits count tries of 20 ms, so on a loaded machine 60 seconds take longer.
