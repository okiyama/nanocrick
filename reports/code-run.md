138 lines in scope: 131 as written, 7 differ (RUN-023, 025, 040, 062, 075, 103, 129), 0 not found. BLOCKING 5, NON-BLOCKING 7, FORK 1. Shown 10, suspected 2.

Commit `980cbd5`, part `run`. Tests: `~/projects/card-year-run/scratch/code-run/gym/card-year/tests/insp-run.rs`
(a copy of `run-start.rs` plus the tests named `insp_*`; they print `RESULT` lines, most assert nothing).
Command, in the scratch copy: `cargo test -p nc-gym-card --test insp-run insp_ -- --nocapture --test-threads=1`,
once in a debug and once with `--release`: 13 tests each, the same results in both builds.
Logs beside them: `insp-debug.log` (without the slow stop test and the image exchange, which were run separately), `insp-release.log`.

**What to know before the list.** I found no break of the resume itself: a panic at every single call the engine makes on a
seam (675 stops, 3 partitions, 3 batch sizes, 417 of them resumed from an image), then a plain `start`, gave the
reference bytes every time. Every BLOCKING finding needs somebody else: another process that changes the run
directory while `start` works in it (1, 2, 3, 5), or a hand-written image header (4). They are BLOCKING because the
brief says a guard that can be passed is, and because 1 to 4 end in `Verdict::Pass`. Design §5.3 says the stream is
"complete before a run starts"; nothing says or checks that it stays so.

## BLOCKING

**1. The stream that is hashed is not the stream that is run. Shown.** `run/inputs.rs:32`, `run/start.rs:33`, `run/start.rs:37`; RUN-040, design §5.2 link 1.
`ingress.bin` is opened three times by path: for the hash, for the image check, for the pipeline. A file renamed over it
after the hash is run unchecked. The window is the end of the hash plus the reading of both images.
`insp_stream_exchanged_between_the_hash_and_the_run` (two FIFOs at `sp.a` and `sp.b` stand for images that are slow to read):
`Ok(resumed: false, first_record: 0, Pass)`, with all three `Expected` values given, `amounts in egress: [2000, 2000]`
where the manifest's stream has 1000; the images then carry this manifest's tag over another stream.
Smallest fix: open the file once and give the pipeline the same open file. `FileSource` only opens by path, so either
open `/proc/self/fd/<n>` of the hashed handle, or compare device and inode of the hashed handle and of the path after the
pipeline's source is open. Neither notices a write into the same file; that needs length and mtime compared at the end, or a stated limit.

**2. The images that are judged are not the images that are restored. Shown.** `run/start.rs:33` against `pipeline.run()` at `run/start.rs:47` (the engine reads them again, `savepoint.rs:835`); design §5.2 link 3.
`insp_images_exchanged_between_the_check_and_the_restore`: images and sinks of another run (same slot count, same barrier
times) are copied in during step 7. Result: `Ok(resumed: true, epoch: 2, first_record: 9, Pass)`, egress `[2000, 1000]`,
a mixture of two streams. Control, the same files there from the beginning: `CARD-E-IMAGE-FOREIGN`. Step 8 is skipped as well.
Smallest fix: no engine change is needed if `start` puts a `Storage` of its own under the caller's wrapper
(`wrappers.storage` takes `FsStorage` by type, so it must stand on the engine's side, like the source observer) that
judges the bytes the engine reads during restore. The cheaper choice is to compare device, inode, length and mtime of both files just before `run()`,
which leaves a small window, and to say so.

**3. The lock is taken on one directory and the run happens in another. Shown.** `run/lock.rs:26`, `run/start.rs:28-47`; RUN-025, RUN-023.
Every file is reached through `dir` again. When `dir` is, or passes through, a symbolic link that is turned during the checks, `start`
holds the lock of the old target and runs the new one. `insp_directory_link_turned_during_the_start`: directory B is
locked by another `DirLock` the whole time; `start(link)` returns `Pass` and has written `sp.a` in B.
Smallest fix: resolve once (`fs::canonicalize(dir)`) before the lock and use only the result.

**4. An image with epoch 0 passes and switches off the engine's barrier check. Shown.** `run/images.rs:118-148`; RUN-075, design §5.2.
Restore checks "this record is the CHECKPOINT of the image's epoch" only for `epoch_id > 0` (`restore.rs:32`), and `judge`
compares only the timestamp. So a valid image with epoch 0 (header rewritten, header CRC recomputed, state untouched) resumes at any
record whose time it names. `insp_epoch_zero_header_moved_offset`: for the 13 possible offsets, 13 times `Verdict::Pass`
(no `Expected` given), 11 times with bytes other than the reference; the control with the epoch left at 1 is refused with `NC-E-INPUT-MISMATCH` at the 12 wrong offsets.
`Outcome::resume` also reports `resumed: false, epoch: 0, first_record: 4` for a restored image, against RUN-075.
No run of the engine writes such an image (a CHECKPOINT 0 is a regression). Smallest fix: `judge` calls `epoch_id == 0` foreign; it needs a line.

**5. A `lock` file removed while held gives the lock twice. Shown.** `run/lock.rs:24-34`; RUN-023, RUN-103.
`insp_lock_file_removed_while_held`: with a `DirLock` held, `rm lock`, then `lock_dir` is `granted`. After that B-001 is open again.
The code does what RUN-102 prescribes, so the fix begins in the lines. No code under `src/` removes the file; a person
clearing a directory does. Smallest fix: lock the directory itself as well (`File::open(dir)?.try_lock()`), whose inode
stays while the path does. Comparing the inode of the handle with that of the path after `try_lock` closes only the
race at the opening, not this case. I did not try the directory lock.

## NON-BLOCKING

1. **An oversized image file aborts the process. Shown.** `run/images.rs:112`; RUN-062. `vec![0; len]` with a length from the file. A sparse
   `sp.b` of 1 TiB under `ulimit -v 8000000`: `memory allocation of 1099511627776 bytes failed`, signal 6 (status 134), not `NC-E-IO`. I put it here because
   nothing is changed on disk and the engine allocates the same way. Fix: `try_reserve_exact`, failure as `NC-E-IO`.
2. **The observer can panic where the engine refuses. Shown.** `run/start/resume.rs:56`, `buf[..pulled]`; RUN-129. A wrapped source that answers
   more records than asked: the bare engine gives `NC-E-INPUT-MISMATCH`, `start` panics (`range end index 2 out of range`). Only a wrapper that
   breaks the `Source` contract does this. Fix: `buf.iter().take(pulled).last()`.
3. **Step 8 tests that the sinks exist, not that they can be written. Shown.** `run/start.rs:57-66`. With `dlq.bin` a directory or
   unreadable, the engine cuts `egress.bin` and only then fails with `NC-E-IO`: length 256 to 128 with an image, 256 to 0 without. Only
   uncommitted records are lost, so no line is broken. Fix: open both for append (without creating) in step 8.
4. **`dlq.bin` linked to `egress.bin` passes. Shown.** Both sinks write one file; without `Expected` the verdict is `Pass` (egress length 384 for 2 records).
   Fix: refuse when both paths have one device and inode.
5. **A forged sink offset is noticed only through `Expected`. Shown.** `egress_record_offset` or `dlq_record_offset` of the newest image set to 0: the committed records are cut,
   and only `EgressRecords` or `DeadLetters` fails. With `Expected` empty nothing would. A caller that passes no expectation should know it.
6. **Annotations.** RUN-141 and RUN-142 are cited nowhere, neither in code nor in tests (code: `images.rs` `judge_pair`, `outcome.rs` `read_end_facts`). RUN-099 is cited
   only in a test. No id is cited that does not exist.
7. **`create_sinks` runs before the engine refuses `Images::Invalid`.** Read, not run: with no sinks there, `NC-E-SAVEPOINT-INVALID` leaves two new empty ones. RUN-047 speaks of start checks only,
   so this is as written.

## Suspected, not shown

- Two run directories whose `egress.bin` are links to one file: two locks, one sink, B-001 again. Follows from NON-BLOCKING 4; not run.
- A FIFO at `ingress.bin`, `ingress.manifest` or an image path makes `start` wait forever while it holds the lock (the open blocks; my FIFO tests rely on it for the images). Not measured by itself.

## FORK

- **RUN-112, "finds no file at `egress.bin`".** Reading 1: nothing is there. Reading 2: no regular file is there, so a directory is `CARD-E-SINK-MISSING`.
  The code took the first (`try_exists`); a directory ends as the engine's `NC-E-IO`.

## The questions of the dispatch, where the answer is "holds"

- (a) `_lock` is the first local of `start`, so it is dropped last on every path, unwinding included; stage threads are joined before `run()` returns. A symbolic link and a `..` path to one directory meet the same lock; a living child process does not keep it (shown).
- (b) The manifest is read once, and the tag comes from the parsed text, which the reader proves equal to the file's bytes. Slot 0 comes from the validated bytes. An untagged image is refused.
- (c) No refusal of steps 1 to 8 changes a file or creates one other than `lock`. The engine cannot cut a sink before step 8 has passed.
- (d) 7 header fields times 14 values (0, 2^56, 2^57, 2^63, 2^64-1 and others) on both images, 196 cases: no panic, the same results in both builds. `offset * 128` is computed only after the offset
  was found not above the file's length; `first + records_in` saturates; `offset - 1` is checked. A run that stops early, or whose last commit is short, cannot pass without `stop_at_epoch`.
- (e) A sink with 77 trailing bytes is cut and ends right; an empty image falls back to the other; both empty is `NC-E-SAVEPOINT-INVALID` with the sinks untouched.
- (f) No dropped error found, except the failed `unlock` in `Drop`, which the close that follows covers.
- House rules hold in this part. It reads no environment variable; the engine's `fault-inject` feature is not enabled for this crate.

## Where I looked hardest, and what I did not check

Hardest: what is opened twice, the forged header, the order of lock and drop. Not checked: file systems other than ext4 (`flock` on 9p, NFS), a real SIGKILL
or power cut (my stops are panics at call boundaries, so no torn write inside one call), `RunConstants` and the manifest reader beyond what `start` uses, how the proof leaf calls `start`
(no caller exists at this commit), the scan for ways around it.
