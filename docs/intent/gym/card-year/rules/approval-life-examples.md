Provisional: built on the draft's recommended option, except that a posted part or a partial reversal does not renew the term of a hold, where the draft has a posted part renew it (`approval-life-design.md` §9, question 7). Julian has not ruled.

# rules — Worked Examples for the Life of an Approval

Specs: `approval-life-specs.md`. Design: `approval-life-design.md`. L1 to L24 belong to expiry (version 4), P1 to P19 to clearing in parts, R1 to R19 to reversal (both version 5), X1 to X3 to refusals. Every value follows from the requirement lines; no example adds a rule.

**The run of every example**, unless its line "Run" says otherwise:

- `A = 2`, `START_DAY = 21,184` (1 January 2028), `DAYS = 31`, `N = 4`, `I = 4`, `HOLD_DAYS = 7`, `LATE_FEE_FIRST = 3,000`, `LATE_FEE_REPEAT = 4,100`. "Run" always names `R`.
- The slots of account 0 are AUTH 1, LEDGER 3, `statement(0, 0)` 5 and, for request numbers 0 to 3, APPROVAL 7 to 10. Where `DAYS` is 60 or 62 there are two statements per account, in slots 5 and 6, and the first APPROVAL slot is 9.
- `ACCOUNT_OPEN` for slot 1, limit 50,000, cycle day 28, stamped 23:00 on the day before the range. Account 1 is never opened.
- One TICK at each full hour from `START_NS` to `END_NS`, with a CHECKPOINT after each one at 00:00. A record stands after every TICK stamped at or before its own time and before the next.
- Every request goes to issuer 1. The two legs of a request have the same time and amount. There are no payments.

**How to read the tables.** Times are UTC, amounts cents. "Dropped" means accepted without output. The second table of an example shows the table after the named TICK: the approval's slot first, then LEDGER slot 3 from `posted_balance` to `cycle_purchase_count`, and `open_to_buy` of AUTH slot 1. In version 4, `legs`, `clearing_amount`, `parts` and `reversed_amount` are left out; the last two are 0 there. `flags` is the sum of 1 `NO_APPROVAL`, 2 `OVER_CLEARED` and 4 `AFTER_END`. `legs` is the sum of 1 request recorded, 2 a part taken, 4 a final part, 8 a second final part and 16 a reversal.

## L1: no clearing

Run: `R = 4`.

| Record at | Record | Outcome at intake |
|---|---|---|
| 1 Jan 09:30 | `AUTH_DECIDE`, then `AUTH_RECORD`: slot 7, 30,000 | approved, emitted |

| After the TICK | Slot | `state` | `response` | `hold` | `posted` | `flags` | `settled_s` | `posted_balance` | `confirmed_holds` | `cycle_purchases` | `cycle_purchase_count` | `open_to_buy` |
|---|---|---|---|---|---|---|---|---|---|---|---|---|
| 1 Jan 10:00 | 7 | 1 `OPEN` | 1 | 30,000 | 0 | 0 | 122,400 | 0 | 30,000 | 0 | 0 | 20,000 |
| 8 Jan 00:00 | 7 | 1 `OPEN` | 1 | 30,000 | 0 | 0 | 122,400 | 0 | 30,000 | 0 | 0 | 20,000 |
| 9 Jan 00:00 | 7 | 4 `EXPIRED` | 1 | 0 | 0 | 0 | 777,600 | 0 | 0 | 0 | 0 | 50,000 |

At 8 Jan 00:00 the hold is 6 days and 14 hours old, 10 hours short of its term. The expiry stands on the first day boundary after the term, not at the hour of the term.

## L2: confirmed at midnight

Run: `R = 4`.

| Record at | Record | Outcome at intake |
|---|---|---|
| 1 Jan 23:30 | `AUTH_DECIDE`, then `AUTH_RECORD`: slot 7, 30,000 | approved, emitted |

| After the TICK | Slot | `state` | `response` | `hold` | `posted` | `flags` | `settled_s` | `posted_balance` | `confirmed_holds` | `cycle_purchases` | `cycle_purchase_count` | `open_to_buy` |
|---|---|---|---|---|---|---|---|---|---|---|---|---|
| 2 Jan 00:00 | 7 | 1 `OPEN` | 1 | 30,000 | 0 | 0 | 172,800 | 0 | 30,000 | 0 | 0 | 20,000 |
| 8 Jan 00:00 | 7 | 1 `OPEN` | 1 | 30,000 | 0 | 0 | 172,800 | 0 | 30,000 | 0 | 0 | 20,000 |
| 8 Jan 23:00 | 7 | 1 `OPEN` | 1 | 30,000 | 0 | 0 | 172,800 | 0 | 30,000 | 0 | 0 | 20,000 |
| 9 Jan 00:00 | 7 | 4 `EXPIRED` | 1 | 0 | 0 | 0 | 777,600 | 0 | 0 | 0 | 0 | 50,000 |

The step of 9 Jan 00:00 is exactly 604,800 seconds after the one that confirmed. Equality expires.

## L3: confirmed one hour after midnight

Run: `R = 4`.

| Record at | Record | Outcome at intake |
|---|---|---|
| 2 Jan 00:30 | `AUTH_DECIDE`, then `AUTH_RECORD`: slot 7, 30,000 | approved, emitted |

| After the TICK | Slot | `state` | `response` | `hold` | `posted` | `flags` | `settled_s` | `posted_balance` | `confirmed_holds` | `cycle_purchases` | `cycle_purchase_count` | `open_to_buy` |
|---|---|---|---|---|---|---|---|---|---|---|---|---|
| 2 Jan 01:00 | 7 | 1 `OPEN` | 1 | 30,000 | 0 | 0 | 176,400 | 0 | 30,000 | 0 | 0 | 20,000 |
| 9 Jan 00:00 | 7 | 1 `OPEN` | 1 | 30,000 | 0 | 0 | 176,400 | 0 | 30,000 | 0 | 0 | 20,000 |
| 10 Jan 00:00 | 7 | 4 `EXPIRED` | 1 | 0 | 0 | 0 | 864,000 | 0 | 0 | 0 | 0 | 50,000 |

At 9 Jan 00:00 the hold is one hour short of its term and waits for the next day boundary, 23 hours past its term.

## L4: cleared in the last window before the expiry

Run: `R = 4`.

| Record at | Record | Outcome at intake |
|---|---|---|
| 1 Jan 09:30 | `AUTH_DECIDE`, then `AUTH_RECORD`: slot 7, 30,000 | approved, emitted |
| 8 Jan 23:30 | `CLEARING`: slot 7, 30,000 | dropped |

| After the TICK | Slot | `state` | `response` | `hold` | `posted` | `flags` | `settled_s` | `posted_balance` | `confirmed_holds` | `cycle_purchases` | `cycle_purchase_count` | `open_to_buy` |
|---|---|---|---|---|---|---|---|---|---|---|---|---|
| 8 Jan 23:00 | 7 | 1 `OPEN` | 1 | 30,000 | 0 | 0 | 122,400 | 0 | 30,000 | 0 | 0 | 20,000 |
| 9 Jan 00:00 | 7 | 2 `CLEARED` | 1 | 0 | 30,000 | 0 | 777,600 | 30,000 | 0 | 30,000 | 1 | 20,000 |

The step posts before it looks for expiries.

## L5: cleared in the first window after the expiry

Run: `R = 4`.

| Record at | Record | Outcome at intake |
|---|---|---|
| 1 Jan 09:30 | `AUTH_DECIDE`, then `AUTH_RECORD`: slot 7, 30,000 | approved, emitted |
| 9 Jan 00:30 | `CLEARING`: slot 7, 30,000 | dropped |

| After the TICK | Slot | `state` | `response` | `hold` | `posted` | `flags` | `settled_s` | `posted_balance` | `confirmed_holds` | `cycle_purchases` | `cycle_purchase_count` | `open_to_buy` |
|---|---|---|---|---|---|---|---|---|---|---|---|---|
| 9 Jan 00:00 | 7 | 4 `EXPIRED` | 1 | 0 | 0 | 0 | 777,600 | 0 | 0 | 0 | 0 | 50,000 |
| 9 Jan 01:00 | 7 | 4 `EXPIRED` | 1 | 0 | 30,000 | 4 | 781,200 | 30,000 | 0 | 30,000 | 1 | 20,000 |

## L6: the same clearing on both sides of the expiry

Run: `R = 4`.

| Record at | Record | Outcome at intake |
|---|---|---|
| 1 Jan 09:30 | `AUTH_DECIDE`, then `AUTH_RECORD`: slot 7, 30,000 | approved, emitted |
| 8 Jan 23:30 | `CLEARING`: slot 7, 30,000 | dropped |
| 9 Jan 00:30 | `CLEARING`: slot 7, 30,000 | dropped |

| After the TICK | Slot | `state` | `response` | `hold` | `posted` | `flags` | `settled_s` | `posted_balance` | `confirmed_holds` | `cycle_purchases` | `cycle_purchase_count` | `open_to_buy` |
|---|---|---|---|---|---|---|---|---|---|---|---|---|
| 9 Jan 00:00 | 7 | 2 `CLEARED` | 1 | 0 | 30,000 | 0 | 777,600 | 30,000 | 0 | 30,000 | 1 | 20,000 |
| 9 Jan 01:00 | 7 | 2 `CLEARED` | 1 | 0 | 30,000 | 0 | 777,600 | 30,000 | 0 | 30,000 | 1 | 20,000 |

## L7: a late clearing above the approved amount

Run: `R = 4`.

| Record at | Record | Outcome at intake |
|---|---|---|
| 1 Jan 09:30 | `AUTH_DECIDE`, then `AUTH_RECORD`: slot 7, 30,000 | approved, emitted |
| 9 Jan 00:30 | `CLEARING`: slot 7, 35,000 | dropped |

| After the TICK | Slot | `state` | `response` | `hold` | `posted` | `flags` | `settled_s` | `posted_balance` | `confirmed_holds` | `cycle_purchases` | `cycle_purchase_count` | `open_to_buy` |
|---|---|---|---|---|---|---|---|---|---|---|---|---|
| 9 Jan 01:00 | 7 | 4 `EXPIRED` | 1 | 0 | 35,000 | 6 | 781,200 | 35,000 | 0 | 35,000 | 1 | 15,000 |

`flags` 6 is `AFTER_END` and `OVER_CLEARED`.

## L8: a late clearing below the approved amount

Run: `R = 4`.

| Record at | Record | Outcome at intake |
|---|---|---|
| 1 Jan 09:30 | `AUTH_DECIDE`, then `AUTH_RECORD`: slot 7, 30,000 | approved, emitted |
| 20 Jan 12:30 | `CLEARING`: slot 7, 12,000 | dropped |

| After the TICK | Slot | `state` | `response` | `hold` | `posted` | `flags` | `settled_s` | `posted_balance` | `confirmed_holds` | `cycle_purchases` | `cycle_purchase_count` | `open_to_buy` |
|---|---|---|---|---|---|---|---|---|---|---|---|---|
| 20 Jan 13:00 | 7 | 4 `EXPIRED` | 1 | 0 | 12,000 | 4 | 1,774,800 | 12,000 | 0 | 12,000 | 1 | 38,000 |

## L9: no TICK across the expiry, with a clearing

Run: `R = 4`. No TICK after 7 Jan 12:00 and before 10 Jan 05:00.

| Record at | Record | Outcome at intake |
|---|---|---|
| 1 Jan 09:30 | `AUTH_DECIDE`, then `AUTH_RECORD`: slot 7, 30,000 | approved, emitted |
| 9 Jan 12:00 | `CLEARING`: slot 7, 30,000 | dropped |

| After the TICK | Slot | `state` | `response` | `hold` | `posted` | `flags` | `settled_s` | `posted_balance` | `confirmed_holds` | `cycle_purchases` | `cycle_purchase_count` | `open_to_buy` |
|---|---|---|---|---|---|---|---|---|---|---|---|---|
| 7 Jan 12:00 | 7 | 1 `OPEN` | 1 | 30,000 | 0 | 0 | 122,400 | 0 | 30,000 | 0 | 0 | 20,000 |
| 10 Jan 05:00 | 7 | 2 `CLEARED` | 1 | 0 | 30,000 | 0 | 882,000 | 30,000 | 0 | 30,000 | 1 | 20,000 |

The late step posts first, and a cleared approval has no hold left to expire.

## L10: no TICK across the expiry, without a clearing

Run: `R = 4`. No TICK after 7 Jan 12:00 and before 10 Jan 05:00.

| Record at | Record | Outcome at intake |
|---|---|---|
| 1 Jan 09:30 | `AUTH_DECIDE`, then `AUTH_RECORD`: slot 7, 30,000 | approved, emitted |

| After the TICK | Slot | `state` | `response` | `hold` | `posted` | `flags` | `settled_s` | `posted_balance` | `confirmed_holds` | `cycle_purchases` | `cycle_purchase_count` | `open_to_buy` |
|---|---|---|---|---|---|---|---|---|---|---|---|---|
| 7 Jan 12:00 | 7 | 1 `OPEN` | 1 | 30,000 | 0 | 0 | 122,400 | 0 | 30,000 | 0 | 0 | 20,000 |
| 10 Jan 05:00 | 7 | 4 `EXPIRED` | 1 | 0 | 0 | 0 | 882,000 | 0 | 0 | 0 | 0 | 50,000 |

The expiry carries the time of the step that found it.

## L11: a request that needs the held credit

Run: `R = 4`.

| Record at | Record | Outcome at intake |
|---|---|---|
| 1 Jan 09:30 | `AUTH_DECIDE`, then `AUTH_RECORD`: slot 7, 30,000 | approved, emitted |
| 8 Jan 23:30 | `AUTH_DECIDE`, then `AUTH_RECORD`: slot 8, 40,000 | declined, code 2 |
| 9 Jan 00:30 | `AUTH_DECIDE`, then `AUTH_RECORD`: slot 9, 40,000 | approved, emitted |

| After the TICK | Slot | `state` | `response` | `hold` | `posted` | `flags` | `settled_s` | `posted_balance` | `confirmed_holds` | `cycle_purchases` | `cycle_purchase_count` | `open_to_buy` |
|---|---|---|---|---|---|---|---|---|---|---|---|---|
| 9 Jan 00:00 | 7 | 4 `EXPIRED` | 1 | 0 | 0 | 0 | 777,600 | 0 | 0 | 0 | 0 | 50,000 |
| 9 Jan 00:00 | 8 | 3 `DECLINED` | 2 | 0 | 0 | 0 | 777,600 | 0 | 0 | 0 | 0 | 50,000 |
| 9 Jan 00:00 | 9 | 0 `PENDING` | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 50,000 |
| 9 Jan 01:00 | 7 | 4 `EXPIRED` | 1 | 0 | 0 | 0 | 777,600 | 0 | 40,000 | 0 | 0 | 10,000 |
| 9 Jan 01:00 | 8 | 3 `DECLINED` | 2 | 0 | 0 | 0 | 777,600 | 0 | 40,000 | 0 | 0 | 10,000 |
| 9 Jan 01:00 | 9 | 1 `OPEN` | 1 | 40,000 | 0 | 0 | 781,200 | 0 | 40,000 | 0 | 0 | 10,000 |

The request at 8 Jan 23:30 finds `open_to_buy` 20,000, the one at 9 Jan 00:30 finds 50,000.

## L12: a late clearing after the released credit was spent

Run: `R = 4`.

| Record at | Record | Outcome at intake |
|---|---|---|
| 1 Jan 09:30 | `AUTH_DECIDE`, then `AUTH_RECORD`: slot 7, 30,000 | approved, emitted |
| 9 Jan 00:30 | `AUTH_DECIDE`, then `AUTH_RECORD`: slot 8, 40,000 | approved, emitted |
| 9 Jan 12:30 | `CLEARING`: slot 8, 40,000 | dropped |
| 10 Jan 08:30 | `CLEARING`: slot 7, 30,000 | dropped |

| After the TICK | Slot | `state` | `response` | `hold` | `posted` | `flags` | `settled_s` | `posted_balance` | `confirmed_holds` | `cycle_purchases` | `cycle_purchase_count` | `open_to_buy` |
|---|---|---|---|---|---|---|---|---|---|---|---|---|
| 9 Jan 13:00 | 7 | 4 `EXPIRED` | 1 | 0 | 0 | 0 | 777,600 | 40,000 | 0 | 40,000 | 1 | 10,000 |
| 9 Jan 13:00 | 8 | 2 `CLEARED` | 1 | 0 | 40,000 | 0 | 824,400 | 40,000 | 0 | 40,000 | 1 | 10,000 |
| 10 Jan 09:00 | 7 | 4 `EXPIRED` | 1 | 0 | 30,000 | 4 | 896,400 | 70,000 | 0 | 70,000 | 2 | −20,000 |
| 10 Jan 09:00 | 8 | 2 `CLEARED` | 1 | 0 | 40,000 | 0 | 824,400 | 70,000 | 0 | 70,000 | 2 | −20,000 |

The account owes 70,000 against a limit of 50,000.

## L13: the record leg a window late

Run: `R = 4`.

| Record at | Record | Outcome at intake |
|---|---|---|
| 1 Jan 22:30 | `AUTH_DECIDE` alone: slot 7, 30,000 | approved, emitted |
| 2 Jan 00:10 | `AUTH_RECORD` alone: slot 7, 30,000 | dropped |

| After the TICK | Slot | `state` | `response` | `hold` | `posted` | `flags` | `settled_s` | `posted_balance` | `confirmed_holds` | `cycle_purchases` | `cycle_purchase_count` | `open_to_buy` |
|---|---|---|---|---|---|---|---|---|---|---|---|---|
| 1 Jan 23:00 | 7 | 0 `PENDING` | 1 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 50,000 |
| 2 Jan 01:00 | 7 | 1 `OPEN` | 1 | 30,000 | 0 | 0 | 176,400 | 0 | 30,000 | 0 | 0 | 20,000 |
| 9 Jan 00:00 | 7 | 1 `OPEN` | 1 | 30,000 | 0 | 0 | 176,400 | 0 | 30,000 | 0 | 0 | 20,000 |
| 10 Jan 00:00 | 7 | 4 `EXPIRED` | 1 | 0 | 0 | 0 | 864,000 | 0 | 0 | 0 | 0 | 50,000 |

`WORLD.recon_breaks` is 1 at the end of the run.

The term runs from the step that confirms, 2 Jan 01:00, not from the decision.

## L14: a declined request does not expire

Run: `R = 4`.

| Record at | Record | Outcome at intake |
|---|---|---|
| 1 Jan 09:30 | `AUTH_DECIDE`, then `AUTH_RECORD`: slot 7, 60,000 | declined, code 2 |

| After the TICK | Slot | `state` | `response` | `hold` | `posted` | `flags` | `settled_s` | `posted_balance` | `confirmed_holds` | `cycle_purchases` | `cycle_purchase_count` | `open_to_buy` |
|---|---|---|---|---|---|---|---|---|---|---|---|---|
| 1 Jan 10:00 | 7 | 3 `DECLINED` | 2 | 0 | 0 | 0 | 122,400 | 0 | 0 | 0 | 0 | 50,000 |
| 9 Jan 00:00 | 7 | 3 `DECLINED` | 2 | 0 | 0 | 0 | 122,400 | 0 | 0 | 0 | 0 | 50,000 |
| 20 Jan 00:00 | 7 | 3 `DECLINED` | 2 | 0 | 0 | 0 | 122,400 | 0 | 0 | 0 | 0 | 50,000 |

## L15: a decision whose record leg never comes

Run: `R = 4`.

| Record at | Record | Outcome at intake |
|---|---|---|
| 1 Jan 09:30 | `AUTH_DECIDE` alone: slot 7, 30,000 | approved, emitted |

| After the TICK | Slot | `state` | `response` | `hold` | `posted` | `flags` | `settled_s` | `posted_balance` | `confirmed_holds` | `cycle_purchases` | `cycle_purchase_count` | `open_to_buy` |
|---|---|---|---|---|---|---|---|---|---|---|---|---|
| 1 Jan 10:00 | 7 | 0 `PENDING` | 1 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 50,000 |
| 9 Jan 00:00 | 7 | 0 `PENDING` | 1 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 50,000 |
| 20 Jan 00:00 | 7 | 0 `PENDING` | 1 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 50,000 |

`WORLD.recon_breaks` is 1 at the end of the run.

No hold is ever created, so there is nothing to expire.

## L16: expiry in the step that closes the cycle

Run: `R = 4`, cycle day 8.

| Record at | Record | Outcome at intake |
|---|---|---|
| 1 Jan 09:30 | `AUTH_DECIDE`, then `AUTH_RECORD`: slot 7, 30,000 | approved, emitted |

| After the TICK | Slot | `state` | `response` | `hold` | `posted` | `flags` | `settled_s` | `posted_balance` | `confirmed_holds` | `cycle_purchases` | `cycle_purchase_count` | `open_to_buy` |
|---|---|---|---|---|---|---|---|---|---|---|---|---|
| 9 Jan 00:00 | 7 | 4 `EXPIRED` | 1 | 0 | 0 | 0 | 777,600 | 0 | 0 | 0 | 0 | 50,000 |

`statement(0, 0)`, slot 5: `previous_balance` 0, `purchases` 0, `purchase_count` 0, `payments` 0, `new_balance` 0, `minimum_due` 0, `late_fee` 0, `closing_day` 21,191, `cut_day` 21,192, `due_day` 21,217, `flags` 0.

The step of 9 Jan 00:00 expires the hold and closes 8 January, the cycle day. No field of the statement shows the expiry.

## L17: a late clearing on the statement

Run: `R = 4`.

| Record at | Record | Outcome at intake |
|---|---|---|
| 1 Jan 09:30 | `AUTH_DECIDE`, then `AUTH_RECORD`: slot 7, 30,000 | approved, emitted |
| 9 Jan 00:30 | `CLEARING`: slot 7, 30,000 | dropped |

| After the TICK | Slot | `state` | `response` | `hold` | `posted` | `flags` | `settled_s` | `posted_balance` | `confirmed_holds` | `cycle_purchases` | `cycle_purchase_count` | `open_to_buy` |
|---|---|---|---|---|---|---|---|---|---|---|---|---|
| 29 Jan 00:00 | 7 | 4 `EXPIRED` | 1 | 0 | 30,000 | 4 | 781,200 | 30,000 | 0 | 0 | 0 | 20,000 |

`statement(0, 0)`, slot 5: `previous_balance` 0, `purchases` 30,000, `purchase_count` 1, `payments` 0, `new_balance` 30,000, `minimum_due` 2,500, `late_fee` 0, `closing_day` 21,211, `cut_day` 21,212, `due_day` 21,237, `flags` 0.

The clearing is a purchase of the cycle in which it was posted.

## L18: a term that spans 29 February

Run: `R = 4`, `START_DAY = 21,215`, `DAYS = 60`.

| Record at | Record | Outcome at intake |
|---|---|---|
| 22 Feb 09:30 | `AUTH_DECIDE`, then `AUTH_RECORD`: slot 9, 30,000 | approved, emitted |

| After the TICK | Slot | `state` | `response` | `hold` | `posted` | `flags` | `settled_s` | `posted_balance` | `confirmed_holds` | `cycle_purchases` | `cycle_purchase_count` | `open_to_buy` |
|---|---|---|---|---|---|---|---|---|---|---|---|---|
| 22 Feb 10:00 | 9 | 1 `OPEN` | 1 | 30,000 | 0 | 0 | 1,936,800 | 0 | 30,000 | 0 | 0 | 20,000 |
| 29 Feb 00:00 | 9 | 1 `OPEN` | 1 | 30,000 | 0 | 0 | 1,936,800 | 0 | 30,000 | 0 | 0 | 20,000 |
| 1 Mar 00:00 | 9 | 4 `EXPIRED` | 1 | 0 | 0 | 0 | 2,592,000 | 0 | 0 | 0 | 0 | 50,000 |

Seven days from 22 Feb 10:00 end on 29 Feb 10:00. The next day boundary is 1 Mar 00:00.

## L19: a term that spans the end of the year

Run: `R = 4`, `START_DAY = 21,519`, `DAYS = 62`.

| Record at | Record | Outcome at intake |
|---|---|---|
| 24 Dec 23:30 | `AUTH_DECIDE`, then `AUTH_RECORD`: slot 9, 30,000 | approved, emitted |

| After the TICK | Slot | `state` | `response` | `hold` | `posted` | `flags` | `settled_s` | `posted_balance` | `confirmed_holds` | `cycle_purchases` | `cycle_purchase_count` | `open_to_buy` |
|---|---|---|---|---|---|---|---|---|---|---|---|---|
| 25 Dec 00:00 | 9 | 1 `OPEN` | 1 | 30,000 | 0 | 0 | 2,160,000 | 0 | 30,000 | 0 | 0 | 20,000 |
| 31 Dec 00:00 | 9 | 1 `OPEN` | 1 | 30,000 | 0 | 0 | 2,160,000 | 0 | 30,000 | 0 | 0 | 20,000 |
| 1 Jan 00:00 | 9 | 4 `EXPIRED` | 1 | 0 | 0 | 0 | 2,764,800 | 0 | 0 | 0 | 0 | 50,000 |

## L20: the shortest term

Run: `R = 4`, `HOLD_DAYS = 1`.

| Record at | Record | Outcome at intake |
|---|---|---|
| 1 Jan 09:30 | `AUTH_DECIDE`, then `AUTH_RECORD`: slot 7, 30,000 | approved, emitted |

| After the TICK | Slot | `state` | `response` | `hold` | `posted` | `flags` | `settled_s` | `posted_balance` | `confirmed_holds` | `cycle_purchases` | `cycle_purchase_count` | `open_to_buy` |
|---|---|---|---|---|---|---|---|---|---|---|---|---|
| 2 Jan 00:00 | 7 | 1 `OPEN` | 1 | 30,000 | 0 | 0 | 122,400 | 0 | 30,000 | 0 | 0 | 20,000 |
| 3 Jan 00:00 | 7 | 4 `EXPIRED` | 1 | 0 | 0 | 0 | 259,200 | 0 | 0 | 0 | 0 | 50,000 |

## L21: the same stream under version 3

Run: `R = 3`.

| Record at | Record | Outcome at intake |
|---|---|---|
| 1 Jan 09:30 | `AUTH_DECIDE`, then `AUTH_RECORD`: slot 7, 30,000 | approved, emitted |

| After the TICK | Slot | `state` | `response` | `hold` | `posted` | `flags` | `settled_s` | `posted_balance` | `confirmed_holds` | `cycle_purchases` | `cycle_purchase_count` | `open_to_buy` |
|---|---|---|---|---|---|---|---|---|---|---|---|---|
| 9 Jan 00:00 | 7 | 1 `OPEN` | 1 | 30,000 | 0 | 0 | 122,400 | 0 | 30,000 | 0 | 0 | 20,000 |
| 31 Jan 00:00 | 7 | 1 `OPEN` | 1 | 30,000 | 0 | 0 | 122,400 | 0 | 30,000 | 0 | 0 | 20,000 |

Version 3 has no term: the hold is kept to the end of the run.

## L22: the confirming step is not on a full second

Run: `R = 4`. The TICK of 2 Jan 00:00 is stamped 0.9 seconds later.

| Record at | Record | Outcome at intake |
|---|---|---|
| 1 Jan 23:30 | `AUTH_DECIDE`, then `AUTH_RECORD`: slot 7, 30,000 | approved, emitted |

| After the TICK | Slot | `state` | `response` | `hold` | `posted` | `flags` | `settled_s` | `posted_balance` | `confirmed_holds` | `cycle_purchases` | `cycle_purchase_count` | `open_to_buy` |
|---|---|---|---|---|---|---|---|---|---|---|---|---|
| 2 Jan 00:00 | 7 | 1 `OPEN` | 1 | 30,000 | 0 | 0 | 172,800 | 0 | 30,000 | 0 | 0 | 20,000 |
| 9 Jan 00:00 | 7 | 4 `EXPIRED` | 1 | 0 | 0 | 0 | 777,600 | 0 | 0 | 0 | 0 | 50,000 |

The term is counted on stored seconds, which are truncated. The stored seconds are 604,800 apart, although only 604,799.1 seconds passed.

## L23: no TICK for days after the request

Run: `R = 4`. No TICK after 1 Jan 09:00 and before 5 Jan 05:00.

| Record at | Record | Outcome at intake |
|---|---|---|
| 1 Jan 09:30 | `AUTH_DECIDE`, then `AUTH_RECORD`: slot 7, 30,000 | approved, emitted |

| After the TICK | Slot | `state` | `response` | `hold` | `posted` | `flags` | `settled_s` | `posted_balance` | `confirmed_holds` | `cycle_purchases` | `cycle_purchase_count` | `open_to_buy` |
|---|---|---|---|---|---|---|---|---|---|---|---|---|
| 5 Jan 05:00 | 7 | 1 `OPEN` | 1 | 30,000 | 0 | 0 | 450,000 | 0 | 30,000 | 0 | 0 | 20,000 |
| 9 Jan 00:00 | 7 | 1 `OPEN` | 1 | 30,000 | 0 | 0 | 450,000 | 0 | 30,000 | 0 | 0 | 20,000 |
| 12 Jan 00:00 | 7 | 1 `OPEN` | 1 | 30,000 | 0 | 0 | 450,000 | 0 | 30,000 | 0 | 0 | 20,000 |
| 13 Jan 00:00 | 7 | 4 `EXPIRED` | 1 | 0 | 0 | 0 | 1,123,200 | 0 | 0 | 0 | 0 | 50,000 |

The term runs from the step that confirms, 5 Jan 05:00, however old the request is. Counted from the request it would end at 9 Jan 00:00.

## L24: expiry at the last TICK of the range

Run: `R = 4`.

| Record at | Record | Outcome at intake |
|---|---|---|
| 24 Jan 09:30 | `AUTH_DECIDE`, then `AUTH_RECORD`: slot 7, 30,000 | approved, emitted |

| After the TICK | Slot | `state` | `response` | `hold` | `posted` | `flags` | `settled_s` | `posted_balance` | `confirmed_holds` | `cycle_purchases` | `cycle_purchase_count` | `open_to_buy` |
|---|---|---|---|---|---|---|---|---|---|---|---|---|
| 31 Jan 00:00 | 7 | 1 `OPEN` | 1 | 30,000 | 0 | 0 | 2,109,600 | 0 | 30,000 | 0 | 0 | 20,000 |
| 1 Feb 00:00 | 7 | 4 `EXPIRED` | 1 | 0 | 0 | 0 | 2,764,800 | 0 | 0 | 0 | 0 | 50,000 |

The TICK at `END_NS` closes 31 January and expires like any other.

## P1: two parts, in order

Run: `R = 5`.

| Record at | Record | Outcome at intake |
|---|---|---|
| 1 Jan 09:30 | `AUTH_DECIDE`, then `AUTH_RECORD`: slot 7, 30,000 | approved, emitted |
| 2 Jan 12:30 | `CLEARING`: slot 7, 12,000, `part` 0, `more` 1 | dropped |
| 4 Jan 12:30 | `CLEARING`: slot 7, 18,000, `part` 1, `more` 0 | dropped |

| After the TICK | Slot | `state` | `response` | `hold` | `posted` | `flags` | `settled_s` | `legs` | `clearing_amount` | `parts` | `reversed_amount` | `posted_balance` | `confirmed_holds` | `cycle_purchases` | `cycle_purchase_count` | `open_to_buy` |
|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|
| 2 Jan 13:00 | 7 | 1 `OPEN` | 1 | 18,000 | 12,000 | 0 | 122,400 | 3 | 12,000 | 0x1 | 0 | 12,000 | 18,000 | 12,000 | 1 | 20,000 |
| 4 Jan 13:00 | 7 | 2 `CLEARED` | 1 | 0 | 30,000 | 0 | 392,400 | 7 | 30,000 | 0x3 | 0 | 30,000 | 0 | 30,000 | 2 | 20,000 |

## P2: the final part first

Run: `R = 5`.

| Record at | Record | Outcome at intake |
|---|---|---|
| 1 Jan 09:30 | `AUTH_DECIDE`, then `AUTH_RECORD`: slot 7, 30,000 | approved, emitted |
| 2 Jan 12:30 | `CLEARING`: slot 7, 18,000, `part` 1, `more` 0 | dropped |
| 4 Jan 12:30 | `CLEARING`: slot 7, 12,000, `part` 0, `more` 1 | dropped |

| After the TICK | Slot | `state` | `response` | `hold` | `posted` | `flags` | `settled_s` | `legs` | `clearing_amount` | `parts` | `reversed_amount` | `posted_balance` | `confirmed_holds` | `cycle_purchases` | `cycle_purchase_count` | `open_to_buy` |
|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|
| 2 Jan 13:00 | 7 | 2 `CLEARED` | 1 | 0 | 18,000 | 0 | 219,600 | 7 | 18,000 | 0x2 | 0 | 18,000 | 0 | 18,000 | 1 | 32,000 |
| 4 Jan 13:00 | 7 | 2 `CLEARED` | 1 | 0 | 30,000 | 4 | 392,400 | 7 | 30,000 | 0x3 | 0 | 30,000 | 0 | 30,000 | 2 | 20,000 |

The same two parts as in P1. `posted` ends at the same amount. The final part ended the approval, so the part it overtook is posted with `AFTER_END`.

## P3: two parts in one window

Run: `R = 5`.

| Record at | Record | Outcome at intake |
|---|---|---|
| 1 Jan 09:30 | `AUTH_DECIDE`, then `AUTH_RECORD`: slot 7, 30,000 | approved, emitted |
| 2 Jan 12:10 | `CLEARING`: slot 7, 12,000, `part` 0, `more` 1 | dropped |
| 2 Jan 12:20 | `CLEARING`: slot 7, 18,000, `part` 1, `more` 0 | dropped |

| After the TICK | Slot | `state` | `response` | `hold` | `posted` | `flags` | `settled_s` | `legs` | `clearing_amount` | `parts` | `reversed_amount` | `posted_balance` | `confirmed_holds` | `cycle_purchases` | `cycle_purchase_count` | `open_to_buy` |
|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|
| 2 Jan 13:00 | 7 | 2 `CLEARED` | 1 | 0 | 30,000 | 0 | 219,600 | 7 | 30,000 | 0x3 | 0 | 30,000 | 0 | 30,000 | 1 | 20,000 |

One step posts once for an approval, so `cycle_purchase_count` is 1.

## P4: a posted part does not renew the term

Run: `R = 5`.

| Record at | Record | Outcome at intake |
|---|---|---|
| 1 Jan 09:30 | `AUTH_DECIDE`, then `AUTH_RECORD`: slot 7, 30,000 | approved, emitted |
| 5 Jan 12:30 | `CLEARING`: slot 7, 12,000, `part` 0, `more` 1 | dropped |
| 14 Jan 08:30 | `CLEARING`: slot 7, 18,000, `part` 1, `more` 0 | dropped |

| After the TICK | Slot | `state` | `response` | `hold` | `posted` | `flags` | `settled_s` | `legs` | `clearing_amount` | `parts` | `reversed_amount` | `posted_balance` | `confirmed_holds` | `cycle_purchases` | `cycle_purchase_count` | `open_to_buy` |
|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|
| 5 Jan 13:00 | 7 | 1 `OPEN` | 1 | 18,000 | 12,000 | 0 | 122,400 | 3 | 12,000 | 0x1 | 0 | 12,000 | 18,000 | 12,000 | 1 | 20,000 |
| 9 Jan 00:00 | 7 | 4 `EXPIRED` | 1 | 0 | 12,000 | 0 | 777,600 | 3 | 12,000 | 0x1 | 0 | 12,000 | 0 | 12,000 | 1 | 38,000 |
| 14 Jan 09:00 | 7 | 4 `EXPIRED` | 1 | 0 | 30,000 | 4 | 1,242,000 | 7 | 30,000 | 0x3 | 0 | 30,000 | 0 | 30,000 | 2 | 20,000 |

The term runs from the step that confirmed, 1 Jan 10:00, and `settled_s` keeps that time while the approval is open. The expiry releases the 18,000 still held and leaves what was posted.

## P12: a part in the last window of the term

Run: `R = 5`.

| Record at | Record | Outcome at intake |
|---|---|---|
| 1 Jan 09:30 | `AUTH_DECIDE`, then `AUTH_RECORD`: slot 7, 30,000 | approved, emitted |
| 8 Jan 23:30 | `CLEARING`: slot 7, 12,000, `part` 0, `more` 1 | dropped |

| After the TICK | Slot | `state` | `response` | `hold` | `posted` | `flags` | `settled_s` | `legs` | `clearing_amount` | `parts` | `reversed_amount` | `posted_balance` | `confirmed_holds` | `cycle_purchases` | `cycle_purchase_count` | `open_to_buy` |
|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|
| 8 Jan 23:00 | 7 | 1 `OPEN` | 1 | 30,000 | 0 | 0 | 122,400 | 1 | 0 | 0x0 | 0 | 0 | 30,000 | 0 | 0 | 20,000 |
| 9 Jan 00:00 | 7 | 4 `EXPIRED` | 1 | 0 | 12,000 | 0 | 777,600 | 3 | 12,000 | 0x1 | 0 | 12,000 | 0 | 12,000 | 1 | 38,000 |

The step of 9 Jan 00:00 posts the part and then expires the rest of the hold. The part came before the end, so `flags` is 0.

## P13: parts in two cycles

Run: `R = 5`, cycle day 3.

| Record at | Record | Outcome at intake |
|---|---|---|
| 1 Jan 09:30 | `AUTH_DECIDE`, then `AUTH_RECORD`: slot 7, 30,000 | approved, emitted |
| 2 Jan 12:30 | `CLEARING`: slot 7, 12,000, `part` 0, `more` 1 | dropped |
| 4 Jan 12:30 | `CLEARING`: slot 7, 18,000, `part` 1, `more` 0 | dropped |

| After the TICK | Slot | `state` | `response` | `hold` | `posted` | `flags` | `settled_s` | `legs` | `clearing_amount` | `parts` | `reversed_amount` | `posted_balance` | `confirmed_holds` | `cycle_purchases` | `cycle_purchase_count` | `open_to_buy` |
|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|
| 4 Jan 00:00 | 7 | 1 `OPEN` | 1 | 18,000 | 12,000 | 0 | 122,400 | 3 | 12,000 | 0x1 | 0 | 12,000 | 18,000 | 0 | 0 | 20,000 |
| 4 Jan 13:00 | 7 | 2 `CLEARED` | 1 | 0 | 30,000 | 0 | 392,400 | 7 | 30,000 | 0x3 | 0 | 30,000 | 0 | 18,000 | 1 | 20,000 |

`statement(0, 0)`, slot 5: `previous_balance` 0, `purchases` 12,000, `purchase_count` 1, `payments` 0, `new_balance` 12,000, `minimum_due` 2,500, `late_fee` 0, `closing_day` 21,186, `cut_day` 21,187, `due_day` 21,209, `flags` 0.

The cycle closes on 3 January. The first part is on its statement, the second in the cycle after it. P14 shows both statements.

## P5: the final part is below the rest

Run: `R = 5`.

| Record at | Record | Outcome at intake |
|---|---|---|
| 1 Jan 09:30 | `AUTH_DECIDE`, then `AUTH_RECORD`: slot 7, 30,000 | approved, emitted |
| 2 Jan 12:30 | `CLEARING`: slot 7, 12,000, `part` 0, `more` 1 | dropped |
| 3 Jan 12:30 | `CLEARING`: slot 7, 5,000, `part` 1, `more` 0 | dropped |

| After the TICK | Slot | `state` | `response` | `hold` | `posted` | `flags` | `settled_s` | `legs` | `clearing_amount` | `parts` | `reversed_amount` | `posted_balance` | `confirmed_holds` | `cycle_purchases` | `cycle_purchase_count` | `open_to_buy` |
|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|
| 3 Jan 13:00 | 7 | 2 `CLEARED` | 1 | 0 | 17,000 | 0 | 306,000 | 7 | 17,000 | 0x3 | 0 | 17,000 | 0 | 17,000 | 2 | 33,000 |

The final part releases the 13,000 that nobody claimed.

## P6: parts without a final one exceed the approval

Run: `R = 5`.

| Record at | Record | Outcome at intake |
|---|---|---|
| 1 Jan 09:30 | `AUTH_DECIDE`, then `AUTH_RECORD`: slot 7, 30,000 | approved, emitted |
| 2 Jan 12:30 | `CLEARING`: slot 7, 20,000, `part` 0, `more` 1 | dropped |
| 3 Jan 12:30 | `CLEARING`: slot 7, 20,000, `part` 1, `more` 1 | dropped |

| After the TICK | Slot | `state` | `response` | `hold` | `posted` | `flags` | `settled_s` | `legs` | `clearing_amount` | `parts` | `reversed_amount` | `posted_balance` | `confirmed_holds` | `cycle_purchases` | `cycle_purchase_count` | `open_to_buy` |
|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|
| 2 Jan 13:00 | 7 | 1 `OPEN` | 1 | 10,000 | 20,000 | 0 | 122,400 | 3 | 20,000 | 0x1 | 0 | 20,000 | 10,000 | 20,000 | 1 | 20,000 |
| 3 Jan 13:00 | 7 | 2 `CLEARED` | 1 | 0 | 40,000 | 2 | 306,000 | 3 | 40,000 | 0x3 | 0 | 40,000 | 0 | 40,000 | 2 | 10,000 |

Nothing is left to hold, so the approval is `CLEARED` without a final part.

## P7: a repeated part

Run: `R = 5`.

| Record at | Record | Outcome at intake |
|---|---|---|
| 1 Jan 09:30 | `AUTH_DECIDE`, then `AUTH_RECORD`: slot 7, 30,000 | approved, emitted |
| 2 Jan 12:30 | `CLEARING`: slot 7, 12,000, `part` 0, `more` 1 | dropped |
| 3 Jan 12:30 | `CLEARING`: slot 7, 9,000, `part` 0, `more` 0 | dropped |

| After the TICK | Slot | `state` | `response` | `hold` | `posted` | `flags` | `settled_s` | `legs` | `clearing_amount` | `parts` | `reversed_amount` | `posted_balance` | `confirmed_holds` | `cycle_purchases` | `cycle_purchase_count` | `open_to_buy` |
|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|
| 2 Jan 13:00 | 7 | 1 `OPEN` | 1 | 18,000 | 12,000 | 0 | 122,400 | 3 | 12,000 | 0x1 | 0 | 12,000 | 18,000 | 12,000 | 1 | 20,000 |
| 3 Jan 13:00 | 7 | 1 `OPEN` | 1 | 18,000 | 12,000 | 0 | 122,400 | 3 | 12,000 | 0x1 | 0 | 12,000 | 18,000 | 12,000 | 1 | 20,000 |

Part 0 is taken already. The second leg has no effect, although its amount and its `more` differ.

## P8: two final parts with one number

Run: `R = 5`.

| Record at | Record | Outcome at intake |
|---|---|---|
| 1 Jan 09:30 | `AUTH_DECIDE`, then `AUTH_RECORD`: slot 7, 30,000 | approved, emitted |
| 2 Jan 12:30 | `CLEARING`: slot 7, 30,000, `part` 0, `more` 0 | dropped |
| 3 Jan 12:30 | `CLEARING`: slot 7, 30,000, `part` 0, `more` 0 | dropped |

| After the TICK | Slot | `state` | `response` | `hold` | `posted` | `flags` | `settled_s` | `legs` | `clearing_amount` | `parts` | `reversed_amount` | `posted_balance` | `confirmed_holds` | `cycle_purchases` | `cycle_purchase_count` | `open_to_buy` |
|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|
| 3 Jan 13:00 | 7 | 2 `CLEARED` | 1 | 0 | 30,000 | 0 | 219,600 | 7 | 30,000 | 0x1 | 0 | 30,000 | 0 | 30,000 | 1 | 20,000 |

## P9: two final parts with two numbers

Run: `R = 5`.

| Record at | Record | Outcome at intake |
|---|---|---|
| 1 Jan 09:30 | `AUTH_DECIDE`, then `AUTH_RECORD`: slot 7, 30,000 | approved, emitted |
| 2 Jan 12:30 | `CLEARING`: slot 7, 30,000, `part` 0, `more` 0 | dropped |
| 3 Jan 12:30 | `CLEARING`: slot 7, 30,000, `part` 1, `more` 0 | dropped |

| After the TICK | Slot | `state` | `response` | `hold` | `posted` | `flags` | `settled_s` | `legs` | `clearing_amount` | `parts` | `reversed_amount` | `posted_balance` | `confirmed_holds` | `cycle_purchases` | `cycle_purchase_count` | `open_to_buy` |
|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|
| 2 Jan 13:00 | 7 | 2 `CLEARED` | 1 | 0 | 30,000 | 0 | 219,600 | 7 | 30,000 | 0x1 | 0 | 30,000 | 0 | 30,000 | 1 | 20,000 |
| 3 Jan 13:00 | 7 | 2 `CLEARED` | 1 | 0 | 60,000 | 6 | 306,000 | 15 | 60,000 | 0x3 | 0 | 60,000 | 0 | 60,000 | 2 | −10,000 |

`legs` 15 has bit 3, a second final part. Both claims are on the books.

## P10: a part before its request

Run: `R = 5`.

| Record at | Record | Outcome at intake |
|---|---|---|
| 1 Jan 08:30 | `CLEARING`: slot 7, 12,000, `part` 0, `more` 1 | dropped |
| 1 Jan 09:30 | `AUTH_DECIDE`, then `AUTH_RECORD`: slot 7, 30,000 | approved, emitted |
| 2 Jan 12:30 | `CLEARING`: slot 7, 18,000, `part` 1, `more` 0 | dropped |

| After the TICK | Slot | `state` | `response` | `hold` | `posted` | `flags` | `settled_s` | `legs` | `clearing_amount` | `parts` | `reversed_amount` | `posted_balance` | `confirmed_holds` | `cycle_purchases` | `cycle_purchase_count` | `open_to_buy` |
|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|
| 1 Jan 09:00 | 7 | 2 `CLEARED` | 0 | 0 | 12,000 | 1 | 118,800 | 2 | 12,000 | 0x1 | 0 | 12,000 | 0 | 12,000 | 1 | 38,000 |
| 1 Jan 10:00 | 7 | 2 `CLEARED` | 1 | 0 | 12,000 | 1 | 118,800 | 3 | 12,000 | 0x1 | 0 | 12,000 | 0 | 12,000 | 1 | 38,000 |
| 2 Jan 13:00 | 7 | 2 `CLEARED` | 1 | 0 | 30,000 | 5 | 219,600 | 7 | 30,000 | 0x3 | 0 | 30,000 | 0 | 30,000 | 2 | 20,000 |

A posting without a confirmed approval ends it, as in version 1. The approval that arrives later creates no hold, and the second part is posted with `NO_APPROVAL` and `AFTER_END`, `flags` 5.

## P11: all 32 parts

Run: `R = 5`.

| Record at | Record | Outcome at intake |
|---|---|---|
| 1 Jan 09:30 | `AUTH_DECIDE`, then `AUTH_RECORD`: slot 7, 30,000 | approved, emitted |
| 1 Jan 10:00 | 32 `CLEARING` records, one a minute from 10:00 to 10:31: slot 7, 1,000 each, `part` 0 to 31 in order, all with `more` 1 | dropped, each |

| After the TICK | Slot | `state` | `response` | `hold` | `posted` | `flags` | `settled_s` | `legs` | `clearing_amount` | `parts` | `reversed_amount` | `posted_balance` | `confirmed_holds` | `cycle_purchases` | `cycle_purchase_count` | `open_to_buy` |
|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|
| 1 Jan 11:00 | 7 | 2 `CLEARED` | 1 | 0 | 32,000 | 2 | 126,000 | 3 | 32,000 | 0xFFFFFFFF | 0 | 32,000 | 0 | 32,000 | 1 | 18,000 |

32,000 is posted against 30,000. `cycle_purchase_count` is 1, because one step posted all of it.

## P14: parts in two cycles, with both statements

Run: `R = 5`, `DAYS = 60`, cycle day 3.

| Record at | Record | Outcome at intake |
|---|---|---|
| 1 Jan 09:30 | `AUTH_DECIDE`, then `AUTH_RECORD`: slot 9, 30,000 | approved, emitted |
| 2 Jan 12:30 | `CLEARING`: slot 9, 12,000, `part` 0, `more` 1 | dropped |
| 4 Jan 12:30 | `CLEARING`: slot 9, 18,000, `part` 1, `more` 0 | dropped |

| After the TICK | Slot | `state` | `response` | `hold` | `posted` | `flags` | `settled_s` | `legs` | `clearing_amount` | `parts` | `reversed_amount` | `posted_balance` | `confirmed_holds` | `cycle_purchases` | `cycle_purchase_count` | `open_to_buy` |
|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|
| 4 Jan 00:00 | 9 | 1 `OPEN` | 1 | 18,000 | 12,000 | 0 | 122,400 | 3 | 12,000 | 0x1 | 0 | 12,000 | 18,000 | 0 | 0 | 20,000 |
| 4 Jan 13:00 | 9 | 2 `CLEARED` | 1 | 0 | 30,000 | 0 | 392,400 | 7 | 30,000 | 0x3 | 0 | 30,000 | 0 | 18,000 | 1 | 20,000 |
| 4 Feb 00:00 | 9 | 2 `CLEARED` | 1 | 0 | 30,000 | 0 | 392,400 | 7 | 30,000 | 0x3 | 0 | 32,500 | 0 | 0 | 0 | 17,500 |

`statement(0, 0)`, slot 5: `previous_balance` 0, `purchases` 12,000, `purchase_count` 1, `payments` 0, `new_balance` 12,000, `minimum_due` 2,500, `late_fee` 0, `closing_day` 21,186, `cut_day` 21,187, `due_day` 21,209, `flags` 0.

`statement(0, 1)`, slot 6: `previous_balance` 12,000, `purchases` 18,000, `purchase_count` 1, `payments` 0, `new_balance` 32,500, `minimum_due` 2,825, `late_fee` 2,500, `closing_day` 21,217, `cut_day` 21,218, `due_day` 21,240, `flags` 1.

Each statement has only what its own cycle added: 12,000 and 18,000. The slot holds their sum, 30,000, and the second statement does not repeat it. Its balance is 12,000 + 18,000 and a late fee of 2,500 for the first statement, which nobody paid.

## P15: two parts of one window on the statement

Run: `R = 5`, cycle day 3.

| Record at | Record | Outcome at intake |
|---|---|---|
| 1 Jan 09:30 | `AUTH_DECIDE`, then `AUTH_RECORD`: slot 7, 30,000 | approved, emitted |
| 2 Jan 12:10 | `CLEARING`: slot 7, 12,000, `part` 0, `more` 1 | dropped |
| 2 Jan 12:20 | `CLEARING`: slot 7, 18,000, `part` 1, `more` 0 | dropped |

| After the TICK | Slot | `state` | `response` | `hold` | `posted` | `flags` | `settled_s` | `legs` | `clearing_amount` | `parts` | `reversed_amount` | `posted_balance` | `confirmed_holds` | `cycle_purchases` | `cycle_purchase_count` | `open_to_buy` |
|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|
| 4 Jan 00:00 | 7 | 2 `CLEARED` | 1 | 0 | 30,000 | 0 | 219,600 | 7 | 30,000 | 0x3 | 0 | 30,000 | 0 | 0 | 0 | 20,000 |

`statement(0, 0)`, slot 5: `previous_balance` 0, `purchases` 30,000, `purchase_count` 1, `payments` 0, `new_balance` 30,000, `minimum_due` 2,500, `late_fee` 0, `closing_day` 21,186, `cut_day` 21,187, `due_day` 21,209, `flags` 0.

One step posted both parts, so `purchase_count` is 1.

## P16: two final parts in one window

Run: `R = 5`.

| Record at | Record | Outcome at intake |
|---|---|---|
| 1 Jan 09:30 | `AUTH_DECIDE`, then `AUTH_RECORD`: slot 7, 30,000 | approved, emitted |
| 2 Jan 12:10 | `CLEARING`: slot 7, 10,000, `part` 0, `more` 0 | dropped |
| 2 Jan 12:20 | `CLEARING`: slot 7, 10,000, `part` 1, `more` 0 | dropped |

| After the TICK | Slot | `state` | `response` | `hold` | `posted` | `flags` | `settled_s` | `legs` | `clearing_amount` | `parts` | `reversed_amount` | `posted_balance` | `confirmed_holds` | `cycle_purchases` | `cycle_purchase_count` | `open_to_buy` |
|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|
| 2 Jan 13:00 | 7 | 2 `CLEARED` | 1 | 0 | 20,000 | 0 | 219,600 | 15 | 20,000 | 0x3 | 0 | 20,000 | 0 | 20,000 | 1 | 30,000 |

`legs` 15 has bit 3, a second final part. The approval was open when the step posted both, so `flags` is 0. In two windows the second would carry `AFTER_END`, as in P9.

## P17: a part after the expiry above the approved amount

Run: `R = 5`.

| Record at | Record | Outcome at intake |
|---|---|---|
| 1 Jan 09:30 | `AUTH_DECIDE`, then `AUTH_RECORD`: slot 7, 30,000 | approved, emitted |
| 9 Jan 00:30 | `CLEARING`: slot 7, 35,000, `part` 0, `more` 0 | dropped |

| After the TICK | Slot | `state` | `response` | `hold` | `posted` | `flags` | `settled_s` | `legs` | `clearing_amount` | `parts` | `reversed_amount` | `posted_balance` | `confirmed_holds` | `cycle_purchases` | `cycle_purchase_count` | `open_to_buy` |
|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|
| 9 Jan 00:00 | 7 | 4 `EXPIRED` | 1 | 0 | 0 | 0 | 777,600 | 1 | 0 | 0x0 | 0 | 0 | 0 | 0 | 0 | 50,000 |
| 9 Jan 01:00 | 7 | 4 `EXPIRED` | 1 | 0 | 35,000 | 6 | 781,200 | 7 | 35,000 | 0x1 | 0 | 35,000 | 0 | 35,000 | 1 | 15,000 |

As L7 in version 4.

## P18: two parts on a declined request

Run: `R = 5`.

| Record at | Record | Outcome at intake |
|---|---|---|
| 1 Jan 09:30 | `AUTH_DECIDE`, then `AUTH_RECORD`: slot 7, 60,000 | declined, code 2 |
| 2 Jan 12:30 | `CLEARING`: slot 7, 12,000, `part` 0, `more` 1 | dropped |
| 3 Jan 12:30 | `CLEARING`: slot 7, 18,000, `part` 1, `more` 0 | dropped |

| After the TICK | Slot | `state` | `response` | `hold` | `posted` | `flags` | `settled_s` | `legs` | `clearing_amount` | `parts` | `reversed_amount` | `posted_balance` | `confirmed_holds` | `cycle_purchases` | `cycle_purchase_count` | `open_to_buy` |
|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|
| 2 Jan 13:00 | 7 | 3 `DECLINED` | 2 | 0 | 12,000 | 1 | 219,600 | 3 | 12,000 | 0x1 | 0 | 12,000 | 0 | 12,000 | 1 | 38,000 |
| 3 Jan 13:00 | 7 | 3 `DECLINED` | 2 | 0 | 30,000 | 1 | 306,000 | 7 | 30,000 | 0x3 | 0 | 30,000 | 0 | 30,000 | 2 | 20,000 |

Both are posted with `NO_APPROVAL`. A declined approval gets no `AFTER_END`.

## P19: a second part after the term, within seven days of the first

Run: `R = 5`.

| Record at | Record | Outcome at intake |
|---|---|---|
| 1 Jan 09:30 | `AUTH_DECIDE`, then `AUTH_RECORD`: slot 7, 30,000 | approved, emitted |
| 5 Jan 12:30 | `CLEARING`: slot 7, 12,000, `part` 0, `more` 1 | dropped |
| 10 Jan 12:30 | `CLEARING`: slot 7, 18,000, `part` 1, `more` 0 | dropped |

| After the TICK | Slot | `state` | `response` | `hold` | `posted` | `flags` | `settled_s` | `legs` | `clearing_amount` | `parts` | `reversed_amount` | `posted_balance` | `confirmed_holds` | `cycle_purchases` | `cycle_purchase_count` | `open_to_buy` |
|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|
| 8 Jan 00:00 | 7 | 1 `OPEN` | 1 | 18,000 | 12,000 | 0 | 122,400 | 3 | 12,000 | 0x1 | 0 | 12,000 | 18,000 | 12,000 | 1 | 20,000 |
| 9 Jan 00:00 | 7 | 4 `EXPIRED` | 1 | 0 | 12,000 | 0 | 777,600 | 3 | 12,000 | 0x1 | 0 | 12,000 | 0 | 12,000 | 1 | 38,000 |
| 10 Jan 13:00 | 7 | 4 `EXPIRED` | 1 | 0 | 30,000 | 4 | 910,800 | 7 | 30,000 | 0x3 | 0 | 30,000 | 0 | 30,000 | 2 | 20,000 |

The first part does not renew the term, so the hold ends at 9 Jan 00:00 and the second part comes after the end. If a part renewed the term, the approval would be `OPEN` with a hold of 18,000 until this part and end as `CLEARED` with `flags` 0 (`approval-life-design.md` §9, question 7).

## R1: a full reversal

Run: `R = 5`.

| Record at | Record | Outcome at intake |
|---|---|---|
| 1 Jan 09:30 | `AUTH_DECIDE`, then `AUTH_RECORD`: slot 7, 30,000 | approved, emitted |
| 2 Jan 12:30 | `REVERSAL`: slot 7, 30,000 | dropped |

| After the TICK | Slot | `state` | `response` | `hold` | `posted` | `flags` | `settled_s` | `legs` | `clearing_amount` | `parts` | `reversed_amount` | `posted_balance` | `confirmed_holds` | `cycle_purchases` | `cycle_purchase_count` | `open_to_buy` |
|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|
| 2 Jan 12:00 | 7 | 1 `OPEN` | 1 | 30,000 | 0 | 0 | 122,400 | 1 | 0 | 0x0 | 0 | 0 | 30,000 | 0 | 0 | 20,000 |
| 2 Jan 13:00 | 7 | 5 `REVERSED` | 1 | 0 | 0 | 0 | 219,600 | 17 | 0 | 0x0 | 30,000 | 0 | 0 | 0 | 0 | 50,000 |

## R2: a partial reversal, then the clearing

Run: `R = 5`.

| Record at | Record | Outcome at intake |
|---|---|---|
| 1 Jan 09:30 | `AUTH_DECIDE`, then `AUTH_RECORD`: slot 7, 30,000 | approved, emitted |
| 2 Jan 12:30 | `REVERSAL`: slot 7, 10,000 | dropped |
| 3 Jan 12:30 | `CLEARING`: slot 7, 20,000, `part` 0, `more` 0 | dropped |

| After the TICK | Slot | `state` | `response` | `hold` | `posted` | `flags` | `settled_s` | `legs` | `clearing_amount` | `parts` | `reversed_amount` | `posted_balance` | `confirmed_holds` | `cycle_purchases` | `cycle_purchase_count` | `open_to_buy` |
|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|
| 2 Jan 13:00 | 7 | 1 `OPEN` | 1 | 20,000 | 0 | 0 | 122,400 | 17 | 0 | 0x0 | 10,000 | 0 | 20,000 | 0 | 0 | 30,000 |
| 3 Jan 13:00 | 7 | 2 `CLEARED` | 1 | 0 | 20,000 | 0 | 306,000 | 23 | 20,000 | 0x1 | 10,000 | 20,000 | 0 | 20,000 | 1 | 30,000 |

The partial reversal lowers the hold and leaves `settled_s` alone.

## R3: two reversals that change places

Run: `R = 5`.

| Record at | Record | Outcome at intake |
|---|---|---|
| 1 Jan 09:30 | `AUTH_DECIDE`, then `AUTH_RECORD`: slot 7, 30,000 | approved, emitted |
| 2 Jan 12:30 | `REVERSAL`: slot 7, 12,000 | dropped |
| 2 Jan 14:30 | `REVERSAL`: slot 7, 8,000 | dropped |

| After the TICK | Slot | `state` | `response` | `hold` | `posted` | `flags` | `settled_s` | `legs` | `clearing_amount` | `parts` | `reversed_amount` | `posted_balance` | `confirmed_holds` | `cycle_purchases` | `cycle_purchase_count` | `open_to_buy` |
|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|
| 2 Jan 13:00 | 7 | 1 `OPEN` | 1 | 18,000 | 0 | 0 | 122,400 | 17 | 0 | 0x0 | 12,000 | 0 | 18,000 | 0 | 0 | 32,000 |
| 2 Jan 15:00 | 7 | 1 `OPEN` | 1 | 18,000 | 0 | 0 | 122,400 | 17 | 0 | 0x0 | 12,000 | 0 | 18,000 | 0 | 0 | 32,000 |

The amounts are totals. The greater one holds, whatever the order.

## R4: a reversal above the approval

Run: `R = 5`.

| Record at | Record | Outcome at intake |
|---|---|---|
| 1 Jan 09:30 | `AUTH_DECIDE`, then `AUTH_RECORD`: slot 7, 30,000 | approved, emitted |
| 2 Jan 12:30 | `REVERSAL`: slot 7, 45,000 | dropped |

| After the TICK | Slot | `state` | `response` | `hold` | `posted` | `flags` | `settled_s` | `legs` | `clearing_amount` | `parts` | `reversed_amount` | `posted_balance` | `confirmed_holds` | `cycle_purchases` | `cycle_purchase_count` | `open_to_buy` |
|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|
| 2 Jan 13:00 | 7 | 5 `REVERSED` | 1 | 0 | 0 | 0 | 219,600 | 17 | 0 | 0x0 | 45,000 | 0 | 0 | 0 | 0 | 50,000 |

`reversed_amount` keeps the excess. The account gains nothing beyond the hold.

## R5: a reversal after the last clearing

Run: `R = 5`.

| Record at | Record | Outcome at intake |
|---|---|---|
| 1 Jan 09:30 | `AUTH_DECIDE`, then `AUTH_RECORD`: slot 7, 30,000 | approved, emitted |
| 2 Jan 12:30 | `CLEARING`: slot 7, 30,000, `part` 0, `more` 0 | dropped |
| 3 Jan 12:30 | `REVERSAL`: slot 7, 10,000 | dropped |

| After the TICK | Slot | `state` | `response` | `hold` | `posted` | `flags` | `settled_s` | `legs` | `clearing_amount` | `parts` | `reversed_amount` | `posted_balance` | `confirmed_holds` | `cycle_purchases` | `cycle_purchase_count` | `open_to_buy` |
|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|
| 2 Jan 13:00 | 7 | 2 `CLEARED` | 1 | 0 | 30,000 | 0 | 219,600 | 7 | 30,000 | 0x1 | 0 | 30,000 | 0 | 30,000 | 1 | 20,000 |
| 3 Jan 13:00 | 7 | 2 `CLEARED` | 1 | 0 | 30,000 | 2 | 219,600 | 23 | 30,000 | 0x1 | 10,000 | 30,000 | 0 | 30,000 | 1 | 20,000 |

No money goes back. `OVER_CLEARED` shows that more is posted than the approval still stands at, and `settled_s` keeps the time of the posting.

## R6: a clearing after a full reversal

Run: `R = 5`.

| Record at | Record | Outcome at intake |
|---|---|---|
| 1 Jan 09:30 | `AUTH_DECIDE`, then `AUTH_RECORD`: slot 7, 30,000 | approved, emitted |
| 2 Jan 12:30 | `REVERSAL`: slot 7, 30,000 | dropped |
| 3 Jan 12:30 | `CLEARING`: slot 7, 30,000, `part` 0, `more` 0 | dropped |

| After the TICK | Slot | `state` | `response` | `hold` | `posted` | `flags` | `settled_s` | `legs` | `clearing_amount` | `parts` | `reversed_amount` | `posted_balance` | `confirmed_holds` | `cycle_purchases` | `cycle_purchase_count` | `open_to_buy` |
|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|
| 2 Jan 13:00 | 7 | 5 `REVERSED` | 1 | 0 | 0 | 0 | 219,600 | 17 | 0 | 0x0 | 30,000 | 0 | 0 | 0 | 0 | 50,000 |
| 3 Jan 13:00 | 7 | 5 `REVERSED` | 1 | 0 | 30,000 | 6 | 306,000 | 23 | 30,000 | 0x1 | 30,000 | 30,000 | 0 | 30,000 | 1 | 20,000 |

## R7: a reversal and a clearing in one window

Run: `R = 5`.

| Record at | Record | Outcome at intake |
|---|---|---|
| 1 Jan 09:30 | `AUTH_DECIDE`, then `AUTH_RECORD`: slot 7, 30,000 | approved, emitted |
| 2 Jan 12:10 | `REVERSAL`: slot 7, 30,000 | dropped |
| 2 Jan 12:20 | `CLEARING`: slot 7, 30,000, `part` 0, `more` 0 | dropped |

| After the TICK | Slot | `state` | `response` | `hold` | `posted` | `flags` | `settled_s` | `legs` | `clearing_amount` | `parts` | `reversed_amount` | `posted_balance` | `confirmed_holds` | `cycle_purchases` | `cycle_purchase_count` | `open_to_buy` |
|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|
| 2 Jan 13:00 | 7 | 2 `CLEARED` | 1 | 0 | 30,000 | 2 | 219,600 | 23 | 30,000 | 0x1 | 30,000 | 30,000 | 0 | 30,000 | 1 | 20,000 |

The step posts before it looks at what is left, so the approval is `CLEARED`, not `REVERSED`, and the claim did not come after an end.

## R8: a partial reversal before its request

Run: `R = 5`.

| Record at | Record | Outcome at intake |
|---|---|---|
| 1 Jan 08:30 | `REVERSAL`: slot 7, 10,000 | dropped |
| 1 Jan 09:30 | `AUTH_DECIDE`, then `AUTH_RECORD`: slot 7, 30,000 | approved, emitted |

| After the TICK | Slot | `state` | `response` | `hold` | `posted` | `flags` | `settled_s` | `legs` | `clearing_amount` | `parts` | `reversed_amount` | `posted_balance` | `confirmed_holds` | `cycle_purchases` | `cycle_purchase_count` | `open_to_buy` |
|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|
| 1 Jan 09:00 | 7 | 0 `PENDING` | 0 | 0 | 0 | 0 | 0 | 16 | 0 | 0x0 | 10,000 | 0 | 0 | 0 | 0 | 50,000 |
| 1 Jan 10:00 | 7 | 1 `OPEN` | 1 | 20,000 | 0 | 0 | 122,400 | 17 | 0 | 0x0 | 10,000 | 0 | 20,000 | 0 | 0 | 30,000 |

## R9: a full reversal before its request

Run: `R = 5`.

| Record at | Record | Outcome at intake |
|---|---|---|
| 1 Jan 08:30 | `REVERSAL`: slot 7, 30,000 | dropped |
| 1 Jan 09:30 | `AUTH_DECIDE`, then `AUTH_RECORD`: slot 7, 30,000 | approved, emitted |

| After the TICK | Slot | `state` | `response` | `hold` | `posted` | `flags` | `settled_s` | `legs` | `clearing_amount` | `parts` | `reversed_amount` | `posted_balance` | `confirmed_holds` | `cycle_purchases` | `cycle_purchase_count` | `open_to_buy` |
|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|
| 1 Jan 09:00 | 7 | 0 `PENDING` | 0 | 0 | 0 | 0 | 0 | 16 | 0 | 0x0 | 30,000 | 0 | 0 | 0 | 0 | 50,000 |
| 1 Jan 10:00 | 7 | 5 `REVERSED` | 1 | 0 | 0 | 0 | 122,400 | 17 | 0 | 0x0 | 30,000 | 0 | 0 | 0 | 0 | 50,000 |

The request is confirmed and reversed in one step.

## R10: a part and a reversal that together use up the approval

Run: `R = 5`.

| Record at | Record | Outcome at intake |
|---|---|---|
| 1 Jan 09:30 | `AUTH_DECIDE`, then `AUTH_RECORD`: slot 7, 30,000 | approved, emitted |
| 2 Jan 12:30 | `CLEARING`: slot 7, 20,000, `part` 0, `more` 1 | dropped |
| 3 Jan 12:30 | `REVERSAL`: slot 7, 10,000 | dropped |

| After the TICK | Slot | `state` | `response` | `hold` | `posted` | `flags` | `settled_s` | `legs` | `clearing_amount` | `parts` | `reversed_amount` | `posted_balance` | `confirmed_holds` | `cycle_purchases` | `cycle_purchase_count` | `open_to_buy` |
|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|
| 2 Jan 13:00 | 7 | 1 `OPEN` | 1 | 10,000 | 20,000 | 0 | 122,400 | 3 | 20,000 | 0x1 | 0 | 20,000 | 10,000 | 20,000 | 1 | 20,000 |
| 3 Jan 13:00 | 7 | 2 `CLEARED` | 1 | 0 | 20,000 | 0 | 306,000 | 19 | 20,000 | 0x1 | 10,000 | 20,000 | 0 | 20,000 | 1 | 30,000 |

Something was posted, so the end is `CLEARED`.

## R11: a partial reversal does not renew the term

Run: `R = 5`.

| Record at | Record | Outcome at intake |
|---|---|---|
| 1 Jan 09:30 | `AUTH_DECIDE`, then `AUTH_RECORD`: slot 7, 30,000 | approved, emitted |
| 7 Jan 12:30 | `REVERSAL`: slot 7, 10,000 | dropped |

| After the TICK | Slot | `state` | `response` | `hold` | `posted` | `flags` | `settled_s` | `legs` | `clearing_amount` | `parts` | `reversed_amount` | `posted_balance` | `confirmed_holds` | `cycle_purchases` | `cycle_purchase_count` | `open_to_buy` |
|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|
| 7 Jan 13:00 | 7 | 1 `OPEN` | 1 | 20,000 | 0 | 0 | 122,400 | 17 | 0 | 0x0 | 10,000 | 0 | 20,000 | 0 | 0 | 30,000 |
| 9 Jan 00:00 | 7 | 4 `EXPIRED` | 1 | 0 | 0 | 0 | 777,600 | 17 | 0 | 0x0 | 10,000 | 0 | 0 | 0 | 0 | 50,000 |

## R12: a reversal after the expiry

Run: `R = 5`.

| Record at | Record | Outcome at intake |
|---|---|---|
| 1 Jan 09:30 | `AUTH_DECIDE`, then `AUTH_RECORD`: slot 7, 30,000 | approved, emitted |
| 9 Jan 08:30 | `REVERSAL`: slot 7, 30,000 | dropped |

| After the TICK | Slot | `state` | `response` | `hold` | `posted` | `flags` | `settled_s` | `legs` | `clearing_amount` | `parts` | `reversed_amount` | `posted_balance` | `confirmed_holds` | `cycle_purchases` | `cycle_purchase_count` | `open_to_buy` |
|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|
| 9 Jan 00:00 | 7 | 4 `EXPIRED` | 1 | 0 | 0 | 0 | 777,600 | 1 | 0 | 0x0 | 0 | 0 | 0 | 0 | 0 | 50,000 |
| 9 Jan 09:00 | 7 | 4 `EXPIRED` | 1 | 0 | 0 | 0 | 777,600 | 17 | 0 | 0x0 | 30,000 | 0 | 0 | 0 | 0 | 50,000 |

## R13: a reversal of a declined request

Run: `R = 5`.

| Record at | Record | Outcome at intake |
|---|---|---|
| 1 Jan 09:30 | `AUTH_DECIDE`, then `AUTH_RECORD`: slot 7, 60,000 | declined, code 2 |
| 2 Jan 12:30 | `REVERSAL`: slot 7, 60,000 | dropped |

| After the TICK | Slot | `state` | `response` | `hold` | `posted` | `flags` | `settled_s` | `legs` | `clearing_amount` | `parts` | `reversed_amount` | `posted_balance` | `confirmed_holds` | `cycle_purchases` | `cycle_purchase_count` | `open_to_buy` |
|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|
| 2 Jan 13:00 | 7 | 3 `DECLINED` | 2 | 0 | 0 | 0 | 122,400 | 17 | 0 | 0x0 | 60,000 | 0 | 0 | 0 | 0 | 50,000 |

## R14: the credit that a reversal returns

Run: `R = 5`.

| Record at | Record | Outcome at intake |
|---|---|---|
| 1 Jan 09:30 | `AUTH_DECIDE`, then `AUTH_RECORD`: slot 7, 30,000 | approved, emitted |
| 2 Jan 12:10 | `REVERSAL`: slot 7, 30,000 | dropped |
| 2 Jan 12:30 | `AUTH_DECIDE`, then `AUTH_RECORD`: slot 8, 40,000 | declined, code 2 |
| 2 Jan 13:30 | `AUTH_DECIDE`, then `AUTH_RECORD`: slot 9, 40,000 | approved, emitted |

| After the TICK | Slot | `state` | `response` | `hold` | `posted` | `flags` | `settled_s` | `legs` | `clearing_amount` | `parts` | `reversed_amount` | `posted_balance` | `confirmed_holds` | `cycle_purchases` | `cycle_purchase_count` | `open_to_buy` |
|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|
| 2 Jan 13:00 | 7 | 5 `REVERSED` | 1 | 0 | 0 | 0 | 219,600 | 17 | 0 | 0x0 | 30,000 | 0 | 0 | 0 | 0 | 50,000 |
| 2 Jan 13:00 | 8 | 3 `DECLINED` | 2 | 0 | 0 | 0 | 219,600 | 1 | 0 | 0x0 | 0 | 0 | 0 | 0 | 0 | 50,000 |
| 2 Jan 13:00 | 9 | 0 `PENDING` | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0x0 | 0 | 0 | 0 | 0 | 0 | 50,000 |
| 2 Jan 14:00 | 7 | 5 `REVERSED` | 1 | 0 | 0 | 0 | 219,600 | 17 | 0 | 0x0 | 30,000 | 0 | 40,000 | 0 | 0 | 10,000 |
| 2 Jan 14:00 | 8 | 3 `DECLINED` | 2 | 0 | 0 | 0 | 219,600 | 1 | 0 | 0x0 | 0 | 0 | 40,000 | 0 | 0 | 10,000 |
| 2 Jan 14:00 | 9 | 1 `OPEN` | 1 | 40,000 | 0 | 0 | 223,200 | 1 | 0 | 0x0 | 0 | 0 | 40,000 | 0 | 0 | 10,000 |

The reversal frees credit at the step that ends its window, not at intake.

## R15: a part and an expiry, then a reversal

Run: `R = 5`.

| Record at | Record | Outcome at intake |
|---|---|---|
| 1 Jan 09:30 | `AUTH_DECIDE`, then `AUTH_RECORD`: slot 7, 30,000 | approved, emitted |
| 2 Jan 12:30 | `CLEARING`: slot 7, 20,000, `part` 0, `more` 1 | dropped |
| 12 Jan 12:30 | `REVERSAL`: slot 7, 15,000 | dropped |

| After the TICK | Slot | `state` | `response` | `hold` | `posted` | `flags` | `settled_s` | `legs` | `clearing_amount` | `parts` | `reversed_amount` | `posted_balance` | `confirmed_holds` | `cycle_purchases` | `cycle_purchase_count` | `open_to_buy` |
|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|
| 2 Jan 13:00 | 7 | 1 `OPEN` | 1 | 10,000 | 20,000 | 0 | 122,400 | 3 | 20,000 | 0x1 | 0 | 20,000 | 10,000 | 20,000 | 1 | 20,000 |
| 10 Jan 00:00 | 7 | 4 `EXPIRED` | 1 | 0 | 20,000 | 0 | 777,600 | 3 | 20,000 | 0x1 | 0 | 20,000 | 0 | 20,000 | 1 | 30,000 |
| 12 Jan 13:00 | 7 | 4 `EXPIRED` | 1 | 0 | 20,000 | 2 | 777,600 | 19 | 20,000 | 0x1 | 15,000 | 20,000 | 0 | 20,000 | 1 | 30,000 |

The approval stands at 15,000 and 20,000 is posted. `OVER_CLEARED` stands without `AFTER_END`: the posting came before the end.

## R16: a second reversal after the full one

Run: `R = 5`.

| Record at | Record | Outcome at intake |
|---|---|---|
| 1 Jan 09:30 | `AUTH_DECIDE`, then `AUTH_RECORD`: slot 7, 30,000 | approved, emitted |
| 2 Jan 12:30 | `REVERSAL`: slot 7, 30,000 | dropped |
| 3 Jan 12:30 | `REVERSAL`: slot 7, 45,000 | dropped |

| After the TICK | Slot | `state` | `response` | `hold` | `posted` | `flags` | `settled_s` | `legs` | `clearing_amount` | `parts` | `reversed_amount` | `posted_balance` | `confirmed_holds` | `cycle_purchases` | `cycle_purchase_count` | `open_to_buy` |
|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|
| 2 Jan 13:00 | 7 | 5 `REVERSED` | 1 | 0 | 0 | 0 | 219,600 | 17 | 0 | 0x0 | 30,000 | 0 | 0 | 0 | 0 | 50,000 |
| 3 Jan 13:00 | 7 | 5 `REVERSED` | 1 | 0 | 0 | 0 | 219,600 | 17 | 0 | 0x0 | 45,000 | 0 | 0 | 0 | 0 | 50,000 |

Intake raises the total. The approval has ended, so nothing else changes.

## R17: a reversal of a slot that was never requested

Run: `R = 5`.

| Record at | Record | Outcome at intake |
|---|---|---|
| 2 Jan 12:30 | `REVERSAL`: slot 7, 10,000 | dropped |

| After the TICK | Slot | `state` | `response` | `hold` | `posted` | `flags` | `settled_s` | `legs` | `clearing_amount` | `parts` | `reversed_amount` | `posted_balance` | `confirmed_holds` | `cycle_purchases` | `cycle_purchase_count` | `open_to_buy` |
|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|
| 2 Jan 13:00 | 7 | 0 `PENDING` | 0 | 0 | 0 | 0 | 0 | 16 | 0 | 0x0 | 10,000 | 0 | 0 | 0 | 0 | 50,000 |
| 20 Jan 00:00 | 7 | 0 `PENDING` | 0 | 0 | 0 | 0 | 0 | 16 | 0 | 0x0 | 10,000 | 0 | 0 | 0 | 0 | 50,000 |

The reversal waits in the slot for a request.

## R18: a part, then a reversal that leaves a rest

Run: `R = 5`.

| Record at | Record | Outcome at intake |
|---|---|---|
| 1 Jan 09:30 | `AUTH_DECIDE`, then `AUTH_RECORD`: slot 7, 30,000 | approved, emitted |
| 2 Jan 12:30 | `CLEARING`: slot 7, 12,000, `part` 0, `more` 1 | dropped |
| 4 Jan 12:30 | `REVERSAL`: slot 7, 10,000 | dropped |

| After the TICK | Slot | `state` | `response` | `hold` | `posted` | `flags` | `settled_s` | `legs` | `clearing_amount` | `parts` | `reversed_amount` | `posted_balance` | `confirmed_holds` | `cycle_purchases` | `cycle_purchase_count` | `open_to_buy` |
|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|
| 2 Jan 13:00 | 7 | 1 `OPEN` | 1 | 18,000 | 12,000 | 0 | 122,400 | 3 | 12,000 | 0x1 | 0 | 12,000 | 18,000 | 12,000 | 1 | 20,000 |
| 4 Jan 13:00 | 7 | 1 `OPEN` | 1 | 8,000 | 12,000 | 0 | 122,400 | 19 | 12,000 | 0x1 | 10,000 | 12,000 | 8,000 | 12,000 | 1 | 30,000 |
| 9 Jan 00:00 | 7 | 4 `EXPIRED` | 1 | 0 | 12,000 | 0 | 777,600 | 19 | 12,000 | 0x1 | 10,000 | 12,000 | 0 | 12,000 | 1 | 38,000 |

The approval stands at 20,000, of which 12,000 is posted, so 8,000 stays held. Neither the part nor the reversal renews the term: the 8,000 are released at the first day boundary seven days or more after the confirming step.

## R19: a reversal below what is posted

Run: `R = 5`.

| Record at | Record | Outcome at intake |
|---|---|---|
| 1 Jan 09:30 | `AUTH_DECIDE`, then `AUTH_RECORD`: slot 7, 30,000 | approved, emitted |
| 2 Jan 12:30 | `CLEARING`: slot 7, 20,000, `part` 0, `more` 1 | dropped |
| 3 Jan 12:30 | `REVERSAL`: slot 7, 15,000 | dropped |

| After the TICK | Slot | `state` | `response` | `hold` | `posted` | `flags` | `settled_s` | `legs` | `clearing_amount` | `parts` | `reversed_amount` | `posted_balance` | `confirmed_holds` | `cycle_purchases` | `cycle_purchase_count` | `open_to_buy` |
|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|
| 2 Jan 13:00 | 7 | 1 `OPEN` | 1 | 10,000 | 20,000 | 0 | 122,400 | 3 | 20,000 | 0x1 | 0 | 20,000 | 10,000 | 20,000 | 1 | 20,000 |
| 3 Jan 13:00 | 7 | 2 `CLEARED` | 1 | 0 | 20,000 | 2 | 306,000 | 19 | 20,000 | 0x1 | 15,000 | 20,000 | 0 | 20,000 | 1 | 30,000 |

The approval stands at 15,000 and 20,000 is posted. Nothing is left to hold, and no money goes back.

## X1: a part number above 31, a `more` above 1

Run: `R = 5`.

| Record at | Record | Outcome at intake |
|---|---|---|
| 1 Jan 09:30 | `AUTH_DECIDE`, then `AUTH_RECORD`: slot 7, 30,000 | approved, emitted |
| 2 Jan 12:10 | `CLEARING`: slot 7, 12,000, `part` 32, `more` 1 | dead-lettered, reason 11 |
| 2 Jan 12:20 | `CLEARING`: slot 7, 12,000, `part` 0, `more` 2 | dead-lettered, reason 11 |

| After the TICK | Slot | `state` | `response` | `hold` | `posted` | `flags` | `settled_s` | `legs` | `clearing_amount` | `parts` | `reversed_amount` | `posted_balance` | `confirmed_holds` | `cycle_purchases` | `cycle_purchase_count` | `open_to_buy` |
|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|
| 2 Jan 13:00 | 7 | 1 `OPEN` | 1 | 30,000 | 0 | 0 | 122,400 | 1 | 0 | 0x0 | 0 | 0 | 30,000 | 0 | 0 | 20,000 |

## X2: a reversal and a part under version 4

Run: `R = 4`.

| Record at | Record | Outcome at intake |
|---|---|---|
| 1 Jan 09:30 | `AUTH_DECIDE`, then `AUTH_RECORD`: slot 7, 30,000 | approved, emitted |
| 2 Jan 12:10 | `REVERSAL`: slot 7, 30,000 | dead-lettered, reason 11 |
| 2 Jan 12:20 | `CLEARING`: slot 7, 12,000, `part` 0, `more` 1 | dead-lettered, reason 11 |
| 2 Jan 12:30 | `CLEARING`: slot 7, 12,000, `part` 1, `more` 0 | dead-lettered, reason 11 |

| After the TICK | Slot | `state` | `response` | `hold` | `posted` | `flags` | `settled_s` | `posted_balance` | `confirmed_holds` | `cycle_purchases` | `cycle_purchase_count` | `open_to_buy` |
|---|---|---|---|---|---|---|---|---|---|---|---|---|
| 2 Jan 13:00 | 7 | 1 `OPEN` | 1 | 30,000 | 0 | 0 | 122,400 | 0 | 30,000 | 0 | 0 | 20,000 |

In version 4 kind 6 is unknown and payload bytes 16 to 63 of a `CLEARING` must be zero.

## X3: run parameters at their bounds

Every parameter that a row does not name has the value above.

| `R` | `HOLD_DAYS` | `N` | Outcome |
|---|---|---|---|
| 4 | 0 | 4 | refused |
| 4 | 1 | 4 | accepted |
| 4 | 3,660 | 4 | accepted |
| 4 | 3,661 | 4 | refused |
| 4 | 7 | 65,535 | accepted |
| 5 | 7 | 2,047 | accepted |
| 5 | 7 | 2,048 | refused |
| 3 | 0, handed over in `Params` | 4 | accepted; the value is not read |
| 6 | 7 | 4 | refused |
