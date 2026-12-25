# DISAGREEMENTS, model B against `interest-examples.md`

`python3 score.py`: 47 examples equal, 0 not equal; 1,639 values compared, 0 differing. No model change was made after
the examples file was opened, apart from skipping empty entries in the log that only `inv.py` reads.

Compared: every statement-table cell, the derived closing and cut days, `previous_balance`, `status`, `cycle_index`, every
LEDGER sentence, the statement count and no dead letter (E1 to E38); E39 to E47 by the cases coded in `score.py`
(E41 record bytes and CRC included). Not compared: `purchase_count` (no table prints it), the "Shows" prose, egress bytes.

There is no mismatch to classify. What follows is where the examples and a requirement line give different numbers.

## The invariant line V30 (INV-048) on the skipped-TICK examples

`python3 v30_examples.py` judges the invariant lines on every example run. Only V30 is ever violated, in four:

| Example | `interest_sum` by SETTLE lines (= example) | By INV-048 | Arithmetic of the gap |
|---|---|---|---|
| E28, S2 | 201,970 | 471,970 (posting day = last day the step closes) or 246,970 (= first) | Last: payment 30,000 counts from 14 not 5 February, 30,000 x 9 = 270,000. First: purchase 5,000 counts from 5 not 14 February, 5,000 x 9 = 45,000 |
| E29, S2 | 196,970 | 471,970 (last) | 270,000 as above, plus the purchase on 14 February, 5,000 |
| E33, S1 | 900,000 | 930,000 | Retroactive days: `due_day - closing_day` = 23 against `due_day + 1 - cut_day` = 22; 30,000 x 1 |
| E37, S2 | 900,970 | 1,012,970 | The 4,000 posted by the step is inside S1's `new_balance`, so INV-048 counts it on all 29 days, SETTLE-094 on the last only: 4,000 x 28 = 112,000 |

Verdict: not an error in any example and not a binding contradiction. INV-048 applies to well-formed streams only, and
`rules-design.md` section 9 requires a TICK at every period of a day or less. INV-051 keeps a checker quiet unless it is told
the stream is well formed. A checker told so about one of these four streams would report V30 on a correct table. E28
also shows that INV-048's "the day that the posting step closes" names no single day for a step that closes several;
neither the first nor the last reproduces the SETTLE result.
