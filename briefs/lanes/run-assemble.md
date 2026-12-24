# Lane `run-assemble`

Read `~/projects/card-year-run/briefs/lane-rules.md` first and completely. It binds you: where it and this page differ, ask in your reply; do not guess.

**You build:** `assemble` and `check_images`, with the run constants derived from a manifest (module `run` of `nc-gym-card`).

**Worktree:** `~/projects/nanocrick-cy-run-assemble` on branch `cc/cy-run-assemble` (already created; work only there). All paths below are relative to it.

**Your files:** `gym/card-year/src/run/assemble.rs`, `constants.rs`, `images.rs` (every file whose first line is `// lane: run-assemble`) and `gym/card-year/tests/run-assemble.rs`, and new files you add beside them, each starting with the line `// lane: run-assemble`.

**Requirement lines in scope** (in `docs/intent/gym/card-year/`):
- `engine/engine-specs.md`: the groups "Assembly: `assemble`" and "Start: the image check `check_images`"

**Read before you write a test:**
- `AGENTS.md` (sections "Cross-Cutting Project Invariants" and "Linked-Intent Development"), `docs/intent/gym/card-year/card-year-design.md`
- `docs/intent/gym/card-year/engine/engine-design.md` (all), `engine/engine-specs.md`
- `docs/intent/gym/card-year/world/world-design.md` §6 and §11 (the `Manifest` you are given)
- the engine: `crates/nanocrick-core/src/pipeline/mod.rs` (`PipelineBuilder`, `Source`, `Sink`, `TickHandler`, `RunReport`), `savepoint.rs` (`Storage`, `validate_bytes`, the header, `Store::open_migrating_with`), `restore.rs`, `crates/nanocrick-dst/src/` (`SimStorage`, `SimSource`, `SimSink`), and `~/projects/card-year-run/recon/engine-api.md`
- `~/projects/card-year-run/reports/engine-probes.md`, sections E1 and E5 (what the bare engine does in the cases `check_images` exists for)
- the skeleton itself: your own files and the public signatures of the modules you call (`gym/card-year/src/lib.rs` and each `mod.rs`)

**Do not read:** Do not open anything under `gym/card-year/oracle/`. The files of lane `run-start` (the rest of `src/run/`) are another agent's: read their signatures, do not edit them.

**Particular to this lane:**
- Test on the simulator's in-memory seams and on hand-built image bytes: one test per refusal of `check_images`, one per pair of adjacent rows of its order, and each of `Absent`, `Invalid`, `Valid`.
- Build a `Manifest` in tests with the struct literal (its fields are public); do not wait for the parser.
- Tests that need the real operators or `Settlement` (other lanes) are written now and marked ignored.

**Sequence:**
1. Read. 2. Write the failing tests, one or more per requirement line in scope, each annotated `// @spec <ID>`. 3. Run them; see them fail for the right reason. 4. STOP 1: reply as lane-rules.md says and wait.
5. When told to continue (you may also be told to merge `cc/card-year` first): implement until your tests pass, annotate entry points with `// @spec`, commit on your branch, STOP 2: reply as lane-rules.md says.
A requirement line with two readings is reported, never silently resolved.
