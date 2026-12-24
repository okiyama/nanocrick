---
node: state
---

# Decision: What the Types of `StateTable` Promise

## Context

`StateTable` is one allocation of 64-byte slots that is written through a shared reference. Operators on several stage threads, tick handlers, restore and tests all hold a `&StateTable`, and every write goes through a raw pointer. The code that does this is `unsafe`, and each block carries a `// SAFETY:` comment with the condition it relies on. Several of those conditions are duties of the caller, on methods that are not `unsafe`. A caller in safe Rust can break them without being told, and the program then has undefined behaviour, which safe Rust promises cannot happen.

Nothing in this repository breaks them. The engine takes a slice of the table only while no stage writes, and the handlers of `zoo/ants`, `zoo/petri` and `gym/card-year` were read for the same and found clean. The gap is in what the types promise to the next program.

### The programs

Each was run under miri with both of its aliasing models, Stacked Borrows and Tree Borrows, and reported as undefined behaviour under both. `t` is a `StateTable::new(64)`.

| Case | Program, in safe Rust | What is wrong |
|---|---|---|
| A1 | `let b = t.as_bytes(); t.write_slot(0, &[1; 64]); b[0]` | The slice says its bytes do not change; they do. A release build that reads `b[0]` before and after the write returns the old value twice. |
| A2 | A1 with the write made by `t.load(..)`, by `t.slot(0).set_u8(0, 1)`, `.store(..)` or `.account().set_tx_count(1)`, or by an operator called with `&t` | The same |
| A3 | `fn f(_: &[u8], t: &StateTable) { t.write_slot(0, &[1; 64]) }  f(t.as_bytes(), &t)` | The same; the slice is never read again |
| A4 | `t.load(t.as_bytes())`; a slot's own bytes given to `write_slot` or `SlotRef::store` | Source and destination overlap |
| A5 | A `Storage` that holds a handle to the table and writes a slot inside `write_at`, during `Store::commit(&t, ..)` | The commit has lent the table's bytes to `write_at` |
| T1 | Two threads that share `&t` and touch the same bytes, one of them writing: `write_slot`, `load`, a setter, `read_slot`, `as_bytes` | Data race |
| O1 | Partition `1,1`: the second operator reads `slot.account().total_spend_cents()`, a field the first one owns | Data race. Debug builds do not notice. |
| O2 | The same pipeline: the second operator writes that field through `slot.with_owned(u64::MAX)` | Data race; the wider mask also silences the debug check |
| O3 | The same pipeline: the second operator calls `state.as_bytes()` in its `apply_batch` | Data race |
| N1 | `StateTable::new(u64::MAX)`, then `write_slot(5, ..)`, in a release build | `page_count × 64` wraps to 0; the write goes outside an empty allocation |

### What the design and the code rely on

| Place | Condition | Broken by |
|---|---|---|
| `runtime-design.md` §6.1 | `StateTable` is "shared across stage threads; `Sync`"; `as_bytes`, `write_slot` and `load` are listed as safe `&self` methods with no condition | A1 to A4, T1 |
| `runtime-design.md` §6.1 | `&mut StateSlot` is avoided because two of them to one slot are undefined behaviour. A `&[u8]` beside a write is the same fault and is not mentioned. | A1 to A5 |
| `runtime-design.md` §6.1 | "Debug builds also panic when a byte read or written lies outside the ref's owned mask". True of `get_*` and `set_*`, not of the `AccountRef` getters. | O1 |
| `state.rs`, `unsafe impl Sync` | "Stage threads write pairwise-disjoint bytes (build-time ownership check)". The check compares declared masks, not what an operator does. Whole-table access happens "only while every stage is quiesced". | T1, O1 to O3 |
| `state.rs`, `as_bytes` | "no stage writes while this is read" | A1 to A5, O3 |
| `state.rs`, `read_slot`, `write_slot`, `load` | No other thread writes the slot; "the caller holds the slot exclusively"; "both ranges are in bounds and disjoint; called before any stage starts" | T1, A4 |
| `state.rs`, `byte_ptr` | "the index is in bounds of the allocation (checked above)". It is checked against `slot_count`. | N1 |
| `pipeline/mod.rs`, the `SlotRef` accessors | "the caller's operator owns these bytes" | O1, O2 |

## Decision Elements

**Gates**

- **G1, the tick path keeps its speed** (doc-local). The handlers of `zoo/ants` and `zoo/petri` do no more work per cell or per tick (tenet: mechanical sympathy over schema flexibility).
- **G2, the record path keeps its speed unless a measurement says otherwise** (doc-local). A test on every slot access of every record is not added on the strength of an argument.

**Weighted criteria**

- **C1, cases closed**: major. A case is closed when the program does not compile, or stops with a panic in every build.
- **C2, call sites that change**: major.
- **C3, hosts stay in safe Rust**: moderate. `gym/card-year` rejects the token `unsafe` in all but two of its files, and `zoo/petri` in its handler.
- **C4, can be taken back**: moderate.

### Call sites

Lines of Rust source that match, by `grep`, comments excluded; the first number counts `src/`, the second `tests/`. A dash means none.

| Crate | `as_bytes` | `write_slot` | `read_slot` | `load` | `slot` | `SlotRef` and `AccountRef` setters | tick handlers | `apply_batch` | `Store::commit` |
|---|---|---|---|---|---|---|---|---|---|
| `nanocrick` | 0 + 1 | – | – | 0 + 1 | 0 + 1 | 0 + 1 | – | – | – |
| `nanocrick-core` | 3 + 11 | 1 + 18 | 1 + 9 | 1 + 4 | 1 + 26 | 0 + 57 | 2 + 5 | 1 + 4 | 2 + 36 |
| `nc-cli` | 0 + 1 | 0 + 1 | 0 + 1 | 0 + 1 | 1 + 34 | 12 + 2 | – | 1 + 0 | – |
| `nanocrick-dst` | – | 0 + 1 | – | – | – | 0 + 9 | – | – | – |
| `gym/fraud-velocity` | – | 0 + 1 | 0 + 2 | – | 0 + 1 | 1 + 0 | – | 1 + 0 | – |
| `gym/card-year` | 2 + 10 | 2 + 23 | 1 + 29 | 3 + 5 | 6 + 4 | 10 + 0 | 8 + 6 | – | – |
| `zoo/ants` | 2 + 3 | 0 + 4 | 0 + 4 | 1 + 1 | 3 + 2 | 13 + 0 | 1 + 0 | – | – |
| `zoo/petri` | 5 + 3 | 0 + 2 | 0 + 4 | – | 2 + 2 | – | 1 + 1 | – | – |
| **All** | **41** | **53** | **51** | **17** | **83** | **105** | **24** | **7** | **38** |

`nanocrick-ingress`, `nanocrick-datagen` and `conformance/` use none of them. Two tests of `nanocrick-core` use a table from more than one thread, and one of them asserts that a `SlotRef` can be shared; nothing else does. Downstream, `murmuration` calls `as_bytes` on four lines (three in its simulation, one in a test) and shares no table between threads; `quantum-bio` calls `write_slot` once.

## Options in the Domain

### A. Mark the methods `unsafe` and state the contract

Every method whose condition a caller must keep becomes `unsafe`: `as_bytes`, `write_slot`, `read_slot`, `load`, and the accessors of `SlotRef`.

- **G1, G2**: pass. No instruction changes.
- **C1**: strong. Every case but N1, which needs its own check. The compiler no longer accepts them in safe code.
- **C2**: weak. About 350 lines.
- **C3**: fails in effect. An operator that adds one to a counter needs an `unsafe` block, and the card year and the dish cannot be written under their own rules.
- **C4**: strong. An `unsafe fn` can be made safe later without breaking a caller.

Applied to `as_bytes` alone it costs 41 lines and closes A1 to A4 and O3, because each of them needs the slice.

### B. Writers take `&mut self`, and stage threads get a type of their own

`StateTable` becomes an exclusive handle: `write_slot`, `load` and a new `slot_mut` take `&mut self`, `as_bytes(&self)` stays safe, and a tick handler receives `&mut StateTable`. Operators receive a `StageTable`, which offers `slot(id)` under the operator's mask and nothing else, and `SlotRef` checks the mask on every read and write in every build.

- **G1**: passes. A handler's refs carry constant masks, so the check folds away.
- **G2**: open. Operators' masks are values known at run time, so each access of each record gains a test. It must be measured in `gym/fraud-velocity`.
- **C1**: strong. All cases but N1. A5 closes too: while the commit borrows the table, nobody else can hold it mutably.
- **C2**: weak. All 24 tick handlers, the 7 `apply_batch` signatures, 53 `write_slot`, 17 `load` and those of the `slot` and setter lines that write, and the functions between them that pass `&StateTable` on. `TickHandler`, `Operator`, `StateTable` and `SlotRef` break for every dependent.
- **C3**: strong. No host needs `unsafe`.
- **C4**: weak.

### C. Keep the methods safe and return something other than a slice

- **A copy.** `copy_to(&self, out)` fills a buffer of the caller's. It closes A1 to A4 if `as_bytes` is no longer safe to call. It cannot be the only way to read the table: `zoo/petri` would copy its whole table on every tick to publish the few cells that changed, so G1 fails.
- **A closure.** `with_bytes(|b| ..)` closes nothing. The closure can capture `&t`, and `t.with_bytes(|b| { t.write_slot(0, &[1; 64]); b[0] })` is A1 again.
- **A guard.** `bytes()` returns a guard that counts itself in the table, and every writer panics while the count is not zero. The callers of `as_bytes` hardly change. Every setter tests the count, on the tick path and on the record path, so G1 and G2 fail; and a count does not order two threads, so T1 and O1 to O3 stay.

### D. Leave the types and document the conditions

- **G1, G2, C2, C3, C4**: pass or strong. Only documents change.
- **C1**: weak. No case closes. "Callers must not" on a safe method is not a contract in Rust: the reader of a program without `unsafe` is entitled to assume that none is needed. It is defensible because no known program is affected, and every option but this one breaks callers.

## Selection

**The part of A that concerns the slice, with the copy of C beside it, and four narrow changes; B stays open as a separate decision.** Six signatures or bodies change:

1. `StateTable::as_bytes` becomes `unsafe`. Its contract: while the slice is in use, nothing writes the table.
2. `StateTable::copy_to(&self, out: &mut [u8])` is added, the counterpart of `load`. It is the way to read the table in bulk from safe code.
3. `StateTable` is no longer `Sync`, and with it `SlotRef` and `AccountRef` are neither `Send` nor `Sync`. The table then follows the rule of `std::cell::Cell`: shared and written on one thread, with no reference into its contents. The pipeline shares it between its stage threads through a private wrapper, whose `unsafe impl Send` states the ownership rule.
4. `StateTable::new` panics above 2^32 slots, the limit of `domain_id` and of the savepoint format.
5. The `AccountRef` getters check the owned mask in debug builds, as every other accessor does.
6. `SlotRef::with_owned` can only narrow the mask.

| Case | Result |
|---|---|
| A1 to A4 | Closed. Without `unsafe` they do not compile. |
| A5 | **Left.** Reachable only by a program that drives a `Store` itself and hands its `Storage` a handle to the same table. The table of a pipeline is private to the run. |
| T1 | Closed. It does not compile. |
| O1, O2 | **Left in release builds.** Debug builds panic. |
| O3 | Closed as written. The same operator can still reach foreign bytes through `state.read_slot` or `state.slot`, so the case behind it is O1. |
| N1 | Closed. It panics in every build. |

What it costs:

| Caller | Change |
|---|---|
| `nanocrick-core` | Three `unsafe` blocks in `savepoint.rs`, the wrapper in `exec.rs`; in the tests 11 lines that read the table, two tests that share it between threads, and one operator that widens its mask on purpose |
| `nanocrick`, `nc-cli` | One line of a test each |
| `zoo/ants` | One copy through `copy_to`, one `unsafe` block around the capture and the publication; three test lines |
| `zoo/petri` | One copy through `copy_to`, four `unsafe` blocks; the source check of its handler admits `unsafe` for `as_bytes` and nothing else; three test lines |
| `gym/card-year` | Twelve lines of test code, by `copy_to` or `slot(0).as_ptr()`. It stays free of `unsafe`. |
| `conformance/`, `gym/fraud-velocity`, `nanocrick-dst` | None |
| `murmuration` | Four lines, when it moves its pin |
| `quantum-bio` | None |

The published API breaks in three places: `as_bytes`, the auto traits of three types, and `with_owned` for a caller that widened a mask. No version has been released.

Speed is not at risk on the tick path. `as_bytes` compiles to what it did, `copy_to` is the copy that `zoo/ants` makes already, and the masks its handler and that of `zoo/petri` pass are constants. The record path gains one AND per operator call. The new checks in the getters exist in debug builds only.

**Why not B at once.** B is the design in which no case is left, and it is a redesign: it changes both handler traits and puts a check on the record path whose price nobody has measured. O1 and O2 cannot be closed for less. A mask check in release builds without the `StageTable` would leave `apply_batch` holding the whole table, and a `StageTable` without the check would leave the accessors open. The selected part does not stand in its way: B would make `as_bytes` safe again, which breaks no caller, and nothing else selected here would have to be undone for it.

## Fit with marking tick handlers

`docs/intent/core/runtime/decisions/tick-handler-dirty-pages.md`, where adopted, adds a second kind of tick handler, whose `MarkingTable` marks the pages it hands out. The two fit together. `MarkingTable` offers no `as_bytes` and hides the `StateTable`, so it opens none of the cases above, and it needs nothing of what is changed here. They meet in one sentence of that design: a handler may take `SlotRef`s and hand them to scoped threads of its own. A `SlotRef` is `Copy`, so two threads could then hold the same slot, which is T1. With both adopted, such a handler computes on its threads from copies and writes the slots on the thread that called it.
