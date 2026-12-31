---
parent: rules
prefix: NC-GYM-CARD-RULES-ENTRY
---

# rules — Limits by Entry Method, and Giving Back to a Virtual Card (rules version 20)

Parent: `rules-design.md`, which this document extends and whose terms it uses
Stands on: `stand-in-complete-design.md` (rules version 17), `tokens-design.md` (rules version 12), `front-of-path-design.md` (rules version 10), `approval-parts-design.md` (rules version 7), `stand-in-design.md` (rules version 6), `mid-year-rule-design.md` (rules version 5), `approval-life-design.md` (rules version 4)
Specs: `entry-limits-specs.md` (`NC-GYM-CARD-RULES-ENTRY`)
Examples: `entry-limits-examples.md`; those with reversals and clearing in parts, which wait for a model of both: `entry-limits-waiting-examples.md`
Decision: `../decisions/entry-limits.md`
Models, streams and test vectors: `gym/card-year/third-model/entry-limits/`

## 1. Context

A chip proves with every purchase that the card is there. A stripe, a number typed in, a number in a merchant's file and a checkout without a confirmed authentication prove nothing: whoever knows the number can send them. Up to version 19 such a request is approved on credit alone.

Version 20 bounds what it can take. One purchase has a ceiling that depends on how the card was read, and all of them together use up points that an account gets anew in each cycle. A purchase that proves itself meets neither. Nor can a request without a proof carry any number it likes: one that leaps over sixteen numbers is dropped, because it would put the account out of service.

The version also changes what a virtual card is left with. Up to version 19 an approved amount is gone from it for good. In version 20 the amount left follows what was really used: it comes back when the charge is lower than the approval or the hold ends without a charge, and it falls when a charge is higher or comes late.

| Word | Meaning |
|---|---|
| Entry method | `entry_mode` of the request: 1 chip, 2 contactless, 3 swiped, 4 typed, 5 on file, 6 online |
| Limited | Of a request: these limits look at it. It is claimed, in time and routed, not out of reach, it has not been answered before, and it does not carry a token that is not good |
| Ceiling | The greatest amount of one limited request, by its entry method |
| Points; cost | What limited requests use up in a cycle; what one of them uses: 1, and 1 more for each full 100 dollars |
| Out of reach | Of a request: it is not proven, and its number is `network_next + 16` or more. `network_next` is the number after the highest that the network has seen |
| Entry test | Ceiling, request number and points together. A limited request passes or fails it |
| Marked | Of an approval: it was made with the virtual card |
| Use | Of an approval: its hold plus what is posted of it |
| Amount left | `card_left`: what the virtual card may still approve. In this version it can be below 0 |

*Routed*, *in time*, *late*, *overtaken* are those of `stand-in-design.md` §2, *proven* and *claimed* those of `front-of-path-design.md` §1, *block* and *late yes* those of `stand-in-complete-design.md` §2, *token*, *virtual card* and *good* those of `tokens-design.md` §1.

## 2. The Limits

### 2.1 Parameters

| Parameter | Example value | Accepted | Meaning |
|---|---|---|---|
| `ENTRY_MAX_SWIPED` | 50,000 | 0 to 99,999,999 | ceiling in cents for entry method 3 |
| `ENTRY_MAX_KEYED` | 20,000 | the same | for 4 |
| `ENTRY_MAX_ON_FILE` | 100,000 | the same | for 5 |
| `ENTRY_MAX_ONLINE` | 50,000 | the same | for 6 without a confirmed authentication |
| `ENTRY_POINTS` | 100 | 0 to 255 | points of an account in a cycle |

0 means that there is no such limit. With `ENTRY_POINTS` 0 no points are counted, and the request number does not matter either.

**Every value is an invention of this house.** No text that was read gives a figure that an issuer uses (§12). An issuer weighs the risk of each purchase; four amounts and one count are the least that can be tested.

### 2.2 The entry test

`card.network` makes it, for a limited request of `x` cents with the number `n`. The first row that applies decides.

| | Test | Outcome |
|---|---|---|
| 1 | the ceiling of its entry method is not 0 and `x` is greater | fails |
| 2 | points are limited and `n` is below `network_next`, the number after the highest that the network has seen | fails |
| 3 | points are limited and the points used plus `1 + x div 10,000` are more than `ENTRY_POINTS` | fails |
| 4 | otherwise | passes, and uses its points |

A request that fails uses nothing. So one that is too dear does not hinder a cheaper one after it (E03).

The points stand in AUTH byte `39`. The cost does not fit into a byte when the ceilings are off: a request of 999,999.99 dollars costs 10,000 points, and the sum has to be taken in wider numbers (E16).

**Why the request number matters.** The network keeps the points and cannot see the issuer's log, so it does not know whether a request with a low number was answered before. If it let such a request pass, a repeated record would use its points a second time. If it let it pass without points, a thief could count downwards and pay for the first request alone. It is refused and pays nothing. The price is an honest request that was overtaken on its way: it is declined (E08), as the request limit of version 5 declines it.

### 2.3 Who pays

| Request | Ceiling | Points |
|---|---|---|
| claimed, in time | yes | yes, whatever the issuer then says |
| proven: chip, contactless, online with a confirmed authentication | no | none |
| late, answered by the network, also when the issuer's late yes follows | no | none |
| out of reach (§2.4) | not looked at | none |
| with a token that is not good, or without a route | not looked at | none |
| the seventeenth of a window and beyond | yes | yes |
| to an account that is not open | yes | yes |
| repeated | not looked at | none |

**Points are used also when the request is then declined**, for lack of credit, by the request limit, by a control of the virtual card, or because the account is not open (E06). The network takes them before the issuer has answered, and it keeps them because the issuer has no byte left in which it could. The request limit counts in the same way.

**A late request is outside these limits** (E12). When the issuer does not answer, the network lends within its own three limits. If it also applied the issuer's it would be stricter than its own rules for the issuer's sake. One card network requires US credit programmes to let it stand in with limits not below its own defaults (§12). The issuer's late yes (`stand-in-complete-design.md` §3) changes nothing here: the network has lent the amount already, and the late answer only tells the issuer's books of it. It uses no point and is not held to a ceiling. The price: with a slow issuer a thief who only types the number gets up to 25,499.90 dollars in a cycle (§3), and the same purchase is refused when the issuer is quick and approved when it is slow. *Open*, `../decisions/entry-limits.md`, element 3.

**The close of a cycle gives all points back**, in the settlement step that closes it, and nothing else does (E10). Midnight does not, nor does a restart: the points are in the image (E18). When an account has had its last statement of the run, or was never opened, no cycle closes and nothing comes back.

### 2.4 A number out of reach

Every request moves the account's window past its number, and at the next settlement step whatever is below the window is over. So before version 20 one request with the last number of the run ends the account: no later request of the cardholder gets an answer, not even from the chip. It need not be approved for that.

**In version 20 a request that is not proven may leap over at most fifteen numbers.** `card.network` drops one whose number is `network_next + 16` or more (E36, E37). It changes no byte and gets no answer, no code and no dead letter, whether it is in time or late, routed or not, and whatever the limits are. It uses no point and has no place in the count of the request limit. The other leg of the same request is recorded as ever: the approval stands there undecided, and is declined with code 15 when the window passes it. No block of stand-in opens, is counted in or is marked by it, and an issuer's late answer to it finds no entry in the log and changes nothing.

**Nobody loses an answer by this.** The log of a window has room for sixteen numbers, and `network_next` is never below the first of them. A request that is out of reach lies behind that room, and gets no answer at any version. The rule takes away only what the request does to the others.

**A leg that fails the check of its evidence value does not get this far.** It is a dead letter before the network (`front-of-path-design.md` §5.1), raises no number, and counts here like a request that was lost.

**Why it is dropped and not refused.** An answer is an entry in the log, and the log has no place for the number. A dead letter would be the better trace. The engine lets only the first operator of the chain make one, and that operator owns no byte of the account and cannot know the highest number. The rule can therefore not be told from the slots: the stream shows it, and a checker that sees the account before and after the record (VE9).

**The price for an honest cardholder** is sixteen requests of his own that are lost in a row, with no chip, phone or confirmed purchase among those that arrive after them (E39). From version 21 on a request that finds no account, or is refused for its presentation, counts among the sixteen, though it was not lost (`card-numbers-design.md` §5.3). Then every later request without a proof is out of reach. The first one with a proof ends this. It gets no answer itself when it is that far ahead, and after the next step all goes on as before. Without the rule the first request after the gap would do the same, proven or not. With fifteen lost at the start of a window nobody notices anything. Where requests of the account were answered since the last step, the one behind the gap is within reach but beyond the sixteen places of the log, and gets no answer until the next step.

Requests that are lost one by one never come to this: with three in ten lost, sixteen in a row are all but impossible. It takes an outage. At 2,048 requests a year sixteen fall in 2.9 days. Of 400 accounts with 61 of 100 requests proven, an outage of 24 hours brings none to the drop, one of 48 hours 17, and one of 96 hours 162, with 243 purchases dropped among them.

**An account that never proves anything stays dead.** A number used for subscriptions alone has no request that could end the drop. After an outage of 96 hours 372 of 400 such accounts get no answer for the rest of the run. Without the rule they would go on after one step.

**What the rule does not stop** is in §3.1.

## 3. What a Thief Can Take

**With the number alone and an issuer that answers: at most 9,999.90 dollars between two closes.** A purchase that costs `c` points is worth at most `10,000 c − 1` cents. So `k` purchases for 100 points together are worth at most `1,000,000 − k` cents. With a ceiling of 1,000 dollars one purchase brings at most 100,000, and nine purchases at most 900,000; ten bring at most `1,000,000 − 10`. Ten purchases of 999.99 dollars on file reach it (E05), and a search over every division of the points finds nothing better. The most is 999,990 cents.

This holds for approvals in time by claimed requests, in every stream, across kills and for any order of numbers. Four things lie outside it:

| | What it adds |
|---|---|
| **Two cycles** | The night on which a cycle closes: 999,990 before it and 999,990 after it, 1,999,980 within minutes |
| **An issuer that is silent** | What stand-in lends: 50,000 a day with its example limits. In the longest cycle of 31 days that is 1,550,000, together 2,549,990 cents, 25,499.90 dollars. It takes an answer in time on each day, which ends the block at midnight; an issuer silent throughout lends 75,000 in each block of four days (`stand-in-complete-design.md` §9) |
| **Both at once** | A silent issuer around a close: 1,999,980 by points, and stand-in's 50,000 on each side of midnight. Together 2,099,980 cents, 20,999.80 dollars, in 26 approvals within minutes |
| **A thief who holds the key** | A proven request has no limit but credit (§8) |
| **Charges** | The limits bind approvals. A charge without an approval, or above one, is posted in full in every version |

The credit limit of the account stands beside all this and is often the lower bound.

With another `ENTRY_POINTS` of `P` and any ceilings the claimed approvals of a cycle stay below `10,000 P` cents. One consequence is easy to miss: when a ceiling is off, a claimed purchase of `10,000 P` cents or more is refused all the same.

### 3.1 The price: a stranger can lock the cardholder out

Whoever has the bare number can take the account out of service, wholly or in part, without a cent of gain. All requests below are on file and for one cent. **The cardholder goes on with numbers of his own**: his next purchase has the number after his last one, whatever the stranger has sent. `N` is the number of requests that an account can make in the run:

| The stranger sends | Chip, in the same hour | Chip, in the next hour | Later | |
|---|---|---|---|---|
| one request with the last number of the run | answered | answered | answered | E37 |
| one for every sixteen numbers that are left, within minutes | answered | no answer | **no answer for the rest of the run**, chip and phone included | E38 |
| one an hour, each sixteen numbers ahead | answered | no answer | no answer as long as he goes on, and for up to fifteen purchases after that. One for each sixteen purchases is enough: then one in sixteen is answered | E38 |
| sixteen in an hour, with the next numbers | no answer: the log is full | no answer | after 15 more purchases without an answer all is as before | |
| a hundred, with the next numbers | no answer | no answer | after 99 more purchases without an answer, 18 days at 2,048 a year, the chip is answered. Claimed purchases are declined until the cycle closes | |

**Whose numbers follow decides the last two rows.** In E04 the cardholder's next number comes after the stranger's hundred. Then the chip is answered from the next hour on, and what is missing is the points alone.

**The first row is what §2.4 changes.** At version 12 that one request does what the second row says. The rule makes it dearer and does not end it: with `N` 256 it takes 16 requests, with 2,048 it takes 128. They need not be approved. One above its ceiling, or with the wrong issuer, moves the numbers all the same and uses no point. And the stranger need not know where the account stands: 15, 31, 47 and so on lie within reach or behind it, whatever number the cardholder has come to.

**Points do not help against the first four rows.** The network does take them before the issuer writes the log. But a request that finds none left is answered with 11, and that answer has a place in the log and a number like any other. A thief who has the card's key is bound by nothing here (E37, account 1).

**The last row is the work of this version.** A hundred requests of one cent use up the points of the cycle. They bring the thief 16 cents. Until the cycle closes, up to a month later, the cardholder has every claimed purchase declined: subscriptions, the number in a shop's file, a swiped card, a checkout without authentication. The chip, a phone and a confirmed online purchase use none, and go on once the cardholder's numbers are past the stranger's (E04). More points make this attack longer and the bound of §3 weaker. Counting only what is approved would help an account without credit, whose declined requests would then cost nothing. On an account with credit a cent is approved, and the attack is as cheap as before. It would take a byte that the issuer does not have.

**What would end the second and the third row** is a request that pays a point for each number it leaps over, and no answer at all for one that cannot pay: then a cycle of 100 points moves the numbers by 100 at most. §17 has it as a question, because it takes the answer from honest purchases that are declined today.

## 4. The Answer

A request that fails gets code 11, `DECLINED_ENTRY`, unless an earlier row applies. In time:

| | | Code | Tested by |
|---|---|---|---|
| 1 | the issuer named is not the account's | 4 | network |
| 2 | a token that is not good | 9 | network |
| 3 | a virtual card that is not good | 9 | issuer |
| 4 | the account is not open | 3 | issuer |
| 5 | the request limit is used up | 5 | issuer |
| 6 | **the entry test fails** | 11 | network |
| 7 | a virtual card at another merchant than its own, or an amount above the amount left | 10 | issuer |
| 8 | the amount is above the credit available | 2 | issuer |
| 9 | otherwise | 1 | issuer |

A request out of reach is dropped before any of these. The order of a late request is that of `tokens-design.md` §5.2, unchanged. E13 has the answer and the points for every pair of reasons.

The test is made in front of the issuer, and its outcome is used behind four of the issuer's tests. So a request that gets 3, 5 or the 9 of a virtual card has used its points if it passed. One that fails uses none, whichever code it gets.

**One code for three causes.** An observer of the answers sees 11 and not why. An amount above its ceiling can be told from the approval, which keeps amount and entry method. An overtaken number and used-up points cannot be told apart from any slot; the stream has to be read. Two of the three say something about the account and one about the request alone, and a merchant learns none of it.

**What a request with 11 leaves** is what one without a route leaves: a log entry, `window_next`, `network_next`, and a place in the count of the request limit. It leaves no hold and no egress, and it uses nothing of a virtual card (E32). It is an answer of the issuer in time, although the network makes the test: with a number that is not passed it marks an open block of stand-in, as an answer 1 or 2 does (`stand-in-complete-design.md` §5.2).

**The request limit speaks first and counts the request** (E14). It reads nothing of a record but its number. So a request over its ceiling uses up one of the cardholder's requests, and one refused with 5 uses points. An account with a request limit is locked out by whichever is reached first.

## 5. Giving Back to a Virtual Card

### 5.1 The mark

A record leg that carries the virtual card's number sets bit 7 of `APPROVAL.presentation`, the *mark*. It says that the approval's amount was taken from the virtual card. It is written once, with the first record leg, and never changes. A token leaves no mark.

**A charge that a step has posted before the record leg prevents the mark.** The record leg sets it only where `APPROVAL.posted` is 0. Without this rule a merchant who charges first and asks an hour later would never be limited: the step that posts his 40 finds no mark and takes nothing, the decision takes 40, and the next step gives these back for an approval that is already closed. With the rule the decision's 40 stay taken, which is right (E24, first account). A charge that has arrived and still waits for its step does not prevent the mark: the step finds the mark and counts the charge (E24, second account; E44). The price is an approval that is decided, charged and settled, and only then recorded. No later step changes its use, and the amount left stays where the decision put it. Of 100, with 80 approved and 50 charged, 20 are left and not 50; with 95 charged, 20 are left and not 5 (E46). §15 counts how often the rule is exact.

### 5.2 The rule

The decision takes the approved amount, as in version 12. In a settlement step:

1. **A confirmation moves nothing.** The hold that it creates is what the decision took. An approval that the issuer's late yes confirms is no exception.
2. **Every other change of the use of a marked approval moves the amount left by the opposite**, whether a part, the rest that a final part frees, a reversal or the end of the hold makes it, as one sum for each approval, also in the step that confirms it, and also for an approval that was declined.
3. **An approved decision that meets a marked approval already closed gives the amount back.** No hold will form for it.
4. **The amount left stays between −2,147,483,648 and 99,999,999.** It stops there and never wraps.

An account without a virtual card has nothing to move. A card that has ended, or was used once, keeps its state; its amount moves all the same (E22).

| Case, limit 100 dollars, 80 approved | Left | |
|---|---|---|
| charged 60 | 40 | E19 |
| charged 95 | 5 | E20 |
| charged 105 | −5; no cent more is approved | E20 |
| not charged, the hold ends | 100 | E21 |
| the same, 50 approved, then the 80 are charged after all | −30 | E21 |
| the record leg never comes, charged 60 | 20: nothing says which number was used | E29 |

**Order.** Within an account the amounts of rule 3 come first, then the approvals in the order of their numbers. The order shows only where a stop is reached (E26).

**The lowest value.** With legs that agree, all open holds of a card were taken from an amount above 0, so together they are at most its limit. What comes back can then never lift an amount from the lowest value to above 0. A wrap would have done so at once: −2,199,999,978 would read as +2,094,967,318.

### 5.3 The price: no cap against late charges

**What a cardholder who sets 100 dollars may be promised:** the card approves nothing beyond what is left of the 100. It does not limit what a merchant bills. A charge above its approval, or after the approval has ended, is posted in full at every version. It then counts against the card, which approves less or nothing afterwards.

A virtual card limited to 100 dollars approves 100 dollars again whenever a hold ends without a charge. A merchant who lets every hold end and then charges everything is paid each time, since a late charge is posted in full. With holds of 7 days he gets **46 approvals and 4,600 dollars in a year of 366 days, as long as no charge is above its approval**. If charges may be above, there is no bound: sixteen approvals of one cent in one hour, each charged 100 dollars, are 1,600 dollars on a card of 100. That is so at version 12 as well. Version 20 then approves nothing more, with −1,500 left; version 12 still has 99.84 to give.

The arithmetic: a hold ends in the first step at midnight that is 7 days or more after its confirmation. The first is confirmed at midnight and ends 7 days later. Each one after that is approved in the hour after a midnight, confirmed up to an hour later, and ends 8 days after that midnight. That makes `1 + (365 − 7) div 8 = 45` holds that end, and one more at the close. With holds of 30 days it is 12 approvals and 1,200 dollars; with holds of 1 day, 184 and 18,400. A schedule in which every hold ended exactly after 7 days would give at most 53.

Three things around this figure:

- **A virtual card never capped charges, only approvals.** What this version gives up is the cap on the sum of the approvals.
- The credit limit of the account bounds each approval, and what is charged late counts against it.
- It is a figure without reversals. With them a merchant need not wait for a hold to end, and there is no yearly number; `entry-limits-waiting-examples.md` has the case.

### 5.4 Legs that contradict each other

The decision takes the amount of the decision leg. The mark and the hold come from the record leg. No record reaches both slots, and no byte of the approval is free for what the decision took. So on a card of 100 dollars:

| Decision leg | Record leg | Then | Left |
|---|---|---|---|
| the card itself, 50 | the virtual card, 50 | the hold ends | 150 (E27) |
| the virtual card, 1 | the virtual card, 90 | the hold ends | 189 (E27) |

These outcomes are defined, and every program must reach them. The first leaves no trace at all. The second shows as a reconciliation break. The exact sum is claimed for well-formed streams only, and the account's credit bounds each approval as before.

## 6. Slots

| Slot | Byte | Field | Written by |
|---|---|---|---|
| AUTH | `39` | `entry_points`, `u8` | `card.network` with a limited request that passes; settlement sets it to 0 at a close |
| AUTH | `56..60` | `card_left`, now `i32` | `card.issuer` as in version 12; settlement by §5.2 |
| APPROVAL | `1`, bit 7 | the mark | `card.issuer` with the first record leg |

No slot kind, no record kind, no payload field and no slot mask is new. Byte `39` lies in the bytes that `card.network` owns.

## 7. The Versions Under This One

| Version | What this version changes there, and what not |
|---|---|
| 1 to 3 | Nothing in cycle, interest, payment or late fee. A purchase that is declined is not charged, and that is all they see of it |
| 4, end of a hold | The step that ends it also gives the amount back to a marked approval's card. The account's own credit comes back as before |
| 5, request limit | §4. It is tested first and counts a request with 11 |
| 6, stand-in | A late request meets none of these limits and uses no points. `network_next` is read, and changed as before, but for a request out of reach, which changes nothing |
| 7, parts and reversals | Nothing. A part and a reversal change the use of an approval, and §5.2 rule 2 covers them: the sum is taken over all parts of a step. A purchase that is reversed before it is confirmed gives back what the reversal names. Rule 3 never meets a reversed approval, because only an open one is reversed |
| 8, interest | Nothing. A decline is not charged |
| 9, refunds | Nothing. An issuer's credit is no change of use: a virtual card gets nothing back for a refund, because the purchase happened |
| 10, presentation | Its result, claimed or proven, decides whether a request is limited. Its six entry methods are read and not extended. A chip card that is falsely called "swiped" is believed as before and meets the ceiling for swiped cards |
| 12, tokens | A token in a device wallet proves every purchase and is not limited. A token in a merchant's file, and one at a checkout without a confirmed authentication, are claimed and limited like the card itself (E15). Neither has a mark |
| 12, virtual card | A purchase with it is claimed and limited, unless an online authentication was confirmed (E31). The end with the last month is as before and gives nothing back |
| 17, stand-in over days | §2.3, §2.4 and §4: a late yes uses no points, a request out of reach is not in a block, and a request with 11 marks one |

**When versions 17 and 20 agree.** Two streams, in neither of which a request is out of reach, give the same slots, egress and dead letters at every barrier, byte for byte, with equal other parameters:

- one without a virtual card number, when all five parameters are 0;
- one without a virtual card number in which every request in time is proven, whatever the five parameters are. A year in which everybody pays with chip, phone and confirmed checkouts is such a stream.

A virtual card number ends the equality even without any limit, because the mark is written. So does a request out of reach. No well-formed stream of version 20 has one.

## 8. Invariants

Beside those of version 17. "The ingress" means that the checker reads the stream as well.

| | Holds | Needs |
|---|---|---|
| **VE1** | The points used are at most `ENTRY_POINTS`. The amount left is at most 99,999,999, and 0 without a virtual card. No approval without a record leg is marked | one image |
| **VE2** | An approval is marked exactly when its first record leg carries the virtual card's number and no step had posted a charge before that leg | ingress |
| **VE3** | No claimed egress record in time is above its ceiling, and those since the last close cost no more than the points used | ingress, egress |
| **VE4** | Code 11 stands only on a request that is routed, in time and claimed | ingress |
| **VE5** | In a well-formed stream, at a clean barrier: the limit of a virtual card less its amount left is the use of all marked approvals | ingress |
| **VE6** | From one barrier to a later one no mark changes once the record leg is there, and the points do not fall unless a cycle was closed | two images |
| **VE7** | The points rise with a limited request that passes, by its cost, and are set to 0 by a TICK that closes a cycle. Nothing else changes them | the account before and after a record |
| **VE8** | The answers 1, 2 and 10 stand on a limited request only when it passes the entry test, and 11 only when it fails, the account is open, the virtual card is good and the request limit is not used up | the same |
| **VE9** | A request out of reach changes nothing | the same |

VE1 bounds the points in the image, and VE3 says that they were paid. Together they are the bound of §3.

Six earlier ones have another form here: V13 no longer calls AUTH byte `39` reserved. VF1 and VF3 leave the mark out. VT1 leaves the amount left to VE1. VT3 keeps only its part about single use, and VT6 no longer says that the amount left does not rise: what they said of the sum is VE5.

VE7 to VE9 speak of one record. They are asked where the slots stand open before and after each record, as in a test that hands the records to the operators one by one. A checker of images names them as skipped. They repeat the entry test, and work out no answer of the issuer and no money.

*What they miss.* Without VE7 to VE9, a program that tests in another order, or takes points for the wrong requests, breaks none of them, on random streams as in the examples: it stays inside every limit. With them, three of the wrong programs that were tried still pass on random streams: one whose amount left wraps at the lowest value (E26), one that lets a hold and a charge of the same step meet the stops one after the other (E42), and one that gives nothing back for a marked approval by the network (E43). VE5 is silent there, because it leaves an account alone in which a stop has acted or whose legs contradict each other. `../proof/proof-design.md` §30.6 has the wrong programs, and which of them a checker of images misses.

## 9. What No Check Can See

- **A copied chip.** A chip counts its uses, and an issuer that remembered the count could notice a second device. Here no count is kept. *A copied chip that holds the card's key is not detected.* The count would find nothing that the keyed value does not find already, except a second holder of the key; and it could not say which of the two is the copy.
- **A false entry method.** The limits rest on what the terminal says. A stolen number sent as "on file" has the highest ceiling.
- **A thief's request.** Nothing distinguishes it from the cardholder's. The limits bound both together, and the points of one are gone for the other.
- **Why a request got 11**, from the slots alone (§4), and **that a request was out of reach** (§2.4): its approval looks like one whose decision is still to come, or never came.
- **Which leg was wrong** when the two of a request contradict each other (§5.4).
- **A record leg that is missing.** The decision has taken its amount, and nothing gives it back.
- **A step that did not come.** Until the step after a close arrives, the points of the old cycle stay used.

## 10. Well-Formed Streams

Nothing is added to `stand-in-complete-design.md` §15. A request that gets 11 has neither a clearing nor an advice nor a late answer, like every request that is declined. No request is out of reach, since the numbers of an account follow each other; at version 21 one can be (`card-numbers-design.md` §10). No example, line or invariant but VE5 depends on any of this.

## 11. The Version of a Run

A manifest names 20 like any other version, and a run with `R = 20` takes the parameters of version 17 and the five of §2.1. No version has one of the numbers 13 to 16, 18 and 19, and a manifest that names one is refused.

**No year changes into version 20, or out of it.** `--apply-rules` with 20 for the image of a run at another version is refused, and so is any other version for an image of version 20. No slot kind is new, and every byte of the one version has a meaning in the other, so a program could take the step. The outcome would be wrong, for three reasons:

- Approvals that are open at the change have no mark. Their amounts were taken from the virtual card, and would never come back, although later ones do.
- The points would begin in the middle of a cycle, and an account could take a whole cycle's worth in the days that are left.
- Back to 17, an amount left below 0 would be read as a very large one.

The first alone is enough: the change is not offered, because the first part of the year lacks what the second needs. A year that begins with version 20 shows everything that it adds.

## 12. Sources

Texts of one card network and of US law, read as text. The tree keeps no copy. *In part* means that the sections named were read and the whole searched for the words of this area.

| Text | Read | What it carries | Used for |
|---|---|---|---|
| Transaction Processing Rules, 9 June 2026, 3.1.1 | in part | An acquirer that completes a purchase by typing the number in has no sufficient proof that the card was there when fraud is disputed | A typed number is a claim |
| The same, 3.1.2 | in part | For the debit brand, a number may be typed for refunds only, and an issuer does not answer for a typed purchase that proves fraudulent | Typing is the weakest of the readings at a counter |
| The same, 3.2 | in part | In a purchase without the card, no card is shown and none may be asked for | On file and online are claims |
| The same, 3.3.1 | in part | Purchases go online for authorization, with four exceptions. One is a chip purchase of up to 200 dollars that the chip approves offline | The purchases that are limited here are asked for online. One that a chip approves by itself is not asked for, and it is proven |
| The same, 2.2 | in part | For a fall back from the chip to the stripe, issuers of several regions must decline, others may | A lower ceiling for swiped than for on file is allowed to an issuer |
| The same, 7.6 | in part | At a terminal that reads both, a chip card is read by its chip | A chip card that was swiped is the exception |
| The same, 2.2.2 with its US part | in part | A US credit programme's stand-in limits are at or above the network's defaults; only debit may go lower, among other things for purchases without the card. The issuer answers for what is approved | A late request is outside these limits |
| The same, 2.8 | in part | After its term an approval counts as an amount of zero, and the issuer has to release the hold then at the latest: 7 days for a final authorization, 30 for a preauthorization | The amount comes back when the hold ends |
| Security Rules and Procedures, 4 August 2026 | in part | Floor limits are mentioned once, among what the registration of certain merchants describes. A high share of typed numbers is a sign of fraud, by a threshold of the acquirer's | Nothing taken |
| Fact sheet of the same network on smallest and largest amounts, February 2015 | whole | A US merchant may ask for a purchase of up to 10 dollars at least with a credit card; a largest amount only for government and some schools | Nothing taken: it binds merchants and says nothing of an issuer's ceiling |
| 12 CFR 1026.12(b) and comments 12(b)(2)(iii)-1 to -3, eCFR, issue of 2026-12-22 | whole | A cardholder owes at most 50 dollars for unauthorized use, and nothing when neither the card nor another means of identification was presented, as in a purchase by telephone or internet with the number alone | Why the issuer, and not the cardholder, needs the bound of §3 |

**No text gives an issuer's figure** for a purchase by entry method, for a count or a sum in a cycle, or for what comes back to a virtual card. The word "floor" does not occur in the Transaction Processing Rules at all.

**Not opened:** the network's guide on chargebacks, which would say who bears a loss by entry method and whether a charge after the end of an approval can be sent back; the form with the network's stand-in defaults; the specifications of the chip.

**Where this version departs from the texts.** An approval ends after `HOLD_DAYS` for every purchase, with no distinction between final and preauthorized. A fall back to the stripe is not told apart from any other swipe. No low-risk mark of a merchant is read, although one region's rules forbid an issuer to decline such a request without a reason.

## 13. House Rules

| | Rule | Value |
|---|---|---|
| HR-E1 | Four ceilings for one claimed purchase | §2.1 |
| HR-E2 | Points, their number, and what a request costs | §2.1, §2.2 |
| HR-E3 | Points are kept for an account and a cycle, and come back at its close | §2.3 |
| HR-E4 | Points are used also when the request is then declined | §2.3 |
| HR-E5 | A request number that was passed is refused while points are limited | §2.2 |
| HR-E6 | A late request is outside the limits | §2.3 |
| HR-E7 | Code 11, one for three causes, and its place among the tests | §4 |
| HR-E8 | The amount left follows the use of the approvals | §5.2 |
| HR-E9 | It comes back at the end of a hold as well | §5.2 |
| HR-E10 | A charge posted before the record leg prevents the mark | §5.1 |
| HR-E11 | The two stops of the amount left | §5.2 |
| HR-E12 | A request without a proof leaps over fifteen numbers at most | §2.4 |

## 14. What Later Areas Take from Here

| Area | What it finds, and what it needs |
|---|---|
| Kinds of authorization | A request that extends an approval is a decision of its own: it takes its points and its amount from the card. What it adds to the hold is then a confirmation and moves nothing. The mark is that of the approval |
| Disputes and chargebacks | An issuer's credit is no change of use. A virtual card gets nothing back for one, as for a refund |
| Acquirers | Nothing in either direction |
| Card numbers resolved in front of the engine | The entry test reads no number. The mark needs to know that the record leg's number is the virtual card's |
| An account that changes | A new card number would need fresh points or the old ones; here the points belong to the account. A locked-out cardholder has no other way to get them back than the close |

## 15. Decisions & Alternatives

The main choices are in `../decisions/entry-limits.md`. This table has those made here.

| Decision | Chosen | Rejected | Why |
|---|---|---|---|
| **A charge posted before the record leg** | No mark | The mark all the same | A merchant who charges first and asks an hour later would never be limited by the card |
| **What prevents it** | A charge that a step has posted: `APPROVAL.posted` is not 0 | One that has arrived: bit 1 of `APPROVAL.legs` is set | Of 1,092 orders of the legs of one approval with up to two charges, the chosen rule leaves the right amount in 762 and the rejected one in 444. The chosen one is nearer to what was used in 318 and farther from it in none, and it leaves too much in 165 and not in 324. It is not exact: 330 are wrong, where a step lies between the charge and the record leg. With the rejected rule the second account of E24 has 60 left and not 90. That rule can be judged from the order of two records; the chosen one needs the steps between them, and a checker with the ingress has those |
| **A request out of reach** | Dropped by `card.network` | An answer; a dead letter | §2.4 |
| **How far the reach goes** | Fifteen numbers leapt over, as many as a window can lose and still answer the next | None, or fewer | Every number less makes the walk to the last number longer: with none it takes one request for each number. But one lost or overtaken request of the cardholder would then stop every claimed one after it, until the card is used with a proof |
| **A highest value of the amount left** | It stops at 99,999,999 | No stop | Contradicting legs could lift it to many times the greatest limit, and no card can have been issued with more |
| **Contradicting legs** | Stated | Treat an approval whose window showed a reconciliation break as not marked | It would close the second case of §5.4 and not the first, and take the refund from every honest approval in the same window |
| **A card never issued** | Nothing moves | The amount left goes below 0 | A card issued later would start with less than its limit |
| **Order of ceiling, number and points** | As in §2.2 | Points first | Only the reason could differ, and no slot keeps it. A request above its ceiling is wrong by itself |
| **Points at an account that is not open** | Used | Not used | The network cannot see whether an account is open |
| **A switch for giving back** | None | A sixth parameter | It is a rule of the version. Two rules in one version double every example of §5 |
| **`card_left` below 0 in the interface** | The signed number | 0 for a cardholder, the debt elsewhere | The checker, the report and the comparison need one value |
| **A note of its own for a failed entry test** | One value more in the network's note to the issuer | A second scratch byte | The note is read in one place already, and no operator gets another byte |

## 16. Specification Map

| Section | Lines of `ENTRY` |
|---|---|
| §2.1, §6, §7, §11, parameters and versions | 001 accepted parameters, 002 refused parameters, 003 slots and records as before, 004 versions 17 and 20 without limits, 005 versions 17 and 20 when everything is proven |
| §2.2, the entry test | 006 the cost, 007 above the ceiling, 008 overtaken, 009 too dear, 010 passes, 011 the points are added |
| §2.4, a number out of reach | 058 it changes nothing, 059 who is not bound, 060 the checker leaves it out |
| §2.3, who pays | 012 the points stay used, 013 who uses none, 014 what the network reads, 015 a late request |
| §4, the answer | 016 code 11, 017 a control, 018 the credit decision, 019 the request limit counts it, 020 the log entry, 021 what it leaves, 022 `window_next` and `network_next`, 023 beyond the log |
| §2.3, the cycle | 024 a close, 025 nothing else |
| §5.1, §6, the mark | 026 the AUTH slot, 027 the mark, 028 other numbers |
| §5.2, giving back | 029 the use changes, 030 a confirmation, 031 an approval already closed, 032 order and stops, 033 no mark or no card, 034 an ended card, 035 nothing else, 036 the last month |
| §4, §6, codes and bytes | 037 response codes, 038 declines, 039 bytes of each kind, 040 half slots, 041 what a TICK changes |
| §8, invariants | 042 VE1, 043 VE2, 044 VE3, 045 VE4, 046 VE5, 047 VE6, 048 VT1, 049 VT3, 050 VT6, 051 V13, 052 VF1, 053 VF3, 061 VE7, 062 VE8, 063 VE9 |
| §8, the checker | 054 one table, 055 below version 20, 056 the slot reported, 057 a stream that is not well formed, 064 one record |

## 17. Open Questions

1. **Whether the lock-out of §3.1 is a price that may stand.** A stranger with the bare number can end an account with one request for every sixteen numbers that are left, or keep it silent with one an hour. A stricter rule is possible with the bytes there are: a request without a proof pays a point for each number it leaps over, and one that does not pass the entry test and would raise the number is dropped. While the issuer answers, a cycle of 100 points then moves the numbers by 100 at most, 1,300 in a year of 13 cycles or parts of one, and a full log lasts for six hours of a cycle. That still ends an account of 256 numbers in the third cycle, and one that needs most of its 2,048 before the year is over. The price: a purchase above its ceiling, or after the points are used up, gets no answer where it gets 11 today, and nothing protects a run without points. As the rule stands an honest cardholder always gets an answer that he would have got before.
2. Whether the end of a hold should give a virtual card its amount back at all (§5.3). An issuer who sells the card as a hard cap would say no.
3. Whether points should be counted for approved requests only (§3.1). It would need a byte of the issuer.
4. Whether a cardholder who was locked out should get new points by a record, as from an issuer's telephone desk.
