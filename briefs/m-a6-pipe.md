# Lane `a6-pipe`: rules version 3 (the late fee) in the pipeline and the generated world

Read `~/projects/card-year-run/briefs/lane-rules.md` completely, then `~/projects/card-year-run/briefs/pay-lane.md` (how version 2 was added to
version 1; its first law now reads: **versions 1 and 2 keep every byte**, of every manifest, stream, slot, output, digest and printed text). Both
bind you; this page wins where they differ.

**Worktree** `~/projects/nanocrick-m-a6-proof`, **branch** `cc/m-a6-pipe` (starts at the merged, inspected design of version 3). Work only there.

**You build:** version 3 = version 2 + a late fee, in `gym/card-year/src/wire/`, `settle/`, `ops/`, `run/` and `world/`, with their tests.
What each file needs, as the author of the design saw it:
- `wire/` (`consts.rs`, `plan.rs`, `layout.rs`, `record.rs`): versions `1..=3`, `LateFees`, the two new slot fields, the record kinds at version 3;
- `settle/settlement.rs`: `has_payments` is `== 2` today and must become `>= 2`; charge inside the failed due test; the minimum with the fee; copy
  and reset at the close;
- `run/` (`constants.rs` and the refusals and messages for unknown versions): pass the amounts;
- `world/params.rs` (`Rules::V3`, the set `fees()`, `set_rules_version(3)`), `manifest.rs` (two lines after `payment_edge_permille`), `check.rs`,
  `mutate.rs`, `edited.rs`, `generate.rs` ("is version 2" becomes "is version 2 or 3"), `model.rs`;
- tests that use version 3 as the *unknown* version use 4 now.
Outside these directories only what the compiler demands, one line each, listed in your reply: the commands' flags, `check`, `report`, `compare`,
the fixtures and the attacks for version 3 belong to a later lane. `card-year run --dir D` on a directory whose manifest says version 3 must work
when you are done: the coordinator compares it with two models written by others.

**Requirement lines** (`docs/intent/gym/card-year/`): RULES-WIRE-141 to 147, RULES-SETTLE-069 to 091, RULES-STMT-057 to 101; ENGINE-OPS-050,
ENGINE-TICK-024 to 028, ENGINE-SETTLE-080 to 086, ENGINE-RUN-200 to 204, WORLD-340 to 366; and the older lines that this delta set back to `[ ]`
in those leaves (`git diff 96926b4..HEAD -- docs`): adapt their tests with the smallest change that keeps what they held at versions 1 and 2.

**Do not read** `gym/card-year/oracle/` beyond its public interface (`Params`, `Outcome`, `LastStatement`, the function names), nor
`~/projects/card-year-run/pyoracle-a`, `pyoracle-b`, nor another worktree. Three other implementations of the same rules exist and are compared
with yours; the comparison is worth something only if you have not seen them. The oracle crate of your branch does not know version 3 yet: where
the generator asks it (`world/model.rs`), pass the two amounts in the one place where `Params` is built, behind a comment `// a6-oracle`, and mark
the tests that need its version 3 `#[ignore = "waits for the oracle's version 3"]`; list them.

**Tests** first: the worked cases F0 to F20 of `rules-design.md` §10.3 with every number a literal; both sides of every branch; at version 1 and 2 a
test per new field that it stays zero; the manifests of the older sets byte for byte. Commit them failing (assertion or `todo!()`, never a compile
error), then **STOP B**: hand back at most 150 words. A zero-context inspector reads them before you write code. After my go: the code, the tests of
the five directories green, commit, **STOP C**, at most 200 words.

Commit after every step that compiles; a usage limit cut agents off this morning. `CARGO_INCREMENTAL=0 CARGO_BUILD_JOBS=3 RUST_TEST_THREADS=4`, only
the targets you touch (the machine is crowded, the disk short); before each reported test run `rm -rf target/*/.fingerprint/nc-gym-card-*`. A line
with two readings comes back as a fork. Never print the environment, never push. Commit messages end with
`Co-Authored-By: Claude Opus 5.6 <noreply@anthropic.com>`.
