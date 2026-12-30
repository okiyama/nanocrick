---
node: card-year
---

# Decision: The Wire Edge, Published Message Formats and the Card Year's Records

## Context

The card year reads and writes 128-byte records of its own. Card systems exchange messages in published or widely described formats. The *wire edge* is whatever stands between the two: a table in a document, a converter, or a listener. This document decides how far it goes, and when.

Two formats matter. The acquirer-to-issuer messages of ISO 20022 (ATICA) are published free of charge, as schemas and a definition report. ISO 8583 is what card engineers recognise; the standard is sold, and open-source projects describe it.

Neither supplies the card year's behaviour. Both say how a request or an answer is written down. When credit is granted, held or released comes from elsewhere or is a house rule.

**What the comparison of the fields shows** (`../rules/wire-edge-mapping.md`)

- Amount, time, merchant and category of a request have a place in both formats, and so has the response in its answer. For a clearing in ISO 8583 the places of the message number, the time and the approval are not confirmed by any source read.
- The issuer has a place in ATICA and none in ISO 8583, where it is computed from the account.
- The fields an engineer looks at first have no value in the card year: card number, acquirer, how the card was read. Areas 9 and 10 bring them.
- Account openings, cardholder payments and request limits are the issuer's own events. No card message was found for them.
- Egress holds approvals only. A decline is a code in the table, so a file of all answers needs the savepoint export as well.

## Decision Elements

**Gates**

- **G1, a run is a function of one finished file** (inherited, `../card-year-design.md` §10).
- **G2, every rules version keeps every byte** (inherited): records, slots and digests do not change because an edge exists.
- **G3, variable-length data stays at the boundary**, and what runs is Rust (`AGENTS.md`). Tools in other languages may test.

**Weighted criteria**

- **C1, nothing invented that looks sourced**: major. A field filled only to satisfy a format is filler, and labelled so.
- **C2, the thinnest complete slice first**: major.
- **C3, an attack that can fail** lands with any code: major.
- **C4, recognisable to a payments engineer**: moderate.

## Options in the Domain

### 1. How far does the edge go?

| Option | Judgement |
|---|---|
| Nothing; the card year says that it speaks no published format | Honest and cheap. Later areas would not learn what a message asks of them |
| **A field mapping in the documents** | Costs a table that every later area keeps true. It shows which parts of a record are published and where the card year departs |
| A converter between files, for either format | Shows that the records carry enough to rebuild a message, and back. Before areas 9 and 10 it would have to invent card number, acquirer and entry mode (C1) |
| A listener that answers a client while it runs | Fails G1. Somebody must write the TICKs, every request must be on disk before the pipeline sees it, and no answer may leave before it would survive a crash. Replaying messages against a finished run would look like a listener and prove nothing |

### 2. Where does a converter stand?

| Option | Judgement |
|---|---|
| **Beside the run, between files**: one command writes messages from a run directory, another writes a stream and its manifest from messages | The pipeline does not know that the edge exists. A converter that is killed starts again |
| Inside the run, as a source and a sink | The message file would have to be hashed and bound to the run as well, and every restart find its place in a file of variable-length messages |
| Through `nanocrick-ingress` | It yields one record for each unit it reads, and a request is two; no expression computes a slot number; it reads neither format |

### 3. How does a message find its approval?

| Option | Judgement |
|---|---|
| **The card year's own identifier**, the approval's slot number, in the element for the life cycle of a transaction | No state. A repeated message lands on the slot of the first. It reads only what the card year wrote, and edits of it |
| A dictionary from foreign identifiers to approvals | Reads messages of any origin that name a known account. Two requests that it takes for one lose money without any record being wrong, so it needs rules and an oracle of its own |

### 4. What stands beside a file of messages?

| Option | Judgement |
|---|---|
| **A companion file**: the stream's manifest, then one line for each opening, payment and limit | The manifest states every run parameter and the hash of the stream. The issuer's events keep their own names |
| The nearest published message for each event | Gives a real message a meaning it does not have (C1) |
| Arguments of the command | A stream without openings declines every request |

### 5. Does the message number travel?

| Option | Judgement |
|---|---|
| **Yes, whole**: in ATICA in the exchange identifier; in ISO 8583 in a private element, beside the year and the fraction of a second | Six digits are all that the trace number of ISO 8583 has. The round trip is exact for every number a record can hold |
| No; a reader counts again | One message left out changes every later number, and nothing says so |

## Selection

**The marked options.** Now, documents only: the mapping of `../rules/wire-edge-mapping.md`, each name with the grade of its source. No code, no rules version, no digest.

**A converter follows areas 9 and 10**, as module `edge` of package `nc-gym-card`, which `run` never calls. Both formats go through one middle form, a list of messages with named fields.

**Which format comes first in code is open**, leaning to ATICA: it is the project's published source, and ISO 8583 is the one engineers recognise. The choice changes nothing else in this document. It falls due when the converter does.

**There is no listener.** It would weaken the claim the card year exists to prove. A live mode wanted for its own sake is a decision of its own.

**An open-source project stands in the source registry for ISO 8583**, `moov-io/iso8583` at a stated commit, as a secondary description outside the tiers (`../card-year-design.md` §8.1).

**What each later area owes** is a table of its records beside the two formats, when it lands (`../rules/wire-edge-mapping.md` §10).

**What is given up**

- No program reads or writes a published format.
- Hostile streams, which carry most of the attack on the rules, will not pass a converter: only a well-formed stream, W1 to W20 of `../world/world-design.md` §7, has a form as messages. A request sent to a wrong issuer is therefore never converted.
- Nobody can send the card year a message of their own.
- A payments engineer who judges by a live client is not served.

**What would reopen it.** The schemas of ATICA, once opened, contradict the names of the mapping; or someone has messages of their own to bring, which asks for the dictionary of question 3.

## The Attack That Lands with a Converter

**What agreement rests on**

- **Round trip.** A well-formed stream, written as messages and read back, gives the same `ingress.bin`, byte for byte, and so the hash its manifest states. A stream of more than 1,000,000 messages is among them.
- **An outside reader.** ATICA messages validate against the publisher's schema, kept out of git, its hash in the registry. ISO 8583 messages are unpacked by `moov-io/iso8583`, and the reverse. The values so read are compared with the record as the oracle decodes it.
- **An absent tool** is reported as unavailable, never as passing.

| Edge | Cases |
|---|---|
| Values | amounts 1 and 99,999,999; the first and last instant of the range; 29 February; message numbers 999,999 and 1,000,000; the greatest account, request, merchant and issuer number |
| Messages | cut at every byte; two run together; an element missing, repeated or out of order; a wrong bitmap bit; a length beyond the end; bytes that are not text; an XML entity that expands |
| Meaning | another currency; a wrong issuer, refused by the writer of ISO 8583 and carried by that of ATICA; a clearing before its request; the same message twice; two messages with one identifier and different amounts |
| Companion file | absent; from another stream; an event missing; two events, or an event and a message, with one number |
| Files | a kill while a file is written; a message changed after conversion |

A bad message ends in a list of refusals with its position and reason, never in a panic, and never in a record that differs from it silently.

**How it could pass while the edge is wrong**

1. **Writer and reader share a mistake.** With merchant and category exchanged in both, the round trip is perfect. The outside reader finds it, and a planted exchange of two fields must be caught.
2. **The message carries the record.** A private element with all 128 bytes makes every round trip succeed. The one private element holds the message number, the year and the fraction of a second and nothing else. For each field that the message carries (`../rules/wire-edge-mapping.md` §9.1) a test changes that field alone in the message and expects exactly the matching record field to change.
3. **The reader generates instead of reading.** The manifest in the companion file holds the seed. The same test finds it.
4. **Validity is taken for meaning.** A schema and a codec accept any well-formed value. Results say "valid against the schema" or "agrees with `moov-io/iso8583`", never "conformant".
