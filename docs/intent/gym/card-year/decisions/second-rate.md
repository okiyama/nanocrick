---
node: card-year
---

# Decision: A Second Interest Rate, and Which Balance a Payment Repays

**Status: draft for decision. Nothing described here is built, and no option is chosen until Julian chooses it.**

## 1. Context

With interest, an account has one balance and one rate. A payment then lowers "the balance", and nobody has to ask which part of it. Regulation Z has a rule for exactly that question, 12 CFR 1026.53: what a cardholder pays above the minimum goes to the balance with the highest rate first. With one rate the rule has nothing to order, so the card year can neither keep it nor break it.

This area gives an account a second balance at another rate. The usual second balances are cash advances and balance transfers, and the card year has neither. The first question is therefore what else can give an account a second rate.

What makes the area worth having is a new kind of error. Until now a wrong amount changed a total, and every total is checked. When a payment is put on the wrong one of two balances, the account still owes the right amount. The mistake shows only weeks later, as interest that is a little too high.

Words are used as the leaves define them: *leg*, *intake*, *window*, *settlement step*, *approval*, *due test* and *current cycle* in `../rules/rules-design.md` §1.1, *barrier* in its §7. More are used here:

| Word | Meaning |
|---|---|
| Standard rate, standard balance | The rate the account was opened with, and what it owes at that rate |
| Offer | The issuer's promise that purchases of one period bear another, lower rate until a named day |
| Offer balance | What the account owes at the rate of its offer |
| Window of an offer | The days on which a purchase must be made to belong to it. Not the settlement window |
| Promotional offer | An offer whose rate is simply lower. Nothing is charged afterwards for the time it ran |
| Deferred-interest offer | An offer without interest if its balance is paid in full by the last day. Otherwise the interest of the whole time is charged at once |
| Accrued interest | Of a deferred-interest offer: what will be charged if the balance is not paid in full |
| Excess | The part of a cycle's payments above the minimum payment that the last statement asked for |
| Split | How much of the payments credited since the last cut went to each balance |

Amounts are in cents. Rates are annual.

**What published text says**

| Source | State | What it settles |
|---|---|---|
| 12 CFR 1026.53(a), (b); all comments to it | opened and read | The excess goes to the balance with the highest rate first, then down in order. In the two billing cycles before a deferred-interest offer ends it goes to that balance first. The rule does not say how the minimum itself is applied (comment 53-1). The issuer may use the rates and balances of the day the preceding cycle ends, of the day of crediting, or of a day between, and generally keeps to its choice (53-2). Money avoids an amount in dispute as far as it can (53-3). Balances at one rate may be treated as one, and a deferred-interest balance counts as 0% while its offer runs (53-4) |
| 1026.54; all comments to it | opened and read | No interest on what was repaid before grace ended. The issuer may put conditions on a grace period and limit it to types of transactions (comment 54(a)(1)-1). 1026.53 has to be followed also where grace is lost by it (-3) |
| 1026.55(a), (b)(1), (3), (4), (c); comments 55(b)-1 to -5, 55(b)(1), 55(b)(3), 55(b)(4), 55(c) | opened and read | No rate rises but under a listed exception. A temporary rate lasts at least six months, with its length and the later rate disclosed before (55(b)(1)); a deferred-interest offer falls under the same exception. An increase by advance notice is not possible in the first year of an account (55(b)(3)(iii)). A penalty rate needs a minimum payment more than 60 days late (55(b)(4)). An increase may wait for the first day of the next cycle (55(b)-2.iii) |
| 1026.55(b)(2), (5) to (7), and their comments | section text only | Variable rates, workouts, servicemembers, index changes: nothing here rests on them |
| 1026.7(b)(3) to (8), (14); comments 7(b)-1, 7(b)(4) to (8) | opened and read | A statement shows each rate with its balance and its interest; for deferred interest the last day, on the front page, and the accrued interest apart from interest charged |
| 1026.9(g); (c)(2)(v)(B) with comments 9(c)(2)(v)-1 to -14 | opened and read; the rest of 1026.9 in part, comments 9(g) not | 45 days' notice before a penalty rate. No notice at the end of an offer whose end was disclosed at its start |
| 1026.16(g)(2), (h)(2) | definitions read | "Promotional rate" and "deferred interest" |
| 1026.59 | opened, section only | An issuer reviews a raised rate at least every six months |
| CFPB Bulletin 2014-02, 3 September 2014 | opened and read | Under the practice it describes, someone who takes a promotional rate loses the grace period on new purchases unless the entire statement balance, the promotional part included, is paid by the due date |
| CFPB, *The Consumer Credit Card Market*, December 2017, sections on deferred interest, payment allocation and grace periods | read in part | By then some issuers let a cardholder keep the grace period while a transferred balance is carried, if new purchases are paid in full. Deferred-interest offers are common on store cards, and the charge at the end is made at the account's retail rate |

The regulation is the eCFR issue of 2026-12-22 (`../card-year-design.md` §8). **No source that was read says how issuers apply the minimum payment itself** among balances. No card-network rule was looked for, because allocation is a matter between issuer and cardholder.

## 2. Criteria

In the project's order; the first two are gates.

- **G1, no change to the engine** (`intake-and-settlement.md`).
- **G2, earlier rules versions keep every byte.** This is one more rules version. Every byte, bit and record kind it uses is reserved, zero or rejected below it.
- **K1, the regulation is met, or the departure is named.**
- **K2, a wrong split can be seen.** An invariant has to find money on the wrong balance although the sum is right, from one table and at every barrier.
- **K3, a restart brings the split back.** The order in which payments happened to arrive must not have to be remembered.
- **K4, an attack that can fail lands with it.**
- **K5, the thinnest complete slice first.** Complete means: a second balance, its interest, the split, grace, the statement and the end of the offer.
- **K6, scarce room.**

What is free once stand-in, clearing in parts, interest and refunds are in, by their texts and drafts. Nothing is claimed here; §4 says what is needed.

| Place | Free | Enough? |
|---|---|---|
| AUTH | byte `39`; bytes `46..48`, and `48..64`, which are held for tokens | no: an offer is not the business of the authorization path |
| LEDGER | `28..32` and `60..64` | no: the second balance, its purchases and its sum of daily balances are three numbers of eight bytes |
| STATEMENT | no byte; bits 3 to 7 of `flags`, bit 2 being wanted by disputes | no |
| APPROVAL | a few bits of `legs` and `flags`; `40..48`, held for a rule added to a running year | nothing is needed there (choice B) |
| Record kinds | the numbers behind those of disputes, refunds and tokens | one is needed |
| Response codes | 8 to 14 on the tree, some of them wanted by other drafts | none is needed |

## 3. The Choices

### A. What gives an account a second rate

| | A1. A promotional rate on the purchases of a period | A2. A deferred-interest offer | A3. A penalty rate | A4. A new rate for new purchases only |
|---|---|---|---|---|
| What happens | The issuer offers, say, 0% or 6% on purchases of one month until a named day at least six months later | The same, but the interest is reckoned at the standard rate and charged at the end if anything is left | A minimum payment more than 60 days late raises the rate | From a day on, purchases cost more; what is owed already keeps its rate |
| Two balances at once | from the first purchase after the window, or beside it, until the offer ends | the same | hardly: the higher rate may take in the whole balance. Two arise when it is made to apply to new purchases only, or after the cure, which restores the old rate for old transactions only | from the change until the old balance is repaid |
| Which part of the regulation it brings into play | 1026.53(a); 1026.55(b)(1); 1026.7(b)(4) to (6) | also 1026.53(b)(1)(i), the only place where the order turns round, and 1026.7(b)(14) | 1026.55(b)(4), 1026.9(g), 1026.59 | 1026.55(b)(3), (c); 1026.9(c)(2) |
| Lawful in a year whose accounts open on its eve | yes | yes | yes | **no**: 1026.55(b)(3)(iii) forbids the increase in an account's first year |
| What it needs | an offer per account, a second balance | the same, and one more sum | the age of every missed minimum, a notice with 45 days, a cure by six payments in time, a review every six months | a notice with 45 days, 14 days of overlap, a run of two years |
| What it lets a test attack | the split, two graces, a balance that ends | also a cliff: one cent left on the last day | long clocks across restarts | as A1, in long runs only |

A1 and A2 are one mechanism with two endings. A2 costs eight bytes more, and it makes a wrong split dear: the money that went to the wrong balance decides whether months of interest are charged. A lower rate is always allowed (comment 55(b)-3), so neither needs a notice.

*Worked.* A purchase of 120,000 on 10 February by an account that closes on the 1st of each month, at a standard rate of 24%. The offer ends on 1 September. Interest charged up to the close of 1 October, with the rules recommended below:

| Payments, each on the 20th | No offer | Promotional, 6% | Promotional, 0% | Deferred interest |
|---|---|---|---|---|
| six of 20,000, March to August | 7,890 | 1,878 | 0 | 0 |
| the same, the last one cent short | 7,890 | 1,878 | 0 | **9,306** |
| five of 20,000, and the sixth on 5 September | 8,155 | 1,962 | 49 | **9,516** |
| the minimum each month | 16,283 | 5,532 | 2,021 | **17,339** |
| the whole first statement in March | 0 | 0 | 0 | 0 |

No payment reaches the account by 24 August in the third row, so a late fee is charged there as well, which the table leaves out. Where something is left, deferred interest is dearer than no offer at all, because its interest runs from the day of purchase, without a grace period. That is how such offers work, and it is why the regulation turns the order of payments round at their end.

**Recommended: A1 and A2**, as two kinds of one offer, in one version. A1 is built first and A2 on top of it. A3 is a possible later version. A4 cannot lawfully happen in the card year's named year and is left to longer runs.

### B. Which purchases belong to the offer, and who says so

**Who.** *B1:* a record from the issuer to one account, with the kind, the rate, the window, the length and a least amount. *B2:* run parameters, the same offer for everybody. *B3:* a mark on each purchase, set by the merchant or at the authorization. B2 needs no record, and then no message can be late, repeated or lost. B3 lets a clearing decide about a rate and takes a bit on every approval. B1 is how an offer reaches a cardholder, and its record brings its own mismatches.

**What it covers.** Every purchase of the window, or only those of a kind of merchant, or only those of a certain size. Comment 55(b)-5 allows both limits and names "purchases over $100". With no limit at all the account makes hardly any standard purchases during the window. A least amount keeps both balances growing side by side and gives the record's amount field a meaning; 1 means every purchase.

**Which day.** An offer speaks of purchases *made* in a period. A purchase is requested on one day and posted some days later.

| Window 2 February to 1 March, least amount 10,000 | By the day of the request | By the day of posting |
|---|---|---|
| requested on 1 March, posted on the 3rd, 50,000 | offer | standard |
| requested on 1 February, posted on the 3rd, 50,000 | standard | offer |
| requested on 28 February, posted in two parts on 1 and 4 March | offer, both parts | the first part offer, the second standard |
| never requested, cleared on 3 March | standard, by the day of the clearing | standard |
| requested for 10,000, posted with 9,500 | offer: the requested amount counts | the same |
| requested for 9,999, posted with 10,500 | standard | the same |

The first row costs an account that pays its minimum 4,577 by 1 September at 24%, and nothing at 0%. A cardholder who bought on the last day of an offer would complain, and rightly. The day of the request also needs no mark on the approval: the approval holds the second of its request and its amount, and the offer holds its days, so membership can be worked out again at any time. For a purchase that posts without a confirmed approval, always the second and the amount of its clearing count, also when a request turns up later.

One reading goes against this. Where a merchant held an estimate, comment 55(b)-4 dates the transaction by the day on which the actual amount arrives. The house rule is kinder in the window's last days. On its first day it is stricter for a purchase estimated the evening before.

**Recommended: B1, with a least amount, by the day of the request.**

### C. How many balances, and where they live

| | C1. One slot per account and one per account and cycle | C2. A mark and a remainder on each approval | C3. As C1, once for each offer an account may hold at a time |
|---|---|---|---|
| Room | `1 + C` slots per account: 13 in the named year, beside 1,104 with refunds, so 1.2% more. 832,000 bytes for 1,000 accounts | eight bytes on each approval, which are not there | `1 + C` slots per offer |
| A payment | touches two balances | walks through all approvals of the account that are still owed | sorts the balances by rate |
| What 1026.53 gets to do | an order of two | an order of two or more | "the remaining balances in descending order" with three rates |
| Invariants | from the pair of slots | from up to 1,024 slots | from all pairs |

The standard balance needs no slot of its own. LEDGER keeps the whole balance, the new slot holds the offer balance, and the difference is standard. Every sum that exists today keeps its meaning.

C1 allows one offer per account in a run. What it gives up is an order among three rates, and with it the overlapping offers with different last days of which the CFPB's report speaks. C3 can follow as another version; the slots are the same.

**Recommended: C1.**

### D. The day whose rates and balances count

Comment 53-2 lets the issuer choose. *D1:* the end of the preceding cycle, so the balances printed on the last statement. *D2:* the day the payment is credited.

*Worked.* The statement shows 20,000 standard and 50,000 offer, and a minimum of 2,500, which goes to the offer (choice E). What is owed afterwards, as standard / offer:

| Since the cut, in this order | D1 | D2 |
|---|---|---|
| standard purchase 10,000; payment 22,500 | 10,000 / 47,500 | 10,000 / 47,500 |
| standard purchase 10,000; payment 27,500 | 10,000 / 42,500 | 5,000 / 47,500 |
| payment 27,500; standard purchase 10,000 | 10,000 / 42,500 | 10,000 / 42,500 |
| standard purchase 10,000; payment 75,000 | 5,000 / 0 | 0 / 5,000 |
| offer purchase 8,000; payment 75,000; standard purchase 10,000 | 5,000 / 8,000 | 10,000 / 3,000 |

D2 is often the better one for the cardholder. But under D2 the result depends on whether a purchase posted before or after the payment (rows 2 and 3). To judge it, a checker needs the day of every payment, and no slot keeps one. Under D1 the split follows from five amounts that the table holds anyway: the two parts of the last statement, its minimum, the payments credited since, and the new debits since. A payment that arrives out of turn, or twice, or in two halves, changes nothing but the sum. D1 therefore meets K2 and K3, and D2 neither.

**Money beyond the statement.** The regulation's own example puts it on new purchases (comment 53-2.ii). Under D1 it is money in hand until the cut: it covers the new standard debits, then the new offer purchases, as they stand at each step, and what still remains is a credit. The last row shows the consequence. The payment first covers 5,000 of the new offer purchase, and when the standard purchase posts, those 5,000 move over to it. That is in the cardholder's favour, because the dearer debt is covered, but **comment 53-2 does not describe a reallocation after the day of crediting**. It happens only when the whole statement is paid, more is paid as well, and both kinds of purchase are made in one cycle. The strict alternative remembers what such a payment has covered, which needs eight bytes more and brings back the order of events for this case.

**Recommended: D1, with money beyond the statement held in hand until the cut.**

### E. Which balance the minimum payment repays

The regulation leaves this open (comment 53-1). *E1:* the lowest rate first. *E2:* the highest rate first, the same order as for the excess.

### F. Grace with two balances

The rule for one balance is that a statement paid in full by its due day bears no interest, and one that is not loses its grace. *F1:* grace asks for the whole statement balance, the offer included. *F2:* each balance is tested by itself: the split says how much of its part of the statement has been paid, and a balance whose part is covered stays free.

F1 is the practice described by the bulletin of 2014. F2 lies near what the report of 2017 says some issuers had changed to. The regulation allows both. Under F1 a cardholder who uses an offer as intended, leaving it unpaid while it runs, pays interest on every daily purchase from its first day.

*Worked, E and F together.* An offer purchase of 100,000 on 10 February at 0%, and a standard purchase of 20,000 on the 12th of each month from February to July at 24%. Payments on the 20th from March to August. Interest charged up to the close of 1 September:

| Pays each month | F1, E1 | F1, E2 | F2, E1 | F2, E2 |
|---|---|---|---|---|
| the whole balance | 0 | 0 | 0 | 0 |
| the standard part, at least the minimum | 2,868 | 2,561 | **2,868** | **0** |
| the standard part and the minimum | 2,561 | 2,561 | 0 | 0 |
| the same, one cent less | 2,562 | 2,561 | **2,562** | **0** |
| half of the balance | 2,574 | 2,561 | 25 | 0 |
| the minimum | 10,208 | 9,179 | 10,208 | 9,179 |

Every row pays at least the minimum, so no column has a past-due mark or a late fee. The due test asks how much was paid and not where it went.

**For E, recommended: E1.** It is the choice under which the border at the minimum decides money: with E2 the minimum and the excess go the same way, except at the end of a deferred-interest offer, and an error at the border has no effect that a test could see. For the cardholder it is the dearer one: by 1,029 in the last row, and by 2,868 for someone who pays exactly the standard part. That it is common practice is a belief and not a finding. This is the first thing to ask a specialist, and changing it touches one line of the rules and no byte.

**For F, recommended: F2.** The interest then depends on the split, so a wrong split is found in the money as well. With E1 the amount that keeps the standard balance free is its part of the statement and as much of the minimum as the offer absorbs. A statement shows that amount.

### G. Where the other money goes

**A late fee** joins the standard balance (comment 7(b)(4)-4 has that case).

**Interest of the offer.** *G1:* it joins the offer balance. *G2:* it joins the standard balance and from then on bears the higher rate. The account of choice F, with an offer at 6%, interest up to 1 September:

| Pays each month | G1 | G2 |
|---|---|---|
| the minimum | 12,992 | 13,103 |
| 20,000 | 6,442 | 6,554 |
| half of the balance | 1,140 | 1,140 |
| the standard part and the minimum | 2,830 | 2,793 |

In the last row the payment follows the statement, so under G2 it is larger, by 2,353 in total. Under G2 a promotional balance slowly turns into a standard one while its rate was promised until a day. **Recommended: G1.**

**A refund.** *G3:* it lowers the balance its purchase belongs to. *G4:* it lowers the dearer balance first. The regulation orders payments by the consumer and does not speak of refunds. With the statement of choice D, a refund of 10,000 for an *offer* purchase, and what is owed then as standard / offer:

| Paid in the cycle | G3 | G4 |
|---|---|---|
| nothing | 20,000 / 40,000 | 10,000 / 50,000 |
| 2,500 | 20,000 / 37,500 | 10,000 / 47,500 |
| 12,500 | 10,000 / 37,500 | 0 / 47,500 |
| 22,500 | 0 / 37,500 | 0 / 37,500 |

G4 favours the cardholder with a promotional offer and hurts with deferred interest: whoever returns the sofa still finds it in the balance that has to be paid by the last day. **Recommended: G3.** A refund that names no purchase, or more than its balance has left, goes to the standard balance first and then to the offer.

**A credit for a dispute** lowers the balance of the disputed purchase, for the same reason. While the dispute runs, payments go around the disputed amount (comment 53-3). With 20,000 of a standard part of 30,000 in dispute, an offer part of 50,000, a minimum of 2,500 and a payment of 42,500, the split is 10,000 to the standard balance and 32,500 to the offer, and not 30,000 and 12,500.

### H. The end of an offer

**When.** The window is a number of whole cycles and begins with the cycle after the offer is taken in. The offer ends with a cycle, at least six cycles after the window's last. Cycles here run from a day of the month to the same day, so six of them are six calendar months, also for a purchase on the window's last day. That satisfies the strictest reading of 1026.55(b)(1) (comments 55(b)(1)-2.iii and -2.iv). No cycle ever has two rates for one balance. The alternative, a last day anywhere in a cycle, splits the cycle's sum and brings no failure of its own.

**What becomes of the balance.** After the interest of the last cycle, the offer balance joins the standard balance, with which it shares the rate from then on (comment 53-4). For a deferred-interest offer that is where the cliff stands:

| Case of choice A, deferred interest | H1. All accrued interest is charged | H2. Only that on the part not paid |
|---|---|---|
| paid in full by 1 September | 0 | 0 |
| one cent left | 9,113 | 0 |
| 20,000 left, paid on 5 September | 9,284 | 2,695 |
| 105,000 left, only minimums paid | 15,292 | 14,153 |

The definition in 1026.16(h)(2) and the CFPB's report describe H1: the interest is waived only if the balance is paid in full. **Recommended: H1.**

**The minimum after the cliff.** By the formula for interest, the minimum contains the interest of its statement in full. In the four rows the next minimum is then 0, 9,114, 12,101 and 16,494; the third contains a late fee of 2,500. If the accrued interest were left out of the formula it would be 0, 2,500, 2,817 and 2,500. In the second and fourth row, an account that goes on paying 2,500 is marked past due and charged a late fee under the first reading only. The first keeps one formula and lets no interest be carried along unpaid. No source was read on it. **Recommended: one formula, the accrued interest included.**

## 4. Recommended First Slice

One rules version, made of A1, A2, B1, C1, D1, E1, F2, G1, G3 and H1. Version 15 is planned for it.

**It needs** one record kind; two slot kinds, one slot per account and one per account and cycle; and one run parameter. It needs no response code, no approval state, no bit on any existing slot, and nothing on AUTH, LEDGER, STATEMENT or APPROVAL. Both operators' masks stay as they are, and G1 holds: the offer record is written at intake by the issuer's operator in its own zone, and everything else is settlement.

**No change into it during a run.** The new slots change `slot_count`. A run follows this version from its first record or not at all.

**Parameter.** Offers per account in the run, 0 or 1. With 0 there are no new slots, and every offer is a dead letter.

**Record.** `RATE_OFFER`, from the issuer, addressed to the account's OFFER slot. The amount is the least amount of a purchase, `1 ..= MAX_AMOUNT`. The payload names the account slot, the kind (1 promotional, 2 deferred interest), the rate, the length of the window in cycles (1 to 12) and the number of cycles from the window's end to the last day (6 to 36). A deferred-interest offer has rate 0. The record stands for the disclosure of length and later rate that 1026.55(b)(1)(i) wants beforehand.

| The record is | Outcome |
|---|---|
| out of range, or its slot is not that of its account | dead letter, nothing written |
| the account's first | written; the next step takes it in |
| a repetition, or a second offer with other terms | dropped; the first one counts |
| for an account that is not open when the step takes it in | refused for good, `REFUSED_NOT_OPEN` |
| at a rate not below the account's standard rate | refused for good, `REFUSED_RATE` |
| received on the last day of a cycle | the window begins with the next day |
| received so late that window or end lie beyond the range | taken in; the run ends before the offer does |
| overtaken by a purchase | no matter: the window lies behind the step that takes the offer in |

**Slots.** What they must hold, beside the network's zone, which stays untouched. Offsets are for the design text.

| Slot | Written at intake | Written by settlement |
|---|---|---|
| OFFER, 50 bytes | received (1), kind (1), rate (2), window length (1), further cycles (1), least amount (4) | state (1), marks of grace (1), first, last and end day (2 each), `offer_balance` (8), offer purchases of the cycle (8), `offer_interest_sum` (8), `accrued_sum` (8) |
| OFFER_STATEMENT, 42 bytes | nothing | status (1), flags (1), `offer_balance` at the cut (8), offer purchases (8), payments split to the offer (8), `offer_interest_sum` (8), `accrued_sum` (8) |

Sums are in cent-days, as for interest. The days are counted from the first day of the run and follow from the account's cycle day when the offer is taken in. States: taken in, ended, and the two refusals.

**The split.** Let `P` be the payments credited since the cut, `m` the minimum asked for, `S` and `O` the standard and the offer part of the last statement. The first `min(P, m)` goes to `O`, then to `S`. The rest goes to `S`, then to `O`. What remains goes to the new standard debits, the late fee among them, then to the new offer purchases, and what still remains is a credit in the standard balance. In the last two cycles of a deferred-interest offer the order of the last two sentences is turned round. A credit brought forward from the last statement counts as money paid. The split is worked out afresh at every step and never added up.

*Worked.* Minimum 2,500 throughout.

| | Paid | `S` / `O` on the statement | To standard / offer | In the last two cycles of deferred interest |
|---|---|---|---|---|
| 1 | 2,500 | 20,000 / 50,000 | 0 / 2,500 | the same |
| 2 | 2,501 | 20,000 / 50,000 | 1 / 2,500 | 0 / 2,501 |
| 3 | 22,500 | 20,000 / 50,000 | 20,000 / 2,500 | 0 / 22,500 |
| 4 | 22,501 | 20,000 / 50,000 | 20,000 / 2,501 | 0 / 22,501 |
| 5 | 2,500 | 20,000 / 1,500 | 1,000 / 1,500 | the same |
| 6 | 1,000, less than the minimum | 20,000 / 50,000 | 0 / 1,000 | the same |
| 7 | 75,000, with new purchases of 10,000 standard and 4,000 offer | 20,000 / 50,000 | 25,000 / 50,000 | 21,000 / 54,000 |
| 8 | 90,000, with the same purchases | 20,000 / 50,000 | 36,000 / 54,000, of it 6,000 credit | the same |

The regulation's example 53-5.v, a deferred-interest purchase of $1,200 with $200 of other purchases and $400 of excess a month, comes out as printed there: from February to April $200 to each balance, in May $400 to the offer, in June $200 to each.

*Why the turn matters.* A deferred-interest purchase of 60,000 on 10 February, other purchases of 30,000 on 12 June and 12 July, minimums paid until June, then 25,000 on 20 July and on 20 August. With the turn the offer is paid off on 20 August and the account has been charged 2,268 of interest by 1 September. Without it 45,000 of the offer remain, 7,204 of accrued interest fall due, and the interest is 8,354.

**Settlement.** For each account: window close, approvals, payments, refunds, as before; then a newly received offer is taken in; then the split. For each closed day the day's balance is taken for each balance, by the rules of interest, and for deferred interest the offer balance is added to `accrued_sum`. The due day tests the minimum once, on the sum of payments, and the full balance twice, once for each part of the statement. The close charges interest once for each balance, each truncated by itself, and in the offer's last cycle ends the offer (H).

**A cycle in full.** Standard rate 24%, promotional offer at 6%, the account closing on the 1st. Offer purchases of 60,000 on 10 February and 20,000 on the 20th; the statement of 1 March shows 0 standard and 80,000 offer. A standard purchase of 30,000 on 12 March, a payment of 10,000 on the 20th: all of it goes to the offer. The offer part is not covered on the due day, 24 March, so 70,000 is owed for the 23 days from 2 March and again for the 8 days to 1 April: 2,170,000 cent-days, 356 of interest. The standard part of that statement was 0 and is covered, so the 30,000 stay free. Statement of 1 April: 30,000 / 70,356. A payment of 40,000 on 20 April gives 2,500 to the offer, 30,000 to the standard part and 7,500 to the offer: 0 / 60,356, and the standard purchase has cost nothing. Under F1 it would have been charged from 12 March.

**What a statement shows**, from the pair of slots: for each balance its rate, the balance on which interest was reckoned, its interest and the year's total; the purchases and the payments of each; the amount that keeps the standard balance free of interest, with its date; the last day of the offer and the rate that follows. For deferred interest also the accrued interest, under that name and apart from interest charged, and the last day on the front of every statement (1026.7(b)(14)). The transactions themselves are in the approvals.

**Restart.** What a restart in mid-cycle must bring back is in the two slots. Of the OFFER slot, `offer_balance` could be worked out again from the table. `offer_interest_sum`, `accrued_sum` and the marks of grace could not, because no slot keeps the days of the payments. `accrued_sum` lives longer than anything else in the table that runs and is on no bill: eight months in which a restart can lose it without any balance being wrong.

**Generator.** Draws under concern numbers of their own, so that no existing purchase moves. One account in four gets an offer in its first four cycles, one offer in three with deferred interest; windows of one to three cycles, six to eight further cycles; least amounts of 1 and 10,000; promotional rates from 0 to 10% below the standard rate. Payers get four more behaviours: the amount that keeps the standard balance free, the same less one cent, the offer in equal parts to its end, and the same with one cent left. All of these numbers are the card year's own. The generator asks the reference model for the parts of a statement as well as for its total. An offer needs seven cycles after the one in which it arrives, so a small set for this version covers nine months with few accounts.

**Invariants.** The existing balance invariants keep their form, with the interest of a statement now the sum of its parts. They cannot see a wrong split, because they read sums only. What sees it:

| | Invariant | Needs |
|---|---|---|
| I1 | *The split is in order.* (a) The offer has got at least the least of `P`, `m` and `O`, and the standard balance the rest of `min(P, m)`. (b) Whichever part comes second got more than its share of the minimum only if the first is covered. (c) A new debit is covered only if both parts are covered. (d) New debits are covered in the same order. (e) The offer balance is never negative, and there is no credit while it is above 0. For the current cycle and for each cut statement | one table |
| I2 | *Membership.* The offer purchases of the statements and of the current cycle add up to what is posted of the approvals that the offer's days and least amount cover | one table |
| I3 | *The offer's own sum.* From one statement to the next: balance, purchases and interest, less payments split to the offer and refunds of its purchases. In the last cycle the remainder is 0 after the end | one table |
| I4 | *Grace of each balance* follows from its part of the statement and the split, as the mark for a missed minimum follows from the minimum | one table |
| I5 | *The sums of daily balances*, both of them and `accrued_sum`, recounted day by day from the ingress | table and ingress |
| I6 | Accrued interest is charged exactly once, on the statement of the last cycle, and only if something was left | one table |
| I7 | State, days and the zero bytes of slots without an offer agree with the terms | one table |

**I1 is the one that sees money moved between two balances that sum to the same.** It does not work out the split by the same steps; it states what must be true of it. For small amounts it was tried out that these conditions leave exactly one split. I2 sees a purchase on the wrong balance, I5 a wrong day.

**What the oracle must do for itself:** the split, from its own copy of the statement; membership, from the request and not from a mark; both sums from its own days. An oracle that read the offer balance out of the engine's table would agree with every error.

**What is given up**

- An order among three or more rates (C3), and therefore two offers at a time or one after the other.
- A penalty rate, its notice, cure and review; a rate that changes for new purchases; protected balances; variable rates.
- The loss of an offer when a payment is more than 60 days late, which 1026.55(b)(4) would allow. An offer here always runs to its end, in the cardholder's favour.
- A request by the cardholder to put a payment on the deferred-interest balance; the issuer need not accept one (comment 53(b)-3).
- The notices and advertisements themselves; the record stands for them.
- An offer limited to a kind of merchant. Six bytes of the OFFER slot remain free, and a merchant category needs two.

All of these could be added in later versions. Cash advances, balance transfers and purchases paid in fixed installments stay out for good.

### What the neighbours need

- **From interest.** Its rules are applied to each balance with that balance's own operands: posted balance, purchases of the cycle, part of the statement, grace. A statement's interest is read as a sum of parts wherever it is used, also in the minimum and in the year's total. Its sum on LEDGER then means the standard balance only.
- **From the late fee and the past-due mark.** Nothing. Both rest on the sum of payments.
- **From payments out of turn.** Nothing. A payment counts in the cycle in which it is credited, and there by its amount.
- **From clearing in parts.** All parts of an approval belong where the approval belongs, also those posted after the window. The approval must keep the second and the amount of its request, and for a posting without a confirmed approval one second and one amount of clearing that do not change with later parts.
- **From refunds.** What is left of a statement, and the division into a new and an old part, is wanted for each balance by itself. The balance follows from the purchase named. Past cent-days are not recounted, and that holds for `accrued_sum` too: a refund on a deferred-interest purchase lowers what must be paid, not what has accrued on it so far.
- **From disputes.** The disputed amount for each balance, so that the split can go around it, and grace judged without it. When an item of a deferred-interest offer is found wrong, the accrued interest on it has to go as well (1026.13(e)(1)); that needs a recount by that area.
- **From a payout of a credit balance.** Nothing. A credit exists only when the offer balance is 0.
- **From stand-in, the request limit, tokens and the front of the path.** Nothing. An offer changes neither the credit limit nor an authorization.

## 5. The Attack That Lands with It

| Edge | Cases |
|---|---|
| The minimum | a payment one cent below it, equal to it, one above; the offer part smaller than the minimum, equal to it, 0 |
| The highest balance | the excess one cent below the standard part, equal, one above |
| Order | two payments in one window, in two, out of turn, repeated; a purchase before and after a payment that exceeds the statement |
| The cut | a payment in the last window of a cycle and the first of the next; the same around the start of the last two cycles of deferred interest |
| The end | the last cent of a deferred-interest balance in the last window that counts and the first that does not; one cent left; nothing left; a purchase of the offer that posts after its end, which is standard |
| The window | requests in the last second before, the first and last second of it, and the first after; a purchase in parts on both sides of a cut; one cent below the least amount |
| The offer | repeated in the same and in a later window, with other terms, for an account not open, at the standard rate, on the last day of a cycle |
| Credit | paid beyond everything, then a purchase of each kind; offer interest charged on an account in credit, which has to be set against the credit |
| Refund | of an offer purchase, larger than what is left of the offer; on the last day |
| Restart | killed between a payment and the step that splits it; behind the step; behind a due test where one balance keeps grace and the other loses it; in the step that ends an offer; with an offer received and not taken in |

**How it could pass while the feature is wrong**

1. **The sums agree.** Every older invariant is blind to a wrong split. *Prevention:* I1 and I2, each with a planted defect that no older invariant finds.
2. **The orders never differ.** Most payers pay the minimum, or everything, and then nearly any rule gives the same split. *Prevention:* floors that require cut statements on which E1 differs from E2, D1 from D2 and F1 from F2, and last cycles in which the turn decides whether accrued interest is charged.
3. **Rates that make no difference.** At a standard rate of 0, or with a balance that is always free, a wrong split costs nothing. *Prevention:* the floors ask for a difference in interest of at least one cent, and not only for a difference in the split.
4. **The recount repeats the error.** I5 needs the split of each day. *Prevention:* the recount works out each day's split from the ingress alone, and the comparison with the oracle stands beside it.
5. **No offer ever ends.** In a short run no offer does. *Prevention:* a floor for ended offers of both kinds, with and without a remainder.

Planted defects to be caught: the whole payment to the higher rate; the whole payment to the lower; a minimum granted afresh to each payment of a cycle; the new minimum used for the old statement; the turn one cycle early, one late, and missing; the split added up instead of worked out, so that a repeated step counts it twice; a purchase judged by its posting day; a part posted after the window put on the standard balance; the offer's grace mark used for both balances; `accrued_sum` set to 0 at a cut, or lost at a restart; accrued interest charged on what is left only, or although nothing is left, or twice; an offer balance that is not joined at the end; a late fee on the offer balance; a refund of an offer purchase taken off the standard balance.

## 6. What Only Julian Can Decide

For a reader who does not know the project: the card year is a simulation of US credit card accounts with invented data and one invented set of rules, in which purchases, payments, monthly statements, a late fee and interest by daily balance exist. It has no cash advances and no balance transfers. Results are compared byte for byte between two independent programs while one of them is killed at random, so every case needs exactly one answer. Rules are added in numbered versions and an old version never changes. "Reversing later" therefore always means a new version, and what is named below is its extra cost.

1. **Does an account get its second balance from a promotional rate on the purchases of a period, for example 0% on what is bought in March, until a fixed day at least six months later?** Recommended: yes.
   *Rests on:* 12 CFR 1026.55(b)(1) and its comments, which allow and limit such offers. A rate change for new purchases would be the other plain way and is forbidden in an account's first year (1026.55(b)(3)(iii)). *Reversing later:* expensive. Everything else here stands on it.
2. **Is there also a deferred-interest offer, "no interest if paid in full by the last day"?** Recommended: yes.
   *Rests on:* 1026.53(b)(1)(i), a rule for the last two cycles that nothing else exercises, and the CFPB's report of 2017, by which such offers are common on store cards. *Reversing later:* moderate. One kind of offer and one sum fall out of use.
3. **Is a penalty rate for a payment more than 60 days late left out of this version?** Recommended: yes.
   *Rests on:* the work it needs, with a 45-day notice, a cure and a review, and the fact that it raises the whole account and so rarely makes two balances. *Reversing later:* it is an addition of its own. What this version builds would serve it.
4. **May an account have only one offer in a run, so that there are never more than two rates at a time?** Recommended: yes.
   *Rests on:* room and simplicity. Real accounts can hold several, and 1026.53(a) then orders three or more. *Reversing later:* moderate. More slots of the same kind and an order by rate.
5. **Does an offer cover only purchases of at least a stated amount?** Recommended: yes, with 1 cent meaning every purchase.
   *Rests on:* comment 55(b)-5, which names purchases above an amount as a category with a rate of its own. *Reversing later:* cheap.
6. **Does the day on which the cardholder made the purchase decide whether it belongs to the offer, and not the day it was posted?** Recommended: yes.
   *Rests on:* comment 55(b)-4, "the date of the transaction". The same comment dates a purchase with an estimated hold by the day the actual amount arrives; the house does not follow it there. *Reversing later:* cheap in layout, costly in results.
7. **Are payments divided by the balances and rates on the last statement, and not by those of the day the payment arrives?** Recommended: yes.
   *Rests on:* comment 53-2, which allows both. This one makes the order of events unimportant and the result checkable. The other is often better for the cardholder. *Reversing later:* expensive. Every split and every check of it changes.
8. **If someone pays more than the whole statement, is the surplus kept in hand until the next cut and set against new purchases, the dearer ones first, even if that moves a few dollars from one new purchase to another afterwards?** Recommended: yes.
   *Rests on:* comment 53-2.ii for the use on new purchases. That it may move afterwards is a house rule in the cardholder's favour, which no source describes. *Reversing later:* moderate. One more amount to store.
9. **Does the minimum payment go to the balance with the lowest rate first?** Recommended: yes, with the least certainty of all answers here.
   *Rests on:* comment 53-1, which leaves it open. No source was found for what issuers do. In the worked cases it costs up to 2,868 cents in half a year more than the other order, for a cardholder who pays exactly the part owed at the standard rate and thinks that is enough. *Reversing later:* cheap in layout, costly in results.
10. **Can purchases keep their interest-free period while the offer balance is carried, if their own part of the statement is paid?** Recommended: yes.
    *Rests on:* comment 54(a)(1)-1, which leaves such conditions to the issuer, and the report of 2017, by which some issuers do so. The CFPB's bulletin of 2014 describes the opposite as the practice: the whole balance must be paid. *Reversing later:* cheap in layout, costly in results.
11. **Does the interest on the offer balance stay at the offer's rate, instead of joining the dearer balance?** Recommended: yes.
    *Rests on:* a house rule; no source was found. The difference is about one dollar in half a year. *Reversing later:* cheap.
12. **Does a refund, or a credit for a disputed purchase, lower the balance to which the purchase belonged?** Recommended: yes.
    *Rests on:* a house rule. 1026.53 orders payments by the consumer and is silent on refunds. Otherwise the return of a deferred-interest purchase would leave it among what must be paid by the last day. *Reversing later:* cheap in layout, costly in results.
13. **Does a refund that names no purchase go to the balance with the higher rate first?** Recommended: yes.
    *Rests on:* a house rule in the cardholder's favour, except where a deferred-interest purchase was returned without its link. *Reversing later:* cheap.
14. **If one cent of a deferred-interest balance is left on the last day, is the interest of the whole time charged, also on what was repaid long before?** Recommended: yes.
    *Rests on:* the definition in 1026.16(h)(2), interest waived if the balance is paid in full, and the CFPB's description of these offers. In the worked case one cent costs $91.13. *Reversing later:* moderate.
15. **Does that interest enter the next minimum payment in full?** Recommended: yes.
    *Rests on:* the formula that already puts a month's interest into the minimum. No source was read on this case. It can ask for $165 where the month before asked for $25, and who misses it is past due. *Reversing later:* cheap. One term of a formula.
16. **Does every offer run to its last day, even if the cardholder falls more than 60 days behind?** Recommended: yes.
    *Rests on:* 1026.55(b)(4), which allows an issuer to end it and does not oblige one. *Reversing later:* belongs with question 3.
