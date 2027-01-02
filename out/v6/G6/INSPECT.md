# G6 inspected: rules version 6 in the world

Inspected: `cc/v6-world` at `d4e03e54`, the lane's own fifteen commits (`b062c34d`, `efa6e8b4`, `f60a6d54`, `5e5b4d27`, `44a6ccef`, `eb2e5bb6`, `03e02639`, `7c2a861b`, `c8457c4c`, `3d36ff05`, `b426a4e0`, `7397a538`, `c703dfe3`, `5d8facdf`, `d4e03e54`). Not inspected: the oracle's commits up to `9df4fb09` and the pipeline's up to `453f562b`. I worked in clones of my own under `~/projects/cy-scratch/tmp.9DULv1BwT5` (`repo`: the head, unchanged; `plants`: the head with my plants). Nothing was committed anywhere and nothing was repaired. Scripts and logs are in `inspect/` beside this page.

For each thing stated, how I know it: **run** (a log under `inspect/logs/` or `inspect/plants/`), **read** (a place in the tree at `d4e03e54`), **lane** (taken from the lane's pages and not checked).

## Verdict

**MERGE AFTER CORRECTIONS.**

The world of version 6 is what the 74 lines say, as far as I read and planted: of my 81 plants in the lane's code, 78 were noticed by a test that cites the plant's line and checks what was planted. Three (M34, X46b, X60) were not noticed by those tests; the run of the whole world programs for them, and the run of Z216, did not get a slot (1.2, section 12). The digests of the versions 1 to 5 have not moved. The corrections:

1. Three tests outside the world's files fail at this head because of what the world's code now prints (1.1). Three literals, in files of the joining lane or with the coordinator's leave. Until then the leg of the joined branch is red.
2. The lane's pages say "Nothing changes at versions 1 to 5" and "all green". Both need the exception of 1.1 written beside them: the text of one refusal has changed at every version, and the lane did not run the programs that pin it.
3. Open, and a correction only if the run says so: M34 (WORLD-503, a version 6 manifest with no advice) against the whole world programs. If nothing notices it, one case in `tests/world-params/standin.rs` (1.2).

## 1. To put right before the join

### 1.1 Three tests outside the world's files fail at the head because of the world's changes, and the lane's pages do not say so

- **Place.** `gym/card-year/tests/proof-check/version_4.rs:109` (`version_4::at_version_6_check_and_run_refuse_the_manifest_and_judge_nothing`), `gym/card-year/tests/proof-core/expiry.rs:140` (`expiry::a_hold_flag_below_version_4_is_refused_as_such_before_anything_exists`), `gym/card-year/tests/proof-core/fees.rs:114` (`fees::a_fee_flag_at_version_1_or_2_is_refused_as_such_before_anything_exists`). A fourth, `gym/card-year/src/run/inputs/tests.rs:205` (`run::inputs::tests::a_manifest_of_another_rules_version_is_refused`), fails at this head too and is already put right on `cc/v6-pipe` (its line 205 reads "1 to 6" at `2b315806`).
- **What is wrong.** Each pins a text that the world's code now writes otherwise.
  - `Rules::of(6)` gives a `V6` since `5e5b4d27`, so `run::inputs::is_followed(6)` holds and the refusal of an unknown version reads "this program follows 1 to 6". Two tests expect "1 to 5".
  - `WorldParams::set` got one message for every group of settings (`not_of_this_version`, `src/world/params.rs:920`): "hold_days is a setting of rules versions 4 to 6" where `453f562b` said "rules versions 4 and 5", and "late_fee_first is a setting of rules versions 3 to 6" where it said "rules versions 3, 4 and 5". `card-year generate --hold-days 9` prints this at rules version 1, so the output of a command at the versions 1 to 5 has moved. No requirement line and no design text fixes the wording (WORLD-244, 344, 374, 409 and 469 ask for exit 64 and the name; `grep` over `docs/` finds the sentence nowhere), and the old wording would be false now, so the change is right. It is a change all the same, and the lane's page says "Nothing changes at versions 1 to 5".
- **How I know.** Run: the whole leg with the machine alone, `inspect/logs/leg-d4e03e54.log`, 5 failed (the fifth is the pipeline's own, 3.1). Read: the four places; the same files on `cc/v6-pipe` at `2b315806` (three still have the old text); `git show 453f562b:gym/card-year/src/world/params.rs` lines 710 to 722 for the old messages.
- **Why the lane did not see it.** It ran the five world programs and three modules of the library (`STATE.md`, "Tests at the head"), not `proof-core` and `proof-check`.
- **Smallest correction.** Three literals in test files that are not the world lane's: "follows 1 to 6" in `proof-check/version_4.rs:109`, "rules versions 4 to 6" in `proof-core/expiry.rs:140`, "versions 3 to 6" in `proof-core/fees.rs:114`. Either the coordinator gives leave as for `b062c34d`, or the joining lane takes them at the join. The lane's two pages get the sentence that the refusal's text changed.

### 1.2 Open: three plants not noticed by the tests that cite their lines

M34 (the writer leaves out `records_advice` at version 6 where the count is 0; WORLD-503 "whatever the counts of the value hold"), X46b (`manifest_for_edited` writes the file's number of advices as `advices`; WORLD-519) and X60 (2.1) were not noticed by the tests whose `@spec` names their lines (run: `inspect/plants/named.tsv`). The run of the five world programs whole did not get a slot (section 12). By reading, X46b is noticed by `file_counts_of_a_version_6_base_take_code_7_for_an_advice_whatever_its_crc_and_8_for_no_kind` (`src/world/edited/tests.rs:339` compares the whole `world` with the base's; it cites 535, not 519) and X60 by the test of 2.1 (its third case sets the answer time of the second leg to 0 and expects 65). For M34 I found no test by reading. If the whole run leaves M34 unnoticed, the correction is one case in `tests/world-params/standin.rs`: a version 6 manifest value with no advice has the line `records_advice = 0`.

## 2. Smaller

### 2.1 The refusal of a version 6 base with two answer times in one request is held under a line that does not ask for it

- **Place.** `src/world/mutate/targets.rs:159` to `162` (`Index::message`); test `world::mutate::tests::standin::a_version_6_base_with_an_advice_of_no_account_or_with_legs_of_two_answer_times_is_refused_with_65` (`src/world/mutate/tests/standin.rs:437`), which carries `@spec NC-GYM-CARD-WORLD-132`.
- **What is wrong.** WORLD-132 lists the causes of step 2 of `world-design.md` §8.1 (the manifest, its kind, the generator version, the rules version, the length and the SHA-256). This refusal is one of step 4 ("a base whose records lack the structure that the targets and places rely on"), for which the specs file has no line of its own; WORLD-227 names step 4 only to order it against the target directory. The behaviour is held by a test (by reading; the run is open, 1.2) under a line that does not state it. The two readings are in 10.5.
- **Smallest correction.** A line from the lane's free block (WORLD-539 on) that says what step 4 refuses at version 6, cited by this test; or the owner's word that step 4 needs no line. No code changes.

### 2.2 The order of the commits does not show that the tests were red before the code

- **Place.** `git log --format='%h %ad %cd'` over the lane's commits.
- **What is wrong.** The six commits `03e02639` to `7397a538` (tests, then code, for the generator, for the check and for the mutation kinds) have author times within seven seconds (00:42:48 to 00:42:55) and one committer time (01:16:58): they were cut from finished work in one go. That the tests were red before the code rests on the lane's logs (`logs/genred_lib.log` 18 failed, `genred_wg.log` 1, `chkred.log` 15, `mutred.log` 25, `wp-red.alone.log` 43), which I cannot reproduce from the commits. What I did reproduce is that the tests can fail for the reason they name: section 6.
- **Smallest correction.** None in the tree. The lane's page should say how the six commits were made.

### 2.3 The lane's plants for the floor of `standin` are blunter than its page says

- **Place.** `plants.patch` of the lane, the plants for WORLD-489 to 496.
- **What is wrong.** Each changes values of the set, and 491, 492 and 496 share one plant, "no silence and no slow answer", under which no request is late at all. That shows that the three tests fail when nothing is answered by the network, not that each fails when its own situation is missing. My plants take one situation away at a time (F489 to F496 in section 6): each of the eight tests fails for its own. So the tests hold; the lane's evidence for them did not show it.
- **Smallest correction.** None needed in the tree.

### 2.4 A note of the lane asks for what is there

- `STATE.md`, "Needs in other lanes' files": "E6, `src/run/constants.rs`: take the four stand-in parameters from `manifest.params.rules.standin()`". `src/run/constants.rs:37` to `51` does that at this head, since the pipeline's `a9810f22` (read; `git log a3964d8f..d4e03e54 -- gym/card-year/src/run/constants.rs`). The note is stale.

## 3. For the joining lane

1. **The three literals of 1.1**, if the world lane does not get leave for them. On `cc/v6-pipe` at `2b315806` only `src/run/inputs/tests.rs:205` is corrected (read).
2. **The leg at this head is red by five tests** (section 9): the four of 1.1 and `mutants::every_fragment_of_the_list_occurs_once_in_its_file_and_every_named_test_exists_and_runs` of `proof-evidence`, which failed with the same message at `453f562b` (`M-NETWORK-ROUTE`; `NOTES/out/v6/E6/logs/leg.log`). `gym/card-year/mutants/mutants.txt` names no file under `src/world` (read), so the world's edits cannot have broken that list.
3. **`PROOF-216` at version 6 is held by nothing.** `44a6ccef` passes the four parameters on, and the lane says itself that this proves nothing. By reading, no test would notice zeros there at version 6: the two tests that compare `oracle_params` with a literal (`src/proof/predict/tests.rs:85`, versions 1 to 5, and `src/proof/compare_cmd/tests.rs:69`, version 1) expect 0 in the four fields. My plant Z216 (zeros at every version) was built; its run over every program of the package did not get a slot. J6a owes the failing test and the plant.
4. **At this head `card-year` follows rules version 6** wherever it asks `run::inputs::is_followed` (`src/run/inputs.rs:58` to `66`, read), because `Rules::of(6)` is a `V6`. What a run of a version 6 stream does at this head I did not try: it is the pipeline's. The command line does not know the set: there is no `"standin"` in `src/proof/cli.rs` (read), so `--world standin` is refused, and my own generation of the set went through the library (10.1).
5. **The manifest test of WORLD-506** (`tests/world-params/standin.rs`, `every_command_over_a_manifest_that_says_version_6_with_the_lines_of_a_lower_one_exits_65_and_changes_no_file`) runs `card-year run`, `compare`, `report`, `check` and `check-stream`. It is green at this head (run: the leg). It stands on the reader of the manifest, so it should stay green when the pipeline follows version 6; it is the first test to look at if a command starts to read a version 6 manifest another way.

## 4. For the owner

1. **The decision of the lane** (10.5): `world::mutate` refuses, with 65, a base of version 6 in which the two legs of a request have different answer times. No line asks for it. The cost of keeping it is low and it can be loosened later; the cost of dropping it is a mutated stream in which kinds 62 to 64 mean nothing clear. It wants a yes or a no, and a line if yes.
2. **The text of a refusal changed at the versions 1 to 5** (1.1). "hold_days is a setting of rules versions 4 and 5" now reads "rules versions 4 to 6", for every setting and every version. Nothing fixes the wording and the new one is true; it is named here because the rule of the lane was that nothing of the versions before moves.

## 5. The lines and their clauses

The 74 lines WORLD-465 to 538, read clause by clause against the code at `d4e03e54`. "Tests that cite it": the first test whose `@spec` comment names the line, and how many more do. "How I know": what I read, and which of my plants (section 6) were put under the line and with what result. A line with "No plant of mine" is held by my reading of the code and by the lane's plant, which I take from the lane. No clause that I read was found to differ from the code.

| Line | Clauses | Tests that cite it | How I know |
|---|---|---|---|
| 465 | the values of the set (version 6, 16 accounts, dates, period, ten settings, what it keeps of `limits`) | `the_set_standin_is_the_set_limits_with_the_changes_that_the_design_lists` | read `params.rs` `standin()` against §2.8; the test compares with a full literal. Plants: P22 noticed; P22b noticed |
| 466 | to 6 from below: defaults of stand-in; defaults of §2.4 to §2.7 where missing; keeps what it has; nothing else | `rules_version_6_gives_the_default_settings_a_version_lacks_keeps_those_it_has_and_changes_nothing_else` | read `set_rules_version`, `parts_mut`. Plants: P23 noticed |
| 467 | 6 on 6 changes nothing | `rules_version_6_changes_nothing_of_parameters_that_have_it` | read. No plant of mine |
| 468 | 6 to 1..5: version set; stand-in and what the version lacks removed; nothing else | `a_lower_rules_version_removes_the_stand_in_settings_and_what_it_does_not_have_and_keeps_the_rest` | read. Plants: P24 noticed |
| 469 | exit 64; nothing changed; message has the name; unknown version too | `a_stand_in_setting_at_any_version_but_6_is_exit_64_names_the_setting_and_changes_nothing` | read `set`, `not_of_this_version`. Plants: P25 noticed |
| 470 | each of ten settings outside its range: 64 and named, by `validate` and by `generate` | `a_stand_in_setting_outside_its_range_is_exit_64_and_named_by_validate_and_generate_whatever_the_target_holds` | read `validate` against the ranges of §2.8. Plants: P26a noticed; P26b noticed; P26c noticed; P26d noticed |
| 471 | least and greatest value accepted | `stand_in_settings_on_the_edge_of_their_accepted_values_are_accepted_and_read_back` | read. Plants: P27a noticed; P27b noticed |
| 472 | `Rules::of(6)` = `of(5)` plus default stand-in | `the_rules_of_6_are_those_of_5_with_the_default_settings_of_stand_in` | read. Plants: P28 noticed |
| 473 | another sha256; another identity; none held | `the_set_standin_has_the_digest_and_the_identity_held_for_this_generator_version` | read the test: explicit oracle parameters, a second telling; value = third model's. No plant of mine |
| 474 | another sha256 of the mutated set; none held | `the_set_standin_with_every_mutation_of_version_6_once_has_the_digest_held_for_this_generator_version` | read; the value has no second source. No plant of mine |
| 475 | account, time, merchant, amount, request number of every attempt kept: under other stand-in settings; between 5 and 6 | `the_stand_in_settings_and_version_six_itself_change_no_attempt_and_no_request_number` and 1 more | read `play`: answers and advices draw from keyed streams of their own. No plant of mine |
| 476 | file of 6 = file of 5 but bytes 16..20 and CRC of the authorization legs, where nothing is late | `with_every_issuer_in_time_a_version_6_file_is_that_of_version_5_but_for_the_answer_times` | read. Plants: G81 noticed |
| 477 | the model gets timer and three limits | `the_generators_oracle_answers_for_a_late_issuer_by_the_four_settings_of_a_version_six_world` and 1 more | read `model.rs:45`. Plants: M77a noticed; M77b noticed; M77c noticed; M77d noticed |
| 478 | concern 14; key issuer then day; three draws in order; silent exactly where the first hits; from the ms of the second; for third + 1 seconds | `a_version_six_world_is_the_world_told_a_second_time_event_by_event` and 1 more | read `answers.rs` `silent_until`, `draw.rs`. Plants: G01 noticed; G04 noticed; G05 noticed |
| 479 | concern 15; key account, key day, candidate; chance then below(w); w slow or usual; answer = second + 1; unless silent | `a_version_six_world_is_the_world_told_a_second_time_event_by_event` and 1 more | read `answers.rs` `answer`. Plants: G06 noticed; G07 noticed |
| 480 | `u32::MAX` in a silence begun the same day or the day before; first ms in, first after out; begun before `start_date` counts | `a_version_six_world_is_the_world_told_a_second_time_event_by_event` and 2 more | read. Plants: G01 noticed; G02 noticed; G03 noticed; G05 noticed |
| 481 | both legs the same `answer_ms` | `a_file_of_version_two_to_five_is_the_expected_stream_byte_for_byte_and_its_statements_are_asked_for_behind_their_tick` and 1 more | read `encode`. Plants: G81 noticed |
| 482 | one advice for each late request approved; none for another | `a_version_six_world_is_the_world_told_a_second_time_event_by_event` and 2 more | read `play`. Plants: G09 noticed |
| 483 | 1 + below(max) seconds; concern 16 keyed as 479; after the end of the silence; after the request where none | `a_version_six_world_is_the_world_told_a_second_time_event_by_event` and 1 more | read `advice_ms`. Plants: G10 noticed; G11 noticed |
| 484 | two silences: the later end | `a_version_six_world_is_the_world_told_a_second_time_event_by_event` and 1 more | read. Plants: G12 noticed |
| 485 | one leg, own message number; domain_id = approval_slot; amount, account slot, merchant, category code, issuer of the request; bytes 16..64 zero; timestamp ms × 1,000,000 | `a_file_of_version_two_to_five_is_the_expected_stream_byte_for_byte_and_its_statements_are_asked_for_behind_their_tick` and 1 more | read `encode`, `Leg::advice`. Plants: G13 noticed |
| 486 | at or after the end: not written; counted in `advices_beyond_range` | `a_version_six_world_is_the_world_told_a_second_time_event_by_event` and 2 more | read `play`. Plants: G14 noticed; G15 noticed |
| 487 | advices after openings, requests, clearings, payments, limits of the instant; by approval slot id | `a_version_six_world_is_the_world_told_a_second_time_event_by_event` and 1 more | read `Place::Advice`, rank 7. Plants: G16 noticed |
| 488 | clearing of a network approval drawn as any other, advice or not | `a_version_six_world_is_the_world_told_a_second_time_event_by_event` and 1 more | read. Plants: G17 noticed |
| 489 | floor: network approval above what the account had left | `the_set_standin_holds_an_approval_of_the_network_above_what_the_account_had_left` | read the test (own replay through the oracle). Plants: B_NOLATE noticed; F489 noticed |
| 490 | floor: network approval with a request limit used up | `the_set_standin_holds_an_approval_of_the_network_for_an_account_whose_request_limit_is_used_up` | read the test. Plants: F490 noticed; B_NOLATE noticed |
| 491 | floor: for each of three limits a refusal 7 for that one alone | `the_set_standin_holds_for_each_limit_of_the_network_a_refusal_for_that_one_alone` | read the test. Plants: B_NOLATE noticed; F491 noticed |
| 492 | floor: a CHECKPOINT with response 6 PENDING and another OPEN | `the_set_standin_holds_a_checkpoint_with_an_approval_of_the_network_that_waits_and_one_that_is_open` | read the test. Plants: F492 noticed; B_NOLATE noticed |
| 493 | floor: at the end response 6 in state 0; state 2 flags 0; state 2 NO_APPROVAL; state 4 | `the_set_standin_ends_with_an_approval_of_the_network_in_each_of_four_states` | read the test. Plants: F493 noticed; B_NOLATE noticed |
| 494 | floor: advice after its clearing and in a later window | `the_set_standin_holds_an_advice_behind_its_clearing_and_in_a_later_window` | read the test. Plants: F494 noticed; B_NOLATE noticed |
| 495 | floor: response 1 on an account after a network approval since the last day close | `the_set_standin_holds_a_request_the_issuer_approves_on_a_day_on_which_the_network_had_answered_for_it` | read the test. Plants: F495 noticed; B_NOLATE noticed |
| 496 | floor: late fee on a statement and a posted approval of the network | `the_set_standin_holds_an_account_with_a_late_fee_and_a_posted_approval_of_the_network` | read the test. Plants: F496 noticed; B_NOLATE noticed |
| 497 | ten lines, this order, after `request_limit_spread_days`, decimal | `a_version_6_manifest_is_the_version_5_text_with_ten_parameters_and_three_counts_more` | read `params.rs` values, `manifest.rs`. Plants: P29 noticed |
| 498 | `records_advice` after `records_limit_set`; `advices`, `advices_beyond_range` after `limits_beyond_range` | `a_version_6_manifest_is_the_version_5_text_with_ten_parameters_and_three_counts_more` and 1 more | read `lines_before_identity`. Plants: M30 noticed; M31 noticed; M34 not noticed by the tests that cite the line |
| 499 | a line of 6 in a manifest of another version: 65 whatever its value | `a_manifest_of_another_version_with_a_line_of_version_6_is_exit_65_whatever_its_value` | read `parse` (sequential reader, canonical text compared). No plant of mine |
| 500 | a manifest of 6 without one of the lines: 65 | `a_manifest_that_says_version_6_with_the_lines_of_a_lower_version_alone_is_exit_65` and 2 more | read. Plants: M34 not noticed by the tests that cite the line |
| 501 | a setting outside its range in a manifest: 65 | `a_version_6_manifest_with_a_setting_that_validate_refuses_or_none_at_all_is_exit_65` | read. No plant of mine |
| 502 | `lines` at 6 from `seed` to `advice_delay_max_s`, each with LF | `the_parameter_lines_of_version_6_go_on_to_the_delay_of_an_advice` | read. Plants: P29 noticed |
| 503 | `to_bytes` writes the lines at 6 and none at another version, whatever the counts | `every_manifest_value_has_a_text_with_the_lines_of_its_version_and_with_none_of_another` and 1 more | read. Plants: M34 not noticed by the tests that cite the line |
| 504 | message other than those of 322 and 323 when the identity line is right | `a_manifest_that_says_version_6_with_the_lines_of_a_lower_version_alone_is_exit_65` and 3 more | read. No plant of mine |
| 505 | `advices` + `advices_beyond_range` = late requests approved | `a_file_of_version_two_to_five_is_the_expected_stream_byte_for_byte_and_its_statements_are_asked_for_behind_their_tick` and 1 more | read `play`. Plants: G15 noticed |
| 506 | each of five commands: 65, `CARD-E-MANIFEST` in the last line of stderr, no file changed | `every_command_over_a_manifest_that_says_version_6_with_the_lines_of_a_lower_one_exits_65_and_changes_no_file` | read the test's name and commands only. No plant of mine |
| 507 | W3: status; layout; category outside 1..7; secondary_value; a byte listed zero at 6; not for `answer_ms` on an authorization leg | `the_clean_hand_written_stream_with_advices_breaks_no_property` and 2 more | read `fields_are_right`, `reserved_is_zero_at`. Plants: C35a noticed; C35b noticed; C35c noticed |
| 508 | W9: message shapes with `ADVICE` as a seventh; legs differ in timestamp, amount, payload, `answer_ms` included | `the_clean_hand_written_stream_with_advices_breaks_no_property` and 2 more | read `messages`. Plants: C08 noticed |
| 509 | W15 as at 5 with categories 1..7 and ADVICE between LIMIT_SET and END_OF_STREAM by approval slot | `the_clean_hand_written_stream_with_advices_breaks_no_property` and 1 more | read `order`. Plants: C37 noticed |
| 510 | W1 counts by status flag, then category 1..7, else other; 6 with `records_limit_set`, 7 with `records_advice` | `a_data_record_of_category_7_is_counted_as_an_advice_at_version_6_and_as_other_elsewhere` | read `count`. Plants: C10 noticed |
| 511 | W11, W13, W14, W20, W21 pass over categories outside 1..7 | `w11_w13_w14_w20_and_w21_pass_over_a_record_of_no_known_kind_at_version_6` | read. No plant of mine |
| 512 | W11: domain_id not an approval slot; differs from approval_slot; account_slot not the account's; issuer not the account's | `w11_is_reported_for_an_advice_whose_slots_or_issuer_do_not_agree` | read `is_addressed_right`. Plants: C40a noticed; C40b noticed; C40c noticed |
| 513 | W16: `advices` differs from the file's number | `w16_is_reported_for_a_number_of_advices_that_is_not_the_files` | read `derived_lines_follow`. Plants: C44 noticed |
| 514 | W21: after another advice of the slot; after no AUTH_DECIDE of the slot; first such in time by the manifest's timer; first such of another amount | `the_clean_hand_written_stream_with_advices_breaks_no_property` and 3 more | read `advice`, `decided`. Plants: C42 noticed |
| 515 | no W21 at another version | `a_data_record_of_category_7_is_counted_as_an_advice_at_version_6_and_as_other_elsewhere` and 1 more | read. No plant of mine |
| 516 | kinds 1 to 64 in table order at 6 | `version_1_has_the_first_33_kinds_versions_2_and_3_the_first_45_version_4_46_version_5_all_53_and_no_other_version_any` | read `request.rs:79`. Plants: X59 noticed |
| 517 | a kind 54..64 over a base of 1..5: 64, after base and target were judged | `a_kind_of_version_6_over_a_base_of_a_lower_version_is_refused_with_64_after_base_and_target_were_judged` | read `targets.rs`. No plant of mine |
| 518 | advices among the messages, their legs among the data records, for kinds that take any | `kinds_that_choose_any_message_or_a_data_record_choose_advices_too` and 3 more | read `targets`. Plants: X60 not noticed by the tests that cite the line; X18 noticed |
| 519 | `mutate` and `manifest_for_edited` carry settings, `advices`, `advices_beyond_range` unchanged | `a_mutated_manifest_of_version_6_counts_the_advices_of_the_stream_and_keeps_those_of_the_world` and 3 more | read `mutated_manifest`, `edited.rs`. Plants: X46a noticed; X46b not noticed by the tests that cite the line |
| 520 | removes the advice | `advice_lost_removes_the_advice` | read `edit.rs`. Plants: X61 noticed |
| 521 | copy directly after the next TICK; advice unchanged | `advice_repeated_inserts_a_copy_directly_after_the_next_tick` | read. Plants: X47 noticed |
| 522 | to directly after the first TICK after the first clearing of its approval behind it; bytes unchanged | `advice_late_moves_the_advice_to_directly_after_the_first_tick_after_the_clearing_that_follows_it` and 1 more | read. Plants: X48 noticed |
| 523 | to directly before the request it names; bytes unchanged | `advice_before_request_moves_the_advice_to_directly_before_the_request_it_names` | read. Plants: X49 noticed |
| 524 | `primary_value` 1, or 2 where it is 1 | `advice_changed_gives_the_advice_the_amount_1_or_2` | read. Plants: X24 noticed |
| 525 | payload byte 16 + below(48) set to 1 | `advice_payload_nonzero_sets_one_payload_byte_from_16_on_to_1` | read. Plants: X51 noticed |
| 526 | the below(4)-th of 0, OPEN_NS − 1, END_NS, u64::MAX | `advice_bad_timestamp_gives_the_advice_one_of_four_times_outside_the_range` | read. Plants: X52 noticed; X62 noticed |
| 527 | copy naming the account's first request in time, in both fields; after the first TICK behind both; advice unchanged | `advice_stray_inserts_a_copy_that_names_the_accounts_first_request_in_time_behind_the_tick_after_both` | read. Plants: X53a noticed; X53b noticed |
| 528 | AUTH_RECORD leg to 0, or u32::MAX where the AUTH_DECIDE leg has 0; AUTH_DECIDE unchanged | `answer_legs_differ_changes_the_answer_time_of_the_record_leg_alone` | read. Plants: X54 noticed; X60 not noticed by the tests that cite the line |
| 529 | directly after the request a copy of both legs with `answer_ms` 0; request unchanged | `late_request_answered_inserts_a_copy_of_both_legs_that_is_answered_at_once` | read. Plants: X55 noticed; X55b noticed |
| 530 | the same with u32::MAX | `answered_request_late_inserts_a_copy_of_both_legs_that_is_never_answered` | read. Plants: X55 noticed; X55b noticed |
| 531 | targets of each of the eleven kinds | `advice_lost_removes_the_advice` and 12 more | read `targets.rs`. Plants: X48 noticed; X53a noticed; X56 noticed; X60 not noticed by the tests that cite the line; X31 noticed |
| 532 | five kinds leave every table and the egress as they were, no dead letter | `a_repeated_or_changed_advice_and_a_second_answer_time_leave_every_table_and_the_egress_as_they_were` | read the test whole. Plants: X54 noticed; X55 noticed |
| 533 | two kinds: exactly the changed record is dead-lettered, reason 11 | `of_the_kinds_of_version_6_only_two_make_a_dead_letter_and_it_is_the_damaged_advice` and 1 more | read the test whole. Plants: X62 noticed |
| 534 | `advice_lost`: `legs` without bit 2; state 0 or state 2 with NO_APPROVAL | `an_approval_whose_advice_is_lost_ends_pending_or_cleared_without_an_approval` | read the test in part. Plants: X61 noticed |
| 535 | `manifest_for_edited` file counts: by status flag, then category 1..7, else other, whatever the CRC | `file_counts_of_a_version_6_base_take_code_7_for_an_advice_whatever_its_crc_and_8_for_no_kind` | read `edited.rs`. Plants: X35 noticed |
| 536 | a clearing has amount and payload bytes 0..16 of its request and zero in 16..64, also where `answer_ms` is not 0 | `a_file_of_version_two_to_five_is_the_expected_stream_byte_for_byte_and_its_statements_are_asked_for_behind_their_tick` and 1 more | read `encode`, `Leg::clearing`. Plants: G36 noticed |
| 537 | W14 at 6: nearest request before; smaller timestamp; amount; bytes 0..16; not named by an earlier clearing | `the_clean_hand_written_stream_with_advices_breaks_no_property` and 1 more | read `clearing` in `check.rs`. Plants: C14 noticed |
| 538 | `orphan_clearing` at 6: target; place; bytes 0..16 of the request, zero after | `every_other_kind_of_the_lower_versions_leaves_advices_alone_and_looks_past_them` and 1 more | read `edit.rs:211`. Plants: X38 noticed |

## 6. My plants

82 small deliberate defects at version 6, all of my own making, each in the lane's code but the last. All are in one build of the head (`inspect/plant.py` applies them, `inspect/plants.patch` is the result) and each is switched on by the environment variable `INSPECT_PLANT`; with none switched on the build behaves as the head (run: with none switched on the plants build makes the set `standin` with the head's sha256, `inspect/logs/standin-own.log`; the whole programs without a plant were not run, so the baseline rests on this and on the tests that stayed green under each plant). For each plant I ran, in a shared slot, the tests whose `@spec` comments name the plant's lines ("named"; the map is the lane's `plants-map.tsv`); for the three plants that those tests did not notice (M34, X46b, X60) the five world programs were to be run whole, and Z216 against every program of the package; these runs did not get a slot (1.2) and are open. Results: `inspect/plants/named.tsv` and one log a plant, `inspect/plants/named-<plant>.log`. I read the red test of every plant against the defect: each is a test that checks the planted behaviour, by its name and by the place where it fails. Where the only red test is the world told a second time (`a_version_six_world_is_the_world_told_a_second_time_event_by_event`) I count it, because that test builds the events from a second telling of §4.8 with a stream function of its own (`src/world/gen_expected.rs`); G11 is such a plant, and the unit test of the advice's time (`an_advice_comes_whole_seconds_after_the_silence…`) does not see it, since it calls `answer` and `advice_ms` apart and not the place in `play` that joins them.


| Plant | File | The defect | Lines | Tests run | Result | Red tests |
|---|---|---|---|---|---|---|
| G01 | `generate/answers.rs` | the first millisecond of a silence is not silent | 478 480 | 4 named | noticed | `an_issuer_is_silent_from_the_first_millisecond_to_the_last_also_on_the_day_after_the_silence_began`, `a_silence_is_the_three_draws_of_its_issuer_and_day_in_order` |
| G02 | `generate/answers.rs` | the first millisecond after a silence is silent | 480 | 3 named | noticed | `an_issuer_is_silent_from_the_first_millisecond_to_the_last_also_on_the_day_after_the_silence_began` |
| G03 | `generate/answers.rs` | a silence that began before `start_date` is passed over | 480 | 3 named | noticed | `a_version_six_world_is_the_world_told_a_second_time_event_by_event`, `a_silence_that_began_on_the_day_before_the_range_reaches_into_it` |
| G04 | `generate/answers.rs` | the `OUTAGE` stream is keyed by day, then issuer | 478 | 2 named | noticed | `a_silence_is_the_three_draws_of_its_issuer_and_day_in_order`, `a_version_six_world_is_the_world_told_a_second_time_event_by_event` |
| G05 | `generate/answers.rs` | the issuer in the key of `OUTAGE` counts from 0 | 478 480 | 4 named | noticed | `a_silence_is_the_three_draws_of_its_issuer_and_day_in_order`, `an_issuer_is_silent_from_the_first_millisecond_to_the_last_also_on_the_day_after_the_silence_began` and 2 more |
| G06 | `generate/answers.rs` | `answer_ms` is the second draw, without the 1 | 479 | 2 named | noticed | `an_issuer_that_is_not_silent_takes_one_millisecond_more_than_the_second_draw_of_the_attempts_own_stream`, `a_version_six_world_is_the_world_told_a_second_time_event_by_event` |
| G07 | `generate/answers.rs` | the slow and the usual greatest time are exchanged | 479 | 2 named | noticed | `an_issuer_that_is_not_silent_takes_one_millisecond_more_than_the_second_draw_of_the_attempts_own_stream`, `a_version_six_world_is_the_world_told_a_second_time_event_by_event` |
| G09 | `generate.rs` | an answer exactly at the timer is late | 482 | 3 named | noticed | `an_approved_request_has_one_advice_exactly_when_its_answer_comes_after_the_timer` |
| G10 | `generate/answers.rs` | the advice's delay is the draw, without the 1 | 483 | 2 named | noticed | `an_advice_comes_whole_seconds_after_the_silence_or_after_a_request_that_was_merely_slow`, `a_version_six_world_is_the_world_told_a_second_time_event_by_event` |
| G11 | `generate.rs` | the advice is timed from the request, not from the end of the silence | 483 | 2 named | noticed | `a_version_six_world_is_the_world_told_a_second_time_event_by_event` |
| G12 | `generate/answers.rs` | of two silences the earlier end is taken | 484 | 2 named | noticed | `a_request_that_two_silences_cover_waits_for_the_later_end_of_the_two`, `a_version_six_world_is_the_world_told_a_second_time_event_by_event` |
| G13 | `generate.rs` | the advice carries the amount plus 1 | 485 | 2 named | noticed | `the_set_standin_has_the_digest_and_the_identity_held_for_this_generator_version`, `a_file_of_version_two_to_five_is_the_expected_stream_byte_for_byte_and_its_statements_are_asked_for_behind_their_tick` |
| G14 | `generate.rs` | an advice exactly at the end of the range is written | 486 | 3 named | noticed | `an_advice_exactly_at_the_end_of_the_range_is_counted_as_beyond_and_one_second_before_it_written` |
| G15 | `generate.rs` | an advice beyond the range is not counted | 486 505 | 4 named | noticed | `a_version_six_world_is_the_world_told_a_second_time_event_by_event`, `an_advice_exactly_at_the_end_of_the_range_is_counted_as_beyond_and_one_second_before_it_written` and 1 more |
| G16 | `generate.rs` | advices of one instant stand by descending approval slot | 487 | 2 named | noticed | `a_version_six_world_is_the_world_told_a_second_time_event_by_event`, `an_advice_stands_behind_every_other_message_of_its_instant_and_advices_of_one_instant_by_approval_slot` |
| G17 | `generate.rs` | no clearing is drawn where the advice is beyond the range | 488 | 2 named | noticed | `the_clearing_of_a_request_that_the_network_approved_is_drawn_as_at_version_five_whether_its_advice_comes_or_not`, `a_version_six_world_is_the_world_told_a_second_time_event_by_event` |
| G36 | `generate.rs` | a clearing of version 6 carries an answer time | 536 | 2 named | noticed | `the_set_standin_has_the_digest_and_the_identity_held_for_this_generator_version`, `a_file_of_version_two_to_five_is_the_expected_stream_byte_for_byte_and_its_statements_are_asked_for_behind_their_tick` |
| F489 | `generate.rs` | every account of a version 6 world has a limit of 90,000,000 | 489 | 1 named | noticed | `the_set_standin_holds_an_approval_of_the_network_above_what_the_account_had_left` |
| F490 | `generate.rs` | a version 6 world has no request limits | 490 | 1 named | noticed | `the_set_standin_holds_an_approval_of_the_network_for_an_account_whose_request_limit_is_used_up` |
| F491 | `generate.rs` | no purchase of a version 6 world is above 15,000 | 491 | 1 named | noticed | `the_set_standin_holds_for_each_limit_of_the_network_a_refusal_for_that_one_alone` |
| F492 | `generate.rs` | no advice is written at all | 492 | 1 named | noticed | `the_set_standin_holds_a_checkpoint_with_an_approval_of_the_network_that_waits_and_one_that_is_open` |
| F493 | `generate.rs` | advices beyond the range are moved to the last second of it | 493 | 1 named | noticed | `the_set_standin_ends_with_an_approval_of_the_network_in_each_of_four_states` |
| F494 | `generate.rs` | no advice is written after the time of its clearing | 494 | 1 named | noticed | `the_set_standin_holds_an_advice_behind_its_clearing_and_in_a_later_window` |
| F495 | `generate/answers.rs` | silences last from midnight for the whole day and no answer is slow | 495 | 1 named | noticed | `the_set_standin_holds_a_request_the_issuer_approves_on_a_day_on_which_the_network_had_answered_for_it` |
| F496 | `params.rs` | in the set `standin` every payer pays in full | 496 | 1 named | noticed | `the_set_standin_holds_an_account_with_a_late_fee_and_a_posted_approval_of_the_network` |
| B_NOLATE | `generate/answers.rs` | no request is late at all (the lane's own plant for 491, 492 and 496) | 489 490 491 492 493 494 495 496 | 8 named | noticed | `the_set_standin_holds_an_advice_behind_its_clearing_and_in_a_later_window`, `the_set_standin_holds_a_checkpoint_with_an_approval_of_the_network_that_waits_and_one_that_is_open` and 6 more |
| P22 | `params.rs` | `standin()`: `end_date` one day earlier | 465 | 1 named | noticed | `the_set_standin_is_the_set_limits_with_the_changes_that_the_design_lists` |
| P22b | `params.rs` | `standin()`: `request_limit_spread_days` 27 | 465 | 1 named | noticed | `the_set_standin_is_the_set_limits_with_the_changes_that_the_design_lists` |
| P23 | `params.rs` | `set_rules_version(6)` from below resets the payment settings | 466 | 1 named | noticed | `rules_version_6_gives_the_default_settings_a_version_lacks_keeps_those_it_has_and_changes_nothing_else` |
| P24 | `params.rs` | `set_rules_version` down from 6 resets the late fee amounts | 468 | 1 named | noticed | `a_lower_rules_version_removes_the_stand_in_settings_and_what_it_does_not_have_and_keeps_the_rest` |
| P25 | `params.rs` | the refusal of a setting at another version lacks the setting's name | 469 | 1 named | noticed | `a_stand_in_setting_at_any_version_but_6_is_exit_64_names_the_setting_and_changes_nothing` |
| P26a | `params.rs` | `standin_day_count` has no upper bound | 470 | 1 named | noticed | `a_stand_in_setting_outside_its_range_is_exit_64_and_named_by_validate_and_generate_whatever_the_target_holds` |
| P26b | `params.rs` | `advice_delay_max_s` accepts one more than its greatest value | 470 | 1 named | noticed | `a_stand_in_setting_outside_its_range_is_exit_64_and_named_by_validate_and_generate_whatever_the_target_holds` |
| P26c | `params.rs` | `outage_permille` accepts 1001 | 470 | 1 named | noticed | `a_stand_in_setting_outside_its_range_is_exit_64_and_named_by_validate_and_generate_whatever_the_target_holds` |
| P26d | `params.rs` | `answer_slow_max_ms` accepts 0 | 470 | 1 named | noticed | `a_stand_in_setting_outside_its_range_is_exit_64_and_named_by_validate_and_generate_whatever_the_target_holds` |
| P27a | `params.rs` | `standin_timer_ms` refuses its greatest value 4,294,967,294 | 471 | 1 named | noticed | `stand_in_settings_on_the_edge_of_their_accepted_values_are_accepted_and_read_back` |
| P27b | `params.rs` | `standin_max_amount` refuses 0 | 471 | 1 named | noticed | `stand_in_settings_on_the_edge_of_their_accepted_values_are_accepted_and_read_back` |
| P28 | `params.rs` | `Rules::of(6)` has `answer_slow_max_ms` 10,001 | 472 | 1 named | noticed | `the_rules_of_6_are_those_of_5_with_the_default_settings_of_stand_in` |
| P29 | `params.rs` | the values of `standin_max_amount` and `standin_day_sum` are exchanged in the lines | 497 502 | 2 named | noticed | `the_parameter_lines_of_version_6_go_on_to_the_delay_of_an_advice`, `a_version_6_manifest_is_the_version_5_text_with_ten_parameters_and_three_counts_more` |
| M30 | `manifest.rs` | the lines `advices` and `advices_beyond_range` are exchanged, in writer and reader | 498 | 2 named | noticed | `a_version_6_manifest_is_the_version_5_text_with_ten_parameters_and_three_counts_more` |
| M31 | `manifest.rs` | `records_advice` stands after `records_tick`, in writer and reader | 498 | 2 named | noticed | `a_version_6_manifest_is_the_version_5_text_with_ten_parameters_and_three_counts_more` |
| M34 | `manifest.rs` | the writer leaves out `records_advice` where the count is 0 | 503 498 500 | 6 named | not noticed by the tests that cite the line |  |
| C35a | `check.rs` | W3 does not look at the reserved bytes of an advice | 507 | 3 named | noticed | `w3_lets_an_authorization_leg_alone_carry_an_answer_time_and_nothing_behind_it` |
| C35b | `check.rs` | W3 lets a clearing carry an answer time | 507 | 3 named | noticed | `w3_lets_an_authorization_leg_alone_carry_an_answer_time_and_nothing_behind_it` |
| C35c | `check.rs` | W3 lets an advice carry an answer time | 507 | 3 named | noticed | `w3_lets_an_authorization_leg_alone_carry_an_answer_time_and_nothing_behind_it` |
| C37 | `check.rs` | W15 does not order advices among themselves | 509 | 2 named | noticed | `w15_places_advices_after_every_other_message_and_before_the_end_by_approval_slot` |
| C40a | `check.rs` | W11 does not look at the `domain_id` of an advice | 512 | 1 named | noticed | `w11_is_reported_for_an_advice_whose_slots_or_issuer_do_not_agree` |
| C40b | `check.rs` | W11 does not look at the issuer of an advice | 512 | 1 named | noticed | `w11_is_reported_for_an_advice_whose_slots_or_issuer_do_not_agree` |
| C40c | `check.rs` | W11 does not look at the account of an advice | 512 | 1 named | noticed | `w11_is_reported_for_an_advice_whose_slots_or_issuer_do_not_agree` |
| C42 | `check.rs` | W21 takes an `AUTH_RECORD` leg for the request | 514 | 4 named | noticed | `w21_is_reported_for_an_advice_of_another_amount_a_second_one_and_one_without_a_request_before_it` |
| C44 | `check.rs` | W16 is not judged where the manifest says 0 advices | 513 | 1 named | noticed | `w16_is_reported_for_a_number_of_advices_that_is_not_the_files` |
| C14 | `check.rs` | W14 compares 20 payload bytes at version 6 | 537 | 2 named | noticed | `the_clean_hand_written_stream_with_advices_breaks_no_property`, `w14_compares_the_amount_and_the_first_sixteen_payload_bytes_of_a_clearing_with_its_request` |
| X46a | `mutate.rs` | the mutated manifest has `advices_beyond_range` 0 | 519 | 4 named | noticed | `a_mutated_manifest_of_version_6_counts_the_advices_of_the_stream_and_keeps_those_of_the_world`, `every_kind_once_breaks_on_a_version_6_stream_what_the_design_names_and_draws_every_reason` |
| X46b | `edited.rs` | the manifest of an edited stream has as `advices` the number in the file | 519 | 4 named | not noticed by the tests that cite the line |  |
| X47 | `mutate/edit.rs` | `advice_repeated` puts the copy directly after the advice | 521 | 1 named | noticed | `advice_repeated_inserts_a_copy_directly_after_the_next_tick` |
| X48 | `mutate/targets.rs` | `advice_late` goes by a clearing before the advice | 522 531 | 14 named | noticed | `a_kind_of_version_6_touches_its_target_and_three_of_them_a_request_or_a_clearing_as_well`, `advice_late_takes_the_first_of_two_clearings_behind_the_advice_and_none_before_it` and 1 more |
| X49 | `mutate/edit.rs` | `advice_before_request` puts the advice between the two legs | 523 | 1 named | noticed | `advice_before_request_moves_the_advice_to_directly_before_the_request_it_names` |
| X51 | `mutate/edit.rs` | `advice_payload_nonzero` draws the byte from 47 | 525 | 1 named | noticed | `advice_payload_nonzero_sets_one_payload_byte_from_16_on_to_1` |
| X52 | `mutate/edit.rs` | `advice_bad_timestamp` offers its four times in another order | 526 | 1 named | noticed | `advice_bad_timestamp_gives_the_advice_one_of_four_times_outside_the_range` |
| X53a | `mutate/targets.rs` | `advice_stray` names the account's first request of any timing | 527 531 | 13 named | noticed | `advice_stray_inserts_a_copy_that_names_the_accounts_first_request_in_time_behind_the_tick_after_both`, `a_kind_of_version_6_touches_its_target_and_three_of_them_a_request_or_a_clearing_as_well` |
| X53b | `mutate/edit.rs` | `advice_stray` goes behind the TICK after the advice alone | 527 | 1 named | noticed | `advice_stray_inserts_a_copy_that_names_the_accounts_first_request_in_time_behind_the_tick_after_both` |
| X54 | `mutate/edit.rs` | `answer_legs_differ` changes the `AUTH_DECIDE` leg | 528 532 | 2 named | noticed | `answer_legs_differ_changes_the_answer_time_of_the_record_leg_alone`, `a_repeated_or_changed_advice_and_a_second_answer_time_leave_every_table_and_the_egress_as_they_were` |
| X55 | `mutate/edit.rs` | the inserted copy has the new answer time in its first leg only | 529 530 532 | 3 named | noticed | `late_request_answered_inserts_a_copy_of_both_legs_that_is_answered_at_once`, `answered_request_late_inserts_a_copy_of_both_legs_that_is_never_answered` |
| X55b | `mutate/edit.rs` | the copy is inserted before the request | 529 530 | 2 named | noticed | `late_request_answered_inserts_a_copy_of_both_legs_that_is_answered_at_once`, `answered_request_late_inserts_a_copy_of_both_legs_that_is_never_answered` |
| X56 | `mutate/targets.rs` | late and in time are told apart by `>=` | 531 | 13 named | noticed | `a_kind_of_version_6_touches_its_target_and_three_of_them_a_request_or_a_clearing_as_well`, `advice_stray_inserts_a_copy_that_names_the_accounts_first_request_in_time_behind_the_tick_after_both` and 3 more |
| X59 | `request.rs` | the names of kinds 63 and 64 are exchanged in the list of version 6 | 516 | 1 named | noticed | `version_1_has_the_first_33_kinds_versions_2_and_3_the_first_45_version_4_46_version_5_all_53_and_no_other_version_any` |
| X60 | `mutate/targets.rs` | a base whose legs have two answer times is not refused (the lane's decision) | 528 531 518 | 17 named | not noticed by the tests that cite the line |  |
| X61 | `mutate/edit.rs` | `advice_lost` moves the advice to the end of its window and removes nothing | 520 534 | 2 named | noticed | `advice_lost_removes_the_advice`, `an_approval_whose_advice_is_lost_ends_pending_or_cleared_without_an_approval` |
| X62 | `mutate/edit.rs` | `advice_bad_timestamp` offers `OPEN_NS`, a time inside the range | 526 533 | 3 named | noticed | `advice_bad_timestamp_gives_the_advice_one_of_four_times_outside_the_range`, `of_the_kinds_of_version_6_only_two_make_a_dead_letter_and_it_is_the_damaged_advice` and 1 more |
| X38 | `mutate/edit.rs` | the orphan clearing repeats the answer time of its request | 538 | 2 named | noticed | `an_orphan_clearing_repeats_the_first_sixteen_payload_bytes_of_its_request_and_not_its_answer_time`, `every_other_kind_of_the_lower_versions_leaves_advices_alone_and_looks_past_them` |
| X18 | `mutate/targets.rs` | the kinds that take any message pass advices by | 518 | 4 named | noticed | `kinds_that_choose_any_message_or_a_data_record_choose_advices_too`, `an_advice_addressed_to_a_wrong_slot_kind_goes_to_any_slot_but_an_approval_slot` |
| X31 | `mutate/targets.rs` | `answer_legs_differ` has only the requests in time as targets | 531 | 13 named | noticed | `a_kind_of_version_6_touches_its_target_and_three_of_them_a_request_or_a_clearing_as_well`, `answer_legs_differ_changes_the_answer_time_of_the_record_leg_alone` |
| Z216 | `src/proof/predict.rs` | `oracle_params` passes 0 for the four stand-in parameters | - | - | not run |  |
| G81 | `generate.rs` | the `AUTH_RECORD` leg of a request has the answer time 0 | 481 476 | 2 named | noticed | `with_every_issuer_in_time_a_version_6_file_is_that_of_version_5_but_for_the_answer_times`, `a_file_of_version_two_to_five_is_the_expected_stream_byte_for_byte_and_its_statements_are_asked_for_behind_their_tick` |
| M77a | `model.rs` | the model gets `standin_day_count` plus 1 | 477 | 2 named | noticed | `the_generators_oracle_answers_for_a_late_issuer_by_the_four_settings_of_a_version_six_world`, `the_set_standin_has_the_digest_and_the_identity_held_for_this_generator_version` |
| M77b | `model.rs` | the model gets the timer 2000 whatever the parameters say | 477 | 2 named | noticed | `the_generators_oracle_answers_for_a_late_issuer_by_the_four_settings_of_a_version_six_world` |
| M77c | `model.rs` | the model gets `standin_day_sum` plus 1 | 477 | 2 named | noticed | `the_generators_oracle_answers_for_a_late_issuer_by_the_four_settings_of_a_version_six_world` |
| M77d | `model.rs` | the model gets `standin_max_amount` plus 1 | 477 | 2 named | noticed | `the_generators_oracle_answers_for_a_late_issuer_by_the_four_settings_of_a_version_six_world` |
| C08 | `check.rs` | W9 lets the two legs of a request differ in `answer_ms` | 508 | 3 named | noticed | `w9_is_reported_for_legs_of_two_answer_times_and_for_an_advice_that_shares_its_message` |
| C10 | `check.rs` | W1 does not compare the number of advices with `records_advice` | 510 | 1 named | noticed | `a_data_record_of_category_7_is_counted_as_an_advice_at_version_6_and_as_other_elsewhere` |
| X24 | `mutate/edit.rs` | `advice_changed` leaves an advice of amount 1 as it is | 524 | 1 named | noticed | `advice_changed_gives_the_advice_the_amount_1_or_2` |
| X35 | `edited.rs` | the file counts of an edited version 6 stream count an advice as `records_other` | 535 | 1 named | noticed | `file_counts_of_a_version_6_base_take_code_7_for_an_advice_whatever_its_crc_and_8_for_no_kind` |

## 7. The lane's plants that were silent at first

The lane says 27 of its plants were silent in its first pass and were "sharpened" or got a test. Its first versions are not kept (its scratch directory is gone; `logs/plants/third-red.tsv` lists the 28 that were run again, not what they were before), so I cannot run the original defects. I took five of the lines on that list and put a plain defect of my own under each.

| Lane's plant | Line | My defect under the line | Result |
|---|---|---|---|
| 494 | WORLD-494 | F494: no advice is written after the time of its clearing | noticed by the line's test, with "the set does not show this" |
| 495 | WORLD-495 | F495: silences last whole days from midnight and no answer is slow, so the issuer never answers on a day on which the network did | noticed by the line's test |
| 496 | WORLD-496 | F496: every payer of the set pays in full, so no late fee | noticed by the line's test |
| 503 | WORLD-503 | M34: the writer leaves out `records_advice` where the count is 0 | not noticed by the six tests that cite 503, 498 and 500; the whole programs not yet run (1.2) |
| 514a | WORLD-514 | none built; read `w21_is_reported_for_an_advice_of_a_request_that_is_in_time_by_the_manifests_timer` (`tests/world-check/standin.rs:325`) | by reading: the test moves the manifest's timer across the answer time (1,999, 2,000, 2,001, 2,002) and the answer time across the timer (2,000, 2,001), so a comparison with a fixed timer or by `>=` is noticed |

The lane's sharpened plant for 503 writes `records_advice` under a version 5 manifest; that is the other half of the line ("none of them when it is any other number") and says nothing about the half M34 tests.

## 8. The digests of the versions 1 to 5

Run with the machine alone (`flock turnstile flock machine`), at `d4e03e54` in `repo`, 0 tracked files changed, release build made in this clone from this head; `NOTES/tools-main-pc/digests.sh` with both tables, each in a fresh `target/move`. Clock line before and after each: `back 0`.

- `digests-v5.table`: 12 rows, **ALL-SAME** (`inspect/logs/digests-v5.log`, `digests-v5.txt`; 03:37 to 03:44). slice `fd486ba3…`, payments `9d2750f6…`, fees `07d6462a…`, expiry `1ee4b27c…`, limits and limits-kill7 `a06ff7ac…`, hostile-expiry `a83e48a4…`, hostile-expiry-clearing_after_expiry `4f4c0a5d…`, hostile-limits `8fe064c7…`, rules3 `110d6ff5…`, rules4 `677b638f…`, year-rules4 `56155d4a…`. Every row: `check` exit 0 with 0 violations, `compare` exit 0.
- `digests-v4.table`: 20 rows, **ALL-SAME** (`inspect/logs/digests-v4.log`, `digests-v4.txt`; 03:44 to 04:16). The ten of slice, payments, fees, expiry, rules3, rules4, year `4f32e07e…`, year-rules3 `2e485bd6…` and year-rules4 each plain and with kill 7, and the two hostile ones.

The digest of the set `standin`: sha256 `8f1fdab0b469cd6de60a3253cd110334e809b11fa0b3ae7109ed77e17949215b`, identity `6eaeeb6f…719b`, held by `standin::the_set_standin_has_the_digest_and_the_identity_held_for_this_generator_version` (green in the leg; red under G13, G15, G36). The mutated set: `916176128477f9bb…0b9d`, held by the test of WORLD-474 (green in the leg); it has no second source, as the lane says.

## 9. The leg

`cargo test -p nc-gym-card -p nc-gym-card-oracle --no-fail-fast` at `d4e03e54`, machine alone, 03:12 to 03:33, clock `back 0` before and after; `inspect/logs/leg-d4e03e54.log`. It compiles.

- **48 results: 3,944 passed, 5 failed, 20 ignored; 3,969 test lines.**
- The leg before (`NOTES/out/v6/E6/logs/leg.log`, `453f562b`): 3,973 passed, 1 failed, 20 ignored; 3,994 lines, of which 214 are `tests/settle.rs` a second time, so 3,780 names.
- **No name is gone.** 189 are new: library 41, `world-params` 19, `world-check` 15, `world-gen` 12, `world-mutate` 6, and the oracle's `tests/standin.rs` 84 and `tests/standin_lines.rs` 12 (`inspect/logs/names-e6.txt`, `names-head.txt`; names compared with their program).
- The five failures: the four of 1.1 and the pipeline's `mutants::every_fragment…` (3.2).
- What the lane did not run whole: the library, 1,000 passed, 1 failed, 2 ignored, with all 97 tests of `proof::check` passed; and the two programs that hold the modules `tests/version-3` and `tests/version-4`, which the lane edited in `44a6ccef`: `proof-check` 126 passed, 1 failed, and `proof-core` 298 passed, 2 failed. The three failures there are those of 1.1; none comes from the literals the lane changed in the two modules.
- The world's own: `world-params` 177 passed, 3 ignored; `world-check` 124; `world-gen` 68; `world-mutate` 28. These are the lane's numbers.

## 10. The other things asked

### 10.1 The third model and my own generation of `standin`

- Run: `third-model/stand-in/standin_world.py` (with `PYTHONPATH=../mid-year-rule`, through the light queue) prints sha256 `8f1fdab0…215b`, 4,349 records, 199 advices, 8 beyond the range; targets: every advice kind 199, `advice_late` 76, `answer_legs_differ` 1,530, `late_request_answered` 262, `answered_request_late` 1,268 (`inspect/logs/third-model-standin.txt`).
- Run: my own generation of the set through the library (`inspect/inspect_standin.rs`, a test program added to my plants clone with no plant switched on; `inspect/logs/standin-own.log`): the same sha256, 4,349 records (16 openings, 1,530 requests of two legs, 802 clearings, 36 payments, 8 limits, 199 advices, 151 TICKs, 76 CHECKPOINTs, the end), `advices_beyond_range` 8, and `world::check` finds nothing. The numbers of targets agree with the model's too: `mutate` takes 199 `advice_lost`, 76 `advice_late`, 1,530 `answer_legs_differ`, 262 `late_request_answered` and 1,268 `answered_request_late`, and refuses one more of each with 64.
- **What the equality is worth.** The model was written before the code, to choose the values of the set; the text's numbers (4,349 records) come from it. It decides approvals by a model of its own and not by the oracle, so the equal bytes also say that the two agree on which late requests the network approves. Its `silence()` has the shape of `silent_until` (the day before and the day, the later end), and both read the same sentences of §4.8, so a misreading shared through the text (the issuer counted from 1 in the key, the UTC day) would not show. The lane could read the model's folder. The equality covers one seed and one set: not an advice exactly at the end of the range, not the bounds of the settings, not the manifest's text, not the bytes of a mutated stream. For those the tests and the plants of section 6 are the evidence.

### 10.2 Versions before must not move

- Run: the digests of section 8.
- Read, for a path by which version 6 could change an earlier draw. I found none. Below version 6 `params.rules.standin()` is `None`: the answer time is 0, no stream of the concerns 14 to 16 is opened, and `answered_after(leg, 0)` seals the bytes as before. The three concerns draw from streams keyed by their own number, so they cannot shift another stream at version 6 either (WORLD-475; G-plants do not touch it, the lane's test `every_purchase_is_attempted_alike_under_any_stand_in_settings_and_at_version_5` holds it, taken from the lane). `Place::Advice` is the last place of the order.
- Tests that hold it: the pinned digests of the reference stream, of the mutated reference stream and of the sets `payments`, `fees`, `expiry` and `limits`, and `a_file_of_version_two_to_five_is_the_expected_stream_byte_for_byte…`; all green in the leg. By `git diff 453f562b d4e03e54` the lane changed no pinned 64-digit value (it added two, for `standin`) and removed no test function.
- The one thing that did move at the versions 1 to 5 is the text of 1.1.

### 10.3 No silent arm

Read, every `match` over a rules version or over `Rules` in the lane's files, and a `grep` for `== 5`, `>= 5`, `== 6`, `>= 6` in them.

- `src/world/params.rs`: the matches over `Rules` (the accessors `payments`, `late_fees`, `holds`, `limits`, `standin`, `version`, `parts_mut`) name every variant and have no catch-all; a `V7` will not compile until each is written. `Rules::of` ends in `other => Unknown(other)`: 7 is unknown, loudly. `set_rules_version` ends in `_ => Err(64)`. `not_of_this_version` takes the last version from `RULES_VERSIONS`.
- `src/world/request.rs:86`, `mutation_kinds`: `_ => &[]`. At 7 it gives no kind, so every request is refused with 64: wrong at 7 but not silent, and the line (WORLD-287) says "none for another value".
- `src/world/check.rs`, `mutate/targets.rs`, `edited.rs`: what belongs to version 6 is asked through `rules.standin().is_some()`, so it follows whatever later version has the settings; `check.rs:151` maps an unknown version to property W1.
- No `== 5`, `>= 5` or `== 6` in the lane's files outside tests.
- Not the lane's, read on the way: `wire` has `rules_version == 6` in `LegPayload::reserved_is_zero_at`, `7 if rules_version == 6` in `RecordKind::from_code`, and `_ => 4` in `RecordKind::all`. At version 7 these would say that an advice is no record and that an answer time is a non-zero reserved byte. For the pipeline lane.

### 10.4 The two commits outside the world's files

- `b062c34d`: one arm `Rules::V6` in `src/proof/compare/payments.rs` and two counts in a full literal of `tests/proof-core/support.rs`. `44a6ccef`: four fields passed on in `oracle_params` (`src/proof/predict.rs:63` to `66`) and the four as 0 in nine test literals. Read: each is the least that compiles. Together 10 files, 21 lines added, 8 removed; nothing else outside the world's and the oracle's files differs between `453f562b` and the head (`git diff --stat`).
- At the versions 1 to 5 nothing changes: the oracle reads the four fields only where `rules_version >= 6` (`oracle/src/plan.rs:108` to `130`, read), and the digests of section 8 are the run.
- Whether a test would notice zeros at version 6: 3.3.

### 10.5 The decision

`world::mutate` refuses a base of version 6 with exit 65 when the two legs of a request have different answer times (`targets.rs:159`).

- **Does a line ask for it?** No. `world-design.md` §8.1 step 4 speaks of "a base whose records lack the structure that the targets and places rely on"; no line of the specs file states step 4, and the test cites WORLD-132, which is about step 2 (2.1).
- **The other reading.** Such a base is accepted: the kinds 62 to 64 go by the answer time of the `AUTH_DECIDE` leg, as W21 does (WORLD-514 says "the first such `AUTH_DECIDE` leg"), and `answer_legs_differ` on a request whose legs already differ has a defined result by WORLD-528.
- **Which is right.** A base must be a well-formed stream (§8.1), and a well-formed stream of version 6 has equal answer times in both legs (W9, WORLD-508). `mutate` does not run `world::check` on its base, so step 4 is where a base that is not well-formed is met. The refusal follows the design's sentence. I take the lane's reading as the better one.
- **What it costs later lanes.** Little. `generate` never writes unequal legs (WORLD-481; plant G81 is noticed), a mutated stream cannot be a base (WORLD-132), so only a base written by hand or edited is refused. A lane that wants to mutate such a stream has to go through `manifest_for_edited`, as before version 6. The refusal is the stricter reading and can be loosened without changing a byte of any stream.

### 10.6 Nothing under `crates/` or `conformance/`

Run: `git diff a3964d8f d4e03e54 -- crates conformance` is empty. `git diff a3964d8f d4e03e54 -- docs` is empty too: the lane changed no text and no marker.

## 11. Breaks

In the form of `gym/card-year/BREAKS.md`. The last entry on the branch is B-111; the number below is mine, taken in this page only, and the joining lane gives the real one.

## B-112 Three tests pin the text of a refusal that names the versions, and version 6 in the world changes that text

- Class: harness
- Status: open
- Claim: the tests of the card year are green at a head that is handed over (`AGENTS.md`, "Green before merge"), and the lane's page: "Nothing changes at versions 1 to 5"
- Found by: the whole leg at `d4e03e54` with the machine alone; no seed, the three tests draw nothing (the commands they run take the seed of the set `slice`, `4341524459454152`)
- Reproduce: at `d4e03e54`, `cargo test -p nc-gym-card --test proof-core a_hold_flag_below_version_4_is_refused_as_such_before_anything_exists`, `cargo test -p nc-gym-card --test proof-core a_fee_flag_at_version_1_or_2_is_refused_as_such_before_anything_exists`, `cargo test -p nc-gym-card --test proof-check at_version_6_check_and_run_refuse_the_manifest_and_judge_nothing`
- What happened: expected, green. Observed, `generate --hold-days 9: 64 hold_days is a setting of rules versions 4 to 6, and these are parameters of version 1` against the pinned "rules versions 4 and 5"; `late_fee_first is a setting of rules versions 3 to 6` against "versions 3, 4 and 5"; and "this program follows 1 to 6" against the pinned "rules_version is 99, this program follows 1 to 5"
- Root cause: `5e5b4d27` made `Rules::of(6)` a known version and gave the refusals of `WorldParams::set` one sentence with the first and the last version; the tests that pin the old sentences are in files of other lanes, and the lane did not run them
- Fix: none yet; three literals (1.1)

## 12. What I did not verify

- **Four runs that did not get a slot.** From about 04:50 to 06:50 runs of other sessions that take the machine alone stood one behind another at the turnstile (up to seven at once), and a run in a shared slot waits behind all of them; my last driver waited 1 h 25 min and was then stopped. Open: M34, X46b and X60 against the five world programs whole; the plants build with no plant against the same (the baseline); Z216 against every program of the package. To do them: a clone at `d4e03e54`, `python3 inspect/plant.py CLONE`, `cargo test --no-run -p nc-gym-card` (log to `CLONE/../logs/build-plants3.log`, which `z216.sh` reads for the names of the programs), then `inspect/drive2.sh CLONE inspect/plants`; `plants/whole.list` holds the four names. What I say of these four in 1.2, 2.1 and 3.3 is by reading.
- The oracle (`cc/v6-oracle` up to `9df4fb09`) and the pipeline's commits: not mine. Where a test of the world goes through the oracle, I took the oracle as right.
- That the lane's tests were red before its code (2.2), and the lane's 216 plants: taken from the lane, except the five lines of section 7.
- The lines with "No plant of mine" in section 5 (467, 473, 474, 475, 499, 501, 504, 506, 511, 515, 517): read against the code; for the tests I read the names and, where section 5 says so, the bodies.
- The lane's digests at `5d8facdf` and `5e5b4d27`: not repeated; I ran the head.
- WORLD-474's value: no second source exists; I did not make one.
- The GnuCOBOL leg, `cargo publish --dry-run`, `cargo test --workspace` and the release run of `settle`: not asked and not run. The lane touches no crate and no manifest of a package.
- A run of a version 6 stream through `card-year run` at this head.
- The worktree `~/projects/nanocrick-v6-world` itself: I read the branch from the repository, not the worktree's files, and did not check that the worktree is clean.
