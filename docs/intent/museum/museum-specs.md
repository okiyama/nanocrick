# museum — EARS Specs (`NC-MUSEUM`)

Design: `museum-design.md`. Markers: `[x]` implemented, `[ ]` active gap, `[D]` deferred.

In these specs, "the handshake" is `museum/handshake/verify_handshake.sh`; "the reference chain" is the `NC-LIB-CONF` fraud operator chain `fraud.spend, fraud.velocity, fraud.geo`; "export" is the output of `nc-rust savepoint export` (`NC-LIB-STATE` canonical export).

## Handshake — Inputs and Configuration

- [x] **NC-MUSEUM-HS-001** — The handshake shall run its reference runs and relay for each `NC-LIB-CONF` golden fixture G1, G2 and G3, in that order.
- [x] **NC-MUSEUM-HS-002** — The handshake shall pass `--slots 3000 --profile account --layout fraud_auth --operators fraud.spend,fraud.velocity,fraud.geo --verify-ownership` to every reference run and every relay leg.
- [x] **NC-MUSEUM-HS-003** — The handshake shall pass no batch-size or ring-capacity flag to any reference run or relay leg.
- [x] **NC-MUSEUM-HS-004** — The handshake shall run every `nc-rust` invocation that executes the reference chain (all reference runs and relay leg 3) with `--operator-impl c-ffi`, so the C reference operators run through the Tier-1 C ABI.

## Handshake — Reference Runs

- [x] **NC-MUSEUM-HS-010** — The handshake shall start each reference run (`ref-e1`, `ref-e2`, `ref-full`) in its own newly created scratch directory holding that run's savepoint base, egress file and DLQ file.
- [x] **NC-MUSEUM-HS-011** — The handshake shall run reference run `ref-e1` as `nc-rust` with partition `3` and `--stop-at-epoch 1`.
- [x] **NC-MUSEUM-HS-012** — The handshake shall run reference run `ref-e2` as `nc-rust` with partition `3` and `--stop-at-epoch 2`.
- [x] **NC-MUSEUM-HS-013** — The handshake shall run reference run `ref-full` as `nc-rust` with partition `3` and no stop epoch, to END_OF_STREAM.
- [x] **NC-MUSEUM-HS-014** — When a reference run exits successfully, the handshake shall export that run's savepoint base before starting any other run.
- [x] **NC-MUSEUM-HS-015** — Before starting relay leg 1 for a fixture, the handshake shall compare the SHA-256 digests of `ref-full`'s export, egress file and DLQ file with the expected digests committed with that golden fixture (`export.sha256`, `egress.sha256`, `dlq.sha256` in `libraries/conformance/fixtures/`).
- [ ] **NC-MUSEUM-HS-016** — When a reference run exits, the handshake shall read its JSON stop line and require `code` equal to `NC-OK`, `stop` equal to `"stop_at_epoch"` with `last_epoch` 1 for `ref-e1` and 2 for `ref-e2`, and `stop` equal to `"end_of_stream"` with `last_epoch` 4 for `ref-full`; a failure exits 1 before any relay leg starts.

## Handshake — Relay

- [x] **NC-MUSEUM-HS-020** — The handshake shall run all relay legs for one fixture in a single newly created scratch directory, separate from every reference-run directory.
- [x] **NC-MUSEUM-HS-021** — The handshake shall pass the same savepoint base path, egress path and DLQ path to every relay leg of a fixture.
- [x] **NC-MUSEUM-HS-022** — The handshake shall run relay leg 1 as `nc-elixir` with its native Elixir operators, partition `3` and `--stop-at-epoch 1`, starting from no savepoint files.
- [x] **NC-MUSEUM-HS-023** — The handshake shall run relay leg 2 as `nc-go` with its native Go operators, partition `2,1` and `--stop-at-epoch 2`.
- [x] **NC-MUSEUM-HS-024** — The handshake shall run relay leg 3 as `nc-rust` with the C reference operators, partition `1,1,1` and no stop epoch, to END_OF_STREAM.
- [x] **NC-MUSEUM-HS-025** — Before starting relay leg 2 or relay leg 3, the handshake shall verify that `B.a` or `B.b` exists at the relay's savepoint base.
- [x] **NC-MUSEUM-HS-026** — When a relay leg exits successfully, the handshake shall export the relay savepoint base to `legN.export` before starting the next leg.
- [x] **NC-MUSEUM-HS-027** — When a relay leg exits successfully, the handshake shall copy the relay egress and DLQ files to `legN.egress` and `legN.dlq` before starting the next leg.
- [x] **NC-MUSEUM-HS-028** — The handshake shall not write, truncate or seek the relay's savepoint files, egress file or DLQ file; restore, seek and truncation between legs are performed only by the resuming runtime.

## Handshake — Stop-Line and Resume Checks

- [x] **NC-MUSEUM-HS-030** — When a relay leg exits, the handshake shall read the leg's JSON stop line from stderr and require `code` to equal `NC-OK`.
- [x] **NC-MUSEUM-HS-031** — When relay leg 1 exits, the handshake shall require its stop line to report `stop` equal to `"stop_at_epoch"` and `last_epoch` equal to `1`.
- [x] **NC-MUSEUM-HS-032** — When relay leg 2 exits, the handshake shall require its stop line to report `stop` equal to `"stop_at_epoch"` and `last_epoch` equal to `2`.
- [x] **NC-MUSEUM-HS-033** — When relay leg 3 exits, the handshake shall require its stop line to report `stop` equal to `"end_of_stream"` and `last_epoch` equal to `4`.
- [x] **NC-MUSEUM-HS-034** — When a relay leg exits, the handshake shall require the stop line's `records_in` to equal the leg's stop cursor minus its restore cursor, where the restore cursor is the `ingress_record_offset` the leg resumed from (`0` for leg 1) and the stop cursor is the matching reference run's committed `ingress_record_offset` (for leg 3, the record index immediately after END_OF_STREAM, which counts as consumed).

## Handshake — Comparison

- [x] **NC-MUSEUM-HS-040** — When relay leg 1 has been exported, the handshake shall compare the SHA-256 digests of `leg1.export`, `leg1.egress` and `leg1.dlq` with those of `ref-e1`'s export, egress file and DLQ file.
- [x] **NC-MUSEUM-HS-041** — When relay leg 2 has been exported, the handshake shall compare the SHA-256 digests of `leg2.export`, `leg2.egress` and `leg2.dlq` with those of `ref-e2`'s export, egress file and DLQ file.
- [x] **NC-MUSEUM-HS-042** — When relay leg 3 has been exported, the handshake shall compare the SHA-256 digests of `leg3.export`, `leg3.egress` and `leg3.dlq` with those of `ref-full`'s export, egress file and DLQ file.
- [x] **NC-MUSEUM-HS-043** — The handshake shall compare savepoint state only through exports, never by hashing `B.a` or `B.b`.

## Handshake — Exit Codes and Failure Handling

- [x] **NC-MUSEUM-HS-050** — When every comparison and check passes for G1, G2 and G3, the handshake shall exit with code `0`.
- [x] **NC-MUSEUM-HS-051** — If a digest comparison, a golden-digest check, a stop-line check, a `records_in` check or a savepoint-existence check fails, then the handshake shall exit with code `1`.
- [x] **NC-MUSEUM-HS-052** — If building a runtime fails (for `nc-rust`, including compiling the C reference operators that its build script links), then the handshake shall exit with code `2`.
- [x] **NC-MUSEUM-HS-053** — If a reference run or relay leg exits with a non-zero code, then the handshake shall exit with code `3`.
- [x] **NC-MUSEUM-HS-054** — If `nc-rust savepoint export` exits with a non-zero code, then the handshake shall exit with code `4`.
- [x] **NC-MUSEUM-HS-055** — If a reference run or relay leg runs longer than the per-run timeout, then the handshake shall terminate it and exit with code `5`.
- [x] **NC-MUSEUM-HS-056** — The handshake's per-run timeout shall be 300 seconds unless the environment variable `NC_HANDSHAKE_TIMEOUT_S` sets a different value.
- [x] **NC-MUSEUM-HS-057** — When any check or run fails, the handshake shall start no further runs and exit with that failure's code.
- [x] **NC-MUSEUM-HS-058** — The handshake shall write all build outputs to a build directory outside the repository's source tree.
- [x] **NC-MUSEUM-HS-059** — If the handshake exits with a non-zero code, then it shall keep every scratch directory it created and print their paths.
- [x] **NC-MUSEUM-HS-060** — When the handshake exits with code `0`, it shall delete every scratch directory it created.

## Handshake — Mismatch Diagnostics

- [x] **NC-MUSEUM-HS-070** — When a digest comparison fails, the handshake shall print the fixture, the reference run or relay leg, the artifact name and both SHA-256 digests.
- [x] **NC-MUSEUM-HS-071** — When an egress or DLQ comparison fails, the handshake shall print the zero-based index of the first differing 128-byte record, or, when one file is a strict prefix of the other, the shorter file's record count.
- [x] **NC-MUSEUM-HS-072** — When an export comparison fails, the handshake shall print the first differing region of the export — header page (bytes `0..4095`), slot region or Merkle trailer — using the region offsets that `NC-LIB-STATE` derives from `slot_count`.
- [x] **NC-MUSEUM-HS-073** — When an export comparison first differs in the slot region, the handshake shall print the index of the first differing 64 KiB chunk and the first differing slot index (`domain_id`).

## Cold Path

- [D] **NC-MUSEUM-COLD-001** — The cold path shall open only savepoint exports, read-only, and shall never open `B.a` or `B.b`.
- [D] **NC-MUSEUM-COLD-002** — Before running any query over an export, the cold path shall apply the full savepoint validation of `NC-LIB-STATE-031` (header structure, header CRC, file size and zero padding, Merkle leaves and root, in that order), and refuse an export that fails.
- [D] **NC-MUSEUM-COLD-003** — When the cold path reads egress or DLQ records, it shall read only the first `egress_record_offset` or `dlq_record_offset` records committed by the export it is paired with.
- [D] **NC-MUSEUM-COLD-004** — When the cold-path package is imported, it shall check its structured dtype field offsets and sizes against `libraries/conformance/layout/fields.txt` and fail on any difference.
- [D] **NC-MUSEUM-COLD-005** — The cold-path compactor shall write Parquet with Zstd compression, one row per `WireRecord` and one column per envelope field, with `payload` as a 64-byte fixed-length binary column.
- [D] **NC-MUSEUM-COLD-006** — The cold-path compactor shall record in each Parquet file the source export's `epoch_id` and the number of committed records compacted.
- [D] **NC-MUSEUM-COLD-007** — The cold-path compactor shall write to a directory separate from its inputs and shall not delete or modify any input file.

## Infra

- [D] **NC-MUSEUM-INFRA-001** — The infra module shall output `required_nodes` and `vm_memory_mb` for each target (`firecracker`, `unikraft`) computed from `target_msgs_per_sec`, `record_size_bytes`, `ring_buffer_slots` and the measured constants file.
- [D] **NC-MUSEUM-INFRA-002** — The infra module shall declare no resources and use no data sources, provider lookups, clock functions or random functions.
- [D] **NC-MUSEUM-INFRA-003** — If the measured constants file (per-target throughput and memory figures that `gym/fraud-velocity` measures and writes beside its `RESULTS.md`) is absent, then the infra module shall fail at plan time.
- [D] **NC-MUSEUM-INFRA-004** — The infra module shall round every division in its capacity formulas up to the next integer.

## GPU Parity

- [D] **NC-MUSEUM-GPU-001** — The GPU parity exhibit shall fold only the reference-chain operators that declare both `ASSOCIATIVE` and `COMMUTATIVE` (`fraud.spend`, `fraud.velocity`), and shall not fold `fraud.geo`.
- [D] **NC-MUSEUM-GPU-002** — For an epoch `E`, the GPU parity exhibit shall start from the verified export at epoch `E−1` and fold the ingress records of epoch `E`, excluding every record that appears in the CPU run's DLQ for epoch `E`.
- [D] **NC-MUSEUM-GPU-003** — The GPU parity exhibit's fold shall use wrapping 64-bit integer arithmetic emulated with `u32` low/high pairs and carry, with no floating-point operations.
- [D] **NC-MUSEUM-GPU-004** — When the GPU parity fold for epoch `E` completes, the exhibit shall compare, for every slot, the bytes owned by the in-scope operators with the same bytes in the CPU export at epoch `E`, and report the first differing `domain_id`.
- [D] **NC-MUSEUM-GPU-005** — The GPU parity exhibit shall not write to any savepoint, egress or DLQ file.
