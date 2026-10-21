# Runtime — EARS Specs (`NC-LIB-RT`)

Design: `runtime-design.md`. Markers: `[x]` implemented, `[ ]` active gap, `[D]` deferred.

## Pipeline Construction & Ownership Checks

- [ ] **NC-LIB-RT-001** — If any two operators in a pipeline's operator chain have overlapping `owned_slot_bytes` bitmasks or overlapping `owned_scratch_bytes` bitmasks, or if operator at 0-based chain index `k` (`0 <= k < op_count`) claims any scratch byte other than byte `k`, then pipeline construction shall fail with `NC-E-OWNERSHIP-OVERLAP` (exit code 78).
- [ ] **NC-LIB-RT-002** — In `nc-elixir`, if two operators own bytes within the same 8-byte word of `StateSlot` and either operator does not declare `STICKY_ONLY` (`NC_ALG_STICKY_ONLY`, meaning every byte the operator owns that shares an 8-byte word with another operator's owned byte is a sticky `0→1` flag), then pipeline construction shall fail with `NC-E-OWNERSHIP-OVERLAP` (exit code 78).
- [ ] **NC-LIB-RT-003** — If the stage partition list contains a zero entry or does not sum to the operator chain length `n`, then pipeline construction shall fail with `NC-E-PARTITION` (exit code 78).
- [ ] **NC-LIB-RT-004** — If `slot_count` is zero, `ring_capacity` is zero or not a power of two, `batch_size` is zero, or `--stop-at-epoch E` has `E == 0` or `E <= restored_epoch`, then the runtime shall fail with `NC-E-USAGE` (exit code 64).

## Stage Rings, Tombstone Ordering & Runtime Ownership Verification

- [ ] **NC-LIB-RT-010** — When a pipeline is configured with `S` stages (`S >= 2`), the runtime shall execute each stage in its own thread (`nc-rust`), goroutine (`nc-go`), or GenStage process (`nc-elixir`) connected to the next stage by an in-memory bounded SPSC ring (or bounded GenStage demand queue) of capacity `ring_capacity`.
- [ ] **NC-LIB-RT-011** — When a record is dead-lettered (`DEAD(reason, op_index)`) or dropped (`DONE_DROP`) at any stage prior to the terminal stage, the stage shall forward the record through all remaining stage rings as a tombstone that skips downstream operators.
- [ ] **NC-LIB-RT-012** — Only the terminal stage shall write records to the egress sink and the DLQ sink, emitting both streams in strictly ascending `ingress_index` order.
- [ ] **NC-LIB-RT-013** — Where `--verify-ownership` is enabled, before each operator call at index `k` the host shall snapshot all 64 slot bytes in single-stage partitions (`S == 1`) or the slot bytes not owned by operators in other stages in multi-stage partitions (`S >= 2`) together with the 128-byte record, and if any checked slot byte outside `owned_slot_bytes` or any record byte outside `owned_scratch_bytes` was modified, restore operator `k`'s owned slot bytes (and any unowned bytes in the same stage), restore the original ingress record bytes before setting `dlq_op_index = k` and `dlq_reason`, and route the record to the DLQ with reason `OPERATOR_PROTOCOL` (`13`).

## Barriers, Ticks & Stream Termination

- [ ] **NC-LIB-RT-020** — When Stage 0 encounters a valid `CHECKPOINT` (`0xFF`) record, it shall end the current batch at the barrier, forward the barrier to the next stage, and read no further ingress records until the committer signals barrier completion.
- [ ] **NC-LIB-RT-021** — When any intermediate stage receives a `CHECKPOINT` (`0xFF`) record, it shall finish processing all prior records in its input ring, forward the barrier to the next stage, and pause until the committer signals barrier completion.
- [ ] **NC-LIB-RT-022** — When the terminal stage receives a `CHECKPOINT` (`0xFF`) record at `ingress_index`, it shall flush and `fdatasync` the egress sink and DLQ sink, merge all private dirty bitmaps, execute the A/B savepoint commit (`NC-LIB-STATE-023`) with `ingress_record_offset = ingress_index + 1` and `barrier_timestamp_ns = rec.timestamp_ns`, and signal completion to all stages.
- [ ] **NC-LIB-RT-023** — When `--stop-at-epoch E` is set (`E > restored_epoch`), if epoch `E` commits then all stages shall exit cleanly without reading or processing any record after that barrier (`"stop": "stop_at_epoch"`, exit code 0), and if input ends before epoch `E` is reached then the runtime shall exit normally (`"stop": "end_of_input"` or `"end_of_stream"`, exit code 0).
- [ ] **NC-LIB-RT-024** — When a pipeline without a tick handler receives a valid `TICK` (`0xFC`) record, the runtime shall advance `ingress_index` and `records_control` without invoking operators or writing to egress or DLQ.
- [ ] **NC-LIB-RT-025** — When Stage 0 encounters a valid `END_OF_STREAM` (`0xFE`) record or reaches EOF at a 128-byte record boundary, the runtime shall stop reading further input (ignoring any bytes after `END_OF_STREAM`), drain all stages, flush and `fdatasync` egress and DLQ, and exit with code 0 (`"stop": "end_of_stream"` or `"end_of_input"`) without committing a savepoint.
- [ ] **NC-LIB-RT-026** — If Stage 0 reaches EOF before `END_OF_STREAM` (`0xFE`) with a trailing byte count in `1..127` (not a multiple of 128 bytes), then the runtime shall drain and sync prior complete records and fail with `NC-E-INPUT-TRUNCATED` (exit code 65, `"stop": "error"`) without committing a savepoint.
- [D] **NC-LIB-RT-027** — Where a tick handler hook is registered on the pipeline (`NC-ZOO`), receiving a valid `TICK` (`0xFC`) record shall drain all prior records across stages, invoke the tick handler deterministically over the state table, and advance `ingress_index` before resuming record processing.

## Per-Runtime Arithmetic & Memory Safety

- [ ] **NC-LIB-RT-030** — All host runtimes (`nc-rust`, `nc-go`, `nc-elixir`) shall perform integer additions, subtractions, and multiplications using wrapping two's-complement semantics at the field's bit width and integer division using truncation toward zero (`div/2` in Elixir).
- [ ] **NC-LIB-RT-031** — In `nc-elixir`, live state shall be stored in an `:atomics` array of `slot_count * 8` unsigned 64-bit words, masking every arithmetic result with `Bitwise.band(x, 0xFFFF_FFFF_FFFF_FFFF)` and updating shared-word sticky flag bytes via an idempotent `set_flag/2` that reads the 64-bit word with `:atomics.get/2` and calls `:atomics.add(ref, word, 1 <<< (8 * byte_offset))` only when that byte is `0`.
- [ ] **NC-LIB-RT-032** — In `nc-rust`, `SlotRef` shall read and write slot fields through raw-pointer field accessors without constructing `&mut StateSlot` references across concurrent stage threads.
- [ ] **NC-LIB-RT-033** — In `nc-rust` and `nc-go`, steady-state record processing after pipeline warm-up shall perform zero heap allocations per record (`Characteristic C2`).
- [ ] **NC-LIB-RT-034** — During pipeline execution (`Characteristic C3`), peak resident set size (RSS) in `nc-rust` and `nc-go` shall not exceed `slot_count * 64 + stages * ring_capacity * 160 + batch_size * 128 * 2 + 32 MiB`, and in all three runtimes (`nc-rust`, `nc-go`, `nc-elixir`) the peak RSS difference between `10^7` and `10^6` processed records shall be less than `4 MiB`.

## CLI & Reporting Contract

- [ ] **NC-LIB-RT-040** — Each runtime CLI (`nc-rust`, `nc-go`, `nc-elixir`) shall accept `run --in PATH --out PATH --dlq PATH --savepoint BASE --profile P --layout L --slots N --operators OPS --partition PART [--batch B] [--ring R] [--stop-at-epoch E] [--verify-ownership]` (accepting both symbolic names and numeric IDs for `--profile` and `--layout`, plus `--topology-stages 1|2|3` as an alias for `--partition 3|2,1|1,1,1`) as well as `savepoint verify|export|inspect`, and `nc-rust` shall additionally accept `--operator-impl native|c-ffi` (default `native`).
- [ ] **NC-LIB-RT-041** — On every process exit, the runtime CLI shall emit a single-line JSON report to `stderr` containing string `code`, this-run counters `records_in` (counting every consumed record including control records and `END_OF_STREAM`, excluding the barrier re-read at restore), `records_out`, `records_dlq`, `records_dropped`, `records_control`, and `epochs_committed`, `last_epoch`, `stop` (`"end_of_input" | "end_of_stream" | "stop_at_epoch"` on exit 0, `"error"` on non-zero exit), and `elapsed_ns`, and shall exit with the sysexits code specified in `runtime-design.md` §7.
- [ ] **NC-LIB-RT-042** — When `nc-rust` is invoked with `--operator-impl c-ffi`, it shall resolve the Tier-1 C ABI symbols `nc_op_<name>_*` (falling back to `nc_op_*`) for each operator in `--operators` and produce byte-identical `egress`, `dlq`, and `savepoint export` files to `--operator-impl native`.

## M5 Hardware-Sympathetic Optimizations (`[D]`)

- [D] **NC-LIB-RT-050** — Where M5 optimization flags (`--opt-thp`, `--opt-prefetch`, `--opt-pcore-shard`, `--opt-io-uring`, `--opt-odirect`, `--opt-nt-stores`, `--opt-radix-batch`) are enabled in `nc-rust`, the runtime shall produce byte-identical egress, DLQ, and `savepoint export` files to an unflagged baseline run.
