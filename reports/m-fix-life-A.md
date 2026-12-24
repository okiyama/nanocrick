# Inspection A of `fix-life` (`cc/m-fix-life`, 543f442)

Counts: 18 lines read (13 new, 5 reworded). **6 blocking, 13 non-blocking, 3 forks.** On paper only; source read to judge feasibility, nothing run.

The core of the B-073 repair is sound for lives of `kills` and `barriers`: the inherited lock is possible in safe Rust and lasts as long as the life. The holes are in the other suites, the results-file line, and the set-aside.

## BLOCKING

**B1. 974 cannot be satisfied, and does not protect failed rows.** "the file shall afterwards hold the row or the section of each one that exited 0."
- Two `measure --results F` over the same world write the same section. Both exit 0 and only the later section can remain.
- An `attack --record` whose suite failed exits 1. Its `FAIL:` row may be lost and 974 still holds. That is the row that matters most, and B-087 is about it.
- Fix: "the file shall hold every row that `attack --record` reported as written, whatever the suite's result, and for each world the section of the `measure` that wrote last". Tests need a FAIL row beside another writer.

**B2. 977 against the design's own clean-up: evidence can be lost and damaged.** §2: "in every other case the old one is removed when the suite has ended", and a `.before/` found at the start "holds the older evidence, so a command with `--case` keeps it and removes the unfinished scratch".
- An accepted replay ends and is killed while it removes `.before/`. What is left is a half-removed `.before/` and a complete scratch, possibly of a failed replay.
- The next `--case` deletes the complete scratch, and on a refusal restores the half-removed directory. 977 ("shall hold what it held before the killed command") is then false, and both sets of evidence are damaged.
- A test that kills the replay in mid-suite passes.
- Fix: rename `.before/` to a third name first (one atomic step), then remove that; a directory of the third name is always rubbish. Require a test that stops between the two steps.

**B3. 975 sees only processes that hold a lock file; some suites start processes that hold none.** §13.2 says of what the other suites start: "The next command of the suite waits for it, at most 60 seconds". That is false for:
- `card-year life --raw` in `attack engine`: it does not call `start`, so it takes neither `lock` nor `command.lock`; `life.lock` exists only for `kills` and `barriers`; it does not end with its parent;
- the `cargo` processes of `mutants`, which work in `copy/`;
- any process of `external`, `matrix`, `sim`, `determinism` or `oracle` between its start and its first lock. This is the window that §5.1 itself calls "not enough" for lives.
- Consequence: `attack` empties a directory in which a process works, the defect B-073 names, and tests from 975 pass.
- Fix: either let every process a suite starts inherit a lock (one per suite, held as `life.lock` is), or narrow §2 and the claims row and name these three cases as **False**.

**B4. 975 and §2 check the locks but do not hold them.** §2: "waits until no lock file of a run directory in it is held". 106 holds all locks until the removal; 975 does not say so.
- Checking the files one after another passes on this input: an orphaned `card-year run --kill-seed` (started by `determinism`) is between two lives. `killed/life.lock` is seen free, the next life takes it, the checker waits for the outer `command.lock`, the orphan is then killed, and the checker goes on while that life still ends.
- A directory made after the listing is not seen at all.
- Fix: as in 106, take and hold every lock until the directory is emptied or renamed; list again once all are held, and repeat if the list grew.

**B5. "The run directories in it" has no depth and no definition** (106, 965, 975).
- §5.1 can be read as `reference/` and `killed/` only, or as every directory at any depth. The input that separates them is a user's kill run started in `killed/` whose parent was killed: its life holds `killed/kill-7-25/killed/life.lock` and nothing above it is locked. The first reading deletes under a live process.
- For 975 the depth matters in ordinary use, since kill runs lie several levels down in the scratch.
- Fix: "every file named `life.lock`, `lock` or `command.lock` at any depth below that directory".

**B6. The same defect stays open when a suite runs under `cargo test`.** §1.2 and §15: tests call the suite functions directly, with scratch under `CARGO_TARGET_TMPDIR`. 975 to 977 bind only `card-year attack`.
- A killed `cargo test` leaves processes; the next one removes the scratch (the tests' own helper, and `CardYear::new` in `barriers`) without looking at a lock. Lives end soon after; the `card-year run` processes of `matrix`, `sim`, `external` and `determinism` do not.
- Only the kill directory itself is covered there, and only if 106 is built into the kill-run function rather than the command.
- Fix: put the wait into one function that the tests' scratch helper also uses, with a line; or state the case in §13.2 as **False**.

## NON-BLOCKING

1. **Who may unlock `life.lock` (966).** An explicit unlock through any copy of the handle frees it for the life too. The existing `rundir::lock_file` returns a guard whose `Drop` calls `unlock()`. If the parent keeps that guard and passes on a clone, a parent that panics or returns an error unlocks under a running life; a `SIGKILL` test does not show it. Say: the parent never unlocks before it has waited for the life. Test an ordinary exit as well.
2. **`life.lock` held when the next life is due.** Suites start processes from many threads. Between fork and exec a sibling holds a copy of every handle, so an immediate retake can find the lock held although the life is gone: a rare, false failure. Say that the parent unlocks explicitly after waiting for the life, or retries. No line states what happens when the lock cannot be had.
3. **967 has no time bound.** A life that looks every ten minutes satisfies it. Tie it to 965: gone well within the 60 seconds.
4. **969 hides a missing lock.** The orphan ends itself so fast that 969 passes with no `life.lock` at all. 966 needs its own test with a child that takes no lock and ignores its input. 969 is also absolute where 965 allows a refusal; add "and the life has ended within the wait".
5. **Standard input.** `Child::wait` and `wait_with_output` close the child's stdin before they wait, so the life would kill itself at once. `try_wait` does not. It fails loudly; worth a sentence in §5.1.
6. **115 lacks the method.** "Looks once a second" and "counted in looks, so no clock is read" have no line. With a monotonic clock instead, a virtual machine whose clock jumps on resume can stop a sound life in a silent stretch.
7. **"60 seconds" is per file or in all?** §5.1 and §2 say in all; 965 and 975 do not.
8. **Speed still decides in one case.** §5.1 "never for being slow" and §15 "No verdict on a life … depends on speed" contradict §5.5, where a loaded machine's hashing "could look like a hang". 970 is exact. Say: slowness matters only if one silent stretch exceeds the quiet limit; add it to the row "A slow machine never fails a suite", which exempts lives.
9. **A stopped life also ends by signal 9.** With its evidence already written it looks like a landed kill. 115 says "report a failure"; add "and count no kill as landed".
10. **Design without a line:** the older scratch is removed after an accepted replay; a command without `--case` removes both; `.before/` is gone after a refusal; a scratch that did not exist before stays absent (976 covers content only).
11. **Replays that could not run.** `attack mutants --case X` without Git or `cargo` exits 2, runs nothing, and by §2 deletes the older evidence. "A refused command changes nothing" is kept for exit 64 only. Similarly, a malformed `NC_CONFORMANCE_TIMEOUT_S` is noticed only after the scratch has been emptied.
12. **973 after hours of work.** A `measure` or `attack --record` that waits 60 seconds in vain ends with 75. Require that the report or section is still printed. A file name without a directory part must lock `.`.
13. **The 60-second waits** of 965, 973 and 975 need a wait the tests can set, or the fast tier grows by minutes.

## FORKS

- **F1 (965, 106):** depth of the search. Input: an orphan in a kill run nested in `killed/`. Two levels: removed under it. Any depth: 75. (B5)
- **F2 (976, §2):** "If the suite refuses the request (exit 64)": any exit 64 of the suite, or only an unknown case id? Input: a usage error raised after the case has begun. First reading: the new evidence is deleted and the old restored. Second: the reverse.
- **F3 (967):** "the process that started a life of a kill run" within a suite: the kill run is a function there, so the starter is the `attack` process. Input: the kill run returns an error while the life runs and `attack` goes on. By process, the life may run on; by pipe, it ends as soon as the handle is dropped.

## The races asked about

| Race | Result |
|---|---|
| Lock inherited in safe Rust | Yes. `File::try_lock` is `flock`, bound to the open file; `Stdio::from(File)` duplicates it to descriptor 1, which survives exec. The kernel frees it after the last thread has closed its files, so no write follows. Lives print nothing to stdout today. Condition: item 1 |
| Start of a life until it holds a lock | Closed for `kills` and `barriers`; open elsewhere (B3) |
| Parent killed between making the directory and the first life | Safe. No process, no lock held; the next run removes it |
| Two new parents at once | Safe for the command: the outer `command.lock` refuses the second at once (020). Suites: 749. Under `cargo test`: B6 |
| Life ends itself inside a commit | Same as any kill. Not mistaken for the planned one: only the parent judges, and it is gone. If the evidence was already synced, the planned kill had taken effect. Exception while the parent lives: item 5, which fails loudly |
| Life of `external` | Not covered; its stdin is empty from the start, so 968 is needed and right. It is seen through `command.lock` and `lock` once taken (B3) |
| Directory from the older program | `lock` is there once `start` has it, and is waited for. A life of the old program killed off from its parent before that is not seen: a window of moments, once |
| 300 s, sleep and clock steps | Counting looks is right: sleep stops the looks, and a wall-clock step in either direction only changes a modification time, which counts as progress. A clock that runs fast shortens the limit by about its error. Needs a line (item 6) |
| Setting scratch aside | Can lose evidence: B2 and item 11. Rename and restore themselves are atomic and safe at every other point I tried |

## Other checks

- **Ids and form:** 965 to 977 unique, in range, house form. No measured number in a line; 60, 300, 900 and 3,600 s are parameters.
- **Fresh-author test:** no narration of change found in the delta.
- **Older lines:** no contradiction with 017, 018, 020, 113, 114, 369, 451, 748 or 749. 573 takes in `life.lock` through §2.1; its test needs the new name.
- **Not checked:** `flock` on network or Windows-mounted file systems; the rest of the leaf's older lines; behaviour by running anything. The VM clock jump in item 6 is reasoned, not observed.
