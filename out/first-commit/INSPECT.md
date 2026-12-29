DO NOT MERGE

Inspection of `cc/first-commit` at `56069788`, 28 December 2026, by a zero-context inspector. The engine and the tests are
sound. What holds the merge is text: the merge message and the changelog leave out something a consumer must change. One
docs commit and an edit of `MERGE-MESSAGE.md` close it; no test run is needed for them.

## Blocking

**B1. A reader that holds an image open is not told that it must reopen it.** `MERGE-MESSAGE.md`, bullet "Expect the
replaced image to be a new file"; `CHANGELOG.md:64` ("The image is a new file after each restart").
- Wrong: both name mode, owner, symbolic link, hard link and mount, but not an open descriptor or a mapping. The HLD
  (`docs/high-level-design.md:24`) and `AGENTS.md` invite any reader to `mmap` an image. `state-design.md` §5 and the decision
  know the effect, but state only its good side ("keeps it whole").
- Seen: `inspect-evidence/zz_reader.rs`, a descriptor on `sp.a` held while the writer restarts and commits epochs 3 to 7.
  Old engine: the descriptor reads epoch 7. New engine: it reads epoch 1, valid and stale, while the path has epoch 7.
  Nothing reports it. A mapping was not tried; it follows the same inode.
- Smallest fix, in both texts: "A reader that keeps an image open or mapped stays on the old image after the writer restarts:
  it must open the path again. The old image keeps its disk space until the reader closes it." The same clause fits the
  rustdoc of `Store` (`savepoint.rs:789`).

**B2. A user of `nanocrick-dst` is not told that fault plans over a restarted run change.** Same two texts. Smaller than B1,
and blocking only by the letter of the rule (a consumer must change something): the crate is unreleased, and by `AGENTS.md`
neither downstream repository depends on it. The coordinator may well grade it down.
- Wrong: in the first commit of a restarted run (epoch 3 or later), `Trigger::Point` with `PayloadPartial`, `HeaderWritten`
  or `Synced` no longer fires, so such a plan injects nothing. `Trigger::Op` indices after that commit shift (9 storage calls
  where there were 11 when every page is dirty). `scenario::order_violations` reports a new kind of violation.
- Seen by reading `crates/nanocrick-dst/src/world.rs:446-476` and `scenario.rs:312`; `sim-design.md` §4.3 says it itself ("a plan
  that aims one there does not fire"). Not run.
- Smallest fix: one bullet: "nanocrick-dst: in the first commit of a restarted run aim at `TmpWritten`, `TmpSynced`, `Renamed`,
  `DirSynced`; the in-place points do not occur in it, and operation indices after it shift."

## Not blocking, by weight

1. `docs/intent/core/core-design.md:15` still says each image is "written dirty page by dirty page with its header last". The
   lane corrected the same sentence in the HLD and missed this one.
2. `crates/nanocrick/README.md:20` claims a loss of power for "local journaling file systems". The table in §5.1 covers four
   named ones "and no other". Name the four, as the other texts do.
3. "A run that starts fresh needs two" images (`CHANGELOG.md`, `state-design.md` §5) does not hold on btrfs, which the claim covers:
   it is copy-on-write, so a commit in place also allocates new blocks before the old ones are free. General knowledge, not measured.
4. `state-design.md` §5.1 puts a *device* that reports syncs early outside the model, but not a *mount option* that turns flushes
   off (`nobarrier`, `barrier=0`). One clause.
5. The power-cut cases have no migrating restore, though `NC-CORE-STATE-138` says "any sequence". Plant E3 shows it: `power_cut`
   stays green; `commit_form` and `migration` catch it. §5.2 does not claim the case.
6. In the 486 test the expected survivor of a torn in-place header (`old[kept..] == new[kept..]`) is the predictor's own formula.
   The `near` header of `c2087f2` and the test that builds the torn page make up for it (P4, P5 below).

## The seven points

1. **Test commits.** `installed()` tells the epoch from renames and in-place headers in the log; the predictor goes by `Exists`
   calls, commit kind and call name. They are not wrong in the same way: six plants of mine fail. `15 + 17` is the engine's
   number, counted from the code: restore of one image 2 `remove` + 3 + 1 = 6, of two 2 + 3 + 3 = 8; the commit `exists`,
   `open`, `set_len`, 3 `write_at`, `sync_data`, `rename`, `sync_dir` = 9.
2. **Claims.** Every sentence about a loss of power is conditional. Only finding 2 departs from the named file systems.
3. **Table.** No row is wrong as far as I know. For btrfs the reason fits loosely (a log tree with a fall-back to a full
   transaction, which aborts to read-only on a write error); the conclusion stands. Not measured by me either.
4. **Host statements.** `restart-probe.log` shows what the page says. I did not repeat it.
5. **Requirement 138.** Enough: §5.1 lists the directory-sync assumption as a bullet of the loss model.
6. **Engine.** No path found. `commit_in_place` is the only opener for writing and needs `leaves[target]`. That is set for the
   restored file or after a completed commit, both of which make that file `latest`. It becomes the target only when `latest`
   moves, which only a successful commit to the other file does. A failed commit leaves `latest` and drops the cache.
7. **Merge message.** B1 and B2. The rest is right, `NC-*` numbers included. It merges into `main` (`36f6cafd`) without conflict.

`CARD-YEAR-FOLLOWUP.md` contradicts nothing I see in the engine.

## Run (under the machine lock, 23:39 to 23:43, no suspend; `inspect-evidence/run1.log`)

| What | Result |
|---|---|
| Lane: `power_cut`, `commit_form`, `storage`, `commit` | 9, 2, 9, 7 passed |
| Lane: `proof-sim the_survivor`; `proof-sim restarted_run` | 7 passed; 7 passed (100 s) |
| Lane: `nanocrick-dst` | 45 passed |
| Lane's tests over the engine of `18e4c5e` | 5 of 11 fail, "no image is left: NC-E-SAVEPOINT-INVALID" |
| `cargo doc -p nanocrick-core`, broken links denied, with and without default features | passes |
| Gate logs against the table | pass, fail and ignored counts of the 8 test legs summed again: they agree; one failure, the known one |

## Plants (`inspect-evidence/plants.patch`, chosen by `NC_PLANT`; with none, all green)

| Plant | Outcome |
|---|---|
| E1 no directory sync after a replacement | caught: `power_cut` 4, `storage` 1 |
| E2 a failed commit keeps its leaf cache | caught: `commit_form`, `storage`; `power_cut` green |
| E3 a migrated image counts as known | caught: `commit_form`, `migration`; `power_cut` green |
| E4 `rename` before the sync of the temporary file | caught: `power_cut`, `commit_form`, `storage` |
| E5 a failed commit moves on to the other image | caught: `power_cut`, `commit_form`, `storage` |
| E6 the older valid image counts as known (B-072 without the cut) | caught: `power_cut`, `commit_form`, `storage`, `commit` |
| P1 the predictor starts at the first commit, not the last | caught: 486 test and one more |
| P2 the `rename` of a replacement does not install | caught: 486 test |
| P3 a start epoch above 4 is taken as 4 | caught: 486 test |
| P4 a tear at byte 0 counts as one byte | caught: 486 test, by the `near` header alone |
| P5 the old header is taken as zeros | caught: 486 test (by `near`) and one more |
| P6 a replacement is taken for the second commit | caught: 486 test |

## A mistake of mine in the canonical clone

At 23:27:54 a clone command failed and the copy after it ran in `/home/julian/Projects/nanocrick`, which nobody may edit. It
added four test files and one line of `crates/nanocrick-core/tests/common/mod.rs`, rewrote `common/storage.rs` with the same
bytes, and a build made a `target/`. Undone within minutes: the files (birth times show they were mine) and that `target/`
are removed, `mod.rs` is back to `HEAD`, `git status` is clean, branch and commits untouched. An uncommitted edit of `mod.rs`
made there before would have been lost; I saw no sign of one.

## Not verified

- No power cut on a device; no file system made to fail a sync; the owner reset; a full disk after a migrating restore.
- The gate was not run again; `proof-sim` ran only for the 14 tests above; the packaging and long-simulation runs are the author's.
- B2 by reading only; a mapping (B1) by inference from the descriptor. GnuCOBOL, miri, `murmuration`, `quantum-bio`: not available.
