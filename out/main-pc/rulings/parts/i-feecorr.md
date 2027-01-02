## {N}. A payment booked late by the issuer's own delay, and the late fee that follows

*Register: D-006, D-017, D-020, D-460 to D-464, D-472, D-739 to D-743, D-819, D-846, D-871. Built in versions 2 and 3 (the fee stays); corrected in version 22, on its own branch (`cc/statement-text`), not joined.*

**1. The question.** A payment reaches the issuer on the due day and is booked after midnight. Is it late? If the issuer charged a late fee for it, must it give back the fee and the interest that followed, and does a fee that was given back or waived still make the next late fee the higher one?

**2. The smallest case.** Statement of $600.00, minimum $25.00, due 24 January. A payment of $25.00 carries the time 24 January 23:59:59 and stands in the input after the signal that closes the day.

| Reading | Late fee | Past-due mark |
|---|---|---|
| the place in the input is the receipt (ruled by Julian, built) | $25.00 | set, and never cleared |
| the time on the payment is the receipt | none | none |
| version 22: as built, and the issuer can send a correction | $25.00, given back with the interest it caused | cleared by the correction |

By hand only. No generated year has such a payment; only a hand-made or damaged input does.

From the register, not played by me: $1,000.00 paid in time but entered two days late left $7.33 of interest with the issuer under the correction rule as it was first written; the rule of D-739 gives back the exact amount, equal to the cent in 348 of 348 cases. A waived fee still makes the next fee $41.00 instead of $30.00; a corrected one does not (D-472, D-743).

**3. What was ruled.** Julian, 28 December: the place in the input decides, and a late fee is never waived or reversed (D-006, D-017). Coordinator, 30 December: version 22 brings a waiver and a correction after all (D-461), which overturns Julian's ruling; he was told he may veto and has not answered (D-742). Other readings: the time stamp decides; no correction at all.

**4. What the documents say.** Nothing in the network's documents. The rule is Regulation Z, 12 CFR 1026.10, not among the documents here. *As the project's text reads it* (`decisions/regulation-z-gaps.md`, items 4 and 5): a payment is credited as of the date of receipt; the cut-off may not be earlier than 5 p.m. on the due date; an issuer that credited late must give back the charge during the next billing cycle. Comment 52(b)(1)(ii)-1.i lets a waived fee count as a violation for the next one. *From memory, not from a document here, to be confirmed by the specialist:* this reading is right; a payment made on the issuer's web site counts as received when the cardholder authorizes it.

**Judgement: versions 2 to 21 contradict the regulation as the project's text reads it**, for a payment received in time and booked late. Version 22 agrees with it.

**5. Who bears it.** The cardholder: a fee of up to $30.00 or $41.00, the interest that follows, and a past-due mark, for the issuer's own delay. In a generated year it never happens.

**6. Recommendation.** Keep the built rule; a program that reads one input has no other clock. Keep version 22's correction, and ask Julian for his answer on the veto: without the correction the departure is permanent. I would not count a waived fee towards the higher repeat fee; the comment allows it, and the version's own reviewer says many issuers would not. Confidence: high. Cost: none for versions 1 to 5.

**7. Asked of the specialist.** After an issuer waives a late fee as a courtesy, is the next late payment within six cycles charged the first amount or the repeat amount: which is usual?

