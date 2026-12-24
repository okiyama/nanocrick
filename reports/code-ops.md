Lines in scope 208 (WIRE 123, AUTH 48, OPS 37): 187 as written, 0 differs, 0 not found, 21 not judged (their code is outside this part). BLOCKING 0, NON-BLOCKING 3, FORK 1. Shown 1 (N1), suspected 0; N2, N3 and F1 are from reading.

# Inspection of the card year's code: part `ops` (record and slot codecs, intake operators), commit 980cbd5

Not judged: WIRE-009, 012, 013 (the constant is 1; where it is recorded is elsewhere), 017, 018, 019, 023, 059, 060, 061, 063, 065, 066, 067, 114, 116, 119 to 123. They are carried out by settlement, `run` or the engine's input, sink and commit code.
"As written" rests on a test of mine for the application checks, facet AUTH, the slot and payload layouts the operators use, the id plan, dates and the two outputs; on reading alone for the host checks (WIRE-041 to 058, 062, 064 in `crates/nanocrick-core/src/validate.rs` and `pipeline/exec.rs`), WORLD/LEDGER/STATEMENT layouts, the parameter refusals other than `slot_count`, and WIRE-024.

## Findings

### N1 (NON-BLOCKING, shown): the allocation scan can be passed
- Where: `gym/card-year/tests/ops/declarations.rs`, `called()` and `neither_an_operator_nor_a_function_it_calls_names_a_way_to_allocate`. Line: OPS-031.
- What: `called()` takes the identifier directly before `(`. A call with explicit type arguments has `>` there, gives an empty name, and is filtered out. The allow-list never sees it.
- Shown: I put `let _ = std::env::var_os::<&str>("HOME");` at the top of `CardEdge::apply`. `cargo test --release -p nc-gym-card --test ops` still passed, 92 of 92; my counting allocator failed on the same change. So an operator could allocate, and read the environment, per record unseen.
- The present code is clean: 0 allocations over 6,000,000 records through the chain (see below).
- Smallest fix: make `called()` step back over a `::<...>` group, or refuse `>(` in operator sources; plant that case in the scan's own test.

### N2 (NON-BLOCKING, reading): two results for direct calls that no line states
- `network.rs`, `apply`: an `AUTH_DECIDE` whose `account_slot` names no account gets route result 2. OPS-010 and OPS-011 speak only of "the account it names".
- `issuer.rs`, `decide`: an `AUTH_DECIDE` whose slots name no request returns `DROP` and writes nothing. OPS-035/036 say this for an unknown `category_code` only.
- Neither is reachable behind `card.edge`. Both are commented in the code and safe. Smallest fix: one clause in OPS-011 and one line beside OPS-035.

### N3 (NON-BLOCKING, reading): lines without a citing test
- WIRE-041 to WIRE-067 (host checks and control records) are cited by no `@spec` in `gym/card-year/src` or `gym/card-year/tests`. The oracle's directory was closed to me and may cite them.
- The engine's `validate` does what 041 to 058 say, and carries `NC-CORE-ABI` ids. But nothing in the card year's own tests would notice if the two texts drifted apart. Smallest fix: one table test through the pipeline, one row per reason, or a note in the specs that names the engine lines.

### F1 (FORK, reading): `AUTH.status` other than 0 and 1
- Lines: AUTH-001 to 006 (status 0 or 1), AUTH-026 (status 0), design 5.1 ("each table covers every state of the slot") and 5.3 (test `status = 1`).
- Reading A: any value but 0 is "already open", so an opening changes nothing. Reading B: any value but 1 is "not open", so an opening opens the account.
- The code takes A for the opening (`issuer.rs`, `open`: `status() == 0`) and "not 1 is not open" for the decision (`credit_decision`). With status 2 to 255 an account can then neither be opened nor approve anything.
- No accepted stream reaches it: only 0 and 1 are ever written. It takes a damaged slot.

## The dispatch's six questions

- (a) Ownership. `card.edge` reads and writes no slot byte. `card.network` touches no slot byte and writes `op_scratch[1]` only. `card.issuer` reads and writes slot bytes 0 to 5 and 8 to 31, inside `0..32`, with field-wide loads. It reads `op_scratch[1]`, which `card.network` owns; that is the engine's stated channel (`runtime-design.md`: information travels in `op_scratch`; the scratch mask governs writes), so no finding. Debug builds panic on an access outside the slot mask; none occurred.
- (b) Engine limits. Only `card.edge` returns `REJECT`, before any write; only `card.issuer` returns `EMIT`. Each call uses the one `SlotRef` it was given.
- (c) Panics and builds. No panic, and equal digests in debug and release. Every id is range-checked (`account_of_auth`, `request_in_block`) before use, and no id from the payload indexes the table.
- (d) Arithmetic. Stored sums use `wrapping_add`. `n + 1` fits a `u16` because `n < N <= 65,535`. The credit difference is taken in `i128`, the log index in `u32` after `n >= base`. Unchecked `+ - *` in `plan.rs` and `date.rs` stand on accepted parameters or are widened first; I derived a bound for each.
- (e) Allocation. None on the record path, measured. See N1 for the scan.
- (f) Codecs. All offsets and widths match the rules; a compile-time check makes fields and reserved ranges cover each of the 64 bytes exactly once. Setters write their own field only, so a reserved byte keeps what it holds. The rules want reserved bytes zero at all times; intake never writes them, so they stay zero from the zeroed start. It does not repair or report a damaged one.

House rules: no `unsafe`, clock, hash map, floating point, real name or performance number in the part. Every `@spec` id cited in the part exists.

## What I ran

`~/projects/card-year-run/scratch/code-ops/gym/card-year/tests/insp-ops.rs`, in that copy:
`cargo test -p nc-gym-card --test insp-ops -- --nocapture`, then the same with `--release`. Six of six pass in both.

- `chain_equals_model_and_allocates_nothing`: a model on `i128`, written from the rules text, against the chain: 6 parameter sets (N = 65,535; slot ids near 2^32; C = 121; the smallest run) x 1,000,000 records, edited at boundaries, on hostile slots. Verdict, all 64 slot bytes and all record bytes compared; allocations counted.
  Both builds: `CHAIN emit/drop/reject [19678, 3136886, 2843436] digest 204d1b462b6a97f3`
- `each_operator_alone_on_noise_never_panics`: each operator called directly, 3,000,000 records, half of them noise. Both builds: `ALONE digest 7fc2549f85873f3e`
- `engine_equals_model_in_every_partition`: 60,000 records through the pipeline in the 4 partitions and 4 batch sizes; egress, dead letters and table equal the model's. Only 15 records were emitted, so emission inside the engine is thinly covered here.
- `codecs_and_dates_at_their_edges`, `months_touched_equals_a_count_of_distinct_months`: `locate` and its inverses; 80,000 days counted one by one; 3,000 random ranges.
- `the_allocation_counter_counts`: the counter is live.

The model test is not blind: three mutants of `issuer.rs` (`>` to `>=` in the funds test, `>=` to `>` at 16 entries, `legs == 0` for bit 1) each failed it. All mutants are reverted. The part's own tests also pass in release (`ops` 92, `wire` 62).

## Looked hardest at / did not check

Hardest: the window and log boundaries, the funds comparison at equality and at the `i64` limits, block membership near 2^32, unowned bytes, hidden allocation.
Not checked: settlement, `run`, file sinks and commits; `describe` and `classify` beyond reading; any big-endian or 32-bit target; the engine's own thread safety. No file under `gym/card-year/oracle/` was opened; cargo compiled that crate as a dependency of the package.
