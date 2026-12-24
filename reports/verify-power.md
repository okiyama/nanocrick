# Are the answers to `code-power2.md` closed? (commit `95d8264`)

8 findings in scope (B1 to B4, N1, N3, N4, N6): **8 closed, 0 not closed, 0 read only, 0 not reached**. N2 and N5: left open by the authors, not looked at.

**How it was run.** Copy: `~/projects/card-year-run/scratch/verify-power/`. All plants are switches in one debug build, chosen by the variable `PLANT`; they are in `runs/plants.diff` there (`patch -p1` on the commit).
I wrote them from the text of the report and did not open its author's `plants.diff`, so they are equivalents and not the same lines.
Commands: `PLANT=<name> cargo run -p nc-gym-card --bin card-year -- attack power|sim --scale fast` and `PLANT=<name> cargo test -p nc-gym-card --test proof-sim [filter]`.
Outputs: `runs/<suite or test>-<plant>.txt`. Only `fast` was run. The sources of the copy are back at the commit (`diff -r` against a fresh export is empty) and `target` is deleted.

## Without a plant

| Run | Sources as committed | Build with the switches, none on |
|---|---|---|
| `attack sim --scale fast` | exit 0, `cases: 323 passed, 0 failed` | exit 0, the same counts |
| `attack power --scale fast` | exit 0, `cases: 5701 passed, 0 failed` | exit 0, the same counts |
| `--test proof-sim`, whole | not run | 119 passed, 0 failed, 2 ignored |

## Findings

`exec.rs` is `crates/nanocrick-core/src/pipeline/exec.rs`; the other files are under `gym/card-year/src/proof/`. Every suite run in the table under a plant ended with exit 1 unless it says otherwise.

| Finding | Plant | Run | Decisive output | Verdict |
|---|---|---|---|---|
| **B1** | `no-dlq-sync-multi`: `exec.rs`, `flush_sync`, more than one stage: at a commit the DLQ is asked for its length and not synced | `power` | `4656 passed, 1045 failed`, 387 lines with `NC-E-SINK-SHORT`; also `a run without a cut makes 133 calls in the partition [2, 1] and 141 in one stage` | **closed** |
| | `no-egress-sync-multi`: the same for egress | `power` | `3660 passed, 2041 failed` | |
| **B2** | `no-dlq-sync-restarted-later`: `exec.rs`, after a restore every commit but the first skips the DLQ sync; the sync at the end of the stream stays | `power` | `5145 passed, 461 failed`, first `hostile-short:cut-from-1:60:mixed-2 … NC-E-SINK-SHORT … DLQ holds 11 records, committed offset is 12` | **closed** |
| **B3** | `m-dlq-durable`: `power/model.rs`, `LostSink::push` makes a push to `dlq.bin` durable at once | `power` | 5,701 cases pass, suite FAILED: `no power cut of the sweep did this: DLQ records lost` | **closed** |
| | `m-dlq-durable,no-dlq-sync`: the same with an engine that syncs the DLQ at no commit | `power` | 5,408 cases pass, suite FAILED with the same line | |
| | `m-sinks-durable`: both sinks | `power` | FAILED: `egress records lost` and `DLQ records lost` both unmet | |
| **B4** | `s-dir-not-written`: `sim.rs`, `flip_in_directory`, the flipped file is not written back for `older` and `newer` | `sim` | `321 passed, 2 failed`: `short:directory:older: flip in a run directory older: planned and did not land`, and the same for `newer` | **closed** |
| **N3** | `s-no-tails`: `sim.rs`, `append_tails` adds nothing | `sim` | `311 passed, 12 failed`: `sinks-unchanged: bytes in egress and DLQ before (28416, 0) … required the same, and a record or more in each` | **closed** |
| | the same with `refusal-empties-dlq` (`exec.rs`: a refused restore truncates the DLQ to 0) | `sim` | 12 failed. With the tails in place `refusal-empties-dlq` alone fails 12 too: `before (29184, 128), after (29184, 0)` | |
| | `p-no-dlq-tail`: `power/model.rs`, `append_durable` returns silently for the DLQ | `power`; test | `power` **passes** (exit 0, 5,701). Test `a_restarted_run_is_cut_from_the_start_over_the_restore_and_the_cutting_of_both_tails_to_the_end_of_the_stream` FAILED | |
| **N4** | none: the counts are now apart | `sim` | `torn write: 28 … landed`, `torn write without a trace: 74`, `torn header: 37`, `torn header without a trace: 17` | **closed** |
| | `t-null-writes`, `t-null-headers`: `sim/cases.rs`, each planned tear is made after 0 bytes under its old id | `sim` | 323 cases pass, suite FAILED: `torn write: 0 show in the file and 102 left no trace; required one in 8 to show`; for headers `0 … and 54 … one in 3` | |
| | `t-null-shown`: `sim/judge.rs`, `tear` calls a tear without a trace a real one | `sim`; test | `sim` **passes** (exit 0). Tests `a_tear_shows_only_in_a_file_that_is_neither_the_whole_one_nor_the_one_before` and `a_tear_without_a_trace_is_judged_and_counted_apart_and_still_fills_the_plan` FAILED | |
| **N1** | `p-calls-60`: `power.rs`, `uncut`, the last 40 % of the calls dropped | `power` | 4,389 cases pass, suite FAILED: `the calls of the run from epoch 0 hold 5 complete commits, required those of the epochs up to 9` | **closed** |
| | `p-restart-cut-before-commit`: `power.rs`, `restarted`, calls kept only up to the first commit | `power` | 3,776 cases pass, FAILED: `… from epoch 1 hold 0 complete commits …` | |
| | `p-restart-both-from-1`: `power.rs`, `restart_positions` returns `[1, 1]` | `power` | FAILED: `the restarted runs start from the epochs [1, 1], required [1, 5]` | |
| | `s-log-60`: `sim/cases.rs`, `reference`, the last 40 % of the log of `short` dropped | `sim` | 241 cases pass, FAILED: `the log of the run without faults shows commits up to epoch Ok(5) and does not end with a sync, required complete commits up to 9` | |
| **N6** | `no-final-sync`: `exec.rs`, END_OF_STREAM flushes without a sync | `power` | 5,619 cases pass, FAILED: `the calls of the run from epoch 0 do not end with the syncs of egress and DLQ` | **closed** |
| | the same | `sim` | `sim` **passes** (exit 0, 323): it does not look at this sync. PROOF-850 asks it of `power` only | |
| N2, N5 | | | | left open by the authors |

## Could the new checks pass wrongly?

I tried three more plants on the answer to N1. All were noticed.

| Plant | Result |
|---|---|
| `p-drop-pushes`: pushes missing from the list of calls, each commit still whole | `power`: 721 cases fail |
| `s-log-writes-only`: opens, reads, lengths and existence checks missing from the log of `short` | `sim` FAILED (`the log has an operation after the restore and before the first commit`); test `a_crash_is_planned_after_every_operation_of_the_log_reads_and_opens_included` fails |
| `s-restart-ops-half`: half of the operations of a restarted run in `sim`, which only `release` and `long` attack | two tests fail; the suite was not run at those scales |

Limits of the answers, none of them a finding that stays open:

- **`sim` alone still passes with `no-dlq-sync-multi` and `no-dlq-sync-restarted-later`** (exit 0, 323 cases each). `power` is the one suite that sees these two engines.
- **B1, by reading only.** Each call number is cut in one of the four partitions (`k mod 4`). That the others behave alike there rests on PROOF-846, which compares the method and path of each call but not offset, length or bytes. I have no plant that gets through.
- **N3 and N4 rest on tests in one place each**: the DLQ tail of `power` and the sorting of tears are not noticed by the suites themselves (the two rows above that say `passes`).

## Questions

None. Every requirement line I needed (PROOF-291, 349, 771 to 774, 776, 845 to 851) had one reading for these plants.
