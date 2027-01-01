# rules — Worked Examples of Accounts Opened During the Year

Specs: `account-openings-specs.md`. Design: `account-openings-design.md`. F1 to F6 show the fault of the versions before and its end, C1 to C20 the first cycle, R1 to R13 records around an opening, P1 to P4 meetings with earlier versions, X1 to X3 bounds and a change of version. Every value follows from the requirement lines; no example adds a rule.

**The run of every example**, unless its line "Run" says otherwise:

- `A = 2`, `START_DAY = 21,184` (1 January 2028), `DAYS = 60` (to 29 February), `N = 4`, `I = 4`, `LATE_FEE_FIRST = 3,000`, `LATE_FEE_REPEAT = 4,100`, `HOLD_DAYS = 7`. "Run" always names `R`.
- One TICK at each full hour from `START_NS` to `END_NS`, with a CHECKPOINT after each one at 00:00. Where "Run" names a stretch without TICKs, its CHECKPOINTs are missing too. A record stands after every TICK stamped at or before the time "Record at" and before the next. Its own timestamp is that time, unless the record says "stamped".
- An account is open only where an `ACCOUNT_OPEN` says so.
- Everything that versions 8 to 17 add is left out: the rate is 0, the requests read the chip and carry the right value, and no number, refund, dispute, payout or offer occurs. The slots of these versions stand behind the ones named here.
- Every request goes to the issuer that holds the account, unless its row names another one. The legs of a purchase have the same time and amount, and its clearing is part 0 and final.

**Slots.** With `A = 2`: AUTH 1 and 2, LEDGER 3 and 4. Then come `C` statements for each account and `N` approvals for each. With 60 days `C = 2`: the statements of account 0 are the slots 5 and 6, those of account 1 the slots 7 and 8, and the approvals of account 0 the slots 9 to 12. With 91 days `C = 3`: statements 5 to 7 and 8 to 10, approvals of account 0 from 11 on. With 366 days `C = 12`: statements 5 to 16 and 17 to 28.

**How to read the tables.** Times are UTC, amounts cents. "Dropped" means accepted without output. The second table of an example shows the LEDGER slot after the named TICK, and in the last column `open_to_buy` of the account's AUTH slot. `opening_day` is 1 for 31 December 2027 and 2 for 1 January 2028. A day number is followed by its date. Bit 1 of `flags` (the value 2) is `NO_GRACE`: the statement before was not paid in full by its due day (`interest-design.md`). The accounts have the rate 0, so nothing is charged.

## F1: the fault, a statement for a day before the opening

Run: `R = 17`. No TICK after 9 Jan 23:00 and before 12 Jan 00:00.

| Record at | Record | Outcome at intake |
|---|---|---|
| 11 Jan 14:00 | `ACCOUNT_OPEN`: slot 1, limit 50,000, cycle day 10 | dropped |
| 11 Jan 14:20 | `AUTH_DECIDE`, `AUTH_RECORD`, `CLEARING`: slot 9, 10,000 | approved, emitted |

| After the TICK | Slot | `opening_day` | `cycles_closed` | `posted_balance` | `cycle_purchases` | `cycle_payments` | `past_due` | `cycle_late_fee` | `open_to_buy` |
|---|---|---|---|---|---|---|---|---|---|
| 12 Jan 00:00 | 3 | 0 | 1 | 10,000 | 0 | 0 | 0 | 0 | 40,000 |
| 6 Feb 00:00 | 3 | 0 | 1 | 12,500 | 0 | 0 | 1 | 2,500 | 37,500 |
| 11 Feb 00:00 | 3 | 0 | 2 | 12,500 | 0 | 0 | 0 | 0 | 37,500 |

`statement(0, 0)`, slot 5: `previous_balance` 0, `purchases` 10,000, `purchase_count` 1, `payments` 0, `late_fee` 0, `new_balance` 10,000, `closing_day` 21,193 (10 Jan), `cut_day` 21,195 (12 Jan), `due_day` 21,219 (5 Feb), `minimum_due` 2,500, `flags` 0.
`statement(0, 1)`, slot 6: `previous_balance` 10,000, `purchases` 0, `purchase_count` 0, `payments` 0, `late_fee` 2,500, `new_balance` 12,500, `closing_day` 21,224 (10 Feb), `cut_day` 21,225 (11 Feb), `due_day` 21,248 (5 Mar), `minimum_due` 2,625, `flags` 3.

The step of 12 January closes the 9th, the 10th and the 11th. The account is open when the step looks, so the 10th closes a cycle, one day before the account existed. Its statement contains a purchase of the 11th. The due day is the first 5th of a month that is at least `21,195 + 21 = 21,216`. Nobody pays, and the step of 6 February charges a late fee of 2,500: for a statement that should never have been cut. Versions 1 to 5 cut the same wrong statement. Version 1 asks for no minimum, and only from version 3 on does it cost a fee.

## F2: the same records under the stored day

Run: `R = 18`. No TICK after 9 Jan 23:00 and before 12 Jan 00:00.

| Record at | Record | Outcome at intake |
|---|---|---|
| 11 Jan 14:00 | `ACCOUNT_OPEN`: slot 1, limit 50,000, cycle day 10 | dropped |
| 11 Jan 14:20 | `AUTH_DECIDE`, `AUTH_RECORD`, `CLEARING`: slot 9, 10,000 | approved, emitted |

| After the TICK | Slot | `opening_day` | `cycles_closed` | `posted_balance` | `cycle_purchases` | `cycle_payments` | `past_due` | `cycle_late_fee` | `open_to_buy` |
|---|---|---|---|---|---|---|---|---|---|
| 12 Jan 00:00 | 3 | 12 | 0 | 10,000 | 10,000 | 0 | 0 | 0 | 40,000 |
| 6 Feb 00:00 | 3 | 12 | 0 | 10,000 | 10,000 | 0 | 0 | 0 | 40,000 |
| 11 Feb 00:00 | 3 | 12 | 1 | 10,000 | 0 | 0 | 0 | 0 | 40,000 |

`statement(0, 0)`, slot 5: `previous_balance` 0, `purchases` 10,000, `purchase_count` 1, `payments` 0, `late_fee` 0, `new_balance` 10,000, `closing_day` 21,224 (10 Feb), `cut_day` 21,225 (11 Feb), `due_day` 21,248 (5 Mar), `minimum_due` 2,500, `flags` 0.
At the end, slot 6 is empty.

The message states the 11th. That day lies in the window, which begins on the 9th and ends at 00:00 on the 12th, and so on the 11th. `opening_day` is `21,194 − 21,184 + 2 = 12`. The 10th is not after the 11th and closes nothing. The first statement is that of 10 February, and there is no fee.

## F3: the fault, two statements at once

Run: `R = 17`, `DAYS = 91`. No TICK after 2 Jan 01:00 and before 2 Mar 00:00.

| Record at | Record | Outcome at intake |
|---|---|---|
| 1 Mar 14:00 | `ACCOUNT_OPEN`: slot 1, limit 50,000, cycle day 1 | dropped |
| 1 Mar 14:20 | `AUTH_DECIDE`, `AUTH_RECORD`, `CLEARING`: slot 11, 10,000 | approved, emitted |

| After the TICK | Slot | `opening_day` | `cycles_closed` | `posted_balance` | `cycle_purchases` | `cycle_payments` | `past_due` | `cycle_late_fee` | `open_to_buy` |
|---|---|---|---|---|---|---|---|---|---|
| 2 Mar 00:00 | 3 | 0 | 2 | 10,000 | 0 | 0 | 0 | 0 | 40,000 |
| 25 Mar 00:00 | 3 | 0 | 2 | 12,500 | 0 | 0 | 1 | 2,500 | 37,500 |

`statement(0, 0)`, slot 5: `previous_balance` 0, `purchases` 10,000, `purchase_count` 1, `payments` 0, `late_fee` 0, `new_balance` 10,000, `closing_day` 21,215 (1 Feb), `cut_day` 21,245 (2 Mar), `due_day` 21,267 (24 Mar), `minimum_due` 2,500, `flags` 0.
`statement(0, 1)`, slot 6: `previous_balance` 10,000, `purchases` 0, `purchase_count` 0, `payments` 0, `late_fee` 0, `new_balance` 10,000, `closing_day` 21,244 (1 Mar), `cut_day` 21,245 (2 Mar), `due_day` 21,267 (24 Mar), `minimum_due` 2,500, `flags` 0.
At the end, slot 7 is empty.

The account is hours old and has two statements, one of them for a day a month before its opening. Both ask for 2,500 on 24 March. Only the last statement is tested, so one fee is charged.

## F4: the same records under the stored day

Run: `R = 18`, `DAYS = 91`. No TICK after 2 Jan 01:00 and before 2 Mar 00:00.

| Record at | Record | Outcome at intake |
|---|---|---|
| 1 Mar 14:00 | `ACCOUNT_OPEN`: slot 1, limit 50,000, cycle day 1 | dropped |
| 1 Mar 14:20 | `AUTH_DECIDE`, `AUTH_RECORD`, `CLEARING`: slot 11, 10,000 | approved, emitted |

| After the TICK | Slot | `opening_day` | `cycles_closed` | `posted_balance` | `cycle_purchases` | `cycle_payments` | `past_due` | `cycle_late_fee` | `open_to_buy` |
|---|---|---|---|---|---|---|---|---|---|
| 2 Mar 00:00 | 3 | 62 | 0 | 10,000 | 10,000 | 0 | 0 | 0 | 40,000 |
| 25 Mar 00:00 | 3 | 62 | 0 | 10,000 | 10,000 | 0 | 0 | 0 | 40,000 |

At the end, slot 5 is empty.
At the end, slot 6 is empty.
At the end, slot 7 is empty.

The opening day is 1 March, `21,244 − 21,184 + 2 = 62`, which is the account's cycle day as well. The first cycle closes on 1 April, after the range.

## F5: the fault frees places of the request limit

Run: `R = 17`. No TICK after 9 Jan 23:00 and before 12 Jan 00:00.

| Record at | Record | Outcome at intake |
|---|---|---|
| 11 Jan 14:00 | `ACCOUNT_OPEN`: slot 1, limit 50,000, cycle day 10 | dropped |
| 11 Jan 14:05 | `LIMIT_SET`: slot 1, 2 | dropped |
| 11 Jan 14:20 | `AUTH_DECIDE`, `AUTH_RECORD`, `CLEARING`: slot 9, 10,000 | approved, emitted |
| 12 Jan 09:00 | `AUTH_DECIDE`, `AUTH_RECORD`: slot 10, 5,000 | approved, emitted |
| 12 Jan 10:00 | `AUTH_DECIDE`, `AUTH_RECORD`: slot 11, 5,000 | approved, emitted |
| 12 Jan 11:00 | `AUTH_DECIDE`, `AUTH_RECORD`: slot 12, 5,000 | declined, code 5 |

| After the TICK | Slot | `opening_day` | `cycles_closed` | `posted_balance` | `cycle_purchases` | `cycle_payments` | `past_due` | `cycle_late_fee` | `open_to_buy` |
|---|---|---|---|---|---|---|---|---|---|
| 12 Jan 00:00 | 3 | 0 | 1 | 10,000 | 0 | 0 | 0 | 0 | 40,000 |
| 12 Jan 12:00 | 3 | 0 | 1 | 10,000 | 0 | 0 | 0 | 0 | 30,000 |

After the TICK of 12 Jan 00:00, slot 1 has `cycle_requests` 0.
After the TICK of 12 Jan 12:00, slot 1 has `cycle_requests` 2.

The wrong close starts a new cycle, and the count of requests begins again. Three requests pass a limit of 2 in the account's first two days.

## F6: the same records under the stored day

Run: `R = 18`. No TICK after 9 Jan 23:00 and before 12 Jan 00:00.

| Record at | Record | Outcome at intake |
|---|---|---|
| 11 Jan 14:00 | `ACCOUNT_OPEN`: slot 1, limit 50,000, cycle day 10 | dropped |
| 11 Jan 14:05 | `LIMIT_SET`: slot 1, 2 | dropped |
| 11 Jan 14:20 | `AUTH_DECIDE`, `AUTH_RECORD`, `CLEARING`: slot 9, 10,000 | approved, emitted |
| 12 Jan 09:00 | `AUTH_DECIDE`, `AUTH_RECORD`: slot 10, 5,000 | approved, emitted |
| 12 Jan 10:00 | `AUTH_DECIDE`, `AUTH_RECORD`: slot 11, 5,000 | declined, code 5 |
| 12 Jan 11:00 | `AUTH_DECIDE`, `AUTH_RECORD`: slot 12, 5,000 | declined, code 5 |

| After the TICK | Slot | `opening_day` | `cycles_closed` | `posted_balance` | `cycle_purchases` | `cycle_payments` | `past_due` | `cycle_late_fee` | `open_to_buy` |
|---|---|---|---|---|---|---|---|---|---|
| 12 Jan 00:00 | 3 | 12 | 0 | 10,000 | 10,000 | 0 | 0 | 0 | 40,000 |
| 12 Jan 12:00 | 3 | 12 | 0 | 10,000 | 10,000 | 0 | 0 | 0 | 35,000 |

After the TICK of 12 Jan 00:00, slot 1 has `cycle_requests` 1.
After the TICK of 12 Jan 12:00, slot 1 has `cycle_requests` 2.

No cycle closes, so the purchase of the 11th still counts, and the third request is refused.

## C1: a first cycle of ten days, its minimum missed

Run: `R = 18`.

| Record at | Record | Outcome at intake |
|---|---|---|
| 10 Jan 14:00 | `ACCOUNT_OPEN`: slot 1, limit 500,000, cycle day 20 | dropped |
| 10 Jan 14:20 | `AUTH_DECIDE`, `AUTH_RECORD`, `CLEARING`: slot 9, 400,000 | approved, emitted |

| After the TICK | Slot | `opening_day` | `cycles_closed` | `posted_balance` | `cycle_purchases` | `cycle_payments` | `past_due` | `cycle_late_fee` | `open_to_buy` |
|---|---|---|---|---|---|---|---|---|---|
| 10 Jan 15:00 | 3 | 11 | 0 | 400,000 | 400,000 | 0 | 0 | 0 | 100,000 |
| 21 Jan 00:00 | 3 | 11 | 1 | 400,000 | 0 | 0 | 0 | 0 | 100,000 |
| 16 Feb 00:00 | 3 | 11 | 1 | 403,000 | 0 | 0 | 1 | 3,000 | 97,000 |
| 21 Feb 00:00 | 3 | 11 | 2 | 403,000 | 0 | 0 | 0 | 0 | 97,000 |

`statement(0, 0)`, slot 5: `previous_balance` 0, `purchases` 400,000, `purchase_count` 1, `payments` 0, `late_fee` 0, `new_balance` 400,000, `closing_day` 21,203 (20 Jan), `cut_day` 21,204 (21 Jan), `due_day` 21,229 (15 Feb), `minimum_due` 4,000, `flags` 0.
`statement(0, 1)`, slot 6: `previous_balance` 400,000, `purchases` 0, `purchase_count` 0, `payments` 0, `late_fee` 3,000, `new_balance` 403,000, `closing_day` 21,234 (20 Feb), `cut_day` 21,235 (21 Feb), `due_day` 21,258 (15 Mar), `minimum_due` 7,030, `flags` 3.

The opening day is `21,193 − 21,184 + 2 = 11`. The first cycle has `21,203 − 21,193 = 10` days, those from the 11th to the 20th. The due day is 25 days after the statement is cut: `21,229 − 21,204 = 25`. The fee is the first amount, 3,000, as for any account without a fee in the six cycles before. A short first cycle lowers neither the minimum nor the fee.

## C2: the first minimum is paid in the last window of the due day

Run: `R = 18`.

| Record at | Record | Outcome at intake |
|---|---|---|
| 10 Jan 14:00 | `ACCOUNT_OPEN`: slot 1, limit 500,000, cycle day 20 | dropped |
| 10 Jan 14:20 | `AUTH_DECIDE`, `AUTH_RECORD`, `CLEARING`: slot 9, 400,000 | approved, emitted |
| 15 Feb 23:30 | `PAYMENT`: slot 3, number 0, 4,000 | dropped |

| After the TICK | Slot | `opening_day` | `cycles_closed` | `posted_balance` | `cycle_purchases` | `cycle_payments` | `past_due` | `cycle_late_fee` | `open_to_buy` |
|---|---|---|---|---|---|---|---|---|---|
| 16 Feb 00:00 | 3 | 11 | 1 | 396,000 | 0 | 4,000 | 0 | 0 | 104,000 |

`statement(0, 1)`, slot 6: `previous_balance` 400,000, `purchases` 0, `purchase_count` 0, `payments` 4,000, `late_fee` 0, `new_balance` 396,000, `closing_day` 21,234 (20 Feb), `cut_day` 21,235 (21 Feb), `due_day` 21,258 (15 Mar), `minimum_due` 3,960, `flags` 2.

The payment is credited by the step that tests the 15th, before the test. Nothing is charged.

## C3: opened on its own cycle day

Run: `R = 18`.

| Record at | Record | Outcome at intake |
|---|---|---|
| 10 Jan 14:00 | `ACCOUNT_OPEN`: slot 1, limit 50,000, cycle day 10 | dropped |
| 10 Jan 14:20 | `AUTH_DECIDE`, `AUTH_RECORD`, `CLEARING`: slot 9, 10,000 | approved, emitted |

| After the TICK | Slot | `opening_day` | `cycles_closed` | `posted_balance` | `cycle_purchases` | `cycle_payments` | `past_due` | `cycle_late_fee` | `open_to_buy` |
|---|---|---|---|---|---|---|---|---|---|
| 10 Jan 15:00 | 3 | 11 | 0 | 10,000 | 10,000 | 0 | 0 | 0 | 40,000 |
| 11 Jan 00:00 | 3 | 11 | 0 | 10,000 | 10,000 | 0 | 0 | 0 | 40,000 |
| 11 Feb 00:00 | 3 | 11 | 1 | 10,000 | 0 | 0 | 0 | 0 | 40,000 |

`statement(0, 0)`, slot 5: `previous_balance` 0, `purchases` 10,000, `purchase_count` 1, `payments` 0, `late_fee` 0, `new_balance` 10,000, `closing_day` 21,224 (10 Feb), `cut_day` 21,225 (11 Feb), `due_day` 21,248 (5 Mar), `minimum_due` 2,500, `flags` 0.
At the end, slot 6 is empty.

The 10th is the opening day and not after it, so the first cycle is the longest there is: `21,224 − 21,193 = 31` days. Version 7 cuts a statement on the evening of the opening.

## C4: opened on the day before its cycle day

Run: `R = 18`.

| Record at | Record | Outcome at intake |
|---|---|---|
| 9 Jan 14:00 | `ACCOUNT_OPEN`: slot 1, limit 50,000, cycle day 10 | dropped |
| 9 Jan 14:20 | `AUTH_DECIDE`, `AUTH_RECORD`, `CLEARING`: slot 9, 10,000 | approved, emitted |

| After the TICK | Slot | `opening_day` | `cycles_closed` | `posted_balance` | `cycle_purchases` | `cycle_payments` | `past_due` | `cycle_late_fee` | `open_to_buy` |
|---|---|---|---|---|---|---|---|---|---|
| 10 Jan 00:00 | 3 | 10 | 0 | 10,000 | 10,000 | 0 | 0 | 0 | 40,000 |
| 11 Jan 00:00 | 3 | 10 | 1 | 10,000 | 0 | 0 | 0 | 0 | 40,000 |
| 6 Feb 00:00 | 3 | 10 | 1 | 12,500 | 0 | 0 | 1 | 2,500 | 37,500 |

`statement(0, 0)`, slot 5: `previous_balance` 0, `purchases` 10,000, `purchase_count` 1, `payments` 0, `late_fee` 0, `new_balance` 10,000, `closing_day` 21,193 (10 Jan), `cut_day` 21,194 (11 Jan), `due_day` 21,219 (5 Feb), `minimum_due` 2,500, `flags` 0.
`statement(0, 1)`, slot 6: `previous_balance` 10,000, `purchases` 0, `purchase_count` 0, `payments` 0, `late_fee` 2,500, `new_balance` 12,500, `closing_day` 21,224 (10 Feb), `cut_day` 21,225 (11 Feb), `due_day` 21,248 (5 Mar), `minimum_due` 2,625, `flags` 3.

The first cycle has `21,193 − 21,192 = 1` day, the shortest there is. The cardholder has 25 days to pay, `21,219 − 21,194 = 25`, as with every later statement. The fee is capped by the missed minimum of 2,500. The next minimum is `12,500 / 100 = 125` and the fee, `125 + 2,500 = 2,625`.

## C5: opened on the day after its cycle day

Run: `R = 18`.

| Record at | Record | Outcome at intake |
|---|---|---|
| 11 Jan 14:00 | `ACCOUNT_OPEN`: slot 1, limit 50,000, cycle day 10 | dropped |

| After the TICK | Slot | `opening_day` | `cycles_closed` | `posted_balance` | `cycle_purchases` | `cycle_payments` | `past_due` | `cycle_late_fee` | `open_to_buy` |
|---|---|---|---|---|---|---|---|---|---|
| 11 Jan 15:00 | 3 | 12 | 0 | 0 | 0 | 0 | 0 | 0 | 50,000 |
| 11 Feb 00:00 | 3 | 12 | 1 | 0 | 0 | 0 | 0 | 0 | 50,000 |

`statement(0, 0)`, slot 5: `previous_balance` 0, `purchases` 0, `purchase_count` 0, `payments` 0, `late_fee` 0, `new_balance` 0, `closing_day` 21,224 (10 Feb), `cut_day` 21,225 (11 Feb), `due_day` 21,248 (5 Mar), `minimum_due` 0, `flags` 0.

The first cycle has `21,224 − 21,194 = 30` days. A statement is cut for it although nothing happened, as for any cycle.

## C6: opened in the last window of the day before its cycle day

Run: `R = 18`.

| Record at | Record | Outcome at intake |
|---|---|---|
| 5 Jan 23:30 | `ACCOUNT_OPEN`: slot 1, limit 50,000, cycle day 6 | dropped |

| After the TICK | Slot | `opening_day` | `cycles_closed` | `posted_balance` | `cycle_purchases` | `cycle_payments` | `past_due` | `cycle_late_fee` | `open_to_buy` |
|---|---|---|---|---|---|---|---|---|---|
| 6 Jan 00:00 | 3 | 6 | 0 | 0 | 0 | 0 | 0 | 0 | 50,000 |
| 7 Jan 00:00 | 3 | 6 | 1 | 0 | 0 | 0 | 0 | 0 | 50,000 |

`statement(0, 0)`, slot 5: `previous_balance` 0, `purchases` 0, `purchase_count` 0, `payments` 0, `late_fee` 0, `new_balance` 0, `closing_day` 21,189 (6 Jan), `cut_day` 21,190 (7 Jan), `due_day` 21,215 (1 Feb), `minimum_due` 0, `flags` 0.

The message states the 5th, and the window ends at 00:00 on the 6th and so on the 5th. The finding step closes the 5th, and the next midnight closes the 6th with a statement.

## C7: opened forty minutes later

Run: `R = 18`.

| Record at | Record | Outcome at intake |
|---|---|---|
| 6 Jan 00:10 | `ACCOUNT_OPEN`: slot 1, limit 50,000, cycle day 6 | dropped |

| After the TICK | Slot | `opening_day` | `cycles_closed` | `posted_balance` | `cycle_purchases` | `cycle_payments` | `past_due` | `cycle_late_fee` | `open_to_buy` |
|---|---|---|---|---|---|---|---|---|---|
| 6 Jan 01:00 | 3 | 7 | 0 | 0 | 0 | 0 | 0 | 0 | 50,000 |
| 7 Jan 00:00 | 3 | 7 | 0 | 0 | 0 | 0 | 0 | 0 | 50,000 |
| 7 Feb 00:00 | 3 | 7 | 1 | 0 | 0 | 0 | 0 | 0 | 50,000 |

`statement(0, 0)`, slot 5: `previous_balance` 0, `purchases` 0, `purchase_count` 0, `payments` 0, `late_fee` 0, `new_balance` 0, `closing_day` 21,220 (6 Feb), `cut_day` 21,221 (7 Feb), `due_day` 21,244 (1 Mar), `minimum_due` 0, `flags` 0.

On the other side of midnight the first statement comes a month later.

## C8: a message that states the evening before

Run: `R = 18`.

| Record at | Record | Outcome at intake |
|---|---|---|
| 6 Jan 00:10 | `ACCOUNT_OPEN`, stamped 5 Jan 23:30: slot 1, limit 50,000, cycle day 6 | dropped |

| After the TICK | Slot | `opening_day` | `cycles_closed` | `posted_balance` | `cycle_purchases` | `cycle_payments` | `past_due` | `cycle_late_fee` | `open_to_buy` |
|---|---|---|---|---|---|---|---|---|---|
| 6 Jan 01:00 | 3 | 7 | 0 | 0 | 0 | 0 | 0 | 0 | 50,000 |
| 7 Jan 00:00 | 3 | 7 | 0 | 0 | 0 | 0 | 0 | 0 | 50,000 |

After the TICK of 6 Jan 01:00, slot 1 has `stated_day` 6.

`statement(0, 0)`, slot 5: `previous_balance` 0, `purchases` 0, `purchase_count` 0, `payments` 0, `late_fee` 0, `new_balance` 0, `closing_day` 21,220 (6 Feb), `cut_day` 21,221 (7 Feb), `due_day` 21,244 (1 Mar), `minimum_due` 0, `flags` 0.

The message states the 5th, `21,188 − 21,184 + 2 = 6`. It is read after the TICK of midnight, so its window begins on the 6th, and no earlier day can be the opening day. The table is that of C7 but for the stated day.

## C9: opened before the range, and in its first window

Run: `R = 18`.

| Record at | Record | Outcome at intake |
|---|---|---|
| 31 Dec 23:00 | `ACCOUNT_OPEN`: slot 1, limit 50,000, cycle day 1 | dropped |
| 1 Jan 00:10 | `ACCOUNT_OPEN`: slot 2, limit 50,000, cycle day 1 | dropped |

| After the TICK | Slot | `opening_day` | `cycles_closed` | `posted_balance` | `cycle_purchases` | `cycle_payments` | `past_due` | `cycle_late_fee` | `open_to_buy` |
|---|---|---|---|---|---|---|---|---|---|
| 1 Jan 00:00 | 3 | 1 | 0 | 0 | 0 | 0 | 0 | 0 | 50,000 |
| 1 Jan 00:00 | 4 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 |
| 1 Jan 01:00 | 4 | 2 | 0 | 0 | 0 | 0 | 0 | 0 | 50,000 |
| 2 Jan 00:00 | 3 | 1 | 1 | 0 | 0 | 0 | 0 | 0 | 50,000 |
| 2 Jan 00:00 | 4 | 2 | 0 | 0 | 0 | 0 | 0 | 0 | 50,000 |
| 2 Feb 00:00 | 3 | 1 | 2 | 0 | 0 | 0 | 0 | 0 | 50,000 |
| 2 Feb 00:00 | 4 | 2 | 1 | 0 | 0 | 0 | 0 | 0 | 50,000 |

`statement(0, 0)`, slot 5: `previous_balance` 0, `purchases` 0, `purchase_count` 0, `payments` 0, `late_fee` 0, `new_balance` 0, `closing_day` 21,184 (1 Jan), `cut_day` 21,185 (2 Jan), `due_day` 21,207 (24 Jan), `minimum_due` 0, `flags` 0.
`statement(1, 0)`, slot 7: `previous_balance` 0, `purchases` 0, `purchase_count` 0, `payments` 0, `late_fee` 0, `new_balance` 0, `closing_day` 21,215 (1 Feb), `cut_day` 21,216 (2 Feb), `due_day` 21,238 (24 Feb), `minimum_due` 0, `flags` 0.
At the end, slot 8 is empty.

The first TICK stands at 00:00 on 1 January and finds account 0 on the day before the range, `21,183 − 21,184 + 2 = 1`. Every account that is open before the first day has this value, and its cycles close as in every version before.

## C10: opened on 29 February, the last day of the range

Run: `R = 18`.

| Record at | Record | Outcome at intake |
|---|---|---|
| 29 Feb 12:00 | `ACCOUNT_OPEN`: slot 1, limit 50,000, cycle day 28 | dropped |
| 29 Feb 12:20 | `AUTH_DECIDE`, `AUTH_RECORD`, `CLEARING`: slot 9, 10,000 | approved, emitted |
| 29 Feb 23:30 | `ACCOUNT_OPEN`: slot 2, limit 20,000, cycle day 1 | dropped |

| After the TICK | Slot | `opening_day` | `cycles_closed` | `posted_balance` | `cycle_purchases` | `cycle_payments` | `past_due` | `cycle_late_fee` | `open_to_buy` |
|---|---|---|---|---|---|---|---|---|---|
| 29 Feb 13:00 | 3 | 61 | 0 | 10,000 | 10,000 | 0 | 0 | 0 | 40,000 |
| 1 Mar 00:00 | 3 | 61 | 0 | 10,000 | 10,000 | 0 | 0 | 0 | 40,000 |
| 1 Mar 00:00 | 4 | 61 | 0 | 0 | 0 | 0 | 0 | 0 | 20,000 |

At the end, slot 5 is empty.
At the end, slot 7 is empty.

Both opening days are 29 February, `21,243 − 21,184 + 2 = 61`. The last step of the run finds account 1. Neither account has a statement, and the purchase of account 0 stays in its current cycle.

## C11: opened on 29 February, with a month to follow

Run: `R = 18`, `DAYS = 91`.

| Record at | Record | Outcome at intake |
|---|---|---|
| 29 Feb 12:00 | `ACCOUNT_OPEN`: slot 1, limit 50,000, cycle day 1 | dropped |
| 29 Feb 12:30 | `ACCOUNT_OPEN`: slot 2, limit 20,000, cycle day 28 | dropped |

| After the TICK | Slot | `opening_day` | `cycles_closed` | `posted_balance` | `cycle_purchases` | `cycle_payments` | `past_due` | `cycle_late_fee` | `open_to_buy` |
|---|---|---|---|---|---|---|---|---|---|
| 2 Mar 00:00 | 3 | 61 | 1 | 0 | 0 | 0 | 0 | 0 | 50,000 |
| 2 Mar 00:00 | 4 | 61 | 0 | 0 | 0 | 0 | 0 | 0 | 20,000 |
| 29 Mar 00:00 | 4 | 61 | 1 | 0 | 0 | 0 | 0 | 0 | 20,000 |

`statement(0, 0)`, slot 5: `previous_balance` 0, `purchases` 0, `purchase_count` 0, `payments` 0, `late_fee` 0, `new_balance` 0, `closing_day` 21,244 (1 Mar), `cut_day` 21,245 (2 Mar), `due_day` 21,267 (24 Mar), `minimum_due` 0, `flags` 0.
`statement(1, 0)`, slot 8: `previous_balance` 0, `purchases` 0, `purchase_count` 0, `payments` 0, `late_fee` 0, `new_balance` 0, `closing_day` 21,271 (28 Mar), `cut_day` 21,272 (29 Mar), `due_day` 21,297 (23 Apr), `minimum_due` 0, `flags` 0.

No cycle day is above 28, so 29 February is never one. The first cycles have `21,244 − 21,243 = 1` day and `21,271 − 21,243 = 28` days.

## C12: the last month of a full year

Run: `R = 18`, `DAYS = 366`.

| Record at | Record | Outcome at intake |
|---|---|---|
| 1 Dec 2028 12:00 | `ACCOUNT_OPEN`: slot 2, limit 20,000, cycle day 2 | dropped |
| 31 Dec 2028 12:00 | `ACCOUNT_OPEN`: slot 1, limit 50,000, cycle day 10 | dropped |

| After the TICK | Slot | `opening_day` | `cycles_closed` | `posted_balance` | `cycle_purchases` | `cycle_payments` | `past_due` | `cycle_late_fee` | `open_to_buy` |
|---|---|---|---|---|---|---|---|---|---|
| 1 Dec 2028 13:00 | 4 | 337 | 0 | 0 | 0 | 0 | 0 | 0 | 20,000 |
| 3 Dec 2028 00:00 | 4 | 337 | 1 | 0 | 0 | 0 | 0 | 0 | 20,000 |
| 31 Dec 2028 13:00 | 3 | 367 | 0 | 0 | 0 | 0 | 0 | 0 | 50,000 |

After the TICK of 31 Dec 2028 13:00, slot 1 has `stated_day` 367.

`statement(1, 0)`, slot 17: `previous_balance` 0, `purchases` 0, `purchase_count` 0, `payments` 0, `late_fee` 0, `new_balance` 0, `closing_day` 21,520 (2 Dec 2028), `cut_day` 21,521 (3 Dec 2028), `due_day` 21,543 (25 Dec 2028), `minimum_due` 0, `flags` 0.
At the end, slot 5 is empty.

The first statement of an account has the index 0, whatever month it belongs to. The last day of the year gives `21,549 − 21,184 + 2 = 367`, which needs the second byte of both fields.

## C13: a small first statement

Run: `R = 18`.

| Record at | Record | Outcome at intake |
|---|---|---|
| 18 Jan 09:00 | `ACCOUNT_OPEN`: slot 1, limit 50,000, cycle day 20 | dropped |
| 18 Jan 09:20 | `AUTH_DECIDE`, `AUTH_RECORD`, `CLEARING`: slot 9, 1,234 | approved, emitted |

| After the TICK | Slot | `opening_day` | `cycles_closed` | `posted_balance` | `cycle_purchases` | `cycle_payments` | `past_due` | `cycle_late_fee` | `open_to_buy` |
|---|---|---|---|---|---|---|---|---|---|
| 21 Jan 00:00 | 3 | 19 | 1 | 1,234 | 0 | 0 | 0 | 0 | 48,766 |
| 16 Feb 00:00 | 3 | 19 | 1 | 2,468 | 0 | 0 | 1 | 1,234 | 47,532 |

`statement(0, 0)`, slot 5: `previous_balance` 0, `purchases` 1,234, `purchase_count` 1, `payments` 0, `late_fee` 0, `new_balance` 1,234, `closing_day` 21,203 (20 Jan), `cut_day` 21,204 (21 Jan), `due_day` 21,229 (15 Feb), `minimum_due` 1,234, `flags` 0.
`statement(0, 1)`, slot 6: `previous_balance` 1,234, `purchases` 0, `purchase_count` 0, `payments` 0, `late_fee` 1,234, `new_balance` 2,468, `closing_day` 21,234 (20 Feb), `cut_day` 21,235 (21 Feb), `due_day` 21,258 (15 Mar), `minimum_due` 2,468, `flags` 3.

The minimum is the whole balance, and the fee is never more than the minimum that was missed: `1,234 + 1,234 = 2,468`.

## C14: the first TICKs of the run are missing

Run: `R = 18`. No TICK after 31 Dec 23:00 and before 5 Jan 00:00.

| Record at | Record | Outcome at intake |
|---|---|---|
| 31 Dec 23:00 | `ACCOUNT_OPEN`: slot 1, limit 50,000, cycle day 3 | dropped |
| 2 Jan 10:00 | `AUTH_DECIDE`, `AUTH_RECORD`, `CLEARING`: slot 9, 10,000 | approved, emitted |

| After the TICK | Slot | `opening_day` | `cycles_closed` | `posted_balance` | `cycle_purchases` | `cycle_payments` | `past_due` | `cycle_late_fee` | `open_to_buy` |
|---|---|---|---|---|---|---|---|---|---|
| 5 Jan 00:00 | 3 | 1 | 1 | 10,000 | 0 | 0 | 0 | 0 | 40,000 |
| 27 Jan 00:00 | 3 | 1 | 1 | 12,500 | 0 | 0 | 1 | 2,500 | 37,500 |
| 27 Feb 00:00 | 3 | 1 | 2 | 15,125 | 0 | 0 | 1 | 2,625 | 34,875 |

After the TICK of 5 Jan 00:00, slot 1 has `stated_day` 1.
At a barrier after the TICK of 5 Jan 00:00, VO5 requires `opening_day` 1 of slot 3.

`statement(0, 0)`, slot 5: `previous_balance` 0, `purchases` 10,000, `purchase_count` 1, `payments` 0, `late_fee` 0, `new_balance` 10,000, `closing_day` 21,186 (3 Jan), `cut_day` 21,188 (5 Jan), `due_day` 21,209 (26 Jan), `minimum_due` 2,500, `flags` 0.
`statement(0, 1)`, slot 6: `previous_balance` 10,000, `purchases` 0, `purchase_count` 0, `payments` 0, `late_fee` 2,500, `new_balance` 12,500, `closing_day` 21,217 (3 Feb), `cut_day` 21,218 (4 Feb), `due_day` 21,240 (26 Feb), `minimum_due` 2,625, `flags` 3.

The first window of the run has no earlier TICK, so no day before it holds the message back, and its opening day is the one it states: `21,183 − 21,184 + 2 = 1`. A checker works it out from the records in the same way: no TICK stands before the finding step, so `last_settle_ns` is 0 and VO5 requires 1. One that takes the missing earlier TICK for "not yet found" requires 0 and rejects this right table. The first step closes the 1st to the 4th. The 3rd comes after the opening day and closes the first cycle, in the step that finds the account. The due day is the first 26th that is at least `21,188 + 21 = 21,209`, which is that day itself.

## C15: the same records at version 17

Run: `R = 17`. No TICK after 31 Dec 23:00 and before 5 Jan 00:00.

| Record at | Record | Outcome at intake |
|---|---|---|
| 31 Dec 23:00 | `ACCOUNT_OPEN`: slot 1, limit 50,000, cycle day 3 | dropped |
| 2 Jan 10:00 | `AUTH_DECIDE`, `AUTH_RECORD`, `CLEARING`: slot 9, 10,000 | approved, emitted |

| After the TICK | Slot | `opening_day` | `cycles_closed` | `posted_balance` | `cycle_purchases` | `cycle_payments` | `past_due` | `cycle_late_fee` | `open_to_buy` |
|---|---|---|---|---|---|---|---|---|---|
| 5 Jan 00:00 | 3 | 0 | 1 | 10,000 | 0 | 0 | 0 | 0 | 40,000 |
| 27 Jan 00:00 | 3 | 0 | 1 | 12,500 | 0 | 0 | 1 | 2,500 | 37,500 |
| 27 Feb 00:00 | 3 | 0 | 2 | 15,125 | 0 | 0 | 1 | 2,625 | 34,875 |

`statement(0, 0)`, slot 5: `previous_balance` 0, `purchases` 10,000, `purchase_count` 1, `payments` 0, `late_fee` 0, `new_balance` 10,000, `closing_day` 21,186 (3 Jan), `cut_day` 21,188 (5 Jan), `due_day` 21,209 (26 Jan), `minimum_due` 2,500, `flags` 0.
`statement(0, 1)`, slot 6: `previous_balance` 10,000, `purchases` 0, `purchase_count` 0, `payments` 0, `late_fee` 2,500, `new_balance` 12,500, `closing_day` 21,217 (3 Feb), `cut_day` 21,218 (4 Feb), `due_day` 21,240 (26 Feb), `minimum_due` 2,625, `flags` 3.

The statements are those of C14: the account was open on 3 January. The table of version 17 cannot tell this case from F1, where the same close is wrong. That of version 18 can, by the day that the message states.

## C16: one TICK missing, that of the midnight after the opening

Run: `R = 18`. No TICK after 9 Jan 23:00 and before 10 Jan 01:00.

| Record at | Record | Outcome at intake |
|---|---|---|
| 9 Jan 23:20 | `ACCOUNT_OPEN`: slot 1, limit 50,000, cycle day 10 | dropped |
| 9 Jan 23:30 | `AUTH_DECIDE`, `AUTH_RECORD`, `CLEARING`: slot 9, 10,000 | approved, emitted |

| After the TICK | Slot | `opening_day` | `cycles_closed` | `posted_balance` | `cycle_purchases` | `cycle_payments` | `past_due` | `cycle_late_fee` | `open_to_buy` |
|---|---|---|---|---|---|---|---|---|---|
| 10 Jan 01:00 | 3 | 10 | 0 | 10,000 | 10,000 | 0 | 0 | 0 | 40,000 |
| 11 Jan 00:00 | 3 | 10 | 1 | 10,000 | 0 | 0 | 0 | 0 | 40,000 |
| 6 Feb 00:00 | 3 | 10 | 1 | 12,500 | 0 | 0 | 1 | 2,500 | 37,500 |

`statement(0, 0)`, slot 5: `previous_balance` 0, `purchases` 10,000, `purchase_count` 1, `payments` 0, `late_fee` 0, `new_balance` 10,000, `closing_day` 21,193 (10 Jan), `cut_day` 21,194 (11 Jan), `due_day` 21,219 (5 Feb), `minimum_due` 2,500, `flags` 0.

The window begins at 23:00 on the 9th and ends at 01:00 on the 10th, so both days lie in it, and the one that the message states is the opening day. The statement of 10 January is cut as if no TICK were missing (C4). A rule that took the last day of the window would find the account on its own cycle day, and its first statement would be that of 10 February.

## C17: no TICK missing, and a message that is read after midnight

Run: `R = 18`.

| Record at | Record | Outcome at intake |
|---|---|---|
| 10 Jan 00:01 | `ACCOUNT_OPEN`, stamped 9 Jan 23:59: slot 1, limit 50,000, cycle day 10 | dropped |
| 10 Jan 00:05 | `AUTH_DECIDE`, `AUTH_RECORD`, `CLEARING`: slot 9, 10,000 | approved, emitted |

| After the TICK | Slot | `opening_day` | `cycles_closed` | `posted_balance` | `cycle_purchases` | `cycle_payments` | `past_due` | `cycle_late_fee` | `open_to_buy` |
|---|---|---|---|---|---|---|---|---|---|
| 10 Jan 01:00 | 3 | 11 | 0 | 10,000 | 10,000 | 0 | 0 | 0 | 40,000 |
| 11 Jan 00:00 | 3 | 11 | 0 | 10,000 | 10,000 | 0 | 0 | 0 | 40,000 |
| 11 Feb 00:00 | 3 | 11 | 1 | 10,000 | 0 | 0 | 0 | 0 | 40,000 |

After the TICK of 10 Jan 01:00, slot 1 has `stated_day` 10.

`statement(0, 0)`, slot 5: `previous_balance` 0, `purchases` 10,000, `purchase_count` 1, `payments` 0, `late_fee` 0, `new_balance` 10,000, `closing_day` 21,224 (10 Feb), `cut_day` 21,225 (11 Feb), `due_day` 21,248 (5 Mar), `minimum_due` 2,500, `flags` 0.

The TICK of midnight had come when the message was read, two minutes after its timestamp. The window begins on the 10th, so the 10th is the opening day and closes nothing. The account could not be used on the 9th. By the day of the message alone there would be a statement for the 10th.

## C18: a message that states a day still to come

Run: `R = 18`.

| Record at | Record | Outcome at intake |
|---|---|---|
| 9 Jan 23:20 | `ACCOUNT_OPEN`, stamped 20 Jan 10:00: slot 1, limit 50,000, cycle day 10 | dropped |
| 9 Jan 23:30 | `AUTH_DECIDE`, `AUTH_RECORD`, `CLEARING`: slot 9, 10,000 | approved, emitted |

| After the TICK | Slot | `opening_day` | `cycles_closed` | `posted_balance` | `cycle_purchases` | `cycle_payments` | `past_due` | `cycle_late_fee` | `open_to_buy` |
|---|---|---|---|---|---|---|---|---|---|
| 10 Jan 00:00 | 3 | 10 | 0 | 10,000 | 10,000 | 0 | 0 | 0 | 40,000 |
| 11 Jan 00:00 | 3 | 10 | 1 | 10,000 | 0 | 0 | 0 | 0 | 40,000 |

After the TICK of 10 Jan 00:00, slot 1 has `stated_day` 21.

`statement(0, 0)`, slot 5: `previous_balance` 0, `purchases` 10,000, `purchase_count` 1, `payments` 0, `late_fee` 0, `new_balance` 10,000, `closing_day` 21,193 (10 Jan), `cut_day` 21,194 (11 Jan), `due_day` 21,219 (5 Feb), `minimum_due` 2,500, `flags` 0.

The message states the 20th, `21,203 − 21,184 + 2 = 21`. The window ends at 00:00 on the 10th and so on the 9th, and no later day can be the opening day. The purchase of the 9th is on the statement of the 10th. By the day of the message alone the first statement would be that of 10 February.

## C19: a message in a gap that states a day too early

Run: `R = 18`. No TICK after 9 Jan 23:00 and before 12 Jan 00:00.

| Record at | Record | Outcome at intake |
|---|---|---|
| 11 Jan 14:00 | `ACCOUNT_OPEN`, stamped 9 Jan 14:00: slot 1, limit 50,000, cycle day 10 | dropped |
| 11 Jan 14:20 | `AUTH_DECIDE`, `AUTH_RECORD`, `CLEARING`: slot 9, 10,000 | approved, emitted |

| After the TICK | Slot | `opening_day` | `cycles_closed` | `posted_balance` | `cycle_purchases` | `cycle_payments` | `past_due` | `cycle_late_fee` | `open_to_buy` |
|---|---|---|---|---|---|---|---|---|---|
| 12 Jan 00:00 | 3 | 10 | 1 | 10,000 | 0 | 0 | 0 | 0 | 40,000 |
| 6 Feb 00:00 | 3 | 10 | 1 | 12,500 | 0 | 0 | 1 | 2,500 | 37,500 |

`statement(0, 0)`, slot 5: `previous_balance` 0, `purchases` 10,000, `purchase_count` 1, `payments` 0, `late_fee` 0, `new_balance` 10,000, `closing_day` 21,193 (10 Jan), `cut_day` 21,195 (12 Jan), `due_day` 21,219 (5 Feb), `minimum_due` 2,500, `flags` 0.

These are the records of F1 and F2 with a timestamp two days before the message is read. Both days lie in the window, and nothing in the stream or in the table shows that the 9th is wrong. The 10th closes the first cycle, and the wrong statement of F1 is back. This is what the rule costs: a wrong or late date inside a gap of the TICKs is believed. It can reach back no further than the last TICK before the message.

## C20: two statements in the step that finds the account

Run: `R = 18`. No TICK after 5 Jan 10:00 and before 15 Feb 00:00.

| Record at | Record | Outcome at intake |
|---|---|---|
| 5 Jan 10:10 | `ACCOUNT_OPEN`: slot 1, limit 50,000, cycle day 10 | dropped |
| 5 Jan 11:00 | `AUTH_DECIDE`, `AUTH_RECORD`, `CLEARING`: slot 9, 10,000 | approved, emitted |

| After the TICK | Slot | `opening_day` | `cycles_closed` | `posted_balance` | `cycle_purchases` | `cycle_payments` | `past_due` | `cycle_late_fee` | `open_to_buy` |
|---|---|---|---|---|---|---|---|---|---|
| 15 Feb 00:00 | 3 | 6 | 2 | 10,000 | 0 | 0 | 0 | 0 | 40,000 |

`statement(0, 0)`, slot 5: `previous_balance` 0, `purchases` 10,000, `purchase_count` 1, `payments` 0, `late_fee` 0, `new_balance` 10,000, `closing_day` 21,193 (10 Jan), `cut_day` 21,229 (15 Feb), `due_day` 21,279 (5 Apr), `minimum_due` 2,500, `flags` 0.
`statement(0, 1)`, slot 6: `previous_balance` 10,000, `purchases` 0, `purchase_count` 0, `payments` 0, `late_fee` 0, `new_balance` 10,000, `closing_day` 21,224 (10 Feb), `cut_day` 21,229 (15 Feb), `due_day` 21,279 (5 Apr), `minimum_due` 2,500, `flags` 0.

The opening day is the 5th, `21,188 − 21,184 + 2 = 6`. The step closes 5 January to 14 February, and both cycle days come after the opening day. The account has what one opened before the year would have after such a gap: both statements, one due day, and at least 21 days to pay. The due day is the first 5th that is at least `21,229 + 21 = 21,250`, 7 March.

## R1: requests before the opening

Run: `R = 18`.

| Record at | Record | Outcome at intake |
|---|---|---|
| 9 Jan 10:00 | `AUTH_DECIDE`, `AUTH_RECORD`: slot 9, 10,000 | declined, code 3 |
| 10 Jan 14:05 | `AUTH_DECIDE`, `AUTH_RECORD`: slot 10, 10,000 | declined, code 3 |
| 10 Jan 14:10 | `ACCOUNT_OPEN`: slot 1, limit 50,000, cycle day 20 | dropped |
| 10 Jan 14:15 | `AUTH_DECIDE`: slot 9, 10,000 | dropped |
| 10 Jan 14:16 | `AUTH_DECIDE`: slot 10, 10,000 | dropped |
| 10 Jan 14:20 | `AUTH_DECIDE`, `AUTH_RECORD`: slot 11, 10,000 | approved, emitted |

| After the TICK | Slot | `opening_day` | `cycles_closed` | `posted_balance` | `cycle_purchases` | `cycle_payments` | `past_due` | `cycle_late_fee` | `open_to_buy` |
|---|---|---|---|---|---|---|---|---|---|
| 9 Jan 11:00 | 3 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 |
| 10 Jan 15:00 | 3 | 11 | 0 | 0 | 0 | 0 | 0 | 0 | 40,000 |

After the TICK of 10 Jan 15:00, slot 9 has `response` 3, `state` 3, `hold` 0.
After the TICK of 10 Jan 15:00, slot 10 has `response` 3, `state` 3, `hold` 0.
After the TICK of 10 Jan 15:00, slot 11 has `response` 1, `state` 1, `hold` 10,000.

A request is answered once. The opening changes no answer that was given before it, neither of an earlier window nor of its own. The next request is judged by the open account.

## R2: a clearing and a payment before the opening

Run: `R = 18`.

| Record at | Record | Outcome at intake |
|---|---|---|
| 3 Jan 10:00 | `CLEARING`, `part` 0, `more` 0: slot 9, 10,000 | dropped |
| 8 Jan 10:00 | `PAYMENT`: slot 3, number 0, 4,000 | dropped |
| 10 Jan 14:00 | `ACCOUNT_OPEN`: slot 1, limit 50,000, cycle day 20 | dropped |
| 10 Jan 14:20 | `AUTH_DECIDE`, `AUTH_RECORD`: slot 10, 44,001 | declined, code 2 |
| 10 Jan 14:30 | `AUTH_DECIDE`, `AUTH_RECORD`: slot 11, 44,000 | approved, emitted |

| After the TICK | Slot | `opening_day` | `cycles_closed` | `posted_balance` | `cycle_purchases` | `cycle_payments` | `past_due` | `cycle_late_fee` | `open_to_buy` |
|---|---|---|---|---|---|---|---|---|---|
| 3 Jan 11:00 | 3 | 0 | 0 | 10,000 | 10,000 | 0 | 0 | 0 | −10,000 |
| 8 Jan 11:00 | 3 | 0 | 0 | 6,000 | 10,000 | 4,000 | 0 | 0 | −6,000 |
| 10 Jan 15:00 | 3 | 11 | 0 | 6,000 | 10,000 | 4,000 | 0 | 0 | 0 |
| 21 Jan 00:00 | 3 | 11 | 1 | 6,000 | 0 | 0 | 0 | 0 | 44,000 |
| 16 Feb 00:00 | 3 | 11 | 1 | 8,500 | 0 | 0 | 1 | 2,500 | 41,500 |

After the TICK of 3 Jan 11:00, slot 9 has `response` 0, `state` 2, `flags` 1.

`statement(0, 0)`, slot 5: `previous_balance` 0, `purchases` 10,000, `purchase_count` 1, `payments` 4,000, `late_fee` 0, `new_balance` 6,000, `closing_day` 21,203 (20 Jan), `cut_day` 21,204 (21 Jan), `due_day` 21,229 (15 Feb), `minimum_due` 2,500, `flags` 0.

Both are booked at once and lost nowhere. At the opening the open-to-buy is `50,000 − 6,000 = 44,000`, so a request for one cent more is refused. The first statement shows the clearing of the 3rd and the payment of the 8th. No minimum was asked for before it, so the payment of 4,000 meets none, and the first due test counts only what is credited after the first statement.

## R3: the opening comes four times

Run: `R = 18`.

| Record at | Record | Outcome at intake |
|---|---|---|
| 10 Jan 14:00 | `ACCOUNT_OPEN`: slot 1, limit 50,000, cycle day 20 | dropped |
| 10 Jan 14:10 | `ACCOUNT_OPEN`: slot 1, limit 90,000, cycle day 12 | dropped |
| 10 Jan 14:20 | `AUTH_DECIDE`, `AUTH_RECORD`, `CLEARING`: slot 9, 10,000 | approved, emitted |
| 15 Jan 09:10 | `ACCOUNT_OPEN`: slot 1, limit 10,000, cycle day 17 | dropped |
| 26 Jan 09:10 | `ACCOUNT_OPEN`: slot 1, limit 20,000, cycle day 28 | dropped |

| After the TICK | Slot | `opening_day` | `cycles_closed` | `posted_balance` | `cycle_purchases` | `cycle_payments` | `past_due` | `cycle_late_fee` | `open_to_buy` |
|---|---|---|---|---|---|---|---|---|---|
| 10 Jan 15:00 | 3 | 11 | 0 | 10,000 | 10,000 | 0 | 0 | 0 | 40,000 |
| 15 Jan 10:00 | 3 | 11 | 0 | 10,000 | 10,000 | 0 | 0 | 0 | 40,000 |
| 18 Jan 00:00 | 3 | 11 | 0 | 10,000 | 10,000 | 0 | 0 | 0 | 40,000 |
| 21 Jan 00:00 | 3 | 11 | 1 | 10,000 | 0 | 0 | 0 | 0 | 40,000 |
| 29 Jan 00:00 | 3 | 11 | 1 | 10,000 | 0 | 0 | 0 | 0 | 40,000 |

After the TICK of 26 Jan 10:00, slot 1 has `status` 1, `cycle_day` 20, `credit_limit` 50,000, `stated_day` 11.

`statement(0, 0)`, slot 5: `previous_balance` 0, `purchases` 10,000, `purchase_count` 1, `payments` 0, `late_fee` 0, `new_balance` 10,000, `closing_day` 21,203 (20 Jan), `cut_day` 21,204 (21 Jan), `due_day` 21,229 (15 Feb), `minimum_due` 2,500, `flags` 0.

The first record opens the account. The others change nothing, whatever limit and cycle day they carry: in the same window, after a purchase, after the first statement.

## R4: a clearing, the opening and a payment in one window

Run: `R = 18`.

| Record at | Record | Outcome at intake |
|---|---|---|
| 10 Jan 14:05 | `CLEARING`, `part` 0, `more` 0: slot 9, 10,000 | dropped |
| 10 Jan 14:10 | `ACCOUNT_OPEN`: slot 1, limit 50,000, cycle day 10 | dropped |
| 10 Jan 14:20 | `PAYMENT`: slot 3, number 0, 3,000 | dropped |

| After the TICK | Slot | `opening_day` | `cycles_closed` | `posted_balance` | `cycle_purchases` | `cycle_payments` | `past_due` | `cycle_late_fee` | `open_to_buy` |
|---|---|---|---|---|---|---|---|---|---|
| 10 Jan 15:00 | 3 | 11 | 0 | 7,000 | 10,000 | 3,000 | 0 | 0 | 43,000 |
| 11 Jan 00:00 | 3 | 11 | 0 | 7,000 | 10,000 | 3,000 | 0 | 0 | 43,000 |
| 11 Feb 00:00 | 3 | 11 | 1 | 7,000 | 0 | 0 | 0 | 0 | 43,000 |

`statement(0, 0)`, slot 5: `previous_balance` 0, `purchases` 10,000, `purchase_count` 1, `payments` 3,000, `late_fee` 0, `new_balance` 7,000, `closing_day` 21,224 (10 Feb), `cut_day` 21,225 (11 Feb), `due_day` 21,248 (5 Mar), `minimum_due` 2,500, `flags` 0.

One step finds the account, posts the clearing and credits the payment. In which order the three records stand makes no difference to the table.

## R5: a restart between the opening and the step that finds it

Run: `R = 18`. The process ends after the CHECKPOINT of 10 Jan 14:30, and another one goes on.

| Record at | Record | Outcome at intake |
|---|---|---|
| 10 Jan 14:00 | `ACCOUNT_OPEN`: slot 1, limit 50,000, cycle day 10 | dropped |
| 10 Jan 14:20 | `AUTH_DECIDE`, `AUTH_RECORD`, `CLEARING`: slot 9, 10,000 | approved, emitted |
| 10 Jan 14:30 | `CHECKPOINT` | committed |

| After the TICK | Slot | `opening_day` | `cycles_closed` | `posted_balance` | `cycle_purchases` | `cycle_payments` | `past_due` | `cycle_late_fee` | `open_to_buy` |
|---|---|---|---|---|---|---|---|---|---|
| 10 Jan 15:00 | 3 | 11 | 0 | 10,000 | 10,000 | 0 | 0 | 0 | 40,000 |
| 11 Jan 00:00 | 3 | 11 | 0 | 10,000 | 10,000 | 0 | 0 | 0 | 40,000 |
| 11 Feb 00:00 | 3 | 11 | 1 | 10,000 | 0 | 0 | 0 | 0 | 40,000 |

At the CHECKPOINT of 10 Jan 14:30, slot 3 has `opening_day` 0, `posted_balance` 0.
At the CHECKPOINT of 10 Jan 14:30, slot 1 has `status` 1, `open_to_buy` 50,000, `holds_window` 10,000, `stated_day` 11.

The table of the savepoint shows an open account that no step has found, and the day that its message states. The next step finds it, in whatever process it runs.

## R6: a restart, then the opening again

Run: `R = 18`. The process ends after the CHECKPOINT of 11 Jan 00:00, and another one goes on.

| Record at | Record | Outcome at intake |
|---|---|---|
| 10 Jan 14:00 | `ACCOUNT_OPEN`: slot 1, limit 50,000, cycle day 20 | dropped |
| 11 Jan 09:10 | `ACCOUNT_OPEN`: slot 1, limit 90,000, cycle day 12 | dropped |

| After the TICK | Slot | `opening_day` | `cycles_closed` | `posted_balance` | `cycle_purchases` | `cycle_payments` | `past_due` | `cycle_late_fee` | `open_to_buy` |
|---|---|---|---|---|---|---|---|---|---|
| 11 Jan 10:00 | 3 | 11 | 0 | 0 | 0 | 0 | 0 | 0 | 50,000 |
| 13 Jan 00:00 | 3 | 11 | 0 | 0 | 0 | 0 | 0 | 0 | 50,000 |
| 21 Jan 00:00 | 3 | 11 | 1 | 0 | 0 | 0 | 0 | 0 | 50,000 |

`statement(0, 0)`, slot 5: `previous_balance` 0, `purchases` 0, `purchase_count` 0, `payments` 0, `late_fee` 0, `new_balance` 0, `closing_day` 21,203 (20 Jan), `cut_day` 21,204 (21 Jan), `due_day` 21,229 (15 Feb), `minimum_due` 0, `flags` 0.

That the account is open, and since when, stands in its slots, so the new process knows the second record as a repeat.

## R7: an account that is never opened

Run: `R = 18`.

| Record at | Record | Outcome at intake |
|---|---|---|
| 3 Jan 10:00 | `CLEARING`, `part` 0, `more` 0: slot 9, 10,000 | dropped |
| 8 Jan 10:00 | `PAYMENT`: slot 3, number 0, 4,000 | dropped |

| After the TICK | Slot | `opening_day` | `cycles_closed` | `posted_balance` | `cycle_purchases` | `cycle_payments` | `past_due` | `cycle_late_fee` | `open_to_buy` |
|---|---|---|---|---|---|---|---|---|---|
| 9 Jan 00:00 | 3 | 0 | 0 | 6,000 | 10,000 | 4,000 | 0 | 0 | −6,000 |
| 1 Mar 00:00 | 3 | 0 | 0 | 6,000 | 10,000 | 4,000 | 0 | 0 | −6,000 |

After the TICK of 9 Jan 00:00, slot 1 has `status` 0, `stated_day` 0.

At the end, slot 5 is empty.
At the end, slot 6 is empty.

A posting does not open an account. It has no opening day, no statement and no due test.

## R8: a TICK that is ignored finds nothing

Run: `R = 18`. No TICK after 10 Jan 14:00 and before 12 Jan 00:00.

| Record at | Record | Outcome at intake |
|---|---|---|
| 10 Jan 14:10 | `ACCOUNT_OPEN`: slot 1, limit 50,000, cycle day 11 | dropped |
| 10 Jan 14:30 | `TICK`, stamped 9 Jan 00:00 | ignored |
| 10 Jan 14:40 | `CHECKPOINT` | committed |

| After the TICK | Slot | `opening_day` | `cycles_closed` | `posted_balance` | `cycle_purchases` | `cycle_payments` | `past_due` | `cycle_late_fee` | `open_to_buy` |
|---|---|---|---|---|---|---|---|---|---|
| 12 Jan 00:00 | 3 | 11 | 1 | 0 | 0 | 0 | 0 | 0 | 50,000 |
| 12 Feb 00:00 | 3 | 11 | 2 | 0 | 0 | 0 | 0 | 0 | 50,000 |

At the CHECKPOINT of 10 Jan 14:40, slot 3 has `opening_day` 0.
At the CHECKPOINT of 10 Jan 14:40, slot 0 has `ticks_ignored` 1.

`statement(0, 0)`, slot 5: `previous_balance` 0, `purchases` 0, `purchase_count` 0, `payments` 0, `late_fee` 0, `new_balance` 0, `closing_day` 21,194 (11 Jan), `cut_day` 21,195 (12 Jan), `due_day` 21,220 (6 Feb), `minimum_due` 0, `flags` 0.

The window that holds the opening ends with the next effective TICK, that of 12 January. It has the 10th and the 11th in it, and the message states the 10th. The finding step closes both days, and the 11th closes the first cycle.

## R9: requests before the opening use up the request limit

Run: `R = 18`.

| Record at | Record | Outcome at intake |
|---|---|---|
| 8 Jan 09:00 | `LIMIT_SET`: slot 1, 2 | dropped |
| 9 Jan 10:00 | `AUTH_DECIDE`, `AUTH_RECORD`: slot 9, 5,000 | declined, code 3 |
| 9 Jan 10:10 | `AUTH_DECIDE`, `AUTH_RECORD`: slot 10, 5,000 | declined, code 3 |
| 10 Jan 14:00 | `ACCOUNT_OPEN`: slot 1, limit 50,000, cycle day 20 | dropped |
| 10 Jan 14:20 | `AUTH_DECIDE`, `AUTH_RECORD`: slot 11, 5,000 | declined, code 5 |
| 21 Jan 09:00 | `AUTH_DECIDE`, `AUTH_RECORD`: slot 12, 5,000 | approved, emitted |

| After the TICK | Slot | `opening_day` | `cycles_closed` | `posted_balance` | `cycle_purchases` | `cycle_payments` | `past_due` | `cycle_late_fee` | `open_to_buy` |
|---|---|---|---|---|---|---|---|---|---|
| 10 Jan 15:00 | 3 | 11 | 0 | 0 | 0 | 0 | 0 | 0 | 50,000 |
| 21 Jan 10:00 | 3 | 11 | 1 | 0 | 0 | 0 | 0 | 0 | 45,000 |

After the TICK of 9 Jan 11:00, slot 1 has `status` 0, `cycle_requests` 2.
After the TICK of 10 Jan 15:00, slot 1 has `status` 1, `cycle_requests` 2.
After the TICK of 21 Jan 00:00, slot 1 has `cycle_requests` 0.

A limit can be set before the opening, and from then on every request counts, also a declined one. That is the rule of version 5, and neither the opening nor the finding step sets the count back. The first cycle close does.

## R10: a request to the wrong issuer around the opening

Run: `R = 18`.

| Record at | Record | Outcome at intake |
|---|---|---|
| 9 Jan 10:00 | `AUTH_DECIDE`, `AUTH_RECORD`, issuer 2: slot 9, 10,000 | declined, code 4 |
| 10 Jan 14:00 | `ACCOUNT_OPEN`: slot 1, limit 50,000, cycle day 20 | dropped |
| 10 Jan 14:10 | `AUTH_DECIDE`, `AUTH_RECORD`, issuer 2: slot 10, 10,000 | declined, code 4 |
| 10 Jan 14:20 | `AUTH_DECIDE`, `AUTH_RECORD`: slot 11, 10,000 | approved, emitted |

| After the TICK | Slot | `opening_day` | `cycles_closed` | `posted_balance` | `cycle_purchases` | `cycle_payments` | `past_due` | `cycle_late_fee` | `open_to_buy` |
|---|---|---|---|---|---|---|---|---|---|
| 10 Jan 15:00 | 3 | 11 | 0 | 0 | 0 | 0 | 0 | 0 | 40,000 |

After the TICK of 10 Jan 15:00, slot 9 has `response` 4, `state` 3, `hold` 0.
After the TICK of 10 Jan 15:00, slot 10 has `response` 4, `state` 3, `hold` 0.
After the TICK of 10 Jan 15:00, slot 11 has `response` 1, `state` 1, `hold` 10,000.

Account 0 belongs to issuer 1. The issuer is looked at first, whether the account is open or not and whether a step has found it or not.

## R11: the opening again between two requests of its window

Run: `R = 18`.

| Record at | Record | Outcome at intake |
|---|---|---|
| 10 Jan 14:00 | `ACCOUNT_OPEN`: slot 1, limit 50,000, cycle day 20 | dropped |
| 10 Jan 14:05 | `LIMIT_SET`: slot 1, 3 | dropped |
| 10 Jan 14:10 | `AUTH_DECIDE`, `AUTH_RECORD`: slot 9, 30,000 | approved, emitted |
| 10 Jan 14:20 | `ACCOUNT_OPEN`: slot 1, limit 40,000, cycle day 12 | dropped |
| 10 Jan 14:30 | `AUTH_DECIDE`, `AUTH_RECORD`: slot 10, 20,001 | declined, code 2 |
| 10 Jan 14:40 | `AUTH_DECIDE`, `AUTH_RECORD`: slot 11, 20,000 | approved, emitted |
| 10 Jan 14:50 | `AUTH_DECIDE`, `AUTH_RECORD`: slot 12, 1 | declined, code 5 |

| After the TICK | Slot | `opening_day` | `cycles_closed` | `posted_balance` | `cycle_purchases` | `cycle_payments` | `past_due` | `cycle_late_fee` | `open_to_buy` |
|---|---|---|---|---|---|---|---|---|---|
| 10 Jan 15:00 | 3 | 11 | 0 | 0 | 0 | 0 | 0 | 0 | 0 |

After the TICK of 10 Jan 15:00, slot 1 has `cycle_day` 20, `credit_limit` 50,000, `cycle_requests` 3.
After the TICK of 10 Jan 15:00, slot 10 has `response` 2, `state` 3, `hold` 0.

The second opening adds no limit, gives no hold back and starts no count again. After the first request `50,000 − 30,000 = 20,000` are left, a request for one cent more is refused, and the fourth request meets the limit of 3.

## R12: the opening again with an earlier day, before the account is found

Run: `R = 18`. No TICK after 9 Jan 23:00 and before 12 Jan 00:00.

| Record at | Record | Outcome at intake |
|---|---|---|
| 11 Jan 14:00 | `ACCOUNT_OPEN`: slot 1, limit 50,000, cycle day 10 | dropped |
| 11 Jan 14:10 | `ACCOUNT_OPEN`, stamped 9 Jan 14:00: slot 1, limit 50,000, cycle day 10 | dropped |

| After the TICK | Slot | `opening_day` | `cycles_closed` | `posted_balance` | `cycle_purchases` | `cycle_payments` | `past_due` | `cycle_late_fee` | `open_to_buy` |
|---|---|---|---|---|---|---|---|---|---|
| 12 Jan 00:00 | 3 | 12 | 0 | 0 | 0 | 0 | 0 | 0 | 50,000 |
| 11 Feb 00:00 | 3 | 12 | 1 | 0 | 0 | 0 | 0 | 0 | 50,000 |

After the TICK of 12 Jan 00:00, slot 1 has `stated_day` 12.

`statement(0, 0)`, slot 5: `previous_balance` 0, `purchases` 0, `purchase_count` 0, `payments` 0, `late_fee` 0, `new_balance` 0, `closing_day` 21,224 (10 Feb), `cut_day` 21,225 (11 Feb), `due_day` 21,248 (5 Mar), `minimum_due` 0, `flags` 0.

The first record opens the account and states its day. The second states an earlier one and changes nothing, as it would change neither limit nor cycle day.

## R13: a request limit across the step that finds the account

Run: `R = 18`. No TICK after 9 Jan 23:00 and before 12 Jan 00:00.

| Record at | Record | Outcome at intake |
|---|---|---|
| 9 Jan 23:20 | `ACCOUNT_OPEN`: slot 1, limit 50,000, cycle day 10 | dropped |
| 9 Jan 23:25 | `LIMIT_SET`: slot 1, 2 | dropped |
| 9 Jan 23:30 | `AUTH_DECIDE`, `AUTH_RECORD`: slot 9, 5,000 | approved, emitted |
| 11 Jan 10:00 | `AUTH_DECIDE`, `AUTH_RECORD`: slot 10, 5,000 | approved, emitted |
| 11 Jan 11:00 | `AUTH_DECIDE`, `AUTH_RECORD`: slot 11, 5,000 | declined, code 5 |
| 12 Jan 09:00 | `AUTH_DECIDE`, `AUTH_RECORD`: slot 12, 5,000 | approved, emitted |

| After the TICK | Slot | `opening_day` | `cycles_closed` | `posted_balance` | `cycle_purchases` | `cycle_payments` | `past_due` | `cycle_late_fee` | `open_to_buy` |
|---|---|---|---|---|---|---|---|---|---|
| 12 Jan 00:00 | 3 | 10 | 1 | 0 | 0 | 0 | 0 | 0 | 40,000 |
| 12 Jan 10:00 | 3 | 10 | 1 | 0 | 0 | 0 | 0 | 0 | 35,000 |

After the TICK of 12 Jan 00:00, slot 1 has `cycle_requests` 0.
After the TICK of 12 Jan 10:00, slot 1 has `cycle_requests` 1.

The finding step closes the 10th, after the opening day, and the count begins again, as after every cycle close. The request of the 11th was counted in the cycle before, since the close comes with the step and not with the midnight. An account that is older than the gap has the same count.

## P1: a hold of an account that is found late

Run: `R = 18`. No TICK after 9 Jan 23:00 and before 12 Jan 00:00.

| Record at | Record | Outcome at intake |
|---|---|---|
| 11 Jan 14:00 | `ACCOUNT_OPEN`: slot 1, limit 50,000, cycle day 28 | dropped |
| 11 Jan 14:20 | `AUTH_DECIDE`, `AUTH_RECORD`: slot 9, 10,000 | approved, emitted |

| After the TICK | Slot | `opening_day` | `cycles_closed` | `posted_balance` | `cycle_purchases` | `cycle_payments` | `past_due` | `cycle_late_fee` | `open_to_buy` |
|---|---|---|---|---|---|---|---|---|---|
| 12 Jan 00:00 | 3 | 12 | 0 | 0 | 0 | 0 | 0 | 0 | 40,000 |
| 18 Jan 00:00 | 3 | 12 | 0 | 0 | 0 | 0 | 0 | 0 | 40,000 |
| 19 Jan 00:00 | 3 | 12 | 0 | 0 | 0 | 0 | 0 | 0 | 50,000 |

After the TICK of 12 Jan 00:00, slot 9 has `state` 1, `hold` 10,000, `settled_s` 1,036,800.
After the TICK of 19 Jan 00:00, slot 9 has `state` 4, `hold` 0, `settled_s` 1,641,600.

The step that finds the account confirms the approval, at second `12 × 86,400 = 1,036,800`. The term counts from there, as for every hold, and ends at `1,036,800 + 604,800 = 1,641,600`. The opening day has no part in it.

## P2: a purchase in parts across the first statement, and one taken back before it

Run: `R = 18`.

| Record at | Record | Outcome at intake |
|---|---|---|
| 10 Jan 14:00 | `ACCOUNT_OPEN`: slot 1, limit 50,000, cycle day 12 | dropped |
| 10 Jan 14:20 | `AUTH_DECIDE`, `AUTH_RECORD`: slot 9, 30,000 | approved, emitted |
| 10 Jan 14:30 | `AUTH_DECIDE`, `AUTH_RECORD`: slot 10, 5,000 | approved, emitted |
| 10 Jan 16:20 | `REVERSAL`: slot 10, 5,000 | dropped |
| 11 Jan 09:20 | `CLEARING`, `part` 0, `more` 1: slot 9, 12,000 | dropped |
| 14 Jan 09:20 | `CLEARING`, `part` 1, `more` 0: slot 9, 18,000 | dropped |

| After the TICK | Slot | `opening_day` | `cycles_closed` | `posted_balance` | `cycle_purchases` | `cycle_payments` | `past_due` | `cycle_late_fee` | `open_to_buy` |
|---|---|---|---|---|---|---|---|---|---|
| 10 Jan 15:00 | 3 | 11 | 0 | 0 | 0 | 0 | 0 | 0 | 15,000 |
| 10 Jan 17:00 | 3 | 11 | 0 | 0 | 0 | 0 | 0 | 0 | 20,000 |
| 13 Jan 00:00 | 3 | 11 | 1 | 12,000 | 0 | 0 | 0 | 0 | 20,000 |
| 14 Jan 10:00 | 3 | 11 | 1 | 30,000 | 18,000 | 0 | 0 | 0 | 20,000 |
| 8 Feb 00:00 | 3 | 11 | 1 | 32,500 | 18,000 | 0 | 1 | 2,500 | 17,500 |

`statement(0, 0)`, slot 5: `previous_balance` 0, `purchases` 12,000, `purchase_count` 1, `payments` 0, `late_fee` 0, `new_balance` 12,000, `closing_day` 21,195 (12 Jan), `cut_day` 21,196 (13 Jan), `due_day` 21,221 (7 Feb), `minimum_due` 2,500, `flags` 0.
`statement(0, 1)`, slot 6: `previous_balance` 12,000, `purchases` 18,000, `purchase_count` 1, `payments` 0, `late_fee` 2,500, `new_balance` 32,500, `closing_day` 21,226 (12 Feb), `cut_day` 21,227 (13 Feb), `due_day` 21,250 (7 Mar), `minimum_due` 2,825, `flags` 3.

The first cycle has two days and shows the first part alone. The purchase that was taken back leaves no trace on it. The second minimum is `325 + 2,500 = 2,825`.

## P3: a year that changes from version 4 to 5 before the account opens

Run: `R = 5`. Version 4 applies the stream up to the CHECKPOINT of 8 Jan 00:00, version 5 the rest.

| Record at | Record | Outcome at intake |
|---|---|---|
| 10 Jan 14:00 | `ACCOUNT_OPEN`: slot 1, limit 50,000, cycle day 20 | dropped |
| 10 Jan 14:05 | `LIMIT_SET`: slot 1, 1 | dropped |
| 10 Jan 14:20 | `AUTH_DECIDE`, `AUTH_RECORD`: slot 9, 10,000 | approved, emitted |
| 10 Jan 14:30 | `AUTH_DECIDE`, `AUTH_RECORD`: slot 10, 5,000 | declined, code 5 |

| After the TICK | Slot | `opening_day` | `cycles_closed` | `posted_balance` | `cycle_purchases` | `cycle_payments` | `past_due` | `cycle_late_fee` | `open_to_buy` |
|---|---|---|---|---|---|---|---|---|---|
| 10 Jan 15:00 | 3 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 40,000 |
| 21 Jan 00:00 | 3 | 0 | 1 | 0 | 0 | 0 | 0 | 0 | 50,000 |

Outcome: every barrier and both outputs are those of the run that version 5 applies throughout.

An opening after the change is an opening like any other. No day is stored, since the run follows version 5, and its table keeps the bytes of both days at 0.

## P4: the same records in a run that stores the day

Run: `R = 18`.

| Record at | Record | Outcome at intake |
|---|---|---|
| 10 Jan 14:00 | `ACCOUNT_OPEN`: slot 1, limit 50,000, cycle day 20 | dropped |
| 10 Jan 14:05 | `LIMIT_SET`: slot 1, 1 | dropped |
| 10 Jan 14:20 | `AUTH_DECIDE`, `AUTH_RECORD`: slot 9, 10,000 | approved, emitted |
| 10 Jan 14:30 | `AUTH_DECIDE`, `AUTH_RECORD`: slot 10, 5,000 | declined, code 5 |

| After the TICK | Slot | `opening_day` | `cycles_closed` | `posted_balance` | `cycle_purchases` | `cycle_payments` | `past_due` | `cycle_late_fee` | `open_to_buy` |
|---|---|---|---|---|---|---|---|---|---|
| 10 Jan 15:00 | 3 | 11 | 0 | 0 | 0 | 0 | 0 | 0 | 40,000 |
| 21 Jan 00:00 | 3 | 11 | 1 | 0 | 0 | 0 | 0 | 0 | 50,000 |

No TICK is missing and the 10th is not the account's cycle day, so nothing differs from P3 but the two stored days.

## X1: accepted and refused run parameters

| `R` | `N` | `HOLD_DAYS` | Outcome |
|---|---|---|---|
| 18 | 4 | 7 | accepted |
| 18 | 2,047 | 7 | accepted |
| 18 | 2,048 | 7 | refused |
| 18 | 4 | 0 | refused |
| 17 | 4 | 7 | accepted |
| 19 | 4 | 7 | refused |

The bounds are those of version 17. The number 19 names no rules here.

## X2: a change into the stored day, which every program refuses

Run: `R = 18`. Version 17 applies the stream up to the CHECKPOINT of 10 Jan 00:00, version 18 the rest.

| Record at | Record | Outcome at intake |
|---|---|---|
| 31 Dec 23:00 | `ACCOUNT_OPEN`: slot 1, limit 50,000, cycle day 10 | dropped |
| 5 Jan 10:00 | `AUTH_DECIDE`, `AUTH_RECORD`, `CLEARING`: slot 9, 10,000 | approved, emitted |

| After the TICK | Slot | `opening_day` | `cycles_closed` | `posted_balance` | `cycle_purchases` | `cycle_payments` | `past_due` | `cycle_late_fee` | `open_to_buy` |
|---|---|---|---|---|---|---|---|---|---|
| 10 Jan 00:00 | 3 | 0 | 0 | 10,000 | 10,000 | 0 | 0 | 0 | 40,000 |
| 10 Jan 01:00 | 3 | 11 | 0 | 10,000 | 10,000 | 0 | 0 | 0 | 40,000 |
| 11 Jan 00:00 | 3 | 11 | 0 | 10,000 | 10,000 | 0 | 0 | 0 | 40,000 |
| 11 Feb 00:00 | 3 | 11 | 1 | 10,000 | 0 | 0 | 0 | 0 | 40,000 |

After the TICK of 11 Feb 00:00, slot 1 has `stated_day` 0.

`statement(0, 0)`, slot 5: `previous_balance` 0, `purchases` 10,000, `purchase_count` 1, `payments` 0, `late_fee` 0, `new_balance` 10,000, `closing_day` 21,224 (10 Feb), `cut_day` 21,225 (11 Feb), `due_day` 21,248 (5 Mar), `minimum_due` 2,500, `flags` 0.

Outcome: this is not the run that version 18 applies throughout, neither in its tables nor in its statements.

No program offers this run (`account-openings-design.md` §9). The example shows what it would do. The table of version 17 has 0 in both fields for an account that has been open for ten days. The first step of version 18 takes it for a new one. It finds no stated day, and the first day of its window is the 10th, which is the account's cycle day. The January statement is lost (compare X3).

## X3: the same records with the day stored throughout

Run: `R = 18`.

| Record at | Record | Outcome at intake |
|---|---|---|
| 31 Dec 23:00 | `ACCOUNT_OPEN`: slot 1, limit 50,000, cycle day 10 | dropped |
| 5 Jan 10:00 | `AUTH_DECIDE`, `AUTH_RECORD`, `CLEARING`: slot 9, 10,000 | approved, emitted |

| After the TICK | Slot | `opening_day` | `cycles_closed` | `posted_balance` | `cycle_purchases` | `cycle_payments` | `past_due` | `cycle_late_fee` | `open_to_buy` |
|---|---|---|---|---|---|---|---|---|---|
| 10 Jan 00:00 | 3 | 1 | 0 | 10,000 | 10,000 | 0 | 0 | 0 | 40,000 |
| 11 Jan 00:00 | 3 | 1 | 1 | 10,000 | 0 | 0 | 0 | 0 | 40,000 |
| 6 Feb 00:00 | 3 | 1 | 1 | 12,500 | 0 | 0 | 1 | 2,500 | 37,500 |

`statement(0, 0)`, slot 5: `previous_balance` 0, `purchases` 10,000, `purchase_count` 1, `payments` 0, `late_fee` 0, `new_balance` 10,000, `closing_day` 21,193 (10 Jan), `cut_day` 21,194 (11 Jan), `due_day` 21,219 (5 Feb), `minimum_due` 2,500, `flags` 0.

Version 17 gives the same table for these records but for `opening_day` and `stated_day`, which it holds at 0.
