# For the inspector: `claude/prop-tickdirty` (B-047, a tick handler whose table marks the pages it hands out)

Nothing was inspected between STOP A and this file.

## STOP A: design and requirement lines (`53e6331`, inspected; revised in `b6ab818`)

Blocking findings of `run-notes/reports/m-prop-tickdirty-A.md`, and where each is closed:

| Finding | Closed by |
|---|---|
| B1, `ORACLE-018` false as worded | The line fixes the case: a page changed between the second and third commit and marked by nothing after the first |
| B2, `RT-096` contradicts `ORACLE-018` | `RT-096` is limited to handlers in safe code and operators that write only their record's slot |
| B3, `RT-093` provable by a test of nothing | The line names three probes and a twin that builds, covers `SlotRef` and `AccountRef`; the property itself is `RT-087` |
| B4, no line on what a commit writes | `RT-086` counts slot-region `write_at` calls at `Storage`; `RT-085` is pinned the same way |
| B5, only the end of a restored run compared | `ORACLE-016` compares every image committed after a restart |
| B6, older lines that speak of "a case" | Limited to property cases; `ORACLE-021` lists the lines that hold for a marking case |
| B7, no floors, one defective subject | `ORACLE-019` (floors), `ORACLE-018` and `ORACLE-020` (one defective subject per comparison) |

## STOP B: failing tests (`d1b5a75`, NOT inspected)

Against `d1b5a75`, `--test marking_tick_handler`: 4 passed, 12 failed, all on assertions; `--test tick_handler`: 6 passed.
The four that passed there pin what already held: `RT-085` (B-047's missing test), `RT-101`, `RT-102`, and `RT-027`/`RT-028`
for the marking kind. They do not show the change; they hold behaviour that it must not alter.

## STOP C: the code (`9d00342`; requirement markers and one design clause in the commit after it)

- `MarkingTable` holds a `RefCell<&mut DirtyBitmap>`: marks go to the terminal stage's private bitmap, and the view is not `Sync`.
- `slot` checks the range first and marks second. An id past the table can lie on its last page, so the other order would mark on a panic.
- `load` marks after `StateTable::load`, which refuses a wrong length before it copies.
- `Deref` to `StateTable`, the declaration-only stand-in of STOP B, is gone; the doctest probes hold that.
- The builder keeps one field per kind; `build` refuses both set, after its other usage checks and before the id ranges.

## Assertions and the defective subject that makes each fail

| Assertion | Defective subject |
|---|---|
| Pages marked by `slot`, `write_slot`, `load`; panics; page count (`RT-087` to `RT-094`, `RT-100`) | The declarations of `d1b5a75`, which mark and check nothing: these tests fail on them |
| Exact pages per in-place commit (`RT-086`) | The same declarations (too few pages); a runtime that marks the whole table (too many) |
| Whole table after a `TickHandler` (`RT-085`) | None run. Removing `mark_all_dirty()` in `exec.rs` is the subject to try |
| Comparison without faults (`ORACLE-015`) | `page_4` in `sim.rs`: an `as_ptr` write of slot 300 through slot 0 (`ORACLE-018`) |
| Comparison under faults (`ORACLE-016`) | The same write made only after a restart (`ORACLE-020`) |
| Floors (`ORACLE-019`) | `Reach::default()` for too many cases |
| Run checks (`ORACLE-021`) | A run result with one observation altered per rule |

