## 17. Rules Version 10: How a Card Was Presented

What this document says of a version-6 stream or image holds for one of version 10 as well, with the same exceptions and with what this section adds. A *version-10 stream* is one whose manifest gives rules version 10 (`../rules/front-of-path-design.md`). *Proven*, *claimed* and *refused* are the words of §1 there.

The new question is whether a request that is not genuine is refused. A suite can only answer it with such requests in the stream, so the floors below count for more than the comparisons they stand beside.

### 17.1 Commands

- `--rules-version 10` makes a stream of version 10 (`NC-GYM-CARD-PROOF-1376`). A set of a lower version gets the world leaf's defaults for what it lacks (`NC-GYM-CARD-PROOF-1378`), and has forged requests among them. The ten settings of `../world/world-design.md` §15.1 have flags from `--online-permille` to `--forged-claim-permille`, which are usage errors at every other version (`NC-GYM-CARD-PROOF-1377`). The rules version 7, 8 or 9 is refused like any other unknown number.
- `run` prints on the line `responses` the names of version 6, since no code says "refused" (`NC-GYM-CARD-PROOF-1379`), and after the line `advices` one line `presentations` with the number of approvals that are proven and claimed, and the number of requests that were refused, found among the dead letters (`NC-GYM-CARD-PROOF-1380`). `report decisions` prints the entry mode and the result of each approval (`NC-GYM-CARD-PROOF-1381`). Below version 10 no text names any of these or one of the invariants VF1 to VF4 (`NC-GYM-CARD-PROOF-1382`).
- `run` expects dead letters of a well-formed stream here: two for each refused request, a number that the manifest gives (`NC-GYM-CARD-PROOF-050`).
- A statement line is that of version 6. It says nothing of how a purchase was presented.
- Version 10 is a version for a whole run. `--apply-rules` with another version is refused over a version-10 stream, and 10 over any other (`NC-GYM-CARD-PROOF-1383`).

### 17.2 Streams in the suites

| Name | Stream |
|---|---|
| `presented` | The world leaf's set `presented`, its small world of rules version 10. Well formed; `standin` with a presentation on every request, one request in seven forged, and checkouts that failed (`NC-GYM-CARD-PROOF-1384`) |
| `hostile-presented` | `presented` with every mutation kind of version 10 (`mutation_kinds(10)`) applied once (`NC-GYM-CARD-PROOF-1385`) |
| `hostile-presented-<kind>` | `presented` with one of the eleven kinds that version 6 does not have, applied three times (`NC-GYM-CARD-PROOF-1386`) |

What `presented` has to hold is required by the world leaf (`../world/world-design.md` §15.2). `hostile-presented` has a floor of its own, found from the records alone: a malformed leg, a contradiction, a request whose legs differ, and a genuine request behind a refused one with its number (`NC-GYM-CARD-PROOF-1387`).

| Suite | `fast` | `release` adds |
|---|---|---|
| `oracle` | `presented`, `hostile-presented`, every barrier (`NC-GYM-CARD-PROOF-1388`); the front cases and the comparison of versions 6 and 10 (§17.3) | each `hostile-presented-<kind>`, every barrier (`NC-GYM-CARD-PROOF-1389`) |
| `invariants` | `presented`, `hostile-presented` (`NC-GYM-CARD-PROOF-1390`) | each `hostile-presented-<kind>` |
| `kills` | the stream of the front case F27, with the fixed plans and `F27-aimed` (§17.3) | `presented`: 3 seeds with 25 kills each (`NC-GYM-CARD-PROOF-1391`) |
| `matrix` | `presented`, 25 cells: the note of `card.edge` crosses to other threads (`NC-GYM-CARD-PROOF-1392`) | `presented` in full |
| `determinism` | — | `presented` (`NC-GYM-CARD-PROOF-1393`) |

`long` adds nothing, and the other suites run no version-10 stream. `matrix` and `determinism` are shown able to fail with an output in which one approval has another `presentation` (`NC-GYM-CARD-PROOF-1394`). No version-10 stream has goldens or texts.

**The suite counts what it refused.** `attack oracle` counts over its version-10 streams the refused requests that credit or the network would have approved: it gives the same stream to a second oracle whose requests all count as proven. When it finds none in time, or none late, the suite fails, whatever the comparisons say (`NC-GYM-CARD-PROOF-1395`).

**The account must not notice.** Over the same streams the suite takes the refused legs out and runs the rest. Tables at every barrier, egress and the other dead letters must be those of the whole stream, for the pipeline and for the oracle, each by itself (`NC-GYM-CARD-PROOF-1388`).

### 17.3 Front cases

The worked examples of `../rules/front-of-path-examples.md` are cases of `attack oracle`, at every scale. F13, F14, F30 and F31 are tables of legs, bytes and parameters, and are asked of the two programs directly (`NC-GYM-CARD-PROOF-1403`). The others are one stream each, F29 at rules version 6 and all others at 10, so the suite has **31 front cases** and fails when it ran another number (`NC-GYM-CARD-PROOF-1398`).

- **Streams.** The attack writes each stream itself, as for the stand-in cases of §9.8, CHECKPOINTs included, with a manifest of kind `edited`.
- **Pipeline and oracle** must agree on both sinks and, at every barrier, on every slot (`NC-GYM-CARD-PROOF-1399`), and no invariant may be violated (`NC-GYM-CARD-PROOF-1400`).
- **The stated values.** The pipeline and the oracle are each held by themselves to the values of the example (`NC-GYM-CARD-PROOF-1401`). The check is shown able to fail for each value (`NC-GYM-CARD-PROOF-1402`).

**The keyed value.** Two programs compute it, and both could be wrong in the same way. So each is held by itself to something it did not make:

| Held to | What it shows |
|---|---|
| RFC 4231, test cases 1 to 7 (`NC-GYM-CARD-PROOF-1404`) | the hash and the keyed construction, for keys shorter and longer than a block, and for messages of up to 152 bytes. No case has a key of exactly 64 bytes; the key of the card year has 32 |
| the 60 messages and values of `gym/card-year/third-model/front-of-path/vectors.json` (`NC-GYM-CARD-PROOF-1405`) | key and cut to eight bytes, by two further programs |
| the two records of F30 (`NC-GYM-CARD-PROOF-1403`) | which record byte stands where in the message |
| a chip record whose value has each of its 64 bits inverted in turn, as `AUTH_DECIDE` and as `AUTH_RECORD` (`NC-GYM-CARD-PROOF-1406`) | that all eight bytes are compared, on both legs |

**Versions 6 and 10.** A request that is not refused moves no cent (`NC-GYM-CARD-RULES-FRONT-003`). The suite makes `presented` with nothing forged and no authentication that fails, runs it at version 10, and runs the version 6 stream of the same parameters at 6. Pipeline and oracle must each give the same tables but for `presentation` and `RUN_TAG`, the same dead letters, and the same egress but for payload bytes `20..32` and the CRC (`NC-GYM-CARD-PROOF-1407`). The check is shown able to fail with `presented` itself (`NC-GYM-CARD-PROOF-1408`).

**Single steps.** A test hands every record of the front cases and of `hostile-presented` to `card.edge` alone and compares the whole table and the record: nothing may have changed but `op_scratch[0]` of an authorization leg that passed (`NC-GYM-CARD-PROOF-1409`). The three later operators get every authorization leg with `op_scratch[0]` 0, 3, 4 and 255 as well, and must answer it as they do with a right note, and store the result 3 for the record leg (`NC-GYM-CARD-PROOF-1410`).

**A kill between the legs: `F27-aimed`.** At every scale `attack kills` makes a run of explicit plans over the stream of F27, with these lives killed in this order (`NC-GYM-CARD-PROOF-1411`):

| Kill | What the next life must do |
|---|---|
| right after the commit between the two legs | answer the genuine message with the number of a refusal it has not seen, and store the presentation of both record legs |
| when the handler returns from the TICK of 1 January 10:00 | the same again: both were in memory only |
| right after the commit that follows that TICK | keep both approvals, with `presentation` 33 and 34 |

Sinks and every barrier are compared with the oracle. The image that the second life begins with must hold no trace of request 0, a log entry for request 1 and an approval without a record leg, and the DLQ one record, or the kill has shown nothing (`NC-GYM-CARD-PROOF-1412`). The kills over version-10 streams are counted on lines of their own (`NC-GYM-CARD-PROOF-1413`).

### 17.4 Invariants

| Invariants | Need | Evaluated |
|---|---|---|
| VF1 | one image | at every barrier of any version-10 stream (`NC-GYM-CARD-PROOF-1414`) |
| VF2, VF3, VF4 | an image and the ingress | at every barrier, for a run directory (`NC-GYM-CARD-PROOF-1415`, `NC-GYM-CARD-PROOF-1416`) |

V13 has another form at version 10 (`NC-GYM-CARD-PROOF-1417`). What cannot be judged is named as skipped (`NC-GYM-CARD-PROOF-1418`), and below version 10 none of the four is named (`NC-GYM-CARD-PROOF-1419`). Byte 1 of an approval is a reserved byte there, for `check` (`NC-GYM-CARD-PROOF-1420`) and for `compare` (`NC-GYM-CARD-PROOF-1433`).

For these three the checker finds out itself which legs are accepted, and computes evidence values for it. It uses the function of module `wire`, so an error there is not found by them. The oracle is what finds it.

In each image below one field is another one than the example gives, and every other byte is right. The image is the last of the example. The checker must report the invariants of the row and nothing else (`NC-GYM-CARD-PROOF-1421`):

| Image | Slot and field | Right | Planted | Judged with | Reported | The wrong rule behind it |
|---|---|---|---|---|---|---|
| F27, at the listed CHECKPOINT | 7, `presentation` | 0 | 33 | — | VF1 | the decision leg writes the approval |
| F05 | 7, `presentation` | 67 | 0 | — | VF1 | the record leg does not store it |
| F05 | 7, `presentation` | 67 | 35 | — | VF1 | a swipe is proven |
| F05 | 7, `presentation` | 67 | 195 | — | VF1 | bit 7 is used |
| F05 | 7, `presentation` | 67 | 71 | — | VF1 | a seventh mode |
| F05 | 7, `presentation` | 67 | 99 | — | VF1 | a refused leg is stored |
| F05 | 7, `presentation` | 67 | 68 | its ingress | VF3 | the mode is another one |
| F11 | 7, `response` | 15 | 8 | its ingress | VF2 | a refused request is answered |
| F05 | 1, `network_next` | 2 | 3 | its ingress | VF4, VS1 | the network counts a refused request |

The rows with 68 and with a `response` of 8 are given to the checker without the ingress as well, and it must then report nothing (`NC-GYM-CARD-PROOF-1422`): one table does not show who sent what.

### 17.5 Claims

| Id | Claim | Attacks |
|---|---|---|
| F1 | At rules version 10 a request whose evidence value is wrong or missing, or whose presentation contradicts itself, is never approved, by the issuer or by the network, and changes no byte of the account, so that no number of such requests keeps the cardholder from being answered; a request that proves nothing is approved on credit and recorded as claimed; every approval keeps how it was presented, across a kill as well | the front cases, each stopped and resumed; `presented` and `hostile-presented` with their floors; the refusals counted against an oracle without the check; the same streams without the refused legs; F32 and F33; the vectors and the 64 bits; VF1 to VF4; `F27-aimed` and, from the scale `release` on, seeded kills over `presented` |

Not attacked, or known to be false:

| Id | Claim | Why not |
|---|---|---|
| — | The evidence value protects a payment | **False**. The key is printed in the rules. The value exists so that a request can be wrong |
| — | The evidence value is that of a chip card, or follows EMV | Not claimed. It is made in this house, and its layout with it |
| — | A forged request is found | **False** for one that only claims. It is approved and recorded as claimed, and no program here can tell it from a genuine one (F11) |
| — | A value that is right by accident is noticed | **False**, and not testable: one guess in 2^64 |
| — | A replayed request is found by a counter of the card | Not claimed. The request number and the decision log stop a repeat (`../rules/front-of-path-design.md` §4) |
| — | The check takes the same time for every value | Not claimed. The key is no secret |
| — | A stranger cannot lock a cardholder out | **False** for one who only claims. Sixteen typed requests above the credit silence the account until the next settlement step (F34), one with the last request number does so for the rest of the run (F35), and a request limit can be used up (F20) |
| — | An issuer sees that somebody guesses | Not claimed. Refused requests are counted nowhere. They stand in the dead letters, under the reason of malformed legs |
| — | Version 10 under storage faults, lost writes, failed calls, exhaustive kills, the engine attacks and kills from outside | **Not attacked**. `sim`, `power`, `errors`, `barriers`, `engine` and `external` run no version-10 stream |
| — | A year that changes into version 10 | Not claimed: a program refuses it |
| — | What the evidence value costs | **Not measured** (§17.6) |

**How a pass could mean nothing.** Four ways are new:

| The empty pass | Prevention |
|---|---|
| No request in the stream is forged, so a program that never compares agrees everywhere | the floor of `presented`, the count of refusals that credit or the network would have approved (§17.2), and the mutant *Every value is right* |
| Generator and pipeline share the function that computes the value, so both have one error | the oracle's own hash, the vectors of an RFC, and the bytes of F30 |
| Every request is refused, for a value that is wrong everywhere, and all three programs agree | the floor asks for proven requests that were approved, and F30 for two given records that are emitted |
| A refused request changes a counter, and the next settlement step clears it before a barrier shows it | F02, F19 and F23 state the counters in the open window, and the suites run front cases with a CHECKPOINT at each row of state |

### 17.6 What the evidence value costs: measurement P7

A version-10 authorization asks for two evidence values, four blocks of SHA-256, on top of what version 6 does. How much that is in a run is not known until it is measured, and no document of the card year states a figure for it before.

`card-year measure --evidence` makes the measurement (`NC-GYM-CARD-PROOF-1423`). It takes the set of `--world` at version 10 with `forged_permille` and `authentication_failed_permille` 0, and compares three programs over it:

| | Program | Stream |
|---|---|---|
| a | the pipeline | version 10 |
| b | the pipeline, with a `card.edge` that takes every value present for correct and computes none | the same bytes |
| c | the pipeline | the version 6 stream of the same parameters, which has the same purchases, answers and clearings |

Nothing in the stream is forged, so (a) and (b) must have the same digest. When they do not, the measurement is a failure and nothing is written (`NC-GYM-CARD-PROOF-1424`). The `card.edge` of (b) is part of module `proof` and can be reached by no other command (`NC-GYM-CARD-PROOF-1425`).

- **Numbers.** Authorizations per second as P1 and decision latency as P2(a), for each of the three, the runs taken in turn a, b, c, a, b, c, …, at least three of each, with median, minimum and maximum. The difference of (a) and (b) is the check; that of (a) and (c) is all that version 10 adds.
- **One value.** The time of one evidence value, from a loop over the authorization legs of the stream without a pipeline, with the number of legs beside it.
- **Where it goes.** Into `gym/card-year/RESULTS.md`, as `### P7: the evidence value` in the section of its world, with the platform, the processor's SHA instructions, present or not, the load and the revision like every other measurement there (`NC-GYM-CARD-PROOF-1426`). Until such a section exists, `RESULTS.md` says that P7 is not measured (`NC-GYM-CARD-PROOF-1427`).

A figure from one machine says nothing about another. Whether the processor has SHA instructions is part of the figure, because the hash uses them where they exist.

### 17.7 Mutants and allocations

The mutants of the presentation are made in `card.edge`, in the operators after it and in the function for the value (`NC-GYM-CARD-PROOF-1428`). "F" names a front case:

| Mutant | Caught by |
|---|---|
| Every value is right | F24 |
| The first four bytes are compared | F10 |
| The last bit is not compared | F10 |
| The value is the end of the hash | F20 |
| The value stands in the record the other way round | F20 |
| The label is always CARD | F06 |
| The label is of no matter | F07 |
| The mode is not in the message | F20 |
| The authentication is not in the message | F20 |
| The account is not in the message | F20 |
| The request number is not in the message | F20 |
| The merchant is not in the message | F20 |
| The amount is not in the message | F20 |
| Account and approval slot are exchanged | F20 |
| The amount has its first byte last | F20 |
| The category is in the message | F20 |
| `secondary_value` is left off the end | F20 |
| The key is hashed first | F20 |
| A wrong value is a claim | F24 |
| A missing value is a claim | F05 |
| A swipe with a value is a claim | F14 |
| A value of zero counts as absent | F14 |
| A request without proof is refused | F11 |
| An authentication without a result is refused | F06 |
| A chip with an online authentication is proven | F13 |
| A mode of 0 is a claim | F28 |
| The two kept bytes are not read | F14 |
| A value without its bit is not read | F14 |
| The bytes behind the value are not read | F14 |
| Version 6 reads the presentation | F29. The invariant checker misses it |
| A refused request is answered with 8 and counted | F24 |
| Only a request in time is checked | F24 |
| Only a late request is checked | F25 |
| Only the decision leg is checked | F24 |
| Only the record leg is checked | F24 |
| A leg without a route is not checked | F17 |
| An account that is not open is not checked | F17 |
| A refused leg is dropped without a trace | F24. The invariant checker misses it |
| A refused request raises `network_next` | F32 |
| A refused request raises `window_next` | F24 |
| A refused request takes a log entry | F10 |
| A refused request is counted by the request limit | F19. The invariant checker misses it |
| A refused late request is counted by the network | F21 |
| Beyond the log a refused late request is counted by the network | F23. The invariant checker misses it |
| A refused request is held in the window | F05. The invariant checker misses it |
| A refused request takes the approval | F24 |
| A refused record leg withdraws the approval | F15 |
| A refused request is emitted | F24 |
| The approval keeps no result | F11 |
| Bit 7 says that a value was there | F08 |
| Authentication and result change places | F11 |
| A second record leg is stored | F16 |

The mutant *Only a request in time is checked* is run over `presented` with the clause on late requests of §17.2 taken out as well, to show that the comparison finds it without the count (`NC-GYM-CARD-PROOF-1429`). The rows marked as missed are run on the checker with the ingress at hand, and it is expected to stay silent (`NC-GYM-CARD-PROOF-1430`).

The allocation test of §11.4 also runs `presented`, in the partitions `4` and `1,1,1,1` with verification on and off (`NC-GYM-CARD-PROOF-1431`). One defective subject is added to its table (`NC-GYM-CARD-PROOF-1432`):

| Id | Defect | Finding |
|---|---|---|
| D38 | `card.edge` allocates once, at the first authorization leg whose value it computes, over `presented`; in both partitions, verification on | one allocation, of `card.edge`, at that record |

### 17.8 The oracle

The oracle accepts `R = 10` with the parameters of version 6 (`NC-GYM-CARD-PROOF-1396`). It has the key as a constant of its own and a SHA-256 written from RFC 6234, which restates FIPS 180-4, since it may depend on no crate (`NC-GYM-CARD-PROOF-1397`). `gym/card-year/third-model/front-of-path/evidence_b.py` shows that this is some forty lines. Like every version of it, it is written from the rules leaf alone, without a look at module `wire`.

### 17.9 Decisions & Alternatives

| Decision | Chosen | Alternatives | Reason |
|---|---|---|---|
| **The oracle's hash** | Written by hand, held to RFC 4231 | The crate `sha2` for both | The rule that the oracle shares nothing with the pipeline has no exception for a hash. A shared one would hide an error in how it is called, not in the hash |
| **The count against an oracle without the check** | In `attack oracle`, over all version-10 streams | Only the floor of the set | The floor belongs to one set. The streams of a suite can change without it |
| **`presented` in `matrix`** | At `fast` as well | From `release` on | It is the first note of `card.edge` that another operator reads, and the first well-formed stream with dead letters. An error in handing over a note or a tombstone shows only with more than one thread |
| **Measuring the cost** | Three programs over one course of events | The time of one hash, multiplied | A block in a loop is hot in the cache and says little about a pipeline |
| **`(b)` of P7** | A `card.edge` of module `proof` | A switch on the pipeline | A switch that turns the check off has no place in the program that is attacked |
