# State — EARS Specs (`NC-LIB-STATE`)

Design: `state-design.md`. Markers: `[x]` implemented, `[ ]` active gap, `[D]` deferred.

## Live State Table & Dirty Tracking

- [ ] **NC-LIB-STATE-001** — The runtime shall allocate the live state table as `align4096(slot_count * 64)` zero-initialized bytes of 64-byte-aligned process memory (with logical slots at `0 .. slot_count * 64`) that is never a memory mapping of a savepoint file.
- [ ] **NC-LIB-STATE-002** — Each stage thread or shard shall maintain a private dirty-page bitmap of `ceil(slot_count / 64)` bits (one bit per 4 KiB = 64-slot page, indexed by `domain_id >> 6`) that shares no 64-bit words with any other thread.
- [ ] **NC-LIB-STATE-003** — When an operator in a stage or shard completes on a record at `domain_id` without `REJECT`, `OPERATOR_TRAP`, or `OPERATOR_PROTOCOL` rollback, the stage or shard shall set bit `p & 63` in word `p >> 6` (`p = domain_id >> 6`) of its private dirty-page bitmap.
- [ ] **NC-LIB-STATE-004** — When a CHECKPOINT barrier quiesces all stages, the committer shall bitwise-OR every stage or shard private dirty bitmap into `D`, clear all private dirty bitmaps, bitwise-OR `D` into both per-file accumulators `DA` and `DB`, and clear `D`.
- [D] **NC-LIB-STATE-005** — Where an operator uses a projected narrow live layout in the hot loop, the runtime shall translate between the projected layout and the canonical 64-byte `StateSlot` layout at commit and restore so on-disk savepoint bytes remain canonical.

## Savepoint File Format & Merkle Integrity

- [ ] **NC-LIB-STATE-010** — Each savepoint file (`B.a` or `B.b`) shall have total byte length `4096 + align4096(slot_count * 64) + align4096(chunk_count * 32)`, where `chunk_count = ceil(slot_count * 64 / 65536)`, with the 128-byte `SavepointHeader` at offset `0`, the slot region at offset `4096`, and the Merkle leaf trailer at offset `4096 + align4096(slot_count * 64)`.
- [ ] **NC-LIB-STATE-011** — In each savepoint file, all padding bytes in the header page (`128..4096`), the slot-region 4096-byte tail, and the Merkle-trailer 4096-byte tail shall be zero.
- [ ] **NC-LIB-STATE-012** — The savepoint Merkle leaf for chunk `i` (`0 <= i < chunk_count`) shall equal `SHA-256(0x00 || chunk_i)`, where `chunk_i` is bytes `[i * 65536, min((i + 1) * 65536, slot_count * 64))` of the unpadded slot region.
- [ ] **NC-LIB-STATE-013** — The savepoint `state_root` in `SavepointHeader` shall equal `SHA-256(0x01 || leaf[0] || ... || leaf[chunk_count - 1])`.
- [ ] **NC-LIB-STATE-014** — In `SavepointHeader`, `header_crc32` shall equal CRC-32/ISO-HDLC computed over the first 124 header bytes (offsets `0..123` inclusive).
- [ ] **NC-LIB-STATE-015** — For zeroed state with `slot_count = 3000` (`chunk_count = 3`) and `slot_count = 1000000` (`chunk_count = 977`), the Merkle leaf and root computations and header CRC shall match the known-answer vectors in `state-design.md` §9.

## A/B Commit Protocol

- [ ] **NC-LIB-STATE-020** — On a CHECKPOINT barrier with epoch `E`, the committer shall select as target whichever of `B.a` or `B.b` does not hold the latest valid epoch, or `B.a` when neither file holds a valid epoch.
- [ ] **NC-LIB-STATE-021** — If the target savepoint file is absent, failed validation at open, or has not been written since restoring from the other file, then the committer shall mark every page in `D_target` dirty before writing.
- [ ] **NC-LIB-STATE-022** — Before writing to the target savepoint file on a CHECKPOINT barrier, the runtime shall flush and `fdatasync` both the egress sink and the DLQ sink.
- [ ] **NC-LIB-STATE-023** — On a CHECKPOINT commit to `target`, the committer shall `pwrite` every 4 KiB slot page set in `D_target`, recompute and `pwrite` the trailer pages for every 64 KiB chunk containing a written page, call `fdatasync(target)`, write the 4096-byte header page with updated `epoch_id`, cursors, `barrier_timestamp_ns`, `state_root`, and `header_crc32`, call `fdatasync(target)` a second time, and clear `D_target`.
- [ ] **NC-LIB-STATE-024** — When a pipeline stops on `END_OF_STREAM` (`0xFE`) or end of input without a CHECKPOINT barrier, the runtime shall not write or commit a savepoint.

## Restore Protocol & Canonical Export

- [ ] **NC-LIB-STATE-030** — When neither `B.a` nor `B.b` exists at startup, the runtime shall initialize live state to all zeros, `epoch_id = 0`, all cursors to `0`, and both `DA` and `DB` to all ones.
- [ ] **NC-LIB-STATE-031** — At startup, the runtime shall validate each existing savepoint file (`B.a` and `B.b`) in the exact 11-step order of `state-design.md` §6 (file size, `magic`, `layout_version = 1`, `header_size = 128`, `slot_size = 64`, `chunk_size = 65536`, `chunk_count`, reserved zeros, `header_crc32`, every Merkle leaf hash, and `state_root`).
- [ ] **NC-LIB-STATE-032** — If at least one of `B.a` or `B.b` exists at startup and neither passes all 11 validation checks, then the runtime shall fail with `NC-E-SAVEPOINT-INVALID` (exit code 65).
- [ ] **NC-LIB-STATE-033** — If both `B.a` and `B.b` pass validation at startup with equal `epoch_id`, then the runtime shall fail with `NC-E-INVARIANT` (exit code 70).
- [ ] **NC-LIB-STATE-034** — When at least one valid savepoint file exists at startup, the runtime shall select the valid file with the greatest `epoch_id`, or fail with `NC-E-SAVEPOINT-CONFIG` (exit code 78) if its `slot_count` or `profile_id` differs from the pipeline configuration.
- [ ] **NC-LIB-STATE-035** — Upon selecting a valid savepoint file at restore, the runtime shall load its slot region into live state, set `D_selected` to empty, and set `D_other` to all ones.
- [ ] **NC-LIB-STATE-036** — Upon restoring a savepoint with `epoch_id > 0`, if the ingress source contains fewer than `ingress_record_offset` records or the record at index `ingress_record_offset - 1` is not a CHECKPOINT with `sequence_id == epoch_id`, then the runtime shall fail with `NC-E-INPUT-MISMATCH` (exit code 65); otherwise it shall seek the ingress source to `ingress_record_offset`.
- [ ] **NC-LIB-STATE-037** — Upon restoring a savepoint, if the egress sink has fewer than `egress_record_offset * 128` bytes or the DLQ sink has fewer than `dlq_record_offset * 128` bytes, then the runtime shall fail with `NC-E-OUTPUT-SHORT` (exit code 65); otherwise it shall truncate each sink to its recorded byte offset.
- [ ] **NC-LIB-STATE-038** — When `savepoint export B --out F` is invoked, the runtime shall select the latest valid savepoint file from `B.a` / `B.b`, write its exact bytes to `F`, and run full 11-step savepoint validation on `F`.

## Write Budget & Extensions

- [D] **NC-LIB-STATE-040** — Where production timer barriers are enabled at ingress, the barrier injector shall enforce a minimum interval `min_interval = expected_commit_bytes * 86400 / write_budget_bytes_per_day` computed over a 16-commit rolling window against the configured daily SSD write budget.
- [D] **NC-LIB-STATE-041** — Where sparse external keys are enabled (`NCKEYDIR.cpy`), the state layer shall map 64-bit external keys to dense `domain_id` slots in deterministic first-seen ingress order and persist the key directory with the savepoint.
- [D] **NC-LIB-STATE-042** — Where layout migration is enabled on restore, the state layer shall apply pure deterministic slot migration functions from the savepoint's `layout_version` to the runtime's version before recomputing Merkle leaves.
