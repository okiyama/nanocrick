## {N}. Chargebacks: time limits, the 30% tolerance, and who bears a lost exchange

*Register: D-484 to D-501, D-506, D-509, D-751 to D-764, D-770, D-877. Version 23, on its own branch (`cc/cb-text`), not joined. Not built; the last version but one.*

**1. The question.** The issuer sends a disputed or unauthorized charge back to the merchant's bank. Within how many days must it do so, how long has the other side to answer, what happens after the answer, and who bears the amount, the interest and the late fee when the exchange is lost or when the cardholder never complained?

**2. The smallest cases.** By hand only; the version is not on the line, and I did not run its own models.

(a) *A lost exchange.* $600.00 is charged. The cardholder complains; the issuer upholds the claim and credits $600.00 on 10 January, sends the chargeback on 11 January, and the merchant's bank answers with proof on 8 February.

| Reading | Cardholder | Issuer | Merchant's bank |
|---|---|---|---|
| one answer ends the exchange, the credit stays (ruled) | keeps $600.00 | bears $600.00 | is paid |
| the issuer takes the credit back | owes $600.00 again | nothing | is paid |
| a second round | keeps it, for now | open | open |

(b) *The tolerance.* A purchase approved for $400.00 is charged at $520.00. The card year lets up to 30% above the approval pass for every kind of purchase: the cardholder pays the $120.00 unless he complains himself. At $520.01 the whole $120.01 can be sent back.

(c) *No complaint.* The issuer contests a charge of $600.00 that had no approval. The cardholder is credited only when the exchange ends. At 24.99% the interest meanwhile is $12.32 for 30 days and $36.97 for 90; it stays with the cardholder, and so does a late fee of $25.00 that only this charge caused (D-494, D-495, D-760, D-761).

**3. What was ruled.** Author and coordinator, not seen by Julian: 60 days to send a chargeback and 30 days to answer, both called invented (D-498, D-499); silence loses (D-500); one answer ends it, no second round, no arbitration (D-501); the issuer decides the cardholder's claim first and charges back afterwards (D-497); a credit given after a dispute stays when the merchant's side wins (D-496, D-759); 30% tolerance for all purchases (D-489); charges on a purchase contested without a complaint stay (D-760, D-761).

**4. What the documents say.**
- Rules 6.2.3, "Cardholder Right of Dispute": within 60 calendar days of the cardholder's notice the issuer must submit a chargeback, if the dispute is not otherwise resolved and a right exists. It need not when the cardholder has already been reimbursed.
- The overview guide, §5: first chargeback, second presentment, pre-arbitration, arbitration, ruling, appeal. The only day counts it gives are 30 days for the acquirer's silence at pre-arbitration and 45 days for an appeal. It says each kind of chargeback has its own time frame and leaves the numbers to the Chargeback Guide, which is not here.
- TPR 3.3.1, United States Region: a tip may exceed the authorization by up to 30% only on named kinds of sale, and never after a final authorization.
- TPR 2.2.2: the issuer answers for a stand-in approval, so it cannot contest one for want of approval; the text agrees (D-490).
- *From memory, not from a document here, to be confirmed by the specialist:* first chargeback within 90 days for authorization grounds and 120 days for cardholder disputes and fraud; second presentment within 45 days.
- *Read in the regulation's text:* Regulation Z does not know chargebacks, but it binds the issuer towards the cardholder whatever the exchange brings. A dispute is resolved within two complete billing cycles and at most 90 days (12 CFR 1026.13(c)(2)). An issuer may correct the account for the time being (comment 13(c)-1), but once the time limit has passed it may not take back what it credited, "even if the creditor obtains evidence after the error resolution time period has passed" (comment 13(c)(2)-2). So a merchant's proof that arrives after the limit cannot lawfully be turned against a cardholder who was credited for a billing error; before the limit the text leaves the issuer free. Where the cardholder gave no notice, as in case (c), 1026.13 does not apply.

**Judgement: contradicts the documents in two places.** A claim that the issuer leaves undecided beyond day 60 breaks Rules 6.2.3 (the text says so itself, §15.1). The tolerance is applied to every purchase where TPR 3.3.1 names only some and excludes final authorizations; that costs the cardholder up to 30% above the approved amount, on any purchase. **Not covered:** the 60 and 30 days. What an issuer may do after a lost exchange is **covered by Regulation Z** for a cardholder who complained: after the time limit of 12 CFR 1026.13(c)(2) the credit stays (comment 13(c)(2)-2), which is what the card year rules.

**5. Who bears it.** (a) the issuer, $600.00. (b) the cardholder, up to 30% of the approved amount. (c) the cardholder: interest and a late fee on a charge nobody approved, unless staff return them.

**6. Recommendation.** Narrow the tolerance to what TPR 3.3.1 names, or drop it: as written a merchant can add 30% to any final authorization. Have the issuer send the chargeback by day 60 also while its own decision is open. Give back interest and the late fee on a charge that the issuer itself contested and won. Confidence: high on the first two, medium on the third. Cost: text only; version 23 is far from being built.

**7. Asked of the specialist.** The time limits in days for (1) a first chargeback on authorization grounds, (2) a first chargeback on a cardholder dispute, (3) the second presentment. And: after a second presentment that the issuer accepts, does a US issuer re-bill the cardholder it had credited: yes or no? (*Read in the regulation's text:* not after the time limit of 12 CFR 1026.13(c)(2), comment 13(c)(2)-2; the question that is left is what issuers do before it.)

