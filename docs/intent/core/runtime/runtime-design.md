---
parent: core
prefix: NC-CORE-RT
---

# Runtime — Leaf LLD (`NC-CORE-RT`)

Parent: `docs/intent/core/core-design.md`
Depends on: `NC-CORE-ABI`, `NC-CORE-STATE`
Specs: `runtime-specs.md`
Targets: `crates/nanocrick-core/src/pipeline/`, `crates/nanocrick/`, `crates/nanocrick-cli/`

## 1. Scope

This LLD covers:
- operator chains and topology partitions;
- stage rings and barrier alignment;
- sources, sinks, the dead-letter path and a source's sidecar cursor;
- ownership enforcement;
- the public Rust API and its packaging into crates;
- the `nc-rust` CLI contract, exit codes and error codes;
- testable characteristics.

## 2. Execution model

- **Operator chain.** An ordered list `op[0..n)`, all declaring the pipeline's `layout_id` and `profile_id`. A pipeline runs one layout and one profile, each either a catalogue id or an application id (ABI LLD §7.1, §8.1).
- **Partition.** A list of positive integers summing to `n` that splits the chain into contiguous stages. For the three-operator fraud chain: `3` (one stage), `2,1` (two stages), `1,1,1` (three stages). The topology is the partition; changing it never changes the chain.
- **Stage.** One thread. A stage runs its operators on each record in chain order.
- **Rings.** Adjacent stages are joined by an in-memory bounded SPSC ring of capacity `ring_capacity` (a power of two), counted in elements: one element is one record envelope (a live record or a tombstone) or one control marker (a CHECKPOINT, a TICK drained for a tick handler, end of input, a truncated tail), so a ring holds at most `ring_capacity` records (`NC-CORE-RT-010`). (`NC-RING-HEADER` is used only for cross-process shared-memory rings, not in-process stage rings.) A ring allocates its slot array once, at construction; pushing, popping, and blocking on a full or empty ring never allocate (`C2`). The ring is a fixed slot array with atomic producer and consumer cursors on separate cache lines, where a blocked side parks its thread and the other side unparks it after moving its cursor. A stage hands a sub-batch to its output ring by filling every free slot it finds and then moving the producer cursor once, and the next stage takes up to `batch_size` elements, stopping after a batch boundary (§4), and then moves the consumer cursor once, so the cursors move once per stretch of elements, not once per element.
- **Records in flight.** A record is *held* by the pipeline from the `pull` that returns it until the terminal stage has handed its egress or DLQ form to the sink (`Sink::push`), or has counted it as dropped or as a control record. Stage 0 holds at most `batch_size` records: its read buffer, from which it builds each sub-batch, is refilled only after every record of it has been handed on. Each ring holds at most `ring_capacity`, and each later stage at most the one sub-batch of up to `batch_size` elements it took from its input ring; a record a stage could not yet place in a full output ring stays in that sub-batch. The terminal stage moves each record's egress or DLQ form out of its sub-batch into its output buffers and pushes them to the sinks at the end of the same sub-batch, so they add nothing. With `S` stages, `R = ring_capacity` and `B = batch_size`, at most `(S − 1) × R + S × B` records are held at once (`NC-CORE-RT-082`, `C9`). The working copies a stage makes for operator-major execution (§3) and the output buffers are copies of records already counted, in buffers allocated once for `B` records each.
- **Ingress stage.** Stage 0 also reads the source and performs host validation (ABI LLD §5). It calls `Source::pull` with a buffer of exactly `batch_size` records, so one `pull` returns at most `batch_size` records, and calls it again only after every record of the previous `pull` has been validated and handed on (`NC-CORE-RT-084`).
- **Terminal stage.** The last stage also owns the egress sink, the DLQ sink and the committer.

**Record envelope inside rings.** Each ring element carries:
- the 128-byte original ingress record alongside the working record (or `op_scratch`);
- its `ingress_index` (u64): the absolute 0-based record index from the start of the ingress file. It starts at the savepoint's `ingress_record_offset` after a restore and at 0 on a fresh start;
- a `fate` byte: `LIVE`, `DEAD(reason, op_index)`, `DONE_EMIT` or `DONE_DROP`. A data record whose last operator returns `PASS`, or any operator returns `DROP`, ends as `DONE_DROP` and is counted in `records_dropped`; only `EMIT` at the last operator produces `DONE_EMIT`.

When a record is dead-lettered or dropped at any stage, it keeps flowing as a tombstone through the remaining stages, which skip their operators. Only the terminal stage writes egress and DLQ, in ingress order. This makes egress and DLQ ordering a single in-order stream with no re-sequencer, whatever the stage where a record left the chain.

## 3. Determinism rule for split topologies

- Each operator writes only its owned slot bytes and `op_scratch` bytes, and reads only slot bytes it owns.
- Information that one operator needs from another travels in the record's `op_scratch`, carrying the earlier operator's as-of-this-record result.
- Because the owned sets are disjoint, stage threads never write the same byte. Because reads stay within owned bytes, no operator can observe another operator's state from a later record.
- Result: every partition produces identical slot, egress and DLQ bytes.
- **Integer arithmetic.** Operators, tick handlers and the runtime's own record and state arithmetic add, subtract and multiply with wrapping two's-complement semantics at the operand's width and divide truncating toward zero, with `MIN / -1 = MIN` (Rust `wrapping_div`; plain `/` panics on that overflow) (`NC-CORE-RT-030`, `NC-CORE-RT-076`). A division by zero has no defined result: in a native operator it panics and is handled as an operator trap (`NC-E-OPERATOR-TRAP`, exit 70, ABI LLD §9), and in a tick handler as a tick-handler panic (`NC-E-INVARIANT`, exit 70, §4) (`NC-CORE-RT-077`, `NC-CORE-RT-078`).
- **Fault selection across stages.** When operators in more than one stage fault in the same run, every stage first finishes the records already handed to it that precede the earliest upstream fault, and the runtime reports the fault with the smallest ingress index. Within a stage the same rule holds across operators: when an operator faults at ingress index `i`, the stage's later operators still run over the records before `i` (operators run batch-major, so those records would otherwise go unseen in a batch that holds both), and an earlier fault among them replaces it. `op_index`, `sequence_id`, `violation`, the exit code and `records_in` are therefore identical for every partition, batch size and ring capacity. A fault without a record index (a sink or commit I/O error) ranks after every record fault; when such a fault races a record fault in another stage, the reported fault is whichever the runtime meets first. The runtime drains each ring after its sender stops and takes the minimum over the stages' faults.

**Build-time checks** (pipeline construction fails on violation):
- owned slot masks pairwise disjoint → `NC-E-OWNERSHIP-OVERLAP`;
- owned scratch masks pairwise disjoint, and operator `k` (`0 <= k < n`) owns only scratch byte `k` → `NC-E-OWNERSHIP-OVERLAP`;
- chain length `n <= 16`, since `op_scratch` has 16 bytes → `NC-E-OWNERSHIP-OVERLAP`;
- partition: every entry is at least 1 and at most `n`, and the entries sum to exactly `n`, computed without overflow (an entry too large for `usize` fails this check; it is not a usage error) → `NC-E-PARTITION`;
- ABI (`abi_version == 1`), layout and profile match → `NC-E-ABI-MISMATCH` / `NC-E-PROFILE-MISMATCH`;
- **id ranges, a usage check made before every check above:** the pipeline's `layout_id` is a catalogue data layout (`1..5`) or an application layout (`0x80..=0xFF`), and its `profile_id` a catalogue profile (`1..4`) or an application profile (`0x8000..=0xFFFF`) → otherwise `NC-E-USAGE` (64). It runs after the builder's other usage checks (a missing value, `slot_count`, `batch_size`, `ring_capacity`, `stop_at_epoch == 0`, an empty chain, a tick handler of each kind) and before the partition check.

These checks look at the chain, the partition and the configuration alone. None of them compares the chain or the partition with a savepoint, and none treats the bytes a profile reserves as slack (`ACCOUNT` bytes `40..63`, ABI LLD §8) differently from any other slot byte: an operator may own reserved bytes like any others, subject only to disjointness. This is the construction half of the slack claim; the restore half, which never requires reserved bytes to be zero and compares only `slot_count` and `profile_id`, is the state LLD's (§6).

**Operator-major batch execution within a stage:**
- Batch execution within a stage is **operator-major** over each sub-batch (`n >= 1` records):
  - `verdicts` is an **in/out** slice initialized to `PASS` (`0`) for `LIVE` records entering the stage.
  - Each operator `op` in the stage is invoked via `apply_batch` (resuming at `recs + m` if `op` stops early at `verdicts[m - 1]` with `m < n`, and always inspecting `verdicts[m - 1]` because `m == n` does not imply success).
  - Any operator at chain index `j > 0` skips any record `i` whose incoming `verdicts[i]` is not `PASS` (`0`) and leaves `verdicts[i]` unchanged, so a `DROP`ped or `REJECT`ed record never mutates later operators' state. The host checks after each call that every skipped record still carries its incoming verdict and halts with `bad_verdict` otherwise.
  - The host runs the sub-batch through all operators assigned to the stage, then emits egress/DLQ in record order (at the terminal stage, or forwards to the next stage ring in record order), and then continues with the next sub-batch.

**First-operator `REJECT` and fatal Tier-1 `OPERATOR_PROTOCOL`:**
- `NC_VERDICT_REJECT` (`3`) is valid only at `op_index == 0` and **must** be returned before any write to `slot` or `op_scratch`. The host performs no slot or scratch restore on `REJECT` and routes the record to the DLQ (`dlq_op_index = 0`, `dlq_reason = NC_DLQ_OPERATOR_REJECT = 11`).
- For Tier-1 (in-process `native` or `c-ffi`) operators, any protocol violation — returning `EMIT` when `k != op_count - 1`, returning `REJECT` when `k != 0`, returning a verdict outside `0..3`, or failing `--verify-ownership` — is **fatal**: the runtime halts immediately with exit code `70`, `stop = "error"`, and `code = "NC-E-OPERATOR-PROTOCOL"`, reporting the operator index (`op_index`), `sequence_id`, and `violation` kind on `stderr`, with no DLQ record written, no slot restore, and no savepoint commit. (`OPERATOR_TRAP` `12` and `OPERATOR_PROTOCOL` `13` stay in the DLQ reason code space, reserved for the Tier-2 Wasm sandbox.)
- A panic, trap or exception inside a Tier-1 operator is handled the same way, with `code = "NC-E-OPERATOR-TRAP"`.
- Consequently, host-validation failures and first-operator `REJECT` never change any slot state, and any Tier-1 protocol violation or operator panic halts the run.
- The DLQ record written for any dead-lettered record is the byte-exact original ingress record plus the host-written bytes `45..47` (`dlq_op_index`, `dlq_reason`; ABI LLD §6). There is no scratch zeroing: `REJECT` precedes any operator write, so no operator-time write exists at DLQ time.

**Runtime ownership debug assertion (`--verify-ownership`, on in conformance runs and off in benchmarks):**
- `--verify-ownership` is a debug assertion; any violation is fatal and halts the runtime with exit code `70` (`code = "NC-E-OPERATOR-PROTOCOL"`, `stop = "error"`, reporting `op_index`, `sequence_id`, and `violation` kind on `stderr`).
- **Single-stage partitions (`S == 1`):** before and after each operator call `op[k]`, the host compares all 64 slot bytes outside `op[k].owned_slot_bytes` (`~op[k].owned_slot_bytes`) and all 128 record bytes outside `op[k].owned_scratch_bytes`.
- **Multi-stage partitions (`S >= 2`):** before and after each operator call `op[k]`, the host compares the slot bytes owned by **no** operator in the chain plus the slot bytes owned by the **other operators in the same stage** (safe, because operators within a stage run sequentially), together with all 128 record bytes outside `op[k].owned_scratch_bytes`. Bytes owned by operators in other stages are not checked, because those stages may write them concurrently. Detection in multi-stage partitions is therefore weaker by design; hunt ownership violations with partition `3`.
- **Batch size:** while `--verify-ownership` is on, the host invokes every operator with `n = 1`, so every comparison brackets exactly one record.
- **On a `REJECT` verdict (`k == 0`):** the host additionally verifies that `op[0]` wrote nothing (neither its own `owned_slot_bytes` / `owned_scratch_bytes` nor any unowned bytes).
- Enabling vs. omitting `--verify-ownership` on any conforming operator chain produces byte-identical `egress`, `dlq`, and `savepoint export` files across all partitions.

## 4. Barriers, ticks, end of input

- **CHECKPOINT (`0xFF`):**
  1. Stage 0 validates it, reads the source's sidecar cursor once (`Source::sidecar_offset`, §5), forwards the barrier with that value, then pulls nothing more until the committer signals completion.
  2. Each later stage, on receiving it, forwards it and waits for the same signal.
  3. When the terminal stage receives it, every earlier record is fully processed and every stage is idle. The committer then:
     - pushes and syncs egress, then DLQ;
     - merges dirty bitmaps;
     - commits (state LLD §5) with `ingress_record_offset = ingress_index + 1`, `barrier_timestamp_ns = rec.timestamp_ns` and `slab_write_offset` = the sidecar cursor the barrier carries;
     - signals completion.
  4. If `stop_at_epoch` is set and the committed epoch is `>= stop_at_epoch`, every stage exits and the process returns success (`"stop": "stop_at_epoch"`, exit code 0, `last_epoch` the committed epoch). Records after the barrier may already sit in a read-ahead buffer, but they are neither processed nor counted.
- **`--stop-at-epoch E` edge cases:**
  - If `E == 0` or `E <= restored_epoch` at startup, the runtime fails immediately with `NC-E-USAGE` (exit code 64).
  - The run stops at the first committed epoch `>= E`, not only at an epoch equal to `E`: when the stream's barriers skip `E`, the first later epoch to commit ends the run, and the stop line reports that epoch as `last_epoch`.
  - If input ends (`end_of_input` or `end_of_stream`) before an epoch `>= E` commits, the runtime exits normally with code 0 and `"stop": "end_of_input"` or `"end_of_stream"`.
- **Barrier drain and topology independence.** When the terminal stage receives a CHECKPOINT, no record is in flight in any stage: every record before the barrier has passed every operator of the chain and every ring is empty, and no record after it has been handed to any operator. The committed state is therefore exactly the state that a one-stage pipeline holds after the same records, whatever the partition, batch size or ring capacity that produced it, and a savepoint carries no trace of stage boundaries: its header names the ingress, egress, DLQ and sidecar cursors, the slot count and the profile, never the chain or the partition. A pipeline may restart from it with any partition of the same chain, and its final egress, DLQ and export then equal those of an uninterrupted run under the committing configuration, because §3's determinism rule makes the records after the barrier produce the same bytes under every partition, batch size and ring capacity (`NC-CORE-RT-070`). It may equally restart with any chain of the same profile and slot count, because restore compares only `slot_count` and `profile_id` (state LLD §6 step 6) and construction compares nothing with a savepoint (§3). A chain that adds an operator owning bytes no operator of the committing chain owned restores the savepoint and finds in those bytes whatever the savepoint holds there, zero when nothing wrote them; this is how an operator claims a profile's reserved slack bytes (state LLD §6; `NC-CORE-RT-070`, `NC-CORE-RT-071`).
- **Hard batch boundary.** A CHECKPOINT always ends the current batch, including under the `[D]` radix-batch and P-core-sharding flags (§5). No record after a barrier is processed before the barrier commits. With a tick handler registered, a TICK is a hard batch boundary in the same way: no record after it is processed before the handler returns.
- **TICK (`0xFC`):** A TICK is valid when it passes host validation as a control record (ABI LLD §4–5: zero envelope fields and payload, CRC when present); its `sequence_id` is the tick id and its `timestamp_ns` is free. An invalid TICK is dead-lettered like any record and never reaches a tick handler. A valid TICK occupies its `ingress_index` and is counted in `records_in` and `records_control`, so a later CHECKPOINT's `ingress_record_offset` covers it.
  - **Without a tick handler** (the default, and the CLI): forwarded through the stage rings without calling operators.
  - **With a tick handler** (`PipelineBuilder::tick_handler` or `PipelineBuilder::marking_tick_handler`; *Two kinds of handler* below), whose `on_tick` receives the TICK's `sequence_id` and `timestamp_ns` and access to the state table, the TICK is a drain point handled like a CHECKPOINT without a commit:
    1. Stage 0 ends the current batch at the TICK, forwards it, and pulls nothing more until the terminal stage signals that the handler has returned.
    2. Each later stage processes every record ahead of the TICK, then forwards it.
    3. When the terminal stage receives it, every earlier record has passed every operator and every stage is idle. The terminal stage buffers the earlier records' egress and DLQ forms in order, calls the handler once on its own thread, sees to it that every page the handler wrote is marked dirty (*Two kinds of handler*), and signals stage 0 to resume.
  - **Two kinds of handler.** No record dispatch names the slots a handler writes, so the operators' marking (state LLD §3) does not cover them. A pipeline has at most one tick handler, of one of two kinds, and the kind decides which pages are marked. The builder keeps the handler of the last call of the same method, and `build` refuses a builder that was given a handler of each kind (`NC-E-USAGE`): dropping one of the two in silence would be hard to notice. Everything else this document says of tick handlers holds for both.
    - **A `TickHandler`** receives the `&StateTable` and may write any slot through it unseen. After every call the runtime calls `StateTable::mark_all_dirty()` (state LLD §3), also when the handler wrote nothing, so the next commit to each savepoint file writes and hashes every slot page. It suits a handler that rewrites most of the table.
    - **A `MarkingTickHandler`** receives a `MarkingTable`, a view of the same table that marks what it hands out for writing. `slot(domain_id)` marks the slot's page and returns a `SlotRef` that owns every byte; `write_slot(domain_id, bytes)` marks the page and writes the slot; `load(slots)` marks every page and replaces the table. `read_slot(domain_id)` returns a copy of the slot and marks nothing. The runtime marks nothing further after the call, so the next commit to each file writes the pages the handler took for writing and those its records dirtied. A page counts as written when its slot is taken for writing, whether or not a byte then changes; a handler that may leave a slot alone reads it with `read_slot` first. It suits a handler that writes a small part of a large table.
    - **Where the marks go.** Into the private dirty bitmap of the terminal stage, on whose thread the handler runs. They reach `DA` and `DB` at the next barrier like the stage's own marks (state LLD §3), so both savepoint files receive the pages, and marks from several TICKs between two barriers add up. The view is not `Sync`: slots are taken on that one thread, and a handler that spreads its work takes them first and hands the `SlotRef`s to its scoped threads.
    - **No unmarked write.** Neither the view nor a `SlotRef` or `AccountRef` taken from it gives access to the `StateTable` behind it, so in safe Rust a marking handler has no way to change a page without marking it: the attempt does not compile. With `unsafe` code the handler answers for the rule itself: a pointer from `SlotRef::as_ptr` is good for that slot and until `on_tick` returns. An operator that writes another slot than its record's through `apply_batch(&StateTable)` breaks its purity contract (ABI LLD §9), and no bitmap sees that write. The whole-table mark after a `TickHandler` happens to carry it into the savepoint; after a `MarkingTickHandler` nothing does.
  - **Determinism.** The handler sees exactly the state left by the records before the TICK and runs while no operator runs, so its reads and writes are identical for every partition, batch size and ring capacity. Its inputs (the TICK's fields and the state table) are the same after a restore, so a restored run repeats an uninterrupted one. A restored run derives the last tick's id and timestamp from the ingress records it replays and from the barrier record at `ingress_record_offset − 1`; the savepoint header carries no tick fields (its reserved bytes `112..123` stay zero), so a handler that needs continuity across a restore keeps it in slot bytes. Operators never see ticks (`OpCtx` carries no tick fields; ABI LLD §9). The handler follows the operator purity contract (ABI LLD §9: no allocation, blocking, I/O, clocks, floating point or mutable state outside the state table) with these exceptions: it may read and write any slot byte (ownership masks and `--verify-ownership` do not apply to it); it may keep derived scratch memory, such as a spatial grid or an index of occupied slots, provided that memory is a function of the table's bytes at the start of the call: rebuilt from the table on every call, or maintained incrementally so that it equals such a rebuild at the start of every call (and actually rebuilt at the handler's first call and after any `load`), where a hint from the source naming slots to re-read is permitted because it changes only how fast the index catches up, never what it holds. The equality is owed for the tables a run of the handler's own pipeline produces, by its records, its restores and the handler's earlier calls; a table that reaches the handler in any other way is outside the rule, and a handler that must accept one rebuilds at every call; it may copy the table for observation (snapshots for a viewer), and write such an observation, or a picture derived from it, to a file when the exhibit accepts the stall (an output that reads the table and changes no byte of it, so it affects timing only); and it may replace the whole table inside `on_tick` with `StateTable::load` or `MarkingTable::load`, which is safe because no operator runs during the call and every page is marked. The determinism condition is exact: the handler's writes to the table are a function of the TICK's `sequence_id` and `timestamp_ns`, the table's bytes at the call, and the bytes of any snapshot the handler itself took of the table in an earlier call and loads back (`NC-CORE-RT-083`). Scratch memory carried from one call to the next that is not such a function of the table, a clock, or any other input would make a restored run diverge from an uninterrupted one.
  - **Output.** The handler changes only state. Emitting `AudioEventRecord`s or output records from a TICK belongs to the deferred Operator ABI v2 (`NC-CORE-ABI-057`).
  - **Panic.** A panic inside the handler is a panic outside an operator call: exit 70 with `NC-E-INVARIANT`, no DLQ record, no commit, and the counters up to and including the TICK.
- **END_OF_STREAM (`0xFE`) or end of input:** drain, push and sync egress and DLQ, stop. No commit. Bytes after a valid `END_OF_STREAM` are never read (`"stop": "end_of_stream"` vs. `"end_of_input"` at clean EOF).
- **Trailing partial record** (EOF reached before `END_OF_STREAM` with `1..127` trailing bytes): process every complete record before the partial tail, including committing any CHECKPOINT among them, then drain, sync, and fail with `NC-E-INPUT-TRUNCATED` (exit 65, `"stop": "error"`) with no further commit. A short read holds the batch's complete records for processing, so the outcome is the same for every batch size.

## 5. Sources and sinks

- **File source:**
  - reads whole records into 64-byte-aligned batch buffers of `batch_size` records;
  - `seek(i)` positions at byte `i × 128`;
  - a short read before `END_OF_STREAM` that leaves a partial record (`1..127` bytes) at end of file is the truncation error above, never a silently shortened batch.
- **File sink** (egress and DLQ):
  - appends whole records; after each append it starts the writeback of the appended range (Linux `sync_file_range` with `SYNC_FILE_RANGE_WRITE`, which neither waits nor makes anything durable), so a barrier's `fdatasync` finds little left to write;
  - `sync()` issues `fdatasync` and returns the durable record count;
  - `truncate(n)` sets the length to `n × 128`;
  - the CLI opens it lazily: the parent directory is checked at startup, and the file itself is created by the restore that truncates it to the committed offset (0 on a fresh start), never earlier (§7).
- **Sidecar cursor of a source.** A source may own a sidecar: an append-only file it writes while it produces records, such as the coat-check slab `slab.bin` of an `NC-INGRESS` adapter, whose blobs the records reference by offset. The sidecar is part of the source's output and must be cut back to its committed length at a restore together with the egress and DLQ sinks, so the `Source` trait carries one cursor for it through two defaulted methods (§6.1; `NC-CORE-RT-064`–`069`):
  - `sidecar_offset(&self) -> u64` returns the sidecar's byte length covering every record the source has returned so far. Stage 0 calls it exactly once per valid CHECKPOINT, after validating the barrier and before any further `pull`, and the barrier carries the value to the committer, which writes it into the header field `slab_write_offset` (bytes `104..111`, state LLD §4) of the image it commits. Because stage 0 pulls again only after the commit, the value covers exactly the records up to and including the barrier provided the source's last returned record is that CHECKPOINT; a source that overrides `sidecar_offset` therefore returns no record after a CHECKPOINT within the same `pull` (`NC-CORE-RT-074`), an obligation of the source that the runtime relies on. The default returns `0`.
  - `restore_sidecar(&mut self, committed: u64) -> Result<(), NcError>` truncates the sidecar to `committed` bytes. Restore calls it exactly once, as state LLD §6 step 10, after the egress and DLQ sinks are truncated (step 9) and before stage 0 pulls the first record to process, with the selected image's `slab_write_offset`, or with `0` on a fresh start (step 2). After a savepoint is selected the order is fixed: the ingress check (step 8), the sink truncation (step 9), `restore_sidecar` (step 10), and only then the `--stop-at-epoch E <= restored epoch` usage check (§7; `NC-CORE-RT-075`). An error it returns stops the run with that error before any record is processed and before any commit. The default does nothing and returns `Ok(())`.
  - A source without a sidecar (`FileSource`, and every source that keeps the defaults) commits `slab_write_offset = 0` and ignores the value at restore.
- **`[D]` hardware-performance flags** (design-only: the deferred performance pass of `fraud-velocity-design.md` §2, as `nc-rust run` flags, each behavior-preserving, `NC-CORE-RT-050`): `O_DIRECT` ingress, `io_uring` with registered buffers, non-temporal sink copies.

### 5.1 Phase timers

`nc_core::phases` measures where a run spends its time, for the benchmark harness (`fraud-velocity-design.md` §1.1). The timers are off until `phases::enable()` is called; while off, a timed block costs one relaxed atomic load, so a run without them does the same work. While on, each stage adds the monotonic duration of its timed blocks to one process-wide counter per phase, in this order:

| Phase | Time of |
|---|---|
| `read` | stage 0's source reads |
| `validate` | host validation and building the ring envelopes |
| `operators` | operator-major sub-batch execution, with the copies into and out of the batch buffers |
| `ring_send` | handing a sub-batch to the next stage's ring, including waits on a full ring |
| `ring_recv` | taking a sub-batch from the input ring, including waits on an empty ring |
| `ack_wait` | stage 0 waiting for the terminal stage to finish a commit or a tick |
| `terminal` | the terminal stage's per-record work: egress and DLQ forms, counters |
| `sink_write` | appending egress and DLQ records |
| `sink_sync` | `fdatasync` of egress and DLQ before a commit and at the end of input |
| `commit_merge` | merging the dirty bitmaps at a barrier |
| `commit_hash` | Merkle leaf and root hashing |
| `commit_write` | a commit's page writes and truncations |
| `commit_sync` | a commit's `fdatasync` calls, and a creation commit's rename and directory `fsync` |
| `restore` | at start-up, the restore protocol of state LLD §6 steps 1 through 10 inclusive (stale `.tmp` removal, image validation, selection, config compare, load, ingress check, sink truncation, `restore_sidecar`), or that procedure's fresh-start branch when no image exists |

The counters sum over threads: in a multi-stage partition the stages run at once, so their phases overlap in time, while in partition `3` one thread runs every phase and they add up to the run less its start-up. `nc-rust run` turns the timers on when the environment variable `NC_PHASE_TIMERS` is set to a non-empty value and then writes one line `{"phases_ns":{"read":N,…,"commit_sync":N,"restore":N}}` to stderr immediately before the JSON stop line (§7) whenever its restore succeeded (a fresh start included), whatever the exit code. A run that ends before or during restore (exit 64, 66 or 74 before restore, exit 78, or exit 65 or 70 from restore) writes no such line (`NC-CORE-RT-062`, `NC-CORE-RT-079`). The timers change no output byte and no counter of `RunReport`.

## 6. Public API

### 6.1 Rust API (`nc_abi`: `no_std` + `bytemuck`; `nc_core`: std, with the `fs` feature holding everything that needs a file system or threads, see state LLD §4; both re-exported by the `nanocrick` crate, §6.2)

```rust
// nc_abi
#[repr(C, align(64))] #[derive(Clone, Copy, Pod, Zeroable, PartialEq, Eq, Debug)]
pub struct WireRecord { pub sequence_id: u64, pub timestamp_ns: u64, pub domain_id: u32,
    pub category_code: u16, pub status_flag: u8, pub layout_id: u8, pub primary_value: i64,
    pub secondary_value: u64, pub record_crc32: u32, pub record_flags: u8, pub dlq_op_index: u8,
    pub dlq_reason: u16, pub op_scratch: [u8; 16], pub payload: [u8; 64] }
#[repr(C, align(64))] #[derive(Clone, Copy, Pod, Zeroable)] pub struct StateSlot { pub bytes: [u8; 64] }
#[repr(C)] #[derive(Clone, Copy, Pod, Zeroable)] pub struct AccountState { /* NCSTATE profile 1 */ }
#[repr(C, align(64))] #[derive(Clone, Copy, Pod, Zeroable)] pub struct SavepointHeader { /* NCSVPT */ }
pub mod status  { pub const NORMAL: u8 = 0x01; pub const ALERT: u8 = 0x02; pub const POISON: u8 = 0xEE;
                  pub const TICK: u8 = 0xFC; pub const END_OF_STREAM: u8 = 0xFE; pub const CHECKPOINT: u8 = 0xFF; /* … */ }
pub mod layout  { pub const CONTROL: u8 = 0; pub const FRAUD_AUTH: u8 = 1; /* … CLEARING_SETTLE = 5 */
                  pub const APP_FIRST: u8 = 0x80; pub const APP_LAST: u8 = 0xFF; pub const fn is_application(id: u8) -> bool; }
pub mod profile { /* ACCOUNT = 1, ENTITY = 2, ACCOUNT_WINDOWED = 3, TUBULIN_DIMER = 4: u16 */
                  pub const APP_FIRST: u16 = 0x8000; pub const APP_LAST: u16 = 0xFFFF; pub const fn is_application(id: u16) -> bool; }
pub mod dlq     { /* reason codes, POISON_MARKED = 1 … OPERATOR_PROTOCOL = 13 */ }
pub const NC_DLQ_OP_HOST: u8 = 0xFF;

// nc_core
pub type Verdict = u8;  // PASS = 0, EMIT = 1, DROP = 2, REJECT = 3; any other value is a protocol violation
pub const PASS: Verdict = 0; pub const EMIT: Verdict = 1; pub const DROP: Verdict = 2; pub const REJECT: Verdict = 3;
pub struct Algebra { pub associative: bool, pub commutative: bool, pub sticky_only: bool }
pub struct OpInfo { pub name: &'static str, pub abi_version: u32, pub layout_id: u8, pub profile_id: u16,
                    pub owned_slot_bytes: u64, pub owned_scratch_bytes: u32, pub algebra: Algebra }
#[repr(C)] #[derive(Clone, Copy, Pod, Zeroable)]
pub struct OpCtx { pub epoch_id: u64, pub op_index: u32, pub op_count: u32, pub abi_version: u32, pub _reserved: u32 }

pub trait Operator: Send + 'static {
    fn info(&self) -> OpInfo;
    fn apply(&mut self, ctx: &OpCtx, rec: &mut WireRecord, slot: SlotRef<'_>) -> Verdict;
    fn apply_batch(&mut self, ctx: &OpCtx, recs: &mut [WireRecord], state: &StateTable,
                   verdicts: &mut [Verdict]) -> usize { /* default: in-order loop over recs (n >= 1), skipping verdicts[i] != Pass when op_index > 0, stopping at first REJECT/protocol failure and returning m (1..=n) including the failing record */ }
}
pub struct StateTable;                 // shared across stage threads; Sync
impl StateTable { pub fn new(slot_count: u64) -> StateTable;
                  pub fn slot(&self, domain_id: u32) -> SlotRef<'_>;        // owned mask = all bytes (tick handlers, tests)
                  pub fn slot_count(&self) -> u64; pub fn as_bytes(&self) -> &[u8];
                  pub fn read_slot(&self, domain_id: u32) -> [u8; 64]; pub fn write_slot(&self, domain_id: u32, bytes: &[u8; 64]);
                  pub fn slots_mut(&mut self) -> &mut [StateSlot]; pub fn load(&self, slots: &[u8]);
                  pub fn mark_all_dirty(&self); }
pub trait TickHandler: Send + 'static {  // also implemented for FnMut(u64, u64, &StateTable) + Send + 'static
    fn on_tick(&mut self, tick_id: u64, timestamp_ns: u64, state: &StateTable);
}
pub trait MarkingTickHandler: Send + 'static {  // also implemented for FnMut(u64, u64, &MarkingTable<'_>) + Send + 'static
    fn on_tick(&mut self, tick_id: u64, timestamp_ns: u64, table: &MarkingTable<'_>);
}
pub struct MarkingTable<'a>;           // the table as a marking handler sees it (§4); not Sync
impl<'a> MarkingTable<'a> { pub fn new(table: &'a StateTable, pages: &'a mut DirtyBitmap) -> MarkingTable<'a>;  // marks go to `pages`
                            pub fn slot_count(&self) -> u64; pub fn read_slot(&self, domain_id: u32) -> [u8; 64];     // mark nothing
                            pub fn slot(&self, domain_id: u32) -> SlotRef<'_>;                                        // marks the slot's page
                            pub fn write_slot(&self, domain_id: u32, bytes: &[u8; 64]);                               // marks the slot's page
                            pub fn load(&self, slots: &[u8]); }                                                       // marks every page
pub struct SlotRef<'a>;                // Copy; field-granular raw access, never &mut StateSlot
impl<'a> SlotRef<'a> { pub fn account(self) -> AccountRef<'a>; pub fn as_ptr(self) -> *mut StateSlot;
                       pub fn with_owned(self, owned: u64) -> SlotRef<'a>; pub fn owned(self) -> u64;
                       pub fn get_u8(self, offset: usize) -> u8;  pub fn set_u8(self, offset: usize, v: u8);
                       /* … get_/set_ i8, u16, i16, u32, i32, u64, i64: little-endian at any slot offset */
                       pub fn load<T: Pod>(self) -> T;            // size_of::<T>() == 64
                       pub fn store<T: Pod>(self, view: &T);
                       pub fn update<T: Pod, R>(self, f: impl FnOnce(&mut T) -> R) -> R; }
pub struct AccountRef<'a>;             // getters + setters per field; set_risk_flag(rule, v)

pub trait Source: Send { fn pull(&mut self, buf: &mut [WireRecord]) -> Result<usize, NcError>;
                         fn seek(&mut self, record_index: u64) -> Result<(), NcError>;
                         fn len_records(&self) -> Option<u64>;
                         fn sidecar_offset(&self) -> u64 { 0 }                                       // §5
                         fn restore_sidecar(&mut self, committed: u64) -> Result<(), NcError> { Ok(()) } }
pub trait Sink: Send   { fn push(&mut self, recs: &[WireRecord]) -> Result<(), NcError>;
                         fn sync(&mut self) -> Result<u64, NcError>;
                         fn truncate(&mut self, record_count: u64) -> Result<(), NcError>;
                         fn len_records(&self) -> Result<u64, NcError>; }

impl Pipeline { pub fn builder() -> PipelineBuilder; pub fn run(self) -> Result<RunReport, NcError>; }
impl PipelineBuilder {
    pub fn source(self, s: impl Source + 'static) -> Self;  pub fn sink(self, s: impl Sink + 'static) -> Self;
    pub fn dlq(self, s: impl Sink + 'static) -> Self;       pub fn savepoint(self, base: impl AsRef<Path>) -> Self;
    pub fn storage(self, s: impl Storage + Send + 'static) -> Self;   // default FsStorage
    pub fn operators(self, ops: Vec<Box<dyn Operator>>) -> Self; pub fn partition(self, sizes: &[usize]) -> Self;
    pub fn profile(self, profile_id: u16) -> Self;  pub fn layout(self, layout_id: u8) -> Self;  pub fn slot_count(self, n: u64) -> Self;
    pub fn batch_size(self, n: usize) -> Self; pub fn ring_capacity(self, n: usize) -> Self;
    pub fn stop_at_epoch(self, epoch: u64) -> Self; pub fn verify_ownership(self, v: bool) -> Self;
    pub fn tick_handler(self, h: impl TickHandler) -> Self; pub fn marking_tick_handler(self, h: impl MarkingTickHandler) -> Self;
    pub fn build(self) -> Result<Pipeline, NcError>;
}
pub struct RunReport { pub records_in: u64, pub records_out: u64, pub records_dlq: u64,
                       pub records_dropped: u64, pub records_control: u64,
                       pub epochs_committed: u64, pub last_epoch: u64, pub stop: StopReason }
pub enum StopReason { EndOfInput, EndOfStream, StopAtEpoch(u64), Error }
pub mod savepoint { pub fn verify(file: &Path) -> Result<SavepointHeader, NcError>;
                    pub fn inspect(file: &Path) -> Result<String, NcError>;          // the JSON line of §7
                    pub fn export(base: &Path, out: &Path) -> Result<SavepointHeader, NcError>;
                    pub fn validate_bytes(file: &[u8]) -> Result<SavepointHeader, Invalid>;
                    pub fn image(state: &StateTable, profile_id: u16, h: &CommitHeader) -> Vec<u8>;
                    pub struct Store; // open(base, &Expect, &StateTable) -> (Store, Option<Restored>), merge_barrier, commit
                    pub fn merkle_leaf(chunk: &[u8]) -> [u8; 32]; pub fn merkle_leaves(slots: &[u8]) -> Vec<[u8; 32]>;
                    pub fn merkle_root(slots: &[u8]) -> [u8; 32];
                    pub trait Storage { /* open/create, set_len, write_at, read_at, sync_data, rename, sync_dir, remove, len */ }
                    pub struct FsStorage; /* Storage over std::fs */ }
```

`nc_core::savepoint::Storage` and `FsStorage` are public items (state LLD §5, §9): the A/B `Store` performs every file operation through a `Storage`, `nanocrick-ingress` uses them for its sidecar files, and `nanocrick-dst` implements the trait with fault-injecting in-memory files. `PipelineBuilder::storage` selects the `Storage` the pipeline's `Store` uses for the run; without it the `Store` uses `FsStorage`. With a custom storage every savepoint file operation of the run, restore and commits alike, goes through it and none through `std::fs` (`NC-CORE-RT-080`, `NC-CORE-RT-081`); the source, the sinks and their files are not affected.

`SlotRef` exists because stage threads share the slot table. Writes go through raw-pointer field setters (`addr_of_mut!(...).write`), never through `&mut StateSlot`; two `&mut` references to the same slot from two threads would be undefined behavior even when the threads write disjoint fields. The runtime hands each operator a `SlotRef` carrying that operator's `owned_slot_bytes` mask (`with_owned`); debug builds assert each setter's bytes lie in it. `StateTable::slot` yields a ref owning every byte, for tick handlers and tests; `as_ptr` is unchecked and C operators are checked by `--verify-ownership` instead.

`MarkingTable::new` is public so that a marking handler can be called outside a pipeline, in its own tests or by a program that keeps its own table; the caller supplies the bitmap and finds the marked pages in it. It panics when the bitmap was not made for the table's page count.

**Field access for any profile.** `AccountRef` serves profile 1; every other profile, application profiles included, uses the accessors on `SlotRef` itself:
- `get_*` / `set_*` read and write one little-endian integer (`u8`, `i8`, `u16`, `i16`, `u32`, `i32`, `u64`, `i64`) at a slot byte offset, of any alignment, through raw pointers into the table. A field whose end (`offset + width`, computed without overflow) lies past slot byte 63 panics in every build, since it would reach the next slot. Debug builds also panic when a byte read or written lies outside the ref's owned mask, which is the ABI's read rule (ABI LLD §9) and write rule together. Release builds check neither: `--verify-ownership` catches writes outside the mask, and nothing catches a read outside it, so the read rule is checked in debug builds only.
- `load::<T>()` copies the slot into a value of any `bytemuck::Pod` type of exactly 64 bytes (checked at compile time; the copy is unaligned, so `T` may have any alignment), taking the owned bytes from the slot and setting every other byte to zero, so it never reads a byte another stage may be writing. With an empty mask it returns all zeros; with a full mask it reads all 64 bytes, which only a ref that owns the whole slot does (a tick handler's or a test's, from `StateTable::slot`). `store(&view)` writes exactly the owned bytes of `view` back; the others are not written, and debug builds panic when one of them is non-zero in `view`, so a change to a field the operator does not own is caught instead of dropped. `update(f)` is `load`, `f(&mut view)`, `store`. The user's struct is a copy on the stage's stack; no reference into the shared table is ever created.

### 6.2 Packaging

The Rust crates of the root Cargo workspace are the released form of the library (HLD, Distribution).

| Package | Library name | Directory | Published | Contents |
|---|---|---|---|---|
| `nanocrick` | `nanocrick` | `crates/nanocrick/` | yes | The facade a program depends on |
| `nanocrick-abi` | `nc_abi` | `crates/nanocrick-abi/` | yes | The ABI binding of §6.1, with the copybooks and `nanocrick_abi.h` |
| `nanocrick-core` | `nc_core` | `crates/nanocrick-core/` | yes | Validation, state, savepoints, pipeline |
| `nanocrick-datagen` | `nc_datagen` | `crates/nanocrick-datagen/` | yes | The fixture generator (conformance LLD §4) and its binary `nc-datagen` |
| `nanocrick-ingress` | `nc_ingress` | `crates/nanocrick-ingress/` | yes, from its first release | The ingress adapters and coat check (`NC-INGRESS`) and the binary `nc-ingest` |
| `nanocrick-dst` | `nc_dst` | `crates/nanocrick-dst/` | yes, from its first release | The deterministic simulation harness (`NC-DST-SIM`) |
| `nc-cli` | `nc_cli` | `crates/nanocrick-cli/` | no | The `nc-rust` binary of §7 and the reference operators it runs |

- **Names.** Published packages carry the `nanocrick-` prefix; each keeps its library name, so code names the crates `nc_abi`, `nc_core`, `nc_datagen`, `nc_ingress` and `nc_dst` whatever the package is called, and a dependent that keeps the dependency key `nc-abi` writes `nc-abi = { package = "nanocrick-abi", … }`. Repository-internal packages (`nc-cli`, `nc-layout`, `nc-conformance`, `nc-gym-fraud`, `nc-ants`) keep their `nc-` names and set `publish = false`. The design documents name a crate by its library name (`nc_abi`, `nc_core`) or its package name, as the sentence needs.
- **The facade.** `nanocrick` re-exports `nc_abi` as `nanocrick::abi`; the `nc_core` modules `error`, `forms`, `savepoint`, `state` and `validate`, and with its `fs` feature `pipeline`, `restore` and `cadence`, under the same names; the types a pipeline program uses (`WireRecord`, `StateSlot`, `SavepointHeader`, `OpCtx`, `StateTable`, `DirtyBitmap`, `NcError`, and with `fs` the `Pipeline`, `PipelineBuilder`, `Operator`, `OpInfo`, `Algebra`, `SlotRef`, `AccountRef`, `TickHandler`, `MarkingTickHandler`, `MarkingTable`, `Source`, `Sink`, `FileSource`, `FileSink`, `RunReport`, `StopReason`, `Verdict` and the four verdict constants) at its root; and the subset a program usually imports in `nanocrick::prelude`. Its `fs` feature (default) enables `nc_core`'s `fs`; with `default-features = false` it builds for `wasm32-unknown-unknown` with the in-memory subset of state LLD §4. It re-exports neither `nanocrick-datagen` nor `nc-cli`.
- **Package contents.** Each published package carries its library sources, its README and the two license files (`MIT OR Apache-2.0`), and the facade also its `examples/`. The tests stay in the repository, because they read the copybooks, the C header, the fixtures or sibling crates. A published package therefore builds from its own files alone: `cargo publish --workspace --dry-run` at the repository root builds every published package from its package contents against the others, in dependency order (`AGENTS.md`, Parallel Agent Sessions, gives the command).
- **`nc-cli` is not published.** Its build script compiles `conformance/operators/fraud_ops.c` and `tally_ops.c` against `crates/nanocrick-abi/include/nanocrick_abi.h`, all outside its package; it is installed from the repository (`cargo install --git <repository> nc-cli`).
- **Versions.** Every package carries the same version, and a release is the git tag `v<version>` of the commit published.

## 7. CLI contract (`nc-rust`)

```
nc-rust run   --in PATH --out PATH --dlq PATH --savepoint BASE
              --profile account|entity|account_windowed (or 1|2|3, or 32768..65535)
              --layout fraud_auth|lob_order|ecs_command|clearing_auth|clearing_settle (or 1..5, or 128..255)
              --slots N                        (1 <= N <= 2^32, else NC-E-USAGE exit 64)
              --operators fraud.spend,fraud.velocity,fraud.geo | tally.count,tally.limit
              --partition 3 | 2,1 | 1,1,1      (alias: --topology-stages 1|2|3 → 3 | 2,1 | 1,1,1, for three-operator
                                                chains; the two-operator tally chain takes 2 | 1,1)
              [--operator-impl native|c-ffi]   (default native; c-ffi dispatches to the statically
                                                linked Tier-1 C reference operators, nc_op_<name>_*)
              [--batch 4096] [--ring 1024]     (1 <= batch <= 2^20; ring a power of two <= 2^20)
              [--stop-at-epoch E] [--verify-ownership]
nc-rust savepoint verify FILE
nc-rust savepoint export BASE --out FILE
nc-rust savepoint inspect FILE                 # header as JSON
```

`--operator-impl c-ffi` exists because `nc-cli`'s build script compiles `conformance/operators/fraud_ops.c` and `tally_ops.c` with a C11 compiler and links them statically, so building `nc-rust` needs a C compiler on the build host (found by the `cc` crate's rules); `nanocrick-abi` and `nanocrick-core` build without one.

`nc-rust` accepts an application layout or profile as its decimal id: `--layout` takes the catalogue names, `1..5` or `128..255`, and `--profile` the catalogue names, `1|2|3` or `32768..65535`; any other value is a usage error (64) like an unknown name. The only application operators it can run are the conformance application chain `tally.count`, `tally.limit` (conformance LLD §3.4), natively or through `--operator-impl c-ffi`.

`savepoint inspect FILE` prints the file's 128-byte header as one JSON object whose fields are the header's fields in byte order: `magic` (hex), `layout_version`, `header_size`, `slot_size`, `profile_id`, `chunk_size`, `chunk_count`, `slot_count`, `epoch_id`, `ingress_record_offset`, `egress_record_offset`, `dlq_record_offset`, `state_root` (hex), `barrier_timestamp_ns`, `slab_write_offset` and `header_crc32`, integers in decimal. It prints the header as it is on disk: a file shorter than 128 bytes is `NC-E-SAVEPOINT-INVALID` (65), and no other check is made (`savepoint verify` validates).

On every exit, `nc-rust` writes one JSON line to stderr:
`{"code","records_in","records_out","records_dlq","records_dropped","records_control","epochs_committed","last_epoch","stop","elapsed_ns"}`
- `code`: stable string code (`"NC-OK"` on exit 0, or `"NC-E-..."` on error). On `"NC-E-OPERATOR-PROTOCOL"` or `"NC-E-OPERATOR-TRAP"` (exit 70), the JSON object additionally includes `"op_index"`, `"sequence_id"`, and `"violation"` (identifying the offending operator index, record `sequence_id`, and violation kind).
- `stop`: `"end_of_input" | "end_of_stream" | "stop_at_epoch"` on normal stops (`exit 0`), and `"error"` on any non-zero exit.
- Counters (`records_in`, `records_out`, `records_dlq`, `records_dropped`, `records_control`, `epochs_committed`) cover **this run only** (not prior runs before a restore). `records_in` counts every consumed record in this run including control records (`TICK`, `CHECKPOINT`, and `END_OF_STREAM`), and excludes the barrier record re-read during restore verification (`state-design.md` §6 step 8). `last_epoch` is the highest epoch committed in this run, or the restored epoch if `epochs_committed == 0` (`0` if neither). After a successful restore, `last_epoch` is the restored epoch on every exit with `epochs_committed == 0`, including error exits such as `--stop-at-epoch E <= restored_epoch` (64) and input mismatches (65).
- **Counters on an error exit.** `records_in` and the fault fields are deterministic (§3). `records_out`, `records_dlq`, `records_dropped` and `records_control` are the terminal stage's values at the halt and may differ between runs. `C8` holds on every exit 0 and is not claimed on error exits.
- Elapsed time (`elapsed_ns`) appears only on stderr, never in any file. With `NC_PHASE_TIMERS` set, `nc-rust run` writes the `phases_ns` line of §5.1 just before the stop line, on the exits §5.1 names.
- `savepoint verify` and `savepoint inspect` write their result as one line on stdout. A write to stdout that fails (a full device, or a pipe with no reader) is an I/O error: `NC-E-IO`, exit 74, reported with the JSON line like any other error. A closed stdout is not an error: the Rust runtime reopens a closed standard descriptor on `/dev/null` at startup, so it cannot be observed. Rust programs ignore `SIGPIPE`, so a broken pipe surfaces as a write error.

**Error precedence.** Checks run in this order and the first failure decides the exit code: (1) CLI parse and usage → 64 (including any argument that is not valid UTF-8 and a `--partition` entry that is not a decimal integer); (2) input file missing → 66, and an `--in` path that exists but is a directory or cannot be opened for reading → 74 `NC-E-IO`, before any sink file is created; (2a) egress or DLQ parent directory missing → 74 (a sink path's parent is the path with trailing separators removed and its last component dropped, an empty result being the current directory, so a sink path ending in a separator passes this step when that parent exists and fails later, with 74, when the file cannot be created); (3) build-time configuration (partition, ABI, profile, ownership) → 78; (4) restore (65, 70 or 78 per state LLD §6), then an error returned by `Source::restore_sidecar` (its own code); (5) `--stop-at-epoch E` with `E <= restored epoch` → 64, evaluated after restore. Defaults: `--batch 4096`, `--ring 1024`. Every flag is validated before any file is opened, and the egress and DLQ files are created only by the restore of step (4), which truncates them to their committed offsets (0 on a fresh start), so a run that stops at steps (1)–(3) leaves no new sink file behind. A panic outside an operator call is caught at the top level and reported as `NC-E-INVARIANT` (exit 70) with the JSON line. No input makes a correct CLI panic, so `nc-rust` built with the `fault-inject` feature (conformance LLD §6.2) panics inside its command dispatch, before the command runs, when `NC_FAULT_POINT=cli_panic`; the test of the top-level report uses that point.

| Exit | Meaning | Error codes |
|---|---|---|
| 0 | Success: end of input, END_OF_STREAM, or `--stop-at-epoch` reached | `NC-OK` |
| 64 | Usage | `NC-E-USAGE` |
| 65 | Data | `NC-E-INPUT-TRUNCATED`, `NC-E-INPUT-MISMATCH`, `NC-E-SINK-SHORT`, `NC-E-SAVEPOINT-INVALID` |
| 66 | Input missing | `NC-E-INPUT-MISSING` |
| 70 | Internal invariant broken, Tier-1 operator protocol violation, or Tier-1 operator panic/trap | `NC-E-INVARIANT`, `NC-E-OPERATOR-PROTOCOL`, `NC-E-OPERATOR-TRAP` |
| 74 | I/O, including a missing egress or DLQ parent directory | `NC-E-IO` |
| 78 | Configuration | `NC-E-SAVEPOINT-CONFIG`, `NC-E-ABI-MISMATCH`, `NC-E-PROFILE-MISMATCH`, `NC-E-OWNERSHIP-OVERLAP`, `NC-E-PARTITION` |

## 8. Characteristics

Each is testable. Throughput and latency figures are not characteristics; they live in `gym/fraud-velocity/RESULTS.md`.

| # | Characteristic | Test |
|---|---|---|
| C1 | Egress, DLQ and export bytes are identical across operator implementation (`native`, `c-ffi`) × partition × batch size {1, 7, 4096} × ring capacity {2, 1024} × `--verify-ownership` {on, off} | Conformance matrix on golden fixtures |
| C2 | Zero heap allocations per data record after warm-up (each stage's first sub-batch), CHECKPOINT commits and TICK handling excluded | Counting global allocator over 10⁶ records after warm-up = 0 |
| C3 | Bounded memory: peak RSS at 10⁷ and 10⁶ records differs by < 4 MiB. (Informative estimate, not a requirement: peak RSS ≈ `slot_count × 64 + stages × ring_capacity × 160 + batch_size × 128 × 2 + 32 MiB`.) | RSS-delta test in conformance (`NC-DST-CONF-026`) |
| C4 | Restore reads no ingress record before the cursor except the verified barrier | Instrumented source counts records read before the first processed record = 1 |
| C5 | Commit writes `4096 × |D_target pages| + 4096 × |trailer pages holding a leaf of a touched chunk| + 4096` bytes (`state-design.md` §8) | Counting sink/file wrapper |
| C6 | Crash at any point (mid-epoch or mid-commit), then restart, yields the uninterrupted run's bytes | Conformance kill-9 test at mid-epoch and mid-commit points |
| C7 | Host-validation failures and first-operator `REJECT` never change slot state, and any Tier-1 operator protocol violation halts the run (`exit 70`, `NC-E-OPERATOR-PROTOCOL`) | Fixture: identical exports with and without injected host-validation / first-operator `REJECT` records; violating-operator fixture exits 70 |
| C8 | On every exit 0, every consumed record in this run is counted once: `records_in == records_out + records_dlq + records_dropped + records_control` | Report arithmetic check on JSON output |
| C9 | At most `(S − 1) × ring_capacity + S × batch_size` records are held at once (§2, Records in flight) | Instrumented source and sinks: records returned by `pull` minus records pushed, dropped or counted as control never exceeds the bound, for every partition, `batch_size` {1, 7, 4096} and `ring_capacity` {2, 1024} |
| C10 | Every `Source::pull` stage 0 makes is given a buffer of exactly `batch_size` records, and no `pull` follows another before every record the first returned has been handed on | Instrumented source records each `pull`'s buffer length and the records consumed between calls, for `batch_size` {1, 7, 4096} |

## 9. Decisions & Alternatives

| Decision | Chosen | Rejected | Why |
|---|---|---|---|
| Topology model | Contiguous partition of one operator chain | Arbitrary DAG per topology | The chain is the semantic unit, so topology changes provably preserve output. DAG fan-out and fan-in are v2. |
| Ordering | In-order SPSC chain with tombstones; terminal stage writes all outputs | Re-sequencer keyed on `sequence_id` | `sequence_id` may have gaps or be malformed; `ingress_index` is dense by construction. |
| Operator fault handling (`C7`) | First-operator `REJECT` must return before any slot/scratch write (no host restore); Tier-1 `OPERATOR_PROTOCOL` and `--verify-ownership` violations are fatal (`exit 70`, `NC-E-OPERATOR-PROTOCOL`) | Restoring slot snapshots after a Tier-1 protocol violation | An in-process Tier-1 operator that violates the ABI or its ownership mask has a bug and cannot be trusted not to have corrupted process memory; halting with exit 70 surfaces the bug immediately without hot-loop snapshot overhead. |
| Barrier alignment | Blocking: stages pause after forwarding | Asynchronous per-stage snapshots of owned fields | Simple and obviously correct; the pause lasts ring depth plus commit time. The full drain is also what makes the committed state independent of the partition (§4): per-stage snapshots would each capture a different prefix of the stream, and a savepoint built from them would be tied to the stage boundaries that produced it. |
| Where a tick handler runs | Terminal stage, after a blocking drain like a CHECKPOINT's | Stage 0 when it reads the TICK; one handler slice per stage | Only the terminal stage knows that every earlier record has passed every operator. Stage 0 would run while later stages still apply earlier records, and per-stage slices would split one state transition across threads. |
| Tick state after a restore | Derived from the replayed ingress records and the barrier record at `ingress_record_offset − 1`; continuity a handler needs lives in slot bytes | Tick fields in the savepoint header's reserved bytes `112..123`; memory private to the handler | Header fields would change the canonical header and every export for the sake of one consumer, and the reserved bytes are verified zero on restore. Handler-private memory is lost at a restore, so a restored run would diverge from an uninterrupted one. Slot bytes are in the savepoint and compared by `savepoint export`. |
| Dirty tracking of tick-handler writes | Two kinds of handler: a `TickHandler`, after which every page is marked, and a `MarkingTickHandler`, whose table marks each page as it hands out a slot for writing | Marking the whole table after every handler; the handler naming its pages by a call; marks set inside the `SlotRef` setters while a handler runs; comparing the table with a copy at each barrier; hashing every chunk and writing those whose leaf changed | A page written and not marked is missing from the savepoint without a sign, so the mark must not depend on the handler's author, and the write that needs it cannot be made without it. A whole-table commit is the right cost for a handler that advances a simulation and the wrong one for a handler that writes little. The setters are the operators' hot path. `decisions/tick-handler-dirty-pages.md` weighs the options. |
| What counts as a page a marking handler wrote | A page of which it took a slot for writing | A page of which a byte differs afterwards | The mark precedes the write, so nothing after it can lose it, and a slot needs one mark however many fields are set. A page marked and not changed costs one page write; a handler avoids it with `read_slot`. |
| A handler of each kind on one builder | `build` returns `NC-E-USAGE`; two calls of the same method keep the last handler | The last call of either method wins | A pipeline has one tick handler, and a program that gives two of different kinds has made a mistake that running one of them would hide. Refusing can be relaxed later without breaking a caller; the reverse cannot. |
| What a savepoint records of the pipeline | Entity-indexed state and the cursors only; restore compares `slot_count` and `profile_id`, and construction compares nothing with a savepoint (§3, §4) | A hash of the operator chain or the partition in the header, checked at restore (state keyed by operator identity) | The barrier drain leaves no stage boundary in the committed state, so a chain or partition check would only refuse restores that are correct: repartitioning a chain, or adding an operator that claims a profile's slack bytes. |
| Sidecar cursor | Two defaulted `Source` methods, `sidecar_offset` and `restore_sidecar`, with the value carried in the header field `slab_write_offset` | A separate `Sidecar` trait registered on the builder beside the source; a sidecar cursor kept in a file of its own | One source object owns both the record stream and its slab, so one object holds both cursors and nothing else has to agree with it at the barrier; a separate trait would need a second object coordinated with the source at every CHECKPOINT and restore. A cursor file of its own would be a second commit point outside the header-last A/B protocol. The defaults keep every existing source unchanged. |
| Who reads the sidecar cursor | Stage 0, once per valid CHECKPOINT before its next `pull`, carrying the value with the barrier to the committer | The committer calling the source at commit time | The source belongs to stage 0's thread (`Source: Send`, not `Sync`); stage 0 pulls nothing between the barrier and the commit, so the value is the same as the committer would read, without sharing the source across threads. |
| When restore calls `restore_sidecar` | Once, after egress and DLQ are truncated and before the first record is pulled, with `0` on a fresh start | Before the sinks are truncated; only when the restored value is non-zero | The sidecar is truncated with the other outputs, after every check of the restore protocol (state LLD §6), so a savepoint that fails them leaves the slab untouched; calling it on a fresh start as well removes a slab tail left by a run that crashed before its first commit. |
| Who writes the DLQ | Terminal stage only | Whichever stage detects the fault | A single writer keeps DLQ order equal to ingress order. |
| Rust slot access | `SlotRef` raw field setters | `&mut StateSlot` | Avoids aliasing UB across stage threads. |
| Field access for application profiles | Typed little-endian `get_*`/`set_*` by slot offset, plus `load`/`store`/`update` of a user `Pod` view copied under the owned mask | A `&mut T` view of the slot; one generic `get::<T>(offset)`; an accessor struct per application generated from a schema | A `&mut T` into the shared table is the aliasing the `SlotRef` rule exists to prevent. With a generic setter an unsuffixed literal (`set(32, 1)`) defaults to `i32` and writes four bytes; named widths cannot. A generator would be a schema toolchain inside the library. Copying the view under the mask reads no unowned byte, so it is race-free in every partition. |
| Checks on the field accessors | Bounds (`offset + width <= 64`) in every build; owned-mask reads and writes in debug builds only | Owned-mask checks in release builds too; no checks | An out-of-bounds field would corrupt the next slot, so the bound is never skipped. The owned-mask check is a branch per field access on the hot path, so release builds skip it, as `AccountRef` skips its write check; operators are exercised in debug builds, where any read or write outside the mask panics, and release runs keep `--verify-ownership` for writes. Reads outside the mask stay unchecked in release builds. |
| The id range check of the builder | `NC-E-USAGE` (64), after the other usage checks and before the partition check | `NC-E-PROFILE-MISMATCH` (78); no check | The ids are values the caller supplies, like `slot_count`, not a disagreement between components; without the check a pipeline on an unassigned layout id runs and dead-letters every data record as `UNKNOWN_LAYOUT`. A catalogue or application id with operators that declare another id is still `NC-E-PROFILE-MISMATCH`. |
| Rust stage ring | Fixed-array SPSC ring with atomic cursors and thread park/unpark | `std::sync::mpsc::sync_channel` | The std channel allocates the first time a thread or channel blocks, which can happen long after warm-up and breaks `C2`. |
| Rust ring cursor updates | One move of each cursor per stretch of elements (a sub-batch, or as much of it as fits), cursors on separate cache lines | One sequentially consistent cursor store per element, cursors sharing a line | A cursor store per element, and the line that both cursors share passing between the two cores at each of them, were a quarter of the in-memory profile of the multi-stage partitions. Moving each cursor once per stretch publishes the same elements in the same order with the same bound on in-flight elements. |
| Fault reported when several stages fault | The fault with the smallest ingress index, after each stage drains the records that precede the earliest upstream fault | The first fault observed | Observation order depends on thread timing, so `op_index`, `sequence_id`, `violation` and possibly the exit code would vary between runs of one input. |
| Failed stdout write of `savepoint verify` / `inspect` | Exit 74 `NC-E-IO` for a full device or a pipe with no reader; a closed stdout is not an error | Treating a closed stdout as 74 | The Rust runtime reopens a closed standard descriptor on `/dev/null` before `main`, so a closed stdout cannot be observed. |
| `--stop-at-epoch E` when epochs skip | Stop at the first committed epoch `>= E` | Stopping only at an epoch equal to `E` | A stream whose barriers skip `E` would never stop and would run to the end of input. |
| Published package names | `nanocrick` plus `nanocrick-abi`, `nanocrick-core`, `nanocrick-datagen`, `nanocrick-ingress`, `nanocrick-dst`, each keeping its `nc_*` library name | Publishing as `nc-abi`, `nc-core`, `nc-datagen`; a full rename to `nanocrick_abi`-style library names | Short `nc-` names are generic on a shared registry, and a full rename rewrites every `use` in this repository and in each consumer. Keeping the library names leaves all code unchanged; a dependent changes only its manifest line. |
| A facade crate | `nanocrick` re-exports the ABI and core crates | Users depending on `nanocrick-core` and `nanocrick-abi` directly | One dependency line and one documentation entry point; the split into crates stays an implementation detail that can change behind the facade. |
| `nc-cli` on crates.io | Not published; installed from the repository | Copying `fraud_ops.c` and the C header into the package; a feature that drops `--operator-impl c-ffi` from the published build | The copybooks and the C header are canonical in one place (`crates/nanocrick-abi/`), and copies inside a package would drift from them; a published CLI without `c-ffi` would differ from the one the conformance matrix checks. |
| Exit codes | sysexits plus stable string codes | Ad-hoc integers | Scripts branch on the class; humans read the code. |
| Writeback of sink appends | Start it after every append (`sync_file_range(SYNC_FILE_RANGE_WRITE)` over the appended range) | Leaving it to the barrier's `fdatasync`; a writer thread per sink | Under Zipf keys about two thirds of the records are emitted, about 22 MB of egress per 250,000-record epoch, and the barrier's `fdatasync` otherwise waits for all of it at once while every stage is paused. Started writeback lets the device take the egress while the stages run. It changes no durability point: a sink is durable only after `sync()`. |
| Phase timers (§5.1) | Process-wide atomic counters behind a runtime switch, which `nc-rust run` sets from `NC_PHASE_TIMERS` | A cargo feature; per-run durations in `RunReport` | Behind a feature the timing code would be left out of the default build and its tests; a switch that costs one relaxed load per timed block keeps it in both. `RunReport` holds the run's counters, whose sum is checked on every exit 0 (`C8`); durations are diagnostics that differ between identical runs. |
| Trigger for testing the top-level panic report | The `fault-inject` point `cli_panic`, which panics inside the command dispatch | A failed stdout write; a debug-build integer-overflow panic; no test | A failed stdout write is an I/O error (exit 74), not a panic. An overflow panic exists only in builds with overflow checks and marks a defect the CLI should not have. Without a trigger the catch would be untested; `fault-inject` builds already exist only for tests. |
| A tick handler's memory between calls | Must equal a rebuild from the table for the tables a run of its own pipeline produces | Must equal it for every table, whatever its origin | A handler that indexes the slots its own stream names does work in proportion to a window's records and not to the table (the card year's settlement), and every run and every restore still repeats the uninterrupted run, because a run reaches no other table. A handler that is handed tables from elsewhere scans. Given up: the same guarantee for a table edited outside the pipeline. |
