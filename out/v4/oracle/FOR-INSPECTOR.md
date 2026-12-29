# Version 4, the oracle: for the inspector

Branch `cc/v4-oracle`, `21849968..68d47639`: tests, then the parameter, then the rule. Only `gym/card-year/oracle/` changed.

## Claims to check

1. Every value of L1 to L32, X1 and X2 stands in `tests/approval_life.rs`. The rows of the tables were made from the text by a script; the four statements (L16, L17, L28 twice), the TICK patterns and the parameters were typed by hand. Compare those first.
2. The rule is `expire` and the arm `EXPIRED` of the post rule in `src/settle.rs`, and the range check in `src/plan.rs`. Nothing else in the code decides anything about version 4.
3. The term is compared with the second of the step; more than one hold of an account can end in one step; `settled_s` of an expiry is that second; a late clearing is posted in full, counted, and writes `settled_s`.
4. Versions 1 to 3 give what the base gives, whatever `hold_days` holds (harness below).
5. `tests/approval_life_streams.rs` states the outcome of an approval a second time, from its whole history (`History::settled`), not step by step. It was written by the same author as the code: a misreading of the text would be in both.
6. Each LIFE line the oracle can hold is cited by a test: 001, 002, 005 to 033, 037. Not held here: 003, 004 (manifest), 034 to 036 (checker).
7. L26 has a restart. The interface has none, so `src/state_tests.rs` hands the table and the last checkpoint number to a second model.
8. The `match` in the post rule also catches states above 4, which no stream produces, like `PENDING`; the base did the same.

## The red log

| Stage | Code | Passed | Failed |
|---|---|---|---|
| base `21849968` | — | 238 | 0 |
| red 1 | the field `hold_days`, nothing else | 208 | 87 |
| red 2 | version 4 accepted and `HOLD_DAYS` judged, no expiry | 259 | 36 |
| green `68d47639` | the rule | 295 | 0 |

Reasons, one line per failed test: `logs/red-reasons.txt`; whole logs `logs/red1-run.log`, `logs/red2-run.log`.

- Red 1: 76 fail because `Model::new` refuses version 4 ("none of 1, 2 and 3"), 4 are the tests of the parameters, 7 are hand-built tables, which do not pass `Model::new`, and fail because no hold ends.
- Red 2: all 36 fail because no hold ends. L12 shows it indirectly: its second request is declined, since the credit was never released.
- The examples that pass at red 2 hold without an expiry: L4, L6, L9, L14, L15, L21, L29, X1. A plant turns each of them red: L4 and L6 plants 09 and 10, L9 plants 09 and 16, L14 plant 34, L15 plant 23, L21 plant 29, L29 and X1 plant 16. Plant 34 was added because the first 33 left L14 green.
- After the red runs one test gained three assertions (which of several wrong parameters is named), and one loop of the stream test was rewritten without changing what it does. Those three assertions were not in the red runs; plant 30 turns that test red, which it did not before they were added.

## Plants

`plants/plants.py build WORKTREE WORKDIR`, then `flock /home/julian/Projects/machine.lock plants/plants.py run WORKTREE WORKDIR` (WORKDIR an existing directory of your own). It works on copies. Outcomes with the names of the tests: `logs/plants.log`.

Control: green, 295 passed. 34 plants, 34 red, none missed, on the code and tests of `68d47639`; the 35 builds are all different. An earlier run is discarded: its control had the binaries of plant 33 (cargo and old file times), which `plants.py` now prevents.

- The four points of the hand-over: 01 (end of the closed day: L31, the streams, the table of cases), 02 (one expiry per step: L31, the streams, the choice of six holds), 03 to 05 (`settled_s` of an expiry), 06 to 08 (late clearing: `settled_s`, count, full amount).
- Weakest: 14 (a wrapping difference) is seen by one hand-built table alone, because no stream has a `settled_s` after its step. 31 and 32 are seen by two tests each.

## Byte equality of versions 1 to 3

`harness/run.sh WORKTREE WORKDIR [STREAMS [SEED]]` builds the oracle of `21849968` (or `BASE=`) and that of the worktree side by side and compares, on pseudo-random streams with damaged, repeated, misaddressed and late records: the outcome of every record, the table and `last_statement` after every TICK and at the end. It takes the machine lock itself for the run.

Result with 20,000 streams, seed 1 (`logs/bytes.log`), no difference in any part:

| Part | Compared |
|---|---|
| versions 1, 2, 3 with any `hold_days` | 6,735, 6,661 and 6,604 streams; 12,948,633 records; 2,603,638 tables |
| `Model::new` with wild parameters | 68,604 accepted by both; 87,492 refused with the same words |
| base at version 3, new at version 4, term longer than the run | 5,000 streams; 3,268,370 records; 657,735 tables |

In the first part 25,250 approvals were still open at the end of the run after more than eight days, so an expiry at version 3 would have had something to end.

## After the judgement: `2baddcc2`

`cc/v4-text` (`b3d2b4b3`) is merged. No rule of the oracle changed, only a citation comment in `src/plan.rs`; the byte equality was not run again. 298 tests, green in debug and release. `logs/plants.log` and the two final logs are of this state: control green, 38 plants, 38 red (the counts above are those of `68d47639`).

- `an_expiry_releases_the_hold_of_the_slot_and_not_the_request_amount` (LIFE-010, 012, 013): a hand-built table, which no stream produces. Plant 35 releases the request amount and turns this test alone red.
- `an_unknown_rules_version_is_named_before_a_bad_amount_and_a_bad_term` (PROOF-597): plants 37 and 38.
- `at_version_4_an_amount_above_65_535_is_named_whether_the_term_is_good_or_bad` (PROOF-1065): plant 36.
- `at_version_4_a_term_outside_1_to_3_660_days_is_refused_by_name` (PROOF-1205) now also runs with both amounts at their bounds.

Still open in the text: `R = 4`, `run_tag = 0`, `hold_days = 0` meets PROOF-1205 to the letter, and the oracle names `RUN_TAG`, the first in the order of the rules. The same holds for the other older parameters and for PROOF-1065.
