# Rules version 5 in the suites `matrix`, `kills`, `determinism`, `mutants` and the allocation test

Branch `cc/v5-suites`, worktree `/home/julian/projects/nanocrick-v5-suites`, from `0076ca87`, head `f316ee4d`. Not pushed. Nothing under `crates/` or `conformance/` is changed (`git diff --name-only 0076ca87 f316ee4d -- crates conformance` prints nothing).

**All 16 requirement lines of the lane are `[x]`. 39 of 39 mutants are killed. No break was found:** B-112 was not taken, and none of PROOF-688 to 691 is used.

The code was written on a laptop, up to `263e4d77`. This page separates what was run again on the main PC from what is known from the laptop's logs only. `f316ee4d` changes two markers in `proof-specs.md` and nothing else.

Commands are run from the worktree. `P` stands for `/home/julian/projects/nanocrick-notes/out/v5/P5c`, and the logs of the main PC are in `P/logs/main-pc/`.

## The commits

| Commit | What |
|---|---|
| `c9581c38`, `6d5ae33c` | design §5.5 (streams of version 5 in `kills`) and §11.2 (the word `applied-version`) |
| `c0b82e66`, `783cfbc5` | seams without behaviour, so that the tests compile |
| `f75d6279` | the tests alone |
| `d969597a` | the code and the 39 entries of `mutants.txt` |
| `5d95d131` | floors of `kills`; two older tests of the matrix counted 24 cases for every stream |
| `693eb48d`, `466650dd`, `263e4d77` | markers of 14 lines |
| `f316ee4d` | markers of PROOF-1312 and 1313 |

"WIP" in the titles of `d969597a` and `5d95d131` says that they had not been run when they were made.

## The lines and their plants

| Line | Plants |
|---|---|
| 1254 | PARTITION-GONE, RINGS-OF-ONE-STAGE |
| 1255 | PARTITION-GONE, OTHER-CORNERS, VERIFIED-SPLIT |
| 1256 | COUNT-21, COUNT-60 |
| 1257 | SEPARATE-SPLIT, MATRIX-BLIND, MATRIX-BLIND-EPOCHS |
| 1258 | PROCESSES-TWO (two tests), PROCESS-OTHER |
| 1267 | SEEDS-2, SEEDS-AT-FAST, KILLS-24 |
| 1268 | MATRIX-WITHOUT, MATRIX-NOT-AT-FAST (two tests) |
| 1269 | DETERMINISM-WITHOUT (two tests) |
| 1291 | Y1-FIXED-GONE, Y1-AT-FAST-GONE, KILL-1-LATE, KILL-2-EARLY, KILL-3-LATE, KILL-4-LATE |
| 1292 | Y1-AS-4, LIMITS-AS-4, NO-LINES-OF-5 (two tests) |
| 1293, 1295 | NO-LAST-LIMIT, NO-LAST-COUNT, NO-LAST-NEXT, ONLY-TOO-LOW, ONLY-TOO-HIGH, Y1-NOT-COMPARED |
| 1293 | ENDS-NOT-OWED, Y1-NOT-OWED, Y1-NOT-KEPT (two tests) |
| 1297 | MATRIX-BLIND, DETERMINISM-BLIND-DIGEST, DETERMINISM-BLIND-ROOT |
| 1312 | ENTRY-GONE, ENTRY-OTHER-CASE, ENTRY-OTHER-CHANGE; and the run of the 39 |
| 1313 | SILENT-GONE, NEVER-RESET; and the run of `M-LIMIT-MEMORY` |
| 1315 | LIMIT-NOT-JUDGED, THREADS-NOT-JUDGED, NAMES-SHIFTED |
| 459 at version 5 | PLANS-OF-THREE |

**53 of 53 rows red on the main PC** (`plants.log`), each with the message of its test beside it; the 21 tests were green before and after. None failed by a time limit. To repeat: clone the branch, `python3 P/plants.py CLONE apply`, `python3 P/plants.py CLONE run`.

## The 39 mutants

`cargo test -p nc-gym-card --test proof-evidence -- --ignored --exact mutants::the_mutants_of_rules_version_5_are_killed --nocapture`, at `263e4d77`: **39 killed, 0 survived, 0 broken**, 2,387.30 s (`mutants.log`). The runner first asks for a green fast tier over the copy without a change, and builds every mutant from nothing. It ends with "M-LIMIT-MEMORY silence over the blind spot shown": Y1 without a stop passes on that mutant.

Each was also run by itself against its named test, to read why it fails (`pre.log`, 44 s for all; `python3 P/pre.py CLONE TARGET build`, then `run`). Every named test was green without the mutant. To know of:

- **`M-LIMIT-ISSUER-AT-VERSION-4`**, which the plan feared might change nothing, fails K29 on the number of egress records.
- **`M-LIMIT-SET-AGAIN-REJECTED`** fails K19 because the run ends with exit 70, before any value is compared.
- **`M-LIMIT-MEMORY`**: the killed run fails at the image the third kill leaves (epoch 41): its header names 6 egress records where the reference has 5, and another state root (`memory.log`). So it is the defect that is seen, and no time limit.
- **`M-LIMIT-CHAIN-OF-THE-MANIFEST`** names the test `the_assembled_chain_has_three_operators_for_version_4_and_four_for_version_5` of `tests/change.rs`. The design gives it to "the test on the assembled chain in §9.7" (PROOF-1303, lane `cc/v5-change`). When that lane is joined, the entry, `ASSEMBLED_CHAIN` in `tests/proof-evidence/mutants.rs` and `limit_mutants.py` may have to follow.

## Floors of `kills`

Half of what is evaluated, rounded down. The counts that the comment in `scale.rs` states came out the same on the main PC (`suite-kills-fast.log`, `suite-kills-release.log`):

| Assertion | Evaluated, `fast` / `release` | Floors `fast`, `release`, `long` |
|---|---|---|
| survivor's ingress offset | 173 / 2305 | 86, 1152, 5212 |
| survivor's header equals the reference | 173 / 2305 | 86, 1152, 5212 |
| no image for survivor 0 | 29 / 132 | 14, 66, 207 |
| resumed at the survivor's offset | 169 / 2005 | 84, 1002, 4440 |
| first epoch after the survivor | 78 / 1163 | 39, 581, 2247 |
| a life resumed above record 0 | 11 / 100 | 5, 50, 211 |

`long` is computed, not measured.

## The runs on the main PC

i5-12600K, WSL 2, `rustc 1.99.1 (58cf8f9c3 2026-10-13)`. All under the machine lock; other agents were compiling. Load is the one-minute value at the start.

| Run | Command | Head | Result | Time | Load |
|---|---|---|---|---|---|
| whole leg | `cargo test -p nc-gym-card -p nc-gym-card-oracle --no-fail-fast` | `f316ee4d` | **3,670 passed, 0 failed, 20 ignored** | 927.6 s (sum of cargo's lines) | 10.2 |
| settlement, release | `cargo test --release -p nc-gym-card --test settle` | `f316ee4d` | 208 passed | 3.4 s | 8.8 |
| suites, both scales | `cargo run --release -p nc-gym-card --bin card-year -- attack SUITE --scale SCALE` | `f316ee4d` | all passed, below | below | 9.3 to 10.9 |
| the same suites, before | the same | `263e4d77` | all passed, the same numbers of cases | `turn-1.txt` | 8.1 to 12.4 |
| the 39 mutants | above | `263e4d77` | 39 killed | 2,387.3 s | 8.6 |
| the 53 plants | above | `263e4d77` | 53 red | 381 s | 9.1 |

| Suite at `f316ee4d` | `fast` | `release` |
|---|---|---|
| `kills` | 18 cases, 6.3 s | 112 cases, 85.3 s |
| `matrix` | 124, 15.9 s | 639, 41.1 s |
| `determinism` | 7, 1.9 s | 11, 12.0 s |

Times without a line of cargo's are differences of `/proc/uptime`. They were taken beside compiling neighbours, so they are no measurement: `kills` at `release` took 42.0 s the first time.

The whole leg was built after `cargo clean`. Names against the last leg of `0076ca87` on the laptop (`../m2/logs/leg2.log`: 3,651 passed, 19 ignored), with `../m2/names.py`: none gone, 20 new (19 that run, 1 ignored), no other result. Settlement: the same 208 names.

`~/projects/clock.log` shows no backward step from 17:24 to the end of the last run. During the last runs it shows the clock being slewed by up to 2 per cent, which moves no file time backwards.

Logs: `mutants.log`, `pre.log`, `plants.log`, `memory.log`, `suite-*.log`, `turn-1.txt` (head `263e4d77`); `final/` and `turn-2.txt` (head `f316ee4d`).

## Not verified

- `long` of any suite, and so the floors of `long`.
- The whole list of 153 mutants. Only the 39 of the request limit were run.
- The six remarks "The invariant checker misses it" in the table of §11.2. The runs above show that each mutant fails its case, not what `check` alone says of it.
- That the tests were red before the code: known from the laptop's `logs/red-own.log` (24 failed). Three new tests were green from the start, because they ask something of code that was there; only their plants defend them: `the_limit_case_y1_without_a_stop_...`, `limits::two_runs_of_limits_...` and the name added to `the_schedule_over_year_keeps_...`.
- The plants of PROOF-1315 in a release build: tried in debug only.
- The other ignored tests of the leg; of the 20 only the run of the 39 mutants was started on the main PC. The laptop ran the `scale_release_...` test of the allocations in release (`logs/green2.log`).
- The suites `invariants` and `oracle` as commands. The plan lists them for this lane; its code does not touch them.
- The workspace build and the other legs of the gate.

## Left for the joining

- `gym/card-year/README.md` says nothing of these suites at version 5. `python3 P/docs.py ROOT readme` writes the sentences; it looks for a sentence of this branch's README, which the closing of version 4 may have changed.
- `BREAKS.md`, *Surviving mutants*, still says that the list holds 90. It holds 153 here (version 4 brought 24, version 5 39).
- `scale.rs`, `README.md` and `proof-specs.md` are shared with `cc/v5-change`.
