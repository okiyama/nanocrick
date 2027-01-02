# Call 45: hand sheets

Each section was written before its case was played on a model, unless it says otherwise. What the play then gave is at the end of each section under "Played". Amounts are cents. `R = 15`, cycle day 1, rate 3,650 (1,000 cent-days are 1 cent), no late fee, limit 200,000, a TICK every hour, unless a section says otherwise. The year of the models begins on 1 January 2028, so February has 29 days. "Marks" is bit 0 (`SET_ASIDE`) of `DISPUTE.marks`.

**The readings of the condition of `PAY-201`** (which claims a return judges again, once the step has given a cycle another beginning or its test another end):

| Name | A claim is judged again when |
|---|---|
| W | its `opened_on` is not before the least `credited_day` of all payments of the account that have come back (built by call 44) |
| R1 | a payment that has come back has `credited_day <= opened_on < returned_day` (the candidate of call 44's report) |
| R2 | … `credited_day <= opened_on <= returned_day` |
| R3 | R1, and for a payment that this step takes back `credited_day <= opened_on` is enough (a claim that exists when the step takes the payment back was taken by an earlier step, so the payment was not gone when the claim came) |
| X | no rule: a copy of model A that is told which payments stood (state 1) at the moment each claim was taken. It is what a condition would give that knew the order of the steps |

**What the days are.** A step with first open day `f` credits and takes back with `credited_day = f` and `returned_day = f` (`payments-design.md` §6.2, §6.3). A claim gets as `opened_on` the day of its own time stamp, held between `f` and the day of the step. Within one step the payments come back and are credited before the claims are taken (§6.1). So a payment stood when a claim was taken exactly when the step that credited it is the claim's step or an earlier one, and the step that took it back is a later one than the claim's. Where every step is at a midnight, a later step has a later `f` than every day the claim's step could give the claim, and "stood" is `credited_day <= opened_on < returned_day`: R1 is then exact. With several steps in a day the days do not say which step came first.

The purchases of most cases are those of PB22: 30,000 on 1 January (statement 0, cut 2 January, due 24 January) and 20,000 on 10 January. Figures used again and again, all from PB22's sheet (`call-44/HAND.md`):

- nothing paid, nothing set aside, 15,000 of the first purchase credited: cycle 1 has `15,000 × 23 + 20,000 × 15 + 35,000 × 8 = 925,000` cent-days; **35,925** on 2 February, `35,925 × 29 = 1,041,825`: **36,966** on 2 March, `36,966 × 31 = 1,145,946`: **38,111** on 2 April;
- the same with the 15,000 that stay owed of the claim kept out from 25 January to 24 February: **35,805**, **36,498**, **37,629** (PB24's sheet);
- nothing paid, nothing credited, nothing set aside: `30,000 × 23 + 20,000 × 15 + 50,000 × 8 = 1,390,000`: **51,390**; `51,390 × 29 = 1,490,310`: **52,880**; `52,880 × 31 = 1,639,280`: **54,519** (S4 of call 44).

## H1. A payment that comes back on the claim's own day, by a later step

30,000 paid on 20 January, in time. The 30,000 of statement 0 claimed on 26 January 10:10 (step of 11:00: the test was met, nothing runs, marks 1). The payment comes back on 26 January 12:10 (step of 13:00; `f` is 26 January, so `returned_day` is the claim's `opened_on`). The claim is decided against the cardholder on 28 January.

| What | Figures |
|---|---|
| the step of 13:00 | nothing stands in time: the test of the 24th fails now and had not. The payment stood when the claim was taken. **R1:** `26 < 26` is false, the claim is not judged, marks stay 1. **R2, R3, X:** judged; the test failed and the due day lies before the claim: marks 0 |
| after it | balance 50,000; `interest_sum` `30,000 × 23 + 20,000 × 15 + 50,000` (25 January) `= 1,040,000`; `grace` 2, under every reading |
| without the payment | the claim finds the failed test: marks 0; 51,390, 52,880, 54,519 |
| R2, R3, X | the same |
| R1 | the 30,000 stay out from 26 January to 24 February, the due day of the statement of the cycle in which the claim was denied: cycle 1 `690,000 + 300,000 + 50,000 + 20,000 × 7 = 1,180,000`: **51,180**; cycle 2 `21,180 × 23 + 51,180 × 6 = 794,220`: **51,974**; cycle 3 `51,974 × 31 = 1,611,194`: **53,585** |

Forecast: **R1 ends 934 cents below the account without the payment, against the issuer; R2, R3 and X equal it.** W judges the claim too (20 January is not after 26 January) and equals it.

## H2. A payment that came back on the claim's own day, by an earlier step, and a credit after the claim

PB25 with the 1,000 of 5 January coming back on 6 February 08:10 (step of 09:00, `returned_day` 6 February) and the claim of 6 February 10:10 taken by the step of 11:00. Everything else is PB21: 40,000 paid on 26 January, 60,000 bought on the 28th, 100,000 paid on 25 February, 15,000 of the claim found wrong on the 26th, the 100,000 back on the 27th.

The 1,000 stood on the due day of 24 January, so January was charged on 29,000: `29,000 × 23 + 29,000 + 49,000 × 5 = 941,000`, 941 cents, and the return of 6 February adds the 29 cents that January costs without them (970). Balance after it: `30,000 − 1,000 + 941 − 40,000 + 60,000 + 1,000 + 29 = 50,970`, PB21's figure of 6 February. The claim then finds interest running: marks 0, and no payment that comes back stood when it was taken.

| Reading | At the return of 27 February | 2 March | 2 April |
|---|---|---|---|
| R1, R3 | the 1,000: `6 Feb < 6 Feb` false; the 100,000 were credited after the claim: not judged, marks 0 | 36,015 | **37,131** |
| X | neither stood: marks 0 | 36,015 | 37,131 |
| R2, W | the 1,000 count (`5 Jan <= 6 Feb <= 6 Feb`): judged, the cycle is free at the start since the credit: marks 1 | 35,925 | **36,693** |
| without both payments | PB21 without its payment 1 | 36,015 | 37,131 |

Forecast: **R2 and W end 438 cents below, against the issuer; R1, R3 and X are equal.** H2c is the same with the return stamped 6 February 10:05, so that one step (11:00) takes the return and the claim; the return comes first in the step, and the forecast is the same.

## H3. A payment credited on the claim's own day, by a later step; the claim was taken by a late step

PB24 (no TICK after 24 January 23:00 and before 25 January 11:00; 30,000 paid on the 20th and back on the 22nd; the claim of 25 January 10:10 taken by the step of 11:00, which then closes the 24th: marks 1), but the 15,000 are paid on 25 January 12:10 and credited by the step of 13:00, whose first open day is the 25th: `credited_day` is the claim's `opened_on`. 15,000 found wrong on the 28th; the 15,000 come back on the 30th.

The payment did not stand when the claim was taken. At its return the test of the 24th fails again (turned). Every reading by days has `25 Jan <= 25 Jan < 30 Jan`: the claim is judged, and since the test failed and the due day lies before the claim, marks become 0. X does not judge it.

| | 2 February | 2 March | 2 April |
|---|---|---|---|
| W, R1, R2, R3 | 35,925 | 36,966 | **38,111** |
| X, and without the payments | 35,805 | 36,498 | **37,629** |

Forecast: **every reading by days ends 482 cents above the account without the payments, against the cardholder.** The days are those of PB26 (a payment of 27 January 10:10 and a claim of 27 January 12:10, taken by two steps in that order), where the payment did stand and the claim must be judged: `credited_day = opened_on < returned_day` in both. No condition on these three days is right in both.

## H4. A payment and a claim taken by one step, the payment stamped after the claim

PB26 with the 15,000 stamped 27 January 12:20, ten minutes after the second claim (12:10); the step of 13:00 takes both. Payments are credited before claims are taken, so the claim finds nothing running: marks 1, as in PB26, and at the return of the 30th it is judged again under every reading: marks 0. Forecast: every figure of PB26 (35,000 and `grace` 2 on 30 January; 35,925, 36,966, 38,111), and equal to the account without the payment. A rule that compared the time stamps of the payment and of the claim would leave this claim set aside.

## H5. Three payments whose times overlap

The claim of PB22 (26 January, the 30,000 of statement 0, 15,000 found wrong on the 28th). Payment 0 of 30,000 on 20 January, back on the 29th. Payment 1 of 10,000 on 23 January, back on the 25th. Payment 2 of 15,000 on 27 January, back on the 30th.

| Day | Figures |
|---|---|
| 24 January | 40,000 stand in time: the test is met |
| 25 January | payment 1 back, no dispute yet; 30,000 still stand in time: nothing turns; balance 20,000 |
| 26 January | the claim: nothing runs, marks 1. Payment 0 stands, payment 1 is gone, payment 2 has not come |
| 27, 28 January | balance 5,000, then −10,000 |
| 29 January | payment 0 back. The statement asks for 15,000 and the late 15,000 cover it: no turn, marks 1, balance 20,000 |
| 30 January | payment 2 back: the test fails, turned. Payment 0 has `20 <= 26 < 29`: judged under W, R1, R2, R3 and X; marks 0; balance 35,000 |
| after | 35,925, 36,966, **38,111** |

Without the three payments the claim finds the failed test: marks 0 and the same three balances. Forecast: every reading equal. N (the payments of the step alone: payment 2, credited after the claim) keeps marks 1 and ends at 37,644. H5b: the three come back in one step on the 29th; forecast the same balances, marks 0 from the 29th.

## H6. Two claims on one account

PB22, and a second claim: on 29 January 12:10, after the step that took payment 0 back, 20,000 of the second purchase are claimed (request 1, posted 10 January, statement 1) and decided against the cardholder on 31 January.

| Day | Figures |
|---|---|
| 29 January 11:00 | payment 0 back, no turn (the late 15,000 and the credit cover the statement); `grace` 0 |
| 29 January 13:00 | claim 1: nothing runs, marks 1. Payment 1 (credited 27 January) stands; payment 0 went two hours earlier, `returned_day` 29 January |
| 30 January | payment 1 back: the test fails. Claim 0: payment 0 stood on it (`20 <= 26 < 29`): marks 0. Claim 1: payment 1 stood on it (`27 <= 29 < 30`): marks 0. Balance 35,000 |
| without both payments | claim 0 finds the failed test; the credit of the 28th leaves 15,000 of the statement that nothing covers, so claim 1 finds interest running as well: marks 0 and 0 |
| after | nothing is set aside: 35,925, 36,966, **38,111** |

Forecast: W, R1, R2, R3 and X equal to the account without the payments. N judges claim 1 and not claim 0: 37,644.

## H7. A claim taken by a late step

Three cases say what a late step does, and none is new: PB19 (the payment stood: every reading and X judge the claim by its day, 80 cents against the cardholder; a limit that needs a mark the slots do not have), PB24 (no payment stood: W judges it, 482 cents against the cardholder; R1, R3 and X do not) and H3 above (a payment credited later on the claim's day). Forecast for PB24 under R1, R2, R3, X: marks 1 at every state, 35,805, 36,498, 37,629.

## H8. A return in the step after a statement was cut

30,000 paid on 20 January, in time. On 26 January the 20,000 of the second purchase are claimed (request 1, posted 10 January, statement 1): nothing runs, marks 1. Statement 1 is cut on 1 February by the step of 2 February 00:00: no interest, 20,000. The payment comes back at 2 February 00:10 and is taken by the step of 01:00. The claim is decided against the cardholder on 5 February.

| What | Figures |
|---|---|
| before the return | balance 20,000, `grace` 0, marks 1 |
| the step of 01:00 | `k0` is 1 and `v` 2. Cycle 1 is judged: nothing stands in time, the test of the 24th fails and had not: turned. The claim lies in cycle 1 and the payment stood on it (`20 Jan <= 26 Jan < 2 Feb`): marks 0. Cycle 1 anew: `30,000 × 23 + 20,000 × 15 + 50,000 × 8 = 1,390,000` cent-days, 1,390 cents, all of them added. Cycle 2 begins charged and has no closed day yet |
| after it | balance `20,000 + 30,000 + 1,390 = 51,390`, `interest_sum` 0, `grace` 1; PAYMENT: `sum0` 1,390,000, `interest_added` 1,390 |
| later | 52,880 on 2 March, 54,519 on 2 April |
| without the payment | the claim finds the failed test: marks 0; 51,390 on 2 February, 52,880, 54,519 |

Forecast: every reading equal to the account without the payment. A program that judges only the claims of the running cycle keeps marks 1 and charges January `690,000 + 300,000 + 50,000 + 30,000 × 7 = 1,250,000`, 1,250 cents.

## H9. A return for a part of a payment

The text knows none: a return is for the whole payment and names it by number, amount and time (`payments-design.md` §4.3, HR-Y4). H1 with the return naming 15,000 of the 30,000: it fits nothing and is counted in `returns_refused`. Forecast: `returns_refused` 1, the payment stays credited (`state` 1), and every figure at every look is that of the same records without the return record; no claim is judged.

## B-149 (example PB28). A claim that a credit and a late payment had set aside, when the payment comes back

Case G of `call-44/WRONG8.md`, worked again here from the lines before the reading was built. `D = 2`.

30,000 (request 0) and 20,000 (request 1) bought on 1 January: statement 0 shows 50,000, due on the 24th; nothing paid.

| Day | Figures |
|---|---|
| 24 January | the test fails: `50,000 × 23 = 1,150,000` |
| 27 January | claim 0, 10,000 of request 1: interest runs, marks 0. The sum has `1,150,000 + 50,000 × 2 = 1,250,000` |
| 1 February | 60,000 paid. January: `1,150,000 + 50,000 × 7 = 1,500,000` (the 1st itself is below 0): 1,500 cents. Statement 1: `50,000 − 60,000 + 1,500 = −8,500`. February begins charged |
| 3 February | claim 0 found wrong in full. Statement 0 asks for 40,000, less than it did, and the 60,000 paid before the next cut cover it: grace comes back (`DISP-144`), January's 1,500 go back. Balance `−8,500 − 10,000 − 1,500 = −20,000`; `grace` 0; sum 0 |
| 5 February | claim 1, 30,000 of request 0: `grace` is 0, marks **1** |
| 6 February | the 60,000 come back. Without them January has `50,000 × 31 = 1,550,000` less the credited `10,000 × 31`: 1,240,000 cent-days, 1,240 cents, all added. Balance `−20,000 + 60,000 + 1,240 = 41,240`. February begins charged again: `G(1, 2)` holds after the step and `LEDGER.grace` had bit 0 clear before it. The test of 24 January failed before the step and fails after it |
| the reading taken (`LEDGER.grace`) | the step changes whether the running cycle began charged: claim 1 is judged again (the payment stood on it: `1 Feb <= 5 Feb < 6 Feb`), marks **0**; the sum of 2 to 5 February is `41,240 × 4 = 164,960`; `grace` 1 |
| 2 March, 2 April | `41,240 × 29 = 1,195,960`: **42,435**; `42,435 × 31 = 1,315,485`: **43,750** |
| the account without the payment | 51,550 on 2 February; the credit of the 3rd leaves `51,550 − 10,000 − 310 = 41,240` and February charged; claim 1 finds interest running, marks 0; 164,960 on 6 February; 42,435; 43,750 |
| the other reading (the statement as it was cut) | the test of 24 January failed before and after: nothing is judged, marks stay 1; the sum is `41,240 × 3 + 11,240 = 134,960`; `41,240 × 3 + 11,240 × 26 = 415,960`: **41,655**; `11,655 × 31 = 361,305`: **42,016**. 1,734 cents below, for the cardholder |

## B-148 (example PB27). A closed day below 0, with each closed day taken at least 0

Case N2 of `call-44/WRONG8.md`. `D = 1`, `DAYS = 62`. No TICK after 9 January 12:00 and before 12 January 00:00.

| Day | Figures |
|---|---|
| 1 January | 30,000 bought; statement 0, due 24 January, never paid |
| 10 January | 10,000 bought; the step of 12 January closes the 9th, 10th and 11th and counts them on the 11th: `purchases` 0, 0, 10,000. By the 18th the sum is 80,000 |
| 19 January | the 10,000 claimed (posted 10 January, statement 1): nothing runs, marks 1 |
| 21 January | found wrong in full. `DISP-092` takes `10,000 × 9 = 90,000` off 80,000 and stops at 0. `PAY-200` lowers `purchases(10 January)` to −10,000 and those of the 11th to the 18th to 0 |
| 24 January | the test fails: `30,000 × 23 = 690,000`; with the 25th and 26th 750,000 |
| 27 January | 1,000 paid at 10:10 and back at 14:10. The cycle is formed anew. **With each closed day at least 0:** `690,000 + 0 + 30,000 × 2 = 750,000`, as without the payment. As built before: `690,000 − 10,000 + 60,000 = 740,000` |
| 2 February | `750,000 + 30,000 × 6 = 930,000`: **30,930** (before: 30,920) |
| 2 March | `30,930 × 29 = 896,970`: **31,826** (before: 31,816) |

The late-cut form N1 (no TICK after 1 February 12:00 and before 2 February 12:00; 30,000 bought on 2 February 10:10, claimed on the 3rd with statement 2, found wrong in full on the 9th; 1,000 paid and back on 28 February): with each day at least 0 the return forms `30,000 × 23 = 690,000` for the cycle, as without the payment: 690 cents on 2 March and 711 on 2 April (before: 660 and 680).

## H10. A payment that one step credits and takes back, on the day of a claim that a late step took (written after H1 to H9 were played, before this case was)

R4 is R3 with one clause more: of the payments that the step takes back, only those that an earlier step had credited count with `opened_on <= returned_day`. A payment whose return is there already when it is credited (§6.1, items 3 and 4) never stood.

The gap and the first payment of PB24 (30,000 of 20 January, back on the 22nd; no TICK after 24 January 23:00 and before 25 January 11:00). The claim of 25 January 10:10 is taken by the late step: marks 1, then the test of the 24th fails. 15,000 of the claim are found wrong at 11:40 (step of 12:00): the statement asks for 15,000, nothing covers them, the test stays failed. 15,000 are paid at 12:40 and come back at 12:50; the step of 13:00 credits them and takes them back. Seen from before the step's judgment the 15,000 cover what the statement asks (`PAY-197`), seen after it they do not: the test has another end, though nothing was there before this step.

| Reading | The claim at 13:00 | 2 February | 2 March | 2 April |
|---|---|---|---|---|
| R3, R2, W | `25 Jan <= 25 Jan`, and the payment is of this step (R3), or `25 <= 25 <= 25` (R2): judged, the test failed and the due day lies before the claim: marks 0 | 35,925 | 36,966 | **38,111** |
| R1 | `25 < 25` false: marks 1 | 35,805 | 36,498 | 37,629 |
| R4, X | the payment was credited by this step: it never stood; marks 1 | 35,805 | 36,498 | **37,629** |
| without the payments | the late step takes the claim: marks 1; the 15,000 that stay owed of it are out from 25 January to 24 February | 35,805 | 36,498 | 37,629 |

Forecast: **R3 ends 482 cents above the account without the payments, against the cardholder; R4 equals it.**

## F144 (in no page). A day below 0 in a running cycle that is free (written before it was played)

The case of B-148 above with the first statement paid: 30,000 on 20 January, in time, and they stay. A third purchase of 5,000 on 12 January (taken by an ordinary step, so it counts from the 12th). `D = 1`, `DAYS = 62`, no TICK after 9 January 12:00 and before 12 January 00:00.

| Day | Figures |
|---|---|
| 12 January 00:00 | the step closes the 9th, 10th, 11th: the 10,000 count on the 11th; sum 10,000 |
| by the 18th | `purchases` 10,000 on the 11th, 15,000 on the 12th to the 18th: `10,000 × 8 + 5,000 × 7 = 115,000` |
| 19 January | the 10,000 claimed; the test of the 24th is still to come and nothing runs: marks 1. The 19th and 20th add 5,000 each: 125,000 |
| 21 January | found wrong in full. `DISP-092` takes `10,000 × 9 = 90,000` off: 35,000. `PAY-200`: `purchases` of the 10th is −10,000, of the 11th 0, of the 12th to the 18th 5,000 |
| 24 January | the test is met (30,000 of the 20th). By the 26th: `35,000 + 5,000 × 6 = 65,000` |
| 27 January | 1,000 paid at 10:10, back at 14:10. Credited late, in time for nothing: no test turns. The cycle is formed anew: it did not begin charged and its test did not fail, so `q(v)` is the sum of `purchases` over the closed days (`PAY-144`). **Each day at least 0:** `5,000 × 15 = 75,000` (12th to 26th). Counted as they stand: `75,000 − 10,000 = 65,000` |
| balance | `30,000 + 10,000 + 5,000 − 30,000 − 10,000 = 5,000`, before and after |
| 2 February | the cycle was free: no interest; 5,000 |

The account to which the 1,000 never came keeps 65,000, the figure of `DISP-092`; the account that `PAY-219` compares with has the sum formed from the days, each at least 0: 75,000. Forecast: `interest_sum` 75,000 after the step of 27 January 15:00, balance 5,000 there and on 2 February. (The 10,000 cent-days are charged only if the statement of 1 February is then not paid in full: 10 cents.)

## B-150. A return after the cut, with each closed day at least 0 (written before it was played)

The late-cut case N1 of B-148 above, with the 1,000 of 28 February coming back on 5 March, after the cut of 1 March. The statement of 1 March charged for `30,000 × 23 = 690,000` cent-days (2 to 24 February, the running sum as `DISP-091` left it): 690 cents. At the return the closed cycle is formed anew. **With each closed day at least 0** it has 690,000 again, plus nothing for the 1,000 (credited on the 28th, after the due day, while the balance of the days after the due day is 0 or below): the added interest is 0 and `LEDGER.returned_interest` stays 0. **As built before**, the day below 0 takes 30,000 off: 660,000, the added interest is −30 and `returned_interest` −30, which `PAY-072` and `PAY-123` exclude. Forecast with the floor: balance on 5 March after the return 690, `interest_added` 0, `returned_interest` 0; on 2 April 711.
