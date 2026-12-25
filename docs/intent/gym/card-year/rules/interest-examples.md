Provisional: built on the draft's recommended option. Julian has not ruled.

# rules — Interest, Rules Version 4: Worked Examples

Every value follows from `interest-specs.md` and `rules-specs.md`. Amounts are cents.

## 1. Conventions

Every case is a run of its own with `R = 4`, `A = 2`, `N = 4`, `I = 4`. Unless a case says otherwise:

- `START_DAY = 21,184` (1 January 2028), `LATE_FEE_FIRST = 0` and `LATE_FEE_REPEAT = 0`, so that only interest is added. "Late fees 3,000 and 4,100" sets the two.
- TICKs are hourly from `START_NS` to `END_NS`, with a CHECKPOINT after each one at 00:00. All times are UTC.
- Account 0 is opened at 23:00 on the day before the range, with limit 1,000,000, cycle day 1 and the *rate* the case names, in hundredths of a percent: 3,650 is 36.50%, at which 1,000 cent-days cost one cent.
- "Purchase `x` cleared at `t`" is a request for `x` (`AUTH_DECIDE`, `AUTH_RECORD`, issuer 1) at the start of the window that contains `t` and its `CLEARING` for `x` at `t`. Requests take the numbers 0, 1, 2, … in stream order. Payments go to account 0 and take the numbers 0, 1, 2, … in stream order. A record stamped at the time of a TICK stands after it.
- Account 1 is not opened.

"S`c`" is `statement(0, c)`. In the tables, *interest* is not a field: it is `interest_sum × rate / 3,650,000`, truncated. `flags` is `PAST_DUE` + 2 × `NO_GRACE`. `previous_balance` is the `new_balance` of the row above, 0 on S0. `closing_day` is the day named, `cut_day` the day after it unless the row names another. `status` is 1 and `cycle_index` is `c`.

## 2. Grace: kept, lost, and lost in part

**E1, nothing paid.** Rate 3,650, `DAYS = 60` (`C = 2`). Purchases: 30,000 cleared 1 Jan 15:15. Payments: none.

| Statement | `purchases` | `payments` | `late_fee` | `interest_sum` | *interest* | `new_balance` | `minimum_due` | `flags` | `due_day` |
|---|---|---|---|---|---|---|---|---|---|
| S0 (closes 1 Jan) | 30,000 | 0 | 0 | 0 | 0 | 30,000 | 2,500 | 0 | 21,207 (24 Jan) |
| S1 (closes 1 Feb) | 0 | 0 | 0 | 930,000 | 930 | 30,930 | 2,500 | 3 | 21,238 (24 Feb) |

After the TICK at 24 Jan 00:00, LEDGER: `posted_balance` 30,000, `cycle_purchases` 0, `cycle_payments` 0, `past_due` 0, `cycle_late_fee` 0, `interest_sum` 0, `grace` 0, `cycles_closed` 1.

After the TICK at 25 Jan 00:00, LEDGER: `posted_balance` 30,000, `cycle_purchases` 0, `cycle_payments` 0, `past_due` 1, `cycle_late_fee` 0, `interest_sum` 690,000, `grace` 2, `cycles_closed` 1.

After the TICK at 26 Jan 00:00, LEDGER: `posted_balance` 30,000, `cycle_purchases` 0, `cycle_payments` 0, `past_due` 1, `cycle_late_fee` 0, `interest_sum` 720,000, `grace` 2, `cycles_closed` 1.

After the TICK at 2 Feb 00:00, LEDGER: `posted_balance` 30,930, `cycle_purchases` 0, `cycle_payments` 0, `past_due` 0, `cycle_late_fee` 0, `interest_sum` 0, `grace` 1, `cycles_closed` 2.

Shows: the whole balance on each of the 31 days from the cut to the close: 30,000 × 31. 23 days (2 to 24 January) are added at once at the due test, 8 days one by one.

**E2, paid in full in the last window of the due day.** Rate 3,650, `DAYS = 60` (`C = 2`). Purchases: 30,000 cleared 1 Jan 15:15. Payments: 30,000 at 24 Jan 23:59:59.

| Statement | `purchases` | `payments` | `late_fee` | `interest_sum` | *interest* | `new_balance` | `minimum_due` | `flags` | `due_day` |
|---|---|---|---|---|---|---|---|---|---|
| S0 (closes 1 Jan) | 30,000 | 0 | 0 | 0 | 0 | 30,000 | 2,500 | 0 | 21,207 (24 Jan) |
| S1 (closes 1 Feb) | 0 | 30,000 | 0 | 0 | 0 | 0 | 0 | 0 | 21,238 (24 Feb) |

After the TICK at 25 Jan 00:00, LEDGER: `posted_balance` 0, `cycle_purchases` 0, `cycle_payments` 30,000, `past_due` 0, `cycle_late_fee` 0, `interest_sum` 0, `grace` 0, `cycles_closed` 1.

Shows: grace is kept; no interest.

**E3, the same payment one second later.** Rate 3,650, `DAYS = 60` (`C = 2`). Purchases: 30,000 cleared 1 Jan 15:15. Payments: 30,000 at 25 Jan 00:00.

| Statement | `purchases` | `payments` | `late_fee` | `interest_sum` | *interest* | `new_balance` | `minimum_due` | `flags` | `due_day` |
|---|---|---|---|---|---|---|---|---|---|
| S0 (closes 1 Jan) | 30,000 | 0 | 0 | 0 | 0 | 30,000 | 2,500 | 0 | 21,207 (24 Jan) |
| S1 (closes 1 Feb) | 0 | 30,000 | 0 | 690,000 | 690 | 690 | 690 | 3 | 21,238 (24 Feb) |

After the TICK at 25 Jan 00:00, LEDGER: `posted_balance` 30,000, `cycle_purchases` 0, `cycle_payments` 0, `past_due` 1, `cycle_late_fee` 0, `interest_sum` 690,000, `grace` 2, `cycles_closed` 1.

After the TICK at 26 Jan 00:00, LEDGER: `posted_balance` 0, `cycle_purchases` 0, `cycle_payments` 30,000, `past_due` 1, `cycle_late_fee` 0, `interest_sum` 690,000, `grace` 2, `cycles_closed` 1.

Shows: grace is lost: 30,000 × 23 days up to and including the due day. On 25 January the payment is credited and the account owes nothing.

**E4, one cent short.** Rate 3,650, `DAYS = 60` (`C = 2`). Purchases: 30,000 cleared 1 Jan 15:15. Payments: 29,999 at 24 Jan 12:00.

| Statement | `purchases` | `payments` | `late_fee` | `interest_sum` | *interest* | `new_balance` | `minimum_due` | `flags` | `due_day` |
|---|---|---|---|---|---|---|---|---|---|
| S0 (closes 1 Jan) | 30,000 | 0 | 0 | 0 | 0 | 30,000 | 2,500 | 0 | 21,207 (24 Jan) |
| S1 (closes 1 Feb) | 0 | 29,999 | 0 | 31 | 0 | 1 | 1 | 2 | 21,238 (24 Feb) |

Shows: one cent on 31 days. The interest truncates to 0; `interest_sum` and `flags` alone show that grace was lost.

**E5, part paid in time.** Rate 3,650, `DAYS = 60` (`C = 2`). Purchases: 30,000 cleared 1 Jan 15:15. Payments: 10,000 at 10 Jan 12:00.

| Statement | `purchases` | `payments` | `late_fee` | `interest_sum` | *interest* | `new_balance` | `minimum_due` | `flags` | `due_day` |
|---|---|---|---|---|---|---|---|---|---|
| S0 (closes 1 Jan) | 30,000 | 0 | 0 | 0 | 0 | 30,000 | 2,500 | 0 | 21,207 (24 Jan) |
| S1 (closes 1 Feb) | 0 | 10,000 | 0 | 620,000 | 620 | 20,620 | 2,500 | 2 | 21,238 (24 Feb) |

Shows: the part repaid before grace expired costs nothing on any day: 20,000 × 31. A plain sum of daily balances is 30,000 × 8 + 20,000 × 23 = 700,000 and is wrong. The minimum of 2,500 was paid, so `PAST_DUE` is 0 while `NO_GRACE` is 1.

**E6, part paid after the due day.** Rate 3,650, `DAYS = 60` (`C = 2`). Purchases: 30,000 cleared 1 Jan 15:15. Payments: 10,000 at 26 Jan 12:00.

| Statement | `purchases` | `payments` | `late_fee` | `interest_sum` | *interest* | `new_balance` | `minimum_due` | `flags` | `due_day` |
|---|---|---|---|---|---|---|---|---|---|
| S0 (closes 1 Jan) | 30,000 | 0 | 0 | 0 | 0 | 30,000 | 2,500 | 0 | 21,207 (24 Jan) |
| S1 (closes 1 Feb) | 0 | 10,000 | 0 | 860,000 | 860 | 20,860 | 2,500 | 3 | 21,238 (24 Feb) |

Shows: a payment that comes after grace expired counts only from its own day: 30,000 × 24 (2 to 25 January) + 20,000 × 7.

**E7, part paid, with a new purchase.** Rate 1,500, `DAYS = 61` (`C = 2`), `START_DAY = 21,244` (2028-03-01), cycle day 5. Purchases: 60,000 cleared 1 Mar 15:15; 15,000 cleared 15 Mar 15:15. Payments: 50,000 at 28 Mar 12:00.

| Statement | `purchases` | `payments` | `late_fee` | `interest_sum` | *interest* | `new_balance` | `minimum_due` | `flags` | `due_day` |
|---|---|---|---|---|---|---|---|---|---|
| S0 (closes 5 Mar) | 60,000 | 0 | 0 | 0 | 0 | 60,000 | 2,500 | 0 | 21,271 (28 Mar) |
| S1 (closes 5 Apr) | 15,000 | 50,000 | 0 | 640,000 | 263 | 25,263 | 2,500 | 2 | 21,302 (28 Apr) |

Shows: the pattern of comment 54(a)(1)-6.i: the unpaid 10,000 for all 31 days of the cycle (6 March to 5 April), the new purchase for the 22 days from its posting day. 310,000 + 330,000.

**E8, grace kept, new purchase not charged.** Rate 3,650, `DAYS = 60` (`C = 2`). Purchases: 30,000 cleared 1 Jan 15:15; 12,000 cleared 15 Jan 15:15. Payments: 30,000 at 20 Jan 12:00.

| Statement | `purchases` | `payments` | `late_fee` | `interest_sum` | *interest* | `new_balance` | `minimum_due` | `flags` | `due_day` |
|---|---|---|---|---|---|---|---|---|---|
| S0 (closes 1 Jan) | 30,000 | 0 | 0 | 0 | 0 | 30,000 | 2,500 | 0 | 21,207 (24 Jan) |
| S1 (closes 1 Feb) | 12,000 | 30,000 | 0 | 0 | 0 | 12,000 | 2,500 | 0 | 21,238 (24 Feb) |

After the TICK at 25 Jan 00:00, LEDGER: `posted_balance` 12,000, `cycle_purchases` 12,000, `cycle_payments` 30,000, `past_due` 0, `cycle_late_fee` 0, `interest_sum` 120,000, `grace` 0, `cycles_closed` 1.

After the TICK at 1 Feb 00:00, LEDGER: `posted_balance` 12,000, `cycle_purchases` 12,000, `cycle_payments` 30,000, `past_due` 0, `cycle_late_fee` 0, `interest_sum` 204,000, `grace` 0, `cycles_closed` 1.

After the TICK at 2 Feb 00:00, LEDGER: `posted_balance` 12,000, `cycle_purchases` 0, `cycle_payments` 0, `past_due` 0, `cycle_late_fee` 0, `interest_sum` 0, `grace` 0, `cycles_closed` 2.

Shows: a cycle that stays free adds its purchases to the running sum and drops the sum at the close.

**E9, a statement in credit.** Rate 3,650, `DAYS = 60` (`C = 2`). Purchases: 5,000 cleared 1 Jan 15:15; 4,000 cleared 20 Jan 15:15. Payments: 8,000 at 1 Jan 16:00.

| Statement | `purchases` | `payments` | `late_fee` | `interest_sum` | *interest* | `new_balance` | `minimum_due` | `flags` | `due_day` |
|---|---|---|---|---|---|---|---|---|---|
| S0 (closes 1 Jan) | 5,000 | 8,000 | 0 | 0 | 0 | −3,000 | 0 | 0 | 21,207 (24 Jan) |
| S1 (closes 1 Feb) | 4,000 | 0 | 0 | 0 | 0 | 1,000 | 1,000 | 0 | 21,238 (24 Feb) |

Shows: S0 shows a credit balance and passes the full-balance test with no payment.

## 3. A cycle that begins charged, and regaining grace

**E10, lost, then paid in full.** Rate 3,650, `DAYS = 121` (`C = 4`). Purchases: 30,000 cleared 1 Jan 15:15; 7,000 cleared 16 Feb 15:15; 9,000 cleared 5 Mar 15:15. Payments: 30,930 at 10 Feb 12:00; 7,352 at 20 Mar 12:00.

| Statement | `purchases` | `payments` | `late_fee` | `interest_sum` | *interest* | `new_balance` | `minimum_due` | `flags` | `due_day` |
|---|---|---|---|---|---|---|---|---|---|
| S0 (closes 1 Jan) | 30,000 | 0 | 0 | 0 | 0 | 30,000 | 2,500 | 0 | 21,207 (24 Jan) |
| S1 (closes 1 Feb) | 0 | 0 | 0 | 930,000 | 930 | 30,930 | 2,500 | 3 | 21,238 (24 Feb) |
| S2 (closes 1 Mar) | 7,000 | 30,930 | 0 | 352,440 | 352 | 7,352 | 2,500 | 0 | 21,267 (24 Mar) |
| S3 (closes 1 Apr) | 9,000 | 7,352 | 0 | 0 | 0 | 9,000 | 2,500 | 0 | 21,298 (24 Apr) |

After the TICK at 25 Feb 00:00, LEDGER: `posted_balance` 7,000, `cycle_purchases` 7,000, `cycle_payments` 30,930, `past_due` 0, `cycle_late_fee` 0, `interest_sum` 310,440, `grace` 1, `cycles_closed` 2.

After the TICK at 2 Mar 00:00, LEDGER: `posted_balance` 7,352, `cycle_purchases` 0, `cycle_payments` 0, `past_due` 0, `cycle_late_fee` 0, `interest_sum` 0, `grace` 0, `cycles_closed` 3.

Shows: S2 is charged from its first day although S1 is paid in full: 30,930 on the 8 days 2 to 9 February, then 7,000 on the 15 days 16 February to 1 March. S2 is paid in full with its interest, so the cycle of S3 is free, and its purchase with it.

**E11, the interest left out of the payment.** Rate 3,650, `DAYS = 91` (`C = 3`). Purchases: 30,000 cleared 1 Jan 15:15. Payments: 30,000 at 10 Feb 12:00.

| Statement | `purchases` | `payments` | `late_fee` | `interest_sum` | *interest* | `new_balance` | `minimum_due` | `flags` | `due_day` |
|---|---|---|---|---|---|---|---|---|---|
| S0 (closes 1 Jan) | 30,000 | 0 | 0 | 0 | 0 | 30,000 | 2,500 | 0 | 21,207 (24 Jan) |
| S1 (closes 1 Feb) | 0 | 0 | 0 | 930,000 | 930 | 30,930 | 2,500 | 3 | 21,238 (24 Feb) |
| S2 (closes 1 Mar) | 0 | 30,000 | 0 | 266,970 | 266 | 1,196 | 1,196 | 2 | 21,267 (24 Mar) |

Shows: S1 is paid without its interest: 30,000 instead of 30,930. Grace is not regained, and the cycle of S3 is charged too.

**E12, a credit balance in a charged cycle.** Rate 3,650, `DAYS = 91` (`C = 3`). Purchases: 30,000 cleared 1 Jan 15:15; 10,000 cleared 20 Feb 15:15. Payments: 34,930 at 10 Feb 12:00.

| Statement | `purchases` | `payments` | `late_fee` | `interest_sum` | *interest* | `new_balance` | `minimum_due` | `flags` | `due_day` |
|---|---|---|---|---|---|---|---|---|---|
| S0 (closes 1 Jan) | 30,000 | 0 | 0 | 0 | 0 | 30,000 | 2,500 | 0 | 21,207 (24 Jan) |
| S1 (closes 1 Feb) | 0 | 0 | 0 | 930,000 | 930 | 30,930 | 2,500 | 3 | 21,238 (24 Feb) |
| S2 (closes 1 Mar) | 10,000 | 34,930 | 0 | 313,440 | 313 | 6,313 | 2,500 | 0 | 21,267 (24 Mar) |

Shows: the days on which the account is in credit add 0, never a negative amount: 30,930 × 8 + 0 × 10 + 6,000 × 11.

**E13, interest on interest.** Rate 10,000, `DAYS = 121` (`C = 4`). Purchases: 30,000 cleared 1 Jan 15:15. Payments: none.

| Statement | `purchases` | `payments` | `late_fee` | `interest_sum` | *interest* | `new_balance` | `minimum_due` | `flags` | `due_day` |
|---|---|---|---|---|---|---|---|---|---|
| S0 (closes 1 Jan) | 30,000 | 0 | 0 | 0 | 0 | 30,000 | 2,500 | 0 | 21,207 (24 Jan) |
| S1 (closes 1 Feb) | 0 | 0 | 0 | 930,000 | 2,547 | 32,547 | 2,872 | 3 | 21,238 (24 Feb) |
| S2 (closes 1 Mar) | 0 | 0 | 0 | 943,863 | 2,585 | 35,132 | 2,936 | 3 | 21,267 (24 Mar) |
| S3 (closes 1 Apr) | 0 | 0 | 0 | 1,089,092 | 2,983 | 38,115 | 3,364 | 3 | 21,298 (24 Apr) |

Shows: nothing is ever paid and the rate is 100%. The interest of S1 is in the balance on which S2 is charged.

## 4. The division

**E14, 999 cent-days.** Rate 3,650, `DAYS = 60` (`C = 2`). Purchases: 30,000 cleared 1 Jan 15:15; 968 cleared 1 Feb 15:15. Payments: 29,999 at 24 Jan 12:00.

| Statement | `purchases` | `payments` | `late_fee` | `interest_sum` | *interest* | `new_balance` | `minimum_due` | `flags` | `due_day` |
|---|---|---|---|---|---|---|---|---|---|
| S0 (closes 1 Jan) | 30,000 | 0 | 0 | 0 | 0 | 30,000 | 2,500 | 0 | 21,207 (24 Jan) |
| S1 (closes 1 Feb) | 968 | 29,999 | 0 | 999 | 0 | 969 | 969 | 2 | 21,238 (24 Feb) |

Shows: 31 + 968 on the last day of the cycle. 999 × 3,650 / 3,650,000 truncates to 0.

**E15, 1,000 cent-days.** Rate 3,650, `DAYS = 60` (`C = 2`). Purchases: 30,000 cleared 1 Jan 15:15; 969 cleared 1 Feb 15:15. Payments: 29,999 at 24 Jan 12:00.

| Statement | `purchases` | `payments` | `late_fee` | `interest_sum` | *interest* | `new_balance` | `minimum_due` | `flags` | `due_day` |
|---|---|---|---|---|---|---|---|---|---|
| S0 (closes 1 Jan) | 30,000 | 0 | 0 | 0 | 0 | 30,000 | 2,500 | 0 | 21,207 (24 Jan) |
| S1 (closes 1 Feb) | 969 | 29,999 | 0 | 1,000 | 1 | 971 | 971 | 2 | 21,238 (24 Feb) |

Shows: one cent-day more is one cent. A program that forms the average first gets 1,000 / 31 = 32, then 32 × 31 = 992, and charges 0.

**E16, one division, not 31.** Rate 2,499, `DAYS = 60` (`C = 2`). Purchases: 10,000 cleared 1 Jan 15:15. Payments: none.

| Statement | `purchases` | `payments` | `late_fee` | `interest_sum` | *interest* | `new_balance` | `minimum_due` | `flags` | `due_day` |
|---|---|---|---|---|---|---|---|---|---|
| S0 (closes 1 Jan) | 10,000 | 0 | 0 | 0 | 0 | 10,000 | 2,500 | 0 | 21,207 (24 Jan) |
| S1 (closes 1 Feb) | 0 | 0 | 0 | 310,000 | 212 | 10,212 | 2,500 | 3 | 21,238 (24 Feb) |

Shows: 310,000 × 2,499 = 774,690,000, and 774,690,000 / 3,650,000 = 212.24. Truncating each day (10,000 × 2,499 / 3,650,000 = 6.84) gives 6 × 31 = 186.

**E17, the product before the division.** Rate 9,973, `DAYS = 60` (`C = 2`). Purchases: 30,000 cleared 1 Jan 15:15; 13 cleared 1 Feb 15:15. Payments: 10,000 at 20 Jan 12:00.

| Statement | `purchases` | `payments` | `late_fee` | `interest_sum` | *interest* | `new_balance` | `minimum_due` | `flags` | `due_day` |
|---|---|---|---|---|---|---|---|---|---|
| S0 (closes 1 Jan) | 30,000 | 0 | 0 | 0 | 0 | 30,000 | 2,500 | 0 | 21,207 (24 Jan) |
| S1 (closes 1 Feb) | 13 | 10,000 | 0 | 620,013 | 1,694 | 21,707 | 2,500 | 2 | 21,238 (24 Feb) |

Shows: 620,013 × 9,973 / 3,650,000 = 1,694.07. Dividing by 365 first gives 1,698, and 1,698 × 9,973 / 10,000 is 1,693.

**E18, the smallest rate.** Rate 1, `DAYS = 60` (`C = 2`). Purchases: 1,000,000 cleared 1 Jan 15:15. Payments: none.

| Statement | `purchases` | `payments` | `late_fee` | `interest_sum` | *interest* | `new_balance` | `minimum_due` | `flags` | `due_day` |
|---|---|---|---|---|---|---|---|---|---|
| S0 (closes 1 Jan) | 1,000,000 | 0 | 0 | 0 | 0 | 1,000,000 | 10,000 | 0 | 21,207 (24 Jan) |
| S1 (closes 1 Feb) | 0 | 0 | 0 | 31,000,000 | 8 | 1,000,008 | 10,008 | 3 | 21,238 (24 Feb) |

Shows: 31,000,000 / 3,650,000 = 8.49: a rate of 0.01% is a rate.

**E19, a rate of 0.** Rate 0, `DAYS = 60` (`C = 2`). Purchases: 30,000 cleared 1 Jan 15:15. Payments: none.

| Statement | `purchases` | `payments` | `late_fee` | `interest_sum` | *interest* | `new_balance` | `minimum_due` | `flags` | `due_day` |
|---|---|---|---|---|---|---|---|---|---|
| S0 (closes 1 Jan) | 30,000 | 0 | 0 | 0 | 0 | 30,000 | 2,500 | 0 | 21,207 (24 Jan) |
| S1 (closes 1 Feb) | 0 | 0 | 0 | 930,000 | 0 | 30,000 | 2,500 | 3 | 21,238 (24 Feb) |

Shows: the sum is kept and the flag is set, the interest is 0.

**E20, the highest rate.** Rate 10,000, `DAYS = 60` (`C = 2`). Purchases: 30,000 cleared 1 Jan 15:15. Payments: none.

| Statement | `purchases` | `payments` | `late_fee` | `interest_sum` | *interest* | `new_balance` | `minimum_due` | `flags` | `due_day` |
|---|---|---|---|---|---|---|---|---|---|
| S0 (closes 1 Jan) | 30,000 | 0 | 0 | 0 | 0 | 30,000 | 2,500 | 0 | 21,207 (24 Jan) |
| S1 (closes 1 Feb) | 0 | 0 | 0 | 930,000 | 2,547 | 32,547 | 2,872 | 3 | 21,238 (24 Feb) |

Shows: 31 × 30,000 × 10,000 / 3,650,000 = 2,547.94.

**E21, a cycle with 29 February.** Rate 2,499, `DAYS = 91` (`C = 3`). Purchases: 30,000 cleared 1 Jan 15:15. Payments: none.

| Statement | `purchases` | `payments` | `late_fee` | `interest_sum` | *interest* | `new_balance` | `minimum_due` | `flags` | `due_day` |
|---|---|---|---|---|---|---|---|---|---|
| S0 (closes 1 Jan) | 30,000 | 0 | 0 | 0 | 0 | 30,000 | 2,500 | 0 | 21,207 (24 Jan) |
| S1 (closes 1 Feb) | 0 | 0 | 0 | 930,000 | 636 | 30,636 | 2,500 | 3 | 21,238 (24 Feb) |
| S2 (closes 1 Mar) | 0 | 0 | 0 | 888,444 | 608 | 31,244 | 2,500 | 3 | 21,267 (24 Mar) |

Shows: the cycle of S2 has 29 days (2 February to 1 March 2028) and the divisor stays 3,650,000.

## 5. With late fees

**E22, a late fee bears interest.** Rate 2,400, `DAYS = 91` (`C = 3`), late fees 3,000 and 4,100. Purchases: 600,000 cleared 1 Jan 15:15. Payments: none.

| Statement | `purchases` | `payments` | `late_fee` | `interest_sum` | *interest* | `new_balance` | `minimum_due` | `flags` | `due_day` |
|---|---|---|---|---|---|---|---|---|---|
| S0 (closes 1 Jan) | 600,000 | 0 | 0 | 0 | 0 | 600,000 | 6,000 | 0 | 21,207 (24 Jan) |
| S1 (closes 1 Feb) | 0 | 0 | 3,000 | 18,624,000 | 12,245 | 615,245 | 21,397 | 3 | 21,238 (24 Feb) |
| S2 (closes 1 Mar) | 0 | 0 | 4,100 | 17,866,705 | 11,747 | 631,092 | 22,157 | 3 | 21,267 (24 Mar) |

After the TICK at 25 Jan 00:00, LEDGER: `posted_balance` 603,000, `cycle_purchases` 0, `cycle_payments` 0, `past_due` 1, `cycle_late_fee` 3,000, `interest_sum` 13,800,000, `grace` 2, `cycles_closed` 1.

After the TICK at 26 Jan 00:00, LEDGER: `posted_balance` 603,000, `cycle_purchases` 0, `cycle_payments` 0, `past_due` 1, `cycle_late_fee` 3,000, `interest_sum` 14,403,000, `grace` 2, `cycles_closed` 1.

Shows: the fee of 3,000 is charged at the test of 24 January and owed from 25 January: 600,000 × 31 + 3,000 × 8. The minimum of S1 is 6,152 + 3,000 + 12,245.

**E23, minimum paid, balance not.** Rate 2,400, `DAYS = 60` (`C = 2`), late fees 3,000 and 4,100. Purchases: 200,000 cleared 1 Jan 15:15. Payments: 2,500 at 20 Jan 12:00.

| Statement | `purchases` | `payments` | `late_fee` | `interest_sum` | *interest* | `new_balance` | `minimum_due` | `flags` | `due_day` |
|---|---|---|---|---|---|---|---|---|---|
| S0 (closes 1 Jan) | 200,000 | 0 | 0 | 0 | 0 | 200,000 | 2,500 | 0 | 21,207 (24 Jan) |
| S1 (closes 1 Feb) | 0 | 2,500 | 0 | 6,122,500 | 4,025 | 201,525 | 6,040 | 2 | 21,238 (24 Feb) |

Shows: no fee, no `PAST_DUE`, and interest all the same.

**E24, the full balance contains the fee and the interest.** Rate 3,650, `DAYS = 121` (`C = 4`), late fees 3,000 and 4,100. Purchases: 30,000 cleared 1 Jan 15:15. Payments: 33,450 at 20 Feb 12:00; 602 at 10 Mar 12:00.

| Statement | `purchases` | `payments` | `late_fee` | `interest_sum` | *interest* | `new_balance` | `minimum_due` | `flags` | `due_day` |
|---|---|---|---|---|---|---|---|---|---|
| S0 (closes 1 Jan) | 30,000 | 0 | 0 | 0 | 0 | 30,000 | 2,500 | 0 | 21,207 (24 Jan) |
| S1 (closes 1 Feb) | 0 | 0 | 2,500 | 950,000 | 950 | 33,450 | 3,784 | 3 | 21,238 (24 Feb) |
| S2 (closes 1 Mar) | 0 | 33,450 | 0 | 602,100 | 602 | 602 | 602 | 0 | 21,267 (24 Mar) |
| S3 (closes 1 Apr) | 0 | 602 | 0 | 0 | 0 | 0 | 0 | 0 | 21,298 (24 Apr) |

Shows: S1 is paid to the cent, fee and interest included; S2 still carries the residual interest of 2 to 19 February; S3 is free.

**E25, the year to date.** Rate 3,650, `DAYS = 123` (`C = 4`), `START_DAY = 21,458` (2028-10-01), late fees 3,000 and 4,100. Purchases: 30,000 cleared 1 Oct 15:15. Payments: none.

| Statement | `purchases` | `payments` | `late_fee` | `interest_sum` | *interest* | `new_balance` | `minimum_due` | `flags` | `due_day` |
|---|---|---|---|---|---|---|---|---|---|
| S0 (closes 1 Oct) | 30,000 | 0 | 0 | 0 | 0 | 30,000 | 2,500 | 0 | 21,481 (24 Oct) |
| S1 (closes 1 Nov) | 0 | 0 | 2,500 | 950,000 | 950 | 33,450 | 3,784 | 3 | 21,512 (24 Nov) |
| S2 (closes 1 Dec) | 0 | 0 | 3,784 | 1,029,988 | 1,029 | 38,263 | 5,195 | 3 | 21,542 (24 Dec) |
| S3 (closes 1 Jan) | 0 | 0 | 4,100 | 1,218,953 | 1,218 | 43,581 | 5,753 | 3 | 21,573 (24 Jan) |

Shows: three statements close in 2028 and one on 1 January 2029. The totals of interest for the calendar year to date are 0, 950, 1,979 and 1,218; those of fees are 0, 2,500, 6,284 and 4,100.

## 6. Days, windows and missing TICKs

**E26, a purchase in the last window of a day.** Rate 3,650, `DAYS = 91` (`C = 3`). Purchases: 30,000 cleared 1 Jan 15:15; 5,000 cleared 10 Feb 23:59:59. Payments: 30,930 at 5 Feb 12:00.

| Statement | `purchases` | `payments` | `late_fee` | `interest_sum` | *interest* | `new_balance` | `minimum_due` | `flags` | `due_day` |
|---|---|---|---|---|---|---|---|---|---|
| S0 (closes 1 Jan) | 30,000 | 0 | 0 | 0 | 0 | 30,000 | 2,500 | 0 | 21,207 (24 Jan) |
| S1 (closes 1 Feb) | 0 | 0 | 0 | 930,000 | 930 | 30,930 | 2,500 | 3 | 21,238 (24 Feb) |
| S2 (closes 1 Mar) | 5,000 | 30,930 | 0 | 197,790 | 197 | 5,197 | 2,500 | 0 | 21,267 (24 Mar) |

Shows: the clearing is posted by the TICK at 00:00 that ends 10 February, so it is owed on 10 February: 21 days, 10 February to 1 March.

**E27, the same purchase in the first window of the next day.** Rate 3,650, `DAYS = 91` (`C = 3`). Purchases: 30,000 cleared 1 Jan 15:15; 5,000 cleared 11 Feb 00:00. Payments: 30,930 at 5 Feb 12:00.

| Statement | `purchases` | `payments` | `late_fee` | `interest_sum` | *interest* | `new_balance` | `minimum_due` | `flags` | `due_day` |
|---|---|---|---|---|---|---|---|---|---|
| S0 (closes 1 Jan) | 30,000 | 0 | 0 | 0 | 0 | 30,000 | 2,500 | 0 | 21,207 (24 Jan) |
| S1 (closes 1 Feb) | 0 | 0 | 0 | 930,000 | 930 | 30,930 | 2,500 | 3 | 21,238 (24 Feb) |
| S2 (closes 1 Mar) | 5,000 | 30,930 | 0 | 192,790 | 192 | 5,192 | 2,500 | 0 | 21,267 (24 Mar) |

Shows: one day less.

**E28, one step closes several days, S at midnight.** Rate 3,650, `DAYS = 91` (`C = 3`). Purchases: 30,000 cleared 1 Jan 15:15; 5,000 cleared 8 Feb 15:15. Payments: 30,000 at 12 Feb 12:00. No TICK after 5 Feb 00:00 and before 15 Feb 00:00.

| Statement | `purchases` | `payments` | `late_fee` | `interest_sum` | *interest* | `new_balance` | `minimum_due` | `flags` | `due_day` |
|---|---|---|---|---|---|---|---|---|---|
| S0 (closes 1 Jan) | 30,000 | 0 | 0 | 0 | 0 | 30,000 | 2,500 | 0 | 21,207 (24 Jan) |
| S1 (closes 1 Feb) | 0 | 0 | 0 | 930,000 | 930 | 30,930 | 2,500 | 3 | 21,238 (24 Feb) |
| S2 (closes 1 Mar) | 5,000 | 30,000 | 0 | 201,970 | 201 | 6,131 | 2,500 | 2 | 21,267 (24 Mar) |

Shows: the TICK at 15 Feb 00:00 closes 5 to 14 February. The purchase it posts is owed on the last of these days only; the payment it credits counts on all ten. (30,930 × 3) + (930 × 9) + (930 + 5,000) + 5,930 × 16.

**E29, one step closes several days, S after midnight.** Rate 3,650, `DAYS = 91` (`C = 3`). Purchases: 30,000 cleared 1 Jan 15:15; 5,000 cleared 8 Feb 15:15. Payments: 30,000 at 12 Feb 12:00. No TICK after 5 Feb 00:00 and before 15 Feb 01:00.

| Statement | `purchases` | `payments` | `late_fee` | `interest_sum` | *interest* | `new_balance` | `minimum_due` | `flags` | `due_day` |
|---|---|---|---|---|---|---|---|---|---|
| S0 (closes 1 Jan) | 30,000 | 0 | 0 | 0 | 0 | 30,000 | 2,500 | 0 | 21,207 (24 Jan) |
| S1 (closes 1 Feb) | 0 | 0 | 0 | 930,000 | 930 | 30,930 | 2,500 | 3 | 21,238 (24 Feb) |
| S2 (closes 1 Mar) | 5,000 | 30,000 | 0 | 196,970 | 196 | 6,126 | 2,500 | 2 | 21,267 (24 Mar) |

Shows: as E28, but the step stands at 01:00. The window ends on 15 February, so the purchase is owed on none of the closed days.

**E30, the due day inside a step.** Rate 3,650, `DAYS = 60` (`C = 2`). Purchases: 30,000 cleared 1 Jan 15:15. Payments: 30,000 at 26 Jan 12:00. No TICK after 21 Jan 00:00 and before 28 Jan 00:00.

| Statement | `purchases` | `payments` | `late_fee` | `interest_sum` | *interest* | `new_balance` | `minimum_due` | `flags` | `due_day` |
|---|---|---|---|---|---|---|---|---|---|
| S0 (closes 1 Jan) | 30,000 | 0 | 0 | 0 | 0 | 30,000 | 2,500 | 0 | 21,207 (24 Jan) |
| S1 (closes 1 Feb) | 0 | 30,000 | 0 | 0 | 0 | 0 | 0 | 0 | 21,238 (24 Feb) |

Shows: one step closes 21 to 27 January. The test of 24 January finds the payment of 26 January and passes; grace is kept, in the cardholder's favour.

**E31, the due day inside a step, nothing paid.** Rate 3,650, `DAYS = 60` (`C = 2`). Purchases: 30,000 cleared 1 Jan 15:15; 1,000 cleared 22 Jan 15:15. Payments: none. No TICK after 21 Jan 00:00 and before 28 Jan 00:00.

| Statement | `purchases` | `payments` | `late_fee` | `interest_sum` | *interest* | `new_balance` | `minimum_due` | `flags` | `due_day` |
|---|---|---|---|---|---|---|---|---|---|
| S0 (closes 1 Jan) | 30,000 | 0 | 0 | 0 | 0 | 30,000 | 2,500 | 0 | 21,207 (24 Jan) |
| S1 (closes 1 Feb) | 1,000 | 0 | 0 | 936,000 | 936 | 31,936 | 2,500 | 3 | 21,238 (24 Feb) |

Shows: the purchase that the step posts at midnight is owed on 27 January only: 30,000 × 31 + 1,000 × 6 (27 January to 1 February).

**E32, a statement cut late.** Rate 3,650, `DAYS = 60` (`C = 2`). Purchases: 30,000 cleared 1 Jan 15:15. Payments: none. No TICK after 1 Jan 23:00 and before 6 Jan 00:00.

| Statement | `purchases` | `payments` | `late_fee` | `interest_sum` | *interest* | `new_balance` | `minimum_due` | `flags` | `due_day` |
|---|---|---|---|---|---|---|---|---|---|
| S0 (closes 1 Jan, cut 6 Jan) | 30,000 | 0 | 0 | 0 | 0 | 30,000 | 2,500 | 0 | 21,238 (24 Feb) |
| S1 (closes 1 Feb) | 0 | 0 | 0 | 0 | 0 | 30,000 | 2,500 | 0 | 21,238 (24 Feb) |

Shows: S0 is cut on 6 January and due on 24 February, 49 days later and after the next close. It is never tested, so the cycle of S1 and that of S2 begin free.

**E33, a statement cut late and tested.** Rate 3,650, `DAYS = 60` (`C = 2`). Purchases: 30,000 cleared 1 Jan 15:15. Payments: none. No TICK after 1 Jan 23:00 and before 3 Jan 00:00.

| Statement | `purchases` | `payments` | `late_fee` | `interest_sum` | *interest* | `new_balance` | `minimum_due` | `flags` | `due_day` |
|---|---|---|---|---|---|---|---|---|---|
| S0 (closes 1 Jan, cut 3 Jan) | 30,000 | 0 | 0 | 0 | 0 | 30,000 | 2,500 | 0 | 21,207 (24 Jan) |
| S1 (closes 1 Feb) | 0 | 0 | 0 | 900,000 | 900 | 30,900 | 2,500 | 3 | 21,238 (24 Feb) |

Shows: S0 closes on 1 January, is cut on 3 January and due on 24 January. The days before the cut are free: 30,000 × 22 + 30,000 × 8.

**E34, days after the last close of the range.** Rate 3,650, `DAYS = 60` (`C = 2`). Purchases: 30,000 cleared 1 Jan 15:15. Payments: none.

| Statement | `purchases` | `payments` | `late_fee` | `interest_sum` | *interest* | `new_balance` | `minimum_due` | `flags` | `due_day` |
|---|---|---|---|---|---|---|---|---|---|
| S0 (closes 1 Jan) | 30,000 | 0 | 0 | 0 | 0 | 30,000 | 2,500 | 0 | 21,207 (24 Jan) |
| S1 (closes 1 Feb) | 0 | 0 | 0 | 930,000 | 930 | 30,930 | 2,500 | 3 | 21,238 (24 Feb) |

After the TICK at 1 Mar 00:00, LEDGER: `posted_balance` 30,930, `cycle_purchases` 0, `cycle_payments` 0, `past_due` 1, `cycle_late_fee` 0, `interest_sum` 866,040, `grace` 3, `cycles_closed` 2.

Shows: the sum of 2 to 29 February stays on LEDGER and is on no statement: 30,930 × 28.

## 7. Openings and accounts

**E35, an opening after a purchase.** Rate 3,650, `DAYS = 60` (`C = 2`), opened 1 Jan 20:00. Purchases: 30,000 cleared 1 Jan 15:15. Payments: none.

| Statement | `purchases` | `payments` | `late_fee` | `interest_sum` | *interest* | `new_balance` | `minimum_due` | `flags` | `due_day` |
|---|---|---|---|---|---|---|---|---|---|
| S0 (closes 1 Jan) | 30,000 | 0 | 0 | 0 | 0 | 30,000 | 2,500 | 0 | 21,207 (24 Jan) |
| S1 (closes 1 Feb) | 0 | 0 | 0 | 930,000 | 930 | 30,930 | 2,500 | 3 | 21,238 (24 Feb) |

Shows: the account is not open when the request arrives, so the request is declined and the clearing is posted with `NO_APPROVAL`. It is part of S0 like any purchase and costs nothing in the first cycle.

**E36, a long first cycle.** Rate 3,650, `DAYS = 91` (`C = 3`), cycle day 28. Purchases: 30,000 cleared 1 Jan 15:15. Payments: none.

| Statement | `purchases` | `payments` | `late_fee` | `interest_sum` | *interest* | `new_balance` | `minimum_due` | `flags` | `due_day` |
|---|---|---|---|---|---|---|---|---|---|
| S0 (closes 28 Jan) | 30,000 | 0 | 0 | 0 | 0 | 30,000 | 2,500 | 0 | 21,237 (23 Feb) |
| S1 (closes 28 Feb) | 0 | 0 | 0 | 930,000 | 930 | 30,930 | 2,500 | 3 | 21,266 (23 Mar) |
| S2 (closes 28 Mar) | 0 | 0 | 0 | 896,970 | 896 | 31,826 | 2,500 | 3 | 21,297 (23 Apr) |

Shows: the opening cycle runs from 1 to 28 January and is free however long it is; the next has 31 days (29 January to 28 February).

**E37, one step closes two cycles.** Rate 3,650, `DAYS = 91` (`C = 3`). Purchases: 30,000 cleared 1 Jan 15:15; 4,000 cleared 10 Feb 15:15. Payments: none. No TICK after 24 Jan 23:00 and before 2 Mar 00:00.

| Statement | `purchases` | `payments` | `late_fee` | `interest_sum` | *interest* | `new_balance` | `minimum_due` | `flags` | `due_day` |
|---|---|---|---|---|---|---|---|---|---|
| S0 (closes 1 Jan) | 30,000 | 0 | 0 | 0 | 0 | 30,000 | 2,500 | 0 | 21,207 (24 Jan) |
| S1 (closes 1 Feb, cut 2 Mar) | 4,000 | 0 | 0 | 930,000 | 930 | 34,930 | 2,500 | 3 | 21,267 (24 Mar) |
| S2 (closes 1 Mar) | 0 | 0 | 0 | 900,970 | 900 | 35,830 | 2,500 | 0 | 21,267 (24 Mar) |

Shows: the TICK at 2 March closes 24 January to 1 March: the test of S0 fails, S1 is cut and then S2. The purchase is on S1, because the step posts it, but is owed on 1 March only, the last day of S2: S1 is 30,000 × 31; S2 is 30,930 × 28 + 34,930. S1 is due on 24 March like S2 and is never tested, so S2 has `flags` 0.

**E38, grace lost twice, minimum paid each time.** Rate 2,400, `DAYS = 91` (`C = 3`), late fees 3,000 and 4,100. Purchases: 200,000 cleared 1 Jan 15:15. Payments: 2,500 at 20 Jan 12:00; 6,040 at 20 Feb 12:00.

| Statement | `purchases` | `payments` | `late_fee` | `interest_sum` | *interest* | `new_balance` | `minimum_due` | `flags` | `due_day` |
|---|---|---|---|---|---|---|---|---|---|
| S0 (closes 1 Jan) | 200,000 | 0 | 0 | 0 | 0 | 200,000 | 2,500 | 0 | 21,207 (24 Jan) |
| S1 (closes 1 Feb) | 0 | 2,500 | 0 | 6,122,500 | 4,025 | 201,525 | 6,040 | 2 | 21,238 (24 Feb) |
| S2 (closes 1 Mar) | 0 | 6,040 | 0 | 5,777,785 | 3,799 | 199,284 | 5,791 | 2 | 21,267 (24 Mar) |

After the TICK at 24 Feb 00:00, LEDGER: `posted_balance` 195,485, `cycle_purchases` 0, `cycle_payments` 6,040, `past_due` 0, `cycle_late_fee` 0, `interest_sum` 4,409,390, `grace` 1, `cycles_closed` 2.

After the TICK at 25 Feb 00:00, LEDGER: `posted_balance` 195,485, `cycle_purchases` 0, `cycle_payments` 6,040, `past_due` 0, `cycle_late_fee` 0, `interest_sum` 4,604,875, `grace` 3, `cycles_closed` 2.

Shows: S0 and S1 are each paid their minimum, so there is no fee. The minimum of S0 had no interest in it, and the balance rises to 201,525; that of S1 contains its 4,025 of interest, and the balance falls to 199,284. The cycle of S2 began charged, so its failed test adds nothing at the due day.

## 8. Records, decisions and versions

**E39, openings that are refused.** An otherwise valid `ACCOUNT_OPEN` for slot 1:

| Run | Record bytes | Outcome |
|---|---|---|
| `R = 4` | `rate` 10,000 at 66 | accepted, `AUTH.rate` 10,000 |
| `R = 4` | `rate` 0 | accepted, `AUTH.rate` 0 |
| `R = 4` | `rate` 10,001 | dead-lettered, `dlq_reason` 11, `dlq_op_index` 0; AUTH 1 stays zero |
| `R = 4` | `rate` 65,535 | the same |
| `R = 4` | `rate` 2,499 and byte 65 = 1 | the same |
| `R = 4` | `rate` 2,499 and byte 68 = 1 | the same |
| `R = 3` | `rate` 1 | the same: bytes 65 to 127 are reserved at version 3 |

**E40, a repeated opening.** An opening of slot 1 with limit 50,000, cycle day 1 and `rate` 2,499 is followed by one with limit 90,000, cycle day 7 and `rate` 1. The second is accepted and changes nothing: `credit_limit` 50,000, `cycle_day` 1, `rate` 2,499. A third with `rate` 10,001 is dead-lettered with `dlq_reason` 11, although the slot it addresses is open.

**E41, a known-answer record.** `ACCOUNT_OPEN` for account 0, limit 50,000, cycle day 1, `rate` 2,499, `sequence_id` 1, at 2027-12-31T23:00:00Z (`1,830,294,000,000,000,000`):

```
010000000000000000608718b2826619
01000000010001a050c3000000000000
0000000000000000c7435efc01000000
00000000000000000000000000000000
0100c309000000000000000000000000
00000000000000000000000000000000   (three times)
```

`record_crc32 = 0xFC5E43C7`.

**E42, a rate of its own for each account.** E1, with account 1 opened like account 0 but at rate 1,999, and with the same purchase at the same times (issuer 2). S1 of account 0 is that of E1. S1 of account 1 has `interest_sum` 930,000, interest 509 (930,000 × 1,999 / 3,650,000 = 509.33), `new_balance` 30,509, `minimum_due` 2,500, `flags` 3.

**E43, interest uses up open-to-buy.** E1 with limit 31,000. After the TICK at 1 Feb 23:00 `open_to_buy` is 1,000; after that at 2 Feb 00:00 it is 31,000 − 30,930 = 70. On 3 February a request for 71 is answered 2, `DECLINED_FUNDS`, and one for 70, in the same window or a later one, is `APPROVED`.

**E44, version 3 and version 4 at a rate of 0.** The stream of E19 in a run with `R = 3` and in one with `R = 4`. S1 at version 3 has `new_balance` 30,000, `minimum_due` 2,500, `flags` 1 and bytes 56 to 63 zero. At version 4 it has the same `new_balance` and `minimum_due`, `flags` 3 and `interest_sum` 930,000. Egress and dead letters are equal, and so is every other byte of every slot but `LEDGER.interest_sum` and `LEDGER.grace`.

## 9. The two divisions by themselves

**E45, interest of a cycle.** `q` is the `interest_sum` of a charged cycle.

| `q` | `rate` | `q × rate / 3,650,000` | remainder dropped |
|---|---|---|---|
| 0 | 10,000 | 0 | 0 |
| 930,000 | 0 | 0 | 0 |
| 364 | 10,000 | 0 | 3,640,000 |
| 365 | 10,000 | 1 | 0 |
| 1,459 | 2,500 | 0 | 3,647,500 |
| 1,460 | 2,500 | 1 | 0 |
| 999 | 3,650 | 0 | 3,646,350 |
| 1,000 | 3,650 | 1 | 0 |
| 3,649,999 | 1 | 0 | 3,649,999 |
| 3,650,000 | 1 | 1 | 0 |
| 310,000 | 2,499 | 212 | 890,000 |
| 615,000 | 1,500 | 252 | 2,700,000 |
| 6,122,500 | 2,400 | 4,025 | 2,750,000 |
| 4,600,000,000,000,000,000 | 10,000 | 12,602,739,726,027,397 | 950,000 |

615,000 is the sum of comment 54(a)(1)-6.i: 10,000 on the 30 days of April and 15,000 on the 21 days from 10 April. In the last row the product is 4.6 × 10^22, beyond 64 bits. No stream of this size is given; the row tests the arithmetic.

**E46, minimum payment.** `b` is `new_balance`, `f` the late fee, `i` the interest of the cycle.

| `b` | `f` | `i` | `minimum_due` | Decided by |
|---|---|---|---|---|
| −1 | 0 | 0 | 0 | nothing is owed |
| 0 | 0 | 0 | 0 | nothing is owed |
| 1 | 0 | 1 | 1 | the balance |
| 2,500 | 0 | 930 | 2,500 | 25 + 930 is below 2,500 |
| 30,930 | 0 | 930 | 2,500 | 309 + 930 |
| 163,200 | 0 | 868 | 2,500 | 1,632 + 868 is 2,500 exactly |
| 163,200 | 0 | 869 | 2,501 | 1,632 + 869 |
| 200,000 | 0 | 3,945 | 5,945 | 2,000 + 3,945 |
| 615,245 | 3,000 | 12,245 | 21,397 | 6,152 + 3,000 + 12,245; `b / 100` drops 45 |
| 9,000 | 2,500 | 6,500 | 9,000 | 90 + 2,500 + 6,500 is 9,090; the balance is less |
| 5,000,000,000 | 65,535 | 49,999,999 | 99,999,999 | `MAX_AMOUNT` |

**E47, a statement shown as text.** S2 of E25 (rate 3,650): Annual Percentage Rate 36.50%; Balance Subject to Interest Rate 1,029,988, the sum of the daily balances in cent-days; Total Interest 1,029 for the period and 1,979 for the calendar year to date; no date for avoiding interest, because its `flags` is 3, and the statement that payment by the due day does not avoid interest on the new balance. For S3 the two totals are 1,218 and 1,218.

## 10. The day of a payment, and days before an opening or after a close

**E48, a payment in the last window of a day in a charged cycle.** Rate 3,650, `DAYS = 60` (`C = 2`). Purchases: 30,000 cleared 1 Jan 15:15. Payments: 1,000 at 28 Jan 23:30.

| Statement | `purchases` | `payments` | `late_fee` | `interest_sum` | *interest* | `new_balance` | `minimum_due` | `flags` | `due_day` |
|---|---|---|---|---|---|---|---|---|---|
| S0 (closes 1 Jan) | 30,000 | 0 | 0 | 0 | 0 | 30,000 | 2,500 | 0 | 21,207 (24 Jan) |
| S1 (closes 1 Feb) | 0 | 1,000 | 0 | 925,000 | 925 | 29,925 | 2,500 | 3 | 21,238 (24 Feb) |

Shows: the TICK at 29 Jan 00:00 credits the payment and closes 28 January, so the payment is received on the 28th: 30,000 × 26 (2 to 27 January) + 29,000 × 5. V30 counts the same: 23 × (30,000 − 0) up to the due day, then `G(d)` of 30,000 on 25 to 27 January and of 29,000 on 28 January to 1 February. Taking the epoch day of the TICK, the 29th, would give 926,000 and call this table wrong.

**E49, an opening inside a step of several days.** Rate 3,650, `DAYS = 60` (`C = 2`), opened 5 Jan 12:00. Purchases: 1,000 cleared 1 Jan 15:15. Payments: none. No TICK after 3 Jan 00:00 and before 6 Jan 00:00.

| Statement | `purchases` | `payments` | `late_fee` | `interest_sum` | *interest* | `new_balance` | `minimum_due` | `flags` | `due_day` |
|---|---|---|---|---|---|---|---|---|---|
| S0 (closes 1 Feb) | 1,000 | 0 | 0 | 0 | 0 | 1,000 | 1,000 | 0 | 21,238 (24 Feb) |

After the TICK at 3 Jan 00:00, LEDGER: `posted_balance` 1,000, `cycle_purchases` 1,000, `cycle_payments` 0, `past_due` 0, `cycle_late_fee` 0, `interest_sum` 0, `grace` 0, `cycles_closed` 0.

After the TICK at 6 Jan 00:00, LEDGER: `posted_balance` 1,000, `cycle_purchases` 1,000, `cycle_payments` 0, `past_due` 0, `cycle_late_fee` 0, `interest_sum` 3,000, `grace` 0, `cycles_closed` 0.

Shows: on 1 and 2 January the account is not open and nothing is added. The TICK at 6 January closes 3, 4 and 5 January with the account open, and all three count, though the opening is stamped on the 5th. The first cycle is free, so the sum is dropped.

**E50, a step after midnight closes a cycle and further days.** Rate 3,650, `DAYS = 60` (`C = 2`). Purchases: 30,000 cleared 1 Jan 15:15; 5,000 cleared 1 Feb 13:00. Payments: none. No TICK after 1 Feb 13:00 and before 4 Feb 01:00.

| Statement | `purchases` | `payments` | `late_fee` | `interest_sum` | *interest* | `new_balance` | `minimum_due` | `flags` | `due_day` |
|---|---|---|---|---|---|---|---|---|---|
| S0 (closes 1 Jan) | 30,000 | 0 | 0 | 0 | 0 | 30,000 | 2,500 | 0 | 21,207 (24 Jan) |
| S1 (closes 1 Feb, cut 4 Feb) | 5,000 | 0 | 0 | 930,000 | 930 | 35,930 | 2,500 | 3 | 21,267 (24 Mar) |

After the TICK at 4 Feb 01:00, LEDGER: `posted_balance` 35,930, `cycle_purchases` 0, `cycle_payments` 0, `past_due` 0, `cycle_late_fee` 0, `interest_sum` 61,860, `grace` 1, `cycles_closed` 2.

After the TICK at 5 Feb 00:00, LEDGER: `posted_balance` 35,930, `cycle_purchases` 0, `cycle_payments` 0, `past_due` 0, `cycle_late_fee` 0, `interest_sum` 97,790, `grace` 1, `cycles_closed` 2.

Shows: the step closes 1, 2 and 3 February and posts the 5,000 on the 4th. They are left out of all three days, also of 2 and 3 February, although `new_balance` of S1 contains them: 30,930 × 2 = 61,860. From 4 February on they are owed. The addition of 2 February reads the `grace` that the close of 1 February left, 1.

## 11. What a statement says about avoiding interest

**E51.** Statements of earlier cases, shown as text:

| Statement | `flags` | `new_balance` | rate | Shown |
|---|---|---|---|---|
| S0 of E24 | 0 | 30,000 | 3,650 | the date 2028-01-24 |
| S1 of E24 | 3 | 33,450 | 3,650 | no date; payment by the due day does not avoid interest |
| S2 of E24 | 0 | 602 | 3,650 | the date 2028-03-24 |
| S3 of E24 | 0 | 0 | 3,650 | neither |
| S0 of E9 | 0 | −3,000 | 3,650 | neither |
| S1 of E19 | 3 | 30,000 | 0 | neither |

S1 of E24 is paid to the cent on 20 February, four days before its due day, and S2 charges 602 all the same: a date on S1 would promise what the rules do not keep. A payment of S0 or of S2 in full by the date shown keeps the next cycle free, as S3 is after S2.

## 12. What a checker reports

**E52, V30 and its inputs.** The stream of E48, judged at the barrier of 2 Feb 00:00. The wrong table has `interest_sum` 926,000 on S1 (slot 6), and `new_balance`, `posted_balance` and `open_to_buy` that agree with an interest of 926.

| Table | `PAYMENT` records given | Told that the stream is well formed | V30 |
|---|---|---|---|
| right | no | no | skipped |
| right | yes | no | skipped |
| right | no | yes | skipped |
| right | yes | yes | evaluated, holds |
| wrong | no | no | skipped |
| wrong | yes | yes | violated at slot 6 |

V2, V3, V19 and V26 to V29 hold in both tables: they read the sum that is wrong. In a run with `R = 3` no line of the report names V26 to V31.

**E53, the balance completed after the due day.** Rate 3,650, `DAYS = 60` (`C = 2`). Purchases: 30,000 cleared 1 Jan 15:15. Payments: 2,500 at 20 Jan 12:00; 27,500 at 26 Jan 12:00.

| Statement | `purchases` | `payments` | `late_fee` | `interest_sum` | *interest* | `new_balance` | `minimum_due` | `flags` | `due_day` |
|---|---|---|---|---|---|---|---|---|---|
| S0 (closes 1 Jan) | 30,000 | 0 | 0 | 0 | 0 | 30,000 | 2,500 | 0 | 21,207 (24 Jan) |
| S1 (closes 1 Feb) | 0 | 30,000 | 0 | 660,000 | 660 | 660 | 660 | 2 | 21,238 (24 Feb) |

After the TICK at 26 Jan 00:00, LEDGER: `posted_balance` 27,500, `cycle_purchases` 0, `cycle_payments` 2,500, `past_due` 0, `cycle_late_fee` 0, `interest_sum` 660,000, `grace` 2, `cycles_closed` 1.

After the TICK at 27 Jan 00:00, LEDGER: `posted_balance` 0, `cycle_purchases` 0, `cycle_payments` 30,000, `past_due` 0, `cycle_late_fee` 0, `interest_sum` 660,000, `grace` 2, `cycles_closed` 1.

Shows: the minimum was paid in time and the rest two days late. Bit 1 of `grace` stays: 27,500 × 24. A table with `grace` 0 at 27 Jan 00:00 satisfies V26 to V29, because `cycle_payments` has reached `new_balance`; compared with the table of 26 Jan 00:00 it violates V31.
