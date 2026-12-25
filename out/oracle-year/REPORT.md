# Lane `oracle-year`

Branch `claude/oracle-year`, head `ec4e531`: `cc/m-oracle-year` `e163cb9` with the card-year line `71529fc` merged in (`9dafda7`), the closing of the third inspection's fork and notes (`2577401`, a WIP snapshot of the first agent's work, kept as it stood) and one design row (`ec4e531`). Per stop and finding: `FOR-INSPECTOR.md`.

## The year at all 367 savepoints

| Seed | Result | Where |
|---|---|---|
| the set's own (`year`) | passed, "367 epochs compared", exit 0, 12:11:25 to 13:02:53 UTC | `year.log` |
| 9001 (`year-seed-9001`) | **not rerun; no saved output exists** | |
| 9002 (`year-seed-9002`) | **not rerun; no saved output exists** | |

The binary (sha256 `22137e52…`) was built by the first agent; `nc-cargo build --release` at `2577401` found it up to date. `ec4e531` changes only a design row and a `@spec` comment in tests.
The 51 minutes are of a machine at load 10 to 30, no measurement. `year-killed-at-the-stop.log` is the first attempt, cut off with the session.

    cd <empty folder>; card-year attack oracle --scale long --case year

## Tests run

| What | Result | Log |
|---|---|---|
| `--lib compare`, debug (172 tests by name filter) | 170 pass, 2 ignored | `test-lib-compare.log`, `test-lib-compare-rest.log` |
| `--test proof-compare`, debug (75) | 72 pass, 3 ignored | `test-proof-compare.log`, `test-proof-compare-rest.log` |
| `--lib worlds::tests::scale_release`, release, ignored (2) | 2 pass | `test-release-lib.log` |
| `--test proof-compare scale_release`, release, ignored (2) | 2 pass | `test-release-proof-compare.log` |
| `slice-seed-9001` under `prlimit --as=900000000`; `slice-seed-9002`, `-9003`; `payments-seed-9001` to `-9003`, scale release | all pass, 32 and 67 epochs each | `release-cases.log` |
| `--test proof-core`, debug (159) | 158 pass, 1 failed: see below | `test-proof-core.log` |

The two debug logs come in two parts because my own time limit cut the first call (`rc=124`); the `-rest` log ran exactly the tests without a result.

**The failure.** `pipeline::without_a_world_flag_generate_and_run_make_the_default_world`: "ingress.manifest never appeared". The test waits at least 120 s for a debug `card-year run` to generate January; load was 33. The lane changes neither `run` nor `generate`. Rerun by itself, but with the machine still loaded and not through `nc-cargo-alone`: passed (`test-proof-core-rerun.log`).

## Not run

- `year-seed-9001`, `year-seed-9002`.
- Card-year targets: alloc, limits, ops, proof-attacks, proof-barriers, proof-check, proof-evidence, proof-kill, proof-matrix, proof-measure, proof-schedule, proof-sim, run-assemble, run-start, settle, sync-calls, wire, world-check, world-gen, world-mutate, world-params; the rest of `--lib`; the oracle package. So the merge is tested on this lane's targets and `proof-core` only.
- No defect was planted against the new error test: nobody has seen it fail.

## Breaks

None found.

## Decisions for Julian

- A run of a world set that ends with an error: the case reports the error alone, with neither an epoch nor a number of savepoints. Turned down: the count so far beside the error; naming the first epoch the run did not reach. `PROOF-933` and `1045` are reworded to say so, with a Decisions row.
- Two rows `X13` met in the merge; the one about a long stream's savepoints became `X14`.

## For whoever merges

- The lane's 14 requirement lines (925 to 934, 1045 to 1048) still read `[ ]`. Earlier merges set the markers in or after the merge.
- The build warns of an unused import in `src/proof/barriers/tests.rs:9`, a file the lane does not change.
