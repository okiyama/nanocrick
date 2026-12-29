# For the inspector of L3b

Worktree `/home/julian/Projects/nanocrick-v3-pipe`, branch `cc/v3-pipe`, base `17de83e3`, with `cc/v3` (`01bd6217`, documents) merged in.
Texts to judge by: `docs/intent/gym/card-year/rules/rules-design.md` §5.6, §6, §10.3, §10.4; `engine/engine-design.md` §3.2, §5.1; their `-specs.md`.

## What changed

- `gym/card-year/src/wire/layout.rs`: field tables by rules version, fields by bits, `payments_window(rules_version)`, `payments_owed`.
- `src/wire/plan.rs`, `consts.rs`, `record.rs`: version 3 accepted, the two amounts and their refusal, category 5 at version 3.
- `src/run/constants.rs`: amounts out of `Rules::V3`.
- `src/ops/network.rs`: `take_in`, `owed_after`, `take_owed`.
- `src/settle/settlement.rs`: `charge_late_fee`, `move_late_fee`, minimum payment with the fee, 43 bits credited.
- `src/proof/digest.rs`, `src/proof/check.rs`, `mutants/mutants.txt`, `tests/proof-evidence/mutants.rs`: the version argument alone (commit `9d247956`).
- Tests: `tests/wire.rs`, `tests/settle.rs`, `tests/settle/{fees,index,overtaken,payments}.rs`, `tests/ops/{overtaken,payments,pipeline,support}.rs`.
- Markers in `rules-specs.md` and `engine-specs.md`.

## What to attack

1. Bytes 32 to 37 of a LEDGER slot at version 3: any reader or writer that still takes 48 bits, also through `Field::read` and `Field::write`, and any code that looks a field up by byte (two fields share byte 37).
2. `owed_after` at 0, 4, 5, 6 and 65,534 numbers passed over, and on a slot that has never had a payment; `take_owed` for the highest number itself.
3. The order inside one step: credit, due test, fee, close; one step that closes a due day and one or two cycles.
4. The look-back: `v - 6 ..= v - 1` clipped at 0, cycles of an earlier year, a fee of 0, the first fee capped at a small minimum.
5. The minimum payment: percentage plus fee against the floor and the balance; its narrowing to `u32`.
6. Version 2 with non-zero bytes at LEDGER 58..60, STATEMENT 42..44 and bits 43 to 47: read as version 2 reads them.
7. The harness: `tick_at_2_and_3` clears bits and fee fields before it compares versions 2 and 3. Does it hide a difference that WIRE-145 or 146 forbids?
8. Expected values in `tests/settle/overtaken.rs` and `fees.rs` were typed from the rules' tables by the author of the code. Compare a few with §10.3 and §10.4.
9. Each line set to `[x]`: is its test run at every version the line covers?
10. No comparison with the oracle at version 3 stands in this branch.

## Commands

Build first, then under the lock (`export PATH="$HOME/.cargo/bin:$PATH" CARGO_BUILD_JOBS=4`):

    cargo test -p nc-gym-card --test wire --test settle --test ops --test alloc --no-run
    flock /home/julian/Projects/machine.lock cargo test -p nc-gym-card --test wire --test settle --test ops --test alloc --no-fail-fast
    git diff 17de83e3 HEAD -- crates conformance gym/card-year/fixtures gym/card-year/oracle gym/card-year/src/world

Logs beside this file: `red-step-B.log`, `leg.log`, `names.txt`, `plants.txt`. Base by name: `../L1/card-year-leg.log`.
