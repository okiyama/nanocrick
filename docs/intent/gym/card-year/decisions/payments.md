---
node: card-year
---

# Decision: Payments Completed

**Status: draft for decision. Nothing described here is built, and no option is chosen until Julian chooses it.**

## 1. Context

Two things about cardholder payments are unfinished.

**A payment can be lost.** Payments carry a number per account. The account's LEDGER slot remembers the highest number taken and, from version 3 on, which of the five numbers below it are still missing. A payment that arrives further behind, or whose number was used before, is accepted, changes nothing and leaves no dead letter (`../rules/rules-design.md` §5.6). The cardholder still owes the money and can be charged a late fee for a minimum that was paid. 12 CFR 1026.10(a) asks for every payment to be credited as of the day it is received. No generated stream does this; the edited streams of the proof do.

**A payment cannot come back.** A cheque bounces, or a bank returns a debit for lack of funds. The issuer has credited money it never gets. The card year has no message for it, so nothing can raise the balance again, and nothing says what becomes of the minimum payment, the late fee and the interest-free period that the payment had secured.

The area lands after the payout of a credit balance and before a second interest rate, as rules version `N`: the next free number when it lands, and higher than those of interest, merchant refunds and the credit balance, whose rules it uses.

Words are used as the leaves define them: *leg*, *intake*, *window*, *settlement step*, *due test* and *current cycle* in `../rules/rules-design.md` §1.1, *barrier* in its §7. In addition:

| Word | Meaning |
|---|---|
| Returned payment | A payment that was credited and that the cardholder's bank then did not honour. The cardholder owes the amount again. It is no refund, no reversal of a purchase and no payout |
| Return | The message that says so |
| Place | The slot kept for one payment number of one account |
| Required amount | What a statement asks for in its due test: the lesser of its minimum payment and what is left of it after refunds of older purchases (`refunds.md`, choice D) |
| In time | Of a payment: credited no later than by the step that made the due test |
| Full-balance test | The test on the due day whether the whole statement was paid. Failing it ends the interest-free period, called grace |
| Statement-first | The order in which a cycle's payments count: the last statement, then money that came back, then new purchases |
| Held money | The part of a payment that was more than the account owed when it was credited, while the payment can still come back |
| Remade test | A due test or full-balance test worked out again because a payment that counted in it was returned |

**The days in every example.** The billing cycle closes on the 1st of a month. Statement S0 closes on 1 January, is cut on the 2nd and is due on the 24th; S1 closes on 1 February and is due on 24 February; S2 closes on 1 March and is due on 24 March. There is a settlement step at every midnight. Amounts are in cents. The minimum payment is 1% of the balance plus the statement's late fee and interest, at least 2,500 and at most the balance. A late fee is 3,000, or 4,100 when one of the six statements before has a fee, and never more than the minimum that was missed.

**What published text says**

| Source | State | What it settles |
|---|---|---|
| 12 CFR 1026.10(a); comments 10(a)-1, 10(a)-2.i | opened and read | A payment is credited as of the date of receipt. A cheque is received when the creditor gets it, "not when the funds are collected". Crediting later is allowed only where it causes no charge |
| 12 CFR 1026.10(c) | opened and read | A charge caused by late crediting is given back in the next billing cycle |
| 12 CFR 1026.52(b)(2)(i)(A); comments 52(b)(2)(i)-1, -2 | opened and read | A late fee is at most the required minimum "due immediately prior to assessment" of the fee. The next minimum, not yet due, does not count. For a returned payment, the limit is the minimum due before the day of the return. A payment presented again and returned again brings no second returned-payment fee |
| 12 CFR 1026.52(b)(2)(ii); comment 52(b)(2)(ii)-1 | opened and read | One event brings at most one fee. An issuer may keep the rule by imposing no more than one penalty fee in a billing cycle |
| the same comment, example ii.A | opened and read | A cheque received on the due day and returned two days later: a late fee or a returned-payment fee, not both |
| the same comment, example iii | opened and read | A good payment meets the minimum, and a second, extra payment is returned: only a returned-payment fee is possible |
| the same comment, example vii | opened and read | A cheque received on the due day, 25 February; the next statement on 3 March; the cheque returned on 4 March. One of the two fees may still be imposed. If the March minimum is paid, no second fee follows |
| Comment 52(b)(1)(ii)-1.i | opened and read | For the higher amount of a repeated fee, a late payment falls in the cycle in which it "may first be treated as late", and a returned payment, as a violation of its own, in the cycle in which it is returned. In the issue read, the same comment caps every late fee at $8 and knows no higher one for a repeat; the card year's two amounts are its own (`../rules/rules-design.md` §6.6) |
| 12 CFR 1026.54(a)(1), (b)(2) | opened and read | When grace is lost, no interest on days of cycles before the most recent one, and none on a part repaid in the grace period. Neither limit applies to "Adjustments to finance charges as a result of the return of a payment". The official comments say nothing about (b)(2) |
| 12 CFR 1026.5(b)(2)(ii); comment -2 | opened and read | A minimum received within 21 days of the statement is not treated as late. A payment that is later returned is not mentioned. By part (B) an issuer may not charge interest for lost grace when a payment that meets the terms of the grace period arrives within those 21 days |
| 12 CFR 1026.7(b)(3), (b)(8); 1026.13(a)(4) | opened and read | A statement shows each credit with amount and date, and the day by which paying in full avoids interest. Failing to credit a payment is a billing error |
| 12 CFR 1026.11(a); comment 11(a)-2 | opened and read | A credit balance is paid out within seven business days of a written request. Debits to the account up to then lower it. No exception is made for a payment that could still come back |
| 12 CFR 229.31(b)(1) (Regulation CC) | opened and read | A bank that does not pay a cheque returns it so that it normally arrives by 2 p.m. on the second business day after it was presented |
| 12 CFR 1005.6(b)(3), 1005.11(b)(1)(i) (Regulation E) | opened; read for its time limits | A consumer has 60 days from a bank statement to report an electronic debit that was not authorized. So a debit can be taken back long after a cheque would have bounced |
| Transaction Processing Rules (Mastercard), edition of 9 June 2026: rules 6.1, 6.1.1, 6.1.2, 6.11.7 | searched for payments; these rules read in part | Nothing about a cardholder paying the card bill from a bank account. Its "Payment Transaction" sends money *to* an account through the network, a different thing |
| The rules of the US clearing house for bank debits (Nacha) | **not opened** | Would say within how many days a debit can be returned. No value here rests on them |

The Regulation Z text is the eCFR issue of 2026-12-22 (`../card-year-design.md` §8). Where it says nothing, this draft says "house rule". The amounts of the late fee are the card year's own (`../rules/rules-design.md` §6.6).

## 2. Criteria

The first two are gates.

- **G1, no change to the engine** (`intake-and-settlement.md`).
- **G2, earlier rules versions keep every byte.** Versions 2 up to the one before `N` keep LEDGER `32..40` and all results: version 2 the sum of the window and the highest number, by which every overtaken payment is lost; versions 3 and up the shorter sum, the highest number and the five missing ones.
- **K1, no money disappears.** Every payment and every return has one stated outcome. It stands in its slot, or in the dead letters, or its slot carries a mark with the number and the sum of what was refused.
- **K2, an outcome can be checked from the table.** An invariant can add payments and returns up at a barrier.
- **K3, never dearer than the regulation allows.** Where the text leaves a doubt, the cardholder gets the benefit.
- **K4, an attack that can fail lands with it.**
- **K5, state bounded by the run parameters.**
- **K6, room.** A record reaches one slot, an operator writes only bytes it owns, and few bytes are free.

**Room, needed and found.** Nothing in this table is taken by this draft.

| | Needed | Found |
|---|---|---|
| Record kinds | one, for a return | 20 is unused and set aside for this message. `PAYMENT` keeps kind 5 |
| Slot kinds | one, PAYMENT | a new kind makes the slot table longer |
| Response codes | none | — |
| LEDGER | eight bytes for one sum (choice I) | `32..40`, which the window of payment numbers leaves unused from version `N` on (choice L). No bit of `grace` is needed |
| STATEMENT, APPROVAL, AUTH | none | — |
| Run parameters | two: places per account, and the days within which a payment can come back | — |
| Engine | no change | — |

## 3. The Choices

### Choice A. Where is a payment kept?

**A1. As now**, a window of five missing numbers on LEDGER. No cost.
**A2. A wider window.** LEDGER has four spare bytes left. At best a few dozen numbers more, and the loss only moves.
**A3. A slot for each payment.** The record keeps its kind and payload and is addressed to its own place, `payment(a, m)` for number `m` of account `a`. Costs a slot kind.

| Payments of 10,000, numbered in the order they were made | A1 | A2, window of 20 | A3 |
|---|---|---|---|
| Number 4 arrives after number 7 | credited | credited | credited |
| Number 4 arrives after number 10 | **lost** | credited | credited |
| Number 4 arrives after number 30 | **lost** | **lost** | credited |
| The same record of number 4 arrives twice | the first counts | the first counts | the first counts |
| Another payment arrives with number 4 | **lost** | **lost** | refused, with a trace: below |
| Number 4 is returned | cannot be told: its amount is in a sum | cannot be told | found, with amount and day |

The rules turned a slot kind down because it stores every payment and makes every table longer (`../rules/rules-design.md`, decisions, "Address of a payment"). A return changes that: it needs the single payment, its amount and whether it was in time. Refunds and payouts have a slot each for the same reason.

What A3 lets a test attack: a payment lost, doubled or misdated is visible by itself, in one table and without reading the stream.

**Recommended: A3.**

**A number used before.** The first payment stands in the slot. What of a second one? It is a copy when amount and time are both the same: the same record, delivered twice, and nothing is lost by ignoring it. Otherwise it is another payment.

*A4:* it is ignored. *A5:* it is not credited, and the slot counts it and adds its amount to a sum of refused money. *A6:* it is credited as well.

| After 2,500 with number 4 on 20 January | A4 | A5 | A6 |
|---|---|---|---|
| the same record again | nothing | nothing | nothing |
| 2,500 with number 4 on 20 February | **lost without a trace** | refused: 1 payment, 2,500 | credited |
| 7,000 with number 4 on 20 February | **lost without a trace** | refused: 1 payment, 7,000 | credited |
| 7,000 and then 8,000 with number 4 | **lost without a trace** | refused: 2 payments, 15,000 | credited |
| a return for number 4 | takes back the 2,500 | takes back the 2,500 | nobody can say which |

The tools of this project write such streams: an edit moves a payment's number ahead by up to 16, and the account's own later payment with that number is then the second one, often with the same amount (both pay the minimum). A dead letter would be the plainer trace, but it is out of reach: only the first operator of the chain may reject a record, and it must not read a slot. The mark in the slot, with number and sum, says as much, and a run's report can add it up.

**Recommended: A5.** It departs from 1026.10(a): the money was received and is not credited, the cardholder goes on owing it, and a late fee can follow, which 1026.10(c) would have given back. The departure is stated and counted, and no generated stream contains it.

### Choice B. How many places, and what happens when they run out?

Let `C` be the statements per account and `P` the places. The generator makes at most two payments for each statement, and it is capped at eight repeated payments per account after a return. So a generated stream needs `2 × C + 8`. The editing tool (`mutate`) goes further. It inserts 43 payments of 99,999,999 behind one payment, to pass 32 bits, and it moves a number ahead by up to 16. With `2 × C + 51` places both fit, on whichever payment they are applied.

**B1. Only the dead letters.** `P = 2 × C + 8`. A payment whose number has no place is rejected.
**B2. The whole file is searched at the start,** and refused if any payment has no place.
**B3. Refused at the start by arithmetic, dead letters behind it.** The stream's manifest states `P`, by default `2 × C + 51`. The generator and the editing tool refuse to write, and the program refuses to start, a stream whose `P` is below that. A record with a higher number is a dead letter and is **not credited**.

| Case | B1 | B2 | B3 |
|---|---|---|---|
| `C = 3`, 43 payments inserted behind number 0 | 14 places: **13 credited, 30 dead letters**, and the sum no longer passes 32 bits | with 14 places the stream is refused | 57 places: all credited |
| `C = 12`, a manifest with 20 places | starts; payments are rejected in mid-year | refused if a payment needs more | refused |
| `C = 12`, number 74, the last with a place under B3 | dead letter | refused | credited |
| `C = 12`, number 75 | dead letter | refused | dead letter |
| number 65,535, which the editing tool writes on purpose | dead letter | whole stream refused | dead letter |

The set `year` has 1,000 accounts, 12 statements and 2,048 approvals per account. 75 places each add 75,000 slots, 4.8 MB, to a table of 2,062,001 slots: 3.6%. B2 would make it impossible to run the last row at all.

**Recommended: B3.** What is left is a record written by hand, and the edits that name an unusable number on purpose: uncredited, dead-lettered and counted. That departs from 1026.10(a) and (c) as in choice A. One more edit, a payment with the first number that has no place, keeps the boundary under test.

### Choice C. How does a return reach the stream?

**C1. A record of its own,** `PAYMENT_RETURN`: account, payment number, amount. It is addressed to the slot of the payment.
**C2. A negative payment** under a new number. It needs no record kind, but takes a place, breaks the rule that amounts are positive, and does not say which payment came back. Nothing can then remake a test.
**C3. Return by reference in another message,** such as the next payment. Nothing in the world works that way.

A return is for the whole payment. A bank honours a debit or it does not; no source read speaks of a part. A cheque that is presented again is a new payment with a new number.

**Recommended: C1.**

### Choice D. What if the return does not fit the payment?

| Case | Outcome |
|---|---|
| The return comes twice | the second changes nothing; if its amount is another one, the slot counts it |
| The return comes for a number that never had a payment | it waits in the place. No money moves, and it is still waiting at the end of the run |
| The return comes before its payment | see below |
| The amounts differ | see below |
| The number has no place | dead letter |

**Before its payment.** *D1:* it waits, and the step that credits the payment takes it back at once. *D2:* it is refused for good. *D3:* it is a dead letter.

| A payment of 10,000 | D1 | D2, D3 |
|---|---|---|
| Payment, then return, one day apart | owes the same as before | the same |
| Payment, then return, in one window | owes the same as before | the same |
| Return, then payment, in one window | owes the same as before | **10,000 credited that the issuer never got** |
| Return, then payment two days later | owes the same as before | **10,000 credited that the issuer never got** |

**Recommended: D1.** The result then does not depend on the order of the two messages. Its price is a return sent by mistake: a return for number 1 waits from 10 January, a good payment of 3,960 with number 1 arrives on 20 February and is taken back in the same step, and the cardholder is charged for a missed minimum.

**Different amounts.** *D4:* the return is refused and marked, and the payment stays credited. *D5:* the smaller amount is taken back.

| A payment of 10,000, and a return of | D4 | D5 |
|---|---|---|
| 10,000 | 10,000 taken back | 10,000 |
| 4,000 | nothing, marked | 4,000 taken back, a payment half returned |
| 12,000 | nothing, marked | 10,000 |
| 4,000, then a second return of 10,000 | nothing, marked: the first return is the one that counts | 4,000 |

**Recommended: D4.** The two messages contradict each other, and the mark says so. In the last row the issuer loses 10,000 through a damaged message. That is the usual rule of the card year, the first message counts, and here it falls on the issuer and not on the cardholder.

### Choice E. Do a cycle's payments stay whole when one comes back?

**E1. Yes.** `cycle_payments` and the statement's `payments` stay the sum of what was credited. Returns are a separate sum, read from the slots by the cycle of the return.
**E2. No.** The return is taken off `cycle_payments`.

S0 shows 400,000 and asks for 4,000. A payment of 4,000 comes on 20 January. S1 shows 396,000 and asks for 3,960.

| Return, other payments | Shown under E1: payments, returned | Under E2: payments |
|---|---|---|
| 27 January, none | S1: 4,000 and 4,000 | S1: 0 |
| 4 February, 12,000 on 20 February | S2: 12,000 and 4,000 | S2: 8,000 |
| 4 February, 4,000 on 20 February | S2: 4,000 and 4,000. February's minimum **is met** | S2: 0. February's minimum **looks missed** |
| 4 February, none | S2: 0 and 4,000 | S2: −4,000 |

The third row decides it. Under E2 the return of January's payment would eat up February's good one and bring a second fee for one bad cheque, which example vii of comment 52(b)(2)(ii)-1 forbids.

**Recommended: E1.** A statement that is already cut never changes under either.

### Choice F. When is the test of the minimum made again?

If the return arrives by the due day, the ordinary test simply no longer finds the payment. The question is what happens afterwards.

**F1. Never.** A test that was passed stays passed.
**F2. Until the next cycle close.**
**F3. Until the close after that:** a return in the cycle of the payment or in the next one remakes the test.
**F4. Always.**

S0 asks for 4,000 by 24 January. The payment of 4,000 arrives on 20 January unless the row says otherwise. Later statements are paid in time.

| Case | F1 | F2 | F3 | F4 |
|---|---|---|---|---|
| T1. Returned 22 January, before the due day | 3,000 | 3,000 | 3,000 | 3,000 |
| T2. Returned 24 January, on it | 3,000 | 3,000 | 3,000 | 3,000 |
| T3. Returned 25 January, the day after | **0** | 3,000 | 3,000 | 3,000 |
| T4. Returned 1 February, the closing day | **0** | 3,000 | 3,000 | 3,000 |
| T5. Returned 2 February, S1 is already cut | **0** | **0** | 3,000, on S2 | 3,000, on S2 |
| T6. Returned 2 March, S2 is already cut | 0 | 0 | 0 | **3,000, on S3** |
| T7. Returned 27 January; another 4,000 came on 21 January | 0 | 0 | 0 | 0 |
| T8. Returned 27 January; a new 4,000 comes on 28 January | 0 | 3,000 | 3,000 | 3,000 |
| T9. Only 1,000 was paid in time, returned 27 January | 3,000 on 25 January, no more | the same | the same | the same |
| T10. Paid late, on 26 January, returned on the 28th | 3,000 on 25 January, no more | the same | the same | the same |

F1 makes a bad cheque as good as a payment. F2 does the same for a cheque sent a few days before the close. F3 is what example vii describes. Beyond that example no source read says how late a fee may come; F4 would charge months later for something the cardholder has long put right.

**Recommended: F3.** A return later than that only raises the balance. The rule in full:

- The remade test adds the payments that were in time and have not come back, and compares them with the required amount of that statement as it was on its due day. A payment made after the due day does not help (T8).
- **Only a test that was made can be remade.** The due day must have been closed while the statement was the last one. A statement cut late can be due after the next close, and is then never tested (`../rules/rules-design.md` §6.5). *Case:* TICKs are missing, S0 is cut on 5 January and so is due on 24 February, after the close of 1 February. A payment of 4,000 on 10 January comes back on 3 February. No test of S0 was made, none is remade, and there is no fee. The next statement asks for the money.
- It fails at most once for one statement. If a fee was already charged for that statement, nothing more follows (T9, T10).
- *In the same cycle* the past-due mark is set, as if the ordinary test had failed. *In the next cycle* no mark moves: the current mark speaks of a later statement, and the earlier statements are cut. The slot of the payment then records the missed minimum, and the fee stands on the statement of the cycle in which it was charged.
- The returned money itself is asked for by the next statement, as part of its balance. Nothing is due earlier.
- **A statement whose late fee was corrected is not tested again.** The fee correction of `statement-completeness.md` says that its payment was in time. When that payment comes back later, neither test of that statement is remade, whichever of the two messages came first. The money bears interest from the day of the return, like money that comes back after a close.

### Choice G. Can two late fees fall in one cycle?

With F3 a cycle can hold two missed minimums: last month's, found out by a return, and its own.

**G1. One fee per cycle.** The first one charged stands and the second is given up.
**G2. One fee per missed statement.**

S0 asks for 4,000, paid on 20 January. S1 asks for 3,960 by 24 February.

| Case | G1 | G2 |
|---|---|---|
| Returned 4 February; S1 is paid | 3,000 | 3,000 |
| Returned 4 February; S1 is missed | 3,000 | 6,000 |
| S1 is missed; January's payment returned 26 February | 3,000 | 6,000 |
| Two payments of 2,500 for S0, returned on 3 and 5 February; S1 is paid | 3,000 | 3,000 |

Both seem to be within the rule against two fees for one event. G1 is the way the clause itself offers for keeping it, so it needs no argument about what one event is. It also leaves one fee in the field that holds the cycle's fee.

**Recommended: G1.** The minimum is still recorded as missed when its fee is given up.

**Which of the two, then?** *G3:* the first that is charged. *G4:* the larger; when the second would be higher, the difference is added.

| First, then second | G3 | G4 |
|---|---|---|
| 3,000 by a return, 3,000 by the due test | 3,000 | 3,000 |
| S0 shows 100 and was paid by a bad cheque; purchases of 400,000; back on 4 February; S1 is missed | **100** | 3,000 |
| 3,000 by the due test, then 100 by a return | 3,000 | 3,000 |
| 2,500 by a return, 4,100 by the due test | 2,500 | 4,100 |

Both are one fee. G4 would raise a fee already charged, which nothing else here does. **Recommended: G3,** the kinder one. It lets a small fee stand in for a large one, as in the second row.

### Choice H. How much is a fee that comes a cycle late?

**H1, the higher amount for a repeat.** *H1a:* look at the six statements before the cycle in which the fee is **charged**. *H1b:* look at the six before the cycle in which the payment was **due**.

A payment for a minimum of 6,000 due on 24 January is returned on 4 February.

| Case | H1a | H1b |
|---|---|---|
| No other fee | 3,000 | 3,000 |
| An earlier fee on the statement of 1 October | 4,100 | 4,100 |
| An earlier fee on the statement of 1 August | **3,000** | 4,100 |
| No earlier fee; the next minimum missed is charged on the statement of 1 September | **4,100** | 3,000 |

By comment 52(b)(1)(ii)-1.i a late payment falls in the cycle in which it may first be treated as late. Before the return it could not be treated as late, so that is the cycle of the return. This is an inference for a *late* fee. It is supported by the next item of the comment, which puts a returned payment, as a violation of its own, into the cycle of the return. H1a also needs no second rule: the fee is found on the statement on which it stands.

**Recommended: H1a.**

**H2, the limit.** *H2a:* the minimum that was missed. *H2b:* the lesser of that and the latest minimum whose due day has passed. They differ only when the return comes after the second due day.

| Minimum missed; the one after it; day of the return | H2a | H2b |
|---|---|---|
| 2,900; 2,500; 4 February | 2,900 | 2,900: the second is not due yet |
| 2,900; 2,500; 26 February | 2,900 | **2,500** |
| 2,500; 2,900; 26 February | 2,500 | 2,500 |
| 6,000; 5,900; 26 February | 3,000 | 3,000 |

The comments take the minimum "due immediately prior to assessment". In the second row that is the 2,500.

**Recommended: H2b.** It is within the limit under either reading.

### Choice I. What happens to interest?

A payment of the whole balance keeps the account free of interest. If it comes back, that was wrong. And whoever sends a bad cheque each month, for whatever is owed, has a balance of 0 on every statement: no minimum, no late fee, no test that could fail. So interest on returned money cannot hang on a test.

**I1. Interest never looks back.** The balance rises, and grace that was granted stays.
**I2. The full-balance test is remade until the next close.** After it nothing happens.
**I3. As I2, and money that comes back after a close bears interest from the day of the return** until it is repaid, whether or not a test fails.
**I4. As I3, and a payment that comes back has repaid nothing.** Where it had repaid money that came back earlier, the days on which it stood are charged on that part.
**I5. As I4, and everything the closed cycles missed is charged as well.**

S0 shows 30,000 at a rate of 24%, paid in full on 20 January. To show interest alone, late fees are left out. Interest on S1, S2 and S3:

| Case | I1 | I2 | I3 | I4 | I5 |
|---|---|---|---|---|---|
| W1. Returned 22 January, repaid 20 March | 611, 583, 369 | the same | the same | the same | the same |
| W2. Returned 27 January, repaid 20 March | **0**, 572, 361 | 572, 582, 368 | as I2 | as I2 | as I2 |
| W3. Returned 3 February, repaid 5 February | 0 | 0 | 0, 39 | 0, 39 | 0, 670 |
| W4. Returned 3 February, repaid 20 March | 0 | 0 | 0, 552 | 0, 552 | 0, 1,183 |

Now the same cardholder, who never has the money. A new cheque for the whole balance comes each month. Interest up to 1 December:

| Case | I1, I2 | I3 | I4 | Never pays |
|---|---|---|---|---|
| W5. A cheque on the 3rd of each month, back on the 3rd of the next, when the new one comes | 0 | **0** | 5,745 | 7,304 |
| W6. On the 20th, back on the 3rd | 0 | 3,487 | 6,092 | 7,304 |
| W7. On the 20th, back on the 2nd two closes later | 0 | 1,799 | 5,295 | 7,304 |

W5 decides between I3 and I4. The returned money is never outstanding at the end of a day, because the next bad cheque covers it. Under I3 an account owes 30,000 for the whole year and is charged nothing.

**W5 for three months under I4.** Each day from the first return on is charged once, when the cheque that covered it comes back:

| Days covered by a bad cheque | Cent-days | Interest | On the statement of |
|---|---|---|---|
| 3 February to 2 March, 29 days | 870,000 | 572 | 1 April |
| 3 March to 2 April, 31 days | 930,000 | 611 | 1 May |
| 3 April to 2 May, 30 days | 900,000 | 591, and 12 on the 572 | 1 June |

30,000 owed for the same 29, 31 and 30 days costs 572, 611 and 591. So from the first return on, the stream costs what carrying the money costs. The month before it, 3 January to 2 February, stays free: S0 had said that paying in full avoids interest, and choice F charges a fee of 2,500 for its minimum.

I5 is lawful by (b)(2), but it charges W3 670 for two days, most of it for a month whose statement said that no interest was due, and it has to replay closed cycles.

**Recommended: I4.** The rule:

- **Which money.** At the end of each step, *returned money* is what came back in this cycle after the close of the cycle in which it was credited. Outstanding of it is, by the statement-first order, the posted balance less the cycle's new purchases and late fee, at least 0 and at most the money that came back.
- **What is charged.** In a cycle that is free of interest, each day adds the returned money outstanding to a sum of its own, on LEDGER. In a cycle that is charged, or from the day after a failed test on, the ordinary rule already takes the whole balance, and nothing is added. At the close, this sum is charged besides the ordinary one, also when grace is kept.
- **What a payment covered.** When a payment repays returned money, its slot keeps the amount and the day. If it comes back, that amount is charged for the days from then to the day before the return. If other money stands in its place by then, that money takes over the amount from the day it was credited, the newest first, and only the days before are charged.
- **At the next statement** what is still outstanding is part of its balance and gets that statement's grace, like all it shows.

*No day twice.* S0 = 30,000 paid by a bad cheque, back on 3 February; purchases of 50,000 on 10 January, so S1 = 50,000. S1 is not paid. The returned money counts for the 22 days from 3 to 24 February, the unpaid statement for the 23 days from its cut to its due day, the whole balance for the 6 days after: 30,000 × 22 + 50,000 × 23 + 80,000 × 6 = 2,290,000 cent-days, **1,505**. Charging the whole balance from the return and then applying the ordinary rule for S1 as well would give 2,229.

*Purchases paid in time.* The same, and S1 is paid in full on 20 February. Only the returned money is charged: 30,000 × 28 = 840,000, **552**. The 50,000 cost nothing, as S1 had promised.

*A payment that comes back in its own cycle.* The remade test adds only what the return made newly unpaid, for each day from the cut to the due day. S0 = 30,000, 10,000 and 5,000 paid in time, so the test adds 15,000 × 23. On 27 January the 10,000 come back: another 10,000 × 23. With the days after the due day that makes 755,000 cent-days, **496**; an account that paid nothing is charged 611. The days after the due day on which the payment still stood are not charged. That is why W2 shows 572 and not 611. New purchases enter with their days up to the due day.

**What the regulation says to this.** From the day of a return, only days of the current cycle are charged. The days a bad cheque had covered can lie in earlier cycles. 1026.54(a) forbids interest on such days when grace is lost; by (b)(2) it does not apply to "Adjustments to finance charges as a result of the return of a payment", and that is what this is. The clause has no official comment.

**What stays open.** Money that is outstanding at a cut is on the statement and in its grace. A bad cheque that pays *that* statement gets one more free month if it comes back after the next close. With a cheque every second month the account above is charged 2,990 up to 1 December, not 7,304. Each such cheque also misses a minimum: with fees, 3,636 of interest and 18,182 of late fees. Someone who pays each minimum with good money saves every second month's interest. An account with a rate of 0 pays no interest here either.

### Choice J. How long can a payment come back?

Without an end, no money is ever safe to spend or to pay out.

**J1. No limit.** **J2. Sixty days from the credit.** A return that comes later is refused and marked, and the payment stays credited. **J3. Seven days.**

| A payment of 30,000 comes back | J1 | J2 | J3 |
|---|---|---|---|
| after 3 days, a bounced cheque | taken back | taken back | taken back |
| after 40 days, a debit the bank's customer had not authorized | taken back | taken back | **refused** |
| after 60 days | taken back | taken back | refused |
| after 61 days | taken back | refused | refused |

A refused return costs the issuer nothing if the bank was not allowed to send it, and that is the assumption. Sixty days is a house number, near the time a bank's customer has to report a debit (12 CFR 1005.6(b)(3), which counts from the bank statement). It is a run parameter.

**Recommended: J2.**

### Choice K. What may be done with money that can still come back?

A payment raises the room for purchases in the step that credits it, also far above the credit limit. One payment may be 99,999,999. 1026.10(a) orders the credit; no source read orders the room.

**K1. Nothing is held.**
**K2. A payment gives no room for five days.**
**K3. While a payment is younger than five days, the room is at most the credit limit.**
**K4. The part of a payment beyond what was owed gives no room until the payment can no longer come back.** What was owed is the posted balance and the open holds at the time of the credit. The slot keeps the held part.
**K5. A payment is refused when it is larger than what is owed and one credit limit more.**
**K6. Payouts wait one day longer** when a fresh payment stands behind the credit.

The credit limit is 50,000. What the account owes in the end:

| Case | K1 | K2 | K3 | K4 | K5 |
|---|---|---|---|---|---|
| R1. Limit used up; a bad payment of 99,999,999; buys all it can at every hourly step; back after 3 days | **100,049,999** | 50,000 | **3,650,000** | 100,000 | 50,000 |
| R2. The same, back after 10 days | **100,049,999** | **100,049,999** | **100,049,999** | 100,000 | 50,000 |
| R3. Owes nothing; the same payment on 3 March, payout asked on the 4th and made on the 9th; back on the 10th | **99,999,999** | **99,999,999** | **99,999,999** | 50,000 | 0 |
| R4. Good: owes 50,000, pays it, buys for 40,000 the next day | approved | **declined** | approved | approved | approved |
| R5. Good: owes nothing, pays 80,000 ahead, buys for 70,000 | approved | declined for 5 days | declined for 5 days | **declined for 60 days** | payment refused |
| R6. Good: paid 20,000 too much and asks for it back | paid | paid | paid | paid | paid |

- **K1** can be repeated with every place an account has.
- **K3** looks as if it bounded the loss at one limit. It does not: while the large payment stands, each step finds the room full again.
- **K5** is the tightest, but it refuses a cardholder's money. That is one more payment that is not credited, and the flood of choice B would be refused with it.
- **K6** answers R3 only when the return comes on the day between.

**Recommended: K4.** One sum over the account's payment slots when the room is written. **The loss is at most one credit limit for each payment that comes back**, whenever it comes back, spent or paid out or both: an account that began within its limit never owes more than the limit times one plus the number of its returned payments. The usual payment, of what is owed or less, gives its room at once. What it costs is R5: whoever pays ahead, in order to buy for more than the limit, waits 60 days. The set `year` has accounts that overpay, by at most 20,000; their room no longer exceeds the limit by that sum while it is held.

The remaining loss, one limit per bad cheque, could be closed by K2 for accounts that had a return before. It is left open and stated.

**The answer to the credit balance.** `credit-balance.md` asks whether a payout leaves out money that can still come back, and for how long. **Yes: a payout is made as long as the room, with held money taken off it, stays at 0 or above. Held money is left out for 60 days from its credit, or until its payment has come back. Up to one credit limit of it is paid all the same.** That is the rule `credit-balance.md` has for open holds, with the room of K4 in it, and it needs no rule of its own. In R3 the payout is 50,000 and 99,949,999 stay in credit. The return on the 10th takes the 99,999,999 back, and 50,000 are owed.

*A stated departure.* 1026.11(a)(2) wants the credit balance paid within seven business days and makes no exception for fresh payments. Here a credit is kept back where it exceeds the limit and comes from a payment younger than 60 days. A credit up to the limit is paid in time (R6).

A return after a payout is handled like any other: the payout stands, and the balance rises. It can also bring a late fee. S0 = 30,000; 80,000 paid on 5 January; a payout of 50,000 on the 11th; the payment back on the 13th; nothing more is paid. On 24 January the minimum is missed: a fee of 2,500, and 82,500 are owed.

### Choice L. What becomes of the window of payment numbers?

From version `N` on, LEDGER `32..40` no longer holds a window. Choice I needs eight bytes for a sum that settlement writes.

**L1. The bytes hold that sum** in a run of version `N` or higher.
**L2. The bytes are zero, and the sum goes elsewhere.** LEDGER has four other bytes, too few.
**L3. The window is kept up beside the slots.** Two accounts of one fact, and a record cannot reach both slots.

| Stream | Versions 2 to `N − 1` | Version `N` under L1 |
|---|---|---|
| Payments in order, no return, nobody pays more than is owed | as built | the same, as stated below |
| A payment up to five numbers behind | version 2: lost; from 3 on: credited | credited |
| A payment six or more behind | lost, as built | **credited** on the day it arrives |
| A record of the return's kind | dead letter, unknown kind | applied |

**Recommended: L1.** A run follows one version from its manifest. The older code and its tests stay as they are, and version `N` takes another path at intake and at settlement.

**What "the same" means in the first row.** The stream itself differs, because a payment has another address. Take a stream in which every number has a place, none is used twice or lost in the window, no payment comes back, and none is larger than what is owed. With the payments re-addressed, versions `N − 1` and `N` should agree in AUTH, STATEMENT and APPROVAL whole; in LEDGER without `32..40` and without the interest sum of a cycle that is free; in WORLD without the run's tag; and in egress and dead letters but for slot numbers. This is an argument from the rules, to be tested.

### Choice M. Can a running year change into this version?

A run may change its version in mid-year when the table keeps its shape (`mid-year-rule.md`). Here the table grows and `PAYMENT` gets another address, so records of one run would have to be addressed in two ways. The only way around is to reserve the places from the first day in a stream of an earlier version, and that changes the bytes of versions already built.

**Recommended: no change into version `N` in mid-year.**

## 4. Recommended First Slice

**Records**

| Kind | Name | Addressed to | Payload |
|---|---|---|---|
| 5 | `PAYMENT` | from version `N`: `payment(a, m)`; before: LEDGER | unchanged: `account_slot`, `payment_number` |
| next free, 20 set aside | `PAYMENT_RETURN` | `payment(a, m)` | `account_slot`, `payment_number`; the amount in `primary_value` |

Both are dead-lettered with reason 11 unless account, number and slot agree, the number is below `P` and the amount is in range.

**The PAYMENT slot**

| Bytes | Field | Written |
|---|---|---|
| 0 | `legs`: bit 0 payment received, bit 1 return received | at intake |
| 1 | returns with another amount than the first, counted up to 255 | at intake |
| `2..4`, `16..24` | payments refused because the number was used: how many, and their sum | at intake |
| `4..8` | `amount` | at intake |
| `8..12` | `returned_amount` | at intake |
| `12..16` | second of the payment's time stamp | at intake |
| `32..36` | `held`: the part beyond what was owed (choice K) | at settlement |
| `36..40`, `40..48` | `covered`: returned money that this payment has repaid, and the sum of amount times day from which its days are counted (choice I) | at settlement |
| 48 | `state`: 1 credited, 2 returned | at settlement |
| 49 | `marks`: `AFTER_TEST`, `RETURN_REFUSED`, `MINIMUM_MISSED`, `GRACE_LOST` | at settlement |
| `50..52`, `52..54` | cycle and day of the credit | at settlement |
| `54..56`, `56..58` | cycle and day of the return | at settlement |
| `58..60` | `fee_charged`: the late fee charged because of this return | at settlement |

All other bytes are zero. Intake for both legs is `card.issuer`, which may write bytes `0..32` of any slot; `card.network` no longer takes payments. `AFTER_TEST` means that the last statement had its due test in an earlier step. The day cannot say that when a TICK is missing.

**Settlement.** For each account:

1. Window close and approvals, as before.
2. New payments are credited, in ascending number, each with its held part.
3. Returns whose payment is credited are applied if they come within 60 days: the balance rises, the slot becomes *returned*. Then refunds and take-backs, as before.
4. If a return was applied, the tests it touches are remade where they had been made, the earlier statement first. This happens once, after all money of the step has moved, so the order of records inside a window makes no difference. When several payments of one statement came back in the step, the lowest number carries the marks and the fee. Then what each payment covers is brought up to date.
5. For each closed day, as before: the day's interest and the returned money outstanding, the due tests, payouts, the cycle close. The due test counts the payments in time that have not come back.
6. The room for purchases is written: credit limit, less posted balance, open holds and held money.

**A return and a refund in one step.** S0 shows 30,000 and asks for 2,500; 2,500 is paid on 20 January. The whole purchase is refunded.

| Return; refund | Late fee | Owed afterwards |
|---|---|---|
| both on 27 January | 2,500: the refund came after the due day | 2,500 |
| 27 January; 28 January | 2,500 | 2,500 |
| 28 January; 27 January | 2,500 | 2,500 |
| 27 January; 22 January | 0: nothing was left to pay on the due day | 0 |

**One case in full.** No interest. S0 shows 400,000 and asks for 4,000. A payment of 4,000 arrives on 20 January; the test on the 24th passes. S1 shows 396,000 and asks for 3,960. On 4 February the payment comes back: the balance is 400,000 again, January's test is remade with 0 against 4,000, and a fee of 3,000 is charged. On 20 February 12,000 is paid, which meets S1. S2 shows

```
Previous balance            $3,960.00
Payments                     -$120.00   2028-02-20  payment 1
Returned payment              +$40.00   2028-02-04  payment 0, credited 2028-01-20
Late fee                      +$30.00   for the payment due 2028-01-24
New balance                 $3,910.00
```

S1 still says that a payment of $40.00 was received. It was, on that day.

**Restart.** Everything is in slots: a return that waits, which payments were in time, whether a statement already had its fee. A step that is repeated after a restart finds the state from before it and decides the same. After a restart the settlement goes through all slots once, payments included, as it does for approvals.

**What the world needs.** One payment in 100 comes back, one to five days after its credit; half of those are paid again within three days, at most eight times per account. These rates are the card year's own. The set `year` has at most 24 ordinary payments for each of its 1,000 accounts, so about 240 returns at most. That is too few to rely on for every case, so a small named set places returns before, on and after the due day, on both sides of a close, and after a payout, and has accounts that repay returned money with cheques that come back in turn. New random draws leave the existing streams untouched.

**Invariants**, under working letters that no area uses so far:

| | What holds | Needs |
|---|---|---|
| VQ1 | *The sum.* Each cycle's `payments` is the sum of the slots credited in it. The balance contains every credited payment once, and every returned one not at all | one table |
| VQ2 | *The return.* A returned slot has both legs with equal amounts and a return not earlier than the credit. A slot with unequal amounts is credited and marked | one table |
| VQ3 | *Nothing waits that need not.* Behind a step no slot has a payment that is not credited, or a matching return that is not applied | one clean barrier |
| VQ4 | *The test.* For each statement, mark and `MINIMUM_MISSED` follow from the payments in time that had not come back | one table |
| VQ5 | *The fee.* A statement's late fee is that of its due test or one `fee_charged`, never both; a missed statement brings at most one; the amount follows choice H | one table |
| VQ6 | *Nothing changes back.* A returned slot stays as it is | two tables |
| VQ7 | *None is lost.* Every accepted payment stands in its slot, is a copy of the one that does, or is in the slot's count and sum of refused payments. Every accepted return stands in its slot, is a copy, or is counted | table and stream |
| VQ8 | *The room.* Credit limit less posted balance, open holds and the held part of every payment that can still come back | one clean barrier |
| VQ9 | *Interest on returned money.* The sum on LEDGER and in each statement, recounted day by day from the records | table and stream |
| VQ10 | *Nobody pays for a day twice.* An account's cent-days are never more than it would have owed had the returned payments never been sent | table and stream |

The invariants on balances and statements gain a term for returns. Those on mark and fee take returned payments off before they compare, and allow a fee without a past-due mark when a slot explains it. The one on the window of numbers is not evaluated from version `N` on.

**What a returned payment never costs here**

- No returned-payment fee, whatever its amount. The regulation allows one in place of a late fee. **Leaving it out is a stated omission**: the card year has one fee, the late fee.
- No late fee, when the other payments in time meet the minimum.
- Never two fees for one statement, nor two in one cycle.
- No interest for a day before the return, once that day's cycle is closed, except where the payment had repaid money that came back before.
- No interest on purchases that were paid in time with good money.
- No change of a statement already cut.

**What is given up**

- A payment or return beyond the last place is not applied. It stands in the dead letters. A payment under a used number is not credited; its slot counts it. Both depart from 1026.10(a) and (c).
- A return more than one close after its credit brings no fee. A cardholder whose bad cheques always pay the whole balance therefore pays interest but few fees: in W7 none. That is the consequence of leaving out the returned-payment fee.
- A bad cheque that pays a statement can gain one free month every second month (choice I).
- *Dearer than a cheque never sent.* Someone who owes nothing buys for 30,000 on 5 February and sends a cheque on the 10th; it comes back on 3 March, and good money follows on the 20th. The returned money costs 335. Without the cheque the purchase would have been on S2, due on 24 March, and free.
- *VQ10 has exceptions.* In 50,000 random streams, with up to seven payments of which most come back, 4 were charged for more than they would have owed, at worst 153 cents at 24%. All have three or more returns between large credits. The rule for what a payment covered has to be sharpened for them, or the invariant limited, before a rules text says "never".
- A bad payment can still cost the issuer one credit limit.
- A cardholder who pays ahead gets no room beyond the limit for 60 days, and no payout beyond it.
- A return cannot be taken back. If the bank erred, the payment comes again under a new number, on a later day. A fee caused meanwhile could be given back by a fee correction (`statement-completeness.md`).
- The reason for a return is not carried.
- A return can charge a fee to a credit balance. 4,000 are paid with a bad cheque on 20 January and 500,000 with good money on the 28th. Back on 3 February, the fee of 3,000 is taken from the credit. Back on 26 February there is none: S1 asked for 0 and is due, so by H2b the limit is 0.
- When TICKs are missing, a late step treats everything it credits as in time and everything it takes back as gone before the test. The amount of a fee can then stand on another statement than with a TICK at every midnight.

**What the neighbours need**

- **From the rules of versions 3 on:** one sentence is limited. `../rules/rules-design.md` §6.6, "No fee without a minimum", ends: "A fee therefore never uses up a credit balance." It follows from testing on the due day and stays true for versions 3 to `N − 1`. From version `N` on it reads: a fee charged by a due test on its due day never uses up a credit balance; a fee charged because a payment came back can. The same limit applies to the sentence and the check in `refunds.md` that no fee is charged to an account that owes nothing.
- **From interest,** as needs on its sum in cent-days. *(a)* A second sum, on LEDGER, that is charged at the close beside the ordinary one, also in a cycle free of interest, and is part of the sum the statement shows. *(b)* In a cycle whose full-balance test has passed, new purchases are no longer added after the due day. Today that sum is dropped; a remade test would charge it, and with it days on which the purchases had been paid. *(c)* The remade test adds the newly unpaid part times the days from cut to due day, and sets the mark of lost grace. *(d)* The invariant that a statement's sum is 0 unless grace was lost must allow for returned money, and so must the date that avoids interest: returned money bears interest whatever is paid by that date.
- **From refunds:** what was left of a statement on its due day, computable later from the refund slots. The mark for refunds after the test, planned there, is enough.
- **From disputes:** the same for amounts in dispute on the due day. The part of a late fee that is given back with a disputed item must be worked out without returned payments.
- **From the credit balance:** its rule for payouts and take-backs reads the room, which now has held money taken off. A payout of old credit is then never made in full while the room does not allow it, and that may delay it by one or two closes. Two sentences there become false: that an account in credit has covered its last statement, so both of its tests pass; and that a payout never causes a fee. The case at the end of choice K shows both.
- **To the second interest rate.** *Which balance rises* is worked out there from the split with and without the payment. *Accrued deferred interest* is decided here: **it is charged when the payment that completed the offer comes back in the offer's last cycle or in the one after it, and not later.** The end of an offer is a test like the full-balance test, and choice F gives a test that long. It is charged at the close of the cycle of the return, as the sum the offer had gathered up to its end.

  *Case:* a sofa for 60,000 on 10 February, no interest if paid by 1 September, 24%. A cheque for 60,000 on 20 August completes it. The offer has gathered 192 days, 11,520,000 cent-days, 7,574.

  | The cheque comes back | Accrued interest |
  |---|---|
  | 25 August, before the end; nothing more is paid | charged at the end, the ordinary rule |
  | 25 August; good money of 60,000 on 30 August | 0, the ordinary rule |
  | 4 September | **7,574**, on the statement of 1 October. The 60,000 bear interest from 4 September |
  | 2 October | 0. The 60,000 bear interest from 2 October |

  Without this, a bad cheque on the last day would save the whole charge. The words of 1026.54(b)(2) cover it: a finance charge adjusted because a payment was returned.
- **To statement completeness:** the PAYMENT slot, for listing payments with their days. The late fee for a missed statement can stand on the statement after the next one; the slot of the returned payment names both cycles and the amount, and a waiver or correction has to look there. A corrected statement is not tested again (choice F).

## 5. The Attack That Lands with It

What this proves that nothing before it does: a later message turns a passed test into a failed one, possibly after the statement was cut and the program was killed in between. A program that keeps only sums cannot do that, and one that keeps the wrong thing gives a balance that is right and a fee that is wrong.

| Direction | Cases |
|---|---|
| Numbers | a payment 5, 6 and 30 behind; number `P − 1` and `P`; a used number with another amount, and with the same amount on another day; 43 payments of the greatest amount at once |
| Order | return before payment, in one window and in two; return twice; return without payment |
| Due day | return on the day before, on it, on the day after; missing TICKs over the due day; a statement cut late that is never tested; a corrected statement |
| Close | return on the closing day, on the next, on the last day of the next cycle and the first after it |
| Minimum | what remains in time is one cent below the required amount, equal to it, one above |
| Fees | two returns for one statement; a return and a missed minimum in one cycle, in both orders; a fee six and seven statements earlier |
| Interest | full balance less one cent after the return; cycle already charged; new purchases in the cycle of the return; the next statement paid and not paid; W5 to W7 for a year, with a floor above 0 for the interest; two bad cheques standing at once; good money sent while a bad cheque stands |
| Money out | R1 to R3, repeated; return before, on and after the day of a payout; day 60 and day 61; room one cent above the limit; return and refund in one step |
| Restart | killed between payment and return; with a return waiting; between the due test and the return; after the step that charges the fee and before the savepoint |

Planted defects to be caught: a return applied twice; a waiting return forgotten at a restart; the remade test counting a late payment; a second fee for a statement that had one; the fee in the closed cycle; the return taken off the new cycle's payments; grace left in place; interest charged from the credit instead of from the return; the returned money added in a cycle that is already charged; the days of a covering cheque forgotten, or charged to two cheques; held money released a day early; held money counted for a payment that has come back; payment and return added in the wrong cycle; a payment in the last place dropped.

**How it could pass while the feature is wrong.** Two programs that share a wrong reading of choice F, H, I or K agree with each other. Only the cases above, worked by hand from the text, speak against that. A set without a return across a close never remakes a test of an earlier statement, so the run counts those and fails when there are none. And a stream without a late payment number says nothing about the window; the edited streams have to supply it.

## 6. Questions

For a reader who does not know the project: the card year is a simulation of US credit card accounts with invented data and one set of rules. Messages are handled as they come. A *settlement step*, at least once a day, posts purchases and credits payments. At midnight it closes the day and, once a month, writes a statement. The due day is the 24th in the examples. Two independent programs must reach the same table byte for byte while one of them is killed and restarted.

**For the specialist first: 14, 15, 16, 19, 20 and 25, then 9, 10 and 12.** They decide interest, fees and payouts and rest on examples, inference or house rules.

1. **Does each payment get a slot of its own?** Recommended: yes.
   *Rests on:* 1026.10(a), and on a return needing the single payment. *Reversing later:* expensive, the table's layout changes.
2. **Is a stream refused at the start when it has fewer than `2 × C + 51` places per account?** Recommended: yes.
   *Rests on:* the most payments that the generator and the editing tool can make. *Reversing later:* cheap, a run parameter.
3. **Is a payment beyond the last place rejected to the dead letters, uncredited?** Recommended: yes.
   *Rests on:* a house rule that departs from 1026.10(a) and (c), for records written by hand or edited to be unusable. *Reversing later:* cheap.
4. **Is another payment under a number already used refused, with a count and a sum in the slot?** Recommended: yes.
   *Rests on:* a house rule with the same departure. Crediting it would leave a return without a clear payment. *Reversing later:* moderate, it needs a second place.
5. **Is a payment always returned whole?** Recommended: yes.
   *Rests on:* how banks return debits, as understood here; no source read says that a part cannot come back. *Reversing later:* moderate, a partial return needs a sum in the slot.
6. **Does a return that arrives before its payment wait for it?** Recommended: yes.
   *Rests on:* a house rule; otherwise the order of two messages decides who has the money. *Reversing later:* cheap.
7. **Is a return with the wrong amount refused and marked?** Recommended: yes.
   *Rests on:* a house rule. *Reversing later:* cheap in layout, outcomes change.
8. **Does a statement show the payment and its return as two items, and not their difference?** Recommended: yes.
   *Rests on:* 1026.7(b)(3) for the credit, and example vii of comment 52(b)(2)(ii)-1. *Reversing later:* moderate.
9. **Is a minimum that was tested and met tested again when its payment comes back, up to the end of the next cycle?** Recommended: yes.
   *Rests on:* examples ii.A and vii of comment 52(b)(2)(ii)-1. The end of the next cycle as the limit is a house rule. *Reversing later:* cheap in layout, fees change.
10. **Is there at most one late fee in a cycle, even when two minimums were missed?** Recommended: yes.
    *Rests on:* the option in 1026.52(b)(2)(ii). *Reversing later:* cheap, fees change.
11. **Is that fee the first one charged, even if the second would be larger?** Recommended: yes.
    *Rests on:* a house rule in the cardholder's favour. *Reversing later:* cheap, fees change.
12. **For the higher repeat amount, does a payment that came back count as late in the cycle of the return?** Recommended: yes.
    *Rests on:* an inference from comment 52(b)(1)(ii)-1.i. *Reversing later:* cheap, fees change.
13. **Is a fee charged in the next cycle limited to the lesser of the missed minimum and the latest one already due?** Recommended: yes.
    *Rests on:* 1026.52(b)(2)(i)(A) and its comments. *Reversing later:* cheap.
14. **Does money that comes back after a close bear interest from the day of the return, even when no test fails?** Recommended: yes.
    *Rests on:* a house rule inside 1026.54; case W4. *Reversing later:* moderate, a sum on LEDGER.
15. **Is that interest charged on the returned money alone, and not on purchases of a statement that is paid in time?** Recommended: yes.
    *Rests on:* 1026.54(a)(1)(ii) and the date that the statement names. *Reversing later:* cheap in layout, interest changes.
16. **When a payment comes back that had repaid returned money, are the days on which it stood charged on that part?** Recommended: yes.
    *Rests on:* 1026.54(b)(2), and on case W5, which is free for ever without it. *Reversing later:* cheap: two fields of the slot fall away.
17. **When a payment comes back before the close, does the full-balance test add only what became newly unpaid?** Recommended: yes.
    *Rests on:* the rules of interest. *Reversing later:* cheap in layout, interest changes.
18. **Is a return refused when it comes more than 60 days after the credit?** Recommended: yes.
    *Rests on:* a house number. The rules for bank debits were not opened. *Reversing later:* cheap, a run parameter; without any limit question 19 has no end.
19. **Is the part of a payment beyond what was owed kept out of the room for purchases while the payment can still come back?** Recommended: yes.
    *Rests on:* a house rule; no source asks for it or forbids it. It brings a loss of 99,999,999 down to one credit limit. *Reversing later:* moderate, a term in the room.
20. **Does a payout leave out such money as far as it exceeds what the credit limit still allows?** Recommended: yes.
    *Rests on:* a house rule that departs from 1026.11(a)(2) for credits above the limit. *Reversing later:* cheap; it follows from question 19.
21. **Is a returned-payment fee left out?** Recommended: yes, as a stated omission.
    *Rests on:* 1026.52(b)(2)(ii), which allows one of the two fees; the card year keeps the late fee. *Reversing later:* moderate. It needs an amount, and a rule for which fee is charged.
22. **May a late fee found out by a return fall on an account that a later payment has put in credit?** Recommended: yes.
    *Rests on:* 1026.52, which asks what was due and whether it was met. It can happen only until the next due day (question 13). *Reversing later:* cheap, but an exception needs a mark in the slot, or no invariant can check it.
23. **Do LEDGER bytes `32..40` hold the sum for returned money from this version on?** Recommended: yes.
    *Rests on:* the window needs them no more, and no other eight bytes are free there. *Reversing later:* expensive.
24. **Does a statement whose late fee was corrected stay untested when its payment comes back later?** Recommended: yes.
    *Rests on:* one fee for one event, and on the order of the two messages making no difference. *Reversing later:* cheap.
25. **Is accrued deferred interest charged when the payment that completed the offer comes back within the cycle after the offer's end?** Recommended: yes.
    *Rests on:* the words of 1026.54(b)(2), and on question 9 for the limit. *Reversing later:* cheap, interest changes.
26. **Is a change into this version in mid-year ruled out?** Recommended: yes.
    *Rests on:* the table grows and a record changes its address. *Reversing later:* expensive.
