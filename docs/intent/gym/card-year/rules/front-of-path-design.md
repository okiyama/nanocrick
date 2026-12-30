---
parent: rules
prefix: NC-GYM-CARD-RULES-FRONT
---

# rules — How a Card Was Presented (rules version 10)

Parent: `rules-design.md`, which this document extends and whose terms it uses
Stands on: `stand-in-design.md` (rules version 6), `mid-year-rule-design.md` (rules version 5)
Specs: `front-of-path-specs.md` (`NC-GYM-CARD-RULES-FRONT`)
Examples: `front-of-path-examples.md`
Decision: `../decisions/front-of-path.md`
Models, streams and test vectors: `gym/card-year/third-model/front-of-path/`

## 1. Context

Before version 10 an authorization request says which account, how much, which merchant and which issuer. It does not say whether a chip was read or a number typed, and nothing in it shows that the card was there. Every request is therefore genuine, and none can be forged.

In version 10 a request states how the card was presented. Where a real card or a confirmed checkout would prove itself, the request carries eight bytes that only the holder of a key can compute over it. The pipeline computes them again. A request whose bytes are wrong is refused, by the issuer when it answers in time and by the network when it does not.

This is a model of outcomes with evidence. The generator plays what came of a presentation, and no card command, terminal menu or authentication message exists anywhere. **The keyed value is made in this house. It is not the cryptogram of a payment card, it follows no EMV text, and it protects nothing:** its key is printed in §4. It serves one purpose, that a request can be wrong in a way which a program must notice.

Version 10 contains the versions before it that stand in this tree. It adds four fields to the authorization legs, one byte to an approval, one response code and one scratch byte in the engine. It adds no record kind, no slot, no field on AUTH, LEDGER or STATEMENT, no operator, no state and no run parameter. "Version 10" as a mark means every run with `R >= 10`. Below it none of this exists.

| Word | Meaning |
|---|---|
| Presentation | How the card reached the merchant and what came of authenticating the cardholder online: `entry_mode` and `evidence` |
| Evidence value | The eight bytes of §4, or their place in the record |
| Correct | Of an evidence value: equal in all eight bytes to the one that §4 gives for the record that carries it |
| Proven | Of a leg: its presentation asks for an evidence value, and it carries the correct one |
| Claimed | Of a leg: its presentation asks for none, and it carries none |
| Refused | Of a leg: every other accepted leg. Its value is wrong or missing, or its presentation contradicts itself |
| Forged | Of a request: made without the key. A forged request may be refused, and it may be claimed |

*Routed*, *in time*, *late*, *advised* and *reset* are those of `stand-in-design.md` §2.

## 2. Records

`AUTH_DECIDE` and `AUTH_RECORD` gain four fields. Both legs carry the same values.

| Payload | Record bytes | Type | Field | Meaning |
|---|---|---|---|---|
| `20` | 84 | u8 | `entry_mode` | 1 chip, 2 contactless, 3 swipe, 4 keyed, 5 card on file, 6 online checkout |
| `21` | 85 | u8 | `evidence` | bit 0: an evidence value is present; bits 1 and 2: the online authentication, 0 not tried, 1 tried without a result, 2 succeeded |
| `22..24` | 86, 87 | 2 × u8 | — | zero; kept for a counter that a card would keep |
| `24..32` | 88 to 95 | 8 × u8 | `evidence_value` | zero when bit 0 of `evidence` is clear |

Payload `0..20` keeps its meaning and `32..64` stays zero. No other record kind changes. A clearing and an advice carry no presentation: they name the request that has one.

A leg is malformed, and is dead-lettered with reason 11 like any other malformed leg, in these cases:

- `entry_mode` is none of 1 to 6;
- the authentication code is 3, or one of the bits 3 to 7 of `evidence` is set, so `evidence` is above 5;
- record byte 86 or 87 is not zero;
- `evidence_value` is not zero although bit 0 of `evidence` is clear;
- one of the record bytes 96 to 127 is not zero.

Everything else is accepted and answered. That holds for a wrong value and for a presentation that contradicts itself: a request that reaches the right account gets an answer which the table shows. A value of eight zero bytes with bit 0 set is present, and it is compared like any other.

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

The result follows from the record and the key alone. It does not depend on any slot. Each leg has its own result: the one of `AUTH_DECIDE` decides, and the one of `AUTH_RECORD` is stored.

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

**`secondary_value` is in the message although it is zero.** A later version may put a virtual card number there (`rules-design.md` §12). The value then covers it with the layout as it is. The same holds for the two bytes kept for a counter.

**What the value covers and what it does not.** Someone who can change a request on its way, and who does not have the key, can still do this:

| Changed | Effect |
|---|---|
| account, request number, merchant, amount, mode, authentication | the value is wrong: refused |
| `mcc` | none on the answer. The approval records the category that arrives |
| `issuer` | the request is not routed, code 4 |
| `timestamp_ns`, `sequence_id` | none on the answer. No rule compares a time with the value |
| `answer_ms` | it decides who answers. This field is a fact of the stream about the issuer and no part of a message that a merchant sends, so no real message has a counterpart to protect |
| the mode to swipe, keyed or on file, with the value left out | believed, recorded as claimed |
| the whole request, sent again | a repeat, which has no effect (`rules-design.md` §5.2) |

**The request number is in the message, and a card would not know it.** A value copied to another request is wrong there, because the number differs. A payment card reaches the same end with a counter of its own, which the issuer remembers. The result here is right and the reason is not that of a card. Record bytes 86 and 87 are kept for the counter.

**Eight bytes are short.** RFC 2104 §5 recommends at least half of the hash and at least 80 bits. A guess is right once in 2^64 times, and no suite can wait for that; §8 says what that leaves unseen.

**The cost.** The hash works in blocks of 64 bytes. One value takes four blocks, or two when the two blocks that hold only the key are done once for a run. The message is short enough that a second message block is never needed (55 bytes would be the limit). A request has two legs, so an authorization costs two values, four blocks, on top of everything the version before does for it. That cost is not measured. What has to be measured is the throughput of one stream of version 10 with the check and with the check replaced by a constant, on the same machine, together with the version before it on a stream of the same size; the result belongs in `gym/card-year/RESULTS.md` (`../proof/proof-design.md` §17.6).

## 5. Intake

### 5.1 Who refuses

Both parties that can answer a request read the same result, which the pipeline's own boundary works out before either of them (`../engine/engine-design.md` §11). Neither of them checks the value a second time.

| Order | Case | Code | Who answers |
|---|---|---|---|
| 1 | not routed | 4 `DECLINED_NO_ROUTE` | — |
| **late:** | | | |
| 2 | the leg is refused | **8 `DECLINED_PRESENTATION`** | the network |
| 3 | overtaken, or above one of the network's limits | 7 `STANDIN_DECLINED` | the network |
| 4 | otherwise | 6 `STANDIN_APPROVED` | the network |
| **in time:** | | | |
| 2 | the account is not open | 3 `DECLINED_NOT_OPEN` | the issuer |
| 3 | the leg is refused | **8 `DECLINED_PRESENTATION`** | the issuer |
| 4 | the request limit refuses it | 5 `DECLINED_LIMIT` | the issuer |
| 5 | above what is left | 2 `DECLINED_FUNDS` | the issuer |
| 6 | otherwise | 1 `APPROVED` | the issuer |

A later version may put further tests between the request limit and the funds. The presentation keeps its place before them, because a request that is not the cardholder's should not be judged on the cardholder's money.

**One code for both parties.** Code 8 says why, and `answer_ms` says who. The network's decline for a presentation is not a 7, because 7 means that the network was asked something it could have approved.

**The network does not see whether the account is open**, so a forged request on an account that is not open gets 8 when it is late and 3 when it is in time.

### 5.2 What a refused request leaves

A refused request is a request. It does everything to the account that a request without a route does:

| Field | Effect |
|---|---|
| `decision_log`, `window_next`, `network_next` | as for every decided request |
| `cycle_requests`, `limit_next` | counted by the request limit (§6) |
| `holds_window`, `standin_sum`, `standin_count` | unchanged |
| egress | nothing |

So it takes its log entry, and beyond the log's sixteen entries it is `UNLOGGED` like any other. It takes its request number too: when the genuine message with the same number comes later in the window, the entry is taken and the message is dropped. In the network's books a refused late request uses up neither the sum nor the number of approvals. This is why the network looks at the presentation before it looks at its limits.

### 5.3 What the approval records

APPROVAL byte `1` is `presentation`. The first accepted `AUTH_RECORD` of the approval writes it, together with the amount and the merchant. Nothing changes it afterwards.

| Bits | Content |
|---|---|
| 0 to 2 | `entry_mode` |
| 3, 4 | the authentication code |
| 5, 6 | the result of this `AUTH_RECORD` leg: 1 proven, 2 claimed, 3 refused |
| 7 | zero |

A chip that is proven is 33, a contactless card 34, a claimed swipe 67, a confirmed online checkout 54, and a chip with a wrong value 97. The byte is 0 exactly while no `AUTH_RECORD` has come.

Bit 7 is the one bit that is left. It is kept for one fact of a later version. A number of version 12 does not use it: the approval does not say under which number it was given (`tokens-design.md` §9).

## 6. What a Presentation Means for the Earlier Versions

| Rule | With a refused or a claimed request | Example |
|---|---|---|
| **Request limit**, version 5 | A refused request is counted like every accepted `AUTH_DECIDE`. Someone without the card can therefore use up the number of requests of an account, and the cardholder is declined until the cycle closes. They can do the same with claimed requests that are above the credit | F19, F20 |
| — at a limit that is used up | code 8 comes before code 5 | F18 |
| **Stand-in**, version 6 | The network refuses what the issuer would refuse, before its number test and before its limits. A claimed request is judged by the limits alone | F02, F03, F04, F21 |
| — an advice for a refused request | sets its bit and has no effect | F24 |
| — a request beyond the log | a refused one uses nothing of the limits | F23 |
| **Expiry**, version 4 | A refused request has no hold, so nothing expires. When the hold of an approval ends, `presentation` stays | F26 |
| **Late fee**, version 3 | Untouched. No fee reads a presentation, and a refused request reaches no statement | — |
| **Payments**, versions 2 and 3 | Untouched. A payment presents no card | — |
| **Clearing**, every version | One that comes for a refused request is posted in full and flagged `NO_APPROVAL`, as for every decline | F25 |
| **A stop**, every version | `presentation`, the log and the counters stand in one committed table | F27 |

## 7. Invariants

The invariants of the versions before hold, with these changes at version 10: V13 releases byte `1` of APPROVAL, VS5 leaves out code 8 beside 4 and 15. Four are added:

| Id | Invariant | Holds at |
|---|---|---|
| VF1 | `presentation` is 0 when bit 0 of `legs` is clear. Otherwise it holds a mode, an authentication code and a result that belong together by §3, and bit 7 is 0 | every barrier |
| VF2 | of an approval with a record leg: when its `presentation` says refused, its code is 0, 3, 4, 8 or 15, and otherwise its code is not 8. The code is `response`, or the log entry while the window is open | every barrier of a well-formed stream |
| VF3 | `presentation` is what the first accepted `AUTH_RECORD` of the approval gives | every barrier; needs the ingress |
| VF4 | the code of a request is 8 exactly when its `AUTH_DECIDE` leg was routed and refused, and was late or has another code than 3 | every barrier; needs the ingress |

VF2 is the claim of this version on one table: **a request that is refused is never approved.** In a stream whose two legs differ it does not hold, and is not claimed (example F15).

## 8. What No Check Can See

**Forged requests have to be in the stream.** When every value is right, a program that never compares gives the right table, the right egress and the right dead letters everywhere, and VF1 to VF4 hold. A suite that has not refused a request which credit alone would have approved, once in time and once late, has not tested the check and does not pass (`../proof/proof-design.md` §17).

**A layout that everybody misreads is right everywhere.** The generator, the pipeline and the oracle could agree on a message with two fields exchanged. Three things stand against it: the table of §4 with its byte numbers; two worked records with their messages and values (example F30), made by two programs that share no code; and the published vectors of RFC 4231, to which the hash of each program is held.

**A correct value by accident.** No suite distinguishes a comparison of eight bytes from one of seven by chance alone. The vectors do it on purpose: each of the 64 bits is changed once.

**The step down to a claim.** Someone without the key who says "swipe" is believed. The table then holds a claimed approval, exactly as for a genuine swipe. Nothing in the pipeline, the oracle or an invariant can tell the two apart. The manifest of a generated stream counts such requests, and that number is the only trace.

**A stolen card that is genuine** has the key. So has a cardholder who denies a purchase of their own. Neither is a refusal, and neither shows.

**Legs that differ.** When the record leg says refused and the decision leg was right, the approval stands with `presentation` "refused". No record reaches two slots, so nothing at intake could compare them, and only VF2 on a stream that claims to be well formed reports it.

**Code 8 does not say what was wrong.** A wrong value, a missing one and a contradiction have the same code. The mode and the authentication code in `presentation` narrow it, and only the ingress holds the value.

**That the values are plausible.** How often a card is swiped, or a request is forged, is a setting of the generator. Nothing here is evidence of how often it happens.

## 9. Well-Formed Streams

A version 10 stream is well formed when it has the properties of `rules-design.md` §9 and of `stand-in-design.md` §11, and the two legs of each request agree in record bytes 84 to 95. A refused request may stand in a well-formed stream, and so may a claimed one that is forged. Because a refused request is not emitted, no clearing and no advice names it.

An online authentication that failed leaves no record. The shopper has no purchase, no request is sent, no request number is used, and the stream does not show it. The manifest counts them (`../world/world-design.md` §15).

## 10. The Version of a Run

Version 10 is a version for a whole run. The manifest names it with `rules_version = 10`, and every life of the run applies it. `--apply-rules 10` on such a stream asks for what happens anyway; every other combination with `--apply-rules` is refused, as `stand-in-design.md` §12 has it for version 6.

**No year can change into version 10.** The change from version 4 to 5 works because the older stream is a valid stream of the newer version (`mid-year-rule-design.md` §9). Here it is not: from the change on, each authorization leg of the older stream has an `entry_mode` of 0 and is a dead letter. A stream could be written that carries presentations from some day on. The approvals of the days before would then have a record leg and a `presentation` of 0, which VF1 forbids. A rule for that would have to give "not stated" a meaning, and none does.

**Two versions on one course of events.** Take a stream of version 10 in which every authorization leg is accepted and none is refused. Clear record bytes 84 to 95 of these legs, and compute their CRC again. Version 6 on this stream and version 10 on the first one give the same dead letters, the same egress but for these bytes and the CRC, and the same slots but for `presentation`. When, in addition, every `answer_ms` is 0 and the stream has no advice, version 5 gives the same as well, but for `network_next` (`stand-in-design.md` §1). A presentation that is not refused therefore moves no cent.

## 11. What Later Areas Take from Here

**Acquirers and their settlement positions are an area of their own and are not part of this one.** This version ends at the merchant: it says how the card was read there. It says nothing about the bank that sends the request for the merchant, and brings no acquirer, no acquirer number and no bytes for one.

What later areas need, and what they find:

| Area | Finds here | Has to bring |
|---|---|---|
| Limits by entry method | the mode on each request, in the message under the key; `op_scratch[0]` for the operators | its limits, the bytes that count against them, and a place in the order of §5.1 |
| A counter kept by the card | record bytes 86 and 87, already in the message | two bytes in the issuer's zone of AUTH, a rule for requests that overtake each other, and the end of the rule that these bytes are zero |
| Tokens and virtual card numbers | `secondary_value`, already in the message | the end of the rule that `secondary_value` is zero, and AUTH `48..64` (`tokens-design.md`) |
| Limits by the way a card was presented | bit 7 of `presentation` | its own rule |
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
| HR-F8 | A presentation that contradicts itself | answered with code 8, not dead-lettered |
| HR-F9 | Code | 8, for the issuer and the network alike |
| HR-F10 | Order | after the route and, for the issuer, the open account; before every limit and the funds |
| HR-F11 | A refused request and the request limit | counted |
| HR-F12 | Bytes | payload `20..32` of the authorization legs, byte `1` of APPROVAL, `op_scratch[0]` |
| HR-F13 | An online authentication that failed | ends the checkout; no request is sent |

## 13. Sources

No published text governs the requirement lines of this version. What was read shapes the area and no more.

| Used for | Source | Read as |
|---|---|---|
| HMAC, and the truncation to the leftmost bits; the recommendation of at least half the hash and 80 bits, which the eight bytes here fall short of | RFC 2104, §2 and §5 | text |
| Test vectors for HMAC-SHA-256 | RFC 4231, §4.2 to §4.8 | text |
| What the party that checks an online confirmation compares: payee, total and payment instrument, beside challenge and origins | Secure Payment Confirmation, W3C Candidate Recommendation Draft of 30 November 2026, §9.1 | text |
| Stand-in has to check: the network must validate the chip cryptogram for all chip programmes, a card code from the stripe, and the authentication value of enrolled e-commerce accounts, while it answers for the issuer | Mastercard, *Transaction Processing Rules*, 9 June 2026, rule 2.2.2 | text |
| A swipe at a chip terminal may be approved: the rule names the regions whose issuers must decline a chip card's fallback, and the United States is not among them; everywhere else an issuer may decline it, and so may also approve it | the same, rule 2.2 on chip technical fallback | text |
| An issuer answers each e-commerce request, and has to verify the authentication value when it takes part in the programme and the value is there | the same, rule 5.1.2 | text |
| The entry method is a field of a request that the acquirer fills in, and "card on file" is a value of its own, beside e-commerce, contactless chip and contactless stripe | the same, rules 2.21 and 5.3, and the tables of appendix C for the field "DE 22" | text |

**What the Mastercard text supports.** That a network checks evidence while it stands in for an issuer is its rule, and version 10 does the same. That a request without a chip's proof can be approved in the United States follows from it. That the merchant's side states the entry method, and must state it truly, is written there for contactless transactions.

**What it does not give.** The rule book prints single values of the entry-mode field where a rule needs one, and no list of them; the list is in message specifications that were not read. The six modes and their numbers are therefore the card year's own. It prints no layout and no algorithm of a cryptogram. It does not say which answer follows when a cryptogram is wrong, neither for the issuer nor for stand-in, so code 8 and its place in the order are house rules. It does not say that a failed online authentication ends a checkout.

**Reported and not opened:** the EMV specifications for chip and contactless cards and for 3-D Secure. Nothing here rests on them.

**Where version 10 is simpler, or differs.**

- *Every request goes online.* A chip card can approve a small purchase by itself. Here no clearing follows from such an approval.
- *Every swipe is a fallback*, and is not marked as one.
- *No cardholder verification.* No PIN, signature or unlocked phone is on a request, and none is missed.
- *No code on the stripe.* The rule book requires one to be checked. A copied stripe carries the same code, so the code would tell nothing about a copy, and a swipe stays a claim.
- *One key for all cards*, where each chip has its own.

## 14. Decisions & Alternatives

How deep the model goes, who checks the value, what a failed proof changes and what stops a second use are in `../decisions/front-of-path.md`. This table has the choices made here.

| Decision | Chosen | Rejected | Why |
|---|---|---|---|
| **Where a late request is refused** | The network reads the result before its own tests | The issuer's part turns a 6 into an 8 afterwards | The network would have counted the approval. Two forged requests of 20,000 and one of 10,000 would use up the 50,000 cents of a day, and the cardholder's next late purchase would be declined |
| **The network's code** | 8 | 7 | A 7 hides that the request was forged, and the order of the tests would show nowhere |
| **A refused request and the request limit** | Counted | Not counted | The limit counts requests and reads four bytes of the account and nothing of the record but its number. Given up: a forger can lock the cardholder out until the cycle closes |
| **`entry_mode` 0** | Malformed | "Not stated", judged like a claim | A field that may say nothing is one that a program may forget to fill. Given up: streams of earlier versions cannot be used, and no year changes into version 10 |
| **A contradiction** | Answered with 8 | Dead-lettered | The request reaches an account, and an acquirer waits for an answer |
| **Presence bit** | Bit 0 of `evidence` | A value of zero means "absent" | One value in 2^64 would be unusable, and "absent" could not be told from "all zero" |
| **The label in the message** | Fixed by the mode | None, since the mode is in the message | Two kinds of evidence keep two message spaces when a later version adds fields. Given up: eight bytes that carry nothing the mode does not |
| **The category code** | Not in the message | Covered | No rule here reads it. An area that does has to add it, which is a new layout |
| **What is stored** | The result of the record leg | The result of the decision leg | A record reaches one slot. The decision leg cannot write to the approval |
| **Stored result and code** | Both kept | The result left out, since the code shows a refusal | The code cannot tell proven from claimed, and a decline for another reason hides a refusal |
| **The key** | A constant | A run parameter | Two runs would need the same value to be compared, and no test gains from a second key |

## 15. Specification Map

| Section | Lines of `FRONT` |
|---|---|
| §1, §10, parameters and versions | 001 accepted parameters, 002 the key is no parameter, 003 versions 6 and 10, 004 versions 5 and 10 |
| §2 | 005 payload, 006 mode, 007 `evidence`, 008 bytes kept for a counter, 009 a value without its bit, 010 bytes that must be zero, 011 what is accepted |
| §4 | 012 the message, 013 the label, 014 the value, 015 what does not enter it, 016 correct, 017 a chip record, 018 an online record |
| §3 | 019 proven, 020 claimed, 021 refused, 022 the record alone |
| §5.1 | 023 not routed, 024 not open, 025 refused in time, 026 not refused in time, 027 refused late, 028 not refused late, 029 approved by the network |
| §5.2 | 030 the counters of the network, 031 the limit test is made, 032 the count stands, 033 the network's answer stands, 034 log entry, 035 no egress, 036 no hold in the window, 037 `window_next`, 038 a repeat |
| §5.3 | 039 the slot, 040 the byte, 041 written once, 042 nothing else writes it, 043 bytes of each kind |
| codes and settlement | 044 response codes, 045 declines |
| §7, the added invariants | 046 VF1, 047 VF2, 048 VF3, 049 VF4 |
| §7, the changed one | 050 VS5 |
| §7, the checker | 051 one table, 052 a stream that is not well formed, 053 a request with two decision legs, 054 below version 10, 055 the slot reported |

## 16. Open Questions

1. Whether a refused request should count toward the request limit (§5.2). It does here.
2. Whether a limit by entry method should hold for the issuer, for the network or for both. It belongs to the area that brings the limits.
3. Whether an entry mode of 0 should mean "not stated", which would let a running year change into this version.
