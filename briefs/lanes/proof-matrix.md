# Lane `proof-matrix`

Read `~/projects/card-year-run/briefs/lane-rules.md` first and completely. It binds you: where it and this page differ, ask in your reply; do not guess.

**You build:** the topology matrix, the fixtures table with its coverage floor, and the determinism checks including the source scan (module `proof` of `nc-gym-card`).

**Worktree:** `~/projects/nanocrick-cy-proof-matrix` on branch `cc/cy-proof-matrix` (already created; work only there). All paths below are relative to it.

**Your files:** every file whose first line is `// lane: proof-matrix` (find them with `grep -rlx --include='*.rs' '// lane: proof-matrix' gym/card-year`), and new files you add beside them, each starting with the line `// lane: proof-matrix`.

**Requirement lines in scope** (in `docs/intent/gym/card-year/`):
- `proof/proof-specs.md`: the groups "Matrix", "Determinism" and "4. Fixtures and coverage floor"

**Read before you write a test:**
- `AGENTS.md` (sections "Cross-Cutting Project Invariants" and "Linked-Intent Development"), `docs/intent/gym/card-year/card-year-design.md`
- `docs/intent/gym/card-year/proof/proof-design.md` §3, §7, §11.1, §15, `proof/proof-specs.md`
- `docs/intent/gym/card-year/engine/engine-design.md` §2 and §5.1 (topologies and `assemble`)
- `docs/intent/gym/card-year/world/world-design.md` §2 and §8 (parameters and mutation kinds the fixtures use)
- `conformance/runner/src/matrix.rs` (the existing matrix runner)
- the skeleton itself: your own files and the public signatures of the modules you call (`gym/card-year/src/lib.rs` and each `mod.rs`)

**Do not read:** Do not open anything under `gym/card-year/oracle/` beyond the public signatures in its `lib.rs`.

**Particular to this lane:**
- The source scan is testable alone now: write it against a planted sample first.
- Most other tests need the generator and the pipeline; write them now and mark them ignored.

**Sequence:**
1. Read. 2. Write the failing tests, one or more per requirement line in scope, each annotated `// @spec <ID>`. 3. Run them; see them fail for the right reason. 4. STOP 1: reply as lane-rules.md says and wait.
5. When told to continue (you may also be told to merge `cc/card-year` first): implement until your tests pass, annotate entry points with `// @spec`, commit on your branch, STOP 2: reply as lane-rules.md says.
A requirement line with two readings is reported, never silently resolved.
