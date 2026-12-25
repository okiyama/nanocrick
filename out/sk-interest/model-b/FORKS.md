# FORKS, model B

Written from `interest-specs.md` and `rules-specs.md` before the examples file was opened. "Impl." = what `model.py` does.
A midnight tick is a TICK stamped exactly 00:00:00. `inv.py` judges V2, V3, V19 and V26 to V30 on the model's own table
(`python3 fuzz.py 6`): with midnight ticks daily or 6-hourly, no violation in 2,832 checks; with skipped days or ticks at
01:00, only V30 (INV-048) is violated. That is K1 to K3.

| # | Place | Reading 1 (impl.) | Reading 2 | Input on which they differ |
|---|---|---|---|---|
| K1 | SETTLE-093/094 `u` against INV-048's "posting day" | A step with `S != (d+1)*DAY_NS` leaves its own clearings out of day `d` | INV-048: they are posted on day `d`, the day the step closes, so `d` counts them | Revolving account, CLEARING 500 on 25 Feb, then one TICK at 26 Feb 01:00 (previous 25 Feb 00:00): `interest_sum` is 500 lower than with a 00:00 tick |
| K2 | Same, a step closing several days | `u` = 0 only for the last day of a midnight step; earlier days leave the clearings out | INV-048 "the day that the posting step closes" names no day when several are closed | CLEARING in the window whose TICK closes 4 and 5 Feb |
| K3 | SETTLE-098 factor `due_day + 1 - cut_day` against INV-048 `due_day - closing_day` | From `cut_day` | From `closing_day` | Cycle day 1, TICKs 1 Feb 00:00 then 3 Feb 00:00: statement closed 1 Feb is cut 3 Feb; 2 Feb gets nothing for the old balance |
| K4 | SETTLE-093/094 "grace ... before the day's due tests" | `grace` as it stands when the day is reached, after closes of earlier days of the same step | Its value when the step began | A step closing a cycle day and the day after it |
| K5 | SETTLE-093/094 `u`: which clearings | Every clearing this step posts, whatever its timestamp | Only those stamped after the end of `d` | CLEARING stamped 4 Feb 12:00, TICK at 5 Feb 01:00 closing 4 Feb. The text says reading 1 |
| K6 | A step closing several days, with a payment | The payment is off `posted_balance` for every day of the step (SETTLE-092 credits first) | It counts from its own day | PAYMENT stamped 5 Feb, TICK closes 4 and 5 Feb. Text: reading 1 |
| K7 | SETTLE-097 "have it in the posted_balance it adds for the days after d" | Only days that add `posted_balance` (a charged fee implies a failed full test, so later days do) | A `grace` 0 account should also gain the fee | Unreachable: `minimum_due <= new_balance` |
| K8 | SETTLE-104 "every payment the same step credits" against STMT-037/042 | A close earlier in the step zeroes `cycle_payments`, the payments go to the first statement cut | Every due day of the step sees them | Needs a statement cut and due in one step: unreachable (`due_day >= cut_day + 21`) |
| K9 | STMT-113 "the account's next cycle is charged" | Charged = bit 0 of `grace` from the close; a cycle charged later by a failed test adds the old interest only from the day `posted_balance` is used (and through `new_balance` in the retroactive product) | From `d + 1` in every cycle that ends up charged | Pay less than `new_balance` on a transactor's due day: days `d+1 ..= due` add `cycle_purchases`, which holds no interest. No second table found |
| K10 | WIRE-153 rate test on an ACCOUNT_OPEN to an already open account | Dead-lettered | Accepted and ignored | Second opening with rate 10,001. The text is clear |

With the SETTLE and STMT lines alone, no stream was found that has two tables. K1 to K3 are the invariant line INV-048
(V30) giving other numbers than the SETTLE lines outside streams with one midnight tick per day.

Added after scoring: `rules-design.md` section 9, which defines "well formed", was read then. It puts a TICK at every
`START_NS + k x P` with `P` dividing a day, so every midnight has one and K1 to K3 lie outside INV-048's condition. They
are not forks in any table the card year must produce.
