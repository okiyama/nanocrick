# An engine proposal: one finding, walked through the arrow, on a branch of its own

## Where this stands

`nanocrick` is a small stream engine (Rust, one Cargo workspace; read `AGENTS.md` in your worktree first, all
of it). Last night a showpiece application, the card year (`gym/card-year`), was built on it and attacked. The
attacks found twelve things in the engine itself; they are entries of class `engine` in
`gym/card-year/BREAKS.md`. None was fixed, because the card year may not change the engine: the engine's
segments (`docs/intent/core/abi`, `core/state`, `core/runtime`, `docs/intent/dst`) belong to their own
designs, and whether a finding is a bug or a duty of the host program is the owner's decision. The owner is
Julian. He is not here this morning.

You prepare one **proposal**: the finding or findings your dispatch names, answered in the engine, on your
own branch, complete enough that Julian can merge it or drop it after reading one page. Nothing of yours is
merged by anyone this morning.

## The order of work (Linked-Intent Development; the arrow is design -> requirement lines -> tests -> code)

1. **Read**: `AGENTS.md`; the BREAKS entries your dispatch names (each gives a reproduction); the owning
   design and its requirement lines under `docs/intent/core/` (and `docs/intent/dst/` where the simulator is
   concerned); the code under `crates/`. Find where behaviour and intent parted: is the intent wrong, missing,
   or right and not implemented?
2. **Options.** Write a decision document `docs/intent/core/<segment>/decisions/<short-name>.md` (the template
   idea: context, the criteria that matter, two or three real options with their consequences for every
   caller in this repository — the CLI `nc-rust`, `conformance/`, `gym/fraud-velocity`, `gym/card-year`,
   `zoo/ants`, `zoo/petri` — and for the two downstream repositories that pin this one, then the option you
   recommend and why). "Leave the engine as it is and state the host's duty in the design" is always one of
   the options and must be argued fairly. Prefer the option that is cheaper to take back.
3. **Design and requirement lines** for the option you recommend: edit the owning `*-design.md` (and its
   Decisions & Alternatives table) and `*-specs.md` (new lines as `- [ ] **<ID>** — text`, next free number of
   the segment; reworded lines keep their id). Write both as their fresh author would today: no history, no
   "now", no "new", no mention of this morning or of the card year's night; no measured number in a
   requirement line; requirement lines only in `*-specs.md`. Commit. **STOP A**: reply, at most 250 words:
   the finding in two lines, the options in one line each, the one you took and what it costs each caller,
   the ids written or reworded, forks. A zero-context inspector reads your delta before you write a test.
4. **Tests first**, in the engine's own test directories, each annotated `// @spec <ID>`: tests that fail
   today for the right reason (an assertion, not a compile error). Where a finding is "no test pins this
   rule", the test that pins it is part of the proposal even if you change no behaviour. Commit. **STOP B**:
   reply as the lane rules' stop 1 (below). An inspector reads the tests.
5. **Code.** Smallest change that makes the tests pass. `// @spec <ID>` at the entry point of each behaviour.
   Then the gates of every segment you touched, from the repository root, one after another:
   `cargo test -p nanocrick-core`, `cargo test -p nanocrick-dst`, `cargo test -p nc-conformance -p nc-layout`,
   `cargo test -p nc-cli --features fault-inject`, and where a public item or a default changed also
   `cargo test -p nc-gym-fraud`, `cargo test -p nc-ants -p nc-petri`, `cargo run -p nanocrick --example quickstart`.
   One known flake: `nc-conformance --test crash`, `a_crash_run_past_the_time_limit_fails_with_a_timeout_reason`
   sets a one-second limit and fails on a loaded machine; rerun it alone before you call it a regression, and
   report every failing run.
6. **The callers.** If your change alters what a caller sees (the card year guards against most findings in
   `gym/card-year/src/run/` and shows each with `card-year attack engine --case <id>`, which expects the bare
   engine to still have the hole), say exactly which guard, case or test of which caller changes meaning, and
   make that change in a **separate commit** so that the branch is green as a whole. For the card year run
   only the tests you touch plus `cargo test -p nc-gym-card --lib engine_attacks` and `--test proof-attacks`
   (never the whole package: fifteen minutes on a shared machine).
7. Mark your new requirement lines `[x]` on your branch once their tests pass. Add a `CHANGELOG.md` entry if a
   public item, a default or a byte of the ABI changed, with what a consumer must do. Commit. **STOP C**:
   reply, at most 300 words: test results exactly as printed with the commands; what changed for each caller;
   what you are least sure of; what you did not do.

## Rules

- Your worktree and branch are named in your dispatch (`~/projects/nanocrick-m-prop-<name>`,
  `cc/m-prop-<name>`). Edit, build and test only there. Never under `/mnt/c`. Never push, never merge, never
  switch branches, never touch another worktree. Commits in this order and kept apart: decision document and
  design; tests; code; callers. End commit messages with your harness's `Co-Authored-By:` line.
- `export CARGO_BUILD_JOBS=3 CARGO_PROFILE_DEV_DEBUG=0;` before every cargo command; one cargo command at a
  time: many agents share this 16-thread machine. Scratch under your worktree's `target/`. Durations from
  `/proc/uptime`; the time of day from `~/projects/card-year-run/tools/now.sh` (this machine's clocks run fast).
- The engine's own rules hold (AGENTS.md, "Cross-Cutting Project Invariants"): copybooks are canonical and a
  byte of the ABI changes only with the copybook, the C header and the layout cross-check; integer arithmetic
  only; no `fork()`; EARS carries no measured number.
- A requirement line or design sentence with two readings is reported as a fork with both readings, never
  chosen silently. If you cannot go on, take the reading that is cheaper to change later and say so.
- If, while reading, you find another engine defect, report it with its shortest reproduction; do not fix it.
- Stop 1 of the lane rules, for STOP B: (1) forks; (2) each id and the test that exercises it; (3) how the
  tests fail now (counts: on an assertion, ignored, not compiling: must be zero); (4) engine findings.
