# L4a, part 1: the command line at rules version 4, and the first run of `expiry`

Branch `cc/v4-check`, worktree `/home/julian/Projects/nanocrick-v4`, from `7e39528e`. Not pushed. `crates/` and `conformance/` are untouched. No break was found; the next free number is still B-108.

| Commit | What |
|---|---|
| `cbe140a9` | `src/proof/cli.rs` and the tests: `--rules-version 4`, `--world expiry`, `--hold-days`, `--uncleared-permille`, the usage text |
| `53ecd062` | `proof-design.md` §13.2: the row on heap allocation at the look for holds is deleted |
| `baa681d8` | Ten markers, and the README item "Rules that do not exist yet" |

## Before this part

`generate` and `run` refused `--rules-version 4`, `--world expiry` and both hold flags with 64. The defaults, the refusal of a setting that the version lacks, the default directory name and the comparison with the directory's stream already worked at version 4 below the command line (`src/world/params.rs`, `rundir.rs`, `check_choice`). So only `cli.rs` changed. Names and shapes are those of `cc/v5-join`; its other changes in that commit belong to version 5 or to part 2 (`flags_of`, `states_of`).

## The lines

Ten lines closed: PROOF-004, 575, 577, 646, 1191, 1192, 1193, RULES-WIRE-013, WIRE-143, LIFE-003. Open lines: 106 before, 96 after (proof 76, rules 17, approval-life 3).

New file `tests/proof-core/expiry.rs`, 10 tests. Red run: `logs/red.log`, at `7e39528e` with the tests alone. Plants: `plants.py`, `logs/plants.log`; one build of a clone at `53ecd062`, 16 tests green without a plant before and after, 22 rows, all red at the named test. Every plant errs at version 4.

| Line | Test (in `expiry.rs` unless named) | Red before the code because | Plant seen red |
|---|---|---|---|
| PROOF-575 | `generate_and_run_make_a_stream_of_version_4_that_states_its_defaults` | version 4 is "none of 1, 2 and 3" | 4 refused; 4 read as 3 |
| PROOF-577 | `versions::a_rules_version_that_is_none_of_1_to_4_…`, `fees::the_refusal_of_a_rules_version_names_the_four_that_exist` | the second: the text named three versions. **The first was green before the code**, since 5 was refused then too | 5 read as 4: both |
| PROOF-1191 | as 575, and `the_world_expiry_is_the_stream_of_the_set` | version 4 refused; `expiry` is no set | 4 read as 3; `expiry` with the default settings |
| PROOF-1192 | `a_hold_flag_below_version_4_is_refused_as_such_before_anything_exists`, `…_whatever_stream_the_directory_holds` | `--hold-days` was an unexpected flag; the second could not make its directory | the flag dropped; the version raised by the flag; a directory and lock file made before the refusal |
| PROOF-1193, LIFE-003 | as 575, and `the_set_and_the_flags_give_version_4_and_its_settings_wherever_they_stand` | version 4 refused | term 8; share 0 (1193 alone) |
| WIRE-143 | the same two | version 4 refused | first amount, repeat amount one cent higher at version 4 alone |
| PROOF-646 | `run_with_another_rules_version_than_that_of_the_directory_is_refused_at_version_4_too` (all 16 pairs of versions 1 to 4) | 64 in the place of 65 | versions 3 and 4 taken for equal; parameters not compared at 4 |
| PROOF-004 | `the_default_directory_name_of_version_4_hashes_its_settings_and_its_own_version_line` | version 4 refused, at the part that runs the command. The typed-in name before it was right already | version line of 3; no version line |
| WIRE-013 | `a_manifest_and_the_output_of_a_run_record_the_version_that_the_run_follows` (`generate`, `mutate`, `run`, versions 1 to 4) | **First red for a wrong reason**: my test named a mutation kind that does not exist. Corrected before the code. Run red afterwards in the plant clone, with 4 refused as before the code: exit 64 for 0 (`logs/red-wire-013.log`) | the line `rules` says 3; the manifest says 3 |

- The name `slice-316a355ccf642b46` comes from `default_dir.py`, which hashes the text of `world-design.md` §6.1 with Python. The same script gives the names held for versions 1, 2 and 3. `cc/v5-join` holds the same one.
- `the_default_directory_name_of_a_mutated_stream_of_version_4_…` was green from the start: that code already worked. It turned red with both plants on the name.
- RULES-INV-038 and ENGINE-RUN-113 were closed by step 0b, with plants of its author and of its inspector. Nothing to do.
- PROOF-582 (the line `rules`) is seen by the test of WIRE-013 too, but I left it open for part 2, with the other lines of the output of `run`.

**Tests changed:** the unknown version moves from 4 to 5 in `versions.rs` and `fees.rs`. Four tests have new names because the old ones had become false; see "The leg".

## First run of `expiry`

`logs/expiry.log`, release build at `cbe140a9`, `expiry.sh`: everything from the command line, `hostile-expiry` by `mutate` with each of the 46 kinds once under seed 1. The table was read from the files by `join/e2e/table.py`, which uses no code of the repository.

| | Plan | `expiry` | Plan | `hostile-expiry` |
|---|---|---|---|---|
| barriers | 71 | 71 | 70 | 70 |
| `EXPIRED` | 174 of 180 | 174 of 180 | 223 | 223 |
| `AFTER_END` | 0 | 0 | 1 (slot 1919, `flags` 4) | the same |
| dead letters | 0 | 0 | 26 | 26 |
| late fees | 15 | 15 | 16 | 16 |
| egress records | 1,044 | 1,044 | not noted | 961 |
| digest | `1ee4b27c…` | `1ee4b27c60f50b1c…` | `a83e48a4…` | `a83e48a471598377…` |

The streams have the held digests `c7bbd2d9` and `b4f41615`. `compare --epochs all` finds no difference at 71 and 70 epochs. The six slots that stay `OPEN` are among the 28 open ones, each with its end after the last step. A second run with `--fresh --check-invariants` has the same digest.

**What `check` reports now: no violation, because it evaluates nothing.** The brief expected violations; those (80 and 77) are from before `check` declined version 4. Now it lists V1 to V30, INV-029, `recon_breaks`, `ticks_ignored` and `approval_flags` as skipped, prints `violations 0` and exits 2. `run --check-invariants` prints `checked 0 of 71 epochs incomplete, exit 2` and exits 2. The plan's row "71 of 71 epochs, 0 violations" is for the checker part.

`run` and `report summary` print `?:174` for `EXPIRED` and nothing for `AFTER_END`.

## The leg

At `baa681d8`, clean tree, under the machine lock, built before it was taken; 18 suspend lines before and after; load 6.6 at the start, 6.5 at the end (`logs/turn.txt`).

| Run, 31 December | Result |
|---|---|
| `cargo test -p nc-gym-card -p nc-gym-card-oracle --no-fail-fast`, 14:34 to 14:53 | 3,093 passed, 0 failed, 18 ignored, 1,122 s |
| `cargo test --release -p nc-gym-card --test settle` | 203 passed, 0 failed, 0 ignored; it waited for another lane's run, times and load in `logs/turn.txt` |

Against step 0b's leg (`names.py`, `logs/names.txt`): 3,111 names against 3,101. Ten are new, all of `expiry.rs`. Four are renamed, all in `proof-core`: `…none_of_1_2_and_3…` to `…none_of_1_to_4…`, `…names_the_three_that_exist` to `…the_four…`, `…the_four_sets…` to `…the_five_sets…`, and `the_usage_text_names_version_3_the_set_fees_and_both_amounts` to `the_usage_text_names_the_versions_the_sets_and_both_amounts_of_a_late_fee`. No test is lost and none has another result.

## What parts 2 and 3 start from

- **Part 2, output of `run` and reports.** `digest.rs`: `STATES` and `FLAGS` become `states_of` and `flags_of`, as on `cc/v5-join`. Lines: PROOF-579, 580, 582 to 585, 1052, 1053, 1055, 1170, 1194 to 1196; STMT-063, 064, 103. `on_dir(&dir, "run --world expiry --dir {}")` now gives a finished run of version 4 for these tests. The figures above (15 fees, 44,910 cents; 202,541 due; 2,000,881 credited) are the program's own and no evidence by themselves.
- **Part 3, checker.** `FOLLOWED`, `NOT_FOLLOWED`, V11, V18, V26 to V30, then the INV lines, with the `[x]` lines that step 0b's inspection names (INV-001, 005 to 010, 012, 014 to 017). `expiry.sh` run again shows the change of `check`.
- **README.** The item still says, rightly, that `check` and `report` do not follow version 4 and that the state prints as `?`. Parts 2 and 3 each take their half out. A section on version 4 like that on version 3 is left to closing.

## Decided by the author

1. **PROOF-577's first test keeps its place** though it was green before the code: the second test and the plant defend the line.
2. **WIRE-013 is marked on the manifests and the line `rules`.** The only other text that names a rules version for a run is the section of `measure`, which takes `slice` and `year` alone and has its own test at version 2. The lines by version of `attack kills` lack version 4 until step 3 (PROOF-1225); they leave it out and record nothing wrong.
3. **The usage text says "rules version 2 or higher"** in the place of "2 or 3", as `cc/v5-join` does, so the merge has less to change.
4. **Red tests were not committed by themselves**; tests and code are one commit, so that each commit passes its tests. The red run is in the log.

## Not verified

- No attack suite, no `attack mutants`, none of the 18 ignored tests, no other leg of the gate.

# Part 2: the output of `run` and the reports

From `baa681d8`. `crates/` and `conformance/` untouched, no break found, next free number B-108.

| Commit | What |
|---|---|
| `b194458d` | `digest.rs`: `states_of` and `flags_of`; `report_cmd.rs` uses the second; tests; README item |
| the commit after it | sixteen markers |

## Loose ends of part 1

- **PROOF-1192 has the missing plant.** `DIR-FIRST` in `plants2.py`: `generate` and `run` read the manifest of an existing directory first and take its version in the place of the command line's. `a_hold_flag_below_version_4_is_refused_whatever_stream_the_directory_holds` turns red: over a directory of version 4, `run --hold-days 9` gets 65 and not 64. 
- **The late fees** are in `logs/late-fees.txt`, one line for each, made by `late_fees.py` over a new run at `b194458d`: 15 over `expiry` (44,910 cents), 16 over `hostile-expiry` (44,996).

## Before this part

At version 4 `states` had `?:174` in the place of `EXPIRED`, `flags` was silent on `AFTER_END`, and `report decisions` named the state `EXPIRED` but not the flag. Everything else (`rules`, `payments`, `minimums`, `fees`, `digest`, the statement lines) was right and only untested.

**"`report statements` leaves out payments and late fees" is no longer true.** The merge of version 3 brought both. At version 4 the line has payments, minimum, late fee, fees this year, the possible fee and the mark.

**The digest does not hash the text.** It covers `egress.bin`, `dlq.bin` and `export.bin`. Both digests are unmoved: `1ee4b27c60f50b1c…`, `a83e48a471598377…` (`logs/expiry-part2.log`).

## The lines

Sixteen closed: PROOF-579, 580, 582 to 585, 1052, 1053, 1055, 1170, 1194, 1195, 1196; STMT-063, 064, 103. Open lines: 96 before, 80 after.

Seven new tests in `tests/proof-core/expiry.rs`; `tests/version-4/mod.rs` is new and holds two streams written by hand, for the checker part too. Red run `logs/red2.log`: four red, all for `EXPIRED` or `AFTER_END`. **The other three were green before the code**, as were the parts of the red ones about lines that already worked; for those lines the plants are the evidence. Plants: `plants2.py`, `logs/plants2.log`, a clone at `b194458d`, 17 tests green before and after, 30 rows, all red.

| Line | Test | Plants seen red (at version 4 unless said) |
|---|---|---|
| PROOF-1194 | `the_counts_of_version_4_end_with…`, and by hand | either name gone; `EXPIRED` before `DECLINED`; a count of 0 shown as 1 |
| PROOF-1195 | `below_version_4_no_line_names…` | either name printed at versions 1 to 3; `AFTER_END` at version 3 alone |
| PROOF-582 | by hand; from the files | no line `rules` |
| PROOF-583 | by hand; `…_are_sums_without_the_owed_numbers` | payments of statements, of ledgers left out; owed numbers counted as waiting |
| PROOF-584 | by hand | marks on ledgers left out; minimums cut short |
| PROOF-1055 | by hand | fees on ledgers left out; no line |
| PROOF-585 | from the files | lengths and version line not hashed |
| PROOF-579, 580 | by hand; `a_statement_of_version_4_has_the_line_of_version_3` | no payments; the mark for any flag; no mark |
| PROOF-1052, STMT-063 | by hand | the fee shown as 0 |
| PROOF-1053, STMT-064 | `the_fees_of_a_year_start_again…`, by hand | one total for all years; the year of the due day; one cent too much |
| PROOF-1170, STMT-103 | by hand | the first amount alone; left out where the minimum is 0 |
| PROOF-1196 | `a_statement_of_version_4_has_the_line_of_version_3` | a word added at version 4 |

"By hand" is `a_run_of_version_4_prints_the_figures_worked_out_by_hand`; "from the files" is `a_finished_run_of_version_4_prints_what_its_files_say…`.

## The figures worked out by hand

Written before the program ran. The due day is the first 28th (cycle day 5) or 23rd (cycle day 28) at least 21 days after the cut. The minimum is the greater of 2,500 and 1% of the balance, plus the fee, never above the balance. The fee is 3,000, or 4,100 if one of the last six statements has a fee, never above the missed minimum. A hold confirmed at 10:00 on day `n` ends at 00:00 of day `n + 8`. Limit 1,000,000, amounts in cents.

**`two_months`**, January and February 2028, cycle day 5.

| Account 0 | Working |
|---|---|
| 1 and 2 January | request 0, 400,000, cleared in time |
| S0, 5 January | balance 400,000; minimum 4,000; due 28 January |
| 7 January | request 1, 30,000; ends 15 January; never cleared |
| 10 January | request 2, 50,000; ends 18 January; cleared on 20 January at 60,000: `OVER_CLEARED` and `AFTER_END` |
| 15 January | pays 1,500, less than 4,000: first fee 3,000 on 29 January |
| 3 February | pays 100,000 |
| S1, 5 February | 400,000 + 60,000 + 3,000 − 101,500 = 361,500; minimum 3,615 + 3,000 = 6,615; due 28 February; `PAST_DUE` |
| 20 February | pays 5,000, less than 6,615: repeat fee 4,100 on 29 February, on no statement |
| 26 February | request 3, 20,000; open at the end |
| End | 361,500 − 5,000 + 4,100 = 360,600 |

Account 1: S0 empty. Request 0, 5,000, cleared in time; request 1, 1,000,000, declined, since 5,000 is in use. S1: 5,000, minimum 2,500, nothing paid, fee 3,000 capped at 2,500. End: 7,500.

| Line of `run` | Sum |
|---|---|
| states | 1 open, 2 cleared, 1 declined, 2 expired |
| balances | 360,600 + 7,500 = 368,100 posted; 20,000 held |
| payments | 1,500 + 100,000 + 5,000 = 106,500 credited |
| minimums | 4,000 + 6,615 + 0 + 2,500 = 13,115 due; 1 mark on a statement and 2 on ledgers = 3 missed |
| fees | 3,000 + 4,100 + 2,500 = 9,600 charged; 6,600 on no statement |

**`over_the_new_year`**, 1 October 2028 to 31 January 2029, cycle day 28, 600,000 bought and never paid.

| Statement | Balance | Minimum | Fee | Fees this year |
|---|---|---|---|---|
| S0, 28 October | 600,000 | 6,000 | 0 | 0 |
| S1, 28 November | 603,000 | 6,030 + 3,000 = 9,030 | 3,000 | 3,000 |
| S2, 28 December | 607,100 | 6,071 + 4,100 = 10,171 | 4,100 | 7,100 |
| S3, 28 January | 611,200 | 6,112 + 4,100 = 10,212 | 4,100 | 4,100 |

11,200 charged, 0 on no statement; the hold of 20 December ends on 28 December.

**Compared:** the nine count lines of the first stream, its four statement lines and six request lines whole, and of the second the lines `states`, `fees` and four statement lines whole. **None of the worked figures was changed.** The first run did disagree on `responses`, `states` and `flags`, for two reasons: the missing names, and **an error in my stream**, which sent account 1's requests to issuer 1 where issuer 2 holds that account, so both were declined with `NO_ROUTE`. I corrected the record, not the expected figures.

## The leg of part 2

At `7cd0ed91`, clean tree, under the machine lock, built before it was taken.

| Run, 31 December | Result | Load, start and end | Suspend lines |
|---|---|---|---|
| `cargo test -p nc-gym-card -p nc-gym-card-oracle --no-fail-fast`, 15:04 to 15:20 | 3100 passed, 0 failed, 18 ignored | 3.95 and 4.73 | 18 and 18 |
| `cargo test --release -p nc-gym-card --test settle`, 15:22 to 15:22 | 203 passed, 0 failed, 0 ignored | 16.51 and 16.95 | 18 and 18 |

Names against part 1's leg: `logs/names-part2.txt`; none is gone, the seven of `expiry.rs` are new, no other result.

## Decided by the author, part 2

5. **No `responses_of`.** On `cc/v5-join` it exists because version 5 adds a response. Up to version 4 the list is the same, so `RESPONSES` stays a constant here; the merge into version 5 takes that side's function.
6. **A state or flag above the version of the manifest** can stand only in a damaged image. `states` then counts it under `?`, as any unknown code. `report decisions` still names the state `EXPIRED` at version 3 there. PROOF-1195 is about images on which every invariant holds, so I left it.
7. **The digest of `expiry` is not pinned by a test**; the plan gives that to the closing step.

## Not verified, part 2

- PROOF-1195 for `check`, `compare` and `report decisions` rests on asserting that the words are absent from whole runs at versions 1 to 3. My plants touch `run` and `report summary` alone.
- No attack suite, no `attack mutants`, none of the ignored tests, no other leg of the gate.
- `check` was not touched: at version 4 it still evaluates nothing and ends with 2.

# Part 3: the checker and the INV lines

From `7cd0ed91` to `feaac24e` on `cc/v4-check`, twelve commits, not pushed. No file under `crates/` or `conformance/` changed.

**From `47c06157` on**, the failing tests of a group are committed alone and the code that turns them green comes in the next commit. Decision 4 of part 1 holds for the commits before it.

| Group | Failing tests | Code | Red run | Green run |
|---|---|---|---|---|
| `FOLLOWED` 4, the refusal | `47c06157` | `787ecb55` | `red3-1.log`: 24 failed | `green3-1.log` |
| V11, V18 | `92da240e` | `c6d08139` | `red3-2.log`: 3 failed, 2 green at once | `green3-2.log` |
| V26 to V30, the commands | `0bbe4e62` | `356dabb4` | `red3-3.log`: 12 failed; `red3-3b.log` | `green3-3.log` |
| V1 to V25 and INV-029, each alone | `872af7f9`, green at once | — | the plants | `inv3.log` |
| an image that nothing judged | `77b4dd99` | `cc671ba0` | `red3-4.log` | `green3-4.log` |
| two survivors in the reports | `47cbf28f`, green at once | — | the plants | `green3-5.log` |

- In `red3-3.log` the test of `--previous` failed for a wrong reason: its stream had no approval open at the last three barriers. I gave it another stream, and `red3-3b.log` is its red run for the stated reason.
- `red3-4.log` also shows a red row of the V1 to V25 table that was my error: a reserved byte of an uncut statement breaks V5 and V13, each by its own words. The row is left out.
- I amended the message of `77b4dd99` once, before anything was pushed: it named PROOF-200 for PROOF-197.

## The correct runs

Release build of `feaac24e`, `logs/expiry-part3.log`.

| | `expiry` | `hostile-expiry` |
|---|---|---|
| `check` | 0 violations, exit 0 | 0 violations, exit 0 |
| `run --check-invariants` | 71 of 71 epochs, exit 0 | 70 of 70 epochs, exit 0 |
| `compare --epochs all` | no difference | no difference |
| digest | `1ee4b27c60f50b1c…`, unmoved | `a83e48a471598377…`, unmoved |

**The 174 reports of V18 are gone for the right reason.** With the checker at `787ecb55`, which follows version 4 and has the old V18, `run --world expiry --check-invariants` gives exactly 174 reports, all V18 (`logs/v18-before.log`). The first is `V18: epoch 5, slot 122, field state: expected 1 or a state that may follow it, found 4`. In that slot:

| Epoch | `state` | `hold` | `settled_s` |
|---|---|---|---|
| 4 | 1 `OPEN` | 4,664 | 172,800 |
| 5 | 4 `EXPIRED` | 0 | 432,000 = 172,800 + 3 × 86,400 |

The term of `expiry` is three days, so the hold ended exactly at its term. V18 now allows the step and V29 judges it; `logs/v18-after.log` has no report.

## Survivors of version 3, at version 4

| Plant | At version 4 | Test that is red |
|---|---|---|
| A10 look back past cycle 12 | caught | `the_look_back_reaches_six_statements_behind_the_twelfth_too` |
| A15 V25 with more closed cycles than there are | caught | `v25_judges_an_account_that_claims_more_closed_cycles_than_there_are` |
| A19 a payment above 32,000 out of turn | caught | `a_large_payment_out_of_turn_is_taken_like_a_small_one` |
| A27 a wrong fee at an unclean barrier | caught | `a_wrong_fee_is_found_at_an_unclean_barrier_too` |
| A04 V3 counts a fee only beside its mark | caught | `v2_v3_and_v4_add_the_fees_of_the_statements_and_of_the_open_cycle` |
| C01 the year of the cut | caught | `a_statement_that_is_cut_in_the_year_after_its_closing_day_…` |
| C03 a total after twelve statements | caught | `the_total_of_a_year_runs_on_past_the_twelfth_statement_…` |
| D02 the version line behind the mutations | caught | `the_default_directory_name_of_a_mutated_stream_of_version_4_…` |
| D06 `--rules-version 4` beside `--fixture` | caught | `a_fixture_excludes_the_flag_rules_version_in_either_order` |
| A26 no floor for V24 and V25 | **not tried at version 4**: `cases()` has no stream of version 4. Caught at version 3 by `the_suite_invariants_holds_at_every_barrier_of_its_streams` | step 2 must add floors for V26 to V30 with the fixtures |

None is a break of the program, so there is no B-108.

## Plants

`plants3.py`, one build, `logs/plants3.log`: 109 rows, all red; the 40 named tests green before and after. A plant ran its named tests only, not the whole target. `SILENT-x` drops what invariant x finds at version 4. `BELOW-…` errs below version 4.

PROOF-1195, the loose end of part 2: `check`, `compare` and `report decisions` each print a word of version 4 at a lower version under `BELOW-CHECK`, `BELOW-COMPARE` and `BELOW-DECISIONS`, and `below_version_4_no_line_names_…` is red for each.

## Every line of this lane

69 lines: 10 closed in part 1, 16 in part 2, 43 in part 3. **None is left open.** The rows marked "was `[x]`" are lines that were marked before and now have the checker's evidence at version 4 (INV-011 and INV-018: below it).

| Line | Part | Tests | Plants |
|---|---|---|---|
| PROOF-575 | 1 | `expiry::generate_and_run_make_a_stream_of_version_4_that_states_its_defaults`; `expiry::a_manifest_and_the_output_of_a_run_record_the_version_that_the_run_follows` | REFUSE-4, 4-AS-3 |
| PROOF-577 | 1 | `versions::a_rules_version_that_is_none_of_1_to_4_is_a_usage_error_about_that_flag`; `fees::the_refusal_of_a_rules_version_names_the_four_that_exist` | 5-AS-4 |
| PROOF-1191 | 1 | `expiry::generate_and_run_make_a_stream_of_version_4_that_states_its_defaults`; `expiry::the_world_expiry_is_the_stream_of_the_set` | 4-AS-3, SET-DEFAULTS |
| PROOF-1192 | 1 | `expiry::a_hold_flag_below_version_4_is_refused_as_such_before_anything_exists`; `expiry::a_hold_flag_below_version_4_is_refused_whatever_stream_the_directory_holds` | DROP, LATE, RAISE |
| PROOF-1193 | 1 | `expiry::generate_and_run_make_a_stream_of_version_4_that_states_its_defaults`; `expiry::the_set_and_the_flags_give_version_4_and_its_settings_wherever_they_stand` | TERM-8, SHARE-0 |
| LIFE-003 | 1 | `expiry::generate_and_run_make_a_stream_of_version_4_that_states_its_defaults`; `expiry::the_set_and_the_flags_give_version_4_and_its_settings_wherever_they_stand` | TERM-8 |
| WIRE-143 | 1 | `expiry::generate_and_run_make_a_stream_of_version_4_that_states_its_defaults` | FIRST, REPEAT |
| PROOF-646 | 1 | `expiry::run_with_another_rules_version_than_that_of_the_directory_is_refused_at_version_4_too` | SAME-3-4, TERM-UNSEEN |
| PROOF-004 | 1 | `expiry::the_default_directory_name_of_version_4_hashes_its_settings_and_its_own_version_line` | NAME-AS-3, NAME-NO-LINE |
| WIRE-013 | 1 | `expiry::a_manifest_and_the_output_of_a_run_record_the_version_that_the_run_follows` | RULES-LINE, MANIFEST |
| PROOF-1192 | 2 | `expiry::a_hold_flag_below_version_4_is_refused_whatever_stream_the_directory_holds` | DIR-FIRST |
| PROOF-1194 | 2 | `expiry::the_counts_of_version_4_end_with_the_expired_and_with_those_cleared_after_the_end`; `expiry::a_run_of_version_4_prints_the_figures_worked_out_by_hand` | STATE-GONE, STATE-ORDER, FLAG-GONE, NO-ZERO |
| PROOF-1195 | 2 | `expiry::below_version_4_no_line_names_the_expiry_or_a_clearing_after_the_end` | STATE-BELOW, FLAG-BELOW, FLAG-AT-3 |
| PROOF-582 | 2 | `expiry::a_run_of_version_4_prints_the_figures_worked_out_by_hand`; `expiry::a_finished_run_of_version_4_prints_what_its_files_say_and_the_digest_of_version_1` | NO-RULES |
| PROOF-583 | 2 | `expiry::a_run_of_version_4_prints_the_figures_worked_out_by_hand`; `expiry::the_payment_and_fee_counts_of_version_4_are_sums_without_the_owed_numbers` | CREDITED-ST, CREDITED-LE, WAITING |
| PROOF-584 | 2 | `expiry::a_run_of_version_4_prints_the_figures_worked_out_by_hand` | MISSED-LE, DUE |
| PROOF-1055 | 2 | `expiry::a_run_of_version_4_prints_the_figures_worked_out_by_hand` | FEES-OPEN, NO-FEES |
| PROOF-585 | 2 | `expiry::a_finished_run_of_version_4_prints_what_its_files_say_and_the_digest_of_version_1` | DIGEST |
| PROOF-579 | 2 | `expiry::a_run_of_version_4_prints_the_figures_worked_out_by_hand` | ST-PAY |
| PROOF-580 | 2 | `expiry::a_statement_of_version_4_has_the_line_of_version_3`; `expiry::a_run_of_version_4_prints_the_figures_worked_out_by_hand` | MARK, NO-MARK |
| PROOF-1052 | 2 | `expiry::a_run_of_version_4_prints_the_figures_worked_out_by_hand` | FEE-0 |
| STMT-063 | 2 | `expiry::a_run_of_version_4_prints_the_figures_worked_out_by_hand` | FEE-0 |
| PROOF-1053 | 2 | `expiry::the_fees_of_a_year_start_again_at_version_4_with_the_first_statement_that_closes_in_the_next`; `expiry::a_run_of_version_4_prints_the_figures_worked_out_by_hand` | YEAR-ONE, YEAR-DUE, YEAR-PLUS |
| STMT-064 | 2 | `expiry::the_fees_of_a_year_start_again_at_version_4_with_the_first_statement_that_closes_in_the_next`; `expiry::a_run_of_version_4_prints_the_figures_worked_out_by_hand` | YEAR-ONE, YEAR-DUE, YEAR-PLUS |
| PROOF-1170 | 2 | `expiry::a_run_of_version_4_prints_the_figures_worked_out_by_hand` | UP-TO-FIRST, UP-TO-GONE |
| STMT-103 | 2 | `expiry::a_run_of_version_4_prints_the_figures_worked_out_by_hand` | UP-TO-FIRST, UP-TO-GONE |
| PROOF-1196 | 2 | `expiry::a_statement_of_version_4_has_the_line_of_version_3` | TERM-SHOWN |
| PROOF-1195 (closed in 2) | 3 | `expiry::below_version_4_no_line_names_the_expiry_or_a_clearing_after_the_end` | BELOW-CHECK, BELOW-COMPARE, BELOW-DECISIONS |
| PROOF-188 (was `[x]`) | 3 | `proof::check::tests::the_checker_follows_versions_1_to_4_and_says_why_it_judges_nothing_at_the_next` | FOLLOW-5 |
| PROOF-174 | 3 | `version_4::check_and_run_judge_a_run_of_version_4`; `expiry::a_fault_with_its_sums_moved_along_breaks_one_invariant_at_version_4` | FOLLOW-3 to SILENT-V25 (23) |
| PROOF-175 | 3 | `expiry::a_fault_with_its_sums_moved_along_breaks_one_invariant_at_version_4` | SILENT-V1 to SILENT-V25 (22) |
| INV-001 (was `[x]`) | 3 | `expiry::a_fault_with_its_sums_moved_along_breaks_one_invariant_at_version_4` | SILENT-V1 |
| INV-002 | 3 | `expiry::a_fault_with_its_sums_moved_along_breaks_one_invariant_at_version_4` | SILENT-V2 |
| INV-003 | 3 | `expiry::a_fault_with_its_sums_moved_along_breaks_one_invariant_at_version_4` | SILENT-V3 |
| INV-004 | 3 | `expiry::a_fault_with_its_sums_moved_along_breaks_one_invariant_at_version_4` | SILENT-V4 |
| INV-005 (was `[x]`) | 3 | `expiry::a_fault_with_its_sums_moved_along_breaks_one_invariant_at_version_4` | SILENT-V5 |
| INV-006 (was `[x]`) | 3 | `expiry::a_fault_with_its_sums_moved_along_breaks_one_invariant_at_version_4` | SILENT-V6 |
| INV-007 (was `[x]`) | 3 | `expiry::a_fault_with_its_sums_moved_along_breaks_one_invariant_at_version_4` | SILENT-V7 |
| INV-008 (was `[x]`) | 3 | `expiry::a_fault_with_its_sums_moved_along_breaks_one_invariant_at_version_4` | SILENT-V8 |
| INV-009 (was `[x]`) | 3 | `expiry::a_fault_with_its_sums_moved_along_breaks_one_invariant_at_version_4` | SILENT-V9 |
| INV-010 (was `[x]`) | 3 | `expiry::a_fault_with_its_sums_moved_along_breaks_one_invariant_at_version_4` | SILENT-V10 |
| LIFE-027 (was `[x]`) | 3 | `expiry::a_fault_with_its_sums_moved_along_breaks_one_invariant_at_version_4`; `expiry::v11_allows_an_over_cleared_approval_to_be_cleared_or_expired` | SILENT-V11, V11-OLD, V11-ANY |
| INV-012 (was `[x]`) | 3 | `expiry::a_fault_with_its_sums_moved_along_breaks_one_invariant_at_version_4` | SILENT-V12 |
| INV-013 | 3 | `expiry::a_fault_with_its_sums_moved_along_breaks_one_invariant_at_version_4` | SILENT-V13 |
| INV-014 (was `[x]`) | 3 | `expiry::a_fault_with_its_sums_moved_along_breaks_one_invariant_at_version_4` | SILENT-V14 |
| INV-015 (was `[x]`) | 3 | `expiry::a_fault_with_its_sums_moved_along_breaks_one_invariant_at_version_4` | SILENT-V15 |
| INV-016 (was `[x]`) | 3 | `expiry::a_fault_with_its_sums_moved_along_breaks_one_invariant_at_version_4` | SILENT-V16 |
| INV-030 | 3 | `expiry::a_fault_with_its_sums_moved_along_breaks_one_invariant_at_version_4` | SILENT-V19 |
| PROOF-586 | 3 | `expiry::a_fault_with_its_sums_moved_along_breaks_one_invariant_at_version_4` | SILENT-V19, SILENT-V20 |
| INV-031 | 3 | `expiry::a_fault_with_its_sums_moved_along_breaks_one_invariant_at_version_4` | SILENT-V20 |
| INV-032 | 3 | `expiry::a_fault_with_its_sums_moved_along_breaks_one_invariant_at_version_4`; `overtaken::v21_reads_the_43_bits_of_the_sum_and_not_the_owed_numbers` | SILENT-V21, V21-48 |
| PROOF-587 | 3 | `expiry::a_fault_with_its_sums_moved_along_breaks_one_invariant_at_version_4` | SILENT-V21 |
| INV-033 | 3 | `expiry::a_fault_with_its_sums_moved_along_breaks_one_invariant_at_version_4` | SILENT-V22 |
| PROOF-589 | 3 | `expiry::a_fault_with_its_sums_moved_along_breaks_one_invariant_at_version_4` | SILENT-V22 |
| INV-036 | 3 | `expiry::a_fault_with_its_sums_moved_along_breaks_one_invariant_at_version_4` | SILENT-V24 |
| PROOF-1056 | 3 | `expiry::a_fault_with_its_sums_moved_along_breaks_one_invariant_at_version_4` | SILENT-V24, SILENT-V25 |
| INV-037 | 3 | `expiry::a_fault_with_its_sums_moved_along_breaks_one_invariant_at_version_4` | SILENT-V25 |
| PROOF-184 | 3 | `expiry::v17_v18_v23_and_inv_029_are_broken_alone_at_version_4`; `version_4::check_judges_the_outputs_that_an_image_of_version_4_counts` | SILENT-V17, V17-WF |
| INV-017 (was `[x]`) | 3 | `expiry::v17_v18_v23_and_inv_029_are_broken_alone_at_version_4` | SILENT-V17 |
| LIFE-028 (was `[x]`) | 3 | `expiry::v17_v18_v23_and_inv_029_are_broken_alone_at_version_4`; `expiry::v18_allows_a_hold_to_end_by_time_at_version_4_only` | SILENT-V18, V18-0-4, V18-OLD, V18-DECLINE |
| PROOF-644 | 3 | `expiry::v17_v18_v23_and_inv_029_are_broken_alone_at_version_4` | SILENT-V23 |
| INV-034 | 3 | `expiry::v17_v18_v23_and_inv_029_are_broken_alone_at_version_4` | SILENT-V23 |
| PROOF-545 | 3 | `expiry::v17_v18_v23_and_inv_029_are_broken_alone_at_version_4` | SILENT-INV-029 |
| INV-029 (was `[x]`) | 3 | `expiry::v17_v18_v23_and_inv_029_are_broken_alone_at_version_4` | SILENT-INV-029 |
| PROOF-1202 | 3 | `expiry::each_planted_expiry_breaks_its_own_invariant_and_no_other` | SILENT-V26, SILENT-V27, SILENT-V28, SILENT-V29, SILENT-V30 |
| LIFE-029 (was `[x]`) | 3 | `expiry::each_planted_expiry_breaks_its_own_invariant_and_no_other`; `expiry::v26_measures_from_the_end_of_the_last_closed_day_with_the_term_of_the_manifest` | SILENT-V26, P-0, V26-SECOND, V26-LATE, V26-GE, V26-ABS, V26-ANY |
| LIFE-030 (was `[x]`) | 3 | `expiry::each_planted_expiry_breaks_its_own_invariant_and_no_other`; `expiry::v27_requires_the_mark_exactly_on_an_expired_approval_with_a_posting` | SILENT-V27, V27-SET, V27-CLEAR, V27-STATE |
| LIFE-031 (was `[x]`) | 3 | `expiry::each_planted_expiry_breaks_its_own_invariant_and_no_other`; `expiry::v28_names_the_first_wrong_field_of_an_expired_approval` | SILENT-V28, V28-LEGS, V28-RESPONSE, V28-HOLD, V28-FLAGS |
| LIFE-032 (was `[x]`) | 3 | `expiry::each_planted_expiry_breaks_its_own_invariant_and_no_other`; `expiry::v29_and_v30_compare_the_second_of_an_approval_that_was_open` | SILENT-V29, V29-LATE, V29-GT, V29-ANY |
| LIFE-033 (was `[x]`) | 3 | `expiry::each_planted_expiry_breaks_its_own_invariant_and_no_other`; `expiry::v29_and_v30_compare_the_second_of_an_approval_that_was_open` | SILENT-V30, V30-MORE, V30-LESS |
| PROOF-186 | 3 | `version_4::a_well_formed_stream_of_version_4_allows_no_flag_no_break_and_no_ignored_tick`; `version_4::check_and_run_judge_a_run_of_version_4` | SILENT-recon_breaks, SILENT-ticks_ignored, SILENT-approval_flags, NOT-WELL |
| PROOF-588 | 3 | `late_fees::v14_v15_v16_and_v21_are_judged_at_version_3_only_at_a_barrier_known_to_be_clean`; `expiry::v26_to_v28_are_evaluated_at_an_unclean_barrier_too` | UNCLEAN |
| INV-019 | 3 | `late_fees::v14_v15_v16_and_v21_are_judged_at_version_3_only_at_a_barrier_known_to_be_clean`; `expiry::v26_to_v28_are_evaluated_at_an_unclean_barrier_too` | UNCLEAN |
| PROOF-591 | 3 | `expiry::the_invariants_of_version_4_are_evaluated_wherever_what_they_read_is_given` | UNKNOWN, NO-INGRESS |
| INV-020 | 3 | `expiry::the_invariants_of_version_4_are_evaluated_wherever_what_they_read_is_given` | UNKNOWN |
| PROOF-1197 | 3 | `expiry::v26_to_v28_are_evaluated_at_an_unclean_barrier_too`; `expiry::the_invariants_of_version_4_are_evaluated_wherever_what_they_read_is_given`; `version_4::check_and_run_judge_a_run_of_version_4`; `expiry::v26_measures_from_the_end_of_the_last_closed_day_with_the_term_of_the_manifest` | V26-CLEAN, V26-DIR, TERM-7 |
| LIFE-034 | 3 | `expiry::the_invariants_of_version_4_are_evaluated_wherever_what_they_read_is_given` | V26-DIR |
| PROOF-1199 | 3 | `expiry::below_version_4_none_of_v26_to_v30_is_evaluated_or_skipped` | BELOW-NAMED |
| LIFE-035 | 3 | `expiry::below_version_4_none_of_v26_to_v30_is_evaluated_or_skipped` | BELOW-NAMED |
| PROOF-1200 | 3 | `expiry::the_invariants_of_version_4_are_evaluated_wherever_what_they_read_is_given`; `version_4::check_and_run_judge_a_run_of_version_4` | 29-UNNAMED |
| LIFE-036 | 3 | `expiry::without_an_earlier_table_neither_v29_nor_v30_is_reported` | 29-ALONE |
| PROOF-197 (was `[x]`) | 3 | `late_fees::the_suite_invariants_evaluates_v1_to_v25_at_every_barrier_of_the_fee_fixtures` | BELOW-EMPTY |
| INV-011 (was `[x]`) | 3 | `expiry::below_version_4_v11_allows_the_state_cleared_alone` | BELOW-V11 |
| INV-018 (was `[x]`) | 3 | `expiry::v18_allows_a_hold_to_end_by_time_at_version_4_only` | BELOW-V18 |
| PROOF-1198 | 3 | `expiry::v29_and_v30_compare_the_second_of_an_approval_that_was_open`; `version_4::a_run_of_version_4_checks_the_epoch_it_restored` | TERM-7, RUN-ALONE |
| PROOF-1201 | 3 | `expiry::v28_names_the_first_wrong_field_of_an_expired_approval`; `expiry::each_planted_expiry_breaks_its_own_invariant_and_no_other` | V28-LEGS, V28-RESPONSE, V28-HOLD, V28-FLAGS, V28-NAME |
| PROOF-590 | 3 | `proof::check::tests::payments::a_payment_that_fails_any_check_of_the_host_or_the_application_is_not_accepted`; `proof::check::tests::payments::a_payment_counts_until_the_first_accepted_end_of_stream` | PAY-RESERVED, PAY-HOST, PAY-END |
| PROOF-1171 | 3 | `overtaken::every_invariant_holds_at_every_barrier_of_the_cases_of_overtaken_payments`; `overtaken::the_payments_taken_are_those_the_page_names`; `overtaken::a_number_is_taken_once_and_within_five_of_the_highest`; `overtaken::v22_expects_the_owed_numbers_of_the_payments_before_the_barrier` | OWED-NOT, OWED-TWICE, OWED-4, OWED-ALL |
| PROOF-1172 (was `[x]`) | 3 | `overtaken::what_v22_expects_of_payments_owed_does_not_depend_on_what_the_image_holds` | OWED-IMAGE |
| PROOF-1173 (was `[x]`) | 3 | `overtaken::v22_expects_the_owed_numbers_of_the_payments_before_the_barrier` | OWED-NAME |
| PROOF-1174 | 3 | `overtaken::v21_reads_the_43_bits_of_the_sum_and_not_the_owed_numbers` | V21-48 |
| PROOF-183 | 3 | `version_4::check_compares_a_run_of_version_4_with_the_latest_earlier_image_and_with_the_named_one` | NAMED-NOT |
| PROOF-185 | 3 | `version_4::check_compares_a_run_of_version_4_with_the_latest_earlier_image_and_with_the_named_one` | LATEST-NOT, LATEST-ONE |
| PROOF-1013 | 3 | `version_4::check_judges_the_outputs_that_an_image_of_version_4_counts` | SHORT, SHORT-V17 |
| PROOF-190 | 3 | `version_4::check_and_run_judge_a_run_of_version_4` | COMMIT-NOT |
| PROOF-191 | 3 | `version_4::a_run_of_version_4_checks_the_epoch_it_restored` | RESTORED-NOT, RUN-ALONE |
| INV-021 | 3 | `expiry::the_invariants_of_version_4_are_evaluated_wherever_what_they_read_is_given`; `late_fees::one_version_3_table_is_enough_for_v1_to_v13_v19_v20_v24_and_v25` | none of its own; the second test was red in `red3-1.log`, while the checker did not follow version 4 |

The `[x]` lines to read again: 187, 189, 192, 193, 466, 559, 702, 1057, 1060, 1172 and 1173 are still true, each now asked of a version 4 run or image (1057: below version 3). 188 holds with the new text. 1054 is about versions 1 and 2 alone; its test in `fees.rs` is unchanged and passes, and I planted nothing against it.

## Items of the plan

| Item | Done |
|---|---|
| `BREAKS.md` B-107 | the sentence is there; I removed the fix in a clone and the guard stayed green (`logs/b107.log`) |
| `world-design.md` §8.3 | already says step 5; nothing to change |
| `engine-design.md` §5.4, step 4 | names the run constants |
| README | versions 1 to 4; `check` and `run --check-invariants` judge V26 to V30 |
| `attack invariants --case` | each image must have been judged by at least one invariant (`image judged`), with and without `--case`; `cases()` is unchanged |

## The leg of part 3

At `feaac24e`, clean tree, under the machine lock, built before it was taken.

| Run, 31 December | Result | Load, start and end | Suspend lines |
|---|---|---|---|
| `cargo test -p nc-gym-card -p nc-gym-card-oracle --no-fail-fast`, 15:48 to 16:08 | 3122 passed, 0 failed, 18 ignored | 13.92 and 9.55 | 18 and 18 |
| `cargo test --release -p nc-gym-card --test settle`, 16:08 | 203 passed, 0 failed, 0 ignored | 9.34 and 10.36 | 18 and 18 |

Names against part 2's leg (`logs/names-part3.txt`): 24 new, 2 gone, no other result. The two gone are the old tests of `version_4.rs`, which required that nothing be evaluated.

## Decided by the author, part 3

8. **V18 allows `PENDING` to `EXPIRED` at version 4**, as LIFE-028 says ("from 0 to another state"): two barriers may stand further apart than the term.
9. **V28 reports one violation per approval**, the first wrong field, as PROOF-1201 says.
10. **The streams of the late fee and of overtaken payments run at versions 3 and 4** in the same tests (`late_fees.rs`, `overtaken.rs`). Their names still say version 3.
11. **The branch for a version above 4 stays in `check_image`, `transitions` and `check`.** No accepted manifest reaches it; only `not_followed(5)` is tested.

## Not verified, part 3

- PROOF-190 says the image is "read back from disk". The test counts the epochs checked; no plant judges the live table in its place.
- INV-021 has no plant of its own.
- A26 at version 4, as above.
- The refusal inside `check_image` and `check` at version 5 (decision 11).
- No attack suite as a command, no `attack mutants`, none of the 18 ignored tests, no other leg of the gate.

## Merged (16:34, 31 December, by the coordinator)

The zero-context inspection (`INSPECT.md` beside this page) says MERGE at `feaac24e`: no blocking finding, no line to reopen, 42 of 49 own plants red, both correct runs repeated with the stated digests. `cc/v4` is fast-forwarded to `feaac24e` and pushed. The seven non-blocking findings (first: two tests for V26, beside an earlier image and with the day from the last step) go to the comparison lane, which runs on top of this head, and to step 2. Not run on this head by anyone but the author: the whole leg and the release settlement; no gate.
