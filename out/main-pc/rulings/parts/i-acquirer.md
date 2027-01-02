## {N}. Which merchant's bank is owed a charge

*Register: D-435 to D-439, D-700 to D-704, D-860. Version 19, on its own branch (`cc/acq-text`), not joined. Not built. No money moves in this version: it keeps a position for each bank.*

**1. The question.** A charge arrives that names another shop than the one the purchase was approved for, or comes through a bank that is not the shop's. Which bank is owed the money?

**2. The smallest case.** By hand only. Shop 77 is approved for $100.00. A charge of $100.00 arrives that names shop 78, whose bank is another.

| Reading | Cardholder | Bank of shop 77 | Bank of shop 78, which sent the charge |
|---|---|---|---|
| the approved shop's bank is owed (ruled) | owes $100.00 | is owed $100.00 it never asked for | is owed nothing |
| the bank that presents is owed | owes $100.00 | nothing | is owed $100.00 |

A second case (D-860): a final charge of one cent from another shop takes the place of the true charge of $100.00, which then counts as a repeat and is lost; the cardholder pays $0.01.

**3. What was ruled.** Coordinator, on the author's advice, not seen by Julian: the approval is the one record of who was meant, so its bank is owed (D-700); a charge from the wrong bank is set aside until the right bank sends it (D-701); a refund from the wrong bank is credited all the same (D-702).

**4. What the documents say.** Rules 3.3, item 2: an issuer accepts and pays for transactions received from another customer of the network. TPR 2.18.1: each customer balances its clearing against the network's daily net settlement. TPR 2.20: a party enriched by an error repays the one that bore the loss. No passage speaks of a charge from a bank that is not the merchant's; the text says so itself.

**Judgement: not covered.** Rules 3.3 leans the other way: the issuer pays for what it received, which is the charge of the bank that presented it. The register expects that objection (D-860).

**5. Who bears it.** The merchant whose bank is not the one booked. No real money: positions only.

**6. Recommendation.** Book a charge to the bank that presented it, and let the wrong shop's charge be a matter between the banks (TPR 2.20). Confidence: medium. Cost: text only; version 19 is not joined.

**7. Asked of the specialist.** A clearing record names a different merchant from the authorization it matches. The issuer's settlement for it goes to: the bank that presented the record, or the bank of the authorized merchant?

