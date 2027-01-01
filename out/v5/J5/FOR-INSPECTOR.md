# For the inspector: the joining of version 5's checker and comparison (J5)

Branch `cc/v5-j5`, head `2ea50b25`, from `a7dafdbc`, not pushed. Nothing under `crates/` or `conformance/`.

| Commit | |
|---|---|
| `69904417` | merge of `ca8662e7`; text conflicts in `proof-specs.md` and the README only. **It built with no change to the code**: the renames broke nothing |
| `8f434dc3` | the tests, with PROOF-685 reworded and reopened and PROOF-686 new |
| `9ec1e1b8` | the code, `proof-design.md`, the README |
| `2ea50b25` | six lines marked `[x]`, B-111, B-109 |

## Line by line

Red at `8f434dc3`: `logs/red1.log`. That run also had two mistakes of my own tests in it, corrected before the commit (`red2.log` to `red4.log`).

| Line | Test | Before the code |
|---|---|---|
| PROOF-1266 | cases at each scale; `the_suite_invariants_evaluates_every_invariant_…version_5`; `a_wrong_count_in_one_image_of_limits_fails_the_suite_invariants` | red: no such case |
| PROOF-1283 | `a_violated_invariant_or_a_barrier_that_was_not_judged_fails_a_limit_case`; `the_violations_of_a_run_are_read_…`; floor 42 | red: no such assertion |
| PROOF-685 | `check_of_an_epoch_falls_back_…`: file absent, empty, first line alone, refused, a directory | red: no line `version` |
| PROOF-686, new | `a_limit_case_whose_run_ends_wrong_says_whether_the_oracle_gives_what_is_stated` | red: no side named |
| PROOF-1279 | `wrong_programs.rs`, rows held to the table of `mid-year-rule-design.md` §7 | **green at once**, plants are the evidence |
| PROOF-1296 | `each_planted_limit_in_an_image_of_a_run_breaks_its_own_invariant_and_no_other` | **green at once**, as above |

Also green at once, for gaps of the two inspections: VL2 and VL4 on a second account; VL4 and VL5 in a well-formed stream; plain `check` of a first part. The branch that wants 61 judged barriers now runs and no longer depends on a condition.

**Plants** (`plants.py`, `logs/plants.log`): 39 of 39 red, in a clone; the 17 tests green before and after. Those in the checker, the pipeline cases and the reports act at version 5 only.

## Runs

| Run at `2ea50b25` | Result |
|---|---|
| Whole leg | 3,631 passed, 0 failed, 18 ignored; release settle 208 passed |
| Names against P5a's leg | 0 gone, 99 new: P5b's 87 and 12 of mine; none with another result |
| Names against P5b's run | 1 gone, which P5a renamed (`…versions_1_to_4…` to `…1_to_5…`) |
| `attack invariants`, fast / release | 9 cases in 1.6 s / 62 cases in 31.8 s, 0 failed |
| `attack oracle`, fast / release | 181 cases in 6.3 s / 242 cases in 21.8 s, 0 failed |

Times are single runs of the release binary under the lock, other work on the machine. 18 suspends before and after every run. No pinned digest moved.

## Where I left the brief

- **V26 to V30 have floors here.** The brief leaves them to the merge with version 4. The suite fails on any assertion without a floor, and the limit streams evaluate V26 to V30, so it could not pass without them. I took the lines of `8c05b6cb` word for word.
- **A limit violation used to look like a crash.** `violation()` in `payments.rs` knew `V<n>` only, so a run with a broken VL would have been "ended wrong" and not a finding. It now knows `VL<n>`. It still does not know `INV-029`, `recon_breaks` and the like: such a case fails, as "ended wrong".
- **The side is named for limit cases only.** Payment, fee and expiry cases keep their form. What is said is whether the *oracle* meets the stated values; a run that ended has no outputs to hold to them.
- **Counts of a version 5 run** were already worked by hand at version 5 in `tests/proof-core/expiry.rs`, with both parts of each sum above 0. I added no value; four plants (the larger part for the sum in credited and in charged, missed held at 1, year total as the late fee) are red there.
- **B-111** is finding 1 of P5a's inspection. Its guard is the test of PROOF-685.

## For the merge with `cc/v4`

Conflicts to expect: `cases()` and `judge_images` in `check.rs`, the case counts in `tests/proof-check.rs` and `src/proof/check/tests.rs`. Both sides have 9 cases at `fast`; together 11 (`expiry` and `hostile-expiry` beside the two of limits). The list `of_later_versions` needs all eight names. The floors need one copy. `suite_over` exists in both `version_4.rs` and `version_5.rs`, each in its own module.

## Not verified

- PROOF-1266 at `long` by a run: its list is tested, the scale was not run.
- PROOF-1279's wrong programs run in the engine's simulated world, not as a `card-year` process. Their directories are judged by the real `check` and `compare`. The wrong program of row 5 remembers the accounts itself, because the engine lets only the first operator refuse a record and that one may not read the slot.
- PROOF-686 by a real defective program: the test gives the suite a run that ended wrong.

## Merged

1 January 2027, 04:08. Inspection (`INSPECT.md`): MERGE, no blocking finding; the inspector ran the whole leg itself (3,631 passed, 0 failed, 18 ignored; settle 208). `cc/v5` fast-forwarded to `2ea50b25` and pushed; the remote shows it. Findings 1 to 4 and 6 go to the author as the first commits of the second merge of version 4 (`cc/v5-m2`); finding 5 is the list of conflicts for that merge.
