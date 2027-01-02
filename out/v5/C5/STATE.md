# C5, the closing of rules version 5: state

Worktree `~/projects/nanocrick-v5`, branch `cc/v5`. Not pushed. Scripts of the closing: this directory. Logs: `~/projects/nanocrick-v5/target/c5/` (worktree) and `~/projects/cy-scratch/c5.zBDt/logs/` (scratch clone).

**How I work.** The worktree changes only at commits. Edits, red runs and plants are made in the scratch clone `~/projects/cy-scratch/c5.zBDt/dev` (a clone of `cc/v5` with its own `target/`), so that a run waiting for a slot never meets a half-edited tree. Finished commits go to the worktree with `git -C ~/projects/nanocrick-v5 pull --ff-only ~/projects/cy-scratch/c5.zBDt/dev cc/v5`, then `cargo test --no-run` there.

## Heads

- Worktree `cc/v5`: `86da5baa` = merge of `cc/v5-suites` (`fb17d0e4`) into `e09a6038`. One conflict (`tests/proof-evidence/mutants.rs`, a comment), settled to the suites' side; the file equals the lane's byte for byte.
- Scratch clone `dev`: `6821d49a` = `86da5baa` + `df37ecae` (design: five pinned digests, m3 finding 1) + `6821d49a` (design §12.4 and the open lines PROOF-688, -689, -690). Uncommitted there: the new tests (below). Set aside in `~/projects/cy-scratch/c5.zBDt/docs-A.patch`: the README and BREAKS edits that turn them green.

## Done

- Part A step 1: the merge commit `86da5baa`; debug test build of it green (`target/c5/build-A1.log`).
- Requirement lines against `791b015f`, by script (`lines-v5.json`): 2,228 ids on main, 2,521 at `86da5baa`; 293 added (239 `[x]`, 54 `[ ]`), 115 reworded, no marker of an older line changed, none gone. All 354 `[x]` lines that are new or reworded are cited by a test file. The 54 open lines (38 SWITCH, 16 PROOF-1298 to 1317) are the change lane's.
- The lines left to the join (PROOF-206, 597, 1065, 1205, 1206; RUN-144, 210, 225, 226) are `[x]` already. A read-only agent named the tests of both halves (its report is in my notes for `FOR-INSPECTOR.md`); I checked a sample of its claims by grep. One clause has no test: RUN-210 "run in partition `4` where `Topology::partition` is `None`" (no test observes one stage of four).
- `TODO.md`: every item researched (same agent). Done in the tree: oracle items 1 to 5 (`3c94f941`, `35018c7b`), pipeline items (B-108, `797da1b2`, `61b1de3f`, `6f488d17`), I45 and I46 caught (`9ea9ed76`), `section.rs:290` is `>= 2` since `3636b683`. Open: `vectors.json` has no request number above 511 (not version 5's closing: the third model's owner); the hash cost of `check_partitions` is not measured (mine, Part B, with the timed runs); design §13 has stale sentences at lines 1827, 1931, 1934, 1941 (mine, with the change merge).

## Running or waiting (shared slots)

- `A1` (worktree, `slots.sh`): `--lib proof::`, `alloc`, `proof-matrix`, `proof-kill`, `proof-evidence`, `proof-compare` at `86da5baa`. Logs `target/c5/A1-<n>.log`.
- `red-1` (dev clone, `batch.sh`): the new tests before the page edits. Expected red: `readme::every_command…` (the `check` of `demo-change` stands after the run that finishes it), the number of mutants (114 for 153). Expected green from the start, to be shown red under plants: the earlier life of PROOF-687, eight and nine misses of PROOF-686.

## Open (Part A)

1. Read `red-1`; commit the tests (red); apply `docs-A.patch`; green batch; commit; mark PROOF-688 and -690 `[x]`.
2. Plants, in a second clone with env switches (never committed; script to be kept here as `plants.py`): RUN-SILENT-BESIDE-A-LIFE (`probe.rs`, m2's plant), NO-CAP and CAP-2 (`compare/payments.rs`, m2's plants), README with two digests exchanged (m3 p08), README with the late fixture's digest altered (m3 p09), README with 114 mutants, BREAKS with another last number.
3. PROOF-689 (sections of `RESULTS.md`): test and section come in Part B, when the runs exist. The line is `[ ]` until then.
4. Draft of the README's version 5 section and of *Runs of rules version 5* in `README-v5-draft.md` and `RESULTS-v5-draft.md` here, numbers as named gaps.
5. One line to the coordinator when Part A is done.

## Blocked

- Part B waits for the coordinator's word on the final head of `cc/v5-change`.

## Part B, prepared

- Mutants: 153 in parts. `card-year attack mutants` takes the whole list or one `--case`; a part is run in a clone of the final head whose `mutants.txt` holds that part alone (script to write: `mutants-parts.sh`), with the machine alone, a part at a time.
- Digests: `NOTES/tools-main-pc/digests.sh` with `digests-v5.table`, plus a table of my own for the changed runs of `limits` (E = 1, 183, 214; E = 215 refused) and the new rows of version 5.

## Not verified

Nothing has been run at `86da5baa` or later yet: both batches wait for a slot.
