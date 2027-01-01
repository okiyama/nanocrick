# Inspection of the merge commit 262e81e3 (cc/v5-m4)

**Verdict: MERGE.**

Parents cc6ee683 (version 5) and a58113c7 (version 4), merge base 7c39fd22. I worked in a clone of my own, changed no existing worktree and committed nothing. "Run" below means I ran it; "read" means I only read it.

## Blocking findings

None.

## Findings that do not block

1. **A wrong reason on the first part of a changed year (candidate for the next free break number, B-110; harness, no wrong table).** Run on the clean head, release binary:
   ```
   card-year generate --world limits --dir l
   card-year run --dir l --apply-rules 4 --stop-at-epoch 200 --check-invariants
   ```
   It prints "invariants were asked for at 367 epochs and checked at 200; V1 to V30, INV-029, … are skipped: the checker follows rules versions 1 to 4 alone" and exits 2. The reason is false: this part applied version 4 and the invariants were evaluated at all 200 epochs. Seed: the default of the set `limits`. Place: `gym/card-year/src/proof/run_cmd.rs` near line 329, which asks `not_followed(manifest.rules_version())`, while the probe judges by the version applied. It comes from the two sides meeting, and no test covers it. Smallest change: ask with the applied version, and name the stop as the reason for a first part.
2. **No end-to-end test runs `check` or `run --check-invariants` at version 5.** I removed the guards that make the checker say "not followed" (plants 2, 3, 15 to 18): the suites proof-core, proof-check and proof-kill stayed green. Only the lib test on the constant goes red (plant 1). The behaviour is right today (see "Version 5 with version 4's tools"); nothing holds it. The merger says so too. Smallest change: one test that runs both commands over a small version 5 stream and requires exit 2 and the words.
3. **The counts `payments`, `minimums` and `fees` of a version 5 run are untested.** Plants 7, 8 and 10 remove them at version 5 only; the whole of lib, proof-core and proof-compare stayed green. PROOF-583, 584, 1052, 1053 and 1055 are open, so no line claims it.
4. **Three lines are closed against the merger's own rule:** PROOF-1060, INV-022, INV-023. See "Lines".
5. **B-109, README lines 161 and 182 and proof-design §8 say that every invariant is named as skipped.** The output names V1 to V30, INV-029, `recon_breaks`, `ticks_ignored` and `approval_flags`, but not VL1 to VL5, which version 5 defines. Smallest change: say "every invariant of versions 1 to 4".
6. **For the next lane:** `EdgeStream::write` in `gym/card-year/src/proof/compare/payments.rs` (line 89) has arms for versions 3 and 4 and passes version 5 through with default fee amounts and hold days, while the constants use the stated ones. No version 5 stream uses it yet.

## The merge itself

I read the whole `--remerge-diff` of `gym/` and of engine-design, proof-design and engine-specs. For the other documents I relied on a script. A three-way comparison of line multisets over the 27 files found deviations from the union only where a conflict was settled. Nothing lost, nothing doubled. `git diff` against both parents shows no change under `crates/`, `conformance/`, `zoo/`, `Cargo.toml` or `Cargo.lock`.

| File changed by both sides | Judgement |
|---|---|
| `docs/…/engine/engine-design.md`, `engine-specs.md` | conflicts rightly settled |
| `docs/…/proof/proof-design.md`, `proof-specs.md` | conflicts rightly settled; 52 allocation cases, 48 below version 5 |
| `docs/…/rules/rules-design.md` | clean union |
| `docs/…/rules/rules-specs.md`, `approval-life-specs.md` | markers rightly settled but for INV-022 and INV-023 |
| `gym/card-year/BREAKS.md` | renumbered without gap or double, see below |
| `gym/card-year/README.md` | rightly settled; finding 5 |
| `gym/card-year/mutants/mutants.txt` | clean union |
| `gym/card-year/oracle/tests/late_fee.rs` | clean union |
| `src/proof/cli.rs`, `digest.rs` | conflicts rightly settled; version 4's `>= 2` and `>= 3` survive |
| `src/proof/report_cmd.rs` | conflict in the imports only, right |
| `src/proof/run_cmd.rs` | conflict in the imports only, right; finding 1 is an interaction, not a slip of the settlement |
| `src/proof/matrix.rs`, `parent.rs`, `probe.rs`, `rundir.rs` | clean union |
| `tests/alloc.rs` | union, one word of a comment changed |
| `tests/proof-core.rs`, `tests/proof-core/versions.rs` | conflicts rightly settled |
| `tests/proof-matrix.rs` | conflict rightly settled: four pinned rows |
| `tests/proof-core/files.rs`, `tests/run-assemble.rs`, `tests/run-start.rs`, `tests/settle/fees.rs` | clean union |

Four files that one side changed were edited by the merge as well: `src/proof/check/tests.rs` (a comment), `src/proof/compare/payments/tests/expiry.rs`, `tests/proof-core/expiry.rs`, `tests/proof-core/fees.rs` (the unknown version is now 6, lists of versions go to 5). Right.

## Tests

- Test functions: base 2,827; version 5 3,055; version 4 3,036; merge 3,264. None newly ignored.
- 53 names are absent, 8 of version 5's and 45 of version 4's. For each of the 48 renamed ones, the side that kept the old name had not changed the body since the base, so no change was lost.
- The five settled tests and the corrected ones assert as much as before or more. None was weakened.
- The merger's leg: 20:51:52 to 21:11:35, after the commit; 18 suspends before and after. Every test function at the head appears in the log by name (the only misses are the placeholders `$test` and `$name` of macros). I saw no reason for a second whole leg and ran none.

| Of version | File | Absent name | Why | Where it went |
|---|---|---|---|---|
| 5 | `src/proof/check/tests/payments.rs` | `payments_at_the_ends_of_every_range_are_accepted_and_the_taken_ones_have_the_highest_number_so_far` | renamed on the other side | `payments_at_the_ends_of_every_range_are_accepted_and_taken_by_their_numbers` |
| 5 | `src/proof/kills/tests.rs` | `where_the_kills_over_streams_of_rules_version_2_landed_is_told_apart_from_the_sums_over_all` | renamed on the other side | …rules_version_2_and_of_version_3_landed… (commit a163ae19) |
| 5 | `tests/proof-evidence/mutants.rs` | `the_operators_and_the_sections_5_6_and_6_1_to_6_5_of_the_rules_are_required_and_each_has_an_entry` | renamed on the other side | `the_operators_and_the_sections_5_6_and_6_1_to_6_6_of_the_rules_are_required_and_each_has_an_entry` |
| 5 | `tests/proof-evidence/mutants.rs` | `every_payment_case_the_list_names_is_a_test_that_runs` | renamed on the other side | `every_case_the_list_names_is_a_test_that_runs` |
| 5 | `tests/proof-evidence/tiers.rs` | `a_suite_required_only_by_an_ignored_test_or_two_calls_away_is_reported_as_not_run` | renamed on the other side | a_suite_is_reported_as_not_run_unless_a_running_test_requires_the_whole… (commit d0fade61) |
| 5 | `tests/proof-matrix.rs` | `a_run_of_slice_of_payments_and_of_limits_prints_the_digests_the_readme_shows` | settled in the merge | `a_run_of_slice_of_payments_of_fees_and_of_limits_prints_the_digests_the_readme_shows` |
| 5 | `tests/proof-sim.rs` | `both_sweeps_build_their_pipelines_with_assemble_and_in_no_other_way` | renamed on the other side | the_suites_sim_power_and_errors_build_their_pipelines_with_assemble… (commits a163ae19, d0fade61) |
| 5 | `tests/run-assemble.rs` | `an_image_of_the_same_stream_under_the_other_rules_version_is_foreign` | renamed on the other side | `an_image_of_the_same_stream_under_another_rules_version_is_foreign` |
| 4 | `oracle/tests/approval_life.rs` | `at_version_4_an_amount_above_65_535_is_named_whether_the_term_is_good_or_bad` | renamed on the other side | `from_version_4_on_an_amount_above_65_535_is_named_whether_the_term_is_good_or_bad` |
| 4 | `oracle/tests/invariants.rs` | `every_barrier_of_pseudo_random_years_at_version_4_holds_v19_to_v25` | renamed on the other side | `every_barrier_of_pseudo_random_years_at_versions_4_and_5_holds_v19_to_v25` |
| 4 | `src/run/inputs/tests.rs` | `a_manifest_of_a_rules_version_from_1_to_4_passes_the_check_of_its_lines` | renamed on the other side | `a_manifest_of_a_rules_version_from_1_to_5_passes_the_check_of_its_lines` |
| 4 | `src/world/edited/tests.rs` | `an_edited_manifest_of_a_version_2_3_or_4_base_copies_every_count_of_the_world_and_the_parameters` | renamed on the other side | `an_edited_manifest_of_a_version_2_to_5_base_copies_every_count_of_the_world_and_the_parameters` |
| 4 | `src/world/edited/tests.rs` | `an_edited_manifest_of_a_version_2_3_or_4_base_is_written_beside_the_stream_and_read_again` | renamed on the other side | `an_edited_manifest_of_a_version_2_to_5_base_is_written_beside_the_stream_and_read_again` |
| 4 | `src/world/model_tests.rs` | `the_generators_oracle_charges_the_late_fee_amounts_of_a_version_three_or_four_world_and_none_below_it` | renamed on the other side | `the_generators_oracle_charges_the_late_fee_amounts_of_a_world_of_version_three_to_five_and_none_below_it` |
| 4 | `src/world/model_tests.rs` | `the_generators_oracle_ends_a_hold_after_the_term_of_a_version_four_world` | renamed on the other side | `the_generators_oracle_ends_a_hold_after_the_term_of_a_world_of_version_four_or_five` |
| 4 | `src/world/mutate/tests/payments.rs` | `version_1_has_the_first_33_kinds_versions_2_and_3_the_first_45_version_4_all_46_and_no_other_version_any` | renamed on the other side | `version_1_has_the_first_33_kinds_versions_2_and_3_the_first_45_version_4_46_version_5_all_53_and_no_other_version_any` |
| 4 | `src/world/mutate/tests/payments.rs` | `at_versions_2_3_and_4_an_unknown_kind_is_0_or_6_or_65535_and_never_the_code_of_a_payment` | renamed on the other side | `an_unknown_kind_is_0_or_65535_or_6_at_versions_2_to_4_and_7_at_version_5_and_never_the_code_of_a_known_kind` |
| 4 | `src/world/mutate/tests/payments.rs` | `a_base_of_a_rules_version_other_than_1_2_3_and_4_is_refused_with_65` | renamed on the other side | `a_base_of_a_rules_version_other_than_1_to_5_is_refused_with_65` |
| 4 | `src/world/mutate/tests/payments.rs` | `mutate_accepts_a_base_of_rules_version_2_3_or_4_and_writes_its_stream_and_manifest` | renamed on the other side | renamed by commit 9ea9ed76 |
| 4 | `src/world/mutate/tests/payments.rs` | `check_reports_the_property_each_kind_of_versions_2_and_4_is_said_to_break` | renamed on the other side | `check_reports_the_property_each_kind_of_versions_2_4_and_5_is_said_to_break` |
| 4 | `src/world/pay_tests.rs` | `the_rules_version_and_every_payment_setting_leave_each_purchase_attempt_as_it_was` | renamed on the other side | `the_rules_version_and_every_setting_of_versions_2_to_5_leave_each_purchase_attempt_as_it_was` |
| 4 | `tests/ops/obligations.rs` | `no_operator_changes_a_record_byte_except_the_route_result` | renamed on the other side | `no_operator_changes_a_record_byte_except_the_result_of_its_own_test` |
| 4 | `tests/proof-core/fees.rs` | `the_refusal_of_a_rules_version_names_the_four_that_exist` | settled in the merge | `the_refusal_of_a_rules_version_names_the_five_that_exist` |
| 4 | `tests/proof-core/versions.rs` | `a_rules_version_that_is_none_of_1_to_4_is_a_usage_error_about_that_flag` | settled in the merge | `a_rules_version_that_is_none_of_1_to_5_is_a_usage_error_about_that_flag` |
| 4 | `tests/proof-core/versions.rs` | `the_usage_text_names_the_version_flag_the_five_sets_and_every_payment_flag` | settled in the merge | `the_usage_text…six_sets_and_the_flag_of_every_setting` |
| 4 | `tests/proof-matrix.rs` | `a_run_of_slice_of_payments_and_of_fees_prints_the_digests_the_readme_shows` | settled in the merge | `a_run_of_slice_of_payments_of_fees_and_of_limits_prints_the_digests_the_readme_shows` |
| 4 | `tests/run-start.rs` | `a_partition_that_does_not_split_three_operators_into_nonempty_stages_is_refused` | renamed on the other side | `a_partition_that_splits_neither_three_nor_four_operators_into_nonempty_stages_is_refused` |
| 4 | `tests/wire.rs` | `a_rules_version_of_1_to_4_is_accepted_and_every_other_is_refused` | renamed on the other side | `a_rules_version_of_1_to_5_is_accepted_and_every_other_is_refused` |
| 4 | `tests/wire.rs` | `at_version_4_every_term_of_1_to_3660_days_is_accepted_and_every_other_is_refused_by_its_name` | renamed on the other side | `from_version_4_on_every_term_of_1_to_3660_days_is_accepted_and_every_other_is_refused_by_its_name` |
| 4 | `tests/wire.rs` | `code_5_is_a_payment_at_versions_2_to_4_and_no_kind_at_any_other` | renamed on the other side | `code_5_is_a_payment_at_versions_2_to_5_and_no_kind_at_any_other` |
| 4 | `tests/world-check.rs` | `a_stream_without_a_record_of_code_5_is_judged_at_all_four_versions_and_one_with_such_a_record_at_its_own` | renamed on the other side | `a_stream_without_a_record_of_code_5_or_6_is_judged_at_all_five_versions_and_one_with_code_5_at_its_own` |
| 4 | `tests/world-check/holds.rs` | `w19_is_not_reported_at_another_rules_version_than_4` | renamed on the other side | `w19_is_not_reported_at_another_rules_version_than_4_and_5` |
| 4 | `tests/world-check/payments.rs` | `a_generated_stream_with_payments_breaks_no_property_at_version_2_3_or_4` | renamed on the other side | `a_generated_stream_with_payments_breaks_no_property_at_version_2_to_5` |
| 4 | `tests/world-check/payments.rs` | `arbitrary_bytes_under_a_version_2_3_or_4_manifest_are_judged_without_a_panic` | renamed on the other side | `arbitrary_bytes_under_a_version_2_to_5_manifest_are_judged_without_a_panic` |
| 4 | `tests/world-check/payments.rs` | `a_data_record_of_category_5_is_counted_as_a_payment_at_versions_2_3_and_4_and_as_other_elsewhere` | renamed on the other side | `a_data_record_of_category_5_is_counted_as_a_payment_at_versions_2_to_5_and_as_other_elsewhere` |
| 4 | `tests/world-check/payments.rs` | `w3_is_reported_for_a_field_no_payment_has_and_for_a_category_above_5` | renamed on the other side | `w3_is_reported_for_a_field_no_payment_has_and_below_version_5_for_a_category_above_5` |
| 4 | `tests/world-check/payments.rs` | `w11_w13_w14_w17_and_w18_pass_over_a_record_of_no_known_kind_at_versions_2_and_3` | renamed on the other side | `w11_w13_w14_w17_and_w18_pass_over_a_record_of_no_known_kind_at_versions_2_to_4` |
| 4 | `tests/world-check/payments.rs` | `w17_and_w18_are_reported_at_versions_2_3_and_4_only` | renamed on the other side | `w17_and_w18_are_reported_at_versions_2_to_5_only` |
| 4 | `tests/world-check/payments.rs` | `a_payment_is_a_record_of_no_known_kind_at_every_version_but_2_3_and_4` | renamed on the other side | `a_payment_is_a_record_of_no_known_kind_at_every_version_but_2_to_5` |
| 4 | `tests/world-gen.rs` | `a_version_two_three_or_four_file_is_the_expected_stream_byte_for_byte_and_its_statements_are_asked_for_behind_their_tick` | renamed on the other side | a_file_of_version_two_to_five_is_the_expected_stream… (commit 9ea9ed76) |
| 4 | `tests/world-params/fees.rs` | `the_payment_settings_belong_to_versions_2_to_4_the_late_fee_amounts_to_versions_3_and_4_and_the_hold_settings_to_version_4_alone` | renamed on the other side | `each_group_of_settings_belongs_to_the_version_that_brings_it_and_to_every_later_known_one` |
| 4 | `tests/world-params/fees.rs` | `a_late_fee_amount_at_any_version_but_3_and_4_is_exit_64_names_the_amount_and_changes_nothing` | renamed on the other side | `a_late_fee_amount_at_any_version_but_3_4_and_5_is_exit_64_names_the_amount_and_changes_nothing` |
| 4 | `tests/world-params/holds.rs` | `a_hold_setting_at_any_version_but_4_is_exit_64_names_the_setting_and_changes_nothing` | renamed on the other side | `a_hold_setting_at_any_version_but_4_and_5_is_exit_64_names_the_setting_and_changes_nothing` |
| 4 | `tests/world-params/holds.rs` | `a_mutated_manifest_may_name_the_kind_of_version_4_at_version_4_only` | renamed on the other side | `a_mutated_manifest_may_name_the_kind_of_version_4_at_versions_4_and_5_only` |
| 4 | `tests/world-params/pay.rs` | `the_slice_has_rules_version_1_the_sets_year_and_payments_have_2_the_set_fees_has_3_and_the_set_expiry_4` | renamed on the other side | `the_slice_has_rules_version_1_the_sets_year_and_payments_have_2_the_set_fees_has_3_the_set_expiry_4_and_the_set_limits_5` |
| 4 | `tests/world-params/pay.rs` | `rules_of_a_number_are_version_1_version_2_3_or_4_with_the_defaults_or_unknown_with_that_number` | renamed on the other side | `rules_of_a_number_are_version_1_a_version_from_2_to_5_with_the_defaults_or_unknown_with_that_number` |
| 4 | `tests/world-params/pay.rs` | `a_payment_setting_at_any_version_but_2_3_and_4_is_exit_64_names_the_setting_and_changes_nothing` | renamed on the other side | `a_payment_setting_at_any_version_but_2_to_5_is_exit_64_names_the_setting_and_changes_nothing` |
| 4 | `tests/world-params/pay.rs` | `a_version_2_3_or_4_manifest_of_every_kind_is_read_to_its_values_and_identified_by_the_hash_of_its_text` | renamed on the other side | `a_manifest_of_version_2_to_5_and_of_every_kind_is_read_to_its_values_and_identified_by_the_hash_of_its_text` |
| 4 | `tests/world-params/pay.rs` | `a_version_2_3_or_4_manifest_with_a_parameter_outside_its_accepted_values_is_exit_65` | renamed on the other side | `a_manifest_of_version_2_to_5_with_a_parameter_outside_its_accepted_values_is_exit_65` |
| 4 | `tests/world-params/pay.rs` | `a_version_2_3_or_4_manifest_with_a_line_missing_repeated_or_out_of_order_is_exit_65` | renamed on the other side | `a_manifest_of_version_2_to_5_with_a_line_missing_repeated_or_out_of_order_is_exit_65` |
| 4 | `tests/world-params/pay.rs` | `a_version_2_3_or_4_line_with_any_one_byte_deleted_inserted_or_replaced_is_exit_65_or_canonical_itself` | renamed on the other side | `a_line_of_version_2_to_5_with_any_one_byte_deleted_inserted_or_replaced_is_exit_65_or_canonical_itself` |
| 4 | `tests/world-params/pay.rs` | `generate_keeps_a_finished_stream_of_the_requested_rules_version_be_it_1_2_3_or_4` | renamed on the other side | `generate_keeps_a_finished_stream_of_the_requested_rules_version_be_it_1_2_3_4_or_5` |
| 4 | `tests/world-params/pay.rs` | `a_generated_version_2_3_or_4_manifest_counts_the_payments_written_and_those_beyond_the_range` | renamed on the other side | `a_generated_manifest_of_version_2_to_5_counts_the_payments_written_and_those_beyond_the_range` |

## BREAKS.md

B-1 to B-109, no gap, no double. Every cited commit is an ancestor. B-107 (version 5's old B-105) says honestly that its guard no longer shows the fix; plant 19 removes the fix and proof-core, proof-check and proof-kill stay green, which agrees. B-109 is open and honest but for finding 5. Only README lines 161 and 182 cite B-109; I found no stale number.

## Plants

Env-switched in my clone. Baseline without a plant: green in every set used for a red result (64 proof-core tests by filter, 81 lib tests, 47 proof-schedule, 208 settle).

| No. | Place | Defect | Result |
|---|---|---|---|
| 4 | digest.rs | response names of version 5 as below 5 | red, 3 |
| 5 | digest.rs | `DECLINED_LIMIT` named at version 4 | red, 3 |
| 6 | digest.rs | payment counts at `== 2` only (version 5's old line) | red, 2 |
| 22 | digest.rs | no `EXPIRED` among the states at 5 | red, 3 |
| 9 | report_cmd.rs | payments at `== 2` only | red, 1 |
| 11 | cli.rs | `--rules-version 5` refused | red, 6 |
| 12 | cli.rs | `--world limits` gives `expiry` | red, 15 |
| 13 | cli.rs | limit settings not among the flags | red, 16 |
| 20 | probe.rs | applied constants not taken | red, 3 |
| 21 | parent.rs | final partition judged as at version 4 | red, 2 |
| 1 | check.rs | checker claims to follow 5 | red, 1 (lib) |
| 23 | schedule.rs | partitions of three operators at 5 | red, 1 and 1 |
| 25 | predict.rs | hold term fixed at 7 at 5 | red, 2 |
| 26 | settlement.rs | no `AFTER_END` mark at 5 | red, 2 |
| 27 | settlement.rs | hold ends a second late at 5 | red, 4 |
| 7, 8, 10, 24 together | digest.rs, report_cmd.rs, predict.rs | payment and fee counts absent at 5; first late fee fixed at 3,000 at 5 | **green** (lib, proof-core, proof-compare whole) |
| 2, 3, 15, 18 together | check.rs, run_cmd.rs, parent.rs | "not followed" guards and reasons removed | **green** (proof-core, proof-check, proof-kill whole) |
| 16, 17, 19 together | check_cmd.rs, probe.rs, inputs.rs | "no invariant was evaluated" dropped; epochs counted as checked; B-107's fix removed | **green** (same suites) |

15 red, 11 green. Eight red ones (4, 5, 6, 9, 11, 12, 13, 22) lie in files with a conflict settled by hand, two (20, 21) in files both sides changed that merged cleanly, and five in code that only one side changed. So fewer than ten of the red ones are in hand-settled files in the strict sense: the rest of the settled conflicts are imports, tests and documents. The green ones lie in paths that findings 2 and 3 name, in PROOF-1068 (open) and in B-107.

## Lines

- 3,104 ids, no duplicate, none lost or invented, each text from the side that changed it. 197 open in card-year (one more open line in the tree belongs to another gym).
- 121 lines arrived with version 4. 28 are reopened, as claimed: PROOF-175, 183 to 187, 189 to 193, 545, 559, 702, 1013 and INV-001, 005 to 010, 012, 014 to 017, 029. Rightly open: the checker evaluates nothing at version 5.
- The four left open (PROOF-1067, 1068, 1177, 1234) are rightly open: their tests run at versions 3 and 4 only. Plant 24 (PROOF-1068) is green.
- PROOF-197 stays closed rightly: it names `golden` and `hostile`, both version 1.

**Wrongly open:** none found.

**Wrongly closed, by the merger's own rule:**
- PROOF-1060: the report of a violation of V24 and V25, unbounded by version, same form as the reopened PROOF-559.
- INV-022 and INV-023: `ticks_ignored` and `recon_breaks` are 0 in a well-formed stream, unbounded by version. Only the checker cites them, in the same function as the reopened INV-012, and it skips both at version 5.

Smallest change: open the three, or give them a version 5 test.

**Sample.** I chose by pattern (`checker`, `invariant`, `compare`) and read all 281 closed lines that match, and the 121 arrivals. These 40 I judged one by one against version 5:

| Lines | Judgement |
|---|---|
| PROOF-176, 180, 181, 182, 558 | hold: skips and barrier counts are printed at 5 too (run for 180, 181, 558; read for 176, 182) |
| PROOF-194, 195, 196, 554 | hold: run at 5, plain and with 25 kills |
| PROOF-197 | version 1 fixtures |
| PROOF-216, 218, 219, 220, 221, 471, 561 | hold: `compare` run at 5 and over the changed year |
| PROOF-222, 223, 224, 226 | hold by reading; not provoked at 5 |
| PROOF-466, 1015 | hold: 466 asks for at least one evaluated invariant |
| PROOF-1240, 1241 | hold: output of 5 and of 4 seen |
| PROOF-1060, INV-022, INV-023 | wrongly closed, above |
| INV-011, 018, 024 | bound to version 3 or lower |
| INV-026, 028 | hold: determinism and resumption; kill run and changed year at 5 run with equal digest |
| LIFE-027 to 033 | acceptable: the settle suite holds each version 4 step against version 5 (`Run::tick_at_4_and_5`). The 13 INV lines were judged more strictly |

## Versions 1 to 4, run on the clean head (release)

| Run | Result |
|---|---|
| `expiry` | digest `1ee4b27c…`, as expected; `compare --epochs all` exit 0; `check` exit 0, no violation |
| `hostile-expiry` | digest `a83e48a4…`, as expected; `check` exit 0, no violation |
| `fees` | digest `07d6462a…`; `check` exit 0, no violation |
| `limits` changed from 4 to 5 at epoch 200 | digest `a06ff7ac…`, as expected; 367 barriers |

## Version 5 with version 4's tools

- **`check`** skips and says so: `evaluated  none`, a reason for each invariant, "no invariant was evaluated", exit 2. The same over the changed year and over `expiry --rules-version 5`.
- **`run --check-invariants`** checks 0 of 367 epochs, gives the reason, exit 2; also in a kill run. Exception: finding 1.
- **`compare`** runs as version 5, over a whole year and over the changed year, all 367 barriers and both sinks equal, exit 0.
- **`attack oracle`** has no version 5 case. I ran it at scale fast: 135 cases passed. `--case limits` is refused with 64 by `oracle`, `invariants`, `kills` and `matrix`. The README says that no attack suite uses such a stream.
- **`report summary` and `report statements`** run at 5 and print all counts.
- I saw nothing that silently runs 5 as 4.

## Not verified

- The whole leg: I read the merger's log and did not repeat it.
- `attack oracle` at scale release, and every other attack suite beyond the refusal of `--case limits`.
- Versions 1 and 2 by a run of my own; only the merger's leg covers their digests.
- The remerge diffs of README, rules-design, proof-specs and the rules specs were checked by script and in part by eye, not read whole.
- The green plants against the suites I did not name.
- PROOF-176, 182, 222, 223, 224 and 226 by a run at version 5.
- The cause of finding 1 is from reading; I did not try the change.
