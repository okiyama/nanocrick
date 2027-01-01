---
node: card-year
---

# Decision: Merchant Refunds

## Context

A cardholder returns goods, a service is cancelled, or a merchant lowers a price after the sale. The purchase has been posted, and the merchant sends the money back. Without a message for this the card year can show a cancelled approval and not a returned purchase.

A refund is the first message that lowers a balance and is neither a payment nor the end of a hold. The rules for the minimum payment, the late fee and the statement were written for payments and purchases, and each has to say what it makes of a refund. So do interest and disputes, which read the same balance.

This document decides what a refund is, where it is kept, what happens when it does not fit its purchase, and what it does to a statement that waits to be paid. The rules are in `../rules/refunds-design.md`, where its terms are defined: *new part*, *old part*, *left*, *required*, *unnamed*.

**What published text says.** 12 CFR 1026.12(e)(2) has the issuer credit "the amount of the refund" within three business days. The Mastercard Transaction Processing Rules treat a refund as a transaction of its own. The rules are named one by one, with what each says and how it was read, in `../rules/refunds-design.md` §12. No regulation or network rule that was read says whether a refund counts toward a minimum payment or a grace period. The help pages of one issuer say that it does not count toward the minimum.

## Decision Elements

**Gates**

- **G1, no change to the engine** (inherited, `intake-and-settlement.md`).
- **G2, earlier versions keep every byte** (inherited).

**Weighted criteria**

- **C1, no money disappears**: major. A refund that is late, repeated, overtaken or wrong about its purchase has one stated outcome. One that is not credited stands in the dead letters.
- **C2, an outcome rests on what can be checked**: major. An invariant can judge at a barrier what was credited, and in which cycle.
- **C3, no charge without a debt**: major. No account pays a late fee when it owes nothing, and no cardholder avoids paying by returning things.
- **C4, the thinnest complete slice first**: major, with an attack that can fail. Complete means the money, the due test and the statement.
- **C5, state bounded by the run parameters**: moderate.
- **C6, room**: moderate. A record reaches one slot, an operator writes only bytes it owns, and few bytes are free on LEDGER, STATEMENT and APPROVAL.

## Options in the Domain

### 1. Where does a refund live?

| Option | Judgement |
|---|---|
| On the approval of its purchase, as a total refunded so far | The smallest. A repeat is harmless. A refund that names no purchase is impossible, and a merchant would have to state the sum of all refunds, while in the source each is a transaction of its own |
| On the account's ledger, with a number as a payment has | No room for the sum of a window and the memory of numbers (C6) |
| **A slot of its own**, `F` for each account | A repeat is recognised by its slot, as a repeated request is. Each refund can be checked and shown by itself (C2). It takes no byte of LEDGER or STATEMENT. It costs a parameter and a longer table, and a refund beyond the last place is not credited |
| A clearing with a mark that turns its direction | Uses up the 32 part numbers of an approval, and `posted` could fall |

The number of places follows from the refund rate and the length of the run. For the year it is 66, at the invented rate of 33 refunds for 1,000 purchases.

### 2. Is a refund authorized first?

| Option | Judgement |
|---|---|
| **Only cleared** | One record. The money counts from the step that ends its window |
| Authorized, then cleared | What the source asks of merchants in the United States, in two of three places. The request moves no money: the issuer is advised not to release any before the clearing. It adds a message, an answer and a pending state, and can follow as a version of its own (C4) |

### 3. What if the refund and its purchase do not fit?

| Case | Options | Chosen |
|---|---|---|
| More than was posted | credit in full and mark; credit up to the purchase; hold | **in full, marked.** Return shipping is a legitimate case, and a cap loses the rest without a trace (C1) |
| The purchase was never charged: open, expired, reversed, declined or never requested | credit and mark; wait for the charge; hold | **in full, marked.** If the charge still comes, the two cancel out in either order. Waiting may last for ever |
| It names no purchase | credit; dead letter | **credited.** One source recommends the link and another has a field for it since October 2025. Neither says what an issuer does without one |
| It names another account's approval | dead letter; credit | **dead letter**, like every message whose slots disagree |
| Its number was used before | no effect; add | **no effect.** A second refund has a number of its own |

The source lets an issuer hold the money or look into the case first. The card year has no hold on a credit.

### 4. What does it do to the minimum payment?

The due test asks on the due day whether the payments since the cut reach the statement's minimum.

| | Option | A new purchase is bought and returned, nothing paid (RF2) | Everything on the statement comes back (RF1) | The same, and a new purchase is kept (RF4) |
|---|---|---|---|---|
| a | Refunds are ignored | fee | **fee on a debt of 0** | **fee on a returned purchase** |
| b | Every refund lowers what the statement asks for | **no payment needed, in any month** | passes | passes |
| c | No more is asked for than the account owes | fee | passes | **fee on a returned purchase** |
| **d** | **A refund lowers it, except for the part that gives back purchases since the cut** | fee | passes | passes |

Each of a, b and c is wrong in one of the columns (C3). Option d needs to know when a purchase was posted: five bytes on the approval.

It follows from d that a statement never asks for more than the account owes. So a refund is no payment, and the minimum stays due while at least that much is left of the statement.

**A refund that names no purchase** can belong to a new purchase or to an old one, and the records are the same. Counted as new, it charges a late fee to somebody who has sent back everything the statement was about. Counted as old, it lets somebody who returned a new purchase pass one due day without a payment. **It counts as old**: the cardholder does not write the merchant's message, and the debt stays on the account.

**A purchase posted on both sides of the cut**, in two parcels, is given back

| Option | Judgement |
|---|---|
| **oldest first** | Who returns the parcel that the statement asks for owes nothing on it (RF17). Who returns the other one passes a due day too (RF18), as with a missing link |
| newest first | Charges 2,500 to somebody who has sent back all that the statement asked for. It breaks the tie against the cardholder where the missing link breaks it for him |
| in shares | Needs a division and is right for neither |

### 5. What does the statement show?

| Option | Judgement |
|---|---|
| The difference between its other sums | Takes no byte. Every wrong amount would then be a refund (C2) |
| A field, or a second statement slot | STATEMENT has eight free bytes, which interest needs. A sum still does not show each credit |
| **The refunds themselves**, each with the cycle in which it was credited | Shows each credit with its day, as 1026.7(b)(3) asks, and the statement still adds up |

### 6. What happens to a credit balance?

Who pays for a purchase and returns it is in credit. 12 CFR 1026.11(a)(2) and (3) have the issuer pay a credit balance out, on request or after six months.

| Option | Judgement |
|---|---|
| **It is carried** until purchases use it up | As after an overpayment (`regulation-z-gaps.md`, gap 2). Nothing is lost and every statement shows it. It departs from a rule, and refunds make it more common |
| A payout | A money flow of its own, out of the issuer, with a rule that looks back over months. It is version 14 (`credit-balance.md`) |

### 7. Charges made before the refund arrived

| Option | Judgement |
|---|---|
| **They stay** | The charge was right on its day. 1026.13(e)(1) gives related charges back when a billing error is corrected, and an ordinary return corrects none |
| They are given back | Needs a recount over earlier statements, as disputes do |

### 8. From which day does a refund count?

| Option | Judgement |
|---|---|
| **The day it arrives** | The issuer's time runs from receipt (comment 12(e)(2)-1). The cardholder bears the merchant's delay |
| The day of the return | The record would have to state it, nobody could check it, and closed days would be opened again |

## Where Another Reading Is Open

Four of the options chosen can be seen in another light. Both views stand here.

| Question | This document | The other view |
|---|---|---|
| Which money a refund gives back first (4) | The oldest. No message says which parcel came back | A specialist will ask why the message does not say it. With the link identifier that refunds carry since October 2025 it may, and then no rule has to guess |
| A refund that names no purchase (4) | It counts as old. The debt stays on the account, and a missing link should be the exception | An account whose refunds never carry a link never has to pay a minimum. The generator's rate of 100 in 1,000 without a link is probably high |
| What a refund does to the minimum (4) | It is no payment and lowers what the statement asks for, but for the part that gives back purchases since the cut (d) | Usual practice may be that a refund changes nothing, bounded by what the account owes (c). Option d never asks for more than c, and for less where what is left of the statement falls below its minimum |
| A refund that does not fit (3) | Credited in full and marked, as 1026.12(e)(2) says | The objection will be fraud: a merchant can send any amount, and nobody looks at it before it is credited |

## Selection

**Refunds are rules version 9**: one cleared message, record kind 11, with a slot of its own and the marked options above.

| Question | Answer |
|---|---|
| Does each refund have a number and one of a fixed number of places? | Yes. A program refuses a stream whose manifest counts more refunds for an account than places. A record beyond the last place is dead-lettered and not credited |
| Is a refund a payment? | No, neither for the minimum nor for the full balance |
| Does it lower what the last statement asks for? | Yes, except for the part that gives back purchases posted since the cut |
| Which money does it give back first? | The oldest |
| Is one without a purchase credited? | Yes, and it counts as old |
| Is one that is too large, or whose purchase was never charged, credited in full? | Yes, with a mark |
| Does a late fee charged before it stay? | Yes |
| Can a merchant take one back? | No; from version 14 on until the day after the credit (`credit-balance.md`) |

**No run changes into it.** The new slots change the length of the table, so a run follows version 9 from its first record or not at all.

**What is given up.** A refund beyond the last place. The authorization of a refund, and with it a pending one that the cardholder can see. A merchant's correction of a duplicate and a payout of credit balances, which version 14 has (`credit-balance.md`). Any clock for the merchant. A minimum payment, for one cycle, from a cardholder whose new purchase came back without a link or as the second parcel of an order. A word to the cardholder that less is required than the statement says.

**What would reopen a question.**

- The first: a source for the share of purchases that is refunded changes the number of places. That is a setting.
- The second: the card year is to show pending transactions.
- The fourth: an issuer's agreement that says how refunds count toward a minimum payment, or a figure for how often the link is missing. The answer is cheap to change in the layout and costly in results, because every late fee around a refund can move.
