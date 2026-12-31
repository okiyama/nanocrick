DO NOT MERGE YET (interim, 30 December 2026). I found no defect in the program. The merge itself needs a repair by hand, and my runs and the full gate have not come through the machine lock.

# Inspection of rules version 3 of the card year (late fees)

Branch `cc/v3-close` at `068c789d`, to go into `cc/card-year` at `9a6985a7`. I wrote none of it. All work was done in clones of my own under `/tmp/claude-1000/s/932045526554/scratchpad/insp/`. Scripts and logs are in `/home/julian/Projects/nanocrick-notes/out/v3/L6/inspect/`.

**How I know a thing** is marked in three ways. *Read*: I read the text or the code. *Script*: a program of mine compared it. *Run*: a program of the card year was run. Up to now nothing of mine is marked *run*: every test and every `card-year` run needs the machine lock, and my turn, queued at 20:57, had 17 others before it at 21:15.

## Blocking

**1. The merge does not go through by itself, and one obvious way of resolving it leaves false sentences.** (Script: `git merge-tree`, and a trial merge in a clone.)

- *Where:* `gym/card-year/README.md`, the paragraph *What was run* and its table; `gym/card-year/RESULTS.md`, the section *Attack runs*. No other file conflicts.
- *Why:* the branch left `cc/card-year` at `2381b558`. Two later commits there (`f8818aa6`, `9a6985a7`) added 22 rows of attack runs at `2381b558f7d5`, with a table row and a paragraph in the README. The branch has none of them.
- *What is wrong if the branch's side is taken:* 22 recorded runs disappear. If only the rows are kept, two sentences of the README are false: "they come from three revisions" (it is four), and "At the two older revisions … the engine overwrites a savepoint image in place" (the engine of `2381b558f7d5` is the one here).
- *Smallest change:* apply `inspect/merge-resolution-on-068c789d.patch`. It is my proposed resolution, as a difference from `068c789d`: it brings back the 22 rows beside the branch's own and puts the two sentences right.

**2. The gate has to pass before the merge.** At 21:15 `gate-068c789d/` held a build log and no `summary.txt`; the gate was waiting for the lock. The gate will have run on `068c789d`, not on the merge result, which differs from it only in the two pages. One test reads the README of the tree: `a_run_of_slice_of_payments_and_of_fees_prints_the_digests_the_readme_shows` in `tests/proof-matrix.rs`. None that I found reads `RESULTS.md` of the tree. That one test has to run once on the merge result; it is in my queued turn, on my resolution.

## Not blocking

| # | Where | What is wrong | How I know | Smallest change |
|---|---|---|---|---|
| 1 | `tests/proof-core/fees.rs`, `report_prints_the_statements_of_f0_and_f22_…` | It is the only test that names RULES-STMT-103. The line also promises the words `late fee up to` on a statement that asks for no payment, and this test has no such statement. Another test of the same file, for PROOF-1170, prints such statements, so the behaviour looks guarded; the name stands at the wrong test | Read; my plant STMT-103 decides | Name RULES-STMT-103 at that other test too |
| 2 | `rules-design.md` §6.4 and §13 | 12 CFR 1026.7(b)(6)(iii) asks that fees be grouped under the heading "Fees" and itemized, with totals that use the term "Fees". The printed line has `late fee` and `fees this year`. The text cites the clause for the two totals and does not name the form among what is left out | Read, against the eCFR | One sentence in "What it leaves out" |
| 3 | `tests/settle/overtaken.rs:322` | RULES-SETTLE-093 is named by a test function in the oracle only; in the pipeline it stands in a comment of a table of cases | Read | None needed; whoever counts lines by script should know it |
| 4 | `RESULTS.md`, *Runs of rules version 3*; `README.md`, *Rules version 3* | The digest `110d6ff5…` of January at version 3 stands in both pages, and I found no log in `out/v3` in which that run was compared with the oracle: no suite has the stream, and the closing lane ran it (numbers 21 and 22 of its list) without a `compare`. The pages say such a thing of the year only | Read: its 30 commands and logs; a search of `out/v3` | One `card-year compare DIR --epochs all` over that run, and a word on it in `RESULTS.md`. It takes seconds and is in my queued turn |

## The plants

I chose 36 lines, with 37 plants: more than the 25 asked for, since they share one build. **All results are pending.**

| Line | C | Plant | Test program | Result |
|---|---|---|---|---|
| RULES-SETTLE-069 |  | looks back over 5 statements, not 6 | `tests/settle.rs`: the_repeat_amount_applies_exactly_when | pending |
| RULES-SETTLE-069 |  | the same, from the 13th cycle on only | `tests/settle.rs`: fees:: | pending |
| RULES-SETTLE-072 |  | limit is the unpaid part of the minimum | `tests/settle.rs`: f6_one_cent_short_costs, a_partial_payment_lowers_no_fee | pending |
| RULES-SETTLE-073 |  | a payment of exactly the minimum misses it | `tests/settle.rs`: f8_a_payment_one_second_before, f13_a_payment_of_the_minimum, a_partial_payment_lowers_no_fee | pending |
| RULES-SETTLE-074 |  | a second charge one day later | `tests/settle.rs`: one_statement_brings_one_fee | pending |
| RULES-SETTLE-075 |  | a late payment that reaches the minimum takes the fee back | `tests/settle.rs`: f9_a_payment_on_the_second, one_statement_brings_one_fee | pending |
| RULES-SETTLE-091 |  | a missed-payment mark counts as an earlier fee | `tests/settle.rs`: f14_a_first_amount_of_zero, f20_with_a_repeat_amount_of_zero, an_amount_of_zero_charges_nothing | pending |
| RULES-SETTLE-092 |  | a settlement step clears the owed numbers | `tests/settle.rs`: a_step_credits_43_bits, owed_numbers_survive_a_due_test | pending |
| RULES-SETTLE-093 |  | payments are credited after the due test | `tests/settle.rs`: t6b_an_overtaken_payment, t6a_an_overtaken_payment | pending |
| RULES-STMT-059 |  | minimum is the floor plus the fee | `tests/settle.rs`: the_minimum_payment_of_version_3 | pending |
| RULES-STMT-061 |  | the fee stays on the ledger after the statement is cut | `tests/settle.rs`: f12_a_fee_charged_in_the_step, f17_a_step_that_closes_two | pending |
| RULES-AUTH-056 |  | a payment five numbers behind is lost | `tests/ops.rs`: every_sequence_of_five_low_numbers, long_streams_of_numbers_near | pending |
| RULES-AUTH-074 |  | a payment six numbers behind is credited | `tests/ops.rs`: every_sequence_of_five_low_numbers, long_streams_of_numbers_near | pending |
| RULES-WIRE-141 |  | 65,536 cents is accepted as an amount | `tests/wire.rs`: at_version_3_a_late_fee_amount_above_65535 | pending |
| RULES-STMT-063 | C | statement text shows no fee above the first amount | `tests/proof-core.rs`: report_prints_the_statements_of_f0_and_f22 | pending |
| RULES-STMT-064 | C | year total goes by the day of the cut | `tests/proof-core.rs`: fees_this_year_adds_up, a_statement_that_is_cut_in_the_year_after | pending |
| RULES-STMT-075 | C | year total leaves out this statement | `tests/proof-core.rs`: fees_this_year_adds_up | pending |
| RULES-STMT-101 | C | year total goes by the due day | `tests/proof-core.rs`: fees_this_year_adds_up | pending |
| RULES-STMT-103 | C | no `late fee up to` where nothing is due | `tests/proof-core.rs`: report_prints_the_statements_of_f0_and_f22, fees:: | pending |
| RULES-INV-002 | C | V2 leaves out the open cycle's fee | `tests/proof-check.rs`: v2_v3_and_v4_add_the_fees | pending |
| RULES-INV-003 | C | V3 leaves out the statement's fee | `tests/proof-check.rs`: v2_v3_and_v4_add_the_fees | pending |
| RULES-INV-004 | C | V4 leaves out the open cycle's fee | `tests/proof-check.rs`: v2_v3_and_v4_add_the_fees | pending |
| RULES-INV-013 | C | V13 passes over ledger byte 57 at version 3 | `tests/proof-check.rs`: v13_leaves_the_fee_bytes_out | pending |
| RULES-INV-019 | C | V21 is judged at an unclean barrier | `tests/proof-check.rs`: v14_v15_v16_and_v21_are_judged | pending |
| RULES-INV-030 | C | V19 asks for the floor plus the fee | `tests/proof-check.rs`: v19_requires_a_minimum | pending |
| RULES-INV-033 | C | V22 does not look at the fifth owed bit | `tests/proof-check.rs`: v22_expects_the_owed_numbers, an_ignored_payment_out_of_turn | pending |
| RULES-INV-036 | C | V24 looks back over 7 statements | `tests/proof-check.rs`: v24_reads_fee_mark, the_look_back_reaches_six | pending |
| RULES-INV-037 | C | V25 without the limit of the missed minimum | `tests/proof-check.rs`: v25_reads_fee_mark | pending |
| RULES-INV-038 | C | V24 and V25 are judged at version 2 | `tests/proof-check.rs`: at_version_2_a_fee_byte_breaks_v13_alone, below_version_3_neither | pending |
| RULES-WIRE-143 | C | default repeat amount 4,000 | `tests/proof-core.rs`: generate_and_run_make_a_stream_of_version_3 | pending |
| ENGINE-RUN-036 | C | a manifest of version 4 passes | `src/lib.rs`: a_manifest_of_another_rules_version_is_refused | pending |
| PROOF-944 | C | a storage call straight after the failed one goes unseen | `tests/proof-errors.rs`: a_program_that_goes_on_with_its_commit, only_a_call_of_the_storage_seam | pending |
| PROOF-1055 |  | line `fees`: open fees missing from the sum charged | `tests/proof-core.rs`: the_counts_of_version_3_leave, a_run_of_a_worked_example_prints | pending |
| PROOF-1072 |  | a wrong `cycle_late_fee` is not reported | `src/lib.rs`: a_program_that_misses_any_stated_value, each_program_is_held_to_the_worked_examples | pending |
| PROOF-1079 |  | accounts that pay in time are not judged | `src/lib.rs`: one_cent_more_for_a_late_account, each_program_is_held_to_the_fees | pending |
| PROOF-1081 |  | the oracle's two versions are not compared | `src/lib.rs`: a_program_that_runs_a_stream_otherwise | pending |
| PROOF-1179 |  | a mark too many at the end of a line passes | `src/lib.rs`: a_line_with_the_lesser_amount | pending |

**C** marks a line that the closing lane marked as done in its last marker commit (18 of the 37). Each plant is one changed constant, comparison or branch behind an environment variable, in one build of my clone; the same build without the variable is the baseline. I chose the lines after reading the closing lane's page, which lists its own plants by name, so this choice is not blind. My plant for PROOF-944 is the same as its `P944`, and SETTLE-069b comes from an open point in `out/v3/TODO.md`. The edits are my own.

## The must-not-break list

1. **Engine.** No difference in `crates/`, `conformance/`, `CLAUDE.md`, the Cargo files or anything else outside the card year. `AGENTS.md` did not change. (Script.)
2. **Versions 1 and 2.** (Script, each difference read.)
   - All 15 older fixture files are unchanged; five new texts were added under `fixtures/payments/`.
   - Of 211 long hexadecimal constants (digests and pins) none is gone from any file.
   - 2,503 tests before, 2,786 after. 45 names are gone; each has a successor, renamed or widened to version 3. 120 test bodies changed. Those I read ask for more than before or put 4 for 3 as the unknown version. No older test became ignored.
   - Whether these tests pass is for the gate to show.
3. **Synthetic data.** No name of a person, bank, shop or card network and no number of 13 to 19 digits that could be a card stands in the added lines of the four specs files. "Mastercard" stands twice in the README diff, in a sentence that was there before. (Script.)
4. **`BREAKS.md`.** B-001 to B-106 without a gap. (Script.) Version 3 entered B-104 to B-106 and closed B-101. Reproductions of B-089, B-098, B-099, B-100, B-103, B-104, B-105 and B-106 are written (`inspect/breaks.sh`) and **pending**; B-105 and B-106 are tried at `96abff4b`, where they are said to happen, and here.

## The money

**The model.** `inspect/latefee_model.py` was written from the rules text alone. It agrees with ten accounts I worked by hand over three statements and with the stated cases F0 to F22, except F16, which has two accounts and was not tried (33 checks).

**Against the pipeline, on an older stream.** I tried my driver on a copy of the `fees` run that an earlier inspector left (made on 29 December, at another revision). All 624 ledger and statement slots of the last savepoint are equal byte for byte; the hold amounts are taken from the table and not modelled. The stream has 7,301 records and 210 fees, 536,832 cents in all: 52 first and 158 repeat, 59 cut to the missed minimum, 37 after a part payment. That is the README's figure. The stream has **no payment out of turn**, so `fees` says nothing about that part of version 3; `hostile-fees` and the worked cases T1 to T14 do. The run at `068c789d` is **pending**.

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

- **Pipeline against oracle at version 3.** `fees` (366 savepoints), `hostile-fees` (364), 28 fee streams and 17 streams of overtaken payments are compared at every savepoint, with both output files. January at version 3 is in no suite and was not compared at all: finding 4. The year at version 3 was compared at the last savepoint only. The requirement lines I read promise no more, and `RESULTS.md` says it in words for the year. (Read, and the logs of the closing lane.)
- **Mutants** (small wrong changes that a named test must catch). The list has 90. The 38 new ones ran once, at `8bc45d92`: 38 caught. The 52 older ones ran at `e95ce4820f36`, before version 3, and never since. No line and no sentence of the README claims a run of all 90; the README states the split.
- **Kills.** The suite kills one version 3 case, F0. Five kills of my own on `fees` are **pending**: at the settlement of two days with many fees, inside the write of a savepoint, at a payment, and in the middle of an output record.
- **Damaged tables.** Four tables with one wrong value each, and one unchanged, are made by `inspect/fees_driver.py` for the checker; **pending**.

## Figures in README and RESULTS

By script (`inspect/trace_figures.py`), 67 of the 68 figures and output lines added to the two pages stand in the logs of the closing lane. The 68th is a list that the README shortens with "…"; its count, 364, is in the log. The measured revision `78397d16` and `068c789d` differ in the two pages only. My own runs of the three digests that PROOF-757 names (`slice`, `payments`, `fees`) are **pending**.

## Open points that go on

- The closing lane left items 116, 122 and 123 of `out/vfinal/BACKLOG-NOTES.md` open, and says so in its page. All three are gaps in tests, not in the program: a new sentence in the worked cases that no list holds goes unnoticed; report lines are held to stated text in three cases only; its plants ran against six test programs. My plants add `settle`, `ops` and `wire`.
- **clippy**: the one error, `src/proof/compare/payments/tests.rs:514`, was written on 24 December (`9b7a2730`) and is in `cc/card-year`. (Script: `git blame`.)
- **rustfmt**: the tree was never formatted with it: 375 files differ at `2381b558`, 388 at `068c789d`. Older than version 3.

## Not verified

- Everything marked pending. No test has been run by me, and I have not seen the gate pass.
- The full list of 90 mutants, the scale `long` and the year at version 3: I did not run them and do not plan to.
- The proof, engine and world design texts were read only where a changed line led there, and the oracle's code not at all; I rely on the comparison of its outputs.
- The court orders on the 2024 late fee rule, which §13 relies on.

## To finish

The queued turn runs `/tmp/claude-1000/s/932045526554/scratchpad/insp/turn1.sh` once, whichever of its two queued calls gets the lock first, and copies its log to `inspect/turn1.log`. Plant results go to `inspect/plants-run.tsv`; `inspect/plant_table.py` prints the table above from them.
