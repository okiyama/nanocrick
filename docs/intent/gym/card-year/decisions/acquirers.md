---
node: card-year
---

# Decision: Acquirers, the Banks on the Merchants' Side

## Context

A card payment has two banks. The issuer gave out the card and answers the request. The acquirer works for the merchant: it sends the request, claims the money and is owed it. Without acquirers a posted purchase raises what a cardholder owes while nobody is owed anything for it, and a message cannot come from the wrong place.

This document decides how much of a bank an acquirer is, what happens to a message from the wrong one, and who is owed the money when a charge and its approval disagree. The rules are in `../rules/acquirers-design.md`, where its terms are defined: *right bank*, *wrong bank*, *unassigned bank*, *position*, *net of a day*.

**What published text says.** The network's rules that were read name the acquirer's duties. It obtains authorizations for its merchants, sends accurate clearing data, corrects and resubmits what is rejected, and balances its clearing against a net of each day. No text that was read says what becomes of a claim by a bank that has no part in the purchase. The sources are listed one by one in `../rules/acquirers-design.md` §12. The network's Chargeback Guide and its clearing specifications were not opened.

## Decision Elements

**Gates**

- **G1, no change to the engine** (inherited, `intake-and-settlement.md`).
- **G2, earlier versions keep every byte** (inherited).

**Weighted criteria**

- **C1, no money disappears**: major. Nobody is charged, or left without a credit, by another party's mistake without a trace.
- **C2, an outcome can be checked from the table**: major.
- **C3, an attack that can fail lands with it**: major.
- **C4, the thinnest complete slice first**: major.
- **C5, true to published text**, as far as it was read: moderate.
- **C6, room**: moderate. Few bytes are free on APPROVAL, and an operator writes only bytes it owns.

## Options in the Domain

### 1. How much of a bank?

| Option | Judgement |
|---|---|
| None: one implied acquirer | Nothing can be attacked, and a dispute between banks has no second side |
| A number on each message, checked against the merchant | A contradiction can be found. Nobody is owed anything |
| **A number, and a position for each bank** | A posted purchase of 10,000 moves the issuer to −10,000 and the acquirer to +10,000. Costs a slot for each bank, so a longer table: 8 slots for 4 issuers and 3 acquirers |

**The bank follows from the merchant** by `1 + (merchant mod Q)`, as the issuer follows from the account. A free assignment needs a table of merchants and room for it, and any proof computed over the merchant would have to cover the bank as well.

**What positions are worth.** For realism much: somebody is owed the money, and there is a net for each day. For the proof they are modest. They are figures that every account moves. But they are written by the settlement step together with the balances and saved in one commit, so a restart cannot lose one side alone.

### 2. A charge from the wrong bank

An approval of 10,000 for merchant 77 with `Q = 3`, so bank 3:

| Case | **Refused, as a dead letter** | Posted, the sender is owed | Posted, the merchant's bank is owed |
|---|---|---|---|
| Sent by bank 1 only | charged 0; the hold ends by expiry | charged 10,000; bank **1** is owed | charged 10,000; bank 3 is owed what it never claimed |
| Sent by bank 1, then by bank 3 as the same part | charged 10,000; bank 3 is owed | charged 10,000; bank **1** is owed, and the right claim is dropped as a repeat | charged 10,000; bank 3 is owed |
| As the first case, and the cardholder does not pay | statement of 0, nothing due | past due with a late fee | the same |

The first option charges nobody until the right bank speaks. The refused claim stands in the dead letters (C1), and published text has a rejected claim corrected and sent again (C5).

### 3. A refund from the wrong bank

A statement of 60,000 with a minimum of 2,500. Everything is returned, and the refund comes from the wrong bank before the due day.

| Case | Refused | **Credited, and marked** |
|---|---|---|
| Never sent again | owes 60,000 for returned goods, late fee 2,500 | owes 0, no fee |
| Sent again by the right bank after the due day | owes the fee of 2,500 | owes 0; the second is a repeat of the same number |
| Sent again before the due day | owes 0 | owes 0 |

The cardholder has no part in the mistake, and the regulation that has the issuer credit a refund names no such exception. Refusing a refund costs the cardholder a fee on goods that went back. Refusing a charge costs the cardholder nothing, and the bank that wants the money can send it again.

### 4. A reversal from the wrong bank

| Option | Judgement |
|---|---|
| Refused | The hold stands until its term ends, and the cardholder is declined for money that is free |
| **Takes effect** | Moves no money and no position. The published list of what a reversal is matched by does not name the bank |

### 5. A request through the wrong bank

| Option | Judgement |
|---|---|
| A dead letter | The merchant waits for an answer that does not come |
| A response code of its own | The merchant would do nothing else with it than with code 4 |
| **No route, code 4** | The network cannot pass it on. The code then has two causes, and the table does not tell them apart |

It counts toward the request limit like every request that is answered. The limit test runs before the route is judged, and a request for the wrong issuer is counted in the same way.

### 6. A charge that names another merchant

A charge can name merchant 78 and that merchant's bank, 1, for an approval of merchant 77. It does not contradict itself, so choice 2 lets it pass.

| Case | The sender is owed | **The bank of the approved merchant is owed** | The charge is ignored |
|---|---|---|---|
| 78 by bank 1, then the true claim as the same part | charged 10,000; bank **1** is owed, the true claim is dropped | charged 10,000; bank 3 is owed | charged 10,000; bank 3 is owed |
| 78 by bank 1 only | charged 10,000; bank 1 is owed | charged 10,000; bank 3 is owed what it never claimed | charged 0, and **no trace** outside the input |
| 78 for 12,000, then the true 10,000 | charged 12,000; bank 1 is owed | charged 12,000, marked as above the approval; bank 3 is owed | charged 10,000; bank 3 is owed |
| A true claim whose request was never recorded | charged 10,000; bank 3 is owed | charged 10,000; no known bank is owed | as in the middle |

The first option pays the wrong bank and drops the right bank's claim, which choice 2 exists to prevent. The third lets a claim vanish without a dead letter (C1), and its outcome depends on whether the record of the request came first. The second takes the approval as the one record of who was meant.

**When no record of the request has come,** the money is owed to a bank of its own, the *unassigned* one. In a well-formed stream its position is always 0, so a value there shows a lost message (C2).

### 7. Is such a charge marked?

| Option | Judgement |
|---|---|
| **No mark** | The table does not show it; the input does |
| A mark set at intake by the issuer's operator, which may read both merchants | It may write bytes `0..32` of a slot, and none of those is free on APPROVAL. Bytes `46..48` could pass to it from the operator that owns `40..48` and does not use them. A later area plans to use them for another field |
| A mark set by settlement | Settlement never sees the charge, and no slot keeps its merchant |
| Compare the banks and not the merchants | The operator that owns the byte would have to read a field it does not own |

### 8. What is a day's net?

| Option | Judgement |
|---|---|
| **What the steps up to the one that closes the day have booked** | One field moves to another at midnight. Behind missing TICKs several days share one net |
| What the records stamped on that day bring | A late record would open a closed day again |

## Selection

**Acquirers are rules version 19**, with the marked options above.

| Question | Answer |
|---|---|
| Does every merchant belong to one acquirer by a formula? | Yes, for the whole run |
| Is a request through any other declined? | Yes, as having no route, and it counts toward the request limit |
| Is a charge from any other refused until the right bank sends it? | Yes |
| Is a refund from any other credited all the same? | Yes, and marked |
| Does a reversal from any other release the hold? | Yes |
| Does each bank have a position and a daily net? | Yes, for posted purchases and credited refunds alone |
| Does money move between banks? | No. There is no transfer, no interchange and no other fee between them |
| Who is owed a charge that names another merchant? | The bank of the approved merchant |
| Is such a charge marked? | No |

**No run changes into it.** The new slots change the length of the table, so a run follows version 19 from its first record or not at all.

**The attack that lands with it** adds up each bank's position again from the approvals and the refunds. That all positions sum to zero holds too and proves little, because one step writes both sides of every booking.

**What is given up.** Banks that pay each other. Merchants with several banks. A bank can be owed money that another claimed, and a charge without a record of its request names no creditor: neither is closed. A refused charge is not reported to its sender.

**What would reopen a question.**

- The second and third: the network's clearing specifications, if they say what becomes of a claim by a bank that is not the merchant's.
- The last: a byte on APPROVAL that the issuer's operator may write.
- The first: merchants with several banks are to be shown. The bank would then have to be stored for each merchant or approval at the request.
- The seventh: fees between banks are asked for. Positions would then be what banks settle.
