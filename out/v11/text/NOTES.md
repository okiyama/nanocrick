# Version 11, disputes: notes of the text lane

Base `cc/v8-text` at `0b46ff5a`, branch `cc/v11-text`. Sections 1 to 3 were written before any model of version 11 existed.

## 1. The idea of the text

The **kept book**: what the account would owe had the credited amounts never been charged, worked out on the cut statements in ascending order. A credit is the balance less the kept book. One rule gives fees and interest together:

- a statement asks for less, so its two due tests (minimum, whole balance) are judged again with the payments of the whole cycle (D9);
- a fee that falls and interest that falls are taken off every later statement as well;
- the end: the last cut statement. Then the running cycle is set right (sum, marks of grace), so nothing is left to correct later.

No interest is ever raised by it, no statement is rewritten, no past-due mark is cleared.

**Interest of one amount.** In a charged cycle `interest_sum` is a sum of balances, so an amount that stood in it for `n` days put in amount x n cent-days. Taking them out is a subtraction, no division. Two truncated divisions (with, without) then give whole cents. Not exact against "the item never existed" in four places, each in the cardholder's favour:
1. days on which the balance was below the removed amount (clip at 0);
2. payments after the due day count (D9);
3. grace at the start comes back and is lost at the due day all the same: the days before each payment are not in the table, so all payments are taken as made on the due day;
4. running cycle: charged from the start, grace comes back before the due day: the sum starts again at 0.

**Posting.** The claim names approval, part, statement and posting day. The table has no day and no amount of a single part. Checked against the table: the part bit; the day lies between the cut before the statement and its cut; the approval as a whole is not disputed above `posted`.

**Set aside.** Who had grace at the notice pays no interest on the disputed amount: from the receipt until the credit, or after a denial until the due day of the next statement (comment 13(g)(2)-1).

## 2. Fee cases by hand

Account 0, cycle day 1, year 2028. S0 closes 1 Jan, cut 2 Jan, due 24 Jan. S1 closes 1 Feb, cut 2 Feb, due 24 Feb. S2 closes 1 Mar, cut 2 Mar, due 24 Mar. S3 closes 1 Apr. Rate 0. First fee 3,000, repeat 4,100. M(b, f) = min(b, max(2,500, b/100 + f)). "Item" is the disputed purchase, on S0 unless said.

| Case | As charged | Kept book | Fee credit | Left owed |
|---|---|---|---|---|
| F1 item 100,000 alone, upheld 28 Jan | S0 100,000, min 2,500, fee 2,500 | S0 0, asks 0, fee 0 | 2,500 | 0 |
| F2 the same, upheld 28 Feb | S1 102,500, min 1,025 + 2,500 = 3,525, fee 3,525 | all 0 | 6,025 | 0 |
| F3 the same, upheld 28 Mar | S2 106,025, min 1,060 + 3,525 = 4,585, fee 4,100 | all 0 | 10,125 | 0 |
| F4 item 100,000 and 600,000 other, nothing paid, upheld 28 Feb | S0 700,000, min 7,000, fee 3,000; S1 703,000, min 7,030 + 3,000 = 10,030, fee 4,100 | S0 600,000 asks 6,000, fee 3,000; S1 603,000 asks 9,030, fee 4,100 | 0 | 607,100 |
| F5 as F4, 6,000 paid 10 Jan and 5,940 paid 10 Feb | S0 min 7,000, fee 3,000; S1 697,000, min 6,970 + 3,000 = 9,970, fee 4,100 | S0 asks 6,000: met, 0; S1 697,000 - 100,000 - 3,000 = 594,000 asks 5,940: met, 0 | 7,100 | 588,060 |
| F6 as F5, 5,939 paid 10 Feb | the same | S1 asks 5,940: not met; no kept fee before: first amount 3,000 | 3,000 + 1,100 = 4,100 | 591,061 |
| F7 item 100,000, and 600,000 bought 5 Jan | S0 fee 2,500; S1 702,500, min 7,025 + 2,500 = 9,525, fee 4,100 | S0 0; S1 600,000 asks 6,000, first amount 3,000 | 2,500 + 1,100 = 3,600 | 603,000 |
| F8 item 60,000 and 1,500 other, upheld 28 Feb | S0 61,500, min 2,500, fee 2,500; S1 64,000, min 640 + 2,500 = 3,140, fee 3,140 | S0 1,500 asks 1,500, fee 1,500; S1 3,000 asks max(2,500, 30 + 1,500) = 2,500, fee 2,500 | 1,000 + 640 = 1,640 | 5,500 |
| F9 50,000 other on S0, item 100,000 posted 5 Jan, upheld 28 Feb | S0 50,000, fee 2,500; S1 152,500, min 1,525 + 2,500 = 4,025, fee 4,025 | S0 untouched, 2,500; S1 52,500 asks 525 + 2,500 = 3,025, fee 3,025 | 1,000 | 55,525 |
| F10 item 100,000, 40,000 found wrong, upheld 28 Jan | S0 fee 2,500 | S0 60,000 asks 2,500: the same | 0 | 62,500 |
| F11 item 60,000 and 1,500 other, 1,500 paid 27 Jan, upheld 28 Jan | S0 fee 2,500 | asks 1,500, met by the payment after the due day | 2,500 | 0 |
| F12 as F11, upheld 27 Jan, 1,500 paid 28 Jan | the same | at the verdict 1,500 kept; after the payment 0 | 1,000, then 1,500 more | 0 |
| F13 items 60,000 and 1,500, both upheld 28 Jan, the large one first | S0 61,500, fee 2,500 | after the first: 1,500; after the second: 0 | 1,000 and 1,500 | 0 |
| F14 the same, the small one first | the same | after the first: S0 60,000 asks 2,500: 2,500; after the second: 0 | 0 and 2,500 | 0 |
| F15 item 100,000, claimed 10 Jan, denied 10 Feb | S0 asks 0, no fee; S1 (100,000, printed min 2,500) asks 0, no fee; S2 100,000 asks 2,500 by 24 Mar | nothing credited | 0 | 100,000 |
| F16 F1, then 50,000 bought 10 Feb, nothing paid | S1 0; S2 50,000, min 2,500, fee min(first 3,000, 2,500) = 2,500 on 25 Mar; with 400,000 instead: min 4,000, fee 3,000 and not 4,000 | the credited fee is no fee before | 0 | 52,500 or 403,000 |

## 3. Interest cases by hand

Rate 73.00%: interest = cent-days / 500. Cycle 1 has 31 days, 23 of them from the cut to the due day; cycle 2 has 29 (23 and 6); cycle 3 has 31.

| Case | As charged | Without the item | Credit |
|---|---|---|---|
| I1 item 100,000 and 50,000 other on S0, 50,000 paid 10 Jan, claimed 5 Feb, upheld 10 Feb | S1: 100,000 x 23 + 100,000 x 8 = 3,100,000, interest 6,200, balance 106,200 | S0 50,000, paid: grace kept, 0 | 100,000 and 6,200. Left 0; the running cycle is free again |
| I2 the same, 40,000 paid | S1: 110,000 x 31 = 3,410,000, interest 6,820, balance 116,820 | 10,000 x 31 = 310,000, interest 620 | 100,000 and 6,200. Left 10,620 |
| I3 as I1, claimed 5 Jan (grace), denied 10 Feb, 100,000 paid 20 Mar | S0 asks 50,000 for the whole: met. No interest on S1, S2. S2 100,000 paid in time: none on S3 | - | nothing; interest 0 in all |
| I4 as I3, nothing paid after the denial | S2 100,000: fee 2,500 on 24 Mar; from 25 Mar to 1 Apr 8 x 102,500 = 820,000, interest 1,640 on S3 | - | the days from 2 to 24 Mar are free |
| I5 the 300 dollar bill of comment 13(d)(1)-3: 30,000 on S0, 200 disputed 5 Jan, 29,800 paid 20 Jan | passes the test of the whole; no interest | - | - |
| I6 as I5, 29,799 paid | fails by 1: 1 x 23 + 1 x 8 = 31 cent-days: the 200 are set aside and not in the sum | - | - |
| I7 item 100,000 alone, nothing paid, claimed 26 Jan, upheld 28 Feb | S0 fee 2,500. S1: 100,000 x 23 + 102,500 x 8 = 3,120,000, 6,240; balance 108,740; min 1,087 + 2,500 + 6,240 = 9,827; at the due day of S1 the claim counts: asked 0, no fee | all 0 | 100,000, 2,500, 6,240; the running sum from 2 Feb to 27 Feb falls to 0. Left 0 |

The claim of I7 withholds on S1: the item, all of the related fee (D11), and of the interest what the item itself put in: 100,000 x 31 = 3,100,000, 6,200. The full balance asked is 108,740 - 100,000 - 2,500 - 6,200 = 40, not 0: 40 is interest on the fee. **So the minimum asked is 40 and not 0**, and a cardholder who pays nothing is charged 40. After the credit it falls away. Better: the days of a withheld fee are taken out too. Rule changed: what is not asked of a fee takes its cent-days with it. Then 100,000 x 31 + 2,500 x 8 = 3,120,000, asked 0.

## 4. Further cases by hand, before the examples file was run on any model

Cycle day 1, year 2028 unless said. Late fees 3,000 and 4,100. "Sum" is `interest_sum`.

- **60 days.** S0 is cut on 2 Jan 2028. 2 Jan + 60: 29 days to 31 Jan, 29 to 29 Feb, 2 to 2 Mar. Claim on 2 Mar in time, on 3 Mar late. In 2027: 3 Mar in time, 4 Mar late.
- **Last day.** Receipt 5 Jan: its cycle closes 1 Feb, two cycles later 1 Apr; 5 Jan + 90 = 4 Apr; so 1 Apr. Receipt 1 Jan: closes the same day, 1 Mar, 60 days. Receipt 2 Jan 2028: 1 Apr = 90 days. Receipt 2 Jul 2028: 1 Oct is 91 days, so 30 Sep. Receipt 2 Jan 2027: 1 Apr, 89 days. Receipt 2 Dec 2027: 1 Mar 2028, 90 days.
- **Verdict on the last day.** Denied 1 Apr 23:59:59: denied. Denied 2 Apr 00:00: lapsed on 1 Apr, 100,000 credited.
- **No TICK over the last day.** TICKs missing 2, 3, 4 Apr. Denied 1 Apr 12:00: denied. Denied 3 Apr 12:00: lapsed 1 Apr.
- **Parts.** Part 0 60,000 on 1 Jan (S0, cut 2 Jan, last day 2 Mar), part 1 40,000 on 5 Jan (S1, cut 2 Feb, last day 2 Apr). Both claimed 10 Mar: part 0 late, part 1 opened.
- **Bound.** Purchase 100,000 in parts 60,000 + 40,000. Claims: part 0 (3) 60,000, part 1 (3) 40,000 open; part 0 (1) 60,000: nothing left. The first denied: part 0 (1) opened for 60,000; part 0 (3) again: duplicate.
- **Partial and the rest.** 100,000 claimed (3), 40,000 found wrong; claimed (1) 100,000: disputed 60,000.
- **Payment not credited, claimed in time.** Rate 73%. 50,000 on S0, min 2,500; 2,500 sent 20 Jan, claimed 22 Jan. Minimum asked 2,500 - 2,500 = 0: no fee. The whole: 47,500 asked, 0 paid: grace lost. Sum 47,500 x 31 = 1,472,500, interest 2,945. Upheld 30 Jan: balance 47,500; S1 50,445, min 504 + 2,945 = 3,449.
- **The same claimed 26 Jan**, rate 0: fee 2,500 on 24 Jan; upheld 30 Jan: 2,500 and 2,500 back, 47,500 left.
- **Denied without grace at the notice.** I7 denied 10 Feb: S1 108,740 as in I7. S1 due 24 Feb: the claim still counts (opened 26 Jan, ended in cycle 2): asked 0. Cycle 2 began charged: 108,740 x 29 = 3,153,460, 6,306. S2 115,046, min 1,150 + 6,306 = 7,456.
- **Found wrong in part with grace.** I3 with 40,000 upheld on 10 Feb, 60,000 paid 20 Mar: no interest at all, 0 left.
- **Withdrawn.** I3 withdrawn 20 Jan: S0 asks 50,000 (withheld when it was due), S1 asks 100,000 by 24 Feb. Paid 20 Feb: nothing.
- **Lapse with interest.** Item 100,000 alone, rate 73%, claimed 26 Jan, no verdict: last day 1 Apr. S1 108,740, S2 115,046 (as denied, but min: 1,150 + 0 + 6,306 = 7,456). S2 due test asks 0. On 1 Apr: 100,000 + 2,500 + 6,240 + 6,306 = 115,046 credited, S3 0.
- **D11.** 100,000 and 600,000, nothing paid, claimed 5 Feb, rate 0: S0 min 7,000, fee 3,000; S1 703,000 asks 703,000 - 100,000 - 3,000 = 600,000: 6,000. Paid 10 Feb: no fee.
- **D12.** The same, not paid: S1's fee min(6,000, repeat 4,100) = 4,100. S2 707,100 asks 707,100 - 100,000 - 3,000 - 1,100 = 603,000: 6,030 + 3,000 = 9,030. 9,030 on 10 Mar: no fee; 9,029: fee 4,100.
- **Paid already.** 100,000 paid 20 Jan, claimed 22 Jan, upheld 30 Jan: balance -100,000.
- **Purchase of the running cycle.** 100,000 on 5 Jan, claimed 10 Jan, rate 73%: sum after 9 Jan 5 x 100,000 = 500,000, the same after 19 Jan; upheld 20 Jan: sum 0, balance 0.

## 5. Since the examples ran

The two late cases, worked by hand before the model ran them:

- **Grace for one cycle** (E51). 100,000 and 50,000 on S0, 50,000 paid 10 Jan, 40,000 bought 1 Feb, 10,000 paid 10 Feb, claimed 26 Feb, upheld 5 Mar, rate 73%. S1: 3,140,000, 6,280, balance 146,280. S2: 146,280 x 8 + 136,280 x 21 = 4,032,120, 8,064, balance 144,344. Kept: S1 40,000, 10,000 paid, grace lost on the due day. 4,032,120 - 106,280 x 29 - 10,000 x 22 = 730,000, 1,460. Back 6,280 + 6,604 = 12,884. Left 31,460; running sum 4 x 31,460 = 125,840.
- **The minimum after a fee has come back** (E50). 100,000 upheld 28 Jan, 400,000 bought 5 Jan: S1 shows the fee of 2,500 and asks 4,000.
