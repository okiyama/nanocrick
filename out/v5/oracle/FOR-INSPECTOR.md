# Rules version 5, the oracle: for the inspector

Branch `cc/v5-oracle` in `/home/julian/Projects/nanocrick-v5-oracle`, base `c4abb633`, head `c73a4fde`. Nothing is pushed. Only `gym/card-year/oracle/` changed, and one marker in `docs/intent/gym/card-year/proof/proof-specs.md`.

| Commit | What |
|---|---|
| `a92b72cd` | the tests, red |
| `35c507ac` | version 5 is accepted with the parameters of version 4 |
| `b730d8d7` | faults of the tests corrected (see *Red runs*) |
| `e86a8b54` | `LIMIT_SET`, the limit test, response code 5 |
| `1724a88f` | a cycle close sets the count to 0 |
| `92708d15` | one more test for LIMIT-025; the pseudo-random streams repeat legs from before a limit; clippy |
| `47735b66` | the marker of PROOF-1280 |
| `c73a4fde` | the counter of the test for LIMIT-025 corrected |

## What was built

The oracle accepts `R` = 5. `Params` has no new field. The rules are in four places:

- `src/record.rs`, `well_addressed`: the acceptance checks of record kind 6.
- `src/legs.rs`, `limit_set` and `count_request`: the record sets the limit once; every accepted `AUTH_DECIDE` passes the limit test before the decision looks at the log.
- `src/legs.rs`, `response_code`: the order route (4), open (3), limit (5), funds (2), approved (1).
- `src/settle.rs`, `close_cycle`: `cycle_requests` becomes 0.

## Lines

`NC-GYM-CARD-PROOF-1280` is now `[x]`. The tests that show it are `version_5_accepts_and_refuses_the_parameters_that_version_4_does`, the 46 examples of version 5 (all but K29) in `tests/request_limit.rs`, and `every_vector_of_the_two_models_ends_with_their_bytes`.

No other marker changed. The oracle now implements LIMIT-001 to LIMIT-010 and LIMIT-012 to LIMIT-047. Each of these is cited by at least one test; `logs/lines-and-tests.txt` lists them line by line. They stay `[ ]`, because the pipeline has to hold them too. LIMIT-011 binds the encoder; its printed record is accepted by the oracle and has the stated CRC. LIMIT-048 to LIMIT-051 bind the checker and are not touched.

PROOF-206, 597, 1065, 1205 and 1206 speak of the oracle alone and were `[ ]` before this branch. I believe that they hold now at versions 1 to 5, and tests cite them, but I was not asked to close them and left them.

## Tests

76 tests are new; the oracle's package has 374.

| File | What |
|---|---|
| `tests/request_limit.rs` | the 47 examples that have records of their own (K1 to K33, Y1 to Y13, Y16), value by value; the parameters; which `LIMIT_SET` is accepted |
| `tests/request_limit_vectors.rs` | all 124 vectors: every slot, and the digests of table, egress and dead letters |
| `tests/request_limit_streams.rs` | pseudo-random streams with a second statement of the rules from whole histories, VL1 to VL5 at every barrier, LIMIT-002 and LIMIT-003 |
| `src/state_tests/limit.rs` | the limit test on hand-built slots; runs that change from version 4 to 5 (Y2 to Y12, Y3 at each of the epochs 1 to 38, the vectors, Y14 with N1 to N5) |
| `src/settle/tests/request_limit.rs` | the cycle close, and code 5 at settlement |

- The rows of the examples were cut out of the text by a script, `harness/gen_cases.py`, and are kept as text in `tests/limit_cases/examples.rs`. `cut_day` in K24, the TICK patterns and the parameters were typed by hand: compare these first. `every_stated_number_of_the_examples_is_noticed_when_it_is_one_higher` shows that each stated number is compared.
- Y14 and Y15 are not among the 47. Y14 has a test of its own. Y15 speaks of requests for a change, which the oracle does not take, and has none.
- "A limit after the end" is among the vectors and has a test of its own. "An epoch again" runs throughout and with a restart at the epoch of the change; in both the repeated CHECKPOINTs are dead-lettered.
- The interface of the oracle has no restart. The runs in lives hand the table and the last epoch to a second model inside the package.
- The second statement of the rules in the streams was written by the author of the code. A misreading could be in both. The vectors and the inspector's model do not have this weakness.

Five older tests used 5 as the unknown version and now use 6: `the_plan_of_a_table_does_not_depend_on_the_rules_version` (`src/state_tests.rs`), `x2_run_parameters_at_their_bounds` and `an_unknown_rules_version_is_named_before_a_bad_amount_and_a_bad_term` (`tests/approval_life.rs`), `at_version_3_every_other_parameter_is_judged_as_at_version_2` (`tests/late_fee.rs`), `any_other_rules_version_is_refused_by_name_whatever_else_is_wrong` (`tests/payments.rs`). The suites of the late fee, the overtaken payments, the expiry and the invariants now also run at version 5.

## Red runs

| Run | Code | Passed | Failed | Log |
|---|---|---|---|---|
| red 1 | none | 263 | 110 | `logs/red-1-tests-only.log` |
| red 2 | version 5 accepted, no rule of it | 313 | 60 | `logs/red-2-version-accepted.log` |
| green | head | 374 | 0 | `logs/tests-debug.log`, `logs/tests-release.log` |

In red 1 nearly all fail because `Model::new` refuses version 5, which says nothing about a single rule. In red 2 most fail because a `LIMIT_SET` is dead-lettered, and the tests of the cycle close fail because the count is not reset.

Five tests were changed after the red runs, because the tests were wrong and not the code: Y14, the grid of the limit test (a threshold), and the three of the pseudo-random streams. The causes are in `NOTES.md`. In their present form they were not part of a red run; the plants are what shows that they can fail. A sixth test, for LIMIT-025, was written after the code and corrected once. It was never red for want of the code; it is red for some of the plants 01 to 06.

## Runs at the head

All under the machine lock; no suspend fell into any of them (`logs/batch-head.log`).

- **The card-year leg**, `cargo test -p nc-gym-card -p nc-gym-card-oracle --no-fail-fast`: 2,987 passed, 0 failed, 17 ignored (`logs/leg.log`). The brief states 2,911 passed for the base, which I did not run; the difference is the 76 new tests.
- **The oracle's tests** in debug and in release: 374 passed, 0 failed, in each.
- **Byte equality with the oracle of `7c39fd22`** (`harness/run.sh`, `logs/bytes.log`), no difference: 20,000 streams at versions 1 to 4 with records of kind 6 among them (14,016,181 records, 2,603,943 tables); wild parameters, 59,340 sets accepted by both and 96,756 refused with the same words; the old oracle at version 4 beside the new one at version 5, 5,000 streams without an accepted limit (3,194,452 records).
- **Against the text inspector's model** (`differential/`, `logs/differential.log`), no difference after any of 1,422,385 records in 6,000 pseudo-random streams: 4,000 at version 5, half of them with request numbers above 255, limits in the day before the range, repeated epochs and limits after the end; 2,000 at version 4.
- `cargo fmt --check` is clean for the oracle. For `nc-gym-card` it is not: it names 220 files. `cargo clippy` gives no warning in the new files of the oracle. For `nc-gym-card` it stops with an error, `reversed_empty_ranges` in `gym/card-year/src/proof/compare/payments/tests.rs:494`. This branch changes no file of `nc-gym-card`, so both are as at the base.

## Plants

`plants/plants.py` builds wrong oracles on copies. `logs/plants.log` names the tests that each one turns red. The control is green. Of 54 plants 53 are caught.

- The 38 misreadings of `limit_check.py` (01 to 38): all caught.
- 16 of my own (40 to 55): 15 caught. **54 survives**: a count above the limit is taken as within it. No stream brings such a table about, and the text puts it outside the rules, so no test asks for a result.
- Weakest: 41 (the reset only of accounts with a limit) and 42 (only one byte of the count is reset) are caught by one test, on a hand-built table. 44 (the limit compared in one byte) and 51 (`HOLD_DAYS` not judged at version 5) are caught by two.

## Text

I found nothing in the text that is wrong or that contradicts itself. Where it leaves a choice:

- **A count above the limit** (`mid-year-rule-specs.md`, *Tables outside the rules*): the text allows a program to stop. The oracle goes on and treats the limit as used up.
- **A close of an account without a limit**: LIMIT-039 does not ask whether there is a limit, so the oracle writes 0 whether there is one or not. On every table of a stream the count is 0 there anyway.

## Breaks

None found in existing behaviour; `BREAKS.md` is unchanged.

## Not verified

- The pipeline. Nothing here compares it with the oracle at version 5.
- The base leg of 2,911, which I took from the brief.
- `limit_a.py` and `limit_b.py` were not run by me; I compared with their stored vectors.
- SWITCH-001 to SWITCH-007 hold for the oracle in the tests named above. They bind the pipeline, and I make no claim for it.
- `gym/card-year/README.md`, *Rules that do not exist yet*, does not mention version 5. I left it for whoever joins the lanes.
