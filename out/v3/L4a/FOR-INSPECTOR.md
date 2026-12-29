# For the inspector of L4a

Worktree `/home/julian/Projects/nanocrick-v3-check`, branch `cc/v3-check`, base `52b06114`.
Texts to judge by: `docs/intent/gym/card-year/rules/rules-design.md` (payments, late fee, invariants V1 to V25, §10.3, §10.4); `proof/proof-design.md` §2, §4, §8, §9.4; `proof/proof-specs.md`.

## What changed

- `gym/card-year/src/proof/cli.rs`: `--rules-version 3`, `--world fees`, `--late-fee-first`, `--late-fee-repeat`, usage text.
- `src/proof/rundir.rs` `default_name`: the version line from version 2 on, with the version. This file is in neither lane's list.
- `src/proof/report_cmd.rs`: `report statements` at version 3.
- `src/proof/digest.rs`: `StateCounts.fees` (new public field), the lines `rules`, `payments`, `minimums`, `fees`.
- `src/proof/check.rs`: fee terms in V2, V3, V4, V19; V21 to V23 from version 2 on; V22 with payments out of turn and the owed numbers; V24, V25.
- Tests: `tests/version-3/mod.rs` (cases shared by two binaries), `tests/proof-check/{late_fees,overtaken}.rs`, `tests/proof-core/{fees,versions,files}.rs`, `src/proof/check/tests/payments.rs`.

## What to attack

1. The checker's own numbers, 6 cycles back and 5 numbers owed, are written in `check.rs` from the rules' text. Are they, and the order "cap, then floor", what the text says?
2. V24 at the first statement, at a mark without an earlier fee, and with a first fee capped at a small minimum; V25 in the cycle that is open at the last barrier.
3. V22: a repeat of a number already taken, a number exactly 5 and exactly 6 below the highest, fewer than five numbers so far, a refused payment between two accepted ones, a payment behind the CHECKPOINT.
4. A stream whose first END_OF_STREAM is not its last record: are payments behind it left out at version 3 too?
5. `fees this year` goes by the year of the closing day. A statement closed on 31 December and one closed on 1 January.
6. Does any line of versions 1 and 2 print or judge anything it did not before? `git diff 52b06114 HEAD -- gym/card-year/fixtures gym/card-year/oracle/src gym/card-year/src/{wire,ops,settle,world} crates conformance` is to be empty.
7. The expected values of the cases F0 to F22 and T1 to T12 in `tests/version-3/mod.rs` were typed from the rules' tables by the author of the code. Compare a few.
8. The images of the cases come from the oracle, not from the pipeline.
9. Each line set to `[x]`: does its test cover every version the line names?

## Commands

Build first (`--no-run`), then under the lock (`export PATH="$HOME/.cargo/bin:$PATH" CARGO_BUILD_JOBS=4`):

    flock /home/julian/Projects/machine.lock cargo test -p nc-gym-card --lib --test proof-check --test proof-core --no-fail-fast

Beside this file: `red-1.log` (39 tests red before the code), `plants.tsv` (75 defects and the tests that caught them), `NOTES.md`. Whole leg: `target/l4a-leg.log` in the worktree.
