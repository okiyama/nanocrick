## {N}. A payment comes back on an account that has a dispute

*Register: D-910, D-911, D-938, D-941, D-942, D-944 to D-947. Calls 40, 41 and 42. Versions 11 and 15 together. Not built. The reader of 1 January found this part not ready to build; the corrections of call 42 are on the line since (commit `7d935085`, which I read), and a second reader is at work.*

**1. The question.** A cardholder disputes a charge and is credited, with the interest the charge had caused. A payment of his then comes back. Does he end where the same account would have ended had the payment never been sent, in interest and in late fee?

**2. The smallest case.** 36.5% a year, no late fee. $1,000.00 bought on 1 January, nothing paid. Statement of 1 February: $1,031.00. On 5 February the cardholder disputes $600.00 of the purchase. He pays $800.00 on 10 February. On 20 February the dispute is decided for him: $600.00 is credited, and $18.60 of interest with it. The account is $387.60 in credit, and the cycle's interest so far falls to nothing (case D3a).

Now add a payment of $10.00 on 11 February that comes back on 25 February (case D3b). By the ruling the account should end as in D3a. It does not. When the payment comes back, the program forms the cycle's interest again from each day's balance: 329,920 cent-days, **$3.29**. The account without the payment owes nothing for that cycle, because there the dispute's credit had set the cycle's sum to nothing. This is the stated exception, requirement line `PAY-219`.

By hand I reproduce the register's figures for this case: 1,055,800 cent-days on 20 February, 329,920 after the return, a balance of $387.60 in credit. *Played: {D3}.*

The price over drawn runs: call 42 gives $0.60 in its own smallest case (example PB18) and $1.40 in the worst run then drawn (D-942). The joining agent's later report gives **$7.61**, at seed 202080 (`call-42/REPORT.md`, section 4). *My run of that seed: {S202080}.*

**3. What was ruled.** Coordinator, 1 January, not seen by Julian. Call 40: the interest is that of the same account without the payment; disputed money bears no interest while the dispute is open (D-910); a late fee that a dispute had given back is charged again when the payment that had met the minimum comes back, as an exception to one fee a cycle (D-911). Calls 41 and 42: two kinds of case in which that equality fails are written as stated exceptions with a value, and not cured (D-941, D-942). Other readings: keep returns away from accounts with a dispute; change version 11 so that the equality holds everywhere, against the cardholder by the same cents.

**4. What the documents say.** Nothing in the network's documents. *Read in the regulation's text:* 12 CFR 1026.13(e)(1) has the issuer credit the disputed amount "and related finance or other charges"; 1026.54(b)(2) frees an adjustment of interest after a returned payment from the limits of that section; a late fee for a minimum that a returned payment had met is allowed, once (comment 52(b)(2)(ii)-1.vii). Neither section speaks of a dispute and a returned payment together.

**Judgement: not covered.** The amounts are cents to a few dollars; the weight is that the rule is hard to state and the reader found it not ready.

**5. Who bears it.** The cardholder, $3.29 in the smallest case and up to $7.61 in a drawn run, against the account that never sent the payment. How often: the report counts 14 such runs in 9,000 drawn without a late fee.

**6. Recommendation.** Keep the equality as the rule and the exceptions as named limits in the owner's list, with $7.61 and not $1.40 as the price. The five corrections of D-944 are on the line at the commit I read; one of the errors had charged $20.21 of interest that was not owed on a return of $10.00. Build versions 11 and 15 only after the second reader has judged them. Confidence: medium. Cost: text and both models.

**7. Asked of the specialist.** Does an issuer's system judge a dispute credit again when a payment of the same account is later returned: yes or no?

