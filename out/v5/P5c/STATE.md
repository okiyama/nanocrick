# Lane P5c (attack suites of rules version 5): state at the move

Branch `cc/v5-suites`, started at `0076ca87`. The brief of the lane is plan section "P5c: suites" (`out/v5/`), its ids are PROOF-688 to 691, its next free break number B-112 (P5d may take the same). Neither was used: no break was found yet.

## Commits

| Commit | What |
|---|---|
| `c9581c38` | design §5.5: the streams of version 5 in `kills` |
| `c0b82e66`, `783cfbc5` | seams without behaviour, so that the new tests compile |
| `f75d6279` | the tests alone |
| `6d5ae33c` | design §11.2: the word `applied-version` |
| `d969597a` (WIP) | the code, with the 39 entries of `mutants.txt` |
| `5d95d131` (WIP) | floors of `kills`, and two counts of older tests of `matrix` |
| `693eb48d` | the markers of 8 lines |
| `466650dd` | the marker of PROOF-1315 |
| `263e4d77` | the markers of 1267, 1291, 1292, 1293, 1295; the head |

"WIP" in the two messages says only what had not been run when they were made; the text below is newer.

## Evidence

- **Red:** `logs/red-own.log`, the tests of `f75d6279` in a clone at `6d5ae33c`, without the code: 24 tests failed, each for the reason meant. Three new tests were green from the start, because they ask something of code that was there: `the_limit_case_y1_without_a_stop_…` (1313), `limits::two_runs_of_limits_…` (1297, `determinism`) and the added name in `the_schedule_over_year_keeps_…` (1293). Only their plants defend them.
- **Green in the clone with the code:** `logs/green-own.log`, lib 43 passed. `the_suite_kills_passes_at_scale_fast_…` failed on the old floors, and two older tests of the matrix (`a_missing_golden_…`, `a_stream_of_the_matrix_that_ends_with_an_error_…`) counted 24 cases for every stream. `5d95d131` corrects the three. That run was cut off at 250 s, in the middle of `proof-matrix`.
- **Suites:** `logs/suites1.log`, release build of the code at `d969597a`, all passed: `kills` 18 cases in 1.4 s at `fast` and 112 in 17.6 s at `release`; `matrix` 124 in 6.6 s and 639 in 19.4 s; `determinism` 7 in 0.6 s and 11 in 1.5 s. The machine was busy (load 7 to 19).
- **Plants:** `logs/plants-1.log`, 29 of 29 red. The run was cut off at its limit in the closing pass without a plant; the opening pass had all 21 tests green.
- **Green at the head** (`693eb48d`, only markers came after): `logs/green2.log`, 1,153 passed, 0 failed: `proof-matrix` 127, `proof-kill` 20, lib 965, `alloc` 8 in debug and 2 in release, and the tests of this lane in `proof-evidence` and `proof-compare`. This is not the whole leg.
- **Plants, second half:** `logs/plants-2.log`, 24 of 24 red, all 21 tests green before and after. No run spanned a suspend (18 before and after each, `logs/turn.txt`).

## My list of open lines against the plan's

They agree: 16 lines, PROOF-1254 to 1258, 1267, 1268, 1269, 1291, 1292, 1293, 1295, 1297, 1312, 1313, 1315. 1253 and 1314 are `[x]` already. 1298 to 1311, 1316 and 1317 are lane P5d's. 

**14 are `[x]`; PROOF-1312 and 1313 are `[ ]`**, because no mutant has run yet. Their tests are green and their five plants red, so they close when the 39 are killed and Y1 without a stop passes on `M-LIMIT-MEMORY`. A line may be `[x]` only when its plant at version 5 turned its test red; `docs.py ROOT close N,N` sets markers. `docs.py ROOT readme` writes the paragraph of `README.md`: not done, because the closing merge of version 4 (`cc/v5-m3`) edits that file. Do it when that merge is in.

| Line | Test (written) | Plant (written, in `plants.py`) |
|---|---|---|
| 1254 | `proof-matrix` `from_version_5_on_the_full_matrix_…` | PARTITION-GONE, RINGS-OF-ONE-STAGE |
| 1255 | `proof-matrix` `from_version_5_on_the_fast_matrix_…` | PARTITION-GONE, OTHER-CORNERS, VERIFIED-SPLIT |
| 1256 | `proof-matrix` `a_stream_of_version_5_with_another_number_of_cells_…` | COUNT-21, COUNT-60 |
| 1257 | lib `a_cell_over_limits_whose_export_has_another_count_…` | SEPARATE-SPLIT, MATRIX-BLIND, MATRIX-BLIND-EPOCHS |
| 1258 | `proof-matrix` `the_partitions_of_version_5_that_run_as_processes_…`, `limits::a_cell_and_a_process_and_two_processes_…` | PROCESSES-TWO, PROCESS-OTHER |
| 1267 | lib `from_the_scale_release_on_limits_…`; `proof-kill` `the_fixed_plans_and_a_seeded_schedule_over_limits_…` | SEEDS-2, SEEDS-AT-FAST, KILLS-24 |
| 1268 | `proof-matrix` `each_scale_of_the_matrix_adds_streams_…` | MATRIX-WITHOUT, MATRIX-NOT-AT-FAST |
| 1269 | `proof-matrix` `each_scale_of_determinism_…` | DETERMINISM-WITHOUT |
| 1291 | lib `at_every_scale_y1_…`; `proof-kill` `a_run_killed_around_a_count_and_its_reset_…` | Y1-FIXED-GONE, Y1-AT-FAST-GONE, KILL-1-LATE to KILL-4-LATE |
| 1292 | lib `the_kills_over_each_stream_of_rules_version_5_…` | Y1-AS-4, LIMITS-AS-4, NO-LINES-OF-5 |
| 1293, 1295 | lib `a_killed_run_of_y1_…`, `a_finished_schedule_over_year_…`, `the_schedule_over_year_keeps_…` | NO-LAST-…, ONLY-TOO-…, Y1-NOT-COMPARED, ENDS-NOT-OWED, Y1-NOT-OWED, Y1-NOT-KEPT |
| 1297 | lib as 1257; `proof-matrix` `limits::two_runs_of_limits_…` | MATRIX-BLIND, DETERMINISM-BLIND-DIGEST, DETERMINISM-BLIND-ROOT |
| 1312 | `proof-evidence` `the_list_holds_each_mutant_of_the_request_limit_…`, `the_rows_of_the_mutants_of_the_request_limit_…` | ENTRY-GONE, ENTRY-OTHER-CASE, ENTRY-OTHER-CHANGE; and the 39 mutants themselves |
| 1313 | `proof-compare` `the_limit_case_y1_without_a_stop_…`; `proof-evidence` `each_mutant_that_decides_from_its_own_memory_…` | SILENT-GONE, NEVER-RESET |
| 1315 | `alloc` `each_defective_subject_…` (debug), and the ignored `scale_release_…` test (release) | LIMIT-NOT-JUDGED, THREADS-NOT-JUDGED, NAMES-SHIFTED |

## Not begun

1. **The 39 mutants against their tests.** All 39 were *built* once in the clone (`logs/pre-build.log`), none has been *run*. First run `pre.py` (one program each, about 10 minutes, it tells quickly which entry is not killed), then the official runner: `cargo test -p nc-gym-card --test proof-evidence -- --ignored --exact mutants::the_mutants_of_rules_version_5_are_killed --nocapture` (about 39 times 80 s). Only the 39 (recommendation 12); the whole list of 153 is for C5.
2. Recommendation 3 is settled by measurement: `limits` adds 28 cases and a few seconds to `matrix --scale fast`, far below two minutes, so it stays at every scale and no text changes.
3. PROOF-1315 is closed: `logs/green2.log` has the ignored `scale_release_…` test green in a release build. The three plants were tried in debug only.
4. `docs.py . close` for the rest and `docs.py . readme`, then the whole leg at the head, names compared with the 3,651 of `out/v5/m2/logs/leg2.log` (this laptop; `names.py OLD NEW` beside it), `settle` in release (208), the suites `kills matrix determinism invariants oracle` at `fast` and `release`, and `FOR-INSPECTOR.md` (model: `out/v4/step3/FOR-INSPECTOR.md`).

## What the code does not say by itself

- **Stages.** `card.edge, card.network, card.limit, card.issuer` are four at version 5, three below. Everything that named `[3]`, `[2,1]`, `[1,1,1]` outright had to learn the version: `matrix::cells`, `process_partitions`, `separate_topology`, `wrong_cell_count`, `kills::survivor_0_plans`, `kills::one_at_a_time`, and the harness of `tests/alloc.rs` (names and logs; its 48 cases stay at three). A partition of three over a stream of version 5 is refused by the engine. `wrong_cell_count` has its numbers written down on purpose: it guards `cells`.
- **Version of a stream in `kills`.** `rules_version(stream)` is the one place. P2, F0, L26 and Y1 are worked examples and no fixtures, so they are named there.
- **The first kill of `Y1-aimed`** is at a TICK in the middle of a day, 8 February 11:00, under the barrier of epoch 40. `plans_around` takes "the record before the CHECKPOINT" and cannot name it, so `limit_plans` looks for the two TICKs by their time in the records of the example. Survivors: 39, 40, 41, 42.
- **`wrong_at_the_end`** read its fields at version 4. With that, `wire::field` finds no `cycle_requests`, and `?` inside `filter_map` skips the value silently: the check would pass blindly. It takes the version of the stream now.
- **Batches.** The engine runs each operator of a stage over the whole batch before the next one. So `card.limit` does not see what `card.issuer` wrote for an earlier record of its batch. Three mutants need it (taken log entry, requests of the window, count in own memory) and so keep a `static` of their own, keyed by the hour. Everything settlement wrote at a TICK is safe to read, because a batch ends there.
- **Reading foreign bytes** in a mutant of `card.limit`: `slot.with_owned(u64::MAX)`. The LEDGER mutant writes through `slot.as_ptr()`, as many slots on as there are accounts, and is meant for the single-step test of §9.6, which calls the operator over a real table.
- **A limit of 0** is refused twice in `card.edge`, by the amount check and by the limit check; its mutant must span both.
- **Mutant words.** `REQUIRED` has two more, `card.limit` and `applied-version`. The second must not begin with `run-`: a test holds those words to an exact set.
- **A decision to look at.** Design §11.2 gives the last mutant (the chain is built for the manifest's version) to "the test on the assembled chain in §9.7", PROOF-1303 of lane P5d. That test was not there, so the entry names `change the_assembled_chain_has_three_operators_for_version_4_and_four_for_version_5` of `tests/change.rs`. When P5d is merged, point the entry, `ASSEMBLED_CHAIN` in `tests/proof-evidence/mutants.rs` and `limit_mutants.py` at theirs if theirs is better.
- The comment "The rows of the three tables" stood over `HOLD_MUTANTS` by mistake; it stands over `rows()` now.

## Scripts in this directory

`limit_mutants.py` (the one source of the 39: `entries` prints `mutants.txt`, `rows` the table of the test), `code.py ROOT` (the code over the commit of the tests; applied already), `docs.py`, `plants.py CLONE apply|run [NAME..]` (a clone with the code; its runner is `out/v4/L4b/plants4.py`), `turn-plants.sh 1|2`, `pre.py CLONE TARGET build|run [IDS]`, `red.sh`, `green1.sh`, `held.sh NAME LIMIT COMMAND` (lock, log, line in `logs/turn.txt` with head and suspends), `commit.sh` (message on stdin, `FILES=`).

**Paths of this laptop:** `/home/julian/Projects/…` in every script (on the other machine `~/projects/…`), the lock `/home/julian/Projects/machine.lock`, and the scratch named in `scratch-dir.txt`, with the clones `w` (code) and `p` (code and plants) and their builds `t` and `pt`. Nothing in it is needed: `git clone` of the branch's head, and `plants.py CLONE apply`, make them again.

Build before every run: `CARGO_BUILD_JOBS=4 cargo test --no-run -p nc-gym-card`.
