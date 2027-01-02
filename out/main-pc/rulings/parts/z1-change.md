# Rulings I would change

Proposals only. Each is argued in its item; nothing here is decided.

| # | Ruling | Proposal | Item |
|---|---|---|---|
| 1 | D-525: a first part that overtakes the network's report ends the approval | hold the rest when the report arrives (reading B), before version 7 is built | {advice} |
| 2 | D-632, D-840: a statement paid in full and in time bears interest when an earlier payment comes back | the kinder reading; it need not turn together with version 8's rule | {returned} |
| 3 | D-922: interest saved up on a deferred offer is charged on goods that went back | restore the coordinator's own ruling D-381: it is not charged | {offers} |
| 4 | D-489: 30% above the approval passes for every purchase | only for the kinds of sale TPR 3.3.1 names, and never after a final authorization | {chargeback} |
| 5 | D-497, D-770: the issuer decides a dispute first and charges back afterwards, with no duty within 60 days | send the chargeback by day 60 of the cardholder's notice (Rules 6.2.3) | {chargeback} |
| 6 | D-494, D-495, D-760, D-761: interest and late fee stay on a charge the issuer itself contested and won | give them back with the credit | {chargeback} |
| 7 | D-711, D-863: stand-in approvals stay outside the fraud limits | count them towards the limits once the issuer has been told of them | {standin} |
| 8 | D-472, D-743: a waived late fee still makes the next one the repeat fee | do not count it | {feecorr} |
| 9 | D-700: the approved shop's bank is owed a charge that another shop sent | the bank that presented it is owed | {acquirer} |
| 10 | D-651, D-848: in an offer's last two cycles a payment is divided by the last statement's balances | by the balances of the day it is credited | {offers} |
| 11 | D-326: the day for a take-back counts from the step that credited the refund | from the refund's own date where that is earlier | {takeback} |
| 12 | D-305: a $1.00 approval at a fuel pump is held as $1.00 | hold what TPR 4.10.1 advises, or leave fuel out | {holds} |
| 13 | D-317, D-884, D-914: a payout keeps back part of a credit balance for approvals not yet charged | no proposal until the specialist has answered; if a pending authorization may not delay a refund, all three fall. D-358, the hold on a payment not yet collected, I would keep | {payout} |

# Questions nobody has asked yet

I searched the register for each; none has an entry. The first seven bear on versions 6 to 10.

1. **Version 6. Does stand-in refuse an account the issuer has closed or blocked?** The card year's network approves for an account that is not open (D-066). *From memory, to be confirmed:* issuers list blocked accounts with the network for exactly this. Asked of the specialist: is an issuer liable for a stand-in approval on an account it had listed as blocked: yes or no?
2. **Version 6. Are purchases without the card present approved in stand-in at all, under the defaults for US credit?** The card year has one set of limits for every kind of purchase; TPR 2.2.2 has them by category, and the Canada section gives card-not-present its own floor.
3. **Version 7. A merchant charges twice by mistake under two request numbers.** The second charge has no approval and is posted in full (item {nohold}). Nothing but a dispute four versions later takes it back. Is a clearing reversal by the merchant, which the TPR knows for refunds (2.11.1), needed for purchases too?
4. **Version 8. The daily rate in a leap year.** The card year plays 2028, which has 366 days, and divides the yearly rate by 365 (D-246 says "a 365-day year" and no entry asks). A balance carried all year costs 366/365 of the stated rate: $0.66 more on $1,000.00 at 24%. Asked: yearly rate divided by 365 or by 366 in a leap year? (*Read in the regulation's text:* for the rate an issuer discloses, the variance that 29 February brings "may be disregarded", comment 14(a)-6. So dividing by 365 is allowed; which is usual is still a question.)
5. **Version 8. Is the minimum that was missed added to the next minimum?** The card year's minimum is 1% of the balance plus interest plus late fee, at least $25.00. It does not add the amount past due. In case B2 the second minimum is $66.76; with the missed $25.00 added it would be $91.76. *From memory, to be confirmed:* issuers usually add the past-due amount. It also raises the cap of the next late fee. (*Read in the regulation's text:* comment 52(b)(2)(ii)-1.i shows both ways as lawful, a next minimum that holds the missed one and the fee, and one that holds neither.)
6. **Versions 8 and 9. A due day on a weekend or holiday.** The register never mentions weekends. *Read in the regulation's text:* when the issuer does not receive or accept payments by mail on the due date, a payment received the next business day is not late (12 CFR 1026.10(d)(1)); an issuer that takes payments by another way on the due date need not treat such a payment of the next day as in time (1026.10(d)(2)). The card year receives payments every day, so it is within the rule. The rules text says so (`rules-design.md` §11, house rule HR-26); the register does not.
7. **Version 10 and 23. Who bears fraud between the issuer and the merchant's bank?** No entry says (item {fraud}).
8. **All versions. An account that never pays.** Interest and late fees run to the end of the year on a debt nobody will collect. No entry asks when an issuer stops charging or writes the debt off. *From memory, to be confirmed:* banks charge off card debt after about 180 days past due and usually stop adding fees then.
9. **Version 14. Is the payout itself a "debit" that can take an account above its limit on the day a held charge posts?** This is item {payout} seen from the other side; the texts treat the payout like a purchase, and no source is given for that.

# Errors I found in a text, a model or the register

For `gym/card-year/BREAKS.md`, the project's list of errors found, if the coordinator takes them. I changed nothing.

{ERRORS}

# Not verified

{NOTVERIFIED}
