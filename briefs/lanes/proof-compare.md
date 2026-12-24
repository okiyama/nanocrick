# Lane `proof-compare`

Read `~/projects/card-year-run/briefs/lane-rules.md` first and completely. It binds you: where it and this page differ, ask in your reply; do not guess.

**You build:** `compare`, the comparison of a run with the oracle and its disagreement report, and the suite `oracle` (module `proof` of `nc-gym-card`).

**Worktree:** `~/projects/nanocrick-cy-proof-compare` on branch `cc/cy-proof-compare` (already created; work only there). All paths below are relative to it.

**Your files:** every file whose first line is `// lane: proof-compare` (find them with `grep -rlx --include='*.rs' '// lane: proof-compare' gym/card-year`), and new files you add beside them, each starting with the line `// lane: proof-compare`.

**Requirement lines in scope** (in `docs/intent/gym/card-year/`):
- `proof/proof-specs.md`: the group "Comparison with the oracle"

**Read before you write a test:**
- `AGENTS.md` (sections "Cross-Cutting Project Invariants" and "Linked-Intent Development"), `docs/intent/gym/card-year/card-year-design.md`
- `docs/intent/gym/card-year/proof/proof-design.md` §2, §9 and the Decisions table, `proof/proof-specs.md`
- `docs/intent/gym/card-year/rules/rules-design.md` §2 to §4 (to render a disagreement as slot kind, account and field)
- `crates/nanocrick-core/src/savepoint.rs` for the image and export formats
- the skeleton itself: your own files and the public signatures of the modules you call (`gym/card-year/src/lib.rs` and each `mod.rs`)

**Do not read:** Use the oracle only through its public interface (`proof-design.md` §9.1, `gym/card-year/oracle/src/lib.rs`); do not read the rest of its source.

**Particular to this lane:**
- Test with a fake model behind the same interface (the comparison's core takes the model as a parameter): equal outputs pass; one differing byte in a slot, in egress, in the dead letters, a missing record and an extra record are each reported at the right place.
- A comparison that had nothing to compare is not a pass.

**Sequence:**
1. Read. 2. Write the failing tests, one or more per requirement line in scope, each annotated `// @spec <ID>`. 3. Run them; see them fail for the right reason. 4. STOP 1: reply as lane-rules.md says and wait.
5. When told to continue (you may also be told to merge `cc/card-year` first): implement until your tests pass, annotate entry points with `// @spec`, commit on your branch, STOP 2: reply as lane-rules.md says.
A requirement line with two readings is reported, never silently resolved.
