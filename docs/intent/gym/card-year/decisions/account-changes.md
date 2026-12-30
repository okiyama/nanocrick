---
node: card-year
---

# Decision: Changing the Limits of an Account

**Status: draft for decision. Nothing described here is built, and no option is chosen until Julian chooses it.**

## 1. Context

An account of the card year keeps its terms from its opening to the last day. No message raises or lowers a credit limit. A limit on the number of requests in a cycle is set once and never changed or removed (rules version 5). The day on which the statement closes does not move, a rate does not change, and a token or virtual card is issued and ended but never suspended.

This page asks which of these an issuer should be able to change during the run, and how. Its answer in short:

| Term | Finding |
|---|---|
| Credit limit, raised or lowered | **Worth a version.** No published rule needs it shown. It is the first message that replaces a value, so the first whose order decides about money |
| Request limit, raised, lowered or removed | **Worth adding to the same version, and not alone.** It closes a gap of version 5 at small cost |
| Cycle day | **A stated omission.** An account keeps its cycle day for the whole run. An issuer may move it (comment 7(b)(11)-7) and need not |
| Rate | **A stated omission.** An issuer may change a rate in some cases and never must |
| Token or virtual card, suspended and resumed | **A stated omission** |

If time is short, the whole version can be left out. No money is wrong without it.

Accounts that open during the year are a page of their own (`account-openings.md`), and neither page needs the other. Closing an account is outside the card year for good.

Words are used as the leaves define them: *leg*, *intake*, *window*, *settlement step*, *hold*, *current cycle* in `../rules/rules-design.md` §1.1, *barrier* and *clean barrier* in its §7. More are used here:

| Word | Meaning |
|---|---|
| Change | One message by which the issuer sets one term of one account to a new value |
| Kind | Which term a change sets: the credit limit or the request limit |
| Number | The place of a change among the changes of its account, given by the issuer in ascending order from 0 |
| Overtaken | Of a change: one of the same kind with a higher number is in force |
| Left | The open-to-buy: credit limit less balance less open holds |
| Cut | A change that lowers the credit limit |

**What published text says**

| Source | State | What it settles |
|---|---|---|
| 12 CFR 1026.9(c)(2)(vi); comment 9(c)(2)(v)-1.i | opened and read | A lower credit limit needs 45 days' notice only before an over-the-limit fee or a penalty rate is charged for exceeding it. This section asks for no other notice of a changed limit |
| 12 CFR 1026.56(b)(2); comments 56-1, 56(b)(2)-1 | the section read; the comments in part | An issuer may pay a transaction above the limit without the cardholder's consent if it charges no fee for it |
| 12 CFR 1026.51(a) | opened and read | Before it raises a limit an issuer considers the cardholder's ability to make the required payments |
| 12 CFR 1002.2(c)(1)(ii), (c)(2); 1002.9(a)(1)(iii), (a)(2) | opened and read | An unfavorable change in the terms of an account that does not affect all or substantially all accounts of a class is an adverse action, unless the cardholder agreed or it was taken because of delinquency or inactivity. The issuer notifies the cardholder within 30 days *after* it, with the reasons or the right to ask for them |
| 12 CFR 1026.11(a)(2) | opened and read | A credit balance is refunded within seven business days of a written request |
| 12 CFR 1026.55(b)(1) to (6), (c)(1); 1026.9(c)(2)(v)(C); comments 55(b)-1, 55(b)(2)-1, 55(b)(3)-6, 55(b)(4)-1, -3, 55(c)(1)-2 | opened and read | When a rate may rise (choice H) |
| 12 CFR 1026.2(a)(4), comment 2(a)(4)-3; comments 7(b)(11)-7, -8 | opened and read | An issuer may move the day of the month on which cycles end or payments are due (choice G, appendix) |
| Mastercard's Transaction Processing Rules (9 June 2026), Rules (1 December 2026), Switch Rules, and Security Rules (merchant edition) | searched for "credit limit", "credit line" and "billing cycle"; the first also for "suspend" | Nothing on how an issuer changes the terms of an account that is open |

The regulation's text is the eCFR issue of 2026-12-22. **No source was found for how often issuers change limits, how fast a change takes effect, or what an issuer does when its own messages arrive out of order.** Those rules are house rules here.

## 2. Criteria

In the project's order; the first two are gates.

- **G1, no change to the engine** (inherited, `intake-and-settlement.md`).
- **G2, earlier rules versions keep every byte.** What a new version claims is reserved, zero or rejected below it. The request limit of versions 5 and later stays as built below this version.
- **K1, no change vanishes without a trace,** and no approval loses its charge.
- **K2, one outcome.** The value that holds in the end follows from the changes received, as far as possible not from the order in which they came.
- **K3, an attack that can fail lands with it.** A part that brings none has to be needed by a published rule.
- **K4, an outcome can be checked from the table** at a barrier.
- **K5, state bounded by the run parameters.**
- **K6, room.** A record reaches one slot, and an operator writes only bytes it owns.

The terms have a place already: `AUTH.credit_limit` and `AUTH.request_limit`. What has none is the memory of which change was the last. AUTH is full but for two bytes. Record kind 21 and a slot kind are held for this area, and one more slot kind costs slots and no byte of an existing one.

## 3. The Choices

### Choice A. How is a change recorded?

**A1. The record writes the term at once.** It is addressed to the AUTH slot and replaces the value at intake.

**A2. A record kind for each term,** each with a number stored on AUTH.

**A3. One record kind, and `Q` numbered places for each account** in a slot kind of its own. Intake stores the change in its place. The next settlement step puts it into force.

| | A1 | A2 | A3 |
|---|---|---|---|
| Costs | a record kind | two record kinds, and bytes on AUTH that do not exist | a record kind, a slot kind, a parameter |
| The same change twice | sets the old value again, after a newer one | recognised | recognised by its place |
| A change for an account not open | lost: the opening overwrites it | the same | waits in its place |
| History, for a check from the table | none | none | each change with its day and the value it replaced |
| Takes effect | for the next request | for the next request | at the end of its window |

**Recommended: A3.** The place is the number. A number beyond the last place is a dead letter. With `Q = 8` an account has eight changes in a run and pays 512 bytes, under 1% of its slots in a year.

**What it gives up is speed.** Until the next settlement step, requests are decided under the old limit. That is up to an hour with the default period, and as long as it takes when TICKs are missing. What can still be lent in that time is what was left under the old limit, and no more.

**A number used twice.** The first record that arrives for a place holds, as for payments. A second one with the same kind and value is a repeat. One with another kind or value has no effect, and sets a mark in the place, so that the contradiction can be seen. Which of the two holds depends on their order; no rule can repair that, because nothing says which is right.

### Choice B. Which change wins?

**B1. The one that takes effect last.** Each settlement step applies what has arrived, in ascending number.

**B2. Strictly in turn.** A change waits until all lower numbers have arrived.

**B3. The highest number of its kind.** A change that arrives after a higher one of the same kind is marked as overtaken and has no effect.

An account has a limit of 100,000 and owes 60,000. The issuer sends change 0, a limit of 50,000, and then change 1, a limit of 90,000. Then a purchase of 20,000 is requested.

| Case | B1 | B2 | B3 |
|---|---|---|---|
| **N1** Both in order, in two windows | 90,000; approved | 90,000; approved | 90,000; approved |
| **N2** Reversed, in two windows | **50,000 for good; declined** | 90,000; approved | 90,000; approved |
| **N3** Reversed, in one window | 90,000; approved | 90,000; approved | 90,000; approved |
| **N4** Change 0 never arrives | 90,000; approved | **100,000 for good.** Approved, and so is a second one of 20,000, which 90,000 does not cover | 90,000; approved |
| **N5** In order, then change 0 again | 90,000; approved | 90,000; approved | 90,000; approved |
| **N6** Change 1, a kill and restart, then change 0 | 50,000; declined | 90,000; approved | 90,000; approved |

N2 and N3 differ under B1 only by a TICK between the two records.

**Recommended: B3.** The two kinds share one series of numbers and are otherwise independent: a late change of the credit limit is not overtaken by a change of the request limit. When a value began to hold still depends on the position of the record in the stream, as for every message.

A settlement step reads every change place of every account, as it reads every LEDGER slot. No list of waiting changes exists that a restart could lose.

### Choice C. What if a number is far too high?

Under B3 one wrong high number ends all changes of its kind for the year. Change 7 arrives after change 0; every later change, 1 to 6, is overtaken, and there is no place 8.

Intake cannot stop it. The record reaches its own place and no other, so nothing at intake knows the highest number so far, and a dead letter is not possible. Settlement sees all places.

**C1. No bound.**

**C2. Refused.** Settlement takes the new changes of an account in ascending order. One is marked as refused, for good, when more than 2 places between it and the highest number taken so far are empty; before the first change all places below it count. A place that holds a refused change is not empty.

**C3. It waits** until no more than 2 lower numbers are missing.

**C4. The places are reused.** The number stands in the record, and number `n` goes to place `n mod Q`, over an older one.

| Case | C1 | C2 | C3 | C4 |
|---|---|---|---|---|
| **J1** Change 0 (90,000), then by mistake 7 (a limit of 1), then 1 (80,000) | **a limit of 1 for the rest of the year** | 7 is refused; 80,000, and changes 2 to 6 go on | 7 waits; 80,000. **When change 4 has arrived, months later, 7 takes effect: a limit of 1** | as C1: 7 is the highest |
| **J2** Change 3 first, then 0, 1, 2, each in its own window | change 3 holds | **3 is refused; change 2 holds.** The issuer has to send its value again as change 4 | change 3 holds in the end | change 3 holds |
| **J3** 0 taken; 1, 2 and 3 are lost; then 4, 5 and 6 | 6 holds | **all refused.** The issuer repeats one of 1 to 3; then 7 is taken, with at most 2 places empty | 4 waits, 5 waits, 6 waits; 0 holds | 6 holds |
| **J4** A hostile stream: 2, 5, 7 | frozen by 7 alone | **frozen after three records** | 7 waits for ever unless others come | frozen by one record |
| **J5** All of 0 to 7 used, then a further change | dead letter | dead letter | dead letter | taken; the history of the first is gone |

**Recommended: C2.** A mistake in one record then costs one place, stands visibly in the table, and never acts later. Its price is J2 and J3: a change that arrives a window or more before three others is lost, and three losses in a row stop the account's changes until the issuer repeats one. The table shows both as refused changes, and the run's report counts them. C3 keeps the outcome independent of the order in every case, but a wrong change acts long after it was sent.

So K2 holds within a distance: the value in force is that of the highest number not refused, in whatever order the changes came.

**What a hostile stream can still do.** Whoever can send changes in the issuer's name can change limits; no numbering prevents that. Three records in ascending order use up the numbers. One record in the place of a change to come silences that change, and its mark is the only trace. All of it stays within one account.

### Choice D. What does a lower credit limit do to what is already there?

**D1. Nothing.** Approvals stand and are charged when they clear. The limit decides about new requests only. What is left may be negative.

**D2. It waits** until debt and holds together are no more than the new limit.

**D3. Approvals above the new limit are taken back.**

The limit is 100,000.

| Case | D1 | D2 | D3 |
|---|---|---|---|
| **L1** Owes 60,000; cut to 70,000 | left 10,000 | left 10,000 | left 10,000 |
| **L2** Owes 60,000; cut to 40,000; then pays 30,000 | left −20,000, then 10,000 | limit still 100,000, left 40,000. A purchase of 40,000 before the payment is approved, so the debt grows to 100,000 | as D1 |
| **L3** Owes 60,000, held 20,000; cut to 70,000; the purchase clears | left −10,000; after the clearing owes 80,000, left −10,000 | no effect while 80,000 are owed or held | the approval is taken back, left 10,000. A new 10,000 is approved. Both clear: **owes 90,000**, since a late clearing is posted in full |
| **L4** Owes 60,000; in one window a request for 30,000 and a cut to 70,000 | approved, left −20,000 | no effect | as L3 |
| **L5** 5,000 in credit; cut to 0 | left 5,000: the cardholder can spend the credit | the same | the same |
| **L6** Owes 60,000; raised to 150,000; a request for 50,000 in the same window | declined; left 90,000 from the next window | the same | the same |

D2 lets a cardholder avoid the lower limit by spending. D3 protects nobody: the merchant holds an approval, so the money is owed all the same, and L3 ends worse than under D1.

**Recommended: D1.** An account above its limit pays no fee for it, its minimum payment follows from the balance alone, and its statement does not change. A limit of 0 is allowed and stops all credit without closing the account.

What arrives later meets the new limit like this. In all four the limit was 100,000, 60,000 are owed and 20,000 are held.

| Case | Outcome under D1 |
|---|---|
| **L7** Late clearing. Cut to 70,000; the hold expires; a purchase of 10,000 is made; then the first purchase clears for 20,000 | left −10,000, then 10,000, then 0. The late clearing is posted in full and flagged, as today: owes 80,000, holds 10,000, left −20,000. No fee |
| **L8** Refund. Cut to 50,000; a refund of 30,000 | left −30,000, then 0. A request for 1 cent is declined. The refund lowers the debt before it frees anything |
| **L9** An extension that raises an approved estimate (`authorization-kinds.md`). Cut to 70,000; the hotel asks for 10,000 more on its 20,000 | it asks for new credit, so it is **declined**; the hold of 20,000 stays. If the hotel claims 30,000 all the same, 30,000 are posted: owes 90,000. Asked in the window of the cut, before the step, it is approved: holds 30,000, left −20,000 |
| **L10** An extension by 0, after a cut to 70,000 | approved, if that page's recommendation is taken: it asks for no new credit. The hold of 20,000 lasts longer, left stays −10,000 |

With no over-the-limit fee and no penalty rate, **nothing of 1026.9(c)(2)(vi) is left to show.** The notice that remains is that of Regulation B, 30 days after the action. The card year writes no letters, so it is a stated omission. So is the check of 1026.51(a) before a rise: the message is the issuer's decision, made outside the stream.

### Choice E. May a cut keep a cardholder from a credit balance?

The area of the credit balance pays out what the cardholder asks for as long as the open-to-buy stays at 0 or above (`credit-balance.md`, choice C, rule O3). Open holds are first set against the unused limit, and only what goes beyond it is kept back. Its reason is that a payout must never take an account over its limit. That was written for a limit that never changes. With a cut, the issuer's own act makes the payout smaller, and 1026.11(a)(2) lets nobody off for that.

**E1. The limit in force.** The rule as it stands.

**E2. The request waits** until the holds have ended.

**E3. Holds that were open at a cut are measured against the limit under which they were approved.** The payout is the lesser of the credit and *left plus an allowance*. The allowance is the least of three amounts: the open holds now, the open holds at the cut, and the amount by which the old limit exceeds the present one. With several cuts the largest allowance counts. A cut older than the longest life of a hold gives none.

**E4. Every cut is ignored for a payout.**

| Case | E1 | E2 | E3 | E4 |
|---|---|---|---|---|
| **Y1** Limit 100,000, credit 5,000, held 20,000. Cut to 10,000; the cardholder asks | left −5,000: **pays 0, and the request has ended** | 0 now. If the hold expires, 5,000 after days or weeks; if it clears, the credit is gone and nothing is paid | allowance 20,000: pays 5,000. The hold clears: owes 20,000, above the limit of 10,000, without a fee | pays 5,000 |
| **Y2** Limit 100,000, credit 5,000,000, held 5,000,000. Cut to 0; the cardholder asks | pays 0 | 0 until the holds clear, then nothing is left | allowance 100,000: pays 100,000 and later owes 100,000, **as if there had been no cut** | the same |
| **Y3** Cut to 10,000 first. Then credit 50,000 and new approvals of 60,000 | left 0: pays 0 | pays 0 | allowance 0: pays 0 | **pays 50,000 and owes 60,000 on a limit of 10,000** |
| **Y4** Y1, with the cut after the payout | pays 5,000 | the same | the same | the same |

Under E1 the issuer decides by a cut whether it pays, and Y1 and Y4 differ only by its choice of the day. Under E3 a payout leaves no more owed and held than the old limit allowed, and purchases approved after the cut are measured by the new one. Its cost is Y2: an issuer that cuts a limit because it fears a loss still pays out what the old limit covered.

The same allowance applies to a payout after six months, which is made in full or not at all.

**Recommended: E3.** It needs one amount in the change's place, the open holds at the cut. If E1 is taken instead, the rules have to say that a cut can end a request for the cardholder's own money unpaid.

One effect stays. That area refuses a merchant's correction of a mistaken refund when the account would end over its limit. After a cut this happens more often: the cardholder keeps the mistaken refund, and the merchant bears it.

### Choice F. How is a request limit changed, and what does "removed" mean?

`LIMIT_SET` writes a request limit only where there is none, so a repeated one is harmless. A change of this kind sets any value.

**F1. Removed means 0,** the value of an account that never had a limit.

**F2. Removed means 65,535, and the test treats it as an ordinary limit.** No account can use it up, because request numbers end at 65,534.

**F3. Removed means 65,535, and from this version on the test treats it as no limit:** within the limit, nothing written.

| Case | F1 | F2 | F3 |
|---|---|---|---|
| **Q1** Limit 10, 7 used; lowered to 5 | the eighth request is refused until the next close, then 5 are free | the same | the same |
| **Q2** Q1, then raised to 10 in the same cycle | 3 more | the same | the same |
| **Q3** Limit 3, removed; then the old `LIMIT_SET` of 3 is repeated | **the limit of 3 is back** | no limit | no limit |
| **Q4** No limit; a change sets 3 | counts from 0; 3 requests | the same | the same |
| **Q5** `LIMIT_SET` 3 arrives after a change to 8 | 8 | 8 | 8 |
| **Q6** Limit 10, removed. Then request 11 and after it request 10, each for 1,000 with 50,000 left | both approved | 11 approved, **10 refused with code 5, "over the limit"** | both approved |
| **Q7** Limit 10, 7 used, removed, 3 requests, then set to 9 in the same cycle | depends on what the removal cleared | the 3 were counted: none left, 10 of 9 used | the 3 were not counted: 2 more |

Q6 is why F2 is wrong. An account that never had a limit decides an overtaken request on its amount. An account with a limit refuses it, so that reordering cannot evade the limit. A cardholder whose limit was removed must be in the first case.

**What stays as built.** From version 5 up to the version before this one, a `LIMIT_SET` of 65,535 is an ordinary limit, and an overtaken request on such an account gets code 5. That does not move. From this version on the first row of the limit test reads: "`request_limit` is 0 or 65,535: nothing written, within the limit". It holds for a 65,535 set by `LIMIT_SET` too. The other rows stay.

After a removal the count and the highest tested number stand still. When a limit is set again, requests decided in between count if their legs are repeated, as they do today when a first limit is set.

**Recommended: F3.** A lowered limit leaves the count alone, so it can stand above the limit until the next close.

### Choice G. Does the cycle day move?

**G1. Yes, with a bridge** from the old day to the new one. The appendix has a worked rule.

**G2. No, a stated omission.**

It would bring one new failure, a decision about a day that moves all later deadlines of an account. No published rule asks for it: a change of cycles is something the comments permit. Against that:

- **It reopens what other areas have settled,** because all of them count on cycles that run from one day of the month to the same day:

| Area | What would change |
|---|---|
| Base rules | the due day of the month as a function of the cycle day (V6); the five days between a due day and the next close |
| Interest | the proof that a sum fits its field, for cycles of up to 87 days instead of 31; interest charged for longer |
| Credit balance | "six statements in credit" can last longer than the six months of 1026.11(a)(3) |
| Second rate | an offer of six cycles can be shorter than the six months of 1026.55(b)(1) |
| Disputes | the stored last day of two complete cycles |
| Limits for a cycle | a used-up request limit locks an account for up to 61 days instead of 31 |
| Statement completeness | the period, the totals of a year with fewer statements, repayment estimates that assume a month |

- **It costs some cardholders money.** One who has lost the grace period pays interest until that cycle closes. In the case of the appendix a move adds 1,052 cents.
- **It rests on two house rules for which no source was found:** how the gap is bridged, and how often a day may move.

**Recommended: G2.**

### Choice H. Does a rate change?

1026.55(a) forbids a rise except as 1026.55(b) allows. Each exception stands alone, "even if that increase would not be permitted under a different exception". Several are open in an account's first year:

| Rise | Paragraph | In the first year | Shown in the card year? |
|---|---|---|---|
| A temporary rate of six months or more ends, as disclosed before | (b)(1) | yes | by the second rate, for a promotional rate and deferred interest |
| A variable rate follows a public index that the issuer does not control | (b)(2) | yes, for old balances too, and without a notice (1026.9(c)(2)(v)(C)) | **no** |
| By 45 days' notice, for purchases made more than 14 days after it; older balances are protected | (b)(3) | no | **no**, and so no protected balance |
| The minimum payment is more than 60 days late | (b)(4) | yes, after a 45-day notice, for old balances too. Six payments on time in a row undo it for the older ones | **no** |
| A hardship arrangement ends, or the relief for service members | (b)(5), (6) | yes, within the old rate for old balances | **no** |

**H1. A variable rate:** a public index as a message, and accounts whose rate follows it.

**H2. A rise for a payment more than 60 days late.**

**H3. A rise by notice, with a protected balance.**

**H4. Lowering a rate,** which is always lawful.

**H5. None of these.**

| Case | Outcome |
|---|---|
| **R1** H1: the index rises in March | every account's rate rises, without a notice. Many cards work so. Interest stores one sum of a cycle and one rate, so a change within a cycle needs a sum for each rate |
| **R2** H2: a minimum due 24 January 2028 is not paid by 24 March; notice on 25 March | the higher rate from 9 May. Six payments on time end it for the older balances. All of it fits into the named year |
| **R3** H3: an account opened on 31 December 2027 | no rise before 31 December 2028, and the last close is on 28 December: no statement of the year can show it. A protected balance does not exist in the first year (comment 55(c)(1)-2) |
| **R4** H4: 24% is lowered to 12% | the interest of a statement is not stored; it is worked out from its sum and `AUTH.rate`. A statement with 2,193,872 cent-days was cut with 1,442 cents and would now give 721, so every statement cut before would be wrong. Each statement would need its own rate |

**The reason to leave them out is not that they are unlawful.** H1 and H2 are lawful from the first month on. It is that each is something an issuer may do and never must. An issuer with one fixed rate for each account, which never raises it, keeps 1026.55 completely. The second rate already shows a rate that ends and two balances with two rates. H1 to H4 need a rate stored for each statement, which has no room.

**Recommended: H5.** The rules should name what is not shown: variable rates, a penalty rate with its cure, a rise by notice, and protected balances. "The card year's issuer uses fixed rates and never changes one" is the sentence.

### Choice I. Is a token or virtual card suspended and resumed?

**Recommended: no, a stated omission.** The two messages in the wrong order are case N2 again, a lost card is ended at once by the message that exists, and a suspension that begins only with the next settlement step is of little use to someone who has mislaid a card. Issuers do let cardholders lock and unlock a card, so the omission has to be stated.

## 4. Recommended First Slice

One rules version, the next free one when it lands, made of A3, B3, C2, D1, E3, F3, G2, H5.

**It claims** record kind 21; a slot kind; one run parameter. It claims no response code, no approval state, no bit of an existing `legs` or `flags`, and no byte of WORLD, AUTH, LEDGER, STATEMENT or APPROVAL. **It needs no change to the engine and no new operator.** The issuer's operator writes the first half of the new slots, which it owns on every slot kind. Settlement, which no mask binds, writes the rest and the two terms on AUTH. Only intake writes `credit_limit` and `request_limit` today, so the lines that say settlement leaves or ignores them are restated (`NC-GYM-CARD-RULES-SETTLE-022`, `NC-GYM-CARD-ENGINE-TICK-037`, the table of `../engine/engine-design.md` §4.3).

**No change into it during a run.** The new slots change `slot_count`.

**Parameter.** `Q`, changes per account in the run: `0 ..= 255`, 8 by default. With `Q = 0` there are no slots, and every change is a dead letter. The 2 empty places of choice C are fixed by the version.

**Record.** `ACCOUNT_CHANGE`, from the issuer, addressed to place `j` of the account. The amount is the new value. The payload has the `account_slot` and the kind; everything else is zero. A dead letter is: an unknown kind; an `account_slot` that does not match the place; a credit limit outside `0 ..= MAX_AMOUNT`, so also a negative one; a request limit outside `1 ..= 65,535`, where 65,535 removes it. The check of today that an amount is above 0 does not hold for this kind.

**Slot.** The offsets are a proposal for the design text.

| Off | Field | Written |
|---|---|---|
| 0 | `legs`: bit 0, received; bit 1, a later record for this place had another kind or value | at intake |
| 1 | `kind`: 1 credit limit, 2 request limit | at intake |
| 4 | `value` | at intake |
| 12 | `change_s`, the second of the record | at intake; decides nothing |
| 40 | `held_before`, eight bytes: the open holds of the account when a change of the credit limit was applied | at settlement |
| 48 | `state`: 0 waiting, 1 applied, 2 overtaken, 3 refused | at settlement, once |
| 52 | `day`: the day in which its window ends | at settlement |
| 56 | `old_value`: what it replaced | at settlement |

**Settlement.** The changes come after everything the step does for its closed days, payouts included, and before open-to-buy is written. So a change never touches a day that is over, and a new limit is in the open-to-buy of the same step. For each account that is open:

1. The received changes that are still waiting are taken in ascending number. One with more than 2 empty places between it and the highest number taken is refused. *Taken* are the changes that are applied or overtaken, and those that this step has let pass.
2. For each kind, the highest of the others is applied when it is above every applied one of its kind. The rest is overtaken.

Applying a change that sets the value already in force is no special case: it is applied and uses its place.

For an account that is not open everything waits. A change that came before the opening is applied by the first step that finds the account open, and replaces the limit of the opening.

**The payout** of a credit balance uses the allowance of choice E from this version on. It reads the applied cuts whose `day` is no longer ago than the longest life of a hold, the greater of the two settings that earlier versions have for it.

**What a statement shows.** Nothing new. Nothing in 1026.7(b), which was searched for this page and not read whole, asks for a line about a limit. A text form can list the applied changes by their day.

**Generator.** Draws under concern numbers of their own. Of 1,000 accounts and year: 80 rises and 40 cuts of the credit limit, a third of the cuts to below the balance, some while the account is in credit and has open holds; 40 changes of a request limit, a quarter of them removals. Of 1,000 changes 5 are repeated and 10 arrive behind their successor. All are the card year's own numbers. The generator refuses a `Q` below the largest count.

**Invariants that change or are added**

- At a clean barrier, no received change of an open account is waiting. No overtaken change has a higher number than the highest applied one of its kind.
- The term on AUTH is the `value` of the highest applied change of its kind; without one, that of the opening or of `LIMIT_SET`. The `old_value` of each applied change is the `value` of the applied one of its kind before it.
- A `state` above 0 never changes, nor do the fields written with it.
- V14 stays, and judges the limit in force.
- VL1 and VL3 stay. VL2: the count is at most the greatest of the present request limit and the `old_value` of the applied changes of it. VL4: a request limit that is not 0 changes only by an applied change, and is never 0 again. VL5: the count is replayed with the changes at the steps that applied them, and requests under a limit of 65,535 are left out.
- At the barrier behind a step that made a payout, what the account owes and has on hold is at most the greatest credit limit in force within the longest life of a hold, plus what that step charged after the payout.
- With the ingress: for each account and kind, the changes and their states are those of a replay.

**What is given up**

- A change beyond the last place has no effect. It stands in the dead letters.
- A refused change uses its place, and three lost ones in a row stop an account's changes until one is repeated (J3).
- Of two records with one number and different values, the first holds.
- A lower limit takes effect up to one window late, and later when TICKs are missing.
- No notice under Regulation B, no check of the ability to pay, no reason for a change.
- No temporary limit that ends by itself. It is two changes.
- After a cut, more mistaken refunds stay with the cardholder.
- No moved cycle day, no changed rate, no suspended token or card.

**What the neighbours need**

- *Credit balance.* Its rule O3 and its invariant on the open-to-buy after a payout are restated by this version as above. Its own version needs nothing, because no limit changes in it.
- *Kinds of authorization.* Nothing. An extension is decided on the open-to-buy like any request (L9, L10).
- *Reversal and parts, refunds, stand-in.* Nothing. Stand-in's own limits do not read the credit limit, and its holds may exceed it already.
- *Interest, second rate, disputes, statements.* Nothing. None of them reads a limit.
- *Tokens.* Nothing. If this version is not built, the reason there for leaving suspension out stands by itself.

## 5. The Attack That Lands with It

| Edge | Cases |
|---|---|
| Restart | killed with a change received and not applied; after the step that applies it; the same record again afterwards; between change 1 and the late change 0; with a cut applied and a payout still to come |
| Repeat and order | the same place with the same value and with another; reversed in one window, in two, across a close; a lower number after two higher ones; the two kinds interleaved; a number never sent |
| Distance | 2 empty places before a change and 3; the first number 2 and 3; the gap filled in the same window and in the next; a refused change inside the gap |
| Place | the last place and the one behind it, for the last account of the table too; another account's place |
| Opening | a change before it; a repeated opening after a change, which must not bring the old limit back |
| Credit limit | to debt and holds exactly, one cent below; to 0 and below 0; raised in the window of a request that needs it; a request for exactly what is left; L7 to L10 |
| Payout | Y1 to Y4; two cuts; a cut on the pay day; a cut as old as the longest hold and a day older |
| Request limit | lowered below the count, to it, above it; removed and `LIMIT_SET` repeated; removed and requests overtaken; changed in the step of a close; 65,535 set by `LIMIT_SET`, in this version and in the one before |

Every message before these is added to a sum, where order does not matter, or moves something forward once. **A change is the first that replaces a value.** Two changes in the wrong order leave the wrong value for good, and every later approval depends on it.

**How it could pass while the feature is wrong**

1. **Order never matters.** If changes arrive in order, B1, B2 and B3 give one result. *Prevention:* floors that require, for B3 against each of the others, a request that they decide differently.
2. **The limit never binds.** Most accounts are far from their limit. *Prevention:* floors for requests that are declined under the new limit and approved under the old one, and the reverse.
3. **No cut meets a payout.** *Prevention:* a floor that requires a payout with an allowance above 0 that decides the amount.
4. **Nobody asks after a removal.** *Prevention:* a floor that requires an overtaken request on an account whose limit was removed.

Planted defects to be caught: open-to-buy computed before the limit is changed; an overtaken change applied after a restart; a repeated record that replaces the stored value; a refused change that counts as the highest number; a refused change whose place counts as empty; "overtaken" judged across kinds; approvals taken back at a cut; a count cleared when the limit changes; a removal that writes 0; an allowance that also covers later approvals; a change applied to an account that is not open and lost at its opening.

## 6. What Only Julian Can Decide

For a reader who does not know the project: the card year is a simulation of US credit card accounts with invented data and one set of rules. Messages are handled as they come, and once an hour a *settlement step* posts purchases, credits payments and, here, puts changed limits into force. An account has a credit limit, and it can have a limit on the number of purchases in a month. Results are compared byte for byte between two independent programs while one of them is killed at random, so every case needs exactly one answer. Rules are added in numbered versions and an old version never changes. "Reversing later" therefore always means a new version, and what is named below is its extra cost.

1. **Is a changed credit limit worth a version, although no published rule needs it shown?** Recommended: yes, unless time is short.
   *Rests on:* it is the first message that replaces a value instead of adding to one, so a late message can undo a newer one. *Reversing later:* moderate. A record kind and a slot kind fall out of use.
2. **Does each change get a numbered place, with a fixed number of places for an account in a run?** Recommended: yes, eight.
   *Rests on:* a repeated message has to be recognised. The eight is a guess and a setting; a ninth change is rejected. *Reversing later:* the number is cheap to change, the numbering expensive.
3. **When two changes of the same limit arrive in the wrong order, does the higher number win and the late one have no effect?** Recommended: yes.
   *Rests on:* a house rule, and cases N2 and N4. No source was found. *Reversing later:* cheap in the layout, costly in results.
4. **Is a change refused for good when three or more numbers before it are missing?** Recommended: yes.
   *Rests on:* case J1: without a bound one wrong number freezes a limit for the year. The price is that a change far ahead of its predecessors, or after three lost ones, is refused although it was meant. The number three is a guess. *Reversing later:* cheap in the layout.
5. **When one number is used twice with different values, does the first hold, with a visible mark?** Recommended: yes.
   *Rests on:* a house rule, the one that payments follow, with the mark added. *Reversing later:* cheap.
6. **Does a changed limit hold only from the next settlement step on, so that a purchase shortly after a cut is still approved under the old limit?** Recommended: yes.
   *Rests on:* the layout. A message reaches one place, and the balance is known only at settlement. An issuer would act at once. *Reversing later:* expensive.
7. **Does a limit lowered below what is owed or approved leave every approval in place, with no fee and only new purchases declined?** Recommended: yes.
   *Rests on:* 12 CFR 1026.56(b)(2) for the charge without a fee; 1026.9(c)(2)(vi), which then asks for no notice; case L3 against taking approvals back. *Reversing later:* cheap in the layout, costly in results.
8. **Can a credit limit be set to 0?** Recommended: yes.
   *Rests on:* a house rule. It stops all new credit without closing the account, and the cardholder can still spend a credit balance. *Reversing later:* cheap.
9. **When a cardholder asks for a credit balance after a cut, are purchases approved before the cut measured against the old limit, so that the cut does not stop the payout?** Recommended: yes.
   *Rests on:* 12 CFR 1026.11(a)(2), which asks for the refund within seven business days, and case Y1, in which the issuer would otherwise keep 5,000 cents by its own act. The price is case Y2: an issuer that cuts a limit for fear of a loss still pays out what the old limit covered. *Reversing later:* cheap in the layout, costly in results.
10. **Is the notice to the cardholder after a cut left out (Regulation B, within 30 days)?** Recommended: yes, stated as an omission.
    *Rests on:* 12 CFR 1002.9(a). It moves no money. *Reversing later:* cheap.
11. **Is the check of the cardholder's ability to pay before a rise left out?** Recommended: yes, stated as an omission.
    *Rests on:* 12 CFR 1026.51(a). The message is the issuer's decision, made before it is sent. *Reversing later:* cheap.
12. **Can a limit on the number of requests be changed by the same message?** Recommended: yes, if question 1 is answered with yes; not on its own.
    *Rests on:* no source; it closes a gap of version 5 at small cost. *Reversing later:* cheap.
13. **Is an account whose request limit was removed treated exactly like one that never had a limit, also for a request that arrives out of order?** Recommended: yes, from this version on.
    *Rests on:* case Q6. Under the test as built, such a request would be declined as "over the limit" on an account without one. Versions 5 and later stay as they are. *Reversing later:* cheap.
14. **When a request limit is lowered below the number already used, are further requests refused until the next statement?** Recommended: yes.
    *Rests on:* a house rule, case Q1. Clearing the count would give the cardholder more. *Reversing later:* cheap.
15. **Does every account keep the day on which its statement closes for the whole run?** Recommended: yes, stated as an omission.
    *Rests on:* comment 7(b)(11)-7 permits a move and does not require one. A move would reopen seven areas for one new failure, and could cost a cardholder interest. *Reversing later:* expensive, for the same reason; the appendix has the start of a rule.
16. **Are changes of a rate left out: variable rates, a higher rate after a payment more than 60 days late, a rise by notice, and a lower rate?** Recommended: yes, stated as an omission.
    *Rests on:* 12 CFR 1026.55(b), which allows such rises and requires none. A specialist will say that many cards have variable rates; that is so, and the card year does not show them. *Reversing later:* expensive: a rate for each statement, and for some of them a notice and a protected balance.
17. **Is suspending and resuming a token or virtual card left out?** Recommended: yes, stated as an omission.
    *Rests on:* no rule read asks for it, and a lost card can be ended at once. *Reversing later:* cheap, as one more kind of change.

## Appendix. A Moved Cycle Day, If It Were Ever Added

Not recommended (choice G). This is where a design would start.

**The bridge.** A statement's due day lies 23 to 26 days after its closing day, on a day of the month that follows from the cycle day. Only the last statement of an account has a due test, so a close before the due day takes the test away. After a move, the cycle therefore closes *on the first new cycle day that comes after the last statement's due day and lies in a later calendar month than its closing day*. Before the first statement it closes on the next new cycle day.

| Case, 2028; the minimum of 2,500 is not paid | On the next new day | By the bridge |
|---|---|---|
| Closed 20 Jan, due 15 Feb; moved on 25 Jan from day 20 to 5 | 5 Feb, 16 days: **no test, no late fee** | 5 Mar, 45 days, with the fee |
| The same, moved on 22 Jan to day 25 | 25 Jan: two statements in January, no fee | 25 Feb, 36 days, with the fee |
| Closed 1 Jan, due 24 Jan; moved on 5 Jan to day 28 | 28 Jan: 13 closes in a year with room for 12 | 28 Feb, 58 days, 12 closes |
| Closed 6 Jan, due 1 Feb; moved on 9 Jan to day 1 | 1 Feb, 26 days, on the due day | 1 Mar, 55 days |
| Closed 20 Jan; moved after every close to 10, 1, 20, 10, … | every close comes before the due day of the one before: **never a late fee** | every due day is tested |

**Its figures.** Over every closing day of 2027 to 2029, every new day and every day on which the move can take effect, 828,576 cases:

- the moved cycle has 24 to 61 days, and more than 45 in 38% of the cases. Closed 20 July 2028 and moved to day 19 on 20 August: 19 September, 61 days;
- a month has no statement in 38% of the cases, never two running, and no month has two. Comment 7(b)(11)-8 allows regular cycles of two or three months, so a month without a due date is not forbidden as such;
- the due day is again 23 to 26 days after the close;
- behind a late cut the cycle can be longer: closed 6 March 2027, cut 12 March, due 1 May, moved to day 1: 1 June, 87 days. That is below a quarter of a year (1026.2(a)(4)).

**What it costs a cardholder.** At 24% and cycle day 20: 50,000 are bought on 5 January and only 2,500 are paid by the due day, 15 February, so grace is lost. The February statement of 48,468 is paid in full on 25 February. On 1 March 100,000 are bought. Without a move the cycle closes on 20 March with 1,442 cents of interest. Moved to day 5 on 25 February, it closes on 5 April with 2,494 cents. The move costs 1,052 cents, although the cardholder owed nothing when it was made.

**What such a design still has to settle**

- *Which day closes the cycle must follow from the table.* A change applied by the step at midnight takes effect after that day's close. So the place has to store the first day not yet closed, `S / DAY_NS`, and not the day in which its window ends. The invariant is then: the closing day is the first day from there on that meets the bridge.
- *The due day itself could be allowed.* A day's due test comes before its close, so the fourth case could close on 1 February. The invariant on the past-due mark (V20) would have to say "on or before".
- *A second move in one cycle* has to wait for the next close, or a series of moves postpones the statement for ever. Then an undone mistake costs a second odd cycle: moved from 20 to 5 and back a day later, the account closes on 5 March and 20 April.
- *How often.* Comment 2(a)(4)-3 excuses the unequal cycle of a creditor that "occasionally" changes its cycles, and comment 7(b)(11)-7 wants the new day to stay the same. A move in every cycle is outside both.
- *Everything in the table of choice G.* The interest proof has to hold for 87 days.
