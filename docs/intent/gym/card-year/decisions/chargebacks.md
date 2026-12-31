---
node: card-year
---

# Decision: Chargebacks

## Context

An issuer that credits a disputed purchase bears the loss, unless it takes the money back from the merchant's bank. It also pays for purchases that were never validly approved, because the card year posts every purchase that a merchant claims. This document decides how the issuer takes money back, how the merchant's side takes it again, and what the cardholder sees of it. The rules are in `../rules/chargebacks-design.md`.

**What an error here costs.** Money for one purchase can come back by a dispute, a chargeback and a refund. A program that does not hold them against each other pays twice, or lets an amount vanish between two banks. A deadline that is missed by one day costs the whole purchase.

Published text fixes the shape and few of the figures:

| It fixes | Source |
|---|---|
| Only an issuer starts an exchange, and each message moves the money | the network's overview of the dispute cycle |
| An issuer may accept the merchant's answer and bear the loss | the same |
| How long an approval protects a merchant, and when a late claim has to be accepted all the same | the network's manual for processing transactions, 2.8 and 3.15.1 |
| After its deadline an issuer may not take a credit back from the cardholder | comment 13(c)(2)-2 to 12 CFR 1026.13 |

It leaves open how many days each side has for these grounds, what "in good standing" means, and what a cardholder is owed when an issuer contests a purchase without a complaint. The network's own guide to chargebacks is not public and was not read.

## Decision Elements

**Gates**

- **G1, no change to the engine** (inherited, `intake-and-settlement.md`). A record reaches one slot, and only settlement joins slots.
- **G2, earlier versions keep every byte** (inherited).
- **G3, bounded state** (inherited).
- **G4, no money twice and none lost.** For every order of events, the cardholder gets back at most what was posted, and the positions of the banks add up to 0.

**Weighted criteria**

- **C1, resilience**: major. A kill between an order and its answer loses neither, and a table shows how each exchange ended.
- **C2, an attack that can fail**: major. A program that is wrong by one day or one cent is caught.
- **C3, the cardholder is not worse off for a quarrel between banks**: major.
- **C4, the thinnest complete slice**: moderate. An exchange can begin, and end for either side.
- **C5, no invented source**: moderate. A figure that no public text gives is marked as a house rule and is a run parameter.

## Options in the Domain

### 1. How far does the exchange go?

| Option | Judgement |
|---|---|
| The order alone | The issuer always wins, and no position is ever moved back (fails C4) |
| **The order, and one answer or silence** | Either side can win, in whole or in part |
| On to arbitration | Somebody has to rule. A stream could only assert the ruling |

### 2. Who sends the order?

| Option | Judgement |
|---|---|
| Settlement, in the step that credits the dispute | Never late, never lost, never wrong: there is nothing to attack (fails C2) |
| **The issuer's desk, by a record that settlement checks** | An order can be late, lost, repeated or for too much, and a credit that nobody recovered stays visible |

### 3. On what grounds?

| Option | Judgement |
|---|---|
| A credited dispute | Leaves the purchases that were posted without a valid approval with the issuer |
| **That, and the want of an approval** | The table holds what is needed to judge both |
| Every reason of the network | The others need evidence that no record has |

### 4. Where does an exchange live?

| Option | Judgement |
|---|---|
| In the free bytes of the DISPUTE slot | An exchange for want of approval has no dispute |
| **A slot kind of its own, `H` slots per account** | One layout for both grounds. The price is a longer table, and so a version for a whole run |

### 5. When is a late claim contestable?

| Option | Judgement |
|---|---|
| Always | The published rule has the issuer accept it if the account can honour it |
| **Only when the account is past due and the amount does not fit into its open-to-buy, both on the day of the posting** | The published rule, with a definition of both conditions. Four bytes on the approval keep the finding |

### 6. What does the cardholder owe while the issuer contests a purchase by itself?

| Option | Judgement |
|---|---|
| Nothing: the credit is given with the order | If the merchant's side wins, the purchase has to be charged a second time |
| Everything, as if nothing had happened | The day of the merchant's silence decides about a late fee and about grace (fails C3) |
| **The purchase, but no due day asks for it** | A late fee and grace do not depend on the exchange. Interest runs on |

### 7. The money is also in an open dispute. Who credits it?

| Option | Judgement |
|---|---|
| The exchange, when it ends | The dispute withholds the same amount a second time until it is decided, and its related charges are lost (fails G4, C3) |
| **The dispute, when it ends, whatever its verdict** | The money is credited once, with the charges that belong to it. The cardholder waits longer |

### 8. The merchant's side wins against a credited dispute. Who bears it?

| Option | Judgement |
|---|---|
| The cardholder, whose credit is taken back | Not allowed after the issuer's deadline. Before it, two rules for one event |
| **The issuer** | Lawful on every day, and the answer changes nothing for the cardholder (C3) |

### 9. What if the issuer holds more than it credited?

| Option | Judgement |
|---|---|
| It keeps it | The issuer gains from a refund (fails G4) |
| **It goes back to the merchant's bank, in the step that finds it** | Every position follows from the purchases alone, so a checker can add it up |

### 10. By which day does a message count?

| Option | Judgement |
|---|---|
| By its own timestamp, as a claim does | Right when TICKs are missing. The sender alone states it |
| **By the step that takes it in, as a payment does** | One rule for both messages. A lost TICK favours the sender, and two banks bear it, not a cardholder |

## Selection

**Chargebacks are rules version 23**, with the marked option of each table. The version contains version 11 and holds for a whole run.

| Question | Answer |
|---|---|
| How long has the issuer? | 60 days from its credit, or from the last change of the approval. A house figure |
| How long has the merchant's bank? | 30 days, at most 50. A house figure |
| What does silence cost? | The whole amount of the order |
| What does an answer in time win? | What it asks for. What it leaves is given up |
| Can money be ordered again that an answer has taken? | No |
| Does a chargeback change the statement of a cardholder who disputed? | No |
| Does a contested purchase bear interest? | Yes, until it is credited |
| Does the credit return a late fee? | No |
| Can a denied dispute end with a credit? | Yes, when the merchant's side has given the money up meanwhile |
| Can a declined purchase that was claimed all the same be taken back? | Yes, in full |

**What it obliges.** Settlement visits every waiting order and every open exchange in each step. Both due tests read what is contested, and store what they left out. Disputes credit at least what the merchant's side gave up. Merchant refunds have to take back a credit that came twice, and acquirers have to let this area move their positions.

**What is given up.** Pre-arbitration, arbitration and compliance cases; reason codes, evidence, and fees between banks. A cardholder whose purchase is contested without a complaint is not told, and gets back neither interest nor a late fee that was charged before.

**What it forecloses.** A run cannot change into this version in mid-year. An exchange that has ended is final.

**What would reopen a question.**

- The first: a use for a second round, with a source for how it is decided.
- The figures: the network's guide becomes open to be read.
- The sixth: a published text on what a cardholder is owed when an issuer contests a purchase by itself.
- The eighth: a wish to follow issuers that correct a credit before their deadline.
- The tenth: the PARTY slots come to show what a lost TICK costs a bank.
