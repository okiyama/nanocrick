# Lane `proof-attacks`

Read `~/projects/card-year-run/briefs/lane-rules.md` first and completely. It binds you: where it and this page differ, ask in your reply; do not guess.

**You build:** the suite `attack engine`: the attacks N1 to N12 of design §10, which need no payment rule: each attack is carried out against the bare engine, to show what the engine does, and against the card year's `start`, to show whether the guard holds (module `proof` of `nc-gym-card`).

**Worktree:** `~/projects/nanocrick-cy-proof-attacks` on branch `cc/cy-proof-attacks` (already created; work only there). All paths below are relative to it.

**Your files:** `gym/card-year/src/proof/engine_attacks.rs` and `gym/card-year/tests/proof-attacks.rs` (create it), and new files you add beside them, each starting with the line `// lane: proof-attacks`.

**Requirement lines in scope** (in `docs/intent/gym/card-year/`):
- `proof/proof-specs.md`: the group "Engine attacks"

**Read before you write a test:**
- `AGENTS.md` (sections "Cross-Cutting Project Invariants" and "Linked-Intent Development"), `docs/intent/gym/card-year/card-year-design.md`
- `docs/intent/gym/card-year/proof/proof-design.md` §1, §10 (closely), §12.1, §13 and §14, `proof/proof-specs.md` section 5
- `docs/intent/gym/card-year/engine/engine-design.md` §5 (the start checks 1 to 8, `lock_dir`, `check_images`, the end checks)
- `docs/intent/gym/card-year/gym/card-year/BREAKS.md` (B-001 to B-004: what the bare engine did tonight) and `~/projects/card-year-run/reports/engine-probes.md` with the throwaway probe crate it describes, `~/projects/card-year-run/probes/src/` (learn the scenarios from it; do not copy its workload, and do not add it to the repository)
- the engine: `crates/nanocrick-core/src/savepoint.rs`, `restore.rs`, `pipeline/mod.rs`, `pipeline/exec.rs`
- the skeleton itself: your own files and the public signatures of the modules you call (`gym/card-year/src/lib.rs` and each `mod.rs`)

**Do not read:** Do not open anything under `gym/card-year/oracle/src/`: call the oracle through `nc_gym_card_oracle`'s public interface only. Do not edit files of another lane; if you need something from one, say so in your report.

**Particular to this lane:**
- Merged and green on `cc/card-year` (your worktree starts there): the codecs (`wire`), the operators (`ops`), settlement (`settle`), `assemble`, `check_images` and `start` (`run`), the generator, manifest, stream checker (`world`), the whole oracle (`gym/card-year/oracle`), the kill schedule (`proof/schedule.rs`, `plan.rs`), the invariant checker (`proof/check.rs`), the comparison with the oracle (`proof/compare.rs`), the matrix, fixtures and source scan. NOT merged yet, still being written in their own worktrees: lane `proof-core` (the binary's commands `generate`, `run`, `export`, `report`, the digest, the run directory, the dispatcher `attack_cmd.rs`, `scale.rs`), lane `proof-kill` (`probe.rs`, `life.rs`, `parent.rs`, `suite.rs`, `kills.rs`) and lane `world-mutate`. Their public signatures are in the skeleton; their bodies are `todo!()` in your worktree. A test that needs one of them is written now and marked `#[ignore = "needs lane <name>"]`; you will be told when to merge `cc/card-year` again.
- Design §1.3 binds every suite: it reports how many cases it planned, how many landed and how many assertions were actually evaluated, and it fails when a count is below its floor. A case that did not run is never a pass. An earlier harness tonight counted passes for cases that never ran: for each of your assertions, write the test that fails when the assertion is skipped.
- The source scan (`cargo test -p nc-gym-card --lib proof::scan`) fails the build for a clock, a hash map or hash set, floating point, or `unsafe` outside `src/proof/probe.rs`, in sources and tests alike. Run it before each stop.
- Each attack has two halves and two verdicts. Against the bare engine the suite records what happens; where the design says the engine is known to fail (two processes on one savepoint, a resume on another stream, damaged committed sinks, a forged far-forward epoch), the suite must SHOW the failure (the duplicated or missing records, the accepted foreign image), not assume it: if the bare engine no longer fails, the suite says so and that half fails, because the documented break would be stale. Against `start` the suite requires the refusal with its exact error code, and that nothing in the run directory changed.
- These attacks are the in-repository reproduction of B-001 to B-004, which today are described in words only. Say in your STOP 2 report, for each of the four, the attack's name, the command that reproduces it and what a reader should see, so that `BREAKS.md` can point at it.
- Two processes on one directory need real child processes; everything else should run in process. A child is the test binary itself or the `card-year` binary of lane proof-core (ignored until merged); no shell scripts.

**Sequence:**
1. Read. 2. Write the failing tests, one or more per requirement line in scope, each annotated `// @spec <ID>`. 3. Run them; see them fail for the right reason. 4. STOP 1: reply as lane-rules.md says and wait.
5. When told to continue (you may also be told to merge `cc/card-year` first): implement until your tests pass, annotate entry points with `// @spec`, commit on your branch, STOP 2: reply as lane-rules.md says.
A requirement line with two readings is reported, never silently resolved.
