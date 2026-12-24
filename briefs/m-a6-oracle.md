# Lane `a6-oracle`: the independent oracle learns rules version 3 (the late fee)

Read `~/projects/card-year-run/briefs/lane-rules.md` first, completely. It binds you; this page wins where the two differ.

**You build:** version 3 in the independent oracle, package `nc-gym-card-oracle`, `gym/card-year/oracle/`, zero dependencies. Version 3 is
version 2 plus a late fee, charged by the settlement step at an accepted TICK.

**Worktree** `~/projects/nanocrick-m-a6-oracle`, **branch** `cc/m-a6-oracle` (starts at `26409af`, the inspected rules text). Work only there.
**Your files:** everything under `gym/card-year/oracle/`; nothing else changes. If the workspace's other crates stop compiling because
`Params` has two new fields, that is expected: another lane adapts them. Build and test with `-p nc-gym-card-oracle` only.

**Requirement lines in scope** (`docs/intent/gym/card-year/rules/rules-specs.md`): WIRE-141, 142, 144 to 147; SETTLE-069 to 091; STMT-057 to
101; every older SETTLE and STMT line whose wording that commit changed (`git diff 96926b4..26409af -- docs`). WIRE-143 (the defaults) belongs to
the code that reads the manifest; the oracle is always handed both amounts.

**The interface is fixed:** `Params` gets `pub late_fee_first: u32` (`LATE_FEE_FIRST`) and `pub late_fee_repeat: u32`
(`LATE_FEE_REPEAT`), last, in this order, each with a doc comment. No other public name changes. An amount outside its range at version 3 is
refused as every other bad parameter is; at versions 1 and 2 both are ignored, whatever they hold.

**Read:** `docs/intent/gym/card-year/rules/rules-design.md` (all; version 3: §2.1, §3, §4.4, §4.5, §6.4 to §6.6, §7, §10.3), the specs beside it,
the oracle's own source and tests, `proof/proof-design.md` §9.1 only.
**Do not read** (you are an independent second reading of the rules; the worth of your work is that you have not seen how the pipeline reads
them): anything under `gym/card-year/src/`, `gym/card-year/tests/`, `crates/`, `conformance/`; the engine, world and other proof documents;
`docs/intent/gym/card-year/decisions/`; any other worktree or branch; `~/projects/card-year-run/pyoracle-a`, `pyoracle-b`, `reports/`.

**Law:** versions 1 and 2 keep every byte. No existing test, golden or expected text changes, except that `Params` literals gain two fields.
The two new fields hold 3,000 and 4,100 in old literals of version 2 tests on purpose: that proves WIRE-144.

**Tests.** The worked cases F0 to F20 of §10.3 become tests with every number of their tables as a literal. Every branch of a rule gets a case on
both sides (a due day that is a closing day, six and seven cycles since the last fee, a minimum below, at and above the fee, a fee of 0, a month
end, the change of a year). WIRE-145 and 146 are tested over pseudo-random tables and streams (the crate's own SplitMix64), at least 1,000
settlements each, with a count that proves how many of them charged a fee in the version 3 run where one is due.

**Sequence.** Tests first; commit them failing (a `todo!()` or an assertion, never a compile error); **STOP B**: hand back at most 150 words: which
tests fail and why, forks. After my go: the code, `cargo test -p nc-gym-card-oracle` green in debug and release, commit, **STOP C**, at most 150
words. A line with two readings comes back as a fork. Commit after every step that compiles; a usage limit cut agents off this morning.
`CARGO_BUILD_JOBS=2`; before each reported test run `rm -rf target/*/.fingerprint/nc-gym-card-*`. Never print the environment, never push. Commit
messages end with `Co-Authored-By: Claude Opus 5.6 <noreply@anthropic.com>`. Synthetic data only.
