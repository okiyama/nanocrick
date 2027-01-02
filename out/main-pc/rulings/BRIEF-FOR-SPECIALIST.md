# Brief for the specialist: the money rulings of the card year, checked against the rule documents

Written on the evening of 1 January 2027 by a reading agent. It decides nothing. It changes no repository.

**What this page is for.** The card year is a program that plays one year of invented US credit card accounts: purchases, payments, statements, interest, fees, refunds, disputes. Its payment rules were written by agents. Where the rules had to say who is owed what, a coordinating agent ruled, from its own reading. Nobody had checked those rulings against the rule documents. This page makes that check, one question at a time, and says what a payments specialist is asked to decide.

**How to read it.** Start with the summary table. Each numbered item below it has the same seven parts: the question; the smallest case in dollars; what was ruled; what the documents say; who bears the money; what I recommend; what the specialist is asked. Four short sections close the page: rulings I would change, questions nobody has asked, errors found, and what I did not verify.

**What I had to read from.** The network's published rule books and three Federal Register notices lie in a folder outside the repository. I cite them by section and never copy them. When this page was first written, Regulation Z (12 CFR Part 1026) was not in that folder, and every statement about it was marked "as the project's text reads it" or "from memory". A second agent has since fetched the regulation with its official comments (Supplement I) from the government's edition, the eCFR issue of 30 December 2026, and has checked each of those statements against the text; its page is `REG-Z-CHECK.md` beside this one, with the list of what it changed here. A statement about Regulation Z now carries its section and the mark *read in the regulation's text*. What stays marked ***from memory, not from a document here, to be confirmed by the specialist*** is about the network's Chargeback Guide, about other laws, or about practice. The network's full Chargeback Guide is not in the folder, only a 16-page overview.

## Words

| Word | Meaning |
|---|---|
| card year | the program and its rules; amounts are kept in cents, and I write dollars |
| rules version | the rules grow in numbered steps, 1 to 24. Versions 1 to 5 are built as a program. Version 6 is built next. 6 to 24 exist as texts |
| text | the written rules of a version: a design page, numbered requirement lines and worked examples |
| model A, model B | two small Python programs written from the texts, which play a case and give its figures. Both come from one author, so two equal answers show that the text is clear, not that it is right |
| the line, join | the branch on which the texts of versions 6 to 24 are being put together into one; putting a text onto it is a join. I read it at commit `7d935085`. Versions 19, 22, 23 and 24 are not joined yet; I read them on their own branches |
| Julian | the owner of the project. "Not seen by Julian" means he has not yet read the ruling |
| coordinator, author, inspector, reader, joining agent | the project's agents. The coordinator hands out the work and rules where a text cannot decide. An author writes the text of one version. An inspector or reviewer checks that one text. A reader checks several joined texts without having seen them before. The joining agent puts the texts onto the line |
| the credit-balance text, and the like | the text of the version that brings the matter: refunds 9, disputes 11, kinds of approval 13, credit balances 14, payments 15, second rate (offers) 16, stand-in completed 17, openings 18, acquirers 19, entry limits 20, statement 22, chargebacks 23, account changes 24. The world text describes the generator. The gaps page is the project's own list of where it departs from Regulation Z |
| ledger | the account's record: what is owed, what is held, what is available |
| owner's list | the list, in each text, of known limits that the owner is to see |
| register, `D-nnn` | the list of all decisions taken, one numbered entry each (`out/DECISIONS-FOR-REVIEW.md`) |
| call | a ruling by the coordinating agent, numbered 1 to 42 (`out/vfinal/CALLS-IN-MESSAGES.md`) |
| approval, hold | the issuer approves a purchase and reserves its amount against the credit limit. The reserved amount is the hold |
| clearing | the merchant's charge arrives and is posted to the account. The network's documents call it presentment |
| available credit | credit limit, less what is owed, less the holds. It can go below zero |
| final authorization, estimate | an approval for the exact amount of a sale, and one for an amount that may still change (a hotel, a car rental). The network's documents call the second a preauthorization |
| chargeback | the issuer sends a charge back to the merchant's bank, which may answer; the network's documents call the answer a second presentment |
| minimum, due test, past due | the minimum is the least the cardholder must pay by the due day: in the card year 1% of the balance plus the cycle's interest and late fee, at least $25.00, and never more than the balance. The check on the due day whether it was paid is the due test. An account that fails it is past due |
| safe harbor | an amount of a late fee that the regulation allows without the issuer having to show its costs |
| generator, drawn year, seed | a program invents the accounts and purchases of a year from settings; a seed is the number that makes one such draw repeatable |
| time signal | a record in the input that says an hour has passed; when one is missing, the program books late |
| settlement step | once an hour the program books what has arrived. The step at midnight closes the day |
| stand-in | the network approves a purchase in place of an issuer that answers too late, and tells the issuer afterwards by a message, the advice |
| credit balance | the issuer owes the cardholder, for example after a refund. A payout sends it to the cardholder |
| take-back | a merchant cancels a refund it sent by mistake |
| returned payment | a payment that the cardholder's bank does not honour; it comes back days later |
| cycle, statement, due day | a cycle is a month of the account. The statement closes it. The due day is 23 to 26 days later |
| cent-days | the sum of each day's balance in cents; the interest of a statement is that sum times the yearly rate, divided by 365 and cut off to whole cents, once for each statement |
| TPR | Mastercard, *Transaction Processing Rules*, edition of 9 June 2026 |
| Rules | Mastercard, *Mastercard Rules*, edition of 1 December 2026 |
| Switch Rules | Mastercard, *Mastercard Switch Rules*, the rule book of the network's own processing |
| overview guide | Mastercard, *Chargebacks Made Simple Guide*, July 2025 |

**My three judgements.** *Agrees with* the documents: a document here says the same. *Not covered*: the documents here are silent, or the deciding document is not here. *Contradicts*: a document here says otherwise. For Regulation Z the document is its text as the second agent read it.

**How each case was checked.** I worked each case by hand first and wrote the figures down. Then, where the line carries the version, the case was played on both models. "Played" below means that run; "by hand only" means no program has confirmed it.

# Summary

Items 1 to 5 hold the contradictions that carry money; two smaller ones are in items 16 and 19. After them the order is by the money at stake and by how soon the version is built. Versions 1 to 5 exist as a program; version 6 is built next. The section after this table lists every contradiction.

| # | The question | Dollars in the smallest case | Ruling | My judgement | Version | Asked of the specialist |
|---|---|---|---|---|---|---|
| 1 | May a requested credit balance be partly withheld? | $400.00 of $500.00 kept back | yes, in four cases (coordinator) | **contradicts** Regulation Z (read in its text); for approved purchases it turns on one word of a comment | 14 (15, 17, 24); not built | may pending authorizations or uncollected payments delay a refund |
| 2 | Payment booked late by the issuer: fee stays? | $25.00 late fee | fee stays (Julian); correction from version 22 (coordinator) | **contradicts** Regulation Z (read in its text), until version 22 | 2 and 3, built; 22 | does a waived fee count for the repeat fee |
| 3 | Chargeback days, tolerance, and who bears a loss | $600.00 lost exchange; $120.00 tolerance | 60 and 30 days, 30% for all, issuer bears (coordinator) | **contradicts** Rules 6.2.3 and TPR 3.3.1 in two places; the credit that stays agrees with Regulation Z | 23; not built | the real time limits; is a credited cardholder re-billed |
| 4 | Until when may a merchant reverse a refund? | $600.00 | the day after the credit, whole refund only (coordinator) | agrees; **contradicts** TPR 2.11.1, 2.13 in two details | 14; not built | who bears a refused reversal |
| 5 | How long does a hold reserve credit? | $100.00 held too little | 7 days; 30 and at most 90 for estimates | agrees; **contradicts** TPR 2.8 in one detail | 4, built; 7, 13 | zero-amount extension over the limit; longest life |
| 6 | Must a charge without a live hold post? | $500.00 above the limit; $1,500.00 in cash | posted in full (Julian); remedy undecided (call 38) | agrees; remedy not covered | 4, built; 14; 23 | when may the issuer charge such a posting back |
| 7 | What may the network approve for a silent issuer? | $200.00 above the limit | issuer bears; $200/$500 limits (Julian), outside fraud limits (coordinator) | agrees; figures not covered | 6, next to be built; 17, 20 | the default stand-in limits |
| 8 | Part charged before the stand-in report: hold the rest? | $180.00 above the limit | no (coordinator) | not covered; nearest rule leans the other way | 7; not built | hold the rest: yes or no |
| 9 | Interest after payment in full, and on fees | $8.04 | charged (Julian; author) | agrees with Regulation Z (read in its text); interest on fees not covered | 8; not built | interest on interest and fees allowed; the condition for the free period |
| 10 | Which late-fee amounts are in force? | $25.00 and $41.00 | $30.00 and $41.00 (Julian) | differs from the printed text ($8.00); what is in force is not verified | 3, built | the two amounts in force |
| 11 | Does a refund lower the minimum due? | $20.00 against $25.00 | only to what is left of the statement (coordinator) | not covered | 9; not built | which of three practices |
| 12 | Payment returned: interest, fees, and for how long? | $11.89 against $5.98 | as if never paid; 60 days (coordinator) | interest agrees with Regulation Z; a legal doubt the text does not settle; 60 days not covered | 15; not built | return periods; interest on a statement paid in time |
| 13 | What does a dispute hold back and credit? | $78.05 forgone by the issuer | credit in full, also without a verdict (Julian; authors) | agrees with Rules 6.3 and with Regulation Z (read in its text) | 11; not built | what a missed deadline costs the issuer |
| 14 | Refund and dispute credit on one purchase | $100.00 or $300.00 taken back | only the surplus; capped (coordinator, calls 39, 40) | covered in part by Regulation Z: both readings allowed | 9, 11, 23; not built | how much the issuer takes back |
| 15 | Payment returned on an account with a dispute | $3.29 | as without the payment, with named exceptions (calls 40 to 42) | not covered | 11 and 15; not built | does an issuer re-judge a dispute credit then |
| 16 | Deferred interest: payments, the last cent, returned goods | $59.57 | charged (join, against ruling D-381) | order of payments agrees with Regulation Z; D-653 and D-650 **contradict** it; returned goods not covered | 16; not built | interest on returned goods: yes or no |
| 17 | Issuer answers after the network did | $100.00 above the limit | the network's answer stands (coordinator) | agrees; two assumed facts not covered | 17; not built | is the issuer told, and how |
| 18 | Who bears fraud on unproven purchases? | $80.00; up to $9,999.90 a cycle | the issuer, always; no card can be blocked | agrees with Rules 6.3; split with merchant not covered | 10, 12, 20, 21; not built | issuer or merchant for card-not-present fraud |
| 19 | New accounts, and a limit that is cut | $100.00 above the new limit | approvals stand, no fee; duties left out | not covered by the network; a statement can be lost, which **contradicts** Regulation Z (read in its text) | 18, 24; not built | may a charge approved before the cut be declined |
| 20 | Which bank is owed a mis-named charge? | $100.00 | the approved shop's bank (coordinator) | not covered; Rules 3.3 leans the other way | 19; not built | presenting bank or authorized merchant's bank |

# Contradictions, first

In eight places a ruling says something else than a document. Four rest on a network document that I read myself. Four rest on Regulation Z. Those four were first written from the project's own reading of the regulation; the second agent has since read them in the regulation's text, and the column says what the text decides.

| Ruling | What it does | The document | Item |
|---|---|---|---|
| D-317, D-358, D-616, D-884, D-914 | a credit balance asked for in writing is paid only in part, and a credit that arrives before the seventh business day not at all | 12 CFR 1026.11(a)(2) and comment 11(a)-2, *read in the regulation's text*. The text has no exception for a payment not yet collected (D-358). For approved purchases not yet posted (D-317, D-884, D-914) the contradiction holds unless such a purchase is an "intervening purchase" of the comment, which the comment does not say. For the late credit (D-616) it is doubtful: comment 11(a)-1.i lets an issuer meet its duty by refunding at once | 1 |
| D-006, D-017, D-020 (built) | a payment that arrived in time and was booked late costs a late fee that is never given back, until version 22 | 12 CFR 1026.10(a) and (c) with comment 10(a)-2, *read in the regulation's text*: confirmed | 2 |
| D-688, D-857 | a new account can lose a statement that is required | 12 CFR 1026.5(b)(2)(i), *read in the regulation's text*: confirmed, for an account whose own cycle day passes with more than $1.00 owed. Comment 2(a)(4)-3 frees the first cycle from the equal length, not from the statement | 19 |
| D-653, D-650 | an offer is dated by the purchase request, not by the day the amount posts; and where a time signal is missing, a payment is divided between the balances against the cardholder | comment 55(b)-4 (for a purchase with an estimated hold) and 12 CFR 1026.53(b)(1)(i), *read in the regulation's text*: confirmed | 16 |
| D-497, D-770 | the issuer decides a dispute first; a claim undecided after day 60 has not been charged back | Rules 6.2.3, read by me | 3 |
| D-489 | a charge up to 30% above its approval passes for every purchase | TPR 3.3.1, United States Region, read by me: named kinds of sale only, never a final authorization | 3 |
| D-326, D-617, D-835 | a refund can be taken back later than one calendar day after it was submitted, and for more than the purchase amount | TPR 2.11.1 and 2.13, read by me | 4 |
| D-030 (built) | a hold can be released later than the 7 or 30 days for which the network's rules protect an approval, when a time signal is missing | TPR 2.8, read by me | 5 |

Each of these is a departure that the texts themselves name; none was hidden. No ruling that I checked contradicts a document *without* the register or a design text saying so, with one exception: the tolerance of D-489 is recorded, but its cost to the cardholder (up to 30% above the approved amount, on any purchase) is not. The late-fee amounts ($30.00 and $41.00, item 10) differ from the printed text of the regulation, which says $8.00 (12 CFR 1026.52(b)(1)(ii), *read in the regulation's text*), for a reason the project gives; no official document here says which amounts are in force.

*Added after the regulation was read.* In two places this page said "not covered" and the regulation does cover the matter. Comment 13(c)(2)-2 says that an issuer which does not finish a dispute in time generally must credit the disputed amount, that it may not take a dispute's credit back after the time limit, and on what conditions it may take back one of two credits for the same error (items 13, 14 and 3). Comment 14(a)-6 lets the extra day of a leap year be disregarded in the yearly rate (the fourth question of the later section).

# The items

## 1. A credit balance that the cardholder asks for is paid only in part

*Register: D-003, D-314, D-317, D-319 to D-321, D-358, D-613, D-616, D-622, D-624, D-639, D-781, D-832, D-834, D-837, D-842, D-884 to D-886, D-914, D-917, D-918. Calls 39 and 40. Version 14, with additions in versions 15, 17 and 24. Not built.*

**1. The question.** The issuer owes the cardholder money, and the cardholder asks for it in writing. May the issuer keep part of it back because (a) approved purchases that are not yet charged would take the account above its limit, (b) part of the credit comes from a payment that could still be returned, (c) the network may have approved purchases that the issuer has not heard of, or (d) the limit has been cut since? And may it pay the balance of the fifth day and ignore a credit that arrives before the seventh business day?

**2. The smallest case.** Credit limit $1,000.00. The cardholder has paid $500.00 too much, so the balance is $500.00 in credit. A purchase of $1,400.00 is approved and not yet charged. The cardholder asks for the credit.

| Reading | Paid out | Then the $1,400.00 is charged | Who carries what |
|---|---|---|---|
| keep back what the approved purchase claims beyond the limit (ruled) | 100.00 | owed 1,000.00, at the limit | the cardholder waits for $400.00 until the purchase is charged or its hold ends |
| pay the whole credit | 500.00 | owed 1,400.00, $400.00 above the limit | the issuer carries $400.00 above the limit |
| keep back every approved amount | 0.00 | owed 900.00 | the cardholder waits for all of it |

*Played (case P1, the same in the model's amounts): both models give the ledger's values: $100.00 leaves, $400.00 stays in credit, available credit is nothing. One of my 8 hand values pointed at the wrong record for the payout; the ledger shows it.*

The other three kept-back parts, in the register's own cases, which I did not play. (b) Version 15: $999,999.99 is paid into an account with a limit of $500.00 that owes nothing; $500.00 can be paid out, and the rest waits 60 days. (c) Version 17: limit $100.00, credit $300.00, a network approval of $200.00 not yet reported; $200.00 is kept back. (d) Version 24, after a cut of the limit: in case L24 nothing is paid of a credit of $500.00; in case L22, after a cut to zero, $1,000.00 is paid and later owed. These two are on a branch that is not joined, and no model of mine ran them.

**3. What was ruled.** The coordinator took each of these, on the reviewers' advice; Julian has seen none. Payout five calendar days after the request (D-319). Kept back: (a) D-317, (b) D-358 and D-639, (c) D-914, call 40, (d) D-884, with the formula of D-885. A credit that arrives after the pay day needs a new request (D-616). An account that is not open is not paid (D-624). The rejected readings were "pay all" and "pay nothing while anything is open".

**4. What the documents say.** The network's documents say nothing about credit balances. The rule is Regulation Z, 12 CFR 1026.11(a). *Read in the regulation's text* (eCFR, issue of 30 December 2026): when a credit balance above $1 is created, the issuer must "refund any part of the remaining credit balance within seven business days from receipt of a written request from the consumer" (1026.11(a)(2)). Comment 11(a)-2 says the amount is the credit balance "at the time the creditor is required to make the refund", and that the issuer "may take into consideration intervening purchases or other debits to the consumer's account" that lower the credit. The section and its comments are short and were read whole: they hold no exception for an authorization not yet posted, for a payment not yet collected, or for a changed limit; and comment 10(a)-2.i counts a payment by check as received "when the creditor gets it, not when the funds are collected". The comment speaks of purchases and debits to the account and does not mention authorizations; the credit-balance text (design §12) says itself that "an approved purchase is no such debit" is its own reading. On the late credit the comments pull two ways: the amount is that of the time the refund has to be made (11(a)-2), but an issuer may also meet its duty by "refunding any credit balance to the consumer immediately" (11(a)-1.i) and need not honour a standing order (11(a)(2)-1). A business day is a day on which the issuer's offices are open for substantially all business (1026.2(a)(6)); the card year's five calendar days are always within seven of them. The text lists (a), the late credit and the unopened account as departures in its §12.1; (b), (c) and (d) are in the texts of versions 15, 17 and 24.

**Judgement: contradicts the regulation's text**, 12 CFR 1026.11(a)(2): plainly in (b), the payment not yet collected, and for the account that is not open, for which the text has no words at all; in (a), (c) and (d) unless an approved purchase that is not yet posted counts as an "intervening purchase" of comment 11(a)-2, which the comment does not say. For the late credit the text does not clearly decide. It is a knowing departure, made to close a way of drawing cash twice.

**5. Who bears it.** Under the ruling the cardholder waits for money that is his: $400.00 for up to seven days in the smallest case, 30 days where the approval is a hotel's estimate (up to 90 if the hotel extends it), 60 days for an overpayment. Under the regulation's words the issuer carries the same amount above the limit until the cardholder pays it. The large figures (a credit of $50,000.00 leaving twice) come from the hole of item 6, not from this rule. How often: by the generator's defaults 200 statements in credit in 1,000 are answered with a request; the register counts that in 1,000 generated streams the rule of D-885 paid 21 requests $1,418.61 less and 30 requests $3,187.06 more than the rule before it.

**6. Recommendation.** Ask the specialist before version 14 is built whether a pending authorization may delay a refund at all. If it may not, (a), (c) and (d) fall together, and the protection has to come from item 6 alone. For (b) I would keep the hold on uncollected money, which is ordinary practice, but give it a source. (*Added after the regulation was read:* the source is not in Regulation Z; see part 4.) Confidence that the ruling departs from the regulation: high. Confidence about what a regulator would accept: low. Cost to reverse: text and models only; after version 14 is built, one term in one formula and its examples.

**7. Asked of the specialist.** After a written request, may a US issuer hold back part of a credit balance for (a) authorizations not yet posted, (b) a payment not yet collected: yes or no for each, and for (b) for how many days?

## 2. A payment booked late by the issuer's own delay, and the late fee that follows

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

## 3. Chargebacks: time limits, the 30% tolerance, and who bears a lost exchange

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

## 4. A merchant takes back a refund it sent by mistake

*Register: D-151, D-326, D-329, D-330, D-333, D-617, D-621, D-831, D-835, D-909, D-916, D-939, D-940, D-943. Calls 40 and 42. Version 14. Not built.*

**1. The question.** A merchant credits a refund by mistake and reverses it. Until when must the issuer accept the reversal, for what amount, and who is out of the money when the issuer refuses because the cardholder has already been paid the credit or would go above the limit?

**2. The smallest case.** A purchase of $600.00 is charged on 1 January. On 10 January the merchant refunds $600.00 by mistake; the account owes nothing.

| Take-back arrives | The card year | Cardholder owes | Merchant |
|---|---|---|---|
| 11 January, the day after the credit | accepted | 600.00 | made whole |
| 12 January | refused, one day late | 0.00 | out of $600.00; it must settle with its customer outside the network |
| 11 January, after a payout of the credit | refused | 0.00, and has the cash | out of the amount |

*Played (cases T1a and T1b): both models give all hand values of both cases.*

Three more cases from the register, not played by me. The amount: a refund larger than its purchase, say $120.00 for a purchase of $100.00, is taken back whole; the network's rule would let only $100.00 come back (D-835; the figures are mine). Free credit: a merchant who refunds on each due day and takes the refund back the next day spares a cardholder every minimum payment and every late fee, within the limit (D-333, example CB40). A dispute: the cardholder wins a claim of $600.00 while the purchase stands refunded, and the merchant then takes the refund back. As first joined the cardholder owed $600.00 with no second claim possible; the ruling of call 40 judges the dispute's credit again (D-909). Two refunds with one taken back were ruled in call 42 (D-939, D-940) and are written on the line at the commit I read (examples CD14 to CD19, which both models give); before, the reader's hand-made cases were $500.00 wrong against the cardholder or $1,000.00 against the issuer. The register still says "ruled, not carried out".

**3. What was ruled.** Coordinator, 30 December to 1 January, not seen by Julian: a take-back is accepted when it is for the whole refund, names one of three reasons, arrives on the day the refund was credited or the day after, no payout has been made since, and the account stays within its limit. Otherwise it is refused whole and the merchant bears it. Other readings: the network's amount rule (the purchase amount or less); accept after a payout and let the cardholder owe it.

**4. What the documents say.** TPR 2.11.1 ("Refund Transactions"): a clearing reversal of a refund is only for a documented clerical error, upon agreement of the issuer, no later than one calendar day after the refund was submitted. TPR 2.13: the same for the network's second message system, with the day of the refund counted as day zero, and for the purchase amount or an adjustment to less. Neither says when the issuer has to agree, nor who bears a refusal.

**Judgement: agrees in substance; contradicts in two details.** The card year counts its day from the step that credited the refund, not from the refund's submission, so a refund that waited for a missing time signal can be taken back later than the rule allows, against the cardholder. And it takes back the whole refund also where that is more than the purchase. The text names both in its §12.1. That the merchant bears a refusal is an inference, **not covered**.

**5. Who bears it.** Accepted: the cardholder owes the amount again, which is right, since the refund was a mistake. Refused: the merchant, also for an honest duplicate of $300.00 (D-621). The free credit of CB40 costs the issuer the interest on at most one credit limit.

**6. Recommendation.** Keep the rule. Count the one day from the refund record's own date where that is earlier than the crediting step, so that no take-back is accepted later than the network allows. The rulings of call 42 cure money errors against one side or the other; they are on the line, and a fresh reader is judging them as I write. I did not read that work: wait for it before version 14 is built. Confidence: medium. Cost: text only.

**7. Asked of the specialist.** When an issuer withholds its agreement to a refund reversal because the cardholder has already drawn the credit, does the loss stay with the merchant: yes or no? And do issuers agree to a reversal that would take the account above its limit: yes or no?

## 5. How long a hold lives, and what extends or ends it

*Register: D-029, D-030, D-084, D-085, D-089, D-097, D-101, D-291 to D-305, D-603, D-825, D-886, D-902 to D-905. Built in version 4 (seven days); changed in versions 7 and 13.*

**1. The question.** For how many days does an approval reserve credit, from which moment, and what do an extension, a partial charge and a late reversal do to it?

**2. The smallest case.** In case A1 of item 6 a purchase approved on 1 January at 10:10 is held until the step at 00:00 on 9 January: the seven calendar days after the day of approval. *Played as part of case A1: both models end the hold at that step.*

From the register, not played by me. An estimate (a hotel's or a car rental's first approval) lives 30 days from version 13 and can be extended; however often, it ends after 90 days, and a charge after that is posted in full and marked late (D-297, D-603). An extension for zero dollars is approved on an account that is over its limit (D-293). Case G4 (D-825): $300.00 estimated, $100.00 charged, $200.00 reversed, the total raised to $300.00 again, then $250.00 asked and approved: only $150.00 is held, so the merchant is told "approved" for $100.00 more than is reserved.

**3. What was ruled.** Julian: seven days for every approval in versions 4 to 12 (D-029), counted from the step that confirms the approval (D-030). Coordinator, not seen by Julian: 30 days for estimates from version 13, 90 days at most, the extension for zero, and the narrow rule for a late reversal (D-825, call of 31 December).

**4. What the documents say.**
- TPR 2.8: the issuer must release a hold at the latest when the protection period ends: 7 calendar days from the approval of a final authorization, 30 from a preauthorization. The card year's seven days **agree** for final authorizations. For estimates versions 4 to 12 release after 7 days where the rule allows 30: earlier than it must, which the rule permits. Counting from the confirming step can release later than the rule's date when a time signal is missing (D-030 records it): **contradicts** in that case.
- TPR 2.9: a further preauthorization extends the period; one for zero extends it without raising the amount. No longest life is named, so the 90 days are the card year's own.
- TPR 2.11.2: the hold is released within 60 minutes of matching a reversal; the card year does so at the next hourly step.
- TPR 2.10.1.1: after a part marked as not the last, the issuer is advised to keep the rest held.
- Not modelled, and named as left out (D-305): partial approvals, the tip allowance, and the fuel-pump approval of $1.00 for which TPR 4.10.1 advises a hold of up to $175.00.

**Judgement: agrees**, with the one contradiction in detail above. The 90 days and the extension for zero on an over-limit account are **not covered**.

**5. Who bears it.** A hold that ends too early leaves the issuer open to item 6; one that stands too long costs the cardholder available credit. In G4 the issuer can end $100.00 above the limit.

**6. Recommendation.** Keep. For the fuel pump, hold more than the $1.00 asked, as the rule advises, or leave fuel out of the generated year: a $1.00 hold for a $90.00 purchase is the common way into item 6's overshoot. Confidence: medium. Cost: text only for versions 7 and 13.

**7. Asked of the specialist.** Would an issuer approve a zero-amount extension of a hotel's preauthorization on an account that is over its limit: yes or no? And does an issuer end an extended preauthorization after a longest life: a number of days, or none?

## 6. A charge that arrives when no hold covers it any more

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

*Played (case A1): both models give every one of my 20 hand values: $1,000.00 owed and $500.00 below nothing in available credit.*

With a payout of a credit balance in between, the same hole pays out cash. A cardholder pays $1,500.00 in advance for a stay; the hotel's approval of $1,500.00 ends after seven days; the cardholder asks for the credit back and gets $1,500.00; on the fifteenth day the hotel charges. The cardholder now holds $1,500.00 and owes $1,500.00 on a limit of $1,000.00. The register says "1,525.00 owed": that is the $1,500.00 plus a late fee of $25.00 when the next minimum is missed. *Played (case A2): both models give the ledger's values: $1,500.00 owed and $500.00 below nothing in available credit after the charge. Two of my 19 hand values pointed at the wrong record for the payout and are no finding. The late fee of $25.00 I worked by hand only.* The register's larger figures are bounds for a cardholder who works at it: $50,000.00 owed after one payout (example CB16), $2,296,000.00 on one account in a year when holds run out, $52,224,000.00 when a merchant helps by reversing each hold. I checked their arithmetic by hand (46 × 51,000.00 − 50,000.00 and 1,024 × 51,000.00) and did not play them.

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

**6. Recommendation.** Keep "posted in full"; it is what 3.15.1 asks for an account in good standing. Confidence: high. Do not write a new rule for the hole before the specialist has answered: on the documents here the issuer has no remedy on an account in good standing, and the protection would then have to be a longer hold or a payout that waits, both of which cost the cardholder (item 1). Confidence: medium. Cost: nothing in versions 1 to 5 changes; version 23 is text only. Refusing the charge instead would change version 4, which is built, and every version above it.

**7. Asked of the specialist.** When may a US issuer charge back a presentment whose authorization had expired or had been fully reversed: (a) never, the issuer bears it; (b) only when the account is closed or not in good standing; (c) whenever no valid authorization covers it? And within how many days of the posting?

## 7. What the network may approve for a silent issuer, and whose loss it is

*Register: D-064, D-066, D-067, D-068, D-070, D-074, D-079, D-228, D-394 to D-399, D-407, D-711, D-863. Version 6, the next to be built; changed in version 17; meets the fraud limits in version 20.*

**1. The question.** When the issuer does not answer in time, the network approves in its place, within limits, without knowing whether the account is open or has credit left. Which limits may a US credit card issuer set, and does the issuer bear every such approval, also on an account with no credit and also for a purchase where only the card number was typed?

**2. The smallest case.** Credit limit $100.00, and $100.00 is owed, so nothing is available. The issuer is silent. A purchase of $200.00 is approved by the network, reported to the issuer and charged.

| Reading | Cardholder owes | Available | Issuer | Merchant |
|---|---|---|---|---|
| the network's approval stands (the card year) | 300.00 | −200.00 | carries $200.00 above the limit | is paid |
| the network would have seen the account and refused | 100.00 | 0.00 | nothing | loses the sale |

*Played (case A4): both models give all 15 hand values.*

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

## 8. A first part of a charge arrives before the network's report of its own approval

*Register: D-525, D-093, D-074. Call of 30 December (`7-RULING-NEEDED.md`). Version 7, with stand-in from version 6. Not built.*

**1. The question.** The network approved $300.00 for a silent issuer. Before its report reaches the issuer, the merchant charges a first part of $120.00 and says more will follow. The issuer posts the part with no authorization on file. When the report then arrives, does the issuer hold the remaining $180.00?

**2. The smallest case.** Credit limit $500.00, nothing owed. The figures are the register's; they need the limit for one network approval set to $300.00, above the card year's default of $200.00.

| Step | Reading A (ruled): the part ends the approval | Reading B: the rest stays held |
|---|---|---|
| network approves $300.00; first part $120.00 posted | owed 120.00, held 0.00 | owed 120.00, held 0.00 |
| the report arrives | nothing | held 180.00 |
| a new purchase of $380.00 is asked | approved: $380.00 is available | refused: $200.00 is available |
| the second part of $180.00 is charged | owed 300.00, held 380.00: **$180.00 above the limit** | owed 300.00, held 0.00 |

*Played (case A3): both models give all 23 hand values: $300.00 owed, $380.00 held, $180.00 below nothing.*

**3. What was ruled.** Reading A, by the coordinator on 30 December, not seen by Julian, with B recorded as the other reading. If the merchant cancels the approval before the report has arrived, the cancellation waits for the report. A third reading, that the part waits for the report, was rejected.

**4. What the documents say.** TPR 2.10.1.1 (clearing in parts): on matching a part to an authorization the issuer adjusts the hold by its own standard practice, and for a part that is not the last it is advised to release the hold by the amount of that part, so the rest stays held. TPR 2.2.2: the issuer is liable for the stand-in approval either way. Nothing is said of a part that arrives before the issuer knows of the approval, and nothing of how the issuer is told.

**Judgement: not covered.** The nearest rule, the advice to keep the rest held, leans to B.

**5. Who bears it.** The issuer: $180.00 above the limit in the case, at most the rest of one stand-in approval (with the default limit, $200.00 less one cent). It needs three things at once: a silent issuer, a charge in parts (100 approved purchases in 1,000 by the generator's defaults), and a part that overtakes the report. The register says no generated set has all three; the reader of version 7's join found that the test sets of version 7 have no silent issuer at all.

**6. Recommendation.** Reading B, before version 7 is built. An issuer that learns of an approval of $300.00 and has seen $120.00 of it charged knows that $180.00 may still come. Confidence: medium; what issuers' systems do here is practice, not rule. Cost now: one rule, two examples and both models. Cost after version 7 is built: the same, and a new version number.

**7. Asked of the specialist.** An issuer posts a first partial clearing with no authorization on file and then receives the stand-in advice for the whole amount. Does it place a hold for the rest: yes or no?

## 9. How interest is counted: loss of the interest-free period, interest after payment in full, interest on fees

*Register: D-102 to D-106, D-110, D-241, D-242, D-246, D-532 to D-534. Version 8. Not built; third in the order of building.*

**1. The question.** When a statement is not paid in full by its due day, from which day and on which amount does interest run? Is a cycle that began with interest running charged to its end even when the cardholder then pays in full? And do unpaid interest and late fees bear interest themselves?

**2. The smallest case.** A yearly rate of 36.5%, chosen so that a balance of $10.00 costs one cent a day. $1,000.00 is bought on 1 January and stands on the statement of that day, due 24 January.

*Case B1, paid in part and then in full.* The cardholder pays the minimum of $25.00 on 10 January.

| Statement | What happened | Interest | New balance |
|---|---|---|---|
| 1 February | $975.00 was not paid by the due day. Interest runs on it from 2 January: 31 days | $30.22 | $1,005.22 |
| 1 March | the whole $1,005.22 was paid on 10 February, in time. Interest for 2 to 9 February, 8 days | **$8.04** | $8.04 |

Under the other reading, that payment in full stops interest for the cycle, the March statement is $0.00. *Played: both models give all 19 hand values, the $8.04 among them.*

*Case B2, nothing paid.* Late fee of $25.00 on 25 January (the $30.00 fee may not exceed the minimum that was missed). Statement of 1 February: interest $31.20, balance $1,056.20, minimum $66.76. Late fee of $41.00 on 25 February. Statement of 1 March: interest $30.87, balance $1,128.07. Of the $30.87, $1.87 is interest on earlier interest and fees. *Played: both models give all 16 hand values.*

The register's own figures: $1.85 of such interest after payment in full in its case, against $0.54 or $0 under the rejected ways (D-533), and a debt of $2,000.00 at 24% paid at the minimum that rises once to $2,015.25 before it falls (D-532). I did not rework these two; they are the text's examples.

**3. What was ruled.** Julian, 28 December: daily balances, one division per statement, no interest for an account that pays in full, interest on new purchases from the day of posting while a balance is carried, a minimum of 1% of the balance plus interest and late fee, at least $25.00, and interest on unpaid interest and fees (D-102 to D-106, D-110). The author, not seen by Julian: a cycle that began charged stays charged to its end (D-241, D-533), and the whole new balance, fees and interest included, must be paid to keep the interest-free period; one cent short loses it (D-242, D-534). Other readings: payment in full stops interest at once; only purchases must be paid to keep the period.

**4. What the documents say.** The network's documents say nothing about interest. The three Federal Register notices say only that the threshold above which a minimum interest charge must be disclosed stays $1.00 for 2025, 2026 and 2027 (89 FR 95080, 90 FR 57890, 91 FR 80837); the card year has no minimum interest charge. The rules are Regulation Z, 12 CFR 1026.5(b)(2)(ii)(B) and 1026.54. *Read in the regulation's text:* the regulation requires no interest-free period and lets the issuer set its conditions (comment 54(a)(1)-1). Where the period is lost, interest may not be based on "balances for days in billing cycles that precede the most recent billing cycle", nor on "any portion of a balance subject to a grace period that was repaid prior to the expiration of the grace period" (1026.54(a)(1)(i) and (ii)); and none may be charged for the loss when a payment that meets the period's terms comes within 21 days of the statement (1026.5(b)(2)(ii)(B)(1)(ii)). Comment 54(a)(1)-6.i works the method of case B1: the payment is taken off the statement's balance, and interest runs on the unpaid rest from the first day of the new cycle. Comment 54(a)(1)-1.i.B says the section sets no limit where the statement before was not paid in full, which is the $8.04 of the second row; comment 54(a)(1)-2.ii.A shows such interest after a payment in full and calls it trailing or residual interest. So the interest text reads the regulation rightly, and case B1 keeps both limits: it charges only the unpaid $975.00 and only from the day after the statement. On interest on earlier interest comment 14(a)-4 says: "The regulation does not prohibit creditors from assessing finance charges on balances that include prior, unpaid finance charges; state or other applicable law may do so, however." On interest on late fees the sections read say nothing. The extra day of a leap year may be disregarded in the yearly rate (comment 14(a)-6).

**Judgement: agrees with the regulation's text** (12 CFR 1026.54(a)(1), 1026.5(b)(2)(ii)(B) and the comments named). Interest on late fees is **not covered** by the regulation.

**5. Who bears it.** The cardholder: $8.04 in the smallest case for a statement he paid in full and in time. It is usual in the market and often not understood by cardholders. Interest on fees: $1.87 in case B2.

**6. Recommendation.** Keep all of it. Confidence: high on the method, medium on interest on fees. Cost to reverse: text and models now; after version 8 is built, a new version number and every later example with interest.

**7. Asked of the specialist.** Does the law allow a US issuer interest on unpaid interest and on late fees: yes or no? (Regulation Z does not forbid the first, comment 14(a)-4; the question is about other law.) And is "one cent short of the whole new balance loses the interest-free period" the condition you would write: yes or no?

## 10. The late fee: $30.00 and $41.00

*Register: D-007, D-014, D-018, D-106, D-348, D-350, D-478. Built in version 3.*

**1. The question.** Which late-fee amounts may a large US issuer charge in the year the card year plays, 2028? The card year charges $30.00 for a first late payment and $41.00 for a repeat within six cycles, never more than the minimum that was missed, and at most one fee a cycle.

**2. The smallest case.** Case B2 of item 9: a minimum of $25.00 missed on 24 January costs $25.00, because the fee may not exceed the minimum; the next missed minimum, $66.76, costs $41.00. With a fee of $8.00 for both, the two fees would be $16.00 instead of $66.00. *Played: both models give all 16 hand values.*

**3. What was ruled.** Julian, 28 December (D-007), kept by the coordinator after the three notices were read (D-478): $30.00 and $41.00, as settings that a run can change. Rejected: $8.00, and $32.00 with $43.00.

**4. What the documents say.** The three Federal Register notices here (89 FR 95080, 90 FR 57890, 91 FR 80837) are the yearly threshold notices for 2025, 2026 and 2027. Each leaves the threshold for disclosing a minimum interest charge at $1.00 and adjusts figures for mortgages. None names a late-fee amount, section 1026.52 or a safe harbor; I searched all three for those words and found none, and the second agent did so again. *Read in the regulation's text* (eCFR, issue of 30 December 2026): 12 CFR 1026.52(b)(1)(ii) prints a safe harbor of **$8.00** for a late fee. It prints **$32.00**, and **$43.00** for a repeat within six cycles, for other penalty fees of every issuer and for the late fee of a "smaller card issuer", one with fewer than one million open accounts ((b)(1)(ii)(A), (B) and (E), (b)(3)). The section was last amended on 14 May 2024, by the rule of 89 FR 19128. Its text of 1 March 2024 has $30.00 and $41.00, and comment 52(b)(1)(ii)-2.i.J of today's text says those amounts held "through May 13, 2024". The Bureau's own page on the rule, last changed on 3 June 2024, says that it "is stayed" because of litigation. That a court vacated it on 15 April 2025 is reported by the press and by law firms; no official document here says so. The Federal Register lists no rule on penalty fees after March 2024: nothing has taken the $8.00 out of the printed text, and nothing has adjusted $30.00 and $41.00 since. The gaps page (`decisions/regulation-z-gaps.md`, item 6) says the same, except that it gives $32.00 and $43.00 to small issuers only. An issuer may also charge a fee that it can justify by its costs, for which no amount is printed (1026.52(b)(1)(i)).

**Judgement: differs from the printed text of the regulation**, which says $8.00; agrees with the text as it stood until 13 May 2024. Which of the two is in force turns on a court order that is not among the documents: **not verified**. The rule around the amounts **agrees with the regulation's text**: the fee is at most the minimum that was missed (1026.52(b)(2)(i)(A), comment 52(b)(2)(i)-1), the repeat amount holds in the six cycles after a fee (1026.52(b)(1)(ii)(B), comment 52(b)(1)(ii)-1.i), and one missed payment brings one fee (1026.52(b)(2)(ii)).

**5. Who bears it.** The cardholder, $30.00 or $41.00 for each missed minimum. The cap at the missed minimum and the one fee a cycle favour the cardholder.

**6. Recommendation.** Keep. The amounts are settings, and the rule around them (cap, six cycles, one fee for one missed payment) is what the regulation asks (*read in the regulation's text*, 12 CFR 1026.52(b)(2)(i)(A), (b)(1)(ii)(B) and (b)(2)(ii)). Confidence: high on the rule, medium on the amounts for 2028. Cost: a setting.

**7. Asked of the specialist.** The safe-harbor late-fee amounts for a large issuer in force now, in January 2027, first and repeat: two numbers. (The card year plays 2028, whose amounts are not yet known.)

## 11. What a merchant's refund does to the minimum payment and the late fee

*Register: D-142 to D-150, D-280 to D-286, D-553, D-554, D-900. Version 9. Not built; fourth in the order of building.*

**1. The question.** A refund is credited between the statement and its due day. Is the minimum still due? Does a refund that arrives after the due day take back the late fee? And is a refund credited in full when it is larger than its purchase, or names none?

**2. The smallest case.** Statement of $600.00, one purchase, minimum $25.00, due 24 January. Nothing is paid. Late fee $30.00.

| The merchant refunds $580.00 | Asked on the due day | Late fee | Owed after |
|---|---|---|---|
| on 10 January (case B3a) | $20.00, what is left of the statement | $20.00, capped at what was asked | $40.00 |
| on 25 January, a day late (case B3b) | $25.00 | $25.00, and it stays | $45.00 |
| rejected reading: a refund changes nothing, with all $600.00 refunded on 10 January | $25.00 | $25.00 on an account that owes nothing | $25.00 |

*Played: both models give all hand values of both cases.*

Two further rules, in the register's cases, not played by me. A refund counts against the statement only as far as it gives back what the statement holds, oldest charge first; a refund of something bought since does not lower what the statement asks (D-285). A refund that names no purchase is treated as the refund of an old charge, so it lowers the minimum. A merchant who sends one every cycle, with a new purchase beside it, lets $600.00 be owed for ever with no minimum to pay (D-286, case H34). Every refund is credited in full and at once, also above its purchase (D-283).

**3. What was ruled.** Coordinator, 28 to 30 December, marked "for the specialist first", not seen by Julian: D-284, D-285, D-286, D-148, D-553, D-554. Other readings: a refund is a payment; a refund never changes what a statement asks; newest charge first, which would charge a $25.00 late fee in the register's case of two parcels.

**4. What the documents say.** TPR 2.13.2: the issuer posts a refund within one day of its clearing record; the card year posts at the next hourly step. TPR 3.14.1: a merchant's refund may not exceed the purchase, return shipping apart; that binds the merchant, and the issuer posts what it receives. Nothing on minimum payments or fees. The texts found no law and no network rule for the question, only one issuer's help page. *Read in the regulation's text:* Regulation Z speaks of a merchant's refund in one place, 12 CFR 1026.12(e)(2): the issuer credits it "within 3 business days from receipt of a credit statement", which the card year's hourly step keeps. On what a refund does to the minimum payment or to a late fee the regulation is silent. *From memory, not from a document here, to be confirmed by the specialist:* US issuers commonly say that a refund is not a payment and the minimum stays due, unless the balance falls below it. The card year does the same for a refund of an old charge. The split into old and new charges is its own.

**Judgement: agrees with the documents on crediting. The effect on the minimum is not covered.**

**5. Who bears it.** The cardholder: a late fee of up to $25.00 when the merchant is a day late, as in the market. The issuer forgoes $5.00 of fee in the first row. No large sum hangs on it. How often: 30 charged purchases in 1,000 are refunded by the generator's defaults.

**6. Recommendation.** Keep. The rule never asks for more than the account owes, and differs from the usual practice by a few dollars, in the cardholder's favour. Confidence: medium-high. Cost: text only.

**7. Asked of the specialist.** Between statement and due day a refund arrives. The minimum due is: (a) unchanged unless the balance falls below it; (b) reduced by the refund like a payment; (c) as the card year has it, reduced to what is left of the statement's own charges?

## 12. A payment that comes back from the cardholder's bank

*Register: D-359, D-340, D-347, D-348, D-350, D-352 to D-357, D-362, D-363, D-630, D-632 to D-634, D-637 to D-639, D-840 to D-845, D-890. Version 15. Not built.*

**1. The question.** A payment is credited and returned unpaid days later. (a) For how long can it come back? (b) What interest is then owed: as if it had never been made? (c) Does a later statement that was paid in full and in time still bear interest because of it? (d) Is there a fee, and is a missed minimum judged again?

**2. The smallest case.** The payments text's example P13, at 24% a year. Statement of 1 January: $300.00. A further $500.00 is bought on 10 January. The $300.00 is paid on 20 January by a cheque.

| Day | What happens | Figures |
|---|---|---|
| 1 February | statement: $500.00, no interest; it says that $500.00 by 24 February keeps purchases free of interest | |
| 3 February | the cheque comes back | $300.00 is owed again, and $13.67 of interest is added: what January would have cost had the cheque never been sent |
| 20 February | $500.00 is paid with good money, in full and in time | |
| 1 March | statement | interest **$11.89** under the ruling; **$5.98** under the kinder reading, which leaves the $500.00 free for the 18 days before it was paid |

I reproduce both figures by hand (1,809,643 cent-days, and 909,643 without the $500.00 for 18 days). *Played on the joined models (case P13m): both models give all 14 values: $13.67 added, 1,809,643 cent-days, a new balance of $325.56.* A second case of my own at another rate, case D2: the models give $6.50 where my hand figure was $6.49. The error was mine: I let the added interest of $13.30 bear interest from the day of the return, and the text counts it from the first day of the cycle, as for an account that never paid. The kinder reading gives $2.50 there.

(a) *After the sixty days.* Limit $500.00. A payment of $999,999.99 is credited; the part above what was owed is held for 60 days and cannot be spent. On day 61 it is free, the account spends it, and on day 62 the payment comes back. The return is refused: the account shows nothing owed, and the issuer is out of $999,999.99. *Played (case D1): both models give all 13 hand values: the return is refused and nothing is owed.*

(d) From the register, not played by me: a cardholder who owes $300.00 and sends a bad cheque for all of it each month pays $27.08 in late fees in a year; one who sends nothing pays $469.55 (D-637). The interest that a return adds goes into the next minimum; a cardholder who goes on paying the old minimum can pay up to $401.84 more in late fees in a year (D-634).

**3. What was ruled.** Coordinator, 30 and 31 December, not seen by Julian: a returned payment has repaid nothing, and interest is worked out again for every cycle since (D-630); the later statement bears interest all the same (D-632); a return is accepted for 60 days from the credit (D-638); money beyond what was owed is held for those 60 days (D-639); no returned-payment fee (D-637; Julian accepted that no such fee exists, D-359); a missed minimum is judged again up to the end of the next cycle, with at most one late fee a cycle (D-347, D-348). Other readings: the kinder one of (c); interest only from the day of the return.

**4. What the documents say.** Nothing in the network's documents: a cardholder's payment does not pass through the card network. *Read in the regulation's text:* the limits on interest after the loss of an interest-free period do not apply to "adjustments to finance charges as a result of the return of a payment" (12 CFR 1026.54(b)(2)), so working the interest out again as if the payment had never been made is allowed. Against charging the later statement stands 1026.5(b)(2)(ii)(B)(1)(ii): no interest for the loss of the period when "a payment that satisfies the terms of the grace period" comes within 21 days of the statement. That paragraph has no exception for a returned payment, but it protects only a payment that meets the period's terms, and the terms are the issuer's (comment 54(a)(1)-1). The text does not settle the doubt; the project's own inspector calls it real. The 60 days rest on no source; the rules of the bank transfer network were not opened. *From memory, not from a document here, to be confirmed by the specialist:* a consumer can have an unauthorized bank debit returned for 60 days after settlement, most other returns come within two banking days, and a cheque can come back later than 60 days on a claim of forgery or alteration. *Read in the regulation's text:* Regulation Z allows a returned-payment fee within the safe harbor for penalty fees other than the late fee, printed today as $32.00 and $43.00 against $8.00 for the late fee; in the text before May 2024 the two were the same, $30.00 and $41.00 (12 CFR 1026.52(b)(1)(ii)). The fee may not exceed the minimum payment due before the return, a payment sent in a second time and returned again brings no second fee (comment 52(b)(2)(i)-2), and a late fee and a returned-payment fee may not both be charged for one event (1026.52(b)(2)(ii), comment 52(b)(2)(ii)-1.ii). A late fee for a minimum that a returned payment had met is allowed (comment 52(b)(2)(ii)-1.vii).

**Judgement: (b) agrees with the regulation's text** (12 CFR 1026.54(b)(2)). **(c) is not settled by the text**, as the project's texts say. **(a) and the return periods are not covered**: they belong to the rules of bank transfers and cheques, which are not here.

**5. Who bears it.** (b), (c): the cardholder, $11.89 against $5.98 in the case. (a) the issuer: within 60 days at most one credit limit for each returned payment; after them no bound in the model. (d) the issuer forgoes fees. How often: 10 payments in 1,000 come back by the generator's defaults; the register counts 28,975 returns in 6,000 drawn years.

**6. Recommendation.** Take the kinder reading of (c). The statement of 1 February told the cardholder what to pay to avoid interest, and he paid it; the cause of the charge arose after that statement was cut. Version 8's rule (item 9) is about a cycle that the cardholder knew began with interest. Here he could not know. So this reading can change while version 8's rule stays; the register says the two must change together. Confidence: medium. For (a), ask for the real return periods and set the hold to the longest one that matters. Cost: text and models only; the register puts the change of (c) at one stored flag in version 8.

**7. Asked of the specialist.** (1) For how many days after it was credited can a consumer's payment still be returned to a card issuer, by bank transfer and by cheque: a number each. (2) A statement is paid in full and in time; a payment for the statement before it is returned after this one was cut. May interest be charged on this statement's purchases: yes or no?

## 13. A cardholder's dispute: what is held back, credited and forgiven

*Register: D-120 to D-140, D-267 to D-279, D-562 to D-577, D-817, D-948. Version 11. Not built.*

**1. The question.** While a charge is disputed, what may the issuer ask for and charge? What comes back when the claim is upheld, denied or never decided? What does the cardholder owe for unauthorized use?

**2. The cases.** The text's own, in dollars; I did not play these two, and give them as the register states them.

(a) *Denied.* $1,000.00 is disputed on 5 January, with the account in its interest-free period. The claim is denied on 31 March. The cardholder pays on 24 April, by the next due day. Cost to the cardholder: nothing. The issuer forgoes about $78.05 of interest (D-564, D-565).

(b) *Upheld, with a late payment beside it.* $1,000.00 is disputed beside an undisputed $500.00, which is paid six days late. When the claim is upheld, all $90.40 of interest comes back and the late fee of $25.00 stays. Read strictly, $28.00 of that interest was owed on the late $500.00; the issuer forgoes it (D-563).

The rules in short: the disputed amount stays in the balance but is left out of the minimum and of the past-due test (D-120, D-124); upheld or undecided, it is credited in full with the fees and interest it caused (D-123, D-134, D-272); undecided means past the second full cycle, at most 90 days (D-573); a billing error must be claimed within 60 days of the first statement that shows it, unauthorized use at any time (D-127, D-572); the cardholder owes nothing for unauthorized use (D-139).

**3. What was ruled.** Julian accepted the frame on 28 December (D-120 to D-127). The rest is the author's and the coordinator's, not seen by Julian. Left out for good: the cardholder's claims and defences against the issuer about a merchant's goods (D-577), and four of the seven kinds of billing error (D-268). The past-due mark stays after a dispute credit (D-571).

**4. What the documents say.**
- Rules 6.3, "Limitation of Liability of Cardholders for Unauthorized Use": the issuer must not hold a cardholder liable for a transaction he did not authorize, if he took reasonable care of the card and reported its loss promptly. The card year's "nothing" **agrees**; it does not model the two conditions.
- Rules 6.2.3: the issuer must have a dispute procedure and charge back within 60 days where it can (item 3).
- The rest is Regulation Z, 12 CFR 1026.12 and 1026.13. *Read in the regulation's text:* a notice counts when it is received within 60 days after the issuer sent the first statement that shows the error (1026.13(b)(1)); the issuer resolves it within two complete billing cycles and at most 90 days (1026.13(c)(2)); meanwhile it may not try to collect the disputed amount or the charges on it (1026.13(d)(1)), nor report it as delinquent (1026.13(d)(2)), and the cardholder's holding it back may not cost interest or fees on the rest (comment 13(d)(1)-3). After a denial a cardholder who was within the interest-free period when he gave notice gets a time equal to that period to pay without further interest (1026.13(g)(2), comment 13(g)(2)-1); the ten days are the least time before the unpaid amount may be reported as delinquent (1026.13(g)(3)). Unauthorized use costs the cardholder at most $50.00 (1026.12(b)(1)(ii)), an issuer need not claim even that (comment 12(b)-2), and this protection has no time limit (comment 12(b)(3)-3). The card year's rules match these. On a missed deadline the first version of this page was wrong: comment 13(c)(2)-2 says that an issuer which does not finish in time "generally must credit the disputed amount and related finance or other charges", and that it may not take a credit back on evidence found after the time limit. So the card year's credit on silence is what the comment asks, not a favour.

**Judgement: agrees with Rules 6.3 and with the regulation's text** (12 CFR 1026.12(b), 1026.13(b) to (g) and the comments named), in what the card year models. What it leaves out it names: claims and defences about a merchant's goods (1026.12(c)), four of the seven kinds of billing error, the notices. One point would contradict 1026.13(d)(2) if the card year reported to a credit bureau: a past-due mark that stands beside a disputed amount must not reach a credit report (D-571). The card year sends no reports, so nothing is contradicted yet and no money moves.

**5. Who bears it.** The issuer, in each doubtful case: $78.05 and $28.00 above. (*Read in the regulation's text:* the $78.05 is not a favour where the cardholder had an interest-free period when he gave notice, comment 13(g)(2)-1; the $28.00 is one, since charges that would have come without the dispute may stay, comment 13(d)(1)-3.) The cardholder only by what is left out: no right to withhold payment for faulty goods. How often: 20 posted charges in 1,000 are disputed by the generator's defaults.

**6. Recommendation.** Keep the rules. The reader of 31 December found that the requirement lines on refunds and disputes had been checked by one program only, written by their own author. See that this is cured before version 11 is built; I did not check whether it has been. Say in the text that a past-due mark on disputed money is not a report. Confidence: medium-high. Cost: text only.

**7. Asked of the specialist.** When the issuer misses the 90 days, must it credit the whole disputed amount, or does it only lose the right to collect $50.00 of it: which? (*Read in the regulation's text:* comment 13(c)(2)-2 says it generally must credit the disputed amount. The $50.00 is in the statute, 15 U.S.C. 1666(e), which 1026.13(d)(3) names and which is not among the documents. The question that is left: is there a case in which an issuer that missed the time need not credit?)

## 14. A refund and a dispute about the same purchase

*Register: D-506, D-509, D-578 to D-580, D-751, D-764, D-815, D-897, D-898, D-900, D-906. Calls 39 and 40. Versions 9 and 11 together, and 23. Not built.*

**1. The question.** The issuer credits a cardholder after a dispute, and the merchant then refunds the same purchase, or the other way round. How much may the cardholder keep in all, and who gives back the rest?

**2. The smallest cases.**

*Case C2, the surplus rule (D-815).* $600.00 is charged. A dispute about $300.00 is upheld and credited. The merchant then refunds $400.00.

| Reading | Taken back from the cardholder | The cardholder has back | Who is out |
|---|---|---|---|
| only what credit and refund together exceed the purchase (ruled) | $100.00 | $600.00 of $600.00 | the issuer keeps a loss of $200.00 of its credit unless a chargeback recovers it |
| the lesser of refund and credit | $300.00 | $400.00 | nobody, if the refund answered the same complaint; the cardholder, if it did not |

*Played: both models give all 13 hand values.*

*Case C3, the cap (call 39, D-897).* A purchase of $2,000.00 is charged in two parts of $1,000.00. The first part is disputed and then refunded. The claim is upheld. Without the cap the dispute credits nothing when the verdict comes before the second part is charged, and $1,000.00 when it comes after: the same claim and the same refund, $1,000.00 apart. With the cap it credits nothing in both, and $1,000.00 is owed for the part nobody disputed. *Played (cases C3a and C3b): both models give all 11 hand values of each: nothing credited and $1,000.00 owed, whichever comes first.*

A case the register keeps and names (D-906), not played by me: a stay charged under two numbers, refunded under one and disputed under the other gives back $350.00 for a purchase of $250.00.

**3. What was ruled.** The surplus rule by the coordinator (D-815), over the disputes inspector's "lesser" rule. The cap by the coordinator on 31 December (call 39, D-897), on the reader's finding. Not seen by Julian. One effect of the cap stays and is named in the text, in the cardholder's favour: two disputes of $600.00 and $400.00 on one purchase, with a refund of $300.00 and a later part of $300.00 or more, credit $600.00 and $400.00 where $600.00 and $100.00 would be right (the register's case; the entry gives no more of it).

**4. What the documents say.** The overview guide, §6.1, says only that a cardholder credited twice, once by a chargeback and once by the merchant's refund, is no case for a complaint to the network (a compliance case); it does not say how the double credit is put right. TPR 2.20: a party unjustly enriched by an error repays the one that bore the loss. *Read in the regulation's text:* comment 13(c)(2)-2 to 12 CFR 1026.13 speaks to it. When a cardholder has received more than one credit for the same billing error, the issuer may take back what it credited itself, "provided that the total amount of the remaining credits is equal to or more than the amount of the error and that the consumer does not incur any fees or other charges as a result of the timing of the creditor's reversal". Its example is a $100.00 dispute credit taken back once the merchant's $100.00 credit has posted. In case C2 the error is $300.00: the surplus rule leaves the cardholder $600.00 and the lesser rule $400.00, so both keep the floor. The comment does not say when a merchant's refund is a credit for the same error.

**Judgement: covered in part by the regulation's text.** Comment 13(c)(2)-2 allows the issuer to take back a double credit and sets two conditions: the cardholder keeps at least the amount of the error, and the taking back costs him no fee or interest. Both readings of C2 meet the first. Whether the card year meets the second (no interest and no late fee caused by the day on which the credit is taken back) was not checked. **Not covered:** a refund names a purchase and not a complaint, so no document says which of the two readings of C2 is right.

**5. Who bears it.** Under the surplus rule the issuer: up to the whole dispute credit ($300.00 in C2, of which it recovers $100.00). Under the lesser rule the cardholder, where the refund was for something else.

**6. Recommendation.** Keep both rulings. The surplus rule can never leave a cardholder with less than he was found to be owed; the other can. Keep the cap: without it the day of a verdict moves $1,000.00. Confidence: medium. Cost: text and models.

**7. Asked of the specialist.** An issuer has credited $300.00 after a dispute, and the merchant then refunds $400.00 of the same $600.00 purchase. How much does the issuer take back from the cardholder: $100.00, $300.00 or nothing?

## 15. A payment comes back on an account that has a dispute

*Register: D-910, D-911, D-938, D-941, D-942, D-944 to D-947. Calls 40, 41 and 42. Versions 11 and 15 together. Not built. The reader of 1 January found this part not ready to build; the corrections of call 42 are on the line since (commit `7d935085`, which I read), and a second reader is at work.*

**1. The question.** A cardholder disputes a charge and is credited, with the interest the charge had caused. A payment of his then comes back. Does he end where the same account would have ended had the payment never been sent, in interest and in late fee?

**2. The smallest case.** 36.5% a year, no late fee. $1,000.00 bought on 1 January, nothing paid. Statement of 1 February: $1,031.00. On 5 February the cardholder disputes $600.00 of the purchase. He pays $800.00 on 10 February. On 20 February the dispute is decided for him: $600.00 is credited, and $18.60 of interest with it. The account is $387.60 in credit, and the cycle's interest so far falls to nothing (case D3a).

Now add a payment of $10.00 on 11 February that comes back on 25 February (case D3b). By the ruling the account should end as in D3a. It does not. When the payment comes back, the program forms the cycle's interest again from each day's balance: 329,920 cent-days, **$3.29**. The account without the payment owes nothing for that cycle, because there the dispute's credit had set the cycle's sum to nothing. This is the stated exception, requirement line `PAY-219`.

By hand I reproduce the register's figures for this case: 1,055,800 cent-days on 20 February, 329,920 after the return, a balance of $387.60 in credit. *Played: both models give all hand values of both cases.*

The price over drawn runs: call 42 gives $0.60 in its own smallest case (example PB18) and $1.40 in the worst run then drawn (D-942). The joining agent's later report gives **$7.61**, at seed 202080 (`call-42/REPORT.md`, section 4). *My run of that seed: the account with the returned payments ends $7.61 worse than the same account without them (balances of $1,897.88 and $1,905.49 in credit). The figure is confirmed. The drawn rate of that run is 99.99% a year, which is why it is so large.*

**3. What was ruled.** Coordinator, 1 January, not seen by Julian. Call 40: the interest is that of the same account without the payment; disputed money bears no interest while the dispute is open (D-910); a late fee that a dispute had given back is charged again when the payment that had met the minimum comes back, as an exception to one fee a cycle (D-911). Calls 41 and 42: two kinds of case in which that equality fails are written as stated exceptions with a value, and not cured (D-941, D-942). Other readings: keep returns away from accounts with a dispute; change version 11 so that the equality holds everywhere, against the cardholder by the same cents.

**4. What the documents say.** Nothing in the network's documents. *Read in the regulation's text:* 12 CFR 1026.13(e)(1) has the issuer credit the disputed amount "and related finance or other charges"; 1026.54(b)(2) frees an adjustment of interest after a returned payment from the limits of that section; a late fee for a minimum that a returned payment had met is allowed, once (comment 52(b)(2)(ii)-1.vii). Neither section speaks of a dispute and a returned payment together.

**Judgement: not covered.** The amounts are cents to a few dollars; the weight is that the rule is hard to state and the reader found it not ready.

**5. Who bears it.** The cardholder, $3.29 in the smallest case and up to $7.61 in a drawn run, against the account that never sent the payment. How often: the report counts 14 such runs in 9,000 drawn without a late fee.

**6. Recommendation.** Keep the equality as the rule and the exceptions as named limits in the owner's list, with $7.61 and not $1.40 as the price. The five corrections of D-944 are on the line at the commit I read; one of the errors had charged $20.21 of interest that was not owed on a return of $10.00. Build versions 11 and 15 only after the second reader has judged them. Confidence: medium. Cost: text and both models.

**7. Asked of the specialist.** Does an issuer's system judge a dispute credit again when a payment of the same account is later returned: yes or no?

## 16. A second interest rate: promotional and deferred-interest offers

*Register: D-365 to D-383, D-644 to D-654, D-848 to D-850, D-362, D-633, D-920 to D-923, D-943, D-947. Version 16. Not built.*

**1. The question.** An account carries a second balance at an offer rate, or with interest deferred: charged in full if the balance is not paid off by the offer's end. How are payments divided between the two balances, what falls due when the offer ends with a cent left, and what becomes of interest saved up on goods that were returned?

**2. The cases.** The text's own, as the register states them. The line's examples RO1 to RO9 play an offer beside refunds, take-backs and stand-in: all 98 examples of the page, 1,632 values, come out on both models (`joined_rows.py`, run by me). The figures below I did not rework by hand.

| Case | Under the ruling | Other reading |
|---|---|---|
| $300.00 bought on a deferred offer, $25.00 paid each month, $150.00 left on the last day (D-382, D-644) | $48.17 of saved-up interest is charged; the next minimum is $50.15; a cardholder who pays $25.00 as usual gets a late fee of $30.00 | interest only on what is left; the interest spread over later minimums |
| $600.00 deferred, $150.00 more posted on 14 July, $500.00 paid on 20 July, in the offer's last two cycles (D-651) | the payment is divided by the last statement's balances; $150.00 of the offer stays unpaid and $62.66 is charged | divided by the balances of 20 July: $0.00 |
| $1,000.00 at a 0% offer; the cardholder pays only his $99.99 of new purchases (D-652) | the minimum goes to the lower rate first; interest $65.44 | the dearer balance first: $42.55 |
| $600.00 of goods on a deferred offer, refunded in full after 151 days, one cent of another purchase left at the end (D-922) | **$59.57** of interest on goods that went back | given back: $0.00 |
| the payment that completed an offer comes back after the offer's end (D-633) | $75.74 is charged, if the return comes within 60 days | not charged |

**3. What was ruled.** Julian approved the area (D-365). The coordinator, on 30 December, ruled the rest, among it that deferred interest on returned goods is taken off again (D-381). At the join with refunds the joining agent wrote the opposite (D-922), because the refunds rules give back no interest; so an author's choice overturned a ruling, and no call decided between them. Not seen by Julian.

**4. What the documents say.** Nothing in the documents here. The rules are 12 CFR 1026.53 and 1026.55; 1026.54 is not about deferred interest (comment 54(a)(1)-2.i). *Read in the regulation's text:* what is paid above the minimum goes "first to the balance with the highest annual percentage rate" (1026.53(a)); in the two billing cycles before a deferred-interest period ends it goes to the deferred balance first (1026.53(b)(1)(i)), and a cycle does not count as one of the two when the period ends before the due date in it (comment 53(b)-2); the issuer may apply the minimum as it likes (comment 53-1). The issuer may divide by the balances of the day the last cycle ended, of the day the payment is credited, or of a day between (comment 53-2). The comment makes no exception for a purchase posted inside the last two cycles, and its second example sends what is left over to a purchase made since the statement; no sentence speaks of a deferred-interest purchase, so the text's open question (D-848) stays one for the specialist. Interest saved up may be charged at the end only when the period was six months or longer and was disclosed before, and never when the balance is paid in full by the end (1026.55(b)(1), comment 55(b)(1)-3). The regulation does not speak of goods that are returned. One departure is recorded: an offer is dated by the request and not by the day the amount posts. For a purchase with an estimated hold comment 55(b)-4 says that "the date of the transaction for purposes of § 1026.55 is the date on which the card issuer receives the actual transaction amount from the merchant" (D-653).

**Judgement: agrees with the regulation's text** (12 CFR 1026.53(a), (b)(1)(i), comments 53-1 and 53-2, 1026.55(b)(1)) in the order of payments, where the rulings take the order least favourable to the cardholder that is allowed. They **contradict** it in D-653 (comment 55(b)-4) and, where a time signal is missing, in D-650 (1026.53(b)(1)(i)). Interest on returned goods is **not covered** by the regulation.

**5. Who bears it.** By the generator's defaults 250 accounts in 1,000 get an offer. The cardholder bears the difference in every row: $48.17, $62.66, $22.89 more in the third, $59.57, $75.74.

**6. Recommendation.** Restore the ruling D-381: interest saved up on goods that went back is not charged. Divide a payment in the last two cycles by the balances of the day it is credited. Spread deferred interest that falls due over the minimums as other interest is, or say on the statements before that the next minimum will hold it (the text does the second). Confidence: high on the first, medium on the others. Cost: text and models; the first needs a rule in version 16 and changes example RO6.

**7. Asked of the specialist.** Goods bought on a deferred-interest offer are returned and refunded in full, and the offer is later not paid off because of another purchase. Is the interest saved up on the returned goods charged: yes or no?

## 17. The issuer answers after the network has already answered for it

*Register: D-401 to D-412, D-662 to D-664, D-902, D-903. Version 17. Not built.*

**1. The question.** The network has approved or refused in the issuer's place, and the issuer's own answer arrives afterwards. Which answer stands, and is the issuer told that it was late and what the network said?

**2. The smallest case.** By hand only, from the text's table (stand-in completed, §7). $500.00 of credit is left.

| What happened | Rule of the card year | If the issuer is *not* told what the network said |
|---|---|---|
| the network approved $200.00; the issuer says yes, late | the issuer reserves $200.00 at once; a next request for $400.00 is refused, rightly | it cannot tell this yes from the one below |
| the network refused $250.00; the issuer says yes, late | nothing is reserved; a next request for $400.00 is approved, rightly | reserving on every late yes refuses the $400.00 for a purchase that never took place; reserving on none approves $400.00 after the $200.00 above, $100.00 over the limit |

**3. What was ruled.** Coordinator, 30 December, not seen by Julian: the network's answer always stands (D-401); the issuer is assumed to be told at once that it was late and what the network answered (D-402, D-403, "facts still to be found out"); a late yes reserves credit only where the network approved too (D-404).

**4. What the documents say.** TPR 2.3: when the issuer's answer is not received in time, the request times out and goes to stand-in. TPR 2.2.2: the issuer is liable for what stand-in authorizes. No document here says what becomes of the issuer's late answer or what the issuer is told; the message guides that would say so are named in the TPR and are not here. *From memory, not from a document here, to be confirmed by the specialist:* the network answers a late approval with a reversal advice to the issuer, and reports each stand-in decision by an advice, so the issuer does learn both things.

**Judgement: agrees** that the network's answer stands. The two assumed facts are **not covered**.

**5. Who bears it.** The issuer, if the assumptions are false: up to one stand-in approval above the limit ($100.00 in the case), or a cardholder refused for credit that is free.

**6. Recommendation.** Keep, and get the two facts confirmed before version 17 is built; the whole of §7 of that text rests on them. Confidence: medium-high. Cost: text only.

**7. Asked of the specialist.** When an issuer's authorization response arrives after the network's timer, does the network tell the issuer (1) that it was late and (2) what stand-in answered: yes or no for each?

## 18. Purchases nobody can prove, lost cards and virtual cards: who bears the fraud

*Register: D-139, D-257, D-441, D-446, D-541, D-549, D-592, D-593, D-596, D-600, D-707 to D-711, D-724, D-792, D-821, D-862, D-866. Versions 10, 12, 20 and 21. Not built.*

**1. The question.** A purchase is approved although the card was only swiped, typed or kept on file, with no proof that the cardholder made it. When it turns out to be fraud, who bears it: the issuer, or the merchant's bank? 

**2. The cases.** The register's own; none was played by me, and each is a plain statement of a rule, not arithmetic.

| Case | What the card year does |
|---|---|
| a forger's chip request for $50.00 is refused; he swipes the same card (D-541) | approved on available credit alone |
| a card is lost and reported; a stranger types its number for $80.00 (D-592) | approved: a card's own number cannot be ended or blocked in any version |
| a virtual card has $50.00 left; $500.00 is asked without naming the virtual number (D-593) | approved as a request of the card itself |
| a virtual card approved for $100.00 is charged $250.00 (D-596) | $250.00 is posted |
| ceilings from version 20 (D-441, D-710) | $500.00 swiped, $200.00 typed, $1,000.00 on file, $500.00 online for one purchase, and a count of points for each cycle that ends such purchases when it is used up; a thief who types gets at most $9,999.90 a cycle, and $25,499.90 with a slow issuer (item 7) |
| one card number given to two accounts (D-724) | the second holder's purchases are charged to the first account |

**3. What was ruled.** Julian, 28 December: a swiped or typed card is believed (D-541). Coordinator and authors, not seen by Julian: the rest. The figures of D-710 are called invented. No entry of the register says who bears unauthorized use between the issuer and the merchant's bank; the two reading agents who indexed the register for me both report this.

**4. What the documents say.**
- Rules 6.3: the cardholder is not liable for unauthorized use. So between cardholder and issuer the issuer bears it; the card year agrees (D-139). *Read in the regulation's text:* Regulation Z allows the issuer at most $50.00 from the cardholder, and nothing for use after he has told the issuer (12 CFR 1026.12(b)(1)(ii)); it says nothing on how the loss is divided between the issuer and the merchant's bank, nor on how fast a card must be blocked.
- The overview guide, §4, names fraud-related chargebacks: chip liability shift, no cardholder authorization, questionable merchant activity. Their conditions are in the Chargeback Guide, which is not here. TPR Appendix D names chargeback codes that are barred or allowed at unattended terminals and defines none.
- TPR 2.2, as the text of version 10 reads it: nothing makes a US issuer decline a swiped or typed request.
- No document here says how fast a lost card must be blocked.
- *From memory, not from a document here, to be confirmed by the specialist:* a fraudulent purchase made without the card present and without the network's authentication is charged back to the merchant's bank, and a counterfeit swipe of a chip card at a terminal that cannot read chips likewise. The chargebacks text of version 23 has no fraud ground at all, so in the card year the issuer bears every fraud.

**Judgement: agrees with Rules 6.3. Not covered:** the ceilings, and the split of fraud between issuer and merchant's bank, which the card year does not model.

**5. Who bears it.** In the card year always the issuer: up to $9,999.90 a cycle for one stolen number, and $25,499.90 when stand-in adds to it (item 7). In the market the merchant's bank bears most fraud without the card present.

**6. Recommendation.** Let a card number be blocked: it is the largest gap, by the inspector's own word, and version 21 already gives numbers a life. Decide knowingly whether version 23 gets a fraud ground; without one the year overstates an issuer's fraud loss. Confidence: high that both are gaps; they are additions, not reversals. Cost: text only.

**7. Asked of the specialist.** A purchase made by typing a stolen card number, without authentication, is approved by the issuer. Who bears it after the cardholder complains: the issuer or the merchant's bank?

## 19. Accounts opened in the year, and a credit limit that is cut

*Register: D-416, D-423 to D-427, D-688, D-695, D-779, D-857, D-948. Versions 18 and 24 (24 on its own branch, `cc/changes-text`, not joined). Not built.*

**1. The question.** (a) From which day does a new account get statements? (b) When the issuer cuts a limit below what is owed or approved, do the approvals stand, and is there a fee? (c) Which duties of an issuer at opening and at a change of limit are left out?

**2. The cases.** The register's own, not played by me.

(a) An account is opened on 31 December with cycle day 3, and $100.00 is bought on 2 January. If the program that opens accounts is down until 5 January, the first statement comes on 3 February and not on 3 January (D-688). In hostile hand-made inputs the ruled reading loses the first statement for 5 of 2,219 accounts, all five of which owed money (D-857).

(b) An account owes $600.00 and has $200.00 approved, under a limit of $1,000.00. The limit becomes $700.00. The approval stands; $800.00 is owed after the charge; no fee; nothing more can be spent until the debt is below $700.00 (D-779).

**3. What was ruled.** Coordinator and authors, not seen by Julian: the opening day is the day the opening message states (D-857); a cut cancels no approval and brings no fee (D-423, D-779). Left out and named: the check of the cardholder's ability to pay at opening and before a raise (D-416, D-427), the disclosures at opening (D-695), the notice of adverse action after a cut (D-426).

**4. What the documents say.** Nothing in the documents here, except Rules 6.2.2: the issuer gives reasonable notice before it suspends or closes an account. *Read in the regulation's text:* a statement is owed "for each billing cycle at the end of which an account has a debit or credit balance of more than $1 or on which a finance charge has been imposed" (12 CFR 1026.5(b)(2)(i)); the first cycle need not be as long as the others (comment 2(a)(4)-3), but no words free it from the statement. An issuer may not open an account or raise a limit unless it considers the cardholder's ability to make the minimum payments (1026.51(a)(1)(i)). It may charge no fee for a purchase above the limit without the cardholder's consent (1026.56(b)(1)), and after it has cut a limit it must give 45 days' notice before any such fee or a penalty rate (1026.9(c)(2)(vi)); the card year has neither. The disclosures at opening are 1026.6(b), due before the first purchase (1026.5(b)(1)(i)). The texts cite all of these rightly. The limit on fees in the first year, 25% of the credit limit (1026.52(a)(1)), does not count late fees (1026.52(a)(2)(i)); the card year charges no other fee, so nothing is left out in money, and the rules text already says so (`rules-design.md` §13). The notice after a cut is Regulation B, which is not among the documents: not verified.

**Judgement: not covered** by the network's documents. **By the regulation's text**, (a) can leave out a statement that 12 CFR 1026.5(b)(2)(i) requires, in hand-made inputs only, and (c) leaves out the duties of 1026.51(a) and 1026.6(b), knowingly; (b) agrees with 1026.56.

**5. Who bears it.** (a) the cardholder of a late-found account: a statement and its due day move by a month. (b) the issuer carries $100.00 above the new limit without a fee. (c) nobody in the year; a real issuer would be in breach.

**6. Recommendation.** Keep; say in the owner's list that the card year's issuer opens accounts and changes limits without the checks a real one must make. Confidence: high. Cost: none.

**7. Asked of the specialist.** After a cut of the limit below the balance, may the issuer decline the charge of a purchase it approved before the cut: yes or no?

## 20. Which merchant's bank is owed a charge

*Register: D-435 to D-439, D-700 to D-704, D-860. Version 19, on its own branch (`cc/acq-text`), not joined. Not built. No money moves in this version: it keeps a position for each bank.*

**1. The question.** A charge arrives that names another shop than the one the purchase was approved for, or comes through a bank that is not the shop's. Which bank is owed the money?

**2. The smallest case.** By hand only. Shop 77 is approved for $100.00. A charge of $100.00 arrives that names shop 78, whose bank is another.

| Reading | Cardholder | Bank of shop 77 | Bank of shop 78, which sent the charge |
|---|---|---|---|
| the approved shop's bank is owed (ruled) | owes $100.00 | is owed $100.00 it never asked for | is owed nothing |
| the bank that presents is owed | owes $100.00 | nothing | is owed $100.00 |

A second case (D-860): a final charge of one cent from another shop takes the place of the true charge of $100.00, which then counts as a repeat and is lost; the cardholder pays $0.01.

**3. What was ruled.** Coordinator, on the author's advice, not seen by Julian: the approval is the one record of who was meant, so its bank is owed (D-700); a charge from the wrong bank is set aside until the right bank sends it (D-701); a refund from the wrong bank is credited all the same (D-702).

**4. What the documents say.** Rules 3.3, item 2: an issuer accepts and pays for transactions received from another customer of the network. TPR 2.18.1: each customer balances its clearing against the network's daily net settlement. TPR 2.20: a party enriched by an error repays the one that bore the loss. No passage speaks of a charge from a bank that is not the merchant's; the text says so itself.

**Judgement: not covered.** Rules 3.3 leans the other way: the issuer pays for what it received, which is the charge of the bank that presented it. The register expects that objection (D-860).

**5. Who bears it.** The merchant whose bank is not the one booked. No real money: positions only.

**6. Recommendation.** Book a charge to the bank that presented it, and let the wrong shop's charge be a matter between the banks (TPR 2.20). Confidence: medium. Cost: text only; version 19 is not joined.

**7. Asked of the specialist.** A clearing record names a different merchant from the authorization it matches. The issuer's settlement for it goes to: the bank that presented the record, or the bank of the authorized merchant?

# Rulings I would change

Proposals only. Each is argued in its item; nothing here is decided.

| # | Ruling | Proposal | Item |
|---|---|---|---|
| 1 | D-525: a first part that overtakes the network's report ends the approval | hold the rest when the report arrives (reading B), before version 7 is built | 8 |
| 2 | D-632, D-840: a statement paid in full and in time bears interest when an earlier payment comes back | the kinder reading; it need not turn together with version 8's rule | 12 |
| 3 | D-922: interest saved up on a deferred offer is charged on goods that went back | restore the coordinator's own ruling D-381: it is not charged | 16 |
| 4 | D-489: 30% above the approval passes for every purchase | only for the kinds of sale TPR 3.3.1 names, and never after a final authorization | 3 |
| 5 | D-497, D-770: the issuer decides a dispute first and charges back afterwards, with no duty within 60 days | send the chargeback by day 60 of the cardholder's notice (Rules 6.2.3) | 3 |
| 6 | D-494, D-495, D-760, D-761: interest and late fee stay on a charge the issuer itself contested and won | give them back with the credit | 3 |
| 7 | D-711, D-863: stand-in approvals stay outside the fraud limits | count them towards the limits once the issuer has been told of them | 7 |
| 8 | D-472, D-743: a waived late fee still makes the next one the repeat fee | do not count it | 2 |
| 9 | D-700: the approved shop's bank is owed a charge that another shop sent | the bank that presented it is owed | 20 |
| 10 | D-651, D-848: in an offer's last two cycles a payment is divided by the last statement's balances | by the balances of the day it is credited | 16 |
| 11 | D-326: the day for a take-back counts from the step that credited the refund | from the refund's own date where that is earlier | 4 |
| 12 | D-305: a $1.00 approval at a fuel pump is held as $1.00 | hold what TPR 4.10.1 advises, or leave fuel out | 5 |
| 13 | D-317, D-884, D-914: a payout keeps back part of a credit balance for approvals not yet charged | no proposal until the specialist has answered; if a pending authorization may not delay a refund, all three fall. D-358, the hold on a payment not yet collected, I would keep | 1 |

# Questions nobody has asked yet

I searched the register for each; none has an entry. The first seven bear on versions 6 to 10.

1. **Version 6. Does stand-in refuse an account the issuer has closed or blocked?** The card year's network approves for an account that is not open (D-066). *From memory, to be confirmed:* issuers list blocked accounts with the network for exactly this. Asked of the specialist: is an issuer liable for a stand-in approval on an account it had listed as blocked: yes or no?
2. **Version 6. Are purchases without the card present approved in stand-in at all, under the defaults for US credit?** The card year has one set of limits for every kind of purchase; TPR 2.2.2 has them by category, and the Canada section gives card-not-present its own floor.
3. **Version 7. A merchant charges twice by mistake under two request numbers.** The second charge has no approval and is posted in full (item 6). Nothing but a dispute four versions later takes it back. Is a clearing reversal by the merchant, which the TPR knows for refunds (2.11.1), needed for purchases too?
4. **Version 8. The daily rate in a leap year.** The card year plays 2028, which has 366 days, and divides the yearly rate by 365 (D-246 says "a 365-day year" and no entry asks). A balance carried all year costs 366/365 of the stated rate: $0.66 more on $1,000.00 at 24%. Asked: yearly rate divided by 365 or by 366 in a leap year? (*Read in the regulation's text:* for the rate an issuer discloses, the variance that 29 February brings "may be disregarded", comment 14(a)-6. So dividing by 365 is allowed; which is usual is still a question.)
5. **Version 8. Is the minimum that was missed added to the next minimum?** The card year's minimum is 1% of the balance plus interest plus late fee, at least $25.00. It does not add the amount past due. In case B2 the second minimum is $66.76; with the missed $25.00 added it would be $91.76. *From memory, to be confirmed:* issuers usually add the past-due amount. It also raises the cap of the next late fee. (*Read in the regulation's text:* comment 52(b)(2)(ii)-1.i shows both ways as lawful, a next minimum that holds the missed one and the fee, and one that holds neither.)
6. **Versions 8 and 9. A due day on a weekend or holiday.** The register never mentions weekends. *Read in the regulation's text:* when the issuer does not receive or accept payments by mail on the due date, a payment received the next business day is not late (12 CFR 1026.10(d)(1)); an issuer that takes payments by another way on the due date need not treat such a payment of the next day as in time (1026.10(d)(2)). The card year receives payments every day, so it is within the rule. The rules text says so (`rules-design.md` §11, house rule HR-26); the register does not.
7. **Version 10 and 23. Who bears fraud between the issuer and the merchant's bank?** No entry says (item 18).
8. **All versions. An account that never pays.** Interest and late fees run to the end of the year on a debt nobody will collect. No entry asks when an issuer stops charging or writes the debt off. *From memory, to be confirmed:* banks charge off card debt after about 180 days past due and usually stop adding fees then.
9. **Version 14. Is the payout itself a "debit" that can take an account above its limit on the day a held charge posts?** This is item 1 seen from the other side; the texts treat the payout like a purchase, and no source is given for that.

# Errors I found in a text, a model or the register

For `gym/card-year/BREAKS.md`, the project's list of errors found, if the coordinator takes them. I changed nothing.

None of these is an error of a model that a seed shows; they are errors of wording and of record. Where I give a smallest case, it is the one to write down.

1. **The register holds two opposite rulings on one question, both as standing.** D-381 (coordinator): interest saved up on a deferred offer is taken off again when the goods go back. D-922 (the joining agent): it is charged. The line follows D-922 (example RO6, requirement line `REFUND-092`). Smallest case: $600.00 of goods on a deferred offer, refunded in full after 151 days, one cent of another purchase left on the offer's last day: $59.57 is charged; $0.00 by D-381. No seed. Neither entry is marked as overtaken by the other.
2. **The register's price for the exception `PAY-219` is too low.** D-942 gives $1.40 as the worst drawn run. The joining agent's report gives $7.61 at seed 202080, version 15, late fee 0 (`joined_payouts.py without 1 202080 15`; `call-42/wo.py 202080 15 0`). I ran both commands: 761 cents, confirmed. The rate drawn in that run is 99.99% a year.
3. **D-863 describes the wrong case.** Its text says the late approval is one where "the network had not approved". By the line's text a late yes has an effect only where the network *did* approve (stand-in completed design §5.3; entry-limits design §2, "a late yes uses no points", points being the count behind the fraud limits of version 20). The figure $25,499.90 needs the network's approvals. The ruling itself is not in doubt, its description is.
4. **D-745 states a case that cannot be.** "$1,000 gives 30 months at the minimum and $549.42 for the 36-month plan." In the statement text's notes the case is a balance of $549.42 at 24% with a minimum of $54.91: 30 months, $730.96 paid in all, and $21.56 a month for 36 months (`out/statement/text/NOTES.md`, row L6). I checked the last figure by the annuity formula: $21.55 to $21.56.
5. **Two design texts each leave the same hole to the other.** The chargebacks design §5.2 (branch `cc/cb-text`): a large charge after a payout "is for the rules of credit balances to prevent". The credit-balance design §9 (the line): "closing it belongs to the charge and not to the payout". Call 38 names the chargebacks text as owner; that text has not been changed to say so.
6. **D-880's "1,525.00 owed" needs a sentence.** It is $1,500.00 and a late fee of $25.00 after a missed minimum. The entry does not mention the fee, so the figure looks like an error and is not.
7. **The register is behind the line.** D-939, D-940, D-942 and D-944 say "ruled, not carried out" or "not tried", and no entry names the commit that carried them out. The line at `7d935085` carries all of them (`vfinal/join/steps/call-42/REPORT.md`, section 1; examples CD14 to CD19, PB15 to PB20, OA7, RO9, which both models give in my run).

The two reading agents who indexed the register for me list 24 places where an entry's figures do not agree with themselves or with another entry (`REGISTER-INDEX-A.md` and `REGISTER-INDEX-B.md` beside this page, last two sections of each). Number 4 above is among them, and I checked it. A second is no error. The indexer read D-918 as rejecting what D-613 and D-837 choose. All three entries mean the same, and the line does it: of a payment that can still come back, at most one credit limit is paid out (`PAYOUT-037`, `PAY-192`; example PB1, which both models give). A third, D-739's "at most $71.97" against D-873's $602.84 and $1,821.89, stands as they say: D-873 is the later and larger figure. The rest I did not check.

# Not verified

- **Regulation Z.** When this page was first written its text was not among the documents. A second agent has since read it (eCFR, issue of 30 December 2026, with Supplement I) and checked every statement about it; `REG-Z-CHECK.md` beside this page lists each claim, its section and the judgement, and says what is still not verified: above all which late-fee amounts are in force, since the court order is not among the documents, and everything that rests on Regulation B, on the statute or on the rules of bank transfers.
- **The Chargeback Guide** and the network's message guides are not among the documents. Every time limit and condition of a chargeback, and what an issuer is told about stand-in, is therefore unconfirmed.
- **The network's documents** were read by two reading agents, who gave me section and line numbers. I read the deciding passages myself at those lines: TPR 2.2.2 (global and US), 2.3, 2.7, 2.8, 2.9, 2.10.1.1, 2.11.1, 2.11.2, 2.13, 2.13.2, 3.15.1, US 3.3.1, 4.10.1; Rules 3.3, 6.2.2, 6.2.3, 6.3; Switch Rules 5.4.2; the day counts and §6.1 of the overview guide; and I searched the three notices for late-fee words. I did not read the rest of their findings at the source.
- **Versions 19, 22, 23 and 24** are not on the joined line. I read their design texts on their branches and played nothing; their own models were not run by me.
- **Cases given "from the register, not played by me"** are the register's figures. I checked the arithmetic only where I say so.
- **How often** a case occurs is taken from the generator's default settings in the world text. I drew no year and counted nothing.
- **The two models are by one author.** Where they agree with my hand figure, three readings of the text agree; that does not show that the text is what an issuer does.
- **The register** was indexed for me by two reading agents (`REGISTER-INDEX-A.md`, `REGISTER-INDEX-B.md`). I read in full only the entries that the two indexes mark as heaviest and those each item rests on. An entry they left out as engineering I have not seen.
- **Not read:** `vfinal/FOR-FIX-ROUNDS.md` beyond a search for money words; the fix pages of the join steps; the texts of versions 10, 12 and 21 (how a card was presented, tokens, card numbers) beyond their register entries.
- **The runs.** All model runs were made on 1 January between 21:10 and 21:29 at the lowest priority, beside other agents' runs; the machine's clock log showed no step backwards before or after. Logs: `batch1.log`, `batch2.log`, `batch3.log` in `~/projects/cy-scratch/brief.I2dd`. Cases: `cases/cases-1.md` to `cases-3.md`; Among the 98 examples are the cases of D-909 (CD7), D-914 (CD13), D-939 and D-940 (CD14 to CD19), D-613 (PB1), D-910 and D-911 (PB9, PB10), D-941 and D-942 (PB18 to PB20), D-922 (RO6) and D-943 (RO9). All 20 of my hand-worked cases have run. 19 came out as worked in every value of the ledger; in three of those (A2, P1, H1) I had named the wrong place for a payout's record, which is no finding. H1 is the case of example PB1: $500.00 of a payment of $999,999.99 leaves on a limit of $500.00, and $500.00 is owed when the payment comes back. The one that did not come out (D2) was my error of one day.
