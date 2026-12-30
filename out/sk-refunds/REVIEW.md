# Merchant refunds: a sceptical reading of the decision draft

**ACCEPT-WITH-CHANGES**

30 December 2026. Read: `decisions/refunds.md` on `cc/sk-refunds` at `59498dc7`. The reviewer did not write it. Nothing was built or run except a few lines of arithmetic for section 4.

The direction is sound: a refund is a transaction of its own, credited in full, not a payment, and a refund of old debt eases the old bill. No regulator's text forbids any of the ten recommendations except the one the draft itself admits (9, no payout of credit balances). Four things must change before anyone builds on it:

1. **The recommended fee rule still charges a late fee to an account that owes nothing**, which is the fault the draft gives for rejecting "ignore refunds" (cases W5 and W7 in section 4).
2. **An option is missing**: compare with what the account still owes. It solves all three of the draft's own examples and needs no new byte.
3. **APPROVAL byte 51 is not free on the tree, and it does not mean what the draft tells the disputes area it means** (section 5).
4. **The 65th refund of an account is rejected, and the draft never says so.** The money is not credited; only a rejected record remains.

## 1. Statements checked against the regulation

Text: eCFR issue of 2026-12-22, fetched for this review. The supplement carries four pending amendments, all effective 1 January 2027. By their published titles and abstracts they adjust dollar thresholds (and correct one comment on past adjustments); none is about refunds, minimum payments or grace.

| Draft says | Finding |
|---|---|
| 1026.12(e)(1): merchant informs the issuer within 7 business days, by normal channels | **Text says it.** |
| 1026.12(e)(2) and comment 12(e)(2)-1: credited within 3 business days of receipt, or later "as of" a date in that time | **Text says it.** The quotation is exact |
| 1026.11(a) and comments: credit balance above $1 credited; paid within 7 business days of a written request; good-faith payout of what stands more than six months | **Text says it.** |
| 1026.7(b)(3), comments -1 to -3: each credit with amount and, where it matters, date; "credit" is enough; no total needed | **Text says it**, with an exception the draft leaves out: "credit" is not enough where the statement also serves as the notice correcting a billing error. That matters to disputes |
| 1026.13(a)(4): "a credit that is missing from a statement is a billing error"; "a missing refund is a billing error" | **Too broad.** The clause covers the *creditor's* failure to credit a payment or credit that was *issued* to the account. A refund the merchant promised and never sent is not plainly inside it. That case may belong under (a)(3) (goods not accepted or not as agreed) or the claims and defences of 1026.12(c) |
| 60 days run from the statement that should have shown the credit | **Text says it** (comment 13(b)(1)-2) |
| Comment 13(c)(2)-2: the issuer may take back its own credit after the merchant's | **Text says it**, with the two conditions the draft gives |
| 1026.13(e)(1): related charges go back when a billing error is corrected | **Text says it.** "A merchant taking back goods corrects none" is the draft's inference. It holds for an ordinary return. It is less safe where the cardholder has already given notice that the goods were refused or not as agreed |
| 1026.54(a)(1), (b): no interest on a part repaid before grace ended; silent on whether a refund is repayment | **Text says it, and is silent as stated.** Left out: (a)(1)(i), no interest for days in earlier cycles; and comment 54(a)(1)-1, by which an issuer may set conditions on grace, such as payment in full by a date. That comment is the best support there is for question 6 |
| 1026.52(b)(2)(i)(A): the fee limit is kept | **Kept.** The limit is the minimum payment due just before the fee, in full even when part was paid (comment 52(b)(2)(i)-1.i, .ii). The draft's cap is never higher. Whether a refund lowers "the required minimum" is **not addressed** |
| "No text read here says whether a refund counts toward the minimum payment or the grace period" | **True as a direct statement, but it undersells what exists.** Comment 5(b)(2)(ii)-2 lets an issuer treat the minimum as late when it "does not receive any *payment*" by the due date. Comment 12(c)-4 and two comments on allocation name "payments and other credits" as two things. Comment 53-1, already cited in the tree, says the allocation rule does not limit how an issuer sets the minimum. Together these point to: a refund need not count, and the issuer decides |

## 2. Statements checked against the network manual

Text copy of the edition of 9 June 2026.

| Draft says | Finding |
|---|---|
| Purpose, and the size limit with its two exceptions (3.14.1) | **Says it.** The addition for the United States also requires the refund to include a full or prorated surcharge where the purchase had one. The draft lists that as given up |
| Same account (3.14) | **Says it**, or a card reissued by the same issuer to the same cardholder. Cash, cheque and other routes exist where the card is unavailable or the refund is declined |
| Issuer's answers (2.13.2) | **Says it.** "Invalid transaction" is forbidden too. Showing pending refunds to the cardholder is a *must*, not advice |
| Posting within one day; temporary hold; money only after clearing (2.13.2) | **Says it.** The hold is allowed only as far as law allows |
| "The clearing brings its money" | The draft calls this its reading. It is **better supported than it says**: 2.13.2 speaks of depositing funds "upon receipt of such funds by the Issuer" |
| Link recommended "when possible" (2.13.1) | **Says it.** |
| Five days (2.8, 2.13.1, 3.15.1); a late one accepted | **Says it.** Acceptance is due if the account is in good standing *or the transaction can otherwise be honoured* |
| Taking one back within a day for clerical error (2.11.1, 2.13) | **Incomplete.** 2.11.1 also requires the **issuer's agreement** and a documented error. An authorized refund not yet cleared can be cancelled by an ordinary reversal |
| (not mentioned) | 3.15 gives the merchant two clocks: records to its acquirer within three business days, and a refund record within 15 days to avoid a "credit not processed" chargeback |

**Does the manual contradict itself on authorization?** Yes, for US refunds, on its face.

- **2.13.1** says the acquirer *must* perform online authorization of dual-message refunds, for merchants in the United States from 1 October 2025.
- **3.3.1** agrees: a merchant must obtain online authorization for *all* transactions, and lists the exceptions. For refunds these are airlines, passenger railways, aggregated transit and named **commercial card types**. The draft mentions the first two and says "such as".
- **3.14.1**, in its table, says the refund of a chip purchase *may be completed without* online authorization, and that authorization is at the merchant's option. The table says the same of a **dual-message magnetic-stripe** purchase; the draft mentions chip only. No US modification switches the table off.

Two rules against one. The dated, region-specific rule and the closed list of exceptions look like the current ones, and the table like older wording left standing. That is an inference; the specialist should confirm it. Nothing in the recommendation turns on it, because the draft already calls "cleared only" a departure.

## 3. The ten questions

"Sure" is how sure this reviewer is of the answer, not of the draft's quality.

| # | Put fairly? | Does it follow, and what does a US issuer do? | My answer | Sure |
|---|---|---|---|---|
| 1. A numbered record per refund, 64 places | Mostly. The question hides what happens at the 65th | The stated reason is weak: the card year already prints payments as a single total and has accepted that gap against the same clause. The good reasons are recognising repeats and being able to check each refund. Issuers keep every refund as its own item, without a ceiling | **Yes to the record; 64 only after a refund rate is set** (section 5) | High / low |
| 2. Cleared only | Yes | Follows. Real issuers now receive a request first and show it as pending. No money differs | **Yes** | High |
| 3. No purchase named | Yes, but it does not say that this answer decides fees in question 6 | Follows. Issuers do post unmatched credits | **Yes** | High |
| 4. Credited in full whatever the mismatch | **No: four cases in one yes or no.** Too large; never charged; expired; declined | Follows for the first. For the others "the money came with it" does the work. An issuer would probably post it and may hold or review it, which 2.13.2 allows | **Yes to all, asked separately.** Name the hold as the real-world alternative | Medium-high |
| 5. Not a payment, unless less than the minimum is left | Yes on the principle | "No source" can be improved. **Discover's public help page** says refunds do not automatically count toward the minimum, and that with $200 owed, a $50 minimum and a $60 refund, the $50 is still due "because you're still carrying a balance". That supports both halves. Only one issuer's page was confirmed | **Yes** | High on the principle; medium on the "less is left" half |
| 6. Only refunds of old purchases ease the bill | **No.** An option is missing, "already on the statement" misdescribes the rule, and the unlinked case undoes its reason | See section 4. No source was found for an old/new split in issuer practice | **Yes to the idea, not as written.** Keep the split, add a cap at what is owed, treat the excess of a new refund as old | Medium |
| 7. Earlier fee and interest stay | Yes | Follows. Issuers are commonly said to waive on request, not by rule | **Yes** | Medium-high |
| 8. Counts from receipt | Yes. It should say the cardholder bears the merchant's delay of up to 7 business days | Follows from the text | **Yes** | High |
| 9. Credit balance stays | Yes, and it admits the gap | A real issuer must pay out. This departs from a rule, not only from practice | **Yes for this version**, with the gap stated | High that it is a gap |
| 10. No taking back | Yes. It should add that the issuer's agreement is needed | Follows. The visible effect is that duplicates stay credited | **Yes** | High |

**Where general knowledge stands in for a source:** 5 (admitted), 6 (the claim that every-refund-counts lets "anyone" avoid payment is reasoning, not evidence), 4 (what issuers do with unmatched credits), 7 (what issuers waive).

**Wording of 6.** It says "a purchase that was already on the statement". The rule says "first posted before the last statement was cut", which includes a purchase from months ago, already paid for. A specialist would answer a different question from the one being decided.

## 4. Worked cases

Cents. The minimum is the greater of 2,500 and 1% of the balance, never above the balance. The first late fee is 3,000, capped at what was required. "Old" means bought before the statement was cut, "new" after. The refund arrives before the due day and nothing else happens unless stated.

- **A**: refunds ignored. **B**: every refund counts. **C**: only old refunds count (recommended).
- **D, not in the draft**: required is the lesser of the minimum and *what the account still owes*, before payments made since the cut.

| Case | Owed before any fee | A | B | C (draft) | D |
|---|---|---|---|---|---|
| **W1** Statement 60,000, all old, refunded in full | 0 | fee 2,500 | passes | passes | passes |
| **W2** Statement 60,000; a new 60,000 bought and returned | 60,000 | fee 2,500 | **passes, unpaid** | fee 2,500 | fee 2,500 |
| **W3** Statement 60,000; 58,000 of it refunded | 2,000 | fee 2,500 | fee 2,000 | fee 2,000 | fee 2,000 |
| **W4** Statement 60,000 all refunded; a new 10,000 kept | 10,000 | fee 2,500 | passes | **passes** | **fee 2,500** |
| **W5** Statement 60,000; a 60,000 refund for a purchase never posted (the draft counts it as new) | **0** | fee 2,500 | passes | **fee 2,500** | passes |
| **W6** Statement 2,500; new 60,000 returned with 1,000 shipping | 1,500 | fee 2,500 | passes | **fee 2,500, more than is owed** | fee 1,500 |
| **W7** Like W5, refund 70,000 (account in credit) | **-10,000** | fee 2,500 | passes | **fee 2,500, eats the credit** | passes |
| **W8** Like W2, but the merchant left out the link | 60,000 | fee 2,500 | passes | **passes, unpaid** | fee 2,500 |
| **W9** Statement 60,000 paid in full, then refunded in full | -60,000 | passes | passes | passes | passes |
| **W10** Like W3, and 1,999 is paid | 1 | fee 2,500 | fee 2,000 | fee 2,000 | fee 2,000 |

Every "fee" row also carries the past-due mark, every "passes" row does not. In W9 the next statement asks for nothing under any reading and the 60,000 credit is carried.

The draft's three example rows (W1 to W3) are arithmetically right.

**Grace period.** Statement 60,000. "Kept" means no interest follows.

| Case | A | B | C |
|---|---|---|---|
| 20,000 of it refunded, 40,000 paid | lost | kept | kept |
| A new 20,000 returned, 40,000 paid | lost | **kept, 20,000 unpaid** | lost |
| All 60,000 refunded, nothing paid | lost | kept | kept |

**What the cases show**

- **C fails its own test** in W5 to W7, because a mismatched refund counts as "new" and so lowers nothing. W7 also breaks a statement the tree makes now, that a late fee never uses up a credit balance (`rules-design.md` §6.6). That stays true under C only while new refunds do not exceed new purchases.
- **C keeps B's loophole for unlinked refunds** (W8). The draft rejects B because of that loophole. It may still be the right kindness to the cardholder, but the two positions have to be weighed together.
- **D is simpler for the fee**: no byte, no mark, no question about unlinked refunds. Its cost is W4, a late mark when nothing of the old bill is left. For grace that cost is worse: returning the only old purchase would not keep grace if a new one is open. So D alone does not replace the split if interest needs it.
- **Suggested repair.** Keep C. Never require more than the account owes. Count as new only the part of a refund that its purchase posted *in the current cycle*; the rest is old. This mends W5, W6 and W7 and the purchase cleared partly before and partly after the cut. W4 stays as in C. W8 remains a choice.

**What a regulator constrains and what is free**

| Matter | Status |
|---|---|
| Crediting the refund in full and in time | Constrained (1026.12(e)(2)) |
| The fee at most the required minimum | Constrained (1026.52(b)(2)(i)(A)); A to D all satisfy it on the statement's printed minimum. If a refund is taken to lower the *required* minimum, A would exceed it in W1 and W3. The text does not settle that |
| Whether a refund meets or lowers the minimum | Free in Regulation Z, as far as read |
| Whether a refund helps keep grace | Free as a condition of grace (comment 54(a)(1)-1). If a refund counts as "repaid", charging interest on that part under A would be barred. C avoids the risk for old refunds |
| Other law (state law, unfair-practices rules, card agreements) | Not checked. A fee on an account that owes nothing is the kind of result to ask the specialist about |

## 5. What the draft takes, and what it asks of others

| Claim | On the tree (versions 1 to 5) | Promised to a later area? |
|---|---|---|
| Rules version 9, disputes 10 | Free | The rulings table has disputes at 9, but its build order places refunds before disputes, so the move is implied. The front-of-path area is also ruled to come before disputes and might take a number first. "The next free number" is the safe wording |
| Record kind 11 | Free | **Yes: the rulings list pencils 11 for tokens.** The report says so, the draft does not. The list also says numbers follow landing order. Refunds landing first would then take 9, and 11 leaves a gap at 9 and 10 until disputes land |
| APPROVAL byte 51 | Unused, but **held**: `rules-design.md` §12 holds it for reversal and clearing in parts, and the approval-life text repeats it. The draft's table calls it free | Two others wanted it: parts (held), and disputes (ruled "not as designed", because one byte cannot name several parts) |
| New slot kind, 64 per account | Free. The growth of about 6% is right (64 on 1,038) | No conflict; disputes size their own slots |
| No response code, `legs` bit, or LEDGER or STATEMENT byte | Consistent | - |

**Byte 51 and disputes.** The draft tells the disputes area that the byte names "the first statement that contains the purchase, which is where that area's 60 days begin". For a purchase cleared in parts this is wrong for every part after the first. Under 1026.13(b)(1) the 60 days run from the first statement that shows *the alleged error*. Using the byte would start the clock too early, against the cardholder. This is the ground on which the byte was already refused to disputes.

**Is 64 enough?** The draft gives no refund rate, so its default cannot be judged from it. In the set `year` the busiest class (one account in ten) makes on average 732 purchases in 366 days. Assuming refunds fall at random:

| Refunds per 100 purchases | Average for a busy account | Chance that it passes 64 |
|---|---|---|
| 2 | 15 | practically none |
| 5 | 37 | about 1 in 70,000 |
| 8 | 59 | about 1 in 5 |
| 10 | 73 | about 6 in 7 |

The number also does not grow with the length of a run, which may be ten years. **Tie the default to the refund rate and the run's length.**

**The 65th.** The generator leaves it out and counts it. If one stands in a stream, its number points at the next account's place, or past the end of the table, so it is rejected to the dead letters. The money is never credited. That leaves a trace, so the letter of the draft's criterion K1 is kept (it speaks of accepted refunds), but its heading, "no money disappears", is not, and neither is 1026.12(e)(2). The draft shows this only as a test case. It needs a sentence among the outcomes and in "What is given up".

**Needs of the neighbours**

| Area | Can its author act on it? | Missing |
|---|---|---|
| Interest | Mostly: all three places are named | What happens in an interest-free cycle to an unlinked refund of a new purchase (counted old, so not taken off the running sum) and to a refund of something never posted (counted new, so the sum could go below zero). Whether an old refund larger than what is left of the statement spills onto new purchases |
| Disputes | Partly | Byte 51, above. How the two reductions combine: a disputed item is taken out of what is required, and its refund lowers what is left, so the same money could be subtracted twice. The narrower meaning of 1026.13(a)(4) |
| Request limit | Yes | - |
| Expiry, reversal, parts | Partly | A refund that arrives between two parts is marked "over-refunded", and the mark never changes although a later part covers it |
| Mid-year change of version | **Missing from the draft.** The report says that no run can change into this version in mid-year, because the table grows. The draft must say it | - |
| Late fee "pending" | Covered. There is no pending state: refunds are credited, then the due test is made, in one step | - |
| Account not open | Covered, credited | Closed accounts do not exist in the card year. Say so |

**An invariant that may fail.** After missing ticks, one late step credits a refund *before* it tests several past due days, so the refund is in time. Its stored day is that of the late step, after the due day. A checker that compares the two would call it late. The draft limits one invariant to streams without missing ticks, but not the fee and past-due ones, which today hold for every stream. This is by reading; no model was made.

## 6. Silences, as questions

1. What becomes of a refund beyond the last place of an account?
2. What share of purchases is refunded, how late, and what share is unlinked? Questions 1 and 6 both hang on it.
3. May a late fee be charged when the account owes nothing or is in credit?
4. When a refund is larger than its new purchase, is the excess old or new?
5. A purchase is cleared partly before and partly after the cut. Which part does a partial refund give back?
6. A refund is marked as mismatched and the purchase, or another part of it, posts later. Does the mark stay?
7. Does a refund larger than what is left of the statement reduce new purchases for interest?
8. How do a dispute and a refund of the same item combine in the due test?
9. Is a merchant number that differs from the purchase's worth a mark, as the other mismatches are?
10. Does the cardholder see the lowered requirement anywhere? The statement is never rewritten and shows the old minimum.
11. What does the printed statement text say of a refund, and with which date?
12. A simulated cardholder pays the full statement although a refund has come. Is that wanted? It is the most common way into credit.
13. Can a payment be returned after a refund? (There are no returned payments today.)
14. Is a refund of a fee or of interest a refund here? (The draft excludes issuer credits; say it of these two.)

## 7. Form

It reads cold, carries current intent, has the six-section shape of the stand-in draft, and labels itself as a draft. Four small points:

- Section 3 has questions 1 to 6 and section 6 has questions 1 to 10, with different content under the same numbers. "Question 5" is ambiguous in conversation. Letter one set.
- "Refund" is defined, yet "old" covers both a real old purchase and an unlinked refund of any age. Say so in the table of words.
- "Reversing later: cheap" for questions 5 and 6 sits beside "every fee and every example changes". Say cheap in layout, costly in results.
- The table that calls byte 51 free should name the area that holds it.

## 8. What was not checked

- The network's chargeback guide, and any other network's rules. Rules 2.1, 2.2 and 3.8.4, which the draft lists, were not read.
- The text copy of the manual against its PDF.
- Issuer practice beyond one page. Only Discover's page was confirmed in its own text (https://www.discover.com/credit-cards/card-smarts/what-is-a-credit-card-refund.html). A search summary reported the same of Citi, but the page's text could not be confirmed. Experian's advice page points the same way and is not an issuer. No cardholder agreement was found that states the rule.
- State law, unfair-practices rules and the Truth in Lending Act itself.
- The pending amendments beyond their titles and abstracts.
- The final texts of versions 6, 7 and 8. Versions 6 and 7 are being written; at the time of reading both worktrees' `rules-design.md` still held byte 51 for parts. The interest and disputes texts were searched, not read through.
- Whether the engine needs no change: taken from its design, not from code.
- The refund counts of section 5 assume independent refunds and the set `year` as it stands at version 2.
