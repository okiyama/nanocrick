# G6: the world of rules version 6 — state

Worktree `~/projects/nanocrick-v6-world`, branch `cc/v6-world`, from `453f562b`.

**First hand-over: `5e5b4d27`** on `cc/v6-world`: `Rules::of(6)`, `Rules::V6`, `set_rules_version(6)`, the set `standin`, ranges and refusals of the ten settings, and the manifest of version 6 with its ten lines and three counts (WORLD-465 to 472, 497 to 504, 506). Seen green in a slot: `world-params` 177, `world-check` 109, the library's `world::` 250; red before the code: 43 of `world-params` (`target/g6/wp-red.alone.log`). `mutation_kinds(6)` still gives the 53 kinds of version 5 and `generate` at 6 is refused (exit 70) at this commit, because the oracle there knows no version 6. Plants for it: not run yet.

**Since then, head `5d8facdf`**: merge of `cc/v6-oracle` 9df4fb09, D-1024, the generator, the floor of `standin`, the check and the mutation kinds 54 to 64. In a slot at this head: library `world::` 291, `world-check` 124, `world-gen` 68, `world-mutate` 28, `world-params` 177, all green. `standin` has the sha256 of the third model. Digests of versions 1 to 5 at `5e5b4d27` with the machine alone: all the same (table of version 5).

## Files touched beyond my own
- D-1023, `b062c34d`: `src/proof/compare/payments.rs` one arm, `tests/proof-core/support.rs` two counts.
- D-1024, one commit directly after the merge of the oracle: `src/proof/predict.rs` `oracle_params` passes on the four stand-in parameters of `RunParams`; nine test literals get them as 0: `src/proof/predict/tests.rs:88, :118, :138`, `src/proof/compare_cmd/tests.rs:72`, `src/proof/compare/payments/tests.rs:77`, `src/proof/compare/payments/tests/expiry.rs:470`, `src/proof/check/tests/payments.rs:604`, `tests/version-3/mod.rs:159`, `tests/version-4/mod.rs:179`. Nothing changes at versions 1 to 5. **`PROOF-216` is not proved by it: the joining lane J6a still owes the failing test and the plant for "the four parameters reach the model".**

## Needs in other lanes' files
- E6, `src/run/constants.rs`: take the four stand-in parameters from `manifest.params.rules.standin()`.

## Commands
- Logs of red and green runs: worktree `target/g6/*.log`, made by `target/g6/green1.sh` and `wp-red`.
- Plants: `plants.patch` on top of the branch, build the five test programs, then `CARD_YEAR=<clone>/gym/card-year ~/projects/slot.sh plants.sh BIN WORK 560` until it says "all done".

## Decisions
- `mutation_kinds(6)` is the 53 kinds of version 5 in the first hand-over and 64 with the last commits.
- `mutate` refuses a base of version 6 (65) when the two legs of a request have unequal answer times.
