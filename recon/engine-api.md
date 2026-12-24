# nanocrick engine API: reconnaissance for the card-year workload

Source: `~/projects/nanocrick-main` at `58b6b62` (main), read 2026-12-23. Nothing was compiled or run.
Labels: **[code]** read in source; **[spec]** stated in a doc or EARS line; **[inference]** my conclusion, not tested.

Path shorthand:

| Short | Path |
|---|---|
| `mod.rs` | `crates/nanocrick-core/src/pipeline/mod.rs` |
| `exec.rs` | `crates/nanocrick-core/src/pipeline/exec.rs` |
| `io.rs` | `crates/nanocrick-core/src/pipeline/io.rs` |
| `savepoint.rs`, `state.rs`, `validate.rs`, `forms.rs`, `restore.rs`, `cadence.rs` | `crates/nanocrick-core/src/` |
| `abi lib.rs` | `crates/nanocrick-abi/src/lib.rs` |
| `abi-design`, `state-design`, `runtime-design` | `docs/intent/core/{abi,state,runtime}/*-design.md` |

## 0. Read this first: five facts that shape the design

1. **Egress cannot carry a decision.** An emitted record is the input record with `status_flag = 0x02`, scratch zeroed, CRC recomputed (`forms.rs:16-24`). No response code, balance or approval id computed by an operator reaches egress. Emit/not-emit is the only output bit per record.
2. **One input record gives 0 or 1 egress records, never more.** Record emission is Operator ABI v2, deferred `[D]` (NC-CORE-ABI-057, `abi-design:252`). A tick handler cannot emit either (`runtime-design:106`).
3. **One record touches one slot: its own `domain_id`.** An operator gets a `SlotRef` to that slot only. Only a tick handler legally sees the whole table.
4. **Byte ownership is per table, not per entity kind.** Masks are fixed per operator for every slot (`mod.rs:693-697`). With accounts, cards and holds in one table, two operators must own disjoint byte offsets across all kinds.
5. **One table, one profile, one layout per pipeline** (`abi-design:152`, `runtime-design:26`). Several entity kinds share it by id range and a kind byte.

Section 11 lists ways around 1 to 3 and what each costs.

## 1. WireRecord, validation, DLQ

### Byte map
`abi-design:55-70`; Rust struct `abi lib.rs:146-177` (`#[repr(C, align(64))]`, Pod, 128 bytes).

| Off | Type | Field | Under an application layout |
|---|---|---|---|
| 0 | u64 | `sequence_id` | envelope; CHECKPOINT: epoch id; TICK: tick id |
| 8 | u64 | `timestamp_ns` | envelope; event time, never checked by the host |
| 16 | u32 | `domain_id` | envelope; slot index |
| 20 | u16 | `category_code` | **application** |
| 22 | u8 | `status_flag` | envelope |
| 23 | u8 | `layout_id` | envelope |
| 24 | i64 | `primary_value` | **application** |
| 32 | u64 | `secondary_value` | **application** |
| 40 | u32 | `record_crc32` | envelope |
| 44 | u8 | `record_flags` (bit 0 `CRC_PRESENT`, rest zero) | envelope |
| 45 | u8 | `dlq_op_index` | envelope, zero on ingress |
| 46 | u16 | `dlq_reason` | envelope, zero on ingress |
| 48 | [u8;16] | `op_scratch` | envelope, zero on ingress; byte k belongs to operator k |
| 64 | [u8;64] | `payload` | **application**, opaque to the host |

So the application has 18 envelope bytes plus 64 payload bytes. Layout ids: application `0x80..=0xFF`; `6..=0x7F` reserved (`abi-design:147`; NC-CORE-ABI-070/072/073/077). Ids already used here: `0x80` (quickstart; also tally, `conformance/runner/src/cell.rs:224`), `0x90` (ants), `0x91` (petri).

Payload accessors (`abi lib.rs:198-234`), panic past byte 63:
```rust
pub fn payload_u32(&self, offset: usize) -> u32;           // u8,i8,u16,i16,u32,i32,u64,i64
pub fn set_payload_u32(&mut self, offset: usize, v: u32);  // for building records only
pub fn payload_view<T: Pod>(&self) -> T;                   // size_of::<T>() must be 64
pub fn set_payload_view<T: Pod>(&mut self, view: &T);
```

### Status codes (`abi-design:76-87`)
`0x01` NORMAL, `0x02` ALERT (egress only), `0xEE` POISON, `0xFC` TICK, `0xFE` END_OF_STREAM, `0xFF` CHECKPOINT. Control records need layout, domain, category, primary, secondary and payload all zero; `timestamp_ns` is free.

### Ordered validation (`validate.rs:51-96`; NC-CORE-ABI-020..030)
1. CRC present and wrong: `CRC_MISMATCH` 4
2. Status: `UNEXPECTED_STATUS` 3, `POISON_MARKED` 1, `UNKNOWN_STATUS` 2
3. Reserved flags, DLQ fields or scratch non-zero: `RESERVED_NONZERO` 5
4. Control: `MALFORMED_CONTROL` 10; CHECKPOINT with `sequence_id <=` last committed epoch: `BARRIER_REGRESSION` 9
5. Data: `UNKNOWN_LAYOUT` 6, `LAYOUT_MISMATCH` 7, `DOMAIN_OUT_OF_RANGE` 8
6. First operator returns `REJECT`: `OPERATOR_REJECT` 11

12, 13 and 14 are reserved and not produced today. The host never checks sequence order, duplicates or timestamps.

### Dead-lettering from an application operator
- Only the operator at index 0, by returning `REJECT`, before writing any slot or scratch byte (NC-CORE-ABI-053).
- The reason is always 11. **No application reason code is possible**: `exec.rs:289-292` hard-codes `dlq_record(&e.rec, 0, dlq::OPERATOR_REJECT)`.
- `REJECT` from a later operator is fatal, exit 70 (NC-CORE-ABI-054).
- Therefore a business decline is not a DLQ case. Use DLQ for malformed input and re-derive the cause from the record.

A DLQ record is the byte-exact original except bytes 45..47, CRC not recomputed (`forms.rs:7-12`; NC-CORE-ABI-031).

## 2. StateSlot

- `pub struct StateSlot { pub bytes: [u8; 64] }`, 64-byte aligned (`abi lib.rs:425-430`).
- Under an application profile (`0x8000..=0xFFFF`) **all 64 bytes are the application's**; the library owns none (`abi-design:198`). Ids in use: `0x8000` (quickstart, tally), `0x8010` (ants), `0x8011` (petri).
- `slot_count` in `1..=2^32` (`mod.rs:632-635`). Live memory is `slot_count * 64`, rounded to 4 KiB. Restore also reads both images fully into memory (`savepoint.rs:505-513`), so peak at restart is about 3 times the state **[inference]**.
- `domain_id` is a dense index: slot = `base + domain_id * 64` (`state.rs:55-59`). No hash, no key directory (NC-CORE-STATE-041 is `[D]`). `domain_id >= slot_count` gives DLQ reason 8.
- Can a record touch more than one slot? **Not through `apply`**: `SlotRef`'s table is private (`mod.rs:84-89`).
- **Loophole [code]:** `Operator::apply_batch` receives `&StateTable`, and `StateTable::slot(id)` is public (`state.rs:129`), so an overriding operator can reach any slot. This breaks the purity contract (`abi-design:235-240`: touches only `rec`, `slot`), and the write **is not marked dirty**: `exec.rs:187` marks only the record's own page. The savepoint would verify and still differ from live state unless the operator calls `mark_all_dirty()`. `--verify-ownership` looks only at the record's own slot (`exec.rs:217-222, 260-266`), so it would not notice.
- Multi-slot entities, several tables per pipeline: none. The order-book leaf `docs/intent/gym/lob-matcher/lob-matcher-design.md` offers no solution: its "order-slab state profile" is still to be defined and it waits on ABI v2 (lines 13, 17).

Precedent for mixed kinds in one table: ants keeps a `WorldSlot` at slot 0 and `AntSlot`s elsewhere, with one operator owning `u64::MAX` and dispatching on `category_code` (`zoo/ants/src/slots.rs:31-74`, `zoo/ants/src/command.rs:25-100`).

## 3. Operator API

`mod.rs:322-348`, `mod.rs:64-80`:
```rust
pub trait Operator: Send + 'static {
    fn info(&self) -> OpInfo;
    fn apply(&mut self, ctx: &OpCtx, rec: &mut WireRecord, slot: SlotRef<'_>) -> Verdict;
    fn apply_batch(&mut self, ctx: &OpCtx, recs: &mut [WireRecord], state: &StateTable,
                   verdicts: &mut [Verdict]) -> usize { /* default loop over apply */ }
}
pub struct OpInfo { pub name: &'static str, pub abi_version: u32, pub layout_id: u8, pub profile_id: u16,
    pub owned_slot_bytes: u64, pub owned_scratch_bytes: u32, pub algebra: Algebra }
pub struct OpCtx { pub epoch_id: u64, pub op_index: u32, pub op_count: u32, pub abi_version: u32, pub _reserved: u32 }
pub type Verdict = u8;  // PASS 0, EMIT 1, DROP 2, REJECT 3
```
No closure form exists for operators (there is one for tick handlers).

**Reads and writes.** Read any record byte, including earlier operators' scratch bytes. Read only owned slot bytes. Write owned slot bytes and `op_scratch[k]` where k is the operator's index.

`SlotRef` (`mod.rs:91-256`): `get_/set_{u8,i8,u16,i16,u32,i32,u64,i64}(offset)`, `load::<T>()`, `store(&T)`, `update(|t: &mut T| ...)`, `with_owned(mask)`, `owned()`.

**Enforcement**

| Check | When |
|---|---|
| Slot masks disjoint; scratch only byte k; chain at most 16 | `build()`, exit 78 (`mod.rs:685-698`, NC-CORE-RT-001) |
| Field runs past byte 63 | panic in every build (NC-CORE-RT-037) |
| Slot access outside the mask | panic in **debug builds only** (NC-CORE-RT-038) |
| Writes outside the mask | `verify_ownership(true)`, exit 70; weaker with several stages (NC-CORE-RT-013) |
| Reads outside the mask in release | **never detected** (`runtime-design:252`) |

**Verdicts**

| Verdict | Legal at | Effect |
|---|---|---|
| PASS | any | next operator; after the last one, dropped and counted |
| EMIT | last operator only | one egress record |
| DROP | any | chain stops, state writes kept, later operators skip it |
| REJECT | index 0 only | DLQ 11 |

A misplaced or unknown verdict is fatal: exit 70, no commit.

**One operator tells later ones something through one scratch byte.** That is the only in-record channel: an approve/decline code fits, an amount does not.

**Rewriting the record.** Forbidden (`abi-design:118`), but in release without `verify_ownership` it is **not prevented**: `exec.rs:283-288` copies the whole working record forward and into egress. Rewriting `domain_id` is worse: the next operator in the same stage uses the new id (`mod.rs:339`) on a page nobody marked dirty.

## 4. Building and running

Yes, the engine embeds as a library; depend on `nanocrick` alone. `nc-rust` **cannot** run your operators: it knows only the fraud and tally chains (`runtime-design:296`). Its `savepoint verify|export|inspect` commands work on any profile.

Builder (`mod.rs:546-720`), each method takes and returns `Self`:
```rust
.source(impl Source + 'static) .sink(impl Sink + 'static) .dlq(impl Sink + 'static)
.savepoint(impl AsRef<Path>)          // BASE: files BASE.a and BASE.b, not a directory
.operators(Vec<Box<dyn Operator>>) .partition(&[usize])    // default: one stage
.profile(u16) .layout(u8) .slot_count(u64)
.batch_size(usize)                    // default 4096, 1..=2^20
.ring_capacity(usize)                 // default 1024, power of two <= 2^20
.stop_at_epoch(u64) .verify_ownership(bool)
.storage(S) where S: Storage + Send + 'static   // default FsStorage
.tick_handler(impl TickHandler)
.build() -> Result<Pipeline, NcError>;   Pipeline::run(self) -> Result<RunReport, NcError>
```
Quickstart's version is `crates/nanocrick/examples/quickstart.rs:91-103`.

**Files.** Ingress, egress and DLQ are flat arrays of 128-byte records, no header.
`FileSource::open(&Path)` fixes the length at open, so it does not follow a growing file (`io.rs:43-54`). `FileSink::open(&Path)` appends; `open_lazy` creates the file only at restore.

**CHECKPOINTs come from the ingress stream.** The engine never invents one. Either the generator writes them, a custom `Source` returns them, or `cadence::BarrierInjector` writes them into the ingress log (`cadence.rs:85-145`; clock-driven, so not reproducible by seed). EOF and END_OF_STREAM **never commit** (NC-CORE-STATE-024): end every fixture with CHECKPOINT then END_OF_STREAM, or egress runs ahead of the final savepoint while the run still exits 0.

**Commit order** (`exec.rs:499-526`): push and `fdatasync` egress, then DLQ; merge dirty bitmaps; write the older image; header last.

**Resume.** Call the same `build().run()` again. In order (`exec.rs:687-713`):
1. Delete stale `.tmp`, validate both images, pick the greatest valid epoch, compare `slot_count` and `profile_id`, load.
2. Check the ingress record at `ingress_record_offset - 1` is the CHECKPOINT of that epoch; seek to the offset.
3. Truncate egress and DLQ to the committed offsets (`restore.rs:55-66`).
4. `Source::restore_sidecar(slab_write_offset)`.
5. Process from the record after the barrier.

If **neither image exists** it is a fresh start and both sinks are truncated to 0. If one exists and none is valid: exit 65, sinks untouched.

**Exit codes** (`crates/nanocrick-core/src/lib.rs:36-47`, field `NcError.exit_code`; your binary must exit with it itself): 0 ok; 64 usage; 65 truncated or mismatched input, short sink, invalid savepoint; 66 input missing; 70 invariant, operator protocol, operator panic, tick panic; 74 I/O; 78 configuration.

**Source** (`mod.rs:376-400`):
```rust
pub trait Source: Send {
    fn pull(&mut self, buf: &mut [WireRecord]) -> Result<usize, NcError>;  // 0 = end of input
    fn seek(&mut self, record_index: u64) -> Result<(), NcError>;
    fn len_records(&self) -> Option<u64>;
    fn sidecar_offset(&self) -> u64 { 0 }
    fn restore_sidecar(&mut self, committed: u64) -> Result<(), NcError> { Ok(()) }
}
```
The sidecar is an append-only file whose length is committed in the savepoint header. A source that overrides `sidecar_offset` must return nothing after a CHECKPOINT in the same `pull` (NC-CORE-RT-074).

**Sink** (`mod.rs:403-412`): `push(&[WireRecord])`, `sync() -> u64`, `truncate(u64)`, `len_records() -> u64`. A custom sink sees the egress form, after scratch is zeroed.

**Storage** (`savepoint.rs:690-719`): `open, exists, len, set_len, write_at, read_at, sync_data, start_writeback, rename, sync_dir, remove`. It covers savepoint files only, not source or sinks.

## 5. TICK

- A record with status `0xFC`; `sequence_id` is the tick id. Whoever writes the ingress emits it, never the engine.
- Without a handler it is counted and ignored (NC-CORE-RT-024).

`mod.rs:357-369`:
```rust
pub trait TickHandler: Send + 'static {
    fn on_tick(&mut self, tick_id: u64, timestamp_ns: u64, state: &StateTable);
}   // also implemented for FnMut(u64, u64, &StateTable) + Send + 'static
```
- Runs once per TICK on the terminal stage, after all stages drain; nothing later runs until it returns (NC-CORE-RT-027).
- Reads and writes the **whole table**; masks do not apply. Use `state.slot(id)`, `read_slot`, `write_slot`, `as_bytes`, `load`.
- **Cannot emit** egress or DLQ records.
- Determinism, NC-CORE-RT-083: writes are a function only of tick id, timestamp, table bytes at the call, and snapshots the handler itself took. Any index kept between calls must equal a rebuild from the table. Continuity belongs in slot bytes.
- Allocation: NC-CORE-RT-033 exempts TICK handling and commits. `runtime-design:105` still lists no allocation in the purity contract the handler follows; ants and petri allocate up front.
- Panic, including divide by zero: exit 70 `NC-E-INVARIANT`, no commit (NC-CORE-RT-028/078).

**The whole table is marked dirty after every handler call**, even one that wrote nothing (`exec.rs:538-539`):
```rust
// The handler's writes bypass every private dirty bitmap.
state.mark_all_dirty();
```
The next commit folds that into **both** images (`savepoint.rs:908-915`), so that commit and the following one each write every page and rehash every chunk. The flag is a boolean, so many ticks in one epoch cost the same as one.

Bytes per full commit = `4096 + align4096(64N) + align4096(32 * ceil(N/1024))`:

| N slots | Bytes per commit |
|---|---|
| 10,000 | 651,264 |
| 100,000 | 6,410,240 |
| 250,000 | 16,015,360 |
| 1,000,000 | 64,036,864 |
| 4,000,000 | 256,131,072 |

Time, rough: `gym/fraud-velocity/RESULTS.md` (uniform keys, 1M slots, 250,000 records per epoch, WSL2) gives hash 25.8 + write 35.2 + sync 192.5 ns per record, about 63 ms per near-full commit. At daily ticks and daily checkpoints that is about 23 s for 1M slots over a year **[inference]**.

## 6. Slack bytes and refactors

- Mechanism: reserve bytes in the profile. Later, add an operator whose `owned_slot_bytes` covers them, and run on the same savepoint base. There is **no API call**. Restore compares only `slot_count` and `profile_id` (`savepoint.rs:852`).
- The new operator reads zero there until it writes, provided nothing, a tick handler included, wrote them earlier.
- Specs: NC-CORE-STATE-069, 070, 072 (072 is worded for ACCOUNT; the code is profile-agnostic); NC-CORE-RT-070, 071.
- Tests: `crates/nanocrick-core/tests/topology.rs:232` (claim reads zero), `:259` (repartition gives identical outputs), `:167`, `:194`.
- Example: `fraud.slack` owns bytes 40..47 (`gym/fraud-velocity/src/slack.rs:17-35`), checked by `slack_check` in `gym/fraud-velocity/src/upgrade.rs` (NC-GYM-FRAUD-018..024). A tick-handler version is the ants hot-swap (`zoo/ants/src/zoo.rs:169-185`).
- Position matters: only the last operator may EMIT and only index 0 may REJECT, so a new operator goes in the middle. That shifts later operators' indexes and so their scratch bytes.
- **`slot_count` cannot change** across a restore (exit 78). Size every id range for the full year up front.
- Changing the meaning of existing bytes needs a new profile id. The `Migrations` registry handles library layout versions only, and `PipelineBuilder` does not expose it (`savepoint.rs:820-822`).

## 7. `savepoint export`

- `nanocrick::savepoint::export(base: &Path, out: &Path) -> Result<SavepointHeader, NcError>` (`savepoint.rs:544`), or `nc-rust savepoint export BASE --out FILE`.
- Writes the exact bytes of the valid image with the greatest epoch: header page, slots, Merkle trailer. It goes through `FILE.tmp`, `fdatasync`, full validation, rename.
- Compare two runs by comparing (egress, DLQ, export) byte for byte or by SHA-256. Do not compare `BASE.a`/`BASE.b`: which file holds which epoch depends on restore history (`state-design:142`).
- The header holds no clock, host or topology, so equal runs give equal exports. It does include the cursors, epoch and `barrier_timestamp_ns`.
- `savepoint::verify(file)` returns the header; slot k is at file offset `4096 + 64k`.

A digest for the "same digest after kills" goal: SHA-256 over egress, DLQ and export.

## 8. Constraints that will bite

- **64 bytes per slot**, and masks cut across entity kinds.
- **One slot per record**, so account, card, merchant and hold cannot be updated atomically by one record.
- **Arithmetic.** NC-CORE-RT-030 requires wrapping semantics, NC-CORE-RT-076 truncating division. Plain `+` panics in debug (exit 70) and wraps in release, since the workspace sets no `overflow-checks`. For money, use `checked_add` or `overflowing_add` and turn overflow into an explicit outcome: `REJECT` at index 0 before any write, or a sticky slot flag. The engine reports nothing itself **[inference: allowed, since the stored result stays deterministic]**.
- **No floating point** (`abi-design:236`): interest needs scaled integers and a written rounding rule.
- **Zero allocation** per data record after warm-up. A test must count it for your chain; `crates/nanocrick-core/tests/alloc.rs` covers only its own.
- **Ordering.** Egress and DLQ are in strict ingress order (NC-CORE-RT-012). Processing order is ingress order, not timestamp order; there are no watermarks or timers. Late clearing and hold expiry are the application's problem.
- **Operator-major batches.** Within a batch, operator 0 has handled later records before operator 1 sees the first. Only owned-byte reads and scratch are safe.
- **No clock.** Use `rec.timestamp_ns` or the tick's timestamp. `OpCtx.epoch_id` is the last committed epoch; a decision that uses it depends on checkpoint placement.
- **No deduplication.** Retries, repeated advices and duplicate clearing need state you design.
- **Operators hold no mutable state** between records: it is not in the savepoint and is lost on restart.
- **Egress past the last commit is provisional**: a restart truncates and rewrites it, identically if the chain is deterministic.

## 9. Skeleton (not compiled)

Modelled on `crates/nanocrick/examples/quickstart.rs`, `gym/fraud-velocity/src/slack.rs`, `zoo/ants/src/command.rs` and `crates/nanocrick-core/tests/tick_handler.rs`.

```rust
use nanocrick::abi::NC_ABI_VERSION;
use nanocrick::prelude::*;
use std::path::Path;

const CARD_MSG: u8 = 0xA0;        // application layout
const CARD_SLOT: u16 = 0x80A0;    // application profile
// Slot: 0..8 open_to_buy i64 | 8..16 approved u64 | 16..24 declined u64 | 24..64 slack
const AUTH_BYTES: u64  = 0x0000_0000_0000_00FF;
const COUNT_BYTES: u64 = 0x0000_0000_00FF_FF00;   // bytes 8..24
const LOAD: u16 = 1;
const AUTH: u16 = 2;

struct Authorize;                 // index 0: may REJECT, owns scratch byte 0
impl Operator for Authorize {
    fn info(&self) -> OpInfo {
        OpInfo { name: "card.authorize", abi_version: NC_ABI_VERSION, layout_id: CARD_MSG,
                 profile_id: CARD_SLOT, owned_slot_bytes: AUTH_BYTES, owned_scratch_bytes: 1 << 0,
                 algebra: Algebra::default() }
    }
    fn apply(&mut self, _c: &OpCtx, rec: &mut WireRecord, slot: SlotRef<'_>) -> Verdict {
        let amount = rec.primary_value;
        if amount <= 0 { return REJECT; }                 // before any write
        let otb = slot.get_i64(0);
        match rec.category_code {
            LOAD => {
                let Some(n) = otb.checked_add(amount) else { return REJECT };
                slot.set_i64(0, n);
                DROP
            }
            AUTH => {
                let ok = amount <= otb;
                if ok { slot.set_i64(0, otb - amount); }
                rec.op_scratch[0] = if ok { 1 } else { 2 };   // visible to later operators only
                PASS
            }
            _ => REJECT,
        }
    }
}

struct Count;                     // last: may EMIT
impl Operator for Count {
    fn info(&self) -> OpInfo {
        OpInfo { name: "card.count", abi_version: NC_ABI_VERSION, layout_id: CARD_MSG,
                 profile_id: CARD_SLOT, owned_slot_bytes: COUNT_BYTES, owned_scratch_bytes: 0,
                 algebra: Algebra::default() }
    }
    fn apply(&mut self, _c: &OpCtx, rec: &mut WireRecord, slot: SlotRef<'_>) -> Verdict {
        if rec.op_scratch[0] == 1 {
            slot.set_u64(8, slot.get_u64(8).wrapping_add(1));
            EMIT                                          // egress holds approvals only
        } else {
            slot.set_u64(16, slot.get_u64(16).wrapping_add(1));
            DROP
        }
    }
}

fn run(dir: &Path) -> Result<RunReport, NcError> {
    Pipeline::builder()
        .source(FileSource::open(&dir.join("in.bin"))?)
        .sink(FileSink::open(&dir.join("egress.bin"))?)
        .dlq(FileSink::open(&dir.join("dlq.bin"))?)
        .savepoint(dir.join("sp"))
        .layout(CARD_MSG).profile(CARD_SLOT).slot_count(100_000)
        .operators(vec![Box::new(Authorize), Box::new(Count)])
        .partition(&[1, 1])
        // Optional. Dirties the whole table on every TICK.
        .tick_handler(|_tick: u64, _ts: u64, _state: &StateTable| { /* month end */ })
        .build()?
        .run()
}

fn main() {   // resume after a kill: run the same command again
    match run(Path::new("target/card")) {
        Ok(r) => println!("{r:?}"),
        Err(e) => { eprintln!("{e}"); std::process::exit(e.exit_code) }
    }
}
```
`COUNT_BYTES` covers slot bytes 8..24 (bits 8 to 23). A `const fn byte_range(lo, hi)` like `zoo/ants/src/slots.rs:112-120` is safer than hand-written hex.

Ingress file: zeroed `WireRecord`s with `status_flag = status::NORMAL`, `layout_id = CARD_MSG`, CRC set last by `record_crc32` (`quickstart.rs:65-85`); then CHECKPOINTs with epochs 1, 2, 3...; finally CHECKPOINT and END_OF_STREAM.

## 10. Fragile or under-tested, from a payments view

"No test found" means a search of the repository, not proof.

**Likely real findings**

1. **Wrong ingress accepted on restore.** Restore checks only that the record before the cursor is a CHECKPOINT with the right epoch (`restore.rs:11-13`). It does not compare `barrier_timestamp_ns`, though the header has it, nor any digest of the prefix. A year generated from another seed with the same checkpoint positions restores silently and mixes two histories. Bind seed and parameters in a manifest, as ants does.
2. **Altered sinks accepted.** Restore checks sink length only (`restore.rs:57-62`). A flipped bit in committed egress or DLQ is never detected.
3. **A corrupt CHECKPOINT can stop durability quietly.** CHECKPOINTs in quickstart and ants carry no CRC. One with a huge `sequence_id` commits, and every later one becomes DLQ reason 9. The run still exits 0. Put CRCs on control records and assert `epochs_committed`.
4. **CRC is optional per record.** Clearing the `CRC_PRESENT` bit skips the check (`validate.rs:34-36`), and a non-zero `record_crc32` without the flag is accepted.
5. **Contract breaches invisible in release:** record rewrite, cross-slot access through `apply_batch`, unowned reads (sections 2 and 3).
6. **Deleting both images is a fresh start** that truncates egress and DLQ to zero, without a warning.

**Coverage gaps**

7. **Kill harness runs only the fraud chain** (`conformance/runner/src/crash.rs:54-56`; also `crates/nanocrick-cli/tests/crash.rs`). No application profile and no tick handler is ever SIGKILLed. Restore with a real handler is tested only through a clean `stop_at_epoch` (`tick_handler.rs:184-202`).
8. **The simulation harness is tied to the fraud profile.** `nc_dst::scenario::pipeline` hard-codes `profile::ACCOUNT` and `layout::FRAUD_AUTH`, partitions for three operators, and a handler that changes no state (`scenario.rs:136-162`). `SimWorld`, `SimStorage`, `SimSource`, `SimSink` are public and reusable; the scenario, case generator and oracle are not without changes.
9. **Lossy power-cut model is `[D]`** (`sim-design.md:241`). SIGKILL keeps the page cache, so sync ordering is checked from logs and syscall traces, not by losing data.
10. **Sink faults.** `SimSink` can stall or refuse after a crash; I found no fault for a short write, a full disk or a failed `fdatasync` on egress or DLQ.
11. **Sink directory entry.** `FileSink` never syncs its parent directory (`io.rs:119-129`). A power cut after the first commit might lose the file and give `NC-E-SINK-SHORT`. Filesystem-dependent, not verified.
12. **Ingress durability is the application's.** The engine never syncs the source. A generated log must be synced before its CHECKPOINT is returned, as in `zoo/ants/src/source.rs:264-271`.

**Reusing the kill points.** The named SIGKILL hooks are in `savepoint.rs:28-44`, behind the `nanocrick-core` feature `fault-inject`, driven by `NC_FAULT_POINT` and `NC_FAULT_EPOCH`. Points: `tmp_written, tmp_synced, renamed, dir_synced` (creation commits, epochs 1 and 2) and `payload_partial, header_written, synced` (later ones). The facade does not forward the feature, so the leaf needs its own `fault-inject = ["nc-core/fault-inject"]`, as `nc-cli` has.

**First attacks to run:** wrong-seed ingress on an existing savepoint; kill at every named point with a tick handler; kill between TICK and CHECKPOINT; bit flips in the newest image, both images and committed sinks; amounts near `i64::MAX`; duplicate and out-of-order advices; missing final CHECKPOINT; partitions, batch sizes {1, 7, 4096} and rings {2, 1024} compared for equality; one debug-build run of everything.

## 11. Ways around the one-slot, one-output limits (all [inference], none tested)

| Option | Gives | Costs |
|---|---|---|
| Put all decision inputs in the account slot | Atomic authorize on one slot | 64 bytes; individual holds cannot live there |
| Source writes one record per leg (account, card, merchant, hold) | Several slots per message | Legs cannot see each other's results; not atomic across a CHECKPOINT placed between them |
| One candidate record per possible response; the operator EMITs the match | The decision appears in egress within the contract | Multiplies records; the slot must remember the last decision |
| Tick handler does cross-slot work | Whole table, deterministic | Full drain per tick, full-table commits, no output |
| Log-first source: handler publishes a pure function of the table, the source turns it into records and logs them before returning them | Statement lines, advices, feedback | Most complex. The pull must end at the TICK because stage 0 validates from a read-ahead buffer (`exec.rs:330-347`); ants ends pulls this way but its records do not depend on state |
| Chain pipelines, egress of one feeding the next | Separate tables per party | Needs an adapter: egress status `0x02` is refused as ingress (reason 3), CHECKPOINTs are not in egress, CRC must be recomputed; each pipeline has its own savepoint and no common commit |
| Override `apply_batch` and call `mark_all_dirty()` | Direct cross-slot access | Violates the operator contract; full-table commits; invisible to `verify_ownership` |
| Implement ABI v2 emission in the engine | The clean fix | A change to core, ABI and specs under LID |

## Not verified

- Nothing was compiled, run or timed; the skeleton is unbuilt.
- Not read in full: `nanocrick-ingress`, petri's rules, `high-level-design.md`, the ants and petri design docs, the DST case generator.
- The core docs say ring elements carry the original record beside the working one (`runtime-design:35`); the code's `Envelope` has one record (`exec.rs:30-34`). Harmless today, since only index 0 can reject.
