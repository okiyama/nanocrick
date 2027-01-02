## {N}. A charge that arrives when no hold covers it any more

*Register: D-031, D-012, D-087, D-303, D-596, D-614, D-615, D-880, D-882. Call 38. Built in version 4; it becomes cash in version 14; the remedy is planned for version 23.*

**1. The question.** A merchant presents a charge after the authorization has expired, after the merchant itself reversed the authorization, for more than was authorized, or with no authorization at all. Must the issuer post it to the cardholder in full, also above the credit limit? And when the account cannot carry it, who bears the amount: issuer, cardholder or the merchant's bank?

**2. The smallest case.** Credit limit $500.00, nothing owed.

| Day | What happens | Owed | Held | Available |
|---|---|---|---|---|
| 1 Jan | purchase A of $500.00 is approved | 0.00 | 500.00 | 0.00 |
| 9 Jan, 00:00 | the hold of A has stood seven days and ends; A was never charged | 0.00 | 0.00 | 500.00 |
| 9 Jan | purchase B of $500.00 is approved and charged | 500.00 | 0.00 | 0.00 |
| 10 Jan | the merchant of A charges $500.00 after all | **1,000.00** | 0.00 | **−500.00** |

| Reading | Cardholder owes | Issuer | Merchant of A |
|---|---|---|---|
| posted in full (the card year, since version 4) | 1,000.00 | carries $500.00 above the limit; loses it if the cardholder cannot pay | is paid |
| the issuer may return a charge that no live authorization covers | 500.00 | nothing | bears $500.00 |

*Played (case A1): {A1}.*

With a payout of a credit balance in between, the same hole pays out cash. A cardholder pays $1,500.00 in advance for a stay; the hotel's approval of $1,500.00 ends after seven days; the cardholder asks for the credit back and gets $1,500.00; on the fifteenth day the hotel charges. The cardholder now holds $1,500.00 and owes $1,500.00 on a limit of $1,000.00. The register says "1,525.00 owed": that is the $1,500.00 plus a late fee of $25.00 when the next minimum is missed. *Played (case A2): {A2}.* The register's larger figures are bounds for a cardholder who works at it: $50,000.00 owed after one payout (example CB16), $2,296,000.00 on one account in a year when holds run out, $52,224,000.00 when a merchant helps by reversing each hold. I checked their arithmetic by hand (46 × 51,000.00 − 50,000.00 and 1,024 × 51,000.00) and did not play them.

**3. What was ruled.** Version 4 (Julian, D-031): the charge is posted in full and marked. Version 7 (Julian, D-087): the same for a part that comes after the part marked final. Version 13 (coordinator, D-303): the same for a charge that differs from a final authorization. Call 38 (coordinator, 31 December, not seen by Julian): the hole stays; its owner is the chargebacks text of version 23; nothing is designed until Julian has seen it. The other readings: refuse the charge; post it and give the issuer a right to charge it back; keep the hold alive as long as a charge can still come.

**4. What the documents say.**
- TPR 3.15.1, "Transaction Presentment Time Frames": the merchant's bank has 7 calendar days from the approval of a final authorization and 30 from a preauthorization. The same rule says that the issuer must accept a charge presented later if the account is in good standing or the charge can otherwise be honoured and posted.
- TPR 2.8, "Message Reason Code 4808 Chargeback Protection Period": after the same 7 or 30 days the issuer must release the hold, and the approved amount counts as zero. The rule names the issuer's remedy, a chargeback called "expired chargeback protection period". Its conditions are in the Chargeback Guide, which is not among the documents.
- TPR 2.7 and US 3.3.1: a final authorization must be charged for its exact amount; only a tip may be added on some card-present sales, up to 30% in the United States. These bind the merchant. No passage lets the issuer refuse the posting.
- Rules 3.3, item 2: an issuer accepts and pays for transactions made with its cards.
- *Read in the regulation's text:* Regulation Z does not forbid the posting. An issuer "may pay any over-the-limit transaction" as long as it charges no fee for doing so without the cardholder's consent (12 CFR 1026.56(b)(2)); it may debit the account for the amount and charge interest on it (comment 56(b)(2)-2). The card year charges no such fee. The comment's own example is a fuel pump that asks for a hold of $1 and charges $50 (comment 56(b)(2)-1.ii). The regulation sets no life for a hold.
- The chargebacks text of the card year (version 23, §5, on its own branch) already gives the issuer a right to contest a charge for want of an approval, on four grounds: no approval at all; more than 30% above the approval; late, but only when the account is past due *and* the amount does not fit into its available credit; and a part after the final part. On an account that has missed no payment a late charge cannot be contested. The text takes this from 3.15.1, which has the issuer accept a late charge when the account is in good standing or the charge can be posted. What "in good standing" means the text decides itself: the last minimum was not missed. For the case above it says the published rule has the issuer accept the charge, and leaves the prevention to the credit-balance rules. The credit-balance text (§9) says the charge is where it has to be closed. The two texts point at each other.

**Judgement: the posting agrees with the documents. The missing remedy is not covered**: the conditions of the authorization-related chargeback are in a document that is not here. *From memory, not from a document here, to be confirmed by the specialist:* the Chargeback Guide lets an issuer charge back a late presentment only when the account is permanently closed, and a charge without a valid authorization under "required authorization not obtained"; a full reversal followed by a charge would fall under the second.

**5. Who bears it.** The cardholder owes the whole charge. The issuer bears the part above the limit if the cardholder does not pay: $500.00 in the smallest case. In the payout case the cardholder has the cash, so the loss is the issuer's only with a cardholder who cannot pay. How often: in a generated year, never. The generator charges a purchase one to five days after it (setting `clearing_lag_weights` of the world text), and a hold lives seven. Ten approved purchases in 1,000 are never charged. So, as far as I read the world text, only a hand-made or damaged input has a charge after its hold. I did not check the later parts of a purchase charged in parts, nor estimates, and I counted no drawn year.

**6. Recommendation.** Keep "posted in full"; it is what 3.15.1 asks for an account in good standing. Confidence: high. Do not write a new rule for the hole before the specialist has answered: on the documents here the issuer has no remedy on an account in good standing, and the protection would then have to be a longer hold or a payout that waits, both of which cost the cardholder (item {payout}). Confidence: medium. Cost: nothing in versions 1 to 5 changes; version 23 is text only. Refusing the charge instead would change version 4, which is built, and every version above it.

**7. Asked of the specialist.** When may a US issuer charge back a presentment whose authorization had expired or had been fully reversed: (a) never, the issuer bears it; (b) only when the account is closed or not in good standing; (c) whenever no valid authorization covers it? And within how many days of the posting?

