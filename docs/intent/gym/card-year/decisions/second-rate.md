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
| Surplus | What the payments of a cycle exceed the whole last statement by |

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
| CFPB Bulletin 2014-02, 3 September 2014 | opened and read, all five pages | Under the practice it describes, someone who takes a promotional rate loses the grace period on new purchases unless the entire statement balance, the promotional part included, is paid by the due date |
| CFPB, *The Consumer Credit Card Market*, December 2017, sections on deferred interest, payment allocation and grace periods | read in part | By then some issuers let a cardholder keep the grace period while a transferred balance is carried, if new purchases are paid in full. Deferred-interest offers are common on store cards, and the charge at the end is made at the account's retail rate. They generally do not cost an account its grace period on other purchases |
| Five cardholder agreements in the CFPB's public collection | the passages on the use of payments, the minimum, promotional plans and grace, as text | Below |

The regulation is the eCFR issue of 2026-12-22 (`../card-year-design.md` §8). The agreements are contracts of single issuers, old, and evidence of practice and not of law:

| Agreement | How it applies the minimum payment | What else it says |
|---|---|---|
| Capital One, consumer cards, third quarter of 2017 | generally to the lowest rate first, credits included | grace on new purchases asks for the whole balance, unless an offer says otherwise |
| Citi, Card Agreement Guide (undated text; file made in October 2016 and changed in December 2017) | may go first to interest charges, then to the lowest rate, then to higher ones | the minimum contains 1% of the balance and the billed interest in full. No grace on purchases while the new balance is not paid in full |
| SunTrust Cash Rewards, revision of March 2016 | in the order the bank selects; it may start with the lowest rate | names the exception for deferred interest |
| Comenity, Ann Taylor and LOFT, rates of August 2017 | as the bank sees fit; it warns that balances at lower rates may be paid first and that this may cost more interest | grace is given for the regular plan by itself. What is left of a deferred-interest purchase at the end joins the regular balance with its accrued interest. For another plan, one that waives interest, interest runs from the first day after the period |
| WebBank, Petal, February 2019 | any method it chooses; usually interest charges first, then balances | |

No card-network rule was looked for, because allocation is a matter between issuer and cardholder.

**What of 1026.55 is exercised.** Its general ban on a rising rate, and the one exception for a temporary rate, (b)(1). Nothing else: no advance notice, no variable rate, no penalty rate, and no protected balance, which cannot arise in an account's first year (comment 55(c)(1)-2).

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

What is free once stand-in, clearing in parts, interest, refunds and the other areas planned before this one are in:

| Place | Free | Enough? |
|---|---|---|
| AUTH | nothing that is not held | no: an offer is not the business of the authorization path either |
| LEDGER | `28..32` and `60..64` | no: the second balance, its purchases and its sum of daily balances are three numbers of eight bytes |
| STATEMENT | no byte; bits 3 to 7 of `flags`, held | no |
| APPROVAL | single bytes between `42` and `48`; bits 4 to 7 of `flags` | one bit is needed (choice B). Bit 4 is set aside for it |
| Record kinds | 16 is set aside for this area | one is needed |
| Response codes | one | none is needed |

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

A fifth way is lawful at once as well: a *lower* rate for new purchases without an end (comment 55(b)-3). It gives two balances, but nothing ever expires, no order turns round, and the dearer balance only shrinks. It adds nothing to A1.

A1 and A2 are one mechanism with two endings. A2 costs eight bytes more, and it makes a wrong split dear: the money that went to the wrong balance decides whether months of interest are charged. A lower rate is always allowed (comment 55(b)-3), so neither needs a notice.

*Worked.* A purchase of 120,000 on 10 February by an account that closes on the 1st of each month, at a standard rate of 24%. The offer ends on 1 September. Interest charged up to the close of 1 October, with the rules recommended below:

| Payments, each on the 20th | No offer | Promotional, 6% | Promotional, 0% | Deferred interest |
|---|---|---|---|---|
| six of 20,000, March to August | 7,890 | 1,878 | 0 | 0 |
| the same, the last one cent short | 7,890 | 1,878 | 0 | **9,306** |
| five of 20,000, and the sixth on 5 September | 8,155 | 1,962 | 49 | **9,516** |
| the minimum each month | 16,283 | 5,532 | 2,021 | **17,339** |
| the whole first statement in March | 0 | 0 | 0 | 0 |

No payment reaches the account by 24 August in the third row, so a late fee is charged there as well, which the table leaves out. What is left on 1 September joins the standard balance and takes its grace (choice H). Where something is left, deferred interest is dearer than no offer at all, because its interest runs from the day of purchase, without a grace period (comment 54(a)(1)-2.i). That is how such offers work, and it is why the regulation turns the order of payments round at their end.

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

The first row costs an account that pays its minimum 4,577 by 1 September at 24%, and nothing at 0%. A cardholder who bought on the last day of an offer would complain, and rightly.

**When it is decided, and where that is kept.** For a purchase with a confirmed approval, the approval holds the second and the amount of its request, and they never change. For one that posts without a confirmed approval only the clearing speaks, and with clearing in parts its second and its sum change with every part. An example with a least amount of 10,000: a part of 6,000 posts on 20 February, and a second part of 6,000 on 3 March.

| Judged | 20 February | 3 March |
|---|---|---|
| afresh at each part | standard, for 6,000 is too little | by the sum it belongs to the offer, by the day it does not, and the first part already stands on a statement as standard |
| once, at the first part | standard | standard |

With a first part of 12,000 on 28 February and a second of 3,000 on 3 March, both parts belong to the offer. So membership is **settled once, in the step that first posts something of the approval**, and kept in one bit, `IN_OFFER`, bit 4 of `APPROVAL.flags`. Settlement sets it, as it sets the other bits of that byte; no intake operator touches it. With a confirmed approval it reads the second and the amount of the request, otherwise those of the clearing as they stand in that step. The bit never changes afterwards. The alternative without a bit, that every purchase without a confirmed approval is standard, would take the offer from a cardholder because a message to the issuer was lost.

**Two departures at the edges of the window.** Where a merchant held an estimate, comment 55(b)-4 dates the transaction by the day on which the actual amount arrives. The house rule keeps the day of the request. It is kinder at the window's end. At its beginning it is harder: a purchase estimated on the evening before, whose amount arrives inside the window, is an offer purchase by the comment and a standard one here.

**Recommended: B1, with a least amount, by the day of the request, settled at the first posting.**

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
| offer purchase 8,000; payment 75,000; standard purchase 10,000 | 10,000 / 3,000 | 10,000 / 3,000 |

D2 is often the better one for the cardholder. But under D2 the result depends on whether a purchase posted before or after the payment (rows 2 and 3). To judge it, a checker needs the day of every payment and of every posted part of a purchase, and no slot keeps the second. Under D1 the split of the statement follows from sums that the table holds anyway: the two parts of the last statement, its minimum, the payments credited since, and the refunds. A payment that arrives out of turn, or twice, or in two halves, changes nothing but the sum. For the statement, D1 therefore meets K2 and K3, and D2 neither.

**The surplus.** The regulation's example puts money beyond the statement on a new purchase that is there when the payment is credited (comment 53-2.ii). What if a dearer purchase follows? *D3:* the money stays where it was put. *D4:* the surplus is kept in hand until the cut and set against the new purchases afresh at every step, the dearer first.

*Worked.* A window cycle without an earlier statement, standard rate 24%. An offer purchase of 60,000 on 5 February, 60,000 paid on the 8th, a standard purchase of 30,000 on the 12th. Then 3,000 on the 20th of each month from March to August. Interest up to 1 October:

| | Statement of 1 March | Deferred interest | Promotional, 0% | Promotional, 6% |
|---|---|---|---|---|
| D3 | 30,000 / 0 | 2,985 | 2,985 | 2,985 |
| D4 | 0 / 30,000 | **3,373** | 248 | 899 |

Under D4 the cardholder has paid for the sofa and still finds it on the bill, and on the last day of the offer 3,063 of accrued interest fall due. In 1,500 invented streams of this pattern for each kind of offer, D4 cost holders of a deferred-interest offer more in 336 and less in 811, up to 3,963 more; holders of a promotional offer it never cost more, and less in about three of four.

What D3 gives up is therefore real: with a promotional offer it is the dearer rule, since a lower rate has been repaid and a higher one has not. It also keeps one case in which the order of events counts, and there the table alone cannot show that the surplus went to the right new purchase; that takes the ingress. It needs no byte: the offer balance and the offer purchases of the cycle say how much of these is covered. What speaks for D3 is that it is what the comment describes, that no source describes the other, and that a payment stays where the cardholder's receipt puts it.

A surplus that finds no debit is a credit. The next debits use it as they post, within one step the dearer first.

**Recommended: D1 and D3.**

### E. Which balance the minimum payment repays

The regulation leaves this open (comment 53-1). *E1:* the lowest rate first. *E2:* the highest rate first, the same order as for the excess. *E3:* the interest and the late fee on the last statement's standard balance first, then the lowest rate.

### F. Grace with two balances

The rule for one balance is that a statement paid in full by its due day bears no interest, and one that is not loses its grace. *F1:* grace asks for the whole statement balance, the offer included. *F2:* each balance is tested by itself: the split says how much of its part of the statement has been paid, and a balance whose part is covered stays free.

F1 is the practice described by the bulletin of 2014. F2 lies near what the report of 2017 says some issuers had changed to. The regulation allows both. Under F1 a cardholder who uses an offer as intended, leaving it unpaid while it runs, pays interest on every daily purchase from its first day.

*Worked, E and F together.* An offer purchase of 100,000 on 10 February at 0%, and a standard purchase of 20,000 on the 12th of each month from February to July at 24%. Payments on the 20th from March to August. Interest charged up to the close of 1 September:

| Pays each month | F1, E1 | F1, E2 | F2, E1 | F2, E2 | F2, E3 |
|---|---|---|---|---|---|
| the whole balance | 0 | 0 | 0 | 0 | 0 |
| the standard part, at least the minimum | 2,868 | 2,561 | **2,868** | **0** | 2,823 |
| the standard part and the minimum | 2,561 | 2,561 | 0 | 0 | 0 |
| the same, one cent less | 2,562 | 2,561 | **2,562** | **0** | 1,558 |
| half of the balance | 2,574 | 2,561 | 25 | 0 | 25 |
| the minimum | 10,208 | 9,179 | 10,208 | 9,179 | 9,921 |

Every row pays at least the minimum, so no column has a past-due mark or a late fee. The due test asks how much was paid and not where it went.

**For E, recommended: E1.** It has to be said plainly what this is: among the orders by rate, **E1 is the least favourable to the cardholder that 1026.53 allows**, because it leaves the dearest debt standing longest. In the table it costs 1,029 more than E2 for an account that pays its minimum, and 2,868 for one that pays exactly its standard part and believes that to be enough. It is recommended because it is what issuers write: Capital One's agreement says it outright, SunTrust's and Citi's reserve it, Citi's with interest first, and Comenity's and Petal's leave themselves free. These are agreements of 2016 to 2019, and a present one was not read. For a deferred-interest offer the two orders hardly differ, since E1 also pays the offer down: with an offer purchase of 60,000, standard purchases of 20,000 a month until July and minimums paid, 20,798 against 20,757 of interest up to 1 October. Changing the choice touches one line of the rules and no byte.

**For F, recommended: F2.** The CFPB's report supports it for deferred interest, and Comenity's agreement works that way. The interest then depends on the split, so a wrong split is found in the money as well.

**What has to be paid to keep purchases free of interest.** With `S` and `O` for the standard and the offer part of a statement and `m` for its minimum, it is

- `S + min(m, O)` as a rule: the offer absorbs the minimum first;
- **`S + O`, the whole statement**, for a payment in the last two cycles of a deferred-interest offer. There the excess goes to the offer first, and the standard part is reached only when the offer is paid.

*Worked.* A deferred-interest purchase of 100,000 on 10 February, standard purchases of 20,000 on the 12th of each month, an offer that ends on 1 September. In the rows of 1 August the account is another one: the offer purchase is 40,000 and the first standard purchase falls in July.

| Statement, `S` / `O` | Amount that keeps purchases free | Paid | Interest on purchases at the next cut |
|---|---|---|---|
| 1 June, 20,000 / 92,500 | 22,500 | 22,500 on 20 June | 0 |
| 1 July, 20,000 / 90,000: the last two cycles have begun | **110,000** | 22,500 on 20 July, all of it to the offer | 683: 20,000 for 31 days, and the new 20,000 for 21 |
| | | 100,000 | 480: 10,000 for 31 days, and the new 20,000 for 21 |
| | | 110,000 | 0 |
| 1 August, 20,000 / 27,500: the last cycle | 47,500 | 27,500 on 20 August | 683, and no accrued interest |
| | | 22,500 | 683, and 4,338 of accrued interest, as 5,000 of the offer are left |
| | | 47,500 | 0 |
| 1 September: the offer has ended, all is standard | the whole statement | | |

The turn itself is the regulation's (1026.53(b)(1)(i)), and comment 54(a)(1)-3 has it followed also where it costs the grace period. It does not oblige an issuer to let the grace go. *F3:* in these two cycles the standard part could be tested as if the ordinary order held. That spares the 683 and needs a second split that is kept nowhere, for a test that no payment has passed. **Recommended: grace follows the split, and the statement names the whole amount in these two cycles.** Regulation Z does not ask a statement to mention this effect (comment 7(b)(8)-3); a statement that names an amount has to name the right one.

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

G4 favours the cardholder with a promotional offer and hurts with deferred interest: whoever returns the sofa still finds it in the balance that has to be paid by the last day. Capital One's agreement treats credits like payments up to the minimum, so G4 is not idle. **Recommended: G3.**

**More than its balance has left.** The part of a refund that gives back purchases of earlier cycles comes off its balance's part of the statement, then off the other part, and what exceeds both is surplus. The part that gives back purchases of the running cycle comes off the new purchases of its balance; where a surplus has already covered them, it is surplus again. Like any surplus it is placed once and stays.

| Statement, standard / offer | Events | Result |
|---|---|---|
| 0 / 50,000 | refund of 10,000 for a standard purchase repaid long ago; then a standard purchase of 10,000 | 10,000 / 40,000. Worked out afresh it would be 0 / 50,000 |
| 20,000 / 50,000 | 22,500 paid; then a refund of 10,000 for a standard purchase of the statement | 0 / 37,500 |
| the same | the refund first, then the payment | 0 / 37,500 |
| nothing owed | offer purchase 20,000; 20,000 paid; standard purchase 5,000; the offer purchase returned | -15,000 / 0: the 20,000 cover the standard purchase, and 15,000 are a credit |

A refund that names no purchase comes off the standard part first and then off the offer.

**Interest accrued on goods that went back.** A deferred-interest purchase accrues interest from its first day. When the goods are returned, the refund takes the purchase off the balance. What has accrued on it so far is a separate sum, and it is charged if anything else of the offer is left on the last day. *G5:* it stays. *G6:* it goes back too: the sum is lowered by the refunded amount times the days from the posting of the purchase to the credit of the refund, and never below 0.

*Worked.* Two offer purchases on 10 February, a sofa for 60,000 and a table for 40,000. The offer ends on 1 September. Accrued interest charged on that day:

| | G5 | G6 | An account that never bought the sofa |
|---|---|---|---|
| sofa returned on 10 July, 2,500 paid each month | 10,466 | 4,509 | 4,509 |
| the same, but all but one cent of the table paid | 9,196 | 3,239 | 3,239 |
| sofa returned on 20 February, 2,500 paid each month | 4,903 | 4,509 | 4,509 |
| half of the sofa's price refunded on 10 July | 11,531 | 8,552 | |
| everything else paid by 1 September | 0 | 0 | 0 |

The difference in the first two rows is 60,000 for 151 days, 5,957, for a sofa the cardholder does not have. Regulation Z does not settle it: neither the comments on deferred interest (7(b)-1, 9(c)(2)(v)-9, 53(b)-1, 55(b)(1)-3) nor any other place in the interpretations that names deferred interest speaks of a return, and 1026.12(e)(2) asks for a credit of "the amount of the refund" and no more. The Comenity agreement, the only one read that describes such plans, is silent as well. **Recommended: G6.** A deferred-interest charge is the price of not paying for goods, and these were given back. The rule needs no byte, for the approval holds the second of its clearing and the refund its day. Its limits: only a refund that names its purchase counts, and at most the amount that was posted; days are counted from the clearing taken last, never from before the window; and where payments had already gone to the returned goods, the floor of 0 gives back more than accrued on them alone.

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

The definition in 1026.16(h)(2), the CFPB's report and Comenity's agreement describe H1: the interest is waived only if the balance is paid in full. **Recommended: H1.**

**The minimum after the cliff.** By the formula for interest, the minimum contains the interest of its statement in full. In the four rows the next minimum is then 0, 9,114, 12,101 and 16,494; the third contains a late fee of 2,500. If the accrued interest were left out of the formula it would be 0, 2,500, 2,817 and 2,500. In the second and fourth row, an account that goes on paying 2,500 is marked past due and charged a late fee under the first reading only. The first keeps one formula and lets no interest be carried along unpaid. The regulation sets no limit here, and practice is divided: Citi's minimum contains billed interest in full, while Comenity adds the accrued interest to the regular balance and asks for 5% of that. **Recommended: one formula, the accrued interest included**, and the statements of the last two cycles say beforehand that any remainder brings the accrued interest into the next minimum.

**The grace of what joins.** The offer balance has been carried for months; the standard balance it joins may be free. *H3:* the whole takes the mark of the standard balance. *H4:* what joins has no grace, and since both are one balance from then on, all of it is charged from the first day.

| Interest of the cycle after the end, accrued interest apart | H3 | H4 |
|---|---|---|
| 22,500 joined and owed, 20,000 paid on 5 September | 49 | 88 |
| 105,000 joined, the rest of the promotional offer paid in full on 24 September | 0 | 1,518 |
| 105,000 joined, 2,500 paid on 20 September | 2,021 | 2,051 |
| nothing joined | 0 | 0 |

Comenity's agreement charges what is left of a plan that waives interest from the first day after its period, which is nearer to H4. **Recommended: H3.** It is the kinder one, it needs no mark of its own, and under H4 an unpaid sofa would cost the grace of the month's groceries. If the standard balance has lost its grace, what joins has none either.

**A credit at the close.** Offer interest can be charged when the standard balance is in credit. With 50,000 at 6%, 2,500 paid on 20 March and 60,000 on the 28th, the standard balance stands at -12,500 on 1 April and the offer is charged 203. Interest posted at a close is set against a credit in the same step, that of the standard balance first and then that of the offer: the statement shows -12,297 / 0. So there is never a credit beside an offer balance above 0.

## 4. Recommended First Slice

One rules version, made of A1, A2, B1, C1, D1, D3, E1, F2, G1, G3, G6, H1 and H3. It lands after the version that gives each payment a place of its own; its number is that of its place in the order.

**It needs** record kind 16, `RATE_OFFER`; two slot kinds, OFFER with one slot per account and OFFER_STATEMENT with one per account and cycle; bit 4 of `APPROVAL.flags`; and one run parameter. It needs no response code, no approval state, no byte on an existing slot, and nothing on AUTH, LEDGER or STATEMENT. Both operators' masks stay as they are, and G1 holds: the offer record is written at intake by the issuer's operator in its own zone, and everything else is settlement. One field of eight bytes in each new slot has to lie in `40..48`, which belongs to the operator of the request limit; that operator writes AUTH slots only.

**No change into it during a run.** The new slots change `slot_count`. A run follows this version from its first record or not at all.

**Parameter.** Offers per account in the run, 0 or 1. With 0 there are no new slots, and every offer is a dead letter.

**Record.** `RATE_OFFER`, kind 16, from the issuer, addressed to the account's OFFER slot. The amount is the least amount of a purchase, `1 ..= MAX_AMOUNT`. The payload names the account slot, the kind (1 promotional, 2 deferred interest), the rate, the length of the window in cycles (1 to 12) and the number of cycles from the window's end to the last day (6 to 36). A deferred-interest offer has rate 0. The record stands for the disclosure of length and later rate that 1026.55(b)(1)(i) wants beforehand.

| The record is | Outcome |
|---|---|
| out of range, or its slot is not that of its account | dead letter, nothing written |
| the account's first | written; the next step takes it in |
| a repetition, or a second offer with other terms | dropped; the first one counts |
| for an account that is not open when the step takes it in | refused for good, `REFUSED_NOT_OPEN` |
| at a rate not below the account's standard rate | refused for good, `REFUSED_RATE` |
| received on the last day of a cycle | in an ordinary stream the window begins with the next day |
| taken in late, after a missing TICK | the window begins with the first cycle whose first day lies after the day in which the step's window ends |
| received so late that window or end lie beyond the range | taken in; the run ends before the offer does |
| overtaken by a purchase | no matter: no day of the window is over when the offer is taken in, so no purchase of the window has been posted |

*The late case worked.* The account closes on the 1st. An offer arrives on 1 March at 22:00, and the next TICK stands at 3 March, 01:00. That step also posts a purchase of 2 March, as standard, for no offer is known yet. Its window ends on 3 March, so the offer's window begins on 2 April and not on 2 March, and the purchase is outside it by its day as well.

**Slots.** What they must hold, beside the network's zone, which stays untouched. Offsets are for the design text.

| Slot | Written at intake | Written by settlement |
|---|---|---|
| OFFER, 50 bytes | received (1), kind (1), rate (2), window length (1), further cycles (1), least amount (4) | state (1), marks of grace (1), first, last and end day (2 each), `offer_balance` (8), offer purchases of the cycle (8), `offer_interest_sum` (8), `accrued_sum` (8) |
| OFFER_STATEMENT, 42 bytes | nothing | status (1), flags (1), `offer_balance` at the cut (8), offer purchases (8), payments split to the offer (8), `offer_interest_sum` (8), `accrued_sum` (8) |

Sums are in cent-days, as for interest. The days are counted from the first day of the run and follow from the account's cycle day when the offer is taken in. States: taken in, ended, and the two refusals.

**The split.** Let `S` and `O` be the standard and the offer part of the last statement, each less the refunds of earlier purchases (choice G), `m` the minimum asked for, but no more than `S + O`, and `P` the payments credited since the cut.

- *The statement.* The first `min(P, m)` goes to `O`, then to `S`. The rest goes to `S`, then to `O`. In the last two cycles of a deferred-interest offer the order of the rest is turned round. This part is worked out afresh from the sums at every step and never added up.
- *The surplus,* what is left when `S` and `O` are covered, goes in the step that credits it to the new standard debits that are not yet covered, the late fee among them, then to the new offer purchases, in the last two cycles the other way round. What still remains is a credit in the standard balance, and later debits use it as they post. This part is placed once. How much of the new debits is covered need not be stored: it is what the two balances lack against the statement's rest and the purchases of the cycle.

It was tried out on 60,000 random cycles with payments, purchases of both kinds and refunds that these rules, which use nothing but fields of slots, give what a program gives that keeps a list of every debit and puts each payment on it cent by cent.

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

**Settlement.** For each account: window close, approvals, payments and refunds, as before, each with its effect on the two balances; then a newly received offer is taken in. For each closed day the day's balance is taken for each balance, by the rules of interest, and for deferred interest the offer balance is added to `accrued_sum`. The due day tests the minimum once, on the sum of payments, and the full balance twice, once for each part of the statement. The close charges interest once for each balance, each truncated by itself, sets it against a credit, and in the offer's last cycle ends the offer (H).

**Widths.** `accrued_sum` can run over 48 cycles. Purchases stay below 6.6 × 10^12, so it stays below 6.6 × 10^12 × 1,488 days, about 10^16, and fits. Its product with a rate does not fit 64 bits; the two-step division of interest serves here too.

**A cycle in full.** Standard rate 24%, promotional offer at 6%, the account closing on the 1st. Offer purchases of 60,000 on 10 February and 20,000 on the 20th; the statement of 1 March shows 0 standard and 80,000 offer. A standard purchase of 30,000 on 12 March, a payment of 10,000 on the 20th: all of it goes to the offer. The offer part is not covered on the due day, 24 March, so 70,000 is owed for the 23 days from 2 March and again for the 8 days to 1 April: 2,170,000 cent-days, 356 of interest. The standard part of that statement was 0 and is covered, so the 30,000 stay free. Statement of 1 April: 30,000 / 70,356. A payment of 40,000 on 20 April gives 2,500 to the offer, 30,000 to the standard part and 7,500 to the offer: 0 / 60,356, and the standard purchase has cost nothing. Under F1 it would have been charged from 12 March.

**What a statement shows**, from the pair of slots:

- for each balance its rate, the balance on which interest was reckoned, its interest and the year's total; the purchases and the payments of each;
- *a deferred-interest balance apart.* Until it is charged it stays out of the balance subject to interest and has a name of its own, and so has its accrued interest (comments 7(b)-1.ii, -1.iii). The last day stands on the front of every statement (1026.7(b)(14));
- *the amount and the date that keep purchases free of interest*: `S + min(m, O)`, and `S + O` on the two statements answered in the last two cycles of a deferred-interest offer, with a sentence that says why. Neither is shown when `S` is 0, when the standard rate is 0, or when the standard balance has no grace to keep; in the last case the statement says that paying in full does not avoid interest on it;
- *with only an offer balance*: for a promotional rate above 0 that still has its grace, that paying the whole balance by the due date avoids its interest; for a rate of 0, nothing; for deferred interest, the last day;
- the last day of a promotional offer and the rate that follows; on the last two statements of a deferred-interest offer, what is charged if anything is left, and that it enters the next minimum.

**Restart.** What a restart in mid-cycle must bring back is in the two slots. None of it can be worked out again from the rest of the table: not `offer_balance`, because where a surplus went depends on the order of events; not `offer_interest_sum`, `accrued_sum` or the marks of grace, because no slot keeps the day of every posted part. `accrued_sum` lives longer than anything else in the table that runs and is on no bill: eight months in which a restart can lose it without any balance being wrong.

**Generator.** Draws under concern numbers of their own, so that no existing purchase moves. One account in four gets an offer in its first four cycles, one offer in three with deferred interest; windows of one to three cycles, six to eight further cycles; least amounts of 1 and 10,000; promotional rates from 0 to 10% below the standard rate. Payers get four more behaviours: the amount that the statement names for keeping purchases free, the same less one cent, the offer in equal parts to its end, and the same with one cent left. All of these numbers are the card year's own. The generator asks the reference model for the parts of a statement as well as for its total. An offer needs seven cycles after the one in which it arrives, so a small set for this version covers nine months with few accounts.

**Invariants.** The sums of money keep their form, with the interest of a statement now the sum of its parts. They cannot see a wrong split, because they read sums only. Two invariants of interest change (below, From interest). What sees a wrong split:

| | Invariant | Needs |
|---|---|---|
| VA1 | *The split is in order.* `S` and `O` are taken less the refunds and the disputed amounts of each. (a) The offer has got at least the least of `P`, `m` and `O`, and the standard balance the rest of `min(P, m)`. (b) Whichever part comes second got more than its share of the minimum only if the first is covered. (c) A new debit is covered only if both parts are covered. (d) The offer balance is never negative, and there is no credit while it is above 0. For the current cycle and for each cut statement | one table |
| VA2 | *Membership.* The offer purchases of the statements and of the current cycle add up to what is posted of the approvals with `IN_OFFER`. With a confirmed approval the bit agrees with the offer's days and least amount; without one, the ingress says what the first part was. Two cases are left to the ingress: an approval posted to both before and after the offer's end, since no slot keeps the amount of each part, and one first posted before the offer was taken in under a request time that lies ahead | one table, and the ingress for the exceptions |
| VA3 | *The offer's own sum.* From one statement to the next: balance, purchases and interest, less payments split to the offer and refunds. In the last cycle the remainder is 0 after the end | one table |
| VA4 | *Grace of each balance* follows from its part of the statement and the split, as the mark for a missed minimum follows from the minimum | one table |
| VA5 | *The sums of daily balances*, both of them and `accrued_sum`, and where each surplus went, recounted step by step from the ingress | table and ingress |
| VA6 | Accrued interest is charged exactly once, on the statement of the last cycle, and only if something was left | one table |
| VA7 | State, days and the zero bytes of slots without an offer agree with the terms. That the window began in the right cycle is seen only with the ingress, because no slot keeps the step that took the offer in | one table, and the ingress for the start |

**VA1 is the one that sees money moved between two balances that sum to the same.** It does not work out the split by the same steps; it states what must be true of it. For small amounts it was tried out that these conditions leave exactly one split of the statement. The one thing they leave open is which of two new debits a surplus went to, and VA5 sees that. VA2 sees a purchase on the wrong balance, VA5 a wrong day.

**What the oracle must do for itself:** the split, from its own copy of the statement and its own list of debits; membership, from the messages and not from the bit; both sums from its own days. An oracle that read the offer balance out of the engine's table would agree with every error.

**What is given up**

- An order among three or more rates (C3), and therefore two offers at a time or one after the other.
- A penalty rate, its notice, cure and review; a rate that changes for new purchases; protected balances; variable rates.
- The loss of an offer when a payment is more than 60 days late, which 1026.55(b)(4) would allow. An offer here always runs to its end, in the cardholder's favour.
- A request by the cardholder to put a payment on the deferred-interest balance; the issuer need not accept one (comment 53(b)-3).
- The notices and advertisements themselves; the record stands for them.
- An offer limited to a kind of merchant. Six bytes of the OFFER slot remain free, and a merchant category needs two.

All of these could be added in later versions. Cash advances, balance transfers and purchases paid in fixed installments stay out for good.

### What the neighbours need

- **From interest.** Its rules are applied to each balance with that balance's own operands: posted balance, purchases of the cycle, part of the statement, grace, and what the step itself has just posted, which no slot keeps. A statement's interest is read as a sum of parts wherever it is used, also in the minimum and in the year's total. The sum on LEDGER and `NO_GRACE` then speak of the standard balance only.
  Two of its invariants no longer hold as they stand. *Past due implies lost grace* (VI3): with 0 / 80,000 on a statement and nothing paid, the minimum is missed and the standard part, being 0, passes. The offer's mark takes over, and for a deferred-interest offer, which has no test for grace, nothing does. *The marks follow from the whole balance* (VI2): they follow from each part and the split. The recount from the ingress (VI5) goes on for each balance.
- **From the late fee and the past-due mark.** Nothing. Both rest on the sum of payments.
- **From payments out of turn.** Nothing. A payment counts in the cycle in which it is credited, and there by its amount.
- **From payments with a place of their own, and payments that come back.** Of each payment the amount, the day and the cycle in which it was credited; of a return, which payment came back and in which step. From that this area can say what the return puts back on which balance: the difference between the split of that cycle's payments with the payment and without it, from the pair of statement slots. With 20,000 / 50,000 on the statement and payments of 22,500 and 10,000, the return of the 10,000 puts all of it on the offer, and the return of the 22,500 puts 12,500 on the standard balance and 10,000 on the offer. A share that was surplus goes back to the standard balance, and so does everything after the offer has ended.
  *What its text must not assume:* that an account has one balance, to which a returned amount is simply added; that it has one test and one mark of grace; that only the running cycle is touched; that a payment which completed an offer by its last day is beyond recall. If that payment comes back after the end, whether the accrued interest is then charged is a rule still to be made, and the amount is not lost, because the last OFFER_STATEMENT keeps `accrued_sum`.
- **From clearing in parts.** All parts of an approval belong where the approval belongs, also those posted after the window. The approval must keep the second and the amount of its request.
- **From refunds.** What is left of a statement, and the division into a new and an old part, is wanted for each balance by itself, together with the refund's day. The balance follows from `IN_OFFER` of the purchase named. Interest already charged is not given back; accrued interest is no charge yet, and choice G gives it back.
- **From disputes.** The disputed amount for each balance, so that the split can go around it, and grace judged without it. When an item of a deferred-interest offer is found wrong, the accrued interest on it has to go as well (1026.13(e)(1)); the rule of choice G for returned goods serves there too.
- **From a payout of a credit balance.** Nothing. A credit exists only when the offer balance is 0.
- **What a rate change for new purchases can build on.** An account whose rate changes during the year needs a second balance as well: the old purchases at the old rate, without a window and without an end. The two slot kinds can hold it as a third kind of offer, with the same split, the same grace for each balance and the same invariants. Three things here would have to give way. An account has room for one second balance, so an offer and an old balance exclude each other. The offer balance bears the lower rate, and the split counts on that. And accrued interest is reckoned at the end with one rate, so a change of the standard rate during a deferred-interest offer needs a rule.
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
| The offer | repeated in the same and in a later window, with other terms, for an account not open, at the standard rate, on the last day of a cycle; taken in by a step that stands days after the cut |
| Surplus and credit | an offer purchase paid beyond the statement, then a standard purchase, in one step and in two; paid beyond everything, then a purchase of each kind; offer interest charged on an account in credit, which is set against the credit |
| Refund | of an offer purchase, larger than what is left of the offer; of a standard purchase repaid long ago, before a new one; of a purchase already covered by a surplus; of one of two deferred-interest purchases, with the other left unpaid; on the last day |
| No confirmed approval | a first part below the least amount and a second that reaches it; a first part inside the window and a second after it; the request turning up between the two |
| Interest-free amount | paid exactly, one cent less, on the statements of the third last, the second last and the last cycle of a deferred-interest offer |
| Restart | killed between a payment and the step that splits it; behind the step; behind a due test where one balance keeps grace and the other loses it; in the step that ends an offer; with an offer received and not taken in |

**How it could pass while the feature is wrong**

1. **The sums agree.** Every older invariant is blind to a wrong split. *Prevention:* VA1 and VA2, each with a planted defect that no older invariant finds.
2. **The orders never differ.** Most payers pay the minimum, or everything, and then nearly any rule gives the same split. *Prevention:* floors that require cut statements on which E1 differs from E2, D1 from D2 and F1 from F2, and last cycles in which the turn decides whether accrued interest is charged.
3. **Rates that make no difference.** At a standard rate of 0, or with a balance that is always free, a wrong split costs nothing. *Prevention:* the floors ask for a difference in interest of at least one cent, and not only for a difference in the split.
4. **The recount repeats the error.** VA5 needs the split of each day. *Prevention:* the recount works out each day's split from the ingress alone, and the comparison with the oracle stands beside it.
5. **No offer ever ends.** In a short run no offer does. *Prevention:* a floor for ended offers of both kinds, with and without a remainder.

Planted defects to be caught: the whole payment to the higher rate; the whole payment to the lower; a minimum granted afresh to each payment of a cycle; the new minimum used for the old statement; the turn one cycle early, one late, and missing; the split of the statement added up instead of worked out, so that a refund after a payment goes wrong; a surplus shifted when a dearer purchase follows; the ordinary interest-free amount shown in the last two cycles; a purchase judged by its posting day; a part posted after the window put on the standard balance; the offer's grace mark used for both balances; `accrued_sum` set to 0 at a cut, or lost at a restart; accrued interest charged on what is left only, or although nothing is left, or twice; an offer balance that is not joined at the end; a late fee on the offer balance; a refund of an offer purchase taken off the standard balance; accrued interest on returned goods kept, or given back twice; `IN_OFFER` set again by a later part; a credit left standing beside offer interest.

## 6. What Only Julian Can Decide

For a reader who does not know the project: the card year is a simulation of US credit card accounts with invented data and one invented set of rules, in which purchases, payments, monthly statements, a late fee and interest by daily balance exist. It has no cash advances and no balance transfers. Results are compared byte for byte between two independent programs while one of them is killed at random, so every case needs exactly one answer. Rules are added in numbered versions and an old version never changes. "Reversing later" therefore always means a new version, and what is named below is its extra cost.

1. **Does an account get its second balance from a promotional rate on the purchases of a period, for example 0% on what is bought in March, until a fixed day at least six months later?** Recommended: yes.
   *Rests on:* 12 CFR 1026.55(b)(1) and its comments, which allow and limit such offers. A rate change for new purchases would be the other plain way and is forbidden in an account's first year (1026.55(b)(3)(iii)). *Reversing later:* expensive. Everything else here stands on it.
2. **Is there also a deferred-interest offer, "no interest if paid in full by the last day"?** Recommended: yes.
   *Rests on:* 1026.53(b)(1)(i), a rule for the last two cycles that nothing else exercises and that can cost purchases their grace (question 12), and the CFPB's report of 2017, by which such offers are common on store cards. *Reversing later:* moderate. One kind of offer and one sum fall out of use.
3. **Is a penalty rate for a payment more than 60 days late left out of this version?** Recommended: yes.
   *Rests on:* the work it needs, with a 45-day notice, a cure and a review, and the fact that it raises the whole account and so rarely makes two balances. *Reversing later:* it is an addition of its own. What this version builds would serve it.
4. **May an account have only one offer in a run, so that there are never more than two rates at a time?** Recommended: yes.
   *Rests on:* room and simplicity. Real accounts can hold several, and 1026.53(a) then orders three or more. *Reversing later:* moderate. More slots of the same kind and an order by rate.
5. **Does an offer cover only purchases of at least a stated amount?** Recommended: yes, with 1 cent meaning every purchase.
   *Rests on:* comment 55(b)-5, which names purchases above an amount as a category with a rate of its own. *Reversing later:* cheap.
6. **Does the day on which the cardholder made the purchase decide whether it belongs to the offer, and not the day it was posted?** Recommended: yes.
   *Rests on:* comment 55(b)-4, "the date of the transaction". The same comment dates a purchase with an estimated hold by the day the actual amount arrives, and the house does not follow it there. A purchase estimated on the evening before the window, whose amount arrives inside it, gets no offer here, although the comment would give it one. *Reversing later:* cheap in layout, costly in results.
7. **If a purchase was charged without an approval the issuer knows of, does its first charge decide for good whether it belongs to the offer, also when further charges follow?** Recommended: yes.
   *Rests on:* a house rule. Otherwise a purchase could change its balance after it has stood on a statement. *Reversing later:* cheap. One bit falls out of use.
8. **Are payments divided by the balances and rates on the last statement, and not by those of the day the payment arrives?** Recommended: yes.
   *Rests on:* comment 53-2, which allows both. This one makes the order of events unimportant for the statement and the result checkable. The other is often better for the cardholder. *Reversing later:* expensive. Every split and every check of it changes.
9. **If someone pays more than the whole statement and the surplus pays off a new purchase, does it stay there, even if a dearer purchase follows in the same month?** Recommended: yes.
   *Rests on:* comment 53-2.ii, which puts the surplus on a purchase that is there when the payment arrives; no source describes moving it later. With a deferred-interest offer moving it could cost the cardholder months of interest on goods already paid for. With a promotional rate staying is the dearer rule: 2,985 instead of 248 cents in the worked case. *Reversing later:* moderate. No byte, but another rule and other results.
10. **Does the minimum payment go to the balance with the lowest rate first, the order least favourable to the cardholder that 1026.53 allows?** Recommended: yes.
    *Rests on:* comment 53-1, which leaves the minimum to the issuer, and on practice. Capital One's agreement of 2017 says it does this generally; SunTrust's of 2016 and Citi's say they may, Citi's after interest charges; Comenity's of 2017 and Petal's of 2019 keep a free hand. All five were read as text, in the passages that matter, and none is recent. In the worked cases it costs up to 2,868 cents in half a year more than the other order. *Reversing later:* cheap in layout, costly in results.
11. **Can purchases keep their interest-free period while the offer balance is carried, if their own part of the statement is paid?** Recommended: yes.
    *Rests on:* comment 54(a)(1)-1, which leaves such conditions to the issuer; the CFPB's report of 2017, by which deferred-interest offers generally do not cost the grace period and some issuers spare it for transferred balances too; and Comenity's agreement. The CFPB's bulletin of 2014 and the agreements of Capital One and Citi describe the opposite: the whole balance must be paid. *Reversing later:* cheap in layout, costly in results.
12. **In the last two cycles of a deferred-interest offer the law sends a payment to the offer first. May purchases then lose their interest-free period because the money did not reach them?** Recommended: yes, and the statement names the whole balance as the amount to pay.
    *Rests on:* 1026.53(b)(1)(i) for the order, and comment 54(a)(1)-3, by which it is followed even if grace is lost. An issuer could waive the loss. In the worked case, paying the 22,500 that sufficed the month before costs 683 cents, and 110,000 would be needed. *Reversing later:* moderate. A second split for the test.
13. **Does the interest on the offer balance stay at the offer's rate, instead of joining the dearer balance?** Recommended: yes.
    *Rests on:* a house rule; no source was found. The difference is about one dollar in half a year. *Reversing later:* cheap.
14. **Does a refund, or a credit for a disputed purchase, lower the balance to which the purchase belonged, and only what exceeds it the other one?** Recommended: yes.
    *Rests on:* a house rule. 1026.53 orders payments by the consumer and is silent on refunds; Capital One's agreement treats credits like payments. Otherwise the return of a deferred-interest purchase would leave it among what must be paid by the last day. *Reversing later:* cheap in layout, costly in results.
15. **Does a refund that names no purchase go to the balance with the higher rate first?** Recommended: yes.
    *Rests on:* a house rule in the cardholder's favour, except where a deferred-interest purchase was returned without its link. *Reversing later:* cheap.
16. **If goods bought with deferred interest are returned, is the interest that has accrued on them so far given back as well?** Recommended: yes.
    *Rests on:* a house rule. Regulation Z was searched for it and says nothing, and so does the one agreement read that describes such plans. Saying no charges $59.57 in the worked case for a sofa that went back, if one cent of another purchase is left on the last day. *Reversing later:* cheap in layout, costly in results.
17. **If one cent of a deferred-interest balance is left on the last day, is the interest of the whole time charged, also on what was repaid long before?** Recommended: yes.
    *Rests on:* the definition in 1026.16(h)(2), interest waived if the balance is paid in full, the CFPB's description of these offers, and Comenity's agreement. In the worked case one cent costs $91.13. *Reversing later:* moderate.
18. **Does that interest enter the next minimum payment in full?** Recommended: yes, announced on the two statements before.
    *Rests on:* the formula that already puts a month's interest into the minimum, as Citi's does. Comenity's agreement instead asks for 5% of the balance it has joined. The minimum can be $165 where the month before it was $25, and who misses it is past due and pays a late fee. *Reversing later:* cheap. One term of a formula.
19. **When an offer ends with something left, does the remainder get the interest-free period that the other purchases have at that moment?** Recommended: yes.
    *Rests on:* a house rule in the cardholder's favour. Comenity's agreement charges the remainder of one of its plans from the first day after the end. The difference is at most the interest from the cut to the due day, in the worked case 1,518 cents on 105,000. *Reversing later:* cheap. One mark.
20. **Does every offer run to its last day, even if the cardholder falls more than 60 days behind?** Recommended: yes.
    *Rests on:* 1026.55(b)(4), which allows an issuer to end it and does not oblige one. *Reversing later:* belongs with question 3.
