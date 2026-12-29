---
node: card-year
---

# Decision: The Life of an Approval

## Context

An approved request reserves credit: its approval holds the approved amount until something ends the hold. Up to rules version 3 one thing does, a single final clearing. A purchase that the merchant cancels, ships in two parcels or never submits has no true representation, and a hold whose clearing never comes is kept for the rest of the run. That is credit the cardholder has lost.

Three things would mend it:

- **expiry**: a hold ends when its term has run out;
- **reversal**: a message that takes back all or part of an approval before it is cleared;
- **clearing in parts**: several clearings against one approval, the last of them marked as final.

This document decides which of them the card year takes, in what order, and the questions on which their rules depend. Expiry is specified in `../rules/approval-life-design.md`. No other document of the card year specifies reversal or clearing in parts.

**What published text says.** Regulation Z sets no life for a hold and no rule for reversing one. Its Supplement I shows that the amount charged may differ from the amount held (comments 55(b)(3)-4.iii and 56(b)(2)-1.ii). The Mastercard Transaction Processing Rules speak of both matters; they were read as a summary only (`../card-year-design.md` §8). Every lifetime and every rule for a late message is therefore a house rule.

## Decision Elements

**Gates**

- **G1, no change to the engine** (inherited, `intake-and-settlement.md`).
- **G2, earlier versions keep every byte** (inherited): a run of a lower rules version gives the output it gave.

**Weighted criteria**

- **C1, no claim disappears**: major. A message that is late, repeated or out of order has one stated outcome, and no merchant's claim is lost without a trace.
- **C2, an outcome rests on what can be checked**: major. An invariant can judge the rule from the table at a barrier.
- **C3, the thinnest complete slice first**: major, with an attack that can fail.
- **C4, state bounded by the run parameters**: moderate. It never grows during a run.
- **C5, a rule rests on a text that was read**: moderate. Where only a summary was read, the rule must stand as a house rule by itself.

## Options in the Domain

### 1. What lands first

| Option | Judgement |
|---|---|
| Expiry, reversal and parts as one rules version | One large step. Reversal and parts take their shape from rules of the network that were read only as a summary (C5) |
| **Expiry alone** | Ends the one hold that otherwise lasts for ever, so it is complete in itself. It adds no record kind, no record byte and no slot byte. It brings one new thing, work that falls due by time |
| Reversal and parts first | Brings the messages. A hold whose merchant falls silent still never ends |

### 2. May a run forget an approval?

| Option | Judgement |
|---|---|
| **No**: a slot belongs to one request for the whole run | A message of any age finds its request, so a repeat is always recognised (C1). The table grows with the period that a run covers, and never during the run (C4) |
| Yes: a ring of slots per account, used again after a retention time | A clearing for a forgotten request can be told to be old, but not whether it was posted before. Dropping it may lose a claim, posting it may charge twice (C1). It needs a generation number in every slot and on every leg, and running totals that nobody can recompute from the table (C2) |

### 3. How long is the term?

| Option | Judgement |
|---|---|
| **Seven days for every merchant**, a run parameter | One number. It is the period reported for a final authorization |
| By kind of approval, such as 30 days for an estimate | Needs a mark on the record, a byte in the slot and a second parameter |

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

## Selection

**Expiry alone is rules version 4**, with the marked option of each table. A run never forgets an approval, the term is seven days for every merchant and a run parameter, a clearing after the expiry is posted in full and flagged `AFTER_END`, and no timer library precedes it.

**Reversal and clearing in parts are a later version, 7 in the present order**, behind the request limit (5) and stand-in (6). Their conditions:

- Rules 2.8 to 2.10.1.1 of the Mastercard manual are read first in their own text. A summary is no ground for the choice whether a part renews the term.
- The version takes a record kind and bits of `legs` that are its own, and claims none that an area before it holds.
- Its worked examples are worked by hand from the text of its rules.

Four answers are given for that version. They bind nothing before it.

| Question | Answer |
|---|---|
| Does a posted part or a partial reversal renew the term of what is still held? | No, as long as the manual's own text does not say otherwise |
| How many purchases is a step that posts several parts of one approval? | One |
| How many parts can an approval have? | 32 at most |
| How many approvals can an account have? | 2,047 at most, so that a statement's count of purchases fits its 16 bits. The parameter set `year` has 2,048 and takes 1,024 there |

**Merchant refunds are an area of their own, before disputes.** A reversal after the clearing returns no money, and expiry returns none either. The refund of 12 CFR 1026.12(e)(2) needs its own record and its own sum.

**What is given up.** The table still grows with the period. A hold ends at a day's end, not at an hour. No category has a longer term, and a merchant cannot extend a hold or raise it. A late clearing can take an account over its limit.

**What would reopen the second question.** The engine lets a handler emit records, so that an ended approval can leave the table as one; or a run is to cover several years or an open-ended stream. APPROVAL byte 1 stays free for a generation number.
