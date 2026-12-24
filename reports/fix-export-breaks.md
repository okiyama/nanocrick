# Break entries of lane fix-export (branch `cc/m-fix-export`), for `gym/card-year/BREAKS.md`

`d` is a finished run: `card-year run --fixture short --dir d`. Failing tests `625d677`, `c97af88` and `8500ce2`; code `aa7a6af`, `83a8301` and `d795b67`.
The first fix (`83a8301`) left three ways open, which its inspection found (`m-fix-export-C.md`); they are named below.

## B-075 `export` replaced a right export by that of an older epoch, with exit 0

- Class: card year
- Status: fixed
- Claim: none of R1 to R10; that `export` gives the state the run ended in
- Found by: red team, `redteam-rt03-flips.md` finding 1 (R19)
- Reproduce: turn one bit of byte 5,000 of `d/sp.a`, the newest image, then `card-year export d`
- What happened: expected, a refusal. Observed, `epoch 8`, exit 0, nothing on standard error, and `export.bin` of epoch 9 gone.
- Root cause: `export` called the engine's `savepoint::export`, which takes the newest file that is valid, and never read
  `epochs.tsv`. B-027 was fixed in `check` and `report` alone, and NC-GYM-CARD-PROOF-009 permitted it.
- Fix: NC-GYM-CARD-PROOF-009, 1000 to 1005, 1016, 1021, 1022: the last recorded state, or `CARD-E-NOT-LAST` (65) with
  every file as it was. `--epoch ID` takes an older image by name.
- Left open by the first fix: with the epoch id of the last line of `epochs.tsv` changed from 9 to 1 and the image of
  epoch 9 damaged, epoch 8 passed for the last. NC-GYM-CARD-PROOF-023 and 1022: a line whose epoch id, offsets or root are
  not those of its own header bytes is malformed for every reader, `run` and `compare` included.
- Guard: `gym/card-year/tests/proof-core/files.rs`: `export_refuses_an_image_that_is_not_the_last_recorded_state_and_leaves_the_earlier_export`,
  `export_takes_the_image_of_the_greatest_line_wherever_it_stands_and_beside_an_unfinished_life_line`,
  `export_refuses_a_malformed_line_and_passes_over_none`,
  `a_line_whose_epoch_id_offsets_or_root_are_not_those_of_its_header_is_malformed`,
  `a_line_that_differs_from_the_image_in_any_one_header_byte_is_not_its_line`, `export_of_an_epoch_by_name_takes_that_image_whatever_is_recorded`

## B-076 `export` destroyed files it was not asked to write

- Class: card year
- Status: fixed
- Claim: none of R1 to R10; that a command changes only what it names
- Found by: red team, `redteam-rt01-cli.md` B1 to B3 and `redteam-rt14-concurrent.md` 6 and 7 (R2, R3, R4)
- Reproduce: `echo precious > notes.tmp; card-year export d --out notes`; `mkdir y; card-year export d --out y`;
  `card-year export d --out e/egress.bin` for a second run `e`; two exports of different runs to one file at once
- What happened: `notes.tmp` was gone; `y.tmp` was left; `e` then ran to exit 0 with a wrong digest; the common file could
  be empty or hold the bytes of the export that failed.
- Root cause: the engine's temporary name is `FILE.tmp`, opened without asking whether it is free; the target was looked at
  only by the rename; and only the names of the exported directory itself were refused.
- Fix: NC-GYM-CARD-PROOF-573, 1006 to 1010, 1023: a temporary file of its own made with "must not exist" and removed on
  failure, targets judged before anything is written, and the files of every run directory on the target's path refused.
- Left open by the first fix: a run directory inside the exported one (`--out d/inner/egress.bin`), and a name of a run
  directory that is a link (`d/images` to `../store/images`, `--out d/images/epoch-1.img`). NC-GYM-CARD-PROOF-573 and 1009.
- Guard: the same file: `export_touches_no_file_but_its_target_and_leaves_nothing_after_a_refused_one`,
  `a_link_under_the_name_to_write_is_replaced_and_what_it_leads_to_is_left_alone`,
  `export_replaces_no_file_of_another_run_and_may_write_into_a_run_kept_inside_one`,
  `export_replaces_no_file_of_a_run_that_lies_inside_the_exported_directory`,
  `a_link_under_a_name_of_a_run_directory_protects_what_it_leads_to`,
  `the_temporary_file_takes_the_first_free_name_and_follows_no_link_there`,
  `an_export_that_fails_at_any_step_leaves_no_temporary_file_and_the_earlier_target`,
  `of_two_exports_to_one_file_at_once_the_last_rename_decides_and_the_file_is_whole`; and `tests/sync-calls.rs`

## B-082 (second half) A savepoint file larger than memory aborted `export`

- Class: card year
- Status: fixed for `export`, `check`, `report` and `compare`; `run` reads the pair through the engine
- Claim: none of R1 to R10; that a command ends in a named error and never in an abort
- Found by: red team, `redteam-rt02-rundir.md` break 1 (R9); a variant of B-020
- Reproduce: `truncate -s 2T d/sp.a; card-year export d`
- What happened: expected, a named refusal. Observed, `memory allocation of 2199023255552 bytes failed`, exit 134.
- Root cause: the engine allocates the length the file states before it looks at the header.
- Fix: NC-GYM-CARD-PROOF-1018 and 1019: the header page is checked first and gives the length the file must have; any other
  length is no valid image; the memory for the rest is asked for in a way that can be refused (74).
- Guard: the same file: `a_file_of_any_other_length_than_its_header_gives_is_no_image_and_is_not_read`,
  `a_table_that_does_not_fit_in_memory_is_a_named_refusal_and_a_foreign_one_is_foreign_before_that`

## B-085 `check` said `violations 0` about less than it was given

- Class: harness
- Status: fixed
- Claim: every sentence that rests on `card-year check` of a finished run
- Found by: red team, `redteam-rt02-rundir.md` breaks 2, 5 and 8, `redteam-rt03-flips.md` finding 2 (R10, R13, R16)
- Reproduce: `rm d/dlq.bin; card-year check d`; `rm d/sp.a d/epochs.tsv; card-year check d`; `card-year check d` with the
  `epochs.tsv` of another run; `d/sp.a` damaged and the last LF of `d/epochs.tsv` turned
- What happened: `violations 0`, exit 0, in all four, twice about epoch 8 of 9.
- Root cause: `check` took the newest valid image whatever `epochs.tsv` said about it, compared only epoch ids, never
  opened `dlq.bin`, and did not say what it had judged. `report` had the first two faults too.
- Fix: NC-GYM-CARD-PROOF-1000, 1002, 1011 to 1015, 1021, 1022, 1024, for `report` as well. `check` ends with a line
  `judged`. Not noticed: the last image gone together with every line of its epoch (`proof-design.md` §13.2).
- Left open by the first fix: the changed epoch id of B-075, here too; and a sound image with the run tag of another run in
  the older savepoint file, beside the right newest one, was passed over by `report` (NC-GYM-CARD-PROOF-537).
- Guard: `gym/card-year/tests/proof-check.rs`: `check_and_report_refuse_an_image_that_nothing_shows_to_be_the_last_recorded_state`,
  `check_judges_the_epoch_asked_for_whatever_is_recorded_and_says_which_state_it_judged`,
  `check_requires_both_output_files_and_the_records_the_image_counts`; `tests/proof-core/files.rs`:
  `images_are_read_again_while_the_evidence_changes_and_five_times_at_most`; `tests/proof-core/pipeline.rs`:
  `a_command_beside_a_run_that_records_an_epoch_meanwhile_reads_the_images_again`,
  `report_check_and_compare_refuse_the_image_of_another_run_in_a_run_directory`

## B-089 `report summary --account A` ignored the account

- Class: card year
- Status: fixed
- Claim: none of R1 to R10
- Found by: red team, `redteam-rt01-cli.md` B8 (R8)
- Reproduce: `card-year report summary d --account 2`
- What happened: expected, a usage error. Observed, the totals of all accounts, exit 0.
- Root cause: the option was read and checked, and the summary never used it.
- Fix: NC-GYM-CARD-PROOF-1020
- Guard: `gym/card-year/tests/proof-core/args.rs`: `a_summary_of_one_account_is_refused_by_the_name_of_the_option_before_a_file_is_read`
