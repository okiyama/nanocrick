# rules — Worked Examples of Giving Back a Late Fee, and of the Minimum-Payment Notices

Specs: `statement-specs.md`. Design: `statement-design.md`. Every value follows from the requirement lines; no example adds a rule.

| Examples | Show |
|---|---|
| J1 to J10 | a correction with interest, and when and how much interest goes back |
| J11 to J24 | one judgement of the later fees, over two to five statements |
| J25 to J37 | waivers, and waivers beside corrections |
| J38 to J42 | the grace period on both sides of a due day |
| J43 to J51 | open-to-buy, a payment out of turn, missing TICKs, the last cut, the totals of the year, a purchase in parts |
| J52 to J55 | the notices of the minimum payment |
| J56, J57 | the required amount and the bound, by themselves |
| J58 to J61 | records, bytes, the ceiling, slots |
| J62 to J64 | the six statements before a fee |
| J65 | a repeat amount below the first |
| J66 | two corrections that ask for one interest |
| J67 | a step inside a day |
| J68 | on which page a credit stands |

**The run of every example**, unless its line "Run" says otherwise:

- `R` is `R_STATEMENT` (`statement-design.md` §1), `A = 2`, `N = 6`, `I = 1`, `HOLD_DAYS = 7`, `START_DAY = 21,184` (1 January 2028), `LATE_FEE_FIRST` 3,000 and `LATE_FEE_REPEAT` 4,100, and the two ceilings the same.
- TICKs are daily at 00:00 from `START_NS` to `END_NS`, with a CHECKPOINT after each one. All times are UTC. What has no time of day comes at 12:00.
- Account 0 is opened at 23:00 on the day before the range, with limit 99,999,999, cycle day 1 and the *rate* that "Run" names, in hundredths of a percent.
- "`x` on `t`" under *Purchases* is a request for `x` and, in the same window, its `CLEARING`, part 0 and final; "request for" is the request alone, or with the parts named after it. Payments take the numbers 0, 1, 2, … in stream order unless "as number" names another.
- "Correction for S`j` with `x`" is a `FEE_CREDIT` with reason 2 and interest `x`, 0 if none is named; "waiver" one with reason 1.
- "A TICK more at `t`" is a further TICK, without a CHECKPOINT.
- Account 1 is not opened.

**How to read the tables.** Amounts are cents. "S`c`" is `statement(0, c)`; its closing day and due day stand beside it. S0 closes on 1 January with nothing on it and is left out. *Interest* is `interest_sum × rate / 3,650,000`, truncated. "P`c`" is `page(0, c)`, the place of S`c`, at the end of the run: `counted`; what S`c` is judged to *require* and the *fee that holds* for missing it; whether it *counts as* met, missed, corrected, or was not tested; the records taken in; and what went back, with the day from which it counts. Places that are not in the table received no record.

## J1: a payment credited two days late, corrected with its interest

Run: rate 2,400, `DAYS = 100` (`C = 4`). Purchases: 100,000 on 20 Jan; 50,000 on 5 Feb. Payments: 100,000 on 26 Feb; 50,000 on 24 Mar. Credits: correction for S1 with 2,442 on 5 Mar.

| Statement | `purchases` | `payments` | `late_fee` | `interest_sum` | *interest* | `new_balance` | `minimum_due` | `flags` |
|---|---|---|---|---|---|---|---|---|
| S1 (1 Feb, due 24 Feb) | 100,000 | 0 | 0 | 0 | 0 | 100,000 | 2,500 | 0 |
| S2 (1 Mar, due 24 Mar) | 50,000 | 100,000 | 2,500 | 3,715,000 | 2,442 | 54,942 | 5,491 | 3 |
| S3 (1 Apr, due 24 Apr) | 0 | 50,000 | 0 | 1,114,826 | 733 | 733 | 733 | 0 |

| Place | `counted` | *required* | *fee that holds* | *counts as* | asked | `waived` | `fees_back` | `interest_back` |
|---|---|---|---|---|---|---|---|---|
| P1 | 0 | 2,500 | 0 | corrected | correction with 2,442 | — | 2,500 on 5 Mar | 2,442 on 5 Mar |
| P2 | 50,000 | 2,500 | 0 | met | — | — | — | — |
| P3 | 0 | 733 | 0 | not tested | — | — | — | — |

After the TICK at 26 Feb 00:00, LEDGER: `posted_balance` 152,500, `cycle_payments` 0, `past_due` 1, `cycle_late_fee` 2,500, `grace` 2.

After the TICK at 5 Mar 00:00, LEDGER: `posted_balance` 54,942.

After the TICK at 6 Mar 00:00, LEDGER: `posted_balance` 50,000.

On the page of S1: 20 Jan purchase of 100,000; 6 years at the minimum, in total 188,028; 36 payments of 3,924, saving 46,764.

On the page of S2: 5 Feb purchase of 50,000; 3 years at the minimum, in total 73,096; no line for 36 months.

On the page of S3: 5 Mar late fees given back, S1, 2,500; 5 Mar interest given back, S1, 2,442; the payment for S1 was in time.

At the end: `posted_balance` 733.

`2,300,000 + 1,000,000 + 152,500 + 262,500 = 3,715,000`: the unpaid 100,000 on 23 days, the purchase on 20, and on 25 February both with the fee; then `52,500 × 5 = 262,500`. `2,500 + 2,442 = 4,942` are given back on 5 March. What stays is the interest of the running cycle: `54,942 × 3 + 50,000 × 19 = 1,114,826`, 733 cents. S2 requires 2,500, not the 5,491 that are printed.

## J2: the same payment in time

Run: rate 2,400, `DAYS = 100` (`C = 4`). Purchases: 100,000 on 20 Jan; 50,000 on 5 Feb. Payments: 100,000 on 24 Feb; 50,000 on 24 Mar. Credits: none.

| Statement | `purchases` | `payments` | `late_fee` | `interest_sum` | *interest* | `new_balance` | `minimum_due` | `flags` |
|---|---|---|---|---|---|---|---|---|
| S1 (1 Feb, due 24 Feb) | 100,000 | 0 | 0 | 0 | 0 | 100,000 | 2,500 | 0 |
| S2 (1 Mar, due 24 Mar) | 50,000 | 100,000 | 0 | 0 | 0 | 50,000 | 2,500 | 0 |
| S3 (1 Apr, due 24 Apr) | 0 | 50,000 | 0 | 0 | 0 | 0 | 0 | 0 |

| Place | `counted` | *required* | *fee that holds* | *counts as* | asked | `waived` | `fees_back` | `interest_back` |
|---|---|---|---|---|---|---|---|---|
| P1 | 100,000 | 2,500 | 0 | met | — | — | — | — |
| P2 | 50,000 | 2,500 | 0 | met | — | — | — | — |
| P3 | 0 | 0 | 0 | not tested | — | — | — | — |

At the end: `posted_balance` 0.

What J1 is measured against: no fee and no interest. J1 ends 733 above it.

## J3: the fee alone

Run: rate 2,400, `DAYS = 100` (`C = 4`). Purchases: 100,000 on 20 Jan; 50,000 on 5 Feb. Payments: 100,000 on 26 Feb; 52,442 on 24 Mar. Credits: correction for S1 on 5 Mar.

| Statement | `purchases` | `payments` | `late_fee` | `interest_sum` | *interest* | `new_balance` | `minimum_due` | `flags` |
|---|---|---|---|---|---|---|---|---|
| S1 (1 Feb, due 24 Feb) | 100,000 | 0 | 0 | 0 | 0 | 100,000 | 2,500 | 0 |
| S2 (1 Mar, due 24 Mar) | 50,000 | 100,000 | 2,500 | 3,715,000 | 2,442 | 54,942 | 5,491 | 3 |
| S3 (1 Apr, due 24 Apr) | 0 | 52,442 | 0 | 1,161,224 | 763 | 763 | 763 | 0 |

| Place | `counted` | *required* | *fee that holds* | *counts as* | asked | `waived` | `fees_back` | `interest_back` |
|---|---|---|---|---|---|---|---|---|
| P1 | 0 | 2,500 | 0 | corrected | correction with 0 | — | 2,500 on 5 Mar | — |
| P2 | 52,442 | 2,966 | 0 | met | — | — | — | — |
| P3 | 0 | 763 | 0 | not tested | — | — | — | — |

At the end: `posted_balance` 763.

`54,942 × 3 + 52,442 × 19 = 1,161,224`, 763 cents. `2,442 + 763 = 3,205` stay with the cardholder.

## J4: a cycle later, with all that was billed by then

Run: rate 2,400, `DAYS = 130` (`C = 5`). Purchases: 100,000 on 20 Jan; 50,000 on 5 Feb. Payments: 100,000 on 26 Feb; 54,942 on 24 Mar. Credits: correction for S1 with 3,236 on 5 Apr.

| Statement | `purchases` | `payments` | `late_fee` | `interest_sum` | *interest* | `new_balance` | `minimum_due` | `flags` |
|---|---|---|---|---|---|---|---|---|
| S1 (1 Feb, due 24 Feb) | 100,000 | 0 | 0 | 0 | 0 | 100,000 | 2,500 | 0 |
| S2 (1 Mar, due 24 Mar) | 50,000 | 100,000 | 2,500 | 3,715,000 | 2,442 | 54,942 | 5,491 | 3 |
| S3 (1 Apr, due 24 Apr) | 0 | 54,942 | 0 | 1,208,724 | 794 | 794 | 794 | 0 |
| S4 (1 May, due 24 May) | 0 | 0 | 0 | 0 | 0 | −4,942 | 0 | 0 |

| Place | `counted` | *required* | *fee that holds* | *counts as* | asked | `waived` | `fees_back` | `interest_back` |
|---|---|---|---|---|---|---|---|---|
| P1 | 0 | 2,500 | 0 | corrected | correction with 3,236 | — | 2,500 on 5 Apr | 3,236 on 5 Apr |
| P2 | 54,942 | 2,500 | 0 | met | — | — | — | — |
| P3 | 0 | 0 | 0 | met | — | — | — | — |
| P4 | 0 | 0 | 0 | not tested | — | — | — | — |

At the end: `posted_balance` −4,942.

`2,442 + 794 = 3,236` were billed on S2 and S3. Nothing is left with the cardholder: `100,000 + 54,942 − 150,000 = 4,942` are in credit. 1026.10(c) asks for the credit in the next billing cycle, which was March.

## J5: the correction comes after a second fee

Run: rate 2,400, `DAYS = 100` (`C = 4`). Purchases: 100,000 on 20 Jan; 50,000 on 5 Feb. Payments: 100,000 on 26 Feb; 2,500 on 20 Mar. Credits: correction for S1 with 2,442 on 26 Mar.

| Statement | `purchases` | `payments` | `late_fee` | `interest_sum` | *interest* | `new_balance` | `minimum_due` | `flags` |
|---|---|---|---|---|---|---|---|---|
| S1 (1 Feb, due 24 Feb) | 100,000 | 0 | 0 | 0 | 0 | 100,000 | 2,500 | 0 |
| S2 (1 Mar, due 24 Mar) | 50,000 | 100,000 | 2,500 | 3,715,000 | 2,442 | 54,942 | 5,491 | 3 |
| S3 (1 Apr, due 24 Apr) | 0 | 2,500 | 4,100 | 1,640,208 | 1,078 | 48,578 | 2,500 | 3 |

| Place | `counted` | *required* | *fee that holds* | *counts as* | asked | `waived` | `fees_back` | `interest_back` |
|---|---|---|---|---|---|---|---|---|
| P1 | 0 | 2,500 | 0 | corrected | correction with 2,442 | — | 6,600 on 26 Mar | 2,442 on 26 Mar |
| P2 | 2,500 | 2,500 | 0 | met | — | — | — | — |
| P3 | 0 | 2,500 | 0 | not tested | — | — | — | — |

At the end: `posted_balance` 48,578.

S2 printed a minimum of 5,491; 2,500 were paid, and a repeat fee of 4,100 came. Without the mistake S2 is 50,000 and requires 2,500: met. `2,500 + 4,100 + 2,442 = 9,042` are given back, `50,000 − 2,500 = 47,500` remain, and 1,078 of interest. In time it would have been 968 (J6): 110 too much.

## J6: the same account without the mistake

Run: rate 2,400, `DAYS = 100` (`C = 4`). Purchases: 100,000 on 20 Jan; 50,000 on 5 Feb. Payments: 100,000 on 24 Feb; 2,500 on 20 Mar. Credits: none.

| Statement | `purchases` | `payments` | `late_fee` | `interest_sum` | *interest* | `new_balance` | `minimum_due` | `flags` |
|---|---|---|---|---|---|---|---|---|
| S1 (1 Feb, due 24 Feb) | 100,000 | 0 | 0 | 0 | 0 | 100,000 | 2,500 | 0 |
| S2 (1 Mar, due 24 Mar) | 50,000 | 100,000 | 0 | 0 | 0 | 50,000 | 2,500 | 0 |
| S3 (1 Apr, due 24 Apr) | 0 | 2,500 | 0 | 1,472,500 | 968 | 48,468 | 2,500 | 2 |

| Place | `counted` | *required* | *fee that holds* | *counts as* | asked | `waived` | `fees_back` | `interest_back` |
|---|---|---|---|---|---|---|---|---|
| P1 | 100,000 | 2,500 | 0 | met | — | — | — | — |
| P2 | 2,500 | 2,500 | 0 | met | — | — | — | — |
| P3 | 0 | 2,500 | 0 | not tested | — | — | — | — |

At the end: `posted_balance` 48,468.

`47,500 × 31 = 1,472,500`, 968 cents.

## J7: interest without a fee

Run: rate 2,400, `DAYS = 100` (`C = 4`). Purchases: 100,000 on 20 Jan. Payments: 2,500 on 20 Feb; 97,500 on 26 Feb. Credits: correction for S1 with 1,538 on 5 Mar.

| Statement | `purchases` | `payments` | `late_fee` | `interest_sum` | *interest* | `new_balance` | `minimum_due` | `flags` |
|---|---|---|---|---|---|---|---|---|
| S1 (1 Feb, due 24 Feb) | 100,000 | 0 | 0 | 0 | 0 | 100,000 | 2,500 | 0 |
| S2 (1 Mar, due 24 Mar) | 0 | 100,000 | 0 | 2,340,000 | 1,538 | 1,538 | 1,538 | 2 |
| S3 (1 Apr, due 24 Apr) | 0 | 0 | 0 | 4,614 | 3 | 3 | 3 | 0 |

| Place | `counted` | *required* | *fee that holds* | *counts as* | asked | `waived` | `fees_back` | `interest_back` |
|---|---|---|---|---|---|---|---|---|
| P1 | 2,500 | 2,500 | 0 | corrected | correction with 1,538 | — | 0 on 5 Mar | 1,538 on 5 Mar |
| P2 | 0 | 0 | 0 | met | — | — | — | — |
| P3 | 0 | 3 | 0 | not tested | — | — | — | — |

At the end: `posted_balance` 3.

The minimum came in time, so there is no fee; the rest was held up and grace was lost. `97,500 × 23 + 97,500 = 2,340,000`, 1,538 cents, all given back. `1,538 × 3 = 4,614`, 3 cents, stay.

## J8: interest that waits for its statement

Run: rate 2,400, `DAYS = 100` (`C = 4`). Purchases: 100,000 on 20 Jan; 50,000 on 5 Feb. Payments: 100,000 on 26 Feb; 50,000 on 20 Mar. Credits: correction for S1 with 2,442 on 27 Feb.

| Statement | `purchases` | `payments` | `late_fee` | `interest_sum` | *interest* | `new_balance` | `minimum_due` | `flags` |
|---|---|---|---|---|---|---|---|---|
| S1 (1 Feb, due 24 Feb) | 100,000 | 0 | 0 | 0 | 0 | 100,000 | 2,500 | 0 |
| S2 (1 Mar, due 24 Mar) | 50,000 | 100,000 | 2,500 | 3,705,000 | 2,436 | 52,436 | 2,960 | 3 |
| S3 (1 Apr, due 24 Apr) | 0 | 50,000 | 0 | 900,000 | 591 | 591 | 591 | 0 |

| Place | `counted` | *required* | *fee that holds* | *counts as* | asked | `waived` | `fees_back` | `interest_back` |
|---|---|---|---|---|---|---|---|---|
| P1 | 0 | 2,500 | 0 | corrected | correction with 2,442 | — | 2,500 on 27 Feb | 2,436 on 2 Mar |
| P2 | 50,000 | 2,500 | 0 | met | — | — | — | — |
| P3 | 0 | 591 | 0 | not tested | — | — | — | — |

After the TICK at 28 Feb 00:00, LEDGER: `posted_balance` 50,000, `cycle_late_fee` 2,500.

After the TICK at 2 Mar 00:00, LEDGER: `posted_balance` 50,000.

After the TICK at 3 Mar 00:00, LEDGER: `posted_balance` 50,000.

At the end: `posted_balance` 591.

The fee goes back on 27 February. The interest of the cycle is billed on 1 March and can be given back from 2 March on. Without the fee on the last days it is `2,300,000 + 1,000,000 + 152,500 + 52,500 + 50,000 × 4 = 3,705,000`, 2,436 cents, and of the 2,442 asked for no more than that goes back. `50,000 × 18 = 900,000` is March.

## J9: one cent above the bound

Run: rate 2,400, `DAYS = 100` (`C = 4`). Purchases: 100,000 on 20 Jan; 50,000 on 5 Feb. Payments: 100,000 on 26 Feb; 50,000 on 24 Mar. Credits: correction for S1 with 2,443 on 5 Mar.

| Statement | `purchases` | `payments` | `late_fee` | `interest_sum` | *interest* | `new_balance` | `minimum_due` | `flags` |
|---|---|---|---|---|---|---|---|---|
| S1 (1 Feb, due 24 Feb) | 100,000 | 0 | 0 | 0 | 0 | 100,000 | 2,500 | 0 |
| S2 (1 Mar, due 24 Mar) | 50,000 | 100,000 | 2,500 | 3,715,000 | 2,442 | 54,942 | 5,491 | 3 |
| S3 (1 Apr, due 24 Apr) | 0 | 50,000 | 0 | 1,114,826 | 733 | 733 | 733 | 0 |

| Place | `counted` | *required* | *fee that holds* | *counts as* | asked | `waived` | `fees_back` | `interest_back` |
|---|---|---|---|---|---|---|---|---|
| P1 | 0 | 2,500 | 0 | corrected | correction with 2,443 | — | 2,500 on 5 Mar | 2,442 on 5 Mar |
| P2 | 50,000 | 2,500 | 0 | met | — | — | — | — |
| P3 | 0 | 733 | 0 | not tested | — | — | — | — |

At the end: `posted_balance` 733.

2,442 were billed after S1, so 2,442 go back, as in J1.

## J10: the interest of a statement that is never followed by another

Run: rate 2,400, `DAYS = 70` (`C = 3`). Purchases: 100,000 on 20 Jan; 50,000 on 5 Feb. Payments: 100,000 on 26 Feb. Credits: correction for S2 with 500 on 5 Mar; correction for S1 with 2,442 on 6 Mar. The process ends after the CHECKPOINTs of 6 Mar 00:00 and 7 Mar 00:00.

| Statement | `purchases` | `payments` | `late_fee` | `interest_sum` | *interest* | `new_balance` | `minimum_due` | `flags` |
|---|---|---|---|---|---|---|---|---|
| S1 (1 Feb, due 24 Feb) | 100,000 | 0 | 0 | 0 | 0 | 100,000 | 2,500 | 0 |
| S2 (1 Mar, due 24 Mar) | 50,000 | 100,000 | 2,500 | 3,715,000 | 2,442 | 54,942 | 5,491 | 3 |

| Place | `counted` | *required* | *fee that holds* | *counts as* | asked | `waived` | `fees_back` | `interest_back` |
|---|---|---|---|---|---|---|---|---|
| P1 | 0 | 2,500 | 0 | corrected | correction with 2,442 | — | 2,500 on 6 Mar | 2,442 on 6 Mar |
| P2 | 0 | 2,500 | 0 | not tested | correction with 500 | — | — | — |

At the end: `posted_balance` 50,000.

The range ends on 10 March. The due day of S2 is not reached, so its correction waits, and with it its interest. Nothing hangs on it. It waits through two starts of the process in the table alone.

## J11: corrected before the next due day

Run: rate 0, `DAYS = 100` (`C = 4`). Purchases: 400,000 on 20 Jan. Payments: 4,000 on 26 Feb; 3,990 on 20 Mar. Credits: correction for S1 on 10 Mar.

| Statement | `purchases` | `payments` | `late_fee` | `interest_sum` | *interest* | `new_balance` | `minimum_due` | `flags` |
|---|---|---|---|---|---|---|---|---|
| S1 (1 Feb, due 24 Feb) | 400,000 | 0 | 0 | 0 | 0 | 400,000 | 4,000 | 0 |
| S2 (1 Mar, due 24 Mar) | 0 | 4,000 | 3,000 | 11,598,000 | 0 | 399,000 | 6,990 | 3 |
| S3 (1 Apr, due 24 Apr) | 0 | 3,990 | 0 | 12,248,130 | 0 | 392,010 | 3,920 | 2 |

| Place | `counted` | *required* | *fee that holds* | *counts as* | asked | `waived` | `fees_back` | `interest_back` |
|---|---|---|---|---|---|---|---|---|
| P1 | 0 | 4,000 | 0 | corrected | correction with 0 | — | 3,000 on 10 Mar | — |
| P2 | 3,990 | 3,960 | 0 | met | — | — | — | — |
| P3 | 0 | 3,920 | 0 | not tested | — | — | — | — |

After the TICK at 25 Mar 00:00, LEDGER: `posted_balance` 392,010, `cycle_payments` 3,990, `past_due` 0, `cycle_late_fee` 0, `grace` 3.

At the end: `posted_balance` 392,010.

`400,000 + 3,000 − 4,000 = 399,000` with a minimum of `3,990 + 3,000 = 6,990`. From 10 March on S2 asks for 1% of `399,000 − 3,000 = 396,000`, and 3,990 meet the 3,960.

## J12: corrected after the next due day

Run: rate 0, `DAYS = 100` (`C = 4`). Purchases: 400,000 on 20 Jan. Payments: 4,000 on 26 Feb; 3,990 on 20 Mar. Credits: correction for S1 on 26 Mar.

| Statement | `purchases` | `payments` | `late_fee` | `interest_sum` | *interest* | `new_balance` | `minimum_due` | `flags` |
|---|---|---|---|---|---|---|---|---|
| S1 (1 Feb, due 24 Feb) | 400,000 | 0 | 0 | 0 | 0 | 400,000 | 4,000 | 0 |
| S2 (1 Mar, due 24 Mar) | 0 | 4,000 | 3,000 | 11,598,000 | 0 | 399,000 | 6,990 | 3 |
| S3 (1 Apr, due 24 Apr) | 0 | 3,990 | 4,100 | 12,300,230 | 0 | 392,010 | 3,920 | 3 |

| Place | `counted` | *required* | *fee that holds* | *counts as* | asked | `waived` | `fees_back` | `interest_back` |
|---|---|---|---|---|---|---|---|---|
| P1 | 0 | 4,000 | 0 | corrected | correction with 0 | — | 7,100 on 26 Mar | — |
| P2 | 3,990 | 3,960 | 0 | met | — | — | — | — |
| P3 | 0 | 3,920 | 0 | not tested | — | — | — | — |

After the TICK at 25 Mar 00:00, LEDGER: `posted_balance` 399,110, `cycle_payments` 3,990, `past_due` 1, `cycle_late_fee` 4,100, `grace` 3.

After the TICK at 27 Mar 00:00, LEDGER: `posted_balance` 392,010, `cycle_payments` 3,990, `past_due` 1, `cycle_late_fee` 4,100, `grace` 3.

At the end: `posted_balance` 392,010.

3,990 against the printed 6,990: missed, 4,100. Judged again S2 requires 3,960: met. `3,000 + 4,100 = 7,100` go back, and the account ends as in J11: `400,000 − 4,000 − 3,990 = 392,010`.

## J13: one cent below what was right

Run: rate 0, `DAYS = 100` (`C = 4`). Purchases: 400,000 on 20 Jan. Payments: 4,000 on 26 Feb; 3,959 on 20 Mar. Credits: correction for S1 on 26 Mar.

| Statement | `purchases` | `payments` | `late_fee` | `interest_sum` | *interest* | `new_balance` | `minimum_due` | `flags` |
|---|---|---|---|---|---|---|---|---|
| S1 (1 Feb, due 24 Feb) | 400,000 | 0 | 0 | 0 | 0 | 400,000 | 4,000 | 0 |
| S2 (1 Mar, due 24 Mar) | 0 | 4,000 | 3,000 | 11,598,000 | 0 | 399,000 | 6,990 | 3 |
| S3 (1 Apr, due 24 Apr) | 0 | 3,959 | 4,100 | 12,321,633 | 0 | 395,041 | 6,950 | 3 |

| Place | `counted` | *required* | *fee that holds* | *counts as* | asked | `waived` | `fees_back` | `interest_back` |
|---|---|---|---|---|---|---|---|---|
| P1 | 0 | 4,000 | 0 | corrected | correction with 0 | — | 4,100 on 26 Mar | — |
| P2 | 3,959 | 3,960 | 3,000 | missed | — | — | — | — |
| P3 | 0 | 6,950 | 0 | not tested | — | — | — | — |

At the end: `posted_balance` 395,041.

S2 requires 3,960 and 3,959 were paid: missed, but as the first fee. `3,000 + 4,100 − 3,000 = 4,100` go back.

## J14: nothing paid on the next statement

Run: rate 0, `DAYS = 100` (`C = 4`). Purchases: 400,000 on 20 Jan. Payments: 4,000 on 26 Feb. Credits: correction for S1 on 26 Mar.

| Statement | `purchases` | `payments` | `late_fee` | `interest_sum` | *interest* | `new_balance` | `minimum_due` | `flags` |
|---|---|---|---|---|---|---|---|---|
| S1 (1 Feb, due 24 Feb) | 400,000 | 0 | 0 | 0 | 0 | 400,000 | 4,000 | 0 |
| S2 (1 Mar, due 24 Mar) | 0 | 4,000 | 3,000 | 11,598,000 | 0 | 399,000 | 6,990 | 3 |
| S3 (1 Apr, due 24 Apr) | 0 | 0 | 4,100 | 12,373,100 | 0 | 399,000 | 6,990 | 3 |

| Place | `counted` | *required* | *fee that holds* | *counts as* | asked | `waived` | `fees_back` | `interest_back` |
|---|---|---|---|---|---|---|---|---|
| P1 | 0 | 4,000 | 0 | corrected | correction with 0 | — | 4,100 on 26 Mar | — |
| P2 | 0 | 3,960 | 3,000 | missed | — | — | — | — |
| P3 | 0 | 6,990 | 0 | not tested | — | — | — | — |

At the end: `posted_balance` 399,000.

As J13: the fee of S2 falls from 4,100 to 3,000.

## J15: corrected after two more due days, both met

Run: rate 0, `DAYS = 130` (`C = 5`). Purchases: 400,000 on 20 Jan. Payments: 4,000 on 26 Feb; 3,990 on 20 Mar; 3,920 on 20 Apr. Credits: correction for S1 on 26 Apr.

| Statement | `purchases` | `payments` | `late_fee` | `interest_sum` | *interest* | `new_balance` | `minimum_due` | `flags` |
|---|---|---|---|---|---|---|---|---|
| S1 (1 Feb, due 24 Feb) | 400,000 | 0 | 0 | 0 | 0 | 400,000 | 4,000 | 0 |
| S2 (1 Mar, due 24 Mar) | 0 | 4,000 | 3,000 | 11,598,000 | 0 | 399,000 | 6,990 | 3 |
| S3 (1 Apr, due 24 Apr) | 0 | 3,990 | 4,100 | 12,349,930 | 0 | 399,110 | 8,091 | 3 |
| S4 (1 May, due 24 May) | 0 | 3,920 | 4,100 | 11,887,760 | 0 | 388,090 | 3,880 | 3 |

| Place | `counted` | *required* | *fee that holds* | *counts as* | asked | `waived` | `fees_back` | `interest_back` |
|---|---|---|---|---|---|---|---|---|
| P1 | 0 | 4,000 | 0 | corrected | correction with 0 | — | 11,200 on 26 Apr | — |
| P2 | 3,990 | 3,960 | 0 | met | — | — | — | — |
| P3 | 3,920 | 3,920 | 0 | met | — | — | — | — |
| P4 | 0 | 3,880 | 0 | not tested | — | — | — | — |

At the end: `posted_balance` 388,090.

S2 requires 3,960, and S3 1% of `400,000 − 4,000 − 3,990 = 392,010`, 3,920; both were paid. `3,000 + 4,100 + 4,100 = 11,200` go back.

## J16: corrected after two more due days, the second missed

Run: rate 0, `DAYS = 130` (`C = 5`). Purchases: 400,000 on 20 Jan. Payments: 4,000 on 26 Feb; 3,990 on 20 Mar. Credits: correction for S1 on 26 Apr.

| Statement | `purchases` | `payments` | `late_fee` | `interest_sum` | *interest* | `new_balance` | `minimum_due` | `flags` |
|---|---|---|---|---|---|---|---|---|
| S1 (1 Feb, due 24 Feb) | 400,000 | 0 | 0 | 0 | 0 | 400,000 | 4,000 | 0 |
| S2 (1 Mar, due 24 Mar) | 0 | 4,000 | 3,000 | 11,598,000 | 0 | 399,000 | 6,990 | 3 |
| S3 (1 Apr, due 24 Apr) | 0 | 3,990 | 4,100 | 12,349,930 | 0 | 399,110 | 8,091 | 3 |
| S4 (1 May, due 24 May) | 0 | 0 | 4,100 | 11,952,800 | 0 | 395,010 | 6,950 | 3 |

| Place | `counted` | *required* | *fee that holds* | *counts as* | asked | `waived` | `fees_back` | `interest_back` |
|---|---|---|---|---|---|---|---|---|
| P1 | 0 | 4,000 | 0 | corrected | correction with 0 | — | 8,200 on 26 Apr | — |
| P2 | 3,990 | 3,960 | 0 | met | — | — | — | — |
| P3 | 0 | 3,920 | 3,000 | missed | — | — | — | — |
| P4 | 0 | 6,950 | 0 | not tested | — | — | — | — |

At the end: `posted_balance` 395,010.

S2 was met. S3 requires 3,920 and got nothing: it keeps a first fee. `11,200 − 3,000 = 8,200` go back.

## J17: four statements

Run: rate 0, `DAYS = 160` (`C = 6`). Purchases: 400,000 on 20 Jan. Payments: 4,000 on 26 Feb; 3,960 on 20 Mar; 3,921 on 20 Apr; 3,800 on 20 May. Credits: correction for S1 on 26 May.

| Statement | `purchases` | `payments` | `late_fee` | `interest_sum` | *interest* | `new_balance` | `minimum_due` | `flags` |
|---|---|---|---|---|---|---|---|---|
| S1 (1 Feb, due 24 Feb) | 400,000 | 0 | 0 | 0 | 0 | 400,000 | 4,000 | 0 |
| S2 (1 Mar, due 24 Mar) | 0 | 4,000 | 3,000 | 11,598,000 | 0 | 399,000 | 6,990 | 3 |
| S3 (1 Apr, due 24 Apr) | 0 | 3,960 | 4,100 | 12,350,320 | 0 | 399,140 | 8,091 | 3 |
| S4 (1 May, due 24 May) | 0 | 3,921 | 4,100 | 11,955,848 | 0 | 399,319 | 8,093 | 3 |
| S5 (1 Jun, due 24 Jun) | 0 | 3,800 | 4,100 | 12,276,189 | 0 | 387,319 | 6,873 | 3 |

| Place | `counted` | *required* | *fee that holds* | *counts as* | asked | `waived` | `fees_back` | `interest_back` |
|---|---|---|---|---|---|---|---|---|
| P1 | 0 | 4,000 | 0 | corrected | correction with 0 | — | 12,300 on 26 May | — |
| P2 | 3,960 | 3,960 | 0 | met | — | — | — | — |
| P3 | 3,921 | 3,920 | 0 | met | — | — | — | — |
| P4 | 3,800 | 3,881 | 3,000 | missed | — | — | — | — |
| P5 | 0 | 6,873 | 0 | not tested | — | — | — | — |

At the end: `posted_balance` 387,319.

S2 requires 3,960, paid to the cent. S3: `399,140 − 3,000 − 4,100 = 392,040`, requires 3,920, paid with one cent more. S4: `399,319 − 11,200 = 388,119`, requires 3,881; 3,800 miss it, a first fee. `3,000 + 4,100 + 4,100 + 1,100 = 12,300` go back. `400,000 − 4,000 − 3,960 − 3,921 − 3,800 + 3,000 = 387,319` is the account without the mistake.

## J18: a restart between the mistake and its correction

Run: rate 0, `DAYS = 160` (`C = 6`). Purchases: 400,000 on 20 Jan. Payments: 4,000 on 26 Feb; 3,960 on 20 Mar; 3,921 on 20 Apr; 3,800 on 20 May. Credits: correction for S1 on 26 May. The process ends after the CHECKPOINTs of 25 Mar 00:00, 2 Apr 00:00 and 26 May 00:00.

| Statement | `purchases` | `payments` | `late_fee` | `interest_sum` | *interest* | `new_balance` | `minimum_due` | `flags` |
|---|---|---|---|---|---|---|---|---|
| S1 (1 Feb, due 24 Feb) | 400,000 | 0 | 0 | 0 | 0 | 400,000 | 4,000 | 0 |
| S2 (1 Mar, due 24 Mar) | 0 | 4,000 | 3,000 | 11,598,000 | 0 | 399,000 | 6,990 | 3 |
| S3 (1 Apr, due 24 Apr) | 0 | 3,960 | 4,100 | 12,350,320 | 0 | 399,140 | 8,091 | 3 |
| S4 (1 May, due 24 May) | 0 | 3,921 | 4,100 | 11,955,848 | 0 | 399,319 | 8,093 | 3 |
| S5 (1 Jun, due 24 Jun) | 0 | 3,800 | 4,100 | 12,276,189 | 0 | 387,319 | 6,873 | 3 |

| Place | `counted` | *required* | *fee that holds* | *counts as* | asked | `waived` | `fees_back` | `interest_back` |
|---|---|---|---|---|---|---|---|---|
| P1 | 0 | 4,000 | 0 | corrected | correction with 0 | — | 12,300 on 26 May | — |
| P2 | 3,960 | 3,960 | 0 | met | — | — | — | — |
| P3 | 3,921 | 3,920 | 0 | met | — | — | — | — |
| P4 | 3,800 | 3,881 | 3,000 | missed | — | — | — | — |
| P5 | 0 | 6,873 | 0 | not tested | — | — | — | — |

At the end: `posted_balance` 387,319.

The same as in J17. The second and third fee and what was paid for them come from the table.

## J19: a later fee cut to the smaller requirement

Run: rate 0, `DAYS = 100` (`C = 4`). Purchases: 100,000 on 20 Jan. Payments: 2,500 on 26 Feb. Credits: correction for S1 on 26 Mar.

| Statement | `purchases` | `payments` | `late_fee` | `interest_sum` | *interest* | `new_balance` | `minimum_due` | `flags` |
|---|---|---|---|---|---|---|---|---|
| S1 (1 Feb, due 24 Feb) | 100,000 | 0 | 0 | 0 | 0 | 100,000 | 2,500 | 0 |
| S2 (1 Mar, due 24 Mar) | 0 | 2,500 | 2,500 | 2,902,500 | 0 | 100,000 | 3,500 | 3 |
| S3 (1 Apr, due 24 Apr) | 0 | 0 | 3,500 | 3,103,500 | 0 | 100,000 | 3,500 | 3 |

| Place | `counted` | *required* | *fee that holds* | *counts as* | asked | `waived` | `fees_back` | `interest_back` |
|---|---|---|---|---|---|---|---|---|
| P1 | 0 | 2,500 | 0 | corrected | correction with 0 | — | 3,500 on 26 Mar | — |
| P2 | 0 | 2,500 | 2,500 | missed | — | — | — | — |
| P3 | 0 | 3,500 | 0 | not tested | — | — | — | — |

At the end: `posted_balance` 100,000.

S2 printed 3,500, so its fee was 3,500 and not 4,100. Without the first fee it requires 2,500, and its own fee is held to that. `2,500 + 3,500 − 2,500 = 3,500` go back.

## J20: two corrections, the later statement first

Run: rate 0, `DAYS = 130` (`C = 5`). Purchases: 400,000 on 20 Jan. Payments: 4,000 on 26 Feb; 6,990 on 26 Mar; 3,890 on 20 Apr. Credits: correction for S2 on 28 Mar; correction for S1 on 5 Apr.

| Statement | `purchases` | `payments` | `late_fee` | `interest_sum` | *interest* | `new_balance` | `minimum_due` | `flags` |
|---|---|---|---|---|---|---|---|---|
| S1 (1 Feb, due 24 Feb) | 400,000 | 0 | 0 | 0 | 0 | 400,000 | 4,000 | 0 |
| S2 (1 Mar, due 24 Mar) | 0 | 4,000 | 3,000 | 11,598,000 | 0 | 399,000 | 6,990 | 3 |
| S3 (1 Apr, due 24 Apr) | 0 | 6,990 | 4,100 | 12,332,370 | 0 | 392,010 | 3,920 | 3 |
| S4 (1 May, due 24 May) | 0 | 3,890 | 0 | 11,632,620 | 0 | 385,120 | 3,851 | 2 |

| Place | `counted` | *required* | *fee that holds* | *counts as* | asked | `waived` | `fees_back` | `interest_back` |
|---|---|---|---|---|---|---|---|---|
| P1 | 0 | 4,000 | 0 | corrected | correction with 0 | — | 3,000 on 5 Apr | — |
| P2 | 0 | 3,960 | 0 | corrected | correction with 0 | — | 4,100 on 28 Mar | — |
| P3 | 3,890 | 3,890 | 0 | met | — | — | — | — |
| P4 | 0 | 3,851 | 0 | not tested | — | — | — | — |

At the end: `posted_balance` 385,120.

Each gives back one fee. S3 requires 1% of `400,000 − 4,000 − 6,990 = 389,010` after the second, 3,890. `400,000 − 4,000 − 6,990 − 3,890 = 385,120`.

## J21: both corrections in one window, sent the other way round

Run: rate 0, `DAYS = 130` (`C = 5`). Purchases: 400,000 on 20 Jan. Payments: 4,000 on 26 Feb; 6,990 on 26 Mar; 3,890 on 20 Apr. Credits: correction for S2 on 5 Apr; correction for S1 on 5 Apr.

| Statement | `purchases` | `payments` | `late_fee` | `interest_sum` | *interest* | `new_balance` | `minimum_due` | `flags` |
|---|---|---|---|---|---|---|---|---|
| S1 (1 Feb, due 24 Feb) | 400,000 | 0 | 0 | 0 | 0 | 400,000 | 4,000 | 0 |
| S2 (1 Mar, due 24 Mar) | 0 | 4,000 | 3,000 | 11,598,000 | 0 | 399,000 | 6,990 | 3 |
| S3 (1 Apr, due 24 Apr) | 0 | 6,990 | 4,100 | 12,352,870 | 0 | 396,110 | 8,061 | 3 |
| S4 (1 May, due 24 May) | 0 | 3,890 | 0 | 11,644,920 | 0 | 385,120 | 3,851 | 2 |

| Place | `counted` | *required* | *fee that holds* | *counts as* | asked | `waived` | `fees_back` | `interest_back` |
|---|---|---|---|---|---|---|---|---|
| P1 | 0 | 4,000 | 0 | corrected | correction with 0 | — | 4,100 on 5 Apr | — |
| P2 | 0 | 3,960 | 0 | corrected | correction with 0 | — | 3,000 on 5 Apr | — |
| P3 | 3,890 | 3,890 | 0 | met | — | — | — | — |
| P4 | 0 | 3,851 | 0 | not tested | — | — | — | — |

At the end: `posted_balance` 385,120.

The places are gone through in ascending order: the first correction takes 3,000 and the second 4,100, whatever the stream says first. The balance is as in J20.

## J22: a statement whose payment was in time

Run: rate 0, `DAYS = 100` (`C = 4`). Purchases: 400,000 on 20 Jan. Payments: 4,000 on 20 Feb; 3,960 on 20 Mar. Credits: correction for S1 on 26 Mar.

| Statement | `purchases` | `payments` | `late_fee` | `interest_sum` | *interest* | `new_balance` | `minimum_due` | `flags` |
|---|---|---|---|---|---|---|---|---|
| S1 (1 Feb, due 24 Feb) | 400,000 | 0 | 0 | 0 | 0 | 400,000 | 4,000 | 0 |
| S2 (1 Mar, due 24 Mar) | 0 | 4,000 | 0 | 11,484,000 | 0 | 396,000 | 3,960 | 2 |
| S3 (1 Apr, due 24 Apr) | 0 | 3,960 | 0 | 12,224,520 | 0 | 392,040 | 3,920 | 2 |

| Place | `counted` | *required* | *fee that holds* | *counts as* | asked | `waived` | `fees_back` | `interest_back` |
|---|---|---|---|---|---|---|---|---|
| P1 | 4,000 | 4,000 | 0 | corrected | correction with 0 | — | 0 on 26 Mar | — |
| P2 | 3,960 | 3,960 | 0 | met | — | — | — | — |
| P3 | 0 | 3,920 | 0 | not tested | — | — | — | — |

At the end: `posted_balance` 392,040.

There is no fee and nothing to give back. The statement counts as met either way.

## J23: a payment that enters after the next cut

Run: rate 0, `DAYS = 100` (`C = 4`). Purchases: 400,000 on 20 Jan. Payments: 4,000 on 3 Mar. Credits: correction for S1 on 5 Mar.

| Statement | `purchases` | `payments` | `late_fee` | `interest_sum` | *interest* | `new_balance` | `minimum_due` | `flags` |
|---|---|---|---|---|---|---|---|---|
| S1 (1 Feb, due 24 Feb) | 400,000 | 0 | 0 | 0 | 0 | 400,000 | 4,000 | 0 |
| S2 (1 Mar, due 24 Mar) | 0 | 0 | 3,000 | 11,618,000 | 0 | 403,000 | 7,030 | 3 |
| S3 (1 Apr, due 24 Apr) | 0 | 4,000 | 0 | 12,289,000 | 0 | 396,000 | 3,960 | 2 |

| Place | `counted` | *required* | *fee that holds* | *counts as* | asked | `waived` | `fees_back` | `interest_back` |
|---|---|---|---|---|---|---|---|---|
| P1 | 0 | 4,000 | 0 | corrected | correction with 0 | — | 3,000 on 5 Mar | — |
| P2 | 4,000 | 4,000 | 0 | met | — | — | — | — |
| P3 | 0 | 3,960 | 0 | not tested | — | — | — | — |

At the end: `posted_balance` 396,000.

The 4,000 are in S2 still, and in the payments of the next cycle. S2 requires 4,000, 1% of `403,000 − 3,000 = 400,000`, where 3,960 would have been right, and the late payment itself meets it. The judgement moves no payment (`statement-design.md` §7.4).

## J24: fee amounts of 0

Run: rate 0, `DAYS = 130`, late fees 0 and 0 (`C = 5`). Purchases: 400,000 on 20 Jan. Payments: 4,000 on 26 Feb; 3,959 on 20 Mar. Credits: correction for S1 on 26 Mar.

| Statement | `purchases` | `payments` | `late_fee` | `interest_sum` | *interest* | `new_balance` | `minimum_due` | `flags` |
|---|---|---|---|---|---|---|---|---|
| S1 (1 Feb, due 24 Feb) | 400,000 | 0 | 0 | 0 | 0 | 400,000 | 4,000 | 0 |
| S2 (1 Mar, due 24 Mar) | 0 | 4,000 | 0 | 11,580,000 | 0 | 396,000 | 3,960 | 3 |
| S3 (1 Apr, due 24 Apr) | 0 | 3,959 | 0 | 12,224,533 | 0 | 392,041 | 3,920 | 3 |
| S4 (1 May, due 24 May) | 0 | 0 | 0 | 11,761,230 | 0 | 392,041 | 3,920 | 3 |

| Place | `counted` | *required* | *fee that holds* | *counts as* | asked | `waived` | `fees_back` | `interest_back` |
|---|---|---|---|---|---|---|---|---|
| P1 | 0 | 4,000 | 0 | corrected | correction with 0 | — | 0 on 26 Mar | — |
| P2 | 3,959 | 3,960 | 0 | missed | — | — | — | — |
| P3 | 0 | 3,920 | 0 | missed | — | — | — | — |
| P4 | 0 | 3,920 | 0 | not tested | — | — | — | — |

At the end: `posted_balance` 392,041.

No fee is charged and none goes back. A statement counts as missed all the same: S2 requires 3,960 and got 3,959, and S3 got nothing. S1 is corrected and does not count.

## J25: a waiver undoes its fee and nothing else

Run: rate 0, `DAYS = 100` (`C = 4`). Purchases: 400,000 on 20 Jan. Payments: 4,000 on 26 Feb; 3,990 on 20 Mar. Credits: waiver for S1 on 26 Mar.

| Statement | `purchases` | `payments` | `late_fee` | `interest_sum` | *interest* | `new_balance` | `minimum_due` | `flags` |
|---|---|---|---|---|---|---|---|---|
| S1 (1 Feb, due 24 Feb) | 400,000 | 0 | 0 | 0 | 0 | 400,000 | 4,000 | 0 |
| S2 (1 Mar, due 24 Mar) | 0 | 4,000 | 3,000 | 11,598,000 | 0 | 399,000 | 6,990 | 3 |
| S3 (1 Apr, due 24 Apr) | 0 | 3,990 | 4,100 | 12,328,930 | 0 | 396,110 | 8,061 | 3 |

| Place | `counted` | *required* | *fee that holds* | *counts as* | asked | `waived` | `fees_back` | `interest_back` |
|---|---|---|---|---|---|---|---|---|
| P1 | 0 | 4,000 | 3,000 | missed | waiver | 3,000 on 26 Mar | — | — |
| P2 | 3,990 | 6,990 | 4,100 | missed | — | — | — | — |
| P3 | 0 | 8,061 | 0 | not tested | — | — | — | — |

At the end: `posted_balance` 396,110.

J12 with a waiver. The first fee was right, so the minimum that held it was right: S2 stays missed and its fee of 4,100 stays. `399,000 − 3,990 + 4,100 − 3,000 = 396,110`.

## J26: a waiver before the next due day

Run: rate 0, `DAYS = 100` (`C = 4`). Purchases: 400,000 on 20 Jan. Payments: 4,000 on 26 Feb; 3,990 on 20 Mar. Credits: waiver for S1 on 10 Mar.

| Statement | `purchases` | `payments` | `late_fee` | `interest_sum` | *interest* | `new_balance` | `minimum_due` | `flags` |
|---|---|---|---|---|---|---|---|---|
| S1 (1 Feb, due 24 Feb) | 400,000 | 0 | 0 | 0 | 0 | 400,000 | 4,000 | 0 |
| S2 (1 Mar, due 24 Mar) | 0 | 4,000 | 3,000 | 11,598,000 | 0 | 399,000 | 6,990 | 3 |
| S3 (1 Apr, due 24 Apr) | 0 | 3,990 | 0 | 12,248,130 | 0 | 392,010 | 3,920 | 2 |

| Place | `counted` | *required* | *fee that holds* | *counts as* | asked | `waived` | `fees_back` | `interest_back` |
|---|---|---|---|---|---|---|---|---|
| P1 | 0 | 4,000 | 3,000 | missed | waiver | 3,000 on 10 Mar | — | — |
| P2 | 3,990 | 3,960 | 0 | met | — | — | — | — |
| P3 | 0 | 3,920 | 0 | not tested | — | — | — | — |

At the end: `posted_balance` 392,010.

A fee that is no longer owed is no longer asked for: S2 requires 3,960 from 10 March on. S2 is met, as in J11.

## J27: a waiver that comes before the fee

Run: rate 0, `DAYS = 100` (`C = 4`). Purchases: 400,000 on 20 Jan. Payments: 4,000 on 26 Feb. Credits: waiver for S1 on 10 Feb.

| Statement | `purchases` | `payments` | `late_fee` | `interest_sum` | *interest* | `new_balance` | `minimum_due` | `flags` |
|---|---|---|---|---|---|---|---|---|
| S1 (1 Feb, due 24 Feb) | 400,000 | 0 | 0 | 0 | 0 | 400,000 | 4,000 | 0 |
| S2 (1 Mar, due 24 Mar) | 0 | 4,000 | 3,000 | 11,580,000 | 0 | 396,000 | 3,960 | 3 |
| S3 (1 Apr, due 24 Apr) | 0 | 0 | 3,960 | 12,307,680 | 0 | 399,960 | 7,959 | 3 |

| Place | `counted` | *required* | *fee that holds* | *counts as* | asked | `waived` | `fees_back` | `interest_back` |
|---|---|---|---|---|---|---|---|---|
| P1 | 0 | 4,000 | 3,000 | missed | waiver | 3,000 on 25 Feb | — | — |
| P2 | 0 | 3,960 | 3,960 | missed | — | — | — | — |
| P3 | 0 | 7,959 | 0 | not tested | — | — | — | — |

After the TICK at 24 Feb 00:00, LEDGER: `posted_balance` 400,000, `cycle_late_fee` 0.

After the TICK at 25 Feb 00:00, LEDGER: `posted_balance` 400,000, `cycle_late_fee` 3,000.

On the page of S2: 25 Feb late fee waived, S1, 3,000; 12 years at the minimum, in total 396,000; 36 payments of 11,000, saving 0.

At the end: `posted_balance` 399,960.

It waits for the due test and gives the fee back on the day after it. S2 holds the fee and the credit, and its minimum holds neither.

## J28: a waiver without a fee

Run: rate 0, `DAYS = 130` (`C = 5`). Purchases: 400,000 on 20 Jan. Payments: 4,000 on 20 Feb; 4,000 on 20 Mar. Credits: waiver for S1 on 26 Feb.

| Statement | `purchases` | `payments` | `late_fee` | `interest_sum` | *interest* | `new_balance` | `minimum_due` | `flags` |
|---|---|---|---|---|---|---|---|---|
| S1 (1 Feb, due 24 Feb) | 400,000 | 0 | 0 | 0 | 0 | 400,000 | 4,000 | 0 |
| S2 (1 Mar, due 24 Mar) | 0 | 4,000 | 0 | 11,484,000 | 0 | 396,000 | 3,960 | 2 |
| S3 (1 Apr, due 24 Apr) | 0 | 4,000 | 0 | 12,224,000 | 0 | 392,000 | 3,920 | 2 |
| S4 (1 May, due 24 May) | 0 | 0 | 3,000 | 11,781,000 | 0 | 395,000 | 6,950 | 3 |

| Place | `counted` | *required* | *fee that holds* | *counts as* | asked | `waived` | `fees_back` | `interest_back` |
|---|---|---|---|---|---|---|---|---|
| P1 | 4,000 | 4,000 | 0 | met | waiver | — | — | — |
| P2 | 4,000 | 3,960 | 0 | met | — | — | — | — |
| P3 | 0 | 3,920 | 3,000 | missed | — | — | — | — |
| P4 | 0 | 6,950 | 0 | not tested | — | — | — | — |

At the end: `posted_balance` 395,000.

S1 was met. The waiver waits to the end of the run.

## J29: a waived fee makes the next one a repeat

Run: rate 0, `DAYS = 100` (`C = 4`). Purchases: 500,000 on 20 Jan. Payments: none. Credits: waiver for S1 on 27 Feb.

| Statement | `purchases` | `payments` | `late_fee` | `interest_sum` | *interest* | `new_balance` | `minimum_due` | `flags` |
|---|---|---|---|---|---|---|---|---|
| S1 (1 Feb, due 24 Feb) | 500,000 | 0 | 0 | 0 | 0 | 500,000 | 5,000 | 0 |
| S2 (1 Mar, due 24 Mar) | 0 | 0 | 3,000 | 14,506,000 | 0 | 500,000 | 5,000 | 3 |
| S3 (1 Apr, due 24 Apr) | 0 | 0 | 4,100 | 15,532,800 | 0 | 504,100 | 9,141 | 3 |

| Place | `counted` | *required* | *fee that holds* | *counts as* | asked | `waived` | `fees_back` | `interest_back` |
|---|---|---|---|---|---|---|---|---|
| P1 | 0 | 5,000 | 3,000 | missed | waiver | 3,000 on 27 Feb | — | — |
| P2 | 0 | 5,000 | 4,100 | missed | — | — | — | — |
| P3 | 0 | 9,141 | 0 | not tested | — | — | — | — |

At the end: `posted_balance` 504,100.

S2 requires 5,000 without a fee term. The fee for it is 4,100 because S1 was missed. S3 requires `5,041 + 4,100 = 9,141`.

## J30: a corrected fee does not

Run: rate 0, `DAYS = 100` (`C = 4`). Purchases: 500,000 on 20 Jan. Payments: 5,000 on 26 Feb. Credits: correction for S1 on 27 Feb.

| Statement | `purchases` | `payments` | `late_fee` | `interest_sum` | *interest* | `new_balance` | `minimum_due` | `flags` |
|---|---|---|---|---|---|---|---|---|
| S1 (1 Feb, due 24 Feb) | 500,000 | 0 | 0 | 0 | 0 | 500,000 | 5,000 | 0 |
| S2 (1 Mar, due 24 Mar) | 0 | 5,000 | 3,000 | 14,481,000 | 0 | 495,000 | 4,950 | 3 |
| S3 (1 Apr, due 24 Apr) | 0 | 0 | 3,000 | 15,369,000 | 0 | 498,000 | 7,980 | 3 |

| Place | `counted` | *required* | *fee that holds* | *counts as* | asked | `waived` | `fees_back` | `interest_back` |
|---|---|---|---|---|---|---|---|---|
| P1 | 0 | 5,000 | 0 | corrected | correction with 0 | — | 3,000 on 27 Feb | — |
| P2 | 0 | 4,950 | 3,000 | missed | — | — | — | — |
| P3 | 0 | 7,980 | 0 | not tested | — | — | — | — |

At the end: `posted_balance` 498,000.

The counterpart of J29. No payment was missed in February, so the fee of March is a first one: 3,000.

## J31: a correction after a waiver

Run: rate 2,400, `DAYS = 100` (`C = 4`). Purchases: 100,000 on 20 Jan; 50,000 on 5 Feb. Payments: 100,000 on 26 Feb; 50,000 on 20 Mar. Credits: waiver for S1 on 27 Feb; correction for S1 with 2,436 on 5 Mar.

| Statement | `purchases` | `payments` | `late_fee` | `interest_sum` | *interest* | `new_balance` | `minimum_due` | `flags` |
|---|---|---|---|---|---|---|---|---|
| S1 (1 Feb, due 24 Feb) | 100,000 | 0 | 0 | 0 | 0 | 100,000 | 2,500 | 0 |
| S2 (1 Mar, due 24 Mar) | 50,000 | 100,000 | 2,500 | 3,705,000 | 2,436 | 52,436 | 2,960 | 3 |
| S3 (1 Apr, due 24 Apr) | 0 | 50,000 | 0 | 907,308 | 596 | 596 | 596 | 0 |

| Place | `counted` | *required* | *fee that holds* | *counts as* | asked | `waived` | `fees_back` | `interest_back` |
|---|---|---|---|---|---|---|---|---|
| P1 | 0 | 2,500 | 0 | corrected | waiver, correction with 2,436 | 2,500 on 27 Feb | 0 on 5 Mar | 2,436 on 5 Mar |
| P2 | 50,000 | 2,500 | 0 | met | — | — | — | — |
| P3 | 0 | 596 | 0 | not tested | — | — | — | — |

At the end: `posted_balance` 596.

The fee has gone back already, so the correction gives back 0 of it, and the interest. S1 counts as corrected from then on. `52,436 × 3 + 50,000 × 15 = 907,308`, 596 cents.

## J32: a waiver after a correction

Run: rate 0, `DAYS = 100` (`C = 4`). Purchases: 400,000 on 20 Jan. Payments: 4,000 on 26 Feb; 3,990 on 20 Mar. Credits: correction for S1 on 10 Mar; waiver for S1 on 12 Mar.

| Statement | `purchases` | `payments` | `late_fee` | `interest_sum` | *interest* | `new_balance` | `minimum_due` | `flags` |
|---|---|---|---|---|---|---|---|---|
| S1 (1 Feb, due 24 Feb) | 400,000 | 0 | 0 | 0 | 0 | 400,000 | 4,000 | 0 |
| S2 (1 Mar, due 24 Mar) | 0 | 4,000 | 3,000 | 11,598,000 | 0 | 399,000 | 6,990 | 3 |
| S3 (1 Apr, due 24 Apr) | 0 | 3,990 | 0 | 12,248,130 | 0 | 392,010 | 3,920 | 2 |

| Place | `counted` | *required* | *fee that holds* | *counts as* | asked | `waived` | `fees_back` | `interest_back` |
|---|---|---|---|---|---|---|---|---|
| P1 | 0 | 4,000 | 0 | corrected | waiver, correction with 0 | 0 on 12 Mar | 3,000 on 10 Mar | — |
| P2 | 3,990 | 3,960 | 0 | met | — | — | — | — |
| P3 | 0 | 3,920 | 0 | not tested | — | — | — | — |

At the end: `posted_balance` 392,010.

Nothing is left of the fee: the waiver is applied and gives 0.

## J33: both in one window

Run: rate 0, `DAYS = 100` (`C = 4`). Purchases: 400,000 on 20 Jan. Payments: 4,000 on 26 Feb; 3,990 on 20 Mar. Credits: waiver for S1 on 10 Mar; correction for S1 on 10 Mar.

| Statement | `purchases` | `payments` | `late_fee` | `interest_sum` | *interest* | `new_balance` | `minimum_due` | `flags` |
|---|---|---|---|---|---|---|---|---|
| S1 (1 Feb, due 24 Feb) | 400,000 | 0 | 0 | 0 | 0 | 400,000 | 4,000 | 0 |
| S2 (1 Mar, due 24 Mar) | 0 | 4,000 | 3,000 | 11,598,000 | 0 | 399,000 | 6,990 | 3 |
| S3 (1 Apr, due 24 Apr) | 0 | 3,990 | 0 | 12,248,130 | 0 | 392,010 | 3,920 | 2 |

| Place | `counted` | *required* | *fee that holds* | *counts as* | asked | `waived` | `fees_back` | `interest_back` |
|---|---|---|---|---|---|---|---|---|
| P1 | 0 | 4,000 | 0 | corrected | waiver, correction with 0 | 0 on 10 Mar | 3,000 on 10 Mar | — |
| P2 | 3,990 | 3,960 | 0 | met | — | — | — | — |
| P3 | 0 | 3,920 | 0 | not tested | — | — | — | — |

At the end: `posted_balance` 392,010.

The correction goes first, also when the waiver stands before it in the stream.

## J34: the same record again

Run: rate 2,400, `DAYS = 100` (`C = 4`). Purchases: 100,000 on 20 Jan; 50,000 on 5 Feb. Payments: 100,000 on 26 Feb; 50,000 on 24 Mar. Credits: correction for S1 with 2,442 on 5 Mar; correction for S1 with 2,442 on 5 Mar; correction for S1 with 9,000 on 10 Mar.

| Statement | `purchases` | `payments` | `late_fee` | `interest_sum` | *interest* | `new_balance` | `minimum_due` | `flags` |
|---|---|---|---|---|---|---|---|---|
| S1 (1 Feb, due 24 Feb) | 100,000 | 0 | 0 | 0 | 0 | 100,000 | 2,500 | 0 |
| S2 (1 Mar, due 24 Mar) | 50,000 | 100,000 | 2,500 | 3,715,000 | 2,442 | 54,942 | 5,491 | 3 |
| S3 (1 Apr, due 24 Apr) | 0 | 50,000 | 0 | 1,114,826 | 733 | 733 | 733 | 0 |

| Place | `counted` | *required* | *fee that holds* | *counts as* | asked | `waived` | `fees_back` | `interest_back` |
|---|---|---|---|---|---|---|---|---|
| P1 | 0 | 2,500 | 0 | corrected | correction with 2,442 | — | 2,500 on 5 Mar | 2,442 on 5 Mar |
| P2 | 50,000 | 2,500 | 0 | met | — | — | — | — |
| P3 | 0 | 733 | 0 | not tested | — | — | — | — |

At the end: `posted_balance` 733.

The second and the third change nothing. The account ends as in J1.

## J35: a waiver of a fee that a correction made smaller

Run: rate 0, `DAYS = 100` (`C = 4`). Purchases: 400,000 on 20 Jan. Payments: 4,000 on 26 Feb; 3,959 on 20 Mar. Credits: correction for S1 on 26 Mar; waiver for S2 on 28 Mar.

| Statement | `purchases` | `payments` | `late_fee` | `interest_sum` | *interest* | `new_balance` | `minimum_due` | `flags` |
|---|---|---|---|---|---|---|---|---|
| S1 (1 Feb, due 24 Feb) | 400,000 | 0 | 0 | 0 | 0 | 400,000 | 4,000 | 0 |
| S2 (1 Mar, due 24 Mar) | 0 | 4,000 | 3,000 | 11,598,000 | 0 | 399,000 | 6,990 | 3 |
| S3 (1 Apr, due 24 Apr) | 0 | 3,959 | 4,100 | 12,306,633 | 0 | 392,041 | 3,920 | 3 |

| Place | `counted` | *required* | *fee that holds* | *counts as* | asked | `waived` | `fees_back` | `interest_back` |
|---|---|---|---|---|---|---|---|---|
| P1 | 0 | 4,000 | 0 | corrected | correction with 0 | — | 4,100 on 26 Mar | — |
| P2 | 3,959 | 3,960 | 3,000 | missed | waiver | 3,000 on 28 Mar | — | — |
| P3 | 0 | 3,920 | 0 | not tested | — | — | — | — |

At the end: `posted_balance` 392,041.

The correction brings the fee for S2 from 4,100 down to 3,000, and the waiver gives back those 3,000. `400,000 − 4,000 − 3,959 = 392,041`.

## J36: a correction finds a waived repeat fee

Run: rate 0, `DAYS = 100` (`C = 4`). Purchases: 400,000 on 20 Jan. Payments: 4,000 on 26 Feb; 3,990 on 20 Mar. Credits: waiver for S2 on 26 Mar; correction for S1 on 28 Mar.

| Statement | `purchases` | `payments` | `late_fee` | `interest_sum` | *interest* | `new_balance` | `minimum_due` | `flags` |
|---|---|---|---|---|---|---|---|---|
| S1 (1 Feb, due 24 Feb) | 400,000 | 0 | 0 | 0 | 0 | 400,000 | 4,000 | 0 |
| S2 (1 Mar, due 24 Mar) | 0 | 4,000 | 3,000 | 11,598,000 | 0 | 399,000 | 6,990 | 3 |
| S3 (1 Apr, due 24 Apr) | 0 | 3,990 | 4,100 | 12,306,230 | 0 | 392,010 | 3,920 | 3 |

| Place | `counted` | *required* | *fee that holds* | *counts as* | asked | `waived` | `fees_back` | `interest_back` |
|---|---|---|---|---|---|---|---|---|
| P1 | 0 | 4,000 | 0 | corrected | correction with 0 | — | 3,000 on 28 Mar | — |
| P2 | 3,990 | 3,960 | 0 | met | waiver | 4,100 on 26 Mar | — | — |
| P3 | 0 | 3,920 | 0 | not tested | — | — | — | — |

At the end: `posted_balance` 392,010.

The 4,100 are back already. The correction gives back the 3,000 alone, and S2 counts as met.

## J37: a waived fee that was paid

Run: rate 0, `DAYS = 130` (`C = 5`). Purchases: 2,000 on 20 Jan. Payments: 4,000 on 20 Mar. Credits: waiver for S1 on 26 Mar.

| Statement | `purchases` | `payments` | `late_fee` | `interest_sum` | *interest* | `new_balance` | `minimum_due` | `flags` |
|---|---|---|---|---|---|---|---|---|
| S1 (1 Feb, due 24 Feb) | 2,000 | 0 | 0 | 0 | 0 | 2,000 | 2,000 | 0 |
| S2 (1 Mar, due 24 Mar) | 0 | 0 | 2,000 | 70,000 | 0 | 4,000 | 2,500 | 3 |
| S3 (1 Apr, due 24 Apr) | 0 | 4,000 | 0 | 72,000 | 0 | −2,000 | 0 | 0 |
| S4 (1 May, due 24 May) | 0 | 0 | 0 | 0 | 0 | −2,000 | 0 | 0 |

| Place | `counted` | *required* | *fee that holds* | *counts as* | asked | `waived` | `fees_back` | `interest_back` |
|---|---|---|---|---|---|---|---|---|
| P1 | 0 | 2,000 | 2,000 | missed | waiver | 2,000 on 26 Mar | — | — |
| P2 | 4,000 | 2,500 | 0 | met | — | — | — | — |
| P3 | 0 | 0 | 0 | met | — | — | — | — |
| P4 | 0 | 0 | 0 | not tested | — | — | — | — |

At the end: `posted_balance` −2,000.

The fee was held to the minimum, 2,000. The account paid 4,000 and gets 2,000 in credit.

## J38: a wrong fee and wrong interest left unpaid, corrected in time

Run: rate 2,400, `DAYS = 130` (`C = 5`). Purchases: 100,000 on 20 Jan; 50,000 on 5 Apr. Payments: 100,000 on 26 Feb; 21 on 20 Apr. Credits: correction for S1 with 1,587 on 10 Mar.

| Statement | `purchases` | `payments` | `late_fee` | `interest_sum` | *interest* | `new_balance` | `minimum_due` | `flags` |
|---|---|---|---|---|---|---|---|---|
| S1 (1 Feb, due 24 Feb) | 100,000 | 0 | 0 | 0 | 0 | 100,000 | 2,500 | 0 |
| S2 (1 Mar, due 24 Mar) | 0 | 100,000 | 2,500 | 2,415,000 | 1,587 | 4,087 | 4,087 | 3 |
| S3 (1 Apr, due 24 Apr) | 0 | 0 | 0 | 32,696 | 21 | 21 | 21 | 0 |
| S4 (1 May, due 24 May) | 50,000 | 21 | 0 | 0 | 0 | 50,000 | 2,500 | 0 |

| Place | `counted` | *required* | *fee that holds* | *counts as* | asked | `waived` | `fees_back` | `interest_back` |
|---|---|---|---|---|---|---|---|---|
| P1 | 0 | 2,500 | 0 | corrected | correction with 1,587 | — | 2,500 on 10 Mar | 1,587 on 10 Mar |
| P2 | 0 | 0 | 0 | met | — | — | — | — |
| P3 | 21 | 21 | 0 | met | — | — | — | — |
| P4 | 0 | 2,500 | 0 | not tested | — | — | — | — |

After the TICK at 25 Mar 00:00, LEDGER: `posted_balance` 0, `cycle_payments` 0, `past_due` 0, `cycle_late_fee` 0, `grace` 1.

At the end: `posted_balance` 50,000.

`2,300,000 + 102,500 + 2,500 × 5 = 2,415,000`, 1,587 cents. S2 is 4,087, all of it wrong. On 10 March it goes back, S2 has nothing left to pay, and grace is kept: the purchase of April costs nothing.

## J39: the same, corrected after the due day

Run: rate 2,400, `DAYS = 130` (`C = 5`). Purchases: 100,000 on 20 Jan; 50,000 on 5 Apr. Payments: 100,000 on 26 Feb; 67 on 20 Apr. Credits: correction for S1 with 1,587 on 26 Mar.

| Statement | `purchases` | `payments` | `late_fee` | `interest_sum` | *interest* | `new_balance` | `minimum_due` | `flags` |
|---|---|---|---|---|---|---|---|---|
| S1 (1 Feb, due 24 Feb) | 100,000 | 0 | 0 | 0 | 0 | 100,000 | 2,500 | 0 |
| S2 (1 Mar, due 24 Mar) | 0 | 100,000 | 2,500 | 2,415,000 | 1,587 | 4,087 | 4,087 | 3 |
| S3 (1 Apr, due 24 Apr) | 0 | 0 | 4,087 | 102,175 | 67 | 67 | 67 | 3 |
| S4 (1 May, due 24 May) | 50,000 | 67 | 0 | 1,351,206 | 888 | 50,888 | 2,500 | 0 |

| Place | `counted` | *required* | *fee that holds* | *counts as* | asked | `waived` | `fees_back` | `interest_back` |
|---|---|---|---|---|---|---|---|---|
| P1 | 0 | 2,500 | 0 | corrected | correction with 1,587 | — | 6,587 on 26 Mar | 1,587 on 26 Mar |
| P2 | 0 | 0 | 0 | met | — | — | — | — |
| P3 | 67 | 67 | 0 | met | — | — | — | — |
| P4 | 0 | 2,500 | 0 | not tested | — | — | — | — |

At the end: `posted_balance` 50,888.

On 24 March 4,087 are unpaid: a fee and the loss of grace. `4,087 × 23 + 8,174 = 102,175`, 67 cents. The correction gives back `2,500 + 4,087 + 1,587 = 8,174`, but the cycle of April began charged and stays so. The purchase that is free in J38 bears `67 × 3 + 50,067 × 15 + 50,000 × 12 = 1,351,206`, 888 cents.

## J40: what stayed is given back through a later statement

Run: rate 2,400, `DAYS = 160` (`C = 6`). Purchases: 100,000 on 20 Jan; 50,000 on 5 Apr. Payments: 100,000 on 26 Feb; 67 on 20 Apr; 50,888 on 20 May. Credits: correction for S1 with 1,587 on 26 Mar; correction for S2 with 955 on 5 May.

| Statement | `purchases` | `payments` | `late_fee` | `interest_sum` | *interest* | `new_balance` | `minimum_due` | `flags` |
|---|---|---|---|---|---|---|---|---|
| S1 (1 Feb, due 24 Feb) | 100,000 | 0 | 0 | 0 | 0 | 100,000 | 2,500 | 0 |
| S2 (1 Mar, due 24 Mar) | 0 | 100,000 | 2,500 | 2,415,000 | 1,587 | 4,087 | 4,087 | 3 |
| S3 (1 Apr, due 24 Apr) | 0 | 0 | 4,087 | 102,175 | 67 | 67 | 67 | 3 |
| S4 (1 May, due 24 May) | 50,000 | 67 | 0 | 1,351,206 | 888 | 50,888 | 2,500 | 0 |
| S5 (1 Jun, due 24 Jun) | 0 | 50,888 | 0 | 0 | 0 | −955 | 0 | 0 |

| Place | `counted` | *required* | *fee that holds* | *counts as* | asked | `waived` | `fees_back` | `interest_back` |
|---|---|---|---|---|---|---|---|---|
| P1 | 0 | 2,500 | 0 | corrected | correction with 1,587 | — | 6,587 on 26 Mar | 1,587 on 26 Mar |
| P2 | 0 | 0 | 0 | corrected | correction with 955 | — | 0 on 5 May | 955 on 5 May |
| P3 | 67 | 0 | 0 | met | — | — | — | — |
| P4 | 50,888 | 2,500 | 0 | met | — | — | — | — |
| P5 | 0 | 0 | 0 | not tested | — | — | — | — |

At the end: `posted_balance` −955.

S2 was unpaid because of the mistake for S1. A correction for S2 may return what was billed after it, `67 + 888 = 955`.

## J41: a waived fee and the full balance, waived in time

Run: rate 2,400, `DAYS = 130` (`C = 5`). Purchases: 100,000 on 20 Jan; 50,000 on 10 Apr. Payments: 2,500 on 26 Feb; 99,408 on 20 Mar; 1,189 on 20 Apr. Credits: waiver for S1 on 10 Mar.

| Statement | `purchases` | `payments` | `late_fee` | `interest_sum` | *interest* | `new_balance` | `minimum_due` | `flags` |
|---|---|---|---|---|---|---|---|---|
| S1 (1 Feb, due 24 Feb) | 100,000 | 0 | 0 | 0 | 0 | 100,000 | 2,500 | 0 |
| S2 (1 Mar, due 24 Mar) | 0 | 2,500 | 2,500 | 2,902,500 | 1,908 | 101,908 | 5,427 | 3 |
| S3 (1 Apr, due 24 Apr) | 0 | 99,408 | 0 | 1,809,344 | 1,189 | 1,189 | 1,189 | 0 |
| S4 (1 May, due 24 May) | 50,000 | 1,189 | 0 | 0 | 0 | 50,000 | 2,500 | 0 |

| Place | `counted` | *required* | *fee that holds* | *counts as* | asked | `waived` | `fees_back` | `interest_back` |
|---|---|---|---|---|---|---|---|---|
| P1 | 0 | 2,500 | 2,500 | missed | waiver | 2,500 on 10 Mar | — | — |
| P2 | 99,408 | 2,902 | 0 | met | — | — | — | — |
| P3 | 1,189 | 1,189 | 0 | met | — | — | — | — |
| P4 | 0 | 2,500 | 0 | not tested | — | — | — | — |

At the end: `posted_balance` 50,000.

S2 is 101,908 with the fee in it. After the waiver `101,908 − 2,500 = 99,408` are what is left of it. Who pays that keeps grace, and the purchase of April is free. March was charged from its first day: `101,908 × 8 + 99,408 × 10 = 1,809,344`, 1,189 cents.

## J42: the same, waived after the due day

Run: rate 2,400, `DAYS = 130` (`C = 5`). Purchases: 100,000 on 20 Jan; 50,000 on 10 Apr. Payments: 2,500 on 26 Feb; 99,408 on 20 Mar; 1,216 on 20 Apr. Credits: waiver for S1 on 26 Mar.

| Statement | `purchases` | `payments` | `late_fee` | `interest_sum` | *interest* | `new_balance` | `minimum_due` | `flags` |
|---|---|---|---|---|---|---|---|---|
| S1 (1 Feb, due 24 Feb) | 100,000 | 0 | 0 | 0 | 0 | 100,000 | 2,500 | 0 |
| S2 (1 Mar, due 24 Mar) | 0 | 2,500 | 2,500 | 2,902,500 | 1,908 | 101,908 | 5,427 | 3 |
| S3 (1 Apr, due 24 Apr) | 0 | 99,408 | 0 | 1,849,344 | 1,216 | 1,216 | 1,216 | 2 |
| S4 (1 May, due 24 May) | 50,000 | 1,216 | 0 | 1,121,888 | 737 | 50,737 | 2,500 | 0 |

| Place | `counted` | *required* | *fee that holds* | *counts as* | asked | `waived` | `fees_back` | `interest_back` |
|---|---|---|---|---|---|---|---|---|
| P1 | 0 | 2,500 | 2,500 | missed | waiver | 2,500 on 26 Mar | — | — |
| P2 | 99,408 | 5,427 | 0 | met | — | — | — | — |
| P3 | 1,216 | 1,216 | 0 | met | — | — | — | — |
| P4 | 0 | 2,500 | 0 | not tested | — | — | — | — |

At the end: `posted_balance` 50,737.

On 24 March the fee of 2,500 is owed and unpaid. The minimum is met and grace is lost, rightly: a waiver judges nothing again. `101,908 × 18 + 2,500 × 6 = 1,849,344`, 1,216 cents, and in April `1,216 × 8 + 51,216 × 10 + 50,000 × 12 = 1,121,888`, 737.

## J43: open-to-buy after a waiver

Run: rate 0, `DAYS = 100`, limit 60,000 (`C = 4`). Purchases: 57,000 on 20 Jan; request for 2,000 on 26 Feb 09:00; request for 2,000 on 27 Feb 09:00. Payments: none. Credits: waiver for S1 on 26 Feb.

| Statement | `purchases` | `payments` | `late_fee` | `interest_sum` | *interest* | `new_balance` | `minimum_due` | `flags` |
|---|---|---|---|---|---|---|---|---|
| S1 (1 Feb, due 24 Feb) | 57,000 | 0 | 0 | 0 | 0 | 57,000 | 2,500 | 0 |
| S2 (1 Mar, due 24 Mar) | 0 | 0 | 2,500 | 1,655,500 | 0 | 57,000 | 2,500 | 3 |
| S3 (1 Apr, due 24 Apr) | 0 | 0 | 2,500 | 1,787,000 | 0 | 59,500 | 3,095 | 3 |

| Place | `counted` | *required* | *fee that holds* | *counts as* | asked | `waived` | `fees_back` | `interest_back` |
|---|---|---|---|---|---|---|---|---|
| P1 | 0 | 2,500 | 2,500 | missed | waiver | 2,500 on 26 Feb | — | — |
| P2 | 0 | 2,500 | 2,500 | missed | — | — | — | — |
| P3 | 0 | 3,095 | 0 | not tested | — | — | — | — |

After the TICK at 26 Feb 00:00, AUTH: `open_to_buy` 500.

After the TICK at 27 Feb 00:00, AUTH: `open_to_buy` 3,000.

At the end: `posted_balance` 59,500, `confirmed_holds` 0, `open_to_buy` 500.

Request 1 is answered 2, over the limit: `60,000 − 57,000 − 2,500 = 500` are open. From the waiver on it is 3,000, and Request 2 is answered 1. Its hold ends after 7 days like any other.

## J44: a payment credited out of turn

Run: rate 0, `DAYS = 100` (`C = 4`). Purchases: 400,000 on 20 Jan. Payments: 10 on 23 Feb as number 1; 4,000 on 26 Feb as number 0. Credits: correction for S1 on 10 Mar.

| Statement | `purchases` | `payments` | `late_fee` | `interest_sum` | *interest* | `new_balance` | `minimum_due` | `flags` |
|---|---|---|---|---|---|---|---|---|
| S1 (1 Feb, due 24 Feb) | 400,000 | 0 | 0 | 0 | 0 | 400,000 | 4,000 | 0 |
| S2 (1 Mar, due 24 Mar) | 0 | 4,010 | 3,000 | 11,597,710 | 0 | 398,990 | 6,989 | 3 |
| S3 (1 Apr, due 24 Apr) | 0 | 0 | 3,000 | 12,323,690 | 0 | 398,990 | 6,989 | 3 |

| Place | `counted` | *required* | *fee that holds* | *counts as* | asked | `waived` | `fees_back` | `interest_back` |
|---|---|---|---|---|---|---|---|---|
| P1 | 10 | 4,000 | 0 | corrected | correction with 0 | — | 3,000 on 10 Mar | — |
| P2 | 0 | 3,959 | 3,000 | missed | — | — | — | — |
| P3 | 0 | 6,989 | 0 | not tested | — | — | — | — |

At the end: `posted_balance` 398,990.

Payment 0 is taken when it comes and does not undo the fee; the correction does.

## J45: a TICK missing between the due day and the cut

Run: rate 0, `DAYS = 100` (`C = 4`). Purchases: 400,000 on 20 Jan. Payments: 4,000 on 26 Feb. Credits: correction for S1 on 27 Feb. No TICK after 20 Feb 00:00 and before 28 Feb 00:00.

| Statement | `purchases` | `payments` | `late_fee` | `interest_sum` | *interest* | `new_balance` | `minimum_due` | `flags` |
|---|---|---|---|---|---|---|---|---|
| S1 (1 Feb, due 24 Feb) | 400,000 | 0 | 0 | 0 | 0 | 400,000 | 4,000 | 0 |
| S2 (1 Mar, due 24 Mar) | 0 | 4,000 | 0 | 11,484,000 | 0 | 396,000 | 3,960 | 2 |
| S3 (1 Apr, due 24 Apr) | 0 | 0 | 3,000 | 12,300,000 | 0 | 399,000 | 6,990 | 3 |

| Place | `counted` | *required* | *fee that holds* | *counts as* | asked | `waived` | `fees_back` | `interest_back` |
|---|---|---|---|---|---|---|---|---|
| P1 | 4,000 | 4,000 | 0 | corrected | correction with 0 | — | 0 on 25 Feb | — |
| P2 | 0 | 3,960 | 3,000 | missed | — | — | — | — |
| P3 | 0 | 6,990 | 0 | not tested | — | — | — | — |

At the end: `posted_balance` 399,000.

Position decides: the TICKs were missing, so the payment is credited in the window that began on 20 February, before the due test. No fee, and nothing to correct.

## J46: a correction in the window that closes the due day

Run: rate 0, `DAYS = 100` (`C = 4`). Purchases: 400,000 on 20 Jan. Payments: none. Credits: correction for S1 on 27 Feb. No TICK after 24 Feb 00:00 and before 10 Mar 00:00.

| Statement | `purchases` | `payments` | `late_fee` | `interest_sum` | *interest* | `new_balance` | `minimum_due` | `flags` |
|---|---|---|---|---|---|---|---|---|
| S1 (1 Feb, due 24 Feb) | 400,000 | 0 | 0 | 0 | 0 | 400,000 | 4,000 | 0 |
| S2 (1 Mar, due 24 Apr) | 0 | 0 | 3,000 | 11,600,000 | 0 | 400,000 | 4,000 | 3 |
| S3 (1 Apr, due 24 Apr) | 0 | 0 | 0 | 12,400,000 | 0 | 400,000 | 4,000 | 0 |

| Place | `counted` | *required* | *fee that holds* | *counts as* | asked | `waived` | `fees_back` | `interest_back` |
|---|---|---|---|---|---|---|---|---|
| P1 | 0 | 4,000 | 0 | corrected | correction with 0 | — | 3,000 on 25 Feb | — |
| P2 | 0 | 4,000 | 0 | not tested | — | — | — | — |
| P3 | 0 | 4,000 | 0 | not tested | — | — | — | — |

At the end: `posted_balance` 400,000.

The window from 24 February to 10 March closes the due day, charges the fee, gives it back on the day after, and cuts S2.

## J47: two cuts in one step

Run: rate 0, `DAYS = 150` (`C = 5`). Purchases: 400,000 on 20 Jan. Payments: none. Credits: waiver for S1 on 10 Apr; correction for S2 on 12 Apr. No TICK after 20 Feb 00:00 and before 5 Apr 00:00.

| Statement | `purchases` | `payments` | `late_fee` | `interest_sum` | *interest* | `new_balance` | `minimum_due` | `flags` |
|---|---|---|---|---|---|---|---|---|
| S1 (1 Feb, due 24 Feb) | 400,000 | 0 | 0 | 0 | 0 | 400,000 | 4,000 | 0 |
| S2 (1 Mar, due 24 May) | 0 | 0 | 3,000 | 11,618,000 | 0 | 403,000 | 7,030 | 3 |
| S3 (1 Apr, due 24 May) | 0 | 0 | 0 | 12,493,000 | 0 | 403,000 | 4,030 | 0 |
| S4 (1 May, due 24 May) | 0 | 0 | 0 | 0 | 0 | 400,000 | 4,000 | 0 |

| Place | `counted` | *required* | *fee that holds* | *counts as* | asked | `waived` | `fees_back` | `interest_back` |
|---|---|---|---|---|---|---|---|---|
| P1 | 0 | 4,000 | 3,000 | missed | waiver | 3,000 on 10 Apr | — | — |
| P2 | 0 | 4,000 | 0 | corrected | correction with 0 | — | 0 on 25 May | — |
| P3 | 0 | 4,000 | 0 | not tested | — | — | — | — |
| P4 | 0 | 4,000 | 4,000 | missed | — | — | — | — |

At the end: `posted_balance` 404,000.

S2 and S3 are cut on 5 April and both fall due on 24 May. S2 is never tested, since S3 is the last statement by then. Its correction waits for that day and finds nothing.

## J48: a fee after the last cut

Run: rate 0, `DAYS = 60` (`C = 2`). Purchases: 400,000 on 20 Jan. Payments: none. Credits: waiver for S1 on 26 Feb.

| Statement | `purchases` | `payments` | `late_fee` | `interest_sum` | *interest* | `new_balance` | `minimum_due` | `flags` |
|---|---|---|---|---|---|---|---|---|
| S1 (1 Feb, due 24 Feb) | 400,000 | 0 | 0 | 0 | 0 | 400,000 | 4,000 | 0 |

| Place | `counted` | *required* | *fee that holds* | *counts as* | asked | `waived` | `fees_back` | `interest_back` |
|---|---|---|---|---|---|---|---|---|
| P1 | 0 | 4,000 | 3,000 | missed | waiver | 3,000 on 26 Feb | — | — |

At the end: `posted_balance` 400,000.

The range ends on 29 February. The fee and its credit are on no statement.

## J49: interest on a waived fee

Run: rate 2,400, `DAYS = 100` (`C = 4`). Purchases: 100,000 on 20 Jan. Payments: none. Credits: waiver for S1 on 26 Mar.

| Statement | `purchases` | `payments` | `late_fee` | `interest_sum` | *interest* | `new_balance` | `minimum_due` | `flags` |
|---|---|---|---|---|---|---|---|---|
| S1 (1 Feb, due 24 Feb) | 100,000 | 0 | 0 | 0 | 0 | 100,000 | 2,500 | 0 |
| S2 (1 Mar, due 24 Mar) | 0 | 0 | 2,500 | 2,915,000 | 1,916 | 104,416 | 5,460 | 3 |
| S3 (1 Apr, due 24 Apr) | 0 | 0 | 4,100 | 3,252,196 | 2,138 | 108,154 | 7,319 | 3 |

| Place | `counted` | *required* | *fee that holds* | *counts as* | asked | `waived` | `fees_back` | `interest_back` |
|---|---|---|---|---|---|---|---|---|
| P1 | 0 | 2,500 | 2,500 | missed | waiver | 2,500 on 26 Mar | — | — |
| P2 | 0 | 5,460 | 4,100 | missed | — | — | — | — |
| P3 | 0 | 7,319 | 0 | not tested | — | — | — | — |

At the end: `posted_balance` 108,154.

The fee was owed on the 30 days from 25 February to 25 March and bore interest on them: `2,500 × 30 = 75,000`, 49 cents. They stay.

## J50: the totals of the year keep a fee that was given back

Run: rate 0, `DAYS = 130` (`C = 5`). Purchases: 400,000 on 20 Jan. Payments: 4,000 on 26 Feb; 3,990 on 20 Mar. Credits: correction for S1 on 26 Mar.

| Statement | `purchases` | `payments` | `late_fee` | `interest_sum` | *interest* | `new_balance` | `minimum_due` | `flags` |
|---|---|---|---|---|---|---|---|---|
| S1 (1 Feb, due 24 Feb) | 400,000 | 0 | 0 | 0 | 0 | 400,000 | 4,000 | 0 |
| S2 (1 Mar, due 24 Mar) | 0 | 4,000 | 3,000 | 11,598,000 | 0 | 399,000 | 6,990 | 3 |
| S3 (1 Apr, due 24 Apr) | 0 | 3,990 | 4,100 | 12,300,230 | 0 | 392,010 | 3,920 | 3 |
| S4 (1 May, due 24 May) | 0 | 0 | 3,000 | 11,781,300 | 0 | 395,010 | 6,950 | 3 |

| Place | `counted` | *required* | *fee that holds* | *counts as* | asked | `waived` | `fees_back` | `interest_back` |
|---|---|---|---|---|---|---|---|---|
| P1 | 0 | 4,000 | 0 | corrected | correction with 0 | — | 7,100 on 26 Mar | — |
| P2 | 3,990 | 3,960 | 0 | met | — | — | — | — |
| P3 | 0 | 3,920 | 3,000 | missed | — | — | — | — |
| P4 | 0 | 6,950 | 0 | not tested | — | — | — | — |

On the page of S3: 26 Mar late fees given back, S1, 7,100; the payment for S1 was in time; 12 years at the minimum, in total 392,010; 36 payments of 10,890, saving 0.

At the end: `posted_balance` 395,010.

S3's totals of the year: 7,100 of late fees. They keep the fees that were given back, and the credit stands among the credits.

## J51: a purchase in parts on both sides of a cut

Run: rate 0, `DAYS = 100` (`C = 4`). Purchases: request for 100,000 on 20 Jan, cleared as 60,000 on 20 Jan and 40,000 on 5 Feb. Payments: 2,500 on 20 Feb. Credits: none.

| Statement | `purchases` | `payments` | `late_fee` | `interest_sum` | *interest* | `new_balance` | `minimum_due` | `flags` |
|---|---|---|---|---|---|---|---|---|
| S1 (1 Feb, due 24 Feb) | 60,000 | 0 | 0 | 0 | 0 | 60,000 | 2,500 | 0 |
| S2 (1 Mar, due 24 Mar) | 40,000 | 2,500 | 0 | 2,707,500 | 0 | 97,500 | 2,500 | 2 |
| S3 (1 Apr, due 24 Apr) | 0 | 0 | 2,500 | 3,042,500 | 0 | 100,000 | 3,500 | 3 |

| Place | `counted` | *required* | *fee that holds* | *counts as* | asked | `waived` | `fees_back` | `interest_back` |
|---|---|---|---|---|---|---|---|---|
| P1 | 2,500 | 2,500 | 0 | met | — | — | — | — |
| P2 | 0 | 2,500 | 2,500 | missed | — | — | — | — |
| P3 | 0 | 3,500 | 0 | not tested | — | — | — | — |

On the page of S1: other parts 60,000; 2 years at the minimum, in total 60,000; no line for 36 months.

On the page of S2: 5 Feb purchase of 100,000; other parts −60,000; 3 years at the minimum, in total 97,500; no line for 36 months.

At the end: `posted_balance` 100,000.

An approval keeps the sum of its parts and the second of the last one. Read from the last table, the page of S1 cannot name the first part, and the page of S2 names the whole purchase and takes the first part off again. The sums are right on both.

## J52: twenty-two accounts

Notices: what a cut writes into the place of its statement. The figures were worked in exact fractions, the payment of 36 months by trying cent after cent.

| `new_balance` | rate | `minimum_due` | `notice` | `months` | printed | `months_cost` | `payment_36` |
|---|---|---|---|---|---|---|---|
| 2,500 | 2,400 | 2,500 | none | — | — | — | — |
| 2,501 | 2,400 | 2,500 | short | 2 | 2 months | 2,552 | — |
| 20,000 | 2,400 | 2,500 | short | 9 | 9 months | 22,015 | — |
| 65,000 | 2,400 | 2,500 | short | 38 | 3 years | 92,665 | — |
| 100,000 | 2,400 | 2,500 | full | 74 | 6 years | 188,028 | 3,924 |
| 100,000 | 1,200 | 2,500 | full | 52 | 4 years | 128,349 | 3,322 |
| 500,000 | 2,400 | 5,000 | full | 231 | 19 years | 1,372,488 | 19,617 |
| 1,000,000 | 2,400 | 10,000 | full | 298 | 25 years | 2,852,951 | 39,233 |
| 102,500 | 0 | 2,500 | short | 41 | 3 years | 102,500 | — |
| 102,501 | 0 | 2,500 | full | 42 | 4 years | 102,501 | 2,848 |
| 100,000 | 2,400 | 5,960 | short | 74 | 6 years | 188,028 | — |
| 100,000 | 2,400 | 3,923 | full | 74 | 6 years | 188,028 | 3,924 |
| 100,000 | 2,400 | 3,924 | full | 74 | 6 years | 188,028 | 3,924 |
| 100,000 | 2,400 | 3,925 | short | 74 | 6 years | 188,028 | — |
| 54,942 | 2,400 | 5,491 | short | 30 | 3 years | 73,096 | — |
| 500,000 | 10,000 | 5,000 | full | 297 | 25 years | 4,183,959 | 44,141 |
| 250,000 | 2,999 | 2,500 | full | 173 | 14 years | 740,881 | 10,612 |
| 40,000 | 3,650 | 2,500 | short | 23 | 23 months | 55,641 | — |
| 20,000,000,000 | 10,000 | 99,999,999 | never | — | — | — | 1,765,627,480 |
| 20,000,000,000 | 0 | 99,999,999 | too long | — | — | — | — |
| 10,000,000,000 | 0 | 99,999,999 | full | 1,155 | 96 years | 10,000,000,000 | 277,777,778 |
| −5,000 | 2,400 | 0 | none | — | — | — | — |

- At 24% and 100,000 the 36-month payment is 3,924. It is not shown to an account whose minimum is 3,925, and it is to one with 3,924.
- At a rate of 0 the 36 payments are rounded up to the cent: `2,848 × 36 = 102,528`, 27 more than 102,501. The saving is shown as 0.
- 100% on 20,000,000,000 brings more interest in a month than the greatest minimum, 99,999,999. At 0% the same balance takes more than 1,200 months.

## J53: the time to repay, by hand

Months: 20,000 at rate 2,400.

| Month | Balance | Interest | With interest | Payment | Left |
|---|---|---|---|---|---|
| 1 | 20,000 | 400 | 20,400 | 2,500 | 17,900 |
| 2 | 17,900 | 358 | 18,258 | 2,500 | 15,758 |
| 3 | 15,758 | 315 | 16,073 | 2,500 | 13,573 |
| 4 | 13,573 | 271 | 13,844 | 2,500 | 11,344 |
| 5 | 11,344 | 227 | 11,571 | 2,500 | 9,071 |
| 6 | 9,071 | 181 | 9,252 | 2,500 | 6,752 |
| 7 | 6,752 | 135 | 6,887 | 2,500 | 4,387 |
| 8 | 4,387 | 88 | 4,475 | 2,500 | 1,975 |
| 9 | 1,975 | 40 | 2,015 | 2,015 | 0 |

9 months, cost 22,015. 1% of the balance with the month's interest stays below 2,500, so every payment but the last is 2,500. In month 9 the interest is 39.5 cents, and half a cent is rounded up.

## J54: the time to repay a larger balance

Months: 500,000 at rate 2,400.

| Month | Balance | Interest | With interest | Payment | Left |
|---|---|---|---|---|---|
| 1 | 500,000 | 10,000 | 510,000 | 15,100 | 494,900 |
| 2 | 494,900 | 9,898 | 504,798 | 14,945 | 489,853 |
| … | | | | | |
| 176 | 83,172 | 1,663 | 84,835 | 2,511 | 82,324 |
| 177 | 82,324 | 1,646 | 83,970 | 2,500 | 81,470 |
| 178 | 81,470 | 1,629 | 83,099 | 2,500 | 80,599 |
| … | | | | | |
| 230 | 3,106 | 62 | 3,168 | 2,500 | 668 |
| 231 | 668 | 13 | 681 | 681 | 0 |

231 months, cost 1,372,488, printed as 19 years. The first payment is `5,100 + 10,000 = 15,100`: 1% of 510,000 and the interest. Until month 176 that is more than 2,500.

## J55: where the printed time changes

Edges: the least and the greatest balance that take so many months, at rate 2,400 and a minimum of 2,500.

| `months` | printed | least balance | greatest balance |
|---|---|---|---|
| 23 | 23 months | 44,145 | 45,729 |
| 24 | 2 years | 45,730 | 47,283 |
| 29 | 2 years | 53,203 | 54,610 |
| 30 | 3 years | 54,611 | 55,990 |
| 41 | 3 years | 68,390 | 69,499 |
| 42 | 4 years | 69,500 | 70,587 |

Up to 41 months the printed time is not above 3 years, and nothing is said of 36 months.

## J56: what a statement requires

Required: the ordinary formula, on what is left of balance, fee and interest.

| Case | balance | fee | interest | off the balance | off the fee | off the interest | `minimum_due` | *required* |
|---|---|---|---|---|---|---|---|---|
| an ordinary statement, the fee is back | 100,000 | 3,000 | 0 | 3,000 | 3,000 | 0 | 4,000 | 2,500 |
| only the fee was owed | 3,000 | 3,000 | 0 | 3,000 | 3,000 | 0 | 3,000 | 0 |
| a large balance | 400,000 | 3,000 | 0 | 3,000 | 3,000 | 0 | 7,000 | 3,970 |
| a small balance | 6,000 | 3,000 | 0 | 3,000 | 3,000 | 0 | 3,060 | 2,500 |
| the fee stands on an earlier statement | 100,000 | 0 | 0 | 3,000 | 0 | 0 | 2,500 | 2,500 |
| J1: fee and interest | 54,942 | 2,500 | 2,442 | 4,942 | 2,500 | 2,442 | 5,491 | 2,500 |
| a large balance, both back | 400,000 | 3,000 | 7,000 | 10,000 | 3,000 | 7,000 | 14,000 | 3,900 |
| the same, half the interest back | 400,000 | 3,000 | 7,000 | 6,500 | 3,000 | 3,500 | 14,000 | 7,435 |
| a small balance, the fee back | 5,950 | 3,000 | 2,950 | 3,000 | 3,000 | 0 | 5,950 | 2,950 |
| nothing is back | 399,000 | 3,000 | 0 | 0 | 0 | 0 | 6,990 | 6,990 |

In the second case nothing is owed and nothing is asked for. In the sixth, taking the fee alone out would leave 2,966: who pays 2,500 would be past due for interest that is already back (J3 has that amount, where the interest was not given back).

## J57: the bound of the interest given back

Bound: 2,442, 794 and 500 billed on S2, S3 and S4, together 3,736. Each correction is applied with what those before it left.

| Case | Corrections in their order | Given back |
|---|---|---|
| all after S1, then after S2 | S1: 3,736, S2: 1,294 | 3,736 and 0 |
| one range after the other | S1: 2,442, S2: 1,294 | 2,442 and 1,294 |
| the later statement first | S2: 1,294, S1: 3,736 | 1,294 and 2,442 |
| more than was billed after S3 | S3: 600 | 500 |
| one cent too many | S1: 3,737 | 3,736 |
| three, the last finds the middle taken | S3: 500, S1: 3,000, S2: 794 | 500 and 3,000 and 236 |

In the second case, "what was billed after S2, less all that was given back" would leave `1,294 − 2,442`, nothing, although the 2,442 were billed on S2.

## J58: which records are taken

Records: a correction with amount 500 for S1 of account slot 1, stamped at the start of the range, and what one change makes of it. The base run has 2 accounts, 4 statements and 6 approvals each, so the places are the slots 25 to 32.

| Changed | Outcome |
|---|---|
| none | taken, `interest_asked` 500 |
| reason 1, amount 0 | taken, `interest_asked` 0 |
| amount 0 | taken, `interest_asked` 0 |
| amount 99,999,999 | taken, `interest_asked` 99,999,999 |
| reason 1, amount 1 | dead letter, 11 |
| amount 100,000,000 | dead letter, 11 |
| amount −1 | dead letter, 11 |
| reason 0 | dead letter, 11 |
| reason 3 | dead letter, 11 |
| place 25 | taken, `interest_asked` 500 |
| place 28 | taken, `interest_asked` 500 |
| place 29 | dead letter, 11 |
| place 29, account 2 | taken, `interest_asked` 500 |
| place 32, account 2 | taken, `interest_asked` 500 |
| place 33, account 3 | dead letter, 8 |
| place 24 | dead letter, 11 |
| account 0 | dead letter, 11 |
| byte 32 set | dead letter, 11 |
| byte 69 set | dead letter, 11 |
| byte 127 set | dead letter, 11 |
| time 1,830,211,200,000,000,000 | taken, `interest_asked` 500 |
| time 1,830,211,199,999,999,999 | dead letter, 11 |
| time 1,838,937,600,000,000,000 | dead letter, 11 |
| version 8, place 5 | dead letter, 11 |
| version 8 | dead letter, 8 |

The number is the `dlq_reason`; `dlq_op_index` is 0 for reason 11 and 255 for reason 8. Version 8 has no places, so there the slot lies behind the end of the table.

## J59: the bytes of a record

Bytes: the correction of J1, with interest 2,442 for S1 of account slot 1 at 2028-03-05 12:00 (`1,835,870,400,000,000,000`) and `sequence_id` 7. Its place is place 26.

```
07000000000000000080a7e566527a19
1a000000160001a08a09000000000000
00000000000000002b2b8c6801000000
00000000000000000000000000000000
01000000020000000000000000000000
00000000000000000000000000000000
00000000000000000000000000000000
00000000000000000000000000000000
```

`record_crc32 = 0x688c2b2b`. Bytes 16 to 19 name the place, byte 20 is 22, byte 24 begins the interest, byte 64 the account slot, and byte 68 is the reason.

## J60: the ceiling

Starts: the two fee amounts, the two ceilings, and whether a run begins.

| `LATE_FEE_FIRST` | `LATE_FEE_REPEAT` | `LATE_FEE_FIRST_MAX` | `LATE_FEE_REPEAT_MAX` | A start |
|---|---|---|---|---|
| 3,000 | 4,100 | 3,000 | 4,100 | runs |
| 3,001 | 4,100 | 3,000 | 4,100 | refused |
| 3,000 | 4,101 | 3,000 | 4,100 | refused |
| 0 | 0 | 3,000 | 4,100 | runs |
| 0 | 0 | 0 | 0 | runs |
| 3,200 | 4,300 | 3,200 | 4,300 | runs |
| 4,100 | 3,000 | 4,100 | 4,100 | runs |
| 65,535 | 65,535 | 65,535 | 65,535 | runs |
| 3,000 | 4,100 | 65,536 | 4,100 | refused |

A repeat amount below the first one is allowed, as before.

## J61: the slots of a year

Slots: `A = 20`, `DAYS = 366` from 1 January 2028 and `N = 300`.

| What | Value |
|---|---|
| `C` | 12 |
| `slot_count` at version 8 | 6,281 |
| `slot_count` at this version | 6,521 |
| `page(0, 0)` | 6,281 |
| `page(1, 0)` | 6,293 |
| `page(1, 11)` | 6,304 |

The two tables differ in size, so no run changes into or out of this version between two barriers.

## J62: the sixth statement after a waived one

Run: rate 0, `DAYS = 250` (`C = 9`). Purchases: 500,000 on 20 Jan. Payments: 5,000 on 20 Mar; 5,000 on 20 Apr; 5,000 on 20 May; 5,000 on 20 Jun; 5,000 on 20 Jul. Credits: waiver for S1 on 27 Feb.

| Statement | `purchases` | `payments` | `late_fee` | `interest_sum` | *interest* | `new_balance` | `minimum_due` | `flags` |
|---|---|---|---|---|---|---|---|---|
| S1 (1 Feb, due 24 Feb) | 500,000 | 0 | 0 | 0 | 0 | 500,000 | 5,000 | 0 |
| S2 (1 Mar, due 24 Mar) | 0 | 0 | 3,000 | 14,506,000 | 0 | 500,000 | 5,000 | 3 |
| S3 (1 Apr, due 24 Apr) | 0 | 5,000 | 0 | 15,435,000 | 0 | 495,000 | 4,950 | 2 |
| S4 (1 May, due 24 May) | 0 | 5,000 | 0 | 14,790,000 | 0 | 490,000 | 4,900 | 2 |
| S5 (1 Jun, due 24 Jun) | 0 | 5,000 | 0 | 15,125,000 | 0 | 485,000 | 4,850 | 2 |
| S6 (1 Jul, due 24 Jul) | 0 | 5,000 | 0 | 14,490,000 | 0 | 480,000 | 4,800 | 2 |
| S7 (1 Aug, due 24 Aug) | 0 | 5,000 | 0 | 14,815,000 | 0 | 475,000 | 4,750 | 2 |
| S8 (1 Sep, due 24 Sep) | 0 | 0 | 4,100 | 14,757,800 | 0 | 479,100 | 8,891 | 3 |

| Place | `counted` | *required* | *fee that holds* | *counts as* | asked | `waived` | `fees_back` | `interest_back` |
|---|---|---|---|---|---|---|---|---|
| P1 | 0 | 5,000 | 3,000 | missed | waiver | 3,000 on 27 Feb | — | — |
| P2 | 5,000 | 5,000 | 0 | met | — | — | — | — |
| P3 | 5,000 | 4,950 | 0 | met | — | — | — | — |
| P4 | 5,000 | 4,900 | 0 | met | — | — | — | — |
| P5 | 5,000 | 4,850 | 0 | met | — | — | — | — |
| P6 | 5,000 | 4,800 | 0 | met | — | — | — | — |
| P7 | 0 | 4,750 | 4,100 | missed | — | — | — | — |
| P8 | 0 | 8,891 | 0 | not tested | — | — | — | — |

At the end: `posted_balance` 479,100.

S1 was missed and its fee waived. S7 is the sixth statement after it: the fee for missing it is still a repeat. `500,000 − 5 × 5,000 = 475,000`, and 4,100.

## J63: the seventh

Run: rate 0, `DAYS = 280` (`C = 10`). Purchases: 500,000 on 20 Jan. Payments: 5,000 on 20 Mar; 5,000 on 20 Apr; 5,000 on 20 May; 5,000 on 20 Jun; 5,000 on 20 Jul; 5,000 on 20 Aug. Credits: waiver for S1 on 27 Feb.

| Statement | `purchases` | `payments` | `late_fee` | `interest_sum` | *interest* | `new_balance` | `minimum_due` | `flags` |
|---|---|---|---|---|---|---|---|---|
| S1 (1 Feb, due 24 Feb) | 500,000 | 0 | 0 | 0 | 0 | 500,000 | 5,000 | 0 |
| S2 (1 Mar, due 24 Mar) | 0 | 0 | 3,000 | 14,506,000 | 0 | 500,000 | 5,000 | 3 |
| S3 (1 Apr, due 24 Apr) | 0 | 5,000 | 0 | 15,435,000 | 0 | 495,000 | 4,950 | 2 |
| S4 (1 May, due 24 May) | 0 | 5,000 | 0 | 14,790,000 | 0 | 490,000 | 4,900 | 2 |
| S5 (1 Jun, due 24 Jun) | 0 | 5,000 | 0 | 15,125,000 | 0 | 485,000 | 4,850 | 2 |
| S6 (1 Jul, due 24 Jul) | 0 | 5,000 | 0 | 14,490,000 | 0 | 480,000 | 4,800 | 2 |
| S7 (1 Aug, due 24 Aug) | 0 | 5,000 | 0 | 14,815,000 | 0 | 475,000 | 4,750 | 2 |
| S8 (1 Sep, due 24 Sep) | 0 | 5,000 | 0 | 14,660,000 | 0 | 470,000 | 4,700 | 2 |
| S9 (1 Oct, due 24 Oct) | 0 | 0 | 3,000 | 14,121,000 | 0 | 473,000 | 7,730 | 3 |

| Place | `counted` | *required* | *fee that holds* | *counts as* | asked | `waived` | `fees_back` | `interest_back` |
|---|---|---|---|---|---|---|---|---|
| P1 | 0 | 5,000 | 3,000 | missed | waiver | 3,000 on 27 Feb | — | — |
| P2 | 5,000 | 5,000 | 0 | met | — | — | — | — |
| P3 | 5,000 | 4,950 | 0 | met | — | — | — | — |
| P4 | 5,000 | 4,900 | 0 | met | — | — | — | — |
| P5 | 5,000 | 4,850 | 0 | met | — | — | — | — |
| P6 | 5,000 | 4,800 | 0 | met | — | — | — | — |
| P7 | 5,000 | 4,750 | 0 | met | — | — | — | — |
| P8 | 0 | 4,700 | 3,000 | missed | — | — | — | — |
| P9 | 0 | 7,730 | 0 | not tested | — | — | — | — |

At the end: `posted_balance` 473,000.

S7 is met and S8 missed. S1 is seven statements back, and the fee is a first one. `500,000 − 6 × 5,000 = 470,000`, and 3,000.

## J64: a repeat whose cause is a wrong fee, and a right fee seven statements back

Run: rate 0, `DAYS = 280` (`C = 10`). Purchases: 500,000 on 20 Jan. Payments: 8,030 on 20 Mar; 5,000 on 20 Apr; 5,000 on 20 May; 5,000 on 20 Jun; 5,000 on 20 Jul; 5,000 on 26 Aug. Credits: correction for S7 on 26 Sep.

| Statement | `purchases` | `payments` | `late_fee` | `interest_sum` | *interest* | `new_balance` | `minimum_due` | `flags` |
|---|---|---|---|---|---|---|---|---|
| S1 (1 Feb, due 24 Feb) | 500,000 | 0 | 0 | 0 | 0 | 500,000 | 5,000 | 0 |
| S2 (1 Mar, due 24 Mar) | 0 | 0 | 3,000 | 14,518,000 | 0 | 503,000 | 8,030 | 3 |
| S3 (1 Apr, due 24 Apr) | 0 | 8,030 | 0 | 15,488,610 | 0 | 494,970 | 4,949 | 2 |
| S4 (1 May, due 24 May) | 0 | 5,000 | 0 | 14,789,100 | 0 | 489,970 | 4,899 | 2 |
| S5 (1 Jun, due 24 Jun) | 0 | 5,000 | 0 | 15,124,070 | 0 | 484,970 | 4,849 | 2 |
| S6 (1 Jul, due 24 Jul) | 0 | 5,000 | 0 | 14,489,100 | 0 | 479,970 | 4,799 | 2 |
| S7 (1 Aug, due 24 Aug) | 0 | 5,000 | 0 | 14,814,070 | 0 | 474,970 | 4,749 | 2 |
| S8 (1 Sep, due 24 Sep) | 0 | 5,000 | 4,100 | 14,721,870 | 0 | 474,070 | 8,840 | 3 |
| S9 (1 Oct, due 24 Oct) | 0 | 0 | 4,100 | 14,219,600 | 0 | 472,970 | 7,729 | 3 |

| Place | `counted` | *required* | *fee that holds* | *counts as* | asked | `waived` | `fees_back` | `interest_back` |
|---|---|---|---|---|---|---|---|---|
| P1 | 0 | 5,000 | 3,000 | missed | — | — | — | — |
| P2 | 8,030 | 8,030 | 0 | met | — | — | — | — |
| P3 | 5,000 | 4,949 | 0 | met | — | — | — | — |
| P4 | 5,000 | 4,899 | 0 | met | — | — | — | — |
| P5 | 5,000 | 4,849 | 0 | met | — | — | — | — |
| P6 | 5,000 | 4,799 | 0 | met | — | — | — | — |
| P7 | 0 | 4,749 | 0 | corrected | correction with 0 | — | 5,200 on 26 Sep | — |
| P8 | 0 | 4,699 | 3,000 | missed | — | — | — | — |
| P9 | 0 | 7,729 | 0 | not tested | — | — | — | — |

At the end: `posted_balance` 472,970.

S1 was missed, rightly. The payment for S7 entered two days late and cost 4,100, a repeat because of S1. S8 was missed and cost 4,100. Without the fee of S7, S8 requires 1% of `500,000 − 8,030 − 4 × 5,000 − 5,000 + 3,000 = 469,970`, 4,699, and none of the six statements before it holds a fee: 3,000. `4,100 + 1,100 = 5,200` go back.

## J65: a repeat amount below the first

Run: rate 0, `DAYS = 100`, late fees 4,100 and 3,000, ceilings 4,100 and 4,100 (`C = 4`). Purchases: 400,000 on 20 Jan. Payments: 4,000 on 26 Feb. Credits: correction for S1 on 26 Mar.

| Statement | `purchases` | `payments` | `late_fee` | `interest_sum` | *interest* | `new_balance` | `minimum_due` | `flags` |
|---|---|---|---|---|---|---|---|---|
| S1 (1 Feb, due 24 Feb) | 400,000 | 0 | 0 | 0 | 0 | 400,000 | 4,000 | 0 |
| S2 (1 Mar, due 24 Mar) | 0 | 4,000 | 4,000 | 11,604,000 | 0 | 400,000 | 8,000 | 3 |
| S3 (1 Apr, due 24 Apr) | 0 | 0 | 3,000 | 12,396,000 | 0 | 399,000 | 6,990 | 3 |

| Place | `counted` | *required* | *fee that holds* | *counts as* | asked | `waived` | `fees_back` | `interest_back` |
|---|---|---|---|---|---|---|---|---|
| P1 | 0 | 4,000 | 0 | corrected | correction with 0 | — | 4,000 on 26 Mar | — |
| P2 | 0 | 3,960 | 3,000 | missed | — | — | — | — |
| P3 | 0 | 6,990 | 0 | not tested | — | — | — | — |

At the end: `posted_balance` 399,000.

S1 cost its minimum of 4,000, and S2 a repeat of 3,000. Judged again, S2 would be a first miss, with `min(4,100, 3,960)`. A correction charges nothing, so 3,000 stay and the 4,000 go back.

## J66: two corrections that ask for the same interest

Run: rate 2,400, `DAYS = 130` (`C = 5`). Purchases: 100,000 on 20 Jan; 50,000 on 5 Feb. Payments: 100,000 on 26 Feb; 54,942 on 24 Mar. Credits: correction for S1 with 3,236 on 5 Apr; correction for S2 with 794 on 6 Apr.

| Statement | `purchases` | `payments` | `late_fee` | `interest_sum` | *interest* | `new_balance` | `minimum_due` | `flags` |
|---|---|---|---|---|---|---|---|---|
| S1 (1 Feb, due 24 Feb) | 100,000 | 0 | 0 | 0 | 0 | 100,000 | 2,500 | 0 |
| S2 (1 Mar, due 24 Mar) | 50,000 | 100,000 | 2,500 | 3,715,000 | 2,442 | 54,942 | 5,491 | 3 |
| S3 (1 Apr, due 24 Apr) | 0 | 54,942 | 0 | 1,208,724 | 794 | 794 | 794 | 0 |
| S4 (1 May, due 24 May) | 0 | 0 | 0 | 0 | 0 | −4,942 | 0 | 0 |

| Place | `counted` | *required* | *fee that holds* | *counts as* | asked | `waived` | `fees_back` | `interest_back` |
|---|---|---|---|---|---|---|---|---|
| P1 | 0 | 2,500 | 0 | corrected | correction with 3,236 | — | 2,500 on 5 Apr | 3,236 on 5 Apr |
| P2 | 54,942 | 2,500 | 0 | corrected | correction with 794 | — | 0 on 6 Apr | 0 on 6 Apr |
| P3 | 0 | 0 | 0 | met | — | — | — | — |
| P4 | 0 | 0 | 0 | not tested | — | — | — | — |

At the end: `posted_balance` −4,942.

As J4 up to 5 April. The 794 billed on S3 are among the 3,236 that went back, so the second correction returns nothing.

## J67: a step inside a day

Run: rate 0, `DAYS = 100`, limit 500,000 (`C = 4`). Purchases: 400,000 on 20 Jan. Payments: 4,000 on 26 Feb. Credits: waiver for S1 on 5 Mar. A TICK more at 5 Mar 18:00.

| Statement | `purchases` | `payments` | `late_fee` | `interest_sum` | *interest* | `new_balance` | `minimum_due` | `flags` |
|---|---|---|---|---|---|---|---|---|
| S1 (1 Feb, due 24 Feb) | 400,000 | 0 | 0 | 0 | 0 | 400,000 | 4,000 | 0 |
| S2 (1 Mar, due 24 Mar) | 0 | 4,000 | 3,000 | 11,598,000 | 0 | 399,000 | 6,990 | 3 |
| S3 (1 Apr, due 24 Apr) | 0 | 0 | 3,960 | 12,316,680 | 0 | 399,960 | 7,959 | 3 |

| Place | `counted` | *required* | *fee that holds* | *counts as* | asked | `waived` | `fees_back` | `interest_back` |
|---|---|---|---|---|---|---|---|---|
| P1 | 0 | 4,000 | 3,000 | missed | waiver | 3,000 on 5 Mar | — | — |
| P2 | 0 | 3,960 | 3,960 | missed | — | — | — | — |
| P3 | 0 | 7,959 | 0 | not tested | — | — | — | — |

After the TICK at 5 Mar 18:00, LEDGER: `posted_balance` 396,000.

After the TICK at 5 Mar 18:00, AUTH: `open_to_buy` 104,000.

At the end: `posted_balance` 399,960.

The step at 18:00 closes no day. It gives the 3,000 back, `399,000 − 3,000 = 396,000`, and `500,000 − 396,000 = 104,000` can be spent from then on, not from midnight.

## J68: interest given back on a day before its statement is cut

Run: rate 2,400, `DAYS = 100` (`C = 4`). Purchases: 100,000 on 20 Jan; 50,000 on 5 Feb. Payments: 100,000 on 26 Feb. Credits: correction for S1 with 2,442 on 27 Feb. No TICK after 28 Feb 00:00 and before 10 Mar 00:00.

| Statement | `purchases` | `payments` | `late_fee` | `interest_sum` | *interest* | `new_balance` | `minimum_due` | `flags` |
|---|---|---|---|---|---|---|---|---|
| S1 (1 Feb, due 24 Feb) | 100,000 | 0 | 0 | 0 | 0 | 100,000 | 2,500 | 0 |
| S2 (1 Mar, due 24 Apr) | 50,000 | 100,000 | 2,500 | 3,705,000 | 2,436 | 52,436 | 2,960 | 3 |
| S3 (1 Apr, due 24 Apr) | 0 | 0 | 0 | 1,550,000 | 1,019 | 51,019 | 2,500 | 0 |

| Place | `counted` | *required* | *fee that holds* | *counts as* | asked | `waived` | `fees_back` | `interest_back` |
|---|---|---|---|---|---|---|---|---|
| P1 | 0 | 2,500 | 0 | corrected | correction with 2,442 | — | 2,500 on 27 Feb | 2,436 on 2 Mar |
| P2 | 0 | 2,500 | 0 | not tested | — | — | — | — |
| P3 | 0 | 2,500 | 0 | not tested | — | — | — | — |

On the page of S2: 5 Feb purchase of 50,000; 27 Feb late fees given back, S1, 2,500; the payment for S1 was in time; 2 years at the minimum, in total 68,668; no line for 36 months.

On the page of S3: 2 Mar interest given back, S1, 2,436; 2 years at the minimum, in total 66,222; no line for 36 months.

At the end: `posted_balance` 51,019.

As J8, but S2 closes on 1 March and is cut on 10 March. In that step the 2,436 are billed and go back on 2 March. The closing day decides on which page a credit stands: 2 March is after the closing day of S2, so it stands on S3. On S2, `50,000 + 2,436 = 52,436`; S3 has `50,000 × 31 = 1,550,000`, 1,019 cents, and `50,000 + 1,019 = 51,019`.

