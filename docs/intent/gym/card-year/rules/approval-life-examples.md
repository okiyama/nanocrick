# rules — Worked Examples of an Approval's Expiry

Specs: `approval-life-specs.md`. Design: `approval-life-design.md`. L1 to L32 are runs in which a hold reaches the end of its term, is cleared around it, or does neither. X1 and X2 are refusals. Every value follows from the requirement lines; no example adds a rule.

**The run of every example**, unless its line "Run" says otherwise:

- `A = 2`, `START_DAY = 21,184` (1 January 2028), `DAYS = 31`, `N = 4`, `I = 4`, `LATE_FEE_FIRST = 3,000`, `LATE_FEE_REPEAT = 4,100`, `HOLD_DAYS = 7`. "Run" always names `R`.
- The slots of account 0 are AUTH 1, LEDGER 3, `statement(0, 0)` 5 and, for request numbers 0 to 3, APPROVAL 7 to 10. Where `DAYS` is 60 or 62 there are two statements per account, those of account 0 in slots 5 and 6, and its first APPROVAL slot is 9.
- `ACCOUNT_OPEN` for slot 1, limit 50,000, cycle day 28, stamped 23:00 on the day before the range. Account 1 is never opened.
- One TICK at each full hour from `START_NS` to `END_NS`, with a CHECKPOINT after each one at 00:00. A record stands after every TICK stamped at or before its own time and before the next.
- Every request goes to issuer 1. The two legs of a request have the same time and amount. There are no payments.

**How to read the tables.** Times are UTC, amounts cents. "Dropped" means accepted without output. The second table of an example shows the table after the named TICK: the approval's slot first, then LEDGER slot 3 from `posted_balance` to `cycle_purchase_count`, and `open_to_buy` of AUTH slot 1. `flags` is the sum of 1 `NO_APPROVAL`, 2 `OVER_CLEARED` and 4 `AFTER_END`. `WORLD.recon_breaks` is 0 at the end of a run unless the example says otherwise.

**Stored seconds** are easy to check by hand: the day before the range counts as day 0, so with the usual range 00:00 on the `n`-th of January is second `n × 86,400`, and a term of seven days is 604,800.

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

Seven days from 22 Feb 10:00 end on 29 Feb 10:00. The next day boundary is 1 Mar 00:00. A program that knows no 29 February puts it a day off.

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

## L25: the expiry on the day the clearing arrives

Run: `R = 4`.

| Record at | Record | Outcome at intake |
|---|---|---|
| 1 Jan 09:30 | `AUTH_DECIDE`, then `AUTH_RECORD`: slot 7, 10,000 | approved, emitted |
| 1 Jan 09:40 | `AUTH_DECIDE`, then `AUTH_RECORD`: slot 8, 20,000 | approved, emitted |
| 8 Jan 10:30 | `CLEARING`: slot 7, 10,000 | dropped |
| 9 Jan 00:00 | `CLEARING`: slot 8, 20,000 | dropped |

| After the TICK | Slot | `state` | `response` | `hold` | `posted` | `flags` | `settled_s` | `posted_balance` | `confirmed_holds` | `cycle_purchases` | `cycle_purchase_count` | `open_to_buy` |
|---|---|---|---|---|---|---|---|---|---|---|---|---|
| 8 Jan 10:00 | 7 | 1 `OPEN` | 1 | 10,000 | 0 | 0 | 122,400 | 0 | 30,000 | 0 | 0 | 20,000 |
| 8 Jan 10:00 | 8 | 1 `OPEN` | 1 | 20,000 | 0 | 0 | 122,400 | 0 | 30,000 | 0 | 0 | 20,000 |
| 8 Jan 11:00 | 7 | 2 `CLEARED` | 1 | 0 | 10,000 | 0 | 730,800 | 10,000 | 20,000 | 10,000 | 1 | 20,000 |
| 8 Jan 11:00 | 8 | 1 `OPEN` | 1 | 20,000 | 0 | 0 | 122,400 | 10,000 | 20,000 | 10,000 | 1 | 20,000 |
| 9 Jan 00:00 | 8 | 4 `EXPIRED` | 1 | 0 | 0 | 0 | 777,600 | 10,000 | 0 | 10,000 | 1 | 40,000 |
| 9 Jan 01:00 | 8 | 4 `EXPIRED` | 1 | 0 | 20,000 | 4 | 781,200 | 30,000 | 0 | 30,000 | 2 | 20,000 |

Both terms are over at 8 Jan 10:00 to the second, and that step ends no day: both holds stand. The first clearing comes after the term and before the expiry, so it is in time and carries no flag. The second is stamped with the very second of the expiring TICK and stands after it, so it is late.

## L26: a restart between the approval and the expiry

Run: `R = 4`. The process ends after the CHECKPOINT of 5 Jan 00:00, and another one resumes from the savepoint.

| Record at | Record | Outcome at intake |
|---|---|---|
| 1 Jan 09:30 | `AUTH_DECIDE`, then `AUTH_RECORD`: slot 7, 10,000 | approved, emitted |
| 5 Jan 09:30 | `AUTH_DECIDE`, then `AUTH_RECORD`: slot 8, 20,000 | approved, emitted |

| After the TICK | Slot | `state` | `response` | `hold` | `posted` | `flags` | `settled_s` | `posted_balance` | `confirmed_holds` | `cycle_purchases` | `cycle_purchase_count` | `open_to_buy` |
|---|---|---|---|---|---|---|---|---|---|---|---|---|
| 5 Jan 00:00 | 7 | 1 `OPEN` | 1 | 10,000 | 0 | 0 | 122,400 | 0 | 10,000 | 0 | 0 | 40,000 |
| 5 Jan 10:00 | 7 | 1 `OPEN` | 1 | 10,000 | 0 | 0 | 122,400 | 0 | 30,000 | 0 | 0 | 20,000 |
| 5 Jan 10:00 | 8 | 1 `OPEN` | 1 | 20,000 | 0 | 0 | 468,000 | 0 | 30,000 | 0 | 0 | 20,000 |
| 9 Jan 00:00 | 7 | 4 `EXPIRED` | 1 | 0 | 0 | 0 | 777,600 | 0 | 20,000 | 0 | 0 | 30,000 |
| 9 Jan 00:00 | 8 | 1 `OPEN` | 1 | 20,000 | 0 | 0 | 468,000 | 0 | 20,000 | 0 | 0 | 30,000 |
| 13 Jan 00:00 | 7 | 4 `EXPIRED` | 1 | 0 | 0 | 0 | 777,600 | 0 | 0 | 0 | 0 | 50,000 |
| 13 Jan 00:00 | 8 | 4 `EXPIRED` | 1 | 0 | 0 | 0 | 1,123,200 | 0 | 0 | 0 | 0 | 50,000 |

The second process sees no record of slot 7. It knows from the table alone that a hold is there and when it was confirmed. The values are those of a run without a stop.

## L27: a late clearing above the credit limit

Run: `R = 4`.

| Record at | Record | Outcome at intake |
|---|---|---|
| 1 Jan 09:30 | `AUTH_DECIDE`, then `AUTH_RECORD`: slot 7, 30,000 | approved, emitted |
| 9 Jan 00:30 | `CLEARING`: slot 7, 60,000 | dropped |
| 9 Jan 02:30 | `AUTH_DECIDE`, then `AUTH_RECORD`: slot 8, 100 | declined, code 2 |

| After the TICK | Slot | `state` | `response` | `hold` | `posted` | `flags` | `settled_s` | `posted_balance` | `confirmed_holds` | `cycle_purchases` | `cycle_purchase_count` | `open_to_buy` |
|---|---|---|---|---|---|---|---|---|---|---|---|---|
| 9 Jan 01:00 | 7 | 4 `EXPIRED` | 1 | 0 | 60,000 | 6 | 781,200 | 60,000 | 0 | 60,000 | 1 | −10,000 |
| 9 Jan 03:00 | 7 | 4 `EXPIRED` | 1 | 0 | 60,000 | 6 | 781,200 | 60,000 | 0 | 60,000 | 1 | −10,000 |
| 9 Jan 03:00 | 8 | 3 `DECLINED` | 2 | 0 | 0 | 0 | 788,400 | 60,000 | 0 | 60,000 | 1 | −10,000 |

The clearing alone exceeds the limit of 50,000 and is posted in full. The next request finds nothing left.

## L28: an expiry and a late fee in one step

Run: `R = 4`, `DAYS = 60`, cycle day 5.

| Record at | Record | Outcome at intake |
|---|---|---|
| 1 Jan 09:30 | `AUTH_DECIDE`, then `AUTH_RECORD`: slot 9, 20,000 | approved, emitted |
| 2 Jan 12:30 | `CLEARING`: slot 9, 20,000 | dropped |
| 21 Jan 09:30 | `AUTH_DECIDE`, then `AUTH_RECORD`: slot 10, 10,000 | approved, emitted |
| 2 Feb 12:30 | `CLEARING`: slot 10, 10,000 | dropped |

| After the TICK | Slot | `state` | `response` | `hold` | `posted` | `flags` | `settled_s` | `posted_balance` | `confirmed_holds` | `cycle_purchases` | `cycle_purchase_count` | `open_to_buy` |
|---|---|---|---|---|---|---|---|---|---|---|---|---|
| 6 Jan 00:00 | 9 | 2 `CLEARED` | 1 | 0 | 20,000 | 0 | 219,600 | 20,000 | 0 | 0 | 0 | 30,000 |
| 28 Jan 00:00 | 10 | 1 `OPEN` | 1 | 10,000 | 0 | 0 | 1,850,400 | 20,000 | 10,000 | 0 | 0 | 20,000 |
| 29 Jan 00:00 | 10 | 4 `EXPIRED` | 1 | 0 | 0 | 0 | 2,505,600 | 22,500 | 0 | 0 | 0 | 27,500 |
| 2 Feb 13:00 | 10 | 4 `EXPIRED` | 1 | 0 | 10,000 | 4 | 2,898,000 | 32,500 | 0 | 10,000 | 1 | 17,500 |
| 29 Feb 00:00 | 10 | 4 `EXPIRED` | 1 | 0 | 10,000 | 4 | 2,898,000 | 35,325 | 0 | 0 | 0 | 14,675 |

`statement(0, 0)`, slot 5: `previous_balance` 0, `purchases` 20,000, `purchase_count` 1, `payments` 0, `new_balance` 20,000, `minimum_due` 2,500, `late_fee` 0, `closing_day` 21,188, `cut_day` 21,189, `due_day` 21,211, `flags` 0.

`statement(0, 1)`, slot 6: `previous_balance` 20,000, `purchases` 10,000, `purchase_count` 1, `payments` 0, `new_balance` 32,500, `minimum_due` 2,825, `late_fee` 2,500, `closing_day` 21,219, `cut_day` 21,220, `due_day` 21,242, `flags` 1.

The step of 29 Jan 00:00 ends the hold and finds the minimum of 28 January missed. It releases 10,000 and charges a first fee, 3,000 capped at 2,500, so `open_to_buy` rises by 7,500. The late clearing stands on statement 1 as a purchase and raises the minimum from 2,725 to 2,825. That is missed too, and the repeat fee of 28 February, 4,100, is capped at it.

## L29: the longest term in a short run

Run: `R = 4`, `HOLD_DAYS = 3,660`.

| Record at | Record | Outcome at intake |
|---|---|---|
| 1 Jan 09:30 | `AUTH_DECIDE`, then `AUTH_RECORD`: slot 7, 30,000 | approved, emitted |

| After the TICK | Slot | `state` | `response` | `hold` | `posted` | `flags` | `settled_s` | `posted_balance` | `confirmed_holds` | `cycle_purchases` | `cycle_purchase_count` | `open_to_buy` |
|---|---|---|---|---|---|---|---|---|---|---|---|---|
| 9 Jan 00:00 | 7 | 1 `OPEN` | 1 | 30,000 | 0 | 0 | 122,400 | 0 | 30,000 | 0 | 0 | 20,000 |
| 1 Feb 00:00 | 7 | 1 `OPEN` | 1 | 30,000 | 0 | 0 | 122,400 | 0 | 30,000 | 0 | 0 | 20,000 |

The term is longer than the run, so the table is that of a run with `R = 3`, as in L21.

## L30: the longest term to its end

Run: `R = 4`, `HOLD_DAYS = 3,660`, `DAYS = 3,660`. The only TICKs are those of 1 Jan 2028 00:00, 7 Jan 2038 00:00 and 8 Jan 2038 00:00, each with a CHECKPOINT after it. With 121 statements per account the first APPROVAL slot of account 0 is 247.

| Record at | Record | Outcome at intake |
|---|---|---|
| 31 Dec 2027 23:30 | `AUTH_DECIDE`, then `AUTH_RECORD`: slot 247, 30,000 | approved, emitted |

| After the TICK | Slot | `state` | `response` | `hold` | `posted` | `flags` | `settled_s` | `posted_balance` | `confirmed_holds` | `cycle_purchases` | `cycle_purchase_count` | `open_to_buy` |
|---|---|---|---|---|---|---|---|---|---|---|---|---|
| 1 Jan 2028 00:00 | 247 | 1 `OPEN` | 1 | 30,000 | 0 | 0 | 86,400 | 0 | 30,000 | 0 | 0 | 20,000 |
| 7 Jan 2038 00:00 | 247 | 1 `OPEN` | 1 | 30,000 | 0 | 0 | 86,400 | 0 | 30,000 | 0 | 0 | 20,000 |
| 8 Jan 2038 00:00 | 247 | 4 `EXPIRED` | 1 | 0 | 0 | 0 | 316,310,400 | 0 | 0 | 0 | 0 | 50,000 |

The request stands in the window before the range and is confirmed by the TICK at `START_NS`. Its term of 316,224,000 seconds ends with the last TICK of the longest range a run can have. No later request can see the end of such a term.

## L31: the step that closes a day stands at noon

Run: `R = 4`. No TICK after 8 Jan 23:00 and before 9 Jan 12:00. The TICK of 9 Jan 12:00 has a CHECKPOINT after it.

| Record at | Record | Outcome at intake |
|---|---|---|
| 2 Jan 09:30 | `AUTH_DECIDE`, then `AUTH_RECORD`: slot 7, 30,000 | approved, emitted |
| 2 Jan 09:40 | `AUTH_DECIDE`, then `AUTH_RECORD`: slot 8, 10,000 | approved, emitted |

| After the TICK | Slot | `state` | `response` | `hold` | `posted` | `flags` | `settled_s` | `posted_balance` | `confirmed_holds` | `cycle_purchases` | `cycle_purchase_count` | `open_to_buy` |
|---|---|---|---|---|---|---|---|---|---|---|---|---|
| 2 Jan 10:00 | 7 | 1 `OPEN` | 1 | 30,000 | 0 | 0 | 208,800 | 0 | 40,000 | 0 | 0 | 10,000 |
| 2 Jan 10:00 | 8 | 1 `OPEN` | 1 | 10,000 | 0 | 0 | 208,800 | 0 | 40,000 | 0 | 0 | 10,000 |
| 8 Jan 23:00 | 7 | 1 `OPEN` | 1 | 30,000 | 0 | 0 | 208,800 | 0 | 40,000 | 0 | 0 | 10,000 |
| 8 Jan 23:00 | 8 | 1 `OPEN` | 1 | 10,000 | 0 | 0 | 208,800 | 0 | 40,000 | 0 | 0 | 10,000 |
| 9 Jan 12:00 | 7 | 4 `EXPIRED` | 1 | 0 | 0 | 0 | 820,800 | 0 | 0 | 0 | 0 | 50,000 |
| 9 Jan 12:00 | 8 | 4 `EXPIRED` | 1 | 0 | 0 | 0 | 820,800 | 0 | 0 | 0 | 0 | 50,000 |

Both terms end at 9 Jan 10:00, second 813,600. The step of 12:00 stands two hours after that and closes 8 January. That day ended at second 777,600, ten hours before the terms did. What counts is the second of the step, so both holds end here, both in the same step, and both carry its second and not that of midnight.

## L32: the later request number ends first

Run: `R = 4`.

| Record at | Record | Outcome at intake |
|---|---|---|
| 1 Jan 09:30 | `AUTH_DECIDE` alone: slot 7, 10,000 | approved, emitted |
| 1 Jan 09:40 | `AUTH_DECIDE`, then `AUTH_RECORD`: slot 8, 20,000 | approved, emitted |
| 3 Jan 09:30 | `AUTH_RECORD` alone: slot 7, 10,000 | dropped |

| After the TICK | Slot | `state` | `response` | `hold` | `posted` | `flags` | `settled_s` | `posted_balance` | `confirmed_holds` | `cycle_purchases` | `cycle_purchase_count` | `open_to_buy` |
|---|---|---|---|---|---|---|---|---|---|---|---|---|
| 1 Jan 10:00 | 7 | 0 `PENDING` | 1 | 0 | 0 | 0 | 0 | 0 | 20,000 | 0 | 0 | 30,000 |
| 1 Jan 10:00 | 8 | 1 `OPEN` | 1 | 20,000 | 0 | 0 | 122,400 | 0 | 20,000 | 0 | 0 | 30,000 |
| 3 Jan 10:00 | 7 | 1 `OPEN` | 1 | 10,000 | 0 | 0 | 295,200 | 0 | 30,000 | 0 | 0 | 20,000 |
| 9 Jan 00:00 | 7 | 1 `OPEN` | 1 | 10,000 | 0 | 0 | 295,200 | 0 | 10,000 | 0 | 0 | 40,000 |
| 9 Jan 00:00 | 8 | 4 `EXPIRED` | 1 | 0 | 0 | 0 | 777,600 | 0 | 10,000 | 0 | 0 | 40,000 |
| 10 Jan 00:00 | 7 | 1 `OPEN` | 1 | 10,000 | 0 | 0 | 295,200 | 0 | 10,000 | 0 | 0 | 40,000 |
| 11 Jan 00:00 | 7 | 4 `EXPIRED` | 1 | 0 | 0 | 0 | 950,400 | 0 | 0 | 0 | 0 | 50,000 |

`WORLD.recon_breaks` is 1 at the end of the run.

Request numbers do not order the terms. A step that stops at the account's first hold still within its term misses the second one on 9 January.

## X1: no new record

Run: `R = 4`.

| Record at | Record | Outcome at intake |
|---|---|---|
| 1 Jan 09:30 | `AUTH_DECIDE`, then `AUTH_RECORD`: slot 7, 30,000 | approved, emitted |
| 2 Jan 12:10 | `CLEARING` with `category_code` 6: slot 7, 30,000 | dead-lettered, reason 11 |
| 2 Jan 12:20 | `CLEARING` with payload byte 16 set to 1: slot 7, 12,000 | dead-lettered, reason 11 |

| After the TICK | Slot | `state` | `response` | `hold` | `posted` | `flags` | `settled_s` | `posted_balance` | `confirmed_holds` | `cycle_purchases` | `cycle_purchase_count` | `open_to_buy` |
|---|---|---|---|---|---|---|---|---|---|---|---|---|
| 2 Jan 13:00 | 7 | 1 `OPEN` | 1 | 30,000 | 0 | 0 | 122,400 | 0 | 30,000 | 0 | 0 | 20,000 |

In version 4 `category_code` 6 is as unknown as in version 3, and the payload bytes 16 to 63 of a `CLEARING` must be zero.

## X2: run parameters at their bounds

Every parameter that a row does not name has the value above.

| `R` | `HOLD_DAYS` | Outcome |
|---|---|---|
| 4 | 0 | refused |
| 4 | 1 | accepted |
| 4 | 3,660 | accepted |
| 4 | 3,661 | refused |
| 3 | 0, handed over in `Params` | accepted; the value is not read |
| 1 | 3,661, handed over in `Params` | accepted; the value is not read |
| 25 | 7 | refused |
