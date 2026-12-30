---
node: card-year
---

# Decision: Payments Completed

**Status: draft for decision. Nothing described here is built, and no option is chosen until Julian chooses it.**

## 1. Context

Two things about cardholder payments are unfinished.

**A payment can be lost.** Payments carry a number per account. The account's LEDGER slot remembers the highest number taken and which of the five numbers below it are still missing. A payment that arrives more than five numbers behind the highest is accepted, changes nothing and leaves no dead letter (`../rules/rules-design.md` §5.6). The cardholder still owes the money and can be charged a late fee for a minimum that was paid. 12 CFR 1026.10(a) asks for every payment to be credited as of the day it is received. No generated stream does this; an edited one can.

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
| Remade test | A due test or full-balance test worked out again because a payment that counted in it was returned |

**The days in every example.** The billing cycle closes on the 1st of a month. Statement S0 closes on 1 January, is cut on the 2nd and is due on the 24th; S1 closes on 1 February and is due on 24 February; S2 closes on 1 March and is due on 24 March. There is a settlement step at every midnight. Amounts are in cents. The minimum payment is 1% of the balance plus the statement's late fee and interest, at least 2,500 and at most the balance. A late fee is 3,000, or 4,100 when one of the six statements before has a fee, and never more than the minimum that was missed.

**What published text says**

| Source | State | What it settles |
|---|---|---|
| 12 CFR 1026.10(a); comments 10(a)-1, 10(a)-2.i | opened and read | A payment is credited as of the date of receipt. A cheque is received when the creditor gets it, "not when the funds are collected" |
| 12 CFR 1026.52(b)(2)(i)(A); comments 52(b)(2)(i)-1, -2 | opened and read | A late fee is at most the required minimum "due immediately prior to assessment" of the fee. The next minimum, not yet due, does not count. For a returned payment, the limit is the minimum due before the day of the return. A payment presented again and returned again brings no second returned-payment fee |
| 12 CFR 1026.52(b)(2)(ii); comment 52(b)(2)(ii)-1 | opened and read | One event brings at most one fee. An issuer may keep the rule by imposing no more than one penalty fee in a billing cycle |
| the same comment, example ii.A | opened and read | A cheque received on the due day and returned two days later: a late fee or a returned-payment fee, not both |
| the same comment, example iii | opened and read | A good payment meets the minimum, and a second, extra payment is returned: only a returned-payment fee is possible |
| the same comment, example vii | opened and read | A cheque received on the due day, 25 February; the next statement on 3 March; the cheque returned on 4 March. One of the two fees may still be imposed. If the March minimum is paid, no second fee follows |
| Comment 52(b)(1)(ii)-1.i | opened and read | For the higher amount of a repeated fee, a late payment falls in the cycle in which it "may first be treated as late" |
| 12 CFR 1026.54(a)(1), (b)(2) | opened and read | When grace is lost, no interest on days of cycles before the most recent one, and none on a part repaid in the grace period. Neither limit applies to "Adjustments to finance charges as a result of the return of a payment". The official comments say nothing about (b)(2) |
| Comment 14(c)-5 | opened and read | Interest billed now may belong to an earlier cycle; a cheque "later returned unpaid" is one of its examples. The comment is about stating the annual rate |
| 12 CFR 1026.5(b)(2)(ii); comment -2 | opened and read | A minimum received within 21 days of the statement is not treated as late. A payment that is later returned is not mentioned |
| 12 CFR 1026.7(b)(3); 1026.13(a)(4) | opened and read | A statement shows each credit with amount and date. Failing to credit a payment is a billing error |
| 12 CFR 1026.11(a) | opened and read | A credit balance is paid out within seven business days of a written request |
| 12 CFR 229.31(b)(1) (Regulation CC) | opened and read | A bank that does not pay a cheque returns it so that it normally arrives by 2 p.m. on the second business day after it was presented |
| 12 CFR 1005.6(b)(3), 1005.11(b)(1)(i) (Regulation E) | opened; read for its time limits | A consumer has 60 days from a bank statement to report an electronic debit that was not authorized |
| Transaction Processing Rules (Mastercard), edition of 9 June 2026: rules 6.1, 6.1.1, 6.1.2, 6.11.7 | searched for payments; these rules read in part | Nothing about a cardholder paying the card bill from a bank account. Its "Payment Transaction" sends money *to* an account through the network, a different thing |
| The rules of the US clearing house for bank debits (Nacha) | **not opened** | Would say within how many days a debit can be returned. No value here rests on them |

The Regulation Z text is the eCFR issue of 2026-12-22 (`../card-year-design.md` §8). Where it says nothing, this draft says "house rule". The amounts of the late fee are the card year's own (`../rules/rules-design.md` §6.6).

## 2. Criteria

The first two are gates.

- **G1, no change to the engine** (`intake-and-settlement.md`).
- **G2, earlier rules versions keep every byte.** Versions 3 up to the one before `N` keep the window of numbers and all its results.
- **K1, no money disappears.** Every payment and every return has one stated outcome. One that is not accepted stands in the dead letters.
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
| LEDGER | one bit of `grace`, byte 57 | interest uses bits 0 and 1; bits 2 to 7 are zero |
| STATEMENT, APPROVAL, AUTH | none | — |
| Set free | — | LEDGER `32..40`, from version `N` on (choice L) |
| Run parameters | one, places per account | — |
| Engine | no change | — |

## 3. The Choices

### Choice A. Where is a payment kept?

**A1. As now**, a window of five missing numbers on LEDGER. No cost.
**A2. A wider window.** LEDGER has eight spare bytes in all, held for other uses, and an operator can write only four of them. At best a few dozen numbers more, and the loss only moves.
**A3. A slot for each payment.** The record keeps its kind and payload and is addressed to its own place, `payment(a, m)` for number `m` of account `a`. Costs a slot kind.

| Payments of 10,000, numbered in the order they were made | A1 | A2, window of 20 | A3 |
|---|---|---|---|
| Number 4 arrives after number 7 | credited | credited | credited |
| Number 4 arrives after number 10 | **lost** | credited | credited |
| Number 4 arrives after number 30 | **lost** | **lost** | credited |
| Number 4 arrives twice, the second time with another amount | the first counts | the first counts | the first counts |
| Number 4 is returned | cannot be told: its amount is in a sum | cannot be told | found, with amount and day |

The rules turned a slot kind down because it stores every payment and makes every table longer (`../rules/rules-design.md`, decisions, "Address of a payment"). A return changes that: it needs the single payment, its amount and whether it was in time. Refunds and payouts have a slot each for the same reason.

What A3 lets a test attack: a payment lost, doubled or misdated is visible by itself, in one table and without reading the stream.

**Recommended: A3.**

### Choice B. How many places, and what happens when they run out?

Let `C` be the statements per account and `P` the places. The generator makes at most two payments for each statement. A returned payment can be followed by a new one; the generator makes at most eight of those per account. So `P = 2 × C + 8` always suffices. The set `year` has 1,000 accounts, 12 statements and 2,048 approvals per account: 32 places each add 32,000 slots, or 2 MB, to a table of 2,062,001 slots, which is 1.6%.

**B1. Only the dead letters.** A payment whose number has no place is rejected.
**B2. The whole file is searched at the start,** and refused if any payment has no place.
**B3. Refused at the start by arithmetic, dead letters behind it.** The stream's manifest states `P`. The generator refuses to make a stream, and the program refuses to start one, whose `P` is below `2 × C + 8`. An edited record with a higher number is a dead letter and is **not credited**.

| Case, with `C = 12` | B1 | B2 | B3 |
|---|---|---|---|
| A world that needs 30 places, `P = 20` | starts; payments are rejected in mid-year | refused at the start | refused at the start |
| `P = 32`, an edited record with number 31 | credited | credited | credited |
| `P = 32`, an edited record with number 32 | dead letter | whole stream refused | dead letter |
| `P = 32`, an edited record with number 65,535 | dead letter | whole stream refused | dead letter |

B2 costs little, because a start reads the whole file for its checksum anyway. But the streams that attack the numbers could then no longer be run at all. B3 refuses what a user can get wrong, and keeps what an attacker does visible.

**Recommended: B3.** The price is the third row. A real issuer has no such limit, and this departs from 1026.10(a) for a stream that no generator makes.

### Choice C. How does a return reach the stream?

**C1. A record of its own,** `PAYMENT_RETURN`: account, payment number, amount. It is addressed to the slot of the payment.
**C2. A negative payment** under a new number. It needs no record kind, but takes a place, breaks the rule that amounts are positive, and does not say which payment came back. Nothing can then remake a test.
**C3. Return by reference in another message,** such as the next payment. Nothing in the world works that way.

A return is for the whole payment. A bank honours a debit or it does not; no source read speaks of a part. A cheque that is presented again is a new payment with a new number.

**Recommended: C1.**

### Choice D. What if the return does not fit the payment?

| Case | Outcome |
|---|---|
| The return comes twice | the second changes nothing |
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

**Recommended: D1.** The result then does not depend on the order of the two messages.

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
- It fails at most once for one statement. If a fee was already charged for that statement, nothing more follows (T9, T10).
- *In the same cycle* the past-due mark is set, as if the ordinary test had failed. *In the next cycle* no mark moves: the current mark speaks of a later statement, and the earlier statements are cut. The slot of the payment then records the missed minimum, and the fee stands on the statement of the cycle in which it was charged.
- The returned money itself is asked for by the next statement, as part of its balance. Nothing is due earlier.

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

### Choice H. How much is a fee that comes a cycle late?

**H1, the higher amount for a repeat.** *H1a:* look at the six statements before the cycle in which the fee is **charged**. *H1b:* look at the six before the cycle in which the payment was **due**.

A payment for a minimum of 6,000 due on 24 January is returned on 4 February.

| Case | H1a | H1b |
|---|---|---|
| No other fee | 3,000 | 3,000 |
| An earlier fee on the statement of 1 October | 4,100 | 4,100 |
| An earlier fee on the statement of 1 August | **3,000** | 4,100 |
| No earlier fee; the next minimum missed is charged on the statement of 1 September | **4,100** | 3,000 |

By comment 52(b)(1)(ii)-1.i a late payment falls in the cycle in which it may first be treated as late. Before the return it could not be treated as late, so that is the cycle of the return. This is an inference; the comment does not mention returns there. H1a also needs no second rule: the fee is found on the statement on which it stands.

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

A payment of the whole balance keeps the account free of interest. If it comes back, that was wrong. By the rules of interest, an account that misses the full balance pays on the unpaid part from the day the statement was cut, and on the whole balance from the day after the due day.

**I1. Interest never looks back.** The balance rises, and grace that was granted stays.
**I2. The full-balance test is remade until the next close.** If it now fails, the cycle bears interest by the ordinary rule. After the close nothing happens.
**I3. As I2, and in the cycle after it interest runs from the day of the return.** No earlier day is charged.
**I4. As I2, and in the cycle after it everything the closed cycle missed is charged as well.** 1026.54(b)(2) lifts the ban on interest for earlier cycles in this case.

S0 shows 30,000 at a rate of 24%. A payment of 30,000 arrives on 20 January. To show interest alone, no late fee is counted. The interest up to the day of repayment, on S1, S2 and S3:

| Case | I1 | I2 | I3 | I4 |
|---|---|---|---|---|
| J1. Returned 22 January, repaid 20 March | 611, 583, 369 | the same | the same | the same |
| J2. Returned 27 January, repaid 20 March | **0**, 572, 361 | 572, 582, 368 | 572, 582, 368 | 572, 582, 368 |
| J3. Returned 3 February, repaid 5 February | 0 | 0 | 0, 39 | 0, 670 |
| J4. Returned 3 February, repaid 20 March | 0, 0, **0** | 0, 0, **0** | 0, 552 | 0, 1,183 |

By hand, for J4 under I3: from 3 February to 1 March are 28 days, 30,000 × 28 = 840,000 cent-days, and 840,000 × 2,400 / 3,650,000 = 552. Under I4 add 30,000 for each day from 2 January to 2 February, 32 days: 1,800,000 cent-days, 1,183.

J4 speaks against I1 and I2: a cheque that bounces after the close buys more than two months without interest. J3 speaks against I4: two days late in the new cycle cost 670, most of it for a month whose statement said that no interest was due. I4 may be lawful, but it has to replay a closed cycle.

**Recommended: I3.** It charges no day before the return once a cycle is closed, so it does not need the exception of 1026.54(b)(2). Three details:

- *Same cycle.* The remade test adds the ordinary amount: the part of the statement that is now unpaid, for each day from the cut to the due day. The days on which the payment stood in the balance after the due day are not charged. That is why J2 shows 572 and an account that never paid shows 611.
- *Next cycle.* If the cycle was free of interest so far, its sum starts again at 0 and it is charged from the day of the return to its close. If it was charged already, nothing changes. The cycle after it follows its own test, as always.
- *Later.* No effect on grace, for the same reason as in choice F.

### Choice J. May a payment that could still come back be paid out?

An account that is in credit can ask for the money. The issuer pays five days after the request (`credit-balance.md`).

**J1. Yes.** The payout does not ask where the credit comes from.
**J2. Only the part that does not come from payments of the last ten days.**

The account owes nothing. It pays 50,000 on 3 March and asks for the credit on the 4th. The payout is due on 9 March.

| Case | J1 | J2 |
|---|---|---|
| Returned 6 March | nothing is left to pay out; owes 0 | the same |
| Returned 10 March | 50,000 paid out; **owes 50,000** | nothing paid out; owes 0 |
| Never returned | 50,000 paid out | **nothing on 9 March**; the cardholder has to ask again |
| The credit comes from a refund | 50,000 paid out | the same |

The second row is a known fraud: the issuer has handed out money it never received. The third row is a cardholder in good standing whose written request is not met, and 1026.11(a)(2) gives the issuer seven business days without an exception for fresh payments. The loss under J1 falls on the issuer and is visible, since the account owes it.

**Recommended: J1,** with the second row as a stated case and an attack. A return after a payout is handled like any other: the payout stands, and the balance rises.

### Choice K. Is new money held back before it can be spent?

A payment raises the room for purchases in the step that credits it. Issuers may wait. 1026.10(a) orders the credit, not the room.

**K1. No hold.**
**K2. A payment adds to the room only after five days.**

The limit is 50,000 and used up. A payment of 30,000 comes on the 1st.

| Case | K1 | K2 |
|---|---|---|
| Good payment, purchase of 25,000 on the 2nd | approved | **declined** |
| Purchase of 25,000 on the 2nd, returned on the 4th | approved; owes 75,000, over the limit | declined; owes 50,000 |
| Purchase of 25,000 on the 7th, returned on the 8th | approved; owes 75,000 | approved; owes 75,000 |
| Returned on the 4th, no purchase | owes 50,000 | owes 50,000 |

K2 adds a term to the room and to the invariant that checks it, and a number of days for which there is no source. The way it can fail, something that ends because time passes, is already shown by holds that expire. It protects the issuer against one kind of fraud, and the card year leaves the detection of fraud out.

**Recommended: K1, and the hold is a stated omission.** After a return the account can owe more than its limit; the room is then negative and purchases are declined until it recovers. The hold could be added later: the slot has the day of each payment.

### Choice L. What becomes of the window of five numbers?

From version `N` on, LEDGER `32..40` has no use.

**L1. The bytes are zero** in a run of version `N` or higher, and free for a later area.
**L2. The window is kept up beside the slots.** Two accounts of one fact, and a record cannot reach both slots.
**L3. This area uses the bytes** for a sum of the cycle's returns. The slots give that sum already.

| Stream | Versions 3 to `N − 1` | Version `N` under L1 |
|---|---|---|
| Payments in order, no return | as built | same balances, fees and statements; another layout |
| A payment up to five numbers behind | credited | the same |
| A payment six or more behind | lost, as built | **credited** on the day it arrives |
| A record of the return's kind | dead letter, unknown kind | applied |

A run follows one version from its manifest. The older code and its tests stay as they are, and version `N` takes another path at intake and at settlement. The second row holds as long as every number has a place.

**Recommended: L1.** An area that uses the bytes later should know that `card.network` is the operator that may write them.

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
| `4..8` | `amount` | at intake |
| `8..12` | `returned_amount` | at intake |
| 48 | `state`: 1 credited, 2 returned | at settlement |
| 49 | `marks`: `AFTER_TEST`, `RETURN_REFUSED`, `MINIMUM_MISSED`, `GRACE_LOST` | at settlement |
| `50..52`, `52..54` | cycle and day of the credit | at settlement |
| `54..56`, `56..58` | cycle and day of the return | at settlement |
| `58..60` | `fee_charged`: the late fee charged because of this return | at settlement |

All other bytes are zero. Intake for both legs is `card.issuer`, which may write bytes `0..32` of any slot; `card.network` no longer takes payments. `AFTER_TEST` means that the last statement had its due test in an earlier step. The day cannot say that when a TICK is missing.

**Settlement.** For each account:

1. Window close and approvals, as before.
2. New payments are credited, in ascending number.
3. Returns whose payment is credited are applied: the balance rises, the slot becomes *returned*. Then refunds and take-backs, as before.
4. If a return was applied, the tests it touches are remade, the earlier statement first. This happens once, after all money of the step has moved, so the order of records inside a window makes no difference. When several payments of one statement came back in the step, the lowest number carries the marks and the fee.
5. For each closed day, as before: the day's interest, the due tests, payouts, the cycle close. The due test counts the payments in time that have not come back.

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

**Returned after a payout.** Case J1, second row: the payout of 9 March stands. On 10 March the balance goes from 0 to 50,000. No statement asked for the payment, so no test is remade.

**Restart.** Everything is in slots: a return that waits, which payments were in time, whether a statement already had its fee. A step that is repeated after a restart finds the state from before it and decides the same. After a restart the settlement goes through all slots once, payments included, as it does for approvals.

**What the world needs.** One payment in 100 comes back, one to five days after its credit; half of those are paid again within three days. These rates are the card year's own. The set `year` has at most 24 payments for each of its 1,000 accounts, so about 240 returns at most, too few to rely on for every case, so a small named set places returns before, on and after the due day, on both sides of a close, and after a payout. New random draws leave the existing streams untouched.

**Invariants**, under working letters that no area uses so far:

| | What holds | Needs |
|---|---|---|
| VQ1 | *The sum.* Each cycle's `payments` is the sum of the slots credited in it. The balance contains every credited payment once, and every returned one not at all | one table |
| VQ2 | *The return.* A returned slot has both legs with equal amounts and a return not earlier than the credit. A slot with unequal amounts is credited and marked | one table |
| VQ3 | *Nothing waits that need not.* Behind a step no slot has a payment that is not credited, or a matching return that is not applied | one clean barrier |
| VQ4 | *The test.* For each statement, mark and `MINIMUM_MISSED` follow from the payments in time that had not come back | one table |
| VQ5 | *The fee.* A statement's late fee is that of its due test or one `fee_charged`, never both; a missed statement brings at most one; the amount follows choice H | one table |
| VQ6 | *Nothing changes back.* A returned slot stays as it is | two tables |
| VQ7 | *None is lost.* Every accepted payment and return stands in its slot | table and stream |
| VQ8 | LEDGER `32..40` is zero | one table |

The invariants on balances and statements gain a term for returns. Those on the late fee allow a fee without a past-due mark when a slot explains it. The one on the window of numbers is not evaluated from version `N` on. The one that recomputes the interest sums no longer needs the stream, because the slots keep the days of payments.

**What a returned payment never costs here**

- No returned-payment fee, whatever its amount. The regulation allows one in place of a late fee. **Leaving it out is a stated omission**: the card year has one fee, the late fee.
- Nothing, when the other payments in time meet the minimum.
- Never two fees for one statement, nor two in one cycle.
- No interest for a day before the return, once that day's cycle is closed.
- No change of a statement already cut.

**What is given up**

- A payment or return beyond the last place is not applied. It stands in the dead letters.
- A return more than one close after its credit brings neither fee nor interest for the past.
- A return cannot be taken back. If the bank erred, the payment comes again under a new number, on a later day. A fee caused meanwhile could be given back by a fee correction (`statement-completeness.md`).
- The reason for a return is not carried.
- When a later, larger payment has left the account in credit, a return can charge a fee to that credit. The fee is the one the cardholder would have been charged on the due day.
- When TICKs are missing, a late step treats everything it credits as in time and everything it takes back as gone before the test. The amount of a fee can then stand on another statement than with a TICK at every midnight.

**What the neighbours need**

- **From interest:** a third bit in `grace`, set while a cycle bears interest because of a return, and cleared at its close. Two of its invariants must allow for it: the one that ties interest on a statement to the mark for lost grace, and the one that ties bit 0 to the last statement.
- **From refunds:** what was left of a statement on its due day, computable later from the refund slots. The mark for refunds after the test, planned there, is enough.
- **From disputes:** the same for amounts in dispute on the due day. The part of a late fee that is given back with a disputed item must be worked out without returned payments.
- **From the credit balance:** nothing. Payouts are decided on the balance as it stands.
- **To the second interest rate:** the money a payment paid towards each of two balances is worked out from the sum of the cycle's payments. When one comes back in the same cycle, it leaves that sum. When one comes back after the close, that area has to say which balance rises; the slot of the payment has room for a mark or an amount that says so.
- **To statement completeness:** the PAYMENT slot, which it needs for listing payments with their days. It then has no slot kind of its own to add for them.

## 5. The Attack That Lands with It

What this proves that nothing before it does: a later message turns a passed test into a failed one, possibly after the statement was cut and the program was killed in between. A program that keeps only sums cannot do that, and one that keeps the wrong thing gives a balance that is right and a fee that is wrong.

| Direction | Cases |
|---|---|
| Numbers | a payment 5, 6 and 30 behind; number `P − 1` and `P`; the same number with another amount |
| Order | return before payment, in one window and in two; return twice; return without payment |
| Due day | return on the day before, on it, on the day after; missing TICKs over the due day |
| Close | return on the closing day, on the next, on the last day of the next cycle and the first after it |
| Minimum | what remains in time is one cent below the required amount, equal to it, one above |
| Fees | two returns for one statement; a return and a missed minimum in one cycle, in both orders; a fee six and seven statements earlier |
| Interest | full balance less one cent after the return; cycle already charged; new purchases in the cycle of the return |
| Money out | return before, on and after the day of a payout; return and refund in one step |
| Restart | killed between payment and return; with a return waiting; between the due test and the return; after the step that charges the fee and before the savepoint |

Planted defects to be caught: a return applied twice; a waiting return forgotten at a restart; the remade test counting a late payment; a second fee for a statement that had one; the fee in the closed cycle; the return taken off the new cycle's payments; grace left in place; interest charged from the credit instead of from the return; payment and return added in the wrong cycle; a payment in the last place dropped.

**How it could pass while the feature is wrong.** Two programs that share a wrong reading of choice F, H or I agree with each other. Only the cases above, worked by hand from the text, speak against that. A set without a return across a close never remakes a test of an earlier statement, so the run counts those and fails when there are none. And a stream without a late payment number says nothing about the window; the edited streams have to supply it.

## 6. Questions

For a reader who does not know the project: the card year is a simulation of US credit card accounts with invented data and one set of rules. Messages are handled as they come. A *settlement step*, at least once a day, posts purchases and credits payments. At midnight it closes the day and, once a month, writes a statement. The due day is the 24th in the examples. Two independent programs must reach the same table byte for byte while one of them is killed and restarted.

**For the specialist first: 8, 9, 10 and 12.** They decide fees and interest and rest on examples or inference.

1. **Does each payment get a slot of its own?** Recommended: yes.
   *Rests on:* 1026.10(a), and on a return needing the single payment. *Reversing later:* expensive, the table's layout changes.
2. **Is a stream refused at the start when it has fewer than `2 × C + 8` places per account?** Recommended: yes.
   *Rests on:* the most payments the generator can make. *Reversing later:* cheap, a run parameter.
3. **Is a payment beyond the last place rejected to the dead letters, uncredited?** Recommended: yes.
   *Rests on:* a house rule that departs from 1026.10(a) for edited streams only. *Reversing later:* cheap.
4. **Is a payment always returned whole?** Recommended: yes.
   *Rests on:* how banks return debits, as understood here; no source read says that a part cannot come back. *Reversing later:* moderate, a partial return needs a sum in the slot.
5. **Does a return that arrives before its payment wait for it?** Recommended: yes.
   *Rests on:* a house rule; otherwise the order of two messages decides who has the money. *Reversing later:* cheap.
6. **Is a return with the wrong amount refused and marked?** Recommended: yes.
   *Rests on:* a house rule. *Reversing later:* cheap in layout, outcomes change.
7. **Does a statement show the payment and its return as two items, and not their difference?** Recommended: yes.
   *Rests on:* 1026.7(b)(3) for the credit, and example vii of comment 52(b)(2)(ii)-1. *Reversing later:* moderate.
8. **Is the minimum tested again when a payment comes back after the due day, up to the end of the next cycle?** Recommended: yes.
   *Rests on:* examples ii.A and vii of comment 52(b)(2)(ii)-1. The end of the next cycle as the limit is a house rule. *Reversing later:* cheap in layout, fees change.
9. **Is there at most one late fee in a cycle, even when two minimums were missed?** Recommended: yes.
   *Rests on:* the option in 1026.52(b)(2)(ii). *Reversing later:* cheap, fees change.
10. **For the higher repeat amount, does a payment that came back count as late in the cycle of the return?** Recommended: yes.
    *Rests on:* an inference from comment 52(b)(1)(ii)-1.i. *Reversing later:* cheap, fees change.
11. **Is a fee charged in the next cycle limited to the lesser of the missed minimum and the latest one already due?** Recommended: yes.
    *Rests on:* 1026.52(b)(2)(i)(A) and its comments. *Reversing later:* cheap.
12. **When a payment of the full balance comes back after the close, does interest run from the day of the return, and not from earlier?** Recommended: yes.
    *Rests on:* a house rule inside 1026.54; (b)(2) would allow more. *Reversing later:* moderate. Charging earlier days means replaying a closed cycle.
13. **When it comes back before the close, is the full-balance test made again by the ordinary rule?** Recommended: yes.
    *Rests on:* the rules of interest. *Reversing later:* cheap in layout, interest changes.
14. **Can a credit be paid out although the payment behind it could still come back?** Recommended: yes.
    *Rests on:* 1026.11(a)(2), which names no exception. The loss is the issuer's. *Reversing later:* cheap; the slot has the day of the payment.
15. **Is a hold on newly paid money left out?** Recommended: yes, as a stated omission.
    *Rests on:* no source asks for one. *Reversing later:* moderate, a term in the room for purchases.
16. **Is a returned-payment fee left out?** Recommended: yes, as a stated omission.
    *Rests on:* 1026.52(b)(2)(ii), which allows one of the two fees; the card year keeps the late fee. *Reversing later:* moderate. It needs an amount, and a rule for which fee is charged.
17. **May a late fee found out by a return fall on an account that a later payment has put in credit?** Recommended: yes.
    *Rests on:* a house rule. The minimum was late, and the fee would have been charged on the due day. *Reversing later:* cheap, but an exception needs a mark in the slot, or no invariant can check it.
18. **Are LEDGER bytes `32..40` left at zero and free from this version on?** Recommended: yes.
    *Rests on:* no rule reads them any more. *Reversing later:* cheap until another area uses them.
19. **Is a change into this version in mid-year ruled out?** Recommended: yes.
    *Rests on:* the table grows and a record changes its address. *Reversing later:* expensive.
