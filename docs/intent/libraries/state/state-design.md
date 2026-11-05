---
parent: libraries
prefix: NC-LIB-STATE
---

# State — Leaf LLD (`NC-LIB-STATE`)

Parent: `docs/intent/libraries/libraries-design.md`
Depends on: `NC-LIB-ABI` (`NCSVPT.cpy`, `NCSTATE.cpy`)
Specs: `state-specs.md`
Targets: `libraries/runtimes/nc-rust/nc-core/src/state/`, `libraries/runtimes/nc-go/`, `libraries/runtimes/nc-elixir/lib/nanocrick/state/`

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
- Stage threads share the table through `SlotRef` field accessors (runtime LLD §6.1). A single-threaded owner that holds the table exclusively, such as the `NC-ZOO` simulation of the murmuration repository, accesses the logical slots as one typed slice through `StateTable::slots_mut(&mut self) -> &mut [StateSlot]` (exactly `slot_count` slots, never the zero tail); `StateTable::load(&self, slots)` copies a `slot_count × 64`-byte slot region into the table and zeroes the tail, which is how restore and in-memory image loading fill it.
- `[D]` An operator may use a projected narrow layout only if the runtime translates it to and from canonical slots at commit and restore. Savepoint bytes are always canonical.

### 2.1 `[D]` Key directory

Where sparse 64-bit external keys are enabled (`NC-LIB-STATE-041`), a key directory (`NC-KEYDIR-ENTRY`, `NCKEYDIR.cpy`) maps each external key to a dense `domain_id` in first-seen ingress order.

- **Hash.** The slot of a key in the table is the SplitMix64 finalizer (conformance LLD §4.1) applied to the key without the state increment, masked to the table size. Probing is linear.
- **Capacity.** The table holds a power-of-two number of entries, fixed at pipeline start by `--keydir-capacity`. It never grows or rehashes during a run. A key that finds no empty entry in the table dead-letters its record with DLQ reason `KEYDIR_FULL` (`14`; ABI LLD §5).
- **Persistence.** The directory is stored in a sibling file of each savepoint file: `B.ka` beside `B.a` and `B.kb` beside `B.b`. It is written and validated under the same A/B atomic commit as the slot image, with a header CRC and the same 64 KiB-chunk domain-separated Merkle discipline, so a restore selects the directory of the epoch it selects the slots of. The savepoint file (§4) is unchanged and stays byte-canonical, and `savepoint export` of the slot image is unaffected by the directory.

## 3. Dirty tracking

- **Unit.** A 4 KiB page (64 slots), page index `p = domain_id >> 6`, with `page_count = ceil(slot_count / 64)` valid pages (`0 <= p < page_count`). A 64 KiB Merkle chunk (16 pages, chunk index `c = p >> 4`) is *touched* when any of its pages is dirty in `D_target`.
- **Private bitmaps.** Each stage thread or shard keeps its own private bitmap of `ceil(page_count / 64)` 64-bit words. For every data record dispatched to an operator in that stage at `domain_id`, the stage marks the page with one unconditional OR (`bm[p >> 6] |= 1 << (p & 63)`), whatever the operator's outcome (`PASS`, `EMIT`, `DROP` or `REJECT`; a Tier-1 protocol violation or panic halts the run before any commit).
- **Bits past the last page.** Any bit at index `>= page_count` in the trailing `u64` word of any bitmap (`private`, `D`, `DA`, `DB`) is always `0`. Setting a bitmap to "all ones" sets bits `0 .. page_count - 1` to `1` and leaves bits `>= page_count` as `0`.
- **No shared bitmap words.** Bitmaps are never shared between threads. A shared word would be a lost-update race (non-atomic read-modify-write) as well as false sharing.
- **Merging.** At a barrier all stages are quiesced (runtime LLD §4). The committer then ORs every private bitmap into `D` (dirty since the previous commit) and clears all private bitmaps.
- **Per-file accumulators.** `DA` and `DB` hold the pages dirty since each file's last commit. At each barrier: `DA |= D; DB |= D; D = 0`. The commit writes `D_target`, then clears `D_target`.
- **Whole-table dirty request (`mark_all_dirty()`).** A writer that changes slot bytes outside operator dispatch, which no private bitmap sees, calls `StateTable::mark_all_dirty()`: the runtime after every tick-handler call (runtime LLD §4), or an owner that overwrites the table from a snapshot. The request is an atomic flag on the table, so any thread may raise it. The next barrier commit consumes it before choosing pages: it sets bits `0 .. page_count - 1` in `D` and folds `D` into `DA` and `DB`, so that commit and the next commit to the other file rewrite and rehash every slot page. A commit without a pending request is unchanged.

## 4. Savepoint file format

One savepoint file (`.a` or `.b`) is laid out as:

| Region | Offset | Length |
|---|---|---|
| Header page | 0 | 4096 (128-byte `NC-SAVEPOINT-HEADER`, then zeros at `128..4095`) |
| Slot region | 4096 | `slot_count × 64`, padded with zeros to a 4096 multiple |
| Merkle trailer | `4096 + align4096(slot_count × 64)` | `chunk_count × 32`, padded with zeros to a 4096 multiple |

- `chunk_count = ceil(slot_count × 64 / 65536)`.
- File size = `4096 + align4096(slot_count × 64) + align4096(chunk_count × 32)`. For 1,000,000 slots that is **64,036,864** bytes.
- Every region starts on a 4 KiB boundary, so page writes can use `O_DIRECT`.
- **Zero-padding rule.** Every padding region — header `_reserved[20]` (`104..123`), header page tail (`128..4095`), slot-region 4096-byte tail, and Merkle-trailer 4096-byte tail — must be written as zero and verified to be zero on restore.

**Merkle definition.**
- `leaf[i] = SHA-256(0x00 ‖ chunk_i)`. `chunk_i` is bytes `[i×65536, min((i+1)×65536, slot_count×64))` of the slot region; the last chunk is not padded when hashed.
- `state_root = SHA-256(0x01 ‖ leaf[0] ‖ … ‖ leaf[n−1])`.
- The trailer stores the leaves; the header stores the root.

**In-memory image.** `savepoint::image(state, profile_id, header_fields)` builds the complete file image (header page, slot region, trailer, zero padding) in memory: the exact bytes a creation commit (§5) writes for the same table, profile and header fields. It is the commit path of a host without a file system, such as the `NC-ZOO` `wasm32` module, and its output is what `savepoint export` would produce for that epoch.

**Portability.** `nc-core` builds for `wasm32-unknown-unknown` with its `fs` cargo feature (on by default) disabled. The feature holds everything that needs a file system or threads: the A/B `Store`, `FileSource` and `FileSink`, `verify`, `inspect`, `export`, the restore checks and the pipeline runner. The in-memory subset (state table, dirty bitmaps, host validation, record forms, Merkle hashing, `image`, `validate_bytes`) has no platform dependency.

**Header.** Only deterministic fields (`NCSVPT.cpy`). `header_crc32` is CRC-32/ISO-HDLC over the first 124 header bytes (offsets `0..123` inclusive). Header bytes `128..4095` are zero.

**Profiles.** `profile_id` is the pipeline's profile, a catalogue profile or an application profile (ABI LLD §8, §8.1). The state layer never interprets slot bytes: tracking, hashing, commit, validation, restore and export are the same for every profile, validation (§6 step 3) accepts any `profile_id`, and the config compare (§6 step 6) requires the selected file's `profile_id` to equal the pipeline's.

## 5. A/B commit protocol

The savepoint base path `B` names two files, `B.a` and `B.b`. Before any savepoint write begins, the egress and DLQ sinks are flushed and synced (`fdatasync`, runtime LLD §4). On each CHECKPOINT barrier with epoch `E`:

1. **Target.** Select the file (`B.a` or `B.b`) that does *not* hold the latest valid epoch. If neither holds a valid epoch, the target is `B.a`.
2. **Initial file creation via `.tmp` vs. in-place A/B write:**
   - **When `target` does not yet exist on disk:** create `target.tmp` (`B.a.tmp` or `B.b.tmp`), set its length to the exact savepoint file size, write all slot pages (`0 .. page_count - 1`), compute and write all Merkle trailer pages, write the 4096-byte header page (with `epoch_id = E`, cursors, `barrier_timestamp_ns`, `state_root`, and `header_crc32`), call `fdatasync(target.tmp)`, atomically `rename(target.tmp, target)`, `fsync` the parent directory, and clear `D_target`.
   - **When `target` already exists on disk (in-place A/B write):**
     1. **Unknown content.** When the committer holds no leaf cache for `target` (it failed validation at open, it has not been written since restoring from the other file, or a migrating restore left both files in another layout), the bytes of `target` are unknown: `D_target` has every bit set, and the commit first calls `ftruncate(target, 0)` and then `ftruncate(target, expected_file_size)` to set `target` to its exact byte length and zero any padding tails. A target whose leaf cache the committer holds (one this process committed, or the file it restored from) already has that length and zero padding, so when its `D_target` has every bit set for another reason (`mark_all_dirty`, or every page dirtied since its last commit) the commit rewrites every page in place without truncating it.
     2. **Write slots.** For every page `p` (`0 <= p < page_count`) set in `D_target`, `pwrite` the 4 KiB page from live state into the slot region, in ascending page order. A run of consecutive set pages is one contiguous range of live state and of the file, and is written by one `pwrite` of the whole run; the run that holds the middle set page is split after it, where the crash harness's `payload_partial` point sits (conformance LLD §6.2). `nc-rust` then starts the writeback of the file (Linux `sync_file_range` with `SYNC_FILE_RANGE_WRITE`, which neither waits nor makes anything durable), so the device writes the pages while step 3 hashes the touched chunks; durability still comes only from the `fdatasync` of step 4.
     3. **Write leaves.** For every 64 KiB chunk `c` (`c = p >> 4`) that contains at least one page set in `D_target` (a *touched chunk*), recompute `leaf[c]`, update the in-memory leaf cache, and `pwrite` every 4 KiB trailer page that holds at least one leaf of a touched chunk (`trailer_page = (c × 32) >> 12`), consecutive trailer pages in one `pwrite`.
     4. `fdatasync(target)`.
     5. **Write header.** Compute `state_root` from the leaf cache; `pwrite` the 4096-byte header page with `epoch_id = E`, cursors, `barrier_timestamp_ns`, `state_root`, and `header_crc32`.
     6. `fdatasync(target)`. The commit is now durable; clear `D_target`.

**Directory sync.** Conformance verifies the creation-commit syscall order (write, `fdatasync`, `rename`, `fsync` of the directory) with a syscall trace of `nc-rust` (native and `c-ffi` operators) and `nc-go` (conformance LLD §6.1), because `kill -9` cannot lose a rename and so cannot test the directory sync. `nc-elixir` syncs a directory by opening it with `:file.open(dir, [:raw, :read, :directory])` and calling `:file.sync/1`, which issues `fsync(2)` on the directory descriptor (runtime LLD §6.3); a Port running `sync -f <dir>` is the permitted alternative on an OTP release without the `:directory` open mode. A directory sync is needed on the two creation commits and after an export's rename.

**Crash windows:**
- **During initial creation of `B.a` (or `B.b`) via `.tmp`:** `target` does not yet exist; only `target.tmp` is on disk. On restart, restore deletes stale `.tmp` files and sees either neither file (clean fresh start) or the previously committed valid file.
- **Between in-place steps 2 and 6:** the target's slots or leaves are partly new, but its header still names the old root (or is torn). Verification fails on `target`, so restore selects the other file, which holds the previous valid epoch.
- **Never both:** the protocol never writes to the file holding the latest valid epoch, so a valid savepoint always survives.

**Full-write conditions.** `D_target` has all `page_count` bits set (`1` for `0 .. page_count - 1`, `0` above) when the target file is absent, failed validation at open, has unknown divergence from live state (the first commit to a given file after restoring from the other file), or has not been written since a whole-table dirty request (§3). Of these, only a target whose content is unknown (the second and third) is truncated before it is rewritten (step 1).

**Hashing threads (`nc-rust`).** Merkle leaves are hashed on several threads wherever a whole slot region or a commit's chunks are hashed: a creation commit (all chunks), step 3 of an in-place commit (the touched chunks), `image`, and the leaf check of validation (§6 step 3, check 4, which then compares the leaves in ascending chunk order, so it reports the same first bad chunk). One hashing call runs on `min(8, available cores, ceil(chunks / 16))` threads, the calling thread among them, so a call of at most 16 chunks (1 MiB) stays on the calling thread; with the `fs` feature off every leaf is hashed on the calling thread. The threads take blocks of 8 consecutive chunks from a shared cursor until none is left, and each leaf is stored at its chunk's index; a thread the system refuses to start leaves its blocks to the others. A leaf is a function of its chunk's bytes alone, so the leaves, the trailer, `state_root` and every byte written are the same for every thread count and interleaving. The threads read live state and write only the leaf array: every system call on the savepoint files, and their order, stays on the committing thread as steps 1–6 give it, and the hashing ends before step 3's trailer writes begin. SHA-256 is the `sha2` crate's, which selects the x86 SHA extensions (SHA-NI) at run time when the CPU has them.

**Reference runtimes.** `nc-go` and `nc-elixir`, unreleased reference runtimes (HLD Distribution), write one `pwrite` per slot page and per trailer page, start no early writeback, and truncate before every commit whose `D_target` has every bit set. They write the same bytes in the same order relative to each `fdatasync`; only the system calls around them differ.

## 6. Restore protocol

1. **Delete stale `.tmp` files** (`run` only). Remove `B.a.tmp` and `B.b.tmp` if present. `savepoint export`, `verify` and `inspect` never write, rename or delete `B.a`, `B.b`, `B.a.tmp` or `B.b.tmp`; `export --out F` may write `F` and `F.tmp` anywhere, but exits 64 if `F` resolves to one of those four files.
2. **Neither `B.a` nor `B.b` exists:** fresh start. Zero live state, `epoch_id = 0`, all cursors `0`, `ingress_index = 0`, `DA = DB =` all `page_count` bits set to `1` (bits `>= page_count` zero). Create the egress and DLQ sinks if missing and truncate both to `0` bytes; a missing parent directory of either sink fails with `NC-E-IO` (exit 74).
3. **Validate each existing file (`B.a` and `B.b`)**, rejecting a file on the first failure in this exact order:
   1. **Header structure:** file length `>= 4096`; `magic == "NCRKSVPT"`; `layout_version == 1` (or, with a migration registry, a version the registry accepts; see *Layout migration* below); `header_size == 128`; `slot_size == 64`; `chunk_size == 65536`; `1 <= slot_count <= 2^32` (checked before any size arithmetic, since `domain_id` is `u32`); `chunk_count == ceil(slot_count × 64 / 65536)`; header `_reserved[20]` (`104..123`) and header page padding (`128..4095`) are all zero.
   2. **Header CRC:** `header_crc32` equals CRC-32/ISO-HDLC over header bytes `0..123`.
   3. **File size and padding from the header's `slot_count`:** file byte length equals `4096 + align4096(header.slot_count × 64) + align4096(header.chunk_count × 32)`, and all padding bytes in the slot-region 4096-byte tail and Merkle-trailer 4096-byte tail are zero.
   4. **Merkle leaves and root:** every leaf `i` in `0..header.chunk_count` equals `SHA-256(0x00 ‖ chunk_i)`, and `state_root` equals `SHA-256(0x01 ‖ leaf[0] ‖ … ‖ leaf[chunk_count − 1])`.
4. **No file valid, at least one of `B.a` or `B.b` exists:** fail with `NC-E-SAVEPOINT-INVALID` and exit 65. A fresh start is never implied when `B.a` or `B.b` exists.
5. **Select** the valid file with the greatest `epoch_id`. Two valid files never hold equal epochs; if they do, fail with `NC-E-INVARIANT` and exit 70.
6. **Config compare.** Compare the selected file's `header.slot_count` and `header.profile_id` against the pipeline configuration; if either differs, fail with `NC-E-SAVEPOINT-CONFIG` and exit 78.
7. **Load** its slot region into live state. Set `D_selected =` all zeros and `D_other =` all `page_count` bits set to `1` (bits `>= page_count` zero).
8. **Ingress.**
   - If ingress length `< ingress_record_offset × 128`, fail with `NC-E-INPUT-MISMATCH` (exit 65).
   - If `epoch_id > 0`, the record at index `ingress_record_offset − 1` must pass its CRC check (when `CRC_PRESENT`), have status CHECKPOINT, have every control zero-list field zero, and have `sequence_id = epoch_id`; otherwise fail with `NC-E-INPUT-MISMATCH` (exit 65). This re-read is not run through the `BARRIER_REGRESSION` check, and it is not counted in `records_in`. After restore the last committed epoch is `epoch_id`, and normal validation resumes at the cursor.
   - Set `ingress_index = ingress_record_offset` (absolute record index from the file start).
   - Seek to `ingress_record_offset`.
9. **Egress and DLQ.** A missing sink counts as length 0; a missing parent directory fails with `NC-E-IO` (exit 74). If a sink's committed `offset × 128` exceeds its actual length, fail with `NC-E-SINK-SHORT` (exit 65). Otherwise `ftruncate` each to exactly `offset × 128`.

**Layout migration (optional).** `layout_version` names the byte layout of the slots in the slot region. The header, the file structure (§4), `slot_size == 64` and the Merkle definition are the same in every layout version. A restore may be given a migration registry built for the pipeline's profile: a set of steps, each a pure function from one 64-byte slot in layout `v` to the same slot in layout `v + 1`, registered under its source version `v`. A step reads only the slot it is given and keeps no state, so a migrated slot is a function of that slot's bytes alone. With a registry, and with `L` the runtime's layout version:
1. Step 3.1 accepts `layout_version == L`, or any `v < L` for which the registry holds a step for every version `v .. L - 1`. Any other version fails the `layout_version` check exactly as without a registry. Checks 3.2–3.4 run on the file's bytes as written, so the leaves and root are verified over the source-layout slots.
2. Selection (step 5) and the config compare (step 6) are unchanged.
3. At load (step 7), when the selected file's `layout_version` is `v < L`, every slot passes through the steps `v, v + 1, …, L - 1` in that order before it is written to live state. Live state then matches neither file, so `D_selected` and `D_other` are both set to all `page_count` bits and no leaf cache is kept for either file: the next commit to each file writes and rehashes every slot page, recomputes every Merkle leaf over the migrated slots, and writes a header with `layout_version = L`.

Without a registry (the default), validation and load are exactly steps 3–7.

`layout_version` is the library's slot-layout version, the same for every profile; an application profile has no slot-layout version of its own to migrate from (`[D]`, `NC-LIB-STATE-054`). An application that changes the bytes of a profile it has committed savepoints under gives the new layout a new profile id (ABI LLD §8.1).

## 7. Canonical export

`savepoint export B --out F` selects the latest valid file of `B.a` and `B.b`; when neither file exists it exits 66 (`NC-E-INPUT-MISSING`) and when a file exists but none is valid it exits 65 (`NC-E-SAVEPOINT-INVALID`), writing nothing in either case. It then writes the selected file's exact bytes to `F.tmp` (overwriting any stale `F.tmp` left by an interrupted export), calls `fdatasync(F.tmp)`, and runs full savepoint verification (§6 step 3) on `F.tmp`. If verification fails, it deletes `F.tmp`, leaves any existing `F` untouched, and exits 65 (`NC-E-SAVEPOINT-INVALID`). Otherwise it renames `F.tmp` to `F` and calls `fsync` on `F`'s parent directory. A crash mid-export never leaves a partial `F`. Because a valid file's content is a function of (state, cursors, epoch, barrier timestamp), exports from different runtimes and topologies at the same epoch are byte-identical.

Cross-runtime and baseline comparisons (the museum handshake) compare exports, not `B.a` / `B.b`. Which file holds which epoch depends on restore history.

## 8. Write budget and barrier cadence

- **Bytes per commit** = `4096 × |D_target pages| + 4096 × |trailer pages holding a leaf of a touched chunk| + 4096`.
- **`[D]` Cadence.** Production barriers are injected on a timer at ingress and recorded in the ingress log (so `ingress_record_offset − 1` names the injected CHECKPOINT on restore). The injector enforces `min_interval = expected_commit_bytes × 86400 / write_budget_bytes_per_day`, where `expected_commit_bytes` comes from the last 16 commits (16 × full size before any history exists).
- **Barrier injector.** The injector is the writer of the ingress log: the append-only file of 128-byte records that `run` reads as its ingress. Producers append records through it, and it appends a CHECKPOINT between two appends when one is due, so an injected CHECKPOINT occupies its own `ingress_index` and restore (§6 step 8) verifies it like any other barrier. A run reads the log the same way whether or not an injector wrote it; fixtures are written without one.
  - **When a barrier is due.** The injector reads time only from a clock it is given (a monotonic clock in production, a controlled clock in tests) and uses it only to decide when to inject. On each poll (its owner polls before every append and on its timer) a CHECKPOINT is due when `now - last_injection >= max(period, min_interval)`, where `period` is the configured timer period (`0`: as often as the budget allows) and `last_injection` starts at the clock reading taken when the injector is created.
  - **Budget window.** The injector holds the byte counts of the last 16 commits (the *bytes per commit* formula above), filled at creation with 16 copies of the full commit size, which equals the savepoint file size (§4). The committer's owner reports each commit's bytes, which replace the oldest entry. `expected_commit_bytes` is the window's mean (sum / 16, truncating) and `min_interval` in nanoseconds is `expected_commit_bytes × 86400 × 10^9 / write_budget_bytes_per_day`, computed in 128-bit unsigned integers and truncating.
  - **The injected record.** `status_flag = CHECKPOINT`, `sequence_id` = the next epoch (configured at creation as the last committed epoch + 1, then incremented per injection), `timestamp_ns` = the `timestamp_ns` of the last record appended before it (`0` when none), every other field zero and no CRC, so it passes host validation as a control record. Its timestamp comes from the log, never from the clock, so no clock reading reaches the ingress log or a savepoint header (`libraries-design.md`, rule 5).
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
| Atomicity | Initial file creation via `.tmp` → `fdatasync` → `rename` → dir `fsync`, then in-place A/B writes with header written last | Single file with copy and rename every epoch; creating `B.a` in place on epoch 1; in-place mmap | Creating `B.a` via `.tmp` ensures a crash during the first commit leaves neither `B.a` nor `B.b` on disk so restore performs a clean fresh start instead of failing with `NC-E-SAVEPOINT-INVALID`; subsequent in-place A/B writes write only dirty 4 KiB pages. |
| Missing pages in the stale file | Per-file accumulated dirty sets `DA` / `DB` | Writing only `D` | The stale file must also receive pages dirtied in the epoch it skipped. |
| Slot page writes of an in-place commit (`nc-rust`) | One `pwrite` per run of consecutive set pages | One `pwrite` per 4 KiB page; `pwritev` over the set pages | Uniform keys at the benchmark scale (1M slots, 250,000 records between barriers) dirty every page of the 64 MiB slot region, so one write per page is 15,625 system calls per commit; on the reference WSL2 ext4 disk the `fdatasync` after them took about 200 ms, against about 30 ms after one write of the same bytes. `pwritev` takes at most 1,024 vectors (`IOV_MAX`), so it would still need many calls and an iovec array per commit, while a run of consecutive pages is already one contiguous range of live state. The bytes, their order and the `fdatasync` boundaries are those of one write per page. |
| Starting the writeback of slot pages before hashing (`nc-rust`) | `sync_file_range(SYNC_FILE_RANGE_WRITE)` over the file after the slot page writes | Leaving writeback to the `fdatasync` of step 4; issuing that `fdatasync` from another thread while the leaves are hashed | Hashing 64 MiB takes about 30 ms on one core (about 5 ms on the hashing threads of step 3) and the device needs about 30 ms to take the pages, so started writeback overlaps the two: the `fdatasync` after a full 64 MiB write took about 27 ms without it and about 2 ms with it on the reference disk. The call only starts I/O the kernel may start at any time anyway; the durability points and their order are those of steps 4 and 6. |
| Leaf hashing (`nc-rust`) | Up to 8 scoped threads per hashing call (one per 16 chunks at most), the calling thread among them, taking blocks of 8 chunks from a shared cursor; each leaf stored at its chunk's index | Hashing on the committing thread alone; a static even split of the chunks; a thread pool kept across commits; a `rayon` dependency; a hashing call that also writes the trailer pages | One core hashed a uniform 64 MiB commit in about 28 ms, a third of a fraud-velocity run; the threads cut the hashing phase about fivefold on the reference box with other processes running. Spawning a few threads costs tens of microseconds per commit, so no pool or dependency is needed. A shared cursor keeps P-cores, E-cores and cores shared with other processes busy until the last block, where a static split waits for its slowest thread. Leaves are pure functions of their chunks, so no split or interleaving changes a byte, and keeping every file system call on the committing thread keeps the syscall order of §5 and the crash windows unchanged. With at most 8 threads a commit's hashing is already short beside its `fdatasync`, and the other cores stay free for the rest of the machine. |
| Truncating before a full rewrite | Only when the target's content is unknown (no leaf cache) | Before every commit whose `D_target` has every bit set | Cutting a file to 0 bytes frees its blocks and the rewrite allocates them again, so the next `fdatasync` also commits the allocation to the file-system journal (about 35 ms more per 64 MiB commit on the reference disk). A file whose leaf cache the committer holds (it committed the file, or restored from it) already has its exact length and zero padding, so truncating it changes no byte of the result. |
| Snapshot via `fork()` copy-on-write | Rejected | — | Unsafe in multithreaded Rust and Go processes and impossible in BEAM; huge pages turn every first write into a 2 MiB copy. |
| Writes outside operator dispatch | `StateTable::mark_all_dirty()`: an atomic request flag on the table, consumed by the next commit, which sets all of `D` | Writers marking the pages they touch; a `D` bitmap owned by the table | A missed page would leave a savepoint that verifies yet differs from live state. The table is what every writer holds (stage threads, tick handlers, builds without the `fs` feature), while `D`, `DA` and `DB` stay with the store that folds them; the commit is where the two meet. |
| Dirty unit | 4 KiB page, private per stage thread, set unconditionally on every operator dispatch | 64 KiB chunk; shared bitmap; conditional post-verdict set | Unconditional bit-set per dispatched record is branchless in the hot loop, and private bitmaps avoid lost-update races. |
| Integrity | SHA-256 Merkle over 64 KiB chunks with domain separation | XOR-fold; a single whole-file SHA-256 | XOR-fold misses paired changes. Leaves allow incremental rehash, parallel verification and naming the bad chunk. |
| Restore verification | Full (`O(state)` Merkle check), ordering header structure + CRC + header-derived size before config compare | Lazy per-chunk check; checking CLI size before header CRC | Checking header structure/CRC and header-derived size before comparing `slot_count`/`profile_id` ensures config mismatches exit 78 (`NC-E-SAVEPOINT-CONFIG`) rather than 65 (`NC-E-SAVEPOINT-INVALID`). |
| Commit at end of input without a barrier | Never | Implicit commit at EOF | An implicit commit invents an epoch absent from the input. A later CHECKPOINT with that id would then regress, and the baseline and handshake runs would disagree if either stops early. Fixtures end with CHECKPOINT then END_OF_STREAM. |
| Layout migration unit | A chain of pure per-slot steps `v → v + 1`, applied at load | One whole-region transform per version; one direct function from each old version to the current one; migrating the files on disk before the run | Per-slot steps cannot read other slots or carry state, so their output is identical in every runtime and topology. One step per version bump keeps old steps unchanged when a new version lands. The files on disk are never rewritten by restore; the ordinary commits replace their contents. |
| Integrity check of a migrating restore | Verify leaves and root over the file's bytes as written, then migrate | Migrate first and verify a recomputed root | The stored root was computed over the source-layout bytes; a root recomputed after migration would say nothing about whether the file is intact. |
| Dirty state after a migrating restore | `D_selected` and `D_other` all set, no leaf cache | `D_selected` zero, as for a same-version restore | The selected file still holds source-layout slots. An incremental commit to it would leave unwritten pages in the old layout under a header that declares `L`. |
| Where production barriers are injected | The injector writes the ingress log, and `run` reads that log | A source adapter inside the pipeline that injects barriers and copies every record to a log | Restore reads the barrier at `ingress_record_offset - 1` from the ingress file. When the injector writes that file, restore, validation and the pipeline stay unchanged, and no crash can leave a committed barrier that the log lacks. |
| Injected barrier timestamp | `timestamp_ns` of the last record appended before it | The clock reading at injection | `barrier_timestamp_ns` is copied into the savepoint header; a clock reading would put wall-clock time into a file the runtime writes. |
| `expected_commit_bytes` | Truncating mean of a 16-entry window filled at creation with the full commit size | Maximum of the window; the last commit alone; an empty window before the first commit | The mean is the expected size of the next commit. Filling the window with the full size makes a new injector start at the most conservative interval and relax only as real commits arrive. |
| `[D]` Key directory persistence | A sibling file of each savepoint file (`B.ka`, `B.kb`), committed and validated with the same A/B, CRC and Merkle discipline | The directory inside the savepoint image | Directory entries depend on first-seen order and table capacity, so placing them in the image would break the cross-runtime byte identity of the image and of its export. |
| `[D]` Key directory growth | Fixed power-of-two capacity set at pipeline start; overflow dead-letters as `KEYDIR_FULL` | Rehashing or growing mid-stream | The moment a table grows would depend on batch boundaries and runtime internals, so entry placement would differ across runtimes and batch sizes. |
| `[D]` Key directory hash | The SplitMix64 finalizer of the external key | A general-purpose hash | The finalizer is already implemented in every runtime for the fixture generator, and it needs no dependency. |
| Comparison artifact | `export` of the selected file | Comparing `B.a` / `B.b` directly | File assignment depends on restore history; export content does not. |
