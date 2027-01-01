# For the inspector: version 5's checker and reports (P5a)

Branch `cc/v5-check`, `262e81e3..a7dafdbc`, ten commits, not pushed. Nothing under `crates/` or `conformance/`; none of P5b's files touched.

## What is new

- `src/proof/check.rs`: `FOLLOWED = 5`; VL1 to VL5; V13 without AUTH bytes 40 to 45 at version 5 only. VL5 reads `LIMIT_SET` and `AUTH_DECIDE` from the ingress by its own reading of the rules (`PROOF-1272`) and does not call `tests/request-limit/invariants.rs`.
- `epochs.rs`, `check_cmd.rs`, `probe.rs`: each image is judged by the version of the life that committed it (`PROOF-1277`).
- `run_cmd.rs`: B-110.
- New lines: `PROOF-684` (the reason a first part gives) and `PROOF-685` (`check --epoch` with an unreadable `epochs.tsv`). `-686` to `-689` are free.

| Commit | |
|---|---|
| `b0c5f820` | refactor: the checker is given the whole `StreamNotes`; green before and after |
| `cf7c849f` | failing tests; PROOF-1060, INV-022, INV-023 reopened |
| `b27f5c16` | B-110 fixed |
| `6dfbb442` | the checker follows version 5; three tests corrected (below) |
| `ba40c78b`, `e02b58b3` | PROOF-685: failing test, then the code |
| `7e450ece` | README, proof design §8, B-109 |
| `ab6d4948` | PROOF-590's tests at version 5 |
| `ccd404f3` | 93 lines marked `[x]` |
| `a7dafdbc` | the status field of B-109 and B-110 |

## The findings of the merge's inspection

1. **B-110**: recorded with seed and reproduction; test red first. The reproduction now ends with "the run was told to stop at epoch 200".
2. **A version the checker does not follow: not as asked.** The manifest reader refuses version 6 with exit 65 before the checker is asked, so exit 2 with the words cannot be reached from the command line. Held instead by an end-to-end test that `check` and `run --check-invariants` give 65 and judge nothing (`version_5::check_and_run_refuse_a_version_above_the_last_and_judge_nothing`) and a unit test of `not_followed(6)` and its words.
3. Finding 4: PROOF-1060, INV-022 and INV-023 were reopened in `cf7c849f` and closed with the rest, each with a plant.
4. Finding 5: B-109 is `fixed`; README and proof design §8 say what is true now.
5. The 15 + 13 reopened lines are closed, each with a plant at version 5.

## Runs by hand

Release build, `logs/runs.log`, seed `4341524459454152`. The 367 barriers come from `run --check-invariants`; `check` judges one image, here the last and the one at E.

| Run | Checked | Violations | Digest |
|---|---|---|---|
| `limits` | 367 of 367 | 0 | `a06ff7accc787fac5dc5588ce4ff7da3c2bd6a3d74e33bcce27133aecae73142` |
| `limits`, version 4 to E, then 5; E = 1, 183, 214 | E + (367 − E) | 0, and 0 from `check` at E and at the end | the same |
| the same, E = 215 | refused, exit 64 `CARD-E-VERSION` | | |
| `slice` / `payments` / `fees` / `expiry` | 32 / 67 / 366 / 71 | 0 | `fd486ba3…` / `9d2750f6…` / `07d6462a…` / `1ee4b27c…`, unmoved |

`compare` over `limits` finds no difference. The first part of a changed run exits 2, with its stop as the reason.

## The leg

- First, at `ccd404f3`: 3,531 passed, **1 failed**, 18 ignored (`logs/leg-first.log`). The test of `BREAKS.md` wants `Status: fixed` alone; B-109 and B-110 named a file there. Corrected in `a7dafdbc`, documentation alone.
- **At `a7dafdbc`**, 00:01:33 to 00:19:54, 18 suspends before and after: **3532 passed, 0 failed, 18 ignored**; release settle 208 passed (`logs/leg.log`, `leg-settle.log`).
- Names against the leg at `262e81e3`: none lost, 6 renamed, 28 added, none newly ignored (`names.txt`).

## What I decided

- **`epochs.tsv` is read for the version only when the manifest says 5.** My first form always read it and broke the contract of PROOF-1012, 1155 and 1156.
- **PROOF-685:** under `--epoch`, where that file cannot be read, `check` judges by the manifest's version and prints that it does. For an image below the change that can name false violations; the printed line is the warning.
- **A restored image** is judged, in the life that restored it, by the version of the life that committed it. The design's sentence is corrected to that.
- VL1 to VL5 report at most one field per invariant and account. VL4 and VL5 are named as skipped without an earlier image or without the ingress. When the day of a cut has no TICK, VL5 counts every request.
- A first part already at its barrier exits 0 even with `--check-invariants`. PROOF-1248 now says "without `--raw`"; the behaviour is as it was.
- Floors for V26 to V30 and VL in the suite `invariants` are left to the later lanes; the suite judges by the manifest's version.

## Where a test of mine was wrong

- Three tests of `cf7c849f` asked for the wrong thing and were corrected in `6dfbb442`, beside the code: one counted request planted breaks VL2 as well as VL1; a life judges a restored image only where the epoch has no line; random bytes can satisfy VL2. (The commit message says four; the fourth file touched only gained a field.) **Look at these first**: they changed after I had seen the program's answer.
- **The worked report of Y1** was red at first because I had the due days wrong by hand. Worked again from rules design §6.5 (`cycle_day` 10 gives day 5, the earliest at least 21 days after the cut): 5 February and 5 March. The program was right, so the line counts as green at once and its plants are the evidence.
- `6dfbb442` was committed with one test still red (a restored image's line is not the first one printed). Corrected in `ba40c78b`; my script had hidden the failure and no longer does.
- **`cargo fmt`** rewrote the whole package once in this worktree. Everything was restored before any commit; the diff holds my changes alone.

## For the joining

- `CheckInput.payments` and `Subject.payments` are now `notes: Option<&StreamNotes>`; `StreamNotes` has `limits` and `first_ticks`. Callers changed with it: `sim/judge.rs`, `tests/proof-evidence/mutants.rs`, `tests/version-3/mod.rs`.
- `tests/version-4/mod.rs` has new helpers (`k2`, `y1`, `request_limits`, `at_version`, ...). If P5b changed it as well, take both sides.
- Six tests are renamed, none lost: `…follows_versions_1_to_4…` to `…1_to_5…` in `check/tests.rs`; in `proof-check` `expiry::` the four names ending `_at_version_4` or `_at_version_4_only` to `_from_version_4_on` or `_on_only`, and `a_version_4_table_of_arbitrary_bytes_is_reported_and_never_panics` to `a_table_of_arbitrary_bytes_is_reported_from_version_4_on_and_never_panics`.
- Next free break: B-111.

## Not verified

- The attack suites at version 5; README says "not yet".
- The exit-2 branch for a version that is not followed, end to end (finding 2).
- Lines left open although close to this lane: PROOF-1067, 1068, 1177, 1203, 1223 to 1235, 1254 to 1269, 1279 to 1317.

## Per line: test and plant

`plants5.py` holds the plants, `logs/plants.log` and `logs/plants_b.log` what each one said. Six rows were BAD in the first batch: five because the test lacked version 5 or the plant was limited wrongly, all `ok` in the second; `BELOW-NAMED` for PROOF-1199, not a line of mine, was dropped. The control without a plant is green before and after both. "green at once": the plant is the only evidence. Each line has at least one plant that acts at version 5 alone or is met by a test of version 5 alone. Of the plants named `ANY-`, those in the reports act at version 5 alone and the others at every version; `BELOW-` acts below version 5 by intent.

| Line | Test | First seen | Plants |
|---|---|---|---|
| INV-001 | `expiry::a_fault_with_its_sums_moved_along_breaks_one_invariant_from_version_4_on` | red | SILENT-V1 |
| INV-002 | `expiry::a_fault_with_its_sums_moved_along_breaks_one_invariant_from_version_4_on` | red | SILENT-V2 |
| INV-003 | `expiry::a_fault_with_its_sums_moved_along_breaks_one_invariant_from_version_4_on` | red | SILENT-V3 |
| INV-004 | `expiry::a_fault_with_its_sums_moved_along_breaks_one_invariant_from_version_4_on` | red | SILENT-V4 |
| INV-005 | `expiry::a_fault_with_its_sums_moved_along_breaks_one_invariant_from_version_4_on` | red | SILENT-V5 |
| INV-006 | `expiry::a_fault_with_its_sums_moved_along_breaks_one_invariant_from_version_4_on` | red | SILENT-V6 |
| INV-007 | `expiry::a_fault_with_its_sums_moved_along_breaks_one_invariant_from_version_4_on` | red | SILENT-V7 |
| INV-008 | `expiry::a_fault_with_its_sums_moved_along_breaks_one_invariant_from_version_4_on` | red | SILENT-V8 |
| INV-009 | `expiry::a_fault_with_its_sums_moved_along_breaks_one_invariant_from_version_4_on` | red | SILENT-V9 |
| INV-010 | `expiry::a_fault_with_its_sums_moved_along_breaks_one_invariant_from_version_4_on` | red | SILENT-V10 |
| INV-012 | `expiry::a_fault_with_its_sums_moved_along_breaks_one_invariant_from_version_4_on` | red | SILENT-V12 |
| INV-013 | `expiry::a_fault_with_its_sums_moved_along_breaks_one_invariant_from_version_4_on` | red | SILENT-V13 |
| INV-013 | `limits::the_bytes_40_to_45_of_auth_are_reserved_below_version_5_alone` | red | BELOW-BYTES, V13-AS-4 |
| INV-014 | `expiry::a_fault_with_its_sums_moved_along_breaks_one_invariant_from_version_4_on` | red | SILENT-V14 |
| INV-015 | `expiry::a_fault_with_its_sums_moved_along_breaks_one_invariant_from_version_4_on` | red | SILENT-V15 |
| INV-016 | `expiry::a_fault_with_its_sums_moved_along_breaks_one_invariant_from_version_4_on` | red | SILENT-V16 |
| INV-017 | `expiry::v17_v18_v23_and_inv_029_are_broken_alone_from_version_4_on` | red | SILENT-V17 |
| INV-019 | `late_fees::v14_v15_v16_and_v21_are_judged_at_version_3_only_at_a_barrier_known_to_be_clean` | red | UNCLEAN |
| INV-019 | `expiry::v26_to_v28_are_evaluated_at_an_unclean_barrier_too` | red | UNCLEAN |
| INV-020 | `expiry::the_invariants_of_version_4_are_evaluated_wherever_what_they_read_is_given` | red | UNKNOWN |
| INV-021 | `expiry::the_invariants_of_version_4_are_evaluated_wherever_what_they_read_is_given` | red | ONE-TABLE |
| INV-022 | `version_5::check_and_run_judge_a_run_of_version_5` | red | ANY-TICKS |
| INV-023 | `version_5::check_and_run_judge_a_run_of_version_5` | red | ANY-BREAKS |
| INV-029 | `expiry::v17_v18_v23_and_inv_029_are_broken_alone_from_version_4_on` | red | SILENT-INV-029 |
| INV-030 | `expiry::a_fault_with_its_sums_moved_along_breaks_one_invariant_from_version_4_on` | red | SILENT-V19 |
| INV-031 | `expiry::a_fault_with_its_sums_moved_along_breaks_one_invariant_from_version_4_on` | red | SILENT-V20 |
| INV-032 | `expiry::a_fault_with_its_sums_moved_along_breaks_one_invariant_from_version_4_on` | red | SILENT-V21 |
| INV-032 | `overtaken::v21_reads_the_43_bits_of_the_sum_and_not_the_owed_numbers` | red | V21-48 |
| INV-033 | `expiry::a_fault_with_its_sums_moved_along_breaks_one_invariant_from_version_4_on` | red | SILENT-V22 |
| INV-034 | `expiry::v17_v18_v23_and_inv_029_are_broken_alone_from_version_4_on` | red | SILENT-V23 |
| INV-036 | `expiry::a_fault_with_its_sums_moved_along_breaks_one_invariant_from_version_4_on` | red | SILENT-V24 |
| INV-037 | `expiry::a_fault_with_its_sums_moved_along_breaks_one_invariant_from_version_4_on` | red | SILENT-V25 |
| LIFE-034 | `expiry::the_invariants_of_version_4_are_evaluated_wherever_what_they_read_is_given` | red | V26-DIR |
| LIFE-036 | `expiry::without_an_earlier_table_neither_v29_nor_v30_is_reported` | red | 29-ALONE |
| LIMIT-048 | `limits::each_planted_limit_breaks_its_own_invariant_and_no_other` | red | SILENT-VL1, SILENT-VL2, SILENT-VL3, SILENT-VL4, SILENT-VL5 |
| LIMIT-049 | `limits::the_bytes_40_to_45_of_auth_are_reserved_below_version_5_alone` | red | BELOW-NAMED, BELOW-BYTES |
| LIMIT-050 | `version_5::check_judges_each_image_of_a_changed_run_by_the_version_that_committed_it` | red | AS-MANIFEST |
| LIMIT-051 | `limits::vl3_requires_of_the_account_of_a_code_5_a_limit_an_open_account_and_a_tested_number` | red | VL3-AT-APPROVAL |
| PROOF-1013 | `version_5::check_judges_the_outputs_that_an_image_of_version_5_counts` | red | SHORT, SHORT-V17 |
| PROOF-1052 | `expiry::a_run_of_version_5_with_a_request_limit_prints_the_figures_worked_out_by_hand` | green at once | ANY-FEE-0 |
| PROOF-1053 | `expiry::the_fees_of_a_year_start_again_at_version_4_with_the_first_statement_that_closes_in_the_next` | green at once | ANY-YEAR-ONE, ANY-YEAR-DUE |
| PROOF-1053 | `expiry::a_run_of_version_5_with_a_request_limit_prints_the_figures_worked_out_by_hand` | green at once | ANY-YEAR-PLUS |
| PROOF-1055 | `expiry::a_run_of_version_4_prints_the_figures_worked_out_by_hand` | green at once | ANY-FEES-OPEN |
| PROOF-1055 | `expiry::a_run_of_version_5_with_a_request_limit_prints_the_figures_worked_out_by_hand` | green at once | ANY-NO-FEES |
| PROOF-1056 | `expiry::a_fault_with_its_sums_moved_along_breaks_one_invariant_from_version_4_on` | red | SILENT-V24, SILENT-V25 |
| PROOF-1060 | `late_fees::a_planted_fee_on_the_last_statement_of_f2_breaks_v24_and_no_other_invariant` | red | FIELDS |
| PROOF-1060 | `late_fees::a_planted_fee_of_the_open_cycle_breaks_v25_and_no_other_invariant` | red | FIELDS |
| PROOF-1170 | `expiry::a_run_of_version_5_with_a_request_limit_prints_the_figures_worked_out_by_hand` | green at once | ANY-UP-TO-FIRST |
| PROOF-1170 | `expiry::a_run_of_version_4_prints_the_figures_worked_out_by_hand` | green at once | ANY-UP-TO-GONE |
| PROOF-1171 | `overtaken::every_invariant_holds_at_every_barrier_of_the_cases_of_overtaken_payments` | red | OWED-NOT |
| PROOF-1171 | `overtaken::the_payments_taken_are_those_the_page_names` | green at once | OWED-TWICE |
| PROOF-1171 | `overtaken::a_number_is_taken_once_and_within_five_of_the_highest` | green at once | OWED-4 |
| PROOF-1171 | `overtaken::v22_expects_the_owed_numbers_of_the_payments_before_the_barrier` | red | OWED-ALL |
| PROOF-1172 | `overtaken::what_v22_expects_of_payments_owed_does_not_depend_on_what_the_image_holds` | red | OWED-IMAGE |
| PROOF-1173 | `overtaken::v22_expects_the_owed_numbers_of_the_payments_before_the_barrier` | red | OWED-NAME |
| PROOF-1174 | `overtaken::v21_reads_the_43_bits_of_the_sum_and_not_the_owed_numbers` | red | V21-48 |
| PROOF-1196 | `expiry::a_statement_of_version_4_has_the_line_of_version_3` | green at once | ANY-TERM-SHOWN |
| PROOF-1197 | `expiry::v26_to_v28_are_evaluated_at_an_unclean_barrier_too` | red | V26-CLEAN |
| PROOF-1197 | `expiry::the_invariants_of_version_4_are_evaluated_wherever_what_they_read_is_given` | red | V26-DIR |
| PROOF-1197 | `version_5::check_and_run_judge_a_run_of_version_5` | red | V26-DIR |
| PROOF-1197 | `expiry::v26_measures_from_the_end_of_the_last_closed_day_with_the_term_of_the_manifest` | red | TERM-7 |
| PROOF-1198 | `expiry::v29_and_v30_compare_the_second_of_an_approval_that_was_open` | red | TERM-7 |
| PROOF-1198 | `version_5::a_run_of_version_5_checks_the_epoch_it_restored` | red | ANY-RUN-ALONE |
| PROOF-1200 | `expiry::the_invariants_of_version_4_are_evaluated_wherever_what_they_read_is_given` | red | 29-UNNAMED |
| PROOF-1200 | `version_5::check_and_run_judge_a_run_of_version_5` | red | 29-UNNAMED |
| PROOF-1201 | `expiry::v28_names_the_first_wrong_field_of_an_expired_approval` | red | V28-LEGS, V28-RESPONSE, V28-HOLD, V28-FLAGS |
| PROOF-1201 | `expiry::each_planted_expiry_breaks_its_own_invariant_and_no_other` | red | V28-NAME |
| PROOF-1242 | `expiry::a_statement_of_version_4_has_the_line_of_version_3` | green at once | ANY-TERM-SHOWN |
| PROOF-1270 | `limits::each_planted_limit_breaks_its_own_invariant_and_no_other` | red | SILENT-VL1, SILENT-VL2, SILENT-VL3 |
| PROOF-1270 | `limits::vl1_to_vl5_are_evaluated_at_an_unclean_barrier_too` | red | VL-CLEAN |
| PROOF-1270 | `limits::vl1_requires_both_numbers_of_an_account_without_a_limit_to_be_0` | red | VL1-COUNT-ONLY |
| PROOF-1270 | `limits::vl2_bounds_the_count_by_the_limit_and_by_the_numbers_tested_and_those_by_the_numbers_offered` | red | VL2-A, VL2-B, VL2-C, VL2-GE |
| PROOF-1270 | `limits::vl3_requires_of_the_account_of_a_code_5_a_limit_an_open_account_and_a_tested_number` | red | VL3-LOG, VL3-SLOT, VL3-STATUS, VL3-LE |
| PROOF-1270 | `limits::the_bytes_40_to_45_of_auth_are_reserved_below_version_5_alone` | red | V13-AS-4 |
| PROOF-1271 | `limits::each_planted_limit_breaks_its_own_invariant_and_no_other` | red | SILENT-VL4 |
| PROOF-1271 | `limits::vl4_lets_no_limit_change_no_number_fall_and_no_count_fall_within_a_cycle` | red | VL4-FIRST, VL4-LIMIT, VL4-OVER-CLOSE, VL4-COUNT, VL4-NEXT |
| PROOF-1272 | `limits::each_planted_limit_breaks_its_own_invariant_and_no_other` | red | SILENT-VL5 |
| PROOF-1272 | `limits::vl5_does_not_take_the_counting_requests_from_the_image` | red | VL5-IMAGE |
| PROOF-1272 | `limits::vl5_expects_what_the_records_before_the_barrier_give` | red | VL5-NO-CLOSE, VL5-NO-MIN, VL5-AFTER, SECOND-LIMIT, BEFORE-LIMIT, REPEATS |
| PROOF-1272 | `limits::vl5_counts_no_record_that_the_rules_refuse` | red | TAKE-CRC, TAKE-EARLY, TAKE-LATE, ... (11) |
| PROOF-1273 | `limits::vl1_requires_both_numbers_of_an_account_without_a_limit_to_be_0` | red | VL1-NEXT-ONLY |
| PROOF-1273 | `limits::vl3_requires_of_the_account_of_a_code_5_a_limit_an_open_account_and_a_tested_number` | red | VL3-AT-APPROVAL |
| PROOF-1274 | `limits::the_bytes_40_to_45_of_auth_are_reserved_below_version_5_alone` | red | BELOW-NAMED |
| PROOF-1275 | `limits::the_bytes_40_to_45_of_auth_are_reserved_below_version_5_alone` | red | BELOW-BYTES |
| PROOF-1276 | `version_5::compare_names_the_bytes_40_to_47_of_auth_as_reserved_below_version_5` | green at once | BELOW-NAMES |
| PROOF-1277 | `version_5::check_judges_each_image_of_a_changed_run_by_the_version_that_committed_it` | red | AS-MANIFEST |
| PROOF-1277 | `version_5::a_run_that_changes_the_rules_judges_the_epoch_it_restored_by_the_version_before` | red | AS-MANIFEST, LIFE-OWN |
| PROOF-1277 | `version_5::an_epoch_that_a_later_life_recorded_is_judged_by_the_version_of_the_life_before_it` | red | RESTORED-AS-OWN, LIFE-BETWEEN |
| PROOF-1278 | `limits::vl4_and_vl5_are_named_as_skipped_where_the_earlier_table_or_the_ingress_is_missing` | red | VL4-UNNAMED, VL5-UNNAMED |
| PROOF-174 | `version_5::check_and_run_judge_a_run_of_version_5` | red | FOLLOW-4 |
| PROOF-174 | `expiry::a_fault_with_its_sums_moved_along_breaks_one_invariant_from_version_4_on` | red | SILENT-V1, SILENT-V2, SILENT-V3, ... (22) |
| PROOF-175 | `expiry::a_fault_with_its_sums_moved_along_breaks_one_invariant_from_version_4_on` | red | SILENT-V1, SILENT-V2, SILENT-V3, ... (22) |
| PROOF-183 | `version_5::check_compares_a_run_of_version_5_with_the_latest_earlier_image_and_with_the_named_one` | red | NAMED-NOT |
| PROOF-184 | `expiry::v17_v18_v23_and_inv_029_are_broken_alone_from_version_4_on` | red | SILENT-V17 |
| PROOF-184 | `version_5::check_judges_the_outputs_that_an_image_of_version_5_counts` | red | V17-WF |
| PROOF-185 | `version_5::check_compares_a_run_of_version_5_with_the_latest_earlier_image_and_with_the_named_one` | red | LATEST-NOT, LATEST-ONE |
| PROOF-186 | `version_5::a_well_formed_stream_of_version_5_allows_no_flag_no_break_and_no_ignored_tick` | red | SILENT-recon_breaks, SILENT-ticks_ignored, SILENT-approval_flags |
| PROOF-186 | `version_5::check_and_run_judge_a_run_of_version_5` | red | NOT-WELL |
| PROOF-187 | `limits::each_planted_limit_breaks_its_own_invariant_and_no_other` | red | SWAPPED, FIELDS |
| PROOF-188 | `proof::check::tests::the_checker_follows_versions_1_to_5_and_says_why_it_judges_nothing_at_the_next` | red | ANY-FOLLOW |
| PROOF-188 | `limits::vl4_and_vl5_are_named_as_skipped_where_the_earlier_table_or_the_ingress_is_missing` | red | VL5-UNNAMED |
| PROOF-189 | `version_5::check_compares_a_run_of_version_5_with_the_latest_earlier_image_and_with_the_named_one` | red | EXIT-0 |
| PROOF-190 | `version_5::check_and_run_judge_a_run_of_version_5` | red | COMMIT-NOT |
| PROOF-190 | `proof::probe::tests::a_life_of_version_5_judges_the_bytes_of_the_image_on_the_disk` | red | ANY-MEMORY |
| PROOF-191 | `version_5::a_run_of_version_5_checks_the_epoch_it_restored` | red | ANY-RESTORED-NOT, ANY-RUN-ALONE |
| PROOF-192 | `version_5::a_run_of_version_5_checks_the_epoch_it_restored` | red | VIOLATED-ENDS |
| PROOF-193 | `version_5::a_run_of_version_5_checks_the_epoch_it_restored` | red | ANY-LOST |
| PROOF-545 | `expiry::v17_v18_v23_and_inv_029_are_broken_alone_from_version_4_on` | red | SILENT-INV-029 |
| PROOF-559 | `expiry::v17_v18_v23_and_inv_029_are_broken_alone_from_version_4_on` | red | FIELDS |
| PROOF-579 | `expiry::a_run_of_version_5_with_a_request_limit_prints_the_figures_worked_out_by_hand` | green at once | ANY-ST-PAY |
| PROOF-580 | `expiry::a_statement_of_version_4_has_the_line_of_version_3` | green at once | ANY-MARK |
| PROOF-580 | `expiry::a_run_of_version_5_with_a_request_limit_prints_the_figures_worked_out_by_hand` | green at once | ANY-NO-MARK |
| PROOF-583 | `expiry::a_run_of_version_5_with_a_request_limit_prints_the_figures_worked_out_by_hand` | green at once | ANY-CREDITED-ST |
| PROOF-583 | `expiry::a_run_of_version_4_prints_the_figures_worked_out_by_hand` | green at once | ANY-CREDITED-LE |
| PROOF-583 | `expiry::the_payment_and_fee_counts_of_version_4_are_sums_without_the_owed_numbers` | green at once | ANY-WAITING |
| PROOF-584 | `expiry::a_run_of_version_4_prints_the_figures_worked_out_by_hand` | green at once | ANY-MISSED-LE |
| PROOF-584 | `expiry::a_run_of_version_5_with_a_request_limit_prints_the_figures_worked_out_by_hand` | green at once | ANY-DUE |
| PROOF-586 | `expiry::a_fault_with_its_sums_moved_along_breaks_one_invariant_from_version_4_on` | red | SILENT-V19, SILENT-V20 |
| PROOF-587 | `expiry::a_fault_with_its_sums_moved_along_breaks_one_invariant_from_version_4_on` | red | SILENT-V21 |
| PROOF-588 | `late_fees::v14_v15_v16_and_v21_are_judged_at_version_3_only_at_a_barrier_known_to_be_clean` | red | UNCLEAN |
| PROOF-588 | `expiry::v26_to_v28_are_evaluated_at_an_unclean_barrier_too` | red | UNCLEAN |
| PROOF-589 | `expiry::a_fault_with_its_sums_moved_along_breaks_one_invariant_from_version_4_on` | red | SILENT-V22 |
| PROOF-590 | `proof::check::tests::payments::a_payment_that_fails_any_check_of_the_host_or_the_application_is_not_accepted` | green at once | PAY-RESERVED, PAY-HOST |
| PROOF-590 | `proof::check::tests::payments::a_payment_counts_until_the_first_accepted_end_of_stream` | green at once | PAY-END |
| PROOF-591 | `expiry::the_invariants_of_version_4_are_evaluated_wherever_what_they_read_is_given` | red | UNKNOWN, NO-INGRESS |
| PROOF-644 | `expiry::v17_v18_v23_and_inv_029_are_broken_alone_from_version_4_on` | red | SILENT-V23 |
| PROOF-685 | `version_5::check_of_an_epoch_falls_back_to_the_version_of_the_manifest_when_the_record_of_the_lives_cannot_be_read` | red | NO-FALLBACK, FALLBACK-SILENT |
| PROOF-702 | `version_5::check_and_run_judge_a_run_of_version_5` | red | ANY-SKIPPED |
| STMT-063 | `expiry::a_run_of_version_5_with_a_request_limit_prints_the_figures_worked_out_by_hand` | green at once | ANY-FEE-0 |
| STMT-064 | `expiry::the_fees_of_a_year_start_again_at_version_4_with_the_first_statement_that_closes_in_the_next` | green at once | ANY-YEAR-ONE, ANY-YEAR-DUE |
| STMT-064 | `expiry::a_run_of_version_5_with_a_request_limit_prints_the_figures_worked_out_by_hand` | green at once | ANY-YEAR-PLUS |
| STMT-103 | `expiry::a_run_of_version_5_with_a_request_limit_prints_the_figures_worked_out_by_hand` | green at once | ANY-UP-TO-FIRST |
| STMT-103 | `expiry::a_run_of_version_4_prints_the_figures_worked_out_by_hand` | green at once | ANY-UP-TO-GONE |
| WIRE-013 | `change::generate_and_run_make_streams_of_the_versions_3_4_and_5` | green at once | ANY-MANIFEST |
| WIRE-013 | `expiry::a_run_of_version_5_with_a_request_limit_prints_the_figures_worked_out_by_hand` | green at once | ANY-NO-RULES |

## Red reasons

The end of what each test said before the code, from `logs/red1.log` to `red4.log`.

| Test | Log | Said |
|---|---|---|
| `change::a_first_part_that_checks_the_invariants_gives_the_stop_as_the_reason_for_the_epochs_it_left` | red1 | ker follows rules versions 1 to 4 alone\n") right: (Some(2), "not done: invariants were asked for at 41 epochs and checked at 10; the run was told to stop at epoch 10\n") |
| `expiry::a_fault_with_its_sums_moved_along_breaks_one_invariant_from_version_4_on` | red1 | V1: [] |
| `expiry::each_planted_expiry_breaks_its_own_invariant_and_no_other` | red1 | assertion `left == right` failed: row 0 left: [] right: [("V26", 7, "settled_s", "more than 172800", "122400")] |
| `expiry::the_invariants_of_version_4_are_evaluated_wherever_what_they_read_is_given` | red1 | assertion `left == right` failed: epoch 1, V1 left: (false, true) right: (true, false) |
| `expiry::v11_allows_an_over_cleared_approval_to_be_cleared_or_expired` | red1 | assertion `left == right` failed left: [] right: [(11, "state", "2 or 4", "0")] |
| `expiry::v17_v18_v23_and_inv_029_are_broken_alone_from_version_4_on` | red1 | assertion `left == right` failed left: [] right: [(V(18), 9, "state")] |
| `expiry::v18_allows_a_hold_to_end_by_time_from_version_4_on_only` | red1 | assertion `left == right` failed: version 5, 0 to 5 left: [] right: [(9, "state")] |
| `expiry::v26_measures_from_the_end_of_the_last_closed_day_with_the_term_of_the_manifest` | red1 | assertion `left == right` failed left: [] right: [(7, "settled_s")] |
| `expiry::v26_to_v28_are_evaluated_at_an_unclean_barrier_too` | red1 | assertion `left == right` failed: V1 left: (false, true) right: (true, false) |
| `expiry::v27_requires_the_mark_exactly_on_an_expired_approval_with_a_posting` | red1 | assertion `left == right` failed: state 0, posted 0, flags 4 left: [] right: [(7, "flags")] |
| `expiry::v28_names_the_first_wrong_field_of_an_expired_approval` | red1 | assertion `left == right` failed: 0001 left: [] right: [("V28", 7, "legs", "bit 0 set", "2")] |
| `expiry::v29_and_v30_compare_the_second_of_an_approval_that_was_open` | red1 | assertion `left == right` failed: OPEN to 4 at 727199 left: [0, 0] right: [1, 0] |
| `expiry::without_an_earlier_table_neither_v29_nor_v30_is_reported` | red1 | assertion `left == right` failed left: [] right: [(7, "settled_s")] |
| `late_fees::a_planted_fee_of_the_open_cycle_breaks_v25_and_no_other_invariant` | red1 | assertion `left == right` failed: F4, 25.1. left: [] right: [("V25", 3, "cycle_late_fee", "2500", "3000")] |
| `late_fees::a_planted_fee_on_the_last_statement_of_f2_breaks_v24_and_no_other_invariant` | red1 | assertion `left == right` failed left: [] right: [("V24", 13, "late_fee", "4100", "3000")] |
| `late_fees::v14_v15_v16_and_v21_are_judged_at_version_3_only_at_a_barrier_known_to_be_clean` | red1 | assertion `left != right` failed: V14: a clean barrier left: [] right: [] |
| `limits::each_planted_limit_breaks_its_own_invariant_and_no_other` | red1 | assertion `left == right` failed: row 0 left: [] right: [("VL1", 1, "limit_next", "0", "1")] |
| `limits::the_bytes_40_to_45_of_auth_are_reserved_below_version_5_alone` | red1 | assertion `left == right` failed: version 5 left: [] right: [("V13", 1, "reserved", "0", "0x01 at byte 6")] |
| `limits::vl1_requires_both_numbers_of_an_account_without_a_limit_to_be_0` | red1 | assertion `left == right` failed: slot 1: 1, 0 left: [] right: [("VL1", 1, "cycle_requests", "0", "1")] |
| `limits::vl1_to_vl5_are_evaluated_at_an_unclean_barrier_too` | red1 | assertion `left == right` failed left: ([], []) right: (["VL1", "VL2", "VL3", "VL4", "VL5"], []) |
| `limits::vl2_bounds_the_count_by_the_limit_and_by_the_numbers_tested_and_those_by_the_numbers_offered` | red1 | assertion `left == right` failed left: [] right: [("VL2", 1, "cycle_requests", "at most 5", "6")] |
| `limits::vl3_requires_of_the_account_of_a_code_5_a_limit_an_open_account_and_a_tested_number` | red1 | assertion `left == right` failed left: [] right: [("VL3", 1, "request_limit", "not 0, as request 5 has code 5", "0")] |
| `limits::vl4_and_vl5_are_named_as_skipped_where_the_earlier_table_or_the_ingress_is_missing` | red1 | assertion `left == right` failed left: ([], []) right: (["VL1", "VL2", "VL3"], [("VL4", "no image of an earlier epoch"), ("VL5", "no ingress")]) |
| `limits::vl4_lets_no_limit_change_no_number_fall_and_no_count_fall_within_a_cycle` | red1 | assertion `left == right` failed left: [] right: [("VL4", 1, "request_limit", "2", "3")] |
| `limits::vl5_counts_no_record_that_the_rules_refuse` | red2 | assertion failed: !of(&Run { images: right.images.clone(), ..run }.judge_same_place(40), "VL5").is_empty() |
| `limits::vl5_does_not_take_the_counting_requests_from_the_image` | red2 | assertion `left == right` failed left: [] right: [("VL5", 1, "cycle_requests", "2", "1")] |
| `limits::vl5_expects_what_the_records_before_the_barrier_give` | red2 | assertion `left == right` failed: overtaken, as K8, epoch 1 left: [] right: [("VL5", 1, "request_limit", "0", "1")] |
| `overtaken::every_invariant_holds_at_every_barrier_of_the_cases_of_overtaken_payments` | red1 | assertion `left == right` failed: T1, epoch 1, V21 left: (false, true) right: (true, false) |
| `overtaken::v21_reads_the_43_bits_of_the_sum_and_not_the_owed_numbers` | red1 | assertion failed: report.evaluated.contains(&Invariant::V(21)) |
| `overtaken::v22_expects_the_owed_numbers_of_the_payments_before_the_barrier` | red1 | assertion `left == right` failed: 10 January, bit 0 left: [] right: [("V22", 3, "payments_owed", "0", "1")] |
| `overtaken::what_v22_expects_of_payments_owed_does_not_depend_on_what_the_image_holds` | red1 | assertion `left == right` failed: T1, 1 left: [] right: [("V22", 3, "payments_owed", "0", "1")] |
| `proof::check::tests::the_checker_follows_versions_1_to_5_and_says_why_it_judges_nothing_at_the_next` | red1 | assertion failed: (1..=5).all(/version/ not_followed(version).is_none()) |
| `proof::probe::tests::a_life_of_version_5_judges_the_bytes_of_the_image_on_the_disk` | red3 | ws rules versions 1 to 4 alone"), (TicksIgnored, "the checker follows rules versions 1 to 4 alone"), (ApprovalFlags, "the checker follows rules versions 1 to 4 alone")] } |
| `version_5::a_run_of_version_5_checks_the_epoch_it_restored` | red2 | checked at 0; V1 to V30, INV-029, recon_breaks, ticks_ignored and approval_flags are skipped: the checker follows rules versions 1 to 4 alone left: Some(2) right: Some(1) |
| `version_5::a_run_that_changes_the_rules_judges_the_epoch_it_restored_by_the_version_before` | red2 | e checker follows rules versions 1 to 4 alone left: "EgressRecords: required 6, found 5" right: "V13: epoch 38, slot 1, field reserved: expected 0, found 0x01 at byte 42" |
| `version_5::a_well_formed_stream_of_version_5_allows_no_flag_no_break_and_no_ignored_tick` | red2 |  alone; the outputs of its run are for compare to judge not done: no invariant was evaluated; the checker follows rules versions 1 to 4 alone left: Some(2) right: Some(1) |
| `version_5::an_epoch_that_a_later_life_recorded_is_judged_by_the_version_of_the_life_before_it` | red2 | ents of egress.bin and dlq.bin are for compare to judge not done: no invariant was evaluated; the checker follows rules versions 1 to 4 alone left: Some(2) right: Some(0) |
| `version_5::check_and_run_judge_a_run_of_version_5` | red2 | checked at 0; V1 to V30, INV-029, recon_breaks, ticks_ignored and approval_flags are skipped: the checker follows rules versions 1 to 4 alone left: Some(2) right: Some(0) |
| `version_5::check_compares_a_run_of_version_5_with_the_latest_earlier_image_and_with_the_named_one` | red2 | ents of egress.bin and dlq.bin are for compare to judge not done: no invariant was evaluated; the checker follows rules versions 1 to 4 alone left: Some(2) right: Some(0) |
| `version_5::check_judges_each_image_of_a_changed_run_by_the_version_that_committed_it` | red2 | ents of egress.bin and dlq.bin are for compare to judge not done: no invariant was evaluated; the checker follows rules versions 1 to 4 alone left: Some(2) right: Some(0) |
| `version_5::check_judges_the_outputs_that_an_image_of_version_5_counts` | red2 | ents of egress.bin and dlq.bin are for compare to judge not done: no invariant was evaluated; the checker follows rules versions 1 to 4 alone left: Some(2) right: Some(0) |
| `version_5::check_of_an_epoch_falls_back_to_the_version_of_the_manifest_when_the_record_of_the_lives_cannot_be_read` | red4 | ome/julian/Projects/nanocrick-v5a/target/tmp/proof-check-changed-without-record/run/epochs.tsv: its first line is "nonsense", not "format 1" left: Some(65) right: Some(0) |

## Merged (01:35, 1 January 2027, by the coordinator)

The zero-context inspection (`INSPECT.md` beside this page) says MERGE at `a7dafdbc`: no blocking finding, no line wrongly closed; each image judged by the right version at E = 1, 183 and 214, through restored lives, kills and a real `kill -9`, every run 0 violations with the digest `a06ff7ac…`; VL1 to VL5 by hand match the rules text, and its own evaluator agreed with the checker on 42,108 images; 108 plants, 88 red, 20 green (test gaps); the three corrected tests were first wrong by the design. `cc/v5` is fast-forwarded to `a7dafdbc` and pushed.

For the joining, from that report: `PROOF-685` reads wider than the program (with `epochs.tsv` absent or empty, `check --epoch` uses the manifest's version without the `version` line); `proof-design.md` lines 195 and 348 still say `--epoch` does not read `epochs.tsv`; the 20 green plants (plain `check` of a first part; VL2 and VL4 on a second account; VL4 and VL5 violations in a well-formed stream; the rest in the report). Not verified: the whole leg by the inspector, four commits built alone, the attack suites at version 5, about 20 closed lines without a plant of the inspector.
