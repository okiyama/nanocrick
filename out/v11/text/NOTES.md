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
