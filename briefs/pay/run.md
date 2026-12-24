# Dispatch: payments lane `run`

Read `~/projects/card-year-run/briefs/pay-lane.md` first (it sends you to `lane-rules.md`), then
`~/projects/card-year-run/briefs/pay/tests-affected.md`. Both bind you.

**Worktree** `~/projects/nanocrick-pay-run`, **branch** `cc/pay-run`. It starts at the skeleton commit of
rules version 2: every signature the designs declare exists; version 1 behaves as before; the version 2 bodies of
other lanes are `todo!()`.

**Your files:** those whose first line says `// lane: ...` — precisely: the files of run-assemble and run-start (both are yours in this wave), plus new files in your own module directories and test files.

**What you build:** the rules version of a run: where it is read, who refuses an unknown one and when, and that a version 1 run is assembled exactly as today.

**Requirement lines** (ids are written `NC-GYM-CARD-<leaf>-...`; "reworded" lines exist since version 1 and their
tests exist: adapt those tests to the new wording with the smallest change):
- engine leaf (`docs/intent/gym/card-year/engine/engine-specs.md`): ENGINE-RUN-143 to 149; RUN-004, 011, 016, 019, 036 (reworded); ENGINE-OPS-048 (a pipeline test: a PAYMENT taken in is part of the next commit even when no TICK follows it)

**Design behind them:** `docs/intent/gym/card-year/engine/engine-design.md` §5 (§5.1 interface, §5.4 start and resume). The parent `docs/intent/gym/card-year/card-year-design.md` gives the whole picture in two pages.

**Particular to this lane:**
- `assemble` refuses whatever `run_constants` refuses (RUN-019, RUN-149); an unknown version is refused before the image lookup (RUN-148) and before RUN-011's check (RUN-145).
- RUN-147: a version 1 manifest and a version 2 manifest of the same parameters differ only in the line `rules_version` and the lines version 2 adds.
- The tests of ENGINE-OPS-048 need the operators of lane `ops` and are ignored until it lands (`#[ignore = "needs lane ops"]`).

**Order of work:** tests first for every line (failing on an assertion or a `todo!()`, never on a compile error),
then **STOP 1** with the reply the lane rules ask for (at most 250 words). A zero-context inspector reads your
tests before you write code. After my go: the code, a commit on your branch, **STOP 2**.
