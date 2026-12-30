---
node: card-year
---

# Decision: Stand-In Completed

**Status: draft for decision. Nothing described here is built, and no option is chosen until Julian chooses it.**

## 1. Context

When an issuer is down or slow, the network answers in its place, within limits, and reports to the issuer afterwards. Rules version 6 defines that. It leaves these things simpler than they are:

- The limits begin again at every midnight, however long the issuer is silent.
- An issuer that answers too late has no answer at all. That both parties answered one request cannot happen, so no test attacks it.
- A report that is lost leaves no trace, and one that names a wrong amount passes unnoticed.
- The shop always gets the answer. In reality an answer can fail to reach it, and the shop then takes its request back.

How a year changes from version 5 to version 6 while it runs is a separate matter (`year-change.md`); neither page needs the other.

Words are used as the leaves define them: *leg*, *window*, *settlement step*, *approval*, *hold*, *decision log* in `../rules/rules-design.md` §1.1, *barrier* and *clean barrier* in its §7; *part*, *final part* and *reversal* in the rules of version 7. The *report* is what version 6 calls the advice. Seven more are used here:

| Word | Meaning |
|---|---|
| Late | Of an answer: it takes longer than the timer, or never comes |
| Network's answer | What the network told the shop for a late request: yes or no |
| Late answer | What the issuer decided on that request, when it arrives after the timer |
| Block | Up to four days in a row over which the limits add up for one account |
| Beyond the log | Of a request: its window already has sixteen others. It gets no entry in the decision log, and nothing is sent to the shop |
| Known to the issuer | Of an approval by the network: it has been reported, or the issuer's late answer was yes |
| Break | A comparison of the two parties' figures that does not agree |

**What published text says**

| Source | State | What it settles |
|---|---|---|
| Transaction Processing Rules (Mastercard), edition of 9 June 2026: rule 2.2.2, global text and the addition for the United States; rule 2.3; the definition of the Stand-In Processing Service | read as text | Below |
| The same, rule 2.4.2, global text, Europe and United States | read as text | How an issuer's failures are measured |
| The same, rules 2.11.1, 2.11.2, 2.11.4, 3.15.1 | read as text | What the shop's side does when no answer reaches the terminal; how fast a reversal frees a hold; that a late charge can be accepted |
| Form 041f of the same network, with its default limits; the guide whose Appendix E has the message timers | not opened. Both appear to be for members only | nothing. What would rest on them is a house rule |
| Any other network's rules on stand-in | not opened | nothing |

In substance:

- **When the service answers:** only when the issuer is unavailable, when the request cannot be delivered to it, or when it exceeds the response time (definition). An answer that is too late sends the request to stand-in or to another provider the issuer has named (2.3).
- **Who bears it:** the issuer is liable for everything the service approves (2.2.2).
- **Limits.** For all programs the global text speaks of *daily* limits, which it calls accumulative; an issuer may set them above the network's defaults. For a credit card in the United States they stand at or above defaults that are not printed. Only for three kinds of debit card does the text print figures, for days 1 to 4. They are the lowest limits an issuer may choose. They protect the cardholder's purchases, and say nothing about how high a sensible limit is:

| Debit card in the United States | Least number, days 1, 2, 3, 4 | Recommended number | Least amount |
|---|---|---|---|
| standard | 4, 6, 6, 6 | 6, 12, 18, 24 | $50, $100, $150, $200 |
| enhanced | 4, 6, 6, 6 | 6, 12, 18, 24 | $100, $200, $300, $400 |
| business and professional | 4, 6, 6, 6 | 4, 6, 6, 6 | $750, $1,000, $1,000, $1,000 |

- **Failures.** Unavailable, malfunction and too late are added into one rate. The European text names a response code for each of three, and sums them (2.4.2).
- **No answer at the shop.** The shop's bank must support a reversal of the full amount whenever it cannot pass an answer to the terminal (2.11.1). For purchases by a single message, the terminal times out and sends the reversal by itself (2.11.4).

**What was not found:** when day 1 of a limit begins and what follows day 4; how an issuer learns of a stand-in answer, or that its own came too late; what happens to a late answer; which of two different answers holds. No page of Regulation Z was looked for; the area is about messages between banks.

**No change to the engine is needed.** An operator reads its own bytes of one slot, and the settlement step reads and writes the whole table; everything below stays within that.

## 2. Criteria

The first two are gates.

- **G1, no change to the engine** (inherited, `intake-and-settlement.md`).
- **G2, earlier versions keep every byte.**
- **K1, no cardholder is refused because of a purchase that never took place,** for longer than the messages need.
- **K2, an attack that can fail lands with each part.**
- **K3, one outcome for every stream,** which the oracle can compute from the parameters and records alone.
- **K4, state bounded by the run parameters.** No queue of answers under way.
- **K5, the thinnest complete slice.**

**The room there is.** For this area: record kind 17; response codes 12 and 13; AUTH byte `38`, to be split. Byte `39` belongs to limits by entry method. AUTH is then full. Free and not given to any area: LEDGER `28..32` and `60..64`, `flags` bits 4 to 7 of APPROVAL, and part of WORLD `32..64`. `legs` is full.

## 3. The Choices

### Choice A. How do the limits add up over the days?

In version 6 one approval is at most $200, and a day has at most $500 and 5 approvals. All are house values.

**A1. Each day by itself.** Version 6: both counters go to 0 at every step that closes a day.

**A2. A block of days.** The first approval by the network opens a block and is on its day 1. The counters run through the block, and each day has its own limit for the *total so far*. The close of day 4 ends the block; the next approval opens a new one. Answers of the issuer in between change nothing.

**A3. The last days, always.** What was approved today, in the last two, three and four days must each be within its limit.

**A4. As long as the silence lasts.** As A2, but an answer in time ends the block *at once*, and after day 4 the limit of day 4 stays until such an answer comes.

**A5. Days without an answer.** As A2, but an answer in time after the block has opened ends it *at the next close of a day*. Only a day on which the issuer answered nothing for this account in time carries the count over.

| | A1 | A2 | A3 | A4 | A5 |
|---|---|---|---|---|---|
| Bytes on AUTH | none | the day, 3 bits | 20 bytes in place of 5: not there | 3 bits | 3 bits: day 1 to 4, and for days 1 to 3 whether an answer came in time; day 4 ends anyway |
| Parameters | two | eight | eight | eight | eight |
| Attack | none at an ordinary barrier: every image holds counters of 0 | counters above 0 at midnight barriers; a day lost or counted twice | the same | the same | the same, and the mark of an answer in time |

The same requests under each option. The limits are those of choice B: $500, $750, $750, $750 and 5, 8, 8, 8 approvals. The amounts are requests that the network must answer, in order. The issuer answers nothing in time unless the case says so.

| Case | A1 | A2 | A3 | A4 | A5 |
|---|---|---|---|---|---|
| L1. One day: $200, $200, $150 | $400 | $400 | $400 | $400 | $400 |
| L2. Four days, each $200, $200, $200 | **$1,600** | $600 | $600 | $600 | **$600** |
| L3. Four days, each six of $10 | **$200** | $80 | $80 | $80 | **$80** |
| L4. One day, four times $200, each followed by an answer in time | $400 | $400 | $400 | **$800** | $400 |
| L5. Day 1: $200, $200. Day 2: one answer in time. Day 4: $200, $200 | $800 | **$600** | $600 | $800 | $800 |
| L6. Day 1: $200, $200. Day 5: $200, $200 | $800 | $800 | $800 | **$600** | $800 |
| L7. Day 1: $20. Day 4: four times $200. Day 5: three times $200 | $820 | **$1,020** | $620 | $620 | **$1,020** |
| L8. Ten days, each $200, $200, $200 | **$4,000** | $1,800 | $1,800 | $600 | $1,800 |
| L9. Monday $200, $200, then an answer in time. Tuesday to Thursday silent, each $200, $200, $200 | $1,600 | **$600**, of which $200 in the three days of the outage | $600 | $1,000 | $1,000 |
| L10. Four days, each $200, $200, $200 and an answer in time | $1,600 | **$600** | $600 | $1,600 | $1,600 |

- **L2 and L8 are why to do it.** Under A1 a long outage lets one account take $400 or more every day, and nobody looks at whether it can pay.
- **L4 speaks against A4:** with an issuer that is slow and not down, there is no limit at all on the worst day.
- **L9 speaks against A2:** one slow answer on Monday uses up most of what is there for the real outage on Tuesday, and the cardholder is refused.
- **L10 is what A5 gives up:** for an issuer that answers something every day the limits are daily, as in version 6 and as the manual's global text has them.
- **L7 is a fault of A2 and A5:** room left over from quiet days is still there on day 4. Two days in a row can have $1,250 less one cent, against $1,000 in version 6; four in a row can have $2,250 less one cent, against $2,000, and only if the issuer answers in time on at least two of them. While it is silent throughout, four days have less than $1,500.

**Recommended: A5.** That day 1 is the day of the first approval, that days are those of midnight UTC, and how an answer in time counts are house rules.

**The byte.** Byte `38` holds the number of approvals in five bits and the block in three. A limit on the number is therefore at most 31, where version 6 accepts up to 255. The highest number in the printed tables is 24.

### Choice B. What are the figures?

**B1. Growing every day,** as the printed amounts and recommended numbers of the standard and enhanced debit cards do: $500, $1,000, $1,500, $2,000.
**B2. One step up, then level,** as all three printed rows of least *numbers* do, and the amounts of the business row: $500, $750, $750, $750, with 5, 8, 8, 8 approvals.

| Silent issuer | B1, with 5, 8, 8, 8 approvals | B2 |
|---|---|---|
| L1 | $400 | $400 |
| L2 | $1,600 | $600 |
| L3 | 8 approvals, $80 | 8 approvals, $80 |
| Four days, each $200, $200, $100 | $1,400 | $700 |

**Recommended: B2.** Under B1 the amounts of a silent four days come to what version 6 allows. No source gives a figure for a credit card; the network's default may well be above $500.

**The limits may not fall from one day to the next.** With $500 and then $300, an account that used $500 on day 1 would stand above its limit on day 2 without having done anything. A run with falling limits is refused.

### Choice C. Are the causes of a late answer told apart?

**C1. One case,** as in version 6.
**C2. Two outcomes:** no answer ever comes, or a late answer comes (choice D).
**C3. Three causes on the wire:** down, not delivered, too late.

For the issuer, "down" and "not delivered" are the same: it never saw the request. "Too late" is different: it has decided. No balance, hold or refusal could tell C3 from C2, and the manual adds the causes into one rate. **Recommended: C2.**

### Choice D. Is the late answer a record of its own?

**D1. No late answer.** Version 6.
**D2. Inside the request.** When the request says that the issuer answers too late, the issuer also decides at once, and keeps that. No new record.
**D3. A record, addressed to the account.** It stands in the stream where the answer arrives. It does not say yes or no: the issuer's operator decides when it reads the record, from its books at that moment.
**D4. The whole race.** An answer record and a timer record follow every request, and the one that stands first is the answer the shop gets.
**D5. A record, addressed to the approval.** The next settlement step decides from the account's credit.

| | D2 | D3 | D4 | D5 |
|---|---|---|---|---|
| Record kinds | none | one | two | one |
| Codes in the decision log | one | one | one for "waiting", and a second log, or a window close that keeps entries | none; a mark on the approval |
| A late answer after the step that closed the request's window | cannot happen | no effect | another way to keep it is needed | works |
| Is the credit reserved for the rest of the window? | yes | yes | yes | **no** |
| Output | the request | the request | the answer or timer record: a new meaning of egress | the request |
| Attack | a repeat | lost, repeated, before its request, across a step, another purchase in between | all of these, and the order of the two records | lost, repeated, late by days |

D4 adds a race. In a file written before the run its winner is the order of two records, which is the same comparison as that of an answer time with the timer. D5 also works across a step, and gives up the case that matters most, a second purchase in the same hour. **Recommended: D3.** With steps an hour apart, an answer that is ten seconds late crosses one about once in 360 times.

**What a late answer carries.** The payload of its request, and the amount. Nothing at intake can compare the two, since the log keeps no amount. The outcomes:

| The late answer | Outcome |
|---|---|
| Names the request's amount | The issuer decides: the account is open, it is not at its request limit, the credit left covers the amount |
| Names another amount | The issuer decides on *that* amount, and that amount is reserved until the step. The hold is the recorded amount, as everywhere. `recon_breaks` rises by 1 |
| Names another issuer than the account's | No effect |
| Belongs to a request that said that the issuer never answers | As any late answer. No rule compares the two records |
| Is repeated after a yes | No effect: the entry has changed |
| Is repeated after a no | Decided again. It can become a yes only by naming a smaller amount, or when the account has opened since; within a window nothing else frees credit |
| Stands before its request, after the step that closed the window, or belongs to no request, to one answered in time or refused before the network's limits, or to one beyond the log | No effect |

In a well-formed stream a late answer agrees with its request in every field, stands as long after it as the request says, and stands there at most once. It never goes to the shop, does not count against the request limit again, and touches none of the network's bytes.

**The request limit is approximate here, in both directions.** The account's count does not tell which request was the last one permitted. An account that stands at its limit gives a late no, also for the last permitted request. A request that the limit refused only because a higher number overtook it can get a late yes.

### Choice E. Whose answer stands, and what does a late yes do?

The shop has the network's answer, and the issuer is liable for it (2.2.2). So **the network's answer stands,** always. The question is what happens to the issuer's credit.

**E1. Nothing.** The issuer withdraws a late yes and waits for the report. The books are those of version 6.
**E2. A late yes reserves the credit,** also where the network refused, to the end of the hold's term.
**E3. As E2, and the network also reports refusals.** Such a report frees the credit.
**E4. A late yes reserves the credit only where the network had approved.** Where it had refused, the late yes has no effect.

An account has $500 left. `P` is the late request, `Q` a later one, answered in time. A hold lasts 7 days.

| Case | E1 | E2 | E3 | E4 |
|---|---|---|---|---|
| R1. `P` $200, yes from both. `Q` $400 in the same window | `Q` approved. After the report **$100 over** | `Q` refused, $300 left | as E2 | as E2 |
| R2. $100 left. `P` $200: network yes, issuer no. `Q` $80 | `Q` approved. After the report $180 over | the same | the same | the same |
| R3. `P` $250: network no, issuer yes. `Q` $400 the next day | approved | **refused** | approved, if the report came | approved |
| R4. As R3, the report lost | approved | **refused, for 7 days** | **refused, for 7 days** | approved |
| R5. As R3, `Q` in the same window | approved | **refused** | **refused** | approved |
| R6. `P` $200, yes from both, report lost. `Q` $450 on day 2, `P` charged on day 3 | `Q` approved. After the charge **$150 over**, `P` marked as charged without an approval | `Q` refused, no mark, $300 left | as E2 | as E2 |
| R7. As R1, the late answer lost | $100 over | as E1 | as E1 | as E1 |
| R8. As R3, but the cardholder tries again: $250 in time, then $20 | both approved, $230 left | $250 approved, **$20 refused** | as E2 until the report | both approved, $230 left |

**Which one fits depends on what the issuer is told, and that is not known.** No text that was read says it.

| Is an issuer told at once that its answer was too late? | And what the network answered? | Then | And that changes |
|---|---|---|---|
| no | — | E3. It believes in its yes until a report corrects it | code 13 for "network no, issuer yes"; reports of refusals; a rule that frees the credit |
| yes | no | E1. It withdraws its yes and waits for the report | the record of the late answer has no effect any more and drops out, with kind 17 and code 12 |
| yes | yes | E4 | — |

**Recommended until a specialist answers: E4.** It avoids R3 to R5 and R8, in which a cardholder is refused because of a purchase that never took place, and keeps the gain of R1 and R6. It is also the cheapest to leave: E3 adds a code and a rule, E1 takes a record away. E4 needs one code, 12, for "yes from both". **Code 13 is needed under E3 alone,** and stays unused until question 9 is answered.

**Every pairing under E4.** $500 left unless stated, `P` $200.

| Network | Issuer's late answer | Response | After the step, before any report | Worked case |
|---|---|---|---|---|
| yes | yes, same amount | 12 | `OPEN`, hold | $200 reserved at once, then held. $300 left |
| yes | yes, another amount | 12 | `OPEN`, hold of the recorded amount; `recon_breaks` + 1 | names $150: $150 reserved in the window, then $200 held. $300 left |
| yes | no, same amount | 6 | `PENDING`, no hold | $100 left: a late no. $100 left until the report, then $100 over |
| yes | no, another amount | 6 | the same | names $600: a late no. $500 left until the report, then $300 |
| yes | none, or no effect | 6 | the same | $500 left until the report, then $300 |
| no | yes, same amount | 7 | `DECLINED` | `P` $250: nothing reserved, $500 left |
| no | yes, another amount | 7 | `DECLINED` | $50 left, `P` $200, names $1: nothing reserved, $50 left |
| no | no, same or another amount | 7 | `DECLINED` | $50 left, `P` $250: $50 left |
| no | none, or no effect | 7 | `DECLINED` | $500 left |
| yes or no, beyond the log | any | 15 | `DECLINED` | the shop hears nothing. If the network said yes, its count has risen by 1 and its sum by $200; choice F finds it |

A late yes to a refused request and a late no leave **no trace** in the table. That is stated, not repaired: neither changes a book.

**What can happen to it afterwards.** These are the rules of versions 4 and 7 as they stand. The only addition is that code 12 opens an approval without a report. "Known" is code 12, or code 6 with a report. The request is $200, with $500 left before it.

| Event | Known: `OPEN`, $300 left | Not known: `PENDING`, $500 left | Refused: `DECLINED`, $500 left |
|---|---|---|---|
| Report | code 12: only the bit. Code 6: this is what opened it | `OPEN` with hold, $300 left | only the bit |
| Charge of $200, final | `CLEARED`, no flag, $300 left | `CLEARED`, `NO_APPROVAL`, $300 left | `DECLINED`, `NO_APPROVAL`, $300 left |
| Charge of $80, more to follow | `OPEN`, hold $120, no flag, $300 left | `CLEARED`, `NO_APPROVAL`, $420 left; a further part also gets `AFTER_END` | `DECLINED`, `NO_APPROVAL`, $420 left |
| Charge of $230, final | `CLEARED`, `OVER_CLEARED`, $270 left | `CLEARED`, `NO_APPROVAL`, $270 left | `DECLINED`, `NO_APPROVAL`, $270 left |
| Charge and report in one window | — | confirmed, then posted: `CLEARED`, no flag, $300 left | `DECLINED`, `NO_APPROVAL`, $300 left |
| Report after the charge | only the bit | only the bit: no hold, the flag stays | only the bit |
| Reversal of $200 | `REVERSED`, $500 left | stays `PENDING`. When the report comes: `REVERSED` in the same step, $500 left | `DECLINED`, $500 left |
| Charge of $200 after that reversal | `REVERSED`, `AFTER_END` and `OVER_CLEARED`, $300 left | before the report: `CLEARED`, `NO_APPROVAL`, $300 left | `DECLINED`, `NO_APPROVAL`, $300 left |
| End of the 7 days | `EXPIRED`, $500 left | nothing: there is no hold | nothing |
| Charge of $200 after that | `EXPIRED`, `AFTER_END`, $300 left | as the charge above | as the charge above |

The order within a step is that of version 7: confirm, post, release, over-clearing, expire.

### Choice F. Does anybody notice a report that never came?

In version 6 an approval that waits for its report looks the same whether the report is lost or on its way. It can stay `PENDING` to the end of the run. Two more defects are counted nowhere: an approval beyond the log, and a disagreement between the two legs of a request that the network approved.

**F1. Nobody.** Version 6.
**F2. At the close of every day,** the network sends its count and sum, and the issuer compares.
**F3. When a block ends.** The same comparison, once per block.
**F4. As F3, and the issuer then reserves the credit** of every approval it had not heard of.

F2 compares while the issuer is still down: no report can have come, and every day of an outage would be a break. The network's figures are also totals of the block, not of the day. **Recommended: F3.** For an issuer that answers something every day a block lasts one day, and then F3 is F2.

- **The comparison.** At the step that ends a block, before the counters go to 0, settlement takes the account's approvals since the block opened and adds up those known to the issuer: number, and sum of the recorded amounts. If either differs from the network's, a break is counted, one per account and block.
- **The mark.** Each approval of the block with code 6 that is not reported by then gets a flag, `UNREPORTED`. It stays when the report comes later, so the approval can then be `OPEN` with a flag.

| Case, in one block | Network | Known to the issuer | Outcome |
|---|---|---|---|
| F-1. $200 and $100, both reported | 2, $300 | 2, $300 | no break |
| F-2. The report of $200 is lost | 2, $300 | 1, $100 | break; the $200 is marked |
| F-3. It comes a day after the block has ended | 2, $300 | 1, $100 | break; marked; hold placed when it comes |
| F-4. Yes from both on $200, its report lost | 2, $300 | 2, $300 | no break: the issuer knows |
| F-5. A seventeenth request in one window, $50, approved beyond the log | 3, $350 | 2, $300 | break; nothing to mark, the shop never heard an answer |
| F-6. The record leg of the $100 is lost | 2, $300 | 2, $200 | break in the sum |

**F4 is the realistic next step** and is not recommended here. It needs no more room, bounds the harm of a lost report, and leaves no approval waiting for ever. But it places a hold up to four days late, when most purchases have been charged, and it repairs the very failure that the attack is after. The mark comes first.

**What F3 needs:** two bytes on LEDGER, the number of the first request of the block; four on WORLD, the count of breaks; one bit of `flags`. If the room is not given, F1 stays and is stated.

### Choice G. What if a report names another amount?

**G1. Its amount is not used.** Version 6: the recorded amount is held.
**G2. It has no effect.** The issuer's operator compares it with the recorded amount, which stands in the same slot, and does not set the bit when they differ.
**G3. It counts and is marked.** There is no bit for it that the issuer's operator may write.

| Case: request $200, $500 left | G1 | G2 |
|---|---|---|
| Report of $200 | hold, $300 left | the same |
| Report of $150 | hold of $200, $300 left; nobody notices | no hold, $500 left; marked and counted at the end of the block |
| Report of $150, then the right one | hold | hold, from the right one |
| Report of $150, then a charge of $200 | no mark | `NO_APPROVAL`, $300 left |
| Report of $150 *before* the record leg | hold, once the leg is there | the same as G1: there is nothing to compare it with yet |

**Recommended: G2.** It needs no byte, and choice F makes it visible. Its price is that a damaged message costs the reservation. The last row is a gap, stated; no well-formed stream has it.

### Choice H. What if the answer does not reach the shop?

**H1. It always does.** Versions 1 to 15.
**H2. The shop's side sends a reversal of the whole amount,** as rule 2.11.1 requires. Version 7 has the message.

This is about every request, not only a late one. The rules need nothing new: which answers get lost is a matter of the generator. It draws a share of requests whose answer does not arrive. There is then no purchase and no charge, and a reversal follows, also when the answer was no, because the shop does not know it. The shop may ask again under a new number.

| Case: $200, $500 left | Outcome |
|---|---|
| H-1. Approved in time, reversal in the same window | held and freed in one step: $500 left, `REVERSED` |
| H-2. Reversal two windows later | $300 left until then, then $500 |
| H-3. Reversal lost | $300 left for 7 days, `EXPIRED`. The cardholder bears it |
| H-4. The network approved; the reversal comes before the report | `PENDING`, $500 left. The report opens and frees it in one step |
| H-5. The same, the report lost | `PENDING`, $500 left; marked when the block ends |
| H-6. Yes from both, then the reversal | as H-1 or H-2 |
| H-7. Refused, then the reversal | no change |
| H-8. The shop asks again, $200, before the reversal is settled | a second approval; $100 left until the step, then $300 |
| H-9. The shop charges all the same | posted, `AFTER_END` and `OVER_CLEARED`, $300 left |

**The network's limits are not given back.** A reversal is addressed to the approval and cannot reach the network's counters. Two purchases of $200 that failed at the shop leave $100 of day 1. **Recommended: H2,** with that stated.

**Card checks during stand-in** (2.2.2) are settled where the card's proof is checked: the rules of the front of the path let the network refuse a late request whose check failed, before its limits, with a code of their own. A late answer to such a request finds that code in the log and has no effect.

## 4. Recommended First Slice

One rules version, on top of reversal and parts and of the front of the path: A5, B2, C2, D3, E4, F3, G2, H2.

| Record | Kind | Addressed to | Amount and payload |
|---|---|---|---|
| Late answer | 17 | AUTH | those of its request |
| Report (`ADVICE`) | 7, as in version 6 | APPROVAL | unchanged; the amount is now compared |
| `REVERSAL` | 8, as in version 7 | APPROVAL | unchanged |

**Intake.** The network answers a late request as in version 6, with the limits of the block's day, or of day 1 when no block is open. An approval opens a block. An answer in time to a routed request marks an open block of day 1 to 3. The issuer's operator changes entry 6 to 12 on a late yes and adds the late answer's amount to the window's reserved sum.

**Settlement,** in this order and in the places of version 7's step:

1. Window close. Entry 12 counts among the issuer's approvals where the reserved sum is compared with the recorded amounts. If a block has opened in this window, the window's first request number, plus 1, is noted on LEDGER.
2. Approvals. Code 12 confirms like code 1.
3. A step that closes `k` days, `k` at least 1: an open block moves on by `k`. If it passes day 4 or carries the mark, the comparison of choice F is made, and sum, number, day and noted number become 0. This replaces the daily reset.

**A missing midnight step.** The day of the block is stored, so within a block a late step gives nobody a second day's limits: the requests after midnight are judged by the limits of the day before, and the late step moves the block on. **At the end of a block it does.**

| Case | Outcome |
|---|---|
| M1. Day 1 silent, $200 and $200. No step at midnight. Day 2: $200, $200 before the late step, $200, $200 after it | before: refused, $600 is over $500. After: $600 in all, then refused. As with the step in place |
| M2. A block opened by $20 is on day 4. No step at the midnight after it. Day 5: four times $200 before the late step, three times after it | before: $600, from what day 4 had left. After: $400, from a new block. **$1,000 on one day** |
| M3. One step closes two days of a block on day 3 | day 5 is past day 4: the block ends once, with one comparison |
| M4. Day 1 with an answer in time, no step at midnight, day 2 silent | the late step ends the block |

M2 is bounded by one block's rest and one day 1, $1,250 less one cent. No generated stream lacks a midnight step.

**Invariants**

| Invariant | Holds at |
|---|---|
| Sum and number are within the limits of the block's day; day, number and sum are 0 together; the mark stands only with day 1 to 3; the noted request number is 0 when no block is open | every barrier, one table |
| Replaying the blocks gives exactly the stored sum, number, day and mark. The replay takes the network's approvals from egress (a leg that went out although its answer time is late), and the answers in time and the steps from the ingress | every barrier, **for an account that has had no late request beyond the log.** Such a request can have opened a block that no output shows |

The second cannot be read from the approvals alone. *Example:* sixteen requests in time in one window of day 1, then a seventeenth, late, for $1. The network approves it, and the block is open. On day 2, with no answer in time, three times $200 and once $100 are approved: $701, within $750. The approvals alone show a block that opens on day 2 and has $700 on its first day, over $500, in a right run. In that account the comparison of choice F counts a break when the block ends.

Both were tried with a short script on L1 to L10, M1 to M4 and 20,000 random streams with missing steps and requests beyond the log. In no account without such a request did the replay differ.

**Invariants of versions 4 to 7 that take another form:** V8, V11, V28, V17 and VP2 accept code 12 beside 1 and 6 (VP2 names only code 1 today and needs code 6 as well, as soon as versions 6 and 7 meet); V10 excludes it; V8 allows `UNREPORTED` on an `OPEN` approval with code 6; the lines that bound `flags` name the new bit; VS2 gives way to the first row above; VS3, counters of 0 after midnight, and VS4, the limits of one UTC day, no longer hold; VS5 reads 6, 7 or 12; VS6 gives way to the second row.

**Parameters.** A sum and a number for each of four days, none lower than the one before, each number at most 31. **The generator** needs silences longer than version 6's 86,400 seconds, or no block reaches day 3; a share of late answers and reports that are lost; a share of answers that do not reach the shop, and the delay of the reversal. A late answer needs no delay of its own: it follows its request by the request's answer time.

**What a statement shows.** Nothing new. A purchase is on it when it is charged, whoever approved it.

**Changing into this version in a running year** is not offered. The conditions are in `year-change.md`; byte `38` changes its layout, so a rule would have to say what day an open counter is on.

### What is needed

| | Needed |
|---|---|
| Record kind | 17 |
| Response code in the log | 12. Code 13 only under E3 |
| AUTH | byte `38`, split five and three |
| LEDGER | two bytes, for choice F; `28..30` or `60..62` |
| WORLD | four bytes, for choice F |
| APPROVAL | one bit of `flags`, for choice F |
| STATEMENT, `legs`, masks, operators, slot kinds | none |

### What the neighbours need to do, and what is needed from them

| Area | Need |
|---|---|
| Request limit | Its operator tells, on a late answer, whether the account stands at its limit, and counts nothing |
| Stand-in | The daily reset, the comparison of approvals that leaves code 6 out, and the amount of the report that is not used hold below this version |
| Reversal and parts | `REVERSED` with code 6 or 12 |
| Front of the path | Its check runs on the late answer too, which carries the same proof as its request; that is no second use of the proof |
| Disputes | A charge marked `NO_APPROVAL` can be one that the network refused. A late yes of the issuer leaves no trace there |
| Tokens | A late yes takes from what is left on a virtual card, as an approval does |
| Kinds of authorization | A late answer to an extending request concerns the amount that request adds |
| Limits by entry method | They stay daily or per cycle, as that area has them. They do not run with the block |
| Interest, refunds, credit balance, second rate, chargebacks | Nothing |

### What is given up

- **The race in time.** "Late" is a number in the request. Two records never compete for being first (D4).
- **A late answer after the settlement step** has no effect. D5 could add it, with a mark on the approval.
- **A trace of a late no, or of a late yes to a refused request.** Code 13 could give the second.
- **Reports of refusals.** They would change no book under E4.
- **The cause of a silence,** and a rate of failures.
- **A repair of a lost report** (F4), and any notice inside the table that a report which names a wrong amount came at all.
- **An open block at the end of the year** is not compared.
- **Limits by kind of merchant,** blocks on ranges of cards, another provider in the network's place, a refusal because of fraud seen on many cards. Each is an area of its own.

All of these could be added in a later version.

## 5. The Attack That Lands with It

| Edge | Cases |
|---|---|
| Block | L1 to L10, M1 to M4; the last approval before midnight and the first after it; the only answer in time of a day directly before midnight, directly after it, and before the block opened, where it must not count; each limit met exactly and passed by one cent and by one approval |
| Late answer | each row of the two tables in D and of the pairings in E; directly before a step and directly after it |
| Credit | `Q` between `P` and its late answer, using the credit exactly, and one cent more; `Q` after it |
| Report | F-1 to F-6; the last report before the step that ends the block and the first after it; wrong by one cent; wrong, then right |
| Answer lost on the way to the shop | H-1 to H-9 |
| Kill | after a commit with a block on day 2, 3 and 4; between a late yes and the step; between the end of a block and a report that comes after it |

**What it brings to the proof.** In version 6 every image of a well-formed run holds counters of 0, so a program that never saves them passes a year of kills. With a block they stand above 0 at ordinary midnights, and a wrong one is counted by the comparison. Two answers to one request exist.

**What it does not bring.** In a well-formed stream every CHECKPOINT directly follows a settlement step. None lies between a request and its late answer, so no kill in a generated year can lose a late yes. Only streams with a CHECKPOINT inside a window test that.

**How it could pass while the feature is wrong**

1. **No block reaches day 2.** *Prevention:* a floor that requires, for each of days 2, 3 and 4, a compared barrier on it, and a request that the block refuses and a daily reset would approve; and for A5 one that is approved only because an answer in time had ended the block.
2. **The late answer never matters.** *Prevention:* floors for a `Q` that only a late yes refuses, and for a compared barrier inside a window with an entry 12 in the log, with a kill there.
3. **Every break is expected.** Lost reports are planted, so a count above 0 surprises nobody. *Prevention:* the count is compared with the oracle's, and one stream has reports that all arrive in time, none beyond the log, and must end with 0.
4. **Pipeline and oracle share a misreading of day 1.** *Prevention:* L1 to L10 and M1 to M4 as worked examples, written before either program.

Planted defects to be caught: a block that moves by one at a step that closes two days; one that an answer in time ends at once, or that an answer before its opening ends; a late yes that reserves twice, or reserves for a refused request; a late answer sent to the shop, or counted against the request limit; a comparison that reads the counters after they are set to 0; a mark on an approval that the issuer knew by its own late yes; a report with a wrong amount that opens a hold.

## 6. What Only Julian Can Decide

For a reader who does not know the project: the card year is a simulation of US credit card accounts with invented data, invented issuers and one set of rules. Messages are handled as they come. Once an hour a *settlement step* posts purchases and payments, and at midnight it closes the day. When an issuer does not answer a purchase request within 2 seconds, the network answers for it, blind to the account's credit, up to fixed limits, and *reports* that to the issuer later. Every case needs exactly one answer, because two independent programs must agree byte for byte. Rules are added in numbered versions, and an old version never changes. "Reversing later" therefore means a new version, and what is named is its extra cost. Questions 1 to 16 are for a payments specialist; 17 and 18 concern the project. **Questions 9 and 10 come first:** they decide what 11 means.

1. **While an issuer stays silent, do the network's limits for one account add up over up to four days, instead of starting afresh each midnight?** Recommended: yes.
   *Rests on:* the US tables for debit cards, which run over days 1 to 4. Against it: for all programs, credit cards included, the manual's global text says "daily" (2.2.2). *Reversing later:* cheap in the layout.
2. **Is day 1 the day of the first purchase that the network approves for that account?** Recommended: yes.
   *Rests on:* a house rule. The network does not know when the outage began for an account that asked nothing. *Reversing later:* moderate.
3. **Does the count end at the next midnight once the issuer has answered a request of that account in time?** Recommended: yes.
   *Rests on:* cases L4 and L9. If it ran on, one slow answer on Monday would use up most of the limit for an outage from Tuesday on; if it ended at once, a slow issuer would have no limit. *Reversing later:* moderate; no byte, other results.
4. **After the fourth day of silence, does the count start afresh although the issuer is still silent?** Recommended: yes.
   *Rests on:* a house rule. The tables end with day 4. Staying at the last limit is safer for the issuer and harder on the cardholder ($1,800 against $600 in ten days, L8). *Reversing later:* cheap.
5. **Are $500, $750, $750 and $750 sensible totals for days 1 to 4 of a silence?** Recommended: yes, as settings.
   *Rests on:* no source. Two of the three printed debit rows rise every day, one rises once. The network's default for credit cards is not public and may be higher. *Reversing later:* cheap, a setting.
6. **Are 5, 8, 8 and 8 sensible totals for the number of purchases?** Recommended: yes, as settings.
   *Rests on:* the shape of the least numbers in all three printed debit rows, 4, 6, 6, 6. *Reversing later:* cheap, a setting; at most 31.
7. **Is it enough to tell "no answer ever came" from "the answer came too late", without separating an issuer that is down from a request that was not delivered?** Recommended: yes.
   *Rests on:* the issuer knows nothing of the request in both; the manual adds the causes into one rate (2.4.2). *Reversing later:* cheap.
8. **When the issuer's own answer arrives after the network has answered, does the network's answer stand in every case?** Recommended: yes.
   *Rests on:* rule 2.2.2, liability, and the shop already having an answer. The case itself is not in the text. *Reversing later:* expensive.
9. **Is an issuer whose answer came too late told so at once?** Our assumption: yes.
   *Rests on:* nothing that was read. *If no:* it believes in its own yes, and blocks credit even for a purchase that the network refused, until a report corrects it (E3).
10. **Is it told at the same time what the network answered?** Our assumption: yes.
    *Rests on:* nothing that was read. *If no:* it withdraws its yes and waits for the report (E1), and the late answer drops out of the design.
11. **Does the issuer, on its late yes, reserve the credit at once where the network had approved, and nothing where the network had refused?** Recommended: yes.
    *Rests on:* questions 9 and 10, and cases R1 to R8. *Reversing later:* cheap in the layout, costly in results.
12. **Is a report that names another amount than the request disregarded, as if it had not come?** Recommended: yes.
    *Rests on:* a house rule. The other way, holding the requested amount, hides the disagreement. *Reversing later:* cheap.
13. **When a count ends, does the issuer compare the number and sum of the network's approvals with those it knows of, and mark the ones that were never reported?** Recommended: yes.
    *Rests on:* a house rule; the manual does not say how the two reconcile. *Reversing later:* cheap; six bytes and one bit fall out of use.
14. **Is it enough to mark them, without reserving the credit from then on?** Recommended: yes for this version.
    *Rests on:* choice F. A real issuer would probably reserve it. *Reversing later:* cheap, no byte.
15. **When the answer does not reach the shop, does the shop's side send a reversal of the full amount, whatever the answer was?** Recommended: yes.
    *Rests on:* rule 2.11.1. *Reversing later:* cheap.
16. **Does a purchase that was undone in this way still count against the network's limit?** Recommended: yes, stated.
    *Rests on:* room: the message cannot reach the network's count. *Reversing later:* expensive.
17. **Is the late answer a message of its own, although "too late" is decided by a number in the request and not by a race of two messages?** Recommended: yes.
    *Rests on:* a run being a function of a file that is complete before it starts. *Reversing later:* expensive.
18. **Does a late answer have no effect when the next settlement step, which can be seconds away and is at most an hour away, comes before it?** Recommended: yes, stated.
    *Rests on:* choice D; about one in 360 at ten seconds. *Reversing later:* moderate, a mark on the approval.
