# Dispatch: payments lane `world-check`

Read `~/projects/card-year-run/briefs/pay-lane.md` first (it sends you to `lane-rules.md`), then
`~/projects/card-year-run/briefs/pay/tests-affected.md`. Both bind you.

**Worktree** `~/projects/nanocrick-pay-world-check`, **branch** `cc/pay-world-check`. It starts at the skeleton commit of
rules version 2: every signature the designs declare exists; version 1 behaves as before; the version 2 bodies of
other lanes are `todo!()`.

**Your files:** those whose first line says `// lane: world-check` — precisely: the files of world-check, plus new files in your own module directories and test files.

**What you build:** the stream checker for rules version 2: the properties W17 and W18, PAYMENT records in the existing properties, and an unknown rules version.

**Requirement lines** (ids are written `NC-GYM-CARD-<leaf>-...`; "reworded" lines exist since version 1 and their
tests exist: adapt those tests to the new wording with the smallest change):
- world leaf (`docs/intent/gym/card-year/world/world-specs.md`): WORLD-109, 113, 121, 123, 128, 223, 225 (reworded); 281 to 286; 312

**Design behind them:** `docs/intent/gym/card-year/world/world-design.md` §7 (the stream checker). The parent `docs/intent/gym/card-year/card-year-design.md` gives the whole picture in two pages.

**Particular to this lane:**
- At version 1 a record of kind 5 is what it is today (an unknown kind), and every existing verdict on every existing stream stays the same.
- WORLD-312: an unknown rules version is judged by version 1's kinds and slot plan.

**Order of work:** tests first for every line (failing on an assertion or a `todo!()`, never on a compile error),
then **STOP 1** with the reply the lane rules ask for (at most 250 words). A zero-context inspector reads your
tests before you write code. After my go: the code, a commit on your branch, **STOP 2**.
