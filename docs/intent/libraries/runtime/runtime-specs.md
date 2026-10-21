# Runtime — EARS Specs (`NC-LIB-RT`)

Design: `runtime-design.md`. Markers: `[x]` implemented, `[ ]` active gap, `[D]` deferred.

## Pipeline Construction & Ownership Checks

- [ ] **NC-LIB-RT-001** — If any two operators in a pipeline's operator chain have overlapping `owned_slot_bytes` bitmasks or overlapping `owned_scratch_bytes` bitmasks, or if operator at 0-based chain index `k` (`0 <= k < op_count`) claims any scratch byte other than byte `k`, then pipeline construction shall fail with `NC-E-OWNERSHIP-OVERLAP` (exit code 78).
- [ ] **NC-LIB-RT-002** — In `nc-elixir`, if two operators own bytes within the same 8-byte word of `StateSlot` and either operator does not declare `STICKY_ONLY` (`NC_ALG_STICKY_ONLY`, meaning every byte the operator owns that shares an 8-byte word with another operator's owned byte is a sticky `0→1` flag), then pipeline construction shall fail with `NC-E-OWNERSHIP-OVERLAP` (exit code 78).
- [ ] **NC-LIB-RT-003** — If the stage partition list contains a zero entry or does not sum to the operator chain length `n`, then pipeline construction shall fail with `NC-E-PARTITION` (exit code 78).
- [ ] **NC-LIB-RT-004** — If `ring_capacity` is zero or not a power of two, or `batch_size` is zero, then pipeline construction shall fail with `NC-E-USAGE` (exit code 64).

## Stage Rings, Tombstone Ordering & Runtime Ownership Verification

- [ ] **NC-LIB-RT-010** — When a pipeline is configured with `S` stages (`S >= 2`), the runtime shall execute each stage in its own thread (`nc-rust`), goroutine (`nc-go`), or GenStage process (`nc-elixir`) connected to the next stage by a bounded SPSC ring (or bounded GenStage demand queue) of capacity `ring_capacity`.
- [ ] **NC-LIB-RT-011** — When a record is dead-lettered (`DEAD(reason, stage)`) or dropped (`DONE_DROP`) at any stage prior to the terminal stage, the stage shall forward the record through all remaining stage rings as a tombstone that skips downstream operators.
- [ ] **NC-LIB-RT-012** — Only the terminal stage shall write records to the egress sink and the DLQ sink, emitting both streams in strictly ascending `ingress_index` order.
- [ ] **NC-LIB-RT-013** — Where `--verify-ownership` is enabled, the host shall snapshot the record and slot before each operator call and, if any byte outside the operator's `owned_slot_bytes` or `owned_scratch_bytes` was modified, restore the slot snapshot, restore the original ingress record bytes before setting `dlq_stage` and `dlq_reason`, and route the record to the DLQ with reason `OPERATOR_PROTOCOL` (`13`).

## Barriers, Ticks & Stream Termination

- [ ] **NC-LIB-RT-020** — When Stage 0 encounters a valid `CHECKPOINT` (`0xFF`) record, it shall end the current batch at the barrier, forward the barrier to the next stage, and read no further ingress records until the committer signals barrier completion.
- [ ] **NC-LIB-RT-021** — When any intermediate stage receives a `CHECKPOINT` (`0xFF`) record, it shall finish processing all prior records in its input ring, forward the barrier to the next stage, and pause until the committer signals barrier completion.
- [ ] **NC-LIB-RT-022** — When the terminal stage receives a `CHECKPOINT` (`0xFF`) record at `ingress_index`, it shall flush and `fdatasync` the egress sink and DLQ sink, merge all private dirty bitmaps, execute the A/B savepoint commit (`NC-LIB-STATE-023`) with `ingress_record_offset = ingress_index + 1` and `barrier_timestamp_ns = rec.timestamp_ns`, and signal completion to all stages.
- [ ] **NC-LIB-RT-023** — When `--stop-at-epoch E` is set and the commit for epoch `E` completes, all stages shall exit cleanly without reading or processing any record after that barrier (`StopReason::StopAtEpoch(E)`, exit code 0).
- [ ] **NC-LIB-RT-024** — When a pipeline without a tick handler receives a valid `TICK` (`0xFC`) record, the runtime shall advance `ingress_index` without invoking operators or writing to egress or DLQ.
- [ ] **NC-LIB-RT-025** — When Stage 0 encounters a valid `END_OF_STREAM` (`0xFE`) record or reaches EOF at a 128-byte record boundary, the runtime shall stop reading further input, drain all stages, flush and `fdatasync` egress and DLQ, and exit with code 0 without committing a savepoint.
- [ ] **NC-LIB-RT-026** — If the ingress file ends with a trailing byte count in `1..127` (not a multiple of 128 bytes), then the runtime shall drain and sync prior complete records and fail with `NC-E-INPUT-TRUNCATED` (exit code 65) without committing a savepoint.
- [D] **NC-LIB-RT-027** — Where a tick handler hook is registered on the pipeline (`NC-ZOO`), receiving a valid `TICK` (`0xFC`) record shall drain all prior records across stages, invoke the tick handler deterministically over the state table, and advance `ingress_index` before resuming record processing.

## Per-Runtime Arithmetic & Memory Safety

- [ ] **NC-LIB-RT-030** — All host runtimes (`nc-rust`, `nc-go`, `nc-elixir`) shall perform integer additions, subtractions, and multiplications using wrapping two's-complement semantics at the field's bit width and integer division using truncation toward zero (`div/2` in Elixir).
- [ ] **NC-LIB-RT-031** — In `nc-elixir`, live state shall be stored in an `:atomics` array of `slot_count * 8` unsigned 64-bit words, masking every arithmetic result with `Bitwise.band(x, 0xFFFF_FFFF_FFFF_FFFF)` and updating shared-word sticky flag bytes exclusively via `:atomics.add(ref, word, 1 <<< (8 * byte_offset))`.
- [ ] **NC-LIB-RT-032** — In `nc-rust`, `SlotRef` shall read and write slot fields through raw-pointer field accessors without constructing `&mut StateSlot` references across concurrent stage threads.
- [ ] **NC-LIB-RT-033** — In `nc-rust` and `nc-go`, steady-state record processing after pipeline warm-up shall perform zero heap allocations per record (`Characteristic C2`).
- [ ] **NC-LIB-RT-034** — Peak resident set size (RSS) during pipeline execution shall not exceed `slot_count * 64 + stages * ring_capacity * 160 + batch_size * 128 * 2 + 32 MiB` (`Characteristic C3`).

## CLI & Reporting Contract

- [ ] **NC-LIB-RT-040** — Each runtime CLI (`nc-rust`, `nc-go`, `nc-elixir`) shall accept `run --in PATH --out PATH --dlq PATH --savepoint BASE --profile P --layout L --slots N --operators OPS --partition PART [--batch B] [--ring R] [--stop-at-epoch E] [--verify-ownership]` (plus `--topology-stages 1|2|3` as an alias for `--partition 3|2,1|1,1,1`), and `nc-rust` shall additionally accept `--operator-impl native|c-ffi` (default `native`).
- [ ] **NC-LIB-RT-041** — On every process exit, the runtime CLI shall emit a single-line JSON report to `stderr` containing `code`, `records_in` (counting every consumed record including control records and `END_OF_STREAM`, and excluding the barrier re-read at restore), `records_out`, `records_dlq`, `epochs_committed`, `last_epoch`, `stop` (`"end_of_input" | "end_of_stream" | "stop_at_epoch"` on normal stops), and `elapsed_ns`, and shall exit with the sysexits code specified in `runtime-design.md` §7.
- [ ] **NC-LIB-RT-042** — When `nc-rust` is invoked with `--operator-impl c-ffi`, it shall execute the operator chain through the Tier-1 C ABI entry points (`nc_op_abi_version`, `nc_op_info`, `nc_op_apply`, `nc_op_apply_batch`) and produce byte-identical `egress`, `dlq`, and `savepoint export` files to `--operator-impl native`.

## M5 Hardware-Sympathetic Optimizations

- [D] **NC-LIB-RT-050** — Where M5 optimization flags (`--opt-thp`, `--opt-prefetch`, `--opt-pcore-shard`, `--opt-io-uring`, `--opt-odirect`, `--opt-nt-stores`, `--opt-radix-batch`) are enabled in `nc-rust`, the runtime shall produce byte-identical egress, DLQ, and `savepoint export` files to an unflagged baseline run.
