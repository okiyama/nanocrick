DO NOT MERGE

(Provisional line while the inspection runs; notes below are being kept as it goes. Started 29 December 2026, 13:50.)

Notes so far (14:05). Work directory: `/tmp/claude-1000/s/932045526554/scratchpad/insp-v4pipe-uVNS/` (clones `repo`, `plants`, `inv`; `cross.rs`, `plants.py`).
- Scope read from `git diff 4f817f79..e15b8f15`: nothing under crates, conformance, oracle, fixtures, third-model. src/proof and src/world: only `hold_days: 0`. Spec diffs are marker flips only.
- All 33 examples: a script compared every record line and every table row of the page with the literals of `expiry.rs`: 1,224 values, 0 differ. Statements of L16, L17, L28 compared by eye: equal. The Python model gives the page's 1,271 values, 0 differ.
- `end_holds` and `post` read against design section 5 and LIFE-009 to 026: no difference found by reading.
- Queued under the lock: whole leg, cross run against the oracle (5,302 fresh streams, seed 777), invariant self-test, version 4 manifest commands, plants.
