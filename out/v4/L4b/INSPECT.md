# Inspection of L4b: comparison, expiry streams, fixtures

**Verdict: MERGE.** Branch `cc/v4-compare` at `a58113c7`, base `feaac24e`. No blocking finding, no break (the next free number is still B-108), no line to reopen.

`git diff feaac24e..a58113c7 -- crates conformance` is empty. 17 commits, 24 files, +1,986/-118.

## Blocking findings

None.

## Non-blocking findings

1. **The constants were generated from the page by a script, not typed.**
   - Place: `gym/card-year/src/proof/compare/payments/expiries.rs`. The author's `/home/julian/Projects/nanocrick-notes/out/v4/L4b/gen_expiries.py` writes it, and its output `/home/julian/Projects/nanocrick-notes/out/v4/L4b/expiries.rs` equals the committed file. `FOR-INSPECTOR.md` does not say so.
   - Why it does not block: the script reads the page only, neither program. My own extraction, written apart from the script, finds no difference. All values came in one commit (`5c5d1889`) and were never changed afterwards.
   - Smallest change: one sentence in `FOR-INSPECTOR.md`.
2. **The field `cycles` of `Expiry` is read by nothing and held by no test** (`expiries.rs` lines 74, 100, 331, 345, 456, 492). Remove it or use it.
3. **Two tests in `gym/card-year/tests/proof-matrix/expiry.rs` name no requirement line:** the digests of the three fixtures, and the ingress hash of the third.
4. **The `proof-matrix` tests of the fixtures do not hold `OVER_CLEARED` after an expiry.** With the flag never set by the pipeline (plant P-NO-OVER) all 10 stay green. Only L7 and L27 of `attack oracle` turn red.
5. **Some red cases stop before the values are compared.** With a hold that is not released, in either program, L11 and L12 fail inside `card-year run` on the number of egress records. The five assertions then read "evaluated in 0 cases", also when the defect is in the oracle. The case fails, as it must, but the message does not name the side.
6. **The test of PROOF-1211 feeds the oracle's outputs under both program names.** That each side is read from its own program is held by another test, `each_program_is_held_to_the_expiry_cases_by_itself`; the plants BOTH-READ-ORACLE and BOTH-READ-PIPELINE turn it red. The line stands.
7. **No plant of mine in a program turned L9, L14, L21 or L29 red in the grid.** L29 was red under two plants of the comparison's parameters. L9, L14 and L21 are negative examples (a hold cleared in time, a declined request, version 3), and I planted nothing aimed at them.

## 1. The stated values

Typed rightly: yes. Complete: yes. From neither program: yes.

My script (`/tmp/claude-1000/s/932045526554/scratchpad/insp4b/py/mine.py`) writes each constant the way the page writes it and compares it with the page's text: rows, records, outcomes, statements and `recon_breaks` of all 33 examples, **no difference**. By eye I compared L9, L12, L16, L17, L21, L25, L28, L30, L31 and L32.

"Cells" are the values in rows, statements and `recon_breaks`. "Asked at barriers" counts a statement at every barrier from its cut on, and the sentences.

| Example | Page | Constants | Different | Between barriers, not asked | Repeated at the same barrier | Asked once | Asked at barriers | Outcomes at intake |
|---|---|---|---|---|---|---|---|---|
| L1 | 34 | 34 | 0 | 0 | 0 | 34 | 34 | 1 |
| L2 | 45 | 45 | 0 | 5 | 6 | 34 | 34 | 1 |
| L3 | 34 | 34 | 0 | 0 | 0 | 34 | 34 | 1 |
| L4 | 23 | 23 | 0 | 8 | 3 | 12 | 12 | 2 |
| L5 | 23 | 23 | 0 | 0 | 0 | 23 | 23 | 2 |
| L6 | 23 | 23 | 0 | 0 | 0 | 23 | 23 | 3 |
| L7 | 12 | 12 | 0 | 0 | 0 | 12 | 12 | 2 |
| L8 | 12 | 12 | 0 | 0 | 0 | 12 | 12 | 2 |
| L9 | 23 | 23 | 0 | 8 | 3 | 12 | 12 | 2 |
| L10 | 23 | 23 | 0 | 5 | 6 | 12 | 12 | 1 |
| L11 | 67 | 67 | 0 | 0 | 20 | 47 | 47 | 3 |
| L12 | 45 | 45 | 0 | 0 | 10 | 35 | 35 | 4 |
| L13 | 45 | 45 | 0 | 0 | 0 | 45 | 45 | 2 |
| L14 | 34 | 34 | 0 | 0 | 0 | 34 | 34 | 1 |
| L15 | 34 | 34 | 0 | 0 | 0 | 34 | 34 | 1 |
| L16 | 23 | 23 | 0 | 0 | 0 | 23 | 276 | 1 |
| L17 | 23 | 23 | 0 | 0 | 0 | 23 | 56 | 2 |
| L18 | 34 | 34 | 0 | 0 | 0 | 34 | 34 | 1 |
| L19 | 34 | 34 | 0 | 0 | 0 | 34 | 34 | 1 |
| L20 | 23 | 23 | 0 | 0 | 0 | 23 | 23 | 1 |
| L21 | 23 | 23 | 0 | 0 | 0 | 23 | 81 | 1 |
| L22 | 23 | 23 | 0 | 0 | 0 | 23 | 23 | 1 |
| L23 | 45 | 45 | 0 | 0 | 0 | 45 | 45 | 1 |
| L24 | 23 | 23 | 0 | 0 | 0 | 23 | 23 | 1 |
| L25 | 67 | 67 | 0 | 24 | 14 | 29 | 29 | 4 |
| L26 | 78 | 78 | 0 | 0 | 15 | 63 | 63 | 2 |
| L27 | 34 | 34 | 0 | 0 | 16 | 18 | 18 | 3 |
| L28 | 78 | 78 | 0 | 0 | 0 | 78 | 951 | 4 |
| L29 | 23 | 23 | 0 | 0 | 0 | 23 | 23 | 1 |
| L30 | 34 | 34 | 0 | 0 | 0 | 34 | 34 | 1 |
| L31 | 67 | 67 | 0 | 10 | 22 | 35 | 35 | 2 |
| L32 | 78 | 78 | 0 | 0 | 10 | 68 | 68 | 3 |
| X1 | 12 | 12 | 0 | 0 | 0 | 12 | 12 | 3 |
| all | 1199 | 1199 | 0 | 60 | 125 | 1014 | 2231 | 61 |

- 1,199 + 61 outcomes + 4 slot numbers + 7 rows of X2 = **1,271**, the author's number. The cells are 1,122 in rows, 44 in statements, 33 `recon_breaks`.
- My count agrees with the table in the repository's test `each_example_has_as_many_stated_values_as_the_page` in all 33 rows.
- Six values stated in sentences (two in L21, four in L28) are in the constants and match. I found nothing left out without being listed.
- **The 60 values between two barriers are held for both programs.** The settlement tests (`gym/card-year/tests/settle/expiry.rs`, `l1_...` to `l32_...` and `x1_...`) and the oracle's tests (`gym/card-year/oracle/tests/approval_life.rs`) state the same rows, and I compared them all with the page (`/tmp/claude-1000/s/932045526554/scratchpad/insp4b/py/others.py`): no difference. This closes an item the author left open.

## 2. Each program by itself

`attack oracle --case ID` with the release program, all 35 cases under each of 19 plants; all cases pass without a plant before and after. "Named" means that the assertion on that program's stated values failed. In no case did a pipeline plant fail the oracle's assertion, or an oracle plant the pipeline's.

| Defect | Planted in the pipeline: pipeline named in | Planted in the oracle: oracle named in |
|---|---|---|
| ANY-STEP: a step that closes no day ends holds too | 17 examples, 5 more by agreement alone | the same 17, and the same 5 |
| KEEP-HOLD: `hold` is not set to 0 | 25, and X1 by agreement | the same 25, and X1 |
| NO-RELEASE: `confirmed_holds` is not lowered | 23, X1 by agreement, L11 and L12 stop in the run | the same |
| SETTLED-KEEP: `settled_s` stays | 21, 5 by agreement | the same |
| LATE-CLEARED: a late clearing sets `CLEARED` | 8: L5 L7 L8 L12 L17 L25 L27 L28 | the same 8 |
| GT: the term must be exceeded, not reached | 4: L2 L19 L22 L30 | the same 4 |
| NO-OVER: no `OVER_CLEARED` after the end | 2: L7 L27 | the same 2 |
| PENDING: a pending approval ends too | 1: L15 | the same 1 |
| LATE-COUNT: a late clearing lowers the purchase count | 8, as LATE-CLEARED | not planted |
| FIRST-STOPS: the first hold that stays stops the search | 1: L32 | not planted |
| RESTART-TERM: the term counts from the start of the process | L30; 18 more by the resumed run alone, L11 and L12 stop in it | not planted |

PROOF-1214 and -1215: plants SAME-VERSION and TAG-FREE below, both red.

## 3. The 61 outcomes at intake

They are 39 emitted, 20 dropped (the declined ones among them) and 2 dead-lettered with reason 11. Both programs are held to them, by tests older than this lane:

- **Pipeline:** `l1_...` to `l32_...` and `x1_...` in `gym/card-year/tests/settle/expiry.rs`, which check the egress category and sequence and the dead-letter reason.
- **Oracle:** the tests of the examples in `gym/card-year/oracle/tests/approval_life.rs`, which compare the outcome of each record.

I compared all 61 in both files with the page: no difference. `attack oracle` compares the sinks of the two programs with each other.

## 4. My plants

**72 different plants that change something, all red.** They are 57 in this table and 15 more in section 2 (P-GT, P-NO-OVER, P-LATE-CLEARED and P-RESTART-TERM are in both). One further plant, JUDGED-NOT-FAILED, was void. Each group of tests was green without a plant before and after.

**How they differ from the author's.** The author's mostly remove one check or one value, or fix a parameter. Mine change which program's output is read, the manifest and the run constants separately, versions 1 and 2, the order and stamps of records, single digits and signs in the stated values, and the start of the term after a restart. Close to the author's: CONSTANTS-7 and TERM-AT-MOST-7 (TERM-DEFAULT), STOP-6 and L30-STOP-1 (STOP-4, L30-STOP-3), KINDS-OF-3 (KIND-MISSING), LATE-LAST (CASE-LAST), P-RESTART-TERM (FORGETS). The six for the findings of L4a are that report's own plants, as the brief asks.

The groups: lib = library tests of the comparison, prediction and check (234); compare = `proof-compare` (42); matrix = `proof-matrix` (10); check = `proof-check` (25; 19 for the six plants of L4a); oracle life (41) and oracle fee (31) = the oracle's tests. "Red" gives the number of failed tests by group; "Green" the groups run with the plant that stayed green.

| Line | Plant | First red test | Red | Green |
|---|---|---|---|---|
| 1068, 1208 | FEES-LOWER: `with_late_fees` lowers a stream of version 4 to 3 | `a_stream_with_other_amounts_of_the_late_fee_stays_at_version_4_and_rises_to_3_from_below` | lib 1 | - |
| 1208 | TERM-NO-VERSION: `with_hold_days` does not set version 4 | `a_stream_of_version_4_is_written_with_its_amounts_and_its_term_and_no_share_of_uncleared_purchases` | lib 5 | - |
| 1208 | CONSTANTS-7: the run constants have the term 7, whatever the stream says | `a_hold_that_ends_fails_the_comparison_of_the_versions_3_and_4` | lib 2, compare 4 | - |
| 1208 | MANIFEST-7: the manifest has the term 7 | `a_stream_of_version_4_is_written_with_its_amounts_and_its_term_and_no_share_of_uncleared_purchases` | lib 2, compare 5 | - |
| 1208 | SHARE-10: the manifest has a share of uncleared purchases of 10 | `a_stream_of_version_4_is_written_with_its_amounts_and_its_term_and_no_share_of_uncleared_purchases` | lib 2 | compare |
| 1208 | LAGS-WHOLE: the clearing delays are not cut to the term | `an_expiry_stream_is_written_with_its_term_and_the_start_checks_accept_it` | lib 1, compare 1 | - |
| 1208 | NO-STATEMENTS-AT-4: no statements are read at version 4 | `a_case_of_version_4_has_its_images_checked_and_its_statements_printed_by_the_program_a_user_runs` | compare 1 | - |
| 1204 | UNASKED-AT-4: `--check-invariants` is not passed at version 4 | `a_case_of_version_4_has_its_images_checked_and_its_statements_printed_by_the_program_a_user_runs` | compare 35 | - |
| 1068 | AMOUNTS-SWAPPED: the two fee amounts change places for the model | `the_oracle_is_given_every_parameter_the_rules_version_among_them` | lib 2, compare 4 | - |
| 1234 | TERM-AT-MOST-7: the model gets a term of at most 7 | `the_oracle_is_given_every_parameter_the_rules_version_among_them` | lib 1, compare 4 | - |
| 1213 | L30-STOP-1: L30 stopped at its first barrier | `a_case_that_panics_is_a_failed_case_with_the_message_and_the_others_still_run` | lib 8 | - |
| 1213 | STOP-6: L26 stopped at its sixth barrier | `a_case_that_ends_with_an_error_is_a_failed_case_and_the_others_still_run` | lib 8 | - |
| 1213 | STOP-IS-11: the resumed run is compared from epoch 11 | `an_expiry_case_is_stopped_at_its_fifth_barrier_or_l30_at_its_second_and_must_go_on_as_the_uninterrupted_run` | lib 1 | - |
| 1213 | AFTER-STOP: compared from one epoch too late | `an_expiry_case_is_stopped_at_its_fifth_barrier_or_l30_at_its_second_and_must_go_on_as_the_uninterrupted_run` | lib 2 | - |
| 1213 | DIGEST-UNREAD: the digest of the resumed run is not compared | `an_expiry_case_is_stopped_at_its_fifth_barrier_or_l30_at_its_second_and_must_go_on_as_the_uninterrupted_run` | lib 2 | - |
| 1213 | P-RESTART-TERM: the pipeline counts the term from the first step of the process | `expiry_case_l10_holds_of_the_program_a_user_runs` | compare 21 | - |
| 1214, 1215 | SAME-VERSION: version 3 is compared with itself | `a_program_that_runs_a_stream_without_an_expiry_otherwise_at_version_4_fails_the_case_of_the_two_versions` | lib 2 | - |
| 1214, 1215 | TAG-FREE: the oracle may differ in the run tag | `a_program_that_runs_a_stream_without_an_expiry_otherwise_at_version_4_fails_the_case_of_the_two_versions` | lib 2 | - |
| 1207 | COUNT-FAILED: a failed stream counts as run | `a_suite_that_ran_another_number_of_expiry_streams_fails` | lib 1 | - |
| 1208, 1209 | BARRIER-ON-THE-HOUR: a barrier keeps the written stamp | `a_case_that_ends_with_an_error_is_a_failed_case_and_the_others_still_run` | lib 10 | - |
| 1208, 1209 | RECORD-BEFORE-TICK: records stand before the TICK of the same stamp | `a_case_that_ends_with_an_error_is_a_failed_case_and_the_others_still_run` | lib 10 | - |
| 1209 | NEXT-BARRIER: one row of L24 is asked of the next barrier | `each_example_has_as_many_stated_values_as_the_page` | lib 3 | - |
| 1209 | BREAKS-IF-ANY: `recon_breaks` 0 is not asked | `each_example_has_as_many_stated_values_as_the_page` | lib 4 | - |
| 1209 | NO-SENTENCE: the values stated in sentences are not asked | `each_example_has_as_many_stated_values_as_the_page` | lib 3 | - |
| 1209, 1210 | TYPO-SETTLED: digits swapped in a `settled_s` of L18 | `a_case_that_panics_is_a_failed_case_with_the_message_and_the_others_still_run` | lib 10 | - |
| 1209, 1210 | TYPO-SIGN: a negative `open_to_buy` loses its sign | `a_case_that_panics_is_a_failed_case_with_the_message_and_the_others_still_run` | lib 10 | - |
| 1236, 1211 | ORACLE-UNHELD-L31: L31 is not asked of the oracle | `l31_requires_of_each_program_both_holds_ended_with_the_second_of_the_step_at_noon` | lib 3 | - |
| 1209, 1211 | BOTH-READ-ORACLE: both sides read the oracle | `each_program_is_held_to_the_expiry_cases_by_itself` | lib 1 | - |
| 1210, 1211 | BOTH-READ-PIPELINE: both sides read the pipeline | `each_program_is_held_to_the_expiry_cases_by_itself` | lib 1 | - |
| 1204 | CHECKER-COUNT-ONLY: violations are dropped, only the count is asked | `a_violated_invariant_or_a_barrier_that_was_not_judged_fails_an_expiry_case` | lib 1 | - |
| 1222 | LATE-LAST: only the last barrier of the third fixture | `every_scale_compares_every_barrier_of_the_two_streams_with_expiries_and_release_and_long_those_of_the_late_clearings` | lib 1, compare 1 | - |
| 1221 | EXPIRY-GONE-AT-LONG: one fixture is missing at `long` | `every_scale_compares_every_barrier_of_the_two_streams_with_expiries_and_release_and_long_those_of_the_late_clearings` | lib 1 | - |
| 1217 | KINDS-OF-3: `hostile-expiry` with the kinds of version 3 | `hostile_expiry_applies_every_kind_of_version_four_once_in_one_request_under_seed_one` | matrix 3 | compare |
| 1216, 1217, 1218 | SHARE-OF-FIXTURE: the share is one higher than in the world set | `expiry_is_the_set_of_the_world_leaf_with_nothing_changed` | matrix 5 | - |
| 1219, 1220 | P-LATE-CLEARED: a late clearing sets `CLEARED` | `hostile_expiry_has_an_expired_approval_that_was_cleared_after_its_end_and_expiry_has_none` | matrix 3 | - |
| 1219, 1220 | P-NO-OVER: a late clearing never sets `OVER_CLEARED` | none | 0 | matrix |
| fixture digests | P-GT: the hold ends one step late | `a_run_of_hostile_expiry_prints_the_digest_of_its_three_files_the_dead_letters_among_them` | matrix 2 | - |
| 1212 | P-VERSION-5: the pipeline accepts version 5 | `both_programs_accept_and_refuse_the_run_parameters_of_x2` | lib 1 | - |
| 1212 | O-VERSION-5: the oracle accepts version 5 | `both_programs_accept_and_refuse_the_run_parameters_of_x2` | lib 1, oracle life 2 | - |
| 1212 | P-TERM-3661: the pipeline accepts a term of 3,661 | `both_programs_accept_and_refuse_the_run_parameters_of_x2` | lib 1 | - |
| 1177 | OWED-RAW: `payments_owed` is shown as raw bits | `the_six_bytes_of_the_open_window_are_the_same_two_fields_at_version_4` | lib 1 | - |
| 1177 | OWED-BYTE-37: `payments_owed` is placed at byte 37 alone | `the_six_bytes_of_the_open_window_are_the_same_two_fields_at_version_4` | lib 1 | - |
| 1206 | TERM-JUDGED-AT-1: the term is judged at version 1 | `at_versions_1_to_3_the_term_changes_nothing_whatever_it_holds` | oracle life 2 | - |
| 1206 | TERM-USED-AT-2: the term is used at version 2 | `at_versions_1_to_3_the_term_changes_nothing_whatever_it_holds` | oracle life 1 | - |
| 1065 | FIRST-FORGIVEN: a first amount too high passes when the second is too high | `at_version_4_an_amount_above_65_535_is_named_whether_the_term_is_good_or_bad` | oracle life 1 | - |
| 1205 | TERM-SIGNED: terms above 2^30 are accepted | `at_version_4_a_term_outside_1_to_3_660_days_is_refused_by_name` | oracle life 1 | - |
| 1067 | LAST-MIN-PERCENT: the minimum without the fee | `at_version_4_the_last_statement_asks_for_the_late_fee_as_well` | oracle fee 1 | - |
| 676 | JUDGED-IF-SKIPPED: skipped invariants count as judged | `an_image_that_no_invariant_judged_fails_the_suite` | lib 1 | check |
| 676 | JUDGED-GONE: the assertion is gone | `the_suite_invariants_holds_at_every_barrier_of_its_streams` | check 2 | lib |
| 676 | JUDGED-FIRST-ONLY: only the first image is asked | `the_suite_invariants_holds_at_every_barrier_of_its_streams` | check 2 | - |
| 676 | JUDGED-WITH-FLOORS: asked only where floors apply | `the_suite_invariants_evaluates_v1_to_v25_at_every_barrier_of_the_fee_fixtures` | check 1 | - |
| 676 | JUDGED-NOT-FAILED: void: the floor is set again afterwards, so nothing changes | none | 0 | check |
| L4a 1, 2 | V26-WITH-PREV: V26 is silent beside an earlier image | `v26_is_judged_beside_an_earlier_image_and_in_a_well_formed_stream` | check 1 | - |
| L4a 1, 2 | WF-MUTE: V26, V28, V29 are silent in a well-formed stream | `v26_is_judged_beside_an_earlier_image_and_in_a_well_formed_stream` | check 1 | - |
| L4a 1, 2 | V26-HEADER: V26 reads the stamp of the barrier | `v26_reads_the_last_step_and_not_the_barrier` | check 1 | - |
| L4a 3 | V18-AT-2: V18 allows the expiry at version 2 | `v18_allows_a_hold_to_end_by_time_at_version_4_only` | check 1 | - |
| L4a 3 | V11-AT-2: V11 allows the state at version 2 | `below_version_4_v11_allows_the_state_cleared_alone` | check 1 | - |
| L4a 4 | DIGEST-DLQ: the digest leaves the dead letters out | `a_run_of_hostile_expiry_prints_the_digest_of_its_three_files_the_dead_letters_among_them` | matrix 2 | - |

P-NO-OVER is green in `proof-matrix` only; L7 and L27 turn red (section 2). My first form of NEXT-BARRIER changed nothing; the corrected form is the one in the table.

## 5. Lines closed without a red run

The eight I chose:

| Line | Evidence | Edge |
|---|---|---|
| PROOF-1065 | FIRST-FORGIVEN red | both amounts too high: the first is named |
| PROOF-1067 | LAST-MIN-PERCENT red | the fee is part of the minimum |
| PROOF-1177 | OWED-RAW, OWED-BYTE-37 red | value and place, both fields of the six bytes |
| PROOF-1205 | TERM-SIGNED red | 0, 1, 3,660 and 3,661, and terms above 2^30 |
| PROOF-1206 | TERM-JUDGED-AT-1, TERM-USED-AT-2 red | versions 1 and 2, which the author had not planted |
| PROOF-1212 | P-VERSION-5, O-VERSION-5, P-TERM-3661 red | both bounds, each program |
| PROOF-1219 | P-LATE-CLEARED red | its run before the code was red only because the fixture's name was missing |
| PROOF-1220 | P-LATE-CLEARED red | the same |

Each test fails without the behaviour and pins the reading the line has.

## 6. The leg at the head

| Run | Result |
|---|---|
| `cargo test -p nc-gym-card -p nc-gym-card-oracle --no-fail-fast` | **3,202 passed, 0 failed, 18 ignored**, exit 0 |
| `cargo test --release -p nc-gym-card --test settle` | 203 passed, exit 0 |
| `run --check-invariants`, `expiry` and `hostile-expiry` | 71 of 71 and 70 of 70 epochs judged, exit 0 |
| `compare --epochs all`, the same two | 71 and 70 epochs, no difference, exit 0 |
| digests | `1ee4b27c60f50b1c...` and `a83e48a471598377...`, as claimed |

Against the author's leg at `9be97e59`: 3,220 names in both, none gone, none new, no other result. The turn ran from 18:51 to 19:11 with a load of 5 to 14 and no failure; 18 suspends in the journal before and after, as in every later turn.

## 7. PROOF-676

The line is at `proof-specs.md` line 499, `[x]`; its sentence is in `proof-design.md` section 8; `@spec` tags are at `src/proof/check.rs` line 992, `src/proof/check/tests.rs` line 1156 and `tests/proof-check/late_fees.rs` line 510. `1237` does not occur in `docs/` or `gym/` on this branch, and no other `cc/*` branch uses 676. Four plants are red.

## 8. The findings of the inspection of L4a

| Finding | Test | Plant, red |
|---|---|---|
| 1, 2 | `v26_is_judged_beside_an_earlier_image_and_in_a_well_formed_stream`, `v26_reads_the_last_step_and_not_the_barrier` | V26-WITH-PREV, WF-MUTE, V26-HEADER |
| 3 | `v18_allows_a_hold_to_end_by_time_at_version_4_only`, `below_version_4_v11_allows_the_state_cleared_alone` | V18-AT-2, V11-AT-2 |
| 4 | `a_run_of_hostile_expiry_prints_the_digest_of_its_three_files_...` | DIGEST-DLQ |

## Lines to reopen

None.

## Decided by me

- The eight lines of section 5 are my choice. Two of them had a red run, but for a missing name only.
- I kept the verdict at MERGE in spite of finding 1: what matters is that the values are the page's and come from neither program, and both hold.

## Not verified

- `attack oracle` as a whole at `release` or `long`; I ran its 35 worked-example cases one by one at `release`.
- The other attack suites as commands, `attack mutants`, the 18 ignored tests, the other legs of the gate.
- The author's own plants: I read the scripts and logs and ran only the six taken from the L4a report.
- The commits with failing tests first: I read their logs and did not build them.
- My plants against every test: each ran against the groups named in its row.
- The same defect in both programs at once.
- The rows of X2 through a manifest; the test and my plants use the two constructors.
- The page's values against the requirement lines by hand. I took the page as given.
- `compare` over the third fixture as a command of its own.
