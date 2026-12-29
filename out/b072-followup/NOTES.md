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

## Third round (the loss outlives the run; after INSPECT-2.md)

- Heads: `cc/first-commit-limits` `743265c3`, `cc/b072-followup` `a6405c55`. Documents only.
- `probe-restarts.log` (source `probe-restarts.rs.txt`): 18 chains of runs after the failed directory sync, then a run of six
  commits cut after each call. A chain that ends on `sp.b`, which has no name on the disk, loses at commits 3 and 5 of the
  next run (up to four such runs in a row, and after starts that commit nothing). One that ends on `sp.a` loses nowhere, and
  `sp.b` has its name again.
- New there: a kill after the first `sync_data` or the header write of a losing commit leaves no valid image on the disk. Every
  cut from the kill to the rename of the next run's first commit loses both.
- Reasoning, not run: more than four runs; the migrating restore (read in `Store::commit` and state LLD §6); a power cut that
  takes the nameless file and leaves the other.
- What a case would take: a fourth case whose second run stops at its second commit (`stop_at`) and whose third run is cut. The
  third run has four commits on `hostile-short`, so it sees the third commit only, and the minimum of five needs a value per
  case. A line, a table row, the floor of `loses-both-images` from 1 to 2, a subject that stops after one commit and must
  lose nothing. Under a second at `fast` in a release build.
