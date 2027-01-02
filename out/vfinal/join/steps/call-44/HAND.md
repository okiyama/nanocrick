# Call 44: hand sheets

Each section was written before its case was played on a model, unless it says otherwise. Amounts are cents. `R = 15`, cycle day 1, rate 3,650 (1,000 cent-days are 1 cent), no late fee, unless a section says otherwise. The year of the models begins on 1 January 2028, so February has 29 days. "Marks" is `DISPUTE.marks`; bit 0 is `SET_ASIDE`.

## PB22 and PB23: two payments come back in two steps, and in one (the wider reading of `PAY-201`)

The stream is that of `call-43/twosteps.py`. Its figures under the narrow reading were worked in `call-43/HAND.md`, and the agent of call 43 played the wider reading on a copy of model A (38,111). What is new here is the rule as built in both models, so this sheet is a forecast for model B and for the built model A, not for the figure.

Limit 200,000. 30,000 bought on 1 January (statement 0, cut on 2 January, due 24 January), 20,000 on 10 January. Payment 0 of 30,000 on 20 January. The 30,000 claimed on 26 January. Payment 1 of 15,000 on 27 January. 15,000 of the claim found wrong on 28 January. PB22: payment 0 comes back on 29 January, payment 1 on 30 January. PB23: both come back on 29 January.

| What | PB22 | PB23 |
|---|---|---|
| the claim, 26 January | the test of the 24th was met: `grace` 0, marks 1 | same |
| the verdict, 28 January | `credited` 15,000; statement 0 asks for 15,000 | same |
| 29 January | payment 0 back. In time nothing stands, but the statement asks for less than it did and the payments up to the next cut (the late 15,000) cover it (`PAY-197`): the test fails neither before nor after; marks **1**; balance 50,000 − 15,000 − 15,000 = **20,000** | both back. The test of the 24th fails now and did not before. The least `credited_day` of the payments that have come back is 20 January, not after the claim: judged again; the test failed and the due day lies before the claim: marks **0**; balance **35,000** |
| 30 January | payment 1 back. The test fails now. The payments that have come back by now are both; the least `credited_day` is 20 January; the claim of the 26th is judged again: marks **0**; balance **35,000** | nothing |
| cycle 1 (2 January to 1 February) | 15,000 × 23 (what is missing of statement 0, 2 to 24 January) + 20,000 × 15 (10 to 24 January) + 35,000 × 8 (25 January to 1 February) = 925,000 cent-days, 925 cents | same |
| 2 February | **35,925** | same |
| cycle 2, begins charged, 29 days | 35,925 × 29 = 1,041,825: 1,041 cents; 2 March **36,966** | same |
| cycle 3, 31 days | 36,966 × 31 = 1,145,946: 1,145 cents; 2 April **38,111** | same |

The account to which neither payment came: the claim of the 26th finds the failed test of the 24th, marks 0; the same three balances. With the narrow reading (the payments of this step alone) PB22 keeps marks 1 and ends at 37,644: 467 cents against the issuer.

## The search for a case in which the wider reading is wrong (written before `wrong44.py` was played)

All on the stream of PB22: 30,000 bought on 1 January, 20,000 on 10 January, limit 200,000. "Without" is the account to which no payment came that comes back. W is the wider reading (built), N the reading of call 43 (the payments of this step alone).

What the wider reading adds to the narrow one: claims that are older than every payment of this step but not older than a payment that an earlier step took back. By the words of the rule such a claim is judged again when this step turns the test. It is judged by the cycle as it is after the step (`began`, or the test failed and the due day lies before the claim). That equals what the claim found on its day unless the test of the cycle has had another end since the claim for a reason other than the returned payments: a step that came late (the kind of PB19) or a credit after the claim (the kind of PB20). And where the earlier payment was already back when the claim was made, the claim found the account without it, and nothing that came back stood on its day.

**S1, a claim between two returns, taken by a late step.** Payment 0 of 30,000 on 20 January comes back on 22 January. No step between 24 January 23:00 and 25 January 11:00. The 30,000 are claimed on 25 January 10:10; the step of 11:00 takes the claim and then closes the 24th. Payment 1 of 15,000 on 27 January. 15,000 found wrong on 28 January. Payment 1 comes back on 30 January.

| What | Figures |
|---|---|
| the claim | the step takes it before it closes the 24th: nothing runs yet, marks **1**. Then the test of the 24th fails (nothing stands) |
| the verdict, 28 January | `credited` 15,000; statement 0 asks for 15,000, and the 15,000 paid late cover it: the test no longer counts as failed (`DISP-144`) |
| payment 1 back, 30 January | the test fails again: turned. W: the least `credited_day` of the payments that have come back is 20 January, not after the claim of the 25th: judged again, failed and due day before the claim: marks **0**. N: the payment of this step is of the 27th, after the claim: marks stay **1** |
| without | the same late step takes the claim: marks **1**, and nothing changes them |
| balances with marks 0 (W) | as PB22: 35,925 on 2 February, 36,966 on 2 March, **38,111** on 2 April |
| balances with marks 1 (N, without) | 15,000 less on the days from the claim on, 25 January to 24 February: cycle 1 925,000 − 15,000 × 8 = 805,000, 805 cents, **35,805**; cycle 2 (35,805 − 15,000) × 23 + 35,805 × 6 = 693,345, 693 cents, **36,498**; cycle 3 36,498 × 31 = 1,131,438, 1,131 cents, **37,629** |

Forecast: **W 482 cents above the account without the payments, against the cardholder; N equal to it.** The kind is PB19's (a late step), reached by a claim on whose day no payment stood that later came back.

**S1b, the same with a step every hour.** The 24th is closed before the claim: marks 0 on its day. W judges it again to 0, N keeps 0, without 0. All three 38,111. Forecast: nothing wrong.

**S3, a payment older than one returned earlier.** PB22 with the returns in the other order: payment 1 (credited 27 January) back on 29 January, payment 0 (credited 20 January) back on 30 January. 29th: payment 0 still meets the test, no turn, marks 1, balance 20,000 − ... = 50,000 − 15,000 − 30,000 = 5,000. 30th: nothing stands, the test fails, turned; the least `credited_day` of this step is 20 January in both readings: marks 0; balance 35,000. W = N = without: 35,925, 36,966, **38,111**.

**S4, a return after the dispute is decided against the cardholder.** PB22 with the verdict of 28 January finding nothing wrong (kind 2). 29th: payment 0 back; no credit, so the late 15,000 do not count: the test fails, turned; marks 0 (both readings, the payment is of the 20th); balance 50,000 − 15,000 = 35,000. 30th: payment 1 back, 50,000. Without: the claim of the 26th finds the failed test, marks 0. Cycle 1: 30,000 × 23 + 20,000 × 15 + 50,000 × 8 = 1,390,000, 1,390 cents: 51,390; cycle 2 51,390 × 29 = 1,490,310: 52,880; cycle 3 52,880 × 31 = 1,639,280: **54,519**. W = N = without.

**S5, three returns.** Payment 0 of 30,000 on 20 January, the claim on 26 January, payments 1 and 2 of 10,000 and 5,000 on 27 January, 15,000 found wrong on the 28th. Payment 0 back on the 29th (the late 15,000 cover: no turn, marks 1), payment 1 back on the 30th (5,000 stand late, less than the 15,000 asked: the test fails, turned; W: least 20 January, marks **0**; N: least 27 January, marks **1**), payment 2 back on the 31st (no turn). Without: marks 0, **38,111**. Forecast: W equal to it; N 37,644, 467 cents against the issuer.
