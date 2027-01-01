# Step 2 of version 4: joining the checker and the comparison

Branch `cc/v4-prove` in `/home/julian/Projects/nanocrick-v4b`, from `a58113c7`, head `8c05b6cb`. Not pushed. Nothing under `crates/` or `conformance/` is changed.

**The branch has another name than the task asked for.** `cc/v4-join` exists since 29 December: it is the earlier join of pipeline and world, ends at `7c39fd22`, and is checked out in `/home/julian/Projects/nanocrick-v4-join`. I did not touch it. `cc/v4-prove` is the name `L4.md` gives step 2, for this reason.

**Finding or break: none.** B-108 is free.

## The commits

| Commit | What |
|---|---|
| `adfc99ee` | failing tests for PROOF-1203: 6 red (`logs/red1b.log`) |
| `dbb9d6fc` | the fixtures of version 4 in `attack invariants`, floors for V26 to V30 |
| `cff144e2`, `c8008415` | the usage text: the failing test (the 7th red one of `red1b.log`), then the text |
| `63705ad6` | the field `cycles`, which nothing read, is gone |
| `aaa2d979` | the unnoticed expiries (PROOF-1233), green at once |
| `19d7b3c6` | the image judged is the file (PROOF-190), green at once |
| `f8547ae5` | version 5 is refused by name (PROOF-188), green at once |
| `8c05b6cb` | markers, README, the new lines PROOF-678 and 679 |

`adfc99ee` was committed while its red run was still going; the run then showed the six tests its message names. The first attempt at that run (`logs/red1-cut-short.log`) was stopped by a time limit of mine and does not count. Its test process ran on for about half a minute without the lock until I stopped it by its process id.

## The lines

| Line | Test | Red because | Plants, all red |
|---|---|---|---|
| 1203 | `every_scale_covers_golden_…`, `release_and_long_add_the_fixture_of_the_clearings_…` (unit); `the_suite_invariants_holds_at_every_barrier_of_its_streams`, `version_4::the_suite_invariants_evaluates_v1_to_v30_…`, `version_4::a_wrong_mark_in_one_image_of_expiry_…` | the suite had no stream of version 4 | EXPIRY-GONE, HOSTILE-GONE, LATE-GONE, LATE-GONE-AT-LONG, LATE-AT-FAST; NEVER-26 to NEVER-30 (an invariant is never evaluated); ONCE-NOT-28 (at one barrier it is not); FLOOR-GONE-26, FLOOR-GONE-29; V18-OLD |
| 1204 | `expiry_case_l1_…`, `the_oracle_agrees_…_of_the_fast_tier` | closed before this step | V18-OLD: a checker without `OPEN` to `EXPIRED` in V18 turns `attack oracle` red |
| 1233 | `unnoticed::the_checker_is_silent_…`, `unnoticed::the_planted_expiries_are_the_rows_of_the_design` | green at once | the checker sees more: SEES-SECOND, SEES-AMOUNT, SEES-OPEN; the comparison sees less: BLIND-SECOND, BLIND-FLAGS, BLIND-COUNT, FIRST-SLOT |
| 190 | `the_invariants_judge_the_image_a_commit_left_on_disk_…` | green at once | LIVE, LIVE-UNREAD |
| 188 | `version_4::at_version_5_check_and_run_refuse_…` | green at once | FIVE-AS-4 |
| 575 | `the_usage_text_names_version_4_…` | the text said "version 4" | the red run |
| 678, 679 (new) | `expiry::the_runs_of_the_three_fixtures_…`, `expiry::the_fixture_of_the_clearings_…_has_the_hash_held_here` | tests of L4b, which named no line | LAST-HOLD, NO-MARK, SEED-2 (`../L4b/logs/plants5e.log`) |

Plants: `plants.py`, `logs/plants2.log` and `logs/plants3.log`. 32 rows red, the 10 tests green without a plant before and after. `plants2.log` has two rows marked BAD:

- FLOOR-GONE-26 against the test that runs each fixture as a single case. A single case has no floors, so that pairing was wrong; the test of the whole suite is red with it. The row is taken out.
- FIVE-AS-4, which at first changed nothing that could be seen: the reader refused the manifest at a later check. The plant now takes that check away as well, and is red in `plants3.log`.

**How 1233 plants.** Into every file of the run directory that holds the epoch: the savepoint pair where it has it, and the kept copy. `check --epoch` then runs at all barriers, not only the planted ones. That it reads those files is shown in the same test: with a cent more in `confirmed_holds` each planted epoch is reported. `compare --epochs` must print the line "slots differing at this epoch" with exactly the slots of the row, 1 and 3 included where a hold is planted.

**What the floors mean.** V26 to V28 at every barrier, V29 and V30 at all but the first: 71, 70 and 71 barriers, and 70, 69 and 70.

## The list "For step 2" and the findings on the checker

| Item | Now |
|---|---|
| 5, `image judged` | done in L4b (PROOF-676) |
| 6, the whole output at a version the checker does not follow | **Only in part, and no more is possible here.** The manifest reader refuses version 5 before the checker is asked, so no command reaches `evaluated  none`. The test holds what version 5 gets today: exit 65, the version by name, no judgement. Once version 5 is read, that test fails, and the two whole-output tests have to take its place. |
| 7, the usage text | "version 4 or higher" |
| PROOF-190 | the test and both plants, LIVE with and without reading the file |

## The findings of the inspection of L4b

| Finding | Done |
|---|---|
| 1, generated constants | see below |
| 2, `cycles` | removed |
| 3, two tests without a line | PROOF-678 and 679 |
| 4, `OVER_CLEARED` after an expiry in the fixtures | nothing: L7 and L27 hold it, and the 8th row of 1233 does not change that |
| 5, cases that stop before the values | nothing: the case fails as it must |
| 6 | nothing: the line stands |
| 7, L9, L14, L21, L29 | see below |

**The constants of the stated values were generated, not typed.** `../L4b/gen_expiries.py` wrote `gym/card-year/src/proof/compare/payments/expiries.rs` from `docs/intent/gym/card-year/rules/approval-life-examples.md` and the fixed head `../L4b/gen_expiries.head.rs`. It reads no program and no output of one. The six values that the page states in sentences, and which instants belong to which month, are written out in the script by hand. Three readings agree with the constants: the script's, that of the repository's tests, which read the page anew at every run, and the inspector's own extraction (1,199 values, 0 differences).

- To write them anew and fail on a difference: `out/v4/step2/regenerate.sh REPO`. At this head it prints "the constants are those of the page".
- In the repository two tests do the same work without the script, `every_expiry_case_is_the_stream_the_page_describes` and `the_expiry_cases_hold_every_value_the_page_states_of_a_barrier_and_no_other`. I added no third.

**L9, L14, L21 and L29** each have a defect of one program that no other example names (`plants.py CLONE grid`, `logs/grid.log`: all 33 cases under each defect, planted in the pipeline and, apart, in the oracle; without a plant none is red).

| Defect | In the pipeline | In the oracle |
|---|---|---|
| a step that closes several days ends holds before it posts | L9 alone | L9 alone |
| a declined request ends too | L14 by its values; L11 and L27 only by the comparison of the programs | the same |
| holds end at version 3 | L21 alone | L21 alone |
| the last step of the run ends every hold | L29 alone | L29 alone |

In each row the failed values are those of the program with the defect.

## The runs

All from a clean clone at `8c05b6cb`, under the lock, no suspend in any of them.

| Run | Result | Time |
|---|---|---|
| `attack oracle --scale fast` | passed, 135 cases, 33 expiry streams | 4.8 s |
| `attack invariants --scale fast` | passed, 9 cases | 1.2 s |
| `attack oracle --scale release` | passed, 189 cases | 9.7 s |
| `attack invariants --scale release` | passed, 56 cases | 2.5 s |
| whole card-year leg | 3,209 passed, 0 failed, 18 ignored | 20 min 19 s |
| release settlement | 203 passed, 0 failed | 3 s |

Load 8.9 to 9.5 in the suites, 9.4 falling to 4.9 in the leg. Names against `../L4b/logs/leg4.log` (at `9be97e59`, before the last commits of L4b; the leg of its inspection at `a58113c7` has the same counts): none gone, 7 new. Logs: `logs/first-run.log`, `logs/leg.log`, `logs/settle-release.log`.

The plan's table of first runs, with the final program (`first-run.sh`):

| | `expiry` | `hostile-expiry` | `hostile-expiry-clearing_after_expiry` (not in the plan's table) |
|---|---|---|---|
| `run --fixture ... --check-invariants` | 71 of 71, exit 0 | 70 of 70, exit 0 | 71 of 71, exit 0 |
| `check` | 0 violations, exit 0 | 0 violations, 67 barriers clean and 3 not, exit 0 | 0 violations, 68 clean and 3 not, exit 0 |
| `compare --epochs all` | 71, no difference | 70, no difference | 71, no difference |
| `EXPIRED` | 174 | 223 | 177 |
| `AFTER_END` | 0 | 1 | 3 |
| dead letters | 0 | 26 | 0 |
| late fees | 15 | 16 | 15 |
| egress records | 1,044 | not in the plan's table | 1,044 |
| digest | `1ee4b27c60f50b1c...` | `a83e48a471598377...` | `4f4c0a5d87d378e9...` |

Every value that the plan states and this run prints is the same. `run --world expiry` gives the digest of `expiry`. The six slots that stay `OPEN` and the slot 1919, which the plan names, I did not look up again. The barriers that are not clean are those of streams that are not well formed; `check` counts them and they are no violation.

## For step 3

- `expiry_stream("L26")` gives the stream for `L26-aimed`.
- PROOF-1223 to 1232 and 1235 are open.
- When version 5 is merged: the test of version 5 in `tests/proof-check/version_4.rs` fails, and has to become the two whole-output tests (above).
- No numbered invariant reads the bit `NO_APPROVAL` of an `OPEN` approval; I met this while choosing a control for 1233. In a well-formed stream `approval_flags` finds it, and `compare` finds it always. No row of §8 names it.

## Decided by the author

- **The branch is `cc/v4-prove`.**
- **PROOF-1203 is tested at the floors too**, so that each of V26 to V30 fails the suite when it is never evaluated.
- **The two digest and hash tests got two lines** and not one, as each can fail alone.
- **The three tests that were green at once** were committed with their plants as evidence.
- **Numbers used: PROOF-678 and 679**, of the range 678 to 683.

## Not verified

- `attack oracle` and `attack invariants` at `long`.
- The other attack suites, `attack mutants`, the ignored tests, the other legs of the gate.
- The output of `check` and `run --check-invariants` at a version the checker does not follow.
- The plants ran against the tests named here, not against every test, and one defect at a time.

## Merged (22:49, 31 December, by the coordinator)

The zero-context inspection (`INSPECT.md` beside this page) says MERGE at `8c05b6cb`: no blocking finding, no break; the 8 rows of `PROOF-1233` held in both directions with a plant per row and direction; all 41 of its plants red; both suites at both scales; the head lists exactly the 3,227 tests of the author's leg log. `cc/v4` is fast-forwarded to `8c05b6cb` and pushed.

For step 3 or the closing, from that report: the version 5 test cites `PROOF-188` and asserts `PROOF-666`; a failure in the silent half of the 1233 test does not name its row; an older comment in `proof-matrix/expiry.rs` about dead letters is wrong; "only it names" holds among the 33 examples, not in the whole suite (say it so). Three tests-only commits were green at once, as their messages say. Not verified by the inspector: the whole leg and the release settlement in its clone, scale `long`, the other suites.
