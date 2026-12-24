# Lane `world-params`

Read `~/projects/card-year-run/briefs/lane-rules.md` first and completely. It binds you: where it and this page differ, ask in your reply; do not guess.

**You build:** the generator's data: `WorldParams` with its parameter sets and refusals, the manifest (text form, parser, identity), the error type, and the write discipline of the two files (module `world` of `nc-gym-card`).

**Worktree:** `~/projects/nanocrick-cy-world-params` on branch `cc/cy-world-params` (already created; work only there). All paths below are relative to it.

**Your files:** every file under `gym/card-year/src/world/` whose first line is `// lane: world-params` and `gym/card-year/tests/world-params.rs`, and new files you add beside them, each starting with the line `// lane: world-params`.

**Requirement lines in scope** (in `docs/intent/gym/card-year/`):
- `world/world-specs.md`: the groups "Parameters and refusals", "Manifest" and "Files and durability"

**Read before you write a test:**
- `AGENTS.md` (sections "Cross-Cutting Project Invariants" and "Linked-Intent Development"), `docs/intent/gym/card-year/card-year-design.md`
- `docs/intent/gym/card-year/world/world-design.md` (all), `world/world-specs.md`
- `docs/intent/gym/card-year/rules/rules-design.md` §2 (run parameters and their bounds)
- the skeleton itself: your own files and the public signatures of the modules you call (`gym/card-year/src/lib.rs` and each `mod.rs`)

**Do not read:** Do not open anything under `gym/card-year/oracle/`. The other files of `src/world/` belong to the lanes `world-gen`, `world-check` and `world-mutate`.

**Particular to this lane:**
- The manifest printed in world-design.md §6.1 is a known answer: `Manifest::parse` of that text and `to_bytes` back must give the same bytes, and its `identity` is the SHA-256 of them.
- The parser accepts exactly the canonical text and refuses everything else with exit code 65: test a missing line, a repeated line, a reordered line, a value out of range, a trailing space, a missing final line feed, CR LF, a count that does not add up, an unknown `kind`.
- The write discipline (temporary name, write, sync, rename, directory sync, never overwrite) is tested through the file seam the design names, with a recording implementation.

**Sequence:**
1. Read. 2. Write the failing tests, one or more per requirement line in scope, each annotated `// @spec <ID>`. 3. Run them; see them fail for the right reason. 4. STOP 1: reply as lane-rules.md says and wait.
5. When told to continue (you may also be told to merge `cc/card-year` first): implement until your tests pass, annotate entry points with `// @spec`, commit on your branch, STOP 2: reply as lane-rules.md says.
A requirement line with two readings is reported, never silently resolved.
