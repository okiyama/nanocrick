# Existing tests the payments delta touches (list made by the engine leaf's author, by reading; not exhaustive)

Line numbers are those of commit 46e7190 on `cc/card-year-pay`. A lane changes one of these only if it owns the
file, makes the smallest change that keeps what the test tested at version 1, and lists it in its reply.

**Contradict a reworded line (change with the lane that implements the line):**
- `src/run/inputs/tests.rs:200` (ENGINE-RUN-036): an unknown rules version is now 0 or 3, since 2 is known.
- `tests/run-assemble.rs:324` (ENGINE-RUN-019): the value 99 is now refused.
- `tests/wire.rs:324` (RULES-WIRE-013), `:857` (the list of kinds), and the LEDGER and STATEMENT tables behind
  `:1093` (RULES-WIRE-104, 105). The macro `check_view!` there cannot express a 6-byte value in a `u64`.

**Stop testing their line, or cover `R = 1` only (give them an `R = 2` twin or a version that still bites):**
- `tests/run-start.rs:921` (the reader now refuses 2: use 3).
- `tests/ops/edge.rs:126`; `tests/ops/issuer.rs:233`.
- `tests/settle.rs:1490` (a list of bytes; needs an `R = 2` twin).
- `tests/proof-matrix.rs:401` and `tests/world-params.rs:718` (they use `RecordKind::ALL`).

**No longer compile once the signatures change (the skeleton commit adapts these):**
- `tests/world-params.rs:1251` and `src/world/mutate/tests.rs:957, 1135` (they set `rules_version` on a `Manifest`).
- Every literal of `RunParams` and of `Manifest`.

**Proof leaf:** `tests/proof-matrix.rs`, test `the_goldens_of_golden_and_hostile_are_committed`: `fixtures/golden/`
now also holds `stdout.txt`, `statements.txt`, `check.txt`, `compare.txt` and `texts-from.txt` (PROOF-637).
