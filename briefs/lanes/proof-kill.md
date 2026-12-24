# Lane `proof-kill`

Read `~/projects/card-year-run/briefs/lane-rules.md` first and completely. It binds you: where it and this page differ, ask in your reply; do not guess.

**You build:** the probe (wrappers over the four seams and the handler that keep `epochs.tsv` and carry out one planned SIGKILL or pause), the parent that starts lives and checks every kill, and the suite `kills` with what every suite reports (module `proof` of `nc-gym-card`).

**Worktree:** `~/projects/nanocrick-cy-proof-kill` on branch `cc/cy-proof-kill` (already created; work only there). All paths below are relative to it.

**Your files:** every file under `gym/card-year/src/proof/` whose first line is `// lane: proof-kill` and `gym/card-year/tests/proof-kill.rs`, and new files you add beside them, each starting with the line `// lane: proof-kill`.

**Requirement lines in scope** (in `docs/intent/gym/card-year/`):
- `proof/proof-specs.md`: the groups "Probe", "Kill runs", "Checks after a kill", "What every suite reports" and "Suite `kills`"

**Read before you write a test:**
- `AGENTS.md` (sections "Cross-Cutting Project Invariants" and "Linked-Intent Development"), `docs/intent/gym/card-year/card-year-design.md`
- `docs/intent/gym/card-year/proof/proof-design.md` §1, §2, §5 (all of it, closely) and the Decisions table, `proof/proof-specs.md` sections 1 and 2
- `docs/intent/gym/card-year/engine/engine-design.md` §5 (`Wrappers`, `start`)
- the engine's commit and restore sequences: `crates/nanocrick-core/src/savepoint.rs`, `restore.rs`, `pipeline/exec.rs`, `pipeline/io.rs`; `conformance/runner/src/crash.rs` and `cell.rs` (the existing kill harness and `run_limited`)
- `~/projects/card-year-run/reports/engine-probes.md` and the probe crate it describes, `~/projects/card-year-run/probes/src/seams.rs` and `main.rs`: a working self-killing harness against this engine, written tonight as a throwaway. Learn from it; do not copy its workload.
- the skeleton itself: your own files and the public signatures of the modules you call (`gym/card-year/src/lib.rs` and each `mod.rs`)

**Do not read:** Do not open anything under `gym/card-year/oracle/`. Seed-to-plan derivation, the plan grammar and the survivor prediction are lane `proof-schedule`'s: call them as the skeleton declares them.

**Particular to this lane:**
- A self-directed SIGKILL needs one `unsafe` foreign call to `kill`; it is allowed in `src/proof/probe.rs` and nowhere else.
- The harness must not be able to fool itself: a kill that did not land is counted apart and never as passed; every assertion reports how many cases actually evaluated it and fails below its floor; the expected survivor comes from the plan and the life's evidence file, never from the image it is compared with.
- Hold the design's tables of commit and restore calls against the real engine in a test of your own: a toy pipeline (a trivial operator and tick handler on a small table), the probe around its seams, and the recorded call names compared with the tables for a creation commit, a rewrite after a restart and a commit from the cache, and for restores with two, one and no image.
- Tests that kill a real card-year run need other lanes; write them now against the toy pipeline AND, ignored until the merge, against `start`. Include a deliberately broken subject (a tick handler that keeps a counter in memory) that the kill checks must catch.

**Sequence:**
1. Read. 2. Write the failing tests, one or more per requirement line in scope, each annotated `// @spec <ID>`. 3. Run them; see them fail for the right reason. 4. STOP 1: reply as lane-rules.md says and wait.
5. When told to continue (you may also be told to merge `cc/card-year` first): implement until your tests pass, annotate entry points with `// @spec`, commit on your branch, STOP 2: reply as lane-rules.md says.
A requirement line with two readings is reported, never silently resolved.
