# Inspection B: tests of the engine proposal `sinks` (`cc/m-prop-sinks`, documents `56b7cac`, tests `72b05f2`)

**Counts.** 10 requirement lines (NC-CORE-RT-110 to 119), 13 tests, 17 planted-defect checks. Run 4 times, same outcome each time: **8 fail, 5 pass, 0 ignored**, no compile error. **0 blocking, 13 non-blocking (N1 and N2 worth fixing before the implementation), 4 forks.** B1 to B5 of inspection A are closed.
Run: only the named `cargo test`, plus `nm` on the test binary. No implementation was built, so "would pass" below is by reading.

## B1 to B5 of inspection A

- **B1 closed.** 117 (cannot open: the opening call fails, names the directory) and 112 (refused `fsync`). A directory that cannot be *resolved* is still in no line (N8).
- **B2 closed.** 114 "at the moment the sink opens the file"; design §5; two tests (link turned, working directory changed), each shown to fail on `DirectoryResolvedAtSync`.
- **B3 closed.** 110 is limited to "no earlier `sync` of that sink has failed", 116 makes the refusal permanent, §5 gives the reason. The test covers a failure of the *first* sync only (N1).
- **B4 closed.** Both designs limit the promise to "the entry of the file in its own directory" and give directories above and links to the host.
- **B5 closed for the file sink.** C11 asks for the call, a refusal, four directories, a control and plants; the file does all of it, the three named plants included. The whole-run tests (113, 118, 119, the sequence) have no plant.

## The questions of the dispatch

**Does the text say that the sink opens its directory with its file and holds it? Yes, in three places.** Design §5: "opens the directory that holds the file, and keeps it open until its sync below", "fails the call that opened the file". Design §9: "reported before the first record is processed and not at the first barrier", with the price for mode `0300`. Decision, option B: "when the sink opens its file, before any record is processed". 117 binds it. For a lazy sink "the start of the run" is the restore: after the build-time checks and after the savepoint is loaded (`restore.rs:63-64`).

**Is it the reading with the least surprise? I think so.** The other reading of the two rulings (resolve the path at open, open the directory at the first `sync`) fails the same setups, but after an epoch of work, and can sync another directory if one is renamed in between. Its only advantage is a run that ends before its first `sync`, which would not fail. Two small surprises of the chosen reading are not written down: the refused run leaves an empty sink file behind if none was there, and when only the DLQ's directory is unreadable, egress has already been cut (harmless, the next restore cuts to the same count).

**Is it sound that the test binary defines `fsync` and `fdatasync`? Yes.**
- `nm` shows both as defined (`T`) in the binary and no import of the C library's. `File::sync_all` and `sync_data` call these two names.
- The control at the first `root()` proves note and refusal. If a toolchain or libc binds elsewhere, it panics, the `Once` is poisoned, and every test that calls `root()` fails. A loud failure, not a false pass.
- Other tests and the runner's threads: every note carries its path, `calls(root)` takes only its own, directories are numbered and never shared, refusals are keyed by full path. The working-directory test is under a lock, and all scratch paths are absolute.
- Numbers 74/75 (x86_64) and 82/83 (aarch64) are right. `errno` is written after the last library call, so it is not overwritten.
- On any other platform the file is empty and reports nothing (`#![cfg]`, line 10).

**Would a syscall made another way slip through? Yes, in one direction.** A raw `syscall(SYS_fsync)`, a crate that issues its own system calls, `syncfs`, `sync`, `O_DSYNC` or `io_uring` are not seen. Where a test *requires* a call, that shows as a missing call: a false alarm. Where a test *forbids* one (115 "no later directory `fsync`", 116 "without issuing", the exact lists of the run test) it would pass unseen. The control proves the standard library's route only. The engine has no such call today (`sync_file_range` is the only direct one, and it makes nothing durable). Acceptable; one sentence in the file's head should say so.

**What would make test 119 fail?** It compares `FileSink` with a separate sink written in the test, so it is not a comparison with itself. By reading, these implementations fail it:
- the first `sync` returns a wrong count (for example 0, or the count before the last push): the second process makes its first `sync` at epoch 4, whose header stays in `sp.b`, so the image differs;
- `sync` writes to the file (padding, a marker, a buffer written twice), or opening the directory cuts or lengthens the file;
- the sink counts its first `sync` as failed: the run ends with an error and `unwrap` panics.

It would not see a wrong count at epochs 1 to 3 (their images are overwritten) or an extra file in a directory. It passes now because neither side syncs a directory. *Cheap proof:* two plants, `FirstSyncCountsOneLess` and `SyncAppendsARecord`, with `outputs(plant) != want`.

## Coverage

| Line | Test | Now | Can fail? |
|---|---|---|---|
| 110 | `every_sync_of_a_file_sink_is_one_fdatasync_of_its_file` | passes, behaviour exists | yes, 3 plants |
| 111 | `the_first_sync_..._after_its_file` | fails, right reason | yes, 3 plants |
| 112 | `a_sync_the_kernel_refuses_...` | fails at the directory half; the file half holds | yes, 2 plants |
| 113 | `..._at_a_checkpoint_ends_the_run_...` | passes, behaviour exists | yes by reading (a retry, a swallowed error); N3 |
| 114 | link test, working-directory test | fail, right reason | yes, 2 and 1 plants |
| 115 | `..._is_synced_once` | fails (0, want 1) | yes, 1 plant |
| 116 | `..._refuses_every_later_push_and_sync` | fails, right reason | yes, 3 plants; N1 |
| 117 | `..._in_a_directory_it_cannot_open_...` | fails, right reason | yes, 2 plants; N4, N5 |
| 118 | `..._at_the_end_of_the_stream_...` | passes, behaviour exists | yes by reading (error dropped at either end) |
| 119 | `the_directory_sync_changes_no_byte_of_any_output` | passes | yes by reading, see above |

The fifth passing test is the table of plants, which tests the checks. The commit message says "Eight tests fail" but does not name the lines whose behaviour already holds.

## BLOCKING

None.

## NON-BLOCKING

- **N1. 116 (and 112) are tested on a failure of the first `sync` only.** Both entries of `REFUSED` hit the first `sync`. An implementation that marks the sink as failed only in the branch that still has a directory to sync passes every test, and after an EIO at the second or a later CHECKPOINT it tries again: the lost records the ruling is meant to prevent, at the more likely moment. *Fix:* a third case: one good `sync`, a push, then a refused `fdatasync`; plant `RefusesOnlyAfterTheFirstSync`.
- **N2. No test here sees whether the bytes were in the file when it was synced.** A sink that buffers in memory, calls `fdatasync` and writes afterwards passes 110 and 111, because `Note` holds call and file only. Design §5 has the obligation ("the first `n` records are as durable as ..."); no line says that the pushed records are written before the `fdatasync`. The `kill -9` harness may catch it; not checked. *Fix:* note the file's length at the call and compare it with `count * 128`; add "after writing every record pushed" to 110.
- **N3. 113's "no savepoint file operation for that barrier"** is measured from the moment of failure (`log.len() - at_failure`). Operations made for this barrier *before* the sinks are synced are not counted. `checkpoint_syncs_egress_and_dlq_before_writing_the_target_savepoint` (`runtime.rs:559`) covers that order for runs that succeed. *Fix:* compare with the log length at the end of the previous commit.
- **N4. 117 names the opening call; the test accepts a later one.** `subject.open(..).and_then(|s| s.truncate(0))` passes if `FileSink::open` succeeds and `truncate` fails, and equally if `open_lazy` fails at once. First `push` and first `sync` as the opening call are not tried, nor is a second call after the refused one: a sink that keeps the file but not the directory would then push and sync without its directory. *Fix:* assert which call fails, then call `push` and `sync` again.
- **N5. As a superuser, 117 is tested by nothing and stays green.** The check returns `Ok` with an `eprintln!` that the runner hides on success, and the plants count "not checked" as caught. Here (uid 1000) it ran. A container that runs as root would not show it.
- **N6. 116 says "every later `push`"; an empty push is not tried.** `FileSink::push` returns `Ok(())` for no records before anything else (`io.rs:134`); leaving that line first contradicts 116 and passes. The committer does push empty buffers. *Fix:* one more assertion.
- **N7. 110 says less than its test.** The test wants exactly one `fdatasync` and no `fsync` of the file; the line says "shall issue `fdatasync`". Write "exactly one".
- **N8. 117 covers "cannot open ... for reading", not "cannot resolve".** The path can fail to resolve after the file was opened (renamed or removed in between). Design §5 has the same gap. Resolving through the open descriptor would also close the moment between opening and resolving, which no test can show.
- **N9. A link is tried as the last component only.** 114 says "every symbolic link of the sink's path". A linked directory in the middle is not tried; a natural implementation gets it right.
- **N10. NC-CORE-RT-043 lists "restore (65, 70 or 78)".** 117 adds a foreseeable exit 74 at restore, after the build-time checks, while a missing parent directory is 74 before them. The line should name it.
- **N11. `gym/card-year/tests/sync-calls.rs` will fail with the implementation.** `due()` lists the exact sequence without the sinks' directory syncs. The decision says so; the branch does not change it. "Make exactly these tests pass" must include it: one more `.` after each of the first `egress.bin` and `dlq.bin` of a life.
- **N12. The run test does not see the rename.** An `fsync s` made before the rename gives the same list. The seam tests and the conformance trace hold that order; the test's name should not be read as covering it.
- **N13. A `push` that fails between barriers** (full disk in the middle of a batch) has no line: 113 is about a CHECKPOINT, 118 about the end. The code ends the run with that error.

## FORKS (no choice made)

- **F1. `truncate` and `len_records` after a failed `sync`.** Reading 1: 116 lists `push` and `sync`, so `truncate` still works. Reading 2: the sink "refuses for good", so everything fails. No test tries it. If `truncate` works, does it lift the refusal? 116 says no ("every later").
- **F2. Input that ends in a partial record, and a sink that fails in that drain.** Is this "the end of input" of 118? Reading 1: yes, the sink's error is returned (the code does this, `exec.rs`, `Msg::Truncated`). Reading 2: no, the run returns `NC-E-INPUT-TRUNCATED`. The test covers `END_OF_STREAM` and a clean end only.
- **F3. The name in 112 for a linked sink:** the path the host gave, or the resolved file. The test uses an unlinked absolute path, for which both are the same.
- **F4. "Whatever ... the links are later" (114) for a lazy sink:** later than `open_lazy`, or later than the first use. The line says "opens the file", so first use, and a change of the working directory between `open_lazy` and the first call moves the sink. Consistent with the present code, but no test changes the directory at that point.

## Recomputed and found right

- Sequence of the run test: first process creates `a` (epoch 1), creates `b` (2), writes `a` in place (3, two `fdatasync`) and stops without a further sync; second process writes `b` (4), `a` (5), then syncs both sinks at the end. Directory syncs of the sinks once per process, after their own `fdatasync`, egress before DLQ. Matches state design §5 and NC-CORE-STATE-023.
- Stream: 5 epochs with one alert and one dead letter each, plus one of each after the last CHECKPOINT: 6 records of 128 bytes per sink, as asserted. `EPOCHS + 1` is the number of the sync at the end.
- The failing sink fails once only, so a retry would succeed and be noticed.
- Ids 110 to 119 exist and are cited; the older ids cited exist. No floating point, clock, hash map, brand name or performance number. No dependence on test order or network; files only under `target/tmp`.

## Where I looked hardest, and what I did not check

Hardest: the interception (symbols, sharing between threads, `errno`), and implementations that pass all 13 tests (N1, N2, N4, N6). Not checked: any implementation or added plant, built and run; a second toolchain, musl or aarch64; the test run as root; the `kill -9` harness against N2; the downstream repositories; real power loss.
