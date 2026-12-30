---
node: card-year
---

# Decision: Merchant Refunds

**Status: draft for decision. Nothing described here is built, and no option is chosen until Julian chooses it.**

## 1. Context

A cardholder returns goods, a service is cancelled, or a merchant lowers a price after the sale. The purchase has been posted to the account, so the merchant sends the money back to it. That is a refund. The card year has no message for one. A reversal takes back an approval before it is cleared, and an expiry ends a hold; neither returns money for a purchase that was posted (`approval-life.md`). The landing order puts the refund in an area of its own, after interest and before disputes (`../card-year-design.md` §6).

It is the first message that lowers a balance and is neither a payment nor the end of a hold. Four sets of rules that were written for payments and purchases must say what they make of it: the minimum payment with its late fee, the statement, interest, and disputes.

Words are used as the leaves define them: *leg*, *intake*, *window*, *settlement step*, *approval*, *hold*, *due test* and *current cycle* in `../rules/rules-design.md` §1.1, *barrier* in its §7. Six more are used here:

| Word | Meaning |
|---|---|
| Refund | Money a merchant gives back through the network for a purchase, as one message. Not a reversal, not a payment by the cardholder, not a credit the issuer decides on |
| Named purchase | The approval that a refund says it belongs to |
| Unnamed | Of a refund: it gives the account and no purchase |
| Old, new | Of a refund: its purchase was first posted before the account's last statement was cut, or after. §3, question 4, says how an unnamed one counts |
| What is left of a statement | Its new balance less the old refunds credited since it was cut, at least 0 |
| Payout | Money the issuer sends to the cardholder because the account is in credit. The regulation calls that a refund too; here it never is |

**What published text says**

| Source | State | What it settles |
|---|---|---|
| 12 CFR 1026.12(e)(1), (2); comments 12(e)(1)-1, 12(e)(2)-1 | opened and read | The merchant tells the issuer within 7 business days of accepting a return, through the normal channels. The issuer credits the account "with the amount of the refund" within 3 business days of receipt; it may post later if it credits as of a date within that time |
| 12 CFR 1026.11(a); comments 11(a)-1, -2, 11(a)(2)-1, 11(a)(3)-1, -2 | opened and read | A credit balance above $1 is credited to the account, paid out within 7 business days of a written request, and what remains for more than six months is paid out in good faith |
| 12 CFR 1026.7(b)(3); comments 7(b)(3)-1 to -3 | opened and read | A statement shows each credit with its amount, and its date unless a delay in crediting causes no charge. The word "credit" is description enough. A total is not required |
| 12 CFR 1026.13(a)(4), (c)(2), (e)(1); comments 13(b)(1)-2, 13(c)(2)-2 | opened; read for what touches a refund | A credit that is missing from a statement is a billing error. An issuer that has corrected an error may take its own credit back once the merchant's has posted |
| 12 CFR 1026.54(a)(1), (b); comments 54(a)(1)-1 to -6 | opened and read | No interest on a part of a balance that was repaid before the grace period ended. It does not say whether a refund counts as repaying |
| Transaction Processing Rules (Mastercard), edition of 9 June 2026: rules 2.1, 2.2, 2.8, 2.11, 2.11.1, 2.13 to 2.13.2, 3.3.1, 3.8.4, 3.14, 3.14.1, 3.15, 3.15.1, and the addition for the United States to 3.14.1 | read in part, in their own text | Below |

The regulation's text is the eCFR issue of 2026-12-22 (`../card-year-design.md` §8). The registry there grades the manual as read in summary; the rules named here were read as text. The rest of the manual was searched for the word "refund", and what it adds for a US credit card concerns terminals, receipts and the disclosure of a merchant's refund policy. The network's separate guide on chargebacks was not opened.

What the manual says of a refund, in substance:

- **Purpose and size.** It credits a cardholder for returned products, a cancelled service or a price adjustment of a prior purchase. It must not exceed the authorized amount of that purchase, except through currency movements or when the merchant credits return shipping (3.14.1). It goes to the same account (3.14).
- **Authorization.** In the United States a refund on the dual message system must be authorized online since 1 October 2025 (2.13.1), with exceptions such as airlines and passenger railways (3.3.1). A table in 3.14.1 still says that the refund of a chip purchase may be completed without it. The issuer is advised to approve when the account is open, and must not answer with a partial approval or with insufficient funds (2.13.2).
- **When the money counts.** Within one day of receiving the clearing the issuer posts it or raises the open-to-buy, and may hold it for a time where circumstances warrant. Before the clearing it shows a pending credit and is advised not to release the money (2.13.2).
- **Link to the purchase.** An identifier of the original purchase is recommended "when possible", to help the issuer match the two (2.13.1).
- **Time.** An authorized refund has a period of five calendar days (2.8) and is cleared within five calendar days of its date (2.13.1, 3.15.1). An issuer must accept a late one if the account is in good standing (3.15.1).
- **Taking one back.** Only for a clerical error such as a duplicate, within one calendar day (2.11.1, 2.13).

No text read here says whether a refund counts toward the minimum payment or the grace period.

## 2. Criteria

In the project's order; the first two are gates.

- **G1, no change to the engine** (inherited, `intake-and-settlement.md`).
- **G2, earlier rules versions keep every byte.** Refunds are one more rules version. Every byte, bit and record kind they claim is reserved, zero or rejected below it.
- **K1, no money disappears.** A refund that is late, repeated, overtaken or wrong about its purchase has one stated outcome, and no accepted one is lost without a trace.
- **K2, an outcome can be checked from the table.** An invariant can judge at a barrier what was credited, and in which cycle.
- **K3, an attack that can fail lands with it.**
- **K4, the thinnest complete slice first.** Complete means: the money, the due test, the statement, interest.
- **K5, state bounded by the run parameters.**
- **K6, room.** A record reaches one slot, an operator writes only bytes it owns, and few bytes are free.

K6 bites hardest here. What is free on the tree, and what the areas before this one take:

| | Free at rules version 5 | Left when stand-in (6), reversal and parts (7) and interest (8) have landed as planned |
|---|---|---|
| Record kinds | 7 and up | 11 and up: stand-in has 7, reversal 8, disputes 9 and 10 |
| Response codes | 6 to 14 | 8 to 14 |
| APPROVAL `legs` | bits 2 to 7 | bits 6 and 7 |
| APPROVAL bytes | `1`, `24..48`, `51` | `1`, `32..48`, `51` |
| LEDGER bytes | `28..32`, `40..48`, `57`, `60..64` | `28..32`, `60..64` |
| STATEMENT bytes | `56..64` | none |
| STATEMENT `flags` | bits 1 to 7 | bits 3 to 7: interest has 1, disputes 2 |

## 3. The Questions

### Question 1. What is a refund in the stream, and where does it live?

**1A. A leg to the approval.** The record is addressed to the APPROVAL slot of its purchase and carries the total refunded so far, as a reversal carries the total reversed. The greatest total holds. Settlement credits what it has not credited yet.

**1B. A leg to the account's books.** The record is addressed to the LEDGER slot and carries a refund number, as a payment does.

**1C. A slot of its own.** Each account has a block of `F` REFUND slots, one per refund, numbered as approvals are. The record is addressed to its own slot and names the account and the purchase.

**1D. A clearing with a mark.** The record is a `CLEARING` whose mark says that the money goes the other way.

| | 1A, on the approval | 1B, on the books | 1C, own slot | 1D, marked clearing |
|---|---|---|---|---|
| Records | one kind | one kind | one kind | none; a payload byte |
| Slot bytes | 8 on APPROVAL (`32..40`, which `card.network` may write) | no room: the eight bytes a payment uses at intake are full, and the two four-byte fields that remain after interest cannot hold a sum of any size and a memory of numbers | a new slot kind; no byte of LEDGER or STATEMENT | the 32 part numbers are shared by both directions, and `posted` can fall |
| Run parameters, table | none | none | `F`; `slot_count` grows, by about 6% in a year with 1,024 approvals per account and `F = 64` | none |
| Unnamed refund | impossible | possible | possible | impossible |
| A repeat | harmless by the form of the amount | needs a memory of numbers | recognised by the slot, as a repeated request is | recognised by its part number |
| Statement (question 5) | the refunds of a cycle are not in the table, only their sum by subtraction | the same | each refund with amount, day and cycle | as 1A |
| Attack | a repeat and an exchange have no effect under almost any program | — | a lost, repeated, late or misnamed refund each has an outcome of its own | a wrong direction; mixed with the attacks on parts |
| Engine | as it is | — | as it is; settlement's list of addressed slots (`../engine/engine-design.md` §4.1) must hold this kind too | as it is |

1A is the smallest. It also asks the most of the merchant: a second refund must state the sum of both, while in the manual each refund is a transaction with an amount of its own. 1C costs a parameter and a larger table and answers three later questions at once: which cycle a refund belongs to, what the statement shows, and what a dispute finds.

**Recommended: 1C.** The record names an approval and not one of its parts. Only its merchant's side sends it. The leg carries a merchant number, and no rule compares it with the purchase's; both numbers stand in the table for a reader who wants to.

### Question 2. Is a refund authorized first?

**2A. Only cleared.** One record. The money counts from the settlement step that ends its window.

**2B. Authorized, then cleared.** A request to the issuer, an answer, a pending credit, then the clearing.

| | 2A | 2B |
|---|---|---|
| Records, codes | one kind | a second kind; an answer in the decision log or a log of its own |
| Bytes | those of 1C | a second bit of `legs` and a state in the REFUND slot |
| Balance and open-to-buy | the same in both: the manual advises against releasing money before the clearing | the same |
| Attack | — | open-to-buy raised too early; an authorized refund that is never cleared |
| Departs from the manual | yes: no authorization (2.13.1) and no pending credit shown (2.13.2) | no |

2B adds a message that changes no money. It adds one failure worth attacking, credit given too early, and that can follow as a version of its own. The free bytes of the REFUND slot leave it room.

**Recommended: 2A,** with the departure stated.

### Question 3. What if the refund and the purchase do not fit?

The step credits a refund after it has treated the account's approvals, so a purchase and its refund that arrive in one window are posted and refunded in that order.

| Case | Options | Recommended |
|---|---|---|
| The refunds of one purchase add up to more than was posted | credit in full and mark; credit up to what was posted; refuse | **in full, marked `OVER_REFUNDED`.** The clause says "the amount of the refund", and the manual knows a legitimate case, return shipping. A cap would lose the rest without a trace (K1) |
| The named approval has nothing posted: it is open, expired, reversed, declined, or was never requested | credit and mark; keep the refund until something is posted; refuse | **credit, marked `NOT_POSTED`.** Its clearing may still come, and then the two cancel out whichever came first. Keeping it needs a queue and may last for ever |
| It names no purchase | credit; dead letter | **credit, no mark.** The link is only recommended by the manual, so an issuer meets such refunds |
| It names another account's approval | dead letter | **dead letter**, as for every leg whose slots disagree |
| Its slot has a refund already | no effect; add | **no effect**, whatever the amount. A second refund has a slot of its own |
| The account is not open | credit; refuse | **credit**, as for a payment |

A cleared refund brings its money with it from the merchant's side, so the issuer loses nothing by crediting one that it cannot match.

**What it leaves alone.** A refund never touches the approval it names: its state, its hold and `posted` stay. A refund sent where a reversal was meant raises the open-to-buy while the hold still lowers it, until the hold ends in its own way. Nor does a refund touch the request limit, because it is no request and gives none back.

**The balance.** The refund lowers `posted_balance` in full, below 0 if need be, and the step's `open_to_buy` rises with it. It joins neither `cycle_payments` nor `cycle_purchases`.

### Question 4. What does a refund do to the minimum payment, the late fee and grace?

The due test asks whether payments since the cut reach the statement's minimum. The test for grace, which comes with interest, asks whether they reach its whole balance. Neither knows a refund.

**4A. Refunds are ignored.** Only payments count.

**4B. Every refund lowers the statement.** What is required is the lesser of the minimum and what remains of the statement's balance after all refunds since the cut.

**4C. Only an old refund lowers the statement.** A refund of a purchase that is on no statement yet lowers the purchases of the current cycle instead.

In these cases a statement asks for 2,500 of 60,000 cents by 24 January, the first late fee is 3,000, nothing is paid, and the refund comes on 10 January:

| Case | 4A | 4B | 4C |
|---|---|---|---|
| The 60,000 were one purchase, refunded in full | Fails. A fee of 2,500 on an account that owes nothing | Passes | Passes |
| A new purchase of 60,000 on 5 January is the one refunded | Fails, a fee of 2,500 | **Passes: 60,000 are still owed and nothing was paid.** With interest the account also keeps its grace | Fails, a fee of 2,500 |
| 58,000 of the old purchase are refunded, 2,000 are left | Fails, a fee of 2,500 for 2,000 owed | Fails, a fee of 2,000 | Fails, a fee of 2,000 |

Under 4A a cardholder who returns part of an old purchase and pays all the rest would lose grace and pay interest on money no longer owed. Under 4B anyone can avoid a payment by buying and returning something each month.

| | 4A | 4B | 4C |
|---|---|---|---|
| Bytes | none | none beyond 1C | APPROVAL `51`: the index of the cycle in which the approval was first posted to; one mark in the REFUND slot, set by the step that credits |
| Depends on the past | no | on the cycle | on the cycle and on a posting that may lie months back |
| Attack | — | a refund on each side of the cut and of the due day | the same, and the byte lost or wrong after a restart, which shows as a fee weeks later |

**Recommended: 4C.** In full:

- The due test fails when the payments since the cut are less than **the lesser of the minimum and what is left of the statement**. A refund therefore never replaces a payment while at least the minimum is still owed. The late fee is at most that amount, which keeps it within 12 CFR 1026.52(b)(2)(i)(A).
- The test for grace fails when payments are less than what is left of the statement.
- **An unnamed refund counts as old.** Otherwise a cardholder would pay a fee because the merchant left out a link. A refund marked `NOT_POSTED` counts as new, since its purchase is on no statement.
- A refund credited by the step that closes the due day, or by an earlier one, is in time. A later one changes neither the mark nor the fee.
- **A late fee or interest charged before the refund stays.** The charge was right on its day. The regulation asks for related charges back when a billing error is corrected (1026.13(e)(1)), and a merchant taking back goods corrects none.

Byte 51 names one cycle, and an approval cleared in parts can be posted to in several. The first is taken, which favours the cardholder.

### Question 5. What does the statement show, with no byte free?

**5A. By subtraction.** The refunds of a cycle are what is missing between the other sums and the new balance.

**5B. A flag bit beside 5A.** Bit 3 says that the difference is a refund.

**5C. A second statement slot** for each account and cycle, with a sum for refunds and room for later fields.

**5D. From the REFUND slots.** Each says in which cycle it was credited, so a statement's refunds are the slots with its index.

| | 5A | 5B | 5C | 5D |
|---|---|---|---|---|
| STATEMENT | nothing | one bit | a slot per cycle; 12 more per account in a year | nothing |
| Shows each credit with its day (1026.7(b)(3)) | no, a sum | no, a sum | no, a sum | yes |
| The check that a statement adds up | is gone: every wrong amount is a refund | is gone where the bit is set | holds | holds |
| A payout of an old credit balance later | the difference is taken, and cannot hold a second unknown | the same | has room | the difference is still free for it |

**Recommended: 5D.** It needs 1C. The new balance is the previous balance plus purchases, late fee and interest, less payments and refunds. `purchases` stays the sum of what was posted: a purchase refunded in its own cycle stands on the statement in full, and its refund beside it. The disputes area can keep its credits in the same way, in slots of its own.

### Question 6. What about a credit balance?

A cardholder who has paid for a purchase and then returns it is in credit. This area makes that common.

**6A. It is carried,** as after an overpayment: it stands on the ledger and on every statement until purchases use it up.

**6B. A payout after six months.** The issuer sends the money when a credit has stood on enough statements.

**6C. A payout on request.** 6B's bytes, a record kind and a calendar of business days.

`regulation-z-gaps.md`, gap 2, chose 6A for now and asked that it be weighed again when interest has landed. Refunds add weight to the gap and do not change its nature: the balance is visible and nothing is lost. A payout is a money flow of its own, out of the issuer, with a rule that looks back over months.

**Recommended: 6A.** 6B is the natural next version. The rules have to say that refunds bring more accounts to the six months of 1026.11(a)(3), and that the card year does not do what the clause asks.

## 4. Recommended First Slice

One rules version, made of 1C, 2A, the recommended outcomes of question 3, 4C, 5D and 6A. It takes the next free number when it lands, 9 after interest, and disputes the one after it.

**It claims** one record kind, the lowest that no area holds when it lands (11, if the areas of §2 keep theirs); a slot kind; APPROVAL byte `51`; and one run parameter. It claims no response code, no bit of `legs`, no approval state, nothing on AUTH, LEDGER or STATEMENT, and no bit of `flags` on any of them.

**Parameter.** `F`, refunds per account in the run: `0 ..= 65,535`, 64 by default. The slots stand after the approvals. With `F = 0` there are none. The manifest of this version always states it.

**Record.** `REFUND`, addressed to a REFUND slot, with an amount of `1 ..= MAX_AMOUNT`. The payload has the layout of a `CLEARING`: `account_slot`; `approval_slot`, or 0 when unnamed, which can mean nothing else because slot 0 is WORLD; and `merchant`.

**Slot.** The offsets are a proposal for the design text.

| Off | Field | Written |
|---|---|---|
| 0 | `legs`: bit 0, received | at intake |
| 4, 8, 12, 16 | `approval_slot`, `refund_amount`, `refund_s`, `merchant` | at intake |
| 48 | `state`: 1 credited | at settlement |
| 49 | `marks`: `OVER_REFUNDED`, `NOT_POSTED`, `OLD` | at settlement, once |
| 50 | `credited_cycle`: the statement on which it stands | at settlement |
| 52 | `credited_day`: the day in which its window ends, as for a payment | at settlement |

**Settlement.** For each account: window close, approvals, payments, then refunds in ascending number. The due tests, late fees and closes of the day follow, and open-to-buy last. The next statement's minimum follows from its new balance by the formula there is.

**Time.** A refund is credited by the step that ends its window, as of the day it arrived. With at least one TICK a day that is within the one day of the manual and the 3 business days of the regulation. The date of the return, which `refund_s` does not claim to be, decides nothing. No refund is too old.

**Generator.** Draws under concern numbers of their own, so that no purchase, time or amount moves: which posted purchases are refunded, in full or in part, once or twice, after how many days, and which refunds are unnamed. A refund stands after its purchase's clearing and never exceeds what was posted. One that would fall after the end of the range, or beyond `F`, is not written and is counted in the manifest. Cardholders pay by their statements and so react to refunds.

**Invariants that change or are added**

- For each account, the balance is what was posted, plus fees and interest, less payments and credited refunds. The same terms hold for each statement and for the current cycle (V2 to V4).
- The mark for a missed minimum and the late fee follow from the requirement of question 4 (V20, V24, V25), and so does the mark for a lost grace period.
- A refund slot is credited exactly when it was received, at a clean barrier. `OVER_REFUNDED`, `NOT_POSTED` and `OLD` do not change once set.
- `credited_day` lies after the closing day of the statement before `credited_cycle` and not after that of `credited_cycle`, in a stream without missing TICKs.
- With the ingress: each accepted refund number of an account is credited once, with the amount of its first record.

**What is given up**

- No authorization of a refund, no pending credit, no answer to the merchant.
- No reversal of a refund. A merchant's duplicate under a second number is credited twice.
- No clocks for the merchant: neither the 7 business days of 1026.12(e)(1) nor the five calendar days of the manual. A late refund is credited and not marked.
- No temporary hold on refunded money, which the manual allows an issuer.
- No payout of a credit balance, by time or on request.
- No surcharge or currency difference in a refund.
- A purchase partly on the statement and partly after it counts as old in full.
- The issuer's own credits, such as goodwill or a reward, are not refunds and are not modelled.

### What the neighbours need

**From interest.**

- *The day's balance.* From its day on, a refund lowers it. In a cycle that is free of interest so far, the sum holds the new purchases only, so a new refund has to be taken off them and an old one must not be. When one step closes several days, a refund counts on all of them, as a payment does.
- *Grace.* The full-balance test, and the unpaid part charged when it fails, both use what is left of the statement in place of its new balance.
- *No recount.* A refund lowers balances from its day on. Interest already charged on the purchase is not given back.
- *Rounding, rates and the statement's sum of cent-days* stay as they are. Interest must leave APPROVAL byte `51` alone.

**From disputes.**

- *A refund is no dispute credit.* When a dispute is upheld, the issuer's credit stays in the dispute's own slot and is no `REFUND` record. The statement shows both kinds.
- *A refund of an item in dispute* is credited at once. The dispute then has to end with at most the disputed amount less what the merchant has refunded for that purchase, which the REFUND slots that name it give.
- *A refund after the issuer has credited the same item* puts the account ahead. Comment 13(c)(2)-2 lets the issuer take its own credit back once the merchant's has posted, as long as what remains covers the error and the cardholder pays no fee because of the timing. That debit is the disputes area's.
- *An unnamed refund* cannot be matched. The area has to say that it leaves the dispute alone.
- *A missing refund* is a billing error of its own kind (1026.13(a)(4)), with 60 days from the statement that should have shown it. The area decides whether to model that kind.
- *APPROVAL byte `51`* names the first statement that contains the purchase, which is where that area's 60 days begin. It may read the byte and must not change its meaning.

**From the life of an approval.** Byte `51` is written by the first posting of an approval, whatever its state, and by no later part.

**What refunds need from none of them.** Stand-in, the request limit and tokens change nothing: a refund names an account and an approval, never how the approval came about.

## 5. The Attack That Lands with It

| Edge | Cases |
|---|---|
| Restart | killed after a commit that holds a refund received and not yet credited; after the step that credits it; the same refund again after the restart |
| Repeat | in the same window, in a later one, in a later cycle; the same slot with another amount; two refunds of equal amount in two slots, which are both credited |
| Order | a refund one window before its clearing, in the same window, one window after |
| Size | exactly what was posted, one cent above, two partial refunds that end exactly on it and one cent above |
| Purchase | open, expired, reversed, declined, never requested, cleared in parts, unnamed, another account's |
| Cycle | in the last window before a close and the first after it; a purchase of the old cycle refunded in the new one |
| Due day | in the last window that counts and the first that does not; what is left of the statement one cent below the minimum, equal to it, one above; a new purchase refunded, which must not help |
| Credit balance | paid in full, then refunded; the credit used up by a purchase for exactly that amount and by one a cent larger; a statement that shows a credit asks for nothing |
| Account | not open; its last refund slot, and the one behind it, which is another account's |

It brings failures that nothing before it has. Money can be lost or given twice **in the cardholder's favour**, where no decline or fee shows it. A single byte written at a posting decides about a fee up to a cycle or more later. And a second kind of slot, beside the approvals, has to be found again after a restart.

**How it could pass while the feature is wrong**

1. **No image ever holds a waiting refund.** In a well-formed stream every CHECKPOINT follows a TICK, whose step has just credited everything. A pipeline that forgets a received refund at a restart would survive every kill. *Prevention:* streams with a CHECKPOINT between a refund and the next TICK, a kill aimed there, and a floor that requires a compared barrier with a refund received and not credited.
2. **Old and new never matter.** If most accounts pay their minimum, any reading of question 4 gives the same fees. *Prevention:* floors that require, for each two of 4A, 4B and 4C, a due test on which they disagree, and the same for grace.
3. **The marks agree with a wrong rule.** The invariants read `OLD` and `credited_cycle` from the slot, and one program writes both the marks and the fee. *Prevention:* the comparison with the oracle, and expected values worked by hand for the cases of question 4.

Planted defects to be caught: a balance held at 0 that should go below; a refund added to `cycle_payments`; a refund taken off `cycle_purchases`; byte `51` overwritten by a later part; an unnamed refund treated as new; a refund credited again when its leg is repeated in a later window; a refund slot that settlement's list misses after a restart.

## 6. What Only Julian Can Decide

For a reader who does not know the project: the card year is a simulation of US credit card accounts with invented data, invented issuers and one set of rules. Messages are handled as they come, and once an hour a *settlement step* posts purchases, credits payments, and at midnight closes days and cuts statements. A statement asks for a minimum payment, and missing it costs a late fee of at most that minimum. Interest will be charged by daily balance, with a grace period for accounts that pay in full. Results are compared byte for byte between two independent programs while one of them is killed at random, so every case needs exactly one answer. Rules are added in numbered versions and an old version never changes. "Reversing later" therefore always means a new version, and what is named below is its extra cost.

1. **Does each refund get its own numbered record in the table, with a fixed number of places per account (64 by default)?** Recommended: yes.
   *Rests on:* the statement must show each credit, and nothing else has room for it. *Reversing later:* expensive. The layout of the table, the statement rule and what disputes read all change.
2. **Is it enough that a refund arrives as a finished, cleared transaction, without the authorization that Mastercard has required in the United States since October 2025?** Recommended: yes, stated as a departure.
   *Rests on:* rule 2.13.2, under which the authorization releases no money. *Reversing later:* moderate. A second message and a pending state; there is room for both.
3. **May a refund arrive without saying which purchase it belongs to, and be credited?** Recommended: yes.
   *Rests on:* rule 2.13.1, which recommends the link and does not require it. *Reversing later:* cheap. One check at the door.
4. **Is every refund credited in full and at once, also when it is larger than the purchase, or when the purchase was never charged, had expired or was declined?** Recommended: yes, with a mark that shows the mismatch.
   *Rests on:* 12 CFR 1026.12(e)(2), "the amount of the refund", and the shipping exception of rule 3.14.1. That the money has reached the issuer with the clearing is our reading of 2.13.2. *Reversing later:* moderate. A refund that is held back needs a queue or a refusal that somebody follows up.
5. **Is a refund no payment, so that the minimum is still due, unless the refund leaves less than the minimum owed on that statement?** Recommended: yes.
   *Rests on:* no source; none that was read speaks to it. It is a house rule, and we believe, without a source, that issuers commonly do not count a refund as the minimum payment. *Reversing later:* cheap in bytes, but every fee and every example around a refund changes.
6. **Does only the refund of a purchase that was already on the statement lower what that statement asks for, both for the late fee and for the grace period?** Recommended: yes.
   *Rests on:* the example of question 4 above. If every refund counted, buying and returning would avoid any payment. An unlinked refund counts as old, in the cardholder's favour. *Reversing later:* cheap. A byte and a mark fall out of use; fees and interest change.
7. **Do a late fee and interest that were charged before the refund arrived stay charged?** Recommended: yes.
   *Rests on:* 1026.13(e)(1), which gives related charges back for a billing error and not for a return, and 1026.12(e)(2), which asks for the amount of the refund. *Reversing later:* expensive. It needs the kind of recount over earlier statements that disputes will bring, so it is best weighed again after them.
8. **Does a refund count from the day the issuer receives it, and not from the day the goods went back?** Recommended: yes.
   *Rests on:* comment 12(e)(2)-1, which measures from receipt. *Reversing later:* expensive once interest runs, since closed days would have to be opened again.
9. **Does an account in credit simply stay in credit, although Regulation Z asks for a payout after six months or on written request, and although refunds will make this more common?** Recommended: yes for this version, with the payout after six months as the next small one.
   *Rests on:* nothing is lost meanwhile and every statement shows it. It is a known gap against 1026.11(a)(2) and (3). *Reversing later:* cheap to moderate. Question 5 of §3 keeps the way open.
10. **Is it acceptable that a merchant cannot take back a refund sent by mistake?** Recommended: yes, stated.
    *Rests on:* rules 2.11.1 and 2.13, which allow it only for clerical errors within a day. *Reversing later:* moderate. One record kind and a debit that is no purchase.
