# Version 5: carried forward from inspections

Each item names where it came from and which lane takes it.

## From the inspection of the oracle lane (`oracle/INSPECT.md`, head `c73a4fde`, merged into `cc/v5` on 30 Dec)

Test gaps in the oracle's tests; the code is right in each. For the joining step or the first proof lane:

- No test compares a request number and `limit_next` across 32,768. A signed 16-bit comparison passes all 374 oracle tests, though a legal stream reaches it; the stored examples and vectors miss it too. The pipeline needs its own test (told to the pipeline's inspector).
- No test at version 5 gives two bad parameters at once.
- No test at version 5 checks `last_statement`.
- No test repeats an epoch right after a `LIMIT_SET`.
- One test name promises more than it checks; comments in `oracle/src/legs.rs` cite wrong section numbers (see the report for the places).
- `PROOF-206`, `597`, `1065`, `1205`, `1206` are true at the oracle and cited by tests, and stay `[ ]` because the pipeline's half is not shown at 5 yet: the join marks them.
- The inspector's slips: a hung run of its own held the machine lock for ten minutes; it called `sudo -n true` once, which changed nothing.

## From the inspection of the pipeline lane (`pipe/INSPECT.md`, head `45d1614a`, 30 Dec)

Verdict MERGE, nothing blocking. Held for one fix round by the author before the merge, because finding 1 makes a line marked `[x]` untrue:

- `check_partitions` (`run_cmd.rs:91`) reads the manifest before `check_inputs`: a version 6 manifest with a partition of three exits 64 where the base exits 65 (`PROOF-540`). A regression; it gets a `BREAKS.md` entry and a fix.
- A version 5 manifest is refused only by accident (`HOLD_DAYS … got 0`), untested.
- The `TICK-037` test fills the limit fields with equal values; no test tells the stream's version from the flags'; no limit test crosses request number 32,768 (a planted signed comparison turns three tests in `tests/ops.rs` red, `request-limit` misses it).
- For the join's text commit: `PROOF-530`, `711` and `540` need their wording extended for the partition of four; `LIMIT-001` `[x]` is right; `RUN-210`, `225`, `226` stay open until a version 5 manifest exists.
- Waits for the join: real version 5 directories, `apply_version`, engine-driven allocation at version 5, `attack mutants`.

## From the pipeline fix round (head `836f517e`, 30 Dec)

For the joining step, beside the author's list under "For the join" in `pipe/FOR-INSPECTOR.md`:

- `ENGINE-RUN-144` is `[x]` since the text commit and names version 5; `start` runs no version 5 stream until the join.
  The join makes it true or sets it `[ ]`.
- Text commit for `PROOF-530`, `711`, `540`: the author's proposed wording is in `pipe/FOR-INSPECTOR.md`.
- A partition of four over a manifest of an unknown version now exits 65 (base: 64). `RUN-045` asks for it; say so in
  RESULTS or the decisions page if a reader could trip on it.
- `check_partitions` calls `check_inputs` before the lock, so a run that names a partition or a plan hashes the stream up
  to two more times. No difference on 10 MB; not measured on a year. Measure with the fast-tier timing.
- Plants I45 and I46 (`src/world/check.rs`) still survive; they are the world lane's.
- `vectors.json` has no request number above 32,768; the crossing is tested in `tests/request-limit/numbers.rs` only.
