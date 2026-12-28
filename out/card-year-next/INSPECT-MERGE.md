FAST-FORWARD

Condition: the gate of `AGENTS.md` is green on this machine. This inspection ran no cargo command and no test binary; everything below comes from git, from reading, and from two short Python scripts.

Head inspected: `f37b083bd40d`, equal to `origin/claude/card-year-next`; base `71529fc4b146`, equal to `origin/cc/card-year`. Paths are relative to `gym/card-year/` unless they begin with `docs/`. "proof-design", "proof-specs" and "engine-specs" are the files under `docs/intent/gym/card-year/`.

# 1. Findings

No finding is BLOCKING. Eleven are not blocking, ordered by weight.

**F1. NOT BLOCKING. 34 requirement lines are `[ ]` although their code and tests are in the tree.** engine-specs:261 (RUN-113) and proof-specs:668 (269), :824-853 (935-954, 1110-1119), :954 (407), :964 (412). At the base the card-year specs had no `[ ]` line; 113, 269, 407 and 412 were `[x]` there and went back when the io-errors text widened them. The integrator marked the other lanes' lines (`9bb3052`, `06f5023`) and not these. The specs say less than the tree does, so nobody is misled into trusting something, but the arrow is not closed. Two of them must not simply be ticked: 269 (F2) and 407 (F3).

**F2. NOT BLOCKING. PROOF-269 now covers `attack errors`, and its test does not look there.** The line says all three suites "build every pipeline with `assemble`". `both_sweeps_build_their_pipelines_with_assemble_and_in_no_other_way` (tests/proof-sim.rs:138) reads only `sim*` and `power*` files. `src/proof/errors.rs` does call `assemble`; a change that stopped it would not be noticed by this test.

**F3. NOT BLOCKING. PROOF-407 lists eleven engine breaks, `ENGINE_BREAKS` holds ten** (src/proof/evidence.rs:362-373). The eleventh, "an unsynced image trusted at a restore" (B-072), is held only through `breaks_md_names_every_case_of_b_072_in_its_entry` (tests/proof-errors.rs:169), which does not check that the entry has class `engine` through the shared function.

**F4. NOT BLOCKING. `card-year export DIR --out DIR/digest.txt.tmp` writes, although PROOF-573 is `[x]` and requires exit 64.** PROOF-573 refers to every name of proof-design §2.1. The merged §2.1 names `export.bin.tmp`, `digest.txt.tmp`, `ingress.bin.tmp` and `ingress.manifest.tmp`; `OWN_FILES` (src/proof/export_cmd.rs:13-27) holds none of them. The list was extended by `life.lock` only. The test's own list (tests/proof-core/files.rs, `export_refuses_to_replace_a_file_of_the_run_directory_and_writes_any_other_name`) lacks the four names and also `life.lock`, so it stays green. Harm is small: these are temporary files that a run replaces or removes. From reading; command in section 2.

**F5. NOT BLOCKING. fix-files and fix-life together: a kill run inside `killed/` blocks the outer kill run for good, with a wrong reason.** proof-design §5.1 (:409) provides for "a kill run that a user started in `killed/`": the outer one waits for its locks. But PROOF-998 then refuses what that inner run leaves (`killed/kill-7-1/`, likewise `base/` or `compare.tmp/`) with `CARD-E-FOREIGN-FILE`, "no command of card-year makes this", which is untrue. Nothing is lost and the user can delete the directory by hand. The design should say that this is refused, or allow it.

**F6. NOT BLOCKING. README.md describes the tree before the merge.** The suite table has no row for `errors`; :114 and :116 say nine suites (`Suite::ALL_IN_PROCESS` has ten, src/proof/suite.rs:42); :130 lists "Errors from a sink while the process lives on, such as a full disk or a failed sync" as not attacked, which is what `attack errors` attacks; B-072 and B-095 are open and not named. RESULTS.md has no `errors` row, and its rows describe older revisions. The coordinator says the README and RESULTS.md are a later step of this session, so this is recorded and not held against the merge.

**F7. NOT BLOCKING. The mutants have not been run on this tree, as far as the tree says.** BREAKS.md, *Surviving mutants*, reports 52 killed at `8bbba11`. The merge rewrote files under the mutants. Checked by script: each of the 52 `find` fragments still occurs exactly once in its file. Not checked: that each named test still kills its mutant.

**F8. NOT BLOCKING. `run --kill-seed` reads its variables too late.** `src/proof/parent.rs` calls `subject.stream()` before `subject.time_limit()`, and `CARD_YEAR_WAIT_S` is read later still, so an unreadable value ends with exit 64 after a stream, and for `CARD_YEAR_WAIT_S` also the kill directory, has been made. proof-design §2 wants a refused request to leave nothing behind. When the kill directory exists, the value is read before anything is removed, so no evidence is lost.

**F9. NOT BLOCKING. proof-design:1391 leaves `errors` out of the suites whose processes have a limit on their whole duration.** Its `limit:*` cases start `card-year run` under `run_limited` with a duration (src/proof/errors/real.rs, `run_command`). A slow machine can therefore fail `attack errors` without a defect, which this bullet exists to say.

**F10. NOT BLOCKING. Tests that depend on the machine.** `a_run_that_cannot_copy_an_image_ends_with_74_at_once` (tests/proof-core/pipeline.rs) now uses a directory of mode 555, which root ignores: run as root it fails. `a_link_turned_during_the_start_checks...` (tests/run-start.rs:1660) needs one lucky interleaving in 1,000 starts and panics otherwise. The older form, a FIFO in place of the manifest, was deterministic and is no longer possible because `start` refuses a FIFO. A lone failure of either should be read with this in mind.

**F11. NOT BLOCKING. Texts that are wrong or not readable cold.**
- src/proof/errors.rs:5 says "two ways into B-072"; there are three.
- src/proof/rundir/process.rs: the message says "killed at its time limit" where the design speaks of the quiet limit.
- BREAKS.md, B-072 "Guard: none yet", though `attack errors` holds its three cases; B-095 names its test under Guard in the same situation.
- BREAKS.md, B-091 cites §15 for "no verdict depends on speed", which §15 no longer says.
- BREAKS.md, B-073 to B-087 cite `redteam-verify.sh` with step numbers. That file is not in the repository and the text does not say so.
- tests/run-start.rs: test names ending in "are_the_engines_to_refuse" beside lines that now give the refusal to `start`.
- src/proof/common.rs: the comment on `FOREIGN_FILE` names only `--fresh`; kill runs and `compare` use it too.

# 2. What was examined and holds

**Merge commits.** `9bb3052`: no conflict in code; it marks oracle lines `[x]`, each with a test. `ad4c06e`: clean. `fbffa9f`: the one real conflict, kill-run removal, is resolved in the right order: take the locks, judge the directory under them, remove. PROOF-998 and §2.1 allow `life.lock` only in `reference/` and `killed/`, and tests cover both. `ca3ed6b`: `create_sinks` receives the answer of the image check, so io-errors' new names for sinks (RUN-193) and fix-files' early refusals (RUN-160 to 164) apply in one order.

**Post-merge commits.** None weakens a test.
- `d4b6622`: BREAKS.md only.
- `06f5023`: every line it marks (106, 115-117, 665, 965-979) has a test that can fail.
- `23cd8c3`: the old linked-sink test could not reach its case after the merge, because `start` refuses the link first (RUN-160, own test). The case is now given to `create_sinks`, and a new test compares inodes through `start`. Coverage grew.
- `f37b083`: `remove_results_with` no longer looks on the real file system before it removes. `OsDir::remove` already accepts a missing name, so real runs behave as before and the in-memory tests see the removals. Processes of `attack errors` now go through `process::run_limited`, as PROOF-979 requires.

**Interactions.** The removal lists of `--fresh`, kill runs and `compare`, the foreign-file judge and `life.lock` agree, apart from F4 and F5. `attack errors --case` keeps the evidence rule of PROOF-976. The comparison of world sets ends its second thread on every early return, because the subject is dropped inside the scope. `errors::launch` does not wrap its in-memory sinks in the length comparison of RUN-175; that comparison is reached by the `limit:*` cases and by run-start tests.

**Markers.** By script: no line removed, no number twice, and every line that became `[x]` is cited by code and by a test. The tests of the lines above were read, not run.

**BREAKS.md.** B-001 to B-095 without a gap. B-074 and B-093 are `mitigated` and the guards they name exist. B-072 and B-095 are `open`, with commands.

**Boundaries.** `crates/`, `conformance/`, `Cargo.toml`, `Cargo.lock`, `AGENTS.md` and the package manifest are unchanged. `git diff --stat 83c3ed1^ a05ac84` is empty: the snapshot with planted defects is undone in full, and no `plant(` call of it is at the head.

# 3. To run when the machine is free

First `export PATH="$HOME/.cargo/bin:$PATH"`. The commands, most wanted first:

1. `cargo test -p nc-gym-card -p nc-gym-card-oracle`
2. `cargo run --release -p nc-gym-card --bin card-year -- attack mutants` (F7; expected 52 killed)
3. `cargo run --release -p nc-gym-card --bin card-year -- attack errors --scale release`, then `attack oracle --scale release`
4. F4: `card-year run --fixture short --dir d; card-year export d --out d/digest.txt.tmp; echo $?` (required 64, expected 0)
5. F5: `card-year run --fixture short --dir d --kill-seed 7 --kills 1; mkdir -p d/kill-7-1/killed/kill-7-1`, then the first command again (expected exit 65, `CARD-E-FOREIGN-FILE`)
6. F8: `CARD_YEAR_WAIT_S=abc card-year run --fixture short --dir new --kill-seed 7 --kills 1; echo $?; ls new` (expected 64 and a directory that is not empty)

Plants, one at a time, in a worktree of their own, never committed. None has been run.

| Plant | Test expected to fail |
|---|---|
| src/run/start.rs: give `create_sinks` `Images::Valid` instead of `images` | `--test run-start a_start_without_an_image_file_gives_the_sinks_an_earlier_one_left_new_files` |
| src/run/start/length.rs: no length comparison in `push` | `--test run-start a_sink_of_another_length_ends_the_run_at_the_very_next_push_or_sync` |
| the same file: none in `sync` | `--test run-start a_sink_of_another_length_ends_the_run_before_the_next_commit_writes_anything` |
| src/proof/run_cmd/entries.rs: `&[]` for `&[LIFE_LOCK]` | `--test proof-core a_kill_run_removes_everything_that_an_earlier_one_can_leave` |
| `remove_held`: judge before the locks are taken | `--lib the_locks_are_held_while_the_directory_is_judged` |
| src/proof/rundir.rs, `remove_results_with`: skip names that `kind::entry` does not find | `--test proof-errors starts::a_run_after_a_fresh_that_synced` |
| src/proof/errors/real.rs: `nc_conformance::cell::run_limited` | `--lib no_suite_starts_a_process_except_through_the_functions_that_hand_on_the_lock` |
| src/proof/errors.rs: name `Pipeline::builder` in code | none expected; `both_sweeps_build_their_pipelines...` stays green, which shows F2 |

# 4. Not checked

- Nothing was compiled or run. Every statement about what a test would do is from reading.
- src/proof/compare/worlds/tests.rs, tests/proof-errors/{defects,plan,files,real,unsynced}.rs: names, `@spec` lines and parts only, not each assertion.
- The bodies of the later run-start tests (RUN-157 to 174) were not all read line by line.
- WIP commits `7567d05` and `2577401`: by their file lists; what they left was judged at the head.
- The rules and world leaves, which the merge does not change; run times and memory at `release` and `long`; behaviour on a real power loss.

# 5. Against the integrator's report and the lane inspections

Written after sections 1 to 4, from `REPORT.md`, `suite.log`, `january.txt`, `year.txt`, `break-numbers.md` and the four `INSPECT.md`. The verdict did not change.

**Does the report claim anything the tree does not bear out? No.**
- Its table sums to 2477 passed, 0 failed, 17 ignored; `suite.log` holds 35 result lines with the same sums. Both digests are in the two text files. These are records of the cloud machine, not runs of mine.
- The four causes it gives for `23cd8c3` and `f37b083` match the diffs. "Removing an absent name is no error" is true of `OsDir::remove`.
- It names the open `[ ]` lines itself (F1). It does not say that PROOF-269 and 407 need a wider test before they may be marked (F2, F3).
- It says two tests fail as root; F10 names one. The other is `a_sink_that_cannot_be_written_is_refused...` in run-start.
- `d4b6622`'s message calls B-074 fixed and says io-errors is not merged. The files are right; the message stays in the history.

**Is a lane finding made worse by the merge? One, slightly.**
- fix-files N1 (a `compare.tmp/` in `killed/` is refused with an untrue message) is F5. fix-life's §5.1 now expects commands that a user starts inside `killed/` and waits for their locks, so the refusal contradicts the design more plainly than it did in the lane. Still no loss of data.

**Closed by the merge or after it.** fix-life M1 (lock order, `life.lock` in the allowed list), io-errors 1, 2 and 5 (§13.2 and B-095 name all ways; RUN-193 and 194 marked), oracle-year N3 (lines marked).

**Unchanged and still open, none blocking.** io-errors 3: the comment at tests/proof-errors/starts.rs:265 says "a repair turns this test red", which holds for a repair of both images only (BREAKS.md has it right). io-errors 6: no requirement line for a run after a failed `--fresh`. fix-life N1 to N6, of which N1 matters most: no test sees a wrong default for `CARD_YEAR_WAIT_S`. oracle-year N1. fix-files N3: the window between the comparison and one push, stated in the design.

**Left open by the lanes and settled only by `suite.log`.** fix-life was accepted with three `attack power` tests of `proof-sim` unfinished. The whole-suite log at `f37b083` reports that target as 120 passed, 0 failed. The gate on this machine should confirm it.
