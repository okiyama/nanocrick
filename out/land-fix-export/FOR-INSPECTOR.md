# For the inspector: `cc/land-fix-export`

Read `git diff cc/card-year...cc/land-fix-export` (worktree `/home/julian/Projects/nanocrick-land-fix-export`). Made from line `cc/card-year` at 0a9ee75c (it has moved since, last section); lane `claude/fix-export` at 69f3dbac, inspected five times (`out/fix-export/INSPECT-5.md` is the last). No engine file changed (`git diff --stat cc/card-year...cc/land-fix-export -- crates conformance` is empty). Not pushed. No inspector has read the phases of the work beyond the merge.

## Commits

- `12e668f2` Merge claude/fix-export: export, check and report take the last recorded state or refuse, and export --out spares every name a run directory reaches
- `1e9c54f6` card year, proof design: the temporary names of the digest and of the generator are names that export --out refuses
- `80ad2f92` card-year tests: export refuses every temporary name of a run directory, and says of a directory marked as changed what it is (NC-GYM-CARD-PROOF-573, 994, 1009)
- `52604bd0` AGENTS.md: the bind-mount test of the card year is reported unavailable where the system lets an ordinary user make no mount
- `a82dd24d` card year: proof design §13.2 says on which two machines the suites ran, and Surviving mutants names the runs at e95ce4820f36
- `f29f73c5` card year: export --out refuses the temporary names of the digest and of the generator (NC-GYM-CARD-PROOF-573, 1009)
- `47d6d768` card year: BREAKS.md and README.md after the landing of the export's repairs; B-098 closed, B-102 taken (NC-GYM-CARD-PROOF-573)

## The merge: conflicts and resolutions

| Place | Line | Lane | Resolved to |
|---|---|---|---|
| `proof-design.md` §2, table of code names | wider `CARD-E-STREAM-LOST` | wider `CARD-E-EVIDENCE` | one row of each |
| §2, below the table | paragraph on `CARD-E-FILE-KIND`, `CARD-E-CHANGED`; *Standard output* reworded | paragraph on `CARD-E-NOT-LAST` | both, the line's *Standard output*; the lane's paragraph also names `CARD-E-CHANGED` (new words) |
| §2.1, row `export.bin`, `digest.txt` | written under `.tmp`, renamed | "the export that `run` or `export` wrote" | one row; the `.tmp` part is said of `run` alone |
| §15 | two bullets on time limits replace "No verdict depends on speed" | old bullet kept, bullet on the mount test added | the line's two and the mount bullet |
| `proof-specs.md`, `export` | 573 set to `[ ]` for B-098 | new text of 009, 573, 417, 418; 1000-1010, 1021-1023, 1140-1142 | the lane's text; 573 `[ ]` in the merge commit |
| `proof-specs.md`, 023 | base text, then new lines 985-991 | wider 023 | the lane's 023, the line's new lines |
| `common.rs`, `epochs.rs`, `tests/proof-core/support.rs` | one item each | one item each | both |

Merged without a conflict and changed by hand:

- `OWN_FILES` in `export_cmd.rs`: 14 entries under `[&str; 13]`. The length, in the merge commit.
- NC-GYM-CARD-PROOF-994 said that every reader of `epochs.tsv` refuses the line `changed` with 65; the lane's 417 and 418 say that `export`, `check` and `report` end with 66 or 65 first where no image is valid. The code does the second. 994 now says "only where `--epoch` is not given and a valid image exists", as 1022 does for malformed lines; one sentence in design §2.

No requirement id stands twice or was given by both sides; none is lost; no section number stands twice (line: §6.6 new, lane: none).

## Beyond the merge

- **B-098.** On the merge commit `export.bin.tmp` was refused already (the lane's list had it); `digest.txt.tmp`, `ingress.bin.tmp` and `ingress.manifest.tmp` were written, exit 0. Order: design §2.1 rule 1 and PROOF-573; tests `80ad2f92`, 1 failed (12 cases, those three names) and 9 passed at that commit, log `logs/tests-red.log`; code `f29f73c5`; 573 `[x]` in `47d6d768`. `export_cmd.rs` no longer lists the results itself: it takes `rundir::RESULT_FILES`, the list of `--fresh`.
- The lane's text had left the generator's two temporary names out of 573. They are in now, because B-098 asks for 64. To undo: the two names in `STREAM_AND_LOCKS`, in 573, in design §2.1 and in the test.
- PROOF-994 reworded (above), with a test for `export` and `export` added to the commands of the line's own test.
- `BREAKS.md`: B-075, B-085, B-089, B-098 `fixed`; B-076 `mitigated (...)`; B-082 corrected, still `mitigated`; new B-102, open: an `export` killed inside `kill-…/killed/` leaves its temporary file, and the next kill run refuses it with `CARD-E-FOREIGN-FILE`. It comes from the merge of the lane's temporary name with the line's check. Reproduced, not repaired.
- `README.md`: the paragraph on `check`, the list of open breaks. `AGENTS.md`: the clause on the mount test. `proof-design.md` §13.2, row "R9, in part". `BREAKS.md`, "Surviving mutants": the two runs at `e95ce4820f36`, both rows read in `RESULTS.md` (52 of 52 killed each). The mutants suite was not run on the merged tree.

Reproductions, both builds: `breaks-fixed.txt`, `breaks-merged.txt` (they differ in the three names of B-098, and in paths and process ids).

## What I would attack

- `own_files()` takes the results from `rundir::RESULT_FILES`. Is a name in design §2.1 or engine §5.3 still missing? `paused` and `continue` (§5.2, internal `--pause-at`) are not in §2.1 and are not refused.
- The reworded 994: are there orders of refusal between `changed`, a foreign image, two images of one epoch and damaged files that no line or a wrong line describes?
- `export`, `check` and `report` beside what the line added: `life.lock`, `compare.tmp/`, `kill-*/killed/` with its foreign-file judge (B-102).
- B-076 is `mitigated`, not `fixed` as the lane's note proposed: read whether the entry and the README say exactly what §13.2 says.
- The README paragraph on `check` and the row "R9, in part": do they claim more than was run?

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

## Second pass: what changed after `47d6d768`

`git diff 47d6d768 cc/land-fix-export`; without the merged line: `git diff 47d6d768 1898012b` and `git diff 0954fdbd cc/land-fix-export`. NOTES.md, *After the first inspection*, says finding by finding what was done. Where the sections above differ from this one (994, the `[x]` count, "the line has moved"), this one holds: `cc/card-year` at 40f5ece7 is merged.

- One order of refusals for `export`, `check` and `report` without `--epoch`: design §2, *Which refusal comes first*, NC-GYM-CARD-PROOF-1154, and 14 lines that yield to it. No code changed for it; the test passed on the code as it was.
- `epochs.tsv` is looked at before it is opened, by every command that reads it: NC-GYM-CARD-PROOF-1155, `kind::readable` in `src/run/kind.rs`, `Epochs::read`. B-103, `mitigated`: images and the sinks of `compare` are still opened unseen.
- `world-specs.md`, the names `--fresh` removes; a comment in `args.rs`.

What I would attack now: a pair of lines that still contradict each other (I went through the lines on `export`, `check` and `report`, by reading alone); 1012, 1003 to 1005 against 536 and 537 where `--epoch` is given, which 1154 leaves out; other callers of `Epochs::read` that relied on opening something other than a regular file (`/dev/stdin`, a process substitution); the table of §2.1, which judges `epochs.tsv` more strictly for `run` than for the readers.

Plants of this pass: `close/plants-close.py`, `close/run-plants.sh`, results `close/plants-result.txt` (14 plants, each caught; the unplanted build passes) and `close/plants-result-2.txt`. The inspector's plant is `evidence-first-with-manifest`: three tests fail.

Runs of this pass, at the head `ef62be98`: `cargo test -p nc-gym-card -p nc-gym-card-oracle --no-fail-fast`, 02:13 to 02:25 on 29 December, 2519 passed, 0 failed, 17 ignored (`close/card-year.log`); no suspend; the mount test ran. Not the whole gate: `git diff --stat 47d6d768 ef62be98` names only `gym/card-year` and `docs`. The tests before the code of 1155: `close/red.log`. The last two plants, for the first two steps of the order: `close/plants-result-2.txt`, both caught. To rerun the plants: `close/run-plants.sh SCRATCH-CLONE LOGDIR`.

## Third pass: what changed after `ef62be98`

`git diff ef62be98 cc/land-fix-export`: texts, tests, and `@spec` comments in two source files. NOTES.md, *After the second inspection*, says item by item what was done. The lines that yielded to 1154 one by one (second pass above) are under one rule at the head of `proof-specs.md` now.

To rerun: `flock /home/julian/Projects/machine.lock cargo test -p nc-gym-card --test proof-core order::`; the plants, I2, I4, I5 and I6 among them: `round3/run-plants.sh SCRATCH-CLONE LOGDIR` (resets that clone's tracked files, takes the lock itself), results in `round3/plants-result.txt`; the card-year leg: `round3/card-year.log`.

Not in the table: `NC-E-IO` for want of memory, and an `images/` that cannot be listed. The design orders them; I read the code for them and ran none.
