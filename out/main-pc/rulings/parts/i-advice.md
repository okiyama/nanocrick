## {N}. A first part of a charge arrives before the network's report of its own approval

*Register: D-525, D-093, D-074. Call of 30 December (`7-RULING-NEEDED.md`). Version 7, with stand-in from version 6. Not built.*

**1. The question.** The network approved $300.00 for a silent issuer. Before its report reaches the issuer, the merchant charges a first part of $120.00 and says more will follow. The issuer posts the part with no authorization on file. When the report then arrives, does the issuer hold the remaining $180.00?

**2. The smallest case.** Credit limit $500.00, nothing owed. The figures are the register's; they need the limit for one network approval set to $300.00, above the card year's default of $200.00.

| Step | Reading A (ruled): the part ends the approval | Reading B: the rest stays held |
|---|---|---|
| network approves $300.00; first part $120.00 posted | owed 120.00, held 0.00 | owed 120.00, held 0.00 |
| the report arrives | nothing | held 180.00 |
| a new purchase of $380.00 is asked | approved: $380.00 is available | refused: $200.00 is available |
| the second part of $180.00 is charged | owed 300.00, held 380.00: **$180.00 above the limit** | owed 300.00, held 0.00 |

*Played (case A3): {A3}.*

**3. What was ruled.** Reading A, by the coordinator on 30 December, not seen by Julian, with B recorded as the other reading. If the merchant cancels the approval before the report has arrived, the cancellation waits for the report. A third reading, that the part waits for the report, was rejected.

**4. What the documents say.** TPR 2.10.1.1 (clearing in parts): on matching a part to an authorization the issuer adjusts the hold by its own standard practice, and for a part that is not the last it is advised to release the hold by the amount of that part, so the rest stays held. TPR 2.2.2: the issuer is liable for the stand-in approval either way. Nothing is said of a part that arrives before the issuer knows of the approval, and nothing of how the issuer is told.

**Judgement: not covered.** The nearest rule, the advice to keep the rest held, leans to B.

**5. Who bears it.** The issuer: $180.00 above the limit in the case, at most the rest of one stand-in approval (with the default limit, $200.00 less one cent). It needs three things at once: a silent issuer, a charge in parts (100 approved purchases in 1,000 by the generator's defaults), and a part that overtakes the report. The register says no generated set has all three; the reader of version 7's join found that the test sets of version 7 have no silent issuer at all.

**6. Recommendation.** Reading B, before version 7 is built. An issuer that learns of an approval of $300.00 and has seen $120.00 of it charged knows that $180.00 may still come. Confidence: medium; what issuers' systems do here is practice, not rule. Cost now: one rule, two examples and both models. Cost after version 7 is built: the same, and a new version number.

**7. Asked of the specialist.** An issuer posts a first partial clearing with no authorization on file and then receives the stand-in advice for the whole amount. Does it place a hold for the rest: yes or no?

