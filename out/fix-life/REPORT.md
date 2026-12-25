# Lane fix-life

Branch `claude/fix-life`, head `f778f98`, on the merged card-year line. For the inspector: `FOR-INSPECTOR.md`. Break entries: `breaks.md`.

## Run on 25 December (logs in `logs/`)

Passed: the unit tests (787, at `905a7bc`), proof-kill (15, at `f778f98`), and at `7207b38`: proof-attacks 90, proof-barriers 5,
proof-core 165, proof-evidence 110 (3 ignored), proof-measure 6, proof-check, proof-compare, proof-schedule, alloc, limits, ops,
run-assemble, run-start, settle, sync-calls, wire and the four world targets. The two later commits change tests alone.

**Not finished, so not passing:**
- `proof-matrix`: cut off by the runner's own limit of 25 minutes at a load above 30, with 13 of 86 tests passed and none failed.
  A single test of it then used processor time throughout, so it looked slow and not hung.
- `proof-sim`: 64 of 122 passed and none failed at 13:37 UTC; its limit ends it about 13:40.
  Run both again on a quieter machine before the merge: `nc-cargo test -p nc-gym-card --test proof-matrix --test proof-sim`.
- Not run: `nc-gym-card-oracle` (unchanged by the lane), tests marked ignored, the scales release and long, the year, the workspace gate.

The first full run of the unit tests had one failure (`logs/lib-before-905a7bc-flaky.log`): B-NEW-fix-life-1, a fault of the test.

## Decided for Julian

- A case refused beside an `attack-<suite>.before/` brings that older evidence back, not the half-made scratch (976 against 977).
  Turned down: leaving the killed replay's scratch, which nobody can tell from finished evidence.
- `attack power --case` can lose its new scratch in one error path. Stated as **False** in §13.2, not closed: its cases run in memory.
- The 20 requirement lines stay `[ ]` until the coordinator marks them after the merge.
