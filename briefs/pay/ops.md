# Dispatch: payments lane `ops`

Read `~/projects/card-year-run/briefs/pay-lane.md` first (it sends you to `lane-rules.md`), then
`~/projects/card-year-run/briefs/pay/tests-affected.md`. Both bind you.

**Worktree** `~/projects/nanocrick-pay-ops`, **branch** `cc/pay-ops`. It starts at the skeleton commit of
rules version 2: every signature the designs declare exists; version 1 behaves as before; the version 2 bodies of
other lanes are `todo!()`.

**Your files:** those whose first line says `// lane: ops` — precisely: the files of ops, plus new files in your own module directories and test files.

**What you build:** the three intake operators (`card.edge`, `card.network`, `card.issuer`) for rules version 2: `card.edge` applies the application checks of a PAYMENT, `card.network` takes it in (LEDGER bytes 32 to 39), `card.issuer` leaves it alone.

**Requirement lines** (ids are written `NC-GYM-CARD-<leaf>-...`; "reworded" lines exist since version 1 and their
tests exist: adapt those tests to the new wording with the smallest change):
- engine leaf (`docs/intent/gym/card-year/engine/engine-specs.md`): ENGINE-OPS-006, 007, 014, 030 (reworded); OPS-038 to 047; OPS-049
- rules leaf (`docs/intent/gym/card-year/rules/rules-specs.md`): RULES-AUTH-048 (reworded), AUTH-049 to 054; RULES-WIRE-070 (reworded), WIRE-129 to 134, as far as `card.edge` carries them

**Design behind them:** `docs/intent/gym/card-year/engine/engine-design.md` §3 (operators), `docs/intent/gym/card-year/rules/rules-design.md` §3.4 and §5. The parent `docs/intent/gym/card-year/card-year-design.md` gives the whole picture in two pages.

**Particular to this lane:**
- The address test of a PAYMENT has two conditions in the rules (WIRE-130: `domain_id` is a LEDGER slot; WIRE-131: `account_slot` leads to it), each with its own place in the order of checks and its own dead-letter reason. Keep them two; a mutant removes exactly the first.
- ENGINE-OPS-048 (a payment taken in is part of the next commit even when no TICK follows) needs a whole pipeline; lane `run` tests it, not you.
- A failing PAYMENT on a direct call must not panic and must not write outside the operator's mask (OPS-047).

**Order of work:** tests first for every line (failing on an assertion or a `todo!()`, never on a compile error),
then **STOP 1** with the reply the lane rules ask for (at most 250 words). A zero-context inspector reads your
tests before you write code. After my go: the code, a commit on your branch, **STOP 2**.
