## {N}. A credit balance that the cardholder asks for is paid only in part

*Register: D-003, D-314, D-317, D-319 to D-321, D-358, D-613, D-616, D-622, D-624, D-639, D-781, D-832, D-834, D-837, D-842, D-884 to D-886, D-914, D-917, D-918. Calls 39 and 40. Version 14, with additions in versions 15, 17 and 24. Not built.*

**1. The question.** The issuer owes the cardholder money, and the cardholder asks for it in writing. May the issuer keep part of it back because (a) approved purchases that are not yet charged would take the account above its limit, (b) part of the credit comes from a payment that could still be returned, (c) the network may have approved purchases that the issuer has not heard of, or (d) the limit has been cut since? And may it pay the balance of the fifth day and ignore a credit that arrives before the seventh business day?

**2. The smallest case.** Credit limit $1,000.00. The cardholder has paid $500.00 too much, so the balance is $500.00 in credit. A purchase of $1,400.00 is approved and not yet charged. The cardholder asks for the credit.

| Reading | Paid out | Then the $1,400.00 is charged | Who carries what |
|---|---|---|---|
| keep back what the approved purchase claims beyond the limit (ruled) | 100.00 | owed 1,000.00, at the limit | the cardholder waits for $400.00 until the purchase is charged or its hold ends |
| pay the whole credit | 500.00 | owed 1,400.00, $400.00 above the limit | the issuer carries $400.00 above the limit |
| keep back every approved amount | 0.00 | owed 900.00 | the cardholder waits for all of it |

*Played (case P1, the same in the model's amounts): {P1}.*

The other three kept-back parts, in the register's own cases, which I did not play. (b) Version 15: $999,999.99 is paid into an account with a limit of $500.00 that owes nothing; $500.00 can be paid out, and the rest waits 60 days. (c) Version 17: limit $100.00, credit $300.00, a network approval of $200.00 not yet reported; $200.00 is kept back. (d) Version 24, after a cut of the limit: in case L24 nothing is paid of a credit of $500.00; in case L22, after a cut to zero, $1,000.00 is paid and later owed. These two are on a branch that is not joined, and no model of mine ran them.

**3. What was ruled.** The coordinator took each of these, on the reviewers' advice; Julian has seen none. Payout five calendar days after the request (D-319). Kept back: (a) D-317, (b) D-358 and D-639, (c) D-914, call 40, (d) D-884, with the formula of D-885. A credit that arrives after the pay day needs a new request (D-616). An account that is not open is not paid (D-624). The rejected readings were "pay all" and "pay nothing while anything is open".

**4. What the documents say.** The network's documents say nothing about credit balances. The rule is Regulation Z, 12 CFR 1026.11(a), which is not among the documents here. *As the project's text reads it* (credit-balance design §12, from the government's online edition): the issuer refunds any part of the remaining credit balance within seven business days of a written request; comment 11(a)-2 lets it take account of purchases and other debits that come in before the refund has to be made. The text itself says that an approved purchase not yet charged is not such a debit, and lists (a), the late credit and the unopened account as departures in its §12.1. *From memory, not from a document here, to be confirmed by the specialist:* that reading is right; I know of no exception in 1026.11 for pending authorizations, for uncollected payments or for a changed limit.

**Judgement: contradicts the regulation as the project's own text reads it**, in all four kept-back parts and in the late credit. It is a knowing departure, made to close a way of drawing cash twice.

**5. Who bears it.** Under the ruling the cardholder waits for money that is his: $400.00 for up to seven days in the smallest case, 30 days where the approval is a hotel's estimate (up to 90 if the hotel extends it), 60 days for an overpayment. Under the regulation's words the issuer carries the same amount above the limit until the cardholder pays it. The large figures (a credit of $50,000.00 leaving twice) come from the hole of item {nohold}, not from this rule. How often: by the generator's defaults 200 statements in credit in 1,000 are answered with a request; the register counts that in 1,000 generated streams the rule of D-885 paid 21 requests $1,418.61 less and 30 requests $3,187.06 more than the rule before it.

**6. Recommendation.** Ask the specialist before version 14 is built whether a pending authorization may delay a refund at all. If it may not, (a), (c) and (d) fall together, and the protection has to come from item {nohold} alone. For (b) I would keep the hold on uncollected money, which is ordinary practice, but give it a source. Confidence that the ruling departs from the regulation: high. Confidence about what a regulator would accept: low. Cost to reverse: text and models only; after version 14 is built, one term in one formula and its examples.

**7. Asked of the specialist.** After a written request, may a US issuer hold back part of a credit balance for (a) authorizations not yet posted, (b) a payment not yet collected: yes or no for each, and for (b) for how many days?

