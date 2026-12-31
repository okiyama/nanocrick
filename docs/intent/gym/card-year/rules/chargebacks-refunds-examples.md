# rules — Worked Examples of a Chargeback Beside a Merchant Refund

Design: `chargebacks-design.md` §8 and §13. Lines: the last section of `chargebacks-specs.md`. **These examples wait for merchant refunds (rules version 9) to stand on one tree with version 23.** Both models of this area leave refunds out. The amounts were worked out by hand and are repeated by `gym/card-year/third-model/chargebacks/chargebacks_money.py`, which knows one purchase and no days; what a statement asks for is by hand alone.

**What the two need from each other**

- A refund is always credited in full. If refunds and standing credit are then more than was posted, the same step takes the surplus off the standing credit, as `REFUND.debit` (`CHARGEBACK-110`). The debit raises the balance again.
- What is left of a purchase is what was posted, less its refunds, less its standing credit (`CHARGEBACK-111`).
- A refund lowers a statement by its amount less its debit (`CHARGEBACK-112`).
- A dispute that ends credits at most what is left at that moment (`CHARGEBACK-113`).
- What the issuer holds beyond the standing credit goes back to the merchant's bank (`CHARGEBACK-114`, `CHARGEBACK-115`).

**The run of every example** is that of `chargebacks-examples.md` with a rate of 0. Purchases of 60,000 and of 40,000 are made on 1 January, so S0 is 100,000. Nothing is paid, and everything happens between the cut of 2 January and the due day, 24 January. *Balance* is what the account owes, *asked* what the due test asks for in full, *bank* what the issuer owes the merchant's bank for the purchase of 60,000, *issuer* what the issuer has lost on it so far. Amounts are cents.

## BR1: the issuer has credited, then the merchant refunds

| Event | Balance | Asked | Bank | Issuer |
|---|---|---|---|---|
| claim of 60,000 | 100,000 | 40,000 | 60,000 | 0 |
| upheld | 40,000 | 40,000 | 60,000 | 60,000 |
| refund of 60,000 | 40,000 | 40,000 | 0 | 0 |
| order for the dispute, 60,000: refused | 40,000 | 40,000 | 0 | 0 |

`60,000 + 60,000 − 60,000 = 60,000` are too much, so the refund has a debit of 60,000: the balance goes to −20,000 and back to 40,000 in one step. The statement is lowered by `60,000 − 60,000 = 0` for the refund, and by 60,000 for the dispute as before. The standing credit is 0, so the issuer has nothing to recover, and the order ends in state 7.

If the dispute had given back a late fee of 2,500 as well, that credit stays: the debit concerns the purchase alone.

## BR2: a refund while the exchange is open

| Event | Balance | Asked | Bank | Issuer |
|---|---|---|---|---|
| claim of 60,000, upheld | 40,000 | 40,000 | 60,000 | 60,000 |
| order for the dispute, 60,000 | 40,000 | 40,000 | 0 | 0 |
| refund of 60,000, debit 60,000 | 40,000 | 40,000 | −60,000 | −60,000 |
| *either* answer of 60,000 | 40,000 | 40,000 | 0 | 0 |
| *or* silence | 40,000 | 40,000 | 0 | 0 |

After the refund the merchant's bank has paid twice, by the chargeback and by the refund. An answer takes one of the two back. In silence the issuer keeps `min(60,000, 0) = 0` of what was given up, and 60,000 go back at the end.

## BR3: a refund of a part of what is contested

| Event | Balance | Asked | Bank | Issuer |
|---|---|---|---|---|
| order for want of approval, 60,000 | 100,000 | 40,000 | 0 | −60,000 |
| refund of 20,000 | 80,000 | 40,000 | −20,000 | −60,000 |
| silence | 40,000 | 40,000 | 0 | 0 |

On a due day between the second and the third row S0 is lower by 20,000 for the refund and by `min(60,000, 60,000 − 20,000) = 40,000` for the open exchange. Taking off 60,000 beside the refund would ask for 20,000 of the 40,000 that nobody questions. In silence `min(60,000, 40,000) = 40,000` are credited and 20,000 go back.

## BR4: a refund after a part was given up

An order for want of approval of 60,000 is answered for 25,000, so 35,000 are credited and 25,000 are left. Then the merchant refunds:

| Refund | Debit | Balance | Bank | Issuer |
|---|---|---|---|---|
| none | — | 65,000 | 25,000 | 0 |
| 25,000 | 0 | 40,000 | 0 | 0 |
| 25,001 | 1 | 40,000 | 0 | 0 |
| 60,000 | 35,000 | 40,000 | 0 | 0 |

In the third row the refund is a cent above what is left. The standing credit falls to 34,999, and one cent of what the issuer held goes back: `25,000 − 25,001 + 1 = 0`.

## BR5: the refund comes while a claim is open

| Event | Balance | Asked | Bank | Issuer |
|---|---|---|---|---|
| claim of 60,000 | 100,000 | 40,000 | 60,000 | 0 |
| refund of 60,000 | 40,000 | 40,000 | 0 | 0 |
| upheld | 40,000 | 40,000 | 0 | 0 |

Nothing is left when the dispute ends, so 0 are credited. A dispute that credits what it found would leave −20,000: the cardholder would have 120,000 for a purchase of 60,000.

## BR6: contested, disputed and refunded at once

| Event | Balance | Asked | Bank | Issuer |
|---|---|---|---|---|
| order for want of approval, 60,000 | 100,000 | 40,000 | 0 | −60,000 |
| claim of 60,000 | 100,000 | 40,000 | 0 | −60,000 |
| refund of 20,000 | 80,000 | 40,000 | −20,000 | −60,000 |
| upheld: 40,000 are left | 40,000 | 40,000 | −20,000 | −20,000 |
| silence: 0 credited, 20,000 go back | 40,000 | 40,000 | 0 | 0 |

## BR7: a credit for a part, and a refund that may be meant for another part

The dispute was about 30,000 of the 60,000 and is upheld. Then the merchant refunds:

| Refund | Debit | The cardholder has back |
|---|---|---|
| 30,000 | 0 | 60,000 |
| 40,000 | 10,000 | 60,000 |
| 60,000 | 30,000 | 60,000 |

The first refund may give back the same 30,000 that the issuer credited, or other goods of the same purchase. No record says which. Only what is above the posting is taken back, in the cardholder's favour.

## BR8: a refund before the order

The purchase of 60,000 was never requested, and 20,000 are refunded. An order for want of approval of 40,001 ends in state 7, and one of 40,000 is applied: `60,000 − 20,000 = 40,000` are still to be had (`CHARGEBACK-111`).

## BR9: everything in the running cycle

The purchase of 60,000 is made on 10 January and contested on 11 January. With `ANSWER_DAYS = 7` the exchange ends in silence on 18 January, and all of the credit is new. A refund of 60,000 on 20 January has a debit of 60,000. The credit takes 60,000 off the sum of the cycle's purchases from 18 January on, and the refund takes off `60,000 − 60,000 = 0`. A program that forgets the debit there subtracts another 60,000 a day, which other purchases of the cycle would lose from their interest.

## BR10: no way back for the refund

The merchant's bank asks a refund back that it sent by mistake. In BR1, BR2, BR6 and the last three rows of BR4 the refund has a debit, or its purchase has an ended exchange, and the request is refused (`CHARGEBACK-117`). The credits of the cardholder have been set by the refund. Taking it back would charge the cardholder for a purchase that the issuer had credited.
