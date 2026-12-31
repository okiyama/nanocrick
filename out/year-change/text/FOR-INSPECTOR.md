# The change of rules version in a running year, completed: for the inspector

Branch `cc/year-change-text`, base `cc/v6-text` at `792f11d5`, first head `a4af7ff3`, head after the fix round `14d2f2ed`, after the second look `79daa218`, not pushed. Worktree `/home/julian/Projects/nanocrick-year-change-text`. Documents and Python only: `docs/intent/gym/card-year/` and `gym/card-year/third-model/`. Source: `docs/intent/gym/card-year/decisions/year-change.md` on `cc/sk-standin-complete` at `28d74d6b`.

**Where my reading differs from the rulings or the source**

1. **The levelling writes `window_next`, not "at least" it** (rulings) or "the greater of the two" (source). Before the first TICK `network_next` can never be above `window_next`, so these are one rule. The source's planted defect "lowered to `window_next`" can therefore be caught by nothing, and it is not in my list.
2. **"The first step of the second part" is the first accepted TICK, effective or ignored**, as in the source's option B4. The rulings page says "step", and tied to an effective TICK the levelling would never happen after an ignored one (J09).
3. **"Levelling at every TICK" is no defect that can be caught by itself.** The source lists it as one. A program that does it and loses nothing has the right bytes. It is found only together with a planted loss of the number, and the design says so.
4. **VS1 has a bound in the rules** (a CHECKPOINT between `E` and the first TICK). The source says that it holds as it stands, which is true of every stream a program accepts. The rules define every stream, so the line would be false without the bound.
5. **Three run parameters, not two:** the oracle needs the tag of the first part as well, because the tag stands in the table.

No byte, record kind, response code or rules version was needed.

Read in this order: `rules/year-change-design.md`, `rules/year-change-examples.md` (J02, J04, J06, J09, J12, J19, J24, J25, J29), `rules/mid-year-rule-specs.md` from `SWITCH-054`, `decisions/year-change.md`; then engine §5.8, world §4.10 and §6.4, proof §2.4 and §9.9.

## What was run in the first round, at `a4af7ff3`

The counts of the fix round are in *Fix round*.

Python 3, on 30 December, on a busy machine (load above 40), so times mean nothing. **No Rust was run by me.**

| Command (in `gym/card-year/third-model/year-change/`) | Result |
|---|---|
| `change_check.py examples` | both models equal the hand-worked values on 30 of 30 examples, 999 values each, as stated in `change_examples.py` |
| `change_check.py raised` | 363 numbers in the state rows raised by one, one at a time: 0 not noticed |
| `change_check.py compare 1000` | 0 differences, 0 violated invariants; 232,089 records, 67,876 restarts (both models, every barrier). Run as three ranges, seeds 0 to 499, 500 to 749 and 750 to 999. 800 streams 5 to 6, 200 streams 4 to 5. The first TICK levels an account in 536, in 207 of them it is an ignored one. A late request stands in the stretch in 481. A witness at `E`: 774 of the 5 to 6, 39 of the 4 to 5. Compared with the whole year: 396 and 161. `SWITCH-067` to `-070` are judged on every stream that they speak of |
| `change_check.py misreadings 120` (in two parts) | 49 of 49 planted misreadings show on a stream and break at least one example. A plant is followed until 12 streams differ. The rarest, the late fee of the running cycle lost at `E`, shows on 1 of 120. Eight pass every invariant; they are named in the design, §10, and pinned in the script |
| `change_check.py every 200` | A program that loses the number at each restart is found in J24, in 103 of 120 streams of any order and in 38 of 50 well-formed years. With "every TICK levels" it is found in 0 of 50 well-formed years, and not in J24. A program that loses nothing and levels at every TICK differs nowhere |
| `change_check.py vectors` | 80 vectors, 0 differences: 68 of 5 to 6, 12 of 4 to 5; 11,117 records |
| `change_world.py` | the manifest of `limits` equals the values in the tests of `cc/v5`. For the three changed years the first part is byte for byte the stream of the older version; positions, floors and digests as in world §4.10 and proof §3 |
| `change_docs.py lines` | 2,899 lines, 122 new: ids unique, every cited id exists, every new id cited by a design document, one "shall" each, all `[ ]`, no network named |
| `change_docs.py bounded 792f11d5` | 2,777 old lines compared: 21 with other words, all named in the script; no marker changed, none lost |
| `change_docs.py facts`, `planted` | 200 numbers and names at 73 places agree; changed one at a time, 0 not noticed |
| in `../stand-in/`: `standin_check.py examples`, `vectors`, `standin_docs.py facts`, `standin_world.py` | as on version 6's page after my one line there: 72 of 72, 100 vectors, 1,102 numbers; it runs to its end with the stream of `standin` unchanged |

The checks of the directories (J29, J30) exist once, in `change_dirs.py`; only the runs in them come from both models. So "both models agree" says less there than for J01 to J26. The same holds for the manifest writer.

**Mistakes that these runs found in my own work**

- `compare` reported two violations of `STANDIN-085` (seeds 233 and 243). The rule was right: my judge did not count clearings that came too late in the *first* part. Corrected, and the whole run repeated.
- The misreading "the new rules begin at the CHECKPOINT after `E`" showed on no stream, because I restarted every planted model at `E`, and the restart itself put it right. Each is now also run without a restart.
- Two misreadings broke no example: the number of approvals is not compared in the stretch, and the term of a hold begins again at `E`. J12 has a second account now, and in J16 the change stands two days after the confirmation.
- The epoch of `changed-limits` was 183. It has no late fee of the running cycle at `E`, which `PROOF-1398` asks for. I moved the epoch to 197 and kept the floor.

## Fix round

Answer to `../text-inspect/INSPECT.md`. I read it in full and checked each finding against the documents, or by running it, before I took it. All eleven were right. No rule of an account or of the network changed; one new line of the rules leaf refuses a third version in one year.

### B1: old lines that contradicted new ones

Found as reported. The proof leaf now begins with a paragraph that says what a *successor manifest* and an *ordinary* one are, and that "the rules version of the manifest" means `predecessor_rules_version` for the image of `E`. That one sentence covers every line that judges an image by the manifest's version (PROOF-186, 586 to 590, 644, 1052 to 1057, 1171, 1174, 1194 to 1200, 1240 to 1243, 1270, 1271, 1342, 1343, 1346, 1348, 1376). 24 more lines are bounded. An `[x]` line is only narrowed to an ordinary manifest, because the program knows no other: what holds under a successor manifest stands in a new `[ ]` line. **No test was changed or run.** Every test below makes ordinary manifests, so each still holds what the bounded line says; each line needs a sister test when the new form is built. Paths are below the card-year crate.

| Bounded line | Now speaks of | What holds under a successor | Tests of the line, untouched |
|---|---|---|---|
| PROOF-221 `[x]` | an ordinary manifest | PROOF-1421: from `change_epoch` on, the number below it printed, exit 0 | `src/proof/compare/tests.rs` `all_compares_every_barrier_in_ascending_order_and_equal_outputs_pass`; `tests/proof-compare.rs` `a_finished_run_of_a_clean_and_of_a_hostile_stream_agrees_with_the_oracle_at_every_barrier` |
| PROOF-061 `[x]` | a directory without a successor | PROOF-1388: 64 | `tests/proof-core/pipeline.rs` `a_fresh_run_of_a_directory_that_holds_nothing_makes_the_stream_like_a_plain_one`, `a_fresh_run_begins_at_record_0_with_nothing_of_the_earlier_one_left` |
| PROOF-065 `[x]` | an ordinary manifest | ENGINE-RUN-249: refused | `tests/proof-core/checks.rs` `an_epoch_line_without_an_image_is_refused_and_sinks_without_an_epoch_line_are_not`; `pipeline.rs` `sinks_left_by_a_kill_before_the_first_commit_do_not_stop_the_next_run` |
| PROOF-995 `[x]` | an ordinary manifest | PROOF-1388 | `tests/proof-core/directory.rs` `a_fresh_run_removes_every_file_that_a_killed_command_can_leave`, `a_comparison_killed_early_or_late_never_stands_in_the_way_of_a_fresh_run` |
| PROOF-056 `[x]` | the message under an ordinary manifest | PROOF-1424: names `succeed` | `checks.rs` `an_epoch_line_without_an_image_is_refused_...`; `pipeline.rs` `a_refused_run_names_its_reason_last_and_leaves_every_file_as_it_was` |
| PROOF-057 `[x]` | the same | PROOF-1424 | `checks.rs` `only_the_error_of_an_untagged_image_gains_the_way_to_start_over`; `pipeline.rs` `a_refused_run_names_...` |
| PROOF-994 `[x]` | the same | PROOF-1424 | `order.rs` `of_any_two_conditions_the_earlier_one_of_the_design_is_what_the_command_says`; `directory.rs` `a_file_changed_after_the_digest_was_made_and_before_it_is_printed_costs_the_digest`; `pipeline.rs` `a_directory_without_one_newest_valid_image_is_refused_alike_by_export_check_and_report`, `export_check_and_report_make_the_first_refusal_of_one_order`; `files.rs` `export_refuses_a_directory_marked_as_changed_once_it_has_found_an_image` |
| PROOF-1021 `[x]` | the same | PROOF-1424 | `tests/proof-check.rs` `check_and_report_refuse_an_image_that_nothing_shows_to_be_the_last_recorded_state`; `files.rs` `export_refuses_an_image_that_is_not_the_last_recorded_state_and_leaves_the_earlier_export` |
| PROOF-194 `[x]` | an ordinary manifest | PROOF-1422: counts from `change_epoch` | `tests/proof-check.rs` `run_checks_every_epoch_it_commits_and_says_so_when_it_committed_none`; `tests/proof-kill.rs` `a_checked_run_names_every_invariant_it_evaluated_at_fewer_epochs_than_it_checked_and_a_kill_run_over_all_its_lives` |
| PROOF-195 `[x]` * | the same | PROOF-1422 | `tests/proof-check.rs`, the same test; `src/proof/parent/tests.rs` `a_kill_run_whose_lives_reported_fewer_epochs_than_the_stream_has_is_incomplete_and_keeps_its_directories` |
| PROOF-425 `[x]` | the same | PROOF-1423 | `pipeline.rs` `a_restored_epoch_is_copied_and_epochs_of_the_past_make_the_run_incomplete` |
| PROOF-427 `[x]` * | the same | PROOF-1422, 1423 | `files.rs` `the_text_of_a_run_has_the_lines_of_the_design_in_their_order_and_form`; `pipeline.rs` `a_finished_run_exits_0_and_its_text_is_what_its_files_say` |
| PROOF-429, 983 `[x]` * | `--fresh` under an ordinary manifest | PROOF-1388 | `directory.rs` `a_fresh_run_refuses_what_no_command_of_this_program_makes_and_removes_nothing` (both), `a_fresh_run_removes_every_file_...` (983); `versions.rs` `a_command_removes_nothing_before_it_refuses_a_manifest_that_gives_no_run_constants`, `pipeline.rs` `a_fresh_run_that_is_refused_has_removed_nothing`, `tests/limits.rs` `a_fresh_start_whose_memory_or_threads_cannot_be_had_removes_nothing` (429) |
| ENGINE-RUN-071 `[x]` | an ordinary manifest | ENGINE-RUN-249 | `tests/run-start.rs` `without_an_image_the_stream_runs_from_the_start_and_the_sinks_hold_only_this_run` |
| ENGINE-RUN-056 `[x]` * | the message under an ordinary manifest | ENGINE-RUN-253 | `src/run/images_tests.rs` `an_image_without_a_tag_is_untagged_and_the_message_says_to_start_over_from_the_first_record`; `tests/run-assemble.rs` `check_images_answers_for_the_manifest_with_the_names_and_exit_codes_of_the_leaf` |
| WORLD-088, 212 `[x]` (212 *) | an ordinary manifest | WORLD-556: 64 | `src/world/files/tests.rs` `a_target_with_the_requested_stream_is_done_without_a_look_at_its_counts_or_slot_plan`; `tests/world-params.rs` `generate_again_succeeds_and_changes_nothing_even_when_the_manifests_counts_are_wrong`, `a_manifest_whose_versions_counts_or_slot_plan_do_not_add_up_is_read_as_it_stands` (212); `world-params/pay.rs` `generate_keeps_a_finished_stream_of_the_requested_rules_version_be_it_1_2_3_or_4` |
| WORLD-091 `[x]` | an ordinary manifest | WORLD-539, 540 | `tests/world-params.rs` `the_default_worlds_manifest_is_written_as_the_design_prints_it`, `a_derived_manifest_continues_with_its_further_lines_and_is_read_back`, and the four tests of the texts of versions 2 to 4 in `world-params/pay.rs`, `fees.rs`, `holds.rs` |
| WORLD-222 `[x]` * | an ordinary manifest | §4.10: the model that knows of the change | `tests/world-params.rs` `the_expected_approvals_are_the_egress_records_the_oracle_gives_for_the_finished_file` |
| PROOF-174, 1341, 1344, 1345 `[ ]` | every image but that of `E` | PROOF-1390 | none yet |

\* Sibling that the inspection did not list.

**Three of the lines he names are not bounded: PROOF-471, 561, 562.** They speak of *requested* epochs that have no `epoch` line, and that stays true of both forms. PROOF-1421 now says what `all` requests in a second directory. So `compare second --epochs all` has one answer: 0 when nothing differs. A `LIST` that names an epoch before `change_epoch` has one too: 2, with the epoch named. Tests, untouched: `compare_cmd/tests.rs` `an_epoch_that_was_not_committed_is_unavailable_and_no_failure`; `compare/tests.rs` `an_epoch_the_run_did_not_commit_is_named_and_the_others_are_still_compared`, `a_damaged_sink_is_found_although_a_requested_epoch_was_not_committed`, `an_epoch_that_was_not_committed_is_named_also_when_a_later_epoch_or_a_sink_differs`, `..._when_an_earlier_epoch_differs`.

**Search for siblings, by reading.** Every PROOF line below 1378 that speaks of a manifest, a savepoint, an image, an epoch, `--fresh`, `--apply-rules`, record 0, the barrier list or `compare` (about 490); every ENGINE-RUN line below 235; every WORLD line on manifests, `generate`, `mutate`, `check` and target directories; SWITCH-001 to 053. Found: the lines with a star, and two of my own that disagreed with old ones: WORLD-550 and 553 said 64 where WORLD-195 and 132 say 65 for a base that cannot be used; they say 65 now. Looked at and true of both forms: PROOF-023, 024, 026, 030 to 032, 038 to 040, 046, 048, 050 to 055, 058 to 060, 062 to 064, 066, 067, 070, 082 to 137, 216, 219, 222, 422, 424, 430, 431, 472 to 476, 484, 533 to 538, 541, 571, 572, 646, 723, 730 to 739, 747, 981, 984 to 987, 996, 1000 to 1005, 1245 to 1253; ENGINE-RUN-045, 048, 055, 112, 124, 127, 137, 144 to 149, 162 to 164, 193, 194, 201, 206, 211 to 224, 227, 232 to 234; WORLD-083 to 087, 089, 131, 132, 195, 227 to 233. SWITCH-001 to 053 speak of a changed run, which has an ordinary manifest by definition.

### N1 to N10

| # | Done |
|---|---|
| N1 | **Fixed.** I ran his case and it is as he says. Rules §5.2, the decision document (K4 and the chosen option), claim 2 and forks 1 and 2 of this page now say what is kept: every limit. J31 shows both directions, by funds and by the network's sum |
| N2 | **Fixed.** ENGINE-RUN-246 and engine §5.8 compare both counts of the header; `change_dirs.py` does it; two rows of J29 for the header and one for the line `change_egress_records` |
| N3 | **Fixed** in `card-year-design.md`, proof §9.9 and §13 (R4), the decision document and the table of rules §8 |
| N4 | **Fixed.** HR-X1 to HR-X5. HR-Y belongs to payments completed. Renamed in the documents, the scripts and my notes; a search finds no `HR-Y` on the branch. Requirement ids are as they were |
| N5 | **Fixed.** Rules §6 and HR-X4 say "after the first accepted TICK", for both pairs; a row of J30 |
| N6 | **Refused as a way to go on.** A year changes once. SWITCH-093 forbids it, and PROOF-1427 has `succeed` read the first run's `epochs.tsv`: an `applied` line is 65 `CARD-E-PREDECESSOR`; a `changed` or malformed one has the codes it has for every command |
| N7 | **Fixed.** PROOF-1425 gives the order of refusals. Finished first run: 65, by `offered_change`, before the world leaf is asked (ENGINE-RUN-238, 239). WORLD-547: 64. Missing `FIRST`: 66. Other generator version: 64 (PROOF-1381). After a refusal `SECOND` is not made (PROOF-1426) |
| N8 | **Fixed**, see the next section |
| N9 | **Text fixed, the further invariant refused.** Rules §10 names where the two are stopped. An invariant on the tag would only repeat PROOF-537, which `check`, `report` and `compare` apply to every image they read |
| N10 | **Fixed.** ENGINE-TICK-050 names the image of `E` alone; SWITCH-063 says what leaves sum and count alone; rules §9 says why VS1 is not asked at `E`; world §4.10 has the sentence on counting days; rows in J29 and J30 |

**His gaps in the evidence.** New examples: J32 (a damaged request and a damaged TICK in the stretch) and J33 (entry 15 of the log). Three new misreadings are planted for them. The streams now hold damaged late requests and TICKs, so the first two show on streams too. The third shows on no seeded stream, only in J33, and the script names it as such. "A rejected TICK levels" passes every invariant, so rules §10 lists **nine** silent misreadings, not eight. `change_check.py tables` plants a wrong `network_next` in the stretch (reported as VS1) and at `E` (reported as V13); PROOF-1428 asks the same of the program. `change_world.py` tries the first limit on day `E − 1` (accepted) and `E − 2` (refused). `facts` also reads the code names with their exit codes and "open or not" in the levelling lines. Left open: no generated year has a request at the very instant of `E`; and `facts` still sees only what it lists.

### The table "which versions a year may change between"

Condition 4 was too strict as I had it. It now asks that every *value that can stand at `E`* means the same in the newer version. Rules §3 also tells *possible* (the conditions hold) from *offered* (streams, a comparison and planted faults exist). With that the rule gives each text's own answer:

| Area | By the rule | Its own text |
|---|---|---|
| Accounts opened during the year (**was missing**) | no: condition 3. A 0 for the day of opening says "not yet known" | no, for that reason, although no kind of slot is added |
| Stand-in completed (**was "no"**) | only with a rule for an outage that spans the change, not offered: the count is 0 at a barrier directly after a step that closed a day, but there it would also say that no block of silent days is running | possible there, not offered; an outage that spans the change starts again on day 1, and the checker VS10 has to know of the change |
| Tokens (**was "to be judged"**) | possible, not offered: 0 says that no token was issued | could be defined, not offered |
| Kinds of authorization | possible, not offered | the same |
| Limits on how a card is entered | no: approvals of the first part lack their mark | could be defined with rules for that, refused. The reason is now stated in both |
| 2 to 3 | no: the reason is condition 3, not 4 | none |

Sentences in other texts that are untrue once this lands, because they know only the pair 4 to 5, found by a search of all `cc/*-text` branches (files below `docs/intent/gym/card-year/`):

| Sentence | Branches |
|---|---|
| `rules/approval-parts-design.md:25`, "The one change of version inside a run that these rules define is that from 4 to 5" | `cc/v7-text`, and copies on `v8`, `v9`, `v11`, `v14`, `acq`, `cb`, `changes`, `openings`, `pay`, `rate`, `statement`; on `v13` it is line 26 |
| `rules/interest-design.md:26`, the same | `cc/v8-text`, and copies on `v11`, `cb`, `pay`, `rate`, `statement` |
| `rules/refunds-design.md:24`, "The change inside a run that … defines, from 4 to 5" | `cc/v9-text`, a copy on `acq`; on `v14` it is line 25 |
| `rules/tokens-design.md:286` | `cc/v12-text`, and copies on `entry`, `numbers` |
| `rules/entry-limits-design.md:274`, "whose only pairs are 4 under 5" | `cc/entry-text` |
| `rules/account-openings-design.md:153`, "like every other but that from 4 to 5" | `cc/openings-text` |
| `rules/account-changes-design.md:236`, the same | `cc/changes-text` |
| `rules/stand-in-complete-design.md:302` | `cc/standin2-text` |
| `decisions/authorization-kinds.md:126` | `cc/v13-text` |
| `decisions/stand-in.md:84`, a change from 5 to 6 "would need a conversion, or a weaker invariant" | `cc/v6-text`, and copies on `v12`, `entry`, `fop`, `numbers`, `standin2`. Corrected on this branch |

Those that say "none to or from version N" stay true. I changed none of them.

### Item 4: the later commit of `cc/v6-text`

There is one, `0228d4dd`. It changes PROOF-1346, a paragraph of proof §8, row R6 of proof §13 and `standin_docs.py`. **None is a line I bound.** PROOF-1346 is touched only through the new paragraph at the head of the proof leaf. Not merged.

### Counts of the fix round

On a machine with a load above 50. **No Rust was run by me, and no Rust file changed.**

| Command | Result |
|---|---|
| `change_check.py examples` | 33 of 33, 1,159 values in each model |
| `raised` | 409 numbers, 0 not noticed |
| `compare`, seeds 0 to 999 in three ranges | 1,000 streams (800 of 5 to 6, 200 of 4 to 5), 0 differences, 0 violated invariants; 232,481 records, 67,876 restarts; a late request in the stretch in 515; compared with the whole year 396 and 161 |
| `misreadings 120` (two parts) | 52 of 52 break an example; 51 of them show on a stream too, and the last (entry 15 of the log) on none, as the script states. Nine pass every invariant |
| `every 200` | as in the first round: J24, 103 of 120, 38 of 50; with every TICK levelling 0 of 50 well-formed years |
| `tables` | 2 of 2 planted tables reported by the invariant expected |
| `vectors` | 80 (69 of 5 to 6, 11 of 4 to 5), 10,776 records, 0 differences; written anew, because the streams changed |
| `change_world.py` | ran to its end; the first parts are byte for byte those of the older version; the two edge days as stated |
| `change_docs.py lines` | 2,911 lines, 134 of this landing, no complaint |
| `change_docs.py bounded 792f11d5` | 2,777 old lines, 45 with other words, no marker changed, none lost |
| `change_docs.py facts`, `planted` | 319 numbers and names at 130 places agree; changed one at a time, 0 not noticed |
| in `../stand-in/`: `standin_check.py examples`, `vectors`; `standin_docs.py facts`; `standin_world.py` | 72 of 72; 100, 0 differences; 1,102 at 412 places; the last ran to its end with exit 0 |

**Passages that Rust tests read.** Both are byte for byte the base's: the table of proof §6.6 (`tests/proof-errors.rs`) and the world lines of scale `release` (`tests/proof-core/versions.rs`).

## Second look

Answer to the section of that name in `INSPECT.md`. All four points were right.

| # | Done |
|---|---|
| S1 | The row of stand-in completed says "only with a rule for an outage that spans the change; not offered", with the two things such a rule has to say. The closing sentence counts two later areas that could be as planned, and this one with a rule |
| S2 | `SWITCH-093` is named in rules §3 and engine §5.8, which says that `offered_change` does not see it and that the command refuses it before. Two rows in J30. A `FIRST` without `epochs.tsv` is refused with 65 `CARD-E-PREDECESSOR` (PROOF-1430, the one new line): nothing says which version its lives applied. PROOF-1411 and -1425 follow |
| S3 | The list above is complete by search, and longer than reported: `approval-parts-design.md:25` stands on 13 branches |
| S4 | PROOF-1424 now keeps every way out of the ordinary message, "restoring the images" and `card-year run` among them, and only puts `succeed` in the place of `run --fresh` |

**Errors in prose.** `change_docs.py lines` now also reads `change_outcomes.txt`. For each of the 180 new or bounded lines it holds, in their order, the exit codes, code names, commands, names of the ten lines, the verb after "shall" and each negation. I planted twelve errors in the lines, four of them the ones the inspection describes: 9 are noticed, those four among them.

**Guarded by reading alone:** *conditions* and what a line speaks of, as long as no code, name or negation changes. The three plants that went unseen are of this kind: "at most" for "at least" (SWITCH-072), "up to" for "from" `change_epoch` (PROOF-1423), `SECOND` for `FIRST` before the same code (PROOF-1425). So is the prose of the design documents. And the list is a second copy that I compared with the design by eye: it notices a later slip, not a wrong agreement.

**Run again:** `examples` 33 of 33, 1,161 values in both models; `lines` 2,912 and 135; `bounded` 2,777 and 45; `facts` 321 at 131 places; `planted` 0 not noticed. Models and streams are unchanged and were not run again. No Rust was run or changed.

## What the task asked to get right

| # | Asked | Where |
|---|---|---|
| 1 | Nothing recorded moves; old form told from new | The first line of a manifest: `format = 1` is ordinary and keeps every byte, `format = 2` is a successor (rules §1, `SWITCH-054`; world §6.4, `WORLD-541`, `-542`). The writer gives for `limits` at version 5 the `ingress_sha256` and the identity that the tests of `cc/v5` pin (`tests/world-gen/limits.rs:73`, `:74`) |
| 2 | The successor manifest | Ten lines, world §6.4; written last, by `succeed`, proof §2.4; what a start refuses, engine §5.8 and J29 (33 rows); what the command refuses, J30 (15 rows). The forgery of finding 5: refused twice, for the missing TICK of its stream and for its epoch and root |
| 3 | The two known forgeries | rules §8.2, per pair; what no check can see, §10 |
| 4 | The levelling | rules §5; bounds of VS1 and VS6, §9; the program that loses the number at a restart: J24 and `every` |
| 5 | Which versions | rules §3 for the built ones; `decisions/year-change.md`, *Later areas*, for the planned ones, by the name of the area |
| 6 | Generator and proof | `WORLD-539` to `-555` before any generator; proof §3 and §9.9. `standin-noon` stays as it is, with its weak claim; `changed-noon` is there for a change in the middle of a day |

## Claims to check

1. **`network_next <= window_next` everywhere in the unlevelled stretch** (rules §5.1). My first claim rests on it.
2. **A change at a closed barrier keeps every limit, the account's and the network's** (rules §5.2). A later purchase can still be approved that a whole year declines, and the other way round (J31). An overtaken request reaches the merchant only after a change inside a window (J06), so such a change is refused.
3. **The rule must not hide a program that loses the number.** With "every TICK levels" the loss shows at no barrier of a well-formed year; with "the first TICK levels" it does. Numbers in the table above.
4. **A program that levels at every TICK and loses nothing is right by its bytes**, and no check finds it (rules §10).
5. **For 5 to 6 every year with an accepted `AUTH_DECIDE` before `E` has a witness**; for 4 to 5 no generated year has one.
6. **3 to 4 meets the conditions and is still not offered**, because no test looks at that pair.
7. **`PRIOR_TAG` follows from `predecessor_identity` alone** (`ENGINE-RUN-236`), so it has no line.
8. **`ENGINE-TICK-044` stays true**: settlement assigns `network_next` and does not read it.

## Changed against the source, and why

- The five points at the top of this page.
- The pair 3 to 4 is judged: it meets the conditions and is not offered. 1 to 2 and 2 to 3 are judged too, each with the condition that fails. The source left all three open.
- A start is refused as well when the directory has no image file at all. An ordinary directory would then begin at the first record.
- The whole year is compared at `E` too, with `network_next` masked. The source left `E` out.
- The landing stands directly on version 6. The source put it after version 7; the brief decides otherwise.
- The decision document states what is decided. The source's questions are the forks below.

**Outside sources.** This area rests on no payment rule. It is a matter of the project alone, and the documents say so. No network manual was used.

## Numbers taken

`RULES-SWITCH` 054 to 093; `ENGINE-TICK` 046 to 050; `ENGINE-RUN` 235 to 253; `WORLD` 539 to 556; `PROOF` 1378 to 1430. House rules HR-X1 to HR-X5. Self-check X20. Code name `CARD-E-PREDECESSOR` (exit 65). Examples J01 to J33. The sister lane starts from the same base and may have taken the same engine, world and proof numbers: whoever merges second renumbers.

## Forks taken, for Julian

"Cost" is what it takes to decide otherwise later.

1. **A year may change from version 5 to 6.** Version 6 gave the network a memory of its own. After a change in mid-year it starts without memory and learns it at the next hourly settlement. In that hour a repeated request that the issuer answers late can use up some of the network's daily limit, at most 500 dollars and five approvals. A real purchase could then be declined that day, and a later one could pass because the earlier one took no money. The customer's credit limit and the network's daily limits are kept in every case. *Recommended. Rests on J02, J12 and J31. Cost: low, take the pair out of a list.*
2. **From 5 to 6 only when no request waits for settlement.** Otherwise the network could approve a request that the issuer has already passed over, and that purchase would reach the merchant. *Recommended. Cost: low; the rules already say what would happen.*
3. **Two manifests, the second naming the first.** The first part is then a year that really knew nothing of the change. *Recommended. Cost: high once runs are recorded.*
4. **The older form with one manifest stays**, with its weaker claim, because its results are recorded. *Recommended. Cost: medium; one suite and one flag could go.*
5. **Exactly one savepoint of the first part is accepted**, named by its hash. *Recommended. Cost: none worth naming.*
6. **For a change from 4 to 5 the bytes of a generated year cannot show that version 4 ran.** The report says so. A made stream shows it once. *The alternative is a generator that makes a record version 4 rejects; the year would then hold a record that no real issuer sends. Cost: medium.*
7. **The change is a landing without a version of its own.** It alters no rule for a customer. *Recommended. Cost: low.*
8. **The second part cannot be started afresh or under planned kills on the command line.** Make its directory again instead; the first one is untouched. *Cost: low.*
9. **From 3 to 4 would work and is not offered**, because it would need test streams of its own and shows nothing new. *Cost: low, but those tests have to be written.*
10. **Later areas mostly cannot come into a running year**, because they add kinds of accounts data that a savepoint of the older version has no room for. That holds for reversals, interest, refunds, disputes and most others. *If an area is to come into a running year, savepoints have to be converted, and that gives up the claim that they never are. Cost: high.*

## Existing lines changed

45 lines, no marker changed, none lost: 21 in the first round, before and after at the end of this page, and 24 in the fix round, listed there. Each is bounded only where the change makes it untrue. `STANDIN-040` and `-042` needed none: they already leave out the requests that `STANDIN-051` drops.

## Shared-file changes to revisit

All other files are the area's own: `rules/year-change-design.md`, `rules/year-change-examples.md`, `decisions/year-change.md`, `third-model/year-change/`.

| File | Change |
|---|---|
| `rules/mid-year-rule-specs.md` | who is bound; the new lines at the end |
| `rules/mid-year-rule-design.md` | §2, §9.2, §10.3, §10.5: what holds under one manifest, with a pointer |
| `rules/stand-in-specs.md`, `rules/stand-in-design.md` | five bounded lines; §5.3, §6, §9, §12, open question 3. **The sister lane writes in both** |
| `rules/rules-specs.md`, `rules/rules-design.md` | `SETTLE-005`; the run parameters, §6.1, the facet table, the references |
| `engine/engine-design.md`, `engine/engine-specs.md` | §4.2, §4.3, §5.1 to §5.7, the new §5.8, §7 to §10; twelve bounded lines |
| `world/world-design.md`, `world/world-specs.md` | §2.1, the reader, W22, the new §4.10 and §6.4, §11, §12; `WORLD-214` |
| `proof/proof-design.md`, `proof/proof-specs.md` | §1.2, §2, the new §2.4, §3, §9.1, the new §9.9, §11.2, §13, §14, the decisions; two bounded lines |
| `card-year-design.md` | two paragraphs, on areas 4 and 7 |
| `decisions/mid-year-rule.md`, `decisions/stand-in.md` | one paragraph each, which was untrue |
| `third-model/stand-in/standin_world.py` | one line: it counts payments beyond the range, which the manifest needs. The stream is the same |

**Needed of the sister lane.** Stand-in completed gives AUTH byte 38 another layout. Its 0 means the same as a count, and says something false of an outage that spans the change. A change into its version therefore needs a rule for that, at a barrier where the byte is 0 on every account. It is not offered; its text names the same two consequences. If it changes what `network_next` means, `SWITCH-064` has to follow.

## For the builders

- `src/world/manifest.rs:173` reads `format` and accepts 1 alone; `:257` writes it.
- `tests/world-params.rs:1012` (`WORLD-214`), `:1210` and `tests/run-start.rs:1354` use `format = 2` as an unknown format. Such a text without the ten lines is still refused with the same code, so they should go on passing, but their names say something else then. A search for the text found these; perhaps not all.
- `tests/proof-errors.rs:164` reads the table of proof §6.6, which I did not change: the section is byte for byte the base's. `tests/proof-core/versions.rs:606` reads the lines of the world specs that name scale `release`: two before and two now.
- `standin_docs.py lines` reports the new ids as above its ranges and fails on this branch: that is its only complaint. I left that script to its lane; `change_docs.py lines` does the same checks for the whole tree.

## Not verified

- No Rust was written or run. No line was tested against a program, and the models were not compared with the Rust oracle.
- The digests of the changed years come from the Python generator and writer alone.
- What a kill of `succeed` leaves behind (`PROOF-1384`, `-1412`) is argued from the order of the steps; the models know no file system.
- J29 and J30 run over manifests with fewer lines than the real ones.
- Both models, the examples and the checks come from one author, so their agreement is weaker evidence than two strangers would give.
- `facts` sees only what it lists. A false sentence without a number is noticed by nobody.
- The table of later areas rests on the plan and the drafts as they stood on 30 December. Each area has to judge itself by its own text.

## The bounded lines, before and after

**WORLD-214** `[x]`

- before: The card year's manifest writer shall write `format = 1` as the first line, and the manifest reader shall refuse any other `format` with exit code 65.
- after: The card year's manifest writer shall write `format = 1` as the first line of every manifest but a successor manifest, and the manifest reader shall refuse any `format` other than 1 and that of a successor manifest with exit code 65.

**PROOF-537** `[x]`

- before: If the `run_tag` in the WORLD slot of an image that `card-year report`, `card-year check` or `card-year compare` reads is neither 0 nor the `RUN_TAG` of the manifest, then the command shall exit 65 with the code name `CARD-E-IMAGE-FOREIGN`.
- after: If the `run_tag` in the WORLD slot of an image that `card-year report`, `card-year check` or `card-year compare` reads is neither 0 nor the `RUN_TAG` of the manifest, then the command shall exit 65 with the code name `CARD-E-IMAGE-FOREIGN`, but for the image that `NC-GYM-CARD-PROOF-1390` names.

**PROOF-754** `[x]`

- before: Where `--check-invariants` is given, if the earlier image that `card-year run` takes from the run directory for its first check has a slot count or a profile other than the one derived from the manifest, or a `run_tag` in its WORLD slot that is neither 0 nor the `RUN_TAG` of the manifest, then `card-year run` shall evaluate no invariant against that image and exit 65 with the code name `CARD-E-IMAGE-FOREIGN`.
- after: Where `--check-invariants` is given, if the earlier image that `card-year run` takes from the run directory for its first check has a slot count or a profile other than the one derived from the manifest, or a `run_tag` in its WORLD slot that is neither 0 nor the `RUN_TAG` of the manifest and is not that of the image that `NC-GYM-CARD-PROOF-1390` names, then `card-year run` shall evaluate no invariant against that image and exit 65 with the code name `CARD-E-IMAGE-FOREIGN`.

**ENGINE-TICK-003** `[x]`

- before: When the runtime calls `Settlement` with a TICK that is not effective (`rules-design.md` §6.1), `Settlement` shall leave every slot other than slot 0 unchanged.
- after: When the runtime calls `Settlement` with a TICK that is not effective (`rules-design.md` §6.1), `Settlement` shall leave every slot other than slot 0 unchanged, but for what `NC-GYM-CARD-ENGINE-TICK-046` states for a run whose constant `levels` is true.

**ENGINE-TICK-004** `[x]`

- before: If the WORLD slot holds a non-zero `run_tag` other than the run's `RUN_TAG` when a TICK is handled, then `Settlement` shall overwrite it with `RUN_TAG` and handle the TICK as if it had held `RUN_TAG`.
- after: If the WORLD slot holds a non-zero `run_tag` other than the run's `RUN_TAG` when a TICK is handled, then `Settlement` shall overwrite it with `RUN_TAG` and handle the TICK as if it had held `RUN_TAG`, but for what `NC-GYM-CARD-ENGINE-TICK-046` states for a run whose constant `levels` is true.

**ENGINE-TICK-041** `[ ]`

- before: Where `R` is 6 or higher, when an effective TICK closes no day, `Settlement` shall leave bytes `32..40` of every AUTH slot unchanged.
- after: Where `R` is 6 or higher, when an effective TICK closes no day, `Settlement` shall leave bytes `32..40` of every AUTH slot unchanged, but for bytes `36..38` at the TICK that `NC-GYM-CARD-ENGINE-TICK-046` names.

**ENGINE-TICK-042** `[ ]`

- before: Where `R` is 6 or higher, `Settlement` shall leave `network_next` (bytes `36..38`) and byte 39 of every AUTH slot unchanged at every TICK.
- after: Where `R` is 6 or higher, `Settlement` shall leave `network_next` (bytes `36..38`) and byte 39 of every AUTH slot unchanged at every TICK, but for bytes `36..38` at the TICK that `NC-GYM-CARD-ENGINE-TICK-046` names.

**ENGINE-TICK-043** `[ ]`

- before: Where `R` is 6 or higher, `Settlement` shall change no byte outside those that `NC-GYM-CARD-ENGINE-TICK-024` names for `R` = 4, bytes `42..44` of AUTH slots and, of those slots too, bytes `32..36` and 38.
- after: Where `R` is 6 or higher, `Settlement` shall change no byte outside those that `NC-GYM-CARD-ENGINE-TICK-024` names for `R` = 4, bytes `42..44` of AUTH slots and, of those slots too, bytes `32..36` and 38 and, at the TICK that `NC-GYM-CARD-ENGINE-TICK-046` names, `36..38`.

**ENGINE-TICK-045** `[ ]`

- before: Where `R` is 6 or higher, when the table holds no approval with `response` 6 and no 6 in a decision log, `Settlement` shall leave after an effective TICK every byte of the slot table other than bytes `32..36` and 38 of AUTH slots as it leaves it at `R` = 5 for the same table, the same TICK and equal other run constants.
- after: Where `R` is 6 or higher, when the table holds no approval with `response` 6 and no 6 in a decision log, `Settlement` shall leave after an effective TICK every byte of the slot table other than bytes `32..36` and 38 of AUTH slots and, at the TICK that `NC-GYM-CARD-ENGINE-TICK-046` names, `36..38` as it leaves it at `R` = 5 for the same table, the same TICK and equal other run constants.

**ENGINE-RUN-211** `[ ]`

- before: When `applied_constants` is given a `Manifest` with rules version 5 and options whose `apply_version` is 4, it shall return the constants that `run_constants` gives for the manifest with `R` replaced by 4, `RUN_TAG` unchanged; for an `apply_version` of `None` or the manifest's own version it returns those of `run_constants` as they are.
- after: When `applied_constants` is given an ordinary `Manifest` with rules version 5 and options whose `apply_version` is 4, it shall return the constants that `run_constants` gives for the manifest with `R` replaced by 4, `RUN_TAG` unchanged; for an `apply_version` of `None` or the manifest's own version it returns those of `run_constants` as they are.

**ENGINE-RUN-213** `[ ]`

- before: When a process that applies version 4 under a `Manifest` with rules version 5 commits a table after an effective TICK, the savepoint image shall hold the `RUN_TAG` of that manifest in the WORLD slot, so that `check_images` accepts it for a process that applies version 5 under the same manifest.
- after: When a process that applies version 4 under an ordinary `Manifest` with rules version 5 commits a table after an effective TICK, the savepoint image shall hold the `RUN_TAG` of that manifest in the WORLD slot, so that `check_images` accepts it for a process that applies version 5 under the same manifest.

**ENGINE-RUN-214** `[ ]`

- before: When `assemble` is given a `Manifest` with rules version 5 and options whose `apply_version` is 4, it shall accept the partition `1,1,1` and refuse `1,1,1,1` and `4` with the engine's `NC-E-PARTITION` (exit code 78), so that a life of the version before has three operators.
- after: When `assemble` is given an ordinary `Manifest` with rules version 5 and options whose `apply_version` is 4, it shall accept the partition `1,1,1` and refuse `1,1,1,1` and `4` with the engine's `NC-E-PARTITION` (exit code 78), so that a life of the version before has three operators.

**ENGINE-RUN-224** `[ ]`

- before: When a process that applied version 4 under a `Manifest` with rules version 5 has stopped at a barrier, `start` with no `apply_version` shall resume from the image of that barrier at the record after its CHECKPOINT, whatever partition of three operators the first process had and whatever partition of four the second has.
- after: When a process that applied version 4 under an ordinary `Manifest` with rules version 5 has stopped at a barrier, `start` with no `apply_version` shall resume from the image of that barrier at the record after its CHECKPOINT, whatever partition of three operators the first process had and whatever partition of four the second has.

**ENGINE-RUN-045** `[ ]`

- before: If several start checks would fail, then `start` shall return the error of the first in this order: run directory, kind of `lock`, lock, partition, batch size, ring capacity, `stop_at_epoch` of 0, kind and opening of `ingress.manifest`, kind and opening of `ingress.bin`, manifest content, the version to be applied, a partition that does not fit its chain, length of `ingress.bin`, its SHA-256, end of the stream, a change of version that the stream does not allow, kind of `sp.a`, `sp.b`, `sp.a.tmp`, `sp.b.tmp`, `egress.bin` and `dlq.bin`, savepoint images, missing `egress.bin`, missing `dlq.bin`, the checks of the restore in the order of the table in `engine-design.md` §5.4, step 9, memory, threads.
- after: If several start checks would fail, then `start` shall return the error of the first in this order: run directory, kind of `lock`, lock, partition, batch size, ring capacity, `stop_at_epoch` of 0, kind and opening of `ingress.manifest`, kind and opening of `ingress.bin`, manifest content, where the manifest is a successor manifest the opening, the content and the agreement of `first.manifest`, the version to be applied, a partition that does not fit its chain, length of `ingress.bin`, its SHA-256, end of the stream, the first records and the TICK of a successor manifest, a change of version that the stream does not allow, kind of `sp.a`, `sp.b`, `sp.a.tmp`, `sp.b.tmp`, `egress.bin` and `dlq.bin`, savepoint images, where the manifest is a successor manifest that no image file exists, missing `egress.bin`, missing `dlq.bin`, the first records of the sinks under a successor manifest, the checks of the restore in the order of the table in `engine-design.md` §5.4, step 9, memory, threads.

**ENGINE-RUN-054** `[x]`

- before: If the `run_tag` in the WORLD slot of a valid savepoint image is neither 0 nor the `RUN_TAG` of the manifest, then `check_images` shall refuse with `CARD-E-IMAGE-FOREIGN` (exit code 65).
- after: If the `run_tag` in the WORLD slot of a valid savepoint image is neither 0 nor the `RUN_TAG` of the manifest, then `check_images` shall refuse with `CARD-E-IMAGE-FOREIGN` (exit code 65), but for the image that `NC-GYM-CARD-ENGINE-RUN-246` admits.

**RULES-STANDIN-051** `[ ]`

- before: Where the run parameter `R` is 6 or higher, when an accepted `AUTH_DECIDE` record (`category_code = 2`) for request number `n` finds `i < 0`, or `0 <= i <= 15` and log entry `i` (bits `4i` to `4i + 3` of `AUTH.decision_log` (`u64` at byte 16)) not 0, the card year shall leave every byte of the slot other than bytes 42 to 45 unchanged and write nothing to egress, whoever answered the request before and whether this record is in time or late.
- after: Where the run parameter `R` is 6 or higher, when an accepted `AUTH_DECIDE` record (`category_code = 2`) for request number `n` finds `i < 0`, or `0 <= i <= 15` and log entry `i` (bits `4i` to `4i + 3` of `AUTH.decision_log` (`u64` at byte 16)) not 0, the card year shall leave every byte of the slot other than bytes 42 to 45 unchanged, but for what `SWITCH-062` and `SWITCH-063` state for the unlevelled stretch of a changed year, and write nothing to egress, whoever answered the request before and whether this record is in time or late.

**RULES-STANDIN-070** `[ ]`

- before: Where the run parameter `R` is 6 or higher, when a TICK is accepted, the card year shall leave `AUTH.network_next` (`u16` at byte 36) of every account unchanged.
- after: Where the run parameter `R` is 6 or higher, when a TICK is accepted, the card year shall leave `AUTH.network_next` (`u16` at byte 36) of every account unchanged, but for the TICK of a changed year that `SWITCH-064` names.

**RULES-STANDIN-072** `[ ]`

- before: Where the run parameter `R` is 6 or higher, when an effective TICK is applied, the card year shall change no bytes of any slot other than those that `SETTLE-057` names for `R = 4`, bytes 42 to 43 of AUTH slots and bytes 32 to 35 and 38 of AUTH slots, and these only as a SETTLE, STMT, LIFE, LIMIT or STANDIN line states.
- after: Where the run parameter `R` is 6 or higher, when an effective TICK is applied, the card year shall change no bytes of any slot other than those that `SETTLE-057` names for `R = 4`, bytes 42 to 43 of AUTH slots and bytes 32 to 35 and 38 of AUTH slots, and these only as a SETTLE, STMT, LIFE, LIMIT or STANDIN line states, and bytes 36 to 37 of AUTH slots as `SWITCH-064` states for a changed year.

**RULES-STANDIN-073** `[ ]`

- before: Where the run parameter `R` is 6 or higher, when a CHECKPOINT is accepted in any stream (a barrier), for each account, `AUTH.network_next` (`u16` at byte 36) shall equal `AUTH.window_next` (`u16` at byte 4) (VS1).
- after: Where the run parameter `R` is 6 or higher, when a CHECKPOINT is accepted in any stream (a barrier), for each account, `AUTH.network_next` (`u16` at byte 36) shall equal `AUTH.window_next` (`u16` at byte 4), except at a CHECKPOINT in the unlevelled stretch of a changed year, where `SWITCH-072` holds (VS1).

**RULES-STANDIN-078** `[ ]`

- before: Where the run parameter `R` is 6 or higher, when a CHECKPOINT is accepted in any stream (a barrier), for each account, with `K` the egress records that come from late `AUTH_DECIDE` records of the account that stand after the last effective TICK before the barrier whose step closed a day, or after the start of the stream when there is none, `AUTH.standin_count` (`u8` at byte 38) and `AUTH.standin_sum` (`u32` at byte 32) shall equal the number of `K` and the sum of their `primary_value`, or be at least these when a late `AUTH_DECIDE` record of the account with `i >= 16` stands in the same part of the stream (VS6).
- after: Where the run parameter `R` is 6 or higher, when a CHECKPOINT is accepted in any stream (a barrier), for each account, with `K` the egress records that come from late `AUTH_DECIDE` records of the account that stand after the last effective TICK before the barrier whose step closed a day, or after the start of the stream when there is none, `AUTH.standin_count` (`u8` at byte 38) and `AUTH.standin_sum` (`u32` at byte 32) shall equal the number of `K` and the sum of their `primary_value`, or be at least these when a late `AUTH_DECIDE` record of the account with `i >= 16` stands in the same part of the stream, or when `SWITCH-073` applies to the account and the barrier (VS6).

**RULES-SETTLE-005** `[x]`

- before: When an accepted TICK is ignored (its timestamp `S` is below `START_NS`, above `END_NS`, or not greater than `WORLD.last_settle_ns` (`u64` at byte 8)), the card year shall change no byte of any slot other than `WORLD.run_tag` (`u64` at byte 0) and `WORLD.ticks_ignored` (`u32` at byte 24).
- after: When an accepted TICK is ignored (its timestamp `S` is below `START_NS`, above `END_NS`, or not greater than `WORLD.last_settle_ns` (`u64` at byte 8)), the card year shall change no byte of any slot other than `WORLD.run_tag` (`u64` at byte 0) and `WORLD.ticks_ignored` (`u32` at byte 24), but for what `SWITCH-064` states for the first TICK after the change of a changed year.
