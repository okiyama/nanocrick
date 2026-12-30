---
node: card-year
---

# Decision: Paying Out a Credit Balance, and Taking Back a Refund

**Status: draft for decision. Nothing described here is built, and no option is chosen until Julian chooses it.**

## 1. Context

An account can owe less than nothing. The cardholder paid too much, or a merchant refunded a purchase that was already paid. The issuer then owes the cardholder money, and the card year carries it for ever: nothing pays it out. Regulation Z asks for a payment on request, and for an effort to pay what has stood for more than six months. This draft adds both.

It adds one thing more, because the two meet. A merchant can send a refund by mistake, and `refunds.md` has no way to take it back. If its money has been paid out by then, or spent, somebody has to bear it.

Words are used as the leaves define them: *leg*, *intake*, *window*, *settlement step*, *hold*, *due test* and *current cycle* in `../rules/rules-design.md` §1.1, *barrier* in its §7. *Refund*, *old part*, *new part* and *what is left of a statement* are those of `refunds.md` §1. More are used here:

| Word | Meaning |
|---|---|
| Credit, in credit | The account's posted balance is below 0. The credit is that amount without its sign |
| Payout | Money the issuer sends to the cardholder because the account is in credit. The regulation calls it a refund; here it never is |
| Asked payout | A payout the cardholder requested |
| Aged payout | A payout nobody requested, made because the credit has stood long enough |
| Take-back | The merchant's side withdraws a refund it sent by mistake. Not a reversal, which concerns an approval before it is cleared |
| Relief | What the old part of a refund does for the last statement: it lowers what must be paid by the due day |
| Day received | Of a request or a take-back: the day in which its settlement window ends, as for a payment (`../rules/rules-design.md` §6.5). The record's own timestamp is kept and decides nothing |
| Open-to-buy | Credit limit less posted balance less open holds (`../rules/rules-design.md` §4) |

Amounts are in cents unless a dollar sign stands before them.

**What published text says**

| Source | State | What it settles |
|---|---|---|
| 12 CFR 1026.11(a) | opened and read | When a credit balance above $1 is created, the issuer credits it, refunds "any part of the remaining credit balance" within seven business days of receiving a written request, and makes a good-faith effort to refund what has remained for more than six months, by cash, check, money order or credit to a deposit account. No further step is needed when the consumer cannot be traced |
| Comment 11(a)-1 | opened and read | The issuer may pay earlier than it must: at once, before any request, on an oral or electronic request, or by an effort made before the six months are over |
| Comment 11(a)-2 | opened and read | The amount is the credit at the time the refund has to be made. The issuer may take account of "intervening purchases or other debits to the consumer's account" that lower the credit, also when no statement shows them yet. It does not say whether an approved purchase that has not been charged is one |
| Comments 11(a)(2)-1, 11(a)(3)-1, -2 | opened and read | No standing order for payouts has to be honoured. The effort includes tracing by address or telephone. What becomes of money nobody can be found for, or of a credit of $1 or less, is a matter for other law |
| 15 U.S.C. 1666d | opened and read, edition of 2024 | The statute behind it: a refund "upon request" and a good-faith effort |
| 12 CFR 1026.5(b)(2)(i); comments 7(b)(1)-1, 7(b)(10)-1 | opened and read | A cycle that ends with a credit above $1 needs a statement, and the credit is shown as one |
| 12 CFR 1026.2(a)(6) | opened and read | A business day is a day on which the issuer's offices are open to the public for substantially all of its business |
| 12 CFR 1026.25(a); comment 25(a)-1 | opened and read | The issuer keeps evidence for two years, also that it handled the refunding of credit balances properly |
| Transaction Processing Rules (Mastercard), edition of 9 June 2026: 2.11.1, 2.13, 2.13.2, 3.14, 3.14.1 | read in their own text, for the refund passages | A cleared refund is reversed only to correct a documented clerical error (wrong data captured, a duplicate, a transposition), with the issuer's agreement, at most one calendar day after the refund was presented, with the day of presentment as day zero. Rule 2.13 has it reversed for the whole amount, or adjusted for less; 2.11.1 names adjustments with the single message system only. An issuer may hold refunded money back for a time where the circumstances or the account's history warrant it and the law allows (2.13.2). Nothing was found on credit balances, or on a refund whose money has already left the account |
| U.S. Bank, public help page on refund checks for a credit balance, read 30 December 2026 | opened and read. A help page, not a cardholder agreement | On request, by check to the address on file. The amount can change when transactions, interest or fees post before it is sent. Without a request, when a credit stands on three statements in a row, "even if there is transaction activity", from $1; a smaller credit is then set to $0. When a payment caused the credit, more research may be needed, with a check or a letter within 10 to 14 business days. A banker verifies the caller's details |
| CFPB, public page "What is a credit balance on my credit card bill?", last changed 21 May 2024 | opened and read | The cardholder may leave the credit for future charges or ask for a check. After more than six months the issuer will likely send one |
| A cardholder agreement of Nationwide Bank in the CFPB's collection, undated and probably old | the clause was read | The credit is set against future purchases, refunded within seven business days of a written request, and refunded after six months, from $1.00 |

The regulation's text is the eCFR issue of 2026-12-22 (`../card-year-design.md` §8).

No source read says what an open hold does to a payout, what restarts the six months, or who bears a payout made just before the refund behind it is taken back.

## 2. Criteria

G1, G2 and K1 to K6 of `refunds.md` §2 hold here: no engine change, earlier versions keep every byte, no money disappears, outcomes can be checked from the table, an attack lands with it, the thinnest complete slice, bounded state, room.

**Room.** What the areas planned before this one leave unused, and what the recommendation needs.

| | Unused | Needed |
|---|---|---|
| Record kinds | from 13 on, as far as earlier areas go | two: 14 `PAYOUT_REQUEST` and 15 `REFUND_TAKE_BACK` |
| Response codes; bytes and bits of STATEMENT, LEDGER, AUTH, APPROVAL, WORLD | few | none |
| REFUND bytes | `1..4`, `20..48`, `60..64`; also `51` if `credited_cycle` takes one byte | `1`, `20..28`, `51`, `60..64`; bit 1 of `legs`, one value of `state`, two bits of `marks` |
| Slot kinds | a new one changes `slot_count` | one |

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

The arithmetic holds: the difference is the sum of the cycle's payouts whenever everything else is right. As a record it fails. It has no date, no count and no kind, and it needs a field on LEDGER between cuts. Worst is X5. Today every statement has to add up, and that is the check that finds a lost cent. With the bit set, any gap explains itself. Restricting payouts to the cycle close, always down to exactly 0, does not save it: X5 is such a payout, and both the bit and the new balance of 0 agree with it.

**A2. Fields on LEDGER**, for the current cycle's sum, with the statement's bit. The eight free bytes are enough for one sum, and LEDGER is full afterwards. X6 is solved, X3 to X5 are not once the cycle has closed.

**A3. A slot of its own for each payout.** Costs a slot kind and memory. It needs no byte of any other slot, and the statement finds its payouts as it finds its refunds. X3 to X6 are all visible. The slot also gives the payout its number.

**A4. A record on the egress.** A payout is an output, so this is its natural place. Settlement cannot write one: a tick handler emits no records (`../engine/engine-design.md` §8, row 4). It would take an engine change, and fails G1.

*Recommended:* A3. A1 is refused on X5.

**The number of a payout** is the run's tag (`RUN_TAG`) and the slot number together. Whoever sends the money recognises a repeat by it, and the claim that nothing is paid twice rests on it. The slot number alone does not do: the next run has the same slots, and its payouts would be taken for repeats.

### Choice B. How does a cardholder ask, and how often?

A request names the account and carries nothing else. Whether it was written, oral or electronic makes no difference: the regulation's duty begins with a written one, and paying on any is allowed. What the record leaves out is deliberate:

- **No amount.** The whole credit is asked for.
- **No destination.** The money goes to the cardholder as the issuer knows them. A forged request can therefore send it nowhere else. A request that could name an address or an account would turn a forged record into theft, and would need a proof of identity that the card year does not have.

A forged request can still do harm in another way, by using up what a real one needs. So the question is what a request takes.

**B1. No requests.** Only aged payouts exist. 1026.11(a)(2) is unmet, and nothing is ever pending.
**B2. `Q` numbered places for each account**, each used once.
**B3. B2, and a place is free again when its request ended with nothing to pay.**
**B4. One request waits at a time.** Each account has one request place. While a request waits there, another one changes nothing. When it has ended, paid or not, the place is empty.
**B5. B2, and the generator refuses a `Q` that its stream would exceed**, as it does for approvals.

`Q` is 4 where it matters. An account that owes money gets idle or forged requests; later it is in credit by 50,000 and the cardholder asks.

| | Case | B2 | B3 | B4 | B5 |
|---|---|---|---|---|---|
| Q1 | four idle requests in January, the real one on 10 May | dead letter; the aged payout comes between October and November | paid after 5 days | paid after 5 days | as B2: a hostile stream does not come from the generator |
| Q2 | four real payouts since January, the fifth request on 10 May | dead letter | dead letter | paid after 5 days | the generator would have asked for a larger `Q` |
| Q3 | the copy of a request comes after it ended with nothing to pay | nothing | a new request; pays a credit that arose since | the same as B3 | nothing |
| Q4 | a forged request on 9 May, the real one on 10 May | both are kept; paid by the first | the same | the real one changes nothing; the forged one pays, a day earlier than the real one would | as B2 |
| Q5 | an idle request on 1 March; the cardholder asks on 5 March, before the payment of 7 March that puts the account in credit | the second pays on 10 March | the same | nothing: the first ended on 6 March | as B2 |

*Recommended:* B4. No number of requests uses anything up. Q3 looks like a repeat with an effect. It is harmless: the issuer may pay a credit at any time without being asked (comment 11(a)-1), and a payout is never more than the credit that is there. A request that is swallowed while another one waits loses nothing either, as long as the credit exists when it is made: the one that waits pays sooner. **What stays given up** is Q5, a request made before there is anything to ask for; the cardholder has to ask again.

**Places for payouts.** Under B4 no bound has to be guessed. A request received on day `R` ends on day `R + N` (choice C), and the next can be received on the day after at the earliest. So two asked payouts are at least `N + 1` days apart, and the one made for day `d` of the run stands at place `floor(d / (N + 1))`. Two aged payouts are at least `k` cycles apart (choice D), and the one of cycle `c` stands at place `floor(c / k)`. For a year of 366 days and 12 cycles, with `N = 5` and `k = 6`, that is one request place, 61 asked and 2 aged places: 64 slots, 4,096 bytes for each account in each image. The set `year` has 2,048 approval slots for each account, so this adds about 3%. No payout can lack a place, and settlement never has to drop one.

| What arrives | What happens |
|---|---|
| A request while one waits, repeated or new, before or after a restart | Nothing |
| A request while nothing is in credit | It waits like any other, and ends on its pay day. It does not wait longer: that would be a standing order |
| A request for an account that is not open | Waits, and ends with nothing to pay |
| A request whose pay day lies after the last day of the run | Still waits in the final table. The run ends before its answer |

### Choice C. When is an asked payout made, and how much?

**When.** The regulation counts seven business days. Seven calendar days always contain at most seven business days, whatever the holidays, so a limit in calendar days needs no list of holidays and can never be late by the rule.

**C1. In the step that ends the request's window.** Allowed, and simple. A request is then never pending beyond one step, and nothing can come between it and the payout.
**C2. A fixed number `N` of days later**, `0 ..= 6`, a run parameter. The payout is made by the step that closes day `R + N`, where `R` is the day received. `N = 0` is C1.

*Recommended:* C2 with `N = 5` as the default, a house number. Requests then wait across restarts and cycle closes. With 6 the step that pays stands at the end of the sixth day after receipt; 7 would put the decision at the very end of the limit and the sending behind it. When TICKs are missing, a payout can be later than the regulation allows; the step that comes makes it.

**The day received has to be stored.** Only the step that ends the request's window knows it, and the payout comes days later. That step writes `R` into the request place and nothing changes it until the request ends. With a TICK every hour and `N = 5`:

| Stamp on the request | Where it stands in the stream | Day received | Paid by the step that closes |
|---|---|---|---|
| 3 March 23:50 | before the TICK of 4 March 00:00 | 3 March | 8 March |
| 3 March 23:50 | after that TICK | 4 March | 9 March |
| 31 December 12:00 | on 3 March | 3 March | 8 March |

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

**Open holds.** An approved purchase that has not been posted has not changed the balance. Three rules:

**O1. Pay the credit in full.**
**O2. Pay the credit less all open holds.**
**O3. Pay as long as the open-to-buy stays at 0 or above.** Open holds are first set against the unused credit limit, and only what goes beyond it is kept back.

The payout under O3 is the lesser of the credit and the open-to-buy, and never below 0. The limit is 100,000 in every row.

| | Credit, open holds on the pay day | What follows | O1 | O2 | O3 |
|---|---|---|---|---|---|
| V1 | 5,000,000; 5,000,000 | the holds clear | pays 5,000,000, then **owes 5,000,000** | pays 0, owes 0 | pays 100,000, then owes 100,000 |
| V2 | 50,000; 20,000 | the hold clears | pays 50,000, owes 20,000 | pays 30,000, owes 0 | pays 50,000, owes 20,000 |
| V3 | 50,000; 140,000 | the hold **expires** unused | pays 50,000 | pays 0; 50,000 stay in credit | pays 10,000; 40,000 stay in credit |
| V4 | 50,000; 120,000 | it clears for 130,000, **above the hold** | pays 50,000, owes 130,000 | pays 0, owes 80,000 | pays 30,000, owes 110,000 |
| V5 | 50,000; 140,000 | a **part** of 60,000 clears, 80,000 stay on hold | pays 50,000, owes 60,000, 140,000 with the hold | pays 0, owes 10,000, 90,000 with the hold | pays 10,000, owes 20,000, 100,000 with the hold |
| V6 | 50,000; none when the request comes, 120,000 **approved between request and pay day** | the hold clears | pays 50,000, owes 120,000 | pays 0, owes 70,000 | pays 30,000, owes 100,000 |
| V7 | 50,000; 100,000 | the hold clears | pays 50,000, owes 100,000 | pays 0, owes 50,000 | pays 50,000, owes 100,000 |

V1 is the case that decides. A credit raises the open-to-buy without limit. Someone pays in 5,000,000, asks for it back, buys for 5,000,000 while the request waits, receives the money, and lets the purchases clear. Under O1 the issuer has lent fifty times the credit limit. Under O3 a payout never takes an account over its limit. In V4 the account ends 10,000 over it because the merchant charged more than was approved, and that is so with any purchase.

*Recommended:* O3. O2 keeps back money although the account could owe that much anyway (V2, V7).

**A stated departure.** 1026.11(a)(2) asks for "any part of the remaining credit balance", and comment 11(a)-2 lets the issuer count intervening purchases and other debits "to the consumer's account" that lower the credit. An approved purchase is a purchase in everyday words, but it is not yet a debit to the account and has not lowered the credit. The text does not plainly allow the issuer to keep money back for it. O3 does so only where the open holds are larger than the credit limit.

What is kept back stays in credit. The request has ended, and the payout carries a mark that something was held back. When the open-to-buy is 0 or less, nothing is paid, and the request ends without a payout. The cardholder can ask again; otherwise the aged payout pays it.

### Choice D. When has a credit stood for six months?

The regulation speaks of a part of the credit "remaining in the account for more than six months". An account moves in that time. Five readings:

**D1. Count statements.** At a cycle close, when the closing cycle and the `k − 1` statements before it all end in credit, the whole credit is paid. `k` is a run parameter, 6 by default. It needs no byte, because the statements are there and never change.
**D2. D1 with `k = 3`**, the published practice of U.S. Bank.
**D3. Note the day on which the account went into credit**, on LEDGER, and pay everything on the first day after six calendar months. The day is cleared when the credit is gone.
**D4. Pay only what was there all the time**, the lowest credit of the last six months. The strictest reading. It needs a history of the balance that no slot has room for.
**D5. Note the day, and start again at every debit.** The simplest to explain.

The account's cycle closes on the 1st of each month. No one asks for a payout.

| | What happens | D1, six statements | D2, three statements | D3, by the day | D4, lowest credit | D5, any debit restarts |
|---|---|---|---|---|---|---|
| S1 | in credit by 10,000 from 10 January | 1 July: 10,000 | 1 April: 10,000 | 11 July: 10,000 | 11 July: 10,000 | 11 July: 10,000 |
| S2 | S1, and a purchase of 4,000 on 15 June | 1 July: 6,000 | 1 April: 10,000; owes 4,000 in June | 11 July: 6,000 | 11 July: 6,000 | 16 December: 6,000 |
| S3 | S1, and 5,000 more paid in on 20 May | 1 July: 15,000 | 1 April: 10,000; 1 August: 5,000 | 11 July: 15,000 | 11 July: 10,000; 21 November: 5,000 | 11 July: 15,000 |
| S4 | S1; a purchase of 10,000 on 12 March; 8,000 paid in on 18 March | 1 July: 8,000 | 1 April: 8,000 | 19 September: 8,000 | 19 September: 8,000 | 19 September: 8,000 |
| S5 | in credit by 100,000 from 10 January; a purchase of 1,000 on the 5th of each month from February | 1 July: 95,000 | 1 April: 98,000 | 11 July: 94,000 | 11 July: 94,000 | never, while the purchases go on |
| S6 | S1, and no TICK from 30 May to 2 July | the step of 3 July closes both cycles: 10,000 | as S1 | as S1 | as S1 | as S1 |

- **D5 breaks the rule.** S5 is an ordinary cardholder with a subscription, and the money never leaves.
- **D1 is never late**, unless TICKs are missing. For every start day of 2028 and every closing day from 1 to 28, the sixth close falls 152 to 184 days after the start, both days counted, and never after the day six calendar months on. With `k = 7` it is 182 to 215 days, which can be too late, and with `k = 5` it is 121 to 153.
- **D1 is sometimes early.** In S4 it does not see that the credit was gone for six days between two statements, and pays money that is 15 weeks old. In S3 it also pays money that came in six weeks ago. Comment 11(a)-1 allows both.
- **What restarts the count** in D1 is one thing: a statement that shows no credit. After a payout at a close that statement shows 0.

**Open holds at an aged payout.** The case V1 works here too, for someone who waits six months. O3 would leave a rest, and the rest would be due again at the next close, where its place is taken. So an aged payout is **made in full or not at all**: when paying the whole credit would take the open-to-buy below 0, nothing is paid, and the next close tries again. A credit of 5,000,000 with holds of 5,000,000 at the sixth close is not paid; if the holds have cleared by the seventh, there is no credit left. This keeps two things that the places rest on: an aged payout always ends at 0, and the next is at least `k` cycles away. It can be later than six months, by one cycle for each close at which the holds are larger than the limit. That is the same departure as O3.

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

*Recommended:* F2.

**How it names its refund.** The record is addressed to the refund's own slot, which is the account and the number of the refund. It repeats the refund's whole amount and gives a reason. It cannot mean any other refund, and one that names a wrong amount moves nothing.

**When it is accepted.** The step that ends its window judges it once. All of these must hold:

1. the refund has been received, at the latest in the same window;
2. the amount is that of the refund;
3. the reason is wrong data, a duplicate, or a transposition;
4. the day received is the refund's `credited_day` or the day after it;
5. no payout has been made from the account since the refund was credited (choice H);
6. the open-to-buy is at 0 or above afterwards (choice H).

Otherwise it is refused as a whole, a mark on the refund's slot says so, and no money moves. The merchant's side has to settle the matter outside the network.

**Which day is "received".** The day of the settlement window, for the take-back as for the refund. A stamp cannot decide: it says when a message was made, and nothing can check it. A refund of 30,000 is credited on 6 March, and TICKs come every hour:

| Stamp on the take-back | Where it stands in the stream | Day received | Result |
|---|---|---|---|
| 7 March 23:50 | before the TICK of 8 March 00:00 | 7 March | accepted |
| 7 March 23:50 | after that TICK | 8 March | refused, one day late |
| 8 March 00:10 | before that TICK, out of order | 7 March | accepted |
| 7 March 12:00 | on 20 June | 20 June | refused |

The manual counts from the day of presentment. Taking `credited_day` for it is a house choice; the two are one day here, because a refund is credited in the step that ends its window.

**The issuer's agreement** is not a message. The issuer agrees exactly when conditions 1 to 6 hold. That is a house rule; the manual requires the agreement and leaves open when to give it.

| What arrives | What happens |
|---|---|
| An accepted take-back again | Nothing |
| A second one in the window of the first | Nothing: the first is judged |
| Another one after a refusal | It is judged like a first one. So a wrong amount can be corrected, if the day is not over |
| A take-back whose refund has not come when its own window ends | Refused and marked. The refund is credited whenever it comes. A take-back for place 7 sent by mistake on 2 February therefore does nothing to the honest refund 7 of 20 May |
| A take-back and its refund in one window, in either order | The refund is credited and taken back in one step. The statement shows both |
| Refund on one side of a cycle close, take-back on the other | Each stands on the statement of its own cycle |
| The refund number again, after the take-back | Nothing. The place is not freed |

The price of refusing an early one: when the two messages change places across a window, the merchant has to send the take-back again. A copy of the early one that comes within the day after the refund is accepted, because nothing tells it from a new one.

A take-back is a debit and no purchase. It has a line of its own on the statement, raises the balance from its day, and is first asked for by the next statement. A refund that was taken back no longer counts when later refunds of the same purchase are compared with what was posted. Refunds credited before it keep their old and new parts: of two refunds of one new purchase, the first is new and the second old, and when the first is taken back, the second stays old and goes on lowering the last statement. That favours the cardholder.

### Choice G. What does a take-back do to the last statement?

A refund of an old purchase gave relief: less had to be paid by the due day. When it is taken back, does the relief go too? Three rules:

**R1. The relief goes.** What stands at the end of the due day decides.
**R2. The relief stays** for that statement.
**R3. The relief goes only if the take-back was received before the due day.**

Two tests ask about it, and they need not follow the same rule. The test of the minimum decides the late fee and the past-due mark. The test of the full balance decides grace, and with it interest.

A statement of 100,000 with a minimum of 2,500, cut on 1 March and due on 24 March. A refund of 100,000 was credited by mistake. The fee is the lesser of 3,000 and what is required.

| | Credited | Taken back | Paid by 24 March | R1 for both | R2 for both | R3 for both | R2 for the minimum, R3 for grace |
|---|---|---|---|---|---|---|---|
| T1 | 5 March | 6 March | nothing | fee 2,500, grace lost | no fee, grace kept | fee 2,500, grace lost | no fee, grace lost |
| T2 | 22 March | 23 March | nothing | fee 2,500, grace lost | no fee, grace kept | fee 2,500, grace lost | no fee, grace lost |
| T3 | 23 March | 24 March | nothing | fee 2,500, grace lost | no fee, grace kept | no fee, grace kept | no fee, grace kept |
| T4 | 24 March | 25 March | nothing | no fee, grace kept | the same | the same | the same |
| T5 | 5 March | 6 March | 2,500 | no fee, grace lost | no fee, grace kept | no fee, grace lost | no fee, grace lost |
| T6 | 5 March | 6 March | 100,000 | no fee, grace kept | the same | the same | the same |

And a cardholder who pays all that is left. A statement of 10,000, minimum 2,500, the same days. A refund of 8,000 leaves 2,000, and 2,000 are required.

| | What happens | R3 for both | R2 for the minimum, R3 for grace |
|---|---|---|---|
| M1 | refund and a payment of 2,000 on 22 March, take-back on 23 March | **fee 2,500, past due**, grace lost | no fee, not past due, grace lost |
| M2 | the same, take-back on the due day, 24 March | no fee, grace kept | the same |
| M3 | refund and payment on 24 March, take-back on 25 March, after the test | no fee, grace kept | the same |
| M4 | refund on the closing day, 1 March: the statement asks for 2,000. Take-back on 2 March; 2,000 paid on 20 March | no fee, grace kept; the 8,000 stand on the statement of 1 April | the same |
| M5 | M1, seen at the close of 1 April | the statement carries the mark and the fee | no mark; the 8,000 are asked for, with a minimum of their own due on 24 April |
| M6 | no TICK from 23 to 26 March: refund, payment and take-back fall in one window, received 26 March, and that step makes the test of 24 March | no fee, grace kept | the same |
| M7 | M1 with a payment of 1,999 | fee 2,500, past due, grace lost | fee 2,000, past due, grace lost: one cent of what was left is missing |

*Recommended:* **the relief stays for the minimum (R2) and goes for grace by R3.** Under R2 the amount required by a statement can only fall after the cut: the minimum is fixed, and the sum of the old parts only grows. So whoever has once paid all that was required is safe, whatever is taken back later, on whichever side of the due day or the close. The cost is T1: a mistake of one day saves the cardholder that month's minimum. The debt stays and bears interest, because grace follows R3. M1 loses grace too, although all that was left had been paid; the cardholder owes 8,000 that no payment covered, and has at least the whole due day to pay it.

Neither rule needs a byte: the refund's slot has the days.

**What every rule allows.** In T4 the refund comes on the due day and goes the day after. A merchant and a cardholder who work together can repeat that each month: no minimum, no fee, no interest. It costs the merchant the money for a day, needs a refund place each time, and stays within the credit limit.

### Choice H. Who bears a take-back when the money is gone?

A refund can leave the account in two ways before it is taken back: by a payout, or by purchases it made room for. Four rules:

**H1. The cardholder owes the amount**, whatever it is.
**H2. The issuer does not agree when a payout has followed the refund.** The merchant's side bears it.
**H3. A payout leaves out refunds whose take-back period is still open.**
**H4. The issuer does not agree when the account would end over its credit limit**, that is with an open-to-buy below 0.

The limit is 100,000 and the balance 0 before the refund, unless the row says otherwise. Refund and payout are on 6 March, the take-back on 7 March. With a TICK at midnight, a payout for the day of the take-back is made after it and cannot collide.

| | Case | H1 | H2 | H3 | H4 | H2 and H4 |
|---|---|---|---|---|---|---|
| K1 | refund of 30,000, paid out | owes 30,000 | refused: owes 0, the merchant is out 30,000 | paid nothing; owes 0 | owes 30,000 | refused: owes 0 |
| K2 | the same with 10,000 in credit before | paid 40,000; owes 30,000 | refused: owes 0 | paid 10,000; owes 0 | owes 30,000 | refused: owes 0 |
| K3 | the refund was right, no take-back comes | paid 30,000 | the same | paid nothing; has to ask again | paid 30,000 | the same |
| K4 | **refund of 5,000,000, paid out** | **owes 5,000,000** | refused: owes 0 | paid nothing; owes 0 | refused: owes 0 | refused: owes 0 |
| K5 | K4 four times | **owes 20,000,000** | owes 0 | owes 0 | owes 0 | owes 0 |
| K6 | **refund of 5,000,000, no payout; purchases of 5,000,000 are approved on it and clear** | **owes 5,000,000** | **owes 5,000,000** | **owes 5,000,000** | refused: owes 0 | refused: owes 0 |
| K7 | 100,000 owed before; an honest duplicate of 50,000; a purchase of 20,000 | owes 120,000 | owes 120,000 | owes 120,000 | refused: owes 70,000, the merchant is out 50,000 | the same |

**What the issuer can lose.** Under H1 a cardholder and a merchant who work together need one request and one day. The issuer pays out the refund, returns it to the merchant's side as well, and holds a claim on someone who can walk away. One record carries at most 99,999,999, and an account with 64 refund places can collect them all on one day: 6,399,999,936 for one account. Under H2 the same stream costs the issuer nothing: a refund that was followed by a payout stays, so the money paid out is money that came in.

H2 alone is not enough. In K6 no payout is made. The refund raises the open-to-buy, purchases use it, and the take-back leaves the debt. H4 closes that, and bounds every take-back by the credit limit. With H4 alone the remaining difference is who bears a payout within the limit (K1, K2): the cardholder, for the merchant's mistake.

*Recommended:* H2 and H4 together.

**What the manual says.** Under 2.11.1 a refund may be reversed in clearing only "upon agreement of the Issuer", within the one day. So the merchant's side has no right to the money even in time, and an issuer that refuses stays within the rule. After the day the rule offers no way back at all, and the error stays with the merchant's side. It does not say who bears an error *within* the day when the money has left. That it is the merchant's side is an inference from the condition of agreement, not a sentence in the manual.

**What this gives up.** An honest merchant with a real duplicate loses the money when a payout happened to be made that night (K1), or when the cardholder has used the room (K7), and cannot see either beforehand. An account that is over its limit for another reason keeps any mistaken refund. The manual's own remedy for such cases, a temporary hold on refunded money (2.13.2), is not used: it would keep back every honest refund (K3).

**How settlement knows.** A payout sets a mark on each refund of the account that is credited and not taken back. Comparing days would not do: after missing TICKs one step can credit a refund on the 8th and then make a payout that was due on the 6th.

## 4. Recommended First Slice

One rules version, made of A3, B4, C2 with O3, D1, E1, F2, R2 for the minimum with R3 for grace, and H2 with H4.

**Numbers.** Version 14 as planned, record kinds 14 and 15. The two halves can be separated: the take-back needs only bytes of REFUND slots and one record kind.

**No change into it during a run.** The new slots change `slot_count`, so a run follows this version from its first record or not at all.

**Parameters**, both stated in the manifest:

| Parameter | Range | Default |
|---|---|---|
| `N`, days from request to payout | 0 to 6 | 5 |
| `k`, statements in credit before an aged payout | 0, or 2 to 255; 0 means none | 6 |

**Records.** `PAYOUT_REQUEST`, addressed to the account's request place, with the account and a `primary_value` of 1 that means nothing (every data record must carry at least 1). `REFUND_TAKE_BACK`, addressed to a REFUND slot, with the account, the amount and the reason. Which slot a record may address is a check of the record alone; everything else is judged by the step.

**PAYOUT slots.** Per account: the request place, then the asked places, then the aged places. The offsets are a proposal for the design text.

| Off | Request place | Written |
|---|---|---|
| 0 | `legs`: bit 0, a request is there | set at intake, cleared by the step that ends it |
| 4 | `request_s`, the record's stamp | at intake; cleared with `legs` |
| 48 | `state`: 1 waiting | by the step that ends the request's window; cleared at the end |
| 52 | `received_day` | with `state` |
| 56 | `ended`: how many requests have ended | at each end, one more |

| Off | Asked or aged place | Written |
|---|---|---|
| 48 | `state`: 1 paid | once, by the step that pays |
| 49 | `marks`: bit 0, a part was held back | with it |
| 50 | `cycle`: the statement on which it stands | with it |
| 52 | `day`: the closed day it was made for | with it |
| 56 | `amount`, eight bytes: a credit can be larger than four hold | with it |

A request that ends without a payout leaves only the count. That count makes a forgotten request visible.

**REFUND slot, in addition.** At intake: bit 1 of `legs`, the reason at 1, the stamp at 20, the amount at 24. At settlement: `state` 2, taken back; the cycle at 51 and the day received at 60; two bits of `marks`, `TAKE_BACK_REFUSED` and `PAID_SINCE`. These two can be set after the refund was credited, unlike the marks of `refunds.md`. A refusal clears bit 1 of `legs`, so that another take-back can be received.

**Settlement.** For each account: window close, approvals, payments, refunds, take-backs in ascending number. Then for each closed day: the day's balance for interest, the due tests with the late fee, the asked payout due on that day, and the cycle close. The close posts interest, makes the aged payout, and writes the statement. Open-to-buy is worked out where a rule asks for it, from limit, balance and holds as they then stand, and written last.

**A payout never causes a fee or interest.** It takes a balance to 0 at most. An account in credit has covered its last statement, so both of its tests pass. A payout lowers neither `cycle_payments` nor the relief of a refund, so they still pass afterwards, and no refund from before a payout can be taken back. Interest counts a balance below 0 as 0, so paying it out changes no day.

**The statement** shows payouts and take-backs with date and amount, read from their slots. Its sum becomes: previous balance, plus purchases, fee, interest, take-backs and payouts, less payments and refunds. The regulation text read asks for no line of this kind; without it the statement does not add up.

**A kill between decision and payment.** The payout and the new balance are in one image, so an image has both or neither. After a restart from an image without them, the step runs again and decides the same. Whoever sends the money must follow two rules, which the design text has to state: pay only what stands in a committed image, and pay each number, tag and slot, once.

**Generator.** Draws under concern numbers of their own, so nothing else moves. One in five statements that show a credit is answered by a request, 1 to 10 days after the cut. Of 1,000 refunds 5 are sent twice under two numbers, and 4 of those 5 are taken back, half on the same day and half on the next. All are the card year's own numbers. In the set `year`, 225 of 1,000 accounts are in credit by more than $1 at some time, and account 75 is in credit for 186 days. That is long enough to contain six closes for any closing day, so this one account would bring an aged payout.

**Invariants that change or are added**

- V2 to V4 gain the payouts and the take-backs, as separate terms read from the slots.
- A paid slot has an amount above 0 and never changes. An asked place `i` holds a payout of a day `d` with `floor(d / (N + 1)) = i`.
- At a clean barrier, a waiting request has `received_day + N` after the last closed day.
- An aged payout stands at place `floor(c / k)` only when statements `c − k + 1` to `c − 1` are in credit. Statement `c` then has a new balance of 0. Where `k` statements in a row are in credit, the holds were too large at each close from the last of them on; that can be judged only at the barrier behind the close.
- At a barrier behind the step that made an asked payout, the account owes **exactly** what that step charged after it when nothing was held back, and otherwise its open-to-buy is 0 less those charges.
- A refund that was taken back has a `taken_back_day` equal to `credited_day` or the day after it, and does not carry `PAID_SINCE`.
- At a barrier behind a step with a payout, and no late fee or interest charged by that step, the open-to-buy is not below 0. The same holds for a step with an accepted take-back.
- With the ingress: the count of ended requests is that of the requests that found an empty place and whose pay day is closed.

One gap remains. An asked payout of the wrong amount can be seen in the table only behind its own step. After the next purchase the figures fit again. From then on only the comparison with the oracle finds it.

**What is given up**

- **Money held back for open purchases beyond the limit** is not paid within seven business days, and an aged payout can wait beyond six months for the same reason. The regulation does not plainly allow either.
- **A purchase charged after its hold has ended.** An earlier version posts it in full, also over the limit. A credit of 5,000,000, purchases of 5,000,000 approved on it, no clearing for seven days, a payout of 5,000,000, and then the clearing: the account owes 5,000,000. O3 sees no hold any more. The same stream without a payout can spend the room twice, so the hole is in the late clearing and has to be closed there.
- **The merchant's money** when a take-back in time is refused (choice H).
- **A minimum payment for one month** after a mistaken refund (T1), and free credit for a cardholder and a merchant who work together (T4).
- A request made before there is a credit, while an earlier one waits (Q5).
- **Where the money goes, and whether it arrives.** No returned check, no second attempt.
- Tracing a cardholder who cannot be found, and unclaimed money that would go to a state.
- A request for a part, a standing order, a request that is withdrawn.
- The proof of who asked, and of which merchant sent a take-back.
- A notice to the cardholder that a refund was taken back or a part held back. The next statement shows it.
- A take-back for a part of the amount, and the network's clearing message for one.
- A cardholder's objection to a take-back. That belongs to disputes.
- Closing an account with a credit. The card year closes none.

Returned payouts could be added later with one more record on the PAYOUT slot. Tracing and unclaimed money need parties that the card year does not have.

### What the neighbours need

- **From refunds.** The REFUND bytes above, and the order: refunds are credited before take-backs and payouts. Two sums of old parts: the one for the minimum includes refunds that were taken back, the one for grace leaves out those taken back on a day before the due day. A new part that is taken back is free again for refunds credited later.
- **From payments completed**, which lands right after this area. A payment can be returned by the cardholder's bank days after it was credited. If the credit it made has been paid out by then, the issuer has paid with money it never got: a payment of 5,000,000, a payout of 5,000,000, the return. Unlike a take-back, a return cannot be refused. This area cannot see it coming and needs from that one: the day and amount of each payment that can still be returned, and a decision whether a payout leaves such money out and for how long. That would be one more term beside the open holds in the amount of a payout. The seven business days bound any such wait. The one bank page read says that a credit caused by a payment may need research, with an answer within 10 to 14 business days.
- **From interest.** The aged payout stands between the posting of interest and the statement. A take-back raises the day's balance from the day received on. When grace is lost, the unpaid part of the old statement is charged for every day from the cut to the due day. For a refund that was taken back that is too much by its old part for the days on which it stood, at most one. In T1 at 24%, cut on 1 March: 24 days of 100,000 are 2,400,000 cent-days and 1,578 cents; without the one day 2,300,000 and 1,512. The interest text has to subtract that amount there.
- **From disputes.** A credit the issuer grants can put an account in credit and be paid out. If the issuer later takes it back, the question of choice H arises between issuer and cardholder, with no merchant to bear it. A refund that was taken back must no longer reduce a disputed amount.
- **From the area that treats late clearings.** The hole named above.
- **From the card year's engine leaf.** Received take-backs have to be noted among the addressed slots, which cover approvals only today. Each closed day reads one request place for each account. A payout visits the account's refunds. None of this touches the engine.
- **From any area that changes the statement.** Two more lines, both read from slots.
- **From clearing positions, if they come.** A payout is not network money. A take-back undoes the position of its refund.
- **From stand-in, the request limit, tokens and approval kinds.** Nothing.

## 5. The Attack That Lands with It

This is the first money that leaves the issuer by its own decision, with no message that shows it. A request waits for days, over restarts. An aged payout depends on statements half a year old. Forgetting and repeating both cost money and break no other rule.

| Edge | Cases |
|---|---|
| Restart | killed with a request received and no step since; in the days while it waits; before and after the commit of the step that pays; the same at the close that makes an aged payout; with a take-back received and not judged |
| Repeat | the request again while it waits, after it ended, after the restart; an accepted take-back again; a refused one again |
| Order | a purchase in the payout's step and one step later; a take-back a window before its refund, in the same window in either order, a window after |
| Midnight | a request and a take-back on each side of the TICK at 00:00, with stamps that say otherwise |
| Many requests | hundreds of idle ones before a real one; one every day |
| Amount | a credit of 1, 100 and 101 cents; a purchase of exactly the credit, one cent less, one cent more; a credit that needs more than four bytes |
| Holds | equal to the limit, one cent more, more than limit and credit together; V1 to V7; an aged payout postponed once and twice |
| Time | the pay day on a closing day, a due day, the last day of the run and the day after it; `N` of 0 and 6; missing TICKs over the pay day |
| Count | in credit on `k − 1` and on `k` statements; one statement of exactly 0 in between; a dip between two statements; two aged payouts exactly `k` cycles apart; missing TICKs that close two cycles |
| Take-back | on day zero, day one, day two; one cent wrong, then corrected; on the due day and the day before; on each side of a close; the day after a payout; one that ends exactly on the limit and one cent over it; K4 to K6, repeated |

**How it could pass while the feature is wrong**

1. **No image holds a waiting request.** If kills fall only where nothing waits, a pipeline that forgets requests survives. *Prevention:* a floor on compared barriers with a request waiting for more than one day, and a kill aimed there.
2. **Nothing ever comes between request and payout.** Then both columns of choice C agree, and O1 pays what O3 pays. *Prevention:* floors for P2, P3 and P4, and for payouts that hold something back.
3. **Aged payouts are too rare.** *Prevention:* a set with `k = 2`, with floors for S3, S4 and S5.
4. **The statement's sum is made to fit.** One program writes the payout and the balance. *Prevention:* the oracle works out the amount from its own balance, and the cases of this draft carry values worked by hand.
5. **Nobody plays the payer.** "Paid once" would then mean only that the tables agree. *Prevention:* a check that reads the paid slots of every committed image, before and after each kill, and demands that no number, tag and slot, ever appears with two amounts, and that each one seen before a restart is there again at the end.

Planted defects to be caught: a request forgotten at a restart; a payout repeated after one; the day received taken from the stamp; the amount fixed on the request day; the payout made before the step's postings; holds left out of the amount; an aged payout after `k − 1` statements; a count that every debit restarts; the aged payout made after the statement is written; a payout counted as a purchase or taken off the payments; an amount cut to four bytes; a take-back accepted on day two, before its refund, after a payout, or over the limit; a take-back applied twice; a fee in M1; grace kept in T1 or lost in T3.

## 6. Questions for Julian and the Specialist

Each can be answered yes or no. *Reversing later* says what a change costs once the version is built.

1. **Does each payout get a numbered record of its own in the table, instead of being worked out from the statement?** Recommended: yes.
   *Rests on:* case X5, where a lost payment would pass as a payout. *Reversing later:* expensive, the table's layout changes.
2. **When a cardholder asks for their credit and a purchase is charged before the money is sent, does the issuer send only what is then left?** Recommended: yes.
   *Rests on:* comment 11(a)-2, and one bank's help page. *Reversing later:* cheap; amounts change.
3. **When approved purchases that are not charged yet are larger than the credit limit, does the issuer keep back the part of the credit they still claim?** Recommended: yes, as a departure from the regulation's words.
   *Rests on:* case V1: without it someone with a limit of $1,000 can be made to owe $50,000. No source names holds. *Reversing later:* cheap; amounts change.
4. **If the same is true on the day of a payout nobody asked for, is it put off whole to the next cycle close?** Recommended: yes.
   *Rests on:* the same case. It can come later than six months. *Reversing later:* moderate; part payouts need more places.
5. **May the issuer take five calendar days to pay after a request?** Recommended: yes.
   *Rests on:* the limit of seven business days. The five is a house number. *Reversing later:* cheap, a parameter.
6. **Is the six-month rule applied by counting statements: a payout when six in a row end in credit?** Recommended: yes. It pays after five to six months.
   *Rests on:* comment 11(a)-1, which allows paying early, and one bank that counts three statements. *Reversing later:* moderate; a count in days needs bytes on the account.
7. **Does that payout include money that came in only recently?** Recommended: yes, the whole credit is paid.
   *Rests on:* the same comment. *Reversing later:* expensive; it would need a history of the balance.
8. **Is a credit of any size paid out, even one cent?** Recommended: yes.
   *Rests on:* the strict reading of 1026.11(a), case L3. Practice differs: one bank sends nothing below $1. *Reversing later:* cheap, one comparison.
9. **Is a request accepted without proof of who sent it, given that it can only send the money to the cardholder as the issuer knows them?** Recommended: yes.
   *Rests on:* a house rule. The one bank page read has a banker verify the caller. *Reversing later:* moderate; the record needs another field.
10. **While one request waits for its pay day, do further requests change nothing?** Recommended: yes. An account can never run out of requests.
    *Rests on:* the cases Q1 to Q5. *Reversing later:* expensive, the table's layout changes.
11. **Does a request end when there is nothing to pay on its pay day, instead of waiting for a later credit?** Recommended: yes.
    *Rests on:* comment 11(a)(2)-1: standing orders need not be honoured. *Reversing later:* cheap.
12. **Can a merchant take back a refund sent by mistake until the day after it was credited?** Recommended: yes.
    *Rests on:* rules 2.11.1 and 2.13 of the network's manual. Counting from the day of crediting is a house choice. *Reversing later:* moderate.
13. **Only the whole refund, never a part of it?** Recommended: yes.
    *Rests on:* rule 2.11.1, which names adjustments with the single message system only; rule 2.13 also speaks of adjusting for less. *Reversing later:* moderate.
14. **Does the issuer agree to every take-back that is in time, whole and gives a valid reason, except in the two cases below?** Recommended: yes.
    *Rests on:* a house rule. The manual requires the agreement and does not say when to give it. *Reversing later:* cheap.
15. **Does the issuer refuse a take-back when it has paid money out to the cardholder since the refund, so that the merchant's side bears its mistake?** Recommended: yes.
    *Rests on:* cases K1 to K5, and the issuer's right to refuse. That the merchant bears it is an inference from the manual. *Reversing later:* cheap in bytes; balances change.
16. **Does the issuer refuse a take-back that would put the account over its credit limit?** Recommended: yes.
    *Rests on:* case K6, where the refund was spent instead of paid out. No source names it. *Reversing later:* cheap; balances change.
17. **A refund had lowered the minimum payment of the last statement and is then taken back. Does the lower minimum stay, so that no late fee and no past-due mark follow?** Recommended: yes.
    *Rests on:* no source. Otherwise someone who had paid all that was left is marked past due (M1). *Reversing later:* cheap in bytes; fees and marks change.
18. **If it is taken back before the due day, must the original balance be paid after all to keep the interest-free period?** Recommended: yes.
    *Rests on:* no source. The money is owed, and no payment covered it. *Reversing later:* cheap in bytes; interest changes.
19. **If it is taken back on the due day itself, is the interest-free period kept?** Recommended: yes.
    *Rests on:* no source; a cardholder should have at least one full day. *Reversing later:* as 18.
20. **Is a take-back refused when its refund has not arrived yet?** Recommended: yes.
    *Rests on:* the manual corrects a refund that was presented. Otherwise a message sent by mistake cancels an honest refund months later. *Reversing later:* cheap.
21. **After a refused take-back, may the merchant send a corrected one on the same terms?** Recommended: yes.
    *Rests on:* a house rule; a typing error should not be final while there is time. *Reversing later:* cheap.
22. **Is it enough that the cardholder learns of a take-back from the next statement?** Recommended: yes, as a stated gap.
    *Rests on:* no source read asks for a notice; none was searched for beyond the rules named here. *Reversing later:* cheap; it is text only.
23. **Does a payout count as done once the issuer has decided it, with no returned checks?** Recommended: yes, as a stated gap.
    *Rests on:* the world has no bank and no mail. *Reversing later:* moderate, one more record.
24. **Is it left out that the issuer has to trace a cardholder it cannot find?** Recommended: yes, as a stated gap.
    *Rests on:* 1026.11(a)(3) and its comment ask for it; the world has no addresses. *Reversing later:* moderate.

**For the specialist first:** 15 with 14 and 16, then 3, then 17 and 18. They decide money or a past-due mark, and no source answers them.
