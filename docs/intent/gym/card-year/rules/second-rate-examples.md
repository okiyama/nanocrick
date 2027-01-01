# rules — Worked Examples of the Second Rate

Specs: `second-rate-specs.md`. Design: `second-rate-design.md`. Every value follows from the requirement lines; no example adds a rule.

**The run of every example**, unless its line "Run" says otherwise:

- `R = 16`, `OFFERS = 1`, `A = 2`, `N = 4`, `I = 4`, `F = 0`, `D = 0`, `PAYOUT_DAYS = 5`, `PAYOUT_CYCLES = 0`, `PLACES` the least that is allowed, `2 × C + 51`, `HOLD_DAYS = 7`, `START_DAY = 21,184` (1 January 2028), and `LATE_FEE_FIRST` and `LATE_FEE_REPEAT` 0. "Late fees 2,000 and 4,100" sets the two.
- A TICK and a CHECKPOINT stand at 00:00 of every day from `START_NS` to `END_NS`. All times are UTC, and a record stamped at the time of a TICK stands after it.
- Account 0 is opened at 23:00 on the day before the range, with limit 1,000,000, cycle day 1 and the standard rate 3,650: 1,000 cent-days cost one cent. At 730, 5,000 cent-days do. Account 1 is not opened.
- "Promotional at 730, least 10,000, window 1, further 6" is a `RATE_OFFER` for account 0 with `offer_kind` 1, `rate` 730, `primary_value` 10,000, `window_cycles` 1 and `further_cycles` 6; "deferred" is `offer_kind` 2 with `rate` 0. An offer of 1 January 09:00 with window 1 takes the purchases of 2 January to 1 February and ends on 1 August.
- "`x` at `t`" is a request for `x`, which reads the chip, and its full clearing, both stamped `t`; "cleared `t`" and "cleared `y` at `t`" name another time and amount of the clearing, "`y` at `t` and `z` at `t`" two parts, "reversed" a reversal. "Without an approval" there are clearings only. Purchases take the numbers 0, 1, 2, … as they are named.
- Payments go to account 0 and take the numbers 0, 1, 2, … as they are named, unless "as number" names another.

**How to read the tables.** Amounts are cents. "S`c`" is `statement(0, c)` and "O`c`" is `offer_statement(0, c)`, with the closing day; `cut_day` is the day after it unless the row names another, and `due_day` the first 24th of a month that lies at least 21 days after the cut. S0 and O0 close on 1 January before any debit; their amounts are 0 and the rows are left out. *Interest* and *offer interest* are no fields: they are the sums × the rate of their balance / 3,650,000, truncated, and *accrued interest charged* is that of `accrued_sum` where the offer ended and left something. `flags` is `PAST_DUE` + 2 × `NO_GRACE` on S, and on O 1 where the offer part of the statement before was not covered. A statement has a row O`c` where its `status` is 1. The standard part of a statement is `new_balance` − `offer_balance`. A truncated division is written with its remainder: `7 = 2 × 3 + 1` says that 7 / 3 gives 2.

## T1: the interest-free amount keeps grace on the standard balance

Run: rate 3,650, `DAYS = 61` (`C = 3`). Offer: promotional at 730, least 10,000, window 1, further 6, at 1 Jan 09:00. Purchases: 9,000 at 10 Jan 12:00; 60,000 at 12 Jan 12:00. Payments: 11,500 at 20 Feb 12:00.

| Statement | `purchases` | `payments` | `late_fee` | `interest_sum` | *interest* | `new_balance` | `minimum_due` | `flags` |
|---|---|---|---|---|---|---|---|---|
| S1 (1 Feb) | 69,000 | 0 | 0 | 0 | 0 | 69,000 | 2,500 | 0 |
| S2 (1 Mar) | 0 | 11,500 | 0 | 0 | 0 | 57,833 | 2,500 | 0 |

| Statement | `offer_balance` | `offer_purchases` | `offer_paid` | `offer_interest_sum` | *offer interest* | `accrued_sum` | *accrued interest charged* | `flags` |
|---|---|---|---|---|---|---|---|---|
| O1 (1 Feb) | 60,000 | 60,000 | 0 | 0 | 0 | 0 | 0 | 0 |
| O2 (1 Mar) | 57,833 | 0 | 2,500 | 1,667,500 | 333 | 0 | 0 | 1 |

After the TICK at 2 Jan 00:00, OFFER: `state` 1, `first_day` 21,185, `last_day` 21,215, `end_day` 21,397, `offer_balance` 0.

After the TICK at 25 Feb 00:00, OFFER: `offer_balance` 57,500, `offer_interest_sum` 1,322,500, `grace` 2.

After the TICK at 25 Feb 00:00, LEDGER: `posted_balance` 57,500, `interest_sum` 0, `grace` 0, `past_due` 0, `cycle_payments` 11,500.

9,000 is below the least amount, so S1 has a standard part of 9,000 and an offer part of 60,000, and a minimum of 2,500. `9,000 + 2,500 = 11,500`: the minimum goes to the offer, `60,000 - 2,500 = 57,500`, and the rest covers the standard part to the cent. The offer part is not covered: `57,500 × 23 = 1,322,500` for 2 to 24 February and `57,500 × 6 = 345,000` for 25 February to 1 March, `1,322,500 + 345,000 = 1,667,500`, `1,667,500 × 730 = 333 × 3,650,000 + 1,825,000`. The minimum of S2 is the least of 2,500, for `57,833 = 578 × 100 + 33` and `578 + 333 = 911`.

## T2: one cent less than the interest-free amount

Run: rate 3,650, `DAYS = 61` (`C = 3`). Offer: promotional at 730, least 10,000, window 1, further 6, at 1 Jan 09:00. Purchases: 9,000 at 10 Jan 12:00; 60,000 at 12 Jan 12:00. Payments: 11,499 at 20 Feb 12:00.

| Statement | `purchases` | `payments` | `late_fee` | `interest_sum` | *interest* | `new_balance` | `minimum_due` | `flags` |
|---|---|---|---|---|---|---|---|---|
| S1 (1 Feb) | 69,000 | 0 | 0 | 0 | 0 | 69,000 | 2,500 | 0 |
| S2 (1 Mar) | 0 | 11,499 | 0 | 29 | 0 | 57,834 | 2,500 | 2 |

| Statement | `offer_balance` | `offer_purchases` | `offer_paid` | `offer_interest_sum` | *offer interest* | `accrued_sum` | *accrued interest charged* | `flags` |
|---|---|---|---|---|---|---|---|---|
| O1 (1 Feb) | 60,000 | 60,000 | 0 | 0 | 0 | 0 | 0 | 0 |
| O2 (1 Mar) | 57,833 | 0 | 2,500 | 1,667,500 | 333 | 0 | 0 | 1 |

After the TICK at 2 Mar 00:00, LEDGER: `posted_balance` 57,834, `interest_sum` 0, `grace` 1.

`11,499 - 2,500 = 8,999` of the standard part: 1 cent is missing. It counts `1 × 23 + 1 × 6 = 29` cent-days, which cost nothing, but the next cycle is charged from its first day.

## T3: the standard balance looks paid and is not

Run: rate 3,650, `DAYS = 61` (`C = 3`). Offer: promotional at 730, least 10,000, window 1, further 6, at 1 Jan 09:00. Purchases: 9,000 at 10 Jan 12:00; 60,000 at 12 Jan 12:00. Payments: 9,000 at 20 Feb 12:00.

| Statement | `purchases` | `payments` | `late_fee` | `interest_sum` | *interest* | `new_balance` | `minimum_due` | `flags` |
|---|---|---|---|---|---|---|---|---|
| S1 (1 Feb) | 69,000 | 0 | 0 | 0 | 0 | 69,000 | 2,500 | 0 |
| S2 (1 Mar) | 0 | 9,000 | 0 | 72,500 | 72 | 60,405 | 2,500 | 2 |

| Statement | `offer_balance` | `offer_purchases` | `offer_paid` | `offer_interest_sum` | *offer interest* | `accrued_sum` | *accrued interest charged* | `flags` |
|---|---|---|---|---|---|---|---|---|
| O1 (1 Feb) | 60,000 | 60,000 | 0 | 0 | 0 | 0 | 0 | 0 |
| O2 (1 Mar) | 57,833 | 0 | 2,500 | 1,667,500 | 333 | 0 | 0 | 1 |

The payment equals the standard part, but its first 2,500 are the minimum and go to the lower rate. The standard part lacks 2,500: `2,500 × 23 + 2,500 × 6 = 72,500`, `72,500 × 3,650 = 72 × 3,650,000 + 1,825,000`. There are two sums and two divisions, each truncated: `72 + 333 = 405`, while one division of both would give 406: `72,500 × 3,650 + 1,667,500 × 730 = 406 × 3,650,000`. S2 is `2,500 + 57,500 + 72 + 333 = 60,405`.

## T4: the whole statement paid

Run: rate 3,650, `DAYS = 61` (`C = 3`). Offer: promotional at 730, least 10,000, window 1, further 6, at 1 Jan 09:00. Purchases: 9,000 at 10 Jan 12:00; 60,000 at 12 Jan 12:00. Payments: 69,000 at 24 Feb 23:59:59.

| Statement | `purchases` | `payments` | `late_fee` | `interest_sum` | *interest* | `new_balance` | `minimum_due` | `flags` |
|---|---|---|---|---|---|---|---|---|
| S1 (1 Feb) | 69,000 | 0 | 0 | 0 | 0 | 69,000 | 2,500 | 0 |
| S2 (1 Mar) | 0 | 69,000 | 0 | 0 | 0 | 0 | 0 | 0 |

| Statement | `offer_balance` | `offer_purchases` | `offer_paid` | `offer_interest_sum` | *offer interest* | `accrued_sum` | *accrued interest charged* | `flags` |
|---|---|---|---|---|---|---|---|---|
| O1 (1 Feb) | 60,000 | 60,000 | 0 | 0 | 0 | 0 | 0 | 0 |
| O2 (1 Mar) | 0 | 0 | 60,000 | 0 | 0 | 0 | 0 | 0 |

Both parts are covered on the due day, and neither balance costs anything.

## T5: the same amount as in T1 one second after the due day

Run: rate 3,650, `DAYS = 61` (`C = 3`). Offer: promotional at 730, least 10,000, window 1, further 6, at 1 Jan 09:00. Purchases: 9,000 at 10 Jan 12:00; 60,000 at 12 Jan 12:00. Payments: 11,500 at 25 Feb 00:00.

| Statement | `purchases` | `payments` | `late_fee` | `interest_sum` | *interest* | `new_balance` | `minimum_due` | `flags` |
|---|---|---|---|---|---|---|---|---|
| S1 (1 Feb) | 69,000 | 0 | 0 | 0 | 0 | 69,000 | 2,500 | 0 |
| S2 (1 Mar) | 0 | 11,500 | 0 | 207,000 | 207 | 58,052 | 2,500 | 3 |

| Statement | `offer_balance` | `offer_purchases` | `offer_paid` | `offer_interest_sum` | *offer interest* | `accrued_sum` | *accrued interest charged* | `flags` |
|---|---|---|---|---|---|---|---|---|
| O1 (1 Feb) | 60,000 | 60,000 | 0 | 0 | 0 | 0 | 0 | 0 |
| O2 (1 Mar) | 57,845 | 0 | 2,500 | 1,725,000 | 345 | 0 | 0 | 1 |

At the end of 24 February nothing is paid: the minimum is missed, and both parts lose grace. Standard: `9,000 × 23 = 207,000`, and 0 from the 25th on. Offer: `60,000 × 23 = 1,380,000`, `57,500 × 6 = 345,000`, `1,380,000 + 345,000 = 1,725,000`, `1,725,000 × 730 = 345 × 3,650,000`. `57,500 + 207 + 345 = 58,052`.

## T6: two payments, the first below the minimum

Run: rate 3,650, `DAYS = 61` (`C = 3`). Offer: promotional at 730, least 10,000, window 1, further 6, at 1 Jan 09:00. Purchases: 9,000 at 10 Jan 12:00; 60,000 at 12 Jan 12:00. Payments: 1,000 at 18 Feb 12:00, 10,500 at 20 Feb 12:00.

| Statement | `purchases` | `payments` | `late_fee` | `interest_sum` | *interest* | `new_balance` | `minimum_due` | `flags` |
|---|---|---|---|---|---|---|---|---|
| S1 (1 Feb) | 69,000 | 0 | 0 | 0 | 0 | 69,000 | 2,500 | 0 |
| S2 (1 Mar) | 0 | 11,500 | 0 | 0 | 0 | 57,833 | 2,500 | 0 |

| Statement | `offer_balance` | `offer_purchases` | `offer_paid` | `offer_interest_sum` | *offer interest* | `accrued_sum` | *accrued interest charged* | `flags` |
|---|---|---|---|---|---|---|---|---|
| O1 (1 Feb) | 60,000 | 60,000 | 0 | 0 | 0 | 0 | 0 | 0 |
| O2 (1 Mar) | 57,833 | 0 | 2,500 | 1,667,500 | 333 | 0 | 0 | 1 |

After the TICK at 19 Feb 00:00, OFFER: `offer_balance` 59,000.

After the TICK at 21 Feb 00:00, OFFER: `offer_balance` 57,500.

The minimum is one amount for the cycle, not one for each payment. The first 1,000 are all minimum; of the second `2,500 - 1,000 = 1,500` are, and `10,500 - 1,500 = 9,000` are above it. The result is that of T1.

## T7: the same two payments out of turn

Run: rate 3,650, `DAYS = 61` (`C = 3`). Offer: promotional at 730, least 10,000, window 1, further 6, at 1 Jan 09:00. Purchases: 9,000 at 10 Jan 12:00; 60,000 at 12 Jan 12:00. Payments: 10,500 at 18 Feb 12:00 as number 1, 1,000 at 20 Feb 12:00 as number 0.

| Statement | `purchases` | `payments` | `late_fee` | `interest_sum` | *interest* | `new_balance` | `minimum_due` | `flags` |
|---|---|---|---|---|---|---|---|---|
| S1 (1 Feb) | 69,000 | 0 | 0 | 0 | 0 | 69,000 | 2,500 | 0 |
| S2 (1 Mar) | 0 | 11,500 | 0 | 0 | 0 | 57,833 | 2,500 | 0 |

| Statement | `offer_balance` | `offer_purchases` | `offer_paid` | `offer_interest_sum` | *offer interest* | `accrued_sum` | *accrued interest charged* | `flags` |
|---|---|---|---|---|---|---|---|---|
| O1 (1 Feb) | 60,000 | 60,000 | 0 | 0 | 0 | 0 | 0 | 0 |
| O2 (1 Mar) | 57,833 | 0 | 2,500 | 1,667,500 | 333 | 0 | 0 | 1 |

After the TICK at 19 Feb 00:00, OFFER: `offer_balance` 57,500.

After the TICK at 19 Feb 00:00, LEDGER: `posted_balance` 58,500, `cycle_payments` 10,500.

What counts is the sum of the cycle: `10,500 - 2,500 = 8,000` go to the standard part first, then the 1,000. The result is that of T1.

## T8: a cycle that begins charged, and a new standard purchase

Run: rate 3,650, `DAYS = 92` (`C = 4`). Offer: promotional at 730, least 10,000, window 1, further 6, at 1 Jan 09:00. Purchases: 9,000 at 10 Jan 12:00; 60,000 at 12 Jan 12:00; 8,000 at 12 Mar 12:00. Payments: 11,500 at 20 Feb 12:00, 20,000 at 20 Mar 12:00.

| Statement | `purchases` | `payments` | `late_fee` | `interest_sum` | *interest* | `new_balance` | `minimum_due` | `flags` |
|---|---|---|---|---|---|---|---|---|
| S1 (1 Feb) | 69,000 | 0 | 0 | 0 | 0 | 69,000 | 2,500 | 0 |
| S2 (1 Mar) | 0 | 11,500 | 0 | 0 | 0 | 57,833 | 2,500 | 0 |
| S3 (1 Apr) | 8,000 | 20,000 | 0 | 0 | 0 | 46,139 | 2,500 | 0 |

| Statement | `offer_balance` | `offer_purchases` | `offer_paid` | `offer_interest_sum` | *offer interest* | `accrued_sum` | *accrued interest charged* | `flags` |
|---|---|---|---|---|---|---|---|---|
| O1 (1 Feb) | 60,000 | 60,000 | 0 | 0 | 0 | 0 | 0 | 0 |
| O2 (1 Mar) | 57,833 | 0 | 2,500 | 1,667,500 | 333 | 0 | 0 | 1 |
| O3 (1 Apr) | 38,139 | 0 | 20,000 | 1,532,823 | 306 | 0 | 0 | 1 |

S2 has no standard part, so the whole 20,000 go to its offer part, although a dearer purchase stands on the account since 12 March: the order is that of the last statement. The new purchase is in its grace period and costs nothing. Offer: `57,833 × 18 = 1,040,994` for 2 to 19 March, `37,833 × 13 = 491,829` for 20 March to 1 April, `1,040,994 + 491,829 = 1,532,823`, `1,532,823 × 730 = 306 × 3,650,000 + 2,060,790`. S3 is `8,000 + 37,833 + 306 = 46,139`.

## T9: a payment beyond the statement meets new debits of both balances

Run: rate 3,650, `DAYS = 61` (`C = 3`). Offer: promotional at 730, least 10,000, window 2, further 6, at 1 Jan 09:00. Purchases: 9,000 at 10 Jan 12:00; 60,000 at 12 Jan 12:00; 30,000 at 5 Feb 12:00; 5,000 at 6 Feb 12:00. Payments: 80,000 at 20 Feb 12:00.

| Statement | `purchases` | `payments` | `late_fee` | `interest_sum` | *interest* | `new_balance` | `minimum_due` | `flags` |
|---|---|---|---|---|---|---|---|---|
| S1 (1 Feb) | 69,000 | 0 | 0 | 0 | 0 | 69,000 | 2,500 | 0 |
| S2 (1 Mar) | 35,000 | 80,000 | 0 | 0 | 0 | 24,000 | 2,500 | 0 |

| Statement | `offer_balance` | `offer_purchases` | `offer_paid` | `offer_interest_sum` | *offer interest* | `accrued_sum` | *accrued interest charged* | `flags` |
|---|---|---|---|---|---|---|---|---|
| O1 (1 Feb) | 60,000 | 60,000 | 0 | 0 | 0 | 0 | 0 | 0 |
| O2 (1 Mar) | 24,000 | 30,000 | 66,000 | 0 | 0 | 0 | 0 | 0 |

`80,000 - 69,000 = 11,000` are above the whole statement. The new standard purchase takes 5,000 and the new offer purchase 6,000: `30,000 - 6,000 = 24,000`. The offer balance was paid `60,000 + 6,000 = 66,000`.

## T10: a credit, and an offer purchase that uses it

Run: rate 3,650, `DAYS = 92` (`C = 4`). Offer: promotional at 730, least 10,000, window 3, further 6, at 1 Jan 09:00. Purchases: 9,000 at 10 Jan 12:00; 60,000 at 12 Jan 12:00; 10,000 at 10 Mar 12:00. Payments: 75,000 at 20 Feb 12:00.

| Statement | `purchases` | `payments` | `late_fee` | `interest_sum` | *interest* | `new_balance` | `minimum_due` | `flags` |
|---|---|---|---|---|---|---|---|---|
| S1 (1 Feb) | 69,000 | 0 | 0 | 0 | 0 | 69,000 | 2,500 | 0 |
| S2 (1 Mar) | 0 | 75,000 | 0 | 0 | 0 | −6,000 | 0 | 0 |
| S3 (1 Apr) | 10,000 | 0 | 0 | 0 | 0 | 4,000 | 2,500 | 0 |

| Statement | `offer_balance` | `offer_purchases` | `offer_paid` | `offer_interest_sum` | *offer interest* | `accrued_sum` | *accrued interest charged* | `flags` |
|---|---|---|---|---|---|---|---|---|
| O1 (1 Feb) | 60,000 | 60,000 | 0 | 0 | 0 | 0 | 0 | 0 |
| O2 (1 Mar) | 0 | 0 | 60,000 | 0 | 0 | 0 | 0 | 0 |
| O3 (1 Apr) | 4,000 | 10,000 | 6,000 | 0 | 0 | 0 | 0 | 0 |

After the TICK at 21 Feb 00:00, OFFER: `offer_balance` 0.

After the TICK at 11 Mar 00:00, OFFER: `offer_balance` 4,000, `offer_purchases` 10,000.

A credit stands in the standard balance. The purchase of 10 March uses it as it posts: `10,000 - 6,000 = 4,000`.

## T11: an offer part below the minimum

Run: rate 3,650, `DAYS = 61` (`C = 3`). Offer: promotional at 730, least 1,500, window 1, further 6, at 1 Jan 09:00. Purchases: 1,500 at 10 Jan 12:00; 20,000 at 1 Jan 08:00, cleared 12 Jan 12:00. Payments: 2,500 at 20 Feb 12:00.

| Statement | `purchases` | `payments` | `late_fee` | `interest_sum` | *interest* | `new_balance` | `minimum_due` | `flags` |
|---|---|---|---|---|---|---|---|---|
| S1 (1 Feb) | 21,500 | 0 | 0 | 0 | 0 | 21,500 | 2,500 | 0 |
| S2 (1 Mar) | 0 | 2,500 | 0 | 551,000 | 551 | 19,551 | 2,500 | 2 |

| Statement | `offer_balance` | `offer_purchases` | `offer_paid` | `offer_interest_sum` | *offer interest* | `accrued_sum` | *accrued interest charged* | `flags` |
|---|---|---|---|---|---|---|---|---|
| O1 (1 Feb) | 1,500 | 1,500 | 0 | 0 | 0 | 0 | 0 | 0 |
| O2 (1 Mar) | 0 | 0 | 1,500 | 0 | 0 | 0 | 0 | 0 |

The purchase of 20,000 was requested on 1 January, a day before the window, and is standard. Of the minimum the offer part takes its 1,500 and the standard part `2,500 - 1,500 = 1,000`. The offer part is covered and keeps grace; the standard part lacks 19,000: `19,000 × 23 = 437,000`, `19,000 × 6 = 114,000`, `437,000 + 114,000 = 551,000`, `551,000 × 3,650 = 551 × 3,650,000`.

## T12: nothing paid: a late fee with two balances

Run: rate 3,650, `DAYS = 61` (`C = 3`), late fees 2,000 and 4,100. Offer: promotional at 730, least 10,000, window 1, further 6, at 1 Jan 09:00. Purchases: 9,000 at 10 Jan 12:00; 60,000 at 12 Jan 12:00. Payments: none.

| Statement | `purchases` | `payments` | `late_fee` | `interest_sum` | *interest* | `new_balance` | `minimum_due` | `flags` |
|---|---|---|---|---|---|---|---|---|
| S1 (1 Feb) | 69,000 | 0 | 0 | 0 | 0 | 69,000 | 2,500 | 0 |
| S2 (1 Mar) | 0 | 0 | 2,000 | 273,000 | 273 | 71,621 | 3,337 | 3 |

| Statement | `offer_balance` | `offer_purchases` | `offer_paid` | `offer_interest_sum` | *offer interest* | `accrued_sum` | *accrued interest charged* | `flags` |
|---|---|---|---|---|---|---|---|---|
| O1 (1 Feb) | 60,000 | 60,000 | 0 | 0 | 0 | 0 | 0 | 0 |
| O2 (1 Mar) | 60,348 | 0 | 0 | 1,740,000 | 348 | 0 | 0 | 1 |

One minimum is missed, so there is one fee, 2,000, and it joins the standard balance from 25 February on. Standard: `9,000 × 23 = 207,000`, `11,000 × 6 = 66,000`, `207,000 + 66,000 = 273,000`: 273. Offer: `60,000 × 23 = 1,380,000`, `60,000 × 6 = 360,000`, `1,380,000 + 360,000 = 1,740,000`, `1,740,000 × 730 = 348 × 3,650,000`. S2 is `11,273 + 60,348 = 71,621`, and its minimum `71,621 = 716 × 100 + 21` and `716 + 2,000 + 273 + 348 = 3,337`.

## T13: grace on the offer, lost and back

Run: rate 3,650, `DAYS = 122` (`C = 5`). Offer: promotional at 730, least 10,000, window 4, further 6, at 1 Jan 09:00. Purchases: 60,000 at 12 Jan 12:00; 15,000 at 10 Apr 12:00. Payments: 2,500 at 20 Feb 12:00, 57,833 at 20 Mar 12:00, 208 at 20 Apr 12:00.

| Statement | `purchases` | `payments` | `late_fee` | `interest_sum` | *interest* | `new_balance` | `minimum_due` | `flags` |
|---|---|---|---|---|---|---|---|---|
| S1 (1 Feb) | 60,000 | 0 | 0 | 0 | 0 | 60,000 | 2,500 | 0 |
| S2 (1 Mar) | 0 | 2,500 | 0 | 0 | 0 | 57,833 | 2,500 | 0 |
| S3 (1 Apr) | 0 | 57,833 | 0 | 0 | 0 | 208 | 208 | 0 |
| S4 (1 May) | 15,000 | 208 | 0 | 0 | 0 | 15,000 | 2,500 | 0 |

| Statement | `offer_balance` | `offer_purchases` | `offer_paid` | `offer_interest_sum` | *offer interest* | `accrued_sum` | *accrued interest charged* | `flags` |
|---|---|---|---|---|---|---|---|---|
| O1 (1 Feb) | 60,000 | 60,000 | 0 | 0 | 0 | 0 | 0 | 0 |
| O2 (1 Mar) | 57,833 | 0 | 2,500 | 1,667,500 | 333 | 0 | 0 | 1 |
| O3 (1 Apr) | 208 | 0 | 57,833 | 1,040,994 | 208 | 0 | 0 | 0 |
| O4 (1 May) | 15,000 | 15,000 | 208 | 0 | 0 | 0 | 0 | 0 |

S2 is not covered in February, so March begins charged and costs `57,833 × 18 = 1,040,994` cent-days up to the payment, `1,040,994 × 730 = 208 × 3,650,000 + 725,620`, although S2 is paid to the cent on 20 March. That payment gives grace back to April, and the purchase of 10 April costs nothing.

## T14: the offer's interest set against a credit

Run: rate 3,650, `DAYS = 61` (`C = 3`). Offer: promotional at 730, least 10,000, window 1, further 6, at 1 Jan 09:00. Purchases: 50,000 at 10 Jan 12:00. Payments: 2,500 at 20 Feb 12:00, 60,000 at 28 Feb 12:00.

| Statement | `purchases` | `payments` | `late_fee` | `interest_sum` | *interest* | `new_balance` | `minimum_due` | `flags` |
|---|---|---|---|---|---|---|---|---|
| S1 (1 Feb) | 50,000 | 0 | 0 | 0 | 0 | 50,000 | 2,500 | 0 |
| S2 (1 Mar) | 0 | 62,500 | 0 | 0 | 0 | −12,253 | 0 | 0 |

| Statement | `offer_balance` | `offer_purchases` | `offer_paid` | `offer_interest_sum` | *offer interest* | `accrued_sum` | *accrued interest charged* | `flags` |
|---|---|---|---|---|---|---|---|---|
| O1 (1 Feb) | 50,000 | 50,000 | 0 | 0 | 0 | 0 | 0 | 0 |
| O2 (1 Mar) | 0 | 0 | 50,247 | 1,235,000 | 247 | 0 | 0 | 1 |

After the TICK at 29 Feb 00:00, OFFER: `offer_balance` 0, `offer_interest_sum` 1,235,000.

After the TICK at 29 Feb 00:00, LEDGER: `posted_balance` −12,500.

`47,500 × 23 = 1,092,500` up to the due day and `47,500 × 3 = 142,500` for 25 to 27 February, `1,092,500 + 142,500 = 1,235,000`, `1,235,000 × 730 = 247 × 3,650,000`. `62,500 - 50,000 = 12,500` are a credit, which takes the interest: `-12,500 + 247 = -12,253`. `offer_paid` counts it: `50,000 + 247 = 50,247`.

## T15: which purchases belong to the offer

Run: rate 3,650, `DAYS = 61` (`C = 3`), `N = 12`. Offer: promotional at 730, least 10,000, window 1, further 6, at 1 Jan 09:00. Purchases: 10,000 at 1 Jan 23:59:59, cleared 3 Jan 12:00; 10,000 at 2 Jan 00:00; 9,999 at 2 Jan 00:00; 10,000 at 6 Jan 12:00, cleared 9,000 at 7 Jan 12:00; 9,000 at 6 Jan 12:00, cleared 10,500 at 7 Jan 12:00; 12,000 at 20 Jan 12:00, cleared 5,000 at 21 Jan 12:00 and 7,000 at 10 Feb 12:00; 10,000 at 1 Feb 23:59:59, cleared 5 Feb 12:00; 10,000 at 2 Feb 00:00; 12,000 cleared 5 Jan 12:00 without an approval; 6,000 cleared 8 Jan 12:00 and 7,000 at 9 Jan 12:00 without an approval; 12,000 at 3 Feb 12:00, cleared 14 Jan 12:00. Payments: 91,499 at 20 Feb 12:00.

| Statement | `purchases` | `payments` | `late_fee` | `interest_sum` | *interest* | `new_balance` | `minimum_due` | `flags` |
|---|---|---|---|---|---|---|---|---|
| S1 (1 Feb) | 91,499 | 0 | 0 | 0 | 0 | 91,499 | 2,500 | 0 |
| S2 (1 Mar) | 27,000 | 91,499 | 0 | 0 | 0 | 27,000 | 2,500 | 0 |

| Statement | `offer_balance` | `offer_purchases` | `offer_paid` | `offer_interest_sum` | *offer interest* | `accrued_sum` | *accrued interest charged* | `flags` |
|---|---|---|---|---|---|---|---|---|
| O1 (1 Feb) | 48,000 | 48,000 | 0 | 0 | 0 | 0 | 0 | 0 |
| O2 (1 Mar) | 17,000 | 17,000 | 48,000 | 0 | 0 | 0 | 0 | 0 |

After the TICK at 2 Mar 00:00, approval 0: `flags` 0, `posted` 10,000.

After the TICK at 2 Mar 00:00, approval 1: `flags` 16, `posted` 10,000.

After the TICK at 2 Mar 00:00, approval 2: `flags` 0, `posted` 9,999.

After the TICK at 2 Mar 00:00, approval 3: `flags` 16, `posted` 9,000.

After the TICK at 2 Mar 00:00, approval 4: `flags` 2, `posted` 10,500.

After the TICK at 2 Mar 00:00, approval 5: `flags` 20, `posted` 12,000.

After the TICK at 2 Mar 00:00, approval 6: `flags` 16, `posted` 10,000.

After the TICK at 2 Mar 00:00, approval 7: `flags` 0, `posted` 10,000.

After the TICK at 2 Mar 00:00, approval 8: `flags` 17, `posted` 12,000.

After the TICK at 2 Mar 00:00, approval 9: `flags` 5, `posted` 13,000.

After the TICK at 2 Mar 00:00, approval 10: `flags` 17, `posted` 12,000.

`flags` 16 is `IN_OFFER`; 1, 2 and 4 are the flags of the versions before. The request decides, by its day and its amount, whatever is cleared: approvals 5 and 6 are in the offer although 7,000 and 10,000 post after the window, approval 3 although less than the least amount is cleared. Approval 4 is not, although 10,500 are cleared, for 9,000 were asked. Without an approval the first clearing decides: approval 8 is in, and approval 9 is not, though its two parts exceed the least amount. The request of approval 10 comes after its clearing and after the window. The clearing of 14 January has decided, so approval 10 stays in; its flag 1 says that it was judged so. In January `10,000 + 9,000 + 5,000 + 12,000 + 12,000 = 48,000` post to the offer, in February `7,000 + 10,000 = 17,000`.

## T16: an expired hold and a reversal

Run: rate 3,650, `DAYS = 61` (`C = 3`). Offer: promotional at 730, least 10,000, window 1, further 6, at 1 Jan 09:00. Purchases: 12,000 at 15 Jan 12:00, cleared 10 Feb 12:00; 12,000 at 16 Jan 12:00, reversed 4,000 at 17 Jan 12:00, cleared 8,000 at 18 Jan 12:00. Payments: none.

| Statement | `purchases` | `payments` | `late_fee` | `interest_sum` | *interest* | `new_balance` | `minimum_due` | `flags` |
|---|---|---|---|---|---|---|---|---|
| S1 (1 Feb) | 8,000 | 0 | 0 | 0 | 0 | 8,000 | 2,500 | 0 |
| S2 (1 Mar) | 12,000 | 0 | 0 | 0 | 0 | 20,096 | 2,500 | 1 |

| Statement | `offer_balance` | `offer_purchases` | `offer_paid` | `offer_interest_sum` | *offer interest* | `accrued_sum` | *accrued interest charged* | `flags` |
|---|---|---|---|---|---|---|---|---|
| O1 (1 Feb) | 8,000 | 8,000 | 0 | 0 | 0 | 0 | 0 | 0 |
| O2 (1 Mar) | 20,096 | 12,000 | 0 | 484,000 | 96 | 0 | 0 | 1 |

The hold of approval 0 expires after 7 days, and the clearing of 10 February posts to the offer all the same: its request of 15 January lies in the window. The request of approval 1 was for 12,000, so its 8,000 belong too, below the least amount as they are. S1 is not paid, so the cycle is charged: `8,000 × 23 = 184,000` for its offer part, `12,000 × 15 = 180,000` for the purchase that posted on 10 February, and `20,000 × 6 = 120,000` from 25 February on, `184,000 + 180,000 + 120,000 = 484,000`, `484,000 × 730 = 96 × 3,650,000 + 2,920,000`.

## T17: deferred interest, one cent left

Run: rate 3,650, `DAYS = 214` (`C = 8`). Offer: deferred, least 10,000, window 1, further 6, at 1 Jan 09:00. Purchases: 120,000 at 10 Jan 12:00. Payments: 20,000 at 20 Feb 12:00, 20,000 at 20 Mar 12:00, 20,000 at 20 Apr 12:00, 20,000 at 20 May 12:00, 20,000 at 20 Jun 12:00, 19,999 at 20 Jul 12:00.

| Statement | `purchases` | `payments` | `late_fee` | `interest_sum` | *interest* | `new_balance` | `minimum_due` | `flags` |
|---|---|---|---|---|---|---|---|---|
| S1 (1 Feb) | 120,000 | 0 | 0 | 0 | 0 | 120,000 | 2,500 | 0 |
| S2 (1 Mar) | 0 | 20,000 | 0 | 0 | 0 | 100,000 | 2,500 | 0 |
| S3 (1 Apr) | 0 | 20,000 | 0 | 0 | 0 | 80,000 | 2,500 | 0 |
| S4 (1 May) | 0 | 20,000 | 0 | 0 | 0 | 60,000 | 2,500 | 0 |
| S5 (1 Jun) | 0 | 20,000 | 0 | 0 | 0 | 40,000 | 2,500 | 0 |
| S6 (1 Jul) | 0 | 20,000 | 0 | 0 | 0 | 20,000 | 2,500 | 0 |
| S7 (1 Aug) | 0 | 19,999 | 0 | 0 | 0 | 13,941 | 13,941 | 0 |

| Statement | `offer_balance` | `offer_purchases` | `offer_paid` | `offer_interest_sum` | *offer interest* | `accrued_sum` | *accrued interest charged* | `flags` |
|---|---|---|---|---|---|---|---|---|
| O1 (1 Feb) | 120,000 | 120,000 | 0 | 0 | 0 | 2,760,000 | 0 | 0 |
| O2 (1 Mar) | 100,000 | 0 | 20,000 | 0 | 0 | 6,020,000 | 0 | 0 |
| O3 (1 Apr) | 80,000 | 0 | 20,000 | 0 | 0 | 8,860,000 | 0 | 0 |
| O4 (1 May) | 60,000 | 0 | 20,000 | 0 | 0 | 11,020,000 | 0 | 0 |
| O5 (1 Jun) | 40,000 | 0 | 20,000 | 0 | 0 | 12,620,000 | 0 | 0 |
| O6 (1 Jul) | 20,000 | 0 | 20,000 | 0 | 0 | 13,580,000 | 0 | 0 |
| O7 (1 Aug) | 0 | 0 | 19,999 | 0 | 0 | 13,940,013 | 13,940 | 0 |

After the TICK at 2 Aug 00:00, OFFER: `state` 2, `offer_balance` 0, `accrued_sum` 0.

The balance accrues day by day and costs nothing while the offer runs: `120,000 × 41 = 4,920,000`, `100,000 × 29 = 2,900,000`, `80,000 × 31 = 2,480,000`, `60,000 × 30 = 1,800,000`, `40,000 × 31 = 1,240,000`, `20,000 × 30 = 600,000` and `1 × 13 = 13`, together `4,920,000 + 2,900,000 + 2,480,000 + 1,800,000 + 1,240,000 + 600,000 + 13 = 13,940,013`. One cent is left on the last day, so all of it is charged: `13,940,013 × 3,650 = 13,940 × 3,650,000 + 47,450`. The minimum is the whole statement, for `13,941 = 139 × 100 + 41` and `139 + 13,940 = 14,079` is more.

## T18: deferred interest, paid to the cent

Run: rate 3,650, `DAYS = 214` (`C = 8`). Offer: deferred, least 10,000, window 1, further 6, at 1 Jan 09:00. Purchases: 120,000 at 10 Jan 12:00. Payments: 20,000 at 20 Feb 12:00, 20,000 at 20 Mar 12:00, 20,000 at 20 Apr 12:00, 20,000 at 20 May 12:00, 20,000 at 20 Jun 12:00, 20,000 at 20 Jul 12:00.

| Statement | `purchases` | `payments` | `late_fee` | `interest_sum` | *interest* | `new_balance` | `minimum_due` | `flags` |
|---|---|---|---|---|---|---|---|---|
| S1 (1 Feb) | 120,000 | 0 | 0 | 0 | 0 | 120,000 | 2,500 | 0 |
| S2 (1 Mar) | 0 | 20,000 | 0 | 0 | 0 | 100,000 | 2,500 | 0 |
| S3 (1 Apr) | 0 | 20,000 | 0 | 0 | 0 | 80,000 | 2,500 | 0 |
| S4 (1 May) | 0 | 20,000 | 0 | 0 | 0 | 60,000 | 2,500 | 0 |
| S5 (1 Jun) | 0 | 20,000 | 0 | 0 | 0 | 40,000 | 2,500 | 0 |
| S6 (1 Jul) | 0 | 20,000 | 0 | 0 | 0 | 20,000 | 2,500 | 0 |
| S7 (1 Aug) | 0 | 20,000 | 0 | 0 | 0 | 0 | 0 | 0 |

| Statement | `offer_balance` | `offer_purchases` | `offer_paid` | `offer_interest_sum` | *offer interest* | `accrued_sum` | *accrued interest charged* | `flags` |
|---|---|---|---|---|---|---|---|---|
| O1 (1 Feb) | 120,000 | 120,000 | 0 | 0 | 0 | 2,760,000 | 0 | 0 |
| O2 (1 Mar) | 100,000 | 0 | 20,000 | 0 | 0 | 6,020,000 | 0 | 0 |
| O3 (1 Apr) | 80,000 | 0 | 20,000 | 0 | 0 | 8,860,000 | 0 | 0 |
| O4 (1 May) | 60,000 | 0 | 20,000 | 0 | 0 | 11,020,000 | 0 | 0 |
| O5 (1 Jun) | 40,000 | 0 | 20,000 | 0 | 0 | 12,620,000 | 0 | 0 |
| O6 (1 Jul) | 20,000 | 0 | 20,000 | 0 | 0 | 13,580,000 | 0 | 0 |
| O7 (1 Aug) | 0 | 0 | 20,000 | 0 | 0 | 13,940,000 | 0 | 0 |

After the TICK at 2 Aug 00:00, OFFER: `state` 2, `offer_balance` 0, `accrued_sum` 0.

Nothing is left, and nothing is charged. O7 keeps the sum that was not charged.

## T19: deferred interest, one cent too many

Run: rate 3,650, `DAYS = 214` (`C = 8`). Offer: deferred, least 10,000, window 1, further 6, at 1 Jan 09:00. Purchases: 120,000 at 10 Jan 12:00. Payments: 20,000 at 20 Feb 12:00, 20,000 at 20 Mar 12:00, 20,000 at 20 Apr 12:00, 20,000 at 20 May 12:00, 20,000 at 20 Jun 12:00, 20,001 at 20 Jul 12:00.

| Statement | `purchases` | `payments` | `late_fee` | `interest_sum` | *interest* | `new_balance` | `minimum_due` | `flags` |
|---|---|---|---|---|---|---|---|---|
| S1 (1 Feb) | 120,000 | 0 | 0 | 0 | 0 | 120,000 | 2,500 | 0 |
| S2 (1 Mar) | 0 | 20,000 | 0 | 0 | 0 | 100,000 | 2,500 | 0 |
| S3 (1 Apr) | 0 | 20,000 | 0 | 0 | 0 | 80,000 | 2,500 | 0 |
| S4 (1 May) | 0 | 20,000 | 0 | 0 | 0 | 60,000 | 2,500 | 0 |
| S5 (1 Jun) | 0 | 20,000 | 0 | 0 | 0 | 40,000 | 2,500 | 0 |
| S6 (1 Jul) | 0 | 20,000 | 0 | 0 | 0 | 20,000 | 2,500 | 0 |
| S7 (1 Aug) | 0 | 20,001 | 0 | 0 | 0 | −1 | 0 | 0 |

| Statement | `offer_balance` | `offer_purchases` | `offer_paid` | `offer_interest_sum` | *offer interest* | `accrued_sum` | *accrued interest charged* | `flags` |
|---|---|---|---|---|---|---|---|---|
| O1 (1 Feb) | 120,000 | 120,000 | 0 | 0 | 0 | 2,760,000 | 0 | 0 |
| O2 (1 Mar) | 100,000 | 0 | 20,000 | 0 | 0 | 6,020,000 | 0 | 0 |
| O3 (1 Apr) | 80,000 | 0 | 20,000 | 0 | 0 | 8,860,000 | 0 | 0 |
| O4 (1 May) | 60,000 | 0 | 20,000 | 0 | 0 | 11,020,000 | 0 | 0 |
| O5 (1 Jun) | 40,000 | 0 | 20,000 | 0 | 0 | 12,620,000 | 0 | 0 |
| O6 (1 Jul) | 20,000 | 0 | 20,000 | 0 | 0 | 13,580,000 | 0 | 0 |
| O7 (1 Aug) | 0 | 0 | 20,000 | 0 | 0 | 13,940,000 | 0 | 0 |

After the TICK at 2 Aug 00:00, OFFER: `state` 2, `offer_balance` 0, `accrued_sum` 0.

The cent too many is a credit in the standard balance.

## T20: the accrued interest is in the next minimum in full

Run: rate 3,650, `DAYS = 245` (`C = 9`), late fees 3,000 and 4,100. Offer: deferred, least 10,000, window 1, further 6, at 1 Jan 09:00. Purchases: 30,000 at 10 Jan 12:00. Payments: 2,500 at 20 Feb 12:00, 2,500 at 20 Mar 12:00, 2,500 at 20 Apr 12:00, 2,500 at 20 May 12:00, 2,500 at 20 Jun 12:00, 2,500 at 20 Jul 12:00, 2,500 at 20 Aug 12:00.

| Statement | `purchases` | `payments` | `late_fee` | `interest_sum` | *interest* | `new_balance` | `minimum_due` | `flags` |
|---|---|---|---|---|---|---|---|---|
| S1 (1 Feb) | 30,000 | 0 | 0 | 0 | 0 | 30,000 | 2,500 | 0 |
| S2 (1 Mar) | 0 | 2,500 | 0 | 0 | 0 | 27,500 | 2,500 | 0 |
| S3 (1 Apr) | 0 | 2,500 | 0 | 0 | 0 | 25,000 | 2,500 | 0 |
| S4 (1 May) | 0 | 2,500 | 0 | 0 | 0 | 22,500 | 2,500 | 0 |
| S5 (1 Jun) | 0 | 2,500 | 0 | 0 | 0 | 20,000 | 2,500 | 0 |
| S6 (1 Jul) | 0 | 2,500 | 0 | 0 | 0 | 17,500 | 2,500 | 0 |
| S7 (1 Aug) | 0 | 2,500 | 0 | 0 | 0 | 19,817 | 5,015 | 0 |
| S8 (1 Sep) | 0 | 2,500 | 3,000 | 560,827 | 560 | 20,877 | 3,768 | 3 |

| Statement | `offer_balance` | `offer_purchases` | `offer_paid` | `offer_interest_sum` | *offer interest* | `accrued_sum` | *accrued interest charged* | `flags` |
|---|---|---|---|---|---|---|---|---|
| O1 (1 Feb) | 30,000 | 30,000 | 0 | 0 | 0 | 690,000 | 0 | 0 |
| O2 (1 Mar) | 27,500 | 0 | 2,500 | 0 | 0 | 1,532,500 | 0 | 0 |
| O3 (1 Apr) | 25,000 | 0 | 2,500 | 0 | 0 | 2,352,500 | 0 | 0 |
| O4 (1 May) | 22,500 | 0 | 2,500 | 0 | 0 | 3,072,500 | 0 | 0 |
| O5 (1 Jun) | 20,000 | 0 | 2,500 | 0 | 0 | 3,737,500 | 0 | 0 |
| O6 (1 Jul) | 17,500 | 0 | 2,500 | 0 | 0 | 4,307,500 | 0 | 0 |
| O7 (1 Aug) | 0 | 0 | 2,500 | 0 | 0 | 4,817,500 | 4,817 | 0 |

15,000 are left on 1 August. `30,000 × 41 + 27,500 × 29 + 25,000 × 31 + 22,500 × 30 + 20,000 × 31 + 17,500 × 30 + 15,000 × 13 = 4,817,500`, `4,817,500 × 3,650 = 4,817 × 3,650,000 + 1,825,000`. S7 is `15,000 + 4,817 = 19,817` with a minimum of `19,817 = 198 × 100 + 17` and `198 + 4,817 = 5,015`. The payment that was enough in every month before is short by `5,015 - 2,500 = 2,515`, and the late fee of 3,000 follows. August: S7 is an ordinary statement now, `17,317 × 23 = 398,291`, `20,317 × 8 = 162,536`, `398,291 + 162,536 = 560,827`, 560. S8 has no offer statement beside it.

## T21: the last two cycles of deferred interest

Run: rate 3,650, `DAYS = 214` (`C = 8`). Offer: deferred, least 10,000, window 1, further 6, at 1 Jan 09:00. Purchases: 100,000 at 10 Jan 12:00; 20,000 at 5 May 12:00. Payments: 2,500 at 20 Feb 12:00, 2,500 at 20 Mar 12:00, 2,500 at 20 Apr 12:00, 2,500 at 20 May 12:00, 22,500 at 20 Jun 12:00, 70,000 at 20 Jul 12:00.

| Statement | `purchases` | `payments` | `late_fee` | `interest_sum` | *interest* | `new_balance` | `minimum_due` | `flags` |
|---|---|---|---|---|---|---|---|---|
| S1 (1 Feb) | 100,000 | 0 | 0 | 0 | 0 | 100,000 | 2,500 | 0 |
| S2 (1 Mar) | 0 | 2,500 | 0 | 0 | 0 | 97,500 | 2,500 | 0 |
| S3 (1 Apr) | 0 | 2,500 | 0 | 0 | 0 | 95,000 | 2,500 | 0 |
| S4 (1 May) | 0 | 2,500 | 0 | 0 | 0 | 92,500 | 2,500 | 0 |
| S5 (1 Jun) | 20,000 | 2,500 | 0 | 0 | 0 | 110,000 | 2,500 | 0 |
| S6 (1 Jul) | 0 | 22,500 | 0 | 600,000 | 600 | 88,100 | 2,500 | 2 |
| S7 (1 Aug) | 0 | 70,000 | 0 | 606,100 | 606 | 18,706 | 2,500 | 2 |

| Statement | `offer_balance` | `offer_purchases` | `offer_paid` | `offer_interest_sum` | *offer interest* | `accrued_sum` | *accrued interest charged* | `flags` |
|---|---|---|---|---|---|---|---|---|
| O1 (1 Feb) | 100,000 | 100,000 | 0 | 0 | 0 | 2,300,000 | 0 | 0 |
| O2 (1 Mar) | 97,500 | 0 | 2,500 | 0 | 0 | 5,172,500 | 0 | 0 |
| O3 (1 Apr) | 95,000 | 0 | 2,500 | 0 | 0 | 8,162,500 | 0 | 0 |
| O4 (1 May) | 92,500 | 0 | 2,500 | 0 | 0 | 10,982,500 | 0 | 0 |
| O5 (1 Jun) | 90,000 | 0 | 2,500 | 0 | 0 | 13,817,500 | 0 | 0 |
| O6 (1 Jul) | 67,500 | 0 | 22,500 | 0 | 0 | 16,247,500 | 0 | 0 |
| O7 (1 Aug) | 0 | 0 | 67,500 | 0 | 0 | 17,462,500 | 0 | 0 |

The offer ends on 1 August, so the cycles that close on 1 July and 1 August are its last two. In June all 22,500 go to the offer, in July 67,500, and only the rest to the standard part. Nothing is left of the offer, and the 17,462 of accrued interest are not charged: `17,462,500 × 3,650 = 17,462 × 3,650,000 + 1,825,000`. The standard part pays for it: June `20,000 × 23 = 460,000` and `20,000 × 7 = 140,000`, `460,000 + 140,000 = 600,000`; July `20,600 × 18 = 370,800` and `18,100 × 13 = 235,300`, `370,800 + 235,300 = 606,100`.

## T22: one cycle before the last two

Run: rate 3,650, `DAYS = 153` (`C = 6`). Offer: deferred, least 10,000, window 1, further 6, at 1 Jan 09:00. Purchases: 100,000 at 10 Jan 12:00; 20,000 at 5 Apr 12:00. Payments: 2,500 at 20 Feb 12:00, 2,500 at 20 Mar 12:00, 2,500 at 20 Apr 12:00, 22,500 at 20 May 12:00.

| Statement | `purchases` | `payments` | `late_fee` | `interest_sum` | *interest* | `new_balance` | `minimum_due` | `flags` |
|---|---|---|---|---|---|---|---|---|
| S1 (1 Feb) | 100,000 | 0 | 0 | 0 | 0 | 100,000 | 2,500 | 0 |
| S2 (1 Mar) | 0 | 2,500 | 0 | 0 | 0 | 97,500 | 2,500 | 0 |
| S3 (1 Apr) | 0 | 2,500 | 0 | 0 | 0 | 95,000 | 2,500 | 0 |
| S4 (1 May) | 20,000 | 2,500 | 0 | 0 | 0 | 112,500 | 2,500 | 0 |
| S5 (1 Jun) | 0 | 22,500 | 0 | 0 | 0 | 90,000 | 2,500 | 0 |

| Statement | `offer_balance` | `offer_purchases` | `offer_paid` | `offer_interest_sum` | *offer interest* | `accrued_sum` | *accrued interest charged* | `flags` |
|---|---|---|---|---|---|---|---|---|
| O1 (1 Feb) | 100,000 | 100,000 | 0 | 0 | 0 | 2,300,000 | 0 | 0 |
| O2 (1 Mar) | 97,500 | 0 | 2,500 | 0 | 0 | 5,172,500 | 0 | 0 |
| O3 (1 Apr) | 95,000 | 0 | 2,500 | 0 | 0 | 8,162,500 | 0 | 0 |
| O4 (1 May) | 92,500 | 0 | 2,500 | 0 | 0 | 10,982,500 | 0 | 0 |
| O5 (1 Jun) | 90,000 | 0 | 2,500 | 0 | 0 | 13,817,500 | 0 | 0 |

In the cycle that closes on 1 June the order is still the ordinary one: 2,500 to the offer, 20,000 to the standard part, which is covered. The balances of the offer are those of T21 up to this day.

## T23: a part of an offer purchase that posts in the last two cycles

Run: rate 3,650, `DAYS = 183` (`C = 7`). Offer: deferred, least 10,000, window 1, further 6, at 1 Jan 09:00. Purchases: 40,000 at 10 Jan 12:00, cleared 30,000 at 10 Jan 12:00 and 8,000 at 10 Jun 12:00; 20,000 at 5 May 12:00. Payments: 40,000 at 20 Jun 12:00.

| Statement | `purchases` | `payments` | `late_fee` | `interest_sum` | *interest* | `new_balance` | `minimum_due` | `flags` |
|---|---|---|---|---|---|---|---|---|
| S1 (1 Feb) | 30,000 | 0 | 0 | 0 | 0 | 30,000 | 2,500 | 0 |
| S2 (1 Mar) | 0 | 0 | 0 | 0 | 0 | 30,000 | 2,500 | 1 |
| S3 (1 Apr) | 0 | 0 | 0 | 0 | 0 | 30,000 | 2,500 | 1 |
| S4 (1 May) | 0 | 0 | 0 | 0 | 0 | 30,000 | 2,500 | 1 |
| S5 (1 Jun) | 20,000 | 0 | 0 | 0 | 0 | 50,000 | 2,500 | 1 |
| S6 (1 Jul) | 8,000 | 40,000 | 0 | 300,000 | 300 | 18,300 | 2,500 | 2 |

| Statement | `offer_balance` | `offer_purchases` | `offer_paid` | `offer_interest_sum` | *offer interest* | `accrued_sum` | *accrued interest charged* | `flags` |
|---|---|---|---|---|---|---|---|---|
| O1 (1 Feb) | 30,000 | 30,000 | 0 | 0 | 0 | 690,000 | 0 | 0 |
| O2 (1 Mar) | 30,000 | 0 | 0 | 0 | 0 | 1,560,000 | 0 | 0 |
| O3 (1 Apr) | 30,000 | 0 | 0 | 0 | 0 | 2,490,000 | 0 | 0 |
| O4 (1 May) | 30,000 | 0 | 0 | 0 | 0 | 3,390,000 | 0 | 0 |
| O5 (1 Jun) | 30,000 | 0 | 0 | 0 | 0 | 4,320,000 | 0 | 0 |
| O6 (1 Jul) | 8,000 | 8,000 | 30,000 | 0 | 0 | 5,036,000 | 0 | 0 |

The payment follows S5: its offer part of 30,000 first, then 10,000 of its standard part. The 8,000 that posted on 10 June are on no statement yet and are not reached. `30,000 × 152 = 4,560,000`, `38,000 × 10 = 380,000`, `8,000 × 12 = 96,000`, `4,560,000 + 380,000 + 96,000 = 5,036,000`. Standard: `10,000 × 23 + 10,000 × 7 = 300,000`.

## T24: the end of a promotional rate of 0

Run: rate 3,650, `DAYS = 245` (`C = 9`). Offer: promotional at 0, least 10,000, window 1, further 6, at 1 Jan 09:00. Purchases: 50,000 at 10 Jan 12:00; 8,000 at 5 Jun 12:00. Payments: 2,500 at 20 Feb 12:00, 2,500 at 20 Mar 12:00, 2,500 at 20 Apr 12:00, 2,500 at 20 May 12:00, 2,500 at 20 Jun 12:00, 10,500 at 20 Jul 12:00, 2,500 at 20 Aug 12:00.

| Statement | `purchases` | `payments` | `late_fee` | `interest_sum` | *interest* | `new_balance` | `minimum_due` | `flags` |
|---|---|---|---|---|---|---|---|---|
| S1 (1 Feb) | 50,000 | 0 | 0 | 0 | 0 | 50,000 | 2,500 | 0 |
| S2 (1 Mar) | 0 | 2,500 | 0 | 0 | 0 | 47,500 | 2,500 | 0 |
| S3 (1 Apr) | 0 | 2,500 | 0 | 0 | 0 | 45,000 | 2,500 | 0 |
| S4 (1 May) | 0 | 2,500 | 0 | 0 | 0 | 42,500 | 2,500 | 0 |
| S5 (1 Jun) | 0 | 2,500 | 0 | 0 | 0 | 40,000 | 2,500 | 0 |
| S6 (1 Jul) | 8,000 | 2,500 | 0 | 0 | 0 | 45,500 | 2,500 | 0 |
| S7 (1 Aug) | 0 | 10,500 | 0 | 0 | 0 | 35,000 | 2,500 | 0 |
| S8 (1 Sep) | 0 | 2,500 | 0 | 1,007,500 | 1,007 | 33,507 | 2,500 | 2 |

| Statement | `offer_balance` | `offer_purchases` | `offer_paid` | `offer_interest_sum` | *offer interest* | `accrued_sum` | *accrued interest charged* | `flags` |
|---|---|---|---|---|---|---|---|---|
| O1 (1 Feb) | 50,000 | 50,000 | 0 | 0 | 0 | 0 | 0 | 0 |
| O2 (1 Mar) | 47,500 | 0 | 2,500 | 1,377,500 | 0 | 0 | 0 | 1 |
| O3 (1 Apr) | 45,000 | 0 | 2,500 | 1,440,000 | 0 | 0 | 0 | 1 |
| O4 (1 May) | 42,500 | 0 | 2,500 | 1,320,000 | 0 | 0 | 0 | 1 |
| O5 (1 Jun) | 40,000 | 0 | 2,500 | 1,285,000 | 0 | 0 | 0 | 1 |
| O6 (1 Jul) | 37,500 | 0 | 2,500 | 1,170,000 | 0 | 0 | 0 | 1 |
| O7 (1 Aug) | 0 | 0 | 2,500 | 1,130,000 | 0 | 0 | 0 | 1 |

After the TICK at 2 Aug 00:00, LEDGER: `posted_balance` 35,000, `grace` 0.

A promotional rate has no turn: in July the 10,500 cover the standard part of 8,000, and 2,500 go to the offer. The sum is kept at a rate of 0 as well: in February `47,500 × 23 + 47,500 × 6 = 1,377,500`, in March `47,500 × 18 + 45,000 × 13 = 1,440,000`. On 1 August the 35,000 that are left join the standard balance, which has its grace: not paid in full by 24 August, they cost `32,500 × 23 + 32,500 × 8 = 1,007,500`, 1,007.

## T25: days that one late step closes

Run: rate 3,650, `DAYS = 32` (`C = 2`). Offer: deferred, least 10,000, window 1, further 6, at 1 Jan 09:00. Purchases: 10,000 at 10 Jan 12:00; 5,000 at 16 Jan 12:00. Payments: 12,000 at 15 Jan 12:00. No TICK after 13 Jan 00:00 and before 17 Jan 01:00, and one then.

| Statement | `purchases` | `payments` | `late_fee` | `interest_sum` | *interest* | `new_balance` | `minimum_due` | `flags` |
|---|---|---|---|---|---|---|---|---|
| S1 (1 Feb) | 15,000 | 12,000 | 0 | 0 | 0 | 3,000 | 2,500 | 0 |

| Statement | `offer_balance` | `offer_purchases` | `offer_paid` | `offer_interest_sum` | *offer interest* | `accrued_sum` | *accrued interest charged* | `flags` |
|---|---|---|---|---|---|---|---|---|
| O1 (1 Feb) | 3,000 | 10,000 | 7,000 | 0 | 0 | 78,000 | 0 | 0 |

After the TICK at 17 Jan 01:00, OFFER: `offer_balance` 3,000, `accrued_sum` 30,000.

The step of 17 January 01:00 closes the 13th to the 16th. The payment meets the new standard purchase first, `12,000 - 5,000 = 7,000`, and leaves `10,000 - 7,000 = 3,000` of the offer. On those four days the purchase of the 16th is not owed, and without it the account owes nothing: `3,000 - 5,000 = -2,000`. The standard side is 5,000 below 0, which counts against the offer, so nothing accrues. `10,000 × 3 + 3,000 × 16 = 78,000`.

## T26: a step that closes the last day of the offer late

Run: rate 3,650, `DAYS = 245` (`C = 9`). Offer: deferred, least 10,000, window 1, further 6, at 1 Jan 09:00. Purchases: 12,000 at 10 Jan 12:00, cleared 10,000 at 11 Jan 12:00 and 2,000 at 3 Aug 12:00; 5,000 at 5 Jun 12:00. Payments: 10,000 at 20 Feb 12:00. No TICK after 1 Aug 00:00 and before 4 Aug 00:00.

| Statement | `purchases` | `payments` | `late_fee` | `interest_sum` | *interest* | `new_balance` | `minimum_due` | `flags` |
|---|---|---|---|---|---|---|---|---|
| S1 (1 Feb) | 10,000 | 0 | 0 | 0 | 0 | 10,000 | 2,500 | 0 |
| S2 (1 Mar) | 0 | 10,000 | 0 | 0 | 0 | 0 | 0 | 0 |
| S3 (1 Apr) | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 |
| S4 (1 May) | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 |
| S5 (1 Jun) | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 |
| S6 (1 Jul) | 5,000 | 0 | 0 | 0 | 0 | 5,000 | 2,500 | 0 |
| S7 (1 Aug, cut 4 Aug) | 2,000 | 0 | 0 | 155,000 | 155 | 7,555 | 2,500 | 3 |
| S8 (1 Sep) | 0 | 0 | 0 | 232,205 | 232 | 7,787 | 2,500 | 0 |

| Statement | `offer_balance` | `offer_purchases` | `offer_paid` | `offer_interest_sum` | *offer interest* | `accrued_sum` | *accrued interest charged* | `flags` |
|---|---|---|---|---|---|---|---|---|
| O1 (1 Feb) | 10,000 | 10,000 | 0 | 0 | 0 | 220,000 | 0 | 0 |
| O2 (1 Mar) | 0 | 0 | 10,000 | 0 | 0 | 400,000 | 0 | 0 |
| O3 (1 Apr) | 0 | 0 | 0 | 0 | 0 | 400,000 | 0 | 0 |
| O4 (1 May) | 0 | 0 | 0 | 0 | 0 | 400,000 | 0 | 0 |
| O5 (1 Jun) | 0 | 0 | 0 | 0 | 0 | 400,000 | 0 | 0 |
| O6 (1 Jul) | 0 | 0 | 0 | 0 | 0 | 400,000 | 0 | 0 |
| O7 (1 Aug) | 0 | 2,000 | 0 | 0 | 0 | 400,000 | 400 | 0 |

S7 is cut on 4 August and so due on 24 September. The 2,000 that posted on 3 August are on it, as every purchase is that posts before a late cut, and they are left of the offer when it ends, so the accrued interest of `10,000 × 40 = 400,000` is charged: 400. They are owed from the day that the step ends: on 2 August `7,555 - 2,000 = 5,555`, then `7,555 × 30 = 226,650`, `5,555 + 226,650 = 232,205`. July: `5,000 × 23 + 5,000 × 8 = 155,000`.

## T27: the process ends twice in a cycle

Run: rate 3,650, `DAYS = 61` (`C = 3`). Offer: promotional at 730, least 10,000, window 1, further 6, at 1 Jan 09:00. Purchases: 9,000 at 10 Jan 12:00; 60,000 at 12 Jan 12:00. Payments: 11,499 at 20 Feb 12:00. The process ends after the CHECKPOINTs of 20 Jan 00:00 and 26 Feb 00:00.

| Statement | `purchases` | `payments` | `late_fee` | `interest_sum` | *interest* | `new_balance` | `minimum_due` | `flags` |
|---|---|---|---|---|---|---|---|---|
| S1 (1 Feb) | 69,000 | 0 | 0 | 0 | 0 | 69,000 | 2,500 | 0 |
| S2 (1 Mar) | 0 | 11,499 | 0 | 29 | 0 | 57,834 | 2,500 | 2 |

| Statement | `offer_balance` | `offer_purchases` | `offer_paid` | `offer_interest_sum` | *offer interest* | `accrued_sum` | *accrued interest charged* | `flags` |
|---|---|---|---|---|---|---|---|---|
| O1 (1 Feb) | 60,000 | 60,000 | 0 | 0 | 0 | 0 | 0 | 0 |
| O2 (1 Mar) | 57,833 | 0 | 2,500 | 1,667,500 | 333 | 0 | 0 | 1 |

The run of T2. On 26 February the sum, the mark of grace and the balance of the offer are in the OFFER slot, and the restarted process adds to them.

## T28: the process ends while interest accrues

Run: rate 3,650, `DAYS = 32` (`C = 2`). Offer: deferred, least 10,000, window 1, further 6, at 1 Jan 09:00. Purchases: 20,000 at 10 Jan 12:00. Payments: none. The process ends after the CHECKPOINTs of 15 Jan 00:00 and 20 Jan 00:00.

| Statement | `purchases` | `payments` | `late_fee` | `interest_sum` | *interest* | `new_balance` | `minimum_due` | `flags` |
|---|---|---|---|---|---|---|---|---|
| S1 (1 Feb) | 20,000 | 0 | 0 | 0 | 0 | 20,000 | 2,500 | 0 |

| Statement | `offer_balance` | `offer_purchases` | `offer_paid` | `offer_interest_sum` | *offer interest* | `accrued_sum` | *accrued interest charged* | `flags` |
|---|---|---|---|---|---|---|---|---|
| O1 (1 Feb) | 20,000 | 20,000 | 0 | 0 | 0 | 460,000 | 0 | 0 |

After the TICK at 20 Jan 00:00, OFFER: `accrued_sum` 200,000.

`20,000 × 10 = 200,000` for 10 to 19 January, `20,000 × 23 = 460,000` at the close.

## T29: no offer

Run: rate 3,650, `DAYS = 61` (`C = 3`). No offer. Purchases: 9,000 at 10 Jan 12:00; 60,000 at 12 Jan 12:00. Payments: 2,500 at 20 Feb 12:00.

| Statement | `purchases` | `payments` | `late_fee` | `interest_sum` | *interest* | `new_balance` | `minimum_due` | `flags` |
|---|---|---|---|---|---|---|---|---|
| S1 (1 Feb) | 69,000 | 0 | 0 | 0 | 0 | 69,000 | 2,500 | 0 |
| S2 (1 Mar) | 0 | 2,500 | 0 | 1,928,500 | 1,928 | 68,428 | 2,612 | 2 |

One balance and one rate: the unpaid 66,500 cost `66,500 × 23 = 1,529,500` and `66,500 × 6 = 399,000`, `1,529,500 + 399,000 = 1,928,500`. At version 15 the same records, without the last run parameter, leave the same slots, and here every slot behind them is zero.

## T30: how a payment is divided

`S` and `O` are the standard and the offer part of the last statement, `m` its minimum, `P` the payments of the cycle so far, at most `S + O`. *Last two* are the last two cycles of deferred interest.

| Cycle | `P` | `S` | `O` | `m` | To the standard part | To the offer part |
|---|---|---|---|---|---|---|
| ordinary | 2,500 | 20,000 | 50,000 | 2,500 | 0 | 2,500 |
| ordinary | 2,501 | 20,000 | 50,000 | 2,500 | 1 | 2,500 |
| ordinary | 22,500 | 20,000 | 50,000 | 2,500 | 20,000 | 2,500 |
| ordinary | 22,501 | 20,000 | 50,000 | 2,500 | 20,000 | 2,501 |
| last two | 22,501 | 20,000 | 50,000 | 2,500 | 0 | 22,501 |
| last two | 50,001 | 20,000 | 50,000 | 2,500 | 1 | 50,000 |
| ordinary | 2,500 | 20,000 | 1,500 | 2,500 | 1,000 | 1,500 |
| last two | 2,500 | 20,000 | 1,500 | 2,500 | 1,000 | 1,500 |
| ordinary | 10,000 | 0 | 80,000 | 2,500 | 0 | 10,000 |
| ordinary | 1,000 | 20,000 | 50,000 | 2,500 | 0 | 1,000 |
| ordinary | 25,000 | 20,000 | 50,000 | 2,500 | 20,000 | 5,000 |
| ordinary | 11,000 | 20,000 | 50,000 | 2,500 | 8,500 | 2,500 |
| ordinary | 5,000 | 30,000 | 0 | 2,500 | 5,000 | 0 |
| last two | 40,000 | 20,000 | 30,000 | 2,500 | 10,000 | 30,000 |

A payment that brings the cycle from `P` to `P'` gets the difference of the two rows: from 1,000 to 11,000, 10,000 are paid, of which `2,500 - 1,000 = 1,500` go to the offer part and 8,500 to the standard part.

## T31: what becomes of an offer

Each row is a run of 60 days in which account 0 has the standard rate 3,650. Every offer has least amount 10,000, window 1 and further 6 cycles. The last five columns are the OFFER slot at the end.

| Opened | Cycle day | Offers | `state` | `offer_kind` | `first_day` | `last_day` | `end_day` |
|---|---|---|---|---|---|---|---|
| 31 Dec 23:00 | 1 | promotional at 730, 1 Jan 09:00 | 1 | 1 | 2 Jan | 1 Feb | 1 Aug |
| 31 Dec 23:00 | 1 | promotional at 730, 2 Jan 00:00 | 1 | 1 | 2 Feb | 1 Mar | 1 Sep |
| 31 Dec 23:00 | 15 | promotional at 730, 15 Jan 23:59:59 | 1 | 1 | 16 Jan | 15 Feb | 15 Aug |
| 31 Dec 23:00 | 15 | promotional at 730, 16 Jan 00:00 | 1 | 1 | 16 Feb | 15 Mar | 15 Sep |
| 31 Dec 23:00 | 28 | promotional at 730, 30 Jan 12:00 | 1 | 1 | 29 Feb | 28 Mar | 28 Sep |
| 31 Dec 23:00 | 1 | promotional at 3,649, 1 Jan 09:00 | 1 | 1 | 2 Jan | 1 Feb | 1 Aug |
| 31 Dec 23:00 | 1 | promotional at 3,650, 1 Jan 09:00 | 4 | 1 | 0 | 0 | 0 |
| 5 Jan 12:00 | 1 | promotional at 730, 3 Jan 09:00 | 3 | 1 | 0 | 0 | 0 |
| 5 Jan 12:00 | 1 | promotional at 730, 5 Jan 11:00 | 1 | 1 | 2 Feb | 1 Mar | 1 Sep |
| 5 Jan 12:00 | 1 | promotional at 730, 3 Jan 09:00; deferred, 6 Jan 09:00 | 3 | 1 | 0 | 0 | 0 |
| 31 Dec 23:00 | 1 | promotional at 3,650, 1 Jan 09:00; deferred, 3 Jan 09:00 | 4 | 1 | 0 | 0 | 0 |
| 31 Dec 23:00 | 1 | deferred, 1 Jan 09:00; promotional at 730, 3 Jan 09:00 | 1 | 2 | 2 Jan | 1 Feb | 1 Aug |

The first offer that is received counts, whatever becomes of it. An offer is judged at the first step after it, where the opening of the same window has been applied.

## T32: which offers are accepted

The record is `RATE_OFFER` for account 0 with `domain_id` 177, `account_slot` 1, `offer_kind` 1, `window_cycles` 1, `rate` 730, `further_cycles` 6 and `primary_value` 10,000, in a run of 32 days with `C = 2`, whose OFFER slots are 177 and 178, OFFER_STATEMENT slots 179 to 182 and `slot_count` 183. Each row changes what it names.

| Change | Result |
|---|---|
| none | accepted |
| `primary_value` 1 | accepted |
| `primary_value` 0 | `dlq_reason` 11, `dlq_op_index` 0 |
| `primary_value` 99,999,999 | accepted |
| `primary_value` 100,000,000 | `dlq_reason` 11, `dlq_op_index` 0 |
| `secondary_value` 1 | `dlq_reason` 11, `dlq_op_index` 0 |
| `offer_kind` 0 | `dlq_reason` 11, `dlq_op_index` 0 |
| `offer_kind` 3 | `dlq_reason` 11, `dlq_op_index` 0 |
| `offer_kind` 2 | `dlq_reason` 11, `dlq_op_index` 0 |
| `offer_kind` 2, `rate` 0 | accepted |
| `rate` 0 | accepted |
| `rate` 10,000 | accepted |
| `rate` 10,001 | `dlq_reason` 11, `dlq_op_index` 0 |
| `window_cycles` 0 | `dlq_reason` 11, `dlq_op_index` 0 |
| `window_cycles` 12 | accepted |
| `window_cycles` 13 | `dlq_reason` 11, `dlq_op_index` 0 |
| `further_cycles` 5 | `dlq_reason` 11, `dlq_op_index` 0 |
| `further_cycles` 36 | accepted |
| `further_cycles` 37 | `dlq_reason` 11, `dlq_op_index` 0 |
| `byte` 73 | `dlq_reason` 11, `dlq_op_index` 0 |
| `byte` 127 | `dlq_reason` 11, `dlq_op_index` 0 |
| `account_slot` 2 | `dlq_reason` 11, `dlq_op_index` 0 |
| `account_slot` 2, `domain_id` 178 | accepted |
| `account_slot` 3, `domain_id` 179 | `dlq_reason` 11, `dlq_op_index` 0 |
| `account_slot` 0, `domain_id` 176 | `dlq_reason` 11, `dlq_op_index` 0 |
| `domain_id` 182 | `dlq_reason` 11, `dlq_op_index` 0 |
| `domain_id` 183 | `dlq_reason` 8, `dlq_op_index` 255 |
| `timestamp_ns` `START_NS` | accepted |
| `timestamp_ns` `END_NS` | `dlq_reason` 11, `dlq_op_index` 0 |
| no CRC in the record | `dlq_reason` 11, `dlq_op_index` 0 |
| `OFFERS = 0` | `dlq_reason` 8, `dlq_op_index` 255 |
| `OFFERS = 0`, `domain_id` 176 | `dlq_reason` 11, `dlq_op_index` 0 |
| `R = 8` | `dlq_reason` 8, `dlq_op_index` 255 |

`byte` names a payload byte of the record that is set to 1.

## T33: statements as text

The columns are the figures of `second-rate-design.md` §8, in its order. A dash is a figure that is not shown.

| Statement | Rate | Sum | Interest | Year to date | Pay by | Pay | Offer | Offer rate | Offer balance | Purchases | Paid | Offer sum or accrued | Offer interest or charged | Pay all by, or last notice | Ends |
|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|
| S1 of T1 | 36.50% | 0 | 0 | 0 | 2028-02-24 | 11,500 | promotional | 7.30% | 60,000 | 60,000 | 0 | 0 | 0 | 2028-02-24 | 2028-08-01 |
| S2 of T1 | 36.50% | 0 | 0 | 333 | — | — | promotional | 7.30% | 57,833 | 0 | 2,500 | 1,667,500 | 333 | — | 2028-08-01 |
| S2 of T2 | 36.50% | 29 | 0 | 333 | none | — | promotional | 7.30% | 57,833 | 0 | 2,500 | 1,667,500 | 333 | — | 2028-08-01 |
| S4 of T21 | 36.50% | 0 | 0 | 0 | — | — | deferred | — | 92,500 | 0 | 2,500 | 10,982 | 0 | no | 2028-08-01 |
| S5 of T21 | 36.50% | 0 | 0 | 0 | 2028-06-24 | 110,000 | deferred | — | 90,000 | 0 | 2,500 | 13,817 | 0 | yes | 2028-08-01 |
| S6 of T21 | 36.50% | 600,000 | 600 | 600 | none | — | deferred | — | 67,500 | 0 | 22,500 | 16,247 | 0 | yes | 2028-08-01 |
| S7 of T17 | 36.50% | 0 | 0 | 13,940 | 2028-08-24 | 13,941 | deferred | — | 0 | 0 | 19,999 | 0 | 13,940 | no | 2028-08-01 |
| S8 of T20 | 36.50% | 560,827 | 560 | 5,377 | none | — | — | — | — | — | — | — | — | — | — |
| S6 of T36 | 36.50% | 0 | 0 | 0 | — | — | deferred | — | 0 | 0 | 0 | 1,230 | 0 | no | 2028-08-01 |
| S2 of T37 | 36.50% | 75,000 | 75 | 420 | none | — | promotional | 7.30% | 57,845 | 0 | 2,500 | 1,725,000 | 345 | — | 2029-05-01 |
| S3 of T37 | 36.50% | 79,825 | 79 | 437 | 2029-01-24 | 5,154 | promotional | 7.30% | 58,203 | 0 | 0 | 1,793,195 | 358 | 2029-01-24 | 2029-05-01 |

## T34: an offer as bytes

The offer of T1 in a run with `C = 2`, stamped 1 January 2028 09:00 UTC (`1,830,330,000,000,000,000`), with `sequence_id` 1:

```
010000000000000000a0bdff6fa36619   0..15
b1000000100001a01027000000000000   16..31
0000000000000000df5553aa01000000   32..47
00000000000000000000000000000000   48..63
010000000101da020600000000000000   64..79
00000000000000000000000000000000   80..95, and the same to 127
```

`record_crc32 = 0xaa5355df`. Bytes 16 to 19 are the OFFER slot 177, 20 and 21 the record kind 16. From byte 64 on: `account_slot` 1, `offer_kind` 1, `window_cycles` 1, `rate` 730 (`da02`), `further_cycles` 6.

## T35: a credit too small for new debits of both balances

Run: rate 3,650, `DAYS = 92` (`C = 4`). Offer: promotional at 730, least 10,000, window 3, further 6, at 1 Jan 09:00. Purchases: 9,000 at 10 Jan 12:00; 60,000 at 12 Jan 12:00; 5,000 at 10 Mar 11:00; 10,000 at 10 Mar 12:00. Payments: 75,000 at 20 Feb 12:00.

| Statement | `purchases` | `payments` | `late_fee` | `interest_sum` | *interest* | `new_balance` | `minimum_due` | `flags` |
|---|---|---|---|---|---|---|---|---|
| S1 (1 Feb) | 69,000 | 0 | 0 | 0 | 0 | 69,000 | 2,500 | 0 |
| S2 (1 Mar) | 0 | 75,000 | 0 | 0 | 0 | −6,000 | 0 | 0 |
| S3 (1 Apr) | 15,000 | 0 | 0 | 0 | 0 | 9,000 | 2,500 | 0 |

| Statement | `offer_balance` | `offer_purchases` | `offer_paid` | `offer_interest_sum` | *offer interest* | `accrued_sum` | *accrued interest charged* | `flags` |
|---|---|---|---|---|---|---|---|---|
| O1 (1 Feb) | 60,000 | 60,000 | 0 | 0 | 0 | 0 | 0 | 0 |
| O2 (1 Mar) | 0 | 0 | 60,000 | 0 | 0 | 0 | 0 | 0 |
| O3 (1 Apr) | 9,000 | 10,000 | 1,000 | 0 | 0 | 0 | 0 | 0 |

After the TICK at 21 Feb 00:00, OFFER: `offer_balance` 0.

After the TICK at 11 Mar 00:00, OFFER: `offer_balance` 9,000, `offer_purchases` 10,000.

After the TICK at 11 Mar 00:00, LEDGER: `posted_balance` 9,000, `cycle_purchases` 15,000.

`75,000 - 69,000 = 6,000` are a credit. On 10 March one step posts 5,000 to the standard balance and 10,000 to the offer. The credit takes the dearer debit first: `6,000 - 5,000 = 1,000` are left for the offer, `10,000 - 1,000 = 9,000`. With the offer first the statement would owe the same 9,000, but 5,000 of it at the standard rate.

## T36: the same in the last two cycles

Run: rate 3,650, `DAYS = 214` (`C = 8`). Offer: deferred, least 10,000, window 1, further 6, at 1 Jan 09:00. Purchases: 30,000 at 10 Jan 12:00; 12,000 at 12 Jan 12:00, cleared 14 Jul 12:00; 5,000 at 14 Jul 11:00. Payments: 36,000 at 20 Feb 12:00, 6,000 at 29 Jul 12:00.

| Statement | `purchases` | `payments` | `late_fee` | `interest_sum` | *interest* | `new_balance` | `minimum_due` | `flags` |
|---|---|---|---|---|---|---|---|---|
| S1 (1 Feb) | 30,000 | 0 | 0 | 0 | 0 | 30,000 | 2,500 | 0 |
| S2 (1 Mar) | 0 | 36,000 | 0 | 0 | 0 | −6,000 | 0 | 0 |
| S3 (1 Apr) | 0 | 0 | 0 | 0 | 0 | −6,000 | 0 | 0 |
| S4 (1 May) | 0 | 0 | 0 | 0 | 0 | −6,000 | 0 | 0 |
| S5 (1 Jun) | 0 | 0 | 0 | 0 | 0 | −6,000 | 0 | 0 |
| S6 (1 Jul) | 0 | 0 | 0 | 0 | 0 | −6,000 | 0 | 0 |
| S7 (1 Aug) | 17,000 | 6,000 | 0 | 0 | 0 | 5,000 | 2,500 | 0 |

| Statement | `offer_balance` | `offer_purchases` | `offer_paid` | `offer_interest_sum` | *offer interest* | `accrued_sum` | *accrued interest charged* | `flags` |
|---|---|---|---|---|---|---|---|---|
| O1 (1 Feb) | 30,000 | 30,000 | 0 | 0 | 0 | 690,000 | 0 | 0 |
| O2 (1 Mar) | 0 | 0 | 30,000 | 0 | 0 | 1,230,000 | 0 | 0 |
| O3 (1 Apr) | 0 | 0 | 0 | 0 | 0 | 1,230,000 | 0 | 0 |
| O4 (1 May) | 0 | 0 | 0 | 0 | 0 | 1,230,000 | 0 | 0 |
| O5 (1 Jun) | 0 | 0 | 0 | 0 | 0 | 1,230,000 | 0 | 0 |
| O6 (1 Jul) | 0 | 0 | 0 | 0 | 0 | 1,230,000 | 0 | 0 |
| O7 (1 Aug) | 0 | 12,000 | 12,000 | 0 | 0 | 1,320,000 | 0 | 0 |

After the TICK at 15 Jul 00:00, OFFER: `offer_balance` 6,000, `offer_purchases` 12,000, `accrued_sum` 1,236,000.

After the TICK at 15 Jul 00:00, LEDGER: `posted_balance` 11,000.

After the TICK at 30 Jul 00:00, OFFER: `offer_balance` 0, `accrued_sum` 1,320,000.

After the TICK at 30 Jul 00:00, LEDGER: `posted_balance` 5,000.

The 30,000 are repaid in February, `36,000 - 30,000 = 6,000` stay as a credit, and `30,000 × 23 + 30,000 × 18 = 1,230,000` have accrued. On 14 July, in the last cycle of the offer, one step posts 12,000 to the offer, whose hold had expired, and 5,000 to the standard balance. The credit takes the offer's debit first: `12,000 - 6,000 = 6,000`. The statement of 1 July asks for nothing, so the payment of 29 July meets the new debits, the offer's first again, and nothing is left on the last day. `6,000 × 15 = 90,000` accrued in July, and `1,230,000 + 90,000 = 1,320,000` are not charged.

With the standard debit first `12,000 - 1,000 = 11,000` of the offer would be left, and `11,000 - 6,000 = 5,000` after the payment. `11,000 × 15 + 5,000 × 4 = 185,000`, `1,230,000 + 185,000 = 1,415,000`, and `1,415,000 × 3,650 = 1,415 × 3,650,000` would be charged.

## T37: the interest of a calendar year, and a statement cut in the next

Run: rate 3,650, `START_DAY = 21,458` (1 October 2028), `DAYS = 93` (`C = 4`). Offer: promotional at 730, least 10,000, window 1, further 6, at 1 Oct 09:00. Purchases: 9,000 at 10 Oct 12:00; 60,000 at 12 Oct 12:00. Payments: 9,000 at 20 Nov 12:00. No TICK after 1 Dec 00:00 and before 2 Jan 00:00.

| Statement | `purchases` | `payments` | `late_fee` | `interest_sum` | *interest* | `new_balance` | `minimum_due` | `flags` |
|---|---|---|---|---|---|---|---|---|
| S1 (1 Nov) | 69,000 | 0 | 0 | 0 | 0 | 69,000 | 2,500 | 0 |
| S2 (1 Dec, cut 2 Jan) | 0 | 9,000 | 0 | 75,000 | 75 | 60,420 | 2,500 | 2 |
| S3 (1 Jan) | 0 | 0 | 0 | 79,825 | 79 | 60,857 | 2,500 | 0 |

| Statement | `offer_balance` | `offer_purchases` | `offer_paid` | `offer_interest_sum` | *offer interest* | `accrued_sum` | *accrued interest charged* | `flags` |
|---|---|---|---|---|---|---|---|---|
| O1 (1 Nov) | 60,000 | 60,000 | 0 | 0 | 0 | 0 | 0 | 0 |
| O2 (1 Dec) | 57,845 | 0 | 2,500 | 1,725,000 | 345 | 0 | 0 | 1 |
| O3 (1 Jan) | 58,203 | 0 | 0 | 1,793,195 | 358 | 0 | 0 | 0 |

The purchases and the payment of T3, nine months later. The standard part lacks 2,500 on 24 November: `2,500 × 23 + 2,500 × 7 = 75,000`; the offer has `57,500 × 23 + 57,500 × 7 = 1,725,000`, `1,725,000 × 730 = 345 × 3,650,000`. S2 is `2,500 + 57,500 + 75 + 345 = 60,420`. The TICK of 2 January cuts S2 and S3. December is charged from its first day: `2,575 × 31 = 79,825`, `79,825 × 3,650 = 79 × 3,650,000 + 3,011,250`, and `57,845 × 31 = 1,793,195`, `1,793,195 × 730 = 358 × 3,650,000 + 2,332,350`. S3 is `60,420 + 79 + 358 = 60,857`. No due day lies between the two cuts, so nothing was missed.

S2 closed in 2028 and its interest, `75 + 345 = 420`, is of that year, although it is cut in 2029. The total of S3 starts anew: `79 + 358 = 437` (T33).

## T38: a declined purchase that is cleared

Run: rate 3,650, `DAYS = 32` (`C = 2`). Offer: promotional at 730, least 10,000, window 1, further 6, at 1 Jan 09:00. Purchases: 1,200,000 at 1 Jan 12:00, cleared 12,000 at 5 Jan 12:00; 1,200,000 at 10 Jan 12:00, cleared 9,000 at 11 Jan 12:00; 1,200,000 at 12 Jan 12:00, cleared 10,000 at 13 Jan 12:00. Payments: none.

| Statement | `purchases` | `payments` | `late_fee` | `interest_sum` | *interest* | `new_balance` | `minimum_due` | `flags` |
|---|---|---|---|---|---|---|---|---|
| S1 (1 Feb) | 31,000 | 0 | 0 | 0 | 0 | 31,000 | 2,500 | 0 |

| Statement | `offer_balance` | `offer_purchases` | `offer_paid` | `offer_interest_sum` | *offer interest* | `accrued_sum` | *accrued interest charged* | `flags` |
|---|---|---|---|---|---|---|---|---|
| O1 (1 Feb) | 22,000 | 22,000 | 0 | 0 | 0 | 0 | 0 | 0 |

After the TICK at 2 Feb 00:00, approval 0: `flags` 17, `posted` 12,000, `response` 2.

After the TICK at 2 Feb 00:00, approval 1: `flags` 1, `posted` 9,000, `response` 2.

After the TICK at 2 Feb 00:00, approval 2: `flags` 17, `posted` 10,000, `response` 2.

Each request is above the credit limit and declined, and is cleared all the same. A declined request decides nothing: the clearing does, by its day and its amount. Approval 0 is in the offer although it was requested before the window, approval 1 is not although 1,200,000 were asked for, and approval 2 is. `12,000 + 10,000 = 22,000`.
