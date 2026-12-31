# Rules version 10, how a card was presented: for the inspector

Branch `cc/fop-text`, base `cc/v6-text` at `11759274`, head `7d730d73`, not pushed by me (`8834ce61` was the head of the first round; three texts stand on it). Worktree `/home/julian/Projects/nanocrick-fop-text`. Documents and Python only: `docs/intent/gym/card-year/` and `gym/card-year/third-model/front-of-path/`, with two lines of `third-model/stand-in/standin_docs.py`. Source: `origin/claude/sk-front-of-path` at `463002be`, a decision draft; no rules text existed.

Read in this order: `rules/front-of-path-design.md`, `rules/front-of-path-examples.md` (F01 to F05, F11, F13, F15, F17 to F19, F22, F23, F27, F30, F32 to F35), `rules/front-of-path-specs.md`, `decisions/front-of-path.md`; then engine §11, world §15, proof §17.

**The rule changed in the fix round.** A leg that ought to prove itself and does not is a dead letter at `card.edge`, before anybody reads the account. In the first round it was answered with code 8 and counted. "Fix round", below, says why and what follows for the texts that stand on this one.

**Merge first, inspect the merge again.** `cc/v6-text` has two commits above my base (tip `792f11d5`). See "Meeting the neighbours".

## What was run

Python 3, in the worktree, `nice -n 15`, at most three processes, 30 December. All results are of the committed files.

| Command (in `gym/card-year/third-model/front-of-path/`) | Result |
|---|---|
| `front_check.py hash` | 7 vectors of RFC 4231, 300 messages, 2,000 records: 0 differences between `hashlib` and the hand-written hash; 2 blocks for a value, 4 with the key |
| `front_check.py examples` | both models equal the hand-worked values on 35 of 35 examples, 1,105 values each |
| `front_check.py raised` | 393 numbers and words of the results changed and 234 rows deleted, one at a time: 0 not noticed |
| `front_check.py misreadings 100`, in two halves | all 52 misreadings shown by a stream **and** by an example, on 100 streams each (the first round had 200; the machine was full). The rarest shows on 3 streams. 23 pass every invariant that reads one table alone; the three that also pass those with the ingress at hand are named below |
| `front_check.py compare 250 N`, N = 0, 250, 500, 750 | 1,000 streams, 271,363 records, 30,184 barriers, a restart at every barrier in both models: 0 differences, 0 violations. Refused in time 8,606 (1,335 would have been approved), late 11,581 (773). Requests approved that the first round's rule would have declined or ignored: 841 in time, 579 late. All 950 streams of version 10 give the same at 6 and 10, and at 5 and 10, as the text says |
| `front_check.py planted` | 11 images: 9 give exactly the invariants wanted, 2 rightly nothing |
| `front_check.py write 40`, `vectors` | 60 values and 40 vectors with 2,676 records, 0 differences; 28 vectors have a refused leg |
| `front_world.py` | `presented`: 4,236 records, 1,497 requests, 225 forged, 57 of these only claim, 168 refused with 336 dead letters, 33 failed authentications counted. Every line of the floor is met: refused with credit there 94 in time and 23 late, refused above a limit of the network 6, refused at a used-up request limit 4, approved only because refusals are not counted 12. With nothing forged and nothing failed the stream is that of version 6 but for the presentations. `limits` at version 5 is unchanged. Kinds 65 to 75 act as world §15.6 says |
| `front_docs.py lines` | 2,957 lines, 185 new: ids unique, every cited id exists, every new id cited by a design document, one "shall" each, all `[ ]`, no network named in a specs file, the 24 numbers not in use are absent; the 10 lines that end at version 9 say so and have a counterpart |
| `front_docs.py facts` | 1,117 numbers and names at 508 places, worked out from code and runs, agree; each of the 52 mutant rows of proof §17.7 names an example that breaks and marks rightly what the invariants miss |
| `front_docs.py planted` | the 1,117 changed one at a time: 0 not noticed |
| `front_docs.py false` | 737 false sentences made by rule out of the 185 new requirement lines, 519 noticed (point 4 of the fix round) |
| `standin_docs.py lines`, `facts`, `planted`; `standin_check.py examples` | ok, 142 of 142 changes noticed; 66 of 66, 1,792 values, both models |

**Rust: not run**, as the brief says. No `.rs`, `.toml`, `README.md`, `RESULTS.md` or `BREAKS.md` differs from the base. Two tests read a document I changed: `tests/proof-errors.rs:164` reads the table of proof §6.6, and `tests/proof-core/versions.rs:606` reads the ids of world lines that name the scale `release`. **Neither passage is in the diff, in either round.**

## The conditions of the ruling

| Condition | Where |
|---|---|
| The refusal under stand-in is in the first slice | design §5.1; `FRONT-025`, `-030`; F02, F03, F04, F21; proof §17.2 fails a suite that refused nothing late. The refusal comes before the network, not from it |
| `secondary_value` in the message now | design §4; F30 |
| The key is a named constant | design §4, HR-F4; `FRONT-002`, `-014` |
| Both documents say that acquirers are split off | design §11; `card-year-design.md` §5, §6, §10; world §10 |
| The cost is measured | not measured yet. Proof §17.6 says what (P7) and that it goes into `RESULTS.md`; `PROOF-1423` to `-1427` |
| `OPS-003` changes | ends at version 9; `OPS-100` from 10 on |
| A failed authentication sends no request and is counted | world §15.3, §15.4; `WORLD-548`, `-549` |

## Claims to check

1. **A refused leg leaves nothing but a dead letter** (design §5.1, §5.2; `FRONT-025`, `-030`), in time and late, routed or not, open or not. Said as one property (`FRONT-038`): take the refused legs out of a stream, and every slot at every barrier, the egress and all other dead letters are the same.
2. **The engine allows it as it is.** `REJECT` is valid at operator index 0, before any write to slot or scratch (`NC-CORE-ABI-053`). The host writes the dead letter with reason 11 and operator index 0, and the later operators skip the record (`NC-CORE-RT-014`). Nothing under `crates/**` or `conformance/**` changes.
3. **The genuine message with the same number is answered** (F22), also after the forged one in the same window.
4. **A record leg that is refused is as if it had not come**, before the settlement step and after it (F15).
5. **Versions 6 and 10** differ in `presentation` alone, on streams that differ in the twelve presentation bytes, when nothing is refused; version 5 too, but for `network_next`, when nothing is late (`FRONT-003`, `-004`). The same stream cannot run at both.
6. **A run cannot change into or out of version 10** (design §10; `RUN-238`, `-239`).
7. **The message bytes** (design §4) against F30. A mistake shared by all documents would show only there.
8. **`card.edge` declares its scratch byte from version 10 on only**, so no chain of a lower version changes.
9. **The world convention**: "where the rules version is 6" holds at 10 except for the lines in the table before `WORLD-536`.

## What no check sees

Stated in design §8 and proof §17.5: a forged request that only claims; a program that never compares, on a stream with nothing forged; one layout misread by everybody; how often somebody guesses; whether the settings are plausible.

Of the planted misreadings, three pass every invariant over the example that names them, with its ingress at hand and the CHECKPOINTs of `PROOF-1398`, and are found by the comparison alone: version 6 reads the presentation; a refused leg is dropped without a trace; a refused request is held in the window. Proof §17.7 marks them.

## Changed against the source, and why

- **A refused request is refused for the network too.** The draft left this to a later version; ruling 4.1 asks for it. Since the check stands before both, neither has a rule of its own for it.
- **The key is a constant**, not a run parameter (ruling).
- **`secondary_value`, the evidence byte and the two kept bytes are in the message.** The draft had label, mode, account, approval, amount and merchant. The evidence byte is there so that a checkout "without a result" cannot become a confirmed one.
- **Bit 7 of `presentation` stays free**, for tokens.
- **The two kept bytes** (record bytes 86, 87) are free. No counter is promised.
- Limits by entry mode, which the draft expected with stand-in, belong to a later area.
- The decision page is a decision, without the questions to Julian and without "status: draft".

### What reading outside sources changed

Read as text: RFC 2104 §2 and §5, RFC 4231 §4, RFC 6234 for SHA-256 (FIPS 180-4 itself not opened), Secure Payment Confirmation (W3C Candidate Recommendation Draft, 30 November 2026) §9.1, and rules 2.2, 2.2.2, 2.21, 5.1.2, 5.3 and Appendix C of the Transaction Processing Rules of 9 June 2026.

| Statement | Result |
|---|---|
| A network checks evidence while it stands in | **in the text** (2.2.2), as a duty of the issuer: it must use the network's services for the stripe's code, the contactless code, the authentication value and the chip cryptogram in stand-in |
| A swiped chip card may be approved | **in the text** for the United States (2.2): Canada, Europe, Latin America and the Caribbean, and Middle East/Africa must decline; an issuer of Asia/Pacific must decline unless the merchant is in the United States Region; the others may decline |
| Entry mode ("DE 22") | single values where a rule needs one; **no list**. The six modes and their numbers are house values |
| Layout or algorithm of a cryptogram | **not in the text** |
| The answer to a wrong cryptogram | **not in the text** |
| A failed online authentication ends the checkout | **not in the text**; ruled |
| Eight bytes are enough | RFC 2104 recommends ten or more; the design says that it falls short |

## Numbers taken

`RULES-FRONT` 001 to 055 without 023, 024, 026 to 029, 031 to 037, 044, 045, 050, 052 and 053; `ENGINE-OPS` 100 to 122 without 107 to 111 and 114; `ENGINE-TICK` 046; `ENGINE-SETTLE` 093; `ENGINE-RUN` 235 to 239; `WORLD` 536 to 601; `PROOF` 1376 to 1433. World property W22, draw concerns 17 to 19, mutation kinds 65 to 75. Defective subject D38, measurement P7, claim F1. House rules HR-F1 to HR-F13. Payload `20..32`, APPROVAL byte `1`, `op_scratch[0]`. No record kind, slot kind or AUTH byte. APPROVAL `32..36` and `51` are untouched. No number in `BREAKS.md`: no break was found. **Response code 8 is free again.** The numbers that are left out are gaps, named in the two specs files and never given again. No new number was taken in the fix round.

## Meeting the neighbours

`git merge-tree` of my head with each branch as it stood:

| Branch | Conflicts | What to settle |
|---|---|---|
| `cc/v6-text` `792f11d5` | `card-year-design.md`, engine and proof designs, `world-specs.md` | It takes **WORLD-536 to -538 and PROOF-1376, -1377**, which are my first numbers in both leaves. The WORLD lines are about the clearing of version 6. Those lines then hold at 10 as well, so `WORLD-554` keeps only its clause on advices and `WORLD-577` and three rows of my table of exceptions (`-059`, `-127`, `-171`) can go |
| `cc/v7-text`, `cc/v8-text` | every shared document | Both stand on `c73a4fde`, not on version 6. They use WORLD to 603, PROOF to 1426, OPS to 096, RUN to 239 and the sections world §15, §16, engine §11, §12 and proof §17, §18, which overlap with version 6 and with me. A renumbering is needed whatever the order |
| `cc/sk-refunds` | not looked at in detail | — |

Pairs to write when they meet, one sentence each in design §6: a reversal and a part of a clearing carry no presentation, like a clearing, and find no approval when the request was refused (7); interest reads none, and a refused request is in no balance (8); a refund names no request and carries none (9). Version 7 lists APPROVAL byte `1` as free; it is taken here. Every "10 or higher" and "6 to 9" stays true.

## Shared-file changes to revisit

Everything of this version stands in files of its own or in the sections engine §11, world §15 and proof §17. The other changes, all made by `shared_edits.py` in this folder:

- **Lists of versions** that end with 6 now end with 10, in the four leaves and the parent.
- `rules-design.md`: header, version table, §1, `R`, payload row 16, checks 10 and 11, APPROVAL byte 1, §5.3, §6, the pointers to VF1 to VF4 and to the examples, §9, HR-18, HR-24, §12 (byte `1` leaves the row of the reversal; tokens get bit 7), the map and the references.
- `engine-design.md`: a paragraph after §2's table, the scratch column of `card.edge`, §3.1, the kinds of a version, two sentences on fields.
- `world-design.md`: §1, the term table, §6.1, W22, the draw concerns, the kinds, §10, §11.
- `world-specs.md`, header: "a line that names no rules version holds for" now lists 6 and 10 too; it stopped at 5.
- `proof-design.md`: the flag, the manifest reader, the row P7.
- `card-year-design.md`: two hops from absent to simplified, area 10 without acquirers, the paragraph on it, four sources, one decision row.
- `stand-in-design.md`: a paragraph at its head, payload `20..64`, the sentence before the table of §5.1, and *Checks* in §14, each bounded.
- `world-specs.md` `WORLD-053`, `-054`, `-055`, `-237` and `PROOF-050`: a stream of version 10 has two dead letters for each refused request.
- `standin_docs.py`: no longer takes ids above version 6's range for errors; reads the count of kinds at another place.

## Forks taken, for Julian

Each has a small case, worked by hand from the rules. All values are the card year's own. The first is a recommendation of the coordinator that the owner has not seen.

1. **A request with a wrong value costs the account nothing.** The other side is the first round's rule: it is answered with a decline, which takes a log entry, moves the request numbers and counts toward the request limit. Credit 100,000 cents, 20 requests in a run, every purchase 100 cents:

   | Case | As written | If it were answered and counted |
   |---|---|---|
   | sixteen forged requests in one window, then the cardholder | approved (F32) | **no answer**; ends as 15. The account works again after the next settlement step |
   | one forged request with the number 19, the last of the run; settlement; then the cardholder with 0 to 18 | approved, sixteen in the first window and the others after it (F33) | **all nineteen end as 15**. The account is dead for the rest of the run |
   | a limit of 2 requests in a cycle, two forged, then the cardholder | approved (F19) | declined with 5 until the cycle closes |
   | **a genuine card whose value arrives damaged**: a chip purchase of 5,000, cleared the next day | **no answer**, which the shop cannot tell from a lost message. Two dead letters; the approval has `legs` 2, code 15 and `NO_APPROVAL`; 5,000 posted. A second try with the same number is answered | declined with 8, and the approval keeps the amount, the merchant and the presentation; 5,000 posted |
   | sixteen forged, late, on a day's stand-in of 50,000 | nothing used up (F02 to F04) | nothing used up either |

   **What remains for a forger without a key:** the same three attacks with a request that says "typed" or "swiped" and asks for more than the credit, 100,001. It is believed, declined with 2, and counted (F20, F34, F35). This version does not close them. Any high number does it to all lower ones, not only the last of the run: after one typed request of 100,001 with number 5 and a step the numbers 0 to 5 are lost, after one with 19 and a step 0 of 19 genuine requests are approved, and sixteen of them block the account until the next step. Late requests with lower numbers fail at once (7), and so do all at an account with a request limit (5). *Given up:* **a genuine card with a damaged value gets no answer, where it got a decline**; the table does not show that somebody tried, only the dead letters do; nothing bounds the number of guesses, each right once in 2^64; reason 11 is shared with malformed legs, and only recomputing tells them apart. *To ask a specialist:* a real issuer counts failed cryptograms apart from the cardholder's own limits and blocks the card. *To reverse:* `card.edge` marks instead of rejecting, and the first round's text at `8834ce61` has every line of the other side.
2. **A swipe or a typed number is believed.** A forger tries a chip for 5,000 and is refused, swipes for 5,000 and is approved (F11). *Rests on* ruling F3; the United States rules allow an issuer to approve it. Declining every swipe is what the manual orders for some other regions. *To reverse:* one row of the table in design §3. It would also close the right column of fork 1.
3. **A forged request is refused even when the issuer is silent.** The day's stand-in is 50,000. A forger sends 20,000, 20,000 and 10,000 with wrong values; then the cardholder buys for 5,000 and is approved. If the issuer's part corrected the network afterwards, the day would be used up and the cardholder declined. *Rests on* the ruling and rule 2.2.2.
4. **A request that says nothing about its presentation is malformed.** So a stream of version 6 cannot run at 10, and no running year can change into 10. Reading it as "claimed" would allow the change and would let a program forget the field unnoticed. *To reverse:* costly once streams exist; it changes `FRONT-006`, VF1 and the generator.
5. **A contradiction (a swipe with a value) is refused like a wrong value.** The shop gets no answer, where a real one waits for one. The same holds for every refused request.
6. **The value covers the request number, which a card would not know.** The outcome is right, the reason is not a card's; design §4 says so.
7. **Five requests in a thousand are forged in the default settings**, so that no stream of version 10 is made without one by oversight. In the set `presented` it is one in seven.
8. **`presented` runs 25 more cells of `matrix` in the merge gate.** If the gate is too slow, this moves to `release` first.
9. **The value has eight bytes.** Forging it blind succeeds once in 2^64 tries. RFC 2104 recommends ten bytes or more. Payload `20..32` has twelve, of which mode and evidence take two and two are free. *To reverse:* a longer value needs payload bytes from `32..64`, which are kept for tokens.

## For the builders

- `src/wire/consts.rs:6`: `RULES_VERSIONS` is a range; versions 7 to 9 are missing until they land, so it becomes a list. `src/run/inputs.rs:55` prints it as a range.
- `tests/ops/declarations.rs:35` holds `card.edge` to no scratch byte; true to version 9 only.
- `src/world/request.rs:9` and `:62` to `:64`: the array of kinds and the match by version.
- `tests/run-start.rs:1513` uses 9 as an unknown version. It stays right here and breaks when version 9 lands.
- Found by the inspector, not checked by me against each line: `src/wire/layout.rs:656` (**answers for an unknown version as for version 1, so a forgotten 10 gives no error**), `src/ops/edge.rs` (`OWNED_SCRATCH_BYTES`), `src/proof/digest.rs:162`, `src/run/inputs.rs:49, 72`, `src/wire/plan.rs:4, 245`, `src/wire/consts.rs:54-65`, `src/proof/check.rs:285, 458-490, 538-543`, `src/proof/compare.rs:643`, `src/ops/issuer.rs:61-141`, `src/settle/settlement.rs:237-415`, `src/world/params.rs:306-331, 543-546`, `src/world/mutate/targets.rs:111`, `edit.rs:173`, the oracle's `plan.rs` and `legs.rs:48`; tests with 5 or 6 as the unknown version: `tests/run-start.rs:1022, 1040, 1354`, `src/run/inputs/tests.rs:200`, `oracle/tests/late_fee.rs:1165`, `payments.rs:154`, `approval_life.rs:1599`. Without a code 8, `card.network`, `card.limit` and the decision of `card.issuer` need no change for this version.
- The generator's own check that a well-formed stream has no dead letters needs the exception of `WORLD-053` to `-055`.
- The oracle needs a SHA-256 of its own; `evidence_b.py` is a pattern.

## Faults of the checking programs, found and mended

The rules and both models were right each time.

- The check for late forged requests beyond the log compared the table at the end of a stream, when a settlement had cleared the counters. It is replaced: see "Fix round", point 5.
- The stream generator overflowed on one seed of 1,000 (649), where it raised the largest amount by one.

## Not verified

- No Rust was written and no line of version 10 was tested against a program. The cost of the two hashes is unknown.
- The digest of `presented` (`552b4d89…f892`) comes from the Python generator alone, and changes if the numbers of the draw concerns do.
- `PROOF-1387` (the floor of `hostile-presented`) was not computed; it needs the Rust draw of targets.
- `PROOF-1395` was shown on the random streams and, by the floor, on `presented`; not over the other streams of the suites.
- Both models, the examples and the checks come from one author. The hash is the exception: RFC 4231 is a stranger's.
- Prose that `front_docs.py` does not read was checked by reading only.
- I read the lines of versions 1 to 6 for contradictions at 10 mainly where they name a version, a payload byte, APPROVAL byte 1, a response code, a scratch byte or an invariant. The line `PROOF-186` ("an approval has a flag set") was untrue at version 6 already; it is not mine and I left it. The tip of version 6 has mended it.

## The changed lines, before and after

105 lines, no marker changed, none lost. "..." separates the places of one line; a word of context is given on each side.

### rules/rules-specs.md

| Line | Marker | Before | After |
|---|---|---|---|
| RULES-WIRE-124 | [x] | 4, 5 and ... and 6, then | 4, 5, 6 and ... and 10, then |
| RULES-WIRE-013 | [ ] | 4, 5 or ... or 6), in | 4, 5, 6 or ... or 10), in |
| RULES-WIRE-083 | [x] | 4), and zero ... be zero, the | 4), zero ... be zero and, where the run parameter `R` is 10 or higher, for codes 2 and 3 a presentation that neither one of `FRONT-006` to `FRONT-010` nor `FRONT-025` rejects, the |
| RULES-WIRE-106 | [x] | The card | Where the run parameter `R` is 9 or lower, the card |
| RULES-INV-013 | [ ] | APPROVAL slot; where | APPROVAL slot, its byte 1 excepted where `R` is 10 or higher; where |

### rules/stand-in-specs.md

| Line | Marker | Before | After |
|---|---|---|---|
| RULES-STANDIN-011 | [ ] | 6 or higher, the | 6 to 9, the |
| RULES-STANDIN-012 | [ ] | 6 or higher, if | 6 to 9, if |
| RULES-STANDIN-057 | [ ] | 6 or higher, when | 6 to 9, when |
| RULES-STANDIN-078 | [ ] | when a late | when an accepted late |
| RULES-STANDIN-086 | [ ] | 6 or higher, when | 6 to 9, when |

### engine/engine-specs.md

| Line | Marker | Before | After |
|---|---|---|---|
| ENGINE-OPS-003 | [x] | `card.edge` | Where `R` is 9 or lower, `card.edge` |
| ENGINE-OPS-008 | [x] | `card.edge` | Where `R` is 9 or lower, `card.edge` |
| ENGINE-OPS-028 | [x] | `card.edge`, | Where `R` is 9 or lower, `card.edge`, |
| ENGINE-OPS-079 | [ ] | 6 or higher, the | 6 to 9, the |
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
| WORLD-053 | [x] | a record, then | a record other than an authorization leg that `NC-GYM-CARD-WORLD-552` writes, then |
| WORLD-054 | [x] | a record, then | a record other than an authorization leg that `NC-GYM-CARD-WORLD-552` writes, then |
| WORLD-055 | [x] | a record, then | a record other than an authorization leg that `NC-GYM-CARD-WORLD-552` writes, then |
| WORLD-237 | [x] | a record, then | a record other than an authorization leg that `NC-GYM-CARD-WORLD-552` writes, then |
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
| PROOF-050 | [x] | and 0 ... 0 dead letters. | and as dead letters 0 ... 0 or, where the rules version is 10 or higher, twice the difference of its `requests_forged` and its `requests_forged_claimed`. |
| PROOF-597 | [ ] | 4, 5 and ... and 6, then | 4, 5, 6 and ... and 10, then |

## Fix round

Base of the round: `8834ce61`. Each finding was checked again before it was taken.

### The coordinator's points

1. **The rule changed.** I rebuilt both lock-outs with the old models. After sixteen forged requests in one window the seventeenth, genuine, got no answer. After one forged request with the number 19 of 20 and a settlement step, all nineteen genuine ones ended as 15. The first operator can refuse a request before any account state is touched, with the operators as they are: `REJECT` at operator index 0 (`NC-CORE-ABI-053`), and later operators skip the record (`NC-CORE-RT-014`). So a refused leg is a dead letter, reason 11, operator index 0, in time and late. Code 8 and the notes for `card.network`, `card.limit` and `card.issuer` are gone. Three ways were open:

   | Way | Why not, or why |
   |---|---|
   | `DROP` in `card.edge` | nothing would show that somebody tried, and no comparison could tell a dropped genuine request from a dropped forged one |
   | a mark that the later operators obey | possible, and four operators would have to agree on doing nothing. Each forgotten place opens a lock-out again |
   | **`REJECT`** | one place, no write before it, and the sink of dead letters holds the whole leg |

   **What a forger without a key can still do:** the same attacks with a request that says "typed" or "swiped" and asks for 100,001 against a credit of 100,000. Sixteen silence the account until the next settlement step (F34). One with the last number of the run kills it for the rest of the run, chip included (F35). As many as the request limit allows use it up until the cycle closes (F20). A later limit on claims closes these only if it stops the request **before** the log, `window_next`, `network_next` and `cycle_requests` are touched. A limit that answers with a code of its own and then logs the request closes none of the three.
2. **`stand-in-design.md`** is bounded in four places: a paragraph at its head, the payload in §3, the sentence before the table of §5.1, *Checks* in §14. The reserved codes of §4 are true again as they stand.
3. **The three source statements** were read again and corrected. *Rule 2.2*: an issuer in Asia/Pacific must decline a chip card's fallback to the stripe unless the merchant is in the United States Region. *Rule 2.2.2*: the duty is the issuer's, to have the network's services validate in stand-in. *RFC 4231*: keys of 20, 4, 20, 25, 20, 131 and 131 bytes; none is as long as a block.
4. **The document check** now ties requirement lines to the models: `requirements()` in `front_docs.py`. `front_docs.py false` makes false sentences by rule out of the 185 new lines: each number one higher, and each of eight kinds of decision word turned round. Of 737 false sentences the facts notice 519: 489 of the 654 numbers and 30 of the 83 words. The first round had no such check. In 142 of the 185 lines at least one false sentence is noticed. **What only reading guards** is listed below.
5. **The check for late forged requests beyond the log is closed.** `silenced` in `front_check.py` replaces the end-of-stream comparison. It plays the stream once more without its refused legs, at version 6, and compares the slot of the record and the AUTH slot of its account **after every record**, and the whole table at every barrier and TICK. A counter that was moved is seen at the record that moved it, whatever settlement follows. On 100 streams the misreading in question shows on ten; the new check was asked about the first eight and reports each. The proof leaf asks the same of the Rust programs at every barrier (`PROOF-1388`); within one window, F23 and the comparison with the oracle cover the rest.
6. **The other findings**: the next table.
7. **Not merged, not renumbered.** For whoever does the joining: `PROOF-1376`, `-1377` and `WORLD-536` to `-538` collide with version 6's tip and move once, by script. **After that merge `standin_docs.py lines` fails although git reports no conflict.** Version 6's check wants its lines to begin with "6 or higher", and this branch bounds four STANDIN lines (`-011`, `-012`, `-057`, `-086`) to "6 to 9". The inspector's resolution holds: accept "6 to 9" where the table in `front-of-path-specs.md` names a counterpart. It was twelve lines when he wrote it.

### The inspector's findings

| No. | Done |
|---|---|
| 1 | **Fixed by the change of the rule**; design §5.4 has the table of lock-outs, F32 to F35 the cases |
| 2, 3 | fixed, design §13 and the decision page |
| 4 | fixed, proof §17.3 says shorter and longer, and `facts` holds it to the vectors |
| 5 | fixed, `stand-in-design.md` |
| 6 | **falls away**: the answer time of a refused leg is not read, so no program can take it at the edge wrongly |
| 7 | fixed, W21 in the row of kind 69 |
| 8 | falls away with `FRONT-050`; `PROOF-1421` names the kind `edited`, under which VS5 is judged by its own line |
| 9 | fixed, §10 |
| 10 | fixed, bytes 86 and 87 are free, no counter is promised |
| 11 | fixed, design §11: no key covers the mode of a claim, so a forger chooses which limit counts him |
| 12 | fixed: engine §11.3 cites the median of `RESULTS.md`, the remark in proof §17.6 is gone. **In part refused:** he gives 300 ns as the 99th percentile; that holds for `slice`, and `year` has 1,300 ns, so only the median is cited |
| 13 | fixed, RFC 6234 is named |
| 14 | **refused.** `STANDIN-072` is about bytes that a TICK changes, and no FRONT line changes a byte in a TICK, so the line is complete. The proposal for VS6 falls away: no refused request reaches the network |
| 15 | fixed as far as point 4 says |

Two of his planted errors led to more: F15 has the record leg that is refused after the settlement step, and design §13 mentions the logos of the payment confirmation.

### What only reading guards

- 43 lines of which no false sentence is noticed, or the rule can make none. `WORLD` 538, 558, 560 to 566, 568, 575, 586, 589 to 591, 598. `PROOF` 1384, 1387 to 1390, 1392 to 1394, 1397, 1399 to 1403, 1408, 1409, 1411, 1421, 1425 to 1432. `RULES-FRONT` 055. The floor lines `WORLD-560` to `-568` are met by a run of `front_world.py`, but their wording is held by nobody.
- 165 numbers and 53 words in requirement lines, most of them in lines of which another place is checked.

- Every sentence of the design and decision pages that holds no number, name or code: the reasons, what is given up, the statements about sources.
- **In requirement lines, every condition in words.** The inspector planted twenty errors in new and changed lines and the check noticed two. "519 of 737" is mostly numbers raised by one and is no cover for the conditions ("in both legs alike", "whatever the count"), the names of commands and functions, message texts, and the lists of fields that a command prints.
- What a Rust program does with a wrong manifest or flag. No Python model has a command line.

### Sentences in later texts that this change touches

Read at `cc/v12-text` `ace46660`, `cc/entry-text` `b757be3c`, `cc/numbers-text` `35c0a5a0`, `cc/standin2-text` `f0e62f16`. Ids without a leaf name belong to the file named. "Refused" there means refused for its presentation.

**In one sentence:** wherever a table, line or example lets a request with a wrong value be answered (8), logged, counted, or raise a number, that request is now a dead letter and does none of it. All numbers of the first round that later texts cite and that no longer exist: `FRONT-023`, `-024`, `-026` to `-029`, `-031` to `-037`, `-044`, `-045`, `-050`, `-052`, `-053`, `ENGINE-OPS-107` to `-111`, `-114`.

**Tokens, `cc/v12-text`**

| Place | What it says | Now |
|---|---|---|
| `front-of-path-specs.md` | `FRONT-024` to `-029`, `-033`, `-034`, `-044`, `-045`, `-050` bounded to "10 or 11"; `-025`, `-047`, `-049`, `-051` too | the first group is gone. `-025` is now the dead letter and holds **at every version from 10 on**, so its bound must go; `-047` and `-049` are the new VF2 and VF4 |
| `tokens-specs.md`, table of ended lines | `FRONT-024` to `-029`, `-033`, `-034`, `-044`, `-045`, `-047`, `-049`, `-050`, `-051` with counterparts | the rows of the ids that are gone fall away. The counterparts then replace the STANDIN and AUTH lines that hold at 10 again (`STANDIN-028`, `-031`, `-033`, `-039`, `-044`, `-046`, `-063`, `-077`) |
| `TOKEN-035` | 3 for an account not open, "also when it is refused" | strike the clause |
| `TOKEN-036`, `-039` | 8, in time and late | both fall away |
| `TOKEN-033`, `-034` | 9 "also … when it is refused" | strike the clause: a bad number with a wrong value is a dead letter, not 9 |
| `TOKEN-037`, `-038`, `-040`, `-041`, `-042` | "proven or claimed" | true, and the words are no longer needed |
| `TOKEN-046` | "6, 7, 8 or 9" | 6, 7 or 9 |
| `TOKEN-047`, `-060` | the codes "as `FRONT-044`", 0 to 8 | code 8 is not used; `FRONT-044` is gone, cite `STANDIN-063` |
| `TOKEN-061` | the counterpart of `FRONT-045` | cite `STANDIN-044` |
| `TOKEN-062` | "those that `FRONT-043` names" | the id stays, its byte lists are those of version 6 and `presentation` |
| `TOKEN-074`, `-075` (VF2, VF4) | codes for `presentation` 3; "8 if and only if refused" | both fall away: the new VF2 and VF4 hold at 12 as they stand. VF4 reads "accepted" with the number swapped in |
| `TOKEN-076` (VS5) | "other than 4, 8, 9 and 15" | other than 4, 9 and 15 |
| `TOKEN-077` | "beside the invariants that `FRONT-051` names" | true |
| `tokens-design.md` §5.2 | rows "the presentation is refused, 8", in time and late; "Of a refused presentation on a number that is not good, only the 9 is seen; the result stays in `APPROVAL.presentation`" | the rows go; the sentence is false, only the dead letter is seen |
| §5.3, §7 | "What a refused request leaves"; "Every request with a number counts, refused or not"; the result "stored whatever the number did" | true for 9 and 10; not for a wrong value |
| §8 | VS5 "leaves 9 out beside 4, 8 and 15"; "VF2 and VF4 let a refused request have 9, which comes before 8" | no 8; the second sentence goes |
| Decisions, "The number before the presentation: Yes" | "code 8 keeps meaning 'of something good'" | **the order is turned round**: `card.edge` tests the presentation first. The row has to be decided anew or go |
| `rules-design.md` | code 8 among the declines, "below version 10 code 8" reserved; VS5, VF2, VF4 "in another form" | 8 is reserved at every version |
| `engine-design.md` on version 12 | "note 4, unless its presentation is refused, which is 5" | no note 5 |
| `OPS-101`, `-107`, `-108`, `-110`, `-126`, `-129`, `-130`, `-131` | bounds, note 5, code 8 | `-107`, `-108`, `-110` gone; `-129` to `-131` lose note 5 and code 8; `-126` must reject a refused leg |
| `TICK-046` | "10 or 11", "a `response` or log entry 8 included" | the clause on 8 is gone here; the rest stands |
| `PROOF-1417`, `-1437`, `-1470`, proof §17 and §18 | V13 **and VS5** in the form of the front page; `DECLINED_PRESENTATION` on the line `responses`; four forms of version 12 | only V13 changes at 10; the two new names stand between `STANDIN_DECLINED` and `UNLOGGED`; V13 and VS5 are left |
| `WORLD-615`, `-630`, world §16 | "one with the response 8 whose number is good" | a dead letter; the floor needs another sentence |
| Examples T08, T09, T14, T25, T29 | played: these five hold a refused leg | the results change. T08 six refused and one approved, log `0x1888888`; the refused become dead letters and the log `0x1000000`; T09 log `0x9898`; T14 "The forged one counts, as in version 10", log `0x5518`, `cycle_requests` 2; T25 log `0x7789717`; T29 every 8 of both tables, and the 9 and 3 where the value was wrong as well |
| Mutants T09, T25, T29 in proof §18 | the case that finds each | to be computed again |

**Limits by entry method, `cc/entry-text`** (everything of the tokens above, and)

| Place | What it says | Now |
|---|---|---|
| `entry-limits-design.md` §2.3 | "refused for its presentation: not looked at, none" | true, because it does not arrive |
| §4 | row 5, "the presentation is refused, 8, issuer", and the order "open account, presentation, request limit" | the row goes; the presentation is tested before the route |
| §2.2, "Why the request number matters"; `ENTRY-008` | a number below the highest seen is refused and pays nothing | true. A **forged** request with a wrong value no longer raises the highest number; a **claimed** one does |
| §3.1 | "A single request does nearly as much. One with a very high number leaves every lower number overtaken" | still true for a claimed request, and **understated**: after the next settlement step every lower number is behind the window, and chip, phone and confirmed checkout are dead too, for the rest of the run (F35). The sentence before it, that those three stay usable, does not hold for this attack |
| §4, "What a request with 11 leaves"; `ENTRY-020`, `-022` | a log entry, `window_next`, `network_next`, a place in the request limit | true as written. **It is why this version closes none of the three attacks of F20, F34 and F35.** Whether a request with 11 should leave nothing is that lane's question |
| `ENTRY-005`, `-013`, `-017`, `-018`, `-045` | "proven or refused", "proven or claimed" | true; the word "refused" can go |
| `ENTRY-027`, `-052`, `-053` | `presentation` with a result of 1 to 3 | only 1 and 2 are stored |
| `OPS-109` "10 to 19", `-112` "10 to 19", `-129` to `-131` "12 to 19", `-141`, `-142`, `-146` | the notes, "3 otherwise" | `-109` is gone. `-112` keeps its 3 for a missing note only. `-141` and `-142` read `op_scratch[0]` 2, which is unchanged |
| `front-of-path-design.md` §11 | "a place in the order of §5.1" | §5.1 has no order of answers any more |
| `TOKEN-060`, `-077`, `STANDIN-052`, `PROOF-1470`, `-1516` | bounds and VS5, VF2, VF4 "in the form of the tokens page" | as for the tokens |
| Examples E07, E13 | played: these two hold a refused leg | E07 request 3 is a dead letter and takes no log entry (`0x16894b`, later `0xb116894b`, lose their 8); E13 every pair with a wrong value |

**Card numbers, `cc/numbers-text`** (everything of the tokens above, and)

| Place | What it says | Now |
|---|---|---|
| `card-numbers-design.md` §5.3, "A chip that sends another's number" | the request "is refused" after the swap | true; the outcome is a dead letter. The evidence value must be judged **on the resolved record in `card.edge`**, as `NUMBER-025` says |
| §5.3 and §9, "The dead letters show that requests failed, not why" | a request without an account is a dead letter | true, and one kind more is among them |
| VN5 | "A leg is a dead letter without an account exactly when …" | true; one **with** an account can now be refused as well |
| §7.2, table of the token examples that differ | T04, T05, T07, T09, T18, T28, T35 | T09 is a dead letter for both reasons; T08, T14, T25 and T29 change with the tokens |
| Examples N09, N18 | played: these two hold a refused leg | N09: the first request is a dead letter and takes no log entry (AUTH 1 `0x418` loses its 8). N18: the rows `secondary_value` 9000002059188265 and `approval_slot` 19 say "accepted" with a value made for something else, and become dead letters with their account |
| world, `requests_forged` "those among the requests that find their account" | | true; the exception for dead letters (`WORLD-053` to `-055`, `PROOF-050`) must add both kinds |

**Stand-in completed, `cc/standin2-text`** (stands on `11759274`, so it holds no line of mine)

| Place | What it says | Now |
|---|---|---|
| `stand-in-complete-design.md` §17, row "The front of the path" | "A failed check is refused in stand-in too, before the limits, with a code that is not 6 and that uses up no limit. That is the network's refusal and no answer by the issuer, so it does not mark a block" | refused before the network, **with no code**, and nothing to mark. "A late answer carries whatever its request carries; the check is not made on it again" stands |
| `stand-in-complete-examples-waiting.md`, U1 | "the network refuses with version 10's code 8 … The late answer finds entry 8, which is not 6: no effect. After the step `DECLINED`, `response` 8, no hold" | the request is a dead letter; the late answer finds **entry 0**. What an answer to a request that was never taken does is a case of that page, not of mine |
| `stand-in-complete-design.md` §7, "forged, from another issuer", "in the issuer's name"; S83 | forged **answers**, not requests | untouched |
| `card-year-design.md`, row of the terminal | "absent (front of the path)" | a merge, no contradiction |

## Last small round

Base `6f4a22e4`; the five findings of the inspector's second look, each checked on the models first.

| No. | Done |
|---|---|
| S1 | the price for a genuine card with a damaged value stands in design §5.1, on the decision page under "What is given up" and in fork 1, with one case |
| S2 | design §5.4: five places and not three, a row for any high number, the figures for 19 and 5, "is declined" without the code |
| S3 | `mutants()` in `front_check.py` uses the CHECKPOINTs of `PROOF-1398`. The marks on F19 and F23 are gone, three rows keep theirs, and `PROOF-1430` names those CHECKPOINTs |
| S4 | F17 has a request limit of 5 on the account that is not open. The planted error now breaks F17 and no other example |
| S5 | `STANDIN-078` says "an accepted late `AUTH_DECIDE` record" |

`cc/standin2-text` has lines of its own with the six free numbers `ENGINE-OPS-107` to `-111` and `-114`. When it is renumbered it must not land on them. `STANDIN-078` is a line of version 6: whoever joins has one changed word there.

The random comparison and the misreadings were not run again: no model and no invariant changed. Examples, vectors, raised values, planted images and all document checks were.
