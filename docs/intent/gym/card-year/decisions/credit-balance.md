---
node: card-year
---

# Decision: Paying Out a Credit Balance, and Taking Back a Refund

**Status: draft for decision. Nothing described here is built, and no option is chosen until Julian chooses it.**

## 1. Context

An account can owe less than nothing. The cardholder paid too much, or a merchant refunded a purchase that was already paid. The issuer then owes the cardholder money, and the card year carries it for ever: nothing pays it out. Regulation Z asks for a payment on request, and for an effort to pay what has stood for more than six months. This draft adds both.

It adds one thing more, because the two meet. A merchant can send a refund by mistake, and `refunds.md` has no way to take it back. A refund taken back after its money has been paid out leaves a debt that no purchase explains.

Words are used as the leaves define them: *leg*, *intake*, *window*, *settlement step*, *hold*, *due test* and *current cycle* in `../rules/rules-design.md` §1.1, *barrier* in its §7. *Refund*, *old part*, *new part* and *what is left of a statement* are those of `refunds.md` §1. More are used here:

| Word | Meaning |
|---|---|
| Credit, in credit | The account's posted balance is below 0. The credit is that amount without its sign |
| Payout | Money the issuer sends to the cardholder because the account is in credit. The regulation calls it a refund; here it never is |
| Asked payout | A payout the cardholder requested |
| Aged payout | A payout nobody requested, made because the credit has stood long enough |
| Take-back | The merchant's side withdraws a refund it sent by mistake. Not a reversal, which concerns an approval before it is cleared |
| Relief | What the old part of a refund does for the last statement: it lowers what must be paid by the due day |

Amounts are in cents unless a dollar sign stands before them.

**What published text says**

| Source | State | What it settles |
|---|---|---|
| 12 CFR 1026.11(a) | opened and read | When a credit balance above $1 is created, the issuer credits it, refunds "any part of the remaining credit balance" within seven business days of receiving a written request, and makes a good-faith effort to refund what has remained for more than six months, by cash, check, money order or credit to a deposit account. No further step is needed when the consumer cannot be traced |
| Comment 11(a)-1 | opened and read | The issuer may pay earlier than it must: at once, before any request, on an oral or electronic request, or by an effort made before the six months are over |
| Comment 11(a)-2 | opened and read | The amount is the credit at the time the refund has to be made. The issuer may take account of purchases and other debits that came in between, also when no statement shows them yet |
| Comments 11(a)(2)-1, 11(a)(3)-1, -2 | opened and read | No standing order for payouts has to be honoured. The effort includes tracing by address or telephone. What becomes of money nobody can be found for, or of a credit of $1 or less, is a matter for other law |
| 15 U.S.C. 1666d | opened and read, edition of 2024 | The statute behind it: a refund "upon request" and a good-faith effort |
| 12 CFR 1026.5(b)(2)(i); comments 7(b)(1)-1, 7(b)(10)-1 | opened and read | A cycle that ends with a credit above $1 needs a statement, and the credit is shown as one |
| 12 CFR 1026.2(a)(6) | opened and read | A business day is a day on which the issuer's offices are open for substantially all of its business |
| 12 CFR 1026.25(a); comment 25(a)-1 | opened and read | The issuer keeps evidence for two years, also that it handled the refunding of credit balances properly |
| Transaction Processing Rules (Mastercard), edition of 9 June 2026: 2.11.1, 2.13, 2.13.2, 3.14, 3.14.1 | read in their own text, for the refund passages | A cleared refund is reversed only to correct a documented clerical error (wrong data captured, a duplicate, a transposition), with the issuer's agreement, at most one calendar day after the refund was presented, with the day of presentment as day zero. It is reversed whole. Nothing was found on credit balances, or on a refund whose money has already left the account |
| U.S. Bank, public help page on refund checks for a credit balance, read 30 December 2026 | opened and read. A help page, not a cardholder agreement | On request, by check to the address on file. The amount can change when transactions, interest or fees post before it is sent. Without a request, when a credit stands on three statements in a row, "even if there is transaction activity", from $1; a smaller credit is then set to $0 |
| CFPB, public page "What is a credit balance on my credit card bill?", last changed 21 May 2024 | opened and read | The cardholder may leave the credit for future charges or ask for a check. After more than six months the issuer will likely send one |
| A cardholder agreement of Nationwide Bank in the CFPB's collection, undated and probably old | the clause was read | The credit is set against future purchases, refunded within seven business days of a written request, and refunded after six months, from $1.00 |

The regulation's text is the eCFR issue of 2026-12-22 (`../card-year-design.md` §8).

No source read says what an open hold does to a payout, what restarts the six months, or who bears a payout made just before the refund behind it is taken back.

## 2. Criteria

G1, G2 and K1 to K6 of `refunds.md` §2 hold here: no engine change, earlier versions keep every byte, no money disappears, outcomes can be checked from the table, an attack lands with it, the thinnest complete slice, bounded state, room.

**Room.** What this draft found unused, counting what the areas planned before it take. Nothing is claimed here; the last column is what the recommendation needs.

| | Found unused | Needed |
|---|---|---|
| Record kinds | 13 and up, if tokens take 12 | two |
| Response codes | 11 to 14 | none |
| STATEMENT bytes; bits of `flags` | none; bits 3 to 7 | none |
| LEDGER bytes | `28..32`, `60..64` | none |
| AUTH, APPROVAL, WORLD | a few bytes each, partly held | none |
| REFUND bytes | `1..4`, `20..48`, `60..64`; also `51` if `credited_cycle` takes one byte | `1`, `20..28`, `51`, `60..64`; bit 1 of `legs`, one value of `state`, one bit of `marks` |
| Slot kinds | a new one changes `slot_count` | one |
| Rules version | 14 as planned | one |

**What a payout is not.** The world has no bank account, no check and no mail. A payout is therefore the issuer's decision, recorded with its amount: from then on the account no longer holds the money. Where it goes, and whether it arrives, is outside.

## 3. The Choices

### Choice A. Where does a payout stand?

**A1. In no field: one bit on the statement.** The idea is that a statement's other figures already give the amount. The previous balance, plus purchases, fee and interest, less payments and refunds, should give the new balance. Whatever is missing was paid out, and one free bit of `flags` says so.

Tried on cases. *Difference* is the new balance less what the other figures give.

| | What happened in the cycle | New balance | Difference | Is the record right? |
|---|---|---|---|---|
| X1 | previous balance −10,000; paid out 10,000 | 0 | 10,000 | yes |
| X2 | previous −10,000; paid out 10,000; then a purchase of 3,000 | 3,000 | 10,000 | yes |
| X3 | previous −10,000; paid out 10,000; overpaid again by 4,000; paid out 4,000 | 0 | 14,000 | two payouts look like one of 14,000 |
| X4 | previous −10,000; a purchase of 3,000; a program that overlooks it pays 10,000 where 7,000 is right | 3,000 | 10,000 | the same statement as X2. The mistake cannot be seen |
| X5 | previous −10,000; a payment of 2,000 stands in `payments` and never reached the balance; paid out 10,000 | 0 | 12,000 | wrong: the cardholder got 10,000. The lost 2,000 pass as paid out |
| X6 | paid out 10,000 on 5 March; the run is stopped on 20 March, before the cycle closes | none yet | none | nothing in the table says why the balance rose |

The arithmetic holds: the difference is the sum of the cycle's payouts whenever everything else is right. As a record it fails. It has no date, no count and no kind, and it needs a field on LEDGER between cuts. Worst is X5. Today every statement has to add up, and that is the check that finds a lost cent. With the bit set, any gap explains itself. The idea works only if payouts are made at a cycle close and nowhere else, always down to exactly 0; then the bit can at least be checked against a new balance of 0. That excludes the payout on request within seven business days.

**A2. Fields on LEDGER**, for the current cycle's sum, with the statement's bit. The eight free bytes are enough for one sum, and LEDGER is full afterwards. X6 is solved, X3 to X5 are not once the cycle has closed.

**A3. A slot of its own for each payout.** Costs a slot kind and memory. It needs no byte of any other slot, and the statement finds its payouts as it finds its refunds. X3 to X6 are all visible. Because the slot's number is unique in the run, it can serve as the number of the payment instruction, by which whoever sends the money recognises a repeat.

**A4. A record on the egress.** A payout is an output, so this is its natural place. Settlement cannot write one: a tick handler emits no records (`../engine/engine-design.md` §8, row 4). It would take an engine change, and fails G1.

*Recommended:* A3. A1 is refused on X5.

**How many slots.** Each account has `Q` numbered places for requests, and places for aged payouts. For the latter no bound has to be guessed: two aged payouts of one account are at least `k` cycles apart (choice D), so the payout of cycle `c` stands at place `floor(c / k)`, and `ceil(C / k)` places always suffice. With `Q = 4`, 13 cycles and `k = 6` that is 7 slots, 448 bytes for each account in each image.

### Choice B. How does a cardholder ask?

**B1. By a record** addressed to the account's next request place. It names the account and nothing else.
**B2. Not at all.** Only aged payouts exist. The cheapest, but it leaves 1026.11(a)(2) unmet, and nothing is ever pending.

*Recommended:* B1. Whether the request was written, oral or electronic makes no difference: the regulation's duty begins with a written one, and paying on any is allowed.

What the record leaves out is deliberate:

- **No amount.** The whole credit is paid. A cardholder who wants to leave a part cannot say so.
- **No destination.** The record says nothing about where the money should go; it goes to the cardholder as the issuer knows them. A forged request can therefore only send cardholders their own money. A request that could name an address or an account would turn a forged record into theft, and would need a proof of identity that the card year does not have.

| What arrives | What happens |
|---|---|
| The same request again, in any later window, also after a restart | Nothing: its place is taken |
| A second request under another number while the first waits | Both are kept. The first pays, the second finds no credit and ends with nothing to pay. If new credit came in between, it is paid |
| A request while nothing is in credit | It waits like any other. If the account is in credit on its pay day it is paid, otherwise it ends. It does not wait longer: that would be a standing order |
| A request for an account that is not open | Ends with nothing to pay |
| A number beyond the last place | A dead letter. The aged payout still pays the money later |
| Requests in another order than their numbers | Each stands alone. No number waits for a lower one |

### Choice C. When is an asked payout made, and how much?

**When.** The regulation counts seven business days. Seven calendar days always contain at most seven business days, whatever the holidays, so a limit in calendar days needs no list of holidays and can never be late by the rule.

**C1. In the step that ends the request's window.** Allowed, and simple. A request is then never pending beyond one step, and nothing can come between it and the payout.
**C2. A fixed number `N` of days later**, `0 ..= 7`, a run parameter. The payout is made by the step that closes day `R + N`, where `R` is the day in which the request's window ends. `N = 0` is C1.

*Recommended:* C2 with `N = 5` as the default, a house number. Requests then wait across restarts and cycle closes. When TICKs are missing, a payout can be later than the regulation allows; the step that comes makes it.

**How much.** The credit on the day of the request, or on the day of the payout? A request of 3 March with a credit of 10,000, paid by the step that closes 8 March:

| | What comes in between | Credit on the payout day | Credit on the request day |
|---|---|---|---|
| P1 | nothing | pays 10,000 | pays 10,000 |
| P2 | a purchase of 4,000 posts on 6 March | pays 6,000, owes 0 | pays 10,000, owes 4,000 |
| P3 | a purchase of 12,000 posts on 6 March | pays nothing, owes 2,000 | pays 10,000, owes 12,000 |
| P4 | a payment of 3,000 is credited on 5 March | pays 13,000 | pays 10,000, 3,000 stay in credit |
| P5 | a purchase of 4,000 posts on 9 March | pays 10,000, then owes 4,000 | the same |

They differ in P2 to P4. *Recommended:* the payout day. Comment 11(a)-2 defines the amount that way, and U.S. Bank's page describes the same.

**A late clearing in the same step** counts first. A step posts, credits payments and refunds, applies take-backs, and only then pays out. So P2 with a purchase that posts on 8 March still pays 6,000, and on 9 March it is P5.

**Open holds.** An approved purchase that has not been posted is no debit yet. With a limit of 100,000 and a credit of 50,000:

| | Open holds | O1: pay the credit in full | O2: pay the credit less the holds | O3: pay as long as the open-to-buy stays at 0 or above |
|---|---|---|---|---|
| none | 0 | 50,000 | 50,000 | 50,000 |
| small, it clears | 20,000 | 50,000; owes 20,000 later | 30,000; owes 0 later | 50,000; owes 20,000 later |
| small, never clears | 20,000 | 50,000 | 30,000; 20,000 stay until asked for again | 50,000 |
| larger than the limit | 140,000 | 50,000; open-to-buy −40,000, and 140,000 owed later, 40,000 over the limit | nothing | 10,000; owes 100,000 later |

*Recommended:* O1. The regulation speaks of the credit balance and of debits, and a hold is neither. O2 and O3 can pay less than it asks for, because of a purchase that may never be charged. The cost of O1 is the last row: an account over its limit, by at most the credit that was paid out. New requests are declined until it is paid down.

### Choice D. When has a credit stood for six months?

The regulation speaks of a part of the credit "remaining in the account for more than six months". An account moves in that time. Five readings:

**D1. Count statements.** At a cycle close, when the closing cycle and the `k − 1` statements before it all end in credit, the whole credit is paid. `k` is a run parameter, 6 by default. It needs no byte, because the statements are there and never change.
**D2. D1 with `k = 3`**, the published practice of U.S. Bank.
**D3. Note the day on which the account went into credit**, on LEDGER, and pay everything on the first day after six calendar months. The day is cleared when the credit is gone.
**D4. Pay only what was there all the time**, the lowest credit of the last six months. The strictest reading. It needs a history of the balance that no slot has room for.
**D5. Note the day, and start again at every debit.** The simplest to explain.

The account's cycle closes on the 1st of each month. No one asks for a payout.

| | What happens | D1, `k = 6` | D2, `k = 3` | D3 | D4 | D5 |
|---|---|---|---|---|---|---|
| S1 | in credit by 10,000 from 10 January | 1 July: 10,000 | 1 April: 10,000 | 11 July: 10,000 | 11 July: 10,000 | 11 July: 10,000 |
| S2 | S1, and a purchase of 4,000 on 15 June | 1 July: 6,000 | 1 April: 10,000; owes 4,000 in June | 11 July: 6,000 | 11 July: 6,000 | 16 December: 6,000 |
| S3 | S1, and 5,000 more paid in on 20 May | 1 July: 15,000 | 1 April: 10,000; 1 August: 5,000 | 11 July: 15,000 | 11 July: 10,000; 21 November: 5,000 | 11 July: 15,000 |
| S4 | S1; a purchase of 10,000 on 12 March; 8,000 paid in on 18 March | 1 July: 8,000 | 1 April: 8,000 | 19 September: 8,000 | 19 September: 8,000 | 19 September: 8,000 |
| S5 | in credit by 100,000 from 10 January; a purchase of 1,000 on the 5th of each month from February | 1 July: 95,000 | 1 April: 98,000 | 11 July: 94,000 | 11 July: 94,000 | never, while the purchases go on |
| S6 | S1, and no TICK from 30 May to 2 July | the step of 3 July closes both cycles: 10,000 | as S1 | as S1 | as S1 | as S1 |

- **D5 breaks the rule.** S5 is an ordinary cardholder with a subscription, and the money never leaves.
- **D1 is never late.** For every start day of 2028 and every closing day from 1 to 28, the sixth close falls 152 to 184 days after the start, both days counted, and never after the day six calendar months on. With `k = 7` it is 182 to 215 days, which can be too late, and with `k = 5` it is 121 to 153.
- **D1 is sometimes early.** In S4 it does not see that the credit was gone for six days between two statements, and pays money that is 15 weeks old. In S3 it also pays money that came in six weeks ago. Comment 11(a)-1 allows both.
- **What restarts the count** in D1 is one thing: a statement that shows no credit. After a payout at a close that statement shows 0.

*Recommended:* D1 with `k = 6`. It can be checked at every barrier from statements that no longer change. A set for the tests uses `k = 2`, so that short runs reach it.

### Choice E. Is there a smallest payout?

The regulation applies once a credit above $1 is created, and then speaks of any part that remains.

| | Credit when it arose | Credit at the payout | E1: pay any amount | E2: pay only above 100 | What the text asks for |
|---|---|---|---|---|---|
| L1 | 101 | 101 | 101 | 101 | a payout |
| L2 | 100 | 100 | 100 | nothing | nothing |
| L3 | 500 | 40 | 40 | nothing | read strictly, a payout: 40 is a part of a credit that was above $1 |
| L4 | 1 | 1 | 1 | nothing | nothing |

*Recommended:* E1. It satisfies every reading, needs no number, and leaves no cents behind. Its cost is that it pays 1 cent, for which a real issuer would hardly send a check. U.S. Bank clears a credit below $1 to $0 instead, which takes money from the cardholder; the card year should not copy that without a source on the law of the state.

### Choice F. How is a refund taken back?

**F1. Not at all**, as in `refunds.md`. A merchant's duplicate stays with the cardholder.
**F2. By a record** addressed to the refund's own slot, with the amount and a reason. It needs no new slot.
**F3. By an ordinary clearing under a new number.** It would look like a purchase: it would count as one on the statement, and as one that no approval covers.

*Recommended:* F2. A take-back is accepted when all of these hold, and is otherwise refused as a whole and marked on the refund's slot, with nothing moved:

- it names the whole amount of the refund;
- its reason is one of three: wrong data, duplicate, transposition;
- it is received no later than the day after the refund's `credited_day`, which is day zero.

**The issuer's agreement** is not modelled as a message. The issuer agrees whenever the three conditions hold. That is a house rule.

| What arrives | What happens |
|---|---|
| The same take-back again | Nothing. Only the first one received for a refund is ever judged, so a corrected second one comes too late |
| A take-back before its refund | It is kept in the refund's slot. The refund is credited when it comes and taken back in the same step. The statement shows both |
| A take-back whose refund never comes | It stays in the slot, and nothing moves |
| One day too late, by one cent wrong, or without a valid reason | Refused, and the refund stays. The merchant has to settle it outside the network |
| Refund on one side of a cycle close, take-back on the other | Each stands on the statement of its own cycle |
| The refund number again, after the take-back | Nothing. The place is not freed |

A take-back is a debit and no purchase. It has a line of its own on the statement, raises the balance from its day, and is first asked for by the next statement. A refund that was taken back no longer counts when later refunds of the same purchase are compared with what was posted. Marks already set stay.

### Choice G. What does a take-back do to the last statement?

A refund of an old purchase gave relief: less had to be paid by the due day. When it is taken back, does the relief go too? Three rules:

**R1. The relief goes.** What stands at the end of the due day decides.
**R2. The relief stays** for that statement.
**R3. The relief goes only if the take-back was received before the due day.** The cardholder then has at least the whole due day left to pay.

A statement of 100,000 with a minimum of 2,500, due on 24 March. A refund of 100,000 was credited by mistake. The fee is the lesser of 3,000 and the minimum.

| | Credited | Taken back | Paid by 24 March | R1 | R2 | R3 |
|---|---|---|---|---|---|---|
| T1 | 5 March | 6 March | nothing | fee 2,500, grace lost | no fee, grace kept | fee 2,500, grace lost |
| T2 | 22 March | 23 March | nothing | fee 2,500, grace lost | no fee, grace kept | fee 2,500, grace lost |
| T3 | 23 March | 24 March | nothing | fee 2,500, grace lost | no fee, grace kept | no fee, grace kept |
| T4 | 24 March | 25 March | nothing | no fee, grace kept | the same | the same |
| T5 | 5 March | 6 March | 2,500 | no fee, grace lost | no fee, grace kept | no fee, grace lost |
| T6 | 5 March | 6 March | 100,000 | no fee, grace kept | the same | the same |

R2 gives a month without a minimum and without interest for a mistake that lasted one day (T1, T5). R1 charges a cardholder who saw on the 23rd that nothing was due, and for whom that changed on the last day (T3). In none of the three is more asked for than the statement printed, so the 21 days between a statement and its due day are not cut short.

*Recommended:* R3. It needs no byte: the refund's slot has the day.

### Choice H. Who bears a payout made just before the take-back?

A payout and a take-back can cross only in a narrow case. The payout has to fall on the day the refund is credited, and the take-back on the day after. With `N = 5` the request must be older than the refund, or the payout an aged one. If the take-back is received on the payout day, it counts first and nothing goes wrong.

**H1. The cardholder owes the amount.** They have the money.
**H2. The issuer does not agree** to the take-back once a payout followed the refund. The merchant loses the money.
**H3. A refund cannot be paid out until its take-back period is over.** The payout leaves it out.

The balance is 0 before the refund unless the row says otherwise. The refund of 30,000 and the payout are on 6 March, the take-back on 7 March.

| | Case | H1 | H2 | H3 |
|---|---|---|---|---|
| K1 | as described | paid 30,000; owes 30,000 | paid 30,000; owes 0; the merchant is out 30,000 | paid nothing; owes 0 |
| K2 | 10,000 in credit before the refund | paid 40,000; owes 30,000 | paid 40,000; owes 0; the merchant is out 30,000 | paid 10,000; owes 0 |
| K3 | the refund was right, no take-back comes | paid 30,000 | paid 30,000 | paid nothing; the request has ended, 30,000 stay in credit |
| K4 | K1, and a purchase of 5,000 posts on 7 March | owes 35,000 | owes 5,000 | owes 5,000 |

*Recommended:* H1. In K1 and K2 the cardholder has lost nothing: the money is in their hands, and the next statement asks for it with at least 21 days to pay. H3 pays less than the credit balance, which the regulation does not provide for, and it does so for every honest refund (K3). H2 makes the merchant's loss depend on something the merchant cannot see. The weak point of H1 is a cardholder who has spent the money and now owes a debt from someone else's mistake. A specialist should judge that.

## 4. Recommended First Slice

One rules version, made of A3, B1, C2 with O1 for holds, D1, E1, F2, R3 and H1.

**Numbers.** Version 14 as planned; two record kinds, the next free ones when it lands. The two halves can be separated: the take-back needs only bytes of REFUND slots and one record kind.

**No change into it during a run.** The new slots change `slot_count`, so a run follows this version from its first record or not at all.

**Parameters**, all stated in the manifest:

| Parameter | Range | Default |
|---|---|---|
| `Q`, requests per account | 0 to 255 | 4 |
| `N`, days from request to payout | 0 to 7 | 5 |
| `k`, statements in credit before an aged payout | 0, or 2 to 255; 0 means none | 6 |

**Records.** `PAYOUT_REQUEST`, addressed to a request place, with the account. `primary_value` must be 1 to `MAX_AMOUNT` on every record so far; the design text says whether this kind carries 0 or a fixed 1. `REFUND_TAKE_BACK`, addressed to a REFUND slot, with the account, the amount and the reason.

**PAYOUT slot.** The offsets are a proposal for the design text. Whether a slot is for an asked or an aged payout follows from its place.

| Off | Field | Written |
|---|---|---|
| 0 | `legs`: bit 0, request received | at intake; 0 on an aged place |
| 4 | `request_s` | at intake |
| 48 | `state`: 1 paid, 2 ended with nothing to pay | at settlement, once |
| 50 | `cycle`: the statement on which it stands | at settlement, once |
| 52 | `day`: the closed day on which it was made | at settlement, once |
| 56 | `amount`, eight bytes: a credit can be larger than four hold | at settlement, once |

**REFUND slot, in addition.** At intake: bit 1 of `legs`, the reason at 1, the second of receipt at 20, the amount at 24. At settlement: `state` 2, taken back; a bit of `marks` for a refused take-back; the cycle at 51 and the day at 60.

**Settlement.** For each account: window close, approvals, payments, refunds, take-backs. Then for each closed day: the day's balance for interest, the due tests with the late fee, the asked payouts due by that day in ascending number, and the cycle close. The close posts interest, makes the aged payout, and writes the statement. Open-to-buy comes last.

**A payout never causes a fee or interest.** It takes a balance to 0 and never above. An account in credit has covered its last statement, so both of its tests pass. A payout lowers neither `cycle_payments` nor the relief of a refund, so they still pass afterwards. A take-back received later, before the due day, can bring the minimum back (R3). Interest counts a balance below 0 as 0, so paying it out changes no day.

**The statement** shows payouts and take-backs with date and amount, read from their slots. Its sum becomes: previous balance, plus purchases, fee, interest, take-backs and payouts, less payments and refunds. The regulation text read asks for no line of this kind; without it the statement does not add up.

**A kill between decision and payment.** The payout and the new balance are in one image, so an image has both or neither. After a restart from an image without them, the step runs again and decides the same. Whoever sends the money must follow two rules, which the design text has to state: pay only what stands in a committed image, and pay each slot number once.

**Generator.** Draws under concern numbers of their own, so nothing else moves. One in five statements that show a credit is answered by a request, 1 to 10 days after the cut. Of 1,000 refunds 5 are sent twice under two numbers, and 4 of those 5 are taken back, half on the same day and half on the next. All are the card year's own numbers. The generator counts requests and refuses a `Q` that is too small. In the set `year`, 225 of 1,000 accounts are in credit by more than $1 at some time, and account 75 is in credit for 186 days. That is long enough to contain six closes for any closing day, so this one account would bring an aged payout.

**Invariants that change or are added**

- V2 to V4 gain the payouts and the take-backs, as separate terms read from the slots.
- A paid slot has an amount above 0, a slot that ended without payment has 0, and neither changes again.
- At a clean barrier, a request has ended exactly when the day `R + N` is closed.
- An aged payout stands at place `floor(c / k)` exactly when statements `c − k + 1` to `c − 1` are in credit and the account was in credit at the close of `c`. Statement `c` then has a new balance of 0.
- At a barrier behind the step that made an asked payout, the account owes at most what that step charged after it.
- A refund is taken back exactly when its take-back was received and meets the three conditions.
- With the ingress: each accepted request number ends once.

One gap remains. An asked payout of the wrong amount can be seen in the table only behind its own step. After the next purchase the figures fit again. From then on only the comparison with the oracle finds it.

**What is given up**

- **Where the money goes, and whether it arrives.** No returned check, no tracing, no second attempt.
- Unclaimed money that would go to a state.
- A request for a part, a standing order, a request that is withdrawn.
- The proof of who asked.
- The network's clearing message for a take-back, and the issuer's refusal by its own judgment.
- A cardholder's objection to a take-back. That belongs to disputes.
- Closing an account with a credit. The card year closes none.

Returned payouts could be added later with one more record on the PAYOUT slot. The others need parties that the card year does not have.

### What the neighbours need

- **From refunds.** The REFUND bytes above left free, and the order: refunds are credited before take-backs and payouts. The sums over old and new parts leave out a refund that was taken back, except for the relief that R3 keeps.
- **From interest.** The aged payout stands between the posting of interest and the statement. A take-back raises the day's balance from its day on. In a cycle that is free of interest it counts with the new purchases, except where it has restored what is left of the last statement. The days on which the refund stood are not counted again.
- **From disputes.** A credit the issuer grants can put an account in credit and be paid out. If the issuer later takes it back, the same question as in choice H arises, and the answer should be the same. A refund that was taken back must no longer reduce a disputed amount.
- **From any area that changes the statement.** Two more lines, both read from slots.
- **From clearing positions, if they come.** A payout is not network money. A take-back undoes the position of its refund.
- **From stand-in, the request limit, tokens and approval kinds.** Nothing.

## 5. The Attack That Lands with It

This is the first money that leaves the issuer by its own decision, with no message that shows it. A request waits for days, over restarts. An aged payout depends on statements half a year old. Forgetting and repeating both cost money and break no other rule.

| Edge | Cases |
|---|---|
| Restart | killed with a request received and no step since; in the days while it waits; before and after the commit of the step that pays; the same at the close that makes an aged payout; with a take-back received and not applied |
| Repeat | the request again while it waits, after it was paid, after the restart; two numbers on one day; the take-back again |
| Order | a purchase in the payout's step and one step later; a take-back before its refund, in the same window, after |
| Amount | a credit of 1, 100 and 101 cents; a purchase of exactly the credit, one cent less, one cent more; a credit that needs more than four bytes |
| Time | the pay day on a closing day, a due day, the last day of the run and the day after it; `N` of 0 and 7; missing TICKs over the pay day |
| Count | in credit on `k − 1` and on `k` statements; one statement of exactly 0 in between; a dip between two statements; two aged payouts exactly `k` cycles apart; missing TICKs that close two cycles |
| Take-back | on day zero, on day one, on day two; one cent wrong; on the due day and the day before; on each side of a close; on the payout day and the day after |
| Places | the last request place, and the one behind it, for the last account of the table too |

**How it could pass while the feature is wrong**

1. **No image holds a waiting request.** If kills fall only where nothing waits, a pipeline that forgets requests survives. *Prevention:* a floor on compared barriers with a request waiting for more than one day, and a kill aimed there.
2. **Nothing ever comes between request and payout.** Then both columns of choice C agree. *Prevention:* floors for P2, P3 and P4.
3. **Aged payouts are too rare.** *Prevention:* a set with `k = 2`, with floors for S3, S4 and S5.
4. **The statement's sum is made to fit.** One program writes the payout and the balance. *Prevention:* the oracle works out the amount from its own balance, and the cases of this draft carry values worked by hand.

Planted defects to be caught: a request forgotten at a restart; a payout repeated after one; the amount fixed on the request day; the payout made before the step's postings; an aged payout after `k − 1` statements; a count that every debit restarts; the aged payout made after the statement is written; a payout counted as a purchase or taken off the payments; an amount cut to four bytes; a take-back accepted on day two; a take-back applied twice; relief kept in T1, or lost in T3.

## 6. Questions for Julian and the Specialist

Each can be answered yes or no. *Reversing later* says what a change costs once the version is built.

1. **Does each payout get a numbered record of its own in the table, instead of being worked out from the statement?** Recommended: yes.
   *Rests on:* case X5, where a lost payment would pass as a payout. *Reversing later:* expensive, the table's layout changes.
2. **When a cardholder asks for their credit and a purchase posts before the money is sent, does the issuer send only what is then left?** Recommended: yes.
   *Rests on:* comment 11(a)-2, and one bank's help page. *Reversing later:* cheap; amounts change.
3. **Is the credit paid out in full even when approved purchases have not been charged yet, although the account can then end up over its limit?** Recommended: yes.
   *Rests on:* the wording of the regulation, which speaks of the balance and of debits. No source names holds. *Reversing later:* cheap; amounts change.
4. **May the issuer take five calendar days to pay after a request?** Recommended: yes.
   *Rests on:* the limit of seven business days. The five is a house number, chosen so that things can happen in between. *Reversing later:* cheap, a parameter.
5. **Is the six-month rule applied by counting statements: a payout when six in a row end in credit?** Recommended: yes. It pays after five to six months and never later.
   *Rests on:* comment 11(a)-1, which allows paying early, and one bank that counts three statements. *Reversing later:* moderate; a count in days needs bytes on the account.
6. **Does that payout include money that came in only recently?** Recommended: yes, the whole credit is paid.
   *Rests on:* the same comment. *Reversing later:* expensive; it would need a history of the balance.
7. **Is a credit of any size paid out, even one cent?** Recommended: yes.
   *Rests on:* the strict reading of 1026.11(a), case L3. Practice differs: one bank sends nothing below $1. *Reversing later:* cheap, one comparison.
8. **Is a request accepted without proof of who sent it, given that it can only send the money to the cardholder as the issuer knows them?** Recommended: yes.
   *Rests on:* a house rule. *Reversing later:* moderate; the record needs another field.
9. **Does a request end when there is nothing to pay on its pay day, instead of waiting for a later credit?** Recommended: yes.
   *Rests on:* comment 11(a)(2)-1: standing orders need not be honoured. *Reversing later:* cheap.
10. **Can a merchant take back a refund sent by mistake, whole and only until the day after it was credited?** Recommended: yes.
    *Rests on:* rules 2.11.1 and 2.13 of the network's manual. *Reversing later:* moderate.
11. **Does the issuer always agree when the take-back is in time, whole and gives a valid reason?** Recommended: yes.
    *Rests on:* a house rule. The manual requires the issuer's agreement and does not say when to give it. *Reversing later:* cheap.
12. **A refund had lowered what the last statement asks for, and is taken back before the due day. Must the cardholder pay the original minimum after all?** Recommended: yes.
    *Rests on:* no source. Otherwise a mistake of one day gives a month without a minimum and without interest. *Reversing later:* cheap in bytes; fees and interest change.
13. **If that take-back arrives on the due day itself, is the cardholder spared the late fee and the interest?** Recommended: yes.
    *Rests on:* no source; a cardholder should have at least one full day. *Reversing later:* as 12.
14. **A mistaken refund was already paid out to the cardholder and is then taken back. Does the cardholder owe the amount?** Recommended: yes, and the next statement asks for it.
    *Rests on:* no source. The cardholder has the money; the alternatives charge the merchant or hold back honest refunds. *Reversing later:* cheap in bytes; balances change.
15. **Does a payout count as done once the issuer has decided it, with no returned checks and no search for the cardholder?** Recommended: yes, as a stated gap.
    *Rests on:* the world has no bank and no mail. The regulation's good-faith effort includes tracing. *Reversing later:* moderate, one more record.

**For the specialist first:** 14, 3 and 12, which decide money and have no source, then 5 and 7.
