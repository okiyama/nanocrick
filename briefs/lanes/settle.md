# Lane `settle`

Read `~/projects/card-year-run/briefs/lane-rules.md` first and completely. It binds you: where it and this page differ, ask in your reply; do not guess.

**You build:** `Settlement`, the tick handler that performs the settlement step (module `settle` of `nc-gym-card`).

**Worktree:** `~/projects/nanocrick-cy-settle` on branch `cc/cy-settle` (already created; work only there). All paths below are relative to it.

**Your files:** every file whose first line is `// lane: settle` (find them with `grep -rlx --include='*.rs' '// lane: settle' gym/card-year`), and new files you add beside them, each starting with the line `// lane: settle`.

**Requirement lines in scope** (in `docs/intent/gym/card-year/`):
- `engine/engine-specs.md`: facet TICK
- `rules/rules-specs.md`: facets SETTLE and STMT

**Read before you write a test:**
- `AGENTS.md` (sections "Cross-Cutting Project Invariants" and "Linked-Intent Development"), `docs/intent/gym/card-year/card-year-design.md`
- `docs/intent/gym/card-year/rules/rules-design.md` §1, §2, §4, §6 to §11 and its worked example, `rules/rules-specs.md`
- `docs/intent/gym/card-year/engine/engine-design.md` §4 and §6, `engine/engine-specs.md`
- the engine's tick contract: `crates/nanocrick-core/src/pipeline/mod.rs` (trait `TickHandler` and its doc comment), `crates/nanocrick-core/src/pipeline/exec.rs` around the handler call, requirement `NC-CORE-RT-083` in `docs/intent/core/runtime/runtime-specs.md`, and `~/projects/card-year-run/recon/engine-api.md`
- the skeleton itself: your own files and the public signatures of the modules you call (`gym/card-year/src/lib.rs` and each `mod.rs`)

**Do not read:** Do not open anything under `gym/card-year/oracle/` or its worktrees: the oracle is an independent reading of the same rules and must stay one.

**Particular to this lane:**
- The handler's writes must be a function of the TICK's fields and the table's bytes alone: no field of `Settlement` may change between calls (the kill schedule will catch a handler that remembers).
- Test on hand-built tables: the worked example, every state in the confirm and post rules and their order, several days closed by one TICK, every cycle day, the due date at month ends and in February 2028, TICKs that are not effective, the bytes a step may not touch, and the asserted bounds.
- No allocation per call beyond what the engine leaf's design allows; every sum wraps.

**Sequence:**
1. Read. 2. Write the failing tests, one or more per requirement line in scope, each annotated `// @spec <ID>`. 3. Run them; see them fail for the right reason. 4. STOP 1: reply as lane-rules.md says and wait.
5. When told to continue (you may also be told to merge `cc/card-year` first): implement until your tests pass, annotate entry points with `// @spec`, commit on your branch, STOP 2: reply as lane-rules.md says.
A requirement line with two readings is reported, never silently resolved.
