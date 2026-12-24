# Lane `proof-measure`

Read `~/projects/card-year-run/briefs/lane-rules.md` first and completely. It binds you: where it and this page differ, ask in your reply; do not guess.

**You build:** the measurements of design §12.3 and the lines of `RESULTS.md` they produce: what one run of the card year costs in time and memory, measured by the program itself and reported with the platform declared (module `proof` of `nc-gym-card`).

**Worktree:** `~/projects/nanocrick-cy-proof-measure` on branch `cc/cy-proof-measure` (already created; work only there). All paths below are relative to it.

**Your files:** `gym/card-year/src/proof/measure.rs` and `gym/card-year/tests/proof-measure.rs` (create it), and new files you add beside them, each starting with the line `// lane: proof-measure`.

**Requirement lines in scope** (in `docs/intent/gym/card-year/`):
- `proof/proof-specs.md`: the group "Measurements"

**Read before you write a test:**
- `AGENTS.md` (sections "Cross-Cutting Project Invariants" and "Linked-Intent Development"), `docs/intent/gym/card-year/card-year-design.md`
- `docs/intent/gym/card-year/proof/proof-design.md` §1, §12.2, §12.3 and §15, `proof/proof-specs.md` section 6
- `docs/intent/gym/card-year/AGENTS.md`, invariant 7 (no unmeasured performance numbers in requirements; measurements belong in a `RESULTS.md` with the platform declared)
- `docs/intent/gym/card-year/gym/fraud-velocity/RESULTS.md` (how the sibling gym leaf reports its measurements) and `gym/card-year/src/proof/scale.rs`, `suite.rs`, `evidence.rs` (skeleton)
- the skeleton itself: your own files and the public signatures of the modules you call (`gym/card-year/src/lib.rs` and each `mod.rs`)

**Do not read:** Do not open anything under `gym/card-year/oracle/src/`: call the oracle through `nc_gym_card_oracle`'s public interface only. Do not edit files of another lane; if you need something from one, say so in your report.

**Particular to this lane:**
- Merged and green on `cc/card-year` (your worktree starts there): the codecs (`wire`), the operators (`ops`), settlement (`settle`), `assemble`, `check_images` and `start` (`run`), the generator, manifest, stream checker (`world`), the whole oracle (`gym/card-year/oracle`), the kill schedule (`proof/schedule.rs`, `plan.rs`), the invariant checker (`proof/check.rs`), the comparison with the oracle (`proof/compare.rs`), the matrix, fixtures and source scan. NOT merged yet, still being written in their own worktrees: lane `proof-core` (the binary's commands `generate`, `run`, `export`, `report`, the digest, the run directory, the dispatcher `attack_cmd.rs`, `scale.rs`), lane `proof-kill` (`probe.rs`, `life.rs`, `parent.rs`, `suite.rs`, `kills.rs`) and lane `world-mutate`. Their public signatures are in the skeleton; their bodies are `todo!()` in your worktree. A test that needs one of them is written now and marked `#[ignore = "needs lane <name>"]`; you will be told when to merge `cc/card-year` again.
- The source scan (`cargo test -p nc-gym-card --lib proof::scan`) fails the build for a clock, a hash map or hash set, floating point, or `unsafe` outside `src/proof/probe.rs`, in sources and tests alike. Run it before each stop.
- The source scan forbids a clock and floating point everywhere in the package. Read in the design how a measurement is taken under that rule (where the one permitted time source lives, and how rates are written with integers), and follow it exactly; if the design and the scan cannot both be satisfied, that is a contradiction to report at STOP 1, not to resolve.
- A measurement is only as honest as its conditions. Every line written carries the build profile, the stream, the topology, the number of repetitions and the spread, and the platform line; a number measured in a debug build or on a busy machine must say so or be refused. Tests assert the form and the arithmetic of what is written, never a speed.
- The real measuring happens once, at the end of the night, on a quiet machine. Your code must make that one command.

**Sequence:**
1. Read. 2. Write the failing tests, one or more per requirement line in scope, each annotated `// @spec <ID>`. 3. Run them; see them fail for the right reason. 4. STOP 1: reply as lane-rules.md says and wait.
5. When told to continue (you may also be told to merge `cc/card-year` first): implement until your tests pass, annotate entry points with `// @spec`, commit on your branch, STOP 2: reply as lane-rules.md says.
A requirement line with two readings is reported, never silently resolved.
