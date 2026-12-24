# Lane `proof-core`

Read `~/projects/card-year-run/briefs/lane-rules.md` first and completely. It binds you: where it and this page differ, ask in your reply; do not guess.

**You build:** the `card-year` command line, the run directory, the digest, and the commands `generate`, `mutate`, `check-stream`, `run`, `export` and `report` (module `proof` of `nc-gym-card`).

**Worktree:** `~/projects/nanocrick-cy-proof-core` on branch `cc/cy-proof-core` (already created; work only there). All paths below are relative to it.

**Your files:** every file whose first line is `// lane: proof-core` (find them with `grep -rlx --include='*.rs' '// lane: proof-core' gym/card-year`), and new files you add beside them, each starting with the line `// lane: proof-core`.

**Requirement lines in scope** (in `docs/intent/gym/card-year/`):
- `proof/proof-specs.md`: the groups "Commands", "Run directory", "Digest" and "What `run` checks"

**Read before you write a test:**
- `AGENTS.md` (sections "Cross-Cutting Project Invariants" and "Linked-Intent Development"), `docs/intent/gym/card-year/card-year-design.md`
- `docs/intent/gym/card-year/proof/proof-design.md` §1 to §4, §12 and the Decisions table, `proof/proof-specs.md` section 1
- `docs/intent/gym/card-year/engine/engine-design.md` §5 (the functions you call and their outcome)
- `docs/intent/gym/card-year/world/world-design.md` §5.4, §6 and §11
- `crates/nanocrick-cli/src/` for how `savepoint export` is produced, and `gym/fraud-velocity/src/` for how a sibling command line in this repository is written and tested
- the skeleton itself: your own files and the public signatures of the modules you call (`gym/card-year/src/lib.rs` and each `mod.rs`)

**Do not read:** Do not open anything under `gym/card-year/oracle/` beyond the public signatures in its `lib.rs`.

**Particular to this lane:**
- This lane is what the reader meets first: `card-year run` must print a short summary and one digest line, and say plainly what it did not do.
- Argument parsing is by hand and fully tested (every flag, every refusal, nothing touched on a usage error).
- The digest must be testable alone on three byte strings; give it a known-answer test.
- Tests that run a real pipeline need other lanes; write them now and mark them ignored.

**Sequence:**
1. Read. 2. Write the failing tests, one or more per requirement line in scope, each annotated `// @spec <ID>`. 3. Run them; see them fail for the right reason. 4. STOP 1: reply as lane-rules.md says and wait.
5. When told to continue (you may also be told to merge `cc/card-year` first): implement until your tests pass, annotate entry points with `// @spec`, commit on your branch, STOP 2: reply as lane-rules.md says.
A requirement line with two readings is reported, never silently resolved.
