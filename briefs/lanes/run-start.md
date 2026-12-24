# Lane `run-start`

Read `~/projects/card-year-run/briefs/lane-rules.md` first and completely. It binds you: where it and this page differ, ask in your reply; do not guess.

**You build:** `lock_dir`, `create_sinks`, `start` with its start checks and end checks, the outcome with its verdict, and the error names (module `run` of `nc-gym-card`).

**Worktree:** `~/projects/nanocrick-cy-run-start` on branch `cc/cy-run-start` (already created; work only there). All paths below are relative to it.

**Your files:** every file under `gym/card-year/src/run/` whose first line is `// lane: run-start` and `gym/card-year/tests/run-start.rs`, and new files you add beside them, each starting with the line `// lane: run-start`.

**Requirement lines in scope** (in `docs/intent/gym/card-year/`):
- `engine/engine-specs.md`: the groups "Start: the lock", "Start: checks of options, manifest and stream", "Start: running", "Outcome: resume point", "Outcome: verdict" and "Errors of the engine"

**Read before you write a test:**
- `AGENTS.md` (sections "Cross-Cutting Project Invariants" and "Linked-Intent Development"), `docs/intent/gym/card-year/card-year-design.md`
- `docs/intent/gym/card-year/engine/engine-design.md` (all), `engine/engine-specs.md`
- `docs/intent/gym/card-year/world/world-design.md` §5.4, §6 and §11 (the manifest you read through the world module)
- `docs/intent/gym/card-year/proof/proof-design.md` §2 (how `start` is called)
- the engine: `crates/nanocrick-core/src/pipeline/mod.rs` (`Pipeline`, `Source`, `Sink`, `RunReport`, `StopReason`), `pipeline/io.rs` (`FileSource`, `FileSink`), `savepoint.rs` (`Storage`, `FsStorage`), `restore.rs`, and `~/projects/card-year-run/recon/engine-api.md`
- `~/projects/card-year-run/reports/engine-probes.md` (what the bare engine does in the cases your guards exist for)
- the skeleton itself: your own files and the public signatures of the modules you call (`gym/card-year/src/lib.rs` and each `mod.rs`)

**Do not read:** Do not open anything under `gym/card-year/oracle/`. `assemble.rs`, `constants.rs` and `images.rs` are lane `run-assemble`'s: call them, do not edit them.

**Particular to this lane:**
- Test every refusal in the order table: one test per row, and one per pair of adjacent rows to pin which wins. After each refusal assert that the directory listing and every file's bytes are what they were.
- The lock is `std::fs::File::try_lock` (stable in the toolchain here, rustc 1.99); test a second handle in the same process and in a child process.
- `start` calls `assemble`, `check_images`, the manifest reader and the pipeline, which other lanes are writing: tests that need them are written now and marked ignored, with the lane named. Test what is yours alone now: the lock, `create_sinks` with a recording `Storage`, the order of the option and file checks that come before any of those calls, the verdict built from a `RunReport` and `Expected` (make that a function of its own that can be tested without a run).

**Sequence:**
1. Read. 2. Write the failing tests, one or more per requirement line in scope, each annotated `// @spec <ID>`. 3. Run them; see them fail for the right reason. 4. STOP 1: reply as lane-rules.md says and wait.
5. When told to continue (you may also be told to merge `cc/card-year` first): implement until your tests pass, annotate entry points with `// @spec`, commit on your branch, STOP 2: reply as lane-rules.md says.
A requirement line with two readings is reported, never silently resolved.
