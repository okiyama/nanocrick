## 19. Rules Version 20: Limits by Entry Method, and Giving Back

What this document says of a version-12 stream or image holds for one of version 20 as well, with what this section adds. A *version-20 stream* is one whose manifest gives rules version 20 (`../rules/entry-limits-design.md`). *Limited*, *ceiling*, *points*, *cost*, *marked* and *amount left* are the words of §1 there.

Three questions are new. Is a claimed request refused by a limit that nothing else would have refused? Do the points survive a kill, and are they paid once? And does a virtual card get back exactly what was not used, once, whatever comes in which order?

### 19.1 Commands

- `--rules-version 20` makes a stream of version 20 (`NC-GYM-CARD-PROOF-1480`), and a set of a lower version gets the world leaf's defaults for what it lacks (`NC-GYM-CARD-PROOF-1482`). The ten parameters of `../world/world-design.md` §17.1 have flags from `--entry-max-swiped` to `--reusable-limit-factor`, which are usage errors at every other version (`NC-GYM-CARD-PROOF-1481`).
- `run` prints `DECLINED_ENTRY` on the line `responses`, between `DECLINED_CONTROL` and `UNLOGGED` (`NC-GYM-CARD-PROOF-1483`), and after the line `credentials` one line `entry` with the sum of `entry_points` and the number of marked approvals (`NC-GYM-CARD-PROOF-1484`). The sum `left` of the line `credentials` can be negative. `report decisions` prints code 11 by its name (`NC-GYM-CARD-PROOF-1485`). Below version 20 no text names any of these or one of the invariants VE1 to VE9 (`NC-GYM-CARD-PROOF-1486`).
- No text says which of the three causes a code 11 has. The table does not hold it (`../rules/entry-limits-design.md` §4).
- A statement line is that of version 12.
- Version 20 is a version for a whole run. `--apply-rules` with another version is refused over a version-20 stream, and 20 over any other (`NC-GYM-CARD-PROOF-1487`).

### 19.2 Streams in the suites

| Name | Stream |
|---|---|
| `limited` | The world leaf's set `limited`, its small world of rules version 20. Well formed; `credentialed` with low limits and thieves (`NC-GYM-CARD-PROOF-1488`) |
| `hostile-limited` | `limited` with every mutation kind of version 20 (`mutation_kinds(20)`) applied once (`NC-GYM-CARD-PROOF-1489`) |
| `hostile-limited-<kind>` | `limited` with one kind alone: each of the six that version 12 does not have, applied three times, kind 46 applied 150 times, and kind 18 applied 12 times (`NC-GYM-CARD-PROOF-1490`) |

What `limited` has to hold is required by the world leaf (`../world/world-design.md` §17.2).

| Suite | `fast` | `release` adds |
|---|---|---|
| `oracle` | `limited`, `hostile-limited`, every barrier (`NC-GYM-CARD-PROOF-1491`); the entry cases and the comparisons of versions 12 and 20 (§19.3) | each `hostile-limited-<kind>`, every barrier (`NC-GYM-CARD-PROOF-1492`) |
| `invariants` | `limited`, `hostile-limited` (`NC-GYM-CARD-PROOF-1493`) | each `hostile-limited-<kind>` |
| `kills` | the streams of E18 and E33, with the fixed plans and the aimed ones (§19.3) | `limited`: 3 seeds with 25 kills each (`NC-GYM-CARD-PROOF-1494`) |
| `matrix` | `limited`, 25 cells: the note of a failed entry test crosses to other threads (`NC-GYM-CARD-PROOF-1495`) | `limited` in full |
| `determinism` | — | `limited` (`NC-GYM-CARD-PROOF-1496`) |

`long` adds nothing, and the other suites run no version-20 stream. No version-20 stream has goldens or texts.

**The suite counts what it refused.** `attack oracle` counts over its version-20 streams the requests with code 11 that a second oracle in the same state approves when one limit alone is taken away: the ceilings, or the points. When it finds none for either, the suite fails, whatever the comparisons say (`NC-GYM-CARD-PROOF-1497`).

### 19.3 Entry cases

The worked examples of `../rules/entry-limits-examples.md` are cases of `attack oracle`, at every scale. E13 and E35 are tables of pairs and of parameters and are asked of the two programs directly (`NC-GYM-CARD-PROOF-1503`). The others are one stream each, E34 at rules version 12 and all others at 20, so the suite has **44 entry cases** and fails when it ran another number (`NC-GYM-CARD-PROOF-1499`). `../rules/entry-limits-waiting-examples.md` has no case.

- **Streams.** The attack writes each stream itself, as for the credential cases of §18.3. At a row that says the process is killed and resumed, the life ends there and the next begins from the last image.
- **Pipeline and oracle** must agree on both sinks and, at every barrier, on every slot, and no invariant may be violated (`NC-GYM-CARD-PROOF-1500`).
- **The stated values.** The pipeline and the oracle are each held by themselves to the values of the example (`NC-GYM-CARD-PROOF-1501`). The check is shown able to fail for each value (`NC-GYM-CARD-PROOF-1502`).

**Known tables.** The streams and tables of `gym/card-year/third-model/entry-limits/vectors.json`, made by two further programs, are given to the pipeline and to the oracle (`NC-GYM-CARD-PROOF-1504`).

**Versions 12 and 20.** Two comparisons, each byte for byte:

| Stream | Run parameters at 20 | Line |
|---|---|---|
| `presented` and `hostile-presented`, without the requests that are out of reach | the five of the limits at 0 | `NC-GYM-CARD-PROOF-1505` |
| `presented` without claims: `swipe_permille`, `keyed_permille`, `on_file_permille`, `authentication_no_result_permille` and `forged_claim_permille` 0, `authentication_permille` 1000 | the defaults | `NC-GYM-CARD-PROOF-1506` |

The first shows that a run without the limits is a run of version 12, the second that a year in which every purchase proves itself, or is refused, does not notice them. Both checks are shown able to fail with `presented` as it is and the defaults (`NC-GYM-CARD-PROOF-1507`).

**Single steps.** The two tests of §18.3 also run over the entry cases and `hostile-limited`, with what the lines of version 20 let each operator change (`NC-GYM-CARD-PROOF-1508`). They have the slots before and after each record, and so they also evaluate VE7, VE8 and VE9 for a data record, and VE7 for a TICK on every account (`NC-GYM-CARD-PROOF-1526`). `card.network` may now change byte 39, and `card.issuer` bit 7 of byte 1 of an approval.

**Kills around the points and around what comes back.** At every scale `attack kills` makes two runs of explicit plans, with these lives killed in this order (`NC-GYM-CARD-PROOF-1509`):

| Run | Kill | What the next life must do |
|---|---|---|
| `E18-aimed` | right after `card.network` returns from request 0 | approve it again and use its 2 points again, once: they were in memory only |
| | inside the commit behind request 0, before its header is written | the same |
| | right after that commit | decline request 1, since the points are used |
| `E33-aimed` | when the settlement handler returns from the TICK of 10:00 | give the 2,000 back again, once |
| | inside the commit behind that TICK, before its header is written | the same |
| | right after that commit | give nothing back a second time |

Sinks and every barrier are compared with the oracle. The images that the lives begin with must hold what the table implies, or the kills have shown nothing: for `E18-aimed` no points, no points and 2, for `E33-aimed` an amount left of 2,000, 2,000 and 4,000 (`NC-GYM-CARD-PROOF-1510`). The kills over version-20 streams are counted on lines of their own (`NC-GYM-CARD-PROOF-1511`).

### 19.4 Invariants

| Invariants | Need | Evaluated |
|---|---|---|
| VE1 | one image | at every barrier of any version-20 stream (`NC-GYM-CARD-PROOF-1512`) |
| VE6 | two images | wherever V18 is (`NC-GYM-CARD-PROOF-1513`) |
| VE2, VE3, VE4 | an image, the ingress and the egress | at every barrier, for a run directory (`NC-GYM-CARD-PROOF-1514`) |
| VE5 | an image and the ingress | the same, where the manifest is of kind `well-formed` and the barrier is clean (`NC-GYM-CARD-PROOF-1515`) |
| VE7, VE8, VE9 | the slots of an account before and after a record | in the single steps of §19.3 (`NC-GYM-CARD-PROOF-1526`) |

**The Python checker asks VE5 of more.** `entry_invariants.py` evaluates it at every barrier, clean or not, and on any stream, of each account whose legs agree. A checker written from these lines is the weaker of the two.

V13, VF1, VF3, VT1, VT3 and VT6 have another form at version 20 (`NC-GYM-CARD-PROOF-1516`). What cannot be judged is named as skipped (`NC-GYM-CARD-PROOF-1517`), and below version 20 none of the nine is named (`NC-GYM-CARD-PROOF-1518`). Byte 39 of an AUTH slot is reserved there, for `check` and for `compare` (`NC-GYM-CARD-PROOF-1519`).

In each image below one field is another one than the example gives, and every other byte is right. The image is the last of the example, whose ingress counts as well formed here. The checker must report the invariant of the row and nothing else (`NC-GYM-CARD-PROOF-1520`):

| Image | Slot and field | Right | Planted | Judged with | Reported | The wrong rule behind it |
|---|---|---|---|---|---|---|
| E03 | 1, `entry_points` | 10 | 11 | — | VE1 | the last test counts one point too few |
| E01 | 1, `card_left` | 0 | 500 | — | VE1 | an account without a virtual card gets something back |
| E02 | 14, `presentation` | 0 | 128 | — | VE1 | the mark is set by the request and not by the record leg |
| E02 | 1, `entry_points` | 29 | 28 | its ingress | VE3 | a begun request costs one point too few |
| E30 | 7, `presentation` | 198 | 70 | its ingress | VE2 | the mark is set only for a card that was issued |
| E24 | 7, `presentation` | 70 | 198 | its ingress | VE2 | the mark stands although the charge was posted first |
| E21 | 1, `card_left` | 2,000 | 2,001 | its ingress | VE5 | a cent too many comes back |
| E20 | 2, `card_left` | −500 | 0 | its ingress | VE5 | the amount stops at 0 |
| E25 | 8, `response` | 7 | 11 | its ingress | VE4 | the limits bind the network for a late issuer |

The rows marked "its ingress" are given to the checker without it as well, and it must then report nothing (`NC-GYM-CARD-PROOF-1521`): one table does not show a point or a cent that is missing.

### 19.5 Claims

| Id | Claim | Attacks |
|---|---|---|
| E1 | At rules version 20 no claimed request in time is approved above the ceiling of its entry method, those approved in a cycle cost no more than the points, a proven request meets neither, a request without a proof whose number leaps over sixteen numbers changes nothing, a virtual card has left what its limit leaves after the use of its approvals, and all of this holds across a kill; a stream without a virtual card gives what version 12 gives when the limits are off or nothing is only claimed | the entry cases, those with a kill stopped and resumed; `limited` with its floor, `hostile-limited` and its variants for one kind; the refusals counted against a run without the one limit; the pairs of E13; VE1 to VE9; both comparisons with version 12; the single steps; `E18-aimed`, `E33-aimed` and, from the scale `release` on, seeded kills over `limited` |

Not attacked, or known to be false:

| Id | Claim | Why not |
|---|---|---|
| — | A thief with a stolen number cannot get more than the points are worth | **False** across a close and while an issuer is silent. `../rules/entry-limits-design.md` §3 has the figures |
| — | The limits do not hinder the cardholder | **False**: a hundred requests of one cent lock out every claimed purchase of the cycle (E04) |
| — | A stranger without the key cannot take an account out of service | **False**: one request for every sixteen numbers that are left does it for the rest of the run, one an hour for as long as he goes on (E38) |
| — | A request that was dropped as out of reach can be seen | **False** in every image. The stream shows it, and a single step |
| — | A virtual card is a cap on what a merchant can charge | **False** by rule: E21, and one charge above an approval at any version |
| — | A copied chip is detected | **False**. No use of a card is counted |
| — | The amount left is right when the legs of a request contradict each other | **False** (E27). The outcome is defined and compared |
| — | A record leg that is missing is made good | **False** (E29) |
| — | An observer of the answers can tell why a request got 11 | **False** by rule (E08, E03) |
| — | The amounts and the count are an issuer's | Not claimed. They are made in this house |
| — | Version 20 with reversals or with clearing in parts | **Not attacked**: neither is in this tree |
| — | Version 20 under storage faults, lost writes, failed calls, exhaustive kills, the engine attacks and kills from outside | **Not attacked**. `sim`, `power`, `errors`, `barriers`, `engine` and `external` run no version-20 stream |
| — | A year that changes into version 20 or out of it | Not claimed: a program refuses it |
| — | What the limits cost | **Not measured**. A comparison and a division for each claimed request |

**How a pass could mean nothing.** Five ways are new:

| The empty pass | Prevention |
|---|---|
| Every code 11 stands where another test would have refused as well | the floor of `limited`, and the count of §19.2 |
| The points are lost at a restart, and nothing after it needs them | `E18-aimed`: request 1 is refused by the points alone |
| The amount left is right because no approval ever got anything back, or took more | the floor of `limited` for what comes back, 15 purchases that needed it; for what is taken `hostile-limited-clearing_after_expiry` and E19, E20, E21 and E31 |
| No request was ever out of reach | `hostile-limited-request_number_beyond_log`, and E36 to E39. No well-formed stream has one |
| Both programs give an approval's amount back twice, or a confirmation takes it twice | VE5, which adds up the approvals and does not follow the amount |

### 19.6 Mutants and allocations

The mutants are made in `card.network`, `card.issuer` and settlement (`NC-GYM-CARD-PROOF-1522`). "E" names an entry case:

| Mutant | Caught by |
|---|---|
| An amount at the ceiling is refused | E32 |
| A ceiling of 0 lets nothing pass | E45. The invariant checker misses it |
| There is no ceiling | E09 |
| The ceilings of keyed and on file are exchanged | E09 |
| A swiped card has no ceiling | E01 |
| An online purchase has the ceiling although it was confirmed | E01 |
| A proven request uses points | E17 |
| A late request uses points | E07. The invariant checker misses it |
| The limits bind the network when the issuer is late | E12 |
| Only an approved request uses points | E17. The invariant checker misses it |
| A request above its ceiling uses points | E14. The invariant checker misses it |
| A request that does not fit uses the points up | E08. The invariant checker misses it |
| A request with a number that was passed uses points | E08. The invariant checker misses it |
| The last point cannot be used | E18. The invariant checker misses it |
| A begun 100 dollars counts in full | E12. The invariant checker misses it |
| A request costs only its full 100 dollars | E18 |
| Every request costs one point | E18 |
| The cost is kept in one byte | E16 |
| A number that was passed is no reason | E08. The invariant checker misses it |
| A number that was passed is refused although points have no limit | E09. The invariant checker misses it |
| 0 points means that none may be used | E09. The invariant checker misses it |
| The points come back at midnight | E10 |
| The points come back in every settlement step | E19 |
| The points never come back | E10. The invariant checker misses it |
| The points of all accounts come back when one cycle closes | E10 |
| The entry limits come before the request limit | E14. The invariant checker misses it |
| The entry limits come before the open account | E13 |
| The entry limits come before the number of the virtual card | E13 |
| The entry limits come after the controls of the virtual card | E32. The invariant checker misses it |
| The entry limits come after the credit | E13 |
| A request refused by the entry limits is not counted by the request limit | E14. The invariant checker misses it |
| A request beyond the log uses no points | E11. The invariant checker misses it |
| A request to an account that is not open uses no points | E17. The invariant checker misses it |
| A virtual card that is not good uses no points | E06. The invariant checker misses it |
| A token that is not good uses points | E15. The invariant checker misses it |
| A request without a route uses points | E07. The invariant checker misses it |
| A request refused by the entry limits uses the virtual card | E32 |
| A request refused by the entry limits holds credit | E32. The invariant checker misses it |
| The mark says that the request carried any number | E15 |
| The mark comes from the request and not from the record leg | E24 |
| The mark stands also when a charge was posted first | E24 |
| A charge that has only arrived prevents the mark | E24 |
| Confirming takes the amount a second time | E33 |
| The amount left stops at 0 | E20 |
| The amount left wraps at the lowest value | E26 |
| The amount left has no upper stop | E28 |
| The amount left is read without a sign | E20 |
| Nothing comes back when the hold ends | E21 |
| Nothing comes back after a lower charge | E33 |
| A charge above the approval takes nothing more | E20 |
| A charge after the end of the hold takes nothing | E21 |
| A charge for a declined request takes nothing | E25 |
| An approval that finds its charge posted gives nothing back | E23 |
| An ended card gets nothing back | E22 |
| A single-use card is active again when it gets something back | E22 |
| An account without a virtual card is charged as well | E30 |
| A request without a proof may have any number | E36 |
| A leap of sixteen numbers and one is within reach | E36 |
| A leap of sixteen numbers is out of reach | E36 |
| A late request may have any number | E36 |
| A request refused for its presentation may have any number | E36 |
| A proven request may not have any number | E36 |
| The reach is counted from the start of the window | E36 |
| The reach is bounded only where points are limited | E45. The invariant checker misses it |
| A request out of reach is counted by the request limit | E36 |
| A request out of reach uses its points | E37. The invariant checker misses it |
| A request with 11 does not raise the number that the network keeps | E40 |
| A later record leg sets the mark | E41 |
| The hold and the charge meet the stops one after the other | E42. The invariant checker misses it |
| Nothing moves for an approval that the network gave | E43. The invariant checker misses it |
| The card gets its amount back at midnight only | E25 |

The rows marked as missed are run on the checker with the ingress at hand, and it is expected to stay silent (`NC-GYM-CARD-PROOF-1523`). Nearly all share a trait: they refuse too much, use points for other requests than the rules do, or test in another order, and so stay inside every limit. VE7, VE8 and VE9 find all but four of them in single steps (`NC-GYM-CARD-PROOF-1527`). The four are about the count of the request limit, a hold, and the amount left of an account with contradicting messages or an answer by the network; they need a second program or the worked example. E13 is a table of answers and no stream, so its rows have no mark.

The allocation test of §11.4 also runs `limited`, in the partitions `4` and `1,1,1,1` with verification on and off (`NC-GYM-CARD-PROOF-1524`). One defective subject is added to its table (`NC-GYM-CARD-PROOF-1525`):

| Id | Defect | Finding |
|---|---|---|
| D40 | `Settlement` allocates once, at the first amount that it gives back to a virtual card, over `limited`; in both partitions, verification on | one allocation, of the settlement handler, at that TICK |

### 19.7 The oracle

The oracle accepts `R = 20` with the parameters of version 12 and the five of the limits (`NC-GYM-CARD-PROOF-1498`). It takes the rule for the amount left from `../rules/entry-limits-design.md` §5.2 and not from the pipeline's.

### 19.8 Decisions & Alternatives

| Decision | Chosen | Alternatives | Reason |
|---|---|---|---|
| **What VE5 compares** | The limit less the amount left, with the use of the marked approvals | Follow every change of the amount | A checker that follows the changes repeats the rule and its mistakes. A sum over the approvals at one barrier does not |
| **VE3 asks for enough points, not for exactly enough** | Yes | Compute the points of every request | A request that used points and was then declined is no egress record. VE7 asks for exactly enough, one record at a time |
| **The second comparison with version 12** | A stream made without claims | Take the claims out of `presented` | A stream that a generator can write is one that a year can be |
| **VE7 to VE9 in single steps alone** | Yes | At every barrier, from the ingress | Between two barriers only their sum could be judged, and the checker would have to play the stream |
| **No cause of code 11 in a text** | Left out | `run` counts the causes as it goes | A count that the table does not hold ends with the process |
