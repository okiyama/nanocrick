---
node: runtime
---

# Decision: How the Runtime Learns Which Pages a Tick Handler Wrote

*The choice below is a recommendation and awaits the project owner.*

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

- **G1**: passes, and further than any option that marks pages: a write through a raw pointer, or by an operator into a slot that is not its record's, reaches the savepoint too.
- **G2**: passes.
- **C1**: weak. The commit costs the table: in the card year's year, 32,219 slot pages where the handler and the records account for 1,027 (*Measurements*). The host's remedies trade away recovery distance (fewer barriers) or the reason the handler exists (work that joins slots). A barrier with no TICK since the last commit to its target is still incremental.
- **C2**: strong. No code.
- **C3**: strong. Nothing to remove.
- **C4**: strong. Nothing to do.
- **C5**: weak.

Its cost is felt only where commits are frequent and the handler is quick. While the card year's settlement handler scanned the whole table, a trial of page marking showed no gain in the whole run above the noise (`gym/card-year/BREAKS.md`, B-047); with a handler that visits only the accounts it must, commits are most of the run (`gym/card-year/RESULTS.md`, year).

### B. The handler names the pages it wrote

`StateTable` gains `mark_dirty(domain_id)`, and a handler that declares itself precise calls it for each slot it writes. Under `--verify-ownership` the runtime copies the table before the call and compares it afterwards, and halts on a changed page that was not named.

- **G1**: eliminated. A forgotten call is a missed page, and the comparison finds it only in a run that has the check on and reaches the forgotten path. Always comparing would be option D.

### C. The write accessors mark while a handler runs

The table carries a page bitmap and a flag. The runtime sets the flag around the call, and while it is set a write marks its page. This can be done in every write accessor (`SlotRef` setters and `store`, `AccountRef` setters, `write_slot`, `load`), if wanted only when the bytes differ, or once where `StateTable::slot` hands out the slot, as option E does. No handler changes its types, and an existing handler that writes little gains at once.

- **G1**: passes for safe writes, as long as every method that can write remembers the flag.
- **G2**: passes only as an option that a handler switches on. Applied to every handler, it adds work to each of the several writes per entity that a simulation makes, and ends in the same full commit.
- **C1**: strong.
- **C2**: weak in the setters, which are the operators' own, so that every slot write of every record tests the flag, also in pipelines without a handler. Partial where the slot is handed out: `StateTable::slot` is not on the runtime's record path, but an operator that uses it pays the test. The bitmap is part of the shared table, so its words are atomic.
- **C3**: partial. No new type, but a branch in each accessor, and every accessor added later must remember it.
- **C4**: strong. One builder call.
- **C5**: strong in the setters, partial where the slot is handed out. There a handler that reads through `slot` marks what it reads, and nothing tells its author.

### D. The runtime compares the table with a copy

The runtime keeps a second copy of the table as of the last commit, compares page by page at each barrier that follows a TICK, and marks the pages that differ.

- **G1**: passes, and covers writes through raw pointers and stray operator writes, as options A and F do.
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

- **G1**: passes. An unmarked write does not compile. What remains is outside the handler's safe code: a pointer from `SlotRef::as_ptr` used for another slot or after the call, and an operator that breaks its purity contract by writing another slot than its record's through `apply_batch(&StateTable)`. No option but A, D and F carries such a write into the savepoint.
- **G2**: passes. `TickHandler`, `StateTable` and the exhibits do not change.
- **C1**: strong.
- **C2**: strong. The mark is made when a slot is taken, in a type operators never see. `SlotRef` is unchanged.
- **C3**: strong. One trait, one type and one builder method; without them the runtime is that of option A.
- **C4**: partial. The handler changes its trait and its table type, and must read through `read_slot` where it does not mean to write. Code that is generic over handlers, such as a probe that wraps one, changes its bound.
- **C5**: partial. A slot taken for writing marks its page even if no byte changes.

### F. The commit writes the chunks whose hash changed

The runtime marks the whole table after every handler call, as in A. An in-place commit then hashes every marked 64 KiB chunk before it writes, compares each leaf with the target file's cached leaf, and writes only the chunks that differ. The store holds the cached leaves of both files already.

- **G1**: passes, for every write whoever makes it, as in A.
- **G2**: passes. No caller changes, and a handler that rewrites the table pays one comparison of 32 bytes per chunk.
- **C1**: partial. Writing and syncing follow the change by 64 KiB, so one changed slot writes 1,024 slots; hashing stays in proportion to the table.
- **C2**: strong.
- **C3**: strong. No public item. The commit's order changes: hashing must come before the slot writes, where state LLD §5 lets it overlap the writeback.
- **C4**: strong. Nothing to do.
- **C5**: partial. The unit is the chunk.

## Measurements

The program is the card year over its year: 132 MB of slots in 32,219 pages, 367 commits, 8,785 TICKs. Three release builds differ only in the option: A; F; and page marking when a slot is handed out, which writes the pages option E writes. Each run processed the same ingress in a fresh directory, and every run produced the same digest.

| | A | F | E |
|---|---|---|---|
| Slot pages written per in-place commit (median) | 32,219 | 12,640 | 1,027 |
| Whole process, four runs, s | 75.0, 91.5, 92.4, 133.4 | 34.8, 36.1, 89.4, 162.3 | 13.0, 21.3, 35.2, 88.9 |
| Whole process, median, s | 91.9 | 62.8 | 28.2 |
| One in-place commit in the first run, median, ms | 161 | 75 | 16 |
| of which hashing, writing, syncing, ms | 11, 26, 123 | 10, 15, 51 | 5, 6, 5 |

**How far these go.** The page counts are exact and repeat. The times are an indication only: four runs of each build, on a WSL2 machine that other work loaded more and more (load average 3 to 4 at the start of the first round's runs, 24 to 52 at the start of the last round's), measured with `CLOCK_MONOTONIC_RAW`. In each of the four rounds E was the fastest build; F was faster than A in three and slower in the last. A measurement on a quiet machine is outstanding.

The split shows where the time of A goes: into syncing what was written, not into hashing. F removes the part of that which lies in unchanged chunks. The pages the settlement handler writes are spread over the table: the chunks that hold them are more than a third of all, and F writes twelve times the pages E does.

## Selection

**Option E.** G1 removes B. F would be preferred if its whole run came within 15 % of E's, because it is safe whatever a handler or an operator does and asks nothing of any caller. It does not: its median run took more than twice as long. Of the others, A fails C1, D keeps a cost in proportion to the table, and C puts a test on slot writes that have nothing to do with a handler, or marks what a handler only reads. E alone is strong on both major criteria, and rests on the compiler where C rests on each method remembering to mark.

It has three prices. The handler's author makes an edit, once, in the program that wants the smaller commit. A page taken and not changed is written. And a write that breaks the rules, by `unsafe` or by an operator into a foreign slot, is no longer carried into the savepoint by chance: `--verify-ownership` does not see an operator's write to another slot either, so a program that moves its handler over should know that its operators make none.

F and E do not exclude each other. F would still shorten the commits of a `TickHandler` that writes little, and can be decided on its own.

Consequences for the programs that use the runtime:

| Caller | Handler | What option E asks of it |
|---|---|---|
| `nc-rust`, `conformance/`, `gym/fraud-velocity` | none | Nothing. |
| `zoo/ants`, `zoo/petri` | `TickHandler`; `StateTable::load` inside `on_tick` | Nothing. Every commit writes the whole table. |
| `gym/card-year` | `TickHandler` that writes little | Nothing to keep building. To commit only what settlement writes: the handler, the wrapper of its fault probe and the bounds of its `assemble` name the marking trait, its tests build a `MarkingTable` over their tables, and its attacks meet partial commits. |
| `nanocrick-dst` | no-op `TickHandler` | Nothing for the property suite. The marking suite compares the two kinds of handler. |
| `murmuration`, `quantum-bio` | none | Nothing. |

The decision turns on *mechanical sympathy over schema flexibility*: two handler interfaces are less convenient than one, and the hot path pays nothing for them. Taking it back means deleting the trait, the type and the builder method; a handler that used them becomes a `TickHandler`, with the same state and larger commits, and savepoints are the same bytes either way.
