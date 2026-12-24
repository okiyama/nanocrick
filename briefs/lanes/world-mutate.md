# Lane `world-mutate`

Read `~/projects/card-year-run/briefs/lane-rules.md` first and completely. It binds you: where it and this page differ, ask in your reply; do not guess.

**You build:** `mutate` with its 33 mutation kinds, and `manifest_for_edited` (module `world` of `nc-gym-card`).

**Worktree:** `~/projects/nanocrick-cy-world-mutate` on branch `cc/cy-world-mutate` (already created; work only there). All paths below are relative to it.

**Your files:** every file whose first line is `// lane: world-mutate` (find them with `grep -rlx --include='*.rs' '// lane: world-mutate' gym/card-year`), and new files you add beside them, each starting with the line `// lane: world-mutate`.

**Requirement lines in scope** (in `docs/intent/gym/card-year/`):
- `world/world-specs.md`: the groups "Mutation: request, targets and output", "Mutation kinds" and "Edited streams"

**Read before you write a test:**
- `AGENTS.md` (sections "Cross-Cutting Project Invariants" and "Linked-Intent Development"), `docs/intent/gym/card-year/card-year-design.md`
- `docs/intent/gym/card-year/world/world-design.md` §5 to §8 and §11, `world/world-specs.md`
- `docs/intent/gym/card-year/rules/rules-design.md` §2 and §3 (the record fields each mutation damages and the check it is aimed at)
- `crates/nanocrick-datagen/src/lib.rs`
- the skeleton itself: your own files and the public signatures of the modules you call (`gym/card-year/src/lib.rs` and each `mod.rs`)

**Do not read:** Do not open anything under `gym/card-year/oracle/`.

**Particular to this lane:**
- One test per kind on a small hand-built base stream: the exact bytes changed, the `applied` line, and that nothing else moved. One test that all kinds together on one base touch no message twice.
- Target choice must be a function of the base, the request and the mutation seed alone; test that two runs give identical bytes and that reordering the request changes nothing.
- Tests that need `check`, `generate` or the manifest parser (other lanes) are written now and marked ignored; build manifests with struct literals meanwhile.

**Sequence:**
1. Read. 2. Write the failing tests, one or more per requirement line in scope, each annotated `// @spec <ID>`. 3. Run them; see them fail for the right reason. 4. STOP 1: reply as lane-rules.md says and wait.
5. When told to continue (you may also be told to merge `cc/card-year` first): implement until your tests pass, annotate entry points with `// @spec`, commit on your branch, STOP 2: reply as lane-rules.md says.
A requirement line with two readings is reported, never silently resolved.
