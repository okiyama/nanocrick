---
node: runtime
---

# Decision: How the Runtime Learns Which Pages a Tick Handler Wrote

## Context

A savepoint commit writes and hashes the 4 KiB pages that changed since the target file was last written. For operators the runtime knows those pages without asking: it marks the page of every record it dispatches. A tick handler is different. It is called with the whole slot table and may write any slot, so no dispatch names its pages, and the runtime must learn them in another way or assume the worst.

The worst case is always correct: mark every page after each call. Its price is a commit whose size is the table and not the change. For a handler that advances every entity of a simulation the two are the same. For a handler that settles accounts they are not. The card year (`gym/card-year`) puts a TICK before every CHECKPOINT, its handler writes a small part of a large table, and every one of its commits writes and hashes all of it (`gym/card-year/RESULTS.md`). The price also grows with the table, so adding accounts that do nothing makes every savepoint dearer.

The risk is on the other side. A page that a handler changed and nobody marked is missing from the savepoint. The commit hashes only marked chunks, so the error can show as a file that fails validation at the next restore, or, where the stale leaf matches the stale page, as a file that validates and holds old state. Nothing reports it when it happens.

## Decision Elements

**Gates**

- **G1, no silent miss** (doc-local). A handler in safe Rust cannot change a page that stays unmarked, and this does not depend on its author remembering a rule or on a test being run.
- **G2, whole-table handlers are untouched** (doc-local). A handler that rewrites most of the table on each TICK, as those of `zoo/ants` and `zoo/petri` do, or replaces it with `StateTable::load`, compiles unchanged and does no more work per TICK or per commit.

**Weighted criteria**

- **C1, commit cost follows the change**: major. After a TICK a commit costs what the handler wrote, not what the table holds (tenet: mechanical sympathy over schema flexibility).
- **C2, nothing added to the record path**: major. Operators write slots through the same `SlotRef` as handlers, once or more per record, and throughput is what the crate is chosen for (the same tenet).
- **C3, small and removable**: moderate. What is added can be taken out again without touching a caller that does not use it.
- **C4, little work for a handler that wants it**: moderate. Moving an existing handler over is a local edit.
- **C5, precision**: minor. A page that was marked and not changed costs one page write, never correctness.

## Options in the Domain

### A. Mark the whole table; the size of the commit is the host's concern

The runtime marks every page after each handler call. The design says so, and a host that finds its commits too large places its CHECKPOINTs further apart, sends fewer TICKs, keeps its table small, or does the work in operators.

- **G1**: passes. No page can be missed.
- **G2**: passes.
- **C1**: weak. The commit costs the table. The host's remedies trade away recovery distance (fewer barriers) or the reason the handler exists (work that joins slots). A barrier with no TICK since the last commit to its target is still incremental.
- **C2**: strong. No code.
- **C3**: strong. Nothing to remove.
- **C4**: strong. Nothing to do.
- **C5**: weak.

### B. The handler names the pages it wrote

`StateTable` gains `mark_dirty(domain_id)`, and a handler that declares itself precise calls it for each slot it writes. Under `--verify-ownership` the runtime copies the table before the call and compares it afterwards, and halts on a changed page that was not named.

- **G1**: eliminated. A forgotten call is a missed page, and the comparison finds it only in a run that has the check on and reaches the forgotten path. Always comparing would be option D.

### C. The write accessors mark while a handler runs

The table carries a page bitmap and a flag. The runtime sets the flag around the call, and every write accessor (`SlotRef` setters and `store`, `AccountRef` setters, `write_slot`, `load`, and `as_ptr` for the whole slot) tests the flag and marks its page, if wanted only when the bytes differ. No handler changes, and an existing handler that writes little gains at once.

- **G1**: passes. All safe writes go through these accessors.
- **G2**: passes only as an option that a handler switches on. Applied to every handler, it adds a mark, and for precision a comparison, to each of the several writes per entity that a simulation makes, and ends in the same full commit.
- **C1**: strong.
- **C2**: weak. The accessors are the operators' accessors, so every slot write of every record tests the flag, also in pipelines without a handler. The bitmap is shared by whichever threads write, so its words are atomic.
- **C3**: partial. No new type, but a branch in each accessor, and every accessor added later must remember it.
- **C4**: strong. One builder call.
- **C5**: strong. Unchanged bytes need no mark.

### D. The runtime compares the table with a copy

The runtime keeps a second copy of the table as of the last commit, compares page by page at each barrier that follows a TICK, and marks the pages that differ.

- **G1**: passes, and is the only option that also covers writes through raw pointers.
- **G2**: passes only as an option that a pipeline switches on. A handler that changes every page pays for the comparison and for refreshing the copy.
- **C1**: partial. Hashing and writing follow the change, but each commit still reads the table twice over, and memory doubles.
- **C2**: strong.
- **C3**: strong. It is contained in the terminal stage.
- **C4**: strong. One builder call.
- **C5**: strong.

### E. A second kind of handler, whose table marks what it hands out

A `MarkingTickHandler` receives a `MarkingTable` in place of the `&StateTable`. The only ways to a writable slot are `slot(id)`, `write_slot(id, bytes)` and `load(bytes)`, and each marks its pages in the terminal stage's private dirty bitmap before it returns. Reading is a separate method that returns a copy and marks nothing. The `StateTable` behind it cannot be reached. `TickHandler` stays as it is and keeps the whole-table mark.

```rust
fn on_tick(&mut self, _id: u64, ts: u64, table: &MarkingTable<'_>) {
    let before = table.read_slot(7);            // marks nothing
    if due(&before, ts) {
        table.slot(7).set_u64(0, ts);           // marks page 0
    }
}
```

- **G1**: passes. An unmarked write does not compile. What remains is `unsafe`: a pointer from `SlotRef::as_ptr` used for another slot or after the call.
- **G2**: passes. `TickHandler`, `StateTable` and the exhibits do not change.
- **C1**: strong.
- **C2**: strong. The mark is made when a slot is taken, in a type operators never see. `SlotRef` is unchanged.
- **C3**: strong. One trait, one type and one builder method; without them the runtime is that of option A.
- **C4**: partial. The handler changes its trait and its table type, and must read through `read_slot` where it does not mean to write. Code that is generic over handlers, such as a probe that wraps one, changes its bound.
- **C5**: partial. A slot taken for writing marks its page even if no byte changes.

## Selection

**Option E.** G1 removes B. Of the rest, E alone is strong on both major criteria: A fails C1, D keeps a cost in proportion to the table, and C puts a test on every slot write of every record for the sake of a handler that most pipelines do not have. E rests on the compiler where C rests on each accessor remembering to mark.

It costs the handler's author an edit, and some precision. Both are accepted: the edit is made once, by the program that wants the smaller commit, and a page marked too many is written, not lost.

Consequences for the programs that use the runtime:

| Caller | With option E |
|---|---|
| `nc-rust`, `conformance/`, `gym/fraud-velocity` | None. They register no handler. |
| `zoo/ants`, `zoo/petri` | None. They stay `TickHandler`s with whole-table commits, and `StateTable::load` inside `on_tick` works as before. |
| `gym/card-year` | None until it moves its settlement over. Then the handler, the wrapper of its fault probe and the bounds of its `assemble` name the marking trait, its tests build a `MarkingTable` over their tables, and partial commits come within reach of its attacks. |
| `nanocrick-dst` | Its no-op handler is unchanged. It gains the comparison of the two kinds of handler. |
| `murmuration`, `quantum-bio` | None, also when they move their pins. Neither registers a handler. |

The decision turns on *mechanical sympathy over schema flexibility*: two handler interfaces are less convenient than one, and the hot path pays nothing for them. Removing it later means deleting the trait, the type and the builder method; a handler that used them goes back to `TickHandler`, with the same state and larger commits, and savepoints are the same bytes either way.
