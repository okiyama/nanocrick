# G6: the world of rules version 6 — state

Worktree `~/projects/nanocrick-v6-world`, branch `cc/v6-world`, from `453f562b`.

**First hand-over: not yet.** Code written, uncommitted; its tests are queued in `slot.sh`.

- `2aaf…` two places outside my files (leave D-1023), then the interface (names only), then the tests of WORLD-465 to 472 and 497 to 504, 506 alone. `git log --oneline 453f562b..` has the ids.

## Files touched beyond my own (D-1023)
- `src/proof/compare/payments.rs` one arm, `tests/proof-core/support.rs` two counts; one commit of their own.
- To come, leave D-1024: one commit directly after the merge of `cc/v6-oracle`. `src/proof/predict.rs` `oracle_params` passes on the four stand-in parameters of `RunParams`; six test literals get the four fields as 0 (`src/proof/predict/tests.rs` two, `src/proof/compare_cmd/tests.rs`, `src/proof/compare/payments/tests/expiry.rs`, `tests/version-3/mod.rs`, `tests/version-4/mod.rs`). Nothing changes at versions 1 to 5. **`PROOF-216` is not proved by it: the joining lane J6a still owes the failing test and the plant for "the four parameters reach the model".**
- The oracle is merged only at a commit that its lane has seen green (top of `out/v6/O6/STATE.md`); until then it is built against in a scratch clone.

## Commands
- Build: `target/g6/b.sh --lib --test world-params ...`; run a built program in a slot: see `target/g6/green1.sh`.
- Logs under `target/g6/`: `red-params.log` (tests alone), `world_params.log`, `world_check.log`, `lib.log`.

## Decisions
- `mutation_kinds(6)` is the 53 kinds of version 5 until 54 to 64 are built.
- `generate` at 6 is refused (exit 70) by the present oracle; `generate_with` writes legs without answer times until the generator is built.
