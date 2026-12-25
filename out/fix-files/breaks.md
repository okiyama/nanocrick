## B-074 A run whose files something else changes while it is alive prints a digest and exits 0

- Class: harness
- Status: fixed for a changed length of a sink and for a changed ingress, manifest, directory or export; not for changed bytes
  that keep the length of a sink, which nothing finds
- Claim: a digest that `card-year run` prints with exit 0 is that of the stream in its directory (NC-GYM-CARD-PROOF-988,
  NC-GYM-CARD-PROOF-989, NC-GYM-CARD-PROOF-992 to NC-GYM-CARD-PROOF-994; NC-GYM-CARD-ENGINE-RUN-165 to
  NC-GYM-CARD-ENGINE-RUN-172, NC-GYM-CARD-ENGINE-RUN-174 to NC-GYM-CARD-ENGINE-RUN-176).
- Found by: the red team, 24 December.
- Reproduce: append ten bytes to `egress.bin` while `card-year run` is stopped by `SIGSTOP`, then let it go on
  (`redteam-verify.sh`, R31).
- What happened: the run went on, printed a wrong digest and exited 0. A second run accepted the directory as well.
  The comparison at the end of a run did not close this: a run that was killed after two more commits never reached it,
  its images counted the ten bytes, and the next plain run printed a wrong digest and exited 0 (inspection of the fix).
- Root cause: the end checks counted whole records, so a part of a record passed, and nothing looked at the ingress, the
  manifest or the directory again after the start checks. A commit counted the records the engine had pushed and never
  looked at the length of the file.
- Fix: `9ea28e7`: before it prints, `run` compares the directory, the ingress, the manifest, the exact length of both sinks and the
  state in `export.bin` with what it found and wrote. A difference ends it with 65 and no digest, and a line `changed`
  in `epochs.tsv` makes every command that reads that file refuse the directory until `run --fresh`.
  `e6ccf89`: `start` compares the length of each sink's file with the records the engine put there at every sync,
  so before every commit and at the end of the stream. A difference ends the run with `CARD-E-CHANGED` before the commit
  writes a byte, so no image counts the damage, and `run` and `life` leave the mark. Found: every other length of a
  sink, at the next commit at the latest. `98ba17e` makes the same comparison before every push (B-NEW-fix-files-1). Not found: bytes of a sink changed without changing its length, a change that
  is put back, and a change made after the last comparison.
- Guard: `gym/card-year/tests/proof-core/directory.rs`:
  `no_image_counts_a_damaged_sink_so_a_run_killed_after_the_damage_resumes_to_the_right_digest`,
  `a_life_whose_newest_image_is_damaged_after_its_last_commit_ends_with_65`,
  `a_file_that_cannot_be_read_at_the_end_exits_74_and_leaves_no_mark`,
  `the_mark_is_written_through_no_link_and_waits_for_no_fifo`,
  `bytes_appended_to_egress_under_a_living_run_or_life_end_it_with_65`,
  `a_file_changed_after_the_digest_was_made_and_before_it_is_printed_costs_the_digest`,
  `a_comparison_made_before_the_files_are_read_would_accept_a_wrong_digest`,
  `an_export_of_another_state_than_the_last_commit_costs_the_digest`, `changed_files_win_over_a_missing_image`,
  `a_directory_put_in_the_place_of_the_runs_own_gets_no_mark`; `gym/card-year/tests/run-start.rs`:
  `a_sink_of_another_length_ends_the_run_at_the_very_next_push_or_sync`,
  `a_sink_of_another_length_ends_the_run_before_the_next_commit_writes_anything`,
  `a_sink_that_grows_after_the_last_commit_is_found_at_the_end_of_the_stream`,
  `every_change_that_is_still_there_is_found_and_named`,
  `the_outcome_counts_what_was_committed_before_the_resume_point_and_what_this_run_wrote`,
  `images_exchanged_after_the_start_checks_end_the_start_with_an_error_and_no_outcome`.

## B-077 A refused command leaves a directory, a lock file, a stream or empty sinks behind

- Class: harness
- Status: fixed
- Claim: a refusal changes no file but a lock file, and one that follows from the command line creates nothing
  (NC-GYM-CARD-PROOF-980, NC-GYM-CARD-PROOF-981, NC-GYM-CARD-PROOF-991, NC-GYM-CARD-ENGINE-RUN-173).
- Found by: the red team, 24 December.
- Reproduce: `card-year run --fixture short --keep-images 99 --dir k`; `card-year run --world payments
  --approvals-per-account 1 --dir c`; `card-year run` on a directory with two empty images and no sinks
  (`redteam-verify.sh`, R5, R27, R12).
- What happened: the first left a whole stream, the second a directory with a lock file, the third two empty sinks.
- Root cause: the epoch ids and the size of the world were judged only by code that ran after the directory was made, and
  the restore's refusals were left to the engine, which runs after the sinks are created.
- Fix: `7e71dc5`, `9ea28e7`: `generate` and `run` ask before they make a directory whether the world can be made and has the epochs to keep.
  `start` makes the restore's refusals itself, with the engine's names and messages, before it calls a wrapper. An
  unknown epoch of a mutated fixture is still refused beside its complete stream: its ids are known only then.
- Guard: `gym/card-year/tests/proof-core/directory.rs`:
  `a_world_that_cannot_be_made_is_refused_before_a_directory_or_a_lock_file_exists`,
  `a_world_too_large_for_the_oracles_table_exits_70_before_a_directory_exists`,
  `an_epoch_to_keep_that_the_new_stream_cannot_have_is_refused_before_a_directory_exists`,
  `usage_errors_come_before_kinds_kinds_before_locks_and_locks_before_what_the_directory_holds`;
  `gym/card-year/tests/run-start.rs`:
  `what_the_restore_would_refuse_is_refused_before_a_wrapper_is_called_or_a_sink_is_created_or_cut`,
  `a_sink_that_cannot_be_written_is_refused_before_a_wrapper_is_called_and_before_a_short_one`.

## B-078 `run --fresh`, a kill run and `compare` delete files that no command made

- Class: harness
- Status: fixed
- Claim: a command removes only what this program makes (NC-GYM-CARD-PROOF-983, NC-GYM-CARD-PROOF-984,
  NC-GYM-CARD-PROOF-995 to NC-GYM-CARD-PROOF-998).
- Found by: the red team, 24 December, for `--fresh`. The same in a kill run and in `compare` was found later, by the
  inspection of the fix.
- Reproduce: `mkdir -p u/images; echo photo > u/images/holiday.jpg; card-year run --fixture short --dir u --fresh`
  (`redteam-verify.sh`, R7). Later: `kill-1-3/holiday.jpg`, then `card-year run --kill-seed 1 --kills 3`;
  `compare.tmp/holiday.jpg`, then `card-year compare`.
- What happened: exit 0, and the directory was deleted with the photo in it, each time.
- Root cause: `images/`, `compare.tmp/` and the directory of a kill run were removed whole, whatever they held.
- Fix: `9ea28e7`: `--fresh` looks at everything it would remove first. A name that no command makes, or a directory at the name of a
  file, is refused with `CARD-E-FOREIGN-FILE`, and nothing is removed. Without a manifest, anything a run could have left
  is refused with `CARD-E-STREAM-LOST`, with or without `--fresh`. `e6ccf89`: `compare` and a kill run look in the same way
  at `compare.tmp/` and `kill-<K>-<M>/` or `kill-at-<16 hex>/` before they remove them.
- Guard: `gym/card-year/tests/proof-core/directory.rs`:
  `a_fresh_run_refuses_what_no_command_of_this_program_makes_and_removes_nothing`,
  `a_kill_run_refuses_a_directory_with_something_no_kill_run_makes_and_removes_nothing`,
  `a_kill_run_removes_everything_that_an_earlier_one_can_leave_and_a_link_without_what_it_names`,
  `compare_refuses_a_scratch_directory_with_something_no_command_makes_and_removes_nothing`,
  `compare_removes_every_file_that_a_killed_comparison_can_leave`,
  `a_fresh_run_removes_every_file_that_a_killed_command_can_leave`,
  `a_comparison_killed_early_or_late_never_stands_in_the_way_of_a_fresh_run`,
  `a_fresh_run_removes_a_link_at_the_name_of_a_result_and_leaves_what_it_names`,
  `no_stream_is_made_beside_anything_a_run_left`.

## B-079 `run` hangs on a FIFO and writes through links into files that are not its own

- Class: harness
- Status: fixed
- Claim: a run opens only regular files and writes only files of its own (NC-GYM-CARD-ENGINE-RUN-157 to
  NC-GYM-CARD-ENGINE-RUN-160, NC-GYM-CARD-PROOF-982, NC-GYM-CARD-PROOF-985 to NC-GYM-CARD-PROOF-987,
  NC-GYM-CARD-PROOF-990).
- Found by: the red team, 24 December.
- Reproduce: a FIFO at `epochs.tsv`; `ln ingress.bin digest.txt`; a symbolic link at `digest.txt` to a file outside; then
  `card-year run` (`redteam-verify.sh`, R17, R25, R26).
- What happened: the first run hung, the second destroyed its own ingress and exited 0, the third overwrote the file
  outside.
- Root cause: every file was opened by its name without a look at what stood there, and `digest.txt` was written in place.
- Fix: `7e71dc5`, `9ea28e7`: before a lock is taken, every name that `run` will open is judged: a written file must be regular, no link and
  without a second name, else `CARD-E-FILE-KIND`. `digest.txt` is written beside itself and renamed. The rule holds for
  `run` and `life`; a FIFO at a name that `check`, `report` or `compare` reads can still hold those. A file exchanged
  between the look and the opening is not noticed.
- Guard: `gym/card-year/tests/proof-core/directory.rs`:
  `a_file_that_run_writes_must_be_a_plain_file_or_nothing_is_touched`,
  `without_a_manifest_the_files_of_the_stream_to_be_made_are_judged_as_well`,
  `the_directory_of_the_kept_images_and_what_run_opens_in_it_are_judged_when_it_will_be_used`,
  `a_directory_at_the_name_of_a_file_is_an_io_error_before_anything_is_changed`,
  `the_digest_is_written_beside_its_file_and_then_renamed`; `gym/card-year/tests/run-start.rs`:
  `a_lock_file_that_is_no_plain_file_is_refused_and_nothing_is_created_behind_it`,
  `an_input_that_is_no_regular_file_is_refused_without_being_opened`,
  `a_file_a_run_writes_that_is_no_plain_file_is_refused_before_a_wrapper_is_called`.

## B-NEW-fix-files-1 A sink cut short under a run that dies before its next commit gives a wrong digest and exit 0

- Class: harness
- Status: fixed, but for a cut that falls between the comparison and the write of one push, under a run that then dies
  before its next commit
- Claim: a digest that `card-year run` prints with exit 0 is that of the stream in its directory (NC-GYM-CARD-PROOF-988,
  NC-GYM-CARD-ENGINE-RUN-176).
- Found by: the lane that repaired B-074, 25 December, on its own repair at `34144de`.
- Reproduce: `PLAN='source:5:780:-@3/b16/r4/v0+0,0,0x0000000000000001' TO=28406 shorten.sh <card-year> <scratch directory>`
  (evidence folder of the lane): a life on the stream `short` is held after epoch 5, whose image counts 222 egress
  records; `egress.bin` is cut to ten bytes less than these; the life goes on and is killed before epoch 6; then
  `card-year run`.
- What happened: expected, a refusal. Observed, exit 0 and digest `6cca17cd...`; the right one is `f689d401...`.
- Root cause: the length was compared at a sync only. The life filled the cut file up again with later records, so at the next
  start it was long enough for the restore, and its records were shifted.
- Fix: `98ba17e`: the length is compared before every push as well, so the file stays short, the life ends with
  `CARD-E-CHANGED`, and a next start that meets no mark refuses with `NC-E-SINK-SHORT`.
- Guard: `gym/card-year/tests/proof-core/directory.rs`:
  `a_sink_cut_below_the_last_image_is_not_filled_up_by_a_life_that_dies_before_its_next_commit`;
  `gym/card-year/tests/run-start.rs`: `a_sink_of_another_length_ends_the_run_at_the_very_next_push_or_sync`.
