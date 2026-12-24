# Inspection of the failing tests: lane `proof-core`

## Counts
- Requirement lines in scope: 104. With no test: 0. With ignored tests only: 46 (listed at the end).
- Tests: 88. Run: 0 pass, 41 fail, 47 ignored (args 9, checks 1, inputs 5, pipeline 32), 0 compile errors.
- The 41 fail on a `todo!()` of this lane, directly or through the binary (exit 101), except `the_source_of_run_calls_start…`, which fails on its assertion that `run_cmd.rs` names `start`. All are right reasons. Every ignore reason names sibling lanes.
- **BLOCKING 2. NON-BLOCKING 14 (N1 to N6 before implementing). Forks 5.**

I read the tests against the lines and the design. I ran the lane's tests once and wrote no trial implementation. "Would pass" below is reasoning, not an experiment.

## BLOCKING

**B1. No test compares the mutation lines (PROOF-048).** "If the parameters, the kind **or the mutation lines** that the flags of `card-year run` ask for differ from the manifest …, exit 65".
- `flags_must_ask_for_the_parameters_and_the_kind…` has no `WorldChoice::Fixture` row.
- In `a_refused_run_names_its_reason_last…` each row differs earlier: `short` against `hostile-short` in kind; `hostile-short` against `hostile` in parameters (`end_date` and others).
- Wrong implementation that would pass: `check_choice` that compares parameters and kind only. Then `run --dir D --fixture hostile-drop_leg` on a directory holding `hostile` (both over `golden`) silently runs the other stream.
- Smallest fix: one ignored test ("needs lanes world-params, world-gen, proof-matrix") of `check_choice(&Fixture("hostile-short"), m)`, with `m` built from `fixture("hostile-short").params`. Cases: the fixture's own request is accepted; another seed, another count and one kind missing are each `CARD-E-STREAM-DIFFERS`.

**B2. `--seed` contradicts accepted reading 4 as it is worded (PROOF-001).** Reading 4: "`--mutation-seed` and the other seeds are decimal on the command line". The tests require the opposite for the world seed:
- `a_value_another_leaf_reads_is_a_usage_error…` has `generate --seed 7` as a refusal.
- `flags_whose_values_other_leaves_read…` passes the manifest text `--seed 4341524459454152` and expects `0x4341524459454152`. Read as decimal that is another number.
- The design leans to the tests: a parameter flag goes through `WorldParams::set` "from its manifest name and text form", which is 16 hexadecimal digits. If "the other seeds" meant only `--kill-seed`, the tests are right and nothing changes.
- Needs one sentence from the coordinator. If decimal: move `--seed 7` to the accepted lines and give the round trip its seed in decimal. If hexadecimal: say so in the usage text, since `--seed` and `--mutation-seed` then differ in base.

## NON-BLOCKING

### `--fresh`, the path that deletes
**N1. A refusal of the request itself is never tried on a directory with results (PROOF-429, 526, 530).** `run --fresh --batch 0`, `run --fresh --accounts 0` run only in empty directories. An implementation that removes first and validates afterwards would pass. Fix: add `run --fresh --batch 0 --dir {}` (64) and `run --fresh --accounts 0 --dir {}` (64) to `a_fresh_run_that_is_refused_has_removed_nothing`.

**N2. Nothing unnamed stands in the directories (PROOF-058, 059).** `starting_over_removes_every_result…` looks only at the paths in `REMOVED` and `KEPT`; `a_fresh_run_begins…` checks the stream files and one kill file. The order test compares the exact list of paths, but only of removals made through `DirOps`. A removal elsewhere, for example in `start_over`, of a file the design does not name goes unseen. Fix: put `notes.txt`, `lock`, `command.lock` and `life-0.tsv` into `used_directory`, and compare the whole tree with "before, less `REMOVED`" there; put `notes.txt` into the binary test too.

**N3. Deletion outside the directory through a link.** No test has `images` as a symbolic link to a directory elsewhere. A hand-written recursive `OsDir::remove` would follow it. Fix: one test: `images` links to `outside/` with a file in it; after `remove_results` the link is gone and `outside/` is unchanged.

What does hold: the exact set of paths, `epochs.tsv` last, the sync after it, stop at the first failure (74), `lock` held at every removal and released before `start`, the order lock then ingress, and four refusal reasons, each identified by its code name.

### `epochs.tsv` as evidence
**N4. No test in this lane fails when an epoch line is written before its commit closed (PROOF-025).** All pipeline tests look at runs whose commits all closed. "Not written at all" is caught (`a_run_records_its_resume_point…` compares the number of lines with the CHECKPOINTs, and each header with the kept image). The timing is tested in lane `proof-kill` (`a_commit_closes_at_sync_dir…`, PROOF-081), on a toy pipeline. Fix here, cheap: run `short` under `prlimit --fsize=65536`, as the test for PROOF-029 does. The first image needs over 100 KB, so the commit fails; require exit 74 and `epochs.tsv` equal to `format 1\nlife\t0\t0\t0\n`.

**N5. The append test reaches the `life` line only (PROOF-029).** In `a_run_that_cannot_append…` the limit is the file's length, so the first append fails, before any commit. An implementation that ignores a failed `epoch` line would pass here. `proof-kill` covers `epoch 2` with a refusing toy. Fix: a second case with the limit raised by the length of `life\t200000\t0\t0\n` (16 bytes).

**N6. The row `NC-E-SAVEPOINT-INVALID` forgives any change to `epochs.tsv` (PROOF-016, 485).** `after.insert("epochs.tsv", before…)` hides deletion and truncation as well. No restore ends in that run, so no line is due, and the file was whole: it should be unchanged. Fix: drop the exemption, or require that the new text starts with the old.

### Digest and text
**N7. Stale results (PROOF-034, 035).** `a_run_resumed_after_a_kill…` never compares `digest.txt` or `export.bin` with the later runs. An implementation that writes them only when absent would pass, and the second `run` prints another `start` line than the file holds. Fix: `assert_eq!(text(dir.join("digest.txt")), again.out)`.

**N8. A check that is always true (PROOF-054).** `an_edited_stream_whose_barriers_were_silenced…` asks for a stderr line with `'9'` and `1 << 40`. That number is 1099511627776, which contains a 9, so the required value is not tested. The barrier line's `'9'` and `'5'` are single characters too. The unit test `every_failed_end_check…` does test the texts. Fix: look for 9 and 5 as whole words after splitting on non-digits.

**N9. `run --check-invariants` is never run.** The line `checked` and exit 2 for an incomplete check are tested only in `render` and `CommandEnd`. By the coordinator's rulings, the code of PROOF-190 to 196 in `run_cmd.rs` is this lane's. Fix: one pipeline test on `short`: `9 of 9 epochs`, exit 0; on a finished directory, incomplete and exit 2.

### Exit codes and other
**N10. `lock` held without `--fresh`.** The comment above `a_refused_run…` mentions the two locks with one code name, but no row holds `lock` for a plain `run` (75, PROOF-016 for `start`). Add the row.

**N11. `report_and_check_refuse_a_foreign_image…`** accepts any exit but 65 for the image with its own tag and the one with none. A panic (101) passes for the own tag. `report` must give 0, `check` 0 or 1.

**N12. `no_command_without_fresh_removes…` (PROOF-063)** accepts every exit code, a panic included, and leaves out `mutate` into the directory. Exclude 101 and add the line.

**N13. PROOF-049 by source scan** reads `run_cmd.rs` only and accepts the word `start` in any string or `use`. A pipeline built in another file of the lane passes. Fix: scan every `// lane: proof-core` source for the forbidden words, and look for `start(`.

**N14. PROOF-419, "whatever checks failed before"** is tested only as a mapping from error to code. No test has a failed check followed by an error. Low risk; say so in the report if left.

## Forks
**F1. `run --fresh --keep-images LIST` with an epoch that is no barrier (PROOF-422 and 429).**
(a) Refused with 64 before anything is removed ("It refuses before it removes", design §2.3).
(b) Refused with 64 after the removals: PROOF-429 names only `lock_dir`, `check_inputs` and the agreement of the flags, and PROOF-422 says only "before the engine runs".
The declared `start_over(dir, options, world, ops)` has no parameter for the selection and removes before it returns the manifest, so the obvious implementation is (b): a typing error deletes a finished run. No test combines the two flags.

**F2. `export DIR --out FILE` where FILE is a file of the run directory (PROOF-009 and 063).**
(a) Refused, since PROOF-063 lets no command without `--fresh` remove an image, a sink or `epochs.tsv`.
(b) Written as asked (PROOF-009). The engine's `savepoint::export` guards only `sp.a`, `sp.b` and their temporary files (`NC-E-USAGE`), so `--out DIR/egress.bin` or `--out DIR/epochs.tsv` replaces that file by a rename. No test has either.

**F3. A malformed later line of `epochs.tsv` (PROOF-023).** The line and the refusal table speak of the first line only. `a_file_with_another_first_line_or_a_malformed_line…` also requires `CARD-E-EVIDENCE` for any malformed complete line.
(a) As tested. (b) Another error or code name. The test goes beyond the text; if (a) stands, the design's table needs the words.

**F4. `mutate --from absent --dir absent` (PROOF-528).** The test requires 64.
(a) One name is one directory. (b) A directory that does not exist cannot be resolved, so the missing base decides, 66 (`world-design.md` §5.4).

**F5. `--fresh` in a directory without a manifest and without results.** (a) Generates the stream and runs, as a plain `run`. (b) Refuses, since there is nothing to start over. No test has it; the first is what "then runs as usual" suggests.

## Recomputed or checked, and right
- The four known digests, with Python's `hashlib` from the formula of §4: version line of 29 bytes, each length as `u64` little-endian, order egress, DLQ, export. Swapped files, a missing DLQ or export, big-endian lengths and lengths in records all change at least one of them.
- The end-to-end digest: `a_finished_run…` hashes the files on disk, for `hostile-short` with dead letters present, and compares `export.bin` with an export made by the engine. `a_run_resumed_after_a_kill…` requires the same digest line and checks on the line `start` that the run did resume.
- Default directory names `4487ca82fbc8fe73` and `920d84489ce958f6` (mutation lines in table order: `drop_leg` before `corrupt_tick`); `SLICE_LINES` equals the text of `world-design.md` §6.1.
- Slot offsets in `state_lines` and `inputs.rs` against `rules-design.md` §4 and the id plan §2.4; the counts in `LINES` (posted 1650, held 320); dates 21184, 21198 and 21229; slot count 25.
- Exit codes and code names against both tables of §2 and engine §5.6. The refusal tests check the code name as well as the number, except for 64, where the ignored tests check the number and that nothing was left.
- `interrupted` is sound: stage 0 pulls nothing after a CHECKPOINT until the commit is done (runtime design §4), so epoch 4 is closed when the pull at `fourth + 10` starts.
- The FIFO tests: `short` has 1,358 records (174 KB), and the hand-made image is over 190 KB; both exceed a pipe's usual 64 KB, so the command does stay blocked. `savepoint::export` does write through `export.bin.tmp`.
- `lost-checkpoint`: 8 barriers, last epoch 9, exit 0 with the file's counts; exit 1 with the base's.
- Accepted readings 1, 2, 3, 5 and 6 agree with the tests. Reading 4 agrees except for B2.

## Independence and house rules
- No floating point, clock reading, `HashMap`, network or real name. Waiting is by polling with a time limit.
- Scratch directories lie under `target/` and their names do not collide. The shared fixture directories use `OnceLock`, so they need one process: `cargo test` is fine, a runner with one process per test is not.
- Four tests carry no `@spec`: names of files, linked stream, `run_cases`, hexadecimal text. They test helpers; no line of this lane covers them.
- `prlimit`, `mkfifo` and `sh` must be installed.

## Lines with ignored tests only
PROOF-002 to 008, 010 to 012, 018, 019, 028, 029, 032 to 035, 043, 045, 046, 051, 061 to 063, 420, 423, 425, 426, 429, 431, 432, 526, 527, 529 to 534, 536 to 541. All wait for sibling lanes (wire, world, oracle, ops, settle, run and other proof lanes, as each reason says).

## Where I looked hardest, and what I did not check
- Hardest: digest, `--fresh`, refusals with "nothing changed", `epochs.tsv`, and the hand-made images.
- Not checked: that the 47 ignored tests pass with a correct implementation; that `hostile-short` ends with exit 0; the grammar of `attack` and `measure` beyond §2; the tests of sibling lanes, except a look at `proof-kill`'s probe tests for N4 and N5.
