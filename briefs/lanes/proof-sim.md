# Lane `proof-sim`

Read `~/projects/card-year-run/briefs/lane-rules.md` first and completely. It binds you: where it and this page differ, ask in your reply; do not guess.

**You build:** the suites `attack sim` and `attack power`: seeded sweeps of the card year's pipeline over the engine's in-memory fault-injecting storage, with crashes and torn writes at every storage operation, bit flips, stalled sinks and lost unsynced writes, each judged by what a restart then does (module `proof` of `nc-gym-card`).

**Worktree:** `~/projects/nanocrick-cy-proof-sim` on branch `cc/cy-proof-sim` (already created; work only there). All paths below are relative to it.

**Your files:** `gym/card-year/src/proof/sim.rs`, `power.rs` and `gym/card-year/tests/proof-sim.rs`, and new files you add beside them, each starting with the line `// lane: proof-sim`.

**Requirement lines in scope** (in `docs/intent/gym/card-year/`):
- `proof/proof-specs.md`: the groups "Runner", "Crashes, tears, flips and stalls" and "Lost unsynced writes"

**Read before you write a test:**
- `AGENTS.md` (sections "Cross-Cutting Project Invariants" and "Linked-Intent Development"), `docs/intent/gym/card-year/card-year-design.md`
- `docs/intent/gym/card-year/proof/proof-design.md` §1, §6 (all of it, closely), §9, §14 and the Decisions table, `proof/proof-specs.md` sections 5 and 6
- `docs/intent/gym/card-year/engine/engine-design.md` §5 (`assemble`, `Seams`, `check_images`, `start`, `Wrappers`)
- the engine's simulator: `crates/nanocrick-dst/src/` (`storage.rs`, `io.rs`, `world.rs`, `seeds.rs`) and how its own suite uses it (`crates/nanocrick-dst/tests/`)
- `docs/intent/gym/card-year/gym/card-year/src/proof/compare.rs`, `check.rs`, `suite.rs` (what a sweep judges with, and the report it fills)
- the skeleton itself: your own files and the public signatures of the modules you call (`gym/card-year/src/lib.rs` and each `mod.rs`)

**Do not read:** Do not open anything under `gym/card-year/oracle/src/`: call the oracle through `nc_gym_card_oracle`'s public interface only. Do not edit files of another lane; if you need something from one, say so in your report.

**Particular to this lane:**
- Merged and green on `cc/card-year` (your worktree starts there): the codecs (`wire`), the operators (`ops`), settlement (`settle`), `assemble`, `check_images` and `start` (`run`), the generator, manifest, stream checker (`world`), the whole oracle (`gym/card-year/oracle`), the kill schedule (`proof/schedule.rs`, `plan.rs`), the invariant checker (`proof/check.rs`), the comparison with the oracle (`proof/compare.rs`), the matrix, fixtures and source scan. NOT merged yet, still being written in their own worktrees: lane `proof-core` (the binary's commands `generate`, `run`, `export`, `report`, the digest, the run directory, the dispatcher `attack_cmd.rs`, `scale.rs`), lane `proof-kill` (`probe.rs`, `life.rs`, `parent.rs`, `suite.rs`, `kills.rs`) and lane `world-mutate`. Their public signatures are in the skeleton; their bodies are `todo!()` in your worktree. A test that needs one of them is written now and marked `#[ignore = "needs lane <name>"]`; you will be told when to merge `cc/card-year` again.
- Design §1.3 binds every suite: it reports how many cases it planned, how many landed and how many assertions were actually evaluated, and it fails when a count is below its floor. A case that did not run is never a pass. An earlier harness tonight counted passes for cases that never ran: for each of your assertions, write the test that fails when the assertion is skipped.
- The source scan (`cargo test -p nc-gym-card --lib proof::scan`) fails the build for a clock, a hash map or hash set, floating point, or `unsafe` outside `src/proof/probe.rs`, in sources and tests alike. Run it before each stop.
- The claim under attack: after any injected fault, a restart either refuses loudly with a named error, or resumes and ends with the state, egress and dead letters of an unfaulted run (judged against the oracle and the unfaulted digest). A restart that succeeds silently on damaged data is a break of the engine or of the card year's guards: record it exactly (seed, operation index, what was damaged, what the restart did) and report it under "Engine findings"; do not weaken the assertion to make the sweep pass.
- Tonight's probes of the bare engine found that damage to committed sink bytes is not noticed on restart (reported as B-003 in `gym/card-year/BREAKS.md`). Expect your sweeps to meet it. `start` has guards (sinks must exist when an image is valid; the end checks compare counts); say plainly which damage the guards catch and which they do not.
- Sweeps run in process on the simulator, with no child process and no real file: keep one case cheap, and make the number of cases a function of the scale (`scale.rs`), not a constant in the suite.

**Sequence:**
1. Read. 2. Write the failing tests, one or more per requirement line in scope, each annotated `// @spec <ID>`. 3. Run them; see them fail for the right reason. 4. STOP 1: reply as lane-rules.md says and wait.
5. When told to continue (you may also be told to merge `cc/card-year` first): implement until your tests pass, annotate entry points with `// @spec`, commit on your branch, STOP 2: reply as lane-rules.md says.
A requirement line with two readings is reported, never silently resolved.
