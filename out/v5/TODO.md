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
