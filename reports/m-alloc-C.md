# Inspection C of lane `alloc`: the code (PROOF-955 to 964, 1040 to 1044)

Head `ffd7c8b`. Ids without prefix are `NC-GYM-CARD-PROOF-`.

**Counts.** 15 lines: 13 as written, 2 (964, 1040) as written under one of two readings (F1), 0 not found. BLOCKING 0, NON-BLOCKING 4, FORK 1. Shown 3 (N1, N2, F1), read only 2 (N3, N4).
**Named runs, in the worktree.** Debug `--test alloc`: 5 passed, 1 ignored. Release `--ignored`: 1 passed. `--lib proof::scan`: 23 passed.

## BLOCKING

None.

**Inspection B's blocking finding is closed (shown).** The release test itself runs D1 to D34 before the 28 cases. Two mutations of `count()`, both green in debug by construction, fail there:
- counting only under `cfg!(debug_assertions)`: fails at D1, no case run (the self-check stops it);
- the same, with `observe()` also faked to report a good counter: 17 rows or more fail, D1 to D8, D30 to D32 and D34 among them ("expected 1 allocation, found []").

## FORK

**F1. An allocation made in the call that panics is not in the report (964, 1040; `tests/alloc.rs:329`).**
`counted` does not return when the operator or handler panics, so what it counted never reaches the log. The engine turns the panic into the error `NC-E-OPERATOR-TRAP`.
- Shown: `card.edge` allocates at its first record and panics at its second. Verification on (two calls): 1 allocation logged, at the first record. Verification off (one call): 0 logged. The probe used `MeasuredOperator` in a pipeline of its own, not `run_case`.
- Reading (a): "the allocations counted before" the error are those of completed calls. The code does this. Reading (b): all made before it, those of the ending call included.
- The case fails under both, so no false pass. Under (b), 1040 also has to say where such an allocation is placed, because "handled" is defined only for a call that returns. Smallest fix: say (a) in 964.

## NON-BLOCKING

**N1. Equal outputs do not show that the test's copy of the pipeline has not drifted from `assemble` (shown).**
An allocation leaves no trace in egress, dead letters or export. Plant: in `run/assemble.rs`, every operator from `chain` put in a wrapper that allocates at each record. The release allocation test passed, and so did `ops` (126), `run-assemble` (25) and `run-start` (89). `card-year run` would then allocate per record.
No line is contradicted, and today's code is right: `assemble` passes on `chain(&constants)` and `Settlement::with_source`, as the test does. But §11.4 ("so what was measured is the card year's pipeline") and the Decisions row ("Equal outputs show that the copy has not drifted") claim too much. Fix: a source check that `assemble` gives `chain(&constants)` on unwrapped, or a row in §13.2.

**N2. Some branches are reached by no stream, and §13.2 does not say so (shown).**
43 sites in the operators and the handler were planted one at a time and the 28 cases run in release. 35 are reached, and all 35 were reported. 8 are never reached, so an allocation there passes:
- `card.edge`: a leg whose `account_slot` names no account; a payment whose `domain_id` is no LEDGER slot;
- `card.issuer`: `ACCOUNT_OPEN` for an open account; a leg that names no request (defensive);
- handler: a step that closes more than one day; an account that already has all its statements; an approval still due after a step; an overflowing queue (the only one §13.2 discloses).
Fix: name them in §13.2, or add records for them to a stream.

**N3.** `BEHIND_A_REJECTION = 1151` (`alloc.rs:837`) is a bare position. Nothing asserts that `card.edge` rejects the record before it, so D31 could lose its meaning after a change of `hostile` and still pass. Fix: assert it from the reference run's dead letters.

**N4. For the landing.** All 15 lines are still `[ ]`, and `BREAKS.md` B-018 still says open and that no counting allocator is in the repository.

## The questions of the dispatch

- **The counter.** `alloc`, `alloc_zeroed` and `realloc` count, `dealloc` does not (as designed). Switch and count are const thread-locals without destructor, so the counter allocates nothing. Another thread is not counted; a panic switches counting off. The log's own work lies outside the window.
- **The window.** It encloses the call the engine makes: `exec.rs` calls `apply_batch` on the wrapper, which calls the real operator's. The engine's default loop runs inside it.
- **"0 allocations" with operators that never ran.** Not possible here: records handled must equal a number derived from ingress and the `assemble` run's dead letters. Seen: `golden` 3,216 for each operator and 745 TICKs; `hostile` 3,202 / 3,184 / 3,184 and 741.
- **Rare plants, all caught.** Decline for funds: `short`, position 625. Dead letter: `hostile`, `card.edge`, position 466. Month end (a closed day that is the last of its month): `golden`, TICK 745. An ignored TICK too: `ignored-ticks`, TICK 0.

## Where I looked hardest, and what I did not check

Hardest at the wrapper against `exec.rs`, the expected numbers of 960, and the release path. Plants ran in release only, not in debug. Not checked: whether other suites (`proof-*`, `settle`) would catch the plant of N1; the lines of the engine leaf beyond OPS-031 and TICK-013.
Kept in `scratch/code-alloc/`: `inspector-alloc.rs` (the added tests), `inspector-plant.py`, `gym/card-year/src/plant.rs`. The copy's `alloc.rs` and `assemble.rs` still hold mutations. Its `target/` is deleted; the worktree's sources are unchanged.
