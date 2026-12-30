---
node: card-year
---

# Decision: An Account That Changes During the Year

**Status: draft for decision. Nothing described here is built, and no option is chosen until Julian chooses it.**

## 1. Context

An account of the card year is opened before the first day and keeps its terms to the last. No message raises or lowers a credit limit, moves the day on which the statement closes, or changes a rate. A limit on the number of requests is set once and never changed or removed. A token or virtual card is issued and ended, never suspended. No account opens during the year, although the rules allow it, and the day of an opening is stored nowhere.

This page asks which of these is worth building, and how. Its answer in short:

| Order of worth | Part | Finding |
|---|---|---|
| 1 | Accounts that open during the year, and their opening day | **Worth a version.** Small. It repairs a statement that covers days before the account existed |
| 2 | Credit limit raised and lowered | **Worth a version.** No published rule needs it shown. It is the first message whose order decides about money |
| 3 | Cycle day moved | **Worth it, in the same version as 2.** The one change that a published rule can be broken by: a careless rule loses due days and late fees |
| 4 | Request limit raised, lowered, removed | **Worth adding while 2 is built, and not otherwise.** It brings the proof little of its own |
| 5 | Token or virtual card suspended and resumed | **Not worth it.** A stated omission: no rule asks for it, and it repeats what 2 shows |
| 6 | Rate changed | **Not worth it.** A stated omission: a rise is unlawful on nearly every day of the year the card year shows, and two rates on one account are what the area of the second rate is about |

If time is short, parts 2 to 4 can be left out as a whole. No money is wrong without them. Part 1 should stay.

Closing an account is outside the card year for good and is not discussed.

Words are used as the leaves define them: *leg*, *intake*, *window*, *settlement step*, *due test* and *current cycle* in `../rules/rules-design.md` §1.1, *barrier* and *clean barrier* in its §7. More are used here:

| Word | Meaning |
|---|---|
| Change | One message by which the issuer sets one term of one account to a new value |
| Kind | Which term a change sets: credit limit, cycle day or request limit |
| Number | The place of a change among the changes of its account, given by the issuer in ascending order |
| Overtaken | Of a change: a change of the same kind with a higher number has arrived |
| Moved cycle | A billing cycle in which a change of the cycle day took effect |
| Opening day | The day from which an account counts as open |

**What published text says**

| Source | State | What it settles |
|---|---|---|
| 12 CFR 1026.9(c)(2)(vi); comment 9(c)(2)(v)-1.i | opened and read | A lower credit limit needs 45 days' notice only before an over-the-limit fee or a penalty rate is charged for exceeding it. No other notice of a changed limit is asked for by this section |
| 12 CFR 1026.9(c)(2)(i), (ii), (v)(A); comments 9(c)(2)-1 to -4, 9(c)(2)(v)-1.iv | opened and read | 45 days' written notice before a "significant change in account terms". Lowering a charge and suspending credit privileges need none. A change of the day on which cycles end needs one only if it affects a disclosed term, such as the length of the grace period |
| 12 CFR 1026.56(b); comments 56-1, 56(b)(2)-1 | opened; the comments in part | An issuer may pay a transaction above the limit without the cardholder's consent if it charges no fee for it |
| 12 CFR 1026.51(a) | opened and read | Before it raises a limit an issuer considers the cardholder's ability to make the required payments |
| 12 CFR 1002.2(c)(1)(ii), (c)(2); 1002.9(a)(1)(iii), (a)(2) | opened and read | An unfavorable change in the terms of one account, unless agreed or taken because of delinquency or inactivity, is an adverse action. The issuer notifies the cardholder within 30 days *after* it, with the reasons or the right to ask for them |
| 12 CFR 1026.2(a)(4); comments 2(a)(4)-1 to -4 | opened and read | Billing cycles are equal and no longer than a quarter of a year. Equality is not asked of the first cycle, nor of the "transitional billing cycle" when an issuer occasionally changes its cycles |
| 12 CFR 1026.7(b)(11)(i)(A); comments 7(b)(11)-1 to -9 | opened and read | The due date is the same day of each month. An issuer may change it "from time to time", for instance at the cardholder's wish, if the new day then stays the same |
| 12 CFR 1026.5(b)(2)(ii)(A) | opened and read | A payment received within 21 days of the statement is not late |
| 12 CFR 1026.55(a), (b), (c); comments 55(b)-1 to -5, 55(b)(3)-1 to -7, 55(c)(1)-1 to -3 | opened and read | No rate is raised in an account's first year, except in listed cases. After it, a rise needs the notice of 1026.9 and applies only to transactions more than 14 days after that notice; older balances keep their rate. Lowering a rate is always allowed |
| 12 CFR 1026.12(b)(1)(ii), (3) | opened and read | A cardholder's liability for unauthorized use ends when the issuer is told of the loss. That asks for an end of the card, not for a suspension |
| Transaction Processing Rules (Mastercard), edition of 9 June 2026 | searched for "credit limit", "credit line" and "suspend" | The credit limit appears only in the wording of a decline. Nothing was found on how or when an issuer changes an account. The rest was not read for this page |

The regulation's text is the eCFR issue of 2026-12-22. **No source was found for how often issuers change limits or cycle days, how fast a change takes effect, or what an issuer does when its own messages arrive out of order.** Those rules are house rules here.

So the published rules ask the card year to show little:

- **Lowered limit:** nothing. The card year has no over-the-limit fee and no penalty rate.
- **Moved cycle day:** at least 21 days for every statement, one due day a month, and no cycle longer than a quarter.
- **Changed rate:** nothing, as long as no rate rises.

## 2. Criteria

In the project's order; the first two are gates.

- **G1, no change to the engine** (inherited, `intake-and-settlement.md`).
- **G2, earlier rules versions keep every byte.** What a new version claims is reserved, zero or rejected below it.
- **K1, a changed term never lets an obligation disappear.** No statement loses its due test, no approval its charge, and no change vanishes without a trace.
- **K2, one outcome.** The value that holds in the end follows from the changes received, not from the order in which they came.
- **K3, an attack that can fail lands with it.** A part that brings none has to be needed by a published rule.
- **K4, an outcome can be checked from the table** at a barrier.
- **K5, state bounded by the run parameters.**
- **K6, room.** A record reaches one slot, and an operator writes only bytes it owns.

| | Free on the tree at rules version 5 | Free when the areas planned before this one have landed |
|---|---|---|
| Record kinds | 7 and up | 21 is held for this area |
| Response codes | 6 to 14 | one, held |
| AUTH bytes | `6..8`, `32..40`, `46..64` | `46..48`, held |
| LEDGER bytes | `28..32`, `40..48`, `57`, `60..64` | `28..32` and `60..64`, held |
| STATEMENT bytes | `56..64` | none |
| APPROVAL `legs` | bits 2 to 7 | none or two |
| Slot kinds | — | one more costs slots, and no byte of an existing one |

The terms themselves have a place already: `AUTH.credit_limit`, `AUTH.cycle_day` and `AUTH.request_limit`. What has none is the memory of which change was the last, and the opening day.

## 3. The Choices

### Choice A. Which parts, and in how many versions?

What each part adds to the proof decides this, since the published rules ask for little.

Every message of the card year so far is one of two sorts. Either it is added to a sum, where order does not matter, or it moves something forward once. **A change is the first that replaces a value.** Two changes in the wrong order leave the wrong value for good, and every later approval depends on it. That is one new failure, and one kind of change is enough to bring it.

| Part | New failure it brings | Needed by a published rule | Cost |
|---|---|---|---|
| Opening during the year | an account that begins between two barriers; statements before it existed | no; without it 1026.2(a)(4) is not tested on a first cycle | two bytes, a rule, the generator |
| Credit limit | order; a limit below the debt | no | a record kind, a slot kind, a parameter |
| Cycle day | a term that moves deadlines; a change that has to wait for days, over restarts | the three rules of §1 can be broken by it | a rule for the moved cycle |
| Request limit | a field that an operator counts against and settlement replaces | no | one value of the kind; three invariants restated |
| Suspended credential | none after the credit limit | no | one value; a state in the tokens' bytes |
| Changed rate | none after the second rate | no, unless a rate rises | a notice, a protected balance, a longer run |

**A1. One version with everything.**

**A2. Two versions: first openings, then changes of credit limit, cycle day and request limit. Suspension and rates are stated omissions.**

**A3. Openings alone.** The rest is a stated omission.

**A4. Nothing.** All of it is a stated omission, and the fault of choice B stays.

**Recommended: A2**, and A3 if time is short. The two halves need nothing of each other, and the first has no new record and no new slot.

### Choice B. From which day is an account open?

The rules allow an `ACCOUNT_OPEN` at any time. They close a new account's cycle on every day that the settlement step closes, "also on days before the timestamp of its `ACCOUNT_OPEN` record" (`NC-GYM-CARD-RULES-STMT-008`). While all openings precede the first day this cannot be seen.

**B1. As today.** No day is stored.

**B2. The day the message states.** It needs a place that the opening can write, which is the AUTH slot, and AUTH has only two bytes left, `46..48`, held for others.

**B3. The day in which its window ends,** written on LEDGER by the first settlement step that finds the account open. The rule is the same as for the day of a payment. The first cycle closes on a later day than the opening day.

**B4. A slot of its own** for each opening, with a second leg.

Cases, in 2028, with an hourly TICK unless stated. Each account buys for 10,000 cents right after its opening, cleared within the same window as the opening or the next.

| Case | B1 | B2 | B3 |
|---|---|---|---|
| **O1** Opened 10 Jan 14:00, cycle day 20 | first statement 20 Jan | the same | the same |
| **O2** Opened 10 Jan 14:00, cycle day 10 | statement on 10 Jan, for ten hours, minimum 2,500 due 5 Feb | first statement 10 Feb, minimum due 5 Mar | as B2 |
| **O3** Opened 10 Jan, cycle day 5; no TICK between 3 Jan 00:00 and 12 Jan 00:00 | **a statement for 5 Jan, five days before the account existed.** It is due 28 Feb, after the next close, so it is never tested | first statement 5 Feb, due 28 Feb | as B2; the opening day is 11 Jan |
| **O4** Opened 10 Jan, cycle day 1; no TICK between 2 Jan 00:00 and 2 Mar 00:00 | two statements, for 1 Feb and 1 Mar, both due 24 Mar | the same two | none; the opening day is 1 Mar, and the first statement is that of 1 Apr, due 24 Apr |
| **O5** Opened on the last day of the year | no statement | the same | the same |
| **O6** A purchase requested an hour before the opening, a payment a day before it | declined, and stays declined; the payment is credited | the same | the same, and the first statement shows the payment |

B1 is wrong in O3 and odd in O2. O2 needs no missing TICK, so it appears as soon as accounts open during the year. B3 differs from B2 only when TICKs are missing for days, and then in the cardholder's favour: a statement comes later.

**Recommended: B3**, in two of the LEDGER bytes `28..32`: the day counted from the day before the range, which is 1, so that 0 means "not open yet". Interest counts days from the opening day on. A statement needs no new field; the first one starts from a balance of 0 on that day.

### Choice C. How is a change recorded?

**C1. The record writes the term at once.** It is addressed to the AUTH slot and replaces the value at intake.

**C2. A record kind for each term**, each with a number stored on AUTH.

**C3. One record kind, and `Q` numbered places for each account** in a slot kind of its own. Intake stores the change in its place. The next settlement step puts it into force.

| | C1 | C2 | C3 |
|---|---|---|---|
| Costs | a record kind | three kinds, three to six bytes on AUTH that do not exist | a record kind, a slot kind, a parameter |
| The same change twice | sets the old value again, after a newer one | recognised | recognised by its place |
| A change for an account not open | lost: the opening overwrites it | the same | waits in its place |
| History, for a check from the table | none | none | each change with its day and the value it replaced |
| Takes effect | for the next request | for the next request | at the end of its window |

**Recommended: C3.** The place is the number. A second record for a taken place changes nothing, also when it states another value. A number beyond the last place is a dead letter. With `Q = 8` an account has eight changes of any kind in a run and pays 512 bytes, under 1% of its slots in a year.

What C3 gives up is speed: for up to one window, an hour by default, requests are decided under the old limit.

### Choice D. Which change wins?

**D1. The one that takes effect last.** Each settlement step applies what has arrived, in ascending number.

**D2. Strictly in turn.** A change waits until all lower numbers have arrived.

**D3. The highest number of its kind.** A change that arrives after a higher one of the same kind is marked as overtaken and has no effect.

An account has a limit of 100,000 and owes 60,000. The issuer sends change 1, a limit of 50,000, and then change 2, a limit of 90,000. Then a purchase of 20,000 is requested.

| Case | D1 | D2 | D3 |
|---|---|---|---|
| **N1** Both in order, in two windows | 90,000; approved | 90,000; approved | 90,000; approved |
| **N2** Reversed, in two windows | **50,000 for good; declined** | 90,000; approved | 90,000; approved |
| **N3** Reversed, in one window | 90,000; approved | 90,000; approved | 90,000; approved |
| **N4** Change 1 never arrives | 90,000; approved | **100,000 for good.** Approved, and so is a second one of 20,000, which 90,000 does not cover | 90,000; approved |
| **N5** In order, then change 1 again | 90,000; approved | 90,000; approved | 90,000; approved |
| **N6** Change 2, a kill and restart, then change 1 | 50,000; declined | 90,000; approved | 90,000; approved |

N2 and N3 differ under D1 only by a TICK between the two records.

**Recommended: D3.** For the value in force, a received change counts exactly when no higher one of its kind has been received. The kinds are independent. What D3 cannot make equal is *when* a value began to hold; that is the position of the record in the stream, as for every message.

A settlement step reads every change slot of every account, as it reads every LEDGER slot. No list of waiting changes exists that a restart could lose.

### Choice E. What does a lower credit limit do to what is already there?

**E1. Nothing.** Approvals stand and are charged when they clear. The limit decides about new requests only. Open-to-buy may be negative.

**E2. It waits** until the account owes no more than the new limit.

**E3. Approvals above the new limit are taken back.**

The limit is 100,000. "Left" is the open-to-buy.

| Case | E1 | E2 | E3 |
|---|---|---|---|
| **L1** Owes 60,000; lowered to 70,000 | left 10,000 | left 10,000 | left 10,000 |
| **L2** Owes 60,000; lowered to 40,000; then pays 30,000 | left −20,000, then 10,000 | limit still 100,000, left 40,000. A purchase of 40,000 before the payment is approved, so the debt grows to 100,000 | as E1 |
| **L3** Owes 60,000, approved 20,000; lowered to 70,000; the purchase clears | left −10,000; after the clearing owes 80,000, left −10,000 | no effect while 80,000 are owed or promised | the approval is taken back, left 10,000. A new 10,000 is approved. Both clear: **owes 90,000**, since a late clearing is posted in full |
| **L4** Owes 60,000; in one window a request for 30,000 and a limit of 70,000 | approved, left −20,000 | no effect | as L3 |
| **L5** Lowered to 0 with 5,000 in credit | left 5,000: the cardholder can spend the credit | the same | the same |
| **L6** Owes 60,000; raised to 150,000; a request for 50,000 in the same window | declined; left 90,000 from the next window | the same | the same |

E2 lets a cardholder avoid the lower limit by spending. E3 protects nobody: the merchant holds an approval, so the money is owed all the same, and L3 ends worse than under E1.

**Recommended: E1.** An account above its limit pays no fee for it, its minimum payment follows from the balance alone, and its statement does not change. So no money but that of new requests moves. A limit of 0 stops all credit without closing the account.

With no over-the-limit fee and no penalty rate, **nothing of 1026.9(c)(2)(vi) is left to show.** The notice that remains is that of Regulation B, 30 days after the action. The card year writes no letters, so it is a stated omission. So is the check of 1026.51(a) before a rise: the message is the issuer's decision, made outside the stream.

### Choice F. When does the first cycle close after the cycle day has moved?

A statement's due day lies 23 to 26 days after its closing day, on a day of the month that follows from the cycle day. Only the *last* statement of an account has a due test. A close before the due day therefore takes the test away: no mark, no late fee, no loss of the grace period.

**F1. On the next day that is the new cycle day.**

**F2. Once more on the old day, then as F1.**

**F3. On the first new cycle day that comes after the last statement's due day and lies in a later calendar month than its closing day.** Before the first statement, on the next new cycle day.

In every case the minimum of the last statement is 2,500 and nothing is paid. "Fee" is the late fee on that statement, 2,500, the lesser of the first-time amount and the minimum.

| Case, 2028 | F1 | F2 | F3 |
|---|---|---|---|
| **M1** Closed 20 Jan, due 15 Feb; moved on 25 Jan from day 20 to 5 | closes 5 Feb, 16 days. **No fee** | 20 Feb with the fee, then 5 Mar, 14 days. **The February statement, due 15 Mar, is never tested** | 5 Mar, 45 days. Fee |
| **M2** The same, moved on 22 Jan to day 25 | 25 Jan, 5 days: two statements in January. **No fee** | 20 Feb with the fee, then 25 Feb: two in February, **the first never tested** | 25 Feb, 36 days. Fee |
| **M3** Closed 10 Mar, due 5 Apr; moved on 12 Mar to day 9 | 9 Apr, 30 days. Fee | 10 Apr, then 9 May. Fee | 9 Apr, 30 days. Fee |
| **M4** Closed 1 Jan, due 24 Jan; moved on 5 Jan to day 28 | 28 Jan, 27 days. Fee. Two statements in January and **13 closes in a year that has room for 12** | 1 Feb and 28 Feb; 13 closes | 28 Feb, 58 days. Fee. 12 closes |
| **M5** Closed 6 Jan, due 1 Feb; moved on 9 Jan to day 1 | 1 Feb, 26 days, on the due day itself. Fee, but only because a day's due test comes before its close | 6 Feb with the fee, then 1 Mar, on the due day of the second | 1 Mar, 55 days. Fee |
| **M6** As M1; the issuer moves the day after every close: 10, 1, 20, 10, 1, 20 | closes 10 Feb, 1 Mar, 20 Mar, 10 Apr, 1 May, 20 May. **Each comes before the due day of the one before: a cardholder who pays nothing gets no late fee at all** | — | closes 10 Mar, 1 May, 20 Jun, 10 Aug, 1 Oct, 20 Nov. Every due day is tested |

Over every closing day of 2027 to 2029 and every new day, 27,216 pairs, a calculation gives for F3:

- the moved cycle has 24 to 58 days, and more than 45 in 37% of the pairs;
- a month has no statement in 37% of the pairs, never two months in a row, and no month has two;
- the due day is again 23 to 26 days after the close, so nobody gets fewer than 21 days;
- the condition on the month matters in 360 pairs only, those like M4.

A first cycle can have up to 61 days when the day is moved on its last day. All of this is below a quarter of a year, and 1026.2(a)(4) allows the unequal cycle by its comment.

**One move for each cycle.** Without a bound, a new move just before each new day would postpone the statement for ever. So a second change of the cycle day waits until the next close, also when it only moves the day back, and then takes effect at once. It waits in its place, over days and restarts. If a higher one arrives while it waits, that one takes effect instead.

**Recommended: F3 with one move for each cycle.** Without missing TICKs the longer cycle costs the cardholder nothing: interest counts days, and the old statement keeps its due day and its grace. What it does cost is a statement: in a month without one, nobody is asked for a payment.

A move received after the account's last close of the year takes effect and closes nothing.

### Choice G. How is a request limit changed?

`LIMIT_SET` writes a request limit only where there is none, so a repeated one is harmless. A change of this kind sets any value. The question is what "removed" leaves behind.

**G1. Removed means 0,** the value of an account that never had a limit.

**G2. Removed means 65,535,** a limit that no account can reach, since request numbers end at 65,534.

**G3. No removal,** only other values.

| Case | G1 | G2 | G3 |
|---|---|---|---|
| **Q1** Limit 10, 7 used; lowered to 5 | the eighth request is refused until the next close, then 5 are free | the same | the same |
| **Q2** Q1, then raised to 10 in the same cycle | 3 more | the same | the same |
| **Q3** Limit 3, removed; then the old `LIMIT_SET` of 3 is repeated | **the limit of 3 is back** | no limit | — |
| **Q4** No limit; a change sets 3 | counts from 0; 3 requests | the same | the same |
| **Q5** `LIMIT_SET` 3 arrives after a change to 8 | 8 | 8 | 8 |
| **Q6** Limit 10, 7 used, removed, then set to 9 in the same cycle | the count must be cleared; 9 more | the count went on; 2 more, less what was used meanwhile | — |

**Recommended: G2.** The count is never touched by a change, so it can stand above a lowered limit until the next close.

### Choice H. Suspending and resuming a token or virtual card

**H1. Two more values of the kind,** with a state "suspended" in the one free value of a credential's state bits. A credential goes between active and suspended; an end wins over both.

**H2. A stated omission.**

The draft for tokens gives suspension up because the two messages, reversed, leave opposite results and there is no room for a number (`tokens.md`). The numbered places of choice C remove that reason. Four cases show what would then be seen:

| Case | H1 | H2 |
|---|---|---|
| **T1** Suspended at 09:20, purchase at 09:40, TICK at 10:00 | approved: the suspension holds from 10:00 | — |
| **T2** Suspended and resumed in one window | nothing happens | — |
| **T3** Resumed arrives before suspended | stays active by its number, as N2 | — |
| **T4** Ended, then resumed | stays ended | — |

T3 is N2 again, and T4 is a rule the tokens area has. T1 is the weak point: a cardholder who mislays a card wants it stopped now, and only a write at intake does that.

**Recommended: H2.** A lost card is ended, at once, by the message that exists. A credit limit of 0 stops the account.

### Choice I. Changing a rate

**I1. A rise with its notice.** One record carries both, so that a rise without notice cannot be expressed. It applies from the first cycle that begins 45 days or more after the record, to purchases made more than 14 days after it. Older purchases form a protected balance that keeps its rate.

**I2. Lowering only,** for the whole account, from the next cycle.

**I3. A stated omission.**

| Case | Outcome |
|---|---|
| **R1** An account of the named year, opened on 31 December 2027 | No rise before 31 December 2028, the last day of the run. The last close is on 28 December at the latest, so **no statement of the year can show one** |
| **R2** An account opened during the year | later still |
| **R3** Notice in November 2028, in the first year | allowed (comment 55(b)(3)-6), and it takes effect after the run |
| **R4** Lowered from 20% to 12% by change 1, set to 15% by change 2 | in order, the second is a rise and unlawful; reversed, change 1 is overtaken and 15% was a lowering. The number no longer decides alone |
| **R5** Lowered for new purchases only | two balances with two rates in the first year: the promotional rate of `second-rate.md` |

A rise could be shown only by a run of more than about 13 months, or by an opening message that says the account is older than the run. Its machinery, a second balance and the order of payments between the two, is what `second-rate.md` builds. I2 changes one factor of one multiplication.

**Recommended: I3.** The card year never raises a rate. So it keeps 1026.55, and no notice, no right to reject a change and no protected balance arises. The rules should say this in one sentence.

### Choice J. Is a notice a message?

**J1. No.** None of the recommended changes needs a notice beforehand under Regulation Z (choices E and F, and suspending credit in 1026.9(c)(2)(v)(A), which is wider than a request limit).

**J2. Each change names the day of a notice,** and one without it is refused.

J2 would refuse lawful changes: a lower limit without notice (L1 to L4) and a due day moved at the cardholder's wish (M1 to M3).

**Recommended: J1.** Rises of a rate are the only change for which the 45 days would decide anything.

## 4. Recommended First Slice

Two rules versions, each the next free one when it lands.

### 4.1 First version: accounts that open during the year

Choice B3. It claims two of the LEDGER bytes `28..32`, written by settlement alone. It claims no record kind, no slot kind, no parameter, no response code.

- **Rule.** The first settlement step that finds `status = 1` and no opening day writes the day in which its window ends. In that step and later ones, a closed day `d` closes the account's cycle only when `d` lies after the opening day.
- **Unchanged.** Requests before the opening are declined. Clearings and payments before it are booked, and the first statement shows them.
- **Change in mid-year.** The layout would allow it, since no slot is added. It is not offered: accounts that are open already would need a day that the table does not know.
- **Generator.** One account in ten opens during the range, some on its first and its last day, some on their own cycle day. Purchases begin after the opening. The share is the card year's own number.
- **Invariants.** An open account has an opening day at every clean barrier; it never changes; every closing day of the account lies after it. With the ingress: in a stream without missing TICKs it is the day of the `ACCOUNT_OPEN` record.

### 4.2 Second version: a change to an account

Choices C3, D3, E1, F3, G2, J1.

**It claims** record kind 21; a slot kind; one run parameter. It claims no response code, no approval state, no bit of `legs` or `flags`, and no byte of WORLD, AUTH, LEDGER, STATEMENT or APPROVAL. **It needs no change to the engine and no new operator.** The issuer's operator writes the first half of the new slots, which it owns on every slot kind. Settlement, which no mask binds, writes the rest and the three terms on AUTH. That is new for `credit_limit`, `cycle_day` and `request_limit`, which only intake writes today, so the requirement lines that say settlement leaves or ignores them are restated.

**No change into it during a run.** The new slots change `slot_count`.

**Parameter.** `Q`, changes per account in the run: `0 ..= 255`, 8 by default. With `Q = 0` there are no slots, and every change is a dead letter.

**Record.** `ACCOUNT_CHANGE`, from the issuer, addressed to place `j` of the account. The amount is the new value. The payload has the `account_slot` and the kind. A dead letter is: an unknown kind, an `account_slot` that does not match the place, a cycle day outside 1 to 28, a request limit outside 1 to 65,535, a credit limit above the largest an opening may state.

**Slot.** The offsets are a proposal for the design text.

| Off | Field | Written |
|---|---|---|
| 0 | `legs`: bit 0, received | at intake |
| 1 | `kind`: 1 credit limit, 2 cycle day, 3 request limit | at intake |
| 4 | `value` | at intake |
| 12 | `change_s`, the second of the record | at intake; decides nothing |
| 48 | `state`: 0 waiting, 1 applied, 2 overtaken | at settlement, once |
| 50 | `cycle`: the account's closed cycles when it was applied | at settlement |
| 52 | `day`: the day in which its window ends | at settlement |
| 56 | `old_value`: what it replaced | at settlement |

**Settlement.** The changes come after the due tests, late fees and closes of all days the step closes, and before open-to-buy is computed. So a change never touches a day that is over, a move that waited for a close takes effect in the step of that close, and a new limit is in the open-to-buy of the same step. For each open account and each kind:

1. Every received change below the highest received one that is still waiting becomes overtaken.
2. The highest, if waiting, is applied. A change of the cycle day goes on waiting when another was applied in the current cycle.

For an account that is not open everything waits. A change that came before its opening is applied by the step that finds the account open.

**Closing a moved cycle.** The current cycle is a moved one when a change of the cycle day with `cycle` equal to `cycles_closed` was applied. In it, a day closes the cycle only when it also lies after the last statement's due day and in a later month than its closing day. All other cycles close as they do today.

**What a statement shows.** Its closing and due day, as always; a reader sees a moved cycle by its length. Nothing says that a limit has changed, and nothing in 1026.7(b), which was searched for this page and not read whole, asks for such a line. A text form can list the applied changes of the cycle from their slots.

**Generator.** Draws under concern numbers of their own. Of 1,000 accounts and year: 80 rises and 40 cuts of the credit limit, a third of the cuts to below the balance; 30 moves of the cycle day, some twice in one cycle; 40 changes of a request limit. Of 1,000 changes 5 are repeated and 10 arrive behind their successor. All are the card year's own numbers. The generator refuses a `Q` below the largest count.

**Invariants that change or are added**

- At a clean barrier, each received change except the highest of its kind is applied or overtaken. The highest is applied, or waits because the account is not open or because of a move in the current cycle.
- The term on AUTH is the `value` of the highest applied change of its kind; without one, that of the opening or of `LIMIT_SET`. The `old_value` of each applied change is the `value` of the applied one before it.
- No two applied moves of an account have the same `cycle`.
- V6 is restated: the day of the month of a closing day is the cycle day that held in that cycle, by the applied moves with `cycle` up to it, and the due day follows from the closing day.
- New: a closing day in a moved cycle is the first day that meets F3. No calendar month has two closes of one account.
- VL1, VL2, VL4 and VL5 of the request limit (`../rules/mid-year-rule-design.md`) are restated for a limit that changes: the count may exceed a lowered limit until the next close, and rises only while it is below.
- V14 stays as it is, and judges the limit in force.

**What is given up**

- A change beyond the last place has no effect. It stands in the dead letters.
- A lower limit takes effect up to one window late.
- No notice under Regulation B, no check of the ability to pay, no reason for a change.
- No suspension of a token or virtual card, no change of a rate.
- No temporary limit that ends by itself. It is two changes.
- A month without a statement after some moves.
- No refusal by the issuer's own rules, such as one move a year.

### 4.3 What the neighbours need

- **Interest.** A free or charged cycle can have up to 61 days. The text proves that a sum fits its eight bytes by counting at most 31 balances (`interest-design.md` §5, on its branch). With 61, the stated bound of 1.65 × 10^17 cents for a balance no longer keeps the sum below `2^63`. The true maximum is lower, but the proof has to be made again. Days before the opening day add nothing.
- **Late fee.** Nothing. The higher amount looks back six *billing cycles*, as 1026.52(b)(1)(ii) does.
- **Credit balance.** The payout after six months counts statements. With a moved cycle six statements can span a month more, so a payout can come after the six months of 1026.11(a)(3). It should count calendar months between closing days. The two are the same without a move.
- **Second rate.** An offer's six months are six cycles. After one move, six cycles were up to four days shorter than six months in 13% of the cases calculated. The offer should end with the first close at or after the date six months on. Otherwise a move has to wait until the offer has ended.
- **Disputes.** The time to resolve one is two complete cycles and at most 90 days. A stored last day must be computed again when a move brings a close forward. Taking the earlier of the two days is always lawful.
- **Tokens, stand-in, refunds, parts.** Nothing. Stand-in's own limits do not read the credit limit, and its holds may exceed it already.
- **The generator's rules.** "None follows" about openings (W8) falls with the first version. The bound of an opening's cycle day and limit (W13) stays for openings and needs a partner for changes. Cardholders who pay by their statement need no change.

## 5. The Attack That Lands with It

| Edge | Cases |
|---|---|
| Opening | on the first and the last day; on its own cycle day and the day before; in a step that closes several days with the cycle day before and after the opening; a purchase in the window before and in the same window; a repeated opening after a changed limit, which must not bring the old one back |
| Restart | killed with a change received and not applied; with a move that waits for a close, on each of several days; after the step that applies it; the same record again afterwards; between change 2 and the late change 1 |
| Repeat and order | the same place with another value; reversed in one window, in two, across a close; a lower number after two higher ones; two kinds interleaved; a number never sent |
| Place | the last place and the one behind it, for the last account of the table too; another account's place |
| Credit limit | to the balance exactly, one cent below, below balance and holds; to 0; raised in the window of a request that needs it; a clearing after the cut; a request for exactly what is left |
| Cycle day | the due day equal to the new day, a day before, a day after; old day 1 to new day 28; back to the old day within the cycle; before the first statement; February; the change of the year; after the last close; two moves in one cycle; missing TICKs over a moved cycle |
| Payment | one cent below the minimum on the last day of the old due day, in a moved cycle |
| Request limit | lowered below the count, to it, above it; removed and `LIMIT_SET` repeated; changed in the step of a close |

It brings failures that nothing before it has. An old message can undo a new one. A decision taken once, about a day of the month, moves all later deadlines of an account. And a received message can rightly wait for weeks, so "everything received has been settled" is no longer the test for a clean table.

**How it could pass while the feature is wrong**

1. **Order never matters.** If changes arrive in order, D1, D2 and D3 give one result. *Prevention:* floors that require, for D3 against each of the others, a request that they decide differently.
2. **The limit never binds.** Most accounts are far from their limit. *Prevention:* floors for requests that are declined under the new limit and approved under the old one, and the reverse.
3. **No due day falls into a moved cycle's gap.** For M3 all three rules agree. *Prevention:* floors that require a late fee that F1 would not charge, and a moved cycle that skips a month.
4. **A wrong rule that agrees with itself.** One program writes `cycle` and also closes by it. *Prevention:* the invariant on closing days computed from the calendar alone, the comparison with the oracle, and the cases M1 to M6 with the dates of choice F.

Planted defects to be caught: open-to-buy computed before the limit is changed; a change applied before the closes of its step; an overtaken change applied after a restart; a repeated record that replaces the stored value; a moved cycle closed on the old day as well; a waiting move forgotten at a restart; a second move in one cycle; a due day computed from the new cycle day for a statement already cut; a count cleared when the limit changes; a removal that writes 0; an opening day written again by a later step; a cycle closed before the opening day.

## 6. What Only Julian Can Decide

For a reader who does not know the project: the card year is a simulation of US credit card accounts with invented data and one set of rules. Messages are handled as they come, and once an hour a *settlement step* posts purchases and credits payments. At midnight it closes the day and, once a month for each account, cuts a statement that asks for a minimum payment. The day of the month on which that happens is the account's *cycle day*. Missing the payment by its *due day* costs a late fee. Results are compared byte for byte between two independent programs while one of them is killed at random, so every case needs exactly one answer. Rules are added in numbered versions and an old version never changes. "Reversing later" therefore always means a new version, and what is named below is its extra cost.

1. **Do accounts open during the year, in a small version of its own?** Recommended: yes, even if everything else on this page is left out.
   *Rests on:* the rules allow it, and case O3, where the present rule cuts a statement for days before the account existed. *Reversing later:* cheap. The generator opens all accounts before the first day again.
2. **Does an account count as open from the day in which the hour of its opening ends, whatever date the message states?** Recommended: yes.
   *Rests on:* a house rule, the one that payments follow. The two days differ only when settlement has not run for a day or more. *Reversing later:* moderate. The date of the message needs two bytes that a message can write, and only two are left.
3. **Is the first statement cut on a later day than the opening, never on the same day?** Recommended: yes.
   *Rests on:* a house rule; the regulation leaves the first cycle's length open (comment 2(a)(4)-3). *Reversing later:* cheap.
4. **Is a changed credit limit worth a version, although no published rule needs it shown?** Recommended: yes, unless time is short.
   *Rests on:* it is the first message that replaces a value instead of adding to one, so a late message can undo a newer one. *Reversing later:* moderate. A record kind and a slot kind fall out of use.
5. **Does each change get a numbered place, eight for an account in a run, although a ninth would be rejected?** Recommended: yes.
   *Rests on:* a repeated message has to be recognised. The eight is a guess and a setting. *Reversing later:* the number is cheap to change, the numbering expensive.
6. **When two changes of the same term arrive in the wrong order, does the higher number win and the late one have no effect?** Recommended: yes.
   *Rests on:* a house rule, and cases N2 and N4. No source was found. *Reversing later:* cheap in the layout, costly in results.
7. **Does a changed limit hold only from the next hourly settlement step on, so that a purchase in the hour of a cut is still approved under the old limit?** Recommended: yes.
   *Rests on:* the layout. A message reaches one place, and the balance is known only at settlement. An issuer would act at once. *Reversing later:* expensive.
8. **Does a limit lowered below what is owed leave everything approved in place, with no fee and only new purchases declined?** Recommended: yes.
   *Rests on:* 12 CFR 1026.56(b) for the charge without a fee; 1026.9(c)(2)(vi), which then asks for no notice; case L3 against taking approvals back. *Reversing later:* cheap in the layout, costly in results.
9. **Are the letters around a changed limit left out: the notice of an adverse action (Regulation B, 30 days afterwards) and the check of the ability to pay before a rise?** Recommended: yes, stated as omissions.
   *Rests on:* 12 CFR 1002.9(a) and 1026.51(a). Neither moves money in the card year. *Reversing later:* cheap.
10. **May the cycle day of an account move during the year?** Recommended: yes, in the same version as the credit limit.
    *Rests on:* comment 7(b)(11)-7, which allows it from time to time, and case M6, which shows how a careless rule loses every late fee. *Reversing later:* cheap. One kind of change is no longer sent.
11. **After a move, does the next statement wait until the last one's due day has passed and a new month has begun, although the cycle can then have up to 58 days and a month can have no statement?** Recommended: yes.
    *Rests on:* 12 CFR 1026.2(a)(4) and its comment on a transitional cycle; cases M1 to M6. The rule itself is a house rule; how issuers bridge the gap was not found and is a question for a specialist. *Reversing later:* cheap in the layout, costly in results: due days and late fees move.
12. **Is there at most one move in a billing cycle, with a second one waiting for the next statement?** Recommended: yes.
    *Rests on:* a house rule. Without it a series of moves postpones the statement for ever. *Reversing later:* cheap.
13. **Can a limit on the number of requests be raised, lowered and removed by the same message?** Recommended: yes, if the credit limit is built; not on its own.
    *Rests on:* no source; it closes a gap of version 5 at small cost. *Reversing later:* cheap.
14. **When such a limit is lowered below the number already used, are further requests refused until the next statement?** Recommended: yes.
    *Rests on:* a house rule, case Q1. The other way would clear the count and give the cardholder more. *Reversing later:* cheap.
15. **Is suspending and resuming a token or virtual card left out?** Recommended: yes.
    *Rests on:* no rule read asks for it. A lost card can be ended at once, and a suspension that begins up to an hour late helps nobody. *Reversing later:* cheap: one more kind of change.
16. **Is changing a rate left out, with the sentence that the card year never raises one?** Recommended: yes.
    *Rests on:* 12 CFR 1026.55(b)(3)(iii). In the year 2028 no rise could reach a statement. Two rates on one account are shown by the second rate. *Reversing later:* expensive: a longer run, a notice and a third balance.
