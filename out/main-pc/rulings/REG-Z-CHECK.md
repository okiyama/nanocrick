# The brief and the project's texts, checked against the text of Regulation Z

Written on the night of 1 January 2027 by a checking agent. It decides nothing. It changed no repository. It changed the brief (`BRIEF-FOR-SPECIALIST.md`, through its `parts/`) only in what the brief says about the regulation; section 1 lists every change.

**What was read.** Regulation Z, 12 CFR Part 1026, with Supplement I (the official comments), from the government's electronic edition (eCFR), issue of **30 December 2026**. It lies in `~/card-year-docs/regz/`, outside every repository; `SOURCE.md` there gives the addresses, the dates and a SHA-256 of each file. I quote it by section and never more than a sentence or two.

**Words.** *The brief*: the page for the specialist. *Item*: one of its 20 numbered questions. *The gaps page*: `docs/intent/gym/card-year/decisions/regulation-z-gaps.md`, the project's list of where it does less than the regulation. *The line*: the branch with the joined texts, read at commit `7d935085`. *Comment 13(c)(2)-2* and the like: a numbered paragraph of Supplement I. *Built*: rules versions 1 to 5 exist as a program; version 6 is built next. *Time signal*: the record in the input that says an hour has passed.

**My four judgements.** *Confirmed*: the text says what the brief or the project says. *Confirmed with a difference*: it does, but not quite; I say how. *Wrong*: the text says otherwise. *Silent*: the regulation does not speak of it, or the deciding document is another one.

## 1. What I changed in the brief

All changes are recorded in `~/projects/cy-scratch/regz.9MUe/tools/fixz_data.py`; the parts as they were are in `before/` beside it. No recommendation on a matter outside the regulation was changed. The summary table's column "My judgement" is built from `assemble.py`, so ten of its rows were changed there.

| Item | Before | After | Why |
|---|---|---|---|
| Head | "Regulation Z is not in the folder"; two marks, "as the project's text reads it" and "from memory" | says that a second agent read the text; the mark is now *read in the regulation's text* | the text is there now |
| Contradictions | four rows "as the project's text reads it" | each row says what the text decides; a new paragraph names two places where "not covered" was wrong | see items 1, 2, 16, 19 and 13, 14 |
| 1 | reading marked as the project's and from memory; "contradicts in all four kept-back parts and in the late credit" | section and comments quoted; contradicts plainly for a payment not yet collected and an unopened account; for approved purchases it turns on whether one is an "intervening purchase"; the late credit is doubtful | 1026.11(a)(2); comments 11(a)-1.i, 11(a)-2, 11(a)(2)-1, 10(a)-2.i |
| 2 | from memory: a web payment counts when authorized | adds: or the next business day, if after 5 p.m. or a later cut-off; judgement now rests on the text | 1026.10(a), (b)(2)(ii), (c); comment 10(a)-2.iv |
| 3 | "not covered: what an issuer does after a lost exchange" | covered for a cardholder who complained: after the time limit the credit may not be taken back | comment 13(c)(2)-2 |
| 6 | no word on the regulation | one bullet: the posting above the limit is allowed, without a fee | 1026.56(b)(2), comment 56(b)(2)-2 |
| 9 | "not covered; agrees as the project reads" | "agrees with the regulation's text"; interest on fees not covered; leap year named | 1026.54(a)(1); comments 54(a)(1)-1, -6.i, 14(a)-4, 14(a)-6 |
| 10 | "$32 and $43 for small issuers"; vacatur stated as fact; "not covered" | $32 and $43 are for other penalty fees of all issuers and for late fees of smaller ones; the vacatur is marked as reported, not documented; "differs from the printed text; what is in force is not verified" | 1026.52(b)(1)(ii); comment 52(b)(1)(ii)-2.i.J |
| 11 | no word on the regulation | one sentence: three business days to credit a refund; silent on the minimum | 1026.12(e)(2) |
| 12 | from memory: returned-payment fee "up to the same safe harbor as the late fee" | printed today $32 and $43 against $8; capped at the minimum due; judgement split into (b) agrees, (c) not settled, (a) not covered | 1026.52(b)(1)(ii); comments 52(b)(2)(i)-2, 52(b)(2)(ii)-1 |
| 13 | from memory: "the law does not say that an issuer that misses its deadline must credit the whole amount" | **wrong, corrected**: the comment says it generally must; the ten days belong to credit reports; "agrees with the regulation's text" | comments 13(c)(2)-2, 13(g)(2)-1; 1026.13(g)(3) |
| 14 | "that comment is not among the documents"; "not covered" | the comment quoted; "covered in part": both readings keep the floor it sets | comment 13(c)(2)-2 |
| 15 | "the texts cite" | sections read; same judgement | 1026.13(e)(1), 1026.54(b)(2) |
| 16 | "the rules are 1026.53 and 1026.54"; from memory | the rules are 1026.53 and 1026.55; the order of payments agrees; D-653 and D-650 contradict; returned goods not covered | 1026.53; 1026.55(b)(1); comments 53-2, 53(b)-2, 55(b)-4, 55(b)(1)-3 |
| 18 | Rules 6.3 only | adds the regulation's $50.00 | 1026.12(b)(1)(ii) |
| 19 | from memory: the citations are right, and the first-year limit on fees "belongs on the list of things left out" | citations confirmed one by one; the first-year limit does not count late fees, so nothing is left out in money | 1026.5(b)(2)(i), 1026.51(a)(1)(i), 1026.56(b)(1), 1026.9(c)(2)(vi), 1026.52(a)(2)(i) |
| Later questions 4, 5, 6 | leap year asked as open; past-due amount from memory; weekends "nobody has said so" | leap year: may be disregarded; both ways of the next minimum are lawful; the rules text does say so (HR-26) | comments 14(a)-6, 52(b)(2)(ii)-1.i; 1026.10(d) |
| Not verified | "its text is not among the documents" | says what was read and what is still open | |

## 2. Which text, and which late-fee amounts

- The text is the eCFR issue of 30 December 2026. The gaps page names the issue of 22 December 2026; no section that matters changed between the two.
- **12 CFR 1026.52(b)(1)(ii) as printed** allows a late fee of **$8**. It allows **$32**, and **$43** for a repeat within six cycles, for other penalty fees of every issuer and for the late fee of a "smaller card issuer" (fewer than one million open accounts; (b)(1)(ii)(E), (b)(3)). This is the text of the rule of 15 March 2024 (89 FR 19128), in the CFR since 14 May 2024.
- **Before that rule** the text had **$30** and **$41**. I read the section as of 1 March 2024 and as of 1 May 2024; and comment 52(b)(1)(ii)-2.i.J of today's text says those amounts held "through May 13, 2024".
- **The three notices** in `~/card-year-docs/mc-docs/` (FR Doc 2024-27553, 2025-22773, 2026-25165) are the yearly threshold notices, effective 1 January 2025, 2026 and 2027. Each leaves the threshold for disclosing a minimum interest charge at $1.00 and adjusts mortgage figures. None mentions 1026.52, a penalty fee or a safe harbor. So they do not bear on the late fee at all; they show only that the Bureau has not adjusted it in three years.
- **The stay and the vacatur.** The Bureau's own page on the rule (saved; last changed 3 June 2024) says the rule "is stayed". That a court vacated it on 15 April 2025 I found in press and law-firm reports only. The Federal Register's list of documents on Part 1026 since 2024 (saved) has no rule on penalty fees after March 2024.
- **What follows.** The printed amount is $8. The card year's $30 and $41 are the amounts of the text before the rule. That they are in force again is an inference from a court order that I have not seen. The project's texts say exactly this.

## 3. Every claim checked

72 claims: **38 confirmed, 14 confirmed with a difference, 3 wrong, 17 silent**. "Silent" includes what another document decides.

| Item | Claim, in the brief's words | Section | Judgement |
|---|---|---|---|
| 1 | the issuer refunds any part of the remaining credit balance within seven business days of a written request | 1026.11(a)(2) | confirmed |
| 1 | comment 11(a)-2 lets it take account of purchases and other debits that come in before the refund has to be made | comment 11(a)-2 | confirmed |
| 1 | an approved purchase not yet charged is not such a debit | comment 11(a)-2 | silent: the comment says "intervening purchases or other debits to the consumer's account" and does not mention authorizations |
| 1 | no exception for pending authorizations, uncollected payments or a changed limit | 1026.11, all its comments; comment 10(a)-2.i | confirmed |
| 1 | a credit that arrives before the seventh business day and is not paid contradicts the regulation | comments 11(a)-2, 11(a)-1.i, 11(a)(2)-1 | with a difference: an issuer may meet its duty by refunding at once, and need not honour a standing order; not clearly a contradiction |
| 1 | contradicts in all four kept-back parts | 1026.11(a)(2) | with a difference: plainly for the uncollected payment; for approved purchases it turns on the row above |
| 2 | a payment is credited as of the date of receipt | 1026.10(a) | confirmed |
| 2 | the cut-off may not be earlier than 5 p.m. on the due date | 1026.10(b)(2)(ii) | confirmed |
| 2 | an issuer that credited late must give back the charge during the next billing cycle | 1026.10(c) | confirmed |
| 2 | a waived fee counts as a violation for the next one | comment 52(b)(1)(ii)-1.i | confirmed |
| 2 | a web payment counts as received when the cardholder authorizes it | comment 10(a)-2.iv | with a difference: the next business day, if after 5 p.m. or a later cut-off |
| 2 | versions 2 to 21 contradict, for a payment received in time and booked late | 1026.10(a), (c); comment 10(a)-2 | confirmed |
| 3 | what an issuer does after a lost exchange is not covered | comment 13(c)(2)-2 | **wrong**: after the time limit a credit for a billing error may not be taken back |
| 3 | interest and late fee on a charge the cardholder never complained about | 1026.13 | silent: without a notice the section does not apply |
| 4 | (no claim) taking back a refund | 1026.12(e) | silent |
| 5 | (no claim) how long a hold lives | searched the whole part | silent |
| 6 | (no claim) a charge above the limit is posted | 1026.56(b)(2), comment 56(b)(2)-2 | with a difference: the regulation covers it and agrees; no fee without consent |
| 7, 8, 17, 20 | (no claims) stand-in, parts, late answers, acquirers | | silent (four rows) |
| 9 | the method is the issuer's choice | comments 54(a)(1)-1, -5 | confirmed |
| 9 | interest may not reach back before the last cycle | 1026.54(a)(1)(i) | confirmed |
| 9 | nor onto the part paid within the interest-free period | 1026.54(a)(1)(ii) | confirmed |
| 9 | comment 54(a)(1)-2.ii.A has the example of interest after payment in full | comments 54(a)(1)-1.i.B, -2.ii.A | with a difference: the example is there; the words that allow it are in 1.i.B |
| 9 | case B1 keeps both limits | comment 54(a)(1)-6.i | confirmed: the comment works the same method |
| 9 | interest on interest and fees is for State law, not Regulation Z | comment 14(a)-4 | with a difference: confirmed for unpaid interest; on fees the text is silent |
| 9 | the notices leave the minimum interest charge threshold at $1.00 | the three notices | confirmed |
| 10 | the notices name no late-fee amount | the three notices | confirmed |
| 10 | printed: $8, and $32 with $43 for small issuers | 1026.52(b)(1)(ii)(A), (B), (E) | with a difference: $32 and $43 are also for other penalty fees of every issuer |
| 10 | stayed in May 2024, vacated on 15 April 2025 | not in the regulation | silent: the stay is on the Bureau's page; the vacatur is not verified |
| 10 | the amounts before were $30 and $41 | text of 1 March 2024; comment 52(b)(1)(ii)-2.i.J | confirmed |
| 10 | $30 and $41 are in force; no adjustment since | | silent: not verified; no adjustment is published |
| 10 | cap at the missed minimum, six cycles, one fee for one missed payment | 1026.52(b)(2)(i)(A), (b)(1)(ii)(B), (b)(2)(ii) | confirmed (two rows: the rule, and the $25.00 cap of case B2) |
| 10 | "not covered; a departure on paper" | 1026.52(b)(1)(i), (ii) | with a difference: it differs from the printed safe harbor; a fee above it must be justified by costs |
| 11 | no law on what a refund does to the minimum | 1026.12(e)(2) | silent; the regulation only gives three business days to credit a refund |
| 12 | 1026.54(b)(2) for the interest after a returned payment | 1026.54(b)(2) | confirmed |
| 12 | 1026.5(b)(2)(ii)(B) against charging a statement paid in time; a real doubt | 1026.5(b)(2)(ii)(B)(1)(ii) | confirmed: the text does not settle it |
| 12 | a returned-payment fee up to the same safe harbor as the late fee, not both | 1026.52(b)(1)(ii), (b)(2)(ii); comment 52(b)(2)(i)-2 | with a difference: not the same amount in today's print; capped at the minimum due |
| 12 | return periods of 60 days and two banking days | not Regulation Z | silent |
| 13 | notice within 60 days of the statement | 1026.13(b)(1) | confirmed |
| 13 | resolution within two complete cycles, at most 90 days | 1026.13(c)(2) | confirmed |
| 13 | no collection and no adverse report meanwhile | 1026.13(d)(1), (d)(2) | confirmed |
| 13 | after a denial, the usual interest-free time, or at least ten days, to pay | 1026.13(g)(2), (g)(3); comment 13(g)(2)-1 | with a difference: the ten days are for credit reports; the interest-free time only for an account that had it at the notice |
| 13 | unauthorized use costs at most $50.00 | 1026.12(b)(1)(ii) | confirmed |
| 13 | a billing error within 60 days, unauthorized use at any time | comment 12(b)(3)-3 | confirmed |
| 13 | the card year's rules match these | | confirmed, for what it models |
| 13 | the law does not say that an issuer that misses its deadline must credit the whole amount | comment 13(c)(2)-2 | **wrong**: it "generally must credit the disputed amount and related finance or other charges" |
| 13 | a past-due mark beside a disputed amount must not reach a credit report | 1026.13(d)(2) | confirmed |
| 14 | taking back a double credit: the comment is not here; not covered | comment 13(c)(2)-2 | **wrong**: covered; allowed if the cardholder keeps at least the amount of the error and it costs him no fee or charge |
| 15 | neither section speaks of a dispute and a returned payment together | 1026.13, 1026.54(b) | confirmed |
| 16 | above the minimum, the highest rate first | 1026.53(a) | confirmed |
| 16 | in the last two cycles, the deferred balance first | 1026.53(b)(1)(i) | confirmed |
| 16 | the issuer may apply the minimum as it likes | comment 53-1 | confirmed |
| 16 | either day for the balances | comment 53-2 | confirmed |
| 16 | does comment 53-2 reach a purchase posted in the last two cycles | comment 53-2 | silent: no exception, and no sentence on it |
| 16 | an offer dated by the request is against comment 55(b)-4 | comment 55(b)-4 | confirmed, for a purchase with an estimated hold |
| 16 | dividing against the cardholder where a time signal is missing is against 1026.53(b)(1)(i) | 1026.53(b)(1)(i) | confirmed |
| 16 | "the rules are 1026.53 and 1026.54" | 1026.55(b)(1); comments 54(a)(1)-2.i, 55(b)(1)-3 | with a difference: deferred interest at the end is 1026.55, not 1026.54 |
| 16 | interest saved up on returned goods | comment 55(b)(1)-3 | silent |
| 18 | who bears fraud; how fast a card is blocked | 1026.12(b) | silent between issuer and merchant |
| 19 | a statement for each cycle that ends with more than $1.00 owed | 1026.5(b)(2)(i) | confirmed |
| 19 | ability to pay at opening and before a raise | 1026.51(a)(1)(i) | confirmed |
| 19 | no over-limit fee without consent | 1026.56(b)(1) | confirmed |
| 19 | Regulation B for the notice after a cut | not here | silent: not verified |
| 19 | the first-year limit on fees belongs on the list of things left out | 1026.52(a)(1), (a)(2)(i) | with a difference: late fees do not count, and the card year has no other fee |
| 19 | a new account can lose a statement that is required | 1026.5(b)(2)(i); comment 2(a)(4)-3 | confirmed |
| Q4 | leap year: nobody has asked | comment 14(a)-6 | with a difference: the regulation answers; the variance may be disregarded |
| Q5 | issuers usually add the past-due amount to the next minimum | comment 52(b)(2)(ii)-1.i | confirmed that both ways are lawful |
| Q6 | a due day without mail; "nobody has said so" | 1026.10(d)(1), (d)(2) | with a difference: the rule is as stated; `rules-design.md` HR-26 does say so |
| Q8 | when an issuer writes a debt off | | silent |

**The four contradictions that rested on the regulation.** Item 2 (built): stands. Item 19: stands. Item 16: stands, both parts. Item 1: stands for the payment not yet collected; for approved purchases the project's reading of comment 11(a)-2 is the natural one, but the comment does not say it; for the late credit the project is stricter on itself than the text requires.

## 4. Findings, by weight

### 4.1 Built versions (1 to 5)

**No wrong reading found.** I checked every citation in `rules-design.md`, `card-year-design.md` §8, the gaps page, `approval-life-design.md`, `mid-year-rule-design.md` and the two decision pages beside them against the text: about 45 citations. The due date (at least 21 days after the statement, the same day each month), the cut-off, the cap of the late fee at the whole missed minimum, the six cycles of the repeat amount, one fee for one missed payment, the "up to" on the statement, the yearly total of fees: each is read rightly, and the built rule does what the paragraph says.

1. **A payment in time, booked late (versions 2 and 3; known, now confirmed in the text).** 1026.10(a), (c). *Case, by hand:* statement $600.00, minimum $25.00 (the greater of $25.00 and 1%), due 24 January. A payment of $25.00 reaches the issuer on 24 January at 23:59:59 and stands in the input after the signal that closes the day. The card year charges the lesser of $30.00 and $25.00: **$25.00**, and never gives it back. The regulation has it credited back in the next cycle. Only a hand-made input has such a payment.
2. **The late-fee amounts (version 3; known).** *Case:* statement $300.00, minimum $25.00, nothing paid. Card year: $25.00. Printed safe harbor: $8.00. **$17.00** apart. A second miss within six cycles on a minimum of $66.76: $41.00 against $8.00, **$33.00** apart. Whether the printed amount is in force is not verified (section 2).
3. **One small difference on the gaps page.** Its item 6 says $32 and $43 are "for an issuer with fewer than one million open accounts". They are also the safe harbor of every issuer for penalty fees other than the late fee. No money: the card year has no such fee. Its first lines still say that versions 1 and 2 are built.

### 4.2 Version 6 (stand-in)

The regulation does not speak of stand-in, and the stand-in text does not cite it. One paragraph bears on it: a purchase approved above the limit may be paid, but without a fee unless the cardholder agreed (1026.56(b)(2)). The card year charges none. Nothing to correct.

### 4.3 The rest

4. **The brief's memory was wrong on a missed deadline (item 13, version 11).** Comment 13(c)(2)-2: an issuer that does not finish in time "generally must credit the disputed amount and related finance or other charges". *Case:* $1,000.00 disputed, no verdict after 90 days. The card year credits $1,000.00 and the charges it caused. The brief called that a favour beyond the law and asked whether only $50.00 is lost; by the comment the $1,000.00 is owed. The card year's rule is right; only the brief's judgement changes.
5. **A double credit is covered (item 14, versions 9, 11, 23).** Comment 13(c)(2)-2 lets the issuer take back its own credit when the merchant has credited the same error, if the cardholder keeps at least the amount of the error and pays no fee or charge because of the day of the taking back. *Case C2:* purchase $600.00, dispute credit $300.00, refund $400.00. The error is $300.00. Ruled: $100.00 taken back, $600.00 kept. Other reading: $300.00 taken back, $400.00 kept. Both keep $300.00 or more, so the regulation allows both. The second condition I did not check (section 6).
6. **After the time limit a dispute's credit stays (item 3, version 23).** Same comment. *Case:* $600.00 credited on 10 January, the merchant's proof comes on 8 February. That is inside the time limit, so the text leaves the issuer free; had the proof come after the limit, taking the $600.00 back would be unlawful. The card year never takes it back: within the text.
7. **The late credit is not clearly a departure (item 1, version 14).** The credit-balance text lists as a departure that a credit arriving after the pay day is not paid by the same request (its case: $50.00 waits). Comment 11(a)-1.i lets an issuer meet its duty by refunding at once. The text is stricter on itself than the regulation; no money against the cardholder beyond the wait.
8. **Two reading agents checked the other texts** against the regulation's text (their tables: `check-A.md`, `check-B.md` in the scratch folder): 164 citations in the texts of versions 8, 9, 11, 14, 15, 16, 18 and of the four unjoined branches. **143 right, 16 right with a difference, 3 with a wrong paragraph number, none wrong, 2 not checked** (Appendix M1 and Regulation B). I read each finding below at the regulation; the design texts' side I checked only where I say so.
   - Wrong paragraph numbers, no money: "1026.11(a)(3)(ii)" for tracing (`credit-balance-design.md` §12.1; there is no (ii), it is 1026.11(a)(3) and comment 11(a)(3)-1); "comment 13(d)(1)-3" as the reason for no interest on a disputed amount (`disputes-design.md` §16; the comment protects the rest, the disputed part is comment 13(g)(2)-1); "comment 13(d)(4)" (`disputes-design.md` §16; no such comment, it is the paragraph itself and comment 13(d)(1)-2).
   - Differences that could carry money are in section 5 (gaps 1 to 5). The others are wording: 1026.14(b) multiplies a periodic rate, it does not divide a yearly one; 1026.13(d)(3) also forbids restricting an account; 1026.55(b)(3) is the only exception barred in the first year, not one of several; comment 53-3 says "must", the second-rate text says "can"; several texts give 1026.52(b)(1)(ii) two late-fee amounts without saying that today's print has one.
9. **Interest and the day of a payment (version 8): kept.** I asked whether a payment that is booked by a later step bears interest for the wait, which 1026.10(a) would forbid. It does not. `interest-design.md` §6: payments that a step credits "count on every day it closes, in the cardholder's favour"; its example E64 counts a payment from the day it was received, not from its place in the input: $200.00 unpaid for 24 days at 36.5% is $4.80, the same as if it had been booked in turn. What is left is the case of finding 1, a payment that stands after the signal closing its day; there the interest of the wait goes the way of the fee, and the statement text of version 22 gives both back.
10. **The brief held two runs of ten and eleven words from the network's Rules before I touched it** (item 13, the bullet on Rules 6.3: the section's title and the first words of its rule). The copy scan reports them on the brief as it was committed and as it is now; my changes brought in none. The line is not about the regulation, so I left it.

## 5. What the regulation requires, the card year does not do, and nobody has listed

The gaps page lists seven gaps, all in versions 1 to 3, and each later text lists its own departures. These are not on any of those lists. Gaps 1 to 5 were found by the two reading agents; I checked the regulation's side of each, and the project's side only for gap 1 (at requirement lines `DISP-047`, `DISP-052`, `DISP-160`).

| # | Section | What it requires | What the card year does | Smallest case, by hand | Version |
|---|---|---|---|---|---|
| 1 | 1026.13(e)(1) | when an error occurred, credit the disputed amount "and related finance or other charges" | a claim made after the merchant has already refunded the purchase is refused ("nothing left") and not judged, so the late fee and interest the purchase caused stay. Made one day before the refund, the same claim brings them back | $1,000.00 bought 1 January, nothing paid; late fee $25.00 on 25 January; interest to 1 February at 24.99%: 3,120,000 cent-days × 0.2499 ÷ 365 = $21.36; refund 3 February, claim 4 February: **$46.36** stays | 11 with 9; 23 |
| 2 | 1026.55(b)(1), comment 55(b)(1)-3.ii.A | no saved-up interest when the deferred balance is paid in full by the last day | where no time signal stands between the last day and a later part of the purchase, that part counts as left on the offer | $100.00 on the offer, paid in February; a further $20.00 of the same purchase clears two days after the last day, 1 August, with no signal between: 400,000 cent-days at 36.5% = **$4.00** charged on an offer that was paid | 16; hand-made inputs only |
| 3 | 1026.52(b)(1)(ii)(B) | the repeat amount for a violation in the same cycle as the first or "one of the next six" | for a late fee that a returned payment brings, the six cycles are counted back from the cycle of the return, which can be one cycle later than that of the due day | $41.00 charged where $30.00 is the limit: **$11.00**, if the violation counts for the cycle of the due day | 15 |
| 4 | 1026.11(a)(3) | a good-faith effort to refund a credit that has stood more than six months | the refund waits while money held for a payment that could come back (60 days) exceeds the room | a credit of $100.00 from 10 January; on 25 June $500.01 more is paid in; the refund due at the statement of 1 July is made on 1 September: **$100.00 waits two months** | 15 with 14 |
| 5 | 1026.11(a)(3) | the same | the count of statements is a run setting that may be 0 (never) or more than 6 | with 0, a credit of $100.00 is never refunded; the default of 6 keeps the paragraph | 14 |
| 6 | 1026.13(d)(3) | an issuer may not "restrict or close" an account only because of a dispute | from version 24 a limit can be cut to zero by a record that gives no reason, so no rule can tell | no money | 24 |
| 7 | 1026.13(f), comment 13(f)-3 | a denial only after a reasonable investigation | the verdict is a record of the input; the investigation is not named as left out | no money | 11 |
| 8 | 1026.12(a); 1026.51(b); 1026.11(c) | a card only on request; special rules under 21; estates | none exists in the year; none is named as left out | no money | 18 |
| 9 | 1026.7(b)(4)(i); comment 7(b)-1.i | the statement names the kinds of purchase a rate applies to, and the rate that may come to a deferred balance | not shown, and not on the lists of what a statement leaves out | no money | 8, 16, 22 |
| 10 | comment 53-3 | with a dispute open, a payment "must" be applied so as to spare the disputed amount | with one rate the disputes text has this effect; with two rates the second-rate text says the division "can" go around it, and no requirement line does it | none found in an ordinary input | 16 with 11 |

What the task named and I found kept or already listed: cut-off hours and the place of receipt (gaps page, item 4); crediting of payments (items 1 and 5 there); payments above the minimum and the last two cycles of an offer (kept, version 16); the cap and count of penalty fees (kept); fees in the first year (none that counts); raising a rate on what is owed (no rate ever rises); the interest-free period and its loss (kept, version 8); credit balance refunds (departures named in versions 14, 15, 17; version 24's is in the brief, item 1, but not in that text's own list); billing errors, their days and what may not be collected (kept, version 11, with gaps 1, 6, 7); unauthorized use (the cardholder owes nothing); when statements are sent (kept; item 19); ability to pay (named as left out).

## 6. Not verified

- **Which late-fee amounts are in force.** The court order is not among the documents.
- **Regulation B, Regulation E, the statute (15 U.S.C. 1666(e), the $50.00 an issuer forfeits), the rules of bank transfers and cheques.** Not here.
- **Appendix M1, M2 and G** of the regulation (the repayment estimates and sample statements that the statement text of version 22 cites). They are in the XML file; nobody read them tonight.
- **The project's side of gaps 2 to 10.** They are the reading agents' findings from the design texts. I read the regulation for each; I did not replay their cases on the models, and gap 4 rests on two sections read together without an example.
- **Whether the card year meets the second condition of comment 13(c)(2)-2**: that taking back a dispute's credit after a refund costs the cardholder no interest or late fee by its timing (item 14).
- **The reading agents' rows marked "right"** (143). I did not read them again. A statement that "the regulation is silent" was checked only in the sections that were read, not in the whole part, except for holds, which I searched for in all of it.
- **The three other notices** of November and December 2026 that the eCFR marks on Supplement I: by their titles they concern mortgage and exemption thresholds; not read.
- **Files searched, not read whole**, by the reading agents: the two proof texts, the world text, the statement's requirement lines and examples, the chargebacks requirement lines, and five smaller design texts. A claim about the regulation that names no section could have been missed there.
