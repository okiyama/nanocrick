# Dispatch: payments lane `proof-check`

Read `~/projects/card-year-run/briefs/pay-lane.md` first (it sends you to `lane-rules.md`), then
`~/projects/card-year-run/briefs/pay/tests-affected.md`. Both bind you.

**Worktree** `~/projects/nanocrick-pay-proof-check`, **branch** `cc/pay-proof-check`. It starts at the skeleton commit of
rules version 2: every signature the designs declare exists; version 1 behaves as before; the version 2 bodies of
other lanes are `todo!()`.

**Your files:** those whose first line says `// lane: proof-check` — precisely: the files of proof-check, plus new files in your own module directories and test files.

**What you build:** the invariant checker for rules version 2: V19 to V23, the changed V2 to V4 and V13, what the checker counts as an accepted PAYMENT, and that at version 1 it names the new bytes as reserved.

**Requirement lines** (ids are written `NC-GYM-CARD-<leaf>-...`; "reworded" lines exist since version 1 and their
tests exist: adapt those tests to the new wording with the smallest change):
- proof leaf (`docs/intent/gym/card-year/proof/proof-specs.md`): PROOF-174, 188, 201 (reworded); 586 to 596; 643 to 645; 657 to 661
- rules leaf (`docs/intent/gym/card-year/rules/rules-specs.md`): RULES-INV-002, 003, 004, 013, 019, 020, 021 (reworded); INV-030 to 035

**Design behind them:** `docs/intent/gym/card-year/proof/proof-design.md` §8, `docs/intent/gym/card-year/rules/rules-design.md` §7. The parent `docs/intent/gym/card-year/card-year-design.md` gives the whole picture in two pages.

**Particular to this lane:**
- At `R = 1`: V19 to V23 are neither evaluated nor named; V2 to V4 take the payment sums as 0; V13 requires the version 2 bytes to be zero and names them as reserved bytes (PROOF-657 to 659). The committed text `gym/card-year/fixtures/golden/check.txt` must stay byte for byte what `check` prints for `golden`.
- An accepted PAYMENT passes the host checks of rules §3.3 and the application checks of §3.4 and stands before an accepted END_OF_STREAM (PROOF-589). The checker may use the engine's own host validation and nothing of the card year's operators or settlement (PROOF-590).
- The field named in a violation is the one on the left of the relation as the rules state it.

**Order of work:** tests first for every line (failing on an assertion or a `todo!()`, never on a compile error),
then **STOP 1** with the reply the lane rules ask for (at most 250 words). A zero-context inspector reads your
tests before you write code. After my go: the code, a commit on your branch, **STOP 2**.
