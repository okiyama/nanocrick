# Attack lane sim-v2

Read `~/projects/card-year-run/briefs/m-attack-lane.md` first (it sends you to `lane-rules.md`). Both bind you.

**Lane** `sim-v2`. **Worktree** `~/projects/nanocrick-m-sim-v2`, **branch** `cc/m-sim-v2` (at the head of `cc/card-year`; everything compiles and passes).

**Your files:** those whose first line says `// lane: proof-sim` (`gym/card-year/src/proof/sim.rs`, `sim/*.rs`, `power.rs`, `power/model.rs`), the test target `gym/card-year/tests/proof-sim.rs` with the directory `tests/proof-sim/`, new files in those directories, and the two proof documents. **Id range:** `NC-GYM-CARD-PROOF-870` to `889`.

**The claims you attack** (quoted from the list of what was never attacked):
1. "The storage-fault suites (`sim`, `power`) run over streams of rules version 1 only. No torn write, bit flip or power cut was tried on a table that holds payment fields." Make `attack sim` and `attack power` sweep a stream of rules version 2 as well (the fixtures of version 2 are `payments`, `hostile-payments` and `calendar`; pick by what the sweep costs at each scale), with every count reported per rules version and a floor per version, so that a run whose version 2 cases all vanished fails. The stream must carry what version 2 adds at the moments that matter: a commit that holds an uncredited payment (taken in, not yet credited), a commit right after a due test, a commit that cuts a statement with a minimum payment.
2. "A second power cut during the recovery from a first one." Add it to `attack power`: after a cut, the restarted run loses power again at each storage call of its recovery (restore, truncation of the sinks, the first commit), and the third run must reach the reference.
3. "Each storage call of a run loses power in one of four stage partitions (chosen by the call's number), not in all four." At scale `long`, all four.
4. "The simulation's judge does not say which invariants it could not evaluate." Its report names them.

Design first (STOP A), then failing tests (STOP B), then code (STOP C), as the brief says. For change 5 of the brief (an attack must be shown able to fail): the suite already has storage doubles that lie; a restart that loses the payment bytes of a LEDGER slot, and one that loses an uncredited payment, must make the version 2 sweep fail by name.
