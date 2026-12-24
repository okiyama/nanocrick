# m-miri: is the state table's safe API sound?

Tree: `cc/card-year` at `96926b41`. Scratch copy: `~/projects/card-year-run/morning/miri` (its `target/` is deleted; tests and logs are kept). Miri `0.1.0 (61893d5636 2026-12-04)`, nightly. "SB" is miri's default model (Stacked Borrows), "TB" is `-Zmiri-tree-borrows`.

## Verdicts

1. **The suspicion is confirmed.** Safe code reaches undefined behaviour through `StateTable`, under both models. The API is unsound as declared.
2. **It has a visible effect in a release build today.** A safe function that reads `b[0]`, calls `write_slot`, and reads `b[0]` again gets the old value the second time (test n01).
3. **I found no place where the engine or its three hosts do this.** Every slice they take is dead before the next write, or no write happens while it lives. For the hosts this comes from reading; their handlers were not run under miri.
4. **Data races are also reachable from safe code**, including from an ordinary operator in a two-stage pipeline that reads another operator's field through `slot.account()`. Debug builds do not catch that read.
5. **A separate defect:** `StateTable::new` with a `slot_count` above 2^64 - 64 wraps to an empty allocation in release builds, and `write_slot` then forms a pointer outside it to write through (miri stops there). `PipelineBuilder` refuses such counts; direct callers are not protected.
6. The repository's own miri target (`nanocrick-dst --test ub`) passes. It tests none of the cases above.

## Cases

Tests a to d are in `crates/nanocrick-core/tests/m_miri.rs` (`#![forbid(unsafe_code)]`), e in `m_miri_ants.rs`, n in `m_native.rs`; the code is at the end. Each miri test ran alone, because miri stops at the first error:

    MIRIFLAGS="" cargo +nightly miri test --offline -p nanocrick-core --test m_miri -- --exact <test>
    MIRIFLAGS=-Zmiri-tree-borrows cargo +nightly miri test --offline -p nanocrick-core --test m_miri -- --exact <test>

| Test | What safe code does | SB | TB |
|---|---|---|---|
| a01 | `as_bytes` slice read after `write_slot` | **UB shown** | **UB shown** |
| a02 | same, after `load` | **UB shown** | **UB shown** |
| a03 | same, after `SlotRef::set_u8` | **UB shown** | **UB shown** |
| a04 | same, after `account().set_tx_count` | **UB shown** | **UB shown** |
| a05 | same, after `SlotRef::store` | **UB shown** | **UB shown** |
| a06 | write to slot 1, then read of slot 0 through the slice | not shown | not shown |
| a07 | slice is a live function argument, never read after the write | **UB shown** | **UB shown** |
| a08 | control: slice dead before the write | not shown | not shown |
| b01 | two `SlotRef`s to one slot, interleaved | not shown (a lost update, which is defined) | not shown |
| b02 | `SlotRef` across `load` and `write_slot` | not shown | not shown |
| b03 | `t.load(t.as_bytes())` | **UB shown** | **UB shown** |
| b04 | `write_slot` given the slot's own bytes | **UB shown** | **UB shown** |
| b05 | `SlotRef::store` given the slot's own bytes | **UB shown** | **UB shown** |
| b06 | `StateTable::new(u64::MAX)`, then `write_slot(5, ..)` | debug: overflow panic at `state.rs:32`; `--release`: **UB shown** | same |
| c01 | control: two stages that keep to their masks, one CHECKPOINT | not shown | not shown (also seeds 0..8) |
| c02 | second-stage operator reads an unowned field through `slot.account()` | **race shown** | **race shown** |
| c03 | operator widens its own mask with `with_owned(u64::MAX)` | **race shown** | **race shown** |
| c04 | operator calls `state.as_bytes()` in its `apply_batch` | **race shown** | **race shown** |
| c05 | slice alive while an operator is handed the slot and writes it | **UB shown** | **UB shown** |
| c06 | a `Storage` that writes the table inside `write_at`, during `Store::commit` | **UB shown** | **UB shown** |
| d01 | two threads `write_slot` one slot | **race shown** | **race shown** |
| d02 | `as_bytes` read against `write_slot` | **race shown** | **race shown** |
| d03 | two `SlotRef` setters of one field | **race shown** | **race shown** (seed 7; default seed clean) |
| d04 | `read_slot` against a setter of one byte | **race shown** | **race shown** |
| d05 | two `load`s | **race shown** | **race shown** (seed 4; default seed clean) |
| d06 | control: two threads, disjoint bytes of one slot | not shown | not shown (also seeds 0..8) |
| e01 | `zoo/ants` `Frames::publish(&self)` from two threads | **race shown** | **race shown** |
| e02 | control: one publisher, one reader | not shown | not shown |

A race depends on the interleaving miri picks, so d03 and d05 under TB needed `-Zmiri-many-seeds=0..8`. A race is a race under either model; the model only affects the aliasing cases. Miri labels both aliasing models experimental; it does not label the races or b06 so.

**n01, native, no miri.** `cargo test --offline [--release] -p nanocrick-core --test m_native -- --nocapture`:

The default toolchain, rustc 1.99.1:

    debug:    before, after = (0, 1); the table holds 1
    release:  before, after = (0, 0); the table holds 1

### Miri's decisive lines

```
a01 SB: error: Undefined Behavior: attempting a read access using <136139> at alloc41415[0x0], but that tag does not exist in the borrow stack for this location
a01 TB: error: Undefined Behavior: read access through <133471> at alloc40186[0x0] is forbidden
a02 SB: error: Undefined Behavior: attempting a read access using <136579> at alloc41558[0x0], but that tag does not exist in the borrow stack for this location
a02 TB: error: Undefined Behavior: read access through <133968> at alloc40643[0x0] is forbidden
a03 SB: error: Undefined Behavior: attempting a read access using <136833> at alloc41373[0x0], but that tag does not exist in the borrow stack for this location
a03 TB: error: Undefined Behavior: read access through <134067> at alloc40470[0x0] is forbidden
a04 SB: error: Undefined Behavior: attempting a read access using <136833> at alloc41373[0x8], but that tag does not exist in the borrow stack for this location
a04 TB: error: Undefined Behavior: read access through <134067> at alloc40470[0x8] is forbidden
a05 SB: error: Undefined Behavior: attempting a read access using <136317> at alloc41533[0x0], but that tag does not exist in the borrow stack for this location
a05 TB: error: Undefined Behavior: read access through <133772> at alloc40632[0x0] is forbidden
a07 SB: error: Undefined Behavior: not granting access to tag <136593> because that would remove [SharedReadOnly for <136576>] which is strongly protected (i.e. it is in use as a function argument)
a07 TB: error: Undefined Behavior: write access through <133775> at alloc40618[0x0] is forbidden
b03 SB: error: Undefined Behavior: not granting access to tag <136292> because that would remove [SharedReadOnly for <136270>] which is strongly protected (i.e. it is in use as a function argument)
b03 TB: error: Undefined Behavior: write access through <133697> at alloc40596[0x0] is forbidden
b04 SB: error: Undefined Behavior: not granting access to tag <136636> because that would remove [SharedReadOnly for <136627>] which is strongly protected (i.e. it is in use as a function argument)
b04 TB: error: Undefined Behavior: write access through <134065> at alloc40688[0x0] is forbidden
b05 SB: error: Undefined Behavior: not granting access to tag <136188> because that would remove [SharedReadOnly for <136142>] which is strongly protected (i.e. it is in use as a function argument)
b05 TB: error: Undefined Behavior: write access through <133607> at alloc40623[0x0] is forbidden
c02 SB: error: Undefined Behavior: Data race detected between (1) non-atomic read on thread `unnamed-3` and (2) non-atomic write on thread `unnamed-2` at alloc43382
c02 TB: error: Undefined Behavior: Data race detected between (1) non-atomic write on thread `unnamed-2` and (2) non-atomic read on thread `unnamed-3` at alloc43364
c03 SB: error: Undefined Behavior: Data race detected between (1) non-atomic write on thread `unnamed-3` and (2) non-atomic read on thread `unnamed-2` at alloc43185
c03 TB: error: Undefined Behavior: Data race detected between (1) non-atomic write on thread `unnamed-2` and (2) non-atomic write on thread `unnamed-3` at alloc43181
c04 SB: error: Undefined Behavior: Data race detected between (1) non-atomic write on thread `unnamed-2` and (2) retag read of type `[u8]` on thread `unnamed-3` at alloc43343
c04 TB: error: Undefined Behavior: Data race detected between (1) non-atomic read on thread `unnamed-3` and (2) non-atomic write on thread `unnamed-2` at alloc43328
c05 SB: error: Undefined Behavior: attempting a read access using <135998> at alloc40544[0x0], but that tag does not exist in the borrow stack for this location
c05 TB: error: Undefined Behavior: read access through <133654> at alloc40600[0x0] is forbidden
c06 SB: error: Undefined Behavior: not granting access to tag <367228> because that would remove [SharedReadOnly for <367167>] which is strongly protected (i.e. it is in use as a function argument)
c06 TB: error: Undefined Behavior: write access through <336800> at alloc40640[0x0] is forbidden
d01 SB: error: Undefined Behavior: Data race detected between (1) non-atomic write on thread `unnamed-2` and (2) non-atomic write on thread `unnamed-3` at alloc40538
d01 TB: error: Undefined Behavior: Data race detected between (1) non-atomic write on thread `unnamed-2` and (2) non-atomic write on thread `unnamed-3` at alloc40502
d02 SB: error: Undefined Behavior: Data race detected between (1) non-atomic read on thread `unnamed-2` and (2) non-atomic write on thread `unnamed-3` at alloc40602
d02 TB: error: Undefined Behavior: Data race detected between (1) non-atomic read on thread `unnamed-2` and (2) non-atomic write on thread `unnamed-3` at alloc40578
d03 SB: error: Undefined Behavior: Data race detected between (1) non-atomic write on thread `unnamed-2` and (2) non-atomic write on thread `unnamed-3` at alloc40573
d03 TB: (clean at the default seed; seed 7) error: Undefined Behavior: Data race detected between (1) non-atomic write on thread `unnamed-2` and (2) non-atomic write on thread `unnamed-3`
d04 SB: error: Undefined Behavior: Data race detected between (1) non-atomic read on thread `unnamed-2` and (2) non-atomic write on thread `unnamed-3` at alloc40706+0x3f
d04 TB: error: Undefined Behavior: Data race detected between (1) non-atomic read on thread `unnamed-2` and (2) non-atomic write on thread `unnamed-3` at alloc40666+0x3f
d05 SB: error: Undefined Behavior: Data race detected between (1) non-atomic write on thread `unnamed-2` and (2) non-atomic write on thread `unnamed-3` at alloc40618
d05 TB: (clean at the default seed; seed 4) error: Undefined Behavior: Data race detected between (1) non-atomic write on thread `unnamed-2` and (2) non-atomic write on thread `unnamed-3`
e01 SB: error: Undefined Behavior: Data race detected between (1) retag write on thread `unnamed-2` and (2) retag write of type `frames::Buf` on thread `unnamed-3` at alloc40590+0x10
e01 TB: error: Undefined Behavior: Data race detected between (1) non-atomic write on thread `unnamed-2` and (2) retag read of type `frames::Buf` on thread `unnamed-3` at alloc40550+0x20
b06 release SB: error: Undefined Behavior: in-bounds pointer arithmetic failed: attempting to offset pointer by 320 bytes, but got 0x40[noalloc] which is a dangling pointer (it has no provenance)
b06 release TB: error: Undefined Behavior: in-bounds pointer arithmetic failed: attempting to offset pointer by 320 bytes, but got 0x40[noalloc] which is a dangling pointer (it has no provenance)
```

## `// SAFETY:` comments whose condition a safe caller can break

Lines are in `crates/nanocrick-core/src/`.

| Place | What the comment relies on | Broken by |
|---|---|---|
| `state.rs:22-26` `unsafe impl Sync` | stages write disjoint bytes; whole-table access only while stages are quiesced | c02, c03, c04, d01 to d05. The build-time check compares declared masks, not what an operator does |
| `state.rs:50-52` `as_bytes` | "no stage writes while this is read" | a01 to a05, a07, c04, c05, c06, d02 |
| `state.rs:64-66` `read_slot` | no thread writes the slot ("caller contract") | d04 |
| `state.rs:72-74` `write_slot` | "the caller holds the slot exclusively" | b04, d01 |
| `state.rs:94-97` `load` | ranges disjoint; called before any stage starts | b03, d05 |
| `state.rs:57` `byte_ptr` | index in bounds "(checked above)": the check is against `slot_count`, not the allocation | b06 |
| `pipeline/mod.rs:113-140` `read_u64`, `write_u64`, `read_u8`, `write_u8` | "the caller's operator owns these bytes" | c02. The two readers have no mask check even in debug builds; the writers have one in debug builds only |
| `pipeline/mod.rs:165-181` `read_field`, `write_field` | the operator owns the bytes | c03, d03. Checked in debug builds only, and `with_owned` is public and can widen the mask |
| `pipeline/mod.rs:185-210` `load`, `store` | bytes owned by this ref, so no other thread writes them | same route as c03 (not run separately); `store` also b05 |
| `zoo/ants/src/frames.rs:27-31, 45` | a single writer | e01. `publish(&self)` is safe and public, and `Controls::frames()` (`controls.rs:231`) hands the buffer out during a run |

The comments of `slots_mut` (takes `&mut self`), `read_masked` and `zero` (both `pub(crate)`), and `ring.rs` (private to `pipeline`) cannot be broken directly by a safe caller outside the crate. `zero` is reachable through `Store::open*` (`savepoint.rs:849`), so a slice held across an `open` that finds no savepoint is the a02 case again (not run).

## Uses in the engine and its hosts

By reading, except where a miri run is named. "Alive across a write" means that a table slice or a reference into it is used after a table write.

| Place | Use | Alive across a write? |
|---|---|---|
| `savepoint.rs:371` `image` | hashes and copies the table | no |
| `savepoint.rs:938-950` `commit_create` | `live` lent to the hashing threads and to `Storage::write_at` | no, unless the `Storage` itself writes the table (c06) |
| `savepoint.rs:985-1022` `commit_in_place` | same | no, same exception |
| `savepoint.rs:868-874` restore | `load` from the file's bytes; migration copies with `read_slot`, then `write_slot` | no |
| `savepoint.rs:544-572` `export` | reads savepoint files; takes no `StateTable` | not applicable |
| `pipeline/exec.rs`, barrier | stage 0 waits for the acknowledgement after `commit` returns; later stages have nothing in their rings | no (c01 and the `ub` target run this under miri) |
| `zoo/ants/src/rules.rs:105, 110` | `load` from a DVR snapshot (own memory), then a copy into `prev` | no; the stages read `prev`, a copy |
| `zoo/ants/src/rules.rs:135-141` | `live` is taken after the last stage wrote; captured and published | no |
| `zoo/petri/src/rules.rs:386-415` `upkeep` | `region` alive through the whole step | no; the step updates bitmaps and lists, not the table |
| `zoo/petri/src/rules.rs:661-664` turn loop | `let b = state.as_bytes()`, last read in the `if`, then `self.turn` writes the table | no, but only because `b` is taken anew each round. Moving that line above the loop would make it a01 |
| `zoo/petri/src/rules.rs:635, 668, 674` | picture, frame, final copy, after all turns | no |
| `gym/card-year/src/settle/settlement.rs:92-106` | `SlotRef`s only; no `as_bytes` in the handler | no; several `SlotRef`s to one slot are defined (b01) |
| `gym/card-year/src/proof/image.rs:86` | `load` from an image's own bytes | no |
| `gym/card-year/src/proof/probe/toy.rs:170-179` | `read_slot` copy, then `write_slot` | no |
| `crates/nanocrick-cli/src/lib.rs:27-80` | the native fraud operators use `account()`; each reads only fields it owns | no race found |
| `crates/nanocrick-cli/src/ffi.rs:68-78` | raw slot pointers to C, used within the call | no reference formed on the Rust side |

## What the designs say

- Miri is already used in one place: `crates/nanocrick-dst/tests/ub.rs`, described in `docs/intent/dst/sim/sim-design.md` §8 and `sim-specs.md` `NC-DST-SIM-UB-001` to `-006`. It covers `Pod` casts, every `SlotRef` accessor in a one-stage pipeline, and a `1,1,1` pipeline with rings of 1 and 2. It does not cover `as_bytes` held across a write, `load`, `write_slot`, or operators that break the ownership rule.
- `docs/high-level-design.md:43` still says "the `miri` run is a gap until a nightly toolchain is installed", while `NC-DST-SIM-UB-006` is marked `[x]`. Today's pass supports the `[x]`; the HLD line is out of date.
- `docs/intent/core/runtime/runtime-design.md` §6.1 (lines 192-195) lists `as_bytes`, `write_slot` and `load` as safe `&self` methods and states no caller obligation there; the rustdoc in `state.rs` does ("Callers read it only while no stage is writing"), on a method that is not `unsafe`. Its line 249 rejects `&mut StateSlot` because of aliasing; it does not consider the shared `&[u8]`, which has the same problem.
- The same section says debug builds "panic when a byte read or written lies outside the ref's owned mask". That holds for `get_*`/`set_*` (`NC-CORE-RT-038`). It does not hold for the `account()` getters, which is how c02 passes a debug build. The section also says that nothing catches an unowned read in release builds.

## My reading of the design question (nothing was changed)

"Callers must not do this" is a valid contract only for an `unsafe fn`. The options:

1. **Slice:** make `as_bytes` `unsafe`, or replace it with a method that copies bytes out. An `as_bytes(&mut self)` would be sound but does not fit handlers, which get `&StateTable`.
2. **Threads:** sound safe accessors need either `unsafe` on the shared-table methods, or per-byte or per-word relaxed atomics. Atomics would remove the races but not the aliasing problem of the slice. Their cost was not measured.
3. **Narrow fixes that stand alone:** a mask check in `read_u64` and `read_u8`; a `with_owned` that can only narrow the mask; a checked multiplication in `StateTable::new`.

## Limits

- The ants, petri and settlement handlers were not run under miri.
- Most tests ran with one seed. A clean result says that miri saw nothing on that path, not that none exists.
- I stopped my first run of the `ub` target after about ten minutes, to free cargo for the new tests, and ran it again in full. The results below are from the second run.

## The repository's own miri target, run today

    cargo +nightly miri test --offline -p nanocrick-dst --test ub -- --test-threads=1

- SB (`MIRIFLAGS=""`): 4 passed, 0 failed, 208.70 s, exit 0 (`logs/ub.log`).
- TB (`-Zmiri-tree-borrows`): 4 passed, 0 failed, 208.74 s, exit 0 (`logs/ub_tb.log`).

## Test code

Full miri output per case: `~/projects/card-year-run/morning/miri/logs/{sb,tb,sb_rel,tb_rel}/<test>.log` and `logs/seeds_*.log`. `run.sh` in the scratch copy runs them all.

### `crates/nanocrick-core/tests/m_miri.rs`

```rust
//! Scratch probe: which undefined behaviour is reachable from safe code? No `unsafe` in this file.
#![forbid(unsafe_code)]
use nc_core::nc_abi::{self, bytemuck, layout, profile, status, OpCtx, StateSlot, WireRecord};
use nc_core::pipeline::{Algebra, OpInfo, Operator, Pipeline, Sink, SlotRef, Source, Verdict, EMIT, PASS};
use nc_core::savepoint::{CommitHeader, Expect, OpenMode, Storage, Store};
use nc_core::state::StateTable;
use nc_core::NcError;
use std::hint::black_box;
use std::path::Path;
use std::sync::{Arc, Mutex};

#[path = "common/storage.rs"]
mod storage;
use storage::{MemFile, MemStorage};

// ---- one thread, a slice from `as_bytes` across a write

#[test]
fn a01_as_bytes_across_write_slot() {
    let t = StateTable::new(64);
    let b = t.as_bytes();
    t.write_slot(0, &[1; 64]);
    black_box(b[0]);
}
#[test]
fn a02_as_bytes_across_load() {
    let t = StateTable::new(64);
    let b = t.as_bytes();
    t.load(&[1; 64 * 64]);
    black_box(b[0]);
}
#[test]
fn a03_as_bytes_across_slotref_setter() {
    let t = StateTable::new(64);
    let b = t.as_bytes();
    t.slot(0).set_u8(0, 1);
    black_box(b[0]);
}
#[test]
fn a04_as_bytes_across_account_setter() {
    let t = StateTable::new(64);
    let b = t.as_bytes();
    t.slot(0).account().set_tx_count(1);
    black_box(b[8]);
}
#[test]
fn a05_as_bytes_across_slotref_store() {
    let t = StateTable::new(64);
    let b = t.as_bytes();
    t.slot(0).store(&StateSlot { bytes: [1; 64] });
    black_box(b[0]);
}
/// The write is to slot 1, the later read is of slot 0.
#[test]
fn a06_as_bytes_across_a_write_of_another_slot() {
    let t = StateTable::new(64);
    let b = t.as_bytes();
    t.write_slot(1, &[1; 64]);
    black_box(b[0]);
}
/// The slice is a function argument and is never read after the write.
#[test]
fn a07_as_bytes_as_argument_not_read_after_the_write() {
    fn f(_b: &[u8], t: &StateTable) {
        t.write_slot(0, &[1; 64]);
    }
    let t = StateTable::new(64);
    f(t.as_bytes(), &t);
}
/// Control: the slice is dead before the write; a new one is taken after it.
#[test]
fn a08_control_slice_dead_before_the_write() {
    let t = StateTable::new(64);
    black_box(t.as_bytes()[0]);
    t.write_slot(0, &[1; 64]);
    assert_eq!(t.as_bytes()[0], 1);
}

// ---- one thread, raw handles only

#[test]
fn b01_two_slotrefs_to_one_slot() {
    let t = StateTable::new(64);
    let (x, y) = (t.slot(0), t.slot(0));
    x.set_u64(0, 1);
    y.set_u64(0, 2);
    assert_eq!(x.get_u64(0), 2);
    x.update(|s: &mut StateSlot| {
        y.set_u8(5, 9); // lost update, not undefined
        s.bytes[6] = 7;
    });
    assert_eq!((y.get_u8(5), y.get_u8(6)), (0, 7));
}
#[test]
fn b02_slotref_across_load_and_write_slot() {
    let t = StateTable::new(64);
    let x = t.slot(0);
    t.load(&[1; 64 * 64]);
    assert_eq!(x.get_u8(0), 1);
    t.write_slot(0, &[2; 64]);
    assert_eq!(x.get_u8(0), 2);
}
#[test]
fn b03_load_of_the_tables_own_bytes() {
    let t = StateTable::new(64);
    t.load(t.as_bytes());
}
#[test]
fn b04_write_slot_of_the_slots_own_bytes() {
    let t = StateTable::new(64);
    let own: &[u8; 64] = t.as_bytes()[..64].try_into().unwrap();
    t.write_slot(0, own);
}
#[test]
fn b05_slotref_store_of_the_slots_own_bytes() {
    let t = StateTable::new(64);
    let own: &StateSlot = bytemuck::from_bytes(&t.as_bytes()[..64]);
    t.slot(0).store(own);
}
/// `page_count * 64` wraps to 0 without overflow checks: an empty allocation of 2^64 - 1 slots.
#[test]
fn b06_slot_count_whose_page_count_wraps() {
    let t = StateTable::new(u64::MAX);
    eprintln!("slot_count {} bytes {}", t.slot_count(), t.as_bytes().len());
    t.write_slot(5, &[1; 64]);
}

// ---- an operator, a tick handler and a storage

struct Op {
    k: u32,
    owned: u64,
    f: fn(SlotRef<'_>),
    batch: Option<fn(&StateTable)>,
}
impl Operator for Op {
    fn info(&self) -> OpInfo {
        OpInfo {
            name: "probe",
            abi_version: nc_abi::NC_ABI_VERSION,
            layout_id: layout::FRAUD_AUTH,
            profile_id: profile::ACCOUNT,
            owned_slot_bytes: self.owned,
            owned_scratch_bytes: 1 << self.k,
            algebra: Algebra::default(),
        }
    }
    fn apply(&mut self, ctx: &OpCtx, _: &mut WireRecord, slot: SlotRef<'_>) -> Verdict {
        (self.f)(slot);
        if ctx.op_index + 1 == ctx.op_count { EMIT } else { PASS }
    }
    fn apply_batch(&mut self, ctx: &OpCtx, recs: &mut [WireRecord], state: &StateTable, v: &mut [Verdict]) -> usize {
        if let Some(g) = self.batch {
            g(state);
        }
        for (r, v) in recs.iter_mut().zip(v.iter_mut()) {
            *v = self.apply(ctx, r, state.slot(r.domain_id).with_owned(self.owned));
        }
        recs.len()
    }
}

fn data(seq: u64) -> WireRecord {
    let mut r: WireRecord = bytemuck::Zeroable::zeroed();
    r.sequence_id = seq;
    r.timestamp_ns = 1_700_000_000_000_000_000 + seq;
    r.status_flag = status::NORMAL;
    r.layout_id = layout::FRAUD_AUTH;
    r
}
fn control(flag: u8, seq: u64) -> WireRecord {
    let mut r = data(seq);
    r.status_flag = flag;
    r.layout_id = 0;
    r
}

struct Src(Vec<WireRecord>, usize);
impl Source for Src {
    fn pull(&mut self, buf: &mut [WireRecord]) -> Result<usize, NcError> {
        let n = buf.len().min(self.0.len() - self.1);
        buf[..n].copy_from_slice(&self.0[self.1..self.1 + n]);
        self.1 += n;
        Ok(n)
    }
    fn seek(&mut self, i: u64) -> Result<(), NcError> {
        self.1 = i as usize;
        Ok(())
    }
    fn len_records(&self) -> Option<u64> {
        Some(self.0.len() as u64)
    }
}
#[derive(Clone, Default)]
struct Mem(Arc<Mutex<Vec<WireRecord>>>);
impl Sink for Mem {
    fn push(&mut self, r: &[WireRecord]) -> Result<(), NcError> {
        self.0.lock().unwrap().extend_from_slice(r);
        Ok(())
    }
    fn sync(&mut self) -> Result<u64, NcError> {
        self.len_records()
    }
    fn truncate(&mut self, n: u64) -> Result<(), NcError> {
        self.0.lock().unwrap().truncate(n as usize);
        Ok(())
    }
    fn len_records(&self) -> Result<u64, NcError> {
        Ok(self.0.lock().unwrap().len() as u64)
    }
}

/// 20 records of one slot, a CHECKPOINT; two operators on two stage threads.
fn two_stages(first: Op, second: Op) {
    let mut recs: Vec<WireRecord> = (1..=20).map(data).collect();
    recs.push(control(status::CHECKPOINT, 1));
    let (out, dlq) = (Mem::default(), Mem::default());
    let r = Pipeline::builder()
        .source(Src(recs, 0))
        .sink(out.clone())
        .dlq(dlq.clone())
        .savepoint("sp")
        .storage(MemStorage::default())
        .operators(vec![Box::new(first), Box::new(second)])
        .partition(&[1, 1])
        .profile(profile::ACCOUNT)
        .layout(layout::FRAUD_AUTH)
        .slot_count(64)
        .batch_size(1)
        .ring_capacity(8)
        .build()
        .unwrap()
        .run()
        .unwrap();
    assert_eq!((r.records_out, r.records_dlq, r.epochs_committed), (20, 0, 1));
}
const LOW: u64 = 0xFF; // bytes 0..8: total_spend_cents
const NEXT: u64 = 0xFF00; // bytes 8..16: tx_count
fn writes_low() -> Op {
    Op { k: 0, owned: LOW, f: |s| s.account().set_total_spend_cents(s.account().total_spend_cents() + 1), batch: None }
}

/// Control: both operators keep to their masks.
#[test]
fn c01_control_two_stages_that_keep_the_ownership_rule() {
    two_stages(writes_low(), Op { k: 1, owned: NEXT, f: |s| s.set_u64(8, s.get_u64(8) + 1), batch: None });
}
/// The second operator reads a field of the first through `account()`; it changes no mask.
#[test]
fn c02_operator_reads_an_unowned_field_through_account() {
    two_stages(writes_low(), Op { k: 1, owned: NEXT, f: |s| { black_box(s.account().total_spend_cents()); }, batch: None });
}
/// The second operator widens its own mask and writes the first's field.
#[test]
fn c03_operator_widens_its_mask() {
    two_stages(writes_low(), Op { k: 1, owned: NEXT, f: |s| s.with_owned(u64::MAX).set_u64(0, 7), batch: None });
}
/// The second operator calls `as_bytes` on the table `apply_batch` is given.
#[test]
fn c04_operator_calls_as_bytes_in_apply_batch() {
    two_stages(writes_low(), Op { k: 1, owned: NEXT, f: |_| {}, batch: Some(|t| { black_box(t.as_bytes()[0]); }) });
}
/// One thread: `as_bytes` alive while `apply_batch` hands the slot to an operator that writes it.
#[test]
fn c05_as_bytes_alive_while_an_operator_writes() {
    let t = StateTable::new(64);
    let b = t.as_bytes();
    let ctx = OpCtx { epoch_id: 0, op_index: 0, op_count: 1, abi_version: nc_abi::NC_ABI_VERSION, _reserved: 0 };
    writes_low().apply_batch(&ctx, &mut [data(1)], &t, &mut [PASS]);
    black_box(b[0]);
}

/// A `Storage` that writes the table while the commit lends it the table's bytes.
struct Meddling(MemStorage, Arc<StateTable>);
impl Storage for Meddling {
    type File = MemFile;
    fn open(&mut self, p: &Path, m: OpenMode) -> std::io::Result<MemFile> { self.0.open(p, m) }
    fn exists(&mut self, p: &Path) -> std::io::Result<bool> { self.0.exists(p) }
    fn len(&mut self, f: &mut MemFile) -> std::io::Result<u64> { self.0.len(f) }
    fn set_len(&mut self, f: &mut MemFile, n: u64) -> std::io::Result<()> { self.0.set_len(f, n) }
    fn write_at(&mut self, f: &mut MemFile, o: u64, b: &[u8]) -> std::io::Result<()> {
        self.1.slot(0).set_u8(0, 1);
        self.0.write_at(f, o, b)
    }
    fn read_at(&mut self, f: &mut MemFile, o: u64, b: &mut [u8]) -> std::io::Result<()> { self.0.read_at(f, o, b) }
    fn sync_data(&mut self, f: &mut MemFile) -> std::io::Result<()> { self.0.sync_data(f) }
    fn rename(&mut self, a: &Path, b: &Path) -> std::io::Result<()> { self.0.rename(a, b) }
    fn sync_dir(&mut self, d: &Path) -> std::io::Result<()> { self.0.sync_dir(d) }
    fn remove(&mut self, p: &Path) -> std::io::Result<()> { self.0.remove(p) }
}
#[test]
fn c06_storage_writes_the_table_during_commit() {
    let t = Arc::new(StateTable::new(64));
    let e = Expect { slot_count: 64, profile_id: profile::ACCOUNT };
    let (mut s, _) = Store::open_with(Meddling(MemStorage::default(), t.clone()), Path::new("sp"), &e, &t).unwrap();
    let h = CommitHeader { epoch_id: 1, ingress_record_offset: 0, egress_record_offset: 0, dlq_record_offset: 0, barrier_timestamp_ns: 0, slab_write_offset: 0 };
    s.commit(&t, &h).unwrap();
}

// ---- two threads (the table is `Sync`)

fn both(a: fn(&StateTable), b: fn(&StateTable)) {
    let t = StateTable::new(64);
    std::thread::scope(|s| {
        s.spawn(|| a(&t));
        s.spawn(|| b(&t));
    });
}
#[test]
fn d01_two_threads_write_slot() {
    both(|t| t.write_slot(0, &[1; 64]), |t| t.write_slot(0, &[2; 64]));
}
#[test]
fn d02_two_threads_as_bytes_and_write_slot() {
    both(|t| { black_box(t.as_bytes()[0]); }, |t| t.write_slot(0, &[2; 64]));
}
#[test]
fn d03_two_threads_slotref_setters_of_one_field() {
    both(|t| t.slot(0).set_u64(0, 1), |t| t.slot(0).set_u64(0, 2));
}
#[test]
fn d04_two_threads_read_slot_and_a_setter() {
    both(|t| { black_box(t.read_slot(0)); }, |t| t.slot(0).set_u8(63, 2));
}
#[test]
fn d05_two_threads_load() {
    both(|t| t.load(&[1; 64 * 64]), |t| t.load(&[2; 64 * 64]));
}
/// Control: disjoint bytes of one slot, as the ownership rule asks.
#[test]
fn d06_control_two_threads_disjoint_bytes() {
    both(|t| t.slot(0).set_u8(0, 1), |t| t.slot(0).set_u8(1, 2));
}

```

### `crates/nanocrick-core/tests/m_miri_ants.rs`

```rust
//! Scratch probe: `zoo/ants/src/frames.rs`, compiled in as it stands. No `unsafe` in this file.
#![allow(dead_code)]
#[path = "../../../zoo/ants/src/frames.rs"]
mod frames;
#[test]
fn e01_two_threads_publish() {
    let f = frames::Frames::new(64);
    std::thread::scope(|s| {
        s.spawn(|| (0..20).for_each(|i| f.publish(i, &[1; 64])));
        s.spawn(|| (0..20).for_each(|i| f.publish(i, &[2; 64])));
    });
}
#[test]
fn e02_control_one_publisher_one_reader() {
    let f = frames::Frames::new(64);
    std::thread::scope(|s| {
        s.spawn(|| (0..20).for_each(|i| f.publish(i, &[i as u8; 64])));
        s.spawn(|| (0..20).for_each(|_| { f.take_new(|t, b| assert_eq!(b[0], t as u8)); }));
    });
}
```

### `crates/nanocrick-core/tests/m_native.rs`

```rust
//! Scratch probe, run natively: does the optimiser act on the shared slice? No `unsafe` here.
use nc_core::state::StateTable;
#[inline(never)]
fn before_and_after(b: &[u8], t: &StateTable) -> (u8, u8) {
    let x = b[0];
    t.write_slot(0, &[x + 1; 64]);
    (x, b[0])
}
#[test]
fn n01_reads_before_and_after_a_write() {
    let t = StateTable::new(64);
    let got = before_and_after(t.as_bytes(), &t);
    println!("before, after = {got:?}; the table holds {}", t.read_slot(0)[0]);
}
```
