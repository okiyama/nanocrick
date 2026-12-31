# rules — Worked Examples of Merchant Refunds

Specs: `refunds-specs.md`. Design: `refunds-design.md`. RF1 to RF61 are runs with refunds, RX1 to RX6 are refusals, bounds and neighbouring versions. Every value follows from the requirement lines; no example adds a rule. How refunds and interest meet is in `refunds-interest-examples.md`.

**The run of every example**, unless its line "Run" says otherwise:

- `A = 2`, `START_DAY = 21,184` (1 January 2028), `DAYS = 60`, `N = 4`, `F = 4`, `I = 4`, `LATE_FEE_FIRST = 3,000`, `LATE_FEE_REPEAT = 4,100`, `HOLD_DAYS = 7`, `STANDIN_TIMER_MS = 2,000`, `STANDIN_MAX_AMOUNT = 20,000`, `STANDIN_DAY_SUM = 50,000`, `STANDIN_DAY_COUNT = 5`. "Run" always names `R`.
- The slots of account 0 are AUTH 1, LEDGER 3, `statement(0, 0)` 5, `statement(0, 1)` 6, APPROVAL 9 to 12 for the request numbers 0 to 3 and REFUND 17 to 20 for the refund numbers 0 to 3. The table has `1 + 2 × (2 + 2 + 4 + 4) = 25` slots. Where `DAYS` is 91 there are three statements per account, those of account 0 in slots 5 to 7, its APPROVAL slots are 11 to 14 and its REFUND slots 19 to 22.
- `ACCOUNT_OPEN` for slot 1, limit 1,000,000, cycle day 1, `rate` 0, stamped 23:00 on the day before the range. Account 1 is never opened.
- One TICK at each full hour from `START_NS` to `END_NS`, with a CHECKPOINT after each one at 00:00. A record stands after every TICK stamped at or before its own time and before the next.
- Every request goes to issuer 1. `answer_ms` is 0 on both legs of each: the issuer answers in time.

**The calendar.** With cycle day 1, `statement(0, 0)` closes on 1 January, is cut by the TICK of 2 January 00:00 and is due on 24 January. `statement(0, 1)` closes on 1 February, is cut on 2 February and is due on 24 February; `statement(0, 2)` closes on 1 March. The step of the TICK at 00:00 on the 25th makes the due test. 1 January is day 21,184, 24 January day 21,207, 1 February day 21,215.

**How to read the tables.** Times are UTC, amounts cents. "Purchase" stands for three records with one time and one amount: `AUTH_DECIDE`, `AUTH_RECORD` and a `CLEARING` with `part` 0 and `more` 0. "Dropped" means accepted without output. The second table of an example shows the table after the named TICK: the refund's slot first, then LEDGER slot 3 from `posted_balance` to `cycle_late_fee`, and `open_to_buy` of AUTH slot 1. `marks` is the sum of 1 `OVER_REFUNDED`, 2 `NOT_POSTED` and 4 `AFTER_TEST`. A statement line shows the fields that refunds touch, and of `STATEMENT.flags` bit 0 (`PAST_DUE`) alone. Bit 1 (`NO_GRACE`), `STATEMENT.interest_sum`, `LEDGER.interest_sum` and `LEDGER.grace` are kept at a rate of 0 too. They are not stated here and follow from the lines on interest in `refunds-specs.md` and `interest-specs.md`; every `closing_day`, `cut_day` and `due_day` is that of the calendar above. `WORLD.recon_breaks` is 0 at the end of a run.

**Left and required** are the words of `refunds-design.md` §2: what is left of the last statement after the old parts of refunds, and the lesser of that and its minimum.

## RF1: everything on the statement comes back

Run: `R = 9`.

| Record at | Record | Outcome at intake |
|---|---|---|
| 1 Jan 09:30 | purchase: slot 9, 60,000 | approved, emitted |
| 10 Jan 10:20 | `REFUND`: slot 17, 60,000 for slot 9 | dropped |

| After the TICK | Refund slot | `state` | `marks` | `credited_cycle` | `credited_day` | `new_part` | `posted_balance` | `cycle_purchases` | `cycle_payments` | `past_due` | `cycle_late_fee` | `open_to_buy` |
|---|---|---|---|---|---|---|---|---|---|---|---|---|
| 10 Jan 11:00 | 17 | 1 | 0 | 1 | 21,193 | 0 | 0 | 0 | 0 | 0 | 0 | 1,000,000 |
| 25 Jan 00:00 | 17 | 1 | 0 | 1 | 21,193 | 0 | 0 | 0 | 0 | 0 | 0 | 1,000,000 |

`statement(0, 0)`, slot 5: `previous_balance` 0, `purchases` 60,000, `payments` 0, `late_fee` 0, `new_balance` 60,000, `minimum_due` 2,500, `flags` 0.

`statement(0, 1)`, slot 6: `previous_balance` 60,000, `purchases` 0, `payments` 0, `late_fee` 0, `new_balance` 0, `minimum_due` 0, `flags` 0.

The purchase was posted in cycle 0 and the refund is credited in cycle 1, so all of it is old: `60,000 − 0 = 60,000`. Left of the statement is `60,000 − 60,000 = 0`, so nothing is required on 24 January, although the statement still prints a minimum of 2,500.

## RF2: a purchase of the current cycle comes back

Run: `R = 9`.

| Record at | Record | Outcome at intake |
|---|---|---|
| 1 Jan 09:30 | purchase: slot 9, 60,000 | approved, emitted |
| 5 Jan 12:20 | purchase: slot 10, 60,000 | approved, emitted |
| 10 Jan 10:20 | `REFUND`: slot 17, 60,000 for slot 10 | dropped |

| After the TICK | Refund slot | `state` | `marks` | `credited_cycle` | `credited_day` | `new_part` | `posted_balance` | `cycle_purchases` | `cycle_payments` | `past_due` | `cycle_late_fee` | `open_to_buy` |
|---|---|---|---|---|---|---|---|---|---|---|---|---|
| 10 Jan 11:00 | 17 | 1 | 0 | 1 | 21,193 | 60,000 | 60,000 | 60,000 | 0 | 0 | 0 | 940,000 |
| 25 Jan 00:00 | 17 | 1 | 0 | 1 | 21,193 | 60,000 | 62,500 | 60,000 | 0 | 1 | 2,500 | 937,500 |

`statement(0, 1)`, slot 6: `previous_balance` 60,000, `purchases` 60,000, `payments` 0, `late_fee` 2,500, `new_balance` 62,500, `minimum_due` 3,125, `flags` 1.

The purchase of 5 January is no part of the statement, and its refund takes nothing off it: the new part is the whole refund. Left are 60,000 and required the full minimum of 2,500. The account owes 60,000 and has paid nothing. The late fee is the lesser of 3,000 and 2,500. On the next statement `60,000 + 60,000 + 2,500 − 60,000 = 62,500`, and the minimum is `625 + 2,500 = 3,125`. A refund is no payment: `cycle_payments` stays 0.

## RF3: less than the minimum is left

Run: `R = 9`.

| Record at | Record | Outcome at intake |
|---|---|---|
| 1 Jan 09:30 | purchase: slot 9, 60,000 | approved, emitted |
| 10 Jan 10:20 | `REFUND`: slot 17, 58,000 for slot 9 | dropped |

| After the TICK | Refund slot | `state` | `marks` | `credited_cycle` | `credited_day` | `new_part` | `posted_balance` | `cycle_purchases` | `cycle_payments` | `past_due` | `cycle_late_fee` | `open_to_buy` |
|---|---|---|---|---|---|---|---|---|---|---|---|---|
| 10 Jan 11:00 | 17 | 1 | 0 | 1 | 21,193 | 0 | 2,000 | 0 | 0 | 0 | 0 | 998,000 |
| 25 Jan 00:00 | 17 | 1 | 0 | 1 | 21,193 | 0 | 4,000 | 0 | 0 | 1 | 2,000 | 996,000 |

`statement(0, 1)`, slot 6: `previous_balance` 60,000, `purchases` 0, `payments` 0, `late_fee` 2,000, `new_balance` 4,000, `minimum_due` 2,500, `flags` 1.

Left are `60,000 − 58,000 = 2,000`, less than the minimum, so 2,000 are required. Nothing is paid. The late fee is at most the required amount. The balance is `2,000 + 2,000 = 4,000`; 1% of it plus the fee are `40 + 2,000 = 2,040`, so the next minimum is 2,500.

## RF4: everything comes back and a new purchase is kept

Run: `R = 9`.

| Record at | Record | Outcome at intake |
|---|---|---|
| 1 Jan 09:30 | purchase: slot 9, 60,000 | approved, emitted |
| 5 Jan 12:20 | purchase: slot 10, 10,000 | approved, emitted |
| 10 Jan 10:20 | `REFUND`: slot 17, 60,000 for slot 9 | dropped |

| After the TICK | Refund slot | `state` | `marks` | `credited_cycle` | `credited_day` | `new_part` | `posted_balance` | `cycle_purchases` | `cycle_payments` | `past_due` | `cycle_late_fee` | `open_to_buy` |
|---|---|---|---|---|---|---|---|---|---|---|---|---|
| 10 Jan 11:00 | 17 | 1 | 0 | 1 | 21,193 | 0 | 10,000 | 10,000 | 0 | 0 | 0 | 990,000 |
| 25 Jan 00:00 | 17 | 1 | 0 | 1 | 21,193 | 0 | 10,000 | 10,000 | 0 | 0 | 0 | 990,000 |

`statement(0, 1)`, slot 6: `previous_balance` 60,000, `purchases` 10,000, `payments` 0, `late_fee` 0, `new_balance` 10,000, `minimum_due` 2,500, `flags` 0.

The account owes 10,000, but no statement has asked for them yet. Left of the last one is 0.

## RF5: a refund for a purchase that was never requested

Run: `R = 9`.

| Record at | Record | Outcome at intake |
|---|---|---|
| 1 Jan 09:30 | purchase: slot 9, 60,000 | approved, emitted |
| 10 Jan 10:20 | `REFUND`: slot 17, 60,000 for slot 11 | dropped |

| After the TICK | Refund slot | `state` | `marks` | `credited_cycle` | `credited_day` | `new_part` | `posted_balance` | `cycle_purchases` | `cycle_payments` | `past_due` | `cycle_late_fee` | `open_to_buy` |
|---|---|---|---|---|---|---|---|---|---|---|---|---|
| 10 Jan 11:00 | 17 | 1 | 2 | 1 | 21,193 | 0 | 0 | 0 | 0 | 0 | 0 | 1,000,000 |
| 25 Jan 00:00 | 17 | 1 | 2 | 1 | 21,193 | 0 | 0 | 0 | 0 | 0 | 0 | 1,000,000 |

`statement(0, 1)`, slot 6: `previous_balance` 60,000, `purchases` 0, `payments` 0, `late_fee` 0, `new_balance` 0, `minimum_due` 0, `flags` 0.

Nothing is posted for slot 11, so the refund is marked `NOT_POSTED` and all of it is old. The balance is `60,000 − 60,000 = 0`, and an account that owes nothing pays no fee.

## RF6: a new purchase comes back with its shipping

Run: `R = 9`.

| Record at | Record | Outcome at intake |
|---|---|---|
| 1 Jan 09:30 | purchase: slot 9, 2,500 | approved, emitted |
| 5 Jan 12:20 | purchase: slot 10, 60,000 | approved, emitted |
| 10 Jan 10:20 | `REFUND`: slot 17, 61,000 for slot 10 | dropped |

| After the TICK | Refund slot | `state` | `marks` | `credited_cycle` | `credited_day` | `new_part` | `posted_balance` | `cycle_purchases` | `cycle_payments` | `past_due` | `cycle_late_fee` | `open_to_buy` |
|---|---|---|---|---|---|---|---|---|---|---|---|---|
| 10 Jan 11:00 | 17 | 1 | 1 | 1 | 21,193 | 60,000 | 1,500 | 60,000 | 0 | 0 | 0 | 998,500 |
| 25 Jan 00:00 | 17 | 1 | 1 | 1 | 21,193 | 60,000 | 3,000 | 60,000 | 0 | 1 | 1,500 | 997,000 |

`statement(0, 0)`, slot 5: `previous_balance` 0, `purchases` 2,500, `payments` 0, `late_fee` 0, `new_balance` 2,500, `minimum_due` 2,500, `flags` 0.

`statement(0, 1)`, slot 6: `previous_balance` 2,500, `purchases` 60,000, `payments` 0, `late_fee` 1,500, `new_balance` 3,000, `minimum_due` 2,500, `flags` 1.

The refund is 1,000 larger than the purchase: `OVER_REFUNDED`. Its new part is 60,000 and its old part `61,000 − 60,000 = 1,000`. Left are `2,500 − 1,000 = 1,500`, which is what the account owes.

## RF7: a refund larger than the debt

Run: `R = 9`.

| Record at | Record | Outcome at intake |
|---|---|---|
| 1 Jan 09:30 | purchase: slot 9, 60,000 | approved, emitted |
| 10 Jan 10:20 | `REFUND`: slot 17, 70,000 for slot 11 | dropped |

| After the TICK | Refund slot | `state` | `marks` | `credited_cycle` | `credited_day` | `new_part` | `posted_balance` | `cycle_purchases` | `cycle_payments` | `past_due` | `cycle_late_fee` | `open_to_buy` |
|---|---|---|---|---|---|---|---|---|---|---|---|---|
| 10 Jan 11:00 | 17 | 1 | 2 | 1 | 21,193 | 0 | −10,000 | 0 | 0 | 0 | 0 | 1,010,000 |
| 25 Jan 00:00 | 17 | 1 | 2 | 1 | 21,193 | 0 | −10,000 | 0 | 0 | 0 | 0 | 1,010,000 |

`statement(0, 1)`, slot 6: `previous_balance` 60,000, `purchases` 0, `payments` 0, `late_fee` 0, `new_balance` −10,000, `minimum_due` 0, `flags` 0.

The balance is `60,000 − 70,000 = −10,000`. Left of the statement is 0, not less. The account is in credit, which it carries, and its next statement asks for nothing.

## RF8: a refund that names no purchase

Run: `R = 9`.

| Record at | Record | Outcome at intake |
|---|---|---|
| 1 Jan 09:30 | purchase: slot 9, 60,000 | approved, emitted |
| 5 Jan 12:20 | purchase: slot 10, 60,000 | approved, emitted |
| 10 Jan 10:20 | `REFUND`: slot 17, 60,000 for no purchase | dropped |

| After the TICK | Refund slot | `state` | `marks` | `credited_cycle` | `credited_day` | `new_part` | `posted_balance` | `cycle_purchases` | `cycle_payments` | `past_due` | `cycle_late_fee` | `open_to_buy` |
|---|---|---|---|---|---|---|---|---|---|---|---|---|
| 10 Jan 11:00 | 17 | 1 | 0 | 1 | 21,193 | 0 | 60,000 | 60,000 | 0 | 0 | 0 | 940,000 |
| 25 Jan 00:00 | 17 | 1 | 0 | 1 | 21,193 | 0 | 60,000 | 60,000 | 0 | 0 | 0 | 940,000 |

`statement(0, 1)`, slot 6: `previous_balance` 60,000, `purchases` 60,000, `payments` 0, `late_fee` 0, `new_balance` 60,000, `minimum_due` 2,500, `flags` 0.

These records fit two stories. In one the cardholder has sent back the purchase of 5 January and owes the statement; in the other the purchase of 1 January, and the statement is settled. The rule takes the second: the refund is old, nothing is left, and no fee is charged. In the first story 60,000 are owed and a minimum of 2,500 is not asked for. The next statement asks for one.

## RF9: paid in full, then refunded

Run: `R = 9`.

| Record at | Record | Outcome at intake |
|---|---|---|
| 1 Jan 09:30 | purchase: slot 9, 60,000 | approved, emitted |
| 10 Jan 10:20 | `PAYMENT`: number 0, 60,000 | dropped |
| 15 Jan 10:20 | `REFUND`: slot 17, 60,000 for slot 9 | dropped |

| After the TICK | Refund slot | `state` | `marks` | `credited_cycle` | `credited_day` | `new_part` | `posted_balance` | `cycle_purchases` | `cycle_payments` | `past_due` | `cycle_late_fee` | `open_to_buy` |
|---|---|---|---|---|---|---|---|---|---|---|---|---|
| 15 Jan 11:00 | 17 | 1 | 0 | 1 | 21,198 | 0 | −60,000 | 0 | 60,000 | 0 | 0 | 1,060,000 |
| 25 Jan 00:00 | 17 | 1 | 0 | 1 | 21,198 | 0 | −60,000 | 0 | 60,000 | 0 | 0 | 1,060,000 |

`statement(0, 1)`, slot 6: `previous_balance` 60,000, `purchases` 0, `payments` 60,000, `late_fee` 0, `new_balance` −60,000, `minimum_due` 0, `flags` 0.

The account is in credit by what it paid. The payment stands as a payment and the refund as a refund.

## RF10: a part of what is left is paid

Run: `R = 9`.

| Record at | Record | Outcome at intake |
|---|---|---|
| 1 Jan 09:30 | purchase: slot 9, 60,000 | approved, emitted |
| 10 Jan 10:20 | `REFUND`: slot 17, 58,000 for slot 9 | dropped |
| 15 Jan 10:20 | `PAYMENT`: number 0, 1,999 | dropped |

| After the TICK | Refund slot | `state` | `marks` | `credited_cycle` | `credited_day` | `new_part` | `posted_balance` | `cycle_purchases` | `cycle_payments` | `past_due` | `cycle_late_fee` | `open_to_buy` |
|---|---|---|---|---|---|---|---|---|---|---|---|---|
| 25 Jan 00:00 | 17 | 1 | 0 | 1 | 21,193 | 0 | 2,001 | 0 | 1,999 | 1 | 2,000 | 997,999 |

`statement(0, 1)`, slot 6: `previous_balance` 60,000, `purchases` 0, `payments` 1,999, `late_fee` 2,000, `new_balance` 2,001, `minimum_due` 2,001, `flags` 1.

One cent is missing. The fee is the lesser of 3,000 and the whole required amount, not of the missing cent, as for a minimum paid in part (`rules-design.md` §10.3, F6). The balance is `60,000 − 58,000 − 1,999 + 2,000 = 2,001`.

## RF11: a refund in the cycle of its purchase

Run: `R = 9`.

| Record at | Record | Outcome at intake |
|---|---|---|
| 1 Jan 09:30 | purchase: slot 9, 100,000 | approved, emitted |
| 1 Jan 15:20 | `REFUND`: slot 17, 40,000 for slot 9 | dropped |

| After the TICK | Refund slot | `state` | `marks` | `credited_cycle` | `credited_day` | `new_part` | `posted_balance` | `cycle_purchases` | `cycle_payments` | `past_due` | `cycle_late_fee` | `open_to_buy` |
|---|---|---|---|---|---|---|---|---|---|---|---|---|
| 1 Jan 16:00 | 17 | 1 | 0 | 0 | 21,184 | 40,000 | 60,000 | 100,000 | 0 | 0 | 0 | 940,000 |
| 25 Jan 00:00 | 17 | 1 | 0 | 0 | 21,184 | 40,000 | 62,500 | 0 | 0 | 1 | 2,500 | 937,500 |

After the TICK of 1 Jan 16:00, slot 3 has `cycle_purchase_count` 1.

After the TICK of 2 Jan 00:00, slot 5 has `purchase_count` 1.

`statement(0, 0)`, slot 5: `previous_balance` 0, `purchases` 100,000, `payments` 0, `late_fee` 0, `new_balance` 60,000, `minimum_due` 2,500, `flags` 0.

Purchase and refund stand on one statement: `100,000 − 40,000 = 60,000`. `purchases` shows the purchase in full. The refund was taken off before the cut, so nothing comes off again afterwards: left are 60,000, required 2,500.

## RF12: credited by the step that cuts

Run: `R = 9`.

| Record at | Record | Outcome at intake |
|---|---|---|
| 1 Jan 09:30 | purchase: slot 9, 60,000 | approved, emitted |
| 1 Jan 23:30 | `REFUND`: slot 17, 60,000 for slot 9 | dropped |

| After the TICK | Refund slot | `state` | `marks` | `credited_cycle` | `credited_day` | `new_part` | `posted_balance` | `cycle_purchases` | `cycle_payments` | `past_due` | `cycle_late_fee` | `open_to_buy` |
|---|---|---|---|---|---|---|---|---|---|---|---|---|
| 2 Jan 00:00 | 17 | 1 | 0 | 0 | 21,184 | 60,000 | 0 | 0 | 0 | 0 | 0 | 1,000,000 |
| 25 Jan 00:00 | 17 | 1 | 0 | 0 | 21,184 | 60,000 | 0 | 0 | 0 | 0 | 0 | 1,000,000 |

`statement(0, 0)`, slot 5: `previous_balance` 0, `purchases` 60,000, `payments` 0, `late_fee` 0, `new_balance` 0, `minimum_due` 0, `flags` 0.

The step of 2 January 00:00 credits the refund and then cuts the statement, which is `60,000 − 60,000 = 0` and asks for nothing.

## RF13: the first window after the cut

Run: `R = 9`.

| Record at | Record | Outcome at intake |
|---|---|---|
| 1 Jan 09:30 | `AUTH_DECIDE`, then `AUTH_RECORD`: slot 9, 60,000 | approved, emitted |
| 1 Jan 23:30 | `CLEARING`, `part` 0, `more` 0: slot 9, 60,000 | dropped |
| 2 Jan 00:30 | `REFUND`: slot 17, 60,000 for slot 9 | dropped |

| After the TICK | Refund slot | `state` | `marks` | `credited_cycle` | `credited_day` | `new_part` | `posted_balance` | `cycle_purchases` | `cycle_payments` | `past_due` | `cycle_late_fee` | `open_to_buy` |
|---|---|---|---|---|---|---|---|---|---|---|---|---|
| 2 Jan 01:00 | 17 | 1 | 0 | 1 | 21,185 | 0 | 0 | 0 | 0 | 0 | 0 | 1,000,000 |
| 25 Jan 00:00 | 17 | 1 | 0 | 1 | 21,185 | 0 | 0 | 0 | 0 | 0 | 0 | 1,000,000 |

`statement(0, 0)`, slot 5: `previous_balance` 0, `purchases` 60,000, `payments` 0, `late_fee` 0, `new_balance` 60,000, `minimum_due` 2,500, `flags` 0.

`statement(0, 1)`, slot 6: `previous_balance` 60,000, `purchases` 0, `payments` 0, `late_fee` 0, `new_balance` 0, `minimum_due` 0, `flags` 0.

The step that cuts the statement posts the purchase first, so it is a purchase of cycle 0. One hour later its refund is old, and covers the statement.

## RF14: bought before the cut, charged after it

Run: `R = 9`.

| Record at | Record | Outcome at intake |
|---|---|---|
| 1 Jan 09:30 | purchase: slot 9, 60,000 | approved, emitted |
| 1 Jan 18:20 | `AUTH_DECIDE`, then `AUTH_RECORD`: slot 10, 10,000 | approved, emitted |
| 2 Jan 10:20 | `CLEARING`, `part` 0, `more` 0: slot 10, 10,000 | dropped |
| 5 Jan 10:20 | `REFUND`: slot 17, 10,000 for slot 10 | dropped |

| After the TICK | Refund slot | `state` | `marks` | `credited_cycle` | `credited_day` | `new_part` | `posted_balance` | `cycle_purchases` | `cycle_payments` | `past_due` | `cycle_late_fee` | `open_to_buy` |
|---|---|---|---|---|---|---|---|---|---|---|---|---|
| 5 Jan 11:00 | 17 | 1 | 0 | 1 | 21,188 | 10,000 | 60,000 | 10,000 | 0 | 0 | 0 | 940,000 |
| 25 Jan 00:00 | 17 | 1 | 0 | 1 | 21,188 | 10,000 | 62,500 | 10,000 | 0 | 1 | 2,500 | 937,500 |

`statement(0, 1)`, slot 6: `previous_balance` 60,000, `purchases` 10,000, `payments` 0, `late_fee` 2,500, `new_balance` 62,500, `minimum_due` 3,125, `flags` 1.

The day that counts is that of the charge, not of the sale: the statement of 1 January does not hold the 10,000.

## RF15: the last window that counts for the due day

Run: `R = 9`.

| Record at | Record | Outcome at intake |
|---|---|---|
| 1 Jan 09:30 | purchase: slot 9, 60,000 | approved, emitted |
| 24 Jan 23:30 | `REFUND`: slot 17, 60,000 for slot 9 | dropped |

| After the TICK | Refund slot | `state` | `marks` | `credited_cycle` | `credited_day` | `new_part` | `posted_balance` | `cycle_purchases` | `cycle_payments` | `past_due` | `cycle_late_fee` | `open_to_buy` |
|---|---|---|---|---|---|---|---|---|---|---|---|---|
| 25 Jan 00:00 | 17 | 1 | 0 | 1 | 21,207 | 0 | 0 | 0 | 0 | 0 | 0 | 1,000,000 |

`statement(0, 1)`, slot 6: `previous_balance` 60,000, `purchases` 0, `payments` 0, `late_fee` 0, `new_balance` 0, `minimum_due` 0, `flags` 0.

The step that closes 24 January credits the refund before it tests.

## RF16: the first window that does not count

Run: `R = 9`.

| Record at | Record | Outcome at intake |
|---|---|---|
| 1 Jan 09:30 | purchase: slot 9, 60,000 | approved, emitted |
| 25 Jan 00:30 | `REFUND`: slot 17, 60,000 for slot 9 | dropped |

| After the TICK | Refund slot | `state` | `marks` | `credited_cycle` | `credited_day` | `new_part` | `posted_balance` | `cycle_purchases` | `cycle_payments` | `past_due` | `cycle_late_fee` | `open_to_buy` |
|---|---|---|---|---|---|---|---|---|---|---|---|---|
| 25 Jan 00:00 | 17 | 0 | 0 | 0 | 0 | 0 | 62,500 | 0 | 0 | 1 | 2,500 | 937,500 |
| 25 Jan 01:00 | 17 | 1 | 4 | 1 | 21,208 | 0 | 2,500 | 0 | 0 | 1 | 2,500 | 997,500 |

`statement(0, 1)`, slot 6: `previous_balance` 60,000, `purchases` 0, `payments` 0, `late_fee` 2,500, `new_balance` 2,500, `minimum_due` 2,500, `flags` 1.

The test comes first and finds 60,000 left. The refund is credited an hour later, marked `AFTER_TEST`, and changes neither the mark nor the fee. The next statement is `60,000 + 2,500 − 60,000 = 2,500`: the fee alone.

## RF17: an order in two parcels, the first one comes back

Run: `R = 9`.

| Record at | Record | Outcome at intake |
|---|---|---|
| 1 Jan 09:30 | `AUTH_DECIDE`, then `AUTH_RECORD`: slot 9, 30,000 | approved, emitted |
| 1 Jan 12:20 | `CLEARING`, `part` 0, `more` 1: slot 9, 12,000 | dropped |
| 3 Jan 12:20 | `CLEARING`, `part` 1, `more` 0: slot 9, 18,000 | dropped |
| 10 Jan 10:20 | `REFUND`: slot 17, 12,000 for slot 9 | dropped |

| After the TICK | Refund slot | `state` | `marks` | `credited_cycle` | `credited_day` | `new_part` | `posted_balance` | `cycle_purchases` | `cycle_payments` | `past_due` | `cycle_late_fee` | `open_to_buy` |
|---|---|---|---|---|---|---|---|---|---|---|---|---|
| 10 Jan 11:00 | 17 | 1 | 0 | 1 | 21,193 | 0 | 18,000 | 18,000 | 0 | 0 | 0 | 982,000 |
| 25 Jan 00:00 | 17 | 1 | 0 | 1 | 21,193 | 0 | 18,000 | 18,000 | 0 | 0 | 0 | 982,000 |

After the TICK of 1 Jan 13:00, slot 9 has `posted` 12,000, `last_cycle` 0, `last_cycle_posted` 12,000.

After the TICK of 3 Jan 13:00, slot 9 has `posted` 30,000, `last_cycle` 1, `last_cycle_posted` 18,000.

`statement(0, 0)`, slot 5: `previous_balance` 0, `purchases` 12,000, `payments` 0, `late_fee` 0, `new_balance` 12,000, `minimum_due` 2,500, `flags` 0.

`statement(0, 1)`, slot 6: `previous_balance` 12,000, `purchases` 18,000, `payments` 0, `late_fee` 0, `new_balance` 18,000, `minimum_due` 2,500, `flags` 0.

Before the current cycle `30,000 − 18,000 = 12,000` were posted, and nobody has given them back. The refund gives them back first, so all of it is old and nothing is left of the statement. No message says which parcel came back.

## RF18: the same order, the second parcel comes back

Run: `R = 9`.

| Record at | Record | Outcome at intake |
|---|---|---|
| 1 Jan 09:30 | `AUTH_DECIDE`, then `AUTH_RECORD`: slot 9, 30,000 | approved, emitted |
| 1 Jan 12:20 | `CLEARING`, `part` 0, `more` 1: slot 9, 12,000 | dropped |
| 3 Jan 12:20 | `CLEARING`, `part` 1, `more` 0: slot 9, 18,000 | dropped |
| 10 Jan 10:20 | `REFUND`: slot 17, 18,000 for slot 9 | dropped |

| After the TICK | Refund slot | `state` | `marks` | `credited_cycle` | `credited_day` | `new_part` | `posted_balance` | `cycle_purchases` | `cycle_payments` | `past_due` | `cycle_late_fee` | `open_to_buy` |
|---|---|---|---|---|---|---|---|---|---|---|---|---|
| 10 Jan 11:00 | 17 | 1 | 0 | 1 | 21,193 | 6,000 | 12,000 | 18,000 | 0 | 0 | 0 | 988,000 |
| 25 Jan 00:00 | 17 | 1 | 0 | 1 | 21,193 | 6,000 | 12,000 | 18,000 | 0 | 0 | 0 | 988,000 |

`statement(0, 1)`, slot 6: `previous_balance` 12,000, `purchases` 18,000, `payments` 0, `late_fee` 0, `new_balance` 12,000, `minimum_due` 2,500, `flags` 0.

The refund takes the 12,000 posted earlier first and `18,000 − 12,000 = 6,000` of what was posted in this cycle. Left is 0. The account owes 12,000, for which the next statement asks: a minimum of 2,500 is passed over once, as in RF8.

## RF19: the whole order comes back in two refunds

Run: `R = 9`.

| Record at | Record | Outcome at intake |
|---|---|---|
| 1 Jan 09:30 | `AUTH_DECIDE`, then `AUTH_RECORD`: slot 9, 30,000 | approved, emitted |
| 1 Jan 12:20 | `CLEARING`, `part` 0, `more` 1: slot 9, 12,000 | dropped |
| 3 Jan 12:20 | `CLEARING`, `part` 1, `more` 0: slot 9, 18,000 | dropped |
| 10 Jan 10:20 | `REFUND`: slot 17, 12,000 for slot 9 | dropped |
| 12 Jan 10:20 | `REFUND`: slot 18, 18,000 for slot 9 | dropped |

| After the TICK | Refund slot | `state` | `marks` | `credited_cycle` | `credited_day` | `new_part` | `posted_balance` | `cycle_purchases` | `cycle_payments` | `past_due` | `cycle_late_fee` | `open_to_buy` |
|---|---|---|---|---|---|---|---|---|---|---|---|---|
| 10 Jan 11:00 | 17 | 1 | 0 | 1 | 21,193 | 0 | 18,000 | 18,000 | 0 | 0 | 0 | 982,000 |
| 12 Jan 11:00 | 18 | 1 | 0 | 1 | 21,195 | 18,000 | 0 | 18,000 | 0 | 0 | 0 | 1,000,000 |
| 25 Jan 00:00 | 18 | 1 | 0 | 1 | 21,195 | 18,000 | 0 | 18,000 | 0 | 0 | 0 | 1,000,000 |

`statement(0, 1)`, slot 6: `previous_balance` 12,000, `purchases` 18,000, `payments` 0, `late_fee` 0, `new_balance` 0, `minimum_due` 0, `flags` 0.

The first refund has given back all that was posted earlier, so the second one is new. Together they are `12,000 + 18,000 = 30,000`, exactly what was posted, and neither is marked.

## RF20: the whole order and 1,000 more

Run: `R = 9`.

| Record at | Record | Outcome at intake |
|---|---|---|
| 1 Jan 09:30 | `AUTH_DECIDE`, then `AUTH_RECORD`: slot 9, 30,000 | approved, emitted |
| 1 Jan 12:20 | `CLEARING`, `part` 0, `more` 1: slot 9, 12,000 | dropped |
| 3 Jan 12:20 | `CLEARING`, `part` 1, `more` 0: slot 9, 18,000 | dropped |
| 10 Jan 10:20 | `REFUND`: slot 17, 31,000 for slot 9 | dropped |

| After the TICK | Refund slot | `state` | `marks` | `credited_cycle` | `credited_day` | `new_part` | `posted_balance` | `cycle_purchases` | `cycle_payments` | `past_due` | `cycle_late_fee` | `open_to_buy` |
|---|---|---|---|---|---|---|---|---|---|---|---|---|
| 10 Jan 11:00 | 17 | 1 | 1 | 1 | 21,193 | 18,000 | −1,000 | 18,000 | 0 | 0 | 0 | 1,001,000 |
| 25 Jan 00:00 | 17 | 1 | 1 | 1 | 21,193 | 18,000 | −1,000 | 18,000 | 0 | 0 | 0 | 1,001,000 |

`statement(0, 1)`, slot 6: `previous_balance` 12,000, `purchases` 18,000, `payments` 0, `late_fee` 0, `new_balance` −1,000, `minimum_due` 0, `flags` 0.

The new part cannot be more than the 18,000 of this cycle. The old part is `31,000 − 18,000 = 13,000`, of which 1,000 match no purchase.

## RF21: one cent of the statement is left

Run: `R = 9`.

| Record at | Record | Outcome at intake |
|---|---|---|
| 1 Jan 09:30 | `AUTH_DECIDE`, then `AUTH_RECORD`: slot 9, 30,000 | approved, emitted |
| 1 Jan 12:20 | `CLEARING`, `part` 0, `more` 1: slot 9, 12,000 | dropped |
| 3 Jan 12:20 | `CLEARING`, `part` 1, `more` 0: slot 9, 18,000 | dropped |
| 10 Jan 10:20 | `REFUND`: slot 17, 11,999 for slot 9 | dropped |

| After the TICK | Refund slot | `state` | `marks` | `credited_cycle` | `credited_day` | `new_part` | `posted_balance` | `cycle_purchases` | `cycle_payments` | `past_due` | `cycle_late_fee` | `open_to_buy` |
|---|---|---|---|---|---|---|---|---|---|---|---|---|
| 10 Jan 11:00 | 17 | 1 | 0 | 1 | 21,193 | 0 | 18,001 | 18,000 | 0 | 0 | 0 | 981,999 |
| 25 Jan 00:00 | 17 | 1 | 0 | 1 | 21,193 | 0 | 18,002 | 18,000 | 0 | 1 | 1 | 981,998 |

`statement(0, 1)`, slot 6: `previous_balance` 12,000, `purchases` 18,000, `payments` 0, `late_fee` 1, `new_balance` 18,002, `minimum_due` 2,500, `flags` 1.

Left are `12,000 − 11,999 = 1`, required 1, paid nothing: the account is past due and the fee is 1.

## RF22: two refunds share what was posted in the cycle

Run: `R = 9`.

| Record at | Record | Outcome at intake |
|---|---|---|
| 1 Jan 09:30 | purchase: slot 9, 60,000 | approved, emitted |
| 5 Jan 12:20 | purchase: slot 10, 60,000 | approved, emitted |
| 10 Jan 10:20 | `REFUND`: slot 17, 40,000 for slot 10 | dropped |
| 12 Jan 10:20 | `REFUND`: slot 18, 30,000 for slot 10 | dropped |

| After the TICK | Refund slot | `state` | `marks` | `credited_cycle` | `credited_day` | `new_part` | `posted_balance` | `cycle_purchases` | `cycle_payments` | `past_due` | `cycle_late_fee` | `open_to_buy` |
|---|---|---|---|---|---|---|---|---|---|---|---|---|
| 10 Jan 11:00 | 17 | 1 | 0 | 1 | 21,193 | 40,000 | 80,000 | 60,000 | 0 | 0 | 0 | 920,000 |
| 12 Jan 11:00 | 18 | 1 | 1 | 1 | 21,195 | 20,000 | 50,000 | 60,000 | 0 | 0 | 0 | 950,000 |
| 25 Jan 00:00 | 18 | 1 | 1 | 1 | 21,195 | 20,000 | 52,500 | 60,000 | 0 | 1 | 2,500 | 947,500 |

`statement(0, 1)`, slot 6: `previous_balance` 60,000, `purchases` 60,000, `payments` 0, `late_fee` 2,500, `new_balance` 52,500, `minimum_due` 3,025, `flags` 1.

After the first refund `60,000 − 40,000 = 20,000` of the purchase are still to be given back. The second refund is new up to that, and `30,000 − 20,000 = 10,000` of it are old: `OVER_REFUNDED`. Left are `60,000 − 10,000 = 50,000`, which is what the account owes.

## RF23: a purchase long paid for comes back

Run: `R = 9`.

| Record at | Record | Outcome at intake |
|---|---|---|
| 1 Jan 09:30 | purchase: slot 9, 30,000 | approved, emitted |
| 5 Jan 12:20 | purchase: slot 10, 40,000 | approved, emitted |
| 10 Jan 10:20 | `PAYMENT`: number 0, 30,000 | dropped |
| 5 Feb 10:20 | `REFUND`: slot 17, 30,000 for slot 9 | dropped |

| After the TICK | Refund slot | `state` | `marks` | `credited_cycle` | `credited_day` | `new_part` | `posted_balance` | `cycle_purchases` | `cycle_payments` | `past_due` | `cycle_late_fee` | `open_to_buy` |
|---|---|---|---|---|---|---|---|---|---|---|---|---|
| 5 Feb 11:00 | 17 | 1 | 0 | 2 | 21,219 | 0 | 10,000 | 0 | 0 | 0 | 0 | 990,000 |
| 25 Feb 00:00 | 17 | 1 | 0 | 2 | 21,219 | 0 | 12,500 | 0 | 0 | 1 | 2,500 | 987,500 |

`statement(0, 1)`, slot 6: `previous_balance` 30,000, `purchases` 40,000, `payments` 30,000, `late_fee` 0, `new_balance` 40,000, `minimum_due` 2,500, `flags` 0.

The refund is old although the statement of 1 February no longer holds the purchase: its money is there to pay for what the statement does hold. Left are `40,000 − 30,000 = 10,000`, more than the minimum, so 2,500 are required. `credited_cycle` is 2, which no statement of this run has.

## RF24: the same with a smaller statement

Run: `R = 9`.

| Record at | Record | Outcome at intake |
|---|---|---|
| 1 Jan 09:30 | purchase: slot 9, 30,000 | approved, emitted |
| 5 Jan 12:20 | purchase: slot 10, 30,000 | approved, emitted |
| 10 Jan 10:20 | `PAYMENT`: number 0, 30,000 | dropped |
| 4 Feb 12:20 | purchase: slot 11, 10,000 | approved, emitted |
| 5 Feb 10:20 | `REFUND`: slot 17, 30,000 for slot 9 | dropped |

| After the TICK | Refund slot | `state` | `marks` | `credited_cycle` | `credited_day` | `new_part` | `posted_balance` | `cycle_purchases` | `cycle_payments` | `past_due` | `cycle_late_fee` | `open_to_buy` |
|---|---|---|---|---|---|---|---|---|---|---|---|---|
| 5 Feb 11:00 | 17 | 1 | 0 | 2 | 21,219 | 0 | 10,000 | 10,000 | 0 | 0 | 0 | 990,000 |
| 25 Feb 00:00 | 17 | 1 | 0 | 2 | 21,219 | 0 | 10,000 | 10,000 | 0 | 0 | 0 | 990,000 |

`statement(0, 1)`, slot 6: `previous_balance` 30,000, `purchases` 30,000, `payments` 30,000, `late_fee` 0, `new_balance` 30,000, `minimum_due` 2,500, `flags` 0.

The refund covers the whole statement. What the account owes, 10,000, was bought on 4 February.

## RF25: a refund and an overtaken payment in one step

Run: `R = 9`.

| Record at | Record | Outcome at intake |
|---|---|---|
| 1 Jan 09:30 | purchase: slot 9, 60,000 | approved, emitted |
| 10 Jan 10:20 | `PAYMENT`: number 1, 1,000 | dropped |
| 20 Jan 10:10 | `PAYMENT`: number 0, 1,000 | dropped |
| 20 Jan 10:20 | `REFUND`: slot 17, 58,000 for slot 9 | dropped |

| After the TICK | Refund slot | `state` | `marks` | `credited_cycle` | `credited_day` | `new_part` | `posted_balance` | `cycle_purchases` | `cycle_payments` | `past_due` | `cycle_late_fee` | `open_to_buy` |
|---|---|---|---|---|---|---|---|---|---|---|---|---|
| 20 Jan 11:00 | 17 | 1 | 0 | 1 | 21,203 | 0 | 0 | 0 | 2,000 | 0 | 0 | 1,000,000 |
| 25 Jan 00:00 | 17 | 1 | 0 | 1 | 21,203 | 0 | 0 | 0 | 2,000 | 0 | 0 | 1,000,000 |

`statement(0, 1)`, slot 6: `previous_balance` 60,000, `purchases` 0, `payments` 2,000, `late_fee` 0, `new_balance` 0, `minimum_due` 0, `flags` 0.

Payment 0 comes after payment 1 and is taken, as in version 3. Left are `60,000 − 58,000 = 2,000`, and `1,000 + 1,000 = 2,000` are paid: the printed minimum is not reached, the required amount is.

## RF26: a late step credits, then tests

Run: `R = 9`. No TICK after 24 Jan 12:00 and before 26 Jan 06:00.

| Record at | Record | Outcome at intake |
|---|---|---|
| 1 Jan 09:30 | purchase: slot 9, 60,000 | approved, emitted |
| 26 Jan 05:20 | `REFUND`: slot 17, 60,000 for slot 9 | dropped |

| After the TICK | Refund slot | `state` | `marks` | `credited_cycle` | `credited_day` | `new_part` | `posted_balance` | `cycle_purchases` | `cycle_payments` | `past_due` | `cycle_late_fee` | `open_to_buy` |
|---|---|---|---|---|---|---|---|---|---|---|---|---|
| 26 Jan 06:00 | 17 | 1 | 0 | 1 | 21,209 | 0 | 0 | 0 | 0 | 0 | 0 | 1,000,000 |

`statement(0, 1)`, slot 6: `previous_balance` 60,000, `purchases` 0, `payments` 0, `late_fee` 0, `new_balance` 0, `minimum_due` 0, `flags` 0.

The step of 26 January closes 24 and 25 January. It credits the refund first, so the refund is in time, although its day lies after the due day. A payment in its place would be in time as well.

## RF27: a late step tests and cuts

Run: `R = 9`. No TICK after 24 Jan 12:00 and before 2 Feb 00:00.

| Record at | Record | Outcome at intake |
|---|---|---|
| 1 Jan 09:30 | purchase: slot 9, 60,000 | approved, emitted |
| 1 Feb 12:20 | `REFUND`: slot 17, 60,000 for slot 9 | dropped |

| After the TICK | Refund slot | `state` | `marks` | `credited_cycle` | `credited_day` | `new_part` | `posted_balance` | `cycle_purchases` | `cycle_payments` | `past_due` | `cycle_late_fee` | `open_to_buy` |
|---|---|---|---|---|---|---|---|---|---|---|---|---|
| 2 Feb 00:00 | 17 | 1 | 0 | 1 | 21,215 | 0 | 0 | 0 | 0 | 0 | 0 | 1,000,000 |

`statement(0, 1)`, slot 6: `previous_balance` 60,000, `purchases` 0, `payments` 0, `late_fee` 0, `new_balance` 0, `minimum_due` 0, `flags` 0.

One step credits the refund in cycle 1, tests 24 January, which finds nothing left, and closes cycle 1 on 1 February.

## RF28: the refund comes before its purchase

Run: `R = 9`.

| Record at | Record | Outcome at intake |
|---|---|---|
| 1 Jan 09:30 | purchase: slot 9, 60,000 | approved, emitted |
| 5 Jan 10:20 | `REFUND`: slot 17, 10,000 for slot 10 | dropped |
| 6 Jan 09:20 | purchase: slot 10, 10,000 | approved, emitted |

| After the TICK | Refund slot | `state` | `marks` | `credited_cycle` | `credited_day` | `new_part` | `posted_balance` | `cycle_purchases` | `cycle_payments` | `past_due` | `cycle_late_fee` | `open_to_buy` |
|---|---|---|---|---|---|---|---|---|---|---|---|---|
| 5 Jan 11:00 | 17 | 1 | 2 | 1 | 21,188 | 0 | 50,000 | 0 | 0 | 0 | 0 | 950,000 |
| 6 Jan 10:00 | 17 | 1 | 2 | 1 | 21,188 | 0 | 60,000 | 10,000 | 0 | 0 | 0 | 940,000 |
| 25 Jan 00:00 | 17 | 1 | 2 | 1 | 21,188 | 0 | 62,500 | 10,000 | 0 | 1 | 2,500 | 937,500 |

`statement(0, 1)`, slot 6: `previous_balance` 60,000, `purchases` 10,000, `payments` 0, `late_fee` 2,500, `new_balance` 62,500, `minimum_due` 3,125, `flags` 1.

When the refund is credited nothing is posted: `NOT_POSTED`, and old for good. The purchase then brings the balance back to `50,000 + 10,000 = 60,000`. Left are 50,000, and the whole minimum is required.

## RF29: the same with a small statement

Run: `R = 9`.

| Record at | Record | Outcome at intake |
|---|---|---|
| 1 Jan 09:30 | purchase: slot 9, 8,000 | approved, emitted |
| 5 Jan 10:20 | `REFUND`: slot 17, 8,000 for slot 10 | dropped |
| 6 Jan 09:20 | purchase: slot 10, 8,000 | approved, emitted |

| After the TICK | Refund slot | `state` | `marks` | `credited_cycle` | `credited_day` | `new_part` | `posted_balance` | `cycle_purchases` | `cycle_payments` | `past_due` | `cycle_late_fee` | `open_to_buy` |
|---|---|---|---|---|---|---|---|---|---|---|---|---|
| 6 Jan 10:00 | 17 | 1 | 2 | 1 | 21,188 | 0 | 8,000 | 8,000 | 0 | 0 | 0 | 992,000 |
| 25 Jan 00:00 | 17 | 1 | 2 | 1 | 21,188 | 0 | 8,000 | 8,000 | 0 | 0 | 0 | 992,000 |

`statement(0, 1)`, slot 6: `previous_balance` 8,000, `purchases` 8,000, `payments` 0, `late_fee` 0, `new_balance` 8,000, `minimum_due` 2,500, `flags` 0.

Left is 0, and no minimum is asked of an account that owes 8,000. Had the refund come one step after its purchase, 2,500 would be required, as in RF2.

## RF30: refunded before the cut, charged after it

Run: `R = 9`.

| Record at | Record | Outcome at intake |
|---|---|---|
| 1 Jan 09:30 | purchase: slot 9, 60,000 | approved, emitted |
| 1 Jan 15:20 | `REFUND`: slot 17, 10,000 for slot 10 | dropped |
| 2 Jan 10:20 | purchase: slot 10, 10,000 | approved, emitted |

| After the TICK | Refund slot | `state` | `marks` | `credited_cycle` | `credited_day` | `new_part` | `posted_balance` | `cycle_purchases` | `cycle_payments` | `past_due` | `cycle_late_fee` | `open_to_buy` |
|---|---|---|---|---|---|---|---|---|---|---|---|---|
| 1 Jan 16:00 | 17 | 1 | 2 | 0 | 21,184 | 0 | 50,000 | 60,000 | 0 | 0 | 0 | 950,000 |
| 25 Jan 00:00 | 17 | 1 | 2 | 0 | 21,184 | 0 | 62,500 | 10,000 | 0 | 1 | 2,500 | 937,500 |

`statement(0, 0)`, slot 5: `previous_balance` 0, `purchases` 60,000, `payments` 0, `late_fee` 0, `new_balance` 50,000, `minimum_due` 2,500, `flags` 0.

`statement(0, 1)`, slot 6: `previous_balance` 50,000, `purchases` 10,000, `payments` 0, `late_fee` 2,500, `new_balance` 62,500, `minimum_due` 3,125, `flags` 1.

The refund stands on the first statement, `60,000 − 10,000 = 50,000`, and its purchase on the second.

## RF31: an expired approval, refunded, then cleared

Run: `R = 9`.

| Record at | Record | Outcome at intake |
|---|---|---|
| 1 Jan 09:30 | purchase: slot 9, 60,000 | approved, emitted |
| 2 Jan 09:30 | `AUTH_DECIDE`, then `AUTH_RECORD`: slot 10, 20,000 | approved, emitted |
| 10 Jan 10:20 | `REFUND`: slot 17, 20,000 for slot 10 | dropped |
| 12 Jan 10:20 | `CLEARING`, `part` 0, `more` 0: slot 10, 20,000 | dropped |

| After the TICK | Refund slot | `state` | `marks` | `credited_cycle` | `credited_day` | `new_part` | `posted_balance` | `cycle_purchases` | `cycle_payments` | `past_due` | `cycle_late_fee` | `open_to_buy` |
|---|---|---|---|---|---|---|---|---|---|---|---|---|
| 10 Jan 11:00 | 17 | 1 | 2 | 1 | 21,193 | 0 | 40,000 | 0 | 0 | 0 | 0 | 960,000 |
| 12 Jan 11:00 | 17 | 1 | 2 | 1 | 21,193 | 0 | 60,000 | 20,000 | 0 | 0 | 0 | 940,000 |
| 25 Jan 00:00 | 17 | 1 | 2 | 1 | 21,193 | 0 | 62,500 | 20,000 | 0 | 1 | 2,500 | 937,500 |

After the TICK of 10 Jan 00:00, slot 10 has `state` 4, `hold` 0.

After the TICK of 12 Jan 11:00, slot 10 has `state` 4, `flags` 4, `posted` 20,000, `last_cycle` 1, `last_cycle_posted` 20,000.

`statement(0, 1)`, slot 6: `previous_balance` 60,000, `purchases` 20,000, `payments` 0, `late_fee` 2,500, `new_balance` 62,500, `minimum_due` 3,125, `flags` 1.

The hold ends with its term on 10 January 00:00. The refund is credited in full all the same. The late clearing is posted in full and flagged `AFTER_END`, and the two cancel out. The refund has no effect on either.

## RF32: a refund where a reversal was meant

Run: `R = 9`.

| Record at | Record | Outcome at intake |
|---|---|---|
| 1 Jan 09:30 | purchase: slot 9, 60,000 | approved, emitted |
| 10 Jan 09:30 | `AUTH_DECIDE`, then `AUTH_RECORD`: slot 10, 20,000 | approved, emitted |
| 10 Jan 12:20 | `REFUND`: slot 17, 20,000 for slot 10 | dropped |

| After the TICK | Refund slot | `state` | `marks` | `credited_cycle` | `credited_day` | `new_part` | `posted_balance` | `cycle_purchases` | `cycle_payments` | `past_due` | `cycle_late_fee` | `open_to_buy` |
|---|---|---|---|---|---|---|---|---|---|---|---|---|
| 10 Jan 13:00 | 17 | 1 | 2 | 1 | 21,193 | 0 | 40,000 | 0 | 0 | 0 | 0 | 940,000 |
| 18 Jan 00:00 | 17 | 1 | 2 | 1 | 21,193 | 0 | 40,000 | 0 | 0 | 0 | 0 | 960,000 |
| 25 Jan 00:00 | 17 | 1 | 2 | 1 | 21,193 | 0 | 42,500 | 0 | 0 | 1 | 2,500 | 957,500 |

After the TICK of 10 Jan 13:00, slot 10 has `state` 1, `hold` 20,000, `posted` 0, `last_cycle_posted` 0.

`statement(0, 1)`, slot 6: `previous_balance` 60,000, `purchases` 0, `payments` 0, `late_fee` 2,500, `new_balance` 42,500, `minimum_due` 2,925, `flags` 1.

The refund ends no hold: the open-to-buy is `1,000,000 − 40,000 − 20,000 = 940,000` until the term ends it.

## RF33: a purchase partly reversed, then over-refunded

Run: `R = 9`.

| Record at | Record | Outcome at intake |
|---|---|---|
| 1 Jan 09:30 | purchase: slot 9, 60,000 | approved, emitted |
| 5 Jan 09:30 | `AUTH_DECIDE`, then `AUTH_RECORD`: slot 10, 30,000 | approved, emitted |
| 5 Jan 12:20 | `REVERSAL`: slot 10, 10,000 | dropped |
| 6 Jan 12:20 | `CLEARING`, `part` 0, `more` 0: slot 10, 20,000 | dropped |
| 10 Jan 10:20 | `REFUND`: slot 17, 25,000 for slot 10 | dropped |

| After the TICK | Refund slot | `state` | `marks` | `credited_cycle` | `credited_day` | `new_part` | `posted_balance` | `cycle_purchases` | `cycle_payments` | `past_due` | `cycle_late_fee` | `open_to_buy` |
|---|---|---|---|---|---|---|---|---|---|---|---|---|
| 10 Jan 11:00 | 17 | 1 | 1 | 1 | 21,193 | 20,000 | 55,000 | 20,000 | 0 | 0 | 0 | 945,000 |
| 25 Jan 00:00 | 17 | 1 | 1 | 1 | 21,193 | 20,000 | 57,500 | 20,000 | 0 | 1 | 2,500 | 942,500 |

`statement(0, 1)`, slot 6: `previous_balance` 60,000, `purchases` 20,000, `payments` 0, `late_fee` 2,500, `new_balance` 57,500, `minimum_due` 3,075, `flags` 1.

What counts is what was posted, 20,000, not what was approved. The old part is `25,000 − 20,000 = 5,000`, left are `60,000 − 5,000 = 55,000`.

## RF34: a purchase reversed in full, then refunded

Run: `R = 9`.

| Record at | Record | Outcome at intake |
|---|---|---|
| 1 Jan 09:30 | purchase: slot 9, 60,000 | approved, emitted |
| 5 Jan 09:30 | `AUTH_DECIDE`, then `AUTH_RECORD`: slot 10, 30,000 | approved, emitted |
| 5 Jan 12:20 | `REVERSAL`: slot 10, 30,000 | dropped |
| 10 Jan 10:20 | `REFUND`: slot 17, 30,000 for slot 10 | dropped |

| After the TICK | Refund slot | `state` | `marks` | `credited_cycle` | `credited_day` | `new_part` | `posted_balance` | `cycle_purchases` | `cycle_payments` | `past_due` | `cycle_late_fee` | `open_to_buy` |
|---|---|---|---|---|---|---|---|---|---|---|---|---|
| 10 Jan 11:00 | 17 | 1 | 2 | 1 | 21,193 | 0 | 30,000 | 0 | 0 | 0 | 0 | 970,000 |
| 25 Jan 00:00 | 17 | 1 | 2 | 1 | 21,193 | 0 | 32,500 | 0 | 0 | 1 | 2,500 | 967,500 |

After the TICK of 10 Jan 11:00, slot 10 has `state` 5, `posted` 0, `reversed_amount` 30,000.

`statement(0, 1)`, slot 6: `previous_balance` 60,000, `purchases` 0, `payments` 0, `late_fee` 2,500, `new_balance` 32,500, `minimum_due` 2,825, `flags` 1.

The merchant took the purchase back and pays for it as well. The money counts.

## RF35: a declined purchase, refunded

Run: `R = 9`.

| Record at | Record | Outcome at intake |
|---|---|---|
| 1 Jan 09:30 | purchase: slot 9, 60,000 | approved, emitted |
| 5 Jan 09:30 | `AUTH_DECIDE`, then `AUTH_RECORD`: slot 10, 2,000,000 | declined, code 2 |
| 10 Jan 10:20 | `REFUND`: slot 17, 5,000 for slot 10 | dropped |

| After the TICK | Refund slot | `state` | `marks` | `credited_cycle` | `credited_day` | `new_part` | `posted_balance` | `cycle_purchases` | `cycle_payments` | `past_due` | `cycle_late_fee` | `open_to_buy` |
|---|---|---|---|---|---|---|---|---|---|---|---|---|
| 10 Jan 11:00 | 17 | 1 | 2 | 1 | 21,193 | 0 | 55,000 | 0 | 0 | 0 | 0 | 945,000 |
| 25 Jan 00:00 | 17 | 1 | 2 | 1 | 21,193 | 0 | 57,500 | 0 | 0 | 1 | 2,500 | 942,500 |

After the TICK of 10 Jan 11:00, slot 10 has `state` 3, `posted` 0.

`statement(0, 1)`, slot 6: `previous_balance` 60,000, `purchases` 0, `payments` 0, `late_fee` 2,500, `new_balance` 57,500, `minimum_due` 3,075, `flags` 1.

As for any purchase that was never charged.

## RF36: 2,499 left and 2,499 paid

Run: `R = 9`.

| Record at | Record | Outcome at intake |
|---|---|---|
| 1 Jan 09:30 | purchase: slot 9, 60,000 | approved, emitted |
| 10 Jan 10:20 | `REFUND`: slot 17, 57,501 for slot 9 | dropped |
| 15 Jan 10:20 | `PAYMENT`: number 0, 2,499 | dropped |

| After the TICK | Refund slot | `state` | `marks` | `credited_cycle` | `credited_day` | `new_part` | `posted_balance` | `cycle_purchases` | `cycle_payments` | `past_due` | `cycle_late_fee` | `open_to_buy` |
|---|---|---|---|---|---|---|---|---|---|---|---|---|
| 25 Jan 00:00 | 17 | 1 | 0 | 1 | 21,193 | 0 | 0 | 0 | 2,499 | 0 | 0 | 1,000,000 |

`statement(0, 1)`, slot 6: `previous_balance` 60,000, `purchases` 0, `payments` 2,499, `late_fee` 0, `new_balance` 0, `minimum_due` 0, `flags` 0.

Left are `60,000 − 57,501 = 2,499`, one cent below the minimum, and they are paid.

## RF37: 2,500 left and 2,499 paid

Run: `R = 9`.

| Record at | Record | Outcome at intake |
|---|---|---|
| 1 Jan 09:30 | purchase: slot 9, 60,000 | approved, emitted |
| 10 Jan 10:20 | `REFUND`: slot 17, 57,500 for slot 9 | dropped |
| 15 Jan 10:20 | `PAYMENT`: number 0, 2,499 | dropped |

| After the TICK | Refund slot | `state` | `marks` | `credited_cycle` | `credited_day` | `new_part` | `posted_balance` | `cycle_purchases` | `cycle_payments` | `past_due` | `cycle_late_fee` | `open_to_buy` |
|---|---|---|---|---|---|---|---|---|---|---|---|---|
| 25 Jan 00:00 | 17 | 1 | 0 | 1 | 21,193 | 0 | 2,501 | 0 | 2,499 | 1 | 2,500 | 997,499 |

`statement(0, 1)`, slot 6: `previous_balance` 60,000, `purchases` 0, `payments` 2,499, `late_fee` 2,500, `new_balance` 2,501, `minimum_due` 2,501, `flags` 1.

What is left equals the minimum, `60,000 − 57,500 = 2,500`, and one cent of it is missing.

## RF38: 2,501 left and 2,500 paid

Run: `R = 9`.

| Record at | Record | Outcome at intake |
|---|---|---|
| 1 Jan 09:30 | purchase: slot 9, 60,000 | approved, emitted |
| 10 Jan 10:20 | `REFUND`: slot 17, 57,499 for slot 9 | dropped |
| 15 Jan 10:20 | `PAYMENT`: number 0, 2,500 | dropped |

| After the TICK | Refund slot | `state` | `marks` | `credited_cycle` | `credited_day` | `new_part` | `posted_balance` | `cycle_purchases` | `cycle_payments` | `past_due` | `cycle_late_fee` | `open_to_buy` |
|---|---|---|---|---|---|---|---|---|---|---|---|---|
| 25 Jan 00:00 | 17 | 1 | 0 | 1 | 21,193 | 0 | 1 | 0 | 2,500 | 0 | 0 | 999,999 |

`statement(0, 1)`, slot 6: `previous_balance` 60,000, `purchases` 0, `payments` 2,500, `late_fee` 0, `new_balance` 1, `minimum_due` 1, `flags` 0.

Left are `60,000 − 57,499 = 2,501`, and the minimum is enough.

## RF39: a fee is all that is left

Run: `R = 9`. `DAYS = 91`.

| Record at | Record | Outcome at intake |
|---|---|---|
| 1 Jan 09:30 | purchase: slot 11, 60,000 | approved, emitted |
| 10 Feb 10:20 | `REFUND`: slot 19, 60,000 for slot 11 | dropped |

| After the TICK | Refund slot | `state` | `marks` | `credited_cycle` | `credited_day` | `new_part` | `posted_balance` | `cycle_purchases` | `cycle_payments` | `past_due` | `cycle_late_fee` | `open_to_buy` |
|---|---|---|---|---|---|---|---|---|---|---|---|---|
| 25 Jan 00:00 | 19 | 0 | 0 | 0 | 0 | 0 | 62,500 | 0 | 0 | 1 | 2,500 | 937,500 |
| 10 Feb 11:00 | 19 | 1 | 0 | 2 | 21,224 | 0 | 2,500 | 0 | 0 | 0 | 0 | 997,500 |
| 25 Feb 00:00 | 19 | 1 | 0 | 2 | 21,224 | 0 | 5,000 | 0 | 0 | 1 | 2,500 | 995,000 |

`statement(0, 1)`, slot 6: `previous_balance` 60,000, `purchases` 0, `payments` 0, `late_fee` 2,500, `new_balance` 62,500, `minimum_due` 3,125, `flags` 1.

`statement(0, 2)`, slot 7: `previous_balance` 62,500, `purchases` 0, `payments` 0, `late_fee` 2,500, `new_balance` 5,000, `minimum_due` 2,550, `flags` 1.

The first statement goes unpaid and costs 2,500. In February the purchase comes back and the fee stays: left are `62,500 − 60,000 = 2,500`. They are owed, required and not paid, so a second fee follows, the lesser of 4,100 and 2,500.

## RF40: a credit used up to the last cent and one more

Run: `R = 9`.

| Record at | Record | Outcome at intake |
|---|---|---|
| 1 Jan 09:30 | purchase: slot 9, 60,000 | approved, emitted |
| 10 Jan 10:20 | `PAYMENT`: number 0, 60,000 | dropped |
| 15 Jan 10:20 | `REFUND`: slot 17, 60,000 for slot 9 | dropped |
| 28 Jan 12:20 | purchase: slot 10, 60,001 | approved, emitted |

| After the TICK | Refund slot | `state` | `marks` | `credited_cycle` | `credited_day` | `new_part` | `posted_balance` | `cycle_purchases` | `cycle_payments` | `past_due` | `cycle_late_fee` | `open_to_buy` |
|---|---|---|---|---|---|---|---|---|---|---|---|---|
| 15 Jan 11:00 | 17 | 1 | 0 | 1 | 21,198 | 0 | −60,000 | 0 | 60,000 | 0 | 0 | 1,060,000 |
| 28 Jan 13:00 | 17 | 1 | 0 | 1 | 21,198 | 0 | 1 | 60,001 | 60,000 | 0 | 0 | 999,999 |

`statement(0, 1)`, slot 6: `previous_balance` 60,000, `purchases` 60,001, `payments` 60,000, `late_fee` 0, `new_balance` 1, `minimum_due` 1, `flags` 0.

The new balance is `60,000 + 60,001 − 60,000 − 60,000 = 1`, and so is the minimum.

## RF41: a refund number used again

Run: `R = 9`.

| Record at | Record | Outcome at intake |
|---|---|---|
| 1 Jan 09:30 | purchase: slot 9, 60,000 | approved, emitted |
| 10 Jan 10:20 | `REFUND`: slot 17, 5,000 for slot 9 | dropped |
| 10 Jan 10:40 | `REFUND`: slot 17, 7,000 for no purchase | dropped |
| 12 Jan 10:20 | `REFUND`: slot 17, 7,000 for slot 9 | dropped |
| 15 Jan 10:20 | `PAYMENT`: number 0, 2,500 | dropped |
| 5 Feb 10:20 | `REFUND`: slot 17, 5,000 for slot 9 | dropped |

| After the TICK | Refund slot | `state` | `marks` | `credited_cycle` | `credited_day` | `new_part` | `posted_balance` | `cycle_purchases` | `cycle_payments` | `past_due` | `cycle_late_fee` | `open_to_buy` |
|---|---|---|---|---|---|---|---|---|---|---|---|---|
| 10 Jan 11:00 | 17 | 1 | 0 | 1 | 21,193 | 0 | 55,000 | 0 | 0 | 0 | 0 | 945,000 |
| 12 Jan 11:00 | 17 | 1 | 0 | 1 | 21,193 | 0 | 55,000 | 0 | 0 | 0 | 0 | 945,000 |
| 5 Feb 11:00 | 17 | 1 | 0 | 1 | 21,193 | 0 | 52,500 | 0 | 0 | 0 | 0 | 947,500 |

After the TICK of 5 Feb 11:00, slot 17 has `legs` 1, `approval_slot` 9, `refund_amount` 5,000, `refund_s` 901,200, `merchant` 77.

`statement(0, 1)`, slot 6: `previous_balance` 60,000, `purchases` 0, `payments` 2,500, `late_fee` 0, `new_balance` 52,500, `minimum_due` 2,500, `flags` 0.

The first record with a number counts, in the same window, in a later one and in a later cycle, whatever the others say. Its second is `10 × 86,400 + 37,200 = 901,200`.

## RF42: two equal refunds with two numbers

Run: `R = 9`.

| Record at | Record | Outcome at intake |
|---|---|---|
| 1 Jan 09:30 | purchase: slot 9, 60,000 | approved, emitted |
| 10 Jan 10:20 | `REFUND`: slot 17, 5,000 for slot 9 | dropped |
| 10 Jan 10:20 | `REFUND`: slot 18, 5,000 for slot 9 | dropped |
| 15 Jan 10:20 | `PAYMENT`: number 0, 2,500 | dropped |

| After the TICK | Refund slot | `state` | `marks` | `credited_cycle` | `credited_day` | `new_part` | `posted_balance` | `cycle_purchases` | `cycle_payments` | `past_due` | `cycle_late_fee` | `open_to_buy` |
|---|---|---|---|---|---|---|---|---|---|---|---|---|
| 10 Jan 11:00 | 17 | 1 | 0 | 1 | 21,193 | 0 | 50,000 | 0 | 0 | 0 | 0 | 950,000 |
| 10 Jan 11:00 | 18 | 1 | 0 | 1 | 21,193 | 0 | 50,000 | 0 | 0 | 0 | 0 | 950,000 |

`statement(0, 1)`, slot 6: `previous_balance` 60,000, `purchases` 0, `payments` 2,500, `late_fee` 0, `new_balance` 47,500, `minimum_due` 2,500, `flags` 0.

Two refunds, both credited: `60,000 − 5,000 − 5,000 = 50,000`. A merchant that sends one refund under two numbers gives the money back twice.

## RF43: an account that is not open

Run: `R = 9`.

| Record at | Record | Outcome at intake |
|---|---|---|
| 10 Jan 10:20 | `REFUND`: slot 21, 10,000 for no purchase, account 1 | dropped |
| 12 Jan 10:20 | `REFUND`: slot 22, 1,000 for slot 13, account 1 | dropped |

After the TICK of 10 Jan 11:00, slot 21 has `state` 1, `marks` 0, `credited_cycle` 0, `credited_day` 21,193, `new_part` 0.

After the TICK of 10 Jan 11:00, slot 4 has `posted_balance` −10,000, `cycle_payments` 0, `cycle_purchases` 0.

After the TICK of 10 Jan 11:00, slot 2 has `status` 0, `open_to_buy` 10,000.

After the TICK of 12 Jan 11:00, slot 22 has `state` 1, `marks` 2, `credited_cycle` 0, `credited_day` 21,195, `new_part` 0.

After the TICK of 12 Jan 11:00, slot 4 has `posted_balance` −11,000.

After the TICK of 2 Feb 00:00, slot 4 has `posted_balance` −11,000, `cycles_closed` 0.

Account 1 has the slots AUTH 2, LEDGER 4, APPROVAL 13 to 16 and REFUND 21 to 24. A refund is credited to it as a payment would be. It has no cycle day, so no statement shows either.

## RF44: a purchase posted in three cycles

Run: `R = 9`. `DAYS = 91`, `HOLD_DAYS = 60`.

| Record at | Record | Outcome at intake |
|---|---|---|
| 1 Jan 09:30 | `AUTH_DECIDE`, then `AUTH_RECORD`: slot 11, 30,000 | approved, emitted |
| 1 Jan 12:20 | `CLEARING`, `part` 0, `more` 1: slot 11, 10,000 | dropped |
| 5 Jan 12:20 | `CLEARING`, `part` 1, `more` 1: slot 11, 10,000 | dropped |
| 10 Jan 10:20 | `REFUND`: slot 19, 10,000 for slot 11 | dropped |
| 5 Feb 12:20 | `CLEARING`, `part` 2, `more` 0: slot 11, 10,000 | dropped |
| 10 Feb 10:20 | `REFUND`: slot 20, 15,000 for slot 11 | dropped |

| After the TICK | Refund slot | `state` | `marks` | `credited_cycle` | `credited_day` | `new_part` | `posted_balance` | `cycle_purchases` | `cycle_payments` | `past_due` | `cycle_late_fee` | `open_to_buy` |
|---|---|---|---|---|---|---|---|---|---|---|---|---|
| 10 Jan 11:00 | 19 | 1 | 0 | 1 | 21,193 | 0 | 10,000 | 10,000 | 0 | 0 | 0 | 980,000 |
| 25 Jan 00:00 | 19 | 1 | 0 | 1 | 21,193 | 0 | 10,000 | 10,000 | 0 | 0 | 0 | 980,000 |
| 10 Feb 11:00 | 20 | 1 | 0 | 2 | 21,224 | 5,000 | 5,000 | 10,000 | 0 | 0 | 0 | 995,000 |
| 25 Feb 00:00 | 20 | 1 | 0 | 2 | 21,224 | 5,000 | 5,000 | 10,000 | 0 | 0 | 0 | 995,000 |

After the TICK of 5 Feb 13:00, slot 11 has `posted` 30,000, `last_cycle` 2, `last_cycle_posted` 10,000.

`statement(0, 1)`, slot 6: `previous_balance` 10,000, `purchases` 10,000, `payments` 0, `late_fee` 0, `new_balance` 10,000, `minimum_due` 2,500, `flags` 0.

`statement(0, 2)`, slot 7: `previous_balance` 10,000, `purchases` 10,000, `payments` 0, `late_fee` 0, `new_balance` 5,000, `minimum_due` 2,500, `flags` 0.

In cycle 1 the refund gives back the 10,000 of cycle 0. In cycle 2 there were `30,000 − 10,000 = 20,000` posted earlier, of which 10,000 are given back already: 10,000 of the second refund are old and `15,000 − 10,000 = 5,000` new. Nothing is left of either statement.

## RF45: bought and returned without a link, again and again

Run: `R = 9`. `DAYS = 91`.

| Record at | Record | Outcome at intake |
|---|---|---|
| 1 Jan 09:30 | purchase: slot 11, 60,000 | approved, emitted |
| 5 Jan 12:20 | purchase: slot 12, 60,000 | approved, emitted |
| 10 Jan 10:20 | `REFUND`: slot 19, 60,000 for no purchase | dropped |
| 5 Feb 12:20 | purchase: slot 13, 60,000 | approved, emitted |
| 10 Feb 10:20 | `REFUND`: slot 20, 60,000 for no purchase | dropped |

| After the TICK | Refund slot | `state` | `marks` | `credited_cycle` | `credited_day` | `new_part` | `posted_balance` | `cycle_purchases` | `cycle_payments` | `past_due` | `cycle_late_fee` | `open_to_buy` |
|---|---|---|---|---|---|---|---|---|---|---|---|---|
| 25 Jan 00:00 | 19 | 1 | 0 | 1 | 21,193 | 0 | 60,000 | 60,000 | 0 | 0 | 0 | 940,000 |
| 25 Feb 00:00 | 20 | 1 | 0 | 2 | 21,224 | 0 | 60,000 | 60,000 | 0 | 0 | 0 | 940,000 |

`statement(0, 1)`, slot 6: `previous_balance` 60,000, `purchases` 60,000, `payments` 0, `late_fee` 0, `new_balance` 60,000, `minimum_due` 2,500, `flags` 0.

`statement(0, 2)`, slot 7: `previous_balance` 60,000, `purchases` 60,000, `payments` 0, `late_fee` 0, `new_balance` 60,000, `minimum_due` 2,500, `flags` 0.

RF8 twice. As long as merchants leave out the link, 60,000 can be owed without a payment and without a fee. The debt never shrinks by it and every statement shows it.

## RF46: a refund between two parts

Run: `R = 9`.

| Record at | Record | Outcome at intake |
|---|---|---|
| 5 Jan 09:30 | `AUTH_DECIDE`, then `AUTH_RECORD`: slot 9, 30,000 | approved, emitted |
| 5 Jan 12:20 | `CLEARING`, `part` 0, `more` 1: slot 9, 12,000 | dropped |
| 6 Jan 10:20 | `REFUND`: slot 17, 20,000 for slot 9 | dropped |
| 7 Jan 12:20 | `CLEARING`, `part` 1, `more` 0: slot 9, 18,000 | dropped |

| After the TICK | Refund slot | `state` | `marks` | `credited_cycle` | `credited_day` | `new_part` | `posted_balance` | `cycle_purchases` | `cycle_payments` | `past_due` | `cycle_late_fee` | `open_to_buy` |
|---|---|---|---|---|---|---|---|---|---|---|---|---|
| 6 Jan 11:00 | 17 | 1 | 1 | 1 | 21,189 | 12,000 | −8,000 | 12,000 | 0 | 0 | 0 | 990,000 |
| 7 Jan 13:00 | 17 | 1 | 1 | 1 | 21,189 | 12,000 | 10,000 | 30,000 | 0 | 0 | 0 | 990,000 |

After the TICK of 7 Jan 13:00, slot 9 has `posted` 30,000, `last_cycle` 1, `last_cycle_posted` 30,000.

`statement(0, 1)`, slot 6: `previous_balance` 0, `purchases` 30,000, `payments` 0, `late_fee` 0, `new_balance` 10,000, `minimum_due` 2,500, `flags` 0.

The marks and the split speak of the step that credits: 12,000 were posted by then. The part that follows makes the purchase larger than the refund, `30,000 − 20,000 = 10,000`, and changes neither.

## RF47: a refund that overtakes its clearing within a window

Run: `R = 9`.

| Record at | Record | Outcome at intake |
|---|---|---|
| 1 Jan 09:30 | purchase: slot 9, 60,000 | approved, emitted |
| 5 Jan 12:10 | `REFUND`: slot 17, 10,000 for slot 10 | dropped |
| 5 Jan 12:20 | purchase: slot 10, 10,000 | approved, emitted |

| After the TICK | Refund slot | `state` | `marks` | `credited_cycle` | `credited_day` | `new_part` | `posted_balance` | `cycle_purchases` | `cycle_payments` | `past_due` | `cycle_late_fee` | `open_to_buy` |
|---|---|---|---|---|---|---|---|---|---|---|---|---|
| 5 Jan 13:00 | 17 | 1 | 0 | 1 | 21,188 | 10,000 | 60,000 | 10,000 | 0 | 0 | 0 | 940,000 |
| 25 Jan 00:00 | 17 | 1 | 0 | 1 | 21,188 | 10,000 | 62,500 | 10,000 | 0 | 1 | 2,500 | 937,500 |

`statement(0, 1)`, slot 6: `previous_balance` 60,000, `purchases` 10,000, `payments` 0, `late_fee` 2,500, `new_balance` 62,500, `minimum_due` 3,125, `flags` 1.

The step settles approvals first and credits refunds afterwards, so the order within a window does not matter.

## RF48: the refund numbers decide the order in a step

Run: `R = 9`.

| Record at | Record | Outcome at intake |
|---|---|---|
| 1 Jan 09:30 | `AUTH_DECIDE`, then `AUTH_RECORD`: slot 9, 30,000 | approved, emitted |
| 1 Jan 12:20 | `CLEARING`, `part` 0, `more` 1: slot 9, 12,000 | dropped |
| 3 Jan 12:20 | `CLEARING`, `part` 1, `more` 0: slot 9, 18,000 | dropped |
| 10 Jan 10:20 | `REFUND`: slot 18, 12,000 for slot 9 | dropped |
| 10 Jan 10:30 | `REFUND`: slot 17, 18,000 for slot 9 | dropped |

| After the TICK | Refund slot | `state` | `marks` | `credited_cycle` | `credited_day` | `new_part` | `posted_balance` | `cycle_purchases` | `cycle_payments` | `past_due` | `cycle_late_fee` | `open_to_buy` |
|---|---|---|---|---|---|---|---|---|---|---|---|---|
| 10 Jan 11:00 | 17 | 1 | 0 | 1 | 21,193 | 6,000 | 0 | 18,000 | 0 | 0 | 0 | 1,000,000 |
| 10 Jan 11:00 | 18 | 1 | 0 | 1 | 21,193 | 12,000 | 0 | 18,000 | 0 | 0 | 0 | 1,000,000 |

`statement(0, 1)`, slot 6: `previous_balance` 12,000, `purchases` 18,000, `payments` 0, `late_fee` 0, `new_balance` 0, `minimum_due` 0, `flags` 0.

Slot 17 is credited first and takes the 12,000 posted earlier. What is new is `6,000 + 12,000 = 18,000`, as in RF19; only the share of each refund depends on the order.

## RF49: a refund gives no request back

Run: `R = 9`.

| Record at | Record | Outcome at intake |
|---|---|---|
| 1 Jan 09:30 | purchase: slot 9, 60,000 | approved, emitted |
| 4 Jan 09:20 | `LIMIT_SET`: 1 | dropped |
| 5 Jan 12:20 | purchase: slot 10, 10,000 | approved, emitted |
| 6 Jan 10:20 | `REFUND`: slot 17, 10,000 for slot 10 | dropped |
| 7 Jan 09:30 | `AUTH_DECIDE`, then `AUTH_RECORD`: slot 11, 5,000 | declined, code 5 |

| After the TICK | Refund slot | `state` | `marks` | `credited_cycle` | `credited_day` | `new_part` | `posted_balance` | `cycle_purchases` | `cycle_payments` | `past_due` | `cycle_late_fee` | `open_to_buy` |
|---|---|---|---|---|---|---|---|---|---|---|---|---|
| 6 Jan 11:00 | 17 | 1 | 0 | 1 | 21,189 | 10,000 | 60,000 | 10,000 | 0 | 0 | 0 | 940,000 |

After the TICK of 7 Jan 10:00, slot 1 has `request_limit` 1, `cycle_requests` 1.

After the TICK of 7 Jan 10:00, slot 11 has `state` 3, `response` 5.

`statement(0, 1)`, slot 6: `previous_balance` 60,000, `purchases` 10,000, `payments` 0, `late_fee` 2,500, `new_balance` 62,500, `minimum_due` 3,125, `flags` 1.

The limit counts requests. A refund is none, and the returned purchase stays counted.

## RF50: a refund that waits at a barrier, and a restart

Run: `R = 9`. The process ends after the CHECKPOINT of 10 Jan 10:40.

| Record at | Record | Outcome at intake |
|---|---|---|
| 1 Jan 09:30 | purchase: slot 9, 60,000 | approved, emitted |
| 10 Jan 10:20 | `REFUND`: slot 17, 58,000 for slot 9 | dropped |
| 10 Jan 10:40 | `CHECKPOINT` | a barrier |
| 10 Jan 10:50 | `REFUND`: slot 17, 58,000 for slot 9 | dropped |

| After the TICK | Refund slot | `state` | `marks` | `credited_cycle` | `credited_day` | `new_part` | `posted_balance` | `cycle_purchases` | `cycle_payments` | `past_due` | `cycle_late_fee` | `open_to_buy` |
|---|---|---|---|---|---|---|---|---|---|---|---|---|
| 10 Jan 10:00 | 17 | 0 | 0 | 0 | 0 | 0 | 60,000 | 0 | 0 | 0 | 0 | 940,000 |
| 10 Jan 11:00 | 17 | 1 | 0 | 1 | 21,193 | 0 | 2,000 | 0 | 0 | 0 | 0 | 998,000 |
| 25 Jan 00:00 | 17 | 1 | 0 | 1 | 21,193 | 0 | 4,000 | 0 | 0 | 1 | 2,000 | 996,000 |

`statement(0, 1)`, slot 6: `previous_balance` 60,000, `purchases` 0, `payments` 0, `late_fee` 2,000, `new_balance` 4,000, `minimum_due` 2,500, `flags` 1.

The image holds a refund that is received and not credited. The next life credits it at 11:00, once, although the record comes again.

## RF51: a restart between a posting and its refund

Run: `R = 9`. The process ends after the CHECKPOINT of 8 Jan 00:00.

| Record at | Record | Outcome at intake |
|---|---|---|
| 1 Jan 09:30 | purchase: slot 9, 60,000 | approved, emitted |
| 5 Jan 12:20 | purchase: slot 10, 60,000 | approved, emitted |
| 10 Jan 10:20 | `REFUND`: slot 17, 60,000 for slot 10 | dropped |

| After the TICK | Refund slot | `state` | `marks` | `credited_cycle` | `credited_day` | `new_part` | `posted_balance` | `cycle_purchases` | `cycle_payments` | `past_due` | `cycle_late_fee` | `open_to_buy` |
|---|---|---|---|---|---|---|---|---|---|---|---|---|
| 10 Jan 11:00 | 17 | 1 | 0 | 1 | 21,193 | 60,000 | 60,000 | 60,000 | 0 | 0 | 0 | 940,000 |
| 25 Jan 00:00 | 17 | 1 | 0 | 1 | 21,193 | 60,000 | 62,500 | 60,000 | 0 | 1 | 2,500 | 937,500 |

After the TICK of 8 Jan 00:00, slot 10 has `last_cycle` 1, `last_cycle_posted` 60,000.

`statement(0, 1)`, slot 6: `previous_balance` 60,000, `purchases` 60,000, `payments` 0, `late_fee` 2,500, `new_balance` 62,500, `minimum_due` 3,125, `flags` 1.

RF2 in two lives. The five bytes on the approval are all that tells the second one that the purchase is new. Without them the account would pass its due day.

## RF52: one cent more than the purchase, in three refunds

Run: `R = 9`.

| Record at | Record | Outcome at intake |
|---|---|---|
| 1 Jan 09:30 | purchase: slot 9, 60,000 | approved, emitted |
| 10 Jan 10:20 | `REFUND`: slot 17, 30,000 for slot 9 | dropped |
| 12 Jan 10:20 | `REFUND`: slot 18, 30,000 for slot 9 | dropped |
| 14 Jan 10:20 | `REFUND`: slot 19, 1 for slot 9 | dropped |

| After the TICK | Refund slot | `state` | `marks` | `credited_cycle` | `credited_day` | `new_part` | `posted_balance` | `cycle_purchases` | `cycle_payments` | `past_due` | `cycle_late_fee` | `open_to_buy` |
|---|---|---|---|---|---|---|---|---|---|---|---|---|
| 10 Jan 11:00 | 17 | 1 | 0 | 1 | 21,193 | 0 | 30,000 | 0 | 0 | 0 | 0 | 970,000 |
| 12 Jan 11:00 | 18 | 1 | 0 | 1 | 21,195 | 0 | 0 | 0 | 0 | 0 | 0 | 1,000,000 |
| 14 Jan 11:00 | 19 | 1 | 1 | 1 | 21,197 | 0 | −1 | 0 | 0 | 0 | 0 | 1,000,001 |

`statement(0, 1)`, slot 6: `previous_balance` 60,000, `purchases` 0, `payments` 0, `late_fee` 0, `new_balance` −1, `minimum_due` 0, `flags` 0.

Two halves fit exactly and carry no mark. The third refund exceeds the purchase by one cent and is marked.

## RF53: a refund counts for one statement

Run: `R = 9`.

| Record at | Record | Outcome at intake |
|---|---|---|
| 1 Jan 09:30 | purchase: slot 9, 60,000 | approved, emitted |
| 10 Jan 10:20 | `REFUND`: slot 17, 58,000 for slot 9 | dropped |
| 15 Jan 10:20 | `PAYMENT`: number 0, 2,000 | dropped |
| 20 Jan 12:20 | purchase: slot 10, 30,000 | approved, emitted |

| After the TICK | Refund slot | `state` | `marks` | `credited_cycle` | `credited_day` | `new_part` | `posted_balance` | `cycle_purchases` | `cycle_payments` | `past_due` | `cycle_late_fee` | `open_to_buy` |
|---|---|---|---|---|---|---|---|---|---|---|---|---|
| 25 Jan 00:00 | 17 | 1 | 0 | 1 | 21,193 | 0 | 30,000 | 30,000 | 2,000 | 0 | 0 | 970,000 |
| 25 Feb 00:00 | 17 | 1 | 0 | 1 | 21,193 | 0 | 32,500 | 0 | 0 | 1 | 2,500 | 967,500 |

`statement(0, 1)`, slot 6: `previous_balance` 60,000, `purchases` 30,000, `payments` 2,000, `late_fee` 0, `new_balance` 30,000, `minimum_due` 2,500, `flags` 0.

In January 2,000 are left and paid. The new balance is `60,000 + 30,000 − 2,000 − 58,000 = 30,000`: the refund is in it. In February it takes nothing off again, so 2,500 are required, and nothing is paid.

## RF54: a refund that waits gives no credit

Run: `R = 9`.

| Record at | Record | Outcome at intake |
|---|---|---|
| 1 Jan 09:30 | purchase: slot 9, 60,000 | approved, emitted |
| 10 Jan 10:20 | `REFUND`: slot 17, 60,000 for slot 9 | dropped |
| 10 Jan 10:30 | `AUTH_DECIDE`, then `AUTH_RECORD`: slot 10, 960,000 | declined, code 2 |
| 10 Jan 11:20 | purchase: slot 11, 960,000 | approved, emitted |

| After the TICK | Refund slot | `state` | `marks` | `credited_cycle` | `credited_day` | `new_part` | `posted_balance` | `cycle_purchases` | `cycle_payments` | `past_due` | `cycle_late_fee` | `open_to_buy` |
|---|---|---|---|---|---|---|---|---|---|---|---|---|
| 10 Jan 11:00 | 17 | 1 | 0 | 1 | 21,193 | 0 | 0 | 0 | 0 | 0 | 0 | 1,000,000 |
| 10 Jan 12:00 | 17 | 1 | 0 | 1 | 21,193 | 0 | 960,000 | 960,000 | 0 | 0 | 0 | 40,000 |

After the TICK of 10 Jan 11:00, slot 10 has `state` 3, `posted` 0.

`statement(0, 1)`, slot 6: `previous_balance` 60,000, `purchases` 960,000, `payments` 0, `late_fee` 0, `new_balance` 960,000, `minimum_due` 9,600, `flags` 0.

At 10:30 the refund has arrived and is not settled, so `1,000,000 − 60,000 = 940,000` are open to buy and 960,000 is too much. An hour later the refund is credited, and the same purchase fits: `1,000,000 − 960,000 = 40,000`. The minimum is 1% of 960,000.

## RF55: a refund after a due day that was met

Run: `R = 9`.

| Record at | Record | Outcome at intake |
|---|---|---|
| 1 Jan 09:30 | purchase: slot 9, 60,000 | approved, emitted |
| 15 Jan 10:20 | `PAYMENT`: number 0, 2,500 | dropped |
| 26 Jan 10:20 | `REFUND`: slot 17, 10,000 for slot 9 | dropped |

| After the TICK | Refund slot | `state` | `marks` | `credited_cycle` | `credited_day` | `new_part` | `posted_balance` | `cycle_purchases` | `cycle_payments` | `past_due` | `cycle_late_fee` | `open_to_buy` |
|---|---|---|---|---|---|---|---|---|---|---|---|---|
| 25 Jan 00:00 | 17 | 0 | 0 | 0 | 0 | 0 | 57,500 | 0 | 2,500 | 0 | 0 | 942,500 |
| 26 Jan 11:00 | 17 | 1 | 4 | 1 | 21,209 | 0 | 47,500 | 0 | 2,500 | 0 | 0 | 952,500 |

`statement(0, 1)`, slot 6: `previous_balance` 60,000, `purchases` 0, `payments` 2,500, `late_fee` 0, `new_balance` 47,500, `minimum_due` 2,500, `flags` 0.

`AFTER_TEST` says that the refund came after the due test and counted for nothing in it. It says nothing about the outcome of the test, which the account had passed.

## RF56: two days between a refund and its credit

Run: `R = 9`. No TICK after 10 Jan 12:00 and before 12 Jan 06:00.

| Record at | Record | Outcome at intake |
|---|---|---|
| 1 Jan 09:30 | purchase: slot 9, 60,000 | approved, emitted |
| 10 Jan 12:20 | `REFUND`: slot 17, 5,000 for slot 9 | dropped |
| 15 Jan 10:20 | `PAYMENT`: number 0, 2,500 | dropped |

| After the TICK | Refund slot | `state` | `marks` | `credited_cycle` | `credited_day` | `new_part` | `posted_balance` | `cycle_purchases` | `cycle_payments` | `past_due` | `cycle_late_fee` | `open_to_buy` |
|---|---|---|---|---|---|---|---|---|---|---|---|---|
| 12 Jan 06:00 | 17 | 1 | 0 | 1 | 21,195 | 0 | 55,000 | 0 | 0 | 0 | 0 | 945,000 |

After the TICK of 12 Jan 06:00, slot 17 has `refund_s` 908,400.

`statement(0, 1)`, slot 6: `previous_balance` 60,000, `purchases` 0, `payments` 2,500, `late_fee` 0, `new_balance` 52,500, `minimum_due` 2,500, `flags` 0.

The slot has both times. `refund_s` is that of the message, `10 × 86,400 + 44,400 = 908,400`, on 10 January. `credited_day` is the day whose settlement step credited it, 12 January.

## RF57: an unnamed refund uses up no purchase

Run: `R = 9`.

| Record at | Record | Outcome at intake |
|---|---|---|
| 1 Jan 09:30 | purchase: slot 10, 14,000 | approved, emitted |
| 1 Jan 09:30 | `AUTH_DECIDE`, then `AUTH_RECORD`: slot 9, 30,000 | approved, emitted |
| 1 Jan 12:20 | `CLEARING`, `part` 0, `more` 1: slot 9, 12,000 | dropped |
| 3 Jan 12:20 | `CLEARING`, `part` 1, `more` 0: slot 9, 18,000 | dropped |
| 8 Jan 10:20 | `REFUND`: slot 17, 12,000 for no purchase | dropped |
| 10 Jan 10:20 | `REFUND`: slot 18, 20,000 for slot 9 | dropped |

| After the TICK | Refund slot | `state` | `marks` | `credited_cycle` | `credited_day` | `new_part` | `posted_balance` | `cycle_purchases` | `cycle_payments` | `past_due` | `cycle_late_fee` | `open_to_buy` |
|---|---|---|---|---|---|---|---|---|---|---|---|---|
| 8 Jan 11:00 | 17 | 1 | 0 | 1 | 21,191 | 0 | 32,000 | 18,000 | 0 | 0 | 0 | 968,000 |
| 10 Jan 11:00 | 18 | 1 | 0 | 1 | 21,193 | 8,000 | 12,000 | 18,000 | 0 | 0 | 0 | 988,000 |
| 25 Jan 00:00 | 18 | 1 | 0 | 1 | 21,193 | 8,000 | 14,000 | 18,000 | 0 | 1 | 2,000 | 986,000 |

`statement(0, 0)`, slot 5: `previous_balance` 0, `purchases` 26,000, `payments` 0, `late_fee` 0, `new_balance` 26,000, `minimum_due` 2,500, `flags` 0.

`statement(0, 1)`, slot 6: `previous_balance` 26,000, `purchases` 18,000, `payments` 0, `late_fee` 2,000, `new_balance` 14,000, `minimum_due` 2,500, `flags` 1.

The unnamed refund lowers the statement and no purchase. So the second refund finds all 12,000 of slot 9 that were posted before the cut, and `20,000 − 12,000 = 8,000` are new. All its refunds are 20,000 of 30,000 posted: no mark. Left of the statement are `26,000 − 12,000 − 12,000 = 2,000`, all of it required. If the unnamed refund counted among those of slot 9, the new part would be 18,000, left would be 12,000, and the fee 2,500.

## RF58: a refund on the day before the range

Run: `R = 9`.

| Record at | Record | Outcome at intake |
|---|---|---|
| 1 Jan 09:30 | purchase: slot 9, 60,000 | approved, emitted |
| 31 Dec 00:00 | `REFUND`: slot 17, 5,000 for no purchase | dropped |

| After the TICK | Refund slot | `state` | `marks` | `credited_cycle` | `credited_day` | `new_part` | `posted_balance` | `cycle_purchases` | `cycle_payments` | `past_due` | `cycle_late_fee` | `open_to_buy` |
|---|---|---|---|---|---|---|---|---|---|---|---|---|
| 1 Jan 00:00 | 17 | 1 | 0 | 0 | 21,183 | 0 | −5,000 | 0 | 0 | 0 | 0 | 1,005,000 |
| 1 Jan 10:00 | 17 | 1 | 0 | 0 | 21,183 | 0 | 55,000 | 60,000 | 0 | 0 | 0 | 945,000 |

After the TICK of 1 Jan 00:00, slot 17 has `refund_s` 0.

`statement(0, 0)`, slot 5: `previous_balance` 0, `purchases` 60,000, `payments` 0, `late_fee` 0, `new_balance` 55,000, `minimum_due` 2,500, `flags` 0.

Records are taken from `OPEN_NS` on, one day before the range, and this one is stamped at that very moment. The step of the TICK at `START_NS` credits it. Its window ends in the day before the range, day 21,183. It stands on the first statement: `60,000 − 5,000 = 55,000`.

## RF59: the greatest amount, with an issuer that is not the account's

Run: `R = 9`.

| Record at | Record | Outcome at intake |
|---|---|---|
| 1 Jan 09:30 | purchase: slot 9, 60,000 | approved, emitted |
| 10 Jan 10:20 | `REFUND`: slot 17, 99,999,999 for no purchase, `issuer` 3 | dropped |

| After the TICK | Refund slot | `state` | `marks` | `credited_cycle` | `credited_day` | `new_part` | `posted_balance` | `cycle_purchases` | `cycle_payments` | `past_due` | `cycle_late_fee` | `open_to_buy` |
|---|---|---|---|---|---|---|---|---|---|---|---|---|
| 10 Jan 11:00 | 17 | 1 | 0 | 1 | 21,193 | 0 | −99,939,999 | 0 | 0 | 0 | 0 | 100,939,999 |

`statement(0, 1)`, slot 6: `previous_balance` 60,000, `purchases` 0, `payments` 0, `late_fee` 0, `new_balance` −99,939,999, `minimum_due` 0, `flags` 0.

One cent more is rejected (RX1). The payload names issuer 3 and the account belongs to issuer 1. No check reads the field. The balance is `60,000 − 99,999,999 = −99,939,999`.

## RF60: a refund number that is left out

Run: `R = 9`.

| Record at | Record | Outcome at intake |
|---|---|---|
| 1 Jan 09:30 | purchase: slot 9, 60,000 | approved, emitted |
| 10 Jan 10:20 | `REFUND`: slot 17, 10,000 for slot 9 | dropped |
| 10 Jan 10:20 | `REFUND`: slot 20, 20,000 for slot 9 | dropped |

| After the TICK | Refund slot | `state` | `marks` | `credited_cycle` | `credited_day` | `new_part` | `posted_balance` | `cycle_purchases` | `cycle_payments` | `past_due` | `cycle_late_fee` | `open_to_buy` |
|---|---|---|---|---|---|---|---|---|---|---|---|---|
| 10 Jan 11:00 | 17 | 1 | 0 | 1 | 21,193 | 0 | 30,000 | 0 | 0 | 0 | 0 | 970,000 |
| 10 Jan 11:00 | 20 | 1 | 0 | 1 | 21,193 | 0 | 30,000 | 0 | 0 | 0 | 0 | 970,000 |

After the TICK of 10 Jan 11:00, slot 18 has `legs` 0, `state` 0.

`statement(0, 1)`, slot 6: `previous_balance` 60,000, `purchases` 0, `payments` 0, `late_fee` 2,500, `new_balance` 32,500, `minimum_due` 2,825, `flags` 1.

The numbers 1 and 2 are never used. The step credits number 3 all the same: `60,000 − 10,000 − 20,000 = 30,000`. A stream may leave a number out, though none of the generator does.

## RF61: more than the purchase, over a cut

Run: `R = 9`.

| Record at | Record | Outcome at intake |
|---|---|---|
| 1 Jan 09:30 | purchase: slot 9, 60,000 | approved, emitted |
| 1 Jan 15:20 | `REFUND`: slot 17, 40,000 for slot 9 | dropped |
| 10 Jan 10:20 | `REFUND`: slot 18, 30,000 for slot 9 | dropped |

| After the TICK | Refund slot | `state` | `marks` | `credited_cycle` | `credited_day` | `new_part` | `posted_balance` | `cycle_purchases` | `cycle_payments` | `past_due` | `cycle_late_fee` | `open_to_buy` |
|---|---|---|---|---|---|---|---|---|---|---|---|---|
| 1 Jan 16:00 | 17 | 1 | 0 | 0 | 21,184 | 40,000 | 20,000 | 60,000 | 0 | 0 | 0 | 980,000 |
| 10 Jan 11:00 | 17 | 1 | 0 | 0 | 21,184 | 40,000 | −10,000 | 0 | 0 | 0 | 0 | 1,010,000 |
| 10 Jan 11:00 | 18 | 1 | 1 | 1 | 21,193 | 0 | −10,000 | 0 | 0 | 0 | 0 | 1,010,000 |

`statement(0, 0)`, slot 5: `previous_balance` 0, `purchases` 60,000, `payments` 0, `late_fee` 0, `new_balance` 20,000, `minimum_due` 2,500, `flags` 0.

`statement(0, 1)`, slot 6: `previous_balance` 20,000, `purchases` 0, `payments` 0, `late_fee` 0, `new_balance` −10,000, `minimum_due` 0, `flags` 0.

The second refund makes them `40,000 + 30,000 = 70,000` for a purchase of 60,000. It is marked `OVER_REFUNDED`, because the refunds of every cycle count. The first one is not: at its step the sum was right, and a credited slot does not change.

## RX1: records that version 9 rejects

Run: `R = 9`.

| Record at | Record | Outcome at intake |
|---|---|---|
| 1 Jan 09:30 | purchase: slot 9, 60,000 | approved, emitted |
| 10 Jan 10:20 | `REFUND`: slot 17, 60,000 for slot 9, payload byte 16 set to 1 | dead letter, reason 11 |
| 10 Jan 10:20 | `REFUND`: slot 17, 60,000 for slot 9, payload byte 63 set to 1 | dead letter, reason 11 |
| 10 Jan 10:20 | `REFUND`: slot 17, 0 for slot 9 | dead letter, reason 11 |
| 10 Jan 10:20 | `REFUND`: slot 17, 100,000,000 for slot 9 | dead letter, reason 11 |
| 10 Jan 10:20 | `REFUND`: slot 17, 60,000 for slot 13 | dead letter, reason 11 |
| 10 Jan 10:20 | `REFUND`: slot 17, 60,000 for slot 5 | dead letter, reason 11 |
| 10 Jan 10:20 | `REFUND`: slot 17, 60,000 for slot 18 | dead letter, reason 11 |
| 10 Jan 10:20 | `REFUND`: slot 12, 60,000 for slot 9 | dead letter, reason 11 |
| 10 Jan 10:20 | `REFUND`: slot 1, 60,000 for slot 9 | dead letter, reason 11 |
| 10 Jan 10:20 | `REFUND`: slot 17, 60,000 for slot 13, account 1 | dead letter, reason 11 |
| 10 Jan 10:20 | `REFUND`: slot 17, 60,000 for slot 9, `category_code` 10 | dead letter, reason 11 |
| 10 Jan 10:20 | `REFUND`: slot 17, 60,000 for slot 9, `category_code` 12 | dead letter, reason 11 |
| 10 Jan 10:20 | `REFUND`: slot 17, 60,000 for slot 9, `secondary_value` 1 | dead letter, reason 11 |
| 10 Jan 10:20 | `REFUND`: slot 17, 60,000 for slot 9, `record_flags` 0 | dead letter, reason 11 |
| 30 Dec 23:59:59 | `REFUND`: slot 17, 60,000 for slot 9 | dead letter, reason 11 |
| 15 Jan 10:20 | `REFUND`: slot 17, 60,000 for slot 9 | dropped |
| 1 Mar 00:00 | `REFUND`: slot 18, 60,000 for slot 9 | dead letter, reason 11 |

| After the TICK | Refund slot | `state` | `marks` | `credited_cycle` | `credited_day` | `new_part` | `posted_balance` | `cycle_purchases` | `cycle_payments` | `past_due` | `cycle_late_fee` | `open_to_buy` |
|---|---|---|---|---|---|---|---|---|---|---|---|---|
| 10 Jan 11:00 | 17 | 0 | 0 | 0 | 0 | 0 | 60,000 | 0 | 0 | 0 | 0 | 940,000 |
| 15 Jan 11:00 | 17 | 1 | 0 | 1 | 21,198 | 0 | 0 | 0 | 0 | 0 | 0 | 1,000,000 |

`statement(0, 1)`, slot 6: `previous_balance` 60,000, `purchases` 0, `payments` 0, `late_fee` 0, `new_balance` 0, `minimum_due` 0, `flags` 0.

Slot 13 is an approval of account 1, slot 5 a statement, slot 18 a refund. With `record_flags` 0 a record does not say that it carries a CRC. The record of 30 December is stamped one second before `OPEN_NS`, that of 1 March at `END_NS`, the first moment outside; RF58 has the earliest that is taken. A rejected record takes no number: the good one of 15 January is credited. The payload's merchant, category and issuer are read by no check.

## RX2: more refunds than places

Run: `R = 9`.

| Record at | Record | Outcome at intake |
|---|---|---|
| 1 Jan 09:30 | purchase: slot 9, 60,000 | approved, emitted |
| 10 Jan 10:20 | `REFUND`: slot 17, 10,000 for slot 9 | dropped |
| 10 Jan 10:20 | `REFUND`: slot 18, 10,000 for slot 9 | dropped |
| 10 Jan 10:20 | `REFUND`: slot 19, 10,000 for slot 9 | dropped |
| 10 Jan 10:20 | `REFUND`: slot 20, 10,000 for slot 9 | dropped |
| 10 Jan 10:30 | `REFUND`: slot 21, 10,000 for slot 9 | dead letter, reason 11 |
| 10 Jan 10:40 | `REFUND`: slot 25, 10,000 for no purchase, account 1 | dead letter, reason 8 |

| After the TICK | Refund slot | `state` | `marks` | `credited_cycle` | `credited_day` | `new_part` | `posted_balance` | `cycle_purchases` | `cycle_payments` | `past_due` | `cycle_late_fee` | `open_to_buy` |
|---|---|---|---|---|---|---|---|---|---|---|---|---|
| 10 Jan 11:00 | 20 | 1 | 0 | 1 | 21,193 | 0 | 20,000 | 0 | 0 | 0 | 0 | 980,000 |
| 25 Jan 00:00 | 20 | 1 | 0 | 1 | 21,193 | 0 | 22,500 | 0 | 0 | 1 | 2,500 | 977,500 |

After the TICK of 10 Jan 11:00, slot 21 has `legs` 0, `state` 0.

`statement(0, 1)`, slot 6: `previous_balance` 60,000, `purchases` 0, `payments` 0, `late_fee` 2,500, `new_balance` 22,500, `minimum_due` 2,725, `flags` 1.

With `F = 4` the fifth refund of account 0 names slot 21, the first place of account 1, and is rejected. The fifth of account 1 names slot 25, which the table does not have. Neither is credited: `60,000 − 4 × 10,000 = 20,000`, not 10,000. A stream that a generator of this project wrote holds no such record.

## RX3: a version without refunds

Run: `R = 8`.

| Record at | Record | Outcome at intake |
|---|---|---|
| 1 Jan 09:30 | purchase: slot 9, 60,000 | approved, emitted |
| 10 Jan 10:20 | `REFUND`: slot 12, 60,000 for slot 9 | dead letter, reason 11 |
| 10 Jan 10:20 | `REFUND`: slot 17, 60,000 for slot 9 | dead letter, reason 8 |

After the TICK of 25 Jan 00:00, slot 3 has `posted_balance` 62,500, `past_due` 1, `cycle_late_fee` 2,500.

After the TICK of 25 Jan 00:00, slot 9 has `posted` 60,000, `last_cycle` 0, `last_cycle_posted` 0.

`statement(0, 1)`, slot 6: `previous_balance` 60,000, `purchases` 0, `payments` 0, `late_fee` 2,500, `new_balance` 62,500, `minimum_due` 3,125, `flags` 1.

Version 8 knows no kind 11, and its table ends with slot 16. The bytes that version 9 uses on an approval stay 0.

## RX4: run parameters

A run with `A = 2`, `DAYS = 60` and the other parameters of the examples is accepted or refused as follows.

| `R` | `N` | `F` | `A` | Outcome |
|---|---|---|---|---|
| 9 | 4 | 0 | 2 | accepted |
| 9 | 4 | 65,535 | 2 | accepted |
| 9 | 4 | 65,536 | 2 | refused |
| 9 | 2,047 | 4 | 2 | accepted |
| 9 | 2,048 | 4 | 2 | refused |
| 9 | 1 | 65,535 | 65,532 | accepted |
| 9 | 1 | 65,535 | 65,533 | refused |
| 8 | 4 | 65,536 | 2 | accepted |
| 7 | 4 | 65,536 | 2 | accepted |
| 6 | 4 | 4 | 2 | accepted |
| 25 | 4 | 4 | 2 | refused |

With two statements an account has `2 + 2 + 1 + 65,535 = 65,540` slots in the sixth and seventh row. `1 + 65,532 × 65,540 = 4,294,967,281` is below the bound `2^32 − 1 = 4,294,967,295`, and one account more goes beyond it. A version below 9 does not read `F`.

## RX5: an account without places

Run: `R = 9`, `F = 0`.

| Record at | Record | Outcome at intake |
|---|---|---|
| 1 Jan 09:30 | purchase: slot 9, 60,000 | approved, emitted |
| 10 Jan 10:20 | `REFUND`: slot 12, 60,000 for slot 9 | dead letter, reason 11 |
| 10 Jan 10:20 | `REFUND`: slot 17, 60,000 for slot 9 | dead letter, reason 8 |

After the TICK of 25 Jan 00:00, slot 3 has `posted_balance` 62,500, `past_due` 1, `cycle_late_fee` 2,500.

After the TICK of 25 Jan 00:00, slot 9 has `posted` 60,000, `last_cycle` 0, `last_cycle_posted` 60,000.

`statement(0, 1)`, slot 6: `previous_balance` 60,000, `purchases` 0, `payments` 0, `late_fee` 2,500, `new_balance` 62,500, `minimum_due` 3,125, `flags` 1.

The records and the dead letters of RX3. The one difference between the tables of the two runs is `last_cycle_posted`.

## RX6: a version that changes during the run

The table has more slots at version 9 than at any other, so no image of another version fits it. A program that is asked for another version than the manifest's refuses before it applies a record (`NC-GYM-CARD-RULES-SWITCH-037`), and no file of the run changes.

| `rules_version` in the manifest | Version to apply | Outcome |
|---|---|---|
| 9 | none given | runs with version 9 |
| 9 | 9 | runs with version 9 |
| 9 | 10 | refused |
| 9 | 8 | refused |
| 9 | 7 | refused |
| 9 | 4 | refused |
| 8 | 9 | refused |
| 7 | 9 | refused |
| 5 | 9 | refused |
