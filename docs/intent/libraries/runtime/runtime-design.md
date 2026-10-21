---
parent: libraries
prefix: NC-LIB-RT
---

# Runtime — Leaf LLD (`NC-LIB-RT`)

Parent: `docs/intent/libraries/libraries-design.md`
Depends on: `NC-LIB-ABI`, `NC-LIB-STATE`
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

- **Operator chain.** An ordered list `op[0..n)`, all declaring the pipeline's `layout_id` and `profile_id`.
- **Partition.** A list of positive integers summing to `n` that splits the chain into contiguous stages. For the three-operator fraud chain: `3` (one stage), `2,1` (two stages), `1,1,1` (three stages). The topology is the partition; changing it never changes the chain.
- **Stage.** One execution context: a thread (Rust), goroutine (Go) or GenStage process (Elixir). A stage runs its operators on each record in chain order.
- **Rings.** Adjacent stages are joined by a bounded SPSC ring of capacity `ring_capacity` (a power of two). In Elixir, GenStage demand of at most `ring_capacity` events plays this role.
- **Ingress stage.** Stage 0 also reads the source and performs host validation (ABI LLD §5).
- **Terminal stage.** The last stage also owns the egress sink, the DLQ sink and the committer.

**Record envelope inside rings.** Each ring element carries:
- the 128-byte record;
- its `ingress_index` (u64);
- a `fate` byte: `LIVE`, `DEAD(reason, stage)`, `DONE_EMIT` or `DONE_DROP`.

When a record is dead-lettered or dropped at any stage, it keeps flowing as a tombstone through the remaining stages, which skip their operators. Only the terminal stage writes egress and DLQ, in ingress order. This makes egress and DLQ ordering a single in-order stream with no re-sequencer, whatever the stage where a record left the chain.

## 3. Determinism rule for split topologies

- Each operator writes only its owned slot bytes and `op_scratch` bytes, and reads only slot bytes it owns.
- Information that one operator needs from another travels in the record's `op_scratch`, carrying the earlier operator's as-of-this-record result.
- Because the owned sets are disjoint, stage threads never write the same byte. Because reads stay within owned bytes, no operator can observe another operator's state from a later record.
- Result: every partition produces identical slot, egress and DLQ bytes.

**Build-time checks** (pipeline construction fails on violation):
- owned slot masks pairwise disjoint → `NC-E-OWNERSHIP-OVERLAP`;
- owned scratch masks pairwise disjoint, and operator k owns only scratch byte k → `NC-E-OWNERSHIP-OVERLAP`;
- partition sums to `n` with no zero entries → `NC-E-PARTITION`;
- ABI, layout and profile match → `NC-E-ABI-MISMATCH` / `NC-E-PROFILE-MISMATCH`;
- **Elixir only:** an operator owning part of an 8-byte word that another operator also partly owns must declare `STICKY_ONLY` (§6.3: every byte this operator owns that shares an 8-byte word with another operator's owned byte is a sticky `0→1` flag) → `NC-E-OWNERSHIP-OVERLAP`.

**Runtime check** (`--verify-ownership`, on in conformance runs and off in benchmarks):
- the host snapshots the slot and record before each operator call and compares afterwards;
- a write outside the owned masks restores that operator's slot snapshot, restores the original ingress record bytes (with only `dlq_stage` and `dlq_reason` written per `abi-design.md` §6), and dead-letters the record with `OPERATOR_PROTOCOL`.

## 4. Barriers, ticks, end of input

- **CHECKPOINT (`0xFF`):**
  1. Stage 0 validates it, forwards it, then pulls nothing more until the committer signals completion.
  2. Each later stage, on receiving it, forwards it and waits for the same signal.
  3. When the terminal stage receives it, every earlier record is fully processed and every stage is idle. The committer then:
     - pushes and syncs egress, then DLQ;
     - merges dirty bitmaps;
     - commits (state LLD §5) with `ingress_record_offset = ingress_index + 1`;
     - signals completion.
  4. If `stop_at_epoch` equals the epoch, every stage exits and the process returns success.
- **Hard batch boundary.** A CHECKPOINT always ends the current batch, including under M5 radix partitioning or sharding. No record after a barrier is processed before the barrier commits.
- **TICK (`0xFC`):** In pipelines without a tick handler (v1 default), forwarded through the stage rings without calling operators and counted in `ingress_index`. `[D]` When a tick handler hook (`on_tick(tick_id, timestamp_ns, &StateTable)`) is registered on the pipeline (used by `NC-ZOO`), all stages drain prior records up to the `TICK`, the tick handler runs deterministically over the state table (and may emit `AudioEventRecord`s or v2 output records), and stages then resume.
- **END_OF_STREAM (`0xFE`) or end of input:** drain, push and sync egress and DLQ, stop. No commit. Records after an END_OF_STREAM are not read.
- **Trailing partial record** (input length not a multiple of 128): drain, sync, fail with `NC-E-INPUT-TRUNCATED`. No commit.

## 5. Sources and sinks

- **File source:**
  - reads whole records into 64-byte-aligned batch buffers of `batch_size` records;
  - `seek(i)` positions at byte `i × 128`;
  - a short read that leaves a partial record at end of file is the truncation error above, never a silently shortened batch.
- **File sink** (egress and DLQ):
  - appends whole records;
  - `sync()` issues `fdatasync` and returns the durable record count;
  - `truncate(n)` sets the length to `n × 128`.
- **M5 options** (flag-gated, behavior-preserving): `O_DIRECT` ingress, io_uring with registered buffers, non-temporal sink copies.

## 6. Public API

### 6.1 Rust (`nc-abi`: `no_std` + `bytemuck`; `nc-core`: std)

```rust
// nc-abi
#[repr(C, align(64))] #[derive(Clone, Copy, Pod, Zeroable, PartialEq, Eq, Debug)]
pub struct WireRecord { pub sequence_id: u64, pub timestamp_ns: u64, pub domain_id: u32,
    pub category_code: u16, pub status_flag: u8, pub layout_id: u8, pub primary_value: i64,
    pub secondary_value: u64, pub record_crc32: u32, pub record_flags: u8, pub dlq_stage: u8,
    pub dlq_reason: u16, pub op_scratch: [u8; 16], pub payload: [u8; 64] }
#[repr(C, align(64))] #[derive(Clone, Copy, Pod, Zeroable)] pub struct StateSlot { pub bytes: [u8; 64] }
#[repr(C)] #[derive(Clone, Copy, Pod, Zeroable)] pub struct AccountState { /* NCSTATE profile 1 */ }
#[repr(C, align(64))] #[derive(Clone, Copy, Pod, Zeroable)] pub struct SavepointHeader { /* NCSVPT */ }
pub enum Status { Normal = 0x01, Alert = 0x02, Poison = 0xEE, Tick = 0xFC, EndOfStream = 0xFE, Checkpoint = 0xFF }
pub enum Layout { Control = 0, FraudAuth = 1, LobOrder = 2, EcsCommand = 3, ClearingAuth = 4, ClearingSettle = 5 }
pub enum Profile { Account = 1, Entity = 2 }
pub enum DlqReason { PoisonMarked = 1, /* … */ OperatorProtocol = 13 }

// nc-core
pub enum Verdict { Pass = 0, Emit = 1, Drop = 2, Reject = 3 }
pub struct Algebra { pub associative: bool, pub commutative: bool, pub sticky_only: bool }
pub struct OpInfo { pub name: &'static str, pub layout: Layout, pub profile: Profile,
                    pub owned_slot_bytes: u64, pub owned_scratch_bytes: u32, pub algebra: Algebra }
#[repr(C)] #[derive(Clone, Copy, Pod, Zeroable)]
pub struct OpCtx { pub epoch_id: u64, pub op_index: u32, pub op_count: u32, pub abi_version: u32, pub _reserved: u32 }

pub trait Operator: Send + 'static {
    fn info(&self) -> OpInfo;
    fn apply(&mut self, ctx: &OpCtx, rec: &mut WireRecord, slot: SlotRef<'_>) -> Verdict;
    fn apply_batch(&mut self, ctx: &OpCtx, recs: &mut [WireRecord], state: &StateTable,
                   verdicts: &mut [Verdict]) { /* default: in-order loop over apply */ }
}
pub struct StateTable;                 // shared across stage threads; Sync
impl StateTable { pub fn slot(&self, domain_id: u32) -> SlotRef<'_>; pub fn prefetch(&self, domain_id: u32); pub fn len(&self) -> u64; }
pub struct SlotRef<'a>;                // Copy; field-granular raw access, never &mut StateSlot
impl<'a> SlotRef<'a> { pub fn account(self) -> AccountRef<'a>; pub fn snapshot(self) -> StateSlot; }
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
    pub fn stop_at_epoch(self, epoch: u64) -> Self; pub fn build(self) -> Result<Pipeline, NcError>;
}
pub struct RunReport { pub records_in: u64, pub records_out: u64, pub records_dlq: u64,
                       pub epochs_committed: u64, pub last_epoch: u64, pub stop: StopReason }
pub enum StopReason { EndOfInput, EndOfStream, StopAtEpoch(u64) }
pub mod savepoint { pub fn verify(file: &Path) -> Result<SavepointHeader, NcError>;
                    pub fn select(base: &Path, expect: &Expect) -> Result<Option<Restored>, NcError>;
                    pub fn export(base: &Path, out: &Path) -> Result<SavepointHeader, NcError>;
                    pub fn merkle_root(slots: &[u8]) -> [u8; 32]; }
```

`SlotRef` exists because stage threads share the slot table. Writes go through raw-pointer field setters (`addr_of_mut!(...).write`), never through `&mut StateSlot`; two `&mut` references to the same slot from two threads would be undefined behavior even when the threads write disjoint fields. Debug builds assert each setter's bytes lie in the caller's owned mask.

### 6.2 Go (`nanocrick/nc`)

```go
type WireRecord struct { SequenceID, TimestampNs uint64; DomainID uint32; CategoryCode uint16
    StatusFlag, LayoutID uint8; PrimaryValue int64; SecondaryValue uint64; RecordCRC32 uint32
    RecordFlags, DLQStage uint8; DLQReason uint16; OpScratch [16]byte; Payload [64]byte }
type AccountState struct { TotalSpendCents int64; TxCount, LastTimestampNs, LastGeoHash uint64
    RiskFlags [8]byte; _ [24]byte }
type Verdict uint8 // Pass, Emit, Drop, Reject
type OpInfo struct { Name string; Layout uint8; Profile uint16; OwnedSlotBytes uint64
    OwnedScratchBytes uint32; Associative, Commutative, StickyOnly bool }
type OpCtx struct { EpochID uint64; OpIndex, OpCount, ABIVersion, Reserved uint32 }
type Operator interface {
    Info() OpInfo
    ApplyBatch(ctx *OpCtx, recs []WireRecord, state *StateTable, verdicts []Verdict) // in index order
}
func (t *StateTable) Account(domainID uint32) *AccountState
type Source interface { Pull(buf []WireRecord) (int, error); Seek(recordIndex uint64) error; LenRecords() (uint64, bool) }
type Sink interface { Push(recs []WireRecord) error; Sync() (uint64, error); Truncate(n uint64) error; LenRecords() (uint64, error) }
type Config struct { In, Out, DLQ, Savepoint string; SlotCount uint64; Profile uint16; Layout uint8
    Partition []int; BatchSize, RingCapacity int; StopAtEpoch uint64 }
func Run(cfg Config, ops []Operator) (RunReport, error) // error is *nc.Error{Code, ExitCode, Detail}
```

- Concurrent writes from different goroutines to different fields of one struct do not race under the Go memory model, so `*AccountState` is safe under the ownership rule.
- Go operators implement `ApplyBatch` natively. A cgo call per record would cost more than the operator itself.

### 6.3 Elixir (`Nanocrick`)

```elixir
defmodule Nanocrick.Operator do
  @type verdict :: :pass | :emit | :drop | :reject
  @callback info() :: Nanocrick.OpInfo.t()
  @callback apply(Nanocrick.OpCtx.t(), Nanocrick.Wire.t(), Nanocrick.Slot.t()) :: {verdict(), Nanocrick.Wire.t()}
end
# Nanocrick.Wire.t  — struct decoded from the 128-byte binary by Nanocrick.ABI.decode_wire/1
# Nanocrick.Slot.t  — {atomics_ref, base_word}; 8 unsigned 64-bit words per slot
# Nanocrick.State   — get_u64/2, get_i64/2, put_u64/3, put_i64/3 (word-granular),
#                     set_flag/2 (sticky 0->1 byte via :atomics.add on its word)
# Nanocrick.Pipeline.run(config :: keyword()) :: {:ok, Nanocrick.RunReport.t()} | {:error, Nanocrick.Error.t()}
```

- **Live state** is an `:atomics` array of `slot_count × 8` unsigned words. Signed fields are stored as their two's-complement bit pattern. Every arithmetic result is masked with `band(x, 0xFFFF_FFFF_FFFF_FFFF)` before conversion; signed reads convert values `≥ 2^63` by subtracting `2^64`.
- **Division:** `div/2` (truncates toward zero), never `Integer.floor_div/2`.
- **Byte-level ownership.** `:atomics` writes whole words. `STICKY_ONLY` (`NC_ALG_STICKY_ONLY`) means every byte this operator owns that shares an 8-byte word with another operator's owned byte is a sticky `0→1` flag, updated via `:atomics.add(ref, word, 1 <<< (8 × byte))` (`set_flag/2`). It makes no claim about the operator's other fields in unshared words. This is safe because only the owner touches that byte and it changes at most once.

## 7. CLI contract (all three runtimes)

```
nc-<rt> run   --in PATH --out PATH --dlq PATH --savepoint BASE
              --profile account --layout fraud_auth --slots N
              --operators fraud.spend,fraud.velocity,fraud.geo
              --partition 3 | 2,1 | 1,1,1      (alias: --topology-stages 1|2|3 → 3 | 2,1 | 1,1,1)
              [--operator-impl native|c-ffi]   (nc-rust: default native; c-ffi invokes Tier-1 C ABI nc_op_*)
              [--batch 4096] [--ring 1024] [--stop-at-epoch E] [--verify-ownership]
nc-rust savepoint verify FILE
nc-rust savepoint export BASE --out FILE
nc-rust savepoint inspect FILE      # header as JSON
```

On every exit, the runtime writes one JSON line to stderr: `{"code","records_in","records_out","records_dlq","epochs_committed","last_epoch","stop","elapsed_ns"}`. `records_in` counts every consumed record including control records (`TICK`, `CHECKPOINT`, and `END_OF_STREAM`), and excludes the barrier record re-read during restore verification (`state-design.md` §6 step 7). On normal stops (`NC-OK`), `"stop"` is one of `"end_of_input" | "end_of_stream" | "stop_at_epoch"`. Elapsed time appears only there, never in any file.

| Exit | Meaning | Error codes |
|---|---|---|
| 0 | Success: end of input, END_OF_STREAM, or `--stop-at-epoch` reached | `NC-OK` |
| 64 | Usage | `NC-E-USAGE` |
| 65 | Data | `NC-E-INPUT-TRUNCATED`, `NC-E-INPUT-MISMATCH`, `NC-E-OUTPUT-SHORT`, `NC-E-SAVEPOINT-INVALID` |
| 66 | Input missing | `NC-E-INPUT-MISSING` |
| 70 | Internal invariant broken (a bug) | `NC-E-INVARIANT` |
| 74 | I/O | `NC-E-IO` |
| 78 | Configuration | `NC-E-SAVEPOINT-CONFIG`, `NC-E-ABI-MISMATCH`, `NC-E-PROFILE-MISMATCH`, `NC-E-OWNERSHIP-OVERLAP`, `NC-E-PARTITION` |

## 8. Characteristics

Each is testable. Throughput and latency figures are not characteristics; they live in `gym/fraud-velocity/RESULTS.md`.

| # | Characteristic | Test |
|---|---|---|
| C1 | Egress, DLQ and export bytes are identical across runtime × partition × batch size {1, 7, 4096} × ring capacity {2, 1024} | Conformance matrix on golden fixtures |
| C2 | Zero heap allocations per record in steady state (Rust, Go) | Rust: counting global allocator over 10⁶ records after warm-up = 0. Go: `testing.AllocsPerRun` = 0 for `ApplyBatch` and the stage loop |
| C3 | Bounded memory: peak RSS ≤ `slot_count × 64 + stages × ring_capacity × 160 + batch_size × 128 × 2 + 32 MiB` | Peak RSS at 10⁶ and 10⁷ records differs by < 4 MiB |
| C4 | Restore reads no ingress record before the cursor except the verified barrier | Instrumented source counts records read before the first processed record = 1 |
| C5 | Commit writes exactly the state LLD §8 byte formula | Counting sink wrapper |
| C6 | Crash at any point, then restart, yields the uninterrupted run's bytes | Conformance kill-9 test at random points, including during commit |
| C7 | A dead-lettered record never changes state | Fixture: identical exports with and without injected bad records |
| C8 | Every consumed record (including control records and `END_OF_STREAM`, excluding the barrier re-read at restore) is counted once in `records_in == records_out + records_dlq + dropped + control` | Report arithmetic check |

## 9. Decisions & Alternatives

| Decision | Chosen | Rejected | Why |
|---|---|---|---|
| Topology model | Contiguous partition of one operator chain | Arbitrary DAG per topology | The chain is the semantic unit, so topology changes provably preserve output. DAG fan-out and fan-in are v2. |
| Ordering | In-order SPSC chain with tombstones; terminal stage writes all outputs | Re-sequencer keyed on `sequence_id` | `sequence_id` may have gaps or be malformed; `ingress_index` is dense by construction. |
| Barrier alignment | Blocking: stages pause after forwarding | Asynchronous per-stage snapshots of owned fields | Simple and obviously correct; the pause lasts ring depth plus commit time. Asynchronous snapshots are an M5 candidate. |
| Who writes the DLQ | Terminal stage only | Whichever stage detects the fault | A single writer keeps DLQ order equal to ingress order. |
| Rust slot access | `SlotRef` raw field setters | `&mut StateSlot` | Avoids aliasing UB across stage threads. |
| Exit codes | sysexits plus stable string codes | Ad-hoc integers | Scripts branch on the class; humans read the code. |
