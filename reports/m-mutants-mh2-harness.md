# Mutation hunt mh2-harness: the program that attacks and judges

Head `07d780e6cf05`. Every defect was compiled in at once behind a switch and turned on alone, by number; its plain patch is `~/projects/card-year-run/mutants/mh2-harness/patches/<number>.patch`.

## Running log

| No | File | Line | The changed line now reads | Verdict |
|---|---|---|---|---|
| 1 | `compare.rs` | 599 | `let slots: Vec<u32> = image.slots.chunks_exact(64).zip(table.chunks_exact(64)).zip(0..).filter(\|((a, b), _)\| a != b && !(image.slots.as_ptr_range().end == a.as_ptr_rang` | killed by `proof::compare::tests::a_change_of_any_one_byte_of_any_slot_kind_is_reported_at_its_slot_and_field` |
| 2 | `compare.rs` | 545 | `let state = \|l: &EpochLine\| (l.ingress, l.egress, l.dlq, l.state_root, [0; 128]);` | killed by `proof::compare::tests::two_lines_of_one_epoch_that_differ_are_a_difference_whichever_comes_first_and_whichever_epoch_is_asked_for` |
| 4 | `compare.rs` | 546 | `self.get(epoch_id).windows(2).take(1).any(\|pair\| state(&pair[0]) != state(&pair[1]))` | passed 75 fast tests of nc_gym_card  |
| 3 | `compare.rs` | 651 | `(false).then_some(Difference::Timestamp { epoch_id, engine, record })` | killed by `proof::compare::tests::a_barrier_timestamp_that_is_not_the_checkpoints_is_a_difference_although_image_and_line_agree` |
| 5 | `compare.rs` | 427 | `c.difference = expected.sink_difference(SinkName::Egress, &subject.egress()?, Some(at.egress));` | killed by `proof::compare::tests::an_extra_record_or_a_partial_one_at_the_end_is_reported_after_the_last_expected` |
| 6 | `compare.rs` | 429 | `c.difference = expected.sink_difference(SinkName::Dlq, &subject.dlq()?, Some(at.dlq));` | killed by `proof::compare::tests::a_sink_that_ends_early_or_late_is_printed_as_such` |
| 7 | `compare.rs` | 169 | `!self.compared.is_empty() && self.sinks_whole.is_some() && self.not_committed.is_empty() && self.difference.is_none() && true` | killed by `proof::compare::tests::a_pass_needs_an_epoch_the_sinks_no_epoch_missing_and_no_difference` |
| 8 | `compare.rs` | 169 | `!self.compared.is_empty() && self.sinks_whole.is_some() && true && self.difference.is_none() && self.lost.is_none()` | killed by `proof::compare::tests::a_case_that_differs_or_compared_nothing_fails_the_suite` |
| 9 | `compare.rs` | 726 | `cases.extend(FURTHER_SEEDS[1..].iter().map(\|&seed\| OracleCase { id: format!("golden-seed-{seed}"), seed: Some(seed), ..case("golden", EpochSelection::All) }));` | killed by `proof::compare::tests::the_long_scale_adds_ten_streams_with_the_parameters_of_golden_and_ten_different_seeds` |
| 10 | `compare.rs` | 827 | `report.floor(AGREES, report.cases_passed);` | killed by `proof::compare::tests::a_suite_that_judged_fewer_cases_than_it_ran_does_not_pass_and_still_reports_the_others` |
| 11 | `compare.rs` | 822 | `report.notes.push(failure(report.scale, &case.id, &e.to_string()));` | killed by `proof::compare::tests::a_case_that_panics_is_a_failed_case_with_the_message_and_the_others_are_reported` |
| 13 | `compare.rs` | 723 | `cases.push(case("slice", if false { EpochSelection::All } else { EpochSelection::Last }));` | killed by `proof::compare::tests::slice_is_compared_at_its_last_barrier_at_release_and_at_every_barrier_at_long` |
| 12 | `compare.rs` | 735 | `if scale == Scale::Long {` | killed by `proof::compare::tests::the_release_and_long_scales_add_one_stream_for_each_mutation_kind_of_version_2_alone` |
| 14 | `compare.rs` | 595 | `if false {` | killed by `proof::compare::tests::an_image_of_another_epoch_is_a_difference` |
| 15 | `compare.rs` | 585 | `if header.slot_count != plan.slot_count() \|\| image.slots.len() != size \|\| false {` | killed by `proof::compare::tests::an_image_with_another_slot_count_or_profile_is_refused_and_is_no_difference` |
| 17 | `check.rs` | 322 | `let earliest = u64::from(cut) + 20;` | killed by `proof::check::tests::v6_reports_a_statement_with_a_wrong_closing_or_due_day` |
| 16 | `check.rs` | 313 | `f.equal(Invariant::V(3), id, "previous_balance", if cycle == 0 { previous } else { last }, previous);` | killed by `proof::check::tests::v3_reports_a_cut_statement_that_is_unmarked_misnumbered_or_out_of_the_chain` |
| 18 | `check.rs` | 321 | `f.require(dom(closing) == cycle_day && closing <= cut, v6, id, "closing_day", expected, closing);` | passed 21 fast tests of nc_gym_card cut off after 45 s |
| 20 | `check.rs` | 475 | `f.require(code != response::NONE, v10, id, "response", "a code of a decline", code);` | killed by `proof::check::tests::v10_reports_a_declined_request_without_record_or_reason_or_with_an_unflagged_posting` |
| 19 | `check.rs` | 466 | `state::OPEN => posted == 0,` | killed by `proof::check::tests::v9_reports_a_posting_of_the_right_amount_in_states_pending_and_open` |
| 21 | `check.rs` | 483 | `f.require(posted >= request, v11, id, "posted", format_args!("more than {request}"), posted);` | killed by `proof::check::tests::v11_reports_an_over_cleared_flag_without_an_approved_cleared_and_exceeded_request` |
| 22 | `check.rs` | 502 | `for kind in SlotKind::ALL.map(\|k\| if k == SlotKind::World { SlotKind::Auth } else { k }) {` | killed by `proof::check::tests::payments::v13_leaves_the_payment_fields_out_at_version_2_and_reports_every_byte_that_is_still_reserved` |
| 24 | `check.rs` | 554 | `f.require(records >= u64::from(approved), v17, id, "approval_slot", format_args!("{} egress records", u64::from(approved)), records);` | killed by `proof::check::tests::v17_counts_the_approved_entries_of_the_decision_log` |
| 23 | `check.rs` | 527 | `f.require(true, v17, 0, "egress_record_offset", format_args!("{promised} records in the egress file"), there);` | killed by `proof::check::tests::v17_reports_an_egress_file_that_ends_before_the_images_offset` |
| 25 | `check.rs` | 583 | `state::OPEN => to != state::PENDING,` | passed 21 fast tests of nc_gym_card cut off after 45 s |
| 26 | `check.rs` | 573 | `if let Some(at) = reserved(SlotKind::Statement, rules_version).iter().flat_map(Clone::clone).find(\|&at\| false) {` | killed by `proof::check::tests::payments::at_version_1_a_byte_of_a_payment_field_breaks_v13_alone_and_is_named_as_reserved` |
| 27 | `check.rs` | 424 | `for note in payments.iter().filter(\|note\| note.taken && note.position <= input.header.ingress_record_offset) {` | passed 16 fast tests of nc_gym_card cut off after 45 s |
| 28 | `check.rs` | 652 | `let taken = highest.get(&account).is_none_or(\|&last\| number >= last);` | passed 21 fast tests of nc_gym_card cut off after 45 s |
| 47 | `kills.rs` | 210 | `for _ in started..started {` | killed by `proof::kills::tests::a_kill_that_was_never_started_did_not_land_and_one_that_could_not_be_judged_is_in_neither_count` |
| 46 | `kills.rs` | 216 | `count.failed += 0;` | killed by `proof::kills::tests::a_finished_schedule_over_year_that_was_not_compared_does_not_pass_as_a_single_case_or_in_the_suite` |
| 49 | `kills.rs` | 96 | `if seeds > 1 && stream != YEAR {` | killed by `proof::kills::tests::a_larger_scale_runs_every_case_of_the_smaller_ones_under_the_same_id` |
| 48 | `kills.rs` | 280 | `sums.push(("a dlq kill landed above a committed DLQ offset of 0".into(), count(&\|_, kill, _, dlq\| kill.class == Dlq && true)));` | killed by `proof::kills::tests::the_suite_fails_when_a_class_a_commit_kind_an_after_a_dlq_kill_or_survivor_0_was_never_reached` |
| 50 | `kills.rs` | 183 | `drop(failure);` | killed by `proof::kills::tests::the_kept_run_is_compared_while_its_outputs_are_there_and_removed_only_when_it_passed` |
| 51 | `kills.rs` | 226 | `if aimed {` | killed by `proof::kills::tests::a_finished_schedule_over_year_that_was_not_compared_does_not_pass_as_a_single_case_or_in_the_suite` |
| 52 | `kills.rs` | 233 | `if made == 0 && wanted > 0 && run.end.failed.is_empty() {` | killed by `proof::kills::tests::a_run_in_which_a_check_was_never_made_does_not_pass_in_the_suite_or_as_a_single_case` |
| 54 | `barriers.rs` | 709 | `for start in [id(PRODUCT_EPOCH - 1), id(PRODUCT_EPOCH - 1)] {` | killed by `proof::barriers::tests::a_pair_of_the_full_product_that_was_not_run_fails_the_suite_at_scale_long` |
| 53 | `barriers.rs` | 696 | `if end.is_none() {` | killed by `proof::barriers::tests::a_commit_that_leaves_out_the_sync_of_the_dlq_or_a_page_of_its_image_fails_the_suite_although_every_check_holds` |
| 55 | `barriers.rs` | 756 | `if matches!(result.case, Case::Chain { cut: Some(_), .. }) && result.kills.first().is_some_and(\|k\| k.evidence.phase == Phase::Commit && false) {` | killed by `proof::barriers::tests::a_torn_write_whose_file_nobody_read_and_a_write_no_tear_of_which_shows_fail_the_suite` |
| 56 | `barriers.rs` | 812 | `failures.extend((0..calls - 1).filter(\|n\| !hit.contains_key(n)).map(\|n\| format!("{name}: commit call {n} of {calls} was never killed")));` | passed 20 fast tests of nc_gym_card cut off after 45 s |
| 58 | `barriers.rs` | 769 | `if made < due {` | passed 24 fast tests of nc_gym_card cut off after 45 s |
| 57 | `barriers.rs` | 831 | `kills.filter(\|k\| k.images.is_some_and(\|i\| i.files >= 1 && valid(i.valid))).map(\|k\| k.evidence.ordinal).collect()` | killed by `proof::barriers::tests::a_restore_call_that_was_never_hit_fails_the_suite_and_so_does_a_restore_of_unknown_length` |
| 59 | `barriers.rs` | 1054 | `if found[..cut] == whole[..cut] && found != whole {` | killed by `proof::barriers::tests::a_copied_run_directory_has_every_file_and_a_life_in_it_changes_nothing_in_the_original` |
| 60 | `barriers.rs` | 1063 | `Ok(digest(&read(files::EGRESS)?, &Vec::new(), &export_bytes(&image)))` | passed 24 fast tests of nc_gym_card cut off after 45 s |
| 41 | `schedule.rs` | 299 | `let old = if kind == CommitKind::Rewrite { [0; 128] } else { timeline.epochs[g as usize - 2].header };` | killed by `a_torn_header_from_the_cache_installs_the_epoch_when_the_old_header_two_epochs_back_ends_alike` |
| 61 | `barriers.rs` | 669 | `failures.extend(made.difference(&due).take(0).map(\|a\| format!("{}: this attack was made, and the scale does not ask for it", name(a))));` | passed 39 fast tests of nc_gym_card cut off after 45 s |
| 42 | `schedule.rs` | 176 | `let modulus = if call == HEADER { 128 } else { length };` | killed by `a_drawn_cut_of_a_header_write_falls_within_or_just_after_its_128_bytes` |
| 43 | `schedule.rs` | 274 | `KillClass::Source if matches!(kill.index, KillIndex::At(p) if p > timeline.offsets(g).ingress) => Ok(g),` | killed by `a_schedule_derived_twice_gives_byte_identical_lists_of_one_line_per_life` |
| 44 | `schedule.rs` | 241 | `if kills > MAX_KILLS as usize + 1 {` | killed by `a_source_kill_lands_in_a_pull_that_starts_at_its_position_inside_a_batch` |
| 45 | `schedule.rs` | 76 | `let w = (2 * left / kills_left.saturating_add(1)).clamp(1, left);` | killed by `a_commit_kill_takes_its_index_from_the_third_draw_and_hands_the_fourth_on_unresolved` |
| 67 | `sim/tally.rs` | 117 | `(landed == 0).then(\|\| format!("{kind}: {planned} planned, {landed} landed; required as many as planned and at least one"))` | killed by `a_kind_that_was_never_planned_never_landed_or_landed_less_often_than_planned_is_a_gap` |
| 68 | `sim/tally.rs` | 129 | `(shown == 0).then(\|\| format!("{kind}: {shown} show in the file and {hidden} left no trace; required one in {share} to show"))` | killed by `a_suite_fails_when_fewer_than_an_eighth_of_the_torn_writes_or_a_third_of_the_torn_headers_show` |
| 69 | `sim/tally.rs` | 64 | `{ check.holds = holds; check.detail = if holds { String::new() } else { detail() };` | killed by `a_log_whose_header_is_written_before_the_data_is_synced_fails_the_commit_order` |
| 70 | `sim/judge.rs` | 149 | `let same = before.egress == observed.outputs.egress;` | killed by `a_restart_that_succeeds_on_damage_refuses_for_another_reason_or_touches_a_sink_fails` |
| 71 | `sim/judge.rs` | 119 | `result.check(RESUME, true && found == offset, \|\| format!("required the source at record {offset:?}, found it at {found:?}"));` | killed by `a_restart_positioned_one_record_off_the_survivor_or_never_positioned_fails` |
| 72 | `sim/judge.rs` | 65 | `previous: None,` | passed 98 fast tests of proof_sim cut off after 45 s |
| 73 | `sim/judge.rs` | 63 | `clean: None,` | passed 98 fast tests of proof_sim cut off after 45 s |
| 74 | `sim/judge.rs` | 201 | `let of = stalls.iter().filter(\|(plan, partition, _)\| plan.sink == sink && lengths.contains(&plan.length) && true);` | killed by `each_sink_needs_a_stall_of_64_records_and_each_of_its_lengths_one_that_let_the_source_go_on_in_a_multi_stage_partition` |
| 75 | `sim/judge.rs` | 110 | `true if found == whole => Tear::NoTrace,` | killed by `a_tear_shows_only_in_a_file_that_is_neither_the_whole_one_nor_the_one_before` |
| 76 | `sim/cases.rs` | 277 | `headers(true).skip(0).take(1).chain(headers(false).take(2)).collect()` | killed by `the_torn_headers_are_one_of_a_creation_and_those_of_two_consecutive_commits_in_place_to_both_files` |
| 77 | `sim/cases.rs` | 38 | `if false {` | killed by `stalls_run_over_dense_hostile_in_three_partitions_then_in_four_then_over_hostile_too` |
| 78 | `power.rs` | 462 | `Keep::Nothing => !loss.content_kept && true,` | killed by `power::a_cut_that_was_to_keep_nothing_and_kept_something_or_the_reverse_has_not_landed` |
| 79 | `power.rs` | 399 | `if cut > last {` | killed by `power::a_cut_inside_a_commit_allows_two_epochs_and_one_between_commits_only_the_closed_one` |
| 80 | `power.rs` | 423 | `let right = finished(&observed.ending) && true;` | passed 98 fast tests of proof_sim cut off after 45 s |
| 81 | `power.rs` | 339 | `if false {` | killed by `power::calls_that_lack_a_commit_a_restarted_run_or_the_syncs_at_the_end_are_a_gap` |
| 62 | `matrix.rs` | 145 | `("dlq", true),` | killed by `a_cell_that_differs_in_one_output_fails_by_the_name_of_that_output` |
| 63 | `matrix.rs` | 103 | `if scale != Scale::Long { streams.push("hostile-payments") };` | killed by `each_scale_of_the_matrix_adds_streams_to_the_one_before` |
| 64 | `matrix.rs` | 393 | `} else if outputs.iter().all(\|(_, o)\| *o != compared) {` | passed 14 fast tests of nc_gym_card proof_matrix  |
| 65 | `matrix.rs` | 355 | `report.floor("processes-equal", report.assertions.get("processes-equal").map_or(1, \|a\| a.evaluated));` | passed 14 fast tests of nc_gym_card proof_matrix  |
| 66 | `matrix.rs` | 357 | `report.floor(EPOCHS, planned.0);` | passed 14 fast tests of nc_gym_card proof_matrix  |
| 93 | `determinism.rs` | 84 | `if a.is_empty() \|\| false {` | killed by `two_processes_agree_when_only_the_life_number_differs_and_disagree_over_anything_else` |
| 82 | `power.rs` | 371 | `let tail: Vec<u8> = (0..48).flat_map(\|_\| draws.next().to_le_bytes()).collect();` | killed by `power::a_restarted_run_is_cut_from_the_start_over_the_restore_and_the_cutting_of_both_tails_to_the_end_of_the_stream` |
| 84 | `digest.rs` | 94 | `if false {` | killed by `versions::generate_and_run_make_a_stream_of_the_version_asked_for_or_else_of_the_set` |
| 85 | `digest.rs` | 343 | `let incomplete = if checked + 1 < self.barriers { " incomplete, exit 2" } else { "" };` | killed by `versions::a_finished_run_of_version_2_prints_what_its_files_say_and_the_digest_of_version_1` |
| 90 | `attack_cmd.rs` | 121 | `Some(why) if true => end.unavailable.push(format!("suite {name}: {why}")),` | killed by `versions::generate_and_run_make_a_stream_of_the_version_asked_for_or_else_of_the_set` |
| 91 | `attack_cmd.rs` | 96 | `return SuiteEnd { report: None, end: Ok(CommandEnd { unavailable: Vec::new(), ..CommandEnd::default() }) };` | killed by `checks::a_second_attack_in_the_same_directory_leaves_the_first_to_finish` |
| 92 | `attack_cmd.rs` | 108 | `let recorded = if args.record && report.passed() { super::evidence::record_attack(Path::new(super::evidence::RESULTS), &report) } else { Ok(()) };` | passed 97 fast tests of proof_core  |
