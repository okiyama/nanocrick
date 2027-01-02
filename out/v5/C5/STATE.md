# C5, the closing of rules version 5: state

Worktree `~/projects/nanocrick-v5`, branch `cc/v5`. Not pushed. Scripts of the closing: this directory. Logs: `~/projects/nanocrick-v5/target/c5/` (worktree) and `~/projects/cy-scratch/c5.zBDt/logs/` (scratch clones).

**How I work.** The worktree changes only at commits. Edits and red runs are made in the scratch clone `~/projects/cy-scratch/c5.zBDt/dev` (a clone of `cc/v5` with its own `target/`), plants in `~/projects/cy-scratch/c5.zBDt/plant` (same head, the plants of `plants-A.py` applied and switched on by `PLANT=NAME`, never committed), so that a run waiting for a slot never meets a half-edited tree. Finished commits go to the worktree with `git -C ~/projects/nanocrick-v5 pull --ff-only ~/projects/cy-scratch/c5.zBDt/dev cc/v5`, then `cargo test --no-run` there. The shared slots are slow tonight (a turn every 40 to 80 minutes), so jobs are packed: one slot, several tests.

## Heads

- Worktree `cc/v5`: `86da5baa` = merge of `cc/v5-suites` (`fb17d0e4`) into `e09a6038`. One conflict (`tests/proof-evidence/mutants.rs`, a comment), settled to the suites' side; the file equals the lane's byte for byte. In shared slots at this head: `--lib proof::` 636 passed; `proof-matrix` 129; `alloc` 8; `proof-compare` 225; `proof-evidence` 123; `proof-kill` 20; none failed (`target/c5/A1-1.log`, `A1r-1.log`, `A1r-2.log`).
- Scratch clone `dev` (not yet in the worktree), on top of `86da5baa`:
  - `df37ecae` design: five pinned digests (m3 finding 1)
  - `6e0e6ff8` design §12.4 *What the README shows* and the open lines PROOF-688, -689, -690
  - `4ab7a617` tests: `tests/proof-matrix/readme.rs` (PROOF-688), the number of mutants on two pages (PROOF-690), a life beside the missing record (PROOF-687, m2 findings 1 and 3), eight and nine misses (PROOF-686, m2 finding 2)
  - `44338844` test: V29 at terms of 1, 8 and 3,660 days, versions 4 and 5 (the coordinator's carried finding C4 of `NOTES/out/v4/whole/PLANTS-main-pc.md`)
  - `10d2e11a` design §12.2: *Runs of rules version 5* and the cost of the fourth operator
  - `51f4bcac` test: the ignored timing test of `proof-measure` (three operators and four)
  - uncommitted in the tree: `docs-A.patch` applied (README, BREAKS: turn PROOF-688 and -690 green); the failing test of H-9 in `tests/proof-compare.rs`; and, once `h9.job` has run, `h9-fix.patch` applied (`src/proof/compare_cmd.rs`)
- Patches beside the clones (`~/projects/cy-scratch/c5.zBDt/`): `docs-A.patch` (applied), `h9-fix.patch`, `proof-689-test.patch` (the test of the RESULTS sections; for Part B, with the section), `hunt/entries-*.md` (the fifteen entries for `BREAKS.md`, B-112 to B-126; `FIXCOMMIT` in B-120 stands for the fix's commit).
- Clone `rep` at `51f4bcac` with release programs (`card-year`, `nc-rust`, `nc-ingest`, `nc-datagen`) for the hunt's reproductions. Clone `plant` at `44338844` with the four code plants, built.

## The coordinator's two later tasks

1. **C4** (V29 and terms above 7 days): test extended and committed (`44338844`); red under the plant C4 is owed (`plants-A.job`).
2. **The break hunt**: see `HUNT-CHECK.md`. Fifteen entries B-112 to B-126; H-9 fixed (test first), H-11 and the rest open; README *Open breaks* gets them; run abort reproductions under `ulimit -c 0`.

## Seen so far

- `red-1` (dev, before the page edits): README test red for a fault of the test (the page writes `…` within a line, twice; the matcher now reads that and §12.4 says so); the number of mutants red as meant; the tests of PROOF-687 and -686 green (red under plants is owed).
- `r2` (README red then green) was killed by its slot's ten minutes under a load of 40 to 54: the README test alone did not finish. It gives 23 commands in a debug build (a kill run of January, two comparisons at every epoch). It took 237 s under a load of 16 to 22 (`red-1`, stopped at its first finding then). **Open question for the inspector's page: its cost in the gate's leg 7; measure it with the machine alone.**

## Running or waiting (shared slots; at most two of mine)

- `h9.job` (dev): the test of H-9 red, then `h9-fix.patch`, then green with its neighbours. Log `logs/h9.log`.
- `hunt-cy.job` (rep): the reproductions H-9 to H-14 at `51f4bcac`. Log `logs/hunt-cy.log`.

## Next jobs, in this order (scripts here)

1. `hunt-engine.job rep` (H-1 to H-6, short) and `plants-A.job plant plants-A.list` (C4, RUN-SILENT-BESIDE-A-LIFE, NO-CAP, CAP-2): both short.
2. `readme-green.job dev`: the two page tests over the corrected pages. If it does not finish in a slot, run it with the machine alone.
3. `plants-A-pages.sh dev` after the pages are committed (needs clean pages; three README runs: split, or machine alone).

## Then (Part A)

- Commits in dev, in this order: the H-9 test (red), the H-9 fix, the pages of `docs-A.patch` with PROOF-688 and -690 set `[x]`, the fifteen entries in `BREAKS.md` (B-120 with the fix's hash) with the README's *Open breaks*.
- `proof-evidence` once in a slot over the new `BREAKS.md` (its form is tested there).
- Pull into the worktree, build, and one line to the coordinator (`SendMessage`; its schema must be loaded with `ToolSearch`).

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

## Added 05:20 (2027-01-02)

- **Part A is done** at `cc/v5` = `0d9cb9ac` (worktree; debug test build green, `target/c5/build-A2.log`). The coordinator has the line and answered: no merge of `cc/v5-change` yet (head was `e3b990ee` at 05:15 and is not final); H-11 open and PROOF-689 open are right.
- **Core dumps.** Every run that aborts on purpose, and every run of `proof-evidence` or of a whole leg (`tests/proof-evidence/external.rs:564` kills a shell with SEGV), goes under `prlimit --core=1:1` (inherited by cargo and its tests). A limit of 0 does not help. One sentence about it belongs in README's or RESULTS' notes on this machine if a place fits, else in `FOR-INSPECTOR.md`. My `proof-evidence` runs of 03:0x (slot) and 05:05 (pages.job) each left a dump of a shell of about 470 KB in `C:\Users\Julian\AppData\Local\Temp\wsl-crashes`; I cannot tell them from other lanes' by name and left them.
- Plants of Part A, all as expected (`logs/j12.log`, `logs/pages.log`): C4, RUN-SILENT-BESIDE-A-LIFE, NO-CAP, CAP-2 red, the same tests green without a plant; P08 (two README digests exchanged) red by the README test at three commands and green by the older test of the five pins; P09 red; the two count plants red. (The first P08 run also changed a line that holds `@`, a fault of the plant's placeholder, corrected in the script.)
- With the machine alone at `0d9cb9ac` (dev clone, same tree): `readme::` 3 passed in 277 s; `proof-evidence` 124 passed, 6 ignored.
- **Waiting with the machine alone:** `prepA.job ~/projects/nanocrick-v5` (digests of the small sets, the changed runs of `limits`, a trial of the timing test, gate legs 7 to 9), output `target/c5/prepA/` and `target/c5/prepA.out`. Nothing of it counts.
- For Part B: `proof-689-test.patch` (apply in the worktree's clone, commit red, then the RESULTS section); the mutants run in the four parts the ignored tests of `tests/proof-evidence/mutants.rs` give (payments + 2, version 3 + 3 checks, version 4, version 5) do **not** cover the whole list of 153: decide between `card-year attack mutants` over the whole list and parts cut by `mutants-parts.py`.
- Dev is one commit ahead of the worktree: `1174a90b` (the ignored test `the_mutants_that_stood_before_rules_version_3_are_killed`; with the three others it makes the whole list runnable in parts). `mutants-run.sh WORKTREE [SIZE]` and `mutants-tally.py` run and tally the list in 7 parts of at most 26. A trial of one mutant (`M-EDGE-ADDRESS`) waits with the machine alone (`logs/mutant-trial.log`); pull `1174a90b` into the worktree when it has passed.
- Part B reading done: `P5d/INSPECT.md` findings 6 and 8 and §7; `P5d/FIXES.md` *For the closing* gives the smallest corrections (finding 6: three places in `judge.rs`, F45 needs a clause in SWITCH-046 first; finding 8: a sentence in PROOF-1304 and in the table of proof-design §9.7, no change of the program; §9.7 row N3 lacks "but for the run tag"; `tiers.rs:34` keeps its name). `readme-m3.patch` applies after the join; the README paragraph near line 182 is to be written by hand.

## Added 06:45 (2027-01-02)

- **Worktree `cc/v5` = `781ad471`** (= dev). After `0d9cb9ac`: `1174a90b` (the part test of the first 52 mutants), `d7de84bd` (design §13: what the suites run of version 5; the rows on `change`, the topology of a comparison and the cost of the fourth operator wait for the merge), `781ad471` (the timing test prints whole numbers).
- **`prepA` with the machine alone at `0d9cb9ac`** (`target/c5/prepA/`; trial, counts for nothing): digests of all small sets and fixtures SAME, kills 7 (slice, expiry, limits, January at 5) and 3, 4 (limits) SAME, every `check` 0 violations and `compare --epochs all` equal; January at version 5 gives `5cfcc77cd61fce569c26c4d9eb2a1c3ca89e52335fef770e36608f5cca8d8ab7` (82,358? records not read off; unrecorded before). Changed `limits` at E = 1, 183, 214: digest of `limits`; E = 215: exit 64, `CARD-E-VERSION`, no file changed. Gate legs 7 to 9: leg 7 **RED, 3,680 passed, 1 failed, 22 ignored**: `proof::scan::tests::no_source_file_of_either_package_holds_anything_the_house_rules_forbid` found `f64` and `1e6` in my timing test (`tests/proof-measure.rs`); corrected in `781ad471`; the scan alone waits for a slot (`target/c5/A3-1.log`). `settle` at release 208 passed; ants 63, petri 103 passed.
- Trial of the timing test (release, machine alone, load about 2): the three operators spend about 48 ms over the 748,253 records of `year` at version 4 (64 ns a record), `card.limit` 6 ms more with no limit and about 9 ms with limits; a whole run in memory about 17 s. **Trial numbers, not for RESULTS.**
- The mutant trial (`M-EDGE-ADDRESS` by the new part test) runs with the machine alone in dev (`logs/mutant-trial.log`).
- 07:07: the mutant trial passed in dev at `781ad471` (`M-EDGE-ADDRESS killed`, test ok in 1,520 s: **about 24 minutes of every part are the fast tier over the scratch copy**). So the list runs in **4 parts** (`mutants-run.sh WORKTREE 52`: 52, 38, 24, 39), about 4 h 10 min of turns with the machine alone, and not in 7.
- 07:07: queued with the machine alone: the years at `781ad471` (versions 2, 3, 4 against their digests; version 5 new, with oracle and 25 kills), log `target/c5/prepA/years.log`. The source scan at `781ad471` waits for a shared slot (`target/c5/A3-1.log`).
- `FOR-INSPECTOR.md` holds Part A (difference by area, decisions, what no test holds, plants, runs, the note on dumps); §7 is for Part B.
- Trial merge of `cc/v5-change` at `e3b990ee` (`git merge-tree`, no tree touched): clean, 35 files, +3,651 −85; after it `proof-specs.md` has 1,121 lines, no id twice, and one open line, PROOF-689.
- 08:23: the years at `781ad471` with the machine alone (trial; `target/c5/prepA/years.log`): versions 2, 3, 4 SAME as pinned (about 3 min each); version 5 new `63cb15d3582bf0af50a082dcb867edf49e0ae660a5da5f76aadb096df7b9bbcd`, `check` 0 violations, `compare --epochs all` 367 epochs equal, the same digest after the 25 kills of seed 7. The whole job took 20 min.
- 08:23: the source scan at `781ad471` in a shared slot: 23 passed (`target/c5/A3-1.log`). Nothing of mine waits or runs now.

## Part B (started 08:27, 2027-01-02, on the coordinator's word: merge `e3b990ee`)

- **Worktree `cc/v5` = `bbb999cf`** (= dev): `6ef9e647` merge of `cc/v5-change` (`e3b990ee`, no conflict); `b3911424` docs (§9.7 row N3 "but for `WORLD.run_tag`"; finding 8: a life whose stop is reached writes no line, in PROOF-1304 and §9.7); `bbb999cf` the mutant `M-LIMIT-CHAIN-OF-THE-MANIFEST` names the test of PROOF-1303 in `proof-change` (list and `killer()`). Debug tests and release built (`target/c5/build-B1*.log`).
- **Finding 6 of P5d is not corrected** (decision): F3 (SWITCH-026, "the first life with R = 5": `is_cut` accepts any life with version 5 killed in the restore of E), F19 and F45 (no line asks). A test for F3 needs a run with two killed lives of version 5 and their evidence; not made. Goes to FOR-INSPECTOR under decisions and under what no test holds. `readme-m3.patch` no longer applies (my README commit took the same lines); its three changes are written by hand with the README.
- **Running, detached: `partB.job`** (log `target/c5/B/partB.txt`, `partB.out`): (a) one turn alone in the worktree: digests small, changed runs, years, year 5, timing of the operators (`target/c5/B/*.log`); (b) six turns in the clone `rep` at the same head: `attack kills|matrix|invariants|oracle|determinism|change --scale release --record` (`suite-*.log`; the rows as `results-rows.diff`); (c) `mutants-run.sh` 4 parts (`target/c5/mutants/`). Do not move the worktree's head while it runs: commit in dev only.
- **Then:** README (draft `README-v5-draft.md`), RESULTS section + rows, `proof-689-test.patch` (red first), PROOF-689 `[x]`, design §13 rows (change, topology of a comparison, cost of the fourth operator), BREAKS *Surviving mutants* + README sentence from the mutant run; pull into the worktree; the whole gate last from `cargo clean` with the machine alone under `prlimit --core=1:1` (`gate.sh WORKTREE target/c5/gate`); FOR-INSPECTOR §7; hand back. If the coordinator sends one test-only commit of the change lane, merge it before the gate.
- 08:29: dev `dbce017d`: README section on version 5 written (not yet in the worktree; the README test not yet run on it). Left for the README: the paragraph *What was run* (table row of the new revision, `change` has a row, the mutants sentence).

## HAND-OVER (2027-01-02, 08:50; stopped on the coordinator's word, not for context)

**Head.** Worktree `~/projects/nanocrick-v5`, branch `cc/v5` = **`bbb999cf`**, clean, debug tests and release built. It holds the merge of `cc/v5-change` at `e3b990ee` (`6ef9e647`), `b3911424` (docs: §9.7 row N3, finding 8) and `bbb999cf` (mutant retarget). **One commit more waits in the scratch clone** `~/projects/cy-scratch/c5.zBDt/dev` (branch `cc/v5` = `dbce017d`, clean): the README's section on rules version 5. It was never built against or tested (README test PROOF-688 not run on it). Pull it only when `partB.job` has ended: `git -C ~/projects/nanocrick-v5 pull --ff-only ~/projects/cy-scratch/c5.zBDt/dev cc/v5`.

**Done of Part B.** The merge; the N3 row; finding 8 (sentence in PROOF-1304 and §9.7; no program change); `M-LIMIT-CHAIN-OF-THE-MANIFEST` names `proof-change a_life_of_the_version_before_has_three_operators_and_one_of_version_5_has_four` (list and `killer()`; whether that test kills it is seen only in mutant part 3, the version 5 part); README section (in dev only). **Decided and not done:** finding 6 of P5d stays uncorrected (see the Part B section above); `readme-m3.patch` does not apply any more, its three changes are in the README commit except the sentence of *What was run*.

**Still running, needs no agent: `partB.job`** (started 08:27 detached; `pgrep -f C5/partB.job`; script `out/v5/C5/partB.job`). Progress: `~/projects/nanocrick-v5/target/c5/B/partB.txt`; it ends with the line `partB end`. All at code head `bbb999cf`, each turn with the machine alone under `prlimit --core=1:1`:
- (a) `target/c5/B/digests.log`, `years.log`, `year5.log`: each must end `DIGESTS ALL-SAME-OR-NEW`, every row `SAME` except `rules5` and `year-rules5` `NEW` (trial values at `781ad471`: `5cfcc77c…8ab7` and `63cb15d3…bbcd`; they should come again), every `check` 0 violations and `compare` equal. `changed.log`: last line `CHANGED AS-EXPECTED` (E = 1, 183, 214 give `a06ff7ac…3142`; 215 exit 64). `fourth.log`: six table lines (versions 4, "5, no limits", 5; two rounds) and `test result: ok`.
- (b) `target/c5/B/suite-<kills|matrix|invariants|oracle|determinism|change>.log`, run in the clone `~/projects/cy-scratch/c5.zBDt/rep` (reset to `bbb999cf`, release built there; `rep-build.log`): each should print `suite <name>, scale release: passed` and `suite <name> exit 0`. Their rows are appended to the clone's `gym/card-year/RESULTS.md`; the difference is written to `target/c5/B/results-rows.diff` (expect 6 rows).
- (c) the mutant list, 4 parts: `target/c5/mutants/part-<n>.log`, `run.txt`; at the end `mutants-tally.py` prints the tally over 153 (killed / killed by a hang / killed elsewhere / survived / broken / not run). About 4 h 10 min of turns. A part that failed is run again by starting `bash out/v5/C5/mutants-run.sh ~/projects/nanocrick-v5 52` (it skips parts that have a `.done` file; remove the `.done` of the part to repeat).
Do not move the worktree's head or leave uncommitted files in it while (c) runs: each part copies the tree.

**Left, in order** (work in the clone `dev`, pull into the worktree by fast-forward when `partB.job` has ended):
1. RESULTS.md, new section `## Runs of rules version 5` before `## Attack runs`, shaped as *Runs of rules version 4* (draft `RESULTS-v5-draft.md`): rows from `digests.log`/`years.log`/`year5.log` (records, epochs, refused = `DECLINED_LIMIT` of the `responses` line, expired, fees, digest; revision `bbb999cfface`), a sentence on the changed runs from `changed.log`, and `### The fourth operator` from `fourth.log` (state the loads it prints; other sessions may have been compiling). Then the six rows of `results-rows.diff` into *Attack runs*.
2. `git apply ~/projects/cy-scratch/c5.zBDt/proof-689-test.patch` (test of PROOF-689 in `tests/proof-matrix/readme.rs`; commit it red before the section if the order can be kept, else say so), then mark PROOF-689 `[x]` in `proof-specs.md`.
3. README, paragraph *What was run* (about line 133): a table row for revision `bbb999cfface` on the reference machine (`release`: the six suites); replace "No row is of the card year's pipeline or of the oracle as they are here…" (the new rows are) and say that `change` has a row at `release` alone; the sentence on `mutants` from the tally. BREAKS.md *Surviving mutants*: the paragraph "The list has held 153 since…" with the tally's own figures (PROOF-690 pins the number 153 in both).
4. Design `proof-design.md` §13.2, row "The cost of the fourth operator | **Not measured**…": say where it is measured (RESULTS, by the ignored timing test) and that `measure` runs no stream of version 5.
5. Check the docs: with the machine alone, `cargo test -p nc-gym-card --test proof-matrix readme::` (about 4 to 5 min; PROOF-688 replays every README command, PROOF-689 holds RESULTS) and `cargo test -p nc-gym-card --test proof-evidence` (forms of BREAKS and RESULTS, PROOF-690), both under `prlimit --core=1:1`.
6. If the coordinator sends a test-only commit of `cc/v5-change` (soak of PROOF-1303), merge it (merge commit) before the gate; the mutant parts are not run again for it; say so in FOR-INSPECTOR.
7. **The whole gate last**, at the final head, clean build, machine alone: `cd ~/projects/nanocrick-v5 && cargo clean && flock ~/projects/turnstile.lock flock ~/projects/machine.lock prlimit --core=1:1 bash ~/projects/nanocrick-notes/tools-27-dec/gate.sh ~/projects/nanocrick-v5 ~/projects/nanocrick-v5/target/c5/gate` (nine legs; `summary.txt` in the log directory; note the last line of `~/projects/clock.log` before and after, the head and `git status --short`). Leg 7 at the change lane's own head: 3,684 passed, 0 failed, 19 ignored; here more tests exist. A lone crash or timing failure is run again once alone and reported either way.
8. `FOR-INSPECTOR.md` §7 (Part B): the merge; finding 6 not corrected (F3: SWITCH-026 is `[x]` and `is_cut` in `src/proof/change/judge.rs` accepts any life of version 5 killed in the restore of E, not only the first; smallest corrections in `P5d/FIXES.md`); finding 8; the retarget and what part 3 showed; RUN-210's default-partition clause still without a test; the docs commits after the mutant run's head are docs and one test (PROOF-689), so the list was not run again; the suites' rows were made in a clone of the same head. Update §1 (counts of the difference) and §5.
9. The final report to the coordinator (facts only; list in the brief).

**What does not count** and is run again (or was, by `partB.job`) at the final head: everything under `target/c5/prepA/` and the trials named above (digests, years, legs 7 to 9 at `0d9cb9ac`/`781ad471`, the one-mutant trial). The runs of `partB.job` count for the digests, the suites' rows, the timing and the mutants (code head `bbb999cf`; later commits are docs and tests only, if that stays so). The gate has not been run at all at a Part B head.

**Not verified in the README commit `dbce017d`:** that its text passes the README test; the sentence that `--rules-version 5` gives "500 accounts in 1,000 a limit of 10 to 40 requests, set in the third and fourth week" is read from `LimitParams::default` (first day 14, spread 14), and "changed at the first savepoint, at one in July and at the last one before its first limit" from `src/proof/change/runs.rs`.
