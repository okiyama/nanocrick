---
parent: rules
prefix: NC-GYM-CARD-RULES-LIFE
---

# rules — Estimates and Extending Requests (rules version 13)

Parent: `rules-design.md`, which this document extends and whose terms it uses
Stands on: `approval-life-design.md` (rules version 4, the expiry of an approval), `mid-year-rule-design.md` (rules version 5, the request limit), `stand-in-design.md` (rules version 6, the network answers for a late issuer), `approval-parts-design.md` (rules version 7, reversal and clearing in parts), `refunds-design.md` (rules version 9), `front-of-path-design.md` (rules version 10, how a card was presented), `tokens-design.md` (rules version 12, numbers)
Extended by: `stand-in-complete-design.md` (rules version 17), `entry-limits-design.md` (rules version 20), `card-numbers-design.md` (rules version 21)
Specs: `approval-kinds-specs.md` (`NC-GYM-CARD-RULES-LIFE`, from 131 on)
Examples: `approval-kinds-examples.md`
Decision: `../decisions/authorization-kinds.md`

## 1. Context

A shop asks for the exact price and sends its claim within days. A hotel asks at check-in for what the stay may cost, may ask again when the guest stays longer, and claims weeks later. Up to version 12 the card year treats both alike: an approval holds its amount for one term, by default seven days, and nothing extends it. The hold for a long stay ends while the guest is still there, the credit is spent elsewhere, and the hotel's claim comes on top.

Version 13 lets a request say what it is:

- **A final request** asks for the amount that will be claimed. Its hold has the term that every hold had before, `HOLD_DAYS`.
- **An estimate** asks for an amount that may still change. Its hold has a term of its own, `ESTIMATE_DAYS`, by default 30 days.
- **An extending request** names an earlier request of the same account. It joins the approval of that one, adds its amount, which can be 0, and starts the term of an estimate again.

However often it is extended, an estimate ends when its longest life is over, `ESTIMATE_LIFE_DAYS`, by default 90 days.

Together these requests are one *purchase*, and the claims for a purchase can come under the number of any of them. **One rule governs the money: what is claimed or taken back under one number of a purchase uses up what is held under the others, and a final part ends every hold of the purchase.** Without it an approval that has ended and the request that renewed it would know nothing of each other. A merchant that does what the network asks, a new request for the full amount and a claim under the first number, would leave the cardholder with a hold beside the posting it was for (example W1).

Version 13 adds three payload bytes to the two legs of a request, two fields of four bytes together on an approval, two bits of `legs`, one state, one flag and two run parameters. It adds no record kind, no response code and no reason code, and it changes no byte of AUTH, LEDGER, STATEMENT or WORLD. "Version 13" as a mark means every run with `R >= 13`, as `rules-design.md` §1 says for the other versions.

**A stream without a mark has the outcome it had.** A run with `R = 12` and one with `R = 13` over the same stream, with the same `RUN_TAG` and the same other parameters, are equal in every byte of the table and of both outputs when no authorization leg has a byte other than 0 in the three new places and no advice the amount 0, whatever the two new parameters are (example X3).

**A change into version 13 inside a run is possible and not offered.** It is possible because the version adds no kind of slot, because every value that stands in a table of version 12 means the same in version 13, and because a 0 in the new places says something true: no approval of the first part is an estimate, and none was extended. A marked request that came before the change was dead-lettered and stays so. It is not offered because no stream, no comparison and no planted fault looks at such a change. So version 13 is a version for a whole run. A program that is asked to apply another version to a stream whose manifest names 13, or 13 to any other stream, refuses (`NC-GYM-CARD-RULES-SWITCH-037`). In a run that changes from version 4 to 5 a mark is dead-lettered on both sides of the change, so no estimate can be open across it (example X5).

## 2. Terms

| Term | Meaning |
|---|---|
| Final request, estimate, extending request | A request whose record leg has `kind` 0, 1 or 2 (§4) |
| First approval | Of a request that extends nothing: its own approval. Of an extending request: the first approval of the request it names |
| Purchase | All approvals of an account with one first approval |
| Bearer | The open approval of a purchase that extending requests join (§7.1) |
| Join | Of an extending request: to hand its amount and its hold to the bearer and be finished |
| Stand by itself | Of an extending request: to keep a hold and a term of its own, because it cannot join |
| Excess | Of an approval: what is claimed and reversed under its number beyond its `request_amount` |
| What is left | Of an open approval: its `request_amount` less what is claimed and reversed under its number |
| Closed | Of a purchase: a final part was taken under one of its numbers, or a claim was posted to one that has no approval yet |
| Longest life | The time after which an estimate ends whatever extends it |

*Part*, *final part*, *reversed total*, *stands at* and *rest* are those of `approval-parts-design.md` §2. A claim is what the parts of a number add up to.

## 3. Run Parameters

| Name | Meaning | Accepted | Default in a manifest |
|---|---|---|---|
| `ESTIMATE_DAYS` | term of an estimate | `1 ..= 3,660` | 30 |
| `ESTIMATE_LIFE_DAYS` | longest life of an estimate, from the end of the day in which it was confirmed | `1 ..= 3,660` | 90 |

`HOLD_DAYS` is the term of a final request. Nothing orders the three: a longest life below the term simply ends every estimate earlier (example N6). A manifest of version 13 states both values. Below version 13 they are no parameters. The bound of version 7 on `N`, `1 ..= 2,047`, holds.

## 4. Records

The payload of an `AUTH_DECIDE` and of an `AUTH_RECORD` gains two fields:

| Payload off | Type | Field | Meaning |
|---|---|---|---|
| 16 | 16 × u8 | — | `answer_ms` and the presentation, as in version 10 (`front-of-path-design.md` §2) |
| 32 | u8 | — | zero |
| 33 | u8 | `kind` | 0 final request, 1 estimate, 2 extending request |
| 34 | u16 | `first` | of an extending request: the number of the request it extends; otherwise 0 |
| 36 | 28 × u8 | — | zero |

`primary_value` of an extending request is what it adds, from 0 on. For every other request it is at least 1. An `ADVICE` may carry 0 as well, since the network can approve an extending request for 0. The advice says nothing of a kind, so the check does not ask what it is about.

A leg that passes the host checks is dead-lettered with reason 11 and `dlq_op_index = 0`, and changes nothing, in these cases beside those of `rules-design.md` §3.4: a `kind` above 2; a `first` other than 0 on a request that extends nothing; a `first` that is not below the request's own number; an amount of 0 on a request that extends nothing; another byte that has to be zero (example X1). A request can therefore name neither itself nor a later one. The numbers fall along a chain of names, so it ends.

The kinds of record are those of version 12, and any other is rejected. Everything else is accepted: a request that names one which was never received, was declined, has ended or belongs to another merchant. `card.edge`, which makes these checks, sees no slot.

**The record leg decides.** When the two legs of a request carry different marks, the approval follows its first accepted `AUTH_RECORD`, as it does for the amount. The mark on the other leg matters for one thing, that an amount of 0 is allowed.

**Nobody checks the mark.** A shop that marks every sale as an estimate ties up its customers' credit 23 days longer. The network advises acquirers how to mark and the card year has no party that would object.

## 5. The APPROVAL Slot

| Off | Type | Field | By | In version 13 |
|---|---|---|---|---|
| 0 | u8 | `legs` | I, S | bit 6 `ESTIMATE`: the approval counts as an estimate; set at intake on an estimate and on an extending request, and by a step in two cases (§7.2, §7.5). Bit 7 `EXTENDING`: the approval of an extending request |
| 4 | u32 | `request_amount` | I, S | what is approved for this number now. A join raises it, §7.4 moves it between the numbers of a purchase, and §7.5 lowers it at the end of an estimate |
| 44 | u16 | `first_number` | I | of an extending request: the number it names, plus 1. 0: none |
| 46 | u16 | `first_day` | S | of an estimate that was extended: the whole days from `OPEN_NS` to the end of the day in which it was confirmed. 0: never extended |
| 48 | u8 | `state` | S | 6 `SERVED`: finished because of another number of the purchase, or an extending request that joined or found nothing |
| 50 | u8 | `flags` | S | bit 3 `UNMATCHED`: approved, and nothing was held or extended for it |

The other fields keep their meaning. `settled_s` of an open estimate is the step from which its present term runs.

`PENDING` can move to every other state and `OPEN` to `CLEARED`, `EXPIRED`, `REVERSED` and `SERVED`. The four and `DECLINED` are final: `state` never changes again, while a claim that comes later is posted and can set flags.

**What was first asked is not on the slot** of an estimate that was extended, declined or has ended. The records have it, and egress has it for every approved request.

`first_number` lies in bytes that `card.limit` writes (`rules-design.md` §4.1). It is written while it is 0, whether or not the slot has its record, so the first number that any accepted record names stays. A second record with a mark, after an unmarked first one, leaves a number on a slot whose bit 7 is clear. No rule reads it there (example E14).

## 6. Intake

**The credit decision** is the one of version 5 with one exception. An `AUTH_DECIDE` of amount 0 that passes the tests for route, open account and request limit is approved without a look at the open-to-buy. It asks for no credit that was not granted before, and declining it on an account that is over its limit would free the hold for someone else while the merchant's claim still comes (example E8).

**The request limit counts an extending request like any other,** also one of amount 0. When a request is answered nobody can see whether what it names is still open, so a limit that did not count extensions could be passed with the mark alone (example Q2). The price is that an account at its limit can lose a hold (example Q1).

**`AUTH_RECORD`** sets bit 6 of `legs` for `kind` 1 and 2 and bit 7 for `kind` 2, together with bit 0, and writes `first_number`. A repeat changes nothing, so it neither adds an amount nor renews a term (example E7).

## 7. Settlement

The step keeps the order of `rules-design.md` §6.1. What it does for the approvals of an account is no longer done approval by approval: each of eight rules is applied to all approvals of the account before the next one begins.

| Rule | In version 13 |
|---|---|
| Confirm | as before. A declined estimate or extending request gets `request_amount` 0 |
| Join | new: extending requests hand their amounts to the bearer (§7.1) |
| Convert | new: an ended first approval counts as an estimate once an extension stands for it (§7.2) |
| Post | as in version 7, but `AFTER_END` only when no request of the purchase is open (§7.3) |
| Settle | new: claims and reversals are set against the holds of the other numbers (§7.4) |
| Release | as in version 7, and a closed purchase holds nothing (§7.5) |
| Over-clearing | as in version 7, also for `SERVED` |
| Expire | by the kind of the approval and by the longest life (§7.5) |

For an approval that nothing marks or extends the rules read no other approval, and the order gives the table that version 7 gives.

### 7.1 Join

The *bearer* of a purchase is its lowest-numbered approval that is open after *Confirm*, has a `request_amount` other than 0 and does not end in this very step whatever joins it. The last condition excludes an estimate whose longest life this step ends, and a final request whose term this step ends. What joined there would be released in the step that confirms it, and an approved amount would never have been held (examples E12, N4).

Every other open extending request `x` of the purchase, in ascending number, joins the bearer when the `request_amount` of the two together is at most 99,999,999, the most that one `REVERSAL` can name:

- `request_amount` and `hold` of the bearer rise by the `request_amount` of `x`;
- `x` becomes `SERVED` with 0 in both fields and `settled_s = now`;
- a bearer that counts as an estimate gets its `first_day`, if it has none yet, and a new start of its term: `settled_s` becomes the greater of its own and that of `x`, which for an `x` confirmed in this step is `now`.

**Only an estimate can be extended; a final request can be raised.** The amount of an extending request also joins a final bearer, whose hold rises and whose term stays as it was (example E10). The network knows a further request for a preauthorization alone, and the other rule would let one that names a final request stand by itself with 30 days of its own. Then one cent, asked for on the third day, would keep the purchase open for a month: a claim on day 20 would not be late, although the merchant had said that the amount was final and has seven days to claim it (example E17). An extension for 0 of a final request, or one for 0 where the purchase has no bearer, is finished and marked `UNMATCHED` (examples E11, W17).

An extending request for more than 0 that cannot join stands by itself, with a hold for its own amount and a term of an estimate. It is tried again in every later step, so one that came before the record of its first approval joins in the step that confirms that one, and the term counts from the later of the two (example W5). It can also be the bearer: a merchant that asked anew after the end of its first approval extends that new approval, whichever number of the purchase it names (example W20).

The step joins before it posts and before it looks for the end of a term. An extension that arrives in the last window of the term is in time, as a clearing is (example E3).

### 7.2 Convert

For the settling between numbers, the slot has to say what is approved *now*. An estimate keeps that promise by itself (§7.5). A final request does not: up to version 12 an approval that has ended or was declined goes on to show what was asked. So when an extending request stands in a purchase whose first approval is a final request that has ended or was declined, bit 6 of the first one is set, and its `request_amount` becomes 0 after a decline and what was claimed and reversed in time after an expiry (examples W15, W30). A final request that nothing extends keeps every byte.

### 7.3 Post

Everything claimed is posted, as in version 7. Whether a claim is late is a question about the purchase: on an approval that has ended, `AFTER_END` is set when no request of its purchase is open after *Join*. The network counts the time for a claim from the latest approval (rule 3.15.1), so a claim under a first number whose own term is long over is in time while a later approval is open (examples W1, W2).

### 7.4 Settle

Two things are done for each purchase. Only `request_amount` changes, and in the sum over the purchase nothing is lost.

1. **The full amount after the end.** An approval that has expired counts for nothing, and the network asks the merchant to request the full amount again (rule 2.9). When an extending request begins to stand in this step, an approval of the purchase has expired and none was open before the step, its amount is read as the whole purchase. What was claimed before under the ended numbers is taken out of it. A merchant that has claimed 10,000 and asks for 40,000 anew has 30,000 held (example W18). What was reversed before is not: a reversal that comes after the end takes back an approval that counts for nothing any more, and takes nothing from the one that the merchant is given afterwards (examples W32 to W34).

   This holds for a number that has *expired*, and for no other. A number that ended as `REVERSED` or `CLEARED` was used up, and a request that comes after it is for more and not for the full amount. What such a number has beyond its approval is then taken from the new request by the second rule, also when a reversal that came before the request is the cause (example W37). The slot has the sums of what was claimed and what was reversed and not their order, so it cannot say which of the two went beyond the approval. The same slot also comes from a claim above what was left, which the new request is to cover (example W38). To spare the hold in the one case would be to hold an amount beside its claim in the other, and the requests of the purchase would no longer add up to what was approved (VK10).
2. **Excess against holds.** For each number with an excess, in ascending order, the excess is taken from what is left of the open approvals of the other numbers, the lowest first. The amount moves from the one `request_amount` to the other.

An approval that is `PENDING` or was claimed without an approval has no excess. Its record is still to come and would overwrite what was moved.

### 7.5 Release, over-clearing and the end of a hold

**Release.** The rest of an open approval is what is left of it, but 0 when a final part was taken under its number or its purchase is closed. When the rest is 0 the approval ends, in this order:

| When the rest is 0 | State |
|---|---|
| something was left under its own number, which another number of the purchase closed | `SERVED` |
| something is posted under its number | `CLEARED` |
| the settling rule took an amount from it in this step | `SERVED` |
| otherwise | `REVERSED` |

**A number that joined can still have a posting.** The source lets every clearing of a purchase name its first number. A merchant that clears the extension under the extension's own number instead has it posted there: of an estimate of 15,000 under number 0 and an extension of 10,000 under number 1, cleared with 15,000 and 10,000 each under its own number, number 1 is `SERVED` with 10,000 `posted` (X4 of `versions-together-examples.md`). Refunds and disputes meet by number (`disputes-design.md` §13.1), so a refund of 25,000 that names number 0 and a dispute of 10,000 about number 1 are not seen as one: both are credited in full, 35,000 for a purchase of 25,000.

An extending request that this step confirmed and that is `SERVED` without having joined gets `UNMATCHED`. One that came after the final part is the usual case (example W10). One whose whole amount is used or freed in the very step that confirms it is marked as well, although it covered a claim (example W31).

**Over-clearing** compares `posted` with what the number stands at after the settling, so a claim that another number covers carries no `OVER_CLEARED`. On an estimate that has expired it asks only in a step that posts something to it. Its `request_amount` has come down to what was used in time, so a reversal of the rest that comes after the end would otherwise put a claim over that was covered when it was made (example R6).

**Expire.** At a step that closes at least one day an open approval ends

- when it is a final request and `now − settled_s >= HOLD_DAYS × 86,400`;
- when it counts as an estimate and `now − settled_s >= ESTIMATE_DAYS × 86,400`, or `now >= (d + ESTIMATE_LIFE_DAYS) × 86,400`, with `d` its `first_day`, or without one `settled_s` in days, rounded up.

The `request_amount` of an estimate that ends becomes what was claimed and reversed under it: the rest "deemed to be zero" of rule 2.8. The same is done to a final request that ends while another request of its purchase is open, and it counts as an estimate from then on (example E12).

### 7.6 Consequences

- **Credit is never lower because two holds stand for one purchase.** At a clean barrier no request of a purchase is open while another of its numbers has an excess, and none is open once the purchase is closed (VK6, VK7). One case is outside, and stated in §7.7.
- **Nothing claimed is refused.** Whatever a number of the purchase covers or does not cover, the claim is posted in full.
- **A reversal names a total for its number,** taken from the raised amount (example R1). Under an extending request's own number it takes back what that request added (example R2).
- **A declined extension changes nothing** (example E5).
- **"Approved" can be followed by nothing.** The answer goes out before the first approval can be seen. An extension that finds nothing to extend, or a closed purchase, is approved, holds nothing and is marked. The merchant is not told.
- **A part and a partial reversal renew nothing,** as in version 7. Only a join does.
- **The merchant is not compared** (example E15). Rule 2.9 matches by identifiers, and a clearing or a reversal is not compared by merchant either. An extension that names another merchant's approval by mistake raises or lengthens that one's hold, up to the longest life, and a final claim under its number ends it. No claim is lost by it.

### 7.7 What is stated and not closed

| Case | What happens | Until |
|---|---|---|
| **A claim under an extension's own number that comes before the record of that extension** (example W22) | Nothing in the table says yet whose extension it is. The claim is posted, and the hold of the first approval stands beside it | the step that receives the record. If it never comes, the end of the first approval's term |
| **A first request whose record never comes, while its extension stands** | A cancellation under the first number waits with it and does not reach the extension's hold | the end of the extension's own term |
| **A reversal under an ended number that comes in a later window than the new request for the full amount** | It is taken from the new hold, also when the merchant meant the old one (example W11). The two cannot be told apart: rule 2.11 has a merchant cancel under the first number. The hold can fall to 0, and the claim then carries `AFTER_END` and `OVER_CLEARED` | for good. The claim is posted in full |
| **The same in one window with the new request** | The table does not say which of the two came first. The reversal is read as one of the old approval, and the new hold stays whole (example W34) | the claim, a reversal to a higher total or under the new number, or the end of the term |
| **More taken back than was approved, or a claimed part taken back, under a number that ended as `REVERSED` or `CLEARED`, and then a further request** | The excess is taken from the new hold, 15,000 held of 25,000 in example W37 | for good. The claim is posted in full, and can carry `OVER_CLEARED` |
| **The same messages, one window apart**: a final request that expired, a late reversal that takes back a claimed part too, and a request for the full amount | In one window the first number counts as an estimate before *Over-clearing* asks, and its claim gets no flag. When the request comes one window later, the claim got `OVER_CLEARED` in the step of the reversal, and the request that covers it does not clear the flag. 30,000 final, 10,000 claimed in time, 25,000 taken back on 12 January at 09:10: with a request at 09:30 `flags` is 0, with one at 10:30 it is 2 | for good. The amounts are the same in both |
| **More taken back after the end than was left**, so that also a claimed part is reversed | The claim keeps its flags as they are. A final request would show `OVER_CLEARED` | for good |

The first is the only case in which a hold and a posting stand for one purchase. It needs a record leg that arrives more than one settlement step after the claim.

## 8. Days

### 8.1 When a hold ends

The term counts in seconds from the step that confirmed the approval or joined the last extension, and the hold ends at the first step at or after its end that closes a day. The network counts calendar days, with the day of the approval as day zero (§14).

| Request | Confirmed | Final, 7 days: hold ends | Estimate, 30 days: hold ends | By the calendar |
|---|---|---|---|---|
| 1 Jan 09:30 (D1) | 1 Jan 10:00 | 9 Jan 00:00 | 1 Feb 00:00 | the end of 8 Jan; the end of 31 Jan |
| 1 Jan 23:30 (D1) | 2 Jan 00:00 | 9 Jan 00:00 | 1 Feb 00:00 | the same |
| 1 Jan 09:30, its record on 3 Jan 12:20 (D2) | 3 Jan 13:00 | 11 Jan 00:00 | 3 Feb 00:00 | the same |
| 1 Jan 09:30, no TICK until 3 Jan 06:00 (D3) | 3 Jan 06:00 | 11 Jan 00:00 | 3 Feb 00:00 | the same |

**For a request that is confirmed in time the two counts agree,** for every settlement period that divides a day. The confirming step lies after 00:00 of the request's day and not after the 00:00 that ends it, and so does the same instant whole days later. A late record leg or a missing TICK lengthens the hold by the delay. That is in the merchant's favour, and the cardholder's credit returns later.

An extension can err the other way. One that is approved on the last day and recorded an hour after midnight finds the hold ended. The credit is free up to 30 days before the network requires it, and a claim is flagged that the network would call covered (example D4).

The timestamp of a record decides nothing. A leg stamped with a wrong day has the term of the step that confirms it.

**Whose day.** The card year closes its days at 00:00 UTC. No rule that was read names a calendar for purchases.

| Final request | In UTC the hold ends | By a day of US Central time it would end | Difference |
|---|---|---|---|
| 1 Jan 17:00 UTC, 11:00 Central | 9 Jan 00:00 UTC | 9 Jan 06:00 UTC | 6 hours earlier |
| 2 Jan 01:00 UTC, 1 Jan 19:00 Central | 10 Jan 00:00 UTC | 9 Jan 06:00 UTC | 18 hours later |

### 8.2 The longest life

It counts from the end of the day in which the first hold of the estimate was confirmed, and an estimate of 1 January therefore ends at 00:00 on 1 April, `(2 + 90) × 86,400 = 7,948,800`, if it is extended in time until then. With 1 January as day zero, 31 March is day 90.

| Extension | What happens |
|---|---|
| before the last window of day 90 (N3) | joins. The whole hold ends at the end of day 90, so the extension brings less than 30 days |
| in the last window of day 90 (N4) | cannot join an approval that ends in this step. With an amount it stands by itself, with a term and a life of its own; with 0 it finds nothing |
| on day 91 (N5) | with 0 it finds nothing. For the full amount it is an ordinary request for credit |

So a merchant can hold credit without end only by asking for it anew every 90 days, and each of these requests can be declined, because in between the cardholder has the credit back. With an extension for 0 every month and no longest life, 30,000 of 50,000 would be held all year without a credit decision after the first, and the cardholder would have nothing to dispute, because nothing is posted.

A standing request for more than 0 has asked for credit, so a life of its own is not a way around the rule.

## 9. What a Longer Term Does to Version 7's Cases

Marked as estimates, the requests of the 44 worked runs of `approval-parts-examples.md` that follow version 7 give the same posted cents in every one. In 24 nothing else changes either, and in two more (P17, B13) a declined request shows `request_amount` 0 and not what was asked. In seven (P20, B3, B5, B8, B14, B17, X1) a hold ends later than the last table of the example shows. In the other 11 the example itself comes out differently. All have a limit of 50,000 and a request of 30,000 of 1 January, whose hold ends on 1 February instead of 9 January:

| Example | As a final request | As an estimate | Free on 9 January, 12:00 |
|---|---|---|---|
| P4, P6, P9, P22: a part of 12,000 in time, then nothing | `EXPIRED` 9 Jan | `EXPIRED` 1 Feb | 38,000 / 20,000 |
| P13: 32 parts, 28,800 in all | `EXPIRED` 9 Jan | `EXPIRED` 1 Feb | 21,200 / 20,000 |
| P23: as P4, no TICK for a while | `EXPIRED` 10 Jan | `EXPIRED` 1 Feb | no step |
| B11: 10,000 taken back, then nothing | `EXPIRED` 9 Jan | `EXPIRED` 1 Feb | 50,000 / 30,000 |
| P5: parts on 4 and 10 January | `EXPIRED`, `AFTER_END` | `CLEARED`, no flag | 38,000 / 20,000 |
| P19: parts of 20,000 and 15,000 on 10 and 11 January | `EXPIRED`, `AFTER_END`, `OVER_CLEARED` | `CLEARED`, `OVER_CLEARED` | 50,000 / 20,000 |
| B12: all taken back on 10 January | `EXPIRED` | `REVERSED` 10 Jan | 50,000 / 20,000 |
| B15: a part, a reversal, a final part on 11 January | `EXPIRED`, `AFTER_END`, `OVER_CLEARED` | `CLEARED`, `OVER_CLEARED` | 38,000 / 20,000 |

What changes is how long unused credit is tied up, up to 23 days longer, and that a part within the month is not late. A merchant that forgets the rest of a split order costs the cardholder a month of credit and not a week.

The rules of version 7 hold inside the longer term: a part in its last window is in time and the rest expires in the same step (example R4), a part renews nothing, and a reversal carries the total after an extension raised the amount (example R1). One thing differs. A late part on an estimate always carries `OVER_CLEARED` beside `AFTER_END`, since nothing is approved any more beyond what was claimed in time (example R5). On a final request `AFTER_END` alone can stand there.

All requests of a purchase share nothing but the money: each number has its own 32 parts and its own reversed total.

## 10. Invariants

`rules-design.md` §7 says what a barrier is and when it is clean. V1 to V30, VL1 to VL5, VS1 to VS6, VP1 to VP8 and those of versions 8 to 12 hold in version 13, ten of them in this form:

| Id | In version 13 |
|---|---|
| V11 | `OVER_CLEARED` implies `CLEARED`, `EXPIRED`, `REVERSED` or `SERVED`, an approved `response`, `NO_APPROVAL` clear, and `posted` above what the approval stands at or bit 6 of `legs`. An extension that comes later can cover what was flagged, and no flag is ever cleared |
| V18 | `state` moves along the transitions of §5 |
| V26 | An open approval has not reached, at the last closed midnight, the end that §7.5 gives for its kind |
| V27 | `AFTER_END` implies `CLEARED`, `EXPIRED`, `REVERSED` or `SERVED`, and `posted` not 0 |
| V29 | An approval that is open at one barrier and `EXPIRED` at a later one ended no earlier than §7.5 allows from what the first shows |
| V30 | An approval that is open at two barriers has the same `settled_s` at both, or a greater one, bit 6 and a `first_day`, and then more approvals of its purchase are `SERVED` at the later one |
| VS2 | `standin_sum` is 0 when `standin_count` is. The other way round holds no longer: an extending request for 0 counts and adds nothing |
| VS4 | What the network approved on a day is taken from the record legs. `request_amount` can show more, because others joined, or less |
| VP2 | `REVERSED` implies an approved `response`, a `reversed_amount` other than 0, `reversed_amount + posted >= request_amount`, and `flags` 0 when `posted = 0`. With bit 6 clear `reversed_amount` alone reaches `request_amount`, and with something posted `AFTER_END` and `OVER_CLEARED` stand together |
| VP6 | as in version 7, for `SERVED` too. An estimate that has expired is flagged when `posted` is above its `request_amount` |

An approved `response` is `APPROVED`, `STANDIN_APPROVED` with an advice, or from version 17 on `STANDIN_CONFIRMED`.

V13 leaves out bytes 44 to 47 of APPROVAL as well. Ten are new:

| Id | Read from | Holds at | Invariant |
|---|---|---|---|
| VK1 | one table | every barrier | Bit 7 of `legs` implies bits 0 and 6 and a `first_number` other than 0; bit 6 implies bit 0; `first_number` is at most the approval's own number |
| VK2 | one table | every barrier | `SERVED` implies an approved `response`, no hold, `NO_APPROVAL` clear, and a purchase of two approvals or more |
| VK3 | one table | every barrier | `UNMATCHED` implies `SERVED` and bit 7 |
| VK4 | one table | every barrier | A `first_day` other than 0 implies bit 6, an approved request, a day not after `settled_s`, and another approval of the purchase that is `SERVED` with bit 7 |
| VK5 | one table | every barrier | `request_amount` is at most the greater of 99,999,999 and `clearing_amount + reversed_amount`, and at most the sum when an approval with bit 6 is `EXPIRED` or `DECLINED` |
| VK6 | one table | clean | No approval of a closed purchase is open |
| VK7 | one table | clean | While an approval of a purchase is open, no confirmed number of it has an excess |
| VK8 | two tables | every barrier | `first_day` and `first_number`, once written, stay |
| VK9 | one table and the ingress before the barrier | every barrier | Bits 6 and 7 and `first_number` are what the records say, bit 6 alone also where §7.2 or §7.5 sets it |
| VK10 | one table and the ingress before the barrier | every barrier | Over a purchase in which every approval was confirmed and none was declined, expired or claimed without an approval, the sum of `request_amount` is the sum of the amounts in its records |

**VK6 and VK7 are the money rule of §1**: no hold beside its posting. VK10 says that a join and the settling between numbers neither make nor lose credit.

No approval of a purchase carries one of the first three flags at any barrier when its claims and reversals name the first number, stand while a request of the purchase is open and the first approval is confirmed, and are never above what the merchant is approved for. That is the case in every well-formed stream (§12).

In a run with `R <= 12` a checker neither evaluates nor names VK1 to VK10.

## 11. What No Check Can See

- **Why a request was marked.** An estimate for a price that is known looks like an honest one.
- **That a merchant was told "approved" and got nothing** shows as `UNMATCHED`. That it was told so because its first approval had ended a minute before does not show.
- **Whether a claim that is flagged was late by the network's count.** §13 names the cases.
- **What was first asked for** (§5), and when an estimate was extended before the last time. `settled_s` has the last start of the term and `first_day` the first day.
- **A repeated extension under a new number** (example W6). It is a new request, and both amounts are held until the claim.
- **An extension that named the wrong purchase.** Its number was accepted.

**Wrong programs that satisfy every invariant.** The comparison with the oracle finds these, and the examples named state the right values. The list has those among 57 planted errors that no invariant noticed; it is not complete:

| Wrong rule | Example | Right | Wrong |
|---|---|---|---|
| a kind above 2 is a final request | X1 | `confirmed_holds` 30,000 | 40,000 |
| an extension for 0 is tested against the credit | E8 | `first_day` 2 | 0 |
| an extension for 0 passes the request limit too | Q1 | `response` 5 | 1 |
| an extension joins but does not renew the term | E1 | `settled_s` 1,764,000 | 122,400 |
| an extension that adds an amount renews nothing | E1 | `settled_s` 1,764,000 | 122,400 |
| an extension for 0 renews nothing | E2 | `settled_s` 1,764,000 | 122,400 |
| a final request is not raised | E10 | `request_amount` 40,000 | 30,000 |
| an extension joins only its first approval | W6 | `request_amount` 80,000 | 40,000 |
| an extension joins an approval that ends in this step | E12 | `legs` 65 | 1 |
| an extension in the last window of the term finds it over | E3 | `request_amount` 30,000 | 0 |
| an extension that has waited does not join its first approval | W5 | `request_amount` 40,000 | 30,000 |
| the greatest amount itself does not fit | E13 | `request_amount` 99,999,999 | 99,999,998 |
| the full amount comes on top of what is posted | W18 | `confirmed_holds` 30,000 | 40,000 |
| what was reversed before the full amount takes it away again | W32 | `confirmed_holds` 30,000 | 0 |
| a reversal after the end puts a claim made in time over | R6 | `flags` 0 | 2 |
| a claim under an ended number is late although another is open | E12 | `flags` 2 | 6 |
| a claim that another number covers is over | W1 | `flags` 0 | 2 |
| an extension that found nothing carries no mark | E11 | `flags` 8 | 0 |
| every extension for 0 is UNMATCHED | E3 | `flags` 0 | 8 |
| an extension for 0 of a final request counts as joined | E11 | `flags` 8 | 0 |
| the step posts before it joins | W24 | `request_amount` 40,000 | 38,000 |

## 12. Well-Formed Streams

A version 13 stream is well formed when it has the properties of `rules-design.md` §9, `mid-year-rule-design.md` §10.4 and `approval-parts-design.md` §10, with these additions and changes:

- An extending request names a request of the same merchant and category that extends nothing, is approved, and stands before it with an earlier time.
- It stands after both legs of that request and before a TICK that ends the hold of the purchase; or after that, and then it is for the full amount of the purchase, and a TICK stands between it and the final claim.
- Claims and reversals name the first request of the purchase. Each stands after both legs of the last approved request of the purchase before it and before any TICK that ends its hold.
- All parts and the reversed total together are at most what the merchant is approved for: the first amount and the added ones, or, after the end of a hold, the full amount last approved.

A merchant that takes more, claims late, sends an extension twice or claims under an extension's number is no part of a well-formed stream. It is a mutation (`../world/world-design.md` §21.5).

## 13. How the Area Meets the Others

| Area | Meeting point |
|---|---|
| Payments, minimum payment, late fee, interest | None. A hold is owed by nobody, and an extension moves no money. A cycle close, a payment and a join in one step do not touch each other's fields |
| Request limit | An extending request uses a place like any other |
| Stand-in | The network can approve an extending request while the issuer is silent, within its own limits, like any request: it knows no kinds and cannot see what is named. The issuer learns of it by the advice, and the request joins in the step that confirms it. So an advice may carry the amount 0 (§4), and the network's sum can be 0 while its count is not (§10, VS2). A claim that is posted under a first number whose advice has not come closes the purchase, and nothing is held for it |
| Stand-in over days, late answers | A block that ends compares the network's sum with the `request_amount` of the approvals of the block, and a join or the settling between numbers has changed these (§17). A late answer to an extension for 0 is accepted (`LIFE-218`). It is a yes like any other, except on an account that stands over its limit at that moment: there it is a late no (`STANDIN-129`), although the same answer in time would be a yes (`LIFE-154`). No money hangs on the difference. The network's approval stands, and the extension joins with its report |
| Merchant refunds | A refund is credited with or without an authorization. The announcement that a merchant can send before a refund is not modelled (§14.1) |
| Tokens and virtual card numbers | A virtual card for a single use ends at its first approval, and an extending request under it is refused with 9 like any other request. With an amount it would let a stolen number be used twice, since at intake a true extension cannot be told from a false one. One for 0 spends nothing; whether it should pass is open (§17). A stay needs a token or the card itself |
| Limits by entry method | An extending request takes its points like any other, one for 0 the same number. The *use* of a marked approval is its hold and what is posted. A join moves a hold from one approval to another, and `card_left` follows the use of each marked one, so between two marked approvals it moves nothing. An extension for 0 uses nothing and is not declined for a `card_left` below 0 (`ENTRY-017`) |
| Acquirers | A mark for a charge under another merchant than the approved one has to be judged by the number it names. An extension is not compared |
| Disputes and chargebacks | The kind, `OVER_CLEARED` and `AFTER_END` say whether a claim was covered and in time, which is what a chargeback for want of an authorization asks. **Need:** a claim of an estimate can be flagged `AFTER_END` or `OVER_CLEARED` although the network calls it in time or covered, in four cases: when the record of the extension came after the end of the hold (examples D4, W8), when the advice of it did, when the longest life cut the term short, and when a reversal meant for the old approval took the new hold (§7.7). The slot does not tell these claims from others. That area therefore has to read the records of the purchase, or to treat no claim of an estimate with an extending request as contestable for these flags alone |
| A change of version inside a run | Possible, and not offered (§1) |

The bytes 32 to 43 and 51 of APPROVAL, its byte 1, bit 2 of `legs` and bits 4 to 7 of `flags` are not used here.

**The evidence value covers the mark.** `kind` and `first` stand behind the 40 bytes of the message (`front-of-path-design.md` §4) wherever one of them is not 0 (`FRONT-012`), so whoever turns an estimate into a final request on its way, or the other way round, or lets an extending request name another one, makes the proof wrong. A request without kind and `first` has the message of 40 bytes that it has at version 12, and the same value (`LIFE-138`).

## 14. House Rules and Sources

| Id | Rule | Value |
|---|---|---|
| HR-K1 | Mark of a request | read from its record leg; a request without a mark is final |
| HR-K2 | Term by kind | `HOLD_DAYS` for a final request, `ESTIMATE_DAYS` for an estimate and for an extension that stands by itself |
| HR-K3 | Longest life of an estimate | `ESTIMATE_LIFE_DAYS`, by default 90 days from the end of the day in which it was confirmed. The rule and the number are the card year's own |
| HR-K4 | Extension for 0 | approved without a look at the credit |
| HR-K5 | Further request for a final one | adds its amount and renews nothing |
| HR-K6 | Extension that cannot join | stands by itself for its own amount; for 0, or after a final part, holds nothing and is marked |
| HR-K7 | Order of settling between numbers | the lowest number first, on both sides |
| HR-K8 | Full amount after an expiry | contains what was claimed before, and owes nothing to what was reversed before |
| HR-K9 | Merchant of an extension | not compared |
| HR-K10 | Late | only when no request of the purchase is open |

**What the source says.** The Transaction Processing Rules of Mastercard, edition of 9 June 2026, were read in their own text for this area (`../card-year-design.md` §8). In short:

| Rule | Substance |
|---|---|
| 2.5, 2.5.1 | An acquirer is advised to mark a request as a preauthorization when the amount is an estimate, or when the purchase may still not take place |
| 2.6 | A third kind for requests that say neither, with seven days, may no longer be used in any region |
| 2.7 | A final authorization is for the final amount, no cancellation is expected, and it is presented within seven calendar days for the amount authorized |
| 2.8 | The period of protection is 30 calendar days from the approval date for a preauthorization, seven for a final one, five for that of a refund. When it has ended the issuer releases the hold at the latest, and the approved amount counts as zero |
| 2.9 | A further preauthorization for the same purchase extends the period, for zero without another change, for more by raising the total. After the period has ended it has to be for the full amount. It carries the identifiers of the first request, and so does the claim. The issuer matches all approvals of the purchase to the claim and releases what it holds above the claim |
| 2.10.1.1, 2.11 | As in `approval-parts-design.md` §12 |
| 2.12 | An issuer that approves less than was asked: required for debit and prepaid cards, not for credit cards |
| 2.13.1, 2.13.2 | A request for a refund is marked as final and, in the United States, required since 1 October 2025. The issuer is advised to approve it when the account is open, to show it as pending and not to release the money before the clearing |
| 3.3.1 | For hotels, cruise lines and car hire the issuer holds no more than the total authorized, and the claim may not be above it. In the United States a tip of up to 30% may be added after some authorizations |
| 3.14, 3.14.1 | Refunds go to the card of the purchase. A table there lets the refund of some card-present purchases do without an authorization, against 2.13.1 |
| 3.15.1 | Presentment is counted from the latest approval date. A late claim is accepted when the account is in good standing or the purchase can otherwise be honored |
| Switch Rules, 16 December 2025, 5.4.6 | Every additional authorization, and the clearing, carry the identifiers of the first approved one. So the number decides what belongs together, and not the merchant |

Day zero is the day of the approval in one worked example only: approved on 1 June with seven days, to be completed by 8 June. It stands twice, in the additions to 2.9 for the United States and in those for Latin America (Brazil), both about debit transactions. Both say that a declined further request leaves the last approval valid, and that after the end of the period a new first request is needed, not a further one. Rule 2.13 counts the correction of a refund from a day zero too. For credit cards no sentence says either. The Mastercard Rules, edition of 1 December 2026, speak of these requests in passages for domestic transactions in China only and add nothing here.

No sentence of the rules names a greatest number of extensions or a longest total time. None says how an issuer answers an extension whose first approval it cannot find, whether one for zero may be declined for lack of credit, or whose calendar counts.

| Used for | Source | Grade |
|---|---|---|
| The rows above | Transaction Processing Rules, the rules named | read as text |
| What a hotel holds and what it charges can differ, and the charge is the transaction, on the day it is made | comment 55(b)(3)-4.iii, Supplement I to 12 CFR Part 1026: held $1,000, charged $1,100 | opened and verified |
| A charge above the amount held can pass the credit limit, and no fee may be taken for that without the cardholder's consent | comment 56(b)(2)-1.ii: held $1, charged $50 | opened and verified |

Regulation Z sets no length for a hold and knows no kinds of request.

### 14.1 Where the card year departs from the source

| Rule of the source | What the card year does |
|---|---|
| 2.5.1, 2.7: when a request is marked as which kind | Takes the mark as it comes and checks nothing |
| 2.7: a final authorization is claimed for its amount | Any amount is posted. More is flagged, less is not. The kind, the amount and what is posted are on the slot, so the difference can be read at any time |
| 2.8: calendar days from the approval date | Seconds from the confirming step, to the first step after them that closes a day (§8.1) |
| 2.9: a further request is a preauthorization, for the purchase of a preauthorization | A final request can be raised too, and cannot be extended (§7.1) |
| 2.9, 3.15.1: each extension brings a whole period from its approval | At most 90 days in all. After that a claim is flagged `AFTER_END` which 3.15.1 calls in time |
| 2.9: the claim carries the identifiers of the first request | A claim under any number of the purchase is taken |
| 2.9: after the period the request is for the full amount | Not checked. The amount is read as the full one, less what was claimed |
| 2.10.1.1: none may follow the final clearing | An extension after it is approved, holds nothing and is marked |
| 2.12: partial approval | None. The card year has credit cards only |
| 2.13.1, 2.13.2: the request for a refund and its period of five days | None. It moves no money: the issuer is to keep the money until the clearing. A refund is taken with or without one, which fits both of the source's statements on whether it is required. The cardholder sees no pending refund |
| 3.3.1: a tip above the approved amount | Posted, with `OVER_CLEARED`, which says "more than approved" and not "wrong" |

## 15. Decisions & Alternatives

The questions about the area as a whole are in `../decisions/authorization-kinds.md`.

| Decision | Chosen | Rejected | Why |
|---|---|---|---|
| **Where an added amount is kept** | In `request_amount` of the bearer | A field `added_amount` | No four bytes are free, and every rule on parts and reversals would get a new sum. Given up: the slot no longer shows what was first asked |
| **What the limit on a join compares** | The two `request_amount` | What the bearer stands at | A `REVERSAL` names a total. An approval of 140,000,000 of which 50,000,000 are reversed could not be taken back whole |
| **Whom an extension joins** | The lowest open approval of the purchase | The first approval alone | A merchant that asked anew after the end could otherwise never extend its new approval (W20) |
| **An approval that ends in this step** | Bears no join | Bears it and ends | The credit would be gone in the step that confirms the request |
| **What was claimed before the end** | Inside the full amount | Beside it | 10,000 posted and 40,000 held for a purchase of 40,000 (W18). The same claim one day later would be taken out of the hold |
| **What was reversed after an approval expired, before the new request** | Takes nothing from the new hold | Is an excess like a claim | A merchant that cancels an expired estimate late and asks for 30,000 anew would be told "approved" and have nothing held (W32) |
| **What was reversed under a number that ended as `REVERSED` or `CLEARED`, before the new request** | Is an excess like a claim | Takes nothing from the new hold | The slot of a late reversal (W37) is that of a claim above what was left (W38). There 5,000 would stay held beside a claim that is posted in full, and VK10 could be required only as bounds |
| **What was reversed after the new request** | Is taken from the new hold | Takes nothing from it, as it names an ended number | A cancellation under the first number, as rule 2.11 asks for it, would leave the hold for 30 days (W11) |
| **A further request for a final one** | Raises it and leaves the term | Stands by itself with a term of its own | One cent would make seven days into thirty (E17) |
| **Late** | A question about the purchase | About the number | Rule 3.15.1 counts from the latest approval (W2) |
| **Longest life** | Of every estimate | Of an extended one only | With a longest life below the term an extension would shorten the hold (N6) |
| **Where the moved amounts stand** | In `request_amount` of both numbers | In a field of its own for "covered elsewhere" | No byte is free, and "claimed more than approved" stays one comparison |
| **A flagged claim that an extension covers later** | Keeps its flags | The flags are cleared | No rule clears a flag. The form of V11 and VP2 pays for it |
| **A claim without a record** | Closes the purchase | Is set against the other holds | The record that may still come writes `request_amount`, and the account of what was moved would be lost |
| **How an approval ends that another number used up** | `SERVED` | `CLEARED` or `REVERSED` | Nothing was posted or reversed under its number, or not all of it |

## 16. Requirement Lines

The lines are in `approval-kinds-specs.md`; the numbers stand for `NC-GYM-CARD-RULES-LIFE-…`.

| Section | Lines |
|---|---|
| §3, the run parameters | 131 to 137 |
| §1, equal to version 12 | 138 |
| §4, the records | 139 to 147, 217 for an advice |
| §5, the slot | 148, 149, 151 to 153 |
| §6, intake | 154 to 162 |
| §7, order of the rules, and *Confirm* | 163 to 165 |
| §7.1, *Join* | 166 to 173 |
| §7.2, *Convert* | 174 and 175 |
| §7.3, *Post* | 176 and 177 |
| §7.4, *Settle* | 178 to 180 |
| §7.5, *Release*, *Over-clearing*, *Expire* | 181 to 188, 215 and 216 |
| §7, what a step leaves alone | 189 and 190 |
| §10, V11, V18, V26, V27, V29, V30, VP2 and VP6 | 191 to 198 |
| §10, VK1 to VK10 | 199 to 208 |
| §10, streams without a flag | 209 |
| §10, the checker | 210 to 213 |

## 17. Open Questions

1. Whether 90 days are long enough for honest stays that are claimed late, and whether a limit is wanted at all.
2. Whether an account over its credit limit should be able to extend a hold for 0.
3. Whether an extension should be compared with the merchant of the request it names.
4. Whether an issuer should look at the first approval before it answers an extension. That needs the approvals in sight at intake.
5. Whether an extending request for 0 should pass on a virtual card for a single use that is used up. It is refused with 9.
6. Where the comparison at the end of a block of stand-in (`STANDIN-151`) gets the recorded amounts of the approvals from. It should take them: it takes `request_amount`, so an extension of more than 0 that joined an approval outside its block shows as a break, and `WORLD.standin_breaks` is no sign of a lost report where requests are extended. No field has the amount after the join. What each way costs:

   | Way | Price |
   |---|---|
   | The recorded amount stays on the slot | 4 bytes of APPROVAL for each approval. None are free: 32 to 43 are held or used by other versions |
   | The sum of what joins and settlings have moved into and out of the open block, kept for the account | 4 bytes of AUTH or LEDGER, which are not free either, and a rule for each place that moves an amount |
   | Only the number of approvals is compared where the block has an extending request | No byte. A report that names a wrong amount, or comes for 0, is then not seen in such a block |
   | As it stands | No byte and no rule. Every extension for more than 0 that the network approves and that joins outside its block adds 1 |
