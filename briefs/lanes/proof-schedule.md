# Lane `proof-schedule`

Read `~/projects/card-year-run/briefs/lane-rules.md` first and completely. It binds you: where it and this page differ, ask in your reply; do not guess.

**You build:** the pure part of the kill schedule: from a seed to the plan of each life, the plan grammar (parse and print), the kill list, and the predicted survivor (module `proof` of `nc-gym-card`). No process is started and no file is touched by anything in this lane.

**Worktree:** `~/projects/nanocrick-cy-proof-schedule` on branch `cc/cy-proof-schedule` (already created; work only there). All paths below are relative to it.

**Your files:** every file under `gym/card-year/src/proof/` whose first line is `// lane: proof-schedule` and `gym/card-year/tests/proof-schedule.rs`, and new files you add beside them, each starting with the line `// lane: proof-schedule`.

**Requirement lines in scope** (in `docs/intent/gym/card-year/`):
- `proof/proof-specs.md`: the groups "From seed to plan" and "Plans and replay"

**Read before you write a test:**
- `AGENTS.md` (sections "Cross-Cutting Project Invariants" and "Linked-Intent Development"), `docs/intent/gym/card-year/card-year-design.md`
- `docs/intent/gym/card-year/proof/proof-design.md` §1, §5 (all of it, closely) and the Decisions table, `proof/proof-specs.md` section 2
- `crates/nanocrick-core/src/savepoint.rs` (`Store::commit`, `commit_create`, `commit_in_place`, `open_migrating_with`) and `restore.rs`: the call sequences the design's tables describe
- `crates/nanocrick-datagen/src/lib.rs` (`SplitMix64`, `splitmix64_once`)
- the skeleton itself: your own files and the public signatures of the modules you call (`gym/card-year/src/lib.rs` and each `mod.rs`)

**Do not read:** Do not open anything under `gym/card-year/oracle/`. The probe, the parent and the suite are lane `proof-kill`'s.

**Particular to this lane:**
- Everything here is a pure function and is tested with known answers computed by hand or by a few lines of script in the test's comment: seed and life number in, eleven draws out; draws, survivor, epochs left and kills left in, plan out; plan text in, plan out and back; evidence of a life in, predicted survivor out, for every row of the survivor rules including torn headers at every cut.
- Two implementers given the same seed must print the same kill list: where the design leaves a draw, a modulus, a clamp or a rounding open, that is a fork for your reply.
- The inputs that come from a reference run (barrier positions, records per interval, accepted TICKs per interval, the two headers a torn header mixes) are passed in as plain data: define that input type in your own file if the skeleton has none.

**Sequence:**
1. Read. 2. Write the failing tests, one or more per requirement line in scope, each annotated `// @spec <ID>`. 3. Run them; see them fail for the right reason. 4. STOP 1: reply as lane-rules.md says and wait.
5. When told to continue (you may also be told to merge `cc/card-year` first): implement until your tests pass, annotate entry points with `// @spec`, commit on your branch, STOP 2: reply as lane-rules.md says.
A requirement line with two readings is reported, never silently resolved.
