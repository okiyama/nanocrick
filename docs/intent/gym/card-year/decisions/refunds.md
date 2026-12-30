---
node: card-year
---

# Decision: Merchant Refunds

**Status: draft for decision. Nothing described here is built, and no option is chosen until Julian chooses it.**

## 1. Context

A cardholder returns goods, a service is cancelled, or a merchant lowers a price after the sale. The purchase has been posted to the account, so the merchant sends the money back to it. That is a refund. The card year has no message for one. A reversal takes back an approval before it is cleared, and an expiry ends a hold; neither returns money for a purchase that was posted (`approval-life.md`). The landing order puts the refund in an area of its own, after interest and before disputes (`../card-year-design.md` §6).

It is the first message that lowers a balance and is neither a payment nor the end of a hold. Four sets of rules that were written for payments and purchases must say what they make of it: the minimum payment with its late fee, the statement, interest, and disputes.

Words are used as the leaves define them: *leg*, *intake*, *window*, *settlement step*, *approval*, *hold*, *due test* and *current cycle* in `../rules/rules-design.md` §1.1, *barrier* in its §7. Six more are used here:

| Word | Meaning |
|---|---|
| Refund | Money a merchant gives back through the network for a purchase, as one message. Not a reversal, not a payment by the cardholder, not a credit the issuer decides on |
| Named purchase | The approval that a refund says it belongs to |
| Unnamed | Of a refund: it gives the account and no purchase |
| New part, old part | Of a refund: the new part is what gives back purchases of the current cycle, and the old part is all the rest. The old part is therefore a wide word: it covers a purchase of an earlier cycle, paid for or not, and also money that matches no purchase. §3, choice D, has the rule |
| What is left of a statement | Its new balance less the old parts of the refunds credited since it was cut, at least 0 |
| Payout | Money the issuer sends to the cardholder because the account is in credit. The regulation calls that a refund too; here it never is |

**What published text says**

| Source | State | What it settles |
|---|---|---|
| 12 CFR 1026.12(e)(1), (2); comments 12(e)(1)-1, 12(e)(2)-1 | opened and read | The merchant tells the issuer within 7 business days of accepting a return, through the normal channels. The issuer credits the account "with the amount of the refund" within 3 business days of receipt; it may post later if it credits as of a date within that time |
| 12 CFR 1026.11(a); comments 11(a)-1, -2, 11(a)(2)-1, 11(a)(3)-1, -2 | opened and read | A credit balance above $1 is credited to the account, paid out within 7 business days of a written request, and what remains for more than six months is paid out in good faith |
| 12 CFR 1026.7(b)(3); comments 7(b)(3)-1 to -3 | opened and read | A statement shows each credit with its amount, and its date unless a delay in crediting causes no charge. The word "credit" is description enough, except where the statement also serves as the notice that corrects a billing error. A total is not required |
| 12 CFR 1026.13(a)(4), (c)(2), (e)(1); comments 13(b)(1)-2, 13(c)(2)-2 | opened; read for what touches a refund | An issuer's failure to credit properly "a payment or other credit issued to the consumer's account" is a billing error. That speaks of a credit that was issued; it does not plainly cover a refund that a merchant promised and never sent. An issuer that has corrected an error may take its own credit back once the merchant's has posted |
| 12 CFR 1026.54(a)(1), (b); comments 54(a)(1)-1 to -6 | opened and read | No interest on a part of a balance that was repaid before the grace period ended. It does not say whether a refund counts as repaying. An issuer may put conditions on a grace period (comment 54(a)(1)-1) |
| 12 CFR 1026.52(b)(2)(i)(A); comments 52(b)(2)(i)-1.i, .ii; comment 5(b)(2)(ii)-2 | comments read; the clause as the registry has it | A late fee is at most the required minimum payment, also when a part of it was paid. The examples of lateness speak of an issuer that receives no "payment"; none mentions a refund |
| Transaction Processing Rules (Mastercard), edition of 9 June 2026: rules 2.1, 2.2, 2.8, 2.11, 2.11.1, 2.13 to 2.13.2, 3.3.1, 3.8.4, 3.14, 3.14.1, 3.15, 3.15.1, and the addition for the United States to 3.14.1 | read in part, in their own text | Below |
| Discover, public help page "How Does a Credit Card Refund Work?", last updated 9 September 2025 | opened and read. A help page, not a cardholder agreement | Refunds "don't automatically count toward your monthly minimum". Its example: with a balance of $200, a minimum of $50 and a refund of $60, the minimum is still to be paid, because a balance is still carried. When the bill falls due before the refund arrives, the minimum should be paid as well |
| Capital One, public help page "What Is a Statement Credit?" | opened and read. The same kind of page. Discover's page calls itself a Capital One page, so the two are one voice | It counts a refund among statement credits, and says that these typically are no payment and that the minimum is still due if a balance is carried after the credit |

The regulation's text is the eCFR issue of 2026-12-22 (`../card-year-design.md` §8). The registry there grades the manual as read in summary; the rules named here were read as text. The rest of the manual was searched for the word "refund", and what it adds for a US credit card concerns terminals, receipts and the disclosure of a merchant's refund policy. The network's separate guide on chargebacks was not opened.

What the manual says of a refund, in substance:

- **Purpose and size.** It credits a cardholder for returned products, a cancelled service or a price adjustment of a prior purchase. It may be no larger than what was authorized for that purchase, except through currency movements or when the merchant credits return shipping (3.14.1). It goes to the same account (3.14), or to a card that the same issuer gave the cardholder in its place.
- **Authorization.** The manual contradicts itself. In the United States a refund on the dual message system must be authorized online since 1 October 2025 (2.13.1), and 3.3.1 asks merchants for one on every transaction, with a closed list of exceptions: for refunds these are airlines, passenger railways, aggregated transit and named types of commercial card. A table in 3.14.1 says that the refund of a purchase made by chip, or by magnetic stripe on the dual message system, may be completed without one. The dated rule looks like the current one and the table like older wording; that is an inference. The issuer is advised to approve when the account is open, and must not answer with a partial approval, an invalid transaction or insufficient funds (2.13.2).
- **When the money counts.** Within one day of receiving the clearing the issuer posts it or raises the open-to-buy, and may hold it for a time where circumstances warrant and the law allows. Before the clearing it must let the cardholder see the pending refund, and is advised not to release the money, which it deposits "upon receipt of such funds" (2.13.2).
- **Link to the purchase.** An identifier of the original purchase is recommended "when possible", to help the issuer match the two (2.13.1).
- **Time.** An authorized refund has a period of five calendar days (2.8) and is cleared within five calendar days of its date (2.13.1, 3.15.1). An issuer must accept a late one when nothing is wrong with the account, or when it can honour it all the same (3.15.1). The merchant has three business days to hand the record to its acquirer, and 15 days before the cardholder's issuer may charge it back as a credit not processed (3.15).
- **Taking one back.** Only for a documented clerical error such as a duplicate, within one calendar day (2.11.1, 2.13), and only with the issuer's agreement (2.11.1).

No regulation or network rule read here says whether a refund counts toward the minimum payment or the grace period. The two help pages speak of the minimum. Neither says whether it matters when the refunded purchase was made.

## 2. Criteria

In the project's order; the first two are gates.

- **G1, no change to the engine** (inherited, `intake-and-settlement.md`).
- **G2, earlier rules versions keep every byte.** Refunds are one more rules version. Every byte, bit and record kind they claim is reserved, zero or rejected below it.
- **K1, no money disappears.** A refund that is late, repeated, overtaken or wrong about its purchase has one stated outcome, and no accepted one is lost without a trace. One that is not accepted stands in the dead letters.
- **K2, an outcome can be checked from the table.** An invariant can judge at a barrier what was credited, and in which cycle.
- **K3, an attack that can fail lands with it.**
- **K4, the thinnest complete slice first.** Complete means: the money, the due test, the statement, interest.
- **K5, state bounded by the run parameters.**
- **K6, room.** A record reaches one slot, an operator writes only bytes it owns, and few bytes are free.

K6 bites hardest here. The second column is what no record and no step writes on the tree, whoever it is held for (`../rules/rules-design.md` §12). The third is what the areas before this one leave, by their plans and drafts:

| | Unused at rules version 5 | Unused when stand-in (6), reversal and parts (7) and interest (8) have landed as planned |
|---|---|---|
| Record kinds | 7 and up | 9 and up. Disputes are planned with 9 and 10, and tokens have 11 pencilled in |
| Response codes | 6 to 14 | 8 to 14 |
| APPROVAL `legs` | bits 2 to 7 | bits 6 and 7 |
| APPROVAL bytes | `1`, `24..48`, `51`. All are held: `1`, `24..32` and `51` for reversal and parts, `32..40` for stand-in, `40..48` for a rule added to a running year | `1`, `32..48`, `51`. Stand-in needs none of `32..40` here, and parts need neither `1` nor `51`. `40..48` stays held |
| LEDGER bytes | `28..32`, `40..48`, `57`, `60..64` | `28..32`, `60..64` |
| STATEMENT bytes | `56..64` | none |
| STATEMENT `flags` | bits 1 to 7 | bits 3 to 7: interest has 1, disputes 2 |

## 3. The Choices

The choices have letters. The numbered questions of §6 are for Julian and the specialist.

### Choice A. What is a refund in the stream, and where does it live?

**A1. A leg to the approval.** The record is addressed to the APPROVAL slot of its purchase and carries the total refunded so far, as a reversal carries the total reversed. The greatest total holds. Settlement credits what it has not credited yet.

**A2. A leg to the account's books.** The record is addressed to the LEDGER slot and carries a refund number, as a payment does.

**A3. A slot of its own.** Each account has a block of `F` REFUND slots, one per refund, numbered as approvals are. The record is addressed to its own slot and names the account and the purchase.

**A4. A clearing with a mark.** The record is a `CLEARING` whose mark says that the money goes the other way.

| | A1, on the approval | A2, on the books | A3, own slot | A4, marked clearing |
|---|---|---|---|---|
| Records | one kind | one kind | one kind | none; a payload byte |
| Slot bytes | 8 on APPROVAL (`32..40`, which `card.network` may write) | no room: the eight bytes a payment uses at intake are full, and the two four-byte fields that remain after interest cannot hold a sum of any size and a memory of numbers | a new slot kind; no byte of LEDGER or STATEMENT | the 32 part numbers are shared by both directions, and `posted` can fall |
| Run parameters, table | none | none | `F`; `slot_count` grows, by about 6% in a year with 1,024 approvals per account | none |
| Unnamed refund | impossible | possible | possible | impossible |
| A repeat | harmless by the form of the amount | needs a memory of numbers | recognised by the slot, as a repeated request is | recognised by its part number |
| More refunds than planned | no limit | no limit | **a refund beyond the last place is not credited** | 32 with the parts |
| Statement (choice E) | the refunds of a cycle are not in the table, only their sum by subtraction | the same | each refund with amount, day and cycle | as A1 |
| Attack | a repeat and an exchange have no effect under almost any program | — | a lost, repeated, late or misnamed refund each has an outcome of its own | a wrong direction; mixed with the attacks on parts |
| Engine | as it is | — | as it is; settlement's list of addressed slots (`../engine/engine-design.md` §4.1) must hold this kind too | as it is |

A1 is the smallest. It also asks the most of the merchant: a second refund must state the sum of both, while in the manual each refund is a transaction with an amount of its own. A3 costs a parameter and a larger table. It recognises a repeat, lets each refund be checked by itself, and says later which cycle a refund belongs to and what a dispute finds.

**How many places.** The number has to follow from how often purchases are refunded and from the length of the run. The proposed rate is the card year's own: **30 of 1,000 purchases are refunded, and one in ten of these in two halves, so 33 refunds for 1,000 purchases.** No source was found for the share of card purchases that is refunded. The National Retail Federation reports that retailers expected 15.8% of their sales of 2025 to be returned (press release, read through a summarising tool). That is a share of value and of retail alone, while the card year also has purchases such as meals and fuel, but it suggests that the proposed rate may be low. For the days of a run and the busiest class of accounts:

    places = 2 × ceil(DAYS × (r + b × s) × 33 / 1,000,000) + 16

`r` is the class's purchases per 1,000 days, and `b × s` those it makes in bursts: 5 bursts of 11 on average. Twice the expected number and 16 more leave room for chance.

| Run | Purchases of a busiest account | Refunds expected | Places | Chance that one such account needs more, if refunds fall independently |
|---|---|---|---|---|
| set `slice`, 31 days, `r` = 4,000 | 31 × 4.055 = 126 | 4.1 | 2 × 5 + 16 = 26 | below 1 in 10^10 |
| set `year`, 366 days, `r` = 2,000 | 366 × 2.055 = 752 | 24.8 | 2 × 25 + 16 = **66** | below 1 in 10^9 |
| ten years at the same rate, 3,653 days | 3,653 × 2.055 = 7,507 | 247.7 | 2 × 248 + 16 = **512** | far below |
| the most approvals that version 7 admits, 2,047 | 2,047 | 67.6 | 2 × 68 + 16 = 152 | — |

The third row is arithmetic only: with at most 2,047 approvals per account, a run at that rate ends after less than three years, and a run of ten years needs a quieter population. At 60 refunds for 1,000 purchases `year` would get 108 places, at 100 it would get 168 and at 158 it would get 254.

**Beyond the last place.** A refund whose number is `F` or more names the place of the next account, or none. It goes to the dead letters and **is not credited**. The record is kept and the cardholder's money is not on the account, which 12 CFR 1026.12(e)(2) does not allow an issuer. No generated stream holds one, because the generator refuses an `F` that is too small, as it refuses too few approvals. A real issuer has no such ceiling.

**Recommended: A3,** with `F` a run parameter and the default of the formula. The record names an approval and not one of its parts. Only its merchant's side sends it. The leg carries a merchant number, and no rule compares it with the purchase's; both numbers stand in the table for a reader who wants to.

### Choice B. Is a refund authorized first?

**B1. Only cleared.** One record. The money counts from the settlement step that ends its window.

**B2. Authorized, then cleared.** A request to the issuer, an answer, a pending credit, then the clearing.

| | B1 | B2 |
|---|---|---|
| Records, codes | one kind | a second kind; an answer in the decision log or a log of its own |
| Bytes | those of A3 | a second bit of `legs` and a state in the REFUND slot |
| Balance and open-to-buy | the same in both: the manual advises against releasing money before the clearing | the same |
| Attack | — | open-to-buy raised too early; an authorized refund that is never cleared |
| Departs from the manual | yes: from the authorization of 2.13.1 and 3.3.1, though not from the table of 3.14.1, and from the pending refund the cardholder must be able to see (2.13.2) | no |

B2 adds a message that changes no money. It adds one failure worth attacking, credit given too early, and that can follow as a version of its own. The free bytes of the REFUND slot leave it room.

**Recommended: B1,** with the departure stated. It is a departure whichever of the manual's two statements holds, because the pending refund is missing either way.

### Choice C. What if the refund and the purchase do not fit?

The step credits a refund after it has treated the account's approvals, so a purchase and its refund that arrive in one window are posted and refunded in that order.

| Case | Options | Recommended |
|---|---|---|
| The refunds of one purchase add up to more than was posted | credit in full and mark; credit up to what was posted; hold or refuse | **in full, marked `OVER_REFUNDED`.** The clause says "the amount of the refund", and the manual knows a legitimate case, return shipping. A cap would lose the rest without a trace (K1) |
| The purchase was never charged: its approval is open, or was never requested | credit and mark; keep the refund until something is posted; hold or refuse | **credit, marked `NOT_POSTED`.** Its clearing may still come, and then the two amounts cancel out whichever came first. Keeping it needs a queue and may last for ever |
| The approval has expired, or was reversed, with nothing posted | the same | **credit, marked `NOT_POSTED`.** The hold is gone and no purchase came; the merchant's money did |
| The purchase was declined and nothing was posted | the same | **credit, marked `NOT_POSTED`.** The oddest of the four: the merchant pays back what it was refused |
| It names no purchase | credit; dead letter | **credit, no mark.** The link is only recommended by the manual, so an issuer meets such refunds |
| It names another account's approval | dead letter | **dead letter**, as for every leg whose slots disagree |
| Its slot has a refund already | no effect; add | **no effect**, whatever the amount. A second refund has a slot of its own |
| Its number is beyond the last place | dead letter | **dead letter, not credited** (choice A) |
| The account is not open yet | credit; refuse | **credit**, as for a payment. Closed accounts do not exist in the card year |

The alternative in practice is that the issuer holds the money for a time or looks into the case first, which 2.13.2 allows. That issuers would post the first four in the end is our belief, without a source. The card year has no hold on a credit. The manual lets the issuer wait for the funds, so a cleared refund is taken to bring its money with it, and the issuer loses nothing by crediting one that it cannot match. That is a reading; no sentence says that a clearing without its funds cannot happen.

**The marks speak of the step that credits.** An order is posted in two parts, 12,000 and 18,000. A refund of 20,000 that arrives between them is marked `OVER_REFUNDED`, and the mark stays when the second part makes the order larger than the refund. Whether a purchase is over-refunded now follows from the amounts in the table, not from the mark.

**What it leaves alone.** A refund never touches the approval it names: its state, its hold and `posted` stay. A refund sent where a reversal was meant raises the open-to-buy while the hold still lowers it, until the hold ends in its own way. Nor does a refund touch the request limit, because it is no request and gives none back.

**The balance.** The refund lowers `posted_balance` in full, below 0 if need be, and the step's `open_to_buy` rises with it. It joins neither `cycle_payments` nor `cycle_purchases`.

### Choice D. What does a refund do to the minimum payment, the late fee and grace?

The due test asks whether payments since the cut reach the statement's minimum. The test for grace, which comes with interest, asks whether they reach its whole balance. Neither knows a refund. Each option says what the statement still asks for; the *required amount* is the lesser of that and the minimum, and a test fails when the payments since the cut are less.

**D1. Refunds are ignored.** Only payments count.

**D2. Every refund lowers the statement.**

**D3. Only what is owed counts.** The statement never asks for more than the account owes, before the payments made since the cut. New purchases that have not been refunded count as owed.

**D4. A refund lowers the statement when it proves to be old.** It has to name a purchase that was posted before the cut. Beside that, the limit of D3 holds.

**D5. A refund lowers the statement unless it proves to be new.** The new part of a refund is what gives back purchases posted in the current cycle. The rest is old: what gives back earlier purchases, what is above the purchase, what names a purchase that was never charged, and a refund that names none.

**Worked cases.** Amounts in cents. The minimum is the greater of 2,500 and 1% of the statement's balance, never above that balance. The first late fee is 3,000 and at most the required amount. Every refund comes after the cut and before the due day, and nothing is paid unless the case says so. "Left" is what is left of the statement under D5.

| Case | Statement | New part | Old part | Left | Required | Paid | D5 |
|---|---|---|---|---|---|---|---|
| **W1** All of it refunded | 60,000 | 0 | 60,000 | 0 | 0 | 0 | passes |
| **W2** A new purchase of 60,000 refunded in full | 60,000 | 60,000 | 0 | 60,000 | 2,500 | 0 | fee 2,500 |
| **W3** 58,000 of the old purchase refunded | 60,000 | 0 | 58,000 | 2,000 | 2,000 | 0 | fee 2,000 |
| **W4** All of it refunded, a new purchase of 10,000 kept | 60,000 | 0 | 60,000 | 0 | 0 | 0 | passes |
| **W5** A refund of 60,000 for a purchase never charged | 60,000 | 0 | 60,000 | 0 | 0 | 0 | passes |
| **W6** A new purchase of 60,000 refunded with 1,000 for shipping | 2,500 | 60,000 | 1,000 | 1,500 | 1,500 | 0 | fee 1,500 |
| **W7** As W5, with a refund of 70,000 | 60,000 | 0 | 70,000 | 0 | 0 | 0 | passes |
| **W8** As W2, but the merchant names no purchase | 60,000 | 0 | 60,000 | 0 | 0 | 0 | **passes** |
| **W9** Paid in full, then all of it refunded | 60,000 | 0 | 60,000 | 0 | 0 | 60,000 | passes |
| **W10** As W3, and 1,999 paid | 60,000 | 0 | 58,000 | 2,000 | 2,000 | 1,999 | fee 2,000 |

The same cases under the other options, with what the account owes before any fee:

| Case | Owed | D1 | D2 | D3 | D4 | D5 |
|---|---|---|---|---|---|---|
| W1 | 0 | **fee 2,500** | passes | passes | passes | passes |
| W2 | 60,000 | fee 2,500 | **passes** | fee 2,500 | fee 2,500 | fee 2,500 |
| W3 | 2,000 | fee 2,500 | fee 2,000 | fee 2,000 | fee 2,000 | fee 2,000 |
| W4 | 10,000 | fee 2,500 | passes | **fee 2,500** | passes | passes |
| W5 | 0 | **fee 2,500** | passes | passes | passes | passes |
| W6 | 1,500 | fee 2,500 | **passes** | fee 1,500 | fee 1,500 | fee 1,500 |
| W7 | −10,000 | **fee 2,500** | passes | passes | passes | passes |
| W8 | 60,000 | fee 2,500 | **passes** | fee 2,500 | fee 2,500 | **passes** |
| W9 | −60,000 | passes | passes | passes | passes | passes |
| W10 | 1 | fee 2,500 | fee 2,000 | fee 2,000 | fee 2,000 | fee 2,000 |

And for grace, on a statement of 60,000. "Kept" means that the purchases of the cycle bear no interest:

| Case | Paid | Left under D5 | Owed after it | D1 | D2 | D3 | D4 | D5 |
|---|---|---|---|---|---|---|---|---|
| **G1** 20,000 of it refunded | 40,000 | 40,000 | 0 | **lost** | kept | kept | kept | kept |
| **G2** A new purchase of 20,000 refunded | 40,000 | 60,000 | 20,000 | lost | **kept** | lost | lost | lost |
| **G3** All of it refunded | 0 | 0 | 0 | **lost** | kept | kept | kept | kept |

With W4 at the due day, D3 would also end the grace period of a cardholder who has returned everything the statement was about, because of a purchase that no statement has asked for yet.

**What the cases show**

- D1 charges a fee to an account that owes nothing, or is in credit (W1, W5, W7). D2 lets a cardholder avoid any payment by buying and returning something in each cycle (W2).
- D3 needs no memory of when a purchase was posted, and is wrong for W4 and for grace.
- **D4 and D5 differ in one kind of case, a refund that names no purchase.** W8 is the case against D5: 60,000 are owed, nothing is paid, and the account pays no late fee, gets no mark and keeps its grace. As long as merchants leave out the link, this can be done again in every cycle.
- The case against D4 is **W11**: the cardholder sends back everything on the statement, the merchant names no purchase, and a new purchase of 60,000 is kept. The cardholder owes nothing on the old bill and is charged 2,500. **W8 and W11 are the same records**: one new purchase and one refund that names none. No rule can treat them differently.

**Recommended: D5.** Between W8 and W11 the tie is broken for the cardholder, who does not write the merchant's message. The debt of W8 stays on the account, and the next statement asks for a minimum on it. In full:

- When a refund is credited, its new part is the lesser of its amount and what the named approval has had posted in the current cycle, less the new parts that earlier refunds of this cycle have taken of it. A purchase posted partly before and partly after the cut is therefore given back from its newest part first. For an unnamed refund the new part is 0.
- The due test fails when the payments since the cut are less than **the lesser of the minimum and what is left of the statement**. The late fee is at most that amount, so it stays within 12 CFR 1026.52(b)(2)(i)(A). As in that clause, a part already paid does not lower the limit (W10).
- The test for grace fails when the payments are less than what is left of the statement.
- **What a statement requires is never more than the account owes** before the payments made since the cut. This is a consequence and needs no test of its own: new parts are never more than the purchases posted in the cycle, so what is left of the statement and the remaining new purchases add up to no more than what is owed. So an account that owes nothing, or is in credit, fails no test, and a late fee still never uses up a credit balance (`../rules/rules-design.md` §6.6).
- The split is fixed by the step that credits. A refund credited one step before its purchase is posted is old for good, with the effect of W8.
- A refund credited by the step that closes the due day, or by an earlier one, is in time. A later one changes neither the mark nor the fee.
- **A late fee or interest charged before the refund stays.** The charge was right on its day. The regulation asks for related charges back when a billing error is corrected (1026.13(e)(1)), and an ordinary return corrects none. Where the cardholder has already given notice that the goods were refused or not as agreed, that is less clear, and it belongs to disputes.
- The statement is not rewritten. It keeps showing the minimum it was cut with, and nothing tells the cardholder that less is now required.

**What the rule has to know.** How much of the named approval was posted in the current cycle, at the moment the refund is credited. `posted` is the sum over all cycles and `settled_s` is the time of one step, so neither says it once a purchase is cleared in parts. Take a purchase of 30,000 with 12,000 posted before the cut and 18,000 after it, refunded in full. The new part is 18,000 and the old part 12,000.

| On the APPROVAL slot | The example gives | Judgement |
|---|---|---|
| Byte `51`: the cycle of the first posting | all 30,000 old | right for a purchase posted in one cycle; wrong here, with the effect of W8 on 18,000 |
| Byte `51`: the cycle of the latest posting | all 30,000 new | wrong the other way: 12,000 that nobody owes any more are still required |
| **Byte `51` with the cycle of the latest posting, and four bytes with the amount posted in it** | 18,000 new | exact |
| Four bytes alone, set to 0 at each cut | 18,000 new | exact, and each cut has to visit every approval of the account |

So byte `51` can still serve, and not alone. The third row is recommended: `last_cycle` at `51`, since a run has at most 121 cycles, and `last_cycle_posted` at `32..36`. An approval has at most 3,199,999,968 cents posted, which fits. Bytes `32..36` are held for stand-in on the tree, whose draft text leaves them unused on APPROVAL; `36..40` stay free. If one of the two is taken, the design text has to choose again among the bytes of §2.

| | D1 | D2 | D3 | D4, D5 |
|---|---|---|---|---|
| Bytes | none | none beyond A3 | none beyond A3 | five on APPROVAL; four in the REFUND slot for the new part |
| Attack | — | a refund on each side of the cut and of the due day | the same | the same, and the five bytes lost or wrong after a restart, which shows as a fee weeks later |

The last column also brings a check that nothing has today: the purchases of an account's current cycle equal the sum of `last_cycle_posted` over the approvals whose `last_cycle` is that cycle.

### Choice E. What does the statement show, with no byte free?

**E1. By subtraction.** The refunds of a cycle are what is missing between the other sums and the new balance.

**E2. A flag bit beside E1.** Bit 3 says that the difference is a refund.

**E3. A second statement slot** for each account and cycle, with a sum for refunds and room for later fields.

**E4. From the REFUND slots.** Each says in which cycle it was credited, so a statement's refunds are the slots with its index.

| | E1 | E2 | E3 | E4 |
|---|---|---|---|---|
| STATEMENT | nothing | one bit | a slot per cycle; 12 more per account in a year | nothing |
| Shows each credit with its day (1026.7(b)(3)) | no, a sum | no, a sum | no, a sum | yes |
| The check that a statement adds up | is gone: every wrong amount is a refund | is gone where the bit is set | holds | holds |
| A payout of an old credit balance later | the difference is taken, and cannot hold a second unknown | the same | has room | the difference is still free for it |

**Recommended: E4.** It needs A3. The new balance is the previous balance plus purchases, late fee and interest, less payments and refunds. `purchases` stays the sum of what was posted: a purchase refunded in its own cycle stands on the statement in full, and its refund beside it. The disputes area can keep its credits in the same way, in slots of its own. A program that shows the statement as text lists each refund as a credit with its amount and its `credited_day`.

### Choice F. What about a credit balance?

A cardholder who has paid for a purchase and then returns it is in credit. This area makes that common.

**F1. It is carried,** as after an overpayment: it stands on the ledger and on every statement until purchases use it up.

**F2. A payout after six months.** The issuer sends the money when a credit has stood on enough statements.

**F3. A payout on request.** F2's bytes, a record kind and a calendar of business days.

`regulation-z-gaps.md`, gap 2, chose F1 for now and asked that it be weighed again when interest has landed. **It is a departure from a rule, not only from practice**: 1026.11(a)(2) and (3) tell the issuer to pay the money out, and the card year does not. Refunds add weight to the gap and do not change its nature: the balance is visible and nothing is lost. A payout is a money flow of its own, out of the issuer, with a rule that looks back over months.

**Recommended: F1.** F2 is the natural next version. The rules have to say that refunds bring more accounts to the six months of 1026.11(a)(3), and that the card year does not do what the clause asks.

## 4. Recommended First Slice

One rules version, made of A3, B1, the recommended outcomes of choice C, D5, E4 and F1.

**Numbers.** The rules version and the record kind are the next free ones when the area lands. Expected are version 9, after interest, and record kind 11, with 9 and 10 left to disputes. The draft for tokens has 11 pencilled in, and tokens would take the next free kind. An area that lands earlier than planned moves these numbers.

**It claims** one record kind; a slot kind; APPROVAL `32..36` and `51`; and one run parameter. It claims no response code, no bit of `legs`, no approval state, nothing on AUTH, LEDGER or STATEMENT, and no bit of `flags` on any of them.

**No change into it during a run.** The new slots change `slot_count`, so a run follows this version from its first record or not at all. The change in mid-year that `mid-year-rule.md` allows does not exist for it.

**Parameter.** `F`, refunds per account in the run: `0 ..= 65,535`. The slots stand after the approvals. With `F = 0` there are none, and every refund is a dead letter. The manifest of this version always states it. The generator's default is the formula of choice A.

**Record.** `REFUND`, addressed to a REFUND slot, with an amount of `1 ..= MAX_AMOUNT`. The payload has the layout of a `CLEARING`: `account_slot`; `approval_slot`, or 0 when unnamed, which can mean nothing else because slot 0 is WORLD; and `merchant`.

**Slot.** The offsets are a proposal for the design text.

| Off | Field | Written |
|---|---|---|
| 0 | `legs`: bit 0, received | at intake |
| 4, 8, 12, 16 | `approval_slot`, `refund_amount`, `refund_s`, `merchant` | at intake |
| 48 | `state`: 1 credited | at settlement |
| 49 | `marks`: `OVER_REFUNDED`, `NOT_POSTED`, `AFTER_TEST` | at settlement, once |
| 50 | `credited_cycle`: the statement on which it stands | at settlement |
| 52 | `credited_day`: the day in which its window ends, as for a payment | at settlement |
| 56 | `new_part`: the part of the amount that is new | at settlement, once |

`AFTER_TEST` says that the account's last statement had its due test in an earlier step, so the refund came too late for it. `credited_day` cannot say that after missing TICKs: a late step credits a refund first and tests a due day long past afterwards. The refund is in time, and its day lies after the due day.

**Settlement.** For each account: window close, approvals, payments, then refunds in ascending number. A posting also writes `last_cycle` and `last_cycle_posted`: it adds to the amount when the cycle is the same, and starts it again when it is not. The due tests, late fees and closes of the day follow, and open-to-buy last. The next statement's minimum follows from its new balance by the formula there is.

**Time.** A refund is credited by the step that ends its window, as of the day it arrived. With at least one TICK a day that is within the one day of the manual and the 3 business days of the regulation. The date of the return, which `refund_s` does not claim to be, decides nothing. No refund is too old.

**Generator.** Draws under concern numbers of their own, so that no purchase, time or amount moves. Of 1,000 purchases 30 are refunded, 3 of them in two halves; three in ten are refunded in part. A refund comes 1 to 30 days after the clearing, and one in ten names no purchase. All of these are the card year's own numbers. A refund never exceeds what was posted, so the misfits of choice C come from edited streams. The draws belong to the purchase attempts, so the generator can count them before it writes anything, and it refuses an `F` below the largest count. A refund that would fall after the end of the range is not written and is counted in the manifest. Cardholders pay by their statement and do not react to a refund. One who pays a statement in full after a refund is then in credit, which is the commonest way there and is wanted.

**Invariants that change or are added**

- For each account, the balance is what was posted, plus fees and interest, less payments and credited refunds. The same terms hold for each statement and for the current cycle (V2 to V4).
- `cycle_purchases` is the sum of `last_cycle_posted` over the approvals whose `last_cycle` is the current cycle. For each approval, the new parts of that cycle's refunds are at most that amount.
- *The late fee* (V24, V25) is the lesser of the amount that applies and the required amount, with the old parts of the refunds of that cycle that do not carry `AFTER_TEST`. This is exact at every barrier of every stream, also behind missing TICKs.
- *The mark for a missed minimum* (V20) keeps its form: it is 1 only for a tested statement with a minimum, it is 1 whenever such a statement got less than the required amount even with every payment and every old part up to the end of the cycle, and it is decided in full at the barriers behind the step that ends a due day. The mark for a lost grace period is judged in the same way.
- *No fee without a debt.* At the barrier behind the step in which a due test failed, the account owes more than the late fee it was just charged.
- A refund slot is credited exactly when it was received, at a clean barrier. Its marks and its `new_part` do not change once set.
- `credited_day` lies after the closing day of the statement before `credited_cycle` and not after that of `credited_cycle`, in a stream without missing TICKs. No other invariant reads it.
- With the ingress: each accepted refund number of an account is credited once, with the amount of its first record.

**What is given up**

- **A refund beyond an account's last place is not credited.** It stands in the dead letters.
- No authorization of a refund, no pending refund shown to the cardholder, no answer to the merchant.
- No reversal of a refund. A merchant's duplicate under a second number is credited twice.
- No clocks for the merchant: neither the 7 business days of 1026.12(e)(1) nor the days of the manual. A late refund is credited and not marked, and the cardholder bears the wait.
- No hold on refunded money and no review of a misfit, which the manual allows an issuer.
- **No payout of a credit balance**, which 1026.11(a)(2) and (3) demand.
- No minimum payment, for a cycle, from a cardholder whose new purchase is refunded without a link (W8).
- No notice to the cardholder that a refund has lowered what a statement asks for.
- No surcharge or currency difference in a refund.
- Money that the issuer gives back by its own decision, such as goodwill, a reward, a fee or interest, is no refund here and is not modelled.

### What the neighbours need

**From interest.**

- *The day's balance.* From its day on, a refund lowers it. When one step closes several days, a refund counts on all of them, as a payment does.
- *A cycle that is free of interest so far.* The day adds the new purchases only. They have to be taken less the new parts of the refunds credited so far, and never less than 0. The old parts are not taken off here, also not those of an unnamed refund or of a purchase never charged; they come off what is left of the statement.
- *Nothing spills over.* An old part can be larger than what is left of the statement. Then the statement is covered, grace is kept, and the sum of the free cycle is dropped. Where grace is lost, something is left of the statement on every day up to the due day, and the two parts add up to no more than the account owed.
- *Grace.* The full-balance test, and the unpaid part charged when it fails, both use what is left of the statement in place of its new balance.
- *No recount.* A refund lowers balances from its day on. Interest already charged on the purchase is not given back.
- *Rounding, rates and the statement's sum of cent-days* stay as they are. Interest must leave APPROVAL `32..36` and `51` alone.

**From disputes.**

- *A refund is no dispute credit.* When a dispute is upheld, the issuer's credit stays in the dispute's own slot and is no `REFUND` record. The statement shows both kinds.
- *One item, one subtraction.* A disputed amount is taken out of what a statement requires, and a refund of the same item lowers what is left of it. The same money must not come off twice. The refund goes first, and of the disputed amount only what exceeds the refunds that name the purchase comes off as well. On a statement of 100,000 with an item of 60,000 disputed and then refunded, 40,000 are left and not 0. The dispute then ends with at most that excess.
- *A refund after the issuer has credited the same item* puts the account ahead. Comment 13(c)(2)-2 lets the issuer take its own credit back once the merchant's has posted, as long as what remains covers the error and the cardholder pays no fee because of the timing. That debit is the disputes area's.
- *An unnamed refund* cannot be matched. The area has to say that it leaves the dispute alone.
- *A refund that never came.* Read narrowly, 1026.13(a)(4) does not cover it when the merchant issued none. The cardholder's ground may then be (a)(3), goods not accepted or not as agreed, or the claims and defences of 1026.12(c). Clause (a)(4) covers a refund that reached the issuer and was credited wrongly or not at all. Which of these to model is that area's decision.
- *The 60 days for a notice* need a source of their own. They run from the first statement that shows the alleged error (1026.13(b)(1)), and for a purchase cleared in parts that can be another one for each part. APPROVAL `51` moves on with each cycle that posts a part, so it cannot be used for that.

**From the life of an approval.** Every step that posts a part, whatever the state of the approval, writes `32..36` and `51`. A refund between two parts is split by what is posted by then, and a later part changes neither the split nor the marks.

**What refunds need from none of them.** Stand-in, the request limit and tokens change nothing: a refund names an account and an approval, never how the approval came about.

## 5. The Attack That Lands with It

| Edge | Cases |
|---|---|
| Restart | killed after a commit that holds a refund received and not yet credited; after the step that credits it; the same refund again after the restart |
| Repeat | in the same window, in a later one, in a later cycle; the same slot with another amount; two refunds of equal amount in two slots, which are both credited |
| Order | a refund one window before its clearing, in the same window, one window after; between two parts of its purchase |
| Size | exactly what was posted, one cent above, two partial refunds that end exactly on it and one cent above |
| Purchase | open, expired, reversed, declined, never requested, unnamed, another account's; cleared in parts on both sides of a cut and refunded by one cent less than the new part, by exactly the new part and by one cent more; two refunds that share one new part |
| Cycle | in the last window before a close and the first after it; a purchase of the old cycle refunded in the new one |
| Due day | in the last window that counts and the first that does not; what is left of the statement one cent below the minimum, equal to it, one above; a new purchase refunded, which must not help; behind missing TICKs, a late step that credits a refund and then tests the due day |
| Credit balance | paid in full, then refunded; the credit used up by a purchase for exactly that amount and by one a cent larger; a statement that shows a credit asks for nothing |
| Account | not open; its last refund slot, and the one behind it, for the last account of the table too: a dead letter, and no balance moves |

It brings failures that nothing before it has. Money can be lost or given twice **in the cardholder's favour**, where no decline or fee shows it. Five bytes written at a posting decide about a fee weeks later. And a second kind of slot, beside the approvals, has to be found again after a restart.

**How it could pass while the feature is wrong**

1. **No image ever holds a waiting refund.** In a well-formed stream every CHECKPOINT follows a TICK, whose step has just credited everything. A pipeline that forgets a received refund at a restart would survive every kill. *Prevention:* streams with a CHECKPOINT between a refund and the next TICK, a kill aimed there, and a floor that requires a compared barrier with a refund received and not credited.
2. **Old and new never matter.** If most accounts pay their minimum, any reading of choice D gives the same fees. *Prevention:* floors that require, for D5 against each of D1 to D4, a due test on which the two disagree, and the same for grace.
3. **The marks agree with a wrong rule.** The invariants read `new_part` and `credited_cycle` from the slot, and one program writes both these and the fee. *Prevention:* the comparison with the oracle, and the cases W1 to W11 and G1 to G3 with the values worked by hand in choice D.

Planted defects to be caught: a balance held at 0 that should go below; a refund added to `cycle_payments`; a refund taken off `cycle_purchases`; `last_cycle_posted` that goes on adding across a cut; a new part taken twice by two refunds; an unnamed refund treated as new; the whole of a refund treated as new when it is larger than its purchase; the shipping of W6 left out; a refund credited again when its leg is repeated in a later window; a refund slot that settlement's list misses after a restart.

## 6. What Only Julian Can Decide

For a reader who does not know the project: the card year is a simulation of US credit card accounts with invented data, invented issuers and one set of rules. Messages are handled as they come, and once an hour a *settlement step* posts purchases, credits payments, and at midnight closes days and cuts statements. A statement asks for a minimum payment, and missing it costs a late fee of at most that minimum. Interest will be charged by daily balance, with a grace period for accounts that pay in full. Results are compared byte for byte between two independent programs while one of them is killed at random, so every case needs exactly one answer. Rules are added in numbered versions and an old version never changes. "Reversing later" therefore always means a new version, and what is named below is its extra cost.

1. **Does each refund get its own numbered record, with a fixed number of places per account that follows from the refund rate and the length of the run (66 for the year, at 33 refunds for 1,000 purchases), although a refund beyond the last place would be rejected and not credited?** Recommended: yes.
   *Rests on:* a repeated message has to be recognised and each refund has to be checkable. The rate has no source, and a specialist's figure would replace it. No generated data reaches the limit; an issuer has none, and 12 CFR 1026.12(e)(2) knows none. *Reversing later:* the number is a setting and cheap to change. The record is expensive to give up: the layout of the table, the statement rule and what disputes read all change.
2. **Is it enough that a refund arrives as a finished, cleared transaction, without a request to the issuer before it and without a pending refund shown to the cardholder?** Recommended: yes, stated as a departure.
   *Rests on:* rule 2.13.2, under which the authorization releases no money. **The manual says two things**: rules 2.13.1 and 3.3.1 require the authorization in the United States, the first since 1 October 2025, and a table in 3.14.1 says that the refund of a chip or magnetic-stripe purchase may do without it. Which one holds is for the specialist; the recommendation is the same either way. *Reversing later:* moderate. A second message and a pending state; there is room for both.
3. **May a refund arrive without saying which purchase it belongs to, and be credited?** Recommended: yes.
   *Rests on:* rule 2.13.1, which recommends the link and does not require it. This answer brings up question 10, which decides about fees. *Reversing later:* cheap. One check at the door.
4. **Is a refund that is larger than its purchase credited in full, with a mark?** Recommended: yes.
   *Rests on:* 12 CFR 1026.12(e)(2), "the amount of the refund", and return shipping, which rule 3.14.1 allows on top. An issuer could hold the excess or look into it (2.13.2). *Reversing later:* moderate, as for questions 5 to 7. A refund that is held back needs a queue, or a refusal that somebody follows up.
5. **Is a refund credited in full when its purchase was never charged, because the charge is still to come or no such purchase was ever requested?** Recommended: yes, with a mark.
   *Rests on:* the same clause, and our reading of rule 2.13.2 that the money comes with the clearing. If the charge still comes, the two cancel out. An issuer could hold the credit until it has matched it. *Reversing later:* moderate.
6. **Is a refund credited in full when the approval of its purchase had expired or been reversed and nothing was charged?** Recommended: yes, with a mark.
   *Rests on:* as question 5. An issuer could hold or review it. *Reversing later:* moderate.
7. **Is a refund credited in full when its purchase was declined and nothing was charged?** Recommended: yes, with a mark.
   *Rests on:* as question 5. This is the case in which an issuer would most likely look first, since the merchant gives back what it never received. *Reversing later:* moderate.
8. **Is a refund no payment, so that the minimum is still due, unless less than the minimum is left of that statement?** Recommended: yes.
   *Rests on:* a house rule. No regulation or network rule that was read decides it. The help pages of Discover and Capital One, which are one company's, say the first half: a refund is no payment, and the minimum is still due while a balance is carried. The second half is our inference from "while a balance is carried"; without it an account that owes nothing would be charged a fee. No cardholder agreement was read. *Reversing later:* cheap in the layout, costly in results: every fee and every example around a refund changes.
9. **Does a refund lower what the last statement asks for, for the late fee and for the grace period alike, except for the part that gives back purchases charged to the account since that statement?** Recommended: yes.
   In other words: a returned purchase from this statement or any earlier one counts for the cardholder, also one long paid for, and so does everything that matches no purchase. Only the return of something charged since the statement does not, because the statement never asked for it. The day that counts is the day of the charge, not that of the sale.
   *Rests on:* **no source for any split into old and new was found in issuers' practice.** The reason is the worked case W2: if every refund counted, buying and returning would avoid any payment. An issuer may set conditions on a grace period (comment 54(a)(1)-1). It follows from the rule that no account is charged a late fee when it owes nothing. *Reversing later:* cheap in the layout, five bytes fall out of use; costly in results.
10. **Does a refund that names no purchase count for the cardholder in question 9, even though someone who buys and returns something since the statement then owes no minimum that month if the merchant left out the link?** Recommended: yes.
    *Rests on:* cases W8 and W11 of choice D. The issuer receives the same messages from this cardholder and from one who has returned everything on the bill, and cannot tell them apart. Saying no would charge the second one a late fee. How often a real refund comes without a link, and what an issuer then does, is the first thing to ask a specialist. *Reversing later:* cheap in the layout, costly in results.
11. **Do a late fee and interest that were charged before the refund arrived stay charged?** Recommended: yes.
    *Rests on:* 1026.13(e)(1), which gives related charges back for a billing error and says nothing of a return, and 1026.12(e)(2), which asks for the amount of the refund. An issuer may waive them on request; the card year has no such request. *Reversing later:* expensive. It needs the kind of recount over earlier statements that disputes will bring, so it is best weighed again after them.
12. **Does a refund count from the day the issuer receives it, and not from the day the goods went back, so that the cardholder bears the time the merchant takes?** Recommended: yes.
    *Rests on:* comment 12(e)(2)-1, which measures the issuer's time from receipt. The merchant has up to 7 business days before that (1026.12(e)(1)), and a fee or interest that falls into them stays. *Reversing later:* expensive once interest runs, since closed days would have to be opened again.
13. **Does an account in credit simply stay in credit, although Regulation Z tells the issuer to pay the money out on written request and to try to after six months, and although refunds will make this more common?** Recommended: yes for this version, with the payout after six months as the next small one.
    *Rests on:* nothing but the order of work. **This departs from a rule**, 1026.11(a)(2) and (3), and not only from practice. Meanwhile nothing is lost and every statement shows the credit. *Reversing later:* cheap to moderate. Choice E keeps the way open.
14. **Is it acceptable that a merchant cannot take back a refund sent by mistake, so that a duplicate stays credited?** Recommended: yes, stated.
    *Rests on:* rules 2.11.1 and 2.13, which allow it only for a documented clerical error, within a day and with the issuer's agreement. *Reversing later:* moderate. One record kind, a debit that is no purchase, and a rule for when the issuer agrees.
