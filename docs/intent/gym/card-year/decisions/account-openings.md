---
node: card-year
---

# Decision: Accounts That Open During the Year

## Context

The rules take an `ACCOUNT_OPEN` at any time, and up to rules version 17 no slot says when an account was opened. A settlement step that closes several days therefore cannot tell the days on which a new account existed from those on which it did not. An account that opens on 11 January with cycle day 10, while no TICK has come since the 9th, gets a statement for the 10th. The statement contains a purchase of the 11th, asks for a minimum payment and costs a late fee when nobody pays (`../rules/account-openings-examples.md`, F1). A gap of two months gives two such statements at once (F3).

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
- **C3, an outcome rests on what can be checked**: moderate. The less a value that nothing can check decides, the better.
- **C4, no statement left out that is owed**: major. Regulation Z asks for one for each cycle that ends with a balance (1026.5(b)(2)(i)).
- **C5, room**: moderate. A record reaches one slot, an operator writes only bytes it owns, and few bytes are free.

## Options in the Domain

The cases are of 2028, with a TICK at every hour unless the text says otherwise.

### 1. From which day is an account open?

| Option | Judgement |
|---|---|
| No day is stored; an account takes part in every day that the step closes | Cuts the statement of the example above (against C1) |
| **The day that the message states, but no earlier than the first day of the settlement window in which it is read, and no later than its last** | Leaves out no statement when the date is right and the message is read in its window, also where TICKs are missing. A wrong or late date does harm inside one window only, but there it is believed: in a gap of the TICKs a date that is too early can give a statement for a day before the account could be used (against C1). It takes two bytes of the AUTH slot, an intake that is no longer that of the version before, and it is the one place where a timestamp decides (against C3) |
| The day in which that window ends, written by the first step that sees the account open | The rule by which a payment has its day of receipt. No timestamp decides, and no statement is ever for a day before the opening. But one missing TICK leaves out a statement that is owed (against C4) |
| The day that the message states, wherever the window lies | As the first in bold, and a wrong date does harm over months: one that is days too early brings back a statement for a day before the account existed also where no TICK is missing, and one that lies ahead leaves out statements (against C1 and C4). The same two bytes |
| A slot of its own for each opening | A second leg that can go missing, and a slot for each account |

**What the three options cost.** One missing TICK shows the difference. An account opens on 9 January at 23:20 with cycle day 10 and buys for $100 at 23:30. Only the TICK of midnight is missing, and the step of 01:00 finds the account.

| | The day of the message, held in the window | The last day of the window |
|---|---|---|
| Opening day | 9 January | 10 January |
| First statement for | 10 January | 10 February |
| First payment | $25, due on 5 February | $25, due on 5 March |

In a well-formed stream the options are always the same: no TICK is missing, and every message stands in the window of its timestamp. If every minute of a year is as likely for an opening as any other, and every cycle day as any other, then by the last day of the window, of the accounts after whose opening the next hourly TICK is missing 0.14 % lose a statement, with the next 24 missing 3.28 %, and with the next 72 missing 9.84 %. By the day of the message, held or not, none does.

Hostile random streams, which are no rate of a real year, put the options side by side (`../rules/account-openings-design.md` §5.4). Of 2,219 accounts these lose the first statement that the day of the message would give:

| Option | First statement left out | Owed, with more than $1 on it | Latest first statement |
|---|---|---|---|
| **The day of the message, held in the window** | 5 | 5 | 32 days after the message |
| The last day of the window | 154 | 150 | 63 days after the message |
| The day of the message, wherever the window lies | none, but 256 messages dated ahead put it off | — | — |

The chosen option keeps 145 of the 150 that the second one loses. The 5 are of messages stamped before a midnight and read after its TICK, as at 23:59 and 00:01 (`../rules/account-openings-examples.md`, C17). There the account could not be used on the day that the message states.

**Why it is chosen.** To leave out an owed statement, the second option needs a missing TICK alone, which no sender can avoid. To give a wrong one, the chosen option needs a missing TICK and a wrong date in the same gap. The third needs only the wrong date.

**What the chosen option still gets wrong.** An account opens on 11 January while no TICK has come since the 9th, and its message states the 9th by mistake. With cycle day 10 it gets a statement for the 10th, a payment is asked for, and nobody can see from the stream that the 9th is wrong (C19). A second message with the right date changes nothing (R12). By the last day of the window this cannot happen. In a set of streams that dates two openings of three wrong, on purpose, and leaves out TICKs for up to 45 days, 32 of 479 accounts get such a statement and 6 lose one; by the last day none gets one and 69 lose one; by the day of the message alone 65 get one and 30 lose one.

Three more costs, each against the last day of the window. The counts are of the 2,219 accounts, of which 149 get a first statement that the last day would not give.

| Cost | How often | Smallest case, with cycle day 10 and a purchase of $100 |
|---|---|---|
| A date only hours early is enough to bill the day of the opening | 16 of the 148 such statements in the mixed streams | Read on 10 January at 00:30, stamped 9 January 23:30; only the TICK of 00:00 is missing. First statement for the 10th, $25 due on 5 February. By the last day of the window: for 10 February, $25 due on 5 March |
| More late fees | 12 accounts pay more, none pays fewer | Opened on 9 January at 23:20; only the TICK of midnight is missing; the $100 are paid on 1 March. A late fee of $25 on 6 February. By the last day of the window: none |
| A statement for a cycle at whose end little or nothing was owed, since it carries the purchases of the whole gap | 3 of the 145 such statements with more than $1 on them | Opened on 9 January at 23:20, bought on the 11th; no TICK from 00:00 on the 10th until 00:00 on the 12th. First statement for the 10th with the $100 on it, $25 due on 5 February. By the last day of the window: for 10 February, $25 due on 5 March |

A sender whose clock is behind, or who stamps in local time, is early for every account and not for one. The third cost is no fault of the opening day alone: a statement of any account carries what its gap booked.

The clause on the first year's fees asks for a day not before the account can be used (1026.52(a)(1)), which here is the day on which the message is read. The stream shows of that only the window. The chosen option goes below that day only inside a window with missing TICKs, and only with a wrong or late date.

### 2. Can the first statement be cut on the opening day?

| Option | Judgement |
|---|---|
| Yes, when the opening day is the account's cycle day | An account opened on 10 January at 14:00 with cycle day 10 gets a statement for ten hours |
| **No**: the first cycle closes on the first cycle day after the opening day | The same account has its first statement on 10 February, after 31 days. The rule is one comparison |
| No, and the first cycle has a least length | One more value without a source |

### 3. What does the first cycle cost?

| Option | Judgement |
|---|---|
| **What any cycle costs**: the same minimum, the same due day, the same late fee | The regulation makes no exception, and the due day is at least 21 days after the statement however short the cycle was |
| A lower minimum, or no late fee, for a short first cycle | Kinder to the cardholder, and a second formula for one statement of an account |

### 4. What becomes of records that come before the opening?

| Option | Judgement |
|---|---|
| **What became of them before**: a request is declined for good; a clearing or a payment is booked and stands on the first statement | No claim and no payment is lost, and intake books them as before |
| Refused as malformed | Whether a record is lost would depend on the order of two messages from two senders |

### 5. Which runs have the rule?

| Option | Judgement |
|---|---|
| All versions, as a repair | Changes results that are recorded (against G2) |
| **A version of its own, for a whole run** | A stream has one outcome under a version |
| A version that a run can change to during the year | The size of the table would allow it. But 0 in the field stands for an account that no step has found yet, and in an earlier table it stands beside accounts that have been open for months. The first step would take them for new ones and leave out a statement that is owed |

### 6. What does a stored 0 mean?

| Option | Judgement |
|---|---|
| **Not yet found** | An account that was open before the year is found by the first step like any other and holds 1 |
| Opened before the year | A step that meets an open account with 0 could not say whether it is old or was opened a minute ago, and the fault stays |
| Opened before the year, with a mark on each new account that the finding step clears | Tells the two apart, and would let a year change into the version. The day of the message in the AUTH slot could be the mark. But an old account would have no opening day by which an invariant could count its statements, and one that is opened and not yet found at the change can still get one wrong statement |

## Selection

**Accounts opened during the year are rules version 18**, which stands on version 17, with the marked options.

| Question | Answer |
|---|---|
| From which day does an account count as open? | The day that its message states, held inside the settlement window in which the message is read (HR-O2) |
| Where is the day kept? | The day of the message in two bytes of the account's AUTH slot, written once, by the opening; the day that counts in two bytes of its LEDGER slot, written once, by settlement |
| When is the first statement cut? | For the first cycle day after the opening day, 1 to 31 days later |
| When is the first payment due? | On the due day of every other statement of the account, 22 to 25 days after the cut with a TICK at every midnight |
| Does a repeated opening change anything? | No |
| What do versions 1 to 17 do? | What they did. They neither store nor read a day |
| Can a run change to version 18? | No |

**What is given up.** A timestamp decides, and nothing can check one. In a gap of the TICKs a wrong date gives a wrong first statement, and a message that is read after midnight counts from the day on which it is read. The issuer's check of the ability to pay (12 CFR 1026.51(a)) and the disclosures at the opening (1026.6) are not modelled. No account is older than the run, and none is closed or opened again.

**What would reopen a question.**

- The first: no statement for a day before the account could be used is acceptable, not even after an outage and with a wrong date. The last day of the window is then the option to take. It costs the statements that are owed for the cycle days between the day of the message and the end of its window.
- The second: a stream is to show an issuer who bills a new account at once.
- The fifth: a run of an earlier version is to be carried on with openings. The change would need each account's opening day from the records before the barrier, or the mark of the sixth question.
