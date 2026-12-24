# Attack lane alloc

Read `~/projects/card-year-run/briefs/m-attack-lane.md` first (it sends you to `lane-rules.md`). Both bind you.

**Lane** `alloc`. **Worktree** `~/projects/nanocrick-m-alloc`, **branch** `cc/m-alloc` (at the head of `cc/card-year`; everything compiles and passes).

**Your files:** a new test target `gym/card-year/tests/alloc.rs` (first line `// lane: proof-alloc`), a `[[test]]` entry in `gym/card-year/Cargo.toml` if one is needed, the source scan's own files only as far as item 2 below requires (`gym/card-year/src/proof/scan.rs` and its tests, of the lane `proof-matrix`: the smallest change, listed in your reply), and the two proof documents. **Id range:** `NC-GYM-CARD-PROOF-955` to `964`.

**The claim you attack** (quoted from the list of what was never attacked): "The claims that the operators and the tick handler do not allocate rest on a scan of the source text (plus an inspector's counting allocator, once), not on a test in the gate." The requirement lines exist (find them: `grep -n -i "allocat" docs/intent/gym/card-year/*/*-specs.md`; the engine's own contract is in `docs/intent/core/abi/abi-design.md` §9 and `docs/intent/core/runtime/runtime-design.md` §4). The scan is known to miss a call with explicit type arguments (BREAKS B-018, open).

1. Build the test that holds the claim by measurement: a test binary whose global allocator counts allocations and reallocations per thread, switched on by a thread-local flag only while an operator's `apply_batch` or the tick handler's `on_tick` of the card year runs (wrap the three operators `card.edge`, `card.network`, `card.issuer` and the `Settlement` handler; `src/ops/chain.rs` and `src/run/assemble.rs` show how a pipeline is put together and what is public), over whole streams of rules version 1 and rules version 2 (the fixtures `short`, `golden`, `hostile`, `payments`, `hostile-payments`, `calendar`), in one-stage and three-stage partitions, with and without `--verify-ownership`'s equivalent. The count inside those calls must be zero, from the first record to the last, the first call included unless the design gives a reason for an exemption (then the exemption is a requirement line, with its bound). The test also proves that it can see an allocation: a wrapped operator that allocates once in its millionth... no, in its hundredth call makes the same harness report exactly one.
2. A counting allocator needs `unsafe impl GlobalAlloc`. The source scan forbids `unsafe` outside `src/proof/probe.rs` (requirement lines PROOF-242 to 245). Reword the one line that needs it so that this one test file is the second place, with the reason, and change the scan and its test accordingly.
3. If the measurement finds an allocation in an operator or the handler, that is a break of the card year: report where (a backtrace-free way: bisect by stream and by operator), keep the test failing, and stop.

Design first (STOP A), then failing tests (STOP B), then code (STOP C), as the brief says.
