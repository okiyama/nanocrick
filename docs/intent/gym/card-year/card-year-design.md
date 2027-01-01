---
parent: gym
prefix: NC-GYM-CARD
---

# card-year — A Seeded Year of Card Payments (`NC-GYM-CARD`)

Parent: `docs/intent/gym/hld-gym.md`
Depends on: `NC-CORE-ABI`, `NC-CORE-STATE`, `NC-CORE-RT`, `NC-DST-SIM`, `NC-DST-CONF`
Children: `rules/` (`NC-GYM-CARD-RULES`), `engine/` (`NC-GYM-CARD-ENGINE`), `world/` (`NC-GYM-CARD-WORLD`), `proof/` (`NC-GYM-CARD-PROOF`)
Targets: `gym/card-year/`

This node is a sub-HLD. It holds what its four leaves share and owns no EARS.

## 1. Purpose

nanocrick claims that state indexed by entity, committed to two verified images, survives `kill -9`, storage faults and a change of topology without losing or altering a byte. Its reference workload is three counters per account. The card year puts the claim under a workload in which an error costs money: a year of US credit card accounts, from the authorization request to the monthly statement, in one process and replayable from a seed.

It is written for engineers who want to know whether the engine can carry a real application. They should be able to run the year with one command, run it again under a seeded kill schedule with another, get the same digest from both, and read what was attacked, what broke and what nobody has attacked yet.

When goals compete, resilience comes before performance, and performance before breadth. The thinnest complete path is built and attacked before anything is widened, and every later area lands together with its attack.

**What it is not**

- It is not a payment product, and nothing in it is certified or conformant to a network's or a standard's requirements.
- It holds no real data. Accounts, merchants and purchases come from a seeded generator. No real bank, network or brand is a party to the simulation; real names appear only as titles of cited sources.
- It does not model key management, real EMV cryptography, PINs, currency conversion, interchange, debit, instalments or transfers between banks.
- It has no wall clock, no network connection and no user interface.

## 2. Architecture

```mermaid
flowchart LR
    P["parameters, seed"] --> W["world<br/>generator"]
    O["oracle<br/>rules, no engine code"] -. "model in the loop" .-> W
    W --> F["ingress.bin<br/>manifest"]
    F --> I["intake<br/>edge, network, issuer operators"]
    I <--> T[("slot table")]
    S["settlement<br/>at each TICK"] <--> T
    I --> E["egress: approved legs<br/>dead letters: malformed legs"]
    T --> X["savepoint, export"]
    E --> D["digest"]
    X --> D
    F --> O
    O --> C["compare<br/>every byte"]
    E --> C
    X --> C
```

1. **Legs.** A record reaches one 64-byte slot. A payment message is therefore split into *legs*, one record for each slot it concerns.
2. **Intake.** A chain of operators handles each leg as it is read, three of them up to version 4 and four from version 5 on. The edge rejects malformed legs, the network checks routing and takes in cardholder payments, and the issuer records the other legs. In version 6 the network also answers a request whose issuer is late. The fourth, before the issuer, counts the requests of an account that has a request limit. For an authorization the issuer takes the credit decision there and then, from fields in the account's slot.
3. **Settlement.** TICK records in the stream mark settlement steps, one per virtual hour by default. At each step the engine has drained, and one handler does all work that joins slots: it confirms approvals, releases holds, posts clearings, credits payments, closes cycles, cuts statements and tests on each due day whether the minimum payment was made and, from version 3 on, charges the late fee when it was not. From version 4 on it also ends the holds whose term has run out. Between two steps lies a *window*.
4. **Provisional and authoritative figures.** During a window the account's slot carries provisional figures so that the next decision is right. Settlement replaces them with figures derived from the approvals.
5. **A static stream.** The generator writes the whole ingress file before the run. Clearings follow approvals, so it runs a model of the rules in its loop. The engine's run is then a function of one file.
6. **An independent oracle.** A second program is written from the rules leaf alone, shares no code with the engine side, and predicts egress, dead letters and every slot at every barrier.
7. **Outputs.** Egress holds the approved authorization legs and the dead letters hold malformed records, both in stream order. Every other result is state: the response and fate of each request, each account's books, each statement. The **digest** is one SHA-256 over egress, dead letters and savepoint export. Two runs with the same digest produced the same bytes in all three.

**The command is stricter than the rules.** The rules define an outcome for every stream, and the bare pipeline runs every stream. `card-year run` refuses two things the pipeline would accept: a stream that does not end with a CHECKPOINT and END_OF_STREAM, and a savepoint image committed before the first accepted TICK. In the first case the export would not cover the egress, and in the second nothing shows that the image belongs to the stream. Both refusals change no outcome the rules define; they decline to produce a result that could mislead. Attacks run such streams through the bare pipeline.

Why the work is divided this way, and what else was possible, is in `decisions/intake-and-settlement.md`. Its costs: a hold is released and a clearing posted up to one window after the clearing arrives; an authorization takes two records; an account can receive at most 16 decisions per window; and a commit after a TICK writes the whole table.

## 3. Leaves

| Leaf | Prefix | Owns | Does not own |
|---|---|---|---|
| `rules/rules-design.md` | `NC-GYM-CARD-RULES` | What is computed: time, money, ids, record and slot bytes, intake, settlement, statements, invariants. With them the behaviour of the oracle | How it is executed; the oracle's interface |
| `engine/engine-design.md` | `NC-GYM-CARD-ENGINE` | How it runs on nanocrick: operators and their bytes, the tick handler, assembly, binding a run to its stream, start and resume, the files of a run directory that the pipeline uses | Any payment rule; which results a run is expected to have |
| `world/world-design.md` | `NC-GYM-CARD-WORLD` | The generator, its parameters, the manifest, well-formed and adversarial streams | The outcome of a stream |
| `proof/proof-design.md` | `NC-GYM-CARD-PROOF` | The `card-year` commands, the digest, the interface of the oracle, kill schedule, fault sweeps, topology matrix, comparison, `BREAKS.md`, `RESULTS.md` | The invariants it evaluates |

Where a sibling and the rules leaf disagree about a byte or an outcome, the rules leaf holds.

| Package | Path | Contents |
|---|---|---|
| `nc-gym-card`, binary `card-year` | `gym/card-year/` | modules `wire`, `ops`, `settle`, `world`, `run`, `proof` |
| `nc-gym-card-oracle` | `gym/card-year/oracle/` | the independent model. It depends on no nanocrick crate and on nothing in `nc-gym-card` |

Neither package is published. The oracle's interface is stated completely in `proof/proof-design.md` §9; the generator and the comparison both use it. The oracle is written from the rules leaf by someone who does not read the engine side; that separation is what makes agreement evidence.

## 4. Ids

| | Id |
|---|---|
| Application layout | `0xA0` |
| Application profile | `0x8020` |

The library registers no application ids. In this repository `0x80`/`0x8000`, `0x90`/`0x8010` and `0x91`/`0x8011` are taken by other programs, and an id is never reused.

One table holds every entity. For `A` accounts, `C` statements and `N` approvals per account:

| Slots | Kind | One per | Written |
|---|---|---|---|
| `0` | WORLD | run | at settlement |
| `1 .. A` | AUTH | account: limit, open-to-buy, provisional figures of the window | at intake and settlement |
| next `A` | LEDGER | account: posted balance, confirmed holds, current cycle, payments on their way to the balance | at settlement; at intake by a payment, in eight bytes of its own (rules version 2, up to version 14) |
| next `A × C` | STATEMENT | account and cycle | at settlement, once |
| next `A × N` | APPROVAL | authorization request | at intake and settlement |
| next `A × F` | REFUND | refund, for `F` refunds per account (rules version 9) | at intake and settlement |
| next `A × Y` | PAYOUT | payout of a credit balance: one place for the request that waits, the others for payouts (rules version 14) | the first at intake and settlement, the others at settlement |

`rules/rules-design.md` §2.4 and §4 give the formulas and the bytes. The slot count is fixed for the life of a run, so the plan covers the whole range from the first record.

## 5. The Path, Hop by Hop

*Built*: specified. *Simplified*: present under a house rule. *Absent*: not specified; the area that brings it is named (§6). What belongs to rules version 2, 3, 4, 5, 6, 7, 8, 9, 10, 11, 12, 13, 14, 15, 16, 17, 18, 20 or 21 (`rules/rules-design.md` §1) is marked; the rest is in the slice.

| Hop | State | What there is |
|---|---|---|
| Card or wallet | simplified (versions 10, 12 and 21) | an account is its slot; a chip, a contactless card or a confirmed checkout proves itself by a keyed value made in this house, and a swiped, typed or stored number is only claimed; in version 12 an account can have two tokens and a virtual card, whose numbers are checked against the account that the record names; in version 21 a request names a number and no account, and the card year finds the account by it; no wallet program and no token service exists |
| Opening of an account | simplified | one message with a credit limit and a cycle day, accepted on any day; in version 18 the day that the message states is stored, held inside its settlement window, and the first cycle closes on the first cycle day after it; no application, no check of the ability to pay and no disclosures |
| Terminal or online checkout | simplified (version 10) | the generator plays what came of a presentation: how the card was read, whether an online authentication succeeded, and what a forger sends; no terminal, page or protocol exists |
| Merchant | simplified | a number and a category, carried through |
| Acquirer | absent (clearing positions) | the stream enters as if from one acquirer |
| Network: routing | simplified | an issuer number, checked against the account's issuer |
| Network: stand-in | simplified (version 6) | the network answers when the issuer is later than a timer, within an amount, a daily sum and a daily number, and tells the issuer by an advice; timer, limits and advice are house rules; below version 6 the issuer always answers. In version 17 the limits add up over up to four days, the issuer's late answer is a record, and both parties' figures are compared when such a block ends |
| Issuer: decision | built | open account, correct route, amount within open-to-buy; in version 10 a request that ought to prove itself and does not is rejected before the issuer or the network sees it; in version 12 also a virtual card with money left at a merchant it allows, while the network refuses a token out of its place; in version 20 also, for a request that proves nothing, a ceiling by the way the card was read and points for each cycle; in version 5 also, for an account that has one, a limit on its requests in a statement cycle |
| Life of the approval | simplified | open, cleared or declined; in version 4 a hold expires when its term has run out, and a later clearing is posted and flagged; in version 7 a reversal takes back all or part of an approval; one term for all and no message that extends it, up to version 12. From version 13 on an estimate has a term of its own and a later request extends it |
| Clearing | built | one final presentment per approval, in version 7 up to 32 parts, posted at the next settlement step |
| Settlement between parties | absent (clearing positions) | — |
| Posting and holds | built | per account, at each settlement step |
| Payment by the cardholder | simplified (version 2) | one leg to the account's books, credited at the next settlement step; received until the end of the UTC day; more than is owed becomes a credit balance |
| Payout of a credit balance | simplified (version 14) | on the cardholder's request after five days, or after six statements in credit; decided and booked, not sent; a part can be kept back for open purchases |
| Refund by a merchant | simplified (version 9) | one leg, credited at the next settlement step, also when it fits no purchase or exceeds it; no authorization of the refund |
| Take-back of a refund by a merchant | simplified (version 14) | the whole amount, until the day after the credit, for one of three stated reasons, and not after a payout; the issuer is not asked |
| Statement | simplified | balances, purchases, closing and due dates; in version 2 also the payments received, a minimum payment and a past-due mark, in version 3 the late fee and the most a late fee can be, and in version 8 interest at one rate, the balance it is charged on and the date by which to pay to avoid it, and in version 15 payments that came back and the interest added for them, and in version 16 a second balance at the rate of an offer, or with deferred interest and its last day; no other fees |
| Disputes | simplified (version 11) | a cardholder's billing error claim, what need not be paid while it is open, and the issuer's credit or denial; nobody recovers the money from the merchant, and irregular clearings are posted and flagged |

## 6. Landing Order

An area is done when its rules, its events in the generator, its invariants, its part of the oracle and its attack have landed together. A break found by an attack is recorded with its seed before it is fixed.

| # | Area | Adds | Attack that lands with it |
|---|---|---|---|
| 1 | The slice | One month, 1,000 accounts: opening, authorization, clearing, statement | Seeded and exhaustive kills; storage faults; every topology; invariants at every barrier; the oracle; hostile streams |
| 2 | Payments and the minimum payment | The cardholder pays; the statement asks for a minimum and shows whether the last one was missed | Payments on both sides of the cut-off; every cycle day; month ends |
| 3 | Full year and scale | 2028 with 29 February; more accounts | A year under hundreds of kills; growth until memory or time runs out |
| 4 | Stand-in | The network answers when the issuer is late, within limits, and advises the issuer | Issuer silent for windows around the timer; an answer just before, on and after the deadline; advices lost, repeated and late; limits exhausted within a window; kills between an approval and its advice |
| 5 | Life of an approval | Expiry; reversal and clearing in parts | Clearing just before, at and after the expiry, and restarts within a term; every message late, repeated and out of order; two final clearings; reversal after clearing or above the hold |
| 6 | The rest of the account | Interest, fees and the late fee under Regulation Z | Interest against exact rational arithmetic; late payments around the due day, with their fee; month ends |
| 7 | A rule added mid-year | An operator that claims the slack bytes of a running year; its rule is a limit on an account's requests in a cycle | Savepoint of the old chain resumed under the new, at every barrier it is offered at and with kills on both sides; compared byte for byte with a year run under the new chain throughout, and that one with the oracle. That the old chain ran is attested by the record each life leaves |
| 8 | Disputes | Billing-error claims and chargebacks | Deadlines across month and year ends; disputes of unknown or already disputed items |
| 9 | Tokens and virtual card numbers | Numbers beside the card, their issue and end, controls | Tokens out of their place or past their month; bad check digits; a virtual card spent twice, or past its limit; a kill between an issue, a use and a second use |
| 10 | Front of the path | How the card was read, checkout, and a request that can be forged | Forged, contradictory and malformed presentations, to an issuer in time and to one that is late, which must leave the account as if they had not come; two legs that tell two stories; a kill between them |

Acquirers are no part of area 10. They land with clearing and settlement positions, in an area of their own, whose attack is that positions sum to zero at every barrier. Neither stand-in nor the front of the path needs them: the first adds the issuer's latency and silence, the second what a request proves, and no rule of either asks who sent the request to the network.

Area 5 lands in two parts. Expiry is rules version 4 and comes first; reversal and clearing in parts are rules version 7 and stand on version 6 (`rules/approval-parts-design.md`, `decisions/approval-life.md`). Estimates, their longer term and the requests that extend them are rules version 13 (`rules/approval-kinds-design.md`, `decisions/authorization-kinds.md`). None of them gives money back for a purchase that was cleared: a merchant's refund is an entry of its own and rules version 9 (`rules/refunds-design.md`, `decisions/refunds.md`). It lands before area 8. The payout of the credit balance that a refund can leave, and the take-back of a refund sent by mistake, are rules version 14 (`rules/credit-balance-design.md`, `decisions/credit-balance.md`).

Area 6 lands in parts as well: the late fee is rules version 3, interest at one rate for each account is rules version 8 (`rules/interest-design.md`, `decisions/interest.md`), and a second rate with the order of payments between the balances is rules version 16 (`rules/second-rate-design.md`, `decisions/second-rate.md`). Payments are completed by rules version 15: each has a slot of its own, and one that the bank does not honour can come back (`rules/payments-design.md`, `decisions/payments.md`).

Area 8 lands in parts too: the issuer's side, between the cardholder and the issuer, is rules version 11 (`rules/disputes-design.md`, `decisions/disputes.md`). The other side, in which the issuer recovers the amount from the merchant's bank, needs two parties with an account each and stands with acquirers.

Area 7 is rules version 5 and stands on version 4 (`rules/mid-year-rule-design.md`, `decisions/mid-year-rule.md`). Its claim is about bytes. That the old chain ran before the change is attested by the record of each life and cannot be seen in them. In its first form one manifest names version 5 from the first record. In its second a year has two manifests, each naming its own version, and may change from 4 to 5 or from 5 to 6 (`rules/year-change-design.md`, `decisions/year-change.md`); from 5 to 6 the bytes at the change show that the older version ran, in a year with an accepted `AUTH_DECIDE` before it.

Area 4 is rules version 6 and stands on version 5 (`rules/stand-in-design.md`, `decisions/stand-in.md`). It is the first area in which two parties hold different books, those of the network and those of the issuer. A year is run under version 6 as a whole, or under version 5 first and version 6 from a savepoint on (`rules/year-change-design.md`). That an issuer and the network both answer one request cannot occur in it. It can in rules version 17 (`rules/stand-in-complete-design.md`, `decisions/stand-in-complete.md`), which completes the area: outages of several days, two answers to one request, and a count of what one party promised and the other never heard of.

Area 10 is rules version 10 and stands on version 9 (`rules/front-of-path-design.md`, `decisions/front-of-path.md`). In it a request can be forged for the first time, and be refused for that. A refused request is a dead letter and costs the account nothing, so whoever has no key cannot lock the cardholder out with it. The keyed value it checks is made in this house and protects nothing. A forger who only claims, by a swiped or typed number, is believed. No attack can find him, and he can lock an account out. A year is run under version 10 as a whole.

Area 9 is rules version 12 and stands on version 10 (`rules/tokens-design.md`, `decisions/tokens-and-virtual-cards.md`). Its numbers hide nothing: every record of a version 12 year names the account, and a number beside it is right or wrong for that account. What is tested is who refuses a number, and that an approval takes its amount from a virtual card once. A year is run under version 12 as a whole.

Rules version 20 completes areas 9 and 10 and stands on version 17 (`rules/entry-limits-design.md`, `decisions/entry-limits.md`). It bounds what a stolen number can take in a cycle, at the price that a stranger can lock the cardholder out of every purchase that proves nothing, it bounds the numbers that such a purchase may carry, since one with the last number took the account out of service (a stranger still can, with one for every sixteen numbers), and it gives a virtual card back what an approval did not use. Every amount in it is this house's own. Its attack is that each limit refuses what nothing else would have refused, that points survive a kill and are paid once, and that an amount comes back once. A year is run under version 20 as a whole.

Rules version 21 stands on version 20 and takes the account out of the request (`rules/card-numbers-design.md`, `decisions/card-numbers.md`). The numbers are drawn, the stream says once whose each one is, and a wrapper around the source finds the account before the engine takes a slot. The list it keeps is the first state beside the slot table. What is tested is that a kill leaves the two in step: a number that was given after the last commit is unknown again, and one that was given before it is not.

Accounts that open during the year are rules version 18 (`rules/account-openings-design.md`, `decisions/account-openings.md`). They belong to area 3: a year in which no account opens is not a full one. Their attack is a set of openings on and beside the days on which cycles close, with TICKs missing around them and kills between the opening and the step that finds it.

An area that has not landed is described in no result as working.

## 7. Words

Each word is defined once, in the document that owns it, and used in that sense by all leaves.

| Word | Owner |
|---|---|
| message, leg, payment, due test, intake, window, settlement step, effective TICK, approval, hold, open-to-buy, decision log | `rules/rules-design.md` §1.1 |
| barrier, clean barrier | `rules/rules-design.md` §7 |
| well-formed stream | `rules/rules-design.md` §9; the checked properties in `world/world-design.md` |
| manifest, seed, mutation, stream identity | `world/world-design.md` |
| run tag, run directory, resume point, untagged image, verdict | `engine/engine-design.md` §5 |
| digest, life (of a process), survivor, break, and the oracle's interface | `proof/proof-design.md` |

## 8. Source Registry

What a payment system must do comes from published documents, in tier order. A question no source settles becomes a *house rule*: a named value labelled as the card year's own (`rules/rules-design.md` §11).

**Grades.** *Opened and verified*: the text was read at the publisher and compared with the use made of it. *Read as text*: the text of a manual that binds other parties than the card year was read, from a saved copy of the publisher's PDF, and compared with the use made of it; cited by rule number and paraphrased, never copied into the repository, and without a claim of conformance; what it does not say is stated where it is used. *Reported, not opened*: known from a catalogue listing or a secondary report; cited for structure and names only, never for wording or field paths. *Read as a summary*: the text at the publisher's link was read through a tool that returns a summary of it, not the text; cited by rule number for substance, never for wording. A figure from a source graded as reported or as a summary may be mentioned only with the word "reported" at the figure, and is never the basis of a behaviour. The default settlement period, for example, is the card year's own house rule.

Third-party documents are not copied into the repository.

### 8.1 Sources

| Tier | Title | Version | Link | Grade | Used by |
|---|---|---|---|---|---|
| 0 | ISO 20022, Acquirer to Issuer Card Messages (ATICA) | cain.001 to cain.006 V05; others V04 | https://www.iso20022.org/iso-20022-message-definitions | reported, not opened | names of messages |
| 0 | ISO 18245, Retail financial services, Merchant category codes | ISO 18245:2023, edition 2 | https://www.iso.org/standard/79450.html (catalogue) | reported, not opened | the generator's merchant categories; the codes are carried and decide nothing |
| 1 | EMV Payment Tokenisation Specification, Technical Framework (EMVCo) | 2.4, 9 July 2026 | https://www.emvco.com/?p=10888 | reported, not opened | area 9 |
| 1 | EMV Integrated Circuit Card Specifications, Books 1 to 4 (EMVCo) | 4.4 | https://www.emvco.com/document-search/ (search page; no page of its own found) | reported, not opened | area 10 |
| 1 | EMV 3-D Secure Protocol and Core Functions Specification (EMVCo) | 2.3.1.1 | https://www.emvco.com/?p=90401 (article on the version) | reported, not opened | area 10 |
| 1 | Payment Request API (W3C) | Candidate Recommendation Draft, 17 November 2026 | https://www.w3.org/TR/2026/CRD-payment-request-20261117/ | reported, not opened | area 10 |
| 1 | HMAC: Keyed-Hashing for Message Authentication (IETF) | RFC 2104, February 1997 | https://www.rfc-editor.org/rfc/rfc2104 | opened and verified | area 10, the evidence value |
| 1 | Identifiers and Test Vectors for HMAC-SHA-256 and others (IETF) | RFC 4231, December 2005 | https://www.rfc-editor.org/rfc/rfc4231 | opened and verified | area 10, the check of both programs' keyed hash |
| 1 | US Secure Hash Algorithms (IETF) | RFC 6234, May 2011, which restates FIPS 180-4 | https://www.rfc-editor.org/rfc/rfc6234 | opened and verified, for SHA-256; FIPS 180-4 itself not opened | area 10, the oracle's own hash |
| 1 | Secure Payment Confirmation (W3C) | Candidate Recommendation Draft, 30 November 2026 | https://www.w3.org/TR/2026/CRD-secure-payment-confirmation-20261130/ | opened and verified, for its §9.1 | area 10, what an online confirmation binds |
| 2 | Transaction Processing Rules (Mastercard) | 9 June 2026 | https://www.mastercard.com/content/dam/mccom/shared/business/support/rules-pdfs/transaction-processing-rules.pdf | rules 2.2.2 and 2.3 and the definition of stand-in read as text, for the global text and that of the United States Region; rules 2.5 to 2.13.2, 3.3.1 and 3.14 to 3.15.1 read as text | areas 4 and 5, with the kinds of authorization (`rules/approval-kinds-design.md` §14), and merchant refunds and their take-back; the reported time limit named in `decisions/intake-and-settlement.md` |
| 2 | Mastercard Rules | 1 December 2026 | the publisher's rules page; PDF, SHA-256 begins `34a1fc09281a74ca` | read as text for rule 6.1.4 | area 9, who keeps the numbers and checks a token's value |
| 2 | Security Rules and Procedures, Merchant Edition (Mastercard) | 4 August 2026 | the publisher's rules page; PDF, SHA-256 begins `ebfd7a202b9008b2` | read as text in part, and searched | the limits by entry method; nothing is taken from it |
| 2 | Fact sheet on smallest and largest transaction amounts (Mastercard) | February 2015 | the publisher's rules page; PDF, SHA-256 begins `fa05c16b035bdf25` | read as text, whole | the limits by entry method; nothing is taken from it |
| 2 | Mastercard Switch Rules | 16 December 2025 | the publisher's rules page; PDF, SHA-256 begins `e05cec910a337c84` | read as text for sections 5.4.6 and 5.4.14 | what ties a further request to its first one; merchant refunds |
| 2 | Chargebacks Made Simple (Mastercard), an overview | July 2025 | the publisher's rules page; PDF, SHA-256 begins `6a759e5677b7681a` | read as text for section 6.1 | merchant refunds |
| 3 | Regulation Z, 12 CFR Part 1026, with Supplement I and Appendix M1 | eCFR, issue of 2026-12-22 | https://www.ecfr.gov/current/title-12/chapter-X/part-1026 | opened and verified, for the sections of §8.2 | the slice's statement; areas 2, 6 and 8 |
| 3 | Credit Card Penalty Fees (Regulation Z), final rule of the CFPB | 89 FR 19128, 15 March 2024 | https://www.govinfo.gov/content/pkg/FR-2024-03-15/html/2024-05011.htm | opened and verified, for its effective date, its amounts and its comment 52(b)(1)(ii)-2 | the note under §8.2; area 6 |
| 3 | Order staying that rule, *Chamber of Commerce v. CFPB* (N.D. Tex.) | 10 May 2024 | docket 4:24-cv-00213-P, document 82: https://storage.courtlistener.com/recap/gov.uscourts.txnd.387342/gov.uscourts.txnd.387342.82.0.pdf | opened and verified; SHA-256 `ab9d3ccc883aa760731d6b4847121696c65d103e2bade09e6da08a89ee125b94` | the note under §8.2; area 6 |
| 3 | Opinion and order refusing to lift the stay, same case | 6 December 2024 | document 128: https://storage.courtlistener.com/recap/gov.uscourts.txnd.387342/gov.uscourts.txnd.387342.128.0.pdf | opened and verified; SHA-256 `8f74668932a837bb7f47a30b5190175f6588c3105c196d7d876d79ae66d226c8` | the note under §8.2; area 6 |
| 3 | Order vacating the 2024 credit card penalty fee rule, *Chamber of Commerce v. CFPB* (N.D. Tex.) | 15 April 2025 | docket 4:24-cv-00213-P, document 150: https://storage.courtlistener.com/recap/gov.uscourts.txnd.387342/gov.uscourts.txnd.387342.150.0.pdf, linked from the CFPB's page on the rule, https://www.consumerfinance.gov/compliance/compliance-resources/consumer-cards-resources/credit-card-penalty-fees/ | opened and verified; SHA-256 `fb568908603e730ee56ad84ca6fb640e29d533bc17e8d15ee4c5de88e2dc9ca8` | the note under §8.2; area 6 |

Retrieval date of tier 3: 2026-12-23; of the 2024 rule, the two orders of 2024, 1026.14, 1026.60 and Supplement I as of 2024-05-01: 2026-12-25; 1026.6 and 1026.51: 2026-12-30. Tiers 0 to 2: listings read on 2026-12-25; no document retrieved and no SHA-256 obtained, but for the three RFCs and the W3C draft on payment confirmation, opened on 2026-12-30, and for the Mastercard rules. The rules named above were read as text on 2026-12-30, in the document of 9 June 2026 with SHA-256 `bba82793625e3e41747beca388ff5e7260c55571000c685f98ea9faa15e910fa`.

### 8.2 Regulation Z files

SHA-256 of the XML served by the eCFR, for the issue of 2026-12-22 unless the row names another date. 1026.6, 1026.14, 1026.54 and 1026.60 are for the interest of area 6 (`rules/interest-design.md` §13), 1026.7, 1026.12, 1026.13 and 1026.52 to 1026.54 also for the disputes of area 8 (`rules/disputes-design.md` §15). Of Supplement I the comments 55(b)(3)-4.iii and 56(b)(2)-1.ii are for the estimates of area 5 (`rules/approval-kinds-design.md` §14).

| Part | SHA-256 |
|---|---|
| 1026.2 | `1c945d2eb7e2d7a9306a39a3aee99e639714d0be3ae91ac22090988ea0581b7e` |
| 1026.5 | `da398b52e53583015c39664fcc6b47b4064a60491b6ac70cb7c6782a8c8837f1` |
| 1026.6 | `1317bd9301b8bf98f6ac270be694d9700e532a13bb89105394e08f97a1105309` |
| 1026.7 | `cec7f74c90ce867e73a90981ce0a6f6718d7516fafbe1ec6058dccb68e7bce8d` |
| 1026.8 | `b1cb8db808fe3d7841d32057a00ba43f597a59de43d215b22413fad825766f2e` |
| 1026.10 | `8ba7cc0be0e33268a3f56d6781d0bdb81ff85f0f1f1e8ca04c3760b5aa9f5d8d` |
| 1026.11 | `a761d7fa10991b1fd081f08f1890294f33268f2ab5538b2b598eeb2c355e7731` |
| 1026.12 | `c4b8895e2e492f97884b0ae344be89e437715fc16f521b5ef6f56e5264d38f67` |
| 1026.13 | `9f1b70e91cc67739e1bc86196ee187d5d77448c1bd9a47b7e589fa66711c3d3b` |
| 1026.14 | `616d2daa460f6ac9a9a10e3740d5dd210b432f744d3dc08f4e6bb68c6f0869da` |
| 1026.51 | `3c406116cd9b9b036ca75dd7d1029540bced8a015bdea76e9d514c34181dc03f` |
| 1026.52 | `fd25248828f3a706348274f1143cfaaca9df15d895d4047fa8305ab344cbd8ee` |
| 1026.52, as of 2024-05-01 | `93528f0a6238bc5fc52ba7d5037ec010bc628f95b3c1e5dbd2d81d20c9e282cc` |
| 1026.53 | `b726fd015bd3d2a9fe5db7bc362d08c777e5a37e4e276f7aaae9d32e17a13a82` |
| 1026.54 | `66b5a4d51013859eaa62e74fdacdb7fb713889f20e2facc9adc7d2f069f87f74` |
| 1026.55 | `0b755fb50680625e0e0bfbe5462e74f4eafbca7f1fa12420042523e64ff3d0b6` |
| 1026.60 | `acfddaef19631cfe6ac3e7caad91ec5bb285111f1cca106e8290556920fc953c` |
| Appendix M1 | `adcbde9e4dda34ada285560195c1fb46a5161c3bd639acbeb967e621a08ce7b6` |
| Supplement I | `77948e53bd3a024f2290a1b852e3f8c249f29e0ca4d742f8835970f8ce7e0038` |
| Supplement I, as of 2024-05-01 | `9d37404c2d261d51080bdfcac0efeafb166fa30d6f2646b8bb2e86bbdc839162` |

The text of 1026.52(b) in this issue still carries the amendments of a 2024 rule that a federal court vacated on 15 April 2025 (§8.1): its late-fee amounts and its exemption of smaller issuers. That rule had been stayed before its effective date. None of the sources in §8.1 says which amounts have been in force since the vacatur. `decisions/regulation-z-gaps.md` decides the default amounts of the late fee, which is rules version 3 and the first part of area 6, and `rules/rules-design.md` §13 sets out what is printed, what is established and what is not.

## 9. Tensions with the Project's Tenets and Goals

Eight choices strain the project design (`docs/high-level-design.md`). Each is taken knowingly.

| Choice | Tenet or goal it strains | What the card year does about it |
|---|---|---|
| Every commit after a handled TICK writes and hashes the whole table | *Bounded memory and atomic crash safety over in-place convenience*, which leans toward incremental Merkle commits | Accepts it and measures it in `gym/card-year/RESULTS.md`. Marking only the pages a handler wrote is a request to `NC-CORE-RT` (`engine/engine-design.md` §8). |
| One approval slot is allocated in advance for every request an account may make | The same tenet, for bounded memory | State is bounded by the run parameters and never grows during a run. It does grow with the plan: accounts times approvals per account, whether used or not. The places of refunds, disputes and payouts (rules versions 9, 11 and 14) are allocated in the same way. A directory of block sizes can replace the uniform block (`rules/rules-design.md` §16). |
| A request number names a place in a table whose size is fixed before the run, and the window of an account only moves forward | The same tenet, from its other side: what is bounded can be used up. No tenet promises an application that it stays reachable, but the purpose of §1, an error that costs money, asks for it | From version 20 on a request without a proof leaps over fifteen numbers at most, so one request no longer ends an account. A stranger who knows the bare number still can: with one request of a cent for every sixteen numbers that are left no purchase is answered for the rest of the run, by chip and phone either. A hundred requests of a cent use up the points, and unproven purchases are declined until the cycle closes. Accepted and stated (`rules/entry-limits-design.md` §3.1, `decisions/entry-limits.md`): the rules have no way to put numbers back. |
| From rules version 21 on a list of card numbers stands beside the slot table, in memory and in a file `numbers.bin` | *State identity*, state indexed by the entity: until then everything that a run knows is in the slots, and one image is all that a restart needs beside the input. And *Bounded memory*: the file grows during the run | The list cannot be a slot, since the number is what leads to the account. It takes the way that the engine has for a slab: entries are only appended, they are synced before the barrier they belong to, the image holds the length that counts, and a restart cuts the file there. It has at most four entries for each account. The image and the file belong together: an image whose entries are not all in the file is refused (`rules/card-numbers-design.md` §6, `engine/engine-design.md` §25). |
| From rules version 11 on a credit after a dispute gives back the fees and the interest that an amount caused, worked out from the sums that the slots keep and not from the records | *Bounded memory*, from its other side: what a slot does not keep cannot be judged again exactly. A cycle keeps one sum of its payments and one of its daily balances, an approval what its last cycle posted | Where the table does not say enough, the difference goes to the cardholder. The cases are listed (`rules/disputes-design.md` §7.4 and §13.1), each with its example or the reason why no invariant judges it, and a comparison with a year without the purchase bounds the first of them. |
| From rules version 13 on a purchase can have several approval slots, one for each request, and no slot is the purchase. What is held for it is moved between them at settlement | *State identity*, state indexed by the entity: here the entity is spread over slots that only a number in each ties together, and what one of them says is true only beside the others | No operator reaches from one slot into another. Settlement alone does, in one step and in ascending number, so that a barrier never shows half a join. Two invariants add up the slots of a purchase at every clean barrier, and a settlement that visits every slot is compared with the one that visits the noted ones (`rules/approval-kinds-design.md` §10, `proof/proof-design.md` §23.3). |
| Rules version 15 allocates in advance a slot for each payment number, `PLACES + 1` for each account, and 24 slots of history | The same tenet, for bounded memory | State stays bounded by the run parameters, and what a payment that comes back needs survives a kill because it is in the table. In exchange each account of a full-size year has about 100 slots more, used or not, and every commit hashes them (`rules/payments-design.md` §4.2, §8.3). |
| The attack suite has a long tier that runs for more than minutes | *Proof on a laptop*: every reliability claim is a `cargo test` that runs in minutes | The fast tier runs under `cargo test`, attacks every claim the card year makes at reduced scale, and is the proof the goal asks for. The release and long tiers are additional evidence, on the same laptop (`proof/proof-design.md` §15). |

## 10. Decisions & Alternatives

| Decision | Chosen | Rejected | Why |
|---|---|---|---|
| **Where work that joins entities happens** | Operators at intake, a tick handler at settlement (`decisions/intake-and-settlement.md`) | One slot per account; a closed loop; a chain of pipelines; all rules in the handler; changes to the engine | Keeps the per-record decision and a single savepoint, on the engine as it is. |
| **What a run reads** | A file complete before the run | A live generator that reacts to the engine | The run is a function of bytes that can be hashed, kept and replayed. |
| **What a run's result is** | Approved legs, dead letters and the savepoint export, joined in one digest | A report format of its own | The three files are what the engine already guarantees byte for byte. Statements and decisions are readable renderings of the export. |
| **Rules apart from engine** | Two leaves, and an oracle written from the rules leaf | One leaf with the oracle as a test helper | An oracle that shares code or an author's assumptions with the engine side repeats its mistakes. |
| **One table for all entities** | Slot kinds by id range, one profile | A pipeline per entity kind | A pipeline has one table. Several pipelines would have several savepoints and no common commit. |
| **What the command accepts** | Less than the rules define: it refuses a stream with an uncovered end and an untagged image | Running every stream the rules define | A digest is worth something only when export and egress describe the same point of one stream. The rules stay total, so the oracle and the attacks still cover the refused cases. |
| **Who owns the oracle's interface** | The proof leaf; its behaviour is the rules leaf's | The rules leaf for both | The comparison and the generator are the interface's users, and neither the rules nor their author needs to know it. |
| **When acquirers arrive** | With clearing and settlement positions, in an area of their own | With stand-in; with the front of the path | Stand-in is between network and issuer, and the front of the path between card and issuer. An acquirer in either would be a label without a rule. |
| **When attacks are written** | Each area lands with its attack | All features, then all attacks | A break in the base is cheapest to find while little stands on it. |
| **What follows the slice** | Payments and the minimum payment, then the full year; stand-in and the life of an approval after that | Stand-in and the life of an approval first, payments with the rest of the account | Without payments every account reaches its limit within months, and in a year of traffic four requests in five are declined. Such a year proves little: it tests declines, and hardly any clearings, postings or changing balances. |
| **Where the card year does less than Regulation Z** | Stated in the rules; version 3, with the late fee, credits an overtaken payment whose number is at most five below the highest and names the possible late fee on a statement (`decisions/regulation-z-gaps.md`) | Repairing all of these gaps at once; leaving them unstated | Of these gaps only the overtaken payment loses money, and the possible late fee costs one phrase of text. The rest is stated at no cost, and a repair would change outcomes, take bytes that interest needs, or be an area of its own. |
| **From which day an account opened during the year counts** | The day that its message states, held inside the settlement window in which the message is read, and stored once (`decisions/account-openings.md`, HR-O2) | The last day of that window; the day of the message wherever the window lies; no stored day | One missing TICK then leaves out no statement that is owed, and a wrong date does harm in one window only. Without a stored day a step cuts statements for days before the account existed. |
| **Use of sources that could not be opened** | Cited for names and structure, or for substance where a summary was read, and graded so; a figure only as "reported" | Leaving them out; citing them as read; banning figures altogether | The reader learns where a rule's shape comes from and how far to trust it. |

## 11. Open Questions & Future Decisions

**Requests to the engine.** The needs the card year meets in `crates/` are listed in `engine/engine-design.md` §8, those of the attack suite in `proof/proof-design.md`. In short: a savepoint bound to its ingress, a lock on the savepoint, mandatory CRCs, a bound on epoch jumps, a digest of the committed sinks, dirty marking by written page after a tick, record emission, tracked access to a second slot, and reason codes chosen by the application. The owning `NC-CORE` leaves decide them; the card year works without them.

**Later decisions**

1. Whether the approval blocks keep one size at full-year scale (`rules/rules-design.md` §16).
2. Whether an account that changes its rate by notice keeps the old balance in the slots of an offer (`rules/second-rate-design.md` §12).
3. Whether clearing positions need more than the WORLD slot when there are several acquirers.
4. Whether an approval that the issuer confirms late uses points of the entry limits (`decisions/entry-limits.md`, element 3). Version 20 says no.

## 12. References

- `docs/high-level-design.md` §5; `docs/intent/gym/hld-gym.md`
- `docs/intent/core/abi/abi-design.md`, `docs/intent/core/state/state-design.md`, `docs/intent/core/runtime/runtime-design.md`
- `docs/intent/dst/sim/sim-design.md`, `docs/intent/dst/conformance/conformance-design.md`
