# rules — Worked Examples of a Dispute Beside a Merchant Refund

Design: `disputes-design.md` §13. **These examples wait for merchant refunds (rules version 9) to stand on one tree with version 11.** The rules of refunds are not on this tree. The examples show what the lines of disputes have to say when both are there. No requirement line cites this file, no program gives these values yet, and they were worked out by hand.

**What the two need from each other.** A refund is the merchant's money, a credit after a dispute the issuer's. Both can concern one purchase.

- **T1, the common bound.** What is left of an approval (`DISP-048`) is what was posted, less the credited refunds that name it, less the terms of its disputes.
- **T2, once off a statement.** The old part of a refund comes off what a statement asks for, as version 9 says. Of the amounts in dispute on the same approval only so much comes off as well as was posted to it by that statement and not refunded.
- **T3, the credit.** A dispute that ends credits at most what T1 leaves for it at that moment. State 2 or 5 then stands beside a `credited` below `disputed`, which `DISP-119` forbids while no refund exists.
- **T4, the charges.** The kept book leaves out the whole amount that was found wrong, also the part that the merchant has returned meanwhile: 1026.13(e)(1) asks for the charges on the disputed amount, whoever returned it.
- **T5, a purchase of the running cycle.** The sum of a free cycle takes a new purchase off once, for the refund first and for the dispute only as far as something remains.
- **T6, a refund after the credit** is credited in full, as every refund is. The account then has the money twice. Comment 13(c)(2)-2 lets an issuer take its credit back when the merchant has credited the same error. `DISP-065` does not allow it yet; which of the two a year with both versions does is to be decided with them.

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

As RD1, but only 30,000 of the 100,000 are claimed, and 40,000 come back. `100,000 − 40,000 = 60,000` are still charged, more than the claim, so all of it comes off: S0 asks for `150,000 − 40,000 − 30,000 = 80,000`. The refund may have been meant for what is in dispute. No record says so, and the reading is the one in the cardholder's favour. Upheld for 30,000, the dispute credits 30,000.

## RD4: the refund comes first

100,000 are bought on 1 January and returned on 3 January. The claim of 5 January finds nothing left and ends in state 11. If 40,000 were returned, the dispute is opened for `100,000 − 40,000 = 60,000`.

## RD5: the refund comes after the credit

As RD1, but the dispute is upheld on 8 January and the refund comes on 10 January.

| | Balance |
|---|---|
| after the credit | `150,000 − 100,000 = 50,000` |
| after the refund | `50,000 − 100,000 = −50,000` |
| if the issuer takes its credit back | 50,000 |

The purchase of 50,000 is owed, and the account is 50,000 in credit. T1 says that 200,000 came back for a posting of 100,000, so the case is visible in the table (T6).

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
