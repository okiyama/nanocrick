---
node: card-year
---

# Decision: Disputes

## Context

The card year posts every clearing in full, also one that is irregular, and flags it. Nothing follows from the flag, and a cardholder cannot object to a posting. This document decides how an objection is taken in, what an account need not pay meanwhile, and what comes back. The rules are in `../rules/disputes-design.md`.

**What an error here costs.** An issuer that misses its deadline has to credit the amount. One that charges a fee or interest for money the cardholder may withhold, or that gives back less than it took, breaks the regulation. All of these turn on single days.

Regulation Z (12 CFR 1026.13, and 1026.12 for cards) fixes much of it:

| It fixes | Source |
|---|---|
| Seven kinds of billing error, each about a periodic statement | 1026.13(a) |
| 60 days for the notice, 30 for the acknowledgement, two complete billing cycles and at most 90 days for the answer | 1026.13(b)(1), (c) |
| No credit is taken back after that time; a creditor that did not comply credits | comment 13(c)(2)-2 |
| The disputed amount and its charges may be withheld, without a fee and without loss of grace on the rest | 1026.13(d)(1); comment 13(d)(1)-3 |
| An error found is credited with the finance and other charges that belong to it | 1026.13(e)(1) |
| After a denial the account gets the time to pay without interest that it would have had | 1026.13(g)(2); comment 13(g)(2)-1 |
| The same error raised again creates no new duty | 1026.13(h) |
| Unauthorized use costs the cardholder at most $50, whenever it is told | 1026.12(b); comment 12(b)(3)-3 |

It leaves open how a charge that belongs to an amount is found, which payments count when a test is made again, and what happens to interest on the day grace changes.

## Decision Elements

**Gates**

- **G1, no change to the engine** (inherited, `intake-and-settlement.md`). A record reaches one slot, and only settlement joins slots.
- **G2, earlier versions keep every byte** (inherited).
- **G3, bounded state** (inherited). Everything a dispute needs is in a number of slots that the run parameters fix.

**Weighted criteria**

- **C1, resilience**: major. A kill between two days must lose neither a deadline nor a credit, and a table shows whether a deadline was kept.
- **C2, exactness**: major. Integers, and a credit that an independent program can check without a tolerance.
- **C3, an attack that can fail**: major. A program that is wrong by one day or one cent is caught.
- **C4, in doubt for the cardholder**: major. Where the table cannot say what a charge would have been, the smaller charge is kept.
- **C5, the thinnest complete slice**: moderate. A dispute can begin and end in every way that the regulation names.
- **C6, bytes left for other areas**: moderate.

## Options in the Domain

### 1. What is a dispute in bytes?

| Option | Judgement |
|---|---|
| Fields in the APPROVAL slot | No room for the days, the credits and the state, and one approval can have several disputes |
| **A slot kind of its own, `D` slots per account** | 64 bytes per claim, and no byte of another slot. Eight bytes stay free for the network's side (C6). The price is a bound on claims, which has to be visible (question 2) |
| One slot for every approval | Nearly twice the table, almost all of it empty, and still one dispute per approval |

### 2. What happens to a claim that finds no place?

| Option | Judgement |
|---|---|
| Dead-lettered when it arrives | The claim is counted, but the cardholder's money is gone (fails C4) |
| **The run is refused at its start when an account has more claims than places; a record beyond the last place is dead-lettered** | The manifest says how many claims the busiest account has, so a stream that would lose one does not begin |
| A place is used again when its dispute has ended | A finished dispute is still needed: later credits rest on it |

### 3. What does a claim name?

| Option | Judgement |
|---|---|
| The approval | A purchase that clears in parts has several postings with several statements and several times of 60 days |
| **The part, with its day and its statement** | What a cardholder reads on a statement. The rules check it against the part's bit and the days of the statements; the rest is the claim's word |
| The part alone, with its day kept in the table | 32 days per approval. No slot has the room (C6) |

### 4. Which kinds of billing error?

| Option | Judgement |
|---|---|
| Unauthorized use, and goods not delivered or not as agreed | The two about a purchase |
| **These, and a payment that was not credited** | The third moves money in the other direction: what a cardholder has paid meets a minimum (C5) |
| All seven | The others need a description, an address or a conversation, which no record has |

### 5. How do related charges come back?

| Option | Judgement |
|---|---|
| The fee and the interest of the first statement that shows the amount | Leaves what these charges caused later |
| A share of every charge, by the size of the amount | An account that would have owed nothing still owes something, and shares need rounding (fails C2) |
| **All statements judged again as if the amount had never been charged** | One rule for fees and interest. It has an end, the last statement, and needs only what the slots hold |
| The whole year run again from the stream | Exact in every case. Settlement has no stream, and what had been printed would change |

### 6. Which payments count when a statement is judged again?

| Option | Judgement |
|---|---|
| Those credited by the due day | STATEMENT has no byte left for a second total |
| **All of the cycle** | The table has this total. The error is in the cardholder's favour (C4), and only on statements that a credit has lowered. The price: who pays late and has a dispute beside it can get back interest that the late payment alone would have cost (`../rules/disputes-design.md` §7.4) |

### 7. What does the disputed amount cost while the claim is open?

| Option | Judgement |
|---|---|
| Interest as before, given back with a credit | Lawful for an account that was already charged. One that had grace would lose it on money it need not pay |
| No interest on any disputed amount | A claim would be a way to stop interest that was running |
| **None if the account had grace at the notice, and as before if it had none** | It is the line that the comments draw for the time after a denial. One bit remembers it |

### 8. When does the time of the issuer end, and who gains from a missing TICK?

| Option | Judgement |
|---|---|
| Days counted from the TICK that finds the record | A lost TICK turns an answer in time into a late one |
| **The day of the record's own timestamp, inside the days of the step** | Right in both directions when TICKs are missing. A false timestamp gains at most the length of the step |

### 9. Are the network and the merchant's bank part of it?

| Option | Judgement |
|---|---|
| Yes | Another set of deadlines and money positions, whose sources are not all open to be read |
| **No** | The issuer's duties to the cardholder do not depend on them. Eight bytes and the day of each credit are ready |

## Selection

**Disputes are rules version 11**, with the marked option of each table. The version stands on version 8 and holds for a whole run.

| Question | Answer |
|---|---|
| Does a cardholder who withholds a disputed amount ever pay a late fee for it? | No, whatever the verdict is |
| Does withholding cost grace on the rest? | No, if the rest is paid in full |
| What does silence cost the issuer? | The whole disputed amount with its charges |
| What does a cardholder owe who never paid, had one purchase and disputed it? | Nothing after a credit, however many statements were missed |
| What if the fee would have been charged anyway? | It stays |
| Can a purchase be disputed twice? | Another part, or for another reason, yes; together never for more than was posted |
| Can a claim be taken back? | Yes. It can then be made again |
| What if the same money is claimed again after a denial or a withdrawal? | The later claim takes over from the earlier one, and claims that are open at once add up. The money comes off a statement and out of the interest once |
| What if something else has credited the purchase before a dispute ends? | The ending credits at most what is left |
| Is a past-due mark cleared by a credit? | No. It says what the test of its day found |
| How much of unauthorized use does the cardholder bear? | Nothing |

**What it obliges.** Settlement has to judge every cut statement of an account again at each credit, up to 122 of them, from the slots alone. A checker needs the same arithmetic in a program of its own. Both due tests of version 8 read what is in dispute.

**What is given up.** Four kinds of billing error; claims and defences against the merchant under 1026.12(c), for good, since no record says where a purchase was made or what a merchant answered; letters, explanations and copies of evidence. The issuer gives back a little more than the exact amount in six cases, which `../rules/disputes-design.md` §7.4 lists and bounds.

**What it forecloses.** A run cannot change into this version in mid-year, because the table has other slots. An ended dispute is final, so an issuer cannot take a credit back when the merchant credits the same purchase later; the rules for merchant refunds have to bring that.

**What would reopen a question.**

- The third: the table comes to hold the day and the amount of every part.
- The sixth: STATEMENT gets room for the payments up to the due day.
- The ninth: merchant refunds and the network's side exist, and a rule is needed for money that comes back twice.
- The past-due mark: something is to report a delinquency from it. The mark is then corrected first.
- Two payments of one day and one amount, which a claim cannot tell apart: the claim record is changed for another reason. An ordinal has room in it.
