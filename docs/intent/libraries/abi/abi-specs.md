# ABI — EARS Specs (`NC-LIB-ABI`)

Design: `abi-design.md`. Markers: `[x]` implemented, `[ ]` active gap, `[D]` deferred.

## Layout

- [x] **NC-LIB-ABI-001** — The ABI shall define `WireRecord` as exactly 128 bytes with every field at the offset and width listed in `NCWIRE.cpy`.
- [x] **NC-LIB-ABI-002** — The ABI shall define `SavepointHeader` as exactly 128 bytes with every field at the offset and width listed in `NCSVPT.cpy`.
- [x] **NC-LIB-ABI-003** — The ABI shall define `StateSlot` as exactly 64 bytes, with the ACCOUNT profile fields at the offsets listed in `NCSTATE.cpy`.
- [x] **NC-LIB-ABI-004** — The ABI shall define `OpInfo` as exactly 64 bytes and `OpCtx` as exactly 24 bytes with the offsets listed in `NCOPABI.cpy`.
- [x] **NC-LIB-ABI-005** — The ABI shall define `RingHeader` (used for cross-process shared-memory SPSC rings) as exactly 384 bytes with `producer_cursor` at offset 128 and `consumer_cursor` at offset 256.
- [x] **NC-LIB-ABI-006** — The ABI shall encode every multi-byte integer field in little-endian two's complement.
- [x] **NC-LIB-ABI-007** — If `nanocrick_abi.h` is compiled for a big-endian target, then the compilation shall fail.
- [x] **NC-LIB-ABI-008** — `nanocrick_abi.h` shall compile without diagnostics under C11 and C++17 with `-Wall -Wextra -Wpadded`.
- [ ] **NC-LIB-ABI-009** — The layout conformance check shall produce identical field-offset and struct-size listings for every entry in `fields.txt` (including draft and deferred layouts and profiles) from the C header, the copybooks compiled in fixed format, the copybooks compiled in free format, the Rust binding, the Go binding and the Elixir binding.
- [ ] **NC-LIB-ABI-010** — The Rust and Go bindings shall assert the size of every ABI struct and the offset of every ABI field in `fields.txt` at compile time.
- [ ] **NC-LIB-ABI-011** — The Elixir binding shall decode and re-encode any 128-byte record to identical bytes.
- [D] **NC-LIB-ABI-014** — Where `NC_PROFILE_ACCOUNT_WINDOWED` (`3`) is enabled, `StateSlot` shall place `window_head` (`u16`) at bytes `35..36`, reserved zeros at bytes `37..39`, and `window_buckets` (`12×u16`) at bytes `40..63` as defined in `NCSTATE.cpy`.
- [ ] **NC-LIB-ABI-015** — Where `NC_LAYOUT_ECS_COMMAND` (`3`) and `NC_PROFILE_ENTITY` (`2`) are enabled (`NC-ZOO`), `category_code` shall encode `1 SPAWN`, `2 SET_VELOCITY`, `3 DAMAGE`, `4 DESPAWN`, `5 ABILITY`, and `6 SET_ROTATION` (with `amount == 0` required for `SET_VELOCITY`, `DESPAWN`, and `ABILITY`), and `NC-STATE-SLOT` (`SS-ENTITY`) shall place micrometer position fields `SSE-POS-X-UM` (`pos_x_um`) at bytes `0..3`, `SSE-POS-Y-UM` (`pos_y_um`) at bytes `4..7` and `SSE-POS-Z-UM` (`pos_z_um`) at bytes `40..43`, with `SSE-VEL-Z-MM-S` (`vel_z_mm_s`) at `44..47`, `WR-PAYLOAD-ECS` carrying `WRE-POS-Z-UM` and `WRE-VEL-Z-MM-S` at payload offsets `24` and `28`, and `NC-AUDIO-EVENT` carrying `AE-POS-Z-MM` at offset `28`.
- [x] **NC-LIB-ABI-016** — Where `NC_PROFILE_TUBULIN_DIMER` (`4`) is used, `StateSlot` shall place `disorder_seed` (`u64`) at bytes `0..7`, `frame_index` (`u32`) at `8..11`, `site_present[8]` at `12..19`, `dimer_flags` at `20`, and reserved zero bytes at `21..63`, as defined in `NCSTATE.cpy` `SS-TUBULIN-DIMER`.
- [x] **NC-LIB-ABI-017** — Every line of every copybook in `libraries/abi/copybooks/` shall be at most 72 columns long and contain no tab character, so that GnuCOBOL reads the same text in fixed format (which ignores columns 73 and beyond) and in free format.

## Integrity

- [x] **NC-LIB-ABI-012** — Where `record_flags` bit 0 is set, `record_crc32` shall equal CRC-32/ISO-HDLC computed over all 128 record bytes with bytes 40..43 taken as zero.
- [ ] **NC-LIB-ABI-013** — The CRC implementation in every runtime shall produce `0x3c86bce7` for the fraud known-answer record in `abi-design.md` §11.

## Validation (ordered; first failure wins)

- [x] **NC-LIB-ABI-020** — If an ingress record has `record_flags` bit 0 set and its CRC does not match, then the host shall route it to the DLQ with reason `CRC_MISMATCH` (4).
- [x] **NC-LIB-ABI-021** — If an ingress record's `status_flag` is `0x00` or outside {`0x01`, `0x02`, `0xEE`, `0xFC`, `0xFE`, `0xFF`}, then the host shall route it to the DLQ with reason `UNKNOWN_STATUS` (2).
- [x] **NC-LIB-ABI-022** — If an ingress record's `status_flag` is `0x02`, then the host shall route it to the DLQ with reason `UNEXPECTED_STATUS` (3).
- [x] **NC-LIB-ABI-023** — If an ingress record's `status_flag` is `0xEE`, then the host shall route it to the DLQ with reason `POISON_MARKED` (1).
- [x] **NC-LIB-ABI-024** — If an ingress record has a non-zero value in `record_flags` bits 1..7, `dlq_op_index`, `dlq_reason` or any `op_scratch` byte, then the host shall route it to the DLQ with reason `RESERVED_NONZERO` (5).
- [x] **NC-LIB-ABI-025** — If a TICK, END_OF_STREAM or CHECKPOINT record has a non-zero `layout_id`, `domain_id`, `category_code`, `primary_value`, `secondary_value` or payload byte, then the host shall route it to the DLQ with reason `MALFORMED_CONTROL` (10).
- [x] **NC-LIB-ABI-026** — If a CHECKPOINT record's `sequence_id` is less than or equal to the last committed epoch, then the host shall route it to the DLQ with reason `BARRIER_REGRESSION` (9).
- [x] **NC-LIB-ABI-027** — If a data record's `layout_id` is outside 1..5, then the host shall route it to the DLQ with reason `UNKNOWN_LAYOUT` (6).
- [x] **NC-LIB-ABI-028** — If a data record's `layout_id` differs from the pipeline's configured layout, then the host shall route it to the DLQ with reason `LAYOUT_MISMATCH` (7).
- [x] **NC-LIB-ABI-029** — If a data record's `domain_id` is greater than or equal to `slot_count`, then the host shall route it to the DLQ with reason `DOMAIN_OUT_OF_RANGE` (8).
- [x] **NC-LIB-ABI-030** — When an ingress record fails more than one validation check, the host shall assign the reason of the first failing check in the exact 6-step precedence order of `abi-design.md` §5 (`CRC_MISMATCH` [4] → status `UNKNOWN_STATUS`/`UNEXPECTED_STATUS`/`POISON_MARKED` [2,3,1] → `RESERVED_NONZERO` [5] → control `MALFORMED_CONTROL`/`BARRIER_REGRESSION` [10,9] or data `UNKNOWN_LAYOUT`/`LAYOUT_MISMATCH`/`DOMAIN_OUT_OF_RANGE` [6,7,8] → operator `OPERATOR_REJECT` [11]; reasons 12 and 13 are produced only by the deferred Tier-2 sandbox).
- [x] **NC-LIB-ABI-031** — When the host routes a record to the DLQ, the DLQ record shall equal the byte-exact original ingress record (including its ingress `op_scratch` bytes) except bytes 45..47, which shall hold `dlq_op_index` (`NC_DLQ_OP_HOST` = `0xFF` for host validation, otherwise the 0-based operator chain index) and `dlq_reason`, and `record_crc32` shall not be recomputed.

## Egress

- [x] **NC-LIB-ABI-040** — When a record is emitted, the host shall set `status_flag` to `0x02`, zero all `op_scratch` bytes, and recompute `record_crc32` if `record_flags` bit 0 is set, before writing it to egress.

## Operator ABI

- [x] **NC-LIB-ABI-050** — A Tier-1 operator library shall export `nc_op_abi_version`, `nc_op_info`, `nc_op_apply` and `nc_op_apply_batch` (with `nc_op_apply` returning a `uint8_t` verdict and `nc_op_apply_batch` returning `uint32_t m` per `NC-LIB-ABI-055`) with the signatures in `nanocrick_abi.h`, or their `nc_op_<name>_` prefixed forms (with `.` in `<name>` replaced by `_`).
- [x] **NC-LIB-ABI-051** — If an operator reports an ABI version other than 1 from either `nc_op_abi_version()` or `nc_op_info()->abi_version`, then pipeline construction shall fail with `NC-E-ABI-MISMATCH` (exit code 78).
- [x] **NC-LIB-ABI-052** — If an operator's `profile_id` or `layout_id` differs from the pipeline's, then pipeline construction shall fail with `NC-E-PROFILE-MISMATCH` (exit code 78).
- [x] **NC-LIB-ABI-053** — `NC_VERDICT_REJECT` (`3`) shall be valid only at `op_index == 0` and shall be returned before any write to `slot` or `op_scratch`; when the first operator returns `REJECT`, the host shall perform no slot restore and shall route the record to the DLQ with `dlq_op_index = 0` and reason `OPERATOR_REJECT` (`11`).
- [x] **NC-LIB-ABI-054** — If a Tier-1 operator at index `k` returns `EMIT` (`1`) when it is not the last operator, `REJECT` (`3`) when `k != 0`, a verdict value outside `0..3`, or a changed verdict on a record it had to skip under `NC-LIB-ABI-055` (reported as `bad_verdict`), then the runtime shall treat it as a fatal protocol violation (`exit 70`, `stop = "error"`, `code = "NC-E-OPERATOR-PROTOCOL"`, reporting the operator index, `sequence_id`, and violation kind on `stderr`) with no DLQ record, no slot restore, and no savepoint commit, while keeping `OPERATOR_TRAP` (`12`) and `OPERATOR_PROTOCOL` (`13`) reserved in the DLQ reason code space for the Tier-2 sandbox.
- [x] **NC-LIB-ABI-055** — When `nc_op_apply_batch` is called (`n >= 1`, `verdicts` in/out where operator `j > 0` skips any record whose incoming `verdicts[i] != NC_VERDICT_PASS` and leaves `verdicts[i]` unchanged), the operator shall process records in index order, write the verdicts of the records it ran in `verdicts[0..m-1]` (skipped records count toward `m` and keep their incoming verdict, so a batch whose records are all skipped returns `n`), stop immediately at the first record that returns `REJECT` or a protocol failure, and return `m` (`1..n`) including the failing record at `verdicts[m - 1]`, and the host shall always inspect `verdicts[m - 1]` (even when `m == n`) and resume at `recs + m`.
- [x] **NC-LIB-ABI-059** — If a Tier-1 operator panics, traps or raises an exception (in `nc-rust`, caught with `catch_unwind` in a build using `panic = "unwind"`), then the runtime shall halt with exit code 70, `stop = "error"` and `code = "NC-E-OPERATOR-TRAP"`, reporting the operator index, `sequence_id` and violation kind on `stderr`, with no DLQ record, no slot restore and no savepoint commit.
- [ ] **NC-LIB-ABI-060** — Every runtime shall carry operator verdicts as `uint8_t` (the single-record `apply` return value, every `verdicts[i]`, and the host's in-ring copy) and shall treat a verdict value outside `0..3` as a protocol violation under `NC-LIB-ABI-054`, never narrowing, masking or clamping it; in `nc-elixir`, any verdict term other than `:pass`, `:emit`, `:drop` or `:reject` is the equivalent violation.
- [ ] **NC-LIB-ABI-061** — The ABI shall define the named constant `NC_DLQ_OP_HOST = 0xFF` (the `dlq_op_index` of host-validation DLQ records) in `nanocrick_abi.h`, `NCCONST.cpy`, and the Rust, Go and Elixir bindings.
- [x] **NC-LIB-ABI-062** — When the runtime halts with exit code 70 for a Tier-1 operator protocol violation or panic, it shall write nothing further to egress or DLQ (bytes beyond the last synced barrier are left for the next restore to truncate), report this run's counters up to the halt, and set `violation` to exactly one of `bad_verdict`, `misplaced_emit`, `misplaced_reject`, `ownership`, `write_before_reject`, `panic`.
- [D] **NC-LIB-ABI-056** — If a Tier-2 wasm operator traps or violates the operator protocol at index `k`, then the host shall discard the guest's linear-memory writes and route the record to the DLQ with `dlq_op_index = k` and reason `OPERATOR_TRAP` (`12`) or `OPERATOR_PROTOCOL` (`13`).
- [D] **NC-LIB-ABI-057** — Where Operator ABI v2 record-emitting operators are enabled, the operator invocation shall write zero or more output `WireRecord`s into a caller-supplied pre-allocated output slice (and optional `AudioEventRecord` ring) without heap allocation.
