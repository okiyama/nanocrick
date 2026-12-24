# Two lanes: how rules version 3 (the late fee) is run, checked and compared

Read `~/projects/card-year-run/briefs/lane-rules.md` completely, then `~/projects/card-year-run/briefs/pay-lane.md` (how version 2 was added to
version 1; its first law now reads: **versions 1 and 2 keep every byte**, of every manifest, stream, slot, output, digest and printed text). Both
bind you; this page wins where they differ. Your dispatch names your lane.

The design is finished and inspected: `docs/intent/gym/card-year/proof/proof-design.md` (§9.4 above all, and §2, §4, §8 for the texts and
invariants), requirement lines in `proof-specs.md` §7, the rules in `rules/rules-design.md` (version 3 parts, worked cases in §10.3). The parent
`card-year-design.md` gives the whole picture in two pages.

| Lane | Requirement lines (`NC-GYM-CARD-PROOF-`) | Files |
|---|---|---|
| `a6-check` | 1050 to 1064, 1097; the widened 004, 577, 579, 580, 582 to 591, 597, 639, 644, 646, 666 as far as they speak of commands, texts and invariants; rules leaf INV-036 to 038 | `src/proof/args.rs`, `generate_cmd.rs`, `run_cmd.rs`, `report_cmd.rs`, `digest.rs`, `check.rs`, `check/`, and their tests |
| `a6-compare` | 1068 to 1085, 1098; the widened 201, 206, 378, 575 as far as they speak of the comparison | `src/proof/compare.rs`, `compare/`, `fixtures.rs`, and their tests |

The kill run, matrix, determinism and mutants for version 3 (1086 to 1096, 1099) come later and are nobody's yet.

**What exists on your branch:** the pipeline lane's signatures (`Rules::V3`, the set `fees()`, `LateFees`, the two slot fields), some of them still
`todo!()`; its code follows while you write tests. The oracle knows version 3 on another branch: `Params` has `late_fee_first: u32` and
`late_fee_repeat: u32`, last. Mark a test that needs code you do not have yet `#[ignore = "waits for …"]` and list it.

**Four implementations of version 3 are compared with each other, so they must stay independent.** Do not read `src/settle/` beyond its public
interface, nor `oracle/src` beyond `lib.rs`, nor `~/projects/card-year-run/pyoracle-a` or `pyoracle-b`. The expected values of the fee cases are
literals from the text of `rules-design.md` §10.3; never computed by a program.

**Order of work.** Tests first for every line, committed failing (an assertion or `todo!()`, never a compile error), then **STOP B**: at most 150
words. A zero-context inspector reads them. After my go: the code, your targets green, commit, **STOP C**, at most 200 words. Commit after every step
that compiles; a usage limit cut agents off this morning. `CARGO_INCREMENTAL=0 CARGO_BUILD_JOBS=3 RUST_TEST_THREADS=4`; only the targets you touch;
before each reported test run `rm -rf target/*/.fingerprint/nc-gym-card-*`. A line with two readings comes back as a fork. Never print the
environment, never push. Commit messages end with `Co-Authored-By: Claude Opus 5.6 <noreply@anthropic.com>`. Synthetic data only.
