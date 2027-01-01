# rules — Worked Examples of Credit Balances

Specs: `credit-balance-specs.md`. Design: `credit-balance-design.md`. CB1 to CB72 are runs with payouts and take-backs; CX1 to CX5 are bounds, refusals and neighbouring versions. Every value follows from the requirement lines; no example adds a rule.

**The run of every example**, unless its line "Run" says otherwise:

- `R = 14`, `A = 2`, `START_DAY = 21,184` (1 January 2028), `DAYS = 60`, `N = 4`, `F = 4`, `D = 0`, `I = 4`, `LATE_FEE_FIRST = 3,000`, `LATE_FEE_REPEAT = 4,100`, `HOLD_DAYS = 7`, `PAYOUT_DAYS = 5`, `PAYOUT_CYCLES = 6`.
- The slots of account 0 are AUTH 1, LEDGER 3, `statement(0, 0)` 5, `statement(0, 1)` 6, APPROVAL 9 to 12, REFUND 17 to 20 and PAYOUT 25 to 36: the request place 25, ten asked places 26 to 35 and one aged place 36. Those of account 1 are 2, 4, 7, 8, 13 to 16, 21 to 24 and 37 to 48. The table has 49 slots.
- Where `DAYS` is 121 there are four statements per account. Account 0 has them in slots 5 to 8, its APPROVAL slots are 13 to 16 and its request place is 29. With `PAYOUT_CYCLES` 2 its asked places are 30 to 50 and its aged places 51 and 52.
- `ACCOUNT_OPEN` for slot 1, limit 100,000, cycle day 1, interest rate 0, stamped 23:00 on the day before the range. Account 1 is never opened.
- One TICK at each full hour from `START_NS` to `END_NS`, with a CHECKPOINT after each one at 00:00. A record stands after every TICK stamped at or before the time in its row and before the next. It has that time as its stamp unless the row says "stamped".

**The calendar.** With cycle day 1 a cycle closes on the first of each month, in the step of the TICK at 00:00 on the second. The payment for `statement(0, 0)` is due on 24 January, tested by the TICK of 25 January 00:00. 1 January is day 21,184, 1 February day 21,215, 1 March day 21,244, 1 April day 21,275, 1 May day 21,305, 1 July day 21,366.

**How to read the tables.** Times are UTC, amounts cents. "Purchase" stands for three records with one time and one amount: `AUTH_DECIDE`, `AUTH_RECORD` and a `CLEARING` with `part` 0 and `more` 0. Every request reads the chip (`entry_mode` 1) and is neither an estimate nor an extending request. "Dropped" means accepted without output. The second table shows fields after the named TICK, or at the end of the run. `open_to_buy` stands in the AUTH slot of the account and is shown beside its LEDGER slot. `REFUND.marks` is the sum of 1 `OVER_REFUNDED`, 2 `NOT_POSTED`, 4 `AFTER_TEST`, 8 `TAKE_BACK_REFUSED` and 16 `PAID_SINCE`; `PAYOUT.marks` is 1 for `HELD_BACK`, and of `STATEMENT.flags` bit 0 is shown, `PAST_DUE`. `WORLD.recon_breaks` is 0 at the end of a run.

## CB1: a request, and the payout five days later

Run: `R = 14`.

| Record at | Record | Outcome at intake |
|---|---|---|
| 3 Jan 10:20 | `PAYMENT`: number 0, 10,000 | dropped |
| 3 Jan 12:20 | `PAYOUT_REQUEST`: slot 25 | dropped |

| After the TICK | Slot | Fields |
|---|---|---|
| 3 Jan 11:00 | 3 | `posted_balance` −10,000, `open_to_buy` 110,000, `cycle_payments` 10,000 |
| 3 Jan 13:00 | 25 | `legs` 1, `state` 1, `received_day` 21,186, `request_s` 303,600, `ended` 0 |
| 8 Jan 23:00 | 3 | `posted_balance` −10,000, `open_to_buy` 110,000 |
| 9 Jan 00:00 | 25 | `legs` 0, `request_s` 0, `state` 0, `received_day` 0, `ended` 1 |
| 9 Jan 00:00 | 27 | `state` 1, `marks` 0, `cycle` 1, `day` 21,191, `amount` 10,000 |
| 9 Jan 00:00 | 3 | `posted_balance` 0, `open_to_buy` 100,000, `cycle_payments` 10,000, `cycle_purchases` 0 |
| end of the run | 6 | `previous_balance` 0, `purchases` 0, `payments` 10,000, `late_fee` 0, `new_balance` 0, `minimum_due` 0, `flags` 0 |

The window of the request ends on 3 January, day 21,186. The pay day is `21,186 + 5 = 21,191`, 8 January, which the step of 9 January 00:00 closes. The day is number `21,191 − 21,184 = 7` of the run, and 7 divided by 6 gives place 1: slot `26 + 1 = 27`. The payout is no purchase and takes nothing off the payments. The statement of 1 February adds it: `0 + 0 + 10,000 − 10,000 = 0`.

## CB2: stamped before midnight, settled before midnight

Run: `R = 14`.

| Record at | Record | Outcome at intake |
|---|---|---|
| 3 Jan 10:20 | `PAYMENT`: number 0, 10,000 | dropped |
| 3 Jan 23:50 | `PAYOUT_REQUEST`: slot 25 | dropped |

| After the TICK | Slot | Fields |
|---|---|---|
| 4 Jan 00:00 | 25 | `legs` 1, `state` 1, `received_day` 21,186, `request_s` 345,000 |
| 9 Jan 00:00 | 27 | `state` 1, `marks` 0, `cycle` 1, `day` 21,191, `amount` 10,000 |
| 9 Jan 00:00 | 25 | `legs` 0, `request_s` 0, `state` 0, `received_day` 0, `ended` 1 |

The step of 4 January 00:00 ends the window, and that window lies in 3 January: the day of a window is that of the last nanosecond before its TICK.

## CB3: stamped before midnight, settled after midnight

Run: `R = 14`.

| Record at | Record | Outcome at intake |
|---|---|---|
| 3 Jan 10:20 | `PAYMENT`: number 0, 10,000 | dropped |
| 4 Jan 00:20 | `PAYOUT_REQUEST`: slot 25, stamped 3 Jan 23:50 | dropped |

| After the TICK | Slot | Fields |
|---|---|---|
| 4 Jan 01:00 | 25 | `legs` 1, `state` 1, `received_day` 21,187, `request_s` 345,000 |
| 9 Jan 00:00 | 3 | `posted_balance` −10,000, `open_to_buy` 110,000 |
| 10 Jan 00:00 | 27 | `state` 1, `marks` 0, `cycle` 1, `day` 21,192, `amount` 10,000 |
| 10 Jan 00:00 | 25 | `legs` 0, `request_s` 0, `state` 0, `received_day` 0, `ended` 1 |

The record has the stamp of CB2 and stands behind the TICK of midnight. It is received on 4 January and paid one day later. The stamp is kept and decides nothing.

## CB4: a stamp of January that stands in February

Run: `R = 14`.

| Record at | Record | Outcome at intake |
|---|---|---|
| 3 Jan 10:20 | `PAYMENT`: number 0, 10,000 | dropped |
| 3 Feb 10:20 | `PAYOUT_REQUEST`: slot 25, stamped 1 Jan 12:00 | dropped |

| After the TICK | Slot | Fields |
|---|---|---|
| 3 Feb 11:00 | 25 | `legs` 1, `state` 1, `received_day` 21,217, `request_s` 129,600 |
| 9 Feb 00:00 | 32 | `state` 1, `marks` 0, `cycle` 2, `day` 21,222, `amount` 10,000 |
| 9 Feb 00:00 | 25 | `legs` 0, `request_s` 0, `state` 0, `received_day` 0, `ended` 1 |

Received on 3 February, day 21,217, and paid for `21,217 + 5 = 21,222`. By its stamp the pay day would have been 6 January, a month before the record came.

## CB5: a purchase between the request and the pay day

Run: `R = 14`.

| Record at | Record | Outcome at intake |
|---|---|---|
| 3 Jan 10:20 | `PAYMENT`: number 0, 10,000 | dropped |
| 3 Jan 12:20 | `PAYOUT_REQUEST`: slot 25 | dropped |
| 6 Jan 10:20 | purchase: slot 9, 4,000 | approved, emitted |

| After the TICK | Slot | Fields |
|---|---|---|
| 9 Jan 00:00 | 27 | `state` 1, `marks` 0, `cycle` 1, `day` 21,191, `amount` 6,000 |
| 9 Jan 00:00 | 3 | `posted_balance` 0, `open_to_buy` 100,000, `cycle_purchases` 4,000, `cycle_payments` 10,000 |
| end of the run | 6 | `previous_balance` 0, `purchases` 4,000, `payments` 10,000, `new_balance` 0, `minimum_due` 0 |

The credit of the pay day is paid, not that of the request: `10,000 − 4,000 = 6,000`. On the statement `0 + 4,000 + 6,000 − 10,000 = 0`.

## CB6: a purchase larger than the credit

Run: `R = 14`.

| Record at | Record | Outcome at intake |
|---|---|---|
| 3 Jan 10:20 | `PAYMENT`: number 0, 10,000 | dropped |
| 3 Jan 12:20 | `PAYOUT_REQUEST`: slot 25 | dropped |
| 6 Jan 10:20 | purchase: slot 9, 12,000 | approved, emitted |

| After the TICK | Slot | Fields |
|---|---|---|
| 9 Jan 00:00 | 27 | `state` 0, `amount` 0 |
| 9 Jan 00:00 | 25 | `legs` 0, `request_s` 0, `state` 0, `received_day` 0, `ended` 1 |
| 9 Jan 00:00 | 3 | `posted_balance` 2,000, `open_to_buy` 98,000 |
| end of the run | 6 | `purchases` 12,000, `payments` 10,000, `new_balance` 2,000, `minimum_due` 2,000 |

Nothing is in credit on the pay day. The request ends, and only `ended` says that there was one.

## CB7: more is paid in between

Run: `R = 14`.

| Record at | Record | Outcome at intake |
|---|---|---|
| 3 Jan 10:20 | `PAYMENT`: number 0, 10,000 | dropped |
| 3 Jan 12:20 | `PAYOUT_REQUEST`: slot 25 | dropped |
| 5 Jan 10:20 | `PAYMENT`: number 1, 3,000 | dropped |

| After the TICK | Slot | Fields |
|---|---|---|
| 9 Jan 00:00 | 27 | `state` 1, `marks` 0, `cycle` 1, `day` 21,191, `amount` 13,000 |
| 9 Jan 00:00 | 3 | `posted_balance` 0, `open_to_buy` 100,000, `cycle_payments` 13,000 |

The whole credit is asked for: `10,000 + 3,000 = 13,000`.

## CB8: a purchase in the window of the paying step

Run: `R = 14`.

| Record at | Record | Outcome at intake |
|---|---|---|
| 3 Jan 10:20 | `PAYMENT`: number 0, 10,000 | dropped |
| 3 Jan 12:20 | `PAYOUT_REQUEST`: slot 25 | dropped |
| 8 Jan 23:20 | purchase: slot 9, 4,000 | approved, emitted |

| After the TICK | Slot | Fields |
|---|---|---|
| 9 Jan 00:00 | 27 | `state` 1, `marks` 0, `cycle` 1, `day` 21,191, `amount` 6,000 |
| 9 Jan 00:00 | 3 | `posted_balance` 0, `open_to_buy` 100,000, `cycle_purchases` 4,000 |

The step posts first and pays afterwards.

## CB9: a purchase one window later

Run: `R = 14`.

| Record at | Record | Outcome at intake |
|---|---|---|
| 3 Jan 10:20 | `PAYMENT`: number 0, 10,000 | dropped |
| 3 Jan 12:20 | `PAYOUT_REQUEST`: slot 25 | dropped |
| 9 Jan 00:20 | purchase: slot 9, 4,000 | approved, emitted |

| After the TICK | Slot | Fields |
|---|---|---|
| 9 Jan 00:00 | 27 | `state` 1, `marks` 0, `cycle` 1, `day` 21,191, `amount` 10,000 |
| 9 Jan 01:00 | 3 | `posted_balance` 4,000, `open_to_buy` 96,000 |
| end of the run | 6 | `purchases` 4,000, `payments` 10,000, `new_balance` 4,000, `minimum_due` 2,500 |

Paid out in full, and then 4,000 are owed.

## CB10: approved purchases claim the credit

Run: `R = 14`.

| Record at | Record | Outcome at intake |
|---|---|---|
| 3 Jan 10:20 | `PAYMENT`: number 0, 5,000,000 | dropped |
| 3 Jan 12:20 | `PAYOUT_REQUEST`: slot 25 | dropped |
| 5 Jan 10:20 | `AUTH_DECIDE`, then `AUTH_RECORD`: slot 9, 5,000,000 | approved, emitted |
| 10 Jan 10:20 | `CLEARING`, `part` 0, `more` 0: slot 9, 5,000,000 | dropped |

| After the TICK | Slot | Fields |
|---|---|---|
| 5 Jan 11:00 | 3 | `posted_balance` −5,000,000, `open_to_buy` 100,000, `confirmed_holds` 5,000,000 |
| 9 Jan 00:00 | 27 | `state` 1, `marks` 1, `cycle` 1, `day` 21,191, `amount` 100,000 |
| 9 Jan 00:00 | 3 | `posted_balance` −4,900,000, `open_to_buy` 0, `confirmed_holds` 5,000,000 |
| 9 Jan 00:00 | 25 | `legs` 0, `request_s` 0, `state` 0, `received_day` 0, `ended` 1 |
| 10 Jan 11:00 | 3 | `posted_balance` 100,000, `open_to_buy` 0, `confirmed_holds` 0 |
| end of the run | 6 | `purchases` 5,000,000, `payments` 5,000,000, `new_balance` 100,000, `minimum_due` 2,500 |

The open-to-buy is `100,000 + 5,000,000 − 5,000,000 = 100,000`, less than the credit. So 100,000 are paid and 4,900,000 kept back, and the place says so with `HELD_BACK`. When the purchase is charged the account owes its limit and no more. A payout in full would leave 5,000,000 owed.

## CB11: holds within the limit keep nothing back

Run: `R = 14`.

| Record at | Record | Outcome at intake |
|---|---|---|
| 3 Jan 10:20 | `PAYMENT`: number 0, 50,000 | dropped |
| 3 Jan 12:20 | `PAYOUT_REQUEST`: slot 25 | dropped |
| 5 Jan 10:20 | `AUTH_DECIDE`, then `AUTH_RECORD`: slot 9, 20,000 | approved, emitted |

| After the TICK | Slot | Fields |
|---|---|---|
| 9 Jan 00:00 | 27 | `state` 1, `marks` 0, `cycle` 1, `day` 21,191, `amount` 50,000 |
| 9 Jan 00:00 | 3 | `posted_balance` 0, `open_to_buy` 80,000, `confirmed_holds` 20,000 |

The open-to-buy is `100,000 + 50,000 − 20,000 = 130,000`, more than the credit.

## CB12: the hold ends unused, and the cardholder asks again

Run: `R = 14`.

| Record at | Record | Outcome at intake |
|---|---|---|
| 3 Jan 10:20 | `PAYMENT`: number 0, 50,000 | dropped |
| 3 Jan 12:20 | `PAYOUT_REQUEST`: slot 25 | dropped |
| 5 Jan 10:20 | `AUTH_DECIDE`, then `AUTH_RECORD`: slot 9, 140,000 | approved, emitted |
| 20 Jan 10:20 | `PAYOUT_REQUEST`: slot 25 | dropped |

| After the TICK | Slot | Fields |
|---|---|---|
| 9 Jan 00:00 | 27 | `state` 1, `marks` 1, `cycle` 1, `day` 21,191, `amount` 10,000 |
| 9 Jan 00:00 | 3 | `posted_balance` −40,000, `open_to_buy` 0, `confirmed_holds` 140,000 |
| 13 Jan 00:00 | 3 | `posted_balance` −40,000, `open_to_buy` 140,000, `confirmed_holds` 0 |
| 26 Jan 00:00 | 30 | `state` 1, `marks` 0, `cycle` 1, `day` 21,208, `amount` 40,000 |
| 26 Jan 00:00 | 25 | `legs` 0, `request_s` 0, `state` 0, `received_day` 0, `ended` 2 |
| 26 Jan 00:00 | 3 | `posted_balance` 0, `open_to_buy` 100,000 |

`100,000 + 50,000 − 140,000 = 10,000` are paid. What was kept back stays in credit. The approval expires in the step of 13 January 00:00. The second request, received on 20 January, is paid for `21,203 + 5 = 21,208`: day 24 of the run, place 4, slot 30.

## CB13: holds of exactly the limit

Run: `R = 14`.

| Record at | Record | Outcome at intake |
|---|---|---|
| 3 Jan 10:20 | `PAYMENT`: number 0, 50,000 | dropped |
| 3 Jan 12:20 | `PAYOUT_REQUEST`: slot 25 | dropped |
| 5 Jan 10:20 | `AUTH_DECIDE`, then `AUTH_RECORD`: slot 9, 100,000 | approved, emitted |

| After the TICK | Slot | Fields |
|---|---|---|
| 9 Jan 00:00 | 27 | `state` 1, `marks` 0, `cycle` 1, `day` 21,191, `amount` 50,000 |
| 9 Jan 00:00 | 3 | `posted_balance` 0, `open_to_buy` 0, `confirmed_holds` 100,000 |

The open-to-buy is 50,000, as much as the credit: all of it is paid, and nothing was kept back.

## CB14: one cent more

Run: `R = 14`.

| Record at | Record | Outcome at intake |
|---|---|---|
| 3 Jan 10:20 | `PAYMENT`: number 0, 50,000 | dropped |
| 3 Jan 12:20 | `PAYOUT_REQUEST`: slot 25 | dropped |
| 5 Jan 10:20 | `AUTH_DECIDE`, then `AUTH_RECORD`: slot 9, 100,001 | approved, emitted |

| After the TICK | Slot | Fields |
|---|---|---|
| 9 Jan 00:00 | 27 | `state` 1, `marks` 1, `cycle` 1, `day` 21,191, `amount` 49,999 |
| 9 Jan 00:00 | 3 | `posted_balance` −1, `open_to_buy` 0 |

One cent is claimed beyond the limit and stays.

## CB15: holds of limit and credit together

Run: `R = 14`.

| Record at | Record | Outcome at intake |
|---|---|---|
| 3 Jan 10:20 | `PAYMENT`: number 0, 50,000 | dropped |
| 3 Jan 12:20 | `PAYOUT_REQUEST`: slot 25 | dropped |
| 5 Jan 10:20 | `AUTH_DECIDE`, then `AUTH_RECORD`: slot 9, 150,000 | approved, emitted |

| After the TICK | Slot | Fields |
|---|---|---|
| 9 Jan 00:00 | 27 | `state` 0, `amount` 0 |
| 9 Jan 00:00 | 25 | `legs` 0, `request_s` 0, `state` 0, `received_day` 0, `ended` 1 |
| 9 Jan 00:00 | 3 | `posted_balance` −50,000, `open_to_buy` 0, `confirmed_holds` 150,000 |

The open-to-buy is 0, so nothing is paid although 50,000 stand in credit. No field but `ended` shows it.

## CB16: a purchase that is charged after its hold has ended

Run: `R = 14`.

| Record at | Record | Outcome at intake |
|---|---|---|
| 1 Jan 10:20 | `PAYMENT`: number 0, 5,000,000 | dropped |
| 1 Jan 11:20 | `AUTH_DECIDE`, then `AUTH_RECORD`: slot 9, 5,000,000 | approved, emitted |
| 6 Jan 10:20 | `PAYOUT_REQUEST`: slot 25 | dropped |
| 15 Jan 10:20 | `CLEARING`, `part` 0, `more` 0: slot 9, 5,000,000 | dropped |

| After the TICK | Slot | Fields |
|---|---|---|
| 9 Jan 00:00 | 3 | `posted_balance` −5,000,000, `open_to_buy` 5,100,000, `confirmed_holds` 0 |
| 12 Jan 00:00 | 27 | `state` 1, `marks` 0, `cycle` 1, `day` 21,194, `amount` 5,000,000 |
| 12 Jan 00:00 | 3 | `posted_balance` 0, `open_to_buy` 100,000 |
| 15 Jan 11:00 | 3 | `posted_balance` 5,000,000, `open_to_buy` −4,900,000 |
| 15 Jan 11:00 | 9 | `state` 4, `flags` 4, `posted` 5,000,000 |
| end of the run | 5 | `payments` 5,000,000, `new_balance` −5,000,000 |
| end of the run | 6 | `previous_balance` −5,000,000, `purchases` 5,000,000, `payments` 0, `new_balance` 5,000,000, `minimum_due` 50,000 |

The hold is confirmed on 1 January 12:00 and expires in the step of 9 January 00:00. On the pay day, 11 January, no hold is open, and all is paid. The clearing of 15 January is posted in full, as version 4 has it. **The account owes fifty times its limit.** No rule of this version closes this.

## CB17: the hold is reversed, the refund taken back, the purchase charged all the same

Run: `R = 14`.

| Record at | Record | Outcome at intake |
|---|---|---|
| 3 Jan 10:20 | `REFUND`: slot 17, 5,000,000 for no purchase | dropped |
| 3 Jan 11:20 | `AUTH_DECIDE`, then `AUTH_RECORD`: slot 9, 5,000,000 | approved, emitted |
| 3 Jan 15:20 | `REVERSAL`: slot 9, 5,000,000 | dropped |
| 4 Jan 10:20 | `REFUND_TAKE_BACK`: slot 17, 5,000,000, reason 2 | dropped |
| 5 Jan 10:20 | `CLEARING`, `part` 0, `more` 0: slot 9, 5,000,000 | dropped |

| After the TICK | Slot | Fields |
|---|---|---|
| 3 Jan 16:00 | 3 | `posted_balance` −5,000,000, `open_to_buy` 5,100,000, `confirmed_holds` 0 |
| 4 Jan 11:00 | 17 | `state` 2, `marks` 0, `taken_back_day` 21,187 |
| 4 Jan 11:00 | 3 | `posted_balance` 0, `open_to_buy` 100,000 |
| 5 Jan 11:00 | 3 | `posted_balance` 5,000,000, `open_to_buy` −4,900,000 |
| 5 Jan 11:00 | 9 | `state` 5, `posted` 5,000,000 |

The take-back finds no hold and leaves the open-to-buy at 100,000, so it is accepted. The clearing comes after the end of its approval. It is the hole of CB16 without a payout and without waiting for a hold to run out.

## CB18: a duplicate is taken back

Run: `R = 14`.

| Record at | Record | Outcome at intake |
|---|---|---|
| 1 Jan 09:30 | purchase: slot 9, 60,000 | approved, emitted |
| 10 Jan 10:20 | `REFUND`: slot 17, 30,000 for slot 9 | dropped |
| 10 Jan 10:21 | `REFUND`: slot 18, 30,000 for slot 9 | dropped |
| 11 Jan 10:20 | `REFUND_TAKE_BACK`: slot 18, 30,000, reason 2 | dropped |

| After the TICK | Slot | Fields |
|---|---|---|
| 10 Jan 11:00 | 3 | `posted_balance` 0, `open_to_buy` 100,000 |
| 10 Jan 11:00 | 18 | `legs` 1, `state` 1, `credited_day` 21,193, `new_part` 0 |
| 11 Jan 11:00 | 18 | `legs` 3, `reason` 2, `take_back_s` 987,600, `take_back_amount` 30,000, `state` 2, `marks` 0, `credited_cycle` 1, `taken_back_cycle` 1, `credited_day` 21,193, `taken_back_day` 21,194 |
| 11 Jan 11:00 | 17 | `state` 1, `marks` 0 |
| 11 Jan 11:00 | 3 | `posted_balance` 30,000, `open_to_buy` 70,000, `cycle_purchases` 0 |
| 25 Jan 00:00 | 3 | `posted_balance` 30,000, `open_to_buy` 70,000, `past_due` 0, `cycle_late_fee` 0 |
| end of the run | 6 | `previous_balance` 60,000, `purchases` 0, `payments` 0, `late_fee` 0, `new_balance` 30,000, `minimum_due` 2,500, `flags` 0 |

The take-back is a debit and no purchase. On the statement `60,000 + 30,000 − 30,000 − 30,000 = 30,000`. The lower minimum stays: both refunds took their old part off the statement of 1 January, `60,000 − 30,000 − 30,000 = 0`, so nothing is required on 24 January although 30,000 are owed. The statement of 1 February asks for them.

## CB19: the last window for a take-back

Run: `R = 14`.

| Record at | Record | Outcome at intake |
|---|---|---|
| 10 Jan 10:20 | `REFUND`: slot 17, 30,000 for no purchase | dropped |
| 11 Jan 23:50 | `REFUND_TAKE_BACK`: slot 17, 30,000, reason 2 | dropped |

| After the TICK | Slot | Fields |
|---|---|---|
| 12 Jan 00:00 | 17 | `legs` 3, `state` 2, `marks` 0, `taken_back_day` 21,194 |
| 12 Jan 00:00 | 3 | `posted_balance` 0, `open_to_buy` 100,000 |

Credited on 10 January, day `21,184 + 9 = 21,193`. The window of the take-back ends on day 21,194, one day later.

## CB20: one window too late

Run: `R = 14`.

| Record at | Record | Outcome at intake |
|---|---|---|
| 10 Jan 10:20 | `REFUND`: slot 17, 30,000 for no purchase | dropped |
| 12 Jan 00:20 | `REFUND_TAKE_BACK`: slot 17, 30,000, reason 2, stamped 11 Jan 23:50 | dropped |

| After the TICK | Slot | Fields |
|---|---|---|
| 12 Jan 01:00 | 17 | `legs` 1, `reason` 2, `take_back_amount` 30,000, `state` 1, `marks` 8, `taken_back_day` 0, `taken_back_cycle` 0 |
| 12 Jan 01:00 | 3 | `posted_balance` −30,000, `open_to_buy` 130,000 |

The stamp is that of CB19, the window lies in 12 January. Refused and marked `TAKE_BACK_REFUSED`; the money stays with the cardholder. The slot keeps what the refused record said.

## CB21: a stamp of January on a record of February

Run: `R = 14`.

| Record at | Record | Outcome at intake |
|---|---|---|
| 10 Jan 10:20 | `REFUND`: slot 17, 30,000 for no purchase | dropped |
| 5 Feb 10:20 | `REFUND_TAKE_BACK`: slot 17, 30,000, reason 2, stamped 11 Jan 12:00 | dropped |

| After the TICK | Slot | Fields |
|---|---|---|
| 5 Feb 11:00 | 17 | `legs` 1, `state` 1, `marks` 8, `take_back_s` 993,600 |
| 5 Feb 11:00 | 3 | `posted_balance` −30,000, `open_to_buy` 130,000 |

By its stamp the take-back would be in time, 25 days after it was due.

## CB22: paid out, then taken back

Run: `R = 14`.

| Record at | Record | Outcome at intake |
|---|---|---|
| 3 Jan 12:20 | `PAYOUT_REQUEST`: slot 25 | dropped |
| 8 Jan 10:20 | `REFUND`: slot 17, 30,000 for no purchase | dropped |
| 9 Jan 10:20 | `REFUND_TAKE_BACK`: slot 17, 30,000, reason 2 | dropped |

| After the TICK | Slot | Fields |
|---|---|---|
| 9 Jan 00:00 | 27 | `state` 1, `marks` 0, `cycle` 1, `day` 21,191, `amount` 30,000 |
| 9 Jan 00:00 | 17 | `state` 1, `marks` 16 |
| 9 Jan 11:00 | 17 | `legs` 1, `state` 1, `marks` 24, `taken_back_day` 0 |
| 9 Jan 11:00 | 3 | `posted_balance` 0, `open_to_buy` 100,000 |

The payout marks every credited refund of the account with `PAID_SINCE`. The take-back comes on the day after the credit, whole and with a reason, and is refused for that mark. The merchant bears its mistake. `16 + 8 = 24`.

## CB23: the same, stopped between payout and take-back

Run: `R = 14`. The process ends after the CHECKPOINT of 9 Jan 00:00 and goes on from it.

| Record at | Record | Outcome at intake |
|---|---|---|
| 3 Jan 12:20 | `PAYOUT_REQUEST`: slot 25 | dropped |
| 8 Jan 10:20 | `REFUND`: slot 17, 30,000 for no purchase | dropped |
| 9 Jan 10:20 | `REFUND_TAKE_BACK`: slot 17, 30,000, reason 2 | dropped |

| After the TICK | Slot | Fields |
|---|---|---|
| 9 Jan 11:00 | 17 | `legs` 1, `state` 1, `marks` 24 |
| 9 Jan 11:00 | 3 | `posted_balance` 0, `open_to_buy` 100,000 |
| 9 Jan 11:00 | 27 | `state` 1, `marks` 0, `cycle` 1, `day` 21,191, `amount` 30,000 |

The mark stands in the image, so the next life refuses as well.

## CB24: taken back in the step that would pay

Run: `R = 14`.

| Record at | Record | Outcome at intake |
|---|---|---|
| 3 Jan 12:20 | `PAYOUT_REQUEST`: slot 25 | dropped |
| 8 Jan 10:20 | `REFUND`: slot 17, 30,000 for no purchase | dropped |
| 8 Jan 23:20 | `REFUND_TAKE_BACK`: slot 17, 30,000, reason 2 | dropped |

| After the TICK | Slot | Fields |
|---|---|---|
| 9 Jan 00:00 | 17 | `state` 2, `marks` 0, `taken_back_day` 21,191 |
| 9 Jan 00:00 | 27 | `state` 0, `amount` 0 |
| 9 Jan 00:00 | 25 | `legs` 0, `request_s` 0, `state` 0, `received_day` 0, `ended` 1 |
| 9 Jan 00:00 | 3 | `posted_balance` 0, `open_to_buy` 100,000 |

Take-backs come before the closed days. The payout finds no credit.

## CB25: the refund was spent

Run: `R = 14`.

| Record at | Record | Outcome at intake |
|---|---|---|
| 3 Jan 10:20 | `REFUND`: slot 17, 5,000,000 for no purchase | dropped |
| 3 Jan 12:20 | purchase: slot 9, 5,000,000 | approved, emitted |
| 4 Jan 10:20 | `REFUND_TAKE_BACK`: slot 17, 5,000,000, reason 2 | dropped |

| After the TICK | Slot | Fields |
|---|---|---|
| 3 Jan 13:00 | 3 | `posted_balance` 0, `open_to_buy` 100,000 |
| 4 Jan 11:00 | 17 | `legs` 1, `state` 1, `marks` 8 |
| 4 Jan 11:00 | 3 | `posted_balance` 0, `open_to_buy` 100,000 |

Afterwards the open-to-buy would be `100,000 − 5,000,000 = −4,900,000`. Refused.

## CB26: the refund is claimed by a hold

Run: `R = 14`.

| Record at | Record | Outcome at intake |
|---|---|---|
| 3 Jan 10:20 | `REFUND`: slot 17, 5,000,000 for no purchase | dropped |
| 3 Jan 12:20 | `AUTH_DECIDE`, then `AUTH_RECORD`: slot 9, 5,000,000 | approved, emitted |
| 4 Jan 10:20 | `REFUND_TAKE_BACK`: slot 17, 5,000,000, reason 2 | dropped |

| After the TICK | Slot | Fields |
|---|---|---|
| 4 Jan 11:00 | 17 | `legs` 1, `state` 1, `marks` 8 |
| 4 Jan 11:00 | 3 | `posted_balance` −5,000,000, `open_to_buy` 100,000, `confirmed_holds` 5,000,000 |

The holds count like charges.

## CB27: a take-back that ends on the limit

Run: `R = 14`.

| Record at | Record | Outcome at intake |
|---|---|---|
| 3 Jan 10:20 | `REFUND`: slot 17, 30,000 for no purchase | dropped |
| 3 Jan 12:20 | purchase: slot 9, 100,000 | approved, emitted |
| 4 Jan 10:20 | `REFUND_TAKE_BACK`: slot 17, 30,000, reason 2 | dropped |

| After the TICK | Slot | Fields |
|---|---|---|
| 4 Jan 11:00 | 17 | `state` 2, `marks` 0 |
| 4 Jan 11:00 | 3 | `posted_balance` 100,000, `open_to_buy` 0 |

`100,000 − 70,000 − 30,000 = 0`: allowed.

## CB28: one cent beyond the limit

Run: `R = 14`.

| Record at | Record | Outcome at intake |
|---|---|---|
| 3 Jan 10:20 | `REFUND`: slot 17, 30,000 for no purchase | dropped |
| 3 Jan 12:20 | purchase: slot 9, 100,001 | approved, emitted |
| 4 Jan 10:20 | `REFUND_TAKE_BACK`: slot 17, 30,000, reason 2 | dropped |

| After the TICK | Slot | Fields |
|---|---|---|
| 4 Jan 11:00 | 17 | `legs` 1, `state` 1, `marks` 8 |
| 4 Jan 11:00 | 3 | `posted_balance` 70,001, `open_to_buy` 29,999 |

`100,000 − 70,001 − 30,000 = −1`: refused, and the merchant is out 30,000.

## CB29: a wrong amount, then the right one

Run: `R = 14`.

| Record at | Record | Outcome at intake |
|---|---|---|
| 10 Jan 10:20 | `REFUND`: slot 17, 30,000 for no purchase | dropped |
| 11 Jan 10:20 | `REFUND_TAKE_BACK`: slot 17, 29,999, reason 2 | dropped |
| 11 Jan 12:20 | `REFUND_TAKE_BACK`: slot 17, 30,000, reason 3 | dropped |

| After the TICK | Slot | Fields |
|---|---|---|
| 11 Jan 11:00 | 17 | `legs` 1, `take_back_amount` 29,999, `state` 1, `marks` 8 |
| 11 Jan 13:00 | 17 | `legs` 3, `reason` 3, `take_back_amount` 30,000, `state` 2, `marks` 8, `taken_back_day` 21,194 |
| 11 Jan 13:00 | 3 | `posted_balance` 0, `open_to_buy` 100,000 |

Only the whole amount is taken back. After a refusal another record is judged like a first one. The mark of the refusal stays.

## CB30: two take-backs in one window

Run: `R = 14`.

| Record at | Record | Outcome at intake |
|---|---|---|
| 10 Jan 10:20 | `REFUND`: slot 17, 30,000 for no purchase | dropped |
| 11 Jan 10:20 | `REFUND_TAKE_BACK`: slot 17, 29,999, reason 2 | dropped |
| 11 Jan 10:40 | `REFUND_TAKE_BACK`: slot 17, 30,000, reason 2 | dropped |

| After the TICK | Slot | Fields |
|---|---|---|
| 11 Jan 11:00 | 17 | `legs` 1, `reason` 2, `take_back_amount` 29,999, `state` 1, `marks` 8 |
| 11 Jan 12:00 | 3 | `posted_balance` −30,000, `open_to_buy` 130,000 |

The first one waits, so the second changes nothing. The correction is lost and has to be sent again.

## CB31: reasons

Run: `R = 14`.

| Record at | Record | Outcome at intake |
|---|---|---|
| 10 Jan 10:20 | `REFUND`: slot 17, 1,000 for no purchase | dropped |
| 10 Jan 10:21 | `REFUND`: slot 18, 2,000 for no purchase | dropped |
| 10 Jan 10:22 | `REFUND`: slot 19, 3,000 for no purchase | dropped |
| 10 Jan 10:23 | `REFUND`: slot 20, 4,000 for no purchase | dropped |
| 10 Jan 12:20 | `REFUND_TAKE_BACK`: slot 17, 1,000, reason 0 | dropped |
| 10 Jan 12:21 | `REFUND_TAKE_BACK`: slot 18, 2,000, reason 1 | dropped |
| 10 Jan 12:22 | `REFUND_TAKE_BACK`: slot 19, 3,000, reason 3 | dropped |
| 10 Jan 12:23 | `REFUND_TAKE_BACK`: slot 20, 4,000, reason 4 | dropped |

| After the TICK | Slot | Fields |
|---|---|---|
| 10 Jan 13:00 | 17 | `state` 1, `marks` 8, `reason` 0 |
| 10 Jan 13:00 | 18 | `state` 2, `marks` 0, `reason` 1 |
| 10 Jan 13:00 | 19 | `state` 2, `marks` 0, `reason` 3 |
| 10 Jan 13:00 | 20 | `state` 1, `marks` 8, `reason` 4 |
| 10 Jan 13:00 | 3 | `posted_balance` −5,000, `open_to_buy` 105,000 |

Reasons 1 to 3 are known. `10,000 − 2,000 − 3,000 = 5,000` stay in credit.

## CB32: a take-back a window before its refund

Run: `R = 14`.

| Record at | Record | Outcome at intake |
|---|---|---|
| 10 Jan 10:20 | `REFUND_TAKE_BACK`: slot 17, 30,000, reason 2 | dropped |
| 2 Feb 10:20 | `REFUND`: slot 17, 30,000 for no purchase | dropped |

| After the TICK | Slot | Fields |
|---|---|---|
| 10 Jan 11:00 | 17 | `legs` 0, `reason` 2, `take_back_amount` 30,000, `refund_amount` 0, `state` 0, `marks` 8 |
| 10 Jan 11:00 | 3 | `posted_balance` 0, `open_to_buy` 100,000 |
| 2 Feb 11:00 | 17 | `legs` 1, `refund_amount` 30,000, `state` 1, `marks` 8, `credited_day` 21,216 |
| 2 Feb 11:00 | 3 | `posted_balance` −30,000, `open_to_buy` 130,000 |

There is nothing to take back, so it is refused. It does nothing to the honest refund that comes weeks later under the same number.

## CB33: the take-back first, in one window

Run: `R = 14`.

| Record at | Record | Outcome at intake |
|---|---|---|
| 10 Jan 10:20 | `REFUND_TAKE_BACK`: slot 17, 30,000, reason 2 | dropped |
| 10 Jan 10:40 | `REFUND`: slot 17, 30,000 for no purchase | dropped |

| After the TICK | Slot | Fields |
|---|---|---|
| 10 Jan 11:00 | 17 | `legs` 3, `refund_amount` 30,000, `state` 2, `marks` 0, `credited_cycle` 1, `taken_back_cycle` 1, `credited_day` 21,193, `taken_back_day` 21,193 |
| 10 Jan 11:00 | 3 | `posted_balance` 0, `open_to_buy` 100,000 |
| end of the run | 6 | `previous_balance` 0, `purchases` 0, `payments` 0, `new_balance` 0 |

The step credits first and judges afterwards, whichever came first. The statement shows both: `30,000 − 30,000 = 0`.

## CB34: the same record again, and the refund again

Run: `R = 14`.

| Record at | Record | Outcome at intake |
|---|---|---|
| 10 Jan 10:20 | `REFUND`: slot 17, 30,000 for no purchase | dropped |
| 10 Jan 12:20 | `REFUND_TAKE_BACK`: slot 17, 30,000, reason 2 | dropped |
| 10 Jan 14:20 | `REFUND_TAKE_BACK`: slot 17, 30,000, reason 2 | dropped |
| 10 Jan 14:40 | `REFUND`: slot 17, 30,000 for no purchase | dropped |

| After the TICK | Slot | Fields |
|---|---|---|
| 10 Jan 13:00 | 17 | `legs` 3, `state` 2, `take_back_s` 908,400 |
| 10 Jan 15:00 | 17 | `legs` 3, `state` 2, `marks` 0, `take_back_s` 908,400 |
| 10 Jan 15:00 | 3 | `posted_balance` 0, `open_to_buy` 100,000 |

An accepted take-back is the last word on its slot. The number of the refund is not free again.

## CB35: credited on the closing day, taken back on the next

Run: `R = 14`.

| Record at | Record | Outcome at intake |
|---|---|---|
| 10 Jan 10:20 | purchase: slot 9, 10,000 | approved, emitted |
| 1 Feb 10:20 | `REFUND`: slot 17, 8,000 for slot 9 | dropped |
| 2 Feb 10:20 | `REFUND_TAKE_BACK`: slot 17, 8,000, reason 2 | dropped |
| 20 Feb 10:20 | `PAYMENT`: number 0, 2,000 | dropped |

| After the TICK | Slot | Fields |
|---|---|---|
| 1 Feb 11:00 | 17 | `state` 1, `credited_cycle` 1, `new_part` 8,000 |
| 2 Feb 11:00 | 17 | `state` 2, `taken_back_cycle` 2, `taken_back_day` 21,216 |
| 2 Feb 11:00 | 3 | `posted_balance` 10,000, `open_to_buy` 90,000 |
| 25 Feb 00:00 | 3 | `posted_balance` 8,000, `open_to_buy` 92,000, `past_due` 0, `cycle_late_fee` 0, `cycle_payments` 2,000 |
| end of the run | 6 | `previous_balance` 0, `purchases` 10,000, `payments` 0, `new_balance` 2,000, `minimum_due` 2,000 |

Each of the two stands on the statement of its own cycle. That of 1 February is `0 + 10,000 − 8,000 = 2,000`, and 2,000 are what it asks for on 24 February. The 8,000 come back to the balance a day later and are first asked for by the next statement.

## CB36: whoever paid all that was left is safe

Run: `R = 14`.

| Record at | Record | Outcome at intake |
|---|---|---|
| 1 Jan 09:30 | purchase: slot 9, 10,000 | approved, emitted |
| 22 Jan 10:20 | `REFUND`: slot 17, 8,000 for slot 9 | dropped |
| 22 Jan 12:20 | `PAYMENT`: number 0, 2,000 | dropped |
| 23 Jan 10:20 | `REFUND_TAKE_BACK`: slot 17, 8,000, reason 2 | dropped |

| After the TICK | Slot | Fields |
|---|---|---|
| 22 Jan 13:00 | 3 | `posted_balance` 0, `open_to_buy` 100,000 |
| 23 Jan 11:00 | 17 | `state` 2 |
| 25 Jan 00:00 | 3 | `posted_balance` 8,000, `open_to_buy` 92,000, `past_due` 0, `cycle_late_fee` 0 |
| end of the run | 6 | `previous_balance` 10,000, `payments` 2,000, `late_fee` 0, `new_balance` 8,000, `minimum_due` 2,500, `flags` 0 |

Left of the statement were `10,000 − 8,000 = 2,000`, and they are paid. The take-back of the next day does not raise what is required again.

## CB37: one cent of what was left is missing

Run: `R = 14`.

| Record at | Record | Outcome at intake |
|---|---|---|
| 1 Jan 09:30 | purchase: slot 9, 10,000 | approved, emitted |
| 22 Jan 10:20 | `REFUND`: slot 17, 8,000 for slot 9 | dropped |
| 22 Jan 12:20 | `PAYMENT`: number 0, 1,999 | dropped |
| 23 Jan 10:20 | `REFUND_TAKE_BACK`: slot 17, 8,000, reason 2 | dropped |

| After the TICK | Slot | Fields |
|---|---|---|
| 25 Jan 00:00 | 3 | `posted_balance` 10,001, `open_to_buy` 89,999, `past_due` 1, `cycle_late_fee` 2,000 |
| end of the run | 6 | `previous_balance` 10,000, `payments` 1,999, `late_fee` 2,000, `new_balance` 10,001, `minimum_due` 2,500, `flags` 1 |

The fee is the lesser of 3,000 and the 2,000 that were required. `10,000 − 1,999 + 2,000 = 10,001`. The 1% and the fee are `100 + 2,000 = 2,100`, so the next minimum is 2,500.

## CB38: what a take-back gives back to an order in two parcels

Run: `R = 14`.

| Record at | Record | Outcome at intake |
|---|---|---|
| 1 Jan 09:30 | `AUTH_DECIDE`, then `AUTH_RECORD`: slot 9, 30,000 | approved, emitted |
| 1 Jan 10:20 | `CLEARING`, `part` 0, `more` 1: slot 9, 12,000 | dropped |
| 3 Jan 10:20 | `CLEARING`, `part` 1, `more` 0: slot 9, 18,000 | dropped |
| 10 Jan 10:20 | `REFUND`: slot 17, 12,000 for slot 9 | dropped |
| 11 Jan 10:20 | `REFUND_TAKE_BACK`: slot 17, 12,000, reason 2 | dropped |
| 15 Jan 10:20 | `REFUND`: slot 18, 12,000 for slot 9 | dropped |
| 16 Jan 10:20 | `REFUND`: slot 19, 18,000 for slot 9 | dropped |

| After the TICK | Slot | Fields |
|---|---|---|
| 3 Jan 11:00 | 9 | `posted` 30,000, `flags` 0 |
| 11 Jan 11:00 | 17 | `state` 2, `new_part` 0 |
| 11 Jan 11:00 | 3 | `posted_balance` 30,000, `open_to_buy` 70,000 |
| 15 Jan 11:00 | 18 | `state` 1, `marks` 0, `new_part` 0 |
| 16 Jan 11:00 | 19 | `state` 1, `marks` 0, `new_part` 18,000 |
| 16 Jan 11:00 | 3 | `posted_balance` 0, `open_to_buy` 100,000 |
| 25 Jan 00:00 | 3 | `posted_balance` 0, `open_to_buy` 100,000, `past_due` 0 |

The first refund took the oldest charge, the 12,000 of the statement. Taken back, it gives them back to that charge. So the refund of 15 January finds them open again and is old, and that of 16 January takes the 18,000 charged since. All three add up to `12,000 + 12,000 + 18,000 = 42,000`, more than the 30,000 posted, and none is marked, because the first no longer counts.

## CB39: a new part is free again, an old one stays old

Run: `R = 14`.

| Record at | Record | Outcome at intake |
|---|---|---|
| 1 Jan 09:30 | purchase: slot 9, 60,000 | approved, emitted |
| 5 Jan 10:20 | purchase: slot 10, 40,000 | approved, emitted |
| 10 Jan 10:20 | `REFUND`: slot 17, 40,000 for slot 10 | dropped |
| 10 Jan 12:20 | `REFUND`: slot 18, 40,000 for slot 10 | dropped |
| 11 Jan 10:20 | `REFUND_TAKE_BACK`: slot 17, 40,000, reason 2 | dropped |
| 12 Jan 10:20 | `REFUND`: slot 19, 1,000 for slot 10 | dropped |

| After the TICK | Slot | Fields |
|---|---|---|
| 10 Jan 11:00 | 17 | `state` 1, `marks` 0, `new_part` 40,000 |
| 10 Jan 13:00 | 18 | `state` 1, `marks` 1, `new_part` 0 |
| 11 Jan 11:00 | 17 | `state` 2, `new_part` 40,000 |
| 11 Jan 11:00 | 18 | `state` 1, `marks` 1, `new_part` 0 |
| 12 Jan 11:00 | 19 | `state` 1, `marks` 1, `new_part` 1,000 |
| 12 Jan 11:00 | 3 | `posted_balance` 59,000, `open_to_buy` 41,000, `cycle_purchases` 40,000 |

The second refund came when the first had used up the purchase, so it is old and `OVER_REFUNDED`. It stays so when the first is taken back. That goes on lowering the statement of 1 January by 40,000, in the cardholder's favour. The third finds the new money free: its new part is 1,000. `60,000 + 40,000 − 40,000 − 1,000 = 59,000`.

## CB40: credited on the due day, taken back after it

Run: `R = 14`.

| Record at | Record | Outcome at intake |
|---|---|---|
| 1 Jan 09:30 | purchase: slot 9, 60,000 | approved, emitted |
| 24 Jan 10:20 | `REFUND`: slot 17, 60,000 for slot 9 | dropped |
| 25 Jan 10:20 | `REFUND_TAKE_BACK`: slot 17, 60,000, reason 2 | dropped |

| After the TICK | Slot | Fields |
|---|---|---|
| 25 Jan 00:00 | 3 | `posted_balance` 0, `open_to_buy` 100,000, `past_due` 0, `cycle_late_fee` 0 |
| 25 Jan 11:00 | 17 | `state` 2 |
| 25 Jan 11:00 | 3 | `posted_balance` 60,000, `open_to_buy` 40,000, `past_due` 0, `cycle_late_fee` 0 |
| end of the run | 6 | `previous_balance` 60,000, `late_fee` 0, `new_balance` 60,000, `minimum_due` 2,500, `flags` 0 |

No minimum is asked for in this month, and the debt stays. A cardholder and a merchant who work together can repeat it each month.

## CB41: paid too much, paid out, and the due day after that

Run: `R = 14`.

| Record at | Record | Outcome at intake |
|---|---|---|
| 1 Jan 09:30 | purchase: slot 9, 10,000 | approved, emitted |
| 5 Jan 10:20 | `PAYMENT`: number 0, 60,000 | dropped |
| 5 Jan 12:20 | `PAYOUT_REQUEST`: slot 25 | dropped |

| After the TICK | Slot | Fields |
|---|---|---|
| 11 Jan 00:00 | 27 | `state` 1, `marks` 0, `cycle` 1, `day` 21,193, `amount` 50,000 |
| 11 Jan 00:00 | 3 | `posted_balance` 0, `open_to_buy` 100,000, `cycle_payments` 60,000 |
| 25 Jan 00:00 | 3 | `posted_balance` 0, `open_to_buy` 100,000, `past_due` 0, `cycle_late_fee` 0 |
| end of the run | 6 | `previous_balance` 10,000, `payments` 60,000, `late_fee` 0, `new_balance` 0, `minimum_due` 0, `flags` 0 |

The payout lowers no payment, so the minimum of 2,500 stays paid. `10,000 + 50,000 − 60,000 = 0`.

## CB42: a second request while one waits

Run: `R = 14`.

| Record at | Record | Outcome at intake |
|---|---|---|
| 3 Jan 10:20 | `PAYMENT`: number 0, 10,000 | dropped |
| 3 Jan 12:20 | `PAYOUT_REQUEST`: slot 25 | dropped |
| 5 Jan 10:20 | `PAYOUT_REQUEST`: slot 25 | dropped |

| After the TICK | Slot | Fields |
|---|---|---|
| 5 Jan 11:00 | 25 | `legs` 1, `state` 1, `received_day` 21,186, `request_s` 303,600, `ended` 0 |
| 9 Jan 00:00 | 27 | `state` 1, `marks` 0, `cycle` 1, `day` 21,191, `amount` 10,000 |
| 9 Jan 00:00 | 25 | `legs` 0, `request_s` 0, `state` 0, `received_day` 0, `ended` 1 |
| 11 Jan 00:00 | 25 | `legs` 0, `request_s` 0, `state` 0, `received_day` 0, `ended` 1 |

The second changes nothing. It is paid with the first, sooner than it would have been by itself.

## CB43: a request before there is a credit

Run: `R = 14`.

| Record at | Record | Outcome at intake |
|---|---|---|
| 3 Jan 12:20 | `PAYOUT_REQUEST`: slot 25 | dropped |
| 9 Jan 10:20 | `PAYMENT`: number 0, 10,000 | dropped |
| 10 Jan 10:20 | `PAYOUT_REQUEST`: slot 25 | dropped |

| After the TICK | Slot | Fields |
|---|---|---|
| 9 Jan 00:00 | 25 | `legs` 0, `request_s` 0, `state` 0, `received_day` 0, `ended` 1 |
| 9 Jan 11:00 | 3 | `posted_balance` −10,000, `open_to_buy` 110,000 |
| 16 Jan 00:00 | 25 | `legs` 0, `request_s` 0, `state` 0, `received_day` 0, `ended` 2 |
| 16 Jan 00:00 | 28 | `state` 1, `marks` 0, `cycle` 1, `day` 21,198, `amount` 10,000 |

The first request ends with nothing to pay, a few hours before the money comes. It is no standing order. The second is paid for `21,193 + 5 = 21,198`, day 14 of the run, place 2.

## CB44: a credit that comes after the pay day

Run: `R = 14`.

| Record at | Record | Outcome at intake |
|---|---|---|
| 3 Jan 10:20 | `PAYMENT`: number 0, 10,000 | dropped |
| 3 Jan 12:20 | `PAYOUT_REQUEST`: slot 25 | dropped |
| 10 Jan 10:20 | `REFUND`: slot 17, 5,000 for no purchase | dropped |

| After the TICK | Slot | Fields |
|---|---|---|
| 9 Jan 00:00 | 27 | `state` 1, `marks` 0, `cycle` 1, `day` 21,191, `amount` 10,000 |
| 9 Jan 00:00 | 25 | `legs` 0, `request_s` 0, `state` 0, `received_day` 0, `ended` 1 |
| 10 Jan 11:00 | 3 | `posted_balance` −5,000, `open_to_buy` 105,000 |
| 1 Feb 00:00 | 3 | `posted_balance` −5,000, `open_to_buy` 105,000 |
| 1 Feb 00:00 | 28 | `state` 0, `amount` 0 |

The seventh weekday after 3 January is 12 January. By then 5,000 are in credit again and are not paid, because the request ended on 8 January. The cardholder has to ask again.

## CB45: the pay day lies after the range

Run: `R = 14`.

| Record at | Record | Outcome at intake |
|---|---|---|
| 3 Jan 10:20 | `PAYMENT`: number 0, 10,000 | dropped |
| 27 Feb 10:20 | `PAYOUT_REQUEST`: slot 25 | dropped |

| After the TICK | Slot | Fields |
|---|---|---|
| 1 Mar 00:00 | 25 | `legs` 1, `state` 1, `received_day` 21,241, `ended` 0 |
| 1 Mar 00:00 | 3 | `posted_balance` −10,000, `open_to_buy` 110,000 |

The last day of the run is 29 February, day `21,244 − 1 = 21,243`, and the pay day `21,241 + 5 = 21,246`. The run ends before its answer.

## CB46: no TICK over the pay day

Run: `R = 14`. No TICK after 7 Jan 23:00 and before 12 Jan 05:00.

| Record at | Record | Outcome at intake |
|---|---|---|
| 3 Jan 10:20 | `PAYMENT`: number 0, 10,000 | dropped |
| 3 Jan 12:20 | `PAYOUT_REQUEST`: slot 25 | dropped |
| 10 Jan 10:20 | purchase: slot 9, 4,000 | approved, emitted |

| After the TICK | Slot | Fields |
|---|---|---|
| 12 Jan 05:00 | 27 | `state` 1, `marks` 0, `cycle` 1, `day` 21,191, `amount` 6,000 |
| 12 Jan 05:00 | 25 | `legs` 0, `request_s` 0, `state` 0, `received_day` 0, `ended` 1 |
| 12 Jan 05:00 | 3 | `posted_balance` 0, `open_to_buy` 100,000 |

The step of 12 January closes 7 to 11 January. The payout is made for 8 January, from the credit that this step finds, so the purchase of 10 January is taken off. It is four days late.

## CB47: one step credits a refund and pays for a day before it

Run: `R = 14`. No TICK after 5 Jan 23:00 and before 8 Jan 12:00.

| Record at | Record | Outcome at intake |
|---|---|---|
| 1 Jan 10:20 | `PAYOUT_REQUEST`: slot 25 | dropped |
| 8 Jan 10:20 | `REFUND`: slot 17, 30,000 for no purchase | dropped |
| 9 Jan 10:20 | `REFUND_TAKE_BACK`: slot 17, 30,000, reason 2 | dropped |

| After the TICK | Slot | Fields |
|---|---|---|
| 8 Jan 12:00 | 26 | `state` 1, `marks` 0, `cycle` 1, `day` 21,189, `amount` 30,000 |
| 8 Jan 12:00 | 17 | `state` 1, `marks` 16, `credited_day` 21,191 |
| 9 Jan 11:00 | 17 | `legs` 1, `state` 1, `marks` 24 |
| 9 Jan 11:00 | 3 | `posted_balance` 0, `open_to_buy` 100,000 |

The payout is made for 6 January, day 21,189, and pays money that is credited for 8 January, day 21,191. A comparison of the two days would say that the refund came after the payout and let it be taken back, with 30,000 owed. The mark does not.

## CB48: an account that is not open

Run: `R = 14`.

| Record at | Record | Outcome at intake |
|---|---|---|
| 3 Jan 10:20 | `REFUND`: slot 21, 30,000 for no purchase, account 1 | dropped |
| 3 Jan 12:20 | `PAYOUT_REQUEST`: slot 37, account 1 | dropped |

| After the TICK | Slot | Fields |
|---|---|---|
| 3 Jan 13:00 | 37 | `legs` 1, `state` 1, `received_day` 21,186 |
| 9 Jan 00:00 | 37 | `legs` 0, `request_s` 0, `state` 0, `received_day` 0, `ended` 1 |
| 9 Jan 00:00 | 39 | `state` 0, `amount` 0 |
| 9 Jan 00:00 | 4 | `posted_balance` −30,000 |

The refund is credited, as version 9 has it. Nobody is known to whom the money could go, so the request ends without a payout, and the credit stands.

## CB49: one cent

Run: `R = 14`.

| Record at | Record | Outcome at intake |
|---|---|---|
| 3 Jan 10:20 | `PAYMENT`: number 0, 1 | dropped |
| 3 Jan 12:20 | `PAYOUT_REQUEST`: slot 25 | dropped |

| After the TICK | Slot | Fields |
|---|---|---|
| 9 Jan 00:00 | 27 | `state` 1, `marks` 0, `cycle` 1, `day` 21,191, `amount` 1 |
| 9 Jan 00:00 | 3 | `posted_balance` 0, `open_to_buy` 100,000 |

There is no smallest payout.

## CB50: more than four bytes hold

Run: `R = 14`.

| Record at | Record | Outcome at intake |
|---|---|---|
| 3 Jan 10:20 | `PAYMENT`: numbers 0 to 42, 99,999,999 each | dropped |
| 3 Jan 12:20 | `PAYOUT_REQUEST`: slot 25 | dropped |

| After the TICK | Slot | Fields |
|---|---|---|
| 3 Jan 11:00 | 3 | `posted_balance` −4,299,999,957, `open_to_buy` 4,300,099,957 |
| 9 Jan 00:00 | 27 | `state` 1, `marks` 0, `cycle` 1, `day` 21,191, `amount` 4,299,999,957 |
| 9 Jan 00:00 | 3 | `posted_balance` 0, `open_to_buy` 100,000 |

`43 × 99,999,999 = 4,299,999,957`, above `2^32 = 4,294,967,296`.

## CB51: a request uses no place of the request limit

Run: `R = 14`.

| Record at | Record | Outcome at intake |
|---|---|---|
| 2 Jan 10:20 | `LIMIT_SET`: 1 | dropped |
| 3 Jan 10:20 | `PAYMENT`: number 0, 10,000 | dropped |
| 3 Jan 12:20 | `PAYOUT_REQUEST`: slot 25 | dropped |
| 4 Jan 10:20 | purchase: slot 9, 1,000 | approved, emitted |

| After the TICK | Slot | Fields |
|---|---|---|
| 4 Jan 11:00 | 1 | `cycle_requests` 1 |
| 9 Jan 00:00 | 27 | `state` 1, `marks` 0, `cycle` 1, `day` 21,191, `amount` 9,000 |

The limit counts authorization requests.

## CB52: a part of a purchase is charged after the payout

Run: `R = 14`.

| Record at | Record | Outcome at intake |
|---|---|---|
| 3 Jan 10:20 | `PAYMENT`: number 0, 50,000 | dropped |
| 3 Jan 12:20 | `PAYOUT_REQUEST`: slot 25 | dropped |
| 5 Jan 10:20 | `AUTH_DECIDE`, then `AUTH_RECORD`: slot 9, 140,000 | approved, emitted |
| 10 Jan 10:20 | `CLEARING`, `part` 0, `more` 1: slot 9, 60,000 | dropped |

| After the TICK | Slot | Fields |
|---|---|---|
| 9 Jan 00:00 | 27 | `state` 1, `marks` 1, `cycle` 1, `day` 21,191, `amount` 10,000 |
| 10 Jan 11:00 | 3 | `posted_balance` 20,000, `open_to_buy` 0, `confirmed_holds` 80,000 |

`−40,000 + 60,000 = 20,000` are owed and 80,000 stay on hold: together the limit.

## CB53: a reversal frees the credit before the pay day

Run: `R = 14`.

| Record at | Record | Outcome at intake |
|---|---|---|
| 3 Jan 10:20 | `PAYMENT`: number 0, 50,000 | dropped |
| 3 Jan 12:20 | `PAYOUT_REQUEST`: slot 25 | dropped |
| 5 Jan 10:20 | `AUTH_DECIDE`, then `AUTH_RECORD`: slot 9, 140,000 | approved, emitted |
| 7 Jan 10:20 | `REVERSAL`: slot 9, 140,000 | dropped |

| After the TICK | Slot | Fields |
|---|---|---|
| 6 Jan 00:00 | 3 | `confirmed_holds` 140,000, `open_to_buy` 10,000 |
| 9 Jan 00:00 | 27 | `state` 1, `marks` 0, `cycle` 1, `day` 21,191, `amount` 50,000 |
| 9 Jan 00:00 | 3 | `posted_balance` 0, `open_to_buy` 100,000, `confirmed_holds` 0 |

What counts is the hold on the pay day.

## CB54: stopped while the request waits

Run: `R = 14`. The process ends after the CHECKPOINT of 6 Jan 00:00 and goes on from it.

| Record at | Record | Outcome at intake |
|---|---|---|
| 3 Jan 10:20 | `PAYMENT`: number 0, 10,000 | dropped |
| 3 Jan 12:20 | `PAYOUT_REQUEST`: slot 25 | dropped |
| 6 Jan 10:20 | `PAYOUT_REQUEST`: slot 25 | dropped |

| After the TICK | Slot | Fields |
|---|---|---|
| 9 Jan 00:00 | 27 | `state` 1, `marks` 0, `cycle` 1, `day` 21,191, `amount` 10,000 |
| 9 Jan 00:00 | 25 | `legs` 0, `request_s` 0, `state` 0, `received_day` 0, `ended` 1 |
| 9 Jan 00:00 | 3 | `posted_balance` 0, `open_to_buy` 100,000 |

The waiting request and its day stand in the image. The copy of 6 January meets the same slot as before the stop.

## CB55: paid by the step that ends the window

Run: `R = 14`, `PAYOUT_DAYS = 0`.

| Record at | Record | Outcome at intake |
|---|---|---|
| 3 Jan 10:20 | `PAYMENT`: number 0, 10,000 | dropped |
| 3 Jan 12:20 | `PAYOUT_REQUEST`: slot 25 | dropped |

| After the TICK | Slot | Fields |
|---|---|---|
| 3 Jan 23:00 | 25 | `legs` 1, `state` 1, `received_day` 21,186 |
| 4 Jan 00:00 | 25 | `legs` 0, `request_s` 0, `state` 0, `received_day` 0, `ended` 1 |
| 4 Jan 00:00 | 28 | `state` 1, `marks` 0, `cycle` 1, `day` 21,186, `amount` 10,000 |

With no days to wait the pay day is the day received. Every day has a place of its own, and 3 January is day 2: slot `26 + 2 = 28`.

## CB56: a request from the evening before the range

Run: `R = 14`, `PAYOUT_DAYS = 0`.

| Record at | Record | Outcome at intake |
|---|---|---|
| 31 Dec 23:30 | `PAYOUT_REQUEST`: slot 25 | dropped |
| 1 Jan 10:20 | `PAYMENT`: number 0, 10,000 | dropped |

| After the TICK | Slot | Fields |
|---|---|---|
| 1 Jan 00:00 | 25 | `legs` 1, `state` 1, `received_day` 21,183, `request_s` 84,600 |
| 2 Jan 00:00 | 25 | `legs` 0, `request_s` 0, `state` 0, `received_day` 0, `ended` 1 |
| 2 Jan 00:00 | 26 | `state` 1, `marks` 0, `cycle` 0, `day` 21,184, `amount` 10,000 |
| end of the run | 5 | `payments` 10,000, `new_balance` 0 |

The TICK of 1 January 00:00 ends the window. It is received on 31 December, day `21,184 − 1 = 21,183`, which no step closes. The payout is made for the first closed day that is not before the pay day: 1 January. A rule that waits for the pay day itself would leave the request there for ever.

## CB57: six days

Run: `R = 14`, `PAYOUT_DAYS = 6`.

| Record at | Record | Outcome at intake |
|---|---|---|
| 3 Jan 10:20 | `PAYMENT`: number 0, 10,000 | dropped |
| 3 Jan 12:20 | `PAYOUT_REQUEST`: slot 25 | dropped |

| After the TICK | Slot | Fields |
|---|---|---|
| 9 Jan 00:00 | 3 | `posted_balance` −10,000, `open_to_buy` 110,000 |
| 10 Jan 00:00 | 27 | `state` 1, `marks` 0, `cycle` 1, `day` 21,192, `amount` 10,000 |
| 10 Jan 00:00 | 25 | `legs` 0, `request_s` 0, `state` 0, `received_day` 0, `ended` 1 |

The largest value. The step that pays stands at the end of the sixth day after 3 January. 9 January is day 8, and 8 divided by 7 gives place 1.

## CB58: two statements in credit

Run: `R = 14`, `DAYS = 121`, `PAYOUT_CYCLES = 2`.

| Record at | Record | Outcome at intake |
|---|---|---|
| 3 Jan 10:20 | `PAYMENT`: number 0, 10,000 | dropped |

| After the TICK | Slot | Fields |
|---|---|---|
| 2 Feb 00:00 | 3 | `posted_balance` −10,000, `open_to_buy` 110,000 |
| 2 Mar 00:00 | 52 | `state` 1, `marks` 0, `cycle` 2, `day` 21,244, `amount` 10,000 |
| 2 Mar 00:00 | 3 | `posted_balance` 0, `open_to_buy` 100,000 |
| 2 Mar 00:00 | 29 | `legs` 0, `request_s` 0, `state` 0, `received_day` 0, `ended` 0 |
| end of the run | 6 | `new_balance` −10,000 |
| end of the run | 7 | `previous_balance` −10,000, `purchases` 0, `payments` 0, `late_fee` 0, `new_balance` 0, `minimum_due` 0 |

The statement of 1 February is in credit, and so is the account at the close of 1 March. The close pays before it writes the statement, which shows `−10,000 + 10,000 = 0`. Cycle 2 divided by 2 is place 1 of the aged ones: slot `51 + 1 = 52`.

## CB59: one statement of exactly 0 starts the count again

Run: `R = 14`, `DAYS = 121`, `PAYOUT_CYCLES = 2`.

| Record at | Record | Outcome at intake |
|---|---|---|
| 3 Jan 10:20 | `PAYMENT`: number 0, 10,000 | dropped |
| 1 Mar 10:20 | purchase: slot 13, 10,000 | approved, emitted |
| 2 Mar 10:20 | `PAYMENT`: number 1, 5,000 | dropped |

| After the TICK | Slot | Fields |
|---|---|---|
| 2 Mar 00:00 | 52 | `state` 0, `amount` 0 |
| 2 Apr 00:00 | 52 | `state` 0, `amount` 0 |
| 30 Apr 23:00 | 3 | `posted_balance` −5,000, `open_to_buy` 105,000 |
| end of the run | 7 | `new_balance` 0 |
| end of the run | 8 | `new_balance` −5,000 |

At the close of 1 March nothing is in credit. That of 1 April has one statement in credit behind it and not two: the one before it shows 0.

## CB60: out of credit between two statements

Run: `R = 14`, `DAYS = 121`, `PAYOUT_CYCLES = 2`.

| Record at | Record | Outcome at intake |
|---|---|---|
| 3 Jan 10:20 | `PAYMENT`: number 0, 10,000 | dropped |
| 10 Feb 10:20 | purchase: slot 13, 12,000 | approved, emitted |
| 20 Feb 10:20 | `PAYMENT`: number 1, 10,000 | dropped |

| After the TICK | Slot | Fields |
|---|---|---|
| 10 Feb 11:00 | 3 | `posted_balance` 2,000, `open_to_buy` 98,000 |
| 2 Mar 00:00 | 52 | `state` 1, `marks` 0, `cycle` 2, `day` 21,244, `amount` 8,000 |

For ten days the account owed 2,000, and no statement shows it. The 8,000 are paid out after ten days in credit, earlier than the regulation asks.

## CB61: asked for and aged in one step

Run: `R = 14`, `DAYS = 121`, `PAYOUT_CYCLES = 2`.

| Record at | Record | Outcome at intake |
|---|---|---|
| 3 Jan 10:20 | `PAYMENT`: number 0, 10,000 | dropped |
| 25 Feb 10:20 | `PAYOUT_REQUEST`: slot 29 | dropped |

| After the TICK | Slot | Fields |
|---|---|---|
| 2 Mar 00:00 | 40 | `state` 1, `marks` 0, `cycle` 2, `day` 21,244, `amount` 10,000 |
| 2 Mar 00:00 | 52 | `state` 0, `amount` 0 |
| 2 Mar 00:00 | 29 | `legs` 0, `request_s` 0, `state` 0, `received_day` 0, `ended` 1 |
| 2 Mar 00:00 | 3 | `posted_balance` 0, `open_to_buy` 100,000 |
| end of the run | 7 | `previous_balance` −10,000, `new_balance` 0 |

The request comes first. The close finds nothing in credit and pays nothing. Day 60 of the run is place 10, slot 40.

## CB62: put off because of open purchases

Run: `R = 14`, `DAYS = 121`, `PAYOUT_CYCLES = 2`.

| Record at | Record | Outcome at intake |
|---|---|---|
| 3 Jan 10:20 | `PAYMENT`: number 0, 10,000 | dropped |
| 28 Feb 10:20 | `AUTH_DECIDE`, then `AUTH_RECORD`: slot 13, 100,001 | approved, emitted |

| After the TICK | Slot | Fields |
|---|---|---|
| 2 Mar 00:00 | 52 | `state` 0, `amount` 0 |
| 2 Mar 00:00 | 3 | `posted_balance` −10,000, `open_to_buy` 9,999, `confirmed_holds` 100,001 |
| 2 Apr 00:00 | 52 | `state` 1, `marks` 0, `cycle` 3, `day` 21,275, `amount` 10,000 |
| 2 Apr 00:00 | 3 | `posted_balance` 0, `open_to_buy` 100,000 |
| end of the run | 7 | `new_balance` −10,000 |
| end of the run | 8 | `previous_balance` −10,000, `new_balance` 0 |

The holds are one cent above the limit at the close of 1 March. A payout that nobody asked for is made in full or not at all, so it waits for the next close. The approval has expired by then.

## CB63: open purchases of exactly the limit

Run: `R = 14`, `DAYS = 121`, `PAYOUT_CYCLES = 2`.

| Record at | Record | Outcome at intake |
|---|---|---|
| 3 Jan 10:20 | `PAYMENT`: number 0, 10,000 | dropped |
| 28 Feb 10:20 | `AUTH_DECIDE`, then `AUTH_RECORD`: slot 13, 100,000 | approved, emitted |

| After the TICK | Slot | Fields |
|---|---|---|
| 2 Mar 00:00 | 52 | `state` 1, `marks` 0, `cycle` 2, `day` 21,244, `amount` 10,000 |
| 2 Mar 00:00 | 3 | `posted_balance` 0, `open_to_buy` 0, `confirmed_holds` 100,000 |

Paid: the open-to-buy ends at 0.

## CB64: the request is paid in part and the close waits

Run: `R = 14`, `DAYS = 121`, `PAYOUT_CYCLES = 2`.

| Record at | Record | Outcome at intake |
|---|---|---|
| 3 Jan 10:20 | `PAYMENT`: number 0, 50,000 | dropped |
| 25 Feb 10:20 | `PAYOUT_REQUEST`: slot 29 | dropped |
| 28 Feb 10:20 | `AUTH_DECIDE`, then `AUTH_RECORD`: slot 13, 120,000 | approved, emitted |

| After the TICK | Slot | Fields |
|---|---|---|
| 2 Mar 00:00 | 40 | `state` 1, `marks` 1, `cycle` 2, `day` 21,244, `amount` 30,000 |
| 2 Mar 00:00 | 52 | `state` 0, `amount` 0 |
| 2 Mar 00:00 | 3 | `posted_balance` −20,000, `open_to_buy` 0, `confirmed_holds` 120,000 |
| 2 Apr 00:00 | 52 | `state` 1, `marks` 0, `cycle` 3, `day` 21,275, `amount` 20,000 |
| end of the run | 7 | `previous_balance` −50,000, `new_balance` −20,000 |

Asked: `100,000 + 50,000 − 120,000 = 30,000`. The rest stands in credit at the close of the same day and is put off there, for the same holds. One close later they are gone.

## CB65: two payouts as close together as they can be

Run: `R = 14`, `DAYS = 152`, `PAYOUT_CYCLES = 2`.

| Record at | Record | Outcome at intake |
|---|---|---|
| 3 Jan 10:20 | `PAYMENT`: number 0, 10,000 | dropped |
| 2 Mar 10:20 | `PAYMENT`: number 1, 4,000 | dropped |

| After the TICK | Slot | Fields |
|---|---|---|
| 2 Mar 00:00 | 59 | `state` 1, `marks` 0, `cycle` 2, `day` 21,244, `amount` 10,000 |
| 2 Apr 00:00 | 60 | `state` 0, `amount` 0 |
| 2 May 00:00 | 60 | `state` 1, `marks` 0, `cycle` 4, `day` 21,305, `amount` 4,000 |
| 2 May 00:00 | 3 | `posted_balance` 0, `open_to_buy` 100,000 |

Closes 2 and 4 pay, close 3 has a statement of 0 behind it. They have the places 1 and 2.

## CB66: one step closes two cycles

Run: `R = 14`, `DAYS = 121`, `PAYOUT_CYCLES = 2`. No TICK after 28 Feb 23:00 and before 3 Apr 05:00.

| Record at | Record | Outcome at intake |
|---|---|---|
| 3 Jan 10:20 | `PAYMENT`: number 0, 10,000 | dropped |

| After the TICK | Slot | Fields |
|---|---|---|
| 3 Apr 05:00 | 52 | `state` 1, `marks` 0, `cycle` 2, `day` 21,244, `amount` 10,000 |
| 3 Apr 05:00 | 3 | `posted_balance` 0, `open_to_buy` 100,000 |
| 3 Apr 05:00 | 7 | `cut_day` 21,277, `new_balance` 0 |
| 3 Apr 05:00 | 8 | `cut_day` 21,277, `previous_balance` 0, `new_balance` 0 |

The payout is made for the first of the two closes, 1 March, by the step of 3 April. It is late by the days without a TICK.

## CB67: stopped before the close that pays

Run: `R = 14`, `DAYS = 121`, `PAYOUT_CYCLES = 2`. The process ends after the CHECKPOINT of 1 Mar 00:00 and goes on from it.

| Record at | Record | Outcome at intake |
|---|---|---|
| 3 Jan 10:20 | `PAYMENT`: number 0, 10,000 | dropped |

| After the TICK | Slot | Fields |
|---|---|---|
| 2 Mar 00:00 | 52 | `state` 1, `marks` 0, `cycle` 2, `day` 21,244, `amount` 10,000 |
| 2 Mar 00:00 | 3 | `posted_balance` 0, `open_to_buy` 100,000 |

The count is read from the statements in the image. Nothing else remembers it.

## CB68: a year with the default of six

Run: `R = 14`, `DAYS = 366`.

| Record at | Record | Outcome at intake |
|---|---|---|
| 10 Jan 10:20 | `PAYMENT`: number 0, 10,000 | dropped |

| After the TICK | Slot | Fields |
|---|---|---|
| 1 Jul 23:00 | 3 | `posted_balance` −10,000, `open_to_buy` 110,000 |
| 2 Jul 00:00 | 108 | `state` 1, `marks` 0, `cycle` 6, `day` 21,366, `amount` 10,000 |
| 2 Jul 00:00 | 3 | `posted_balance` 0, `open_to_buy` 100,000 |

The statements of 1 February to 1 June are in credit, five of them, and the close of 1 July is the sixth. That is 174 days after 10 January, both days counted, and nine days before six calendar months are over. Cycle 6 divided by 6 is place 1, slot `107 + 1 = 108`.

## CB69: no payout without a request

Run: `R = 14`, `DAYS = 121`, `PAYOUT_CYCLES = 0`.

| Record at | Record | Outcome at intake |
|---|---|---|
| 3 Jan 10:20 | `PAYMENT`: number 0, 10,000 | dropped |

| After the TICK | Slot | Fields |
|---|---|---|
| 30 Apr 23:00 | 3 | `posted_balance` −10,000, `open_to_buy` 110,000 |
| end of the run | 8 | `new_balance` −10,000 |

With `PAYOUT_CYCLES` 0 a credit stands until the cardholder asks.

## CB70: every hold reversed, a payout, and then the charges

Run: `R = 14`.

| Record at | Record | Outcome at intake |
|---|---|---|
| 3 Jan 10:20 | `PAYMENT`: number 0, 5,000,000 | dropped |
| 3 Jan 11:20 | `AUTH_DECIDE`, then `AUTH_RECORD`: slot 9, 5,100,000 | approved, emitted |
| 3 Jan 12:20 | `REVERSAL`: slot 9, 5,100,000 | dropped |
| 3 Jan 13:20 | `AUTH_DECIDE`, then `AUTH_RECORD`: slot 10, 5,100,000 | approved, emitted |
| 3 Jan 14:20 | `REVERSAL`: slot 10, 5,100,000 | dropped |
| 3 Jan 15:20 | `AUTH_DECIDE`, then `AUTH_RECORD`: slot 11, 5,100,000 | approved, emitted |
| 3 Jan 16:20 | `REVERSAL`: slot 11, 5,100,000 | dropped |
| 3 Jan 17:20 | `AUTH_DECIDE`, then `AUTH_RECORD`: slot 12, 5,100,000 | approved, emitted |
| 3 Jan 18:20 | `REVERSAL`: slot 12, 5,100,000 | dropped |
| 3 Jan 19:20 | `PAYOUT_REQUEST`: slot 25 | dropped |
| 9 Jan 10:20 | `CLEARING`, `part` 0, `more` 0: slot 9, 5,100,000 | dropped |
| 9 Jan 11:20 | `CLEARING`, `part` 0, `more` 0: slot 10, 5,100,000 | dropped |
| 9 Jan 12:20 | `CLEARING`, `part` 0, `more` 0: slot 11, 5,100,000 | dropped |
| 9 Jan 13:20 | `CLEARING`, `part` 0, `more` 0: slot 12, 5,100,000 | dropped |

| After the TICK | Slot | Fields |
|---|---|---|
| 3 Jan 12:00 | 3 | `open_to_buy` 0, `confirmed_holds` 5,100,000 |
| 3 Jan 14:00 | 3 | `open_to_buy` 0, `confirmed_holds` 5,100,000 |
| 3 Jan 16:00 | 3 | `open_to_buy` 0, `confirmed_holds` 5,100,000 |
| 3 Jan 18:00 | 3 | `posted_balance` −5,000,000, `open_to_buy` 0, `confirmed_holds` 5,100,000 |
| 3 Jan 19:00 | 3 | `posted_balance` −5,000,000, `open_to_buy` 5,100,000, `confirmed_holds` 0 |
| 9 Jan 00:00 | 27 | `state` 1, `marks` 0, `cycle` 1, `day` 21,191, `amount` 5,000,000 |
| 9 Jan 00:00 | 3 | `posted_balance` 0, `open_to_buy` 100,000 |
| 9 Jan 14:00 | 3 | `posted_balance` 20,400,000, `open_to_buy` −20,300,000 |
| end of the run | 6 | `previous_balance` 0, `purchases` 20,400,000, `payments` 5,000,000, `new_balance` 20,400,000 |

Each approval takes the limit and the credit, `100,000 + 5,000,000 = 5,100,000`, and its reversal gives the room back for the next. The account owes `4 × 5,100,000 = 20,400,000`, and 5,000,000 of that was paid out in cash. Without the request the credit pays for a part of the charges, and `20,400,000 − 5,000,000 = 15,400,000` are owed. It is the hole of CB17, once for each approval that the run allows.

## CB71: a payout marks a refund whose take-back was refused

Run: `R = 14`.

| Record at | Record | Outcome at intake |
|---|---|---|
| 3 Jan 12:20 | `PAYOUT_REQUEST`: slot 25 | dropped |
| 8 Jan 10:20 | `REFUND`: slot 17, 30,000 for no purchase | dropped |
| 8 Jan 12:20 | `REFUND_TAKE_BACK`: slot 17, 29,999, reason 2 | dropped |
| 9 Jan 10:20 | `REFUND_TAKE_BACK`: slot 17, 30,000, reason 2 | dropped |

| After the TICK | Slot | Fields |
|---|---|---|
| 8 Jan 13:00 | 17 | `legs` 1, `state` 1, `marks` 8 |
| 9 Jan 00:00 | 27 | `state` 1, `marks` 0, `day` 21,191, `amount` 30,000 |
| 9 Jan 00:00 | 17 | `state` 1, `marks` 24 |
| 9 Jan 11:00 | 17 | `legs` 1, `take_back_amount` 30,000, `state` 1, `marks` 24 |
| 9 Jan 11:00 | 3 | `posted_balance` 0, `open_to_buy` 100,000 |

The first take-back names a wrong amount and leaves `TAKE_BACK_REFUSED`. The payout sets `PAID_SINCE` beside it, `8 + 16 = 24`. The second take-back names the right amount on the day after the credit and leaves room enough, `100,000 − 30,000 = 70,000`. The mark alone refuses it.

## CB72: a payout beside a large hold

Run: `R = 14`.

| Record at | Record | Outcome at intake |
|---|---|---|
| 3 Jan 10:20 | `PAYMENT`: number 0, 20,000,000 | dropped |
| 3 Jan 11:20 | `AUTH_DECIDE`, then `AUTH_RECORD`: slot 9, 12,000,000 | approved, emitted |
| 3 Jan 12:20 | `PAYOUT_REQUEST`: slot 25 | dropped |
| 8 Jan 23:20 | purchase: slot 10, 50,000 | approved, emitted |

| After the TICK | Slot | Fields |
|---|---|---|
| 8 Jan 23:00 | 3 | `posted_balance` −20,000,000, `open_to_buy` 8,100,000, `confirmed_holds` 12,000,000 |
| 9 Jan 00:00 | 27 | `state` 1, `marks` 1, `day` 21,191, `amount` 8,050,000 |
| 9 Jan 00:00 | 3 | `posted_balance` −11,900,000, `open_to_buy` 0, `confirmed_holds` 12,000,000 |
| 11 Jan 00:00 | 3 | `posted_balance` −11,900,000, `open_to_buy` 12,000,000, `confirmed_holds` 0 |

The paying step books the purchase first and pays from the room that this leaves, `100,000 + 19,950,000 − 12,000,000 = 8,050,000`. The step before it wrote 8,100,000. The size of a hold plays no part in the rule.

## CX1: parameters and the number of slots

The other parameters are those of the common run, with the `DAYS` of the row. `C` is the number of statements per account, 2, 4, 5 and 12 for 60, 121, 152 and 366 days.

| `R` | `DAYS` | `PAYOUT_DAYS` | `PAYOUT_CYCLES` | PAYOUT slots per account | `slot_count` |
|---|---|---|---|---|---|
| 13 | 60 | 5 | 6 | 0 | 25 |
| 14 | 60 | 5 | 6 | 12 | 49 |
| 14 | 60 | 0 | 6 | 62 | 149 |
| 14 | 60 | 6 | 6 | 11 | 47 |
| 14 | 60 | 5 | 0 | 11 | 47 |
| 14 | 121 | 5 | 2 | 24 | 77 |
| 14 | 152 | 5 | 2 | 30 | 91 |
| 14 | 366 | 5 | 6 | 64 | 173 |
| 14 | 366 | 5 | 255 | 63 | 171 |
| 14 | 60 | 7 | 6 | refused | refused |
| 14 | 60 | 5 | 1 | refused | refused |
| 14 | 60 | 5 | 256 | refused | refused |

For the year: `1 + 366 / 6 + 12 / 6 = 1 + 61 + 2 = 64`, and `1 + 2 × (2 + 12 + 4 + 4) + 2 × 64 = 45 + 128 = 173`.

## CX2: records that become dead letters

Each row is one record, sent after the TICK of 3 January 10:00 of the common run to a table without a refund and without a request. Reason 11 is that of a payload that does not hold.

| Record | Outcome |
|---|---|
| `PAYOUT_REQUEST`: slot 25 | dropped |
| `PAYOUT_REQUEST`: slot 26 | dead letter, reason 11 |
| `PAYOUT_REQUEST`: slot 37 | dead letter, reason 11 |
| `PAYOUT_REQUEST`: slot 17 | dead letter, reason 11 |
| `PAYOUT_REQUEST`: slot 25, amount 0 | dead letter, reason 11 |
| `PAYOUT_REQUEST`: slot 25, amount 2 | dead letter, reason 11 |
| `PAYOUT_REQUEST`: slot 25, payload byte 4 set to 1 | dead letter, reason 11 |
| `PAYOUT_REQUEST`: slot 25, payload byte 63 set to 1 | dead letter, reason 11 |
| `REFUND_TAKE_BACK`: slot 17, 30,000, reason 2 | dropped |
| `REFUND_TAKE_BACK`: slot 17, 30,000, reason 0 | dropped |
| `REFUND_TAKE_BACK`: slot 21, 30,000, reason 2 | dead letter, reason 11 |
| `REFUND_TAKE_BACK`: slot 25, 30,000, reason 2 | dead letter, reason 11 |
| `REFUND_TAKE_BACK`: slot 17, 0, reason 2 | dead letter, reason 11 |
| `REFUND_TAKE_BACK`: slot 17, 100,000,000, reason 2 | dead letter, reason 11 |
| `REFUND_TAKE_BACK`: slot 17, 30,000, reason 2, payload byte 5 set to 1 | dead letter, reason 11 |

The payload names account slot 1 in every row, so slots 37 and 21, which belong to account 1, do not fit it. A reason that is not known is judged by the settlement step and not at intake: the merchant's slot then says that its take-back was refused.

## CX3: the same records below version 14

At `R = 13`, with 25 slots, both records with a slot below 25 are dead letters of reason 11, and a record for slot 25 is one for a slot that the table does not have.

| Record | Outcome |
|---|---|
| `PAYOUT_REQUEST`: slot 17 | dead letter, reason 11 |
| `REFUND_TAKE_BACK`: slot 17, 30,000, reason 2 | dead letter, reason 11 |

## CX4: version 14 beside version 13

The runs of the examples of `refunds-examples.md` that name `R = 9` and nothing else for a second life, played at `R = 13` and at `R = 14` with `D = 0` and `PAYOUT_CYCLES = 6`, each request reading the chip. None has a request, a take-back or six statements in credit. Every slot below the first PAYOUT slot has the bytes that it has at `R = 13`, every PAYOUT slot is zero, and egress and dead letters are the same, with one exception.

**The exception.** RX2 and RX5 each send a refund to the slot behind the last one of version 13. There it is a slot that the table does not have, and the host refuses it with reason 8. At version 14 it is a PAYOUT slot, and the refund does not fit it: reason 11. The record is a dead letter both times, and no slot changes.

## CX5: no change into version 14 in the middle of a year

A change of the rules version keeps the number of slots (`rules-design.md`, on changes at a CHECKPOINT). The common run has 25 slots at version 13 and 49 at version 14. The program that applies new rules therefore refuses the image, and no model is asked. A year that is to have version 14 begins with it.
