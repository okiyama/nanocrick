# Dispatch: payments lane `proof-compare`

Read `~/projects/card-year-run/briefs/pay-lane.md` first (it sends you to `lane-rules.md`), then
`~/projects/card-year-run/briefs/pay/tests-affected.md`. Both bind you.

**Worktree** `~/projects/nanocrick-pay-proof-compare`, **branch** `cc/pay-proof-compare`. It starts at the skeleton commit of
rules version 2: every signature the designs declare exists; version 1 behaves as before; the version 2 bodies of
other lanes are `todo!()`.

**Your files:** those whose first line says `// lane: proof-compare` — precisely: the files of proof-compare, plus new files in your own module directories and test files.

**What you build:** the comparison with the oracle for rules version 2: the oracle's rules version, the names of the new fields, and the payment cases P0 to P21 with their stated values.

**Requirement lines** (ids are written `NC-GYM-CARD-<leaf>-...`; "reworded" lines exist since version 1 and their
tests exist: adapt those tests to the new wording with the smallest change):
- proof leaf (`docs/intent/gym/card-year/proof/proof-specs.md`): PROOF-206, 211, 216, 566 (reworded); 602; 603 to 616 except 605, which no longer exists; 649, 650, 662

**Design behind them:** `docs/intent/gym/card-year/proof/proof-design.md` §9 (§9.2 comparison, §9.3 payments at their edges). The parent `docs/intent/gym/card-year/card-year-design.md` gives the whole picture in two pages.

**Particular to this lane:**
- At `R = 1` `compare` names LEDGER bytes 28 to 63 and STATEMENT bytes 41 to 63 as reserved, as today; the committed text `gym/card-year/fixtures/golden/compare.txt` must stay byte for byte what `compare --epochs all` prints for `golden`.
- The payment cases run the program a user runs, start checks included, stopped by the kill harness's stopping life; not `assemble` in memory and not a signal.
- The cases need the operators, settlement, the oracle and the generator of other lanes, all being written now: build each case's stream by hand from records (the stated values of §9.3 are the expectation, not the oracle's answer), and ignore what cannot run yet with the lane it waits for.

**Order of work:** tests first for every line (failing on an assertion or a `todo!()`, never on a compile error),
then **STOP 1** with the reply the lane rules ask for (at most 250 words). A zero-context inspector reads your
tests before you write code. After my go: the code, a commit on your branch, **STOP 2**.
