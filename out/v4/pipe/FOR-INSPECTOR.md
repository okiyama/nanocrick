# For the inspector of the pipeline lane, rules version 4

Branch `cc/v4-pipe`, worktree `/home/julian/Projects/nanocrick-v4-pipe`, base `4f817f79`, head `e15b8f15`. Commits: `aed9e190` (run constants, layouts), `0b1bab7d` (settlement, tests, markers), `738058c3` (one line rewritten, see *Mutants*), `e15b8f15` (the unknown version of the proof tests is 5).

## Claims to check

1. **The rule.** `Step::end_holds` and the `EXPIRED` case of `post` in `gym/card-year/src/settle/settlement.rs` do what `approval-life-design.md` §5 says, and nothing else in `src/settle` differs between versions 3 and 4.
2. **The place in the step.** `end_holds` runs per account, after its confirm and post rules and before its payments; only when the step closes a day.
3. **The skip.** `!is_due(&approval)` is the one thing that keeps a missed clearing from being turned into a late one. It can be seen in a release build alone (ENGINE-SETTLE-087): with debug assertions the handler panics before it writes. Run `cargo test --release -p nc-gym-card --test settle`.
4. **The numbers.** The 33 examples L1 to L32 and X1 in `gym/card-year/tests/settle/expiry.rs` hold every value that `approval-life-examples.md` states. They were copied by a script from the text's tables. Compare a few by hand; L12, L28, L30 and L31 have the most to get wrong. X2 is in `tests/wire.rs`.
5. **The restarts.** Each example runs with one and with three stages, and is stopped and resumed at the first and at the last CHECKPOINT at which each hold stands. L26 names its stop itself. Examples without a CHECKPOINT between an approval and its end have no restart.
6. **The order of the refusals.** `HOLD_DAYS` comes after `LATE_FEE_REPEAT` and before `RUN_TAG`, and is judged from version 4 on alone.
7. **Version 3 is untouched.** `Run::tick` of `tests/settle.rs` repeats each version 3 step at version 4 with 3,660 days and requires the same table.
8. **Markers.** Lines that say what every table at a barrier holds (LIFE-027 to 033) are marked on the pipeline's tables, checked by `assert_invariants` in `tests/settle/expiry.rs`. The checker program does not evaluate them (LIFE-034 to 036 are open).

## Red before the code

Logs in `/home/julian/Projects/nanocrick-v4-pipe/target/lane/`; copies beside this file.

- `red1-wire.log`: 14 of 88 wire tests red, with the fields and names there and version 4 not accepted.
- `red2.log`: version 4 accepted, settlement as at version 3. 38 of 202 settlement tests red (36 in `expiry.rs`, 2 in `index.rs`) and 1 of 6 allocation tests.

Green from the start, so never seen red for the missing code:

- tests that say that something does not happen or stays as it is: L4, L6, L9, L14, L15, L21, L29; TICK-033, TICK-034, LIFE-019 and LIFE-025 on tables; a clearing that waits at the expiring step; the late fee at version 4;
- SETTLE-087 in a debug build, where the panic was there before;
- all of `tests/ops/expiry.rs` (OPS-055), because the operators needed no change.

The plants below are what shows that these tests can fail.

Two tests were changed after the code existed: the floor of a count in `on_random_tables_a_step_of_version_4_…` (500 expiries were seen only with 2,400 cases, not with 1,500) and in `over_wild_streams_…` (one of six streams has no hold that lives a day, so the count is over the six). No expected value was changed.

## Plants

Each defect was built into the tests' binaries and run (`target/lane/plants.py`, logs `plants-part1.log`, `plants2.log`, `plants3.log`). `rel` is a release build. The number is that of failed tests; at most three are named.

| Plant | Red | Tests |
|---|---|---|
| rel due-ones-expire-too | 1 | a_due_approval_that_nobody_noted_is_neither_settled_nor_expired_by_a_step_t |
| rel expiry-before-post | 8 | a_clearing_that_waits_at_the_expiring_step_is_posted_first_and_leaves_no_ho, a_due_approval_that_nobody_noted_is_neither_settled_nor_expired_by_a_step_t, l4_a_clearing_in_the_window_that_ends_with_the_expiring_step_is_in_time |
| rel last-approval-left-out | 4 | a_step_that_closes_a_day_ends_holds_that_no_record_and_no_visit_named, one_step_ends_every_hold_that_is_past_its_term_and_leaves_the_younger_ones_, only_a_step_that_closes_a_day_ends_a_hold_however_old_it_is |
| dev age-from-the-request | 12 | a_clearing_of_an_expired_approval_is_posted_in_full_and_marked_by_the_appro, a_hold_confirmed_after_the_step_by_its_own_second_neither_panics_nor_ends, a_hold_ends_at_the_first_closed_day_at_which_its_age_in_seconds_is_the_term |
| dev declined-expires | 6 | l11_the_first_request_after_the_expiry_finds_the_released_credit, l14_a_declined_request_does_not_expire, l27_a_late_clearing_above_the_credit_limit_is_posted_in_full |
| dev due-ones-expire-too | 0 |  |
| dev end-of-the-closed-day | 6 | a_hold_ends_at_the_first_closed_day_at_which_its_age_in_seconds_is_the_term, l10_an_expiry_carries_the_second_of_the_late_step_that_found_it, l31_a_step_at_noon_that_closes_a_day_ends_every_hold_whose_term_is_over_by_ |
| dev every-tick | 22 | a_clearing_of_an_expired_approval_is_posted_in_full_and_marked_by_the_appro, a_step_that_closes_a_day_ends_holds_that_no_record_and_no_visit_named, l13_the_term_runs_from_the_step_that_confirms_a_late_record_leg |
| dev expiry-after-open-to-buy | 27 | a_hold_ends_at_the_first_closed_day_at_which_its_age_in_seconds_is_the_term, an_approval_does_not_expire_in_the_step_that_confirms_it_however_many_days_, l11_the_first_request_after_the_expiry_finds_the_released_credit |
| dev expiry-before-post | 7 | a_clearing_that_waits_at_the_expiring_step_is_posted_first_and_leaves_no_ho, l4_a_clearing_in_the_window_that_ends_with_the_expiring_step_is_in_time, l6_the_second_of_two_clearings_around_the_expiry_has_no_effect |
| dev flag-at-expiry | 33 | a_hold_ends_at_the_first_closed_day_at_which_its_age_in_seconds_is_the_term, an_approval_does_not_expire_in_the_step_that_confirms_it_however_many_days_, l10_an_expiry_carries_the_second_of_the_late_step_that_found_it |
| dev last-approval-left-out | 4 | a_step_that_closes_a_day_ends_holds_that_no_record_and_no_visit_named, one_step_ends_every_hold_that_is_past_its_term_and_leaves_the_younger_ones_, only_a_step_that_closes_a_day_ends_a_hold_however_old_it_is |
| dev late-mark-at-version-3 | 2 | at_version_2_the_bytes_of_version_3_are_neither_read_nor_written, on_random_tables_version_3_adds_the_late_fee_to_the_step_of_version_2_and_w |
| dev late-post-clears | 11 | a_clearing_of_an_expired_approval_is_posted_in_full_and_marked_by_the_appro, l12_a_late_clearing_takes_the_open_to_buy_below_zero_when_the_credit_was_sp, l17_a_late_clearing_is_a_purchase_of_the_cycle_in_which_it_is_posted |
| dev late-post-old-second | 9 | a_clearing_of_an_expired_approval_is_posted_in_full_and_marked_by_the_appro, l12_a_late_clearing_takes_the_open_to_buy_below_zero_when_the_credit_was_sp, l17_a_late_clearing_is_a_purchase_of_the_cycle_in_which_it_is_posted |
| dev late-post-one-flag | 5 | a_clearing_of_an_expired_approval_is_posted_in_full_and_marked_by_the_appro, l27_a_late_clearing_above_the_credit_limit_is_posted_in_full, l7_a_late_clearing_above_the_approved_amount_has_both_marks |
| dev late-post-over-at-equal | 7 | a_clearing_of_an_expired_approval_is_posted_in_full_and_marked_by_the_appro, l12_a_late_clearing_takes_the_open_to_buy_below_zero_when_the_credit_was_sp, l17_a_late_clearing_is_a_purchase_of_the_cycle_in_which_it_is_posted |
| dev late-post-refused | 14 | a_clearing_of_an_expired_approval_is_posted_in_full_and_marked_by_the_appro, l12_a_late_clearing_takes_the_open_to_buy_below_zero_when_the_credit_was_sp, l17_a_late_clearing_is_a_purchase_of_the_cycle_in_which_it_is_posted |
| dev late-post-takes-holds | 11 | a_clearing_of_an_expired_approval_is_posted_in_full_and_marked_by_the_appro, l12_a_late_clearing_takes_the_open_to_buy_below_zero_when_the_credit_was_sp, l17_a_late_clearing_is_a_purchase_of_the_cycle_in_which_it_is_posted |
| dev layout-of-3-lost-at-4 | 3 | a_field_is_found_by_name_read_with_its_sign_and_written_at_its_width, a_byte_of_a_slot_is_named_by_its_field_or_as_reserved, the_reserved_bytes_of_ledger_and_statement_are_those_of_the_rules_version |
| dev ledger-keeps-hold | 31 | a_hold_ends_at_the_first_closed_day_at_which_its_age_in_seconds_is_the_term, an_approval_does_not_expire_in_the_step_that_confirms_it_however_many_days_, l10_an_expiry_carries_the_second_of_the_late_step_that_found_it |
| dev look-only-in-the-window | 37 | a_step_that_closes_a_day_ends_holds_that_no_record_and_no_visit_named, a_hold_ends_at_the_first_closed_day_at_which_its_age_in_seconds_is_the_term, an_approval_does_not_expire_in_the_step_that_confirms_it_however_many_days_ |
| dev no-expiry-in-a-first-step | 10 | a_hold_ends_at_the_first_closed_day_at_which_its_age_in_seconds_is_the_term, an_approval_does_not_expire_in_the_step_that_confirms_it_however_many_days_, a_step_that_closes_a_day_ends_holds_that_no_record_and_no_visit_named |
| dev no-late-fee-at-4 | 50 | a_late_fee_is_charged_at_version_4_as_at_version_3, a_run_in_which_no_approval_expires_is_that_of_version_3, l28_an_expiry_and_a_late_fee_meet_in_one_step |
| dev old-settled-second | 32 | a_hold_ends_at_the_first_closed_day_at_which_its_age_in_seconds_is_the_term, an_approval_does_not_expire_in_the_step_that_confirms_it_however_many_days_, l10_an_expiry_carries_the_second_of_the_late_step_that_found_it |
| dev one-day-too-late | 32 | a_hold_ends_at_the_first_closed_day_at_which_its_age_in_seconds_is_the_term, a_step_that_closes_a_day_ends_holds_that_no_record_and_no_visit_named, an_approval_does_not_expire_in_the_step_that_confirms_it_however_many_days_ |
| dev one-expiry-per-account | 5 | a_step_that_closes_a_day_ends_holds_that_no_record_and_no_visit_named, l31_a_step_at_noon_that_closes_a_day_ends_every_hold_whose_term_is_over_by_, one_step_ends_every_hold_that_is_past_its_term_and_leaves_the_younger_ones_ |
| dev overtaken-lost-at-4 | 19 | in_the_engine_a_stream_leaves_the_outputs_and_the_slots_of_version_3, any_record_on_any_slot_does_at_version_4_what_it_does_at_version_3_whatever, every_category_code_is_judged_at_version_4_as_at_version_3 |
| dev pending-expires | 45 | a_clearing_that_waits_at_the_expiring_step_is_posted_first_and_leaves_no_ho, a_clearing_of_an_expired_approval_is_posted_in_full_and_marked_by_the_appro, a_hold_confirmed_after_the_step_by_its_own_second_neither_panics_nor_ends |
| dev request-amount-released | 4 | a_hold_ends_at_the_first_closed_day_at_which_its_age_in_seconds_is_the_term, one_step_ends_every_hold_that_is_past_its_term_and_leaves_the_younger_ones_, on_random_tables_a_step_of_version_4_is_that_of_version_3_and_the_expiries_ |
| dev slot-keeps-hold | 32 | a_hold_ends_at_the_first_closed_day_at_which_its_age_in_seconds_is_the_term, an_approval_does_not_expire_in_the_step_that_confirms_it_however_many_days_, l10_an_expiry_carries_the_second_of_the_late_step_that_found_it |
| dev state-name-missing | 1 | codes_states_and_bits_have_the_values_and_names_of_the_rules |
| dev term-at-version-3 | 7 | below_version_4_no_hold_ends_whatever_its_age_and_the_term_handed_over, a_run_in_which_no_approval_expires_is_that_of_version_3, l21_version_3_keeps_the_hold_to_the_end_of_the_run |
| dev term-from-0 | 3 | the_late_fee_amounts_and_the_term_are_judged_after_the_rules_version_and_be, x2_the_run_parameters_at_their_bounds_are_accepted_or_refused_as_the_exampl, at_version_4_every_term_of_1_to_3660_days_is_accepted_and_every_other_is_re |
| dev term-greater | 9 | a_hold_ends_at_the_first_closed_day_at_which_its_age_in_seconds_is_the_term, an_approval_does_not_expire_in_the_step_that_confirms_it_however_many_days_, l19_a_term_spans_the_end_of_the_year |
| dev term-judged-at-3 | 6 | below_version_4_no_hold_ends_whatever_its_age_and_the_term_handed_over, assemble_hands_the_amounts_of_the_manifest_to_settlement_each_in_its_place, below_version_4_any_term_is_accepted_and_no_term_exists |
| dev term-to-3659 | 60 | a_hold_confirmed_after_the_step_by_its_own_second_neither_panics_nor_ends, below_version_4_no_hold_ends_whatever_its_age_and_the_term_handed_over, a_run_in_which_no_approval_expires_is_that_of_version_3 |
| dev unsigned-age | 2 | a_hold_confirmed_after_the_step_by_its_own_second_neither_panics_nor_ends, on_random_tables_a_step_of_version_4_is_that_of_version_3_and_the_expiries_ |
| dev version-5-accepted | 5 | a_bad_manifest_is_reported_before_a_stream_of_the_wrong_length, a_manifest_of_another_rules_version_or_with_a_wrong_derived_line_is_refused, a_rules_version_of_1_to_4_is_accepted_and_every_other_is_refused |

`due-ones-expire-too` goes unseen in a debug build and has to: the handler stops there before it writes. The release run catches it. So a leg run in debug alone does not defend ENGINE-SETTLE-087.

## The cost of the look at every approval

- **Whole runs**, set `year`, release, one run each, on this machine (native Linux, not the reference box): 284.9 s with the constants of version 3, 185.7 s with those of version 4 and 7 days. CPU time (user) 42.8 s and 42.9 s. The difference in wall time is the disk's: every epoch syncs 132 MB, and other lanes were building. These two numbers do not show what the look costs.
- **The handler alone**, release, a table of the size of `year` (1,000 accounts, 2,048 approvals each), 366 steps at midnight in a row, three rounds: 38 ms in all at version 3, 7.46 s at version 4. That is about 20 ms for each closed day, some 10 ns for each approval.
- No manifest of version 4 exists, so the whole runs used a program with the version and the term put in by hand at `run_constants` (not committed). Its stream is that of version 2, whose predicted counts then fail (`EgressRecords`); the run is complete. 42 approvals of it end as expired. The timing test was not committed either.

## Not in this lane, seen on the way

- `src/proof/predict.rs` (`oracle_params`) gives the oracle `hold_days: 0`.
- `report` and the summary of `run` print state 4 in the column `?`, and count no `AFTER_END`.

## Mutants

`mutants.txt` requires each fragment once in its file. The first form of `end_holds` repeated that of `M-POST-RELEASE`, and the first whole leg showed it (`leg1-0b1bab7d.log`). `738058c3` writes the line in another way and leaves the list alone. The plants ran on the form before that commit. No mutant for version 4 was added to the list, and `attack mutants` was not run.

## Places touched outside the lane

- `src/proof`: `hold_days: 0` in the `RunParams` of `check/tests.rs`, `check/tests/payments.rs`, `compare/payments.rs`, `compare/tests.rs`, `compare_cmd/tests.rs`, `predict/tests.rs`.
- `tests/proof-matrix/payments.rs`, `tests/proof-core/versions.rs`: the same; in the latter the unknown version 4 became 5 in four tests.
- `src/world/{generate,check}.rs`, `src/world/mutate/targets.rs`, `src/world/pay_tests.rs`: `hold_days: 0`.

## More plants (`plants3.log`)

| Plant | Tests in `expiry` that go red |
|---|---|
| a request that is only answered gets the step's second (LIFE-025) | 5, among them `a_step_that_only_answers_a_request_leaves_its_settled_second_and_the_ledger_as_they_are` |
| the look clears `cycle_payments` (LIFE-026) | 1, `on_random_tables_…`, and 26 of the version 3 tests that repeat their steps at version 4 |
| the look renews `settled_s` of a young hold (LIFE-033) | 34 |

These three were built in an exported copy that was deleted before the run, so the three scans of the handler's source fail there for want of the file. They do not count.

In all 39 defects: 36 built into the debug binaries (35 caught, `due-ones-expire-too` not) and three more here. Three of the 36 ran in release as well, `due-ones-expire-too` among them, and were caught.

## Last runs, head `e15b8f15`

- `cargo test --release --test settle`: 202 passed.
- Whole leg (`leg2-e15b8f15.log`, 16 min, no suspend): 2,835 passed, 0 failed, 17 ignored. Base: 2,778, 0, 17. By name: 62 new, 5 gone (all five renamed for version 4), none changed.
