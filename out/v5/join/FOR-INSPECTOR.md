# For the inspector: the joining step of rules version 5

Branch `cc/v5-join` in `/home/julian/Projects/nanocrick-v5`, from `e667a48b` to `cad10849`, local only:

- `61b1de3f` the text of three requirement lines
- `3c94f941` the code and its tests
- `a84e3385` markers, README, B-107
- `cad10849` four more lines with their tests (`PROOF-004`, `582`, `585`, `1051`)

No change under `crates/` or `conformance/`.

## The merged head before any change

**Not green: 5 tests fail at `e667a48b`.** 44 targets, 3,154 passed, 5 failed, 17 ignored; release settle 208 passed. 30 December, 17:14:50 to 17:53:58, no suspend, load 34 to 38 (`leg0.log`, `leg0-settle.log`). It ran in a clone of that commit, not in the worktree, so that the worktree was free.

The five use 5 as the version that is not known. Since the world lane brought `Rules::V5`, it is known. The pipeline lane's page names all five in advance. The program is right. All five already had a row for 6; three of them lost their row for 5, and two keep one with another expectation:

- `run::inputs::tests::a_manifest_of_another_rules_version_is_refused`
- `run-start`: `a_manifest_of_another_rules_version_or_with_a_wrong_derived_line_is_refused`
- `proof-core`: `versions::a_command_removes_nothing_before_it_refuses_a_manifest_that_gives_no_run_constants`
- `proof-core`: `versions::every_command_names_the_unknown_version_of_a_run_directory_whose_manifest_has_the_lines_of_version_2`
- `proof-core`: `pipeline::a_manifest_that_is_refused_is_refused_for_itself_whatever_partition_the_run_or_a_plan_has`

This leg came late: the lock queue was long, and the code of the join was written before its result was there.

## What was run

All at `cad10849` in the worktree unless said otherwise.

| Run | When | Result |
|---|---|---|
| Gate, legs 1 to 4 (`gate/`) | 30 Dec, 21:06 to 21:43, before the suspend of 21:43:36 | green; workspace 3,843 passed, 0 failed, 21 ignored |
| Gate, legs 5 to 9 (`gate-rerun5/`, run by the coordinator) | 31 Dec, 13:30 to 13:48, no suspend | green; card-year 3,209 passed, 0 failed, 17 ignored; release settle 208 passed |
| `proof-core` and four plants (`hold2.log`, a clone) | 31 Dec, 12:14 to 12:16, no suspend | 259 passed |
| Tests, end to end, versions 1 to 4, plants (`hold1.log`, a clone, unsquashed commits) | 30 Dec, 16:11 to 17:14, no suspend | the last round is green |

In `gate/`, leg 5 spans the suspend of 30 December 21:43:36 to 31 December 11:15:08 (48,756 s). I count nothing of `gate/` from leg 5 on; `gate-rerun5/` takes its place. Both summaries name `cad10849` and 0 changed files.

**Test names against the base leg** (card-year leg, `e667a48b` to `cad10849`): 5 names gone, 55 new. The five are renamed because they now cover more versions or sets; no test was dropped.

The machine was suspended on 30 December from 14:14:53 to 15:12:46. No test and no `card-year` run of mine was running then: all were waiting for the lock. So none had to be repeated for it.

## What was joined

The lanes were merged before this step (`eb745c0f` pipeline, `1322f805` world, `e667a48b` wire edge, documents only). Git shows no file in those merges that was settled by hand. What did not fit was in the content:

- Five tests took 5 for an unknown version; they take 6.
- `start` and the commands knew no version to apply beside that of the manifest; `src/run/change.rs` brings it.
- Kill plans, the finishing life and the reference life split three operators; they split four from version 5 on.
- `Settlement::constants()` first stood inside the text that the mutant M-SETTLE-MEMORY replaces; it has a block of its own.

**Look first at** `src/run/change.rs`, `src/run/start.rs` and `check_partitions` in `src/proof/run_cmd.rs`, then at `tests/change.rs`.

## Claims to check

1. **A version 5 year runs end to end** (`e2e.sh`, `e2e.log`, release binary). `limits`: generated, well formed, run, and equal to the oracle at all 367 barriers and over both sinks; digest `a06ff7ac…`, the one the world lane recorded. `fees` (366 barriers) and `expiry` (71) likewise.
2. **A year that changes from 4 to 5** at epoch 1, 183 (July) and 214 (the last offered barrier): `compare --epochs all` finds no difference, and `export.bin`, `egress.bin` and `dlq.bin` are equal to those of the run without a change. Epoch 215 is refused with `CARD-E-VERSION`, exit 64. On a smaller stream `tests/change.rs` does the same at every offered barrier.
3. **Kill runs at version 5** (`--kill-seed 3` and `4`) end with the same digest.
4. **Versions 1 to 4 did not move.** `zz_same.rs` prints digests of streams, manifests, egress, dead letters and tables over 5 sets, 4 versions, 5 seeds and 3 mutations each, in two partitions: 500 lines, equal to `c73a4fde`. The head side is the program of `b1b9a122`, an unsquashed commit of mine; the only later change to program code moved `Settlement::constants()` to a block of its own.
5. **`?` is gone** from `run`, `report summary` and `report decisions` for response 5 and state 4.
6. **The four world gaps** (`WORLD-415`, `417`, `118`, `119`) have tests, and plants W1 to W4 for them. I45 and I46 are caught by tests that were already on the merged head.
7. **The oracle gaps** of `TODO.md` have tests: request numbers across 32,768, two bad parameters at version 5, `last_statement` at version 5, an epoch repeated after a `LIMIT_SET`. `vectors.json` still has no number above 32,768.

## Requirement lines whose text changed

- **`NC-GYM-CARD-PROOF-530`**
  - Before: If `Options::validate` refuses the options that the flags of `card-year run` give, then `card-year run` shall exit 64 before it creates a directory, generates a stream or takes a lock.
  - After: If `Options::validate` refuses the options that the flags of `card-year run` give, or their partition does not split the operators of the rules version that the run is to apply to the stream to be made, or to the stream in the directory where `check_inputs` finds nothing to refuse before the partition, then `card-year run` shall exit 64 before it creates a directory, generates a stream or takes a lock.
- **`NC-GYM-CARD-PROOF-711`**
  - Before: If `Options::validate` of the engine leaf refuses the topology of a `--kill-at` plan, then `card-year run` shall exit 64 before it creates a directory or starts a life.
  - After: If `Options::validate` of the engine leaf refuses the topology of a `--kill-at` plan, or its partition does not split the operators of the rules version of the stream to be made, or of the stream in the directory where `check_inputs` accepts that stream, then `card-year run` shall exit 64 before it creates a directory, takes a lock or starts a life.
- **`NC-GYM-CARD-PROOF-540`**
  - Before: … `card-year run` shall obtain the manifest by calling `check_inputs` with the options its flags give, before it reads …
  - After: … `card-year run` shall obtain the manifest, and with it the rules version by which it judges a partition before it takes a lock, by calling `check_inputs` with the options its flags give, before it reads …

The wording of 530 goes one step beyond the pipeline lane's proposal: it says the version the run "is to apply", because `--apply-rules 4` over a stream of version 5 needs a partition of three.

## Lines set to `[x]`

`mark.py` holds all but the four of `cad10849`. 73 lines: `ENGINE-RUN-037`, `045`, `136`, `210` to `227`; `RULES-SWITCH-001` to `006`, `008` to `011`, `037` to `039`, `043`, `053`; `RULES-LIFE-003`; `RULES-WIRE-143`; `PROOF-004`, `206`, `575`, `577`, `582`, `585`, `597`, `646`, `666`, `1050`, `1051`, `1065`, `1191` to `1195`, `1205`, `1206`, `1237` to `1241`, `1243`, `1245` to `1253`, `1314`. `ENGINE-RUN-144` was `[x]` already and is true now. `PROOF-530`, `540` and `711` stay `[x]`.

## Lines left `[ ]`, and what is missing

- `PROOF-1196`, `1242`: the lines about statements are printed at version 2 only. The repair is on the unmerged branch `cc/v4-v3`.
- `RULES-WIRE-013`: the life record that `SWITCH-018` describes does not exist.
- `SWITCH-007`: needs a first part that is killed and resumed (kill lane).
- `PROOF-1274` to `1279`, `LIMIT-048` to `051`: the checker does not follow versions 3 to 5, see B-107.
- Open lines below `1190` that name version 2 or 3 or higher (`579`, `580`, `583`, `584`, `586` to `591`, `1052` to `1099`, `1170` to `1189` and others): reports, checker and attack suites of version 3. I read the list for lines this step made true and found the four of `cad10849`; I did not judge the others one by one, and some may hold already.
- `PROOF-1254` to `1273`, `1281` to `1313`, `1315` to `1317`, and the rest of `SWITCH-012` to `052`: the proof lanes. For `1303` a thread count with `apply_version` 4 is missing.

## Breaks entered

- **B-107**, open: `card-year check` reports violations over correct runs of versions 3, 4 and 5. It is a defect of the checker, not of the claim, and older than version 5: the checker asks whether the version *is* 2 where it means 2 or higher. The repair is not small, and one exists on `cc/v4-v3`, so I did not write a second. On 30 December at 15:30 no other local branch had a B-107.
- **B-106 is taken twice, not by me:** `cc/v3-attacks` ("Under another name `attack errors` could still build its pipeline without `assemble`") and `cc/v5-pipe`, now in `cc/v5` ("`card-year run` blames the partition for a manifest of a rules version it does not know"). Whoever merges the two has to renumber one.

## Plants

`plants.py build`, then `run` under the lock; `plants.log`. 33 plants and a control without a change, which is green (222 tests).

| Plant | What | Outcome | Tests that turned red |
|---|---|---|---|
| J01 | version 3 is admitted to a stream of 5 | caught | 5: `assemble_refuses_a_version_that_the_manifest_does_not_admit_before_it_calls_the_tick_function` and others |
| J02 | version 4 without a stop is not refused | caught | 3: `of_several_faults_the_first_in_the_order_of_the_steps_is_named` and others |
| J03 | a limit whose CRC is wrong does not count before the stop | caught | 1: `a_stop_behind_a_record_of_kind_6_is_refused_also_when_that_record_is_a_dead_letter` |
| J04 | a stop at a CHECKPOINT that the host refuses passes | caught | 1: `a_stop_that_is_no_barrier_of_the_run_is_refused_whether_or_not_the_change_is_checked` |
| J05 | an unchecked change lifts the refusal of a stop at no barrier too | caught | 1: `a_stop_that_is_no_barrier_of_the_run_is_refused_whether_or_not_the_change_is_checked` |
| J06 | the constants of a first part have another tag | caught | 9: `a_process_told_to_apply_version_4_to_a_stream_of_version_5_gets_the_constants_of_its_manifest_with_another_r_alone` and others |
| J07 | settlement gets version 5, the operators version 4 | caught | 3: `a_year_that_changes_its_rules_at_a_savepoint_has_the_digest_of_one_that_did_not` and others |
| J08 | a run past its stop stands at it | caught | 2: `stands_at_stop_answers_yes_at_the_newest_image_alone_and_changes_nothing` and others |
| J09 | a life does not say that it applied version 4 | caught | 3: `a_year_that_changes_its_rules_at_a_savepoint_has_the_digest_of_one_that_did_not` and others |
| J10 | every life says which version it applied | caught | 15: `a_count_of_0_is_printed_beside_the_names_that_versions_4_and_5_add` and others |
| J11 | the applied line may stand anywhere | caught | 2: `an_applied_line_is_written_behind_its_life_and_read_only_there` and others |
| J12 | the applied line may name any version | caught | 1: `an_applied_line_is_written_behind_its_life_and_read_only_there` |
| J13 | the count of requests refused at the limit is not printed | caught | 3: `a_count_of_0_is_printed_beside_the_names_that_versions_4_and_5_add` and others |
| J14 | version 3 names the state of version 4 | caught | 1: `no_command_over_a_lower_version_names_what_a_higher_one_adds` |
| J15 | a first part is asked for its barrier again and starts | caught | 1: `a_first_part_asked_for_again_at_its_barrier_applies_nothing_and_ends_as_at_the_barrier` |
| J16 | a change is taken beside --fresh | caught | 1: `a_version_without_a_stop_a_stop_without_a_version_and_either_beside_another_way_to_run_are_usage_errors` |
| J17 | the partition is judged by the version of the manifest | caught | 2: `a_year_that_changes_its_rules_at_a_savepoint_has_the_digest_of_one_that_did_not` and others |
| J18 | a first part to the end is held to the numbers of version 5 | caught | 1: `unchecked_change_lets_version_4_pass_the_first_limit_and_changes_no_other_run` |
| J19 | a life drops the version it is told | caught | 3: `a_first_part_asked_for_again_at_its_barrier_applies_nothing_and_ends_as_at_the_barrier` and others |
| J20 | a life at its barrier starts again | caught | 1: `a_first_part_asked_for_again_at_its_barrier_applies_nothing_and_ends_as_at_the_barrier` |
| J21 | a kill plan of version 5 draws from the partitions of three | caught | 2: `from_version_5_on_the_fifth_draw_picks_among_the_eight_partitions_of_four_operators` and others |
| J22 | the finishing life after explicit plans has three operators | caught | 2: `explicit_plans_that_do_not_end_in_finish_get_a_finishing_life_with_defaults_and_no_tail` and others |
| J23 | the reference of a kill run has three operators | caught | 2: `a_kill_run_of_version_5_has_the_digest_of_the_run_without_a_kill` and others |
| J24 | the default name leaves the version out above 2 | caught in `hold2` | 1: `the_default_directory_name_of_versions_3_to_5_hashes_their_settings_and_the_version_line`, written because the plant survived the first run |
| J25 | the output leaves the version out above 2 | caught | 2: `a_run_of_version_4_or_5_ends_well_and_counts_what_its_version_adds` and others |
| J26 | the process that has been told no version applies 4 | caught | 7: `a_stream_of_version_5_runs_to_the_same_end_in_every_partition_of_four_operators` and others |
| J27 | the order of the refusals: the partition before the missing stop | caught | 1: `of_several_faults_the_first_in_the_order_of_the_steps_is_named` |
| W1 | first day of the limits cut to 255 | caught in `hold2` | 1: `a_first_day_and_a_spread_above_255_days_time_the_limits_as_the_draws_say` |
| W2 | a limit in the last millisecond counts as beyond | caught in `hold2` | 1: `a_limit_in_the_last_millisecond_of_the_range_is_written` |
| W3 | W6 passes over a limit between TICK and CHECKPOINT | caught | 1: `w6_is_reported_at_a_limit_between_a_midnight_tick_and_its_checkpoint` |
| W4 | W7 passes over a limit behind the end | caught | 1: `w7_is_reported_at_a_limit_behind_the_end_of_the_stream` |
| I45 | check-stream lets the fields of a LIMIT_SET pass | caught | 1: `w3_is_reported_for_a_field_no_limit_has_every_payload_byte_included_and_for_a_category_above_6` |
| I46 | check-stream takes a LIMIT_SET on any slot | caught | 2: `w11_is_reported_for_a_limit_not_addressed_to_an_auth_slot_and_w20_does_not_judge_it` and others |

All 33 are caught. In the first run W1 and W2 ran no test, because my filter was wrong; that run says nothing about them. J07 is seen by the command tests alone, not by `tests/change.rs`.

## Decided by the author, for `DECISIONS-FOR-REVIEW.md`

1. A first part (`--apply-rules 4 --stop-at-epoch E`) is attested by an `applied` line in `epochs.tsv`, written together with the `life` line.
2. A whole run with `--apply-rules 4 --unchecked-change` prints the usual summary, with the manifest's version in its `rules` line, and is not held to the manifest's expected numbers. The other reading is to print the applied version.
3. `--unchecked-change` in a kill run is accepted and not passed on to the lives.
4. A partition of four over a manifest of an unknown version exits 65; at the base it was 64. `RUN-045` puts the manifest first.
5. The kill schedule's partitions at version 5 (`PROOF-1253`) and the default topology of the finishing and reference lives are done here, although kills belong to the proof lanes: without them `run --kill-seed` and `--kill-at` do not work at version 5.

## Not verified, and not done

- The engine part of the code was written minutes before its tests, against the order of the workflow. The only red run was a compile failure, since `apply_version` did not exist. The plants stand in for it.
- Items 181 and 191 of the backlog are not worked on here. `OPS-061` and `OPS-064` have tests in `tests/ops/limit.rs`; what the notes of the pipeline lane leave out I did not add. The provisional-text inspections were not traced point by point.
- Nothing here was read by anyone but me.
- A first part that is killed and resumed (`SWITCH-007`), and a changed year under the kill, barrier, sim and attack suites. For the proof lanes; ready for them are `--apply-rules`, `--stop-at-epoch`, `--unchecked-change` on `run` and `life`, the `applied` line, and kill plans in partitions of four.
- `attack mutants` was not run. That each mutant still finds its text is tested.
- A second part run through `life` or `run` without a stop is held to the expected numbers of the manifest. A program that is wrong on purpose fails there before the comparison; the proof lanes may need a way round that.
- The end-to-end runs and the 500 lines for versions 1 to 4 were made before the commits were squashed, not at `cad10849`. After them only the place of `Settlement::constants()` changed in the program.
- The cost of the extra look at the manifest: a finished `year` (98 MB) run again took 4.0 to 4.1 s with a partition named and 4.5 to 5.1 s without, at a load of about 50. That shows no large cost and nothing finer.
- The correction "B-105, read B-107": neither my pages nor `TODO.md` name B-105, and no `TODO.md` is tracked on the branch. In the repository B-105 stands only as the heading of its own entry (`--fresh` and `compare` at version 4). So there was nothing to change. The next free number is B-108.

## Merged (17:49, 31 December, by the coordinator)

The zero-context inspection (`INSPECT.md` beside this page) says MERGE at `cad10849`: no blocking finding, no break; end to end all five sets equal the oracle at every barrier; a first part killed and resumed across the change equal, 20 other seeds included; 21 of 24 own plants red. The gate was green at this head (legs 1 to 4 in `gate/`, 5 to 9 in `gate-rerun5/`). `cc/v5` is fast-forwarded to `cad10849` and pushed. Follow-up on `cc/v5-join`, sent to the author: `SWITCH-008` (its test never starts a second part) gets its test or is reopened; tests for a stop beyond record 2,048 and for a stop in a gap of the epoch ids; a line and a test for a first part's file comparison. Break numbers are renumbered at the merge of version 4 into version 5 (B-106 here becomes B-108, B-107 becomes B-109, narrowed to version 5; next free B-110; README lines 159 and 181).

## After the inspection

Two commits on `cc/v5-join`, on `cad10849`, not pushed: `7147052a` (tests only) and `b41fb557` (PROOF-677). Nothing under `crates/` or `conformance/`.

| Asked for | Test | Plants that turn it red |
|---|---|---|
| `SWITCH-008` with a second part that begins | `tests/change.rs`: `a_second_part_begins_with_every_byte_of_the_table_and_of_the_files_that_the_first_part_left`. A TICK stands directly behind the barrier; its handler compares the table with the committed image, and the files with those the first part left | S2: the restore changes a byte of the table. S1: the start changes a byte of the older image |
| A stop beyond record 2,048 | `a_stop_and_a_first_limit_are_found_also_far_into_the_stream` (set `limits`) | P04 |
| A stop in a gap of the epoch ids | `a_stop_in_a_gap_of_the_epoch_ids_is_refused`: epoch 7 taken out, and brought back behind epoch 9 | P05, P02 |
| The file comparison of a first part | `proof-core`, `change::a_first_part_whose_files_changed_under_it_ends_with_65_and_marks_the_directory`; line PROOF-677; one sentence in the design | P19 |

- P02, P04, P05 and P19 are the inspector's plants, written again from its table. `plants-3.py` makes all six, `plants-3.log` has the outcomes: control green, each plant red in the test named here. S2 is planted in the engine, in a scratch clone only.
- S2 was added after the commits, because S1 fails at the comparison of the files and not at that of the table. The message of `7147052a` therefore names S1 only.
- **One change of the program**, in `b41fb557`: `first_part` calls `ops.stream_run(dir)` before it compares, as a whole run does. For the command it does nothing (`OsDir` has the empty default); a test needs it to change a file at that moment. Without the call the new test is red (row U0 of the log).
- The three tests of `tests/change.rs` were green at once.
- The doc comment of `with_refused_checkpoints` now says what the function inserts.
- Card-year leg at `b41fb557` (`leg-after-inspection.log`, 17:59:42 to 18:20:39, 18 suspends before and after): 3,213 passed, 0 failed, 17 ignored; release settle 208 passed. Against leg 5 of the gate: no name lost, four new.
- Not touched: points 6, 7 and 8 of the inspection, and the numbers of the breaks.

## The follow-up is merged (18:23, 31 December, by the coordinator)

`cc/v5` is fast-forwarded to `b41fb557` (two commits on the inspected `cad10849`) and pushed. The coordinator read the diff: six files, +166/−13; the one program change is ten lines in `src/proof/run_cmd.rs` (`first_part` takes the directory operations and makes the `stream_run` call a whole run makes); nothing under `crates/` or `conformance/`. Evidence at this head: the author's card-year leg (3,213 passed, 0 failed, 17 ignored; release settle 208; no suspend). **Not done at this head:** the other gate legs, and a zero-context look at the two commits; the next inspection of version 5 work (the proof lanes) starts from here and takes them in.
- The line was `PROOF-1318` in `b41fb557` (its commit message and `plants-3.log` still say so); `cc6ee683` makes it `PROOF-677`, because 1318 is in use on `cc/line`. Run after it: the two tests that read the tags or the proof design (`proof-core`, `every_line_of_the_world_leaf_at_scale_release_…`; `proof-errors`, `the_design_names_a_defective_subject_…`) and the renumbered test, all green. No test reads `proof-specs.md`.
