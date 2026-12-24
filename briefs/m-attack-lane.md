# Rules for the morning's attack lanes (turning "never attacked" into attacked)

Read `~/projects/card-year-run/briefs/lane-rules.md` first, completely. It binds you. This page changes six
things in it and adds what is particular to this wave.

## What this wave is

The card year (`gym/card-year`, crates `nc-gym-card` and `nc-gym-card-oracle`) is built and attacked at rules
version 1 (purchases, clearing, statements) and rules version 2 (payments, minimum payment, past-due mark). Its
design keeps a list of claims that nobody attacked (`docs/intent/gym/card-year/proof/proof-design.md` §13.2).
Each lane of this wave takes one group of those claims and builds the attack: new cases or a new suite of
`card-year attack`, with tests that hold it. Your dispatch names your group, your files and your id range.

## The six changes to the lane rules

1. **You write the design and the requirement lines yourself, first.** For the other lanes of the night the
   designs were finished; here they are not. You edit two documents in your worktree,
   `docs/intent/gym/card-year/proof/proof-design.md` and `proof-specs.md`, and nothing else under `docs/`:
   the sections of the suite you extend, the tables of §13 (a claim moves from §13.2 to §13.1 only for exactly
   what your attack covers; say what it still does not cover), §14 if your attack could pass vacuously, and new
   requirement lines `- [ ] **NC-GYM-CARD-PROOF-<n>** — text` in the id range of your dispatch, each one
   behaviour, each readable alone. Write both as their fresh author would today: no history, no "now", no
   "new", no reference to this morning; no measured number; requirement lines only in `proof-specs.md`. A row
   in "Decisions & Alternatives" for every choice a cold reader would question.
2. **Three stops, not two.**
   - **STOP A** after design and requirement lines (commit them on your branch first). Reply, at most 200
     words: the ids you wrote, the ids you reworded, the decisions you made with what you turned down, forks.
     A zero-context inspector reads your delta before you write a test.
   - **STOP B** after the failing tests (lane rules, stop 1). Commit first.
   - **STOP C** when the code is done (lane rules, stop 2). Commit first.
   Do not go past a stop until you are told to continue.
3. **Integration branch** `cc/card-year`; your worktree `~/projects/nanocrick-m-<lane>`, your branch
   `cc/m-<lane>`.
4. **Every earlier byte stays.** No existing test, golden, pinned digest or expected text is changed, weakened
   or deleted, except a test your dispatch names or one whose own requirement line you reworded (then the
   smallest change, listed in your reply). The digests of the fixtures and worlds are pinned; an attack never
   changes what a run writes.
5. **An attack must be shown able to fail.** The night's worst finding was suites that could not fail (a kill
   suite that passed with every output record corrupted; fault suites that passed with a restart that lost
   dead letters). For every assertion your attack adds, there is a test that hands the suite a defective
   subject (a doctored run, a storage double that lies, an engine double with the defect) and asserts that the
   suite **fails** and names the assertion. Counts have floors: a suite that ran zero cases of a kind it
   claims fails. A case that panics is a failed case, not a crash of the command.
6. **Stale binaries and the clock.** The wall clock of this machine steps backwards under load and cargo then
   runs stale binaries: before every test run whose result you report, `rm -rf target/*/.fingerprint/nc-gym-card-*`.
   Durations from `/proc/uptime`. The time of day from `~/projects/card-year-run/tools/now.sh`.

## Unchanged, and worth repeating

- A requirement line or a sentence of the design that admits two readings is reported as a fork with both
  readings; never choose silently. If you cannot go on, take the reading that is cheaper to change, mark it
  `// FORK:` and report it.
- An engine finding (anything under `crates/` behaving wrongly or surprisingly) is reported with its shortest
  reproduction, never worked around quietly, never fixed. A finding in the card year itself (not your files)
  is reported the same way. **A break your new attack finds is the best result you can have**: give the case
  id or seed that shows it and stop there; do not weaken the attack so that it passes.
- Nothing under `crates/`, `conformance/`, `zoo/`, `gym/fraud-velocity/` changes. The oracle crate is read
  through its public interface only.
- `export CARGO_BUILD_JOBS=2 CARGO_PROFILE_DEV_DEBUG=0;` before every cargo command; one cargo command at a
  time; run only your own test targets (`cargo test -p nc-gym-card --test <target>`, `--lib <filter>`), never
  the whole package.
- Scales: `fast` runs under `cargo test` in a debug build within about a minute per suite; `release` and
  `long` cases are `#[ignore]` with `scale_release` or `scale_long` in the test's name, as the existing
  suites do.
- Never push. Commit on your own branch only. End commit messages with your harness's `Co-Authored-By:` line.
- Synthetic data only; no real bank, network or brand name anywhere.
