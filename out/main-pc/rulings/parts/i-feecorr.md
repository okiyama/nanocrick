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

**4. What the documents say.** Nothing in the network's documents. The rule is Regulation Z, 12 CFR 1026.10. *Read in the regulation's text:* a payment is credited "as of the date of receipt, except when a delay in crediting does not result in a finance or other charge" (1026.10(a)). The date of receipt is the date the payment reaches the issuer (comment 10(a)-2); a payment made on the issuer's web site is received on the date the cardholder authorizes it, or on the next business day when the instruction comes after 5 p.m. or a later cut-off the issuer has set (comment 10(a)-2.iv). A cut-off may not be earlier than 5 p.m. on the due date at the place the issuer names for payments (1026.10(b)(2)(ii)). An issuer that failed to credit in time "shall adjust the consumer's account so that the charges imposed are credited to the consumer's account during the next billing cycle" (1026.10(c)). Comment 52(b)(1)(ii)-1.i: a fee "has been imposed" for the repeat amount "even if the card issuer waives or rebates all or part of the fee"; the repeat amount needs an earlier violation, so a fee corrected because the payment was in time does not count. The gaps page (`decisions/regulation-z-gaps.md`, items 1, 4 and 5) reads all of this rightly.

**Judgement: versions 2 to 21 contradict the regulation's text** (12 CFR 1026.10(a) and (c)), for a payment received in time and booked late. The card year calls a payment received where it stands in the input; the regulation's date of receipt is the day the payment reached the issuer, a fact outside the input. So the contradiction exists exactly where the time on the payment is true and its place is not. Version 22 agrees with the text.

**5. Who bears it.** The cardholder: a fee of up to $30.00 or $41.00, the interest that follows, and a past-due mark, for the issuer's own delay. In a generated year it never happens.

**6. Recommendation.** Keep the built rule; a program that reads one input has no other clock. Keep version 22's correction, and ask Julian for his answer on the veto: without the correction the departure is permanent. I would not count a waived fee towards the higher repeat fee; the comment allows it, and the version's own reviewer says many issuers would not. Confidence: high. Cost: none for versions 1 to 5.

**7. Asked of the specialist.** After an issuer waives a late fee as a courtesy, is the next late payment within six cycles charged the first amount or the repeat amount: which is usual?

