# L4a, part 1: the command line at rules version 4, and the first run of `expiry`

Branch `cc/v4-check`, worktree `/home/julian/Projects/nanocrick-v4`, from `7e39528e`. Not pushed. `crates/` and `conformance/` are untouched. No break was found; the next free number is still B-108.

| Commit | What |
|---|---|
| `cbe140a9` | `src/proof/cli.rs` and the tests: `--rules-version 4`, `--world expiry`, `--hold-days`, `--uncleared-permille`, the usage text |
| `53ecd062` | `proof-design.md` §13.2: the row on heap allocation at the look for holds is deleted |
| `baa681d8` | Ten markers, and the README item "Rules that do not exist yet" |

## Before this part

`generate` and `run` refused `--rules-version 4`, `--world expiry` and both hold flags with 64. The defaults, the refusal of a setting that the version lacks, the default directory name and the comparison with the directory's stream already worked at version 4 below the command line (`src/world/params.rs`, `rundir.rs`, `check_choice`). So only `cli.rs` changed. Names and shapes are those of `cc/v5-join`; its other changes in that commit belong to version 5 or to part 2 (`flags_of`, `states_of`).

## The lines

Ten lines closed: PROOF-004, 575, 577, 646, 1191, 1192, 1193, RULES-WIRE-013, WIRE-143, LIFE-003. Open lines: 106 before, 96 after (proof 76, rules 17, approval-life 3).

New file `tests/proof-core/expiry.rs`, 10 tests. Red run: `logs/red.log`, at `7e39528e` with the tests alone. Plants: `plants.py`, `logs/plants.log`; one build of a clone at `53ecd062`, 16 tests green without a plant before and after, 22 rows, all red at the named test. Every plant errs at version 4.

| Line | Test (in `expiry.rs` unless named) | Red before the code because | Plant seen red |
|---|---|---|---|
| PROOF-575 | `generate_and_run_make_a_stream_of_version_4_that_states_its_defaults` | version 4 is "none of 1, 2 and 3" | 4 refused; 4 read as 3 |
| PROOF-577 | `versions::a_rules_version_that_is_none_of_1_to_4_…`, `fees::the_refusal_of_a_rules_version_names_the_four_that_exist` | the second: the text named three versions. **The first was green before the code**, since 5 was refused then too | 5 read as 4: both |
| PROOF-1191 | as 575, and `the_world_expiry_is_the_stream_of_the_set` | version 4 refused; `expiry` is no set | 4 read as 3; `expiry` with the default settings |
| PROOF-1192 | `a_hold_flag_below_version_4_is_refused_as_such_before_anything_exists`, `…_whatever_stream_the_directory_holds` | `--hold-days` was an unexpected flag; the second could not make its directory | the flag dropped; the version raised by the flag; a directory and lock file made before the refusal |
| PROOF-1193, LIFE-003 | as 575, and `the_set_and_the_flags_give_version_4_and_its_settings_wherever_they_stand` | version 4 refused | term 8; share 0 (1193 alone) |
| WIRE-143 | the same two | version 4 refused | first amount, repeat amount one cent higher at version 4 alone |
| PROOF-646 | `run_with_another_rules_version_than_that_of_the_directory_is_refused_at_version_4_too` (all 16 pairs of versions 1 to 4) | 64 in the place of 65 | versions 3 and 4 taken for equal; parameters not compared at 4 |
| PROOF-004 | `the_default_directory_name_of_version_4_hashes_its_settings_and_its_own_version_line` | version 4 refused, at the part that runs the command. The typed-in name before it was right already | version line of 3; no version line |
| WIRE-013 | `a_manifest_and_the_output_of_a_run_record_the_version_that_the_run_follows` (`generate`, `mutate`, `run`, versions 1 to 4) | **First red for a wrong reason**: my test named a mutation kind that does not exist. Corrected before the code. Run red afterwards in the plant clone, with 4 refused as before the code: exit 64 for 0 (`logs/red-wire-013.log`) | the line `rules` says 3; the manifest says 3 |

- The name `slice-316a355ccf642b46` comes from `default_dir.py`, which hashes the text of `world-design.md` §6.1 with Python. The same script gives the names held for versions 1, 2 and 3. `cc/v5-join` holds the same one.
- `the_default_directory_name_of_a_mutated_stream_of_version_4_…` was green from the start: that code already worked. It turned red with both plants on the name.
- RULES-INV-038 and ENGINE-RUN-113 were closed by step 0b, with plants of its author and of its inspector. Nothing to do.
- PROOF-582 (the line `rules`) is seen by the test of WIRE-013 too, but I left it open for part 2, with the other lines of the output of `run`.

**Tests changed:** the unknown version moves from 4 to 5 in `versions.rs` and `fees.rs`. Four tests have new names because the old ones had become false; see "The leg".

## First run of `expiry`

`logs/expiry.log`, release build at `cbe140a9`, `expiry.sh`: everything from the command line, `hostile-expiry` by `mutate` with each of the 46 kinds once under seed 1. The table was read from the files by `join/e2e/table.py`, which uses no code of the repository.

| | Plan | `expiry` | Plan | `hostile-expiry` |
|---|---|---|---|---|
| barriers | 71 | 71 | 70 | 70 |
| `EXPIRED` | 174 of 180 | 174 of 180 | 223 | 223 |
| `AFTER_END` | 0 | 0 | 1 (slot 1919, `flags` 4) | the same |
| dead letters | 0 | 0 | 26 | 26 |
| late fees | 15 | 15 | 16 | 16 |
| egress records | 1,044 | 1,044 | not noted | 961 |
| digest | `1ee4b27c…` | `1ee4b27c60f50b1c…` | `a83e48a4…` | `a83e48a471598377…` |

The streams have the held digests `c7bbd2d9` and `b4f41615`. `compare --epochs all` finds no difference at 71 and 70 epochs. The six slots that stay `OPEN` are among the 28 open ones, each with its end after the last step. A second run with `--fresh --check-invariants` has the same digest.

**What `check` reports now: no violation, because it evaluates nothing.** The brief expected violations; those (80 and 77) are from before `check` declined version 4. Now it lists V1 to V30, INV-029, `recon_breaks`, `ticks_ignored` and `approval_flags` as skipped, prints `violations 0` and exits 2. `run --check-invariants` prints `checked 0 of 71 epochs incomplete, exit 2` and exits 2. The plan's row "71 of 71 epochs, 0 violations" is for the checker part.

`run` and `report summary` print `?:174` for `EXPIRED` and nothing for `AFTER_END`.

## The leg

At `baa681d8`, clean tree, under the machine lock, built before it was taken; 18 suspend lines before and after; load 6.6 at the start, 6.5 at the end (`logs/turn.txt`).

| Run, 31 December | Result |
|---|---|
| `cargo test -p nc-gym-card -p nc-gym-card-oracle --no-fail-fast`, 14:34 to 14:53 | 3,093 passed, 0 failed, 18 ignored, 1,122 s |
| `cargo test --release -p nc-gym-card --test settle` | 203 passed, 0 failed, 0 ignored; it waited for another lane's run, times and load in `logs/turn.txt` |

Against step 0b's leg (`names.py`, `logs/names.txt`): 3,111 names against 3,101. Ten are new, all of `expiry.rs`. Four are renamed, all in `proof-core`: `…none_of_1_2_and_3…` to `…none_of_1_to_4…`, `…names_the_three_that_exist` to `…the_four…`, `…the_four_sets…` to `…the_five_sets…`, and `the_usage_text_names_version_3_the_set_fees_and_both_amounts` to `the_usage_text_names_the_versions_the_sets_and_both_amounts_of_a_late_fee`. No test is lost and none has another result.

## What parts 2 and 3 start from

- **Part 2, output of `run` and reports.** `digest.rs`: `STATES` and `FLAGS` become `states_of` and `flags_of`, as on `cc/v5-join`. Lines: PROOF-579, 580, 582 to 585, 1052, 1053, 1055, 1170, 1194 to 1196; STMT-063, 064, 103. `on_dir(&dir, "run --world expiry --dir {}")` now gives a finished run of version 4 for these tests. The figures above (15 fees, 44,910 cents; 202,541 due; 2,000,881 credited) are the program's own and no evidence by themselves.
- **Part 3, checker.** `FOLLOWED`, `NOT_FOLLOWED`, V11, V18, V26 to V30, then the INV lines, with the `[x]` lines that step 0b's inspection names (INV-001, 005 to 010, 012, 014 to 017). `expiry.sh` run again shows the change of `check`.
- **README.** The item still says, rightly, that `check` and `report` do not follow version 4 and that the state prints as `?`. Parts 2 and 3 each take their half out. A section on version 4 like that on version 3 is left to closing.

## Decided by the author

1. **PROOF-577's first test keeps its place** though it was green before the code: the second test and the plant defend the line.
2. **WIRE-013 is marked on the manifests and the line `rules`.** The only other text that names a rules version for a run is the section of `measure`, which takes `slice` and `year` alone and has its own test at version 2. The lines by version of `attack kills` lack version 4 until step 3 (PROOF-1225); they leave it out and record nothing wrong.
3. **The usage text says "rules version 2 or higher"** in the place of "2 or 3", as `cc/v5-join` does, so the merge has less to change.
4. **Red tests were not committed by themselves**; tests and code are one commit, so that each commit passes its tests. The red run is in the log.

## Not verified

- No attack suite, no `attack mutants`, none of the 18 ignored tests, no other leg of the gate.
- PROOF-1192 has no plant that lets the directory's stream decide the version; "raised by the flag" is the nearest.
- The late fees were counted from the statement slots by a script of mine, not kept in a file.
