# `out/v5/TODO.md`, item by item, at the closing

Researched by a read-only agent at `86da5baa`; I checked by grep the test names and lines marked ✓. "Done" names where. Paths are under `gym/card-year/`.

## From the inspection of the oracle lane

| Item | State | Where |
|---|---|---|
| A request number and `limit_next` across 32,768 | **done** in tests ✓ | oracle: `oracle/src/state_tests/limit.rs:228` `a_request_and_limit_next_on_different_sides_of_32_768_compare_as_numbers_without_a_sign` (`3c94f941`); both programs: `src/proof/compare/payments/tests/limit.rs:806` `a_limit_and_request_numbers_above_32_767_are_counted_by_both_programs` (`35018c7b`); pipeline: `tests/request-limit/numbers.rs:99` (`6f488d17`) |
| the same in `third-model/mid-year-rule/vectors.json` | **not version 5's closing** | The largest `N` of the 124 vectors is 512. A vector across 32,768 means a new stream in `limit_streams.py`, new vectors and new pinned counts in two test programs. Both programs have direct tests, so the gain is small. To the owner of the third model (a later text lane) |
| Two bad parameters at once at version 5 | **done** ✓ | `oracle/tests/approval_life.rs:1575`, versions 4 and 5, `(amount, amount, "LATE_FEE_FIRST")` |
| `last_statement` at version 5 | **done** ✓ | `oracle/tests/approval_life_streams.rs:506`, `oracle/tests/late_fee.rs:1068` |
| An epoch repeated right after a `LIMIT_SET` | **done** ✓ | `oracle/tests/request_limit.rs:502` `a_limit_does_not_let_the_epoch_before_it_be_repeated` |
| A test name that promises more; wrong section numbers in `oracle/src/legs.rs` | **done** | `3c94f941`: the test asserts the kind 6 case at `request_limit.rs:463`; the comments cite §3, §3, §4 |
| `PROOF-206`, `597`, `1065`, `1205`, `1206` | **`[x]`**, see `FOR-INSPECTOR.md`, *Markers* | |

## From the inspection of the pipeline lane and its fix round

| Item | State | Where |
|---|---|---|
| `check_partitions` before `check_inputs` (PROOF-540) | **done** ✓ | fix `797da1b2`; entry B-108; test `tests/proof-core/pipeline.rs:868` |
| A version 5 manifest refused only by accident | **done** | `Rules::V5` exists; `tests/proof-core/change.rs:607` runs real version 5 directories; a manifest relabelled 5 without its lines is refused on purpose, `tests/proof-core/versions.rs:347` |
| `TICK-037` with equal fill values | **done** | `tests/settle/limits.rs:29`, three different fills |
| No test tells the stream's version from the flags' | **done** | `tests/proof-core/args.rs:525`, `tests/proof-core/change.rs:603` |
| No limit test across 32,768 in `request-limit` | **done** ✓ | `tests/request-limit/numbers.rs:99` |
| Wording of `PROOF-530`, `711`, `540` for four operators | **done** | `61b1de3f`: "the operators of the rules version" |
| `RUN-210`, `225`, `226`, `RUN-144` | **`[x]`**, see *Markers*; one clause of RUN-210 has no test | |
| A partition of four over an unknown version exits 65 | **done**, in two tests | `tests/proof-core/pipeline.rs:868` holds the exit code to that of `check_inputs` for the partitions `4` and `2,2` over manifests relabelled 0 and 6; `src/run/inputs/tests.rs:204` holds that one to 65 ✓. No page tells a reader of the change from 64; `ENGINE-RUN-045` gives the order as intent. I add nothing |
| `check_partitions` hashes the stream up to two more times | **mine, Part B** | Five hashes of `ingress.bin` for `run --dir D --partition …` over an existing stream, three without. To be timed over a finished year with the other timed runs; if no quiet turn is left it stays unmeasured and the report says so |
| Plants I45 and I46 | **done** | caught by `tests/world-check/limits.rs:139` and `:182` (`9ea9ed76`), by the join's plant log; not run again by me |
| `vectors.json` above 32,768 | as above | |

## The two places of the plan's C5 line

- `src/proof/measure/section.rs:290`: `>= 2` since `3636b683`; the test of PROOF-642 loops over versions 2 to 5 ✓. Nothing to do. The line above it still writes "partition 3, all three operators in one stage"; `measure` runs `slice` and `year` only (versions 1 and 2), so it is true of everything the command can measure.
- Design §13: three rows are behind the suites lane (allocation without `card.limit`; late fees under seeded kills "in `expiry` alone"; "none in the merge gate" although `matrix` runs `limits` at `fast`), and two name what the change lane brings (the kills of `change`; "the default topology" of a comparison's lives, which on `cc/v5-change` is one stage, batch 1, ring 1). One commit after the merge of the change lane.
