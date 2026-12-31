---
node: card-year
---

# Decision: A Complete Statement, and Giving Back a Late Fee

**Below rules version 22 a late fee that is charged is never waived and never reversed (`../rules/rules-design.md` §6.6). From it on that rule does not hold: the issuer can waive a fee, and can correct what its own delay in crediting a payment has cost.** The earlier versions keep the rule, and every byte that follows from it.

*For the change.* 12 CFR 1026.10(c) obliges an issuer that credited a payment late to credit what it charged for that. Two reasons stood against a reversal: that money would rest on a time stamp that nothing can check, and that the due day would have to be found again. A stamp still moves no money here, and the record names the statement, which holds its due day. That there was no waiver had no source; it was not modelled.

*Against it.* A word that nobody can check still decides, now the issuer's instead of a stamp's: which payment it was, and on which day it should have counted. The proof can show that such a record is applied once and to the cent, never that it was deserved. A version that gives back late fees and no interest would need no such word but the name of the statement; in the first case below it would leave `2,442 + 763 = 3,205` cents with a cardholder who pays his next statement in full.

## Context

A periodic statement is the one paper a cardholder gets, and 12 CFR 1026.7(b) lists what stands on it. The statement of the versions before is one line of text with a part of that list (`regulation-z-gaps.md`, gap 7).

The two subjects belong together: a fee that is given back is a credit, and a statement shows each credit with its amount and its day. The rules are in `../rules/statement-design.md`. Amounts here are cents unless a dollar sign stands before them. A *missed statement* is one whose minimum payment was not met; its *place* is a slot of its own.

| Limit | Source |
|---|---|
| Contents of a statement, and the notices of what the minimum payment costs | 1026.7(b)(1) to (14); Appendix M1 |
| A payment counts from the day of receipt. An issuer whose delay caused a charge credits "the charges imposed" in the next billing cycle | 1026.10(a), (c) |
| A payment received within 21 days of the statement is not late for any purpose | 1026.5(b)(2)(ii)(A)(2) |
| A late fee is at most the minimum payment due immediately before it; one event brings one fee; a waived fee counts towards the higher amount of a repeat | 1026.52(b) with its comments |
| Totals of the year may, and need not, be lowered by what is given back | comment 7(b)(6)-5 |

## Decision Elements

**Gates**

- **G1, no change to the engine** (inherited, `intake-and-settlement.md`).
- **G2, earlier versions keep every byte and every text** (inherited).

**Weighted criteria**

- **C1, one mistake breeds no second**: major. An account that is put right ends where it would have been without the mistake, or the difference is stated.
- **C2, money rests on nothing that cannot be checked**: major. Where it rests on someone's word, the record says whose.
- **C3, no invented fact**: major. A line that a reader could take for evidence follows from the stream.
- **C4, an attack that can fail**: major. It lands with the area.
- **C5, room**: moderate. State is bounded, and a record reaches one slot.

## Options in the Domain

### 1. Where does the fuller text go?

| Option | Judgement |
|---|---|
| **A page for each statement, from this version on** | A stream prints what its version defines. No slot and no digest depends on it |
| A longer line | Cannot hold a list of purchases, nor the grouping the regulation asks for |
| A switch, for streams of every version | Two texts for each version, and gaps at the early ones |

### 2. What stands in place of a seller's name?

| Option | Judgement |
|---|---|
| **The merchant's number and category, and the statement that names are missing** | Keeps C3 |
| A name made from the number, or a directory of invented names | The paragraph would look met and would not be (fails C3) |
| The name from the clearing message | The right form for real messages. A generated stream has none |

### 3. The notices of the minimum payment

| Option | Judgement |
|---|---|
| **Warning and estimates, by the account's own formula, stored in the place** | Appendix M1 asks for that formula. Stored figures are under the digest |
| The same, computed when the page is written | A wrong figure is found only by comparing pages |
| The warning alone, or nothing | The paragraph is about the numbers |

### 4. What does late crediting change?

| Option | Judgement |
|---|---|
| **The issuer sends a correction that names the statement** | The issuer loses by its own word, and says so in a record of its own |
| The payment's stamp decides | Whoever can write a payment moves money by writing a date (fails C2); a fast clock charges a fee wrongly |
| Nothing | 1026.10(c) has no form in the card year |

### 5. Is there a waiver?

| Option | Judgement |
|---|---|
| **A record of the issuer, always for the whole fee** | A common event of a card account. The same record as a correction with another reason |
| A rule that waives the first fee in twelve cycles | A product feature that no source asks for |
| A part of a fee | An amount that can misfit in the record. Lost is the waiver that turns a repeat fee into a first one |
| None | Honest, and leaves the event out |

### 6. What does a correction undo?

A wrong fee stands in the next balance, raises the next minimum and turns the next fee into a repeat.

| Option | Judgement |
|---|---|
| **Everything the delay caused: the fee, every later fee, interest, and grace** | C1. One record for one mistake, and one rule, which an amount found wrong in a dispute needs as well |
| The fee and every later fee, without the grace period | The next cycle stays charged from its first day although nothing right was owed |
| The named fee | In N2 below 4,100 stay charged for a payment that was enough |
| A record for each fee | A forgotten record leaves a fee that nothing justifies |

A statement cut 1 February asked for 4,000. The payment entered two days late and cost 3,000. The next statement printed 6,990, the correction came after its due day, and the rate is 0:

| Case | Paid on the second statement | Fee charged for missing it | Judged again | Given back |
|---|---|---|---|---|
| N2 | 3,990 | 4,100 | required 3,960: met, no fee | 7,100 |
| N3 | 3,959 | 4,100 | missed by one cent: 3,000, a first fee | 4,100 |

A waiver undoes nothing but its fee: that fee was right, and so is what followed from it.

### 7. How much interest goes back?

| Option | Judgement |
|---|---|
| **What the rules work out from the amount and the two days of the payment** | C1: the account ends as without the mistake, to the cent. It takes two more sums for each cycle, in the place, and a record that names the payment |
| An amount that the issuer states, at most what was billed after the statement | A smaller record. The amount is one more unchecked word (C2). Interest of the running cycle stays with the cardholder, and an account that carries its balance gets back interest that it owed anyway |
| None | Simple. The cardholder keeps the larger part of the damage |

**Which payments count when a later statement is judged again?** One that asked for too much is met by all payments up to the next cut. The other reading counts those by the due day alone. It would be stricter with a cardholder who was asked for a wrong amount, and it would give corrections and disputes two rules for one question. The statement whose payment was credited late asked for the right amount, so nothing that came after its due day counts for it.

### 8. What does a statement still ask for after something was given back?

| Option | Judgement |
|---|---|
| **The ordinary formula, without what is wrong or has gone back** | One formula. It decides whether the minimum was met, whether grace is kept, and the cap of the next fee |
| What was printed | An account that owes nothing can be asked for 3,000 |
| What was printed, at most what is left | Asks for interest that has already gone back |

### 9. Does a fee that went back make the next one a repeat?

| Option | Judgement |
|---|---|
| **A waived one does, a corrected one does not** | The first is permitted, against the cardholder. In the second there was no violation |
| Neither, or both | Kinder than the regulation asks, or a higher fee without a violation |

### 10. The mark for a missed payment

| Option | Judgement |
|---|---|
| **It stays on the cut statement, and a corrected statement counts as met for every rule** | A cut statement never changes |
| The correction clears it | Breaks that invariant |
| It stays and counts | A payment in time would be held against the cardholder |

### 11. A ceiling of the fee amounts

| Option | Judgement |
|---|---|
| **Two run parameters, 3,000 and 4,100 by default; a run above them is refused** | A guard against a slip. Not a legal limit: whoever sets the fee sets the ceiling |
| None | A mistyped fee runs for a year |

## Selection

**The page, the waiver and the correction are one rules version**, with the marked option of each table. It stands on version 8, holds for a whole run, and takes record kind 22, one slot kind with a place for each statement, and two run parameters. It takes no response code, no flag bit and no byte of an existing slot kind.

| Question | Answer |
|---|---|
| Who can give a fee back? | The issuer, by a record |
| What if the record comes too early? | It waits in its place |
| And twice? | The first of each reason counts |
| Can a waived fee be corrected later? | Yes: the correction gives back what followed from the fee |
| Does a correction ever charge? | No |
| Does a credit count as a payment? | No |
| Do totals of the year fall? | No. What goes back is a credit on the page of its cycle |
| Which fees are waived, and which payments held up, in a simulated year? | Shares that the generator invents |

**What the page leaves out for good in generated streams**, each a departure from its paragraph: sellers' names and places ((b)(2)); an address for billing errors ((b)(9)); a telephone number for credit counselling ((b)(12)(i)(E), (iv)); headings in bold, type, and likeness to the samples of Appendix G ((b)(6), (12)(iii), (13)); the statement of billing rights (1026.9(a)). Single payments are missing until a slot holds them; until then the page has their sum.

**What stays with the cardholder.** After a correction, nothing: he owes what he would owe without the mistake, or less. The one exception is a correction that would give back more than 42.9 million dollars of interest, the most that a place holds.

| Case | Given back |
|---|---|
| A payment of 100,000 enters two days late and is corrected ten days after its due day | the fee of 2,500 and 2,442 of interest; the running cycle is free |
| The same, corrected after the next due day, with a second fee | both fees and 2,442; the 968 of the running cycle are right |
| The wrong fee is left unpaid and corrected after the next due day | both fees, the interest, and the grace that was lost for them |

It is less where a balance was below 0 on some day, where a payment after the due day meets a statement that asked for too much, and where the payment that was held up had helped to pass the next test. The issuer bears the difference, since it made the mistake. After a waiver the interest that the fee bore until then stays with the cardholder.

**What it obliges.** What counted at each due test, the amount and the days of a corrected payment, and two sums for each cycle have to be in the table, since the judgement of a later correction reads them. A run that is killed between a mistake and its correction has to be tried. The generator needs a payer who knows what a statement still asks for after a credit; one who pays what is printed never meets it exactly.

**What it forecloses.** No run changes into this version in mid-year: the places change the size of the table.

**What would reopen a question.**

- The second: real clearing messages are converted.
- The fifth: a source on how often, and in what parts, issuers waive.
- The seventh: a slot holds single payments. The record can then name one of them, and an amount that no payment had is refused.
- The tenth: statements can be issued again.
