# What the final version leaves out for good

Confirmed by Julian on 30 December 2026 with the plan (`PLAN.md`). An area that would need one of these says so and stops at it.

- A live listener: a run is a function of one finished file (ruled earlier, W3).
- Debit cards, ATM transactions and cash advances.
- More than one currency.
- Real card numbers.
- Installment plans.
- Annual fees and every other fee beyond the late fee.
- Closing an account.

## Proposed additions (coordinator, 30 December 2026; Julian has not confirmed them)

From the triage of the design backlog (`TRIAGE-DESIGN.md`, section 5, with the item numbers behind each line) and the first drafts. Until Julian confirms them they are recommendations; the final documents state each as left out.

1. The talk between card and terminal: authentication messages, offline approval, PIN and signature, magnetic stripe data.
2. Real cryptography: real keys, real chip values, authentication codes on messages.
3. Fraud detection: scores, blocks on ranges of cards, other stand-in providers, spotting a stolen card that is genuine.
4. Claims and defences against the merchant (12 CFR 1026.12(c)), which need a place, a distance or a talk with the merchant.
5. State law and days of courtesy.
6. Time zones and leap seconds.
7. Money between banks beyond the positions: interchange, real transfers, surcharges, cash back, currency differences in refunds.
8. Other charges and gifts: a minimum interest charge, rewards, goodwill credits.
9. Real data and conformance: real or foreign messages, certification, conformance to a message standard.
10. A card transaction counter (it catches only a copy that holds the key, and one request can disable the genuine chip for the run).
11. From the statement-completeness draft, if its review agrees: sellers' names, the address for billing errors, the credit-counselling number on a statement.
