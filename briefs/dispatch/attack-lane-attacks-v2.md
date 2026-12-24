# Attack lane attacks-v2

Read `~/projects/card-year-run/briefs/m-attack-lane.md` first (it sends you to `lane-rules.md`). Both bind you.

**Lane** `attacks-v2`. **Worktree** `~/projects/nanocrick-m-attacks-v2`, **branch** `cc/m-attacks-v2` (at the head of `cc/card-year`; everything compiles and passes).

**Your files:** those whose first line says `// lane: proof-attacks` (`gym/card-year/src/proof/engine_attacks.rs`, `engine_attacks/*.rs`) and, of the lane `proof-evidence`, the one file `gym/card-year/src/proof/external.rs`; the test target `gym/card-year/tests/proof-attacks.rs`; of `tests/proof-evidence.rs` and `tests/proof-evidence/` only the tests of `attack external`; new files in the module directory `src/proof/engine_attacks/`; and the two proof documents. **Id range:** `NC-GYM-CARD-PROOF-915` to `924`.

**The claims you attack** (quoted from the list of what was never attacked):
1. "`attack engine` and `attack external` do the same: version 1 streams only." `attack engine` (`proof-design.md` §10) shows each engine finding on the bare engine and shows that the card year's guard refuses it; `attack external` (§5.7) kills whole processes from outside at instants nobody chose. Run both over a stream of rules version 2 as well (fixtures `payments`, `hostile-payments`, `calendar`). For the engine cases decide, case by case and argued in the design, which ones can show something on a version 2 table that they cannot show on a version 1 table (a moved resume point that skips or repeats a PAYMENT record; an image that holds an uncredited payment taken from a run of another stream; damaged committed output next to a payment) and build those; a case that would only repeat itself gets one sentence saying why it is not repeated.
2. "The floors of `attack external` are far below what it does (4, 4 and 1 for 40 kills)." Raise them to what the suite really does at each scale, per rules version, and say in the design how each floor follows from the suite's own numbers.

Design first (STOP A), then failing tests (STOP B), then code (STOP C), as the brief says. For change 5 of the brief (an attack must be shown able to fail): a guard that lets a moved resume point pass on a version 2 stream, and an external run whose kills never land in a restore, must each fail by name.
