# The joined row: the checker over the fee fixtures, and the oracle suite's checker and report

Branch `cc/v3-check`, worktree `/home/julian/Projects/nanocrick-v3-check`, from `365beae2` (merge of `cc/v3` `63055cc5`).

## Commits

| Commit | What |
|---|---|
| `d8adf6a7` | tests, with the interfaces they need and no behaviour |
| `ec80eb17` | behaviour, and the README paragraph |
| `6d8f0770` | nine markers |
| `d1ecee94` | ENGINE-RUN-201 named at `check_images` |
| `fd9b38e0` | tests for the ten plants that survived the inspection of the check lane |
| `80e9dedc` | README, line 179 |

## Lines

`[x]` now: PROOF-1063, 1064, 1073, 1074, 1075, 1175, 1179, 1183; ENGINE-RUN-201.

| Line | Code | Tests |
|---|---|---|
| 1063 | `src/proof/check.rs` `cases` | `check/tests/payments.rs` every_scale_covers_fees_and_hostile_fees; `tests/proof-check/late_fees.rs` the_suite_invariants_evaluates_v1_to_v25… |
| 1064 | the same, and `compare/payments.rs` `unsound` | `late_fees.rs` a_fee_one_cent_higher_in_an_image_of_fees…; `tests/proof-compare.rs` a_fee_one_cent_higher_in_an_image_of_f0… |
| 1073, 1183 | `compare/payments.rs` `unsound`, `CardYear::pipeline` | `compare/payments/tests.rs` a_run_whose_barriers…; `tests/worked.rs` a_violated_invariant_fails_every_worked_example…; `proof-compare.rs` a_case_of_version_3_has_its_images_checked… |
| 1074, 1075 | `compare/payments/worked.rs` `total_failures`; `stated.rs` `Total` | `tests/worked.rs` the_module_holds_the_year_to_date_totals…, a_printed_total_one_cent_above… |
| 1179 | `worked.rs` `line_failures`; `stated.rs` `Line` | `tests/worked.rs` the_module_holds_the_lines…, a_line_with_the_lesser_amount… |
| 1175 | none (V22 was there) | `late_fees.rs` each_owed_bit_turned_over… |
| RUN-201 | none (the run tag was there) | `tests/run-assemble.rs` an_image_of_the_same_stream_under_another_late_fee_is_foreign |

T13 and T14 of rules §10.4 are cases of `tests/version-3/mod.rs`. `tests/proof-check/overtaken.rs` holds V22 to a table in which the payment seven behind, the one nine behind, or both were credited.

## Red

`red-1.log`, run at `d8adf6a7` less one correction: 16 tests failed. 15 failed for want of the behaviour: no case `fees`, no such assertion, the checker not asked at version 3, no total and no line stated.

The 16th, `each_owed_bit_turned_over…` (1175), failed through a fault of the test. It altered `images/epoch-N.img` of the newest epoch, but `check` reads that epoch from the savepoint file. The test now alters the savepoint file, and is green without a change of code. The RUN-201 test and the T13 rows were green from the start. All three therefore rest on their plants.

## End to end, before any code (release build at `365beae2`)

`card-year run --fixture F --dir D`, `check D`, `report statements D`, `compare D --epochs all`: exit 0 each.

| | `fees` | `hostile-fees` |
|---|---|---|
| records, epochs | 7,301, 366 | 7,346, 364 |
| statements cut | 576 | 552 |
| fees charged / not on a statement | 536,832 / 5,800 | 561,576 / 5,800 |
| `check` | V1 to V25, INV-029 and the three counters evaluated, **0 violations** | V1 to V25 and INV-029 evaluated, the three counters skipped (not well formed), **0 violations** |
| barriers clean / not | 366 / 0 | 358 / 6 |
| `report statements` | 576 lines | 552 lines |
| `compare` | equal | equal |
| digest | `07d6462a…aa9041` | `8128fbe9…64d2d2a5` |

`check` had reported 542 violations over `fees` before the checker followed version 3. No violation remains, so there is no defect to enter, and `BREAKS.md` is unchanged.

`check` judges one epoch, the newest. Every barrier is judged by `attack invariants`.

## `attack invariants` and `attack oracle` at `fast` (release build of `ec80eb17`)

`attack invariants --scale fast`: 7 cases passed. At version 3 it covers two streams, `fees` and `hostile-fees`.

- V1 to V13, V17, V19, V20, V22, V24, V25 and INV-029: at every barrier (366 and 364).
- V18 and V23: at every barrier but the first (365 and 363).
- V14, V15, V16 and V21: at clean barriers (366 and 358).
- No version 3 stream is run with a kill, and `release` and `long` add no further one.

`attack oracle --scale fast`: passed. The checker judged every barrier of 28 fee cases and 17 cases of overtaken payments. Totals were held in 7 cases, lines in 3.

`generate --world slice --rules-version 3 --late-fee-first 2000 --late-fee-repeat 2500`: exit 0, with the two amounts in the manifest. The README names these flags.

## Forks

1. `CHECKED_UP_TO` is gone, not raised. The checker follows every version there is, so a limit would only be a way to skip it unnoticed.
2. A case now also fails when the checker judged fewer barriers than the run has (the summary line `checked`). Without this, a run that did not ask the checker would pass 1073 and 1183. It applies to every version.
3. The oracle suite runs `card-year report statements` for streams of version 3 only. No line of an earlier version is stated.
4. The totals of F16 come from `proof-design.md` §9.4 and PROOF-1074; §10.3 itself does not state them.

## Shared files changed

`Ran` in `src/proof/compare/payments.rs` has two more fields (`checked`, `statements`); `Example` and `WorkedCase` have `totals` and `lines`. No stated value changed. `payments.rs` no longer says "both rules versions" anywhere; that TODO item was already resolved at `365beae2`.

## The inspection of the check lane (`L4a/INSPECT.md`)

Each item was checked against the tree. None is declined; one is taken with a change.

1. **Ten surviving plants.** Each has a test now, so none is left over. With his own edits planted again, each of the ten is caught, by exactly the one test named here and no other.

   | Plant | Test |
   |---|---|
   | C01 | `proof-core/fees.rs` a_statement_that_is_cut_in_the_year_after_its_closing_day… |
   | C03 | `proof-core/fees.rs` the_total_of_a_year_runs_on_past_the_twelfth_statement… |
   | A10 | `proof-check/late_fees.rs` the_look_back_reaches_six_statements_behind_the_twelfth_too |
   | A27 | `late_fees.rs` a_wrong_fee_is_found_at_an_unclean_barrier_too |
   | A15 | `late_fees.rs` v25_judges_an_account_that_claims_more_closed_cycles… |
   | A04 | `late_fees.rs` v2_v3_and_v4_add_the_fees…, one more row |
   | A19 | `proof-check/overtaken.rs` a_large_payment_out_of_turn_is_taken_like_a_small_one |
   | A26 | `proof-check.rs` the_suite_invariants_holds_at_every_barrier…, the floors of both fee fixtures |
   | D02 | `proof-core/fees.rs` the_default_directory_name_of_a_mutated_stream_of_version_3… |
   | D06 | `proof-core/versions.rs` a_fixture_excludes_the_flag_rules_version…, two more rows |

   In the first draft of these tests four failed on the unplanted code, all four through my own error. One was a wrong expectation: I had S2 of the late cut due on 23 January. Rules §6.4 asks for 21 days after the cut on 3 January, so it is due on 23 February and no fee falls on S3.
2. **README line 179.** The proposed text is used, except its last sentence. `invariants` now runs version 3 streams too, and `oracle` evaluates the invariants over them. Checked by running `generate --world payments --rules-version 3`, then `run`, `export` and `check`: exit 0 each, 0 violations, the two default amounts in the manifest.
3. **`CHECKED_UP_TO`.** Removed in `ec80eb17`. The section on `attack oracle` above says what the suite shows.
4. **Stale comments** in `tests/version-3/mod.rs`: both corrected.

## Plants

`plants.tsv`, one line a plant. Every plant ran against six targets: the library, `proof-check`, `proof-compare`, `proof-core`, `proof-attacks`, `run-assemble`. 32 of my own (q01 to q32): all caught. The inspector's ten (iA04 to iD06), with his edits: all caught.

- q30, a payment seven or more behind credited in pipeline and oracle both: `attack oracle --case T13` fails with V22 (`q30-attack.log`).
- q01 and q02 ran through `cargo test`. The others were built first and run in batches under one hold of the lock.

## The whole leg

`cargo test -p nc-gym-card -p nc-gym-card-oracle --no-fail-fast` at `80e9dedc`, under the lock, 23:58:39 to 00:12:50 on 29 and 30 December: **2,870 passed, 0 failed, 17 ignored**, 38 targets. The kernel log has no suspend from 18:00 on 29 December. Log: `leg-80e9dedc.log`.

By name, no test common to two legs changed its result:

| Against | Passed there | Gone | New |
|---|---|---|---|
| my leg at `d1ecee94` | 2,863 | 0 | 7 |
| the check lane, `4efdd490` | 2,758 | 4 | 116 |
| `cc/v3`, `63055cc5` | 2,809 | 2 | 63 |

The six that are gone were replaced before this work, and none of them is in `365beae2`: four by `f0f4603e` (world lines at versions 2 and 3), two by `53a390c8` (the check lane).

## Not verified

- The scales `release` and `long` of any suite, and the ignored tests.
- The plants ran against the six targets above and no others. The matrix, kill, errors, barriers, sim, world, ops, settle and oracle-package targets were not run against them.
- Lines of `rules-specs.md` that these tests also exercise (such as INV-036, INV-037, STMT-064) are still `[ ]`. They are not of this row and I did not judge them.
- The stated totals and lines are complete for today's text only: the tests count the places in §10.3 that state one.

