# G6 for the inspector: rules version 6 in the world

Branch `cc/v6-world`, worktree `~/projects/nanocrick-v6-world`. Head, counts, digests and open lines are in `STATE.md`; one row a plant with its tests, its plant and the message is in `MARKS.txt`.

## What to know first
1. The set `standin` as this generator makes it has the sha256 that the third model's own generator (`third-model/stand-in/standin_world.py`) prints, `8f1fdab0…215b`, 4,349 records, 199 advices and 8 beyond the range. The two were written apart; the draws, the order and the bytes of clearings agree.
2. The digests of versions 1 to 5 were taken with the machine alone; see `STATE.md` for the commits.
3. A place for insertion is a gap between two records of the base: kinds 63 and 64 insert directly behind the request, in table order and then by application number (WORLD-142).
4. `mutate` refuses a base of version 6 with 65 when the two legs of a request have unequal answer times. The page asks for a well-formed base and W9 says what that is; nothing else says it in so many words.

## Mistakes of my tests, corrected before the code was handed over (no code changed for them)
- Two worlds in `standin_tests.rs` were too small to hold every case they ask for; they have more days now.
- `tests/world-gen/standin.rs` read the response of a request directly behind its second leg; the oracle gives it at the TICK that ends the window, so it is read from the table at the end.
- The first run of `world-params` failed in ten tests because I ran two builds of that program at once in one scratch directory; alone it is green.

## Files touched beyond my own
- D-1023, `b062c34d`: `src/proof/compare/payments.rs`, one arm of a match over `Rules`; `tests/proof-core/support.rs`, two counts of a full literal.
- D-1024, `44a6ccef`: `src/proof/predict.rs` `oracle_params` passes on the four stand-in parameters of `RunParams`; nine test literals get them as 0: `src/proof/predict/tests.rs:88, :118, :138`, `src/proof/compare_cmd/tests.rs:72`, `src/proof/compare/payments/tests.rs:77`, `src/proof/compare/payments/tests/expiry.rs:470`, `src/proof/check/tests/payments.rs:604`, `tests/version-3/mod.rs:159`, `tests/version-4/mod.rs:179`. Nothing changes at versions 1 to 5. **`PROOF-216` is not proved by it: the joining lane J6a still owes the failing test and the plant for "the four parameters reach the model".**
- The merge commit `016a9570` does not build by itself; the package builds again from `eb2e5bb6` on.

## Plants
`plants.patch` puts every defect into one build; the environment variable `G6_PLANT` turns one on. A defect for a line that names several versions is active in worlds of version 6 alone, so its red is a red of version 6. All 216 are red. `plants.sh` runs for each the tests that cite its line (`plants-map.tsv`, read from the `@spec` comments).

## Breaks
None found.

## For the owner
Nothing: no money question came up.

## What to doubt
- A line with several clauses mostly has one plant, so one clause is shown to be watched. 477, 514, 519, 531 and 537 have one a clause.
- The digests 473 and 474 were filled in from this generator's own run. 473 is backed by the third model's sha256; 474 (the mutated set) has no second source.
- 312 goes red because the parameters are refused under the slot plan of version 6, before a record is judged.
- No unclear line was met, and no new line from the block 539 to 553 was written.
- On the coordinator's note about example S64: the generator takes nothing from the examples page, and nothing here depends on it.
