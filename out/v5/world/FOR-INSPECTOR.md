# For the inspector: the world side of rules version 5

In rules version 5 a record can limit how many requests an account makes in one cycle. This lane makes the *world* follow it: the generator that writes a year of records, the manifest that describes the file, the checker that judges a file, and the mutations that damage one on purpose.

Branch `cc/v5-world`, worktree `/home/julian/Projects/nanocrick-v5-world`, base `5d980e3e`. Head: `2f149e3c`. All files named without a folder are in `/home/julian/Projects/nanocrick-notes/out/v5/world/`.

| Commit | What it holds |
|---|---|
| `9ea9ed76` | the types, and the failing tests |
| `17e93095` | the code, the two pins, one sentence in the README |
| `951cc900` | one more test, after a planted error that no test had noticed |
| `2f149e3c` | the markers |

## Runs

Every run stood under the machine lock, after a build with `--no-run`. The kernel log had 10 lines "PM: suspend" at the start and at the end of each run in this table, so none spans a suspend.

| Run | Commit | Passed | Failed | Ignored | Log |
|---|---|---|---|---|---|
| Whole card-year leg on the merged base, before any change | `5d980e3e` | 2,995 | 0 | 17 | `leg-base-5d980e3e.log` |
| World test targets with types and tests only | scratch copy | 477 | 113 | 3 | `red-1-types-only.log` |
| The same targets with the code, before the pins | scratch copy | 584 | 6 | 3 | `green-1-four-wrong-tests.log` |
| The same targets in the worktree | `17e93095` | 590 | 0 | 3 | `green-2-17e93095.log` |
| Whole card-year leg at the head, 07:21:51 to 07:35:09 | `2f149e3c` | 3,077 | 0 | 17 | `leg-head.log` |

The leg is `cargo test -p nc-gym-card -p nc-gym-card-oracle --no-fail-fast`. The world test targets are the unit tests under `world::` and the four test files `world-check`, `world-gen`, `world-mutate` and `world-params`; the numbers count tests.

**The red run.** 113 tests failed because `Rules::of(5)` was unknown, no line of version 5 was written or read, no limit was drawn, W20 was not judged, and the kinds ended with 46. 114 tests are new or have a new name; 22 of them were green without the code. Those 22 are tests of what must not change, refusals that hold for any reason, and tests of the lower versions that got a new name. The seven tests of the lines 456 to 462 failed in a shared helper, because the stream could not be read as one of version 5, so the red run does not show them red one by one.

**Six failures after the code.** Two were the pins, which were not entered yet. Four were tests of mine that were wrong, corrected against the design text and before the first commit:
- a sample of accounts was too small to hold every day of the spread;
- one test of the mutations expected applications in the order of the request, while the design says the order of the kinds in the table;
- one test of the mutations expected every request to be met, but kinds 13 and 14 can take the limits that kind 53 needs;
- one test of the checker forgot that a request which shares the number of a limit is no request any more (§7.1), so W10 and W14 are reported beside W9.

The red log was made with the uncorrected tests.

## What was built

- **Settings** (`params.rs`): five settings of the limits, their ranges and the rule that joins two of them, `Rules::V5`, and the set `limits`.
- **Manifest** (`manifest.rs`): seven more lines, written and accepted at version 5 only.
- **Generator** (`generate.rs`, `draw.rs`): four draws for every account, and one `LIMIT_SET` for each account that is given a limit inside the range.
- **Checker** (`check.rs`): the property W20, and the record kind 6 in the properties that existed.
- **Mutations** (`request.rs`, `mutate.rs`, `mutate/targets.rs`, `mutate/edit.rs`): the kinds 47 to 53. The fixture `hostile-limits` itself belongs to the proof lane; its stream is made and pinned here.

## The stream `limits`

It has 11,034 records: 24 openings, 3,598 requests of two records each, 2,770 clearings, 289 payments, 20 limits, 367 TICKs, 367 CHECKPOINTs and the end. The oracle approves 2,926 requests and declines 672, 411 of them at the limit. 7 clearings, 17 payments and no limit lie beyond the range, and 149 approvals are never cleared.

**Rust and Python agree.** The Rust stream and the one of `third-model/mid-year-rule/limit_world.py` are the same bytes (`python-comparison.log`). I entered the pins only after that.

| Stream | `ingress_sha256` | Identity |
|---|---|---|
| `limits` | `09e71b758550ade4e348a5b7874e45c25383f33392806e00420f5efea64d1556` | `2a22d35db7eeca92510dcdebcac6cf375b29d5ef5411f0475440d21277b0a66b` |
| `limits`, every kind once, mutation seed 1 | `53f633ce74669f99114aea52ff7226706abd3aa2370488a4f6db6775bfbef6ad` | not pinned |

A debug and a release build give both, and all older pins as well (`release-pins.log`). Python does not make the second stream, so that pin rests on the Rust code and the tests of the single kinds.

**The limit floor.** Each count is taken from the bytes of the file. The Rust tests read them through the oracle's table and ask for at least one; the numbers below come from the Python model, which shares no code with either.

| Line | Situation | Count |
|---|---|---|
| 456 | CHECKPOINTs of July before the first limit; those with a hold cleared later, one expired later and a late fee | 31; 24 |
| 457 | requests refused at the limit; those that version 4 approves | 411; 335 |
| 458 | accounts refused, and approved after a later close | 14 |
| 459 | cycles whose last request within the limit is approved and a later one refused | 52 |
| 460 | accounts limited in mid-cycle whose earlier requests do not count | 8 |
| 461 | cycles of an account without a limit with more approvals than the smallest limit | 37 |
| 462 | cycles with a refusal for funds and one at the limit | 12 |

For 463 a test compares the oracle's table at each of the 367 CHECKPOINTs, with `limit_repeated` and `limit_changed` at 1, 3 and all 20 limits. For 464 it takes each of the three damaging kinds under 12 seeds.

**PROOF-1263 holds.** Kind 53 with count 3 and mutation seed 1 repeats a request for the accounts 8, 9 and 4, and all three are counted: `cycle_requests` goes from 0 to 1 each time. The line asks for one. The Python model finds the same three, and `card-year mutate` writes the same 11,040 records as the Python draw (sha256 `340ff2ad8fdbec6a8d8a37e92b820daf3894ba2e8b9d087e0470a1a5ee64ef7c`). The marker belongs to the proof lane; I left it.

## Versions 1 to 4 are unchanged

No older pin was changed or removed. Beside the pins I made 100 streams of versions 1 to 4 (five sets, five seeds) and three mutations of each with every kind of its version, with the program of the base and with this one. All 400 lines of digests of streams and manifests, 45 refusals among them, are equal (`versions-1-to-4-base.txt`, `versions-1-to-4-head.txt`, made by `zz_same.rs`).

## Damaged manifests of version 5

A manifest that says version 5 and lacks one of its lines, has a value out of range, or has only the lines of a lower version is refused with 65. `tests/world-params/limits.rs` gives such manifests to `run`, `compare`, `report`, `check` and `check-stream` and compares the whole directory before and after: no file is written, changed or removed.

## Planted errors

I planted 83 errors one at a time, in a copy that lacks the two new pins, and ran the world tests on each (`plants.py`, `plants-outcomes.txt`). 81 were caught in the first run, and 82 since commit `951cc900` (`plants-run-again.log`).

- **40, a share of 0 per 1,000 read as 1: missed at first.** In no test did an account draw a 0. The new test takes 3,000 accounts.
- **52, only a limit inside the range counts as an account's first: survives.** It cannot be noticed. The limit outside the range breaks W20 itself, at an earlier position, and only the first position is reported.

## Format and lint

The gate, `tools-27-dec/gate.sh`, has nine legs and none is a format or lint check. The repository has no settings for either. `cargo fmt --all --check` with the installed toolchain names 387 files of 449 on the base, so the other lane's 220 files were no wrong invocation: the code is not kept in rustfmt's default form, mostly because its lines are longer. I did not format anything. `cargo clippy` on `nc-gym-card` gives 107 lines on the base and 110 here; the three new ones are of sorts the tests already have. Its one error, in `src/proof/compare/payments/tests.rs:494`, is older.

## Text

I found no line that is wrong or that contradicts another, and changed no wording. Two places where I had to choose:
- **README, "Rules that do not exist yet".** It says which parts follow which version. I added a sentence for version 5 that names the generator, `check-stream`, `mutate` and the oracle. The pipeline is missing there and has to be added in the join.
- **WORLD-456, "in July 2028".** I read it as a CHECKPOINT timestamp from 1 July 00:00 up to and without 1 August 00:00.

## Files outside the world

- `gym/card-year/tests/proof-core/support.rs`: one literal has the new count `limits_beyond_range`.
- `gym/card-year/README.md`: the sentence above.

Nothing under `crates/` or `conformance/` was touched. I found no defect in existing behaviour, so `BREAKS.md` has no new entry.

## Not verified, and what waits for the join

- **The pipeline does not follow version 5 on this branch.** `card-year run` over `limits` ends with exit 1 here, because it approves 3,257 requests where 2,926 are required and dead-letters the 20 limits (`byhand.log`). I also built the merge of this head with `cc/v5-pipe` at `45d1614a` in scratch. Git merges the two without a conflict and it compiles. `run` and `compare --epochs all` pass there with exit 0 over `limits` and over the stream of PROOF-1263, equal to the oracle at all 367 epochs (`byhand-join.log`). I did not run the test leg on that merge. The summary that `run` prints there shows response 5 and state 4 as `?`, for example `?:411`; that text is outside this lane.
- ENGINE-RUN-144 waits for the join, as planned.
- The 17 ignored tests (long ones, release only, or run by hand) were not run. In a release build I ran the pins and no other test.
- `card-year` has no flag that makes a stream of version 5; the design asks for none.

## Two slips

- A search for seeds ran for 6 seconds without the machine lock, about 01:58 on 30 December. If a timing test of another lane failed then, this may be why.
- I moved the scratch copy of the waiting red run to another commit by mistake, and put it back before the run began. The log's first line names the commit.

## Requirement lines, markers and tests

The tests that cite each line. Paths are relative to `gym/card-year/`.

### New lines (405 to 464)

| Line | Marker | Tests that cite it |
|---|---|---|
| 405 | [x] | `tests/world-params/limits.rs`: `the_set_limits_is_the_small_world_of_a_year_that_the_design_describes` |
| 406 | [x] | `tests/world-params/limits.rs`: `rules_version_5_gives_the_default_settings_a_version_lacks_keeps_those_it_has_and_changes_nothing_else` |
| 407 | [x] | `tests/world-params/limits.rs`: `rules_version_5_changes_nothing_of_parameters_that_have_it` |
| 408 | [x] | `tests/world-params/limits.rs`: `a_lower_rules_version_removes_the_limit_settings_and_what_it_does_not_have_and_keeps_the_rest` |
| 409 | [x] | `tests/world-params/limits.rs`: `a_limit_setting_at_any_version_but_5_is_exit_64_names_the_setting_and_changes_nothing` |
| 410 | [x] | `tests/world-params/limits.rs`: `a_limit_setting_outside_its_range_is_exit_64_and_named_by_validate_and_generate_whatever_the_target_holds` |
| 411 | [x] | `tests/world-params/limits.rs`: `a_lowest_limit_above_the_highest_is_exit_64_and_named`, `the_ranges_of_the_limit_settings_come_after_the_term_and_their_joined_rule_last_but_for_the_slot_count` |
| 412 | [x] | `tests/world-params/limits.rs`: `limit_settings_on_the_edge_of_their_accepted_values_are_accepted_and_read_back` |
| 413 | [x] | `tests/world-params/pay.rs`: `rules_of_a_number_are_version_1_a_version_from_2_to_5_with_the_defaults_or_unknown_with_that_number` |
| 414 | [x] | `src/world/limit_tests.rs`: `a_version_five_world_is_the_world_told_a_second_time_event_by_event`, `who_is_given_a_limit_how_high_and_when_are_the_four_draws_of_the_accounts_own_stream_in_order`, `the_share_the_range_and_the_spread_change_only_what_their_own_draw_decides`, `a_share_of_0_gives_no_account_a_limit_and_one_of_1000_every_account_whatever_the_first_draw_is`, `more_accounts_and_other_settings_leave_the_limits_of_the_existing_accounts_as_they_were` |
| 415 | [x] | `src/world/limit_tests.rs`: `a_version_five_world_is_the_world_told_a_second_time_event_by_event`, `who_is_given_a_limit_how_high_and_when_are_the_four_draws_of_the_accounts_own_stream_in_order` |
| 416 | [x] | `src/world/limit_tests.rs`: `a_version_five_world_is_the_world_told_a_second_time_event_by_event`, `who_is_given_a_limit_how_high_and_when_are_the_four_draws_of_the_accounts_own_stream_in_order`, `a_limit_is_a_message_of_its_own_in_the_one_count_of_the_messages`; `tests/world-gen.rs`: `a_file_of_version_two_to_five_is_the_expected_stream_byte_for_byte_and_its_statements_are_asked_for_behind_their_tick` |
| 417 | [x] | `src/world/limit_tests.rs`: `a_version_five_world_is_the_world_told_a_second_time_event_by_event`, `a_limit_exactly_at_the_end_of_the_range_is_counted_as_beyond_and_not_written`; `tests/world-gen.rs`: `a_file_of_version_two_to_five_is_the_expected_stream_byte_for_byte_and_its_statements_are_asked_for_behind_their_tick`; `tests/world-params/limits.rs`: `a_generated_version_5_manifest_states_its_settings_and_counts_every_limit_once` |
| 418 | [x] | `src/world/limit_tests.rs`: `a_version_five_world_is_the_world_told_a_second_time_event_by_event`, `a_limit_stands_behind_every_other_message_of_its_instant_and_limits_of_one_instant_by_account` |
| 419 | [x] | `src/world/pay_tests.rs`: `the_rules_version_and_every_setting_of_versions_2_to_5_leave_each_purchase_attempt_as_it_was`; `tests/world-gen/limits.rs`: `before_its_first_limit_a_version_5_file_is_that_of_version_4_and_every_purchase_is_attempted_as_there` |
| 420 | [x] | `tests/world-gen/limits.rs`: `before_its_first_limit_a_version_5_file_is_that_of_version_4_and_every_purchase_is_attempted_as_there` |
| 421 | [x] | `tests/world-gen/limits.rs`: `with_a_limit_for_no_account_versions_4_and_5_give_one_file` |
| 423 | [x] | `tests/world-params/limits.rs`: `a_version_5_manifest_is_the_version_4_text_with_five_parameters_and_two_counts_more` |
| 424 | [x] | `tests/world-params/limits.rs`: `a_version_5_manifest_is_the_version_4_text_with_five_parameters_and_two_counts_more`, `a_generated_version_5_manifest_states_its_settings_and_counts_every_limit_once` |
| 425 | [x] | `tests/world-params/limits.rs`: `a_manifest_of_another_version_with_a_line_of_version_5_is_exit_65_whatever_its_value`, `every_command_over_a_generated_version_5_manifest_with_a_line_gone_or_out_of_range_exits_65_and_changes_no_file` |
| 426 | [x] | `tests/world-params/limits.rs`: `a_manifest_that_says_version_5_with_the_lines_of_a_lower_version_alone_is_exit_65`, `a_version_5_manifest_that_lacks_any_line_that_a_lower_version_does_not_have_is_exit_65`, `every_command_over_a_manifest_that_says_version_5_with_the_lines_of_a_lower_one_exits_65_and_changes_no_file`, `every_command_over_a_generated_version_5_manifest_with_a_line_gone_or_out_of_range_exits_65_and_changes_no_file` |
| 427 | [x] | `tests/world-params/limits.rs`: `a_version_5_manifest_with_a_setting_that_validate_refuses_or_none_at_all_is_exit_65`, `every_command_over_a_generated_version_5_manifest_with_a_line_gone_or_out_of_range_exits_65_and_changes_no_file` |
| 428 | [x] | `tests/world-params/limits.rs`: `the_parameter_lines_of_version_5_go_on_to_the_days_of_the_spread` |
| 429 | [x] | `tests/world-params/pay.rs`: `every_manifest_value_has_a_text_with_the_lines_of_its_version_and_with_none_of_another` |
| 430 | [x] | `tests/world-params/limits.rs`: `every_command_over_a_manifest_that_says_version_5_with_the_lines_of_a_lower_one_exits_65_and_changes_no_file` |
| 431 | [x] | `tests/world-params/limits.rs`: `a_manifest_that_says_version_5_with_the_lines_of_a_lower_version_alone_is_exit_65`, `a_version_5_manifest_that_lacks_any_line_that_a_lower_version_does_not_have_is_exit_65`, `a_manifest_of_another_version_with_a_line_of_version_5_is_exit_65_whatever_its_value`, `a_version_5_manifest_with_a_setting_that_validate_refuses_or_none_at_all_is_exit_65` |
| 432 | [x] | `tests/world-check/limits.rs`: `the_clean_hand_written_stream_with_limits_breaks_no_property`, `w3_is_reported_for_a_field_no_limit_has_every_payload_byte_included_and_for_a_category_above_6` |
| 433 | [x] | `tests/world-check/limits.rs`: `the_clean_hand_written_stream_with_limits_breaks_no_property`, `w9_is_reported_for_a_limit_that_shares_its_message` |
| 434 | [x] | `tests/world-check/limits.rs`: `w15_places_limits_after_every_other_message_and_before_the_end_by_domain_id`, `w15_places_a_limit_after_a_payment_of_its_instant` |
| 435 | [x] | `src/world/edited/tests.rs`: `file_counts_of_a_version_5_base_take_code_6_for_a_limit_whatever_its_crc_and_7_for_no_kind`; `src/world/mutate/tests/limits.rs`: `a_mutated_manifest_of_version_5_counts_the_limits_of_the_base_and_the_copies`; `tests/world-check/limits.rs`: `a_data_record_of_category_6_is_counted_as_a_limit_at_version_5_and_as_other_elsewhere`; `tests/world-params/limits.rs`: `a_limit_record_is_counted_in_its_own_line_and_in_the_total` |
| 436 | [x] | `tests/world-check/limits.rs`: `w11_w13_w14_and_w20_pass_over_a_record_of_no_known_kind_at_version_5` |
| 437 | [x] | `tests/world-check/limits.rs`: `w11_is_reported_for_a_limit_not_addressed_to_an_auth_slot_and_w20_does_not_judge_it` |
| 438 | [x] | `tests/world-check/limits.rs`: `the_clean_hand_written_stream_with_limits_breaks_no_property`, `w20_is_reported_for_a_limit_outside_the_range_of_the_manifest`, `w20_is_reported_for_a_second_limit_of_an_account_wherever_and_whatever_it_is`, `w20_is_reported_for_a_limit_before_its_accounts_opening_or_of_an_account_that_never_opens` |
| 439 | [x] | `tests/world-check.rs`: `check_bytes`; `tests/world-check/limits.rs`: `w20_is_not_reported_at_another_rules_version_than_5` |
| 440 | [x] | `src/world/edited/tests.rs`: `file_counts_of_a_version_5_base_take_code_6_for_a_limit_whatever_its_crc_and_7_for_no_kind` |
| 441 | [x] | `tests/world-gen/limits.rs`: `the_set_limits_has_the_digest_and_the_identity_held_for_this_generator_version` |
| 442 | [x] | `tests/world-mutate.rs`: `the_set_limits_with_every_mutation_of_version_5_once_has_the_digest_held_for_this_generator_version` |
| 443 | [x] | `src/world/mutate/tests/payments.rs`: `version_1_has_the_first_33_kinds_versions_2_and_3_the_first_45_version_4_46_version_5_all_53_and_no_other_version_any`; `tests/world-params/limits.rs`: `a_mutated_manifest_may_name_the_kinds_of_version_5_at_version_5_only` |
| 444 | [x] | `src/world/mutate/tests/limits.rs`: `a_limit_kind_over_a_base_of_a_lower_version_is_refused_with_64_after_base_and_target_were_judged` |
| 445 | [x] | `src/world/mutate/tests/limits.rs`: `kinds_that_choose_any_message_or_a_data_record_choose_limits_too`, `a_limit_addressed_to_a_wrong_slot_kind_goes_to_any_slot_but_an_auth_slot`; `tests/world-mutate.rs`: `each_kind_alone_breaks_on_the_set_limits_what_the_design_names` |
| 446 | [x] | `src/world/mutate/tests.rs`: `mutated`; `tests/world-mutate.rs`: `one_request_of_kinds_1_to_46_over_equal_streams_of_versions_4_and_5_gives_one_file_but_for_unknown_kind` |
| 447 | [x] | `src/world/edited/tests.rs`: `an_edited_manifest_of_a_version_2_to_5_base_copies_every_count_of_the_world_and_the_parameters`, `an_edited_manifest_of_a_version_2_to_5_base_is_written_beside_the_stream_and_read_again`; `src/world/mutate/tests/limits.rs`: `a_mutated_manifest_of_version_5_counts_the_limits_of_the_base_and_the_copies`; `src/world/mutate/tests/payments.rs`: `mutate_accepts_a_base_of_rules_version_2_to_5_and_writes_its_stream_and_manifest`; `tests/world-mutate.rs`: `every_kind_once_breaks_on_a_version_5_stream_what_the_design_names_and_draws_every_reason` |
| 448 | [x] | `src/world/mutate/tests/limits.rs`: `limit_repeated_inserts_a_copy_directly_after_the_next_tick` |
| 449 | [x] | `src/world/mutate/tests/limits.rs`: `limit_changed_inserts_a_copy_with_any_other_amount_directly_after_the_next_tick`, `limit_changed_steps_over_the_limits_own_amount` |
| 450 | [x] | `src/world/mutate/tests/limits.rs`: `limit_out_of_range_gives_the_limit_one_of_five_amounts_that_no_limit_can_have` |
| 451 | [x] | `src/world/mutate/tests/limits.rs`: `limit_bad_timestamp_gives_the_limit_one_of_four_times_outside_the_range` |
| 452 | [x] | `src/world/mutate/tests/limits.rs`: `limit_payload_nonzero_sets_one_payload_byte_to_1` |
| 453 | [x] | `src/world/mutate/tests/limits.rs`: `limit_before_opening_moves_the_limit_unchanged_to_directly_before_its_accounts_opening` |
| 454 | [x] | `src/world/mutate/tests/limits.rs`: `request_repeated_after_limit_copies_the_accounts_last_request_before_the_limit_behind_the_next_tick_after_it`, `a_limit_kind_touches_its_limit_and_two_of_them_the_opening_or_the_request_as_well`; `tests/world-mutate.rs`: `a_request_from_before_a_limit_that_is_repeated_after_it_is_counted_for_one_of_three_accounts_at_least` |
| 455 | [x] | `src/world/mutate/tests/limits.rs`: `limit_repeated_inserts_a_copy_directly_after_the_next_tick`, `limit_changed_inserts_a_copy_with_any_other_amount_directly_after_the_next_tick`, `limit_out_of_range_gives_the_limit_one_of_five_amounts_that_no_limit_can_have`, `limit_bad_timestamp_gives_the_limit_one_of_four_times_outside_the_range`, `limit_payload_nonzero_sets_one_payload_byte_to_1`, `limit_before_opening_moves_the_limit_unchanged_to_directly_before_its_accounts_opening`, `request_repeated_after_limit_copies_the_accounts_last_request_before_the_limit_behind_the_next_tick_after_it`, `a_limit_kind_touches_its_limit_and_two_of_them_the_opening_or_the_request_as_well` |
| 456 | [x] | `tests/world-gen/limits.rs`: `the_set_limits_holds_a_checkpoint_of_july_before_every_limit_with_holds_of_both_ends_and_a_late_fee` |
| 457 | [x] | `tests/world-gen/limits.rs`: `the_set_limits_holds_a_request_refused_at_its_limit_that_version_4_approves` |
| 458 | [x] | `tests/world-gen/limits.rs`: `the_set_limits_holds_an_account_refused_at_its_limit_and_approved_after_a_later_close` |
| 459 | [x] | `tests/world-gen/limits.rs`: `the_set_limits_holds_the_last_request_within_the_limit_approved_and_a_later_one_of_its_cycle_refused` |
| 460 | [x] | `tests/world-gen/limits.rs`: `the_set_limits_holds_an_account_limited_in_mid_cycle_whose_requests_before_the_limit_do_not_count` |
| 461 | [x] | `tests/world-gen/limits.rs`: `the_set_limits_holds_an_account_without_a_limit_that_is_approved_more_often_than_some_limit_allows` |
| 462 | [x] | `tests/world-gen/limits.rs`: `the_set_limits_holds_a_cycle_with_a_refusal_for_funds_and_one_at_the_limit` |
| 463 | [x] | `tests/world-mutate.rs`: `a_limit_repeated_or_changed_leaves_every_table_and_the_egress_as_they_were_and_no_dead_letter` |
| 464 | [x] | `tests/world-mutate.rs`: `a_damaged_limit_is_the_one_dead_letter_and_its_account_has_no_limit` |

### Part A1: lines that name version 5 and did not hold at it

Each stays `[x]`: it is true at 5, and at least one of its tests runs at 5. The exception is 282: the test that cites it runs at version 2 only. At version 5 the same count is checked by `a_stream_that_breaks_every_property_of_its_version_is_reported_with_all_of_them`, which caught planted error 60.

| Line | Marker | Tests that cite it |
|---|---|---|
| 303 | [x] | `tests/world-params/fees.rs`: `each_group_of_settings_belongs_to_the_version_that_brings_it_and_to_every_later_known_one`; `tests/world-params/pay.rs`: `every_manifest_value_has_a_text_with_the_lines_of_its_version_and_with_none_of_another` |
| 273 | [x] | `tests/world-params/fees.rs`: `a_version_3_manifest_is_the_version_2_text_with_the_two_amounts_after_the_last_payment_setting`, `the_parameter_lines_of_version_3_go_on_to_the_repeat_amount`; `tests/world-params/holds.rs`: `a_version_4_manifest_is_the_version_3_text_with_two_parameters_and_one_count_more`, `the_parameter_lines_of_version_4_go_on_to_the_share_never_cleared`; `tests/world-params/limits.rs`: `a_version_5_manifest_is_the_version_4_text_with_five_parameters_and_two_counts_more`; `tests/world-params/pay.rs`: `a_version_2_manifest_is_the_version_1_text_with_ten_further_lines_at_three_places`, `the_parameter_lines_end_with_the_payment_settings_at_version_2_and_without_them_at_version_1_and_an_unknown_one` |
| 276 | [x] | `tests/world-params/fees.rs`: `a_version_3_manifest_is_the_version_2_text_with_the_two_amounts_after_the_last_payment_setting`; `tests/world-params/holds.rs`: `a_version_4_manifest_is_the_version_3_text_with_two_parameters_and_one_count_more`; `tests/world-params/limits.rs`: `a_version_5_manifest_is_the_version_4_text_with_five_parameters_and_two_counts_more`; `tests/world-params/pay.rs`: `a_version_2_manifest_is_the_version_1_text_with_ten_further_lines_at_three_places`, `a_payment_record_is_counted_in_its_own_line_and_in_the_total`, `a_generated_manifest_of_version_2_to_5_counts_the_payments_written_and_those_beyond_the_range` |
| 279 | [x] | `tests/world-params/fees.rs`: `a_manifest_that_says_version_3_with_the_lines_of_version_1_or_2_alone_is_exit_65`, `a_version_3_manifest_that_lacks_any_line_that_version_1_does_not_have_is_exit_65`; `tests/world-params/holds.rs`: `a_manifest_that_says_version_4_with_the_lines_of_a_lower_version_alone_is_exit_65`, `a_version_4_manifest_that_lacks_any_line_that_a_lower_version_does_not_have_is_exit_65`; `tests/world-params/limits.rs`: `a_manifest_that_says_version_5_with_the_lines_of_a_lower_version_alone_is_exit_65`, `a_version_5_manifest_that_lacks_any_line_that_a_lower_version_does_not_have_is_exit_65`; `tests/world-params/pay.rs`: `a_version_2_manifest_that_lacks_a_line_of_version_2_is_exit_65` |
| 345 | [x] | `tests/world-params/fees.rs`: `an_amount_above_65535_is_exit_64_and_named_by_validate_and_generate_whatever_the_target_holds` |
| 346 | [x] | `tests/world-params/fees.rs`: `any_two_amounts_of_0_to_65535_are_accepted_and_read_back_whichever_is_the_larger` |
| 358 | [x] | `tests/world-params/fees.rs`: `a_version_3_manifest_is_the_version_2_text_with_the_two_amounts_after_the_last_payment_setting`, `the_parameter_lines_of_version_3_go_on_to_the_repeat_amount`; `tests/world-params/limits.rs`: `a_version_5_manifest_is_the_version_4_text_with_five_parameters_and_two_counts_more` |
| 360 | [x] | `tests/world-params/fees.rs`: `a_manifest_that_says_version_3_with_the_lines_of_version_1_or_2_alone_is_exit_65`, `a_version_3_manifest_that_lacks_any_line_that_version_1_does_not_have_is_exit_65`; `tests/world-params/holds.rs`: `a_manifest_that_says_version_4_with_the_lines_of_a_lower_version_alone_is_exit_65`, `a_version_4_manifest_that_lacks_any_line_that_a_lower_version_does_not_have_is_exit_65`; `tests/world-params/limits.rs`: `a_manifest_that_says_version_5_with_the_lines_of_a_lower_version_alone_is_exit_65`, `a_version_5_manifest_that_lacks_any_line_that_a_lower_version_does_not_have_is_exit_65` |
| 361 | [x] | `tests/world-params/fees.rs`: `a_version_3_manifest_with_an_amount_above_65535_or_none_at_all_is_exit_65`; `tests/world-params/holds.rs`: `a_version_4_manifest_with_a_setting_that_validate_refuses_or_none_at_all_is_exit_65`; `tests/world-params/limits.rs`: `a_version_5_manifest_with_a_setting_that_validate_refuses_or_none_at_all_is_exit_65` |
| 375 | [x] | `tests/world-params/holds.rs`: `a_hold_setting_outside_its_range_is_exit_64_and_named_by_validate_and_generate_whatever_the_target_holds` |
| 376 | [x] | `tests/world-params/holds.rs`: `a_term_shorter_than_the_longest_clearing_lag_is_exit_64_and_named` |
| 377 | [x] | `tests/world-params/holds.rs`: `hold_settings_on_the_edge_of_their_accepted_values_are_accepted_and_read_back` |
| 381 | [x] | `tests/world-params/holds.rs`: `a_version_4_manifest_is_the_version_3_text_with_two_parameters_and_one_count_more`, `the_parameter_lines_of_version_4_go_on_to_the_share_never_cleared`; `tests/world-params/limits.rs`: `a_version_5_manifest_is_the_version_4_text_with_five_parameters_and_two_counts_more` |
| 382 | [x] | `tests/world-params/holds.rs`: `a_version_4_manifest_is_the_version_3_text_with_two_parameters_and_one_count_more`, `a_generated_version_4_manifest_states_its_settings_and_counts_every_approval_once`; `tests/world-params/limits.rs`: `a_version_5_manifest_is_the_version_4_text_with_five_parameters_and_two_counts_more`, `a_generated_version_5_manifest_states_its_settings_and_counts_every_limit_once` |
| 384 | [x] | `tests/world-params/holds.rs`: `a_manifest_that_says_version_4_with_the_lines_of_a_lower_version_alone_is_exit_65`, `a_version_4_manifest_that_lacks_any_line_that_a_lower_version_does_not_have_is_exit_65`, `every_command_over_a_manifest_that_says_version_4_with_the_lines_of_a_lower_one_exits_65_and_changes_no_file`, `every_command_over_a_generated_version_4_manifest_with_one_of_its_lines_gone_exits_65_and_changes_no_file`; `tests/world-params/limits.rs`: `a_manifest_that_says_version_5_with_the_lines_of_a_lower_version_alone_is_exit_65`, `a_version_5_manifest_that_lacks_any_line_that_a_lower_version_does_not_have_is_exit_65` |
| 385 | [x] | `tests/world-params/holds.rs`: `a_version_4_manifest_with_a_setting_that_validate_refuses_or_none_at_all_is_exit_65`; `tests/world-params/limits.rs`: `a_version_5_manifest_with_a_setting_that_validate_refuses_or_none_at_all_is_exit_65` |
| 386 | [x] | `src/world/pay_tests.rs`: `a_version_four_world_leaves_out_the_clearings_its_own_draw_names_and_counts_them_apart`; `tests/world-gen/expiry.rs`: `the_set_expiry_has_the_digest_and_the_identity_held_for_this_generator_version`; `tests/world-params/holds.rs`: `a_generated_version_4_manifest_states_its_settings_and_counts_every_approval_once`; `tests/world-params/limits.rs`: `a_generated_version_5_manifest_states_its_settings_and_counts_every_limit_once` |
| 349 | [x] | `src/world/model_tests.rs`: `the_generators_oracle_charges_the_late_fee_amounts_of_a_world_of_version_three_to_five_and_none_below_it`; `tests/world-gen/fees.rs`: `generate_gives_its_oracle_the_rules_version_and_the_late_fee_amounts`; `tests/world-gen/limits.rs`: `the_set_limits_has_the_digest_and_the_identity_held_for_this_generator_version` |
| 378 | [x] | `src/world/limit_tests.rs`: `a_version_five_world_is_the_world_told_a_second_time_event_by_event`; `src/world/pay_tests.rs`: `a_version_four_world_leaves_out_the_clearings_its_own_draw_names_and_counts_them_apart`, `a_purchase_of_a_burst_that_runs_past_midnight_is_never_cleared_by_the_draw_of_its_key_day` |
| 379 | [x] | `src/world/limit_tests.rs`: `a_version_five_world_is_the_world_told_a_second_time_event_by_event`; `src/world/pay_tests.rs`: `a_version_four_world_leaves_out_the_clearings_its_own_draw_names_and_counts_them_apart`; `tests/world-params/holds.rs`: `a_generated_version_4_manifest_states_its_settings_and_counts_every_approval_once` |
| 387 | [x] | `src/world/model_tests.rs`: `the_generators_oracle_ends_a_hold_after_the_term_of_a_world_of_version_four_or_five`; `tests/world-gen/expiry.rs`: `generate_gives_its_oracle_the_term_of_its_parameters`; `tests/world-gen/limits.rs`: `the_set_limits_has_the_digest_and_the_identity_held_for_this_generator_version` |
| 085 | [x] | `src/world/files/tests.rs`: `a_target_with_another_manifest_is_exit_64_and_named_even_when_its_stream_is_missing`; `tests/world-params.rs`: `generate_refuses_a_target_that_holds_anything_but_the_requested_stream_and_changes_no_file`; `tests/world-params/pay.rs`: `generate_refuses_a_target_of_another_rules_version_or_other_settings_of_its_version_with_exit_64` |
| 088 | [x] | `src/world/files/tests.rs`: `a_target_with_the_requested_stream_is_done_without_a_look_at_its_counts_or_slot_plan`; `tests/world-params.rs`: `generate_again_succeeds_and_changes_nothing_even_when_the_manifests_counts_are_wrong`; `tests/world-params/pay.rs`: `generate_keeps_a_finished_stream_of_the_requested_rules_version_be_it_1_2_3_4_or_5` |
| 091 | [x] | `tests/world-params.rs`: `the_default_worlds_manifest_is_written_as_the_design_prints_it`, `a_derived_manifest_continues_with_its_further_lines_and_is_read_back`; `tests/world-params/fees.rs`: `a_version_3_manifest_is_the_version_2_text_with_the_two_amounts_after_the_last_payment_setting`; `tests/world-params/holds.rs`: `a_version_4_manifest_is_the_version_3_text_with_two_parameters_and_one_count_more`; `tests/world-params/limits.rs`: `a_version_5_manifest_is_the_version_4_text_with_five_parameters_and_two_counts_more`; `tests/world-params/pay.rs`: `a_version_2_manifest_is_the_version_1_text_with_ten_further_lines_at_three_places`, `a_manifest_of_version_2_to_5_and_of_every_kind_is_read_to_its_values_and_identified_by_the_hash_of_its_text` |
| 281 | [x] | `tests/world-check/payments.rs`: `w11_is_reported_for_a_payment_whose_slots_are_not_the_ledger_and_auth_slots_of_one_account` |
| 282 | [x] | `tests/world-check/payments.rs`: `w16_is_reported_when_payments_is_not_the_number_of_payment_legs` |
| 283 | [x] | `tests/world-check/payments.rs`: `w17_is_reported_for_a_payment_number_that_does_not_follow_in_its_account`, `w17_counts_every_leg_that_names_the_account_whatever_its_address_and_message`, `w17_does_not_start_again_at_0_when_the_numbers_are_used_up` |
| 284 | [x] | `tests/world-check/payments.rs`: `w18_is_reported_for_a_payment_before_its_accounts_opening`, `w18_is_reported_for_a_payment_of_an_account_that_never_opens`, `w18_goes_by_the_cycle_day_of_the_accounts_first_opening` |
| 285 | [x] | `tests/world-check/payments.rs`: `w18_is_reported_for_a_payment_before_the_tick_that_ends_the_first_closing_day`, `w18_is_reported_for_a_payment_of_an_account_without_a_closing_day_in_the_range`, `w18_finds_the_tick_by_its_number_in_the_file_and_not_by_its_stamp`, `w18_goes_by_the_cycle_day_of_the_accounts_first_opening`, `w18_leaves_a_cycle_day_outside_1_to_28_to_w13`, `w18_goes_by_the_first_of_several_closing_days_in_the_range` |
| 388 | [x] | `src/world/mutate/tests/holds.rs`: `clearing_after_expiry_breaks_what_the_design_names_and_nothing_else`; `tests/world-check/holds.rs`: `w19_is_reported_for_a_clearing_behind_the_tick_that_ends_its_term_and_not_before_it`, `w19_follows_the_term_of_the_manifest`, `w19_goes_by_the_number_of_the_ticks_and_not_by_a_stamp`, `w19_counts_the_term_from_the_nearest_earlier_request`, `w19_is_reported_at_the_first_late_clearing_also_when_an_earlier_one_was_in_time`, `w19_is_reported_beside_w14_for_a_late_clearing_that_does_not_match_its_request`, `a_term_that_ends_with_the_range_is_judged_and_one_that_ends_after_it_is_not` |
| 109 | [x] | `tests/world-check.rs`: `a_stream_that_breaks_all_sixteen_properties_is_reported_with_all_sixteen`; `tests/world-check/payments.rs`: `a_stream_that_breaks_every_property_of_its_version_is_reported_with_all_of_them` |
| 150 | [x] | `src/world/mutate/tests.rs`: `a_mutated_manifest_keeps_versions_parameters_slot_plan_and_world_counts_of_its_base`; `src/world/mutate/tests/payments.rs`: `a_mutated_version_2_3_or_4_manifest_copies_every_count_of_the_world_and_counts_the_records_anew`, `mutate_accepts_a_base_of_rules_version_2_to_5_and_writes_its_stream_and_manifest` |
| 194 | [x] | `src/world/edited/tests.rs`: `an_edited_manifest_is_the_bases_with_the_files_length_and_hash_and_three_further_lines`, `file_counts_take_every_complete_record_by_status_then_by_category_whatever_its_crc`, `file_counts_of_a_version_2_3_or_4_base_take_code_5_for_a_payment_and_6_for_no_kind`, `an_edited_manifest_of_a_version_2_to_5_base_copies_every_count_of_the_world_and_the_parameters`, `an_edited_manifest_of_a_version_2_to_5_base_is_written_beside_the_stream_and_read_again` |
| 289 | [x] | `src/world/mutate/tests/payments.rs`: `kinds_that_choose_any_message_or_a_data_record_choose_payments_too`, `an_unknown_kind_is_0_or_65535_or_6_at_versions_2_to_4_and_7_at_version_5_and_never_the_code_of_a_known_kind`, `a_payment_addressed_to_a_wrong_slot_kind_goes_to_any_slot_but_a_ledger_slot`; `tests/world-mutate.rs`: `each_kind_alone_breaks_on_the_generated_payments_what_the_design_names`, `each_kind_alone_breaks_on_the_set_expiry_what_the_design_names`, `each_kind_alone_breaks_on_the_set_limits_what_the_design_names` |
| 364 | [x] | `src/world/edited/tests.rs`: `an_edited_manifest_of_a_version_2_to_5_base_copies_every_count_of_the_world_and_the_parameters`, `an_edited_manifest_of_a_version_2_to_5_base_is_written_beside_the_stream_and_read_again`; `src/world/mutate/tests/payments.rs`: `mutate_accepts_a_base_of_rules_version_2_to_5_and_writes_its_stream_and_manifest`; `tests/world-mutate.rs`: `every_kind_once_breaks_on_a_version_3_stream_what_the_design_names_and_draws_every_reason` |
| 394 | [x] | `src/world/edited/tests.rs`: `an_edited_manifest_of_a_version_2_to_5_base_copies_every_count_of_the_world_and_the_parameters`, `an_edited_manifest_of_a_version_2_to_5_base_is_written_beside_the_stream_and_read_again`; `src/world/mutate/tests/payments.rs`: `a_mutated_version_2_3_or_4_manifest_copies_every_count_of_the_world_and_counts_the_records_anew`, `mutate_accepts_a_base_of_rules_version_2_to_5_and_writes_its_stream_and_manifest`; `tests/world-mutate.rs`: `every_kind_once_breaks_on_a_version_4_stream_what_the_design_names_and_draws_every_reason` |
| 164 | [x] | `src/world/mutate/tests.rs`: `unknown_kind_sets_a_category_code_the_rules_do_not_define`; `src/world/mutate/tests/limits.rs`: `kinds_that_choose_any_message_or_a_data_record_choose_limits_too`; `src/world/mutate/tests/payments.rs`: `an_unknown_kind_is_0_or_65535_or_6_at_versions_2_to_4_and_7_at_version_5_and_never_the_code_of_a_known_kind`; `tests/world-mutate.rs`: `one_request_of_kinds_1_to_46_over_equal_streams_of_versions_4_and_5_gives_one_file_but_for_unknown_kind` |

### Part A2: refusals that covered 5 and no longer do

Their tests now take 6 as the unknown version.

| Line | Marker | Tests that cite it |
|---|---|---|
| 243 | [x] | `tests/world-params/pay.rs`: `any_other_rules_version_is_exit_64_and_changes_nothing` |
| 244 | [x] | `tests/world-params/fees.rs`: `at_version_3_every_payment_setting_and_both_amounts_can_be_set_each_alone`; `tests/world-params/holds.rs`: `at_version_4_every_setting_of_every_version_can_be_set_each_alone`; `tests/world-params/limits.rs`: `at_version_5_every_setting_of_every_version_can_be_set_each_alone`; `tests/world-params/pay.rs`: `a_payment_setting_at_any_version_but_2_to_5_is_exit_64_names_the_setting_and_changes_nothing` |
| 278 | [x] | `tests/world-params/pay.rs`: `a_manifest_of_another_version_with_any_line_of_version_2_is_exit_65` |
| 280 | [x] | `tests/world-params/pay.rs`: `a_manifest_of_an_unknown_rules_version_with_the_lines_of_version_1_is_read_and_keeps_its_number` |
| 286 | [x] | `tests/world-check/payments.rs`: `w17_and_w18_are_reported_at_versions_2_to_5_only` |
| 287 | [x] | `src/world/mutate/tests/payments.rs`: `version_1_has_the_first_33_kinds_versions_2_and_3_the_first_45_version_4_46_version_5_all_53_and_no_other_version_any` |
| 304 | [x] | `tests/world-params/pay.rs`: `rules_of_a_number_are_version_1_a_version_from_2_to_5_with_the_defaults_or_unknown_with_that_number` |
| 305 | [x] | `tests/world-params/pay.rs`: `parameters_of_an_unknown_rules_version_are_refused_by_validate_and_generate_with_exit_64` |
| 312 | [x] | `tests/world-check/holds.rs`: `w19_is_not_reported_at_another_rules_version_than_4_and_5`; `tests/world-check/payments.rs`: `a_payment_is_a_record_of_no_known_kind_at_every_version_but_2_to_5`, `a_stream_of_an_unknown_rules_version_is_judged_as_one_of_version_1` |
| 313 | [x] | `tests/world-params/fees.rs`: `a_version_3_manifest_with_an_amount_above_65535_or_none_at_all_is_exit_65`; `tests/world-params/holds.rs`: `a_version_4_manifest_with_a_setting_that_validate_refuses_or_none_at_all_is_exit_65`; `tests/world-params/pay.rs`: `the_reader_refuses_under_an_unknown_rules_version_what_validate_refuses_under_a_known_one`, `a_manifest_of_version_2_to_5_with_a_parameter_outside_its_accepted_values_is_exit_65` |
| 325 | [x] | `tests/world-params.rs`: `a_manifest_of_any_kind_and_version_with_any_one_bit_inverted_is_exit_65` |
| 344 | [x] | `tests/world-params/fees.rs`: `a_late_fee_amount_at_any_version_but_3_4_and_5_is_exit_64_names_the_amount_and_changes_nothing`; `tests/world-params/holds.rs`: `at_version_4_every_setting_of_every_version_can_be_set_each_alone`; `tests/world-params/limits.rs`: `at_version_5_every_setting_of_every_version_can_be_set_each_alone` |
| 359 | [x] | `tests/world-params/fees.rs`: `a_manifest_of_another_version_with_a_line_of_an_amount_is_exit_65_whatever_its_value` |
| 374 | [x] | `tests/world-params/holds.rs`: `a_hold_setting_at_any_version_but_4_and_5_is_exit_64_names_the_setting_and_changes_nothing`; `tests/world-params/limits.rs`: `at_version_5_every_setting_of_every_version_can_be_set_each_alone` |
| 383 | [x] | `tests/world-params/holds.rs`: `a_manifest_of_another_version_with_a_line_of_version_4_is_exit_65_whatever_its_value`, `every_command_over_a_generated_version_4_manifest_with_one_of_its_lines_gone_exits_65_and_changes_no_file` |
| 389 | [x] | `src/world/mutate/tests/holds.rs`: `clearing_after_expiry_breaks_what_the_design_names_and_nothing_else`; `tests/world-check/holds.rs`: `a_term_that_ends_with_the_range_is_judged_and_one_that_ends_after_it_is_not`, `w19_is_not_reported_for_a_clearing_that_names_no_earlier_request_or_one_that_no_tick_follows`, `w19_is_not_reported_at_another_rules_version_than_4_and_5` |
| 132 | [x] | `src/world/mutate/tests.rs`: `a_base_that_is_not_an_intact_well_formed_stream_of_this_program_is_refused_with_65`; `src/world/mutate/tests/limits.rs`: `a_version_5_base_with_a_limit_of_no_account_or_without_an_opening_is_refused_with_65`; `src/world/mutate/tests/payments.rs`: `a_base_of_a_rules_version_other_than_1_to_5_is_refused_with_65`, `mutate_accepts_a_base_of_rules_version_2_to_5_and_writes_its_stream_and_manifest` |
