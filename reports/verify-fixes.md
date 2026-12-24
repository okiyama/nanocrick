# Verification of the answers to the inspections, at `6b6158d`

By a zero-context verifier, 03:47 to 04:22 CST. In scope: 33 findings, of which 6 BLOCKING. **Closed 28** (all 6 BLOCKING), **not closed 2** (matrix N2, matrix N8), **read only 3**, not reached 0. Findings that describe no check that could pass wrongly are listed apart, below the table.

Plants went into my copy `~/projects/card-year-run/scratch/verify-fixes`, one after another, each put back and compared before the next. The copy equals the commit again and its `target` is deleted. Paths are below `gym/card-year/`; `T` is `cargo test -p nc-gym-card`, `K` is `card-year` from the same debug build. Unplanted, `T --test proof-matrix` passes; I ran no other test file unplanted in full.

## Findings

| Finding | Plant | Command | Decisive line | Verdict |
|---|---|---|---|---|
| matrix **B1** | `src/proof/memory.rs`, `run_in_memory`: default topology | `T --test proof-matrix -- the_matrix_passes a_run_in_memory the_command_run_prints` | `FAILED golden:2,1/b1/r1/v0: asked for: topology partition 2,1 …; ran with: the engine's default topology`; 84 of 96 cases fail | **closed** |
| | same place: only `verify_ownership: false` | same file | 36 cases fail: `asked … verification on; ran with … off` | |
| | `src/proof/run_cmd.rs`, `run_stream`: `start` gets the default topology | same file | 12 process cases fail, and `the_command_run_prints_the_topology_it_was_given_…` | |
| | `src/proof/matrix.rs`, `as_process`: always `--partition 3` | same file | 8 cases fail: `asked … partition 2,1 …; ran with … partition 3` | |
| matrix **B2** | `src/proof/cli.rs`: refusal of `--record` with `--case` switched off | `T --test proof-core -- an_attack_on_one_case` | `an_attack_on_one_case_is_not_recorded` FAILED | **closed** |
| | none | `K attack matrix --scale fast --case dense:2,1/b1/r1/v1 --record` | `card-year: attack: --record enters a whole suite, so it excludes --case`, exit **64** | |
| matrix **B3** | `src/proof/fixtures.rs`, `replace_together`: plain writes in place | `T --test proof-matrix -- goldens_` | `goldens_that_cannot_all_be_written_…_exits_1` FAILED: `golden/ingress.sha256`, left `0101…`, right `7777…` | **closed** |
| | `matrix.rs`, `write_agreed`: return the error itself | same test | FAILED: `ProofError { exit: 74 …` | |
| | `fixtures.rs`: no putting back after a failed rename | `T --lib proof::fixtures` | `whichever_rename_fails_every_file_is_as_it_was_…` FAILED | |
| matrix **B4** | `src/proof/determinism.rs`: `ids.iter().map` for `pool::run_cases` | `T --test proof-evidence -- every_suite_of_the_fast_tier` | FAILED: left `["determinism"]`, right `[]` | **closed**; see S3 |
| matrix N1 | `memory.rs`: more than one stage reports another root and egress offset at the first barrier | `T --test proof-matrix -- the_matrix_passes` | `epochs-equal: evaluated in 96 cases, floor 96, failed in 76` | **closed** |
| matrix N2 | `matrix.rs`, `prepare`: `Golden::read(name).unwrap_or(separate.outputs)` | `T --test proof-matrix` (whole file) | `83 passed; 0 failed` | **not closed** |
| | same, with `fixtures/hostile/digest` moved away | `K attack matrix --scale fast --case hostile:3/b-/r-/v0` | `suite matrix, scale fast: passed`, exit 0. Without the plant: FAILED, exit 1 | |
| matrix N3 | `matrix.rs`, `as_process` panics for `2,1` | `K attack matrix determinism --scale fast` | `cases: 92 passed, 4 failed`; `suite determinism … passed`; exit 1 | **closed**, but for a panic outside the cases; see S1, S2 |
| | `run_cells` without `guarded` | `T --lib proof::matrix` | `a_cell_that_panics_is_a_failed_case_…` FAILED | |
| matrix N7 | `matrix.rs`, `cells`: the verified cell of partition `3` left out | `T --test proof-matrix -- the_fast_matrix the_matrix_passes` | both FAILED; `cell-count … failed in 4` | **closed** |
| matrix N8 | `run_cmd.rs`, `write_results`: with more than one stage the printed digest depends on the process id | `K attack determinism --scale fast` | `passed`, `cases: 6 passed, 0 failed`, exit 0. (`K attack matrix --scale fast` fails 8 cases) | **not closed** |
| barriers2 **B1** | `crates/nanocrick-core/src/pipeline/io.rs`, `FileSink::sync` without `sync_data` | `T --test sync-calls` | FAILED: `egress.bin` and `dlq.bin` are missing from the list of syncs | **closed** |
| | `savepoint.rs`, `FsStorage::sync_data` does nothing | same | FAILED: `sp.a.tmp`, `sp.b.tmp`, `sp.a`, `sp.b` are missing | |
| barriers2 N1 | `savepoint.rs`: two invalid images are a fresh start; no leaf check; no leaf and no root check | `K attack sim --scale fast` | FAILED with 14, 4 and 10 failed cases, exit 1 | **closed**: the answer is that `sim` is the attack (proof-design §5.6), and `sim` does fail |
| barriers2 N2 | `src/proof/barriers.rs`, `cuts`: `.step_by(16)` | `K attack barriers --scale fast` | FAILED, exit 1: `the tear of commit call 9 after 8 bytes was never made`; unit tests fail too | **closed** |
| barriers2 N3 | `barriers.rs`, `with_dead_letters`: the second such epoch | `T --lib proof::barriers`; `T --test proof-barriers` | `at_every_scale_one_epoch_with_dead_letters_…` and `the_suite_barriers_passes_…` FAILED. The suite itself says `passed`, as the finding said | **closed** by tests |
| engine **B1** | `src/proof/external.rs`, `run_all`: stop after a failed run | `T --test proof-evidence -- external` | 4 tests FAILED, among them `a_run_that_an_error_ended_is_a_failed_case_…` | **closed** |
| | `external.rs`, `drive`: the error is dropped | same | `a_run_whose_evidence_cannot_be_read_after_its_third_kill_…` FAILED | |
| | `src/proof/mutants.rs`, `try_mutant`: an error ends the trials | `T --test proof-evidence -- mutants` | `an_error_or_a_panic_on_one_mutant_makes_it_broken_and_the_next_one_is_tried` FAILED | |
| engine N1 | `mutants.rs`, `report`: `Broken` counts as killed; `KilledElsewhere` counts as killed; the silent test is ignored | same, three runs | each time `attack_mutants_fails_on_a_broken_a_killed_elsewhere_and_a_not_silent_mutant` FAILED | **closed** |
| engine N2 | none possible at will: it needs Git to miss an edit of equal size | – | B-062 and §13.2 say that `revision` can still miss it; only the test no longer meets it | **read only**; open by the authors' own words |
| engine N3 | `external.rs`: invalid images are `Nothing` | `T --test proof-evidence -- external` | `two_damaged_images_on_disk_are_told_from_no_image` FAILED | **closed** |
| | the exit status of the last life ignored | same | `a_last_life_that_exits_1_did_not_finish_…` FAILED | |
| engine N5 | `engine_attacks/judge.rs`: PROOF-339 shows B-004 | `T --test proof-attacks -- breaks entry halves reproduce` | the test of the table and the test of the citations FAILED | **closed** |
| | `BREAKS.md`: `--case no-such-case` | `T --test proof-attacks -- every_case_and_every_entry` | FAILED: ``B-002: `attack engine` has no case no-such-case`` | |
| engine N6 | `judge.rs`, `halves`: always `shows` | `T --test proof-attacks -- the_halves` | FAILED: `n1 raw: FAILED, 1 of 2 checks held, shows B-002` | **closed** |
| engine N7 | `src/proof/evidence.rs`, `surviving_mutants`: asterisks not trimmed | `T --test proof-evidence -- bold surviv` | 2 tests FAILED | **closed** |
| engine N8 | `external.rs`, `judge_disk`: the header is checked after the first kill only | `T --test proof-evidence -- external` | `each_assertion_of_a_right_run_is_evaluated_in_exactly_the_cases_…` FAILED, 1 for 8 | **closed** by a test. The floors are still 4, 4 and 1, so the suite alone would not notice |
| engine N10 | `mutants.rs`, `in_a_repository`: always true | `T --test proof-evidence -- mutants` | `attack_mutants_outside_a_git_repository_says_so_…` FAILED | **closed** |
| pay-suites N1 | `src/proof/kills.rs`, `uncredited_plans`: batch 4096, ring 1024 | `K attack kills --scale fast --case P2-uncredited` | FAILED, exit 1: `the aimed kill landed before the next record: phase After, epoch 25, call on_tick`; a unit test fails too | **closed** |
| pay-suites N2 | `kills.rs`, `run_all`: `run_cases` for `run_in_turn` | `T --lib proof::kills` | `a_case_over_year_runs_when_every_other_has_ended_…` FAILED | **closed** |
| pay-suites N3 | `compare/payments.rs`, `pipeline`: no table is kept | `K attack oracle --scale fast --case` with `golden-versions`, `P0-versions`, `P1-and-P2` | each FAILED, exit 1: `required the tables of 32 barriers, found 0` (61 for the others) | **closed** |
| | an unreadable image is passed over | `T --test proof-compare -- an_image_that_is_missing` | FAILED | |
| pay-suites N4 | `payments.rs`, `stopped`: `--fresh` | `K attack oracle --scale fast --case P2` | FAILED, exit 1: `was to begin at epoch 25 … Some((25, 609)), and began at Some((0, 0))` | **closed** |
| pay-suites N6 | `src/proof/scale.rs`: the first floor of `kills` at `fast` back to 72 | `T --test proof-kill -- the_suite_kills_passes` | FAILED: `floor 72, half of the evaluated 80` | **closed** at `fast`. `release` and `long` are held by no test I ran |
| pay-suites N7 | `savepoint.rs`: a restart zeroes LEDGER bytes 32..38 of slot 3 | `T --test proof-kill -- a_run_killed_right_after` | FAILED on the digest, the `epoch` lines and the oracle | **closed** as to the defect; there is still no mutant, see Q1 |
| settle N1 | `src/settle/settlement.rs`: the last approval of a block is listed and not visited | `T --test settle` | 3 tests FAILED; two by the new check: `approval slot 17 is still due after the visits of the TICK` | **closed** |
| settle N2 | `settlement.rs`: a use of `cfg!(debug_assertions)` | `T --test settle -- the_handler_asserts` | FAILED at `settle.rs:1325`, left 1, right 0 | **closed** |
| | `src/run/assemble/addressed.rs`, `take`: a `Box::new` | `T --test settle -- the_source_of_the_handler` | FAILED: ``the source names `Box` `` | |
| settle N3 | `addressed.rs`, `pull`: a leg with a wrong CRC is not noted | `T --test settle -- index` | `a_step_visits_the_windows_and_the_addressed_approvals_…` FAILED | **closed** |
| settle N4 | none for the fragments | own count over `mutants.txt` | 52 mutants, every fragment occurs exactly once in its file | **read only** |
| | `settlement.rs`: an ignored TICK forgets the queue | `T --test settle` | `slots_noted_before_ignored_ticks_wait_for_the_next_effective_one` FAILED | the defect is caught; no mutant, see Q1 |
| settle N5 | none | – | TICK-005 and 007 have the narrower wording, and the test over wild streams is tagged with both | **read only** |

Outside the scope of the brief, looked at by reading only: matrix N4 (children outlive a killed `attack`), N6 (a cell in memory has no time limit), N9 (`--write-golden` takes no lock) and engine N4 (time limit of a mutant) are unchanged as far as I could see. Matrix N5 is answered (`Held` unlocks on drop), as is engine N9 (no run time in `BREAKS.md`). Barriers2 N4 is answered: the line now reads `found every case passed and a requirement on the whole suite not met`. Pay-suites N5 (a row of §13.2) is corrected. Settle N6 I did not look at.

## Not closed

**matrix N2.** The present code is right: a missing golden fails the case with exit 1. But if `prepare` fell back to the suite's own run, all 83 tests of `proof-matrix` would still pass, and with the file gone the case passes with exit 0. `BREAKS.md` has no entry for it. Smallest change: a test that gives `prepare` a fixtures directory without `hostile/digest` and requires every case of `hostile` to fail. For that the directory has to be an argument.

**matrix N8.** `determinism` still starts every run with the default topology, so a run of several stages that differs from process to process passes it. `matrix` catches the plant I made, because it compares the digest a process prints with the golden or the separate run. The line PROOF-239 does not ask for more, and §13.2 does not mention the gap as far as I read it. Smallest change: one more case, `runs-agree` over `hostile-short` with `--partition 1,1,1`; or a sentence in §13.2.

## Weak places in the answers

- **S1. A panic while a stream is prepared still ends the command.** Shown: a panic in `matrix.rs`, `prepare`, gives exit 101, no report, and `determinism` is not run. B-061 says so ("mitigated"). An *error* at the same place fails the cases of the stream, so the two differ. See Q2.
- **S2. Four guards against panics have no test that I found.** Shown by removing `guarded`: for the processes of `matrix` and for `determinism`, all 83 tests of `proof-matrix` pass; for `engine` (`engine_attacks.rs:48`) and `invariants` (`check.rs:739`), `--lib proof::`, all of `proof-attacks` and all of `proof-check` show no failure that belongs to them. The guards of the matrix cells, `kills`, `barriers`, `oracle`, its payment cases, `external` and `mutants` each have a test; for `external` and `mutants` I did not remove the guard itself. The engine and invariants guards were removed together with four others.
- **S3. The test for B4 reads the source text and can pass wrongly.** Shown: with the sequential loop back and an unrelated line `pool::run_cases(vec![()], |()| ());` in `determinism.rs`, it passes. It looks for one line with `run_cases(` anywhere in the module.
- **S4. The topology witness is noted beside the builder call and not read from the engine.** Shown: with `builder.partition(sizes)` removed from `run/assemble.rs` and the note kept, the matrix suite passes. Three tests of `run::assemble` fail, so the repository is guarded and the suite alone is not. PROOF-810 asks for exactly this place.

## Questions

- **Q1 (pay-suites N7, settle N4).** Is a finding "no mutant for this defect" answered by the row in §13.2 that admits it? Both defects are caught by a named test today. If the list is meant to hold them, both entries are still missing.
- **Q2 (PROOF-821).** "If a case of any suite panics": does the preparation of a stream belong to its cases? The comment in `matrix.rs` says so for errors ("What the cases of a stream share belongs to each of them"). Then S1 breaks the line. If not, the line holds.

## An accident of mine outside my copy

The session's scratch directory is shared. I kept my plant script there as `plant.py`; at 03:50 another verifier wrote their own `plant.py` over it, and at 03:55 and 03:56 my queue started theirs, twice. It works on `scratch/verify-power`. Each time it copied `crates/nanocrick-core/src/pipeline/exec.rs` there over `exec.rs.orig` and then stopped at its first assertion, because the text it looks for was not in `exec.rs`. That suggests the file was already planted, so **`exec.rs.orig` in `verify-power` may now hold the planted source and not the original**. Whoever restores from it should take the file from the commit instead. From the script, nothing else there was written. I did not open that directory, as the brief forbids it. My own first write of `plant.py` may also have replaced an older file of that name. I moved my files to a directory of their own at once.

One slip in my own plants: the first run of settle N2 failed because of my `.orig` file in `src/settle/`. The result in the table is from a second run with the saved copy elsewhere.
