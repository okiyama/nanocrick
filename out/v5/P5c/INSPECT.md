# Inspection of lane P5c: `cc/v5-suites`, head `f316ee4d`

**Verdict: MERGE.** No blocking finding, and no real break: nothing that needs a B-number in `BREAKS.md`. Some clauses of lines marked `[x]` are held by no test (findings 1 to 4). The code does the right thing in each; I read it. Four places must follow when the lanes are joined; they stand under "Joining".

"Run" and "read" say how I know. Logs are in `P5c/inspect/logs/`, scripts in `P5c/inspect/`.

## Findings, by weight (none blocks)

1. **PROOF-1258, 1257: no test sees that a process with wrong outputs fails** (`src/proof/matrix.rs`, `enter`, assertion `processes-equal`). Run: with the result of that comparison thrown away, all 127 tests of `proof-matrix` and the 8 of `proof::matrix` stay green (`process-ignored.log`, `process-ignored-lib.log`). Comparing the processes with the first process instead of with the expected run is not seen either, by the two tests I tried. The author's plants for 1258 change only the list of partitions. The gap is older than the lane: `0076ca87` has the same code. Smallest change: a test that gives `enter` one process with another egress hash.
2. **PROOF-1269: no test I ran sees that two different runs are compared.** Run: with `limits` compared with itself in `determinism`, `limits::a_cell_and_a_process_and_two_processes_over_limits_pass` stays green. The comparing function itself is tested.
3. **PROOF-1293, "the sinks": only the egress is tested.** Run: a comparison of Y1 that is blind to the DLQ stays green in `a_killed_run_of_y1_with_another_limit_…_fails`.
4. **PROOF-1315: the design gives D35 two partitions; losing one is not seen.** Run, debug and release. `tests/alloc.rs` removes double ids before it compares the list.
5. **The floors of `release` and `long` are held by no test I ran.** Run: all six set to 1 at both scales, and `--lib`, `proof-kill` and `proof-evidence` stay green (`floors-1.log`, `floors-1.diff`). At `fast` a test holds them to within 2 of the half.
6. **Design §5.5 says too much.** "Every explicit plan over these streams splits the four operators": the first fixed plan has the partition `4`. Read. The partition of `Y1-aimed` is not tested either: with `4` in place of `3,1` its test is green (run).
7. Small, read: the comments on `LAST_OF_Y1` and `assertion::LIMITS` cite PROOF-1295 where 1293 is the line. `wrong_at_the_end` skips a field that the version does not have, without a word.

## What was asked

**1. Diff.** Read whole. Nothing under `crates/` or `conformance/`. Each change has its design text, its line and a citing test. What the two "WIP" commits call missing was done later, except that the README does not name the streams.

**2. The 16 lines.** Held: 1254, 1255, 1256, 1267, 1268, 1291, 1292, 1295, 1297, 1312, 1313. Held in part: 1257, 1258, 1269, 1293, 1315, as above.

**4. Green from the start.** All three can fail. Y1 without a stop is red when the limit never refuses; the name added to `the_schedule_over_year_…` is red when Y1 asks for the oracle too; `two_runs_of_limits_…` is red on the author's two plants (his log). It stays green when only the last root is compared, but the matrix test beside it is red there.

**5. Mutants.** 39 entries, 39 rows of §11.2, same order, same cases (compared by script). The author's log shows 39 killed. I ran six; all are red by the defect, the clean run green each time. One remark: `M-LIMIT-SET-AGAIN-REJECTED` dies because the engine forbids a reject by operator 2, not because a dead letter is seen. So I let `card.edge` dead-letter a repeated `LIMIT_SET`: K19 is red, "DeadLetters: required 0, found 2".

**6. Floors of `kills`.** The halves are right; I computed `long` again from its parts. Version 5 gives so few of the counts (at `release` 79 of 2,305) that the floors could be met without it. What protects version 5 is the exact count at `fast`: with its six conditional checks gone the suite's test is red ("floor 84, half of the evaluated 81"). At `release` and `long` only the unconditional checks would speak (read).

**7. Claims.** They hold. Leg: head `f316ee4d`, clean tree, 3,670 passed, 0 failed, 20 ignored, no backward clock step, so I did not repeat it. Names against the last leg of `0076ca87`, by my own script: none gone, 20 new, no other result. One is wrong: `cc/v5-change` does not touch `README.md` in its commits; its README text is a patch in `P5d/`.

## My plants

Each test was green without the plant. "Green" means in the tests I ran for it, not in the whole leg.

| Plant | Result |
|---|---|
| The last barrier of Y1 read with the fields of version 4 | red: "cycle_requests 2" |
| Six conditional checks of `kills` gone at version 5 | red in the `fast` suite (above); green in the Y1 test and the seeded test |
| No look at rest after the kills of Y1 | red: "suite kills … FAILED" |
| Y1 asks for the oracle too | red: "Y1-aimed" |
| One cell of version 5 missing | red: "suite matrix … FAILED" |
| The same, and the count not judged | red: the test counts the cells itself |
| Only the last state root compared | red in the test of a cell; green in `two_runs_of_limits_…` |
| Runner: a hang counted as a plain kill; another test's failure as a kill; a hang as silence | red, red, red |
| The limit never refuses | red in Y1 without a stop |
| A repeated `LIMIT_SET` dead-lettered by `card.edge` | red in K19 |
| D35 at the second record; D36 not judged | red, red, in debug and in release |
| **A process's wrong outputs ignored** | **green in the whole target** (finding 1) |
| **Processes compared with the first process** | **green** (1) |
| **`determinism` compares a run with itself** | **green** (2) |
| **Y1 blind to the DLQ** | **green** (3) |
| **D35 over one partition** | **green** (4) |
| **Floors of `release` and `long` 1** | **green** (5) |
| **Y1-aimed with the partition `4`** | **green** (6) |
| **Allocation harness, at four operators only: `card.issuer`, the record count, or the chunk length not judged** | **green, green, green.** I did not check whether rows at three operators cover the same judgements |

**The `1315` rows of `plants.log` are void.** They say "ok", but the switch I had put into `ops/limit.rs` allocates by itself, so that test was red for any name (`alloc-no-such-plant.log`). I ran them again without it; the table uses `alloc-plants.log`.

| Mutant I ran | Red in |
|---|---|
| `M-LIMIT-ISSUER-AT-VERSION-4` | K29: egress records, required 3, found 0 |
| `M-LIMIT-CHAIN-OF-THE-MANIFEST` | `tests/change.rs:240` |
| `M-LIMIT-SET-AGAIN-REJECTED` | K19: exit 70, `misplaced_reject` |
| `M-LIMIT-LEDGER-TOO` | the test of changed bytes: slot 3, byte 40 |
| `M-LIMIT-TAKEN-ENTRY` | K10: egress records, required 1, found 2 |
| `M-LIMIT-MEMORY` | Y1 killed: header of epoch 41, 6 egress records for 5. Y1 without a stop: green, so the silence is shown |

## Joining

| Merged into `f316ee4d` | Conflicts |
|---|---|
| `5306eee0` (`cc/v5-change`) | none |
| then `e09a6038` (`cc/v5-m3`) | `gym/card-year/tests/proof-evidence/mutants.rs`, one comment. Keep this lane's side and write "The rows of the tables" |

In the merged tree `--lib`, `alloc`, `proof-change`, `proof-evidence`, `proof-kill` and `proof-matrix` are green (`merge-tests.log`). `proof-specs.md` was compared id by id: none lost, none changed differently by two sides. These merge cleanly and are then wrong or behind:

1. **`M-LIMIT-CHAIN-OF-THE-MANIFEST`.** The design names the test of PROOF-1303, which comes with `cc/v5-change`. In `mutants/mutants.txt` the entry's `test` line becomes `test nc-gym-card proof-change a_life_of_the_version_before_has_three_operators_and_one_of_version_5_has_four`. In `tests/proof-evidence/mutants.rs`, `killer`, the arm `ASSEMBLED_CHAIN` becomes `alone("proof-change", …)` with the same name. `P5c/limit_mutants.py` likewise. In the merged tree that test is green clean and red on the mutant (`merge-chain.log`), so the mutant is killed there.
2. **README, line 132**: "from the 52 of its rows to 114; the 62 new ones … in two parts". It is 153, 101 new, three parts.
3. **README, line 182**: "Of the attack suites `oracle` and `invariants` run them", and "Nothing compares the lives of a year that changes its rules". `P5c/docs.py ROOT readme` works on the merged tree, but after it `P5d/readme-m3.patch` no longer applies there (tried). Write this passage by hand from both.
4. **`BREAKS.md`, *Surviving mutants***: "The list has held 114 since `382b487f`". Add: 153 since `d969597a`; the 39 killed at `263e4d77`; `M-LIMIT-MEMORY` passes its case without a stop.

## Not verified

- `long` of any suite. `kills`, `matrix` and `determinism` at `release`: the author's logs only.
- The list of 153 as a whole; 33 of the 39 (author's log).
- The whole leg and release `settle` (logs read); the workspace and the other gates; the merged tree beyond the targets named.
- That the tests were red before the code: the laptop's log only (24 failed).
- Items 1 to 4 under "Joining" as finished edits; for item 1 I ran the test on the mutant, not the changed list.
