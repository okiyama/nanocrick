---
parent: core
prefix: NC-CORE-STATE
---

# State — Leaf LLD (`NC-CORE-STATE`)

Parent: `docs/intent/core/core-design.md`
Depends on: `NC-CORE-ABI` (`NCSVPT.cpy`, `NCSTATE.cpy`)
Specs: `state-specs.md`
Targets: `crates/nanocrick-core/src/state.rs`, `crates/nanocrick-core/src/savepoint.rs`, `crates/nanocrick-core/src/restore.rs`, `crates/nanocrick-core/src/cadence.rs`

## 1. Scope

This LLD covers:
- the entity-indexed live state table;
- dirty tracking;
- the A/B savepoint pair (`B.a`, `B.b`), including the header's ingress sidecar cursor `slab_write_offset`;
- Merkle integrity;
- the commit and restore protocols;
- the storage seam through which the A/B store performs its file operations;
- why a savepoint restores under any operator chain and partition of its profile;
- the canonical export used to compare runs.

## 2. Live state table

- Slot `i` holds the state of the entity whose records carry `domain_id = i` (§10).
- `slot_count × 64` bytes of logical slot state in 64-byte-aligned process memory, padded with trailing zero bytes to `align4096(slot_count × 64)` so 4 KiB page writes on the tail page never read past the allocation. When the platform supports it, it is advised for 2 MiB transparent huge pages.
- It is never a mapping of a savepoint file.
- In v1 the live layout is the canonical slot layout.
- Stage threads share the table through `SlotRef` field accessors (runtime LLD §6.1). A single-threaded owner that holds the table exclusively, such as a downstream consumer (the murmuration repository's simulation), accesses the logical slots as one typed slice through `StateTable::slots_mut(&mut self) -> &mut [StateSlot]` (exactly `slot_count` slots, never the zero tail); `StateTable::load(&self, slots)` copies a `slot_count × 64`-byte slot region into the table and zeroes the tail, which is how restore and in-memory image loading fill it. The in-repository showcase `zoo/ants` does not own the table this way: it runs on the `fs` build as a pipeline whose `TickHandler` (runtime LLD §4) reads and writes the slots.
- `[D]` An operator may use a projected narrow layout only if the runtime translates it to and from canonical slots at commit and restore. Savepoint bytes are always canonical.

### 2.1 `[D]` Key directory

Where sparse 64-bit external keys are enabled (`NC-CORE-STATE-041`), a key directory (`NC-KEYDIR-ENTRY`, `NCKEYDIR.cpy`) maps each external key to a dense `domain_id` in first-seen ingress order.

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
- **Zero-padding rule.** Every padding region — header `_reserved[12]` (`112..123`), header page tail (`128..4095`), slot-region 4096-byte tail, and Merkle-trailer 4096-byte tail — must be written as zero and verified to be zero on restore.

**Merkle definition.**
- `leaf[i] = SHA-256(0x00 ‖ chunk_i)`. `chunk_i` is bytes `[i×65536, min((i+1)×65536, slot_count×64))` of the slot region; the last chunk is not padded when hashed.
- `state_root = SHA-256(0x01 ‖ leaf[0] ‖ … ‖ leaf[n−1])`.
- The trailer stores the leaves; the header stores the root.

**In-memory image.** `savepoint::image(state, profile_id, header_fields)` builds the complete file image (header page, slot region, trailer, zero padding) in memory: the exact bytes a creation commit (§5) writes for the same table, profile and header fields. The header fields are those a commit writes (§5), `slab_write_offset` among them. It is the commit path of a host without a file system, such as a downstream consumer's `wasm32` module (the murmuration repository), and its output is what `savepoint export` would produce for that epoch.

**Portability.** `nc-core` builds for `wasm32-unknown-unknown` with its `fs` cargo feature (on by default) disabled. The feature holds everything that needs a file system or threads: the A/B `Store`, `FileSource` and `FileSink`, `verify`, `inspect`, `export`, the restore checks and the pipeline runner. The in-memory subset (state table, dirty bitmaps, host validation, record forms, Merkle hashing, `image`, `validate_bytes`) has no platform dependency.

**Header.** Only deterministic fields (`NCSVPT.cpy`). `header_crc32` is CRC-32/ISO-HDLC over the first 124 header bytes (offsets `0..123` inclusive), `slab_write_offset` among them. Header bytes `128..4095` are zero.

**Sidecar cursor.** `slab_write_offset` (`u64`, header bytes `104..111`, `SH-SLAB-WRITE-OFFSET`) is the committed byte length of the ingress sidecar slab (`slab.bin`, `NC-INGRESS`) at the barrier the header commits. It is `0` when the pipeline's source keeps no slab, so such a pipeline's headers have zero in bytes `104..111`, and `layout_version` is `1` in every case. The state layer never interprets the value: the committer writes what the runtime supplies for the barrier (§5), validation accepts any value (§6 step 3), restore hands it back to the source (§6 step 10), and `savepoint inspect` prints it.

**Profiles.** `profile_id` is the pipeline's profile, a catalogue profile or an application profile (ABI LLD §8, §8.1). The state layer never interprets slot bytes: tracking, hashing, commit, validation, restore and export are the same for every profile, validation (§6 step 3) accepts any `profile_id`, and the config compare (§6 step 6) requires the selected file's `profile_id` to equal the pipeline's.

## 5. A/B commit protocol

The savepoint base path `B` names two files, `B.a` and `B.b`. Before any savepoint write begins, the egress and DLQ sinks are flushed and synced (`fdatasync`, runtime LLD §4). The header fields of a commit are supplied by the runtime: the epoch `E`, the ingress, egress and DLQ cursors, `barrier_timestamp_ns`, and `slab_write_offset`, the value of `Source::sidecar_offset()` (runtime LLD §5) that the runtime reads for the barrier (runtime LLD §4). Every file operation below is an operation of the store's `Storage` (§9); the system call named is the one `FsStorage` issues. On each CHECKPOINT barrier with epoch `E`:

1. **Target.** Select the file (`B.a` or `B.b`) that does *not* hold the latest valid epoch. If neither holds a valid epoch, the target is `B.a`.
2. **Initial file creation via `.tmp` vs. in-place A/B write:**
   - **Creation commit: when `target` does not exist on disk or its content is unknown.** Create `target.tmp` (`B.a.tmp` or `B.b.tmp`), set its length to the exact savepoint file size, write all slot pages (`0 .. page_count - 1`), compute and write all Merkle trailer pages, write the 4096-byte header page (with `epoch_id = E`, cursors, `barrier_timestamp_ns`, `slab_write_offset`, `state_root`, and `header_crc32`), call `fdatasync(target.tmp)`, atomically `rename(target.tmp, target)`, which replaces any file at `target`, `fsync` the parent directory, and clear `D_target`. The content of `target` is known only when this store restored from that file without migrating it or completed a commit to it, and no later commit of this store to it failed; the committer holds a leaf cache for exactly the files whose content is known. A target of unknown content is not opened, written, cut or removed; it stays as it is until the `rename` replaces it (§5.1).
   - **Commit in place: when `target` exists and its content is known.** The file then has its exact length and zero padding.
     1. **Choose pages.** The commit writes the pages set in `D_target`. When every bit is set (`mark_all_dirty`, or every page dirtied since the file's last commit) it rewrites every page in place.
     2. **Write slots.** For every page `p` (`0 <= p < page_count`) set in `D_target`, `pwrite` the 4 KiB page from live state into the slot region, in ascending page order. A run of consecutive set pages is one contiguous range of live state and of the file, and is written by one `pwrite` of the whole run; the run that holds the middle set page is split after it, where the crash harness's `payload_partial` point sits (conformance LLD §6.2). The committer then starts the writeback of the file (`Storage::start_writeback`; `FsStorage` issues Linux `sync_file_range` with `SYNC_FILE_RANGE_WRITE`, which neither waits nor makes anything durable), so the device writes the pages while step 3 hashes the touched chunks; durability still comes only from the `fdatasync` of step 4.
     3. **Write leaves.** For every 64 KiB chunk `c` (`c = p >> 4`) that contains at least one page set in `D_target` (a *touched chunk*), recompute `leaf[c]`, update the in-memory leaf cache, and `pwrite` every 4 KiB trailer page that holds at least one leaf of a touched chunk (`trailer_page = (c × 32) >> 12`), consecutive trailer pages in one `pwrite`.
     4. `fdatasync(target)`.
     5. **Write header.** Compute `state_root` from the leaf cache; `pwrite` the 4096-byte header page with `epoch_id = E`, cursors, `barrier_timestamp_ns`, `slab_write_offset`, `state_root`, and `header_crc32`.
     6. `fdatasync(target)`. The commit is now durable; clear `D_target`.

**Directory sync.** A directory sync is needed on every creation commit and after an export's rename. `kill -9` cannot lose a rename and so cannot test the directory sync: the conformance tooling (`NC-DST-CONF`, conformance LLD §6.1) verifies the creation-commit syscall order (write, `fdatasync`, `rename`, `fsync` of the directory) with a syscall trace of `nc-rust` with native and `c-ffi` operators, and the simulation harness (`NC-DST-SIM`) observes the same operations through the storage seam (§9).

**Crash windows:**
- **During a creation commit, before the `rename`:** the new bytes are in `target.tmp` alone, and `target` is absent or as it was. On restart, restore deletes stale `.tmp` files and sees either neither file (clean fresh start) or the images that were there before the commit.
- **Between in-place steps 2 and 6:** the target's slots or leaves are partly new, but its header still names the old root (or is torn). Verification fails on `target`, so restore selects the other file, which holds the previous valid epoch.
- **Never both:** the protocol never writes to the file holding the latest valid epoch, and it writes the other one in place only while the latest is known to be on the device (§5.1), so a valid savepoint always survives a kill, and a loss of power under the loss model of §5.1.

**Full-write conditions.** A creation commit writes every page. A commit in place writes every page when its target has not been written since a whole-table dirty request (§3) or every page was dirtied since its last commit.

**Disk space.** Two images are on disk between commits. During a creation commit whose target exists there are three, so a host needs room for three images whenever a run may start from a savepoint. A run that starts fresh and whose commits all succeed has two, so a disk that is too small for a third shows itself first at a restart. Two images are enough for such a run where a commit in place reuses the blocks of the file. A copy-on-write file system, btrfs among those of §5.1, is expected to write the changed pages to new blocks before it frees the old ones, so there a commit in place asks for free space as well, up to a whole image when every page is dirty; this is general knowledge and not measured here. A creation commit that finds too little space fails with `NC-E-IO`, whose message names the target and the system's error but neither `target.tmp` nor the third image, and leaves both images as they were (`NC-CORE-STATE-139`). Nothing is lost and the run cannot go on: every restart ends the same way until there is room. The partial `target.tmp` stays, and takes its space from the sinks as well, until the next `run` deletes it (§6 step 1). After a migrating restore the first two commits are creation commits and both need the room.

**A replaced image is a new file.** After a creation commit over an existing target, `B.a` or `B.b` is a file this process created: its mode and owner are those of a newly created file, a symbolic link at that path has become a plain file, and another hard link to the old file still names the old image. The process needs the right to create files in the directory, and an image that is itself a mount point (a single file bound into a container) cannot be replaced: the commit fails with `NC-E-IO` at the `rename`. Bind the directory instead. A reader that has the old file open or mapped stays on it: what it reads is whole and never becomes newer, and nothing tells it so. It sees later commits only when it opens the path again. The old file keeps its disk space until the last such reader closes it, which is room beyond the three images above.

**Hashing threads.** Merkle leaves are hashed on several threads wherever a whole slot region or a commit's chunks are hashed: a creation commit (all chunks), step 3 of an in-place commit (the touched chunks), `image`, and the leaf check of validation (§6 step 3, check 4, which then compares the leaves in ascending chunk order, so it reports the same first bad chunk). One hashing call runs on `min(8, available cores, ceil(chunks / 16))` threads, the calling thread among them, so a call of at most 16 chunks (1 MiB) stays on the calling thread; with the `fs` feature off every leaf is hashed on the calling thread. The threads take blocks of 8 consecutive chunks from a shared cursor until none is left, and each leaf is stored at its chunk's index; a thread the system refuses to start leaves its blocks to the others. A leaf is a function of its chunk's bytes alone, so the leaves, the trailer, `state_root` and every byte written are the same for every thread count and interleaving. The threads read live state and write only the leaf array: every system call on the savepoint files, and their order, stays on the committing thread as steps 1–6 give it, and the hashing ends before step 3's trailer writes begin. SHA-256 is the `sha2` crate's, which selects the x86 SHA extensions (SHA-NI) at run time when the CPU has them.

### 5.1 What survives a loss of power

A killed process loses nothing it wrote: the kernel still holds the bytes. A loss of power is different, and the commit protocol assumes the following of storage (the *loss model*):

- **Bytes.** A write or a change of length is on the device once a later `fdatasync` of that file has returned success. Until then a power cut keeps any subset of the 4 KiB pages concerned.
- **Names.** A created, renamed or removed name is on the device once a later `fsync` of its directory has returned success. Until then a power cut keeps or undoes each change by itself. A `rename` that returns an error has not happened.
- **A failed `fdatasync`** leaves the pages it did not write counted as clean. A later `fdatasync` of the file, by any process, returns success without writing them, and a power cut loses them. Only writing the bytes again makes the pages dirty again. This is known behaviour of the Linux kernel, not something this repository measures.
- **A failed directory sync** is covered by a later one that succeeds. This is an assumption about the file system; what is lost where it does not hold stands in `decisions/first-commit-after-restore.md`, *Limits*.

**Where the model is assumed.** The claim about a loss of power covers the storage in this table's first row and no other. The table rests on general knowledge of these file systems. Nothing in this repository cuts the power of a device or makes a file system fail a sync, and the power-cut test (§5.2) cannot tell, because its storage implements the model.

| File system | The model | Why |
|---|---|---|
| Local ext4 with its journal, XFS, btrfs, F2FS | assumed | Changes of names go through an ordered journal or log. A file system that cannot write it is expected to accept no further changes, so a directory sync does not succeed after one that failed |
| ext2, ext4 without a journal, FAT, exFAT; FUSE, 9p (the Windows drives of WSL2, such as `/mnt/c`) and network file systems | not claimed | A directory sync may succeed although the change that an earlier one failed to write is lost, and a `rename` over an existing file may not be atomic at a power cut |

A device that reports a sync as done before the bytes are durable is outside the model on every file system, and so is a mount whose options stop the file system from flushing the device's cache (`nobarrier`, `barrier=0`). The engine does not look at the file system a savepoint is on. What is claimed for `kill -9` does not depend on this model.

The model speaks of the two images. The names of the egress and DLQ sinks are the matter of the runtime's sinks (runtime LLD §5): a sink whose name a power cut took fails the run at §6 step 9 although the savepoint is whole.

**A restored image may not be on the device.** Restore reads images through the page cache. When the run that wrote the newest image was killed, or stopped by an error, after the header write and before the closing `fdatasync` returned success, or between the `rename` and the directory sync, the image is valid for every reader and may be gone after a loss of power. The other image is then the only one known to be on the device. For this reason a target of unknown content, which the first commit after a restore always has, is never overwritten.

**The rule.** The store writes `B.a` or `B.b` in place only when its last commit was to the other one and succeeded (`NC-CORE-STATE-137`). That image is on the device and is what a power cut leaves to restore. The rule follows from the choice in step 2: after a restore the store holds the leaf cache of the restored file alone, and that file becomes the target only when a commit to the other one has succeeded.

**What the restored file still owes the device.** The second commit after a restore writes the restored file in place, and only its dirty pages. The rest of the file is on the device: its header was written, or its name given, only after an `fdatasync` that covered every other page. What can be missing is the header page, which every commit in place writes, or the name, which the directory sync of the first commit covers.

Under the loss model, after any sequence of kills, failed operations and losses of power, `Store::open` therefore finds the state of the last commit that returned success, or of a later one that was attempted (`NC-CORE-STATE-138`). `decisions/first-commit-after-restore.md` weighs the alternatives.

### 5.2 The power-cut test

A test of the state crate runs the `Store` over a storage in memory that implements §5.1: it keeps for each file what programs see, what the device holds, and which pages differ. A kill stops the store after an operation and keeps what programs see. A power cut leaves what the device holds, plus the unsynced pages and names it is told to keep: none, all, or a seeded subset.

**Power-cut cases** (`NC-CORE-STATE-141`). *Every call* means every storage operation, those of `Store::open` included. An error from a `sync_data` is made twice: once with no page written, once with every second page written.

| Case | First event | Second event | What follows |
|---|---|---|---|
| One event | A kill after, or an error from, every call of each of the first five commits of a fresh run: two creations and three commits in place | none | A restart that makes three commits, with a power cut after every call |
| Two events | The same | In the restarted run, a kill after, or an error from, every call up to the end of its first commit | A second restart that makes three commits, with a power cut after every call |
| Power cut first | A power cut after every call of the first five commits of a fresh run | none | A restart that makes three commits, with a power cut after every call |
| Same store | An error from every call of the fifth commit | none | The store is used again for three commits, with a power cut after every call |
| Migrating restore | As in *One event*, in a run that writes an older layout version | none | A restart that migrates the image it restores (§6) and makes three commits, with a power cut after every call |

Every power cut is made with nothing kept, with everything kept and with seeded subsets. Each commit changes some pages and leaves others, so that an image with one stale page is not the image of any commit. The slots of the older layout version differ from the migrated ones wherever a commit has written, so an image that holds slots of both is not the image of any commit either.

`NC-CORE-STATE-138` speaks of any sequence, and the test makes the sequences of the table. No case has more than two events before the last power cut, and none interrupts a run that migrated and then lets another one commit.

**Defective stores** (`NC-CORE-STATE-142`). Each is the store over an adapter that changes the operations of a creation commit whose target exists. The violations are required in the cases *One event* and *Migrating restore*, in each by itself.

| Defective store | Violation required after |
|---|---|
| Cuts the target and rewrites it in place | a kill, and an error |
| Syncs the restored image and the directory first, then rewrites the target in place | an error of a sync; none after a kill, which this repair covers |
| Skips the directory sync, of every creation commit | any first event |
| Removes the target before the `rename` | a kill, and an error |

## 6. Restore protocol

1. **Delete stale `.tmp` files** (`run` only). Remove `B.a.tmp` and `B.b.tmp` if present. `savepoint export`, `verify` and `inspect` never write, rename or delete `B.a`, `B.b`, `B.a.tmp` or `B.b.tmp`; `export --out F` may write `F` and `F.tmp` anywhere, but exits 64 if `F` resolves to one of those four files.
2. **Neither `B.a` nor `B.b` exists:** fresh start. Zero live state, `epoch_id = 0`, all cursors `0`, `ingress_index = 0`, `DA = DB =` all `page_count` bits set to `1` (bits `>= page_count` zero). Create the egress and DLQ sinks if missing and truncate both to `0` bytes; a missing parent directory of either sink fails with `NC-E-IO` (exit 74). Then the runtime calls the source's `restore_sidecar(0)`, as in step 10 (`NC-CORE-RT-066`, `NC-CORE-RT-067`).
3. **Validate each existing file (`B.a` and `B.b`)**, rejecting a file on the first failure in this exact order:
   1. **Header structure:** file length `>= 4096`; `magic == "NCRKSVPT"`; `layout_version == 1` (or, with a migration registry, a version the registry accepts; see *Layout migration* below); `header_size == 128`; `slot_size == 64`; `chunk_size == 65536`; `1 <= slot_count <= 2^32` (checked before any size arithmetic, since `domain_id` is `u32`); `chunk_count == ceil(slot_count × 64 / 65536)`; header `_reserved[12]` (`112..123`) and header page padding (`128..4095`) are all zero. `slab_write_offset` (`104..111`) may hold any value.
   2. **Header CRC:** `header_crc32` equals CRC-32/ISO-HDLC over header bytes `0..123`.
   3. **File size and padding from the header's `slot_count`:** file byte length equals `4096 + align4096(header.slot_count × 64) + align4096(header.chunk_count × 32)`, and all padding bytes in the slot-region 4096-byte tail and Merkle-trailer 4096-byte tail are zero.
   4. **Merkle leaves and root:** every leaf `i` in `0..header.chunk_count` equals `SHA-256(0x00 ‖ chunk_i)`, and `state_root` equals `SHA-256(0x01 ‖ leaf[0] ‖ … ‖ leaf[chunk_count − 1])`.
4. **No file valid, at least one of `B.a` or `B.b` exists:** fail with `NC-E-SAVEPOINT-INVALID` and exit 65. A fresh start is never implied when `B.a` or `B.b` exists.
5. **Select** the valid file with the greatest `epoch_id`. Two valid files never hold equal epochs; if they do, fail with `NC-E-INVARIANT` and exit 70.
6. **Config compare.** Compare the selected file's `header.slot_count` and `header.profile_id` against the pipeline configuration; if either differs, fail with `NC-E-SAVEPOINT-CONFIG` and exit 78. Nothing else is compared: not the operator chain, its owned-byte masks, the stage partition, the batch size or the ring capacity (§10).
7. **Load** its slot region into live state. Set `D_selected =` all zeros and `D_other =` all `page_count` bits set to `1` (bits `>= page_count` zero).
8. **Ingress.**
   - If ingress length `< ingress_record_offset × 128`, fail with `NC-E-INPUT-MISMATCH` (exit 65).
   - If `epoch_id > 0`, the record at index `ingress_record_offset − 1` must pass its CRC check (when `CRC_PRESENT`), have status CHECKPOINT, have every control zero-list field zero, and have `sequence_id = epoch_id`; otherwise fail with `NC-E-INPUT-MISMATCH` (exit 65). This re-read is not run through the `BARRIER_REGRESSION` check, and it is not counted in `records_in`. After restore the last committed epoch is `epoch_id`, and normal validation resumes at the cursor.
   - Set `ingress_index = ingress_record_offset` (absolute record index from the file start).
   - Seek to `ingress_record_offset`.
9. **Egress and DLQ.** A missing sink counts as length 0; a missing parent directory fails with `NC-E-IO` (exit 74). If a sink's committed `offset × 128` exceeds its actual length, fail with `NC-E-SINK-SHORT` (exit 65). Otherwise `ftruncate` each to exactly `offset × 128`.
10. **Sidecar.** The runtime calls the pipeline source's `Source::restore_sidecar(committed)` (runtime LLD §5) with the selected header's `slab_write_offset` (`NC-CORE-RT-066`, `NC-CORE-RT-067`). A source that keeps a slab truncates it to that length (`NC-INGRESS`); a source without one keeps the default method, which does nothing. An error it returns fails the run with that error before any ingress record is processed (`NC-CORE-RT-068`).

**Layout migration (optional).** `layout_version` names the byte layout of the slots in the slot region. The header, the file structure (§4), `slot_size == 64` and the Merkle definition are the same in every layout version. A restore may be given a migration registry built for the pipeline's profile: a set of steps, each a pure function from one 64-byte slot in layout `v` to the same slot in layout `v + 1`, registered under its source version `v`. A step reads only the slot it is given and keeps no state, so a migrated slot is a function of that slot's bytes alone. With a registry, and with `L` the runtime's layout version:
1. Step 3.1 accepts `layout_version == L`, or any `v < L` for which the registry holds a step for every version `v .. L - 1`. Any other version fails the `layout_version` check exactly as without a registry. Checks 3.2–3.4 run on the file's bytes as written, so the leaves and root are verified over the source-layout slots.
2. Selection (step 5) and the config compare (step 6) are unchanged.
3. At load (step 7), when the selected file's `layout_version` is `v < L`, every slot passes through the steps `v, v + 1, …, L - 1` in that order before it is written to live state. Live state then matches neither file, so `D_selected` and `D_other` are both set to all `page_count` bits and no leaf cache is kept for either file: the next commit to each file is a creation commit, which writes and rehashes every slot page, recomputes every Merkle leaf over the migrated slots, and writes a header with `layout_version = L`.

Without a registry (the default), validation and load are exactly steps 3–7.

`layout_version` is the library's slot-layout version, the same for every profile; an application profile has no slot-layout version of its own to migrate from (`[D]`, `NC-CORE-STATE-054`). An application that changes the bytes of a profile it has committed savepoints under gives the new layout a new profile id (ABI LLD §8.1).

## 7. Canonical export

`savepoint export B --out F` selects the latest valid file of `B.a` and `B.b`; when neither file exists it exits 66 (`NC-E-INPUT-MISSING`) and when a file exists but none is valid it exits 65 (`NC-E-SAVEPOINT-INVALID`), writing nothing in either case. It then writes the selected file's exact bytes to `F.tmp` (overwriting any stale `F.tmp` left by an interrupted export), calls `fdatasync(F.tmp)`, and runs full savepoint verification (§6 step 3) on `F.tmp`. If verification fails, it deletes `F.tmp`, leaves any existing `F` untouched, and exits 65 (`NC-E-SAVEPOINT-INVALID`). Otherwise it renames `F.tmp` to `F` and calls `fsync` on `F`'s parent directory. A crash mid-export never leaves a partial `F`. Because a valid file's content is a function of (state, cursors, sidecar cursor, epoch, barrier timestamp), exports at the same epoch are byte-identical across stage partitions, batch sizes, ring capacities and operator implementations.

Comparisons between runs (the conformance matrix, the crash harness, the simulation oracle) compare exports, not `B.a` / `B.b`. Which file holds which epoch depends on restore history.

## 8. Write budget and barrier cadence

- **Bytes per commit** = `4096 × |D_target pages| + 4096 × |trailer pages holding a leaf of a touched chunk| + 4096`.
- **`[D]` Cadence.** Production barriers are injected on a timer at ingress and recorded in the ingress log (so `ingress_record_offset − 1` names the injected CHECKPOINT on restore). The injector enforces `min_interval = expected_commit_bytes × 86400 / write_budget_bytes_per_day`, where `expected_commit_bytes` comes from the last 16 commits (16 × full size before any history exists).
- **Barrier injector.** The injector is the writer of the ingress log: the append-only file of 128-byte records that `run` reads as its ingress. Producers append records through it, and it appends a CHECKPOINT between two appends when one is due, so an injected CHECKPOINT occupies its own `ingress_index` and restore (§6 step 8) verifies it like any other barrier. A run reads the log the same way whether or not an injector wrote it; fixtures are written without one.
  - **When a barrier is due.** The injector reads time only from a clock it is given (a monotonic clock in production, a controlled clock in tests) and uses it only to decide when to inject. On each poll (its owner polls before every append and on its timer) a CHECKPOINT is due when `now - last_injection >= max(period, min_interval)`, where `period` is the configured timer period (`0`: as often as the budget allows) and `last_injection` starts at the clock reading taken when the injector is created.
  - **Budget window.** The injector holds the byte counts of the last 16 commits (the *bytes per commit* formula above), filled at creation with 16 copies of the full commit size, which equals the savepoint file size (§4). The committer's owner reports each commit's bytes, which replace the oldest entry. `expected_commit_bytes` is the window's mean (sum / 16, truncating) and `min_interval` in nanoseconds is `expected_commit_bytes × 86400 × 10^9 / write_budget_bytes_per_day`, computed in 128-bit unsigned integers and truncating.
  - **The injected record.** `status_flag = CHECKPOINT`, `sequence_id` = the next epoch (configured at creation as the last committed epoch + 1, then incremented per injection), `timestamp_ns` = the `timestamp_ns` of the last record appended before it (`0` when none), every other field zero and no CRC, so it passes host validation as a control record. Its timestamp comes from the log, never from the clock, so no clock reading reaches the ingress log or a savepoint header (`core-design.md`, rule 5).
- **Reference budget:** 86.4 GiB/day on the savepoint drive. Use the drive with DRAM cache (970 EVO Plus) for savepoints, egress and DLQ.
- **Fixtures** use record-count barriers.

Uniform keys over 1M accounts dirty nearly every page between barriers 250,000 records apart. Incremental commits pay off under skew (Zipf) and for state larger than the per-epoch touch set.

## 9. Storage seam

The A/B `Store` performs every file operation of restore (§6 steps 1 and 3: removing stale `.tmp` files, testing whether `B.a` and `B.b` exist, reading them) and of commit (§5) on `B.a`, `B.b`, `B.a.tmp`, `B.b.tmp` and their parent directory through the `Storage` implementation it is constructed with, and by no other means. `FsStorage`, over `std::fs`, is the default, and a store constructed without a storage uses it. The simulation harness (`nanocrick-dst`, `NC-DST-SIM`) supplies `SimStorage`, which keeps files in memory behind the same trait and injects faults (a torn write, a flipped bit, a failed sync) at chosen operations.

```rust
pub enum OpenMode { Read, ReadWrite, CreateTruncate }
pub trait Storage {
    type File;
    fn open(&mut self, path: &Path, mode: OpenMode) -> io::Result<Self::File>; // NotFound when absent (Read, ReadWrite)
    fn exists(&mut self, path: &Path) -> io::Result<bool>;
    fn len(&mut self, f: &mut Self::File) -> io::Result<u64>;
    fn set_len(&mut self, f: &mut Self::File, len: u64) -> io::Result<()>;
    fn write_at(&mut self, f: &mut Self::File, offset: u64, buf: &[u8]) -> io::Result<()>;     // all of buf
    fn read_at(&mut self, f: &mut Self::File, offset: u64, buf: &mut [u8]) -> io::Result<()>;  // all of buf
    fn sync_data(&mut self, f: &mut Self::File) -> io::Result<()>;
    fn start_writeback(&mut self, f: &mut Self::File) -> io::Result<()> { Ok(()) }
    fn rename(&mut self, from: &Path, to: &Path) -> io::Result<()>;
    fn sync_dir(&mut self, dir: &Path) -> io::Result<()>;
    fn remove(&mut self, path: &Path) -> io::Result<()>;                                        // NotFound when absent
}
pub struct FsStorage;
pub struct Store<S: Storage = FsStorage> { /* paths, D, DA, DB, leaf caches, latest file, storage */ }
```

| Operation | `FsStorage` system call |
|---|---|
| `open(Read)` | `open(2)` with `O_RDONLY` |
| `open(ReadWrite)` | `open(2)` with `O_RDWR` |
| `open(CreateTruncate)` | `open(2)` with `O_WRONLY \| O_CREAT \| O_TRUNC` |
| `exists` | `lstat(2)` (`std::fs::symlink_metadata`; not found is `false`) |
| `len` | `fstat(2)` on the open file |
| `set_len` | `ftruncate(2)` |
| `write_at` | `pwrite(2)`, repeated until the whole buffer is written |
| `read_at` | `pread(2)`, repeated until the whole buffer is read |
| `sync_data` | `fdatasync(2)` |
| `start_writeback` | `sync_file_range(2)` with `SYNC_FILE_RANGE_WRITE` over the whole file on Linux; nothing elsewhere |
| `rename` | `rename(2)` |
| `sync_dir` | `open(2)` of the directory, then `fsync(2)` on it (an empty parent path is the current directory) |
| `remove` | `unlink(2)` |

- **One operation sequence.** The committer decides every operation from its own state (which files exist, `D`, `DA`, `DB`, the leaf caches, the file holding the latest epoch), the live table and the commit's header fields, never from the storage implementation. For the same inputs, while every operation succeeds, it issues the same operations, on the same paths, at the same offsets, with the same bytes, in the same order through `FsStorage` and through any other `Storage`. A simulation can therefore count a commit's operations, replay the commit, and stop or corrupt it at operation `k`. The order is the order of §5; every operation runs on the committing thread (§5, *Hashing threads*).
- **A failed operation.** When an operation of a commit returns an error, the committer issues no further operation for that commit and returns `NC-E-IO` naming the file, which `Pipeline::run` returns (exit 74). It keeps no leaf cache for the target, so if the `Store` is reused, a later commit to that target treats its content as unknown and is a creation commit (§5 step 2).
- **`rename` onto an existing file** is a regular case: the first commit after a restore replaces an image this way (§5 step 2). An implementation of `Storage` has to replace the file at `to` in one step, as `rename(2)` does.
- **Scope.** `savepoint verify`, `inspect` and `export` read and write files named on the command line through `std::fs`; they are not part of the seam. The egress and DLQ sinks and the ingress source are the runtime's `Sink` and `Source` traits (runtime LLD §5), for which the simulation harness supplies its own implementations.

**Restore through the seam.** Restore performs its file operations through the same `Storage`: a failure other than not-found is `NC-E-IO`, never a reason to call a file invalid or absent, and the operation sequence is the same through every implementation. The sinks and sidecars are touched only after an image is selected or a fresh start is decided (§6 step 2 and steps 9 and 10).

## 10. Entity-indexed state and topology independence

- **Entity index.** Slot `i` of the live table, and of a savepoint's slot region, is the state of the entity whose records carry `domain_id = i`. Every operator of a chain, in whatever stage it runs, reads and writes `StateSlot[domain_id]` in place under its `owned_slot_bytes` mask (ABI LLD §9). No state is keyed by operator, stage or partition.
- **No trace of stage boundaries.** A CHECKPOINT barrier drains every stage before it reaches the terminal stage (runtime LLD §4), so when the committer runs, every record before the barrier has passed every operator of the chain and no record after it has reached any. The live table at the barrier, and with it the committed image and its export, is therefore the same for every stage partition of the chain. The barrier drain is why a savepoint carries no trace of stage boundaries.
- **What restore compares.** The config compare (§6 step 6) checks `slot_count` and `profile_id` and nothing else. The header records no operator chain, owned-byte mask, partition, batch size or ring capacity, so a savepoint committed under any chain and partition restores under any chain and partition of the same profile and slot count. A restored run under another partition, batch size or ring capacity of the same chain produces the egress, DLQ and export bytes the committing configuration would have produced (`NC-CORE-RT-070`; the matrix of `NC-DST-CONF-021` checks the same identity for uninterrupted runs).
- **Reserved slot bytes are state.** Restore loads every slot byte unchanged (§6 step 7) and checks no slot byte against the configured chain or against zero. A profile's reserved bytes (for ACCOUNT, bytes `35..39` reserved for catalogue fields and the slack `40..63`, ABI LLD §8) restore exactly as written, whether still zero or written by an operator absent from the configured chain.
- **Claiming slack.** Every reserved byte of a profile is claimable, not only its slack (for ACCOUNT, `35..39` as well as `40..63`). A chain that adds an operator owning slot bytes that no operator of the committing chain owned restores that chain's savepoints, and the added operator reads zero in those bytes of every slot until it writes them: the table starts zeroed (§6 step 2) and nothing of the committing pipeline wrote them. A tick handler may write any slot byte (runtime LLD §4), so this zero holds only for bytes the committing pipeline's tick handler, if any, did not write. That the added operator's mask is disjoint from the other operators' masks is checked when the pipeline is built (runtime LLD §3), not at restore. This is the mechanism behind the topological upgrade of the HLD.
- **Accepted risk.** Restore cannot tell whether the configured chain reads slot bytes as the committing chain wrote them. A program that changes the meaning of bytes it has committed under picks a new profile id (ABI LLD §8.1).

## 11. Known-answer vectors

| Vector | Value |
|---|---|
| Zero state, `slot_count` 3000: `chunk_count` | 3 (last chunk 60,928 bytes) |
| … leaf[0] | `3266304f31be278d06c3bd3eb9aa3e00c59bedec0a890de466568b0b90b0e01f` |
| … leaf[2] | `4f06a201ddda7aed9c2514fe8df80be05872bfa1e4178175db2ef1b7163036a1` |
| … root | `54812d574e387ec5c3598322003ca1324e1ec1dc5de30bef96e7e098e08e35bb` |
| Zero state, `slot_count` 1,000,000: `chunk_count`, root | 977 (last chunk 36,864 bytes), `acc48b091384483de0592359a827dcb0f22131a953f6bc6d62b299da1197f7cd` |
| Header: zero state 1M slots, profile 1, epoch 1, ingress 250,001, egress 0, DLQ 0, `barrier_timestamp_ns` 1,700,000,000,250,000,000, `slab_write_offset` 0 | `header_crc32 = 0xc902d889` |

## 12. Decisions & Alternatives

| Decision | Chosen | Rejected | Why |
|---|---|---|---|
| A/B images, each with its own header, over a single file with two ping-pong headers | Two images `B.a` and `B.b`, each a complete file with its own 128-byte header written last; restore selects the valid image with the highest `epoch_id` | One `savepoint.bin` with two 64-byte headers at `0..128` over one shared slot array | Commits write dirty 4 KiB pages in place. Over one shared array, epoch `N`'s pages overwrite bytes that epoch `N-1`'s root covers, so a crash mid-write leaves neither header verifiable against the array and both epochs are lost. With two images the commit never touches the image that holds the latest valid epoch, so a torn write falls back to it (`docs/decisions/embeddable-rust-pivot.md`). The cost is twice the disk space of the state, and three times while a creation commit replaces an image (§5, *Disk space*). |
| Atomicity | File creation via `.tmp` → `fdatasync` → `rename` → dir `fsync`, then in-place A/B writes with header written last | Single file with copy and rename every epoch; creating `B.a` in place on epoch 1; in-place mmap | Creating `B.a` via `.tmp` ensures a crash during the first commit leaves neither `B.a` nor `B.b` on disk so restore performs a clean fresh start instead of failing with `NC-E-SAVEPOINT-INVALID`; subsequent in-place A/B writes write only dirty 4 KiB pages. |
| Missing pages in the stale file | Per-file accumulated dirty sets `DA` / `DB` | Writing only `D` | The stale file must also receive pages dirtied in the epoch it skipped. |
| Slot page writes of an in-place commit | One `pwrite` per run of consecutive set pages | One `pwrite` per 4 KiB page; `pwritev` over the set pages | Uniform keys at the benchmark scale (1M slots, 250,000 records between barriers) dirty every page of the 64 MiB slot region, so one write per page is 15,625 system calls per commit; on the reference WSL2 ext4 disk the `fdatasync` after them took about 200 ms, against about 30 ms after one write of the same bytes. `pwritev` takes at most 1,024 vectors (`IOV_MAX`), so it would still need many calls and an iovec array per commit, while a run of consecutive pages is already one contiguous range of live state. The bytes, their order and the `fdatasync` boundaries are those of one write per page. |
| Starting the writeback of slot pages before hashing | `sync_file_range(SYNC_FILE_RANGE_WRITE)` over the file after the slot page writes | Leaving writeback to the `fdatasync` of step 4; issuing that `fdatasync` from another thread while the leaves are hashed | Hashing 64 MiB takes about 30 ms on one core (about 5 ms on the hashing threads of step 3) and the device needs about 30 ms to take the pages, so started writeback overlaps the two: the `fdatasync` after a full 64 MiB write took about 27 ms without it and about 2 ms with it on the reference disk. The call only starts I/O the kernel may start at any time anyway; the durability points and their order are those of steps 4 and 6. |
| Leaf hashing | Up to 8 scoped threads per hashing call (one per 16 chunks at most), the calling thread among them, taking blocks of 8 chunks from a shared cursor; each leaf stored at its chunk's index | Hashing on the committing thread alone; a static even split of the chunks; a thread pool kept across commits; a `rayon` dependency; a hashing call that also writes the trailer pages | One core hashed a uniform 64 MiB commit in about 28 ms, a third of a fraud-velocity run; the threads cut the hashing phase about fivefold on the reference box with other processes running. Spawning a few threads costs tens of microseconds per commit, so no pool or dependency is needed. A shared cursor keeps P-cores, E-cores and cores shared with other processes busy until the last block, where a static split waits for its slowest thread. Leaves are pure functions of their chunks, so no split or interleaving changes a byte, and keeping every file system call on the committing thread keeps the syscall order of §5 and the crash windows unchanged. With at most 8 threads a commit's hashing is already short beside its `fdatasync`, and the other cores stay free for the rest of the machine. |
| A target of unknown content | A creation commit: `target.tmp`, `fdatasync`, `rename`, directory `fsync` | Cutting the target to 0 bytes and rewriting it in place; syncing the restored image first; rewriting the restored image, or its header page, first; leaving it to the host | After a restore the target may be the only image on the device (§5.1), so overwriting it can lose both. Syncing the restored image writes nothing after a failed sync. Rewriting it costs a second image per restart, and rewriting its header page in place writes to the newest image. The creation commit writes the bytes a full rewrite writes anyway. Its price is room for a third image while it runs (`decisions/first-commit-after-restore.md`). |
| A full rewrite of a target whose leaf cache the committer holds | In place, without cutting the file | Cutting it to 0 bytes first; a creation commit | Both alternatives free the file's blocks and allocate new ones, so the next `fdatasync` also commits the allocation to the file-system journal (about 35 ms more per 64 MiB commit on the reference disk for the cut). The file already has its exact length and zero padding, and the other image is on the device, so neither gains anything. |
| Snapshot via `fork()` copy-on-write | Rejected | — | Unsafe in a multithreaded process (the child holds only the forking thread, with whatever locks the others held); huge pages turn every first write into a 2 MiB copy. |
| Writes outside operator dispatch | `StateTable::mark_all_dirty()`: an atomic request flag on the table, consumed by the next commit, which sets all of `D` | Writers marking the pages they touch; a `D` bitmap owned by the table | A missed page would leave a savepoint that verifies yet differs from live state. The table is what every writer holds (stage threads, tick handlers, builds without the `fs` feature), while `D`, `DA` and `DB` stay with the store that folds them; the commit is where the two meet. |
| Dirty unit | 4 KiB page, private per stage thread, set unconditionally on every operator dispatch | 64 KiB chunk; shared bitmap; conditional post-verdict set | Unconditional bit-set per dispatched record is branchless in the hot loop, and private bitmaps avoid lost-update races. |
| Merkle over 64 KiB chunks over a whole-array CRC64 | Domain-separated SHA-256 Merkle tree over 64 KiB chunks, root in the header under `header_crc32` | A 64-bit CRC (CRC64) over the whole slot array per barrier | A whole-array checksum costs `O(state)` at every barrier; the Merkle tree rehashes only touched chunks (`O(dirty)`) and names the first corrupted chunk. A CRC also detects only accidental changes, while the SHA-256 root binds the header to the exact slot bytes. |
| Integrity | SHA-256 Merkle over 64 KiB chunks with domain separation | XOR-fold; a single whole-file SHA-256 | XOR-fold misses paired changes. Leaves allow incremental rehash, parallel verification and naming the bad chunk. |
| Restore verification | Full (`O(state)` Merkle check), ordering header structure + CRC + header-derived size before config compare | Lazy per-chunk check; checking CLI size before header CRC | Checking header structure/CRC and header-derived size before comparing `slot_count`/`profile_id` ensures config mismatches exit 78 (`NC-E-SAVEPOINT-CONFIG`) rather than 65 (`NC-E-SAVEPOINT-INVALID`). |
| Commit at end of input without a barrier | Never | Implicit commit at EOF | An implicit commit invents an epoch absent from the input. A later CHECKPOINT with that id would then regress, and a run that stops early would disagree with its uninterrupted baseline. Fixtures end with CHECKPOINT then END_OF_STREAM. |
| Layout migration unit | A chain of pure per-slot steps `v → v + 1`, applied at load | One whole-region transform per version; one direct function from each old version to the current one; migrating the files on disk before the run | Per-slot steps cannot read other slots or carry state, so their output is identical in every topology and for every thread count. One step per version bump keeps old steps unchanged when a new version lands. The files on disk are never rewritten by restore; the ordinary commits replace their contents. |
| Integrity check of a migrating restore | Verify leaves and root over the file's bytes as written, then migrate | Migrate first and verify a recomputed root | The stored root was computed over the source-layout bytes; a root recomputed after migration would say nothing about whether the file is intact. |
| Dirty state after a migrating restore | `D_selected` and `D_other` all set, no leaf cache | `D_selected` zero, as for a same-version restore | The selected file still holds source-layout slots. An incremental commit to it would leave unwritten pages in the old layout under a header that declares `L`. |
| Where production barriers are injected | The injector writes the ingress log, and `run` reads that log | A source adapter inside the pipeline that injects barriers and copies every record to a log | Restore reads the barrier at `ingress_record_offset - 1` from the ingress file. When the injector writes that file, restore, validation and the pipeline stay unchanged, and no crash can leave a committed barrier that the log lacks. |
| Injected barrier timestamp | `timestamp_ns` of the last record appended before it | The clock reading at injection | `barrier_timestamp_ns` is copied into the savepoint header; a clock reading would put wall-clock time into a file the runtime writes. |
| `expected_commit_bytes` | Truncating mean of a 16-entry window filled at creation with the full commit size | Maximum of the window; the last commit alone; an empty window before the first commit | The mean is the expected size of the next commit. Filling the window with the full size makes a new injector start at the most conservative interval and relax only as real commits arrive. |
| `[D]` Key directory persistence | A sibling file of each savepoint file (`B.ka`, `B.kb`), committed and validated with the same A/B, CRC and Merkle discipline | The directory inside the savepoint image | Directory entries depend on first-seen order and table capacity, so placing them in the image would make the image and its export depend on the directory's capacity and probe history, not on slot state alone. |
| `[D]` Key directory growth | Fixed power-of-two capacity set at pipeline start; overflow dead-letters as `KEYDIR_FULL` | Rehashing or growing mid-stream | The moment a table grows would depend on batch boundaries and runtime internals, so entry placement would differ across batch sizes and partitions. |
| `[D]` Key directory hash | The SplitMix64 finalizer of the external key | A general-purpose hash | The finalizer is already implemented for the fixture generator (`nc-datagen`), and it needs no dependency. |
| Comparison artifact | `export` of the selected file | Comparing `B.a` / `B.b` directly | File assignment depends on restore history; export content does not. |
| Where the sidecar cursor is committed | `slab_write_offset` in header bytes `104..111`, under `header_crc32`, written by the same header write as the other cursors | A cursor file beside the slab; a cursor inside `slab.bin` | One header write commits the slab length with the ingress, egress and DLQ cursors, so after any crash the slab, the sinks and the ingress cursor describe the same barrier. A separate file needs its own atomic protocol and can disagree with the header. A pipeline without a slab writes zero there, so its headers and every KAT are unchanged and `layout_version` stays `1`. |
| How the sidecar cursor reaches the state layer | Two defaulted `Source` methods: `sidecar_offset()` read by the runtime at each barrier, `restore_sidecar(committed)` called at restore and fresh start | The state layer opening `slab.bin` itself; a separate slab-store trait passed to the `Store` | The source is what appends to the slab, so it alone knows its length; defaulted methods leave every existing source unchanged. The state layer stays ignorant of ingress formats. |
| File operations of the A/B store | Through a `Storage` trait with `FsStorage` as the default; `Store<S: Storage = FsStorage>` | Calling `std::fs` directly and injecting faults only by `kill -9`; an `LD_PRELOAD` shim; `cfg(test)` hooks inside the committer; a `dyn Storage` object | In-process storage lets a seeded simulation land a torn write or a failed sync at a chosen operation, reproducibly, which `kill -9` cannot. A shim is platform-specific and cannot be seeded from the test. Test hooks would test a different committer from the one that ships. A type parameter with a default keeps `Store` meaning the file-system store and dispatches statically. |
| Restore's config compare | `slot_count` and `profile_id` only | Also recording and comparing the operator chain, its owned-byte masks or the partition (a topology hash in the header) | A savepoint names entities, not stages. Comparing the topology would make every refactor of the pipeline invalidate its state. Accepted risk: a chain that reads bytes another chain wrote with a different meaning; such a program picks a new profile id. |
| Reserved slot bytes at restore | Loaded as written; never compared with zero or with the configured chain's masks | Requiring bytes no configured operator owns to be zero; zeroing them at load | A zero check fails every restore after an operator that wrote those bytes left the chain. Zeroing at load would discard the state of an operator that is removed and later restored to the chain, and would make the loaded table depend on the chain. |
