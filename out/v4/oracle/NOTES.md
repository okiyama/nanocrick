# Version 4, the oracle: notes of the author

Worktree `nanocrick-v4-oracle`, branch `cc/v4-oracle`, from `21849968`. Files changed: `gym/card-year/oracle/` only.

## Read

`RULES-28-dec.md`, `HANDOFF.md`, `RULINGS-V4.md`; `AGENTS.md`, `docs/lid/workflow.md`; the three `approval-life-*` files whole; of `rules-design.md` and `rules-specs.md` the parts on terms, parameters, slots, settlement, invariants, well-formed streams, and every line that names version 4 (not every line of versions 1 to 3 again); of `proof-specs.md` a grep for `nc-gym-card-oracle` and `Params`, which also showed a few lines next to the interface that name the package (PROOF-179, 242, 245, 374, 412, 479, 1071, 1212). Not opened: `third-model/`, `gym/card-year/src/`, the engine leaf, the proof design, other pages under `out/`.

One contact with the pipeline package: `cargo check -p nc-gym-card`, of which only the error kinds and file names were printed (below).

## What the code does

- `Params` has the field `hold_days: u32`. `Plan::derive` accepts `R` 1 to 4 and at `R >= 4` refuses a `hold_days` outside `1 ..= 3,660`, naming `HOLD_DAYS`, after the fee amounts and before the size of the table.
- `expire` in `src/settle.rs`: per approval, directly after the confirm and the post rule, in a step that closes a day. The term is compared with the step's own second, in `i64`.
- The post rule has the case `EXPIRED`: posted in full, `AFTER_END`, `OVER_CLEARED` as well above the approved amount, state kept, holds untouched.

## For the coordinator

**The new field stops `nc-gym-card` from compiling on this branch.** Eleven initializers of `Params` there lack `hold_days`: `src/proof/predict.rs` (2), `src/proof/predict/tests.rs` (2), `src/world/model.rs` (2), and one each in `src/proof/check/tests/payments.rs`, `src/proof/compare_cmd/tests.rs`, `src/proof/compare/payments/tests.rs`, `src/world/mutate/tests/payments.rs`, `src/world/mutate/tests.rs`. The count is of what the compiler reports before it stops; more may follow. The text asks for the field (`approval-life-design.md` §3, PROOF-1205), and those files are the pipeline lane's. A value of 7 is right for every run below version 4, where it is not read.

## Readings taken where the text is silent or says two things

No stream was found on which two readings of the text give different tables. The two forks are about the words of a refusal:

1. **Several parameters out of range at `R = 4`.** PROOF-1065 and PROOF-1205 each want "the" parameter named. Taken: one name, the first in the order of `rules-design.md` §2.1, so `HOLD_DAYS` last, before the size of the table. They differ on `R = 4`, `late_fee_first = 65,536`, `hold_days = 0`: here `LATE_FEE_FIRST`.
2. **`R = 5` with `hold_days = 0`.** PROOF-597 wants `rules_version` named, PROOF-1205 ("4 or higher") `HOLD_DAYS`. Taken: `rules_version` alone, as versions 1 to 3 do it.

Outside every stream, decided by the text's "on exact integers": a hold whose `settled_s` lies after the step has a negative age and does not end.

## Results

Three commits: `eff2071e` (tests and the field), `9e7b1e9f` (version 4 and the term accepted), `68d47639` (the rule). Tests: 238 before, 295 after, all green in debug and in release at `68d47639`. The red runs, the plants, the byte equality and how to repeat them: `FOR-INSPECTOR.md`; logs in `logs/`.

Two faults of the tools, not of the oracle, found while running them:

- The plant script copied files with their old times, so on a second build in the same directory cargo gave the control the binaries of the last plant. The control was red, which showed it. The script now renews the times. That run is discarded.
- The harness stopped twice on an overflow of its own arithmetic (a time below zero, a product of two parameters near 2^32). Both are repaired.
