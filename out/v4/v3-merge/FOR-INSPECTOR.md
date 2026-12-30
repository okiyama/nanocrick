# The merge of version 3 into version 4

The branch `cc/v4-v3` of the repository `nanocrick`, worktree `/home/julian/Projects/nanocrick-v4-v3`, holds one merge of
`cc/v3` (`80e9dedc`) into `cc/v4` (`7c39fd22`) and four repairs; its head was `51fe1d8b` when it was inspected. The section "Fix round" at the end
says what followed, and corrects what this page says before it. The merge base is `29448e9f`. Nothing was pushed.

| Commit | What it is |
|---|---|
| `ff0b6e96` | The merge. It holds the resolutions of the conflicts and nothing else. Its tests do not compile; the next commit repairs that |
| `bd28f410` | The tests of version 3 build `RunParams` and the oracle's `Params` by hand. Version 4 gave both the field `hold_days`; it is 0 there now |
| `202d0ad3` | A test used 4 as an unknown rules version beside the lines of version 3. The number is 5 now. A second test does the same with the lines of version 4, because PROOF-666 names version 4 as well |
| `79be1f9b` | The invariant checker goes without version 4 and says so. It has two tests of its own and changes one sentence of the README |
| `51fe1d8b` | A test asked that the refusal of a fee flag names "version 3". The message has said "versions 3 and 4" since version 4 has parameters, and the test asks for that now |

No file under `crates/` or `conformance/` changed. No pinned digest changed. `cargo fmt` was not run.

## The conflicts

Git reported conflicts in seven files.

| File | Resolution |
|---|---|
| `docs/intent/gym/card-year/engine/engine-specs.md` | By script. One line was changed on both sides, ENGINE-RUN-201: the wording of `cc/v4` ("rules version 3 or higher"), marker `[x]`, which both sides have |
| `docs/intent/gym/card-year/proof/proof-specs.md` | By script, see below |
| `docs/intent/gym/card-year/proof/proof-design.md` | Two tables. The fixture table keeps "under mutation seed 3" for `hostile-fees` from `cc/v3` and the three rows of version 4 from `cc/v4`. The table of §13.1 keeps the row R8 with "T1 to T14" from `cc/v3` and the row R7 for version 4 from `cc/v4` |
| `gym/card-year/README.md` | The item "Rules that do not exist yet" is one item that says what follows version 3 and what follows version 4. It says that `check`, `run --check-invariants` and `report` do not follow version 4 |
| `gym/card-year/src/proof/compare/payments.rs` and `payments/tests.rs` | Both sides changed the same initializers: the fee amounts of `cc/v3` and `hold_days: 0` of `cc/v4` stand together |
| `gym/card-year/tests/run-assemble.rs` | The import lines of `cc/v4`; the test that `cc/v3` added merged by itself |

## The requirement lines

`specs_merge.py` in this directory merges the files by requirement id. A line changed on one side takes that side. For a line
changed on both sides it merges the wording by words and takes the marker from `decisions.py` or, without an entry there, `[x]` when a
side has it. `report.txt` lists each line changed on both sides with its texts, and `check.txt` is the comparison of the
merged files with the two sides. No file has an id twice and no id is lost.

| File | Ids: base, `cc/v4`, `cc/v3` | Changed on v4 alone / v3 alone / both | Merged ids | `[x]`: v4, v3, merged |
|---|---|---|---|---|
| `engine-specs.md` | 291, 303, 291 | 32 / 0 / 1 | 303 | 301, 285, 301 |
| `proof-specs.md` | 981, 1,027, 981 | 0 / 61 / 19 | 1,027 | 851, 931, 903 |
| `world-specs.md` | 362, 398, 362 | 51 / 0 / 0 | 398 | 398, 362, 398 |
| `rules-specs.md` | 460, 460, 460 | 12 / 0 / 0 | 460 | 435, 435, 435 |
| `approval-life-specs.md` | 0, 37, 0 | 0 / 0 / 0 | 37 | 33, 0, 33 |

### Text

No id. Where both sides changed a line, `cc/v4` had widened its wording and `cc/v3` had closed its marker. No line needed a choice between two wordings.

### Markers changed

The merged `proof-specs.md` has 28 lines at `[ ]` that `cc/v3` had closed. Each covers version 4 in its wording ("or
higher", "3 and 4", or "for the rules version of the manifest"), `cc/v3` closed it with evidence for version 3 alone, and no
test shows it at version 4. All of them are open on `cc/v4` too.

| Lines (NC-GYM-CARD-PROOF-…) | Why open |
|---|---|
| 575, 577, 646 | The flag `--rules-version` does not know 4 |
| 004 | No command makes a stream of version 4, so no test names its directory |
| 579, 580, 1052, 1053, 1170 | No test asks for `report statements` over a run of version 4 |
| 582, 583, 584, 585, 1055 | No test asks for the text or the digest of a run of version 4 |
| 174, 586, 587, 588, 589, 590, 591, 644, 1056, 1171, 1174 | The checker does not follow version 4 |
| 1068, 1177 | No test of `compare` runs a stream of version 4 |
| 1067 | The test of `last_statement` runs version 3 alone |

These lines name version 4 and stay `[x]`: 206, 597 and 1065 (tests of the oracle at version 4 in `oracle/tests/approval_life.rs`),
639 (the test covers every committed directory), 666 (the test added in `202d0ad3`), 188 (the tests added in `79be1f9b`) and ENGINE-RUN-201.

## The checker at version 4

On the merge commit alone the checker would judge a table of version 4 by the forms of version 3 and report violations of a correct run.
On `cc/v3`, before its checker lane, `attack oracle` ran streams above version 2 without the checker (`CHECKED_UP_TO`);
`check` itself had no such guard. That constant is gone. In its place `attack oracle` fails a case in which fewer barriers were
judged than the stream has. So the guard now stands in the checker: above version 3 `check_image` evaluates nothing and names
V1 to V30, INV-029, `recon_breaks`, `ticks_ignored` and `approval_flags` as skipped. The code that counts checked epochs counts no
epoch at which nothing was evaluated.

The other choice was to evaluate at version 4 all but V11, V18 and V26 to V30. It would find more. It was not taken because
nobody has verified that the remaining forms are right at version 4.

### What the commands do at version 4

Seen in a release build over `expiry`, the small world of version 4 (71 barriers, 174 expired approvals), and `hostile-expiry`, the same
stream after `mutate` with every kind of version 4. No command makes these streams; `make_v4.rs` in `out/v4/join/e2e` does.

| Command | At version 4 | Exit |
|---|---|---|
| `check DIR` and `check IMAGE --manifest FILE` | `evaluated  none`, one `skipped` line for each of the 34 checks, `violations 0`, then `not done: no invariant was evaluated; the checker follows rules versions 1 to 3 alone`. A lost barrier, a short sink or an old image is still a failure | 2; 1 when one of the other checks fails |
| `run --check-invariants` | The run is made and its digest is that of a run without the flag. `checked    0 of 71 epochs incomplete, exit 2`, and a `not done` line that names the checks as skipped and says why | 2 |
| The same with `--kill-seed 7 --kills 5` | The same digest, `0 of 71`, two `not done` lines | 2 |
| `run`, `compare`, `compare --epochs all` | As on `cc/v4`: 71 of 71 epochs equal the oracle for `expiry`, 70 of 70 for `hostile-expiry`. `run` prints `?:174` for the state it has no name for | 0 |
| `report summary` | The figures of the run, `?:174` among the states | 0 |
| `report statements` | 72 lines in the form of version 3, with the late fee | 0 |
| `report decisions` | 2,755 lines; an expired approval stands as `EXPIRED` (174 of them). The mark of a clearing after the expiry is not shown | 0 |
| `attack oracle` | Runs no stream of version 4. 151 cases passed | 0 |
| `attack invariants` | Runs no stream of version 4. 53 cases passed | 0 |

If a stream of version 4 is added to one of the two suites before the checker follows it, both fail when they run whole. `attack invariants --case` has
no floors and would pass silently.
`attack oracle` requires that as many barriers were judged as the stream has, and `attack invariants` has a floor for every invariant. This was
read in the code and not run.

## The runs

All of them ran at `51fe1d8b` on a clean tree, under the machine lock, after a build. The kernel log has the same number of suspends
before and after each (10). The logs are in `logs/` beside this page.

| Run | Result |
|---|---|
| `cargo test -p nc-gym-card -p nc-gym-card-oracle --no-fail-fast` (`leg.log`) | 3,066 passed, 0 failed, 17 ignored |
| `cargo test --release -p nc-gym-card --test settle` (`settle-release.log`) | 203 passed, 0 failed |
| Release build, end to end (`e2e.log`) | See the next table |

A first leg at `79be1f9b` (`leg-79be1f9b.log`) had one failure, `fees::a_fee_flag_at_version_1_or_2_is_refused_as_such_before_anything_exists`. `51fe1d8b` repairs it.

| Stream | Epochs | `run` | `compare`, `compare --epochs all` | `check` | Digest |
|---|---|---|---|---|---|
| `fees` | 366 | 0 | 0, 0 (366 epochs) | 0, V1 to V25 and the four others evaluated, 0 violations | `07d6462a…` |
| `hostile-fees` | 364 | 0 | 0, 0 (364 epochs) | 0, three skipped because the stream is not well formed, 0 violations | `8128fbe9…` |
| `expiry` | 71 | 0 | 0, 0 (71 epochs) | 2, nothing evaluated | `1ee4b27c…` |
| `hostile-expiry` | 70 | 0 | 0, 0 (70 epochs) | 2, nothing evaluated | `a83e48a4…` |

The two digests of version 4 are those that `cc/v4` gave (`out/v4/join/e2e/run1.log`). `fees` with `--check-invariants` checked 366 of 366 epochs, also under five kills.

## The tests by name

`names.py` compares the logs of the two sides with the log of the merged tree by test program and name; `names.txt` is its output.

| | Tests |
|---|---|
| `cc/v3` alone | 2,887 (2,870 passed, 17 ignored) |
| `cc/v4` alone | 2,928 (2,911 passed, 17 ignored) |
| On both | 2,694 |
| Merged tree | 3,083 (3,066 passed, 17 ignored) |

The two sides together have 3,121 different names. Of the names on `cc/v3`, 39 are not in the merged tree, and of those on `cc/v4`, 2. The base has all 41, and the
other side took each of them out: 39 went with four commits of `cc/v4` (`d7c4e8d9`, `dd89a5b5`, `aed9e190`, `7c978748`), which widened tests to version 4
and named them anew, and 2 with `53a390c8` of `cc/v3`. No test that either side added is missing. Three names are new: the two tests of the
checker at version 4 and the one of the unknown version. 2,887 + 2,928 − 2,694 − 41 + 3 = 3,083.

Three tests changed in content: the unknown version of `202d0ad3`, the message of `51fe1d8b` ("versions 3 and 4" where it asked for "version 3") and
the initializers of `bd28f410`.

## Decisions for the coordinator

1. PROOF-466 says that `check` exits 0 when it finds no violation, also when it reports invariants as skipped. At version 4 it now
   exits 2, by PROOF-015: it could not do what it was asked. The two lines disagree there. The marker of 466 was left.
2. Lines about the checker that name no version (PROOF-175, 183, 185, 186, 190, 191, 466, 545) are `[x]` and do not hold at
   version 4 while the checker does not follow it. The preamble of the file allows this for a version that "the program does not follow
   yet", and both branches handled such lines this way. The checker lane of version 4 should read them again.
3. `BREAKS.md`: `cc/v3` did not change it and `cc/v4` added B-105, so nothing was renumbered. No new break was entered: the merge
   found no defect in the behaviour of either side.

## Not verified

- No mutant was planted in the checker guard or in the other repairs.
- Of the attack suites only `oracle` and `invariants` ran in the release build, both at the scale `release`. No suite ran at `long`.
- The ten re-opened lines about `report statements`, the text and the digest probably hold at version 4: the code asks for "version 3 or higher", and the
  output of the runs above has the lines. No figure in it was compared with a value worked out by hand, and no test covers it.
- Places that ask for one version by equality were read and left: `src/proof/kills.rs:304` and `src/proof/measure/section.rs:290`
  (version 2) and `src/proof/compare/payments.rs:750` (version 3, the statements of the fee cases). None is reached by a stream of version 4 today.

## Fix round

After the inspection (`INSPECT.md`). I checked each finding against the tree; all of them hold. The head is `30a3fac8`, not pushed.

| Commit | What it is |
|---|---|
| `d0df0f08` | Design §8 and the table of exit codes in §2 |
| `d1ccdc0d` | Ten requirement lines |
| `775a21ee` | Two comments |
| `30a3fac8` | The kill run over `fees` |

| Finding | What was done |
|---|---|
| Blocking 1 | Done as its smallest fix says. §8 has a paragraph on a rules version the checker does not follow: no invariant evaluated, each named as skipped, no epoch counted as checked, exit 2, or 1 when another check fails. The sentence that skipped invariants do not change the exit code is limited to a judgement that evaluated at least one. No requirement line was added: PROOF-015, 188, 194 and 195 ask for this behaviour, and the reworded 466 no longer contradicts them |
| Not blocking 1 | `late_fees::a_kill_run_over_fees_checks_every_epoch_and_exits_0` in `tests/proof-check/late_fees.rs` requires exit 0, `366 of 366` and no `not done` line. With plant 14 (`>=` for `>` in `not_followed`) it fails with exit 2 where 0 is required (`logs/fix/plant14.log`), and the 19 other tests of that filter pass. Without the plant it passes |
| Not blocking 2 | Not changed in the code; it is a line in `out/v4/TODO.md` for the checker lane. The sentence of this page that said otherwise is corrected |
| Not blocking 3 | Both comments say "version 3 and higher" now |
| Not blocking 4 | Declined here, and noted in `out/v4/TODO.md`. The proposed sentence counts a version for a line once *the command it is about* follows it. That would close the lines about the checker again, which finding 1 opens. Which reading holds needs a decision |

Markers changed in `proof-specs.md`. The file has 894 lines at `[x]` now, 903 before. `report.txt` and `check.txt` describe the merge commit and not this round.

| Line | Before | After |
|---|---|---|
| PROOF-175, 183, 184, 185, 186, 190, 191, 545, 1013 | `[x]` | `[ ]` |
| PROOF-466 | `[x]` | `[x]`, with the new text "evaluated at least one invariant, finds none violated and …" |

Tests that cite a reopened line keep the citation. They show the line at versions 1 to 3.

| Line | Tests that cite it |
|---|---|
| 175 | `check/tests.rs`: the tests of V14, V15 and V16; `check_cmd/tests.rs`: `in_a_run_directory_v17_is_evaluated_…` |
| 183 | `tests/proof-check.rs`: `previous_must_be_of_an_earlier_epoch`; `check_cmd/tests.rs`: `the_previous_image_makes_v18_part_of_the_check`, `v18_uses_the_latest_…`, `a_violation_against_both_earlier_images_…`, `v23_uses_the_latest_…` |
| 184 | `tests/proof-check.rs`: `a_finished_run_passes_…`, `a_run_directory_whose_egress_lost_…`; `check/tests.rs`: the three tests of V17; `check_cmd/tests.rs`: `in_a_run_directory_v17_is_evaluated_…` |
| 185 | `check_cmd/tests.rs`: `v18_uses_the_latest_…`, `a_violation_against_both_earlier_images_…`, `v23_uses_the_latest_…`; `tests/proof-kill.rs`: `the_first_commit_of_a_life_…`, `an_epoch_checked_at_a_restore_…`; `tests/proof-check.rs`: `a_finished_run_passes_…`, `without_kept_images_v18_…` |
| 186 | `check/tests.rs`: `a_well_formed_stream_allows_no_recon_break_…` |
| 190 | `probe/tests.rs`: `invariants_are_checked_on_the_image_on_disk_…`; `tests/proof-kill.rs`: `the_first_commit_of_a_life_…`; `tests/proof-check.rs`: `run_checks_every_epoch_it_commits_…` |
| 191 | `probe/tests.rs`: `invariants_are_checked_on_the_image_on_disk_…`; `tests/proof-kill.rs`: `an_epoch_checked_at_a_restore_…`; `tests/proof-check.rs`: `run_checks_a_restored_epoch_…`, `run_with_check_invariants_evaluates_v22_…` |
| 545 | `check/tests.rs`: `inv_029_reports_…`, `invariants_are_named_as_the_specs_name_them` |
| 1013 | `tests/proof-check.rs`: `check_requires_both_output_files_…` |

Runs of 30 December at `30a3fac8` on a clean tree, under the machine lock, after a build. The logs are in `logs/fix/`.

| Run | Time | Result |
|---|---|---|
| `proof-check` with plant 14, filter `fees` | 13:36 to 13:37 | 19 passed, 1 failed, as it must |
| `cargo test -p nc-gym-card --lib --test proof-errors --test proof-check --no-fail-fast` | 13:37 to 13:44 | 997 passed, 0 failed, 4 ignored |
| `cargo test -p nc-gym-card -p nc-gym-card-oracle --no-fail-fast` | 18:07 to 18:39 | 3,067 passed, 0 failed, 17 ignored |
| `cargo test --release -p nc-gym-card --test settle` | 18:39 to 18:41 | 203 passed, 0 failed |

The leg is a repeat. The machine was suspended from 14:14:53 to 15:12:46 during the first one (started 13:44), so that one does not count. The kernel log shows no
suspend inside the runs of the table. The leg has one test name more than the leg at `51fe1d8b`, the new kill run, and no name less. The release build was not run end to end again:
between the two heads only documents, two comments and a test changed.
