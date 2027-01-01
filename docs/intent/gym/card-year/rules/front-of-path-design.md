---
parent: rules
prefix: NC-GYM-CARD-RULES-FRONT
---

# rules — How a Card Was Presented (rules version 10)

Parent: `rules-design.md`, which this document extends and whose terms it uses
Stands on: `refunds-design.md` (rules version 9), `interest-design.md` (rules version 8), `approval-parts-design.md` (rules version 7), `stand-in-design.md` (rules version 6), `mid-year-rule-design.md` (rules version 5)
Specs: `front-of-path-specs.md` (`NC-GYM-CARD-RULES-FRONT`)
Examples: `front-of-path-examples.md`
Decision: `../decisions/front-of-path.md`
Models, streams and test vectors: `gym/card-year/third-model/front-of-path/`

## 1. Context

Before version 10 an authorization request says which account, how much, which merchant and which issuer. It does not say whether a chip was read or a number typed, and nothing in it shows that the card was there. Every request is therefore genuine, and none can be forged.

In version 10 a request states how the card was presented. Where a real card or a confirmed checkout would prove itself, the request carries eight bytes that only the holder of a key can compute over it. The pipeline computes them again. A request whose bytes are wrong is refused at the door: it becomes a dead letter, and neither the issuer nor the network ever sees it.

This is a model of outcomes with evidence. The generator plays what came of a presentation, and no card command, terminal menu or authentication message exists anywhere. **The keyed value is made in this house. It is not the cryptogram of a payment card, it follows no EMV text, and it protects nothing:** its key is printed in §4. It serves one purpose, that a request can be wrong in a way which a program must notice.

Version 10 contains the versions 1 to 9. It adds four fields to the authorization legs, one byte to an approval and one scratch byte in the engine. It adds no response code, no record kind, no slot, no field on AUTH, LEDGER or STATEMENT, no operator, no state and no run parameter. "Version 10" as a mark means every run with `R >= 10`. Below it none of this exists.

| Word | Meaning |
|---|---|
| Presentation | How the card reached the merchant and what came of authenticating the cardholder online: `entry_mode` and `evidence` |
| Evidence value | The eight bytes of §4, or their place in the record |
| Correct | Of an evidence value: equal in all eight bytes to the one that §4 gives for the record that carries it |
| Proven | Of a leg: its presentation asks for an evidence value, and it carries the correct one |
| Claimed | Of a leg: its presentation asks for none, and it carries none |
| Well formed | Of an authorization leg: it fails no check of `rules-design.md` §3.4 and none of §2 below |
| Refused | Of a well-formed leg: neither proven nor claimed. Its value is wrong or missing, or its presentation contradicts itself |
| Forged | Of a request: made without the key. A forged request may be refused, and it may be claimed |

*Routed*, *in time*, *late*, *advised* and *reset* are those of `stand-in-design.md` §2.

## 2. Records

`AUTH_DECIDE` and `AUTH_RECORD` gain four fields. Both legs carry the same values.

| Payload | Record bytes | Type | Field | Meaning |
|---|---|---|---|---|
| `20` | 84 | u8 | `entry_mode` | 1 chip, 2 contactless, 3 swipe, 4 keyed, 5 card on file, 6 online checkout |
| `21` | 85 | u8 | `evidence` | bit 0: an evidence value is present; bits 1 and 2: the online authentication, 0 not tried, 1 tried without a result, 2 succeeded |
| `22..24` | 86, 87 | 2 × u8 | — | zero; free, and in the message of §4 |
| `24..32` | 88 to 95 | 8 × u8 | `evidence_value` | zero when bit 0 of `evidence` is clear |

Payload `0..20` keeps its meaning and `32..64` stays zero. No other record kind changes. A clearing and an advice carry no presentation: they name the request that has one.

A leg is malformed, and is a dead letter with reason 11 like any other malformed leg, in these cases:

- `entry_mode` is none of 1 to 6;
- the authentication code is 3, or one of the bits 3 to 7 of `evidence` is set, so `evidence` is above 5;
- record byte 86 or 87 is not zero;
- `evidence_value` is not zero although bit 0 of `evidence` is clear;
- one of the record bytes 96 to 127 is not zero.

A wrong value and a presentation that contradicts itself are no matter of form. They are judged by §3, and what follows is in §5.1. A value of eight zero bytes with bit 0 set is present, and it is compared like any other.

An `entry_mode` of 0 is malformed, so every leg says something. An authorization leg of an earlier version has zeros in these bytes, and version 10 dead-letters it.

## 3. What a Leg Proves

| Presentation | Value | Result |
|---|---|---|
| chip or contactless, authentication not tried | present and correct | proven |
| chip or contactless, authentication not tried | present and wrong, or absent | refused |
| swipe, keyed or card on file, authentication not tried | absent | claimed |
| online checkout, authentication succeeded | present and correct | proven |
| online checkout, authentication succeeded | present and wrong, or absent | refused |
| online checkout, authentication not tried or without a result | absent | claimed |
| every other combination, whatever the value | — | refused |

There are 36 combinations of a mode, an authentication code and the presence of a value. Three can be proven and five can be claimed. The other 28 are refused whatever the value is: the three that can be proven, without their value, and 25 that no honest merchant sends, such as a swipe with a value or a chip with an online authentication.

The result follows from the record and the key alone. It does not depend on any slot. Each leg has its own result and is let in or refused by it.

**A claim is believed.** A stripe can be copied, a number can be read off a card, and nothing in such a request could tell. Version 10 approves it on credit alone, as every version before it approves every request, and writes down that it was only claimed.

## 4. The Evidence Value

The value is the first eight bytes of HMAC-SHA-256 (RFC 2104, with the hash of FIPS 180-4) over a message of 40 bytes. It stands in the record in the order in which the hash gives its bytes.

| Message byte | Width | Content |
|---|---|---|
| 0 | 8 | the label: ASCII `ONLINE` and two zero bytes when `entry_mode` is 6, otherwise ASCII `CARD` and four zero bytes |
| 8 | 1 | `entry_mode`, record byte 84 |
| 9 | 1 | `evidence`, record byte 85, bit 0 included |
| 10 | 2 | record bytes 86 and 87, which are zero |
| 12 | 4 | `account_slot`, record bytes 64 to 67 |
| 16 | 4 | `approval_slot`, record bytes 68 to 71 |
| 20 | 4 | `merchant`, record bytes 72 to 75 |
| 24 | 8 | `primary_value`, record bytes 24 to 31 |
| 32 | 8 | `secondary_value`, record bytes 32 to 39, which are zero |

Numbers stand as they stand in the record, least significant byte first. The two legs of one request have the same message, because `category_code`, `domain_id`, `sequence_id` and the time are not in it.

**The key** is the constant `EVIDENCE_KEY`, the 32 ASCII bytes `nanocrick card year evidence key`. It is the same for every run and every account, and no manifest names it. It cannot be derived from `RUN_TAG`: the tag comes from a manifest that holds the hash of the stream, and the stream holds the values.

**`secondary_value` is in the message although it is zero.** A later version may put a virtual card number there (`rules-design.md` §12). The value then covers it with the layout as it is. The same holds for record bytes 86 and 87, which are free: a counter that a card keeps would fit there.

**What the value covers and what it does not.** Someone who can change a request on its way, and who does not have the key, can still do this:

| Changed | Effect |
|---|---|
| account, request number, merchant, amount, mode, authentication | the value is wrong: refused |
| `mcc` | none on the answer. The approval records the category that arrives |
| `kind`, `first` (version 13) | the value stays correct. An estimate can be made a final request and the other way round, and an extending request can name another one (`approval-kinds-design.md` §13) |
| `issuer` | the request is not routed, code 4 |
| `timestamp_ns`, `sequence_id` | none on the answer. No rule compares a time with the value |
| `answer_ms` | it decides who answers. This field is a fact of the stream about the issuer and no part of a message that a merchant sends, so no real message has a counterpart to protect |
| the mode to swipe, keyed or on file, with the value left out | believed, recorded as claimed |
| the whole request, sent again | a repeat, which has no effect (`rules-design.md` §5.2) |

**The request number is in the message, and a card would not know it.** A value copied to another request is wrong there, because the number differs. A payment card reaches the same end with a counter of its own, which the issuer remembers. The result here is right and the reason is not that of a card. Version 10 has no such counter.

**Eight bytes are short.** RFC 2104 §5 recommends at least half of the hash and at least 80 bits. A guess is right once in 2^64 times, and no suite can wait for that; §8 says what that leaves unseen.

**The cost.** The hash works in blocks of 64 bytes. One value takes four blocks, or two when the two blocks that hold only the key are done once for a run. The message is short enough that a second message block is never needed (55 bytes would be the limit). A request has two legs, so an authorization costs two values, four blocks, on top of everything the version before does for it. That cost is not measured. What has to be measured is the throughput of one stream of version 10 with the check and with the check replaced by a constant, on the same machine, together with the version before it on a stream of the same size; the result belongs in `gym/card-year/RESULTS.md` (`../proof/proof-design.md` §20.6).

## 5. Intake

### 5.1 A refused leg is a dead letter

`card.edge`, the pipeline's own boundary, works out the result of each authorization leg after its checks of form and before anybody reads the account (`../engine/engine-design.md` §14).

| Order | Case | Outcome |
|---|---|---|
| 1 | the leg is malformed: a check of `rules-design.md` §3.4 or of §2 fails | dead letter, reason 11 |
| 2 | the leg is refused | **dead letter, reason 11** |
| 3 | otherwise | the leg goes on and is answered as in version 9: `stand-in-design.md` §5 |

Whoever would have answered makes no difference. A refused leg is a dead letter in time and late, with a route and without, for an account that is open and for one that is not. The issuer and the network share this one check, so a forger gains nothing by waiting for an hour in which the issuer is silent.

**No response code says "refused".** The decision log and the approval have no place for the answer to a request that nobody took. The dead letter is the record of it: it holds the whole leg, with the account, the amount and the presentation. That its reason is 11, as for a malformed leg, means that the reason alone does not tell the two apart. Whoever reads the dead letters computes the value again and knows.

**A genuine card pays for this as well.** A chip whose value arrives damaged, by a fault of the terminal, cannot be told from a forgery. Its purchase of 5,000 cents gets no answer, and the shop cannot tell that from a message that was lost. With a response code it would get a decline, and the approval would show the amount and the merchant. When the purchase is cleared all the same, 5,000 is posted in full and flagged `NO_APPROVAL`, as example F25 shows. The request number stays free, so a second try with the right value is answered (F22).

A leg that goes on is proven or claimed, and nothing after `card.edge` treats the two differently. A later version may.

### 5.2 What a refused leg leaves

Nothing but the dead letter. No byte of any slot changes:

| Field | A refused `AUTH_DECIDE` |
|---|---|
| `decision_log`, `window_next` | no entry is taken, and the window does not move |
| `network_next`, `standin_sum`, `standin_count` | unchanged |
| `cycle_requests`, `limit_next` | not counted by the request limit |
| `holds_window` | unchanged |
| the approval | not touched by either leg |
| egress | nothing |

Said as one property: **take the refused legs out of a stream, and every slot at every barrier, the egress and all other dead letters are the same** (`NC-GYM-CARD-RULES-FRONT-038`).

The request number stays free. When the genuine message with that number comes, it is answered as if nothing had come before (example F22). A number that only refused legs have named is, once the window has passed over it, a number that nobody used: the approval gets the code 15 with `legs` 0.

### 5.3 What the approval records

APPROVAL byte `1` is `presentation`. The first accepted `AUTH_RECORD` of the approval writes it, together with the amount and the merchant. Nothing changes it afterwards.

| Bits | Content |
|---|---|
| 0 to 2 | `entry_mode` |
| 3, 4 | the authentication code |
| 5, 6 | the result of this `AUTH_RECORD` leg: 1 proven, 2 claimed |
| 7 | zero |

A chip that is proven is 33, a contactless card 34, a claimed swipe 67 and a confirmed online checkout 54. The byte is 0 exactly while no `AUTH_RECORD` has been accepted. A result of 3 is never stored.

Bit 7 is 0 up to version 19. From version 20 on it says that the approval was made with the virtual card (`entry-limits-design.md` §5.1).

### 5.4 Locking a cardholder out

Someone who wants no money can want that the cardholder gets none. From version 6 on a request that is declined still costs the account something in five places: the log has sixteen entries for a window, `window_next`, `network_next` and `limit_next` move to one more than the highest number seen, and a request limit counts requests. None of the five asks whether the credit was there.

| The stranger sends | Without the key, as a chip | Without the key, as a typed number |
|---|---|---|
| sixteen requests in one window | refused; the cardholder is answered (F32) | the log is full. The cardholder's next request gets no answer and ends with the code 15. After the next settlement step the account works again (F34) |
| one request with the last number of the run | refused; the cardholder is answered (F33) | from the next settlement step on every other number lies behind the window. The account is dead for the rest of the run (F35) |
| one request with any high number | refused; the cardholder is answered | every lower number is lost. At once for a late request, which is declined with 7, and at an account with a request limit, which declines with 5 however much of it is left; from the next settlement step on for all, without an answer |
| as many requests as the request limit allows | refused; none is counted (F19) | the limit is used up. The cardholder is declined with 5 until the cycle closes (F20) |

The right column needs no money: each request asks for more than the credit and is declined. **Version 10 closes the left column and not the right one**, because it believes a claim (§3). A limit on claimed requests can shorten the right column only where it is tested before the log, the window and the count are touched.

In a run of twenty numbers, with a credit of 100,000 cents and typed requests of 100,001: after sixteen of them in one window the account answers nothing until the next settlement step. After one with number 19 and a step, 0 of the 19 genuine requests with the numbers 0 to 18 are approved. After one with number 5 and a step, the numbers 0 to 5 are lost and 6 is approved.

A real network numbers its own messages, and no stranger chooses the number. The second and third rows are a weakness of the card year's request numbers, which the stream states and nobody assigns.

## 6. What a Presentation Means for the Earlier Versions

| Rule | With a refused or a claimed request | Example |
|---|---|---|
| **Request limit**, version 5 | A refused request is not counted. A claimed one is, like every accepted `AUTH_DECIDE`, also when it is above the credit | F19, F20 |
| — at a limit that is used up | a refused request is a dead letter and not a decline with 5 | F18 |
| **Stand-in**, version 6 | The network never sees a refused request. A claimed one is judged by the limits alone | F02, F03, F04, F21 |
| — an advice for a refused request | sets its bit and has no effect | F24 |
| — a request beyond the log | a refused one uses nothing of the limits | F23 |
| **Expiry**, version 4 | A refused request has no hold, so nothing expires. When the hold of an approval ends, `presentation` stays | F26 |
| **Late fee**, version 3 | Untouched. No fee reads a presentation, and a refused request reaches no statement | — |
| **Payments**, versions 2 and 3 | Untouched. A payment presents no card | — |
| **Clearing**, every version | One that comes for a refused request is posted in full and flagged `NO_APPROVAL`, as for a request that never came. It carries no presentation, nor does a part of it | F25 |
| **Reversal**, version 7 | One that names a refused request is recorded on the approval and releases nothing, since nothing is held. It carries no presentation | — |
| **Interest**, version 8 | Untouched. A clearing that came for a refused request bears interest like every purchase | — |
| **Refunds**, version 9 | One that names a refused request finds nothing posted. It is credited in full and marked `NOT_POSTED`; after a clearing it counts as for every purchase. It carries no presentation | — |
| **A stop**, every version | `presentation`, the log and the counters stand in one committed table. A refused request is in none of them, and its dead letter is in the sink that a restart cuts to the committed length | F27 |

## 7. Invariants

The invariants of the versions before hold, with one change at version 10: V13 releases byte `1` of APPROVAL. Four are added:

| Id | Invariant | Holds at |
|---|---|---|
| VF1 | `presentation` is 0 when bit 0 of `legs` is clear. Otherwise it holds a mode, an authentication code and a result, proven or claimed, that belong together by §3, and bit 7 is 0 below version 20 | every barrier |
| VF2 | a request of which no `AUTH_DECIDE` was accepted has the code 0 or 15. The code is `response`, or the log entry while the window is open | every barrier; needs the ingress |
| VF3 | `presentation` is what the first accepted `AUTH_RECORD` of the approval gives | every barrier; needs the ingress |
| VF4 | `window_next`, `network_next` and `limit_next` of an account are at most one more than the highest request number of its accepted `AUTH_DECIDE` records, and 0 when it has none | every barrier; needs the ingress |

VF1 and VF2 together are the claim of this version: **a request that is refused is never approved, and nothing in the table says that it was there.** "Accepted" is judged from the record alone, by §2 and §3, and not from what the pipeline did.

## 8. What No Check Can See

**Forged requests have to be in the stream.** When every value is right, a program that never compares gives the right table, the right egress and the right dead letters everywhere, and VF1 to VF4 hold. A suite that has not refused a request which credit alone would have approved, once in time and once late, has not tested the check and does not pass (`../proof/proof-design.md` §20).

**A layout that everybody misreads is right everywhere.** The generator, the pipeline and the oracle could agree on a message with two fields exchanged. Three things stand against it: the table of §4 with its byte numbers; two worked records with their messages and values (example F30), made by two programs that share no code; and the published vectors of RFC 4231, to which the hash of each program is held.

**A correct value by accident.** No suite distinguishes a comparison of eight bytes from one of seven by chance alone. The vectors do it on purpose: each of the 64 bits is changed once.

**How often somebody tries.** No limit stops a forger who guesses, since a refused request is counted nowhere in the account. Each guess is right once in 2^64 times, and each leaves a dead letter. An issuer that wants to block a card after some wrong values has to count dead letters, and no rule here does.

**The step down to a claim.** Someone without the key who says "swipe" is believed. The table then holds a claimed approval, exactly as for a genuine swipe. Nothing in the pipeline, the oracle or an invariant can tell the two apart. The manifest of a generated stream counts such requests, and that number is the only trace.

**A stolen card that is genuine** has the key. So has a cardholder who denies a purchase of their own. Neither is a refusal, and neither shows.

**Legs that differ.** When the decision leg is right and the record leg is refused, the request is answered and the approval waits for its record leg, as for a leg that was lost. No record reaches two slots, so nothing at intake compares the two. In a stream that claims to be well formed W9 reports it (`../world/world-design.md` §18.6).

**A refusal that leaves no dead letter.** A program that drops a refused leg without a trace has the right table, and every invariant holds. Only a comparison of the dead letters shows it.

**That the values are plausible.** How often a card is swiped, or a request is forged, is a setting of the generator. Nothing here is evidence of how often it happens.

## 9. Well-Formed Streams

A version 10 stream is well formed when it has the properties of `refunds-design.md` §10, and the two legs of each request agree in record bytes 84 to 95. A refused request may stand in a well-formed stream, and so may a claimed one that is forged. So a well-formed stream of version 10 can have dead letters: both legs of each refused request, and no others. Because a refused request is not emitted, no clearing, no advice, no reversal and no refund names it. It has a request number of its own, which no genuine request uses.

An online authentication that failed leaves no record. The shopper has no purchase, no request is sent, no request number is used, and the stream does not show it. The manifest counts them (`../world/world-design.md` §18).

## 10. The Version of a Run

Version 10 is a version for a whole run. The manifest names it with `rules_version = 10`, and every life of the run applies it. `--apply-rules 10` on such a stream asks for what happens anyway; every other combination with `--apply-rules` is refused, as `refunds-design.md` §1 has it for version 9.

**No year can change into version 10.** The change from version 4 to 5 works because the older stream is a valid stream of the newer version (`mid-year-rule-design.md` §9). Here it is not: from the change on, each authorization leg of the older stream has an `entry_mode` of 0 and is a dead letter. A stream could be written that carries presentations from some day on. The approvals of the days before would then have a record leg and a `presentation` of 0, which VF1 forbids. A rule for that would have to give "not stated" a meaning, and none does.

**Two versions on one course of events.** Take a stream of version 10 in which every authorization leg is accepted. Clear record bytes 84 to 95 of these legs, and compute their CRC again. Version 9 on this stream and version 10 on the first one give the same dead letters, the same egress but for these bytes and the CRC, and the same slots but for `presentation`. Version 5 gives the same as well, but for the fields that it does not have, when the stream also has nothing of the versions between: every `answer_ms` is 0, no advice, reversal or refund, no part number, every rate 0 and `F` 0 (`NC-GYM-CARD-RULES-FRONT-004`). A presentation that is not refused therefore moves no cent, and one that is refused moves none either (§5.2).

## 11. What Later Areas Take from Here

**Acquirers and their settlement positions are an area of their own and are not part of this one.** This version ends at the merchant: it says how the card was read there. It says nothing about the bank that sends the request for the merchant, and brings no acquirer, no acquirer number and no bytes for one.

What later areas need, and what they find:

| Area | Finds here | Has to bring |
|---|---|---|
| Limits by entry method | the mode on each request; `op_scratch[0]`, 1 proven or 2 claimed, for the operators; bit 7 of `presentation`. The mode is under the key only where a value is present: for chip, contactless and a confirmed checkout. Whoever swipes, types or uses a card on file chooses the mode freely, and with it the limit that counts the request | its limits, the byte that counts against them, a place among the tests of the network and the issuer, and an answer to the right column of §5.4 (`entry-limits-design.md`) |
| A counter kept by the card, should one come | record bytes 86 and 87, free and already in the message | two bytes in the issuer's zone of AUTH, a rule for requests that overtake each other, and the end of the rule that these bytes are zero |
| Tokens and virtual card numbers | `secondary_value`, already in the message | the end of the rule that `secondary_value` is zero, and AUTH `48..64` (`tokens-design.md`) |
| Disputes | how each purchase was presented and what it proved, for the life of the approval | the rule for who bears a purchase that was only claimed |
| Acquirers | nothing beyond `merchant` | everything of their own |

## 12. House Rules

Each is the card year's own.

| Id | Rule | Value |
|---|---|---|
| HR-F1 | Version number, and what it leaves alone | 10; the versions before keep every byte |
| HR-F2 | Entry modes | six, with these numbers. "Wallet" is none of them: a phone is presented without contact, and what number it held is another fact |
| HR-F3 | The evidence value | the first eight bytes of HMAC-SHA-256 over the 40 bytes of §4; no algorithm of a payment card |
| HR-F4 | The key | one constant for all runs and accounts, printed here |
| HR-F5 | What proves itself | chip, contactless and a confirmed online checkout; nothing else can |
| HR-F6 | A request that proves nothing | approved on credit alone and recorded as claimed |
| HR-F7 | Every swipe is a fallback | every card of the card year has a chip; no rule treats a swipe differently for it |
| HR-F8 | A presentation that contradicts itself | refused, like a wrong value |
| HR-F9 | A refused leg | a dead letter with reason 11, for the issuer and the network alike; no response code |
| HR-F10 | Order | after the checks of form; before the route, the open account, the log, every limit and the funds |
| HR-F11 | What a refused request costs the account | nothing: no request number, no log entry, no place under a limit |
| HR-F12 | Bytes | payload `20..32` of the authorization legs, byte `1` of APPROVAL, `op_scratch[0]` |
| HR-F13 | An online authentication that failed | ends the checkout; no request is sent |

## 13. Sources

No published text governs the requirement lines of this version. What was read shapes the area and no more.

| Used for | Source | Read as |
|---|---|---|
| SHA-256 | RFC 6234, which restates FIPS 180-4; that standard itself was not opened | text |
| HMAC, and the truncation to the leftmost bits; the recommendation of at least half the hash and 80 bits, which the eight bytes here fall short of | RFC 2104, §2 and §5 | text |
| Test vectors for HMAC-SHA-256 | RFC 4231, §4.2 to §4.8 | text |
| What the party that checks an online confirmation compares: payee, total and payment instrument, beside challenge and origins; it also lists the logos that were shown, which nothing here has | Secure Payment Confirmation, W3C Candidate Recommendation Draft of 30 November 2026, §9.1 | text |
| Stand-in has to check: the issuer must use the network's services that validate, while it stands in, the chip cryptogram for all chip programmes, a card code from the stripe, and the authentication value of enrolled e-commerce accounts | Mastercard, *Transaction Processing Rules*, 9 June 2026, rule 2.2.2 | text |
| A swipe at a chip terminal may be approved: the rule names four regions whose issuers must decline a chip card's fallback at a merchant in one of them, and the United States is not among them. For all others an issuer may decline it, and so may also approve it, except where a regional part of the rule makes it decline: an issuer in Asia/Pacific must, unless the merchant is in the United States Region | the same, rule 2.2 on chip technical fallback, with its Asia/Pacific part | text |
| An issuer answers each e-commerce request, and has to verify the authentication value when it takes part in the programme and the value is there | the same, rule 5.1.2 | text |
| The entry method is a field of a request that the acquirer fills in, and "card on file" is a value of its own, beside e-commerce, contactless chip and contactless stripe | the same, rules 2.21 and 5.3, and the tables of appendix C for the field "DE 22" | text |

**What the Mastercard text supports.** That evidence is checked while the network stands in for an issuer is a duty the rule book lays on the issuer, and version 10 has the same effect. That a request without a chip's proof can be approved in the United States follows from it. That the merchant's side states the entry method, and must state it truly, is written there for contactless transactions.

**What it does not give.** The rule book prints single values of the entry-mode field where a rule needs one, and no list of them; the list is in message specifications that were not read. The six modes and their numbers are therefore the card year's own. It prints no layout and no algorithm of a cryptogram. It does not say which answer follows when a cryptogram is wrong, neither for the issuer nor for stand-in, so the refusal at the door is a house rule. It does not say that a failed online authentication ends a checkout.

**Reported and not opened:** the EMV specifications for chip and contactless cards and for 3-D Secure. Nothing here rests on them.

**Where version 10 is simpler, or differs.**

- *A wrong value gets no answer from the account.* A real issuer answers the request with a decline and counts wrong cryptograms apart from the cardholder's own requests. Here nothing reaches the account, and nothing is counted.
- *Every request goes online.* A chip card can approve a small purchase by itself. Here no clearing follows from such an approval.
- *Every swipe is a fallback*, and is not marked as one.
- *No cardholder verification.* No PIN, signature or unlocked phone is on a request, and none is missed.
- *No code on the stripe.* The rule book requires one to be checked. A copied stripe carries the same code, so the code would tell nothing about a copy, and a swipe stays a claim.
- *One key for all cards*, where each chip has its own.

## 14. Decisions & Alternatives

How deep the model goes, who checks the value, what a failed proof changes and what stops a second use are in `../decisions/front-of-path.md`. This table has the choices made here.

| Decision | Chosen | Rejected | Why |
|---|---|---|---|
| **What a refused request does to the account** | Nothing: a dead letter at the first operator | An answer with a response code of its own, logged and counted like every decline | Counted, sixteen forged requests silence the cardholder until the next settlement step, and one with the last number of the run does so for the rest of it, without the key and without a request limit. Given up: the table does not show that somebody tried, no limit bounds the number of guesses, and a dead letter has to be read to tell a forged leg from a malformed one |
| **The trace of a refusal** | A dead letter | The leg is dropped | A drop leaves no trace anywhere, and a program that drops genuine requests would look the same in the sinks |
| **Where a late request is refused** | At the door, before the network reads its counters | The issuer's part takes the network's approval back afterwards | The network would have counted the approval. Two forged requests of 20,000 and one of 10,000 would use up the 50,000 cents of a day, and the cardholder's next late purchase would be declined |
| **`entry_mode` 0** | Malformed | "Not stated", judged like a claim | A field that may say nothing is one that a program may forget to fill. Given up: streams of earlier versions cannot be used, and no year changes into version 10 |
| **A contradiction** | Refused | Malformed, a check of form | The outcome is the same. The line between the two is that form needs no table of combinations: every byte is judged by itself |
| **Presence bit** | Bit 0 of `evidence` | A value of zero means "absent" | One value in 2^64 would be unusable, and "absent" could not be told from "all zero" |
| **The label in the message** | Fixed by the mode | None, since the mode is in the message | Two kinds of evidence keep two message spaces when a later version adds fields. Given up: eight bytes that carry nothing the mode does not |
| **The category code** | Not in the message | Covered | No rule here reads it. An area that does has to add it, which is a new layout |
| **What is stored** | The result of the record leg, 1 or 2 | One bit; or nothing, since the mode and the authentication code imply the result | A checker can hold the three fields against each other. The numbers are those that the operators pass on |
| **The key** | A constant | A run parameter | Two runs would need the same value to be compared, and no test gains from a second key |

## 15. Specification Map

| Section | Lines of `FRONT` |
|---|---|
| §1, §10, parameters and versions | 001 accepted parameters, 002 the key is no parameter, 003 versions 9 and 10, 004 versions 5 and 10 |
| §2 | 005 payload, 006 mode, 007 `evidence`, 008 the two free bytes, 009 a value without its bit, 010 bytes that must be zero, 011 what is accepted |
| §4 | 012 the message, 013 the label, 014 the value, 015 what does not enter it, 016 correct, 017 a chip record, 018 an online record |
| §3 | 019 proven, 020 claimed, 021 refused, 022 the record alone |
| §5.1 | 025 a refused leg is a dead letter |
| §5.2 | 030 no byte changes, 038 a stream without its refused legs |
| §5.3 | 039 the slot, 040 the byte, 041 written once, 042 nothing else writes it, 043 bytes of each kind |
| §7, the invariants | 046 VF1, 047 VF2, 048 VF3, 049 VF4 |
| §7, the checker | 051 one table, 054 below version 10, 055 the slot reported |

## 16. Open Questions

1. Whether refused requests should be counted somewhere, apart from the cardholder's own, so that an issuer can block a card after some wrong values. Nothing counts them here.
2. Whether a limit by entry method should hold for the issuer, for the network or for both, and whether it should be tested before a request takes its log entry. It belongs to the area that brings the limits.
3. Whether an entry mode of 0 should mean "not stated", which would let a running year change into this version.
