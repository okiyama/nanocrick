# Dispatch: payments lane `proof-core`

Read `~/projects/card-year-run/briefs/pay-lane.md` first (it sends you to `lane-rules.md`), then
`~/projects/card-year-run/briefs/pay/tests-affected.md`. Both bind you.

**Worktree** `~/projects/nanocrick-pay-proof-core`, **branch** `cc/pay-proof-core`. It starts at the skeleton commit of
rules version 2: every signature the designs declare exists; version 1 behaves as before; the version 2 bodies of
other lanes are `todo!()`.

**Your files:** those whose first line says `// lane: proof-core` — precisely: the files of proof-core, plus new files in your own module directories and test files.

**What you build:** the commands for rules version 2: `--rules-version`, the payment flags of `generate` and `run`, what `run` checks and prints, the digest, `report statements` with the minimum and the mark, the evidence files.

**Requirement lines** (ids are written `NC-GYM-CARD-<leaf>-...`; "reworded" lines exist since version 1 and their
tests exist: adapt those tests to the new wording with the smallest change):
- proof leaf (`docs/intent/gym/card-year/proof/proof-specs.md`): PROOF-004, 047, 048, 407 (reworded); 575 to 585; 642; 646 to 648; 654, 655; 666, 667

**Design behind them:** `docs/intent/gym/card-year/proof/proof-design.md` §2 (commands), §3 (digest), §4. The parent `docs/intent/gym/card-year/card-year-design.md` gives the whole picture in two pages.

**Particular to this lane:**
- `--rules-version` counts among the flags that name a stream: alone it names `slice` at that version, and a directory holding another stream is refused with 65 (PROOF-575, 646).
- A payment flag at version 1 is a usage error, exit 64, before a directory or lock file is made (PROOF-654).
- The committed texts `gym/card-year/fixtures/golden/stdout.txt` and `statements.txt` must stay byte for byte what the commands print for `golden`: every new word of output is behind `R = 2`.
- An unknown rules version is refused by every command that reads a manifest, with the engine leaf's exit code and code name, before anything is judged or printed.

**Order of work:** tests first for every line (failing on an assertion or a `todo!()`, never on a compile error),
then **STOP 1** with the reply the lane rules ask for (at most 250 words). A zero-context inspector reads your
tests before you write code. After my go: the code, a commit on your branch, **STOP 2**.
