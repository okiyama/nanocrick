# Attack lane kills-v2

Read `~/projects/card-year-run/briefs/m-attack-lane.md` first (it sends you to `lane-rules.md`). Both bind you.

**Lane** `kills-v2`. **Worktree** `~/projects/nanocrick-m-kills-v2`, **branch** `cc/m-kills-v2` (at the head of `cc/card-year`; everything compiles and passes).

**Your files:** those whose first line says `// lane: proof-kill` (`gym/card-year/src/proof/kills.rs`, `kills/tests.rs`, `suite.rs`, `suite/tests.rs`, `life.rs`, `life/tests.rs`, `parent.rs`, `parent/tests.rs`, `probe.rs`, `probe/*.rs`), the test target `gym/card-year/tests/proof-kill.rs`, new files in those module directories, and the two proof documents. **Id range:** `NC-GYM-CARD-PROOF-900` to `914`.

**The claims you attack** (quoted from the list of what was never attacked):
1. "The floors on where kills land are per suite, not per rules version, so a `kills` run could in principle pass with all its version-2 kills landing in one place." Give `attack kills` floors per rules version and per kind of landing place (commit, restore, source, egress, tick, dead letters), reported per version.
2. "One kill is aimed at the commit that holds an uncredited payment (case `P2-uncredited`). No kill is aimed at its restore, and none at the case of a payment that arrives on the due day (P21)." Add both: kills inside the restore of the image whose LEDGER slot holds a payment taken in and not yet credited (the payment must be credited exactly once in the end), and kills in the commit and in the restore around the due test of P21, on both sides of the cut-off. `proof-design.md` §9.3 defines the payment cases P0 to P21 and their stated values.
3. "The reference run that the year's kill schedule compares against is itself not compared with the oracle inside that suite (the killed run is)." At scale `long` the reference run of the year is compared with the oracle too, and the suite says so in its report.
4. "The kill runs of the year are compared at the last savepoint only." Decide and argue in the design whether the killed year can be compared at more savepoints without keeping 367 images of 132 MB (for example at the survivor of each life, which is on disk anyway when the next life starts), and build what you decide.

Design first (STOP A), then failing tests (STOP B), then code (STOP C), as the brief says. For change 5 of the brief (an attack must be shown able to fail): a suite run whose version 2 kills all land in commits must fail the floor by name; a resumed run that credits the uncredited payment twice, and one that never credits it, must fail the aimed cases by name.
