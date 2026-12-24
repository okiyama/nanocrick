# Lane `proof-barriers`

Read `~/projects/card-year-run/briefs/lane-rules.md` first and completely. It binds you: where it and this page differ, ask in your reply; do not guess.

**You build:** the suite `attack barriers`: for every target epoch a kill at every call of that epoch's commit, then every `write_at` torn at 1 byte, at half its length and one byte short, and every header write torn at the series of cuts of design §5.6 (module `proof` of `nc-gym-card`).

**Worktree:** `~/projects/nanocrick-cy-proof-barriers` on branch `cc/cy-proof-barriers` (already created; work only there). All paths below are relative to it.

**Your files:** `gym/card-year/src/proof/barriers.rs` and `gym/card-year/tests/proof-barriers.rs`, and new files you add beside them, each starting with the line `// lane: proof-barriers`.

**Requirement lines in scope** (in `docs/intent/gym/card-year/`):
- `proof/proof-specs.md`: the group "Exhaustive barrier kills"

**Read before you write a test:**
- `AGENTS.md` (sections "Cross-Cutting Project Invariants" and "Linked-Intent Development"), `docs/intent/gym/card-year/card-year-design.md`
- `docs/intent/gym/card-year/proof/proof-design.md` §1, §5 (all of it, closely) and §14, `proof/proof-specs.md` section 2
- `docs/intent/gym/card-year/gym/card-year/src/proof/schedule.rs` and `plan.rs` (merged: plans, `commit_kind`, `predicted_survivor`, `resolved`)
- the kill harness you drive, read only, in `~/projects/nanocrick-cy-proof-kill/gym/card-year/src/proof/` (`parent.rs`, `probe.rs`, `suite.rs`): its signatures are the skeleton's, its bodies are being written
- the engine's commit sequences: `crates/nanocrick-core/src/savepoint.rs` (`Store::commit`, `commit_create`, `commit_in_place`)
- the skeleton itself: your own files and the public signatures of the modules you call (`gym/card-year/src/lib.rs` and each `mod.rs`)

**Do not read:** Do not open anything under `gym/card-year/oracle/src/`: call the oracle through `nc_gym_card_oracle`'s public interface only. Do not edit files of another lane; if you need something from one, say so in your report.

**Particular to this lane:**
- Merged and green on `cc/card-year` (your worktree starts there): the codecs (`wire`), the operators (`ops`), settlement (`settle`), `assemble`, `check_images` and `start` (`run`), the generator, manifest, stream checker (`world`), the whole oracle (`gym/card-year/oracle`), the kill schedule (`proof/schedule.rs`, `plan.rs`), the invariant checker (`proof/check.rs`), the comparison with the oracle (`proof/compare.rs`), the matrix, fixtures and source scan. NOT merged yet, still being written in their own worktrees: lane `proof-core` (the binary's commands `generate`, `run`, `export`, `report`, the digest, the run directory, the dispatcher `attack_cmd.rs`, `scale.rs`), lane `proof-kill` (`probe.rs`, `life.rs`, `parent.rs`, `suite.rs`, `kills.rs`) and lane `world-mutate`. Their public signatures are in the skeleton; their bodies are `todo!()` in your worktree. A test that needs one of them is written now and marked `#[ignore = "needs lane <name>"]`; you will be told when to merge `cc/card-year` again.
- Design §1.3 binds every suite: it reports how many cases it planned, how many landed and how many assertions were actually evaluated, and it fails when a count is below its floor. A case that did not run is never a pass. An earlier harness tonight counted passes for cases that never ran: for each of your assertions, write the test that fails when the assertion is skipped.
- The source scan (`cargo test -p nc-gym-card --lib proof::scan`) fails the build for a clock, a hash map or hash set, floating point, or `unsafe` outside `src/proof/probe.rs`, in sources and tests alike. Run it before each stop.
- A header write is one `write_at` of 4,096 bytes, so its half and one-byte-short cuts are 2,048 and 4,095; a header cut of 128 or more counts as the header installed. The number of kills planned is fixed once the lengths are known from the evidence of the whole-call kills, and the suite fails unless that many landed.
- Rulings that bind you: the `sync_data` after the header write of a commit in place is named `sync_header` in evidence (`schedule::CLOSING_SYNC`); a numeric index past the end of the commit's calls lands in the phase `after`; evidence that names a call the planned commit cannot make is a failed check, never a kill that "did not land".

**Sequence:**
1. Read. 2. Write the failing tests, one or more per requirement line in scope, each annotated `// @spec <ID>`. 3. Run them; see them fail for the right reason. 4. STOP 1: reply as lane-rules.md says and wait.
5. When told to continue (you may also be told to merge `cc/card-year` first): implement until your tests pass, annotate entry points with `// @spec`, commit on your branch, STOP 2: reply as lane-rules.md says.
A requirement line with two readings is reported, never silently resolved.
