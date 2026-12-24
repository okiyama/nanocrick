Counts: 20 lines in scope (106, 115 to 117, 665, 965 to 979): **18 as written, 2 differ (106, 976), 0 not found**. **2 BLOCKING, 3 NON-BLOCKING, 1 FORK.** Shown: 3 (C1 on the function, C2 on the program, the cause of the flaky test). Suspected: the end-to-end path of C1, non-blocking item 2, and the six test gaps, whose mutants were not run.

# Inspection C of `fix-life` (`cc/m-fix-life`, 89d5985): code and tests

## BLOCKING

**C1. The lock on a lock file that was removed and made again counts as the lock on the new one** (106, 965).
`gym/card-year/src/proof/rundir/process.rs`, `take` and `lock_below`.
- `take` opens the file and waits. If the holder removes the file, makes a new one of the same name, locks that and lets go of the old one, the waiter gets the lock of the removed file. `lock_below` enters it under the path, and `found.retain(|path| !held.contains_key(path))` then skips the new file for good. It returns success while another process holds the file that is there, and `drive` removes the directory.
- **Shown** at the level of the function: `insp_c_a_lock_file_made_again_while_waiting_is_locked_too` (added to `rundir/process/tests.rs`), `cargo test -p nc-gym-card --lib -- insp_c`: `lock_below says Ok(1), and another holder has the file that is there`.
- **Not shown** end to end. By reading, it needs a kill run nested in `killed/` that waits for the same leftover life as the outer one, gets the lock first, makes its directory again, and is then killed while a life of its own runs. That is narrow: `command.lock` closes the plain case of two parents on one stream directory.
- `start_life` has the same gap between its `open` and its lock.
- Smallest fix: once the lock is had, compare device and inode of the open file with those of the path, and open again when they differ or the path is gone.

**C2. A typing mistake in `NC_CONFORMANCE_TIMEOUT_S` still removes the evidence** (976; the defect of B-087; item 11 of inspection A).
`determinism.rs:118` reads the variable inside the case; `attack_cmd.rs` `one_suite` then sees one failed case and discards `.before/`.
- **Shown** with the built program, in `insp/typo/` of the scratch copy, with older evidence in `attack-determinism/case/egress.bin`:
  `NC_CONFORMANCE_TIMEOUT_S=abc card-year attack determinism --scale fast --case runs-agree:short` gives `cases: 0 passed, 1 failed`, exit 1, and `egress.bin` is gone. No `card-year run` was started.
- `CARD_YEAR_WAIT_S=abc` is right: exit 64, evidence kept.
- By reading, `external`, `matrix`, the payment cases of `oracle` and `engine` read the variable at the same late point.
- Smallest fix: call `time_limit()` in `one_suite` before `scratch.prepare`, and end with 64.

## The extra question: `a_life_that_ended_before_its_kill…`

**It is the test.** `kill_life` sleeps for the delay it is given, kills, and reports how the child ended; that is its contract. The test gives 3 s and assumes that a new `sh` has started and ended by then. On a starved machine it has not, so the kill lands and the answer is `Killed`, which is true.
- **Shown** by a planted delay: with the script `sleep 4; exit 0` the same call gives `left: Killed, right: Finished` (`insp_c_a_child_slower_than_the_delay_is_reported_as_killed`). I had no log of the original failure, so that it failed in this way is an inference.
- The test before it, `a_kill_from_outside_ends_the_whole_process_group…`, depends on the same 3 s: `pid` must have been written by then.
- Smallest repair: split the body of `kill_life` into a function that takes the pause as a closure over the child's id, and let `kill_life` pass `sleep(delay)`. The test passes a pause that ends when `/proc/<id>/stat` shows `Z`. A longer delay only makes the failure rarer.

## The new tests: which wrong implementation each lets through

By reading. I planted the first three in the scratch copy, but no slot came free in ten minutes, so **none of them was run**; the sources are restored.

| Line | Wrong implementation that should pass |
|---|---|
| 106 | `let _ = lock_below(..)` in `drive`, which drops the locks before the directory is removed. The tests check that `lock_below` holds them, and that `drive` refuses, but not that `drive` holds them during the removal |
| 977 | `settle` that removes `.before/` in place, without `.rubbish/`: the defect of A's B2. The test builds the states by hand and never stops a command between the two steps |
| 970, 115 | A look that compares only sizes. The one moving life appends to a file; no test has a change of modification time or inode alone, or a file that goes away |
| 978 | A limit measured with a clock. No test separates the two |
| 966 | Locking just after the life was started. The tests look only once the life runs |
| 979 | See non-blocking item 3. The test with a real process covers `determinism` alone |

For 106 and 977 a test is worth having, since both guard evidence or a live directory: for 977, stop between the rename and the removal through the existing `DirOps` seam.

## NON-BLOCKING

1. `input()` (`process.rs`) turns a failed `try_clone` into `Stdio::null()` without a word. The process then runs without the suite's lock, against 979. Return the error.
2. `one_suite` relies on "An error ends a suite only before its first case". By reading, that is not so in `power` (`run` of a later variant after the wanted case ran) and `sim` (`load` and `cases::reference` for the stall streams after the fault cases): such an error discards the scratch of a case that ran. **Suspected**; I did not provoke it. Also, `matrix` with a changed ingress reports a failure with no case counted, so its new scratch is discarded.
3. The scan for 979 reads eight named files for certain phrases. A new suite file, or `.status()` or `.spawn()` without a `stdin`, passes it.

## FORK

- **976 against 977** when `.before/` is there at the start and the case is refused. 976: the scratch shall be "as it was before the command", so the half-made scratch of the killed replay. 977 and §2: the older evidence. The code took the second.

## The six findings of inspection A

| Finding | State |
|---|---|
| B1 (974) | Closed: reworded, and the writers' test has a `FAIL` row |
| B2 (977) | Closed in the code by `.rubbish/`; for its test see above |
| B3 (975) | Closed: `processes.lock` is inherited as standard input (979) |
| B4 (locks not held) | Closed for a kill run but for C1. A suite waits for the files one by one, which is enough once `processes.lock` is held |
| B5 (depth) | Closed: any depth, tested three levels down |
| B6 (`cargo test`) | Closed as a stated **False** row in §13.2 |

## Looked at and found sound, by reading

- **A life that ends itself wrongly.** Only with `CARD_YEAR_PARENT=stdin`, which only `start_life` sets. The write end is taken out of `Child`, so waiting does not close it. A stopped parent keeps the pipe open. A life started by hand is not affected.
- **Endless waits.** Every wait for a lock goes through `Waiting`, which counts down. It counts tries, so on a loaded machine 60 s take longer.
- **Signals.** `watch` signals only while the child has not been collected, so its group number cannot belong to another process.
- **Hangs.** A life that stands still is stopped after the quiet limit; one that keeps changing files is not, and §13.2 says so.

## Not checked

The full suite; `measure` as a process against a held results directory; file systems other than the local one; most older lines of the leaf.
