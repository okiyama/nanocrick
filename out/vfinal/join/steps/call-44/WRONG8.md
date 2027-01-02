# The eight runs that the judge of call 44 ends `wrong`

Read-only work on `~/projects/nanocrick-line` (branch `cc/line`, with the uncommitted wider reading of `PAY-201` in both joined models). Nothing was edited in the worktree, nothing committed anywhere. Every Python run went through `~/projects/light.sh`. No Rust was built or run.

**Words.** *With* is the account that had the payment which came back; *without* is the same records without that payment (`ret44.judge`, model A both times). A *cent-day* is one cent owed for one day. Amounts are cents. Days are days of the run: day 1 is 1 January 2028, day 32 is 1 February, day 61 is 1 March, day 92 is 1 April. With cycle day 1 the statements close on days 1, 32, 61, 92 and are due on days 24, 55, 84. Short ids stand for `NC-GYM-CARD-RULES-…`. "By hand" means worked from the requirement lines before a model was asked; "played" means run on the models.

## In short

1. **None of the eight is `PAY-219`, and none is the PB19 or the PB20 kind.** The comparison account `ByDay` changed no sum in any of the sixteen plays (eight seeds, cut down and as drawn). The judge was right to end them `wrong`.
2. **They are two kinds, four seeds each.**
   - **Kind N, a day below 0** (4411504, 4412027, 4412863, 4413055). The credit of a dispute lowers `purchases(d)` of a kept day below 0 (`PAY-200`), on a day on which the purchase was never in that figure. The running sum stops at 0 (`DISP-091`); a return forms the cycle anew and adds the day below 0 to the rest (`PAY-142`). The models do what these lines say, so here the text disagrees with itself: `PAY-142` with `PAY-200` gives one sum, `PAY-213` asks for another, and no exception names it. The account with the return owes less: the credited amount for one day in each of the four.
   - **Kind G, grace that a late payment had brought back** (4410389, 4410982, 4413124, 4413582). A credit lowered an unpaid statement, a late payment covered what was left, so grace came back (`DISP-144`) and the running cycle no longer began charged. A second claim then found nothing running and was set aside. The late payment comes back. **By `PAY-201` read with `PAY-211` the second claim is to be judged again and loses `SET_ASIDE`, and the account is then equal to the one without. Both models leave it set aside.** They ask only whether a full-balance test has another end, judged as the statement was cut. The account with the return owes less by the claimed amount for every day on which the claim stays set aside.
3. Both explanations were tested on copies of model A (`wrong8_variant.py`): a copy that takes `purchases(d)` at least 0 ends the four seeds of kind N `same`, cut down and as drawn, and leaves the other four as they are; a copy that judges the claim again where the running cycle has come to begin charged ends the four of kind G `same` and leaves the other four. These copies test the explanation. They are not cures (see "Not verified").
4. Two things came up beside the question (section 4): in the late-cut form of kind N both accounts pay interest on money that was credited, and a return can lower interest that a cut statement had charged and leave `LEDGER.returned_interest` below 0.

## 1. The eight

| Seed | Cents, as drawn | Cents, cut down | Kind | Cause |
|---|---|---|---|---|
| 4411504 | −89 | −89 | N, late cut | 30,000 of day 33 stand on statement 1 (a step at noon took them and then closed day 32); the claim names statement 2; the credit puts `purchases(33)` at −30,000; the return forms cycle 2 with 660,000 cent-days where 690,000 were charged |
| 4412863 | −41 | −21 | N, late cut | the same with 60,000 of day 33; cut down one credit of 30,000, as drawn two: `purchases(33)` −30,000 and −60,000 |
| 4412027 | −10 | −10 | N, step over two days | 20,000 of day 33 and their claim of day 34 come in one step that closes both days; the purchase counts from day 34 (`REFUND-086`), the credit of 10,000 comes off from day 33: `purchases(33)` −10,000 |
| 4413055 | −32 | −31 | N, step over three days | 10,000 of day 10 come in a step that closes days 9 to 11 and count from day 11; the credit comes off from day 10: `purchases(10)` −10,000 |
| 4410389 | −405 | −441 | G | credit on day 47, grace back through two late payments of day 45; claim of 30,000 on day 49 set aside; one of the two payments comes back on day 75 |
| 4410982 | −498 | −577 | G | credit on day 34, grace back through a late payment of day 28; claim of 15,000 on day 35 set aside; the payment comes back on day 36 |
| 4413124 | −1,494 | −1,734 | G | credit on day 34, grace back through a late payment of day 32; claim of 30,000 on day 36 set aside; the payment comes back on day 37 |
| 4413582 | −145 | −560 | G | credit on day 63, grace back through a payment of day 56, a day after the due day; claim of 20,000 on day 65 set aside (as drawn one of 10,000 on day 64); the payment comes back on day 68 |

A negative figure means that the account with the return owes less at the end of the run. The causes are told as the cut-down records have them; as drawn the same steps are there among others (in 4410389 the other late payment comes back as well, on day 50). Models A and B have equal tables on all eight, cut down and as drawn.

## 2. Kind N: a day below 0

### 2.1 What happens, by the lines

1. A closed day keeps two figures. `purchases(d)` is written as at least 0 (`PAY-133`). What a step posts is counted on the last day that the step closes and not on the earlier ones (`REFUND-086`, the `u` of `DISP-097` and `DISP-098`).
2. When a dispute ends with something found wrong, the running sum falls by the credited amount for every day from the posting day of the claim on which it was not yet set aside (`DISP-092`, `DISP-074`), **but not below 0** (`DISP-091`). The kept days fall by the same amounts, **also below 0** (`PAY-199`, `PAY-200`).
3. So where the purchase was not in the figure of a day that lies on or after its posting day, that day ends below 0 and the running sum, which had nothing of the purchase for that day, stops at 0. Two ways to get there are in the eight:
   - **a step over several days**: the purchase comes in a step that closes its own day and a later one; it counts from the later day;
   - **a late cut**: no step at the midnight after a closing day; the next step takes a purchase of the new day and then closes the closing day, so the purchase stands on the statement before and is not in `cycle_purchases` of the new cycle at all. The drawn claim names the statement that the date gives. `DISP-048` accepts that: the posting day is the `cut_day` of the statement before, which passes for either statement.
4. Later the cycle gets cent-days that do not depend on the purchase: what is missing on the last statement times the days to its due day, or the balance of the days after it. In the account without the payment they are added to a sum that stopped at 0.
5. A return forms the cycle anew (`PAY-142`): what is missing × days, plus the sum of `purchases(d)` up to the due day, plus the balances after it, each of those at least 0. `purchases(d)` has no such bound there. The day below 0 takes its amount off the rest.

`PAY-219` does not cover it. At the credit the two sums are equal: `DISP-092` gave 0, and the sum formed from the closed days is 0 as well, whether each day or the whole is kept at 0 (`ByDay` keeps the whole and the balance days at 0, not each `purchases(d)`; here that is the same). The difference is born after the credit, at the due test or on the days after it. An account that should match the one with the return would have to carry a sum below 0 from the credit on, which `DISP-091` forbids. `PAY-219` also asks for each day at least 0, and `PAY-142` does not do that. PB19 and PB20 are about `SET_ASIDE`, which is equal here.

What was owed: the purchase was credited in full or in part, and the account without the payment bears nothing for the credited part. The account with the return bears less than nothing for it: the credited amount for each such day comes off debt that has nothing to do with the claim. **It is for the cardholder, against the issuer: the credited amount × the days between the posting day and the first day on which the purchase stood in the figure (or the claim set it aside), at the rate.** One day in each of the four.

### 2.2 The four, cut down, by cycle

**4411504** (rate 99.99%; 30,000 bought on day 33, claimed on day 34, found wrong in full on day 40; 15,000 paid on day 60, back on day 72). The step of day 33 at noon takes the purchase and closes day 32: statement 1 shows 30,000, due on day 55. The claim names statement 2, so the credit does not come off what statement 1 asks (`DISP-081` takes the credits with `shown_on` up to the statement), and the test of day 55 fails for 30,000.

| | With | Without |
|---|---|---|
| cycle 2 (days 33 to 61), at the cut | 30,000 × 23 = 690,000; 1,890 cents | the same |
| cycle 2, formed anew at the return | 690,000 − 30,000 = 660,000; 1,808 cents; `interest_added` −82 | |
| cycle 3 (days 62 to 92) | 1,808 × 31 = 56,048; 153 cents | 1,890 × 31 = 58,590; 160 cents |
| owed on day 93 | 1,961 | 2,050 |

82 + 7 = 89.

**4412863** (rate 24%; 60,000 bought on day 33, claimed on day 34, 30,000 found wrong on day 38; 30,000 paid on day 59 and back on day 60, both taken by the step of day 61 at noon). Statement 1 shows 60,000 and is asked in full on day 55.

| | With | Without |
|---|---|---|
| cycle 2 | 60,000 × 23 − 30,000 = 1,350,000; 887 cents | 60,000 × 23 = 1,380,000; 907 cents |
| cycle 3 (the 30,000 that stay owed of the claim are set aside up to day 84) | 887 × 23 + 30,887 × 8 = 267,497; 175 cents | 907 × 23 + 30,907 × 8 = 268,117; 176 cents |
| owed on day 93 | 31,062 | 31,083 |

As drawn a second purchase of day 33 is claimed and credited with 30,000 as well: `purchases(33)` is −60,000, and the run ends 41 cents lower.

**4412027** (rate 36.5%; 20,000 of day 1, half found wrong on day 24; 20,000 bought on day 33 and claimed on day 34, both taken by the step of day 35, which closes days 33 and 34; 10,000 found wrong on day 36; 10,000 paid on day 49, back on day 57). With the payment the test of day 55 is met; without it, it fails, with nothing to multiply (the 10,000 that stay owed of the first claim are set aside up to that day).

| | With | Without |
|---|---|---|
| cycle 2 | −10,000 + 10,000 × 6 (days 56 to 61) = 50,000; 50 cents | 10,000 × 6 = 60,000; 60 cents |
| cycle 3 | 10,050 × 23 + 20,050 × 8 = 391,550; 391 cents | 10,060 × 23 + 20,060 × 8 = 391,860; 391 cents |
| owed on day 93 | 20,441 | 20,451 |

**4413055** (rate 99.99%; 30,000 of day 1 never paid; 10,000 bought on day 10, taken by the step of day 12, which closes days 9, 10 and 11, so they count on days 11 to 18: 80,000; claimed on day 19, found wrong in full on day 21: `DISP-092` takes 10,000 × 9 off 80,000 and stops at 0; 100,000 paid and back on day 27 in one step).

| | With | Without |
|---|---|---|
| cycle 1 (days 2 to 32) | 30,000 × 23 − 10,000 + 30,000 × 8 = 920,000; 2,520 cents | 30,000 × 23 + 30,000 × 8 = 930,000; 2,547 cents |
| cycle 2 | 32,520 × 29 = 943,080; 2,583 cents | 32,547 × 29 = 943,863; 2,585 cents |
| cycle 3 | 35,103 × 31 = 1,088,193; 2,981 cents | 35,132 × 31 = 1,089,092; 2,983 cents |
| owed on day 93 | 38,084 | 38,115 |

In this run the payment was credited and taken back in the same step, which closed no day. It changed nothing but this: the step formed the running cycle anew.

### 2.3 The smallest case (N2), by hand and then played

`R = 15`, limit 200,000, cycle day 1, rate 3,650, no late fee. No TICK after 9 Jan 12:00 and before 12 Jan 00:00.

| When | Record | By hand |
|---|---|---|
| 1 Jan | 30,000 bought | statement 0: 30,000, due 24 January; never paid |
| 10 Jan | 10,000 bought | the step of 12 January closes 9, 10 and 11 January; the 10,000 count on the 11th (`REFUND-086`): `purchases` 0, 0, 10,000. By 18 January the sum is 10,000 × 8 = **80,000** |
| 19 Jan | the 10,000 claimed, posted on 10 January, statement 1 | nothing runs: `SET_ASIDE` 1 (`DISP-056`) |
| 21 Jan | found wrong in full | `DISP-092`: 10,000 on the nine days 10 to 18 January, 90,000, off 80,000, not below 0: **0**. `PAY-200`: `purchases(10 Jan)` 0 − 10,000 = **−10,000**; 11 to 18 January 0 |
| 24 Jan | | the test fails: 30,000 × 23 = 690,000. With 25 and 26 January: **750,000** |
| 27 Jan | 1,000 paid, and back four hours later | `PAY-142`: 30,000 × 23 + (−10,000) + 30,000 × 2 = **740,000**. Without the payment: 750,000 |
| 1 Feb | cut | with: 740,000 + 30,000 × 6 = 920,000, 920 cents, **30,920**. Without: 930,000, **30,930** |
| 1 Mar | cut | with: 30,920 × 29 = 896,680, 896 cents, **31,816**. Without: 30,930 × 29 = 896,970, 896 cents, **31,826** |

Played (`wrong8_cases.py N2`): every figure as forecast, models A and B `same` at every state; 31,816 against 31,826: **10 cents for the cardholder**. The copy of model A that takes each `purchases(d)` at least 0 ends at 31,826.

The late-cut form (N1, `wrong8_cases.py N1`): no TICK after 1 Feb 12:00 and before 2 Feb 12:00; 30,000 bought on 2 February 10:10; claimed on 3 February with statement 2; found wrong in full on 9 February; 1,000 paid on 28 February and back the same day. By hand: statement 1 shows the 30,000 and asks for them on 24 February, 30,000 × 23 = 690,000; the return forms 690,000 − 30,000 = 660,000; 660 cents against 690 on 2 March, 680 against 711 on 2 April. Played: the same, A and B `same`: **31 cents for the cardholder**. With the claim naming statement 1, on which the purchase stands, both accounts owe 0 at every state.

## 3. Kind G: grace that a late payment had brought back

### 3.1 What happens, by the lines

1. A statement is not paid in full by its due day: its test fails, interest runs, and the cycle after it begins charged.
2. A first claim about a purchase on that statement is opened while interest runs: `SET_ASIDE` clear (`DISP-056`).
3. A payment comes, late for that statement.
4. The first claim ends with something found wrong. The statement now asks for less than it did, and the payments up to the next cut, the late one among them, cover that: grace comes back (`DISP-144`, `DISP-077`), the interest of the cycle goes back, and bit 0 of `LEDGER.grace` is written as `G(v − 1, v)`: 0 (`DISP-091`). The running cycle no longer begins charged.
5. A second claim is opened in that cycle. `LEDGER.grace` is 0: `SET_ASIDE` set.
6. The late payment comes back. Without it nothing covered what the statement asks, so the credit of step 4 leaves the cycle begun charged, and the second claim finds interest running: `SET_ASIDE` clear in the account without the payment.

`PAY-201` speaks of each cycle "of which the step changes whether it began charged", and `PAY-211` says that a cycle is taken as begun charged when `G(k − 1, k)` holds. Before the step `G(v − 1, v)` does not hold for the running cycle (bit 0 of `LEDGER.grace` is 0, and the second claim was set aside for that reason). After it, it holds. The second claim was opened in that cycle and not before the day on which the payment was credited. So by the text its `SET_ASIDE` is set to 0, "as the claim would have found it", `PAY-202` puts its amount back on the closed days, and every figure is that of the account without the payment. `payments-design.md` §8.6 says the same in words: the claim is judged again where the return gives the cycle another beginning.

**What the models do instead.** `joined_a.py`, `judge_disputed`: a claim of cycle `k` is judged again when `turned` (the test made in cycle `k` failed before the step and does not after it, or the other way round) or `other` (the same for cycle `k − 1`). "Before the step" is read as the statement was cut (`book.mark(k, k)`), and after it by `PAY-197` at the same level. The test of the unpaid statement failed when it was cut and fails after the return, so nothing has turned. That the credit of the running cycle had lifted the mark, at level `v`, with the payment that is now gone, is not looked at. `joined_b.py`, `relive_disputed`, has the same in `flips` (`old.G[c][c] != failed`). Both models therefore leave the claim set aside, and they agree with each other.

It is not the PB20 kind: there a credit comes after the claim, and the claim is judged by the cycle as that credit left it. Here the credit came before the claim, and it is another dispute's. `PAY-213` leaves out an account whose `SET_ASIDE` differs because of a credit given later in the cycle of the claim; these are given earlier. It is not PB19 either: no step took a claim and closed a due day behind it. It is not PB21: the claim is younger than the payment.

**It is for the cardholder, against the issuer: the amount of the second claim for every day on which it stays set aside**, 30 cents a day for 30,000 at 36.5%, for as long as the dispute is open, and after a denial up to the due day of the next statement.

### 3.2 The four, cut down, by cycle

**4410982** (rate 24%). 30,000 and 60,000 bought on day 1; statement 0 asks 90,000 by day 24, nothing paid. Claim of the 60,000 on day 27 (interest runs). 45,000 paid on day 28. Day 34: the 60,000 found wrong. With: statement 0 asks 30,000, the late 45,000 cover it, January's 1,686 cents go back, balance −15,000, nothing runs. Without: January keeps 90,000 × 31 − 60,000 × 31 = 930,000 cent-days, 611 cents; balance 30,611, cycle 2 still begins charged. Claim of 15,000 on day 35: set aside with, not without. Day 36: the 45,000 come back; balance 30,611 both ways.

| | With (both models) | Without, and with by the text |
|---|---|---|
| cycle 2 (days 33 to 61) | 30,611 × 2 + 15,611 × 27 = 482,719; 317 cents | 30,611 × 29 = 887,719; 583 cents |
| cycle 3 (days 62 to 92) | 15,928 × 31 = 493,768; 324 cents | 31,194 × 31 = 967,014; 635 cents |
| owed on day 93 | 31,252 | 31,829 |

266 + 311 = 577.

**4413124** (rate 36.5%). 30,000 and 20,000 bought on day 1, nothing paid by day 24. Claim of 10,000 on day 27. 60,000 paid on day 32. Day 34: the 10,000 found wrong. With: statement 0 asks 40,000, the late 60,000 cover it, January's 1,500 cents go back, balance −20,000. Without: January keeps 1,550,000 − 310,000 = 1,240,000, 1,240 cents; balance 41,240. Claim of 30,000 on day 36: set aside with, not without. Day 37: the 60,000 come back; 41,240 both ways.

| | With (both models) | Without, and with by the text |
|---|---|---|
| cycle 2 | 41,240 × 3 + 11,240 × 26 = 415,960; 415 cents | 41,240 × 29 = 1,195,960; 1,195 cents |
| cycle 3 | 11,655 × 31 = 361,305; 361 cents | 42,435 × 31 = 1,315,485; 1,315 cents |
| owed at the end | 42,016 | 43,750 |

780 + 954 = 1,734.

**4410389** (rate 36.5%, cycle day 15: closes on days 15, 46, 75; statement 0 due on day 41). 30,000 bought on day 1 and 30,000 on day 10; nothing paid by day 41. Two payments of 30,000 on day 45, both late; one of them comes back on day 75, the other stays. Claim of the second purchase on day 46; day 47: 15,000 found wrong. With: statement 0 asks 45,000, the late 60,000 cover it, the 1,740 cents of cycle 1 go back, balance −15,000. Without: only 30,000 stand, cycle 1 keeps 1,800,000 − 15,000 × 31 = 1,335,000, 1,335 cents; balance 16,335. Claim of the first purchase, 30,000, on day 49: set aside with, not without. Day 75: the payment comes back; 16,335 both ways.

| | With (both models) | Without, and with by the text |
|---|---|---|
| cycle 2 (days 47 to 75) | 16,335 × 2 (days 47 and 48; from day 49 the 30,000 are out and the day is below 0) = 32,670; 32 cents | 16,335 × 29 = 473,715; 473 cents |
| owed at the end | 16,367 | 16,808 |

**4413582** (rate 36.5%). 60,000 bought on day 1 and never paid in time: January costs 1,860 cents, statement 1 asks 61,860 by day 55, and cycle 2 begins charged. 20,000 bought on day 33. Day 56: claim of 30,000 of the first purchase, and 60,000 paid, a day late. Day 63: 15,000 found wrong; 913 cents of interest go back both ways. With: statement 1 asks 46,395, the 60,000 cover it, cycle 3 no longer begins charged, balance 7,960. Without: 68,320, cycle 3 begins charged. Claim of the 20,000 on day 65: set aside with, not without. Day 68: the 60,000 come back; 68,320 both ways.

| | With (both models) | Without, and with by the text |
|---|---|---|
| cycle 3 (days 62 to 92) | 68,320 × 3 + 48,320 × 28 = 1,557,920; 1,557 cents | 68,320 × 31 = 2,117,920; 2,117 cents |
| owed on day 93 | 69,877 | 70,437 |

As drawn the figures are smaller or larger with the day on which the second claim ends; the cause is the same in each: the step of the first credit leaves `grace` 0 with the payment and 1 without it, the next claim is set aside with and not without, and the return leaves it so.

### 3.3 The smallest case (G), by hand and then played

`R = 15`, limit 200,000, cycle day 1, rate 3,650, no late fee, a TICK every hour.

| When | Record | By hand |
|---|---|---|
| 1 Jan | 30,000 (request 0) and 20,000 (request 1) bought | statement 0: 50,000, due 24 January; nothing paid: the test fails, 50,000 × 23 = 1,150,000 |
| 27 Jan | claim 0: 10,000 of request 1 | interest runs: `marks` 0. The sum is 1,250,000 |
| 1 Feb | 60,000 paid | January: 50,000 × 30 = 1,500,000 (1 February is below 0), 1,500 cents. Statement 1: **−8,500**. February begins charged |
| 3 Feb | claim 0 found wrong in full | statement 0 asks 40,000; the 60,000 cover it: grace back, 1,500 cents back. Balance **−20,000**, `grace` 0, sum 0 |
| 5 Feb | claim 1: 30,000 of request 0 | `grace` is 0: `SET_ASIDE` **1** |
| 6 Feb | the 60,000 come back | January without them: 50,000 × 31 = 1,550,000, less 10,000 × 31: 1,240,000, **1,240** cents added. Balance **41,240**. February begins charged again: by `PAY-201` claim 1 is judged again, `SET_ASIDE` **0**, and the sum of 2 to 5 February is 41,240 × 4 = **164,960** |
| 1 Mar | cut | 41,240 × 29 = 1,195,960, 1,195 cents: **42,435** |
| 1 Apr | cut | 42,435 × 31 = 1,315,485, 1,315 cents: **43,750** |

The account without the payment, by hand: 51,550 on 2 February; the credit leaves 41,240 and February charged; claim 1 finds interest running, `marks` 0; 164,960 on 6 February; 42,435 and 43,750. The same as the text gives for the account with the return.

Played (`wrong8_cases.py G`): every figure up to 5 February as forecast. At the return both models keep `SET_ASIDE` **1**: the sum is 41,240 × 3 + 11,240 = **134,960**, then 415,960 cent-days and **41,655** on 2 March, 361,305 and **42,016** on 2 April. A and B `same` at every state. The account without the payment, played: 164,960, 42,435, 43,750. **780 cents on 2 March and 1,734 on 2 April for the cardholder**, 30 cents a day. The copy of model A that judges the claim again ends at 43,750. Where the payment stays, the balance is −20,000 and the claim is rightly set aside.

## 4. Beside the question

1. **Interest on credited money, in both accounts (late-cut form of kind N).** In 4411504 the 30,000 were found wrong in full on day 40, and both accounts are charged 690,000 cent-days for them on day 55 (1,890 cents at 99.99%); in 4412863 both are charged 60,000 × 23 where 30,000 stay owed. The credit names statement 2 and the purchase stands on statement 1, so the statement goes on asking for it. `PAY-213` cannot see this: both accounts have it. It needs a missing TICK at the midnight after a closing day, a purchase before the next step, and a claim that names the statement by the date of the purchase; `DISP-048` cannot tell the two statements apart for a posting on the `cut_day`. With statement 1 named (played in N1) nothing is charged.
2. **A return that lowers what a cut statement charged.** In 4411504 cycle 2 was closed before the return; formed anew it has 660,000 cent-days where the statement charged for 690,000, so the step takes 82 cents off the balance and writes `interest_added` −82. Played small (`wrong8_cases.py N1b`: N1 with the return on 5 March, after the cut): forecast by hand and played: balance −310 + 1,000 − 30 = 660, `interest_added` **−30**, `sum0` 660,000, `LEDGER.returned_interest` **−30**. `PAY-123` keeps `returned_interest` at or above 0, `PAY-072` finds no added interest below 0, and `payments-design.md` §8.1 says that no figure falls when a payment comes back.

## 5. What the copies of model A show

`wrong8_variant.py`, judged by `ret44.judge` (the copy with the payments against the built model without them):

| | FLOOR (`purchases(d)` at least 0 where a return forms a sum) | BEGUN (claims of the running cycle judged again where bit 0 of `grace` before the step differs from `G(v − 1, v)` after it) |
|---|---|---|
| the four of kind N, cut down and as drawn | `same`, 0 | unchanged |
| the four of kind G, cut down and as drawn | unchanged | `same`, 0 |
| the 21 other seeds of 4410000 to 4415999 that are not `same`, as drawn, both copies together | 20 keep their kind and their cents; 4415231 goes from `PAY-219`, +40, to `wrong`, +60 | |

4415231 changes through FLOOR alone: the judge's `ByDay` does not keep each `purchases(d)` at 0, so it no longer follows a model that does.

## 6. Not verified

- **The reading of `PAY-201` in kind G is mine.** It rests on `PAY-211` (begun charged is `G(k − 1, k)`) and on the sentence of §8.6 about another beginning. If "began charged" before the step is read from the cut statement, as both models read it, the step changes nothing, the text is silent, and kind G is a limit that no line and no example names, with `PAY-213` not holding. The cents and the direction are the same either way.
- The copies FLOOR and BEGUN were played only on the eight seeds, the 21 other seeds and the cases N2 and G. Not on the examples of the documents, not on the plants, not on the other fresh runs. BEGUN looks at the running cycle only; a cut cycle whose beginning changes at its own level is not in the eight and was not tried. FLOOR was not weighed against what `PAY-200` wants the days below 0 for.
- Model B was not traced by itself: it has equal tables with A after every TICK on the sixteen plays (`ret44.equal`) and at every state of the hand-built cases.
- The as-drawn runs were not worked by hand in full. For each I checked the step of the credit and the step of the return (the day below 0, or `grace` and `SET_ASIDE` with and without), and that the copy ends it `same`. The cut-down forms are worked in full above.
- Rules version 15 and a late fee of 0 only. No Rust pipeline, no oracle.
- How often the two kinds occur: only these eight in the 6,000 runs of 4410000 to 4415999 were looked at.
- Whether a claim may name the later statement for a purchase of the `cut_day` (section 4, item 1) is a question about `DISP-048` and `DISP-015`, not answered here.

## 7. Scripts and outputs (this folder)

- `wrong8_trace.py SEED [full]`: a seed of `ret44.py`, cut down as `small-wrong-*.txt` has it or as drawn, on the three accounts (with, without, `ByDay`); one line for every step at which a figure moves; the kept days and the kept figures of the statements before and after each step that follows a verdict or a return.
- `wrong8_cases.py [N2] [N1] [N1b] [G]`: the hand-built cases through `call-43/rh.py`.
- `wrong8_variant.py`, `wrong8_variant.py others`, `wrong8_variant.py one SEED`: the two copies of model A.
- `wrong8-out/`: what they printed: `t-SEED.txt` (cut down), `f-SEED.txt` (as drawn), `cases.txt`, `cases-n1b.txt`, `variant.txt`, `variant-others.txt`. `cases.txt` was printed before case N1b replaced one play of N1 (the return in the running cycle, `returned_interest` 0), which it still holds.

Run each so: `cd` here, `JOINED=~/projects/nanocrick-line/gym/card-year/third-model/joined PYTHONDONTWRITEBYTECODE=1 ~/projects/light.sh python3 wrong8_….py …`.
