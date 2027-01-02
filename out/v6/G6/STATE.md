# G6: the world of rules version 6 — state

Worktree `~/projects/nanocrick-v6-world`, branch `cc/v6-world`, from `453f562b`. **Head `d4e03e54`.** Done; not stopped for context.

- **First hand-over `5e5b4d27`**: `Rules::of(6)`, `Rules::V6`, the set `standin`, ranges and refusals, the manifest of version 6.
- **Head**: also `cc/v6-oracle` `9df4fb09` merged, D-1024, the generator, the floor of `standin`, `world::check`, the mutation kinds 54 to 64.

**Lines.** Proved with a test and a plant: WORLD-465 to 538 (74), 118 older WORLD lines at version 6 (12 of them name no version and are proved again), and evidence for RULES-WIRE-143 and RULES-LIFE-003. None of the lane's list is open or blocked. `MARKS.txt` has the rows. No marker in a specs file was changed.

**Tests at the head**, in a slot: library `world::` 291, `world-check` 124, `world-gen` 68, `world-mutate` 28, `world-params` 177 (3 ignored, as before), and `proof::predict`, `proof::compare_cmd`, `proof::compare::payments` 154; all green (`logs/d4e03e54-*.log`). Every test name of the leg before is kept.

**Digests of versions 1 to 5**, machine alone, both tables: all the same at `5d8facdf` (`logs/digests-5d8facdf.txt`) and, with the table of version 5, at `5e5b4d27`. The head differs from `5d8facdf` in test files only. The second table at `5d8facdf` found the plain runs of the first one finished in the same directory (0 s); its year, year-rules3 and all kill runs were new.

**Third model.** `standin` has its sha256, `8f1fdab0b469cd6de60a3253cd110334e809b11fa0b3ae7109ed77e17949215b` (`logs/third-model-standin.txt`).

**Plants.** 216, all red, plus the two digests seen red with no value held. In the first pass 27 were silent: for most the test that catches them did not name the line, five lines had no case at version 6 (007, 052, 100, 132, 227), and the rest were weak defects that were sharpened. 152 rows have a single red test.

## Files touched beyond my own
See `FOR-INSPECTOR.md` (D-1023 `b062c34d`, D-1024 `44a6ccef`). **`PROOF-216` is not proved by D-1024: the joining lane J6a still owes the failing test and the plant for "the four parameters reach the model".**

## Needs in other lanes' files
- E6, `src/run/constants.rs`: take the four stand-in parameters from `manifest.params.rules.standin()`.

## Commands
- Tests: `cargo test --no-run -p nc-gym-card`, then the programs in a slot (`world::` of the library, `world-params`, `world-check`, `world-gen`, `world-mutate`). Never two runs of one program at once: they share a scratch directory.
- Plants: in a clone at the head `git apply plants.patch`, build, copy the five programs to BIN as `nc_gym_card world_params world_check world_gen world_mutate`, then `CARD_YEAR=<clone>/gym/card-year ~/projects/slot.sh plants.sh BIN WORK 540` until it says "all done". The clone's `target/debug/card-year` must stay.
- Red before the code: `logs/{wp-red.alone,genred_lib,genred_wg,chkred,mutred}.log`.

## Decisions
- `mutate` refuses a base of version 6 (65) when the two legs of a request have unequal answer times.

## Not verified
- The whole card-year leg at this head, and `card-year run` over a version 6 stream (E6's part).
- The new tests that need the oracle were not seen red before the code, except the floor and digest tests with their own mistakes; their plants are red.
- `tests/version-3` and `tests/version-4` and `proof::check` build with D-1024 and were not run.
- Most lines with several clauses have one plant for one clause.

Next step: merge `d4e03e54` into the pipeline lane.
