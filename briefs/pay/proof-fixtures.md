# Dispatch: payments lane `proof-fixtures`

Read `~/projects/card-year-run/briefs/pay-lane.md` first (it sends you to `lane-rules.md`), then
`~/projects/card-year-run/briefs/pay/tests-affected.md`. Both bind you.

**Worktree** `~/projects/nanocrick-pay-proof-fixtures`, **branch** `cc/pay-proof-fixtures`. It starts at the skeleton commit of
rules version 2: every signature the designs declare exists; version 1 behaves as before; the version 2 bodies of
other lanes are `todo!()`.

**Your files:** those whose first line says `// lane: proof-matrix` — precisely: the files of proof-matrix, plus new files in your own module directories and test files.

**What you build:** the fixtures and the coverage floor for rules version 2 (`payments`, `hostile-payments`, `calendar`), the matrix and determinism suites over them, and the committed version 1 texts.

**Requirement lines** (ids are written `NC-GYM-CARD-<leaf>-...`; "reworded" lines exist since version 1 and their
tests exist: adapt those tests to the new wording with the smallest change):
- proof leaf (`docs/intent/gym/card-year/proof/proof-specs.md`): PROOF-250, 251, 252, 257, 268 (reworded); 617 to 619; 624 to 639; 656; 663

**Design behind them:** `docs/intent/gym/card-year/proof/proof-design.md` §3 (fixtures table), §7 (matrix), §10 (fixtures and floor), §11.1. The parent `docs/intent/gym/card-year/card-year-design.md` gives the whole picture in two pages.

**Particular to this lane:**
- No fixture of rules version 2 has committed goldens or committed texts (PROOF-639); `attack matrix --write-golden` writes the five golden files of `golden` and `hostile` and never the four texts or `texts-from.txt` (PROOF-268, 656).
- Only a due test whose statement asks for a minimum above 0 counts towards the floor (PROOF-629 to 631); the floor also asks for a statement with a minimum above 2,500 and one whose minimum equals a balance below 2,500 (PROOF-663).
- The sets come from the world lanes, which are being written now: write the floor's tests against the fixture interface and ignore what needs the real set with the lane it waits for.

**Order of work:** tests first for every line (failing on an assertion or a `todo!()`, never on a compile error),
then **STOP 1** with the reply the lane rules ask for (at most 250 words). A zero-context inspector reads your
tests before you write code. After my go: the code, a commit on your branch, **STOP 2**.
