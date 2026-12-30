# Rules version 10, how a card was presented: for the inspector

Branch `cc/fop-text`, base `cc/v6-text` at `11759274`, head `8834ce61`, not pushed. Worktree `/home/julian/Projects/nanocrick-fop-text`. Documents and Python only: `docs/intent/gym/card-year/` and `gym/card-year/third-model/front-of-path/`, with two lines of `third-model/stand-in/standin_docs.py`. Source: `origin/claude/sk-front-of-path` at `463002be`, a decision draft; no rules text existed.

Read in this order: `rules/front-of-path-design.md`, `rules/front-of-path-examples.md` (F01 to F05, F11, F13, F17 to F19, F21, F23, F27, F30), `rules/front-of-path-specs.md`, `decisions/front-of-path.md`; then engine §11, world §15, proof §17.

**Where my reading of the sources differs from the rulings page:** nowhere in substance. One point goes further: rule 2.2.2 makes the network check a chip's cryptogram while it stands in, so the ruled refusal under stand-in has a published counterpart. Which answer follows from a wrong cryptogram is not in the manual, so code 8 and its place are house rules.

**Merge first, inspect the merge again.** `cc/v6-text` has two commits above my base (tip `792f11d5`). See "Meeting the neighbours".

## What was run

Python 3, in the worktree, no lock, 30 December. All results are of the committed files unless a row says otherwise.

| Command (in `gym/card-year/third-model/front-of-path/`) | Result |
|---|---|
| `front_check.py hash` | 7 vectors of RFC 4231, 300 messages, 2,000 records: 0 differences between `hashlib` and the hand-written hash; 2 blocks for a value, 4 with the key |
| `front_check.py examples` | both models equal the hand-worked values on 31 of 31 examples, 906 values each |
| `front_check.py raised` | 363 numbers and words of the results changed and 203 rows deleted, one at a time: 0 not noticed |
| `front_check.py misreadings 200` | all 57 misreadings shown by a stream **and** by an example, on 200 streams each (run in four parts). The rarest shows on 4 streams. 41 pass every invariant that reads one table alone; the five that also pass those with the ingress at hand are named below |
| `front_check.py compare 250 N`, N = 0, 250, 500, 750 | 1,000 streams, 253,570 records, 30,172 barriers, a restart at every barrier in both models: 0 differences, 0 violations. Refused in time 2,422 (1,226 would have been approved), late 3,844 (950). 950 streams give the same at 6 and 10, and at 5 and 10, as the text says, which is every stream of version 10 |
| `front_check.py planted` | 11 images: 9 give only the invariant wanted, 2 rightly nothing |
| `front_check.py write 40`, `vectors` | 60 values and 40 vectors with 2,903 records, 0 differences |
| `front_world.py` | `presented`: 4,229 records, 1,497 requests, 225 forged, 57 of these only claim, 168 refused, 33 failed authentications counted. Every line of the floor is met. With nothing forged and nothing failed the stream is that of version 6 but for the presentations. `limits` at version 5 is unchanged. Kinds 65 to 75 act as world §15.6 says |
| `front_docs.py lines` | 2,981 lines, 209 new: ids unique, every cited id exists, every new id cited by a design document, one "shall" each, all `[ ]`, no network named in a specs file; the 22 lines that end at version 9 say so and have a counterpart |
| `front_docs.py facts` | 254 numbers and names at 148 places, worked out from code and runs, agree; each of the 57 mutant rows of proof §17.7 names an example that breaks and marks rightly what the invariants miss |
| `front_docs.py planted` | the 254 changed one at a time: 0 not noticed |
| `standin_docs.py lines`, `facts`, `planted`; `standin_check.py examples` | ok; 66 of 66 |

**Rust: not run**, as the brief says. No `.rs`, `.toml`, `README.md`, `RESULTS.md` or `BREAKS.md` differs from the base. Two tests read a document I changed (found by search): `tests/proof-errors.rs:164` reads the table of proof §6.6, and `tests/proof-core/versions.rs:606` reads the ids of world lines that name the scale `release`. Neither text is in the diff.

## The conditions of the ruling

| Condition | Where |
|---|---|
| The refusal under stand-in is in the first slice | design §5.1; `FRONT-027`, `-030`; F02, F03, F04, F21; proof §17.2 fails a suite that refused nothing late |
| `secondary_value` in the message now | design §4; F30 |
| The key is a named constant | design §4, HR-F4; `FRONT-002`, `-014` |
| Both documents say that acquirers are split off | design §11; `card-year-design.md` §5, §6, §10; world §10 |
| The cost is measured | not measured yet. Proof §17.6 says what (P7) and that it goes into `RESULTS.md`; `PROOF-1423` to `-1427` |
| `OPS-003` changes | ends at version 9; `OPS-100` from 10 on |
| A failed authentication sends no request and is counted | world §15.3, §15.4; `WORLD-548`, `-549` |

## Claims to check

1. **Order of the tests** (design §5.1). Late: route 4, presentation 8, overtaken 7, limits 7. In time: route 4, open 3, presentation 8, request limit 5, funds 2.
2. **A refused late request leaves the network's sum and number alone** and raises `network_next` (F02, F04, F23).
3. **It counts toward the request limit** (F19), as every accepted `AUTH_DECIDE` does.
4. **Versions 6 and 10** differ in `presentation` alone, on streams that differ in the twelve presentation bytes, when nothing is refused; version 5 too, but for `network_next`, when nothing is late (`FRONT-003`, `-004`). The same stream cannot run at both: each version dead-letters the other's authorization legs (F28, F29).
5. **A run cannot change into or out of version 10** (design §10; `RUN-238`, `-239`).
6. **The message bytes** (design §4) against F30. A mistake shared by all documents would show only there.
7. **`card.edge` declares its scratch byte from version 10 on only**, so no chain of a lower version changes.
8. **The world convention**: "where the rules version is 6" holds at 10 except for the six lines in the table before `WORLD-536`.

## What no check sees

Stated in design §8 and proof §17.5: a forged request that only claims; a program that never compares, on a stream with nothing forged; one layout misread by everybody; whether the settings are plausible.

These planted misreadings pass every invariant over the example that names them, with its ingress at hand, and are found by the comparison alone: version 6 reads the presentation; the presentation comes before the open account; only a refused request in time is counted by the request limit; a refused request is held in the window; beyond the log a refused late request counts for the network.

## Changed against the source, and why

- **The network refuses** what `card.edge` refused. The draft left this to a later version; ruling 4.1 asks for it.
- **The key is a constant**, not a run parameter (ruling).
- **`secondary_value`, the evidence byte and the two kept bytes are in the message.** The draft had label, mode, account, approval, amount and merchant. The evidence byte is there so that a checkout "without a result" cannot become a confirmed one.
- **Bit 7 of `presentation` stays free**, for tokens.
- Limits by entry mode, which the draft expected with stand-in, belong to a later area.
- The decision page is a decision, without the questions to Julian and without "status: draft".

### What reading outside sources changed

Read as text: RFC 2104 §2 and §5, RFC 4231 §4, RFC 6234 for SHA-256 (FIPS 180-4 itself not opened), Secure Payment Confirmation (W3C Candidate Recommendation Draft, 30 November 2026) §9.1, and rules 2.2, 2.2.2, 2.21, 5.1.2, 5.3 and Appendix C of the Transaction Processing Rules of 9 June 2026.

| Statement | Result |
|---|---|
| A network checks evidence while it stands in | **in the text** (2.2.2): chip cryptogram, card code of the stripe, authentication value |
| A swiped chip card may be approved | **in the text** for the United States (2.2): the regions whose issuers must decline are named, and it is not one |
| Entry mode ("DE 22") | single values where a rule needs one; **no list**. The six modes and their numbers are house values |
| Layout or algorithm of a cryptogram | **not in the text** |
| The answer to a wrong cryptogram | **not in the text** |
| A failed online authentication ends the checkout | **not in the text**; ruled |
| Eight bytes are enough | RFC 2104 recommends ten or more; the design says that it falls short |

## Numbers taken

`RULES-FRONT` 001 to 055; `ENGINE-OPS` 100 to 122; `ENGINE-TICK` 046; `ENGINE-SETTLE` 093; `ENGINE-RUN` 235 to 239; `WORLD` 536 to 601; `PROOF` 1376 to 1433. World property W22, draw concerns 17 to 19, mutation kinds 65 to 75. Defective subject D38, measurement P7, claim F1. House rules HR-F1 to HR-F13. Response code 8, payload `20..32`, APPROVAL byte `1`, `op_scratch[0]`. No record kind, slot kind or AUTH byte. APPROVAL `32..36` and `51` are untouched. No number in `BREAKS.md`: no break was found.

## Meeting the neighbours

`git merge-tree` of my head with each branch as it stood:

| Branch | Conflicts | What to settle |
|---|---|---|
| `cc/v6-text` `792f11d5` | `card-year-design.md`, engine and proof designs, `world-specs.md` | It takes **WORLD-536 to -538 and PROOF-1376, -1377**, which are my first numbers in both leaves. The WORLD lines are about the clearing of version 6. Those lines then hold at 10 as well, so `WORLD-554` keeps only its clause on advices and `WORLD-577` and three rows of my table of exceptions (`-059`, `-127`, `-171`) can go |
| `cc/v7-text`, `cc/v8-text` | every shared document | Both stand on `c73a4fde`, not on version 6. They use WORLD to 603, PROOF to 1426, OPS to 096, RUN to 239 and the sections world §15, §16, engine §11, §12 and proof §17, §18, which overlap with version 6 and with me. A renumbering is needed whatever the order |
| `cc/sk-refunds` | not looked at in detail | — |

Pairs to write when they meet: a reversal and a part of a clearing carry no presentation, like a clearing (7); interest reads none (8); a refund names no request and carries none (9). Version 7 lists APPROVAL byte `1` as free; it is taken here. Every "10 or higher" and "6 to 9" stays true.

## Shared-file changes to revisit

Everything of this version stands in files of its own or in the sections engine §11, world §15 and proof §17. The other changes, all made by `shared_edits.py` in this folder:

- **Lists of versions** that end with 6 now end with 10, in the four leaves and the parent.
- `rules-design.md`: header, version table, §1, `R`, payload row 16, check 10, APPROVAL byte 1, §5.3, §6, the pointers to VF1 to VF4 and to the examples, §9, HR-18, HR-24, §12 (byte `1` leaves the row of the reversal; tokens get bit 7), the map and the references.
- `engine-design.md`: a paragraph after §2's table, the scratch column of `card.edge`, §3.1, the kinds of a version, two sentences on fields.
- `world-design.md`: §1, the term table, §6.1, W22, the draw concerns, the kinds, §10, §11.
- `world-specs.md`, header: "a line that names no rules version holds for" now lists 6 and 10 too; it stopped at 5.
- `proof-design.md`: the flag, the manifest reader, the row P7.
- `card-year-design.md`: two hops from absent to simplified, area 10 without acquirers, the paragraph on it, four sources, one decision row.
- `standin_docs.py`: no longer takes ids above version 6's range for errors; reads the count of kinds at another place.

## Forks taken, for Julian

Each has a small case, worked by hand from the rules. All values are the card year's own.

1. **Who refuses a forged request when the issuer is silent: the network, before its limits.** The day's stand-in is 50,000 cents. A forger sends 20,000, 20,000 and 10,000 with wrong values; then the cardholder buys for 5,000. As written the forger gets 8 three times and the cardholder is approved. If the issuer's part corrected the network afterwards, the day would be used up and the cardholder declined. *Rests on* the ruling and rule 2.2.2. *To reverse:* `card.network` and `card.issuer` in the engine, and the lines `FRONT-027` to `-030`.
2. **A forged request counts toward the cardholder's request limit.** Limit 2 in a cycle, two forged requests, then a genuine one for 100: declined with 5 (F19). Not counting them would approve it, but a forger who says "typed" and asks for 100,001 against a credit of 100,000 locks the account in the same way (F20). *Rests on* the limit counting requests, not successes. *To reverse:* `card.limit` reads one scratch byte more, and `FRONT-031`, `-032` and F19 change. **The one I would ask a specialist about first.**
3. **A swipe or a typed number is believed.** A forger tries a chip for 5,000 and is refused, swipes for 5,000 and is approved (F11). *Rests on* ruling F3; the United States rules allow an issuer to approve it. The alternative, declining every swipe, is what the manual orders for some other regions. *To reverse:* one row of the table in design §3.
4. **A request that says nothing about its presentation is malformed.** So a stream of version 6 cannot run at 10, and no running year can change into 10. Reading it as "claimed" would allow the change and would let a program forget the field unnoticed. *To reverse:* costly once streams exist; it changes `FRONT-006`, VF1 and the generator.
5. **Late, not open and forged: 8. In time, not open and forged: 3** (F17). The network cannot see whether an account is open. Money is the same.
6. **One code, 8, for both parties and for every reason.** `answer_ms` tells who answered. A second code would cost one of the six numbers left.
7. **A contradiction (a swipe with a value) is answered with 8 and not dead-lettered.** The shop waits for an answer.
8. **The value covers the request number, which a card would not know.** The outcome is right, the reason is not a card's; design §4 says so. The counter of a real card is a later version, for which two bytes are kept.
9. **Five requests in a thousand are forged in the default settings**, so that no stream of version 10 is made without one by oversight. In the set `presented` it is one in seven.
10. **`presented` runs 25 more cells of `matrix` in the merge gate.** If the gate is too slow, this moves to `release` first.

11. **The value has eight bytes.** Forging it blind succeeds once in 2^64 tries. RFC 2104 recommends ten bytes or more. Payload `20..32` has twelve, of which mode and evidence take two and two are kept. *To reverse:* a longer value needs payload bytes from `32..64`, which are kept for tokens.

## For the builders

- `src/wire/consts.rs:6`: `RULES_VERSIONS` is a range; versions 7 to 9 are missing until they land, so it becomes a list. `src/run/inputs.rs:55` prints it as a range.
- `tests/ops/declarations.rs:35` holds `card.edge` to no scratch byte; true to version 9 only.
- `src/world/request.rs:9` and `:62` to `:64`: the array of kinds and the match by version.
- `tests/run-start.rs:1513` uses 9 as an unknown version. It stays right here and breaks when version 9 lands.
- The oracle needs a SHA-256 of its own; `evidence_b.py` is a pattern.

## Two faults of the checking programs, found and mended

The rules and both models were right each time.

- One misreading ("beyond the log a refused late request counts for the network") showed on none of 300 streams. I added streams with more requests in a window than the log has entries. They then gave 10 violations in 250 streams, all in `misrouted`, the check that replays a refused request as one without a route: it left out late requests beyond the log. It is mended.
- The stream generator overflowed on one seed of 1,000 (649), where it raised the largest amount by one. The other 999 streams are the same bytes as before.

The misreadings ran before these two repairs. They use neither the mended check nor seed 649.

## Not verified

- No Rust was written and no line of version 10 was tested against a program. The cost of the two hashes is unknown.
- The digest of `presented` (`6156a6cd…7d5a`) comes from the Python generator alone, and changes if the numbers of the draw concerns do.
- `PROOF-1387` (the floor of `hostile-presented`) was not computed; it needs the Rust draw of targets.
- `PROOF-1395` was shown on the random streams and, by the floor, on `presented`; not over the other streams of the suites.
- Both models, the examples and the checks come from one author. The hash is the exception: RFC 4231 is a stranger's.
- Prose that `front_docs.py` does not read was checked by reading only.
- I read the lines of versions 1 to 6 for contradictions at 10 mainly where they name a version, a payload byte, APPROVAL byte 1, a response code, a scratch byte or an invariant. The line `PROOF-186` ("an approval has a flag set") was untrue at version 6 already; it is not mine and I left it. The tip of version 6 has mended it.

## The changed lines, before and after

111 lines, no marker changed, none lost. "..." separates the places of one line; a word of context is given on each side.

### rules/rules-specs.md

| Line | Marker | Before | After |
|---|---|---|---|
| RULES-WIRE-124 | [x] | 4, 5 and ... and 6, then | 4, 5, 6 and ... and 10, then |
| RULES-WIRE-013 | [ ] | 4, 5 or ... or 6), in | 4, 5, 6 or ... or 10), in |
| RULES-WIRE-083 | [x] | 4), and zero ... be zero, the | 4), zero ... be zero and, where the run parameter `R` is 10 or higher, for codes 2 and 3 a presentation that none of `FRONT-006` to `FRONT-010` rejects, the |
| RULES-WIRE-106 | [x] | The card | Where the run parameter `R` is 9 or lower, the card |
| RULES-INV-013 | [ ] | APPROVAL slot; where | APPROVAL slot, its byte 1 excepted where `R` is 10 or higher; where |

### rules/stand-in-specs.md

| Line | Marker | Before | After |
|---|---|---|---|
| RULES-STANDIN-011 | [ ] | 6 or higher, the | 6 to 9, the |
| RULES-STANDIN-012 | [ ] | 6 or higher, if | 6 to 9, if |
| RULES-STANDIN-028 | [ ] | 6 or higher, the | 6 to 9, the |
| RULES-STANDIN-031 | [ ] | 6 or higher, when | 6 to 9, when |
| RULES-STANDIN-033 | [ ] | 6 or higher, when | 6 to 9, when |
| RULES-STANDIN-039 | [ ] | 6 or higher, when | 6 to 9, when |
| RULES-STANDIN-044 | [ ] | 6 or higher, when | 6 to 9, when |
| RULES-STANDIN-046 | [ ] | 6 or higher, when | 6 to 9, when |
| RULES-STANDIN-057 | [ ] | 6 or higher, when | 6 to 9, when |
| RULES-STANDIN-063 | [ ] | 6 or higher, when | 6 to 9, when |
| RULES-STANDIN-077 | [ ] | 6 or higher and | 6 to 9 and |
| RULES-STANDIN-086 | [ ] | 6 or higher, when | 6 to 9, when |

### engine/engine-specs.md

| Line | Marker | Before | After |
|---|---|---|---|
| ENGINE-OPS-003 | [x] | `card.edge` | Where `R` is 9 or lower, `card.edge` |
| ENGINE-OPS-008 | [x] | `card.edge` | Where `R` is 9 or lower, `card.edge` |
| ENGINE-OPS-028 | [x] | `card.edge`, | Where `R` is 9 or lower, `card.edge`, |
| ENGINE-OPS-079 | [ ] | 6 or higher, the | 6 to 9, the |
| ENGINE-OPS-081 | [ ] | 6 or higher, when | 6 to 9, when |
| ENGINE-OPS-082 | [ ] | 6 or higher, when | 6 to 9, when |
| ENGINE-OPS-089 | [ ] | 6 or higher, when | 6 to 9, when |
| ENGINE-OPS-090 | [ ] | 6 or higher, when | 6 to 9, when |
| ENGINE-OPS-096 | [ ] | 6 or higher, `card.edge` | 6 to 9, `card.edge` |
| ENGINE-RUN-144 | [x] | 4, 5 or ... or 6, `Options::apply_version` | 4, 5, 6 or ... or 10, `Options::apply_version` |
| ENGINE-RUN-145 | [x] | 4, 5 and ... and 6, then | 4, 5, 6 and ... and 10, then |
| ENGINE-RUN-146 | [x] | 4, 5 and ... and 6, then | 4, 5, 6 and ... and 10, then |
| ENGINE-RUN-148 | [x] | 4, 5 and ... and 6, then | 4, 5, 6 and ... and 10, then |
| ENGINE-RUN-036 | [x] | 4, 5 and ... and 6, then | 4, 5, 6 and ... and 10, then |

### world/world-specs.md

| Line | Marker | Before | After |
|---|---|---|---|
| WORLD-005 | [x] | §2.6, §2.7 or ... or §2.8 the | §2.6, §2.7, §2.8 or ... or §15.1 the |
| WORLD-243 | [x] | 4, 5 and ... and 6, then | 4, 5, 6 and ... and 10, then |
| WORLD-244 | [x] | 4, 5 and ... and 6, an | 4, 5, 6 and ... and 10, an |
| WORLD-303 | [x] | 4, 5 or ... or 6, and ... 4, 5 or ... or 6, and ... 4, 5 or ... or 6, and | 4, 5, 6 or ... or 10, and ... 4, 5, 6 or ... or 10, and ... 4, 5, 6 or ... or 10, and |
| WORLD-304 | [x] | number above 6 ... and for 0 an | number that is none of 1 to 6 ... and 10 an |
| WORLD-305 | [x] | 4, 5 and ... and 6, then | 4, 5, 6 and ... and 10, then |
| WORLD-344 | [x] | 4, 5 and ... and 6, an | 4, 5, 6 and ... and 10, an |
| WORLD-345 | [x] | 4, 5 or ... or 6 parameters | 4, 5, 6 or ... or 10 parameters |
| WORLD-346 | [x] | 4, 5 or ... or 6 parameters | 4, 5, 6 or ... or 10 parameters |
| WORLD-374 | [x] | 4, 5 and ... and 6, an | 4, 5, 6 and ... and 10, an |
| WORLD-375 | [x] | 4, 5 or ... or 6 parameters | 4, 5, 6 or ... or 10 parameters |
| WORLD-376 | [x] | 4, 5 or ... or 6 parameters | 4, 5, 6 or ... or 10 parameters |
| WORLD-377 | [x] | 4, 5 or ... or 6 parameters | 4, 5, 6 or ... or 10 parameters |
| WORLD-409 | [ ] | than 5 and ... and 6, an | than 5, 6 and ... and 10, an |
| WORLD-410 | [ ] | version 5 or ... or 6 have | version 5, 6 or ... or 10 have |
| WORLD-411 | [ ] | version 5 or ... or 6 have | version 5, 6 or ... or 10 have |
| WORLD-412 | [ ] | version 5 or ... or 6 whose | version 5, 6 or ... or 10 whose |
| WORLD-469 | [ ] | than 6, an | than 6 and 10, an |
| WORLD-085 | [x] | 4, 5 or ... or 6), or | 4, 5, 6 or ... or 10), or |
| WORLD-088 | [x] | 4, 5 or ... or 6, and | 4, 5, 6 or ... or 10, and |
| WORLD-273 | [x] | 4, 5 or ... or 6, the | 4, 5, 6 or ... or 10, the |
| WORLD-276 | [x] | 4, 5 or ... or 6, the | 4, 5, 6 or ... or 10, the |
| WORLD-278 | [x] | 4, 5 and ... and 6 has | 4, 5, 6 and ... and 10 has |
| WORLD-279 | [x] | 4, 5 or ... or 6 lacks | 4, 5, 6 or ... or 10 lacks |
| WORLD-358 | [x] | 4, 5 or ... or 6, the | 4, 5, 6 or ... or 10, the |
| WORLD-359 | [x] | 4, 5 and ... and 6 has | 4, 5, 6 and ... and 10 has |
| WORLD-360 | [x] | 4, 5 or ... or 6 lacks | 4, 5, 6 or ... or 10 lacks |
| WORLD-361 | [x] | 4, 5 or ... or 6 manifest | 4, 5, 6 or ... or 10 manifest |
| WORLD-381 | [x] | 4, 5 or ... or 6, the | 4, 5, 6 or ... or 10, the |
| WORLD-382 | [x] | 4, 5 or ... or 6, the | 4, 5, 6 or ... or 10, the |
| WORLD-383 | [x] | 4, 5 and ... and 6 has | 4, 5, 6 and ... and 10 has |
| WORLD-384 | [x] | 4, 5 or ... or 6 lacks | 4, 5, 6 or ... or 10 lacks |
| WORLD-385 | [x] | 4, 5 or ... or 6 manifest | 4, 5, 6 or ... or 10 manifest |
| WORLD-423 | [ ] | is 5 or ... or 6, the | is 5, 6 or ... or 10, the |
| WORLD-424 | [ ] | is 5 or ... or 6, the | is 5, 6 or ... or 10, the |
| WORLD-425 | [ ] | neither 5 nor ... nor 6 has | neither 5, 6 nor ... nor 10 has |
| WORLD-426 | [ ] | is 5 or ... or 6 lacks | is 5, 6 or ... or 10 lacks |
| WORLD-427 | [ ] | version 5 or ... or 6 has | version 5, 6 or ... or 10 has |
| WORLD-429 | [ ] | is 5 or ... or 6, and | is 5, 6 or ... or 10, and |
| WORLD-499 | [ ] | is not 6 ... 6 has | is neither 6 ... 6 nor 10 has |
| WORLD-500 | [ ] | 6 lacks | 6 or 10 lacks |
| WORLD-503 | [ ] | is 6, and | is 6 or 10, and |
| WORLD-280 | [x] | 4, 5 and ... and 6 and | 4, 5, 6 and ... and 10 and |
| WORLD-313 | [x] | 4, 5 and ... and 6. | 4, 5, 6 and ... and 10. |
| WORLD-325 | [x] | 4, 5 or ... or 6, then | 4, 5, 6 or ... or 10, then |
| WORLD-109 | [x] | is 5 or ... or 6 and W21 ... is 6, that | is 5, 6 or ... or 10 W21 ... is 6 or 10 and W22 where it is 10, that |
| WORLD-113 | [x] | neither 5 nor ... nor 6, if | neither 5, 6 nor ... nor 10, if |
| WORLD-121 | [x] | neither 5 nor ... nor 6, if | neither 5, 6 nor ... nor 10, if |
| WORLD-128 | [x] | neither 5 nor ... nor 6, if, | neither 5, 6 nor ... nor 10, if, |
| WORLD-223 | [x] | neither 5 nor ... nor 6, `world::check` | neither 5, 6 nor ... nor 10, `world::check` |
| WORLD-225 | [x] | neither 5 nor ... nor 6, when | neither 5, 6 nor ... nor 10, when |
| WORLD-281 | [x] | 4, 5 or ... or 6 is | 4, 5, 6 or ... or 10 is |
| WORLD-282 | [x] | 4, 5 or ... or 6, the | 4, 5, 6 or ... or 10, the |
| WORLD-283 | [x] | 4, 5 or ... or 6, the | 4, 5, 6 or ... or 10, the |
| WORLD-284 | [x] | 4, 5 or ... or 6, a | 4, 5, 6 or ... or 10, a |
| WORLD-285 | [x] | 4, 5 or ... or 6, a | 4, 5, 6 or ... or 10, a |
| WORLD-286 | [x] | 4, 5 and ... and 6, `world::check` | 4, 5, 6 and ... and 10, `world::check` |
| WORLD-388 | [x] | 4, 5 or ... or 6, a | 4, 5, 6 or ... or 10, a |
| WORLD-389 | [x] | 4, 5 and ... and 6, where | 4, 5, 6 and ... and 10, where |
| WORLD-437 | [ ] | is 5 or ... or 6, if | is 5, 6 or ... or 10, if |
| WORLD-438 | [ ] | is 5 or ... or 6, if | is 5, 6 or ... or 10, if |
| WORLD-439 | [ ] | neither 5 nor ... nor 6, `world::check` | neither 5, 6 nor ... nor 10, `world::check` |
| WORLD-515 | [ ] | is not 6, `world::check` | is neither 6 nor 10, `world::check` |
| WORLD-312 | [x] | 4, 5 and ... and 6, `world::check` | 4, 5, 6 and ... and 10, `world::check` |
| WORLD-132 | [x] | 4, 5 and ... and 6, or | 4, 5, 6 and ... and 10, or |
| WORLD-150 | [x] | 4, 5 or ... or 6, `payments` | 4, 5, 6 or ... or 10, `payments` |
| WORLD-287 | [x] | but 5 and ... and 6, in | but 5, 6 and ... and 10, in |
| WORLD-289 | [x] | 4, 5 or ... or 6, `world::mutate` | 4, 5, 6 or ... or 10, `world::mutate` |
| WORLD-445 | [ ] | version 5 or ... or 6, `world::mutate` | version 5, 6 or ... or 10, `world::mutate` |
| WORLD-364 | [x] | 4, 5 or ... or 6 base | 4, 5, 6 or ... or 10 base |
| WORLD-394 | [x] | 4, 5 or ... or 6 base | 4, 5, 6 or ... or 10 base |
| WORLD-447 | [ ] | version 5 or ... or 6 base | version 5, 6 or ... or 10 base |
| WORLD-164 | [x] | at version 6) and | at versions 6 and 10) and |
| WORLD-191 | [x] | neither 5 nor ... nor 6 and | neither 5, 6 nor ... nor 10 and |
| WORLD-194 | [x] | 4, 5 or ... or 6, `payments` | 4, 5, 6 or ... or 10, `payments` |

### proof/proof-specs.md

| Line | Marker | Before | After |
|---|---|---|---|
| PROOF-575 | [ ] | 4, 5 or ... or 6. | 4, 5, 6 or ... or 10. |
| PROOF-577 | [ ] | 4, 5 and ... and 6, then | 4, 5, 6 and ... and 10, then |
| PROOF-646 | [ ] | 4, 5 or ... or 6 and | 4, 5, 6 or ... or 10 and |
| PROOF-666 | [ ] | 4, 5 and ... and 6, also | 4, 5, 6 and ... and 10, also |
| PROOF-597 | [ ] | 4, 5 and ... and 6, then | 4, 5, 6 and ... and 10, then |
