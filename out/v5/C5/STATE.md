# C5, the closing of rules version 5: state

Worktree `~/projects/nanocrick-v5`, branch `cc/v5`. Not pushed. Scripts of the closing: this directory. Logs: `~/projects/nanocrick-v5/target/c5/` (worktree) and `~/projects/cy-scratch/c5.zBDt/logs/` (scratch clones).

**How I work.** The worktree changes only at commits. Edits and red runs are made in the scratch clone `~/projects/cy-scratch/c5.zBDt/dev` (a clone of `cc/v5` with its own `target/`), plants in `~/projects/cy-scratch/c5.zBDt/plant` (same head, the plants of `plants-A.py` applied and switched on by `PLANT=NAME`, never committed), so that a run waiting for a slot never meets a half-edited tree. Finished commits go to the worktree with `git -C ~/projects/nanocrick-v5 pull --ff-only ~/projects/cy-scratch/c5.zBDt/dev cc/v5`, then `cargo test --no-run` there. The shared slots are slow tonight (a turn every 40 to 80 minutes), so jobs are packed: one slot, several tests.

## Heads

- Worktree `cc/v5`: `86da5baa` = merge of `cc/v5-suites` (`fb17d0e4`) into `e09a6038`. One conflict (`tests/proof-evidence/mutants.rs`, a comment), settled to the suites' side; the file equals the lane's byte for byte.
- Scratch clone `dev` (not yet in the worktree), on top of `86da5baa`:
  - `df37ecae` design: five pinned digests (m3 finding 1)
  - `6e0e6ff8` design §12.4 *What the README shows* and the open lines PROOF-688, -689, -690
  - `4ab7a617` tests: `tests/proof-matrix/readme.rs` (PROOF-688), the number of mutants on two pages (PROOF-690, in `tests/proof-evidence/mutants.rs`), a life beside the missing record (PROOF-687, m2 findings 1 and 3), eight and nine misses (PROOF-686, m2 finding 2)
  - `44338844` test: V29 at terms of 1, 8 and 3,660 days, versions 4 and 5 (the coordinator's carried finding C4 of `NOTES/out/v4/whole/PLANTS-main-pc.md`)
  - uncommitted: `tests/proof-measure.rs`, the ignored test `scale_long_the_operators_of_the_year_are_timed_with_three_operators_and_with_four` (the cost of the fourth operator); it needs its design text (§12.2, §13.2 row "The cost of the fourth operator") before its commit
- Set aside in `~/projects/cy-scratch/c5.zBDt/docs-A.patch`: the README and BREAKS edits that turn PROOF-688 and -690 green (the job `r2.job` applies it after the red run).

## Seen so far

- `A1-1` (worktree, `86da5baa`, shared slot): `--lib proof::` 636 passed, 0 failed, 2 ignored.
- `red-1` (dev, shared slot, before the page edits): the README test red, but for a fault of the test (the page writes `…` within a line, twice; the matcher now reads that, design §12.4 says so); the number of mutants red as meant (README has no such sentence); the two tests of PROOF-687 and the test of PROOF-686 green (they hold behaviour that stands; red under plants is owed).

## Running or waiting (shared slots; at most two of mine)

- `A1r` (worktree, `slots.sh`, list `A1-rest.list`): `proof-matrix`; then `alloc`, `proof-kill`, `proof-evidence`, `proof-compare`, at `86da5baa`. Logs `target/c5/A1r-<n>.log`.
- `r2` (dev, `r2.job`, log `logs/r2.log`): the README tests on the pages as they stand (red expected: `check` of `demo-change` before the run that finishes it), then `docs-A.patch` applied and the two page tests again (green expected). The job leaves the patch applied in dev.

## Open (Part A)

1. Read `r2`. If green after the patch: commit README and BREAKS in dev; mark PROOF-688 and -690 `[x]`; pull into the worktree; build.
2. Plants: `plants-A.job ~/projects/cy-scratch/c5.zBDt/plant plants-A.list` in a slot (C4, RUN-SILENT-BESIDE-A-LIFE, NO-CAP, CAP-2; the plant clone is built at `44338844`); `plants-A-pages.sh dev` after the pages are committed (it needs clean pages; its README runs take about four minutes each under load, so split it over two slots or run it with the machine alone).
3. Timing test: design text, commit, a trial at release in a slot (not counted).
4. `FOR-INSPECTOR.md`: begun? No. Material: `TODO-WALK.md`, the tests of the join's markers (in the hand-back of the research agent, summarised in `TODO-WALK.md` and in my notes), decisions (below).
5. One line to the coordinator when Part A is done.

## Blocked

- Part B waits for the coordinator's word on the final head of `cc/v5-change`.

## Part B, prepared

- Mutants: `mutants-parts.py LIST PARTS OUTDIR` cuts the list into parts of whole entries and checks their union (tried: 153 in 5 parts of at most 31). A part is run in a clone of the final head whose `mutants/mutants.txt` is that part (`attack mutants` reads the list from the working directory), with the machine alone, a part at a time.
- Digests: `digests-c5.sh WORKTREE TABLE` with `digests-small.table` (sets, fixtures, January at 3, 4, 5, kills), `digests-years.table` (the year at 2, 3, 4), `digests-year5.table` (the year at 5, judged, killed). The changed runs of `limits` (E = 1, 183, 214; 215 refused) still need a script once `cc/v5-change` is merged.
- Drafts: `README-v5-draft.md`, `RESULTS-v5-draft.md`.

## Decisions so far (for the inspector's page)

- The README guard is a replay of every `console` command in page order with the lines below it matched strictly (PROOF-688). It reports every stale command of one run. It subsumes "a digest tied to its command" (m3 findings 2, 3).
- PROOF-689 (sections of `RESULTS.md`): test and section come together in Part B; the line is `[ ]` until then.
- PROOF-690 pins the phrases "The list of `mutants` holds N" (README) and "The list has held N" (BREAKS, *Surviving mutants*).
- Numbers: PROOF-688, 689, 690 used; the change lane uses 692 to 694; free: PROOF-691, 695 to 699; B-112 free.
- The cost of the fourth operator is timed per operator inside the process (an ignored test of `proof-measure`), not as a difference of whole runs.
- For the inspector, not repaired: the plants B4 and O2 of version 4 (a hold ends up to a minute early) are caught only by hand-made table tests; the worked examples and `attack oracle` at `fast` stay green. Three plants in the allocation harness at four operators stay green; no line asks for more.

## Not verified

No run at `86da5baa` or later counts: all were in shared slots. The README test has not been green yet.
