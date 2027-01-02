# Lane E6: state

**W6: build on `454f5b86`** (branch `cc/v6-pipe`): kind 7, codes 6 and 7, `answer_ms`, the AUTH slot, the four parameters with
ranges and order of refusal, `RULES_VERSIONS = 1..=6`, 99 for an unknown version in tests. At `dac17ef4` the wire tests were 106
green and 1 red (the names of the two codes); `454f5b86` fixes that, and its rerun (`target/e6/h2.log`) is still queued.

Branch `cc/v6-pipe` in `~/projects/nanocrick-v6-pipe`, head `453f562b`. Start head `a3964d8f`.

- Digests of versions 1 to 5 at `02e5037d`: ALL-SAME (`target/e6/digests-1.log`). To be run again at the last head.
- Red before the code: `target/e6/red-wire.log` (10), and in `w6.log` `stand-in.red` (71 of 74) and `settle.red` (20 of 214).
- Green at `dac17ef4` but for causes since fixed in `454f5b86`, `3b7a43fe`, `453f562b`: ops 185 of 186, stand-in 68 of 74 (the reader
  of the examples did not know two phrases), settle 213 of 214 (a floor of the test); request-limit, change and lib all green.
- Queued: `h2.log` (those again at the head), `h3.log` (run-start, proof-check), the plants
  (`cy-scratch/e6.V0PS/plants/run.log`), the whole leg (`target/e6/leg.sh`, log `leg.log`, clone at `453f562b`).
- Blocked on G6's `Rules::V6`: RUN-228, RUN-232, and the manifest side of RUN-233 and RUN-234.
- After the plants: `python3 plants.py --report OUT`, then `marks.py WORKTREE OUT > MARKS.txt` (OUT holds `run.log`).
- Decisions, files touched beyond my own, and what to look at first: `FOR-INSPECTOR.md`.
