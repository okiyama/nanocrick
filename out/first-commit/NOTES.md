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
