# Inspection of rules version 10 of the card year: the front of the path

Inspected: branch `cc/fop-text`, commits `11759274..8834ce61`, on 30 December 2026. The inspector did not write the text and built an own model from the documents before opening the author's page or programs.

## Verdict: MERGE

A builder who follows the text gets one behaviour, and it is the behaviour that the rulings ask for. I found no place where the rules, the examples, the vectors and the author's two models disagree with one another or with my own model. There is no blocking finding.

**One condition of order, not of content.** The branch stands on version 6 as it was at `11759274`. Version 6 has moved to `792f11d5` since, and both use the ids `PROOF-1376`, `PROOF-1377` and `WORLD-536` to `-538` for different lines. Bring version 6 in and renumber first ("Collisions", below), and only then let a code lane cite an id of the proof or world leaf. The ids of `RULES-FRONT` do not collide with anything.

## Blocking findings

None.

## Non-blocking findings

Each has the place, what is wrong, how I know, and the smallest change.

1. **The lock-out is larger than the text says.** Places: `front-of-path-design.md` §5.2, §6 and §14; `proof-design.md` §17.5; `decisions/front-of-path.md`. They name one way in which a forger can lock the cardholder out: the request limit, until the cycle closes. There are others, and they need no request limit.
   - Sixteen refused requests in one window fill the decision log. The cardholder's next request then gets no answer at all and ends as code 15 (`UNLOGGED`). After the next settlement the account works again.
   - A refused request moves `network_next`, late or in time. The cardholder's late requests with lower numbers are then "overtaken" and get code 7. With a request limit, one refused request with a higher number is enough for code 5 on all lower ones. The worst single case is one forged request with the last request number of the run: after the next settlement all lower numbers lie behind the window, and the cardholder's requests are ignored for the rest of the run. In my case, a run with twenty numbers, all twenty approvals ended as 15.
   
   The versions before behave so for any request; new is that somebody other than the cardholder can now cause it. Design §5.2 gives the mechanism and does not draw the conclusion. Smallest change: one sentence in design §6 and one in the row of proof §17.5. How I know: cases L1 to L6 of `model/cases.py`.
2. **A sentence about the network's rule book is wrong for one region.** `front-of-path-design.md` §13, the row on rule 2.2, says that outside the named regions "an issuer may decline" a chip card's fallback to the stripe. The Asia/Pacific part of rule 2.2 says that an issuer there must decline it when the merchant is not in the United States Region. The conclusion for the United States stands and is even supported by it. Smallest change: "elsewhere an issuer may decline it, except where a regional rule makes it do so".
3. **The same section says who must validate the wrong way round.** The row on rule 2.2.2 says "the network must validate". The rule obliges the issuer to use the network's validation service for stand-in. The services named (stripe code, chip cryptogram, authentication value) are right. The decision page repeats the paraphrase. Smallest change: "the issuer must have the network validate …".
4. **A false statement about the published test vectors.** `proof-design.md` §17.3 says that the cases of RFC 4231 include a key "as long as a block". They do not. I opened the RFC: the keys have 20, 4, 20, 25, 20, 131 and 131 bytes, and a block has 64. The key of version 10 has 32 bytes, so nothing depends on it. Smallest change: strike the words, or add one own vector with a key of 64 bytes.
5. **`stand-in-design.md` was not touched and is untrue at version 10 in several places.** There "version 6" means every run with `R >= 6`. At 10 these are wrong: §3 "Payload `20..64` is zero"; §4 "Codes 8 to 14 are reserved"; §4 on what the network reads of a record; §5.1, the order of the tests; §14 "The card year has none of these data and checks none". A builder who reads that page first builds the wrong intake check. Smallest change: one paragraph at its head that says what version 10 changes and points to `front-of-path-design.md`.
6. **One edge is tested by nothing.** I planted a program that treats a refused request as late when its answer time is exactly the timer (and as in time when it is not refused). No example and no vector sees it. The author's random streams reach the edge (77 of 1,828 refused requests in 150 streams), and with the same error in his model A one stream of 60 differed. Smallest change: one more request in example F02 or F17 with `answer_ms` equal to a timer above 0 and a wrong value, on an account that is not open, which has to give 3.
7. **`WORLD-596` and its table**: the row of mutation kind 69 (`amount_above_evidence`) in `world-design.md` §15.6 lists W14 and W22 as broken. When the request is late and advised it breaks W21 too, because the advice then has another amount (`WORLD-514`). Smallest change: "W21 where it is advised".
8. **`FRONT-050` and the checker of the proof leaf differ on when VS5 is judged.** The line says: where each request has one `AUTH_DECIDE`. `PROOF-1343` judges it only for streams of kind `well-formed`. `PROOF-1421` expects "VF4 and nothing else" for example F05 with 7 planted for 8; that is right under `PROOF-1343` and wrong for a builder who takes `FRONT-050` by its word. Smallest change: half a sentence in `PROOF-1421`.
9. **Wrong section number.** `rules-design.md`, §1, cites `front-of-path-design.md` §6 for the statement that two versions differ in `presentation` alone. It stands in §10.
10. **A promise that was taken back.** `front-of-path-design.md` §4 and §11 and the decision page keep record bytes 86 and 87 "for a counter". The allocation of the final version has dropped the card's counter; the bytes are free and held. Smallest change: "kept free; a counter of the card would fit here".
11. **A need stated too generously.** `front-of-path-design.md` §11 tells the area "limits by entry method" that the mode stands "in the message under the key". That holds for chip, contactless and a confirmed checkout only. For swipe, keyed, on file and an unconfirmed checkout no key covers the mode, so a forger chooses which limit he is counted under. The later area needs to know this. Smallest change: say so in that row.
12. **Two remarks on speed that nobody measured.** `proof-design.md` §17.6 ("a processor with SHA instructions does a block in a fraction of the time") and `engine-design.md` §11.3 ("a chain that spends a few hundred nanoseconds on a request"). The second agrees with `RESULTS.md` (median 200 ns, 99th percentile 300 ns, at one revision) and should cite it; the first has no source. No figure for the keyed value is stated anywhere, which is right.
13. **The grade of FIPS 180-4.** `card-year-design.md` says honestly that it was not opened and that RFC 6234 was. `engine-design.md` §11.3 and `proof-design.md` §17.8 say "written from FIPS 180-4". Smallest change: name RFC 6234 there and in the source table of the front design.
14. **Small things.** `STANDIN-072` lists the lines that may change certain bytes and lacks the FRONT lines. Invariant VS6 could name the refused requests at version 10 and would then find the misreading "beyond the log a refused late request counts for the network", which passes every invariant now.
15. **No program holds a requirement line to the models.** See "My planted errors": 33 of 33 wrong sentences pass every check of the author. Smallest change: a list for `RULES-FRONT` like the one version 6 has now.

## What I ran, and the numbers

| What | Result |
|---|---|
| My model against the 31 worked examples | 872 comparisons, 0 differ |
| My model against the 65 examples of version 6 | 1,778 comparisons, 0 differ |
| My model against the 40 published vectors | 2,903 records, 0 differ, no invariant violated |
| The keyed value, with a SHA-256 and HMAC written by hand | the key and 60 of 60 values agree |
| My 500 random streams (own generator) against both of the author's models, with and without restarts, at every barrier; version 6 against 10 and 5 against 10 on one course of events; the stream without presentations | 121,844 records, 19,899 barriers, 5,542 refused legs, of these 3,167 late, 178 late and beyond the log, 1,431 late and overtaken, 962 over the request limit; 0 differences |
| Order of refusals, all 128 combinations of route, late, open, refused, over the limit, over the credit, overtaken | as design §5.1 in all 128 |
| Requirement lines by script | 2,772 at the base, 2,981 at the head; 209 new, all `[ ]`, ids unique, none lost, one "shall" each, no marker changed; the 111 changed lines are exactly those of the author's list; no card network named in a specs file |
| The author's commands, run again on a copy | `hash`: 0 differences; `examples`: 31 of 31, 906 values, both models; `raised`: 363 numbers and 203 rows, all noticed; `planted`: 11 of 11 as stated; `vectors`: 0 differences; `front_docs.py lines`: clean; `facts`: 254 numbers and names, 57 misreadings, clean; its `planted`: 254 of 254 noticed; `front_world.py`: kinds 65 to 75 act as §15.6 says; `compare 250`: no difference, 238 streams equal at 6 and 10 and at 5 and 10. The same numbers as on the author's page, as far as I repeated them |
| The author's 57 misreadings on 60 streams each (he used 200) | every one breaks an example; 56 of 57 show on a stream. "The genuine message after a refusal is answered" shows on none of the 60, so the command reports failure at this number; on 200 streams it shows on 7, and examples F22 and F27 catch it |

### The five misreadings that pass every invariant
The author names five. I put each into my own model and judged it with my own invariants, with the ingress at hand: all five are silent over the example that the table of `proof-design.md` §17.7 names for it (F29, F17, F19, F05, F23), and each example differs from the misreading, so the claim holds as it is worded. One of the five, "only a refused request in time is counted by the request limit", does break an invariant (VL5) on other streams of the vectors; the other four break none there either. The design says in §8 what no check can see, and proof §17.7 marks the five rows.

### The check that once missed late forged requests beyond the log
The mended function (`misrouted` in `front_check.py`) does see it now. I planted the misreading in the author's model A and used my own streams. In 320 streams it had an effect in 14. Cut directly after the request in question, all 14 were reported, and the right model never was. On the whole streams none of the 14 was reported: the function compares the table at the end of a stream, and the next settlement has cleared the two counters by then. So it depends on where a stream ends. This does not touch the text: the comparison that the proof leaf asks for is made at every barrier, and example F23 catches the misreading.

### My planted errors
**In my model, 43 errors.** 40 are noticed by an example or a vector. Of the three others, one is the timer edge of finding 6; one (the limit does not count a refused request on an account that is not open) is seen by invariant VL5 alone; one (a record leg that comes after the settlement and is refused withdraws the approval) is seen by nothing I ran, because no example and no vector has a refused record leg after the settlement of an approved request. That case deserves one line more in F15. Two of the 40 are seen by the vectors and by no example: the network refuses only below its amount limit, and a refused request is counted twice.

**In the author's model A, 13 errors.** 12 are noticed; the thirteenth turned out to change nothing. The timer edge again: no example, no vector, one of 60 streams.

**In the worked examples**: I raised 80 numbers drawn at random by one. My model notices 62. The other 18 are days of a date, row labels, a sentence of explanation, or inputs whose neighbour gives the same result; none is a stated result. The author's own run changes the results alone, and all are noticed.

**In the prose and the requirement lines, 33 errors: none is noticed by any program.** I turned rules around in the design (the order of refusals, what a refused request uses up, house rule HR-F11, "no year can change into version 10", VF4 without its exception), in requirement lines (`FRONT-001`, `-025`, `-036`, `OPS-116`, `WORLD-579`, `PROOF-1429`), in the table of mutation kinds and in the measurement. `front_docs.py` compares 254 numbers and names that it lists and nothing else. That is what it says it does, and all 254 are noticed when I repeat the author's run. But it means that the lines from which the code is built are held to the models by reading alone. I read all 209; my model is built from the 55 of `RULES-FRONT`, and I found no error in the other 154 beyond findings 7 and 8. Version 6 has added such a check for its own rules leaf since (`requirements()` in `standin_docs.py`); the same for `RULES-FRONT` would be worth its hour before the code starts. This is non-blocking finding 15.

### Rust
`cargo test --locked -p nc-gym-card --lib --test proof-core --test proof-errors` in a clone at `8834ce61`, under the machine lock, built before: library 826 passed, 2 ignored; `proof-core` 234 passed; `proof-errors` 74 passed, 2 ignored; 0 failed. It ran from 18:41 to 18:46; the load average was 46 at the start and 56 at the end, and no suspend fell into the run.

More is not needed for this branch. It changes no `.rs` file, no manifest and no `BREAKS.md`, so every other test runs the program and the inputs of the base. What the two tests that read documents take from them is the same at the base and at the head: 16 rows in `proof-design.md` §6.6, and the ids `WORLD-307` and `-308`.

**Places in the Rust code that will have to change.** The two sentences of the author's page hold: only `tests/proof-errors.rs:164` (the table of `proof-design.md` §6.6) and `tests/proof-core/versions.rs:606` (`world-specs.md`) read the documents. His list of places is right and incomplete. His: `src/wire/consts.rs:6`, `src/run/inputs.rs:55`, `src/world/request.rs:9` and `:61–64`, `tests/ops/declarations.rs:35`, `tests/run-start.rs:1513`. To add:
- `src/wire/layout.rs:656`: `layout()` answers for an unknown version as for version 1, so a forgotten entry for 10 gives a wrong name and no error. This is the one that can go wrong silently.
- `src/ops/edge.rs`: the constant `OWNED_SCRATCH_BYTES = 0` has to depend on the version.
- `src/proof/digest.rs:162`: an array of six response names.
- `src/run/inputs.rs:49, 72`; `src/wire/plan.rs:4, 245`; `src/wire/consts.rs:54–65`; `src/proof/check.rs:285, 458–490, 538–543`; `src/proof/compare.rs:643`; `src/ops/issuer.rs:61–141`; `src/settle/settlement.rs:237–415`; `src/world/params.rs:306–331, 543–546`; `src/world/mutate/targets.rs:111` and `edit.rs:173`; the oracle's `plan.rs` and `legs.rs:48`.
- Tests that use 5 or 6 as the unknown version: `tests/run-start.rs:1022, 1040, 1354`, `src/run/inputs/tests.rs:200`, `oracle/tests/late_fee.rs:1165`, `payments.rs:154`, `approval_life.rs:1599`.

## The author's two models

It is true that they are written in two ways: A decides line by line and uses Python's library for the hash; B puts a door before its model of version 6 and has a SHA-256 of its own. It is also true that one author wrote both, the examples, the vectors and the checks, that both stand on the two model chains of the versions before, and that the stream generator uses model A's function for the result. A shared misunderstanding of the text would therefore show nowhere in them. My model shares no line with them and agrees.

## The cryptogram

I rebuilt it from §4 alone and got every published value. What I tried on a proven chip request of 15,000 cents, with the checksum computed again each time:

| Changed | Answer |
|---|---|
| account, request number, merchant, amount, mode, authentication; another card's value; each of the 64 bits of the value | 8, refused |
| category code, time, sequence number | 1, approved; the approval keeps the forged category |
| issuer | 4 |
| answer time set to "never" | 6, approved by the network |
| the whole request again, in the window or after the settlement | no effect, sent once |
| a counter of 1 in byte 86 | dead letter 11 |

There is no counter in this version, so a repeating or backward one cannot be tested; the request number does that work, and design §4 says that a real card would not know it. What a payments specialist will miss, and what the text says about each: one printed key for all cards (said), eight bytes where RFC 2104 recommends at least sixteen for this hash, and never fewer than ten (said), no key per card or per transaction (said), nothing about the terminal, the time or the category (said, in the table of what is not covered), no answer from the issuer back to the card (not said, and not claimed). I found no sentence that claims more than the construction gives. "Protects nothing" stands in `card-year-design.md` in so many words.

## View on the forks

**1. A forged request counts toward the request limit.** It follows the ruling and is cheap to reverse: one condition in the limit test and the examples F18 to F20. By hand, with a limit of 2 and requests of 100 cents:

| Course | Counted, as written | Not counted |
|---|---|---|
| two wrong values, then the cardholder | 8, 8, **5** | 8, 8, **1** |
| fifteen wrong values, then the cardholder | 8 fifteen times, **5** | 8 fifteen times, **1** |
| sixteen wrong values, then the cardholder | no answer (15) | no answer (15) |
| two typed requests above the credit, then the cardholder | 2, 2, **5** | 2, 2, **5** |

So "not counted" removes only the lock-out by the request limit, and the forger gets it back by typing the number instead. The other reading costs a second bound, since otherwise the number of guesses is unlimited. A specialist will most likely object that real issuers count failed cryptograms separately from the cardholder's own limit and block the card, not the period; the network's security rules treat the rate of failed cryptograms as something to watch. I would keep the rule and mend finding 1.

**2. The network itself refuses a forged request when the issuer is silent.** Right, and the rule book supports that the network checks when it stands in. By hand, with a daily sum of 50,000: forged requests of 20,000, 20,000 and 10,000, then a genuine one of 5,000.

| Reading | Codes | Sum used | Sent to the merchant |
|---|---|---|---|
| as written | 8, 8, 8, **6** | 5,000 | 5,000 |
| the issuer corrects afterwards | 8, 8, 8, **7** | 50,000 | nothing |
| nobody checks | 6, 6, 6, **7** | 50,000 | 20,000, 20,000 and 10,000 |

What moves for a refused late request: `network_next`, `window_next`, the log entry and the request limit; the sum and the number of approvals do not. A builder's likeliest error is the request beyond the sixteenth log entry; example F23 catches it. A specialist may object that a network would answer with a different code from the issuer's; that is said to be a house rule.

**3. A swiped or typed card is believed.** It follows the ruling. A forger whose chip request is refused gets the same 5,000 approved as a swipe, and an online checkout without a result gets 90,000 on credit alone. The text says so plainly in §3, §8 and the decision page, and says that no check can find him. The American rules do not make the issuer decline a swipe. A specialist will object that an issuer would score such a request and that liability moves with the entry method; the text leaves both to later areas. To reverse it is one row of the table in §3.

**The smaller choices** (a contradiction is answered and not dead-lettered; mode 0 is malformed, so no year changes into 10; the result of the record leg is the one stored; the category is not covered) are each stated with what is given up. The one that costs most later is mode 0: every stream of versions 1 to 9 is useless at 10. A stream without card data gives at version 10 only dead letters with reason 11 for both legs of each request. In my smallest case (one purchase of 5,000, cleared) versions 5 and 6 end with the approval's code 1 and no flag; version 10 ends with no code, `NO_APPROVAL` set, the same posted balance of 5,000 and nothing sent.

## Pairs with the versions before

- *Late fee, payments*: no fee reads a presentation; checked by the invariants of version 3 over all streams.
- *Expiry*: a refused request has no hold, `presentation` stays when a hold ends (F26).
- *A year that changes from 4 to 5 and later runs 10*: refused, by `RUN-238` and `-239`, and the reason in design §10 is right.
- *Stand-in*: a forged request in an outage, overtaken, above the limits and beyond the log were all in my streams.
- *A stop between the two legs*: my streams restart at barriers without a difference.

## Needs of later areas

Virtual card numbers (`secondary_value` in the message, bit 7 of `presentation`), and limits by entry method (with finding 11) are stated precisely enough to build on. Kinds of authorization need nothing from this version and it says nothing about them. Card numbers resolved in front of the engine are not mentioned; the version neither needs nor hinders them. Nothing of the acquirers is written beyond the statement that they are an area of their own. `AUTH 48..64`, the response codes 9 to 12 and payload `33..38` are untouched. Payload `22..24` is zero by rule and free again.

## Outside sources

- **Confirmed** (I opened each): RFC 2104 §5 (half the hash and 80 bits); RFC 4231 §4.2 to §4.8 (seven cases); W3C Secure Payment Confirmation, draft of 30 November 2026, §9.1 (payee, total and instrument beside challenge and origins; it adds the logos shown, which the design does not mention); network rules 2.2.2 (which services), 2.21, 5.1.2, 5.3; Appendix C, where a transaction must not be identified as contactless when the card was read by chip contact, stripe or key entry.
- **Contradicted**: findings 2, 3 and 4.
- **Silent**, as the design says: a list of the entry-mode values, the layout of a cryptogram, the answer to a wrong one, and what follows a failed online authentication. The other documents of the same network that the owner saved give six further single values and no list.
- EMV documents: named as not opened, and nothing rests on them.

## Where the text was silent or double

I could build the model without a guess that changed a result. Two places made me look twice: `FRONT-050` against `PROOF-1343` (finding 8), and `stand-in-design.md` against the new page (finding 5).

## Cost

Measurement P7 is well defined: three programs over one course of events, runs taken in turn, the first two must have equal digests or nothing is written. It cannot be reached from the program that is attacked. It says nothing about a stream with many forged requests; the text does not claim that it does.

## Collisions

**Against version 6 as it stands now (`792f11d5`).** Five ids. Four documents conflict:

| Passage | Resolution I would take (tried in a scratch clone) |
|---|---|
| `card-year-design.md` §8, paragraph on retrieval dates | version 6's wording, with "the three RFCs and the W3C draft on payment confirmation, opened on 2026-12-30" added |
| `engine-design.md` §4, bullet *Views* | version 6's wording; "2 to 6 and 10"; its new last sentence "For any number but 1 to 6 the answers are those for 1" has to except 10 and point to §11.4 |
| `proof-design.md` §2, bullet on `WORLD` | version 6's wording with this branch's list of versions; "only version 6 the ten of stand-in" becomes "version 6 and higher"; the list "none of 1, 2, 3, 4 and 5" of this branch is out of date and becomes "1 to 6 and 10" |
| `proof-design.md` §12, row P6 | version 6's row, and this branch's row P7 below it |
| `world-specs.md`, header | this branch's |
| `world-specs.md`, `WORLD-127`, `-128` and version 6's new line on clearings | version 6's bounded `-127`; its new line for "6 or 10"; this branch's `-128`. `WORLD-554` then keeps only its clause on advices, and `WORLD-577` with the exceptions for `-059`, `-127` and `-171` falls away |

After this merge, before any renumbering, I ran the checks of both versions on the merged tree. The examples (31 of 31 of version 10, 72 of 72 of version 6), the vectors, the planted images, `front_world.py`, the facts of both and 60 streams are clean. `front_docs.py lines` reports the five double ids and nothing else. **`standin_docs.py lines` fails, and git reports no conflict for it**: version 6's new check wants its lines to begin with "6 or higher", and this branch rightly bounds twelve of them to "6 to 9". The check has to accept "6 to 9" where the table in `front-of-path-specs.md` names a counterpart.

**Renumbering, version 10 against each branch as it stands now:**

| Series | On the branch | After version 6 | After version 7 (`8836746e`) | After version 8 (`0b46ff5a`) |
|---|---|---|---|---|
| ENGINE-OPS | 100–122 | same | same | same |
| ENGINE-RUN | 235–239 | same | 236–240 | 240–244 |
| ENGINE-SETTLE | 093 | same | 095 | 098 |
| ENGINE-TICK | 046 | same | same | 053 |
| WORLD | 536–601 | 539–604 | 549–614 | 604–669 |
| PROOF | 1376–1433 | 1378–1435 | same | 1427–1484 |
| ids that collide | | 5 | 15 | 119 |

Version 9 (`2c7aedc8`) has only lines of its own rules leaf so far and collides as version 7 does.

**If the landing order is 6, 7, 8, 10**, versions 7 and 8 move over version 6 first, and version 10 becomes: OPS 118–140 (+18), RUN 247–251 (+12), SETTLE 102 (+9), TICK 060 (+14), PROOF 1487–1544 (+111), WORLD 673–738 (+137). RULES-FRONT 001–055 stays. The numbers assume that nobody adds a line in between.

**Other series that collide.** Property W22 (also version 7's; version 8 has W23); mutation kinds 65 to 75 (version 7 has 60 to 68, version 8 has 69 to 72); draw concerns 17 to 19 (version 8 has 17 and 18; version 7's 14 and 15 collide with version 6); the section numbers engine §11, world §15 and proof §17. Attack subject D38 and measurement P7 are free on all branches. Eleven documents conflict textually with each of versions 7, 8 and 9, and 84 requirement lines are changed on both sides, nearly all of them lists of versions.

**Sentences of version 10 that become untrue when 7, 8 and 9 exist:**
- `proof-design.md` §17.1: a rules version 7, 8 or 9 is refused like any unknown number.
- `engine-design.md` §11: `RULES_VERSIONS` as a list of seven "since versions are left out"; "the kinds of version 10 are the seven of version 6"; "the chain, the slot masks and the settlement that a run of version 6 has". `ENGINE-RUN-235`, `ENGINE-TICK-046`, `ENGINE-SETTLE-093` and `-OPS-120` say the same as lines.
- Every list "1, 2, 3, 4, 5, 6 or 10", "5, 6 or 10", "6 and 10" and "neither 6 nor 10": 77 lines of `world-specs.md` and 38 of `world-design.md`, 16 and 8 of the proof leaf, 7 and 8 of the engine leaf, 10 of `rules-design.md`, 2 of `rules-specs.md`.
- `front-of-path-design.md` §1, "contains the versions before it that stand in this tree", and `card-year-design.md` §6, "stands on version 6".
- `FRONT-003` and `-004` (equality with 6 and 5): true only for a stream without the kinds of 7 and 9 and without a rate. `FRONT-039`, `-043` and V13 (lists of reserved bytes) and `FRONT-045`.
- `WORLD-581` and `world-design.md` §15.6 ("the 64 kinds of version 6 and eleven more"); `world-design.md` §15 ("the lines of versions 2 to 6, and thirteen more"); `WORLD-538` ("called with 1, 2, 3, 4, 5 or 6"); `WORLD-576` ("a `category_code` outside 1 to 7", where version 7 brings kind 8).

**Pairs that nobody has written yet:** a reversal and a clearing in parts carry no presentation (7); interest reads none (8); a refund carries none and may follow a refused request (9). One sentence each belongs in the table of `front-of-path-design.md` §6 when version 10 is brought up.

## Not verified

- I did not read the unchanged requirement lines of the engine, world and proof leaves in full; I searched them for version bounds and for the bytes and names that version 10 touches.
- I did not open FIPS 180-4, the EMV documents or the message specification that lists the entry-mode values.
- My model covers the rules. The generator (`world-design.md` §15), its manifest and the mutation kinds I checked by reading and by the author's program alone; I wrote no generator of my own. The digest of `presented` is therefore confirmed by nobody but the author.
- The author ran the misreadings over 200 streams each and the comparison over 1,000. I ran 60 (one of them 200) and 250.
- Whether the renumbering holds depends on versions 7, 8 and 9 not adding lines before they land. Version 9 was still being written.
- Nothing about speed, since no program exists.
- `git merge-tree` was run once in the canonical clone to find the conflicts. It wrote unreferenced objects there and changed no branch and no file; everything after that was done in a clone in scratch.
