# The gaps of the inspection of `cc/v5-suites`, closed

Branch `cc/v5-suites`, worktree `~/projects/nanocrick-v5-suites`, from `f316ee4d`, head `fb17d0e4`. Not pushed. Tests, one sentence of design and comments: no behaviour of the program is changed, nothing under `crates/` or `conformance/`, no requirement line and no marker, and `README.md`, `BREAKS.md` and `mutants.txt` are untouched.

Each test was green without the plant and red under it, in a debug build. The messages are shortened; the whole ones are in `logs/main-pc/fixes/plants-first.log`, `plants-1.log`, `plants-2.log`, `plants-3.log` and `plants/`.

| Point | Test | Red under | Message | Commit |
|---|---|---|---|---|
| 1. PROOF-1257, 1258 | `proof::matrix::tests::a_process_with_another_egress_than_the_expected_run_is_a_failed_case_also_when_every_process_has_it` | PROCESS-FAILURE-IGNORED | `[true, false, false]`: (passed, failed) is (3, 0), not (2, 1) | `640bee55` |
| 1. the same | `limits::processes_over_limits_that_agree_with_each_other_and_not_with_the_separate_run_fail` (`proof-matrix`) | PROCESS-FAILURE-IGNORED; PROCESS-AGAINST-ITSELF | both: "suite matrix, scale fast: passed", (1, 0), not (0, 1) | `640bee55` |
| 2. PROOF-1269 | `limits::two_processes_over_limits_with_different_digests_or_different_epoch_lines_fail` (`proof-matrix`) | DET-AGAINST-ITSELF | "suite determinism, scale release: passed", (1, 0), not (0, 1) | `fa99664b` |
| 3. PROOF-1293 | `proof::kills::tests::a_killed_run_of_y1_with_a_dead_letter_fails` | Y1-DLQ-BLIND, corrected (below) | the comparison with the oracle is (1, 0), not (1, 1) | `87db1e52` |
| 4. PROOF-1315 | `each_defective_subject_of_a_case_gives_exactly_the_findings_of_its_row` (`alloc`), made stricter | D35-ONE-PARTITION | `[4]` alone, not `[4]` and `[1, 1, 1, 1]` | `d8602d69` |
| 5. floors | `proof::kills::tests::the_floors_of_every_scale_are_half_of_what_the_suite_evaluates_there` | `inspect/floors-1.diff` | `[86, 1, 1]`, not `[86, 1152, 5212]`, and so for all six | `bb97f519` |
| 6. Y1-aimed | `proof::kills::tests::the_aimed_kills_of_y1_run_the_first_three_operators_in_one_stage_and_the_last_in_another` | AIMED-ONE-STAGE | partition `[4]` four times, not `[3, 1]` | `fb17d0e4` |
| 7. design §5.5 | text | | | `7763d02c` |
| 8. comments | text | | | `40ef495d` |

## Remarks

- **Point 1.** PROCESS-AGAINST-ITSELF sits outside `enter`, so no test of `enter` can see it. The second test therefore runs real processes through a small script that changes one byte of the egress after the run. It asks for the three processes one case at a time.
- **Point 3: the inspector's plant did nothing as written.** It looks for "dlq" in the failure, and the program writes "dead letters". As written, the new test stays green under it (`Y1-DLQ-BLIND-AS-WRITTEN`). With the right words it is red. The gap was real: no test over Y1 touched the DLQ. Y1 has no dead letters, so the only wrong DLQ is one that holds a record.
- **Point 4.** The same gap stood open for D1 to D8, which the design also gives two partitions; the same check holds them, and D36 both ways round. No plant was tried for those.
- **Point 5.** The counts of `fast` and `release` are those of `logs/main-pc/final/suite-kills-*.log`; those of `long` are the parts in the comment in `scale.rs`, added up in the test. The test also requires that survivors with an image and without one add up to the kills the cases plan: 202, 2,437 and 10,839. That holds the computed counts of `long` for three of the six rows against the case list; the other three rest on the comment alone.
- **Points 6 and 7.** The design named no partition for `Y1-aimed`. The corrected sentence does: `4` and `1,1,1,1` for the fixed plans, `3,1` for `Y1-aimed`, which is what the program does.

## Left

The three plants in the allocation harness at four operators only (`card.issuer`, the record count, the chunk length not judged) stay green; I left them. PROOF-1315 asks for D35 and D36 and exactly their findings, no more. The run over `limits` that PROOF-1314 asks for does not go through this harness: its test checks allocations, records and the longest call of all four operators itself. The same three judgements left out at three operators, in the same code, turn the test of the defective subjects red (D3, D7 and D34; D12 and D14; D17: `plants-3.log`).

## The runs

With the machine alone, head `fb17d0e4`, clean tree, built after `cargo clean`. Logs, heads, status and clock lines: `logs/main-pc/fixes/turn.txt`. No backward step in `clock.log` from 22:10 to the end.

| Run | Result |
|---|---|
| `--lib proof::` | 636 passed, 0 failed, 2 ignored |
| `alloc` | 8 passed, 0 failed, 1 ignored |
| `proof-matrix` | 129 passed, 0 failed |
| `proof-kill` | 20 passed, 0 failed |
| `proof-evidence` | 123 passed, 0 failed, 6 ignored |
| **whole leg**, 23:40 to 23:58 | **3,676 passed, 0 failed, 20 ignored** |
| `settle`, release | 208 passed, 0 failed |

Against the leg at `f316ee4d` (`m2/names.py`): no name gone, 6 new, no other result.

## Not verified

- The stricter test of `alloc` and its plant in a release build.
- The evaluated counts again: no suite was run as a command. `long` of `kills` has never run.
- The workspace and the other legs of the gate.
- A merge with the other lanes.
