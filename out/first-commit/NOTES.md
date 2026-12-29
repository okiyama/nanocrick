# first-commit: running notes (28 December 2026)

Worktree `/home/julian/Projects/nanocrick-first-commit`, branch `cc/first-commit`, started at `c2087f2`.
`main` is `36f6cafd` when this was written, one commit past the `17ac6a31` of the brief: both of its commits past
`18e4c5e` touch only `AGENTS.md` (one line) and `docs/lid/workflow.md`. Not merged into the lane.

## Own commits
- `b69d67b8` HLD, state LLD, decision, ants LLD. Text only.
- `fbea62d6` changelog, READMEs, RELEASE.md, rustdoc, one test renamed with its comment. No code line changed
  (`git diff c2087f2 HEAD -- 'crates/*/src' | grep '^[+-]' | grep -v '///'` prints only the file headers).

## What was seen (not only read)
- B-072: `b072-repro.log`. Tests `power_cut` and `commit_form` of the lane over the engine of `18e4c5e` (a clone in
  the scratchpad, tests copied in, `src` untouched): 5 of 11 fail, "no image is left: NC-E-SAVEPOINT-INVALID". Over
  `fbea62d6`: 11 pass.
- A restart on a full disk, room made again, mode / symlink / hard link, a bind-mounted image: `restart-probe.log`
  (`probe.sh`, `room.sh`, `ident.sh`, `probe-main.rs`). The bind mount was reasoning only until now: EBUSY, `NC-E-IO`.
  In `probe.sh` the step "room made (remount 5m)" failed to remount and shows nothing; `room.sh` replaces it.
- Trial merge into the card-year line: scratch clone, never pushed or committed anywhere else.
- `5606978` `crates/nanocrick-dst/RESULTS.md`, the line of the long simulation run. Final head; gate, packaging and the
  long run are at it.

## Gate at `5606978`
- Table in `FOR-INSPECTOR.md`, logs in `gate/`. Red in legs 1 and 7 for one test, the known mutants test on cargo 1.101;
  `12-mutants-1.99.1.log`: it passes on cargo 1.99.1. No suspend in the kernel log from 20:50 on.
- `13-unavailable.log`: ants, petri and conformance with `--nocapture`, to see which tests return without testing:
  3 window tests of ants, 3 of petri, and the GnuCOBOL side. In the gate logs they read `ok`.

## Trial merge into the card-year line
- `trial-merge/`: `cases-old-engine.log` (line unchanged), `trial.log` (merged: the three cases, then the whole leg),
  `cases-losing-commits-changed.log` (merged, `losing_commits` corrected). `attack errors --scale release` was not run on
  the merge (the lock was held by another run); `fast` ran as a test.

## After INSPECT.md
- `d3ca579`: B1, the non-blocking findings 1 to 5. Text, two tests, no engine code.
- Finding 5: `power_cut` has a migrating restore. `fixes/plants-migrating.patch`, `fixes/plants.log`: plant M1 (after a
  migrating restore the *other* image counts as known) turns the new case red, and nothing in `power_cut` but it and
  the test of the defective stores. The inspector's E3 (the *migrated* image counts as known) stays green there, and
  rightly: the image is then written in place at the second commit, every page of it, behind a completed first one, so no
  loss of power breaks `NC-CORE-STATE-138`. E3 breaks 021 and 051, which `commit_form` and `migration` test.
- A mapping was tried with a small Python program on ext4: after a rename over the path the mapping and the descriptor
  read the old bytes, the path the new ones.
- B2, run on both engines (`fixes/zz_restart_points.rs`, `fixes/restart-points.log`): a restart from epoch 2. First
  commit, old engine 11 calls with the in-place points, new engine 9 calls with the four creation points; a crash
  planned at a point of the other kind does not fire. The new kind of `order_violations` is in the tree's own test.
