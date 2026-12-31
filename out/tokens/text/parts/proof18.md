## 18. Rules Version 12: Tokens and Virtual Card Numbers

What this document says of a version-10 stream or image holds for one of version 12 as well, with what this section adds. A *version-12 stream* is one whose manifest gives rules version 12 (`../rules/tokens-design.md`). *Number*, *class*, *token*, *virtual card* and *good* are the words of §1 and §5.1 there; a *credential word* is `token_1`, `token_2` or `card_word` of an AUTH slot.

Two questions are new. Does an amount leave the virtual card exactly once, for an approval and for nothing else, across a kill as well? And do the operators, whose masks no longer stop them, leave alone what is not theirs?

### 18.1 Commands

- `--rules-version 12` makes a stream of version 12 (`NC-GYM-CARD-PROOF-1434`), and a set of a lower version gets the world leaf's defaults for what it lacks (`NC-GYM-CARD-PROOF-1436`). The seven settings of `../world/world-design.md` §16.1 have flags from `--wallet-permille` to `--number-misuse-permille`, which are usage errors at every other version (`NC-GYM-CARD-PROOF-1435`).
- `run` prints `DECLINED_CREDENTIAL` and `DECLINED_CONTROL` on the line `responses`, between `STANDIN_DECLINED` and `UNLOGGED` (`NC-GYM-CARD-PROOF-1437`), and after the line `presentations` one line `credentials` with the number of credential words that are active and ended, and the sum of `card_left` (`NC-GYM-CARD-PROOF-1438`). `report decisions` prints codes 9 and 10 by their names (`NC-GYM-CARD-PROOF-1439`). Below version 12 no text names any of these or one of the invariants VT1 to VT7 (`NC-GYM-CARD-PROOF-1440`).
- No text says which number an approval came under. The table does not hold it (`../rules/tokens-design.md` §9).
- A statement line is that of version 10.
- Version 12 is a version for a whole run. `--apply-rules` with another version is refused over a version-12 stream, and 12 over any other (`NC-GYM-CARD-PROOF-1441`).

### 18.2 Streams in the suites

| Name | Stream |
|---|---|
| `credentialed` | The world leaf's set `credentialed`, its small world of rules version 12. Well formed; `presented` with fewer forgeries, tokens and a virtual card on most accounts, and requests that carry a number that is not good (`NC-GYM-CARD-PROOF-1442`) |
| `hostile-credentialed` | `credentialed` with every mutation kind of version 12 (`mutation_kinds(12)`) applied once (`NC-GYM-CARD-PROOF-1443`) |
| `hostile-credentialed-<kind>` | `credentialed` with one of the nine kinds that version 10 does not have, applied three times (`NC-GYM-CARD-PROOF-1444`) |

What `credentialed` has to hold is required by the world leaf (`../world/world-design.md` §16.2).

| Suite | `fast` | `release` adds |
|---|---|---|
| `oracle` | `credentialed`, `hostile-credentialed`, every barrier (`NC-GYM-CARD-PROOF-1445`); the credential cases and the comparison of versions 10 and 12 (§18.3) | each `hostile-credentialed-<kind>`, every barrier (`NC-GYM-CARD-PROOF-1446`) |
| `invariants` | `credentialed`, `hostile-credentialed` (`NC-GYM-CARD-PROOF-1447`) | each `hostile-credentialed-<kind>` |
| `kills` | the streams of T19 and T20, with the fixed plans and `T19-aimed` (§18.3) | `credentialed`: 3 seeds with 25 kills each (`NC-GYM-CARD-PROOF-1448`) |
| `matrix` | `credentialed`, 25 cells: the note for a bad token crosses to other threads (`NC-GYM-CARD-PROOF-1449`) | `credentialed` in full |
| `determinism` | — | `credentialed` (`NC-GYM-CARD-PROOF-1450`) |

`long` adds nothing, and the other suites run no version-12 stream. No version-12 stream has goldens or texts.

**The suite counts what it refused.** `attack oracle` counts over its version-12 streams the requests that got code 9 or 10 and that the oracle approves when the same request carries no number. When it finds none with 9 in time, none with 9 late or none with 10, the suite fails, whatever the comparisons say (`NC-GYM-CARD-PROOF-1451`).

### 18.3 Credential cases

The worked examples of `../rules/tokens-examples.md` are cases of `attack oracle`, at every scale. T29, T36, T37, T39 and T40 are tables of pairs, legs, records, parameters and bytes, and are asked of the two programs directly (`NC-GYM-CARD-PROOF-1457`). The others are one stream each, T38 at rules version 10 and all others at 12, so the suite has **35 credential cases** and fails when it ran another number (`NC-GYM-CARD-PROOF-1453`).

- **Streams.** The attack writes each stream itself, as for the stand-in cases of §9.8, with a manifest of kind `edited`. At a row that says the process is killed and resumed, the life ends there and the next begins from the last image.
- **Pipeline and oracle** must agree on both sinks and, at every barrier, on every slot, and no invariant may be violated (`NC-GYM-CARD-PROOF-1454`).
- **The stated values.** The pipeline and the oracle are each held by themselves to the values of the example (`NC-GYM-CARD-PROOF-1455`). The check is shown able to fail for each value (`NC-GYM-CARD-PROOF-1456`).

**Known tables.** The streams and tables of `gym/card-year/third-model/tokens/vectors.json`, made by two further programs, are given to the pipeline and to the oracle (`NC-GYM-CARD-PROOF-1458`).

**Versions 10 and 12.** A stream without a number and without a `CREDENTIAL` gives the same at both versions, byte for byte (`NC-GYM-CARD-RULES-TOKEN-004`). The suite runs `presented` and `hostile-presented` with manifests that give version 12, and compares with the runs at version 10 (`NC-GYM-CARD-PROOF-1459`). The check is shown able to fail with `credentialed` against itself without its numbers (`NC-GYM-CARD-PROOF-1460`).

**Single steps.** From version 12 on the masks let `card.network` write where an approval keeps its state and its hold, and `card.issuer` where a LEDGER slot keeps a late fee (`../engine/engine-design.md` §12.1). Ownership verification is silent about both. So a test hands records to one operator at a time and compares all 64 bytes of the slot:

| Records | Slot before | What may differ after |
|---|---|---|
| every record of the credential cases and of `hostile-credentialed`, to each operator in the state the stream has reached | as the run has it | what the lines of the operator name for that kind (`NC-GYM-CARD-PROOF-1461`) |
| the single records below, to each operator, with the slot of each kind that they may address and each that they may not | each of the three contents below | the same; bytes `48..64` in an AUTH slot alone (`NC-GYM-CARD-PROOF-1462`) |

The second line calls the operator without `card.edge` in front, since a mask is a promise about every record. Its records and contents are chosen so that an operator which forgets to ask for the kind of its slot is seen:

- **Records.** One of each kind 1 to 7; the issue and the end of a first token, of a second token and of a reusable virtual card of 10,000 cents; and an `AUTH_DECIDE` over 100 cents, request 0, checkout with the correct value, with the number of the virtual card, once in time and once late.
- **Notes.** Nobody has written `op_scratch` before a single record, so the test writes what the operators in front would have left. For an `AUTH_DECIDE` that is `op_scratch[0]` 1 where it proves itself and 2 where it only claims; for `card.issuer` also `op_scratch[1]` 1 in time and 4 late, and `op_scratch[2]` 1. Both purchases by the virtual card prove themselves. With zeros there `card.issuer` logs code 4 or 5 and approves nothing, and the purchase shows nothing over any content.
- **Contents.** *Full*: 64 bytes of which none is zero. *Open with numbers*: the AUTH slot of an open account with an `open_to_buy` of 1,000,000 and nothing logged, with both tokens and that virtual card active through month 3. *Open without numbers*: the same with `48..64` zero.

The first content alone would show little. An issue does nothing where the state is not 0, and a purchase by a virtual card seldom passes all its tests over bytes without meaning. The third shows an issue that lands in a wrong slot, the second an end and a purchase.

**Four defective operators** have to be found, and ownership verification finds none of them (`NC-GYM-CARD-PROOF-1463`). A `card.network` that also sets byte 48, and a `card.issuer` that also sets byte 56, of the APPROVAL slot that an `AUTH_RECORD` addresses fail the first line of the table. A `card.network` and a `card.issuer` that apply the rules for `48..64` to whatever slot they are handed fail the second, that `card.issuer` by an issue or an end and by the purchase in time as well.

**A kill around the money: `T19-aimed`.** At every scale `attack kills` makes a run of explicit plans over the stream of T19, with these lives killed in this order (`NC-GYM-CARD-PROOF-1464`):

| Kill | What the next life must do |
|---|---|
| right after `card.issuer` returns from request 1 | approve it again and take its 4,000 again, once: both were in memory only |
| inside the second commit, before its header is written | the same |
| right after that commit | decline request 2, since `card_left` is 0 |

Sinks and every barrier are compared with the oracle. The images that the second and the third life begin with must hold a `card_left` of 4,000, and the last one of 0, or the kills have shown nothing (`NC-GYM-CARD-PROOF-1465`). The kills over version-12 streams are counted on lines of their own (`NC-GYM-CARD-PROOF-1466`).

### 18.4 Invariants

| Invariants | Need | Evaluated |
|---|---|---|
| VT1, VT5 | one image | at every barrier of any version-12 stream, VT5 where the barrier is clean (`NC-GYM-CARD-PROOF-1467`) |
| VT6 | two images | wherever V18 is (`NC-GYM-CARD-PROOF-1468`) |
| VT2, VT3, VT4, VT7 | an image, the ingress and the egress | at every barrier, for a run directory (`NC-GYM-CARD-PROOF-1469`) |

V13 and VS5 have another form at version 12 (`NC-GYM-CARD-PROOF-1470`). What cannot be judged is named as skipped (`NC-GYM-CARD-PROOF-1471`), and below version 12 none of the seven is named (`NC-GYM-CARD-PROOF-1472`). Bytes `48..64` of an AUTH slot are reserved there, for `check` and for `compare` (`NC-GYM-CARD-PROOF-1473`).

In each image below one field is another one than the example gives, and every other byte is right. The image is the last of the example. The checker must report the invariant of the row and nothing else (`NC-GYM-CARD-PROOF-1474`):

| Image | Slot and field | Right | Planted | Judged with | Reported | The wrong rule behind it |
|---|---|---|---|---|---|---|
| T01 | 1, `token_1` | `0x69` | `0x61` | — | VT1 | a kind without a state |
| T01 | 1, `token_1` | `0x69` | `0x7c` | — | VT1 | a virtual card in a token's place |
| T10 | 1, `card_word` | `0x6c` | `0x4d06c` | — | VT1 | a merchant on a kind that has none |
| T10 | 1, `card_left` | 0 | 100,000,000 | — | VT1 | the amount falls below zero, or a limit is too large |
| T33 | 1, `card_word` | `0x54` | `0x4c` | — | VT5 | a virtual card has no last month |
| T06 | 1, `token_1` | `0x69` | `0x71` | its ingress | VT2 | a number ends for no reason |
| T15 | 1, `card_word` | `0x4d06e` | `0x4e06e` | its ingress | VT2 | the lock is on another merchant |
| T10 | 1, `card_left` | 0 | 1 | its ingress | VT3 | the last approval took a cent too few |
| T12 | 1, `card_word` | `0x75` | `0x6d` | its ingress | VT3 | a single use does not end |

The rows marked "its ingress" are given to the checker without it as well, and it must then report nothing (`NC-GYM-CARD-PROOF-1475`): one table does not show an amount that is wrong by a cent.

### 18.5 Claims

| Id | Claim | Attacks |
|---|---|---|
| T1 | At rules version 12 a request that carries a number is approved only when the number is good in that place, a virtual card's amount leaves it once for each approval and for nothing else, a single-use card is approved once, a number that has ended is never good again, and all of this holds across a kill; a stream without numbers gives what version 10 gives | the credential cases, those with a kill stopped and resumed; `credentialed` and `hostile-credentialed` with their floors; the refusals counted against the same requests without a number; the pairs of T29; VT1 to VT7; the single steps; `T19-aimed` and, from the scale `release` on, seeded kills over `credentialed` |

Not attacked, or known to be false:

| Id | Claim | Why not |
|---|---|---|
| — | A token hides the card's number | **False**. Every leg names the account, and the token is computed from it. The pipeline checks a number and replaces nothing |
| — | The controls of a virtual card bind whoever knows its number | **False**. A request that leaves the number out is one by the card itself (T34) |
| — | The numbers, or the way they are computed, are those of a real token service | Not claimed. They are made in this house |
| — | A lost or late `CREDENTIAL` is noticed | **False**. It carries no counter |
| — | An approval says which number it came under | **False**. The ingress says it |
| — | Two legs with different numbers are noticed | **False** (T35) |
| — | An observer of the answers can tell a late virtual card from the limits of the network | **False** by rule: both are code 7 (T25) |
| — | A charge above the limit of a virtual card is refused | **False** by rule: the limit binds approvals (T23) |
| — | Version 12 under storage faults, lost writes, failed calls, exhaustive kills, the engine attacks and kills from outside | **Not attacked**. `sim`, `power`, `errors`, `barriers`, `engine` and `external` run no version-12 stream |
| — | A year that changes into version 12 or out of it | Not claimed: a program refuses it |
| — | What the numbers cost | **Not measured**. A check digit and a division for each leg |

**How a pass could mean nothing.** Four ways are new:

| The empty pass | Prevention |
|---|---|
| No request with a number is refused for it, or none that would have been approved without it | the floor of `credentialed`, and the count of §18.2 |
| Every number is refused, for a check digit that is wrong everywhere, and all programs agree | the known bytes of T40, and approvals with each of the seven kinds in the floor |
| The generator and the pipeline share the function that makes numbers | the oracle has its own, and T36 and T40 hold both to numbers worked by hand |
| Ownership verification passes because the masks allow the wrong write | the single steps, with two defective operators for each of the two masks |

### 18.6 Mutants and allocations

The mutants are made in `card.edge`, `card.network`, `card.issuer`, `card.limit`, settlement and the function for numbers (`NC-GYM-CARD-PROOF-1476`). "T" names a credential case:

| Mutant | Caught by |
|---|---|
| The check digit is of no matter | T36 |
| The first digit is of no matter | T36 |
| The check digit counts from the other end | T01 |
| The card's own number may stand on a leg | T36 |
| A number of another account is good | T36 |
| Version 10 reads numbers | T38 |
| A second issue replaces the first | T06 |
| An issue revives an ended number | T05 |
| An end before the issue does nothing | T05 |
| An end forgets what the number was | T24 |
| An end takes the amount left | T06 |
| An account that is not open has no numbers | T30 |
| An issue whose month is over does nothing | T32 |
| The amount of a token is of no matter | T37 |
| The amount of an end is of no matter | T37 |
| Every kind fits every class | T37 |
| A merchant on any kind | T37 |
| The greatest merchant is one too low | T37 |
| A token is good at every entry mode | T03 |
| A wallet is good at a chip reader too | T02 |
| A stored token is good at every merchant | T02 |
| Twenty bits of the merchant are compared | T02 |
| A virtual card can be read by a terminal | T26 |
| A virtual card is good online only | T34. The invariant checker misses it |
| The network leaves a bad token to the late issuer | T09 |
| A bad token gets the code of the network's limits when late | T09. The invariant checker misses it |
| The open account comes before the number | T27. The invariant checker misses it |
| A request with a number needs no value | T08 |
| A number that is not good is answered before the value is tested | T09. The invariant checker misses it |
| The number comes before the route | T29 |
| The network answers for a virtual card | T18. The invariant checker misses it |
| The network has a code of its own for a virtual card | T25. The invariant checker misses it |
| The network says that the issuer is out of reach | T25. The invariant checker misses it |
| The network sees that a virtual card has ended | T25. The invariant checker misses it |
| The last cent cannot be spent | T23. The invariant checker misses it |
| The limit holds for each request alone | T23 |
| The amount falls in the settlement step | T11 |
| A declined request uses the card up | T16 |
| A repeat uses the card up again | T16 |
| A request beyond the log uses the card up | T18 |
| A single use ends with the first request, not the first approval | T34 |
| A single use does not end | T12 |
| A single use at one merchant does not end | T15 |
| A single use takes the amount left | T12 |
| A card without money ends | T19 |
| The merchant lock is forgotten | T15 |
| The merchant lock does not hold for a single use | T15 |
| Another merchant is a number that is not good | T15. The invariant checker misses it |
| The controls come before the open account | T29 |
| The controls come before the request limit | T14. The invariant checker misses it |
| The funds come before the controls | T29 |
| A bad number is not counted by the request limit | T28 |
| A virtual card that the network declines is not counted by the request limit | T28. The invariant checker misses it |
| `window_next` stays at a bad number | T35 |
| `network_next` stays at a bad number | T09 |
| A bad number takes no log entry | T03. The invariant checker misses it |
| A bad token uses the limits of the network | T07 |
| A lower charge gives the card the rest back | T21 |
| A hold that ends gives the card its amount back | T22 |
| The number ends when its last month begins | T33 |
| Months are counted from the first day of the run | T33 |
| The number ends only in the step at the turn of the month | T31 |
| An ignored TICK ends numbers too | T32. The invariant checker misses it |
| A virtual card has no last month | T33 |
| The last month takes the amount left | T33 |
| The date of a request ends the number | T31. The invariant checker misses it |
| The pipeline puts the card in the token's place | T40 |
| The number is not in the message | T01 |
| A value made for the card is good for its token | T08 |

The rows marked as missed are run on the checker with the ingress at hand, and it is expected to stay silent (`NC-GYM-CARD-PROOF-1477`). T29 is a table of answers and no stream, so its rows have no mark. Two of them pass every invariant too: the number before the route, and the funds before the controls.

The allocation test of §11.4 also runs `credentialed`, in the partitions `4` and `1,1,1,1` with verification on and off (`NC-GYM-CARD-PROOF-1478`). One defective subject is added to its table (`NC-GYM-CARD-PROOF-1479`):

| Id | Defect | Finding |
|---|---|---|
| D39 | `card.network` allocates once, at the first `CREDENTIAL` it applies, over `credentialed`; in both partitions, verification on | one allocation, of `card.network`, at that record |

### 18.7 The oracle

The oracle accepts `R = 12` with the parameters of version 10 and refuses accounts that need a ninth digit (`NC-GYM-CARD-PROOF-1452`). It makes numbers and check digits with code of its own, written from the rules leaf.

### 18.8 Decisions & Alternatives

| Decision | Chosen | Alternatives | Reason |
|---|---|---|---|
| **What holds the wider masks** | A test of single steps, with two defective operators for each mask | A mask for each slot kind in the engine; nothing beyond the comparison with the oracle | The engine knows no slot kinds. The comparison sees a wrong byte at the next barrier, and only when a stream leads there; the test names the operator and the record, for every kind |
| **The kill inside `card.issuer`** | Aimed at the approval of T19 | Seeded kills alone | Between the approval and the commit lie few storage calls, and a drawn kill seldom lands there |
| **No text about numbers of approvals** | Left out | `report` reads the ingress for it | A report is made from an image. A second source would need the input at hand |
| **No measurement** | None | A P8 beside P7 | The check is a few instructions beside four blocks of SHA-256, and P7 carries the whole of an authorization |
