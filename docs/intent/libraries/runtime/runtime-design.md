---
parent: libraries
prefix: NC-LIB-RT
---

# Runtime — Leaf LLD (`NC-LIB-RT`)

Parent: `docs/intent/libraries/libraries-design.md`
Depends on: `NC-LIB-ABI`, `NC-LIB-STATE`
Specs: `runtime-specs.md`
Targets: `libraries/runtimes/nc-rust/{nc-abi,nc-core,nc-cli}/`, `libraries/runtimes/nc-go/`, `libraries/runtimes/nc-elixir/`

## 1. Scope

This LLD covers:
- operator chains and topology partitions;
- stage rings and barrier alignment;
- sources, sinks and the dead-letter path;
- ownership enforcement;
- the public API in each runtime;
- the CLI contract, exit codes and error codes;
- testable characteristics.

## 2. Execution model

- **Operator chain.** An ordered list `op[0..n)`, all declaring the pipeline's `layout_id` and `profile_id`. A pipeline runs one layout and one profile, each either a catalogue id or an application id (ABI LLD §7.1, §8.1); in `nc-go` and `nc-elixir`, unreleased reference runtimes, application ids are deferred (`[D]`, HLD Distribution).
- **Partition.** A list of positive integers summing to `n` that splits the chain into contiguous stages. For the three-operator fraud chain: `3` (one stage), `2,1` (two stages), `1,1,1` (three stages). The topology is the partition; changing it never changes the chain.
- **Stage.** One execution context: a thread (Rust), goroutine (Go) or BEAM process (Elixir). A stage runs its operators on each record in chain order.
- **Rings.** Adjacent stages are joined by an in-memory bounded SPSC ring of capacity `ring_capacity` (a power of two). In Elixir, a credit of `ring_capacity` elements per pair of adjacent stage processes plays this role (§6.3). (`NC-RING-HEADER` is used only for cross-process shared-memory rings, not in-process stage rings.) In Rust and Go a ring allocates its slot array once, at construction; pushing, popping, and blocking on a full or empty ring never allocate (`C2`). The Rust ring is a fixed slot array with atomic producer and consumer cursors on separate cache lines, where a blocked side parks its thread and the other side unparks it after moving its cursor. A stage hands a sub-batch to its output ring by filling every free slot it finds and then moving the producer cursor once, and the next stage takes up to `batch_size` elements, stopping after a batch boundary (§4), and then moves the consumer cursor once, so the cursors move once per stretch of elements, not once per element.
- **Ingress stage.** Stage 0 also reads the source and performs host validation (ABI LLD §5).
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
- **Fault selection across stages.** When operators in more than one stage fault in the same run, every stage first finishes the records already handed to it that precede the earliest upstream fault, and the runtime reports the fault with the smallest ingress index. Within a stage the same rule holds across operators: when an operator faults at ingress index `i`, the stage's later operators still run over the records before `i` (operators run batch-major, so those records would otherwise go unseen in a batch that holds both), and an earlier fault among them replaces it. `op_index`, `sequence_id`, `violation`, the exit code and `records_in` are therefore identical for every partition, batch size and ring capacity. A fault without a record index (a sink or commit I/O error) ranks after every record fault; when such a fault races a record fault in another stage, the reported fault is whichever the runtime meets first. nc-rust drains each ring after its sender stops and takes the minimum over the stages' faults; nc-go does the same (§6.2); nc-elixir waits for every stage to drain and report before choosing the minimum (§6.3).

**Build-time checks** (pipeline construction fails on violation):
- owned slot masks pairwise disjoint → `NC-E-OWNERSHIP-OVERLAP`;
- owned scratch masks pairwise disjoint, and operator `k` (`0 <= k < n`) owns only scratch byte `k` → `NC-E-OWNERSHIP-OVERLAP`;
- chain length `n <= 16`, since `op_scratch` has 16 bytes → `NC-E-OWNERSHIP-OVERLAP`;
- partition: every entry is at least 1 and at most `n`, and the entries sum to exactly `n`, computed without overflow (an entry too large for the runtime's integer type fails this check; it is not a usage error) → `NC-E-PARTITION`;
- ABI (`abi_version == 1`), layout and profile match → `NC-E-ABI-MISMATCH` / `NC-E-PROFILE-MISMATCH`;
- **nc-rust, as a usage check before every check above:** the pipeline's `layout_id` is a catalogue data layout (`1..5`) or an application layout (`0x80..=0xFF`), and its `profile_id` a catalogue profile (`1..4`) or an application profile (`0x8000..=0xFFFF`) → otherwise `NC-E-USAGE` (64). It runs after the builder's other usage checks (a missing value, `slot_count`, `batch_size`, `ring_capacity`, `stop_at_epoch == 0`, an empty chain) and before the partition check. `nc-go` and `nc-elixir` do not make it (`[D]`);
- **Elixir only:** an operator owning part of an 8-byte word that another operator also partly owns must declare `STICKY_ONLY` (§6.3: every byte this operator owns that shares an 8-byte word with another operator's owned byte is a sticky `0→1` flag) → `NC-E-OWNERSHIP-OVERLAP`.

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
  1. Stage 0 validates it, forwards it, then pulls nothing more until the committer signals completion.
  2. Each later stage, on receiving it, forwards it and waits for the same signal.
  3. When the terminal stage receives it, every earlier record is fully processed and every stage is idle. The committer then:
     - pushes and syncs egress, then DLQ;
     - merges dirty bitmaps;
     - commits (state LLD §5) with `ingress_record_offset = ingress_index + 1` and `barrier_timestamp_ns = rec.timestamp_ns`;
     - signals completion.
  4. If `stop_at_epoch` is set and the committed epoch is `>= stop_at_epoch`, every stage exits and the process returns success (`"stop": "stop_at_epoch"`, exit code 0, `last_epoch` the committed epoch). Records after the barrier may already sit in a read-ahead buffer, but they are neither processed nor counted.
- **`--stop-at-epoch E` edge cases:**
  - If `E == 0` or `E <= restored_epoch` at startup, the runtime fails immediately with `NC-E-USAGE` (exit code 64).
  - The run stops at the first committed epoch `>= E`, not only at an epoch equal to `E`: when the stream's barriers skip `E`, the first later epoch to commit ends the run, and the stop line reports that epoch as `last_epoch`.
  - If input ends (`end_of_input` or `end_of_stream`) before an epoch `>= E` commits, the runtime exits normally with code 0 and `"stop": "end_of_input"` or `"end_of_stream"`.
- **Hard batch boundary.** A CHECKPOINT always ends the current batch, including under `[D]` M5 radix partitioning or sharding. No record after a barrier is processed before the barrier commits. With a tick handler registered, a TICK is a hard batch boundary in the same way: no record after it is processed before the handler returns.
- **TICK (`0xFC`):** A TICK is valid when it passes host validation as a control record (ABI LLD §4–5: zero envelope fields and payload, CRC when present); its `sequence_id` is the tick id and its `timestamp_ns` is free. An invalid TICK is dead-lettered like any record and never reaches a tick handler. A valid TICK occupies its `ingress_index` and is counted in `records_in` and `records_control`, so a later CHECKPOINT's `ingress_record_offset` covers it.
  - **Without a tick handler** (the default, and the CLI): forwarded through the stage rings without calling operators.
  - **With a tick handler** (`PipelineBuilder::tick_handler`, a `TickHandler` whose `on_tick(tick_id, timestamp_ns, &StateTable)` receives the TICK's `sequence_id` and `timestamp_ns`), the TICK is a drain point handled like a CHECKPOINT without a commit:
    1. Stage 0 ends the current batch at the TICK, forwards it, and pulls nothing more until the terminal stage signals that the handler has returned.
    2. Each later stage processes every record ahead of the TICK, then forwards it.
    3. When the terminal stage receives it, every earlier record has passed every operator and every stage is idle. The terminal stage buffers the earlier records' egress and DLQ forms in order, calls the handler once on its own thread, calls `StateTable::mark_all_dirty()` (state LLD §3) because the handler's writes bypass the private dirty bitmaps, and signals stage 0 to resume.
  - **Determinism.** The handler sees exactly the state left by the records before the TICK and runs while no operator runs, so its reads and writes are identical for every partition, batch size and ring capacity. Its inputs (the TICK's fields and the state table) are the same after a restore, so a restored run repeats an uninterrupted one. A restored run derives the last tick's id and timestamp from the ingress records it replays and from the barrier record at `ingress_record_offset − 1`; the savepoint header carries no tick fields (its reserved bytes `104..123` stay zero), so a handler that needs continuity across a restore keeps it in slot bytes. Operators never see ticks (`OpCtx` carries no tick fields; ABI LLD §9). The handler follows the operator purity contract (ABI LLD §9: no allocation, blocking, I/O, clocks, floating point or mutable state outside the state table), except that it may read and write any slot byte; ownership masks and `--verify-ownership` do not apply to it.
  - **Output.** The handler changes only state. Emitting `AudioEventRecord`s or output records from a TICK belongs to the deferred Operator ABI v2 (`NC-LIB-ABI-057`).
  - **Panic.** A panic inside the handler is a panic outside an operator call: exit 70 with `NC-E-INVARIANT`, no DLQ record, no commit, and the counters up to and including the TICK.
- **END_OF_STREAM (`0xFE`) or end of input:** drain, push and sync egress and DLQ, stop. No commit. Bytes after a valid `END_OF_STREAM` are never read (`"stop": "end_of_stream"` vs. `"end_of_input"` at clean EOF).
- **Trailing partial record** (EOF reached before `END_OF_STREAM` with `1..127` trailing bytes): process every complete record before the partial tail, including committing any CHECKPOINT among them, then drain, sync, and fail with `NC-E-INPUT-TRUNCATED` (exit 65, `"stop": "error"`) with no further commit. A short read holds the batch's complete records for processing, so the outcome is the same for every batch size.

## 5. Sources and sinks

- **File source:**
  - reads whole records into 64-byte-aligned batch buffers of `batch_size` records;
  - `seek(i)` positions at byte `i × 128`;
  - a short read before `END_OF_STREAM` that leaves a partial record (`1..127` bytes) at end of file is the truncation error above, never a silently shortened batch.
- **File sink** (egress and DLQ):
  - appends whole records; in `nc-rust`, after each append it starts the writeback of the appended range (Linux `sync_file_range` with `SYNC_FILE_RANGE_WRITE`, which neither waits nor makes anything durable), so a barrier's `fdatasync` finds little left to write;
  - `sync()` issues `fdatasync` and returns the durable record count;
  - `truncate(n)` sets the length to `n × 128`;
  - the CLI opens it lazily: the parent directory is checked at startup, and the file itself is created by the restore that truncates it to the committed offset (0 on a fresh start), never earlier (§7).
- **`[D]` M5 options** (flag-gated, behavior-preserving): `O_DIRECT` ingress, `io_uring` with registered buffers, non-temporal sink copies.

### 5.1 Phase timers (`nc-rust`)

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

The counters sum over threads: in a multi-stage partition the stages run at once, so their phases overlap in time, while in partition `3` one thread runs every phase and they add up to the run less its start-up. `nc-rust run` turns the timers on when the environment variable `NC_PHASE_TIMERS` is set to a non-empty value and then writes one line `{"phases_ns":{"read":N,…,"commit_sync":N}}` to stderr immediately before the JSON stop line (§7). The timers change no output byte and no counter of `RunReport`.

## 6. Public API

### 6.1 Rust (`nc-abi`: `no_std` + `bytemuck`; `nc-core`: std, with the `fs` feature holding everything that needs a file system or threads, see state LLD §4; both re-exported by the `nanocrick` crate, §6.4)

```rust
// nc-abi
#[repr(C, align(64))] #[derive(Clone, Copy, Pod, Zeroable, PartialEq, Eq, Debug)]
pub struct WireRecord { pub sequence_id: u64, pub timestamp_ns: u64, pub domain_id: u32,
    pub category_code: u16, pub status_flag: u8, pub layout_id: u8, pub primary_value: i64,
    pub secondary_value: u64, pub record_crc32: u32, pub record_flags: u8, pub dlq_op_index: u8,
    pub dlq_reason: u16, pub op_scratch: [u8; 16], pub payload: [u8; 64] }
#[repr(C, align(64))] #[derive(Clone, Copy, Pod, Zeroable)] pub struct StateSlot { pub bytes: [u8; 64] }
#[repr(C)] #[derive(Clone, Copy, Pod, Zeroable)] pub struct AccountState { /* NCSTATE profile 1 */ }
#[repr(C, align(64))] #[derive(Clone, Copy, Pod, Zeroable)] pub struct SavepointHeader { /* NCSVPT */ }
pub enum Status { Normal = 0x01, Alert = 0x02, Poison = 0xEE, Tick = 0xFC, EndOfStream = 0xFE, Checkpoint = 0xFF }
pub enum Layout { Control = 0, FraudAuth = 1, LobOrder = 2, EcsCommand = 3, ClearingAuth = 4, ClearingSettle = 5 }
pub enum Profile { Account = 1, Entity = 2, AccountWindowed = 3 }
pub enum DlqReason { PoisonMarked = 1, /* … */ OperatorProtocol = 13 }

// nc-core
pub type Verdict = u8;  // PASS = 0, EMIT = 1, DROP = 2, REJECT = 3; any other value is a protocol violation
pub const PASS: Verdict = 0; pub const EMIT: Verdict = 1; pub const DROP: Verdict = 2; pub const REJECT: Verdict = 3;
pub const NC_DLQ_OP_HOST: u8 = 0xFF;
pub struct Algebra { pub associative: bool, pub commutative: bool, pub sticky_only: bool }
pub struct OpInfo { pub name: &'static str, pub layout: Layout, pub profile: Profile,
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
                         fn len_records(&self) -> Option<u64>; }
pub trait Sink: Send   { fn push(&mut self, recs: &[WireRecord]) -> Result<(), NcError>;
                         fn sync(&mut self) -> Result<u64, NcError>;
                         fn truncate(&mut self, record_count: u64) -> Result<(), NcError>;
                         fn len_records(&self) -> Result<u64, NcError>; }

impl Pipeline { pub fn builder() -> PipelineBuilder; pub fn run(self) -> Result<RunReport, NcError>; }
impl PipelineBuilder {
    pub fn source(self, s: impl Source + 'static) -> Self;  pub fn sink(self, s: impl Sink + 'static) -> Self;
    pub fn dlq(self, s: impl Sink + 'static) -> Self;       pub fn savepoint(self, base: impl AsRef<Path>) -> Self;
    pub fn operators(self, ops: Vec<Box<dyn Operator>>) -> Self; pub fn partition(self, sizes: &[usize]) -> Self;
    pub fn profile(self, p: Profile) -> Self;  pub fn layout(self, l: Layout) -> Self;  pub fn slot_count(self, n: u64) -> Self;
    pub fn batch_size(self, n: usize) -> Self; pub fn ring_capacity(self, n: usize) -> Self;
    pub fn stop_at_epoch(self, epoch: u64) -> Self; pub fn verify_ownership(self, v: bool) -> Self;
    pub fn tick_handler(self, h: impl TickHandler) -> Self;
    pub fn build(self) -> Result<Pipeline, NcError>;
}
pub struct RunReport { pub records_in: u64, pub records_out: u64, pub records_dlq: u64,
                       pub records_dropped: u64, pub records_control: u64,
                       pub epochs_committed: u64, pub last_epoch: u64, pub stop: StopReason }
pub enum StopReason { EndOfInput, EndOfStream, StopAtEpoch(u64), Error }
pub mod savepoint { pub fn verify(file: &Path) -> Result<SavepointHeader, NcError>;
                    pub fn select(base: &Path, expect: &Expect) -> Result<Option<Restored>, NcError>;
                    pub fn export(base: &Path, out: &Path) -> Result<SavepointHeader, NcError>;
                    pub fn merkle_root(slots: &[u8]) -> [u8; 32]; }
```

`SlotRef` exists because stage threads share the slot table. Writes go through raw-pointer field setters (`addr_of_mut!(...).write`), never through `&mut StateSlot`; two `&mut` references to the same slot from two threads would be undefined behavior even when the threads write disjoint fields. The runtime hands each operator a `SlotRef` carrying that operator's `owned_slot_bytes` mask (`with_owned`); debug builds assert each setter's bytes lie in it. `StateTable::slot` yields a ref owning every byte, for tick handlers and tests; `as_ptr` is unchecked and C operators are checked by `--verify-ownership` instead.

**Field access for any profile.** `AccountRef` serves profile 1; every other profile, application profiles included, uses the accessors on `SlotRef` itself:
- `get_*` / `set_*` read and write one little-endian integer (`u8`, `i8`, `u16`, `i16`, `u32`, `i32`, `u64`, `i64`) at a slot byte offset, of any alignment, through raw pointers into the table. A field whose end (`offset + width`, computed without overflow) lies past slot byte 63 panics in every build, since it would reach the next slot. Debug builds also panic when a byte read or written lies outside the ref's owned mask, which is the ABI's read rule (ABI LLD §9) and write rule together. Release builds check neither: `--verify-ownership` catches writes outside the mask, and nothing catches a read outside it, so the read rule is checked in debug builds only.
- `load::<T>()` copies the slot into a value of any `bytemuck::Pod` type of exactly 64 bytes (checked at compile time; the copy is unaligned, so `T` may have any alignment), taking the owned bytes from the slot and setting every other byte to zero, so it never reads a byte another stage may be writing. With an empty mask it returns all zeros; with a full mask it reads all 64 bytes, which only a ref that owns the whole slot does (a tick handler's or a test's, from `StateTable::slot`). `store(&view)` writes exactly the owned bytes of `view` back; the others are not written, and debug builds panic when one of them is non-zero in `view`, so a change to a field the operator does not own is caught instead of dropped. `update(f)` is `load`, `f(&mut view)`, `store`. The user's struct is a copy on the stage's stack; no reference into the shared table is ever created.

### 6.2 Go (`nanocrick/nc`; an unreleased reference runtime, HLD Distribution)

```go
type WireRecord struct { SequenceID, TimestampNs uint64; DomainID uint32; CategoryCode uint16
    StatusFlag, LayoutID uint8; PrimaryValue int64; SecondaryValue uint64; RecordCRC32 uint32
    RecordFlags, DLQOpIndex uint8; DLQReason uint16; OpScratch [16]byte; Payload [64]byte }
type AccountState struct { TotalSpendCents int64; TxCount, LastTimestampNs, LastGeoHash uint64
    RiskFlags [3]byte; _ [5]byte; _ [24]byte }
type Verdict uint8 // Pass, Emit, Drop, Reject; any other value is a protocol violation
const NCDLQOpHost uint8 = 0xFF
# Elixir: Nanocrick.ABI.dlq_op_host() :: 0xFF
type OpInfo struct { Name string; ABIVersion uint32; Layout uint8; Profile uint16; OwnedSlotBytes uint64
    OwnedScratchBytes uint32; Associative, Commutative, StickyOnly bool }
type OpCtx struct { EpochID uint64; OpIndex, OpCount, ABIVersion, Reserved uint32 }
type Operator interface {
    Info() OpInfo
    ApplyBatch(ctx *OpCtx, recs []WireRecord, state *StateTable, verdicts []Verdict) int // verdicts is in/out; returns m (1..len(recs)) including any failing record at verdicts[m-1]
}
func (t *StateTable) Account(domainID uint32) *AccountState
type Source interface { Pull(buf []WireRecord) (int, error); Seek(recordIndex uint64) error; LenRecords() (uint64, bool) }
type Sink interface { Push(recs []WireRecord) error; Sync() (uint64, error); Truncate(n uint64) error; LenRecords() (uint64, error) }
type Config struct { In, Out, DLQ, Savepoint string; SlotCount uint64; Profile uint16; Layout uint8
    Partition []int; BatchSize, RingCapacity int; StopAtEpoch uint64 /* 0: none */; VerifyOwnership bool }
func Run(cfg Config, ops []Operator) (RunReport, error) // error is *nc.Error{Code, ExitCode, Detail}
func Main(args []string, stdout, stderr io.Writer) int  // the §7 CLI; cmd/nc-go exits with its result
```

- Concurrent writes from different goroutines to different fields of one struct do not race under the Go memory model, so `*AccountState` is safe under the ownership rule.
- Go operators implement `ApplyBatch` natively. A cgo call per record would cost more than the operator itself.
- **Module layout.** The module root `libraries/runtimes/nc-go/` is package `nc`: the binding (`abi.go`), state, savepoints, pipeline and the reference fraud operators. `cmd/nc-go` is the CLI of §7; it ignores `SIGPIPE` (`signal.Ignore`) before running a command, so a write to a pipe with no reader returns `EPIPE` and fails as `NC-E-IO`. `cmd/nc-layout` prints the binding's `fields.txt` listing for the layout check (conformance LLD §2.1). The module has no dependency outside the Go standard library (`crypto/sha256`, `hash/crc32`, `syscall.Fdatasync`, retried while it returns `EINTR`).
- **Live state.** `StateTable` holds one 64-byte-aligned `[]byte` of `align4096(slot_count × 64)` bytes. `Account(d)` returns a `*AccountState` aliasing slot `d`'s bytes. Stage goroutines write disjoint fields through these pointers (the ownership rule) and never copy a whole slot while stages run; whole-table reads (commit, `--verify-ownership` masked reads of bytes no other stage writes) happen only while the bytes read have no concurrent writer.
- **Stage ring.** A ring is a buffered Go channel of envelope values (§2) with capacity `ring_capacity`: its buffer is allocated once by `make`, every send and receive copies a value, and a blocked goroutine parks on the runtime's pooled wait records, so steady state allocates nothing (`C2`). A dead-lettered or dropped record is an envelope whose `fate` is `DEAD` or `DONE_DROP`; its working record already holds the DLQ form or is ignored, and later stages skip their operators for it. Barriers, end of input and a truncated tail travel as envelope kinds on the same channel, so they stay in ingress order with records.
- **Stopping and fault selection.** Each stage goroutine closes its output channel and its own exit channel in a deferred call, so it closes them however it ends, including by `runtime.Goexit`, which halts the run with `NC-E-INVARIANT`. A stage receives from its input ring alone, since the stage before it always sends or closes; every send also selects on the receiving stage's exit channel, and stage 0's acknowledgement wait on the terminal stage's, so no stage stays blocked on a stage that has stopped. A fault halts the run and lowers a shared atomic minimum to its limit: the faulting record's ingress index, the next ingress index for a source read failure (every earlier record was already handed on), and 0 for any other failure. Within a stage, an operator's fault at a sub-batch record leaves the stage's later operators running over the records before it, an earlier fault among them replacing it; a non-terminal stage then halts the run and forwards the records before its fault, so later stages run over them too. Each stage keeps processing the elements handed to it below that minimum, so it finishes the records that precede the earliest upstream fault (§3), and stops at the first element at or past it; stage 0 reads nothing at or past it. Once the run is halted the terminal stage still drains, but writes, syncs and commits nothing. `Run` reports the fault with the smallest ingress index over the stages' faults; a fault without a record ranks after every record fault.
- **Barrier acknowledgement.** The terminal stage acknowledges each commit to stage 0 on a channel of capacity 1 (`committed(E)` or `stop`). Intermediate stages forward the barrier and then block receiving from their input ring, which stays empty until stage 0 resumes.
- **Dirty bitmaps at a barrier.** Each stage owns one private bitmap for the whole run. A stage marks pages in it before it sends the barrier downstream; the barrier's passage through the rings orders those writes before the terminal stage reads them, and the terminal stage ORs every stage's bitmap into `D` and clears it in place before it acknowledges, which orders the clear before stage 0 sends any later record. No bitmap is copied or allocated at a barrier.
- **Operator panics.** Each `ApplyBatch` call runs under a deferred `recover`; a recovered panic halts the run with `NC-E-OPERATOR-TRAP` (`violation = "panic"`), naming the first record of that call, which is the faulting record when the call holds one record (batch size 1, or `--verify-ownership`); `records_in` counts through that same record. A panic elsewhere in a stage goroutine is recovered in that goroutine and reported as `NC-E-INVARIANT` (exit 70).
- **Fault points.** The crash harness's named fault points (conformance LLD §6.2) are compiled in only under the build tag `faultinject`; a build without it ignores `NC_FAULT_POINT` and `NC_FAULT_EPOCH`. The same tag adds the point `cli_panic` (§7): `Main` panics inside its command dispatch, before the command runs, when `NC_FAULT_POINT=cli_panic`.

### 6.3 Elixir (`Nanocrick`; an unreleased reference runtime, HLD Distribution)

```elixir
defmodule Nanocrick.Operator do
  @type verdict :: :pass | :emit | :drop | :reject
  @callback info() :: Nanocrick.OpInfo.t()
  @callback apply(Nanocrick.OpCtx.t(), Nanocrick.Wire.t(), Nanocrick.Slot.t()) :: {verdict(), Nanocrick.Wire.t()}
end
# nc-elixir implements apply_batch as an in-order loop over the single-record apply/3 callback
# (skipping records with incoming verdict != :pass when op_index > 0, stopping at the first :reject
# or protocol violation, and returning m in 1..n including the failing record). Batching is an
# internal optimization that is never externally observable; conformance across batch sizes
# (including 1) covers it.
# Nanocrick.Wire.t  — struct decoded from the 128-byte binary by Nanocrick.ABI.decode_wire/1 and
#                     encoded back by Nanocrick.ABI.encode_wire/1 (op_scratch: 16-byte binary,
#                     payload: 64-byte binary; Nanocrick.Wire.scratch/2 and put_scratch/3 address byte k)
# Nanocrick.Slot.t  — {atomics_ref, base_word}; 8 unsigned 64-bit words per slot
# Nanocrick.State   — get_u64/2, get_i64/2, put_u64/3, put_i64/3 (word index 0..7 within the slot),
#                     get_byte/2, set_flag/2 (idempotent sticky 0->1 byte in shared word)
# Nanocrick.OpInfo.t — name, abi_version, layout_id, profile_id, owned_slot_bytes, owned_scratch_bytes,
#                      algebra_flags (NC_ALG_* bits)
# Nanocrick.OpCtx.t  — epoch_id, op_index, op_count, abi_version
# Nanocrick.ABI      — NCCONST constants (dlq_op_host() :: 0xFF), CRC-32/ISO-HDLC through :erlang.crc32/1,
#                      the fields.txt layout table as data (layout_rows/0)
# Nanocrick.Pipeline.run(config :: keyword()) :: {:ok, Nanocrick.RunReport.t()} | {:error, Nanocrick.Error.t()}
# Nanocrick.CLI.main(argv)  — escript entry point (§7); Nanocrick.CLI.run(argv) :: {exit_code, json_line}
```

- **Live state** is an `:atomics` array of `slot_count × 8` unsigned words. It holds no tail padding: the 4 KiB page images a commit writes are zero-filled past the last slot, which gives the savepoint the padded slot region of state LLD §2 and §4. Signed fields are stored as their two's-complement bit pattern. Every arithmetic result is masked with `band(x, 0xFFFF_FFFF_FFFF_FFFF)` before conversion; signed reads convert values `≥ 2^63` by subtracting `2^64`.
- **Division:** `div/2` (truncates toward zero), never `Integer.floor_div/2`.
- **Returned wire adoption.** From the `{verdict, wire}` returned by `apply/3`, the host adopts only the operator's owned `op_scratch` bytes, whatever the returned wire's other fields hold; every other record byte comes from the host's own copy. With `--verify-ownership`, the host compares the whole returned wire against its pre-call copy, so a malformed field is an ownership violation (`NC-E-OPERATOR-PROTOCOL`), not a `bad_verdict`. A return that is not a two-tuple of one of `:pass | :emit | :drop | :reject` and a `Nanocrick.Wire.t` whose `op_scratch` is a 16-byte binary is a protocol violation (exit 70, `NC-E-OPERATOR-PROTOCOL`, `violation = "bad_verdict"`). An exception, throw or exit raised inside `apply/3` is the Elixir form of an operator panic: exit 70, `NC-E-OPERATOR-TRAP`, `violation = "panic"`.
- **Byte-level ownership & idempotent `set_flag/2`.** `:atomics` writes whole words. `STICKY_ONLY` (`NC_ALG_STICKY_ONLY`) means every byte this operator owns that shares an 8-byte word with another operator's owned byte is a sticky `0→1` flag. `Nanocrick.State.set_flag(slot, byte_offset)` is strictly idempotent: it first reads the 64-bit word via `:atomics.get(ref, word)` and calls `:atomics.add(ref, word, 1 <<< (8 * (byte_offset &&& 7)))` **only when** `((word >>> (8 * (byte_offset &&& 7))) &&& 0xFF) == 0`. Because only the single owning operator ever writes that byte, read-before-add by the single owner is race-free and never increments past `1`. (`[D]` Under Profile 3 `ACCOUNT_WINDOWED`, `window_head` at bytes `35..36` shares word 4 with `risk_flags[0..2]` and is not sticky, so `nc-elixir` requires either single-stage execution or a CAS loop on word 4.)
- **Stage processes.** `Nanocrick.Pipeline.run/1` runs in a coordinating process that performs the restore (state LLD §6), spawns one monitored BEAM process per stage, and waits for their results. Stage 0 reads the source and validates; the last stage owns the sinks and the committer, exactly as in §2.
  - **Ring elements.** A stage sends its successor `{:nc_elems, [element]}` messages in ingress order. An element is `{:rec, ingress_index, fate, original, wire}` (`fate` one of `:live`, `{:dead, dlq_binary}`, `:emit`, `:drop`, `:tick`, `:eos`; `original` is the 128-byte ingress binary while a live or emitted record needs it, else `nil`; `wire` is the host's working `Nanocrick.Wire.t` of a live record, else `nil`), `{:barrier, ingress_index, original, bitmaps}`, `:end_of_input`, `{:truncated, error}` or `{:halt, ingress_index | nil}` (Halting below). Dead-lettered and dropped records keep flowing as elements whose fate is not `:live`, which later stages skip (tombstones).
  - **Bounded demand.** Each producing stage holds a credit of `ring_capacity` elements toward its successor. Sending `k` elements costs `k` credits; a producer whose credit is spent waits in `receive` for `{:nc_demand, n}`, which the consumer sends as it moves `n` elements from its mailbox into a sub-batch. At most `ring_capacity` elements are ever in flight between two stages, which is the role the SPSC ring plays in Rust and Go.
  - **Sub-batches.** A consumer forms a sub-batch from up to `batch_size` queued elements, ending it after a barrier, `:eos`, `:end_of_input` or `{:truncated, _}` element; stage 0 forms one from up to `batch_size` records read from the source, ending it the same way.
  - **Barrier acknowledgement.** After a commit the terminal stage sends stage 0 `{:nc_committed, epoch}`, or `:nc_stop` when `--stop-at-epoch` is reached; stage 0 reads nothing further until it arrives (§4). Later stages need no acknowledgement: nothing reaches them until stage 0 resumes.
  - **Private dirty bitmaps.** Each stage marks pages in its own `:atomics` array of `ceil(page_count / 64)` unsigned words, which no other process writes. On a barrier a stage appends its array to the barrier element's `bitmaps` and starts a fresh zeroed array; the committer ORs every array it receives, and its own, into `D` (state LLD §3). `D`, `DA` and `DB` are `:atomics` arrays of the same shape, updated in place: a barrier merge ORs and clears word by word, and a commit streams the set pages of the target's accumulator by skipping zero words, so both are linear in `page_count` and allocate nothing per barrier at any `--slots` up to `2^32`.
  - **Halting.** A stage that meets an operator protocol violation, an operator exception or an I/O error sends the coordinator `{:nc_fault, error, ingress_index, stage_index}` (`ingress_index` is `nil` for a fault outside an operator call). When an operator faults at record `i` of a sub-batch, the stage's later operators still run over the sub-batch's records before `i`, and a fault one of them meets there is earlier and is the one reported. A non-terminal stage then sends its successor the sub-batch's elements before the reported index followed by `{:halt, index}`, and exits. A later stage processes every element ahead of `{:halt, _}` as usual (reporting its own fault the same way if it meets an earlier one), then forwards the marker and exits. The coordinator raises a shared halt flag (one `:atomics` cell that the terminal stage reads before every sink write and commit, so nothing further reaches egress or the DLQ while the terminal stage keeps running its operators) and sends `:nc_halt` to the stages before the faulting one, which hold only later records and leave any wait on receiving it. It waits until every stage process has exited (§3) and reports the fault with the smallest ingress index among those received (one without an index ranks last), with the terminal's counters (kept in a shared `:atomics` array) up to the halt. A stage process that exits abnormally without reporting cannot pass a marker on, so the coordinator then kills every stage and reports `NC-E-INVARIANT` (exit 70) unless an indexed fault was received.
- **Directory sync.** `fsync` of a directory opens it with `:file.open(dir, [:raw, :read, :directory])` and calls `:file.sync/1`, which issues `fsync(2)` on the directory descriptor (state LLD §5).
- **Escript.** `mix escript.build` in `libraries/runtimes/nc-elixir/` writes the executable `nc-elixir`, an escript with the shebang `#!/usr/bin/env escript` that embeds Elixir and needs only `escript` (OTP) on `PATH`. `escript` execs `erl`, which execs the emulator, so the process a caller spawns is the BEAM VM itself: `kill -9` of that pid stops the VM, and its `erl_child_setup` helper exits when the VM's pipe closes. The conformance runner names this file in `NC_ELIXIR_BIN` (conformance LLD §6.3). `Nanocrick.CLI.main/1` writes the JSON line, then calls `System.halt(code)`.
- **Arguments.** The escript's emulator arguments include `+fnl` (Latin-1 native name encoding), so the VM hands every command-line argument to `main/1` as its exact bytes, one character per byte, whatever their encoding; with UTF-8 decoding an argument that is not valid UTF-8 would stop the escript before `main/1` runs, with no JSON line. `main/1` turns each argument back into its byte string, and `Nanocrick.CLI.run/2` rejects an argument that is not valid UTF-8 as a usage error (exit 64, §7 step 1) before anything else. Paths are used as raw byte strings, and the current directory is read with `:file.get_cwd/0` and kept as bytes. With `+fnl` the VM prints one warning line about latin1 native name encoding on stderr before anything else, so the JSON stop line is still the last stderr line.
- **Standard output.** `savepoint verify` and `savepoint inspect` write their line through `/dev/stdout` opened as a raw file in append mode, so a failed write returns its error and the command fails with `NC-E-IO` (exit 74, §7). A closed stdout is not an error and is handled as §7 states. The emulator ignores `SIGPIPE`, so a pipe without a reader fails the write; a full stdout (`/dev/full`) fails it too.
- **Partition entries.** `--partition` entries are decimal integers (an optional `+`, then digits, around each entry's whitespace) of any size; any other entry is a usage error (exit 64). An entry outside `1..n`, or entries whose sum is not `n`, fail the build-time check with `NC-E-PARTITION` (exit 78). BEAM integers do not overflow, so an entry too large for 64 bits is simply greater than `n`.
- **Fault-inject build.** `MIX_ENV=fault mix escript.build` writes `nc-elixir-fault`, the `fault-inject` build of conformance LLD §6.2: only modules compiled under `MIX_ENV` `fault` (or `test`) read `NC_FAULT_POINT` and `NC_FAULT_EPOCH`, and at the named commit point the VM sends itself `SIGKILL` by running `kill -9 <os pid>` through a Port. Before dispatching a command it raises when `NC_FAULT_POINT=cli_panic`, the trigger for testing the top-level `NC-E-INVARIANT` report (§7). The crash harness runs nc-elixir with `NC_ELIXIR_FAULT_BIN` naming `nc-elixir-fault` (conformance LLD §6.3); `NC_ELIXIR_BIN` is the fallback.

### 6.4 Packaging (Rust)

The Rust crates are the released form of the library (HLD, Distribution); `nc-go` and `nc-elixir` are not packaged.

| Package | Library name | Directory | Published | Contents |
|---|---|---|---|---|
| `nanocrick` | `nanocrick` | `nc-rust/nanocrick/` | yes | The facade a program depends on |
| `nanocrick-abi` | `nc_abi` | `nc-rust/nc-abi/` | yes | The ABI binding of §6.1 |
| `nanocrick-core` | `nc_core` | `nc-rust/nc-core/` | yes | Validation, state, savepoints, pipeline |
| `nanocrick-datagen` | `nc_datagen` | `conformance/datagen/` | yes | The fixture generator (conformance LLD §4) |
| `nc-cli` | `nc_cli` | `nc-rust/nc-cli/` | no | The `nc-rust` binary of §7 and the reference operators it runs |

- **Names.** Published packages carry the `nanocrick-` prefix; each keeps its library name, so code names the crates `nc_abi`, `nc_core` and `nc_datagen` whatever the package is called, and a dependent that keeps the dependency key `nc-abi` writes `nc-abi = { package = "nanocrick-abi", … }`. Repository-internal packages (`nc-cli`, `nc-layout`, `nc-conformance`, `nc-gym-fraud`, `nc-handshake-tests`) keep their `nc-` names and set `publish = false`. The design documents name the crates by directory (`nc-abi`, `nc-core`, `nc-cli`, `nc-datagen`) except where a package name is meant.
- **The facade.** `nanocrick` re-exports `nc_abi` as `nanocrick::abi`; the `nc_core` modules `error`, `forms`, `savepoint`, `state` and `validate`, and with its `fs` feature `pipeline`, `restore` and `cadence`, under the same names; the types a pipeline program uses (`WireRecord`, `StateSlot`, `SavepointHeader`, `OpCtx`, `StateTable`, `DirtyBitmap`, `NcError`, and with `fs` the `Pipeline`, `PipelineBuilder`, `Operator`, `OpInfo`, `Algebra`, `SlotRef`, `AccountRef`, `TickHandler`, `Source`, `Sink`, `FileSource`, `FileSink`, `RunReport`, `StopReason`, `Verdict` and the four verdict constants) at its root; and the subset a program usually imports in `nanocrick::prelude`. Its `fs` feature (default) enables `nc-core`'s `fs`; with `default-features = false` it builds for `wasm32-unknown-unknown` with the in-memory subset of state LLD §4.
- **Package contents.** Each published package carries its library sources, its README and the two license files (`MIT OR Apache-2.0`), and the facade also its `examples/`. The tests stay in the repository, because they read the copybooks, the C header, the fixtures or sibling crates. A published package therefore builds from its own files alone: `cargo publish --workspace --dry-run` in `nc-rust/` builds `nanocrick-abi`, `nanocrick-core` and `nanocrick` from their packages against one another, and `cargo package` in `conformance/datagen/`, with `nanocrick-abi` patched to its directory until it is on crates.io, builds `nanocrick-datagen` from its package (`AGENTS.md`, Parallel Agent Sessions, lists both commands).
- **`nc-cli` is not published.** Its build script compiles `libraries/conformance/operators/fraud_ops.c` against `libraries/abi/nanocrick_abi.h`, both outside the package; it is installed from the repository (`cargo install --git <repository> nc-cli`).
- **Versions.** Every package carries the same version, and a release is the git tag `v<version>` of the commit published.

## 7. CLI contract (all three runtimes)

```
nc-<rt> run   --in PATH --out PATH --dlq PATH --savepoint BASE
              --profile account|entity|account_windowed (or 1|2|3; nc-rust also 32768..65535)
              --layout fraud_auth|lob_order|ecs_command|clearing_auth|clearing_settle (or 1..5; nc-rust also 128..255)
              --slots N                        (1 <= N <= 2^32, else NC-E-USAGE exit 64)
              --operators fraud.spend,fraud.velocity,fraud.geo   (nc-rust also tally.count,tally.limit)
              --partition 3 | 2,1 | 1,1,1      (alias: --topology-stages 1|2|3 → 3 | 2,1 | 1,1,1, for three-operator
                                                chains; the two-operator tally chain takes 2 | 1,1)
              [--operator-impl native|c-ffi]   (nc-rust: default native; c-ffi dispatches to the statically
                                                linked Tier-1 C reference operators, nc_op_<name>_*)
              [--batch 4096] [--ring 1024]     (1 <= batch <= 2^20; ring a power of two <= 2^20)
              [--stop-at-epoch E] [--verify-ownership]
nc-<rt> savepoint verify FILE
nc-<rt> savepoint export BASE --out FILE
nc-<rt> savepoint inspect FILE                 # header as JSON
```

`--operator-impl c-ffi` exists because `nc-cli`'s build script compiles `libraries/conformance/operators/fraud_ops.c` and `tally_ops.c` with a C11 compiler and links them statically, so building `nc-rust` needs a C compiler on the build host (found by the `cc` crate's rules); `nc-abi` and `nc-core` build without one.

`nc-rust` accepts an application layout or profile as its decimal id: `--layout` takes the catalogue names, `1..5` or `128..255`, and `--profile` the catalogue names, `1|2|3` or `32768..65535`; any other value is a usage error (64) like an unknown name. The only application operators it can run are the conformance application chain `tally.count`, `tally.limit` (conformance LLD §3.4), natively or through `--operator-impl c-ffi`. `nc-go` and `nc-elixir` accept neither (`[D]`).

On every exit, the runtime writes one JSON line to stderr:
`{"code","records_in","records_out","records_dlq","records_dropped","records_control","epochs_committed","last_epoch","stop","elapsed_ns"}`
- `code`: stable string code (`"NC-OK"` on exit 0, or `"NC-E-..."` on error). On `"NC-E-OPERATOR-PROTOCOL"` or `"NC-E-OPERATOR-TRAP"` (exit 70), the JSON object additionally includes `"op_index"`, `"sequence_id"`, and `"violation"` (identifying the offending operator index, record `sequence_id`, and violation kind).
- `stop`: `"end_of_input" | "end_of_stream" | "stop_at_epoch"` on normal stops (`exit 0`), and `"error"` on any non-zero exit.
- Counters (`records_in`, `records_out`, `records_dlq`, `records_dropped`, `records_control`, `epochs_committed`) cover **this run only** (not prior runs before a restore). `records_in` counts every consumed record in this run including control records (`TICK`, `CHECKPOINT`, and `END_OF_STREAM`), and excludes the barrier record re-read during restore verification (`state-design.md` §6 step 8). `last_epoch` is the highest epoch committed in this run, or the restored epoch if `epochs_committed == 0` (`0` if neither). After a successful restore, `last_epoch` is the restored epoch on every exit with `epochs_committed == 0`, including error exits such as `--stop-at-epoch E <= restored_epoch` (64) and input mismatches (65).
- **Counters on an error exit.** `records_in` and the fault fields are deterministic (§3). `records_out`, `records_dlq`, `records_dropped` and `records_control` are the terminal stage's values at the halt and may differ between runs. `C8` holds on every exit 0 and is not claimed on error exits.
- Elapsed time (`elapsed_ns`) appears only on stderr, never in any file. With `NC_PHASE_TIMERS` set, `nc-rust run` writes the `phases_ns` line of §5.1 just before the stop line.
- `savepoint verify` and `savepoint inspect` write their result as one line on stdout. A write to stdout that fails (a full device, or a pipe with no reader) is an I/O error: `NC-E-IO`, exit 74, reported with the JSON line like any other error. A closed stdout is not an error: the standard libraries of all three runtimes substitute `/dev/null` or ignore the failed descriptor, so it cannot be observed. Every runtime ignores `SIGPIPE`, so a broken pipe surfaces as a write error.

**Error precedence.** Checks run in this order and the first failure decides the exit code: (1) CLI parse and usage → 64 (including `--operator-impl` passed to `nc-go` or `nc-elixir`, any argument that is not valid UTF-8, and a `--partition` entry that is not a decimal integer); (2) input file missing → 66, and an `--in` path that exists but is a directory or cannot be opened for reading → 74 `NC-E-IO`, before any sink file is created; (2a) egress or DLQ parent directory missing → 74 (a sink path's parent is the path with trailing separators removed and its last component dropped, an empty result being the current directory, so a sink path ending in a separator passes this step when that parent exists and fails later, with 74, when the file cannot be created); (3) build-time configuration (partition, ABI, profile, ownership) → 78; (4) restore (65, 70 or 78 per state LLD §6); (5) `--stop-at-epoch E` with `E <= restored epoch` → 64, evaluated after restore. Defaults: `--batch 4096`, `--ring 1024`. Every flag is validated before any file is opened, and the egress and DLQ files are created only by the restore of step (4), which truncates them to their committed offsets (0 on a fresh start), so a run that stops at steps (1)–(3) leaves no new sink file behind. A panic outside an operator call is caught at the top level and reported as `NC-E-INVARIANT` (exit 70) with the JSON line. No input makes a correct CLI panic, so `nc-rust` built with the `fault-inject` feature (conformance LLD §6.2) panics inside its command dispatch, before the command runs, when `NC_FAULT_POINT=cli_panic`; the test of the top-level report uses that point.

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
| C1 | Egress, DLQ and export bytes are identical across runtime × partition × batch size {1, 7, 4096} × ring capacity {2, 1024} × `--verify-ownership` {on, off} | Conformance matrix on golden fixtures |
| C2 | Zero heap allocations per record in steady state (Rust, Go) | Rust: counting global allocator over 10⁶ records after warm-up = 0. Go: `testing.AllocsPerRun` = 0 for `ApplyBatch` and the stage loop |
| C3 | Bounded memory: peak RSS at 10⁷ and 10⁶ records differs by < 4 MiB in all three runtimes. (Informative estimate for Rust and Go, not a requirement: peak RSS ≈ `slot_count × 64 + stages × ring_capacity × 160 + batch_size × 128 × 2 + 32 MiB`.) | RSS-delta test in conformance (`NC-LIB-CONF-026`) |
| C4 | Restore reads no ingress record before the cursor except the verified barrier | Instrumented source counts records read before the first processed record = 1 |
| C5 | Commit writes `4096 × |D_target pages| + 4096 × |trailer pages holding a leaf of a touched chunk| + 4096` bytes (`state-design.md` §8) | Counting sink/file wrapper |
| C6 | Crash at any point (mid-epoch or mid-commit), then restart, yields the uninterrupted run's bytes | Conformance kill-9 test at mid-epoch and mid-commit points |
| C7 | Host-validation failures and first-operator `REJECT` never change slot state, and any Tier-1 operator protocol violation halts the run (`exit 70`, `NC-E-OPERATOR-PROTOCOL`) | Fixture: identical exports with and without injected host-validation / first-operator `REJECT` records; violating-operator fixture exits 70 |
| C8 | On every exit 0, every consumed record in this run is counted once: `records_in == records_out + records_dlq + records_dropped + records_control` | Report arithmetic check on JSON output |

## 9. Decisions & Alternatives

| Decision | Chosen | Rejected | Why |
|---|---|---|---|
| Topology model | Contiguous partition of one operator chain | Arbitrary DAG per topology | The chain is the semantic unit, so topology changes provably preserve output. DAG fan-out and fan-in are v2. |
| Ordering | In-order SPSC chain with tombstones; terminal stage writes all outputs | Re-sequencer keyed on `sequence_id` | `sequence_id` may have gaps or be malformed; `ingress_index` is dense by construction. |
| Operator fault handling (`C7`) | First-operator `REJECT` must return before any slot/scratch write (no host restore); Tier-1 `OPERATOR_PROTOCOL` and `--verify-ownership` violations are fatal (`exit 70`, `NC-E-OPERATOR-PROTOCOL`) | Restoring slot snapshots after a Tier-1 protocol violation | An in-process Tier-1 operator that violates the ABI or its ownership mask has a bug and cannot be trusted not to have corrupted process memory; halting with exit 70 surfaces the bug immediately without hot-loop snapshot overhead. |
| Barrier alignment | Blocking: stages pause after forwarding | Asynchronous per-stage snapshots of owned fields | Simple and obviously correct; the pause lasts ring depth plus commit time. Asynchronous snapshots are an M5 candidate. |
| Where a tick handler runs | Terminal stage, after a blocking drain like a CHECKPOINT's | Stage 0 when it reads the TICK; one handler slice per stage | Only the terminal stage knows that every earlier record has passed every operator. Stage 0 would run while later stages still apply earlier records, and per-stage slices would split one state transition across threads. |
| Tick state after a restore | Derived from the replayed ingress records and the barrier record at `ingress_record_offset − 1`; continuity a handler needs lives in slot bytes | Tick fields in the savepoint header's reserved bytes `104..123`; memory private to the handler | Header fields would change the canonical header and every export for the sake of one consumer, and the reserved bytes are verified zero on restore. Handler-private memory is lost at a restore, so a restored run would diverge from an uninterrupted one. Slot bytes are in the savepoint and cross-runtime comparable. |
| Dirty tracking of tick-handler writes | `mark_all_dirty()` after every handler call | The handler marking the pages it writes | A missed mark yields a savepoint that verifies yet differs from live state. Handlers that advance a simulation touch most slots anyway, so the full write costs them little. |
| Who writes the DLQ | Terminal stage only | Whichever stage detects the fault | A single writer keeps DLQ order equal to ingress order. |
| Rust slot access | `SlotRef` raw field setters | `&mut StateSlot` | Avoids aliasing UB across stage threads. |
| Field access for application profiles | Typed little-endian `get_*`/`set_*` by slot offset, plus `load`/`store`/`update` of a user `Pod` view copied under the owned mask | A `&mut T` view of the slot; one generic `get::<T>(offset)`; an accessor struct per application generated from a schema | A `&mut T` into the shared table is the aliasing the `SlotRef` rule exists to prevent. With a generic setter an unsuffixed literal (`set(32, 1)`) defaults to `i32` and writes four bytes; named widths cannot. A generator would be a schema toolchain inside the library. Copying the view under the mask reads no unowned byte, so it is race-free in every partition. |
| Checks on the field accessors | Bounds (`offset + width <= 64`) in every build; owned-mask reads and writes in debug builds only | Owned-mask checks in release builds too; no checks | An out-of-bounds field would corrupt the next slot, so the bound is never skipped. The owned-mask check is a branch per field access on the hot path, so release builds skip it, as `AccountRef` skips its write check; operators are exercised in debug builds, where any read or write outside the mask panics, and release runs keep `--verify-ownership` for writes. Reads outside the mask stay unchecked in release builds. |
| The id range check of the builder | `NC-E-USAGE` (64), after the other usage checks and before the partition check, in `nc-rust` | `NC-E-PROFILE-MISMATCH` (78); no check | The ids are values the caller supplies, like `slot_count`, not a disagreement between components; without the check a pipeline on an unassigned layout id runs and dead-letters every data record as `UNKNOWN_LAYOUT`. A catalogue or application id with operators that declare another id is still `NC-E-PROFILE-MISMATCH`. |
| Rust stage ring | Fixed-array SPSC ring with atomic cursors and thread park/unpark | `std::sync::mpsc::sync_channel` | The std channel allocates the first time a thread or channel blocks, which can happen long after warm-up and breaks `C2`. |
| Rust ring cursor updates | One move of each cursor per stretch of elements (a sub-batch, or as much of it as fits), cursors on separate cache lines | One sequentially consistent cursor store per element, cursors sharing a line | A cursor store per element, and the line that both cursors share passing between the two cores at each of them, were a quarter of the in-memory profile of the multi-stage partitions. Moving each cursor once per stretch publishes the same elements in the same order with the same bound on in-flight elements. |
| Go stage ring | Buffered channel of envelope values; each stage closes an exit channel when it ends, and a shared atomic holds the earliest fault position every stage drains up to | Hand-written atomic-cursor ring with a wake-up channel; one channel message per sub-batch carrying a slice | The channel buffer is allocated once and blocking reuses the runtime's pooled wait records, so it meets `C2` without unsafe code; a hand-written ring would still block on a channel or semaphore to park. Per-batch slices would need a pool of buffers recycled across stages to stay allocation-free. |
| Dirty bitmaps at a Go barrier | Terminal stage merges and clears each stage's bitmap in place, ordered by the barrier's passage and the acknowledgement | Each stage hands over its bitmap and allocates a fresh one (the Rust shape) | In-place merge allocates nothing per barrier, and the barrier protocol already guarantees no stage writes its bitmap between forwarding a barrier and stage 0 resuming. |
| Record named by a Go operator panic | The first record of the panicking `ApplyBatch` call | A verdict sentinel written into `verdicts` before each call; one-record calls throughout; a single-record `Apply` in the Go operator API; relaxing ABI-055 | The `sequence_id` reported on a trap is diagnostic, while the operator index and violation kind are exact. A sentinel reads as a non-`PASS` incoming verdict, so every operator after the first would skip its records under ABI-055. One-record calls cost an interface call and a recover frame per record per operator. A single-record `Apply` moves the batch loop into the host, against Go operators implementing `ApplyBatch` natively. Relaxing ABI-055 changes the ABI of every runtime. `nc-rust` names the exact record because its host owns the default batch loop, which the Go design deliberately does not. |
| Fault reported when several stages fault | The fault with the smallest ingress index, after each stage drains the records that precede the earliest upstream fault | The first fault observed | Observation order depends on thread timing, so `op_index`, `sequence_id`, `violation` and possibly the exit code would vary between runs of one input. |
| Failed stdout write of `savepoint verify` / `inspect` | Exit 74 `NC-E-IO` for a full device or a pipe with no reader; a closed stdout is not an error | Treating a closed stdout as 74 | No runtime's standard library can observe a closed stdout portably: they substitute `/dev/null` or ignore the failed descriptor. |
| `--stop-at-epoch E` when epochs skip | Stop at the first committed epoch `>= E` | Stopping only at an epoch equal to `E` | A stream whose barriers skip `E` would never stop and would run to the end of input. |
| Published package names | `nanocrick` plus `nanocrick-abi`, `nanocrick-core`, `nanocrick-datagen`, each keeping its `nc_*` library name | Publishing as `nc-abi`, `nc-core`, `nc-datagen`; a full rename to `nanocrick_abi`-style library names | Short `nc-` names are generic on a shared registry, and a full rename rewrites every `use` in this repository and in each consumer. Keeping the library names leaves all code unchanged; a dependent changes only its manifest line. |
| A facade crate | `nanocrick` re-exports the ABI and core crates | Users depending on `nanocrick-core` and `nanocrick-abi` directly | One dependency line and one documentation entry point; the split into crates stays an implementation detail that can change behind the facade. |
| `nc-cli` on crates.io | Not published; installed from the repository | Copying `fraud_ops.c` and the C header into the package; a feature that drops `--operator-impl c-ffi` from the published build | The copybooks and the C header are canonical in one place (`libraries/abi/`), and copies inside a package would drift from them; a published CLI without `c-ffi` would differ from the one the conformance matrix checks. |
| Exit codes | sysexits plus stable string codes | Ad-hoc integers | Scripts branch on the class; humans read the code. |
| Writeback of sink appends (`nc-rust`) | Start it after every append (`sync_file_range(SYNC_FILE_RANGE_WRITE)` over the appended range) | Leaving it to the barrier's `fdatasync`; a writer thread per sink | Under Zipf keys about two thirds of the records are emitted, about 22 MB of egress per 250,000-record epoch, and the barrier's `fdatasync` otherwise waits for all of it at once while every stage is paused. Started writeback lets the device take the egress while the stages run. It changes no durability point: a sink is durable only after `sync()`. |
| Phase timers (§5.1) | Process-wide atomic counters behind a runtime switch, which `nc-rust run` sets from `NC_PHASE_TIMERS` | A cargo feature; per-run durations in `RunReport` | Behind a feature the timing code would be left out of the default build and its tests; a switch that costs one relaxed load per timed block keeps it in both. `RunReport` holds the run's counters, whose sum is checked on every exit 0 (`C8`); durations are diagnostics that differ between identical runs. |
| Trigger for testing the top-level panic report | The `fault-inject` point `cli_panic`, which panics inside the command dispatch | A failed stdout write; a debug-build integer-overflow panic; no test | A failed stdout write is an I/O error (exit 74), not a panic. An overflow panic exists only in builds with overflow checks and marks a defect the CLI should not have. Without a trigger the catch would be untested; `fault-inject` builds already exist only for tests. |
| Elixir stages | Plain BEAM processes with credit-based demand of `ring_capacity` elements | GenStage producer-consumers | GenStage is a Hex package; `nc-elixir` builds and tests offline from OTP and the Elixir standard library alone. A credit counter per stage pair bounds in-flight elements exactly as GenStage demand would, in a few lines of `send`/`receive`. |
| Elixir operator exception | Operator trap: exit 70, `NC-E-OPERATOR-TRAP`, `violation = "panic"` | Dead-lettering the record | An exception is the BEAM form of a Tier-1 panic (ABI LLD §9); the operator's slot writes before it cannot be undone, so the run halts as Rust does after `catch_unwind`. |
| Elixir malformed `apply/3` return | `bad_verdict` | A new violation kind | The violation kinds are a closed set (`NC-LIB-ABI-062`); a return without a verdict atom and a wire is a verdict the host cannot read. |
| Elixir directory `fsync` | `:file.open(dir, [:raw, :read, :directory])` and `:file.sync/1` | A Port running `sync -f <dir>` | The `:directory` open mode issues `fsync(2)` on the directory itself, in-process and visible to a syscall trace; `sync -f` syncs the whole file system through an extra OS process per commit. |
| Elixir argument decoding | `+fnl` in the escript's emulator arguments; `main/1` recovers each argument's bytes and the CLI checks UTF-8 | The default UTF-8 decoding; `language: :erlang` escripts receiving charlists | Under UTF-8 decoding the VM represents an undecodable argument as an error tuple that the Mix escript wrapper cannot convert, so the escript dies before `main/1` with no JSON line. Latin-1 decoding is lossless for every byte string, and the check then belongs to the CLI like every other usage rule. An Erlang-language escript would not start Elixir for the CLI's own code. |
| Elixir stdout writes | A raw append-mode open of `/dev/stdout` per result line | The `:standard_io` server | A failed write on the standard I/O server crashes its writer process and logs an error report to stderr, possibly after the JSON line; a raw file write returns `{:error, reason}` to the caller. |
| Elixir fault hooks | Compiled in only under `MIX_ENV` `fault` (escript `nc-elixir-fault`) or `test` | Reading `NC_FAULT_POINT` in every build | Mirrors the Rust `fault-inject` feature: a production build cannot be made to kill itself by its environment. |
| nc-elixir dirty accumulators (`D`, `DA`, `DB`) | `:atomics` word arrays like the private bitmaps, merged and cleared in place | Bignum accumulators (one integer bit per page); a binary rebuilt at every commit | The VM bounds an integer at about `2^22` bits, so bignum accumulators fail near `page_count = 2^22` while `--slots` admits `2^32` (`2^26` pages); a binary rebuilt per commit copies every word at every barrier, while in-place words keep merging and enumeration linear and allocation-free. |
