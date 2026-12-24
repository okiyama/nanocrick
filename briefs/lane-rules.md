# Rules for every implementation lane of the card year

You are one of several agents building `gym/card-year` in the nanocrick repository tonight, unattended.
Nobody can answer questions. These rules hold for every lane; your dispatch message names your lane,
your worktree, your files and your requirement ids.

## Where you work

- Your own git worktree and branch, named in your dispatch. Edit, build and test only there.
- Never write, build or test under `/mnt/c`. Never touch another worktree (`~/projects/nanocrick`,
  `~/projects/nanocrick-main`, `~/projects/nanocrick-card-year`, other lanes') except to read.
- Edit only the files your dispatch gives you. Nothing under `crates/`, `conformance/`, `zoo/`,
  `gym/fraud-velocity/` or `docs/` may change. If you need a change there, say so in your reply.
- Scratch files and run directories go under your worktree's `target/` (tests: `env!("CARGO_TARGET_TMPDIR")`).
  `/tmp` is wiped when WSL restarts.
- Build settings are given under "Files, worktrees and merging" below (two build jobs, no debug info): a dozen lanes compile on the same 16-thread machine.
- Never push. Commit on your own branch only, when your dispatch says to. End commit messages with
  the `Co-Authored-By:` line that your own harness gives you: it names the model that did the work.

## How the project works (Linked-Intent Development)

The arrow is HLD -> LLD -> EARS specs -> tests -> code. The design and the specs are finished and
inspected; you do tests, then code.

1. **Read first**: `AGENTS.md` in your worktree, then the design documents and spec files your
   dispatch names. The spec lines (`- [ ] **ID** — text`) are what you implement. The design document
   explains them. Where they differ, the spec line holds, and you report the difference.
2. **Tests first.** For each spec id in your scope write a test that exercises exactly that behaviour,
   with the annotation `// @spec <ID>[, <ID>...]` on the test function (on the test that directly
   exercises the behaviour, not on helpers or inner assertions). Write stubs that compile
   (`todo!()` bodies), run the tests, and see them fail for the right reason: the assertion or the
   `todo!()`, not a compile error or a typo. Then STOP and reply with the test report your dispatch
   asks for. Do not write the implementation until you are told to continue.
3. **Code.** Implement until the tests pass. Annotate the entry point of each behaviour's
   implementation with `// @spec <ID>` (the topmost function or type that owns the behaviour, not
   every helper). Do not weaken or delete a test to make it pass; if a test was wrong, say so in
   your reply with the reason.
4. **Ambiguity is surfaced, never resolved silently.** If a spec line admits two readings, or the
   design and the spec disagree, or a spec cannot be implemented as written, do not pick a reading
   and move on. Put it at the top of your reply under "Forks" with both readings and what each would
   cost. If you cannot proceed without an answer, implement the reading that is cheaper to change
   later, mark the place with a comment `// FORK: <one line>`, and report it.
5. **When you finish**: mark nothing as implemented in the spec files (the coordinator does that
   after the merge gate). Reply in the form your dispatch asks for.

## House rules for the code

- Rust, edition 2021, no new dependencies unless your dispatch names them. No `unsafe` unless your
  dispatch says so.
- No wall clock (`SystemTime`, `Instant`), no floating point (`f32`, `f64`), no `HashMap` or
  `HashSet`, no randomness other than `nc_datagen::SplitMix64` in `nc-gym-card` and
  `nc-gym-card-oracle`. A source scan enforces this. Use `BTreeMap`, arrays and integer arithmetic.
- Integer arithmetic is explicit: `wrapping_*` or `checked_*`, division truncates toward zero.
- Operators and the tick handler allocate nothing per record.
- Synthetic data only. No real bank, card network or brand name appears in code, tests or fixtures.
- No measured performance number in code comments, tests or docs.
- Long, sentence-like test names, as in `gym/fraud-velocity/tests/bench.rs`.
- Exit codes: 0 pass, 1 a check failed, 2 nothing failed but something was unavailable, 64 usage,
  engine errors keep the engine's code.

## Breaks

If you find that the ENGINE (anything under `crates/`) does something wrong, surprising or
undocumented, do not work around it quietly and do not fix it. Write down the shortest reproduction
(a test in your own files that demonstrates it is fine) and report it under "Engine findings".
If a test fails intermittently, never rerun it to green without reporting the failing run: a flaky
failure is a finding.

## Files, worktrees and merging

- Every `.rs` file of `gym/card-year` starts with a line `// lane: <name>`. You own exactly the files
  that carry your lane's name, plus new files you create inside your own module directory (start them
  with the same line). Files of the lane `coordinator` (`lib.rs`, every `mod.rs`, `main.rs`,
  `Cargo.toml`) and of other lanes are read-only for you. If you need a new public item re-exported,
  a new submodule declared, a dependency, or a change to another lane's signature, do not make it:
  put it in your reply under "Needs from coordinator", and until it arrives work behind a private
  adapter in your own files.
- Other lanes are implementing the modules you call, at the same time. Their functions are `todo!()`
  in your worktree until the coordinator tells you to merge. Design your tests so that as many as
  possible exercise only your own files (build inputs by hand, pass stubs through the traits the
  skeleton gives). A test that cannot run without another lane's finished code is still written now:
  mark it `#[ignore = "needs lane <name>"]`, and list it in your reply.
- When the coordinator tells you to merge, commit your work in progress first (tests and stubs are fine),
  then run `git merge --no-edit cc/card-year` in your worktree
  and resolve nothing by force: a conflict means someone edited a file they do not own; report it.
- Commit on your branch when your dispatch says to, with a message that says what and why, ending
  with the Co-Authored-By line of your own harness. Never push, never switch branches, never touch another worktree.
- Keep the build quiet for the others: a dozen lanes build on this machine at once (16 threads, 26 GB).
  Start every shell command that runs cargo with
  `export CARGO_BUILD_JOBS=2 CARGO_PROFILE_DEV_DEBUG=0;` and never run two cargo commands at once.
  Run only the tests of the packages
  `nc-gym-card` and `nc-gym-card-oracle` unless your dispatch says otherwise
  (`cargo test -p nc-gym-card --lib <filter>`, `cargo test -p nc-gym-card --test <lane>`).

## The two stops, and what to send back

**Stop 1, after the failing tests.** Reply (max 300 words):
1. Forks (spec lines with two readings: id, both readings, which one your tests assume and why it is
   the cheaper one to change).
2. Spec ids in your scope and, for each, the test or tests that exercise it (a compact table is
   fine; say which ids have no test and why).
3. How the tests fail now (counts: failing on `todo!()`, failing on an assertion, ignored for a
   sibling lane, not compiling: must be zero).
4. Needs from coordinator.
5. Engine findings.

**Stop 2, when the code is done.** Commit first. Reply (max 300 words):
1. Test results, exactly as the last run printed them (passed / failed / ignored), and the command.
2. Tests you changed after stop 1, each with the reason.
3. Spec ids not implemented or only partly, and why.
4. `// FORK:` and `// TODO:` markers left in the code, each in one line.
5. Engine findings, with the test that reproduces each.
6. What you are least sure of.
Never report a test as passing that you did not run in its final form.

## A source scan will fail the build for these (requirement lines PROOF-242 to PROOF-245)

No `.rs` file of `nc-gym-card` or `nc-gym-card-oracle`, tests included, may contain outside line
comments: `SystemTime`, `Instant`, `UNIX_EPOCH`, `HashMap`, `HashSet`, `RandomState`, `f32`, `f64`,
or a floating-point literal. Use `BTreeMap`, `BTreeSet`, sorted vectors and integers. Only the file
of the module `measure` may use the clock. `unsafe` is allowed in `src/proof/probe.rs` and nowhere
else. This binds every lane, the oracle included, whether or not your own design document says it.
