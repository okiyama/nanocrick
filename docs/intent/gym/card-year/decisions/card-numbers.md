---
node: card-year
---

# Decision: Finding the Account from a Card Number

## Context

A purchase in life carries a card number, and somebody has to find the account behind it. Up to rules version 20 the card year never does. Every request names its account, and the number beside it is checked against that account (`tokens-and-virtual-cards.md`). No list of numbers exists that could be wrong or lost.

Finding the account needs a list, and the list is made by the records of the year itself: an account is opened with a number, a token is issued. So the list is state, and a restart has to bring it back.

**What the engine does with a record.** Its first stage asks a *source* for records, checks each, and then takes the slot that the record names. An operator is called after that and is handed this one slot, so an operator comes too late to find the account. The source is written by the application and runs in the process that is killed. It may keep a file beside the savepoint: at every CHECKPOINT the engine asks for the file's length and commits it with the table, and at a restart it hands the length back before it asks for the first record that counts. The places in the code are in `../rules/card-numbers-design.md` §2.

**What the public texts give.** One card network's rules say that it turns tokens into card numbers as a service, and that an issuer can answer "invalid card number". They say nothing of the list. The framework in which the networks describe tokens was not opened.

**Words.** *Number*, *class*, *creation* and *entry* are those of `../rules/card-numbers-design.md` §1; a *leg* is one record of a request, and *barrier* is the word of `../rules/rules-design.md` §7. The *resolver* is the code that finds the account.

## Decision Elements

**Gates**

- **G1, no change to the engine** (inherited, `intake-and-settlement.md`).
- **G2, one commit covers everything** (inherited, the same). State outside the slot table passes only when the engine's own savepoint says how much of it counts.
- **G3, earlier versions keep every byte** (inherited).

**Weighted criteria**

- **C1, resilience**: major. A failure that the year can expose and does not have yet.
- **C2, a wrong account is seen**, and never only by luck: major. An independent program can predict every byte from the input.
- **C3, the thinnest complete slice**: major, and with it how much that is settled has to be opened again.
- **C4, nothing is claimed that is not done**: major.
- **C5, a payments specialist finds the shape familiar**: moderate.

## Options in the Domain

### 1. Is the account found at all, and where?

| Option | Judgement |
|---|---|
| Nowhere: the number is checked against the account that the record names | Costs nothing more. No list, so nothing new can be lost (C1). The year then has to say that it never finds an account by a number (C4) |
| **In front of the engine, in the card year's source** | An account is found by a list that grows during the run, and a kill can lose the list or its agreement with the table (C1). Work in the card year alone (G1) |
| In the engine, as a stage before the slot is taken | The same, for every application. It needs a contract, a file format and a restart rule of the engine's own (G1) |

**Two readings of this table.** They weigh the same facts differently, and both hold together in themselves.

| | Build it | Check only |
|---|---|---|
| What speaks for it | Everything else that a restart brings back lies in one table and one commit. The list is the first state beside it, and that the two stay in step is a promise of the engine which no other part of the card year puts to the test | The payment outcomes are those of version 20, request by request. What a lost list does, wrong or missing answers after a restart, is of the kind that a lost token does already |
| Cost | A resolver and its file, the same rule in the oracle without a file, a generator that draws numbers, a class of kills and a file more in the models of power cuts and failed calls. Four settled statements are opened again (below) | None in code. One sentence that says what the pipeline does not do |
| What is lost with it | Time, and one way more in which a run directory can be damaged | The one test of a file that lives beside the savepoint; numbers that say nothing about their account; and a virtual card whose limits hold against somebody who reads its number |
| What it takes to go to the other | Leave version 21 out: nothing else stands on it | Build it later as a version of its own: nothing before it has to change |

### 2. What does a number look like?

| Option | Judgement |
|---|---|
| Class, issuer, the account within its issuer, check digit, as in the versions 12 to 20 | The account could be computed, so a list would not be needed, and a lost one would not be noticed (C2) |
| **The same, with the eight digits of the account drawn** | They mean nothing. Class and issuer stay readable, as the first digits of a real card number are (C5) |
| Sixteen drawn digits | The class of an unknown number could not be read, and `card.edge` would have nothing to test |

### 3. How does the list survive a restart?

| Option | Judgement |
|---|---|
| It is built again from the input, up to the restored position | A restart reads everything before it. A source that cannot be read twice has no list. A kill can expose a rebuild that is missing or stops early |
| **It is kept in a file whose committed length stands in the savepoint** | A restart reads the file alone. A kill can also expose a file that is short, is not cut, or was not on the disk before the commit (C1) |
| Both, and they are compared | The program would find its own fault before the test does. The comparison belongs into the oracle, which has no file |

### 4. What becomes of a request with a number that nobody has?

| Option | Judgement |
|---|---|
| **A dead letter, without an answer** | No account means no approval slot, and so no place that could remember an answer. It departs from life, and the rules say so (C5) |
| A decline, on a slot set aside for such requests | True to life in its answer. Requests of strangers would share one slot, and it takes a response code |

### 5. Which number wins when two records disagree?

| Option | Judgement |
|---|---|
| **The first, for the whole year**, for a number and for the place on an account | The list only grows. An entry is never changed, so a file cut at any barrier is the list of that barrier (G2) |
| The latest | Closer to a card that is replaced after a loss. The file would need entries that cancel others, and a restart would have to know the order |

## Selection

**The marked option of each table is rules version 21**, on top of version 20. The rules are in `../rules/card-numbers-design.md`.

**Why these belong together.** Drawn digits make the list necessary, a file makes it something that a kill can put out of step, and entries that never change make the committed length enough to put it back. The unknown number is where a mistake shows: when the file was not cut, a request that stands before the creation of its number is approved, and should have been a dead letter.

**Four settled statements are opened by it**, each from version 21 on:

| The statement | What holds then |
|---|---|
| The wrapper around the source returns records unchanged (`NC-GYM-CARD-ENGINE-SETTLE-078`) | A second wrapper changes four fields of a request, and no other byte |
| Nothing outside the table matters (`../engine/engine-design.md` §1) | The list does, and the savepoint counts it |
| Egress and dead letters repeat the input record (`../rules/rules-design.md` §3.5) | A request leaves with its account written in |
| A `CREDENTIAL` is judged once, by `card.edge` | The resolver judges it as well, by the same function, which reads nothing but the record and the constants of the run |

**Its place.** It needs tokens, which bring the field and three of the four classes. Nothing needs it.

**What is given up**

- *An answer to a stranger.* A request with an unknown number is only a dead letter.
- *Clearings, payments and advices by number.* They name the account or the approval as before. One under a wrong account is not noticed.
- *Secret numbers.* The input holds each beside its account, and eight digits can be tried.
- *A new number after an old one.* A place is settled once.
- *Limits and counts for each number.* An operator would have to read a second slot.
- *A change into this version during a year.* Accounts that were opened before would have no number in the list. A rule that gives them one could be written, for example a file of numbers beside the first image, and nothing would judge it.

**What would reopen the selection**

- *A second user of the engine that needs a key in front of the slot.* The third option of the first table would then pay for itself.
- *An engine that lets an operator read a second slot.* Numbers could have slots of their own, and one commit would cover them without a file.
- *A source that keeps a file of its own already.* The savepoint has one length to give, and the two would have to share it.
- *A rule that a lost card goes on under a new number.* The fifth table would then be decided the other way.
