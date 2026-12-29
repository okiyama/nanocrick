# Notes: landing `claude/fix-export` (69f3dbac) on `cc/land-fix-export` (from 0a9ee75c, the line)

## Merge

`git merge --no-ff claude/fix-export`, merge base 71529fc4. Conflicts in five files, as foretold:

| Place | Ours (the line) | Theirs (the lane) | Resolution |
|---|---|---|---|
| `proof-design.md` §2, table of code names | `CARD-E-STREAM-LOST` covers every result; `CARD-E-EVIDENCE` as at the base | `STREAM-LOST` as at the base; `EVIDENCE` also for a line that differs from its header | one row of each side |
| `proof-design.md` §2, below the table | paragraph on `CARD-E-FILE-KIND`, `CARD-E-CHANGED`; one sentence of *Standard output* reworded | paragraph on `CARD-E-NOT-LAST` | both paragraphs, the line's *Standard output*. The lane's says "with `CARD-E-EVIDENCE` and, for the line `changed`, with `CARD-E-CHANGED`" (new words) |
| `proof-design.md` §2.1, row `export.bin`, `digest.txt` | written under `.tmp` and renamed | "the export that `run` or `export` wrote" | one row with both; "each under its name with `.tmp`" is said of `run` alone, since `export` has its own temporary name (§2) |
| `proof-design.md` §15 | two bullets on limits in place of "no verdict depends on speed" | the old bullet, and a new one on the mount test | the line's two and the lane's mount bullet; the old bullet is gone |
| `proof-specs.md`, `export` | 573 `[ ]` (B-098), rest as at the base | 009, 573, 417, 418 restated; 1000-1010, 1021-1023, 1140-1142 new | the lane's text throughout; 573 stays `[ ]` until B-098 is closed |
| `proof-specs.md`, 023 | as at the base, followed by new 985-991 | 023 widened | the lane's 023, then the line's lines |
| `common.rs` | `FOREIGN_FILE` | `NOT_LAST` | both |
| `epochs.rs`, `Epochs::read` | arm for `changed` | new message for a malformed line | both |
| `tests/proof-core/support.rs` | `Stopped::at_sight` | `Stopped::go_on` | both |

No conflict, but wrong as merged:

- `OWN_FILES` was `[&str; 13]` with 14 entries (`life.lock` of the line). Length 14 in the merge commit. `digest.txt.tmp` and the generator's two are B-098, closed after the merge.
- NC-GYM-CARD-PROOF-994 (line: "every command that reads `epochs.tsv` exits 65, `CARD-E-CHANGED`") contradicted 417 and 418 (lane: without a valid image 66 or 65 first) and the lane's design ("whatever `epochs.tsv` holds"). 994 now says that `export`, `check` and `report` do so where `--epoch` is not given and a valid image exists, as 1022 does for malformed lines. Design §2 has a sentence for it. Code unchanged.

Checks: no requirement id twice in any card-year spec file; no id new on both sides (line 82 + 22 new, lane 28 new, disjoint); none lost; only 573 and 994 differ from both sides. No section number twice; the line added §6.6, the lane none.

## After the merge

Merge commit 12e668f2, card-year suites in a scratch clone, 21:51 to 22:04: 2514 passed, 0 failed, 17 ignored, the mount test ran (`logs/merge-suite.log`).

- **B-098.** On the merge commit `export.bin.tmp` was refused already (the lane's list had it); `digest.txt.tmp`, `ingress.bin.tmp` and `ingress.manifest.tmp` were written, exit 0. Order: design §2.1 rule 1 and PROOF-573; tests `80ad2f92`, 1 failed (12 cases, those three names) and 9 passed at that commit, log `logs/tests-red.log`; code `f29f73c5`; 573 `[x]` in `47d6d768`. `export_cmd.rs` no longer lists the results itself: it takes `rundir::RESULT_FILES`, the list of `--fresh`.
- The lane's text had left the generator's two temporary names out of 573. They are in now, because B-098 asks for 64. To undo: the two names in `STREAM_AND_LOCKS`, in 573, in design §2.1 and in the test.
- PROOF-994 reworded (above), with a test for `export` and `export` added to the commands of the line's own test.
- `BREAKS.md`: B-075, B-085, B-089, B-098 `fixed`; B-076 `mitigated (...)`; B-082 corrected, still `mitigated`; new B-102, open: an `export` killed inside `kill-…/killed/` leaves its temporary file, and the next kill run refuses it with `CARD-E-FOREIGN-FILE`. It comes from the merge of the lane's temporary name with the line's check. Reproduced, not repaired.
- `README.md`: the paragraph on `check`, the list of open breaks. `AGENTS.md`: the clause on the mount test. `proof-design.md` §13.2, row "R9, in part". `BREAKS.md`, "Surviving mutants": the two runs at `e95ce4820f36`, both rows read in `RESULTS.md` (52 of 52 killed each). The mutants suite was not run on the merged tree.

Reproductions, both builds: `breaks-fixed.txt`, `breaks-merged.txt` (they differ in the three names of B-098, and in paths and process ids).

Forks, each cheap to reverse: the generator's temporary names are refused; B-076 `mitigated`, not `fixed` (losses in §13.2 remain); 994 follows the lane's 417 and 418; B-102 recorded and not repaired.

proof-core at the code of f29f73c5: 227 passed, 0 failed.

## Plants

at f29f73c5, 2026-12-28T22:50:28-05:00, in a scratch clone, never committed; the proof-core tests whose names match `export_`, `link` or `changed`. The rows from `spared-by-name` on are the lane's 22, its script adapted to `own_files()`. Scripts and full result: `plants/`.

| Plant | Tests that fail |
|---|---|
| none | none (the unplanted build) |
| without-digest.txt.tmp: `digest.txt.tmp` left out of the names | `export_refuses_every_temporary_name_of_a_run_directory_whether_or_not_a_file_has_it` |
| without-export.bin.tmp: `export.bin.tmp` left out of the names | `export_refuses_every_temporary_name_of_a_run_directory_whether_or_not_a_file_has_it`, `export_refuses_to_replace_a_file_of_the_run_directory_and_writes_any_other_name`, `export_replaces_no_file_of_another_run_and_may_write_into_a_run_kept_inside_one` |
| without-sp.a.tmp: `sp.a.tmp` left out of the names | `export_refuses_every_temporary_name_of_a_run_directory_whether_or_not_a_file_has_it`, `export_refuses_to_replace_a_file_of_the_run_directory_and_writes_any_other_name` |
| without-sp.b.tmp: `sp.b.tmp` left out of the names | `export_refuses_every_temporary_name_of_a_run_directory_whether_or_not_a_file_has_it`, `export_refuses_to_replace_a_file_of_the_run_directory_and_writes_any_other_name`, `export_replaces_no_file_of_another_run_and_may_write_into_a_run_kept_inside_one` |
| without-ingress.bin.tmp: `ingress.bin.tmp` left out of the names | `export_refuses_every_temporary_name_of_a_run_directory_whether_or_not_a_file_has_it` |
| without-ingress.manifest.tmp: `ingress.manifest.tmp` left out of the names | `export_refuses_every_temporary_name_of_a_run_directory_whether_or_not_a_file_has_it` |
| without-life.lock: `life.lock` left out of the names | `export_refuses_to_replace_a_file_of_the_run_directory_and_writes_any_other_name` |
| without-command.lock: `command.lock` left out of the names | `export_refuses_to_replace_a_file_of_the_run_directory_and_writes_any_other_name` |
| without-lock: `lock` left out of the names | `export_refuses_to_replace_a_file_of_the_run_directory_and_writes_any_other_name`, `export_replaces_no_file_of_another_run_and_may_write_into_a_run_kept_inside_one` |
| without-ingress.bin: `ingress.bin` left out of the names | `export_refuses_to_replace_a_file_of_the_run_directory_and_writes_any_other_name`, `export_replaces_no_file_of_another_run_and_may_write_into_a_run_kept_inside_one` |
| without-ingress.manifest: `ingress.manifest` left out of the names | `export_refuses_to_replace_a_file_of_the_run_directory_and_writes_any_other_name`, `export_replaces_no_file_of_another_run_and_may_write_into_a_run_kept_inside_one` |
| without-sp.a: `sp.a` left out of the names | `export_into_dir_spares_the_run_around_it_where_dir_is_a_directory_of_that_run_by_name`, `export_knows_a_directory_again_at_another_path`, `export_refuses_to_replace_a_file_of_the_run_directory_and_writes_any_other_name` and 1 more |
| without-sp.b: `sp.b` left out of the names | `export_refuses_to_replace_a_file_of_the_run_directory_and_writes_any_other_name` |
| without-egress.bin: `egress.bin` left out of the names | `a_link_under_a_name_of_a_run_directory_protects_what_it_leads_to`, `export_ends_with_an_error_where_it_cannot_read_what_a_run_reaches`, `export_refuses_to_replace_a_file_of_the_run_directory_and_writes_any_other_name` and 3 more |
| without-dlq.bin: `dlq.bin` left out of the names | `a_link_under_a_name_of_a_run_directory_protects_what_it_leads_to`, `export_refuses_to_replace_a_file_of_the_run_directory_and_writes_any_other_name`, `export_replaces_no_file_of_another_run_and_may_write_into_a_run_kept_inside_one` and 1 more |
| without-digest.txt: `digest.txt` left out of the names | `export_refuses_to_replace_a_file_of_the_run_directory_and_writes_any_other_name`, `export_replaces_no_file_of_another_run_and_may_write_into_a_run_kept_inside_one` |
| without-epochs.tsv: `epochs.tsv` left out of the names | `export_refuses_to_replace_a_file_of_the_run_directory_and_writes_any_other_name`, `export_replaces_no_file_of_another_run_and_may_write_into_a_run_kept_inside_one` |
| changed-ignored: the line `changed` is passed over | `a_file_changed_after_the_digest_was_made_and_before_it_is_printed_costs_the_digest`, `an_export_of_another_state_than_the_last_commit_costs_the_digest`, `export_refuses_a_directory_marked_as_changed_once_it_has_found_an_image` |
| changed-malformed: the line `changed` is malformed (`CARD-E-EVIDENCE`) | `a_file_changed_after_the_digest_was_made_and_before_it_is_printed_costs_the_digest`, `an_export_of_another_state_than_the_last_commit_costs_the_digest`, `export_refuses_a_directory_marked_as_changed_once_it_has_found_an_image` |
| evidence-first: `epochs.tsv` judged before the images | `export_of_an_epoch_by_name_takes_that_image_whatever_is_recorded`, `export_refuses_a_directory_marked_as_changed_once_it_has_found_an_image`, `export_refuses_a_malformed_line_and_passes_over_none` |
| spared-by-name | `export_into_dir_spares_the_run_around_it_where_dir_is_a_directory_of_that_run_by_name` |
| spared-own-directories | `export_into_dir_spares_the_run_around_it_where_dir_is_a_directory_of_that_run_by_name` |
| spared-kill-directories | `export_into_dir_spares_the_run_around_it_where_dir_is_a_directory_of_that_run_by_name` |
| dir-spared | `export_into_dir_is_refused_where_a_link_of_dir_leads_to_a_directory_that_holds_it` |
| never-spared | `export_into_dir_spares_the_run_around_it_where_dir_is_a_directory_of_that_run_by_name`, `export_out_of_dir_is_refused_where_the_run_around_it_reaches_the_file_through_dir`, `export_replaces_no_file_of_another_run_and_may_write_into_a_run_kept_inside_one` and 1 more |
| spared-by-link | `export_into_dir_spares_the_run_around_it_where_dir_is_a_directory_of_that_run_by_name` |
| manifest-ignored | `export_into_dir_spares_the_run_around_it_where_dir_is_a_directory_of_that_run_by_name`, `export_refuses_to_replace_a_file_of_the_run_directory_and_writes_any_other_name` |
| up-ignored | `export_judges_a_run_for_exactly_the_paths_that_the_system_looks_a_part_up_in_it_for`, `export_out_of_dir_is_refused_where_the_run_around_it_reaches_the_file_through_dir` |
| by-path | `export_knows_a_directory_again_at_another_path` |
| links-8 | `export_follows_a_chain_of_links_as_far_as_the_system_does` |
| links-41 | `export_follows_a_chain_of_links_as_far_as_the_system_does` |
| kill-to-come | `export_takes_no_name_of_a_kill_directory_that_does_not_exist_yet` |
| resolved-only | `a_link_under_a_name_of_a_run_directory_protects_what_it_leads_to`, `export_judges_a_run_for_exactly_the_paths_that_the_system_looks_a_part_up_in_it_for`, `export_out_of_dir_is_refused_where_the_run_around_it_reaches_the_file_through_dir` and 1 more |
| links-not-listed | `a_link_inside_a_directory_of_a_run_directory_protects_what_it_leads_to`, `a_link_under_a_name_of_a_run_directory_protects_what_it_leads_to`, `export_ends_with_an_error_where_it_cannot_read_what_a_run_reaches` and 3 more |
| ends-only | `a_link_under_a_name_of_a_run_directory_protects_what_it_leads_to`, `export_ends_with_an_error_where_it_cannot_read_what_a_run_reaches`, `export_refuses_every_temporary_name_of_a_run_directory_whether_or_not_a_file_has_it` and 5 more |
| fails-open | `export_ends_with_an_error_where_it_cannot_read_what_a_run_reaches` |
| lookup-fails-open | `export_ends_with_an_error_where_it_cannot_read_what_a_run_reaches` |
| dir-way-ignored | `export_replaces_no_name_that_a_run_reaches_through_links_and_directories_in_any_order` |
| control | `a_link_inside_a_directory_of_a_run_directory_protects_what_it_leads_to`, `a_link_under_a_name_of_a_run_directory_protects_what_it_leads_to`, `a_link_under_the_name_to_write_is_replaced_and_what_it_leads_to_is_left_alone` and 15 more |
| own-file-missing | `export_into_dir_spares_the_run_around_it_where_dir_is_a_directory_of_that_run_by_name`, `export_knows_a_directory_again_at_another_path`, `export_refuses_to_replace_a_file_of_the_run_directory_and_writes_any_other_name` and 1 more |
| default-judged | `a_link_inside_a_directory_of_a_run_directory_protects_what_it_leads_to`, `export_into_dir_is_refused_where_a_link_of_dir_leads_to_a_directory_that_holds_it`, `export_into_dir_spares_the_run_around_it_where_dir_is_a_directory_of_that_run_by_name` |
| spared-always | `export_out_of_dir_is_refused_where_the_run_around_it_reaches_the_file_through_dir` |

The lane's commands for the losses it accepts (mounts, `/proc`), run on the build of f29f73c5: the same results as the lane's, but for paths and process ids (`lane-breaks-commands.txt`, `lane-where-written.txt`).

## Runs and commands

- Merge commit 12e668f2, scratch clone: `cargo test -p nc-gym-card -p nc-gym-card-oracle --no-fail-fast`, 2514 passed, 0 failed, 17 ignored (`logs/merge-suite.log`).
- Tests before the code, `80ad2f92`: `cargo test -p nc-gym-card --test proof-core -- export_refuses changed`, 9 passed, 1 failed (`logs/tests-red.log`).
- Head 47d6d768, whole gate, 23:09 to 23:39 on 28 December: nine legs, exit 0 each. Workspace 3137 passed, card year 2516 passed and 17 ignored, no failure in any leg (`gate/summary.txt`). No `PM: suspend` in the kernel journal between 21:30 and the end. Nothing was rerun.
- The mount test ran in both legs that hold it: `ok`, and no line `mount test unavailable`. The test writes that line past cargo's capture, so it would be in the log.

```sh
cd /home/julian/Projects/nanocrick-land-fix-export
git diff cc/card-year...cc/land-fix-export            # everything
git diff 12e668f2 47d6d768                            # beyond the merge
git show --remerge-diff 12e668f2                      # what the merge commit changed by hand
flock /home/julian/Projects/machine.lock cargo test -p nc-gym-card --test proof-core -- export_ changed
/home/julian/Projects/nanocrick-notes/out/land-fix-export/plants/run-plants.sh SCRATCH-CLONE    # resets that clone's tracked files, takes the lock itself
flock /home/julian/Projects/machine.lock /home/julian/Projects/nanocrick-notes/tools-27-dec/gate.sh "$PWD" LOGDIR
```

Not verified: the GnuCOBOL checks (`cobc` is missing here, so they are unavailable, not passed); the `attack mutants` suite on the merged tree; anything on another machine; the ignored tests.

## The line has moved

`cc/card-year` went from 0a9ee75c to 40f5ece7 during this work, by four commits that change texts only (`card-year-design.md`, `rules-design.md`, two decision documents, one line of `README.md`). They are not in this branch, and the runs above do not cover them. `git merge-tree --write-tree cc/land-fix-export cc/card-year` finds no conflict; no requirement id that both sides added or changed, and no break number above B-101 on the line. The three-dot diff shows this branch's side alone.

# After the first inspection (`INSPECT.md`)

Commits `fd5957c6` (design and lines), `424b263d` (tests), `1898012b` (code), `0954fdbd` (merge of cc/card-year at 40f5ece7), `09cdd4d7` (BREAKS.md, README.md), `c2e7470a` (two older tests).

| Finding | Done |
|---|---|
| 1 | `proof-design.md` §2.2 step 5, §2.1 (the line `changed`) and the decision table say that `export`, `check` and `report` first say what is wrong with the images |
| 2, 4 | One order: design §2, *Which refusal comes first*, and new NC-GYM-CARD-PROOF-1154. Lines 009, 418, 536, 537, 721, 743, 745, 746, 994, 1001, 1011, 1014, 1016, 1022 yield to it. 417 needs no exception: no other refusal of a readable directory without images comes earlier but 1024. 1016 also says that it goes before 1003, 1004, 1005 and 1012 |
| 3 | `a_directory_without_one_newest_valid_image_is_refused_alike_by_export_check_and_report` with five endings of `epochs.tsv`; new `export_check_and_report_make_the_first_refusal_of_one_order`, eight states by six endings by three commands |
| 5, B-102 | left as they are |
| 6 | B-103. `export`, `check`, `report` and `compare` all waited for ever; `export` and `compare` hold `command.lock`. Repaired for `epochs.tsv` (NC-GYM-CARD-PROOF-1155, `kind::readable`). Images, and the sinks of `compare`, still open: `close/fifo-after.txt` |
| 7 | `world-specs.md`: 13 names, those of `rundir::RESULTS`, which `generate` and `mutate` use too; the test's list had 11 and now has 13 |
| 8 | comment in `args.rs` |

The order: unreadable image 74; `CARD-E-LOCKED` 75; `CARD-E-IMAGE-FOREIGN` (`check`, `report`); one epoch twice 70; no valid image 66 or 65; `epochs.tsv`: kind, then malformed or `changed`; `CARD-E-NOT-LAST`, or exit 1 for an older image; a sink missing (`check`).

Found while running the cases for a malformed line: with both kinds in the file, the line that stands first decides, but bytes that are no UTF-8 decide wherever they stand. 023, 994 and 1022 now say so. That the text check goes over the whole file first is an accident of the code, harmless, and stated rather than changed.

The order test passed on the code as it was (`close/red.log`, at 424b263d): the order was right, only the texts were not. The FIFO test failed there, 16 cases, each "did not end".

`c2e7470a`: `export_holds_the_command_lock_while_it_works` and `a_command_killed_with_sigkill_leaves_no_lock_behind` stopped `export` at a FIFO named `epochs.tsv`, which is refused now. They use `sp.b` instead. So 1898012b to 09cdd4d7 fail these two tests. Whoever closes the rest of B-103 has to find those tests, and `a_command_beside_a_run_that_records_an_epoch_meanwhile_reads_the_images_again`, another place to stop.

`549261b0` and `ef62be98`: the first two steps of the order also have tests: a row with an image that cannot be read, and `a_run_that_keeps_working_is_said_before_what_is_wrong_with_its_images`. The first form of that test failed (`close/card-year-549261b0-one-failed.log`, the only failure of 2519): it let `epochs.tsv` grow by lines `changed`, and `choose` takes two readings that refuse the file in the same words for the same, so the command said `CARD-E-CHANGED`. 1024 said "if `epochs.tsv` differs"; it and the design now say when two readings are the same. No code changed. The test in its present form passed 20 times of 20 alone.

The plants ran at `c2e7470a` (`close/plants-result.txt`, 14, each caught); two more, for the first two steps, at `ef62be98` (`close/plants-result-2.txt`).

# After the second inspection (`INSPECT-2.md`)

Commits `ee684ba0` (design, lines, README), `07ad4788` (tests), `158c1442` (marks `[x]`, `@spec` comments) and the head (four more conditions in the table). No behaviour changed.

| Item | Done |
|---|---|
| 1, 3, 4, 7 | The rule of reading, once in design §2 (*Which refusal comes first*) and once at the head of `proof-specs.md`: a line that promises a result of `export`, `check` or `report` speaks of a directory in which no earlier refusal of the order applies, unless it names that refusal. The 15 clauses "unless an earlier refusal of 1154 applies" are gone. Exit 1 for an older image is out of the order: it comes after all refusals |
| 2 | 994: "a complete line `changed` after its first line" |
| 3 | 1016: 70 "also where `--epoch` is given, whichever epoch it asks for"; that images of another run come first follows from 1156 |
| 5 | README B-103 as in BREAKS.md; §12.1 defines `mitigated` for a break closed in part |
| 6 | 1024: "the same `life` and `epoch` lines"; it also names `export`, which reads in the same way |
| 7 | 1156, the order with `--epoch` |
| 8 | `--previous`, the kept image and the epoch of `--previous` are steps of 1154. New 1157 and a bullet in §8: a kept image that is invalid, of another epoch or of another slot count is a failed check, exit 1, and no older one is taken. 536 and §2 except it |
| other 1, 2 | 1154 and design step 6; rows with a directory, a link to `/proc/self/mem` (opens, cannot be read, also for root) and a link to `/dev/null` |

The three rows of item 4 against the rule: in each a refusal of step 2 or 4 applies, so 720, 722 and 742 promise nothing there. They were not reworded.

`tests/proof-core/order.rs`: 34 conditions; none, each alone and 508 pairs, 543 directories, 5 commands each (`export`, `check`, `report statements`, `export --epoch 5`, `check --epoch 5`). 53 pairs are skipped, in the table `APART` with the reason. A condition that does not concern a command is expected to be passed over, so what `export` and `--epoch` do not read is tested too.

The tests passed on the code as it was; they were seen red under the plants only (`plants-round3.py`, `plants-result.txt`). I2 is there twice, since the report does not say which form it had: any 74 of `epochs.tsv` (I2a), or a failed read of a regular file alone (I2b).

Where code and text could be decided the other way: a kept image with another slot count or profile is a failed check (exit 1), one with another run tag a refusal (65). Both are images of another run. The text now says what the code does.

Runs at the head `30ce9e8f`: `cargo test -p nc-gym-card -p nc-gym-card-oracle --no-fail-fast`, 03:39 to 03:51 on 29 December, 2522 passed, 0 failed, 17 ignored (`round3/card-year.log`); no `PM: suspend` in the kernel journal; the mount test ran. Sixteen plant runs from 03:56, `none` passes, each of the 15 planted ones is caught (`round3/plants-result.txt`; full output for I2 to I6 in `round3/logs/`). `git diff --stat ef62be98 HEAD` names only `gym/card-year` and `docs`; under `src/` two `@spec` comments. Nothing was rerun for a failure. The workspace legs of the gate were not run.
