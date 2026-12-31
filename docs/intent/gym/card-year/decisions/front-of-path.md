---
node: card-year
---

# Decision: A Request Can Be Forged

## Context

An authorization request says which account, how much, which merchant and which issuer. Up to rules version 9 it does not say whether a chip was read or a number was typed, and nothing in it could show that the card was there. Every request is genuine, and the path begins at the merchant's door.

Area 10 of the landing order puts the card, the terminal and the checkout before that door. The question is how deep. What the rest of the card year can use are three facts about a request: how the card was read, whether what a card would prove was there and right, and what came of authenticating the cardholder online.

"Fact" needs care, because the pipeline sees only the request. A terminal can write "chip" into it whatever happened at the counter. So a request *claims* some things and *proves* others, and a design that does not keep the two apart models nothing.

**What constrains the answer.** An operator sees one record and the slot bytes that it owns, and remembers nothing. A field that the generator writes and nobody checks cannot be wrong in a way that a comparison would notice. And since version 6 two parties answer requests: a check that only the issuer makes is no check on a day when the issuer is silent.

**What the public texts give.** One card network's rule book, read as text, obliges the issuer to have a chip's cryptogram and an online authentication value validated while the network answers in its place, and lets issuers in the United States approve a chip card that was swiped. It prints no layout of a cryptogram, no complete list of entry modes, and no answer that follows from a wrong proof. The specifications for chip cards and for online authentication were not opened. `../rules/front-of-path-design.md` §13 has the places and how each was read.

**Words.** *Proven*, *claimed*, *refused* and *evidence value* are those of `../rules/front-of-path-design.md` §1. Leg, window, approval and decision log are the words of `../rules/rules-design.md` §1.1.

## Decision Elements

**Gates**

- **G1, no change to the engine** (inherited, `intake-and-settlement.md`).
- **G2, earlier versions keep every byte** (inherited).
- **G3, state bounded by the run parameters.**
- **G4, no claim of security or of likeness to a payment card's algorithm.** What the card year makes itself says so.

**Weighted criteria**

- **C1, resilience**: major. After a kill every refusal and every recorded fact comes back exactly.
- **C2, an attack that can fail** lands with the area: major. A request that ought to be refused has to be in the stream, and an outcome has to change when it is not refused.
- **C3, the thinnest complete slice**: major. Complete means that each of the three facts is carried, can be wrong, and changes an outcome when it is, whoever answers.
- **C4, claims stay visible as claims**: major.
- **C5, a payments specialist finds the shape familiar**: moderate.

## Options in the Domain

### 1. How deep is the model of card, terminal and checkout?

| Option | Judgement |
|---|---|
| Nothing; say that every request is genuine | Honest, and the path stays without a beginning (C3) |
| Labels: a mode, a flag "cryptogram valid", an authentication result | The pipeline copies what the generator wrote. A program that only carries bytes passes every attack (C2) |
| **Outcomes with evidence** | The generator plays each presentation as a few outcomes and computes a keyed value where a real card or a confirmed checkout would prove itself. The pipeline computes it again. A changed, borrowed or missing value is found, and a claim is told from a proof (C2, C4) |
| A protocol: card commands, terminal menus, authentication messages | What an engineer of terminals would recognise. It would be a second program before the stream, outside everything that kills, faults and topologies reach, and written from books that were not read, so nobody could check its likeness (C3, G4) |

### 2. Where is the value checked?

| Option | Judgement |
|---|---|
| Before the stream, by the generator or an adapter that writes a flag | No operator hashes anything. The one thing worth attacking then happens where no attack reaches it (C2) |
| **`card.edge`, the pipeline's first operator** | It computes the value from the record and a constant, before anybody reads the account. What it lets through is let through for both parties that answer. Every authorization costs two keyed hashes (C1, C2) |
| `card.network` and `card.issuer`, each for itself | Nearer to life, where each has keys of its own. In one program both would run the same function over the same bytes and could not disagree, at twice the cost |

### 3. What does a missing or wrong proof change?

| Option | Judgement |
|---|---|
| Nothing; the fact is recorded | Only a comparison with the oracle sees an error, no balance does (C2) |
| **What had to prove itself and did not is refused; a mere claim is judged on credit and recorded as claimed** | A forged request that slips through takes credit, so money shows it (C2, C4) |
| Limits for each entry mode | The shape an issuer would want (C5). It needs counters, parameters and a place among the other limits, and stands on the option above |

### 4. Who refuses, and what does it cost the account?

| Option | Judgement |
|---|---|
| Nobody: the network judges its limits alone | A forged request needs only a silent issuer to be approved. The area would hold on good days (C3) |
| The issuer's part takes the network's approval back | The request is refused, but the network has counted it. Two or three forged requests use up a day's stand-in, and the genuine cardholder is declined |
| The network when the issuer is late, the issuer otherwise, each with a decline of its own code | The network's limits are safe. But the request is logged, moves the request numbers and counts toward a request limit, like every decline. Sixteen forged requests in one window silence the cardholder until the next settlement step, and one with the last number of the run does so for the rest of it |
| **Neither: a refused request is a dead letter at the first operator** | It touches no byte of the account, whoever would have answered. A wrong value takes nothing from the cardholder, neither money nor requests. The table does not show the try; the dead letters do (C1, C2) |

### 5. What stops a value from being used twice?

| Option | Judgement |
|---|---|
| **The value covers the request number** | On another request it is wrong; with its own request it is a repeat, which the decision log knows already. No state (G3). A real card does not know that number |
| A counter kept by the card, whose highest value the account remembers | What a chip card does (C5). Two bytes on AUTH, and a rule for requests that overtake each other (C3) |
| Nothing | A recorded value would pay for any later request of the same amount at the same merchant |

### 6. What becomes of an online authentication that fails?

| Option | Judgement |
|---|---|
| **The checkout ends, and no request is sent** | The shop does not ask for the money of a purchase that did not happen. The manifest counts it |
| A request that says "failed" and is declined | One more case for the operators, for a message that no shop has a reason to send |

## Selection

**The marked option of each table is rules version 10**, on top of version 9. The rules are in `../rules/front-of-path-design.md`.

**Why these belong together.** The check has to be in the pipeline to be attacked, it has to decide something to be seen, and it has to hold for both parties to be a rule at all. It has to come first, or being refused is itself a way to harm the cardholder.

**Its place.** The area needs neither tokens nor a second party before the network. A dispute about a purchase nobody made will want to know how the card was presented, and a token's proof can use the same check. Therefore it comes before both. Acquirers are not part of it: no rule here asks who sent the request to the network (`../card-year-design.md` §6).

**What is given up**

- *The forger who only claims.* Someone who says "swipe" or "typed" and brings no value is believed. The approval says that it was only claimed, and nothing else shows it.
- *The life of a card*: a purchase that a chip approves by itself, a PIN, a counter, a key for each card.
- *Likeness.* The value is not the cryptogram of a card, its key is printed in the rules, and it protects nothing.
- *An answer to a refused request.* No response code says that a request was refused, and the reason of its dead letters is that of a malformed leg. A genuine card whose value arrives damaged gets no answer either: a chip purchase of 5,000 cents at a faulty terminal looks to the shop like a message that was lost, where a code would have told it of a decline.
- *A bound on guessing.* Refused requests are counted nowhere in the account. A guess is right once in 2^64 times.
- *A cardholder safe from lockout.* A stranger who only claims needs no key: typed requests above the credit fill the log, move the request numbers and use a request limit up (`../rules/front-of-path-design.md` §5.4).
- *Speed.* Two keyed hashes for each authorization, whose cost has to be measured (`../proof/proof-design.md` §20.6).
- *A change of version during a year.* A leg of an earlier version says nothing about its presentation, and version 10 rejects it. A year runs under version 10 from its first record.

**What would reopen the selection**

- *A measured cost that the pipeline cannot bear.* The hash could then move to an operator with a stage of its own, which changes no outcome.
- *The specification of a card's cryptogram, opened and free to follow.* The value could take its layout; what is proven, claimed and refused would stay.
- *An area that brings limits by entry mode.* It builds on the fields as they are (`../rules/front-of-path-design.md` §11). It is also the first place where a flood of claims can be stopped.
- *An issuer that must see wrong values.* Counting them would need a counter apart from the cardholder's own requests, so that the count cannot be used against the cardholder.
