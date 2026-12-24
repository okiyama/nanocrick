# Inspection A: engine proposal `sinks` (`cc/m-prop-sinks`, `88b46ef`)

**Counts.** 4 requirement lines (NC-CORE-RT-110 to 113), 1 decision document, 2 designs changed. **5 blocking, 9 non-blocking, 4 forks.** No cargo and no test was run. Marked "tried" where a system call was tried by hand; everything else is from reading.

The option taken (B: directory `fsync` in the first `sync`) is placed right and closes the hole for a file created in a directory that is itself durable. The blocking findings are about wording and test design; none asks for another option.

## Answers to A to F

**A. The claim is true.** `FileSink::file` creates with `create(true)` (`pipeline/io.rs:123`); `sync` is `sync_data` alone (`io.rs:146-149`); nothing in `io.rs` opens a directory. The only directory sync of a run is `savepoint.rs:961`, on the savepoint's parent, in creation commits only.
Shortest sequence, savepoint in `/s`, egress in `/o`, both directories durable:
1. Fresh start: `prepare_sinks` calls `truncate(0)`, which creates `/o/egress.bin` (`restore.rs:63`). One record is emitted.
2. CHECKPOINT 1: `fdatasync` of egress and DLQ (`exec.rs:467`), then `/s/sp.a.tmp` written, synced, renamed, `/s` synced (`savepoint.rs:956-961`). The header counts 1 egress record. `/o` was never synced.
3. Power cut. POSIX and `fsync(2)` allow the entry `egress.bin` in `/o` to be gone.
4. Restart: the file is absent or created empty, `len_records` is 0, 0 < 1, `NC-E-SINK-SHORT`, exit 65 (`restore.rs:57-61`). Every restart repeats it. No wrong output.

With count 0 nothing is noticed and nothing is lost. With sinks beside the savepoint, the hole on the first commit is the window between the rename (`:959`) and the directory sync (`:961`). In-place commits never sync a directory, so a sink file created again by a restore over two existing images is not covered even there. That a given file system loses the entry was not shown: BREAKS B-010 says its evidence is a model, and so is this.

**B. Sufficient, with the exceptions of B1, B2 and B4.** The directory must be synced before the image's name or header can be durable: before the `rename` of a creation commit, before the header write of an in-place commit. The first `sync` returns before `Store::commit` starts (`exec.rs:502`, `:514`), so both hold.
- File that existed before: synced too, with a sound reason given.
- Link as last component: the target's directory is synced; the link's own entry is not (B4).
- Directory without read permission: a run that works today fails (B1).
- No parent component: "the directory that holds the opened file" covers it (current directory), subject to B2.
- `truncate` on restore: no sync is needed. If the cut is lost the file is longer than the count and the next restore cuts again; the next `fdatasync` covers the size. A file created by `truncate` is covered by the first `sync` of that process.

**C. Mostly honest.** "The bytes before the offset are not read" is true (`prepare_sinks` compares lengths). The cost is stated (one read of both outputs from the first byte, growing with the run) and D is given a reason ("a choice of product, not a repair"). The design's table overstates it: N2. The host's route (a `Sink` whose `truncate(n)` errs) is true: `exec.rs:700` runs before any record is processed.

**D. Partly.** "Consequences" names every caller and says no output byte changes for a run that succeeds. No requirement line says so; the existing golden and matrix tests hold it. It does not say there that some runs which succeed today will fail (N3). The conformance trace check looks for an `fsync` after the rename (`strace.rs:139-140`), so earlier directory syncs neither break nor satisfy it.

**E.** Table below. The interception can fail for the right reason for order, file and count; as specified it cannot test failures (B5).

| Line | Holds today? | Test that fails without it |
|---|---|---|
| 110 | yes | interception: `sync` that calls nothing, or skips when nothing was pushed |
| 111 | no | interception: directory sync missing, repeated, or on the wrong directory |
| 112 | `fdatasync` half yes, by reading | only with a refused call; not in C11 |
| 113 | yes | a `Sink` whose `sync` errs, over a `Storage` that logs operations |

**F.** See forks F1 and F2.

## BLOCKING

**B1. NC-CORE-RT-112 leaves out a directory that cannot be opened.** Quoted: "If the `fdatasync` or the directory `fsync` of a `FileSink::sync` fails". To sync a directory it must first be found and opened. In a directory of mode 0300, creating and `fdatasync`ing the file succeed and `open(O_RDONLY)` of the directory gives EACCES (tried as uid 1000). No `fsync` was issued, so none failed: one implementer returns `NC-E-IO`, another skips. Both exist in the repository: `sync_dir` (`savepoint.rs:480`) returns the error, `Outputs::publish` (`nanocrick-ingress/src/cli.rs:105`) ignores a directory it cannot open. The design ("must therefore allow opening for reading") and the decision ("refuses either fails") want the error.
*Fix:* "If the `fdatasync`, or resolving, opening or `fsync`ing the directory, fails, ...".

**B2. NC-CORE-RT-111 does not say when the directory is determined.** Quoted: "the directory that holds the opened file (symbolic links in the sink's path resolved)". Resolved when the file is opened, or at the first `sync`? Input: `FileSink::open("egress.bin")`, the process changes its working directory, first `sync`. Resolution at `sync` gives ENOENT (tried) and fails a run that works today; if a file of that name exists in the other directory, the wrong directory is synced and the sink considers itself done. A link turned elsewhere after the open does the same.
*Fix:* "resolved when the sink opens the file".

**B3. A second `sync` after a failed one: lines and design disagree.** Runtime design §5: "`Sink::sync` returns `Ok(n)` only when the first `n` records are as durable as the sink can make them", and "a kernel may drop the pages it failed to write and report success for the next `fdatasync`". NC-CORE-RT-110 returns the count "only after that call has succeeded", and 111 makes a later `sync` try the directory again. So after one EIO the second `sync` returns `Ok(n)` with records possibly lost, which the obligation forbids. The author's choice ("promises nothing") is in none of the documents; they say only that the *run* does not retry. A caller with its own loop over the sinks (`murmuration`) is not bound by that.
*Fix:* write the choice in §5 and limit 110 and 111 to a sink of which no `sync` has failed; or a line that makes the refusal permanent (F2).

**B4. The promise is wider than the mechanism.** State design §5: "this means that the records and the name of the file survive a loss of power". One `fsync` makes one entry durable: the file's, in its own directory. Not covered: (a) a sink directory that was itself just created (`mkdir out`), whose entry in its parent was never synced: the restart ends in `NC-E-IO`, 74 (`check_parent`, `io.rs:92-97`); (b) a link just created as the sink's path: the restart creates an empty file at that path and ends in `NC-E-SINK-SHORT`, the very failure the proposal answers.
*Fix:* one sentence in both designs: the engine makes durable the entry of the file in its directory; directories above it and links to it are the host's.

**B5. The test described (C11) cannot see two of the defects it must.** C11 "notes the file of each call and passes it on". Plants that pass it:
- `let _ = dir.sync_all();` (error swallowed; breaks 112);
- the "done" mark set before the attempt instead of after success (breaks 111's "until one has succeeded");
- `fsync` instead of `fdatasync` on the file (breaks 110), because only the file is noted, not which call.

A plant that syncs the savepoint's directory, or the link's, in place of the sink's passes whenever all lie together, as in the card year's test. No line or row asks that the test be shown able to fail, and 110 and 113 already hold, so their tests pass from the start.
*Fix:* in C11: the binary notes which call was made and can refuse a chosen one; egress, DLQ, savepoint and link target lie in four directories; its own control sync must be noted first (as `gym/card-year/tests/sync-calls.rs` does); each assertion is shown to fail with a planted defect.

## NON-BLOCKING

- **N1.** State design §5, directly above the added text: "A directory sync is needed on the two creation commits and after an export's rename." With the proposal it is also needed for sinks. Add "of the savepoint's files" or name the sinks.
- **N2.** State design §12: "Each check reads the whole committed output at every restore". The decision itself lists, under E, "a choice between checking at every restore and only on request". And option F, one entry per `sync` with the bytes between two counts, permits a check of the last entries only, at a cost that does not grow with the run. That would miss old damage and catch a damaged tail. The option deserves a line, if only to be rejected.
- **N3.** "Consequences" should say that a run whose sink directory can be written and not read stops working, or one with a file prepared in a directory the user cannot read; and that it fails at the first CHECKPOINT or the end of input, after work was done, while a missing parent directory fails at startup.
- **N4.** `gym/card-year/engine/engine-design.md:470` says "`FileSink` never syncs its parent directory": false after the change, and not listed in "Consequences". NC-GYM-CARD-PROOF-833 (an `fsync` of the run directory "before the first commit") would then hold without the card year's own preparation; only its exact-sequence test still tells them apart.
- **N5.** 111 holds five behaviours (after `fdatasync`; before return; which directory; created or found; never again). A test can half pass it. Split at least "never again" and "which directory".
- **N6.** Runtime design §4: "pushes and syncs egress, then DLQ; when either fails". Either sink, or either step? 113 covers `sync` only; a failed `push` at a CHECKPOINT has no line. "A failed `sync` ends the run" also covers the end of input, where no line says which error the run returns.
- **N7.** Decision, option E: images with digests "fail on an older reader with `NC-E-SAVEPOINT-INVALID`". Only when no other image is valid. If the other image has no digest, an older reader selects it (state design §6 steps 3 to 5) and silently resumes from the older epoch. This strengthens the case against E.
- **N8.** The savepoint also counts a sidecar (`slab_write_offset`). `nanocrick-ingress/src/engine.rs` syncs its data (`:189`), and its running adapter has no directory sync (only the command's published outputs do, `cli.rs:106`): probably the same hole, outside this proposal. The promise should say that it does not speak of sidecars. What a restart does then was not traced.
- **N9.** `BarrierInjector` over a `FileSink` (`cadence.rs:143`) also gains the directory sync; "Consequences" does not list it. Harmless.

## FORKS (no choice made)

- **F1. A directory that refuses `fsync`: fail (chosen) or tolerate.** Differs on: sinks in a directory of mode 0300, savepoint elsewhere. *Failing is cheaper to take back:* relaxing it later breaks nobody, while tightening later stops setups that had been running, and tolerating returns `Ok` without the promise. Its price is paid at once by the setups of N3.
- **F2. `sync` after a failed `sync`: promises nothing (chosen) or refuses for good.** Differs on: EIO once, then success. *"Promises nothing" is cheaper to take back*, if it is written down: a permanent refusal can follow without breaking a promise. As the lines stand they promise a retry (B3), and then it is not. Refusing for good is the only reading that meets the obligation of §5 by itself.
- **F3. The directory is determined at open or at the first `sync`** (B2).
- **F4. "When either fails"**: either sink, or either of push and sync (N6).

## Form

Ids 110 to 113 are unique in the worktree and in house form. No measured number in a line. No narration of history found in the designs. Lines 110 to 112 name no platform, while the interception is for Linux only.

## Where I looked hardest, and what I did not check

Hardest: the order between sink syncs and the image (`exec.rs`, `savepoint.rs`), symbolic links and relative paths, and which plants pass C11. The existing test `checkpoint_syncs_egress_and_dlq_before_writing_the_target_savepoint` already sees image writes that come before the sink syncs, which C11 alone would not.
Not checked: any real power loss or file system (9p, NFS, FUSE) that may refuse a directory `fsync`; the downstream repositories beyond `murmuration`'s run loop; the simulator's code; whether the plants of B5 behave as I say when built.
