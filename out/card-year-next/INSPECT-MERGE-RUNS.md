# Runs for INSPECT-MERGE.md, at f37b083 (worktree nanocrick-merge-plants, debug build, cargo 1.101.0)

## Table

| Item | Result |
|---|---|
| F4 `export --out DIR/<temporary file>` | CONFIRMED: exit 0 and the file is written, four names |
| F5 kill run inside `killed/` blocks the outer one | CONFIRMED: exit 65 `CARD-E-FOREIGN-FILE` |
| F8 `run --kill-seed` with an unreadable variable | CONFIRMED: exit 64 after stream and kill directory were made |
| Plant 1, `create_sinks` given `Images::Valid` | failed as expected |
| Plant 2, no length comparison in `push` | failed as expected |
| Plant 3, no length comparison in `sync` | **STAYED GREEN**; the requirement (RUN-175) is held by the sister test, so no break |
| Plant 4, `&[]` for `&[LIFE_LOCK]` | failed as expected |
| Plant 5, judge before the locks | failed as expected |
| Plant 6, skip absent names at removal | failed as expected |
| Plant 7, `nc_conformance::cell::run_limited` | failed as expected |
| Plant 8, `Pipeline::builder` named in `errors.rs` | stayed green as predicted: F2 confirmed |

Four proposed `BREAKS.md` entries are at the end (F4, F5, F8, F2). The worktree is clean at `f37b083`.

## Reproductions

Binary `target/debug/card-year` of `cargo build -p nc-gym-card`. Every command ran under `flock /home/julian/Projects/machine.lock`. Fixture `short` (digest `f689d401...`), kill seed 7. Scripts and full logs: `target/tmp/merge-f4/`, `merge-f5/`, `merge-f8/` of the worktree (`f4.sh`/`f4.log` and so on).

### F4 confirmed

Adaptation: the four temporary names of proof-design §2.1 were each tried, with `digest.txt` and `life.lock` as controls.

    card-year run --fixture short --dir d                      # exit 0
    card-year export d --out d/digest.txt.tmp                  # exit 0, "epoch 9, 114688 bytes, d/digest.txt.tmp", file written
    card-year export d --out d/export.bin.tmp                  # exit 0, written
    card-year export d --out d/ingress.bin.tmp                 # exit 0, written
    card-year export d --out d/ingress.manifest.tmp            # exit 0, written
    card-year export d --out d/digest.txt                      # exit 64 (control)
    card-year export d --out d/life.lock                       # exit 64 (control)

PROOF-573 is `[x]` and requires exit 64 and no file for the first four. `OWN_FILES` (`src/proof/export_cmd.rs:13-27`) holds none of them. The list in `tests/proof-core/files.rs:321-324` lacks the four names and `life.lock`.

### F5 confirmed

    card-year run --fixture short --dir d --kill-seed 7 --kills 1          # exit 0; leaves kill-7-1/{kills.txt,digest.txt,life-0.tsv}
    mkdir -p d/kill-7-1/killed/kill-7-1
    card-year run --fixture short --dir d --kill-seed 7 --kills 1          # exit 65
      card-year: CARD-E-FOREIGN-FILE: .../d/kill-7-1/killed/kill-7-1: no command of card-year makes this, and the command would remove it; nothing was removed

Adaptation, so that the directory is made by card-year and not by `mkdir`: remove the planted directory, then

    card-year run --fixture short --dir d/kill-7-1/killed --kill-seed 7 --kills 1   # exit 0; makes killed/{command.lock,ingress.bin,ingress.manifest,kill-7-1/}
    card-year run --fixture short --dir d --kill-seed 7 --kills 1                   # exit 65, same message

So the message is untrue for a directory that card-year itself made. The run was sequential, not an inner kill run alive while the outer one waited.

### F8 confirmed, both variables

    CARD_YEAR_WAIT_S=abc card-year run --fixture short --dir new --kill-seed 7 --kills 1       # exit 64
      left: new/{command.lock,ingress.bin,ingress.manifest}, new/kill-7-1/{reference,killed}/{ingress.bin,ingress.manifest}
    NC_CONFORMANCE_TIMEOUT_S=abc card-year run --fixture short --dir new2 --kill-seed 7 --kills 1   # exit 64
      left: new2/{command.lock,ingress.bin,ingress.manifest}
    (with a kill directory from an earlier run) CARD_YEAR_WAIT_S=abc card-year run ... --dir old ... # exit 64, every file unchanged (sha256 compared)
    CARD_YEAR_WAIT_S=abc card-year run --fixture short --dir plain                                    # exit 0: a plain run does not read it

Nuance against the report: proof-design §2 line 74 lists what a command judges before it creates anything (flags, world parameters, mutation request, topology, plans and kill count); environment variables are not in that list. The sentence that orders variables before the directory is touched (line 153) is about `attack` suites. No requirement line was found that covers F8 for `run`, so it is a gap in the design more than a break of a written line.

## Plants

Each: one edit in the worktree, `cargo test -p nc-gym-card <target> --no-run`, then the named test under the lock, then `git checkout -- .` with `git status --porcelain` empty before and after. All eight named tests passed at the clean head first, each as exactly one test. Diffs `target/merge-logs/plant<n>.diff`, logs `plant<n>.log`, script `plant.py`.

| # | Edit | Test (target) | Result |
|---|---|---|---|
| 1 | `run/start.rs`: `create_sinks(.., Images::Valid)` | `a_start_without_an_image_file_gives_the_sinks_an_earlier_one_left_new_files` (run-start) | failed as expected: inode of `egress.bin` unchanged (run-start.rs:1477) |
| 2 | `run/start/length.rs`: no `judge_length` in `push` | `a_sink_of_another_length_ends_the_run_at_the_very_next_push_or_sync` (run-start) | failed as expected: "egress push: something was called after the change" |
| 3 | same file: no `judge_length` in `sync` | `a_sink_of_another_length_ends_the_run_before_the_next_commit_writes_anything` (run-start) | **STAYED GREEN** (see below) |
| 4 | `proof/run_cmd/entries.rs`: `&[]` for `&[LIFE_LOCK]` | `a_kill_run_removes_everything_that_an_earlier_one_can_leave_...` (proof-core) | failed as expected: exit 65, `CARD-E-FOREIGN-FILE` on `killed/life.lock` |
| 5 | `proof/rundir/process.rs` `remove_held`: `judge(dir)?` before `lock_below` | `the_locks_are_held_while_the_directory_is_judged_...` (lib) | failed as expected: "command.lock is free" |
| 6 | `proof/rundir.rs` `remove_results_with`: `continue` where `kind::entry` finds nothing | `starts::a_run_after_a_fresh_that_synced_...` (proof-errors) | failed as expected (starts.rs:137) |
| 7 | `proof/errors/real.rs`: `nc_conformance::cell::run_limited` | `no_suite_starts_a_process_except_through_...` (lib) | failed as expected: names `errors/real.rs` and the line |
| 8 | `proof/errors.rs`: a dead function naming `nanocrick::Pipeline::builder` | `both_sweeps_build_their_pipelines_with_assemble_...` (proof-sim) | stayed green, as the report predicted: shows F2 |
| 8c | control: the same function appended to `proof/sim.rs` | same | failed: "sim.rs uses Pipeline::builder", so the test is live and only its file list is short |

### Plant 3, why the named test stays green

The test `a_sink_of_another_length_ends_the_run_before_the_next_commit_writes_anything` changes the sink at a `tick` entry. After a tick the engine pushes again (pushes of 0 records included: `tick 1`, `egress push 0`, `dlq push 0`, `source pull 1`, ..., `egress push 0`, `dlq push 0`, `egress sync` in the trace of plant 2), so the comparison before a push meets the change before any `sync` does. The test cannot see the comparison at `sync`, though its `@spec` line names RUN-175 only, the requirement of that comparison.

With the same plant, `--test run-start --test proof-core --test proof-errors --lib` were run whole (`--no-fail-fast`): one failure, `a_sink_of_another_length_ends_the_run_at_the_very_next_push_or_sync` (run-start.rs:2004, "egress sync: something was called after the change": the engine went on to write `sp.a.tmp`). 812 unit tests, proof-core 195, proof-errors 68 and the other 108 of run-start passed (`target/merge-logs/plant3-wide.log`). The other test targets were not run with this plant.

### Also run for F5

An empty `base/` and an empty `compare.tmp/` made by hand in `d/kill-7-1/killed/` each give the same exit 65 `CARD-E-FOREIGN-FILE` (`target/tmp/merge-f5b/`).

## Proposed `BREAKS.md` text

None of these is in `gym/card-year/BREAKS.md` at `f37b083` (B-076 is about other targets of `--out`, B-077 about other refusals). Appended as B-096 to B-099, the four entries passed `every_entry_of_breaks_md_has_its_fields_a_known_class_and_status_and_a_guard_when_fixed` and `breaks_md_has_an_entry_for_each_behaviour_of_the_engine_that_is_unsafe_on_its_own` (`target/merge-logs/breaksfmt.log`); the file was then restored.

## B-NEW-merge-1 `card-year export --out` writes over temporary files of its own run directory

- Class: harness
- Status: open
- Claim: `card-year export` writes no file that the design names for a run directory, except `export.bin`
  (NC-GYM-CARD-PROOF-573)
- Found by: inspection of the merged tree by reading, then run at `f37b083`
- Reproduce: `card-year run --fixture short --dir d`, then each of `card-year export d --out d/digest.txt.tmp`,
  `d/export.bin.tmp`, `d/ingress.bin.tmp` and `d/ingress.manifest.tmp` in place of `d/digest.txt.tmp`
- What happened: expected, exit 64 and no file. Observed, exit 0 each time, and an export of 114,688 bytes written under
  the name. `--out d/digest.txt` and `--out d/life.lock` are refused with 64
- Root cause: `OWN_FILES` in `gym/card-year/src/proof/export_cmd.rs` lacks these four names of proof design §2.1. The list
  of names in the test of the line lacks them too, and `life.lock`, so it passes
- Fix: none yet
- Guard: none yet

## B-NEW-merge-2 A kill run made in `killed/` stops every later kill run of the directory around it

- Class: harness
- Status: open
- Claim: none; proof design §5.1 provides for a kill run that a user started in `killed/`
- Found by: inspection of the merged tree by reading, then run at `f37b083`
- Reproduce: `card-year run --fixture short --dir d --kill-seed 7 --kills 1`;
  `card-year run --fixture short --dir d/kill-7-1/killed --kill-seed 7 --kills 1`; then the first command again
- What happened: expected, the old directory removed, or a refusal that says why. Observed, exit 65,
  `CARD-E-FOREIGN-FILE: .../d/kill-7-1/killed/kill-7-1: no command of card-year makes this`, although a command of
  card-year made it. An empty `base/` or `compare.tmp/` made in `killed/` by hand is refused the same way. Nothing is
  lost, and removing the directory by hand lets the run go on
- Root cause: `refuse_foreign_kill_run` allows in `reference/` and `killed/` what a `compare.tmp/` may hold and
  `life.lock` (NC-GYM-CARD-PROOF-998), which leaves out the directories that a run makes in its own directory
- Fix: none yet
- Guard: none yet

## B-NEW-merge-3 A kill run with an unreadable time variable exits 64 after it has written the stream and its directory

- Class: harness
- Status: open
- Claim: none; a request that is refused should leave nothing behind (proof design §2, which does not name the variables)
- Found by: inspection of the merged tree by reading, then run at `f37b083`
- Reproduce: `CARD_YEAR_WAIT_S=abc card-year run --fixture short --dir new --kill-seed 7 --kills 1`; with another new
  directory, `NC_CONFORMANCE_TIMEOUT_S=abc` in place of `CARD_YEAR_WAIT_S=abc`
- What happened: expected, exit 64 and no directory. Observed, exit 64 both times. With `CARD_YEAR_WAIT_S`,
  `new/` holds `command.lock`, the stream, and `kill-7-1/reference/` and `killed/` with the stream. With
  `NC_CONFORMANCE_TIMEOUT_S`, it holds `command.lock` and the stream. Where the kill directory of an earlier run exists,
  every file in it stays as it was
- Root cause: `drive` in `gym/card-year/src/proof/parent.rs` makes the stream before it reads the time limit of a life,
  and reads `CARD_YEAR_WAIT_S` only where it removes an old directory or starts a life
- Fix: none yet
- Guard: none yet

## B-NEW-merge-4 `attack errors` could build its pipeline without `assemble` and no test would notice

- Class: harness
- Status: open
- Claim: `attack sim`, `attack power` and `attack errors` build every pipeline with `assemble` (NC-GYM-CARD-PROOF-269)
- Found by: inspection of the merged tree by reading, then by a planted line at `f37b083`
- Reproduce: add to `gym/card-year/src/proof/errors.rs` a function with `let _ = nanocrick::Pipeline::builder;` and run
  `cargo test -p nc-gym-card --test proof-sim -- both_sweeps_build_their_pipelines_with_assemble_and_in_no_other_way`
- What happened: expected, a failure. Observed, a pass. The same function in `src/proof/sim.rs` fails the test
- Root cause: the test reads only the files of `attack sim` and `attack power`
- Fix: none yet
- Guard: none yet

## Not run

Items 1 to 3 of the report's list (the whole suite, `attack mutants`, `attack errors` and `attack oracle` at release scale), as briefed. Nothing here checks F1, F3, F6, F7 or F9 to F11.
