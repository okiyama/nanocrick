---
node: card-year
---

# Decision: Paying Out a Credit Balance, and Taking Back a Refund

## Context

An account can owe less than nothing. The cardholder paid too much, or a merchant refunded a purchase that was already paid. The issuer then owes the cardholder money. Up to rules version 13 the card year carries it until purchases use it up. Regulation Z asks for a payment on request, and for an effort to pay what has stood for more than six months.

A second matter belongs to it, because the two meet. A merchant can send a refund by mistake, and `refunds.md` has no way to take it back. If its money has been paid out by then, or spent, somebody has to bear it.

This document decides where a payout stands, when it is made and how large it is, how a refund is taken back, and who bears the loss when the money is gone. The rules are in `../rules/credit-balance-design.md`, where the terms are defined: *credit*, *room*, *asked payout*, *aged payout*, *take-back*. Amounts are in cents.

**What published text says.** 12 CFR 1026.11(a) has the issuer refund "any part of the remaining credit balance" within seven business days of a written request, and make a good faith effort to refund what remains for more than six months. The comments let it pay earlier, and let it count debits that come in between. A network manual lets a merchant reverse a cleared refund only to correct a documented clerical error, within one calendar day and with the issuer's agreement. Each passage is named with what it says and how it was read in `../rules/credit-balance-design.md` §12. No source read says what an approved purchase does to a payout, what restarts the six months, or who bears a payout made just before the refund behind it is taken back.

## Decision Elements

**Gates**

- **G1, no change to the engine** (inherited, `intake-and-settlement.md`).
- **G2, earlier versions keep every byte** (inherited).

**Weighted criteria**

- **C1, no way to draw cash**: major. No cardholder, no merchant and no two of them together get a payout of money that is later not there, by anything this area adds.
- **C2, the cardholder's money leaves in time**: major. Where the card year is later or pays less than the regulation asks, it says so.
- **C3, an outcome rests on what can be checked**: major. Money that leaves the issuer has a record with a date and an amount, and no gap in a statement explains itself.
- **C4, the thinnest complete slice, with an attack that can fail**: major.
- **C5, state bounded by the run parameters, and room**: moderate.

## Options in the Domain

### 1. Where does a payout stand?

| Option | Judgement |
|---|---|
| In no field: one bit on the statement says that what does not add up was paid out | A payment of 2,000 that never reached the balance then passes as a payout (C3). It has no date and no count, and two payouts look like one |
| A sum on LEDGER for the current cycle, with the bit | Solves the time before the cut, not after it. LEDGER is full afterwards |
| **A slot of its own for each payout** | Date, amount and cycle can be read at any barrier, and the slot gives the payout its number. It costs a slot kind and a longer table |
| A record on the egress | A settlement step emits no records, so it needs an engine change (G1) |

### 2. How does a cardholder ask, and how often?

A request names the account and nothing else. It has no amount, since the whole credit is asked for, and no destination: the money goes to the cardholder as the issuer knows them. A forged request can send it nowhere else.

| Option | A real request after four idle ones (four places) | The fifth real request |
|---|---|---|
| Numbered places, each used once | dead letter | dead letter |
| The same, and a place is free again when nothing was paid | paid | dead letter |
| **One request waits at a time, others change nothing** | paid | paid |

No number of requests uses anything up. A request made while another waits is paid with it, and sooner. **What is given up**: a request made before there is a credit. It ends with nothing, and the cardholder has to ask again. The regulation does not require a standing order to be honoured.

### 3. When is an asked payout made, and how much is it?

**When.** Seven business days always hold at least seven calendar days, whatever the holidays, so a limit in calendar days needs no list of holidays. **Five calendar days**, a house number, as a setting from 0 to 6.

**How much.** The credit of the payout day, not that of the request: purchases and payments in between count. The regulation's comment defines the amount as that of the day on which the refund has to be made.

**Open purchases.** An approved purchase that has not been charged has not changed the balance. The limit is 100,000.

| | Credit, open purchases | In full | Less all of them | **Down to a room of 0** |
|---|---|---|---|---|
| V1 | 5,000,000; 5,000,000 | pays 5,000,000, then **5,000,000 are owed** | pays 0 | pays 100,000, then 100,000 are owed |
| V2 | 50,000; 20,000 | pays 50,000 | pays 30,000 | pays 50,000 |
| V3 | 50,000; 140,000, and they expire | pays 50,000 | pays 0 | pays 10,000 |

V1 decides (C1): a credit raises the open-to-buy without limit. Under the third rule open purchases are first set against the credit limit, and only what goes beyond it is kept back. The second keeps back money although the account could owe that much anyway. **This departs from the regulation's words** (C2), and only where open purchases are larger than the limit.

### 4. When has a credit stood for six months?

| Option | A credit of 10,000 from 10 January, cycle closing on the first | With a small purchase each month |
|---|---|---|
| **Six statements in a row in credit** | 1 July | paid |
| Three statements, one bank's practice | 1 April | paid |
| Six calendar months from the day it went into credit | 11 July | paid |
| The same, starting again with every debit | 11 July | **never** |

Six statements take 151 to 184 days and never more than six calendar months. The count needs no byte, because the statements are there and do not change. It is sometimes early, which the comments allow. Seven statements can be too late.

A payout that nobody asked for is **made in full or not at all**: when open purchases are larger than the limit, the next close tries again. A rest that stays would be due again at the next close.

### 5. Is there a smallest payout?

**No.** The regulation applies once a credit above $1 has arisen and then speaks of any part that remains, so a credit of 500 of which 40 remain is owed. Issuers do not send a cheque for one cent; the card year has none to send.

### 6. How is a refund taken back, and until when?

| Option | Judgement |
|---|---|
| Not at all | A merchant's duplicate stays with the cardholder |
| **By a record for the refund's own slot**, with its whole amount and a reason, until the day after the credit | It cannot mean another refund, and a wrong amount moves nothing |
| By a clearing under a new number | It would count as a purchase, and as one that no approval covers |

A take-back whose refund has not come is refused. Kept, one sent by mistake would cancel an honest refund months later. A corrected one can follow while there is time.

### 7. What does a take-back do to the statement that waits to be paid?

A refund of an old purchase lowers what must be paid by the due day.

| | A statement of 10,000, a refund of 8,000, 2,000 paid, then the take-back before the due day |
|---|---|
| What stands on the due day decides | **a fee and a past-due mark for somebody who had paid all that was left** |
| **The lower minimum stays** | none. The 8,000 are owed and are first asked for by the next statement |

What was once paid in full stays paid. The price is a month without a minimum payment after a merchant's mistake.

### 8. Who bears a take-back when the money is gone?

The limit is 100,000 and the refund 5,000,000.

| | Paid out, then taken back | Spent, then taken back | An honest duplicate of 30,000, paid out |
|---|---|---|---|
| The cardholder owes it | **5,000,000 owed** | **5,000,000 owed** | owes 30,000 |
| Refused after a payout | owes 0 | **5,000,000 owed** | the merchant is out 30,000 |
| Refused when the account would end over its limit | owes 0 | owes 0 | owes 30,000 |
| **Refused in both cases** | owes 0 | owes 0 | the merchant is out 30,000 |
| Payouts leave fresh refunds out | owes 0 | **5,000,000 owed** | paid nothing; has to ask again, also when the refund was right |

The third and the fourth row close both ways of drawing cash (C1). They differ in who carries an honest mistake up to one limit. **The fourth is chosen** because the merchant made the mistake, and because the third leaves the cardholder a debt for money that the issuer had paid out as theirs. Its price is that one cent paid out is enough to refuse a take-back of 50,000. The manual makes the reversal depend on the issuer's agreement, so an issuer that refuses stays within it. That the merchant bears the loss is an inference from that condition and no sentence of the manual.

### 9. Who sends the money?

The card year has no bank account. A payout is the issuer's decision, recorded with its amount, and a program behind the card year sends the money.

| Option | Judgement |
|---|---|
| It pays what it sees in the live table | A process killed before the commit has then paid what no table holds |
| It pays each committed image | Every image after the payout holds it, so it would be paid again and again |
| **It pays what stands in a committed image, and each number once**, the number being the run's tag and the slot | An image has the payout and the raised balance or neither. The slot alone does not do: the next run has the same slots |

## Selection

**Payouts and take-backs are rules version 14**: record kinds 14 `PAYOUT_REQUEST` and 15 `REFUND_TAKE_BACK`, a slot kind PAYOUT, and the marked options above.

**No run changes into it.** The new slots change the length of the table, so a run follows version 14 from its first record or not at all.

**What is given up**

- **Money held back for open purchases beyond the limit** is not paid within seven business days, and a payout that nobody asked for can wait beyond six months for the same reason.
- **A credit that arises after the payout and before the seventh business day** is not paid by that request.
- **A purchase charged without a hold that covers it**: after its hold ended, after it was reversed, above its approval. Version 4 posts it in full, and a payout or a take-back may have been made before. A credit of 5,000,000 then becomes a debt of 5,000,000. On one account and in one year that can be repeated: 229,600,000 are owed at the end when holds run out, and 5,222,400,000 when a merchant works with the cardholder, reverses each of 1,024 holds and charges afterwards. These figures are for a credit of 5,000,000 and grow with it. Without a payout the same room can be spent twice, so the hole is in the late charge and has to be closed there. No area has taken it on.
- **The merchant's money** when a take-back in time is refused.
- **A minimum payment for one month** after a mistaken refund. A cardholder and a merchant who work together can have that every month, within the credit limit.
- Where the money goes and whether it arrives; tracing a cardholder who cannot be found; unclaimed money that would go to a state.
- A request for a part, a standing order, a request that is withdrawn, and the proof of who asked.
- A notice that a refund was taken back or a part kept back. The next statement shows it.

**What would reopen a question.**

- The third: text that says whether an approved purchase lowers the credit. The rule is one comparison; amounts change.
- The fourth: an issuer's agreement that counts in days. That needs bytes on the account.
- The seventh and eighth: a specialist's word on who bears a mistaken refund. Cheap in bytes; balances, fees and marks change.
- The ninth: a world with returned cheques needs one more record.
