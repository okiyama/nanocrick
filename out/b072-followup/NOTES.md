# b072-followup: running notes (29 December 2026, from 00:35)

Worktree `/home/julian/Projects/nanocrick-b072-followup`, branch `cc/b072-followup`, from `40f5ece7`.

## Claims of CARD-YEAR-FOLLOWUP.md against what was seen here

- "One text conflict": there were two, as the brief expected. *Decisions & Alternatives* (all ten rows kept), and
  "Several writers" in 12.2 (the line's side kept).
- The seven red tests of the merge: confirmed (`merged-unchanged.log`), and an eighth, `the_design_names_a_defective_...`,
  only because that run read the design after it had been changed here.
- The three texts of the merge: as the note has them, `{73, 74}` twice included.
- The third case: confirmed by a probe that does not use the judge (`third-case-calls.log`: each call of the second run and
  what the disk holds after a cut there). Call 73 is the first `sync_data` and 74 the header write of the third commit, both
  on `sp.a`; `sp.b` never has a name on the disk. After call 75 the image is whole again.
- 2,576 cases at `fast`: confirmed; `release` is 10,032.
- `SkipsClosingSync` "was not tried": it loses both images on the new engine, at two cuts of the commit after it, in the
  two cases of survival.
- NOT in the note: the counts of `kills`, `barriers`, `sim` and `power` changed too, so the comments and half-floors of
  those rows in `scale.rs` were stale. Taken from runs (`suites-at-c1132333/`), `sim` and `power` at `long` as well.
  Table in FOR-INSPECTOR.md.

## The imitation of the older engine

In the red run (new tests, old judge) the old judge says of `OverwritesInPlace` in the case `failed-sync`: `shows B-072 of
BREAKS.md`, and passes it. So the subject loses at exactly the calls the older engine lost at, by the older judge.

## Left for others

- `RESULTS.md`: rows for the new engine are due for `kills`, `barriers`, `sim`, `power` and `errors`, whose cases or
  evaluations changed. `matrix`, `invariants`, `oracle`, `determinism`,
  `engine` and `external` were run at `fast` and `release` (`rest/`); compare their case counts there with the rows of
  `e95ce48`. `mutants` was not run. All rows are of the old engine.
- `kills` at `long` keeps the floors computed from the older engine; its run takes about nine minutes.

## Runs

- Logs in the worktree under `target/b072/`. No suspend in the kernel log from 00:30 on.
- A first complete round of runs at `c1132333` was green (leg 2,483 / 0 / 17). The commits after it changed floors, comments
  and text; the round was run again at the final head.

## Second round (after INSPECT.md, from 03:50)

- B1 confirmed by a probe without the judge: both images are lost after the first `sync_data` and the header write of commits
  3 and 5 (stream of the case, 6 commits, 132 calls), 3 to 17 (17 commits) and 3 to 29 (30 commits, 524 calls), every second
  one, always on `sp.a`; `sp.b` never has a name on the disk. Beyond 30 commits: reasoning.
- B2: the range is the whole second run. Cost in a release build: 0.7 to 0.9 s for a whole case.
- New line 1161: the second run reaches the end of the stream over five commits or more. Without it a shorter stream would
  make the third case pass on the third commit alone.
- The plants E09, J11 and J02 were built in a clone in the scratch directory; outcomes in `plants-round2.log`.
- Final round at `6c4f36f7` (04:54 to 05:11, no suspend): `final/`; the logs of the earlier head are in `final-at-9889cea3/`.
  `sim`, `power`, `kills` and `barriers` were not run again: neither they nor the engine changed after `9889cea3`.
