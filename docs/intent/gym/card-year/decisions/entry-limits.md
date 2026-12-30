---
node: card-year
---

# Decision: Acquirers and Controls on a Card's Use

**Status: draft for decision. Nothing described here is built, and no option is chosen until Julian chooses it.**

## 1. Context

Five things about a card payment are still missing once stand-in, reversals, interest, refunds, the front of the path, disputes and tokens have landed:

1. **Acquirers.** The stream enters as if from one bank on the merchants' side, and nobody is owed anything for a posted purchase.
2. **Limits by entry method.** A request that proves nothing about the card is approved on credit alone and marked "claimed".
3. **A counter in the chip.** A copied chip that holds the card's key is not noticed.
4. **A slot per card number.** The stream names the account beside the number, so the pipeline checks a number and never finds an account by it.
5. **Giving back what a virtual card had spent.** Its limit is used up at the decision, for good, also when the purchase never happens.

This document says what each needs, what room there is, and which are worth building. They are independent of each other: each can be taken or left alone. The areas they stand on are described in `stand-in.md`, `refunds.md`, `front-of-path.md` and `tokens-and-virtual-cards.md`, none of which is built at the base of this draft; what they leave free is taken from their texts.

Words are used as the leaves define them: *leg*, *intake*, *window*, *settlement step*, *approval*, *hold* and *current cycle* in `../rules/rules-design.md` §1.1, *barrier* in its §7. These are used besides:

| Word | Meaning |
|---|---|
| Acquirer | The bank that takes a merchant's card payments into the network and is owed the money for them |
| Position | What one bank owes the others, or is owed, for everything posted so far. An obligation, not a transfer |
| Entry method | How the card's data reached the terminal: chip, contactless, swiped stripe, typed number, card on file, online checkout |
| Proven, claimed, refused | The outcome of checking a request's evidence. *Proven*: a value made with the card's key fits the request. *Claimed*: nothing was offered to check. *Refused*: what was offered is wrong |
| Request number | The number of an approval within its account. The value of a proven request covers it |
| Counter | A number the chip raises by one at each use, apart from the request number |
| Card left | What a virtual card may still approve |

**What published text says**

| Source | State | What it settles |
|---|---|---|
| Transaction Processing Rules (Mastercard), edition of 9 June 2026: rules 1.2, 2.1, 2.2, 2.2.2, 2.7.1, 2.18.1, 3.1.1, 3.15, 3.15.1, 5.3, 7.6, Appendix C, and the regional additions to 2.2 and 2.2.2 | read in part, in their own text; the whole was searched for "transaction counter", "ATC", "entry mode" and "DE 22" | Below |
| 12 CFR 1026.12(b); comments 12(b)(2)(iii)-1 to -3 | opened and read (eCFR, issue 2026-12-22) | A cardholder owes at most $50 for unauthorized use, and nothing at all when neither the card nor another sufficient identification was presented. The comment's example is a purchase by telephone or internet with the number alone. A stripe without a secret code does not identify the cardholder either |
| EMV specifications, Books 1 to 4 | not opened | That a chip counts its transactions is general knowledge here and rests on no text |
| The network's Chargeback Guide, its message specifications, and its form for stand-in limits | not opened | Who bears a loss by entry method, and the network's default limits, are therefore unknown here |

What the manual supports:

- **Acquirers.** An acquirer obtains authorizations for its merchants and routes them by account range (1.2). It passes the issuer's answer on (2.1). It presents a transaction to the issuer within a set time (3.15.1). It must send complete and accurate clearing data, correct and resubmit what is rejected, and balance its clearing against a daily net settlement advisement, which counts as the definitive record of the funds moved (2.18.1).
- **Entry method.** Typing in a number does not prove that the card was present (3.1.1). A chip card at a chip terminal is read by its chip, with a cryptogram (7.6). For a fall from chip to stripe, issuers in several regions must decline; elsewhere they *may* (2.2 and its additions). For the United States that leaves the choice to the issuer.
- **Limits by entry method exist in stand-in.** The additions to 2.2.2 for the United States let debit programs set limits separately for card-present and card-not-present purchases, with least counts and amounts per day. That concerns debit and the network's limits.

What it does not support: no rule read sets or forbids an issuer's own limit by entry method for US credit cards, and none gives a figure. The manual never mentions a chip's transaction counter. Nothing read says what happens when an acquirer presents a purchase of a merchant that is not its own. **Every limit value below is therefore a house rule.**

## 2. Criteria

In the project's order; the first two are gates.

- **G1, no change to the engine** (inherited, `intake-and-settlement.md`).
- **G2, earlier rules versions keep every byte.** Every byte, bit and code claimed here is reserved, zero or unused below the version that claims it.
- **K1, no money disappears.** A message that contradicts itself has one stated outcome and leaves a trace.
- **K2, an outcome can be checked from the table.** An invariant can judge it at a barrier without repeating the pipeline's work.
- **K3, an attack that can fail lands with it,** and preferably one that no earlier area has.
- **K4, the thinnest complete slice first.**
- **K5, true to how cards work,** as far as text that was read says so.
- **K6, room.** What is claimed must be free, and what is left must be known.

**Room.** Free after the areas named in §1:

| Place | Free | Held or taken by |
|---|---|---|
| AUTH | byte `39`, in the zone of `card.network`; bytes `46..48`, in the zone of `card.limit`. **Three bytes in all, none in the issuer's zone** | `6..8` interest; `32..39` stand-in; `40..46` request limit; `48..64` tokens |
| APPROVAL | `36..40`, in the zone of `card.network`; `40..48`; one bit of byte `1`; `legs` bits 6 and 7 | `24..32` parts and reversals; `32..36` and `51` refunds; seven bits of byte `1` front of the path |
| LEDGER | `28..32`, `60..64` | interest, refunds |
| STATEMENT | no byte; `flags` bits 3 to 7 | |
| WORLD | `32..64`, held for clearing and settlement positions | |
| Response codes | 11 to 14 | four bits in the decision log, 15 is `UNLOGGED` |
| Payload of the authorization legs | `22..24`, held for a counter; `32..64`, held for tokens but for what the front of the path makes needless | |

Other later areas may want the same places. What this document needs is stated per choice, and nothing here is reserved.

What each item needs, in one view:

| Item | Needs | Is it there? | Engine |
|---|---|---|---|
| Acquirers with positions | one payload field; two bytes of APPROVAL; one slot per bank | yes; `slot_count` grows by the number of banks | as it is |
| Limits by entry method | AUTH `39`; one response code | yes | as it is |
| Counter | AUTH `46..48`; payload `22..24` | yes, and it takes the last of AUTH | as it is |
| Slot per card number, as a true swap | a stage in front of the slot lookup, or access to a second slot | **no** | **must change** |
| Giving back a virtual card's spending | one bit of APPROVAL | yes | as it is |

## 3. The Choices

### Choice A. Who sends a request, and who is owed the money?

**A1. Nobody new.** One implied acquirer, as today.

**A2. A number.** Each merchant belongs to one of `Q` acquirers by a formula like the one that gives an account its issuer: `acquirer = 1 + (merchant mod Q)`. Requests, clearings, reversals and refunds carry it, and it is checked.

**A3. A number and positions.** As A2, and each bank, issuer or acquirer, has a slot of its own in which settlement keeps its position. A posted purchase of 10,000 cents moves the issuer to −10,000 and the acquirer to +10,000. A credited refund moves both back.

| | A1 | A2 | A3 |
|---|---|---|---|
| Bytes | none | two in the payload | also APPROVAL `36..38`, and a slot kind PARTY |
| `slot_count` | unchanged | unchanged | `+ I + Q`: 7 slots for 4 issuers and 3 acquirers |
| Response codes | none | none: 4 `DECLINED_NO_ROUTE` covers it | the same |
| Masks and chain | unchanged | unchanged | unchanged |
| Can be attacked | nothing | a contradicting number, refused by a stateless check | also sums over all accounts, counted twice or lost at a restart |
| Used by | — | — | the network's side of disputes, which needs somebody to charge back to |

WORLD `32..64` holds four 64-bit sums. That is one position for each of four banks and no more, so several acquirers do not fit there.

**Why a formula and not a free table.** The value of a proven request covers the merchant. When the acquirer follows from the merchant, the value need not cover it, and its message layout stays as it is. A free table would need either that or a new layout.

**What makes A3 worth it.** Every other figure belongs to one account. Positions are the first that all accounts write, and the first that must be right across the whole table. That they sum to zero is a weak test, because one step writes both sides: a purchase counted twice still sums to zero. The strong test is that each position equals the posted amounts of its own accounts or merchants, added up again from the approvals.

A2 alone is a label with a check behind it. **Recommended: A3.** Positions are obligations. No bank pays another, no fee passes between them, and the card year goes on without transfers between banks and without interchange (`../card-year-design.md` §1).

### Choice B. A clearing from the wrong acquirer

A request with an acquirer that is not the merchant's is answered: the network has no route, code 4. A clearing asks nothing, so there is nobody to answer.

**B1. Refuse it.** A dead letter, like any leg that contradicts itself.
**B2. Post it and owe the sender.**
**B3. Post it and owe the merchant's own acquirer.**

Worked by hand with `Q = 3`. Merchant 77 belongs to acquirer `1 + (77 mod 3) = 3`. One purchase of 10,000 is approved; the account owes nothing else.

| Case | B1 | B2 | B3 |
|---|---|---|---|
| 1. Cleared by 3 | charged 10,000; 3 is owed 10,000 | the same | the same |
| 2. Cleared by 1 only | charged 0; the hold lasts until it expires; nobody is owed | charged 10,000; **1** is owed 10,000 | charged 10,000; 3 is owed 10,000 |
| 3. Cleared by 1, then again by 3 as the same part | charged 10,000; 3 is owed 10,000 | charged 10,000; **1** is owed it, and the right clearing is dropped as a repeat | charged 10,000; 3 is owed 10,000 |
| 4. Two parts: 6,000 by 3, then 4,000 by 1 | charged 6,000; the hold of 4,000 expires | charged 10,000; 3 is owed 6,000 and 1 is owed 4,000, which needs an acquirer for each part | charged 10,000; 3 is owed 10,000 |
| 5. As case 2, and the cardholder never pays | statement of 0, nothing due | statement of 10,000, minimum 2,500; missed, so past due and a late fee | as B2 |

B2 pays the wrong bank and drops the right bank's claim. B3 charges correctly but believes one half of a message that contradicts itself. B1 costs the merchant a charge until its bank sends a correct one, which is what the manual asks of a rejected clearing (2.18.1). The claim stays visible in the dead letters.

The same holds for a refund from the wrong acquirer: the cardholder is credited when the right one sends it.

**Recommended: B1.** The test needs the record alone, so `card.edge` makes it.

A clearing that names another merchant *together with that merchant's* acquirer does not contradict itself. The merchant of a clearing is not compared with the request's today, and that stays so. The first clearing accepted for an approval fixes its acquirer.

### Choice C. Limits by entry method

Requests that are proven are not touched by any option.

**C1. None.** Credit, the request limit and stand-in's limits stay the only bounds.

**C2. A ceiling on the amount** of one claimed request, for each of swiped, typed, on file, and online without proof. Four run parameters, no state.

**C3. A count** of an account's claimed requests in the current cycle, at most a run parameter. One byte of state.

**C4. Both.**

Worked by hand: ceiling for a typed number 20,000, count 3, plenty of credit, issuer in time unless stated. Amounts approved:

| Case | C1 | C2 | C3 | C4 |
|---|---|---|---|---|
| 1. Chip, 25,000 | 25,000 | 25,000 | 25,000 | 25,000 |
| 2. Typed, 25,000 | 25,000 | 0 | 25,000 | 0 |
| 3. Four typed of 5,000 | 20,000 | 20,000 | 15,000 | 15,000 |
| 4. 39,998 split into two typed of 19,999 | 39,998 | 39,998 | 39,998 | 39,998 |
| 5. Five typed of 19,999 | 99,995 | 99,995 | 59,997 | 59,997 |
| 6. Three typed of 90,000 | 270,000 | 0 | 270,000 | 0 |
| 7. Count used up, then a typed 5,000 while the issuer is late | 5,000 by stand-in | 5,000 by stand-in | 0 | 0 |

Only C4 bounds what a stolen number can take in a cycle: here `3 × 20,000 = 60,000`. No option touches a balance or a due date directly; they only decide which purchases happen.

| | C2 | C3 |
|---|---|---|
| Bytes | none | AUTH `39` |
| What a kill can lose | nothing | the count |
| Catches | one large purchase | many small ones |
| Costs | large honest purchases on file or online | an honest cardholder with many online purchases, late in the cycle |

**Where it is tested.** In `card.network`, which can read the outcome that `card.edge` leaves in its scratch byte and which owns AUTH `39`. The limits then also hold when the issuer is late. The outcome travels in the network's own scratch byte, so no mask changes and no operator is added.

**What counts.** A claimed request that has a route and an amount within its ceiling. The network cannot see the issuer's decision, so a request later declined for lack of credit has counted too, as it does for the request limit (`../rules/mid-year-rule-design.md` §5.4). A request number below the highest seen is refused and not counted, also as there: otherwise sending numbers in descending order would evade the count.

**When it returns to 0.** At the close of the cycle. A daily count would be 0 at every barrier of a well-formed stream, because each commit there follows the step at midnight, and a restart that lost it would go unnoticed.

**Code and order.** One new response code, `DECLINED_ENTRY`, for both limits. The approval holds amount, method and outcome, so a reader can tell which one refused: the amount is above the ceiling or it is not. The tests run in the order route, credential, open account, presentation, request limit, **entry limit**, the virtual card's own controls, credit. A late request over either limit is declined by stand-in with its code 7 and uses none of stand-in's limits.

**Recommended: C4**, with either limit switched off by the value 0.

### Choice D. A counter in the chip

**Is it possible?** Yes. Interest takes the last bytes that the issuer's operator could use, but AUTH `46..48` lies in the zone of `card.limit`. That operator sees every request before the issuer does and can read the outcome of `card.edge`. The payload has two bytes held for it.

**What would it prove that request numbers do not?**

| Attack | Stopped today by | A counter adds |
|---|---|---|
| The same request sent again | the decision log and the request number | nothing |
| An old proven value under a new request number | the value, which covers the request number | nothing |
| A proven value moved to another amount, merchant or account | the value | nothing |
| **A copied chip that holds the key** and makes fresh, correct values | nothing | **two devices share one row of numbers, and one of them comes second** |

So it detects clones and only clones. It has to be added to what the value covers and must not take the request number's place there. A replay would otherwise be caught by a memory where a computation catches it now, and under a late issuer it would not be caught at all.

**D1. None.**
**D2. The highest counter seen,** 16 bits. A request must be above it.
**D3. The highest counter in 12 bits, and four bits** for the numbers just below it that were passed over and may still come. The form is that of `payments_owed` for overtaken payments (`../rules/rules-design.md` §5.6). An account has at most 2,047 requests in a run, so 12 bits are enough.

Worked by hand: genuine requests of 4,000 with counters 5, 6, 7; a clone's requests are of 9,000.

| Case | D1 | D2 | D3 |
|---|---|---|---|
| 1. 5, 6, 7 in order | 12,000 | 12,000 | 12,000 |
| 2. 5, 7, 6: two change places | 12,000 | 8,000; a genuine request is refused | 12,000 |
| 3. 5, 6, then the clone's 6 | 17,000 | 8,000; clone refused | 8,000; clone refused |
| 4. 5, the clone's 6, then the genuine 6 | 17,000 | 13,000; the **genuine** one is refused | as D2 |
| 5. 5, the clone's 100, then 6 and 7 | 21,000 | 13,000; the genuine chip is refused until it passes 100 | as D2 |
| 6. As case 3, with the issuer late for the clone | 17,000 | 17,000; the network cannot see the counter | as D2 |

Cases 4 and 5 are the honest limit of the idea: the counter shows that there are two devices, not which one is the copy. The card year has no way to block or replace a card, so nothing follows from the discovery but declines.

**What it brings.** A failure with a clear meaning: a restart that loses the counter accepts the clone. In kind it is the same as losing the request limit's counters, which is attacked already. A token in a phone has a chip counter of its own, for which there is no room; the counter covers the card's own number alone.

| | D2 | D3 |
|---|---|---|
| Bytes | AUTH `46..48`, payload `22..24` | the same |
| Response code | none: `DECLINED_PRESENTATION`, on an approval whose outcome is "proven" | the same |
| Also | a new layout of the message that the value covers | the same |
| Leaves on AUTH | nothing, once Choice C has byte `39` | nothing |

**Recommended: D3, but last.** It closes a gap that the front of the path names, at the price of the last two bytes of AUTH. When another area needs those bytes for money, it should have them, and D1 holds. The card year then says: *a copied chip that holds the card's key is not detected.*

### Choice E. A slot for each card number

The engine finds the slot from the record's `domain_id` before any operator runs. The account is therefore named by the stream, and the pipeline can only check that the number belongs to it.

| Option | What it gives | Why it falls short |
|---|---|---|
| **E1. Check, do not swap** | as with tokens today | the swap itself is never shown |
| **E2. A slot kind CARD**, `P` for each account, addressed by legs of their own | room for many numbers, months, counters | the card's verdict meets the account's decision only at settlement, after the approval has left the pipeline |
| **E3. An account slot for each number**, each with the whole credit | a decision per number | two numbers spend the same credit in one window. Limit 10,000, 8,000 on each: 16,000 approved, where one slot approves 8,000 |
| **E4. A program in front** that replaces the number by the account | a true swap | it lies outside everything that is killed and compared; its table is fixed for the run, so there is nothing to lose |
| **E5. A stage in the engine**, in front of the lookup, that maps many numbers to one slot | a true swap, with a mapping that a savepoint holds and a kill can lose | **an engine change** |
| **E6. Reading a second slot** from an operator (request 5 in `../engine/engine-design.md` §8) | a card's slot at the moment of the decision, and with it counters and limits per number | **an engine change**; the stream still names the account |

A slot kind alone does not solve it. With `P = 4` it would cost little: `slot_count` becomes `1 + A × (2 + C + N + F + D + P)`, where `F` and `D` are the places for refunds and disputes. For the year with 12 statements, 2,047 approvals, 66 refunds and 8 disputes that is 2,139 slots an account and not 2,135. The obstacle is access and not size.

E5 is more than an addition. The engine has a deferred idea of a key directory (`NC-CORE-STATE-041`), but that gives every key a slot of its own; here several keys must lead to one. The mapping would change during the run, be part of every savepoint, and be read before a record is given to a partition. All of that is a contract of the engine, with its own proofs.

**Recommended: E1.** The card year says: *the pipeline checks that a number belongs to the account the stream names. It never finds an account by a number.* If a true swap is wanted, E5 is a proposal to the engine, to be judged by whether other applications need it.

### Choice F. Giving back what a virtual card had spent

A virtual card's limit falls at the approval. The account's own credit comes back when a purchase is reversed, cleared for less or expires; the card's limit does not.

**F1. Never.**
**F2. After a reversal, and after a final clearing below the approved amount.**
**F3. The card follows the account.** An approval uses of the card what it uses of the credit: its hold, then what is posted. This gives back at expiry too, and takes more for a clearing that is larger or comes after the end.

Worked by hand on a card with a limit of 10,000:

| Case | F1 | F2 | F3 |
|---|---|---|---|
| 1. 8,000 approved and reversed; then 5,000 | declined | approved | approved |
| 2. 8,000 approved, cleared finally at 6,000; then 3,000 | declined | approved, 1,000 left | approved, 1,000 left |
| 3. 8,000 approved, never cleared, expired; then 5,000 | declined | declined | approved, 5,000 left |
| 4. As case 3, then the 8,000 are cleared after all | 8,000 charged | 8,000 charged | **13,000 charged** on a card of 10,000; −3,000 left |
| 5. 8,000 approved, cleared at 9,500; then 1,000 | approved; 10,500 charged | approved; 10,500 charged | declined; 9,500 charged, 500 left |
| 6. A single-use card, approved and reversed | stays ended | stays ended | stays ended |

All of them need to know at settlement that an approval was made with the virtual card. An account has one such card in a run, so one bit is enough. `card.issuer` sets it from the number on the `AUTH_RECORD` leg.

F3 lets the amount left go below zero, and it must: were it cut off at 0 in case 4, a later reversal of the 5,000 would leave 5,000, though 8,000 of the 10,000 are spent. Kept signed, −3,000 + 5,000 leaves the correct 2,000. The field has 32 bits and the greatest limit is 99,999,999, so a sign fits.

Case 4 is the price of F3. The account carries the same risk with every expired hold, and the issuer must post a late clearing anyway.

**Recommended: F3.** One rule instead of a list of exceptions, and an invariant that adds up. A refund gives nothing back under any option: the purchase happened.

### Choice G. One version or several?

**G1. One version** for everything taken.
**G2. Two versions**: acquirers with positions first, then the controls on a card's use (Choices C, D and F).
**G3. Four versions**, one for each.

Acquirers share no byte, no record and no failure with the controls. They need none of the front of the path or tokens, and the network's side of disputes needs them. The controls need both. Together in one version, a wrong digest could come from either. Among the controls, each can be switched off by a parameter, which tells them apart without a version of its own.

**Recommended: G2**, acquirers first and before the network's side of disputes.

If something has to go, this order loses least: the slot per number (not built in any case), the counter, the giving back, the limits by entry method, the acquirers.

## 4. Recommended First Slice

Two rules versions, each the next free number when it lands.

### 4.1 Acquirers and positions (A3, B1)

**Parameter.** `Q`, the number of acquirers, `1 ..= 65,535`, default 3.

**Payload.** A `u16` `acquirer` on both authorization legs, `CLEARING`, `REVERSAL` and `REFUND`, at an offset free on all of them. An `ADVICE` comes from the network and carries none.

**Intake.**

| Leg | Acquirer is not the merchant's |
|---|---|
| `AUTH_DECIDE` | `card.network` finds no route: code 4, whether or not the issuer is late |
| `AUTH_RECORD` | nothing; the decision stands on the other leg |
| `CLEARING`, `REVERSAL`, `REFUND` | dead letter, reason 11, `dlq_op_index = 0` |

On an accepted `CLEARING`, `card.network` writes `acquirer` to APPROVAL `36..38` when that field is 0. The bytes lie in its mask already, but until then it writes nothing on an approval, so the engine leaf has to grant it this field. The clearing is the source because a purchase can be posted whose `AUTH_RECORD` never came, and its slot then holds no merchant.

**Slots.** PARTY slots stand after all others: `I` issuers, then `Q` acquirers. `slot_count` grows by `I + Q`. No leg may be addressed to one; `card.edge` refuses it. Settlement alone writes them. Proposed fields:

| Off | Type | Field |
|---|---|---|
| 0 | i64 | `position`: all postings so far; negative when the bank owes |
| 8 | i64 | `day_net`: the part since the last closed day |
| 16 | i64 | `last_net`: `day_net` as it stood when the last day closed |
| 24 | u32 | `last_day`: that day |

**Settlement.** Whatever a step adds to `posted` goes to the position of the account's issuer, negative, and of the approval's acquirer, positive. A credited refund does the opposite, with the acquirer of the refund's merchant. Payments, fees and interest are between issuer and cardholder and move no position. A step that closes days first posts, then moves `day_net` to `last_net`; after missing TICKs all of it stands under the last of the closed days. `last_net` is there because `day_net` is 0 at every midnight.

**Generator.** The acquirer follows from the merchant, so nothing is drawn and no purchase moves.

**Invariants**, at every barrier of every stream unless stated:

- The positions sum to 0, and so do `day_net` and `last_net`.
- An acquirer's position is the sum of `posted` over the approvals that name it, less the credited refunds of its merchants.
- An issuer's position is minus the sum of `posted` over its accounts, plus their credited refunds.
- An approval has an acquirer exactly when a clearing was taken for it.
- In a well-formed stream the acquirer of an approval is that of its merchant.

### 4.2 Controls on a card's use (C4, D3, F3)

**Parameters**, all house rules:

| Parameter | Proposed default |
|---|---|
| Ceiling, swiped | 50,000 cents |
| Ceiling, typed | 20,000 cents |
| Ceiling, on file | 100,000 cents |
| Ceiling, online without proof | 50,000 cents |
| Claimed requests per account and cycle | 40, at most 255 |
| Counter on or off | on |
| Giving back on or off | on |

A ceiling or count of 0 means none. The generator's amounts reach 150,000 cents, so each ceiling is met. Whether 40 is met often enough depends on the shares of the entry methods, and the value is to be fitted to them.

**Bytes.** AUTH `39`: claimed requests in the current cycle, written by `card.network`, set to 0 by the cycle close. AUTH `46..48`: the highest counter and its four bits, written by `card.limit`. APPROVAL byte `1`, last bit: made with the virtual card, written by `card.issuer`. Payload `22..24`: the counter, `1 ..= 4,095` for chip and contactless with the card's own number, otherwise 0; anything else is a dead letter. Response code: the next free one, 11 is expected.

**The counter test.** It is made only for a request whose value is proven, so a forged one cannot move the counter. It is made for a late request too: the counter moves, and the answer stays the network's. `card.limit` passes the result in its own scratch byte. The issuer looks at it only for a request that it decides, so a repeated leg changes nothing.

**Settlement.** For an approval with the bit, whatever the step adds to hold plus posted amount comes off the virtual card's amount left, and whatever it takes away goes back. The confirming step moves nothing, because the decision has taken the amount already. The state of the card is not touched: an ended card stays ended.

**Generator.** New draws under concern numbers of their own give a few accounts a cloned chip from some day on, and let some stolen numbers be used in runs of small amounts. Purchases of the cardholder do not move.

**Invariants**

- In a well-formed stream: no approved request with outcome "claimed" is above its ceiling, and an account has at most the allowed number of them between two cycle closes. Both are read from the approvals and not from the counter.
- At every barrier: the count is at most its limit.
- The new code stands only on approvals with outcome "claimed", and `DECLINED_PRESENTATION` with outcome "proven" only on chip and contactless, in a well-formed stream.
- In a well-formed stream, at a clean barrier: a virtual card's issued limit less its amount left is the sum of hold and posted over the approvals with the bit. The issued limit stands in the ingress.

### 4.3 For both

**The statement** shows nothing new. It lists purchases, and none of this changes what a posted purchase looks like.

**No change into either version during a run.** The first changes `slot_count`. In the second, the counters would start in the middle of a cycle, and approvals made before would lack their bit.

**Earlier versions.** Masks and chain stay as they are. Nothing is recorded for a control that is off. With ceilings and count 0 and both switches off, the second version differs from the one before it only in the message under the value and in the run tag.

**What is given up**

- No bank pays another. No interchange, no fee between banks, no settlement account.
- A merchant never changes its acquirer.
- Entry limits count requests, not approvals, and one code covers both limits.
- A limit for a claimed request rests on what the terminal said. A thief who has the key is "proven" and meets the counter only.
- The counter does not say which device is the copy, covers no token, and is not seen by stand-in.
- An expired purchase that is cleared late can take a virtual card above its limit.
- The pipeline never finds an account by a card number.

### 4.4 What the neighbours need

| Area | Needs |
|---|---|
| Stand-in | A late request over an entry limit is declined with code 7 and uses no stand-in limit. A version of stand-in that keeps more figures must leave AUTH `39` |
| Request limit | Its operator takes a second task. Its own six bytes and its rules stay |
| Reversals and parts | Positions follow `posted`, which a reversal never lowers |
| Interest | Nothing. It moves no position |
| Refunds | A refund slot keeps its merchant, from which the acquirer follows |
| Front of the path | The value covers the counter as well, in the second version only. Its byte on APPROVAL gives up the last bit |
| Tokens | The amount left becomes signed. The rule that it only falls gives way in the second version |
| Disputes, the issuer's side | Nothing. A credit by the issuer moves no position |
| Disputes, the network's side | Takes positions as they are and moves them back on a chargeback |

## 5. The Attack That Lands with It

| Edge | Cases |
|---|---|
| Acquirer | wrong on each kind of leg; 0 and `Q + 1`; `Q = 1`; wrong clearing before, after and between correct parts |
| Positions | a clearing without its `AUTH_RECORD`; a refund larger than its purchase; several days closed by one step; a repeated clearing |
| Ceiling | at the ceiling and one cent above, for each method; the same amounts proven |
| Count | the last allowed and the next; the last request before a cycle close and the first after it; descending numbers; requests declined for credit |
| Late issuer | over the ceiling and over the count, with stand-in's own limits untouched |
| Counter | the six cases of Choice D; a gap of four and of five; 4,095; a forged value with a high counter |
| Virtual card | the six cases of Choice F; below zero and back; a reversal after an expiry |
| Kill | between two postings of one day; with a count one below its limit; between a genuine chip request and its clone; between an approval and its reversal |

**How it could pass while the feature is wrong**

1. **The positions sum to zero and are all wrong.** Both sides are written together. *Prevention:* the invariants that add up the approvals of each bank, and `last_net`, which is not 0 at midnight.
2. **The acquirer is taken from the request.** In a well-formed stream it is the same as the clearing's. *Prevention:* streams with a lost `AUTH_RECORD`, with a floor on such postings.
3. **The refusal has another cause.** A typed request over its ceiling may also lack credit. *Prevention:* a floor on refusals by each limit that every other test would have let through.
4. **The clone is caught by the value.** If the generator gives clones wrong values, the counter is never tried. *Prevention:* clones make correct values, and a run with the counter off must approve them.

Planted defects to be caught: positions moved by the requested amount; a refund with the wrong sign; the count reset at midnight; the count raised by a repeated leg; the ceiling applied to proven requests; the counter advanced by a refused value; the amount left cut off at 0; the bit set from the `AUTH_DECIDE` leg.

## 6. What Only Julian Can Decide

For a reader who does not know the project: the card year is a simulation of US credit card accounts with invented data, banks and cards. Messages are handled as they come, and once an hour a *settlement step* posts purchases, credits payments, and at midnight closes days and cuts statements. Two independent programs compute the same year and are compared byte for byte while one of them is killed at random, so every case needs exactly one answer. Rules are added in numbered versions, and an old version never changes. "Reversing later" therefore always means a new version, and what is named below is its extra cost.

1. **Does every merchant belong to one bank of its own side, the acquirer, by a fixed formula, and is a request through any other declined as having no route?** Recommended: yes.
   *Rests on:* rule 1.2 for the acquirer's part. The formula and the decline are house rules. Real merchants change banks and use several. *Reversing later:* moderate. A free assignment also changes what a chip's proof has to cover.
2. **Does each bank get a running position, what it owes or is owed for posted purchases and refunds, without any money ever moving between banks?** Recommended: yes.
   *Rests on:* rule 2.18.1, which has a daily net figure for each customer. *Reversing later:* cheap in rules, but it changes the layout of the table, and the network's side of disputes builds on it.
3. **Is a charge or a refund sent by the wrong bank refused, so that the cardholder is not charged or credited until the right bank sends it?** Recommended: yes.
   *Rests on:* rule 2.18.1, by which rejected clearing is corrected and sent again. Nothing read covers this very case, and a refund that never comes again leaves the cardholder waiting. *Reversing later:* one check in the layout. In results it is costly: cardholders are charged who were not.
4. **Is there a ceiling on the amount of a single purchase when nothing proves the card, with a value for each of swiped, typed, on file and online?** Recommended: yes, at 500, 200, 1,000 and 500 dollars.
   *Rests on:* the option to decline that rule 2.2 leaves a US issuer for a fall from chip to stripe, and 12 CFR 1026.12(b) with its comment, by which the cardholder does not bear such a loss. **No source gives an issuer's figure; a specialist's would replace these.** *Reversing later:* cheap, they are settings.
5. **Is there also a limit on the number of such purchases for each statement cycle?** Recommended: yes, 40.
   *Rests on:* a house rule. Published stand-in limits count by day; a cycle was chosen because a daily count is empty whenever the simulation saves its state. *Reversing later:* the number is a setting; a period of another kind is cheap in layout.
6. **Does such a purchase count toward that limit even when it is then declined for lack of credit?** Recommended: yes.
   *Rests on:* the place of the test: the network counts and cannot see the issuer's decision. The request limit counts in the same way. *Reversing later:* expensive. The count would move to the issuer, which has no free byte.
7. **Is a counter in the chip checked, which detects a copied chip but cannot tell the copy from the original?** Recommended: yes, as the last part, and given up first when its two bytes are needed elsewhere.
   *Rests on:* general knowledge of chip cards; the specifications were not opened, and the network manual does not mention the counter. *Reversing later:* cheap to switch off. Adding it later is possible only while the two bytes stay free.
8. **Is it enough that the simulation checks a card number against the account named beside it, and never finds the account from the number?** Recommended: yes, said openly in every result.
   *Rests on:* the engine, which finds the record's place before any rule runs. The other answer is a change to the engine, not a rule. *Reversing later:* expensive at any time, and no more so later than now.
9. **Does a virtual card get its limit back when a purchase is reversed or charged for less than approved?** Recommended: yes.
   *Rests on:* a house rule, after the way the account's own credit comes back. No source on virtual cards was read for it. *Reversing later:* cheap in layout, one bit. It changes which later purchases are approved.
10. **Does it also get it back when a purchase was never charged and its approval has expired, although a charge that still comes can then take the card above its limit?** Recommended: yes.
    *Rests on:* the same. An issuer that sells the card as a hard limit would say no. *Reversing later:* cheap, one condition; the same effect on results.
11. **Do these come as two versions, the banks first and the controls on the card second?** Recommended: yes.
    *Rests on:* that they share nothing, and that the network's side of disputes needs the banks. *Reversing later:* cheap until the first lands.
