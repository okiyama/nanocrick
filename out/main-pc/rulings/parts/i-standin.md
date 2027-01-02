## {N}. What the network may approve for a silent issuer, and whose loss it is

*Register: D-064, D-066, D-067, D-068, D-070, D-074, D-079, D-228, D-394 to D-399, D-407, D-711, D-863. Version 6, the next to be built; changed in version 17; meets the fraud limits in version 20.*

**1. The question.** When the issuer does not answer in time, the network approves in its place, within limits, without knowing whether the account is open or has credit left. Which limits may a US credit card issuer set, and does the issuer bear every such approval, also on an account with no credit and also for a purchase where only the card number was typed?

**2. The smallest case.** Credit limit $100.00, and $100.00 is owed, so nothing is available. The issuer is silent. A purchase of $200.00 is approved by the network, reported to the issuer and charged.

| Reading | Cardholder owes | Available | Issuer | Merchant |
|---|---|---|---|---|
| the network's approval stands (the card year) | 300.00 | −200.00 | carries $200.00 above the limit | is paid |
| the network would have seen the account and refused | 100.00 | 0.00 | nothing | loses the sale |

*Played (case A4): {A4}.*

The card year's limits are invented: at most $200.00 for one approval, $500.00 and five approvals for one account in one day (version 6); from version 17, $500.00 on the first day of a silence and $750.00 in all by its fourth day, then a new count. So one account can be taken at most $500.00 above its limit in a day. The register's largest figure is $25,499.90 in one cycle of 31 days for a thief who only types a stolen card number: $9,999.90 that the fraud limits of version 20 allow, plus $500.00 a day on 31 days that stand-in approves outside those limits (D-711, D-863). The sum is right by hand: 9,999.90 + 31 × 500.00. I did not play it. It needs an issuer that answers one request in time on each of the 31 days and is late for the thief's; with an issuer silent throughout, version 17 allows $750.00 in four days, which makes it smaller.

**3. What was ruled.** Julian (28 to 30 December): the network decides from its own counters alone (D-066); a lost report is never repaired (D-067); the limits above (D-068). Coordinator, not seen by Julian: the limits add up over a silence of up to four days (D-394, D-398); stand-in stays outside the fraud limits (D-711), and an approval that the issuer gives too late uses none of them either (D-863). Other readings: the network sees a copy of the account; limits per day without adding up; stand-in counts towards the fraud limits.

**4. What the documents say.**
- TPR 2.2.2, "Stand-In Processing Service": the issuer is liable for every transaction the service authorizes. The Switch Rules 5.4.2 add a condition: provided the network applied the stand-in parameters correctly.
- TPR 2.2.2, United States Region: a credit card issuer must use the service, and its parameters must be at or above the network's default limits. The default figures are not printed; the rule names forms 041f and 041g. Only debit floors are printed: $50 to $200 over four days for a standard US debit card.
- TPR 2.2.2 also requires that stand-in checks the card's verification codes, the authentication value of an online purchase and the chip cryptogram.
- The documents do not say whether stand-in knows an account's balance or status. *From memory, not from a document here, to be confirmed:* the network keeps a file of blocked accounts that stand-in consults, and does not know the available credit.

**Judgement: agrees with the documents** on who is liable and on approving without sight of the balance. **Not covered:** whether $200.00, $500.00 and $750.00 are lawful for a US credit card, since an issuer may not go below defaults that are not printed. The reviewer of version 17 thought them probably too low. The part of the TPR that holds for all regions calls the limits "daily"; adding them up over four days is borrowed from the debit tables (D-394 records this as a departure).

**5. Who bears it.** The issuer, for everything above the limit and for all of it when the card was stolen: the cardholder is not liable for unauthorized use (Rules 6.3). Worst case $500.00 a day for an account. How often: by the generator's defaults 10 requests in 1,000 are answered too slowly, and a silence of an issuer begins on 100 days in 1,000; 50 reports in 1,000 never arrive. How many of those approvals meet an account without credit, I did not count.

**6. Recommendation.** Keep the rule. Ask for the real default figures before version 6 is built: they are run settings, so changing them later costs no rule, but every worked example and test value of versions 6 and 17 uses them. Count stand-in approvals towards the fraud limits of version 20 once the issuer has been told of them; that is the reading the register itself calls the one a specialist would expect. Confidence: high on liability, low on the figures. Cost: settings now; one rule in version 20, which is text only.

**7. Asked of the specialist.** What are the network's default stand-in limits for a US consumer credit program: the amount for one approval and the amount and count for a day, and do they add up over several days? A number for each.

