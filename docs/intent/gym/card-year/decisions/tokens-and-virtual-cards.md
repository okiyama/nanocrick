---
node: card-year
---

# Decision: Numbers That Stand for the Card

## Context

An account of the card year is its slot. A request names it by that slot, and up to rules version 10 nothing on it says that the cardholder showed anything but the card.

Two kinds of number stand for a card in life, and different parties keep them:

| | Token | Virtual card |
|---|---|---|
| Kept by | the network | the issuer |
| Good | in one place: a phone, one merchant's file, or online checkout | within limits that its owner chose: an amount, one merchant, one use |
| When it is not good | the network says so, whoever the issuer is | the issuer says so as part of its decision |

The difficulty is reach. A purchase by a token concerns the token, which says whether the number is good, and the account, which says whether there is credit. A record reaches one slot, and the answer leaves while the record is handled. The facts about the number must therefore be in the account's slot, in a constant of the run, or in a second slot that the engine would let an operator read.

A second fact limits every option. **The stream already names the account.** The engine finds the slot from the record before any operator runs, so an operator can check that a number belongs to the account and cannot find the account from the number.

**What the public texts give.** One card network's rule books, read as text, let the network hold the mapping of tokens and make it validate a token's cryptogram when there is one, confine the token of a device wallet to the purpose it was made for, bind a token on a merchant's file to that merchant, and say that a virtual account has no plastic and cannot be read electronically. They know a virtual number that is good once, which the issuer marks in its answer to the merchant. They describe no layout of a number, no limit by amount or merchant and no answer code for a number that is not good. The framework in which the networks describe tokens was not opened. `../rules/tokens-design.md` §14 has the places.

**Words.** *Token*, *virtual card*, *class*, *credential* and *amount left* are those of `../rules/tokens-design.md` §1. Settlement step, approval and barrier are the words of `../rules/rules-design.md`.

## Decision Elements

**Gates**

- **G1, no change to the engine** (inherited, `intake-and-settlement.md`).
- **G2, earlier versions keep every byte** (inherited).
- **G3, state bounded by the run parameters.** An account slot has sixteen bytes left for this.
- **G4, the verdict on the number exists before the credit decision on the same record.** A request is answered once.

**Weighted criteria**

- **C1, resilience**: major. After a kill a number is as good, as spent or as ended as it was.
- **C2, an attack that can fail** lands with the area: major. Numbers in the wrong place, ended and used up have to be in the stream, and an outcome has to change when they are believed.
- **C3, the thinnest complete slice**: major. Complete means issue, use, misuse and end, for both kinds.
- **C4, nothing is claimed that is not done**: major. A number that hides nothing must not read as one that does.
- **C5, a payments specialist finds the shape familiar**: moderate.

## Options in the Domain

### 1. Where does a credential live?

| Option | Judgement |
|---|---|
| **In the account's slot** | The request reaches it, one image holds it with the credit it belongs to, and a kill can lose it, which is what has to be tested (C1, C2). Room for two tokens and one virtual card per account |
| In a directory that is constant for the run | Many credentials for each account. A mapping could then never be lost, only its switch, and the run would need a second input file. The amount left on a virtual card has no place in it (C2) |
| In a slot kind of its own | As many as wanted. An operator would have to read, and for a virtual card write, a second slot (G1) |
| Nowhere: say that every number was resolved before the stream | Honest, and the hop stays a label (C3) |

### 2. What does the number say?

| Option | Judgement |
|---|---|
| **It contains its account** | Every party computes it, so a wrong digit, a wrong issuer and another account's number are found without a table. Anyone can read the account off it, which a real token exists to prevent; the rules say so wherever numbers are described (C4) |
| It is drawn at random and stored | Closest to life. 54 bits for each credential do not fit (G3) |
| There is none; the record says "second credential of this account" | Nothing about a number could be wrong (C2) |

### 3. When is a virtual card used up?

| Option | Judgement |
|---|---|
| **When the issuer approves, for good** | Two requests in one window cannot spend one amount twice. A lower charge, an expired hold and a reversal give nothing back, and the cardholder bears that |
| In the settlement step | Both requests of a window are approved, so "single use" would be untrue |
| When the issuer approves, and corrected later | What an issuer would do (C5). Each approval would have to keep the number it came under, and no byte of it is free for this area |

### 4. Who notices that a number has expired?

| Option | Judgement |
|---|---|
| The operator, by the record's own time | The rules let no timestamp of a request decide anything. A false one would revive a dead number |
| **The settlement step** | Operators see "active" or "ended", and position in the stream decides, as it does for payments. When a step is missing, a number lives until the next one |

### 5. Who answers when the issuer is late?

| Option | Judgement |
|---|---|
| The network, for tokens and virtual cards alike | It would approve what the owner has forbidden, since the controls are the issuer's bytes |
| The network with a copy of the controls | A second account of the same money, which has to be reconciled |
| **The network for a token; it declines a virtual card** | The network answers for what it keeps. The holder of a virtual card is declined on a day when the issuer is silent |

### 6. How does a token prove itself?

| Option | Judgement |
|---|---|
| **As the card does, by the keyed value of the request** | The value already covers the field in which the number stands. A value made for the card, for another token or for another amount is wrong, without a second layout |
| Every use of a token carries a value, on a merchant's file too | Stronger, and near to what phones do. It would change what version 10 asks of a stored number |
| By nothing | A number copied from one record would pay in another |

## Selection

**The marked option of each table is rules version 12**, on top of version 10. The rules are in `../rules/tokens-design.md`.

**Why these belong together.** The number, its state and the money it may spend stand in one slot, so one write changes them with the decision, and one image brings them back. Each party keeps its own half of the bytes, which decides who can answer for what when the other is silent.

**Its place.** The area needs the entry mode of a request, which says where a token was shown, and the keyed value, which proves it. Therefore it comes after the front of the path. It needs a network that answers for itself, and so it comes after stand-in.

**What is given up**

- *Hiding the account.* The number contains it, and the record names it as well. The pipeline checks a number and exchanges none.
- *The owner's limits as protection.* Whoever reads the account off a virtual card can ask without the number, and no limit applies. The limits bind a merchant that uses the number it was given.
- *Silence towards a stranger.* A wrong value tells its sender nothing, and nothing tells him whether a device wallet token is good. But a virtual card may be typed in without proof, so one cent shows whether its number is good: approved, or refused as a bad number. To close this, every use of a number would have to prove itself, and a virtual card could no longer be used by telephone, in a merchant's file or at an unconfirmed checkout.
- *The money of a cancelled purchase.* What a virtual card approved is gone for good, in every case.
- *A second virtual card*, a third token, or a new number after an ended one.
- *Suspending a number.* A word only moves forward. An account that is blocked is a matter of the account.
- *Ending the card's own number*, as after a loss.
- *What a charge says.* A clearing names no number, and it is posted in full even above the limit of the virtual card.
- *A change of version during a year.*

**What would reopen the selection**

- *Card numbers that are resolved in front of the engine.* Numbers could then be random, and the first two losses would go away.
- *A mark on the approval that says which number it came under.* An amount could then come back.
- *An engine that lets an operator read a second slot.* Credentials could have slots of their own, with the same rules.
- *The networks' own framework for tokens, opened and free to follow.*
