Lines in scope 45: 42 as written, 3 differ (PROOF-401, 413, 480), 0 not found. BLOCKING 4, NON-BLOCKING 9, FORK 4. Shown 8 (B1-B3, N1-N5; of N4 only that the children survive); by reading B4, N7, N8; suspected N6, N9.

# Part `matrix`: `attack matrix`, `attack determinism`, digest, runner and floors, at `1d54da5`

The 45 lines: PROOF-036, 037, 138-144, 165-173, 237-241, 265-268, 401, 410, 411, 413, 415, 416, 456-458, 478, 480, 481, 522-524, 741, 748, 749.

Copy: `~/projects/card-year-run/scratch/code-matrix`. My tests: `gym/card-year/tests/inspect-matrix.rs`. The plants are `inspector-plants.patch`, chosen at run time by the variable `CARD_PLANT`. The unplanted release build passes both suites at `fast` (69 and 5 cases, exit 0).

## Plants

| Plant | What noticed it |
|---|---|
| `mem-topology`: `run_in_memory` ignores partition, batch, ring and verification | **Nothing** (`--lib`, `proof-matrix`, `proof-check`, `proof-compare`, `run-assemble`) |
| `mem-verify`: `run_in_memory` drops `--verify-ownership` only | **Nothing** (`proof-matrix`, `proof-core`) |
| `run-late`: `card-year run` and lives through `start` validate the flags, then run the default topology | **Nothing** (`proof-matrix`, `proof-core`, `proof-kill`, `run-start`) |
| `process-partition`: the matrix starts its three processes all with `--partition 3` | **Nothing** (`proof-matrix`, `proof-core`) |
| `cmd-topology`: `run` drops the flags before it validates them | Three tests of refused options in `proof-core`; no test of a run that succeeds, and not the matrix |
| `build-partition`: `build_with` does not pass the partition on | Three unit tests in `src/run/assemble_tests.rs`; **the matrix suite passes** |
| `digest-dlq`: the digest leaves out the dead letters | The known-digest test, the golden test, the matrix suite |
| `golden-fallback`: a missing golden is replaced by the suite's own run | **Nothing** while the files are there. With `fixtures/hostile/digest` removed the planted suite passes 69 of 69 |
| `mid-epoch`: more than one stage reports another table and egress offset at the first barrier | **Nothing** (`proof-matrix`) |
| `floor-0`: floor of `processes-equal` is 0 | The suite fails: a floor of 0 without a table row is refused |
| `floor-1`: that floor is 1 and one process runs per stream | The suite's own test, by its literal count 9 |
| `cell-panic`: a cell panics | The suite's tests; see N3 |

"Nothing" is limited to the test binaries named; I did not run the whole package under each plant. One `--lib` test and one in `proof-measure` fail in my copy without a plant, because it is no git repository.

## BLOCKING

**B1. The matrix can pass having run one topology 60 times (PROOF-165, 166, 173; RULES-INV-027). Shown.**
`src/proof/memory.rs` `run_in_memory`, `src/proof/matrix.rs` `run_cells` and `as_process`, `src/proof/run_cmd.rs` `run_stream`.
A cell returns five hashes and nothing about how it ran. `cell-count` counts list entries. The unit test `every_cell_runs_once_under_its_own_topology...` hands a closure the topology and stops there. The thread, pull-length and ring tests in `src/run/assemble_tests.rs` are good, but cover only `build_with`. From the cell or the command line down to `build_with`, no test sees a valid topology arrive.
Command: `CARD_PLANT=mem-topology cargo test -p nc-gym-card --test proof-matrix` gives `47 passed; 0 failed`; `CARD_PLANT=run-late` with `proof-matrix`, `proof-core`, `proof-kill`, `run-start` gives 47, 120, 9 and 86 passed, 0 failed.
The code at this commit does pass the topology on, by reading. What is missing is anything that would notice if it stopped.
Smallest fix: have the run witness its topology (stages, batch size, ring capacity, verification, for example in `RunReport` from the engine's `Config`), assert it per cell as a further assertion with a floor, and have `run` expose it so that `as_process` can check it.

**B2. `--record --case ID` enters one case in `RESULTS.md` as a pass of the whole suite (PROOF-401; design §12.2). Shown.**
`src/proof/evidence.rs` `Row::of` and `Row::line` do not look at `single_case`; `src/proof/cli.rs` `attack` accepts the two flags together.
`card-year attack matrix --scale fast --case dense:2,1/b1/r1/v1 --record` exits 0 and writes
``| 2026-12-24 | 3c00c68dd6a6+ | release | `card-year attack matrix --scale fast` | - | - | 1 | 1 | 0 | pass |``.
The command in the row is not the one that ran, and no floor applied. Only the counts 1 and 1 hint at it.
Smallest fix: refuse the pair with 64, or write `--case ID` into the command column.
Also, the table has a tenth column `Result` that §12.2 does not list.

**B3. `--write-golden` can leave half-rewritten goldens, with exit 74 (PROOF-480). Shown.**
`src/proof/matrix.rs` `write_agreed`, `src/proof/fixtures.rs` `write_golden_files`: ten plain `std::fs::write` calls in place, without temporary file, rename or sync.
Test `a_write_that_fails_halfway_leaves_every_golden_as_it_was_and_exits_1`: the third file of `hostile` cannot be written. Output: `exit 74, golden is the old one: false, hostile/ingress.sha256 begins 0202`. The line requires exit 1 and unchanged goldens.
Smallest fix: write all ten files beside the old ones and sync them, rename only then, and map the failure to exit 1. Ten renames are not atomic together; one file per stream, or a directory swap, would be closer.

**B4. `determinism` runs its cases one after another (PROOF-413). By reading.**
`src/proof/determinism.rs`, the loop `for id in &ids`. The line exempts only `external`. The authors know: `tests/proof-evidence/tiers.rs` has the test ignored, "waits for lane proof-matrix". It costs time, not truth.
Smallest fix: `pool::run_cases`.

## NON-BLOCKING

- **N1. Tables at every barrier are not compared. Shown (`mid-epoch`).** The suite test cites RULES-INV-027, "byte-identical tables at every barrier", and is the only test that cites it. `outputs_of` uses egress, dead letters and the last export. `MemoryRun.epochs` already holds each barrier's `state_root` and offsets and is dropped. Compare the epoch lines too, or remove the citation.
- **N2. No test runs the suite with a missing golden. Shown (`golden-fallback`).** The present code is right: with `hostile/digest` removed it exits 1 with 23 failed cases. A later fallback would go unseen.
- **N3. A panic in one case ends the whole `attack`. Shown (`cell-panic`).** `pool.rs` resumes the panic. `attack matrix determinism` exited 101, printed no report and did not run `determinism`. It is no false pass, but design §1.3 says one bad case does not hide the others. Turn the panic into a failed case.
- **N4. Children outlive a killed `attack`. Survival shown, damage suspected.** `run_limited` gives each child its own process group. After `kill -9` of `attack matrix` its three `card-year run` children went on and wrote `export.bin` and `digest.txt` in `target/tmp/attack-matrix/` after the suite lock was free. A new `attack` started at once could share those paths. Ctrl-C should do the same.
- **N5. A test of the gate is flaky. Shown.** `checks::a_suite_whose_lock_is_held_is_not_run_and_its_scratch_directory_is_left_alone` failed in 2 of my `proof-core` runs under load: exit 2 where 0 is required, "is locked". The likely cause: the helper `hold` in `tests/proof-core/support.rs` only closes the file, and a process that another test thread is starting still holds a copy. `CommandLock::drop` unlocks explicitly for that reason. Do the same in the test.
- **N6. A cell in memory has no time limit. Suspected.** A deadlocked ring would hang the gate for ever. Processes have a limit. Not shown: I planted no deadlock.
- **N7. At `fast`, verification never compares the third operator with the other two. By reading.** With more than one stage the engine's `check_slot` leaves out bytes owned by other stages (`crates/nanocrick-core/src/pipeline/exec.rs`, `Core::new`). `fast` verifies only `2,1` and `1,1,1`, as PROOF-166 says. One verified cell with the partition `3` would close it. `release` has it, and a debug build panics on such an access by design §7.
- **N8. `determinism` repeats only the default topology, one stage. By reading.** So no threaded run is ever repeated with equal settings there. It also compares the digest each process prints about itself, and never the sink files. Both are within PROOF-239. `matrix` does hash the files of its processes itself.
- **N9. `--write-golden` takes no lock. Suspected.** It empties `target/tmp/write-golden-<name>` without one, so two at once can disturb each other. `candidate` also does not apply `wrong_cell_count`. Not shown: the command runs at `release`, which my dispatch forbids.

## FORK

- **F1, PROOF-480 against 419.** A cell or the oracle ends with an error during `--write-golden`: exit 1 ("does not write the goldens") or the error's own code? The code takes the error's code.
- **F2, PROOF-457.** Does `release` run "every case" of `fast`? The four default cells (`3/b-/r-/v0` and so on) are not in the full matrix by id. They are only if 4096 and 1024 stay the engine's defaults. The code takes the second reading, so a `--case` id from `fast` is refused at `release`.
- **F3, PROOF-117.** Is a `card-year run` that `matrix` or `determinism` starts at `fast` a "life" with 60 seconds? The code takes no, and allows 900 seconds or `NC_CONFORMANCE_TIMEOUT_S`.
- **F4, PROOF-458.** The floor is "the number of cases the suite ran". `cell-count` and `ingress-equal` have the number of streams instead.

## Answers to the dispatch

1. **Pass.** `golden` and `hostile` are held to committed hashes in all 23 cases each. The suite hashes whole sink and export contents itself; for processes it reads the files and takes only the digest from the output. Each process has its own emptied directory. `dense` is compared only with another run of the same code, as PROOF-169 says; an error common to all topologies there is left to `attack oracle`.
2. **Topologies.** See B1. Ownership verification compares the slot and record bytes an operator does not own around each call, and rejects writes before a REJECT. It is seen to fire in `ownership_is_verified_when_asked_for_and_only_then`, with stand-in operators and a record byte only.
3. **Digest.** As written. Lengths precede each part, so a record moved between files or an empty sink changes the hashed text. The export is that of the newest valid committed image, not of memory. `run` without a valid image has no digest. In memory a missing image gives an empty export, which over `dense` would compare equal between cells; the process cases, which need exit 0 and `export.bin`, would fail.
4. **Determinism.** Separate processes, one after the other, in separate directories; the ingress is one file under two hard links. Inputs hunted: `SystemTime` only in `measure.rs`, for the date in `RESULTS.md`; `Instant` in engine phase timing (off unless enabled) and in `run_limited`; `cadence.rs` is not used by the pipeline; thread handles in the ring only for waking; `available_parallelism` sets hashing threads, whose result does not depend on their number; the process id only in the probe's kill and the engine's `fault-inject` feature; hash maps in the simulator are looked up by key where I read them. I found none that reaches an output byte.
5. **Runner.** A child killed by a signal, one that exits 0 having done nothing, and one that prints only a digest fail both suites (my second test, passes). An empty case list fails, since some case must pass. An unknown `--case` exits 64. `--case` drops the floors and keeps every other check. After a failed suite the rest run and the exit code is 1, or that of the first suite error. Two `attack determinism` at once: the first exits 0, the second 2.

## Where I looked, and what I did not check

Hardest at: the way of the topology from flag to builder, what a cell compares, floors, exit codes, evidence rows. Not checked: `release` and `long` scales, a real `--write-golden`, the other suites' own floors, the ring's memory ordering, power loss while goldens are written, and annotations beyond whether each id in scope is cited (141, 143 and 411 are cited in tests only).
