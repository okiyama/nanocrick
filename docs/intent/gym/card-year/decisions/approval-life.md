---
node: card-year
---

# Decision: The Life of an Approval

## Context

An approved request reserves credit: its approval holds the approved amount until something ends the hold. Up to rules version 3 one thing does, a single final clearing. Under such rules a purchase that the merchant cancels, ships in two parcels or never submits has no true representation, and a hold whose clearing never comes is kept for the rest of the run. That is credit the cardholder has lost.

Three things would mend it:

- **expiry**: a hold ends when its term has run out;
- **reversal**: a message that takes back all or part of an approval;
- **clearing in parts**: several clearings against one approval, the last of them marked as final.

This document decides which of them the card year takes, in what order, and the questions on which their rules depend. Expiry is specified in `../rules/approval-life-design.md`, reversal and clearing in parts in `../rules/approval-parts-design.md`. The third and the eighth question are answered here for rules versions 4 to 12. From version 13 on the answers are those of `authorization-kinds.md`: a request can be an estimate with a longer term, and a further request extends it.

**What published text says.** Regulation Z sets no life for a hold and no rule for reversing one. Its Supplement I shows that the amount charged may differ from the amount held (comments 55(b)(3)-4.iii and 56(b)(2)-1.ii). The Mastercard Transaction Processing Rules speak of all three matters, in rules 2.7 to 2.11.2 and 3.15.1, which were read in their own text (`../card-year-design.md` §8). They bind real issuers and merchants, not the fictional network of the card year. It takes their structure, sets its own values as house rules, and names each departure in `../rules/approval-parts-design.md` §12.1.

## Decision Elements

**Gates**

- **G1, no change to the engine** (inherited, `intake-and-settlement.md`).
- **G2, earlier versions keep every byte** (inherited): a run of a lower rules version gives the output it gave.

**Weighted criteria**

- **C1, no claim disappears**: major. A message that is late, repeated or out of order has one stated outcome, and no merchant's claim is lost without a trace.
- **C2, an outcome rests on what can be checked**: major. An invariant can judge the rule from the table at a barrier.
- **C3, the thinnest complete slice first**: major, with an attack that can fail.
- **C4, state bounded by the run parameters**: moderate. It never grows during a run.
- **C5, a rule rests on a text that was read**: moderate. Where the source says nothing, or the card year departs from it, the rule must stand as a house rule by itself.

## Options in the Domain

### 1. What lands first

| Option | Judgement |
|---|---|
| Expiry, reversal and parts as one rules version | One large step: a record kind, eight slot bytes and work that falls due by time, all at once |
| **Expiry alone**, reversal and parts as a later version | Ends the one hold that otherwise lasts for ever, so it is complete in itself. It adds no record kind, no record byte and no slot byte. It brings one new thing, work that falls due by time |
| Reversal and parts first | Brings the messages. A hold whose merchant falls silent still never ends |

### 2. May a run forget an approval?

| Option | Judgement |
|---|---|
| **No**: a slot belongs to one request for the whole run | A message of any age finds its request, so a repeat is always recognised (C1). The table grows with the period that a run covers, and never during the run (C4) |
| Yes: a ring of slots per account, used again after a retention time | A clearing for a forgotten request can be told to be old, but not whether it was posted before. Dropping it may lose a claim, posting it may charge twice (C1). It needs a generation number in every slot and on every leg, and running totals that nobody can recompute from the table (C2) |

### 3. How long is the term?

| Option | Judgement |
|---|---|
| **Seven days for every merchant**, a run parameter | One number. It is the period of a final authorization in rule 2.8 |
| By kind of approval, such as the 30 days of rule 2.8 for a preauthorization | Needs a mark on the record, a byte in the slot and a second parameter |

### 4. A clearing that arrives after the expiry

| Option | Judgement |
|---|---|
| **Posted in full and flagged**, also above the credit limit | The claim is on the books, like every other irregular clearing (C1). The account can owe more than its limit |
| Not posted, the amount kept in the slot | A sale that took place is missing from the balance, and nothing follows it up |
| Decided again against open-to-buy | A second credit decision, whose result depends on the order in which one step treats an account's clearings |

### 5. Where expiry is decided

| Option | Judgement |
|---|---|
| **At a settlement step that closes a day**, counted from the step that confirmed the approval | Needs no byte: `settled_s` holds that step. The table shows whether a hold is overdue (C2) |
| At every step, from the request's own timestamp | A leg that arrives late or carries an odd timestamp makes a hold that is born expired. Position in the stream decides such things, never a timestamp |
| By a record in the stream | A lost record keeps the hold for the rest of the run, and nobody can say that one is missing (C1, C2) |

### 6. Timers in the engine

| Option | Judgement |
|---|---|
| A timer library in `crates/` first | One user, whose need is a comparison once a day; and a change to the engine (G1) |
| **None** | The rules say when an approval expires and not how a program finds it (`../rules/rules-design.md` §8). The question returns when a second area has work that falls due by time |

### 7. Does a posted part or a partial reversal renew the term?

| Option | Judgement |
|---|---|
| **No**: the term runs once, from the step that confirmed the approval | The source counts from the approval and names one way to extend, a further authorization (2.8, 2.9). It names no part and no reversal among the ways. The table shows a renewal as an error (C2) |
| Each posted part renews it | A merchant that ships late keeps the hold. One that sends a small part again and again keeps it for ever |

### 8. May a merchant extend a term or raise an approval?

| Option | Judgement |
|---|---|
| **No** | A hold that is needed longer ends, and the claim is still posted when it comes (question 4) |
| Yes, by a further request, as in rule 2.9 | A message whose amount of 0 has a meaning, a link from one request to another, and a second credit decision for one approval |

### 9. What does a reversal carry?

| Option | Judgement |
|---|---|
| **The total reversed so far** | A repeat changes nothing, and of two that change places the greater holds (C1). One field, 32 bits |
| The amount taken back by this message | Two of them add up only when each has a number of its own, and the slot must remember the numbers |
| The amount that stays approved, as in rule 2.11 | Of two that change places the lower holds, so it works as well. But 0 then means "nothing stays" on a record and "no reversal" in a slot |

### 10. A part that arrives after the final one

| Option | Judgement |
|---|---|
| **Posted in full and flagged** | As for a clearing after the expiry (C1). A part that the final one overtook on its way is not lost |
| Dead-lettered | Rule 2.10.1.1 allows none after the final one. But whether a part is late then depends on the order of the stream, and a true claim can disappear |

## Selection

**Expiry is rules version 4**, with the marked options of questions 2 to 6. A run never forgets an approval. The term is seven days for every merchant and a run parameter. A clearing after the expiry is posted in full and flagged `AFTER_END`. No timer library precedes it.

**Reversal and clearing in parts are rules version 7**, which stands on version 6. A part or a reversal can reach the issuer before the advice of an approval that the network gave. The part is posted and ends the approval, and the reversal waits for the advice (`../rules/approval-parts-design.md`).

| Question | Answer |
|---|---|
| Does a posted part or a partial reversal renew the term of what is still held? | No |
| Is there a longer term for some approvals? | No, one term for every approval, up to version 12 |
| Can a merchant extend a term? | No, up to version 12 |
| What does a reversal carry? | The total reversed so far |
| What happens to a part after the final one? | It is posted in full and flagged |
| When does the term start? | At the step that confirms the approval, as in version 4 |
| How many purchases is a step that posts several parts of one approval? | One |
| How many parts can an approval have? | 32 at most |
| How many approvals can an account have? | 2,047 at most, so that a statement's count of purchases fits its 16 bits. The parameter set `year` has 2,048 and takes 1,024 from version 7 on |

**Merchant refunds are an area of their own, before disputes.** A reversal after the clearing returns no money, and expiry returns none either. The refund of 12 CFR 1026.12(e)(2) needs its own record and its own sum.

**What is given up.** The table still grows with the period. A hold ends at a day's end, not at an hour. Up to version 12 no category has a longer term, and a merchant cannot extend a hold or raise it. A late clearing can take an account over its limit. A repeated part number with another amount leaves no trace in the table.

**What would reopen a question.**

- The second: the engine lets a handler emit records, so that an ended approval can leave the table as one; or a run is to cover several years or an open-ended stream. APPROVAL byte 1 stays free for a generation number.
- The third and the eighth: a stream is to show hotels, car hire or other trades that authorize an estimate long before they clear. `authorization-kinds.md` answers them for version 13.
