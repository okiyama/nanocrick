# Dispatch: payments lane `world-mutate`

Read `~/projects/card-year-run/briefs/pay-lane.md` first (it sends you to `lane-rules.md`), then
`~/projects/card-year-run/briefs/pay/tests-affected.md`. Both bind you.

**Worktree** `~/projects/nanocrick-pay-world-mutate`, **branch** `cc/pay-world-mutate`. It starts at the skeleton commit of
rules version 2: every signature the designs declare exists; version 1 behaves as before; the version 2 bodies of
other lanes are `todo!()`.

**Your files:** those whose first line says `// lane: world-mutate` — precisely: the files of world-mutate, plus new files in your own module directories and test files.

**What you build:** the mutation tool for rules version 2: the kinds 34 to 45, their targets and what each breaks, and the edited streams.

**Requirement lines** (ids are written `NC-GYM-CARD-<leaf>-...`; "reworded" lines exist since version 1 and their
tests exist: adapt those tests to the new wording with the smallest change):
- world leaf (`docs/intent/gym/card-year/world/world-specs.md`): WORLD-132, 150, 232 (reworded); 287 to 289; 164, 165 (reworded); 290 to 302; 191, 194 (reworded); 248 (the pinned digest of the mutated reference at version 2)

**Design behind them:** `docs/intent/gym/card-year/world/world-design.md` §8 (mutation; the table of §8.3). The parent `docs/intent/gym/card-year/card-year-design.md` gives the whole picture in two pages.

**Particular to this lane:**
- The 33 kinds of version 1 draw exactly as before, and `unknown_kind` still offers code 5 at version 1: the pinned digest of the mutated version 1 reference stream must not move.
- Kind 35: "later" means later in the stream, by position; no timestamp decides (WORLD-291).
- The base stream `payments` comes from lanes `world-params` and `world-gen`, which are being written now. Build small version 2 streams by hand for your tests; what needs the real set is ignored with `needs lane world-gen`.

**Order of work:** tests first for every line (failing on an assertion or a `todo!()`, never on a compile error),
then **STOP 1** with the reply the lane rules ask for (at most 250 words). A zero-context inspector reads your
tests before you write code. After my go: the code, a commit on your branch, **STOP 2**.
