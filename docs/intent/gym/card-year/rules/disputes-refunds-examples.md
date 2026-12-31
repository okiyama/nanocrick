# rules — Worked Examples of a Dispute Beside a Merchant Refund

Design: `disputes-design.md` §13. **These examples wait for merchant refunds (rules version 9) to stand on one tree with version 11.** The rules of refunds are not on this tree. The examples show what the lines of disputes have to say when both are there. No requirement line cites this file, no program gives these values yet, and they were worked out by hand.

**What the two need from each other.** A refund is the merchant's money, a credit after a dispute the issuer's. Both can concern one purchase.

- **T1, one figure.** What is left of an approval (`DISP-142`) is what was posted, less the credited refunds that name it, less what its ended disputes credited. A claim is about at most that less its open disputes. The term for refunds is 0 on this tree.
- **T2, once off a statement, the refund first.** The old part of a refund comes off what a statement asks for. For the disputes on the same approval (`DISP-139`) no more comes off beside it than the statement still charges for the purchase, that is, what was posted to it by that statement and not refunded.
- **T3, the credit.** A dispute that ends, by a verdict or by silence, credits at most what T1 leaves at that moment (`DISP-143`). State 2, 3 or 5 can then stand beside a `credited` that is lower than the state alone would say, down to 0 (`DISP-124`).
- **T4, the charges.** The kept book leaves out the whole amount that was found wrong, also the part that the merchant has returned meanwhile: 1026.13(e)(1) asks for the charges on the disputed amount, whoever returned it. Where a refund has left less than was found wrong, `credited` does not say how much that was. The slot then needs the amount found wrong beside it, and `DISP-090` to `DISP-092` go by that amount: they run when it is above 0, also where `credited` is 0 (RD6, RD10).
- **T5, a purchase of the running cycle.** The sum of a free cycle takes a new purchase off once, for the refund first and for the dispute only as far as something remains.
- **T6, a refund after the credit** is credited in full, as every refund is. In the same step the issuer takes back what refunds and dispute credits together are above the posting, but at most the credit. Fees and interest that came back stay with the cardholder. Comment 13(c)(2)-2 lets an issuer take its credit back when the merchant has credited the same error. `DISP-069` does not allow it on this tree; the rules of refunds have to add it.

**The run of every example** is that of `disputes-examples.md`. "S`c`" is `statement(0, c)`; S0 is cut on 2 January and due on 24 January. *Both off* is what a program finds that takes the refund and the dispute off without looking at each other.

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

100,000 and 50,000 are bought on 1 January. The merchant promises on 5 January to return the 100,000, and nothing comes. The cardholder claims a credit of that day that is missing: `reason` 4, 100,000, `shown_on` 1. S0 asks for 150,000, and 100,000 count as paid.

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
