---
node: card-year
---

# Decision: Limits on Unproven Purchases, and Giving Back a Virtual Card's Limit

**Status: draft for decision. Nothing described here is built, and no option is chosen until Julian chooses it.**

## 1. Context

Two controls on a card's use are missing.

1. **Unproven purchases.** A request made by chip carries a value that only the card's key can make. A request that is swiped, typed, taken from a merchant's file, or made online without authentication carries nothing to check. It is approved on credit alone and marked "claimed" (`front-of-path.md`). Someone who holds a chip card's number can also say "swiped", leave the value out, and be believed.
2. **A virtual card's limit.** It falls at the approval and never comes back, also when the purchase is reversed, charged for less, or never charged (`tokens-and-virtual-cards.md`).

A third control, a counter kept by the chip, is left out (Choice E).

Words are used as the leaves define them: *leg*, *intake*, *window*, *settlement step*, *approval*, *hold* and *current cycle* in `../rules/rules-design.md` §1.1, *barrier* in its §7. These are used besides:

| Word | Meaning |
|---|---|
| Proven, claimed, refused | The outcome of checking a request's evidence: a correct value; nothing offered to check; something wrong offered |
| Entry method | Chip, contactless, swiped, typed, on file, online |
| Ceiling | The greatest amount of one claimed request |
| Points | A coarse measure of claimed use in a cycle: 1 for each request and 1 for each full 100 dollars in it |
| Amount left | What a virtual card may still approve |
| Use | Of an approval: its hold plus what is posted of it |

**What published text says**

| Source | State | What it settles |
|---|---|---|
| Transaction Processing Rules (Mastercard), edition of 9 June 2026: rules 2.2, 2.2.2, 2.8, 3.1.1, 7.6, Appendix D, and the regional additions to 2.2 and 2.2.2 | read in part, in their own text; the whole searched for "transaction counter", "ATC", "entry mode" and "DE 22" | Below |
| 12 CFR 1026.12(b); comments 12(b)(2)(iii)-1 to -3 | opened and read (eCFR, issue 2026-12-22) | A cardholder owes at most $50 for unauthorized use, and nothing when neither the card nor another sufficient identification was presented, as in a purchase by telephone or internet with the number alone |
| The network's form for stand-in limits (041f), its Chargeback Guide, EMV Books 1 to 4 | not opened | The network's default limits, who bears a loss by entry method, and how a chip counts are not taken from any text here |

- Typing in a number does not prove that the card was present in a dispute about fraud (3.1.1). A chip card at a chip terminal is read by its chip (7.6). For a fall from chip to stripe, issuers in several regions must decline; elsewhere they *may* (2.2 and its additions).
- **Stand-in limits for a US credit card must be at or above the network's defaults** (2.2.2 and its US addition). Only debit programs may go lower, among other things for card-not-present purchases.
- When the time in which an approval protects the merchant is over, 7 days for a final authorization and 30 for a preauthorization, the issuer must release the hold, and the approved amount is deemed to be zero (2.8).
- No rule read sets, forbids or measures an issuer's own limit by entry method for US credit cards. The nearest printed figures concern other things:

| Printed figure | What it limits |
|---|---|
| US debit in stand-in: at least 4 purchases on one day and 6 over four days; 6 and 24 recommended for standard cards | how far an issuer may lower the network's limits |
| US debit in stand-in: at least $50 on one day, $200 over four | the same |
| Unattended terminals without verification: mostly $40 (Appendix D) | what a terminal may accept |

**Every limit value below is a house rule.**

## 2. Criteria

In the project's order; the first two are gates.

- **G1, no change to the engine** (inherited, `intake-and-settlement.md`).
- **G2, earlier rules versions keep every byte.**
- **K1, every request has one answer, and every cent of a limit is accounted for.**
- **K2, an outcome can be checked from the table.**
- **K3, an attack that can fail lands with it.**
- **K4, the thinnest complete slice first.**
- **K5, true to published text,** as far as it was read.
- **K6, room.** AUTH `39`, in the zone of `card.network`; the last bit of APPROVAL byte `1`, which `card.issuer` writes; response code 11. The issuer's zone of AUTH has no free byte. Nothing else is asked for.

## 3. The Choices

### Choice A. Which limits on claimed requests?

Proven requests are not touched by any option.

**A1. None.** Credit, the request limit and stand-in's limits stay the only bounds.
**A2. A ceiling** for each of swiped, typed, on file, and online without proof. Four run parameters, no state.
**A3. A ceiling and a count** of claimed requests in the current cycle, 40 for example.
**A4. A ceiling and points.** A request of `x` cents costs `1 + x / 10,000` points, division truncating, and an account has 100 in a cycle. A request that does not fit is refused and costs nothing.

Amounts approved, with a typed ceiling of 20,000, an on-file ceiling of 100,000, and credit enough:

| Case | A1 | A2 | A3 | A4 |
|---|---|---|---|---|
| 1. Chip, 25,000 | 25,000 | 25,000 | 25,000 | 25,000 |
| 2. Typed, 25,000 | 25,000 | 0 | 0 | 0 |
| 3. 60 on file of 3,000 in a cycle, an active honest cardholder | 180,000 | 180,000 | 120,000 | 180,000 |
| 4. 60 on file of 100,000, a thief | 6,000,000 | 6,000,000 | **4,000,000** | **900,000** |
| 5. 40 typed of 1 cent, a thief, then an honest 3,000 on file | approved | approved | **refused until the cycle closes** | approved |
| 6. 100 typed of 1 cent, then the same | approved | approved | refused | refused until the cycle closes |

In case 4 each purchase costs 11 points, so 9 fit.

A count bounds little. At 40 purchases of up to 1,000 dollars it lets 40,000 dollars through, which is also the highest credit limit of the year's accounts, so credit binds first. Points bound the sum as well: every purchase is worth less than 10,000 cents for each point, so 100 points are always **less than 10,000 dollars a cycle**. One byte holds them.

**What no option removes: a lock-out.** Whoever has the bare number can use up the points with 100 requests of one cent. Every unproven purchase of the cardholder, subscriptions included, is then refused until the cycle closes. No money is lost, and chip purchases go on. A higher limit makes this harder and the bound weaker. The request limit has the same weakness.

**Recommended: A4,** with 100 points. Points are this house's invention; a real issuer would keep a sum.

The limits are also the answer to a chip card falsely called "swiped": it is still believed, but it meets the ceiling for swiped cards.

### Choice B. What counts?

The points are kept by `card.network`, because the issuer has no byte left for them. It decides before the issuer does.

**B1. Every claimed request that passes the limits,** whatever the issuer then answers.
**B2. Approved requests only.** The issuer would have to count.

| Case, 100 points | B1 | B2 |
|---|---|---|
| 1. Ten approved of 3,000 | 90 left | 90 left |
| 2. Ten declined for lack of credit | 90 left | 100 left |
| 3. One declined as over its ceiling | 100 left | 100 left |
| 4. 100 requests of one cent on an account without credit | lock-out | none |
| Bytes | AUTH `39` | one in the issuer's zone: **there is none** |

**Recommended: B1.** The request limit counts in the same way (`../rules/mid-year-rule-design.md` §5.4).

A repeated leg must not count twice. The network knows a repeat by `network_next` in its own bytes, read before the request raises it: a claimed request with a lower number is refused and costs nothing. This refuses a genuine request that was overtaken by a later one, as the request limit does. Without it, sending numbers in descending order would evade the points. The test is made only while points are limited; ceilings alone need no memory.

The points return to 0 at the close of the cycle. A daily measure would be 0 whenever a well-formed stream commits, since that is directly after midnight, and a restart that lost it would go unnoticed.

### Choice C. Do the limits bind the network when it answers for a late issuer?

**C1. No.** A late request is judged by stand-in's limits alone and costs no points.
**C2. Yes.** The network declines what the issuer would have refused.

With stand-in's defaults, 20,000 for one purchase, 50,000 and five purchases a day:

| Late request | C1 | C2 |
|---|---|---|
| 1. Typed, 25,000 | declined by stand-in's own limit | declined |
| 2. Typed, 15,000, points used up | approved | declined |
| 3. Swiped, 20,000 | approved | approved |
| 4. Five typed of 10,000 on one day, points used up | 50,000 approved | 0 |

**Recommended: C1.** C2 makes the network stricter than its own limits for the issuer's sake, and rule 2.2.2 does not let a US credit issuer go below the network's defaults. Whether C2 would break the rule depends on figures nobody here has read. The price is case 4: a thief who meets a silent issuer has stand-in's 50,000 a day beside the points.

### Choice D. Giving back what a virtual card had approved

**D1. Never.**
**D2. After a reversal, and after a charge below the approved amount.**
**D3. Also at the end of the hold.** The amount left then follows the approval's use in every way: it gives back when use falls and takes more when use rises.

A card with a limit of 10,000:

| Case | D1 | D2 | D3 |
|---|---|---|---|
| 1. 8,000 approved and reversed; then 5,000 | declined | approved | approved |
| 2. 8,000 approved, charged finally at 6,000; then 3,000 | declined | approved, 1,000 left | approved, 1,000 left |
| 3. 8,000 approved, never charged, hold ended; then 5,000 | declined | declined | approved, 5,000 left |
| 4. As case 3, then the 8,000 are charged after all | 8,000 charged | 8,000 charged | **13,000 charged**, −3,000 left |
| 5. 8,000 approved, charged at 9,500; then 1,000 | 10,500 charged | 10,500 charged | declined, 500 left |
| 6. 10,000 approved, hold ends, asked again; 52 times a year with a term of 7 days; then all are charged late | 10,000 charged | 10,000 charged | **up to 520,000 charged** |
| 7. A single-use card, approved and reversed | stays ended | stays ended | stays ended |

Case 6 is the price of D3. **A virtual card is sold as a cap on one merchant, and against a merchant who charges everything late it is none.** With terms of 30 days the figure is 120,000. The account's own credit still bounds each approval, and the same can be done to that credit today, so the issuer is exposed to nothing new. The cardholder carries it first. By rule 2.8 the approved amount is zero once the term is over, from which it seems to follow that such a charge can be taken back from the merchant; the guide that would say so was not read.

D2 keeps the cap and pays with case 3: an order that never ships uses the card up for good, and an account gets no second one in a run.

**Recommended: D3,** with this figure said wherever the limit is described. The issuer must release the hold at that point, and a card that stays blocked for a purchase deemed to be zero would contradict the account.

**How it is computed.** One bit on the approval, set from the number on the `AUTH_RECORD` leg, says that the virtual card was used. For such an approval:

1. *Confirming moves nothing.* The hold it creates is what the decision took.
2. *Every other change of use* moves the amount left by the opposite, also when it happens in the same step, and also for an approval that was never confirmed.
3. *An approved decision that meets an approval already ended gives back the approved amount.* No hold will form for it.
4. *The amount left is signed and stops at the lowest value of its 32 bits.* It never wraps.

| Case, limit 10,000 unless stated | Steps | Left |
|---|---|---|
| a. 8,000 approved and charged finally at 6,000 in one window | decision 2,000; confirming nothing; use goes from 8,000 to 6,000 | **4,000** |
| b. Limit 99,999,999, all approved; 23 parts of that size are charged | 99,999,999 − 2,299,999,977 = −2,199,999,978, below the lowest value | **−2,147,483,648**; wrapping would give +2,094,967,318 |
| c. Record leg and a charge of 4,000 in one window, the decision in the next | the charge takes 4,000, the decision 4,000, rule 3 gives 4,000 back | **6,000** |
| d. 8,000 ended, then 5,000 approved, the 8,000 charged late, the 5,000 reversed | 10,000; 5,000; −3,000; 2,000 | **2,000** |

In case b the amount left can never become positive again by what is given back. All open holds of the card were taken from an amount above 0, so together they are at most the limit of 99,999,999.

**Legs that contradict each other** still give wrong amounts. The decision reads one leg, the bit and the hold come from the other, and no record reaches both.

| Decision leg | Record leg | Then | Left on a card of 10,000 |
|---|---|---|---|
| the card's own number, 5,000 | the virtual number, 5,000 | reversed | 15,000 |
| virtual, 100 | virtual, 9,000 | the hold ends | 18,900 |

No free byte could hold what the decision took. These outcomes are defined, both programs must reach them, and the account's credit bounds every approval all the same. The exact sum is claimed for well-formed streams only. A record leg that never comes gives nothing back.

A refund gives nothing back: the purchase happened.

### Choice E. A counter in the chip

A real chip counts its uses. If the issuer remembered the highest count, a copied chip would be noticed when two devices used the same number.

**Recommended: leave it out.** The card year then says: *a copied chip that holds the card's key is not detected.* The reasons:

- **It catches nothing else.** A repeated request is known by its number. An old value under a new number, or moved to another amount, merchant or account, is wrong, because the value covers all of these. Only a holder of the key can make a request that a counter refuses and the value does not. In the card year the key is one printed constant, so a "copy" would be a label in the stream.
- **It harms the genuine card.** The counter shows that there are two devices, not which is the copy. One request by the copy with the highest count disables the genuine chip for the rest of the run, and a card cannot be replaced.

What it would add to the proof, a highest number lost at a restart, is attacked already in the request limit, in stand-in and in payments.

## 4. Recommended First Slice

One rules version, the next free number when it lands, made of A4, B1, C1 and D3.

**It needs** stand-in, reversals and parts, the front of the path, and tokens before it. It needs nothing from the acquirers (`acquirers.md`) and gives them nothing; the two can land in either order.

**Parameters**, all house rules. 0 means no limit, and nothing is recorded for a control that is off.

| Parameter | Proposed default |
|---|---|
| Ceiling, swiped | 50,000 cents |
| Ceiling, typed | 20,000 cents |
| Ceiling, on file | 100,000 cents |
| Ceiling, online without proof | 50,000 cents |
| Points per account and cycle | 100, at most 255 |
| Giving back | on |

The generator's amounts reach 150,000 cents, so each ceiling is met. The points are to be fitted to the shares of the entry methods, so that some active accounts reach them.

**Bytes.** AUTH `39`: points used in the current cycle, by `card.network`; settlement sets it to 0 when it closes the cycle. APPROVAL byte `1`, last bit: the virtual card was used, by `card.issuer`. The amount left on AUTH is read as signed. No slot kind, no payload field, no mask changes.

**The decision.** `card.network` reads the outcome of `card.edge` from the first scratch byte. For a request in time, with a route, a usable number and the outcome "claimed", it tests the ceiling, then the number, then the points, and passes the result in its own scratch byte. The issuer's tests run in the order route, credential, open account, presentation, request limit, **entry limit**, the virtual card's own controls, credit. A request that fails gets code 11, `DECLINED_ENTRY`.

The code has three causes. An amount above its ceiling can be read from the approval; an overtaken number and used-up points can be told apart only with the input.

**The statement** shows nothing new.

**Generator.** New draws under concern numbers of their own let some stolen numbers be used in runs of small amounts and in few large ones. Purchases of the cardholder do not move.

**Invariants**

- The points of an account are at most their limit, at every barrier of every stream.
- In a well-formed stream: the claimed requests approved by the issuer between two cycle closes cost no more points than the limit, and none is above its ceiling. Both are read from the approvals and not from AUTH.
- In a well-formed stream: code 11 stands only on approvals with the outcome "claimed".
- In a well-formed stream, at a clean barrier: a virtual card's issued limit less its amount left is the use of all approvals that carry the bit. The issued limit stands in the input.

**No change into this version during a run.** Points would start in the middle of a cycle, and earlier approvals would lack their bit.

**What the neighbours need**

| Area | Needs |
|---|---|
| Stand-in | A late request is outside these limits. AUTH `39` stays free of other uses |
| Front of the path | The last bit of its byte on APPROVAL |
| Tokens | The amount left becomes signed, and the rule that it only falls ends with this version |
| Kinds of authorization | A request that extends an approval is a decision of its own and has taken its amount. The hold it adds is a confirmation and moves nothing |
| Disputes and chargebacks | Nothing. An issuer's credit gives a virtual card nothing back |

**What is given up**

- The limits rest on what the terminal said, and a thief with the key is "proven".
- 100 requests of one cent lock out unproven purchases for a cycle.
- A virtual card is no cap against late charges.
- A copied chip is not detected.
- One code for three causes.

**What may be dropped with the least loss:** the points, then the ceilings, then the giving back, which is the only part with a failure that no earlier area has.

## 5. The Attack That Lands with It

| Edge | Cases |
|---|---|
| Ceiling | at it and one cent above, for each method; the same amounts proven |
| Points | amounts of 9,999, 10,000 and 19,999; a request that fits exactly and one that is a point too large, then a smaller one that fits; the last request before a cycle close and the first after it; descending numbers; a repeated leg; the hundred of one cent |
| Late issuer | over a ceiling and with points used up; points unchanged behind it |
| Amount left | the seven cases of Choice D and its four computed ones; the two of contradicting legs; three parts and a reversal in one step; a charge after the hold's end; below 0 and back |
| Kill | with points one below their limit; between an approval and its reversal; between the end of a hold and its late charge |

**How it could pass while the feature is wrong**

1. **The refusal has another cause.** *Prevention:* a floor on refusals by each limit that every other test would have let through.
2. **The amount left is right because use never changed twice.** *Prevention:* a floor on approvals with the bit that are cleared in parts, and on those that end in the step that confirms them.
3. **The points are never looked at after a restart.** *Prevention:* a kill in the middle of a cycle, with a request behind it that only the lost points refuse.

Planted defects to be caught: points reset at midnight; points taken by a refused request, by a repeat or by a proven one; the ceiling applied to a late request; confirming that takes the amount a second time; the amount left cut off at 0; the bit set from the `AUTH_DECIDE` leg; a wrap at the lowest value.

## 6. What Only Julian Can Decide

For a reader who does not know the project: the card year is a simulation of US credit card accounts with invented data, banks and cards. Messages are handled as they come, and once an hour a *settlement step* posts purchases, credits payments, and at midnight closes days and cuts statements. Two independent programs compute the same year and are compared byte for byte while one of them is killed at random, so every case needs exactly one answer. Rules are added in numbered versions, and an old version never changes. "Reversing later" therefore always means a new version, and what is named below is its extra cost.

1. **Is there a ceiling on a single purchase that nothing proves, with a value for each of swiped, typed, on file and online?** Recommended: yes, 500, 200, 1,000 and 500 dollars.
   *Rests on:* the option to decline that rule 2.2 leaves a US issuer for a fall from chip to stripe, and 12 CFR 1026.12(b), by which the cardholder does not bear such a loss. **No source gives an issuer's figure**, and real issuers weigh risk and not the amount alone. *Reversing later:* cheap, they are settings.
2. **Is there also a limit on such purchases together in a statement cycle, one point for each and one for each full 100 dollars, 100 points in all, although 100 requests of one cent by a stranger then block the cardholder's unproven purchases until the cycle closes?** Recommended: yes. It keeps a thief below 10,000 dollars a cycle.
   *Rests on:* a house rule. The nearest printed figures are for debit in stand-in: 24 purchases in four days. *Reversing later:* the number is a setting; another measure is cheap in layout.
3. **Does a purchase use up points even when it is then declined for lack of credit?** Recommended: yes.
   *Rests on:* room. The issuer, who knows the outcome, has no byte left. *Reversing later:* expensive for the same reason.
4. **Do these limits leave a purchase alone that the network answers because the issuer is late?** Recommended: yes, stand-in's own limits decide there.
   *Rests on:* rule 2.2.2 for US credit cards. A thief then has up to 500 dollars a day more while an issuer is silent. *Reversing later:* cheap.
5. **Does a virtual card get its limit back when a purchase is reversed or charged for less than approved?** Recommended: yes.
   *Rests on:* a house rule, after the way the account's own credit comes back. *Reversing later:* cheap in layout; it changes which later purchases are approved.
6. **Does it also get it back when the hold ends without a charge, although a merchant who then charges everything late can take up to 5,200 dollars in a year from a card limited to 100?** Recommended: yes.
   *Rests on:* rule 2.8, by which the approved amount is then zero. An issuer that sells the card as a hard cap would say no, and an order that never ships would then use the card up for good. *Reversing later:* cheap, one condition; the same effect on results.
7. **Is it enough to say that a copied chip which holds the card's key is not detected?** Recommended: yes.
   *Rests on:* the two reasons of Choice E. How a real chip counts is general knowledge here; its specifications were not opened. *Reversing later:* possible while AUTH `46..48` stays free.
