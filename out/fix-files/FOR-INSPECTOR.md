# For the inspector: lane fix-files (B-074, B-077, B-078, B-079, B-NEW-fix-files-1)

Branch `claude/fix-files`, worktree `/home/claude/nc/wt/fix-files`, merged with `origin/cc/card-year` at `71529fc` (`34144de`).

## Stops and commits

| Stop | Commits | What changed |
|---|---|---|
| A | `c77d700`, `c9b8814`, `76e05c4`, `b697842` | What `run` may touch, refuse and vouch for; the length of a sink is compared before every push and every commit |
| B | `8da272e`, `d2450a3`, `cced5c0` | Failing tests, each before its code |
| C | `7e71dc5`, `9ea28e7`, `e6ccf89`, `98ba17e` | The code |
| Merge | `34144de` | Conflicts below |
| After | `45f930f` and the head | Tests only, and the marks `[x]` of the lane's lines |

`83c3ed1` ("WIP") is a snapshot that caught twelve planted defects behind an environment variable `NC_PLANT`. `a05ac84` reverts it whole: `git diff 98ba17e a05ac84` is empty. Do not build `83c3ed1`.

## Decided in the merge

- `start`: the restore's refusals are step 9, memory and threads steps 10 and 11.
- `run --fresh` asks for memory and threads before it looks for foreign files.
- Without a manifest, `run` now refuses beside a leftover sink or digest as `generate` does. Only an `epochs.tsv` without an `epoch` line still passes for `run`. The line's test `run_makes_the_stream_beside_a_leftover_sink_that_generate_refuses` pinned the opposite; it became `run_makes_the_stream_beside_evidence_without_an_epoch_and_beside_no_other_leftover` (PROOF-984).

## Findings of inspection C

| Finding | Closed by |
|---|---|
| C1, a run that dies after the change | RUN-175 and the mark of `start` (`e6ccf89`). It left one case open, a sink cut below the last image's count and filled up again: RUN-176 (`98ba17e`) |
| C2, kill runs and `compare` remove whole directories | PROOF-997, PROOF-998 (`e6ccf89`) |
| N1, N2, tests that let a wrong implementation through | Rows 4, 5, 9 and 10 below |
| N3, the mark follows a link or waits for a FIFO | `kind::plain` before the mark; row 6 |
| N4, message for a second name | The message says to copy the file in its place |

## What each guard fails on

`plants/plants12.patch` puts the defects into the tree, `plants/run.sh` runs the guards. With no defect chosen (`p0`) only the test that needs a user other than root fails.

| Defect | Fails |
|---|---|
| 1. No comparison at a sync | `run-start`: `a_sink_of_another_length_ends_the_run_at_the_very_next_push_or_sync` (at a sync of `egress`) |
| 2. The same, for `dlq.bin` only | The same test (at a sync of `dlq`) |
| 3. `start`'s refusal leaves no mark | `a_sink_cut_below_the_last_image...`, `bytes_appended_to_egress_under...`, `no_image_counts_a_damaged_sink...` |
| 4. The export is compared by epoch id, not `state_root` | `an_export_of_another_state...` |
| 5. The mark is left after exit 74 as well | `a_file_that_cannot_be_read_at_the_end...` |
| 6. The mark is written without a look at `epochs.tsv` | `the_mark_is_written_through_no_link...` |
| 7. `compare` removes foreign files | `compare_refuses_a_scratch_directory...` |
| 8. A kill run removes foreign files | `a_kill_run_refuses_a_directory...` |
| 9. A life never compares its newest image | `a_life_whose_newest_image_is_damaged...` |
| 10. `makeable` does not ask the oracle | `a_world_too_large_for_the_oracles_table...` |
| 11. Memory is asked for before the restore's refusals | `limits`: `a_resume_is_checked_like_a_first_start...` |
| 12. No comparison before a push | `a_sink_cut_below_the_last_image...`, and in `run-start` the test of row 1 (at a push) |

**A gap found this way.** Once the comparison before a push existed, defects 1 and 2 passed every test: the push met the change first. `a_sink_of_another_length_ends_the_run_at_the_very_next_push_or_sync` now makes the change just before every sync in turn, where no push stands between it and the image. It replaces the push-only test of `cced5c0` and keeps its assertions.

`no_image_counts_a_damaged_sink...` waited until two readings of the images 100 ms apart agreed, which a slow disk can satisfy in mid-commit. It now waits for the line of epoch 5.

## Worth a look

- A killed `compare` inside `kill-<K>-<M>/killed/` leaves a `compare.tmp/` there, and PROOF-998 then refuses the next kill run of that name. It loses nothing, but its message says that no command makes this, which is not true there. Read, not run.
- The comparison costs one look at the file's length for each push and each sync. Its cost over a year was not measured.
