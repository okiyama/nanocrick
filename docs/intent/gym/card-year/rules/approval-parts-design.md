---
parent: rules
prefix: NC-GYM-CARD-RULES-LIFE
---

# rules — Reversal and Clearing in Parts (rules version 7)

Parent: `rules-design.md`, which this document extends and whose terms it uses
Stands on: `approval-life-design.md` (rules version 4, the expiry of an approval), `mid-year-rule-design.md` (rules version 5, the request limit), `stand-in-design.md` (rules version 6, the network answers for a late issuer)
Specs: `approval-parts-specs.md` (`NC-GYM-CARD-RULES-LIFE`, from 038 on; the lines up to 037 are those of `approval-life-specs.md`)
Examples: `approval-parts-examples.md`
Decision: `../decisions/approval-life.md`
Extended by: `approval-kinds-design.md` (rules version 13, estimates and extending requests)

## 1. Context

Up to version 6 an approval is cleared once, and that clearing closes it. An order that ships in two parcels cannot be cleared as it happened, and a purchase that the merchant cancels keeps its hold until the term runs out. Version 7 is version 6 with two additions:

- **Reversal.** A message takes back all or part of an approved amount. It releases credit and returns no money.
- **Clearing in parts.** Up to 32 clearings can stand against one approval. The last one is marked as final and closes the approval.

Version 7 adds one record kind, two payload bytes on a clearing, eight slot bytes in the zone of the issuer, one state of an approval, three bits of `legs` and one narrower bound on `N`. It adds no run parameter, no response code and no reason code. A hold still expires as `approval-life-design.md` §5 says, an account may still have a request limit, and the network still answers for a late issuer. "Version 7" as a mark means every run with `R >= 7`, as `rules-design.md` §1 says for the other versions.

A run with `R = 6` and one with `R = 7` over the same stream, with the same `RUN_TAG` and the same other parameters, `N` at most 2,047, differ in one slot field and one bit when the second accepts no `REVERSAL` and only clearings whose two new bytes are 0. These are `APPROVAL.parts` and bit 3 of `APPROVAL.legs`, which version 6 holds at 0. Everything else is equal, byte for byte.

Version 7 is a version for a whole run. A run with one manifest can change from version 4 to 5 (`mid-year-rule-design.md` §9), and a year with two manifests from 4 to 5 or from 5 to 6 (`year-change-design.md`). No change to or from version 7 is defined. A program that is asked to apply another version to a stream whose manifest names 7 refuses (`NC-GYM-CARD-RULES-SWITCH-037`). In a run that changes from 4 to 5 a `REVERSAL`, and a clearing with one of the new bytes set, is dead-lettered on both sides of the change (example X6).

## 2. Terms

| Term | Meaning |
|---|---|
| Part | A `CLEARING` record in version 7. It has a number from 0 to 31 |
| Taken | Of a part: it is the first accepted one with its number for its approval. Any later one with that number has no effect |
| Final part | A taken part whose `more` is 0. The merchant claims nothing after it |
| Reversed total | The greatest amount that any accepted `REVERSAL` of the approval has named; 0 without one |
| Stands at | The requested amount less the reversed total, and never below 0 |
| Rest | Of an open approval: what it stands at less what is posted, never below 0; and 0 once a final part has been taken |
| End | An approval that was open ends when it becomes `CLEARED`, `EXPIRED` or `REVERSED`. A posting to a `PENDING` approval ends it as well, as `CLEARED`. A `DECLINED` approval was never open and does not end |

"Term" is that of `approval-life-design.md` §2: `HOLD_DAYS` days of 86,400 seconds, counted from the step that confirmed the approval. "Stand-in approval", "advice" and "advised" are those of `stand-in-design.md` §2.

## 3. The Run Parameter `N`

In version 7 `N` is `1 ..= 2,047`; a run above it is refused. An approval can be posted to in at most 32 steps, one for each part, and each adds 1 to `cycle_purchase_count` of its account. That count and `purchase_count` of a statement have 16 bits, and `32 × 2,047 = 65,504` is the greatest that fits.

The other bounds follow from the same product. `clearing_amount` and `posted` hold at most `32 × 99,999,999 = 3,199,999,968`, below `2^32 = 4,294,967,296`. At `R = 7` `posted_balance` is at most `32 × N × MAX_AMOUNT + C × 65,535`; with interest its bound is that of `interest-design.md` §5.

## 4. Records

| `category_code` | Kind | Addressed to | `primary_value` |
|---|---|---|---|
| 8 | `REVERSAL` (version 7) | APPROVAL | the total reversed of the approval so far |

Its payload is `account_slot`, `approval_slot`, `merchant`, `mcc`, `issuer` and 48 zero bytes. `merchant`, `mcc` and `issuer` are carried and not interpreted.

**The amount is a total.** A merchant that takes back 10,000 and later 5,000 more sends 10,000 and then 15,000. A repeated `REVERSAL` therefore changes nothing, and of two that change places the greater one holds. What remains approved is never stated, so there is no message whose 0 could mean both "nothing remains" and "nothing said".

The payload of a `CLEARING` gains two bytes:

| Payload off | Type | Field | Meaning |
|---|---|---|---|
| 16 | u8 | `part` | the part's number, `0 ..= 31` |
| 17 | u8 | `more` | 0: this is the final part. 1: more may follow |
| 18 | 46 × u8 | — | zero |

`primary_value` of a `CLEARING` is the amount of that part alone. A clearing with zeros in both bytes is part 0 and final, which is what the single clearing of the versions before means.

A data record that passes the host checks is dead-lettered with reason 11 and `dlq_op_index = 0`, and changes nothing, in these cases beside those of `rules-design.md` §3.4: a `CLEARING` whose `part` is above 31, whose `more` is above 1 or whose last 46 payload bytes are not all zero; a `REVERSAL` whose slots do not name one approval of one account, or whose last 48 payload bytes are not all zero. Every kind above 8 is unknown. Below version 7 kind 8 is unknown, and the two bytes of a clearing are among those that must be zero.

Everything else is accepted, and §6 and §7 say what it does: a repeated part, a reversal that names no more than the last one, one that names more than was approved, and any message for an approval that was declined or has ended.

## 5. The APPROVAL Slot

| Off | Type | Field | By | In version 7 |
|---|---|---|---|---|
| 0 | u8 | `legs` | I | bit 0: `AUTH_RECORD` received; bit 1: a part was taken; bit 2: an `ADVICE` was received; bit 3: a final part was taken; bit 4: a second final part was taken; bit 5: a `REVERSAL` was received |
| 16 | u32 | `clearing_amount` | I | sum of the parts taken |
| 20 | u32 | `clearing_s` | I | stored second of the part taken last |
| 24 | u32 | `parts` | I | bit `k` is set when part `k` was taken |
| 28 | u32 | `reversed_amount` | I | the reversed total, kept as it was named, also above the requested amount |
| 48 | u8 | `state` | S | 5 `REVERSED`: the hold ended with nothing posted and nothing left to claim |
| 50 | u8 | `flags` | S | bit 2 `AFTER_END`: something was posted after the approval had ended; bit 1 `OVER_CLEARED`: more is posted than the approval stands at |
| 56 | u32 | `posted` | S | the part of `clearing_amount` that is posted |
| 60 | u32 | `settled_s` | S | while `OPEN`: the step that confirmed. Otherwise: the last step that changed `state` or `posted` |

The other fields keep their meaning. Bits 6 and 7 of `legs` stay 0. Bytes 1, 32 to 47 and 51 stay reserved and zero. The new bytes lie in the zone that intake writes (`rules-design.md` §4.1).

`OPEN` can move to `CLEARED`, `EXPIRED` and `REVERSED`. These three and `DECLINED` are final: a message that comes later can be posted, can raise the reversed total and can set flags. It never brings back a hold.

## 6. Intake

**`CLEARING`** with part number `k`, on any state of the slot:

| Slot | Written | Outcome |
|---|---|---|
| bit `k` of `parts` clear | the bit set; `clearing_amount += primary_value`; `clearing_s`; `legs` bit 1; when `more = 0` also `legs` bit 3, or bit 4 if bit 3 was set before | dropped |
| bit `k` of `parts` set | nothing, whatever amount and `more` the record carries | dropped |

**`REVERSAL`**, on any state of the slot: `reversed_amount` becomes the greater of its value and `primary_value`, and `legs` bit 5 is set. Dropped.

Neither touches another slot. Credit that a reversal frees is there from the next settlement step on (§7). A part is no authorization request: it does not count toward a request limit, and neither does a reversal (example P20). Nor does a reversal give the network back what it counted when it approved: `standin_sum` and `standin_count` stand on AUTH and end with the day (example B19).

An `ADVICE` sets bit 2 of `legs` and nothing else, as `stand-in-design.md` §5.4 says.

## 7. Settlement

The step keeps the order of `rules-design.md` §6.1. For each approval it applies five rules in this order. Each takes its conditions from the slot as the rule before left it.

| Rule | Version 4 to 6 | Version 7 |
|---|---|---|
| Confirm | `rules-design.md` §6.3, for a stand-in approval `stand-in-design.md` §6 | the same: the whole requested amount becomes the hold, also when a reversal is in the slot already |
| Post | posts the one clearing and ends the approval | posts what is not posted yet |
| Release | within Post | lowers the hold to the rest, or ends the approval |
| Over-clearing | within Post | sets `OVER_CLEARED` |
| Expire | `approval-life-design.md` §5 | the same |

`now` is the stored second of the step.

**Post.** Let `d = clearing_amount − posted`. When `d > 0`:

- `posted`, `LEDGER.posted_balance` and `LEDGER.cycle_purchases` rise by `d`, whatever the state, the amounts and the open-to-buy;
- `LEDGER.cycle_purchase_count` rises by 1, however many parts `d` contains;
- the state before the rule decides the rest:

| State before | Flag set | State after | `settled_s` |
|---|---|---|---|
| `OPEN` | none | `OPEN`; the release rule decides | not changed |
| `PENDING` | `NO_APPROVAL` | `CLEARED`, also when the part is not final | `now` |
| `DECLINED` | `NO_APPROVAL` | `DECLINED` | `now` |
| `CLEARED`, `EXPIRED`, `REVERSED` | `AFTER_END` | unchanged | `now` |

A stand-in approval that is not advised is `PENDING` here. Its first part is posted and ends it, with `NO_APPROVAL`, and nothing is held for the rest, in this step or in a later one. An advice that comes afterwards sets its bit and does nothing else.

**Release.** Only for an approval that is `OPEN`. `LEDGER.confirmed_holds` falls by `hold − rest` and `hold` becomes the rest. When the rest is above 0 the approval stays `OPEN` and `settled_s` stays as it is. When it is 0 the approval ends: `CLEARED` when `posted` is not 0, else `REVERSED`, with `settled_s = now`.

An approval that waits for its advice is not `OPEN`, so a reversal waits with it: it stays `PENDING`, with `reversed_amount` and bit 5 of `legs` set. The step that finds it advised creates the whole hold and, by this rule, releases the reversed part of it at once.

**Over-clearing.** For an approval that is `CLEARED`, `EXPIRED` or `REVERSED` and does not carry `NO_APPROVAL`: when `posted` is above what the approval stands at, `OVER_CLEARED` is set. This can happen in a step that posts nothing, when a reversal arrives after the last posting.

**Expire** as in version 4: at a step that closes at least one day, an approval that is still `OPEN` and whose `settled_s` lies `HOLD_DAYS × 86,400` seconds or more before `now` becomes `EXPIRED`, and what is left of its hold is released.

No rule ever clears a flag. No rule lowers `posted` or credits an account because of a reversal.

### 7.1 Consequences

- **The term runs once.** Neither a posted part nor a partial reversal renews it. `settled_s` of an open approval is the step that confirmed it, whatever has happened since, and a hold of 30,000 of which 12,000 were cleared on the fourth day ends with the others of its day (examples P4, P5, B11).
- **A part in the last window of the term is in time.** The step posts it, then releases what the part used, then expires the rest, all in one step. The part carries no flag (P6).
- **The final part frees what nobody claimed,** and a final part for less than the rest is how a merchant says that no more will come (P7).
- **Parts can use up an approval without a final one.** When nothing is left to hold, the approval is `CLEARED`. A further part is posted with `AFTER_END` (P8).
- **A part after the final part is posted in full** and flagged, as a clearing after the expiry is. That holds for a part that was sent before the final one and overtaken by it: the table does not tell the two apart (P2).
- **Two final parts with two numbers** are both posted. Bit 4 of `legs` shows them, also when both stood in one window, where the second carries no `AFTER_END` (P10, P11).
- **A repeated number is a repeat,** whatever the record says. A record that reuses the number of an earlier part is lost with its amount and its `more`: an approval that it would have closed stays open until its term ends (P9). Only the stream shows it (§9).
- **A part before its request** is posted at once and ends the approval, as in version 1. The approval that arrives later creates no hold, and a further part carries both `NO_APPROVAL` and `AFTER_END` (P12).
- **A reversal before its request** waits in the slot. The step that confirms the approval creates the whole hold and releases the reversed part of it at once (B8, B9).
- **A part before the advice** of a stand-in approval ends the approval, as a part before its request does, also when the merchant has said that more will come. The issuer holds nothing for the rest and may lend that money again, before the advice and after it. In example P24, 30,000 were approved and 12,000 are posted when the advice comes. A request for 38,000 is approved after it, and with the second part the account owes 30,000 and holds 38,000 against a limit of 50,000. The second part carries both `NO_APPROVAL` and `AFTER_END`.
- **A reversal before the advice** waits in the slot. An approval that was taken back in full becomes `REVERSED` in the step after its advice, and its credit was bound at no moment (B19). When the advice never comes it stays `PENDING` to the end of the run, and no money is concerned. The network does not get its count and its sum of the day back, so it can still refuse the account that day for a purchase that was taken back.
- **A reversal after a posting** releases what is left. When it names more than what is left, the approval ends, and `OVER_CLEARED` shows that more was posted than the merchant now says it was owed. The account still owes what is posted (B5, B6).
- **A reversal after the expiry** releases nothing, because nothing is held. The reversed total is kept, and a clearing that comes later is judged against what the approval then stands at (B12, B15).
- **The due day and the late fee.** A part is a purchase of the step that posts it. The first part of an order can be on a statement whose minimum payment is missed, while the second is not yet posted. The fee is then computed from the statement that has the first part alone (P14).
- **What does not depend on order.** `posted`, `clearing_amount`, `parts` and `reversed_amount` are the same at the end for the same messages in any order, as long as two parts with one number have one amount. `state`, `flags`, `settled_s` and the counts do depend on it, because they record how it went.

### 7.2 On the statement

A statement shows what the steps of its cycle posted, as `rules-design.md` §6.4 says. So the parts of one purchase can stand on two statements, each with the amount that its own cycle added. `APPROVAL.posted` is then the sum of both, and no statement's `purchases` is a sum of `posted` over approvals any more. `purchase_count` counts pairs of an approval and a step that posted to it: two parts of one order that are posted by one step count once, and by two steps twice.

An expiry and a reversal leave no trace on a statement.

## 8. Invariants

`rules-design.md` §7 says what a barrier is and when it is clean. V1 to V30, VL1 to VL5 and VS1 to VS6 hold in version 7. V10, V13, V16, V17 and V28 have the changes of `stand-in-design.md` §9, and five others this form:

| Id | In version 7 |
|---|---|
| V8 | `hold` is not 0 exactly when `state = OPEN`; then `legs` bit 0 is set, `response` is `APPROVED`, or `STANDIN_APPROVED` when advised, `flags = 0` and `hold + posted <= request_amount` |
| V9 | `posted <= clearing_amount`; `posted` is not 0 in state `CLEARED` and 0 in `PENDING` |
| V11 | `OVER_CLEARED` implies `CLEARED`, `EXPIRED` or `REVERSED`, `response` as in V8, `NO_APPROVAL` clear and `posted` above what the approval stands at |
| V18 | `state` moves along the transitions of §5, so `OPEN` to `REVERSED` as well, and a cut statement does not change |
| V27 | `AFTER_END` implies `CLEARED`, `EXPIRED` or `REVERSED`, and `posted` not 0 |

V13 leaves out bytes 24 to 31 of APPROVAL as well. V30, *an approval that is `OPEN` at two barriers has the same `settled_s` at both*, needs no other form, and it is what forbids a renewal of the term by a part or a reversal.

Eight are new:

| Id | Read from | Holds at | Invariant |
|---|---|---|---|
| VP1 | one table | every barrier | With `c` the number of bits set in `parts`: `c <= clearing_amount <= c × MAX_AMOUNT`; `legs` bit 1 is set exactly when `c > 0`; bit 3 only with bit 1; bit 4 only with bit 3 and `c >= 2`; bit 5 exactly when `reversed_amount` is not 0 |
| VP2 | one table | every barrier | `REVERSED` implies `legs` bit 0 set, `response` as in V8, `reversed_amount >= request_amount`, and `flags` 0 when `posted = 0`, else `AFTER_END` and `OVER_CLEARED` together |
| VP3 | one table | every barrier | `CLEARED` without `NO_APPROVAL` implies `legs` bit 3 set or `posted` at least what the approval stands at |
| VP4 | one table | clean | `OPEN` implies `legs` bit 3 clear and `hold = request_amount − reversed_amount − posted` |
| VP5 | one table | clean | `posted = clearing_amount` |
| VP6 | one table | clean | An approval that is `CLEARED`, `EXPIRED` or `REVERSED`, without `NO_APPROVAL` and with `posted` above what it stands at, has `OVER_CLEARED` |
| VP7 | two tables | every barrier | From any barrier to any later one no bit of `legs`, `parts` or `flags` is cleared; `clearing_amount`, `reversed_amount` and `posted` do not fall; and `clearing_amount` differs only when `parts` does |
| VP8 | one table and the ingress before the barrier | every barrier | For each approval, over its accepted records before the barrier: bit `k` of `parts` is set exactly when a `CLEARING` with `part = k` is among them. Call the first one with each number *taken*: `clearing_amount` is the sum of their amounts, `clearing_s` the stored second of the last of them, `legs` bit 3 is set exactly when one of them has `more = 0`, and bit 4 exactly when two have. `reversed_amount` is the greatest amount of a `REVERSAL`, or 0 |

In a run with `R <= 6` a checker neither evaluates nor names VP1 to VP8. A checker that lacks the earlier table names V18, V23, V29, V30, VL4 and VP7 as skipped, and one that lacks the ingress V17, V22, VL5, VS5, VS6 and VP8. VS3 and VS4 are skipped where the checker does not know that the barrier is clean or that the stream is well formed.

An approval that the issuer gave has no flag at any barrier when each of its parts stands after both legs of its request and before any TICK that ends it, and its taken parts and its reversed total together are at most the requested amount. A stand-in approval under the same conditions has `NO_APPROVAL` when a step posted to it before its advice came, `AFTER_END` as well when a later step posted a further part, and else no flag. The TICK that ends it by that first posting does not count among those of the condition. Every approval of a well-formed stream (§10) is one of these two.

## 9. What No Check Can See

- **A record whose number was used before.** It is accepted, it changes no byte, and it is not dead-lettered. If its amount differs from that of the first, or it was meant as the final part, a claim or a release is lost. The stream shows it, and nothing in the table or the outputs does.
- **Whether a part flagged `AFTER_END` was late or was overtaken.** `clearing_s` holds the time of the part taken last, not of each one.
- **On which statement a part stands.** The slot has the sum of the parts. The amount that a step added follows from the tables of the two barriers around it only where they enclose that one step.
- **When a hold fell.** `settled_s` of an open approval keeps the confirming step, so a partial release leaves the lower `hold` and no time.
- **Whether a merchant should have sent a reversal.** An approval that expires with something posted looks the same whether the rest was forgotten or its reversal was lost.
- **A reversal that crossed with a part.** `OVER_CLEARED` says that more is posted than the approval stands at. It does not say which message came first.
- **A charge after a full reversal, when the network had approved.** `OVER_CLEARED` is not set beside `NO_APPROVAL` (`LIFE-091`). A purchase of 30,000 that was taken back before its advice and then charged with 12,000 has `NO_APPROVAL` alone, the mark of any purchase whose advice came late. With an approval by the issuer it has `OVER_CLEARED` and `AFTER_END`. Only `reversed_amount` beside `posted` tells the two apart.

**Wrong programs that satisfy every invariant.** The comparison with the oracle finds these, and the examples named state the right values:

| Wrong rule | Example | Right | Wrong |
|---|---|---|---|
| A hold ends at a step that closes no day | P4 | `settled_s` 777,600 | 727,200 |
| Expiries are looked for before the step posts | P6 | `flags` 0 | 4 |
| A part after the final one carries no `AFTER_END` | P2 | `flags` 4 | 0 |
| A posting after the end leaves `settled_s` | P2 | 478,800 | 306,000 |
| A posting to a `PENDING` approval leaves `settled_s` | P12 | 219,600 | 0 |
| A posting to a `DECLINED` approval leaves `settled_s` | P17 | 306,000 | 122,400 |
| A request that is declined leaves `settled_s` | P17 | 122,400 | 0 |
| A further part without an approval carries no `AFTER_END` | P12 | `flags` 5 | 1 |
| Each part counts as a purchase | P3 | `cycle_purchase_count` 1 | 2 |
| A posting to a declined approval is no purchase | P17 | `cycle_purchase_count` 2 | 0 |
| An approval counts once, however many steps post to it | P1 | `cycle_purchase_count` 2 | 1 |
| A reversal gives the credit back at intake, not at the step | B14 | `response` of slot 8 is 2 | 1 |

A program that ends holds in another wrong way can satisfy the invariants as well: `approval-life-design.md` §6 lists those that hold here as they do at version 4.

## 10. Well-Formed Streams

A version 7 stream is well formed when it has the properties of `rules-design.md` §9, `mid-year-rule-design.md` §10.4 and `stand-in-design.md` §11, with these in place of the one on clearings:

- An approval's parts take the numbers 0, 1, 2, … in stream order, each once. Each stands after both legs of the approved request it names and before any TICK that ends the approval, for at most what the approval then stands at less the parts before it. No part follows a final one.
- An approval's reversals name rising totals. Each stands after both legs, before any TICK that ends the approval, and names at most the requested amount less the parts before it. No part and no further reversal follows one that leaves nothing to claim. The advice of an approval by the network can (B19).
- An approval may be left open: with nothing cleared, or with a last part that was not final and no reversal of the rest. Its hold then ends with the term.
- A step can post to a stand-in approval before its advice, or without one. The approval ends there, and the merchant does not know. That TICK does not count above: further parts and reversals of the approval may stand after it (example P24).

Both kinds of merchant occur: those who close a split order properly, by a final part or by a reversal of the rest, and those who do not.

## 11. How the Area Meets the Others

| Area | Meeting point |
|---|---|
| Payments, minimum payment, late fee | A part is a purchase of the step that posts it. None of their rules changes. LEDGER, AUTH and STATEMENT gain no byte |
| Request limit | Counts requests. A part, a reversal, an expiry and the end of an approval neither use a place nor give one back |
| Stand-in | Once it is advised, a stand-in approval has a hold and is cleared in parts, reversed and expired like any other. Before that it is `PENDING`: a reversal waits with it, and a part does not (§7.1). Neither message changes the network's counters. `NO_APPROVAL` marks every purchase that was posted before the issuer was told of it, also one in parts |
| Interest | **It needs the amount that a step added to `posted`, and not `posted` itself.** The post rule has it as `d`; no slot keeps it, nor the day on which it was posted. A rule that charges by the day of each posting has to take `d` in the step, as version 8 does (`interest-design.md` §6.2) |
| Disputes | **The parts of one purchase can stand on two statements,** each with a part of `posted`. One byte on the approval cannot name the statement on which a disputed amount stood, so a dispute has to name the posting. `AFTER_END`, `OVER_CLEARED`, `NO_APPROVAL` and bit 4 of `legs` mark what a cardholder may contest |
| Merchant refunds | A reversal never credits what is posted. **The step of an approval's first posting is known in the post rule and nowhere else**: it is the step in which `d > 0` and `posted` was 0 before, and the cycle that is open for the account at that point is the one whose statement shows that posting. Bytes 32 to 35 and 51 of APPROVAL are reserved and zero in version 7. Version 9 keeps there what the last cycle with a posting brought (`refunds-design.md` §5.2) |
| A change of version, inside a run or between the two parts of a year | None is defined to or from version 7, nor to or from version 8, 9, 10, 11, 12, 13, 14, 15, 16, 17, 18, 20 or 21 |

## 12. House Rules and Sources

| Id | Rule | Value |
|---|---|---|
| HR-L4 | Term after a part or a partial reversal | not renewed; one term for every approval and no message that extends it, up to version 12 |
| HR-L5 | Amount of a reversal | the total reversed so far; the greatest one holds |
| HR-L6 | Reversal after a posting | releases what is left, returns no money, flagged when more is posted than the approval stands at |
| HR-L7 | Parts | at most 32 for one approval, numbered 0 to 31 by the merchant's side; the first with each number counts |
| HR-L8 | Part after the end, also after the final part | posted in full, also above the credit limit, and flagged |
| HR-L9 | Purchases counted | one for each approval and step that posts to it |
| HR-L10 | Approvals per account | 2,047 at most |
| HR-L11 | Part before the advice of a stand-in approval | posted in full and flagged `NO_APPROVAL`; ends the approval; nothing is held for the rest, whatever the advice says later |
| HR-L12 | Reversal before the advice of a stand-in approval | waits with the approval; the network's count and sum of the day are not given back |

**What the source says.** The Transaction Processing Rules of Mastercard, edition of 9 June 2026, were read in their own text for this area (`../card-year-design.md` §8). In short:

| Rule | Substance |
|---|---|
| 2.7 | Where a purchase is authorized and cleared by separate messages, a final authorization is presented within seven calendar days of its approval, for the amount that was authorized |
| 2.8 | The protection of an approval lasts 30 calendar days for a preauthorization, seven for a final authorization and five for one of a refund, counted from the day of the approval. The issuer releases the hold at the latest when it has ended, and the approved amount then counts as zero. A preauthorization for a purchase billed in installments is excepted |
| 2.9 | A further preauthorization for the same purchase extends the period, for an amount of zero or for more |
| 2.10.1.1 | Several clearing messages with partial amounts may be linked to one approval, whether a preauthorization or a final authorization. A code marks each as partial or as the final one, after which none may follow. The issuer is advised to release what a partial one cleared, and all the rest on a final one. When a preauthorized purchase ends with one that was not final and something is left, a reversal of the rest is required. All have to fall within the time frame of 2.8 and 3.15.1 |
| 2.11, 2.11.1 | A reversal is full or partial. A partial one names the amount that replaces the approved one. It is sent within 24 hours of a cancellation, of the finding that the request was sent in error (from 1 July 2026), or of a purchase finalized for less; not in the last case when the clearing follows within 24 hours. Automated fuel dispensers and two kinds of transit payment are exempt |
| 2.11.2 | The issuer releases the hold by the amount reversed within 60 minutes of matching the reversal to the approval |
| 2.11.3 | A merchant or its acquirer that suspects fraud in an approved card-not-present purchase can turn the approval into a decline, by a full reversal within 72 hours of the request |
| 3.15.1 | A purchase is presented within 30 or seven days of the approval; for a preauthorization the latest approval counts. An issuer has to accept one that comes later when the account is in good standing or the purchase can otherwise be honored and posted |

No sentence of these rules says that a clearing message or a reversal starts the period again. 2.9 is the only one that names a way to extend it, beside the exception for installments.

| Used for | Source | Grade |
|---|---|---|
| The rows above | Transaction Processing Rules, the rules named | read as text |
| An issuer may pay a transaction above the credit limit without the cardholder's consent if it charges no fee for it | comment 56(b)(2)-1, Supplement I to 12 CFR Part 1026 | opened and verified |
| Each transaction is identified on the statement | 12 CFR 1026.7(b)(2) | opened and verified |
| A refund is a credit of its own, passed on within three business days | 12 CFR 1026.12(e)(2) | opened and verified |

### 12.1 Where the card year departs from the source

The card year takes the structure of these rules and claims no conformance. It departs from them here:

| Rule of the source | What the card year does |
|---|---|
| 2.7, 2.8: periods of 30, seven and five days | Up to version 12 one term for every approval, seven days by default, and no request says whether its amount is an estimate. For version 13 see `approval-kinds-design.md` §14.1 |
| 2.8: counted in calendar days from the day of the approval | Counted in seconds from the settlement step that confirmed the approval, to the first step at or after its end that closes a day. With a TICK at every midnight a hold can last up to a day longer than its term. One whose record leg came late has a term that starts late |
| 2.8: the approved amount counts as zero after the period | The hold is gone. A clearing that comes later is posted in full and flagged. 3.15.1 has an issuer accept a late one under conditions; the card year asks for none |
| 2.8, note: purchases billed in installments | No such purchase exists |
| 2.9: a further preauthorization extends the period or raises the amount | Up to version 12 no such message, and a term is never extended nor an approval raised. For version 13 see `approval-kinds-design.md` §7.1 |
| 2.7: a final authorization is presented for the amount approved | Any amount is posted. More than the approval stands at is flagged |
| 2.10.1.1: none may follow the final clearing | One that does is posted in full and flagged |
| 2.10.1.1: the merchant reverses the rest of a preauthorized purchase | Nobody enforces it. The rest ends with the term |
| 2.10.1.1: no greatest number of partial clearings is named there | At most 32 |
| 2.11: a partial reversal names the replacement amount | A reversal names the total reversed so far |
| 2.11.1, 2.11.3: 24 or 72 hours for the merchant, by the reason of the reversal, and an exempt trade | A reversal carries no reason, and no rule asks when it was sent or by whom |
| 2.11.2: 60 minutes for the issuer | The release waits for the next effective TICK. It comes within 60 minutes of the reversal's place in the stream where the TICKs are at most 3,600 seconds apart, and no more is claimed |

## 13. Decisions & Alternatives

What was decided about the area as a whole is in `../decisions/approval-life.md`.

| Decision | Chosen | Rejected | Why |
|---|---|---|---|
| **Files** | A design, a specs and an examples file for version 7 beside those of version 4, with one facet of requirement ids for both | More sections in the files of version 4 | Each version of the area reads as one piece, and the sections of the version 4 design keep their numbers, which code and other documents cite. |
| **Lines of earlier versions that version 7 changes** | Bounded where they stand, with a line here for 7 and higher | A table of replaced lines in this area's specs | A reader of one line sees for which versions it holds. |
| **`settled_s` of an open approval** | Not moved by a part or a partial reversal | Moved, with the confirming time in a field of its own | The term needs the confirming time, and no four bytes are free that are not held for another area. The time of the part taken last is in `clearing_s`. |
| **What tells two parts apart** | A number on the record | The time and the amount; the place in the stream | Two parcels of one price on one day are two claims. A place in the stream cannot recognise a repeat. |
| **A repeated number with another amount or another `more`** | No effect | The greater amount; a dead letter; a mark in the slot | An amount that changes after it is posted needs a correction rule. A dead letter would depend on the slot, which no application check reads. A mark would need a bit that is free at every version, and version 13 uses the last two of `legs`. |
| **End of an approval with nothing left** | `CLEARED` when anything is posted, else `REVERSED` | Named after the message that came last | It follows from the slot alone, not from the order of the messages. |
| **A posting to a `PENDING` approval** | Ends it, also when the part is not final | Waiting for the request; confirming the rest of it later | Version 1 does so for a single clearing. Waiting would hide a claim, perhaps for ever. |
| **A part before the advice** | Ends the approval, and nothing is held for the rest (HR-L11) | The part counts as the news: the approval opens and the rest is held. Or the part is posted and the approval goes on waiting for its advice | It is what a clearing before the advice does in version 6 and a part before its request here, so no rule has a special case, and `NO_APPROVAL` marks each purchase that the issuer was not told of in time. Given up: credit for the rest. In P24 the account ends `30,000 + 38,000 − 50,000 = 18,000` above its limit; with the rest held, the request for 38,000 finds 20,000 and is refused. That takes a silent issuer, a purchase in parts and a first part that overtakes the advice, all three. To hold the rest later would change the confirm rule for `response` 6, V8 and P24; to let the approval wait would change the post rule and V9. |
| **A reversal before the advice** | Waits in the slot (HR-L12) | Ends the approval at once, as `REVERSED` | A reversal before its request waits in the same way. Given up: an approval that was taken back in full and is never advised stays `PENDING`. No money is concerned. To end it at once would give the release rule a second state to act on, and change VP2 and B19. |
| **The network's limits after a reversal** | Not given back | Count and sum of the day lowered | A leg writes one slot, and the counters are on another. They end with the day, and the error is toward fewer approvals. |
| **A part that the final one overtook** | Posted, `AFTER_END` | Posted without a flag | Telling the two apart needs an order on the records that the merchant's side vouches for. |
| **A second final part** | A bit of `legs`, set at intake | A flag set at settlement | Both can arrive in one window, where neither comes after the end. |
| **A reversal above the approval** | Kept as it was named; the approval stands at 0 | Cut to the requested amount; dead-lettered | The request may not have arrived when the reversal does, so intake cannot judge the amount. The excess stays visible. |
| **`purchases` of a statement** | What the steps of the cycle posted | `posted` of the approvals posted to in the cycle | An approval posted to in two cycles would be charged twice, and the statement would not add up to its balance. |
| **Where credit returns** | At the next settlement step | At intake of the reversal | A leg writes one slot. Open-to-buy is on another. |

## 14. Requirement Lines

The lines are in `approval-parts-specs.md`; the numbers stand for `NC-GYM-CARD-RULES-LIFE-…`.

| Section | Lines |
|---|---|
| §1, equal to version 6 | 039 |
| §3, the run parameters | 038, 040 |
| §4, the records | 041 to 044, 045 to 049, 050, 051, 052 to 053 |
| §5, the slot | 054 to 059 |
| §6, a part | 060 to 066 |
| §6, a reversal | 067 to 069 |
| §6, what intake leaves alone | 070, 071 |
| §7, order of the rules, and *Confirm* | 072 to 074, 117 |
| §7, *Post* | 075 to 084 |
| §7, *Release* | 085 to 090 |
| §7, *Over-clearing* | 091 to 093 |
| §7 and §7.1, before the advice | 118 a part, 119 a reversal |
| §7, *Expire*, and what a step leaves alone | 094 to 096 |
| §7.2, statements | 097, 098 |
| §8, V8, V9, V11, V18 and V27 | 099 to 103 |
| §8, VP1 to VP8 | 104 to 111 |
| §8, streams without a flag | 112 |
| §8, the checker | 113 to 116 |

## 15. Open Questions

1. Whether a repeated number with other contents should leave a mark in the slot.
2. Whether an issuer that posts a first partial clearing without an authorization on file, and then receives the network's advice, places a hold for the rest. No source read here says so. If it always does, the first part should count as the news (§13).
