# rules — Worked Examples of Interest

Specs: `interest-specs.md`. Design: `interest-design.md`. Every value follows from the requirement lines; no example adds a rule.

| Examples | Show |
|---|---|
| E1 to E9 | grace kept, lost, and lost in part |
| E10 to E13 | a cycle that begins charged, and regaining grace |
| E14 to E21 | the division |
| E22 to E25 | interest beside late fees |
| E26 to E34 | days, windows and missing TICKs |
| E35 to E38 | openings, and several cycles |
| E39 to E44 | records, decisions and versions |
| E45 to E47 | the two divisions by themselves, a statement as text |
| E48 to E53 | the day of a payment, days around an opening or a close, a statement without a date, the checker |
| E54 to E60 | a purchase cleared in parts, a reversal |
| E61 to E66 | a hold, a request limit, payments out of turn, the cap of the late fee |
| E67 to E69 | the year to date across a year's end, a restart in the middle of a cycle, a late fee left unpaid |

**The run of every example**, unless its line "Run" says otherwise:

- `R = 8`, `A = 2`, `N = 4`, `I = 4`, `HOLD_DAYS = 7`, `STANDIN_TIMER_MS = 2,000`, `STANDIN_MAX_AMOUNT = 20,000`, `STANDIN_DAY_SUM = 50,000`, `STANDIN_DAY_COUNT = 5`, `START_DAY = 21,184` (1 January 2028), and `LATE_FEE_FIRST` and `LATE_FEE_REPEAT` 0, so that only interest is added. "Late fees 3,000 and 4,100" sets the two.
- TICKs are hourly from `START_NS` to `END_NS`, with a CHECKPOINT after each one at 00:00. All times are UTC, and a record stamped at the time of a TICK stands after it.
- Account 0 is opened at 23:00 on the day before the range, with limit 1,000,000, cycle day 1 and the *rate* that "Run" names, in hundredths of a percent: 3,650 is 36.50%, at which 1,000 cent-days cost one cent.
- "`x` cleared `t`" is a request for `x` (`AUTH_DECIDE`, `AUTH_RECORD`, issuer 1) at the start of the window that contains `t`, and its `CLEARING` for `x` at `t`, part 0 and final. "Request `n` of `x` at `t`" is a request alone, and "part", "final part" and "reversal" after it are its `CLEARING` records with `more` 1 and 0 and its `REVERSAL`. Requests take the numbers 0, 1, 2, … in stream order. `answer_ms` is 0 on both legs of each: the issuer answers every request in time, and no example has an `ADVICE`.
- Payments go to account 0 and take the numbers 0, 1, 2, … in stream order, unless "as number" names another. "Limit of 1 request" is a `LIMIT_SET` after the opening.
- Account 1 is not opened.

**How to read the tables.** Amounts are cents. "S`c`" is `statement(0, c)`. *Interest* is not a field: it is `interest_sum × rate / 3,650,000`, truncated. `flags` is `PAST_DUE` + 2 × `NO_GRACE`. `previous_balance` is the `new_balance` of the row above, 0 on S0. `closing_day` is the day named, `cut_day` the day after it unless the row names another. `status` is 1 and `cycle_index` is `c`. LEDGER is slot 3. With the ordinary dates the first cycle closes on 1 January, its due day is 24 January, and the next cycle has the 31 days from 2 January to 1 February.

## E1: nothing paid

Run: rate 3,650, `DAYS = 60` (`C = 2`). Purchases: 30,000 cleared 1 Jan 15:15. Payments: none.

| Statement | `purchases` | `payments` | `late_fee` | `interest_sum` | *interest* | `new_balance` | `minimum_due` | `flags` | `due_day` |
|---|---|---|---|---|---|---|---|---|---|
| S0 (closes 1 Jan) | 30,000 | 0 | 0 | 0 | 0 | 30,000 | 2,500 | 0 | 21,207 (24 Jan) |
| S1 (closes 1 Feb) | 0 | 0 | 0 | 930,000 | 930 | 30,930 | 2,500 | 3 | 21,238 (24 Feb) |

After the TICK at 24 Jan 00:00, LEDGER: `posted_balance` 30,000, `cycle_purchases` 0, `cycle_payments` 0, `past_due` 0, `cycle_late_fee` 0, `interest_sum` 0, `grace` 0, `cycles_closed` 1.

After the TICK at 25 Jan 00:00, LEDGER: `posted_balance` 30,000, `cycle_purchases` 0, `cycle_payments` 0, `past_due` 1, `cycle_late_fee` 0, `interest_sum` 690,000, `grace` 2, `cycles_closed` 1.

After the TICK at 26 Jan 00:00, LEDGER: `posted_balance` 30,000, `cycle_purchases` 0, `cycle_payments` 0, `past_due` 1, `cycle_late_fee` 0, `interest_sum` 720,000, `grace` 2, `cycles_closed` 1.

After the TICK at 2 Feb 00:00, LEDGER: `posted_balance` 30,930, `cycle_purchases` 0, `cycle_payments` 0, `past_due` 0, `cycle_late_fee` 0, `interest_sum` 0, `grace` 1, `cycles_closed` 2.

`30,000 × 31 = 930,000`: the whole balance on each of the 31 days from the cut to the close. 23 days, 2 to 24 January, are added at once by the full-balance test, `30,000 × 23 = 690,000`, and 8 days one by one.

## E2: paid in full in the last window of the due day

Run: rate 3,650, `DAYS = 60` (`C = 2`). Purchases: 30,000 cleared 1 Jan 15:15. Payments: 30,000 at 24 Jan 23:59:59.

| Statement | `purchases` | `payments` | `late_fee` | `interest_sum` | *interest* | `new_balance` | `minimum_due` | `flags` | `due_day` |
|---|---|---|---|---|---|---|---|---|---|
| S0 (closes 1 Jan) | 30,000 | 0 | 0 | 0 | 0 | 30,000 | 2,500 | 0 | 21,207 (24 Jan) |
| S1 (closes 1 Feb) | 0 | 30,000 | 0 | 0 | 0 | 0 | 0 | 0 | 21,238 (24 Feb) |

After the TICK at 25 Jan 00:00, LEDGER: `posted_balance` 0, `cycle_purchases` 0, `cycle_payments` 30,000, `past_due` 0, `cycle_late_fee` 0, `interest_sum` 0, `grace` 0, `cycles_closed` 1.

Grace is kept, and there is no interest.

## E3: the same payment one second later

Run: rate 3,650, `DAYS = 60` (`C = 2`). Purchases: 30,000 cleared 1 Jan 15:15. Payments: 30,000 at 25 Jan 00:00.

| Statement | `purchases` | `payments` | `late_fee` | `interest_sum` | *interest* | `new_balance` | `minimum_due` | `flags` | `due_day` |
|---|---|---|---|---|---|---|---|---|---|
| S0 (closes 1 Jan) | 30,000 | 0 | 0 | 0 | 0 | 30,000 | 2,500 | 0 | 21,207 (24 Jan) |
| S1 (closes 1 Feb) | 0 | 30,000 | 0 | 690,000 | 690 | 690 | 690 | 3 | 21,238 (24 Feb) |

After the TICK at 25 Jan 00:00, LEDGER: `posted_balance` 30,000, `cycle_purchases` 0, `cycle_payments` 0, `past_due` 1, `cycle_late_fee` 0, `interest_sum` 690,000, `grace` 2, `cycles_closed` 1.

After the TICK at 26 Jan 00:00, LEDGER: `posted_balance` 0, `cycle_purchases` 0, `cycle_payments` 30,000, `past_due` 1, `cycle_late_fee` 0, `interest_sum` 690,000, `grace` 2, `cycles_closed` 1.

`30,000 × 23 = 690,000`: grace is lost, and the balance is owed up to and including the due day. On 25 January the payment is credited and the account owes nothing.

## E4: one cent short

Run: rate 3,650, `DAYS = 60` (`C = 2`). Purchases: 30,000 cleared 1 Jan 15:15. Payments: 29,999 at 24 Jan 12:00.

| Statement | `purchases` | `payments` | `late_fee` | `interest_sum` | *interest* | `new_balance` | `minimum_due` | `flags` | `due_day` |
|---|---|---|---|---|---|---|---|---|---|
| S0 (closes 1 Jan) | 30,000 | 0 | 0 | 0 | 0 | 30,000 | 2,500 | 0 | 21,207 (24 Jan) |
| S1 (closes 1 Feb) | 0 | 29,999 | 0 | 31 | 0 | 1 | 1 | 2 | 21,238 (24 Feb) |

`1 × 31 = 31`: one cent on 31 days. The interest truncates to 0. Only `interest_sum` and `flags` show that grace was lost.

## E5: part paid in time

Run: rate 3,650, `DAYS = 60` (`C = 2`). Purchases: 30,000 cleared 1 Jan 15:15. Payments: 10,000 at 10 Jan 12:00.

| Statement | `purchases` | `payments` | `late_fee` | `interest_sum` | *interest* | `new_balance` | `minimum_due` | `flags` | `due_day` |
|---|---|---|---|---|---|---|---|---|---|
| S0 (closes 1 Jan) | 30,000 | 0 | 0 | 0 | 0 | 30,000 | 2,500 | 0 | 21,207 (24 Jan) |
| S1 (closes 1 Feb) | 0 | 10,000 | 0 | 620,000 | 620 | 20,620 | 2,500 | 2 | 21,238 (24 Feb) |

`20,000 × 31 = 620,000`: the part repaid before grace ended costs nothing on any day. A plain sum of daily balances, `30,000 × 8 + 20,000 × 23 = 700,000`, is wrong. The minimum of 2,500 was paid, so `PAST_DUE` is 0 while `NO_GRACE` is 1.

## E6: part paid after the due day

Run: rate 3,650, `DAYS = 60` (`C = 2`). Purchases: 30,000 cleared 1 Jan 15:15. Payments: 10,000 at 26 Jan 12:00.

| Statement | `purchases` | `payments` | `late_fee` | `interest_sum` | *interest* | `new_balance` | `minimum_due` | `flags` | `due_day` |
|---|---|---|---|---|---|---|---|---|---|
| S0 (closes 1 Jan) | 30,000 | 0 | 0 | 0 | 0 | 30,000 | 2,500 | 0 | 21,207 (24 Jan) |
| S1 (closes 1 Feb) | 0 | 10,000 | 0 | 860,000 | 860 | 20,860 | 2,500 | 3 | 21,238 (24 Feb) |

`30,000 × 24 + 20,000 × 7 = 860,000`: a payment that comes after grace has ended counts only from its own day. 24 days are 2 to 25 January.

## E7: part paid, with a new purchase

Run: rate 1,500, `DAYS = 61` (`C = 2`), `START_DAY = 21,244` (2028-03-01), cycle day 5. Purchases: 60,000 cleared 1 Mar 15:15; 15,000 cleared 15 Mar 15:15. Payments: 50,000 at 28 Mar 12:00.

| Statement | `purchases` | `payments` | `late_fee` | `interest_sum` | *interest* | `new_balance` | `minimum_due` | `flags` | `due_day` |
|---|---|---|---|---|---|---|---|---|---|
| S0 (closes 5 Mar) | 60,000 | 0 | 0 | 0 | 0 | 60,000 | 2,500 | 0 | 21,271 (28 Mar) |
| S1 (closes 5 Apr) | 15,000 | 50,000 | 0 | 640,000 | 263 | 25,263 | 2,500 | 2 | 21,302 (28 Apr) |

`10,000 × 31 + 15,000 × 22 = 640,000`: the unpaid part on all 31 days of the cycle, 6 March to 5 April, and the new purchase on the 22 days from its posting day. This is the pattern of comment 54(a)(1)-6.i.

## E8: grace kept, new purchase not charged

Run: rate 3,650, `DAYS = 60` (`C = 2`). Purchases: 30,000 cleared 1 Jan 15:15; 12,000 cleared 15 Jan 15:15. Payments: 30,000 at 20 Jan 12:00.

| Statement | `purchases` | `payments` | `late_fee` | `interest_sum` | *interest* | `new_balance` | `minimum_due` | `flags` | `due_day` |
|---|---|---|---|---|---|---|---|---|---|
| S0 (closes 1 Jan) | 30,000 | 0 | 0 | 0 | 0 | 30,000 | 2,500 | 0 | 21,207 (24 Jan) |
| S1 (closes 1 Feb) | 12,000 | 30,000 | 0 | 0 | 0 | 12,000 | 2,500 | 0 | 21,238 (24 Feb) |

After the TICK at 25 Jan 00:00, LEDGER: `posted_balance` 12,000, `cycle_purchases` 12,000, `cycle_payments` 30,000, `past_due` 0, `cycle_late_fee` 0, `interest_sum` 120,000, `grace` 0, `cycles_closed` 1.

After the TICK at 1 Feb 00:00, LEDGER: `posted_balance` 12,000, `cycle_purchases` 12,000, `cycle_payments` 30,000, `past_due` 0, `cycle_late_fee` 0, `interest_sum` 204,000, `grace` 0, `cycles_closed` 1.

After the TICK at 2 Feb 00:00, LEDGER: `posted_balance` 12,000, `cycle_purchases` 0, `cycle_payments` 0, `past_due` 0, `cycle_late_fee` 0, `interest_sum` 0, `grace` 0, `cycles_closed` 2.

`12,000 × 10 = 120,000` for 15 to 24 January and `12,000 × 17 = 204,000` up to 31 January: a cycle that stays free adds its purchases to the running sum, and drops the sum at the close.

## E9: a statement in credit

Run: rate 3,650, `DAYS = 60` (`C = 2`). Purchases: 5,000 cleared 1 Jan 15:15; 4,000 cleared 20 Jan 15:15. Payments: 8,000 at 1 Jan 16:00.

| Statement | `purchases` | `payments` | `late_fee` | `interest_sum` | *interest* | `new_balance` | `minimum_due` | `flags` | `due_day` |
|---|---|---|---|---|---|---|---|---|---|
| S0 (closes 1 Jan) | 5,000 | 8,000 | 0 | 0 | 0 | −3,000 | 0 | 0 | 21,207 (24 Jan) |
| S1 (closes 1 Feb) | 4,000 | 0 | 0 | 0 | 0 | 1,000 | 1,000 | 0 | 21,238 (24 Feb) |

S0 shows a credit balance and passes the full-balance test without a payment. `4,000 − 3,000 = 1,000`.

## E10: lost, then paid in full

Run: rate 3,650, `DAYS = 121` (`C = 4`). Purchases: 30,000 cleared 1 Jan 15:15; 7,000 cleared 16 Feb 15:15; 9,000 cleared 5 Mar 15:15. Payments: 30,930 at 10 Feb 12:00; 7,352 at 20 Mar 12:00.

| Statement | `purchases` | `payments` | `late_fee` | `interest_sum` | *interest* | `new_balance` | `minimum_due` | `flags` | `due_day` |
|---|---|---|---|---|---|---|---|---|---|
| S0 (closes 1 Jan) | 30,000 | 0 | 0 | 0 | 0 | 30,000 | 2,500 | 0 | 21,207 (24 Jan) |
| S1 (closes 1 Feb) | 0 | 0 | 0 | 930,000 | 930 | 30,930 | 2,500 | 3 | 21,238 (24 Feb) |
| S2 (closes 1 Mar) | 7,000 | 30,930 | 0 | 352,440 | 352 | 7,352 | 2,500 | 0 | 21,267 (24 Mar) |
| S3 (closes 1 Apr) | 9,000 | 7,352 | 0 | 0 | 0 | 9,000 | 2,500 | 0 | 21,298 (24 Apr) |

After the TICK at 25 Feb 00:00, LEDGER: `posted_balance` 7,000, `cycle_purchases` 7,000, `cycle_payments` 30,930, `past_due` 0, `cycle_late_fee` 0, `interest_sum` 310,440, `grace` 1, `cycles_closed` 2.

After the TICK at 2 Mar 00:00, LEDGER: `posted_balance` 7,352, `cycle_purchases` 0, `cycle_payments` 0, `past_due` 0, `cycle_late_fee` 0, `interest_sum` 0, `grace` 0, `cycles_closed` 3.

S2 is charged from its first day although S1 is paid in full: `30,930 × 8 + 7,000 × 15 = 352,440`, the old balance on 2 to 9 February and the purchase on 16 February to 1 March. S2 is paid in full with its interest, so the cycle of S3 is free, and its purchase with it.

## E11: the interest left out of the payment

Run: rate 3,650, `DAYS = 91` (`C = 3`). Purchases: 30,000 cleared 1 Jan 15:15. Payments: 30,000 at 10 Feb 12:00.

| Statement | `purchases` | `payments` | `late_fee` | `interest_sum` | *interest* | `new_balance` | `minimum_due` | `flags` | `due_day` |
|---|---|---|---|---|---|---|---|---|---|
| S0 (closes 1 Jan) | 30,000 | 0 | 0 | 0 | 0 | 30,000 | 2,500 | 0 | 21,207 (24 Jan) |
| S1 (closes 1 Feb) | 0 | 0 | 0 | 930,000 | 930 | 30,930 | 2,500 | 3 | 21,238 (24 Feb) |
| S2 (closes 1 Mar) | 0 | 30,000 | 0 | 266,970 | 266 | 1,196 | 1,196 | 2 | 21,267 (24 Mar) |

`30,930 × 8 + 930 × 21 = 266,970`. S1 is paid without its interest, 30,000 instead of 30,930. Grace is not regained, and the cycle of S3 is charged too.

## E12: a credit balance in a charged cycle

Run: rate 3,650, `DAYS = 91` (`C = 3`). Purchases: 30,000 cleared 1 Jan 15:15; 10,000 cleared 20 Feb 15:15. Payments: 34,930 at 10 Feb 12:00.

| Statement | `purchases` | `payments` | `late_fee` | `interest_sum` | *interest* | `new_balance` | `minimum_due` | `flags` | `due_day` |
|---|---|---|---|---|---|---|---|---|---|
| S0 (closes 1 Jan) | 30,000 | 0 | 0 | 0 | 0 | 30,000 | 2,500 | 0 | 21,207 (24 Jan) |
| S1 (closes 1 Feb) | 0 | 0 | 0 | 930,000 | 930 | 30,930 | 2,500 | 3 | 21,238 (24 Feb) |
| S2 (closes 1 Mar) | 10,000 | 34,930 | 0 | 313,440 | 313 | 6,313 | 2,500 | 0 | 21,267 (24 Mar) |

`30,930 × 8 + 6,000 × 11 = 313,440`. On the ten days in between the account is in credit by `34,930 − 30,930 = 4,000`, and they add 0, never a negative amount.

## E13: interest on interest

Run: rate 10,000, `DAYS = 121` (`C = 4`). Purchases: 30,000 cleared 1 Jan 15:15. Payments: none.

| Statement | `purchases` | `payments` | `late_fee` | `interest_sum` | *interest* | `new_balance` | `minimum_due` | `flags` | `due_day` |
|---|---|---|---|---|---|---|---|---|---|
| S0 (closes 1 Jan) | 30,000 | 0 | 0 | 0 | 0 | 30,000 | 2,500 | 0 | 21,207 (24 Jan) |
| S1 (closes 1 Feb) | 0 | 0 | 0 | 930,000 | 2,547 | 32,547 | 2,872 | 3 | 21,238 (24 Feb) |
| S2 (closes 1 Mar) | 0 | 0 | 0 | 943,863 | 2,585 | 35,132 | 2,936 | 3 | 21,267 (24 Mar) |
| S3 (closes 1 Apr) | 0 | 0 | 0 | 1,089,092 | 2,983 | 38,115 | 3,364 | 3 | 21,298 (24 Apr) |

`30,000 × 31 = 930,000`, `32,547 × 29 = 943,863` and `35,132 × 31 = 1,089,092`. Nothing is ever paid and the rate is 100%. The interest of S1 is in the balance on which S2 is charged.

## E14: 999 cent-days

Run: rate 3,650, `DAYS = 60` (`C = 2`). Purchases: 30,000 cleared 1 Jan 15:15; 968 cleared 1 Feb 15:15. Payments: 29,999 at 24 Jan 12:00.

| Statement | `purchases` | `payments` | `late_fee` | `interest_sum` | *interest* | `new_balance` | `minimum_due` | `flags` | `due_day` |
|---|---|---|---|---|---|---|---|---|---|
| S0 (closes 1 Jan) | 30,000 | 0 | 0 | 0 | 0 | 30,000 | 2,500 | 0 | 21,207 (24 Jan) |
| S1 (closes 1 Feb) | 968 | 29,999 | 0 | 999 | 0 | 969 | 969 | 2 | 21,238 (24 Feb) |

`1 × 31 + 968 × 1 = 999`; 999 × 3,650 / 3,650,000 truncates to 0.

## E15: 1,000 cent-days

Run: rate 3,650, `DAYS = 60` (`C = 2`). Purchases: 30,000 cleared 1 Jan 15:15; 969 cleared 1 Feb 15:15. Payments: 29,999 at 24 Jan 12:00.

| Statement | `purchases` | `payments` | `late_fee` | `interest_sum` | *interest* | `new_balance` | `minimum_due` | `flags` | `due_day` |
|---|---|---|---|---|---|---|---|---|---|
| S0 (closes 1 Jan) | 30,000 | 0 | 0 | 0 | 0 | 30,000 | 2,500 | 0 | 21,207 (24 Jan) |
| S1 (closes 1 Feb) | 969 | 29,999 | 0 | 1,000 | 1 | 971 | 971 | 2 | 21,238 (24 Feb) |

`1 × 31 + 969 × 1 = 1,000`: one cent-day more is one cent. A program that forms the average first gets 1,000 / 31 = 32, then `32 × 31 = 992`, and charges 0.

## E16: one division, not 31

Run: rate 2,499, `DAYS = 60` (`C = 2`). Purchases: 10,000 cleared 1 Jan 15:15. Payments: none.

| Statement | `purchases` | `payments` | `late_fee` | `interest_sum` | *interest* | `new_balance` | `minimum_due` | `flags` | `due_day` |
|---|---|---|---|---|---|---|---|---|---|
| S0 (closes 1 Jan) | 10,000 | 0 | 0 | 0 | 0 | 10,000 | 2,500 | 0 | 21,207 (24 Jan) |
| S1 (closes 1 Feb) | 0 | 0 | 0 | 310,000 | 212 | 10,212 | 2,500 | 3 | 21,238 (24 Feb) |

`10,000 × 31 = 310,000`, and `310,000 × 2,499 = 774,690,000` divided by 3,650,000 is 212.24. Truncating each day, 10,000 × 2,499 / 3,650,000 = 6.84, gives `6 × 31 = 186`.

## E17: the product before the division

Run: rate 9,973, `DAYS = 60` (`C = 2`). Purchases: 30,000 cleared 1 Jan 15:15; 13 cleared 1 Feb 15:15. Payments: 10,000 at 20 Jan 12:00.

| Statement | `purchases` | `payments` | `late_fee` | `interest_sum` | *interest* | `new_balance` | `minimum_due` | `flags` | `due_day` |
|---|---|---|---|---|---|---|---|---|---|
| S0 (closes 1 Jan) | 30,000 | 0 | 0 | 0 | 0 | 30,000 | 2,500 | 0 | 21,207 (24 Jan) |
| S1 (closes 1 Feb) | 13 | 10,000 | 0 | 620,013 | 1,694 | 21,707 | 2,500 | 2 | 21,238 (24 Feb) |

`20,000 × 31 + 13 × 1 = 620,013`, and 620,013 × 9,973 / 3,650,000 is 1,694.07. Dividing by 365 first gives 1,698 (`620,013 = 365 × 1,698 + 243`), and with it 1,693 (`1,698 × 9,973 = 10,000 × 1,693 + 4,154`).

## E18: the smallest rate

Run: rate 1, `DAYS = 60` (`C = 2`). Purchases: 1,000,000 cleared 1 Jan 15:15. Payments: none.

| Statement | `purchases` | `payments` | `late_fee` | `interest_sum` | *interest* | `new_balance` | `minimum_due` | `flags` | `due_day` |
|---|---|---|---|---|---|---|---|---|---|
| S0 (closes 1 Jan) | 1,000,000 | 0 | 0 | 0 | 0 | 1,000,000 | 10,000 | 0 | 21,207 (24 Jan) |
| S1 (closes 1 Feb) | 0 | 0 | 0 | 31,000,000 | 8 | 1,000,008 | 10,008 | 3 | 21,238 (24 Feb) |

`1,000,000 × 31 = 31,000,000`, and 31,000,000 / 3,650,000 is 8.49. A rate of 0.01% is a rate.

## E19: a rate of 0

Run: rate 0, `DAYS = 60` (`C = 2`). Purchases: 30,000 cleared 1 Jan 15:15. Payments: none.

| Statement | `purchases` | `payments` | `late_fee` | `interest_sum` | *interest* | `new_balance` | `minimum_due` | `flags` | `due_day` |
|---|---|---|---|---|---|---|---|---|---|
| S0 (closes 1 Jan) | 30,000 | 0 | 0 | 0 | 0 | 30,000 | 2,500 | 0 | 21,207 (24 Jan) |
| S1 (closes 1 Feb) | 0 | 0 | 0 | 930,000 | 0 | 30,000 | 2,500 | 3 | 21,238 (24 Feb) |

The sum is kept and the flag is set as in E1; the interest is 0.

## E20: the highest rate

Run: rate 10,000, `DAYS = 60` (`C = 2`). Purchases: 30,000 cleared 1 Jan 15:15. Payments: none.

| Statement | `purchases` | `payments` | `late_fee` | `interest_sum` | *interest* | `new_balance` | `minimum_due` | `flags` | `due_day` |
|---|---|---|---|---|---|---|---|---|---|
| S0 (closes 1 Jan) | 30,000 | 0 | 0 | 0 | 0 | 30,000 | 2,500 | 0 | 21,207 (24 Jan) |
| S1 (closes 1 Feb) | 0 | 0 | 0 | 930,000 | 2,547 | 32,547 | 2,872 | 3 | 21,238 (24 Feb) |

930,000 × 10,000 / 3,650,000 is 2,547.94. The minimum is `325 + 2,547 = 2,872`.

## E21: a cycle with 29 February

Run: rate 2,499, `DAYS = 91` (`C = 3`). Purchases: 30,000 cleared 1 Jan 15:15. Payments: none.

| Statement | `purchases` | `payments` | `late_fee` | `interest_sum` | *interest* | `new_balance` | `minimum_due` | `flags` | `due_day` |
|---|---|---|---|---|---|---|---|---|---|
| S0 (closes 1 Jan) | 30,000 | 0 | 0 | 0 | 0 | 30,000 | 2,500 | 0 | 21,207 (24 Jan) |
| S1 (closes 1 Feb) | 0 | 0 | 0 | 930,000 | 636 | 30,636 | 2,500 | 3 | 21,238 (24 Feb) |
| S2 (closes 1 Mar) | 0 | 0 | 0 | 888,444 | 608 | 31,244 | 2,500 | 3 | 21,267 (24 Mar) |

`30,000 × 31 = 930,000` and `30,636 × 29 = 888,444`: the cycle of S2 has 29 days, 2 February to 1 March 2028, and the divisor stays 3,650,000.

## E22: a late fee bears interest

Run: rate 2,400, `DAYS = 91` (`C = 3`), late fees 3,000 and 4,100. Purchases: 600,000 cleared 1 Jan 15:15. Payments: none.

| Statement | `purchases` | `payments` | `late_fee` | `interest_sum` | *interest* | `new_balance` | `minimum_due` | `flags` | `due_day` |
|---|---|---|---|---|---|---|---|---|---|
| S0 (closes 1 Jan) | 600,000 | 0 | 0 | 0 | 0 | 600,000 | 6,000 | 0 | 21,207 (24 Jan) |
| S1 (closes 1 Feb) | 0 | 0 | 3,000 | 18,624,000 | 12,245 | 615,245 | 21,397 | 3 | 21,238 (24 Feb) |
| S2 (closes 1 Mar) | 0 | 0 | 4,100 | 17,866,705 | 11,747 | 631,092 | 22,157 | 3 | 21,267 (24 Mar) |

After the TICK at 25 Jan 00:00, LEDGER: `posted_balance` 603,000, `cycle_purchases` 0, `cycle_payments` 0, `past_due` 1, `cycle_late_fee` 3,000, `interest_sum` 13,800,000, `grace` 2, `cycles_closed` 1.

After the TICK at 26 Jan 00:00, LEDGER: `posted_balance` 603,000, `cycle_purchases` 0, `cycle_payments` 0, `past_due` 1, `cycle_late_fee` 3,000, `interest_sum` 14,403,000, `grace` 2, `cycles_closed` 1.

The fee of 3,000 is charged by the due test of 24 January and owed from 25 January: `600,000 × 31 + 3,000 × 8 = 18,624,000`. The minimum of S1 is `6,152 + 3,000 + 12,245 = 21,397`. In the next cycle `615,245 × 29 + 4,100 × 6 = 17,866,705`.

## E23: minimum paid, balance not

Run: rate 2,400, `DAYS = 60` (`C = 2`), late fees 3,000 and 4,100. Purchases: 200,000 cleared 1 Jan 15:15. Payments: 2,500 at 20 Jan 12:00.

| Statement | `purchases` | `payments` | `late_fee` | `interest_sum` | *interest* | `new_balance` | `minimum_due` | `flags` | `due_day` |
|---|---|---|---|---|---|---|---|---|---|
| S0 (closes 1 Jan) | 200,000 | 0 | 0 | 0 | 0 | 200,000 | 2,500 | 0 | 21,207 (24 Jan) |
| S1 (closes 1 Feb) | 0 | 2,500 | 0 | 6,122,500 | 4,025 | 201,525 | 6,040 | 2 | 21,238 (24 Feb) |

`197,500 × 31 = 6,122,500`: no fee, no `PAST_DUE`, and interest all the same.

## E24: the full balance contains the fee and the interest

Run: rate 3,650, `DAYS = 121` (`C = 4`), late fees 3,000 and 4,100. Purchases: 30,000 cleared 1 Jan 15:15. Payments: 33,450 at 20 Feb 12:00; 602 at 10 Mar 12:00.

| Statement | `purchases` | `payments` | `late_fee` | `interest_sum` | *interest* | `new_balance` | `minimum_due` | `flags` | `due_day` |
|---|---|---|---|---|---|---|---|---|---|
| S0 (closes 1 Jan) | 30,000 | 0 | 0 | 0 | 0 | 30,000 | 2,500 | 0 | 21,207 (24 Jan) |
| S1 (closes 1 Feb) | 0 | 0 | 2,500 | 950,000 | 950 | 33,450 | 3,784 | 3 | 21,238 (24 Feb) |
| S2 (closes 1 Mar) | 0 | 33,450 | 0 | 602,100 | 602 | 602 | 602 | 0 | 21,267 (24 Mar) |
| S3 (closes 1 Apr) | 0 | 602 | 0 | 0 | 0 | 0 | 0 | 0 | 21,298 (24 Apr) |

`30,000 × 31 + 2,500 × 8 = 950,000`. S1 is paid to the cent, fee and interest included. S2 still carries the interest of 2 to 19 February, `33,450 × 18 = 602,100`. S3 is free.

## E25: the year to date

Run: rate 3,650, `DAYS = 123` (`C = 4`), `START_DAY = 21,458` (2028-10-01), late fees 3,000 and 4,100. Purchases: 30,000 cleared 1 Oct 15:15. Payments: none.

| Statement | `purchases` | `payments` | `late_fee` | `interest_sum` | *interest* | `new_balance` | `minimum_due` | `flags` | `due_day` |
|---|---|---|---|---|---|---|---|---|---|
| S0 (closes 1 Oct) | 30,000 | 0 | 0 | 0 | 0 | 30,000 | 2,500 | 0 | 21,481 (24 Oct) |
| S1 (closes 1 Nov) | 0 | 0 | 2,500 | 950,000 | 950 | 33,450 | 3,784 | 3 | 21,512 (24 Nov) |
| S2 (closes 1 Dec) | 0 | 0 | 3,784 | 1,029,988 | 1,029 | 38,263 | 5,195 | 3 | 21,542 (24 Dec) |
| S3 (closes 1 Jan) | 0 | 0 | 4,100 | 1,218,953 | 1,218 | 43,581 | 5,753 | 3 | 21,573 (24 Jan) |

`30,000 × 31 + 2,500 × 8 = 950,000`, `33,450 × 30 + 3,784 × 7 = 1,029,988` and `38,263 × 31 + 4,100 × 8 = 1,218,953`. The fee of S2 is capped by the minimum of S1, `334 + 2,500 + 950 = 3,784`, which has the interest in it. Three statements close in 2028 and one on 1 January 2029: the totals of interest for the calendar year to date are 0, 950, 1,979 and 1,218, those of late fees 0, 2,500, 6,284 and 4,100.

## E26: a purchase in the last window of a day

Run: rate 3,650, `DAYS = 91` (`C = 3`). Purchases: 30,000 cleared 1 Jan 15:15; 5,000 cleared 10 Feb 23:59:59. Payments: 30,930 at 5 Feb 12:00.

| Statement | `purchases` | `payments` | `late_fee` | `interest_sum` | *interest* | `new_balance` | `minimum_due` | `flags` | `due_day` |
|---|---|---|---|---|---|---|---|---|---|
| S0 (closes 1 Jan) | 30,000 | 0 | 0 | 0 | 0 | 30,000 | 2,500 | 0 | 21,207 (24 Jan) |
| S1 (closes 1 Feb) | 0 | 0 | 0 | 930,000 | 930 | 30,930 | 2,500 | 3 | 21,238 (24 Feb) |
| S2 (closes 1 Mar) | 5,000 | 30,930 | 0 | 197,790 | 197 | 5,197 | 2,500 | 0 | 21,267 (24 Mar) |

The clearing is posted by the TICK at 00:00 that ends 10 February, so it is owed on that day: `30,930 × 3 + 5,000 × 21 = 197,790`.

## E27: the same purchase in the first window of the next day

Run: rate 3,650, `DAYS = 91` (`C = 3`). Purchases: 30,000 cleared 1 Jan 15:15; 5,000 cleared 11 Feb 00:00. Payments: 30,930 at 5 Feb 12:00.

| Statement | `purchases` | `payments` | `late_fee` | `interest_sum` | *interest* | `new_balance` | `minimum_due` | `flags` | `due_day` |
|---|---|---|---|---|---|---|---|---|---|
| S0 (closes 1 Jan) | 30,000 | 0 | 0 | 0 | 0 | 30,000 | 2,500 | 0 | 21,207 (24 Jan) |
| S1 (closes 1 Feb) | 0 | 0 | 0 | 930,000 | 930 | 30,930 | 2,500 | 3 | 21,238 (24 Feb) |
| S2 (closes 1 Mar) | 5,000 | 30,930 | 0 | 192,790 | 192 | 5,192 | 2,500 | 0 | 21,267 (24 Mar) |

One day less than E26: `30,930 × 3 + 5,000 × 20 = 192,790`.

## E28: one step closes several days, S at midnight

Run: rate 3,650, `DAYS = 91` (`C = 3`). Purchases: 30,000 cleared 1 Jan 15:15; 5,000 cleared 8 Feb 15:15. Payments: 30,000 at 12 Feb 12:00. No TICK after 5 Feb 00:00 and before 15 Feb 00:00.

| Statement | `purchases` | `payments` | `late_fee` | `interest_sum` | *interest* | `new_balance` | `minimum_due` | `flags` | `due_day` |
|---|---|---|---|---|---|---|---|---|---|
| S0 (closes 1 Jan) | 30,000 | 0 | 0 | 0 | 0 | 30,000 | 2,500 | 0 | 21,207 (24 Jan) |
| S1 (closes 1 Feb) | 0 | 0 | 0 | 930,000 | 930 | 30,930 | 2,500 | 3 | 21,238 (24 Feb) |
| S2 (closes 1 Mar) | 5,000 | 30,000 | 0 | 201,970 | 201 | 6,131 | 2,500 | 2 | 21,267 (24 Mar) |

The TICK at 15 Feb 00:00 closes 5 to 14 February. The purchase it posts is owed on the last of these days only, and the payment it credits counts on all ten: `30,930 × 3 + 930 × 9 + 5,930 × 17 = 201,970`.

## E29: one step closes several days, S after midnight

Run: rate 3,650, `DAYS = 91` (`C = 3`). Purchases: 30,000 cleared 1 Jan 15:15; 5,000 cleared 8 Feb 15:15. Payments: 30,000 at 12 Feb 12:00. No TICK after 5 Feb 00:00 and before 15 Feb 01:00.

| Statement | `purchases` | `payments` | `late_fee` | `interest_sum` | *interest* | `new_balance` | `minimum_due` | `flags` | `due_day` |
|---|---|---|---|---|---|---|---|---|---|
| S0 (closes 1 Jan) | 30,000 | 0 | 0 | 0 | 0 | 30,000 | 2,500 | 0 | 21,207 (24 Jan) |
| S1 (closes 1 Feb) | 0 | 0 | 0 | 930,000 | 930 | 30,930 | 2,500 | 3 | 21,238 (24 Feb) |
| S2 (closes 1 Mar) | 5,000 | 30,000 | 0 | 196,970 | 196 | 6,126 | 2,500 | 2 | 21,267 (24 Mar) |

As E28, but the step stands at 01:00. Its window ends on 15 February, so the purchase is owed on none of the closed days: `30,930 × 3 + 930 × 10 + 5,930 × 16 = 196,970`.

## E30: the due day inside a step

Run: rate 3,650, `DAYS = 60` (`C = 2`). Purchases: 30,000 cleared 1 Jan 15:15. Payments: 30,000 at 26 Jan 12:00. No TICK after 21 Jan 00:00 and before 28 Jan 00:00.

| Statement | `purchases` | `payments` | `late_fee` | `interest_sum` | *interest* | `new_balance` | `minimum_due` | `flags` | `due_day` |
|---|---|---|---|---|---|---|---|---|---|
| S0 (closes 1 Jan) | 30,000 | 0 | 0 | 0 | 0 | 30,000 | 2,500 | 0 | 21,207 (24 Jan) |
| S1 (closes 1 Feb) | 0 | 30,000 | 0 | 0 | 0 | 0 | 0 | 0 | 21,238 (24 Feb) |

One step closes 21 to 27 January. The test of 24 January finds the payment of 26 January and passes: grace is kept, in the cardholder's favour.

## E31: the due day inside a step, nothing paid

Run: rate 3,650, `DAYS = 60` (`C = 2`). Purchases: 30,000 cleared 1 Jan 15:15; 1,000 cleared 22 Jan 15:15. Payments: none. No TICK after 21 Jan 00:00 and before 28 Jan 00:00.

| Statement | `purchases` | `payments` | `late_fee` | `interest_sum` | *interest* | `new_balance` | `minimum_due` | `flags` | `due_day` |
|---|---|---|---|---|---|---|---|---|---|
| S0 (closes 1 Jan) | 30,000 | 0 | 0 | 0 | 0 | 30,000 | 2,500 | 0 | 21,207 (24 Jan) |
| S1 (closes 1 Feb) | 1,000 | 0 | 0 | 936,000 | 936 | 31,936 | 2,500 | 3 | 21,238 (24 Feb) |

The purchase that the step posts at midnight is owed from 27 January on: `30,000 × 31 + 1,000 × 6 = 936,000`.

## E32: a statement cut late

Run: rate 3,650, `DAYS = 60` (`C = 2`). Purchases: 30,000 cleared 1 Jan 15:15. Payments: none. No TICK after 1 Jan 23:00 and before 6 Jan 00:00.

| Statement | `purchases` | `payments` | `late_fee` | `interest_sum` | *interest* | `new_balance` | `minimum_due` | `flags` | `due_day` |
|---|---|---|---|---|---|---|---|---|---|
| S0 (closes 1 Jan, cut 6 Jan) | 30,000 | 0 | 0 | 0 | 0 | 30,000 | 2,500 | 0 | 21,238 (24 Feb) |
| S1 (closes 1 Feb) | 0 | 0 | 0 | 0 | 0 | 30,000 | 2,500 | 0 | 21,238 (24 Feb) |

S0 is cut on 6 January and due on 24 February, 49 days later and after the next close. It is never tested, so the cycles of S1 and S2 begin free.

## E33: a statement cut late and tested

Run: rate 3,650, `DAYS = 60` (`C = 2`). Purchases: 30,000 cleared 1 Jan 15:15. Payments: none. No TICK after 1 Jan 23:00 and before 3 Jan 00:00.

| Statement | `purchases` | `payments` | `late_fee` | `interest_sum` | *interest* | `new_balance` | `minimum_due` | `flags` | `due_day` |
|---|---|---|---|---|---|---|---|---|---|
| S0 (closes 1 Jan, cut 3 Jan) | 30,000 | 0 | 0 | 0 | 0 | 30,000 | 2,500 | 0 | 21,207 (24 Jan) |
| S1 (closes 1 Feb) | 0 | 0 | 0 | 900,000 | 900 | 30,900 | 2,500 | 3 | 21,238 (24 Feb) |

S0 closes on 1 January, is cut on 3 January and due on 24 January. The day before the cut is free: `30,000 × 22 + 30,000 × 8 = 900,000`.

## E34: days after the last close of the range

Run: rate 3,650, `DAYS = 60` (`C = 2`). Purchases: 30,000 cleared 1 Jan 15:15. Payments: none.

| Statement | `purchases` | `payments` | `late_fee` | `interest_sum` | *interest* | `new_balance` | `minimum_due` | `flags` | `due_day` |
|---|---|---|---|---|---|---|---|---|---|
| S0 (closes 1 Jan) | 30,000 | 0 | 0 | 0 | 0 | 30,000 | 2,500 | 0 | 21,207 (24 Jan) |
| S1 (closes 1 Feb) | 0 | 0 | 0 | 930,000 | 930 | 30,930 | 2,500 | 3 | 21,238 (24 Feb) |

After the TICK at 1 Mar 00:00, LEDGER: `posted_balance` 30,930, `cycle_purchases` 0, `cycle_payments` 0, `past_due` 1, `cycle_late_fee` 0, `interest_sum` 866,040, `grace` 3, `cycles_closed` 2.

The sum of 2 to 29 February stays on LEDGER and is on no statement: `30,930 × 28 = 866,040`.

## E35: an opening after a purchase

Run: rate 3,650, `DAYS = 60` (`C = 2`), opened 1 Jan 20:00. Purchases: 30,000 cleared 1 Jan 15:15. Payments: none.

| Statement | `purchases` | `payments` | `late_fee` | `interest_sum` | *interest* | `new_balance` | `minimum_due` | `flags` | `due_day` |
|---|---|---|---|---|---|---|---|---|---|
| S0 (closes 1 Jan) | 30,000 | 0 | 0 | 0 | 0 | 30,000 | 2,500 | 0 | 21,207 (24 Jan) |
| S1 (closes 1 Feb) | 0 | 0 | 0 | 930,000 | 930 | 30,930 | 2,500 | 3 | 21,238 (24 Feb) |

The account is not open when the request arrives, so the request is declined, and the clearing is posted with `NO_APPROVAL`. It is part of S0 like any purchase and costs nothing in the first cycle.

## E36: a long first cycle

Run: rate 3,650, `DAYS = 91` (`C = 3`), cycle day 28. Purchases: 30,000 cleared 1 Jan 15:15. Payments: none.

| Statement | `purchases` | `payments` | `late_fee` | `interest_sum` | *interest* | `new_balance` | `minimum_due` | `flags` | `due_day` |
|---|---|---|---|---|---|---|---|---|---|
| S0 (closes 28 Jan) | 30,000 | 0 | 0 | 0 | 0 | 30,000 | 2,500 | 0 | 21,237 (23 Feb) |
| S1 (closes 28 Feb) | 0 | 0 | 0 | 930,000 | 930 | 30,930 | 2,500 | 3 | 21,266 (23 Mar) |
| S2 (closes 28 Mar) | 0 | 0 | 0 | 896,970 | 896 | 31,826 | 2,500 | 3 | 21,297 (23 Apr) |

The first cycle runs from 1 to 28 January and is free however long it is. The next has 31 days, 29 January to 28 February, and the one after it 29: `30,930 × 29 = 896,970`.

## E37: one step closes two cycles

Run: rate 3,650, `DAYS = 91` (`C = 3`). Purchases: 30,000 cleared 1 Jan 15:15; 4,000 cleared 10 Feb 15:15. Payments: none. No TICK after 24 Jan 23:00 and before 2 Mar 00:00.

| Statement | `purchases` | `payments` | `late_fee` | `interest_sum` | *interest* | `new_balance` | `minimum_due` | `flags` | `due_day` |
|---|---|---|---|---|---|---|---|---|---|
| S0 (closes 1 Jan) | 30,000 | 0 | 0 | 0 | 0 | 30,000 | 2,500 | 0 | 21,207 (24 Jan) |
| S1 (closes 1 Feb, cut 2 Mar) | 4,000 | 0 | 0 | 930,000 | 930 | 34,930 | 2,500 | 3 | 21,267 (24 Mar) |
| S2 (closes 1 Mar) | 0 | 0 | 0 | 900,970 | 900 | 35,830 | 2,500 | 0 | 21,267 (24 Mar) |

The TICK at 2 March closes 24 January to 1 March: the test of S0 fails, S1 is cut and then S2. The purchase is on S1, because the step posts it, and is owed on 1 March only, the last day of S2. S1 is `30,000 × 31 = 930,000`, S2 `30,930 × 28 + 34,930 × 1 = 900,970`. S1 is due on 24 March like S2 and is never tested, so S2 has `flags` 0.

## E38: grace lost twice, minimum paid each time

Run: rate 2,400, `DAYS = 91` (`C = 3`), late fees 3,000 and 4,100. Purchases: 200,000 cleared 1 Jan 15:15. Payments: 2,500 at 20 Jan 12:00; 6,040 at 20 Feb 12:00.

| Statement | `purchases` | `payments` | `late_fee` | `interest_sum` | *interest* | `new_balance` | `minimum_due` | `flags` | `due_day` |
|---|---|---|---|---|---|---|---|---|---|
| S0 (closes 1 Jan) | 200,000 | 0 | 0 | 0 | 0 | 200,000 | 2,500 | 0 | 21,207 (24 Jan) |
| S1 (closes 1 Feb) | 0 | 2,500 | 0 | 6,122,500 | 4,025 | 201,525 | 6,040 | 2 | 21,238 (24 Feb) |
| S2 (closes 1 Mar) | 0 | 6,040 | 0 | 5,777,785 | 3,799 | 199,284 | 5,791 | 2 | 21,267 (24 Mar) |

After the TICK at 24 Feb 00:00, LEDGER: `posted_balance` 195,485, `cycle_purchases` 0, `cycle_payments` 6,040, `past_due` 0, `cycle_late_fee` 0, `interest_sum` 4,409,390, `grace` 1, `cycles_closed` 2.

After the TICK at 25 Feb 00:00, LEDGER: `posted_balance` 195,485, `cycle_purchases` 0, `cycle_payments` 6,040, `past_due` 0, `cycle_late_fee` 0, `interest_sum` 4,604,875, `grace` 3, `cycles_closed` 2.

S0 and S1 are each paid their minimum, so there is no fee. The minimum of S0 has no interest in it, and the balance rises to 201,525. That of S1 contains its 4,025, and the balance falls to 199,284. The cycle of S2 began charged, so its failed test adds nothing at the due day: `201,525 × 18 + 195,485 × 11 = 5,777,785`.

## E39: openings that are accepted and refused

An `ACCOUNT_OPEN` for slot 1 with limit 50,000 and cycle day 1, stamped 23:00 on the day before the range, otherwise valid:

| Run | `rate` | Byte set to 1 | Outcome |
|---|---|---|---|
| `R = 8` | 10,000 | — | accepted, `AUTH.rate` 10,000 |
| `R = 8` | 0 | — | accepted, `AUTH.rate` 0 |
| `R = 8` | 10,001 | — | dead-lettered |
| `R = 8` | 65,535 | — | dead-lettered |
| `R = 8` | 2,499 | 65 | dead-lettered |
| `R = 8` | 2,499 | 68 | dead-lettered |
| `R = 8` | 2,499 | 127 | dead-lettered |
| `R = 7` | 1 | — | dead-lettered |

A dead letter has `dlq_reason` 11 and `dlq_op_index` 0, and AUTH slot 1 stays zero. Below version 8 the bytes 65 to 127 must all be zero.

## E40: a repeated opening

An opening of slot 1 with limit 50,000, cycle day 1 and `rate` 2,499 is followed by one with limit 90,000, cycle day 7 and `rate` 1. The second is accepted and changes nothing: `credit_limit` 50,000, `cycle_day` 1, `rate` 2,499. A third with `rate` 10,001 is dead-lettered with `dlq_reason` 11, although the slot it addresses is open.

## E41: a known-answer record

`ACCOUNT_OPEN` for account 0, limit 50,000, cycle day 1, `rate` 2,499, `sequence_id` 1, at 2027-12-31T23:00:00Z (`1,830,294,000,000,000,000`):

```
010000000000000000608718b2826619
01000000010001a050c3000000000000
0000000000000000c7435efc01000000
00000000000000000000000000000000
0100c309000000000000000000000000
00000000000000000000000000000000   (three times)
```

`record_crc32 = 0xFC5E43C7`.

## E42: a rate for each account

E1, with account 1 opened like account 0 but at rate 1,999, and with the same purchase at the same times (issuer 2). S1 of account 0 is that of E1. S1 of account 1 has `interest_sum` 930,000, interest 509 (930,000 × 1,999 / 3,650,000 is 509.33), `new_balance` 30,509, `minimum_due` 2,500, `flags` 3.

## E43: interest uses up open-to-buy

E1 with limit 31,000. After the TICK at 1 Feb 23:00 `open_to_buy` is 1,000; after that at 2 Feb 00:00 it is `31,000 − 30,930 = 70`. On 3 February a request for 71 is answered 2, `DECLINED_FUNDS`, and one for 70 after it is `APPROVED`.

## E44: version 7 and version 8 at a rate of 0

The stream of E19 in a run with `R = 7` and in one with `R = 8`. S1 at version 7 has `new_balance` 30,000, `minimum_due` 2,500, `flags` 1 and bytes 56 to 63 zero. At version 8 it has the same `new_balance` and `minimum_due`, `flags` 3 and `interest_sum` 930,000. Egress and dead letters are equal, and so is every other byte of every slot but `LEDGER.interest_sum` and `LEDGER.grace`.

## E45: the interest of a cycle by itself

`q` is the `interest_sum` of a charged cycle.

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

615,000 is the sum of comment 54(a)(1)-6.i: `10,000 × 30 + 15,000 × 21 = 615,000`, the unpaid part on the 30 days of April and the purchase on the 21 days from 10 April. In the last row the product is 4.6 × 10^22, beyond 64 bits. No stream of this size is given; the row tests the arithmetic.

## E46: the minimum payment by itself

`b` is `new_balance`, `f` the late fee, `i` the interest of the cycle.

| `b` | `f` | `i` | `minimum_due` | Decided by |
|---|---|---|---|---|
| −1 | 0 | 0 | 0 | nothing is owed |
| 0 | 0 | 0 | 0 | nothing is owed |
| 1 | 0 | 1 | 1 | the balance |
| 2,500 | 0 | 930 | 2,500 | `25 + 930 = 955` is below 2,500 |
| 30,930 | 0 | 930 | 2,500 | `309 + 930 = 1,239` |
| 163,200 | 0 | 868 | 2,500 | `1,632 + 868 = 2,500` exactly |
| 163,200 | 0 | 869 | 2,501 | `1,632 + 869 = 2,501` |
| 200,000 | 0 | 3,945 | 5,945 | `2,000 + 3,945 = 5,945` |
| 615,245 | 3,000 | 12,245 | 21,397 | `6,152 + 3,000 + 12,245 = 21,397`; `b / 100` drops 45 |
| 9,000 | 2,500 | 6,500 | 9,000 | `90 + 2,500 + 6,500 = 9,090`; the balance is less |
| 5,000,000,000 | 65,535 | 49,999,999 | 99,999,999 | `MAX_AMOUNT` |

## E47: a statement shown as text

S2 of E25 (rate 3,650): Annual Percentage Rate 36.50%; Balance Subject to Interest Rate 1,029,988, the sum of the daily balances in cent-days; Total Interest 1,029 for the period and 1,979 for the calendar year to date; no date for avoiding interest, because its `flags` is 3, and the statement that payment by the due day does not avoid interest on the new balance. For S3 the two totals are 1,218 and 1,218.

## E48: a payment in the last window of a day in a charged cycle

Run: rate 3,650, `DAYS = 60` (`C = 2`). Purchases: 30,000 cleared 1 Jan 15:15. Payments: 1,000 at 28 Jan 23:30.

| Statement | `purchases` | `payments` | `late_fee` | `interest_sum` | *interest* | `new_balance` | `minimum_due` | `flags` | `due_day` |
|---|---|---|---|---|---|---|---|---|---|
| S0 (closes 1 Jan) | 30,000 | 0 | 0 | 0 | 0 | 30,000 | 2,500 | 0 | 21,207 (24 Jan) |
| S1 (closes 1 Feb) | 0 | 1,000 | 0 | 925,000 | 925 | 29,925 | 2,500 | 3 | 21,238 (24 Feb) |

The TICK at 29 Jan 00:00 credits the payment and closes 28 January, so the payment counts on the 28th: `30,000 × 26 + 29,000 × 5 = 925,000`. A count that begins with the day of the TICK gives `30,000 × 27 + 29,000 × 4 = 926,000`.

## E49: an opening inside a step of several days

Run: rate 3,650, `DAYS = 60` (`C = 2`), opened 5 Jan 12:00. Purchases: 1,000 cleared 1 Jan 15:15. Payments: none. No TICK after 3 Jan 00:00 and before 6 Jan 00:00.

| Statement | `purchases` | `payments` | `late_fee` | `interest_sum` | *interest* | `new_balance` | `minimum_due` | `flags` | `due_day` |
|---|---|---|---|---|---|---|---|---|---|
| S0 (closes 1 Feb) | 1,000 | 0 | 0 | 0 | 0 | 1,000 | 1,000 | 0 | 21,238 (24 Feb) |

After the TICK at 3 Jan 00:00, LEDGER: `posted_balance` 1,000, `cycle_purchases` 1,000, `cycle_payments` 0, `past_due` 0, `cycle_late_fee` 0, `interest_sum` 0, `grace` 0, `cycles_closed` 0.

After the TICK at 6 Jan 00:00, LEDGER: `posted_balance` 1,000, `cycle_purchases` 1,000, `cycle_payments` 0, `past_due` 0, `cycle_late_fee` 0, `interest_sum` 3,000, `grace` 0, `cycles_closed` 0.

On 1 and 2 January the account is not open and nothing is added. The TICK at 6 January closes 3, 4 and 5 January with the account open, and all three count, `1,000 × 3 = 3,000`, though the opening is stamped on the 5th. From version 18 on the opening day is stored, and the account is open from it on, here on the 5th alone, and `1,000 × 1 = 1,000` is added. The first cycle is free, so the sum is dropped.

## E50: a step after midnight closes a cycle and further days

Run: rate 3,650, `DAYS = 60` (`C = 2`). Purchases: 30,000 cleared 1 Jan 15:15; 5,000 cleared 1 Feb 13:00. Payments: none. No TICK after 1 Feb 13:00 and before 4 Feb 01:00.

| Statement | `purchases` | `payments` | `late_fee` | `interest_sum` | *interest* | `new_balance` | `minimum_due` | `flags` | `due_day` |
|---|---|---|---|---|---|---|---|---|---|
| S0 (closes 1 Jan) | 30,000 | 0 | 0 | 0 | 0 | 30,000 | 2,500 | 0 | 21,207 (24 Jan) |
| S1 (closes 1 Feb, cut 4 Feb) | 5,000 | 0 | 0 | 930,000 | 930 | 35,930 | 2,500 | 3 | 21,267 (24 Mar) |

After the TICK at 4 Feb 01:00, LEDGER: `posted_balance` 35,930, `cycle_purchases` 0, `cycle_payments` 0, `past_due` 0, `cycle_late_fee` 0, `interest_sum` 61,860, `grace` 1, `cycles_closed` 2.

After the TICK at 5 Feb 00:00, LEDGER: `posted_balance` 35,930, `cycle_purchases` 0, `cycle_payments` 0, `past_due` 0, `cycle_late_fee` 0, `interest_sum` 97,790, `grace` 1, `cycles_closed` 2.

The step closes 1, 2 and 3 February and posts the 5,000 on the 4th. They are left out of all three days, also of 2 and 3 February, although `new_balance` of S1 contains them: `30,930 × 2 = 61,860`. From 4 February on they are owed, `61,860 + 35,930 = 97,790`. The addition of 2 February reads the `grace` that the close of 1 February left, 1.

## E51: what a statement says about avoiding interest

Statements of other examples, shown as text:

| Statement | `flags` | `new_balance` | rate | Shown |
|---|---|---|---|---|
| S0 of E24 | 0 | 30,000 | 3,650 | the date 2028-01-24 |
| S1 of E24 | 3 | 33,450 | 3,650 | no date; payment by the due day does not avoid interest |
| S2 of E24 | 0 | 602 | 3,650 | the date 2028-03-24 |
| S3 of E24 | 0 | 0 | 3,650 | neither |
| S0 of E9 | 0 | −3,000 | 3,650 | neither |
| S1 of E19 | 3 | 30,000 | 0 | neither |

S1 of E24 is paid to the cent on 20 February, four days before its due day, and S2 charges 602 all the same: a date on S1 would promise what the rules do not keep. A payment of S0 or of S2 in full by the date shown keeps the next cycle free, as S3 is after S2.

## E52: VI5 and its input

The stream of E48, judged at the barrier of 2 Feb 00:00. The wrong table has `interest_sum` 926,000 on S1 (slot 6), and `new_balance`, `posted_balance` and `open_to_buy` that agree with an interest of 926.

| Table | Ingress before the barrier given | VI5 |
|---|---|---|
| right | no | skipped |
| right | yes | holds |
| wrong | no | skipped |
| wrong | yes | violated at slot 6 |

Every other invariant holds in both tables: they read the sum that is wrong. In a run with `R = 7` no line of the report names VI1 to VI6.

## E53: the balance completed after the due day

Run: rate 3,650, `DAYS = 60` (`C = 2`). Purchases: 30,000 cleared 1 Jan 15:15. Payments: 2,500 at 20 Jan 12:00; 27,500 at 26 Jan 12:00.

| Statement | `purchases` | `payments` | `late_fee` | `interest_sum` | *interest* | `new_balance` | `minimum_due` | `flags` | `due_day` |
|---|---|---|---|---|---|---|---|---|---|
| S0 (closes 1 Jan) | 30,000 | 0 | 0 | 0 | 0 | 30,000 | 2,500 | 0 | 21,207 (24 Jan) |
| S1 (closes 1 Feb) | 0 | 30,000 | 0 | 660,000 | 660 | 660 | 660 | 2 | 21,238 (24 Feb) |

After the TICK at 26 Jan 00:00, LEDGER: `posted_balance` 27,500, `cycle_purchases` 0, `cycle_payments` 2,500, `past_due` 0, `cycle_late_fee` 0, `interest_sum` 660,000, `grace` 2, `cycles_closed` 1.

After the TICK at 27 Jan 00:00, LEDGER: `posted_balance` 0, `cycle_purchases` 0, `cycle_payments` 30,000, `past_due` 0, `cycle_late_fee` 0, `interest_sum` 660,000, `grace` 2, `cycles_closed` 1.

The minimum was paid in time and the rest two days late. Bit 1 of `grace` stays: `27,500 × 24 = 660,000`. A table with `grace` 0 at 27 Jan 00:00 satisfies VI1 to VI4, because `cycle_payments` has reached `new_balance`; compared with the table of 26 Jan 00:00 it violates VI6.

## E54: a purchase cleared in two parts in one cycle

Run: rate 3,650, `DAYS = 60` (`C = 2`). Purchases: 30,000 cleared 1 Jan 15:15; request 1 of 10,000 at 10 Jan 12:00, part 0 of 4,000 at 12 Jan 15:15, final part 1 of 6,000 at 15 Jan 15:15. Payments: none.

| Statement | `purchases` | `payments` | `late_fee` | `interest_sum` | *interest* | `new_balance` | `minimum_due` | `flags` | `due_day` |
|---|---|---|---|---|---|---|---|---|---|
| S0 (closes 1 Jan) | 30,000 | 0 | 0 | 0 | 0 | 30,000 | 2,500 | 0 | 21,207 (24 Jan) |
| S1 (closes 1 Feb) | 10,000 | 0 | 0 | 1,122,000 | 1,122 | 41,122 | 2,500 | 3 | 21,238 (24 Feb) |

After the TICK at 20 Jan 00:00, LEDGER: `posted_balance` 40,000, `cycle_purchases` 10,000, `cycle_payments` 0, `past_due` 0, `cycle_late_fee` 0, `interest_sum` 62,000, `grace` 0, `cycles_closed` 1.

After the TICK at 28 Jan 00:00, LEDGER: `posted_balance` 40,000, `cycle_purchases` 10,000, `cycle_payments` 0, `past_due` 1, `cycle_late_fee` 0, `interest_sum` 922,000, `grace` 2, `cycles_closed` 1.

Each part costs from its own posting day: `30,000 × 31 + 4,000 × 21 + 6,000 × 18 = 1,122,000`. While the cycle is free the parts alone are added, `4,000 × 8 + 6,000 × 5 = 62,000` up to 19 January. A program that dates the whole purchase by its last part gives `30,000 × 31 + 10,000 × 18 = 1,110,000`, and by its first `30,000 × 31 + 10,000 × 21 = 1,140,000`.

## E55: the parts in two cycles

Run: rate 3,650, `DAYS = 91` (`C = 3`). Purchases: 30,000 cleared 1 Jan 15:15; request 1 of 10,000 at 30 Jan 12:00, part 0 of 4,000 at 31 Jan 15:15, final part 1 of 6,000 at 3 Feb 15:15. Payments: none.

| Statement | `purchases` | `payments` | `late_fee` | `interest_sum` | *interest* | `new_balance` | `minimum_due` | `flags` | `due_day` |
|---|---|---|---|---|---|---|---|---|---|
| S0 (closes 1 Jan) | 30,000 | 0 | 0 | 0 | 0 | 30,000 | 2,500 | 0 | 21,207 (24 Jan) |
| S1 (closes 1 Feb) | 4,000 | 0 | 0 | 938,000 | 938 | 34,938 | 2,500 | 3 | 21,238 (24 Feb) |
| S2 (closes 1 Mar) | 6,000 | 0 | 0 | 1,181,202 | 1,181 | 42,119 | 2,500 | 3 | 21,267 (24 Mar) |

S1 has the first part for 31 January and 1 February, `30,000 × 31 + 4,000 × 2 = 938,000`. In the cycle of S2 that part is in the balance of S1, and the second is owed from 3 February: `34,938 × 29 + 6,000 × 28 = 1,181,202`. `purchases` of each statement and its sum hold the same amounts.

## E56: a part posted after the hold has expired

Run: rate 3,650, `DAYS = 60` (`C = 2`). Purchases: 30,000 cleared 1 Jan 15:15; request 1 of 10,000 at 10 Jan 12:00, part 0 of 4,000 at 12 Jan 15:15, final part 1 of 6,000 at 20 Jan 15:15. Payments: none.

| Statement | `purchases` | `payments` | `late_fee` | `interest_sum` | *interest* | `new_balance` | `minimum_due` | `flags` | `due_day` |
|---|---|---|---|---|---|---|---|---|---|
| S0 (closes 1 Jan) | 30,000 | 0 | 0 | 0 | 0 | 30,000 | 2,500 | 0 | 21,207 (24 Jan) |
| S1 (closes 1 Feb) | 10,000 | 0 | 0 | 1,092,000 | 1,092 | 41,092 | 2,500 | 3 | 21,238 (24 Feb) |

After the TICK at 18 Jan 00:00, approval 1: `state` 4, `hold` 0, `posted` 4,000, `flags` 0.

After the TICK at 21 Jan 00:00, approval 1: `state` 4, `hold` 0, `posted` 10,000, `flags` 4.

The rest of the hold expires at 18 January. The second part is posted all the same, flagged `AFTER_END`, and owed from 20 January: `30,000 × 31 + 4,000 × 21 + 6,000 × 13 = 1,092,000`. Neither the hold, nor its end, nor the flag has a part in it.

## E57: a reversal

Run: rate 3,650, `DAYS = 60` (`C = 2`). Purchases: 30,000 cleared 1 Jan 15:15; request 1 of 10,000 at 10 Jan 12:00, part 0 of 4,000 at 12 Jan 15:15, reversal of 10,000 at 14 Jan 15:15. Payments: none.

| Statement | `purchases` | `payments` | `late_fee` | `interest_sum` | *interest* | `new_balance` | `minimum_due` | `flags` | `due_day` |
|---|---|---|---|---|---|---|---|---|---|
| S0 (closes 1 Jan) | 30,000 | 0 | 0 | 0 | 0 | 30,000 | 2,500 | 0 | 21,207 (24 Jan) |
| S1 (closes 1 Feb) | 4,000 | 0 | 0 | 1,014,000 | 1,014 | 35,014 | 2,500 | 3 | 21,238 (24 Feb) |

After the TICK at 15 Jan 00:00, approval 1: `state` 2, `hold` 0, `posted` 4,000, `flags` 2.

The merchant takes back all 10,000 after it has cleared 4,000. The hold ends, `OVER_CLEARED` is set, and no money returns: the part stays owed on every day, `30,000 × 31 + 4,000 × 21 = 1,014,000`. The sum is what it is without the reversal. A program that credits the 4,000 on 14 January gives `30,000 × 31 + 4,000 × 2 = 938,000`.

## E58: a second part posted by a step after midnight, in a charged cycle

Run: rate 3,650, `DAYS = 91` (`C = 3`). Purchases: 30,000 cleared 1 Jan 15:15; request 1 of 10,000 at 3 Feb 12:00, part 0 of 4,000 at 4 Feb 15:15, final part 1 of 6,000 at 8 Feb 15:15. Payments: none. No TICK after 5 Feb 00:00 and before 15 Feb 01:00.

| Statement | `purchases` | `payments` | `late_fee` | `interest_sum` | *interest* | `new_balance` | `minimum_due` | `flags` | `due_day` |
|---|---|---|---|---|---|---|---|---|---|
| S0 (closes 1 Jan) | 30,000 | 0 | 0 | 0 | 0 | 30,000 | 2,500 | 0 | 21,207 (24 Jan) |
| S1 (closes 1 Feb) | 0 | 0 | 0 | 930,000 | 930 | 30,930 | 2,500 | 3 | 21,238 (24 Feb) |
| S2 (closes 1 Mar) | 10,000 | 0 | 0 | 1,100,970 | 1,100 | 42,030 | 2,500 | 3 | 21,267 (24 Mar) |

After the TICK at 5 Feb 00:00, LEDGER: `posted_balance` 34,930, `interest_sum` 96,790, `grace` 1.

After the TICK at 15 Feb 01:00, LEDGER: `posted_balance` 40,930, `interest_sum` 446,090, `grace` 1.

The step at 15 Feb 01:00 closes 5 to 14 February and posts 6,000. That amount alone is left out of the ten days; the 4,000 of the first part, posted before, are owed on them: `30,930 × 29 + 4,000 × 27 + 6,000 × 16 = 1,100,970`, of which `30,930 × 3 + 4,000 × 1 = 96,790` before the step and `34,930 × 10 = 349,300` in it. A program that leaves out only approvals to which nothing was posted before charges the second part too, `349,300 + 6,000 × 10 = 409,300`. One that leaves out the whole `posted` of the approval gives `30,930 × 10 = 309,300`.

## E59: a second part posted by a step after midnight, in a free cycle

Run: rate 3,650, `DAYS = 60` (`C = 2`). Purchases: 30,000 cleared 1 Jan 15:15; request 1 of 1,000 at 20 Jan 12:00, part 0 of 400 at 20 Jan 15:15, final part 1 of 600 at 22 Jan 15:15. Payments: none. No TICK after 21 Jan 00:00 and before 23 Jan 01:00.

| Statement | `purchases` | `payments` | `late_fee` | `interest_sum` | *interest* | `new_balance` | `minimum_due` | `flags` | `due_day` |
|---|---|---|---|---|---|---|---|---|---|
| S0 (closes 1 Jan) | 30,000 | 0 | 0 | 0 | 0 | 30,000 | 2,500 | 0 | 21,207 (24 Jan) |
| S1 (closes 1 Feb) | 1,000 | 0 | 0 | 941,200 | 941 | 31,941 | 2,500 | 3 | 21,238 (24 Feb) |

After the TICK at 23 Jan 01:00, LEDGER: `cycle_purchases` 1,000, `interest_sum` 1,200, `grace` 0.

The step closes 21 and 22 January. It adds the first part for both, `400 × 3 = 1,200` with 20 January, and nothing of the second, which is owed from 23 January: `30,000 × 31 + 400 × 13 + 600 × 10 = 941,200`.

## E60: a repeated part

Run: rate 3,650, `DAYS = 60` (`C = 2`). Purchases: 30,000 cleared 1 Jan 15:15; request 1 of 10,000 at 10 Jan 12:00, part 0 of 4,000 at 12 Jan 15:15, part 0 of 5,000 at 13 Jan 15:15, final part 1 of 6,000 at 15 Jan 15:15. Payments: none.

| Statement | `purchases` | `payments` | `late_fee` | `interest_sum` | *interest* | `new_balance` | `minimum_due` | `flags` | `due_day` |
|---|---|---|---|---|---|---|---|---|---|
| S0 (closes 1 Jan) | 30,000 | 0 | 0 | 0 | 0 | 30,000 | 2,500 | 0 | 21,207 (24 Jan) |
| S1 (closes 1 Feb) | 10,000 | 0 | 0 | 1,122,000 | 1,122 | 41,122 | 2,500 | 3 | 21,238 (24 Feb) |

The second record with number 0 has no effect, whatever its amount. The sum is that of E54.

## E61: a hold costs nothing

Run: rate 3,650, `DAYS = 60` (`C = 2`). Purchases: 30,000 cleared 1 Jan 15:15; request 1 of 8,000 at 5 Jan 12:00. Payments: none.

| Statement | `purchases` | `payments` | `late_fee` | `interest_sum` | *interest* | `new_balance` | `minimum_due` | `flags` | `due_day` |
|---|---|---|---|---|---|---|---|---|---|
| S0 (closes 1 Jan) | 30,000 | 0 | 0 | 0 | 0 | 30,000 | 2,500 | 0 | 21,207 (24 Jan) |
| S1 (closes 1 Feb) | 0 | 0 | 0 | 930,000 | 930 | 30,930 | 2,500 | 3 | 21,238 (24 Feb) |

After the TICK at 12 Jan 00:00, LEDGER: `posted_balance` 30,000, `confirmed_holds` 8,000, `interest_sum` 0, `grace` 0.

After the TICK at 13 Jan 00:00, LEDGER: `posted_balance` 30,000, `confirmed_holds` 0, `interest_sum` 0, `grace` 0.

The approval is never cleared and expires at 13 January. S1 is that of E1: `30,000 × 31 = 930,000`.

## E62: a request above the limit

Run: rate 3,650, `DAYS = 91` (`C = 3`), limit of 1 request. Purchases: 30,000 cleared 1 Jan 15:15; 3,000 cleared 10 Jan 15:15; request 2 of 5,000 at 20 Jan 12:00; 5,000 cleared 2 Feb 15:15. Payments: none.

| Statement | `purchases` | `payments` | `late_fee` | `interest_sum` | *interest* | `new_balance` | `minimum_due` | `flags` | `due_day` |
|---|---|---|---|---|---|---|---|---|---|
| S0 (closes 1 Jan) | 30,000 | 0 | 0 | 0 | 0 | 30,000 | 2,500 | 0 | 21,207 (24 Jan) |
| S1 (closes 1 Feb) | 3,000 | 0 | 0 | 999,000 | 999 | 33,999 | 2,500 | 3 | 21,238 (24 Feb) |
| S2 (closes 1 Mar) | 5,000 | 0 | 0 | 1,130,971 | 1,130 | 40,129 | 2,500 | 3 | 21,267 (24 Mar) |

After the TICK at 21 Jan 00:00, approval 2: `state` 3, `response` 5, `posted` 0.

One request a cycle is within the limit. That of 20 January is declined with code 5, posts nothing and costs nothing: `30,000 × 31 + 3,000 × 23 = 999,000`. The close that charges the interest gives back the place, and the request of 2 February is approved: `33,999 × 29 + 5,000 × 29 = 1,130,971`.

## E63: a payment credited out of turn, in time

Run: rate 3,650, `DAYS = 60` (`C = 2`). Purchases: 30,000 cleared 1 Jan 15:15. Payments: 10,000 at 20 Jan 12:00 as number 1; 20,000 at 24 Jan 12:00 as number 0.

| Statement | `purchases` | `payments` | `late_fee` | `interest_sum` | *interest* | `new_balance` | `minimum_due` | `flags` | `due_day` |
|---|---|---|---|---|---|---|---|---|---|
| S0 (closes 1 Jan) | 30,000 | 0 | 0 | 0 | 0 | 30,000 | 2,500 | 0 | 21,207 (24 Jan) |
| S1 (closes 1 Feb) | 0 | 30,000 | 0 | 0 | 0 | 0 | 0 | 0 | 21,238 (24 Feb) |

Payment 0 is overtaken by payment 1 and credited when it arrives, on the due day. `10,000 + 20,000 = 30,000` is the whole balance, and grace is kept.

## E64: a payment credited out of turn, too late

Run: rate 3,650, `DAYS = 60` (`C = 2`). Purchases: 30,000 cleared 1 Jan 15:15. Payments: 10,000 at 20 Jan 12:00 as number 1; 20,000 at 26 Jan 12:00 as number 0.

| Statement | `purchases` | `payments` | `late_fee` | `interest_sum` | *interest* | `new_balance` | `minimum_due` | `flags` | `due_day` |
|---|---|---|---|---|---|---|---|---|---|
| S0 (closes 1 Jan) | 30,000 | 0 | 0 | 0 | 0 | 30,000 | 2,500 | 0 | 21,207 (24 Jan) |
| S1 (closes 1 Feb) | 0 | 30,000 | 0 | 480,000 | 480 | 480 | 480 | 2 | 21,238 (24 Feb) |

The same payments, payment 0 two days later. It counts from the day on which it was received and not from its place among the numbers: `20,000 × 24 = 480,000`, 2 to 25 January. The minimum was paid in time.

## E65: a payment that is lost

Run: rate 3,650, `DAYS = 60` (`C = 2`). Purchases: 30,000 cleared 1 Jan 15:15. Payments: 10,000 at 20 Jan 12:00 as number 6; 20,000 at 22 Jan 12:00 as number 0.

| Statement | `purchases` | `payments` | `late_fee` | `interest_sum` | *interest* | `new_balance` | `minimum_due` | `flags` | `due_day` |
|---|---|---|---|---|---|---|---|---|---|
| S0 (closes 1 Jan) | 30,000 | 0 | 0 | 0 | 0 | 30,000 | 2,500 | 0 | 21,207 (24 Jan) |
| S1 (closes 1 Feb) | 0 | 10,000 | 0 | 620,000 | 620 | 20,620 | 2,500 | 2 | 21,238 (24 Feb) |

Payment 0 comes after number 6, more than five below it, and is not taken (`rules-design.md` §5.6). The account loses its grace for it and pays interest on the 20,000: `20,000 × 31 = 620,000`.

## E66: the cap of the late fee without interest

Run: rate 0, `DAYS = 123` (`C = 4`), `START_DAY = 21,458` (2028-10-01), late fees 3,000 and 4,100. Purchases: 30,000 cleared 1 Oct 15:15. Payments: none.

| Statement | `purchases` | `payments` | `late_fee` | `interest_sum` | *interest* | `new_balance` | `minimum_due` | `flags` | `due_day` |
|---|---|---|---|---|---|---|---|---|---|
| S0 (closes 1 Oct) | 30,000 | 0 | 0 | 0 | 0 | 30,000 | 2,500 | 0 | 21,481 (24 Oct) |
| S1 (closes 1 Nov) | 0 | 0 | 2,500 | 950,000 | 0 | 32,500 | 2,825 | 3 | 21,512 (24 Nov) |
| S2 (closes 1 Dec) | 0 | 0 | 2,825 | 994,775 | 0 | 35,325 | 3,178 | 3 | 21,542 (24 Dec) |
| S3 (closes 1 Jan) | 0 | 0 | 3,178 | 1,120,499 | 0 | 38,503 | 3,563 | 3 | 21,573 (24 Jan) |

The records of E25 at a rate of 0. The minimum of S1 is `325 + 2,500 = 2,825`, and so is the fee of S2, which is 3,784 in E25. The interest of a statement raises its minimum, and with it the most that missing it can cost, by `3,784 − 2,825 = 959` here: 950 of interest, and 9 more of 1% because the interest is in the balance. `32,500 × 30 + 2,825 × 7 = 994,775`, and `35,325 × 31 + 3,178 × 8 = 1,120,499`.

## E67: the year to date, with a statement cut in the next year

Run: rate 3,650, `DAYS = 123` (`C = 4`), `START_DAY = 21,458` (2028-10-01), cycle day 28. Purchases: 30,025 cleared 1 Oct 15:15. Payments: none. No TICK after 28 Dec 23:00 and before 3 Jan 00:00.

| Statement | `purchases` | `payments` | `late_fee` | `interest_sum` | *interest* | `new_balance` | `minimum_due` | `flags` | `due_day` |
|---|---|---|---|---|---|---|---|---|---|
| S0 (closes 28 Oct) | 30,025 | 0 | 0 | 0 | 0 | 30,025 | 2,500 | 0 | 21,511 (23 Nov) |
| S1 (closes 28 Nov) | 0 | 0 | 0 | 930,775 | 930 | 30,955 | 2,500 | 3 | 21,541 (23 Dec) |
| S2 (closes 28 Dec, cut 3 Jan) | 0 | 0 | 0 | 928,650 | 928 | 31,883 | 2,500 | 3 | 21,603 (23 Feb) |
| S3 (closes 28 Jan) | 0 | 0 | 0 | 988,373 | 988 | 32,871 | 2,500 | 0 | 21,603 (23 Feb) |

Shown: the interest of the calendar year to date is 0, 930, 1,858 and 988 on S0 to S3.

S2 closes on 28 December 2028 and is cut on 3 January 2029. The closing day decides the year, so S2 counts to 2028, `930 + 928 = 1,858`, and S3 alone to 2029. A program that takes the year of the cut shows 928 on S2 and `928 + 988 = 1,916` on S3. One that adds the sums and divides once shows `930,775 + 928,650 = 1,859,425 = 1,000 × 1,859 + 425`, so 1,859, on S2: a cent that no statement has charged. The sums are `30,025 × 31 = 930,775`, `30,955 × 30 = 928,650` and `31,883 × 31 = 988,373`.

## E68: a restart in the middle of a cycle

Run: rate 3,650, `DAYS = 60` (`C = 2`). Purchases: 30,000 cleared 1 Jan 15:15; request 1 of 10,000 at 10 Jan 12:00, part 0 of 4,000 at 12 Jan 15:15, final part 1 of 6,000 at 15 Jan 15:15. Payments: none. The process ends after the CHECKPOINTs of 20 Jan 00:00 and 28 Jan 00:00.

| Statement | `purchases` | `payments` | `late_fee` | `interest_sum` | *interest* | `new_balance` | `minimum_due` | `flags` | `due_day` |
|---|---|---|---|---|---|---|---|---|---|
| S0 (closes 1 Jan) | 30,000 | 0 | 0 | 0 | 0 | 30,000 | 2,500 | 0 | 21,207 (24 Jan) |
| S1 (closes 1 Feb) | 10,000 | 0 | 0 | 1,122,000 | 1,122 | 41,122 | 2,500 | 3 | 21,238 (24 Feb) |

After the TICK at 28 Jan 00:00, LEDGER: `posted_balance` 40,000, `cycle_purchases` 10,000, `interest_sum` 922,000, `grace` 2, `cycles_closed` 1.

The records of E54, and its values. Each life begins with the bytes of the table that the one before committed. The first brings back a sum of `4,000 × 8 + 6,000 × 5 = 62,000` in a free cycle, the second 922,000 and the mark. A program that keeps the sum beside the table and starts again at 0 on 28 January has `40,000 × 5 = 200,000` on S1. One that loses the mark as well takes the cycle for free, and S1 has a sum of 0.

## E69: the late fee left out of the payment

Run: rate 3,650, `DAYS = 121` (`C = 4`), late fees 3,000 and 4,100. Purchases: 30,000 cleared 1 Jan 15:15. Payments: 30,950 at 20 Feb 12:00; 3,129 at 10 Mar 12:00.

| Statement | `purchases` | `payments` | `late_fee` | `interest_sum` | *interest* | `new_balance` | `minimum_due` | `flags` | `due_day` |
|---|---|---|---|---|---|---|---|---|---|
| S0 (closes 1 Jan) | 30,000 | 0 | 0 | 0 | 0 | 30,000 | 2,500 | 0 | 21,207 (24 Jan) |
| S1 (closes 1 Feb) | 0 | 0 | 2,500 | 950,000 | 950 | 33,450 | 3,784 | 3 | 21,238 (24 Feb) |
| S2 (closes 1 Mar) | 0 | 30,950 | 0 | 629,600 | 629 | 3,129 | 2,500 | 2 | 21,267 (24 Mar) |
| S3 (closes 1 Apr) | 0 | 3,129 | 0 | 25,032 | 25 | 25 | 25 | 0 | 21,298 (24 Apr) |

E24 with a payment that leaves out the late fee, `33,450 − 2,500 = 30,950`. It is above the minimum, so no further fee is charged. `33,450 × 18 + 2,500 × 11 = 629,600`: the fee bears interest until the close. S1 was not paid in full, so S2 has `NO_GRACE` and the cycle of S3 is charged from its first day, `3,129 × 8 = 25,032`, until S2 is paid. In E24 that cycle is free.
