---
node: card-year
---

# Decision: Tokens and Virtual Card Numbers, Numbers That Stand In for the Card

**Status: draft for decision. Nothing described here is built, and no option is chosen until Julian chooses it.**

## 1. Context

Today an account is its number: a leg names the account's slot and no card number exists. In the parent's table of hops (`../card-year-design.md` §5) the row "Card or wallet" is absent. This area makes it *simplified*: present under house rules. It is area 9 of the landing order (§6 there), after stand-in, whose answers it must fit, and beside the front of the path, which says how a card was read (question 5 of §6 below).

Two things stand in for a card number, and different parties keep them:

| | Token | Virtual card number |
|---|---|---|
| Kept by | the network | the issuer |
| Restricted to | one *domain*: a device wallet, one merchant's file, or online checkout | *controls*: one merchant, one use, an amount |
| Must be settled | before the issuer decides | as part of the issuer's decision |
| A failure means | the number is not good here | the account's owner did not allow this |

The difficulty is reach. A purchase made with a token concerns the token, which says whether the number is good, and the account, which says whether there is credit. A record reaches one slot, and the answer goes out while the record is handled. So the facts about the number must be in the account's slot, in a constant of the run, or in a second slot that the engine lets an operator read.

Words are used as the leaves define them: *leg*, *intake*, *settlement step*, *effective TICK*, *approval* in `../rules/rules-design.md` §1.1, *barrier* and *clean* in its §7. Three more are used here:

| Word | Meaning |
|---|---|
| Credential | A token or a virtual card number |
| Presented number | The 16-digit number an authorization leg carries: the card's own or a credential's |
| Swap | Finding the account from the presented number |

**Sources.** EMVCo's public overview of payment tokenisation (https://www.emvco.com/?p=10888) says that a token replaces the card number, that its use is limited, for example to a merchant, a device or a payment scenario, and that a Payment Account Reference links a token's transactions to the card number behind it. It leaves implementation to others. The Technical Framework itself is "reported, not opened" (`../card-year-design.md` §8). No open source found defines virtual card numbers. Number layout, domains, controls and codes below are therefore house rules, and none is evidence of what a real network or issuer does.

## 2. Criteria

In the project's order.

- **K1, resilience before performance before breadth.** After a kill, a credential is as good, as spent or as ended as it was.
- **K2, earlier rules versions keep every byte.** The area is one more rules version, the next free number when it lands.
- **K3, the thinnest complete slice first.** Complete means issue, use, misuse and end, for both kinds.
- **K4, an attack that can fail lands with it**: tokens outside their domain or expired, bad check digits, a mapping created just before a kill (`../card-year-design.md` §6).
- **K5, state bounded by the run parameters.**
- **K6, reach.** The verdict on the number must exist before the credit decision on the same leg.

Held for the area (`../rules/rules-design.md` §12): AUTH `48..64`, and `secondary_value` and payload `32..64` of the authorization legs. No other draft of this folder claims any of them.

## 3. The Questions

### Question 1. Where does a credential live?

**1A. In the account's slot.** AUTH `48..64` holds the account's few credentials. A leg is addressed to the account, as today. The operators find the credential beside the figures of the decision.

**1B. In a directory that is constant for the run.** A second input file, bound by a hash in the manifest, lists every credential with its account, domain and controls. Operators hold it as a run constant. AUTH `48..64` keeps only what changes: two bits for each of up to 64 credentials per account.

**1C. In a slot kind of its own.** `P` CREDENTIAL slots per account, each with 64 bytes. The leg stays addressed to the account, and `card.network` reads the credential's slot as a second one.

**1D. Leave it out, and say so.** The row stays absent. The parent states that every purchase enters under the account's own identity, as if credentials had been resolved upstream.

| | 1A, account's slot | 1B, directory | 1C, own slot kind | 1D, leave out |
|---|---|---|---|---|
| Capacity | two tokens and one virtual card per account and run | 64 per account | `P` per account | none |
| Bytes | AUTH `48..64`, all of it | the same bytes, as bits; the amount left on a virtual card does not fit | a slot kind, so `slot_count` changes | none |
| Stream | one record kind that issues and ends a credential | the same kind, which only switches on what the directory already lists; the run is no longer a function of one file | the same kind, addressed to the new slot | nothing |
| Oracle | three words per account | a second input, and a wider interface | a slot kind and a parameter | nothing |
| Invariants | read from AUTH and egress | need the directory as well | read from the new slots | none |
| Attack | all that the landing order names; a mapping is state, so a kill can lose it | a mapping cannot be lost, only its switch | all | none. The claim that mappings hold stays listed as unproven |
| Engine | as it is | as it is | needs a leave to read a second slot for tokens, and to write one for the amount left on a virtual card (request 5 of `../engine/engine-design.md` §8) | as it is |

Two forms that look natural fail K6 or the base decision:

- *A leg of its own, addressed to the credential's slot.* Its verdict meets the decision only at settlement, after the approval has left in egress.
- *A token pipeline in front of this one.* It has its own savepoint, and `intake-and-settlement.md` rules out a second recovery point.

For tokens, 1C asks the engine for little: an operator reading, in another slot, bytes that it owns. Only that operator and the settlement handler write them, so the value read would still be a function of the stream under every partition. The engine's contract does not grant it today.

**Recommended: 1A.** It is small and holds every failure the area is about. 1C is the growth path; only the place of the credential changes, and not the tests made on it.

### Question 2. What does a leg carry, and who makes the swap?

The engine finds the slot from `domain_id`, before any operator runs. Whatever is chosen, **the stream already names the account**. The pipeline can check a swap; it cannot perform one.

**2A. A number that contains its account.** `secondary_value` holds 16 decimal digits: `9`, a class digit, five digits of issuer, eight digits of the account within its issuer, a check digit. `card.edge` recomputes the account and compares it with the leg's.

**2B. A number without meaning.** Numbers are drawn from the seed and stored beside the credential.

**2C. No number.** The leg says "credential 2 of this account".

| | 2A, contains the account | 2B, without meaning | 2C, no number |
|---|---|---|---|
| Bytes | none in a slot | 54 bits per credential: impossible with 1A | none |
| Stream | `secondary_value` | the same | one payload byte |
| Oracle | the same formula, written a second time | a lookup | nothing |
| Attack | wrong digit, wrong account, wrong issuer, wrong class | the same, and two equal numbers | none on numbers |
| Realism | anyone can read the account from a token, which a real token exists to prevent | closest | the hop is a label |
| Engine | as it is | with 1B or 1C | as it is |

**Recommended: 2A**, with its weakness stated wherever tokens are described: the number hides nothing. Results say that the pipeline *checks* the mapping and never that it *swaps* a token.

### Question 3. When is a virtual card used up?

**3A. At the decision, for good.** `card.issuer` lowers the amount left, or ends a single-use card, in the instant it approves. Nothing gives it back.

**3B. At settlement.** The step counts the window's approvals.

**3C. At the decision, corrected by settlement.** A reversal, an expired approval or a smaller clearing returns what was not spent.

| | 3A | 3B | 3C |
|---|---|---|---|
| Bytes | the credential's own | the same | also the credential's number on each approval, for which APPROVAL has no byte held for this area |
| Behaviour | two requests in one window: the second is declined | both are approved, so "single use" is false | as 3A, and the cardholder gets the rest back |
| Invariants | issued amount less amount left = the approved legs in egress that carry the number, at every barrier | the same, only at clean barriers | needs the approval's fate as well |
| Attack | two uses back to back, with a kill between them | shows the defect | every order of reversal, expiry and use |
| Engine | as it is | as it is | as it is |

**Recommended: 3A.** 3C can follow once the life of an approval has landed.

### Question 4. Who notices that a credential has expired?

**4A. The leg's own timestamp** is compared with the expiry at intake. The rules record a timestamp and let it decide nothing (`../rules/rules-design.md` §2.2). A leg with a false one would revive a dead token.

**4B. Settlement.** Each effective TICK ends the credentials whose last month is over. The operators then see only "active" or "ended", and position in the stream decides, as it does for payments.

| | 4A | 4B |
|---|---|---|
| Bytes | the expiry | the expiry; settlement writes the state |
| Stream | nothing more | nothing more |
| Oracle, invariants | a date test per leg; an expired credential looks active in the table | a pass per step; no expired credential is active at a clean barrier |
| Attack | false timestamps succeed | a missing TICK lets a credential live until the next one, visibly |
| Engine | as it is | as it is; the step already visits every account |

**Recommended: 4B.**

## 4. Recommended First Slice

One rules version, made of 1A, 2A, 3A and 4B.

**AUTH `48..64`**

| Off | Field | Owner at intake |
|---|---|---|
| `48..52`, `52..56` | two token words | `card.network` |
| `56..60` | `card_left`, `u32`: cents the virtual card may still approve | `card.issuer` |
| `60..64` | one virtual card word | `card.issuer` |

A *word* is a `u32`:

| Bits | Meaning |
|---|---|
| `0..3` | Kind. 0 none; in a token word 1 device wallet, 2 merchant's file, 3 online checkout; in the card word 4 reusable, 5 single use, 6 reusable at one merchant, 7 single use at one merchant |
| `3..5` | State. 0 never issued, 1 active, 2 ended |
| `5..12` | Last good month, counted from the month of `START_DAY`. The greatest range has fewer than 128 months |
| `12..32` | Merchant for the kinds 2, 6 and 7, otherwise 0. The generator's greatest merchant number fits exactly |

The halves follow the parties, so the chain keeps its three operators and its four partitions. The masks grow, in runs of this version only: `card.network` to `32..40` and `48..56`, `card.issuer` to `0..32` and `56..64`.

**Presented number.** `9 C IIIII AAAAAAAA K`:

- `C` is 0 for the card itself, 1 and 2 for the token words, 3 for the virtual card.
- `IIIII` is the issuer, and `AAAAAAAA` is `a div I`. This version refuses run parameters under which that needs a ninth digit.
- `K` is the public mod-10 check digit.

For account 41 of issuer 2 (`I = 4`) the card is `9000002000000106` and the first token `9100002000000105`.

**Records**

| Record | Content |
|---|---|
| Both authorization legs | The number in `secondary_value`; in payload byte `32` the *channel*: 0 the card itself, 1 device wallet, 2 merchant's file, 3 online checkout. If the front of the path has landed, its entry mode takes the channel's place: contactless, on file, online |
| `CREDENTIAL`, the next free record kind, addressed to AUTH | The number, never of class 0; an action, *issue* or *end*; kind, last good month and merchant; the amount limit as `primary_value`, which for a token is always `MAX_AMOUNT` and not kept |

`card.edge` dead-letters a leg whose number is malformed, has a bad check digit or belongs to another account, and a `CREDENTIAL` whose kind does not fit its class or whose merchant does not fit 20 bits. Such a number belongs to nobody who could answer.

**Issue and end.** *Issue* fills a word that was never issued; on any other it does nothing. *End* sets state 2 always, also on a word never issued. A word therefore moves only forward: a repeated record changes nothing, and after both records it is ended whichever came first.

**The decision.** The tests of `../rules/rules-design.md` §5.3 become:

| Order | Test | By | If it fails |
|---|---|---|---|
| 1 | route | `card.network` | 4, as today |
| 2 | class 1 or 2: the word is active, its kind equals the channel, and for kind 2 the merchant is the leg's | `card.network`, passed on in its scratch byte | `DECLINED_CREDENTIAL` |
| 3 | account open | `card.issuer` | 3, as today |
| 4 | class 3: the word is active | `card.issuer` | `DECLINED_CREDENTIAL` |
| 5 | class 3: the merchant fits, and the amount is at most `card_left` | `card.issuer` | `DECLINED_CONTROL` |
| 6 | credit | `card.issuer` | 2, as today |

Only an approval uses a virtual card up: `card_left` falls by the amount, and a single-use card ends. The two new codes come from the free ones, 5 to 14. The drafts for stand-in, the front of the path and a rule added mid-year want four of those ten.

**With stand-in.** `card.network` refuses a bad token before it looks at the timer, so that request uses no stand-in limit. It cannot see a virtual card's controls, which lie in the issuer's bytes. When the issuer is late, it declines class 3.

**Settlement.** An effective TICK ends every credential whose last good month is over. A clearing names its approval and carries no number, so it posts whatever has become of the credential.

**Generator.** New concerns draw the credentials and which purchase uses which number; purchases do not move. A merchant's token is bound to a merchant the account does buy from, otherwise it would hardly ever be used. Misuse is part of the ordinary world, as lack of credit is.

**Invariants added**

- At every barrier of every stream: each word has a kind allowed for its place, or none; a word without a kind has no month and no merchant; `card_left` is 0 where the card word has no kind; `48..64` is zero in runs of earlier versions.
- At every barrier, with the ingress and egress before it, for each virtual card issued: its limit less `card_left` is the sum of the egress records that carry its number, and a single-use number stands in at most one.
- With the same two files: no egress record carries a token at a channel, or a merchant-bound number at a merchant, other than the one it was issued for.
- At every clean barrier with an effective TICK before it: no active word is past its last good month at that TICK's timestamp.
- From any barrier to a later one: a word's state never falls, and an issued kind, month and merchant never change.

**Earlier versions.** The slot count stays. A stream in which every leg carries the card's own number at channel 0 gives the same slots as the same stream without numbers under the version before, except for the run tag.

**What is given up**

- Two tokens and one virtual card per account for a whole run, none of them replaced. A real wallet user has more.
- Numbers that hide nothing, and no token cryptogram: the channel is what the stream claims it is.
- Suspending and resuming a credential. Reversed in order, the two leave opposite results, and there is no room for a sequence number.
- The table does not say which credential made an approval. Egress says it for approvals, the ingress for declines.
- A clearing presented under another credential than its approval cannot be expressed, so that case stays unattacked.
- The engine's ownership check loses part of its reach. A mask covers every slot kind, so it no longer reports an operator that writes into settlement's bytes of APPROVAL or LEDGER at `48..64`. A test must hold each operator to AUTH there, as one holds `card.issuer` to nothing on LEDGER today.

**What follows it,** each a version or run of its own: credentials in slots of their own (1C), if the engine grants the access; suspension; giving back unused amounts (3C); with the front of the path, a token cryptogram, so that the domain is proven and not only claimed.

## 5. The Attack That Lands with It

| Edge | Cases |
|---|---|
| Number | each digit changed in turn; a valid number of another account and of another issuer; each class with nothing issued; a number on one leg of a request and another on the second |
| Domain | each token kind at each channel; the right channel at the wrong merchant; a merchant number that differs only above bit 20 |
| Expiry | the last window of the last good month and the first of the next; the turn of the year; 29 February; a missing TICK at the month's end; a credential issued already expired |
| Controls | an amount equal to `card_left` and one cent above; two single uses back to back; a single use declined for credit and then tried again; a repeated leg, which must use nothing up |
| Life | first use in the window of the issue; use before issue; end before issue; end between approval and clearing |
| Stand-in | a bad token and a virtual card, each with a late issuer |
| Kill | after the commit that first holds a credential and before its first use; between two uses of a single-use card, with a CHECKPOINT between them |

**How it could pass while the feature is wrong**

1. **The refusal has another cause.** A stolen token on an account without credit is declined by a pipeline that never looks at tokens. *Prevention:* the coverage floor requires, for each reason to refuse, a request that the card itself would have been approved for at that point.
2. **The kill never finds a credential at risk.** When issue and first use fall into one interval between commits, a restart replays both, and a savepoint that drops the bytes goes unnoticed. A well-formed stream also commits only after midnight, so its images rarely fall between two attempts on one card. *Prevention:* the two aimed kills above, and a floor on credentials first used in a later epoch than the one of their issue.

Pipeline and oracle could also share a misreading of the number. The number cases therefore carry values worked by hand. Planted defects to be caught: merchants compared in 20 bits; a single-use card ended by a declined request, or only at settlement; a month that ends one step early; *end* before *issue* ignored; a token word written on a LEDGER slot.

## 6. What Only Julian Can Decide

1. **Is it enough that the pipeline checks the mapping, while the stream already names the account?** Recommended: yes, and said so wherever tokens are mentioned. The engine finds a slot before any operator runs, so a true swap needs a stage in front of the engine.
2. **Are two tokens and one virtual card per account enough to start with, or should the area wait for the engine to open a second slot to an operator?** Recommended: start. The failures are the same at any number, and the access can be proposed separately.
3. **When the issuer is late, may the network approve a virtual card whose controls it cannot see?** Recommended: no, it declines. The alternative is realistic too, and lets a single-use card be used twice.
4. **Is what a virtual card has approved gone for good, even if the purchase is later reversed or never cleared?** Recommended: yes in the first slice.
5. **Does the front of the path land before this area, as its own draft asks, or after it, as the landing order has it?** Recommended: before. A token's domain is then tested against an entry mode that already exists, and the channel byte falls away. This area works in either order.
