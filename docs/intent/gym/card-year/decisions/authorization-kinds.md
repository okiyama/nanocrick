---
node: card-year
---

# Decision: Kinds of Authorization

**Status: draft for decision. Nothing described here is built, and no option is chosen until Julian chooses it.**

## 1. Context

A shop asks for the exact price and sends its claim within days. A hotel asks at check-in for what the stay may cost, may ask again when the guest stays longer, and claims weeks later. The card year treats both alike: every approval holds its amount for one term of seven days, `HOLD_DAYS`, and nothing extends it (`approval-life.md`). A hold for a long stay therefore ends while the guest is still there. The credit is free again, can be spent, and the hotel's claim comes on top.

This area gives an authorization request a kind. A request says whether its amount is an *estimate* or *final*, and each kind has a term. A further request can extend an estimate. The third kind of authorization that a merchant sends, a request for a refund, is weighed and left out (choice K).

Words are used as the leaves define them: *leg*, *intake*, *window*, *settlement step*, *approval*, *hold*, *open-to-buy*, *decision log* and *due test* in `../rules/rules-design.md` §1.1, *barrier* in its §7, *term* and *expire* in `../rules/approval-life-design.md` §2. *Part*, *final part*, *reversed total* and *rest* are those of reversal and clearing in parts (rules version 7), *advice* that of stand-in (6), and the REFUND slot that of merchant refunds. These three areas have texts or drafts and are not built. Seven more words are used here:

| Word | Meaning |
|---|---|
| Final request | A request for the amount that will be claimed |
| Estimate | A request for an amount that may still change. Network rules call it a preauthorization |
| Extending request | A further request for a purchase that has an approved estimate. Its amount is 0 or what is to be added |
| First approval | The approval that an extending request names |
| Purchase | A first approval and every request that extends it, directly or by naming another extending request |
| Join | Of an extending request: to add its amount to the first approval and start that approval's term again |
| Stand by itself | Of an approved extending request: to have a hold and a term of its own, because there is no open first approval to join |

**What published text says**

| Source | State | What it settles |
|---|---|---|
| Transaction Processing Rules (Mastercard), edition of 9 June 2026: rules 2.5 to 2.13.2, 3.3.1, 3.14, 3.14.1, 3.15, 3.15.1, 4.10.1, 4.10.2, and what the sections for the United States at the end of chapters 2 and 3 change in them | opened and read, in its own text | Below |
| Comment 55(b)(3)-4.iii, Supplement I to 12 CFR Part 1026 | opened and read | An example: a hotel obtains a hold of $1,000 at check-in and charges $1,100 at check-out. The transaction takes place on the day of the charge |
| Comment 56(b)(2)-1.ii, the same | opened and read | An example: a hold of $1 for fuel and a charge of $50. When the charge passes the credit limit, the issuer may pay it and may take no fee for that without the cardholder's consent |
| 12 CFR 1026.12(e)(2), comment 12(e)(2)-1 | opened and read | The issuer credits a refund within 3 business days of receiving the credit statement |
| The rest of 12 CFR Part 1026 with its supplement | searched for "hold" and "authorization", not read through | No length for a hold on credit, and no kinds of authorization |

All dates are of 2028, a leap year, and all times UTC. Amounts are cents.

The regulation's text is the eCFR issue of 2026-12-22 (`../card-year-design.md` §8). The registry there grades the manual as read in summary; the rules named here were read as text.

What the manual says, in substance:

- **Two kinds of request.** An acquirer is advised to mark a request as a preauthorization when the amount is an estimate, or when the purchase may still fall through, for example because the guest may pay another way or the goods may be out of stock (2.5.1). It is advised to mark it as final when the amount is final and no cancellation is expected (2.7).
- **Two periods.** 30 calendar days from the approval date for a preauthorization, seven for a final one. When the period has ended, the issuer has to release the hold "at the latest", so an earlier release breaks no rule and a later one does. The approved amount then counts as zero (2.8). The period is defined as the time in which the issuer cannot charge a claim back for want of an authorization.
- **Extending.** A merchant may send an additional preauthorization for the same transaction to extend the period of an approved preauthorization. For an amount of zero it extends the period and changes nothing else. For more it also raises the total by that amount. When the period has ended already, the new request has to be for the full amount (2.9). It carries the identifiers of the first request, and **the claim has to carry the same ones**, also after the period has ended. Presentment is counted from the *latest* approval date (3.15.1). No greatest number of extensions and no longest total time is named.
- **The duty to release.** When the claim arrives, the issuer has to match the first and every additional approved authorization to it by these identifiers. It then has to release whatever it holds for any of them above the amount of the claim (2.9, items 2 and 3). For lodging, cruises and car hire it may not hold more than the total authorized (3.3.1).
- **What a claim may be.** The amount presented for a final authorization has to equal the authorized amount (2.7). The claim of a hotel, cruise line or car hire firm may not exceed what was authorized, and the merchant may ask for more by a further request (3.3.1). In the United States a tip of up to 30% may be added after some card-present authorizations, and after card-not-present ones in restaurants. It may not be added after a final authorization (3.3.1, United States).
- **Late claims.** An issuer has to accept one when the account is in good standing, or when it can honour it otherwise (3.15.1).
- **Refunds.** A request for a refund is marked as final (2.13.1) and has a period of five calendar days (2.8). The issuer has to be able to answer it and is advised to approve it when the account is open (2.13.2). **The manual contradicts itself on whether the request is required.** Rule 2.13.1 says that a refund on the dual message system in the United States must be authorized online, since 1 October 2025, and 3.3.1 requires it for all transactions but a closed list. A table in 3.14.1 says that the refund of a chip purchase, or of a magnetic-stripe purchase on that system, may be completed without.

What the manual does not say: how an issuer answers an extending request whose first approval it cannot find or that has ended, whether a request for zero may be declined for lack of credit, whether a declined extension changes anything, and whose calendar the approval date follows. For one kind of United States *debit* transaction it does say that the approval before a declined extension stays valid, and its example counts the approval date as day zero: approved on 1 June with seven days, to be completed by 8 June (2.9, additional rules for the United States). Of the correction of a refund, for every card, it says that the settlement date "is counted as day zero" (2.13). The card year has no debit; these are the nearest texts.

## 2. Criteria

In the project's order; the first two are gates.

- **G1, no change to the engine** (inherited, `intake-and-settlement.md`).
- **G2, earlier rules versions keep every byte.** In particular the start of the term of rules version 4 does not move.
- **K1, no claim disappears, and no answer is taken back.** A merchant that was told "approved" has credit held for that amount, or a stated reason why not.
- **K1a, no hold stands beside the claim it was for.** Whatever the order of the messages, a claim uses up what is held for its purchase (2.9, item 3).
- **K2, an outcome can be checked from the table.** An invariant can judge at a barrier why a hold is still there, and why it has its size.
- **K3, an attack that can fail lands with it.**
- **K4, the thinnest complete slice first.** Complete means: both terms, and the extension with its misfits.
- **K5, state bounded by the run parameters.**
- **K6, room.** A record reaches one slot, an operator writes only bytes it owns, and few bytes are free.

**Room.** What the texts and drafts of the other planned areas leave:

| | Free for this area |
|---|---|
| Payload of the two authorization legs | `33..36` |
| APPROVAL `legs` | bits 6 and 7, the last two |
| APPROVAL `state`, `flags` | value 6; bit 3 |
| APPROVAL bytes `0..32`, written at intake by `card.issuer` | none |
| APPROVAL bytes `32..64` | `44..46`, and `46..48` beside it |

An operator writes only the bytes of its mask, and the masks hold for a slot of every kind. The engine checks it: it refuses a chain whose masks overlap (`crates/nanocrick-core/src/pipeline/mod.rs`) and can compare the slot before and after an operator (`exec.rs`). In `gym/card-year/src/ops/` the masks are `0..32` for `card.issuer`, `32..40` for `card.network` and `40..48` for `card.limit`, which is in the chain from version 5 on. So `44..48` can be written at intake by `card.limit` alone. Settlement may write any byte of any slot.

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

**Nobody checks the mark.** A shop that marks everything as an estimate holds its customers' credit 23 days longer. The manual only advises the marks, and the card year has no party that would object.

**Recommended: A3,** with `HOLD_DAYS`, 7, for final requests and a new run parameter `ESTIMATE_DAYS`, by default 30, for estimates. Both terms then have the manual as their source.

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

In P4 the 12,000 are posted and 18,000 stay held, so `50,000 − 12,000 − 18,000 = 20,000` are free, and 38,000 once the hold has ended. The other two, P9 and P13, change in the same way as P4.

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

A step that comes late does the same as a late message (S5), and so does a late advice (S4).

**An extension that was approved in time and is recorded too late.** One of 10,000 is approved on 31 January at 23:30, and its record arrives on 1 February at 00:10. The first hold ended at 00:00, up to 30 days earlier than the manual allows, and the claim is marked `AFTER_END` although the manual calls it in time. The same happens when the network approved it and its advice comes after the end. Released too early breaks no rule (2.8); the wrong mark is a need of the area of chargebacks (§4).

**Recommended: B1.** Version 4 does not move, and no second way to count is needed.

**Whose day.** The card year closes its days at 00:00 UTC. For payment transactions, which it does not have, rule 3.15.1 names the calendar of the network's site in St. Louis, on US Central time. For purchases no rule read names one.

| Final request, 7 days | UTC day: hold ends | Central day: would end | Difference |
|---|---|---|---|
| **T1** 1 Jan 17:00 UTC, 11:00 Central | 9 Jan 00:00 UTC | 9 Jan 06:00 UTC | 6 hours shorter |
| **T2** 2 Jan 01:00 UTC, 1 Jan 19:00 Central | 10 Jan 00:00 UTC | 9 Jan 06:00 UTC | 18 hours longer |

A second calendar would need day-closing steps of its own beside those of statements and due days. **Recommended: UTC, stated.**

### Choice C. What is an extending request, and what does it do to the first approval?

**C1. There is none.** The merchant sends a new estimate for the whole amount and reverses the old one. That is possible today.

**C2. A leg to the first approval,** like a reversal, with the new total.

**C3. A request with a number of its own, which keeps a hold of its own.** The two approvals are linked, and what is done to one has to be done to the group.

**C4. A request with a number of its own, which joins the first approval.** It is decided like any request. At settlement its amount moves to the first approval, whose term starts again. The extending request holds nothing and is finished.

| | C1 | C2 | C3 | C4 |
|---|---|---|---|---|
| Records | none | a record kind | payload bytes on the authorization legs | the same |
| Credit decision for the added amount | on the whole amount again, while the old hold is still there | **none at intake**: the leg reaches the approval's slot and not the account's. The merchant gets no answer | at once | at once |
| Slot | none | the raised total | a link in both directions, or a search | a link on the one; the amount moves into `request_amount` of the other |
| Where a part or a reversal goes | the new one | the approval | any of the group: a part of 35,000 against 30,000 and 10,000 has to be spread | the first approval, as 2.11 asks for reversals |
| A repeat | a repeated request | harmless, as a total | a repeated request | a repeated request |
| Attack | — | a raise beyond the credit | holds of a group that end apart | a join lost, made twice, or made to the wrong approval |
| Uses up approvals | one | none | one | one |

C1 leaves out what the manual describes, and needs credit for both holds for a while: with 30,000 held under a limit of 50,000, a second estimate for 30,000 is declined. C2 cannot ask the account whether there is credit. C3 follows the manual's words most closely, where the issuer matches all authorizations to the claim (2.9), and costs a walk over a group in every rule of settlement. C4 has the same result for the cardholder and keeps every later message at one slot, for as long as the first approval is open. What happens after that is choice D.

**Recommended: C4.** In full:

- **Naming.** The request carries the request number of the first approval. An account's approvals are numbered, so no other account's can be named. The number has to be lower than the request's own, which `card.edge` can check from the record. A request that names itself or a higher number goes to the dead letters. One that names an extending request extends that one's first approval; the numbers fall along the way, so it ends.
- **Amount.** 0 to `MAX_AMOUNT`. An authorization leg of 0 is accepted only when it is marked as extending.
- **The join** takes place in the step that confirms the extending request, when the first approval is `OPEN` and what it stands at and the added amount together are at most `MAX_AMOUNT`, the most that one reversal can name. The amount moves to the first approval and its hold. If that is an estimate, its term starts at this step.
- **A final first approval** is raised in the same way and keeps its term: rule 2.9 lets only a preauthorization be extended. An extension for 0 of a final request does nothing.
- **Order.** The step first confirms and joins, for all approvals of the account, and then posts, releases and expires. An extension that arrives in the last window of the term is in time, as a clearing is. For streams without extensions this order gives the same table, because the rules for one approval read no other.
- **A declined extension** changes nothing. The first approval keeps its hold and its term.
- **Repeated.** A second copy of a leg finds its number decided and its slot filled, so it renews nothing. A new number is a new extension (choice E).
- **Reordered.** Two extensions that change places give the same total. One whose first approval is not recorded yet stands by itself until it is, and then joins; the term counts from the later of the two.

**Where the added amount is kept.**

| | A field `added_amount` | **`request_amount` of the first approval is raised** |
|---|---|---|
| Bytes | four of APPROVAL; none are free | none |
| Rules of reversal and parts | each gets a new sum | unchanged: what an approval stands at is `request_amount` less the reversed total |
| Given up | — | the slot no longer shows what was first asked. That is in the ingress and, for an approved request, in egress |

The second holds against version 7's text. A `REVERSAL` names the *total* reversed so far, and that total is taken from the raised amount:

| Case | Stands at | Held |
|---|---|---|
| 30,000; 5,000 reversed on 4 Jan | 25,000 | 25,000 |
| 10,000 added on 6 Jan | 40,000 − 5,000 = 35,000 | 35,000 |
| A reversal to a total of 12,000 on 8 Jan | 28,000 | 28,000 |
| A reversal to a total of 40,000 on 10 Jan | 0 | 0, `REVERSED` |
| 12,000 claimed as a part on 4 Jan, 10,000 added on 20 Jan | 40,000 | 28,000 |

A repeated `AUTH_RECORD` cannot undo the raise, since the issuer writes the amount only into a slot without bit 0 of `legs`. The comparison behind `recon_breaks` reads the amounts of the closing window before anything joins. **Recommended: raise `request_amount`.** The amount leaves the extending request's own slot, whose `request_amount` becomes 0, so that the sum over a purchase stays what was approved.

**Where the number of the first approval is kept.**

| | Place | Written by | Cost |
|---|---|---|---|
| **N-a** | APPROVAL `44..46` | `card.limit`, at the record leg | inside its mask, so no mask and no chain changes. The operator today leaves every slot but AUTH alone (`NC-GYM-CARD-ENGINE-OPS-063`, `-064`); from this version on it does one thing more. It sees its own bytes only, not bit 0 of `legs` |
| N-b | `mcc` | `card.issuer` | the page of a complete statement prints the category and would print a number |
| N-c | nowhere: the latest open estimate of the same merchant | — | no byte, and wrong for a guest with two rooms: the claim for one room then ends the hold for the other |
| N-d | a wider mask for `card.issuer` | — | another chain in every version, against G2 |

**Recommended: N-a.** The field holds the number plus one, and is written only while it is 0. So a second record with another number changes nothing. A second record that is marked although the first was not leaves a number on a slot without the mark. Nothing reads it there, and the text has to say so.

**Worked cases.** The request of 30,000 is an estimate approved on 1 January at 09:30, the limit is 50,000. "Free" is the open-to-buy after the step.

| Case | C1: no extension, or a second estimate | C4 |
|---|---|---|
| **X1** Extended by 0 on 20 Jan. On 5 Feb the cardholder wants to buy for 40,000. The stay is claimed on 10 Feb | without the extension the hold ends 1 Feb; the purchase is **approved**, the claim is late, and with both posted 70,000 are owed under a limit of 50,000 | the hold would last until 20 Feb; the purchase is **declined**, the claim has no mark, 30,000 are owed |
| **X2** 10,000 more on 20 Jan, 38,000 claimed against the first on 22 Jan | posted, `OVER_CLEARED`; the second hold of 10,000 stays until 20 Feb. Free: `50,000 − 38,000 − 10,000 = 2,000` | the first stands at 40,000; posted without a mark, the rest released. Free: `50,000 − 38,000 = 12,000` |
| **X3** Extended by 0 on 31 Jan 23:30, in the last window | — | joined at 1 Feb 00:00, and the hold ends 2 Mar 00:00. If the step expired first, the hold would be gone |
| **X4** A part of 12,000 on 4 Jan, extended by 0 on 20 Jan, a final part of 18,000 on 10 Feb | the rest of 18,000 is released on 1 Feb; the part is late | in time, no mark |
| **X5** 25,000 more on 20 Jan, with 20,000 free | declined | declined for lack of credit; the first hold ends 1 Feb as it would have |

### Choice D. What if there is no open approval to join, and where does the claim go?

The first approval may have expired, been cleared or reversed. It may have been declined, or its record may not have arrived. Or the two amounts together would pass `MAX_AMOUNT`. At intake nobody can tell, since the credit decision sees the account and not the approval. **The merchant has been told "approved" before the step finds out.**

The hard case is the merchant that does what the manual says. Its estimate of 30,000 has ended. It asks for the full 40,000, gets them, and claims 38,000 under the *first* number, as rule 2.9 has it. If the two approvals know nothing of each other, 38,000 are posted and 40,000 stay held for the rest of 30 days. Under a limit of 50,000 the cardholder then has **28,000 less than nothing**, and every purchase is declined for a month.

**D1. The extension stands by itself,** and nothing else.

**D2. The ended approval is opened again.**

**D3. The extension has no effect,** whatever was answered.

**D4. It stands by itself, and is released at the midnight after a final part under the first number,** if that part came after it.

**D5. It stands by itself, and the numbers of a purchase settle with each other.** What is claimed or reversed under one number, and is not covered there, is taken from what is held under another.

D2 gives the right credit in most cases, but it brings an ended approval back, on which reversal and parts rest, and it cannot serve a first approval whose record is missing. D3 takes an answer back (K1). D4 needs little, and leaves three gaps: a claim in parts that releases nothing until the last one (W3), a claim that overtakes the extension's record (W7), and a cancellation (W9).

**Recommended: D5.** The rules, applied by each step after confirmations and joins:

1. **Stand.** An approved extension that could not join keeps a hold for its own amount and a term of 30 days of its own. One for 0 holds nothing and is finished.
2. **Settle.** Where more has been claimed and reversed under one number of a purchase than is approved for it, the difference is taken from the open holds under its other numbers, the lowest number first. The approved amount moves with it, in `request_amount`.
3. **Close.** When a final part has been posted under any number of the purchase, all its holds end. An extension confirmed later holds nothing. This follows 2.10.1.1, by which the authorization is closed after the final part.
4. **A claim under a number without a record** closes the purchase too, also when the part is not final, because the record that may still come would overwrite the account that rule 2 keeps.

For rule 2 the slot has to say what is approved *now*. So the `request_amount` of an estimate that expires becomes what was claimed and reversed under it, in the words of 2.8 "deemed to be zero" for the rest, and that of a declined estimate becomes 0. A final first approval that has ended or was declined is treated so when an extension begins to stand, and counts as an estimate from then on; if a claim came after its end already, all that was claimed under it counts as uncovered. An unmarked request that nothing extends keeps every byte.

A claim that another number covers in full is not late, and carries no `AFTER_END`.

**Worked cases.** Limit 50,000, except in W6. The first request is an estimate of 30,000 of 1 January 09:30 unless the case says otherwise; without an extension its hold ends on 1 February at 00:00. Each cell gives *held / posted / free* after the step.

| Case | After the extension | After the claim or reversal | Free under D1 |
|---|---|---|---|
| **W1** After the end: full 40,000 on 2 Feb, 38,000 claimed under the first number on 3 Feb | 40,000 / 0 / 10,000 | 0 / 38,000 / **12,000** | **−28,000** until 4 Mar |
| **W2** After the end, only 10,000 more; the same claim | 10,000 / 0 / 40,000 | 0 / 38,000 / 12,000, late and over | 2,000 until 4 Mar |
| **W3** As W1, claimed in parts: 10,000 on 3 Feb, a final 28,000 on 5 Feb | 40,000 / 0 / 10,000 | 30,000 / 10,000 / 10,000, then 0 / 38,000 / 12,000 | 0, then −28,000 |
| **W4** As W1, claimed under the new number | 40,000 / 0 / 10,000 | 0 / 38,000 / 12,000 | 12,000 |
| **W5** Before its first approval: request on 20 Jan 09:30, its record at 12:30; 10,000 more at 10:20; 38,000 claimed on 22 Jan | 11:00: 10,000 / 0 / 40,000. 13:00, joined: 40,000 / 0 / 10,000 | 0 / 38,000 / 12,000 | 2,000 until 20 Feb |
| **W6** Repeated under a new number, limit 100,000: 40,000 twice on 2 Feb, 38,000 claimed under the first | 40,000 / 0 / 60,000, then 80,000 / 0 / 20,000 | 0 / 38,000 / 62,000 | −18,000 until 4 Mar |
| **W6a** The same with the limit of 50,000 | 40,000 / 0 / 10,000; the second is declined | 0 / 38,000 / 12,000 | −28,000 |
| **W6b** Repeated as a copy of the same leg | 40,000 / 0 / 10,000 after both | as W1 | as W1 |
| **W7** As W1, but the record of the extension comes on 3 Feb 14:20, after the claim | claim first: 0 / 38,000 / 12,000 | then the extension: 0 / 38,000 / 12,000 | −28,000 until 5 Mar |
| **W7a** The same with a part of 10,000 that is not final | 0 / 10,000 / 40,000 | then the extension: 30,000 / 10,000 / 10,000 | 0 |
| **W8** After a final part of 30,000 on 21 Jan: 10,000 more on 22 Jan | 0 / 30,000 / 20,000 before | 0 / 30,000 / 20,000 after | 10,000 until 22 Feb |
| **W9** As W1, but cancelled: a reversal of 40,000 under the first number on 3 Feb | 40,000 / 0 / 10,000 | 0 / 0 / 50,000 | 10,000 until 4 Mar |
| **W10** A reversal of 40,000 on 20 Jan overtakes the record of 10,000 more | 0 / 0 / 50,000 | then the extension: 0 / 0 / 50,000 | 40,000 until 20 Feb |
| **W11** Joined on 20 Jan, but claimed under the extension's own number | 40,000 / 0 / 10,000 | 0 / 38,000 / 12,000 | −28,000 until 20 Feb |
| **W12** A *final* request of 30,000, 10,000 more on 3 Jan, 40,000 claimed on 5 Jan | 40,000 / 0 / 10,000 | 0 / 40,000 / 10,000 | 0 |
| **W13** The first request declined, the extension of 40,000 on 2 Jan approved, 38,000 claimed under the first | 40,000 / 0 / 10,000 | 0 / 38,000 / 12,000, `NO_APPROVAL` | −28,000 |
| **W14** As W1, never claimed | 40,000 / 0 / 10,000 | 4 Mar 00:00: 0 / 0 / 50,000 | the same |
| **W15** An extension by 0 on 2 Feb, after the end | 0 / 0 / 50,000 | — | the same |

**What it costs.** Settlement has to find the requests of a purchase, a look through the account's approvals where it has extensions. An approval changes because of a leg sent to another. The slot of a first approval no longer shows what was asked, and an expired estimate not even what was approved, so a late claim on one always carries `OVER_CLEARED` as well.

**What it does not close.** A claim under an extension's *own* number that arrives before the record of that extension: the slot does not say yet whose extension it is. Until the record comes the hold and the claim stand side by side (38,000 posted beside 30,000, free −18,000), and the step that receives it puts it right. If it never comes, the first hold ends with its term. And a cancellation of a first request whose record never arrives does not end an extension that waits for it; nothing is posted then, and that hold ends with its own term.

**W8 and W15: approved, and nothing held.** The merchant cannot be told, because the answer goes out before the slot is seen. The slot says it with a flag, `UNMATCHED`. In W8 the manual has the purchase closed, and a hold could never be claimed under the first number; in W15 the full amount would have been needed (2.9).

**The merchant is not compared.** Rule 2.9 matches by identifiers, and a clearing or a reversal is not compared by merchant either.

| Case | Numbers must agree | Not compared |
|---|---|---|
| **O1** A hotel group sends 10,000 more under another merchant number, and claims 38,000 under the first | the extension cannot join and is no part of the purchase: 10,000 stay held beside the claim, free 2,000 | joined; free 12,000 |
| **O2** Another merchant names the approval by mistake, 10,000, and claims it under its own number | two holds, two claims, right | its amount joins the wrong purchase. Its claim is posted in full, and if it is final the first merchant's hold ends with it. That merchant's claim is posted too, and marked |
| **O3** Another merchant extends by 0 | no effect | the hold lasts up to 30 days longer |

**Recommended: not compared.** O1 leaves the cardholder with less credit for a month, O2 loses nobody's money but costs the first merchant its cover, and O3 is bounded by choice E.

### Choice E. How long can a hold be renewed?

An extension by 0 every 29 days holds 30,000 all year. No credit check stops it, because it asks for no credit (choice F), and the cardholder has nothing to dispute, because nothing is posted. The manual names no greatest number and no longest time. What it has are duties of the merchant's side: the cardholder's consent to an estimate (3.3.1), a reversal within 24 hours of a cancellation (2.11.1), the record within three business days of the sale (3.15). And it lets an issuer decline, which the card year's issuer cannot do here: the approval is not in sight when it answers. Any limit is therefore applied by settlement, after "approved".

**E-a. None, stated.**

**E-b. A greatest number of renewals,** two for example. It needs no byte: the finished extending requests of a purchase can be counted. The next one adds its amount and renews nothing.

**E-c. A longest total time.** An extension does not move the end of a hold beyond so many days after the step that first confirmed it. It needs the day of that step, two bytes of the first approval.

**E-d. Past the limit, the extension stands by itself or is refused late.**

| Case, limit 50,000 | E-a | E-b, two renewals | E-c, 90 days |
|---|---|---|---|
| **N1** 30,000 on 1 Jan; extended by 0 on 30 Jan, 28 Feb, 28 Mar and so on, never claimed | 20,000 free on 31 Dec, still held | ends 30 Mar 00:00 | ends 1 Apr 00:00 |
| **N2** A stay that grows: 2,000 more on each of 3, 4 and 5 Jan, 0 more on 25 Jan, claimed 10 Feb | in time | the third and fourth renew nothing: the hold ends 4 Feb, the claim is late | in time; the hold would end 25 Feb |
| **N3** As N1, with 5,000 more on 22 Mar | held | 35,000 held, ends 30 Mar | 35,000 held, ends 1 Apr |
| **N4** As N1; on 1 Apr the cardholder buys for 25,000; on 2 Apr the merchant asks for the full 30,000 anew | purchase declined, 20,000 free | purchase approved, new request declined | the same |

E-d adds nothing to E-b and E-c. An extension by 0 has nothing to stand with. One for 5,000 that stood by itself would keep 5,000 beside a hold of 30,000 that ends, and one refused after "approved" takes back credit that was checked (K1).

**Recommended: E-c, with a run parameter `ESTIMATE_LIFE_DAYS`, by default 90,** three whole periods. E-b punishes the hotel that raises often (N2). After the 90 days the merchant can still ask for the full amount anew. That request asks for credit, so it can be declined, and the cardholder has the credit in between (N4). **The number is the card year's own.** The price: a merchant whose extension was approved within the 90 days can get less than the manual's 30 days for it. The issuer may release earlier (2.8), but a claim in that gap is marked `AFTER_END` and would be in time by 3.15.1.

### Choice F. Is an extension for 0 tested against the credit?

The funds test asks whether the amount fits into what is free. 0 fits, unless less than 0 is free. That happens when a claim was posted above its approval, or late, or after stand-in.

**F-a. The test as it stands:** declined when the account is over its limit. **F-b. No funds test for 0.** The tests for route, open account and request limit stay in both.

| Case, limit 50,000 | F-a | F-b |
|---|---|---|
| **Z1** 30,000 held, 20,000 free, extended by 0 | approved | approved |
| **Z2** 30,000 held, 0 free | approved | approved |
| **Z3** 30,000 held, 25,000 posted, so −5,000 free; extended by 0 on 20 Jan. A purchase of 20,000 is tried on 2 Feb | extension **declined**. The hold ends 1 Feb, 25,000 are free, the purchase is approved. When all is claimed, 75,000 are owed | extension approved. −5,000 free, the purchase is declined. 55,000 are owed |
| **Z4** 10,000 more with 9,999 free | declined | declined |

An extension by 0 asks for no credit that has not been granted. In Z3, declining it frees the 30,000 for someone else while the hotel's claim still comes. The account ends further over its limit.

**Recommended: F-b.** No source decides it. The nearest text is the account status inquiry, another request for 0, which has to be approved when the account is open (2.2). The manual does not forbid an issuer to decline an extension.

### Choice G. Does an extending request use up a request of the account's limit?

**G-a. Yes,** like every `AUTH_DECIDE`. **G-b. No,** because the cardholder did nothing.

| Case, limit of 3 requests in the cycle | G-a | G-b |
|---|---|---|
| **L1** An estimate, an extension, a purchase | all within the limit | the same |
| **L2** An estimate, an extension, two purchases | the second purchase is refused, code 5 | approved |
| **L3** An estimate, two purchases, an extension by 0 | **the extension is refused**, and the hold ends with its first term | approved |
| **L4** An estimate that was reversed in full, then five requests of 1,000, all marked as extending it | two are approved, three refused | **all five are approved**, and each is held |

L4 decides it. At intake a true extension cannot be told from a false one, so a limit that did not count them would be no limit. L3 is the price: a cardholder with a low limit can lose a hold. The operator that counts needs no change, and a repeated leg has no second effect, as today.

**Recommended: G-a.**

### Choice H. May a purchase made with a single-use virtual card be extended?

By the draft for tokens a single-use number ends with its first approval. An extension carries the same number and would be the second.

**H-a. No.** It is declined as used up. **H-b. Yes,** any request marked as extending passes. **H-c. For 0 only.**

| Case | H-a | H-b | H-c |
|---|---|---|---|
| **U1** A stay of 30,000, extended by 0 on 20 Jan, claimed 10 Feb | declined; the hold ends 1 Feb, the claim is late | in time | in time |
| **U2** 10,000 more on 20 Jan, 40,000 claimed on 22 Jan | declined; posted, over by 10,000 | covered | as H-a |
| **U3** A stolen number: 20,000 at another shop, marked as extending the stay | declined | **approved** | declined |

U3 is L4 again: at intake a true extension cannot be told from a false one. One for 0 gives a thief nothing but a longer hold, which choice E bounds. **Recommended: H-c.** The number is not used up a second time, because nothing is spent.

### Choice I. What does stand-in do with one?

The network treats it as any late request, within its own limits, since it knows no kinds; declining every extending request would need a rule that no source asks for. An extension for 0 adds nothing to the network's sum and one to its count. The issuer hears of it by the advice, and it joins in the step that confirms the advised request. If the first term ends before that, choice D applies. If the advice never comes, nothing is extended and the request stays `PENDING`, as every unadvised one does. When the *first* approval is the one that waits for its advice, the extension stands by itself until then: 10,000 held on 3 January, 40,000 from the advice on 6 January.

It costs two bounds: an `ADVICE` may carry 0, and the invariant that the network's sum is 0 exactly when its count is 0 holds in one direction only.

### Choice J. A final request is claimed for another amount. What then?

Rule 2.7 demands equality. Today a claim above the approval is posted in full and flagged `OVER_CLEARED`, one below it releases the rest without a flag, and several parts are allowed, as 2.10.1.1 has them for both kinds.

**J1. Nothing new.** **J2. A flag** on a final request whose claims do not add up to its amount. **J3. Refuse the excess.**

| Case, final request of 10,000 | J1 | J2 | J3 |
|---|---|---|---|
| **M1** Claimed 10,000 | no mark | no mark | posted |
| **M2** Claimed 12,000 | posted, `OVER_CLEARED` | the same and the flag | 10,000 posted, 2,000 lost |
| **M3** Claimed 9,000 | posted, no mark | the flag | posted |
| **M4** 1,000 reversed, then 9,000 claimed | posted, no mark | the flag, or a rule for reversals | posted |
| **M5** The mark says estimate, claimed 9,000 | posted, no mark | no mark | posted |

With the kind on the slot, the difference can be read from the table at any time: the mark, the requested amount, the reversed total and what is posted are all there. A flag would repeat it. What follows from a wrong amount is the issuer's right to charge back, which belongs to the network's side of disputes. J3 loses a claim, although 3.15.1 asks an issuer to accept even a late one where it can.

**Recommended: J1.** It follows from the rule that no claim is lost.

### Choice K. Is a refund announced before it is cleared?

A merchant can ask the issuer to accept a refund before it sends the money, and the cardholder sees a pending refund (2.13.2).

**K-a. No, stated.** A refund arrives cleared, as in `refunds.md`. **K-b. An announcement** to the refund's own slot, without an answer. **K-c. A full request** with an answer.

**Recommended: K-a.** The reasons:

- **It moves no money.** The manual advises the issuer not to release the money before the clearing (2.13.2). Balance, open-to-buy, statement, minimum payment and late fee would be the same with and without it.
- **It proves nothing new.** A mark that ends after five days is an expiry, and a refund that is late, repeated or overtaken is attacked by the area of refunds. The one mistake it could add, credit given too early, exists only because of it.
- **It can lose a refund.** It uses one of the account's places for refunds, and a refund beyond the last place is not credited (`refunds.md`). An announcement that is never cleared takes a place from money that comes.
- **K-b meets the smaller half of the manual,** which wants an *answer* (2.13.2). K-c would send refunds through the door of purchases, with a request number, a log entry and an approval slot each.

**A refund is accepted and credited in full with or without an authorization.** This is said because the manual says two things: rule 2.13.1 requires the online authorization in the United States and 3.3.1 agrees with it, while the table in 3.14.1 lets the refund of a card-present purchase do without. Two places stand against one, and 2.13.1 has the later date. The card year does not have to choose, since 12 CFR 1026.12(e)(2) has the issuer credit a refund it receives and names no such condition.

It could be added later: a record kind, bytes of the refund slot, and places counted for announcements.

### Choice L. What else belongs here?

| Matter | Manual | Here | Could it be added? |
|---|---|---|---|
| Undefined authorization | 2.6: seven days; no longer allowed in any region | **out.** An unmarked request is final and has the same seven days | no reason |
| Deferred authorization: the sale took place before the request could be sent | 2.7: seven days, equal amount; 2.7.1: a declined one may be tried again every 24 hours for up to 13 days | **out as a kind.** No rule would treat it otherwise than a final request, and a further try is a new request | yes: one value of the mark. It matters once the reason of a claim without approval counts |
| Partial approval: the issuer approves less than was asked | 2.12: required for debit and prepaid cards. Credit cards are not in the list | **out.** The card year has credit cards only | yes: a response code, the approved amount in the answer, and egress that is no longer the leg as it came |
| Tip added after the approval, up to 30% in the United States | 3.3.1 | **out.** The claim is posted and carries `OVER_CLEARED`, which says "more than approved" and not "wrong" | yes, once the way the card was presented is on the approval. A tip above the 30% needs a further request (3.3.1), which is an extension |
| Fuel pump: a request for $1, on which the issuer may hold up to $175 | 4.10.1 | **out.** A hold is always the requested amount | yes: a hold amount apart from the request |
| Late claim | 3.15.1: to be accepted when it can be | **as built**: posted in full, flagged. With two terms the flag says more: 20 days are late for a final request and in time for an estimate | — |
| Preauthorization without time limit, for installments | 2.8, footnote | **out for good**, with installment plans | no |
| Many small purchases joined into one claim | 2.9.1, United States | **out** | not planned |

### Choice M. Can a running year change into this version?

This version adds no slot, and it gives an earlier byte another meaning only on marked requests and what they extend. Up to the first record that carries one of its marks, a run under it and one under the version before have the same table and outputs. That is what the change from version 4 to 5 rests on (`../rules/mid-year-rule-design.md` §9). The new terms differ from the old one only for marked requests, so an approval that is open at the change keeps its end.

**Recommended: a version for a whole run,** with the possibility stated. One defined change exists to prove the claim. A second would double the comparison and show nothing new about the engine.

## 4. Recommended First Slice

One rules version, made of A3, B1, C4, D5, E-c, F-b, G-a, H-c, J1, K-a and stand-in as it is. It stands on stand-in, reversal and parts, and tokens.

**What it needs.** Nothing here is taken; the numbers and places are for the design text.

| Need | Place | Why there |
|---|---|---|
| A rules version | the next one when it lands | — |
| Payload of `AUTH_DECIDE` and `AUTH_RECORD`: one byte for the kind (0 final, 1 estimate, 2 extending), two for the number of the first approval | `33..36` | — |
| APPROVAL `legs`: a bit "estimate", also set on an extending request, and a bit "extending" | bits 6 and 7, the last two | written at intake by `card.issuer`; settlement sets "estimate" on an ended or declined final approval that an extension names (choice D) |
| On an extending request's own slot: the number of the first approval, plus one | `44..46` | written at intake by `card.limit` (choice C) |
| On a first approval: the day at whose end the step that first confirmed it lies, written at its first join, else 0 | `46..48` | written by settlement; for the longest total time (choice E) |
| A `state` `SERVED`: an extending request that is finished, or a first approval whose purchase was claimed under another number | 6 | — |
| A bit of `flags`, `UNMATCHED`: approved, and nothing was held or extended for it | bit 3 | the merchant's stated reason (K1) |
| Record kind, response code, slot kind, AUTH, LEDGER, STATEMENT and REFUND bytes, a mask, an operator | none | — |

If `46..48` is not to be had, choice E falls back to E-b, which counts and needs no byte.

**Why no byte for the new start of the term.** `settled_s` of an open approval is the step that started its term. A join moves it.

**Parameters.** `ESTIMATE_DAYS`, by default 30, and `ESTIMATE_LIFE_DAYS`, by default 90, each `1 ..= 3,660`, stated in the manifest of this version. `HOLD_DAYS` keeps its meaning for final requests. No order between them is asked for. An extended hold ends at the first day-closing step at which either its term or its longest time is over.

**The step,** for each account: close the window; confirm; join or stand; post; settle and close each purchase (choice D); release; set the marks; expire.

**An extending request** carries the presentation "card on file", as the manual has it (2.9), and no proof of the card.

**Across a cycle close and a restart.** A join posts nothing, so it may fall before, in or after the step that cuts a statement, with the same result. The amount that moved, the new start of the term and the finished state of the request are written in one step and are committed together. After a kill they are all there, or the step runs again from the records.

**Parts.** The 32 parts of a clearing are one budget for the whole extended purchase. All sums keep their bounds.

**Statement.** It shows nothing new. Holds have never been on it, and an extension moves no money.

**Interest, minimum payment, late fee.** Untouched. A hold is owed by nobody.

**Generator.** The present categories have no hotel and no car hire. The version's own parameter sets add them, so that no earlier world changes. All figures are the card year's own and invented: 60 of 1,000 purchases are estimates; of these 200 of 1,000 are extended, half of them by 0; one in ten extensions comes in the last two days of the term. The claim comes 1 to 45 days after the request. Most claims are at most what is approved. **Claims for another amount are ordinary traffic:** of 1,000 final requests 30 are claimed below and 10 above their amount, and of 1,000 estimates 700 below and 20 above. A merchant whose estimate has ended extends it for the full amount and claims under the first number, as the manual has it; one in five sends a new request without a link. The generator counts extensions as requests before it writes anything, because each takes one of the account's approvals. Its sets have to run for more than 100 days: in the slice of 31 days only an estimate of the first day reaches its end.

**Invariants that change or are added**

- *Amounts.* `request_amount` is what is approved for this number now. The rules that compare with it (V8, V11, VP2, VP3, VP4, VP6) keep their form. Over a purchase in which nothing has ended or was declined, the sum of `request_amount` is the sum of the approved amounts in the ingress. This needs the records before the barrier, as VP8 does.
- *No hold beside a claim.* When a final part has been posted under any number of a purchase, no request of it is `OPEN`. At a clean barrier no request of a purchase is `OPEN` while another of it, confirmed or claimed, has more claimed and reversed than approved.
- *The end of a hold* is judged by the kind on the slot (V26, V29) and by the longest time.
- *The term is renewed by a join and by nothing else* (V30). Between two barriers `settled_s` of an open approval changes only if a request of its purchase became `SERVED`, and it is then the greater of the two.
- *Transitions* (V18): `PENDING` to `SERVED`, and `OPEN` to `SERVED`. `EXPIRED`, `CLEARED`, `REVERSED` and `DECLINED` stay final.
- `SERVED` implies no hold. `UNMATCHED` implies `SERVED` and the bit "extending".
- The bit "extending" implies the bit "estimate". On a slot with it, the number at `44..46` is not 0 and names a lower request.

**What is given up**

- A merchant is not told that its extension found nothing, or that the purchase was closed. Only the slot says it.
- What was first asked is not on the slot of an extended or ended estimate. The records have it.
- An extension moves the start of the term. The slot keeps the day of the first confirmation, not the second.
- An extension of the 90th day gives less than 30 days.
- No check that a hotel sends estimates and a shop sends final amounts.
- No check that an extension comes from the merchant of the first request.
- No announcement of a refund, and no pending refund for the cardholder to see (choice K).
- Everything marked *out* in choice L.

### What the neighbours need, and what this area needs from them

- **Life of an approval, reversal and parts.** Nothing. The step's order "confirm all, then post any" and the wider form of V8, V18 and V30 are this version's own text. The lines that describe the rules approval by approval are bounded to the versions before it.
- **Request limit.** Nothing in its rules. `card.limit` gets a second task, and the two lines that forbid it to touch another slot are bounded.
- **Stand-in.** An `ADVICE` of 0 has to be possible from this version on. If limits over several days are added, an extension for 0 uses a place in the count.
- **Interest.** Nothing.
- **Merchant refunds.** A refund is credited with or without an authorization. The refund slot is not touched.
- **Front of the path.** An extending request comes as "card on file" without proof of the card. That area takes such a request as claimed, so it needs no exception.
- **Tokens and virtual card numbers.** An extending request for 0 does not use up a single-use number and is not refused because it is used up (choice H). An egress record for 0 may then carry such a number a second time.
- **Acquirers and entry limits.** The mark on a charge that names another merchant than the approved one has to compare with the merchant of the number it names; an extension is not compared. Extensions count against limits by entry method like any request on file.
- **Disputes and chargebacks.** The kind, `OVER_CLEARED` and `AFTER_END` say whether a claim was covered and in time, which is what the manual's chargeback for want of authorization asks (2.8). In three cases `AFTER_END` stands on a claim that the manual calls in time: the record of the extension came after the end of the term, the advice of it did, or the longest time cut it short. A late claim on an estimate always has both marks. That area has to treat these claims as in time or state the departure. It may take APPROVAL `36..40`.
- **Complete statements.** `mcc` stays the category on every slot.

## 5. The Attack That Lands with It

| Edge | Cases |
|---|---|
| End of a term | the longest time ending before, with and after a term; a claim and an extension in the last window, in the first window after, and both in one; terms of 7 and 30 days that end in the same step; an approval extended in the step that would have ended it |
| Restart | killed after a commit that holds an extension received and not joined; between the join and the old end of the term; between the old end and the new one; the leg sent again after the restart |
| Repeat and order | the same leg in the same and in a later window; two extensions swapped; an extension before its first approval, in the same window with it, and with its two legs in different windows |
| Amount | 0; one cent above what is free; a total of exactly `MAX_AMOUNT` and one cent more; a reversal of the whole total; a reversal and an extension in one window |
| First approval | cleared by a final part one window before and in the same window; expired; reversed; declined; final; another merchant's; not recorded yet; an extension that is finished; one that stands by itself |
| Settling between numbers | W1 to G15, each with a kill between the claim and the step; two extensions that stand, a claim one cent above the first and one above both; parts under two numbers in one window |
| Address | the request's own number, a higher one, 0 on a request that is not extending, an unknown kind, a zero amount on an ordinary request: dead letters |
| Kind | the two legs disagree about the mark; a clearing exactly on the seventh and the thirtieth day |
| Limit and stand-in | L1 to L4; U1 to U3; an extension on a late issuer, with the advice before and after the end of the first term, repeated and lost |

It brings two failures that nothing before it has. **A step changes one approval because of another,** so a program that finds its work by the slots that legs have addressed must also change one that no leg has touched, and after a restart find again which extensions stand. And **a term can be renewed**: a hold that a restart renews once too often, or forgets to renew, shows weeks later and only as credit that is missing or free.

**How it could pass while the feature is wrong**

1. **No image holds an extension that waits.** In a well-formed stream every CHECKPOINT follows a TICK, whose step has just joined everything. *Prevention:* streams with a CHECKPOINT between an extension and the next TICK, a kill aimed there, and a floor that requires such a barrier among those compared.
2. **No extension comes at the edge.** If all come on the tenth day, a step that expires before it joins gives the same table. *Prevention:* a floor on extensions that are joined by the very step that would have ended the hold (X3).
3. **The long term is never reached.** In a short run every estimate is cleared or still open. *Prevention:* floors on holds that ended after 30 days, and on extended holds that ended.
4. **Nobody needs the credit.** Where every account has plenty, a hold that ends too soon changes no answer. *Prevention:* a floor on requests that were declined only because of a hold older than seven days (X1).
5. **Every claim meets a joined purchase.** Then no hold ever stands beside a claim, and the settling between numbers could be missing. *Prevention:* floors on claims under a first number that had ended while an extension stood, on parts among them, and on requests that were approved only because such a hold was released.

Planted defects to be caught: the short term used for an estimate after a restart; a repeated leg that renews; an extension by 0 that is dropped because its amount is 0; the added amount held twice, on both slots; a join that forgets `confirmed_holds`; a hold released to the amount first asked; the hold of a standing extension left after a final part; a part taken from it twice, before and after a restart; a reversal that renews; a declined extension that is joined; the longest time counted from the last join; the number of the first approval overwritten by a second record.

## 6. What Only Julian Can Decide

For a reader who does not know the project: the card year is a simulation of US credit card accounts with invented data, invented issuers and one set of rules. When a purchase is approved, its amount is *held*: the credit cannot be used for anything else until the merchant claims the money or the hold ends. Once an hour a *settlement step* posts the claims, and at midnight it ends the holds that are over their time. A claim that comes after that is still posted in full, and marked. Results are compared byte for byte between two independent programs while one of them is killed at random, so every case needs exactly one answer. Rules are added in numbered versions and an old version never changes. "Reversing later" therefore always means a new version, and what is named below is its extra cost.

"The manual" is the Transaction Processing Rules of one card network, edition of 9 June 2026, read in its own text.

1. **Does each request say whether its amount is an estimate or final, with a hold of 30 days for an estimate and seven for a final amount?** Recommended: yes.
   *Rests on:* rules 2.5.1, 2.7 and 2.8. Nobody checks the mark: a shop that marks everything as an estimate holds the credit 23 days longer. A request that says nothing counts as final. *Reversing later:* cheap. Both numbers are settings.
2. **Can a merchant extend an estimate by a further request, for a zero amount or for an amount to be added?** Recommended: yes.
   *Rests on:* rules 2.9 and 3.15.1. The request is answered at once, like a purchase, and starts 30 new days for the whole amount. A final request is not extended. *Reversing later:* moderate. The bytes would fall out of use.
3. **Is an extension for a zero amount approved even when the account is over its credit limit?** Recommended: yes.
   *Rests on:* no source; the nearest text is the status inquiry of rule 2.2. The reason is case Z3: declining it frees credit that the merchant will still claim, and the account ends deeper over its limit. A likely objection: many issuers would decline such an account. *Reversing later:* cheap in the layout; answers change.
4. **When an extension arrives and the first approval has already ended, is it kept as an approval of its own for its own amount?** Recommended: yes.
   *Rests on:* rule 2.8, by which the ended amount counts as zero, rule 2.9, which asks for the full amount then, and the fact that the merchant has been told "approved". *Reversing later:* moderate.
5. **When the merchant claims under one number of a purchase, is what is still held for that purchase under another number used up or released?** Recommended: yes.
   *Rests on:* rule 2.9, items 2 and 3: the issuer has to match all approvals of a purchase to the claim and release the rest. Without it a merchant that does everything right leaves the cardholder with 28,000 cents less than nothing for a month (case W1). The price is that one approval changes because of a message sent to another. *Reversing later:* moderate; the results of every ended estimate change.
6. **Is it acceptable that a merchant is told "approved" for an extension that then holds or extends nothing, because the first approval had ended or the purchase was already claimed in full?** Recommended: yes, stated.
   *Rests on:* a limit of the design: the answer goes out before the first approval can be seen (cases G8, W15). An issuer that can look first would decline. *Reversing later:* expensive. It needs the approvals in sight when the answer is given.
7. **Does a hold end after 90 days in all, however often it was extended?** Recommended: yes.
   *Rests on:* **no source, for the limit or for the number.** The manual names none. Without a limit a merchant can hold credit all year with an extension by zero every month, and the cardholder has nothing to dispute (case N1). With it, the merchant has to ask for the full amount again, which can be declined. A specialist may know honest stays that are claimed only after more than 90 days. *Reversing later:* cheap. The number is a setting.
8. **Is an extension taken by the number it names, without comparing the merchant?** Recommended: yes.
   *Rests on:* rule 2.9, which matches by identifiers, and cases O1 to O3. Comparing would leave a hotel group's extension held beside its claim. Not comparing lets one merchant's mistake lengthen or end another's hold. *Reversing later:* cheap. Both numbers are in the table.
9. **Does an extension use up one of the requests that an account may make in a month, where it has such a limit?** Recommended: yes.
   *Rests on:* case L4. When the request is answered, a true extension cannot be told from a false one, so a limit that ignored them could be walked around. The limit itself is an invention of the card year. *Reversing later:* cheap.
10. **Can a purchase made with a single-use virtual card be extended in time, but not in amount?** Recommended: yes.
    *Rests on:* cases U1 to U3. An added amount would let a stolen number be used twice, and a zero amount spends nothing. No rule read speaks of it. How issuers of such cards treat a longer hotel stay is for the specialist. *Reversing later:* cheap in the layout; answers change.
11. **Is the announcement of a refund left out, since no money depends on it?** Recommended: yes, stated.
    *Rests on:* rule 2.13.2, which advises issuers to keep the money until the clearing, and choice K. It is a departure: rule 2.13.1 requires the request in the United States, though a table in 3.14.1 does not, and the cardholder should see a pending refund. A refund is credited in full with or without it. *Reversing later:* moderate. An answer would have to go through the same door as purchases.
12. **Does the day of the approval count as day zero, so that seven days from 1 January end with 8 January?** Recommended: yes.
    *Rests on:* a debit example in rule 2.9 and the count for refund corrections in 2.13; no sentence says it for credit approvals. The built rule gives this day for every message that arrives in time (cases S1, S2). A late message, a late advice or a missing step lengthens the hold by the delay (S3 to S5). *Reversing later:* expensive. It would change the results of every version since the fourth.
13. **Is the day of an approval the day in UTC, and not the day in the United States?** Recommended: yes, stated.
    *Rests on:* a house rule. Rule 3.15.1 names US Central time for one other kind of transaction and is silent for purchases. The difference is up to 18 hours too long or 6 too short (cases T1, T2). *Reversing later:* expensive. Statements and due days close with the same clock.

What follows from other decisions is in the text and is no question: stand-in answers an extension like any late request (choice I), a claim for another amount than a final one is posted and marked only when it is more (J), and a run follows this version from its first day (M). Four things are left out and listed in choice L for the specialist to object to: partial approvals, the allowance for tips, the larger hold at a fuel pump, and the mark for a sale made offline.

The first to put to a specialist are 7, 3, 10 and 8, for which no source decides, and then the two about the calendar, 12 and 13.
