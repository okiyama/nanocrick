# Notes: text of payments completed (planned as rules version 15)

Worktree `/home/julian/Projects/nanocrick-pay-text`, branch `cc/pay-text`, base `cc/v8-text` `0b46ff5a`. Scratch: `/tmp/claude-1000/s/932045526554/scratchpad/paytext.d1He`. Started 30 Dec 17:20; last resume from suspend before that 15:12:46.

## Decisions on the way (against the source draft)

1. **A return names the time stamp of the payment it returns** (payload 72..80), and matches only when amount and time are equal. The draft matched on number and amount. Two holes close: (a) the return of a payment that was refused under a used number (same number, same amount, e.g. two minimums of 2,500) would have taken back the *other*, good payment; (b) a stray return that waits (draft: "good payment of 3,960 taken back in the same step") no longer hits a later payment.
2. **The whole time stamp is kept** (`paid_ns`, 8 bytes in 24..32, free in the draft), not its second: two payments of one amount within a second under one number would have been "a copy" and lost.
3. **One place more per account** (`payment(a, P)`) takes every number from `P` on and only counts and sums. Rulings page: beyond the last place = counted and summed on the account; the draft: dead letter. 65,535 is no exception any more.
4. 60 days are a constant (house rule), not a run parameter: the 24 slots are proved for 60. The places stay a run parameter.
5. `credited_day` is the first day that the crediting step closes or will close (`p / DAY_NS`), an epoch day. With that definition "in time" is `credited_day <= due_day`, also with missing TICKs, and the draft's mark `AFTER_TEST` is not needed.

## Sources, read as text on 30 Dec (eCFR, issue of 22 Dec 2026; section text and Supplement I)

- **1026.54(b)(2)**: paragraph (a) does not apply to "Adjustments to finance charges as a result of the return of a payment". Carries: interest for closed cycles after a return, and on the part "repaid" by the returned payment.
- **1026.5(b)(2)(ii)(B)(1)(ii)**: no finance charge from the loss of grace "if a payment that satisfies the terms of the grace period is received by the creditor within 21 days". With comment 10(a)-2.i ("Payment by check is received when the creditor gets it, not when the funds are collected") this is the kinder reading of question 15: a cheque received in time keeps the grace even if it bounces.
- **Comment 14(c)-5.ii.B**: names "a payment by check that was later returned unpaid" as a case of a finance charge that relates to an earlier cycle and may be shown as a finance charge adjustment on the periodic statement. Carries: the added interest is a line of its own on the statement of the cycle in which it is charged. (Not in the draft.)
- **Comment 52(b)(2)(ii)-1.vii**: 100 due 25 Feb, cheque 25 Feb, statement 3 March, returned 4 March: late fee may be charged for the February minimum, one fee only, and none for March if March is paid. Carries: fee in the next cycle, one per event. 52(b)(2)(i)-2.i and .ii: cap = the minimum due immediately before the day of the *return*. 52(b)(1)(ii)-1.i.A and .B: cycle in which the fee counts.
- **1026.10(a), (b)(4)(i), (c)**: credit as of the date of receipt; a non-conforming payment that is accepted within five days; adjustment next cycle. The refused payment is a departure (synthetic stream: nobody re-sends it).
- **1026.11(a)(1)-(3)**, comment 11(a)-2: refund within seven business days of a written request; amount after later debits. The hold is a departure.
- **12 CFR 229.31(b)(1)**: returned cheque by 2 p.m. of the second business day. **1005.6(b)(3)**: 60 days are from the *statement*, for unauthorised transfers. Neither gives 60 days from the credit: house rule.

## Runs

- Years experiment: `pay_years.py`, TICKs only around records and closes; 240 plays byte for byte equal to daily TICKs (table from slot 1 on).
