---
parent: libraries
prefix: NC-LIB-STATE
---

# State — Leaf LLD (`NC-LIB-STATE`)

Parent: `docs/intent/libraries/libraries-design.md`
Depends on: `NC-LIB-ABI` (`NCSVPT.cpy`, `NCSTATE.cpy`)
Targets: `libraries/runtimes/nc-rust/nc-core/src/state/`, `libraries/runtimes/nc-go/state/`, `libraries/runtimes/nc-elixir/lib/nanocrick/state/`

## 1. Scope

This LLD covers:
- the live state table;
- dirty tracking;
- the A/B savepoint pair;
- Merkle integrity;
- the commit and restore protocols;
- the canonical export used for cross-runtime comparison.

## 2. Live state table

- `slot_count × 64` bytes of logical slot state in 64-byte-aligned process memory, padded with trailing zero bytes to `align4096(slot_count × 64)` so 4 KiB page writes on the tail page never read past the allocation. When the platform supports it, it is advised for 2 MiB transparent huge pages.
- It is never a mapping of a savepoint file.
- In v1 the live layout is the canonical slot layout.
- An operator may use a projected narrow layout only if the runtime translates it to and from canonical slots at commit and restore. Savepoint bytes are always canonical.

## 3. Dirty tracking

- **Unit.** A 4 KiB page (64 slots), page index `domain_id >> 6`. A 64 KiB Merkle chunk (16 pages) is dirty when any of its pages is dirty.
- **Private bitmaps.** Each stage thread or shard keeps its own bitmap of `ceil(slot_count / 64)` bits. Once an operator in that stage completes on a record without `REJECT`, `OPERATOR_TRAP`, or `OPERATOR_PROTOCOL` rollback, the stage marks the page with one unconditional OR: `bm[p >> 6] |= 1 << (p & 63)`, where `p = domain_id >> 6`.
- **No shared bitmap words.** Bitmaps are never shared between threads. A shared word would be a lost-update race (non-atomic read-modify-write) as well as false sharing.
- **Merging.** At a barrier all stages are quiesced (runtime LLD §4). The committer then ORs every private bitmap into `D` (dirty since the previous commit) and clears them.
- **Per-file accumulators.** `DA` and `DB` hold the pages dirty since each file's last commit. At each barrier: `DA |= D; DB |= D; D = 0`. The commit writes `D_target`, then clears it.

## 4. Savepoint file format

One savepoint file (`.a` or `.b`) is laid out as:

| Region | Offset | Length |
|---|---|---|
| Header page | 0 | 4096 (128-byte `NC-SAVEPOINT-HEADER`, then zeros) |
| Slot region | 4096 | `slot_count × 64`, padded with zeros to a 4096 multiple |
| Merkle trailer | `4096 + align4096(slot_count × 64)` | `chunk_count × 32`, padded with zeros to a 4096 multiple |

- `chunk_count = ceil(slot_count × 64 / 65536)`.
- File size = `4096 + align4096(slot_count × 64) + align4096(chunk_count × 32)`. For 1,000,000 slots that is **64,036,864** bytes.
- Every region starts on a 4 KiB boundary, so page writes can use `O_DIRECT`.

**Merkle definition.**
- `leaf[i] = SHA-256(0x00 ‖ chunk_i)`. `chunk_i` is bytes `[i×65536, min((i+1)×65536, slot_count×64))` of the slot region; the last chunk is not padded.
- `state_root = SHA-256(0x01 ‖ leaf[0] ‖ … ‖ leaf[n−1])`.
- The trailer stores the leaves; the header stores the root.

**Header.** Only deterministic fields (`NCSVPT.cpy`). `header_crc32` is CRC-32/ISO-HDLC over header bytes 0..123. Header bytes 128..4095 are zero.

## 5. A/B commit protocol

The savepoint base path `B` names two files, `B.a` and `B.b`. On each CHECKPOINT barrier with epoch `E`:

1. **Target.** The file that does *not* hold the latest valid epoch. If neither holds a valid epoch, the target is `B.a`.
2. **Write slots.** For every page set in `D_target`, `pwrite` the 4 KiB page from live state into the slot region.
3. **Write leaves.** For every chunk containing a written page, recompute its leaf, update the in-memory leaf cache, and `pwrite` the trailer pages holding changed leaves.
4. `fdatasync(target)`.
5. **Write header.** Compute the root from the leaf cache; write the header page with `epoch_id = E`, cursors, `barrier_timestamp_ns`, root and CRC.
6. `fdatasync(target)`. The commit is now durable; clear `D_target`.

Before step 2, the egress and DLQ sinks are synced (runtime LLD §4). The cursors in the header therefore never name records that aren't durable.

**Crash windows:**
- **Between steps 2 and 6:** the target's slots or leaves are partly new, but its header still names the old root. Root verification fails, so restore selects the other file, which holds the previous valid epoch.
- **During step 5:** a torn header page fails its CRC, with the same outcome.
- **Never both:** the protocol never writes to the file holding the latest valid epoch, so a valid savepoint always survives.

**Full-write conditions.** `D_target` is all ones when the target file is absent, failed validation at open, or has unknown divergence from live state. Unknown divergence means: the first commit to a given file after a restore from the other file.

## 6. Restore protocol

1. **Neither file exists:** fresh start. Zero state, epoch 0, all cursors 0, `DA = DB =` all ones.
2. **Validate each existing file**, rejecting it on the first failure in this order:
   1. file size;
   2. `magic`;
   3. `layout_version = 1`;
   4. `header_size = 128`;
   5. `slot_size = 64`;
   6. `chunk_size = 65536`;
   7. `chunk_count` consistent with `slot_count`;
   8. reserved bytes zero;
   9. header CRC;
   10. every leaf equals the SHA-256 of its chunk;
   11. root equals the hash over the leaves.
3. **No file valid, at least one exists:** fail with `NC-E-SAVEPOINT-INVALID` and exit 65. A fresh start is never implied.
4. **Select** the valid file with the greatest `epoch_id`. Two valid files never hold equal epochs; if they do, fail with `NC-E-INVARIANT`.
5. **Config check.** If `slot_count` or `profile_id` differs from the pipeline configuration, fail with `NC-E-SAVEPOINT-CONFIG` and exit 78.
6. **Load** its slot region into live state. Set `D_selected =` empty and `D_other =` all ones.
7. **Ingress.**
   - If ingress length `< ingress_record_offset × 128`, fail with `NC-E-INPUT-MISMATCH`.
   - If `epoch_id > 0`, the record at index `ingress_record_offset − 1` must be a CHECKPOINT whose `sequence_id = epoch_id`; otherwise fail with `NC-E-INPUT-MISMATCH`.
   - Seek to `ingress_record_offset`.
8. **Egress and DLQ.** Each sink must hold at least `offset × 128` bytes, else fail with `NC-E-OUTPUT-SHORT`. Then `ftruncate` each to exactly `offset × 128`.

## 7. Canonical export

`savepoint export B --out F` writes the selected valid file's exact bytes to `F`, then verifies `F`. Because a valid file's content is a function of (state, cursors, epoch, barrier timestamp), exports from different runtimes and topologies at the same epoch are byte-identical.

Cross-runtime and baseline comparisons (the museum handshake) compare exports, not `B.a` / `B.b`. Which file holds which epoch depends on restore history.

## 8. Write budget and barrier cadence

- **Bytes per commit** = `4096 × |D_target pages| + 4096 × |changed trailer pages| + 4096`.
- **Cadence.** Production barriers are injected on a timer at ingress. The injector enforces `min_interval = expected_commit_bytes × 86400 / write_budget_bytes_per_day`, where `expected_commit_bytes` comes from the last 16 commits (16 × full size before any history exists).
- **Reference budget:** 86.4 GiB/day on the savepoint drive. Use the drive with DRAM cache (970 EVO Plus) for savepoints, egress and DLQ.
- **Fixtures** use record-count barriers.

Uniform keys over 1M accounts dirty nearly every page between barriers 250,000 records apart. Incremental commits pay off under skew (Zipf) and for state larger than the per-epoch touch set.

## 9. Known-answer vectors

| Vector | Value |
|---|---|
| Zero state, `slot_count` 3000: `chunk_count` | 3 (last chunk 60,928 bytes) |
| … leaf[0] | `3266304f31be278d06c3bd3eb9aa3e00c59bedec0a890de466568b0b90b0e01f` |
| … leaf[2] | `4f06a201ddda7aed9c2514fe8df80be05872bfa1e4178175db2ef1b7163036a1` |
| … root | `54812d574e387ec5c3598322003ca1324e1ec1dc5de30bef96e7e098e08e35bb` |
| Zero state, `slot_count` 1,000,000: `chunk_count`, root | 977 (last chunk 36,864 bytes), `acc48b091384483de0592359a827dcb0f22131a953f6bc6d62b299da1197f7cd` |
| Header: zero state 1M slots, profile 1, epoch 1, ingress 250,001, egress 0, DLQ 0, `barrier_timestamp_ns` 1,700,000,000,250,000,000 | `header_crc32 = 0xc902d889` |

## 10. Decisions & Alternatives

| Decision | Chosen | Rejected | Why |
|---|---|---|---|
| Atomicity | A/B files, header written last, root plus CRC validation | Single file with copy and rename; staging image copied to a canonical file; in-place mmap | A rename needs a full 64 MB write every epoch. Copying a staging image does the same. In-place mmap leaves state ahead of the cursors after a crash. |
| Missing pages in the stale file | Per-file accumulated dirty sets `DA` / `DB` | Writing only `D` | The stale file must also receive pages dirtied in the epoch it skipped. |
| Snapshot via `fork()` copy-on-write | Rejected | — | Unsafe in multithreaded Rust and Go processes and impossible in BEAM; huge pages turn every first write into a 2 MiB copy. |
| Dirty unit | 4 KiB page, private per thread | 64 KiB chunk; shared bitmap | Pages minimize bytes written under skew; private bitmaps avoid lost-update races. |
| Integrity | SHA-256 Merkle over 64 KiB chunks with domain separation | XOR-fold; a single whole-file SHA-256 | XOR-fold misses paired changes. Leaves allow incremental rehash, parallel verification and naming the bad chunk. |
| Restore verification | Full, before resuming | Lazy, per chunk on first touch | The A/B selection depends on detecting a partially rewritten file, which only a full check can do. |
| Commit at end of input without a barrier | Never | Implicit commit at EOF | An implicit commit invents an epoch absent from the input. A later CHECKPOINT with that id would then regress, and the baseline and handshake runs would disagree if either stops early. Fixtures end with CHECKPOINT then END_OF_STREAM. |
| Comparison artifact | `export` of the selected file | Comparing `B.a` / `B.b` directly | File assignment depends on restore history; export content does not. |
