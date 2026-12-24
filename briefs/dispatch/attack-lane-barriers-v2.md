# Attack lane barriers-v2

Read `~/projects/card-year-run/briefs/m-attack-lane.md` first (it sends you to `lane-rules.md`). Both bind you.

**Lane** `barriers-v2`. **Worktree** `~/projects/nanocrick-m-barriers-v2`, **branch** `cc/m-barriers-v2` (at the head of `cc/card-year`; everything compiles and passes).

**Your files:** those whose first line says `// lane: proof-barriers` (`gym/card-year/src/proof/barriers.rs`, `barriers/tests.rs`), the test target `gym/card-year/tests/proof-barriers.rs`, new files in the module directory `src/proof/barriers/`, and the two proof documents. **Id range:** `NC-GYM-CARD-PROOF-890` to `899`.

**The claims you attack** (quoted from the list of what was never attacked):
1. "The storage-fault suites (`sim`, `power`, `barriers`) run over streams of rules version 1 only." `attack barriers` kills at every storage call of selected commits and tears their writes, each with a second kill during the recovery (`proof-design.md` §5.6). Make it do so over a stream of rules version 2 as well (fixtures `payments`, `hostile-payments`, `calendar`), selecting the commits that matter there: one that holds an uncredited payment (taken in, not yet credited), the commit right after a due test that failed, one right after a due test that passed, a commit that cuts a statement with a minimum payment above 2,500 cents, and the commit after a payment that brings an account into credit. Counts are reported per rules version with a floor per version.
2. "The exhaustive barrier kills run in the default one-stage topology only." Run selected commits in the partitions `2,1`, `1,2` and `1,1,1` as well (how many at which scale is yours to decide and to argue in the design: the whole product at the largest scale took 44 minutes on sixteen cores, so the other partitions take a selection).

Design first (STOP A), then failing tests (STOP B), then code (STOP C), as the brief says. For change 5 of the brief (an attack must be shown able to fail): a recovery that restores a LEDGER slot without its payment bytes, and one that credits an uncredited payment twice after a kill, must each make the version 2 cases fail by name.
