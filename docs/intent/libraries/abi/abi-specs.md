# ABI — EARS Specs (`NC-LIB-ABI`)

Design: `abi-design.md`. Markers: `[x]` implemented, `[ ]` active gap, `[D]` deferred.

## Layout

- [ ] **NC-LIB-ABI-001** — The ABI shall define `WireRecord` as exactly 128 bytes with every field at the offset and width listed in `NCWIRE.cpy`.
- [ ] **NC-LIB-ABI-002** — The ABI shall define `SavepointHeader` as exactly 128 bytes with every field at the offset and width listed in `NCSVPT.cpy`.
- [ ] **NC-LIB-ABI-003** — The ABI shall define `StateSlot` as exactly 64 bytes, with the ACCOUNT profile fields at the offsets listed in `NCSTATE.cpy`.
- [ ] **NC-LIB-ABI-004** — The ABI shall define `OpInfo` as exactly 64 bytes and `OpCtx` as exactly 24 bytes with the offsets listed in `NCOPABI.cpy`.
- [ ] **NC-LIB-ABI-005** — The ABI shall define `RingHeader` (used for cross-process shared-memory SPSC rings) as exactly 384 bytes with `producer_cursor` at offset 128 and `consumer_cursor` at offset 256.
- [ ] **NC-LIB-ABI-006** — The ABI shall encode every multi-byte integer field in little-endian two's complement.
- [ ] **NC-LIB-ABI-007** — If `nanocrick_abi.h` is compiled for a big-endian target, then the compilation shall fail.
- [ ] **NC-LIB-ABI-008** — `nanocrick_abi.h` shall compile without diagnostics under C11 and C++17 with `-Wall -Wextra -Wpadded`.
- [ ] **NC-LIB-ABI-009** — The layout conformance check shall produce identical field-offset and struct-size listings for every entry in `fields.txt` (including draft and deferred layouts and profiles) from the C header, the copybooks compiled in fixed format, the copybooks compiled in free format, the Rust binding, the Go binding and the Elixir binding.
- [ ] **NC-LIB-ABI-010** — The Rust and Go bindings shall assert the size of every ABI struct and the offset of every ABI field in `fields.txt` at compile time.
- [ ] **NC-LIB-ABI-011** — The Elixir binding shall decode and re-encode any 128-byte record to identical bytes.
- [D] **NC-LIB-ABI-014** — Where `NC_PROFILE_ACCOUNT_WINDOWED` (`3`) is enabled, `StateSlot` shall place `window_head` (`u16`) at bytes `35..36`, reserved zeros at bytes `37..39`, and `window_buckets` (`12×u16`) at bytes `40..63` as defined in `NCSTATE.cpy`.
- [D] **NC-LIB-ABI-015** — Where `NC_LAYOUT_ECS_COMMAND` (`3`) and `NC_PROFILE_ENTITY` (`2`) are enabled (`NC-ZOO`), `category_code` shall encode `1 SPAWN`, `2 SET_VELOCITY`, `3 DAMAGE`, `4 DESPAWN`, `5 ABILITY`, and `6 SET_ROTATION` (with `amount == 0` required for `SET_VELOCITY`, `DESPAWN`, and `ABILITY`), and `NC-STATE-SLOT` (`SS-ENTITY`) shall place micrometer position fields `SSE-POS-X-UM` (`pos_x_um`) at bytes `0..3` and `SSE-POS-Y-UM` (`pos_y_um`) at bytes `4..7`.

## Integrity

- [ ] **NC-LIB-ABI-012** — Where `record_flags` bit 0 is set, `record_crc32` shall equal CRC-32/ISO-HDLC computed over all 128 record bytes with bytes 40..43 taken as zero.
- [ ] **NC-LIB-ABI-013** — The CRC implementation in every runtime shall produce `0x3c86bce7` for the fraud known-answer record in `abi-design.md` §11.

## Validation (ordered; first failure wins)

- [ ] **NC-LIB-ABI-020** — If an ingress record has `record_flags` bit 0 set and its CRC does not match, then the host shall route it to the DLQ with reason `CRC_MISMATCH` (4).
- [ ] **NC-LIB-ABI-021** — If an ingress record's `status_flag` is `0x00` or outside {`0x01`, `0x02`, `0xEE`, `0xFC`, `0xFE`, `0xFF`}, then the host shall route it to the DLQ with reason `UNKNOWN_STATUS` (2).
- [ ] **NC-LIB-ABI-022** — If an ingress record's `status_flag` is `0x02`, then the host shall route it to the DLQ with reason `UNEXPECTED_STATUS` (3).
- [ ] **NC-LIB-ABI-023** — If an ingress record's `status_flag` is `0xEE`, then the host shall route it to the DLQ with reason `POISON_MARKED` (1).
- [ ] **NC-LIB-ABI-024** — If an ingress record has a non-zero value in `record_flags` bits 1..7, `dlq_op_index`, `dlq_reason` or any `op_scratch` byte, then the host shall route it to the DLQ with reason `RESERVED_NONZERO` (5).
- [ ] **NC-LIB-ABI-025** — If a TICK, END_OF_STREAM or CHECKPOINT record has a non-zero `layout_id`, `domain_id`, `category_code`, `primary_value`, `secondary_value` or payload byte, then the host shall route it to the DLQ with reason `MALFORMED_CONTROL` (10).
- [ ] **NC-LIB-ABI-026** — If a CHECKPOINT record's `sequence_id` is less than or equal to the last committed epoch, then the host shall route it to the DLQ with reason `BARRIER_REGRESSION` (9).
- [ ] **NC-LIB-ABI-027** — If a data record's `layout_id` is outside 1..5, then the host shall route it to the DLQ with reason `UNKNOWN_LAYOUT` (6).
- [ ] **NC-LIB-ABI-028** — If a data record's `layout_id` differs from the pipeline's configured layout, then the host shall route it to the DLQ with reason `LAYOUT_MISMATCH` (7).
- [ ] **NC-LIB-ABI-029** — If a data record's `domain_id` is greater than or equal to `slot_count`, then the host shall route it to the DLQ with reason `DOMAIN_OUT_OF_RANGE` (8).
- [ ] **NC-LIB-ABI-030** — When an ingress record fails more than one validation check, the host shall assign the reason of the first failing check in the exact 6-step precedence order of `abi-design.md` §5 (`CRC_MISMATCH` [4] → status `UNKNOWN_STATUS`/`UNEXPECTED_STATUS`/`POISON_MARKED` [2,3,1] → `RESERVED_NONZERO` [5] → control `MALFORMED_CONTROL`/`BARRIER_REGRESSION` [10,9] or data `UNKNOWN_LAYOUT`/`LAYOUT_MISMATCH`/`DOMAIN_OUT_OF_RANGE` [6,7,8] → operator [11,12,13]).
- [ ] **NC-LIB-ABI-031** — When the host routes a record to the DLQ, the DLQ record shall equal the original ingress record bytes (with `op_scratch` zeroed back to ingress zeros) except bytes 45..47, which shall hold `dlq_op_index` (`0xFF` for host validation, otherwise the 0-based operator chain index `0..op_count-1`) and `dlq_reason`, and `record_crc32` shall not be recomputed.

## Egress

- [ ] **NC-LIB-ABI-040** — When a record is emitted, the host shall set `status_flag` to `0x02`, zero all `op_scratch` bytes, and recompute `record_crc32` if `record_flags` bit 0 is set, before writing it to egress.

## Operator ABI

- [ ] **NC-LIB-ABI-050** — A Tier-1 operator library shall export `nc_op_abi_version`, `nc_op_info`, `nc_op_apply` and `nc_op_apply_batch` (returning `uint32_t` = records processed) with the signatures in `nanocrick_abi.h`, or their `nc_op_<name>_` prefixed forms (with `.` in `<name>` replaced by `_`).
- [ ] **NC-LIB-ABI-051** — If an operator reports an ABI version other than 1 from either `nc_op_abi_version()` or `nc_op_info()->abi_version`, then pipeline construction shall fail with `NC-E-ABI-MISMATCH` (exit code 78).
- [ ] **NC-LIB-ABI-052** — If an operator's `profile_id` or `layout_id` differs from the pipeline's, then pipeline construction shall fail with `NC-E-PROFILE-MISMATCH` (exit code 78).
- [ ] **NC-LIB-ABI-053** — When the first operator in the chain returns REJECT, the host shall restore that operator's owned slot and scratch bytes to their values before the call and route the record to the DLQ with `dlq_op_index = 0` and reason `OPERATOR_REJECT` (11).
- [ ] **NC-LIB-ABI-054** — If an operator at index `k` returns EMIT when it is not the last operator, REJECT when it is not the first operator, or a value outside 0..3, then the host shall restore only operator `k`'s owned slot and scratch bytes (preserving the slot writes of operators `0..k−1`) and route the record to the DLQ with `dlq_op_index = k` and reason `OPERATOR_PROTOCOL` (13).
- [ ] **NC-LIB-ABI-055** — When `nc_op_apply_batch` is called, the operator shall process records in index order (so a repeated slot pointer observes earlier writes), stop immediately at the first record that produces `REJECT` or a protocol failure, and return the count of records processed (`1..n`) so the host can restore that operator's owned slot and scratch bytes, dead-letter the failing record, and resume at the next record.
- [D] **NC-LIB-ABI-056** — If a Tier-2 wasm operator traps at index `k`, then the host shall restore operator `k`'s owned slot and scratch bytes and route the record to the DLQ with `dlq_op_index = k` and reason `OPERATOR_TRAP` (12).
- [D] **NC-LIB-ABI-057** — Where Operator ABI v2 record-emitting operators are enabled, the operator invocation shall write zero or more output `WireRecord`s into a caller-supplied pre-allocated output slice (and optional `AudioEventRecord` ring) without heap allocation.
- [D] **NC-LIB-ABI-058** — Where the tick-handler extension is enabled (`NC-ZOO`), `OpCtx` shall carry `current_tick` and `last_checkpoint_tick` in addition to `epoch_id`, `op_index`, `op_count`, and `abi_version`.
