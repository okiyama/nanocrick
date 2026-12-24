# Lane `proof-check`

Read `~/projects/card-year-run/briefs/lane-rules.md` first and completely. It binds you: where it and this page differ, ask in your reply; do not guess.

**You build:** `check`, the evaluation of the invariants V1 to V18 over committed images (module `proof` of `nc-gym-card`).

**Worktree:** `~/projects/nanocrick-cy-proof-check` on branch `cc/cy-proof-check` (already created; work only there). All paths below are relative to it.

**Your files:** every file whose first line is `// lane: proof-check` (find them with `grep -rlx --include='*.rs' '// lane: proof-check' gym/card-year`), and new files you add beside them, each starting with the line `// lane: proof-check`.

**Requirement lines in scope** (in `docs/intent/gym/card-year/`):
- `proof/proof-specs.md`: the group "Invariants"
- `rules/rules-specs.md`: facet INV, the lines on V1 to V18 and their scope (INV-001 to INV-024, INV-029)

**Read before you write a test:**
- `AGENTS.md` (sections "Cross-Cutting Project Invariants" and "Linked-Intent Development"), `docs/intent/gym/card-year/card-year-design.md`
- `docs/intent/gym/card-year/rules/rules-design.md` §2, §4 and §7, `rules/rules-specs.md` (facet INV, and "WIRE: slots")
- `docs/intent/gym/card-year/proof/proof-design.md` §8, `proof/proof-specs.md`
- `crates/nanocrick-core/src/savepoint.rs` for the image file format (header, where slot 0 starts)
- the skeleton itself: your own files and the public signatures of the modules you call (`gym/card-year/src/lib.rs` and each `mod.rs`)

**Do not read:** The checker is the second line of evidence beside the oracle and must not borrow its reading of the rules: do not open anything under `gym/card-year/oracle/`, `gym/card-year/src/ops/` or `gym/card-year/src/settle/`.

**Particular to this lane:**
- Test each invariant twice: on a hand-built table where it holds, and on the same table with one field it reads changed, which must be reported with invariant, slot and field.
- Clean barriers are decided from the ingress by structure, as the design says; test the skip count.

**Sequence:**
1. Read. 2. Write the failing tests, one or more per requirement line in scope, each annotated `// @spec <ID>`. 3. Run them; see them fail for the right reason. 4. STOP 1: reply as lane-rules.md says and wait.
5. When told to continue (you may also be told to merge `cc/card-year` first): implement until your tests pass, annotate entry points with `// @spec`, commit on your branch, STOP 2: reply as lane-rules.md says.
A requirement line with two readings is reported, never silently resolved.
