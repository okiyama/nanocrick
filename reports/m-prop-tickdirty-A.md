# Inspection A: `cc/m-prop-tickdirty` at `53e6331` (a tick handler whose table marks the pages it hands out)

**Counts.** 17 new lines (`NC-CORE-RT-085`..`096`, `NC-DST-SIM-ORACLE-014`..`018`), 3 reworded (`RT-027`, `RT-060`, `FAULT-005`), 1 decision document, 3 design documents. **7 blocking, 13 non-blocking, 3 forks.**
**Verdict on the one failure that must be impossible:** I could not make a marking handler in safe Rust change a page unmarked, using the API as designed. The design is sound. The lines and the simulator suite do not yet hold it: one line is false as worded, two contradict each other, and the suite is weaker than it reads.
Short ids: `RT-` = `NC-CORE-RT-`, `STATE-` = `NC-CORE-STATE-`, `ORACLE-`/`FAULT-`/`STOR-` = `NC-DST-SIM-…`.

## A. Attempts to defeat it on paper

| Attempt | Result | Line that forbids it | Would a test notice? |
|---|---|---|---|
| `StateTable::write_slot`, `slot`, `load` from the handler | no access to the table | 093 | only if the test is written the right way (B3) |
| Reach the table through `SlotRef` or `AccountRef` (`SlotRef` holds a private `&StateTable` in the source) | not possible with the listed methods | **none**: 093 speaks of `MarkingTable` only | no (B3) |
| `SlotRef` kept after `on_tick` | does not compile: `SlotRef<'_>` borrows the view, whose lifetime the handler cannot name | none; stated in §4 for `as_ptr` only | no |
| `MarkingTable::load` | marks every page | 090 | unit test yes; simulator suite poorly (B7) |
| A second handle to the pipeline's table | the pipeline makes its table itself; an operator sees `&StateTable` only within `apply_batch` | n/a | n/a |
| Write through `read_slot` | returns a copy | 091 (marks nothing); no line says that it returns the slot's bytes | through 096 |
| A handler of the new kind with the old kind's access | separate traits; the builder keeps one handler | 093, 095 | 095 yes |
| First call after a restore | marks reach both accumulators at the next barrier; `D_other` is all ones | 086 + STATE-004 + STATE-035 | weakly (B5) |
| Mark reaches one accumulator only | excluded by STATE-004 | STATE-004, 015 | yes, before a restore |
| A commit between two ticks | the barrier clears the private bitmaps after merging | 086 + STATE-004 | 015 |
| Panic after half the pages are marked | the run ends with no commit; the table is dropped | RT-028 (either kind) | the existing test covers the old kind only; no line asks for the new kind |
| `unsafe`: `as_ptr` used for another slot | possible, and the design says so | none can | n/a |
| **An operator** that writes another slot through `apply_batch(&StateTable)`, in safe Rust | **unmarked.** A breach of the purity contract (ABI LLD §9). `--verify-ownership` does not see it. The whole-table mark hides it in every interval with a TICK; a marking handler stops hiding it | none | no |

The last row is not a hole in the new type, but it is a silent miss that the switch exposes. The card year's own `engine-design.md` §8, request 5, names it. The decision document does not mention it, neither under G1 nor under Consequences.

## BLOCKING

**B1. `ORACLE-018` is false as worded.** "When a marking case is run with a handler that changes a slot byte on a page that neither it nor a dispatched record marks before the next commit, the harness shall report the case as failed." The images can still be right: (a) the first commit to each file writes every page; (b) a commit writes the marks of *two* epochs, so a page missed in epoch k is written at commit k if it was marked in k−1, and reaches the other file if it is marked in k+1. A correct harness then has nothing to report. In a model of §7.4 (section "Evidence") the line's condition held in 394 of 1,500 cases, and in 165 of those no image differed at any commit. *Fix:* fix the case instead of the condition: "Given a stream with at least three commits, where between the second and third commit the handler changes a byte on a page that no record or handler marks after the first commit, …".

**B2. `RT-096` contradicts `ORACLE-018`.** 096 requires equal files wherever the handlers "leave the same table at every TICK". The defective handler of 018 (an `as_ptr` write without a mark) leaves the same table, and 018 requires the files to differ. 096 is also false for a chain with the stray operator write of section A. *Fix:* add to 096 "whose handlers write the table in safe code only, and whose operators write only the slot of the record they are given".

**B3. `RT-093` can be tested by something that proves nothing, and it covers one type of three.** "a `MarkingTickHandler` that writes a slot by a `StateTable` method shall fail to build": `slot`, `write_slot` and `load` exist under the same names on both types, so `table.write_slot(..)` builds, and must. If `MarkingTable` had `Deref<Target = StateTable>`, a test using those names would not see it. A must-not-compile test also passes on a typing mistake. *Fix:* name the probe: "`StateTable::write_slot(table, id, &bytes)`, `table.as_bytes()` and `table.mark_all_dirty()` with `table: &MarkingTable` shall each fail to build, and the same handler with `MarkingTable::write_slot` shall build". Extend the first clause to `SlotRef` and `AccountRef`. Add the property itself as a line: "Every method reachable in safe code from a `&MarkingTable` that can change a table byte shall mark that byte's page before it returns."

**B4. No line says what a commit after a marking handler writes, so nothing observable holds the purpose of the change.** 086 speaks of "the terminal stage's private dirty bitmap", which no public item shows; 087 says "not … on account of". A runtime that marks every page after a marking handler passes 088–096 and all of 014–018, since those compare contents only. *Fix:* a line such as "When a CHECKPOINT commits in place to a file whose leaf cache the committer holds, and no whole-table request is pending, the slot-region `write_at` calls seen by the pipeline's `Storage` shall cover exactly the pages of records dispatched and pages marked by `MarkingTable` since that file's last commit." The counting place exists (`PipelineBuilder::storage`), and the test needs a third commit. The same count, equal to `page_count`, pins 085, the gap that the original finding (`BREAKS.md` B-047) names.

**B5. After a kill and restore, only the end of the run is compared.** 016 compares "egress, DLQ and export" of the last run. §10 of the same document rejects exactly that: "the end of a run can hide what a barrier in the middle had wrong". Unnoticed defect: marks made after a restore do not reach the restored file's accumulator, and a later mark repairs the page. *Fix:* add to 016 "and every image committed after a restart shall equal the image the reference run committed for the same epoch" (state LLD §7 makes them equal).

**B6. The marking case contradicts older lines that speak of "a case" or "a faulted scenario" without a limit.** Only `FAULT-005` was reworded. Still in force:
- `ORACLE-008`: "for the first run and for each restart, … a no-op tick handler or none".
- `ORACLE-007`: TICKs "at the rates of §7.2" (1%); §7.4 says 5%.
- `FAULT-007`: a faulted scenario's bytes equal "the scenario's baseline run", which `FAULT-026` runs with "no tick handler"; 016 demands the reference run instead.
- `FAULT-024`: a `TornWrite` only at an operation of "the baseline run's operation log"; §7.4 draws from the marking run's log.
- `ORACLE-009`..`013`: "After a case's last run" the state equals the oracle's, which models no handler.

*Fix:* limit these lines to property cases, and say which harness lines (`RUN-006`, `RUN-008`, `RUN-010`..`012`, `STOR-011`..`013`) apply to a marking case.

**B7. The suite has no floor for the situation it exists for, and one defective subject for three assertions.** `ORACLE-017` counts step kinds only. Nothing requires an in-place commit after a TICK, or a commit that leaves pages out. In the model about a third of the cases have no in-place commit after a TICK, and a third have one page, where nothing can be missed. Record marks hide much of the rest:

| Defect | Cases that notice it | Chance that 64 cases stay silent |
|---|---|---|
| `load` marks nothing | 2% | 29% |
| `write_slot` marks nothing | 14% | about 0 |
| `slot` marks nothing | 21% | about 0 |
| every write unmarked (018's handler) | 16% | about 0 |

018 also does not say which assertion must fail: 015's images, 015's number of commits, or 016's end state. *Fix:* floors, as a line, on cases with an in-place commit after a TICK whose slot writes leave out at least one page, per step kind; tables above 1,024 slots with few records between barriers; and one defective subject for each of 015 and 016.

## NON-BLOCKING

1. **Markers.** `RT-027` and `RT-060` stay `[x]` while they name `marking_tick_handler`, `MarkingTickHandler` and `MarkingTable`, which do not exist in the code. `FAULT-005` is `[x]` with its new exception.
2. **Coverage, design without a line:** `slot` returns a ref to slot `domain_id` that owns every byte; `read_slot` returns the slot's 64 bytes; `slot_count` returns the table's; the view is not `Sync`; `SlotRef`s may go to scoped threads; the closure implementation of `MarkingTickHandler`; `load` with a wrong length; fault placement and the rates of §7.4 (5% TICKs, 0 to 64 steps, a quarter with none, a load every 16th).
3. **Existing callers.** 085 keeps what the runtime does after a `TickHandler`. No line says that `TickHandler`, `StateTable` and `SlotRef` keep their signatures, or that a program written against the engine before the change builds unmodified. By the design it has to do nothing (one edge: a glob import of the prelude beside another glob that exports `MarkingTable`). G2 is a gate in the decision and deserves a line.
4. **Stale text elsewhere.** `gym/card-year/engine/engine-design.md` §4.4 cites `RT-027` for the whole-table mark, which is `RT-085` here. `zoo-design.md` §2.4: "The runtime offers one `TickHandler` per pipeline". `petri-design.md` §9: "Precise tracking for a handler is a runtime feature … not something a consumer can add". `abi-design.md` §9: ticks, "which only the runtime's `TickHandler` receives". The `@spec` of the test `handler_writes_reach_in_place_commits_and_survive_a_restore` needs 085.
5. **Decision, option D:** "is the only option that also covers writes through raw pointers" is wrong. Option A covers them too, and stray operator writes as well. This understates A.
6. **Decision, option A lacks its numbers, for and against.** `RESULTS.md` (year, WSL2, one run): median commit 163 ms, 367 commits, 58.7 s for the whole process, so commits look like most of the run. `BREAKS.md` B-047: in an earlier trial of page marking "the whole run showed no gain above the noise", before the handler was made faster. A reader needs both.
7. **Decision, option C is argued in its dearest form** (a test in every `SlotRef` setter). Marking where `StateTable` hands out a slot is not considered.
8. **Compound lines:** 089 and 090 (contents and mark), 015 (count and two files), 027 (four behaviours, as before the delta).
9. **086** also says "no other bit"; only a test inside the crate can see that. B4's line would replace it.
10. **087** states a cause ("on account of"). Observable form: B4.
11. **Fresh-author wording** in the Consequences table: "works as before", "stays as it is", "None until it moves its settlement over", "also when they move their pins".
12. **CHANGELOG.** `AGENTS.md` asks for an entry when the public API of a published crate changes. The delta does not mention it.
13. Ids are unique and in range, the form is right, there are no measured numbers in lines and no real brands.

## B. Is the choice argued fairly?

Mostly. Option E follows from the gates and criteria, and A is allowed to pass both gates. A's real strength is understated (items 5 and 6). **An option that is not considered and is cheaper to take back:** keep the whole-table mark, hash every chunk, and write only the chunks whose new leaf differs from the target's cached leaf. The store already holds both leaf caches. It adds no public type, no second table and no work for any caller, it covers raw pointers and stray operator writes, and existing handlers gain at once. Its price: hashing stays proportional to the table, writes go by 64 KiB, and hashing must come before the writes (state LLD §5 orders them the other way, to overlap the writeback). Whether that is enough depends on how a commit's time splits between hashing and writing, which the document does not give.

## D. The test each line implies, and a defect it would miss

| Line | Test that fails without it | Defect it misses |
|---|---|---|
| 085 | handler writes nothing; the third commit writes `page_count` pages (counted at `Storage`) | none, if counted there; comparing contents misses it |
| 086, 087 | in-crate bitmap test, or B4's count | over-marking, if only files are compared |
| 088, 089, 091, 092, 094 | public: `MarkingTable::new` with the caller's bitmap | the runtime passes the handler another bitmap (needs 015) |
| 090 | the same, reading all words | tail bits, if only `page_count` bits are read |
| 093 | must-not-compile, paired with a must-compile | B3 |
| 095 | both orders, and the same kind twice | which *marking* applies after a mixed pair, if only calls are counted |
| 096, 015 | images at every commit | over-marking; whatever record marks hide (B7) |
| 016 | end state after faults | B5 |
| 014, 017 | seeds and step counts | a step that ran where no commit depended on it |

Asked directly: "exactly the marked pages": no line (B4). "Equal to whole-table marking at every barrier": 096 and 015. "The same after a kill and restore": at the end only (B5). "What is marked under each kind": 085 and 086, without a place to count (B4).

## E and FORKS

1. **Taken for writing (chosen), or bytes changed.** Differ on `table.slot(7)` with no setter call: marked, or not. The chosen reading is the cheaper one to take back: narrowing it later makes commits smaller and breaks no caller. 088 and 089 exclude the other reading clearly.
2. **Last call wins (chosen), or the builder refuses.** Differ on `.tick_handler(a).marking_tick_handler(b)`: `b` runs, or `build` fails. Here the *rejected* reading is the cheaper one to take back for a mixed pair: allowing it later breaks nobody, refusing it later breaks programs, and a handler dropped in silence is hard to notice. For two calls of `tick_handler`, last-wins is what the code does today, so refusing would change existing behaviour. 095 excludes refusal, though only by implication ("the pipeline shall call"); "`build` shall succeed" would say it.
3. **`ORACLE-017`, "over the suite's default cases".** With `NC_SIM_CASES=1` (the reproduction command), does the floor apply? One reading makes every reproduction fail. Not stated.

## Where I looked hardest, evidence, and what I did not check

- Hardest: the API's lifetimes and reachability, the two-epoch accumulators, and 018 against 096.
- I read source as well as documents (`state.rs`, `pipeline/mod.rs`, parts of `exec.rs`, some tests), read only, to confirm what safe code can reach. Nothing was compiled and no test was run.
- **Evidence for B1 and B7** is my own model, not the harness: `/tmp/claude-1000/s/284837932927/scratchpad/mk/sim.py` (6,000 cases per defect) and `sim2.py` (1,500). It assumes what §7.4 leaves open: step kinds and slots drawn uniformly, 0 to 64 steps uniform, half the cases Zipf. Read the percentages as sizes, not as measurements.
- Not checked: whether the zoo or the card year would build after the change, the wasm build, the cost of the new type. I did not open `spike-tick-dirty.md`, so as not to be led by it.
