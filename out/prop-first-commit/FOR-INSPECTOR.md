# For the inspector: prop-first-commit (B-072)

Branch `claude/prop-first-commit`. The proposal answers one finding: after a kill (or a failed sync) and then a loss of power, both savepoint images can be gone. The decision is `docs/intent/core/state/decisions/first-commit-after-restore.md`, option E: a target whose content the store does not know is replaced through `target.tmp` and a rename, never overwritten.

## Commits

| Stop | Commit | What |
|---|---|---|
| A, design | `e45e483`, `e2d9633` | Decision, design, lines; then the answers to `m-prop-first-commit-A.md` |
| B, tests | `58adaf3`, `14e7255` | Power-cut tests; commit-form and simulator tests |
| C, code | `27c2523` | Engine, simulator check, changelog **and** the card year's part in one commit. It is the coordinator's snapshot, already pushed, so it was not split. Its message says untested; it has been tested since, and nothing under `crates/*/src`, `gym/*/src` or `conformance/` changed after it |
| B, addition | `b6c916b` | A sync that fails halfway, in every power-cut case |
| C | `6036edf`, `eba473b` | Decision, changelog and engine-design text; the lines marked `[x]` |
| C, callers | `a16f3ca` | Two counts of the old commit left in `tests/proof-sim.rs` and `tests/proof-sim/power.rs`: 19 calls of a restart are 17, 11 of its first commit are 9 |
| C, after `INSPECT.md` | `fbdc04a` | Finding 0a: 32 crash cases in restarted runs, 15 + 17 |
| C, after `INSPECT.md` | `b2429ab`, `c2087f2` | Finding 0b: the test of `NC-GYM-CARD-PROOF-486` runs on the logs of two real restarts. What makes it fail: the table in `REPORT.md`, *The findings of the inspection* |

To read the engine change alone: `git diff 14e7255 HEAD -- crates/nanocrick-core/src`.

## The findings of inspection A

| Finding | Closed by |
|---|---|
| B1, 138 had no line for its test | `NC-CORE-STATE-140` to `142`, tables in state-design §5.2, `tests/power_cut.rs` |
| B2, removing the target before the rename passed | 021 allows only `exists` and the `rename` on the target's path; 139 demands the bytes held before; planted defect `removefirst` |
| B3, unknown content defined twice | One positive definition in 021 and design §5 step 2; `commit_form.rs` runs each way to be known and unknown |
| B4, sink names | 138 speaks of `Store::open`; design §5.1 and the decision's Limits say the sinks are not covered |
| B5, 137 and STOR-078 accepted a stale fallback | Both ask for the *last attempted* commit, to the other file and completed; STOR-079 has the second log |
| Forks F1 to F3 | `Store::open`; the `rename` included; in place again after a completed commit |

## Assertions and what makes each fail

`evidence/planted-defects.py` patches the store so that `NC_MUT=<name>` switches a defect on; `evidence/planted-defects.log` is the run. The patch is not in the branch.

| Defect planted in the real store | `power_cut` | `commit_form` | `storage` |
|---|---|---|---|
| `inplace`, the engine before the repair | fails | fails | fails |
| `removefirst`, target removed before the rename | fails | fails | fails |
| `nodirsync` | fails | passes | fails |
| `notmpsync`, no sync of `target.tmp` | fails | fails | fails |
| `advance`, a failed commit counts as the latest | fails | fails | fails |
| `nosync1`, no sync before the header in place | fails | passes | passes |
| `nosync2`, no closing sync in place | fails | passes | passes |
| `keepcache`, a failed commit keeps its leaf cache | **passes** | fails | fails |

- `keepcache` breaks the rule (021, 137) but loses nothing under the loss model: the failed pages stay in the dirty set and are written again. So only the form tests can see it.
- `removefirst`, `notmpsync` and `nodirsync` under `power_cut` show `FAILED` lines but no summary line where the 300-second limit of the run cut them off.
- The simulator reports `inplace` by itself: `restore_bit_flip_scenarios` fails with "in-place commit of /sim/sp.b: no commit came before it in the run" (STOR-078). `image_bit_flip_sweep` passes with it, and `torn_header_sweep` did not end within 130 s.
- STOR-078 alone: six hand-written logs that break it and two sound ones, `tests/sim.rs`.
- The defective stores of design §5.2 are also a permanent test, `the_power_cut_test_reports_each_defective_store`.

## Where to look hardest

1. The assumption that a later successful directory sync covers a failed one (decision, Limits). If Julian does not accept it, the restored image has to be treated as unknown too: a second whole image per restart.
2. A failed `sync_data` is modelled as writing nothing, or every second dirty page beginning with the second. Other subsets are not made.
3. The loss model keeps a 4 KiB page whole. Torn pages are not combined with lost writes.
