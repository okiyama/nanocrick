---
node: card-year
---

# Decision: The Network Answers for a Late Issuer

## Context

An issuer that is down or slow does not stop purchases. The network answers in its place, within limits, and tells the issuer afterwards by a message, the *advice*. Area 4 of the landing order brings this into the card year.

It is more than a second decision rule, because two parties then hold different books. Between the network's approval and the advice the issuer does not know that credit has been promised. It may promise the same credit again, and a clearing may arrive for an approval it has never heard of. A design that hides this gap makes the area decoration. One that leaves it undefined loses credit or counts it twice.

**What constrains the answer.** A run is a function of one file that is complete before it starts: there is no clock, and nothing outside the file can be waited for. A record reaches one slot, and an operator reads only the bytes it owns. `card.network` owns bytes 32 to 39 of every slot, so it sees neither whether an account is open, nor what it may spend, nor whether a request was answered already. Only settlement joins slots.

**What the public rules give.** One card network's rule book, read as text, makes an issuer use the service for its credit programmes and answer for what the service authorizes, sends a request there when the issuer's response is late, and has daily limits. It prints no timer and no limit for a credit card in the United States, and says nothing of an advice for stand-in. `../rules/stand-in-design.md` §14 has the places and how each was read.

**Words.** *Late* is an answer that takes longer than the timer `T`, or never comes. Leg, window, settlement step, approval, hold and decision log are the words of `../rules/rules-design.md` §1.1, and barrier that of §7 there.

## Decision Elements

**Gates**

- **G1, no change to the engine** (inherited, `intake-and-settlement.md`).
- **G2, earlier versions keep every byte** (inherited): each byte, bit, code and record kind that stand-in uses is reserved, zero or rejected below its version.
- **G3, state bounded by the run parameters**: no queue of outstanding answers or advices.

**Weighted criteria**

- **C1, resilience**: major. After a kill the network's limits and the issuer's ignorance come back exactly as they were.
- **C2, an attack that can fail** lands with the area: major. It covers the edges of the timer, silence, used-up limits, and advices lost, repeated and late.
- **C3, the thinnest complete slice**: major. Complete means a late answer, limits, an advice, and the failures of the advice.
- **C4, a gap that stays visible**: major. Where the books of the two parties differ, the table shows it.
- **C5, a rule an issuer would recognise**: moderate. Its shape follows the public rules; its values are house values and are run parameters, so no attack depends on them.

## Options in the Domain

### 1. How can an issuer be late in a file written before the run?

| Option | Judgement |
|---|---|
| **The request carries the answer time** | A field gives the milliseconds the issuer takes, and its greatest value means never. The pipeline compares it with `T`, and so does the oracle, so the comparison can be wrong and can be attacked to the millisecond (C2). A silent issuer is a stretch of requests that are never answered. No slot byte and no new record |
| The issuer has a state, silent or not, that a record switches | A request cannot see the slot of an issuer, so settlement copies the state to every account. Silence begins and ends at a settlement step, and there is no deadline to attack (C2) |
| The answer is a record of its own, in a race with a timer record | It looks like the real race. In a file written before the run the order of the two records is again a comparison, made by the generator, where nothing tests it (C2). Each request takes up to four records, and an answer that crosses a settlement step needs a second log (C3, G3) |

### 2. From what does the network decide?

| Option | Judgement |
|---|---|
| **From its own counters alone** | The sum and the number of its approvals for the account since the last step that closed a day, and one more than the highest request number it has seen. It may approve for an account without credit, or for one that is not open; the limits bound the damage. That disagreement is what the area is about (C4) |
| From the same counters, with the day stored beside them | No part for settlement. The day would come from a timestamp, which no rule compares with that of another record: one false timestamp would reset the limits. The bytes do not suffice either |
| From counters and a copy of the issuer's figures that settlement writes at each step | The nearest to a network that knows its issuer's customers. Nearly all disagreements vanish, and with them the cases that hurt (C2) |

### 3. What is an advice, and what if it is lost?

| Option | Judgement |
|---|---|
| **A leg of the approval, and nothing repairs a lost one** | A third record for the approval's slot. Without it the approval stays undecided in the issuer's books, places no hold, and its clearing is posted in full and flagged. Loss, repetition and delay are edits of the input (C2), and a missing advice is visible at every barrier (C4) |
| The same, with a list from the network at each close of a day | It bounds the time that the books differ. It also hides a loss from every later barrier, before the loss itself has been attacked (C4) |
| Settlement tells the issuer itself | No new record. An advice could not be lost, so nothing could be attacked (C2) |
| A delay on the request | Loss and delay are possible, repetition is not. The countdown needs slot bytes and a second source for the index of approvals that may be due (C3) |

### 4. Which part of the program holds the network's limits?

| Option | Judgement |
|---|---|
| **`card.network`** | Its mask covers the bytes already. The chain, the masks and the partitions of version 5 stay (C3) |
| An operator of its own | A clearer name. `card.network` uses bytes 32 to 39 of a LEDGER slot, and a mask holds for every slot, so the new operator would need other bytes, and an AUTH slot has two left. Every run would get a longer chain |

## Selection

**The marked option of each table is rules version 6**, on top of version 5. The rules are in `../rules/stand-in-design.md`. Its house values are a timer of 2,000 ms, an approval of at most 20,000 cents, and at most 50,000 cents and five approvals for an account and day.

**Why these belong together.** Each keeps a difference that a simpler choice would remove: the comparison in the pipeline and not in the generator, a network that does not know the issuer's books, and an advice that can fail. Without any one of them the area could pass its attacks and show nothing.

**What is given up**

- *The race.* Two answers never compete. That both parties answer one request is excluded by construction, so it is not attacked and nothing is claimed about it.
- *The moment of the answer.* The network's answer takes effect where the request stands in the stream, and not `T` later.
- *The late answer itself.* What the issuer would have said leaves no trace.
- *Declines.* They are not advised, because they would change nothing in the issuer's books.
- *The reason of a decline.* One code covers the three limits and an overtaken number.
- *An overtaken request.* Of two late requests whose order is reversed, the network declines the lower number, since it has room for one number and not for a list.
- *A bound on the gap.* An approval whose advice is lost and whose clearing never comes stays undecided to the end of the run.
- *A change of version during a year.* A year runs under version 6 from its first record. The network's number would be 0 in a table that version 5 left while the issuer's is not, so a change would need a conversion, or a weaker invariant.

**What would reopen the selection**

- *Record emission in the engine.* An advice could then be an output of the network that is read back, and not a record the generator wrote.
- *A public text that prescribes the advice, or gives a timer or limits for credit cards in the United States.* The values are parameters and can follow; an advice with other fields would be a new rule.
