# Joining step of the two version 4 lanes: notes

- 29 Dec 16:53: started at `05663dce`, branch `cc/v4-join`. `cargo test --no-run` compiles (log `target/join/build0.log`).
- Scratch: `/tmp/claude-1000/s/932045526554/scratchpad/v4join.PAVQ`. `base/` is a clone at `05663dce`, for the red leg before any change.
- Red list at the merge head: 140 failed (`leg0-05663dce.log`), nearly all on the missing term.
- Tests first (`7c978748`, `red1-7c978748.log`), then the code (`980fe623`), then markers and README (`68252a56`).
- End to end: 174 expired, not 180; 28 holds are open because their term ends after the last step. `compare` equal at every epoch.
- `check`, `run --check-invariants` and the reports do not follow version 4 yet; left alone.
- A batch of plants must not hold test programs that start `card-year`: they all start the binary built last. Found by a result that contradicted the code; rerun one by one.
- Scratch clones: `/tmp/claude-1000/s/932045526554/scratchpad/v4join.PAVQ`; the two streams and runs are under `v4/` there.
