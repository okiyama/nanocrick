---
parent: rules
prefix: NC-GYM-CARD-RULES-ENTRY
---

# rules — Limits by Entry Method, and Giving Back to a Virtual Card (rules version 20)

Parent: `rules-design.md`, which this document extends and whose terms it uses
Stands on: `tokens-design.md` (rules version 12), `front-of-path-design.md` (rules version 10), `stand-in-design.md` (rules version 6), `mid-year-rule-design.md` (rules version 5), `approval-life-design.md` (rules version 4)
Specs: `entry-limits-specs.md` (`NC-GYM-CARD-RULES-ENTRY`)
Examples: `entry-limits-examples.md`; those that need reversals and clearing in parts: `entry-limits-waiting-examples.md`
Decision: `../decisions/entry-limits.md`
Models, streams and test vectors: `gym/card-year/third-model/entry-limits/`

## 1. Context

A chip proves with every purchase that the card is there. A stripe, a number typed in, a number in a merchant's file and a checkout without a confirmed authentication prove nothing: whoever knows the number can send them. Up to version 19 such a request is approved on credit alone.

Version 20 bounds what it can take. One purchase has a ceiling that depends on how the card was read, and all of them together use up points that an account gets anew in each cycle. A purchase that proves itself meets neither.

The version also changes what a virtual card is left with. Up to version 19 an approved amount is gone from it for good. In version 20 the amount left follows what was really used: it comes back when the charge is lower than the approval or the hold ends without a charge, and it falls when a charge is higher or comes late.

| Word | Meaning |
|---|---|
| Entry method | `entry_mode` of the request: 1 chip, 2 contactless, 3 swiped, 4 typed, 5 on file, 6 online |
| Limited | Of a request: these limits look at it. It is claimed, in time and routed, it has not been answered before, and it does not carry a token that is not good |
| Ceiling | The greatest amount of one limited request, by its entry method |
| Points; cost | What limited requests use up in a cycle; what one of them uses: 1, and 1 more for each full 100 dollars |
| Entry test | Ceiling, request number and points together. A limited request passes or fails it |
| Marked | Of an approval: it was made with the virtual card |
| Use | Of an approval: its hold plus what is posted of it |
| Amount left | `card_left`: what the virtual card may still approve. In this version it can be below 0 |

*Routed*, *in time*, *late*, *overtaken* are those of `stand-in-design.md` §2, *proven*, *claimed*, *refused* those of `front-of-path-design.md` §1, *token*, *virtual card* and *good* those of `tokens-design.md` §1.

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
| refused for its presentation | not looked at | none |
| late, answered by the network | no | none |
| with a token that is not good, or without a route | not looked at | none |
| the seventeenth of a window and beyond | yes | yes |
| to an account that is not open | yes | yes |
| repeated | not looked at | none |

**Points are used also when the request is then declined**, for lack of credit, by the request limit, by a control of the virtual card, or because the account is not open (E06). The network takes them before the issuer has answered, and it keeps them because the issuer has no byte left in which it could. The request limit counts in the same way.

**A late request is outside these limits** (E12). When the issuer does not answer, the network lends within its own three limits. If it also applied the issuer's it would be stricter than its own rules for the issuer's sake. One card network requires US credit programmes to let it stand in with limits not below its own defaults (§12).

**The close of a cycle gives all points back**, in the settlement step that closes it, and nothing else does (E10). Midnight does not, nor does a restart: the points are in the image (E18). When an account has had its last statement of the run, or was never opened, no cycle closes and nothing comes back.

## 3. What a Thief Can Take

**With the number alone and an issuer that answers: at most 9,999.90 dollars between two closes.** A purchase that costs `c` points is worth at most `10,000 c − 1` cents. So `k` purchases for 100 points together are worth at most `1,000,000 − k` cents. With a ceiling of 1,000 dollars one purchase brings at most 100,000, and nine purchases at most 900,000; ten bring at most `1,000,000 − 10`. Ten purchases of 999.99 dollars on file reach it (E05), and a search over every division of the points finds nothing better. The most is 999,990 cents.

This holds for approvals in time by claimed requests, in every stream, across kills and for any order of numbers. Four things lie outside it:

| | What it adds |
|---|---|
| **Two cycles** | The night on which a cycle closes: 999,990 before it and 999,990 after it, 1,999,980 within minutes |
| **An issuer that is silent** | What stand-in lends: 50,000 a day with its example limits. In the longest cycle of 31 days that is 1,550,000, together 2,549,990 cents, about 25,500 dollars |
| **A thief who holds the key** | A proven request has no limit but credit (§8) |
| **Charges** | The limits bind approvals. A charge without an approval, or above one, is posted in full in every version |

The credit limit of the account stands beside all this and is often the lower bound.

With another `ENTRY_POINTS` of `P` and any ceilings the claimed approvals of a cycle stay below `10,000 P` cents. One consequence is easy to miss: when a ceiling is off, a claimed purchase of `10,000 P` cents or more is refused all the same.

### 3.1 The price: a stranger can lock the cardholder out

A hundred requests of one cent use up the points of the cycle. They cost the thief nothing and bring him 16 cents in one window. Until the cycle closes, up to a month later, the cardholder has every claimed purchase declined: subscriptions, the number in a shop's file, a swiped card, a checkout without authentication. The chip, a phone and a confirmed online purchase go on (E04).

A single request does nearly as much. One with a very high number leaves every lower number overtaken, and honest requests that follow with their own low numbers fail. That is older than this version: `limit_next` of version 5 and `network_next` of version 6 have it too.

More points make the first attack longer and the bound weaker; nothing removes it. Counting only what is approved would help an account without credit, whose declined requests would then cost nothing. On an account with credit a cent is approved, and the attack is as cheap as before. It would take a byte that the issuer does not have.

## 4. The Answer

A request that fails gets code 11, `DECLINED_ENTRY`, unless an earlier row applies. In time:

| | | Code | Tested by |
|---|---|---|---|
| 1 | the issuer named is not the account's | 4 | network |
| 2 | a token that is not good | 9 | network |
| 3 | a virtual card that is not good | 9 | issuer |
| 4 | the account is not open | 3 | issuer |
| 5 | the presentation is refused | 8 | issuer |
| 6 | the request limit is used up | 5 | issuer |
| 7 | **the entry test fails** | 11 | network |
| 8 | a virtual card at another merchant than its own, or an amount above the amount left | 10 | issuer |
| 9 | the amount is above the credit available | 2 | issuer |
| 10 | otherwise | 1 | issuer |

The order of a late request is that of `tokens-design.md` §5.2, unchanged. E13 has the answer and the points for every pair of reasons.

The test is made in front of the issuer, and its outcome is used behind five of the issuer's tests. So a request that gets 3, 5 or the 9 of a virtual card has used its points if it passed. One that fails uses none, whichever code it gets.

**One code for three causes.** An observer of the answers sees 11 and not why. An amount above its ceiling can be told from the approval, which keeps amount and entry method. An overtaken number and used-up points cannot be told apart from any slot; the stream has to be read. Two of the three say something about the account and one about the request alone, and a merchant learns none of it.

**What a request with 11 leaves** is what one without a route leaves: a log entry, `window_next`, `network_next`, and a place in the count of the request limit. It leaves no hold and no egress, and it uses nothing of a virtual card (E32).

**The request limit speaks first and counts the request** (E14). It reads nothing of a record but its number. So a request over its ceiling uses up one of the cardholder's requests, and one refused with 5 uses points. An account with a request limit is locked out by whichever is reached first.

## 5. Giving Back to a Virtual Card

### 5.1 The mark

A record leg that carries the virtual card's number sets bit 7 of `APPROVAL.presentation`, the *mark*. It says that the approval's amount was taken from the virtual card. It is written once, with the first record leg, and never changes. A token leaves no mark.

**A charge that stands on the approval before the record leg prevents the mark.** Without this rule a merchant who charges first and asks afterwards would never be limited: the step that posts his 40 finds no mark and takes nothing, the decision takes 40, and the next step gives these back for an approval that is already closed. With the rule the decision's 40 stay taken, which is right (E24, first account). The price is the case in which a decision, a lower charge and then the record leg meet in one window: what was not charged stays used up (E24, second account).

### 5.2 The rule

The decision takes the approved amount, as in version 12. In a settlement step:

1. **A confirmation moves nothing.** The hold that it creates is what the decision took.
2. **Every other change of the use of a marked approval moves the amount left by the opposite**, as one sum for each approval, also in the step that confirms it, and also for an approval that was declined.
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

A virtual card limited to 100 dollars approves 100 dollars again whenever a hold ends without a charge. A merchant who lets every hold end and then charges everything is paid each time, since a late charge is posted in full. With holds of 7 days he gets **46 approvals and 4,600 dollars in a year of 366 days**.

The arithmetic: a hold ends in the first step at midnight that is 7 days or more after its confirmation. The first is confirmed at midnight and ends 7 days later. Each one after that is approved in the hour after a midnight, confirmed up to an hour later, and ends 8 days after that midnight. That makes `1 + (365 − 7) div 8 = 45` holds that end, and one more at the close. With holds of 30 days it is 12 approvals and 1,200 dollars; with holds of 1 day, 184 and 18,400. A schedule in which every hold ended exactly after 7 days would give at most 53.

Three limits of this figure:

- It counts charges no greater than their approvals. A single charge above an approval is posted in full in every version, so **a virtual card never capped charges, only approvals**. What this version gives up is the cap on the sum of the approvals.
- The credit limit of the account bounds each approval, and what is charged late counts against it.
- With reversals a merchant need not wait for a hold to end; `entry-limits-waiting-examples.md` has the case.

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
| 6, stand-in | A late request meets none of these limits and uses no points. `network_next` is read and not changed otherwise than before |
| 10, presentation | Its result, claimed or proven, decides whether a request is limited. Its six entry methods are read and not extended. A chip card that is falsely called "swiped" is believed as before and meets the ceiling for swiped cards |
| 12, tokens | A token in a device wallet proves every purchase and is not limited. A token in a merchant's file, and one at a checkout without a confirmed authentication, are claimed and limited like the card itself (E15). Neither has a mark |
| 12, virtual card | A purchase with it is claimed and limited, unless an online authentication was confirmed (E31). The end with the last month is as before and gives nothing back |

**When versions 12 and 20 agree.** Two streams give the same slots, egress and dead letters at every barrier, byte for byte, with equal other parameters:

- one without a virtual card number, when all five parameters are 0;
- one without a virtual card number in which every request in time is proven or refused, whatever the five parameters are. A year in which everybody pays with chip, phone and confirmed checkouts is such a stream.

A virtual card number ends the equality even without any limit, because the mark is written.

## 8. Invariants

Beside those of version 12. "The ingress" means that the checker reads the stream as well.

| | Holds | Needs |
|---|---|---|
| **VE1** | The points used are at most `ENTRY_POINTS`. The amount left is at most 99,999,999, and 0 without a virtual card. No approval without a record leg is marked | one image |
| **VE2** | An approval is marked exactly when its first record leg carries the virtual card's number and no charge came before that leg | ingress |
| **VE3** | No claimed egress record in time is above its ceiling, and those since the last close cost no more than the points used | ingress, egress |
| **VE4** | Code 11 stands only on a request that is routed, in time and claimed | ingress |
| **VE5** | In a well-formed stream, at a clean barrier: the limit of a virtual card less its amount left is the use of all marked approvals | ingress |
| **VE6** | From one barrier to a later one no mark changes once the record leg is there, and the points do not fall unless a cycle was closed | two images |

VE1 bounds the points in the image, and VE3 says that they were paid. Together they are the bound of §3.

Six earlier ones have another form here: V13 no longer calls AUTH byte `39` reserved. VF1 and VF3 leave the mark out. VT1 leaves the amount left to VE1. VT3 keeps only its part about single use, and VT6 no longer says that the amount left does not rise: what they said of the sum is VE5.

*What they miss.* A program that stays inside every limit and is wrong all the same breaks none of them. These wrong programs were tried and pass all of them, on random streams as in the examples:

- **Another order**: the entry test before the request limit or before the open account, behind the controls of the virtual card or behind the credit.
- **Points for the wrong request**: for one that is late, has no route, carries a token that is not good, is above its ceiling, or has a number that was passed; or none for one that was not approved, stands beyond the log, meets an account that is not open, or carries a virtual card that is not good.
- **Too strict**: the last point cannot be used, a begun 100 dollars counts in full, the points never come back, or a passed number is refused although points have no limit.
- **A passed number is let through**, and pays.

VE3 asks for enough points, not for exactly enough. Only a worked example or a second program tells such a program from a right one. `../proof/proof-design.md` §19.6 has the example for each.

## 9. What No Check Can See

- **A copied chip.** A chip counts its uses, and an issuer that remembered the count could notice a second device. Here no count is kept. *A copied chip that holds the card's key is not detected.* The count would find nothing that the keyed value does not find already, except a second holder of the key; and it could not say which of the two is the copy.
- **A false entry method.** The limits rest on what the terminal says. A stolen number sent as "on file" has the highest ceiling.
- **A thief's request.** Nothing distinguishes it from the cardholder's. The limits bound both together, and the points of one are gone for the other.
- **Why a request got 11**, from the slots alone (§4).
- **Which leg was wrong** when the two of a request contradict each other (§5.4).
- **A record leg that is missing.** The decision has taken its amount, and nothing gives it back.
- **A step that did not come.** Until the step after a close arrives, the points of the old cycle stay used.

## 10. Well-Formed Streams

Nothing is added to `tokens-design.md` §10. A request that gets 11 has neither a clearing nor an advice, like every request that is declined. No example, line or invariant but VE5 depends on it.

## 11. The Version of a Run

A manifest names 20 like any other version, and a run with `R = 20` takes the parameters of version 12 and the five of §2.1. The versions 7 to 9, 11 and 13 to 19 are not in this tree and are refused.

**No year changes into version 20, or out of it.** `--apply-rules` with 20 for the image of a run at another version is refused, and so is any other version for an image of version 20. No slot kind is new, so the step from 12 could be defined. Three things would need a rule first:

- The points would start in the middle of a cycle. An account could take a whole cycle's worth in the days that are left. A rule could let the points begin at the first close.
- Approvals that are open at the change have no mark. Their amounts would never come back, although later ones do. A rule could accept that, since version 12 promised nothing else.
- Back to 12, an amount left below 0 would be read as a very large one. That step has to stay refused.

It is refused because nothing would judge it: the comparisons across a change of version take version 5's mechanism, whose only pairs are 4 under 5, and a year that begins with version 20 shows everything that it adds.

## 12. Sources

Texts of one card network and of US law, read as text. The tree keeps no copy. *In part* means that the sections named were read and the whole searched for the words of this area.

| Text | Read | What it carries | Used for |
|---|---|---|---|
| Transaction Processing Rules, 9 June 2026, 3.1.1 | in part | An acquirer that completes a purchase by typing the number in has no sufficient proof that the card was there when fraud is disputed | A typed number is a claim |
| The same, 3.1.2 | in part | For the debit brand, an issuer does not answer for a typed purchase that proves fraudulent | Typing is the weakest of the readings at a counter |
| The same, 3.2 | in part | In a purchase without the card, no card is shown and none may be asked for | On file and online are claims |
| The same, 3.3.1 | in part | Purchases go online for authorization, but for some devices and for chip purchases of up to 200 dollars that the chip approves offline | Every limit here can be tested with the request; no purchase passes unseen below a floor |
| The same, 7.6 | in part | At a terminal that reads both, a chip card is read by its chip. For a fall back to the stripe, issuers of several regions must decline, others may | A lower ceiling for swiped than for on file is allowed to an issuer |
| The same, 2.2.2 with its US part | in part | A US credit programme's stand-in limits are at or above the network's defaults; only debit may go lower, among other things for purchases without the card. The issuer answers for what is approved | A late request is outside these limits |
| The same, 2.8 | in part | After its term an approval counts as an amount of zero, and the issuer releases the hold: 7 days for a final authorization, 30 for a preauthorization | The amount comes back when the hold ends |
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
| HR-E10 | A charge before the record leg prevents the mark | §5.1 |
| HR-E11 | The two stops of the amount left | §5.2 |

## 14. What Later Areas Take from Here

| Area | What it finds, and what it needs |
|---|---|
| Reversal and clearing in parts | §5.2 rule 2 covers both without a change: a part and a reversal change the use. The step has to take the sum over all parts of one approval. A purchase that is reversed before it is confirmed gives back what the reversal names. Rule 3 never meets a reversed approval, because only an open one is reversed. The cases are in `entry-limits-waiting-examples.md` |
| Kinds of authorization | A request that extends an approval is a decision of its own: it takes its points and its amount from the card. What it adds to the hold is then a confirmation and moves nothing. The mark is that of the approval |
| Refunds, disputes and chargebacks | An issuer's credit is no change of use. A virtual card gets nothing back for one, because the purchase happened |
| Acquirers | Nothing in either direction |
| Card numbers resolved in front of the engine | The entry test reads no number. The mark needs to know that the record leg's number is the virtual card's |
| An account that changes | A new card number would need fresh points or the old ones; here the points belong to the account. A locked-out cardholder has no other way to get them back than the close |
| Stand-in | AUTH byte `39` is not free for other uses |
| Interest | Nothing. No byte of the issuer is taken |

## 15. Decisions & Alternatives

The main choices are in `../decisions/entry-limits.md`. This table has those made here.

| Decision | Chosen | Rejected | Why |
|---|---|---|---|
| **A charge before the record leg** | No mark | The mark all the same | A merchant who charges first and asks afterwards would never be limited by the card. The rejected reading is exact when decision, charge and record leg meet in one window in that order |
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
| §2.1, §6, §7, §11, parameters and versions | 001 accepted parameters, 002 refused parameters, 003 slots and records as before, 004 versions 12 and 20 without limits, 005 versions 12 and 20 when everything is proven |
| §2.2, the entry test | 006 the cost, 007 above the ceiling, 008 overtaken, 009 too dear, 010 passes, 011 the points are added |
| §2.3, who pays | 012 the points stay used, 013 who uses none, 014 what the network reads, 015 a late request |
| §4, the answer | 016 code 11, 017 a control, 018 the credit decision, 019 the request limit counts it, 020 the log entry, 021 what it leaves, 022 `window_next` and `network_next`, 023 beyond the log |
| §2.3, the cycle | 024 a close, 025 nothing else |
| §5.1, §6, the mark | 026 the AUTH slot, 027 the mark, 028 other numbers |
| §5.2, giving back | 029 the use changes, 030 a confirmation, 031 an approval already closed, 032 order and stops, 033 no mark or no card, 034 an ended card, 035 nothing else, 036 the last month |
| §4, §6, codes and bytes | 037 response codes, 038 declines, 039 bytes of each kind, 040 half slots, 041 what a TICK changes |
| §8, invariants | 042 VE1, 043 VE2, 044 VE3, 045 VE4, 046 VE5, 047 VE6, 048 VT1, 049 VT3, 050 VT6, 051 V13, 052 VF1, 053 VF3 |
| §8, the checker | 054 one table, 055 below version 20, 056 the slot reported, 057 a stream that is not well formed |

## 17. Open Questions

1. Whether points should be counted for approved requests only (§3.1). It would need a byte of the issuer.
2. Whether a cardholder who was locked out should get new points by a record, as from an issuer's telephone desk.
3. Whether the end of a hold should give a virtual card its amount back at all (§5.3). An issuer who sells the card as a hard cap would say no.
