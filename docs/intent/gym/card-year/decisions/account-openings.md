---
node: card-year
---

# Decision: Accounts That Open During the Year

## Context

The rules take an `ACCOUNT_OPEN` at any time, and up to rules version 7 no slot says when an account was opened. A settlement step that closes several days therefore cannot tell the days on which a new account existed from those on which it did not. An account that opens on 11 January with cycle day 10, while no TICK has come since the 9th, gets a statement for the 10th. The statement contains a purchase of the 11th, asks for a minimum payment and costs a late fee when nobody pays (`../rules/account-openings-examples.md`, F1). A gap of two months gives two such statements at once (F3).

As long as every account of a stream opens before the year, the fault cannot show. A year in which accounts open on any day needs a rule for the first day of an account and for its first cycle.

This document decides from which day an account counts as open, when its first statement is cut, and which runs have the rule. The rules are in `../rules/account-openings-design.md`.

**What published text says.** Regulation Z leaves the length of the first cycle open: it need not be equal to the others (comment 2(a)(4)-3). The rest it does not relax for a new account. A payment is due at least 21 days after its statement (12 CFR 1026.5(b)(2)(ii)(A)), on the same day of each month (1026.7(b)(11)(i)(A)), and a statement is owed for each cycle that ends with a balance (1026.5(b)(2)(i)). It says when an account is considered open for one purpose, the limit on the fees of the first year: no earlier than the day on which it may first be used (1026.52(a)(1)); the limit on raising its rate counts from the same day. For statements and billing cycles neither the regulation nor the network manuals read for the card year say from which day a new account counts, or on which day its first statement is cut. Both are house rules here (`../rules/account-openings-design.md` §13).

## Decision Elements

**Gates**

- **G1, no change to the engine** (inherited, `intake-and-settlement.md`).
- **G2, earlier versions keep every byte** (inherited): a run of a lower rules version gives the output it gave, the fault above included.

**Weighted criteria**

- **C1, nothing for a day before the account existed**: major. No statement, no minimum payment, no late fee.
- **C2, one outcome for every stream**: major, also where TICKs are missing or the opening is repeated, late or lost.
- **C3, an outcome rests on what can be checked**: major. An invariant can judge the rule from the table at a barrier.
- **C4, no statement left out that is owed**: moderate. It yields to C1 where a table cannot tell the two cases apart.
- **C5, room**: moderate. A record reaches one slot, an operator writes only bytes it owns, and few bytes are free.

## Options in the Domain

The cases are of 2028, with a TICK at every hour unless the text says otherwise.

### 1. From which day is an account open?

| Option | Judgement |
|---|---|
| No day is stored; an account takes part in every day that the step closes | Cuts the statement of the example above (against C1) |
| The day that the message states, written by the opening | Leaves out no statement when timestamps are right, also where TICKs are missing. But a timestamp decides nothing else in the card year. A wrong one could not be found from the table (C3), and one that is days too early brings back a statement for a day before the account existed (against C1), while one that lies ahead leaves out a statement here as well. It would take the two bytes of the AUTH slot that are held for a further rule added to a running year (C5) |
| That day, but no earlier than the first day of the settlement window and no later than its last | As the option before, and a wrong timestamp can do harm inside one window only. The same two bytes. A message read after midnight counts from the day on which it is read |
| **The day in which the settlement window of the opening ends**, written by the first step that sees the account open | The rule by which a payment has its day of receipt. The step writes a slot that it writes anyway. It differs from the day of the message only where the TICK of a midnight after the opening is missing, or where the message is read after a midnight that its timestamp lies before. There it can leave out a statement that is owed (against C4) |
| A slot of its own for each opening | A second leg that can go missing, and a slot for each account |

**What the chosen option costs.** One missing TICK is enough. An account opens on 9 January at 23:20 with cycle day 10 and buys for $100 at 23:30. Only the TICK of midnight is missing, and the step of 01:00 finds the account.

| | Chosen | By the day of the message |
|---|---|---|
| Opening day | 10 January | 9 January |
| First statement for | 10 February | 10 January |
| First payment | $25, due on 5 March | $25, due on 5 February |

In a well-formed stream the two days are always the same: no TICK is missing, and every message stands in the window of its timestamp. With no TICK missing, but a message out of its place, the same happens to an account whose message is stamped 23:59 and read at 00:01 (`../rules/account-openings-examples.md`, C16 and C17). If every minute of a year is as likely for an opening as any other, and every cycle day as any other, then of the accounts after whose opening the next hourly TICK is missing 0.14 % lose a statement, with the next 24 missing 3.28 %, and with the next 72 missing 9.84 %. A first statement that is left out comes a month later, or more where the gap is longer. Nearly every one was owed: of 2,219 accounts on hostile random streams 154 lose their first statement, and 150 of these had a balance of more than $1 on it. The day of the message held inside the window would have kept 137 of the 150. Regulation Z wants it (1026.5(b)(2)(i)), so this is a departure. The cardholder pays later and never more. The table at the finding step is the one that an account opened on the later day would have, so no check of the table finds the case.

The clause on the first year's fees lies between the options. It asks for a day not before the account can be used, which here is the day on which the message is read. The chosen option never goes below that, and can go days above it. The day of the message can go below it.

### 2. Can the first statement be cut on the opening day?

| Option | Judgement |
|---|---|
| Yes, when the opening day is the account's cycle day | An account opened on 10 January at 14:00 with cycle day 10 gets a statement for ten hours |
| **No**: the first cycle closes on the first cycle day after the opening day | The same account has its first statement on 10 February, after 31 days. A step then never closes a cycle of an account that it finds, and the rule is one comparison |
| No, and the first cycle has a least length | One more value without a source |

### 3. What does the first cycle cost?

| Option | Judgement |
|---|---|
| **What any cycle costs**: the same minimum, the same due day, the same late fee | The regulation makes no exception, and the due day is at least 21 days after the statement however short the cycle was |
| A lower minimum, or no late fee, for a short first cycle | Kinder to the cardholder, and a second formula for one statement of an account |

### 4. What becomes of records that come before the opening?

| Option | Judgement |
|---|---|
| **What became of them before**: a request is declined for good; a clearing or a payment is booked and stands on the first statement | No claim and no payment is lost, and intake stays the same to the byte (G2) |
| Refused as malformed | Whether a record is lost would depend on the order of two messages from two senders |

### 5. Which runs have the rule?

| Option | Judgement |
|---|---|
| All versions, as a repair | Changes results that are recorded (against G2) |
| **A version of its own, for a whole run** | A stream has one outcome under a version |
| A version that a run can change to during the year | The size of the table would allow it. But 0 in the field stands for an account that no step has found yet, and in an earlier table it stands beside accounts that have been open for months. The first step would call its own day their opening day and leave out a statement that is owed |

### 6. What does a stored 0 mean?

| Option | Judgement |
|---|---|
| **Not yet found** | An account that was open before the year is found by the first step like any other and holds 1 |
| Opened before the year | A step that meets an open account with 0 could not say whether it is old or was opened a minute ago, and the fault stays |
| Opened before the year, with a mark on each new account that the finding step clears | Tells the two apart, and would let a year change into the version. It needs a bit of the AUTH slot and an intake that is no longer that of version 7. An account that is opened and not yet found at the change can still get one wrong statement |

## Selection

**Accounts opened during the year are rules version 18**, which stands on version 7, with the marked options.

| Question | Answer |
|---|---|
| From which day does an account count as open? | The day in which the settlement window of its opening ends |
| Where is the day kept? | In two bytes of the account's LEDGER slot, written once, by settlement |
| When is the first statement cut? | For the first cycle day after the opening day, 1 to 31 days later |
| When is the first payment due? | On the due day of every other statement of the account, 22 to 25 days after the cut with a TICK at every midnight |
| Does a repeated opening change anything? | No |
| What do versions 1 to 7 do? | What they did. They neither store nor read a day |
| Can a run change to version 18? | No |

**What is given up.** Where a midnight TICK after an opening is missing, or the message is read after midnight, the account is found on a later day than its message states, and a statement for the days between is left out. The day that the message states is used for nothing. The issuer's check of the ability to pay (12 CFR 1026.51(a)) and the disclosures at the opening (1026.6) are not modelled. No account is older than the run, and none is closed or opened again.

**What would reopen a question.**

- The first: a statement left out after an outage is not acceptable, or a second rule needs the day that the message states, for example a term that runs from the date of the contract. The day held inside the window is then the first option to look at.
- The second: a stream is to show an issuer who bills a new account at once.
- The fifth: a run of an earlier version is to be carried on with openings. The change would need each account's opening day from the records before the barrier, or the mark of the sixth question.
