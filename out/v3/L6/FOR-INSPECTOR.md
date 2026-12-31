# The closing lane of rules version 3: for the inspector

Branch `cc/v3-close`, worktree `/home/julian/Projects/nanocrick-v3`, start `e1e45c60`, head `068c789d`.
Paths are inside `gym/card-year/` unless they begin with `docs/` or `/`. Not pushed, not merged.

No program code changed: `git diff --stat e1e45c60 -- crates conformance gym/card-year/src gym/card-year/oracle/src` lists only the test module `gym/card-year/src/run/inputs/tests.rs`.
Neither did a fixture or a pin: `git diff cc/card-year -- gym/card-year/fixtures/golden gym/card-year/fixtures/hostile` is empty.

## Commits

- `75ff586c` card-year: six start and check requirements are held at rules version 3 too
- `415448f5` card-year docs: the allocation test has twelve streams and 48 cases, five at version 3
- `c605108f` card-year docs: the decision on Regulation Z says that rules version 3 is built
- `b6832ecc` card-year: the judges of `errors` are held to the exit code, the next call and each digest
- `814727b5` card-year: the README says what rules version 3 does, and a test holds the digest it shows
- `78397d16` card-year: the last 64 open lines of rules version 3 are marked
- `068c789d` card-year: the suites at fast and release, January and the year under rules version 3 are recorded

## Markers

64 lines stood `[ ]` at `e1e45c60`; all 64 are `[x]` now. PROOF-269, 378 and 412 were `[x]` already (lane L5).
Each line went to `[x]` only after its test had gone red under a plant against it. The plants are in `logs/plants.py`
(all compiled into one clone of the branch, each switched on by the variable `NC_PLANT`), the runner in
`logs/runplants.py`, the result in `logs/plants.out`, the output of each run in `logs/plantlogs/`. I read the first
panic messages of every red run: each comes from an assertion that the plant should break, none from the load or a time limit.

The tables name each plant, how many of the selected tests went red, and those tests.

### The suite `errors`, PROOF-407, and the start checks

| Line | Plant | Test that went red |
|---|---|---|
| ENGINE-RUN-144 | `E144` (1 of 1) | `a_manifest_of_rules_version_3_runs_the_same_stream_under_version_3` |
| ENGINE-RUN-147 | `E147` (1 of 1); `E147` (1 of 1) | `a_stopped_run_is_not_resumed_under_another_rules_version`, `an_image_of_the_same_stream_under_another_rules_version_is_foreign` |
| ENGINE-RUN-004 | a field `days` in `Expected` (1 of 1) | `no_parameter_but_the_manifest_or_the_run_directory_carries_a_run_constant` |
| ENGINE-RUN-036 | `E036` (1 of 1); `E036b` (1 of 1) | `a_manifest_of_another_rules_version_or_with_a_wrong_derived_line_is_refused`, `run::inputs::tests::a_manifest_of_rules_version_1_2_or_3_passes_the_check_of_its_lines` |
| ENGINE-RUN-037 | `E037` (1 of 1) | `a_manifest_of_version_3_with_a_late_fee_out_of_range_is_refused_and_one_at_the_limit_runs` |
| ENGINE-RUN-113 | `E113` (1 of 1) | `beside_an_image_file_a_dangling_link_in_the_place_of_a_sink_is_left_as_it_is` |
| PROOF-935 | `P935` (2 of 2); `P935b` (1 of 1) | `plan::the_streams_of_version_2_have_the_parameters_of_short_with_the_settings_of_the_design`, `plan::the_two_hostile_streams_run_at_every_scale_and_the_two_unmutated_ones_at_the_larger`, `the_suite_runs_the_oracle_and_both_limits_over_the_stream_of_version_2` |
| PROOF-936 | `P936` (1 of 1) | `plan::the_two_hostile_streams_run_at_every_scale_and_the_two_unmutated_ones_at_the_larger` |
| PROOF-1113 | `P1113` (1 of 1) | `plan::a_stream_without_a_payment_or_without_a_dead_letter_fails_the_suite` |
| PROOF-937 | `P937` (1 of 1); `P937b` (1 of 1) | `plan::every_call_of_the_three_runs_fails_with_every_error_of_its_kind`, `plan::the_runs_begin_at_record_0_epoch_1_and_the_middle_epoch_and_make_calls_of_every_kind` |
| PROOF-1114 | `P1114` (1 of 1) | `plan::a_restarted_run_without_a_tail_in_one_of_the_sinks_fails_the_suite` |
| PROOF-1116 | `P1116` (1 of 1) | `files::every_call_is_numbered_under_its_kind_and_a_push_of_no_record_is_none` |
| PROOF-938 | `P938` (2 of 2); `P938b` (1 of 1) | `files::a_failed_change_of_a_name_or_a_length_happens_only_when_the_error_is_late`, `files::an_error_leaves_nothing_half_or_everything_of_the_call_behind` |
| PROOF-939 | `P939` (1 of 1) | `files::storage_that_works_again_does_and_storage_that_keeps_failing_fails_every_change_with_a_text_of_its_own` |
| PROOF-1117 | `P1117` (1 of 1) | `plan::call_n_of_its_kind_over_the_three_runs_fixes_the_partition_and_at_fast_how_the_storage_goes_on` |
| PROOF-940 | `P940` (1 of 1) | `files::what_a_failed_sync_left_behind_is_lost_for_every_later_sync_of_this_process_and_the_next` |
| PROOF-941 | `P941` (1 of 1) | `plan::call_n_of_its_kind_over_the_three_runs_fixes_the_partition_and_at_fast_how_the_storage_goes_on` |
| PROOF-942 | `P942` (1 of 1) | `defects::success_another_code_another_text_a_panic_and_a_hang_are_each_no_report_of_the_error` |
| PROOF-943 | `P943` (2 of 2) | `defects::a_program_that_panics_on_the_error_fails_by_name_as_the_first_run_and_as_the_next`, `defects::success_another_code_another_text_a_panic_and_a_hang_are_each_no_report_of_the_error` |
| PROOF-944 | `P944` (1 of 1) | `defects::only_a_call_of_the_storage_seam_after_the_failed_one_breaks_the_requirement` |
| PROOF-945 | `P945` (2 of 2) | `defects::a_program_that_commits_records_that_were_not_written_or_not_synced_fails_by_name`, `defects::counted_records_are_looked_for_in_the_durable_bytes_of_both_sinks_and_the_images_are_counted` |
| PROOF-946 | `P946` (1 of 1) | `defects::the_next_run_is_predicted_from_the_calls_an_epoch_counts_once_its_image_is_in_place` |
| PROOF-947 | `P947` (1 of 1) | `defects::a_next_run_that_leaves_a_sink_unsynced_fails_by_name_and_by_nothing_else` |
| PROOF-948 | `P948` (1 of 1) | `defects::the_run_without_errors_agrees_with_the_oracle_and_one_with_a_changed_egress_record_fails_by_name` |
| PROOF-949 | `P949` (1 of 1) | `plan::a_list_one_case_short_an_error_that_did_not_land_and_a_count_of_none_each_fail_and_are_named` |
| PROOF-1115 | `P1115` (1 of 1) | `defects::an_error_that_the_run_never_got_has_not_landed_and_fails_the_case` |
| PROOF-950 | `P950` (1 of 1) | `plan::calls_that_differ_between_partitions_lack_a_commit_or_lack_the_closing_syncs_fail_the_suite` |
| PROOF-951 | `P951` (1 of 1) | `real::a_command_that_reports_success_or_another_error_under_the_limit_or_ends_short_of_it_fails_by_name` |
| PROOF-1112 | `P1112` (1 of 1); `P1112b` (1 of 1) | `real::a_command_that_reports_success_or_another_error_under_the_limit_or_ends_short_of_it_fails_by_name`, `real::the_limit_for_egress_lies_inside_one_push_a_record_or_more_from_either_end` |
| PROOF-952 | `P952` (1 of 1) | `real::a_command_without_the_limit_that_fails_or_prints_another_digest_fails_by_name` |
| PROOF-953 | `P953` (1 of 1) | `real::adapters_that_report_success_that_cannot_open_the_device_or_that_give_another_error_fail_by_name` |
| PROOF-954 | `P954` (6 of 13) | `unsynced::a_restart_that_succeeds_after_a_losing_cut_or_refuses_there_with_another_code_turns_the_accepted_limit_red`, `unsynced::a_second_run_that_leaves_out_a_sync_of_an_image_turns_the_cases_of_survival_red`, `unsynced::a_second_run_that_loses_more_or_less_after_its_third_commit_turns_the_accepted_limit_red` and 3 more |
| PROOF-1111 | `P1111` (1 of 1); `P1111b` (6 of 13); `P1111c` (2 of 13) | `the_report_prints_both_splits_the_cases_with_an_image_and_what_each_case_of_b_072_found`, `unsynced::a_second_run_of_fewer_than_five_commits_turns_every_case_red`, `unsynced::a_second_run_that_leaves_out_a_sync_of_an_image_turns_the_cases_of_survival_red` and 5 more |
| PROOF-1118 | `P1118` (1 of 1) | `unsynced::a_second_run_that_does_not_resume_from_the_unsynced_image_turns_the_cases_red` |
| PROOF-1160 | `P1160` (1 of 13) | `unsynced::a_second_run_that_loses_more_or_less_after_its_third_commit_turns_the_accepted_limit_red` |
| PROOF-1161 | `P1161` (1 of 1); `P1161b` (1 of 1) | `unsynced::a_second_run_of_fewer_than_five_commits_turns_every_case_red`, `unsynced::a_second_run_that_stops_before_the_end_of_the_stream_turns_every_case_red` |
| PROOF-1119 | `P1119` (1 of 1) | `unsynced::an_engine_that_makes_the_restored_image_durable_turns_the_accepted_limit_red_and_the_report_says_so` |
| PROOF-1110 | `HOLDS:no-hang` (1 of 39); `HOLDS:reports-the-error` (3 of 39); `HOLDS:no-panic` (2 of 39); `HOLDS:no-call-after` (2 of 39); `HOLDS:counted-output-synced` (1 of 1); `HOLDS:resumes-from-predicted` (1 of 1); `HOLDS:restart-finishes` (1 of 1); `HOLDS:outputs-equal` (1 of 1); `HOLDS:outputs-durable` (1 of 1); `HOLDS:invariants` (1 of 1); `HOLDS:oracle-agrees` (1 of 1); `HOLDS:limit-fails` (1 of 1); `HOLDS:limit-recovers` (1 of 1); `HOLDS:adapter-passes-on` (1 of 1); `HOLDS:survives-the-cut` (2 of 2); `HOLDS:loses-both-images` (2 of 2); `document: a row gone from the table` (1 of 1) | `defects::a_final_image_that_violates_an_invariant_fails_by_name`, `defects::a_next_run_that_ends_with_an_error_or_changes_a_byte_of_a_dead_letter_fails_by_name`, `defects::a_next_run_that_leaves_a_sink_unsynced_fails_by_name_and_by_nothing_else` and 18 more |
| PROOF-407 | `document: no entry names engine attack N1` (1 of 1); `document: no entry names engine attack N2` (1 of 1); `document: no entry names engine attack N3` (1 of 1); `document: no entry names engine attack N4` (1 of 1); `document: no entry names engine attack N9` (1 of 1); `document: no entry names engine attack N10` (1 of 1); `document: no entry names engine attack N11` (1 of 1); `document: no entry names engine attack N12` (1 of 1); `document: no entry names engine attack N13` (1 of 1); `document: no entry names card-year attack power` (1 of 1); `document: B-072 is no entry of the class engine` (1 of 1) | `breaks_md_names_every_case_of_b_072_in_its_entry`, `evidence::breaks_md_has_an_entry_for_each_behaviour_of_the_engine_that_is_unsafe_on_its_own` |

### Lines of the rules that the checker lane of version 4 also lists (INV, STMT, WIRE)

**Closed here for version 3 only.** They were in work when the coordinator's note came that the checker lane of version 4 judges them. That lane
need not do version 3 again; where a line reaches version 4, it still needs evidence there. The same holds for ENGINE-RUN-037 and
ENGINE-RUN-113 above, which `out/v4/L4.md` lists too.

| Line | Plant | Test that went red |
|---|---|---|
| RULES-WIRE-143 | `W143` (2 of 2) | `fees::generate_and_run_make_a_stream_of_version_3_with_the_default_amounts`, `fees::the_set_and_the_flags_give_the_version_and_the_amounts_wherever_they_stand` |
| RULES-WIRE-013 | `W013` (1 of 1); `W013b` (2 of 20) | `fees::a_finished_run_of_version_3_prints_what_its_files_say_and_the_digest_of_version_1`, `fees::a_run_of_a_worked_example_prints_the_sums_of_the_page`, `fees::generate_and_run_make_a_stream_of_version_3_with_the_default_amounts` |
| RULES-STMT-063 | `S063` (1 of 1) | `fees::report_prints_the_statements_of_f0_and_f22_as_the_page_has_them` |
| RULES-STMT-064 | `S064` (1 of 1); `S064b` (1 of 1) | `fees::a_statement_that_is_cut_in_the_year_after_its_closing_day_counts_in_the_year_of_the_closing_day`, `fees::fees_this_year_adds_up_the_fees_of_the_account_by_the_year_of_the_closing_day` |
| RULES-STMT-103 | `S103` (4 of 20); `S103b` (2 of 20) | `fees::a_finished_run_of_version_3_prints_what_its_files_say_and_the_digest_of_version_1`, `fees::a_statement_of_version_3_shows_the_fee_the_total_and_the_greater_amount_before_the_mark`, `fees::fees_this_year_adds_up_the_fees_of_the_account_by_the_year_of_the_closing_day` and 1 more |
| RULES-STMT-075 | `S064b` (1 of 1) | `fees::fees_this_year_adds_up_the_fees_of_the_account_by_the_year_of_the_closing_day` |
| RULES-STMT-101 | `S101` (1 of 1) | `fees::fees_this_year_adds_up_the_fees_of_the_account_by_the_year_of_the_closing_day` |
| RULES-STMT-106 | `S106` (1 of 1) | `fees::report_prints_the_statements_of_f0_and_f22_as_the_page_has_them` |
| RULES-STMT-107 | `S107` (1 of 1) | `fees::report_prints_the_statements_of_f0_and_f22_as_the_page_has_them` |
| RULES-STMT-108 | `S108` (1 of 1) | `fees::report_prints_the_statements_of_f0_and_f22_as_the_page_has_them` |
| RULES-INV-002 | `I002` (10 of 21) | `late_fees::a_planted_fee_of_the_open_cycle_breaks_v25_and_no_other_invariant`, `late_fees::a_planted_fee_on_the_last_statement_of_f2_breaks_v24_and_no_other_invariant`, `late_fees::a_wrong_fee_is_found_at_an_unclean_barrier_too` and 7 more |
| RULES-INV-003 | `I003` (10 of 21) | `late_fees::a_planted_fee_of_the_open_cycle_breaks_v25_and_no_other_invariant`, `late_fees::a_planted_fee_on_the_last_statement_of_f2_breaks_v24_and_no_other_invariant`, `late_fees::a_wrong_fee_is_found_at_an_unclean_barrier_too` and 7 more |
| RULES-INV-004 | `I004` (9 of 21) | `late_fees::a_planted_fee_of_the_open_cycle_breaks_v25_and_no_other_invariant`, `late_fees::a_wrong_fee_is_found_at_an_unclean_barrier_too`, `late_fees::check_judges_a_version_3_run_by_v1_to_v25_and_an_image_alone_by_those_that_need_no_other_file` and 6 more |
| RULES-INV-013 | `I013` (10 of 21) | `late_fees::a_planted_fee_of_the_open_cycle_breaks_v25_and_no_other_invariant`, `late_fees::a_planted_fee_on_the_last_statement_of_f2_breaks_v24_and_no_other_invariant`, `late_fees::a_wrong_fee_is_found_at_an_unclean_barrier_too` and 7 more |
| RULES-INV-030 | `I030` (10 of 21) | `late_fees::a_planted_fee_of_the_open_cycle_breaks_v25_and_no_other_invariant`, `late_fees::a_planted_fee_on_the_last_statement_of_f2_breaks_v24_and_no_other_invariant`, `late_fees::a_wrong_fee_is_found_at_an_unclean_barrier_too` and 7 more |
| RULES-INV-031 | `I031` (1 of 21); `I031b` (1 of 21) | `late_fees::v20_judges_the_mark_of_every_statement_and_of_the_ledger_at_version_3` |
| RULES-INV-032 | `I032` (2 of 33) | `late_fees::v14_v15_v16_and_v21_are_judged_at_version_3_only_at_a_barrier_known_to_be_clean`, `overtaken::v21_reads_the_43_bits_of_the_sum_and_not_the_owed_numbers` |
| RULES-INV-033 | `I033` (3 of 12) | `overtaken::an_ignored_payment_out_of_turn_breaks_v22_and_no_other_invariant`, `overtaken::v22_expects_the_owed_numbers_of_the_payments_before_the_barrier`, `overtaken::what_v22_expects_of_payments_owed_does_not_depend_on_what_the_image_holds` |
| RULES-INV-034 | `I034` (1 of 12) | `overtaken::a_mark_lost_with_its_fee_is_found_by_v23_alone_and_a_mark_lost_without_it_by_v25_too` |
| RULES-INV-036 | `I036` (10 of 21) | `late_fees::a_fee_one_cent_higher_in_an_image_of_fees_fails_the_suite_invariants`, `late_fees::a_planted_fee_of_the_open_cycle_breaks_v25_and_no_other_invariant`, `late_fees::a_planted_fee_on_the_last_statement_of_f2_breaks_v24_and_no_other_invariant` and 7 more |
| RULES-INV-037 | `I037` (7 of 21) | `late_fees::a_fee_one_cent_higher_in_an_image_of_fees_fails_the_suite_invariants`, `late_fees::a_planted_fee_of_the_open_cycle_breaks_v25_and_no_other_invariant`, `late_fees::a_wrong_fee_is_found_at_an_unclean_barrier_too` and 4 more |
| RULES-INV-019 | `I019` (2 of 21) | `late_fees::a_wrong_fee_is_found_at_an_unclean_barrier_too`, `late_fees::v14_v15_v16_and_v21_are_judged_at_version_3_only_at_a_barrier_known_to_be_clean` |
| RULES-INV-020 | `I020` (1 of 21) | `late_fees::v14_v15_v16_and_v21_are_judged_at_version_3_only_at_a_barrier_known_to_be_clean` |
| RULES-INV-021 | `I021` (8 of 21) | `late_fees::a_planted_fee_of_the_open_cycle_breaks_v25_and_no_other_invariant`, `late_fees::a_planted_fee_on_the_last_statement_of_f2_breaks_v24_and_no_other_invariant`, `late_fees::check_judges_a_version_3_run_by_v1_to_v25_and_an_image_alone_by_those_that_need_no_other_file` and 5 more |
| RULES-INV-038 | `I038` (3 of 21) | `late_fees::at_version_2_a_fee_byte_breaks_v13_alone_and_is_named_as_reserved`, `late_fees::below_version_3_neither_v24_nor_v25_is_evaluated_or_skipped`, `late_fees::check_and_compare_name_a_fee_byte_of_a_version_2_run_as_a_reserved_one` |

### Plants that were green at first

The first run of the plants found four weak places in tests; all are repaired in `b6832ecc`.

- **PROOF-942** (`P942`): the judge could ignore the exit code of an `NC-E-IO`. No test gave it one with another exit code.
- **PROOF-944** (`P944`): a storage call straight after the failed one could go unseen. The test had only a later one.
- **PROOF-952** (`P952`): `digest.txt` could be missing or wrong. The test changed it only together with standard output.
- **My own test of V16 at version 3** was wrong: it set the value that stood there, so its first baseline was red. It takes the clearing away now.

The first log therefore shows `P942`, `P944` and `P952` green and `BASE proof-check` with one red test; the later lines of the same file are the ones that count.
I stopped the first plant run after `HOLDS:no-call-after`, because each `HOLDS` plant ran 39 tests, and ran the rest with the tests narrowed to the assertion.
A plant that shows PROOF-1110 is `HOLDS:<assertion>`: it makes that assertion of the suite always hold.

## Documents

- **`README.md`**: a section "Rules version 3: the late fee". Every console block is the output of the command above it, shortened with `…`; the full outputs are
  `logs/reader/01.txt` to `30.txt`, which also hold the older commands of the page, run again. They ran as the release program itself, not through `cargo run`; one of them was
  repeated through `cargo run` (`by-cargo.txt`). B-101 left the list of open breaks (fixed by L5). The table of what was run has a row for this lane.
- **`RESULTS.md`**: 22 rows of attack runs and a section "Runs of rules version 3". The Measurements stay those of `92e99d80f76d` on the reference machine; nothing was timed.
- **`BREAKS.md`**: not changed. 106 entries, B-001 to B-106 without a gap; every entry that is open or closed in part stands in the README. This lane found no defect in the program.
- **`proof-design.md`**: §5.5, §11.2, §11.4 and §13.1/§13.2 follow the code of L5 (twelve streams and 48 cases of the allocation test; the row on allocations under the late fee left §13.2); §12.2 names the new section of `RESULTS.md`.
- **`proof-specs.md`**: PROOF-956 and 958 say 48 cases; **PROOF-757 now asks for three digests** (`slice`, `payments`, `fees`), and its test holds them. This is the only requirement whose demand grew.
- **`decisions/regulation-z-gaps.md`**: says that versions 1, 2 and 3 are built.

The four test gaps of `TODO.md` ("From the closure check of the joined lines") were closed by L5; I read each place. `both rules versions` no longer stands in `src/proof/compare/payments.rs`. ENGINE-RUN-201 has its test (`tests/run-assemble.rs`).

## The owner's items

| Item | What became of it |
|---|---|
| 116, stated values complete for today's text only (PROOF-1070) | Not repaired. A new sentence of the rules that is entered in neither list still goes unnoticed. Whoever changes §10.3 or §10.4 has to change the lists |
| 117, `stated.py` lacks T13 | Repaired in `out/v3/L2-inspect/model/stated.py`, line 165: `T13` added to the list, nothing else. The rules text says the same (`rules-design.md`, "Only T3b, T6b and T13 have an earlier fee on S1"). Run over the text of this branch: 3,023 of 3,023, exit 0 (`logs/stated-model.log`) |
| 120, PROOF-1179 defended only by its author's plant | Two plants of this lane against the judge, `P1179a` and `P1179b`; both red (`logs/plants.out`): the test `a_line_with_the_lesser_amount_or_without_the_possible_late_fee_or_with_another_end_fails_the_case` |
| 121, a `git archive` copy fails 4 tests | Stated: the gate and inspectors use a git clone. The four tests ask Git for the repository they stand in |
| 122, the oracle suite holds totals in 7 cases and lines in 3 | Not repaired; the rules text states no more. The README says that totals and lines are held only in the worked cases |
| 123, the plants of the join ran against six targets | Not repaired. The plants of this lane ran against `proof-errors`, `proof-check`, `proof-core`, `run-start`, `run-assemble` and the library's tests. No plant of version 3 has been run against `matrix`, `kill`, `barriers`, `sim`, `world`, `ops`, `settle` or the oracle package as a whole |
| 124, `sim`, `power`, `barriers`, `engine`, `external` run no version 3 stream | By design. Named in `proof-design.md` §13.2 and now in the README. `errors` is the sixth |
| 125, rules lines cited by no oracle test | WIRE-013, WIRE-143, STMT-063, 064, 075, 101 and the INV lines bind the program that writes manifests, prints statements or checks. The oracle does none of these, so tests of the card year hold them. WIRE-013 and WIRE-143 had behaviour under test and no citation; both are cited now |
| 130, two agency notices | No longer unopened. The lane `sk-statement` read 90 FR 57890 and 91 FR 80837 (`sk-statement/REPORT.md`, "The three notices"; register D-478): neither names 1026.52 or a penalty fee, so neither says anything on late fee amounts. I did not open them myself. No text of the repository changes, and D-217 can be closed |

**A file of another lane was changed:** `out/v3/L2-inspect/model/stated.py`, line 165 (item 117).

## Runs

All under `/home/julian/Projects/machine.lock`. No suspend fell in any of them: the last was 30 December, 14:14 to 15:12, and the count of suspend lines in the journal is the same (16) at every step.
The load average was high throughout, because of other work on the machine that does not take the lock.

**Turn 1, 18:46 to 20:00** (`logs/turn1.log`): the plants, then the reader's commands.

| No. | Command | Exit | Seconds | Load |
|---|---|---|---|---|
| 01 | `card-year run --dir target/card-year/demo` | 0 | 3.1 | 49.13 |
| 02 | `card-year run --kill-seed 7 --dir target/card-year/demo` | 0 | 36.4 | 49.75 |
| 03 | `card-year check target/card-year/demo` | 0 | 0.2 | 49.75 |
| 04 | `card-year compare target/card-year/demo --epochs all` | 0 | 3.4 | 49.75 |
| 05 | `card-year report statements target/card-year/demo --account 7` | 0 | 0.1 | 49.75 |
| 06 | `card-year report decisions target/card-year/demo --account 7` | 0 | 0.1 | 49.75 |
| 07 | `card-year run --world payments --dir target/card-year/demo-payments` | 0 | 0.9 | 50.10 |
| 08 | `card-year run --world payments --kill-seed 7 --dir target/card-year/demo-payments` | 0 | 4.3 | 50.10 |
| 09 | `card-year run --world fees --dir target/card-year/demo-fees` | 0 | 5.2 | 49.85 |
| 10 | `card-year run --world fees --kill-seed 7 --dir target/card-year/demo-fees` | 0 | 10.9 | 50.57 |
| 11 | `card-year check target/card-year/demo-fees` | 0 | 0.0 | 50.57 |
| 12 | `card-year compare target/card-year/demo-fees --epochs all` | 0 | 5.3 | 51.25 |
| 13 | `card-year report statements target/card-year/demo-fees` | 0 | 0.0 | 51.25 |
| 14 | `card-year report statements target/card-year/demo-fees --account 0` | 0 | 0.0 | 51.25 |
| 15 | `card-year report summary target/card-year/demo-fees` | 0 | 0.0 | 51.25 |
| 16 | `card-year report statements target/card-year/demo-payments` | 0 | 0.0 | 51.25 |
| 17 | `card-year generate --fixture hostile-fees --dir target/card-year/hf` | 0 | 0.1 | 51.25 |
| 18 | `card-year run --dir target/card-year/hf` | 0 | 4.8 | 51.95 |
| 19 | `card-year check target/card-year/hf` | 0 | 0.0 | 51.95 |
| 20 | `card-year compare target/card-year/hf --epochs all` | 0 | 4.8 | 52.75 |
| 21 | `card-year run --rules-version 3 --dir target/card-year/jan-3` | 0 | 4.2 | 53.01 |
| 22 | `card-year run --rules-version 3 --late-fee-first 2500 --late-fee-repeat 3500 --dir target/card-year/jan-3-other` | 0 | 4.7 | 53.09 |
| 23 | `card-year run --world payments --rules-version 3 --late-fee-first 0 --late-fee-repeat 0 --dir target/card-year/pay-3-0` | 0 | 1.0 | 53.09 |
| 24 | `card-year run --world payments --late-fee-first 5 --dir target/card-year/refused` | 64 | 0.0 | 53.09 |
| 25 | `card-year run --world year --dir target/card-year/year` | 0 | 237.8 | 54.26 |
| 26 | `card-year run --world year --rules-version 3 --dir target/card-year/year-3` | 0 | 216.2 | 48.85 |
| 27 | `card-year check target/card-year/year-3` | 0 | 0.9 | 48.85 |
| 28 | `card-year report summary target/card-year/year-3` | 0 | 0.4 | 48.85 |
| 29 | `card-year compare target/card-year/year-3` | 0 | 108.9 | 48.04 |
| 30 | `card-year run --world year --rules-version 3 --kill-seed 7 --dir target/card-year/year-3` | 0 | 566.9 | 42.43 |

Exit 64 of number 24 is the refusal the README describes.

**Turn 2** (`logs/turn2.log`), revision `78397d16a144`, then the leg at the head:

| Command | Exit | Seconds | Load at the end |
|---|---|---|---|
| `card-year attack kills --scale fast` | 0 | 4 | 42.39 |
| `card-year attack barriers --scale fast` | 0 | 7 | 44.03 |
| `card-year attack sim --scale fast` | 0 | 9 | 44.59 |
| `card-year attack power --scale fast` | 0 | 23 | 46.38 |
| `card-year attack errors --scale fast` | 0 | 28 | 47.10 |
| `card-year attack matrix --scale fast` | 0 | 20 | 47.62 |
| `card-year attack invariants --scale fast` | 0 | 5 | 47.33 |
| `card-year attack oracle --scale fast` | 0 | 7 | 47.94 |
| `card-year attack determinism --scale fast` | 0 | 2 | 47.94 |
| `card-year attack engine --scale fast` | 0 | 13 | 47.20 |
| `card-year attack external --scale fast` | 0 | 15 | 46.50 |
| `card-year attack kills --scale release` | 0 | 20 | 50.29 |
| `card-year attack barriers --scale release` | 0 | 49 | 55.25 |
| `card-year attack sim --scale release` | 0 | 20 | 56.29 |
| `card-year attack power --scale release` | 0 | 42 | 59.29 |
| `card-year attack errors --scale release` | 0 | 59 | 57.45 |
| `card-year attack matrix --scale release` | 0 | 49 | 52.60 |
| `card-year attack invariants --scale release` | 0 | 6 | 52.47 |
| `card-year attack oracle --scale release` | 0 | 14 | 52.89 |
| `card-year attack determinism --scale release` | 0 | 9 | 52.09 |
| `card-year attack engine --scale release` | 0 | 13 | 50.96 |
| `card-year attack external --scale release` | 0 | 9 | 49.81 |
| `card-year run --rules-version 3 --dir target/card-year/final-jan3` | 0 | 3 | 49.81 |
| `card-year run --world year --dir target/card-year/final-year2` | 0 | 216 | 41.74 |
| `card-year run --world year --rules-version 3 --dir target/card-year/final-year3` | 0 | 218 | 42.11 |
| `card-year run --world year --rules-version 3 --kill-seed 7 --dir target/card-year/final-year3` | 0 | 530 | 42.09 |

Each passed on the first try; the counts are the rows in `RESULTS.md`. Then, at the head `068c789d`, which adds only `RESULTS.md` and the README to that revision:

| Command | Result | Seconds | Load at the end |
|---|---|---|---|
| `cargo test -p nc-gym-card -p nc-gym-card-oracle --no-fail-fast` | 2,887 passed, 0 failed, 18 ignored, 38 test programs | 1,741 | 28.76 |
| `cargo test --release -p nc-gym-card --test settle` | 152 passed, 0 failed, 0 ignored | 82, with its build | 31.08 |

Five tests more than at `e1e45c60` (2,882). `barriers`, `power`, `sim` (at `release`) and `errors` planned somewhat fewer cases than at `e95ce4820f36` (`barriers --scale fast` 787, before 827). I did not look into the reason; the engine writes images differently since then (B-072).
Both runs of the year at version 2 gave `4f32e07e6f866edc9e0ec0c2e7a9d6a91f726f7eab20d75e895f5bb7fe63335c`.

`cargo fmt --check` exits 1: 9,574 differences over the whole repository, the engine included; the tree is not formatted with rustfmt.
`cargo clippy --all-targets` exits 101 at `src/proof/compare/payments/tests.rs:514`, `_ => 1..=0` (`reversed_empty_ranges`), which came with `9b7a2730` and is on `cc/card-year` too. Neither was repaired.

## Not verified

- `attack mutants` over all 90 entries, on any machine. L5 ran the 38 new ones once; the 52 older ones ran at `e95ce4820f36`.
- The scale `long` of any suite at version 3.
- The year at version 3 against the oracle at every savepoint: `compare` held the last one only. `check` judged the last one as well.
- Version 3 on any machine but this laptop.
- The plants ran against the tests named in the tables, not against the whole leg, and against none of `matrix`, `kills`, `barriers`, `sim`, `world`, `ops`, `settle` and the oracle package.
- PROOF-1072, 1079, 1081 and 1182 are defended by their author's plants only. `TODO.md` leaves them to the inspection of the whole difference.
- The late fee amounts of today's law: the README says only that the defaults are not stated as such.

## To repeat on the second machine

1. The whole leg and `cargo test --release -p nc-gym-card --test settle`.
2. All suites at `release`, and `kills`, `oracle` and `external` at `long`, with `--record`.
3. `attack mutants` over the 90 entries.
4. `card-year run --world year` (`4f32e07e…`) and the same with `--rules-version 3` (`2e485bd6…`), each also with `--kill-seed 7`.
5. The time limit of the scale `fast` (five minutes, proof design §15) on a quiet machine, and `rerun.sh` for the measurements.

## The merge into `cc/card-year`

Branch `cc/card-year-v3`, worktree `/home/julian/Projects/nanocrick-card-year`, made at `9a6985a7`. Merge commit **`8e652a0e`** (parents `9a6985a7` and `068c789d`).
`cc/card-year` itself was not moved, and nothing was pushed. `git diff 068c789d 8e652a0e --stat` shows two files: `README.md` (+4, −3) and `RESULTS.md` (+23, −1).

**Conflict 1, `RESULTS.md`, *Attack runs*.** Every row of both sides stands, in the order in which the runs were made. The convention is proof design §12.2 with
PROOF-401: `--record` *appends* one row per suite, and no line lets a later run replace an earlier one (only the two sections of measurements are "rewritten as a whole").

| | Rows |
|---|---|
| both sides (the merge base `2381b558`) | 46 |
| added by `cc/card-year`, runs at `2381b558f7d5` | 22, side total 68 |
| added by `cc/v3-close`, runs at `78397d16a144` | 22, side total 68 |
| the merge | 90, none twice, no text changed (compared by script) |

The sentence on the machines names all three laptop revisions.

**Conflict 2, `README.md`, *What was run*.** I took the inspector's patch (`inspect/merge-resolution-on-068c789d.patch`) with two changes of wording:
"the laptop of the next line" stood twice in a row, so the first pointed at the wrong line and both name `e95ce4820f36` now; and the oracle of the three older revisions is called the same one.
Each statement of the paragraph was held against the joined table or Git:

- "All rows are passes … four revisions": 90 rows, all `pass`, four revisions.
- The table of scales: counted from the rows. `78397d16a144` and `2381b558f7d5` have eleven suites at `fast` and `release`, `e95ce4820f36` twelve and three at `long`, `92e99d80f76d` nine and `kills` at `long`.
- "At `long`, … have no row": the nine suites named have none.
- "Only the rows of `78397d16a144` are of the engine and the oracle as they are here", "The engine of `2381b558f7d5` is the one here": `crates/` is the same tree at `2381b558` and here; `oracle/src` is not.
- "The three older revisions share an oracle that knows no version 3": `oracle/src` is the same Git tree at all three, without a late fee.
- The sentences on `mutants`, on the measurements and on `rerun.sh` are those of `cc/v3-close`, and the new rows do not touch them.

From the paragraph of `cc/card-year` one statement was not taken over: that the world generator is the same at `2381b558f7d5` and `e95ce4820f36`.

**January at version 3 against the oracle.** The inspector is right: my logs hold two runs of it with one digest (`logs/reader/21.txt`, `logs/final/jan3.txt`), one with other amounts (`22.txt`), and no `compare`.
The queued turn makes the run again at `8e652a0e`, compares it with `--epochs all` and checks it. Only if all three pass and the digest is `110d6ff5…` does it commit one sentence to `RESULTS.md`, after the merge.

**The run.** `logs/merge/turn3.sh`, log `logs/merge/turn3.log`: January as above, then
`cargo test -p nc-gym-card --test proof-core --test proof-evidence --test proof-matrix --test proof-measure --no-fail-fast` at the resulting head.
Of the tests of the card year, only two read one of the pages of the tree: the README's digests in `proof-matrix`, and the test of `rerun.sh` in `proof-evidence`, which requires that `RESULTS.md` stays as it was. No other test program does (searched).

**Result, 31 December, 12:11 to 12:14**, load 12.9 to 15.8, 18 suspend lines in the journal at every step (the last suspend ended at 11:15, before the turn).
January: `run` exit 0 with `110d6ff5…`; `compare --epochs all` exit 0, 32 savepoints and both output files equal; `check` exit 0, 0 violations (`logs/merge/jan3-*.txt`).
The sentence was committed after the merge as **`84593f62`**, now the head of `cc/card-year-v3`; the difference from `068c789d` is still the two pages only.
The four test programs at `84593f62`, first try: `proof-core` 253 passed, `proof-evidence` 118 passed and 4 ignored, `proof-matrix` 99 passed, `proof-measure` 6 passed; 476 in all, 0 failed, 209 s (`logs/merge/tests-1.log`).

## After the final inspection (coordinator, 31 December, 12:50)

The inspector's final verdict is MERGE of `cc/card-year-v3` at `84593f62` once the gate on `068c789d` has passed (37 of 37 own plants red). Two findings that do not block are carried to the next commit on the card-year line that touches these files, which is version 4's proof work: name `RULES-STMT-103` at the test around line 364 of `gym/card-year/tests/proof-core/fees.rs` (the test it is named at now stays green under its plant; two others catch it); and say in the rules text that the "Fees" heading and the itemizing of 12 CFR 1026.7(b)(6)(iii) are left out.

## Merged (coordinator, 31 December, 13:28)

The nine-leg gate on `068c789d` is green (`gate-068c789d/summary.txt`: 12:49 to 13:27 on 31 December, no suspend; workspace 3,521 passed, card-year leg 2,887 passed, 0 failed, 18 ignored, release settle 152). With the inspector's final verdict and the run of the four test programs on the merge result, all three conditions held. `cc/card-year` is fast-forwarded to `84593f62` (the merge `8e652a0e` of `cc/v3-close` and one commit) and `cc/v3` to `068c789d`; both are pushed. Rules version 3 of the card year is closed. Next for this line: version 4 takes `cc/card-year` in after its step 0 is inspected.
