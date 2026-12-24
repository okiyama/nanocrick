# Lane `world-check`

Read `~/projects/card-year-run/briefs/lane-rules.md` first and completely. It binds you: where it and this page differ, ask in your reply; do not guess.

**You build:** `check`, the stream checker of the properties W1 to W16 (module `world` of `nc-gym-card`).

**Worktree:** `~/projects/nanocrick-cy-world-check` on branch `cc/cy-world-check` (already created; work only there). All paths below are relative to it.

**Your files:** every file whose first line is `// lane: world-check` (find them with `grep -rlx --include='*.rs' '// lane: world-check' gym/card-year`), and new files you add beside them, each starting with the line `// lane: world-check`.

**Requirement lines in scope** (in `docs/intent/gym/card-year/`):
- `world/world-specs.md`: the group "The stream checker"

**Read before you write a test:**
- `AGENTS.md` (sections "Cross-Cutting Project Invariants" and "Linked-Intent Development"), `docs/intent/gym/card-year/card-year-design.md`
- `docs/intent/gym/card-year/world/world-design.md` §5 to §8 and §11, `world/world-specs.md`
- `docs/intent/gym/card-year/rules/rules-design.md` §2, §3 and §9
- the skeleton itself: your own files and the public signatures of the modules you call (`gym/card-year/src/lib.rs` and each `mod.rs`)

**Do not read:** Do not open anything under `gym/card-year/oracle/`. The checker calls neither the generator nor any model: it is a function of a file and a manifest.

**Particular to this lane:**
- Build small streams by hand in tests (a handful of accounts and days) through the `wire` helpers, one clean stream and one per property that breaks exactly that property at a known position. Build the `Manifest` with a struct literal.
- The checker must survive any file: arbitrary bytes, a partial last record, counts that overflow.

**Sequence:**
1. Read. 2. Write the failing tests, one or more per requirement line in scope, each annotated `// @spec <ID>`. 3. Run them; see them fail for the right reason. 4. STOP 1: reply as lane-rules.md says and wait.
5. When told to continue (you may also be told to merge `cc/card-year` first): implement until your tests pass, annotate entry points with `// @spec`, commit on your branch, STOP 2: reply as lane-rules.md says.
A requirement line with two readings is reported, never silently resolved.
