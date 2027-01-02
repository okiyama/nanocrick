# The 28 plants of version 4, run on the main PC

Object: `791b015f1377559dd0f4f1af419e41a5f868e8d7`, in a clone of its own. 1 January 2027 17:25 to 2 January 02:43 CST, most of it waiting for the machine. This finishes item 4 of `INSPECT.md`.

## Result

**27 of 28 are red, 1 is green (C4), 0 did not build.** C4 is a real defect that no test holds.

- 26 went red in the test programs `INSPECT.md` prescribes. K1 stayed green there and went red in the whole leg.
- "Red" means that at least one `cargo test` test of the card-year leg failed. No plant is called red on the strength of a command (`attack`, `agree`) alone, and no run hit a time limit.
- The unplanted build (`BASE`) passes every one of these programs, so the reds come from the plants.
- B1, the control, gives the laptop's counts again: 29, 6, 17 and 3 failed tests.

## The plants

`LIFE-`, `ENGINE`, `PROOF-` and `WORLD-` are short for the lines of `docs/intent/gym/card-year/**/*-specs.md`; the line given is my reading of what the plant breaks. Numbers are failed tests, for `attack` (`card-year attack oracle --scale fast`) failed cases. `agree` is `run --world expiry --check-invariants` and then `compare`. The named test is one of those that failed. `lib` is filtered to the modules `plants.py` names.

| Plant | What it changes | Requirement | Expected to catch it | Result | What failed; a named test | Build, run |
|---|---|---|---|---|---|---|
| B1-CALENDAR-DAYS | pipeline and oracle: the term counts calendar days, not seconds | LIFE-017 | tests of both programs | **red** | `settle` 29, `oracle:lib` 6, `oracle:approval_life` 17, `oracle:approval_life_streams` 3, `attack` 22 cases, `agree` red; `expiry::a_clearing_of_an_expired_approval_is_posted_in_full_and_marked_by_the_approved_amount` | 36 s, 56 s |
| B2-LATE-CAPPED | pipeline and oracle: a late clearing is posted at no more than the approved amount | LIFE-021 | tests of both programs | **red** | `settle` 5, `oracle:lib` 1, `oracle:approval_life` 2, `oracle:approval_life_streams` 2, `attack` 2 cases, `agree` green; `expiry::a_clearing_of_an_expired_approval_is_posted_in_full_and_marked_by_the_approved_amount` | 27 s, 68 s |
| B3-SINGLE-DAY-STEPS | pipeline and oracle: holds end only at a step that closes exactly one day | LIFE-009, 011 | tests of both programs | **red** | `settle` 3, `oracle:lib` 1, `oracle:approval_life` 1, `oracle:approval_life_streams` 3, `attack` 1 cases, `agree` green; `expiry::l10_an_expiry_carries_the_second_of_the_late_step_that_found_it` | 30 s, 66 s |
| B4-MINUTE-EARLY | pipeline and oracle: a hold ends up to a minute early | LIFE-017 | tests of both programs | **red** | `settle` 3, `oracle:lib` 4, `oracle:approval_life` green, `oracle:approval_life_streams` green, `attack` green, `agree` green; `expiry::a_clearing_of_an_expired_approval_is_posted_in_full_and_marked_by_the_approved_amount` | 29 s, 80 s |
| B5-NOT-WHILE-PAST-DUE | pipeline and oracle: no hold of a past-due account ends | LIFE-011 | tests of both programs | **red** | `settle` 2, `oracle:lib` 1, `oracle:approval_life` green, `oracle:approval_life_streams` 3, `attack` green, `agree` red; `expiry::on_random_tables_a_step_of_version_4_is_that_of_version_3_and_the_expiries_and_late_marks_of_the_text` | 31 s, 72 s |
| P1-CALENDAR-DAYS | pipeline alone: B1 | LIFE-017 | `settle`, `attack oracle` | **red** | `settle` 29, `attack` 24 cases; `expiry::a_clearing_of_an_expired_approval_is_posted_in_full_and_marked_by_the_approved_amount` | 23 s, 58 s |
| P2-SINGLE-DAY-STEPS | pipeline alone: B3 | LIFE-011 | `settle`, `attack oracle` | **red** | `settle` 3, `attack` 1 cases; `expiry::l10_an_expiry_carries_the_second_of_the_late_step_that_found_it` | 15 s, 54 s |
| P3-TERM-IN-A-BYTE | pipeline: the term is cut to 8 bits | LIFE-017 (term 3,660) | `settle`, `attack oracle` | **red** | `settle` 1, `attack` 1 cases; `expiry::l30_the_longest_term_ends_at_the_last_tick_of_the_longest_range` | 13 s, 54 s |
| P4-LAST-REQUEST-MISSED | pipeline: the account's last approval slot is never looked at | LIFE-011 | `settle`, `attack oracle` | **red** | `settle` 4, `attack` green; `expiry::a_step_that_closes_a_day_ends_holds_that_no_record_and_no_visit_named` | 13 s, 56 s |
| P5-NOT-WHILE-PAST-DUE | pipeline alone: B5 | LIFE-011 | `settle`, `attack oracle` | **red** | `settle` 2, `attack` 2 cases; `expiry::on_random_tables_a_step_of_version_4_is_that_of_version_3_and_the_expiries_and_late_marks_of_the_text` | 14 s, 54 s |
| P6-HOLDS-SET-TO-ZERO | pipeline: an expiry sets `confirmed_holds` to 0 and does not subtract the hold | LIFE-012 | `settle`, `attack oracle` | **red** | `settle` 6, `attack` 4 cases; `expiry::a_settlement_made_by_assemble_ends_holds_by_the_term_of_the_manifest_and_charges_its_late_fees` | 13 s, 53 s |
| P7-OVER-AT-EQUAL | pipeline: `OVER_CLEARED` also when the clearing equals the approved amount | LIFE-023 | `settle`, `attack oracle` | **red** | `settle` 8, `attack` 6 cases; `expiry::a_clearing_of_an_expired_approval_is_posted_in_full_and_marked_by_the_approved_amount` | 13 s, 54 s |
| P8-ONLY-ON-A-FULL-PASS | pipeline: holds end only when the step visits all approvals, not with the list of due ones | ENGINE TICK-031 to 034 | `settle`, `attack oracle` | **red** | `settle` 33, `attack` 28 cases; `expiry::a_run_in_which_no_approval_expires_is_that_of_version_3` | 13 s, 52 s |
| P9-LATE-NOT-IN-CYCLE | pipeline: a late clearing is missing from the cycle's purchases | LIFE-021 | `settle`, `attack oracle` | **red** | `settle` 10, `attack` 9 cases; `expiry::a_clearing_of_an_expired_approval_is_posted_in_full_and_marked_by_the_approved_amount` | 13 s, 132 s |
| O1-NOT-ON-THE-FIRST | oracle: no hold ends on the first of a month | LIFE-011 | oracle tests, `attack oracle` | **red** | `oracle:lib` 1, `oracle:approval_life` 3, `oracle:approval_life_streams` 3, `attack` 5 cases; `settle::tests::approval_life::a_hold_ends_at_the_first_step_that_stands_at_the_end_of_its_term_or_later_and_closes_a_day` | 13 s, 52 s |
| O2-MINUTE-EARLY | oracle alone: B4 | LIFE-017 | oracle tests, `attack oracle` | **red** | `oracle:lib` 4, `oracle:approval_life` green, `oracle:approval_life_streams` green, `attack` green; `settle::tests::approval_life::a_hold_ends_at_the_first_step_that_stands_at_the_end_of_its_term_or_later_and_closes_a_day` | 16 s, 148 s |
| C1-V26-A-DAY-LATE | checker: V26 reports a day late | LIFE-029 | `proof-check` | **red** | `proof-check` 4, `lib` green; `expiry::each_planted_expiry_breaks_its_own_invariant_and_no_other` | 24 s, 130 s |
| C2-V30-ONLY-FORWARD | checker: V30 reports a second moved forward only | LIFE-033 | `proof-check` | **red** | `proof-check` 2, `lib` green; `expiry::v29_and_v30_compare_the_second_of_an_approval_that_was_open` | 22 s, 99 s |
| C3-V27-ONE-WAY | checker: V27 does not report a missing `AFTER_END` | LIFE-030 | `proof-check` | **red** | `proof-check` 2, `lib` green; `expiry::each_planted_expiry_breaks_its_own_invariant_and_no_other` | 22 s, 45 s |
| C4-V29-FROM-THE-HEADER | checker: V29 takes at most 7 days as the term | LIFE-032 | `proof-check` | **GREEN** | `proof-check` green, `lib` green | 23 s, 55 s |
| K1-DEAF-TO-EXPIRED-SECOND | comparison: deaf to an `EXPIRED` slot that differs in `settled_s` alone | PROOF-1233 | `proof::compare` unit tests | green here, **red** in the whole leg | `lib` green, `attack` green | 36 s, 156 s |
| K2-LATE-ROWS-DROPPED | comparison: the stated rows with a late clearing are not asked for | PROOF-1209, 1211 | `proof::compare` unit tests | **red** | `lib` 3, `attack` green; `proof::compare::payments::tests::expiry::each_example_has_as_many_stated_values_as_the_page` | 43 s, 97 s |
| K3-HOSTILE-EXPIRY-MISSING | `attack oracle` leaves `hostile-expiry` out | PROOF-1221 | `proof::compare` unit tests | **red** | `lib` 3, `attack` green; `proof::compare::tests::every_scale_compares_every_barrier_of_the_two_streams_with_expiries_and_release_and_long_those_of_the_late_clearings` | 35 s, 95 s |
| W1-TERM-FROM-THE-DAY-BEFORE | world: the term is counted from the midnight before the confirming TICK | WORLD-388, 390 | world tests | **red** | `lib` 5, `world-gen` 1, `world-mutate` 2, `world-params` green, `world-check` 6; `world::mutate::tests::holds::clearing_after_expiry_breaks_what_the_design_names_and_nothing_else` | 27 s, 48 s |
| W2-UNCLEARED-BY-DAY | world: the "never cleared" draw ignores the candidate | WORLD-378 | world tests | **red** | `lib` 2, `world-gen` 2, `world-mutate` 1, `world-params` green, `world-check` green; `world::generate::tests::payments::a_purchase_of_a_burst_that_runs_past_midnight_is_never_cleared_by_the_draw_of_its_key_day` | 24 s, 63 s |
| W3-SHARE-OF-A-PROMPT | world: a never-cleared first request is not counted | WORLD-379, 386 | world tests | **red** | `lib` 1, `world-gen` 1, `world-mutate` green, `world-params` 1, `world-check` green; `world::generate::tests::payments::a_version_four_world_leaves_out_the_clearings_its_own_draw_names_and_counts_them_apart` | 28 s, 86 s |
| L1-REPORT-FLAGS-OF-3 | command line: the report names the flags of version 3 only | PROOF-1194 | `proof-core` | **red** | `proof-core` 1, `lib` green, `world-params` green; `expiry::a_run_of_version_4_prints_the_figures_worked_out_by_hand` | 26 s, 51 s |
| L2-VERSION-4-RESETS-THE-TERM | command line: `--rules-version 4` resets a `hold_days` already set | WORLD-371 | `proof-core`, `world-params` | **red** | `proof-core` 1, `lib` green, `world-params` 1; `expiry::the_set_and_the_flags_give_version_4_and_its_settings_wherever_they_stand` | 25 s, 50 s |

The table shows the prescribed programs. Whole legs (`leg.py`, both crates, 40 test programs, machine alone):

| Plant | Result | Time in tests |
|---|---|---|
| C4 | green: 3,221 passed, 0 failed | 828 s |
| K1 | **red**: 3,220 passed, 1 failed, `unnoticed::the_checker_is_silent_over_every_unnoticed_expiry_and_compare_names_its_slots` in `tests/proof-check` | 750 s |

K1's failure is about the planted behaviour: the assertion asks `compare` for the line that lists the differing slots, and that line was missing for L1, where only `settled_s` was changed. `compare` still exited 1, because the test edits the image and its `state_root` no longer matches the run's epoch line.

## The green one: C4-V29-FROM-THE-HEADER

- **Plant**, `gym/card-year/src/proof/check.rs:744`: `confirmed + term(input.constants)` becomes `confirmed + term(input.constants).min(7 * 86_400)`.
- **A defect, not an equivalent.** With a term above 7 days the checker accepts a hold that ended after 7 days. `HOLD_DAYS` may go up to 3,660.
- **Line left unheld for terms above 7 days:** `NC-GYM-CARD-RULES-LIFE-032` (V29, `HOLD_DAYS × 86,400`), and with it `NC-GYM-CARD-PROOF-1198`, which has the checker evaluate V29.
- **Why nothing sees it.** `v29_and_v30_compare_the_second_of_an_approval_that_was_open` (`tests/proof-check/expiry.rs:386`) judges V29 with terms of 7 and 6 days only. Streams with a longer term, such as L30 with 3,660 days, are run as correct streams, and a checker that is too mild is silent on those. V26 has no such gap: its test uses 1, 6, 7, 8 and 3,660 days.
- **Missing test.** In the same test, judge the same pair of images with `hold_days` 8 and 3,660. Slot 7 is `OPEN` with second 122,400 before and `EXPIRED` after. For each term, `settled_s` = 122,400 + term × 86,400 − 1 must give V29 on slot 7, field `settled_s`, and one second more must give nothing.
- **Weight.** The code at `791b015f` is right; only the guard is missing. The rule itself is held for long terms by other tests: P3, which breaks the 3,660-day term in the pipeline, is red.

## Red, but by fewer tests than one might think

- **B4 and O2 (up to a minute early):** the worked examples, the oracle's pseudo-random streams, `attack oracle` and `compare` are all green. Only hand-made tables in `tests/settle.rs` and in the oracle's unit tests catch them. A likely cause is that the streams' TICKs stand on whole hours, so no hold is ever within a minute of its term; I did not check every stream.
- **P4 (last approval slot never looked at):** `attack oracle` is green; four tests of `tests/settle.rs` catch it.
- **P3 (term in a byte):** one test and one attack case, both of the 3,660-day term.
- **K2 and K3:** `attack oracle` passes with its own rows or a fixture missing; the unit tests of `proof::compare` catch both.

## How it was run

- Scripts: `plants-main-pc/plants.py` (copy of the inspector's; the plants themselves are unchanged), `runall.sh`, `leg.py`, `table.py`. Logs: `build0.log`, `build1.log`, `run.log`, `leg.log` and `logs/`, where each plant's `.diff` is the tree it was built from.
- Before every plant `git status` had to be empty and both crates were removed with `cargo clean -p`; after it `git status` and `git diff --stat` had to be empty. Cargo's messages list the card-year crates as freshly compiled for all 28 and for `BASE`. Dependencies were not rebuilt.
- As the original script does, all plants were built first and their programs copied aside, then run from the copies.
- Plants ran in a shared slot; L1, L2, `BASE` and the two legs ran with the machine alone.
- `~/projects/clock.log` shows no backward step of the clock in the whole period. Times are from a steady clock or from the test programs.
- The clone's `target/` and the copied programs are deleted. The clone stays at `~/projects/cy-scratch/tmp.QyaASjsX26/repo`, clean.

## Not verified

- The proposed test for C4 was not written or run.
- The whole leg was run for C4 and K1 only, so for the other 26 the counts are those of the prescribed programs, not of every test that would fail.
- No unplanted whole leg was run here. Nothing rests on it: C4's leg passed, and K1's has one failure, explained above.
- `attack` ran at scale `fast` only. Whether `release` or `long` would catch C4 was not tried.
- L1 and L2: the `lib` filter of `plants.py` (`proof::cli`, `proof::report`) matches no test, so that row's green says nothing. Both are red elsewhere.
- 28 plants are a sample. They say nothing about lines no plant touches.
