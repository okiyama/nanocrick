MERGE `cc/card-year-v3` at `84593f62`, once the full gate at `068c789d` has passed. Every check of mine agrees with the pages, and I found no defect in the program. At 12:49 on 31 December the gate had just begun its first leg, so it has shown nothing yet.

# Inspection of rules version 3 of the card year (late fees)

Branch `cc/v3-close` at `068c789d`, to go into `cc/card-year` at `9a6985a7`. I wrote none of it. All work was done in clones of my own under `/tmp/claude-1000/s/932045526554/scratchpad/insp/`. Scripts and logs are in `/home/julian/Projects/nanocrick-notes/out/v3/L6/inspect/`.

**How I know a thing** is marked in three ways. *Read*: I read the text or the code. *Script*: a program of mine compared it. *Run*: a program of the card year was run. All my runs were one turn under the machine lock, 31 December, 12:46:26 to 12:49:08, load 14.9 falling to 2.8. The last suspend ended at 11:15 that day, and the count of suspend lines in the kernel log was 18 at the start and at the end. No test failed without a plant, so none had to be repeated for load. The log is `inspect/turn1.log`.

## What has to be true before the merge

**1. The gate has to pass.** `gate-068c789d/summary.txt` held only its heading at 12:49. My runs cover chosen tests, not the whole suite. Read its last lines before merging.

**2. Merge `cc/card-year-v3`, not `cc/v3-close`.** Merging `068c789d` into `9a6985a7` conflicts in `gym/card-year/README.md` and `RESULTS.md`, and taking one side loses 22 recorded runs or leaves false sentences (script: a trial merge in my clone). The coordinator has since resolved this on `cc/card-year-v3`: `8e652a0e` has exactly those two parents, and `84593f62` adds one sentence. I compared it with the resolution I had made myself beforehand. They differ in wording and in that sentence only: all 44 rows are there, and both sentences I had named are right. From `068c789d` it differs in the two pages alone, so the gate's result carries over, except for tests that read those pages. Those passed at `84593f62`: `proof-core`, `proof-evidence`, `proof-matrix` and `proof-measure`, 476 passed, 0 failed (read: `logs/merge/turn3.log`). On my own resolution I ran the README digest test, the evidence tests and the `BREAKS.md` tests: 27 passed, 0 failed.

## Not blocking

| # | Where | What is wrong | How I know | Smallest change |
|---|---|---|---|---|
| 1 | `tests/proof-core/fees.rs:253`, `report_prints_the_statements_of_f0_and_f22_…` | It is the only test that names RULES-STMT-103, and it stays green when the words `late fee up to` are left out where nothing is due. The behaviour is guarded: two other tests of the file turn red (lines 364 and 472). The name stands at the wrong test | Run: plant STMT-103 | Name RULES-STMT-103 at the test around line 364 too |
| 2 | `rules-design.md` §6.4 and §13 | 12 CFR 1026.7(b)(6)(iii) asks that fees be grouped under the heading "Fees" and itemized, with totals that use the term "Fees". The printed line has `late fee` and `fees this year`. The text cites the clause for the two totals and does not name the form among what is left out | Read, against the eCFR | One sentence in "What it leaves out" |
| 3 | `tests/settle/overtaken.rs:322` | RULES-SETTLE-093 is named by a test function in the oracle only; in the pipeline it stands in a comment of a table of cases | Read | None needed; whoever counts lines by script should know it |
| 4 | `RESULTS.md`, *Runs of rules version 3* | **Closed.** January at version 3 had not been compared with the oracle. The coordinator ran it and `84593f62` says so. I ran it too: digest `110d6ff5…`, 32 savepoints and both output files equal, 0 violations | Run | None |

## The plants

I chose 36 lines, with 37 plants: more than the 25 asked for, since they share one build. **All 37 turned a test red; none stayed green.** Without a plant, the same 88 tests pass.

| Line | C | Plant | Test program | Result |
|---|---|---|---|---|
| RULES-SETTLE-069 |  | looks back over 5 statements, not 6 | `tests/settle.rs`: the_repeat_amount_applies_exactly_when | red: fees::the_repeat_amount_applies_exactly_when_one_of_the_six_cycles_before_has_a_fee |
| RULES-SETTLE-069 |  | the same, from the 13th cycle on only | `tests/settle.rs`: fees:: | red: fees::the_repeat_amount_applies_exactly_when_one_of_the_six_cycles_before_has_a_fee |
| RULES-SETTLE-072 |  | limit is the unpaid part of the minimum | `tests/settle.rs`: f6_one_cent_short_costs, a_partial_payment_lowers_no_fee | red: fees::a_partial_payment_lowers_no_fee_and_a_met_minimum_brings_none, fees::f6_one_cent_short_costs_the_whole_minimum_and_not_the_cent |
| RULES-SETTLE-073 |  | a payment of exactly the minimum misses it | `tests/settle.rs`: f8_a_payment_one_second_before, f13_a_payment_of_the_minimum, a_partial_payment_lowers_no_fee | red: fees::a_partial_payment_lowers_no_fee_and_a_met_minimum_brings_none, fees::f8_a_payment_one_second_before_the_end_of_the_due_day_avoids_the_fee, fees::f13_a_payment_of_the_minimum_in_the_window_that_spans_the_due_day_avoids_the_fee |
| RULES-SETTLE-074 |  | a second charge one day later | `tests/settle.rs`: one_statement_brings_one_fee | red: fees::one_statement_brings_one_fee_that_no_payment_lowers_and_no_purchase_field_shows |
| RULES-SETTLE-075 |  | a late payment that reaches the minimum takes the fee back | `tests/settle.rs`: f9_a_payment_on_the_second, one_statement_brings_one_fee | red: fees::one_statement_brings_one_fee_that_no_payment_lowers_and_no_purchase_field_shows, fees::f9_a_payment_on_the_second_of_the_due_step_or_after_it_leaves_the_fee_as_it_is |
| RULES-SETTLE-091 |  | a missed-payment mark counts as an earlier fee | `tests/settle.rs`: f14_a_first_amount_of_zero, f20_with_a_repeat_amount_of_zero, an_amount_of_zero_charges_nothing | red: fees::an_amount_of_zero_charges_nothing_and_leaves_the_mark, fees::f14_a_first_amount_of_zero_marks_the_account_charges_nothing_and_counts_for_nothing, fees::f20_with_a_repeat_amount_of_zero_the_first_amount_comes_back_after_six_cycles_without_a_fee |
| RULES-SETTLE-092 |  | a settlement step clears the owed numbers | `tests/settle.rs`: a_step_credits_43_bits, owed_numbers_survive_a_due_test | red: overtaken::owed_numbers_survive_a_due_test_a_cycle_close_and_an_ignored_tick, overtaken::a_step_credits_43_bits_as_money_and_takes_no_owed_number_for_cents |
| RULES-SETTLE-093 |  | payments are credited after the due test | `tests/settle.rs`: t6b_an_overtaken_payment, t6a_an_overtaken_payment | red: overtaken::t6a_an_overtaken_payment_in_time_avoids_the_fee |
| RULES-STMT-059 |  | minimum is the floor plus the fee | `tests/settle.rs`: the_minimum_payment_of_version_3 | red: fees::the_minimum_payment_of_version_3_is_one_percent_and_the_fee_but_at_least_2500_cents_and_at_most_the_balance |
| RULES-STMT-061 |  | the fee stays on the ledger after the statement is cut | `tests/settle.rs`: f12_a_fee_charged_in_the_step, f17_a_step_that_closes_two | red: fees::f17_a_step_that_closes_two_cycles_puts_the_fee_on_the_first_statement_alone, fees::f12_a_fee_charged_in_the_step_that_closes_the_cycle_stands_on_that_statement |
| RULES-AUTH-056 |  | a payment five numbers behind is lost | `tests/ops.rs`: every_sequence_of_five_low_numbers, long_streams_of_numbers_near | red: overtaken::every_sequence_of_five_low_numbers_leaves_what_a_list_of_the_numbers_says, overtaken::long_streams_of_numbers_near_the_highest_leave_what_a_list_of_the_numbers_says |
| RULES-AUTH-074 |  | a payment six numbers behind is credited | `tests/ops.rs`: every_sequence_of_five_low_numbers, long_streams_of_numbers_near | red: overtaken::long_streams_of_numbers_near_the_highest_leave_what_a_list_of_the_numbers_says, overtaken::every_sequence_of_five_low_numbers_leaves_what_a_list_of_the_numbers_says |
| RULES-WIRE-141 |  | 65,536 cents is accepted as an amount | `tests/wire.rs`: at_version_3_a_late_fee_amount_above_65535 | red: at_version_3_a_late_fee_amount_above_65535_is_refused_by_its_name |
| RULES-STMT-063 | C | statement text shows no fee above the first amount | `tests/proof-core.rs`: report_prints_the_statements_of_f0_and_f22 | red: fees::report_prints_the_statements_of_f0_and_f22_as_the_page_has_them |
| RULES-STMT-064 | C | year total goes by the day of the cut | `tests/proof-core.rs`: fees_this_year_adds_up, a_statement_that_is_cut_in_the_year_after | red: fees::a_statement_that_is_cut_in_the_year_after_its_closing_day_counts_in_the_year_of_the_closing_day |
| RULES-STMT-075 | C | year total leaves out this statement | `tests/proof-core.rs`: fees_this_year_adds_up | red: fees::fees_this_year_adds_up_the_fees_of_the_account_by_the_year_of_the_closing_day |
| RULES-STMT-101 | C | year total goes by the due day | `tests/proof-core.rs`: fees_this_year_adds_up | red: fees::fees_this_year_adds_up_the_fees_of_the_account_by_the_year_of_the_closing_day |
| RULES-STMT-103 | C | no `late fee up to` where nothing is due | `tests/proof-core.rs`: report_prints_the_statements_of_f0_and_f22, fees:: | red: fees::a_statement_of_version_3_shows_the_fee_the_total_and_the_greater_amount_before_the_mark, fees::a_finished_run_of_version_3_prints_what_its_files_say_and_the_digest_of_version_1 |
| RULES-INV-002 | C | V2 leaves out the open cycle's fee | `tests/proof-check.rs`: v2_v3_and_v4_add_the_fees | red: late_fees::v2_v3_and_v4_add_the_fees_of_the_statements_and_of_the_open_cycle |
| RULES-INV-003 | C | V3 leaves out the statement's fee | `tests/proof-check.rs`: v2_v3_and_v4_add_the_fees | red: late_fees::v2_v3_and_v4_add_the_fees_of_the_statements_and_of_the_open_cycle |
| RULES-INV-004 | C | V4 leaves out the open cycle's fee | `tests/proof-check.rs`: v2_v3_and_v4_add_the_fees | red: late_fees::v2_v3_and_v4_add_the_fees_of_the_statements_and_of_the_open_cycle |
| RULES-INV-013 | C | V13 passes over ledger byte 57 at version 3 | `tests/proof-check.rs`: v13_leaves_the_fee_bytes_out | red: late_fees::v13_leaves_the_fee_bytes_out_at_version_3_and_v5_and_v18_name_the_field |
| RULES-INV-019 | C | V21 is judged at an unclean barrier | `tests/proof-check.rs`: v14_v15_v16_and_v21_are_judged | red: late_fees::v14_v15_v16_and_v21_are_judged_at_version_3_only_at_a_barrier_known_to_be_clean |
| RULES-INV-030 | C | V19 asks for the floor plus the fee | `tests/proof-check.rs`: v19_requires_a_minimum | red: late_fees::v19_requires_a_minimum_that_contains_the_late_fee_of_the_statement |
| RULES-INV-033 | C | V22 does not look at the fifth owed bit | `tests/proof-check.rs`: v22_expects_the_owed_numbers, an_ignored_payment_out_of_turn | red: overtaken::v22_expects_the_owed_numbers_of_the_payments_before_the_barrier, overtaken::an_ignored_payment_out_of_turn_breaks_v22_and_no_other_invariant |
| RULES-INV-036 | C | V24 looks back over 7 statements | `tests/proof-check.rs`: v24_reads_fee_mark, the_look_back_reaches_six | red: late_fees::v24_reads_fee_mark_minimum_and_the_fees_of_six_statements_before, late_fees::the_look_back_reaches_six_statements_behind_the_twelfth_too |
| RULES-INV-037 | C | V25 without the limit of the missed minimum | `tests/proof-check.rs`: v25_reads_fee_mark | red: late_fees::v25_reads_fee_mark_minimum_and_the_fees_of_the_last_six_statements |
| RULES-INV-038 | C | V24 and V25 are judged at version 2 | `tests/proof-check.rs`: at_version_2_a_fee_byte_breaks_v13_alone, below_version_3_neither | red: late_fees::at_version_2_a_fee_byte_breaks_v13_alone_and_is_named_as_reserved, late_fees::below_version_3_neither_v24_nor_v25_is_evaluated_or_skipped |
| RULES-WIRE-143 | C | default repeat amount 4,000 | `tests/proof-core.rs`: generate_and_run_make_a_stream_of_version_3 | red: fees::generate_and_run_make_a_stream_of_version_3_with_the_default_amounts |
| ENGINE-RUN-036 | C | a manifest of version 4 passes | `src/lib.rs`: a_manifest_of_another_rules_version_is_refused | red: run::inputs::tests::a_manifest_of_another_rules_version_is_refused |
| PROOF-944 | C | a storage call straight after the failed one goes unseen | `tests/proof-errors.rs`: a_program_that_goes_on_with_its_commit, only_a_call_of_the_storage_seam | red: defects::only_a_call_of_the_storage_seam_after_the_failed_one_breaks_the_requirement |
| PROOF-1055 |  | line `fees`: open fees missing from the sum charged | `tests/proof-core.rs`: the_counts_of_version_3_leave, a_run_of_a_worked_example_prints | red: fees::the_counts_of_version_3_leave_the_owed_numbers_out_and_add_the_line_of_the_fees, fees::a_run_of_a_worked_example_prints_the_sums_of_the_page |
| PROOF-1072 |  | a wrong `cycle_late_fee` is not reported | `src/lib.rs`: a_program_that_misses_any_stated_value, each_program_is_held_to_the_worked_examples | red: proof::compare::payments::tests::worked::a_program_that_misses_any_stated_value_by_one_fails_the_case_by_name |
| PROOF-1079 |  | accounts that pay in time are not judged | `src/lib.rs`: one_cent_more_for_a_late_account, each_program_is_held_to_the_fees | red: proof::compare::payments::tests::worked::one_cent_more_for_a_late_account_or_for_one_that_pays_in_time_fails_the_calendar_with_fees, proof::compare::payments::tests::worked::each_program_is_held_to_the_fees_of_the_calendar_by_itself |
| PROOF-1081 |  | the oracle's two versions are not compared | `src/lib.rs`: a_program_that_runs_a_stream_otherwise | red: proof::compare::payments::tests::worked::a_program_that_runs_a_stream_otherwise_at_version_3_fails_the_case_of_the_two_versions |
| PROOF-1179 |  | a mark too many at the end of a line passes | `src/lib.rs`: a_line_with_the_lesser_amount | red: proof::compare::payments::tests::worked::a_line_with_the_lesser_amount_or_without_the_possible_late_fee_or_with_another_end_fails_the_case |

**C** marks a line that the closing lane marked as done in its last marker commit (18 of the 37). Each plant is one changed constant, comparison or branch behind an environment variable, in one build of my clone; the same build without the variable is the baseline. I chose the lines after reading the closing lane's page, which lists its own plants by name, so this choice is not blind. My plant for PROOF-944 is the same as its `P944`, and SETTLE-069b comes from an open point in `out/v3/TODO.md`. The edits are my own.

## The must-not-break list

1. **Engine.** No difference in `crates/`, `conformance/`, `CLAUDE.md`, the Cargo files or anything else outside the card year. `AGENTS.md` did not change. (Script.)
2. **Versions 1 and 2.** (Script, each difference read.)
   - All 15 older fixture files are unchanged; five new texts were added under `fixtures/payments/`.
   - Of 211 long hexadecimal constants (digests and pins) none is gone from any file.
   - 2,503 tests before, 2,786 after. 45 names are gone; each has a successor, renamed or widened to version 3. 120 test bodies changed. Those I read ask for more than before or put 4 for 3 as the unknown version. No older test became ignored.
   - Whether all of these tests pass is for the gate to show.
3. **Synthetic data.** No name of a person, bank, shop or card network and no number of 13 to 19 digits that could be a card stands in the added lines of the four specs files. "Mastercard" stands twice in the README diff, in a sentence that was there before. (Script.)
4. **`BREAKS.md`.** B-001 to B-106 without a gap. (Script.) Version 3 entered B-104 to B-106 and closed B-101. I ran eight reproductions, and each does what its entry says. Fixed, and seen to be fixed: B-089, B-098, B-104. Open, and seen to happen: B-099, B-100. Half closed: B-103 is refused for `epochs.tsv` and still waits for `sp.a`. B-105 and B-106: the planted fault passes the tests at `96abff4b` and is caught at `068c789d`.

## The money

**The model.** `inspect/latefee_model.py` was written from the rules text alone. It agrees with ten accounts I worked by hand over three statements and with the stated cases F0 to F22, except F16, which has two accounts and was not tried (33 checks).

**Against the pipeline.** On the generated set `fees` at `068c789d`, release build: all 624 ledger and statement slots of the last savepoint are equal byte for byte, and all 576 printed statement lines are equal. The hold amounts are taken from the table and not modelled. The stream has 7,301 records and 210 fees, 536,832 cents in all, which is the README's figure: 52 first and 158 repeat, 59 cut to the missed minimum, 37 after a part payment. The oracle agrees with the same run at all 366 savepoints and in both output files (`compare --epochs all`), so model, pipeline and oracle say the same. The stream has **no payment out of turn**, so `fees` says nothing about that part of version 3; `hostile-fees` and the worked cases T1 to T14 do. My model did not run on those streams.

**Against Regulation Z**, 12 CFR Part 1026, eCFR issue of 2026-12-22, fetched on 30 December. 1026.52 has not been amended since 14 May 2024. (Read.)

| Clause | What it asks | The card year | Does the text say so? |
|---|---|---|---|
| 1026.52(b)(1)(ii) | Safe harbour for a late fee: $8. For a smaller issuer $32, and $43 for a repeat: (E) with (A) and (B) | Defaults $30 and $41, with no claim to be the limits of today. Other amounts can be set | Yes: HR-33 and §13 |
| 1026.52(b)(1)(i) | Or an amount based on the issuer's costs | Not modelled | Yes: §13 |
| comment 52(b)(1)(ii)-1.i and 1.i.A | Repeat amount until six complete billing cycles have passed without that violation; a late payment falls in the cycle in which it may first be treated as late | Six statements back, the fee standing in the cycle of the day after the due day | Yes: agrees |
| 1026.52(b)(2)(i)(A), comment 52(b)(2)(i)-1.i to iii | Never above the minimum that was missed, taken whole after a part payment, and not the next minimum | The same | Yes: agrees |
| 1026.52(b)(2)(ii) | One fee for one event | One fee for each missed minimum | Yes: agrees |
| 1026.7(b)(11)(i)(A), comment 7(b)(11)-6 | The same due day every month | Day 1 to 28, fixed for the account | Yes: agrees |
| 1026.7(b)(11)(i)(B), comment 7(b)(11)-4 | The late fee that may come; the highest will do with words such as "up to $8" | `late fee up to`, on every statement | Yes: agrees |
| 1026.7(b)(6)(iii), comment 7(b)(6)-3 | Totals for the period and the year to date, under the heading "Fees" | Both totals, by the year of the closing day; not the form | The totals yes, the form no: finding 2 |
| 1026.7(b)(12) | Repayment warning and estimates | Missing | Yes: §13, the decision on gaps, the README |
| 1026.10(c) | Undo a charge that comes from crediting too late | Not modelled; reaches only a payment more than five numbers behind | Yes: §6.6 |

## What the proof really proves

- **Pipeline against oracle at version 3.** `fees` (366 savepoints), `hostile-fees` (364), 28 fee streams and 17 streams of overtaken payments are compared at every savepoint, with both output files. January at version 3 is in no suite; it was compared by hand, by the coordinator and by me. The year at version 3 was compared at the last savepoint only. The requirement lines I read promise no more, and `RESULTS.md` says it in words for the year. (Read, and the logs of the closing lane.)
- **Mutants** (small wrong changes that a named test must catch). The list has 90. The 38 new ones ran once, at `8bc45d92`: 38 caught. The 52 older ones ran at `e95ce4820f36`, before version 3, and never since. No line and no sentence of the README claims a run of all 90; the README states the split.
- **Kills.** The suite kills one version 3 case, F0. I killed one run of `fees` five times: at the settlement of two days with three and four fees, inside the write of a savepoint, at a payment, and in the middle of an output record. All five landed, and the run ended with the digest of the run without kills.
- **Damaged tables.** `check` on four images with one wrong value each, exit 1 every time, naming the right rule, slot and field: an open fee one cent low (V25), a first amount for a repeat (V24), a minimum without the fee (V19), a reserved byte (V13). The unchanged image passes.

## Figures in README and RESULTS

By script (`inspect/trace_figures.py`), 67 of the 68 figures and output lines added to the two pages stand in the logs of the closing lane. The 68th is a list that the README shortens with "…"; its count, 364, is in the log. The measured revision `78397d16` and `068c789d` differ in the two pages only. My own runs of the three digests that PROOF-757 names (`slice`, `payments`, `fees`) gave exactly the digests the README shows.

## Open points that go on

- The closing lane left items 116, 122 and 123 of `out/vfinal/BACKLOG-NOTES.md` open, and says so in its page. All three are gaps in tests, not in the program: a new sentence in the worked cases that no list holds goes unnoticed; report lines are held to stated text in three cases only; its plants ran against six test programs. My plants add `settle`, `ops` and `wire`.
- **clippy**: the one error, `src/proof/compare/payments/tests.rs:514`, was written on 24 December (`9b7a2730`) and is in `cc/card-year`. (Script: `git blame`.)
- **rustfmt**: the tree was never formatted with it: 375 files differ at `2381b558`, 388 at `068c789d`. Older than version 3.

## Not verified

- The whole test suite: I ran 88 chosen tests without a plant, all green, and have not seen the gate pass.
- The full list of 90 mutants, the scale `long` and the year at version 3: I did not run them and do not plan to.
- The proof, engine and world design texts were read only where a changed line led there, and the oracle's code not at all; I rely on the comparison of its outputs.
- The court orders on the 2024 late fee rule, which §13 relies on.
