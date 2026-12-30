---
node: card-year
---

# Decision: Kinds of Authorization

**Status: draft for decision. Nothing described here is built, and no option is chosen until Julian chooses it.**

## 1. Context

A shop asks for the exact price and sends its claim within days. A hotel asks at check-in for what the stay may cost, may ask again when the guest stays longer, and claims weeks later. The card year treats both alike: every approval holds its amount for one term of seven days, `HOLD_DAYS`, and nothing extends it (`approval-life.md`). A hold for a long stay therefore ends while the guest is still there. The credit is free again, can be spent, and the hotel's claim comes on top.

This area gives an authorization request a kind. A request says whether its amount is an *estimate* or *final*, and each kind has a term. A further request can extend an estimate. And a refund can be announced to the issuer before it is cleared, which is the third kind of authorization a merchant sends.

Words are used as the leaves define them: *leg*, *intake*, *window*, *settlement step*, *approval*, *hold*, *open-to-buy*, *decision log* and *due test* in `../rules/rules-design.md` §1.1, *barrier* in its §7, *term* and *expire* in `../rules/approval-life-design.md` §2. *Part*, *final part*, *reversed total* and *rest* are those of reversal and clearing in parts (rules version 7), *advice* that of stand-in (6), and the REFUND slot that of merchant refunds. These three areas have texts or drafts and are not built. Six more words are used here:

| Word | Meaning |
|---|---|
| Final request | A request for the amount that will be claimed |
| Estimate | A request for an amount that may still change. Network rules call it a preauthorization |
| Extending request | A further request for a purchase that has an approved estimate. Its amount is 0 or what is to be added |
| First approval | The approval that an extending request names |
| Join | Of an extending request: to add its amount to the first approval and start that approval's term again |
| Announced | Of a refund: the merchant has asked the issuer to accept it, and it is not cleared yet |

**What published text says**

| Source | State | What it settles |
|---|---|---|
| Transaction Processing Rules (Mastercard), edition of 9 June 2026: rules 2.5 to 2.13.2, 3.3.1, 3.14, 3.14.1, 3.15, 3.15.1, 4.10.1, 4.10.2, and what the sections for the United States at the end of chapters 2 and 3 change in them | opened and read, in its own text | Below |
| Comment 55(b)(3)-4.iii, Supplement I to 12 CFR Part 1026 | opened and read | An example: a hotel obtains a hold of $1,000 at check-in and charges $1,100 at check-out. The transaction takes place on the day of the charge |
| Comment 56(b)(2)-1.ii, the same | opened and read | An example: a hold of $1 for fuel and a charge of $50. When the charge passes the credit limit, the issuer may pay it and may take no fee for that without the cardholder's consent |
| 12 CFR 1026.12(e)(2), comment 12(e)(2)-1 | opened and read | The issuer credits a refund within 3 business days of receiving the credit statement |
| The rest of 12 CFR Part 1026 with its supplement | searched for "hold" and "authorization", not read through | No length for a hold on credit, and no kinds of authorization |

The regulation's text is the eCFR issue of 2026-12-22 (`../card-year-design.md` §8). The registry there grades the manual as read in summary; the rules named here were read as text.

What the manual says, in substance:

- **Two kinds of request.** An acquirer is advised to mark a request as a preauthorization when the amount is an estimate, or when the purchase may still fall through, for example because the guest may pay another way or the goods may be out of stock (2.5.1). It is advised to mark it as final when the amount is final and no cancellation is expected (2.7).
- **Two periods.** 30 calendar days from the approval date for a preauthorization, seven for a final one. When the period has ended, the issuer has to release the hold, and the approved amount counts as zero (2.8). The period is defined as the time in which the issuer cannot charge a claim back for want of an authorization.
- **Extending.** A merchant may send an additional preauthorization for the same transaction to extend the period of an approved preauthorization. For an amount of zero it extends the period and changes nothing else. For more it also raises the total by that amount. When the period has ended already, the new request has to be for the full amount (2.9). It refers to the first by an identifier, which the claim carries too. Presentment is counted from the *latest* approval date (3.15.1). No greatest number of extensions is named.
- **What a claim may be.** The amount presented for a final authorization has to equal the authorized amount (2.7). The claim of a hotel, cruise line or car hire firm may not exceed what was authorized, and the merchant may ask for more by a further request (3.3.1). In the United States a tip of up to 30% may be added after some card-present authorizations, and after card-not-present ones in restaurants. It may not be added after a final authorization (3.3.1, United States).
- **Late claims.** An issuer has to accept one when the account is in good standing, or when it can honour it otherwise (3.15.1).
- **Refunds.** A request for a refund is marked as final (2.13.1) and has a period of five calendar days (2.8). The issuer is advised to approve it when the account is open, and must not decline it for lack of funds. It has to let the cardholder see the pending refund, and is advised not to release the money before the clearing (2.13.2). **The manual contradicts itself on whether the request is required.** Rule 2.13.1 requires it for the dual message system in the United States since 1 October 2025, and 3.3.1 for all transactions but a closed list. A table in 3.14.1 says that the refund of a chip purchase, or of a magnetic-stripe purchase on that system, may do without.

What the manual does not say: how an issuer answers an extending request whose first approval it cannot find or that has ended, whether a request for zero may be declined for lack of credit, and whether a declined extension changes anything. For one kind of United States *debit* transaction it does say that the approval before a declined extension stays valid, and its example counts the approval date as day zero: approved on 1 June with seven days, to be completed by 8 June (2.9, additional rules for the United States). The card year has no debit; the two points are borrowed as the nearest text.

## 2. Criteria

In the project's order; the first two are gates.

- **G1, no change to the engine** (inherited, `intake-and-settlement.md`).
- **G2, earlier rules versions keep every byte.** In particular the start of the term of rules version 4 does not move.
- **K1, no claim disappears, and no answer is taken back.** A merchant that was told "approved" has credit held for that amount, or a stated reason why not.
- **K2, an outcome can be checked from the table.** An invariant can judge at a barrier why a hold is still there, and why it has its size.
- **K3, an attack that can fail lands with it.**
- **K4, the thinnest complete slice first.** Complete means: both terms, the extension with its misfits, the announced refund.
- **K5, state bounded by the run parameters.**
- **K6, room.** A record reaches one slot, an operator writes only bytes it owns, and few bytes are free.

**Room.** The second column is what no record and no step writes on the tree, whoever it is held for. The third is what is left by the texts and drafts of stand-in, reversal and parts, interest, merchant refunds, the front of the path, disputes and tokens.

| | Unused at rules version 5 | Unused after these areas as planned |
|---|---|---|
| Record kinds | 7 and up | 12 and up; tokens want one of them |
| Response codes | 6 to 14 | 11 to 14 |
| Payload of the two authorization legs | `16..64` | `33..64`, held for tokens, whose draft uses `32` and `secondary_value` |
| APPROVAL `legs` | bits 2 to 7 | bits 6 and 7 |
| APPROVAL `state`, `flags` | values from 5, bits 3 to 7 | values from 6, bits 3 to 7 |
| APPROVAL bytes `0..32`, written at intake by `card.issuer` | `1`, `24..32` | none; one bit of byte `1` |
| APPROVAL bytes `32..64` | `32..48`, `51` | `36..48`, of which `40..48` is held for a rule added to a running year |
| REFUND slot | — | `1..4`, `20..48`, `51`, `60..64` |

The sixth row is the tightest. What an extending request says of itself has to be kept at intake, and the issuer's part of the slot is full.

## 3. The Choices

The choices have letters. The numbered questions of §6 are for Julian and the specialist.

### Choice A. How does the card year know that an amount is an estimate?

**A1. It does not.** One term, as today.

**A2. From the merchant's category.** A table says which categories have the long term.

**A3. From a mark on the request,** kept on the approval.

| | A1 | A2 | A3 |
|---|---|---|---|
| Records | — | — | one payload byte on both authorization legs |
| Slot | — | none, `mcc` is there | one bit of `legs` |
| Parameters | — | a table of categories in the rules | the second term |
| Agrees with 2.5.1, 2.7 | no | no: the merchant marks each request, and a hotel's shop sells at final prices | yes |
| Attack | — | none that the category does not decide | the mark wrong, lost at a restart, different on the two legs |

**The mark has to be in both places.** The request brings it, and the step that ends the hold weeks later sees the slot and no request. The account's AUTH slot needs nothing: the credit decision is the same for both kinds. When the two legs disagree, the `AUTH_RECORD` leg holds, as it does for the amount.

**An unmarked request is final.** The value 0 means seven days, so a stream without marks has the outcome it has today. The manual once knew a third kind for requests that say neither, with seven days as well. It ended in the United States on 16 June 2025 and applies in no region since 17 September 2025 (2.6).

**Recommended: A3,** with `HOLD_DAYS` as it is for final requests and a new run parameter `ESTIMATE_DAYS`, by default 30, for estimates.

**What 30 days do to a purchase cleared in parts.** Of the 47 worked examples of reversal and clearing in parts, eleven contain an expiry. In nine of them, taken here, the request of 30,000 is approved on 1 January under a limit of 50,000. If it is marked as an estimate, its term ends on 31 January and the hold at 00:00 on 1 February instead of 9 January:

| Example | As final: at the end | As an estimate: at the end | Credit free from 9 January on, final / estimate |
|---|---|---|---|
| **P4** a part of 12,000, then nothing | `EXPIRED` 9 Jan | `EXPIRED` 1 Feb | 38,000 / 20,000 until 1 Feb |
| **P5** parts on 4 and 10 Jan | `EXPIRED`, `AFTER_END` | `CLEARED`, no flag | 38,000 / 20,000 until 10 Jan |
| **P6** a part in the window that ends 9 Jan 00:00 | `EXPIRED` 9 Jan | `EXPIRED` 1 Feb | 38,000 / 20,000 until 1 Feb |
| **P19** parts of 20,000 and 15,000 on 10 and 11 Jan | `EXPIRED`, `AFTER_END`, `OVER_CLEARED` | `CLEARED`, `OVER_CLEARED` | 50,000 / 20,000 until 10 Jan |
| **P22** confirmed exactly at midnight | `EXPIRED` 9 Jan | `EXPIRED` 1 Feb | 38,000 / 20,000 until 1 Feb |
| **P23** no TICK across the end of the short term | `EXPIRED` 10 Jan | `EXPIRED` 1 Feb | 38,000 / 20,000, from 10 Jan until 1 Feb |
| **B11** 10,000 reversed, then nothing | `EXPIRED` 9 Jan | `EXPIRED` 1 Feb | 50,000 / 30,000 until 1 Feb |
| **B12** all reversed on 10 Jan | `EXPIRED` | `REVERSED` 10 Jan | 50,000 / 20,000 until 10 Jan |
| **B15** a part, a reversal and a late final part | `EXPIRED`, `AFTER_END`, `OVER_CLEARED` | `CLEARED`, `OVER_CLEARED` | 38,000 / 20,000 until 10 Jan |

In P4 the 12,000 are posted and 18,000 stay held, so `50,000 − 12,000 − 18,000 = 20,000` are free, and 38,000 once the hold has ended. The other two, P9 and P13, change in the same way as P4. A model of a few lines, which is not part of the repository, gave the same figures for this table, for cases S and Z3 below, and for the recommended outcomes of E1 to E8.

Every cent posted is the same in both columns. What changes is how long unused credit is tied up, up to 23 days longer, and that parts within the month are no longer marked late. The step still posts first and expires afterwards, and a part still renews nothing. A merchant that forgets the rest of a split order now costs the cardholder a month of credit and not a week. The manual asks for a reversal of the rest when the last part of a preauthorized purchase was not marked final (2.10.1.1).

### Choice B. When does the term start?

**B1. At the settlement step that confirms the approval,** as in version 4, for both kinds.

**B2. On the day of the request's own timestamp,** counted in calendar days, for estimates alone.

Both end the hold at a step that closes a day. The manual's 30 calendar days from an approval on day `D` run to the end of day `D + 30`, with `D` as day zero.

| Case, term 30 days | Confirmed | B1: hold ends | B2: hold ends | Manual |
|---|---|---|---|---|
| **S1** Request 1 Jan 09:30 | 1 Jan 10:00 | 1 Feb 00:00 | 1 Feb 00:00 | end of 31 Jan |
| **S2** Request 1 Jan 23:30 | 2 Jan 00:00 | 1 Feb 00:00 | 1 Feb 00:00 | end of 31 Jan |
| **S3** Its `AUTH_RECORD` leg arrives on 3 Jan 12:20 | 3 Jan 13:00 | **3 Feb 00:00** | 1 Feb 00:00 | end of 31 Jan |
| **S4** Approved by stand-in on 1 Jan, advised on 6 Jan 12:20 | 6 Jan 13:00 | **6 Feb 00:00** | 1 Feb 00:00 | end of 31 Jan |
| **S5** No TICK between 1 Jan 09:00 and 3 Jan 06:00 | 3 Jan 06:00 | **3 Feb 00:00** | 1 Feb 00:00 | end of 31 Jan |
| **S6** The leg stands on 1 Jan and is wrongly stamped 30 Jan | 1 Jan 10:00 | 1 Feb 00:00 | **1 Mar 00:00** | end of 31 Jan |

**For every request that is confirmed in time the two are the same.** The confirming step lies after 00:00 of the request's day and not after the 00:00 that ends it. Whole days later it lies in the same place, and the next step at midnight is the end of day `D + 30`. That holds for seven days as well as for 30, and for every settlement period that divides a day. So the built rule keeps to the manual's calendar count wherever both legs arrive in the window of the request and a TICK stands at each midnight. It departs from it for late legs, late advices and missing TICKs, where the hold lasts longer by the delay.

B2 would mend S3 to S5 and break S6. It would be the first rule that lets a timestamp decide something, in a program where nothing vouches for one, and it would give two kinds of approval two ways to count.

**Recommended: B1.** Version 4 does not move, and no second way to count is needed.

### Choice C. What is an extending request, and what does it do to the first approval?

**C1. There is none.** The merchant sends a new estimate for the whole amount and reverses the old one. That is possible today.

**C2. A leg to the first approval,** like a reversal, with the new total.

**C3. A request with a number of its own, which keeps a hold of its own.** The two approvals are linked, and what is done to one has to be done to the group.

**C4. A request with a number of its own, which joins the first approval.** It is decided like any request. At settlement its amount moves to the first approval, whose term starts again. The extending request holds nothing and is finished.

| | C1 | C2 | C3 | C4 |
|---|---|---|---|---|
| Records | none | a record kind | payload bytes on the authorization legs | the same |
| Credit decision for the added amount | on the whole amount again, while the old hold is still there | **none at intake**: the leg reaches the approval's slot and not the account's. The merchant gets no answer | at once | at once |
| Slot | none | the raised total | a link in both directions, or a search | a link on the one, the added amount on the other |
| Where a part or a reversal goes | the new one | the approval | any of the group: a part of 35,000 against 30,000 and 10,000 has to be spread | the first approval, as 2.11 asks for reversals |
| A repeat | a repeated request | harmless, as a total | a repeated request | a repeated request |
| Attack | — | a raise beyond the credit | holds of a group that end apart | a join lost, made twice, or made to the wrong approval |
| Uses up approvals | one | none | one | one |

C1 leaves out what the manual describes, and needs credit for both holds for a while: with 30,000 held under a limit of 50,000, a second estimate for 30,000 is declined. C2 cannot ask the account whether there is credit. C3 follows the manual's words most closely, where the issuer matches all authorizations to the claim (2.9), and costs a walk over a group in every rule of settlement. C4 has the same result for the cardholder and keeps every later message at one slot.

**Recommended: C4.** In full:

- **Naming.** The request carries the request number of the first approval. An account's approvals are numbered, so no other account's can be named. The number has to be lower than the request's own, which `card.edge` can check from the record. A request that names itself or a higher number goes to the dead letters.
- **Amount.** 0 to `MAX_AMOUNT`. An authorization leg of 0 is accepted only when it is marked as extending.
- **The join** takes place in the step that confirms the extending request, when the named approval is `OPEN`, is an estimate and has the same merchant number, and when requested and added amounts together stay within `MAX_AMOUNT`. The bound keeps the total within what one reversal can name. Then the amount is added to the first approval and to its hold, and its term starts at this step.
- **Order.** The step first confirms and joins, for all approvals of the account, and then posts, releases and expires. An extension that arrives in the last window of the term is in time, as a clearing is. For streams without extensions the change of order has no effect, because the rules for one approval read no other.
- **What the approval stands at** is what was requested, plus what was added, less the reversed total. Parts, over-clearing and the release of the rest use this sum in place of the requested amount less the reversed total.
- **A declined extension** changes nothing. The first approval keeps its hold and its term.
- **Repeated.** A second copy of a leg finds its number decided and its slot filled, so it renews nothing. A new number is a new extension. There is no greatest number of them but the approvals an account can have.
- **Reordered.** Two extensions that change places give the same total; the term runs from the later step. One that arrives a window before its first approval finds nothing to extend (choice D).

**Worked cases.** The request of 30,000 is an estimate approved on 1 January at 09:30, the limit is 50,000. "Free" is the open-to-buy after the step.

| Case | C1: no extension, or a second estimate | C4 |
|---|---|---|
| **E1** Extended by 0 on 20 Jan. On 5 Feb the cardholder wants to buy for 40,000. The stay is claimed on 10 Feb | without the extension the hold ends 1 Feb; the purchase is **approved**, the claim is marked `AFTER_END`, and with both posted 70,000 are owed under a limit of 50,000 | the hold would last until 20 Feb; the purchase is **declined**, the claim has no mark, 30,000 are owed |
| **E2** 10,000 more on 20 Jan, 38,000 claimed against the first on 22 Jan | posted, `OVER_CLEARED`; the second hold of 10,000 stays until 20 Feb. Free: `50,000 − 38,000 − 10,000 = 2,000` | the first stands at 40,000; posted without a mark, the rest released. Free: `50,000 − 38,000 = 12,000` |
| **E4** Extended by 0 on 31 Jan 23:30, in the last window | — | joined at 1 Feb 00:00, and the hold ends 2 Mar 00:00. If the step expired first, the hold would be gone |
| **E6** A part of 12,000 on 4 Jan, extended by 0 on 20 Jan, a final part of 18,000 on 10 Feb | the rest of 18,000 is released on 1 Feb; the part is late | in time, no mark |
| **E7** 25,000 more on 20 Jan, with 20,000 free | declined | declined for lack of credit; the first hold ends 1 Feb as it would have |
| **E8** The claim of 38,000 names the *extending* request | — | posted in full on that slot, marked, while 40,000 stay held on the first. Free: `50,000 − 38,000 − 40,000 = −28,000` |

E8 is a merchant's mistake: the claim has to carry the identifiers of the first authorization (2.9). It is posted as every claim is, and the hold ends with its term.

### Choice D. What if there is nothing to extend?

The first approval may have expired, been cleared by a final part or reversed. It may have been declined, be a final request, belong to another merchant, or not have arrived. At intake nobody can tell, since the credit decision sees the account and not the approval. **The merchant has been told "approved" before the step finds out.**

**D1. The request stands by itself.** It becomes an estimate of its own, with a hold for its own amount and its own term, and a mark. One for 0 holds nothing and is finished, with the mark.

**D2. The ended approval is opened again** with the new amount.

**D3. It has no effect,** whatever was answered.

| Case | D1 | D2 | D3 |
|---|---|---|---|
| **E3** The term ended 1 Feb. 10,000 more on 2 Feb, 38,000 claimed against the first on 3 Feb | 10,000 held until 4 Mar. The claim is posted, late and over. Free: 2,000 until 4 Mar, then 12,000 | what the first stands at is unclear, 10,000 or 40,000. Free: 12,000 | nothing held, though 10,000 were approved. Free: 12,000 |
| **E5** A final part of 30,000 on 21 Jan, 10,000 more on 22 Jan | held until 22 Feb unless claimed under its own number | a closed approval opens again, against 2.10.1.1 | as E3 |
| **E9** 0 on 2 Feb, after the end | no hold, marked | a hold of 30,000 without a credit decision | no hold |
| **E10** 40,000 on 2 Feb, the full amount as 2.9 asks, and claimed under its own number | an approval like any other; no mark on the claim. Free after 38,000: 12,000 | 70,000 on one approval, or a rule to tell full from added | **the approved 40,000 are not held** |

D1 agrees with 2.8, where an ended authorization counts as zero, so that only the new amount is authorized. Its price is E3: a merchant that adds to a dead approval and claims against it ties up the added amount for a month. The same merchant does no harm by sending the full amount as 2.9 asks (E10). D2 breaks the rule that an ended approval stays ended, on which reversal and parts rest. D3 takes an answer back (K1).

**Recommended: D1.** The extension is judged once, by the step that confirms it, and never waits for a first approval that may still come. What was held for it is then the added amount, which together with the first approval's own hold is the right sum.

**Only an estimate can be extended.** Rule 2.9 speaks of preauthorizations only. An extension of a final request stands by itself.

**The merchant has to be the same.** Otherwise one merchant could keep another's hold alive. Both numbers are in the table, so the check costs a comparison. It is stricter than what a refund is held to, because a refund gives and an extension takes.

### Choice E. Is an extension for 0 tested against the credit?

The funds test asks whether the amount fits into what is free. 0 fits, unless less than 0 is free. That happens when a claim was posted above its approval, or late, or after stand-in.

**E-a. The test as it stands:** declined when the account is over its limit. **E-b. No funds test for 0.** The tests for route, open account and request limit stay in both.

| Case, limit 50,000 | E-a | E-b |
|---|---|---|
| **Z1** 30,000 held, 20,000 free, extended by 0 | approved | approved |
| **Z2** 30,000 held, 0 free | approved | approved |
| **Z3** 30,000 held, 25,000 posted, so −5,000 free; extended by 0 on 20 Jan. A purchase of 20,000 is tried on 2 Feb | extension **declined**. The hold ends 1 Feb, 25,000 are free, the purchase is approved. When all is claimed, 75,000 are owed | extension approved. −5,000 free, the purchase is declined. 55,000 are owed |
| **Z4** 10,000 more with 9,999 free | declined | declined |

An extension by 0 asks for no credit that has not been granted. In Z3, declining it frees the 30,000 for someone else while the hotel's claim still comes. The account ends further over its limit.

**Recommended: E-b.** No source was found. The manual does not forbid an issuer to decline.

### Choice F. Does an extending request use up a request of the account's limit?

**F-a. Yes,** like every `AUTH_DECIDE`. **F-b. No,** because the cardholder did nothing.

| Case, limit of 3 requests in the cycle | F-a | F-b |
|---|---|---|
| **L1** An estimate, an extension, a purchase | all within the limit | the same |
| **L2** An estimate, an extension, two purchases | the second purchase is refused, code 5 | approved |
| **L3** An estimate, two purchases, an extension by 0 | **the extension is refused**, and the hold ends with its first term | approved |
| **L4** An estimate that was reversed in full, then five requests of 1,000, all marked as extending it | two are approved, three refused | **all five are approved**, and each stands by itself |

L4 decides it. At intake a true extension cannot be told from a false one, so a limit that did not count them would be no limit. L3 is the price: a cardholder with a low limit can lose a hold. The operator that counts needs no change, and a repeated leg has no second effect, as today.

**Recommended: F-a.**

### Choice G. What does stand-in do with one?

**G-a. The network treats it as any late request,** within its own limits. **G-b. It declines every extending request.**

Under G-a an extension for 0 adds nothing to the network's sum and one to its count. The issuer hears of it by the advice, and the join takes place in the step that confirms the advised request. If the first term ends before the advice comes, the request stands by itself. If the advice never comes, nothing is extended and the request stays `PENDING`, as every unadvised one does. Under G-b the merchant is refused and has to try again.

| | G-a | G-b |
|---|---|---|
| First approval in its 10th day; extension by 0 answered by the network, advised two days later | joined, a new term from the advice | the hold ends with its first term |
| The same in its last day | the hold has ended when the advice comes; nothing is extended | the same |
| 25,000 more, above the network's greatest single amount of 20,000 | declined by that limit | declined |
| A sixth approval of the day | declined by the count | declined |

The manual makes no exception for extensions in rule 2.9 and gives none for stand-in in the rules read. **Recommended: G-a.** It costs two bounds: an `ADVICE` may carry 0, and the invariant that the network's sum is 0 exactly when its count is 0 holds in one direction only.

### Choice H. A final request is claimed for another amount. What then?

Rule 2.7 demands equality. Today a claim above the approval is posted in full and flagged `OVER_CLEARED`, one below it releases the rest without a flag, and several parts are allowed, as 2.10.1.1 has them for both kinds.

**H1. Nothing new.** **H2. A flag** on a final request whose claims do not add up to its amount. **H3. Refuse the excess.**

| Case, final request of 10,000 | H1 | H2 | H3 |
|---|---|---|---|
| **M1** Claimed 10,000 | no mark | no mark | posted |
| **M2** Claimed 12,000 | posted, `OVER_CLEARED` | the same and the flag | 10,000 posted, 2,000 lost |
| **M3** Claimed 9,000 | posted, no mark | the flag | posted |
| **M4** 1,000 reversed, then 9,000 claimed | posted, no mark | the flag, or a rule for reversals | posted |
| **M5** The mark says estimate, claimed 9,000 | posted, no mark | no mark | posted |

With the kind on the slot, the difference can be read from the table at any time: the mark, the requested amount, the reversed total and what is posted are all there. A flag would repeat it. What follows from a wrong amount is the issuer's right to charge back, which belongs to the network's side of disputes. H3 loses a claim, although 3.15.1 asks an issuer to accept even a late one where it can.

**Recommended: H1.**

### Choice I. Is a refund announced before it is cleared?

**I1. No.** A refund arrives cleared, as in `refunds.md`.

**I2. An announcement to the refund's own slot.** One leg, addressed to the REFUND slot. The step that ends its window marks the refund as pending when the account is open, and as refused when it is not. Nothing goes to egress.

**I3. A full request,** with an `AUTH_DECIDE` leg, an entry in the decision log and an approved leg in egress.

| | I1 | I2 | I3 |
|---|---|---|---|
| Records | none | one record kind | a mark on the authorization legs |
| Slot | none | in the REFUND slot, which has room | also a request number and an APPROVAL slot for each refund, and one of the 16 entries of a window |
| The cardholder can see a pending refund (2.13.2) | no | yes, in the table | yes |
| The merchant gets an answer | no | **no** | yes |
| Request limit | — | untouched | a refund would count, or need an exception |
| Attack | — | credit given too early; an announcement that never clears; a second one | the same |

**Recommended: I2.** In full: an announced refund changes no balance, no open-to-buy, no due test and no statement. It is pending for `REFUND_DAYS`, by default 5, counted and ended as a hold is. The clearing credits its own amount, whatever was announced, by the rules of `refunds.md`. **A refund that was never announced, was refused, or comes after the pending time is credited all the same.** So neither reading of the manual's contradiction is built in: a stream may announce each refund or none.

Credit limit 100,000, 60,000 posted, a refund of 20,000 announced on 5 January at 09:30:

| Case | Recommended | If the announcement freed credit |
|---|---|---|
| **R1** Cleared on 7 Jan | free: 40,000, from 7 Jan 60,000 | 60,000 from 5 Jan |
| **R2** Never cleared | free: 40,000 throughout; the pending mark ends 11 Jan 00:00 | 60,000 until 11 Jan, then 40,000. If 55,000 were spent meanwhile, −15,000 |
| **R3** Cleared for 18,000 | credited 18,000; free 58,000 | the same in the end |
| **R4** Cleared on 20 Jan, long after | credited; the slot shows that it had lapsed | the same |

And for the late fee. A statement of 60,000 asks for 2,500 by 24 January. Everything on it is returned, and nothing is paid. By the rules of `refunds.md` such a refund, once credited, leaves nothing to ask for:

| Case | Recommended | If the announcement counted in the due test |
|---|---|---|
| **R5** Announced 23 Jan, cleared 24 Jan | no fee | no fee |
| **R6** Announced 23 Jan, cleared 26 Jan | **fee 2,500** | no fee |
| **R7** Announced 23 Jan, never cleared | fee 2,500 | **no fee**, and the 60,000 are still owed |
| **R8** Not announced, cleared 26 Jan | fee 2,500 | fee 2,500 |

R6 is hard on a cardholder who did everything in time. R7 is why the announcement does not count: a promise that is not kept would have paid a bill. The manual speaks of money upon receipt (2.13.2), and `refunds.md` counts a refund from its clearing.

### Choice J. What else belongs here?

| Matter | Manual | Here | Could it be added? |
|---|---|---|---|
| Undefined authorization | 2.6: seven days; no longer allowed in any region | **out.** An unmarked request is final and has the same seven days | no reason |
| Deferred authorization: the sale took place before the request could be sent | 2.7: seven days, equal amount; 2.7.1: a declined one may be tried again every 24 hours for up to 13 days | **out as a kind.** No rule would treat it otherwise than a final request, and a further try is a new request | yes: one value of the mark. It matters once the reason of a claim without approval counts |
| Partial approval: the issuer approves less than was asked | 2.12: required for debit and prepaid cards. Credit cards are not in the list | **out.** The card year has credit cards only | yes: a response code, the approved amount in the answer, and egress that is no longer the leg as it came |
| Tip added after the approval, up to 30% in the United States | 3.3.1 | **out.** The claim is posted and carries `OVER_CLEARED`, which says "more than approved" and not "wrong" | yes, once the way the card was presented is on the approval |
| Fuel pump: a request for $1, on which the issuer may hold up to $175 | 4.10.1 | **out.** A hold is always the requested amount | yes: a hold amount apart from the request |
| Late claim | 3.15.1: to be accepted when it can be | **as built**: posted in full, flagged. With two terms the flag says more: 20 days are late for a final request and in time for an estimate | — |
| Preauthorization without time limit, for installments | 2.8, footnote | **out for good**, with installment plans | no |
| Many small purchases joined into one claim | 2.9.1, United States | **out** | not planned |
| Reversal of an announced refund | 2.11.1 | **out.** The announcement lapses after its days | yes: a bit and a record |

### Choice K. Can a running year change into this version?

This version adds no slot and gives no earlier byte a new meaning. Up to the first record that carries one of its marks, a run under it and one under the version before have the same table and outputs. That is what the change from version 4 to 5 rests on (`../rules/mid-year-rule-design.md` §9). The new terms differ from the old one only for marked requests, so an approval that is open at the change keeps its end.

**Recommended: a version for a whole run,** with the possibility stated. One defined change exists to prove the claim. A second would double the comparison and show nothing new about the engine.

## 4. Recommended First Slice

One rules version, made of A3, B1, C4, D1, E-b, F-a, G-a, H1 and I2. It stands on stand-in, reversal and parts, and merchant refunds. The announced refund shares no byte with the rest and can be split off if the text grows too large.

**What it needs, and what was found free for it.** Nothing here is taken; the numbers and places are for the design text.

| Need | Found free | Why there |
|---|---|---|
| A rules version | the next one | — |
| A record kind, `REFUND_ANNOUNCE` | 12 and up | — |
| Payload of `AUTH_DECIDE` and `AUTH_RECORD`: one byte for the kind (0 final, 1 estimate, 2 extending), two for the number of the first approval | three of `33..64` | behind what stand-in, the front of the path and tokens use |
| APPROVAL `legs`: a bit "estimate", also set on an extending request, and a bit "extending" | bits 6 and 7, the last two | written at intake by `card.issuer`, which owns no other free bit but one of byte `1` |
| On an extending request's own slot: the number of the first approval, two bytes at intake | none free. **`mcc` at `2..4` gives way on these slots** | the category is that of the first approval, and no rule reads it. `merchant` stays, for the comparison |
| On a first approval: `added_amount`, four bytes at settlement | APPROVAL `36..40` | the last free bytes that no area holds |
| A `state`, 6 `SERVED`: an extending request that is finished and holds nothing | 6 | — |
| A bit of `flags`, `UNMATCHED`: it found nothing to extend | bit 3 | — |
| REFUND slot: a bit of `legs`, the announced amount and time at intake; the second of the step and states for pending, refused and lapsed at settlement | `20..28`, `60..64`, and values of its `state` | the area of refunds left them unused |
| Response codes, AUTH, LEDGER and STATEMENT bytes, a run-time list, a mask, an operator | none needed | — |

If bits 6 and 7 are given to another area, an extension cannot be told from a request after a restart. If `36..40` is not to be had, the added amount has to be summed from the account's finished requests at each step that releases something, which costs a scan and no byte.

**Why no byte for the new start of the term.** `settled_s` of an open approval is the step that started its term. A join moves it. What is lost is the second of the first confirmation, for an approval that was extended; `request_s` still has the time of the request.

**Parameters.** `ESTIMATE_DAYS` and `REFUND_DAYS`, each `1 ..= 3,660`, stated in the manifest of this version, by default 30 and 5. `HOLD_DAYS` keeps its meaning for final requests. No order between them is asked for.

**Later messages to a finished extending request.** A clearing that names it is posted in full and marked `AFTER_END` and `OVER_CLEARED`, because nothing stands there. A reversal is kept and releases nothing. An extension that names it finds nothing to extend.

**Across a cycle close and a restart.** A join posts nothing, so it may fall before, in or after the step that cuts a statement, with the same result. The added amount, the new start of the term and the finished state of the request are written in one step and are committed together. After a kill they are all there, or the step runs again from the records.

**An extension that stands by itself** is an estimate like any other. It can be cleared, reversed and extended under its own number.

**Statement.** It shows nothing new. Holds have never been on it, an extension moves no money, and a pending refund is no credit yet (12 CFR 1026.7(b)(3) speaks of credits). The program that prints an account can show the pending refunds, which is what 2.13.2 asks for.

**Interest, minimum payment, late fee.** Untouched. A hold is owed by nobody.

**Generator.** The present categories have no hotel and no car hire. The version's own parameter sets add them, so that no earlier world changes. All figures are the card year's own and invented: 60 of 1,000 purchases are estimates; of these 200 of 1,000 are extended, half of them by 0; one in ten extensions comes in the last two days of the term; the claim comes 1 to 45 days after the request and is at most what the approval stands at. A merchant whose estimate has expired sends a new one for the whole amount, unmarked as an extension. Half of the refunds are announced. The generator counts extensions as requests before it writes anything, because each takes one of the account's approvals. Its sets have to run for more than 60 days: in the slice of 31 days only an estimate of the first day reaches its end, and no extended one does.

**Invariants that change or are added**

- *The hold* of an open approval is what it stands at less what is posted, with `added_amount` in the sum. Whatever compares with the requested amount less the reversed total compares with this sum (V8, V11, and VP2, VP3, VP4 and VP6 of reversal and parts).
- *Flags of an open approval.* An extending request that stands by itself is `OPEN` and marked `UNMATCHED`; until now an open approval had no flag (V8).
- *The end of a hold* is judged by the kind on the slot (V26, V29).
- *The term is renewed by a join and by nothing else* (V30). Between two barriers `settled_s` of an open approval changes only if a request that names it became `SERVED`, and it is then the greatest `settled_s` among these.
- `added_amount` is the sum of the requested amounts of the `SERVED` requests that name the approval and are not marked `UNMATCHED`. This needs one table and holds at every barrier.
- Each of these requests has the approval's merchant number, and the approval is an estimate.
- `SERVED` implies a received extending leg, an approval, and no hold. With `UNMATCHED` it implies an amount of 0.
- The bit "extending" implies the bit "estimate"; the number of the first approval is lower than the request's own.
- A pending refund changes no sum: the balance and open-to-buy are what they are without it.

**What is given up**

- A merchant is not told that its extension found nothing. It was approved for its own amount, and only the slot says that it stands by itself.
- A merchant that adds to an ended approval and claims against that one ties up the added amount for a term (E3).
- An extension moves the start of the term, and the slot no longer says when the approval was first confirmed.
- The category of an extending request is not kept.
- No limit on how often a hold is extended.
- No answer to the merchant that announces a refund.
- No check that a hotel sends estimates and a shop sends final amounts. A false mark buys a merchant 23 days more.
- Everything marked *out* in choice J.

### What the neighbours need, and what this area needs from them

- **Life of an approval, reversal and parts.** A step has to confirm all approvals of an account before it posts to, releases or expires any. "Stands at" is one sum in one place. The invariant that no open approval changes its `settled_s` has to be written so that a later version can widen it.
- **Request limit.** Nothing.
- **Stand-in.** An `ADVICE` of 0 has to be possible from this version on. If limits over several days are added, an extension for 0 uses a place in the count.
- **Interest.** Nothing.
- **Merchant refunds.** The free bytes of the REFUND slot, and that its `state` can take more values than "credited". A clearing has to credit a refund from every one of them. An announcement with the number of a refund that is credited already changes nothing.
- **Front of the path.** An extending request is sent without the card: the manual allows no chip data on it (2.9). It therefore brings no proof of presentation, and that area's rule for a request without proof has to let it pass on credit alone.
- **Tokens and virtual card numbers.** A single-use card is used up by its first approval. An extension of that approval would then be refused, and a hotel could not extend a stay paid with such a card. The area has to say so or make room for it; the danger of case L4 is the same.
- **Disputes and chargebacks.** The kind, the added amount, `OVER_CLEARED` and `AFTER_END` say together whether a claim was covered and in time, which is what the manual's chargeback for want of authorization asks (2.8). An `UNMATCHED` request explains why it was not.
- **Limits by entry method.** `mcc` must not be read from the slot of an extending request.

## 5. The Attack That Lands with It

| Edge | Cases |
|---|---|
| End of a term | a claim and an extension in the last window, in the first window after, and both in one; terms of 7 and 30 days that end in the same step; an approval extended in the step that would have ended it |
| Restart | killed after a commit that holds an extension received and not joined; between the join and the old end of the term; between the old end and the new one; the leg sent again after the restart |
| Repeat and order | the same leg in the same and in a later window; two extensions swapped; an extension before its first approval, in the same window with it, and with its two legs in different windows |
| Amount | 0; one cent above what is free; a total of exactly `MAX_AMOUNT` and one cent more; a reversal of the whole total; a reversal and an extension in one window |
| First approval | cleared by a final part one window before and in the same window; expired; reversed; declined; final; another merchant's; an extension that is finished; one that stands by itself |
| Address | the request's own number, a higher one, 0 on a request that is not extending, an unknown kind, a zero amount on an ordinary request: dead letters |
| Kind | the two legs disagree about the mark; a clearing exactly on the seventh and the thirtieth day |
| Limit and stand-in | L1 to L4; an extension on a late issuer, with the advice before and after the end of the first term, repeated and lost |
| Refund | R1 to R8; an announcement after the clearing, in its window, twice with different amounts, for an account that is not open; killed while a refund is pending |

It brings two failures that nothing before it has. **A step changes one approval because of another,** so a program that finds its work by the slots that legs have addressed must also change one that no leg has touched. And **a term can be renewed**: a hold that a restart renews once too often, or forgets to renew, shows weeks later and only as credit that is missing or free.

**How it could pass while the feature is wrong**

1. **No image holds an extension that waits.** In a well-formed stream every CHECKPOINT follows a TICK, whose step has just joined everything. *Prevention:* streams with a CHECKPOINT between an extension and the next TICK, a kill aimed there, and a floor that requires such a barrier among those compared.
2. **No extension comes at the edge.** If all come on the tenth day, a step that expires before it joins gives the same table. *Prevention:* a floor on extensions that are joined by the very step that would have ended the hold (E4).
3. **The long term is never reached.** In a short run every estimate is cleared or still open. *Prevention:* floors on holds that ended after 30 days, and on extended holds that ended.
4. **Nobody needs the credit.** Where every account has plenty, a hold that ends too soon changes no answer. *Prevention:* a floor on requests that were declined only because of a hold older than seven days (E1).

Planted defects to be caught: the short term used for an estimate after a restart; a repeated leg that renews; an extension by 0 that is dropped because its amount is 0; the added amount held twice, on both slots; a join that forgets `confirmed_holds`; a hold released to the requested amount and not to the raised one; an extension that reopens an expired approval; a reversal that renews; a declined extension that is joined; the merchant not compared; an announced refund that raises open-to-buy.

## 6. What Only Julian Can Decide

For a reader who does not know the project: the card year is a simulation of US credit card accounts with invented data, invented issuers and one set of rules. When a purchase is approved, its amount is *held*: the credit cannot be used for anything else until the merchant claims the money or the hold ends. Once an hour a *settlement step* posts the claims, and at midnight it ends the holds that are over their time. A claim that comes after that is still posted in full, and marked. Results are compared byte for byte between two independent programs while one of them is killed at random, so every case needs exactly one answer. Rules are added in numbered versions and an old version never changes. "Reversing later" therefore always means a new version, and what is named below is its extra cost.

"The manual" is the Transaction Processing Rules of one card network, edition of 9 June 2026, read in its own text.

1. **Does each request say whether its amount is an estimate or final, with a hold of 30 days for an estimate and seven for a final amount?** Recommended: yes.
   *Rests on:* rules 2.5.1, 2.7 and 2.8. *Reversing later:* cheap. Both numbers are settings; with both at seven the mark has little effect.
2. **Is a request that does not say so treated as final?** Recommended: yes.
   *Rests on:* a house rule, so that earlier results stay valid. The manual's own class for such requests also had seven days and has ended (2.6). *Reversing later:* cheap.
3. **Does the hold time go on being counted from the hourly step that records the approval, and not from the date on the message?** Recommended: yes.
   *Rests on:* worked cases S1 to S6. For every message that arrives in time, both ways end the hold at the same midnight, which is the end of the manual's 30th or seventh calendar day if the approval date counts as day zero. **The specialist should confirm that count.** The hold lasts longer than the manual allows only when the message itself was delayed. *Reversing later:* expensive. It would change the results of every version since the fourth.
4. **Can a merchant extend an estimate by a further request, for a zero amount or for an amount to be added?** Recommended: yes.
   *Rests on:* rule 2.9. The request is answered at once, like a purchase. *Reversing later:* moderate. The bytes would fall out of use.
5. **Does an approved extension start a new 30 days for the whole amount, the first one included?** Recommended: yes.
   *Rests on:* rule 2.9, which extends the period of the approved preauthorization, and 3.15.1, which counts from the latest approval. *Reversing later:* moderate. Two amounts with two ends would need more room.
6. **May a merchant extend the same hold as often as it likes?** Recommended: yes.
   *Rests on:* no limit was found in the rules read. *Reversing later:* cheap. A count can be taken from the table.
7. **Is an extension for a zero amount approved even when the account is over its credit limit?** Recommended: yes.
   *Rests on:* no source. The reason is case Z3: declining it frees credit that the merchant will still claim, and the account ends deeper over its limit. How issuers answer such a request is for the specialist. *Reversing later:* cheap in the layout; answers change.
8. **When an extension arrives and the first approval has already ended, is it kept as an approval of its own for its own amount?** Recommended: yes.
   *Rests on:* rule 2.8, by which the ended amount counts as zero, and the fact that the merchant has been told "approved". The price is case E3: credit can stay tied up for a month when the merchant claims under the old number. An issuer that can look at the old approval before it answers might decline instead. *Reversing later:* moderate.
9. **Can only an estimate be extended, and not a final request?** Recommended: yes.
   *Rests on:* rule 2.9, which speaks of preauthorizations. An extension of a final request is treated as in question 8. *Reversing later:* cheap.
10. **Does an extension count only when it comes from the merchant that got the first approval?** Recommended: yes.
    *Rests on:* "the same transaction" in rule 2.9; the comparison of merchant numbers is a house rule. A specialist may know honest cases in which the number differs, such as a hotel group. *Reversing later:* cheap.
11. **Does an extension use up one of the requests that an account may make in a month, where it has such a limit?** Recommended: yes.
    *Rests on:* case L4. When the request is answered, a true extension cannot be told from a false one, so a limit that ignored them could be walked around. The limit itself is an invention of the card year. *Reversing later:* cheap.
12. **When the issuer does not answer in time, may the network approve an extension in its place, within its usual limits?** Recommended: yes.
    *Rests on:* the manual names no exception in the rules read. *Reversing later:* cheap.
13. **When a final amount was approved and another is claimed, is it posted as claimed, with a mark only when it is more?** Recommended: yes.
    *Rests on:* rule 2.7 demands equality, and 3.15.1 wants claims accepted where possible. The difference can be read from the record, and what the issuer may do about it belongs to chargebacks. *Reversing later:* cheap.
14. **Can a merchant announce a refund before it sends the money, so that the account shows it as pending for five days?** Recommended: yes.
    *Rests on:* rules 2.8, 2.13.1 and 2.13.2. *Reversing later:* cheap. The bytes would fall out of use.
15. **Is it acceptable that the merchant gets no answer to such an announcement?** Recommended: yes, stated.
    *Rests on:* a house rule, and a departure: rule 2.13.2 has the issuer respond. An answer would change nothing here, because the money is credited in any case. *Reversing later:* moderate. An answer would have to go through the same door as purchases.
16. **Does an announced refund leave the available credit as it is until the money arrives?** Recommended: yes.
    *Rests on:* rule 2.13.2, which advises issuers not to release the funds before the clearing. *Reversing later:* cheap in the layout; answers change.
17. **Does an announced refund also not help the cardholder to avoid a late fee, until the money arrives?** Recommended: yes.
    *Rests on:* no source on fees. Cases R6 and R7: counting it would let a promise that is never kept pay a bill; not counting it charges a cardholder who returned the goods in time and whose merchant was slow. It follows the refund area's rule that a refund counts from its receipt. *Reversing later:* cheap in the layout, costly in results.
18. **Is a refund that nobody announced credited all the same?** Recommended: yes.
    *Rests on:* 12 CFR 1026.12(e)(2), which has the issuer credit a refund it receives and names no such condition. **The manual says two things**: rules 2.13.1 and 3.3.1 require the request in the United States, a table in 3.14.1 does not. The answer here is the same under both; which one holds is for the specialist. *Reversing later:* cheap.
19. **Are partial approvals left out, so that a request is approved in full or not at all?** Recommended: yes.
    *Rests on:* rule 2.12, which requires them for debit and prepaid cards and does not name credit cards. *Reversing later:* moderate. The answer would need an amount of its own.
20. **Is a tip added after the approval marked as "more than approved", although up to 30% is allowed in some cases?** Recommended: yes, stated.
    *Rests on:* rule 3.3.1 with its section for the United States. The claim is paid either way; only the mark is too strict. *Reversing later:* cheap, once the approval says how the card was presented.
21. **Is a fuel pump's request for one dollar held as one dollar, although an issuer may hold up to 175?** Recommended: yes, stated.
    *Rests on:* rule 4.10.1, which advises and does not require. *Reversing later:* moderate. A hold would need an amount apart from the request.
22. **Is a request sent after the sale, because the terminal was offline, treated like any final request?** Recommended: yes.
    *Rests on:* rules 2.7 and 2.8: the same seven days and the same demand for an equal amount. *Reversing later:* cheap. One more value of the mark.
23. **Does a simulated year follow this version from its first day, without a change into it half way?** Recommended: yes.
    *Rests on:* nothing outside the project. The change would be possible (choice K). *Reversing later:* cheap.

The first to put to a specialist are 7, 8, 17 and 10, for which no source decides, and then the day count in 3.
