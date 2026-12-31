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
| E62 to E69 | money that is claimed again after a denial or a withdrawal |
| E70 to E77 | single numbers: how far back a repeat fee looks, a late cut, the due day, the day of the claim, the day of the cut |
| E78 to E89, E91 to E93 | the ways in which claims on one purchase can meet |
| E94 | a verdict whose record names an earlier day |
| E90 | where the judging begins for a payment that was not credited |
| E95 to E97 | a claim that is refused for what comes right after its step, and one that finds it in its step |

`disputes-refunds-examples.md` has the examples in which a merchant refund meets a dispute.

**The run of every example**, unless its line "Run" says otherwise:

- `R = 11`, `A = 2`, `N = 8`, `I = 4`, `F = 0`, `D = 8`, `HOLD_DAYS = 7`, `START_DAY = 21,184` (1 January 2028), late fees 3,000 (first) and 4,100 (repeat).
- A TICK stands at 00:00 of every day from 2 January to the end of the range, with a CHECKPOINT after it. All times are UTC.
- Account 0 is opened at the start of the range with limit 99,999,999, cycle day 1 and the *rate* that "Run" names. At 7,300, which is 73%, 500 cent-days cost one cent. Account 1 is not opened.
- "Purchase `n` of `x`" is a request for `x` (`AUTH_DECIDE`, `AUTH_RECORD`) and its `CLEARING` as part 0 and final, all at the time named. The request reads the chip and carries the correct value for it (`front-of-path-examples.md`), without which version 10 and later ones refuse it; the byte `presentation` that it leaves on the approval is not stated. "In parts" makes only part 0 come then, with `more` 1, and "part `k`, the last" is a later part with `more` 0.
- A record stands in the stream where its row stands, at the time named. "Stamped" gives it another `timestamp_ns` than that.
- Payments take the numbers 0, 1, 2, … in the order of the table. "Claim `k`" and "verdict `k`" are a `DISPUTE_CLAIM` and a `DISPUTE_VERDICT` for place `k` of account 0. "Unauthorized" is reason 1, "not as agreed" reason 3, "payment not credited" reason 4.

**How to read the tables.** Amounts are cents. "S`c`" is `statement(0, c)`; *interest* is not a field, it is `interest_sum × rate / 3,650,000`, truncated. `flags` is `PAST_DUE` + 2 × `NO_GRACE` + 4 × `IN_DISPUTE`. Days are written as dates; "—" is 0 in a place where no day was set. `marks` is `SET_ASIDE`. In state 6 `credited_on` is the day of the withdrawal. With these dates S0 is cut on 2 January and due on 24 January, S1 on 2 and 24 February, S2 on 2 and 24 March. LEDGER is slot 3. "At the end" is after the last record.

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

| Dispute | `state` | `disputed` | `credited` | `fee_credited` | `interest_credited` | `opened_on` | `resolve_on` | `credited_on` | `closed_cycle` | `marks` | `turn` | `beside` |
|---|---|---|---|---|---|---|---|---|---|---|---|---|
| 0 | 2 `CREDITED` | 100,000 | 100,000 | 2,500 | 0 | 26 Jan | 1 Apr | 28 Jan | 1 | 0 | 1 | 0 |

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

| Dispute | `state` | `disputed` | `credited` | `fee_credited` | `interest_credited` | `opened_on` | `resolve_on` | `credited_on` | `closed_cycle` | `marks` | `turn` | `beside` |
|---|---|---|---|---|---|---|---|---|---|---|---|---|
| 0 | 2 `CREDITED` | 100,000 | 100,000 | 6,025 | 0 | 26 Feb | 1 May | 28 Feb | 2 | 0 | 1 | 0 |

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

| Dispute | `state` | `disputed` | `credited` | `fee_credited` | `interest_credited` | `opened_on` | `resolve_on` | `credited_on` | `closed_cycle` | `marks` | `turn` | `beside` |
|---|---|---|---|---|---|---|---|---|---|---|---|---|
| 0 | 2 `CREDITED` | 100,000 | 100,000 | 10,125 | 0 | 26 Mar | 1 Jun | 28 Mar | 3 | 0 | 1 | 0 |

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

| Dispute | `state` | `disputed` | `credited` | `fee_credited` | `interest_credited` | `opened_on` | `resolve_on` | `credited_on` | `closed_cycle` | `marks` | `turn` | `beside` |
|---|---|---|---|---|---|---|---|---|---|---|---|---|
| 0 | 2 `CREDITED` | 100,000 | 100,000 | 0 | 0 | 26 Feb | 1 May | 28 Feb | 2 | 0 | 1 | 0 |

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

| Dispute | `state` | `disputed` | `credited` | `fee_credited` | `interest_credited` | `opened_on` | `resolve_on` | `credited_on` | `closed_cycle` | `marks` | `turn` | `beside` |
|---|---|---|---|---|---|---|---|---|---|---|---|---|
| 0 | 2 `CREDITED` | 100,000 | 100,000 | 7,100 | 0 | 26 Feb | 1 May | 28 Feb | 2 | 0 | 1 | 0 |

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

| Dispute | `state` | `disputed` | `credited` | `fee_credited` | `interest_credited` | `opened_on` | `resolve_on` | `credited_on` | `closed_cycle` | `marks` | `turn` | `beside` |
|---|---|---|---|---|---|---|---|---|---|---|---|---|
| 0 | 2 `CREDITED` | 100,000 | 100,000 | 4,100 | 0 | 26 Feb | 1 May | 28 Feb | 2 | 0 | 1 | 0 |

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

| Dispute | `state` | `disputed` | `credited` | `fee_credited` | `interest_credited` | `opened_on` | `resolve_on` | `credited_on` | `closed_cycle` | `marks` | `turn` | `beside` |
|---|---|---|---|---|---|---|---|---|---|---|---|---|
| 0 | 2 `CREDITED` | 100,000 | 100,000 | 3,600 | 0 | 26 Feb | 1 May | 28 Feb | 2 | 0 | 1 | 0 |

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

| Dispute | `state` | `disputed` | `credited` | `fee_credited` | `interest_credited` | `opened_on` | `resolve_on` | `credited_on` | `closed_cycle` | `marks` | `turn` | `beside` |
|---|---|---|---|---|---|---|---|---|---|---|---|---|
| 0 | 2 `CREDITED` | 60,000 | 60,000 | 1,640 | 0 | 26 Feb | 1 May | 28 Feb | 2 | 0 | 1 | 0 |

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

| Dispute | `state` | `disputed` | `credited` | `fee_credited` | `interest_credited` | `opened_on` | `resolve_on` | `credited_on` | `closed_cycle` | `marks` | `turn` | `beside` |
|---|---|---|---|---|---|---|---|---|---|---|---|---|
| 0 | 2 `CREDITED` | 100,000 | 100,000 | 1,000 | 0 | 26 Feb | 1 May | 28 Feb | 2 | 0 | 1 | 0 |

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

| Dispute | `state` | `disputed` | `credited` | `fee_credited` | `interest_credited` | `opened_on` | `resolve_on` | `credited_on` | `closed_cycle` | `marks` | `turn` | `beside` |
|---|---|---|---|---|---|---|---|---|---|---|---|---|
| 0 | 3 `CREDITED_PART` | 100,000 | 40,000 | 0 | 0 | 26 Jan | 1 Apr | 28 Jan | 1 | 0 | 1 | 0 |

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

| Dispute | `state` | `disputed` | `credited` | `fee_credited` | `interest_credited` | `opened_on` | `resolve_on` | `credited_on` | `closed_cycle` | `marks` | `turn` | `beside` |
|---|---|---|---|---|---|---|---|---|---|---|---|---|
| 0 | 2 `CREDITED` | 60,000 | 60,000 | 2,500 | 0 | 26 Jan | 1 Apr | 28 Jan | 1 | 0 | 1 | 0 |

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

| Dispute | `state` | `disputed` | `credited` | `fee_credited` | `interest_credited` | `opened_on` | `resolve_on` | `credited_on` | `closed_cycle` | `marks` | `turn` | `beside` |
|---|---|---|---|---|---|---|---|---|---|---|---|---|
| 0 | 2 `CREDITED` | 60,000 | 60,000 | 2,500 | 0 | 26 Jan | 1 Apr | 27 Jan | 1 | 0 | 1 | 0 |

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

| Dispute | `state` | `disputed` | `credited` | `fee_credited` | `interest_credited` | `opened_on` | `resolve_on` | `credited_on` | `closed_cycle` | `marks` | `turn` | `beside` |
|---|---|---|---|---|---|---|---|---|---|---|---|---|
| 0 | 2 `CREDITED` | 60,000 | 60,000 | 1,000 | 0 | 26 Jan | 1 Apr | 28 Jan | 1 | 0 | 1 | 0 |
| 1 | 2 `CREDITED` | 1,500 | 1,500 | 1,500 | 0 | 26 Jan | 1 Apr | 28 Jan | 1 | 0 | 1 | 0 |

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

| Dispute | `state` | `disputed` | `credited` | `fee_credited` | `interest_credited` | `opened_on` | `resolve_on` | `credited_on` | `closed_cycle` | `marks` | `turn` | `beside` |
|---|---|---|---|---|---|---|---|---|---|---|---|---|
| 0 | 2 `CREDITED` | 1,500 | 1,500 | 0 | 0 | 26 Jan | 1 Apr | 28 Jan | 1 | 0 | 1 | 0 |
| 1 | 2 `CREDITED` | 60,000 | 60,000 | 2,500 | 0 | 26 Jan | 1 Apr | 28 Jan | 1 | 0 | 1 | 0 |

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

| Dispute | `state` | `disputed` | `credited` | `fee_credited` | `interest_credited` | `opened_on` | `resolve_on` | `credited_on` | `closed_cycle` | `marks` | `turn` | `beside` |
|---|---|---|---|---|---|---|---|---|---|---|---|---|
| 0 | 4 `DENIED` | 100,000 | 0 | 0 | 0 | 10 Jan | 1 Apr | — | 2 | 1 | 1 | 0 |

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

| Dispute | `state` | `disputed` | `credited` | `fee_credited` | `interest_credited` | `opened_on` | `resolve_on` | `credited_on` | `closed_cycle` | `marks` | `turn` | `beside` |
|---|---|---|---|---|---|---|---|---|---|---|---|---|
| 0 | 2 `CREDITED` | 100,000 | 100,000 | 2,500 | 0 | 26 Jan | 1 Apr | 28 Jan | 1 | 0 | 1 | 0 |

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

| Dispute | `state` | `disputed` | `credited` | `fee_credited` | `interest_credited` | `opened_on` | `resolve_on` | `credited_on` | `closed_cycle` | `marks` | `turn` | `beside` |
|---|---|---|---|---|---|---|---|---|---|---|---|---|
| 0 | 1 `OPEN` | 100,000 | 0 | 0 | 0 | 5 Feb | 1 May | — | 0 | 0 | 1 | 0 |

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

| Dispute | `state` | `disputed` | `credited` | `fee_credited` | `interest_credited` | `opened_on` | `resolve_on` | `credited_on` | `closed_cycle` | `marks` | `turn` | `beside` |
|---|---|---|---|---|---|---|---|---|---|---|---|---|
| 0 | 1 `OPEN` | 100,000 | 0 | 0 | 0 | 5 Feb | 1 May | — | 0 | 0 | 1 | 0 |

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

| Dispute | `state` | `disputed` | `credited` | `fee_credited` | `interest_credited` | `opened_on` | `resolve_on` | `credited_on` | `closed_cycle` | `marks` | `turn` | `beside` |
|---|---|---|---|---|---|---|---|---|---|---|---|---|
| 0 | 1 `OPEN` | 100,000 | 0 | 0 | 0 | 5 Feb | 1 May | — | 0 | 0 | 1 | 0 |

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

| Dispute | `state` | `disputed` | `credited` | `fee_credited` | `interest_credited` | `opened_on` | `resolve_on` | `credited_on` | `closed_cycle` | `marks` | `turn` | `beside` |
|---|---|---|---|---|---|---|---|---|---|---|---|---|
| 0 | 2 `CREDITED` | 100,000 | 100,000 | 0 | 6,200 | 5 Feb | 1 May | 10 Feb | 2 | 0 | 1 | 0 |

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

| Dispute | `state` | `disputed` | `credited` | `fee_credited` | `interest_credited` | `opened_on` | `resolve_on` | `credited_on` | `closed_cycle` | `marks` | `turn` | `beside` |
|---|---|---|---|---|---|---|---|---|---|---|---|---|
| 0 | 2 `CREDITED` | 100,000 | 100,000 | 0 | 6,200 | 5 Feb | 1 May | 10 Feb | 2 | 0 | 1 | 0 |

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

| Dispute | `state` | `disputed` | `credited` | `fee_credited` | `interest_credited` | `opened_on` | `resolve_on` | `credited_on` | `closed_cycle` | `marks` | `turn` | `beside` |
|---|---|---|---|---|---|---|---|---|---|---|---|---|
| 0 | 4 `DENIED` | 100,000 | 0 | 0 | 0 | 5 Jan | 1 Apr | — | 2 | 1 | 1 | 0 |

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

| Dispute | `state` | `disputed` | `credited` | `fee_credited` | `interest_credited` | `opened_on` | `resolve_on` | `credited_on` | `closed_cycle` | `marks` | `turn` | `beside` |
|---|---|---|---|---|---|---|---|---|---|---|---|---|
| 0 | 4 `DENIED` | 100,000 | 0 | 0 | 0 | 5 Jan | 1 Apr | — | 2 | 1 | 1 | 0 |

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

| Dispute | `state` | `disputed` | `credited` | `fee_credited` | `interest_credited` | `opened_on` | `resolve_on` | `credited_on` | `closed_cycle` | `marks` | `turn` | `beside` |
|---|---|---|---|---|---|---|---|---|---|---|---|---|
| 0 | 1 `OPEN` | 200 | 0 | 0 | 0 | 5 Jan | 1 Apr | — | 0 | 1 | 1 | 0 |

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

| Dispute | `state` | `disputed` | `credited` | `fee_credited` | `interest_credited` | `opened_on` | `resolve_on` | `credited_on` | `closed_cycle` | `marks` | `turn` | `beside` |
|---|---|---|---|---|---|---|---|---|---|---|---|---|
| 0 | 1 `OPEN` | 200 | 0 | 0 | 0 | 5 Jan | 1 Apr | — | 0 | 1 | 1 | 0 |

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

| Dispute | `state` | `disputed` | `credited` | `fee_credited` | `interest_credited` | `opened_on` | `resolve_on` | `credited_on` | `closed_cycle` | `marks` | `turn` | `beside` |
|---|---|---|---|---|---|---|---|---|---|---|---|---|
| 0 | 2 `CREDITED` | 100,000 | 100,000 | 2,500 | 6,240 | 26 Jan | 1 Apr | 28 Feb | 2 | 0 | 1 | 0 |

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

| Dispute | `state` | `disputed` | `credited` | `fee_credited` | `interest_credited` | `opened_on` | `resolve_on` | `credited_on` | `closed_cycle` | `marks` | `turn` | `beside` |
|---|---|---|---|---|---|---|---|---|---|---|---|---|
| 0 | 4 `DENIED` | 100,000 | 0 | 0 | 0 | 26 Jan | 1 Apr | — | 2 | 0 | 1 | 0 |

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

| Dispute | `state` | `disputed` | `credited` | `fee_credited` | `interest_credited` | `opened_on` | `resolve_on` | `credited_on` | `closed_cycle` | `marks` | `turn` | `beside` |
|---|---|---|---|---|---|---|---|---|---|---|---|---|
| 0 | 3 `CREDITED_PART` | 100,000 | 40,000 | 0 | 0 | 5 Jan | 1 Apr | 10 Feb | 2 | 1 | 1 | 0 |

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

| Dispute | `state` | `disputed` | `credited` | `fee_credited` | `interest_credited` | `opened_on` | `resolve_on` | `credited_on` | `closed_cycle` | `marks` | `turn` | `beside` |
|---|---|---|---|---|---|---|---|---|---|---|---|---|
| 0 | 6 `WITHDRAWN` | 100,000 | 0 | 0 | 0 | 5 Jan | 1 Apr | 20 Jan | 1 | 1 | 1 | 0 |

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

| Dispute | `state` | `disputed` | `credited` | `fee_credited` | `interest_credited` | `opened_on` | `resolve_on` | `credited_on` | `closed_cycle` | `marks` | `turn` | `beside` |
|---|---|---|---|---|---|---|---|---|---|---|---|---|
| 0 | 6 `WITHDRAWN` | 100,000 | 0 | 0 | 0 | 5 Jan | 1 Apr | 20 Jan | 1 | 1 | 1 | 0 |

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

| Dispute | `state` | `disputed` | `credited` | `fee_credited` | `interest_credited` | `opened_on` | `resolve_on` | `credited_on` | `closed_cycle` | `marks` | `turn` | `beside` |
|---|---|---|---|---|---|---|---|---|---|---|---|---|
| 0 | 5 `LAPSED` | 100,000 | 100,000 | 2,500 | 12,546 | 26 Jan | 1 Apr | 1 Apr | 3 | 0 | 1 | 0 |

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

| Dispute | `state` | `disputed` | `credited` | `fee_credited` | `interest_credited` | `opened_on` | `resolve_on` | `credited_on` | `closed_cycle` | `marks` | `turn` | `beside` |
|---|---|---|---|---|---|---|---|---|---|---|---|---|
| 0 | 2 `CREDITED` | 100,000 | 100,000 | 0 | 0 | 10 Jan | 1 Apr | 20 Jan | 1 | 1 | 1 | 0 |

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

| Dispute | `state` | `disputed` | `credited` | `fee_credited` | `interest_credited` | `opened_on` | `resolve_on` | `credited_on` | `closed_cycle` | `marks` | `turn` | `beside` |
|---|---|---|---|---|---|---|---|---|---|---|---|---|
| 0 | 2 `CREDITED` | 100,000 | 100,000 | 0 | 0 | 22 Jan | 1 Apr | 30 Jan | 1 | 1 | 1 | 0 |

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

| Dispute | `state` | `disputed` | `credited` | `fee_credited` | `interest_credited` | `opened_on` | `resolve_on` | `credited_on` | `closed_cycle` | `marks` | `turn` | `beside` |
|---|---|---|---|---|---|---|---|---|---|---|---|---|
| 0 | 1 `OPEN` | 100,000 | 0 | 0 | 0 | 2 Mar | 31 May | — | 0 | 0 | 1 | 0 |
| 1 | 10 `REFUSED_LATE` | 0 | 0 | 0 | 0 | — | — | — | 0 | 0 | 0 | 0 |
| 2 | 1 `OPEN` | 50,000 | 0 | 0 | 0 | 3 Mar | 1 Jun | — | 0 | 0 | 1 | 0 |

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

| Dispute | `state` | `disputed` | `credited` | `fee_credited` | `interest_credited` | `opened_on` | `resolve_on` | `credited_on` | `closed_cycle` | `marks` | `turn` | `beside` |
|---|---|---|---|---|---|---|---|---|---|---|---|---|
| 0 | 4 `DENIED` | 100,000 | 0 | 0 | 0 | 5 Jan | 1 Apr | — | 3 | 1 | 1 | 0 |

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

| Dispute | `state` | `disputed` | `credited` | `fee_credited` | `interest_credited` | `opened_on` | `resolve_on` | `credited_on` | `closed_cycle` | `marks` | `turn` | `beside` |
|---|---|---|---|---|---|---|---|---|---|---|---|---|
| 0 | 5 `LAPSED` | 100,000 | 100,000 | 0 | 0 | 5 Jan | 1 Apr | 1 Apr | 3 | 1 | 1 | 0 |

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

| Dispute | `state` | `disputed` | `credited` | `fee_credited` | `interest_credited` | `opened_on` | `resolve_on` | `credited_on` | `closed_cycle` | `marks` | `turn` | `beside` |
|---|---|---|---|---|---|---|---|---|---|---|---|---|
| 0 | 4 `DENIED` | 100,000 | 0 | 0 | 0 | 5 Jan | 1 Apr | — | 3 | 1 | 1 | 0 |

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

| Dispute | `state` | `disputed` | `credited` | `fee_credited` | `interest_credited` | `opened_on` | `resolve_on` | `credited_on` | `closed_cycle` | `marks` | `turn` | `beside` |
|---|---|---|---|---|---|---|---|---|---|---|---|---|
| 0 | 5 `LAPSED` | 100,000 | 100,000 | 0 | 0 | 5 Jan | 1 Apr | 1 Apr | 3 | 1 | 1 | 0 |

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

| Dispute | `state` | `disputed` | `credited` | `fee_credited` | `interest_credited` | `opened_on` | `resolve_on` | `credited_on` | `closed_cycle` | `marks` | `turn` | `beside` |
|---|---|---|---|---|---|---|---|---|---|---|---|---|
| 0 | 2 `CREDITED` | 100,000 | 100,000 | 2,500 | 0 | 26 Jan | 1 Apr | 30 Jan | 1 | 0 | 1 | 0 |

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

| Dispute | `state` | `disputed` | `credited` | `fee_credited` | `interest_credited` | `opened_on` | `resolve_on` | `credited_on` | `closed_cycle` | `marks` | `turn` | `beside` |
|---|---|---|---|---|---|---|---|---|---|---|---|---|
| 0 | 4 `DENIED` | 100,000 | 0 | 0 | 0 | 20 Jan | 1 Apr | — | 1 | 1 | 1 | 0 |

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

| Dispute | `state` | `disputed` | `credited` | `fee_credited` | `interest_credited` | `opened_on` | `resolve_on` | `credited_on` | `closed_cycle` | `marks` | `turn` | `beside` |
|---|---|---|---|---|---|---|---|---|---|---|---|---|
| 0 | 10 `REFUSED_LATE` | 0 | 0 | 0 | 0 | — | — | — | 0 | 0 | 0 | 0 |
| 1 | 1 `OPEN` | 40,000 | 0 | 0 | 0 | 10 Mar | 1 Jun | — | 0 | 0 | 1 | 0 |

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

| Dispute | `state` | `disputed` | `credited` | `fee_credited` | `interest_credited` | `opened_on` | `resolve_on` | `credited_on` | `closed_cycle` | `marks` | `turn` | `beside` |
|---|---|---|---|---|---|---|---|---|---|---|---|---|
| 0 | 4 `DENIED` | 60,000 | 0 | 0 | 0 | 5 Jan | 1 Apr | — | 1 | 1 | 1 | 0 |
| 1 | 1 `OPEN` | 40,000 | 0 | 0 | 0 | 5 Jan | 1 Apr | — | 0 | 1 | 1 | 0 |
| 2 | 11 `REFUSED_NOTHING_LEFT` | 0 | 0 | 0 | 0 | — | — | — | 0 | 0 | 0 | 0 |
| 3 | 1 `OPEN` | 60,000 | 0 | 0 | 0 | 21 Jan | 1 Apr | — | 0 | 1 | 2 | 0 |
| 4 | 9 `REFUSED_DUPLICATE` | 0 | 0 | 0 | 0 | — | — | — | 0 | 0 | 0 | 0 |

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

| Dispute | `state` | `disputed` | `credited` | `fee_credited` | `interest_credited` | `opened_on` | `resolve_on` | `credited_on` | `closed_cycle` | `marks` | `turn` | `beside` |
|---|---|---|---|---|---|---|---|---|---|---|---|---|
| 0 | 3 `CREDITED_PART` | 100,000 | 40,000 | 0 | 0 | 5 Jan | 1 Apr | 10 Jan | 1 | 1 | 1 | 0 |
| 1 | 1 `OPEN` | 60,000 | 0 | 0 | 0 | 12 Jan | 1 Apr | — | 0 | 1 | 2 | 0 |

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

| Dispute | `state` | `disputed` | `credited` | `fee_credited` | `interest_credited` | `opened_on` | `resolve_on` | `credited_on` | `closed_cycle` | `marks` | `turn` | `beside` |
|---|---|---|---|---|---|---|---|---|---|---|---|---|
| 0 | 6 `WITHDRAWN` | 100,000 | 0 | 0 | 0 | 5 Jan | 1 Apr | 10 Jan | 1 | 1 | 1 | 0 |
| 1 | 1 `OPEN` | 100,000 | 0 | 0 | 0 | 12 Jan | 1 Apr | — | 0 | 1 | 2 | 0 |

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

| Dispute | `state` | `disputed` | `credited` | `fee_credited` | `interest_credited` | `opened_on` | `resolve_on` | `credited_on` | `closed_cycle` | `marks` | `turn` | `beside` |
|---|---|---|---|---|---|---|---|---|---|---|---|---|
| 0 | 4 `DENIED` | 100,000 | 0 | 0 | 0 | 5 Jan | 1 Apr | — | 1 | 1 | 1 | 0 |
| 1 | 1 `OPEN` | 100,000 | 0 | 0 | 0 | 12 Jan | 1 Apr | — | 0 | 1 | 2 | 0 |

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

| Dispute | `state` | `disputed` | `credited` | `fee_credited` | `interest_credited` | `opened_on` | `resolve_on` | `credited_on` | `closed_cycle` | `marks` | `turn` | `beside` |
|---|---|---|---|---|---|---|---|---|---|---|---|---|
| 0 | 4 `DENIED` | 100,000 | 0 | 0 | 0 | 5 Jan | 1 Apr | — | 1 | 1 | 1 | 0 |
| 1 | 1 `OPEN` | 30,000 | 0 | 0 | 0 | 12 Jan | 1 Apr | — | 0 | 1 | 2 | 0 |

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

| Dispute | `state` | `disputed` | `credited` | `fee_credited` | `interest_credited` | `opened_on` | `resolve_on` | `credited_on` | `closed_cycle` | `marks` | `turn` | `beside` |
|---|---|---|---|---|---|---|---|---|---|---|---|---|
| 0 | 8 `REFUSED_NO_SUCH_POSTING` | 0 | 0 | 0 | 0 | — | — | — | 0 | 0 | 0 | 0 |
| 1 | 8 `REFUSED_NO_SUCH_POSTING` | 0 | 0 | 0 | 0 | — | — | — | 0 | 0 | 0 | 0 |
| 2 | 8 `REFUSED_NO_SUCH_POSTING` | 0 | 0 | 0 | 0 | — | — | — | 0 | 0 | 0 | 0 |
| 3 | 8 `REFUSED_NO_SUCH_POSTING` | 0 | 0 | 0 | 0 | — | — | — | 0 | 0 | 0 | 0 |
| 4 | 8 `REFUSED_NO_SUCH_POSTING` | 0 | 0 | 0 | 0 | — | — | — | 0 | 0 | 0 | 0 |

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

| Dispute | `state` | `disputed` | `credited` | `fee_credited` | `interest_credited` | `opened_on` | `resolve_on` | `credited_on` | `closed_cycle` | `marks` | `turn` | `beside` |
|---|---|---|---|---|---|---|---|---|---|---|---|---|
| 0 | 1 `OPEN` | 80,000 | 0 | 0 | 0 | 5 Jan | 1 Apr | — | 0 | 1 | 1 | 0 |
| 1 | 9 `REFUSED_DUPLICATE` | 0 | 0 | 0 | 0 | — | — | — | 0 | 0 | 0 | 0 |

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

| Dispute | `state` | `disputed` | `credited` | `fee_credited` | `interest_credited` | `opened_on` | `resolve_on` | `credited_on` | `closed_cycle` | `marks` | `turn` | `beside` |
|---|---|---|---|---|---|---|---|---|---|---|---|---|
| 0 | 2 `CREDITED` | 40,000 | 40,000 | 0 | 0 | 10 Jan | 1 Apr | 12 Jan | 1 | 1 | 1 | 0 |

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

| Dispute | `state` | `disputed` | `credited` | `fee_credited` | `interest_credited` | `opened_on` | `resolve_on` | `credited_on` | `closed_cycle` | `marks` | `turn` | `beside` |
|---|---|---|---|---|---|---|---|---|---|---|---|---|
| 0 | 2 `CREDITED` | 100,000 | 100,000 | 2,500 | 0 | 26 Jan | 1 Apr | 28 Jan | 1 | 0 | 1 | 0 |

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

| Dispute | `state` | `disputed` | `credited` | `fee_credited` | `interest_credited` | `opened_on` | `resolve_on` | `credited_on` | `closed_cycle` | `marks` | `turn` | `beside` |
|---|---|---|---|---|---|---|---|---|---|---|---|---|
| 0 | 2 `CREDITED` | 100,000 | 100,000 | 0 | 12,884 | 26 Feb | 1 May | 5 Mar | 3 | 0 | 1 | 0 |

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

| Dispute | `state` | `disputed` | `credited` | `fee_credited` | `interest_credited` | `opened_on` | `resolve_on` | `credited_on` | `closed_cycle` | `marks` | `turn` | `beside` |
|---|---|---|---|---|---|---|---|---|---|---|---|---|
| 0 | 2 `CREDITED` | 2,500 | 2,500 | 0 | 0 | 22 Jan | 1 Apr | 30 Jan | 1 | 1 | 1 | 0 |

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

| Dispute | `state` | `disputed` | `credited` | `fee_credited` | `interest_credited` | `opened_on` | `resolve_on` | `credited_on` | `closed_cycle` | `marks` | `turn` | `beside` |
|---|---|---|---|---|---|---|---|---|---|---|---|---|
| 0 | 2 `CREDITED` | 2,500 | 2,500 | 2,500 | 0 | 26 Jan | 1 Apr | 30 Jan | 1 | 0 | 1 | 0 |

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

| Dispute | `state` | `disputed` | `credited` | `fee_credited` | `interest_credited` | `opened_on` | `resolve_on` | `credited_on` | `closed_cycle` | `marks` | `turn` | `beside` |
|---|---|---|---|---|---|---|---|---|---|---|---|---|
| 0 | 1 `OPEN` | 2,500 | 0 | 0 | 0 | 2 Apr | 1 Jul | — | 0 | 0 | 1 | 0 |
| 1 | 10 `REFUSED_LATE` | 0 | 0 | 0 | 0 | — | — | — | 0 | 0 | 0 | 0 |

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

| Dispute | `state` | `disputed` | `credited` | `fee_credited` | `interest_credited` | `opened_on` | `resolve_on` | `credited_on` | `closed_cycle` | `marks` | `turn` | `beside` |
|---|---|---|---|---|---|---|---|---|---|---|---|---|
| 0 | 1 `OPEN` | 2,500 | 0 | 0 | 0 | 21 Jan | 1 Apr | — | 0 | 1 | 1 | 0 |
| 1 | 9 `REFUSED_DUPLICATE` | 0 | 0 | 0 | 0 | — | — | — | 0 | 0 | 0 | 0 |
| 2 | 1 `OPEN` | 2,600 | 0 | 0 | 0 | 21 Jan | 1 Apr | — | 0 | 1 | 1 | 0 |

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

| Dispute | `state` | `disputed` | `credited` | `fee_credited` | `interest_credited` | `opened_on` | `resolve_on` | `credited_on` | `closed_cycle` | `marks` | `turn` | `beside` |
|---|---|---|---|---|---|---|---|---|---|---|---|---|
| 0 | 5 `LAPSED` | 100,000 | 100,000 | 2,500 | 12,546 | 26 Jan | 1 Apr | 1 Apr | 3 | 0 | 1 | 0 |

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

## E61: a stream without disputes, beside version 10

Of `interest-examples.md`, the stream of E25, with the presentation of the requests here, is run at version 10 and at version 11 with `F = 0` and `D = 8`. The table has 21 slots at version 10 and 37 at version 11. Those of version 10 are equal byte for byte at every barrier, the others are zero, and the outputs are equal.

## E62: claimed again after the due day, for another error

Run: rate 7,300, `DAYS = 46`.

| Time | Record |
|---|---|
| 1 Jan 12:00 | purchase 0 of 100,000 |
| 1 Jan 12:00 | purchase 1 of 50,000 |
| 5 Jan 12:00 | claim 0: purchase 0, 100,000, not as agreed, posted 1 Jan, statement 0 |
| 5 Feb 12:00 | verdict 0: denied 100,000 |
| 10 Feb 12:00 | claim 1: purchase 0, 100,000, unauthorized, posted 1 Jan, statement 0 |
| 15 Feb 12:00 | verdict 1: upheld 100,000 |

| Statement | `purchases` | `payments` | `late_fee` | *interest* | `new_balance` | `minimum_due` | `flags` |
|---|---|---|---|---|---|---|---|
| S0 (closes 1 Jan) | 150,000 | 0 | 0 | 0 | 150,000 | 2,500 | 0 |
| S1 (closes 1 Feb) | 0 | 0 | 2,500 | 3,140 | 155,640 | 7,196 | 7 |

| Dispute | `state` | `disputed` | `credited` | `fee_credited` | `interest_credited` | `opened_on` | `resolve_on` | `credited_on` | `closed_cycle` | `marks` | `turn` | `beside` |
|---|---|---|---|---|---|---|---|---|---|---|---|---|
| 0 | 4 `DENIED` | 100,000 | 0 | 0 | 0 | 5 Jan | 1 Apr | — | 2 | 1 | 1 | 0 |
| 1 | 2 `CREDITED` | 100,000 | 100,000 | 0 | 0 | 10 Feb | 1 May | 15 Feb | 2 | 0 | 2 | 0 |

LEDGER at the end: `posted_balance` 55,640, `past_due` 0, `cycle_late_fee` 0, `grace` 1, `interest_sum` 778,960.

After the TICK at 15 Feb 00:00, LEDGER: `posted_balance` 155,640, `grace` 1, `interest_sum` 723,320.

S0 asked for `150,000 − 100,000 = 50,000`, nothing was paid, and the fee is 2,500. S1 charged `50,000 × 23 + 52,500 × 8 = 1,570,000` cent-days, 3,140 cents. None of that is for the disputed purchase. Claim 1 was opened after the due day of S0, so it does not count for S0. Its credit takes the place of what S0 left out for claim 0: S0 still asks for 50,000, and not for `150,000 − 100,000 − 100,000`. On every day of cycle 1 from the due test on, claim 0 had set the 100,000 aside, so the credit takes no day off the sum. The 100,000 comes back and nothing else. The balance is `155,640 − 100,000 = 55,640`, and the 14 days from 2 to 15 February hold `55,640 × 14 = 778,960`, as in a year without the purchase.

## E63: the same, the first claim withdrawn

Run: rate 7,300, `DAYS = 46`.

| Time | Record |
|---|---|
| 1 Jan 12:00 | purchase 0 of 100,000 |
| 1 Jan 12:00 | purchase 1 of 50,000 |
| 5 Jan 12:00 | claim 0: purchase 0, 100,000, not as agreed, posted 1 Jan, statement 0 |
| 5 Feb 12:00 | verdict 0: withdrawn 100,000 |
| 10 Feb 12:00 | claim 1: purchase 0, 100,000, unauthorized, posted 1 Jan, statement 0 |
| 15 Feb 12:00 | verdict 1: upheld 100,000 |

| Statement | `purchases` | `payments` | `late_fee` | *interest* | `new_balance` | `minimum_due` | `flags` |
|---|---|---|---|---|---|---|---|
| S0 (closes 1 Jan) | 150,000 | 0 | 0 | 0 | 150,000 | 2,500 | 0 |
| S1 (closes 1 Feb) | 0 | 0 | 2,500 | 3,140 | 155,640 | 7,196 | 7 |

| Dispute | `state` | `disputed` | `credited` | `fee_credited` | `interest_credited` | `opened_on` | `resolve_on` | `credited_on` | `closed_cycle` | `marks` | `turn` | `beside` |
|---|---|---|---|---|---|---|---|---|---|---|---|---|
| 0 | 6 `WITHDRAWN` | 100,000 | 0 | 0 | 0 | 5 Jan | 1 Apr | 5 Feb | 2 | 1 | 1 | 0 |
| 1 | 2 `CREDITED` | 100,000 | 100,000 | 0 | 0 | 10 Feb | 1 May | 15 Feb | 2 | 0 | 2 | 0 |

LEDGER at the end: `posted_balance` 55,640, `past_due` 0, `cycle_late_fee` 0, `grace` 1, `interest_sum` 778,960.

After the TICK at 15 Feb 00:00, LEDGER: `posted_balance` 155,640, `grace` 1, `interest_sum` 1,723,320.

Claim 0 kept the 100,000 out of the balance up to 4 February. From the day of the withdrawal on they cost interest: `55,640 × 3 + 155,640 × 10 = 1,723,320` cent-days by the end of 14 February. The credit takes off the days from 5 February on and leaves `55,640 × 14 = 778,960`. S0 and S1 stay as they were.

## E64: a claim withdrawn and made again, then silence

Run: rate 0, `DAYS = 122`.

| Time | Record |
|---|---|
| 1 Jan 12:00 | purchase 0 of 100,000 |
| 1 Jan 12:00 | purchase 1 of 50,000 |
| 5 Jan 12:00 | claim 0: purchase 0, 100,000, not as agreed, posted 1 Jan, statement 0 |
| 5 Feb 12:00 | verdict 0: withdrawn 100,000 |
| 10 Feb 12:00 | claim 1: purchase 0, 100,000, not as agreed, posted 1 Jan, statement 0 |

| Statement | `purchases` | `payments` | `late_fee` | *interest* | `new_balance` | `minimum_due` | `flags` |
|---|---|---|---|---|---|---|---|
| S0 (closes 1 Jan) | 150,000 | 0 | 0 | 0 | 150,000 | 2,500 | 0 |
| S1 (closes 1 Feb) | 0 | 0 | 2,500 | 0 | 152,500 | 4,025 | 7 |
| S2 (closes 1 Mar) | 0 | 0 | 2,500 | 0 | 155,000 | 4,050 | 7 |
| S3 (closes 1 Apr) | 0 | 0 | 3,025 | 0 | 158,025 | 4,605 | 7 |
| S4 (closes 1 May) | 0 | 0 | 3,555 | 0 | 61,580 | 4,170 | 3 |

| Dispute | `state` | `disputed` | `credited` | `fee_credited` | `interest_credited` | `opened_on` | `resolve_on` | `credited_on` | `closed_cycle` | `marks` | `turn` | `beside` |
|---|---|---|---|---|---|---|---|---|---|---|---|---|
| 0 | 6 `WITHDRAWN` | 100,000 | 0 | 0 | 0 | 5 Jan | 1 Apr | 5 Feb | 2 | 1 | 1 | 0 |
| 1 | 5 `LAPSED` | 100,000 | 100,000 | 0 | 0 | 10 Feb | 1 May | 1 May | 4 | 0 | 2 | 0 |

LEDGER at the end: `posted_balance` 61,580, `past_due` 0, `cycle_late_fee` 0, `grace` 1, `interest_sum` 0.

S0 asks for 50,000: a fee of 2,500. S1, while claim 1 is open, asks for `152,500 − 100,000 − 2,500 = 50,000`, the fee for S0 being withheld as related: again 2,500. S2 asks for `155,000 − 100,000 − 2,500 = 52,500`, so for `525 + 2,500 = 3,025`, and that is the fee. S3 is `158,025`. It asks for no fee for S0, 2,500 for S1 and 3,000 for S2, `50,000 + 5,500 = 55,500`, so for `555 + 3,000 = 3,555`. Nobody decides claim 1, and it lapses on 1 May. S0 left the 100,000 out for claim 0 and S1 to S3 for claim 1. No statement asks for less than it did, so no fee comes back: `50,000 + 2,500 + 2,500 + 3,025 + 3,555 = 61,580`.

## E65: a smaller claim denied, then the whole claimed

Run: rate 7,300, `DAYS = 46`.

| Time | Record |
|---|---|
| 1 Jan 12:00 | purchase 0 of 100,000 |
| 1 Jan 12:00 | purchase 1 of 50,000 |
| 5 Jan 12:00 | claim 0: purchase 0, 60,000, not as agreed, posted 1 Jan, statement 0 |
| 5 Feb 12:00 | verdict 0: denied 60,000 |
| 10 Feb 12:00 | claim 1: purchase 0, 100,000, unauthorized, posted 1 Jan, statement 0 |
| 15 Feb 12:00 | verdict 1: upheld 100,000 |

| Statement | `purchases` | `payments` | `late_fee` | *interest* | `new_balance` | `minimum_due` | `flags` |
|---|---|---|---|---|---|---|---|
| S0 (closes 1 Jan) | 150,000 | 0 | 0 | 0 | 150,000 | 2,500 | 0 |
| S1 (closes 1 Feb) | 0 | 0 | 2,500 | 5,620 | 158,120 | 9,701 | 7 |

| Dispute | `state` | `disputed` | `credited` | `fee_credited` | `interest_credited` | `opened_on` | `resolve_on` | `credited_on` | `closed_cycle` | `marks` | `turn` | `beside` |
|---|---|---|---|---|---|---|---|---|---|---|---|---|
| 0 | 4 `DENIED` | 60,000 | 0 | 0 | 0 | 5 Jan | 1 Apr | — | 2 | 1 | 1 | 0 |
| 1 | 2 `CREDITED` | 100,000 | 100,000 | 0 | 2,480 | 10 Feb | 1 May | 15 Feb | 2 | 0 | 2 | 0 |

LEDGER at the end: `posted_balance` 55,640, `past_due` 0, `cycle_late_fee` 0, `grace` 1, `interest_sum` 778,960.

S0 asked for `150,000 − 60,000 = 90,000`, and S1 charged `90,000 × 23 + 92,500 × 8 = 2,810,000` cent-days, 5,620 cents. Of the 100,000 that is credited, 60,000 was set aside and never charged, and 40,000 was charged on 31 days: `2,810,000 − 40,000 × 31 = 1,570,000`, and `5,620 − 3,140 = 2,480` comes back. S0 asks for 50,000 now, and its minimum is 2,500 as before, so the fee stays. The end is that of E62.

## E66: two claims on two parts, one claimed again

Run: rate 7,300, `DAYS = 46`.

| Time | Record |
|---|---|
| 1 Jan 12:00 | purchase 0 of 100,000 in parts, part 0 of 60,000 |
| 1 Jan 13:00 | part 1 of purchase 0, 40,000, the last |
| 1 Jan 12:00 | purchase 1 of 50,000 |
| 5 Jan 12:00 | claim 0: purchase 0 part 0, 60,000, not as agreed, posted 1 Jan, statement 0 |
| 5 Jan 12:00 | claim 1: purchase 0 part 1, 40,000, not as agreed, posted 1 Jan, statement 0 |
| 5 Feb 12:00 | verdict 0: denied 60,000 |
| 5 Feb 12:00 | verdict 1: denied 40,000 |
| 10 Feb 12:00 | claim 2: purchase 0 part 0, 60,000, unauthorized, posted 1 Jan, statement 0 |
| 15 Feb 12:00 | verdict 2: upheld 60,000 |

| Statement | `purchases` | `payments` | `late_fee` | *interest* | `new_balance` | `minimum_due` | `flags` |
|---|---|---|---|---|---|---|---|
| S0 (closes 1 Jan) | 150,000 | 0 | 0 | 0 | 150,000 | 2,500 | 0 |
| S1 (closes 1 Feb) | 0 | 0 | 2,500 | 3,140 | 155,640 | 7,196 | 7 |

| Dispute | `state` | `disputed` | `credited` | `fee_credited` | `interest_credited` | `opened_on` | `resolve_on` | `credited_on` | `closed_cycle` | `marks` | `turn` | `beside` |
|---|---|---|---|---|---|---|---|---|---|---|---|---|
| 0 | 4 `DENIED` | 60,000 | 0 | 0 | 0 | 5 Jan | 1 Apr | — | 2 | 1 | 1 | 0 |
| 1 | 4 `DENIED` | 40,000 | 0 | 0 | 0 | 5 Jan | 1 Apr | — | 2 | 1 | 1 | 0 |
| 2 | 2 `CREDITED` | 60,000 | 60,000 | 0 | 0 | 10 Feb | 1 May | 15 Feb | 2 | 0 | 2 | 0 |

LEDGER at the end: `posted_balance` 95,640, `past_due` 0, `cycle_late_fee` 0, `grace` 1, `interest_sum` 778,960.

S0 asked for `150,000 − 60,000 − 40,000 = 50,000`. The parts are different money: claim 2 takes over from claim 0 alone, and S0 still leaves 40,000 out for claim 1. It asks for 50,000 as before. The balance is `155,640 − 60,000 = 95,640`. The 40,000 of claim 1 has until the due day of S2 to be paid without interest, so the running sum is `55,640 × 14 = 778,960`.

## E67: three claims on the same money

Run: rate 7,300, `DAYS = 46`.

| Time | Record |
|---|---|
| 1 Jan 12:00 | purchase 0 of 100,000 |
| 1 Jan 12:00 | purchase 1 of 50,000 |
| 5 Jan 12:00 | claim 0: purchase 0, 100,000, not as agreed, posted 1 Jan, statement 0 |
| 8 Jan 12:00 | verdict 0: withdrawn 100,000 |
| 12 Jan 12:00 | claim 1: purchase 0, 100,000, not as agreed, posted 1 Jan, statement 0 |
| 5 Feb 12:00 | verdict 1: denied 100,000 |
| 10 Feb 12:00 | claim 2: purchase 0, 100,000, unauthorized, posted 1 Jan, statement 0 |
| 15 Feb 12:00 | verdict 2: upheld 100,000 |

| Statement | `purchases` | `payments` | `late_fee` | *interest* | `new_balance` | `minimum_due` | `flags` |
|---|---|---|---|---|---|---|---|
| S0 (closes 1 Jan) | 150,000 | 0 | 0 | 0 | 150,000 | 2,500 | 0 |
| S1 (closes 1 Feb) | 0 | 0 | 2,500 | 3,140 | 155,640 | 7,196 | 7 |

| Dispute | `state` | `disputed` | `credited` | `fee_credited` | `interest_credited` | `opened_on` | `resolve_on` | `credited_on` | `closed_cycle` | `marks` | `turn` | `beside` |
|---|---|---|---|---|---|---|---|---|---|---|---|---|
| 0 | 6 `WITHDRAWN` | 100,000 | 0 | 0 | 0 | 5 Jan | 1 Apr | 8 Jan | 1 | 1 | 1 | 0 |
| 1 | 4 `DENIED` | 100,000 | 0 | 0 | 0 | 12 Jan | 1 Apr | — | 2 | 1 | 2 | 0 |
| 2 | 2 `CREDITED` | 100,000 | 100,000 | 0 | 0 | 10 Feb | 1 May | 15 Feb | 2 | 0 | 3 | 0 |

LEDGER at the end: `posted_balance` 55,640, `past_due` 0, `cycle_late_fee` 0, `grace` 1, `interest_sum` 778,960.

Claims 0 and 1 both count for S0, and claim 2 does not. Claim 1 takes over from claim 0, and claim 2 from both. S0 leaves the 100,000 out once, before the credit for claim 1 and after it for claim 2. On the due day the 100,000 was set aside for claim 1. The end is that of E62.

## E68: four claims, two of them both taken up and made again

Run: rate 0, `DAYS = 46`.

| Time | Record |
|---|---|
| 1 Jan 12:00 | purchase 0 of 100,000 |
| 1 Jan 12:00 | purchase 1 of 1,500 |
| 5 Jan 12:00 | claim 0: purchase 0, 100,000, not as agreed, posted 1 Jan, statement 0 |
| 6 Jan 12:00 | verdict 0: withdrawn 100,000 |
| 8 Jan 12:00 | claim 1: purchase 0, 100,000, not as agreed, posted 1 Jan, statement 0 |
| 9 Jan 12:00 | verdict 1: withdrawn 100,000 |
| 11 Jan 12:00 | claim 2: purchase 0, 100,000, not as agreed, posted 1 Jan, statement 0 |
| 5 Feb 12:00 | verdict 2: denied 100,000 |
| 10 Feb 12:00 | claim 3: purchase 0, 30,000, unauthorized, posted 1 Jan, statement 0 |
| 10 Feb 12:00 | claim 4: purchase 1, 1,500, not as agreed, posted 1 Jan, statement 0 |
| 15 Feb 12:00 | verdict 3: upheld 30,000 |
| 15 Feb 12:00 | verdict 4: upheld 1,500 |

| Statement | `purchases` | `payments` | `late_fee` | *interest* | `new_balance` | `minimum_due` | `flags` |
|---|---|---|---|---|---|---|---|
| S0 (closes 1 Jan) | 101,500 | 0 | 0 | 0 | 101,500 | 2,500 | 0 |
| S1 (closes 1 Feb) | 0 | 0 | 1,500 | 0 | 103,000 | 2,530 | 7 |

| Dispute | `state` | `disputed` | `credited` | `fee_credited` | `interest_credited` | `opened_on` | `resolve_on` | `credited_on` | `closed_cycle` | `marks` | `turn` | `beside` |
|---|---|---|---|---|---|---|---|---|---|---|---|---|
| 0 | 6 `WITHDRAWN` | 100,000 | 0 | 0 | 0 | 5 Jan | 1 Apr | 6 Jan | 1 | 1 | 1 | 0 |
| 1 | 6 `WITHDRAWN` | 100,000 | 0 | 0 | 0 | 8 Jan | 1 Apr | 9 Jan | 1 | 1 | 2 | 0 |
| 2 | 4 `DENIED` | 100,000 | 0 | 0 | 0 | 11 Jan | 1 Apr | — | 2 | 1 | 3 | 0 |
| 3 | 2 `CREDITED` | 30,000 | 30,000 | 0 | 0 | 10 Feb | 1 May | 15 Feb | 2 | 0 | 4 | 0 |
| 4 | 2 `CREDITED` | 1,500 | 1,500 | 1,500 | 0 | 10 Feb | 1 May | 15 Feb | 2 | 0 | 1 | 0 |

LEDGER at the end: `posted_balance` 70,000, `past_due` 0, `cycle_late_fee` 0, `grace` 0, `interest_sum` 0.

S0 asked for `101,500 − 100,000 = 1,500`, and the fee is 1,500. Each claim takes over from those before it, so together they stand for 100,000 at the most, 30,000 of it credited in the end: S0 still asks for `101,500 − 70,000 − 30,000 = 1,500`. The credit for claim 4 takes that off too, S0 asks for nothing, and the fee comes back. `101,500 + 1,500 − 30,000 − 1,500 − 1,500 = 70,000`.

## E69: two claims after one that was withdrawn

Run: rate 7,300, `DAYS = 50`.

| Time | Record |
|---|---|
| 1 Jan 12:00 | purchase 0 of 160,000 |
| 1 Jan 12:00 | purchase 1 of 50,000 |
| 5 Jan 12:00 | claim 0: purchase 0, 100,000, not as agreed, posted 1 Jan, statement 0 |
| 5 Feb 12:00 | verdict 0: withdrawn 100,000 |
| 10 Feb 12:00 | claim 1: purchase 0, 60,000, unauthorized, posted 1 Jan, statement 0 |
| 15 Feb 12:00 | verdict 1: upheld 60,000 |
| 16 Feb 12:00 | claim 2: purchase 0, 100,000, not as agreed, posted 1 Jan, statement 0 |
| 19 Feb 12:00 | verdict 2: upheld 100,000 |

| Statement | `purchases` | `payments` | `late_fee` | *interest* | `new_balance` | `minimum_due` | `flags` |
|---|---|---|---|---|---|---|---|
| S0 (closes 1 Jan) | 210,000 | 0 | 0 | 0 | 210,000 | 2,500 | 0 |
| S1 (closes 1 Feb) | 0 | 0 | 2,500 | 6,860 | 219,360 | 11,553 | 7 |

| Dispute | `state` | `disputed` | `credited` | `fee_credited` | `interest_credited` | `opened_on` | `resolve_on` | `credited_on` | `closed_cycle` | `marks` | `turn` | `beside` |
|---|---|---|---|---|---|---|---|---|---|---|---|---|
| 0 | 6 `WITHDRAWN` | 100,000 | 0 | 0 | 0 | 5 Jan | 1 Apr | 5 Feb | 2 | 1 | 1 | 0 |
| 1 | 2 `CREDITED` | 60,000 | 60,000 | 0 | 0 | 10 Feb | 1 May | 15 Feb | 2 | 0 | 2 | 0 |
| 2 | 2 `CREDITED` | 100,000 | 100,000 | 0 | 3,720 | 16 Feb | 1 May | 19 Feb | 2 | 0 | 3 | 0 |

LEDGER at the end: `posted_balance` 55,640, `past_due` 0, `cycle_late_fee` 0, `grace` 1, `interest_sum` 1,001,520.

S0 asked for `210,000 − 100,000 = 110,000`, and S1 charged `110,000 × 23 + 112,500 × 8 = 3,430,000` cent-days, 6,860 cents. The first credit, 60,000, was set aside all the time for claim 0, and nothing comes back with it. Of what claim 0 had set aside, `100,000 − 60,000 = 40,000` is left for claim 2. The other 60,000 of its 100,000 was charged: S1 keeps `3,430,000 − 60,000 × 31 = 1,570,000` cent-days, and `6,860 − 3,140 = 3,720` comes back. The balance is `219,360 − 160,000 − 3,720 = 55,640`, and the 18 days from 2 to 19 February hold `55,640 × 18 = 1,001,520`.

## E70: a fee kept six statements back makes a repeat

Run: rate 0, `DAYS = 206`.

| Time | Record |
|---|---|
| 1 Jan 12:00 | purchase 0 of 300,000 |
| 5 Feb 12:00 | payment of 303,000 |
| 15 Jun 12:00 | purchase 1 of 600,000 |
| 15 Jun 12:00 | purchase 2 of 100,000 |
| 5 Jul 12:00 | claim 0: purchase 2, 100,000, not as agreed, posted 15 Jun, statement 6 |

| Statement | `purchases` | `payments` | `late_fee` | *interest* | `new_balance` | `minimum_due` | `flags` |
|---|---|---|---|---|---|---|---|
| S0 (closes 1 Jan) | 300,000 | 0 | 0 | 0 | 300,000 | 3,000 | 0 |
| S1 (closes 1 Feb) | 0 | 0 | 3,000 | 0 | 303,000 | 6,030 | 3 |
| S2 (closes 1 Mar) | 0 | 303,000 | 0 | 0 | 0 | 0 | 0 |
| S3 (closes 1 Apr) | 0 | 0 | 0 | 0 | 0 | 0 | 0 |
| S4 (closes 1 May) | 0 | 0 | 0 | 0 | 0 | 0 | 0 |
| S5 (closes 1 Jun) | 0 | 0 | 0 | 0 | 0 | 0 | 0 |
| S6 (closes 1 Jul) | 700,000 | 0 | 0 | 0 | 700,000 | 7,000 | 0 |

| Dispute | `state` | `disputed` | `credited` | `fee_credited` | `interest_credited` | `opened_on` | `resolve_on` | `credited_on` | `closed_cycle` | `marks` | `turn` | `beside` |
|---|---|---|---|---|---|---|---|---|---|---|---|---|
| 0 | 1 `OPEN` | 100,000 | 0 | 0 | 0 | 5 Jul | 1 Oct | — | 0 | 1 | 1 | 0 |

LEDGER at the end: `posted_balance` 704,100, `past_due` 1, `cycle_late_fee` 4,100, `grace` 2, `interest_sum` 13,800,000.

S0 is missed, and the fee is 3,000. S6, cut on 2 July, asks for `700,000 − 100,000 = 600,000`, so for `600,000 / 100 = 6,000`, and is missed on 24 July. S0 is the sixth statement before it: the fee is the repeat amount, 4,100.

## E71: a fee kept seven statements back does not

Run: rate 0, `DAYS = 237`.

| Time | Record |
|---|---|
| 1 Jan 12:00 | purchase 0 of 300,000 |
| 5 Feb 12:00 | payment of 303,000 |
| 15 Jul 12:00 | purchase 1 of 600,000 |
| 15 Jul 12:00 | purchase 2 of 100,000 |
| 5 Aug 12:00 | claim 0: purchase 2, 100,000, not as agreed, posted 15 Jul, statement 7 |

| Statement | `purchases` | `payments` | `late_fee` | *interest* | `new_balance` | `minimum_due` | `flags` |
|---|---|---|---|---|---|---|---|
| S0 (closes 1 Jan) | 300,000 | 0 | 0 | 0 | 300,000 | 3,000 | 0 |
| S1 (closes 1 Feb) | 0 | 0 | 3,000 | 0 | 303,000 | 6,030 | 3 |
| S2 (closes 1 Mar) | 0 | 303,000 | 0 | 0 | 0 | 0 | 0 |
| S3 (closes 1 Apr) | 0 | 0 | 0 | 0 | 0 | 0 | 0 |
| S4 (closes 1 May) | 0 | 0 | 0 | 0 | 0 | 0 | 0 |
| S5 (closes 1 Jun) | 0 | 0 | 0 | 0 | 0 | 0 | 0 |
| S6 (closes 1 Jul) | 0 | 0 | 0 | 0 | 0 | 0 | 0 |
| S7 (closes 1 Aug) | 700,000 | 0 | 0 | 0 | 700,000 | 7,000 | 0 |

| Dispute | `state` | `disputed` | `credited` | `fee_credited` | `interest_credited` | `opened_on` | `resolve_on` | `credited_on` | `closed_cycle` | `marks` | `turn` | `beside` |
|---|---|---|---|---|---|---|---|---|---|---|---|---|
| 0 | 1 `OPEN` | 100,000 | 0 | 0 | 0 | 5 Aug | 1 Nov | — | 0 | 1 | 1 | 0 |

LEDGER at the end: `posted_balance` 703,000, `past_due` 1, `cycle_late_fee` 3,000, `grace` 2, `interest_sum` 13,800,000.

The same a month later. S0 is the seventh statement before S7, so the fee is the first amount, 3,000.

## E72: what comes off a sum when a statement was cut late

Run: rate 7,300, `DAYS = 57`. No TICK after 1 Feb 00:00 and before 3 Feb 00:00.

| Time | Record |
|---|---|
| 1 Jan 12:00 | purchase 0 of 100,000 |
| 1 Jan 12:00 | purchase 1 of 50,000 |
| 10 Jan 12:00 | payment of 50,000 |
| 31 Jan 12:00 | purchase 2 of 30,000 |
| 25 Feb 12:00 | claim 0: purchase 0, 100,000, not as agreed, posted 1 Jan, statement 0 |
| 26 Feb 12:00 | verdict 0: upheld 100,000 |

| Statement | `purchases` | `payments` | `late_fee` | *interest* | `new_balance` | `minimum_due` | `flags` |
|---|---|---|---|---|---|---|---|
| S0 (closes 1 Jan) | 150,000 | 0 | 0 | 0 | 150,000 | 2,500 | 0 |
| S1 (closes 1 Feb) | 30,000 | 50,000 | 0 | 6,320 | 136,320 | 7,683 | 2 |

| Dispute | `state` | `disputed` | `credited` | `fee_credited` | `interest_credited` | `opened_on` | `resolve_on` | `credited_on` | `closed_cycle` | `marks` | `turn` | `beside` |
|---|---|---|---|---|---|---|---|---|---|---|---|---|
| 0 | 2 `CREDITED` | 100,000 | 100,000 | 500 | 6,320 | 25 Feb | 1 May | 26 Feb | 2 | 0 | 1 | 0 |

LEDGER at the end: `posted_balance` 32,500, `past_due` 1, `cycle_late_fee` 3,000, `grace` 2, `interest_sum` 725,000.

After the TICK at 26 Feb 00:00, LEDGER: `posted_balance` 139,320, `grace` 3, `interest_sum` 3,274,680.

S1 closes on 1 February and is cut on 3 February, a day late, and is due on 24 February. It charged `100,000 × 31 + 30,000 × 2 = 3,160,000` cent-days, 6,320 cents, and is `136,320`. Cycle 2 was charged from its start: `136,320 × 23 + 139,320 = 3,274,680` for 2 to 25 February. Without the purchase S0 was paid in full, so S1 charges nothing and is 30,000, its fee is 2,500 and not 3,000, and cycle 2 was free to begin with. For 2 to 25 February `100,000 × 24 + 6,320 × 24 + 500` comes off. The unpaid 30,000 costs nothing on 2 February either, the day before the cut, so `30,000 × 1` comes off as well: `30,000 × 22 + 32,500 = 692,500` is left, and 26 February adds 32,500.

## E73: a payment after two credits

Run: rate 0, `DAYS = 28`.

| Time | Record |
|---|---|
| 1 Jan 12:00 | purchase 0 of 60,000 |
| 1 Jan 12:00 | purchase 1 of 1,500 |
| 1 Jan 12:00 | purchase 2 of 40,000 |
| 26 Jan 12:00 | claim 0: purchase 0, 60,000, not as agreed, posted 1 Jan, statement 0 |
| 26 Jan 12:00 | claim 1: purchase 2, 40,000, not as agreed, posted 1 Jan, statement 0 |
| 27 Jan 12:00 | verdict 0: upheld 60,000 |
| 27 Jan 12:00 | verdict 1: upheld 40,000 |
| 28 Jan 12:00 | payment of 1,500 |

| Statement | `purchases` | `payments` | `late_fee` | *interest* | `new_balance` | `minimum_due` | `flags` |
|---|---|---|---|---|---|---|---|
| S0 (closes 1 Jan) | 101,500 | 0 | 0 | 0 | 101,500 | 2,500 | 0 |

| Dispute | `state` | `disputed` | `credited` | `fee_credited` | `interest_credited` | `opened_on` | `resolve_on` | `credited_on` | `closed_cycle` | `marks` | `turn` | `beside` |
|---|---|---|---|---|---|---|---|---|---|---|---|---|
| 0 | 2 `CREDITED` | 60,000 | 60,000 | 1,500 | 0 | 26 Jan | 1 Apr | 27 Jan | 1 | 0 | 1 | 0 |
| 1 | 2 `CREDITED` | 40,000 | 40,000 | 1,000 | 0 | 26 Jan | 1 Apr | 27 Jan | 1 | 0 | 1 | 0 |

LEDGER at the end: `posted_balance` 0, `past_due` 1, `cycle_late_fee` 2,500, `grace` 0, `interest_sum` 0.

After the first credit S0 asks for 2,500 still, and after the second for 1,500: `2,500 − 1,500 = 1,000` comes back with claim 1. The payment meets the 1,500, and the rest of the fee comes back. It is written to the credited dispute with the lowest place, claim 0.

## E74: a claim on the due day

Run: rate 0, `DAYS = 24`.

| Time | Record |
|---|---|
| 1 Jan 12:00 | purchase 0 of 100,000 |
| 24 Jan 12:00 | claim 0: purchase 0, 100,000, not as agreed, posted 1 Jan, statement 0 |

| Statement | `purchases` | `payments` | `late_fee` | *interest* | `new_balance` | `minimum_due` | `flags` |
|---|---|---|---|---|---|---|---|
| S0 (closes 1 Jan) | 100,000 | 0 | 0 | 0 | 100,000 | 2,500 | 0 |

| Dispute | `state` | `disputed` | `credited` | `fee_credited` | `interest_credited` | `opened_on` | `resolve_on` | `credited_on` | `closed_cycle` | `marks` | `turn` | `beside` |
|---|---|---|---|---|---|---|---|---|---|---|---|---|
| 0 | 1 `OPEN` | 100,000 | 0 | 0 | 0 | 24 Jan | 1 Apr | — | 0 | 1 | 1 | 0 |

LEDGER at the end: `posted_balance` 100,000, `past_due` 0, `cycle_late_fee` 0, `grace` 0, `interest_sum` 0.

The claim counts for S0, which asks for nothing. The due test of the same day finds nothing missing.

## E75: the day of the claim costs nothing

Run: rate 7,300, `DAYS = 12`.

| Time | Record |
|---|---|
| 5 Jan 12:00 | purchase 0 of 100,000 |
| 5 Jan 12:00 | purchase 1 of 50,000 |
| 10 Jan 12:00 | claim 0: purchase 0, 100,000, not as agreed, posted 5 Jan, statement 1 |

| Statement | `purchases` | `payments` | `late_fee` | *interest* | `new_balance` | `minimum_due` | `flags` |
|---|---|---|---|---|---|---|---|
| S0 (closes 1 Jan) | 0 | 0 | 0 | 0 | 0 | 0 | 0 |

| Dispute | `state` | `disputed` | `credited` | `fee_credited` | `interest_credited` | `opened_on` | `resolve_on` | `credited_on` | `closed_cycle` | `marks` | `turn` | `beside` |
|---|---|---|---|---|---|---|---|---|---|---|---|---|
| 0 | 1 `OPEN` | 100,000 | 0 | 0 | 0 | 10 Jan | 1 Apr | — | 0 | 1 | 1 | 0 |

LEDGER at the end: `posted_balance` 150,000, `past_due` 0, `cycle_late_fee` 0, `grace` 0, `interest_sum` 900,000.

The purchases of the cycle stand in its sum from 5 to 9 January in full and from 10 January on without the 100,000: `150,000 × 5 + 50,000 × 3 = 900,000`.

## E76: a purchase posted on the day of the cut

Run: rate 0, `DAYS = 24`. No TICK after 1 Jan 12:00 and before 3 Jan 00:00. A further TICK at 2 Jan 12:00.

| Time | Record |
|---|---|
| 2 Jan 06:00 | purchase 0 of 100,000 |
| 5 Jan 12:00 | claim 0: purchase 0, 100,000, not as agreed, posted 2 Jan, statement 0 |

| Statement | `purchases` | `payments` | `late_fee` | *interest* | `new_balance` | `minimum_due` | `flags` |
|---|---|---|---|---|---|---|---|
| S0 (closes 1 Jan) | 100,000 | 0 | 0 | 0 | 100,000 | 2,500 | 0 |

| Dispute | `state` | `disputed` | `credited` | `fee_credited` | `interest_credited` | `opened_on` | `resolve_on` | `credited_on` | `closed_cycle` | `marks` | `turn` | `beside` |
|---|---|---|---|---|---|---|---|---|---|---|---|---|
| 0 | 1 `OPEN` | 100,000 | 0 | 0 | 0 | 5 Jan | 1 Apr | — | 0 | 1 | 1 | 0 |

LEDGER at the end: `posted_balance` 100,000, `past_due` 0, `cycle_late_fee` 0, `grace` 0, `interest_sum` 0.

The TICK of 2 January at 12:00 posts the purchase on 2 January and cuts S0 on the same day, with the purchase on it. The claim names that day and S0, and it is opened. S0 asks for nothing on 24 January.

## E77: a dispute that ended before the cut leaves no mark

Run: rate 0, `DAYS = 32`.

| Time | Record |
|---|---|
| 1 Jan 12:00 | purchase 0 of 100,000 |
| 5 Jan 12:00 | claim 0: purchase 0, 100,000, not as agreed, posted 1 Jan, statement 0 |
| 10 Jan 12:00 | verdict 0: denied 100,000 |

| Statement | `purchases` | `payments` | `late_fee` | *interest* | `new_balance` | `minimum_due` | `flags` |
|---|---|---|---|---|---|---|---|
| S0 (closes 1 Jan) | 100,000 | 0 | 0 | 0 | 100,000 | 2,500 | 0 |
| S1 (closes 1 Feb) | 0 | 0 | 0 | 0 | 100,000 | 2,500 | 0 |

| Dispute | `state` | `disputed` | `credited` | `fee_credited` | `interest_credited` | `opened_on` | `resolve_on` | `credited_on` | `closed_cycle` | `marks` | `turn` | `beside` |
|---|---|---|---|---|---|---|---|---|---|---|---|---|
| 0 | 4 `DENIED` | 100,000 | 0 | 0 | 0 | 5 Jan | 1 Apr | — | 1 | 1 | 1 | 0 |

LEDGER at the end: `posted_balance` 100,000, `past_due` 0, `cycle_late_fee` 0, `grace` 0, `interest_sum` 0.

The claim was open on S0 and is not when S1 is cut, so S1 has no `IN_DISPUTE`. It still counts for S0: no fee is charged on 24 January.

## E78: two claims open at once across the due day, then the whole

Run: rate 7,300, `DAYS = 50`.

| Time | Record |
|---|---|
| 1 Jan 12:00 | purchase 0 of 160,000 |
| 1 Jan 12:00 | purchase 1 of 50,000 |
| 5 Jan 12:00 | claim 0: purchase 0, 60,000, not as agreed, posted 1 Jan, statement 0 |
| 5 Jan 12:00 | claim 1: purchase 0, 60,000, unauthorized, posted 1 Jan, statement 0 |
| 5 Feb 12:00 | verdict 0: withdrawn 60,000 |
| 5 Feb 12:00 | verdict 1: denied 60,000 |
| 10 Feb 12:00 | claim 2: purchase 0, 160,000, not as agreed, posted 1 Jan, statement 0 |
| 19 Feb 12:00 | verdict 2: upheld 160,000 |

| Statement | `purchases` | `payments` | `late_fee` | *interest* | `new_balance` | `minimum_due` | `flags` |
|---|---|---|---|---|---|---|---|
| S0 (closes 1 Jan) | 210,000 | 0 | 0 | 0 | 210,000 | 2,500 | 0 |
| S1 (closes 1 Feb) | 0 | 0 | 2,500 | 5,620 | 218,120 | 10,301 | 7 |

| Dispute | `state` | `disputed` | `credited` | `fee_credited` | `interest_credited` | `opened_on` | `resolve_on` | `credited_on` | `closed_cycle` | `marks` | `turn` | `beside` |
|---|---|---|---|---|---|---|---|---|---|---|---|---|
| 0 | 6 `WITHDRAWN` | 60,000 | 0 | 0 | 0 | 5 Jan | 1 Apr | 5 Feb | 2 | 1 | 1 | 0 |
| 1 | 4 `DENIED` | 60,000 | 0 | 0 | 0 | 5 Jan | 1 Apr | — | 2 | 1 | 2 | 1 |
| 2 | 2 `CREDITED` | 160,000 | 160,000 | 0 | 2,480 | 10 Feb | 1 May | 19 Feb | 2 | 0 | 3 | 0 |

LEDGER at the end: `posted_balance` 55,640, `past_due` 0, `cycle_late_fee` 0, `grace` 1, `interest_sum` 1,001,520.

S0 asked for `210,000 − 60,000 − 60,000 = 90,000`, and S1 charged `90,000 × 23 + 92,500 × 8 = 2,810,000` cent-days, 5,620 cents. Both claims stood at one time, so `60,000 + 60,000 = 120,000` was set aside. Of the 160,000 that is credited 40,000 was charged, on 31 days: `2,810,000 − 40,000 × 31 = 1,570,000`, and `5,620 − 3,140 = 2,480` comes back. The balance is `218,120 − 160,000 − 2,480 = 55,640`, and the 18 days from 2 to 19 February hold `55,640 × 18 = 1,001,520`. The balance and the days from 2 February on are those of a year without the purchase.

## E79: a claim, then two at once

Run: rate 7,300, `DAYS = 50`.

| Time | Record |
|---|---|
| 1 Jan 12:00 | purchase 0 of 160,000 |
| 1 Jan 12:00 | purchase 1 of 50,000 |
| 5 Jan 12:00 | claim 0: purchase 0, 100,000, not as agreed, posted 1 Jan, statement 0 |
| 5 Feb 12:00 | verdict 0: withdrawn 100,000 |
| 10 Feb 12:00 | claim 1: purchase 0, 60,000, unauthorized, posted 1 Jan, statement 0 |
| 10 Feb 12:00 | claim 2: purchase 0, 100,000, not as agreed, posted 1 Jan, statement 0 |
| 15 Feb 12:00 | verdict 1: denied 60,000 |
| 19 Feb 12:00 | verdict 2: upheld 100,000 |

| Statement | `purchases` | `payments` | `late_fee` | *interest* | `new_balance` | `minimum_due` | `flags` |
|---|---|---|---|---|---|---|---|
| S0 (closes 1 Jan) | 210,000 | 0 | 0 | 0 | 210,000 | 2,500 | 0 |
| S1 (closes 1 Feb) | 0 | 0 | 2,500 | 6,860 | 219,360 | 11,553 | 7 |

| Dispute | `state` | `disputed` | `credited` | `fee_credited` | `interest_credited` | `opened_on` | `resolve_on` | `credited_on` | `closed_cycle` | `marks` | `turn` | `beside` |
|---|---|---|---|---|---|---|---|---|---|---|---|---|
| 0 | 6 `WITHDRAWN` | 100,000 | 0 | 0 | 0 | 5 Jan | 1 Apr | 5 Feb | 2 | 1 | 1 | 0 |
| 1 | 4 `DENIED` | 60,000 | 0 | 0 | 0 | 10 Feb | 1 May | — | 2 | 0 | 2 | 0 |
| 2 | 2 `CREDITED` | 100,000 | 100,000 | 0 | 0 | 10 Feb | 1 May | 19 Feb | 2 | 0 | 3 | 2 |

LEDGER at the end: `posted_balance` 119,360, `past_due` 0, `cycle_late_fee` 0, `grace` 1, `interest_sum` 2,148,480.

S0 asked for `210,000 − 100,000 = 110,000`, and S1 charged `110,000 × 23 + 112,500 × 8 = 3,430,000` cent-days, 6,860 cents. Claim 1 kept nothing out of any balance and was denied. All of the 100,000 that is credited for claim 2 was set aside for claim 0, so nothing comes back with it. The balance is `219,360 − 100,000 = 119,360`, and the 18 days from 2 to 19 February hold `119,360 × 18 = 2,148,480`.

## E80: one claim inside the time of another, then the whole

Run: rate 7,300, `DAYS = 46`.

| Time | Record |
|---|---|
| 1 Jan 12:00 | purchase 0 of 160,000 |
| 1 Jan 12:00 | purchase 1 of 50,000 |
| 5 Jan 12:00 | claim 0: purchase 0, 100,000, not as agreed, posted 1 Jan, statement 0 |
| 8 Jan 12:00 | claim 1: purchase 0, 60,000, unauthorized, posted 1 Jan, statement 0 |
| 20 Jan 12:00 | verdict 1: denied 60,000 |
| 5 Feb 12:00 | verdict 0: withdrawn 100,000 |
| 10 Feb 12:00 | claim 2: purchase 0, 160,000, not as agreed, posted 1 Jan, statement 0 |
| 15 Feb 12:00 | verdict 2: upheld 160,000 |

| Statement | `purchases` | `payments` | `late_fee` | *interest* | `new_balance` | `minimum_due` | `flags` |
|---|---|---|---|---|---|---|---|
| S0 (closes 1 Jan) | 210,000 | 0 | 0 | 0 | 210,000 | 2,500 | 0 |
| S1 (closes 1 Feb) | 0 | 0 | 2,500 | 3,140 | 215,640 | 7,796 | 7 |

| Dispute | `state` | `disputed` | `credited` | `fee_credited` | `interest_credited` | `opened_on` | `resolve_on` | `credited_on` | `closed_cycle` | `marks` | `turn` | `beside` |
|---|---|---|---|---|---|---|---|---|---|---|---|---|
| 0 | 6 `WITHDRAWN` | 100,000 | 0 | 0 | 0 | 5 Jan | 1 Apr | 5 Feb | 2 | 1 | 1 | 0 |
| 1 | 4 `DENIED` | 60,000 | 0 | 0 | 0 | 8 Jan | 1 Apr | — | 1 | 1 | 2 | 1 |
| 2 | 2 `CREDITED` | 160,000 | 160,000 | 0 | 0 | 10 Feb | 1 May | 15 Feb | 2 | 0 | 3 | 0 |

LEDGER at the end: `posted_balance` 55,640, `past_due` 0, `cycle_late_fee` 0, `grace` 1, `interest_sum` 778,960.

S0 asked for `210,000 − 100,000 − 60,000 = 50,000`, also after the denial, and S1 charged `50,000 × 23 + 52,500 × 8 = 1,570,000` cent-days, 3,140 cents. The two claims had set all of the 160,000 aside, so nothing but the 160,000 comes back: `215,640 − 160,000 = 55,640`, and `55,640 × 14 = 778,960` for 2 to 15 February.

## E81: two claims that overlap in part, then the whole

Run: rate 7,300, `DAYS = 46`.

| Time | Record |
|---|---|
| 1 Jan 12:00 | purchase 0 of 160,000 |
| 1 Jan 12:00 | purchase 1 of 50,000 |
| 5 Jan 12:00 | claim 0: purchase 0, 60,000, not as agreed, posted 1 Jan, statement 0 |
| 10 Jan 12:00 | claim 1: purchase 0, 60,000, unauthorized, posted 1 Jan, statement 0 |
| 28 Jan 12:00 | verdict 0: withdrawn 60,000 |
| 5 Feb 12:00 | verdict 1: denied 60,000 |
| 10 Feb 12:00 | claim 2: purchase 0, 160,000, not as agreed, posted 1 Jan, statement 0 |
| 15 Feb 12:00 | verdict 2: upheld 160,000 |

| Statement | `purchases` | `payments` | `late_fee` | *interest* | `new_balance` | `minimum_due` | `flags` |
|---|---|---|---|---|---|---|---|
| S0 (closes 1 Jan) | 210,000 | 0 | 0 | 0 | 210,000 | 2,500 | 0 |
| S1 (closes 1 Feb) | 0 | 0 | 2,500 | 6,220 | 218,720 | 10,907 | 7 |

| Dispute | `state` | `disputed` | `credited` | `fee_credited` | `interest_credited` | `opened_on` | `resolve_on` | `credited_on` | `closed_cycle` | `marks` | `turn` | `beside` |
|---|---|---|---|---|---|---|---|---|---|---|---|---|
| 0 | 6 `WITHDRAWN` | 60,000 | 0 | 0 | 0 | 5 Jan | 1 Apr | 28 Jan | 1 | 1 | 1 | 0 |
| 1 | 4 `DENIED` | 60,000 | 0 | 0 | 0 | 10 Jan | 1 Apr | — | 2 | 1 | 2 | 1 |
| 2 | 2 `CREDITED` | 160,000 | 160,000 | 0 | 3,080 | 10 Feb | 1 May | 15 Feb | 2 | 0 | 3 | 0 |

LEDGER at the end: `posted_balance` 55,640, `past_due` 0, `cycle_late_fee` 0, `grace` 1, `interest_sum` 778,960.

S0 asked for `210,000 − 60,000 − 60,000 = 90,000`. Claim 0 kept its 60,000 out up to 27 January, claim 1 to the end: S1 charged `90,000 × 23 + 92,500 × 3 + 152,500 × 5 = 3,110,000` cent-days, 6,220 cents. The credit takes off 40,000 on the 26 days up to 27 January and 100,000 on the 5 days after: `3,110,000 − 40,000 × 26 − 100,000 × 5 = 1,570,000`, and `6,220 − 3,140 = 3,080` comes back. `218,720 − 160,000 − 3,080 = 55,640`, and `55,640 × 14 = 778,960`.

## E82: a claim open across two due days, another beside it

Run: rate 7,300, `DAYS = 65`.

| Time | Record |
|---|---|
| 1 Jan 12:00 | purchase 0 of 160,000 |
| 1 Jan 12:00 | purchase 1 of 50,000 |
| 5 Jan 12:00 | claim 0: purchase 0, 100,000, unauthorized, posted 1 Jan, statement 0 |
| 26 Jan 12:00 | claim 1: purchase 0, 60,000, not as agreed, posted 1 Jan, statement 0 |
| 20 Feb 12:00 | verdict 1: denied 60,000 |
| 28 Feb 12:00 | verdict 0: withdrawn 100,000 |
| 2 Mar 12:00 | claim 2: purchase 0, 160,000, unauthorized, posted 1 Jan, statement 0 |
| 5 Mar 12:00 | verdict 2: upheld 160,000 |

| Statement | `purchases` | `payments` | `late_fee` | *interest* | `new_balance` | `minimum_due` | `flags` |
|---|---|---|---|---|---|---|---|
| S0 (closes 1 Jan) | 210,000 | 0 | 0 | 0 | 210,000 | 2,500 | 0 |
| S1 (closes 1 Feb) | 0 | 0 | 2,500 | 6,860 | 219,360 | 11,553 | 7 |
| S2 (closes 1 Mar) | 0 | 0 | 3,631 | 7,566 | 230,557 | 13,502 | 3 |

| Dispute | `state` | `disputed` | `credited` | `fee_credited` | `interest_credited` | `opened_on` | `resolve_on` | `credited_on` | `closed_cycle` | `marks` | `turn` | `beside` |
|---|---|---|---|---|---|---|---|---|---|---|---|---|
| 0 | 6 `WITHDRAWN` | 100,000 | 0 | 0 | 0 | 5 Jan | 1 Apr | 28 Feb | 2 | 1 | 1 | 0 |
| 1 | 4 `DENIED` | 60,000 | 0 | 0 | 0 | 26 Jan | 1 Apr | — | 2 | 0 | 2 | 1 |
| 2 | 2 `CREDITED` | 160,000 | 160,000 | 0 | 8,016 | 2 Mar | 31 May | 5 Mar | 3 | 0 | 3 | 0 |

LEDGER at the end: `posted_balance` 62,541, `past_due` 0, `cycle_late_fee` 0, `grace` 1, `interest_sum` 250,164.

S0 asked for 110,000 and S1 charged `110,000 × 23 + 112,500 × 8 = 3,430,000` cent-days, 6,860 cents. On 24 February claims 0 and 1 both count for S1. Claim 1 was opened after the due day of S0, so the fee of 2,500 is withheld as well, and of the interest `3,430,000 − 60,000 × 31 − 2,500 × 8 = 1,550,000` cent-days are left, 3,100 cents. S1 asks for `50,000 + 3,100 = 53,100`, so for `531 + 3,100 = 3,631`, and that is the fee. S2 charged `119,360 × 23 + 122,991 × 3 + 222,991 × 3 = 3,783,226` cent-days, 7,566 cents, and is 230,557. The credit meets the 100,000 of claim 0 up to 27 February and nothing after it. S1 keeps `3,430,000 − 60,000 × 31 = 1,570,000`, and 3,720 comes back. S2 keeps `3,783,226 − 60,000 × 26 − 160,000 × 3 − 3,720 × 29 = 1,635,346`, and `7,566 − 1,635,346 / 500 = 4,296` comes back. No fee changes. `230,557 − 160,000 − 3,720 − 4,296 = 62,541`, and `62,541 × 4 = 250,164` for 2 to 5 March.

## E83: a claim that lapses while another is open

Run: rate 0, `DAYS = 101`.

| Time | Record |
|---|---|
| 1 Jan 12:00 | purchase 0 of 160,000 |
| 1 Jan 12:00 | purchase 1 of 50,000 |
| 5 Jan 12:00 | claim 0: purchase 0, 60,000, not as agreed, posted 1 Jan, statement 0 |
| 10 Feb 12:00 | claim 1: purchase 0, 100,000, unauthorized, posted 1 Jan, statement 0 |
| 10 Apr 12:00 | verdict 1: denied 100,000 |

| Statement | `purchases` | `payments` | `late_fee` | *interest* | `new_balance` | `minimum_due` | `flags` |
|---|---|---|---|---|---|---|---|
| S0 (closes 1 Jan) | 210,000 | 0 | 0 | 0 | 210,000 | 2,500 | 0 |
| S1 (closes 1 Feb) | 0 | 0 | 2,500 | 0 | 212,500 | 4,625 | 7 |
| S2 (closes 1 Mar) | 0 | 0 | 2,500 | 0 | 215,000 | 4,650 | 7 |
| S3 (closes 1 Apr) | 0 | 0 | 3,025 | 0 | 158,025 | 4,605 | 7 |

| Dispute | `state` | `disputed` | `credited` | `fee_credited` | `interest_credited` | `opened_on` | `resolve_on` | `credited_on` | `closed_cycle` | `marks` | `turn` | `beside` |
|---|---|---|---|---|---|---|---|---|---|---|---|---|
| 0 | 5 `LAPSED` | 60,000 | 60,000 | 0 | 0 | 5 Jan | 1 Apr | 1 Apr | 3 | 1 | 1 | 0 |
| 1 | 4 `DENIED` | 100,000 | 0 | 0 | 0 | 10 Feb | 1 May | — | 4 | 0 | 2 | 1 |

LEDGER at the end: `posted_balance` 158,025, `past_due` 0, `cycle_late_fee` 0, `grace` 1, `interest_sum` 1,422,225.

S0 asked for `210,000 − 60,000 = 150,000`: a fee of 2,500. S1 asks for `212,500 − 160,000 − 2,500 = 50,000`, the fee for S0 being withheld for claim 1: again 2,500. S2 asks for `215,000 − 160,000 − 2,500 = 52,500`, so for `525 + 2,500 = 3,025`. Claim 0 lapses on 1 April, and its 60,000 is credited while claim 1 is still open. S1 and S2 leave out 60,000 as credited and 100,000 as disputed, as much as before, so no fee comes back. S3 is `218,025 − 60,000 = 158,025`. The denial of claim 1 on 10 April changes no amount.

## E84: a claim withdrawn while another is open, and made again

Run: rate 7,300, `DAYS = 47`.

| Time | Record |
|---|---|
| 1 Jan 12:00 | purchase 0 of 160,000 |
| 1 Jan 12:00 | purchase 1 of 50,000 |
| 5 Jan 12:00 | claim 0: purchase 0, 60,000, not as agreed, posted 1 Jan, statement 0 |
| 5 Jan 12:00 | claim 1: purchase 0, 100,000, unauthorized, posted 1 Jan, statement 0 |
| 5 Feb 12:00 | verdict 0: withdrawn 60,000 |
| 8 Feb 12:00 | claim 2: purchase 0, 60,000, not as agreed, posted 1 Jan, statement 0 |
| 12 Feb 12:00 | verdict 1: upheld 100,000 |
| 16 Feb 12:00 | verdict 2: upheld 60,000 |

| Statement | `purchases` | `payments` | `late_fee` | *interest* | `new_balance` | `minimum_due` | `flags` |
|---|---|---|---|---|---|---|---|
| S0 (closes 1 Jan) | 210,000 | 0 | 0 | 0 | 210,000 | 2,500 | 0 |
| S1 (closes 1 Feb) | 0 | 0 | 2,500 | 3,140 | 215,640 | 7,796 | 7 |

| Dispute | `state` | `disputed` | `credited` | `fee_credited` | `interest_credited` | `opened_on` | `resolve_on` | `credited_on` | `closed_cycle` | `marks` | `turn` | `beside` |
|---|---|---|---|---|---|---|---|---|---|---|---|---|
| 0 | 6 `WITHDRAWN` | 60,000 | 0 | 0 | 0 | 5 Jan | 1 Apr | 5 Feb | 2 | 1 | 1 | 0 |
| 1 | 2 `CREDITED` | 100,000 | 100,000 | 0 | 0 | 5 Jan | 1 Apr | 12 Feb | 2 | 1 | 2 | 1 |
| 2 | 2 `CREDITED` | 60,000 | 60,000 | 0 | 0 | 8 Feb | 1 May | 16 Feb | 2 | 0 | 3 | 2 |

LEDGER at the end: `posted_balance` 55,640, `past_due` 0, `cycle_late_fee` 0, `grace` 1, `interest_sum` 834,600.

After the TICK at 16 Feb 00:00, LEDGER: `posted_balance` 115,640, `grace` 1, `interest_sum` 1,438,960.

S0 asked for 50,000, and S1 charged `50,000 × 23 + 52,500 × 8 = 1,570,000` cent-days, 3,140 cents. Claim 2 takes over from claim 0 and not from claim 1, which was open when claim 2 was made. The credit for claim 1 was set aside all the time. From 5 February on 60,000 cost interest: `55,640 × 3 + 115,640 × 11 = 1,438,960` by the end of 15 February. The credit for claim 2 takes them off again, and `55,640 × 15 = 834,600` is left. S0 leaves out 100,000 and 60,000 at every time.

## E85: two claims at once, and two at once again

Run: rate 7,300, `DAYS = 50`.

| Time | Record |
|---|---|
| 1 Jan 12:00 | purchase 0 of 160,000 |
| 1 Jan 12:00 | purchase 1 of 50,000 |
| 5 Jan 12:00 | claim 0: purchase 0, 60,000, not as agreed, posted 1 Jan, statement 0 |
| 5 Jan 12:00 | claim 1: purchase 0, 60,000, unauthorized, posted 1 Jan, statement 0 |
| 5 Feb 12:00 | verdict 0: withdrawn 60,000 |
| 5 Feb 12:00 | verdict 1: withdrawn 60,000 |
| 10 Feb 12:00 | claim 2: purchase 0, 100,000, unauthorized, posted 1 Jan, statement 0 |
| 10 Feb 12:00 | claim 3: purchase 0, 60,000, not as agreed, posted 1 Jan, statement 0 |
| 15 Feb 12:00 | verdict 2: denied 100,000 |
| 19 Feb 12:00 | verdict 3: upheld 60,000 |

| Statement | `purchases` | `payments` | `late_fee` | *interest* | `new_balance` | `minimum_due` | `flags` |
|---|---|---|---|---|---|---|---|
| S0 (closes 1 Jan) | 210,000 | 0 | 0 | 0 | 210,000 | 2,500 | 0 |
| S1 (closes 1 Feb) | 0 | 0 | 2,500 | 5,620 | 218,120 | 10,301 | 7 |

| Dispute | `state` | `disputed` | `credited` | `fee_credited` | `interest_credited` | `opened_on` | `resolve_on` | `credited_on` | `closed_cycle` | `marks` | `turn` | `beside` |
|---|---|---|---|---|---|---|---|---|---|---|---|---|
| 0 | 6 `WITHDRAWN` | 60,000 | 0 | 0 | 0 | 5 Jan | 1 Apr | 5 Feb | 2 | 1 | 1 | 0 |
| 1 | 6 `WITHDRAWN` | 60,000 | 0 | 0 | 0 | 5 Jan | 1 Apr | 5 Feb | 2 | 1 | 2 | 1 |
| 2 | 4 `DENIED` | 100,000 | 0 | 0 | 0 | 10 Feb | 1 May | — | 2 | 0 | 3 | 0 |
| 3 | 2 `CREDITED` | 60,000 | 60,000 | 0 | 0 | 10 Feb | 1 May | 19 Feb | 2 | 0 | 4 | 3 |

LEDGER at the end: `posted_balance` 158,120, `past_due` 0, `cycle_late_fee` 0, `grace` 1, `interest_sum` 2,666,160.

S0 asked for `210,000 − 60,000 − 60,000 = 90,000`, and S1 charged `90,000 × 23 + 92,500 × 8 = 2,810,000` cent-days, 5,620 cents. The 60,000 that is credited in the end is part of the `60,000 + 60,000 = 120,000` that the first two claims had set aside, so nothing comes back with it. On 2 to 4 February all of that stays out of the balance, credited or not, and from 5 February on 60,000: `98,120 × 3 + 158,120 × 15 = 2,666,160`. The balance is `218,120 − 60,000 = 158,120`.

## E86: a credit in part while another claim is open

Run: rate 7,300, `DAYS = 46`.

| Time | Record |
|---|---|
| 1 Jan 12:00 | purchase 0 of 160,000 |
| 1 Jan 12:00 | purchase 1 of 50,000 |
| 5 Jan 12:00 | claim 0: purchase 0, 100,000, not as agreed, posted 1 Jan, statement 0 |
| 5 Jan 12:00 | claim 1: purchase 0, 60,000, unauthorized, posted 1 Jan, statement 0 |
| 28 Jan 12:00 | verdict 0: upheld 40,000 |
| 5 Feb 12:00 | verdict 1: withdrawn 60,000 |
| 10 Feb 12:00 | claim 2: purchase 0, 120,000, unauthorized, posted 1 Jan, statement 0 |
| 15 Feb 12:00 | verdict 2: upheld 120,000 |

| Statement | `purchases` | `payments` | `late_fee` | *interest* | `new_balance` | `minimum_due` | `flags` |
|---|---|---|---|---|---|---|---|
| S0 (closes 1 Jan) | 210,000 | 0 | 0 | 0 | 210,000 | 2,500 | 0 |
| S1 (closes 1 Feb) | 0 | 0 | 2,500 | 3,140 | 175,640 | 7,396 | 7 |

| Dispute | `state` | `disputed` | `credited` | `fee_credited` | `interest_credited` | `opened_on` | `resolve_on` | `credited_on` | `closed_cycle` | `marks` | `turn` | `beside` |
|---|---|---|---|---|---|---|---|---|---|---|---|---|
| 0 | 3 `CREDITED_PART` | 100,000 | 40,000 | 0 | 0 | 5 Jan | 1 Apr | 28 Jan | 1 | 1 | 1 | 0 |
| 1 | 6 `WITHDRAWN` | 60,000 | 0 | 0 | 0 | 5 Jan | 1 Apr | 5 Feb | 2 | 1 | 2 | 1 |
| 2 | 2 `CREDITED` | 120,000 | 120,000 | 0 | 0 | 10 Feb | 1 May | 15 Feb | 2 | 0 | 3 | 0 |

LEDGER at the end: `posted_balance` 55,640, `past_due` 0, `cycle_late_fee` 0, `grace` 1, `interest_sum` 778,960.

After the TICK at 15 Feb 00:00, LEDGER: `posted_balance` 175,640, `grace` 1, `interest_sum` 1,323,320.

S0 asked for 50,000. The 40,000 that is credited on 28 January was set aside, and the other 60,000 of claim 0 stays aside until the due day of S1, so S1 charged `50,000 × 23 + 52,500 × 8 = 1,570,000` cent-days, 3,140 cents. By the end of 14 February the sum is `55,640 × 3 + 115,640 × 10 = 1,323,320`. Claim 2 is about the rest of claim 0 and the whole of claim 1. With its credit S0 leaves out `40,000 + 120,000`, as much as before. `175,640 − 120,000 = 55,640`, and `55,640 × 14 = 778,960`.

## E87: two claims at once, one denied and one upheld

Run: rate 7,300, `DAYS = 43`.

| Time | Record |
|---|---|
| 1 Jan 12:00 | purchase 0 of 160,000 |
| 1 Jan 12:00 | purchase 1 of 50,000 |
| 5 Jan 12:00 | claim 0: purchase 0, 100,000, not as agreed, posted 1 Jan, statement 0 |
| 5 Jan 12:00 | claim 1: purchase 0, 60,000, unauthorized, posted 1 Jan, statement 0 |
| 5 Feb 12:00 | verdict 0: denied 100,000 |
| 12 Feb 12:00 | verdict 1: upheld 60,000 |

| Statement | `purchases` | `payments` | `late_fee` | *interest* | `new_balance` | `minimum_due` | `flags` |
|---|---|---|---|---|---|---|---|
| S0 (closes 1 Jan) | 210,000 | 0 | 0 | 0 | 210,000 | 2,500 | 0 |
| S1 (closes 1 Feb) | 0 | 0 | 2,500 | 3,140 | 215,640 | 7,796 | 7 |

| Dispute | `state` | `disputed` | `credited` | `fee_credited` | `interest_credited` | `opened_on` | `resolve_on` | `credited_on` | `closed_cycle` | `marks` | `turn` | `beside` |
|---|---|---|---|---|---|---|---|---|---|---|---|---|
| 0 | 4 `DENIED` | 100,000 | 0 | 0 | 0 | 5 Jan | 1 Apr | — | 2 | 1 | 1 | 0 |
| 1 | 2 `CREDITED` | 60,000 | 60,000 | 0 | 0 | 5 Jan | 1 Apr | 12 Feb | 2 | 1 | 2 | 1 |

LEDGER at the end: `posted_balance` 155,640, `past_due` 0, `cycle_late_fee` 0, `grace` 1, `interest_sum` 612,040.

S0 asked for 50,000, and S1 charged 3,140 cents. The 60,000 was set aside from the first day, so its credit brings nothing else back: `215,640 − 60,000 = 155,640`. The 100,000 that was denied stays aside until the due day of S1, 24 February: `55,640 × 11 = 612,040` for 2 to 12 February.

## E88: two claims at once, then one for as much as either

Run: rate 0, `DAYS = 46`.

| Time | Record |
|---|---|
| 1 Jan 12:00 | purchase 0 of 120,000 |
| 1 Jan 12:00 | purchase 1 of 1,500 |
| 5 Jan 12:00 | claim 0: purchase 0, 60,000, unauthorized, posted 1 Jan, statement 0 |
| 5 Jan 12:00 | claim 1: purchase 0, 60,000, not as agreed, posted 1 Jan, statement 0 |
| 5 Feb 12:00 | verdict 0: withdrawn 60,000 |
| 5 Feb 12:00 | verdict 1: denied 60,000 |
| 10 Feb 12:00 | claim 2: purchase 0, 60,000, unauthorized, posted 1 Jan, statement 0 |
| 10 Feb 12:00 | claim 3: purchase 1, 1,500, not as agreed, posted 1 Jan, statement 0 |
| 15 Feb 12:00 | verdict 2: upheld 60,000 |
| 15 Feb 12:00 | verdict 3: upheld 1,500 |

| Statement | `purchases` | `payments` | `late_fee` | *interest* | `new_balance` | `minimum_due` | `flags` |
|---|---|---|---|---|---|---|---|
| S0 (closes 1 Jan) | 121,500 | 0 | 0 | 0 | 121,500 | 2,500 | 0 |
| S1 (closes 1 Feb) | 0 | 0 | 1,500 | 0 | 123,000 | 2,730 | 7 |

| Dispute | `state` | `disputed` | `credited` | `fee_credited` | `interest_credited` | `opened_on` | `resolve_on` | `credited_on` | `closed_cycle` | `marks` | `turn` | `beside` |
|---|---|---|---|---|---|---|---|---|---|---|---|---|
| 0 | 6 `WITHDRAWN` | 60,000 | 0 | 0 | 0 | 5 Jan | 1 Apr | 5 Feb | 2 | 1 | 1 | 0 |
| 1 | 4 `DENIED` | 60,000 | 0 | 0 | 0 | 5 Jan | 1 Apr | — | 2 | 1 | 2 | 1 |
| 2 | 2 `CREDITED` | 60,000 | 60,000 | 0 | 0 | 10 Feb | 1 May | 15 Feb | 2 | 0 | 3 | 0 |
| 3 | 2 `CREDITED` | 1,500 | 1,500 | 1,500 | 0 | 10 Feb | 1 May | 15 Feb | 2 | 0 | 1 | 0 |

LEDGER at the end: `posted_balance` 60,000, `past_due` 0, `cycle_late_fee` 0, `grace` 0, `interest_sum` 0.

S0 asked for `121,500 − 120,000 = 1,500`, and the fee is 1,500. Claim 2 takes over from both claims before it, but it is for one half of what they stood for together. S0 leaves out 120,000 as before, and 1,500 more with the credit for claim 3. It asks for nothing, and the fee comes back. `121,500 + 1,500 − 60,000 − 1,500 − 1,500 = 60,000`.

## E89: claimed again on the day of the denial

Run: rate 7,300, `DAYS = 41`. A further TICK at 5 Feb 12:00.

| Time | Record |
|---|---|
| 1 Jan 12:00 | purchase 0 of 100,000 |
| 1 Jan 12:00 | purchase 1 of 50,000 |
| 5 Jan 12:00 | claim 0: purchase 0, 100,000, not as agreed, posted 1 Jan, statement 0 |
| 5 Feb 06:00 | verdict 0: denied 100,000 |
| 5 Feb 15:00 | claim 1: purchase 0, 100,000, unauthorized, posted 1 Jan, statement 0 |
| 10 Feb 12:00 | verdict 1: upheld 100,000 |

| Statement | `purchases` | `payments` | `late_fee` | *interest* | `new_balance` | `minimum_due` | `flags` |
|---|---|---|---|---|---|---|---|
| S0 (closes 1 Jan) | 150,000 | 0 | 0 | 0 | 150,000 | 2,500 | 0 |
| S1 (closes 1 Feb) | 0 | 0 | 2,500 | 3,140 | 155,640 | 7,196 | 7 |

| Dispute | `state` | `disputed` | `credited` | `fee_credited` | `interest_credited` | `opened_on` | `resolve_on` | `credited_on` | `closed_cycle` | `marks` | `turn` | `beside` |
|---|---|---|---|---|---|---|---|---|---|---|---|---|
| 0 | 4 `DENIED` | 100,000 | 0 | 0 | 0 | 5 Jan | 1 Apr | — | 2 | 1 | 1 | 0 |
| 1 | 2 `CREDITED` | 100,000 | 100,000 | 0 | 0 | 5 Feb | 1 May | 10 Feb | 2 | 0 | 2 | 0 |

LEDGER at the end: `posted_balance` 55,640, `past_due` 0, `cycle_late_fee` 0, `grace` 1, `interest_sum` 500,760.

The TICK at 12:00 ends claim 0, and the next one opens claim 1 on the same day. Claim 1 takes over from claim 0 all the same: S0 leaves 100,000 out, once, and its fee stays. The end is that of E62, five days sooner: 55,640, and `55,640 × 9 = 500,760`.

## E90: a payment that nobody credited: the fee of the statement before

Run: rate 7,300, `DAYS = 34`.

| Time | Record |
|---|---|
| 1 Jan 12:00 | purchase 0 of 50,000 |
| 2 Feb 12:00 | claim 0: payment of 50,000 not credited, sent 20 Jan, statement 1 |
| 3 Feb 12:00 | verdict 0: upheld 50,000 |

| Statement | `purchases` | `payments` | `late_fee` | *interest* | `new_balance` | `minimum_due` | `flags` |
|---|---|---|---|---|---|---|---|
| S0 (closes 1 Jan) | 50,000 | 0 | 0 | 0 | 50,000 | 2,500 | 0 |
| S1 (closes 1 Feb) | 0 | 0 | 2,500 | 3,140 | 55,640 | 6,196 | 3 |

| Dispute | `state` | `disputed` | `credited` | `fee_credited` | `interest_credited` | `opened_on` | `resolve_on` | `credited_on` | `closed_cycle` | `marks` | `turn` | `beside` |
|---|---|---|---|---|---|---|---|---|---|---|---|---|
| 0 | 2 `CREDITED` | 50,000 | 50,000 | 2,500 | 3,140 | 2 Feb | 1 May | 3 Feb | 2 | 0 | 1 | 0 |

LEDGER at the end: `posted_balance` 0, `past_due` 0, `cycle_late_fee` 0, `grace` 0, `interest_sum` 0.

S0 was missed on 24 January, and the fee is 2,500. S1 charged `50,000 × 23 + 52,500 × 8 = 1,570,000` cent-days, 3,140 cents, and is 55,640. The payment would have stood on S1, but it was S0 that it would have met. The judging begins with S0: with the payment nothing was missing on its due day, so the fee comes back, grace was never lost, and S1 charges nothing. `55,640 − 50,000 − 2,500 − 3,140 = 0`, and the running cycle is free. Judged from S1 on, S0 would keep its fee, and the account would owe 2,500 and interest on it.

## E91: one claim, then two at once, then the whole

Run: rate 7,300, `DAYS = 46`.

| Time | Record |
|---|---|
| 1 Jan 12:00 | purchase 0 of 160,000 |
| 1 Jan 12:00 | purchase 1 of 50,000 |
| 5 Jan 12:00 | claim 0: purchase 0, 60,000, not as agreed, posted 1 Jan, statement 0 |
| 8 Jan 12:00 | verdict 0: withdrawn 60,000 |
| 10 Jan 12:00 | claim 1: purchase 0, 60,000, not as agreed, posted 1 Jan, statement 0 |
| 10 Jan 12:00 | claim 2: purchase 0, 60,000, unauthorized, posted 1 Jan, statement 0 |
| 5 Feb 12:00 | verdict 1: withdrawn 60,000 |
| 5 Feb 12:00 | verdict 2: denied 60,000 |
| 10 Feb 12:00 | claim 3: purchase 0, 160,000, not as agreed, posted 1 Jan, statement 0 |
| 15 Feb 12:00 | verdict 3: upheld 160,000 |

| Statement | `purchases` | `payments` | `late_fee` | *interest* | `new_balance` | `minimum_due` | `flags` |
|---|---|---|---|---|---|---|---|
| S0 (closes 1 Jan) | 210,000 | 0 | 0 | 0 | 210,000 | 2,500 | 0 |
| S1 (closes 1 Feb) | 0 | 0 | 2,500 | 5,620 | 218,120 | 10,301 | 7 |

| Dispute | `state` | `disputed` | `credited` | `fee_credited` | `interest_credited` | `opened_on` | `resolve_on` | `credited_on` | `closed_cycle` | `marks` | `turn` | `beside` |
|---|---|---|---|---|---|---|---|---|---|---|---|---|
| 0 | 6 `WITHDRAWN` | 60,000 | 0 | 0 | 0 | 5 Jan | 1 Apr | 8 Jan | 1 | 1 | 1 | 0 |
| 1 | 6 `WITHDRAWN` | 60,000 | 0 | 0 | 0 | 10 Jan | 1 Apr | 5 Feb | 2 | 1 | 2 | 0 |
| 2 | 4 `DENIED` | 60,000 | 0 | 0 | 0 | 10 Jan | 1 Apr | — | 2 | 1 | 3 | 2 |
| 3 | 2 `CREDITED` | 160,000 | 160,000 | 0 | 2,480 | 10 Feb | 1 May | 15 Feb | 2 | 0 | 4 | 0 |

LEDGER at the end: `posted_balance` 55,640, `past_due` 0, `cycle_late_fee` 0, `grace` 1, `interest_sum` 778,960.

Claims 1 and 2 both take over from claim 0 and are both taken over by claim 3. Neither takes over from the other, because they were open at one time. So S0 asked for `210,000 − 60,000 − 60,000 = 90,000`, and S1 charged `90,000 × 23 + 92,500 × 8 = 2,810,000` cent-days, 5,620 cents. The credit leaves `2,810,000 − 40,000 × 31 = 1,570,000` of them, and 2,480 comes back: `218,120 − 160,000 − 2,480 = 55,640`, and `55,640 × 14 = 778,960`.

## E92: a claim made on the day on which another is denied

Run: rate 7,300, `DAYS = 50`.

| Time | Record |
|---|---|
| 1 Jan 12:00 | purchase 0 of 160,000 |
| 1 Jan 12:00 | purchase 1 of 50,000 |
| 5 Jan 12:00 | claim 0: purchase 0, 60,000, not as agreed, posted 1 Jan, statement 0 |
| 8 Jan 12:00 | verdict 0: withdrawn 60,000 |
| 10 Jan 12:00 | claim 1: purchase 0, 80,000, unauthorized, posted 1 Jan, statement 0 |
| 23 Jan 12:00 | verdict 1: denied 80,000 |
| 23 Jan 12:00 | claim 2: purchase 0, 60,000, not as agreed, posted 1 Jan, statement 0 |
| 27 Jan 12:00 | verdict 2: withdrawn 60,000 |
| 28 Jan 12:00 | claim 3: purchase 0, 160,000, not as agreed, posted 1 Jan, statement 0 |
| 2 Feb 12:00 | verdict 3: upheld 160,000 |

| Statement | `purchases` | `payments` | `late_fee` | *interest* | `new_balance` | `minimum_due` | `flags` |
|---|---|---|---|---|---|---|---|
| S0 (closes 1 Jan) | 210,000 | 0 | 0 | 0 | 210,000 | 2,500 | 0 |
| S1 (closes 1 Feb) | 0 | 0 | 2,500 | 5,100 | 217,600 | 9,776 | 7 |

| Dispute | `state` | `disputed` | `credited` | `fee_credited` | `interest_credited` | `opened_on` | `resolve_on` | `credited_on` | `closed_cycle` | `marks` | `turn` | `beside` |
|---|---|---|---|---|---|---|---|---|---|---|---|---|
| 0 | 6 `WITHDRAWN` | 60,000 | 0 | 0 | 0 | 5 Jan | 1 Apr | 8 Jan | 1 | 1 | 1 | 0 |
| 1 | 4 `DENIED` | 80,000 | 0 | 0 | 0 | 10 Jan | 1 Apr | — | 1 | 1 | 2 | 0 |
| 2 | 6 `WITHDRAWN` | 60,000 | 0 | 0 | 0 | 23 Jan | 1 Apr | 27 Jan | 1 | 1 | 3 | 2 |
| 3 | 2 `CREDITED` | 160,000 | 160,000 | 0 | 1,960 | 28 Jan | 1 Apr | 2 Feb | 2 | 0 | 4 | 0 |

LEDGER at the end: `posted_balance` 55,640, `past_due` 0, `cycle_late_fee` 0, `grace` 1, `interest_sum` 1,001,520.

The step of 23 January takes in claim 2 before it ends claim 1, so the two stood together, for `80,000 + 60,000 = 140,000`: claim 2 has 2 as its `beside`, the `turn` of claim 1. S0 asked for `210,000 − 140,000 = 70,000`. Claim 2 kept its amount out up to 26 January, claim 1 to the end, and claim 3 came when grace was gone. S1 charged `70,000 × 23 + 72,500 × 2 + 132,500 × 6 = 2,550,000` cent-days, 5,100 cents. The credit takes off 20,000 on the 25 days up to 26 January and 80,000 on the 6 days after: `2,550,000 − 20,000 × 25 − 80,000 × 6 = 1,570,000`, and `5,100 − 3,140 = 1,960` comes back. `217,600 − 160,000 − 1,960 = 55,640`, and `55,640 × 18 = 1,001,520`. The balance and the days from 2 February on are those of a year without the purchase. If claim 2 took over from claim 1, `60,000 × 25 = 1,500,000` cent-days more would come off, 3,000 cents that are owed.

## E93: two claims on one day, the second with an earlier time

Run: rate 7,300, `DAYS = 50`. A further TICK at 10 Jan 12:00.

| Time | Record |
|---|---|
| 1 Jan 12:00 | purchase 0 of 160,000 |
| 1 Jan 12:00 | purchase 1 of 50,000 |
| 10 Jan 06:00 | claim 0: purchase 0, 60,000, not as agreed, posted 1 Jan, statement 0 |
| 10 Jan 09:00 | verdict 0: withdrawn 60,000 |
| 10 Jan 15:00 | claim 1: purchase 0, 100,000, not as agreed, posted 1 Jan, statement 0, stamped 10 Jan 05:00 |
| 20 Jan 12:00 | payment of 50,000 |
| 5 Feb 12:00 | verdict 1: upheld 100,000 |

| Statement | `purchases` | `payments` | `late_fee` | *interest* | `new_balance` | `minimum_due` | `flags` |
|---|---|---|---|---|---|---|---|
| S0 (closes 1 Jan) | 210,000 | 0 | 0 | 0 | 210,000 | 2,500 | 0 |
| S1 (closes 1 Feb) | 0 | 50,000 | 0 | 3,720 | 163,720 | 5,357 | 6 |

| Dispute | `state` | `disputed` | `credited` | `fee_credited` | `interest_credited` | `opened_on` | `resolve_on` | `credited_on` | `closed_cycle` | `marks` | `turn` | `beside` |
|---|---|---|---|---|---|---|---|---|---|---|---|---|
| 0 | 6 `WITHDRAWN` | 60,000 | 0 | 0 | 0 | 10 Jan | 1 Apr | 10 Jan | 1 | 1 | 1 | 0 |
| 1 | 2 `CREDITED` | 100,000 | 100,000 | 0 | 0 | 10 Jan | 1 Apr | 5 Feb | 2 | 1 | 2 | 0 |

LEDGER at the end: `posted_balance` 63,720, `past_due` 0, `cycle_late_fee` 0, `grace` 1, `interest_sum` 1,146,960.

The TICK at 12:00 takes in claim 0 and ends it, and the next one opens claim 1. Claim 1 has the `turn` 2 and takes over, whatever the times say. So S0 leaves out 100,000 and asks for `210,000 − 100,000 = 110,000`, so for a minimum of 2,500. The payment meets that and not the whole. S1 charged `60,000 × 23 + 60,000 × 8 = 1,860,000` cent-days, 3,720 cents. All of the 100,000 was set aside, so nothing comes back with it: `163,720 − 100,000 = 63,720`, and `63,720 × 18 = 1,146,960`. By the times claim 0 would come second and stand beside claim 1. S0 would leave out 160,000, the payment would meet all that it asks for, and no interest would be charged.

## E94: a withdrawal that arrives late

Run: rate 7,300, `DAYS = 50`.

| Time | Record |
|---|---|
| 1 Jan 12:00 | purchase 0 of 160,000 |
| 1 Jan 12:00 | purchase 1 of 50,000 |
| 5 Jan 12:00 | claim 0: purchase 0, 100,000, not as agreed, posted 1 Jan, statement 0 |
| 3 Feb 12:00 | verdict 0: withdrawn 100,000, stamped 12 Jan 12:00 |
| 10 Feb 12:00 | claim 1: purchase 0, 100,000, not as agreed, posted 1 Jan, statement 0 |
| 15 Feb 12:00 | verdict 1: upheld 100,000 |

| Statement | `purchases` | `payments` | `late_fee` | *interest* | `new_balance` | `minimum_due` | `flags` |
|---|---|---|---|---|---|---|---|
| S0 (closes 1 Jan) | 210,000 | 0 | 0 | 0 | 210,000 | 2,500 | 0 |
| S1 (closes 1 Feb) | 0 | 0 | 2,500 | 6,860 | 219,360 | 11,553 | 7 |

| Dispute | `state` | `disputed` | `credited` | `fee_credited` | `interest_credited` | `opened_on` | `resolve_on` | `credited_on` | `closed_cycle` | `marks` | `turn` | `beside` |
|---|---|---|---|---|---|---|---|---|---|---|---|---|
| 0 | 6 `WITHDRAWN` | 100,000 | 0 | 0 | 0 | 5 Jan | 1 Apr | 3 Feb | 2 | 1 | 1 | 0 |
| 1 | 2 `CREDITED` | 100,000 | 100,000 | 0 | 0 | 10 Feb | 1 May | 15 Feb | 2 | 0 | 2 | 0 |

LEDGER at the end: `posted_balance` 119,360, `past_due` 0, `cycle_late_fee` 0, `grace` 1, `interest_sum` 2,148,480.

S0 asked for `210,000 − 100,000 = 110,000`, and S1 charged `110,000 × 23 + 112,500 × 8 = 3,430,000` cent-days, 6,860 cents: claim 0 was open on all of these days. The verdict names 12 January, but it comes in the step of 3 February, and that is the day of the withdrawal. From then on the 100,000 cost interest, and the credit for claim 1 takes that off again: `219,360 − 100,000 = 119,360`, and `119,360 × 18 = 2,148,480`. S1 had charged nothing for them, and nothing comes back. With 12 January as the day, nothing would count as set aside on the due day of S0, by which the days before it are judged, nor after it. 100,000 would come off on all 31 days of S1, `100,000 × 31 = 3,100,000` cent-days, and `3,100,000 / 500 = 6,200` cents are owed.

## E95: a claim before the account is open

Run: rate 0, `DAYS = 3`. Account 0 is opened at 3 Jan 00:01. The CHECKPOINT of 3 Jan 00:00 stands at 3 Jan 00:02.

| Time | Record |
|---|---|
| 2 Jan 12:00 | claim 0: purchase 0, 100,000, not as agreed, posted 1 Jan, statement 0 |

| Statement | `purchases` | `payments` | `late_fee` | *interest* | `new_balance` | `minimum_due` | `flags` |
|---|---|---|---|---|---|---|---|

| Dispute | `state` | `disputed` | `credited` | `fee_credited` | `interest_credited` | `opened_on` | `resolve_on` | `credited_on` | `closed_cycle` | `marks` | `turn` | `beside` |
|---|---|---|---|---|---|---|---|---|---|---|---|---|
| 0 | 7 `REFUSED_NOT_OPEN` | 0 | 0 | 0 | 0 | — | — | — | 0 | 0 | 0 | 0 |

LEDGER at the end: `posted_balance` 0, `past_due` 0, `cycle_late_fee` 0, `grace` 0, `interest_sum` 0.

The TICK of 3 January finds the account not open and refuses the claim. The opening comes a minute later and the CHECKPOINT after it, so the image shows an open account beside a claim that was refused because it was not open. The record that opens it stands behind the TICK, and DV11 reports nothing.

## E96: a claim before its part

Run: rate 0, `DAYS = 3`. The CHECKPOINT of 3 Jan 00:00 stands at 3 Jan 00:02.

| Time | Record |
|---|---|
| 1 Jan 12:00 | purchase 0 of 100,000 in parts, part 0 of 60,000 |
| 2 Jan 12:00 | claim 0: purchase 0 part 1, 40,000, not as agreed, posted 2 Jan, statement 1 |
| 3 Jan 00:01 | part 1 of purchase 0, 40,000, the last |

| Statement | `purchases` | `payments` | `late_fee` | *interest* | `new_balance` | `minimum_due` | `flags` |
|---|---|---|---|---|---|---|---|
| S0 (closes 1 Jan) | 60,000 | 0 | 0 | 0 | 60,000 | 2,500 | 0 |

| Dispute | `state` | `disputed` | `credited` | `fee_credited` | `interest_credited` | `opened_on` | `resolve_on` | `credited_on` | `closed_cycle` | `marks` | `turn` | `beside` |
|---|---|---|---|---|---|---|---|---|---|---|---|---|
| 0 | 8 `REFUSED_NO_SUCH_POSTING` | 0 | 0 | 0 | 0 | — | — | — | 0 | 0 | 0 | 0 |

LEDGER at the end: `posted_balance` 100,000, `past_due` 0, `cycle_late_fee` 0, `grace` 0, `interest_sum` 40,000.

When the TICK of 3 January takes the claim in, part 0 alone has come, so the bit of part 1 is clear and the claim ends in state 8. The part comes a minute later and the CHECKPOINT after it. The image shows a part that is there and a claim that was refused because it was not. The record of the part stands behind the TICK, and DV11 reports nothing. The step of 4 January posts the 40,000, and they stand in the sum of the free cycle for one day. The claim can be made again in another place.

## E97: the account, its purchase and the claim in one step

Run: rate 0, `DAYS = 3`. Account 0 is opened at 2 Jan 06:00.

| Time | Record |
|---|---|
| 2 Jan 08:00 | purchase 0 of 100,000 |
| 2 Jan 12:00 | claim 0: purchase 0, 100,000, not as agreed, posted 2 Jan, statement 0 |

| Statement | `purchases` | `payments` | `late_fee` | *interest* | `new_balance` | `minimum_due` | `flags` |
|---|---|---|---|---|---|---|---|

| Dispute | `state` | `disputed` | `credited` | `fee_credited` | `interest_credited` | `opened_on` | `resolve_on` | `credited_on` | `closed_cycle` | `marks` | `turn` | `beside` |
|---|---|---|---|---|---|---|---|---|---|---|---|---|
| 0 | 1 `OPEN` | 100,000 | 0 | 0 | 0 | 2 Jan | 1 Apr | — | 0 | 1 | 1 | 0 |

LEDGER at the end: `posted_balance` 100,000, `past_due` 0, `cycle_late_fee` 0, `grace` 0, `interest_sum` 0.

The TICK of 3 January finds the account open and the part posted, and opens the dispute. The table of 2 January has neither. A program that refuses the claim with state 7 or 8 leaves a table that agrees with that earlier one. The records before the TICK have both, so DV11 reports it.
