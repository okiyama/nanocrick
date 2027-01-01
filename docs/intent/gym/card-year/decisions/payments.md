---
node: card-year
---

# Decision: Payments Completed

## Context

Two things about cardholder payments are unfinished at the versions before this one.

**A payment can be lost.** The LEDGER slot remembers the highest payment number taken and, from version 3 on, which of the five numbers below it are missing. A payment further behind, or one whose number was used before, is accepted, changes nothing and leaves no dead letter (`../rules/rules-design.md` §5.6). The cardholder goes on owing the money and can be charged a late fee.

**A payment cannot come back.** A cheque bounces, or a bank returns a debit. The issuer has credited money that it never gets. There is no record for it, so nothing raises the balance again, and nothing says what becomes of the minimum payment, the late fee and the period free of interest that the payment had secured. An account that sends a bad cheque for its whole balance each month owes 30,000 all year and pays nothing for it.

This document decides both. The rules are in `../rules/payments-design.md`.

| What the regulations say | Source |
|---|---|
| A payment is credited as of the day of receipt; a cheque is received when the creditor gets it, not when the funds are collected | 12 CFR 1026.10(a), comment 10(a)-2.i |
| When grace is lost, there is no interest on days of earlier cycles and none on what was repaid in time. Neither limit applies to adjustments of finance charges because a payment was returned | 1026.54(a)(1), (b)(2) |
| A late fee is at most the minimum that was due immediately before it, for a returned payment before the day of its return; one event brings one fee | 1026.52(b)(2)(i)(A), (b)(2)(ii) with their comments |
| A credit balance is paid out within seven business days of a written request, with no word on money that may still come back | 1026.11(a)(2) |

None of them says for how long a payment may come back, how interest is worked out again, or what room a payment gives before it is safe.

## Decision Elements

**Gates**

- **G1, no change to the engine** (inherited, `intake-and-settlement.md`).
- **G2, earlier versions keep every byte** (inherited). The window of payment numbers stays as it is at versions 2 to 14.

**Weighted criteria**

- **C1, no money disappears**: major. Every payment and every return has one stated outcome, and it can be found on the account.
- **C2, carrying a debt costs what it costs**: major. A payment that comes back has repaid nothing, to the cent.
- **C3, resilience**: major. Whatever a return needs is state that a kill on any day between must preserve, bounded by the run parameters.
- **C4, an attack that can fail**: major. The outcome is compared with that of the same records without the payment.
- **C5, a bounded loss**: major. A hostile account cannot turn payments that come back in the accepted time into room without limit.
- **C6, never dearer than the regulations allow**: moderate, and a doubt is named.

## Options in the Domain

### 1. Where is a payment kept?

| Option | Judgement |
|---|---|
| The window of five missing numbers | Loses what comes from further behind (C1), and a sum does not know which payment is to be taken back |
| A wider window | The loss moves by a few dozen numbers |
| **A slot for each payment number** | Amount, time, day and outcome of each payment stand by themselves (C1, C3). It costs a slot kind. With the figures of the third question, an account of a full-size year has 100 slots more beside its 2,062 |

### 2. What becomes of a payment whose number was used, or has no slot?

| Option | Judgement |
|---|---|
| Ignored | Lost without a trace |
| A dead letter | Only the first operator rejects records, and it reads no slot, so it cannot know |
| Credited as well | Nobody can say which of the two a return means |
| **Refused, counted and summed on the account** | The money can be found (C1). It is not credited, which departs from 1026.10. No generated stream has one |

### 3. What does a return do to the interest?

| Option | Judgement |
|---|---|
| Nothing: the balance rises on the day of the return | A bad cheque for the whole balance each month keeps the account free of interest all year (fails C2) |
| The period free of interest ends from the return on | Counts forward only. The month in which the money was missing stays free |
| Interest on the returned amount for its days, as an amount of its own | Near the right sum but not it: grace, the interest on interest and each division come out otherwise, and a check needs a tolerance (fails C4) |
| **The interest of the cycles since the credit is worked out again, as if the payment had been 0** | Equal to the cent to the account without the payment (C2, C4). It needs the daily figures of the time in which a payment can come back |

The figures are two for each of 92 days and three for each of four statements: 24 slots for each account. They are kept in the table, since the day of a purchase or a payment cannot be read from any other slot.

### 4. How long can a payment come back?

| Option | Judgement |
|---|---|
| Without limit | The kept figures would have to be those of the whole run |
| Two weeks | Enough for a cheque (12 CFR 229.31(b)(1)), not for a debit that its owner disputes |
| **60 days from the credit** | A house rule, near the 60 days that a consumer has to dispute a debit (12 CFR 1005.6(b)(3)). A later return is refused and marked, and the loss is the issuer's, however great |

### 5. The minimum payment and the late fee

| Option | Judgement |
|---|---|
| The test that the payment had passed stands | A bad cheque buys the minimum |
| **The test is made again, in the cycle of the credit and in the one after it; at most one fee in a cycle** | Follows the examples of comment 52(b)(2)(ii)-1. The statements that were cut do not change |
| Every later test is made again too | No comment read goes that far, and several fees in one step would answer one event |

### 6. Does the next minimum contain the interest that a return adds?

| Option | Judgement |
|---|---|
| **Yes, like the interest of the cycle** | The debt is asked for as it arises |
| No, on the statement that first shows it | A cardholder who pays the minimum by habit does not miss a higher one. The interest is then paid off more slowly |

In 6,000 drawn years, 639 end dearer for the account whose payments came back than for the same account without them when the interest is in the minimum, and 180 when it is left out: the fee that a return brings is in the minimum too. With both left out none does, and then carrying a debt with bad cheques gets cheaper (`../rules/payments-design.md` §17).

### 7. What room does a payment give?

| Option | Judgement |
|---|---|
| Its whole amount at once | 99,999,999 on an account that owes nothing opens as much room, again for each cheque (fails C5) |
| At most one credit limit for all young payments | The room is full again after each step while a payment stands. With a limit of 50,000 an account bought for 3,650,000 in three days of hourly steps (fails C5) |
| No room before 60 days have passed | Every cardholder who pays in full waits two months for the limit |
| **Its part up to what was owed at once; the rest after 60 days** | Purchases during the hold use the limit and are paid by the held money. Each payment that comes back within the 60 days costs at most one credit limit (C5). For a later one there is no bound |

## Selection

**Payments completed is the rules version 15**, with the marked option of each table. It stands on version 14 and holds for a whole run: the slots of payments and history change `slot_count`, so no run changes into it or out of it.

| Question | Answer |
|---|---|
| What does an account owe after a payment has come back? | What it would owe if the payment had never been credited, with the late fees as they were charged |
| Is there a fee for a returned payment? | No. The regulation allows one in place of the late fee; the card year has one kind of penalty fee |
| What does a return name? | Number, amount and time of the payment. A return that fits no payment moves no money and is counted |
| What if the return comes first? | It waits for its payment |
| Can money that may still come back be paid out? | Up to the room, so at most one credit limit of it |

**One doubt is shared with interest.** A statement is paid in time with good money, and the payment for the statement before it comes back. Whether the purchases of the paid statement bear interest is the question that version 8 answers for an account that paid nothing on the statement before (`interest.md`). It is one question with one answer, and here the answer is read from the same mark. 12 CFR 1026.54(b)(2) lifts the limits of 1026.54 for adjustments after a return. 1026.5(b)(2)(ii)(B)(1)(ii) forbids a finance charge for the loss of grace when a payment that satisfies the terms of the grace period arrives within 21 days, and no exception for returned payments is written there. The rules charge; `../rules/payments-design.md` §8.4 has both readings with their figures.

**What it obliges.** A settlement step writes two figures for each account and closed day. A program that judges a run has to work out every balance again from the records, without reading what the run kept.

**What is given up.**

- Some late fees. No test is made again once two closes lie between a payment and its return, and a cycle has one fee. An account that owes 30,000 at 24% and sends a bad cheque for everything each month is charged 2,708 in late fees in a year, where one that pays nothing is charged 46,955. The interest without the fees is the same.
- A second payment under a used number, and one without a slot: counted, not credited.
- The debit that is disputed after more than 60 days, and with it the bound on the loss: after the 61st day the whole payment can be spent.

**What would reopen a question.**

- The second: a source of payments whose numbers are not its own.
- The third: an area with a second balance. A payment that comes back then undoes its division, and interest that was waived because a debt was paid in time falls due under the same 60 days.
- The fourth: a source that names the time in which a payment on a card account can come back. The number of kept days follows from it.
- The seventh: a cardholder whose payment has come back once. Room for the next one could wait until it is safe.
