# rules — Worked Examples of a Dispute Beside a Merchant Refund

Specs: `disputes-specs.md`. Design: `disputes-design.md` §13.1. A refund is the matter of `refunds-design.md`, a dispute of `disputes-design.md`; here both concern one purchase. `gym/card-year/third-model/disputes/disputes_refunds.py` plays every example.

**The ten rules**, by the names that the examples use:

| Rule | In short | Lines |
|---|---|---|
| T1, one figure | what is left of an approval is what was posted, less what its refunds take off, less what its ended disputes credited | `DISP-142` |
| T2, the refund first | beside a refund no more comes off a statement for the disputes than what it still charges for the purchase | `DISP-139`, `DISP-161`, `DISP-162` |
| T3, the credit | a dispute that ends credits at most what T1 leaves at that moment | `DISP-143` |
| T4, the charges | fees and interest come back on the whole amount that was found wrong, also where a refund has returned it | `DISP-160` |
| T5, a purchase of the running cycle | it leaves the sum of a free cycle once, for the refund first | `DISP-163`, `DISP-165` |
| T6, a refund after the credit | what refunds and credits together are above the posting, at most the credit, is taken back by the step that credits the refund, and stands in `REFUND.debit` | `DISP-156` to `DISP-159` |
| T7, the refund came first | a refund that leaves less of the purchase than is in dispute lowers what the dispute can still credit, and what it sets aside from then on | `DISP-143`, `DISP-167`, `DISP-168` |
| T8, undisputed money first | a refund takes what nobody disputes before what is in dispute, and the older before the newer in each | `DISP-165` |
| T9, a claim after the refund | what an open dispute of the purchase has lost to a refund does not stand in the way of a new claim | `DISP-052`, `DISP-053` |
| T10, each refund from its day | a day or a statement counts as returned only what the refunds that had come off it have returned | `DISP-168` |

**The run of every example** is that of `disputes-examples.md`, with `F = 8` places for refunds. "S`c`" is `statement(0, c)`; S0 is cut on 2 January and due on 24 January. Every record stands at 12:00 of the day named, and the late fees are 2,500 (first) and 3,500 (repeat) where an example states one. A claim is of `reason` 3 and names the day on which its purchase was posted and the first statement that shows it, where no other is named. Every refund names the disputed purchase. *Both off* is what a program finds that takes the refund and the dispute off without looking at each other.

## RD1: the merchant returns what is in dispute

100,000 and 50,000 are bought on 1 January, so S0 is 150,000. On 5 January the 100,000 are claimed, and on 10 January the merchant returns them.

| | Asked for in full | Minimum |
|---|---|---|
| the claim alone | `150,000 − 100,000 = 50,000` | 2,500 |
| the refund alone | `150,000 − 100,000 = 50,000` | 2,500 |
| together, T2 | `150,000 − 100,000 − 0 = 50,000` | 2,500 |
| *both off* | `150,000 − 100,000 − 100,000 = −50,000` | 0 |

A cardholder who pays nothing by 24 January is past due and pays a late fee of 2,500. With *both off* the 50,000 that nobody disputes would not be asked for. If the dispute is upheld or lapses, T3 leaves 0 to credit.

## RD2: the merchant returns a part of it

As RD1, but 40,000 come back. S0 asks for `150,000 − 40,000 − 60,000 = 50,000`. The dispute is upheld for 100,000 on 20 January: `100,000 − 40,000 = 60,000` are credited, and the balance is 50,000. *Both off* asks for 10,000, and a credit without T3 leaves a balance of 10,000.

## RD3: refund and claim have room beside each other

As RD1, but only 30,000 of the 100,000 are claimed, and 40,000 come back. `100,000 − 40,000 = 60,000` are still charged, more than the claim, so by T2 all of it comes off: S0 asks for `150,000 − 40,000 − 30,000 = 80,000`. The refund may have been meant for what is in dispute. No record says so. To let the refund count against the claimed amount first, and take off only the rest of it, would ask for `150,000 − 40,000 = 110,000`. That reading is not taken: a refund for another part of the purchase does not end a dispute, and what is in dispute need not be paid (1026.13(d)(1)). Upheld for 30,000, the dispute credits 30,000, and the balance is 80,000 as well, in either order. If the refund comes first, 60,000 are left and T3 lets the 30,000 through. If the credit comes first, `40,000 + 30,000 = 70,000` are below the 100,000 posted, so T6 takes nothing back. The account holder has both, also where the refund was for the same fault: no record says that it was, and the issuer's verdict is the place to say it.

## RD4: the refund comes first

100,000 are bought on 1 January and returned on 3 January. The claim of 5 January finds nothing left and ends in state 11. If 40,000 were returned, the dispute is opened for `100,000 − 40,000 = 60,000`.

## RD5: the refund comes after the credit

As RD1, but the dispute is upheld on 8 January and the refund comes on 10 January.

| | Balance |
|---|---|
| after the credit | `150,000 − 100,000 = 50,000` |
| after the refund | `50,000 − 100,000 = −50,000` |
| after T6: `100,000 + 100,000 − 100,000 = 100,000` are above the posting and are taken back | `−50,000 + 100,000 = 50,000` |

The purchase of 50,000 is owed, and without T6 the account would be 50,000 in credit.

## RD6: charges on an amount that the merchant has returned

Rate 73%. 100,000 are bought on 1 January and nothing is paid. The late fee of 24 January is 2,500, and S1 has a sum of `100,000 × 23 + 102,500 × 8 = 3,120,000` cent-days, 6,240 of interest and a balance of 108,740. The 100,000 are claimed on 26 January, the merchant returns them on 10 February, and the dispute is upheld on 20 February.

| | Credited of the amount | Late fee | Interest of S1 | Balance |
|---|---|---|---|---|
| T3 and T4 | 0 | 2,500 | 6,240 | 0 |
| without T4 | 0 | 0 | 0 | 8,740 |

A refund gives back no charge. Without T4 a cardholder would be worse off because the merchant paid first.

## RD7: a purchase of the running cycle

50,000 are bought on 1 January, and 60,000 and 20,000 on 5 January. On 10 January the 60,000 are claimed with `shown_on` 1, and on 15 January the merchant returns them. S0 asks for 50,000 all the time: neither the claim nor the refund concerns it. From 15 January on the sum of the free cycle rises each day by `80,000 − 60,000 − 0 = 20,000` (T5). *Both off* adds `80,000 − 60,000 − 60,000`, and so nothing. The difference is charged when S0 is not paid in full.

## RD8: a refund that never arrived

100,000 and 50,000 are bought on 1 January. The merchant promises on 5 January to return the 100,000, and nothing comes. On 8 January the cardholder claims a credit of 5 January that is missing: `reason` 4, 100,000, `shown_on` 1. S0 asks for 150,000, and 100,000 count as paid.

If the refund does arrive on 20 January, S0 asks for `150,000 − 100,000 = 50,000`, and the claim still makes 100,000 count as paid, until a verdict of 2 or 3 ends it. A claim of `reason` 4 names no purchase, so no rule can match the two. The issuer's verdict has to do it.

## RD9: a refund after a credit for a part

60,000 are bought on 1 January, and a claim on 30,000 of them is upheld on 8 January. On 10 January the merchant returns a part.

| Refund | Above the posting, taken back (T6) | The cardholder has | *The lesser of refund and credit, taken back* | *The cardholder has* |
|---|---|---|---|---|
| 30,000 | `30,000 + 30,000 − 60,000 = 0` | 60,000 | 30,000 | 30,000 |
| 40,000 | `40,000 + 30,000 − 60,000 = 10,000` | 60,000 | 30,000 | 40,000 |

The refund and the credit may be for two faults of one purchase, and no record says. The surplus is what T1 and T3 give in the other order: if the refund of 30,000 comes first, `60,000 − 30,000 = 30,000` is left, the dispute credits 30,000, and the cardholder has 60,000 as well. With the lesser of the two it would be 30,000 or 60,000, depending on which came first. The two forms agree in RD5, where the credit was for the whole purchase.

## RD10: the refund comes between the claim and the silence

As RD1, but nobody decides. The dispute lapses on 1 April with 100,000 in dispute and `100,000 − 100,000 = 0` left. It ends in state 5 with a `credited` of 0, the balance loses nothing by it, and by T4 the charges on the 100,000 come back.

## RD11: the refund and the verdict in one step

As RD1, but the refund and the verdict that upholds the 100,000 both come on 20 January. One step finds both. It credits the refund first (`DISP-042`), so nothing is left for the dispute: it ends in state 2 with a `credited` of 0, the refund has a `debit` of 0, and the balance is `150,000 − 100,000 = 50,000`. In the other order `credited` and `debit` would both be 100,000, and the balance the same.

## RD12: a verdict before and after a later part

Rate 73%, and nothing is paid. 100,000 and 50,000 are bought on 1 January, and the first purchase has a part to come. On 3 January the 100,000 are claimed, on 5 January the merchant returns them, and on 10 January the second part of 100,000 is posted, which nobody disputes. The dispute is upheld.

| Verdict | Left of the purchase | `disputed − refunded` | Credited (T7) | Balance after 12 January | *Without T7* |
|---|---|---|---|---|---|
| 8 January | `100,000 − 100,000 = 0` | `100,000 − 100,000 = 0` | 0 | 150,000 | *150,000* |
| 12 January | `200,000 − 100,000 = 100,000` | `100,000 − 100,000 = 0` | 0 | 150,000 | *50,000* |

Without T7 the cardholder would have both the refund and the credit in the second row, and would pay nothing for the second part. The rest of the year is the same in both rows too. The late fee of 24 January is 2,500. S1 has a sum of `50,000 × 23 + 100,000 × 15 + 152,500 × 8 = 3,870,000` cent-days: the 50,000 that S0 still asks for from its cut to the due day, the second part from its day to the due day, and then the balance with the fee. That is 7,740 of interest and a balance of 160,240, and 2 February adds all of these 160,240 to the sum of its cycle: the second part is not in dispute, and it bears interest as every purchase does.

## RD13: what the merchant returned bears no interest from that day on

Rate 73%, and nothing is paid. 100,000 and 500,000 are bought on 1 January, and the first purchase has a part to come. The 100,000 are claimed on 26 January and returned on 30 January. The second part of 100,000 is posted on 10 February. The dispute is upheld on 5 or on 11 February. The day of the verdict makes no difference, and neither does the part.

Interest of S1 comes back for the days on which the 100,000 were owed: 2 to 29 January, `100,000 × 28 = 2,800,000` cent-days or 5,600. The 30th and the 31st of January and the 1st of February are not among them, since the refund had taken the money off already. Nothing is credited for the amount (T3). After 11 February the balance is 633,540.

## RD14: a refund over two statements

Rate 73%, and nothing is paid. 100,000 are bought on 1 January, and a second part of 50,000 is posted on 5 January. The 100,000 are claimed on 10 January; S0 asks for 0 from then on. On 15 January the merchant returns 120,000. Nobody disputes the 50,000, so they go first (T8), and 70,000 of the 100,000 after them.

| | New part | S0 asks for | The day adds | Upheld on 20 January: credited | Balance |
|---|---|---|---|---|---|
| with T8 | 50,000 | 0 | 0 | 30,000 | 0 |
| *the older money first* | *20,000* | *0* | *30,000* | *30,000* | *0* |

With the older money first, 30,000 of the new money would go on adding to the sum of the cycle, although nothing is owed from 20 January on.

## RD15: two claims about one part

100,000 and 50,000 are bought on 1 January. On 5 January 60,000 of the 100,000 are claimed, and on 6 January the other 40,000 with another `reason`, 1. On 10 January the merchant returns 30,000. `100,000 − 30,000 = 70,000` are still charged, less than the `60,000 + 40,000` in dispute, so S0 asks for `150,000 − 30,000 − 70,000 = 50,000` (T2). Each of the two is still covered by the 70,000, so neither has anything `refunded`. Both are upheld on 20 January: the first credits 60,000, the second what is left, `70,000 − 60,000 = 10,000` (T3), and the balance is 50,000.

The same in the running cycle: 50,000 are bought on 1 January, 100,000 and 20,000 on 5 January; 60,000 and 40,000 of the 100,000 are claimed on 6 and 7 January, and the 30,000 come back on 15 January. Before the refund the sum of the free cycle rises each day by `120,000 − 100,000 = 20,000`, and after it by `120,000 − 30,000 − 70,000 = 20,000` (T5). *Both off* adds `120,000 − 30,000 − 100,000`, and so nothing.

## RD16: a claim about a part that is posted after the refund

60,000 are posted on 1 January and claimed on the 5th, and on the 10th the merchant returns 40,000 of them, so the dispute has 40,000 `refunded` and can still credit 20,000. On 15 January a second part of 50,000 is posted, and on the 20th it is claimed. `110,000 − 40,000 = 70,000` are left, and the open dispute claims `60,000 − 40,000 = 20,000` of them, so the new one is opened for the whole 50,000 (T9). Both are upheld on 25 January and credit 20,000 and 50,000: the balance is 0. *The first at its full amount* leaves `70,000 − 60,000 = 10,000` for the second, and the cardholder owes 40,000 after two disputes that were both found right.

## RD17: two refunds ten days apart

Rate 73%, and nothing is paid, so interest runs. 100,000 and 500,000 are bought on 1 January, and the 100,000 are claimed on 28 January. The merchant returns 40,000 of them on 5 February and the other 60,000 on 15 February. The dispute is upheld on 20 February or on 5 March.

On the ten days from 5 to 14 February only the 40,000 had come off. What was in dispute of the rest, 60,000, was not owed on any of them, so a day keeps out `100,000 − 40,000 = 60,000` beside the refund (T10). A program that takes the 100,000 that both refunds together have returned keeps nothing out there and charges `60,000 × 10 = 600,000` cent-days, 1,200 cents, for money that was found wrong.

| Upheld on | | Interest given back | `interest_sum` after the day | Balance |
|---|---|---|---|---|
| 20 February | with T10 | 6,200 | 10,137,260 | 533,540 |
| 20 February | *without* | *6,200* | *10,737,260* | *533,540* |
| 5 March | with T10 | 8,359 | 2,272,108 | 568,027 |
| 5 March | *without* | *7,159* | *2,276,908* | *569,227* |

Upheld on 20 February, a refund of 40,000 alone or of 60,000 alone on 5 February, or one of 100,000 on 15 February, gives the same 10,137,260: once the money was found wrong, the day on which the merchant returned it makes no difference.
