# FORKS, model B (written from interest-specs.md and rules-specs.md, before the examples file was opened)

Days are written as in 2028. "midnight tick" = a TICK stamped 00:00:00 exactly. Impl. = what model.py does.

| # | Place | Reading 1 (impl.) | Reading 2 | Input on which they differ |
|---|---|---|---|---|
| K1 | SETTLE-093/094 against INV-048 ("a posting day being the day that the posting step closes") | A step with `S != (d+1)*DAY_NS` leaves its clearings out of day `d` | INV-048: they are posted on day `d`, the day the step closes, so day `d` counts them | Revolving account, CLEARING 10,000 before a TICK at 5 Feb 01:00 (the one before it 4 Feb 00:00 or 23:00, so it closes 4 Feb). Day 4 Feb gets 10,000 less under reading 1. V30 as written then fails on a table the SETTLE lines produce, unless "well formed" forces midnight ticks |
| K2 | Same, step closing several days | `u` = 0 only for the last day of a midnight step; earlier days leave the step's clearings out | INV-048 "the day that the posting step closes" names no day when several are closed | CLEARING in a window whose TICK closes 4 and 5 Feb |
| K3 | SETTLE-098 multiplier `due_day + 1 - cut_day` against INV-048 `due_day - closing_day` | SETTLE: from `cut_day` | INV: from `closing_day + 1` | A step that cuts the statement two or more days after `closing_day`: tick 1 Feb 00:00, next 3 Feb 00:00, cycle day 1. Days 2 Feb get nothing for the old balance under reading 1 (they are processed after the close with `grace` 0 and `cycle_purchases` 0) |
| K4 | SETTLE-093/094 "whose grace is not 0 before the day's due tests" | `grace` as it stands when the day is reached, after closes of earlier days of the same step | value at the start of the step | A step closing a cycle day and the day after: bit 1 turns into bit 0, or bit 0 is dropped, between the two days |
| K5 | SETTLE-093 `u`: which clearings | every approval the post rule reached in this step, whatever the clearing's timestamp | only those stamped after the end of `d` | CLEARING stamped 4 Feb 12:00, the step is at 5 Feb 01:00 and closes 4 Feb. The text says the former |
| K6 | SETTLE-092 "first the day's addition ... for every account, after it the day's due tests" with SETTLE-093 `u` and payments | payments credited by the step lower `posted_balance` for every day the step closes, also days before the payment | a payment counts from its own day | PAYMENT stamped 5 Feb in a window whose step closes 4 and 5 Feb. The text says the former (value of `posted_balance`) |
| K7 | SETTLE-097 "have it in the posted_balance it adds for the days after d" | holds because a missed minimum implies a failed full-balance test the same day, so `grace` is not 0 after it | for an account with `grace` 0 the day adds `cycle_purchases`, which never holds a fee | unreachable: `minimum_due <= new_balance` |
| K8 | SETTLE-104 "count in cycle_payments every payment the same step credits" against STMT-037/042 | a close earlier in the same step zeroes `cycle_payments`; the payments belong to the first statement cut | every due day of the step sees them | needs a statement cut and due in one step: unreachable (`due_day >= cut_day + 21`) |
| K9 | STMT-102 "after the additions and tests of the closing day" when `grace` = 0 | `q` = 0 and the accumulated sum is discarded (STMT-111) | the sum is carried into the next cycle for a later failed test | Purchases in January, statement not yet due at the next close: cannot happen with daily ticks. STMT-111 settles it |
| K10 | STMT-113 "when the account's next cycle is charged" | "charged" = `grace` bit 0 set by the close; an account charged later by a failed test does not add the interest until `cycle_purchases` gives way to `posted_balance` | - | stated for completeness, no second outcome found |
| K11 | STMT-120 "calendar year to date ... of the interest of each", rate | the account's `AUTH.rate` (never changes) | - | none |
| K12 | WIRE-153 rate check on an ACCOUNT_OPEN to an open account | dead-lettered | accepted and ignored | second opening with rate 10,001. Text clear |

No case was found in which the SETTLE and STMT lines alone allow two tables for one stream. K1 to K3 are places
where the invariant line INV-048 (V30) and the SETTLE lines give different numbers outside one-midnight-tick-per-day streams.
INV-045's clause "when last_settle_ns = (z.due_day + 1) x DAY_NS, is 1 exactly when cycle_payments < new_balance" was not
checked by a model run (no invariant checker here).
