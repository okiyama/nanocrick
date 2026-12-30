# rules — Worked Examples of Disputes

Specs: `disputes-specs.md`. Design: `disputes-design.md`. Every value follows from the requirement lines; no example adds a rule.

| Examples | Show |
|---|---|
| E1 to E16 | late fees judged again after a credit |
| E17 to E19 | what is withheld of a fee while a dispute is open |
| E20 to E33 | interest: a credit, withholding, a denial, a credit in part, a withdrawal, silence |
| E34 to E40 | the last day of a claim and of a verdict, missing TICKs |
| E41 to E48 | parts, errors, bounds, claims that are refused |
| E49 to E51 | what a verdict credits, what the next statement asks for, grace for one cycle |
| E52 to E55 | a payment that nobody credited |
| E56 | a restart in the middle of a dispute |
| E57 to E61 | records, days and versions |

`disputes-refunds-examples.md` has the examples in which a merchant refund meets a dispute.

**The run of every example**, unless its line "Run" says otherwise:

- `R = 11`, `A = 2`, `N = 8`, `I = 4`, `D = 8`, `HOLD_DAYS = 7`, `START_DAY = 21,184` (1 January 2028), late fees 3,000 (first) and 4,100 (repeat).
- A TICK stands at 00:00 of every day from 2 January to the end of the range, with a CHECKPOINT after it. All times are UTC.
- Account 0 is opened at the start of the range with limit 99,999,999, cycle day 1 and the *rate* that "Run" names. At 7,300, which is 73%, 500 cent-days cost one cent. Account 1 is not opened.
- "Purchase `n` of `x`" is a request for `x` (`AUTH_DECIDE`, `AUTH_RECORD`) and its `CLEARING` as part 0 and final, all at the time named. "In parts" makes only part 0 come then, with `more` 1, and "part `k`, the last" is a later part with `more` 0.
- Payments take the numbers 0, 1, 2, … in the order of the table. "Claim `k`" and "verdict `k`" are a `DISPUTE_CLAIM` and a `DISPUTE_VERDICT` for place `k` of account 0. "Unauthorized" is reason 1, "not as agreed" reason 3, "payment not credited" reason 4.

**How to read the tables.** Amounts are cents. "S`c`" is `statement(0, c)`; *interest* is not a field, it is `interest_sum × rate / 3,650,000`, truncated. `flags` is `PAST_DUE` + 2 × `NO_GRACE` + 4 × `IN_DISPUTE`. Days are written as dates; "—" is 0 in a place where no day was set. `marks` is `SET_ASIDE` + 2 × `TAKEN_UP` + 4 × `AGAIN`. With these dates S0 is cut on 2 January and due on 24 January, S1 on 2 and 24 February, S2 on 2 and 24 March. LEDGER is slot 3. "At the end" is after the last record.

## E1: the fee for a statement that held nothing else

Run: rate 0, `DAYS = 28`.

| Time | Record |
|---|---|
| 1 Jan 12:00 | purchase 0 of 100,000 |
| 26 Jan 12:00 | claim 0: purchase 0, 100,000, not as agreed, posted 1 Jan, statement 0 |
| 28 Jan 12:00 | verdict 0: upheld 100,000 |

| Statement | `purchases` | `payments` | `late_fee` | *interest* | `new_balance` | `minimum_due` | `flags` |
|---|---|---|---|---|---|---|---|
| S0 (closes 1 Jan) | 100,000 | 0 | 0 | 0 | 100,000 | 2,500 | 0 |

| Dispute | `state` | `disputed` | `credited` | `fee_credited` | `interest_credited` | `opened_on` | `resolve_on` | `credited_on` | `closed_cycle` | `marks` |
|---|---|---|---|---|---|---|---|---|---|---|
| 0 | 2 `CREDITED` | 100,000 | 100,000 | 2,500 | 0 | 26 Jan | 1 Apr | 28 Jan | 1 | 0 |

LEDGER at the end: `posted_balance` 0, `past_due` 1, `cycle_late_fee` 2,500, `grace` 0, `interest_sum` 0.

After the TICK at 25 Jan 00:00, LEDGER: `posted_balance` 102,500, `past_due` 1, `cycle_late_fee` 2,500.

S0 asks for `100,000 / 100 = 1,000`, so for 2,500, and the fee for missing it is 2,500, no more than that minimum. Without the purchase S0 asks for nothing: no fee is owed.

## E2: the fee on the fee

Run: rate 0, `DAYS = 60`.

| Time | Record |
|---|---|
| 1 Jan 12:00 | purchase 0 of 100,000 |
| 26 Feb 12:00 | claim 0: purchase 0, 100,000, not as agreed, posted 1 Jan, statement 0 |
| 28 Feb 12:00 | verdict 0: upheld 100,000 |

| Statement | `purchases` | `payments` | `late_fee` | *interest* | `new_balance` | `minimum_due` | `flags` |
|---|---|---|---|---|---|---|---|
| S0 (closes 1 Jan) | 100,000 | 0 | 0 | 0 | 100,000 | 2,500 | 0 |
| S1 (closes 1 Feb) | 0 | 0 | 2,500 | 0 | 102,500 | 3,525 | 3 |

| Dispute | `state` | `disputed` | `credited` | `fee_credited` | `interest_credited` | `opened_on` | `resolve_on` | `credited_on` | `closed_cycle` | `marks` |
|---|---|---|---|---|---|---|---|---|---|---|
| 0 | 2 `CREDITED` | 100,000 | 100,000 | 6,025 | 0 | 26 Feb | 1 May | 28 Feb | 2 | 0 |

LEDGER at the end: `posted_balance` 0, `past_due` 1, `cycle_late_fee` 3,525, `grace` 0, `interest_sum` 0.

S1 asks for `1,025 + 2,500 = 3,525`, and the second fee is `3,525`. Neither is owed without the purchase: `2,500 + 3,525 = 6,025`. The marks and the statements stay.

## E3: three fees, a claim of unauthorized use

Run: rate 0, `DAYS = 90`.

| Time | Record |
|---|---|
| 1 Jan 12:00 | purchase 0 of 100,000 |
| 26 Mar 12:00 | claim 0: purchase 0, 100,000, unauthorized, posted 1 Jan, statement 0 |
| 28 Mar 12:00 | verdict 0: upheld 100,000 |

| Statement | `purchases` | `payments` | `late_fee` | *interest* | `new_balance` | `minimum_due` | `flags` |
|---|---|---|---|---|---|---|---|
| S0 (closes 1 Jan) | 100,000 | 0 | 0 | 0 | 100,000 | 2,500 | 0 |
| S1 (closes 1 Feb) | 0 | 0 | 2,500 | 0 | 102,500 | 3,525 | 3 |
| S2 (closes 1 Mar) | 0 | 0 | 3,525 | 0 | 106,025 | 4,585 | 3 |

| Dispute | `state` | `disputed` | `credited` | `fee_credited` | `interest_credited` | `opened_on` | `resolve_on` | `credited_on` | `closed_cycle` | `marks` |
|---|---|---|---|---|---|---|---|---|---|---|
| 0 | 2 `CREDITED` | 100,000 | 100,000 | 10,125 | 0 | 26 Mar | 1 Jun | 28 Mar | 3 | 0 |

LEDGER at the end: `posted_balance` 0, `past_due` 1, `cycle_late_fee` 4,100, `grace` 0, `interest_sum` 0.

The third minimum is `1,060 + 3,525 = 4,585`, the third fee the repeat amount 4,100. `2,500 + 3,525 + 4,100 = 10,125`. A claim that something was not as agreed would be late on 26 March (E34).

## E4: a fee that is owed all the same

Run: rate 0, `DAYS = 60`.

| Time | Record |
|---|---|
| 1 Jan 12:00 | purchase 0 of 100,000 |
| 1 Jan 12:00 | purchase 1 of 600,000 |
| 26 Feb 12:00 | claim 0: purchase 0, 100,000, not as agreed, posted 1 Jan, statement 0 |
| 28 Feb 12:00 | verdict 0: upheld 100,000 |

| Statement | `purchases` | `payments` | `late_fee` | *interest* | `new_balance` | `minimum_due` | `flags` |
|---|---|---|---|---|---|---|---|
| S0 (closes 1 Jan) | 700,000 | 0 | 0 | 0 | 700,000 | 7,000 | 0 |
| S1 (closes 1 Feb) | 0 | 0 | 3,000 | 0 | 703,000 | 10,030 | 3 |

| Dispute | `state` | `disputed` | `credited` | `fee_credited` | `interest_credited` | `opened_on` | `resolve_on` | `credited_on` | `closed_cycle` | `marks` |
|---|---|---|---|---|---|---|---|---|---|---|
| 0 | 2 `CREDITED` | 100,000 | 100,000 | 0 | 0 | 26 Feb | 1 May | 28 Feb | 2 | 0 |

LEDGER at the end: `posted_balance` 607,100, `past_due` 1, `cycle_late_fee` 4,100, `grace` 3, `interest_sum` 16,904,500.

Without the purchase S0 asks for `600,000 / 100 = 6,000` and S1 for `6,030 + 3,000 = 9,030`. Nothing was paid, so both would have been missed, the second as a repeat. Nothing of either fee comes back.

## E5: payments that meet the smaller minimum

Run: rate 0, `DAYS = 60`.

| Time | Record |
|---|---|
| 1 Jan 12:00 | purchase 0 of 100,000 |
| 1 Jan 12:00 | purchase 1 of 600,000 |
| 10 Jan 12:00 | payment of 6,000 |
| 10 Feb 12:00 | payment of 5,940 |
| 26 Feb 12:00 | claim 0: purchase 0, 100,000, not as agreed, posted 1 Jan, statement 0 |
| 28 Feb 12:00 | verdict 0: upheld 100,000 |

| Statement | `purchases` | `payments` | `late_fee` | *interest* | `new_balance` | `minimum_due` | `flags` |
|---|---|---|---|---|---|---|---|
| S0 (closes 1 Jan) | 700,000 | 0 | 0 | 0 | 700,000 | 7,000 | 0 |
| S1 (closes 1 Feb) | 0 | 6,000 | 3,000 | 0 | 697,000 | 9,970 | 3 |

| Dispute | `state` | `disputed` | `credited` | `fee_credited` | `interest_credited` | `opened_on` | `resolve_on` | `credited_on` | `closed_cycle` | `marks` |
|---|---|---|---|---|---|---|---|---|---|---|
| 0 | 2 `CREDITED` | 100,000 | 100,000 | 7,100 | 0 | 26 Feb | 1 May | 28 Feb | 2 | 0 |

LEDGER at the end: `posted_balance` 588,060, `past_due` 1, `cycle_late_fee` 4,100, `grace` 3, `interest_sum` 16,513,200.

S0 asked for 7,000, and 6,000 was paid. Without the purchase it asks for 6,000: met. S1 without the purchase and without that fee is `697,000 − 100,000 − 3,000 = 594,000` and asks for 5,940: met. Both fees come back, `3,000 + 4,100 = 7,100`.

## E6: one cent less: the first amount and not the repeat

Run: rate 0, `DAYS = 60`.

| Time | Record |
|---|---|
| 1 Jan 12:00 | purchase 0 of 100,000 |
| 1 Jan 12:00 | purchase 1 of 600,000 |
| 10 Jan 12:00 | payment of 6,000 |
| 10 Feb 12:00 | payment of 5,939 |
| 26 Feb 12:00 | claim 0: purchase 0, 100,000, not as agreed, posted 1 Jan, statement 0 |
| 28 Feb 12:00 | verdict 0: upheld 100,000 |

| Statement | `purchases` | `payments` | `late_fee` | *interest* | `new_balance` | `minimum_due` | `flags` |
|---|---|---|---|---|---|---|---|
| S0 (closes 1 Jan) | 700,000 | 0 | 0 | 0 | 700,000 | 7,000 | 0 |
| S1 (closes 1 Feb) | 0 | 6,000 | 3,000 | 0 | 697,000 | 9,970 | 3 |

| Dispute | `state` | `disputed` | `credited` | `fee_credited` | `interest_credited` | `opened_on` | `resolve_on` | `credited_on` | `closed_cycle` | `marks` |
|---|---|---|---|---|---|---|---|---|---|---|
| 0 | 2 `CREDITED` | 100,000 | 100,000 | 4,100 | 0 | 26 Feb | 1 May | 28 Feb | 2 | 0 |

LEDGER at the end: `posted_balance` 591,061, `past_due` 1, `cycle_late_fee` 4,100, `grace` 3, `interest_sum` 16,528,220.

S1 is missed by one cent. No fee is kept before it, so the fee for S1 is the first amount: `3,000 + (4,100 − 3,000) = 4,100` comes back.

## E7: a statement that asked for nothing else is no miss before

Run: rate 0, `DAYS = 60`.

| Time | Record |
|---|---|
| 1 Jan 12:00 | purchase 0 of 100,000 |
| 5 Jan 12:00 | purchase 1 of 600,000 |
| 26 Feb 12:00 | claim 0: purchase 0, 100,000, not as agreed, posted 1 Jan, statement 0 |
| 28 Feb 12:00 | verdict 0: upheld 100,000 |

| Statement | `purchases` | `payments` | `late_fee` | *interest* | `new_balance` | `minimum_due` | `flags` |
|---|---|---|---|---|---|---|---|
| S0 (closes 1 Jan) | 100,000 | 0 | 0 | 0 | 100,000 | 2,500 | 0 |
| S1 (closes 1 Feb) | 600,000 | 0 | 2,500 | 0 | 702,500 | 9,525 | 3 |

| Dispute | `state` | `disputed` | `credited` | `fee_credited` | `interest_credited` | `opened_on` | `resolve_on` | `credited_on` | `closed_cycle` | `marks` |
|---|---|---|---|---|---|---|---|---|---|---|
| 0 | 2 `CREDITED` | 100,000 | 100,000 | 3,600 | 0 | 26 Feb | 1 May | 28 Feb | 2 | 0 |

LEDGER at the end: `posted_balance` 603,000, `past_due` 1, `cycle_late_fee` 4,100, `grace` 2, `interest_sum` 16,815,000.

S0 held only the disputed purchase. S1 without it and without the first fee is 600,000 and asks for `600,000 / 100 = 6,000`. It is the first miss: `2,500 + (4,100 − 3,000) = 3,600`.

## E8: the cap of the fee falls with the minimum

Run: rate 0, `DAYS = 60`.

| Time | Record |
|---|---|
| 1 Jan 12:00 | purchase 0 of 60,000 |
| 1 Jan 12:00 | purchase 1 of 1,500 |
| 26 Feb 12:00 | claim 0: purchase 0, 60,000, not as agreed, posted 1 Jan, statement 0 |
| 28 Feb 12:00 | verdict 0: upheld 60,000 |

| Statement | `purchases` | `payments` | `late_fee` | *interest* | `new_balance` | `minimum_due` | `flags` |
|---|---|---|---|---|---|---|---|
| S0 (closes 1 Jan) | 61,500 | 0 | 0 | 0 | 61,500 | 2,500 | 0 |
| S1 (closes 1 Feb) | 0 | 0 | 2,500 | 0 | 64,000 | 3,140 | 3 |

| Dispute | `state` | `disputed` | `credited` | `fee_credited` | `interest_credited` | `opened_on` | `resolve_on` | `credited_on` | `closed_cycle` | `marks` |
|---|---|---|---|---|---|---|---|---|---|---|
| 0 | 2 `CREDITED` | 60,000 | 60,000 | 1,640 | 0 | 26 Feb | 1 May | 28 Feb | 2 | 0 |

LEDGER at the end: `posted_balance` 5,500, `past_due` 1, `cycle_late_fee` 3,140, `grace` 3, `interest_sum` 96,500.

Without the purchase S0 is 1,500 and asks for it, so its fee is 1,500 and not 2,500. S1 is then `1,500 + 1,500 = 3,000` and asks for 2,500, so its fee is 2,500 and not 3,140. `1,000 + 640 = 1,640` comes back.

## E9: a statement before the purchase is not touched

Run: rate 0, `DAYS = 60`.

| Time | Record |
|---|---|
| 1 Jan 12:00 | purchase 1 of 50,000 |
| 5 Jan 12:00 | purchase 0 of 100,000 |
| 26 Feb 12:00 | claim 0: purchase 0, 100,000, not as agreed, posted 5 Jan, statement 1 |
| 28 Feb 12:00 | verdict 0: upheld 100,000 |

| Statement | `purchases` | `payments` | `late_fee` | *interest* | `new_balance` | `minimum_due` | `flags` |
|---|---|---|---|---|---|---|---|
| S0 (closes 1 Jan) | 50,000 | 0 | 0 | 0 | 50,000 | 2,500 | 0 |
| S1 (closes 1 Feb) | 100,000 | 0 | 2,500 | 0 | 152,500 | 4,025 | 3 |

| Dispute | `state` | `disputed` | `credited` | `fee_credited` | `interest_credited` | `opened_on` | `resolve_on` | `credited_on` | `closed_cycle` | `marks` |
|---|---|---|---|---|---|---|---|---|---|---|
| 0 | 2 `CREDITED` | 100,000 | 100,000 | 1,000 | 0 | 26 Feb | 1 May | 28 Feb | 2 | 0 |

LEDGER at the end: `posted_balance` 55,525, `past_due` 1, `cycle_late_fee` 4,025, `grace` 3, `interest_sum` 1,485,125.

The fee for S0 stays. S1 without the purchase is `50,000 + 2,500 = 52,500` and asks for `525 + 2,500 = 3,025`: 1,000 of its fee comes back.

## E10: found wrong in part

Run: rate 0, `DAYS = 28`.

| Time | Record |
|---|---|
| 1 Jan 12:00 | purchase 0 of 100,000 |
| 26 Jan 12:00 | claim 0: purchase 0, 100,000, not as agreed, posted 1 Jan, statement 0 |
| 28 Jan 12:00 | verdict 0: upheld 40,000 |

| Statement | `purchases` | `payments` | `late_fee` | *interest* | `new_balance` | `minimum_due` | `flags` |
|---|---|---|---|---|---|---|---|
| S0 (closes 1 Jan) | 100,000 | 0 | 0 | 0 | 100,000 | 2,500 | 0 |

| Dispute | `state` | `disputed` | `credited` | `fee_credited` | `interest_credited` | `opened_on` | `resolve_on` | `credited_on` | `closed_cycle` | `marks` |
|---|---|---|---|---|---|---|---|---|---|---|
| 0 | 3 `CREDITED_PART` | 100,000 | 40,000 | 0 | 0 | 26 Jan | 1 Apr | 28 Jan | 1 | 0 |

LEDGER at the end: `posted_balance` 62,500, `past_due` 1, `cycle_late_fee` 2,500, `grace` 2, `interest_sum` 1,630,000.

S0 without 40,000 is `100,000 − 40,000 = 60,000` and asks for 2,500 as before. The fee is owed.

## E11: a payment after the due day counts

Run: rate 0, `DAYS = 28`.

| Time | Record |
|---|---|
| 1 Jan 12:00 | purchase 0 of 60,000 |
| 1 Jan 12:00 | purchase 1 of 1,500 |
| 26 Jan 12:00 | claim 0: purchase 0, 60,000, not as agreed, posted 1 Jan, statement 0 |
| 27 Jan 12:00 | payment of 1,500 |
| 28 Jan 12:00 | verdict 0: upheld 60,000 |

| Statement | `purchases` | `payments` | `late_fee` | *interest* | `new_balance` | `minimum_due` | `flags` |
|---|---|---|---|---|---|---|---|
| S0 (closes 1 Jan) | 61,500 | 0 | 0 | 0 | 61,500 | 2,500 | 0 |

| Dispute | `state` | `disputed` | `credited` | `fee_credited` | `interest_credited` | `opened_on` | `resolve_on` | `credited_on` | `closed_cycle` | `marks` |
|---|---|---|---|---|---|---|---|---|---|---|
| 0 | 2 `CREDITED` | 60,000 | 60,000 | 2,500 | 0 | 26 Jan | 1 Apr | 28 Jan | 1 | 0 |

LEDGER at the end: `posted_balance` 0, `past_due` 1, `cycle_late_fee` 2,500, `grace` 0, `interest_sum` 0.

The 1,500 came three days after the due day. When a fee is judged again, the payments of the whole cycle count.

## E12: a payment after the credit, in the same cycle

Run: rate 0, `DAYS = 28`.

| Time | Record |
|---|---|
| 1 Jan 12:00 | purchase 0 of 60,000 |
| 1 Jan 12:00 | purchase 1 of 1,500 |
| 26 Jan 12:00 | claim 0: purchase 0, 60,000, not as agreed, posted 1 Jan, statement 0 |
| 27 Jan 12:00 | verdict 0: upheld 60,000 |
| 28 Jan 12:00 | payment of 1,500 |

| Statement | `purchases` | `payments` | `late_fee` | *interest* | `new_balance` | `minimum_due` | `flags` |
|---|---|---|---|---|---|---|---|
| S0 (closes 1 Jan) | 61,500 | 0 | 0 | 0 | 61,500 | 2,500 | 0 |

| Dispute | `state` | `disputed` | `credited` | `fee_credited` | `interest_credited` | `opened_on` | `resolve_on` | `credited_on` | `closed_cycle` | `marks` |
|---|---|---|---|---|---|---|---|---|---|---|
| 0 | 2 `CREDITED` | 60,000 | 60,000 | 2,500 | 0 | 26 Jan | 1 Apr | 27 Jan | 1 | 0 |

LEDGER at the end: `posted_balance` 0, `past_due` 1, `cycle_late_fee` 2,500, `grace` 0, `interest_sum` 0.

After the TICK at 28 Jan 00:00, dispute 0: `fee_credited` 1,000.

After the TICK at 28 Jan 00:00, LEDGER: `posted_balance` 3,000.

At the verdict 1,500 of the fee is kept, because nothing has been paid. The payment of the next day meets what S0 asked for, and the rest comes back: `fee_credited` rises from 1,000 to `1,000 + 1,500 = 2,500`.

## E13: two credits in one step, the larger first

Run: rate 0, `DAYS = 28`.

| Time | Record |
|---|---|
| 1 Jan 12:00 | purchase 0 of 60,000 |
| 1 Jan 12:00 | purchase 1 of 1,500 |
| 26 Jan 12:00 | claim 0: purchase 0, 60,000, not as agreed, posted 1 Jan, statement 0 |
| 26 Jan 12:00 | claim 1: purchase 1, 1,500, not as agreed, posted 1 Jan, statement 0 |
| 28 Jan 12:00 | verdict 0: upheld 60,000 |
| 28 Jan 12:00 | verdict 1: upheld 1,500 |

| Statement | `purchases` | `payments` | `late_fee` | *interest* | `new_balance` | `minimum_due` | `flags` |
|---|---|---|---|---|---|---|---|
| S0 (closes 1 Jan) | 61,500 | 0 | 0 | 0 | 61,500 | 2,500 | 0 |

| Dispute | `state` | `disputed` | `credited` | `fee_credited` | `interest_credited` | `opened_on` | `resolve_on` | `credited_on` | `closed_cycle` | `marks` |
|---|---|---|---|---|---|---|---|---|---|---|
| 0 | 2 `CREDITED` | 60,000 | 60,000 | 1,000 | 0 | 26 Jan | 1 Apr | 28 Jan | 1 | 0 |
| 1 | 2 `CREDITED` | 1,500 | 1,500 | 1,500 | 0 | 26 Jan | 1 Apr | 28 Jan | 1 | 0 |

LEDGER at the end: `posted_balance` 0, `past_due` 1, `cycle_late_fee` 2,500, `grace` 0, `interest_sum` 0.

Dispute 0 brings back 1,000: S0 still holds 1,500. Dispute 1 brings back the rest.

## E14: the same, the smaller first

Run: rate 0, `DAYS = 28`.

| Time | Record |
|---|---|
| 1 Jan 12:00 | purchase 0 of 60,000 |
| 1 Jan 12:00 | purchase 1 of 1,500 |
| 26 Jan 12:00 | claim 0: purchase 1, 1,500, not as agreed, posted 1 Jan, statement 0 |
| 26 Jan 12:00 | claim 1: purchase 0, 60,000, not as agreed, posted 1 Jan, statement 0 |
| 28 Jan 12:00 | verdict 0: upheld 1,500 |
| 28 Jan 12:00 | verdict 1: upheld 60,000 |

| Statement | `purchases` | `payments` | `late_fee` | *interest* | `new_balance` | `minimum_due` | `flags` |
|---|---|---|---|---|---|---|---|
| S0 (closes 1 Jan) | 61,500 | 0 | 0 | 0 | 61,500 | 2,500 | 0 |

| Dispute | `state` | `disputed` | `credited` | `fee_credited` | `interest_credited` | `opened_on` | `resolve_on` | `credited_on` | `closed_cycle` | `marks` |
|---|---|---|---|---|---|---|---|---|---|---|
| 0 | 2 `CREDITED` | 1,500 | 1,500 | 0 | 0 | 26 Jan | 1 Apr | 28 Jan | 1 | 0 |
| 1 | 2 `CREDITED` | 60,000 | 60,000 | 2,500 | 0 | 26 Jan | 1 Apr | 28 Jan | 1 | 0 |

LEDGER at the end: `posted_balance` 0, `past_due` 1, `cycle_late_fee` 2,500, `grace` 0, `interest_sum` 0.

The place of a dispute decides which one shows the fee, and not what comes back in all.

## E15: withheld, then denied

Run: rate 0, `DAYS = 84`.

| Time | Record |
|---|---|
| 1 Jan 12:00 | purchase 0 of 100,000 |
| 10 Jan 12:00 | claim 0: purchase 0, 100,000, not as agreed, posted 1 Jan, statement 0 |
| 10 Feb 12:00 | verdict 0: denied 100,000 |

| Statement | `purchases` | `payments` | `late_fee` | *interest* | `new_balance` | `minimum_due` | `flags` |
|---|---|---|---|---|---|---|---|
| S0 (closes 1 Jan) | 100,000 | 0 | 0 | 0 | 100,000 | 2,500 | 0 |
| S1 (closes 1 Feb) | 0 | 0 | 0 | 0 | 100,000 | 2,500 | 4 |
| S2 (closes 1 Mar) | 0 | 0 | 0 | 0 | 100,000 | 2,500 | 0 |

| Dispute | `state` | `disputed` | `credited` | `fee_credited` | `interest_credited` | `opened_on` | `resolve_on` | `credited_on` | `closed_cycle` | `marks` |
|---|---|---|---|---|---|---|---|---|---|---|
| 0 | 4 `DENIED` | 100,000 | 0 | 0 | 0 | 10 Jan | 1 Apr | — | 2 | 1 |

LEDGER at the end: `posted_balance` 102,500, `past_due` 1, `cycle_late_fee` 2,500, `grace` 2, `interest_sum` 0.

S0 asks for nothing while the claim is open. The claim is denied on 10 February. S1 fell due on 24 February with the amount withheld when its cycle began, so it too asks for nothing; its printed minimum of 2,500 contains the amount. S2 asks for 2,500 by 24 March, and missing that brings the first fee.

## E16: a fee that came back does not make the next one a repeat

Run: rate 0, `DAYS = 85`.

| Time | Record |
|---|---|
| 1 Jan 12:00 | purchase 0 of 100,000 |
| 26 Jan 12:00 | claim 0: purchase 0, 100,000, not as agreed, posted 1 Jan, statement 0 |
| 28 Jan 12:00 | verdict 0: upheld 100,000 |
| 10 Feb 12:00 | purchase 2 of 400,000 |

| Statement | `purchases` | `payments` | `late_fee` | *interest* | `new_balance` | `minimum_due` | `flags` |
|---|---|---|---|---|---|---|---|
| S0 (closes 1 Jan) | 100,000 | 0 | 0 | 0 | 100,000 | 2,500 | 0 |
| S1 (closes 1 Feb) | 0 | 0 | 2,500 | 0 | 0 | 0 | 1 |
| S2 (closes 1 Mar) | 400,000 | 0 | 0 | 0 | 400,000 | 4,000 | 0 |

| Dispute | `state` | `disputed` | `credited` | `fee_credited` | `interest_credited` | `opened_on` | `resolve_on` | `credited_on` | `closed_cycle` | `marks` |
|---|---|---|---|---|---|---|---|---|---|---|
| 0 | 2 `CREDITED` | 100,000 | 100,000 | 2,500 | 0 | 26 Jan | 1 Apr | 28 Jan | 1 | 0 |

LEDGER at the end: `posted_balance` 403,000, `past_due` 1, `cycle_late_fee` 3,000, `grace` 2, `interest_sum` 9,603,000.

S2 asks for 4,000 and is missed. The fee for S0 was credited, so this one is the first amount, 3,000, and not 4,000.

## E17: what is withheld of an earlier fee

Run: rate 0, `DAYS = 61`.

| Time | Record |
|---|---|
| 1 Jan 12:00 | purchase 0 of 100,000 |
| 1 Jan 12:00 | purchase 1 of 600,000 |
| 5 Feb 12:00 | claim 0: purchase 0, 100,000, not as agreed, posted 1 Jan, statement 0 |
| 10 Feb 12:00 | payment of 6,000 |

| Statement | `purchases` | `payments` | `late_fee` | *interest* | `new_balance` | `minimum_due` | `flags` |
|---|---|---|---|---|---|---|---|
| S0 (closes 1 Jan) | 700,000 | 0 | 0 | 0 | 700,000 | 7,000 | 0 |
| S1 (closes 1 Feb) | 0 | 0 | 3,000 | 0 | 703,000 | 10,030 | 3 |
| S2 (closes 1 Mar) | 0 | 6,000 | 0 | 0 | 697,000 | 6,970 | 6 |

| Dispute | `state` | `disputed` | `credited` | `fee_credited` | `interest_credited` | `opened_on` | `resolve_on` | `credited_on` | `closed_cycle` | `marks` |
|---|---|---|---|---|---|---|---|---|---|---|
| 0 | 1 `OPEN` | 100,000 | 0 | 0 | 0 | 5 Feb | 1 May | — | 0 | 0 |

LEDGER at the end: `posted_balance` 697,000, `past_due` 0, `cycle_late_fee` 0, `grace` 1, `interest_sum` 0.

The claim comes after the fee for S0. That fee is related to it and need not be paid on S1. S1 asks for `703,000 − 100,000 − 3,000 = 600,000`, so for 6,000, and not for the printed 10,030.

## E18: what is withheld of a later repeat fee

Run: rate 0, `DAYS = 85`.

| Time | Record |
|---|---|
| 1 Jan 12:00 | purchase 0 of 100,000 |
| 1 Jan 12:00 | purchase 1 of 600,000 |
| 5 Feb 12:00 | claim 0: purchase 0, 100,000, not as agreed, posted 1 Jan, statement 0 |
| 10 Mar 12:00 | payment of 9,030 |

| Statement | `purchases` | `payments` | `late_fee` | *interest* | `new_balance` | `minimum_due` | `flags` |
|---|---|---|---|---|---|---|---|
| S0 (closes 1 Jan) | 700,000 | 0 | 0 | 0 | 700,000 | 7,000 | 0 |
| S1 (closes 1 Feb) | 0 | 0 | 3,000 | 0 | 703,000 | 10,030 | 3 |
| S2 (closes 1 Mar) | 0 | 0 | 4,100 | 0 | 707,100 | 11,171 | 7 |

| Dispute | `state` | `disputed` | `credited` | `fee_credited` | `interest_credited` | `opened_on` | `resolve_on` | `credited_on` | `closed_cycle` | `marks` |
|---|---|---|---|---|---|---|---|---|---|---|
| 0 | 1 `OPEN` | 100,000 | 0 | 0 | 0 | 5 Feb | 1 May | — | 0 | 0 |

LEDGER at the end: `posted_balance` 698,070, `past_due` 0, `cycle_late_fee` 0, `grace` 3, `interest_sum` 16,825,920.

S1 is missed; its fee is `600,000 / 100 = 6,000` at most, and the repeat amount is 4,100. It is a repeat only because of the first fee, so `4,100 − 3,000 = 1,100` of it is withheld on S2. S2 asks for `707,100 − 100,000 − 3,000 − 1,100 = 603,000`, so for `6,030 + 3,000 = 9,030`.

## E19: one cent less than that

Run: rate 0, `DAYS = 85`.

| Time | Record |
|---|---|
| 1 Jan 12:00 | purchase 0 of 100,000 |
| 1 Jan 12:00 | purchase 1 of 600,000 |
| 5 Feb 12:00 | claim 0: purchase 0, 100,000, not as agreed, posted 1 Jan, statement 0 |
| 10 Mar 12:00 | payment of 9,029 |

| Statement | `purchases` | `payments` | `late_fee` | *interest* | `new_balance` | `minimum_due` | `flags` |
|---|---|---|---|---|---|---|---|
| S0 (closes 1 Jan) | 700,000 | 0 | 0 | 0 | 700,000 | 7,000 | 0 |
| S1 (closes 1 Feb) | 0 | 0 | 3,000 | 0 | 703,000 | 10,030 | 3 |
| S2 (closes 1 Mar) | 0 | 0 | 4,100 | 0 | 707,100 | 11,171 | 7 |

| Dispute | `state` | `disputed` | `credited` | `fee_credited` | `interest_credited` | `opened_on` | `resolve_on` | `credited_on` | `closed_cycle` | `marks` |
|---|---|---|---|---|---|---|---|---|---|---|
| 0 | 1 `OPEN` | 100,000 | 0 | 0 | 0 | 5 Feb | 1 May | — | 0 | 0 |

LEDGER at the end: `posted_balance` 702,171, `past_due` 1, `cycle_late_fee` 4,100, `grace` 3, `interest_sum` 16,830,036.

S2 is missed and brings a further fee, 4,100.

## E20: grace comes back with the credit

Run: rate 7,300, `DAYS = 41`.

| Time | Record |
|---|---|
| 1 Jan 12:00 | purchase 0 of 100,000 |
| 1 Jan 12:00 | purchase 1 of 50,000 |
| 10 Jan 12:00 | payment of 50,000 |
| 5 Feb 12:00 | claim 0: purchase 0, 100,000, not as agreed, posted 1 Jan, statement 0 |
| 10 Feb 12:00 | verdict 0: upheld 100,000 |

| Statement | `purchases` | `payments` | `late_fee` | *interest* | `new_balance` | `minimum_due` | `flags` |
|---|---|---|---|---|---|---|---|
| S0 (closes 1 Jan) | 150,000 | 0 | 0 | 0 | 150,000 | 2,500 | 0 |
| S1 (closes 1 Feb) | 0 | 50,000 | 0 | 6,200 | 106,200 | 7,262 | 2 |

| Dispute | `state` | `disputed` | `credited` | `fee_credited` | `interest_credited` | `opened_on` | `resolve_on` | `credited_on` | `closed_cycle` | `marks` |
|---|---|---|---|---|---|---|---|---|---|---|
| 0 | 2 `CREDITED` | 100,000 | 100,000 | 0 | 6,200 | 5 Feb | 1 May | 10 Feb | 2 | 0 |

LEDGER at the end: `posted_balance` 0, `past_due` 0, `cycle_late_fee` 0, `grace` 0, `interest_sum` 0.

After the TICK at 10 Feb 00:00, LEDGER: `posted_balance` 106,200, `grace` 1, `interest_sum` 849,600.

S1 charged `100,000 × 23 + 100,000 × 8 = 3,100,000` cent-days, 6,200 cents. Without the purchase S0 is 50,000, and it was paid: there is no interest, and the cycle that runs is free again.

## E21: interest that is owed all the same

Run: rate 7,300, `DAYS = 41`.

| Time | Record |
|---|---|
| 1 Jan 12:00 | purchase 0 of 100,000 |
| 1 Jan 12:00 | purchase 1 of 50,000 |
| 10 Jan 12:00 | payment of 40,000 |
| 5 Feb 12:00 | claim 0: purchase 0, 100,000, not as agreed, posted 1 Jan, statement 0 |
| 10 Feb 12:00 | verdict 0: upheld 100,000 |

| Statement | `purchases` | `payments` | `late_fee` | *interest* | `new_balance` | `minimum_due` | `flags` |
|---|---|---|---|---|---|---|---|
| S0 (closes 1 Jan) | 150,000 | 0 | 0 | 0 | 150,000 | 2,500 | 0 |
| S1 (closes 1 Feb) | 0 | 40,000 | 0 | 6,820 | 116,820 | 7,988 | 2 |

| Dispute | `state` | `disputed` | `credited` | `fee_credited` | `interest_credited` | `opened_on` | `resolve_on` | `credited_on` | `closed_cycle` | `marks` |
|---|---|---|---|---|---|---|---|---|---|---|
| 0 | 2 `CREDITED` | 100,000 | 100,000 | 0 | 6,200 | 5 Feb | 1 May | 10 Feb | 2 | 0 |

LEDGER at the end: `posted_balance` 10,620, `past_due` 0, `cycle_late_fee` 0, `grace` 1, `interest_sum` 95,580.

S1 charged `110,000 × 31 = 3,410,000` cent-days, 6,820 cents. Without the purchase 10,000 was unpaid: `10,000 × 31 = 310,000`, 620 cents. `6,820 − 620 = 6,200` comes back. The running cycle holds `10,620 × 9 = 95,580` cent-days, 2 to 10 February.

## E22: the rest of the bill is paid, the claim denied, then all is paid

Run: rate 7,300, `DAYS = 92`.

| Time | Record |
|---|---|
| 1 Jan 12:00 | purchase 0 of 100,000 |
| 1 Jan 12:00 | purchase 1 of 50,000 |
| 5 Jan 12:00 | claim 0: purchase 0, 100,000, not as agreed, posted 1 Jan, statement 0 |
| 10 Jan 12:00 | payment of 50,000 |
| 10 Feb 12:00 | verdict 0: denied 100,000 |
| 20 Mar 12:00 | payment of 100,000 |

| Statement | `purchases` | `payments` | `late_fee` | *interest* | `new_balance` | `minimum_due` | `flags` |
|---|---|---|---|---|---|---|---|
| S0 (closes 1 Jan) | 150,000 | 0 | 0 | 0 | 150,000 | 2,500 | 0 |
| S1 (closes 1 Feb) | 0 | 50,000 | 0 | 0 | 100,000 | 2,500 | 4 |
| S2 (closes 1 Mar) | 0 | 0 | 0 | 0 | 100,000 | 2,500 | 0 |
| S3 (closes 1 Apr) | 0 | 100,000 | 0 | 0 | 0 | 0 | 0 |

| Dispute | `state` | `disputed` | `credited` | `fee_credited` | `interest_credited` | `opened_on` | `resolve_on` | `credited_on` | `closed_cycle` | `marks` |
|---|---|---|---|---|---|---|---|---|---|---|
| 0 | 4 `DENIED` | 100,000 | 0 | 0 | 0 | 5 Jan | 1 Apr | — | 2 | 1 |

LEDGER at the end: `posted_balance` 0, `past_due` 0, `cycle_late_fee` 0, `grace` 0, `interest_sum` 0.

S0 asks for 50,000 in all, and has it: grace is kept. The account had grace when it complained, so after the denial it has the time to the due day of S2 to pay without interest. No interest is ever charged.

## E23: the same, and nothing is paid after the denial

Run: rate 7,300, `DAYS = 92`.

| Time | Record |
|---|---|
| 1 Jan 12:00 | purchase 0 of 100,000 |
| 1 Jan 12:00 | purchase 1 of 50,000 |
| 5 Jan 12:00 | claim 0: purchase 0, 100,000, not as agreed, posted 1 Jan, statement 0 |
| 10 Jan 12:00 | payment of 50,000 |
| 10 Feb 12:00 | verdict 0: denied 100,000 |

| Statement | `purchases` | `payments` | `late_fee` | *interest* | `new_balance` | `minimum_due` | `flags` |
|---|---|---|---|---|---|---|---|
| S0 (closes 1 Jan) | 150,000 | 0 | 0 | 0 | 150,000 | 2,500 | 0 |
| S1 (closes 1 Feb) | 0 | 50,000 | 0 | 0 | 100,000 | 2,500 | 4 |
| S2 (closes 1 Mar) | 0 | 0 | 0 | 0 | 100,000 | 2,500 | 0 |
| S3 (closes 1 Apr) | 0 | 0 | 2,500 | 1,640 | 104,140 | 5,181 | 3 |

| Dispute | `state` | `disputed` | `credited` | `fee_credited` | `interest_credited` | `opened_on` | `resolve_on` | `credited_on` | `closed_cycle` | `marks` |
|---|---|---|---|---|---|---|---|---|---|---|
| 0 | 4 `DENIED` | 100,000 | 0 | 0 | 0 | 5 Jan | 1 Apr | — | 2 | 1 |

LEDGER at the end: `posted_balance` 104,140, `past_due` 0, `cycle_late_fee` 0, `grace` 1, `interest_sum` 0.

S2 is missed on 24 March, and the fee is 2,500. The days up to then are free. From 25 March to 1 April the balance costs `102,500 × 8 = 820,000` cent-days, 1,640 cents.

## E24: two dollars of three hundred withheld

Run: rate 7,300, `DAYS = 32`.

| Time | Record |
|---|---|
| 1 Jan 12:00 | purchase 0 of 200 |
| 1 Jan 12:00 | purchase 1 of 29,800 |
| 5 Jan 12:00 | claim 0: purchase 0, 200, not as agreed, posted 1 Jan, statement 0 |
| 20 Jan 12:00 | payment of 29,800 |

| Statement | `purchases` | `payments` | `late_fee` | *interest* | `new_balance` | `minimum_due` | `flags` |
|---|---|---|---|---|---|---|---|
| S0 (closes 1 Jan) | 30,000 | 0 | 0 | 0 | 30,000 | 2,500 | 0 |
| S1 (closes 1 Feb) | 0 | 29,800 | 0 | 0 | 200 | 200 | 4 |

| Dispute | `state` | `disputed` | `credited` | `fee_credited` | `interest_credited` | `opened_on` | `resolve_on` | `credited_on` | `closed_cycle` | `marks` |
|---|---|---|---|---|---|---|---|---|---|---|
| 0 | 1 `OPEN` | 200 | 0 | 0 | 0 | 5 Jan | 1 Apr | — | 0 | 1 |

LEDGER at the end: `posted_balance` 200, `past_due` 0, `cycle_late_fee` 0, `grace` 0, `interest_sum` 0.

The case of comment 13(d)(1)-3: 29,800 of 30,000 is paid, and the 200 in dispute cost neither interest nor grace.

## E25: one cent less than the undisputed rest

Run: rate 7,300, `DAYS = 32`.

| Time | Record |
|---|---|
| 1 Jan 12:00 | purchase 0 of 200 |
| 1 Jan 12:00 | purchase 1 of 29,800 |
| 5 Jan 12:00 | claim 0: purchase 0, 200, not as agreed, posted 1 Jan, statement 0 |
| 20 Jan 12:00 | payment of 29,799 |

| Statement | `purchases` | `payments` | `late_fee` | *interest* | `new_balance` | `minimum_due` | `flags` |
|---|---|---|---|---|---|---|---|
| S0 (closes 1 Jan) | 30,000 | 0 | 0 | 0 | 30,000 | 2,500 | 0 |
| S1 (closes 1 Feb) | 0 | 29,799 | 0 | 0 | 201 | 201 | 6 |

| Dispute | `state` | `disputed` | `credited` | `fee_credited` | `interest_credited` | `opened_on` | `resolve_on` | `credited_on` | `closed_cycle` | `marks` |
|---|---|---|---|---|---|---|---|---|---|---|
| 0 | 1 `OPEN` | 200 | 0 | 0 | 0 | 5 Jan | 1 Apr | — | 0 | 1 |

LEDGER at the end: `posted_balance` 201, `past_due` 0, `cycle_late_fee` 0, `grace` 1, `interest_sum` 0.

Grace is lost by one cent. The payment went to what is not in dispute, so one cent is charged for: `1 × 31 = 31` cent-days. The 200 are set aside.

## E26: fees and interest of two cycles, a claim after grace is lost

Run: rate 7,300, `DAYS = 60`.

| Time | Record |
|---|---|
| 1 Jan 12:00 | purchase 0 of 100,000 |
| 26 Jan 12:00 | claim 0: purchase 0, 100,000, not as agreed, posted 1 Jan, statement 0 |
| 28 Feb 12:00 | verdict 0: upheld 100,000 |

| Statement | `purchases` | `payments` | `late_fee` | *interest* | `new_balance` | `minimum_due` | `flags` |
|---|---|---|---|---|---|---|---|
| S0 (closes 1 Jan) | 100,000 | 0 | 0 | 0 | 100,000 | 2,500 | 0 |
| S1 (closes 1 Feb) | 0 | 0 | 2,500 | 6,240 | 108,740 | 9,827 | 7 |

| Dispute | `state` | `disputed` | `credited` | `fee_credited` | `interest_credited` | `opened_on` | `resolve_on` | `credited_on` | `closed_cycle` | `marks` |
|---|---|---|---|---|---|---|---|---|---|---|
| 0 | 2 `CREDITED` | 100,000 | 100,000 | 2,500 | 6,240 | 26 Jan | 1 Apr | 28 Feb | 2 | 0 |

LEDGER at the end: `posted_balance` 0, `past_due` 0, `cycle_late_fee` 0, `grace` 0, `interest_sum` 0.

After the TICK at 28 Feb 00:00, LEDGER: `posted_balance` 108,740, `past_due` 0, `grace` 1, `interest_sum` 2,827,240.

S1 charged `100,000 × 23 + 102,500 × 8 = 3,120,000` cent-days, 6,240 cents. The claim counts for S1, which asks for nothing on 24 February: the fee and all interest come from the purchase. `100,000 + 2,500 + 6,240 = 108,740` comes back.

## E27: the same, denied: the claim gave no time without interest

Run: rate 7,300, `DAYS = 61`.

| Time | Record |
|---|---|
| 1 Jan 12:00 | purchase 0 of 100,000 |
| 26 Jan 12:00 | claim 0: purchase 0, 100,000, not as agreed, posted 1 Jan, statement 0 |
| 10 Feb 12:00 | verdict 0: denied 100,000 |

| Statement | `purchases` | `payments` | `late_fee` | *interest* | `new_balance` | `minimum_due` | `flags` |
|---|---|---|---|---|---|---|---|
| S0 (closes 1 Jan) | 100,000 | 0 | 0 | 0 | 100,000 | 2,500 | 0 |
| S1 (closes 1 Feb) | 0 | 0 | 2,500 | 6,240 | 108,740 | 9,827 | 7 |
| S2 (closes 1 Mar) | 0 | 0 | 0 | 6,306 | 115,046 | 7,456 | 0 |

| Dispute | `state` | `disputed` | `credited` | `fee_credited` | `interest_credited` | `opened_on` | `resolve_on` | `credited_on` | `closed_cycle` | `marks` |
|---|---|---|---|---|---|---|---|---|---|---|
| 0 | 4 `DENIED` | 100,000 | 0 | 0 | 0 | 26 Jan | 1 Apr | — | 2 | 0 |

LEDGER at the end: `posted_balance` 115,046, `past_due` 0, `cycle_late_fee` 0, `grace` 0, `interest_sum` 0.

The account had no grace when it complained. Nothing is set aside, and the whole balance costs interest on every day: `108,740 × 29 = 3,153,460` cent-days, 6,306 cents. S1 asked for nothing on 24 February, so there is no second fee.

## E28: found wrong in part, with grace at the notice

Run: rate 7,300, `DAYS = 92`.

| Time | Record |
|---|---|
| 1 Jan 12:00 | purchase 0 of 100,000 |
| 1 Jan 12:00 | purchase 1 of 50,000 |
| 5 Jan 12:00 | claim 0: purchase 0, 100,000, not as agreed, posted 1 Jan, statement 0 |
| 10 Jan 12:00 | payment of 50,000 |
| 10 Feb 12:00 | verdict 0: upheld 40,000 |
| 20 Mar 12:00 | payment of 60,000 |

| Statement | `purchases` | `payments` | `late_fee` | *interest* | `new_balance` | `minimum_due` | `flags` |
|---|---|---|---|---|---|---|---|
| S0 (closes 1 Jan) | 150,000 | 0 | 0 | 0 | 150,000 | 2,500 | 0 |
| S1 (closes 1 Feb) | 0 | 50,000 | 0 | 0 | 100,000 | 2,500 | 4 |
| S2 (closes 1 Mar) | 0 | 0 | 0 | 0 | 60,000 | 2,500 | 0 |
| S3 (closes 1 Apr) | 0 | 60,000 | 0 | 0 | 0 | 0 | 0 |

| Dispute | `state` | `disputed` | `credited` | `fee_credited` | `interest_credited` | `opened_on` | `resolve_on` | `credited_on` | `closed_cycle` | `marks` |
|---|---|---|---|---|---|---|---|---|---|---|
| 0 | 3 `CREDITED_PART` | 100,000 | 40,000 | 0 | 0 | 5 Jan | 1 Apr | 10 Feb | 2 | 1 |

LEDGER at the end: `posted_balance` 0, `past_due` 0, `cycle_late_fee` 0, `grace` 0, `interest_sum` 0.

The 60,000 that are owed after all are due with S2 and cost nothing until then.

## E29: withdrawn

Run: rate 7,300, `DAYS = 61`.

| Time | Record |
|---|---|
| 1 Jan 12:00 | purchase 0 of 100,000 |
| 1 Jan 12:00 | purchase 1 of 50,000 |
| 5 Jan 12:00 | claim 0: purchase 0, 100,000, not as agreed, posted 1 Jan, statement 0 |
| 10 Jan 12:00 | payment of 50,000 |
| 20 Jan 12:00 | verdict 0: withdrawn 100,000 |
| 20 Feb 12:00 | payment of 100,000 |

| Statement | `purchases` | `payments` | `late_fee` | *interest* | `new_balance` | `minimum_due` | `flags` |
|---|---|---|---|---|---|---|---|
| S0 (closes 1 Jan) | 150,000 | 0 | 0 | 0 | 150,000 | 2,500 | 0 |
| S1 (closes 1 Feb) | 0 | 50,000 | 0 | 0 | 100,000 | 2,500 | 0 |
| S2 (closes 1 Mar) | 0 | 100,000 | 0 | 0 | 0 | 0 | 0 |

| Dispute | `state` | `disputed` | `credited` | `fee_credited` | `interest_credited` | `opened_on` | `resolve_on` | `credited_on` | `closed_cycle` | `marks` |
|---|---|---|---|---|---|---|---|---|---|---|
| 0 | 6 `WITHDRAWN` | 100,000 | 0 | 0 | 0 | 5 Jan | 1 Apr | — | 1 | 1 |

LEDGER at the end: `posted_balance` 0, `past_due` 0, `cycle_late_fee` 0, `grace` 0, `interest_sum` 0.

S0 asked for 50,000, because the claim stood when S0 was shown and was withdrawn in the same cycle. S1 asks for the 100,000 in full, by 24 February.

## E30: withdrawn: the amount is no longer set aside

Run: rate 7,300, `DAYS = 32`.

| Time | Record |
|---|---|
| 1 Jan 12:00 | purchase 0 of 100,000 |
| 1 Jan 12:00 | purchase 1 of 50,000 |
| 5 Jan 12:00 | claim 0: purchase 0, 100,000, not as agreed, posted 1 Jan, statement 0 |
| 10 Jan 12:00 | payment of 49,999 |
| 20 Jan 12:00 | verdict 0: withdrawn 100,000 |

| Statement | `purchases` | `payments` | `late_fee` | *interest* | `new_balance` | `minimum_due` | `flags` |
|---|---|---|---|---|---|---|---|
| S0 (closes 1 Jan) | 150,000 | 0 | 0 | 0 | 150,000 | 2,500 | 0 |
| S1 (closes 1 Feb) | 0 | 49,999 | 0 | 6,200 | 106,201 | 7,262 | 2 |

| Dispute | `state` | `disputed` | `credited` | `fee_credited` | `interest_credited` | `opened_on` | `resolve_on` | `credited_on` | `closed_cycle` | `marks` |
|---|---|---|---|---|---|---|---|---|---|---|
| 0 | 6 `WITHDRAWN` | 100,000 | 0 | 0 | 0 | 5 Jan | 1 Apr | — | 1 | 1 |

LEDGER at the end: `posted_balance` 106,201, `past_due` 0, `cycle_late_fee` 0, `grace` 1, `interest_sum` 0.

S0 asks for 50,000 and is one cent short. The claim is withdrawn, so nothing is set aside: `100,001 × 31 = 3,100,031` cent-days, 6,200 cents.

## E31: silence: everything comes back on the last day

Run: rate 7,300, `DAYS = 92`.

| Time | Record |
|---|---|
| 1 Jan 12:00 | purchase 0 of 100,000 |
| 26 Jan 12:00 | claim 0: purchase 0, 100,000, not as agreed, posted 1 Jan, statement 0 |

| Statement | `purchases` | `payments` | `late_fee` | *interest* | `new_balance` | `minimum_due` | `flags` |
|---|---|---|---|---|---|---|---|
| S0 (closes 1 Jan) | 100,000 | 0 | 0 | 0 | 100,000 | 2,500 | 0 |
| S1 (closes 1 Feb) | 0 | 0 | 2,500 | 6,240 | 108,740 | 9,827 | 7 |
| S2 (closes 1 Mar) | 0 | 0 | 0 | 6,306 | 115,046 | 7,456 | 4 |
| S3 (closes 1 Apr) | 0 | 0 | 0 | 0 | 0 | 0 | 0 |

| Dispute | `state` | `disputed` | `credited` | `fee_credited` | `interest_credited` | `opened_on` | `resolve_on` | `credited_on` | `closed_cycle` | `marks` |
|---|---|---|---|---|---|---|---|---|---|---|
| 0 | 5 `LAPSED` | 100,000 | 100,000 | 2,500 | 12,546 | 26 Jan | 1 Apr | 1 Apr | 3 | 0 |

LEDGER at the end: `posted_balance` 0, `past_due` 0, `cycle_late_fee` 0, `grace` 0, `interest_sum` 0.

After the TICK at 1 Apr 00:00, dispute 0: `state` 1, `credited` 0.

After the TICK at 1 Apr 00:00, LEDGER: `posted_balance` 115,046.

The two cycles after that of the receipt end on 1 April. No verdict comes. S1 charged 6,240 cents and S2 `108,740 × 29 = 3,153,460` cent-days, 6,306 cents. `100,000 + 2,500 + 6,240 + 6,306 = 115,046` is credited on 1 April, before S3 is cut.

## E32: a purchase of the running cycle

Run: rate 7,300, `DAYS = 21`.

| Time | Record |
|---|---|
| 5 Jan 12:00 | purchase 0 of 100,000 |
| 10 Jan 12:00 | claim 0: purchase 0, 100,000, not as agreed, posted 5 Jan, statement 1 |
| 20 Jan 12:00 | verdict 0: upheld 100,000 |

| Statement | `purchases` | `payments` | `late_fee` | *interest* | `new_balance` | `minimum_due` | `flags` |
|---|---|---|---|---|---|---|---|
| S0 (closes 1 Jan) | 0 | 0 | 0 | 0 | 0 | 0 | 0 |

| Dispute | `state` | `disputed` | `credited` | `fee_credited` | `interest_credited` | `opened_on` | `resolve_on` | `credited_on` | `closed_cycle` | `marks` |
|---|---|---|---|---|---|---|---|---|---|---|
| 0 | 2 `CREDITED` | 100,000 | 100,000 | 0 | 0 | 10 Jan | 1 Apr | 20 Jan | 1 | 1 |

LEDGER at the end: `posted_balance` 0, `past_due` 0, `cycle_late_fee` 0, `grace` 0, `interest_sum` 0.

After the TICK at 10 Jan 00:00, LEDGER: `interest_sum` 500,000.

After the TICK at 20 Jan 00:00, LEDGER: `interest_sum` 500,000, `posted_balance` 100,000.

No statement has shown the purchase yet, and it may be disputed all the same. Five days had gone into the sum, `100,000 × 5 = 500,000`; from the notice on it is set aside. The credit takes the five days out.

## E33: already paid: the credit leaves a credit balance

Run: rate 7,300, `DAYS = 30`.

| Time | Record |
|---|---|
| 1 Jan 12:00 | purchase 0 of 100,000 |
| 20 Jan 12:00 | payment of 100,000 |
| 22 Jan 12:00 | claim 0: purchase 0, 100,000, not as agreed, posted 1 Jan, statement 0 |
| 30 Jan 12:00 | verdict 0: upheld 100,000 |

| Statement | `purchases` | `payments` | `late_fee` | *interest* | `new_balance` | `minimum_due` | `flags` |
|---|---|---|---|---|---|---|---|
| S0 (closes 1 Jan) | 100,000 | 0 | 0 | 0 | 100,000 | 2,500 | 0 |

| Dispute | `state` | `disputed` | `credited` | `fee_credited` | `interest_credited` | `opened_on` | `resolve_on` | `credited_on` | `closed_cycle` | `marks` |
|---|---|---|---|---|---|---|---|---|---|---|
| 0 | 2 `CREDITED` | 100,000 | 100,000 | 0 | 0 | 22 Jan | 1 Apr | 30 Jan | 1 | 1 |

LEDGER at the end: `posted_balance` −100,000, `past_due` 0, `cycle_late_fee` 0, `grace` 0, `interest_sum` 0.

The account owes less than nothing. The balance stays on the account.

## E34: the last day of a claim

Run: rate 0, `DAYS = 64`.

| Time | Record |
|---|---|
| 1 Jan 12:00 | purchase 0 of 100,000 |
| 1 Jan 12:00 | purchase 1 of 600,000 |
| 1 Jan 12:00 | purchase 2 of 50,000 |
| 2 Mar 23:59:59 | claim 0: purchase 0, 100,000, not as agreed, posted 1 Jan, statement 0 |
| 3 Mar 00:00 | claim 1: purchase 1, 600,000, not as agreed, posted 1 Jan, statement 0 |
| 3 Mar 00:00 | claim 2: purchase 2, 50,000, unauthorized, posted 1 Jan, statement 0 |

| Statement | `purchases` | `payments` | `late_fee` | *interest* | `new_balance` | `minimum_due` | `flags` |
|---|---|---|---|---|---|---|---|
| S0 (closes 1 Jan) | 750,000 | 0 | 0 | 0 | 750,000 | 7,500 | 0 |
| S1 (closes 1 Feb) | 0 | 0 | 3,000 | 0 | 753,000 | 10,530 | 3 |
| S2 (closes 1 Mar) | 0 | 0 | 4,100 | 0 | 757,100 | 11,671 | 3 |

| Dispute | `state` | `disputed` | `credited` | `fee_credited` | `interest_credited` | `opened_on` | `resolve_on` | `credited_on` | `closed_cycle` | `marks` |
|---|---|---|---|---|---|---|---|---|---|---|
| 0 | 1 `OPEN` | 100,000 | 0 | 0 | 0 | 2 Mar | 31 May | — | 0 | 0 |
| 1 | 10 `REFUSED_LATE` | 0 | 0 | 0 | 0 | — | — | — | 0 | 0 |
| 2 | 1 `OPEN` | 50,000 | 0 | 0 | 0 | 3 Mar | 1 Jun | — | 0 | 0 |

LEDGER at the end: `posted_balance` 757,100, `past_due` 0, `cycle_late_fee` 0, `grace` 1, `interest_sum` 2,271,300.

S0 is cut on 2 January, and the 60th day after it is 2 March, with 29 February inside. One second later the same kind of claim is late. Unauthorized use may be claimed at any time.

## E35: a verdict in the last second of the last day

Run: rate 0, `DAYS = 93`.

| Time | Record |
|---|---|
| 1 Jan 12:00 | purchase 0 of 100,000 |
| 5 Jan 12:00 | claim 0: purchase 0, 100,000, not as agreed, posted 1 Jan, statement 0 |
| 1 Apr 23:59:59 | verdict 0: denied 100,000 |

| Statement | `purchases` | `payments` | `late_fee` | *interest* | `new_balance` | `minimum_due` | `flags` |
|---|---|---|---|---|---|---|---|
| S0 (closes 1 Jan) | 100,000 | 0 | 0 | 0 | 100,000 | 2,500 | 0 |
| S1 (closes 1 Feb) | 0 | 0 | 0 | 0 | 100,000 | 2,500 | 4 |
| S2 (closes 1 Mar) | 0 | 0 | 0 | 0 | 100,000 | 2,500 | 4 |
| S3 (closes 1 Apr) | 0 | 0 | 0 | 0 | 100,000 | 2,500 | 0 |

| Dispute | `state` | `disputed` | `credited` | `fee_credited` | `interest_credited` | `opened_on` | `resolve_on` | `credited_on` | `closed_cycle` | `marks` |
|---|---|---|---|---|---|---|---|---|---|---|
| 0 | 4 `DENIED` | 100,000 | 0 | 0 | 0 | 5 Jan | 1 Apr | — | 3 | 1 |

LEDGER at the end: `posted_balance` 100,000, `past_due` 0, `cycle_late_fee` 0, `grace` 0, `interest_sum` 0.

The dispute ends by the verdict.

## E36: a verdict one second later

Run: rate 0, `DAYS = 93`.

| Time | Record |
|---|---|
| 1 Jan 12:00 | purchase 0 of 100,000 |
| 5 Jan 12:00 | claim 0: purchase 0, 100,000, not as agreed, posted 1 Jan, statement 0 |
| 2 Apr 00:00 | verdict 0: denied 100,000 |

| Statement | `purchases` | `payments` | `late_fee` | *interest* | `new_balance` | `minimum_due` | `flags` |
|---|---|---|---|---|---|---|---|
| S0 (closes 1 Jan) | 100,000 | 0 | 0 | 0 | 100,000 | 2,500 | 0 |
| S1 (closes 1 Feb) | 0 | 0 | 0 | 0 | 100,000 | 2,500 | 4 |
| S2 (closes 1 Mar) | 0 | 0 | 0 | 0 | 100,000 | 2,500 | 4 |
| S3 (closes 1 Apr) | 0 | 0 | 0 | 0 | 0 | 0 | 0 |

| Dispute | `state` | `disputed` | `credited` | `fee_credited` | `interest_credited` | `opened_on` | `resolve_on` | `credited_on` | `closed_cycle` | `marks` |
|---|---|---|---|---|---|---|---|---|---|---|
| 0 | 5 `LAPSED` | 100,000 | 100,000 | 0 | 0 | 5 Jan | 1 Apr | 1 Apr | 3 | 1 |

LEDGER at the end: `posted_balance` 0, `past_due` 0, `cycle_late_fee` 0, `grace` 0, `interest_sum` 0.

The dispute lapsed at the end of 1 April. The denial comes too late and changes nothing: the amount stays credited.

## E37: no TICK over the last day, a verdict in time

Run: rate 0, `DAYS = 95`. No TICK after 1 Apr 12:00 and before 5 Apr 00:00.

| Time | Record |
|---|---|
| 1 Jan 12:00 | purchase 0 of 100,000 |
| 5 Jan 12:00 | claim 0: purchase 0, 100,000, not as agreed, posted 1 Jan, statement 0 |
| 1 Apr 13:00 | verdict 0: denied 100,000 |

| Statement | `purchases` | `payments` | `late_fee` | *interest* | `new_balance` | `minimum_due` | `flags` |
|---|---|---|---|---|---|---|---|
| S0 (closes 1 Jan) | 100,000 | 0 | 0 | 0 | 100,000 | 2,500 | 0 |
| S1 (closes 1 Feb) | 0 | 0 | 0 | 0 | 100,000 | 2,500 | 4 |
| S2 (closes 1 Mar) | 0 | 0 | 0 | 0 | 100,000 | 2,500 | 4 |
| S3 (closes 1 Apr) | 0 | 0 | 0 | 0 | 100,000 | 2,500 | 0 |

| Dispute | `state` | `disputed` | `credited` | `fee_credited` | `interest_credited` | `opened_on` | `resolve_on` | `credited_on` | `closed_cycle` | `marks` |
|---|---|---|---|---|---|---|---|---|---|---|
| 0 | 4 `DENIED` | 100,000 | 0 | 0 | 0 | 5 Jan | 1 Apr | — | 3 | 1 |

LEDGER at the end: `posted_balance` 100,000, `past_due` 0, `cycle_late_fee` 0, `grace` 0, `interest_sum` 0.

One step closes 1 to 4 April. The verdict bears the day 1 April, which is in time, and the step looks at it before it looks at the days.

## E38: no TICK over the last day, a verdict after it

Run: rate 0, `DAYS = 95`. No TICK after 1 Apr 12:00 and before 5 Apr 00:00.

| Time | Record |
|---|---|
| 1 Jan 12:00 | purchase 0 of 100,000 |
| 5 Jan 12:00 | claim 0: purchase 0, 100,000, not as agreed, posted 1 Jan, statement 0 |
| 3 Apr 12:00 | verdict 0: denied 100,000 |

| Statement | `purchases` | `payments` | `late_fee` | *interest* | `new_balance` | `minimum_due` | `flags` |
|---|---|---|---|---|---|---|---|
| S0 (closes 1 Jan) | 100,000 | 0 | 0 | 0 | 100,000 | 2,500 | 0 |
| S1 (closes 1 Feb) | 0 | 0 | 0 | 0 | 100,000 | 2,500 | 4 |
| S2 (closes 1 Mar) | 0 | 0 | 0 | 0 | 100,000 | 2,500 | 4 |
| S3 (closes 1 Apr) | 0 | 0 | 0 | 0 | 0 | 0 | 0 |

| Dispute | `state` | `disputed` | `credited` | `fee_credited` | `interest_credited` | `opened_on` | `resolve_on` | `credited_on` | `closed_cycle` | `marks` |
|---|---|---|---|---|---|---|---|---|---|---|
| 0 | 5 `LAPSED` | 100,000 | 100,000 | 0 | 0 | 5 Jan | 1 Apr | 1 Apr | 3 | 1 |

LEDGER at the end: `posted_balance` 0, `past_due` 0, `cycle_late_fee` 0, `grace` 0, `interest_sum` 0.

The verdict bears the day 3 April. It is late, although the step that would have found the lapse has not run yet. The credit counts from 1 April.

## E39: no TICK after a finding

Run: rate 0, `DAYS = 30`. No TICK after 28 Jan 00:00 and before 31 Jan 00:00.

| Time | Record |
|---|---|
| 1 Jan 12:00 | purchase 0 of 100,000 |
| 26 Jan 12:00 | claim 0: purchase 0, 100,000, not as agreed, posted 1 Jan, statement 0 |
| 28 Jan 12:00 | verdict 0: upheld 100,000 |

| Statement | `purchases` | `payments` | `late_fee` | *interest* | `new_balance` | `minimum_due` | `flags` |
|---|---|---|---|---|---|---|---|
| S0 (closes 1 Jan) | 100,000 | 0 | 0 | 0 | 100,000 | 2,500 | 0 |

| Dispute | `state` | `disputed` | `credited` | `fee_credited` | `interest_credited` | `opened_on` | `resolve_on` | `credited_on` | `closed_cycle` | `marks` |
|---|---|---|---|---|---|---|---|---|---|---|
| 0 | 2 `CREDITED` | 100,000 | 100,000 | 2,500 | 0 | 26 Jan | 1 Apr | 30 Jan | 1 | 0 |

LEDGER at the end: `posted_balance` 0, `past_due` 1, `cycle_late_fee` 2,500, `grace` 0, `interest_sum` 0.

The verdict bears the day 28 January, and it is in time. The money comes back in the step that closes 28, 29 and 30 January, and the credit has the last of these days: no balance before it was lowered.

## E40: claim and verdict in one long window

Run: rate 0, `DAYS = 95`. No TICK after 9 Jan 12:00 and before 5 Apr 00:00.

| Time | Record |
|---|---|
| 1 Jan 12:00 | purchase 0 of 100,000 |
| 20 Jan 12:00 | claim 0: purchase 0, 100,000, not as agreed, posted 1 Jan, statement 0 |
| 31 Mar 12:00 | verdict 0: denied 100,000 |

| Statement | `purchases` | `payments` | `late_fee` | *interest* | `new_balance` | `minimum_due` | `flags` |
|---|---|---|---|---|---|---|---|
| S0 (closes 1 Jan) | 100,000 | 0 | 0 | 0 | 100,000 | 2,500 | 0 |
| S1 (closes 1 Feb) | 0 | 0 | 0 | 0 | 100,000 | 2,500 | 0 |
| S2 (closes 1 Mar) | 0 | 0 | 0 | 0 | 100,000 | 2,500 | 0 |
| S3 (closes 1 Apr) | 0 | 0 | 0 | 0 | 100,000 | 2,500 | 0 |

| Dispute | `state` | `disputed` | `credited` | `fee_credited` | `interest_credited` | `opened_on` | `resolve_on` | `credited_on` | `closed_cycle` | `marks` |
|---|---|---|---|---|---|---|---|---|---|---|
| 0 | 4 `DENIED` | 100,000 | 0 | 0 | 0 | 20 Jan | 1 Apr | — | 1 | 1 |

LEDGER at the end: `posted_balance` 100,000, `past_due` 0, `cycle_late_fee` 0, `grace` 0, `interest_sum` 0.

The claim bears its own day, 20 January, and the last day follows from it. The verdict is in time. One step closes four cycles.

## E41: two parts, each with its own 60 days

Run: rate 0, `DAYS = 71`.

| Time | Record |
|---|---|
| 1 Jan 12:00 | purchase 0 of 100,000 in parts, part 0 of 60,000 |
| 5 Jan 12:00 | part 1 of purchase 0, 40,000, the last |
| 10 Mar 12:00 | claim 0: purchase 0 part 0, 60,000, not as agreed, posted 1 Jan, statement 0 |
| 10 Mar 12:00 | claim 1: purchase 0 part 1, 40,000, not as agreed, posted 5 Jan, statement 1 |

| Statement | `purchases` | `payments` | `late_fee` | *interest* | `new_balance` | `minimum_due` | `flags` |
|---|---|---|---|---|---|---|---|
| S0 (closes 1 Jan) | 60,000 | 0 | 0 | 0 | 60,000 | 2,500 | 0 |
| S1 (closes 1 Feb) | 40,000 | 0 | 2,500 | 0 | 102,500 | 3,525 | 3 |
| S2 (closes 1 Mar) | 0 | 0 | 3,525 | 0 | 106,025 | 4,585 | 3 |

| Dispute | `state` | `disputed` | `credited` | `fee_credited` | `interest_credited` | `opened_on` | `resolve_on` | `credited_on` | `closed_cycle` | `marks` |
|---|---|---|---|---|---|---|---|---|---|---|
| 0 | 10 `REFUSED_LATE` | 0 | 0 | 0 | 0 | — | — | — | 0 | 0 |
| 1 | 1 `OPEN` | 40,000 | 0 | 0 | 0 | 10 Mar | 1 Jun | — | 0 | 0 |

LEDGER at the end: `posted_balance` 106,025, `past_due` 0, `cycle_late_fee` 0, `grace` 1, `interest_sum` 1,060,250.

Part 0 is on S0, cut on 2 January: its last day was 2 March. Part 1 is on S1, cut on 2 February: its last day is 2 April.

## E42: another part, another error, and the common bound

Run: rate 0, `DAYS = 25`.

| Time | Record |
|---|---|
| 1 Jan 12:00 | purchase 0 of 100,000 in parts, part 0 of 60,000 |
| 1 Jan 13:00 | part 1 of purchase 0, 40,000, the last |
| 5 Jan 12:00 | claim 0: purchase 0 part 0, 60,000, not as agreed, posted 1 Jan, statement 0 |
| 5 Jan 12:00 | claim 1: purchase 0 part 1, 40,000, not as agreed, posted 1 Jan, statement 0 |
| 6 Jan 12:00 | claim 2: purchase 0 part 0, 60,000, unauthorized, posted 1 Jan, statement 0 |
| 20 Jan 12:00 | verdict 0: denied 60,000 |
| 21 Jan 12:00 | claim 3: purchase 0 part 0, 60,000, unauthorized, posted 1 Jan, statement 0 |
| 22 Jan 12:00 | claim 4: purchase 0 part 0, 60,000, not as agreed, posted 1 Jan, statement 0 |

| Statement | `purchases` | `payments` | `late_fee` | *interest* | `new_balance` | `minimum_due` | `flags` |
|---|---|---|---|---|---|---|---|
| S0 (closes 1 Jan) | 100,000 | 0 | 0 | 0 | 100,000 | 2,500 | 0 |

| Dispute | `state` | `disputed` | `credited` | `fee_credited` | `interest_credited` | `opened_on` | `resolve_on` | `credited_on` | `closed_cycle` | `marks` |
|---|---|---|---|---|---|---|---|---|---|---|
| 0 | 4 `DENIED` | 60,000 | 0 | 0 | 0 | 5 Jan | 1 Apr | — | 1 | 3 |
| 1 | 1 `OPEN` | 40,000 | 0 | 0 | 0 | 5 Jan | 1 Apr | — | 0 | 1 |
| 2 | 11 `REFUSED_NOTHING_LEFT` | 0 | 0 | 0 | 0 | — | — | — | 0 | 0 |
| 3 | 1 `OPEN` | 60,000 | 0 | 0 | 0 | 21 Jan | 1 Apr | — | 0 | 5 |
| 4 | 9 `REFUSED_DUPLICATE` | 0 | 0 | 0 | 0 | — | — | — | 0 | 0 |

LEDGER at the end: `posted_balance` 100,000, `past_due` 0, `cycle_late_fee` 0, `grace` 0, `interest_sum` 0.

Claims 0 and 1 are about two parts. Claim 2 names another error of part 0, but all 100,000 are in dispute already. After the denial of claim 0 the same error of the same part cannot be claimed again (claim 4), another one can (claim 3).

## E43: a part found wrong, then another error of the rest

Run: rate 0, `DAYS = 25`.

| Time | Record |
|---|---|
| 1 Jan 12:00 | purchase 0 of 100,000 |
| 5 Jan 12:00 | claim 0: purchase 0, 100,000, not as agreed, posted 1 Jan, statement 0 |
| 10 Jan 12:00 | verdict 0: upheld 40,000 |
| 12 Jan 12:00 | claim 1: purchase 0, 100,000, unauthorized, posted 1 Jan, statement 0 |

| Statement | `purchases` | `payments` | `late_fee` | *interest* | `new_balance` | `minimum_due` | `flags` |
|---|---|---|---|---|---|---|---|
| S0 (closes 1 Jan) | 100,000 | 0 | 0 | 0 | 100,000 | 2,500 | 0 |

| Dispute | `state` | `disputed` | `credited` | `fee_credited` | `interest_credited` | `opened_on` | `resolve_on` | `credited_on` | `closed_cycle` | `marks` |
|---|---|---|---|---|---|---|---|---|---|---|
| 0 | 3 `CREDITED_PART` | 100,000 | 40,000 | 0 | 0 | 5 Jan | 1 Apr | 10 Jan | 1 | 3 |
| 1 | 1 `OPEN` | 60,000 | 0 | 0 | 0 | 12 Jan | 1 Apr | — | 0 | 5 |

LEDGER at the end: `posted_balance` 60,000, `past_due` 0, `cycle_late_fee` 0, `grace` 0, `interest_sum` 0.

40,000 are credited, so 60,000 of the claimed 100,000 can be in dispute.

## E44: withdrawn and claimed again

Run: rate 0, `DAYS = 25`.

| Time | Record |
|---|---|
| 1 Jan 12:00 | purchase 0 of 100,000 |
| 5 Jan 12:00 | claim 0: purchase 0, 100,000, not as agreed, posted 1 Jan, statement 0 |
| 10 Jan 12:00 | verdict 0: withdrawn 100,000 |
| 12 Jan 12:00 | claim 1: purchase 0, 100,000, not as agreed, posted 1 Jan, statement 0 |

| Statement | `purchases` | `payments` | `late_fee` | *interest* | `new_balance` | `minimum_due` | `flags` |
|---|---|---|---|---|---|---|---|
| S0 (closes 1 Jan) | 100,000 | 0 | 0 | 0 | 100,000 | 2,500 | 0 |

| Dispute | `state` | `disputed` | `credited` | `fee_credited` | `interest_credited` | `opened_on` | `resolve_on` | `credited_on` | `closed_cycle` | `marks` |
|---|---|---|---|---|---|---|---|---|---|---|
| 0 | 6 `WITHDRAWN` | 100,000 | 0 | 0 | 0 | 5 Jan | 1 Apr | — | 1 | 3 |
| 1 | 1 `OPEN` | 100,000 | 0 | 0 | 0 | 12 Jan | 1 Apr | — | 0 | 5 |

LEDGER at the end: `posted_balance` 100,000, `past_due` 0, `cycle_late_fee` 0, `grace` 0, `interest_sum` 0.

A withdrawn claim was never decided, so it does not bar the same error.

## E45: money that is claimed again is withheld once

Run: rate 7,300, `DAYS = 32`.

| Time | Record |
|---|---|
| 1 Jan 12:00 | purchase 0 of 100,000 |
| 1 Jan 12:00 | purchase 1 of 50,000 |
| 5 Jan 12:00 | claim 0: purchase 0, 100,000, not as agreed, posted 1 Jan, statement 0 |
| 10 Jan 12:00 | verdict 0: denied 100,000 |
| 12 Jan 12:00 | claim 1: purchase 0, 100,000, unauthorized, posted 1 Jan, statement 0 |
| 15 Jan 12:00 | payment of 40,000 |

| Statement | `purchases` | `payments` | `late_fee` | *interest* | `new_balance` | `minimum_due` | `flags` |
|---|---|---|---|---|---|---|---|
| S0 (closes 1 Jan) | 150,000 | 0 | 0 | 0 | 150,000 | 2,500 | 0 |
| S1 (closes 1 Feb) | 0 | 40,000 | 0 | 620 | 110,620 | 2,500 | 6 |

| Dispute | `state` | `disputed` | `credited` | `fee_credited` | `interest_credited` | `opened_on` | `resolve_on` | `credited_on` | `closed_cycle` | `marks` |
|---|---|---|---|---|---|---|---|---|---|---|
| 0 | 4 `DENIED` | 100,000 | 0 | 0 | 0 | 5 Jan | 1 Apr | — | 1 | 3 |
| 1 | 1 `OPEN` | 100,000 | 0 | 0 | 0 | 12 Jan | 1 Apr | — | 0 | 5 |

LEDGER at the end: `posted_balance` 110,620, `past_due` 0, `cycle_late_fee` 0, `grace` 1, `interest_sum` 0.

The denied claim would still withhold 100,000 from S0, and so does the new one, for the same money. S0 asks for `150,000 − 100,000 = 50,000` in all, and 10,000 of it is unpaid: `10,000 × 31 = 310,000` cent-days, 620 cents.

## E46: a smaller claim on the same money

Run: rate 7,300, `DAYS = 32`.

| Time | Record |
|---|---|
| 1 Jan 12:00 | purchase 0 of 100,000 |
| 1 Jan 12:00 | purchase 1 of 50,000 |
| 5 Jan 12:00 | claim 0: purchase 0, 100,000, not as agreed, posted 1 Jan, statement 0 |
| 10 Jan 12:00 | verdict 0: denied 100,000 |
| 12 Jan 12:00 | claim 1: purchase 0, 30,000, unauthorized, posted 1 Jan, statement 0 |
| 15 Jan 12:00 | payment of 50,000 |

| Statement | `purchases` | `payments` | `late_fee` | *interest* | `new_balance` | `minimum_due` | `flags` |
|---|---|---|---|---|---|---|---|
| S0 (closes 1 Jan) | 150,000 | 0 | 0 | 0 | 150,000 | 2,500 | 0 |
| S1 (closes 1 Feb) | 0 | 50,000 | 0 | 0 | 100,000 | 2,500 | 4 |

| Dispute | `state` | `disputed` | `credited` | `fee_credited` | `interest_credited` | `opened_on` | `resolve_on` | `credited_on` | `closed_cycle` | `marks` |
|---|---|---|---|---|---|---|---|---|---|---|
| 0 | 4 `DENIED` | 100,000 | 0 | 0 | 0 | 5 Jan | 1 Apr | — | 1 | 3 |
| 1 | 1 `OPEN` | 30,000 | 0 | 0 | 0 | 12 Jan | 1 Apr | — | 0 | 5 |

LEDGER at the end: `posted_balance` 100,000, `past_due` 0, `cycle_late_fee` 0, `grace` 0, `interest_sum` 0.

The denied claim goes on withholding the `100,000 − 30,000 = 70,000` that are not claimed again, until S1 is due. Grace is kept.

## E47: claims that name no posting

Run: rate 0, `DAYS = 32`.

| Time | Record |
|---|---|
| 1 Jan 12:00 | purchase 0 of 100,000 |
| 5 Jan 12:00 | claim 0: purchase 0, 100,000, not as agreed, posted 5 Jan, statement 0 |
| 5 Jan 12:00 | claim 1: purchase 0 part 1, 100,000, not as agreed, posted 1 Jan, statement 0 |
| 5 Jan 12:00 | claim 2: purchase 5, 100,000, not as agreed, posted 1 Jan, statement 0 |
| 5 Jan 12:00 | claim 3: purchase 0, 100,000, not as agreed, posted 1 Jan, statement 2 |
| 5 Jan 12:00 | claim 4: purchase 0, 100,000, not as agreed, posted 20 Jan, statement 1 |

| Statement | `purchases` | `payments` | `late_fee` | *interest* | `new_balance` | `minimum_due` | `flags` |
|---|---|---|---|---|---|---|---|
| S0 (closes 1 Jan) | 100,000 | 0 | 0 | 0 | 100,000 | 2,500 | 0 |
| S1 (closes 1 Feb) | 0 | 0 | 2,500 | 0 | 102,500 | 3,525 | 3 |

| Dispute | `state` | `disputed` | `credited` | `fee_credited` | `interest_credited` | `opened_on` | `resolve_on` | `credited_on` | `closed_cycle` | `marks` |
|---|---|---|---|---|---|---|---|---|---|---|
| 0 | 8 `REFUSED_NO_SUCH_POSTING` | 0 | 0 | 0 | 0 | — | — | — | 0 | 0 |
| 1 | 8 `REFUSED_NO_SUCH_POSTING` | 0 | 0 | 0 | 0 | — | — | — | 0 | 0 |
| 2 | 8 `REFUSED_NO_SUCH_POSTING` | 0 | 0 | 0 | 0 | — | — | — | 0 | 0 |
| 3 | 8 `REFUSED_NO_SUCH_POSTING` | 0 | 0 | 0 | 0 | — | — | — | 0 | 0 |
| 4 | 8 `REFUSED_NO_SUCH_POSTING` | 0 | 0 | 0 | 0 | — | — | — | 0 | 0 |

LEDGER at the end: `posted_balance` 102,500, `past_due` 0, `cycle_late_fee` 0, `grace` 1, `interest_sum` 0.

Claim 0 names a day after the cut of S0. Claim 1 names a part that never came, claim 2 a purchase that was never made, claim 3 a statement after the running cycle, claim 4 a day that has not come. No claim is lost: each stays in its place with its answer.

## E48: two claims of one error in one window

Run: rate 0, `DAYS = 25`.

| Time | Record |
|---|---|
| 1 Jan 12:00 | purchase 0 of 100,000 |
| 5 Jan 12:00 | claim 1: purchase 0, 90,000, not as agreed, posted 1 Jan, statement 0 |
| 5 Jan 13:00 | claim 0: purchase 0, 80,000, not as agreed, posted 1 Jan, statement 0 |

| Statement | `purchases` | `payments` | `late_fee` | *interest* | `new_balance` | `minimum_due` | `flags` |
|---|---|---|---|---|---|---|---|
| S0 (closes 1 Jan) | 100,000 | 0 | 0 | 0 | 100,000 | 2,500 | 0 |

| Dispute | `state` | `disputed` | `credited` | `fee_credited` | `interest_credited` | `opened_on` | `resolve_on` | `credited_on` | `closed_cycle` | `marks` |
|---|---|---|---|---|---|---|---|---|---|---|
| 0 | 1 `OPEN` | 80,000 | 0 | 0 | 0 | 5 Jan | 1 Apr | — | 0 | 1 |
| 1 | 9 `REFUSED_DUPLICATE` | 0 | 0 | 0 | 0 | — | — | — | 0 | 0 |

LEDGER at the end: `posted_balance` 102,500, `past_due` 1, `cycle_late_fee` 2,500, `grace` 2, `interest_sum` 482,500.

The lower place is looked at first, whichever came first.

## E49: a finding above the disputed amount

Run: rate 0, `DAYS = 14`.

| Time | Record |
|---|---|
| 1 Jan 12:00 | purchase 0 of 100,000 |
| 10 Jan 12:00 | claim 0: purchase 0, 40,000, not as agreed, posted 1 Jan, statement 0 |
| 12 Jan 12:00 | verdict 0: upheld 100,000 |

| Statement | `purchases` | `payments` | `late_fee` | *interest* | `new_balance` | `minimum_due` | `flags` |
|---|---|---|---|---|---|---|---|
| S0 (closes 1 Jan) | 100,000 | 0 | 0 | 0 | 100,000 | 2,500 | 0 |

| Dispute | `state` | `disputed` | `credited` | `fee_credited` | `interest_credited` | `opened_on` | `resolve_on` | `credited_on` | `closed_cycle` | `marks` |
|---|---|---|---|---|---|---|---|---|---|---|
| 0 | 2 `CREDITED` | 40,000 | 40,000 | 0 | 0 | 10 Jan | 1 Apr | 12 Jan | 1 | 1 |

LEDGER at the end: `posted_balance` 60,000, `past_due` 0, `cycle_late_fee` 0, `grace` 0, `interest_sum` 0.

The claim is about 40,000 of the purchase. The verdict names more, and only what is in dispute comes back: `100,000 − 40,000 = 60,000` stay. Nothing stands in the way of a second claim for the rest.

## E50: the minimum after a fee has come back

Run: rate 0, `DAYS = 32`.

| Time | Record |
|---|---|
| 1 Jan 12:00 | purchase 0 of 100,000 |
| 5 Jan 12:00 | purchase 1 of 400,000 |
| 26 Jan 12:00 | claim 0: purchase 0, 100,000, not as agreed, posted 1 Jan, statement 0 |
| 28 Jan 12:00 | verdict 0: upheld 100,000 |

| Statement | `purchases` | `payments` | `late_fee` | *interest* | `new_balance` | `minimum_due` | `flags` |
|---|---|---|---|---|---|---|---|
| S0 (closes 1 Jan) | 100,000 | 0 | 0 | 0 | 100,000 | 2,500 | 0 |
| S1 (closes 1 Feb) | 400,000 | 0 | 2,500 | 0 | 400,000 | 4,000 | 1 |

| Dispute | `state` | `disputed` | `credited` | `fee_credited` | `interest_credited` | `opened_on` | `resolve_on` | `credited_on` | `closed_cycle` | `marks` |
|---|---|---|---|---|---|---|---|---|---|---|
| 0 | 2 `CREDITED` | 100,000 | 100,000 | 2,500 | 0 | 26 Jan | 1 Apr | 28 Jan | 1 | 0 |

LEDGER at the end: `posted_balance` 400,000, `past_due` 0, `cycle_late_fee` 0, `grace` 0, `interest_sum` 0.

S1 shows the fee of 2,500 that was charged, and the credit has taken it from the balance again. Its minimum is `400,000 / 100 + 0 = 4,000`. A fee that has come back is asked for by nothing.

## E51: grace comes back for one cycle and is lost in it

Run: rate 7,300, `DAYS = 65`.

| Time | Record |
|---|---|
| 1 Jan 12:00 | purchase 0 of 100,000 |
| 1 Jan 12:00 | purchase 1 of 50,000 |
| 10 Jan 12:00 | payment of 50,000 |
| 1 Feb 12:00 | purchase 2 of 40,000 |
| 10 Feb 12:00 | payment of 10,000 |
| 26 Feb 12:00 | claim 0: purchase 0, 100,000, not as agreed, posted 1 Jan, statement 0 |
| 5 Mar 12:00 | verdict 0: upheld 100,000 |

| Statement | `purchases` | `payments` | `late_fee` | *interest* | `new_balance` | `minimum_due` | `flags` |
|---|---|---|---|---|---|---|---|
| S0 (closes 1 Jan) | 150,000 | 0 | 0 | 0 | 150,000 | 2,500 | 0 |
| S1 (closes 1 Feb) | 40,000 | 50,000 | 0 | 6,280 | 146,280 | 7,742 | 2 |
| S2 (closes 1 Mar) | 0 | 10,000 | 0 | 8,064 | 144,344 | 9,507 | 6 |

| Dispute | `state` | `disputed` | `credited` | `fee_credited` | `interest_credited` | `opened_on` | `resolve_on` | `credited_on` | `closed_cycle` | `marks` |
|---|---|---|---|---|---|---|---|---|---|---|
| 0 | 2 `CREDITED` | 100,000 | 100,000 | 0 | 12,884 | 26 Feb | 1 May | 5 Mar | 3 | 0 |

LEDGER at the end: `posted_balance` 31,460, `past_due` 0, `cycle_late_fee` 0, `grace` 1, `interest_sum` 125,840.

S1 was charged for `100,000 × 31 + 40,000 = 3,140,000` cent-days, 6,280 cents, and S2 for `146,280 × 8 + 136,280 × 21 = 4,032,120`, 8,064 cents. Without the purchase S0 was paid in full, so S1 bears no interest and asks for 40,000. Only 10,000 came by 24 February: grace is lost after all, and S2 bears interest from its cut on. The credited amounts leave the sum with `106,280 × 29 = 3,082,120`, and the 10,000 count as paid on the due day, which takes out `10,000 × 22 = 220,000` more. `4,032,120 − 3,082,120 − 220,000 = 730,000` cent-days cost 1,460 cents. `6,280 + 8,064 − 1,460 = 12,884` cents come back, and `144,344 − 100,000 − 12,884 = 31,460` stay.

## E52: a payment that nobody credited, claimed in time

Run: rate 7,300, `DAYS = 32`.

| Time | Record |
|---|---|
| 1 Jan 12:00 | purchase 0 of 50,000 |
| 22 Jan 12:00 | claim 0: payment of 2,500 not credited, sent 20 Jan, statement 1 |
| 30 Jan 12:00 | verdict 0: upheld 2,500 |

| Statement | `purchases` | `payments` | `late_fee` | *interest* | `new_balance` | `minimum_due` | `flags` |
|---|---|---|---|---|---|---|---|
| S0 (closes 1 Jan) | 50,000 | 0 | 0 | 0 | 50,000 | 2,500 | 0 |
| S1 (closes 1 Feb) | 0 | 0 | 0 | 2,945 | 50,445 | 3,449 | 2 |

| Dispute | `state` | `disputed` | `credited` | `fee_credited` | `interest_credited` | `opened_on` | `resolve_on` | `credited_on` | `closed_cycle` | `marks` |
|---|---|---|---|---|---|---|---|---|---|---|
| 0 | 2 `CREDITED` | 2,500 | 2,500 | 0 | 0 | 22 Jan | 1 Apr | 30 Jan | 1 | 1 |

LEDGER at the end: `posted_balance` 50,445, `past_due` 0, `cycle_late_fee` 0, `grace` 1, `interest_sum` 0.

The payment would have stood on S1. While it is in dispute, S0 asks for `2,500 − 2,500 = 0` at least and 47,500 in all. The minimum is met and grace is lost. The 2,500 cost nothing: `47,500 × 31 = 1,472,500` cent-days, 2,945 cents.

## E53: the same, claimed after the fee

Run: rate 0, `DAYS = 30`.

| Time | Record |
|---|---|
| 1 Jan 12:00 | purchase 0 of 50,000 |
| 26 Jan 12:00 | claim 0: payment of 2,500 not credited, sent 20 Jan, statement 1 |
| 30 Jan 12:00 | verdict 0: upheld 2,500 |

| Statement | `purchases` | `payments` | `late_fee` | *interest* | `new_balance` | `minimum_due` | `flags` |
|---|---|---|---|---|---|---|---|
| S0 (closes 1 Jan) | 50,000 | 0 | 0 | 0 | 50,000 | 2,500 | 0 |

| Dispute | `state` | `disputed` | `credited` | `fee_credited` | `interest_credited` | `opened_on` | `resolve_on` | `credited_on` | `closed_cycle` | `marks` |
|---|---|---|---|---|---|---|---|---|---|---|
| 0 | 2 `CREDITED` | 2,500 | 2,500 | 2,500 | 0 | 26 Jan | 1 Apr | 30 Jan | 1 | 0 |

LEDGER at the end: `posted_balance` 47,500, `past_due` 1, `cycle_late_fee` 2,500, `grace` 2, `interest_sum` 1,377,500.

With the payment the minimum of S0 was met, so its fee was wrong: 2,500 of the payment and 2,500 of the fee come back.

## E54: the 60 days of a payment

Run: rate 0, `DAYS = 94`.

| Time | Record |
|---|---|
| 1 Jan 12:00 | purchase 0 of 50,000 |
| 2 Apr 23:59:59 | claim 0: payment of 2,500 not credited, sent 20 Jan, statement 1 |
| 3 Apr 00:00 | claim 1: payment of 2,600 not credited, sent 20 Jan, statement 1 |

| Statement | `purchases` | `payments` | `late_fee` | *interest* | `new_balance` | `minimum_due` | `flags` |
|---|---|---|---|---|---|---|---|
| S0 (closes 1 Jan) | 50,000 | 0 | 0 | 0 | 50,000 | 2,500 | 0 |
| S1 (closes 1 Feb) | 0 | 0 | 2,500 | 0 | 52,500 | 3,025 | 3 |
| S2 (closes 1 Mar) | 0 | 0 | 3,025 | 0 | 55,525 | 3,580 | 3 |
| S3 (closes 1 Apr) | 0 | 0 | 3,580 | 0 | 59,105 | 4,171 | 3 |

| Dispute | `state` | `disputed` | `credited` | `fee_credited` | `interest_credited` | `opened_on` | `resolve_on` | `credited_on` | `closed_cycle` | `marks` |
|---|---|---|---|---|---|---|---|---|---|---|
| 0 | 1 `OPEN` | 2,500 | 0 | 0 | 0 | 2 Apr | 1 Jul | — | 0 | 0 |
| 1 | 10 `REFUSED_LATE` | 0 | 0 | 0 | 0 | — | — | — | 0 | 0 |

LEDGER at the end: `posted_balance` 59,105, `past_due` 0, `cycle_late_fee` 0, `grace` 1, `interest_sum` 118,210.

A payment of 20 January should have been on S1, which is cut on 2 February. The 60th day after that is 2 April.

## E55: two payments of one day

Run: rate 0, `DAYS = 25`.

| Time | Record |
|---|---|
| 1 Jan 12:00 | purchase 0 of 50,000 |
| 21 Jan 12:00 | claim 0: payment of 2,500 not credited, sent 20 Jan, statement 1 |
| 21 Jan 12:00 | claim 1: payment of 2,500 not credited, sent 20 Jan, statement 1 |
| 21 Jan 12:00 | claim 2: payment of 2,600 not credited, sent 20 Jan, statement 1 |

| Statement | `purchases` | `payments` | `late_fee` | *interest* | `new_balance` | `minimum_due` | `flags` |
|---|---|---|---|---|---|---|---|
| S0 (closes 1 Jan) | 50,000 | 0 | 0 | 0 | 50,000 | 2,500 | 0 |

| Dispute | `state` | `disputed` | `credited` | `fee_credited` | `interest_credited` | `opened_on` | `resolve_on` | `credited_on` | `closed_cycle` | `marks` |
|---|---|---|---|---|---|---|---|---|---|---|
| 0 | 1 `OPEN` | 2,500 | 0 | 0 | 0 | 21 Jan | 1 Apr | — | 0 | 1 |
| 1 | 9 `REFUSED_DUPLICATE` | 0 | 0 | 0 | 0 | — | — | — | 0 | 0 |
| 2 | 1 `OPEN` | 2,600 | 0 | 0 | 0 | 21 Jan | 1 Apr | — | 0 | 1 |

LEDGER at the end: `posted_balance` 50,000, `past_due` 0, `cycle_late_fee` 0, `grace` 2, `interest_sum` 1,077,600.

A payment that nobody credited has no number. Two claims with one day and one amount are taken for one error.

## E56: a restart in the middle of a dispute

Run: rate 7,300, `DAYS = 92`. The process ends after the CHECKPOINT of 10 Feb 00:00.

| Time | Record |
|---|---|
| 1 Jan 12:00 | purchase 0 of 100,000 |
| 26 Jan 12:00 | claim 0: purchase 0, 100,000, not as agreed, posted 1 Jan, statement 0 |

| Statement | `purchases` | `payments` | `late_fee` | *interest* | `new_balance` | `minimum_due` | `flags` |
|---|---|---|---|---|---|---|---|
| S0 (closes 1 Jan) | 100,000 | 0 | 0 | 0 | 100,000 | 2,500 | 0 |
| S1 (closes 1 Feb) | 0 | 0 | 2,500 | 6,240 | 108,740 | 9,827 | 7 |
| S2 (closes 1 Mar) | 0 | 0 | 0 | 6,306 | 115,046 | 7,456 | 4 |
| S3 (closes 1 Apr) | 0 | 0 | 0 | 0 | 0 | 0 | 0 |

| Dispute | `state` | `disputed` | `credited` | `fee_credited` | `interest_credited` | `opened_on` | `resolve_on` | `credited_on` | `closed_cycle` | `marks` |
|---|---|---|---|---|---|---|---|---|---|---|
| 0 | 5 `LAPSED` | 100,000 | 100,000 | 2,500 | 12,546 | 26 Jan | 1 Apr | 1 Apr | 3 | 0 |

LEDGER at the end: `posted_balance` 0, `past_due` 0, `cycle_late_fee` 0, `grace` 0, `interest_sum` 0.

All that a dispute carries from one step to the next is in its slot: the run gives the table of E31.

## E57: the two records in bytes

A `DISPUTE_CLAIM` in place 0 of account 0, for 100,000 of purchase 0 that was posted on 1 January 2028, statement 0, reason 3, on 10 January at 12:00, in the run of every example; the zero bytes after the last line are left out.

```
00000000000000000080aead7b706919
1b000000090001a0a086010000000000
00000000000000000180aa5e01000000
00000000000000000000000000000000
010000000b00000003000000c0520000
```

`record_crc32 = 0x5EAA8001`.

A `DISPUTE_VERDICT` that upholds 100,000 of it at the same time.

```
00000000000000000080aead7b706919
1b0000000a0001a0a086010000000000
0000000000000000067d66bc01000000
00000000000000000000000000000000
01000000000000000100000000000000
```

`record_crc32 = 0xBC667D06`.

## E58: records that are refused

Each row changes the bytes named in one record of E57 (little endian), and gives it a right checksum again. A refused record is dead-lettered with `dlq_reason = 11` and `dlq_op_index = 0`, and changes no slot. The run has two accounts with places 27 to 34 and 35 to 42. One place further there is no slot, and the host refuses the record: `dlq_reason = 8`, `dlq_op_index = 255`.

| Record | Changed | Told |
|---|---|---|
| claim | bytes 24 to 31 = 99,999,999 | accepted |
| claim | bytes 24 to 31 = 100,000,000 | refused |
| claim | bytes 24 to 31 = 0 | refused |
| claim | byte 32 = 1 | refused |
| claim | bytes 16 to 19 = 28 | accepted |
| claim | bytes 16 to 19 = 34 | accepted |
| claim | bytes 16 to 19 = 35 | refused |
| claim | bytes 16 to 19 = 26 | refused |
| claim | bytes 16 to 19 = 42, bytes 64 to 67 = 2, bytes 68 to 71 = 19 | accepted |
| claim | bytes 16 to 19 = 43, bytes 64 to 67 = 2, bytes 68 to 71 = 19 | beyond the table |
| claim | bytes 64 to 67 = 2 | refused |
| claim | bytes 68 to 71 = 18 | accepted |
| claim | bytes 68 to 71 = 19 | refused |
| claim | byte 72 = 1 | accepted |
| claim | byte 72 = 2 | refused |
| claim | byte 72 = 4 | refused |
| claim | byte 72 = 4, bytes 68 to 71 = 0 | accepted |
| claim | byte 72 = 4, bytes 68 to 71 = 0, byte 73 = 1 | refused |
| claim | byte 72 = 5 | refused |
| claim | byte 73 = 31 | accepted |
| claim | byte 73 = 32 | refused |
| claim | byte 74 = 3 | accepted |
| claim | byte 74 = 4 | refused |
| claim | byte 75 = 1 | refused |
| claim | bytes 76 to 79 = 21,244 | accepted |
| claim | bytes 76 to 79 = 21,245 | refused |
| claim | bytes 76 to 79 = 21,183 | refused |
| claim | byte 80 = 1 | refused |
| verdict | byte 72 = 2 | accepted |
| verdict | byte 72 = 3 | accepted |
| verdict | byte 72 = 4 | refused |
| verdict | byte 72 = 0 | refused |
| verdict | bytes 68 to 71 = 11 | refused |
| verdict | byte 73 = 1 | refused |
| verdict | bytes 64 to 67 = 2 | refused |
| verdict | bytes 24 to 31 = 0 | refused |

## E59: a second record for one place

All are for place 0 of account 0, on the first day and before the first TICK.

| Records | `legs` | `claim_amount` | `verdict_amount` |
|---|---|---|---|
| claim of 100,000 | 1 | 100,000 | 0 |
| claim of 100,000, then claim of 100,000 | 1 | 100,000 | 0 |
| claim of 100,000, then claim of 90,000 | 5 | 100,000 | 0 |
| upheld 100,000 | 2 | 0 | 100,000 |
| upheld 100,000, then claim of 100,000 | 3 | 100,000 | 100,000 |
| upheld 100,000, then denied 100,000 | 10 | 0 | 100,000 |
| claim of 100,000, then upheld 100,000, then upheld 90,000, then claim of 80,000 | 15 | 100,000 | 100,000 |

The first record of a kind stands. A different one leaves a bit, so that it can be counted; the same one again leaves nothing.

## E60: the last day of a dispute and the last day of a claim

A dispute's last day follows from the epoch day of the receipt and the cycle day of the account.

| Receipt | Cycle day | Last day | Days |
|---|---|---|---|
| 5 Jan 2028 | 1 | 1 Apr 2028 | 87 |
| 1 Jan 2028 | 1 | 1 Mar 2028 | 60 |
| 2 Jan 2028 | 1 | 1 Apr 2028 | 90 |
| 2 Jan 2027 | 1 | 1 Apr 2027 | 89 |
| 2 Jul 2028 | 1 | 30 Sep 2028 | 90 |
| 2 Dec 2027 | 1 | 1 Mar 2028 | 90 |
| 15 Feb 2028 | 15 | 15 Apr 2028 | 60 |
| 16 Feb 2028 | 15 | 15 May 2028 | 89 |
| 16 Jul 2028 | 15 | 14 Oct 2028 | 90 |
| 29 Feb 2028 | 28 | 28 May 2028 | 89 |

The last day of a claim that is not of unauthorized use is the 60th after the cut of the first statement that shows the amount.

| Statement cut | Last day | Days |
|---|---|---|
| 2 Jan 2028 | 2 Mar 2028 | 60 |
| 2 Jan 2027 | 3 Mar 2027 | 60 |
| 29 Feb 2028 | 29 Apr 2028 | 60 |
| 2 Dec 2028 | 31 Jan 2029 | 60 |

## E61: a stream without disputes, beside version 8

Of `interest-examples.md`, the stream of E25 is run at version 8 and at version 11 with `D = 8`. The table has 21 slots at version 8 and 37 at version 11. Those of version 8 are equal byte for byte at every barrier, the others are zero, and the outputs are equal.
