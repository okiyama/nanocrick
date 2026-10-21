# State — EARS Specs (`NC-LIB-STATE`)

Design: `state-design.md`. Markers: `[x]` implemented, `[ ]` active gap, `[D]` deferred.

## Live State Table & Dirty Tracking

- [ ] **NC-LIB-STATE-001** — The runtime shall allocate the live state table as `align4096(slot_count * 64)` zero-initialized bytes of 64-byte-aligned process memory (with logical slots at `0 .. slot_count * 64`) that is never a memory mapping of a savepoint file.
- [ ] **NC-LIB-STATE-002** — Each stage thread or shard shall maintain a private dirty-page bitmap of `ceil(page_count / 64)` 64-bit words (`page_count = ceil(slot_count / 64)`, one bit per 4 KiB = 64-slot page indexed by `p = domain_id >> 6`) that shares no 64-bit words with any other thread, with all bits at index `>= page_count` always `0`.
- [ ] **NC-LIB-STATE-003** — When a data record is dispatched to an operator at `domain_id`, the stage or shard shall unconditionally set bit `p & 63` in word `p >> 6` (`p = domain_id >> 6`) of its private dirty-page bitmap regardless of the operator's outcome.
- [ ] **NC-LIB-STATE-004** — When a CHECKPOINT barrier quiesces all stages, the committer shall bitwise-OR every stage or shard private dirty bitmap into `D`, clear all private dirty bitmaps, bitwise-OR `D` into both per-file accumulators `DA` and `DB`, and clear `D` (preserving zero in all bits `>= page_count`).
- [D] **NC-LIB-STATE-005** — Where an operator uses a projected narrow live layout in the hot loop, the runtime shall translate between the projected layout and the canonical 64-byte `StateSlot` layout at commit and restore so on-disk savepoint bytes remain canonical.
- [D] **NC-LIB-STATE-006** — Where tick-ring state rollback is enabled (`NC-ZOO`), `StateTable::mark_all_dirty()` shall set bits `0 .. page_count - 1` in `D` so the next barrier rehashes and writes every slot page.

## Savepoint File Format & Merkle Integrity

- [ ] **NC-LIB-STATE-010** — Each savepoint file (`B.a` or `B.b`) shall have total byte length `4096 + align4096(slot_count * 64) + align4096(chunk_count * 32)`, where `chunk_count = ceil(slot_count * 64 / 65536)`, with the 128-byte `SavepointHeader` at offset `0`, the slot region at offset `4096`, and the Merkle leaf trailer at offset `4096 + align4096(slot_count * 64)`.
- [ ] **NC-LIB-STATE-011** — In each savepoint file, every padding region — header `_reserved[20]` (`104..123`), the header page tail (`128..4095`), the slot-region 4096-byte tail, and the Merkle-trailer 4096-byte tail — shall be written as zero and verified to be zero on restore.
- [ ] **NC-LIB-STATE-012** — The savepoint Merkle leaf for chunk `i` (`0 <= i < chunk_count`) shall equal `SHA-256(0x00 || chunk_i)`, where `chunk_i` is bytes `[i * 65536, min((i + 1) * 65536, slot_count * 64))` of the unpadded slot region.
- [ ] **NC-LIB-STATE-013** — The savepoint `state_root` in `SavepointHeader` shall equal `SHA-256(0x01 || leaf[0] || ... || leaf[chunk_count - 1])`.
- [ ] **NC-LIB-STATE-014** — In `SavepointHeader`, `header_crc32` shall equal CRC-32/ISO-HDLC computed over the first 124 header bytes (offsets `0..123` inclusive).
- [ ] **NC-LIB-STATE-015** — For zeroed state with `slot_count = 3000` (`chunk_count = 3`) and `slot_count = 1000000` (`chunk_count = 977`), the Merkle leaf and root computations and header CRC shall match the known-answer vectors in `state-design.md` §9.

## A/B Commit Protocol

- [ ] **NC-LIB-STATE-020** — On a CHECKPOINT barrier with epoch `E`, the committer shall select as target whichever of `B.a` or `B.b` does not hold the latest valid epoch, or `B.a` when neither file holds a valid epoch.
- [ ] **NC-LIB-STATE-021** — If the target savepoint file is absent, failed validation at open, or has not been written since restoring from the other file, then the committer shall set bits `0 .. page_count - 1` in `D_target` (with bits `>= page_count` zero) and, when `target` already exists on disk, first `ftruncate` `target` to 0 bytes and then to its exact savepoint file size.
- [ ] **NC-LIB-STATE-022** — Before writing to the target savepoint file on a CHECKPOINT barrier, the runtime shall flush and `fdatasync` both the egress sink and the DLQ sink.
- [ ] **NC-LIB-STATE-023** — On a CHECKPOINT commit when `target` does not yet exist on disk, the committer shall write the full savepoint image to `target.tmp`, call `fdatasync(target.tmp)`, atomically `rename(target.tmp, target)`, `fsync` the parent directory, and clear `D_target`; when `target` already exists on disk, the committer shall `pwrite` every 4 KiB slot page set in `D_target`, recompute `leaf[c]` for every 64 KiB chunk containing a written page and `pwrite` every 4 KiB trailer page that holds a leaf of a touched chunk, call `fdatasync(target)`, write the 4096-byte header page with updated `epoch_id`, cursors, `barrier_timestamp_ns`, `state_root`, and `header_crc32`, call `fdatasync(target)` a second time, and clear `D_target`.
- [ ] **NC-LIB-STATE-024** — When a pipeline stops on `END_OF_STREAM` (`0xFE`) or end of input without a CHECKPOINT barrier, the runtime shall not write or commit a savepoint.
- [ ] **NC-LIB-STATE-025** — In `nc-elixir`, the parent-directory sync of a savepoint creation commit (`NC-LIB-STATE-023`) and of `savepoint export` (`NC-LIB-STATE-038`) shall be performed by `fsync` on the directory or by a Port running `sync -f <dir>`.

## Restore Protocol & Canonical Export

- [ ] **NC-LIB-STATE-030** — When `run` starts, the runtime shall delete any stale `B.a.tmp` and `B.b.tmp` files; when neither `B.a` nor `B.b` exists, the runtime shall initialize live state to all zeros, `epoch_id = 0`, all cursors and `ingress_index` to `0`, both `DA` and `DB` to bits `0 .. page_count - 1` set (bits `>= page_count` zero), create the egress and DLQ sinks if missing, and truncate both sinks to `0` bytes.
- [ ] **NC-LIB-STATE-031** — At startup, the runtime shall validate each existing savepoint file (`B.a` and `B.b`) in the exact order of `state-design.md` §6 step 3: (1) header structure (`length >= 4096`, `magic`, `layout_version == 1`, `header_size == 128`, `slot_size == 64`, `chunk_size == 65536`, `1 <= slot_count <= 2^32` checked before any size arithmetic, `chunk_count == ceil(slot_count * 64 / 65536)`, header `_reserved` and header-page padding `128..4095` all zero), (2) `header_crc32`, (3) exact file size derived from the header's `slot_count` plus zero slot-region tail padding and zero Merkle-trailer tail padding, and (4) every Merkle leaf hash and `state_root`.
- [ ] **NC-LIB-STATE-032** — If at least one of `B.a` or `B.b` exists at startup and neither passes all validation checks in `NC-LIB-STATE-031`, then the runtime shall fail with `NC-E-SAVEPOINT-INVALID` (exit code 65).
- [ ] **NC-LIB-STATE-033** — If both `B.a` and `B.b` pass validation at startup with equal `epoch_id`, then the runtime shall fail with `NC-E-INVARIANT` (exit code 70).
- [ ] **NC-LIB-STATE-034** — When at least one valid savepoint file exists at startup, the runtime shall select the valid file with the greatest `epoch_id` and then compare its `slot_count` and `profile_id` against the pipeline configuration, failing with `NC-E-SAVEPOINT-CONFIG` (exit code 78) if either differs.
- [ ] **NC-LIB-STATE-035** — Upon selecting a valid savepoint file at restore, the runtime shall load its slot region into live state, set `D_selected` to all zeros, and set `D_other` to bits `0 .. page_count - 1` set (with bits `>= page_count` zero).
- [ ] **NC-LIB-STATE-036** — Upon restoring a savepoint with `epoch_id > 0`, if the ingress source contains fewer than `ingress_record_offset` records, or the record at index `ingress_record_offset - 1` fails its CRC check (when `CRC_PRESENT`), is not a `CHECKPOINT`, or has `sequence_id != epoch_id`, then the runtime shall fail with `NC-E-INPUT-MISMATCH` (exit code 65); otherwise it shall seek the ingress source to `ingress_record_offset` without applying the `BARRIER_REGRESSION` check to that record and without counting it in `records_in`.
- [ ] **NC-LIB-STATE-037** — Upon restoring a savepoint, the runtime shall treat a missing egress or DLQ sink as length 0, fail with `NC-E-SINK-SHORT` (exit code 65) if `egress_record_offset * 128` or `dlq_record_offset * 128` exceeds the corresponding sink's length, and otherwise truncate each sink to its recorded byte offset.
- [ ] **NC-LIB-STATE-038** — Every runtime CLI (`nc-rust`, `nc-go`, `nc-elixir`) shall support `savepoint export B --out F`, selecting the latest valid savepoint file from `B.a` / `B.b`, writing its exact bytes to `F.tmp` (overwriting any stale `F.tmp`), calling `fdatasync(F.tmp)`, atomically renaming `rename(F.tmp, F)`, calling `fsync` on `F`'s parent directory, and running full savepoint validation (`NC-LIB-STATE-031`) on `F`.
- [ ] **NC-LIB-STATE-039** — Upon restoring a savepoint, the runtime shall initialize `ingress_index` (the absolute 0-based record index from the start of the ingress file) to `ingress_record_offset`.
- [ ] **NC-LIB-STATE-043** — Upon restoring a savepoint, the runtime shall set the last committed epoch used by `BARRIER_REGRESSION` validation (`NC-LIB-ABI-026`) to the restored `epoch_id`.
- [ ] **NC-LIB-STATE-044** — If the parent directory of the egress sink or the DLQ sink does not exist at startup, then the runtime shall fail with `NC-E-IO` (exit code 74).
- [ ] **NC-LIB-STATE-045** — The `savepoint export`, `savepoint verify` and `savepoint inspect` commands shall never write, rename or delete `B.a`, `B.b`, `B.a.tmp` or `B.b.tmp`.
- [ ] **NC-LIB-STATE-046** — If the resolved path of `savepoint export --out F` names `B.a`, `B.b`, `B.a.tmp` or `B.b.tmp`, then the command shall fail with `NC-E-USAGE` (exit code 64) before writing anything.

## Write Budget & Extensions

- [D] **NC-LIB-STATE-040** — Where production timer barriers are enabled at ingress, the barrier injector shall record each injected `CHECKPOINT` in the ingress log and enforce `min_interval = expected_commit_bytes * 86400 / write_budget_bytes_per_day` computed over a 16-commit rolling window against the configured daily SSD write budget.
- [D] **NC-LIB-STATE-041** — Where sparse external keys are enabled (`NCKEYDIR.cpy`), the state layer shall map 64-bit external keys to dense `domain_id` slots in deterministic first-seen ingress order and persist the key directory with the savepoint.
- [D] **NC-LIB-STATE-042** — Where layout migration is enabled on restore, the state layer shall apply pure deterministic slot migration functions from the savepoint's `layout_version` to the runtime's version before recomputing Merkle leaves.
