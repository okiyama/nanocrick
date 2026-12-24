# Dispatch: payments lane `proof-suites`

Read `~/projects/card-year-run/briefs/pay-lane.md` first (it sends you to `lane-rules.md`), then
`~/projects/card-year-run/briefs/pay/tests-affected.md`. Both bind you.

**Worktree** `~/projects/nanocrick-pay-proof-suites`, **branch** `cc/pay-proof-suites`. It starts at the skeleton commit of
rules version 2: every signature the designs declare exists; version 1 behaves as before; the version 2 bodies of
other lanes are `todo!()`.

**Your files:** those whose first line says `// lane: ...` — precisely: the files of proof-kill, proof-attacks and proof-evidence (the files of these three lanes are yours in this wave), plus new files in your own module directories and test files.

**What you build:** the kill suites, the engine attacks and the mutants for rules version 2.

**Requirement lines** (ids are written `NC-GYM-CARD-<leaf>-...`; "reworded" lines exist since version 1 and their
tests exist: adapt those tests to the new wording with the smallest change):
- proof leaf (`docs/intent/gym/card-year/proof/proof-specs.md`): PROOF-378 (reworded); 620 to 623; 640, 641; 651 to 653; 664, 665

**Design behind them:** `docs/intent/gym/card-year/proof/proof-design.md` §5 (kills), §11.2 (mutants), §12 (engine attacks), §13. The parent `docs/intent/gym/card-year/card-year-design.md` gives the whole picture in two pages.

**Particular to this lane:**
- The year is compared with the oracle through its killed run (PROOF-623). Never run `compare --epochs all` or `--keep-images all` on `year`: 367 images of 132 MB.
- N13 (PROOF-651 to 653) attacks the bare engine with an image whose epoch is 0; the card year's own guard is ENGINE-RUN-155.
- The mutant "a PAYMENT taken at `R = 1`" sits in `card.edge`; the mutant "LEDGER slot" removes the first of the two address conditions.
- A life of the year under kills has a limit of 3,600 s (PROOF-665).

**Order of work:** tests first for every line (failing on an assertion or a `todo!()`, never on a compile error),
then **STOP 1** with the reply the lane rules ask for (at most 250 words). A zero-context inspector reads your
tests before you write code. After my go: the code, a commit on your branch, **STOP 2**.
