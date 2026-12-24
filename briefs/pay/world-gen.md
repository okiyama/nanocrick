# Dispatch: payments lane `world-gen`

Read `~/projects/card-year-run/briefs/pay-lane.md` first (it sends you to `lane-rules.md`), then
`~/projects/card-year-run/briefs/pay/tests-affected.md`. Both bind you.

**Worktree** `~/projects/nanocrick-pay-world-gen`, **branch** `cc/pay-world-gen`. It starts at the skeleton commit of
rules version 2: every signature the designs declare exists; version 1 behaves as before; the version 2 bodies of
other lanes are `todo!()`.

**Your files:** those whose first line says `// lane: world-gen` — precisely: the files of world-gen, plus new files in your own module directories and test files.

**What you build:** the generator for rules version 2: cardholders who pay (seven payer behaviours), what and when each pays, decided from the statement a reference model returns (`ReferenceModel::last_statement`), and where PAYMENT records stand in the stream.

**Requirement lines** (ids are written `NC-GYM-CARD-<leaf>-...`; "reworded" lines exist since version 1 and their
tests exist: adapt those tests to the new wording with the smallest change):
- world leaf (`docs/intent/gym/card-year/world/world-specs.md`): WORLD-206 (reworded), 245 to 247; 249 to 271; 310, 311; 065, 068 (reworded), 272

**Design behind them:** `docs/intent/gym/card-year/world/world-design.md` §4 (the payment parts, §4.6), §5 (stream order), §3 (keyed draws). The parent `docs/intent/gym/card-year/card-year-design.md` gives the whole picture in two pages.

**Particular to this lane:**
- Every random draw of a version 1 stream is made in the same order with the same concern numbers as today: `ingress.bin` of `slice`, `short`, `golden`, `hostile` and the other version 1 sets keeps every byte. The existing pinned digests are the guard.
- The model behind `ReferenceModel` is the oracle crate, whose version 2 bodies are being written by other lanes right now (`todo!()` in your worktree). Test your own logic against a model you build by hand in the test (a struct that implements the trait and returns statements you choose); tests that need the real model are written now and ignored with `needs lane oracle-settle`.
- Statements are asked for in ascending account order (WORLD-253); a payment is never above the largest amount a PAYMENT may carry (WORLD-258, 260).
- Generating `year` is slow in a debug build: tests over the whole `year` belong to scale `release` (`#[ignore]` with that reason, and `scale_release` in the test's name: the release tier runs `cargo test --release -p nc-gym-card scale_release -- --ignored`); `payments` (32 accounts, 66 days) is the set for debug tests.

**Order of work:** tests first for every line (failing on an assertion or a `todo!()`, never on a compile error),
then **STOP 1** with the reply the lane rules ask for (at most 250 words). A zero-context inspector reads your
tests before you write code. After my go: the code, a commit on your branch, **STOP 2**.
