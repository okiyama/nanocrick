# rules — Worked Examples of Reversal and Clearing in Parts

Specs: `approval-parts-specs.md`. Design: `approval-parts-design.md`. P1 to P24 are runs with parts, B1 to B19 runs with reversals, X1 to X6 are refusals, bounds and neighbouring versions. Every value follows from the requirement lines; no example adds a rule.

**The run of every example**, unless its line "Run" says otherwise:

- `A = 2`, `START_DAY = 21,184` (1 January 2028), `DAYS = 31`, `N = 4`, `I = 4`, `LATE_FEE_FIRST = 3,000`, `LATE_FEE_REPEAT = 4,100`, `HOLD_DAYS = 7`, `STANDIN_TIMER_MS = 2,000`, `STANDIN_MAX_AMOUNT = 20,000`, `STANDIN_DAY_SUM = 50,000`, `STANDIN_DAY_COUNT = 5`. "Run" always names `R`.
- The slots of account 0 are AUTH 1, LEDGER 3, `statement(0, 0)` 5 and, for request numbers 0 to 3, APPROVAL 7 to 10. Where `DAYS` is 60 there are two statements per account, those of account 0 in slots 5 and 6, and its first APPROVAL slot is 9.
- `ACCOUNT_OPEN` for slot 1, limit 50,000, cycle day 28, stamped 23:00 on the day before the range. Account 1 is never opened.
- One TICK at each full hour from `START_NS` to `END_NS`, with a CHECKPOINT after each one at 00:00. A record stands after every TICK stamped at or before its own time and before the next.
- Every request goes to issuer 1. The two legs of a request have the same time, amount and `answer_ms`, which is 0 unless the row says otherwise. "Never" is 4,294,967,295: the issuer does not answer.

**How to read the tables.** Times are UTC, amounts cents. "Dropped" means accepted without output. "Stamped" gives the timestamp of a record where it is another than the time of its place in the stream. The second table of an example shows the table after the named TICK: the approval's slot first, then LEDGER slot 3 from `posted_balance` to `cycle_purchase_count`, and `open_to_buy` of AUTH slot 1. `legs` is the sum of 1 `AUTH_RECORD` received, 2 a part taken, 4 an `ADVICE` received, 8 a final part taken, 16 a second final part taken and 32 a `REVERSAL` received. `flags` is the sum of 1 `NO_APPROVAL`, 2 `OVER_CLEARED` and 4 `AFTER_END`. `parts` is the sum of `2^k` over the parts taken. `response` is 1 after a request that the issuer approved and 6 after one that the network approved, and `WORLD.recon_breaks` is 0 at the end of a run.

**Stored seconds** are easy to check by hand: the day before the range counts as day 0, so with the usual range 00:00 on the `n`-th of January is second `n × 86,400`, and a term of seven days is `7 × 86,400 = 604,800`. A request of 1 Jan 09:30 is confirmed at 10:00, second 122,400, and its hold ends at 9 Jan 00:00 unless something ends it before.

## P1: two parts, in order

Run: `R = 7`.

| Record at | Record | Outcome at intake |
|---|---|---|
| 1 Jan 09:30 | `AUTH_DECIDE`, then `AUTH_RECORD`: slot 7, 30,000 | approved, emitted |
| 3 Jan 12:20 | `CLEARING`, `part` 0, `more` 1: slot 7, 12,000 | dropped |
| 5 Jan 12:20 | `CLEARING`, `part` 1, `more` 0: slot 7, 18,000 | dropped |

| After the TICK | Slot | `legs` | `parts` | `clearing_amount` | `reversed_amount` | `state` | `hold` | `posted` | `flags` | `settled_s` | `posted_balance` | `confirmed_holds` | `cycle_purchases` | `cycle_purchase_count` | `open_to_buy` |
|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|
| 1 Jan 10:00 | 7 | 1 | 0 | 0 | 0 | 1 `OPEN` | 30,000 | 0 | 0 | 122,400 | 0 | 30,000 | 0 | 0 | 20,000 |
| 3 Jan 13:00 | 7 | 3 | 1 | 12,000 | 0 | 1 `OPEN` | 18,000 | 12,000 | 0 | 122,400 | 12,000 | 18,000 | 12,000 | 1 | 20,000 |
| 5 Jan 13:00 | 7 | 11 | 3 | 30,000 | 0 | 2 `CLEARED` | 0 | 30,000 | 0 | 478,800 | 30,000 | 0 | 30,000 | 2 | 20,000 |

After the TICK of 5 Jan 13:00, slot 7 has `clearing_s` 476,400.

The first part leaves `30,000 − 12,000 = 18,000` held, and `legs` is `1 + 2 = 3`. The second is final: `12,000 + 18,000 = 30,000` is posted, `legs` is `1 + 2 + 8 = 11`, and the approval ends at second `5 × 86,400 + 46,800 = 478,800`. Between the two `settled_s` keeps the confirming step, second `86,400 + 36,000 = 122,400`. What was held becomes what is posted, so the open-to-buy stays at `50,000 − 12,000 − 18,000 = 20,000`.

## P2: the final part overtakes the first

Run: `R = 7`.

| Record at | Record | Outcome at intake |
|---|---|---|
| 1 Jan 09:30 | `AUTH_DECIDE`, then `AUTH_RECORD`: slot 7, 30,000 | approved, emitted |
| 3 Jan 12:20 | `CLEARING`, `part` 1, `more` 0: slot 7, 18,000 | dropped |
| 5 Jan 12:20 | `CLEARING`, `part` 0, `more` 1: slot 7, 12,000 | dropped |

| After the TICK | Slot | `legs` | `parts` | `clearing_amount` | `reversed_amount` | `state` | `hold` | `posted` | `flags` | `settled_s` | `posted_balance` | `confirmed_holds` | `cycle_purchases` | `cycle_purchase_count` | `open_to_buy` |
|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|
| 3 Jan 13:00 | 7 | 11 | 2 | 18,000 | 0 | 2 `CLEARED` | 0 | 18,000 | 0 | 306,000 | 18,000 | 0 | 18,000 | 1 | 32,000 |
| 5 Jan 13:00 | 7 | 11 | 3 | 30,000 | 0 | 2 `CLEARED` | 0 | 30,000 | 4 | 478,800 | 30,000 | 0 | 30,000 | 2 | 20,000 |

The final part ends the approval and frees `30,000 − 18,000 = 12,000`. Part 0 comes after the end: it is posted in full, `18,000 + 12,000 = 30,000`, and flagged `AFTER_END`. The balance is that of P1. `state` is the same, and `flags` is not.

## P3: two parts in one window

Run: `R = 7`.

| Record at | Record | Outcome at intake |
|---|---|---|
| 1 Jan 09:30 | `AUTH_DECIDE`, then `AUTH_RECORD`: slot 7, 30,000 | approved, emitted |
| 3 Jan 12:10 | `CLEARING`, `part` 0, `more` 1: slot 7, 12,000 | dropped |
| 3 Jan 12:40 | `CLEARING`, `part` 1, `more` 0: slot 7, 18,000 | dropped |

| After the TICK | Slot | `legs` | `parts` | `clearing_amount` | `reversed_amount` | `state` | `hold` | `posted` | `flags` | `settled_s` | `posted_balance` | `confirmed_holds` | `cycle_purchases` | `cycle_purchase_count` | `open_to_buy` |
|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|
| 3 Jan 13:00 | 7 | 11 | 3 | 30,000 | 0 | 2 `CLEARED` | 0 | 30,000 | 0 | 306,000 | 30,000 | 0 | 30,000 | 1 | 20,000 |

One step posts `12,000 + 18,000 = 30,000`. The count of purchases rises by 1, where in P1 it rose by 2.

## P4: a part does not renew the term

Run: `R = 7`.

| Record at | Record | Outcome at intake |
|---|---|---|
| 1 Jan 09:30 | `AUTH_DECIDE`, then `AUTH_RECORD`: slot 7, 30,000 | approved, emitted |
| 4 Jan 15:20 | `CLEARING`, `part` 0, `more` 1: slot 7, 12,000 | dropped |

| After the TICK | Slot | `legs` | `parts` | `clearing_amount` | `reversed_amount` | `state` | `hold` | `posted` | `flags` | `settled_s` | `posted_balance` | `confirmed_holds` | `cycle_purchases` | `cycle_purchase_count` | `open_to_buy` |
|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|
| 4 Jan 16:00 | 7 | 3 | 1 | 12,000 | 0 | 1 `OPEN` | 18,000 | 12,000 | 0 | 122,400 | 12,000 | 18,000 | 12,000 | 1 | 20,000 |
| 8 Jan 12:00 | 7 | 3 | 1 | 12,000 | 0 | 1 `OPEN` | 18,000 | 12,000 | 0 | 122,400 | 12,000 | 18,000 | 12,000 | 1 | 20,000 |
| 9 Jan 00:00 | 7 | 3 | 1 | 12,000 | 0 | 4 `EXPIRED` | 0 | 12,000 | 0 | 777,600 | 12,000 | 0 | 12,000 | 1 | 38,000 |

The term began at second 122,400 and ends at `122,400 + 604,800 = 727,200`, which is 8 Jan 10:00. The step of 8 Jan 12:00 closes no day, so the hold stays. The first step that does is that of 9 Jan 00:00, second `9 × 86,400 = 777,600`: it releases 18,000. Counted from the part the term would last until 11 Jan 16:00.

## P5: a second part after the term, within seven days of the first

Run: `R = 7`.

| Record at | Record | Outcome at intake |
|---|---|---|
| 1 Jan 09:30 | `AUTH_DECIDE`, then `AUTH_RECORD`: slot 7, 30,000 | approved, emitted |
| 4 Jan 15:20 | `CLEARING`, `part` 0, `more` 1: slot 7, 12,000 | dropped |
| 10 Jan 09:20 | `CLEARING`, `part` 1, `more` 0: slot 7, 18,000 | dropped |

| After the TICK | Slot | `legs` | `parts` | `clearing_amount` | `reversed_amount` | `state` | `hold` | `posted` | `flags` | `settled_s` | `posted_balance` | `confirmed_holds` | `cycle_purchases` | `cycle_purchase_count` | `open_to_buy` |
|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|
| 9 Jan 00:00 | 7 | 3 | 1 | 12,000 | 0 | 4 `EXPIRED` | 0 | 12,000 | 0 | 777,600 | 12,000 | 0 | 12,000 | 1 | 38,000 |
| 10 Jan 10:00 | 7 | 11 | 3 | 30,000 | 0 | 4 `EXPIRED` | 0 | 30,000 | 4 | 900,000 | 30,000 | 0 | 30,000 | 2 | 20,000 |

The part is late, although less than six days lie between the two. It is posted in full, `12,000 + 18,000 = 30,000`, flagged, and the state stays `EXPIRED`. `settled_s` is `10 × 86,400 + 36,000 = 900,000`.

## P6: a part in the last window of the term, the rest expires in the same step

Run: `R = 7`.

| Record at | Record | Outcome at intake |
|---|---|---|
| 1 Jan 09:30 | `AUTH_DECIDE`, then `AUTH_RECORD`: slot 7, 30,000 | approved, emitted |
| 8 Jan 23:30 | `CLEARING`, `part` 0, `more` 1: slot 7, 12,000 | dropped |

| After the TICK | Slot | `legs` | `parts` | `clearing_amount` | `reversed_amount` | `state` | `hold` | `posted` | `flags` | `settled_s` | `posted_balance` | `confirmed_holds` | `cycle_purchases` | `cycle_purchase_count` | `open_to_buy` |
|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|
| 8 Jan 23:00 | 7 | 1 | 0 | 0 | 0 | 1 `OPEN` | 30,000 | 0 | 0 | 122,400 | 0 | 30,000 | 0 | 0 | 20,000 |
| 9 Jan 00:00 | 7 | 3 | 1 | 12,000 | 0 | 4 `EXPIRED` | 0 | 12,000 | 0 | 777,600 | 12,000 | 0 | 12,000 | 1 | 38,000 |

One step posts 12,000, lowers the hold to `30,000 − 12,000 = 18,000` and expires these 18,000. The part found the approval open, so it carries no flag, and `50,000 − 12,000 = 38,000` is open to buy.

## P7: the final part is below the rest

Run: `R = 7`.

| Record at | Record | Outcome at intake |
|---|---|---|
| 1 Jan 09:30 | `AUTH_DECIDE`, then `AUTH_RECORD`: slot 7, 30,000 | approved, emitted |
| 3 Jan 12:20 | `CLEARING`, `part` 0, `more` 1: slot 7, 12,000 | dropped |
| 5 Jan 12:20 | `CLEARING`, `part` 1, `more` 0: slot 7, 10,000 | dropped |

| After the TICK | Slot | `legs` | `parts` | `clearing_amount` | `reversed_amount` | `state` | `hold` | `posted` | `flags` | `settled_s` | `posted_balance` | `confirmed_holds` | `cycle_purchases` | `cycle_purchase_count` | `open_to_buy` |
|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|
| 3 Jan 13:00 | 7 | 3 | 1 | 12,000 | 0 | 1 `OPEN` | 18,000 | 12,000 | 0 | 122,400 | 12,000 | 18,000 | 12,000 | 1 | 20,000 |
| 5 Jan 13:00 | 7 | 11 | 3 | 22,000 | 0 | 2 `CLEARED` | 0 | 22,000 | 0 | 478,800 | 22,000 | 0 | 22,000 | 2 | 28,000 |

The final part posts 10,000 of the 18,000 held and frees the other `18,000 − 10,000 = 8,000`. No reversal is needed.

## P8: parts use up the approval without a final one

Run: `R = 7`.

| Record at | Record | Outcome at intake |
|---|---|---|
| 1 Jan 09:30 | `AUTH_DECIDE`, then `AUTH_RECORD`: slot 7, 30,000 | approved, emitted |
| 3 Jan 12:20 | `CLEARING`, `part` 0, `more` 1: slot 7, 12,000 | dropped |
| 5 Jan 12:20 | `CLEARING`, `part` 1, `more` 1: slot 7, 18,000 | dropped |
| 6 Jan 12:20 | `CLEARING`, `part` 2, `more` 1: slot 7, 5,000 | dropped |

| After the TICK | Slot | `legs` | `parts` | `clearing_amount` | `reversed_amount` | `state` | `hold` | `posted` | `flags` | `settled_s` | `posted_balance` | `confirmed_holds` | `cycle_purchases` | `cycle_purchase_count` | `open_to_buy` |
|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|
| 5 Jan 13:00 | 7 | 3 | 3 | 30,000 | 0 | 2 `CLEARED` | 0 | 30,000 | 0 | 478,800 | 30,000 | 0 | 30,000 | 2 | 20,000 |
| 6 Jan 13:00 | 7 | 3 | 7 | 35,000 | 0 | 2 `CLEARED` | 0 | 35,000 | 6 | 565,200 | 35,000 | 0 | 35,000 | 3 | 15,000 |

After part 1 nothing is left, `30,000 − 30,000 = 0`, and the approval is `CLEARED` although `more` is 1. Part 2 is posted after the end and above the approved amount: `flags` is `4 + 2 = 6`. `parts` is `1 + 2 + 4 = 7`.

## P9: a number used twice

Run: `R = 7`.

| Record at | Record | Outcome at intake |
|---|---|---|
| 1 Jan 09:30 | `AUTH_DECIDE`, then `AUTH_RECORD`: slot 7, 30,000 | approved, emitted |
| 3 Jan 12:20 | `CLEARING`, `part` 0, `more` 1: slot 7, 12,000 | dropped |
| 5 Jan 12:20 | `CLEARING`, `part` 0, `more` 0: slot 7, 18,000 | dropped |

| After the TICK | Slot | `legs` | `parts` | `clearing_amount` | `reversed_amount` | `state` | `hold` | `posted` | `flags` | `settled_s` | `posted_balance` | `confirmed_holds` | `cycle_purchases` | `cycle_purchase_count` | `open_to_buy` |
|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|
| 5 Jan 13:00 | 7 | 3 | 1 | 12,000 | 0 | 1 `OPEN` | 18,000 | 12,000 | 0 | 122,400 | 12,000 | 18,000 | 12,000 | 1 | 20,000 |
| 9 Jan 00:00 | 7 | 3 | 1 | 12,000 | 0 | 4 `EXPIRED` | 0 | 12,000 | 0 | 777,600 | 12,000 | 0 | 12,000 | 1 | 38,000 |

After the TICK of 5 Jan 13:00, slot 7 has `clearing_s` 303,600.

The second record has the number of the first, so it is a repeat, although it has another amount and says that it is final. Its 18,000 are not claimed, the approval stays open, and its rest ends with the term. No byte of the table and no output shows that the record came.

## P10: two final parts in two windows

Run: `R = 7`.

| Record at | Record | Outcome at intake |
|---|---|---|
| 1 Jan 09:30 | `AUTH_DECIDE`, then `AUTH_RECORD`: slot 7, 30,000 | approved, emitted |
| 3 Jan 12:20 | `CLEARING`, `part` 0, `more` 0: slot 7, 12,000 | dropped |
| 5 Jan 12:20 | `CLEARING`, `part` 1, `more` 0: slot 7, 18,000 | dropped |

| After the TICK | Slot | `legs` | `parts` | `clearing_amount` | `reversed_amount` | `state` | `hold` | `posted` | `flags` | `settled_s` | `posted_balance` | `confirmed_holds` | `cycle_purchases` | `cycle_purchase_count` | `open_to_buy` |
|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|
| 3 Jan 13:00 | 7 | 11 | 1 | 12,000 | 0 | 2 `CLEARED` | 0 | 12,000 | 0 | 306,000 | 12,000 | 0 | 12,000 | 1 | 38,000 |
| 5 Jan 13:00 | 7 | 27 | 3 | 30,000 | 0 | 2 `CLEARED` | 0 | 30,000 | 4 | 478,800 | 30,000 | 0 | 30,000 | 2 | 20,000 |

Both are posted. The second one sets bit 4 of `legs`, `11 + 16 = 27`, and `AFTER_END`. `OVER_CLEARED` stays clear, because `12,000 + 18,000 = 30,000` is what was approved.

## P11: two final parts in one window

Run: `R = 7`.

| Record at | Record | Outcome at intake |
|---|---|---|
| 1 Jan 09:30 | `AUTH_DECIDE`, then `AUTH_RECORD`: slot 7, 30,000 | approved, emitted |
| 3 Jan 12:10 | `CLEARING`, `part` 0, `more` 0: slot 7, 12,000 | dropped |
| 3 Jan 12:40 | `CLEARING`, `part` 1, `more` 0: slot 7, 18,000 | dropped |

| After the TICK | Slot | `legs` | `parts` | `clearing_amount` | `reversed_amount` | `state` | `hold` | `posted` | `flags` | `settled_s` | `posted_balance` | `confirmed_holds` | `cycle_purchases` | `cycle_purchase_count` | `open_to_buy` |
|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|
| 3 Jan 13:00 | 7 | 27 | 3 | 30,000 | 0 | 2 `CLEARED` | 0 | 30,000 | 0 | 306,000 | 30,000 | 0 | 30,000 | 1 | 20,000 |

No flag is set, because both parts found the approval open. Only `legs`, `1 + 2 + 8 + 16 = 27`, shows that two parts said they were the last.

## P12: a part before its request

Run: `R = 7`.

| Record at | Record | Outcome at intake |
|---|---|---|
| 2 Jan 12:20 | `CLEARING`, `part` 0, `more` 1: slot 7, 12,000 | dropped |
| 3 Jan 09:30 | `AUTH_DECIDE`, then `AUTH_RECORD`: slot 7, 30,000 | approved, emitted |
| 5 Jan 12:20 | `CLEARING`, `part` 1, `more` 0: slot 7, 18,000 | dropped |

| After the TICK | Slot | `legs` | `parts` | `clearing_amount` | `reversed_amount` | `state` | `hold` | `posted` | `flags` | `settled_s` | `posted_balance` | `confirmed_holds` | `cycle_purchases` | `cycle_purchase_count` | `open_to_buy` |
|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|
| 2 Jan 13:00 | 7 | 2 | 1 | 12,000 | 0 | 2 `CLEARED` | 0 | 12,000 | 1 | 219,600 | 12,000 | 0 | 12,000 | 1 | 38,000 |
| 3 Jan 10:00 | 7 | 3 | 1 | 12,000 | 0 | 2 `CLEARED` | 0 | 12,000 | 1 | 219,600 | 12,000 | 0 | 12,000 | 1 | 38,000 |
| 5 Jan 13:00 | 7 | 11 | 3 | 30,000 | 0 | 2 `CLEARED` | 0 | 30,000 | 5 | 478,800 | 30,000 | 0 | 30,000 | 2 | 20,000 |

The part ends the `PENDING` approval, although `more` is 1. The request is approved a day later and creates no hold: the state is final. Part 1 is then posted after the end, and `flags` is `1 + 4 = 5`.

## P13: all 32 parts

Run: `R = 7`.

| Record at | Record | Outcome at intake |
|---|---|---|
| 1 Jan 09:30 | `AUTH_DECIDE`, then `AUTH_RECORD`: slot 7, 30,000 | approved, emitted |
| 3 Jan 12:10 | 32 × `CLEARING`, `part` 0 to 31 a minute apart, `more` 1: slot 7, 900 | dropped |
| 5 Jan 12:20 | `CLEARING`, `part` 0, `more` 0: slot 7, 1,200 | dropped |

| After the TICK | Slot | `legs` | `parts` | `clearing_amount` | `reversed_amount` | `state` | `hold` | `posted` | `flags` | `settled_s` | `posted_balance` | `confirmed_holds` | `cycle_purchases` | `cycle_purchase_count` | `open_to_buy` |
|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|
| 3 Jan 13:00 | 7 | 3 | 4,294,967,295 | 28,800 | 0 | 1 `OPEN` | 1,200 | 28,800 | 0 | 122,400 | 28,800 | 1,200 | 28,800 | 1 | 20,000 |
| 5 Jan 13:00 | 7 | 3 | 4,294,967,295 | 28,800 | 0 | 1 `OPEN` | 1,200 | 28,800 | 0 | 122,400 | 28,800 | 1,200 | 28,800 | 1 | 20,000 |
| 9 Jan 00:00 | 7 | 3 | 4,294,967,295 | 28,800 | 0 | 4 `EXPIRED` | 0 | 28,800 | 0 | 777,600 | 28,800 | 0 | 28,800 | 1 | 21,200 |

The parts claim `32 × 900 = 28,800` and leave `30,000 − 28,800 = 1,200`. There is no 33rd number: a further claim has to reuse one, and is then a repeat.

## P14: parts in two cycles, and a late fee

Run: `R = 7`, `DAYS = 60`, cycle day 10. The approval has slot 9.

| Record at | Record | Outcome at intake |
|---|---|---|
| 8 Jan 09:30 | `AUTH_DECIDE`, then `AUTH_RECORD`: slot 9, 30,000 | approved, emitted |
| 9 Jan 12:20 | `CLEARING`, `part` 0, `more` 1: slot 9, 1,800 | dropped |
| 12 Jan 12:20 | `CLEARING`, `part` 1, `more` 0: slot 9, 28,200 | dropped |

| After the TICK | Slot | `legs` | `parts` | `clearing_amount` | `reversed_amount` | `state` | `hold` | `posted` | `flags` | `settled_s` | `posted_balance` | `confirmed_holds` | `cycle_purchases` | `cycle_purchase_count` | `open_to_buy` |
|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|
| 9 Jan 13:00 | 9 | 3 | 1 | 1,800 | 0 | 1 `OPEN` | 28,200 | 1,800 | 0 | 727,200 | 1,800 | 28,200 | 1,800 | 1 | 20,000 |
| 11 Jan 00:00 | 9 | 3 | 1 | 1,800 | 0 | 1 `OPEN` | 28,200 | 1,800 | 0 | 727,200 | 1,800 | 28,200 | 0 | 0 | 20,000 |
| 12 Jan 13:00 | 9 | 11 | 3 | 30,000 | 0 | 2 `CLEARED` | 0 | 30,000 | 0 | 1,083,600 | 30,000 | 0 | 28,200 | 1 | 20,000 |
| 5 Feb 23:00 | 9 | 11 | 3 | 30,000 | 0 | 2 `CLEARED` | 0 | 30,000 | 0 | 1,083,600 | 30,000 | 0 | 28,200 | 1 | 20,000 |
| 6 Feb 00:00 | 9 | 11 | 3 | 30,000 | 0 | 2 `CLEARED` | 0 | 30,000 | 0 | 1,083,600 | 31,800 | 0 | 28,200 | 1 | 18,200 |
| 11 Feb 00:00 | 9 | 11 | 3 | 30,000 | 0 | 2 `CLEARED` | 0 | 30,000 | 0 | 1,083,600 | 31,800 | 0 | 0 | 0 | 18,200 |

`statement(0, 0)`, slot 5: `previous_balance` 0, `purchases` 1,800, `purchase_count` 1, `payments` 0, `new_balance` 1,800, `minimum_due` 1,800, `late_fee` 0, `closing_day` 21,193, `cut_day` 21,194, `due_day` 21,219, `flags` 0.

`statement(0, 1)`, slot 6: `previous_balance` 1,800, `purchases` 28,200, `purchase_count` 1, `payments` 0, `new_balance` 31,800, `minimum_due` 2,500, `late_fee` 1,800, `closing_day` 21,224, `cut_day` 21,225, `due_day` 21,248, `flags` 1.

The purchase of 30,000 stands on two statements, with `1,800 + 28,200 = 30,000`. The first one asks for 1,800, the whole balance, because 2,500 is more than that. Nothing is paid by the due day, 5 February, so the step of 6 Feb 00:00 charges the lesser of 3,000 and 1,800. The second statement is `1,800 + 28,200 + 1,800 = 31,800`, and its minimum is the greater of 2,500 and `318 + 1,800 = 2,118`. Had the purchase been cleared at once on 9 January, the first minimum and the fee would each have been 2,500.

## P15: the same purchase, with the first minimum paid

Run: `R = 7`, `DAYS = 60`, cycle day 10. The approval has slot 9.

| Record at | Record | Outcome at intake |
|---|---|---|
| 8 Jan 09:30 | `AUTH_DECIDE`, then `AUTH_RECORD`: slot 9, 30,000 | approved, emitted |
| 9 Jan 12:20 | `CLEARING`, `part` 0, `more` 1: slot 9, 1,800 | dropped |
| 12 Jan 12:20 | `CLEARING`, `part` 1, `more` 0: slot 9, 28,200 | dropped |
| 20 Jan 12:20 | `PAYMENT`: number 0, 1,800 | dropped |

| After the TICK | Slot | `legs` | `parts` | `clearing_amount` | `reversed_amount` | `state` | `hold` | `posted` | `flags` | `settled_s` | `posted_balance` | `confirmed_holds` | `cycle_purchases` | `cycle_purchase_count` | `open_to_buy` |
|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|
| 12 Jan 13:00 | 9 | 11 | 3 | 30,000 | 0 | 2 `CLEARED` | 0 | 30,000 | 0 | 1,083,600 | 30,000 | 0 | 28,200 | 1 | 20,000 |
| 20 Jan 13:00 | 9 | 11 | 3 | 30,000 | 0 | 2 `CLEARED` | 0 | 30,000 | 0 | 1,083,600 | 28,200 | 0 | 28,200 | 1 | 21,800 |
| 6 Feb 00:00 | 9 | 11 | 3 | 30,000 | 0 | 2 `CLEARED` | 0 | 30,000 | 0 | 1,083,600 | 28,200 | 0 | 28,200 | 1 | 21,800 |
| 11 Feb 00:00 | 9 | 11 | 3 | 30,000 | 0 | 2 `CLEARED` | 0 | 30,000 | 0 | 1,083,600 | 28,200 | 0 | 0 | 0 | 21,800 |

`statement(0, 1)`, slot 6: `previous_balance` 1,800, `purchases` 28,200, `purchase_count` 1, `payments` 1,800, `new_balance` 28,200, `minimum_due` 2,500, `late_fee` 0, `closing_day` 21,224, `cut_day` 21,225, `due_day` 21,248, `flags` 0.

The payment meets the minimum of the statement that has the first part. The second part is not due yet, and `30,000 − 1,800 = 28,200` is carried without a fee.

## P16: three parts in two steps on one statement

Run: `R = 7`, cycle day 10.

| Record at | Record | Outcome at intake |
|---|---|---|
| 8 Jan 09:30 | `AUTH_DECIDE`, then `AUTH_RECORD`: slot 7, 30,000 | approved, emitted |
| 9 Jan 12:10 | `CLEARING`, `part` 0, `more` 1: slot 7, 12,000 | dropped |
| 9 Jan 12:40 | `CLEARING`, `part` 1, `more` 1: slot 7, 10,000 | dropped |
| 9 Jan 14:20 | `CLEARING`, `part` 2, `more` 0: slot 7, 8,000 | dropped |

| After the TICK | Slot | `legs` | `parts` | `clearing_amount` | `reversed_amount` | `state` | `hold` | `posted` | `flags` | `settled_s` | `posted_balance` | `confirmed_holds` | `cycle_purchases` | `cycle_purchase_count` | `open_to_buy` |
|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|
| 9 Jan 13:00 | 7 | 3 | 3 | 22,000 | 0 | 1 `OPEN` | 8,000 | 22,000 | 0 | 727,200 | 22,000 | 8,000 | 22,000 | 1 | 20,000 |
| 9 Jan 15:00 | 7 | 11 | 7 | 30,000 | 0 | 2 `CLEARED` | 0 | 30,000 | 0 | 831,600 | 30,000 | 0 | 30,000 | 2 | 20,000 |
| 11 Jan 00:00 | 7 | 11 | 7 | 30,000 | 0 | 2 `CLEARED` | 0 | 30,000 | 0 | 831,600 | 30,000 | 0 | 0 | 0 | 20,000 |

`statement(0, 0)`, slot 5: `previous_balance` 0, `purchases` 30,000, `purchase_count` 2, `payments` 0, `new_balance` 30,000, `minimum_due` 2,500, `late_fee` 0, `closing_day` 21,193, `cut_day` 21,194, `due_day` 21,219, `flags` 0.

The first step posts `12,000 + 10,000 = 22,000` and counts 1, the second posts 8,000 and counts 1. The statement says two purchases, neither one approval nor three parts.

## P17: two parts on a declined request

Run: `R = 7`.

| Record at | Record | Outcome at intake |
|---|---|---|
| 1 Jan 09:30 | `AUTH_DECIDE`, then `AUTH_RECORD`: slot 7, 60,000 | declined, code 2 |
| 3 Jan 12:20 | `CLEARING`, `part` 0, `more` 1: slot 7, 12,000 | dropped |
| 5 Jan 12:20 | `CLEARING`, `part` 1, `more` 0: slot 7, 18,000 | dropped |

| After the TICK | Slot | `legs` | `parts` | `clearing_amount` | `reversed_amount` | `state` | `hold` | `posted` | `flags` | `settled_s` | `posted_balance` | `confirmed_holds` | `cycle_purchases` | `cycle_purchase_count` | `open_to_buy` |
|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|
| 1 Jan 10:00 | 7 | 1 | 0 | 0 | 0 | 3 `DECLINED` | 0 | 0 | 0 | 122,400 | 0 | 0 | 0 | 0 | 50,000 |
| 3 Jan 13:00 | 7 | 3 | 1 | 12,000 | 0 | 3 `DECLINED` | 0 | 12,000 | 1 | 306,000 | 12,000 | 0 | 12,000 | 1 | 38,000 |
| 5 Jan 13:00 | 7 | 11 | 3 | 30,000 | 0 | 3 `DECLINED` | 0 | 30,000 | 1 | 478,800 | 30,000 | 0 | 30,000 | 2 | 20,000 |

A declined approval never ended, so neither part carries `AFTER_END`. Both are posted: `12,000 + 18,000 = 30,000`.

## P18: parts exceed the approval without a final one

Run: `R = 7`.

| Record at | Record | Outcome at intake |
|---|---|---|
| 1 Jan 09:30 | `AUTH_DECIDE`, then `AUTH_RECORD`: slot 7, 30,000 | approved, emitted |
| 3 Jan 12:20 | `CLEARING`, `part` 0, `more` 1: slot 7, 20,000 | dropped |
| 5 Jan 12:20 | `CLEARING`, `part` 1, `more` 1: slot 7, 15,000 | dropped |

| After the TICK | Slot | `legs` | `parts` | `clearing_amount` | `reversed_amount` | `state` | `hold` | `posted` | `flags` | `settled_s` | `posted_balance` | `confirmed_holds` | `cycle_purchases` | `cycle_purchase_count` | `open_to_buy` |
|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|
| 3 Jan 13:00 | 7 | 3 | 1 | 20,000 | 0 | 1 `OPEN` | 10,000 | 20,000 | 0 | 122,400 | 20,000 | 10,000 | 20,000 | 1 | 20,000 |
| 5 Jan 13:00 | 7 | 3 | 3 | 35,000 | 0 | 2 `CLEARED` | 0 | 35,000 | 2 | 478,800 | 35,000 | 0 | 35,000 | 2 | 15,000 |

The second part is above the 10,000 that are left. The approval was open, so only `OVER_CLEARED` is set: `20,000 + 15,000 = 35,000` is more than 30,000.

## P19: two parts after the expiry, the second above the approval

Run: `R = 7`.

| Record at | Record | Outcome at intake |
|---|---|---|
| 1 Jan 09:30 | `AUTH_DECIDE`, then `AUTH_RECORD`: slot 7, 30,000 | approved, emitted |
| 10 Jan 09:20 | `CLEARING`, `part` 0, `more` 1: slot 7, 20,000 | dropped |
| 11 Jan 09:20 | `CLEARING`, `part` 1, `more` 1: slot 7, 15,000 | dropped |

| After the TICK | Slot | `legs` | `parts` | `clearing_amount` | `reversed_amount` | `state` | `hold` | `posted` | `flags` | `settled_s` | `posted_balance` | `confirmed_holds` | `cycle_purchases` | `cycle_purchase_count` | `open_to_buy` |
|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|
| 9 Jan 00:00 | 7 | 1 | 0 | 0 | 0 | 4 `EXPIRED` | 0 | 0 | 0 | 777,600 | 0 | 0 | 0 | 0 | 50,000 |
| 10 Jan 10:00 | 7 | 3 | 1 | 20,000 | 0 | 4 `EXPIRED` | 0 | 20,000 | 4 | 900,000 | 20,000 | 0 | 20,000 | 1 | 30,000 |
| 11 Jan 10:00 | 7 | 3 | 3 | 35,000 | 0 | 4 `EXPIRED` | 0 | 35,000 | 6 | 986,400 | 35,000 | 0 | 35,000 | 2 | 15,000 |

The first late part is within the approved amount and carries `AFTER_END` alone. With the second, `20,000 + 15,000 = 35,000` is above 30,000, and `OVER_CLEARED` is added.

## P20: a request limit, parts and a reversal

Run: `R = 7`.

| Record at | Record | Outcome at intake |
|---|---|---|
| 1 Jan 08:20 | `LIMIT_SET`: 2 | dropped |
| 1 Jan 09:30 | `AUTH_DECIDE`, then `AUTH_RECORD`: slot 7, 10,000 | approved, emitted |
| 2 Jan 09:20 | `CLEARING`, `part` 0, `more` 1: slot 7, 4,000 | dropped |
| 3 Jan 09:20 | `CLEARING`, `part` 1, `more` 1: slot 7, 3,000 | dropped |
| 3 Jan 11:20 | `REVERSAL`: slot 7, 1,000 | dropped |
| 4 Jan 09:30 | `AUTH_DECIDE`, then `AUTH_RECORD`: slot 8, 5,000 | approved, emitted |
| 4 Jan 12:20 | `CLEARING`, `part` 0, `more` 0: slot 8, 5,000 | dropped |
| 5 Jan 09:30 | `AUTH_DECIDE`, then `AUTH_RECORD`: slot 9, 5,000 | declined, code 5 |

| After the TICK | Slot | `legs` | `parts` | `clearing_amount` | `reversed_amount` | `state` | `hold` | `posted` | `flags` | `settled_s` | `posted_balance` | `confirmed_holds` | `cycle_purchases` | `cycle_purchase_count` | `open_to_buy` |
|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|
| 4 Jan 10:00 | 7 | 35 | 3 | 7,000 | 1,000 | 1 `OPEN` | 2,000 | 7,000 | 0 | 122,400 | 7,000 | 7,000 | 7,000 | 2 | 36,000 |
| 4 Jan 10:00 | 8 | 1 | 0 | 0 | 0 | 1 `OPEN` | 5,000 | 0 | 0 | 381,600 | 7,000 | 7,000 | 7,000 | 2 | 36,000 |
| 5 Jan 10:00 | 7 | 35 | 3 | 7,000 | 1,000 | 1 `OPEN` | 2,000 | 7,000 | 0 | 122,400 | 12,000 | 2,000 | 12,000 | 3 | 36,000 |
| 5 Jan 10:00 | 9 | 1 | 0 | 0 | 0 | 3 `DECLINED` | 0 | 0 | 0 | 468,000 | 12,000 | 2,000 | 12,000 | 3 | 36,000 |

After the TICK of 3 Jan 12:00, slot 1 has `request_limit` 2, `cycle_requests` 1, `limit_next` 1.

After the TICK of 5 Jan 10:00, slot 1 has `request_limit` 2, `cycle_requests` 2, `limit_next` 3.

Slot 7 holds `10,000 − 1,000 − 7,000 = 2,000`. Its two parts use no place of the limit, so the second request is within it. Neither the reversal nor the clearing that ends slot 8 gives a place back, so the third request is refused with 36,000 open to buy.

## P21: a restart between two parts, and a part sent again

Run: `R = 7`. The process ends after the CHECKPOINT of 4 Jan 00:00, and another goes on from its table.

| Record at | Record | Outcome at intake |
|---|---|---|
| 1 Jan 09:30 | `AUTH_DECIDE`, then `AUTH_RECORD`: slot 7, 30,000 | approved, emitted |
| 3 Jan 12:20 | `CLEARING`, `part` 0, `more` 1: slot 7, 12,000 | dropped |
| 5 Jan 12:20 | `CLEARING`, `part` 0, `more` 1: slot 7, 12,000 | dropped |
| 6 Jan 12:20 | `CLEARING`, `part` 1, `more` 0: slot 7, 18,000 | dropped |

| After the TICK | Slot | `legs` | `parts` | `clearing_amount` | `reversed_amount` | `state` | `hold` | `posted` | `flags` | `settled_s` | `posted_balance` | `confirmed_holds` | `cycle_purchases` | `cycle_purchase_count` | `open_to_buy` |
|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|
| 4 Jan 00:00 | 7 | 3 | 1 | 12,000 | 0 | 1 `OPEN` | 18,000 | 12,000 | 0 | 122,400 | 12,000 | 18,000 | 12,000 | 1 | 20,000 |
| 5 Jan 13:00 | 7 | 3 | 1 | 12,000 | 0 | 1 `OPEN` | 18,000 | 12,000 | 0 | 122,400 | 12,000 | 18,000 | 12,000 | 1 | 20,000 |
| 6 Jan 13:00 | 7 | 11 | 3 | 30,000 | 0 | 2 `CLEARED` | 0 | 30,000 | 0 | 565,200 | 30,000 | 0 | 30,000 | 2 | 20,000 |

What tells a repeat from a new part is `parts`, which is in the table, so a run that goes on from the savepoint knows it.

## P22: a term that ends at the second of a midnight

Run: `R = 7`.

| Record at | Record | Outcome at intake |
|---|---|---|
| 1 Jan 23:30 | `AUTH_DECIDE`, then `AUTH_RECORD`: slot 7, 30,000 | approved, emitted |
| 3 Jan 12:20 | `CLEARING`, `part` 0, `more` 1: slot 7, 12,000 | dropped |

| After the TICK | Slot | `legs` | `parts` | `clearing_amount` | `reversed_amount` | `state` | `hold` | `posted` | `flags` | `settled_s` | `posted_balance` | `confirmed_holds` | `cycle_purchases` | `cycle_purchase_count` | `open_to_buy` |
|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|
| 8 Jan 23:00 | 7 | 3 | 1 | 12,000 | 0 | 1 `OPEN` | 18,000 | 12,000 | 0 | 172,800 | 12,000 | 18,000 | 12,000 | 1 | 20,000 |
| 9 Jan 00:00 | 7 | 3 | 1 | 12,000 | 0 | 4 `EXPIRED` | 0 | 12,000 | 0 | 777,600 | 12,000 | 0 | 12,000 | 1 | 38,000 |

`777,600 − 172,800 = 604,800`: the hold is exactly seven days old, and equality expires, with a part as without one.

## P23: no TICK across the end of the term

Run: `R = 7`. No TICK after 8 Jan 12:00 and before 10 Jan 06:00.

| Record at | Record | Outcome at intake |
|---|---|---|
| 1 Jan 09:30 | `AUTH_DECIDE`, then `AUTH_RECORD`: slot 7, 30,000 | approved, emitted |
| 9 Jan 12:20 | `CLEARING`, `part` 0, `more` 1: slot 7, 12,000 | dropped |

| After the TICK | Slot | `legs` | `parts` | `clearing_amount` | `reversed_amount` | `state` | `hold` | `posted` | `flags` | `settled_s` | `posted_balance` | `confirmed_holds` | `cycle_purchases` | `cycle_purchase_count` | `open_to_buy` |
|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|
| 8 Jan 12:00 | 7 | 1 | 0 | 0 | 0 | 1 `OPEN` | 30,000 | 0 | 0 | 122,400 | 0 | 30,000 | 0 | 0 | 20,000 |
| 10 Jan 06:00 | 7 | 3 | 1 | 12,000 | 0 | 4 `EXPIRED` | 0 | 12,000 | 0 | 885,600 | 12,000 | 0 | 12,000 | 1 | 38,000 |

The part is stamped after the end of the term, and still finds the approval open, because no step had closed a day since. It is posted without a flag, and the rest expires in the same step, second `10 × 86,400 + 21,600 = 885,600`.

## P24: a part before the advice

Run: `R = 7`, `STANDIN_MAX_AMOUNT = 30,000`.

| Record at | Record | Outcome at intake |
|---|---|---|
| 1 Jan 09:30 | `AUTH_DECIDE`, then `AUTH_RECORD`, `answer_ms` never: slot 7, 30,000 | approved by the network, emitted |
| 2 Jan 12:20 | `CLEARING`, `part` 0, `more` 1: slot 7, 12,000 | dropped |
| 3 Jan 12:20 | `ADVICE`: slot 7, 30,000 | dropped |
| 4 Jan 09:30 | `AUTH_DECIDE`, then `AUTH_RECORD`: slot 8, 38,000 | approved, emitted |
| 5 Jan 12:20 | `CLEARING`, `part` 1, `more` 0: slot 7, 18,000 | dropped |

| After the TICK | Slot | `legs` | `parts` | `clearing_amount` | `reversed_amount` | `state` | `hold` | `posted` | `flags` | `settled_s` | `posted_balance` | `confirmed_holds` | `cycle_purchases` | `cycle_purchase_count` | `open_to_buy` |
|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|
| 1 Jan 10:00 | 7 | 1 | 0 | 0 | 0 | 0 `PENDING` | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 50,000 |
| 2 Jan 13:00 | 7 | 3 | 1 | 12,000 | 0 | 2 `CLEARED` | 0 | 12,000 | 1 | 219,600 | 12,000 | 0 | 12,000 | 1 | 38,000 |
| 3 Jan 13:00 | 7 | 7 | 1 | 12,000 | 0 | 2 `CLEARED` | 0 | 12,000 | 1 | 219,600 | 12,000 | 0 | 12,000 | 1 | 38,000 |
| 4 Jan 10:00 | 8 | 1 | 0 | 0 | 0 | 1 `OPEN` | 38,000 | 0 | 0 | 381,600 | 12,000 | 38,000 | 12,000 | 1 | 0 |
| 5 Jan 13:00 | 7 | 15 | 3 | 30,000 | 0 | 2 `CLEARED` | 0 | 30,000 | 5 | 478,800 | 30,000 | 38,000 | 30,000 | 2 | −18,000 |

After the TICK of 1 Jan 10:00, slot 7 has `response` 6.

After the TICK of 1 Jan 10:00, slot 1 has `standin_sum` 30,000, `standin_count` 1, `network_next` 1.

The first part reaches an issuer that has not been told of the approval. It is posted and ends the approval, although the merchant said that more would come. The advice then sets its bit and nothing else: no hold is created for the `30,000 − 12,000 = 18,000` that are still to be claimed.

So the issuer has `50,000 − 12,000 = 38,000` to lend, and approves a request for all of it. The second part is posted in full, with `AFTER_END` beside `NO_APPROVAL`. This is the price of the rule: 30,000 owed and 38,000 held are `30,000 + 38,000 − 50,000 = 18,000` above the limit. Had the advice come before the first part, 18,000 would have been held on 4 January and the request refused.

## B1: a full reversal

Run: `R = 7`.

| Record at | Record | Outcome at intake |
|---|---|---|
| 1 Jan 09:30 | `AUTH_DECIDE`, then `AUTH_RECORD`: slot 7, 30,000 | approved, emitted |
| 2 Jan 12:20 | `REVERSAL`: slot 7, 30,000 | dropped |

| After the TICK | Slot | `legs` | `parts` | `clearing_amount` | `reversed_amount` | `state` | `hold` | `posted` | `flags` | `settled_s` | `posted_balance` | `confirmed_holds` | `cycle_purchases` | `cycle_purchase_count` | `open_to_buy` |
|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|
| 2 Jan 13:00 | 7 | 33 | 0 | 0 | 30,000 | 5 `REVERSED` | 0 | 0 | 0 | 219,600 | 0 | 0 | 0 | 0 | 50,000 |

Nothing is posted and nothing is left: the approval is `REVERSED` at second `2 × 86,400 + 46,800 = 219,600`. `legs` is `1 + 32 = 33`.

## B2: a partial reversal, then the clearing

Run: `R = 7`.

| Record at | Record | Outcome at intake |
|---|---|---|
| 1 Jan 09:30 | `AUTH_DECIDE`, then `AUTH_RECORD`: slot 7, 30,000 | approved, emitted |
| 2 Jan 12:20 | `REVERSAL`: slot 7, 10,000 | dropped |
| 3 Jan 12:20 | `CLEARING`, `part` 0, `more` 0: slot 7, 20,000 | dropped |

| After the TICK | Slot | `legs` | `parts` | `clearing_amount` | `reversed_amount` | `state` | `hold` | `posted` | `flags` | `settled_s` | `posted_balance` | `confirmed_holds` | `cycle_purchases` | `cycle_purchase_count` | `open_to_buy` |
|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|
| 2 Jan 13:00 | 7 | 33 | 0 | 0 | 10,000 | 1 `OPEN` | 20,000 | 0 | 0 | 122,400 | 0 | 20,000 | 0 | 0 | 30,000 |
| 3 Jan 13:00 | 7 | 43 | 1 | 20,000 | 10,000 | 2 `CLEARED` | 0 | 20,000 | 0 | 306,000 | 20,000 | 0 | 20,000 | 1 | 30,000 |

The approval stands at `30,000 − 10,000 = 20,000`, and the clearing takes all of it. `legs` is `1 + 2 + 8 + 32 = 43`.

## B3: two reversals that change places

Run: `R = 7`.

| Record at | Record | Outcome at intake |
|---|---|---|
| 1 Jan 09:30 | `AUTH_DECIDE`, then `AUTH_RECORD`: slot 7, 30,000 | approved, emitted |
| 2 Jan 12:20 | `REVERSAL`: slot 7, 15,000 | dropped |
| 3 Jan 12:20 | `REVERSAL`: slot 7, 10,000 | dropped |

| After the TICK | Slot | `legs` | `parts` | `clearing_amount` | `reversed_amount` | `state` | `hold` | `posted` | `flags` | `settled_s` | `posted_balance` | `confirmed_holds` | `cycle_purchases` | `cycle_purchase_count` | `open_to_buy` |
|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|
| 2 Jan 13:00 | 7 | 33 | 0 | 0 | 15,000 | 1 `OPEN` | 15,000 | 0 | 0 | 122,400 | 0 | 15,000 | 0 | 0 | 35,000 |
| 3 Jan 13:00 | 7 | 33 | 0 | 0 | 15,000 | 1 `OPEN` | 15,000 | 0 | 0 | 122,400 | 0 | 15,000 | 0 | 0 | 35,000 |

The merchant took back 10,000 and then 5,000 more, and sent the totals 10,000 and `10,000 + 5,000 = 15,000`. The greater one came first and holds.

## B4: a reversal above the approval, then a clearing

Run: `R = 7`.

| Record at | Record | Outcome at intake |
|---|---|---|
| 1 Jan 09:30 | `AUTH_DECIDE`, then `AUTH_RECORD`: slot 7, 30,000 | approved, emitted |
| 2 Jan 12:20 | `REVERSAL`: slot 7, 35,000 | dropped |
| 3 Jan 12:20 | `CLEARING`, `part` 0, `more` 1: slot 7, 1,000 | dropped |

| After the TICK | Slot | `legs` | `parts` | `clearing_amount` | `reversed_amount` | `state` | `hold` | `posted` | `flags` | `settled_s` | `posted_balance` | `confirmed_holds` | `cycle_purchases` | `cycle_purchase_count` | `open_to_buy` |
|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|
| 2 Jan 13:00 | 7 | 33 | 0 | 0 | 35,000 | 5 `REVERSED` | 0 | 0 | 0 | 219,600 | 0 | 0 | 0 | 0 | 50,000 |
| 3 Jan 13:00 | 7 | 35 | 1 | 1,000 | 35,000 | 5 `REVERSED` | 0 | 1,000 | 6 | 306,000 | 1,000 | 0 | 1,000 | 1 | 49,000 |

The approval stands at 0, not at `30,000 − 35,000 = −5,000`. The slot keeps the 35,000 that the reversal named. The clearing is above 0 and after the end: `flags` is `2 + 4 = 6`.

## B5: a part, then a reversal that leaves something

Run: `R = 7`.

| Record at | Record | Outcome at intake |
|---|---|---|
| 1 Jan 09:30 | `AUTH_DECIDE`, then `AUTH_RECORD`: slot 7, 30,000 | approved, emitted |
| 2 Jan 12:20 | `CLEARING`, `part` 0, `more` 1: slot 7, 12,000 | dropped |
| 3 Jan 12:20 | `REVERSAL`: slot 7, 10,000 | dropped |

| After the TICK | Slot | `legs` | `parts` | `clearing_amount` | `reversed_amount` | `state` | `hold` | `posted` | `flags` | `settled_s` | `posted_balance` | `confirmed_holds` | `cycle_purchases` | `cycle_purchase_count` | `open_to_buy` |
|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|
| 2 Jan 13:00 | 7 | 3 | 1 | 12,000 | 0 | 1 `OPEN` | 18,000 | 12,000 | 0 | 122,400 | 12,000 | 18,000 | 12,000 | 1 | 20,000 |
| 3 Jan 13:00 | 7 | 35 | 1 | 12,000 | 10,000 | 1 `OPEN` | 8,000 | 12,000 | 0 | 122,400 | 12,000 | 8,000 | 12,000 | 1 | 30,000 |

The approval stands at 20,000, of which 12,000 are posted: `30,000 − 10,000 − 12,000 = 8,000` stay held.

## B6: a part, then a reversal that names more than what is left

Run: `R = 7`.

| Record at | Record | Outcome at intake |
|---|---|---|
| 1 Jan 09:30 | `AUTH_DECIDE`, then `AUTH_RECORD`: slot 7, 30,000 | approved, emitted |
| 2 Jan 12:20 | `CLEARING`, `part` 0, `more` 1: slot 7, 20,000 | dropped |
| 3 Jan 12:20 | `REVERSAL`: slot 7, 30,000 | dropped |

| After the TICK | Slot | `legs` | `parts` | `clearing_amount` | `reversed_amount` | `state` | `hold` | `posted` | `flags` | `settled_s` | `posted_balance` | `confirmed_holds` | `cycle_purchases` | `cycle_purchase_count` | `open_to_buy` |
|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|
| 2 Jan 13:00 | 7 | 3 | 1 | 20,000 | 0 | 1 `OPEN` | 10,000 | 20,000 | 0 | 122,400 | 20,000 | 10,000 | 20,000 | 1 | 20,000 |
| 3 Jan 13:00 | 7 | 35 | 1 | 20,000 | 30,000 | 2 `CLEARED` | 0 | 20,000 | 2 | 306,000 | 20,000 | 0 | 20,000 | 1 | 30,000 |

The 10,000 that are left are released. The 20,000 that are posted stay posted, and the account owes them. `OVER_CLEARED` shows that the approval stands at `30,000 − 30,000 = 0`.

## B7: a reversal after the final clearing

Run: `R = 7`.

| Record at | Record | Outcome at intake |
|---|---|---|
| 1 Jan 09:30 | `AUTH_DECIDE`, then `AUTH_RECORD`: slot 7, 30,000 | approved, emitted |
| 2 Jan 12:20 | `CLEARING`, `part` 0, `more` 0: slot 7, 30,000 | dropped |
| 3 Jan 12:20 | `REVERSAL`: slot 7, 10,000 | dropped |

| After the TICK | Slot | `legs` | `parts` | `clearing_amount` | `reversed_amount` | `state` | `hold` | `posted` | `flags` | `settled_s` | `posted_balance` | `confirmed_holds` | `cycle_purchases` | `cycle_purchase_count` | `open_to_buy` |
|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|
| 2 Jan 13:00 | 7 | 11 | 1 | 30,000 | 0 | 2 `CLEARED` | 0 | 30,000 | 0 | 219,600 | 30,000 | 0 | 30,000 | 1 | 20,000 |
| 3 Jan 13:00 | 7 | 43 | 1 | 30,000 | 10,000 | 2 `CLEARED` | 0 | 30,000 | 2 | 219,600 | 30,000 | 0 | 30,000 | 1 | 20,000 |

Nothing is held and nothing is posted in the second step. It sets the flag alone, and `settled_s` stays: neither `state` nor `posted` changed.

## B8: a partial reversal before its request

Run: `R = 7`.

| Record at | Record | Outcome at intake |
|---|---|---|
| 2 Jan 12:20 | `REVERSAL`: slot 7, 10,000 | dropped |
| 3 Jan 09:30 | `AUTH_DECIDE`, then `AUTH_RECORD`: slot 7, 30,000 | approved, emitted |

| After the TICK | Slot | `legs` | `parts` | `clearing_amount` | `reversed_amount` | `state` | `hold` | `posted` | `flags` | `settled_s` | `posted_balance` | `confirmed_holds` | `cycle_purchases` | `cycle_purchase_count` | `open_to_buy` |
|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|
| 2 Jan 13:00 | 7 | 32 | 0 | 0 | 10,000 | 0 `PENDING` | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 50,000 |
| 3 Jan 10:00 | 7 | 33 | 0 | 0 | 10,000 | 1 `OPEN` | 20,000 | 0 | 0 | 295,200 | 0 | 20,000 | 0 | 0 | 30,000 |

The reversal waits in the slot. The step that confirms the 30,000 releases 10,000 of them at once. The request itself was judged against its whole amount.

## B9: a full reversal before its request

Run: `R = 7`.

| Record at | Record | Outcome at intake |
|---|---|---|
| 2 Jan 12:20 | `REVERSAL`: slot 7, 30,000 | dropped |
| 3 Jan 09:30 | `AUTH_DECIDE`, then `AUTH_RECORD`: slot 7, 30,000 | approved, emitted |

| After the TICK | Slot | `legs` | `parts` | `clearing_amount` | `reversed_amount` | `state` | `hold` | `posted` | `flags` | `settled_s` | `posted_balance` | `confirmed_holds` | `cycle_purchases` | `cycle_purchase_count` | `open_to_buy` |
|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|
| 2 Jan 13:00 | 7 | 32 | 0 | 0 | 30,000 | 0 `PENDING` | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 50,000 |
| 3 Jan 10:00 | 7 | 33 | 0 | 0 | 30,000 | 5 `REVERSED` | 0 | 0 | 0 | 295,200 | 0 | 0 | 0 | 0 | 50,000 |

After the TICK of 3 Jan 10:00, slot 7 has `response` 1.

The request is approved and its answer sent, since intake reads no APPROVAL slot. The hold is created and ends in one step.

## B10: a part and a reversal in one window that use up the approval

Run: `R = 7`.

| Record at | Record | Outcome at intake |
|---|---|---|
| 1 Jan 09:30 | `AUTH_DECIDE`, then `AUTH_RECORD`: slot 7, 30,000 | approved, emitted |
| 3 Jan 12:10 | `CLEARING`, `part` 0, `more` 1: slot 7, 12,000 | dropped |
| 3 Jan 12:40 | `REVERSAL`: slot 7, 18,000 | dropped |

| After the TICK | Slot | `legs` | `parts` | `clearing_amount` | `reversed_amount` | `state` | `hold` | `posted` | `flags` | `settled_s` | `posted_balance` | `confirmed_holds` | `cycle_purchases` | `cycle_purchase_count` | `open_to_buy` |
|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|
| 3 Jan 13:00 | 7 | 35 | 1 | 12,000 | 18,000 | 2 `CLEARED` | 0 | 12,000 | 0 | 306,000 | 12,000 | 0 | 12,000 | 1 | 38,000 |

This is how a merchant closes a split order whose last clearing was not final: `30,000 − 18,000 = 12,000` is what is posted. The state is `CLEARED`, because something is posted, and no flag is set.

## B11: a partial reversal does not renew the term

Run: `R = 7`.

| Record at | Record | Outcome at intake |
|---|---|---|
| 1 Jan 09:30 | `AUTH_DECIDE`, then `AUTH_RECORD`: slot 7, 30,000 | approved, emitted |
| 4 Jan 15:20 | `REVERSAL`: slot 7, 10,000 | dropped |

| After the TICK | Slot | `legs` | `parts` | `clearing_amount` | `reversed_amount` | `state` | `hold` | `posted` | `flags` | `settled_s` | `posted_balance` | `confirmed_holds` | `cycle_purchases` | `cycle_purchase_count` | `open_to_buy` |
|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|
| 4 Jan 16:00 | 7 | 33 | 0 | 0 | 10,000 | 1 `OPEN` | 20,000 | 0 | 0 | 122,400 | 0 | 20,000 | 0 | 0 | 30,000 |
| 9 Jan 00:00 | 7 | 33 | 0 | 0 | 10,000 | 4 `EXPIRED` | 0 | 0 | 0 | 777,600 | 0 | 0 | 0 | 0 | 50,000 |

The hold ends on the day on which it would have ended without the reversal, as in P4.

## B12: a reversal after the expiry

Run: `R = 7`.

| Record at | Record | Outcome at intake |
|---|---|---|
| 1 Jan 09:30 | `AUTH_DECIDE`, then `AUTH_RECORD`: slot 7, 30,000 | approved, emitted |
| 10 Jan 09:20 | `REVERSAL`: slot 7, 30,000 | dropped |

| After the TICK | Slot | `legs` | `parts` | `clearing_amount` | `reversed_amount` | `state` | `hold` | `posted` | `flags` | `settled_s` | `posted_balance` | `confirmed_holds` | `cycle_purchases` | `cycle_purchase_count` | `open_to_buy` |
|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|
| 9 Jan 00:00 | 7 | 1 | 0 | 0 | 0 | 4 `EXPIRED` | 0 | 0 | 0 | 777,600 | 0 | 0 | 0 | 0 | 50,000 |
| 10 Jan 10:00 | 7 | 33 | 0 | 0 | 30,000 | 4 `EXPIRED` | 0 | 0 | 0 | 777,600 | 0 | 0 | 0 | 0 | 50,000 |

Nothing is held any more. The reversed total is kept, and the state stays `EXPIRED`.

## B13: reversals of a declined request and of none

Run: `R = 7`.

| Record at | Record | Outcome at intake |
|---|---|---|
| 1 Jan 09:30 | `AUTH_DECIDE`, then `AUTH_RECORD`: slot 7, 60,000 | declined, code 2 |
| 2 Jan 12:20 | `REVERSAL`: slot 7, 60,000 | dropped |
| 2 Jan 12:30 | `REVERSAL`: slot 8, 5,000 | dropped |

| After the TICK | Slot | `legs` | `parts` | `clearing_amount` | `reversed_amount` | `state` | `hold` | `posted` | `flags` | `settled_s` | `posted_balance` | `confirmed_holds` | `cycle_purchases` | `cycle_purchase_count` | `open_to_buy` |
|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|
| 2 Jan 13:00 | 7 | 33 | 0 | 0 | 60,000 | 3 `DECLINED` | 0 | 0 | 0 | 122,400 | 0 | 0 | 0 | 0 | 50,000 |
| 2 Jan 13:00 | 8 | 32 | 0 | 0 | 5,000 | 0 `PENDING` | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 50,000 |
| 1 Feb 00:00 | 8 | 32 | 0 | 0 | 5,000 | 0 `PENDING` | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 50,000 |

Neither moves money. The one without a request waits to the end of the run and is not dead-lettered.

## B14: the credit that a reversal returns

Run: `R = 7`.

| Record at | Record | Outcome at intake |
|---|---|---|
| 1 Jan 09:30 | `AUTH_DECIDE`, then `AUTH_RECORD`: slot 7, 30,000 | approved, emitted |
| 2 Jan 12:20 | `REVERSAL`: slot 7, 30,000 | dropped |
| 2 Jan 12:40 | `AUTH_DECIDE`, then `AUTH_RECORD`: slot 8, 25,000 | declined, code 2 |
| 2 Jan 13:20 | `AUTH_DECIDE`, then `AUTH_RECORD`: slot 9, 25,000 | approved, emitted |

| After the TICK | Slot | `legs` | `parts` | `clearing_amount` | `reversed_amount` | `state` | `hold` | `posted` | `flags` | `settled_s` | `posted_balance` | `confirmed_holds` | `cycle_purchases` | `cycle_purchase_count` | `open_to_buy` |
|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|
| 2 Jan 13:00 | 7 | 33 | 0 | 0 | 30,000 | 5 `REVERSED` | 0 | 0 | 0 | 219,600 | 0 | 0 | 0 | 0 | 50,000 |
| 2 Jan 13:00 | 8 | 1 | 0 | 0 | 0 | 3 `DECLINED` | 0 | 0 | 0 | 219,600 | 0 | 0 | 0 | 0 | 50,000 |
| 2 Jan 14:00 | 9 | 1 | 0 | 0 | 0 | 1 `OPEN` | 25,000 | 0 | 0 | 223,200 | 0 | 25,000 | 0 | 0 | 25,000 |

At 12:40 the open-to-buy is still `50,000 − 30,000 = 20,000`, although the reversal has been taken. The step of 13:00 releases the hold, and the same request is approved after it.

## B15: a part, the expiry, a reversal and a late final part

Run: `R = 7`.

| Record at | Record | Outcome at intake |
|---|---|---|
| 1 Jan 09:30 | `AUTH_DECIDE`, then `AUTH_RECORD`: slot 7, 30,000 | approved, emitted |
| 4 Jan 15:20 | `CLEARING`, `part` 0, `more` 1: slot 7, 12,000 | dropped |
| 10 Jan 09:20 | `REVERSAL`: slot 7, 10,000 | dropped |
| 11 Jan 09:20 | `CLEARING`, `part` 1, `more` 0: slot 7, 10,000 | dropped |

| After the TICK | Slot | `legs` | `parts` | `clearing_amount` | `reversed_amount` | `state` | `hold` | `posted` | `flags` | `settled_s` | `posted_balance` | `confirmed_holds` | `cycle_purchases` | `cycle_purchase_count` | `open_to_buy` |
|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|
| 9 Jan 00:00 | 7 | 3 | 1 | 12,000 | 0 | 4 `EXPIRED` | 0 | 12,000 | 0 | 777,600 | 12,000 | 0 | 12,000 | 1 | 38,000 |
| 10 Jan 10:00 | 7 | 35 | 1 | 12,000 | 10,000 | 4 `EXPIRED` | 0 | 12,000 | 0 | 777,600 | 12,000 | 0 | 12,000 | 1 | 38,000 |
| 11 Jan 10:00 | 7 | 43 | 3 | 22,000 | 10,000 | 4 `EXPIRED` | 0 | 22,000 | 6 | 986,400 | 22,000 | 0 | 22,000 | 2 | 28,000 |

The late part is judged against what the approval stands at after the reversal: `12,000 + 10,000 = 22,000` is above `30,000 − 10,000 = 20,000`, though below the 30,000 that were requested.

## B16: a clearing after the full reversal

Run: `R = 7`.

| Record at | Record | Outcome at intake |
|---|---|---|
| 1 Jan 09:30 | `AUTH_DECIDE`, then `AUTH_RECORD`: slot 7, 30,000 | approved, emitted |
| 2 Jan 12:20 | `REVERSAL`: slot 7, 30,000 | dropped |
| 3 Jan 12:20 | `CLEARING`, `part` 0, `more` 0: slot 7, 30,000 | dropped |

| After the TICK | Slot | `legs` | `parts` | `clearing_amount` | `reversed_amount` | `state` | `hold` | `posted` | `flags` | `settled_s` | `posted_balance` | `confirmed_holds` | `cycle_purchases` | `cycle_purchase_count` | `open_to_buy` |
|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|
| 2 Jan 13:00 | 7 | 33 | 0 | 0 | 30,000 | 5 `REVERSED` | 0 | 0 | 0 | 219,600 | 0 | 0 | 0 | 0 | 50,000 |
| 3 Jan 13:00 | 7 | 43 | 1 | 30,000 | 30,000 | 5 `REVERSED` | 0 | 30,000 | 6 | 306,000 | 30,000 | 0 | 30,000 | 1 | 20,000 |

It is posted like any clearing. The state stays `REVERSED`, and `flags` is `2 + 4 = 6`.

## B17: a reversal sent again, then a further one

Run: `R = 7`.

| Record at | Record | Outcome at intake |
|---|---|---|
| 1 Jan 09:30 | `AUTH_DECIDE`, then `AUTH_RECORD`: slot 7, 30,000 | approved, emitted |
| 2 Jan 12:20 | `REVERSAL`: slot 7, 10,000 | dropped |
| 3 Jan 12:20 | `REVERSAL`: slot 7, 10,000 | dropped |
| 4 Jan 12:20 | `REVERSAL`: slot 7, 15,000 | dropped |

| After the TICK | Slot | `legs` | `parts` | `clearing_amount` | `reversed_amount` | `state` | `hold` | `posted` | `flags` | `settled_s` | `posted_balance` | `confirmed_holds` | `cycle_purchases` | `cycle_purchase_count` | `open_to_buy` |
|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|
| 3 Jan 13:00 | 7 | 33 | 0 | 0 | 10,000 | 1 `OPEN` | 20,000 | 0 | 0 | 122,400 | 0 | 20,000 | 0 | 0 | 30,000 |
| 4 Jan 13:00 | 7 | 33 | 0 | 0 | 15,000 | 1 `OPEN` | 15,000 | 0 | 0 | 122,400 | 0 | 15,000 | 0 | 0 | 35,000 |

The repeat takes nothing more. The third record raises the total by `15,000 − 10,000 = 5,000`.

## B18: a purchase finalized for less, with a clearing and a reversal

Run: `R = 7`.

| Record at | Record | Outcome at intake |
|---|---|---|
| 1 Jan 09:30 | `AUTH_DECIDE`, then `AUTH_RECORD`: slot 7, 30,000 | approved, emitted |
| 3 Jan 12:10 | `CLEARING`, `part` 0, `more` 0: slot 7, 20,000 | dropped |
| 3 Jan 12:40 | `REVERSAL`: slot 7, 10,000 | dropped |

| After the TICK | Slot | `legs` | `parts` | `clearing_amount` | `reversed_amount` | `state` | `hold` | `posted` | `flags` | `settled_s` | `posted_balance` | `confirmed_holds` | `cycle_purchases` | `cycle_purchase_count` | `open_to_buy` |
|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|
| 3 Jan 13:00 | 7 | 43 | 1 | 20,000 | 10,000 | 2 `CLEARED` | 0 | 20,000 | 0 | 306,000 | 20,000 | 0 | 20,000 | 1 | 30,000 |

Either message alone would have freed the 10,000. Together they free them once.

## B19: a full reversal before the advice

Run: `R = 7`, `STANDIN_MAX_AMOUNT = 30,000`.

| Record at | Record | Outcome at intake |
|---|---|---|
| 1 Jan 09:30 | `AUTH_DECIDE`, then `AUTH_RECORD`, `answer_ms` never: slot 7, 30,000 | approved by the network, emitted |
| 1 Jan 12:20 | `REVERSAL`: slot 7, 30,000 | dropped |
| 1 Jan 14:20 | `AUTH_DECIDE`, then `AUTH_RECORD`, `answer_ms` never: slot 8, 25,000 | declined by the network, code 7 |
| 2 Jan 12:20 | `ADVICE`: slot 7, 30,000 | dropped |

| After the TICK | Slot | `legs` | `parts` | `clearing_amount` | `reversed_amount` | `state` | `hold` | `posted` | `flags` | `settled_s` | `posted_balance` | `confirmed_holds` | `cycle_purchases` | `cycle_purchase_count` | `open_to_buy` |
|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|
| 1 Jan 13:00 | 7 | 33 | 0 | 0 | 30,000 | 0 `PENDING` | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 50,000 |
| 1 Jan 15:00 | 8 | 1 | 0 | 0 | 0 | 3 `DECLINED` | 0 | 0 | 0 | 140,400 | 0 | 0 | 0 | 0 | 50,000 |
| 2 Jan 12:00 | 7 | 33 | 0 | 0 | 30,000 | 0 `PENDING` | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 50,000 |
| 2 Jan 13:00 | 7 | 37 | 0 | 0 | 30,000 | 5 `REVERSED` | 0 | 0 | 0 | 219,600 | 0 | 0 | 0 | 0 | 50,000 |

After the TICK of 1 Jan 13:00, slot 7 has `response` 6.

After the TICK of 1 Jan 13:00, slot 1 has `standin_sum` 30,000, `standin_count` 1, `network_next` 1.

After the TICK of 1 Jan 15:00, slot 1 has `standin_sum` 30,000, `standin_count` 1, `network_next` 2.

After the TICK of 2 Jan 13:00, slot 1 has `standin_sum` 0, `standin_count` 0, `network_next` 2.

The reversal waits in the slot, and the approval stays `PENDING` over the midnight. The step after the advice creates the hold of 30,000 and releases all of it at once: what is held in the end is `30,000 − 30,000 = 0`, and `legs` is `1 + 4 + 32 = 37`.

This is the price of the rule: the network does not get back what it counted. At 14:20 the day would stand at `30,000 + 25,000 = 55,000`, above the 50,000 that `STANDIN_DAY_SUM` allows, so the network declines the second request, although the first purchase was taken back two hours before. With the 30,000 given back it would have approved it. The step at midnight ends the count.

## X1: malformed parts and reversals

Run: `R = 7`.

| Record at | Record | Outcome at intake |
|---|---|---|
| 1 Jan 09:30 | `AUTH_DECIDE`, then `AUTH_RECORD`: slot 7, 30,000 | approved, emitted |
| 3 Jan 12:10 | `CLEARING`, `part` 32, `more` 1: slot 7, 12,000 | dead-lettered, reason 11 |
| 3 Jan 12:11 | `CLEARING`, `part` 0, `more` 2: slot 7, 12,000 | dead-lettered, reason 11 |
| 3 Jan 12:12 | `CLEARING`, `part` 0, `more` 1, payload byte 18 set to 1: slot 7, 12,000 | dead-lettered, reason 11 |
| 3 Jan 12:13 | `REVERSAL`, payload byte 16 set to 1: slot 7, 12,000 | dead-lettered, reason 11 |
| 3 Jan 12:14 | `REVERSAL`, payload byte 0 set to 2: slot 7, 12,000 | dead-lettered, reason 11 |
| 3 Jan 12:15 | `REVERSAL`, `category_code` 0: slot 7, 12,000 | dead-lettered, reason 11 |
| 3 Jan 12:16 | `REVERSAL`, `category_code` 9: slot 7, 12,000 | dead-lettered, reason 11 |
| 3 Jan 12:17 | `CLEARING`, `part` 0, `more` 1, stamped 1 Feb 00:00: slot 7, 12,000 | dead-lettered, reason 11 |
| 3 Jan 12:18 | `REVERSAL`, stamped 1 Feb 00:00: slot 7, 12,000 | dead-lettered, reason 11 |
| 3 Jan 12:19 | `CLEARING`, `part` 0, `more` 1, stamped 30 Dec 23:59:59: slot 7, 12,000 | dead-lettered, reason 11 |
| 3 Jan 12:20 | `REVERSAL`, stamped 30 Dec 23:59:59: slot 7, 12,000 | dead-lettered, reason 11 |
| 3 Jan 14:20 | `CLEARING`, `part` 31, `more` 1: slot 7, 1,000 | dropped |
| 3 Jan 16:20 | `CLEARING`, `part` 30, `more` 1, stamped 31 Dec 00:00: slot 7, 500 | dropped |
| 3 Jan 16:21 | `REVERSAL`, stamped 31 Jan 23:59:59: slot 7, 4,000 | dropped |

| After the TICK | Slot | `legs` | `parts` | `clearing_amount` | `reversed_amount` | `state` | `hold` | `posted` | `flags` | `settled_s` | `posted_balance` | `confirmed_holds` | `cycle_purchases` | `cycle_purchase_count` | `open_to_buy` |
|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|
| 3 Jan 13:00 | 7 | 1 | 0 | 0 | 0 | 1 `OPEN` | 30,000 | 0 | 0 | 122,400 | 0 | 30,000 | 0 | 0 | 20,000 |
| 3 Jan 15:00 | 7 | 3 | 2,147,483,648 | 1,000 | 0 | 1 `OPEN` | 29,000 | 1,000 | 0 | 122,400 | 1,000 | 29,000 | 1,000 | 1 | 20,000 |
| 3 Jan 17:00 | 7 | 35 | 3,221,225,472 | 1,500 | 4,000 | 1 `OPEN` | 24,500 | 1,500 | 0 | 122,400 | 1,500 | 24,500 | 1,500 | 2 | 24,000 |

After the TICK of 3 Jan 15:00, slot 7 has `clearing_s` 310,800.

After the TICK of 3 Jan 17:00, slot 7 has `clearing_s` 0.

Payload byte 0 is the lowest byte of `account_slot`, so the reversal of 12:14 names account 1 with an approval of account 0. The range ends with 31 January: 1 Feb 00:00 is `END_NS`, the first time that is too late, and 30 Dec 23:59:59 is the last whole second before `OPEN_NS`. None of the eleven records changes a slot. Part 31 is the last number there is.

The last two records have a timestamp at the edges that are still accepted, 31 Dec 00:00, which is `OPEN_NS`, and the last whole second of the range. Neither says when the record counts: both are used by the step at 17:00, after which `30,000 − 4,000 − 1,000 − 500 = 24,500` stay held. `parts` is `2^31 + 2^30 = 3,221,225,472`, `legs` is `1 + 2 + 32 = 35`, and `clearing_s` is the stored second of the timestamp of part 30, which is 0.

## X2: a part and a reversal below version 7

Run: `R = 5`.

| Record at | Record | Outcome at intake |
|---|---|---|
| 1 Jan 09:30 | `AUTH_DECIDE`, then `AUTH_RECORD`: slot 7, 30,000 | approved, emitted |
| 3 Jan 12:20 | `CLEARING`, `part` 0, `more` 1: slot 7, 12,000 | dead-lettered, reason 11 |
| 3 Jan 12:30 | `REVERSAL`: slot 7, 10,000 | dead-lettered, reason 11 |
| 4 Jan 12:20 | `CLEARING`, `part` 0, `more` 0: slot 7, 30,000 | dropped |

| After the TICK | Slot | `legs` | `parts` | `clearing_amount` | `reversed_amount` | `state` | `hold` | `posted` | `flags` | `settled_s` | `posted_balance` | `confirmed_holds` | `cycle_purchases` | `cycle_purchase_count` | `open_to_buy` |
|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|
| 3 Jan 13:00 | 7 | 1 | 0 | 0 | 0 | 1 `OPEN` | 30,000 | 0 | 0 | 122,400 | 0 | 30,000 | 0 | 0 | 20,000 |
| 4 Jan 13:00 | 7 | 3 | 0 | 30,000 | 0 | 2 `CLEARED` | 0 | 30,000 | 0 | 392,400 | 30,000 | 0 | 30,000 | 1 | 20,000 |

In version 5 kind 8 is unknown and the payload bytes 16 to 63 of a clearing must be zero. The last clearing has zeros there and is the single clearing of that version.

## X3: a single clearing in version 7

Run: `R = 7`.

| Record at | Record | Outcome at intake |
|---|---|---|
| 1 Jan 09:30 | `AUTH_DECIDE`, then `AUTH_RECORD`: slot 7, 30,000 | approved, emitted |
| 4 Jan 12:20 | `CLEARING`, `part` 0, `more` 0: slot 7, 30,000 | dropped |
| 5 Jan 12:20 | `CLEARING`, `part` 0, `more` 0: slot 7, 5,000 | dropped |

| After the TICK | Slot | `legs` | `parts` | `clearing_amount` | `reversed_amount` | `state` | `hold` | `posted` | `flags` | `settled_s` | `posted_balance` | `confirmed_holds` | `cycle_purchases` | `cycle_purchase_count` | `open_to_buy` |
|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|
| 4 Jan 13:00 | 7 | 11 | 1 | 30,000 | 0 | 2 `CLEARED` | 0 | 30,000 | 0 | 392,400 | 30,000 | 0 | 30,000 | 1 | 20,000 |
| 5 Jan 13:00 | 7 | 11 | 1 | 30,000 | 0 | 2 `CLEARED` | 0 | 30,000 | 0 | 392,400 | 30,000 | 0 | 30,000 | 1 | 20,000 |

Beside X2 only bit 3 of `legs` and `parts` differ. The second clearing is without effect in both versions: in version 5 because a clearing was received, in version 7 because part 0 was taken.

## X4: run parameters at their bounds

Every parameter that a row does not name has the value above.

| `R` | `N` | `HOLD_DAYS` | Outcome |
|---|---|---|---|
| 7 | 1 | 7 | accepted |
| 7 | 2,047 | 7 | accepted |
| 7 | 2,048 | 7 | refused |
| 7 | 4 | 0 | refused |
| 7 | 4 | 3,660 | accepted |
| 7 | 4 | 3,661 | refused |
| 5 | 2,048 | 7 | accepted |
| 6 | 4 | 7 | accepted |
| 10 | 4 | 7 | refused |

## X5: the greatest sums

Run: `R = 7`, limit 99,999,999.

| Record at | Record | Outcome at intake |
|---|---|---|
| 1 Jan 09:30 | `AUTH_DECIDE`, then `AUTH_RECORD`: slot 7, 99,999,999 | approved, emitted |
| 3 Jan 12:10 | 32 × `CLEARING`, `part` 0 to 31 a minute apart, `more` 1: slot 7, 99,999,999 | dropped |

| After the TICK | Slot | `legs` | `parts` | `clearing_amount` | `reversed_amount` | `state` | `hold` | `posted` | `flags` | `settled_s` | `posted_balance` | `confirmed_holds` | `cycle_purchases` | `cycle_purchase_count` | `open_to_buy` |
|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|
| 3 Jan 13:00 | 7 | 3 | 4,294,967,295 | 3,199,999,968 | 0 | 2 `CLEARED` | 0 | 3,199,999,968 | 2 | 306,000 | 3,199,999,968 | 0 | 3,199,999,968 | 1 | −3,099,999,969 |

`32 × 99,999,999 = 3,199,999,968` fits the 32 bits of `clearing_amount` and `posted`. The open-to-buy is `99,999,999 − 3,199,999,968 = −3,099,999,969`.

## X6: a run that changes from version 4 to version 5

Run: `R = 5`. Version 4 applies the stream up to the CHECKPOINT of 3 Jan 00:00, version 5 from there on.

| Record at | Record | Outcome at intake |
|---|---|---|
| 1 Jan 09:30 | `AUTH_DECIDE`, then `AUTH_RECORD`: slot 7, 30,000 | approved, emitted |
| 2 Jan 12:20 | `CLEARING`, `part` 0, `more` 1: slot 7, 12,000 | dead-lettered, reason 11 |
| 3 Jan 12:20 | `REVERSAL`: slot 7, 10,000 | dead-lettered, reason 11 |
| 3 Jan 12:40 | `CLEARING`, `part` 0, `more` 0: slot 7, 30,000 | dropped |

| After the TICK | Slot | `legs` | `parts` | `clearing_amount` | `reversed_amount` | `state` | `hold` | `posted` | `flags` | `settled_s` | `posted_balance` | `confirmed_holds` | `cycle_purchases` | `cycle_purchase_count` | `open_to_buy` |
|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|
| 3 Jan 00:00 | 7 | 1 | 0 | 0 | 0 | 1 `OPEN` | 30,000 | 0 | 0 | 122,400 | 0 | 30,000 | 0 | 0 | 20,000 |
| 3 Jan 13:00 | 7 | 3 | 0 | 30,000 | 0 | 2 `CLEARED` | 0 | 30,000 | 0 | 306,000 | 30,000 | 0 | 30,000 | 1 | 20,000 |

Neither side of the change knows a part or a reversal: the first dead letter is written by version 4, the second by version 5. The table and the outputs are those of the same stream under version 5 throughout.

What a program does when it is asked to apply a version, by `NC-GYM-CARD-RULES-SWITCH-037`:

| `R` of the manifest | Asked to apply | Outcome |
|---|---|---|
| 7 | nothing asked | applies 7 |
| 7 | 7 | applies 7 |
| 7 | 5 | refuses |
| 7 | 4 | refuses |
| 5 | 7 | refuses |
| 4 | 7 | refuses |
