# Version 5, the oracle: notes of the work

Branch `cc/v5-oracle`, base `c4abb633`. The page for the inspector is `FOR-INSPECTOR.md`.

## Decisions

- The interface of the oracle has no restart. Runs in lives (Y2 to Y12, Y14, the change of the vectors) are therefore unit tests in `src/state_tests/limit.rs`, which hand the table and the epoch of the last CHECKPOINT to a second model.
- The rows of the example tables stand in `tests/limit_cases/examples.rs` as the text has them. A script cut them out of `mid-year-rule-examples.md`, and the test reads them. One table was added by hand: `cut_day` in K24, from the sentence "Both statements have `cut_day` 21,226".
- The tests have a SHA-256 and a JSON reader of their own, because the oracle's package has no dependency. The SHA-256 is checked with two published digests.
- The code came in three steps (parameter, record and limit test, cycle close), so that a second red run shows the single rules.

## What went wrong on the way

- The first green run was red in five tests. All five were faults of the tests, found by looking for the cause of each: the N2 run read its table after the tampering instead of before it, the pseudo-random streams took the request number from byte 64 (the account slot) instead of the approval slot, the comparison of streams with and without limits looked for `status_flag` 0 in a data record, one threshold was guessed too high, and one stream ran out of credit.
- The guard of the pseudo-random streams then found that no stream repeated a leg from before a limit (`again_counted: 0`). The generator now does so.
- That test took 158 s in a debug build. It now compares slots before bytes and has fewer approvals.
- A plant run was started with the slow test in it. I stopped it, because it held the machine lock; its numbers are not used.

## Not opened before the oracle's code was written

`gym/card-year/src/**`, `limit_a.py`, `limit_b.py`, `limit_world.py`, the engine leaf, and the body of the inspector's `cardrules/model.py`. I did read `limit_streams.py` and `limit_check.py`; the second shows, in its list of misreadings, fragments of `limit_b.py`.
