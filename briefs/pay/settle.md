# Dispatch: payments lane `settle`

Read `~/projects/card-year-run/briefs/pay-lane.md` first (it sends you to `lane-rules.md`), then
`~/projects/card-year-run/briefs/pay/tests-affected.md`. Both bind you.

**Worktree** `~/projects/nanocrick-pay-settle`, **branch** `cc/pay-settle`. It starts at the skeleton commit of
rules version 2: every signature the designs declare exists; version 1 behaves as before; the version 2 bodies of
other lanes are `todo!()`.

**Your files:** those whose first line says `// lane: settle` — precisely: the files of settle, plus new files in your own module directories and test files.

**What you build:** the settlement tick handler for rules version 2: crediting the payments of an account's window, the minimum payment at a cycle close, the due test before the close, the past-due mark, the statement bytes.

**Requirement lines** (ids are written `NC-GYM-CARD-<leaf>-...`; "reworded" lines exist since version 1 and their
tests exist: adapt those tests to the new wording with the smallest change):
- engine leaf (`docs/intent/gym/card-year/engine/engine-specs.md`): ENGINE-TICK-001, 010, 015 (reworded); TICK-018 to 023
- rules leaf (`docs/intent/gym/card-year/rules/rules-specs.md`): RULES-SETTLE-009, 057, 058 (reworded); SETTLE-060 to 068; RULES-STMT-036 to 056

**Design behind them:** `docs/intent/gym/card-year/engine/engine-design.md` §4, `docs/intent/gym/card-year/rules/rules-design.md` §6 (§6.1 gives the order of steps at a TICK) and the worked examples of §10. The parent `docs/intent/gym/card-year/card-year-design.md` gives the whole picture in two pages.

**Particular to this lane:**
- The minimum is the greater of 2,500 cents and 1% of the new balance (truncating), capped at the new balance, and 0 when the balance is 0 or below. Give the tests balances on both sides of every branch (2,499, 2,500, 2,501, 249,999, 250,000, 250,100, a negative one); a set of tests in which every minimum is 2,500 or 0 proves nothing.
- On a day that is both a due day and a closing day the due test runs first (TICK-022). One test must fail if the order is reversed.
- No comparison in 32 bits (TICK-023). The handler allocates nothing, as before.
- At `R = 1` the handler does today's work and writes none of the new bytes.

**Order of work:** tests first for every line (failing on an assertion or a `todo!()`, never on a compile error),
then **STOP 1** with the reply the lane rules ask for (at most 250 words). A zero-context inspector reads your
tests before you write code. After my go: the code, a commit on your branch, **STOP 2**.
