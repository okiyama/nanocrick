# rules — Worked Examples of a Chargeback in the Positions of the Banks

Design: `chargebacks-design.md` §10. Lines: `CHARGEBACK-114` to `CHARGEBACK-116`. **These examples wait for acquirers (rules version 19) and merchant refunds (version 9) to stand on one tree with version 23.** They use of those rules: a PARTY slot for each bank with `position` and `day_net`, positive when the bank is owed money; a posting of `d` as `−d` for the issuer and `+d` for the bank in `APPROVAL.acquirer`; a refund the other way, on the bank of the merchant that the refund names; and the close of the banks' days as the last act of a step. They were worked out by hand, and `gym/card-year/third-model/chargebacks/chargebacks_prose.py` repeats them.

**The run of every example** is that of `chargebacks-examples.md` with a rate of 0 and `Q = 3`. Account 0 belongs to issuer 1. The bank of merchant `m` is `1 + (m mod 3)`: merchant 77 has bank 3, and merchant 78 has bank 1. The unassigned bank has the number 4. On 1 January account 0 buys for 60,000 at merchant 77 and for 40,000 at merchant 78. Banks that are not named stay at 0. Amounts are cents.

## BQ1: an order and a partial answer

The purchase of 60,000 is disputed and upheld.

| Event | Issuer 1 | Bank 1 | Bank 3 | Sum |
|---|---|---|---|---|
| both are posted | −100,000 | 40,000 | 60,000 | 0 |
| claim, upheld for 60,000 | −100,000 | 40,000 | 60,000 | 0 |
| order of 60,000 | −40,000 | 40,000 | 0 | 0 |
| answer of 25,000 | −65,000 | 40,000 | 25,000 | 0 |

A dispute moves no bank: its credit is between the issuer and the cardholder. The account owes 40,000, and the issuer owes 65,000 for it. The difference, 25,000, is what the answer cost the issuer.

By the sum of `CHARGEBACK-114`: `60,000 − 0 − min(35,000, 60,000) = 25,000` for the first purchase and 40,000 for the second.

## BQ2: a purchase that nobody requested

Merchant 77 claims the 60,000 without a request. No record says which merchant was meant, so the unassigned bank is owed the money.

| Event | Issuer 1 | Bank 1 | Bank 3 | Bank 4 | Sum |
|---|---|---|---|---|---|
| both are posted | −100,000 | 40,000 | 0 | 60,000 | 0 |
| order for want of approval, 60,000 | −40,000 | 40,000 | 0 | 0 | 0 |
| silence | −40,000 | 40,000 | 0 | 0 | 0 |

A program that takes the money from the bank of the merchant that sent the claim leaves bank 3 at −60,000 and bank 4 at 60,000. The sum is 0 all the same, so only the sum for each bank finds it (`CHARGEBACK-116`).

## BQ3: the net of a day

As RB4, but with the 40,000 beside it. The order is sent on 5 January, and the exchange ends on 4 February.

| Behind the step of | `last_day` | Issuer 1 `last_net` | Bank 4 `last_net` |
|---|---|---|---|
| 2 January | 1 January | −100,000 | 60,000 |
| 6 January | 5 January | 60,000 | −60,000 |
| 5 February | 4 February | 0 | 0 |

If an answer of 60,000 comes on 4 February instead, the last row has −60,000 and 60,000: the step takes the answer first and closes the banks' day last.

## BQ4: a surplus goes back on the day the exchange ends

A purchase of 60,000 at merchant 77 is claimed after its request was declined. It is contested for 60,000 on 5 January, and merchant 77 refunds 20,000 on 10 January.

| Event | Issuer 1 | Bank 1 | Bank 3 | Sum |
|---|---|---|---|---|
| both are posted | −100,000 | 40,000 | 60,000 | 0 |
| order for want of approval, 60,000 | −40,000 | 40,000 | 0 | 0 |
| refund of 20,000 | −20,000 | 40,000 | −20,000 | 0 |
| silence on 4 February | −40,000 | 40,000 | 0 | 0 |

The refund moves the 20,000 by the rules of acquirers. At the end 60,000 are given up and 40,000 credited, so 20,000 go back. They belong to 4 February: behind the step of 5 February `last_net` is −20,000 for the issuer and 20,000 for bank 3.

## BQ5: the refund comes from another merchant's bank

The 60,000 at merchant 77 are disputed, upheld and charged back. Then merchant 78 refunds 60,000 and names that purchase.

| Event | Issuer 1 | Bank 1 | Bank 3 | Sum |
|---|---|---|---|---|
| both are posted | −100,000 | 40,000 | 60,000 | 0 |
| order of 60,000 | −40,000 | 40,000 | 0 | 0 |
| refund of 60,000 from merchant 78, debit 60,000 | 20,000 | −20,000 | 0 | 0 |
| silence | −40,000 | −20,000 | 60,000 | 0 |

The refund is booked to the bank of its own merchant, and what goes back goes to the bank of the purchase. Merchant 77 has sold and is paid, and merchant 78 has paid the refund. The issuer owes 40,000 and is owed 40,000 by the account.
