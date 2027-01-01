# Step 3 of version 4: the attack suites

Branch `cc/v4-suites` in `/home/julian/Projects/nanocrick-v4b`, from `8c05b6cb`, head `21c5b716`. Not pushed. Nothing under `crates/` or `conformance/` is changed. New requirement lines: none, so PROOF-680 to 683 are free.

**No mutant survived and no break was found.** B-108 is free.

## The commits

| Commit | What |
|---|---|
| `b7f08fff` | failing tests: kills over L26 and `expiry` |
| `ad915425` | failing tests: `matrix` and `determinism` over `expiry` |
| `870a6cfb` | failing tests: the 24 mutants |
| `1a387ba3` | the three small things from the inspection of step 2, in a commit of their own |
| `0957760f` | the suite `kills`, with the floors |
| `2ac4fee5` | the suites `matrix` and `determinism` |
| `382b487f` | the 24 entries of `mutants.txt` |
| `46977d28` | markers, §5.5 of the design, README |
| `21c5b716` | `tests/proof-matrix/payments.rs`: the filter for the streams of version 1 sets aside those of version 4 too |

The red run (`logs/red1.log`) is of the three test commits together over the code of `8c05b6cb`: 120 passed, 15 failed. 14 of the 15 were meant to fail. The other was an error of mine: the test of L26 without a stop also asked for the savepoint bytes of T8. The first run with the code (`logs/green1.log`) showed a second error of mine, 13 lines expected where a version has 19. Both are repaired with the code. That run's other red test was the one that holds the floors to half of the counts, which is why the floors were measured anew.

## The lines

Plants: `plants.py`, `logs/plants1.log`, 31 rows, all red; `listplants.py`, `logs/listplants.log`, 8 rows, all red. The tests were green without a plant before and after.

| Line | Test | Red because | Plants |
|---|---|---|---|
| 1223 | `kills::tests::at_every_scale_l26_has_its_fixed_plans_and_one_aimed_run`; `proof-kill a_run_killed_on_both_sides_of_two_expiries_...` | no such case | L26-AT-FAST-GONE, KILL-1-EARLY, KILL-2-EARLY, KILL-3-LATE, KILL-4-EARLY |
| 1224 | `kills::tests::a_killed_run_of_l26_...`, `a_finished_schedule_...` | no such case | NO-LAST-7, NO-LAST-STATE-8, NO-LAST-SECOND-8, NO-LAST-HOLDS, ENDS-NOT-OWED |
| 1225 | `kills::tests::the_kills_over_each_stream_of_rules_version_4_...` | L26 was counted as version 1 | L26-AS-3, EXPIRY-AS-2, NO-LINES-OF-4 |
| 1226 | `a_killed_run_of_l26_...` | no such case | ONLY-TOO-LOW, ONLY-TOO-HIGH, L26-NOT-COMPARED |
| 1227 | `from_the_scale_release_on_expiry_runs_...`; `proof-kill the_fixed_plans_and_a_seeded_schedule_over_expiry_...` | no such case | SEEDS-2, SEEDS-AT-FAST, KILLS-24 |
| 1228 | `each_scale_of_the_matrix_...`, `expiry::a_cell_and_a_process_and_two_processes_...` | not among the streams | MATRIX-WITHOUT |
| 1229 | `each_scale_of_determinism_...`, the same | not among the streams | DETERMINISM-WITHOUT, DETERMINISM-OTHER-STREAM, DETERMINISM-RUNS-ONE |
| 1230 | `matrix::tests::a_cell_over_expiry_...`; `expiry::two_runs_of_expiry_...` | green at once | MATRIX-BLIND; DETERMINISM-BLIND-DIGEST, DETERMINISM-BLIND-ROOT |
| 1231 | `mutants::the_list_holds_each_mutant_of_the_expiry_...`, `the_rows_of_the_expiry_mutants_name_the_cases_...` (green at once) | the list had none | ENTRY-GONE, OTHER-CASE, OTHER-CHANGE; DESIGN-CASE, DESIGN-ROW-GONE |
| 1232 | `mutants::each_mutant_that_decides_from_its_own_memory_...`; the run of the mutant itself | the list had none | SILENT-GONE, SILENT-L26 |
| 1235 | `the_schedule_over_year_...`, `a_finished_schedule_...`, both tests of 1223 and 1226 | no such case | L26-NOT-KEPT, L26-NOT-OWED |
| 459 | over L26 | no such case | L26-FIXED-GONE |

- **Where the four kills landed** is read from `kills.txt` of the run: after the commit of 5, at the TICK of 9 January, after the commit of 9, at the TICK of 13 January, with the survivors 5, 8, 9 and 12. The places of the two TICKs are searched in the stream.
- **1226** changes the last barrier to what the line names, one change at a time: slot 7 `OPEN` with its hold, `confirmed_holds` 20,000, another egress. Beside them each of the five values goes one below and one above. The check of the values has to notice each by itself, without the oracle.
- **Which stream a case of `determinism` ran.** Already at `8c05b6cb` a test compared the two run directories with the fixture. For `expiry` it now also asks each of the two processes for its own digest file with the digest of `expiry`, and for 71 epochs.

## The 24 mutants

Official runner (`mutants::the_mutants_of_rules_version_4_are_killed`), head `21c5b716`, `logs/mutants.log`: **24 of 24 killed**, each by the case named in §11.2, and the silent test of `M-HOLD-MEMORY` passes on that mutant. One turn of 2,313 s, **38.6 minutes of the lock**. That includes the fast tier over the copy without a change, which the runner asks for first. The runner prints no time for each mutant, so there is none here; 96 s is the turn divided by 24, baseline included.

The last column is the first difference reported in the run beforehand.

| Mutant | Word | Case | Fate | What the case says |
|---|---|---|---|---|
| `M-HOLD-NEVER-ENDS` | rules-6.1 | L1 | killed | epoch 9, slot 1, open_to_buy: required 50000, found 20000 |
| `M-HOLD-AT-VERSION-3` | rules-6.1 | L21 | killed | epoch 9, slot 1, open_to_buy: required 20000, found 50000 |
| `M-HOLD-END-EXCLUSIVE` | rules-6.1 | L2 | killed | epoch 9, slot 1, open_to_buy: required 50000, found 20000 |
| `M-HOLD-FROM-REQUEST` | rules-6.1 | L23 | killed | epoch 5, slot 1, open_to_buy: required 20000, found 50000 |
| `M-HOLD-AT-ANY-STEP` | rules-6.1 | L25 | killed | epoch 9, slot 7, state: required 2, found 4 |
| `M-HOLD-TERM-OF-7` | rules-6.1 | L20 | killed | epoch 3, slot 1, open_to_buy: required 50000, found 20000 |
| `M-HOLD-BEFORE-POSTING` | rules-6.1 | L4 | killed | epoch 9, slot 7, state: required 2, found 4 |
| `M-HOLD-END-OF-CLOSED-DAY` | rules-6.1 | L31 | killed | epoch 9, slot 1, open_to_buy: required 50000, found 10000 |
| `M-HOLD-ONE-PER-STEP` | rules-6.1 | L31 | killed | epoch 9, slot 1, open_to_buy: required 50000, found 40000 |
| `M-HOLD-FIRST-WITHIN-TERM` | rules-6.1 | L32 | killed | epoch 9, slot 1, open_to_buy: required 40000, found 20000 |
| `M-HOLD-MIDNIGHT-WRITTEN` | rules-6.1 | L10 | killed | epoch 8, slot 7, settled_s: required 882000, found 864000 |
| `M-HOLD-LATE-KEEPS-SECOND` | rules-6.3 | L5 | killed | epoch 10, slot 7, settled_s: required 781200, found 777600 |
| `M-HOLD-LATE-NOT-COUNTED` | rules-6.3 | L5 | killed | epoch 10, slot 3, cycle_purchase_count: required 1, found 0 |
| `M-HOLD-ONLY-NAMED` | rules-6.1 | L1 | killed | the stopped run against the uninterrupted one: epoch 9, slot 1, AUTH, byte 8 (open_to_buy): 32 and 80 |
| `M-HOLD-SECOND-KEPT` | rules-6.1 | L1 | killed | epoch 9, slot 7, settled_s: required 777600, found 122400 |
| `M-HOLD-NOT-RELEASED` | rules-6.1 | L1 | killed | epoch 9, slot 1, open_to_buy: required 50000, found 20000 |
| `M-HOLD-AFTER-OPEN-TO-BUY` | rules-6.1 | L11 | killed | the run ends with an error, V14 |
| `M-HOLD-LATE-NOT-POSTED` | rules-6.3 | L5 | killed | the run ends with an error, the debug assertion |
| `M-HOLD-LATE-CAPPED` | rules-6.3 | L27 | killed | epoch 10, slot 1, open_to_buy: required -10000, found 0 |
| `M-HOLD-LATE-CLEARS` | rules-6.3 | L5 | killed | epoch 10, slot 7, state: required 4, found 2 |
| `M-HOLD-LATE-UNMARKED` | rules-6.3 | L5 | killed | epoch 10, slot 7, flags: required 4, found 0 |
| `M-HOLD-LATE-OVER-UNMARKED` | rules-6.3 | L7 | killed | epoch 10, slot 7, flags: required 6, found 4 |
| `M-HOLD-LATE-RELEASES-AGAIN` | rules-6.3 | L12 | killed | epoch 11, slot 1, open_to_buy: required -20000, found 10000 |
| `M-HOLD-MEMORY` | rules-6.1 | `L26-aimed` | killed | the killed run |

Each was also run alone beforehand, in a debug build of its own against its named test (`pre.py`, `logs/pre.log`, 55 s for all), to read **why** it fails. Every one fails in its case at the values the example is there for, with these to know of:

- **`M-HOLD-ONLY-NAMED` is caught in L1 only by the stopped run.** The uninterrupted run passes on it. The source hands on the whole stream in one pull of up to 4,096 records, and a slot named in the current pull stays named at each step. After the restart nothing names slot 7. So the row of the table is right, since the case holds the stop, but a case without a stop would not see this defect.
- **`M-HOLD-LATE-NOT-POSTED` dies of a debug assertion**, "still due after the visits", before any value is compared. The mutants are run in debug builds. What the release build says of it was not tried.
- **`M-HOLD-BEFORE-POSTING` had to drop a guard as well.** `end_holds` leaves an approval alone that is due. With that guard, looking before posting changes nothing, so that moving the call alone is no defect. The entry looks first and without the guard.
- **`M-HOLD-AFTER-OPEN-TO-BUY`** already fails the invariants of the run (V14), and the run stops there.

## Floors of `kills`

Half of what is evaluated. `logs/floors.log`, release build.

| Assertion | Counts before, `fast` / `release` | Counts now | Floors before | Floors now |
|---|---|---|---|---|
| survivor's ingress offset | 165 / 2149 | 169 / 2226 | 82, 1074, 5134 | 84, 1113, 5172 |
| survivor's header equals the reference | 165 / 2149 | 169 / 2226 | 82, 1074, 5134 | 84, 1113, 5172 |
| no image for survivor 0 | 25 / 122 | 27 / 128 | 12, 61, 202 | 13, 64, 205 |
| resumed at the survivor's offset | 157 / 1854 | 163 / 1929 | 78, 927, 4364 | 81, 964, 4402 |
| first epoch after the survivor | 68 / 1030 | 73 / 1093 | 34, 515, 2180 | 36, 546, 2212 |
| a life resumed above record 0 | 9 / 92 | 10 / 96 | 4, 46, 207 | 5, 48, 209 |

`long` is computed: the sum the comment had, and the additions of `release`, since `long` adds nothing at version 4. It has not run.

Of the 83 kills over version 4 at `release`, none landed in a `dlq` commit: two such plans were drawn, and neither L26 nor `expiry` has a dead letter.

## The runs

Every turn is in `logs/turn.txt`, no suspend in any (18 before and after). Load is that at the start of the turn.

| Run | Head | Result | Lock | Load |
|---|---|---|---|---|
| whole leg, first | `46977d28` | 3,220 passed, **1 failed**, 19 ignored | 19.2 min | 6.6 |
| whole leg, final | `21c5b716` | **3,221 passed, 0 failed, 19 ignored** | 16.2 min | 16.5 |
| settlement, release | `21c5b716` | 203 passed | 2 s | 6.0 |
| suites, both scales | `46977d28` | all passed | 58 s | 5.9 |
| ignored tests, first part | `46977d28` | 10 passed | 6.3 min | 3.0 |
| the 24 mutants | `21c5b716` | 1 passed, 24 of 24 killed | 38.6 min | 7.5 |
| ignored tests, long part | `21c5b716` | 2 passed | 2.5 min | 7.2 |

**The failure of the first leg was mine.** `payments::the_streams_of_version_one_stay_in_both_suites_as_they_were` filters the later versions' streams out of both suites and did not know `expiry`. I had not put it in my focused set. The filter now takes the lists of versions 2, 3 and 4; what the test requires of version 1 is unchanged. `21c5b716` changes that test alone, so the suites and the first part of the ignored tests were not repeated.

Names against the leg at `8c05b6cb` (3,209 passed, 0 failed, 18 ignored): none gone, 13 new (12 that run, 1 ignored), no other result.

| Suite | `fast` | `release` |
|---|---|---|
| `kills` | 16 cases, 1.1 s | 106 cases, 11.5 s |
| `matrix` | 96, 3.4 s | 504, 18.2 s |
| `determinism` | 7, 0.4 s | 10, 1.3 s |
| `oracle` | 135, 5.2 s | 189, 11.7 s |
| `invariants` | 9, 1.4 s | 56, 3.0 s |

Of the 19 ignored tests 13 were run, in release but for the mutants: the two over the world sets, `alloc`, three of `proof-compare` with the year, two of `world-params`, `errors` and `sim` at `release` and at `long`, and the 24 mutants. Six were not: `measure`, `external`, the two other parts of the mutant list, and two helper processes that do nothing by themselves.

## The items of the plan

| Item | Now |
|---|---|
| a case for ENGINE-SETTLE-087 | optional by decision 4; not added |
| a flush of standard error in `end_holds` | **Reported, no line written.** Rust's standard error has no buffer, so that a flush with nothing written makes no system call and prints nothing. No test could tell it from its absence but by reading the source. A write is another matter: RUN-093 forbids it |
| the ignored tests, once in release | see *The runs* |
| my own list | `L26-aimed` and 1223 to 1232 and 1235: done. The test of a manifest of version 5: still to be replaced when version 5 is merged. `NO_APPROVAL` on an `OPEN` approval: left as it is |

## From the inspection of step 2

- The test of a manifest of version 5 cites PROOF-666, which it asserts.
- In the test of 1233 every exit code is asserted with the row, the example and the epoch. With a checker that sees the second, the message begins `row 1, L1, epoch 9` (`logs/row.log`).
- The comment in `proof-matrix/expiry.rs`: of the three fixtures `hostile-expiry` alone has dead letters.
- **L9, L14, L21 and L29.** That only the named example sees the defect holds **among the 33 worked examples**, which is all that run covered. In the whole suite other cases see three of them too, as the inspector found: `L1-versions-3-4` for L21 and L29, `hostile-fees` for L21, `expiry` and `hostile-expiry` for L14. Only L9 is alone in the whole suite.

## For the closing

- The rows of `RESULTS.md` for the suites at `release`, and the whole list of 114 mutants.
- The README section on version 3 says which suites run which version; version 4 stands in one paragraph above it.
- `kills` at `long` has floors that are computed.

## Decided by the author

- **The values at the end of F0 and of L26 go through one check** with a table for each stream, as do the two sets of four plans.
- **The seeds over `expiry` are 816 to 818**, the next free range.
- **A test reads the cases of the 24 rows from the design**, so that the table and the list cannot part.
- **The ids begin with `M-HOLD-`**, and they cover the words `rules-6.1` and `rules-6.3`, where the expiry and the posting stand.

## Not verified

- `kills`, `matrix` and `determinism` at `long`.
- The other 90 mutants.
- `measure` and `external`, by their ignored tests.
- The other attack suites, and the rest of the gate.
- The plants ran against the tests named here and one at a time.

## Merged

1 January 2027, 02:46. Inspection (`INSPECT.md`): MERGE, no blocking finding. `cc/v4` fast-forwarded to `21c5b716` and pushed; the remote shows it. The inspection's findings 3 and 5 go to the closing step; finding 1 strikes the flush item of `out/v4/TODO.md`; finding 2 (floors of `kills` do not notice a missing stream) is recorded for the hardening work after the last version.
