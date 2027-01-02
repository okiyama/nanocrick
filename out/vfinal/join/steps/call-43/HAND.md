# Call 43: the hand sheets

Written from the requirement lines alone, before a model had played any of these cases and before a model was changed. Amounts are cents. `T′`, `N′`, `r′`, `c′` are those of `PAYOUT-146`, `-151`, `-152`. "Left" is `DISP-142`. A step follows every record (a TICK at every full hour), unless the case says otherwise. At a rate of 3,650, 1,000 cent-days are 1 cent.

The lines used: a claim has `disputed` = the lesser of its amount and what is left less what open disputes hold (`DISP-052`, `-053`); a refund sets `refunded` of each open dispute to the greater of its value and `disputed` less what is left with the refund (`DISP-167`), and notes `posted_then` (`PAYOUT-142`); a verdict credits the least of what was found wrong, what is left, and `disputed − refunded` (`DISP-143`); a take-back plays the purchase again (`PAYOUT-146`, with the order **`posted_then`, then `refund_s`, then slot id**), sets `stays` (`PAYOUT-143`) and `refunded` (`PAYOUT-140`, `-147`), and puts on `refund_amount − debit − stays` (`PAYOUT-039`).

## H1 (becomes CD24): two refunds of one day numbered against their times, a claim between them

Limit 2,000,000, cycle day 15. Request 0 of 300,000; 200,000 posted on 1 January. 5 January: refund **1** of 100,000 at 02:10; claim of 100,000 at 05:10; refund **0** of 100,000 at 07:10; refund 2 of 10,000 at 09:10. 6 January: refund 2 taken back. 7 January: 100,000 more posted. 8 January: the claim won, 100,000.

| Step | Figures |
|---|---|
| refund 1, 03:00 | `posted_then` 200,000; left 100,000; balance 100,000 |
| claim, 06:00 | left 100,000; `disputed` 100,000; `refunded` 0 |
| refund 0, 08:00 | `posted_then` 200,000; left 0; `refunded` = max(0, 100,000 − 0) = 100,000; balance 0 |
| refund 2, 10:00 | `posted_then` 200,000; left 0; `refunded` 100,000; `debit` 0; balance −10,000 |
| take-back of refund 2 | played again without it. Both others have `credited_day` 5 January and `posted_then` 200,000, so `refund_s` orders them: refund 1 (02:10), then refund 0 (07:10). Refund 1: `T′` 100,000; the claim's `claim_s` (05:10) is above its `refund_s`, so `r′` stays 0. Refund 0: `T′` 200,000; `claim_s` is not above 07:10; left then max(0, 200,000 − 200,000 − 0) = 0; `r′` = 100,000. `N′` 0, so `stays` 0. Puts on 10,000: balance 0. `refunded` = `r′` = **100,000** |
| 7 January | posted 300,000; balance 100,000 |
| verdict | least of 100,000, left (300,000 − 200,000 = 100,000), `disputed − refunded` = 0: `credited` **0**; `state` 2 (the credit of `DISP-061` is `disputed`); balance **100,000** |

By slot id alone (the order before): refund 0 first, `T′` 100,000, left 100,000, `r′` 0; then refund 1, whose `refund_s` is below `claim_s`: `r′` stays 0. `refunded` 0, the verdict credits 100,000, balance 0. **100,000 against the issuer.**

## H1b (becomes CD25): the same, numbered in the order of their times

Refund 0 at 02:10, refund 1 at 07:10, refund 2 at 09:10 and taken back. Every figure as in H1: `refunded` 100,000 after the take-back, `credited` 0, balance 100,000. Both orders give the same here.

## Finding 1 (becomes CD26, a named limit): two verdicts, then a part is posted, then a take-back

Limit 2,000,000, cycle day 15. Request 0 of 300,000; 200,000 posted on 1 January. 2 January: claim 0 of 150,000, claim 1 of 50,000 (reason 1). 3 January: refund 0 of 100,000. 5 January 10:10: refund 1 of 200,000; 12:10 and 12:20: both claims won in full. 6 January 09:10: 100,000 more posted; 10:10: refund 1 taken back.

| Step | Figures |
|---|---|
| claims | `disputed` 150,000 and 50,000 |
| refund 0 | `posted_then` 200,000; left 100,000; `refunded` 50,000 and 0; balance 100,000 |
| refund 1 | `posted_then` 200,000; left 0; `refunded` 150,000 and 50,000; balance −100,000 |
| verdicts | each credits the least of … and `disputed − refunded` = 0: `credited` 0 and 0; `credited_on` 5 January |
| 6 January 09:10 | posted 300,000; balance 0 |
| take-back of refund 1, as the text says | Refund 0 on 3 January: `T′` 100,000; `r′(0)` = 150,000 − (200,000 − 100,000) = 50,000; `r′(1)` = max(0, 50,000 − 100,000) = 0. Dispute 0 on 5 January: `p` is the least of `posted` (300,000) and the `posted_then` of refunds with a `credited_day` after the 5th (none): 300,000. `c′(0)` = least of 150,000, 150,000 − 50,000, 300,000 − 100,000 − 0 = **100,000**; `N′` 100,000. Dispute 1: `c′(1)` = least of 50,000, 50,000 − 0, 300,000 − 100,000 − 100,000 = **50,000**; `N′` 150,000. `stays` = 150,000 − 0 + 0 − 0 = **150,000**. Puts on 200,000 − 150,000 = 50,000: balance **50,000**. `refunded`: dispute 0 50,000 + 100,000 − 0 = 150,000; dispute 1 0 + 50,000 − 0 = **50,000** |
| right, as on the account without refund 1 | on 5 January 200,000 were posted and 100,000 left: dispute 0 credits 100,000, dispute 1 nothing. `stays` 100,000, `refunded` of dispute 1 0, balance 300,000 − 100,000 − 100,000 = **100,000** |

**50,000 against the issuer.** The same with one step a day: nothing in the figures depends on the hour.

## Finding 3 (becomes CD27, a named limit): a late step credits refunds and lets a dispute lapse

`DAYS = 100`, limit 2,000,000, cycle day 15. Request 0 of 300,000; 200,000 posted on 1 January. Claim 0 of 50,000 on 3 January: `resolve_on` 15 March (`DISP-055`: the cycle day on or after the claim is 15 January, the second calendar month after it March; `r + 90` is later). Claim 1 of 150,000 on 1 February (reason 1). No TICK after 15 March 12:30 and before 18 March 11:30. Refund 0 of 100,000 at 15 March 14:10, refund 1 of 50,000 at 15:10. The step of 18 March 12:00 takes both. Refund 0 is taken back at 18 March 13:10. 19 March: 100,000 more posted. 20 March: claim 1 won, 150,000.

| Step | Figures |
|---|---|
| the step of 18 March 12:00: refund 0 | `credited_day` 18 March (`REFUND-036`); `posted_then` 200,000; left 100,000; `refunded` 0 and max(0, 150,000 − 100,000) = 50,000; balance 100,000 |
| refund 1 | `credited_day` 18 March; left 50,000; `refunded` 0 and 100,000; balance 50,000 |
| the same step closes 15 March: dispute 0 lapses | `state` 5, `credited` = least of 50,000, left 50,000, 50,000 − 0 = 50,000; `credited_on` **15 March** (`DISP-066`); balance 0 |
| take-back of refund 0, as the text says | the order of days puts the lapse (15 March) before refund 1 (18 March). Dispute 0: `p` = least of 200,000 and the `posted_then` of both refunds = 200,000; `c′(0)` = 50,000; `N′` 50,000. Refund 1: `N′` lowered by min(50,000, max(0, 0 + 50,000 + 50,000 − 200,000)) = 0; `T′` 50,000; dispute 0 has ended before that day; `r′(1)` = 150,000 − (200,000 − 50,000 − 50,000) = **50,000**. `stays` = 50,000 − 50,000 = 0. Puts on 100,000: balance 100,000. `refunded` of dispute 1 **50,000** |
| 19 March | posted 300,000; balance 200,000 |
| verdict of dispute 1 | least of 150,000, left (300,000 − 50,000 − 50,000 = 200,000), 150,000 − 50,000: `credited` **100,000**; `state` 2; balance **100,000** |
| right, as on the account without refund 0 | the step credits refund 1 first: left 150,000, `refunded` of dispute 1 0; then the lapse credits 50,000. The verdict credits 150,000: balance **50,000** |

**50,000 against the cardholder.**

## Finding 8 (becomes CD28, a named limit): a claim that was cut while a refund stood

Limit 2,000,000, cycle day 15. 100,000 bought on 1 January. 5 January 10:10: refund 0 of 60,000; 12:10: claim 0 of 100,000. 6 January: refund 0 taken back. 7 January: the claim won, 100,000. 8 January: claim 1 of 100,000 about the same purchase.

| Step | Figures |
|---|---|
| refund 0 | `posted_then` 100,000; balance 40,000 |
| claim 0 | left 40,000: `disputed` **40,000**, `refunded` 0 |
| take-back | nothing to play; `stays` 0; puts on 60,000: balance 100,000; `refunded` 0; `disputed` stays 40,000 (no line raises it) |
| verdict | found wrong is the lesser of 100,000 and `disputed`: 40,000; left 100,000: `credited` **40,000**, `state` 2; balance **60,000** |
| claim 1 | same reason, same money, dispute 0 not in state 6: a duplicate, `state` 9 (`DISP-049`) |
| right, without the refund | `disputed` 100,000, `credited` 100,000, balance **0** |

**60,000 against the cardholder.**

## Plant 2 of the reader (becomes CD29): the greatest of what the refunds returned counts, not the last

Limit 2,000,000, cycle day 15. Request 0 of 300,000; 100,000 posted on 1 January. 2 January: claim of 100,000. 3 January: refund 0 of 100,000. 4 January: 200,000 more posted. 5 January: refund 1 of 10,000. 6 January: refund 2 of 10,000, taken back on the 7th. 8 January: the claim won, 100,000.

| Step | Figures |
|---|---|
| refund 0 | `posted_then` 100,000; left 0; `refunded` 100,000; balance 0 |
| 4 January | posted 300,000; balance 200,000 |
| refund 1 | `posted_then` 300,000; left 190,000; `refunded` = max(100,000, 100,000 − 190,000) = 100,000; balance 190,000 |
| refund 2 | `posted_then` 300,000; left 180,000; `refunded` 100,000; balance 180,000 |
| take-back of refund 2 | refund 0: `T′` 100,000, left 0, `r′` 100,000. Refund 1: `T′` 110,000, left 190,000, `r′` = the greater of 100,000 and 100,000 − 190,000 = **100,000**. `stays` 0; puts on 10,000: balance 190,000; `refunded` **100,000** |
| verdict | `disputed − refunded` = 0: `credited` **0**; balance **190,000** |

A program that lets the last refund alone say what is returned has `r′` 0 after refund 1, `refunded` 0, and the verdict credits 100,000: balance 90,000. **100,000.**

## Plant 10 of the reader (becomes CD30): the room is judged by what the take-back puts on

Limit 100,000, cycle day 15. 60,000 bought on 1 January. 5 January: claim of 30,000. 10 January 10:10: refund 0 of 60,000; 14:10: 70,000 bought elsewhere. 11 January 10:10: the claim won, 30,000; 11:10: refund 0 taken back.

| Step | Figures |
|---|---|
| refund 0 | `posted_then` 60,000; left 0; `refunded` 30,000; balance 0 |
| second purchase | balance 70,000; room 30,000 |
| verdict | `disputed − refunded` = 0: `credited` 0; `credited_on` 11 January |
| take-back | no other refund. Dispute 0 on 11 January: `p` = 60,000 (refund 0 has a `credited_day` before that day); `c′` = least of 30,000, 30,000 − 0, 60,000 − 0 − 0 = 30,000; `N′` 30,000. `stays` = 30,000 − 0 = **30,000**. Puts on 60,000 − 30,000 = **30,000**. Room 100,000 − 70,000 = 30,000; 30,000 − 30,000 = 0, no reason to refuse (`PAYOUT-104`): accepted. Balance **100,000**. `refunded` = 0 + 30,000 − 0 = 30,000 |

A program that judges the room by all that the refund takes off (60,000) refuses: balance 70,000. **30,000.** With 70,001 bought the room is 29,999 and the text refuses too.

## Finding 4 (becomes PB21): a claim that found interest running keeps that when a later payment comes back

`R = 15`, limit 200,000, cycle day 1, rate 3,650. 30,000 bought on 1 January (statement 0: 30,000, due 24 January). 40,000 paid on 26 January, late. 60,000 bought on 28 January. Claim of the 30,000 on 6 February. 100,000 paid on 25 February, a day after the due day of statement 1. 15,000 found wrong on 26 February. The 100,000 come back on 27 February.

| What | Figures |
|---|---|
| cycle 1, 2 January to 1 February | the test of 24 January fails: 30,000 × 23 (2 to 24 January) + 30,000 (the 25th) + 0 (26th and 27th, −10,000 owed) + 50,000 × 5 (28 January to 1 February) = 970,000 cent-days, **970** cents. Statement 1: 50,970, due 24 February |
| the claim of 6 February | cycle 2 began charged: `grace` is not 0, so `SET_ASIDE` is clear (`DISP-056`): `marks` 0. `disputed` 30,000 |
| 25 February | 50,970 − 100,000 = −49,030 |
| the verdict of 26 February | 15,000 found wrong: `state` 3, `credited` 15,000. Statement 0 asks for 15,000 without it, and the 40,000 of 26 January, though late, cover that (`DISP-144`): grace comes back, and the whole interest of January goes back, `interest_credited` **970**. Balance −49,030 − 15,000 − 970 = **−65,000** |
| the return of 27 February, with the condition | balance **35,000**. The claim was opened on 6 February, before the payment was credited (25 February): it is not judged again, `marks` stays **0**. Statement 1 asks for 35,000 (90,000 bought, 40,000 paid, 15,000 credited, no interest), nothing paid by 24 February: the test fails. The closed days 2 to 26 February: 35,000 × 23 + 35,000 × 2 = **875,000** |
| the close of 1 March | 35,000 × 29 = **1,015,000** cent-days, 1,015 cents; balance **36,015** |
| the close of 1 April | cycle 3 began charged: 36,015 × 31 = 1,116,465 cent-days, 1,116 cents; balance **37,131** |
| the account without the payment | the same: 875,000 on 27 February, 36,015 on 2 March, 37,131 on 2 April |
| without the condition (as built before) | cycle 2 no longer began charged after the credit, and the test of 24 February had not failed with the payment (`PAY-197`: the 100,000 of the 25th cover the lowered 35,000) and fails without it: the claim is judged again and set aside, `marks` 1. The 15,000 that stay owed of the claim are kept out from 25 February on, to the due day of statement 2 (24 March, `DISP-140`): 35,000 × 23 + 20,000 × 2 = 845,000 on 27 February; 35,000 × 23 + 20,000 × 6 = 925,000, balance 35,925 on 2 March; (35,925 − 15,000) × 23 + 35,925 × 8 = 768,675, 768 cents, balance 36,693 on 2 April. **438 cents against the issuer** |

## Finding 10: the interest beside a fee that is charged again on a cut statement

`payments-design.md` §19, item 6, first row: the fee charged again makes the test of 24 February fail, so the cycle from 2 March begins charged, and everything bought in it bears interest from its day. 500,000 bought on 2 March: 500,000 × 31 days (2 March to 1 April) = 15,500,000 cent-days, **15,500 cents**, where the other reading has 0. Beside the 70 cents of the fee's own case.

Added before any play: in PB21 `grace` after the return is 2 (the cycle did not begin charged once January's grace came back; its test failed: bit `NOT_IN_FULL` alone), and the `state` of each dispute won in full is 2 also where it credits 0 (`DISP-061`).

## A case of my own about the condition of `PAY-201`: two payments come back in two steps (written before it was played)

`R = 15`, limit 200,000, cycle day 1, rate 3,650, no late fee. 30,000 bought on 1 January (statement 0, due 24 January), 20,000 on 10 January. Payment 0 of 30,000 on 20 January, in time and in full. The 30,000 are claimed on 26 January. Payment 1 of 15,000 on 27 January. 15,000 of the claim are found wrong on the 28th. Payment 0 comes back on the 29th, payment 1 on the 30th.

| What | Figures |
|---|---|
| the claim of 26 January | the test of the 24th was met, nothing runs: `grace` 0, `SET_ASIDE` set, `marks` 1 |
| the verdict | `credited` 15,000; statement 0 asks for 15,000 now |
| the return of payment 0 | nothing stands for statement 0 by its due day, but it asks for less than it did and the payments up to the next cut, the late 15,000 among them, cover that (`PAY-197`): the test fails neither before nor after. No claim is judged again; `marks` 1. Balance 50,000 − 15,000 − 15,000 = 20,000 |
| the return of payment 1 | now the test of the 24th fails: it has another end. The claim is of the 26th and the earliest payment of this step of the 27th, so by the condition it is **not** judged again: `marks` stays **1**, and the 15,000 that stay owed of the claim are kept out of the days. Balance 35,000 |
| the account to which neither payment came | the test of the 24th fails, the claim of the 26th finds interest running: `marks` **0**. Cycle 1: 15,000 × 23 + 20,000 × 15 (10 to 24 January) + 35,000 × 8 (25 January to 1 February) = 925,000, 925 cents; 35,925 on 2 February. Cycle 2 begins charged: 35,925 × 29 = 1,041,825, 1,041 cents: **36,966** on 2 March. 36,966 × 31 = 1,145,946: **38,111** on 2 April |
| with the two returns, as the text has it | 15,000 less on the days from the claim on. If that is 26 January to 24 February (the due day of the statement of the cycle in which the dispute ended, `DISP-140`): cycle 1 925,000 − 15,000 × 7 = 820,000, 35,820 on 2 February; cycle 2 (35,820 − 15,000) × 23 + 35,820 × 6 = 693,780, 693 cents: 36,513 on 2 March; 36,513 × 31 = 1,131,903: **37,644** on 2 April. **467 cents against the issuer**; I am not sure of the days on which the 15,000 are out, so the cents are a forecast, the `marks` are not |
| both payments back in one step | the earliest payment is of the 20th, before the claim: judged again, the test failed and the due day lies before the claim: `marks` 0, and every figure that of the account without them |
| without the condition (the rule before) | the second return turns the test and judges the claim again: `marks` 0, as without the payments |

If played so, the condition of item 43 mends PB21 and is wrong here: it asks which payments *this step* takes back, and what the claim found depended on a payment that an earlier step took back.

## The wrong run of the fresh draw that no copy names (seed 4331031 of `dense43.py late`), by hand before `cap43.py` was played

Cut down by the script: 200,000 posted; claim 1 of 100,000 and claim 0 of 200,000, cut to 100,000 (`DISP-053`); a refund of 50,000; claim 0 won; a refund of 10,000; 200,000 more posted; claim 1 won; the refund of 10,000 taken back. A step after each record.

Live, by the lines:

| What comes | `posted` | refunds | credited | left | claim 0 | claim 1 |
|---|---|---|---|---|---|---|
| refund of 50,000 | 200,000 | 50,000 | 0 | 150,000 | `refunded` max(0, 100,000 − 150,000) = 0 | 0 |
| claim 0 won | | | 100,000 | 50,000 | credited 100,000 | |
| refund of 10,000 | 200,000 | 60,000 | 100,000 | 40,000 | | `refunded` 100,000 − 40,000 = **60,000** |
| 200,000 more | 400,000 | | | 240,000 | | |
| claim 1 won | | | 140,000 | | | credited least of 100,000, 100,000 − 60,000, 240,000 = **40,000** |

Owed before the take-back: 400,000 − 60,000 − 140,000 = 200,000.

The play again without the refund of 10,000 (`PAYOUT-146`): the refund of 50,000: `T′` 50,000, left 150,000, `r′` 0 and 0. Claim 0: `p` is 400,000 (the judged refund has the same `credited_day` as the verdict, not a later one), `c′` 100,000, `N′` 100,000. Claim 1: `c′` = least of 100,000, 100,000 − 0, 400,000 − 50,000 − 100,000 = 100,000, `N′` 200,000. `PAYOUT-143`: 200,000 − 140,000 credited = 60,000, **but no more than what the refund takes off: `stays` 10,000**. `PAYOUT-147`: `refunded` of claim 1 = 0 + 100,000 − 40,000 = 60,000. The take-back puts on 10,000 − 10,000 = 0.

Forecast: **200,000 owed** with the refund taken back; 200,000 with the refund standing; **150,000** where it never came (claim 1 then has `refunded` 0 and is credited 100,000 after the later part). 50,000 against the cardholder, and the play again has the right figure (60,000 for the disputes) before the bound cuts it to 10,000. With a refund of 1 cent in place of the 10,000: `refunded` 50,001, credited 49,999, `stays` 1, 200,000 owed against 150,000.

Without the later part: claim 1 is credited 40,000 live; the play again has `c′` = 200,000 − 50,000 − 100,000 = 50,000, 10,000 stay, 0 owed, as where the refund never came (50,000 credited, 0 owed). So the later part is needed.

What it is: the refund of 50,000 raised no `refunded`, since each claim alone fits into the 150,000 that it left; once claim 0 has taken 100,000 of them, 50,000 are left for the 100,000 of claim 1. Where nothing fixes that, a part that is posted later fills it up, and claim 1 is credited in full. Any refund that comes in between, of any size, fixes `refunded` at what is missing then. Its take-back gives back at most its own amount.

## The 171 cents of seed 703099, by hand from `trace.py full 703099 15`

Rate 2,400, cycle day 1. Statement 1 (cut 1 February, due 24 February) asks 65,647: 30,000 + 15,000 + 60,000 bought, 40,000 paid late on 26 January, 647 of interest.

Cycle 2 on the account without the payment of 26 February, day by day, while it begins charged:

| Days | Owed | Days | Cent-days |
|---|---|---|---|
| 2 to 6 February | 65,647 | 5 | 328,235 |
| 7 to 14 (15,000 more posted on the 7th) | 80,647 | 8 | 645,176 |
| 15 to 26 (a refund of 20,000, credited by the step of the 17th for the 15th) | 60,647 | 12 | 727,764 |
| | | 25 | 1,701,175 |

The credit of 26 February: 15,000 found wrong and 647 of interest back, 15,647. `DISP-092`: `1,701,175 − 15,647 × 25 = 1,310,000`, which is `50,000 × 5 + 65,000 × 8 + 45,000 × 12`.

Formed from the days (`PAY-219`), with January's grace back, so that the cycle does not begin charged, and its test of 24 February failed: what is missing on the statement, `65,647 − 15,647 − 20,000 = 30,000`, on the 23 days from 2 to 24 February; the 15,000 of 7 February on the 18 days from the 7th to the 24th; and the balance, 45,000, on the 25th and 26th: `690,000 + 270,000 + 90,000 = 1,050,000`.

`1,310,000 − 1,050,000 = 260,000 = 20,000 × 13`: the refund on the days from 2 to 14 February, before the day on which it was credited. The days from the 15th on are equal (45,000 each way).

At the cut of 1 March both accounts have 180,000 more (45,000 on four more days): 1,490,000 and 1,230,000. `1,490,000 × 2,400 / 3,650,000 = 979`, `1,230,000 × 2,400 / 3,650,000 = 808`. **171 cents**, and all of them from this one difference; the models have 45,979 and 45,808 on 1 March and the same 171 at the end.

## Seed 4380578 of the fresh runs (`trace.py days 4380578 15`), the same difference by another way

Cut down: 10,000 bought on day 5 and 6,000 on day 28, refunded on day 32 (on statement 1, which asks 10,000) and taken back on day 33; the 6,000 claimed on day 49; 40,000 paid on day 52; nobody pays statement 1 in the account without that payment, so its test of day 54 fails; 3,000 found wrong on day 57; the 40,000 come back on day 114.

Without the payment, the sum after the credit of day 57 is 250,000: 10,000 × 23 for what is missing from the cut to the due day, and 10,000 on days 55 and 56; the credit takes nothing off it. Formed from the days it is 181,000: 7,000 × 23 + 10,000 × 2. `250,000 − 181,000 = 69,000 = 3,000 × 23`. At 24% that is 45 cents on the statement of day 61 (`69,000 × 2,400 / 3,650,000`), and the account with the return owes 46 and then 47 cents less to the end (13,630 against 13,677).

Why `DISP-092` takes nothing off here I have not worked out from its terms (`W`, `E`, `G`); both joined models have it so.
