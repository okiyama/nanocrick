---
node: card-year
---

# Decision: The Wire Edge, Published Message Formats and the Card Year's Records

**Status: draft for decision. Nothing described here is built, and no option is chosen until Julian chooses it.**

## 1. Context

The card year reads and writes 128-byte records of its own. Card systems exchange messages in published or widely described formats. The *wire edge* is whatever stands between the two: a table in a document, a converter, or a listener. The parent's list of hops (`../card-year-design.md` §5) has no row for it. The rules leaf names only two correspondences, `AuthorisationInitiation` and `FinancialInitiation`, and states that no element path, field length or code value of ISO 20022 is used (`../rules/rules-design.md` §3.2, §13).

The question is how far the edge should go, and when.

**The two formats**

| | ISO 20022 acquirer-to-issuer messages (ATICA, `cain`) | ISO 8583:1987 |
|---|---|---|
| Who describes it openly | The standard's own registration authority: XML schemas and a definition report | Open-source projects. The standard itself is sold |
| Rank in the source registry | Tier 0 | None. A project's description is a secondary source |
| What was read for this document | The catalogue listing. For element names, the Rust types that the package `rust_iso20022` 0.1.6 generated from the schemas | The field table `specs/spec87ascii.go` of `moov-io/iso8583`, commit `a94a3c2` (Apache-2.0) |
| What was not read | The schemas and the definition report. The site refused a scripted download | The standard, and every network's own dialect. The dialects are member-only and are never a source here |
| What stays unknown | Which elements are mandatory (the generated types do not show it), what each element means in prose, the values of the response codes | The values of the response codes, and what a real counterparty would demand |

Neither format supplies the card year's behaviour. Both say how a request or an answer is written down. When credit is granted, held or released comes from elsewhere or is a house rule.

*Leg*, *window*, *settlement step* and *approval* are used as in `../rules/rules-design.md` §1.1. A *message* here is one document or byte string in a published format.

## 2. Criteria

In the project's order.

- **K1, resilience before performance before breadth.** An edge adds breadth. It may not weaken the claim that a run is a function of one file.
- **K2, every rules version keeps every byte.** Records, slots and digests do not change because a converter exists.
- **K3, the thinnest complete slice first.**
- **K4, an attack that can fail lands with it.**
- **K5, variable-length data stays at the boundary**, and what runs is Rust (`AGENTS.md`). Tools in other languages may test, never run in the path.
- **K6, no invented content that looks sourced.** A field filled only to satisfy a format is labelled as filler.

## 3. What the Records Already Carry

The legs of an authorization and its clearing, set beside the places a message has for them. ATICA names are paths below the message's root element, as the generated types spell them.

| Card year | ATICA | ISO 8583:1987 | Fit |
|---|---|---|---|
| Record kind | message type and `Hdr/MsgFctn` | message type indicator | Good. Two legs are one request message |
| `primary_value`, cents | `TxAmts/Amt` | field 4, 12 digits | Good. How ATICA writes the minor unit must be read first |
| Currency, always the US dollar | `TxAmts/Ccy` | field 49 | A constant, not on the record |
| `timestamp_ns`, milliseconds used | `TxId/TrnsmssnDtTm` | field 7, 10 characters | ISO 8583 loses something: ten characters cannot hold a year and milliseconds together |
| `sequence_id`, message number | `Hdr/XchgId`, 35 characters | field 11, 6 digits | ISO 8583 repeats numbers after 999,999 messages, which a larger world passes |
| Account | `AcctFr/Id`, or `Card/PAN` | field 2, a card number | **Missing.** An account is an index until area 9 brings card numbers |
| Approval slot, that is account and request number | `TxId/LifeCyclId`, 36 characters | field 37, 12 characters | Fits as a house format. No outside party sends it (question 3) |
| `merchant` | `Accptr/Id` | field 42 | Good, as digits |
| `mcc` | `Cntxt/MrchntCtgyCd` | field 18 | Good for four-digit codes |
| `issuer` | `Issr/Id` | none in the field table read | ISO 8583 must infer it from the card number |
| Response code | `PrcgRslt/RspnCd` of cain.002 | field 39, 2 characters | Needs a translation table whose values no source read here supplies |

**In a message and not in the card year:** acquirer, sender and receiver, card number and expiry, how the card was read, terminal, approval code. Areas 9 and 10 supply most of them.

**In the card year and not in these messages:** account openings, cardholder payments, TICK, CHECKPOINT and END_OF_STREAM. They are the card year's own events under every option.

**Answers are only partly in the output.** Egress holds approved requests. A decline is a code in an APPROVAL slot, written when its window closes, so a file of answers needs the savepoint export as well.

**A hint for stand-in.** ATICA's message function is an external code. A republished copy of that code list, not checked at the publisher, has `ADVC` for an advice, described as reporting something already done and asking for a response, beside `REQU` and `NOTI`. If that holds, the initiation message with this function would serve as the advice under stand-in.

## 4. The Questions

### Question 1. How far does the edge go?

**1A. Leave it out and say so.** The card year keeps the two names it has. The README says that it speaks no published format.

**1B. A field mapping in the documents.** The table of §3 becomes part of the rules leaf, each row with its source and grade, and with a list of what has no counterpart. No code.

**1C. A converter for ATICA-shaped files.** Two commands. One renders a stream and its results as XML messages; the other reads such messages and builds a stream. "Shaped" means: valid against the published schema, with no claim of conformance.

**1D. An ISO 8583 adapter.** The same two commands with ISO 8583:1987 in ASCII. Messages are packed and unpacked in Rust and tested against `moov-io/iso8583`.

**1E. A listener.** The card year accepts TCP connections and answers a stock ISO 8583 client while it runs.

| | 1A | 1B | 1C | 1D | 1E |
|---|---|---|---|---|---|
| Cost | a sentence | a table, kept true by every later area | a writer and a reader for about fifteen elements; reading the definition report | a codec for about a dozen fields; a Go tool for the test | a server, a clock, a log and a recovery protocol, on top of 1D |
| Shows | the scope, honestly | which parts of the WHAT are published, and where the card year departs | that the records carry enough to rebuild tier 0 messages, and back | the format card engineers recognise, checked by code the card year did not write | a stranger's client getting an answer |
| Bytes and rules version | none | none | none | none | none in slots, but a run is no longer a finished file |
| Oracle, invariants | untouched | untouched | untouched; the edge has checks of its own | as 1C | the oracle can judge only the log, after the run |
| Attack | none | a cold reader checks each row against its source | §6 | §6 | connection loss, slow clients, kills between decision and answer |
| Engine | — | — | as it is | as it is | request 4 of `../engine/engine-design.md` §8 for declines, and a source that writes its log first |

What decides against 1E for now is what a run *is*. The parent says: no network connection, no wall clock, and a file complete before the run. A listener has no such file, so three things must be invented:

- Somebody must write the TICKs.
- Every request must be on disk before the pipeline sees it. The zoo's log-first source shows a way (`docs/intent/zoo/zoo-design.md` §2.5).
- An answer must not leave before it would survive a crash, and today it does so only at the next commit.

A replay of ISO 8583 files by an outside client against a *finished* run would look like a listener and prove nothing.

**Recommended: 1B now, 1C after areas 9 and 10, then 1D on the same middle form. 1E stays out until a live mode is wanted for its own sake.**

1B costs little and tells the later areas what a message will ask of them. Code before areas 9 and 10 would fill the card number, the acquirer and the entry mode with inventions, and those are what a payments engineer looks at first (K6). 1C goes before 1D because its format is the one the project calls its source. Whoever ranks recognition above that would swap them, and nothing else in this document would change.

### Question 2. Where does a converter stand?

**2A. Beside the run, between files.** One command writes messages from a run directory. Another writes `ingress.bin` and a manifest from messages. The pipeline does not know the edge exists.

**2B. Inside the run, as a `Source` and a `Sink`.** The pipeline pulls records from a reader of messages.

**2C. Through `nanocrick-ingress`**, with a `mapping.yaml`.

| | 2A, between files | 2B, inside | 2C, the ingress crate |
|---|---|---|---|
| Fits the design | yes: the run stays a function of one hashed file | the message file must be hashed and bound to the run as well | no: it yields one record per source unit, and a request is two legs; no expression computes a slot id; it reads neither XML nor ISO 8583 |
| Kill and resume | the converter is run again from the start | every restart must find its place in a file of variable-length messages | — |
| Engine | as it is | as it is; a sidecar cursor is offered by the `Source` interface | a change to another segment |
| Given up | one more file on disk | simplicity, for a file nobody has asked to skip | — |

**Recommended: 2A**, as module `edge` of package `nc-gym-card`, which `run` never calls. A stream built from messages gets a manifest that names the message file's SHA-256, so its origin is part of its identity. Whether that is a new manifest kind or the existing kind `edited` is for the world leaf.

### Question 3. How does a message find its slot?

An authorization leg names an account slot and an approval slot. A message from outside names neither. It has a card number and identifiers its sender chose. A clearing must find the authorization it belongs to, and a repeated request must land on the slot of the first.

**3A. The card year's own identifiers only.** The writer puts account and request number into the life-cycle identifier in a fixed form. The reader computes both slots from that text and refuses anything else.

**3B. A dictionary at the edge.** The reader gives each account's requests ascending numbers as they appear, and remembers which identifier got which number.

| | 3A, own identifiers | 3B, a dictionary |
|---|---|---|
| Input it can read | what the card year wrote, and edits of it | messages of any origin that name a known account |
| State | none | one entry per request, in the converter's memory |
| Repeats | same text, same slot; the rules already ignore the second | right only if the dictionary judges two messages equal exactly when the sender meant one |
| Under a listener | nothing to recover | a second state that must survive a crash together with the savepoint, or be rebuilt from the log |

3B is where an edge can lose money without any record being wrong: two requests on one slot are one approval. That is a rule of the payment path and would need house rules and an oracle of its own.

**Recommended: 3A first.** 3B comes with foreign input, and only if someone wants to bring some.

### Question 4. What makes agreement evidence?

The engine side is checked by an oracle that shares no code with it. The edge needs the same.

- **Round trip.** Rendering a well-formed stream and reading it back gives the same `ingress.bin`, byte for byte. The rules make every output a function of those bytes, the parameters and the run tag, so the two files need comparing and no second run. The tag, and with it the digest, differs because the manifest does. Alone this check is weak: a writer and a reader that share a mistake agree.
- **An outside reader for ATICA.** Every message validates against the publisher's schema with `xmllint`. The schema stays out of git and its hash goes into the registry. Values are then read from the XML by path and compared with the record as the *oracle's* decoder sees it.
- **An outside codec for ISO 8583.** `moov-io/iso8583` unpacks what the Rust side packed, and the reverse, with its published 1987 table. It judges lengths, bitmap and encoding. It has no opinion on meaning.
- **Absent tools.** Without the schema, `xmllint` or Go, the check is reported as unavailable, never as passing.

**Which library, if any.** A small hand-written codec is recommended for both formats.

| Candidate | Finding |
|---|---|
| `rust_iso20022` 0.1.6 | Has the `cain` types, for more messages and elements than are needed. Good for looking up names; the types do not tell optional from mandatory |
| `iso8583-core` 0.1.0 | Parses the 1987 ASCII form. A first release with little use so far; possible as a second opinion in tests |
| `iso8583-codec-rs` 0.1.0 | **Not to be used.** It bundles field tables named after two networks' own interfaces. They were not opened, and where they come from is not known here. The card year takes nothing that might come from a member-only document |

None of the three was compiled for this document.

## 5. Recommended First Slice

**Slice 1, now: 1B, documents only.** No rules version, no code, no digest changes.

1. The rules leaf gets the table of §3 as a section, with a source and a grade for each row, the three lists that follow the table, and house rules for the life-cycle identifier and for what is filler.
2. The sentence in its §13 that no element path is used gives way to one that says which are used, for naming, and that nothing is claimed about conformance.
3. The registry gains `moov-io/iso8583` at its commit, as a secondary description outside the tiers.
4. Every later area adds its rows when it lands: advices with stand-in, `cain.005` with reversals, `cain.027` with disputes, card number and token with area 9, acquirer and entry mode with area 10.

Before step 1 the schemas of cain.001 to cain.003 and the definition report have to be fetched, by a person with a browser if need be. The generated types state the SHA-256 of the schemas they were made from, so one comparison tells whether the names of §3 hold:

| Schema | SHA-256 stated by `rust_iso20022` 0.1.6 |
|---|---|
| cain.001.001.05 | `a83b71ecb3a9aad7eab934903a82046f2f308e5a73433217c0eca3765a3a2c73` |
| cain.002.001.05 | `30d8626773d100679e80ddc8d6b487bfd47ad929292f571a0bb795da67695f19` |
| cain.003.001.05 | `c5b5b2813a6e64b5f93652d3ddee27af9d6ec195b678eec603cbaf8198f80b9c` |

If they cannot be fetched, slice 1 still lands with the grade "names from a generated copy, not opened".

**Slice 2, as area 11 of the landing order, after the front of the path: 1C with 2A and 3A.** Requests, answers and clearings of a well-formed stream. The card year's own events travel in a side file in stream order. A stream in which the two legs of a request disagree, or one is missing, has no message form and is refused with its position. **Slice 3: 1D**, through the same middle form. The year and the milliseconds that field 7 cannot hold go into a private field, marked as the card year's.

**What is given up**

- Until slice 2 no program reads or writes a published format, and the README has to say so.
- The hostile streams, which carry most of the attack on the rules, cannot pass the edge.
- Nobody can send the card year a message of their own before 3B.
- A payments engineer who judges by a live client is not served.

## 6. The Attack That Lands with Slices 2 and 3

| Edge | Cases |
|---|---|
| Values | amounts 1 and 99,999,999; the first and last millisecond of the range; 29 February; the greatest account, request, merchant and issuer number |
| Messages | cut at every byte; two run together; an element missing, repeated or out of order; a wrong bitmap bit; a length prefix beyond the end; bytes that are not text; nesting without end; an XML entity that expands |
| Meaning | currency other than the dollar; a clearing before its request; the same message twice; two messages with one identifier and different amounts |
| Files | a kill while a file is being written; a message file changed after conversion |

A bad message ends in a rejects file with its position and reason, never in a panic, and never in a record that differs from it silently.

**How it could pass while the edge is wrong**

1. **Writer and reader share a mistake.** With merchant and category exchanged in both, the round trip is perfect. *Prevention:* the values are read by the outside reader and compared with the oracle's decoding. A planted exchange of two fields must be caught.
2. **The message carries the record.** A private field that holds the 128 bytes makes every round trip succeed. *Prevention:* no such field is allowed, and for each mapped field a test changes only that field in the message and expects exactly the matching record field to change.
3. **Validity is taken for meaning.** A schema and a codec accept any well-formed value. *Prevention:* results say "valid against the schema" or "agrees with moov-io/iso8583", never "conformant".

## 7. What Only Julian Can Decide

1. **Is a documented mapping enough for now, with the first converter waiting for card numbers and acquirers?** Recommended: yes. Before that, the fields an engineer looks at first would be invented.
2. **When code comes, which format goes first: ATICA, the published source, or ISO 8583, the one engineers recognise?** Recommended: ATICA, then ISO 8583 through the same middle form.
3. **Is a live listener part of the showpiece?** It would end the rule that a run is a function of one finished file, at least in a mode of its own. Recommended: no, unless the live demonstration is itself the goal; then it deserves its own decision document.
4. **May an open-source project stand in the source registry as the description of ISO 8583?** Recommended: yes, as a secondary description outside the tiers, with its commit.
5. **Will you fetch the three schemas and the ATICA definition report by hand if scripts stay refused?** Recommended: yes, since every ATICA name here rests on a generated copy until then.
