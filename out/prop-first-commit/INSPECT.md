DO NOT MERGE

Inspection of the engine proposal `claude/prop-first-commit` at `a16f3ca`, 25 December 2026, by a zero-context inspector. The first line is a recommendation to Julian, who rules; nothing here merges a proposal. Logs are in `/home/claude/nc/scratch/prop-first-commit-inspect/` (called `$S` below); the ones cited are copied to `evidence/inspect/` beside this file, with the plants as `plants.patch`. The scratch worktrees `wt/prop-first-commit-inspect` (plants, uncommitted) and `wt/prop-first-commit-inspect-merge` (a trial merge with one corrected line, uncommitted) are not for merging.

## Verdict

**The repair is right. The branch as it stands is not green: two tests of the card year's `proof-sim` fail every time, because they still describe the commit the proposal removes** (finding 0). One is a count, the other a hand-written log of the old first commit. Neither shows a defect of the engine or of the card year's predictor. Once both tests are corrected and `proof-sim` has run to its end without a failure, I would merge.

The repair itself: under the loss model it states, no sequence of kills, failed operations and power cuts that I could construct, on paper or by planted defect, leaves the device without a whole image of the last completed commit or a later one. The break reproduces on the engine before the repair and not after it. Three things are Julian's to accept with the merge, and none of them is a defect of the code:

1. A host with room for only two images can no longer resume a run (shown on a real file system below). Before the repair it could.
2. The repair rests on one assumption about directory syncs. It holds on journaling file systems and not on others.
3. A public field of an unreleased crate goes.

## Findings

| # | Finding | Blocking |
|---|---|---|
| 0a | `gym/card-year/tests/proof-sim.rs:1233` still expects 34 crash cases in a restarted run; the proposal makes them 32. `short_survives_a_crash_after_every_operation_of_the_restore_and_first_commit_of_a_restarted_run` (`NC-GYM-CARD-PROOF-283`) fails every time | **BLOCKING** |
| 0b | `gym/card-year/tests/proof-sim.rs:291`, `the_survivor_in_a_restarted_run_counts_from_the_epoch_it_started_at` (`NC-GYM-CARD-PROOF-486`), hands the predictor the old first commit of a restarted run, cut and rewritten in place. The predictor now refuses it. Fails every time | **BLOCKING** |
| 1 | The current card-year line does not merge cleanly into the proposal: one conflict in `docs/intent/gym/card-year/proof/proof-design.md` (both sides add rows to the same table; keeping both resolves it). The card-year half of the proposal was written 28 commits behind `origin/cc/card-year` | BLOCKING for the merge into the card-year line only; not for the ruling |
| 2 | Resume is impossible on a disk with room for two images | Not blocking; for Julian |
| 3 | The directory-sync assumption cannot be seen by any test, because the test storage implements it | Not blocking; for Julian |
| 4 | A rename before the sync of `target.tmp` is caught twice: by the pinned order of calls, and by the loss model when that assertion is switched off | No finding; recorded because the first run did not show it |
| 5 | The diff against `origin/main` carries one commit that is not this proposal's | Not blocking |
| 6 | `wasm_build` cannot run here | Not blocking; unavailable, not passing |

### 0a. A stale count fails `proof-sim`

```
cd /home/claude/nc/wt/prop-first-commit/gym/card-year
../../target/debug/deps/proof_sim-f2d0aa4db5e4f63d --exact short_survives_a_crash_after_every_operation_of_the_restore_and_first_commit_of_a_restarted_run
```

```
panicked at gym/card-year/tests/proof-sim.rs:1233:5:
assertion `left == right` failed
  left: 32
 right: 34
```

It fails in one second, alone as under load (`$S/sim-rerun1.log`), so it is not a timing failure. The line is `assert_eq!(cases.len(), 34);`, the number of crash cases planned in restarted runs at the scale `release`. 34 is 15 + 19, and the replacement takes two calls from the 19. `a16f3ca` corrected exactly this sum elsewhere in the same file (`ops + 15 + 19` to `ops + 15 + 17`, line 1013) and missed this one. The lane's run of `proof-sim` stopped at 71 tests, before this one was reached, which is why it reported no failure.

With the line changed to 32 in the trial merge, the test passes: all 32 crashes of a restarted run survive, and so does `restarted_runs_crash_after_each_operation_of_the_restore_and_of_the_first_commit_from_release_on` (`$S/merge-sim-fixed.log`). The correction is one number; the lane's finisher should commit it and run the suite to the end.

### 0b. A test still hands the predictor the old first commit

```
../../target/debug/deps/proof_sim-f2d0aa4db5e4f63d --exact the_survivor_in_a_restarted_run_counts_from_the_epoch_it_started_at
```

```
panicked at gym/card-year/tests/proof-sim.rs:308:120:
called `Result::unwrap()` on an `Err` value: ProofError { exit: 1, code: None, message: "the evidence names \"start_writeback\" in the phase Commit, no call of a replacement commit" }
```

From `$S/proof-sim-rest.log`. The test's log is `open(ReadWrite)`, `set_len 0`, `set_len`, a write in place, `start_writeback`, `sync_data`, the header, `sync_data` on `/sim/sp.b`, and its comment reads "After a restart the first commit cuts its target to nothing before it writes, so a torn header stands before zeros". That commit no longer exists. The predictor is right to refuse the log: the proposal's own change to the card year taught it the replacement. The test needs a log of a replacement and the survivors that follow from it. This is more than a number, so I did not write it; it is the lane's to do, with its inspection.

0a's test, once its count is corrected, runs all 32 crashes of restarted runs through the suite's own judge and reports no failure.

### 1. The card-year line has moved

`git merge-tree --write-tree claude/prop-first-commit origin/cc/card-year` reports the conflict. No commit of the 28 touches `schedule.rs`, `barriers.rs`, `kills.rs` or the proof tests the proposal changes (`git log 96926b4..origin/cc/card-year -- <those files>` prints nothing). The trial merge is `claude/prop-first-commit-inspect-merge`; what I ran on it is under *What I ran*.

### 2. Disk room, on a real file system

`$S/full-disk.log`, a 3 MiB tmpfs and images of 1,056,768 bytes, driven by `$S/repro/src/bin/full.rs` through `Store::open` and `FsStorage`:

- Four commits of a fresh run succeed with two images on disk.
- A restart restores epoch 4 and its first commit fails: `NC-E-IO …/sp.a: No space left on device (os error 28)`. `sp.a` and `sp.b` keep their SHA-256. A partial `sp.a.tmp` of one image stays and the file system is 100% full until the next start deletes it.
- A second restart ends the same way. It will for ever, until there is room.
- The engine before the repair (`NC_PLANT=inplace`) restarts on the same disk and commits.

The message names the target, not `target.tmp`, and says nothing of a third image. The decision states the cost (Consequences, *Disk space*) and names option D for a host that cannot pay it. Nothing is lost in this state; the run cannot go on.

### 3. The directory-sync assumption

The store treats the restored image as known. That is safe only if its name is on the device once the first commit's directory sync has returned success. After a kill this is certain on any file system: the pending change is still pending and the next directory sync writes it. After a directory sync that returned an error it is an assumption.

- **Sound** where metadata goes through an ordered journal or log: ext4 with its journal, XFS, btrfs, F2FS. The earlier `rename` is in an earlier or the same transaction, a later one cannot reach the device without it, and a journal that cannot be written stops the file system, so no later success occurs. Julian's reference box (ext4 in WSL2) is of this kind.
- **Not guaranteed** without a journal (ext2, ext4 made without one, FAT and exFAT) and on FUSE, 9p and network file systems. There a failed write of a directory block can leave the block counted as clean, and a later sync has nothing to write unless the block is changed again. On those file systems `rename` over an existing file is not atomic at a power cut either, so the whole repair is outside its model there.
- **What is lost if it fails** is as the decision's *Limits* says: the second commit succeeds into a file without a name, and a power cut during the third leaves an older image or none.

This is from knowledge of the kernel and the file systems. Nothing here measured it. `tests/common/lossy.rs` `sync_dir` keeps the pending names after a failure, and `a_later_directory_sync_covers_a_failed_one` pins that, so the power-cut test agrees with the assumption by construction. Closing it costs a second whole image per restart. I would accept the assumption for ext4 and have the README or the HLD say which file systems the power-loss claim covers.

### 4. Rename before sync

Planted: `rename(target.tmp, target)` before `sync_data`. `power_cut` fails at `tests/power_cut.rs:200`, an assertion that a creation ends with `rename, sync_dir`, before any power is cut; `commit_form` and `storage` fail on the order too. With that assertion switched off in the scratch copy of the test, the loss model reports the defect by itself: four of nine tests fail, with "power cut after operation 10 of the next run keeping NamesOnly: no image is left: NC-E-SAVEPOINT-INVALID" (`$S/plant-renamefirst-model.log`). The test is a test of behaviour, not only of the order of calls.

### 5. The diff

`git diff origin/main...claude/prop-first-commit` includes `96926b4` (the wording of `NC-CORE-RT-083`, three documents). It is the first commit of the card-year line past `main` and the branch starts from it. It is not part of this proposal and comes along if the branch is merged into `main` before the card-year line.

## Which image is valid: every point of the replacing commit

X is the image restore selected, Y the other, N the new one. On the device, before the commit, X is whole, or lacks its header page, or lacks its name (the name then leads to the earlier whole file, or to nothing if X was the first image ever). The calls: `exists(Y)`, `open(Y.tmp)`, `set_len`, three `write_at`, `sync_data(Y.tmp)`, `rename(Y.tmp, Y)`, `sync_dir`.

| Power is lost | Valid on the device afterwards |
|---|---|
| At any call up to and including `sync_data(Y.tmp)` | Y as it was, and X if it had reached the device. `Y.tmp` in any state; the next start deletes it unread |
| After `rename`, before `sync_dir` returns | Y's name leads to N (whole: its bytes were synced before the rename) or to the old Y (whole). Never to a torn file. X as above |
| After `sync_dir` | N, and X's name with it |

A kill at the same points, then a restart, then a loss of power:

| Kill | The restart | Valid after a later loss of power |
|---|---|---|
| Before the `rename` | Sees X and Y as before, restores X, deletes `Y.tmp`, replaces Y again | As the first table: nothing but `Y.tmp` had changed |
| Between `rename` and `sync_dir` | Restores N. X is now the target and is of unknown content, so it is replaced, not written | Y's name leads to N or to the old Y, both whole, at every call. The closing directory sync covers N's name too |
| After `sync_dir` | An ordinary restart | N is on the device |

The case that looks worst is three lives long and holds: Y gets a header in place and the run is killed before the closing sync; the next run restores Y, replaces X and is killed before the directory sync; the third run restores X and replaces Y, and power is lost. Y may lack its header on the device, but X's name leads to the new image or to the one before it, and both were synced whole. It is inside the test's *two events* case.

Why this holds in general. The store writes a file in place only if it holds the file's leaf cache. It holds one for the restored file and for a file it committed to with success, and loses it when a commit to that file fails. A file with a cache becomes the target only after a commit to the other file has returned success in this life, so the image to fall back on has all its syncs behind it. Every other target is replaced by a file that was synced whole before it got the name. The second commit of a life writes only X's dirty pages; that is sound because what X can lack on the device is its header page, which every commit in place writes, or its name.

The kernel dropping a clean page that was never written (after a failed sync) does not change this: the store reads an image once, at open, and a restart that sees the older bytes sees an image that is invalid or older, never the restored one.

## The other cases asked about

- **A failed directory sync, same store used again.** The target loses its cache, the latest file stays X, and the next commit replaces the same target again. X is never touched. Covered by the *same store* case of the test.
- **A leftover temporary file.** `Store::open` removes `B.a.tmp` and `B.b.tmp` before it reads anything, and a creation opens its temporary file with create and truncate, so a leftover from a failed commit of the same store is cut first. No path renames a temporary file that this commit did not write and sync whole. Run on the real file system, `$S/leftover.log`: 5 MB of random bytes as `sp.a.tmp` and a copy of a valid image as `sp.b.tmp`; the restart restores epoch 3, commits three times, and both are gone.
- **A full disk.** Finding 2. The failure comes before the `rename` whether the system reports it at the write or at the sync, so both images stay. `a_creation_commit_that_fails_up_to_its_rename_leaves_both_images_as_they_were` fails each call in turn.
- **Three images of room.** Needed during every first commit of a restarted run, during the first two after a migrating restore, and after any failed commit of a store that is used again. Not needed by a run that never restores.

## What depends on `CommitStats::truncated`

- **In this repository, nothing but the state crate's own tests.** On `origin/main` and on `origin/cc/card-year` the only readers are `crates/nanocrick-core/tests/commit.rs` (four assertions) and `tests/storage.rs` (one), which the branch rewrites. No crate, CLI, conformance tool, gym or zoo code reads it, in the branch or in the trial merge with the current card-year line (`git grep -nE "\.truncated\b|truncated:"`).
- **Old branches.** `origin/cc/merkle` and `origin/cc/perf` hold the same test at the old path `libraries/runtimes/nc-rust/nc-core/tests/commit.rs`. They are not merged into `main`.
- **No release carries it.** The field was announced under `0.1.0 - Unreleased` in `CHANGELOG.md`; the branch removes that entry and tells a consumer to drop any use.
- **Not checked: `murmuration` and `quantum-bio`.** Neither is on this machine. The decision says neither reads the field. A consumer that builds a `CommitStats` literal or destructures it without `..` would also stop compiling.
- **`created` widens.** It was "the target did not exist"; it is now also true when an existing image is replaced. No code outside the state crate's tests reads `.created`.

## What I ran

| Check | Command | Result |
|---|---|---|
| The break, engine before the repair | `NC_PLANT=inplace $S/repro-target/debug/repro` | `NC-E-SAVEPOINT-INVALID` after the kill, at two cuts of commit 6 (`$S/repro-oldengine.log`) |
| The break, proposal | `$S/repro-target/debug/repro` | All 20 lines restore epoch 4, 5 or 6 (`$S/repro-proposal.log`) |
| Engine suite, plants off | `nc-cargo test -p nanocrick-core -p nanocrick-dst --no-fail-fast` in the scratch worktree | `nanocrick-core`: every target passes but `wasm_build` (the target `wasm32-unknown-unknown` is not installed: unavailable). `power_cut` 9, `commit_form` 2, `storage` 9, `commit` 7. `nanocrick-dst`: `sim` 41 and `ub` 4 pass, among them the `STOR-078` and `STOR-079` logs (`$S/core-dst.log`) |
| Card year `proof-sim` at `a16f3ca` | `target/debug/deps/proof_sim-f2d0aa4db5e4f63d` from `gym/card-year` of the lane's worktree, the binary the finisher built after its last source change. Three processes of it: the whole suite with `--test-threads=4`, started first and detached (`$S/proof-sim.log`); the 24 tests outside `power` that it could not reach behind its slow sweeps (`$S/proof-sim-rest.log`); six queued tests of `power` (`$S/proof-sim-rest3.log`) | **Not finished, and not green.** Of 122 tests at 14:46 UTC, after 53 minutes at a load of 27: 115 passed, 2 failed (finding 0, the same two in every process that ran them), 2 are ignored by the suite (scales `release` and `long`), and 3 sweeps of `power` were still running: `attack_power_finds_nothing_at_scale_fast_and_counts_the_cuts_of_its_controls_apart`, `short_survives_a_power_cut_after_every_call_whatever_is_kept_of_the_unsynced_effects`, `the_report_of_attack_power_passes_and_prints_the_cuts_of_its_controls_apart`. The process was left running; `tail $S/proof-sim.log` shows whether it ended. The lane had seen 71 pass |
| Trial merge with `origin/cc/card-year` (`73e2ba5` in the scratch worktree), card-year tests | Built with `nc-cargo test -p nc-gym-card --no-run --lib --test proof-schedule --test sync-calls --test proof-kill --test proof-barriers`, binaries run from `gym/card-year` | `sync-calls` 1, `proof-schedule` 46, `proof-kill` 12, `proof-barriers` 5: all pass (`$S/merge-*.log`). The library tests were built and not run |
| The same, `proof-sim` with line 1233 corrected | `proof_sim --exact` on the two tests of restarted runs | 2 pass (`$S/merge-sim-fixed.log`). The rest of `proof-sim` was not run on the merge |
| Disk room, leftover files | `$S/repro-target/debug/full` | Above |

Planted defects, switched by `NC_PLANT` in the scratch worktree (`git -C wt/prop-first-commit-inspect diff`), each against `commit_form`, `storage` and `power_cut` (`$S/plants-summary.log`):

| Plant | Result |
|---|---|
| none | 2, 9 and 9 pass |
| `inplace`: an unknown target is cut and rewritten in place, as before the repair | All three fail. `power_cut` reports "no image is left: NC-E-SAVEPOINT-INVALID" after a kill at the `rename` and after an error from `sync_dir` |
| `nodirsync_replace`: no directory sync when the rename replaced a file | All three fail. `power_cut`: "epoch 2 restored, last completed 3" |
| `renamefirst` | All three fail by the order of calls; `power_cut` also fails by the loss model alone (finding 4) |

The findings the design inspection (`m-prop-first-commit-A.md`) called blocking: B1 is closed by lines 140 to 142 and `tests/power_cut.rs`, which I ran and saw fail under two plants. B2, B3 and B5 are closed in the wording of 021, 137, 139 and `STOR-078`, and `commit_form.rs` asserts that a replaced target sees only `exists` and `rename`; I read this and did not plant the removal myself. B4 is closed by wording: 138 speaks of `Store::open`, and the sinks are named as not covered.

## What I did not check

- Power was not cut on a real device, and no file system was made to fail a sync. Everything about power loss is the model plus reasoning.
- The lane's plants `removefirst`, `notmpsync`, `advance`, `nosync1`, `nosync2`, `keepcache`: I did not rerun them.
- **The card-year gate has never run to its end on this branch**, by the lane or by me: `cargo test -p nc-gym-card -p nc-gym-card-oracle`. The lane lists eleven targets it did not run (`proof-matrix` and `proof-check` among them, which restart runs). Both failures of finding 0 sat in tests nobody had reached, so more of the kind may sit there. I searched the card year for other hand-written logs of the old first commit and for its wording and found none (`git grep -nE 'Method::SetLen, "/sim/sp\.[ab]"'`), which is not a run.
- `nc-conformance`, `nc-cli --features fault-inject`, the zoo, `cargo publish --dry-run`, miri, January and the year.
- Whether the 0b test, rewritten for a replacement, passes.
- The three sweeps of `power` in `proof-sim` that had not ended when this was written. They cut power in restarted runs of the card year, so they bear on this proposal directly.
- `murmuration` and `quantum-bio`.
- The names of the egress and DLQ files after a power cut. The decision says they are not covered: a run can fail to start with a whole savepoint. That is a break of its own kind and older than this proposal.
- Torn 4 KiB pages together with lost writes; subsets of a half-failed sync other than "nothing" and "every second page".
