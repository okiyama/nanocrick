---
node: card-year
---

# Decision: A Second Interest Rate, and Which Balance a Payment Repays

## Context

With interest an account has one balance and one rate, and a payment lowers "the balance". Regulation Z has a rule for the question which part of a debt a payment repays: what a cardholder pays above the minimum goes to the balance with the highest rate first (12 CFR 1026.53). With one rate the rule has nothing to order, so the card year can neither keep it nor break it. This document decides how an account comes to a second balance, and what a payment does to the two. The rules are in `../rules/second-rate-design.md`.

What makes the area worth having is a kind of error that no total shows. A payment on the wrong one of two balances leaves the account owing the right amount. The mistake appears weeks later as interest that is a little too high, or months later as a charge that should not have been made.

| Limit | Source |
|---|---|
| What exceeds the minimum goes to the highest rate first, then down in order | 1026.53(a) |
| In the two billing cycles before a deferred-interest period ends, it goes to that balance first | 1026.53(b)(1)(i) |
| How the minimum itself is applied is the issuer's choice, consistent with applicable law and regulatory guidance | comment 53-1 |
| The rates and balances may be those of the day the preceding cycle ends, of the day of crediting, or of a day between | comment 53-2 |
| No rate rises but under a listed exception. A temporary rate lasts at least six months, with its length and the later rate disclosed before | 1026.55(a), (b)(1) |
| No increase by notice in an account's first year | 1026.55(b)(3)(iii) |
| A grace period may carry conditions and be limited to types of transactions, and the order of payments is followed also where it costs the grace period | comments 54(a)(1)-1, -3 |
| Deferred interest is waived only if the balance is paid in full by the last day. The last day stands on the front of the statement | 1026.16(h)(2); 1026.7(b)(14) |

Practice is thinner evidence than the regulation, and older. Of five cardholder agreements in the CFPB's public collection, made between 2016 and 2019, one says that the minimum generally goes to the lowest rate first, two that it may, and two leave it to the bank. The CFPB's bulletin of 2014 describes issuers under which purchases lose their grace while a promotional balance is carried. Its market report of 2017 says that some had stopped doing so, and that deferred-interest offers generally leave the grace of other purchases alone.

## Decision Elements

**Gates**

- **G1, no change to the engine** (inherited, `intake-and-settlement.md`).
- **G2, earlier versions keep every byte** (inherited).

**Weighted criteria**

- **C1, the regulation is met, or the departure is named**: major.
- **C2, a wrong division can be seen**: major. An invariant has to find money on the wrong balance although every sum is right, from one table and at every barrier.
- **C3, a restart brings the division back**: major. The order in which payments happened to arrive must not have to be remembered.
- **C4, the thinnest complete slice**: moderate. Complete means a second balance, its interest, the division, grace, the statement and the end.
- **C5, scarce room**: moderate. STATEMENT has no free byte, and LEDGER no free field of eight.

## Options in the Domain

### 1. What gives an account a second rate?

| Option | Judgement |
|---|---|
| **A promotional rate on the purchases of a period** | Two balances from the first purchase on. Brings 1026.53(a) and the one exception of 1026.55(b)(1) into play |
| **Deferred interest: nothing if paid in full by the last day, otherwise the interest of the whole time** | The same mechanism with another ending, for one sum more. The only place where the order of payments turns round, and a cliff at one cent, so that a wrong division is dear |
| A penalty rate after 60 days | A notice of 45 days, a cure and a review every six months. It raises the whole account and so rarely makes two balances |
| A new rate for new purchases | Unlawful in an account's first year, which is all the time that the accounts of the named year have |
| Cash advances or balance transfers | The card year has neither |

### 2. Which purchases belong to the offer?

| Option | Judgement |
|---|---|
| **Those requested in the window, for at least a stated amount** | An offer speaks of purchases *made* in a period. The amount keeps both balances growing side by side; comment 55(b)-5 names it as a possible limit |
| Those posted in the window | A purchase on the last day of an offer would miss it |
| Those with a mark set by the merchant | A clearing would decide about a rate |

It is settled once, in the step that first posts something of the approval, and kept in one bit. Judged afresh at each part, a purchase could change its balance after it has stood on a statement. Without a confirmed approval the first clearing decides, so that a lost message does not cost the cardholder the offer.

### 3. How many balances, and where?

| Option | Judgement |
|---|---|
| **One offer for each account in a run: a slot for the account and one for each statement** | An order of two. The standard balance is the difference and needs no field (C5). The invariants read a pair of slots (C2) |
| Several offers, with slots for each | An order of three and more. The same slots, repeated; it can follow |
| A mark and a remainder on each approval | Eight bytes that an approval does not have, and a payment would walk through all of them |

### 4. The balances of which day?

| Option | Judgement |
|---|---|
| **Those of the last statement** | The division follows from sums that the table holds. A payment out of turn, in halves or repeated changes nothing but the sum (C2, C3) |
| Those of the day of crediting | Often better for the cardholder. The result depends on whether a purchase posted before or after the payment, and no slot keeps that |

What exceeds the whole statement goes to the new debits that are there, the dearer first, and stays (comment 53-2.ii). Moving it to a dearer purchase that follows would help with a promotional rate. With deferred interest it would put goods that were paid for back on the bill.

**What the choice can cost.** A purchase of a deferred-interest offer that posts in the offer's last two cycles is on no statement yet, and a payment reaches it only after the whole statement. That can cost the interest of the whole time, with no record late or missing. In one account at 24.00% the statement of 1 July has 35,000 of the offer and 20,000 beside it, a purchase of 15,000 made in January posts on 14 July, and 50,000 are paid on 20 July. By the last statement 15,000 of the offer are left on 1 August and 6,266 of accrued interest are charged. By the balances of the day of crediting nothing is left and 0 is charged. Comment 53-2 permits either day, and asks for the same one from cycle to cycle. No comment that was read treats such a purchase, so whether 53-2 reaches it is a question for a specialist (`../rules/second-rate-design.md` §14.1).

### 5. Which balance does the minimum repay?

| Option | Judgement |
|---|---|
| **The lower rate first** | What the agreements say or reserve. It is the order by rate that favours the cardholder least: the dearer debt stands longest, and who pays exactly the standard part has not covered it |
| The higher rate first | One order for the whole payment. No agreement read promises it |

### 6. Grace with two balances

| Option | Judgement |
|---|---|
| **Each balance by its own part of the statement** | Purchases stay free while an offer is carried as intended. The interest depends on the division, so that a wrong one shows in the money too (C2) |
| The whole statement or nothing | The practice of the bulletin of 2014. Whoever uses an offer pays interest on every other purchase from its first day |

In the last two cycles of deferred interest the payment reaches the offer first, and purchases can lose their grace by it. Testing them as if the ordinary order held would take a second division that no payment has passed. Grace follows the division, and the statement names the whole balance as the amount to pay.

### 7. The end of an offer

| Option | Judgement |
|---|---|
| **At a cycle's close, at least six cycles after the window** | No cycle has two rates for one balance, and every purchase has six months |
| On any day | Splits a sum and brings no failure of its own |

| With something left of deferred interest | Judgement |
|---|---|
| **The accrued interest of the whole time** | The definition of 1026.16(h)(2) |
| Only that on what is left | Kinder, and another product |

| The accrued interest in the next minimum | Judgement |
|---|---|
| **In full, like all interest** | One formula, and no interest is carried along unpaid. An account that paid 2,500 a month can be asked for twice that and more, and is past due if it goes on as before. The two statements before say so |
| Left out | The payment of every month before is still enough. The accrued interest stays in the balance and bears interest |

What is left takes the grace that the standard balance has at that moment. Charging it from the first day would cost the other purchases their grace, for both are one balance from then on.

## Selection

**The second rate is a rules version of its own**, with the marked option of each table. It stands on the version with interest and holds for a whole run. It takes the record kind `RATE_OFFER`, the slot kinds OFFER and OFFER_STATEMENT behind all others, one bit of `APPROVAL.flags` and one run parameter, with which a run can do without.

| Question | Answer |
|---|---|
| Can a cent go to the wrong balance unseen? | Not when it was paid against a statement: one table shows the wrong balance at the next barrier. Where a surplus or a credit met new debits of both balances, and where a cent is wrong only while a step adds a day, the ingress shows it |
| What must be paid to keep purchases free of interest? | The standard part and the minimum, as far as the offer takes it; in the last two cycles of deferred interest the whole statement |
| What if one cent of deferred interest's balance is left on the last day? | The interest of the whole time is charged |
| To which balance do a late fee and the offer's interest go? | The fee to the standard balance, the interest to the offer |
| What does an offer do for an account that is not open, or whose rate is not above it? | Nothing. It is refused for good |
| Can a second offer replace the first? | No. The first one that is received counts |
| Does an offer end early when the account is far past due? | No, it runs to its last day, in the cardholder's favour |

**What it obliges.** The settlement step keeps two balances, two sums and two marks where it kept one, and a sum of accrued interest that stands on no bill for up to four years and that a restart must bring back. A recount from the stream has to place every cent by itself.

**What is given up.** An order among three rates, and with it offers that overlap. Penalty rates with their notice, cure and review, and rates that vary with an index. Protected balances: no run shows the rules of 1026.55(c), and no text may say that one does. A request by the cardholder to put a payment on the deferred balance, which an issuer need not accept (comment 53(b)-3).

**What it forecloses.** A run cannot change into this version, because its table is larger. While an account has an offer, it has no room for an old balance at an old rate.

**What would reopen a question.**

- The first: runs over more than a year, in which a rate may rise by notice.
- The third: a stream is to show an order among three rates.
- The fourth: a specialist's finding that comment 53-2 does not reach an offer purchase that posts in the last two cycles.
- The fifth: a present agreement that puts the minimum on the higher rate. It changes one line of the rules, no byte, and the result of nearly every account with an offer.
- The seventh: merchant refunds, which raise the question whether interest that has accrued on returned goods is given back; and returned payments, one of which may have completed an offer.
