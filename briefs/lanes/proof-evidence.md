# Lane `proof-evidence`

Read `~/projects/card-year-run/briefs/lane-rules.md` first and completely. It binds you: where it and this page differ, ask in your reply; do not guess.

**You build:** the suite `attack external` (kills that come from outside the process), the suite `attack mutants` (deliberately broken variants of the card year that the suites must catch), the evidence files `BREAKS.md` and `RESULTS.md` as the suites write and check them, and the tiers (module `proof` of `nc-gym-card`).

**Worktree:** `~/projects/nanocrick-cy-proof-evidence` on branch `cc/cy-proof-evidence` (already created; work only there). All paths below are relative to it.

**Your files:** `gym/card-year/src/proof/external.rs`, `mutants.rs`, `evidence.rs` and `gym/card-year/tests/proof-evidence.rs`, and new files you add beside them, each starting with the line `// lane: proof-evidence`.

**Requirement lines in scope** (in `docs/intent/gym/card-year/`):
- `proof/proof-specs.md`: the groups "Kills from outside", "Mutants", "Evidence files" and "Tiers"

**Read before you write a test:**
- `AGENTS.md` (sections "Cross-Cutting Project Invariants" and "Linked-Intent Development"), `docs/intent/gym/card-year/card-year-design.md`
- `docs/intent/gym/card-year/proof/proof-design.md` §1, §5.7, §11.2, §12, §13, §14 and §15, `proof/proof-specs.md` section 6
- `docs/intent/gym/card-year/gym/card-year/BREAKS.md` (the file as it stands; its form is specified in §12.1)
- `docs/intent/gym/card-year/gym/card-year/src/proof/suite.rs`, `scale.rs`, `attack_cmd.rs` (skeleton signatures; the bodies come from lanes proof-kill and proof-core)
- `conformance/runner/src/crash.rs` (the engine's own outside-kill harness)
- the skeleton itself: your own files and the public signatures of the modules you call (`gym/card-year/src/lib.rs` and each `mod.rs`)

**Do not read:** Do not open anything under `gym/card-year/oracle/src/`: call the oracle through `nc_gym_card_oracle`'s public interface only. Do not edit files of another lane; if you need something from one, say so in your report.

**Particular to this lane:**
- Merged and green on `cc/card-year` (your worktree starts there): the codecs (`wire`), the operators (`ops`), settlement (`settle`), `assemble`, `check_images` and `start` (`run`), the generator, manifest, stream checker (`world`), the whole oracle (`gym/card-year/oracle`), the kill schedule (`proof/schedule.rs`, `plan.rs`), the invariant checker (`proof/check.rs`), the comparison with the oracle (`proof/compare.rs`), the matrix, fixtures and source scan. NOT merged yet, still being written in their own worktrees: lane `proof-core` (the binary's commands `generate`, `run`, `export`, `report`, the digest, the run directory, the dispatcher `attack_cmd.rs`, `scale.rs`), lane `proof-kill` (`probe.rs`, `life.rs`, `parent.rs`, `suite.rs`, `kills.rs`) and lane `world-mutate`. Their public signatures are in the skeleton; their bodies are `todo!()` in your worktree. A test that needs one of them is written now and marked `#[ignore = "needs lane <name>"]`; you will be told when to merge `cc/card-year` again.
- Design §1.3 binds every suite: it reports how many cases it planned, how many landed and how many assertions were actually evaluated, and it fails when a count is below its floor. A case that did not run is never a pass. An earlier harness tonight counted passes for cases that never ran: for each of your assertions, write the test that fails when the assertion is skipped.
- The source scan (`cargo test -p nc-gym-card --lib proof::scan`) fails the build for a clock, a hash map or hash set, floating point, or `unsafe` outside `src/proof/probe.rs`, in sources and tests alike. Run it before each stop.
- A mutant is a small wrong version of something the card year does (an operator, the settlement step, a guard of `start`, the digest), switched on for one run. The suite passes only when every mutant is caught by the suite the design names for it; a mutant that survives is written down by name in `BREAKS.md` under "Surviving mutants" and fails the suite. Mutants must not be reachable in a normal build path without the switch the design names, and the switch must not slow the unmutated run: say in your report how you ensured both.
- Kills from outside have no clock to aim with (the source scan forbids one): follow the design's way of choosing the moment, and count a kill that arrived after the child had finished as not landed.
- Lines of the group "Tiers" whose code belongs in `attack_cmd.rs` or `scale.rs` (lane proof-core): write their tests, ignored for that lane, and list them at STOP 1; you will be told whether to implement them there after that lane is merged.

**Sequence:**
1. Read. 2. Write the failing tests, one or more per requirement line in scope, each annotated `// @spec <ID>`. 3. Run them; see them fail for the right reason. 4. STOP 1: reply as lane-rules.md says and wait.
5. When told to continue (you may also be told to merge `cc/card-year` first): implement until your tests pass, annotate entry points with `// @spec`, commit on your branch, STOP 2: reply as lane-rules.md says.
A requirement line with two readings is reported, never silently resolved.
