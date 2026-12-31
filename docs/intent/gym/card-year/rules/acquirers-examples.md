# rules — Worked Examples of Acquirers

Specs: `acquirers-specs.md`. Design: `acquirers-design.md`. RQ1 to RQ32 and RQ39 to RQ45 are runs with banks, RQ33 to RQ38 are refusals, bounds and neighbouring versions. Every value follows from the requirement lines; no example adds a rule.

**The run of every example**, unless its line "Run" says otherwise:

- `A = 2`, `START_DAY = 21,184` (1 January 2028), `DAYS = 60`, `N = 4`, `F = 4`, `I = 4`, `Q = 3`, `LATE_FEE_FIRST = 3,000`, `LATE_FEE_REPEAT = 4,100`, `HOLD_DAYS = 7`. "Run" always names `R`.
- The slots of account 0 are AUTH 1, LEDGER 3, `statement(0, 0)` 5, `statement(0, 1)` 6, APPROVAL 9 to 12 for the request numbers 0 to 3 and REFUND 17 to 20 for the refund numbers 0 to 3. Those of account 1 are AUTH 2, LEDGER 4, APPROVAL 13 to 16 and REFUND 21 to 24. The PARTY slots are 25 to 28 for the issuers 1 to 4, 29 to 31 for the acquirers 1 to 3 and 32 for the unassigned bank, number 4. The table has `1 + 2 × (2 + 2 + 4 + 4) + 4 + 3 + 1 = 33` slots.
- `ACCOUNT_OPEN` for slot 1, limit 1,000,000, cycle day 1, stamped 23:00 on the day before the range. Account 0 has issuer 1, account 1 has issuer 2. Account 1 is opened only where a row says so.
- One TICK at each full hour from `START_NS` to `END_NS`, with a CHECKPOINT after each one at 00:00. A record stands after every TICK stamped at or before its own time and before the next.
- Every request goes to its account's issuer.

**Merchants and banks.** With `Q = 3` merchant 77 belongs to bank `1 + (77 mod 3) = 1 + 2 = 3`, merchant 78 to `1 + 0 = 1` and merchant 79 to `1 + 1 = 2`. A record names merchant 77 unless its row names another. It comes through the bank of the merchant it names, unless its row says "bank".

**How to read the tables.** Times are UTC, amounts cents. "Purchase" stands for three records with one time and one amount: `AUTH_DECIDE`, `AUTH_RECORD` and a `CLEARING` with `part` 0 and `more` 0. "Dropped" means accepted without output. A table of banks shows one field of the PARTY slots after the named TICK; issuers and fields it leaves out are 0. 1 January is day 21,184, 5 January day 21,188. `WORLD.recon_breaks` is 0 at the end of a run unless the example gives it.

## RQ1: one purchase

Run: `R = 19`.

| Record at | Record | Outcome at intake |
|---|---|---|
| 1 Jan 09:30 | purchase: slot 9, 10,000 | approved, emitted |

| After the TICK | Field | issuer 1 | acquirer 1 | acquirer 2 | acquirer 3 | unassigned |
|---|---|---|---|---|---|---|
| 1 Jan 10:00 | `position` | −10,000 | 0 | 0 | 10,000 | 0 |
| 1 Jan 10:00 | `day_net` | −10,000 | 0 | 0 | 10,000 | 0 |
| 1 Jan 10:00 | `last_net` | 0 | 0 | 0 | 0 | 0 |
| 2 Jan 00:00 | `position` | −10,000 | 0 | 0 | 10,000 | 0 |
| 2 Jan 00:00 | `day_net` | 0 | 0 | 0 | 0 | 0 |
| 2 Jan 00:00 | `last_net` | −10,000 | 0 | 0 | 10,000 | 0 |
| 2 Jan 00:00 | `last_day` | 21,184 | 21,184 | 21,184 | 21,184 | 21,184 |
| 3 Jan 00:00 | `position` | −10,000 | 0 | 0 | 10,000 | 0 |
| 3 Jan 00:00 | `last_net` | 0 | 0 | 0 | 0 | 0 |
| 3 Jan 00:00 | `last_day` | 21,185 | 21,185 | 21,185 | 21,185 | 21,185 |

After the TICK of 1 Jan 10:00, slot 9 has `posted` 10,000, `acquirer` 3.

After the TICK of 1 Jan 10:00, slot 3 has `posted_balance` 10,000.

The cardholder owes the issuer 10,000, and the issuer owes bank 3 the same. The step of 2 January 00:00 closes 1 January and moves the net of that day to `last_net`. On 2 January nothing is posted, so the next close puts 0 there. The position stays.

## RQ2: three banks and two issuers

Run: `R = 19`.

| Record at | Record | Outcome at intake |
|---|---|---|
| 1 Jan 08:20 | `ACCOUNT_OPEN`: account 1 | dropped |
| 1 Jan 09:30 | purchase: slot 9, 10,000 | approved, emitted |
| 1 Jan 09:30 | purchase: slot 10, 7,000, merchant 78 | approved, emitted |
| 1 Jan 09:30 | purchase: slot 11, 10,000, merchant 79 | approved, emitted |
| 1 Jan 09:30 | purchase: slot 13, 4,000, merchant 78, account 1 | approved, emitted |

| After the TICK | Field | issuer 1 | issuer 2 | acquirer 1 | acquirer 2 | acquirer 3 | unassigned |
|---|---|---|---|---|---|---|---|
| 1 Jan 10:00 | `position` | −27,000 | −4,000 | 11,000 | 10,000 | 10,000 | 0 |

After the TICK of 1 Jan 10:00, slot 9 has `acquirer` 3.

After the TICK of 1 Jan 10:00, slot 10 has `acquirer` 1.

After the TICK of 1 Jan 10:00, slot 11 has `acquirer` 2.

After the TICK of 1 Jan 10:00, slot 13 has `acquirer` 1.

Issuer 1 owes for account 0: `10,000 + 7,000 + 10,000 = 27,000`. Bank 1 is owed for both accounts: `7,000 + 4,000 = 11,000`. The sum of all is `−27,000 − 4,000 + 11,000 + 10,000 + 10,000 = 0`.

A program that books the 7,000 to bank 2 has `11,000 − 7,000 = 4,000` for bank 1 and `10,000 + 7,000 = 17,000` for bank 2, and its sum is 0 too. Added up from the approvals, bank 1 is owed 11,000, and the mistake shows. A program that books slot 9 to bank 2 and slot 11 to bank 3 has the right positions, since the amounts are equal. Its approvals name a bank that is not their merchant's.

## RQ3: a request through the wrong bank

Run: `R = 19`. The process ends after the CHECKPOINT of 1 Jan 09:45.

| Record at | Record | Outcome at intake |
|---|---|---|
| 1 Jan 09:30 | `AUTH_DECIDE`, then `AUTH_RECORD`: slot 9, 10,000, bank 1 | code 4 |
| 1 Jan 09:45 | `CHECKPOINT` | |
| 1 Jan 09:50 | `AUTH_DECIDE`: slot 9, 10,000, bank 1 | dropped, code 4 stands |
| 1 Jan 09:52 | `AUTH_DECIDE`: slot 9, 10,000 | dropped, code 4 stands |
| 1 Jan 09:55 | `AUTH_DECIDE`, then `AUTH_RECORD`: slot 10, 10,000 | approved, emitted |

| After the TICK | Field | issuer 1 | acquirer 1 | acquirer 2 | acquirer 3 | unassigned |
|---|---|---|---|---|---|---|
| 1 Jan 10:00 | `position` | 0 | 0 | 0 | 0 | 0 |

After the TICK of 1 Jan 10:00, slot 9 has `state` 3, `response` 4, `hold` 0, `acquirer` 0.

After the TICK of 1 Jan 10:00, slot 10 has `state` 1, `response` 1, `hold` 10,000, `acquirer` 0.

After the TICK of 1 Jan 10:00, slot 1 has `open_to_buy` 990,000.

Request 0 finds no route and is answered with code 4. Its number is used up: a repeat gets no second answer, not even through the right bank. The merchant asks again under a new number. A request alone names no bank on the approval, because nothing is owed yet.

## RQ4: the same request under a request limit

Run: `R = 19`.

| Record at | Record | Outcome at intake |
|---|---|---|
| 1 Jan 08:20 | `LIMIT_SET`: 1 | dropped |
| 1 Jan 09:30 | `AUTH_DECIDE`, then `AUTH_RECORD`: slot 9, 10,000, bank 1 | code 4 |
| 1 Jan 09:50 | `AUTH_DECIDE`, then `AUTH_RECORD`: slot 10, 10,000 | code 5 |
| 1 Jan 10:20 | `AUTH_DECIDE`, then `AUTH_RECORD`: slot 11, 10,000, bank 1 | code 4 |

After the TICK of 1 Jan 10:00, slot 1 has `request_limit` 1, `cycle_requests` 1, `limit_next` 2, `open_to_buy` 1,000,000.

After the TICK of 1 Jan 10:00, slot 9 has `state` 3, `response` 4.

After the TICK of 1 Jan 10:00, slot 10 has `state` 3, `response` 5.

After the TICK of 1 Jan 11:00, slot 1 has `cycle_requests` 1, `limit_next` 3.

After the TICK of 1 Jan 11:00, slot 11 has `state` 3, `response` 4.

The limit counts requests before anything else is asked, so the request without a route takes the one place of the cycle. The right one is refused for the limit. The third request is beyond the limit and comes from the wrong bank: the missing route is looked at first. In RQ3, where there is no limit, the right request is approved.

## RQ5: an `AUTH_RECORD` through the wrong bank

Run: `R = 19`.

| Record at | Record | Outcome at intake |
|---|---|---|
| 1 Jan 09:30 | `AUTH_DECIDE`: slot 9, 10,000 | approved, emitted |
| 1 Jan 09:30 | `AUTH_RECORD`: slot 9, 10,000, bank 1 | dropped |
| 1 Jan 09:40 | `CLEARING`: slot 9, 10,000, `part` 0, `more` 0 | dropped |

| After the TICK | Field | issuer 1 | acquirer 1 | acquirer 2 | acquirer 3 | unassigned |
|---|---|---|---|---|---|---|
| 1 Jan 10:00 | `position` | −10,000 | 0 | 0 | 10,000 | 0 |

After the TICK of 1 Jan 10:00, slot 9 has `state` 2, `merchant` 77, `flags` 0, `posted` 10,000, `acquirer` 3.

The bank's number on this leg is read by nobody. The bank that is owed follows from the merchant.

## RQ6: a charge from the wrong bank, then from the right one

Run: `R = 19`. The process ends after the CHECKPOINT of 1 Jan 12:30.

| Record at | Record | Outcome at intake |
|---|---|---|
| 1 Jan 09:30 | `AUTH_DECIDE`, then `AUTH_RECORD`: slot 9, 10,000 | approved, emitted |
| 1 Jan 12:20 | `CLEARING`: slot 9, 10,000, `part` 0, `more` 0, bank 1 | dead letter, reason 11 |
| 1 Jan 12:30 | `CHECKPOINT` | |
| 1 Jan 12:40 | `CLEARING`: slot 9, 10,000, `part` 0, `more` 0, bank 1 | dead letter, reason 11 |
| 2 Jan 12:20 | `CLEARING`: slot 9, 10,000, `part` 0, `more` 0 | dropped |

| After the TICK | Field | issuer 1 | acquirer 1 | acquirer 2 | acquirer 3 | unassigned |
|---|---|---|---|---|---|---|
| 1 Jan 13:00 | `position` | 0 | 0 | 0 | 0 | 0 |
| 2 Jan 13:00 | `position` | −10,000 | 0 | 0 | 10,000 | 0 |
| 2 Jan 13:00 | `day_net` | −10,000 | 0 | 0 | 10,000 | 0 |
| 2 Jan 13:00 | `last_net` | 0 | 0 | 0 | 0 | 0 |

After the TICK of 1 Jan 13:00, slot 9 has `legs` 1, `state` 1, `parts` 0, `clearing_amount` 0, `hold` 10,000, `posted` 0, `acquirer` 0.

After the TICK of 1 Jan 13:00, slot 3 has `posted_balance` 0, `confirmed_holds` 10,000.

After the TICK of 2 Jan 13:00, slot 9 has `legs` 11, `state` 2, `parts` 1, `hold` 0, `posted` 10,000, `acquirer` 3.

After the TICK of 2 Jan 13:00, slot 3 has `posted_balance` 10,000, `confirmed_holds` 0.

After the TICK of 2 Jan 13:00, slot 1 has `open_to_buy` 990,000.

Both dead letters leave the approval as it was, and part 0 stays free for the right bank. The open-to-buy is 990,000 throughout, first because of the hold and then because of the balance.

## RQ7: the right bank comes after the hold has ended

Run: `R = 19`.

| Record at | Record | Outcome at intake |
|---|---|---|
| 1 Jan 09:30 | `AUTH_DECIDE`, then `AUTH_RECORD`: slot 9, 10,000 | approved, emitted |
| 1 Jan 12:20 | `CLEARING`: slot 9, 10,000, `part` 0, `more` 0, bank 1 | dead letter, reason 11 |
| 10 Jan 12:20 | `CLEARING`: slot 9, 10,000, `part` 0, `more` 0 | dropped |

| After the TICK | Field | issuer 1 | acquirer 1 | acquirer 2 | acquirer 3 | unassigned |
|---|---|---|---|---|---|---|
| 9 Jan 00:00 | `position` | 0 | 0 | 0 | 0 | 0 |
| 10 Jan 13:00 | `position` | −10,000 | 0 | 0 | 10,000 | 0 |

After the TICK of 8 Jan 00:00, slot 9 has `state` 1, `hold` 10,000.

After the TICK of 9 Jan 00:00, slot 9 has `state` 4, `hold` 0, `posted` 0, `acquirer` 0.

After the TICK of 9 Jan 00:00, slot 1 has `open_to_buy` 1,000,000.

After the TICK of 10 Jan 13:00, slot 9 has `state` 4, `flags` 4, `posted` 10,000, `acquirer` 3.

After the TICK of 10 Jan 13:00, slot 1 has `open_to_buy` 990,000.

The hold began at 10:00 on 1 January. At 00:00 on 8 January it is 6 days and 14 hours old, at 00:00 on 9 January 7 days and 14 hours, more than `HOLD_DAYS`. The refused charge neither ended it nor made it longer. The right charge is posted in full and marked `AFTER_END`, like any late one.

## RQ8: a charge that names another merchant, then the true one

Run: `R = 19`.

| Record at | Record | Outcome at intake |
|---|---|---|
| 1 Jan 09:30 | `AUTH_DECIDE`, then `AUTH_RECORD`: slot 9, 10,000 | approved, emitted |
| 2 Jan 10:20 | `CLEARING`: slot 9, 10,000, `part` 0, `more` 0, merchant 78 | dropped |
| 2 Jan 12:20 | `CLEARING`: slot 9, 10,000, `part` 0, `more` 0 | dropped |

| After the TICK | Field | issuer 1 | acquirer 1 | acquirer 2 | acquirer 3 | unassigned |
|---|---|---|---|---|---|---|
| 2 Jan 11:00 | `position` | −10,000 | 0 | 0 | 10,000 | 0 |
| 2 Jan 13:00 | `position` | −10,000 | 0 | 0 | 10,000 | 0 |

After the TICK of 2 Jan 11:00, slot 9 has `state` 2, `merchant` 77, `flags` 0, `posted` 10,000, `acquirer` 3.

After the TICK of 2 Jan 13:00, slot 9 has `clearing_amount` 10,000, `posted` 10,000, `acquirer` 3.

The first charge names merchant 78 and that merchant's bank, so nothing in it contradicts itself. It is posted. Bank 3, the bank of the approval's merchant, is owed the money. The second charge is a repeat of part 0 and changes nothing.

## RQ9: only the charge that names another merchant

Run: `R = 19`.

| Record at | Record | Outcome at intake |
|---|---|---|
| 1 Jan 09:30 | `AUTH_DECIDE`, then `AUTH_RECORD`: slot 9, 10,000 | approved, emitted |
| 2 Jan 10:20 | `CLEARING`: slot 9, 10,000, `part` 0, `more` 0, merchant 78 | dropped |

| After the TICK | Field | issuer 1 | acquirer 1 | acquirer 2 | acquirer 3 | unassigned |
|---|---|---|---|---|---|---|
| 2 Jan 11:00 | `position` | −10,000 | 0 | 0 | 10,000 | 0 |

After the TICK of 2 Jan 11:00, slot 9 has `state` 2, `merchant` 77, `flags` 0, `posted` 10,000, `acquirer` 3.

Bank 3 is owed 10,000 that bank 1 claimed. The table is byte for byte the one that a charge naming merchant 77 leaves. Only the input tells the two apart.

## RQ10: parts of one approval through two banks

Run: `R = 19`.

| Record at | Record | Outcome at intake |
|---|---|---|
| 1 Jan 09:30 | `AUTH_DECIDE`, then `AUTH_RECORD`: slot 9, 10,000 | approved, emitted |
| 2 Jan 10:20 | `CLEARING`: slot 9, 6,000, `part` 0, `more` 1, merchant 78 | dropped |
| 3 Jan 10:20 | `CLEARING`: slot 9, 4,000, `part` 1, `more` 0 | dropped |

| After the TICK | Field | issuer 1 | acquirer 1 | acquirer 2 | acquirer 3 | unassigned |
|---|---|---|---|---|---|---|
| 2 Jan 11:00 | `position` | −6,000 | 0 | 0 | 6,000 | 0 |
| 3 Jan 11:00 | `position` | −10,000 | 0 | 0 | 10,000 | 0 |
| 3 Jan 11:00 | `day_net` | −4,000 | 0 | 0 | 4,000 | 0 |
| 3 Jan 11:00 | `last_net` | −6,000 | 0 | 0 | 6,000 | 0 |

After the TICK of 2 Jan 11:00, slot 9 has `state` 1, `hold` 4,000, `posted` 6,000, `acquirer` 3.

After the TICK of 3 Jan 11:00, slot 9 has `state` 2, `parts` 3, `hold` 0, `posted` 10,000, `acquirer` 3.

Bank 1 sent the first part and bank 3 the second. All of it is owed to bank 3.

## RQ11: a part from the wrong bank between two right ones

Run: `R = 19`.

| Record at | Record | Outcome at intake |
|---|---|---|
| 1 Jan 09:30 | `AUTH_DECIDE`, then `AUTH_RECORD`: slot 9, 10,000 | approved, emitted |
| 2 Jan 10:20 | `CLEARING`: slot 9, 6,000, `part` 0, `more` 1 | dropped |
| 2 Jan 12:20 | `CLEARING`: slot 9, 4,000, `part` 1, `more` 0, bank 2 | dead letter, reason 11 |
| 3 Jan 10:20 | `CLEARING`: slot 9, 4,000, `part` 1, `more` 0 | dropped |

| After the TICK | Field | issuer 1 | acquirer 1 | acquirer 2 | acquirer 3 | unassigned |
|---|---|---|---|---|---|---|
| 2 Jan 13:00 | `position` | −6,000 | 0 | 0 | 6,000 | 0 |
| 3 Jan 11:00 | `position` | −10,000 | 0 | 0 | 10,000 | 0 |

After the TICK of 2 Jan 13:00, slot 9 has `legs` 3, `state` 1, `parts` 1, `hold` 4,000, `posted` 6,000.

After the TICK of 3 Jan 11:00, slot 9 has `legs` 11, `state` 2, `parts` 3, `hold` 0, `posted` 10,000.

The refused part said that no more would follow. It is not heard: the approval stays open and holds the remaining 4,000.

## RQ12: another merchant charges more than was approved

Run: `R = 19`.

| Record at | Record | Outcome at intake |
|---|---|---|
| 1 Jan 09:30 | `AUTH_DECIDE`, then `AUTH_RECORD`: slot 9, 10,000 | approved, emitted |
| 2 Jan 10:20 | `CLEARING`: slot 9, 12,000, `part` 0, `more` 0, merchant 78 | dropped |
| 2 Jan 12:20 | `CLEARING`: slot 9, 10,000, `part` 0, `more` 0 | dropped |

| After the TICK | Field | issuer 1 | acquirer 1 | acquirer 2 | acquirer 3 | unassigned |
|---|---|---|---|---|---|---|
| 2 Jan 13:00 | `position` | −12,000 | 0 | 0 | 12,000 | 0 |

After the TICK of 2 Jan 13:00, slot 9 has `state` 2, `flags` 2, `posted` 12,000, `acquirer` 3.

The cardholder is charged 12,000, and bank 3 is owed `12,000 − 10,000 = 2,000` more than its merchant sold. The mark is `OVER_CLEARED`, that of any charge above its approval.

## RQ13: a charge without a record of its request

Run: `R = 19`.

| Record at | Record | Outcome at intake |
|---|---|---|
| 1 Jan 09:30 | `AUTH_DECIDE`: slot 9, 10,000 | approved, emitted |
| 1 Jan 12:20 | `CLEARING`: slot 9, 6,000, `part` 0, `more` 1 | dropped |
| 1 Jan 14:20 | `AUTH_RECORD`: slot 9, 10,000 | dropped |
| 2 Jan 10:20 | `CLEARING`: slot 9, 4,000, `part` 1, `more` 0 | dropped |

| After the TICK | Field | issuer 1 | acquirer 1 | acquirer 2 | acquirer 3 | unassigned |
|---|---|---|---|---|---|---|
| 1 Jan 13:00 | `position` | −6,000 | 0 | 0 | 0 | 6,000 |
| 2 Jan 11:00 | `position` | −10,000 | 0 | 0 | 0 | 10,000 |
| 2 Jan 11:00 | `day_net` | −4,000 | 0 | 0 | 0 | 4,000 |
| 2 Jan 11:00 | `last_net` | −6,000 | 0 | 0 | 0 | 6,000 |

After the TICK of 1 Jan 13:00, slot 9 has `legs` 2, `merchant` 0, `state` 2, `flags` 1, `posted` 6,000, `acquirer` 4.

After the TICK of 2 Jan 11:00, slot 9 has `legs` 11, `merchant` 77, `state` 2, `flags` 5, `posted` 10,000, `acquirer` 4.

After the TICK of 2 Jan 11:00, slot 0 has `recon_breaks` 1.

When the first part is posted, the slot does not say who the merchant is. The clearing names merchant 77, but its word is not taken for the approval. The money is owed to the unassigned bank, and stays so for the whole approval when the record comes later. `flags` is `NO_APPROVAL` 1 plus, for the second part, `AFTER_END` 4. The break in the reconciliation is that of the missing record.

## RQ14: the record comes in the window of the charge

Run: `R = 19`.

| Record at | Record | Outcome at intake |
|---|---|---|
| 1 Jan 09:30 | `AUTH_DECIDE`: slot 9, 10,000 | approved, emitted |
| 1 Jan 09:40 | `CLEARING`: slot 9, 10,000, `part` 0, `more` 0, merchant 78 | dropped |
| 1 Jan 09:50 | `AUTH_RECORD`: slot 9, 10,000 | dropped |

| After the TICK | Field | issuer 1 | acquirer 1 | acquirer 2 | acquirer 3 | unassigned |
|---|---|---|---|---|---|---|
| 1 Jan 10:00 | `position` | −10,000 | 0 | 0 | 10,000 | 0 |

After the TICK of 1 Jan 10:00, slot 9 has `state` 2, `flags` 0, `posted` 10,000, `acquirer` 3.

The step looks at the slot when it posts, and by then the record is there. The order within the window does not count.

## RQ15: a declined request that is charged all the same

Run: `R = 19`.

| Record at | Record | Outcome at intake |
|---|---|---|
| 1 Jan 09:30 | `AUTH_DECIDE`, then `AUTH_RECORD`: slot 9, 1,200,000 | code 2 |
| 1 Jan 09:40 | `CLEARING`: slot 9, 1,200,000, `part` 0, `more` 0 | dropped |

| After the TICK | Field | issuer 1 | acquirer 1 | acquirer 2 | acquirer 3 | unassigned |
|---|---|---|---|---|---|---|
| 1 Jan 10:00 | `position` | −1,200,000 | 0 | 0 | 1,200,000 | 0 |

After the TICK of 1 Jan 10:00, slot 9 has `state` 3, `flags` 1, `posted` 1,200,000, `acquirer` 3.

`NO_APPROVAL` does not mean that the bank is unknown. The record is there, so its merchant's bank is owed.

## RQ16: a refund from the wrong bank

Run: `R = 19`. The process ends after the CHECKPOINT of 10 Jan 10:30.

| Record at | Record | Outcome at intake |
|---|---|---|
| 1 Jan 09:30 | purchase: slot 9, 60,000 | approved, emitted |
| 10 Jan 10:20 | `REFUND`: slot 17, 60,000 for slot 9, bank 1 | dropped |
| 10 Jan 10:30 | `CHECKPOINT` | |
| 10 Jan 10:40 | `REFUND`: slot 17, 60,000 for slot 9 | dropped |
| 26 Jan 10:20 | `REFUND`: slot 17, 60,000 for slot 9 | dropped |

| After the TICK | Field | issuer 1 | acquirer 1 | acquirer 2 | acquirer 3 | unassigned |
|---|---|---|---|---|---|---|
| 10 Jan 10:00 | `position` | −60,000 | 0 | 0 | 60,000 | 0 |
| 10 Jan 11:00 | `position` | 0 | 0 | 0 | 0 | 0 |
| 10 Jan 11:00 | `day_net` | 60,000 | 0 | 0 | −60,000 | 0 |
| 11 Jan 00:00 | `last_net` | 60,000 | 0 | 0 | −60,000 | 0 |
| 26 Jan 11:00 | `position` | 0 | 0 | 0 | 0 | 0 |

After the TICK of 10 Jan 11:00, slot 17 has `wrong_bank` 1, `state` 1, `marks` 0.

After the TICK of 25 Jan 00:00, slot 3 has `posted_balance` 0, `past_due` 0, `cycle_late_fee` 0.

After the TICK of 26 Jan 11:00, slot 17 has `wrong_bank` 1, `state` 1.

After the TICK of 26 Jan 11:00, slot 3 has `posted_balance` 0.

`statement(0, 0)`, slot 5: `new_balance` 60,000, `minimum_due` 2,500.

The refund is credited at once and booked against bank 3, the bank of the merchant it names, although bank 1 sent it. Nothing is required on the due day, 24 January. Had it been refused until the right bank sent it on 26 January, the account would have been past due on 25 January with a late fee of 2,500 for goods that had gone back. The right bank's two repeats bear a number that is taken. They change nothing, and the mark stays.

## RQ17: two refunds, one marked

Run: `R = 19`.

| Record at | Record | Outcome at intake |
|---|---|---|
| 1 Jan 09:30 | purchase: slot 9, 60,000 | approved, emitted |
| 10 Jan 10:20 | `REFUND`: slot 17, 20,000 for slot 9 | dropped |
| 10 Jan 10:30 | `REFUND`: slot 17, 20,000 for slot 9, bank 1 | dropped |
| 10 Jan 10:40 | `REFUND`: slot 18, 10,000 for slot 9, bank 2 | dropped |

| After the TICK | Field | issuer 1 | acquirer 1 | acquirer 2 | acquirer 3 | unassigned |
|---|---|---|---|---|---|---|
| 10 Jan 11:00 | `position` | −30,000 | 0 | 0 | 30,000 | 0 |

After the TICK of 10 Jan 11:00, slot 17 has `wrong_bank` 0, `state` 1.

After the TICK of 10 Jan 11:00, slot 18 has `wrong_bank` 1, `state` 1.

After the TICK of 10 Jan 11:00, slot 3 has `posted_balance` 30,000.

`60,000 − 20,000 − 10,000 = 30,000`. The mark is that of the first record with a number. The repeat through bank 1 does not set it.

## RQ18: a refund of an earlier day's purchase

Run: `R = 19`.

| Record at | Record | Outcome at intake |
|---|---|---|
| 1 Jan 09:30 | purchase: slot 9, 10,000 | approved, emitted |
| 5 Jan 09:30 | purchase: slot 10, 3,000 | approved, emitted |
| 5 Jan 12:20 | `REFUND`: slot 17, 4,000 for slot 9 | dropped |

| After the TICK | Field | issuer 1 | acquirer 1 | acquirer 2 | acquirer 3 | unassigned |
|---|---|---|---|---|---|---|
| 5 Jan 13:00 | `position` | −9,000 | 0 | 0 | 9,000 | 0 |
| 5 Jan 13:00 | `day_net` | 1,000 | 0 | 0 | −1,000 | 0 |
| 6 Jan 00:00 | `last_net` | 1,000 | 0 | 0 | −1,000 | 0 |
| 6 Jan 00:00 | `last_day` | 21,188 | 21,188 | 21,188 | 21,188 | 21,188 |

The position is `10,000 + 3,000 − 4,000 = 9,000`. The net of 5 January holds what that day booked, `3,000 − 4,000 = −1,000`: for the day bank 3 owes, although over the run it is owed. The net of 1 January is not corrected.

## RQ19: a refund that names another merchant than its purchase

Run: `R = 19`.

| Record at | Record | Outcome at intake |
|---|---|---|
| 1 Jan 09:30 | purchase: slot 9, 10,000 | approved, emitted |
| 5 Jan 12:20 | `REFUND`: slot 17, 10,000 for slot 9, merchant 78 | dropped |

| After the TICK | Field | issuer 1 | acquirer 1 | acquirer 2 | acquirer 3 | unassigned |
|---|---|---|---|---|---|---|
| 5 Jan 13:00 | `position` | 0 | −10,000 | 0 | 10,000 | 0 |

After the TICK of 5 Jan 13:00, slot 17 has `merchant` 78, `wrong_bank` 0, `state` 1, `marks` 0.

After the TICK of 5 Jan 13:00, slot 3 has `posted_balance` 0.

The refund comes from the bank of the merchant it names, so it is not marked. It is booked to that bank, whatever the purchase says. Both merchants are in the table, on slots 9 and 17, and whoever compares them sees the difference.

## RQ20: a refund for no purchase

Run: `R = 19`.

| Record at | Record | Outcome at intake |
|---|---|---|
| 5 Jan 12:20 | `REFUND`: slot 17, 5,000 for no purchase, merchant 79 | dropped |

| After the TICK | Field | issuer 1 | acquirer 1 | acquirer 2 | acquirer 3 | unassigned |
|---|---|---|---|---|---|---|
| 5 Jan 13:00 | `position` | 5,000 | 0 | −5,000 | 0 | 0 |

After the TICK of 5 Jan 13:00, slot 3 has `posted_balance` −5,000.

After the TICK of 5 Jan 13:00, slot 1 has `open_to_buy` 1,005,000.

A bank's position goes below 0: it has given back more than was posted for its merchants. No rule stops that, as none stops the refund.

## RQ21: two refunds that give back too much

Run: `R = 19`.

| Record at | Record | Outcome at intake |
|---|---|---|
| 1 Jan 09:30 | purchase: slot 9, 10,000 | approved, emitted |
| 5 Jan 10:20 | `REFUND`: slot 17, 8,000 for slot 9 | dropped |
| 5 Jan 10:20 | `REFUND`: slot 18, 8,000 for slot 9, bank 1 | dropped |

| After the TICK | Field | issuer 1 | acquirer 1 | acquirer 2 | acquirer 3 | unassigned |
|---|---|---|---|---|---|---|
| 5 Jan 11:00 | `position` | 6,000 | 0 | 0 | −6,000 | 0 |

After the TICK of 5 Jan 11:00, slot 17 has `wrong_bank` 0, `marks` 0.

After the TICK of 5 Jan 11:00, slot 18 has `wrong_bank` 1, `marks` 1.

After the TICK of 5 Jan 11:00, slot 3 has `posted_balance` −6,000.

`10,000 − 8,000 − 8,000 = −6,000`. The two marks are independent: `wrong_bank` stands in byte 2, `OVER_REFUNDED` in `marks`.

## RQ22: a refund of a purchase that nobody is owed for

Run: `R = 19`.

| Record at | Record | Outcome at intake |
|---|---|---|
| 1 Jan 09:30 | `AUTH_DECIDE`: slot 9, 10,000 | approved, emitted |
| 1 Jan 09:40 | `CLEARING`: slot 9, 10,000, `part` 0, `more` 0 | dropped |
| 5 Jan 12:20 | `REFUND`: slot 17, 10,000 for slot 9 | dropped |

| After the TICK | Field | issuer 1 | acquirer 1 | acquirer 2 | acquirer 3 | unassigned |
|---|---|---|---|---|---|---|
| 1 Jan 10:00 | `position` | −10,000 | 0 | 0 | 0 | 10,000 |
| 5 Jan 13:00 | `position` | 0 | 0 | 0 | −10,000 | 10,000 |

After the TICK of 5 Jan 13:00, slot 9 has `acquirer` 4.

After the TICK of 5 Jan 13:00, slot 0 has `recon_breaks` 1.

The refund names its merchant and is booked to that merchant's bank. The charge could not be booked there. The issuer is even, and what bank 3 owes is what stands under the unassigned bank.

## RQ23: a reversal from the wrong bank

Run: `R = 19`. The process ends after the CHECKPOINT of 1 Jan 12:30.

| Record at | Record | Outcome at intake |
|---|---|---|
| 1 Jan 09:30 | `AUTH_DECIDE`, then `AUTH_RECORD`: slot 9, 600,000 | approved, emitted |
| 1 Jan 12:20 | `REVERSAL`: slot 9, 600,000, bank 1 | dropped |
| 1 Jan 12:30 | `CHECKPOINT` | |
| 1 Jan 12:40 | `REVERSAL`: slot 9, 600,000, bank 1 | dropped |
| 1 Jan 14:20 | `AUTH_DECIDE`, then `AUTH_RECORD`: slot 10, 500,000 | approved, emitted |

| After the TICK | Field | issuer 1 | acquirer 1 | acquirer 2 | acquirer 3 | unassigned |
|---|---|---|---|---|---|---|
| 1 Jan 15:00 | `position` | 0 | 0 | 0 | 0 | 0 |

After the TICK of 1 Jan 13:00, slot 9 has `state` 5, `reversed_amount` 600,000, `hold` 0, `acquirer` 0.

After the TICK of 1 Jan 13:00, slot 1 has `open_to_buy` 1,000,000.

After the TICK of 1 Jan 15:00, slot 1 has `open_to_buy` 500,000.

Had the reversal been refused, only `1,000,000 − 600,000 = 400,000` would be free at 14:20, and the second purchase would be declined.

## RQ24: a charge after such a reversal

Run: `R = 19`.

| Record at | Record | Outcome at intake |
|---|---|---|
| 1 Jan 09:30 | `AUTH_DECIDE`, then `AUTH_RECORD`: slot 9, 30,000 | approved, emitted |
| 1 Jan 12:20 | `REVERSAL`: slot 9, 30,000, bank 1 | dropped |
| 2 Jan 12:20 | `CLEARING`: slot 9, 30,000, `part` 0, `more` 0 | dropped |

| After the TICK | Field | issuer 1 | acquirer 1 | acquirer 2 | acquirer 3 | unassigned |
|---|---|---|---|---|---|---|
| 2 Jan 13:00 | `position` | −30,000 | 0 | 0 | 30,000 | 0 |

After the TICK of 2 Jan 13:00, slot 9 has `state` 5, `flags` 6, `posted` 30,000, `acquirer` 3.

`flags` is `OVER_CLEARED` 2 plus `AFTER_END` 4, as after a reversal from the right bank.

## RQ25: a step that closes three days

Run: `R = 19`. No TICK after 1 Jan 09:00 and before 4 Jan 00:00.

| Record at | Record | Outcome at intake |
|---|---|---|
| 1 Jan 09:30 | purchase: slot 9, 10,000 | approved, emitted |
| 2 Jan 09:30 | purchase: slot 10, 5,000, merchant 78 | approved, emitted |
| 3 Jan 09:30 | purchase: slot 11, 2,000 | approved, emitted |

| After the TICK | Field | issuer 1 | acquirer 1 | acquirer 2 | acquirer 3 | unassigned |
|---|---|---|---|---|---|---|
| 4 Jan 00:00 | `position` | −17,000 | 5,000 | 0 | 12,000 | 0 |
| 4 Jan 00:00 | `day_net` | 0 | 0 | 0 | 0 | 0 |
| 4 Jan 00:00 | `last_net` | −17,000 | 5,000 | 0 | 12,000 | 0 |
| 4 Jan 00:00 | `last_day` | 21,186 | 21,186 | 21,186 | 21,186 | 21,186 |
| 5 Jan 00:00 | `last_net` | 0 | 0 | 0 | 0 | 0 |
| 5 Jan 00:00 | `last_day` | 21,187 | 21,187 | 21,187 | 21,187 | 21,187 |

One step posts what three days brought and closes them all. The net of all three stands under the last, 3 January. The table does not say how much of it belongs to which day.

## RQ26: a midnight without a TICK

Run: `R = 19`. No TICK after 1 Jan 22:00 and before 2 Jan 06:00.

| Record at | Record | Outcome at intake |
|---|---|---|
| 1 Jan 20:30 | purchase: slot 9, 10,000 | approved, emitted |
| 1 Jan 23:30 | purchase: slot 10, 4,000 | approved, emitted |
| 2 Jan 05:30 | purchase: slot 11, 3,000 | approved, emitted |

| After the TICK | Field | issuer 1 | acquirer 1 | acquirer 2 | acquirer 3 | unassigned |
|---|---|---|---|---|---|---|
| 1 Jan 21:00 | `day_net` | −10,000 | 0 | 0 | 10,000 | 0 |
| 2 Jan 06:00 | `day_net` | 0 | 0 | 0 | 0 | 0 |
| 2 Jan 06:00 | `last_net` | −17,000 | 0 | 0 | 17,000 | 0 |
| 2 Jan 06:00 | `last_day` | 21,184 | 21,184 | 21,184 | 21,184 | 21,184 |
| 3 Jan 00:00 | `last_net` | 0 | 0 | 0 | 0 | 0 |

The step of 06:00 posts first and closes 1 January afterwards. The 3,000 of the morning of 2 January therefore stand in the net of 1 January: `10,000 + 4,000 + 3,000 = 17,000`.

## RQ27: the day of a charge is the day of its step

Run: `R = 19`.

| Record at | Record | Outcome at intake |
|---|---|---|
| 1 Jan 09:30 | `AUTH_DECIDE`, then `AUTH_RECORD`: slot 9, 10,000 | approved, emitted |
| 1 Jan 23:30 | purchase: slot 10, 2,000 | approved, emitted |
| 2 Jan 00:20 | `CLEARING`: slot 9, 10,000, `part` 0, `more` 0, stamped 1 Jan 23:30 | dropped |

| After the TICK | Field | issuer 1 | acquirer 1 | acquirer 2 | acquirer 3 | unassigned |
|---|---|---|---|---|---|---|
| 2 Jan 00:00 | `last_net` | −2,000 | 0 | 0 | 2,000 | 0 |
| 2 Jan 01:00 | `day_net` | −10,000 | 0 | 0 | 10,000 | 0 |
| 3 Jan 00:00 | `position` | −12,000 | 0 | 0 | 12,000 | 0 |
| 3 Jan 00:00 | `last_net` | −10,000 | 0 | 0 | 10,000 | 0 |

Both charges bear the time 23:30 of 1 January. The first is posted by the step that closes the day and counts for it. The second comes after that step and counts for 2 January. The stamp decides nothing.

## RQ28: the process ends in the middle of a day

Run: `R = 19`. The process ends after the CHECKPOINT of 1 Jan 12:30.

| Record at | Record | Outcome at intake |
|---|---|---|
| 1 Jan 09:30 | purchase: slot 9, 10,000 | approved, emitted |
| 1 Jan 12:20 | purchase: slot 10, 5,000 | approved, emitted |
| 1 Jan 12:30 | `CHECKPOINT` | |
| 1 Jan 14:20 | purchase: slot 11, 1,000, merchant 78 | approved, emitted |

| After the TICK | Field | issuer 1 | acquirer 1 | acquirer 2 | acquirer 3 | unassigned |
|---|---|---|---|---|---|---|
| 1 Jan 10:00 | `day_net` | −10,000 | 0 | 0 | 10,000 | 0 |
| 1 Jan 13:00 | `day_net` | −15,000 | 0 | 0 | 15,000 | 0 |
| 1 Jan 15:00 | `day_net` | −16,000 | 1,000 | 0 | 15,000 | 0 |
| 2 Jan 00:00 | `last_net` | −16,000 | 1,000 | 0 | 15,000 | 0 |
| 2 Jan 00:00 | `position` | −16,000 | 1,000 | 0 | 15,000 | 0 |

At the CHECKPOINT the first purchase is booked and the second waits on its slot. The next process reads both from the table. The day's net goes on from 10,000, and nothing is booked twice.

## RQ29: a payment and a late fee move no position

Run: `R = 19`.

| Record at | Record | Outcome at intake |
|---|---|---|
| 1 Jan 09:30 | purchase: slot 9, 60,000 | approved, emitted |
| 10 Jan 10:20 | `PAYMENT`: number 0, 1,000 | dropped |

| After the TICK | Field | issuer 1 | acquirer 1 | acquirer 2 | acquirer 3 | unassigned |
|---|---|---|---|---|---|---|
| 10 Jan 11:00 | `position` | −60,000 | 0 | 0 | 60,000 | 0 |
| 10 Jan 11:00 | `day_net` | 0 | 0 | 0 | 0 | 0 |
| 25 Jan 00:00 | `position` | −60,000 | 0 | 0 | 60,000 | 0 |
| 25 Jan 00:00 | `last_net` | 0 | 0 | 0 | 0 | 0 |

After the TICK of 25 Jan 00:00, slot 3 has `posted_balance` 61,500, `past_due` 1, `cycle_late_fee` 2,500.

The cardholder owes `60,000 − 1,000 + 2,500 = 61,500`. The issuer owes bank 3 what was bought, 60,000. The payment and the fee are between the cardholder and the issuer.

## RQ30: one acquirer

Run: `R = 19`, `Q = 1`.

| Record at | Record | Outcome at intake |
|---|---|---|
| 1 Jan 09:30 | purchase: slot 9, 10,000 | approved, emitted |
| 1 Jan 09:30 | `AUTH_DECIDE`, then `AUTH_RECORD`: slot 10, 5,000, merchant 78 | approved, emitted |
| 1 Jan 09:40 | `CLEARING`: slot 10, 5,000, `part` 0, `more` 0, merchant 78, bank 2 | dead letter, reason 11 |
| 1 Jan 09:50 | `AUTH_DECIDE`: slot 11, 1,000 | approved, emitted |
| 1 Jan 09:50 | `CLEARING`: slot 11, 1,000, `part` 0, `more` 0 | dropped |

| After the TICK | Field | issuer 1 | acquirer 1 | unassigned |
|---|---|---|---|---|
| 1 Jan 10:00 | `position` | −11,000 | 10,000 | 1,000 |

After the TICK of 1 Jan 10:00, slot 9 has `acquirer` 1.

After the TICK of 1 Jan 10:00, slot 10 has `posted` 0, `acquirer` 0.

After the TICK of 1 Jan 10:00, slot 11 has `posted` 1,000, `acquirer` 2.

After the TICK of 1 Jan 10:00, slot 30 has `position` 1,000.

After the TICK of 1 Jan 10:00, slot 0 has `recon_breaks` 1.

The table has `25 + 4 + 1 + 1 = 31` slots. Every merchant belongs to bank `1 + (m mod 1) = 1`, and the unassigned bank has the number 2 and slot 30. A record that names bank 2 comes from the wrong bank: the unassigned bank sends nothing.

## RQ31: numbers that no bank has

Run: `R = 19`.

| Record at | Record | Outcome at intake |
|---|---|---|
| 1 Jan 09:30 | `AUTH_DECIDE`, then `AUTH_RECORD`: slot 9, 10,000, bank 0 | code 4 |
| 1 Jan 09:30 | `AUTH_DECIDE`, then `AUTH_RECORD`: slot 10, 10,000, bank 4 | code 4 |
| 1 Jan 09:30 | `AUTH_DECIDE`, then `AUTH_RECORD`: slot 12, 10,000, bank 259 | code 4 |
| 1 Jan 09:30 | `AUTH_DECIDE`, then `AUTH_RECORD`: slot 11, 10,000 | approved, emitted |
| 1 Jan 09:40 | `CLEARING`: slot 11, 10,000, `part` 0, `more` 0, bank 0 | dead letter, reason 11 |
| 1 Jan 09:40 | `CLEARING`: slot 11, 10,000, `part` 0, `more` 0, bank 4 | dead letter, reason 11 |
| 1 Jan 09:40 | `CLEARING`: slot 11, 10,000, `part` 0, `more` 0, bank 65,535 | dead letter, reason 11 |
| 1 Jan 09:40 | `CLEARING`: slot 11, 10,000, `part` 0, `more` 0, bank 259 | dead letter, reason 11 |
| 1 Jan 09:50 | `REFUND`: slot 17, 3,000 for no purchase, bank 0 | dropped |
| 1 Jan 09:50 | `REFUND`: slot 18, 2,000 for no purchase, bank 4 | dropped |
| 1 Jan 09:50 | `REFUND`: slot 19, 1,000 for no purchase, bank 259 | dropped |
| 1 Jan 09:50 | `REVERSAL`: slot 11, 4,000, bank 0 | dropped |

| After the TICK | Field | issuer 1 | acquirer 1 | acquirer 2 | acquirer 3 | unassigned |
|---|---|---|---|---|---|---|
| 1 Jan 10:00 | `position` | 6,000 | 0 | 0 | −6,000 | 0 |

After the TICK of 1 Jan 10:00, slot 11 has `state` 1, `hold` 6,000, `posted` 0.

After the TICK of 1 Jan 10:00, slot 17 has `wrong_bank` 1.

After the TICK of 1 Jan 10:00, slot 18 has `wrong_bank` 1.

After the TICK of 1 Jan 10:00, slot 19 has `wrong_bank` 1.

Every number but the right one is wrong, and none has a meaning of its own. The number 259 is `256 + 3`: a program that reads one byte of it sees bank 3, the right one. The refunds are booked to bank 3, that of merchant 77.

## RQ32: the ends of the merchant numbers

Run: `R = 19`.

| Record at | Record | Outcome at intake |
|---|---|---|
| 1 Jan 09:30 | purchase: slot 9, 10,000, merchant 4,294,967,295 | approved, emitted |
| 1 Jan 09:30 | purchase: slot 10, 5,000, merchant 0 | approved, emitted |

| After the TICK | Field | issuer 1 | acquirer 1 | acquirer 2 | acquirer 3 | unassigned |
|---|---|---|---|---|---|---|
| 1 Jan 10:00 | `position` | −15,000 | 15,000 | 0 | 0 | 0 |

After the TICK of 1 Jan 10:00, slot 9 has `acquirer` 1.

After the TICK of 1 Jan 10:00, slot 10 has `merchant` 0, `acquirer` 1.

`4,294,967,295 = 3 × 1,431,655,765`, so the greatest number belongs to bank 1, as merchant 0 does. A merchant 0 on a slot with its record is a merchant. Whether the record came is said by bit 0 of `legs`.

## RQ33: records addressed to a bank

Run: `R = 19`.

| Record at | Record | Outcome at intake |
|---|---|---|
| 1 Jan 09:30 | `REFUND`: slot 25, 5,000 for no purchase, `account_slot` 3 | dead letter, reason 11 |
| 1 Jan 09:30 | `REFUND`: slot 25, 5,000 for no purchase, account 1 | dead letter, reason 11 |
| 1 Jan 09:30 | `REFUND`: slot 31, 5,000 for no purchase, `account_slot` 4 | dead letter, reason 11 |
| 1 Jan 09:30 | `CLEARING`: slot 31, 5,000, `part` 0, `more` 0, `account_slot` 6 | dead letter, reason 11 |
| 1 Jan 09:30 | `REVERSAL`: slot 31, 5,000, `account_slot` 6 | dead letter, reason 11 |
| 1 Jan 09:30 | `REFUND`: slot 33, 5,000 for no purchase, `account_slot` 5 | dead letter, reason 8 |

| After the TICK | Field | issuer 1 | acquirer 1 | acquirer 2 | acquirer 3 | unassigned |
|---|---|---|---|---|---|---|
| 1 Jan 10:00 | `position` | 0 | 0 | 0 | 0 | 0 |

If the REFUND slots went on behind slot 24, slot 25 would be the first place of an account 2, whose AUTH slot would be 3. The run has no such account, and slot 25 is issuer 1. Slot 32 is the last of the table.

## RQ34: the bytes around the number

Run: `R = 19`.

| Record at | Record | Outcome at intake |
|---|---|---|
| 1 Jan 09:30 | `AUTH_DECIDE`: slot 9, 10,000, payload byte 38 set to 1 | dead letter, reason 11 |
| 1 Jan 09:30 | `AUTH_DECIDE`: slot 9, 10,000, payload byte 35 set to 1 | dead letter, reason 11 |
| 1 Jan 09:30 | `AUTH_DECIDE`, then `AUTH_RECORD`: slot 9, 10,000 | approved, emitted |
| 1 Jan 09:40 | `AUTH_RECORD`: slot 9, 10,000, payload byte 38 set to 1 | dead letter, reason 11 |
| 1 Jan 09:40 | `CLEARING`: slot 9, 10,000, `part` 0, `more` 0, payload byte 38 set to 1 | dead letter, reason 11 |
| 1 Jan 09:40 | `CLEARING`: slot 9, 10,000, `part` 0, `more` 0, payload byte 18 set to 1 | dead letter, reason 11 |
| 1 Jan 09:40 | `REVERSAL`: slot 9, 10,000, payload byte 38 set to 1 | dead letter, reason 11 |
| 1 Jan 09:40 | `REFUND`: slot 17, 10,000 for slot 9, payload byte 38 set to 1 | dead letter, reason 11 |
| 1 Jan 09:40 | `REFUND`: slot 17, 10,000 for slot 9, payload byte 16 set to 1 | dead letter, reason 11 |

After the TICK of 1 Jan 10:00, slot 9 has `legs` 1, `state` 1, `hold` 10,000, `posted` 0.

After the TICK of 1 Jan 10:00, slot 17 has `legs` 0, `state` 0.

Version 19 reads two bytes that version 9 wants to be 0, and no others.

## RQ35: a version without acquirers

Run: `R = 9`.

| Record at | Record | Outcome at intake |
|---|---|---|
| 1 Jan 09:30 | purchase: slot 9, 10,000 | approved, emitted |
| 1 Jan 09:30 | `AUTH_DECIDE`, then `AUTH_RECORD`: slot 10, 10,000, bank 3 | dead letter, reason 11 |
| 1 Jan 09:40 | `CLEARING`: slot 9, 10,000, `part` 1, `more` 0, bank 3 | dead letter, reason 11 |
| 1 Jan 09:40 | `REVERSAL`: slot 9, 10,000, bank 3 | dead letter, reason 11 |
| 1 Jan 09:40 | `REFUND`: slot 17, 10,000 for slot 9, bank 3 | dead letter, reason 11 |
| 1 Jan 09:50 | `REFUND`: slot 25, 10,000 for no purchase, account 1 | dead letter, reason 8 |

After the TICK of 1 Jan 10:00, slot 9 has `posted` 10,000, `acquirer` 0.

After the TICK of 1 Jan 10:00, slot 17 has `legs` 0.

In version 9 the two bytes have to be 0, and the table ends with slot 24.

## RQ36: a request refused for its bank is a request without a route

Run: `R = 19`.

| Record at | Record | Outcome at intake |
|---|---|---|
| 1 Jan 09:30 | `AUTH_DECIDE`, then `AUTH_RECORD`: slot 13, 10,000, account 1 | code 3 |
| 1 Jan 09:40 | `AUTH_DECIDE`, then `AUTH_RECORD`: slot 14, 10,000, account 1, bank 1 | code 4 |
| 1 Jan 09:50 | `AUTH_DECIDE`, then `AUTH_RECORD`: slot 9, 2,000,000, bank 1 | code 4 |

After the TICK of 1 Jan 10:00, slot 13 has `state` 3, `response` 3.

After the TICK of 1 Jan 10:00, slot 14 has `state` 3, `response` 4.

After the TICK of 1 Jan 10:00, slot 9 has `state` 3, `response` 4.

Account 1 is not open, and the second request of account 0 is above the credit limit. The missing route is looked at before either.

## RQ37: run parameters

A run with `DAYS = 60` and the other parameters of the examples is accepted or refused as follows.

| `R` | `N` | `F` | `A` | `I` | `Q` | Outcome |
|---|---|---|---|---|---|---|
| 19 | 4 | 4 | 2 | 4 | 1 | accepted |
| 19 | 4 | 4 | 2 | 4 | 0 | refused |
| 19 | 4 | 4 | 2 | 4 | 65,534 | accepted |
| 19 | 4 | 4 | 2 | 4 | 65,535 | refused |
| 19 | 4 | 4 | 2 | 65,535 | 3 | accepted |
| 19 | 1 | 65,535 | 65,532 | 4 | 9 | accepted |
| 19 | 1 | 65,535 | 65,532 | 4 | 10 | refused |
| 9 | 1 | 65,535 | 65,532 | 4 | 10 | accepted |
| 9 | 4 | 4 | 2 | 4 | 0 | accepted |
| 10 | 4 | 4 | 2 | 4 | 3 | refused |
| 18 | 4 | 4 | 2 | 4 | 3 | refused |

With two statements an account has `2 + 2 + 1 + 65,535 = 65,540` slots in the sixth to eighth row. `1 + 65,532 × 65,540 = 4,294,967,281`, and the banks add `4 + 9 + 1 = 14`: together `4,294,967,295 = 2^32 − 1`, the bound itself. One bank more goes beyond it. Version 9 does not read `Q`.

## RQ38: a version that changes during the run

The table has `I + Q + 1` slots more than that of any version before, so no image of another version fits it. A program that is asked for another version than the manifest's refuses before it applies a record (`NC-GYM-CARD-RULES-SWITCH-037`), and no file of the run changes.

| `rules_version` in the manifest | Version to apply | Outcome |
|---|---|---|
| 19 | none given | runs with version 19 |
| 19 | 19 | runs with version 19 |
| 19 | 9 | refused |
| 19 | 5 | refused |
| 9 | 19 | refused |
| 4 | 19 | refused |

## RQ39: a charge of one cent that names another merchant

Run: `R = 19`.

| Record at | Record | Outcome at intake |
|---|---|---|
| 1 Jan 09:30 | `AUTH_DECIDE`, then `AUTH_RECORD`: slot 9, 10,000 | approved, emitted |
| 2 Jan 10:20 | `CLEARING`: slot 9, 1, `part` 0, `more` 0, merchant 78 | dropped |
| 2 Jan 12:20 | `CLEARING`: slot 9, 10,000, `part` 0, `more` 0 | dropped |

| After the TICK | Field | issuer 1 | acquirer 1 | acquirer 2 | acquirer 3 | unassigned |
|---|---|---|---|---|---|---|
| 2 Jan 11:00 | `position` | −1 | 0 | 0 | 1 | 0 |
| 2 Jan 13:00 | `position` | −1 | 0 | 0 | 1 | 0 |

After the TICK of 2 Jan 11:00, slot 9 has `state` 2, `hold` 0, `posted` 1, `acquirer` 3.

After the TICK of 2 Jan 13:00, slot 9 has `clearing_amount` 1, `posted` 1.

After the TICK of 2 Jan 13:00, slot 3 has `posted_balance` 1, `confirmed_holds` 0.

The first charge takes part 0 and says that no more follows. The true charge of 10,000 bears the same part number and is taken for a repeat: the cardholder pays one cent, bank 3 is owed one cent, and no dead letter tells it that its claim is gone.

## RQ40: both charges under numbers of their own

Run: `R = 19`.

| Record at | Record | Outcome at intake |
|---|---|---|
| 1 Jan 09:30 | `AUTH_DECIDE`, then `AUTH_RECORD`: slot 9, 10,000 | approved, emitted |
| 2 Jan 10:20 | `CLEARING`: slot 9, 10,000, `part` 0, `more` 0, merchant 78 | dropped |
| 2 Jan 12:20 | `CLEARING`: slot 9, 10,000, `part` 1, `more` 0 | dropped |

| After the TICK | Field | issuer 1 | acquirer 1 | acquirer 2 | acquirer 3 | unassigned |
|---|---|---|---|---|---|---|
| 2 Jan 13:00 | `position` | −20,000 | 0 | 0 | 20,000 | 0 |

After the TICK of 2 Jan 13:00, slot 9 has `state` 2, `flags` 6, `parts` 3, `posted` 20,000, `acquirer` 3.

After the TICK of 2 Jan 13:00, slot 3 has `posted_balance` 20,000.

The cardholder pays twice for one purchase, and bank 3 is owed both amounts, of which it claimed one. `flags` is `OVER_CLEARED` 2 plus `AFTER_END` 4, because the first charge had ended the approval. The approval shows that too much was charged, and not by whom.

## RQ41: the two halves of a request name different merchants

Run: `R = 19`.

| Record at | Record | Outcome at intake |
|---|---|---|
| 1 Jan 09:30 | `AUTH_DECIDE`: slot 9, 10,000 | approved, emitted |
| 1 Jan 09:30 | `AUTH_RECORD`: slot 9, 10,000, merchant 78 | dropped |
| 1 Jan 09:40 | `CLEARING`: slot 9, 10,000, `part` 0, `more` 0 | dropped |

| After the TICK | Field | issuer 1 | acquirer 1 | acquirer 2 | acquirer 3 | unassigned |
|---|---|---|---|---|---|---|
| 1 Jan 10:00 | `position` | −10,000 | 10,000 | 0 | 0 | 0 |

After the TICK of 1 Jan 10:00, slot 9 has `merchant` 78, `state` 2, `response` 1, `posted` 10,000, `acquirer` 1.

Each half comes from the right bank for the merchant it names. The request was approved for merchant 77 through bank 3, and merchant 77 charged it. The approval names the merchant of the `AUTH_RECORD`, so bank 1 is owed. The table alone cannot show it, and with the ingress every invariant holds as well.

## RQ42: a bank and a merchant with large numbers

Run: `R = 19`, `Q = 700`.

| Record at | Record | Outcome at intake |
|---|---|---|
| 1 Jan 09:30 | purchase: slot 9, 10,000, merchant 1,000,000 | approved, emitted |
| 1 Jan 09:40 | `AUTH_DECIDE`, then `AUTH_RECORD`: slot 10, 5,000, merchant 1,000,000, bank 145 | code 4 |
| 1 Jan 09:50 | `CLEARING`: slot 11, 2,000, `part` 0, `more` 0, merchant 1,000,000 | dropped |
| 5 Jan 10:20 | `REFUND`: slot 17, 4,000 for slot 9, merchant 1,000,000, bank 161 | dropped |

| After the TICK | Field | issuer 1 | acquirer 145 | acquirer 161 | acquirer 401 | unassigned |
|---|---|---|---|---|---|---|
| 1 Jan 10:00 | `position` | −12,000 | 0 | 0 | 10,000 | 2,000 |
| 5 Jan 11:00 | `position` | −8,000 | 0 | 0 | 6,000 | 2,000 |

After the TICK of 1 Jan 10:00, slot 9 has `merchant` 1,000,000, `acquirer` 401.

After the TICK of 1 Jan 10:00, slot 11 has `acquirer` 701.

After the TICK of 5 Jan 11:00, slot 17 has `wrong_bank` 1.

The bank of merchant 1,000,000 is `1 + (1,000,000 mod 700)`. `700 × 1,428 = 999,600` leaves 400, so it is bank 401, whose slot is `25 + 4 + 400 = 429`. A number kept in one byte would be `401 − 256 = 145`. A merchant kept in two bytes would be `1,000,000 − 15 × 65,536 = 16,960` and belong to bank 161, since `16,960 − 24 × 700 = 160`.

## RQ43: a refund above its purchase

Run: `R = 19`.

| Record at | Record | Outcome at intake |
|---|---|---|
| 1 Jan 09:30 | purchase: slot 9, 10,000 | approved, emitted |
| 5 Jan 10:20 | `REFUND`: slot 17, 12,000 for slot 9 | dropped |

| After the TICK | Field | issuer 1 | acquirer 1 | acquirer 2 | acquirer 3 | unassigned |
|---|---|---|---|---|---|---|
| 5 Jan 11:00 | `position` | 2,000 | 0 | 0 | −2,000 | 0 |

After the TICK of 5 Jan 11:00, slot 17 has `marks` 1, `wrong_bank` 0.

After the TICK of 5 Jan 11:00, slot 3 has `posted_balance` −2,000.

The whole refund is booked, as the whole refund is credited: `10,000 − 12,000 = −2,000`.

## RQ44: the wrong bank asks when the account has a balance

Run: `R = 19`.

| Record at | Record | Outcome at intake |
|---|---|---|
| 1 Jan 09:30 | purchase: slot 9, 10,000 | approved, emitted |
| 1 Jan 09:35 | `AUTH_DECIDE`: slot 9, 10,000, bank 1 | dropped, code 1 stands |
| 1 Jan 12:20 | `AUTH_DECIDE`, then `AUTH_RECORD`: slot 10, 5,000, bank 1 | code 4 |

After the TICK of 1 Jan 13:00, slot 9 has `response` 1, `posted` 10,000, `acquirer` 3.

After the TICK of 1 Jan 13:00, slot 10 has `state` 3, `response` 4, `hold` 0.

After the TICK of 1 Jan 13:00, slot 1 has `open_to_buy` 990,000.

The request that decided slot 9 is the first with its number, and it came through the right bank. The repeat through bank 1 takes nothing away. What was posted before has no part in the next answer.

## RQ45: a refund of a request that was taken back

Run: `R = 19`.

| Record at | Record | Outcome at intake |
|---|---|---|
| 1 Jan 09:30 | `AUTH_DECIDE`, then `AUTH_RECORD`: slot 9, 10,000 | approved, emitted |
| 1 Jan 12:20 | `REVERSAL`: slot 9, 10,000 | dropped |
| 5 Jan 10:20 | `REFUND`: slot 17, 10,000 for slot 9 | dropped |

| After the TICK | Field | issuer 1 | acquirer 1 | acquirer 2 | acquirer 3 | unassigned |
|---|---|---|---|---|---|---|
| 1 Jan 13:00 | `position` | 0 | 0 | 0 | 0 | 0 |
| 5 Jan 11:00 | `position` | 10,000 | 0 | 0 | −10,000 | 0 |

After the TICK of 5 Jan 11:00, slot 9 has `state` 5, `posted` 0, `acquirer` 0.

After the TICK of 5 Jan 11:00, slot 17 has `state` 1, `marks` 2.

After the TICK of 5 Jan 11:00, slot 3 has `posted_balance` −10,000.

Nothing was ever posted for the request, so its approval names no bank. The refund names merchant 77, and bank 3 gives the money back.
