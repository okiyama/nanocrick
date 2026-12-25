---
node: card-year
---

# Decision: The Front of the Path, How a Card Was Presented

**Status: draft for decision. Nothing described here is built, and no option is chosen until Julian chooses it.**

## 1. Context

Today a purchase is an event of the generator. An authorization request says which account, how much, which merchant and which issuer. It does not say whether a chip was read, a stripe was swiped or a number was typed, and nothing in it could show that the card was there at all. In the parent's table of hops (`../card-year-design.md` §5) the rows "Card or wallet" and "Terminal or online checkout" are absent. This area makes them *simplified*: present under house rules.

The question is how deep to model each step before the acquirer, so that the request carries true facts about three things: how the card was read, whether a cryptogram was present and valid, and what came of authenticating the cardholder online. A certified terminal is not the goal.

"True" needs care, because the pipeline sees only the request. A terminal can write "chip" into a request whatever happened at the counter. So this draft keeps apart what a request *claims* and what it *proves*.

| Word | Meaning here |
|---|---|
| Presentation | How the card reached the merchant: one of the six entry modes of §4 |
| Evidence value | Eight bytes that only the holder of a key can compute over one request. It stands for the card's cryptogram, or for the value an online authentication yields |
| Proven | Of a request: its evidence value is present and correct for this request |
| Claimed | Of a request: it carries no evidence value, and its entry mode does not ask for one |
| Refused | Of a request: its evidence value is wrong, or its presentation contradicts itself |

*Leg*, *intake*, *window*, *settlement step* and *approval* are used as `../rules/rules-design.md` §1.1 defines them.

**Sources**

| Source | State | Used for |
|---|---|---|
| Secure Payment Confirmation, W3C Candidate Recommendation Draft, 30 November 2026, §9.1 (https://www.w3.org/TR/secure-payment-confirmation/) | opened | what the party that checks an online confirmation has to compare |
| Payment Request API, W3C Candidate Recommendation Draft, 17 November 2026 (https://www.w3.org/TR/payment-request/) | opened, scope section | where the browser's part ends |
| RFC 2104, HMAC, §5 (https://www.rfc-editor.org/rfc/rfc2104) | opened | the evidence value and its truncation |
| `moov-io/ftdc-from-tap-to-auth`, commit `ba03058` | opened; secondary | what a small terminal has to contain |
| EMV Books 1 to 4, the contactless books, EMV 3-D Secure; the networks' operating rules | reported, not opened | names only |

No text that could be opened governs entry modes or the card's cryptogram. Those are house rules of the card year, and none is evidence of what a real terminal, card or network does.

## 2. Criteria

In the project's order.

- **K1, resilience before performance before breadth.** After a kill, every recorded fact and every refusal comes back exactly.
- **K2, earlier rules versions keep every byte.** The area is a rules version of its own, the next free number when it lands.
- **K3, the thinnest complete slice first.** Complete means that each of the three facts is carried, can be wrong, and changes an outcome when it is.
- **K4, an attack that can fail lands with it**: *malformed and contradictory entry data* (`../card-year-design.md` §6, area 10).
- **K5, state bounded by the run parameters.**
- **K6, reach.** An operator sees one record and the slot bytes it owns. Bytes are scarce and most are held for other areas.

K4 bites hardest here. A fact that the generator writes and nothing checks cannot be wrong in any way a comparison would notice.

## 3. The Questions

### Question 1. How deep is the model of card, terminal and checkout?

**1A. Leave it out and say so.** The rows stay absent. The documents state that every request is taken as genuine and that the path begins at the acquirer.

**1B. Labels.** The generator draws an entry mode, a flag "cryptogram valid" and an authentication result, and writes them into the request. The pipeline carries them.

**1C. An outcome model with evidence.** The generator plays each presentation as a short sequence of outcomes: what the card and terminal can do, whether the chip read worked, whether the shopper confirmed. It keeps the outcome, not the dialogue, and computes an evidence value where a real card or authenticator would. The pipeline checks the value.

**1D. A protocol simulator.** A card and a terminal exchange commands, choose an application and encode tag-length-value data. A checkout exchanges authentication messages. An adapter turns the result into records.

| | 1A, left out | 1B, labels | 1C, outcomes with evidence | 1D, protocol |
|---|---|---|---|---|
| Shows | nothing new; honest | statistics by entry mode | a forged or altered request is refused, and a claim is told from a proof | what payments engineers recognise from a terminal |
| Bytes | none | 2 in the payload, 1 in a slot | 10 in the payload, 1 in a slot | as 1C, and variable-length data in the coat-check slab if it is to be kept |
| Stream | unchanged | new draws per purchase | new draws, and one keyed hash per request | a second program before the generator, or a much larger one |
| Oracle | unchanged | copies a byte | computes the value itself | as 1C; the dialogue needs an oracle of its own |
| Invariants | none | the byte is a defined value | a refused presentation is never approved | as 1C |
| Attack | none | a stub that carries bytes passes | altered, borrowed and missing evidence; contradictions | as 1C, and hostile card data against a parser |
| Engine | as it is | as it is | as it is | as it is for the records. The kill schedule and the simulator do not reach the new program |

1D costs most and adds least to the engine's claims. The engine never parses variable-length data (project invariant 7), so the dialogue would live outside everything the attacks cover. Its rules are in books that could not be opened, so its fidelity could not be checked either. The teaching implementation shows the size of the first step: a reader, application selection, data-object lists and record reading, and its own documents call the model simplified and the terminal not ready for production. Its issuer reads the card number out of the chip data and does not check the cryptogram.

**Recommended: 1C.** This is the depth of each step under it:

| Step | Depth | The fact it yields |
|---|---|---|
| Choice of dip, tap or swipe | outcome, from what card and terminal can do | entry mode |
| Chip or contactless read fails | outcome: another try, or a swipe | entry mode; every card here has a chip, so a swipe *is* the fallback |
| Application selection, data-object lists, contactless kernels | none | — |
| Card authentication towards the terminal, terminal risk checks, floor limits | none: every request goes online | — |
| The card's cryptogram | a keyed hash under a house rule, **not** the EMV algorithm | evidence value |
| PIN, signature, unlocking a device | none, and said so | — |
| Magnetic-stripe data and its static code | none: a copied stripe carries the same code, so the code could not tell a copy | a swipe is only ever a claim |
| Browser checkout | outcome: the shopper confirms payee and amount, or leaves | entry mode; no request when the shopper leaves |
| Online authentication | outcome: not tried, tried without a result, succeeded, failed | the claim and, on success, an evidence value |
| Authentication messages, challenge screens, device keys | none | — |
| Wallet on a phone | a contactless presentation; that a *token* was read belongs to area 9 | entry mode |

The wallet row departs from a list that names "wallet token" as an entry mode of its own. How a card was read and what was read are two facts, and one field cannot hold both.

### Question 2. Who decides whether the evidence is valid?

**2A. The generator,** which writes "valid" or "invalid". This is 1B by another name: pipeline and oracle would both copy the answer.

**2B. An adapter before `ingress.bin`,** which checks the value and writes a flag. The operators stay free of cryptography.

**2C. `card.edge`,** on each authorization leg. It recomputes the value from the record and a run constant, and passes the result on in scratch byte 0.

**2D. `card.network` and `card.issuer`, each for itself,** as two parties would.

| | 2B, adapter | 2C, edge | 2D, each party |
|---|---|---|---|
| Bytes | a flag; the value is lost, or kept unchecked | scratch byte 0, which `card.edge` may own at index 0 and does not use | none more |
| Stream | the hashed file holds a verdict | the hashed file holds the evidence | as 2C |
| Oracle | reads a flag | recomputes | recomputes |
| Attack | kills, fault sweeps and topologies never touch the check | the check runs under all of them | as 2C |
| Engine | as it is | as it is; `card.edge` still reads no slot, and it writes only after it can no longer reject | as it is |
| Cost | none per record | one keyed hash per authorization leg, unmeasured | two on the deciding leg |

2C departs from the proposed house rule that the check happens at the ingress boundary and the hot path sees a flag. That rule keeps the hot path cheap, but it moves the one thing worth attacking out of reach. `card.edge` is the pipeline's own boundary, and the operators after it still see only a small result.

2D is closer to life, since network and issuer hold keys of their own. In one process both would run the same function on the same bytes and could not disagree.

**Recommended: 2C,** with the cost reported in `RESULTS.md` beside the version before it.

### Question 3. What does a failed or missing proof change?

**3A. Nothing.** The facts are recorded on the approval for later areas, and the credit decision ignores them.

**3B. A refused presentation is declined.** A claimed one is judged on credit as today, and recorded as claimed.

**3C. A policy per entry mode.** Limits or refusals differ between chip, swipe, keyed and online.

| | 3A | 3B | 3C |
|---|---|---|---|
| Bytes | 1 on APPROVAL | the same, and one response code | the same, and run parameters per mode |
| Stream | as Question 1 | the model in the loop must know refusals, so that no clearing follows one | the same |
| Invariants | a defined value | no refused presentation has a hold in a well-formed stream | the same, and limits |
| Attack | only the oracle sees an error | a forged request changes balances, so money shows it | as 3B, with many more edges |
| Engine | as it is | as it is | as it is |

**Recommended: 3B.** 3C belongs with stand-in, whose draft already defers limits by entry mode to this area.

### Question 4. What stops an evidence value from being used twice?

**4A. The value covers the request number.** Copied to another request, it no longer fits. Copied with its own request, it is a repeat, which the decision log already recognises. No state is needed.

**4B. The value covers a counter kept by the card,** and the account remembers the highest one seen. This is the shape of a chip card's transaction counter. It needs two bytes in the issuer's zone of AUTH, where only `6..8` are free and held for the rest of the account. It also needs a rule for requests that overtake each other.

**4C. Reuse is not detected,** and the documents say so.

4A is unlike life: a card does not know the issuer's request number. It gives the right outcome for the wrong reason, and a reader has to be told. 4B is the honest mechanism and costs scarce bytes.

**Recommended: 4A first.** Two payload bytes stay reserved for the counter.

## 4. Recommended First Slice

One rules version, made of 1C, 2C, 3B and 4A.

**Payload of `AUTH_DECIDE` and `AUTH_RECORD`.** The range `16..32` is held for stand-in, whose draft uses `16..20`. This slice takes the rest, which the rules leaf would have to grant.

| Payload off | Type | Field | Meaning |
|---|---|---|---|
| 20 | u8 | `entry_mode` | 1 chip, 2 contactless, 3 swipe, 4 keyed, 5 card on file, 6 online checkout |
| 21 | u8 | `evidence` | bit 0: a value is present; bits 1 and 2: online authentication, 0 not tried, 1 tried without a result, 2 succeeded |
| 22 | 2 × u8 | — | zero; kept for the counter of 4B |
| 24 | 8 × u8 | `evidence_value` | zero when bit 0 is clear |

**The value** is the first 8 bytes of HMAC-SHA-256 over a fixed-length message: a label for "card" or "online", the entry mode, the account slot, the approval slot, the amount and the merchant. RFC 2104 §5 allows truncation to the leftmost bits, but recommends keeping at least half the hash and at least 80 bits. Eight bytes are fewer. The key is a run parameter that stands in the manifest for anyone to read. So the value shows that two programs agree about evidence, and is no claim of security.

The key cannot be derived from `RUN_TAG`: the tag comes from a manifest that holds the hash of the stream, and the stream holds the values.

**What the online value covers** follows the shape of Secure Payment Confirmation §9.1, where the checking party compares, among other things, the payee, the total and the payment instrument with what it expects. The challenge and the origins have no counterpart here; the request number does their work.

**`card.edge`** dead-letters a leg whose `entry_mode` or authentication code is not in the list, whose unused bits or bytes `22..24` are not zero, or whose value is not zero while bit 0 is clear. Those are malformed. For every other leg it writes the result:

| Presentation | Value | Result |
|---|---|---|
| chip or contactless, authentication 0 | present and correct | proven |
| chip or contactless, authentication 0 | present and wrong, or absent | refused |
| swipe, keyed or on file, authentication 0 | absent | claimed |
| online, authentication 2 | present and correct | proven |
| online, authentication 2 | present and wrong, or absent | refused |
| online, authentication 0 or 1 | absent | claimed |
| any other combination | — | refused: it contradicts itself |

A contradiction is answered and not dead-lettered, because a well addressed request should get an answer that the table shows.

**`card.issuer`** gets one test after "route" and "open" and before "funds": a refused leg gets the next free response code, `DECLINED_PRESENTATION`. From the `AUTH_RECORD` leg it stores entry mode, authentication code and result in seven bits of APPROVAL byte `1`. That byte is held for the life of an approval, whose draft leaves it free under its recommendation.

**Generator.** Merchants get a kind, at a counter or online. New draws, under concern numbers of their own, choose the presentation, so accounts, times, merchants and amounts of purchase attempts do not move. A small share of requests comes from someone without the card: some carry a wrong value, some come honestly labelled as swiped or keyed. An online authentication that fails ends the checkout. No request is sent, and the manifest counts it.

**Invariants**

- On every approval with `legs` bit 0, in every stream: byte `1` holds a defined mode, authentication code and result, in a combination the table above allows. On every other approval it is 0.
- In a well-formed stream: no approval with result "refused" has response `APPROVED`. In other streams the two legs of a request may differ, and the invariant is not claimed.
- With the ingress: the stored byte is the one that the accepted `AUTH_RECORD` leg gives.

**What is given up**

- Entry mode is proven for chip and contactless only, and for online checkout after an authentication. Elsewhere it is what the terminal said. Someone who turns a chip request into a swipe and drops the value is believed, and the approval says "claimed".
- Every request goes online. A terminal that approves by itself, and a clearing without a request that follows from it, do not occur in a well-formed stream.
- A real card's counter, a copied stripe and a stolen but genuine card are not detected.
- `DECLINED_PRESENTATION` does not separate a wrong value from a contradiction. The ingress does.

**Place in the landing order.** This slice needs neither tokens nor a second party. It should land as an area of its own, after stand-in and the life of an approval and before disputes and tokens: a dispute about unauthorized use wants to know how the card was presented, and a token's cryptogram can use the same check. The acquirers and their positions stay the last area, as the parent has it.

**What follows it,** each a version of its own: stand-in that refuses what `card.edge` refused, with limits by entry mode (`card.network` can read scratch byte 0); the counter of 4B; the token's domain, with area 9.

## 5. The Attack That Lands with It

| Edge | Cases |
|---|---|
| Value | correct; each covered field changed by one; one bit of the value flipped; the "card" value on an online request and the reverse |
| Reuse | the value of an earlier request of the same account; of another account; the whole request repeated in the same and in a later window |
| Contradiction | every pair of entry mode and authentication code, with and without a value |
| Malformed | modes 0, 7 and 255; authentication code 3; each reserved bit; a value without its bit |
| Legs | the two legs of a request with different presentations |
| Order of tests | a refused request on an account that is not open, on a wrong route, and on one without credit |
| Money | a refused request for the last of an account's credit, then a genuine one for the same amount, which must be approved |
| Kill | between the legs of a refused request; directly after a commit that holds one |

The table of presentations is small enough to be run whole, not sampled. Values changed after the generator must have the record's CRC recomputed, or the host rejects the record before `card.edge` sees it.

**How it could pass while the feature is wrong**

1. **The check always says yes, and no stream notices.** If every value the generator writes is correct, a stub agrees with the oracle everywhere. *Prevention:* forged requests in the ordinary world; a floor on refused requests that credit alone would have approved; mutants that skip the check, compare only some of the bytes, or leave one field out of the message.
2. **Both programs compute the same wrong value.** The generator uses the oracle as its model, so one misread message layout could serve all three. *Prevention:* the message layout is written byte by byte in the rules leaf, with an expected value made by a third program; the hash itself is held to the published vectors of RFC 4231; and the oracle brings its own implementation.

## 6. What Only Julian Can Decide

1. **Is an outcome model with evidence deep enough for "swipe, tap or dip", with no card commands, no kernel and no authentication messages?** Recommended: yes. A protocol simulator would be a project beside the card year, outside what its attacks reach.
2. **May the pipeline check a house-made keyed hash in the hot path, labelled as neither EMV nor secure, instead of reading a flag set before it?** Recommended: yes, with its cost measured. A flag could never be wrong.
3. **May a request without proof, swiped, keyed, on file or online without authentication, be approved on credit alone?** Recommended: yes, and recorded as "claimed". Limits by entry mode come with stand-in.
4. **Does this slice move ahead of disputes and tokens, leaving the acquirers as the last area?** Recommended: yes.
5. **Does a failed online authentication end the checkout without a request?** Recommended: yes, counted in the manifest. The other choice is a request that says "failed" and is declined.
6. **May the area take payload `20..32`, held for stand-in, and APPROVAL byte `1`, held for the life of an approval?** Recommended: yes. Neither area's draft uses them under its own recommendations.
