---
node: card-year
---

# Decision: Acquirers, the Banks on the Merchants' Side

**Status: draft for decision. Nothing described here is built, and no option is chosen until Julian chooses it.**

## 1. Context

A card payment has two banks. The issuer gave out the card and answers the request. The acquirer works for the merchant: it sends the request, claims the money, and is owed it. The card year has issuers only. Its stream enters as if from one acquirer (`../card-year-design.md` §5), and a posted purchase raises what a cardholder owes while nobody is owed anything for it.

This area gives each merchant a bank and each bank a running position. It also says what happens when a message comes from the wrong bank.

Words are used as the leaves define them: *leg*, *intake*, *window*, *settlement step*, *approval* and *hold* in `../rules/rules-design.md` §1.1, *barrier* in its §7. A purchase can be cleared in *parts*, numbered 0 to 31 (`../rules/approval-parts-design.md`). These are used besides:

| Word | Meaning |
|---|---|
| Bank | An issuer or an acquirer |
| Position | What a bank is owed for everything posted so far, or, when negative, what it owes. An obligation, not a transfer |
| Wrong bank | Of a message: the acquirer it names is not the one of the merchant it names |
| Other merchant | Of a clearing: it names a merchant that is not the one of the approval. Its bank may well be right for the merchant it names |

**What published text says**

| Source | State | What it settles |
|---|---|---|
| Transaction Processing Rules (Mastercard), edition of 9 June 2026: rules 1.2, 2.1, 2.11.2, 2.13.2, 2.18.1, 3.15, 3.15.1 | read in part, in their own text; the whole searched for a presentment by another acquirer | Below |
| 12 CFR 1026.12(e)(2) | opened and read (eCFR, issue 2026-12-22) | The issuer credits a refund within 3 business days of receiving the credit statement. There is no exception for a statement that came through the wrong bank |
| The network's Chargeback Guide and its clearing specifications | not opened | What becomes of a claim by a bank that has no part in the purchase is therefore unknown here |

- An acquirer obtains authorizations for its merchants (1.2) and passes the answer on (2.1). It presents a purchase to the issuer within a set time; a late one is still accepted when nothing is wrong with the account or it can be honoured (3.15.1).
- It sends accurate clearing data, corrects and resubmits what is rejected, and balances its clearing against a daily net settlement advisement (2.18.1).
- An issuer posts a refund within one day of receiving its clearing. It must not decline a refund's request for a format error alone (2.13.2).
- An issuer releases the hold within 60 minutes of matching a reversal to its request. The identifiers named for the match are those of the request; the sender's bank is not among them (2.11.2).

Nothing read covers a presentment by the wrong bank.

## 2. Criteria

In the project's order; the first two are gates.

- **G1, no change to the engine** (inherited, `intake-and-settlement.md`).
- **G2, earlier rules versions keep every byte.**
- **K1, no money disappears,** and nobody is charged or left uncredited by another party's mistake without a trace.
- **K2, an outcome can be checked from the table.**
- **K3, an attack that can fail lands with it.**
- **K4, the thinnest complete slice first.**
- **K5, true to published text,** as far as it was read.
- **K6, room.**

| Place | State |
|---|---|
| APPROVAL `40..42` | given to this area for the acquirer's number |
| APPROVAL, a byte that `card.issuer` may write | none is free. Choice D says how one can be made |
| Payload | `36..38` on the two authorization legs; an offset free on `CLEARING`, `REVERSAL` and `REFUND` |
| REFUND slot | one bit written at intake |
| WORLD `32..64` | held for positions, but four 64-bit sums are too few for several banks. Not used |
| Slots | a slot kind of its own, so `slot_count` grows |
| Record kinds, response codes, AUTH, LEDGER, STATEMENT | nothing needed |

## 3. The Choices

### Choice A. How much of a bank?

**A1. None.** One implied acquirer, as today.
**A2. A number.** Each merchant belongs to one of `Q` acquirers by the formula `1 + (merchant mod Q)`, like the one that gives an account its issuer. Messages carry the number, and it is checked.
**A3. A number and positions.** As A2, and each bank has a slot in which settlement keeps its position. A posted purchase of 10,000 cents moves the issuer to −10,000 and the acquirer to +10,000.

| | A1 | A2 | A3 |
|---|---|---|---|
| Bytes | none | two in the payload | also APPROVAL `40..42` |
| `slot_count` | unchanged | unchanged | one slot per bank and one more: 8 for 4 issuers and 3 acquirers |
| Response codes, masks, chain | unchanged | unchanged | unchanged |
| Can be attacked | nothing | a contradicting number | also sums over all accounts |

**Why a formula.** The value that proves a chip's request covers the merchant. When the bank follows from the merchant, the value need not cover it.

**What positions are worth.** Realism first: who is owed, and a net per day. For the proof they are modest. They are the only figure that every account writes. But they are written in the settlement step together with the balances and saved by the same commit, so a restart cannot lose one side alone, and a purchase posted twice already shows in the account.

A test that all positions add up to zero is weak, because one step writes both sides. The strong test adds each bank's position up again from the approvals.

**Recommended: A3.** No bank pays another, no fee passes between them, and the card year stays without interchange and without transfers between banks (`../card-year-design.md` §1).

### Choice B. A message from the wrong bank

A request is answered: the network has no route, code 4. The other three ask nothing, and the answer differs for each. Example: `Q = 3`, so merchant 77 belongs to bank `1 + (77 mod 3) = 3`.

**A charge.** B1 refuses it, as a dead letter. B2 posts it and owes the sender. B3 posts it and owes the merchant's bank. One approval of 10,000:

| Case | B1 | B2 | B3 |
|---|---|---|---|
| 1. Cleared by 3 | charged 10,000, 3 is owed | the same | the same |
| 2. Cleared by 1 only | charged 0; the hold ends by expiry | charged 10,000, **1** is owed | charged 10,000, 3 is owed |
| 3. Cleared by 1, then by 3 as the same part | charged 10,000, 3 is owed | charged 10,000, **1** is owed; the right claim is dropped as a repeat | charged 10,000, 3 is owed |
| 4. As case 2, and the cardholder never pays | statement of 0, nothing due | statement of 10,000, minimum 2,500, past due, late fee 2,500 | as B2 |

**Recommended: B1.** A rejected claim is corrected and sent again (2.18.1), and until then nobody is charged. The claim stands in the dead letters. The hold ends when it would have ended with no claim at all. If the right claim comes after that, it is posted in full and marked late, as any late one is.

**A refund.** Credited, or refused in the same way? A statement of 60,000 with a minimum of 2,500; everything is returned, and the refund of 60,000 arrives from the wrong bank before the due day.

| Case | Refused | Credited and marked |
|---|---|---|
| 1. Never sent again | owes 60,000 for goods returned; fee 2,500, past due | owes 0, no fee |
| 2. Sent again by the right bank after the due day | owes 2,500; past due, grace lost | owes 0; the second is a repeat of the same number and changes nothing |
| 3. Sent again before the due day | owes 0 | owes 0 |
| 4. Refund of 1,000 on that statement, never sent again | owes 1,000 too much | owes 59,000 |

**Recommended: credit it,** book it against the bank of the merchant it names, and mark it on its slot. The cardholder has no part in the mistake, and 1026.12(e)(2) and rule 2.13.2 name no such exception. Nothing new is opened: a refund that names no purchase at all is credited too (`refunds.md`).

**A reversal.** Credit 50,000, an approval of 30,000, taken back on day 1 through the wrong bank.

| Case | Refused | Takes effect |
|---|---|---|
| 1. A purchase of 25,000 on day 3 | declined: 20,000 free | approved |
| 2. A purchase of 15,000 on day 3 | approved | approved |
| 3. The hold's end, nothing cleared | day 8, by expiry | day 1 |
| 4. The purchase is cleared after all | posted | posted, marked as after the end |

**Recommended: it takes effect.** It moves no money and no position. The number it carries is read by nobody, as its merchant is today.

### Choice C. A clearing that names another merchant

A clearing can name merchant 78 and *that* merchant's bank, `1 + (78 mod 3) = 1`, for an approval of merchant 77. It does not contradict itself, so Choice B lets it pass. The operator that may refuse a message sees no slot content it could compare with.

**C1. The sender is owed,** and the first clearing fixes the bank for the approval.
**C2. The bank of the approval's own merchant is owed,** whoever sent the claim.
**C3. The issuer's operator ignores such a clearing.**

An approval of 10,000 for merchant 77, bank 3:

| Case | C1 | C2 | C3 |
|---|---|---|---|
| 1. 78 by bank 1, then the true claim as the same part | charged 10,000; **1** is owed; the true claim is dropped | charged 10,000; 3 is owed | charged 10,000; 3 is owed |
| 2. 78 by bank 1 only | charged 10,000; 1 is owed | charged 10,000; 3 is owed what it never claimed | charged 0, and **no trace** outside the input |
| 3. Part 0 of 6,000 as in case 1, then the true part 1 of 4,000 | charged 10,000; **1** is owed all | charged 10,000; 3 is owed all | charged 4,000; part 0 is lost unless sent again |
| 4. 78 for 12,000, then the true 10,000 | charged 12,000; 1 is owed | charged 12,000, marked as over the approval; 3 is owed | charged 10,000; 3 is owed |
| 5. A true claim whose `AUTH_RECORD` never came | charged 10,000; 3 is owed | charged 10,000; owed to nobody known | as C2 |

C1 pays the wrong bank and drops the right bank's claim, which is what B1 exists to prevent. C3 is best for the amount in case 4, but a claim would vanish without a dead letter, and the outcome would depend on whether the record leg came first.

**Recommended: C2.** The step that first posts an approval writes the bank that is owed into APPROVAL `40..42`: the bank of the merchant on the slot, or the number `Q + 1`, *unassigned*, when no `AUTH_RECORD` has come. Later parts follow it, also when the record arrives in the meantime. In a well-formed stream the unassigned position is always 0, so a value there is itself a sign of a lost leg.

Settlement writes the field, and may write any byte of a slot. That the bytes lie in the mask of `card.limit` therefore needs no exception, and the mask does not move.

### Choice D. Is a charge that names another merchant marked?

Under C2 the table does not show that case 1 or 2 has happened. A statement or a dispute would want to know.

**D1. No mark.** Only the input shows it.
**D2. A mark.** `card.issuer` compares the clearing's merchant with the one on the slot, both of which it may read, and sets a bit.

The bit needs a byte on APPROVAL that `card.issuer` may write, and none is free. One can be made without the engine. `card.limit` owns bytes `40..48` of every slot and uses `40..46`, on AUTH alone. In runs of this version its mask becomes `40..46`, and `46..48` pass to `card.issuer`. The network's side of disputes has been given APPROVAL `44..48` for an amount that settlement writes. It would move to `40..44`, the acquirer to `44..46`, and the mark would stand at `46`. No field of either is built.

A clearing that comes before the `AUTH_RECORD` cannot be compared and stays unmarked. The purchase is posted in full either way.

**Recommended: D2, if that exchange of places is made; otherwise D1,** with the sentence that a charge under another merchant's name is posted and can be told from others by the input alone.

## 4. Recommended First Slice

One rules version, the next free number when it lands, made of A3, the three answers of Choice B, C2 and D2.

**It needs** refunds before it, because it books them. It needs nothing from the limits on a card's use (`entry-limits.md`) and gives them nothing. The network's side of disputes can do without it, with one position of the issuer against the network. Landing before that area is a convenience: a chargeback then has a bank to go to. Landing after it means adding chargebacks and their answers to the sums here.

**Parameter.** `Q`, the number of acquirers, `1 ..= 65,534`, default 3.

**Intake.**

| Leg | From the wrong bank |
|---|---|
| `AUTH_DECIDE` | `card.network` finds no route: code 4, also when the issuer is late. Code 4 then has two causes, and only the input tells them apart |
| `AUTH_RECORD` | nothing; the decision stands on the other leg |
| `CLEARING` | dead letter, reason 11, `dlq_op_index = 0` |
| `REVERSAL` | takes effect |
| `REFUND` | taken; a bit on the refund's slot says so |

An `ADVICE` comes from the network and carries no acquirer.

**Slots.** PARTY slots: `I` issuers, `Q` acquirers, and the unassigned one, `I + Q + 1` in all. `card.edge` refuses a leg addressed to one. Settlement alone writes them:

| Off | Type | Field |
|---|---|---|
| 0 | i64 | `position`: all postings so far |
| 8 | i64 | `day_net`: the part since the last closed day |
| 16 | i64 | `last_net`: `day_net` as it stood when the last day closed |
| 24 | u32 | `last_day`: that day |

**Settlement.** What a step adds to `posted` lowers the position of the account's issuer and raises that of the bank on the approval. A credited refund does the opposite, with the bank of the refund's merchant. Payments, fees, interest and an issuer's own dispute credit move no position. A step that closes days posts first and then moves `day_net` to `last_net`. After missing TICKs all of it stands under the last of the closed days. A net for each day of a run is read from the barriers behind its midnights.

**Generator.** The bank follows from the merchant. Nothing is drawn and no purchase moves.

**The statement** shows nothing new.

**Invariants**, at every barrier of every stream unless stated:

- An acquirer's position, and the unassigned one, is the sum of `posted` over the approvals that name it, less the credited refunds of its merchants. An issuer's is minus the sum of `posted` over its accounts, plus their credited refunds.
- All positions add up to 0, and so do `day_net` and `last_net`. In the parent design this weak form stands as the area's attack; the line above takes its place.
- An approval names a bank exactly when something of it is posted. A named bank other than the unassigned one is that of the approval's merchant.
- In a well-formed stream the unassigned position is 0, no refund is marked and no charge is marked.

**No change into this version during a run,** because `slot_count` changes. Earlier versions keep masks, slots and bytes.

**What is given up**

- No bank pays another. No interchange, no settlement account.
- A merchant has one bank, for the whole run. Large merchants use several.
- A bank can be owed money that another bank claimed (Choice C, case 2).
- A posting without a request names no creditor.

## 5. The Attack That Lands with It

| Edge | Cases |
|---|---|
| Number | wrong on each kind of leg; 0 and `Q + 1`; `Q = 1` |
| Charge | wrong before, after and between right parts; the five cases of Choice C; right claim after the hold's end |
| Refund | from the wrong bank before and after a due day; sent again by the right one; larger than its purchase; for a merchant with no posted purchase, whose bank's position goes below 0 |
| Record leg | missing; arriving in the window of the clearing, and one later |
| Days | several closed by one step |
| Kill | between two postings of one day |

**How it could pass while the feature is wrong**

1. **The positions add up to zero and are all wrong.** *Prevention:* the sums over approvals, and `last_net`, which is not 0 at midnight.
2. **The bank is taken from the clearing.** In a well-formed stream it is the same. *Prevention:* a floor on postings from a clearing that names another merchant, and on postings without a record leg.
3. **The refund's mark is set and the credit is missing.** *Prevention:* a due day directly behind such a refund.

Planted defects to be caught: positions moved by the approved amount; a refund with the wrong sign; the bank changed when the record leg comes late; a repeated clearing booked twice; a refused charge that releases the hold.

## 6. What Only Julian Can Decide

For a reader who does not know the project: the card year is a simulation of US credit card accounts with invented data, banks and cards. Messages are handled as they come, and once an hour a *settlement step* posts purchases, credits payments, and at midnight closes days and cuts statements. Two independent programs compute the same year and are compared byte for byte while one of them is killed at random, so every case needs exactly one answer. Rules are added in numbered versions, and an old version never changes. "Reversing later" therefore always means a new version, and what is named below is its extra cost.

1. **Does every merchant belong to one acquirer by a fixed formula, and is a request through any other declined as having no route?** Recommended: yes.
   *Rests on:* rule 1.2 for the acquirer's part; the formula and the decline are house rules. Large merchants use several banks. *Reversing later:* moderate. A free assignment also changes what a chip's proof has to cover.
2. **Does each bank get a running position and a daily net for posted purchases and refunds, without money ever moving between banks?** Recommended: yes.
   *Rests on:* rule 2.18.1, which has a daily net for each customer. Interchange is left out, so the figures are not what real banks would settle. *Reversing later:* cheap in rules, but the layout of the table changes.
3. **Is a charge sent by the wrong bank refused until the right bank sends it?** Recommended: yes.
   *Rests on:* rule 2.18.1 on rejected claims; nothing read covers this very case. *Reversing later:* one check in the layout, costly in results: cardholders are charged who were not.
4. **Is a refund sent by the wrong bank credited all the same, and marked?** Recommended: yes.
   *Rests on:* 12 CFR 1026.12(e)(2) and rule 2.13.2. Refusing it can cost the cardholder a late fee on goods already returned. *Reversing later:* as for question 3.
5. **Does a reversal sent by the wrong bank release the hold?** Recommended: yes.
   *Rests on:* rule 2.11.2, whose list of what to match by does not name the bank. *Reversing later:* cheap.
6. **When a charge names another merchant than the approved one, is the cardholder charged, and is the approved merchant's bank owed the money?** Recommended: yes.
   *Rests on:* a house rule. The approval is the one record of who was meant. The other bank would dispute this in reality. *Reversing later:* moderate; positions of whole runs change.
7. **Is such a charge marked?** Recommended: yes, if two fields that are not built yet change places to make room.
   *Rests on:* nothing published; a dispute would want to know. *Reversing later:* cheap to add while the place is free, impossible after.
