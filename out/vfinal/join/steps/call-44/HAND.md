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

## CD31 (B-138, a named limit): a refund that cost a dispute more than its own amount, taken back

The case of `call-43/cap43.py`, worked by hand in `call-43/HAND.md` before that script ran; here in the form of the examples page, with a step every hour, and written before it was played in that form. `R = 14`, `F = 2`, `D = 2`, limit 2,000,000, cycle day 15.

Request 0 of 400,000; 200,000 posted on 1 January (`more` 1). 2 January: claim 0 of 100,000 at 10:10, claim 1 of 100,000 with reason 1 at 10:20, refund 0 of 50,000 at 16:10. 3 January: claim 0 won, 100,000, at 10:10; refund 1 of 10,000 at 16:10. 4 January: 200,000 more posted at 10:10; claim 1 won, 100,000, at 12:10; refund 1 taken back at 16:10.

| Step | Figures |
|---|---|
| claims, 2 January 11:00 | left 200,000; `disputed` 100,000 each (each by itself, `DISP-053`); balance 200,000 |
| refund 0, 17:00 | `posted_then` 200,000; left 150,000; `refunded` max(0, 100,000 − 150,000) = 0 for both; balance **150,000** |
| claim 0 won, 3 January 11:00 | least of 100,000, 100,000 − 0, left 150,000: `credited` **100,000**; balance **50,000** |
| refund 1, 17:00 | `posted_then` 200,000; left 200,000 − 60,000 − 100,000 = 40,000; claim 1: `refunded` = 100,000 − 40,000 = **60,000**; balance **40,000** |
| 200,000 more, 4 January 11:00 | posted 400,000; balance **240,000** |
| claim 1 won, 13:00 | least of 100,000, 100,000 − 60,000, left 240,000: `credited` **40,000**; balance **200,000** |
| refund 1 taken back, 17:00 | the play again without it: refund 0 leaves 150,000, `r′` 0 and 0; claim 0 `c′` 100,000; claim 1 `c′` = least of 100,000, 100,000 − 0, 400,000 − 50,000 − 100,000 = 100,000; `N′` 200,000. Less the 140,000 credited: 60,000 are missing. At most what the refund takes off: `stays` **10,000**. `refunded` of claim 1 = 0 + 100,000 − 40,000 = **60,000**. Puts on 10,000 − 10,000 = 0: balance **200,000** |
| the account to which refund 1 never came | claim 1 has `refunded` 0 when it is won and is credited 100,000: **150,000** owed |

**50,000 against the cardholder.** With a refund of 1 cent in place of the 10,000: `refunded` 50,001, `credited` 49,999, `stays` 1, 200,000 owed against 150,000. With every amount doubled the loss is 100,000. With refund 0 of 80,000 in place of 50,000: after claim 0 is won 20,000 are left, so refund 1 of 10,000 leaves 10,000 and fixes `refunded` at 90,000; claim 1 credits 10,000; the play again gives it 100,000, 90,000 are missing, 10,000 stay: owed 400,000 − 90,000 − 110,000 = 200,000 against 400,000 − 80,000 − 200,000 = 120,000: **80,000**. The loss is what refund 0 and the credit of claim 0 had left missing of claim 1 (first refund 50,000: 50,000; 80,000: 80,000), up to the whole claim.

**The cure tried (not in the text): what stays is bounded by what the refund cost the disputes, not by what it takes off.** In this case: `stays` = 60,000, all that is missing. The take-back puts on 10,000 − 60,000 = −50,000: balance **150,000**, as where the refund never came. A take-back then lowers what is owed.

**S6, PB21 with a payment that was back before the claim** (written after the fresh runs showed the kind, seed 4410689, and before this case was played). PB21 as it stands on the page, and in addition payment 2 of 1,000 on 5 January, which comes back on 7 January. Without the 1,000 nothing of PB21 changes: they come and go before the first due day. On 27 February the 100,000 come back and the test of 24 February turns. W: the least `credited_day` of the payments that have come back is 5 January, not after the claim of 6 February: the claim is judged again, finds its cycle free at the start (January's interest went back with the credit), marks **1**. That is the program that PB21's text describes as wrong: **36,693** on 2 April. N and the account without the two payments: marks 0, 36,015 on 2 March, **37,131** on 2 April. Forecast: **W 438 cents below the account without the payments, against the issuer**; the figure of 2 March for W is not worked here.

## What the cure of B-138 costs: C1, CD26 with a second refund of one cent (written before it was played)

The cure as first tried (`FREE`: what stays has no upper bound, it is all that the play again finds missing) ends CD31 at 150,000. The play again can also find too much missing: CD26 is such a case (a part posted after two verdicts). There the refund that goes is of 200,000 and the bound does not bind. With a refund of one cent in its place the bound is what keeps the account right.

CD26's records, refund 1 of 1 cent instead of 200,000: 200,000 posted; claim 0 of 150,000 and claim 1 of 50,000 (reason 1) on 2 January; refund 0 of 100,000 on the 3rd; refund 1 of 1 cent on the 5th at 10:10; both claims won in full at 12:10 and 12:20; 100,000 more posted on the 6th at 09:10; refund 1 taken back at 10:10.

| Step | Figures |
|---|---|
| refund 0 | left 100,000; `refunded` 50,000 and 0; balance 100,000 |
| refund 1 | left 99,999; `refunded` 50,001 and 0; balance 99,999 |
| verdicts | claim 0: least of 150,000, 150,000 − 50,001, left 99,999: `credited` 99,999; claim 1: left 0: `credited` 0; balance 0 |
| 6 January 09:10 | posted 300,000; balance 100,000 |
| take-back, play again | refund 0: `r′` 50,000 and 0. Claim 0: `p` 300,000: `c′` = least of 150,000, 100,000, 200,000 = 100,000. Claim 1: `c′` = least of 50,000, 50,000, 300,000 − 100,000 − 100,000 = **50,000**, where 0 is right (on the 5th nothing was left). `N′` 150,000, less 99,999 credited: 50,001 missing |
| as built | at most what the refund takes off: `stays` **1**; puts on 0; balance **100,000** |
| right, the account without refund 1 | claim 0 credits 100,000, claim 1 nothing; 100,000 more: **100,000** |
| the cure without a bound (`FREE`) | `stays` 50,001; puts on 1 − 50,001; balance **50,000**: **50,000 against the issuer** for a refund of one cent |
| the cure bounded by what the refund cost the disputes (`COST`) | the refund raised `refunded` of claim 0 from 50,000 (`r′`) to 50,001 and of claim 1 not at all: cost 1. `stays` at most the greater of 1 and 1: **1**; balance **100,000** |

`COST` on CD31: the refund of 10,000 raised `refunded` of claim 1 from 0 (`r′`) to 60,000: cost 60,000; `stays` = least of 60,000 missing and the greater of 10,000 and 60,000 = **60,000**; balance **150,000**, as where the refund never came. Forecast: `COST` is right in CD31 and in C1; `FREE` is right in CD31 and 50,000 wrong in C1; the built rule is right in C1 and 50,000 wrong in CD31.

## After the plays of the sections above (notes, not forecasts)

- PB22 to PB25 and CD31 were added to the examples page with the figures above and came out on both models at the first play of `joined_rows.py` (119 examples, 2,086 values, 0 differ). Two values of PB22 and PB23 are in the tables that the sheet above does not name: `interest_sum` 820,000 after the second return of PB22 (the sum of cycle 1 up to 29 January: 925,000 − 35,000 × 3) and 785,000 after the step of PB23 (up to 28 January). PB25's 35,925 on 2 March was read from the play; it is 35,000 × 29 − 15,000 × 6 (25 February to 1 March, the days after the due day on which the claim's 15,000 stay out) = 925,000 cent-days.
- `cure44.py cost`: every figure of the section on C1 came out as forecast, on copies of both models.

## PB26 (the plant N5): a claim of the day on which the payment was credited is judged again (written before it was played)

`D = 2`, `DAYS = 100`. 30,000 bought on 1 January, 20,000 on 10 January, nothing paid by the 24th: the test fails. 26 January: the 30,000 claimed at 10:10 (interest runs: marks 0); 15,000 of them found wrong at 12:10. 27 January: 15,000 paid at 10:10; they cover what the credit left of the statement, so the test no longer counts as failed; at 12:10 the 20,000 of the second purchase are claimed: nothing runs, marks 1. 30 January: the payment comes back. 31 January: the second claim is decided against the cardholder.

| Step | Figures |
|---|---|
| 26 January 13:00 | claim 0: `state` 3, `credited` 15,000, marks 0; balance 35,000; `grace` 2 |
| 27 January 13:00 | claim 1: marks 1; balance 20,000; `grace` 0 |
| 30 January 11:00 | the test fails again: turned. The least `credited_day` of the payments that have come back is 27 January. Claim 0 is of the 26th, older: keeps 0. Claim 1 is of the 27th, not before it: judged again; failed, and the due day lies before it: marks **0**. Balance 35,000; `grace` 2 |
| the account without the payment | claim 1 finds the failed test on the 27th: marks 0 |
| balances | nothing is set aside: as PB22, 925,000 cent-days in cycle 1: **35,925**, **36,966**, **38,111** |

A program that lets a claim of the payment's own day keep what it found (`<` for `<=`) keeps marks 1 for claim 1 and 20,000 out of the days.

## PB27 (the plant N8): an open claim from before the payment keeps what it found (written before it was played)

PB21 with `D = 2` and a second claim: on 6 February at 10:20, 20,000 of the purchase of 28 January (request 1, statement 1) are claimed. Interest is running (the cycle began charged): marks 0. It stays open. Every other record and figure is PB21's: the 20,000 are not set aside, so no sum changes. At the return of 27 February the claim is older than the payment (25 February): not judged again, marks 0. 6 February: balance 50,970. 26 February: −65,000. 27 February: 35,000, `interest_sum` 875,000, `grace` 2. 2 March **36,015**, 2 April **37,131**. A program that judges an open claim again whenever it was opened finds the cycle free at the start and sets the 20,000 aside.

**PB26 came out as forecast at its first play. PB27 did not, by a slip of mine in the forecast, and was changed after the models were seen.** With 20,000 in dispute both models leave `grace` at 0 after the return of 27 February and charge nothing: 35,000 on 2 March where I had 36,015. Read again by hand: the statement of 2 February shows 50,970. It asks without the 970 of January that went back, without the 15,000 found wrong, without the 15,000 of the first claim that are owed again but not asked for before the next statement (`DISP-140`), and without what is in dispute. With 20,000 in dispute that is 50,970 − 970 − 15,000 − 15,000 − 20,000 = 0: nothing is asked for, so the test of 24 February cannot fail, and the models are right. PB21 itself asks for 20,000. **Second forecast, written before its play:** with 10,000 in dispute the statement asks for 10,000, nothing stands in time after the return, the test fails, and every figure is PB21's (875,000 cent-days on 27 February, `grace` 2, 36,015, 37,131), `disputed` 10,000. Because the figure was changed after a model had spoken, PB27 is weaker evidence than the other examples.

**PB27 was taken off the page again.** Its second forecast came out (121 examples, 0 differ), but the plant it was written for (N8, an open claim is judged again whenever it was opened) is not noticed by it: `n8.py` plays the records on a copy of model A with the plant, and the open claim keeps `marks` 0 there too. My sentence that such a program would set the 10,000 aside was a guess and is not borne out; I did not find out why the claim is judged to have found interest running. N8 stays without an example.
