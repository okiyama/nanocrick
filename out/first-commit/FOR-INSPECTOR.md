# For the inspector: `cc/first-commit`, the repair of B-072, bound for `main`

You have no context and need none but this page. Rules: `/home/julian/Projects/nanocrick-notes/RULES-28-dec.md`, then
`AGENTS.md` in the worktree. No verdict is given here, and none is suggested.

- Worktree `/home/julian/Projects/nanocrick-first-commit`, branch `cc/first-commit`, head **`5606978`**.
- **Later commits:** `d3ca579` and `401ed9c` answer `INSPECT.md` (texts and tests in `nanocrick-core`, no engine code).
  The gate below was run before them, at `5606978`; after them `cargo test -p nanocrick-core` ran (`fixes/core-tests.log`).
- Base: `18e4c5e`. `main` has since gained two commits that touch only `AGENTS.md` (one line) and `docs/lid/workflow.md`;
  they are not in the lane and cannot conflict with it.
- The change in one sentence: when the store does not know what the older savepoint image holds, a commit writes the
  whole new image to `B.x.tmp`, syncs it, renames it over `B.x` and syncs the directory, where it used to cut `B.x` to
  0 bytes and rewrite it.
- Why: `docs/intent/core/state/decisions/first-commit-after-restore.md`.

## What Julian has already ruled (not open)

1. The repair is taken. 2. A restart that needs room for a third image is accepted. 3. That a later directory sync covers
a failed one is relied on, provided the claim names the file systems and nothing unmeasured is called guaranteed.
4. `CommitStats::truncated` may go.

## Commits

| Commit | What | Read by an inspector |
|---|---|---|
| `96926b4` | Wording of `NC-CORE-RT-083`; three documents; a passenger from the card-year line | no matter of this repair |
| `e45e483` .. `a16f3ca` | Design, lines, tests, engine, card year | yes, `out/prop-first-commit/INSPECT.md`, first line "DO NOT MERGE" for findings 0a and 0b |
| `fbdc04a` | `gym/card-year/tests/proof-sim.rs`: 34 crash cases become `15 + 17` (finding 0a) | **no** |
| `b2429ab` | Same file: the test of `NC-GYM-CARD-PROOF-486` runs on the logs of two real restarts, not on a hand-written log of the old commit (finding 0b) | **no** |
| `c2087f2` | Same test: also tells a header two epochs back from its neighbours | **no** |
| `b69d67b` | HLD, state LLD §5, §5.1, §9, the decision's *Limits* and *Consequences*, one sentence of the ants LLD | **no** |
| `fbea62d` | `CHANGELOG.md`, `README.md`, `RELEASE.md`, `crates/nanocrick/README.md`, rustdoc in `savepoint.rs` and `pipeline/mod.rs`; one test in `storage.rs` renamed | **no** |
| `5606978` | One line of `crates/nanocrick-dst/RESULTS.md`, appended by the 1,000-case run | **no** |

Files named `out/...` are under `/home/julian/Projects/nanocrick-notes/`.

## What the earlier inspection asked for

- **0a** (blocking): the stale count of crash cases. `fbdc04a`.
- **0b** (blocking): the predictor's test fed it the commit that no longer exists. `b2429ab`, `c2087f2`. The lane planted
  five defects in the predictor and says each fails the new test (`out/prop-first-commit/REPORT.md`, evidence in
  `evidence/finish/`). Not repeated by the author of this page.
- `proof-sim` to its end without a failure. See the gate below.
- Say which file systems the claim about a loss of power covers, in the README or the HLD. `b69d67b`, `fbea62d`.
- Finding 1, one conflict with the card-year line: left for that merge, `out/first-commit/CARD-YEAR-FOLLOWUP.md`.

## What to attack

1. **The three test commits.** Does the 486 test derive what it expects independently of the predictor it tests?
   `installed()` and `is_header_in_place()` in `proof-sim.rs` give the expected survivor: would they be wrong in the same
   way as `predicted_survivor`? Is `15 + 17` the number of storage calls of the engine, or only the number that passes?
   Plant a defect of your own.
2. **A sentence that claims too much.** Every sentence about a loss of power should be conditional, name the same file
   systems and say what kind of evidence there is. Places: `CHANGELOG.md` (entry "A savepoint image of unknown content"),
   `README.md` and `RELEASE.md`, `crates/nanocrick/README.md`, HLD (the savepoint text, the goal *Crash safety*, the row
   *Savepoint atomicity*), `state-design.md` §5, §5.1, §9, the rustdoc of `Store`. Look for one that was missed.
3. **The table *Where the model is assumed*** (`state-design.md` §5.1). It rests on general knowledge of the kernel and
   says so. Is a row wrong? btrfs is the one the notes were least sure of.
4. **The statements about a host**, each seen on this machine (`out/first-commit/restart-probe.log`; the programs are
   beside it): the restart without room; mode, symbolic link, hard link; the bind-mounted image. Not seen: that the
   *owner* is reset, and the two creation commits after a migrating restore on a full disk.
5. **Is a requirement line now too strong?** No line was changed. `NC-CORE-STATE-138` speaks "under the loss model of
   §5.1". Is that enough under ruling 3, or should the line name the assumption?
6. **The engine change itself**, 30 lines: `git diff 18e4c5e HEAD -- crates/nanocrick-core/src/savepoint.rs`. Is there a
   path on which `B.a` or `B.b` is opened for writing without a completed commit to the other file in this process?
7. **The merge message**, `out/first-commit/MERGE-MESSAGE.md`: is anything missing that a consumer must change?

## Commands

```sh
export PATH="$HOME/.cargo/bin:$PATH" CARGO_BUILD_JOBS=6; cd /home/julian/Projects/nanocrick-first-commit
L="flock /home/julian/Projects/machine.lock"
git diff a16f3ca c2087f2                       # the three test commits
git diff c2087f2 HEAD                          # the texts
git diff c2087f2 HEAD -- 'crates/*/src' | grep '^[+-]' | grep -v '^[+-] *///'    # only file headers: no code changed
$L cargo test -p nanocrick-core --test power_cut --test commit_form --test storage --test commit
$L cargo test -p nc-gym-card --test proof-sim the_survivor_in_a_restarted_run
$L cargo test -p nc-gym-card --test proof-sim restarted_run
$L cargo test -p nanocrick-dst
```

To see the break, put the lane's tests over the old engine, in a clone of your own:

```sh
git clone --shared /home/julian/Projects/nanocrick $SCRATCH/old && cd $SCRATCH/old && git checkout 18e4c5e
W=/home/julian/Projects/nanocrick-first-commit/crates/nanocrick-core/tests
cp $W/power_cut.rs $W/commit_form.rs crates/nanocrick-core/tests/; cp $W/common/* crates/nanocrick-core/tests/common/
$L cargo test -p nanocrick-core --test power_cut --test commit_form --no-fail-fast
```

What the author saw: 5 of 11 fail there, among the messages "no image is left: NC-E-SAVEPOINT-INVALID"; all 11 pass at
the head (`out/first-commit/b072-repro.log`).

## The gate at the head

Logs in `out/first-commit/gate/`, all at `5606978`, native Linux, cargo 1.101.0 unless said. `cobc` is not installed.

| Leg | Result | What it leaves out |
|---|---|---|
| 1 workspace | **fail**: 2,901 passed, 1 failed, 13 ignored | the known mutants test, below |
| 2 CLI, `fault-inject` | pass, 42 | |
| 3 quickstart | pass | |
| 4 `nanocrick-dst` | pass, 45 | |
| 5 conformance, layout | pass, 49 | GnuCOBOL side: **unavailable** |
| 6 gym-fraud | pass, 25 | |
| 7 card year, oracle | **fail**: 2,268 passed, 1 failed, 9 ignored | the same mutants test |
| 8 ants | pass, 63 | the 3 window tests are **unavailable**, although cargo prints `ok`: `Xvfb` is not installed and they return at once (`13-unavailable.log`) |
| 9 petri | pass, 103 | 3 of the 6 window tests are **unavailable**: two want `Xvfb`, one `NC_ZOO_DESKTOP=1` on a desktop |
| Long simulation, 1,000 cases | pass, 0 mismatches | |
| Packaging dry run | pass, exit 0 | |
| wasm32 build | pass, in leg 1 (`wasm_build` of `nanocrick` and `nanocrick-core`) | |
| `proof-sim`, whole target | pass, 120 of 120, 2 ignored (scales `release` and `long`), twice: in legs 1 and 7 | |
| Mutants test on cargo 1.99.1 | pass, 1 of 1 (`12-mutants-1.99.1.log`) | |

The one failure is `mutants::the_real_cargo_builds_each_mutant_and_none_answers_for_another` (`proof-evidence`), in both
legs. Its cause is cargo 1.100 and later (`out/gate-27-dec/MUTANTS.md`), and its repair is not on `main`.

## Not verified by anyone

- No power was cut on a device, and no file system was made to fail a sync.
- GnuCOBOL (`cobc`) is not installed: the COBOL side of the layout cross-check did not run. `cargo miri` was not run.
- `murmuration` and `quantum-bio` are not on this machine: whether either reads `CommitStats::truncated` is unknown.
